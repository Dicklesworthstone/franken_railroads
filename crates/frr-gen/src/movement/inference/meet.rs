//! Single trains obey the whole-leg clearance deadline. On a shared section
//! hold the shorter train at a permitted siding, or redraw the departures
//! within the original windows. A retry cannot shorten a train, alter demand,
//! lengthen a siding or grant a new route.
use super::{plan::Run, *};
use crate::{
    movement::corridor::{Corridor, MeetError, Train},
    world::ProcessDraws,
};

pub(super) const LIMIT: u32 = 16;
pub(super) const RULE: &str = "v1;train-plans:1+leg*16+attempt;floor(word*(slack+1)/2^32);pair-at-ready-then-redraw-no-feasible-meet-only;no-overlap-sequential";

fn offset(distance: u128, speed: u64) -> Result<i64, WorldError> {
    distance
        .checked_mul(1_000)
        .and_then(|mm| i64::try_from(mm.div_ceil(u128::from(speed))).ok())
        .ok_or_else(|| invalid("movement travel overflow"))
}

fn plus(start: Tick, delta: i64) -> Result<Tick, WorldError> {
    start
        .get()
        .checked_add(delta)
        .map(Tick::new)
        .ok_or_else(|| invalid("movement clock overflow"))
}

impl Run<'_> {
    fn departure(
        &self,
        draws: &ProcessDraws,
        attempt: u32,
        duration: i64,
    ) -> Result<Tick, WorldError> {
        let w = self.leg.window;
        let slack = i128::from(w.end.get()) - i128::from(w.start.get()) - i128::from(duration);
        if slack < 0 {
            return Err(invalid("movement exceeds service window"));
        }
        // TrainPlans occurrence zero belongs to the original schedule.
        let ordinal = 1 + u64::from(self.index) * u64::from(LIMIT) + u64::from(attempt);
        let word = draws.word(self.leg.train, ordinal)?;
        let delay = (i128::from(word) * (slack + 1)) >> 32;
        let start = i64::try_from(i128::from(w.start.get()) + delay)
            .map_err(|_| invalid("movement departure overflow"))?;
        Ok(Tick::new(start))
    }

    fn record(&self, table: &mut MovementTable, passage: Passage) -> Result<(), WorldError> {
        if passage.enter < self.leg.window.start || passage.clear > self.leg.window.end {
            return Err(invalid("movement outside service window"));
        }
        table.rows.push(Movement {
            train: self.leg.train,
            service: self.leg.key,
            gross_mass: self.mass,
            length: self.length,
            passage,
        });
        Ok(())
    }

    fn single(&self, draws: &ProcessDraws, table: &mut MovementTable) -> Result<(), WorldError> {
        // The authorized elapsed time is ceil((distance + consist) / speed)
        // over the route. Per-link rounding would spend the same ms twice.
        let length = u128::from(self.length.get());
        let total = self
            .path
            .iter()
            .try_fold(length, |n, p| n.checked_add(u128::from(p.2.length().get())))
            .ok_or_else(|| invalid("movement distance overflow"))?;
        let start = self.departure(draws, 0, offset(total, self.speed)?)?;
        let at = |mm| plus(start, offset(mm, self.speed)?);
        let mut position = 0;
        for &(from, to, span) in &self.path {
            let enter = at(position)?;
            position += u128::from(span.length().get());
            self.record(
                table,
                Passage {
                    from,
                    to,
                    span,
                    enter,
                    exit: at(position)?,
                    clear: at(position + length)?,
                },
            )?;
        }
        Ok(())
    }

    fn opposed(&self, other: &Self) -> bool {
        let a = self.leg.window;
        let b = other.leg.window;
        self.leg.train != other.leg.train
            && a.start < b.end
            && b.start < a.end
            && self.path.len() == other.path.len()
            && self
                .path
                .iter()
                .zip(other.path.iter().rev())
                .all(|(&(a, b, s), &p)| (b, a, s) == p)
    }

    fn train(&self, draws: &ProcessDraws, attempt: u32) -> Result<Train, WorldError> {
        // The corridor solver rounds up once per link, then at rear release.
        let mut duration = offset(u128::from(self.length.get()), self.speed)?;
        for &(_, _, span) in &self.path {
            duration = duration
                .checked_add(offset(u128::from(span.length().get()), self.speed)?)
                .ok_or_else(|| invalid("meeting duration overflow"))?;
        }
        let ready = if attempt == 0 {
            self.leg.window.start
        } else {
            self.departure(draws, attempt, duration)?
        };
        Ok(Train {
            length: self.length,
            ready,
            speed_mm_per_s: self.speed,
        })
    }
}

fn pair(
    graph: &Graph,
    a: &Run<'_>,
    b: &Run<'_>,
    draws: &ProcessDraws,
    table: &mut MovementTable,
) -> Result<(), WorldError> {
    if a.leg.sidings != b.leg.sidings {
        return Err(invalid("incompatible meeting permissions"));
    }
    let links: Vec<_> = a.path.iter().map(|p| p.2.link().link).collect();
    let corridor = Corridor::new(graph, a.path[0].0, &links, a.leg.sidings)
        .map_err(|_| invalid("invalid meeting section"))?;
    for attempt in 0..LIMIT {
        let east = a.train(draws, attempt)?;
        let west = b.train(draws, attempt)?;
        match corridor.schedule_services(east, west) {
            Ok(service) => {
                for (run, passages) in [(a, service.east()), (b, service.west())] {
                    for &p in passages {
                        run.record(table, p)?;
                    }
                }
                return Ok(());
            }
            Err(MeetError::NoFeasibleMeet {
                sidings_examined,
                shorter,
            }) => {
                table.failures.push(FailedGeneration {
                    services: [a.leg.key, b.leg.key],
                    attempt,
                    cause: "no_feasible_meet",
                    sidings_examined,
                    shorter_mm: shorter.get(),
                });
            }
            Err(err) => return Err(invalid(&format!("movement schedule: {err}"))),
        }
    }
    Err(invalid(&format!(
        "no_feasible_meet: {LIMIT} failed generations"
    )))
}

pub(super) fn schedule(
    graph: &Graph,
    runs: Vec<Run<'_>>,
    draws: &ProcessDraws,
    table: &mut MovementTable,
) -> Result<(), WorldError> {
    let mut by_start = BTreeMap::<_, Vec<_>>::new();
    for (i, run) in runs.iter().enumerate() {
        by_start.entry(run.path[0].0).or_default().push(i);
    }
    let mut paired = BTreeSet::new();
    for (i, run) in runs.iter().enumerate() {
        if paired.contains(&i) {
            continue;
        }
        let end = run.path.last().expect("nonempty directed route").1;
        let other = by_start
            .get(&end)
            .into_iter()
            .flatten()
            .copied()
            .find(|&j| j > i && !paired.contains(&j) && run.opposed(&runs[j]));
        if let Some(j) = other {
            pair(graph, run, &runs[j], draws, table)?;
            paired.insert(j);
        } else {
            run.single(draws, table)?;
        }
    }
    Ok(())
}
