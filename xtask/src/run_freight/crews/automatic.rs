//! Bounded selection of complete relief chains per opted-in train. All choices
//! use the delivered roster, and the exact complete assignments are carried to
//! the kernel for an independent factual recheck at execution.
use super::*;
use frr_crew::calendar::{CrewCalendar, MAX_BATCH_JOBS, SearchBudget};

const MAX_POINTS_PER_TRAIN: usize = 64;
const MAX_CHAIN_CANDIDATES: usize = 4096;
const PAIR_CHECK_LIMIT: usize = 65_536;

#[cfg(test)]
mod chain_tests;

pub(super) struct Proposal {
    pub(super) calls: Vec<TrainCrewJob>,
    pub(super) reliefs: Vec<CrewRelief>,
}

pub(super) struct Choice<I> {
    pub(super) train: EntityKey,
    pub(super) primary: Proposal,
    /// Fewest handovers first, then physical route order within that count.
    pub(super) alternatives: I,
}

pub(super) fn validate(
    calls: &[Call],
    explicit: &[relief::Relief],
    candidates: &[relief::Relief],
) -> Result<(), String> {
    let trains: BTreeSet<_> = calls.iter().map(|call| call.train).collect();
    let explicit_trains: BTreeSet<_> = explicit.iter().map(|row| row.train).collect();
    let mut assignments = BTreeSet::new();
    for call in calls {
        let id = u32::try_from(call.train)
            .map_err(|_| "freight crew train identity exceeds assignment ID range")?;
        if !assignments.insert(id) {
            return Err("duplicate freight crew call identity".into());
        }
    }
    for row in explicit {
        if !assignments.insert(row.incoming_assignment) {
            return Err("crew relief assignment identities must be distinct".into());
        }
    }
    let mut counts = BTreeMap::new();
    for row in candidates {
        if !trains.contains(&row.train) {
            return Err("crew relief candidate has no base train call".into());
        }
        if explicit_trains.contains(&row.train) {
            return Err("a train cannot mix explicit reliefs and relief candidates".into());
        }
        if !assignments.insert(row.incoming_assignment) {
            return Err("crew relief candidate assignment identities must be distinct".into());
        }
        let count = counts.entry(row.train).or_insert(0);
        *count += 1;
        if *count > MAX_POINTS_PER_TRAIN {
            return Err("crew relief search exceeds 64 candidate stops per train".into());
        }
    }
    Ok(())
}

pub(super) fn alternatives<'a>(
    journey: relief::Journey<'a>,
    candidates: &'a [relief::Relief],
) -> Result<Alternatives<'a>, String> {
    let mut points: Vec<_> = candidates
        .iter()
        .filter(|row| row.train == journey.call.train)
        .collect();
    points.sort_by_key(|row| row.after_step);
    for point in &points {
        // Invalid authored inputs remain errors even if a whole duty wins.
        // Do not discard a stop whose window fails with the base crew's work
        // terms: another outgoing crew can make it usable later in a chain.
        relief::candidate_jobs(journey, &[*point])?;
    }
    Ok(Alternatives {
        journey,
        chains: CandidateChains::new(points.len()),
        points,
    })
}

pub(super) struct Alternatives<'a> {
    journey: relief::Journey<'a>,
    points: Vec<&'a relief::Relief>,
    chains: CandidateChains,
}

impl Iterator for Alternatives<'_> {
    type Item = Result<Proposal, String>;

    fn next(&mut self) -> Option<Self::Item> {
        for indices in self.chains.by_ref() {
            let indices = match indices {
                Ok(indices) => indices,
                Err(error) => return Some(Err(error)),
            };
            let stops: Vec<_> = indices.iter().map(|&index| self.points[index]).collect();
            match relief::candidate_jobs(self.journey, &stops) {
                Ok(Some((calls, reliefs))) => return Some(Ok(Proposal { calls, reliefs })),
                Ok(None) => continue,
                Err(error) => return Some(Err(error)),
            }
        }
        None
    }
}

/// Enumerate lazily: never allocate the power set of the authored stops.
/// Physical infeasibility still consumes an attempt. Exceeding a work bound
/// is a refusal, not a claim that no complete crew chain exists.
struct CandidateChains {
    points: usize,
    next: Option<Vec<usize>>,
    checked: usize,
    depth_limited: bool,
}

impl CandidateChains {
    fn new(points: usize) -> Self {
        Self {
            points,
            next: (points > 0).then(|| vec![0]),
            checked: 0,
            depth_limited: false,
        }
    }
}

impl Iterator for CandidateChains {
    type Item = Result<Vec<usize>, String>;

