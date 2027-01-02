//! Dated traversal (BD-0036 test 7; plan §12.6 A3 "Dated traversal"): the
//! view routing reads in place of coverage-graph adjacency (PO-NET-13).
//!
//! Every unordered pair of distinct links incident at an anchor is a candidate
//! turn. A shared node preserves incidence only, so a turn is supported only
//! by turn evidence: a current ledger claim on the anchor whose attribute is
//! [`TURN`] and whose exact value is [`Turn::value`] (HYPOTHESIS: the plan
//! names neither). A diamond's straight-through continuations are links of
//! their own and need no turn. Each candidate is:
//!
//! - **unresolved, no turn evidence**, without such a claim;
//! - **unresolved, unverified join**, when the release set is `StructuralOnly`
//!   and no supporting claim is independent of it. The turn rests on the
//!   line–node join the set does not verify (BD-0032.2). A claim is
//!   independent when its lineage names sources, none of them a raw artifact
//!   of the set's members, and every ancestor is current;
//! - otherwise decided by the supporting claims' valid windows at the
//!   requested civil instant ([`frr_claim::valid_at`]): a window that holds
//!   makes it **traversable**, one that excludes the instant makes it
//!   **unavailable** (kept, so present but unavailable track stays
//!   inspectable), and an uncertain or conflicted lifecycle transition
//!   leaves it **unresolved**.
//!
//! A `Mixed` set is excluded: no view is given. The carrier must be the one
//! whose coherence receipt the admitted manifest names.
//!
//! [`crate::dated`] adds the admitted, scoped projection of physical spans
//! alongside these turns. Neither path assumes an unresolved connection.

use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{EvidenceRead, Membership, valid_at};
use frr_core::{
    ContentHash,
    lane::{LicenceLane, Taint},
    time::{SourceArtifactRef, UtcMillis},
};
use frr_ingest::narn_set::{self, Traversal};
use frr_net_schema::{
    AnchorId, AsOf, AttrKey, ClaimId, ClaimValue, CoherenceReceiptRef, Ledger, LinkId, LinkShape,
    NetClaim, NetValue, Subject, ValidWindow,
};
use frr_src::admission::MemberRole;

use crate::{
    admitted::AdmittedInputs,
    ceiling::{CeilingRefusal, ReadSetFault, read_set},
    ledger::{LedgerStore, ReadFault},
    narn::NarnCarrier,
};

/// The attribute of turn evidence (HYPOTHESIS name).
pub const TURN: &str = "turn";

const TURN_TAG: &[u8] = b"frr.net.turn.v1\0";

/// A candidate turn between two distinct links at an anchor; `a < b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Turn {
    pub at: AnchorId,
    pub a: LinkId,
    pub b: LinkId,
}

impl Turn {
    /// The turn between two links at `at`, named in either order.
    pub fn new(at: AnchorId, x: LinkId, y: LinkId) -> Self {
        let (a, b) = if x <= y { (x, y) } else { (y, x) };
        Self { at, a, b }
    }

    /// The exact claim value of turn evidence for this pair of links.
    pub fn value(&self) -> NetValue {
        let mut bytes = TURN_TAG.to_vec();
        bytes.extend_from_slice(&self.a.to_bytes());
        bytes.extend_from_slice(&self.b.to_bytes());
        NetValue::Hash(ContentHash::hash(&bytes))
    }
}

/// Why a turn is unresolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    /// No applicable physical-use support for this interval.
    NoSpanEvidence,
    /// A shared node with no turn evidence.
    NoTurnEvidence,
    /// Only claims that rest on the unverified line–node join.
    UnverifiedJoin,
    /// The instant falls in an uncertain or conflicted lifecycle transition.
    Lifecycle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Traversability {
    Traversable,
    Unavailable,
    Unresolved(Gap),
}

