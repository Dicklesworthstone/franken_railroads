//! Release selection uses the publisher's evidenced prefix at a pinned
//! Waybill cut. Delivery order has no evidentiary weight on the primary track.
use super::super::{
    ClaimRefusal, ContentHash, EvidenceRead, SeriesSegmentRef, UtcMillis, bad_cut, integrity,
};
use super::{ResolutionContract, VintageRule};
use crate::{
    LedgerPositionRef, ReadSetRef, ReleaseEligibility, VintageRef,
    encode::{put_bounds_utc, put_claim_id, put_hash, put_u8, put_u32},
    release_eligibility, resolve, source_release,
};
use frr_core::{
    ids::{AnchorRef, ClaimId, EvidenceCutId},
    time::{Bound, Bounds},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Delivery {
    Publisher,
    Mirror(ContentHash),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseContent {
    Observation(ClaimId),
    Missing,
    Retired,
    SchemaFailure(ContentHash),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Release {
    pub vintage: VintageRef,
    pub publisher: ContentHash,
    pub segment: SeriesSegmentRef,
    pub digest: ContentHash,
    pub content: ReleaseContent,
    pub published: Bounds<UtcMillis>,
    pub covered: u32,
    pub received: UtcMillis,
    pub delivery: Delivery,
}

impl Release {
    /// The same publisher payload may have multiple independent deliveries.
    pub(super) fn payload(&self) -> ContentHash {
        let mut out = b"frr.forecast.publisher-payload/1".to_vec();
        self.vintage.encode_canonical(&mut out);
        put_hash(&mut out, self.publisher);
        self.segment.encode_canonical(&mut out);
        put_hash(&mut out, self.digest);
        put_bounds_utc(&mut out, self.published);
        put_u32(&mut out, self.covered);
        match self.content {
            ReleaseContent::Observation(id) => {
                put_u8(&mut out, 0);
                put_claim_id(&mut out, id);
            }
            ReleaseContent::Missing => put_u8(&mut out, 1),
            ReleaseContent::Retired => put_u8(&mut out, 2),
            ReleaseContent::SchemaFailure(failure) => {
                put_u8(&mut out, 3);
                put_hash(&mut out, failure);
            }
        }
        ContentHash::hash(&out)
    }

    pub(super) fn latency_ms(&self, end: UtcMillis) -> Option<i128> {
        match self.published.upper() {
            Bound::Closed(at) | Bound::Open(at) => {
                Some(i128::from(at.get()) - i128::from(end.get()))
            }
            Bound::Unbounded => None,
        }
    }
}

/// Waybill admits these records separately from the arrival being evaluated.
/// Its evidence cut must include the equivalence decision and the lineage
/// linking this mirror artifact to the publisher release's read set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MirrorProof {
    pub release: ContentHash,
    pub equivalence: ContentHash,
    pub lineage: ReadSetRef,
}

#[derive(Clone, Debug)]
pub struct Acquisition {
    pub anchor: AnchorRef,
    pub cut: EvidenceCutId,
    pub ledger: LedgerPositionRef,
    /// Contiguous, witnessed prefix starting at the first publisher vintage.
    /// Empty when no such prefix can be established.
    pub publisher_order: Vec<VintageRef>,
    pub mirrors: BTreeMap<ContentHash, MirrorProof>,
    pub releases: Vec<Release>,
    pub retired: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ReleaseDisposition {
    Selected = 0,
    LaterEligible = 1,
    UnprovedOrder = 2,
    OtherVintage = 3,
    NoMirrorProof = 4,
    AfterDeadline = 5,
    UncertainPublication = 6,
    InsufficientCoverage = 7,
    Missing = 8,
    Retired = 9,
    SchemaFailure = 10,
    Conflicting = 11,
    Duplicate = 12,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReleaseFinding {
    pub release: Release,
    pub disposition: ReleaseDisposition,
    pub mirror: Option<MirrorProof>,
    /// Upper endpoint of the publisher release interval minus support end.
    pub latency_ms: Option<i128>,
}

impl ReleaseFinding {
    pub(super) fn witnessed(&self) -> bool {
        !matches!(
            self.disposition,
            ReleaseDisposition::NoMirrorProof | ReleaseDisposition::AfterDeadline
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum MissingReason {
    NoRelease = 0,
    NoEligibleRelease = 1,
    UnprovedFirst = 2,
    MatureUnavailable = 3,
    Retired = 4,
    Discrepancy = 5,
}

pub(super) struct Selection {
    pub findings: Vec<ReleaseFinding>,
    pub winner: Result<Release, MissingReason>,
}

// A publisher can order two releases whose publication intervals overlap.
// It cannot place a definitely later publication before an earlier one.
// Work backwards so that the tightest later upper bound also constrains
// nonadjacent vintages. Equality is possible only at two closed endpoints.
fn consistent_prefix(
    order: &[VintageRef],
    ranked_dates: &BTreeMap<VintageRef, Bounds<UtcMillis>>,
    findings: &[ReleaseFinding],
) -> usize {
    let latest = |bounds: &Bounds<UtcMillis>| match *bounds.upper() {
        Bound::Open(t) => Some((t, false)),
        Bound::Closed(t) => Some((t, true)),
        Bound::Unbounded => None,
    };
    // A missing rank or disputed payload breaks the proof at that vintage.
    // Its witnessed publication can still contradict the preceding prefix.
    let mut upper = findings
        .iter()
        .filter(|f| f.witnessed() && !ranked_dates.contains_key(&f.release.vintage))
        .filter_map(|f| latest(&f.release.published))
        .min();
    let mut end = order.len();
    for (index, v) in order.iter().enumerate().rev() {
        let Some(bounds) = ranked_dates.get(v) else {
            end = index;
            continue;
        };
        let lower = match *bounds.lower() {
            Bound::Open(t) => Some((t, true)),
            Bound::Closed(t) => Some((t, false)),
            Bound::Unbounded => None,
        };
        if let Some(hi) = latest(bounds) {
            upper = Some(upper.map_or(hi, |later| hi.min(later)));
        }
        if let Some(lo) = lower
            && upper.is_some_and(|hi| lo >= hi)
        {
            end = index;
        }
    }
    end
}

impl Acquisition {
    pub(super) fn check_cut(
        &self,
        contract: &ResolutionContract,
        deadline: UtcMillis,
        ev: &dyn EvidenceRead,
    ) -> Result<BTreeSet<ContentHash>, ClaimRefusal> {
        let cut = ev.resolved_cut(self.cut).map_err(|_| bad_cut())?;
        if cut.as_of().anchor() != self.anchor
            || cut.as_of().cutoff() != deadline
            || cut.roles() != Some(contract.monitor_plan)
            || resolve(cut.as_of(), cut.lane_ceiling(), cut.roles(), ev)? != (cut.clone(), self.cut)
        {
            return Err(bad_cut());
        }
        let eligible = ev.resolved_cut_eligible(self.cut).ok_or_else(bad_cut)?;
        if ev.read_set_members(cut.eligible()).as_ref() != Some(&eligible) {
            return Err(bad_cut());
        }
        Ok(eligible)
    }

    fn proof(
        &self,
        row: Release,
        ev: &dyn EvidenceRead,
        eligible: &BTreeSet<ContentHash>,
    ) -> Option<MirrorProof> {
        let Delivery::Mirror(artifact) = row.delivery else {
            return None;
        };
        let proof = *self.mirrors.get(&artifact)?;
        if proof.release != row.digest || !eligible.contains(&proof.equivalence) {
            return None;
        }
        let lineage = ev.read_set_members(proof.lineage)?;
        let publisher = ev.read_set_members(source_release(row.digest, ev).ok()?)?;
        (lineage.contains(&artifact)
            && !publisher.is_empty()
            && publisher.is_subset(&lineage)
            && lineage.is_subset(eligible))
        .then_some(proof)
    }

    fn classify(
        row: Release,
        proof: Option<MirrorProof>,
        contract: &ResolutionContract,
        deadline: UtcMillis,
    ) -> Result<ReleaseDisposition, ClaimRefusal> {
        use ReleaseDisposition::*;
        if matches!(row.delivery, Delivery::Mirror(_)) && proof.is_none() {
            return Ok(NoMirrorProof);
        }
        if row.publisher != contract.publisher || row.covered > contract.expected {
            return Err(ClaimRefusal::pending_cv6(
                "publisher or coverage differs from resolution contract",
            ));
        }
        if row.received > deadline {
            return Ok(AfterDeadline);
        }
        match release_eligibility(row.published, deadline) {
            ReleaseEligibility::Ineligible => return Ok(AfterDeadline),
            ReleaseEligibility::Unresolved => return Ok(UncertainPublication),
            ReleaseEligibility::Eligible => {}
        }
        Ok(match row.content {
            ReleaseContent::Missing => Missing,
            ReleaseContent::Retired => Retired,
            ReleaseContent::SchemaFailure(_) => SchemaFailure,
            ReleaseContent::Observation(_) if row.covered < contract.minimum => {
                InsufficientCoverage
            }
            ReleaseContent::Observation(_) => LaterEligible,
        })
    }

    pub(super) fn findings(
        &self,
        contract: &ResolutionContract,
        deadline: UtcMillis,
        ev: &dyn EvidenceRead,
    ) -> Result<Vec<ReleaseFinding>, ClaimRefusal> {
        let eligible = self.check_cut(contract, deadline, ev)?;
        let mut rows = self.releases.clone();
        rows.sort_by_cached_key(|r| (r.vintage, r.payload(), r.delivery, r.received));
        rows.dedup();
        let mut findings = Vec::with_capacity(rows.len());
        for release in rows {
            let mirror = self.proof(release, ev, &eligible);
            let disposition = Self::classify(release, mirror, contract, deadline)?;
            findings.push(ReleaseFinding {
                release,
                disposition,
                mirror,
                latency_ms: release.latency_ms(contract.period_end),
            });
        }
        Ok(findings)
    }

    pub(super) fn select(
        &self,
        contract: &ResolutionContract,
        rule: VintageRule,
        deadline: UtcMillis,
        ev: &dyn EvidenceRead,
    ) -> Result<Selection, ClaimRefusal> {
        use ReleaseDisposition::*;
        let mut findings = self.findings(contract, deadline, ev)?;
        let ranks: BTreeMap<_, _> = self
            .publisher_order
            .iter()
            .enumerate()
            .map(|(index, &vintage)| (vintage, index))
            .collect();
        if ranks.len() != self.publisher_order.len() {
            return Err(integrity());
        }
        let mut payloads = BTreeMap::<_, BTreeSet<_>>::new();
        for f in findings.iter().filter(|f| f.witnessed()) {
            payloads
                .entry(f.release.vintage)
                .or_default()
                .insert(f.release.payload());
        }
        // Missing, uncertain or contradictory evidence breaks the proved
        // prefix. A witnessed partial release, however, can be skipped.
        let ranked_dates = findings
            .iter()
            .filter(|f| {
                f.witnessed()
                    && ranks.contains_key(&f.release.vintage)
                    && f.disposition != UncertainPublication
                    && payloads
                        .get(&f.release.vintage)
                        .is_some_and(|p| p.len() == 1)
            })
            .map(|f| (f.release.vintage, f.release.published))
            .collect();
        let proved = consistent_prefix(&self.publisher_order, &ranked_dates, &findings);
        let mut unproved = false;
        for finding in &mut findings {
            let v = finding.release.vintage;
            if !finding.witnessed() {
                continue;
            }
            if payloads.get(&v).is_some_and(|p| p.len() > 1) {
                finding.disposition = Conflicting;
                continue;
            }
            if finding.disposition != LaterEligible {
                continue;
            }
            match rule {
                VintageRule::FirstEligible if ranks.get(&v).is_none_or(|&i| i >= proved) => {
                    finding.disposition = UnprovedOrder;
                    unproved = true;
                }
                VintageRule::Mature(wanted) if v != wanted => finding.disposition = OtherVintage,
                _ => {}
            }
        }
        let arrival =
            rule == VintageRule::ArrivalOrder || cfg!(feature = "mut-close-arrival-order");
        if cfg!(feature = "mut-close-arrival-order") && rule == VintageRule::FirstEligible {
            eprintln!("MUTANT_ACTIVATED: mut-close-arrival-order");
        }
        let first = self
            .releases
            .first()
            .filter(|_| cfg!(feature = "mut-close-first-caller-wins"));
        if first.is_some() {
            eprintln!("MUTANT_ACTIVATED: mut-close-first-caller-wins");
        }
        let choice = findings
            .iter()
            .filter(|f| f.disposition == LaterEligible)
            .map(|f| &f.release)
            .min_by_key(|&r| {
                (
                    first.is_some_and(|supplied| supplied != r),
                    if arrival {
                        None
                    } else {
                        ranks.get(&r.vintage).copied()
                    },
                    arrival.then_some(r.received),
                    r.delivery,
                    r.received,
                    r.vintage,
                )
            })
            .copied();

        // A conflict on a later workbook still goes to review, but cannot
        // invalidate an earlier proven winner or an independent mature cut.
        let blocked = findings.iter().any(|f| {
            f.disposition == Conflicting
                && match rule {
                    VintageRule::FirstEligible => choice.is_none(),
                    VintageRule::Mature(wanted) => f.release.vintage == wanted,
                    VintageRule::ArrivalOrder => {
                        choice.is_none_or(|r| f.release.received <= r.received)
                    }
                }
        });
        let winner = if blocked {
            Err(MissingReason::Discrepancy)
        } else if let Some(selected) = choice {
            for finding in &mut findings {
                if finding.disposition == LaterEligible
                    && finding.release.vintage == selected.vintage
                {
                    finding.disposition = if finding.release == selected {
                        Selected
                    } else {
                        Duplicate
                    };
                }
            }
            Ok(selected)
        } else if self.retired || findings.iter().any(|f| f.disposition == Retired) {
            Err(MissingReason::Retired)
        } else if unproved {
            Err(MissingReason::UnprovedFirst)
        } else if matches!(rule, VintageRule::Mature(_)) {
            Err(MissingReason::MatureUnavailable)
        } else if findings.is_empty() {
            Err(MissingReason::NoRelease)
        } else {
            Err(MissingReason::NoEligibleRelease)
        };
        Ok(Selection { findings, winner })
    }
}
