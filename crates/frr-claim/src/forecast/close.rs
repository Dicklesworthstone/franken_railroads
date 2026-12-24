//! BD-0022.2. Close can only resolve a registered forecast against the
//! service's frozen Waybill cut. Neither a score nor an outcome is an input.
mod acquisition;
mod contract;
mod persist;
mod receipt;
#[cfg(test)]
mod tests;

pub use acquisition::*;
pub use contract::*;
pub use persist::*;
pub use receipt::*;

use super::{
    Claim, ClaimRefusal, ClockWitnessPort, ComparatorStatus, Eligibility, ForecastLedger,
    ForecastRef, ForecastRegistration, RosterItem, SlotFault, UtcMillis, bad_cut, integrity,
    issuance,
};
use crate::{
    Availability, CalibrationStatus, EvidenceClass, EvidenceRole, Plane, RoleBinding,
    ScoreReceiptRef, VintageRef,
    score::{IssuedForm, Outcome, Score, paired_skill},
    source_release,
};
use frr_core::{
    ids::{AnchorRef, ClaimId},
    refusal::RefusalCode,
};
use std::collections::BTreeMap;

fn registered(code: u16) -> Result<RefusalCode, ClaimRefusal> {
    RefusalCode::from_registered(code).ok_or_else(|| {
        ClaimRefusal::pending_cv6(format!("missing forecast disposition code RC-{code}"))
    })
}

/// All arms in the transaction use one release selection. No arm can
/// substitute a later release or change its scoring parameters at close.
struct Context<'a, R> {
    reader: &'a R,
    contract: &'a ResolutionContract,
    snapshot: &'a Acquisition,
    deadline: UtcMillis,
    revision: Option<VintageRef>,
    selection: acquisition::Selection,
}