/// The dated traversal view of one carrier at one civil instant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedTraversal {
    /// The coherence receipt the view rests on, as the projection receipt names it.
    pub coherence: CoherenceReceiptRef,
    /// What the set's verdict lets traversal take from it.
    pub verdict: Traversal,
    pub turns: BTreeMap<Turn, Traversability>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraversalFault {
    /// The carrier's coherence receipt is not the admitted manifest's.
    CoherenceMismatch,
    /// A `Mixed` set is excluded from dated traversal.
    Excluded,
    Read(ReadFault),
    Ceiling(CeilingRefusal),
    /// The claim does not carry the obligations of its admission.
    Admission,
    /// The current instruments or lag bounds no longer support the turn.
    ValidTime,
}

/// The resolved instant and the evidence available at one knowledge cut.
#[derive(Clone, Copy)]
pub struct TurnCut<'a> {
    pub as_of: &'a AsOf,
    pub at: UtcMillis,
    pub evidence: &'a dyn EvidenceRead,
    pub validity: crate::valid_time::Evidence<'a>,
}

/// The Open turn view of `narn`. `set_sources` are the raw artifacts of
/// the release set's member snapshots, as source claims name them.
pub fn dated(
    narn: &NarnCarrier,
    admitted: &AdmittedInputs,
    ledger: &Ledger,
    cut: TurnCut<'_>,
    set_sources: &BTreeSet<SourceArtifactRef>,
) -> Result<DatedTraversal, TraversalFault> {
    let receipt = &narn.receipt;
    if narn.coherence_ref != admitted.coherence
        || narn.coherence_ref.0 != receipt.reference().0
        || narn.coherence != receipt.coherence
        || admitted.members.len() != 2
    {
        return Err(TraversalFault::CoherenceMismatch);
    }
    for role in [MemberRole::NarnLines, MemberRole::NarnNodes] {
        let member = admitted
            .members
            .get(&role)
            .ok_or(TraversalFault::CoherenceMismatch)?;
        let custody = member.snapshot.ok_or(TraversalFault::CoherenceMismatch)?;
        if receipt.member(role) != Some((member.admission, custody)) {
            return Err(TraversalFault::CoherenceMismatch);
        }
    }
    let verdict = narn_set::traversal(receipt);
    if verdict == Traversal::Excluded {
        return Err(TraversalFault::Excluded);
    }
    let all: BTreeMap<ClaimId, &NetClaim> = ledger
        .current(cut.as_of)
        .map_err(TraversalFault::Read)?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let edges = narn.carrier.links.iter().map(|link| {
        let (a, b) = match link.shape {
            LinkShape::Open { from, to } => (from, to),
            LinkShape::Closed { at, .. } => (at, at),
        };
        (link.id, a, b)
    });
    let anchors: BTreeSet<_> = edges.clone().flat_map(|(_, a, b)| [a, b]).collect();
    let selected = all.values().copied().filter(|c| {
        c.attr.as_str() == TURN && matches!(c.subject, Subject::Anchor(a) if anchors.contains(&a))
    });
    let current = crate::ledger::lineage(selected, |id| all.get(id).copied());
    read_set(
        ledger,
        current.values().copied(),
        LicenceLane::Open,
        Taint::default(),
    )
    .map_err(|fault| match fault {
        ReadSetFault::Ceiling(c) => TraversalFault::Ceiling(c),
        ReadSetFault::Incomplete => TraversalFault::Admission,
    })?;
    for claim in current.values() {
        crate::valid_time::lint(&claim.time.valid, cut.validity)
            .map_err(|_| TraversalFault::ValidTime)?;
    }
    let turns = decisions(edges, &current, verdict, set_sources, |windows| {
        valid_at(windows, cut.at, cut.as_of.anchor(), cut.evidence)
    });
    Ok(DatedTraversal {
        coherence: narn.coherence_ref,
        verdict,
        turns,
    })
}

