//! Holdout manifests and sealed use (BD-0025.4; plan §11.3 roles and holdouts, sealed use; §11.11
//! GB-SRC-3; C-B4-03 amended).
//!
//! Holdouts are pre-registered: a manifest is committed before any model reads a Validate-role
//! byte, and its `HoldoutId` is the sha256 of its canonical body, so an edit is a new identity.
//! Exposure follows each outcome group across manifests (PO-SRC-7). The spending index
//! follows the campaign even when the entire set of groups rotates (GB-SRC-3).

use std::collections::{BTreeMap, BTreeSet};

use frr_core::key::{Sha256, SnapshotId};
use frr_core::lane::SrcId;
use frr_core::quantity::{QuantityFault, Rational};
use frr_core::time::CivilDate;
use serde::{Deserialize, Serialize};
use sha2::Digest as _;

/// sha256 of a canonical body: its TOML serialization in declaration order (HYPOTHESIS encoding).
pub(crate) fn body_sha256<T: Serialize>(body: &T) -> Sha256 {
    let text = toml::to_string(body).expect("canonical bodies serialize to TOML");
    Sha256(sha2::Sha256::digest(text.as_bytes()).into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HoldoutId(pub Sha256);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum HoldoutPurpose {
    SealedValidate,
    ProspectiveMonitor,
    NegativeControl,
}

/// One outcome group (a county, corridor, subdivision or state, per the manifest's `GroupKey`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GroupId(pub String);

/// The grouping a manifest audits by (grouped audits, C-B4-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GroupKey {
    County,
    Corridor,
    Subdivision,
    State,
}

/// Which observations of a source a role or holdout covers. An empty list leaves that dimension
/// unrestricted.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SliceSelector {
    pub states: Vec<String>,
    pub years: Vec<u16>,
    pub groups: Vec<GroupId>,
}

fn dims_meet<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    a.is_empty() || b.is_empty() || a.iter().any(|x| b.contains(x))
}