impl<R: ResolutionRead> Context<'_, R> {
    fn claim(&self, id: ClaimId) -> Result<&Claim<R::Quantity>, ClaimRefusal> {
        let claim = self.reader.claim(id).ok_or_else(integrity)?;
        claim.verify_id()?;
        if claim.id() != id
            || self.reader.evidence().claim(id).map_err(|_| integrity())? != claim.canonical()
        {
            return Err(integrity());
        }
        Ok(claim)
    }

    fn qualified(&self, claim: &Claim<R::Quantity>) -> bool {
        let CalibrationStatus::Qualified { receipt } = claim.calibration() else {
            return true;
        };
        let ev = self.reader.evidence();
        let ledger = self.snapshot.ledger;
        ev.qualification_status(claim.id(), ledger) == Some(claim.calibration())
            && ev
                .qualification_at(claim.id(), ledger)
                .is_some_and(|record| {
                    record.receipt == receipt
                        && record.request.expected_scope == *claim.scope()
                        && !record.unresolved_sensitivity
                        && record
                            .expires_at
                            .is_none_or(|expiry| self.deadline < expiry)
                })
    }

    fn outcome(
        &self,
        item: &RosterItem,
        release: Release,
    ) -> Result<&Claim<R::Quantity>, ClaimRefusal> {
        let ReleaseContent::Observation(id) = release.content else {
            return Err(integrity());
        };
        let c = self.claim(id)?;
        let target = item.terms.target;
        let expected = self.contract;
        if c.scope().estimand() != target.estimand
            || *c.scope().support() != target.support
            || release.segment != target.series_segment
            || c.scope().vintage() != release.vintage
            || c.unit() != expected.unit
            || *c.additivity() != expected.basis
        {
            return Err(ClaimRefusal::pending_cv6(
                "outcome definition, support, segment, vintage or basis mismatch",
            ));
        }
        let monitor = RoleBinding::Assigned {
            role: EvidenceRole::Monitor,
            plan: expected.monitor_plan,
            slice: expected.monitor_slice,
        };
        if c.scope().role() != &monitor {
            return Err(ClaimRefusal::pending_cv6(
                "outcome lacks the registered Monitor plan and slice",
            ));
        }
        if c.class() == EvidenceClass::Synthetic {
            return Err(ClaimRefusal::registered_by_code(
                254,
                "Synthetic offered as real",
                "synthetic release cannot resolve a Monitor outcome",
                "frr-claim::forecast::close",
            ));
        }
        if c.plane() != Plane::Record
            || c.availability() != Availability::Current
            || !matches!(
                c.class(),
                EvidenceClass::Reported | EvidenceClass::Measured | EvidenceClass::Derived
            )
            || c.clocks().record().first_known_at() > self.deadline
            || c.clocks().publication().and_then(|s| s.released) != Some(release.published)
        {
            return Err(bad_cut());
        }
        let ev = self.reader.evidence();
        let source = source_release(release.digest, ev)?;
        let members = |key| ev.read_set_members(key).ok_or_else(bad_cut);
        let inputs = members(c.provenance().used_inputs())?;
        let published = members(source)?;
        let eligible = ev
            .resolved_cut_eligible(self.snapshot.cut)
            .ok_or_else(bad_cut)?;
        let provenance = ev
            .resolved_cut(c.provenance().cut())
            .map_err(|_| bad_cut())?;
        if published.is_empty()
            || !published.is_subset(&inputs)
            || !inputs.is_subset(&eligible)
            || provenance.roles() != Some(expected.monitor_plan)
            || provenance.as_of().cutoff() > self.deadline
            || provenance.verify_id(c.provenance().cut()).is_err()
        {
            return Err(bad_cut());
        }
        Ok(c)
    }

    fn score(
        &self,
        entry: &ForecastRegistration,
        issued: &Claim<R::Quantity>,
        realized: Outcome<R::Quantity>,
    ) -> Result<Score, ClaimRefusal> {
        let request = entry.record.request();
        let rule = self
            .reader
            .rule(request.terms.score)
            .ok_or_else(integrity)?;
        let law = self.reader.law(entry.forecast);
        let (bytes, prediction) = issuance::bind(request, issued, law, rule)?;
        if entry.record.prediction() != bytes
            || issued.unit() != self.contract.unit
            || issued.additivity() != &self.contract.basis
        {
            return Err(integrity());
        }
        // A valid observed index alone cannot prove that every probability
        // in the issued law corresponds to exactly one enrolled class.
        if let (OutcomeSpace::Classes(order), Some(IssuedForm::Classes(masses))) =
            (&self.contract.observation, law)
            && order.len() != masses.len()
        {
            return Err(ClaimRefusal::pending_cv6(
                "issued class count differs from the registered observation space",
            ));
        }
        prediction.score(realized).map_err(|e| {
            ClaimRefusal::pending_cv6(format!("cannot score registered outcome: {e:?}"))
        })
    }

    fn decision(
        &self,
        item: &RosterItem,
        entry: &ForecastRegistration,
        eligibility: Eligibility,
        original: Option<ClaimId>,
    ) -> Result<Decision, ClaimRefusal> {
        if eligibility != Eligibility::Eligible {
            return Ok(Decision::Ineligible(registered(861)?));
        }
        let issued = self.claim(entry.record.request().claim)?;
        if !self.qualified(issued) {
            return Ok(Decision::Ineligible(registered(845)?));
        }
        let release = match self.selection.winner {
            Ok(row) => row,
            Err(reason) => return Ok(Decision::Missing(reason)),
        };
        let outcome = self.outcome(item, release)?;
        if !self.qualified(outcome) {
            return Ok(Decision::Ineligible(registered(845)?));
        }
        // Corrections without a rescore still have to be valid observations.
        let realized = self.contract.observation.observed(outcome.value())?;
        let observed = Observation {
            outcome: outcome.id(),
            release: release.digest,
            vintage: release.vintage,
            monitor: *outcome.scope().role(),
        };
        if let Some(prior) = original {
            if outcome.supersedes() != Some(prior) || outcome.id() == prior {
                return Err(ClaimRefusal::pending_cv6(
                    "revision does not correct the original outcome",
                ));
            }
            if self.rescore().is_none() {
                return Ok(Decision::RevisionOnly(observed));
            }
        }
        Ok(Decision::Scored {
            observed,
            score: self.score(entry, issued, realized)?,
        })
    }

    fn rescore(&self) -> Option<RescorePlan> {
        self.contract
            .rescore
            .filter(|p| Some(p.vintage) == self.revision)
    }
}

