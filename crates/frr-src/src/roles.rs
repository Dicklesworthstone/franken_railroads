//! RolePlans, role uniqueness, the freeze after the first Validate read, and the per-role access
//! log (BD-0025.4; plan §11.3 roles; PO-SRC-6; C-B4-03 amended).
//!
//! Exactly one role per (source, slice, regime, method version); slices of one source never
//! overlap within a regime; sources that share a declared upstream stay in the same partition. A
//! plan is immutable after its first Validate-role read: a changed plan is a new `MethodVersion`.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::key::Sha256;
use frr_core::lane::SrcId;
use serde::{Deserialize, Serialize};

use crate::holdout::{HoldoutId, HoldoutManifest, SliceSelector, body_sha256};
use crate::types::{MethodVersion, RegimeId, Role};

/// The only baseline rule: the comparator is the lowest error on the common cases (C-B4-03), so
/// "beat the maximum" is not representable. The plan's `BaselineRule`, renamed by erratum E-42
/// (operator ruling OR4-05; §28.3's hazard enum keeps that name).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SourceBaselineRule {
    LowestErrorOnCommonCases,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RolePlanId(pub Sha256);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoleAssignment {
    pub source: SrcId,
    pub slice: SliceSelector,
    pub regime: RegimeId,
    pub role: Role,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RolePlan {
    pub method: MethodVersion,
    pub assignments: Vec<RoleAssignment>,
    pub holdouts: Vec<HoldoutId>,
    pub baseline_rule: SourceBaselineRule,
}

impl RolePlan {
    /// The sha256 of the canonical body (the whole plan, in declaration order).
    pub fn id(&self) -> RolePlanId {
        RolePlanId(body_sha256(self))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoleRegistry {
    pub plans: BTreeMap<RolePlanId, RolePlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoleError {
    /// Two roles for overlapping observations of one source in one regime.
    DualRole {
        source: SrcId,
        regime: RegimeId,
        roles: (Role, Role),
    },
    /// Two assignments of one source, regime and role whose slices overlap.
    OverlappingSlices { source: SrcId, regime: RegimeId },
    /// Sources sharing a declared upstream are split across roles.
    SharedUpstream {
        sources: (SrcId, SrcId),
        regime: RegimeId,
    },
    /// An edit to a plan after a Validate-role read under its method version.
    RewriteAfterValidate { read_seq: u64, edit_seq: u64 },
    /// No assignment in the supplied plan permits this source and role.
    UndeclaredRead { source: SrcId, role: Role },
    /// Access-log sequences must increase.
    SequenceNotIncreasing { last: u64, got: u64 },
}

impl RoleError {
    /// The registered refusal code, where one exists: an edit after freeze is RC-630 "rewrite
    /// under committed identity" (conversion-proposed in BDX-0010, HYPOTHESIS).
    pub fn code(&self) -> Option<u16> {
        match self {
            RoleError::RewriteAfterValidate { .. } => Some(630),
            _ => None,
        }
    }
}

/// Each source's declared shared upstreams, from the manifests that declare them.
pub fn lineage(manifests: &[HoldoutManifest]) -> BTreeMap<SrcId, BTreeSet<SrcId>> {
    let mut out: BTreeMap<SrcId, BTreeSet<SrcId>> = BTreeMap::new();
    for m in manifests {
        for s in &m.slices {
            out.entry(s.source.clone()).or_default().extend(
                m.shared_upstream
                    .iter()
                    .filter(|u| **u != s.source)
                    .cloned(),
            );
        }
    }
    out
}

/// Include the source itself so an ancestor and its derivative intersect.
/// Only follow upstream edges. Two inputs to the same downstream report
/// need not share any observations. A visited set also bounds mirror cycles.
fn ancestors<'a>(
    source: &'a SrcId,
    lineage: &'a BTreeMap<SrcId, BTreeSet<SrcId>>,
) -> BTreeSet<&'a SrcId> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![source];
    while let Some(s) = pending.pop() {
        if seen.insert(s)
            && let Some(parents) = lineage.get(s)
        {
            pending.extend(parents);
        }
    }
    seen
}

#[cfg(not(feature = "mut-roleplan-dual-role"))]
fn same_partition_key(a: &RoleAssignment, b: &RoleAssignment) -> bool {
    a.source == b.source && a.regime == b.regime
}

#[cfg(feature = "mut-roleplan-dual-role")]
fn same_partition_key(a: &RoleAssignment, b: &RoleAssignment) -> bool {
    // BD-0025.4 test 1 potency mutant: the uniqueness check ignores the regime.
    eprintln!("MUTANT_ACTIVATED: mut-roleplan-dual-role (role uniqueness ignores the regime)");
    a.source == b.source
}

/// PO-SRC-6 over one plan (one method version), with the declared upstream lineage.
pub fn validate(
    plan: &RolePlan,
    lineage: &BTreeMap<SrcId, BTreeSet<SrcId>>,
) -> Result<(), Vec<RoleError>> {
    let mut e = Vec::new();
    let a = &plan.assignments;
    let mut upstream = BTreeMap::new();
    for assignment in a {
        upstream
            .entry(&assignment.source)
            .or_insert_with(|| ancestors(&assignment.source, lineage));
    }
    for (i, x) in a.iter().enumerate() {
        for y in &a[i + 1..] {
            if !x.slice.overlaps(&y.slice) {
                continue;
            }
            if same_partition_key(x, y) {
                e.push(if x.role == y.role {
                    RoleError::OverlappingSlices {
                        source: x.source.clone(),
                        regime: x.regime.clone(),
                    }
                } else {
                    RoleError::DualRole {
                        source: x.source.clone(),
                        regime: x.regime.clone(),
                        roles: (x.role, y.role),
                    }
                });
            } else if x.source != y.source
                && x.regime == y.regime
                && x.role != y.role
                && !upstream[&x.source].is_disjoint(&upstream[&y.source])
            {
                e.push(RoleError::SharedUpstream {
                    sources: (x.source.clone(), y.source.clone()),
                    regime: x.regime.clone(),
                });
            }
        }
    }
    if e.is_empty() { Ok(()) } else { Err(e) }
}

/// One read, with the role it was made under (`roles/access.jsonl`, path HYPOTHESIS).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessRecord {
    pub seq: u64,
    pub plan: RolePlanId,
    pub method: MethodVersion,
    pub source: SrcId,
    pub role: Role,
}

/// The per-role access log: every read, in registry log sequence.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccessLog {
    records: Vec<AccessRecord>,
}