impl SliceSelector {
    /// The two selectors can select a common observation.
    pub fn overlaps(&self, other: &SliceSelector) -> bool {
        dims_meet(&self.states, &other.states)
            && dims_meet(&self.years, &other.years)
            && dims_meet(&self.groups, &other.groups)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SliceSnapshots {
    Pinned(Vec<SnapshotId>),
    /// Prospective: snapshots taken on or after `from`.
    Future {
        from: CivilDate,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSlice {
    pub source: SrcId,
    pub snapshots: SliceSnapshots,
    pub selector: SliceSelector,
}

/// The spatial buffer kept between held-out and training groups (B4 §9.6; shape HYPOTHESIS).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BufferRule {
    None,
    /// Neighbouring segments within this many hops are excluded from training.
    Segments(u8),
    Metres(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NegControl {
    PlantedStaleBatch,
    ShuffledCounties,
    OneWeekLate,
}

/// The owning campaign's alpha-spending schedule: alpha_i = alpha / [i (i + 1)], so the total over
/// any number of looks stays below alpha (GB-SRC-3). `alpha` is the exact fraction num/den.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlphaSchedule {
    pub num: u32,
    pub den: u32,
}

impl AlphaSchedule {
    pub fn alpha(&self) -> Result<Rational, QuantityFault> {
        Rational::new(i128::from(self.num), u128::from(self.den))
    }

    /// The level of look `i` (1-based).
    pub fn level(&self, i: u32) -> Result<Rational, QuantityFault> {
        let i = i128::from(i.max(1));
        #[cfg(not(feature = "mut-alpha-uncorrected"))]
        let divisor = i * (i + 1);
        #[cfg(feature = "mut-alpha-uncorrected")]
        let divisor = {
            // BD-0025.4 test 6 potency mutant: a flat alpha/5 per look, no correction.
            eprintln!("MUTANT_ACTIVATED: mut-alpha-uncorrected (every alpha_k = alpha/5)");
            let _ = i;
            5
        };
        self.alpha()?.checked_div(Rational::from_integer(divisor))
    }

    /// The total level spent over looks 1..=k.
    pub fn spent(&self, k: u32) -> Result<Rational, QuantityFault> {
        (1..=k).try_fold(Rational::from_integer(0), |acc, i| {
            acc.checked_add(self.level(i)?)
        })
    }
}

/// The commit that fixed a manifest: git commit plus registry log sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitRef {
    pub git: String,
    pub log_seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoldoutManifest {
    pub id: HoldoutId,
    pub purpose: HoldoutPurpose,
    pub slices: Vec<SourceSlice>,
    pub group_key: GroupKey,
    pub buffer: BufferRule,
    /// Declared common upstreams (NEI and Form 54 are both railroad-reported density).
    pub shared_upstream: Vec<SrcId>,
    pub negative_controls: Vec<NegControl>,
    /// SealedValidate only: the TARGET is 5, then that sealed support retires.
    pub max_uses: Option<u8>,
    pub alpha: AlphaSchedule,
    pub committed: CommitRef,
}

/// Every field but `id`, in declaration order.
#[derive(Serialize)]
struct HoldoutBody<'a> {
    purpose: &'a HoldoutPurpose,
    slices: &'a [SourceSlice],
    group_key: &'a GroupKey,
    buffer: &'a BufferRule,
    shared_upstream: &'a [SrcId],
    negative_controls: &'a [NegControl],
    max_uses: &'a Option<u8>,
    alpha: &'a AlphaSchedule,
    committed: &'a CommitRef,
}

impl HoldoutManifest {
    /// The sha256 of the canonical body: the identity the manifest must carry.
    pub fn body_id(&self) -> HoldoutId {
        HoldoutId(body_sha256(&HoldoutBody {
            purpose: &self.purpose,
            slices: &self.slices,
            group_key: &self.group_key,
            buffer: &self.buffer,
            shared_upstream: &self.shared_upstream,
            negative_controls: &self.negative_controls,
            max_uses: &self.max_uses,
            alpha: &self.alpha,
            committed: &self.committed,
        }))
    }

    /// Set `id` to the body hash (the commit step).
    pub fn sealed(mut self) -> Self {
        self.id = self.body_id();
        self
    }

    /// The outcome groups the manifest enrolls.
    pub fn groups(&self) -> BTreeSet<GroupId> {
        self.slices
            .iter()
            .flat_map(|s| s.selector.groups.iter().cloned())
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoldoutError {
    /// `id` is not the sha256 of the canonical body (tampering, or an edit kept the old identity).
    IdMismatch {
        carried: HoldoutId,
        body: HoldoutId,
    },
    /// `max_uses` set on a manifest that is not SealedValidate, or set to zero.
    MaxUses {
        purpose: HoldoutPurpose,
        max_uses: u8,
    },
    NoSlices,
    /// A sealed manifest must name the groups it enrolls, or exposure cannot be charged.
    SealedWithoutGroups,
    /// alpha must lie strictly between 0 and 1.
    Alpha {
        num: u32,
        den: u32,
    },
    /// Two slices of one source overlap.
    OverlappingSlices {
        source: SrcId,
    },
}

pub fn validate(m: &HoldoutManifest) -> Result<(), Vec<HoldoutError>> {
    validate_with_id(m, m.body_id())
}

fn validate_with_id(m: &HoldoutManifest, body: HoldoutId) -> Result<(), Vec<HoldoutError>> {
    let mut e = Vec::new();
    if body != m.id {
        e.push(HoldoutError::IdMismatch {
            carried: m.id,
            body,
        });
    }
    match (m.purpose, m.max_uses) {
        (HoldoutPurpose::SealedValidate, Some(n)) if n > 0 => {}
        (_, None) => {}
        (purpose, Some(max_uses)) => e.push(HoldoutError::MaxUses { purpose, max_uses }),
    }
    if m.slices.is_empty() {
        e.push(HoldoutError::NoSlices);
    }
    if m.purpose == HoldoutPurpose::SealedValidate
        && m.slices.iter().any(|s| {
            let groups = &s.selector.groups;
            groups.is_empty() || groups.iter().any(|g| g.0.trim().is_empty())
        })
    {
        e.push(HoldoutError::SealedWithoutGroups);
    }
    if m.alpha.num == 0 || m.alpha.num >= m.alpha.den {
        e.push(HoldoutError::Alpha {
            num: m.alpha.num,
            den: m.alpha.den,
        });
    }
    for (i, a) in m.slices.iter().enumerate() {
        if m.slices[i + 1..]
            .iter()
            .any(|b| b.source == a.source && b.selector.overlaps(&a.selector))
        {
            e.push(HoldoutError::OverlappingSlices {
                source: a.source.clone(),
            });
        }
    }
    if e.is_empty() { Ok(()) } else { Err(e) }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SealedUseError {
    NotSealed(HoldoutPurpose),
    /// The manifest's `id` is not its body's hash: it was edited after sealing, or never
    /// sealed. Nothing is charged against it.
    Unsealed {
        carried: HoldoutId,
        body: HoldoutId,
    },
    /// The request index was charged against another manifest body or enrollment. Only an
    /// exact resume is free; this is refused with nothing charged, and names nothing of the
    /// earlier request beyond its index.
    RequestReused {
        request: u64,
    },
    /// At least one enrolled group's next use would exceed its ceiling.
    Exhausted {
        group: GroupId,
        uses: u32,
        max_uses: u8,
    },
    /// Even a correctly hashed body must satisfy the manifest rules.
    InvalidManifest(Vec<HoldoutError>),
    /// A rotation cannot change the campaign's total alpha.
    ScheduleMismatch,
    /// No remaining representable 1-based alpha index.
    LookOverflow,
}

/// What a request was charged against. An exact resume matches every field.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Charged {
    /// The sealed manifest identity, which is its body's hash: purpose, slices, cap, alpha
    /// schedule and commit all enter it.
    id: HoldoutId,
    /// The outcome groups the request read, checked on their own as well.
    groups: BTreeSet<GroupId>,
    look: u32,
    // Keep the limits of this accepted manifest with its charge. A refused
    // rotation leaves neither an exposure nor a new limit behind.
    alpha: AlphaSchedule,
    max_uses: Option<u8>,
}

/// Sealed-use exposure for one campaign, charged per outcome group. A request index is charged once: an exact
/// resume of the same request against the same sealed manifest is no extra look, and a request
/// that later fails or is inconclusive stays charged. The same index against any other body or
/// enrollment is refused, never answered from the earlier charge. A new parser, revision,
/// mirror or `HoldoutId` never refreshes a group's history.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExposureLedger {
    uses: BTreeMap<GroupId, u32>,
    charged: BTreeMap<u64, Charged>,
}

impl ExposureLedger {
    /// Uses so far of each group `m` enrolls.
    pub fn exposure(&self, m: &HoldoutManifest) -> BTreeMap<GroupId, u32> {
        m.groups()
            .into_iter()
            .map(|g| {
                let n = self.uses.get(&g).copied().unwrap_or_default();
                (g, n)
            })
            .collect()
    }

    /// Charge scoring request `request` against `m` before any protected read.
    /// Returns its campaign look (the alpha schedule's `i`). Request IDs are
    /// idempotency keys, so a refused request consumes neither a look nor a use.
    pub fn charge(&mut self, m: &HoldoutManifest, request: u64) -> Result<u32, SealedUseError> {
        if m.purpose != HoldoutPurpose::SealedValidate {
            return Err(SealedUseError::NotSealed(m.purpose));
        }
        let body = m.body_id();
        if body != m.id {
            return Err(SealedUseError::Unsealed {
                carried: m.id,
                body,
            });
        }
        validate_with_id(m, body).map_err(SealedUseError::InvalidManifest)?;
        let groups = m.groups();
        if let Some(c) = self.charged.get(&request) {
            if cfg!(feature = "mut-holdout-request-only") {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-holdout-request-only (a repeated index returns its first look)"
                );
                return Ok(c.look);
            }
            return if c.id == m.id && c.groups == groups {
                Ok(c.look)
            } else {
                Err(SealedUseError::RequestReused { request })
            };
        }
        // Every accepted schedule is equivalent, irrespective of the order
        // of request IDs. The ratio is exact even for unreduced fractions.
        if let Some(a) = self.charged.values().next().map(|c| c.alpha)
            && u64::from(a.num) * u64::from(m.alpha.den)
                != u64::from(m.alpha.num) * u64::from(a.den)
        {
            return Err(SealedUseError::ScheduleMismatch);
        }
        for g in &groups {
            let Some(&uses) = self.uses.get(g) else {
                continue;
            };
            // A later rotation can tighten a group's ceiling but cannot
            // resurrect it. Look across every prior enrolment of this group.
            let ceiling = self
                .charged
                .values()
                .filter(|c| c.groups.contains(g))
                .filter_map(|c| c.max_uses)
                .chain(m.max_uses)
                .min();
            if let Some(max_uses) = ceiling
                && uses >= u32::from(max_uses)
            {
                return Err(SealedUseError::Exhausted {
                    group: g.clone(),
                    uses,
                    max_uses,
                });
            }
        }
        // Every charged request survives, even on inconclusive results. A
        // group occurs at most once per request, so this also bounds its count.
        let look = u32::try_from(self.charged.len())
            .ok()
            .and_then(|n| n.checked_add(1))
            .ok_or(SealedUseError::LookOverflow)?;
        for g in &groups {
            *self.uses.entry(g.clone()).or_default() += 1;
        }
        self.charged.insert(
            request,
            Charged {
                id: m.id,
                groups,
                look,
                alpha: m.alpha,
                max_uses: m.max_uses,
            },
        );
        Ok(look)
    }
}