fn pair(candidate: &CloseRecord, baseline: &CloseRecord) -> Result<PairDisposition, ClaimRefusal> {
    // The durable close can predate a recovered witness attachment.
    if baseline.eligibility != Eligibility::Eligible {
        return Ok(PairDisposition::ComparatorIneligible(baseline.eligibility));
    }
    let (
        Decision::Scored {
            observed: left,
            score: a,
        },
        Decision::Scored {
            observed: right,
            score: b,
        },
    ) = (&candidate.decision, &baseline.decision)
    else {
        return Ok(PairDisposition::NoMatchedOutcome);
    };
    if left != right
        || candidate.acquisition != baseline.acquisition
        || candidate.cut != baseline.cut
        || candidate.ledger != baseline.ledger
    {
        return Ok(PairDisposition::NoMatchedOutcome);
    }
    let key = (candidate.key(), baseline.key(), left.outcome);
    let skill = paired_skill(
        &BTreeMap::from([(key, a.loss)]),
        &BTreeMap::from([(key, b.loss)]),
    )
    .map_err(|e| ClaimRefusal::pending_cv6(format!("cannot score registered pair: {e:?}")))?
    .skill;
    Ok(PairDisposition::Paired {
        candidate: a.loss,
        comparator: b.loss,
        skill,
    })
}

impl<S: CloseAppend, C: ClockWitnessPort> ForecastLedger<S, C> {
    pub fn disposition(&self, key: CloseKey) -> Option<&CloseRecord> {
        self.slots.closed(key)
    }

    pub fn close(
        &mut self,
        forecast: ForecastRef,
        acquisition: AnchorRef,
    ) -> Result<Resolution, ClaimRefusal> {
        let Some(record) = self.commit(forecast, acquisition, None)? else {
            return Ok(Resolution::Pending);
        };
        record.resolution().ok_or_else(integrity)
    }

    /// Record a correction without rewriting the primary. Only a named
    /// rescore vintage obtains a new score, on its own registered track.
    pub fn revise(
        &mut self,
        forecast: ForecastRef,
        acquisition: AnchorRef,
        vintage: VintageRef,
    ) -> Result<RevisionReceipt, ClaimRefusal> {
        self.commit(forecast, acquisition, Some(vintage))?
            .and_then(CloseRecord::revision)
            .ok_or_else(|| ClaimRefusal::pending_cv6("revision not yet due"))
    }

    fn authorized(
        &self,
        forecast: ForecastRef,
    ) -> Result<(&RosterItem, &ResolutionContract), ClaimRefusal> {
        let item = self.roster.get(&forecast.slot).ok_or_else(integrity)?;
        let reader = self.slots.reader();
        let contract = reader
            .contract(item.terms.resolution)
            .ok_or_else(integrity)?;
        if contract.contract_ref() != item.terms.resolution {
            return Err(integrity());
        }
        if contract.service != reader.service() {
            return Err(ClaimRefusal::pending_cv6(
                "only the registered resolution service may close",
            ));
        }
        if self
            .registration(forecast.slot)
            .is_none_or(|r| r.forecast != forecast)
        {
            return Err(integrity());
        }
        contract.validate(item.period_start, item.track)?;
        Ok((item, contract))
    }

    // Both an ordinary retry and a losing compare-and-append return this
    // same row. Neither requires the prediction to be materialized again.
    fn recover(
        &mut self,
        forecast: ForecastRef,
        key: CloseKey,
        item: RosterItem,
    ) -> Result<Option<&CloseRecord>, ClaimRefusal> {
        let winner = self.slots.closed(key).ok_or_else(integrity)?;
        if winner.forecast != forecast {
            return Err(integrity());
        }
        // A retry can report new evidence only for this exact cut. Losing
        // access to its input files never revokes the persisted disposition.
        let reader = self.slots.reader();
        if let Some(snapshot) =
            reader.acquisition(item.terms.target, item.terms.resolution, key.revision)
            && winner.same_snapshot(snapshot)
            && let Some(contract) = reader.contract(item.terms.resolution)
            && let Ok(findings) = snapshot.findings(contract, winner.deadline, reader.evidence())
        {
            let conflicts = winner.discrepancies(&findings);
            if !conflicts.is_empty() {
                self.slots.review(conflicts).map_err(SlotFault::refusal)?;
            }
        }
        self.slots.closed(key).map(Some).ok_or_else(integrity)
    }