impl AccessLog {
    /// Record a read of `source` under `role` of `plan` at log sequence `seq`.
    pub fn record(
        &mut self,
        seq: u64,
        plan: &RolePlan,
        source: &SrcId,
        role: Role,
    ) -> Result<(), RoleError> {
        if let Some(last) = self.records.last()
            && seq <= last.seq
        {
            return Err(RoleError::SequenceNotIncreasing {
                last: last.seq,
                got: seq,
            });
        }
        if !plan
            .assignments
            .iter()
            .any(|a| &a.source == source && a.role == role)
        {
            return Err(RoleError::UndeclaredRead {
                source: source.clone(),
                role,
            });
        }
        let id = plan.id();
        // Even a caller that skipped check_edit cannot append a read against
        // a different plan under a frozen method version.
        if let Some(read) = self.freeze(plan.method, seq)
            && read.plan != id
        {
            return Err(RoleError::RewriteAfterValidate {
                read_seq: read.seq,
                edit_seq: seq,
            });
        }
        self.records.push(AccessRecord {
            seq,
            plan: id,
            method: plan.method,
            source: source.clone(),
            role,
        });
        Ok(())
    }

    pub fn records(&self) -> &[AccessRecord] {
        &self.records
    }

    /// The first Validate-role read under `method` before `seq`, if any.
    pub fn first_validate_read(&self, method: MethodVersion, before: u64) -> Option<u64> {
        self.freeze(method, before).map(|r| r.seq)
    }

    fn freeze(&self, method: MethodVersion, before: u64) -> Option<&AccessRecord> {
        self.records
            .iter()
            .find(|r| r.method == method && r.role == Role::Validate && r.seq < before)
    }
}

/// Whether `new` may replace `old` at log sequence `seq`: after a Validate read under `old`'s
/// method version, a changed plan must carry a new `MethodVersion`.
pub fn check_edit(
    old: &RolePlan,
    new: &RolePlan,
    log: &AccessLog,
    seq: u64,
) -> Result<(), RoleError> {
    // A version that was already frozen cannot be recycled by switching
    // through another method first.
    match log.freeze(new.method, seq) {
        Some(read) if (new.method == old.method && new != old) || new.id() != read.plan => {
            Err(RoleError::RewriteAfterValidate {
                read_seq: read.seq,
                edit_seq: seq,
            })
        }
        _ => Ok(()),
    }
}
