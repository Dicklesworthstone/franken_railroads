//! A frozen offer binds each covered date. A successful preflight is a
//! predicate receipt only. §29.7 still owns the send fence and authority.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{Blake3, time::CivilDate};
use serde::{Deserialize, Serialize};

use crate::{
    Applicability, ApplicabilityScope, DocketCursor, InstrumentRole, PredicateReceiptRef,
    PremiseRef, ProvisionRef, RegRefusal, RegimeBasis, RegimeVersion, RegisterRevision, RuleBook,
    bundle::Selection, receipt::premise,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MaterialChange {
    Authority,
    Scope,
    Conditions,
    PriceBasis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreflightVerdict {
    Admissible,
    Suspended { stale: Vec<PremiseRef> },
    NewDraftRequired { changed: Vec<MaterialChange> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreflightReceipt {
    pub draft_digest: Blake3,
    pub register_revision: RegisterRevision,
    pub docket_cursor: DocketCursor,
    /// One positive predicate for each resolved date in ascending date order.
    pub predicates: Vec<PredicateReceiptRef>,
    pub verdict: PreflightVerdict,
}

#[derive(Debug)]
struct BoundDate {
    version: RegimeVersion,
    selected: BTreeMap<ProvisionRef, Selection>,
}

#[derive(Debug)]
pub(crate) struct FrozenDraft {
    scope: ApplicabilityScope,
    dates: BTreeMap<CivilDate, BoundDate>,
}

fn changes(before: &Selection, after: &Selection, changed: &mut BTreeSet<MaterialChange>) {
    use MaterialChange::*;
    let old = &before.terms;
    let new = &after.terms;
    if before.role != after.role
        || (before.role != InstrumentRole::PriceBasis && before.law != after.law)
    {
        changed.insert(Authority);
    }
    if old.movement != new.movement
        || old.parties != new.parties
        || old.territory != new.territory
        || old.carrier_class != new.carrier_class
    {
        changed.insert(Scope);
    }
    if old.conditions != new.conditions {
        changed.insert(Conditions);
    }
    if old.price_basis != new.price_basis
        || (before.role == InstrumentRole::PriceBasis && before.law != after.law)
    {
        if cfg!(feature = "mut-silent-instrument-switch") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-silent-instrument-switch (replacing approved price basis)"
            );
        } else {
            changed.insert(PriceBasis);
        }
    }
}

impl RuleBook {
    /// Bind an already computed draft digest once. All dates must resolve
    /// under the same recorded cut. Failed freezes leave no partial binding.
    pub fn freeze_draft(
        &mut self,
        draft_digest: Blake3,
        scope: &ApplicabilityScope,
        performance_dates: &[CivilDate],
    ) -> Result<(), RegRefusal> {
        if self.drafts.contains_key(&draft_digest) {
            return Err(RegRefusal::new(None, "draft already bound"));
        }
        let scope = scope.normalized();
        let covered: BTreeSet<_> = performance_dates
            .iter()
            .copied()
            .chain(std::iter::once(scope.effective))
            .collect();
        let mut dates = BTreeMap::new();
        let current = self.current();
        for effective in covered {
            let daily = ApplicabilityScope {
                effective,
                ..scope.clone()
            };
            let result = current.assess(&daily, effective, RegimeBasis::Recorded);
            self.check_current_use(&result.version, current.register.as_of(), &current.cursor)?;
            dates.insert(
                effective,
                BoundDate {
                    version: result.version,
                    selected: result.selected,
                },
            );
        }
        self.drafts
            .insert(draft_digest, FrozenDraft { scope, dates });
        Ok(())
    }

    pub fn frozen_version(&self, draft: Blake3, at: CivilDate) -> Option<&RegimeVersion> {
        Some(&self.drafts.get(&draft)?.dates.get(&at)?.version)
    }

    /// Use the date of the current register for a replayable preflight.
    /// A caller admitting a later release must provide the later date to
    /// `preflight_on`, even when the register revision has not advanced.
    pub fn preflight(
        &self,
        draft_digest: Blake3,
        scope: &ApplicabilityScope,
        register_revision: RegisterRevision,
        docket_cursor: &DocketCursor,
    ) -> PreflightReceipt {
        self.preflight_on(
            draft_digest,
            scope,
            register_revision,
            docket_cursor,
            self.current().register.as_of(),
        )
    }

    pub fn preflight_on(
        &self,
        draft_digest: Blake3,
        scope: &ApplicabilityScope,
        register_revision: RegisterRevision,
        docket_cursor: &DocketCursor,
        today: CivilDate,
    ) -> PreflightReceipt {
        let current = self.current();
        let mut stale = BTreeSet::new();
        let mut changed = BTreeSet::new();
        let mut predicates = vec![];
        if register_revision != current.revision {
            stale.insert(premise("register revision"));
        }
        if *docket_cursor != current.cursor {
            stale.insert(premise("docket cursor"));
        }
        if today < current.register.as_of() {
            stale.insert(premise("current cut"));
        }

        if let Some(draft) = self.drafts.get(&draft_digest) {
            if draft.scope != scope.normalized() {
                changed.insert(MaterialChange::Scope);
            }
            // Re-evaluate exactly what was approved. A caller cannot narrow
            // the dates or supply a substitute instrument at release.
            for (&date, frozen) in &draft.dates {
                let now = current.assess(&frozen.version.scope, date, RegimeBasis::Recorded);
                stale.extend(now.missing);
                if now.outside {
                    changed.insert(MaterialChange::Scope);
                }
                if !now.inactive.is_empty() {
                    changed.insert(MaterialChange::Authority);
                }
                for id in now.version.instruments.iter().chain(&now.inactive) {
                    if let Err(reason) = current.register.check_review(*id, today) {
                        stale.extend(reason.missing);
                    }
                }
                // A replacement does not erase an outstanding review on
                // the instrument the principal originally saw.
                for &id in &frozen.version.instruments {
                    if current.register.pending_actions(id, today).next().is_some() {
                        stale.insert(premise("docket review"));
                    }
                }
                if let Applicability::Applies { proof } = now.applicability {
                    predicates.push(proof);
                    if !frozen.selected.keys().eq(now.selected.keys()) {
                        changed.insert(MaterialChange::Authority);
                    }
                    for (slot, new) in &now.selected {
                        if let Some(old) = frozen.selected.get(slot) {
                            changes(old, new, &mut changed);
                        }
                    }
                }
            }
        } else {
            stale.insert(premise("draft digest"));
        }
        let verdict = if !stale.is_empty() {
            PreflightVerdict::Suspended {
                stale: stale.into_iter().collect(),
            }
        } else if !changed.is_empty() {
            PreflightVerdict::NewDraftRequired {
                changed: changed.into_iter().collect(),
            }
        } else {
            PreflightVerdict::Admissible
        };
        PreflightReceipt {
            draft_digest,
            register_revision: current.revision,
            docket_cursor: current.cursor,
            predicates,
            verdict,
        }
    }
}
