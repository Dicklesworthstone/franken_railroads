//! Brake compliance in the yard. Train Sheet supplies the current consist
//! and pressure state. Only the former belongs in this compliance decision.
//! Rule Book supplies the applicable obligations and any admitted carryover.
use super::*;
use crate::work::{Activity, elapsed, facts};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestedScope {
    WholeConsist,
    Blocks(Vec<BlockId>),
    Cars(Vec<EntityKey>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestResult {
    Pass,
    Fail { cars: Vec<EntityKey> },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrakeTestRecord {
    pub id: BrakeTestId,
    pub kind: BrakeTestKind,
    pub scope: TestedScope,
    pub result: TestResult,
    pub role: QualifiedRoleRef,
    pub location: YardId,
    pub key: EventKey,
    pub evidence: EvidenceRef,
    pub tested: ConsistRevision,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrakeTestKind {
    Rule(BrakeTestRuleRef),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrakeReadiness {
    pub id: BrakeReadinessId,
    pub consist: ConsistRevision,
    pub obligations: Vec<(ObligationRef, Discharge)>,
    pub at: EventKey,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discharge {
    ByTest(BrakeTestId),
    ByCarryover {
        record: BrakeTestId,
        rule: BrakeTestRuleRef,
    },
    Exception(ExceptionRef),
    Open,
}

/// One resolved clause for this departure, including time, distance, power,
/// interchange and off-air decisions made outside the yard. Neither permission
/// is inferred from a past pass. The reference profile is synthetic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrakeRequirement {
    pub obligation: ObligationRef,
    pub scope: TestedScope,
    pub test: BrakeTestRuleRef,
    pub role: QualifiedRoleRef,
    pub carryover: Option<(BrakeTestId, BrakeTestRuleRef)>,
    pub exception: Option<ExceptionRef>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Manifest {
    revision: ConsistRevision,
    cars: Vec<(EntityKey, Option<BlockId>)>,
}

fn distinct<T: Ord>(values: &[T]) -> bool {
    !values.is_empty() && values.iter().collect::<BTreeSet<_>>().len() == values.len()
}

impl Manifest {
    fn covered(&self, scope: &TestedScope) -> Result<Vec<EntityKey>, YardFault> {
        let bad = YardFault::MissingBrakeEvidence;
        let mut result = Vec::new();
        match scope {
            TestedScope::WholeConsist => result.extend(self.cars.iter().map(|p| p.0)),
            TestedScope::Cars(ids) => {
                if !distinct(ids) {
                    return Err(bad);
                }
                result.extend(self.cars.iter().filter(|p| ids.contains(&p.0)).map(|p| p.0));
                if result.len() != ids.len() {
                    return Err(bad);
                }
            }
            TestedScope::Blocks(ids) => {
                if !distinct(ids) {
                    return Err(bad);
                }
                for &id in ids {
                    let mut block = self
                        .cars
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p.1 == Some(id));
                    let (mut pos, _) = block.next().ok_or(bad.clone())?;
                    for (i, _) in block {
                        if i != pos + 1 {
                            return Err(bad);
                        }
                        pos = i;
                    }
                }
                result.extend(
                    self.cars
                        .iter()
                        .filter(|p| p.1.is_some_and(|id| ids.contains(&id)))
                        .map(|p| p.0),
                );
            }
        }
        if result.is_empty() {
            return Err(bad);
        }
        Ok(result)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TestJob {
    run: ServiceRun,
    manifest: Manifest,
    id: BrakeTestId,
    start: Tick,
    end: Tick,
    record: Option<BrakeTestRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Decision {
    run: ServiceRun,
    manifest: Manifest,
    requirements: Vec<BrakeRequirement>,
    release: BrakeReadiness,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Testing {
    running: BTreeMap<JobToken, TestJob>,
    records: BTreeMap<BrakeTestId, (BrakeTestRecord, Manifest)>,
    pending: BTreeMap<BrakeReadinessId, Decision>,
    decisions: BTreeMap<BrakeReadinessId, Decision>,
    ready: BTreeMap<ServiceRun, BrakeReadinessId>,
}

impl YardState {
    pub(crate) fn invalidate_release(&mut self, run: ServiceRun) {
        self.brakes.ready.remove(&run);
        self.brakes.pending.retain(|_, d| d.run != run);
    }

    fn manifest(&self, input: &dyn YardInputs, run: ServiceRun) -> Result<Manifest, YardFault> {
        let bad = YardFault::MissingBrakeEvidence;
        let revision = input.train_consist(run).ok_or(bad.clone())?;
        let track = *self.assembly.departures.get(&run).ok_or(bad.clone())?;
        let slot = &self.tracks[self.track_slot(track)?];
        if self.track_spec(track)?.role != TrackRole::Departure
            || self.assembling(run)
            || slot.reserved_by.is_some()
            || revision.train.kind().code() != 2
            || !distinct(&slot.cars)
        {
            return Err(bad);
        }
        let mut cars = Vec::new();
        for &car in &slot.cars {
            let f = facts(self, input, car)?;
            if f.mechanical != MechanicalDisposition::InService {
                return Err(YardFault::InvalidCar { car });
            }
            cars.push((car, f.block));
        }
        Ok(Manifest { revision, cars })
    }

    pub fn brake_test(&self, id: BrakeTestId) -> Option<&BrakeTestRecord> {
        self.brakes.records.get(&id).map(|p| &p.0)
    }

    pub fn readiness(&self, id: BrakeReadinessId) -> Option<&BrakeReadiness> {
        self.brakes.decisions.get(&id).map(|d| &d.release)
    }

    pub(crate) fn testing(&self, run: ServiceRun) -> bool {
        self.brakes.running.values().any(|job| job.run == run)
    }

    /// Book real server time before the result is known. The record arrives
    /// separately and is checked against the actual completion key.
    pub fn start_air_test(
        &self,
        input: &dyn YardInputs,
        at: EventKey,
        outbound: ServiceRun,
        id: BrakeTestId,
    ) -> Result<(Self, YardOutputs), YardFault> {
        self.check_phase(at)?;
        if self.brakes.records.contains_key(&id)
            || self
                .brakes
                .running
                .values()
                .any(|j| j.run == outbound || j.id == id)
        {
            return Err(YardFault::InvalidState);
        }
        let manifest = self.manifest(input, outbound)?;
        let tested = manifest.revision;
        let mut state = self.clone();
        let mut out = YardOutputs::default();
        let done = state.work.issue()?;
        let end = state.book(Activity::AirTest, tested.train, at.t, done, &[])?;
        for &(car, _) in &manifest.cars {
            state
                .visits
                .get_mut(&car)
                .ok_or(YardFault::InvalidCar { car })?
                .through(Stage::AwaitDeparture, at.t)?;
        }
        state.begin(done, None, None, &mut out)?;
        state.invalidate_release(outbound);
        state.brakes.running.insert(
            done,
            TestJob {
                run: outbound,
                manifest,
                id,
                start: at.t,
                end,
                record: None,
            },
        );
        out.schedule.push((
            end,
            Phase::Yard,
            at.target,
            YardEvent::AirTestDone {
                outbound,
                done,
                tested,
                result: id,
            },
        ));
        Ok((state, out))
    }

    /// Stage evidence without authorizing departure or claiming test completion.
    pub fn supply_test(
        &mut self,
        done: JobToken,
        record: BrakeTestRecord,
    ) -> Result<(), YardFault> {
        let job = self
            .brakes
            .running
            .get_mut(&done)
            .ok_or(YardFault::UnissuedToken { token: done })?;
        if job.record.is_some()
            || job.id != record.id
            || record.location != self.spec
            || record.key.t != job.end
            || job.manifest.revision != record.tested
            || record.key.phase != Phase::Yard
        {
            return Err(YardFault::MissingBrakeEvidence);
        }
        let covered = job.manifest.covered(&record.scope)?;
        if let TestResult::Fail { cars } = &record.result
            && (!distinct(cars) || cars.iter().any(|c| !covered.contains(c)))
        {
            return Err(YardFault::MissingBrakeEvidence);
        }
        job.record = Some(record);
        Ok(())
    }

    /// Attach Rule Book's complete, dated obligations for one proposed release.
    /// Resolve them against committed evidence now and at TrainReady.
    pub fn plan_readiness(
        &mut self,
        input: &dyn YardInputs,
        outbound: ServiceRun,
        requirements: Vec<BrakeRequirement>,
        release: BrakeReadiness,
    ) -> Result<YardEvent, YardFault> {
        self.check_phase(release.at)?;
        let id = release.id;
        if self.brakes.pending.contains_key(&id) || self.brakes.decisions.contains_key(&id) {
            return Err(YardFault::InvalidState);
        }
        let manifest = self.manifest(input, outbound)?;
        let checked = manifest.revision;
        let decision = Decision {
            run: outbound,
            manifest,
            requirements,
            release,
        };
        self.validate_release(input, &decision)?;
        self.brakes.pending.insert(id, decision);
        Ok(YardEvent::TrainReady {
            outbound,
            checked,
            release: id,
        })
    }

    fn validate_release(
        &self,
        input: &dyn YardInputs,
        decision: &Decision,
    ) -> Result<(), YardFault> {
        let fail = YardFault::MissingBrakeEvidence;
        let m = &decision.manifest;
        let r = &decision.release;
        if self.testing(decision.run)
            || &self.manifest(input, decision.run)? != m
            || m.revision != r.consist
            || r.obligations.len() != decision.requirements.len()
            || r.obligations.is_empty()
        {
            return Err(fail);
        }
        let mut matched = BTreeSet::new();
        let mut covered = BTreeSet::new();
        for &(obligation, discharge) in &r.obligations {
            if !matched.insert(obligation) {
                return Err(fail);
            }
            let req = decision
                .requirements
                .iter()
                .find(|req| req.obligation == obligation)
                .ok_or(fail.clone())?;
            let wanted = m.covered(&req.scope)?;
            covered.extend(wanted.iter().copied());
            let id = match discharge {
                Discharge::Exception(id) if req.exception == Some(id) => continue,
                Discharge::ByTest(id) => id,
                Discharge::ByCarryover { record, rule }
                    if req.carryover == Some((record, rule)) =>
                {
                    record
                }
                _ => return Err(fail),
            };
            let (record, old) = self.brakes.records.get(&id).ok_or(fail.clone())?;
            if record.result != TestResult::Pass
                || record.role != req.role
                || record.kind != BrakeTestKind::Rule(req.test)
                || record.key >= r.at
                || record.tested != old.revision
            {
                return Err(fail);
            }
            let tested = old.covered(&record.scope)?;
            if wanted.iter().any(|c| !tested.contains(c)) {
                return Err(fail);
            }
            match discharge {
                Discharge::ByTest(_) if old == m => (),
                Discharge::ByCarryover { .. }
                    if old.revision != m.revision && old.covered(&req.scope)? == wanted =>
                {
                    // Intact blocks retain member order. An old whole-consist
                    // result cannot silently pick up newly attached cars.
                    if matches!(req.scope, TestedScope::WholeConsist) && old.cars != m.cars {
                        return Err(fail);
                    }
                }
                _ => return Err(fail),
            }
            // Retesting and failing a car invalidates an earlier passing receipt.
            if self.brakes.records.values().any(|(later,_)| {
                later.key>record.key && later.key<=r.at &&
                matches!(&later.result,TestResult::Fail{cars} if cars.iter().any(|c|wanted.contains(c)))
            }) {return Err(fail)}
        }
        if covered.len() != m.cars.len() {
            return Err(fail);
        }
        Ok(())
    }

    /// Called by Train Sheet only once the train actually leaves. A TrainReady
    /// observation alone is not a boarding credit or a pneumatic release.
    pub fn departed(
        &self,
        input: &dyn YardInputs,
        at: EventKey,
        run: ServiceRun,
        release: BrakeReadinessId,
    ) -> Result<(Self, YardOutputs, Vec<CompletedVisit>), YardFault> {
        self.check_phase(at)?;
        let d = self
            .brakes
            .decisions
            .get(&release)
            .filter(|d| {
                d.run == run && d.release.at <= at && self.brakes.ready.get(&run) == Some(&release)
            })
            .ok_or(YardFault::MissingBrakeEvidence)?;
        self.validate_release(input, d)?;
        let mut state = self.clone();
        let mut out = YardOutputs::default();
        let mut visits = Vec::new();
        let track = state
            .assembly
            .departures
            .remove(&run)
            .ok_or(YardFault::InvalidState)?;
        let idx = state.track_slot(track)?;
        for &(car, _) in &d.manifest.cars {
            visits.push(state.finish_visit(car, run, at)?);
            out.cars
                .push((car, CarMove::ToTrain(d.manifest.revision.train)));
        }
        state.tracks[idx].cars.clear();
        state.tracks[idx].used_mm = 0;
        state.tracks[idx].write(&mut out)?;
        state.brakes.ready.remove(&run);
        Ok((state, out, visits))
    }
}

pub(crate) fn finish(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    ev: &YardEvent,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let YardEvent::AirTestDone {
        outbound,
        done,
        tested,
        result,
    } = *ev
    else {
        return Err(YardFault::InvalidState);
    };
    let job = state
        .brakes
        .running
        .remove(&done)
        .filter(|j| j.run == outbound)
        .ok_or(YardFault::UnissuedToken { token: done })?;
    if at.t != job.end {
        return Err(YardFault::InvalidTiming);
    }
    let record = job.record.ok_or(YardFault::MissingBrakeEvidence)?;
    if record.key != at
        || job.id != result
        || record.tested != tested
        || job.manifest != state.manifest(input, outbound)?
    {
        return Err(YardFault::MissingBrakeEvidence);
    }
    for &(car, _) in &job.manifest.cars {
        state
            .visits
            .get_mut(&car)
            .ok_or(YardFault::InvalidCar { car })?
            .through(Stage::DepartureTest, at.t)?;
    }
    state.brakes.records.insert(result, (record, job.manifest));
    state.work.retire(done, ev.kind(), false)?;
    state.work.credit(WorkCredit {
        token: done,
        at,
        service: elapsed(job.start, at.t)?,
        moves: 0,
        securement: vec![],
    });
    state.end_job(done, Some(at.t), out)?;
    out.obs.push(YardObs::Tested {
        record: result,
        done,
    });
    Ok(())
}

pub(crate) fn release(
    state: &mut YardState,
    input: &dyn YardInputs,
    at: EventKey,
    ev: &YardEvent,
    out: &mut YardOutputs,
) -> Result<(), YardFault> {
    let YardEvent::TrainReady {
        outbound,
        checked,
        release,
    } = *ev
    else {
        return Err(YardFault::InvalidState);
    };
    let decision = state
        .brakes
        .pending
        .remove(&release)
        .filter(|d| d.run == outbound && d.manifest.revision == checked && d.release.at == at)
        .ok_or(YardFault::MissingBrakeEvidence)?;
    state.validate_release(input, &decision)?;
    state.brakes.decisions.insert(release, decision);
    state.brakes.ready.insert(outbound, release);
    out.obs.push(YardObs::Ready { outbound, release });
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests;