    fn commit(
        &mut self,
        forecast: ForecastRef,
        acquisition: AnchorRef,
        revision: Option<VintageRef>,
    ) -> Result<Option<&CloseRecord>, ClaimRefusal> {
        let (item, contract) = self.authorized(forecast)?;
        let item = *item;
        let key = CloseKey {
            slot: forecast.slot,
            revision,
        };
        if self.slots.closed(key).is_some() {
            return self.recover(forecast, key, item);
        }
        let reader = self.slots.reader();
        let ev = reader.evidence();
        let observed = ev.anchor_time(acquisition).ok_or_else(bad_cut)?;
        if observed < contract.deadline {
            return Ok(None);
        }
        let snapshot = reader
            .acquisition(item.terms.target, item.terms.resolution, revision)
            .ok_or_else(bad_cut)?;
        if acquisition != snapshot.anchor {
            return Err(bad_cut());
        }
        let (rule, deadline) = match revision {
            None => (contract.vintage, contract.deadline),
            Some(vintage) => {
                let deadline = match contract.rescore.filter(|p| p.vintage == vintage) {
                    Some(plan) => plan.deadline,
                    None => ev
                        .resolved_cut(snapshot.cut)
                        .map_err(|_| bad_cut())?
                        .as_of()
                        .cutoff(),
                };
                if deadline <= contract.deadline {
                    return Err(bad_cut());
                }
                (VintageRule::Mature(vintage), deadline)
            }
        };
        if observed < deadline {
            return Ok(None);
        }
        let selection = snapshot.select(contract, rule, deadline, ev)?;
        let context = Context {
            reader,
            contract,
            snapshot,
            deadline,
            revision,
            selection,
        };
        let batch = self.prepare(forecast, &context)?;
        match self.slots.append_close(batch) {
            Ok(()) => {}
            Err(SlotFault::StaleExpected { .. } | SlotFault::KeyConflict)
                if self.slots.closed(key).is_some() =>
            {
                return self.recover(forecast, key, item);
            }
            Err(fault) => return Err(fault.refusal()),
        }
        self.slots.closed(key).map(Some).ok_or_else(integrity)
    }

    fn prepare(
        &self,
        forecast: ForecastRef,
        context: &Context<'_, S::Reader>,
    ) -> Result<CloseBatch, ClaimRefusal> {
        let expected = |slot| ExpectedSlot::at(slot, self.registration(slot));
        let registration = expected(forecast.slot);
        let candidate = self.arm(forecast, context, false)?;
        let mut batch = CloseBatch {
            expected: vec![registration],
            discrepancies: candidate.discrepancies(&context.selection.findings),
            candidate,
            baseline: None,
        };
        let item = self.roster.get(&forecast.slot).ok_or_else(integrity)?;
        let Some(slot) = item.terms.baseline else {
            return Ok(batch);
        };
        if matches!(batch.candidate.decision, Decision::RevisionOnly(_)) {
            return Ok(batch);
        }
        batch.expected.push(expected(slot));
        let disposition = if batch.candidate.eligibility != Eligibility::Eligible
            || matches!(batch.candidate.decision, Decision::Ineligible(_))
        {
            PairDisposition::CandidateIneligible
        } else if context.revision.is_some()
            && let Some(old) = self
                .disposition(CloseKey::primary(forecast.slot))
                .and_then(|r| r.pair.as_ref())
            && !matches!(old.disposition, PairDisposition::Paired { .. })
        {
            old.disposition.clone()
        } else {
            match self.comparator(forecast)? {
                ComparatorStatus::Standalone => return Err(integrity()),
                ComparatorStatus::Unfilled(_) => PairDisposition::ComparatorAbsent,
                ComparatorStatus::Ineligible(_, why)
                    if !(why == Eligibility::Late
                        && cfg!(feature = "mut-epi13-pair-on-late-comparator")) =>
                {
                    PairDisposition::ComparatorIneligible(why)
                }
                ComparatorStatus::Eligible(other) | ComparatorStatus::Ineligible(other, _) => {
                    let key = CloseKey {
                        slot,
                        revision: context.revision,
                    };
                    let baseline = if let Some(row) = self.disposition(key) {
                        if row.forecast != other {
                            return Err(integrity());
                        }
                        row
                    } else {
                        batch.baseline.insert(self.arm(other, context, true)?)
                    };
                    if baseline.same_snapshot(context.snapshot) {
                        batch
                            .discrepancies
                            .extend(baseline.discrepancies(&context.selection.findings));
                    }
                    pair(&batch.candidate, baseline)?
                }
            }
        };
        batch.candidate.pair = Some(PairReceipt {
            comparator: slot,
            disposition,
        });
        Ok(batch)
    }

