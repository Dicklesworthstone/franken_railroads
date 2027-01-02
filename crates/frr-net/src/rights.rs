//! BD-0040. The record view keeps legal entities, reporting populations,
//! physical connectivity and permission separate. No inferred corporate
//! succession or owner field is operating authority.
pub mod canada;
pub mod graph;
pub mod parity;
pub mod parties;
pub mod view;

// Consumers can supply a traversal window without taking a new edge
// to Gauge. Its constructor still refuses empty and reversed intervals.
pub use frr_claim::HalfOpenCivil;
use frr_claim::{AsOf, EvidenceRead, InformationCut, Membership, ValidWindow, covers, valid_at};
use frr_core::time::UtcMillis;
use frr_net_schema::NetTime;

/// The same knowledge cut applies to every candidate path. Window queries
/// evaluate each necessary predicate over the entire leg, never its start alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    At(UtcMillis),
    During(HalfOpenCivil),
}

#[derive(Clone, Copy)]
pub struct Cut<'a> {
    as_of: &'a AsOf,
    pub when: When,
    evidence: &'a dyn EvidenceRead,
}

impl<'a> Cut<'a> {
    pub fn record(as_of: &'a AsOf, when: When, evidence: &'a dyn EvidenceRead) -> Option<Self> {
        matches!(as_of.information(), InformationCut::TwinRecord).then_some(Self {
            as_of,
            when,
            evidence,
        })
    }

    fn membership(self, window: &ValidWindow) -> Membership {
        let anchor = self.as_of.anchor();
        let windows = std::slice::from_ref(window);
        match self.when {
            When::At(at) => valid_at(windows, at, anchor, self.evidence),
            When::During(leg) => covers(windows, leg, anchor, self.evidence),
        }
    }

    fn known(self, time: &NetTime) -> bool {
        time.recorded.first_known_at() <= self.as_of.cutoff()
            && time.first_known.retrieved_at <= self.as_of.cutoff()
    }

    fn at(self, time: &NetTime) -> Membership {
        if self.known(time) {
            self.membership(&time.valid.window)
        } else {
            Membership::Unresolved
        }
    }
}
