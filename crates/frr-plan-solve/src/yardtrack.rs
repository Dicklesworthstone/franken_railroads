//! Exact allocation of a small yard's dated block jobs to supplied alternatives.
//!
//! This integer baseline searches finite choices; it is not the planned MILP
//! engine and emits no MILP bound. The independent blocking checker owns
//! feasibility, including standing commitments, ordered access and switching
//! work. Search exhaustion is distinct from a proof that no allocation exists.

use std::collections::BTreeSet;

use frr_core::{
    key::{BlockId, LeadId, TrackEnd, TrackId},
    service::{AssignmentPurpose, BlockTrackAssignment, TrackFormulation},
    time::Tick,
};
use frr_plan::check::blocking_dated::{
    BlockingUsage, Finding, SwitchWork, TrackUse, YardLimits, check,
};

/// One proposed way to place and pull a job. Costs use one scenario-defined
/// integer unit, and may be negative. IDs are unique within the job.
#[derive(Debug, Clone)]
pub struct TrackOption {
    pub id: u32,
    pub track: TrackId,
    pub lead: LeadId,
    pub enter: TrackEnd,
    pub access: TrackEnd,
    pub work: Option<SwitchWork>,
    pub cost: i64,
}

/// Exactly one option must be selected for each job. A block may have several
/// successive jobs, e.g. classification followed by assembly or rehandling.
#[derive(Debug, Clone)]
pub struct TrackJob {
    pub id: u64,
    pub block: BlockId,
    pub from: Tick,
    pub to: Tick,
    pub purpose: AssignmentPurpose,
    pub cutoff: Option<Tick>,
    pub options: Vec<TrackOption>,
}

#[derive(Debug, Clone)]
pub struct SelectedTrack {
    pub job: u64,
    pub option: u32,
    pub cost: i64,
    pub track_use: TrackUse,
}