    fn next(&mut self) -> Option<Self::Item> {
        let Some(indices) = self.next.take() else {
            return std::mem::take(&mut self.depth_limited)
                .then(|| Err("crew relief chain search exceeds 15 handovers per train".into()));
        };
        if self.checked == MAX_CHAIN_CANDIDATES {
            return Some(Err(format!(
                "crew relief chain search exhausted after {MAX_CHAIN_CANDIDATES} candidate chains"
            )));
        }
        self.checked += 1;
        let width = indices.len();
        if let Some(index) = (0..width)
            .rev()
            .find(|&index| indices[index] < self.points - width + index)
        {
            let mut next = indices.clone();
            next[index] += 1;
            for later in index + 1..width {
                next[later] = next[later - 1] + 1;
            }
            self.next = Some(next);
        } else if width < self.points && width < MAX_BATCH_JOBS - 1 {
            self.next = Some((0..=width).collect());
        } else {
            self.depth_limited = width < self.points;
        }
        Some(Ok(indices))
    }
}

pub(super) fn bind<I>(
    mut plan: CrewMovementPlan,
    mut choices: Vec<Choice<I>>,
) -> Result<CrewBinding, String>
where
    I: IntoIterator<Item = Result<Proposal, String>>,
{
    // Base calls establish priority. A chosen chain can contain later calls;
    // all those exact commitments are protected when the next train inserts
    // earlier or intervening work into the shared calendar.
    choices.sort_by_key(|choice| {
        let base = &choice.primary.calls[0].job;
        (base.call_at, base.id, choice.train)
    });
    let mut calendar = CrewCalendar::new(plan.employees.clone(), plan.regimes.clone(), Vec::new())
        .map_err(|e| format!("freight relief calendar: {e}"))?;
    let mut selected_reliefs = Vec::new();
    plan.calls.clear();
    for choice in choices {
        let train = choice.train;
        let mut budget = SearchBudget::new(PAIR_CHECK_LIMIT);
        let mut chosen = None;
        for proposal in std::iter::once(Ok(choice.primary)).chain(choice.alternatives) {
            let proposal = proposal.map_err(|e| {
                format!(
                    "freight crew relief search for train {}: {e}",
                    train.serial()
                )
            })?;
            let jobs: Vec<_> = proposal.calls.iter().map(|call| call.job.clone()).collect();
            // A search limit or malformed request is not evidence of
            // infeasibility and must not silently advance to a later stop.
            let assignments = calendar
                .preview_batch_with_budget(&jobs, &mut budget)
                .map_err(|e| {
                    format!(
                        "freight crew relief search for train {}: {e}",
                        train.serial()
                    )
                })?;
            if let Some(assignments) = assignments {
                calendar
                    .reserve_batch(assignments)
                    .map_err(|e| format!("freight crew relief reservation: {e}"))?;
                chosen = Some(proposal);
                break;
            }
        }
        let proposal = chosen.ok_or_else(|| {
            format!(
                "freight crew call for train {} has no complete eligible crew for the whole duty or any declared relief chain",
                train.serial()
            )
        })?;
        plan.calls.extend(proposal.calls);
        selected_reliefs.extend(proposal.reliefs);
    }
    let assignments = calendar
        .assignments()
        .iter()
        .map(|assignment| {
            let call = plan
                .calls
                .iter()
                .find(|call| call.job.id == assignment.job.id)
                .ok_or("selected crew assignment has no physical train")?;
            Ok(TrainCrewAssignment {
                train: call.train,
                assignment: assignment.job.id,
                engineer: assignment.engineer,
                conductor: assignment.conductor,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(CrewBinding {
        plan,
        reliefs: selected_reliefs,
        transports: Vec::new(),
        release_transports: Vec::new(),
        assignments: Some(assignments),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use frr_core::{key::EntityKindRegistry, time::TickInterval};
    use frr_crew::{
        hos::synthetic::{
            ActivityRecord, DutyHistory, DutyProposal, HistoryBasis, HosRegime, StartKind,
        },
        roster::{Certification, CrewJob, Employee, Role, TerritoryQualification},
    };

    fn key(kind: u8, serial: u64) -> EntityKey {
        let registry = EntityKindRegistry::built_in().unwrap();
        EntityKey::new_checked(registry.kind(kind).unwrap(), serial).unwrap()
    }

    fn interval(from: i64, to: i64) -> TickInterval {
        TickInterval::new(Tick::new(from), Tick::new(to)).unwrap()
    }

    fn rules() -> HosRegime {
        HosRegime {
            scenario: Digest::hash(b"automatic relief unit fixture"),
            id: 1,
            version: 1,
            minimum_rest_ms: 10,
            max_tour_duty_ms: 50,
            rolling: None,
        }
    }

    fn employee(id: u64, role: Role, terminal: u32) -> Employee {
        Employee {
            id: key(8, id),
            operating_carriers: vec![frr_crew::roster::default_operating_carrier()],
            terminal,
            board_rank: id as u32,
            certificates: vec![Certification {
                role,
                jurisdiction: 1,
                valid: interval(0, 1000),
            }],
            territories: vec![TerritoryQualification {
                territory: 7,
                valid: interval(0, 1000),
            }],
            mark_off: Vec::new(),
            rest_windows: vec![interval(0, 1000)],
            history: DutyHistory {
                employee: key(8, id),
                basis: HistoryBasis::DeclaredRested {
                    scenario: rules().scenario,
                },
                from: Tick::new(0),
                through: Tick::new(0),
                records: Vec::new(),
            },
        }
    }

    fn job(
        id: u32,
        call: i64,
        report: i64,
        release: i64,
        origin: u32,
        destination: u32,
    ) -> TrainCrewJob {
        TrainCrewJob {
            train: key(2, 1),
            job: CrewJob {
                id: AssignmentRef {
                    id: AssignmentId::new(id),
                    version: 1,
                },
                operating_carrier: frr_crew::roster::default_operating_carrier(),
                origin,
                destination,
                territories: vec![7],
                jurisdictions: vec![1],
                call_at: Tick::new(call),
                lead_ms: 0,
                duty: DutyProposal {
                    start: StartKind::Report,
                    suffix: vec![
                        ActivityRecord {
                            from: Tick::new(report),
                            to: Tick::new(release - 1),
                            activity: ActivityKind::Operating,
                        },
                        ActivityRecord {
                            from: Tick::new(release - 1),
                            to: Tick::new(release),
                            activity: ActivityKind::Securement,
                        },
                    ],
                },
            },
        }
    }

    fn plan() -> CrewMovementPlan {
        CrewMovementPlan {
            employees: vec![
                employee(1, Role::Engineer, 10),
                employee(2, Role::Conductor, 10),
                employee(3, Role::Engineer, 20),
                employee(4, Role::Conductor, 20),
            ],
            // Deliberately unavailable evaluator facts cannot affect selection.
            actual_employees: Some(Vec::new()),
            regimes: vec![rules()],
            terminals: BTreeMap::new(),
            districts: BTreeMap::new(),
            calls: Vec::new(),
        }
    }

    fn proposal(calls: Vec<TrainCrewJob>, step: Option<u32>) -> Proposal {
        let reliefs = step
            .map(|after_step| CrewRelief {
                train: key(2, 1),
                after_step,
                outgoing: calls[0].job.id,
                incoming: calls[1].job.id,
                at: Tick::new(20),
            })
            .into_iter()
            .collect();
        Proposal { calls, reliefs }
    }

    #[test]
    fn whole_duty_has_priority_and_selection_never_reads_actual_roster() {
        let choice = Choice {
            train: key(2, 1),
            primary: proposal(vec![job(1, 0, 2, 40, 10, 30)], None),
            alternatives: vec![Ok(proposal(
                vec![job(1, 0, 2, 20, 10, 20), job(2, 10, 19, 40, 20, 30)],
                Some(1),
            ))],
        };
        let selected = bind(plan(), vec![choice]).unwrap();
        assert!(selected.reliefs.is_empty());
        assert_eq!(selected.plan.calls.len(), 1);
        let assignments = selected.assignments.unwrap();
        assert_eq!(assignments.len(), 1);
        assert_eq!(assignments[0].engineer, key(8, 1));
        assert_eq!(assignments[0].conductor, key(8, 2));
        assert_eq!(selected.plan.actual_employees.unwrap().len(), 0);
        eprintln!(
            "legal whole duty wins without reading an empty actual roster or manufacturing a relief"
        );
    }

    #[test]
    fn an_incomplete_first_stop_does_not_consume_the_outgoing_pair() {
        let choice = Choice {
            train: key(2, 1),
            primary: proposal(vec![job(1, 0, 2, 80, 10, 30)], None),
            alternatives: vec![
                Ok(proposal(
                    vec![job(1, 0, 2, 20, 10, 99), job(2, 10, 19, 40, 99, 30)],
                    Some(1),
                )),
                Ok(proposal(
                    vec![job(1, 0, 2, 20, 10, 20), job(3, 10, 19, 40, 20, 30)],
                    Some(2),
                )),
            ],
        };
        let selected = bind(plan(), vec![choice]).unwrap();
        assert_eq!(selected.reliefs.len(), 1);
        assert_eq!(selected.reliefs[0].after_step, 2);
        let assignments = selected.assignments.unwrap();
        assert_eq!(assignments.len(), 2);
        assert_eq!(assignments[0].engineer, key(8, 1));
        assert_eq!(assignments[0].conductor, key(8, 2));
        assert_eq!(assignments[1].engineer, key(8, 3));
        assert_eq!(assignments[1].conductor, key(8, 4));
        assert!(
            assignments
                .iter()
                .all(|assignment| assignment.assignment.id.get() != 2)
        );
        eprintln!(
            "whole duty exceeds its cap, first stop lacks a complete crew, and the next stop still reserves both untouched complete pairs"
        );
    }
}