    fn arm(
        &self,
        forecast: ForecastRef,
        context: &Context<'_, S::Reader>,
        baseline: bool,
    ) -> Result<CloseRecord, ClaimRefusal> {
        let item = self.roster.get(&forecast.slot).ok_or_else(integrity)?;
        let entry = self.registration(forecast.slot).ok_or_else(integrity)?;
        if baseline {
            context.contract.validate(item.period_start, item.track)?;
        }
        let mut eligibility = self.eligibility(forecast);
        let cutoff = match context.contract.track {
            TrackKind::Diagnostic { cutoff } => {
                if item.terms.baseline.is_some() {
                    return Err(ClaimRefusal::pending_cv6(
                        "diagnostic slot cannot supply a primary pair",
                    ));
                }
                if matches!(eligibility, Eligibility::Eligible | Eligibility::Late)
                    && let Some(witness) = &entry.witness
                {
                    eligibility = witness.eligibility(forecast, cutoff);
                }
                cutoff
            }
            _ => item.period_start,
        };
        if entry.committed_at.first_known_at() >= cutoff && eligibility == Eligibility::Eligible {
            eligibility = Eligibility::Late;
        }
        if baseline
            && eligibility == Eligibility::Late
            && cfg!(feature = "mut-epi13-pair-on-late-comparator")
        {
            eprintln!("MUTANT_ACTIVATED: mut-epi13-pair-on-late-comparator");
            eligibility = Eligibility::Eligible;
        }
        let original = context
            .revision
            .map(|vintage| self.original(forecast, vintage))
            .transpose()?;
        let decision = context.decision(item, entry, eligibility, original.map(|(id, _)| id))?;
        if original.is_some()
            && !matches!(
                decision,
                Decision::RevisionOnly(_) | Decision::Scored { .. }
            )
        {
            return Err(ClaimRefusal::pending_cv6(
                "no eligible revision on the pinned cut",
            ));
        }
        let snapshot = context.snapshot;
        Ok(CloseRecord {
            forecast,
            committed_at: entry.committed_at,
            witness: entry.witness.clone(),
            eligibility,
            acquisition: snapshot.anchor,
            cut: snapshot.cut,
            ledger: snapshot.ledger,
            deadline: context.deadline,
            retired: snapshot.retired,
            publisher_order: snapshot.publisher_order.clone(),
            releases: context.selection.findings.clone(),
            track: context.rescore().map_or(item.track, |p| p.track),
            kind: context.contract.track,
            original: original.map(|(_, receipt)| receipt),
            decision,
            pair: None,
        })
    }

    fn original(
        &self,
        forecast: ForecastRef,
        vintage: VintageRef,
    ) -> Result<(ClaimId, ScoreReceiptRef), ClaimRefusal> {
        let prior = self
            .disposition(CloseKey::primary(forecast.slot))
            .ok_or_else(integrity)?;
        if prior.forecast == forecast
            && prior.observation().is_some_and(|o| o.vintage != vintage)
            && let Some(Resolution::Scored { outcome, receipt }) = prior.resolution()
        {
            Ok((outcome, receipt))
        } else {
            Err(ClaimRefusal::pending_cv6(
                "revision requires a scored primary with a different vintage",
            ))
        }
    }
}