#[derive(Debug)]
pub struct TrackPlan {
    /// Selections in job-ID order. Fixed rows precede these rows in the checker;
    /// their original order is preserved for simultaneous placements and pulls.
    pub selections: Vec<SelectedTrack>,
    /// The costs of new jobs; fixed commitments are not part of the objective.
    pub total_cost: i128,
    /// Checked use of the complete allocation, including fixed commitments.
    pub usage: BlockingUsage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackConflict {
    pub job: u64,
    pub option: u32,
    pub finding: Finding,
}

#[derive(Debug)]
pub enum AllocationStatus {
    /// Minimum cost over all supplied choices. Equal costs use the
    /// lexicographically smallest option IDs, in job-ID order.
    Optimal(TrackPlan),
    Infeasible,
    /// The incumbent, when present, is complete and independently feasible.
    /// Its optimality, and infeasibility without an incumbent, remain unknown.
    BudgetExhausted {
        incumbent: Option<TrackPlan>,
    },
}

#[derive(Debug)]
pub struct TrackAllocation {
    pub status: AllocationStatus,
    /// Combined-allocation checks attempted during search. Input validation
    /// checks do not consume this budget.
    pub searched_nodes: u64,
    /// A concrete rejected alternative, not a minimal infeasibility proof.
    pub last_conflict: Option<TrackConflict>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AllocationFault {
    Invalid(&'static str),
    DuplicateJob(u64),
    DuplicateOption { job: u64, option: u32 },
    InvalidWindow(u64),
    MissingLength { job: u64, block: BlockId },
    Fixed(Finding),
    InvalidOption(TrackConflict),
}

struct Choice {
    selected: SelectedTrack,
}

/// Find a minimum-cost complete allocation without changing any job's window
/// or any fixed occupancy. The yard checker starts empty, so standing cuts
/// must be included in fixed. Fixed rows retain their supplied tie ordering.
/// New jobs use stable ID order, independent of input table ordering.
///
/// The maximum supported depth is 128 jobs. max_search_nodes must be positive;
/// a hit returns BudgetExhausted, never an unproved optimal/infeasible result.
pub fn assign_tracks(
    yard: &YardLimits,
    fixed: &[TrackUse],
    jobs: &[TrackJob],
    max_search_nodes: u64,
) -> Result<TrackAllocation, AllocationFault> {
    if max_search_nodes == 0 {
        return Err(AllocationFault::Invalid("search budget must be positive"));
    }
    if jobs.len() > 128 {
        return Err(AllocationFault::Invalid(
            "at most 128 yard jobs are supported",
        ));
    }
    let fixed_usage =
        check(yard, fixed, TrackFormulation::Dated).map_err(AllocationFault::Fixed)?;
    let mut ordered: Vec<_> = jobs.iter().collect();
    ordered.sort_unstable_by_key(|job| job.id);
    let mut last_id = None;
    let mut choices = Vec::with_capacity(jobs.len());
    let mut last_conflict = None;
    for job in ordered {
        if last_id == Some(job.id) {
            return Err(AllocationFault::DuplicateJob(job.id));
        }
        last_id = Some(job.id);
        // Validate even an empty option set's window and block evidence.
        if job.from >= job.to || job.cutoff.is_some_and(|at| at < job.from || at >= job.to) {
            return Err(AllocationFault::InvalidWindow(job.id));
        }
        if yard
            .block_lengths
            .get(&job.block)
            .is_none_or(|length| length.get() == 0)
        {
            return Err(AllocationFault::MissingLength {
                job: job.id,
                block: job.block,
            });
        }
        let mut ids = BTreeSet::new();
        let mut alternatives = Vec::new();
        let mut options: Vec<_> = job.options.iter().collect();
        options.sort_unstable_by_key(|option| option.id);
        for option in options {
            if !ids.insert(option.id) {
                return Err(AllocationFault::DuplicateOption {
                    job: job.id,
                    option: option.id,
                });
            }
            let track_use = TrackUse {
                assignment: BlockTrackAssignment::new(
                    job.block,
                    option.track,
                    job.from,
                    job.to,
                    job.purpose.clone(),
                    option.access,
                    option.lead,
                    job.cutoff,
                )
                .map_err(|_| AllocationFault::InvalidWindow(job.id))?,
                enter: option.enter,
                work: option.work,
            };
            // Missing input evidence is an invalid model, even if another
            // option would fit. Known physical incompatibilities prune choices.
            if let Err(finding) = check(
                yard,
                std::slice::from_ref(&track_use),
                TrackFormulation::Dated,
            ) {
                let conflict = TrackConflict {
                    job: job.id,
                    option: option.id,
                    finding,
                };
                if matches!(
                    conflict.finding,
                    Finding::UnknownTrack(_)
                        | Finding::MissingLength(_)
                        | Finding::InvalidWork(_)
                        | Finding::MissingRate(_)
                        | Finding::TimeOverflow(_)
                ) {
                    return Err(AllocationFault::InvalidOption(conflict));
                }
                last_conflict = Some(conflict);
                continue;
            }
            alternatives.push(Choice {
                selected: SelectedTrack {
                    job: job.id,
                    option: option.id,
                    cost: option.cost,
                    track_use,
                },
            });
        }
        alternatives.sort_unstable_by_key(|choice| (choice.selected.cost, choice.selected.option));
        choices.push(alternatives);
    }
    if choices.iter().any(Vec::is_empty) {
        return Ok(TrackAllocation {
            status: AllocationStatus::Infeasible,
            searched_nodes: 0,
            last_conflict,
        });
    }
    if choices.is_empty() {
        return Ok(TrackAllocation {
            status: AllocationStatus::Optimal(TrackPlan {
                selections: Vec::new(),
                total_cost: 0,
                usage: fixed_usage,
            }),
            searched_nodes: 0,
            last_conflict,
        });
    }
    // At most 128 signed i64 costs sum exactly in i128. A negative remaining
    // cost must be retained; pruning on the running cost alone is incorrect.
    let mut lower = vec![0i128; choices.len() + 1];
    for index in (0..choices.len()).rev() {
        lower[index] = lower[index + 1] + i128::from(choices[index][0].selected.cost);
    }
    let mut search = Search {
        yard,
        choices: &choices,
        lower: &lower,
        limit: max_search_nodes,
        searched: 0,
        exhausted: false,
        best: None,
        last_conflict,
    };
    search.visit(0, 0, &mut fixed.to_vec(), &mut Vec::new());
    let status = if search.exhausted {
        AllocationStatus::BudgetExhausted {
            incumbent: search.best,
        }
    } else {
        search
            .best
            .map_or(AllocationStatus::Infeasible, AllocationStatus::Optimal)
    };
    Ok(TrackAllocation {
        status,
        searched_nodes: search.searched,
        last_conflict: search.last_conflict,
    })
}

struct Search<'a> {
    yard: &'a YardLimits,
    choices: &'a [Vec<Choice>],
    lower: &'a [i128],
    limit: u64,
    searched: u64,
    exhausted: bool,
    best: Option<TrackPlan>,
    last_conflict: Option<TrackConflict>,
}

impl Search<'_> {
    fn visit(
        &mut self,
        depth: usize,
        cost: i128,
        rows: &mut Vec<TrackUse>,
        selected: &mut Vec<SelectedTrack>,
    ) {
        let choices = self.choices;
        for choice in &choices[depth] {
            let next_cost = cost + i128::from(choice.selected.cost);
            if self
                .best
                .as_ref()
                .is_some_and(|best| next_cost + self.lower[depth + 1] > best.total_cost)
            {
                continue;
            }
            if self.searched == self.limit {
                self.exhausted = true;
                return;
            }
            self.searched += 1;
            rows.push(choice.selected.track_use.clone());
            // All dated-check failures are monotone under additional rows.
            // New cuts cannot change the relative deque order of existing
            // cuts. Prefixes retain the final row tie ordering.
            match check(self.yard, rows, TrackFormulation::Dated) {
                Ok(usage) => {
                    selected.push(choice.selected.clone());
                    if depth + 1 == self.choices.len() {
                        let improves = self.best.as_ref().is_none_or(|best| {
                            next_cost < best.total_cost
                                || (next_cost == best.total_cost
                                    && selected
                                        .iter()
                                        .map(|s| s.option)
                                        .cmp(best.selections.iter().map(|s| s.option))
                                        .is_lt())
                        });
                        if improves {
                            self.best = Some(TrackPlan {
                                selections: selected.clone(),
                                total_cost: next_cost,
                                usage,
                            });
                        }
                    } else {
                        self.visit(depth + 1, next_cost, rows, selected);
                    }
                    selected.pop();
                }
                Err(finding) => {
                    self.last_conflict = Some(TrackConflict {
                        job: choice.selected.job,
                        option: choice.selected.option,
                        finding,
                    });
                }
            }
            rows.pop();
            if self.exhausted {
                return;
            }
        }
    }
}
