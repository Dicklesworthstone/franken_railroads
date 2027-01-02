//! The v1 schema carries a vector of counts. Preserve its wire format and
//! bind each row's full scope and decisions to the existing Merkle root.
use std::collections::BTreeMap;

use frr_net_schema::{
    LinkageDenominators, LinkedObject,
    opening::{CrossingRead, LinkageRead},
};

use super::{Decision, Fault, Observation, Scope, Witness, inventory::Authorized};
use crate::facility::RecordProjection;

const KINDS: [LinkedObject; 4] = [
    LinkedObject::Crossing,
    LinkedObject::Milepost,
    LinkedObject::Bridge,
    LinkedObject::Yard,
];

fn zero(object: LinkedObject) -> LinkageDenominators {
    LinkageDenominators {
        object,
        enumerated: 0,
        eligible: 0,
        uniquely_linked: 0,
        ambiguous: 0,
        unmatched: 0,
        excluded: Vec::new(),
        precision: None,
    }
}

pub(crate) fn unobserved() -> Vec<LinkageDenominators> {
    KINDS.map(zero).into()
}

/// Check both identities without wrapping, including untrusted wire counts.
/// A separately drawn precision sample never removes unresolved outcomes.
pub fn balanced(d: &LinkageDenominators) -> bool {
    let excluded = d
        .excluded
        .iter()
        .try_fold(0u32, |a, (_, b)| a.checked_add(*b));
    excluded.and_then(|n| d.enumerated.checked_sub(n)) == Some(d.eligible)
        && d.excluded.windows(2).all(|w| w[0].0 < w[1].0)
        && d.excluded.iter().all(|x| x.1 != 0)
        && d.uniquely_linked
            .checked_add(d.ambiguous)
            .and_then(|n| n.checked_add(d.unmatched))
            == Some(d.eligible)
        && d.precision.as_ref().is_none_or(|p| {
            p.drawn <= d.uniquely_linked
                && [p.correct, p.wrong_link, p.wrong_track, p.unresolved]
                    .into_iter()
                    .try_fold(0u32, u32::checked_add)
                    == Some(p.drawn)
        })
}

pub(super) type Groups = BTreeMap<(LinkedObject, Scope), Vec<Observation>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stratum {
    /// None means no inventory of this kind was supplied.
    pub scope: Option<Scope>,
    pub observations: Vec<Observation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedRecord {
    record: RecordProjection,
    groups: Vec<Stratum>,
    crossings: Option<CrossingRead>,
}

impl LinkedRecord {
    pub fn record(&self) -> &RecordProjection {
        &self.record
    }
    pub fn strata(&self) -> impl ExactSizeIterator<Item = (&LinkageDenominators, &Stratum)> {
        self.record.receipt.linkage.iter().zip(&self.groups)
    }
}

fn count(kind: LinkedObject, rows: &[Observation]) -> Result<LinkageDenominators, Fault> {
    let mut d = zero(kind);
    d.enumerated = u32::try_from(rows.len()).map_err(|_| Fault::Overflow)?;
    let mut excluded = BTreeMap::new();
    for row in rows {
        match row.decision {
            Decision::Unique => d.uniquely_linked += 1,
            Decision::Ambiguous => d.ambiguous += 1,
            Decision::Unmatched => d.unmatched += 1,
            Decision::Excluded(reason) => {
                *excluded.entry(reason).or_insert(0) += 1;
                continue;
            }
        }
        d.eligible += 1;
    }
    d.excluded = excluded.into_iter().collect();
    Ok(d)
}

fn field(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend((bytes.len() as u64).to_be_bytes());
    out.extend(bytes);
}

fn commit(out: &mut Vec<u8>, row: &Observation) {
    // The original row hash fixes the submitted position, geometry and ID.
    out.extend(row.row.as_bytes());
    match row.decision {
        Decision::Unique => out.push(0),
        Decision::Ambiguous => out.push(1),
        Decision::Unmatched => out.push(2),
        Decision::Excluded(reason) => out.extend([3, reason as u8]),
    }
    match row.witness {
        Witness::Crossing { position, .. } => out.extend([0, position as u8]),
        Witness::Yard {
            within_twice_mm,
            length,
            ..
        } => {
            out.push(1);
            out.extend(within_twice_mm.to_be_bytes());
            out.extend(length.get().to_be_bytes());
        }
    }
    out.extend((row.candidates.len() as u64).to_be_bytes());
    for c in &row.candidates {
        field(out, &c.point.canonical_bytes());
        out.extend(c.distance.get().to_be_bytes());
    }
}

impl LinkedRecord {
    pub(crate) fn opening(&self) -> LinkageRead {
        let mut out = Vec::new();
        for (d, group) in self.strata() {
            out.extend([d.object as u8, u8::from(group.scope.is_some())]);
            if let Some(scope) = &group.scope {
                field(&mut out, &scope.release.canonical_bytes());
                out.extend([scope.country.code(), u8::from(scope.state.is_some())]);
                if let Some(state) = &scope.state {
                    field(&mut out, state.as_bytes());
                }
                field(&mut out, scope.region.0.as_bytes());
                out.extend(d.enumerated.to_be_bytes());
                for row in &group.observations {
                    commit(&mut out, row);
                }
            }
        }
        LinkageRead {
            crossings: self.crossings.clone(),
            strata: out,
        }
    }
}

pub(super) fn finish(
    mut record: RecordProjection,
    groups: Groups,
    inventory: Option<&Authorized<'_>>,
) -> Result<LinkedRecord, Fault> {
    let mut ordered = groups.into_iter().peekable();
    let mut strata = Vec::new();
    let mut counts = Vec::new();
    for kind in KINDS {
        let before = strata.len();
        while let Some(((_, scope), mut observations)) = ordered.next_if(|((k, _), _)| *k == kind) {
            observations.sort_by_key(|row| row.row);
            counts.push(count(kind, &observations)?);
            strata.push(Stratum {
                scope: Some(scope),
                observations,
            });
        }
        if strata.len() == before {
            counts.push(zero(kind));
            strata.push(Stratum {
                scope: None,
                observations: Vec::new(),
            });
        }
    }
    record.receipt.linkage = counts;
    // admitted_inputs remains the exact NARN release-set manifest.
    let crossings = inventory.map(|pin| {
        record.receipt.snapshots.push(pin.release.snapshot);
        record.receipt.snapshots.sort();
        record.receipt.snapshots.dedup();
        CrossingRead {
            admission: pin.admission.0,
            release: pin.release.canonical_bytes(),
        }
    });
    let mut linked = LinkedRecord {
        record,
        groups: strata,
        crossings,
    };
    linked.record.receipt.merkle_root = linked.opening().root(linked.record.receipt.merkle_root);
    Ok(linked)
}