pub(crate) fn decisions(
    edges: impl Iterator<Item = (LinkId, AnchorId, AnchorId)>,
    current: &BTreeMap<ClaimId, &NetClaim>,
    verdict: Traversal,
    set_sources: &BTreeSet<SourceArtifactRef>,
    membership: impl Fn(&[ValidWindow]) -> Membership,
) -> BTreeMap<Turn, Traversability> {
    let turn = AttrKey::new(TURN).expect("a non-empty attribute");
    let mut evidence_at: BTreeMap<AnchorId, Vec<&NetClaim>> = BTreeMap::new();
    for claim in current.values().copied() {
        if let Subject::Anchor(anchor) = claim.subject
            && claim.attr == turn
        {
            evidence_at.entry(anchor).or_default().push(claim);
        }
    }
    let mut incident: BTreeMap<AnchorId, BTreeSet<LinkId>> = BTreeMap::new();
    for (link, a, b) in edges {
        for end in [a, b] {
            incident.entry(end).or_default().insert(link);
        }
    }
    let mut turns = BTreeMap::new();
    for (anchor, links) in &incident {
        let links: Vec<LinkId> = links.iter().copied().collect();
        let claims = evidence_at.get(anchor).map(Vec::as_slice).unwrap_or(&[]);
        for (i, x) in links.iter().enumerate() {
            for y in &links[i + 1..] {
                let candidate = Turn::new(*anchor, *x, *y);
                let value = candidate.value();
                let supporting: Vec<&NetClaim> = claims
                    .iter()
                    .copied()
                    .filter(|c| matches!(&c.value, ClaimValue::Exact(v) if *v == value))
                    .collect();
                let support = decide(&supporting, verdict, current, set_sources, &membership);
                turns.insert(candidate, support);
            }
        }
    }
    turns
}

fn decide(
    supporting: &[&NetClaim],
    verdict: Traversal,
    current: &BTreeMap<ClaimId, &NetClaim>,
    set_sources: &BTreeSet<SourceArtifactRef>,
    membership: impl Fn(&[ValidWindow]) -> Membership,
) -> Traversability {
    if supporting.is_empty() {
        return Traversability::Unresolved(Gap::NoTurnEvidence);
    }
    let windows: Vec<ValidWindow> = supporting
        .iter()
        .filter(|c| {
            verdict != Traversal::NeedsIndependentSupport || independent(c, current, set_sources)
        })
        .map(|c| c.time.valid.window)
        .collect();
    if windows.is_empty() {
        return Traversability::Unresolved(Gap::UnverifiedJoin);
    }
    match membership(&windows) {
        Membership::Holds => Traversability::Traversable,
        Membership::Inactive => Traversability::Unavailable,
        Membership::Unresolved | Membership::Conflicted => {
            Traversability::Unresolved(Gap::Lifecycle)
        }
    }
}

/// Whether a claim's lineage names sources, none of them the set's, with
/// every ancestor current. An ancestor outside the read set fails it.
pub(crate) fn independent(
    claim: &NetClaim,
    current: &BTreeMap<ClaimId, &NetClaim>,
    set_sources: &BTreeSet<SourceArtifactRef>,
) -> bool {
    // Without the member artifact inventory there is no way to show that
    // the claimed support is independent of the unverified join.
    if set_sources.is_empty() {
        return false;
    }
    let mut checked = BTreeSet::new();
    let mut visiting = BTreeSet::new();
    let mut stack = vec![(claim, false)];
    while let Some((c, done)) = stack.pop() {
        if done {
            visiting.remove(&c.id);
            checked.insert(c.id);
            continue;
        }
        if checked.contains(&c.id) {
            continue;
        }
        // Shared ancestry is fine, a circular chain cannot independently
        // support itself. Require a named source on every terminal branch.
        if !visiting.insert(c.id) {
            return false;
        }
        stack.push((c, true));
        let sources = c.provenance.sources();
        if (sources.is_empty() && c.provenance.parents().is_empty())
            || sources.iter().any(|s| set_sources.contains(s))
        {
            return false;
        }
        for parent in c.provenance.parents() {
            match current.get(parent) {
                Some(&found) => stack.push((found, false)),
                None => return false,
            }
        }
    }
    true
}
