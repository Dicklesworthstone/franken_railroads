//! Materialized terminal appointments. Carry-in is a snapshot, the other
//! arrivals still need a receiving decision, and a departure is only a slot.
use super::{DAY, Digest, FixtureYard, HumpCard, HumpReport, Tick, WorldError, invalid, root};
use crate::generated::layers::Keys;
use frr_core::{
    service::{PlanId, ServiceDate, ServiceSymbol},
    time::ScenarioEpoch,
};
use frr_yard::{
    ConsistRevision, EventKey, Inbound, Phase, ServiceRun, SortSpec, TrackId, YardFault,
    YardOutputs, YardState,
    arrive::{OpeningTrain, load_opening},
};
use serde::Serialize;

#[cfg_attr(test, derive(Clone))]
pub struct Arrival {
    pub at: Tick,
    pub inbound: Inbound,
    pub lengths_mm: Vec<u64>,
}

impl Arrival {
    fn record(&self) -> impl Serialize + '_ {
        (
            self.at,
            self.inbound.run,
            self.inbound.consist,
            &self.inbound.cars,
            &self.lengths_mm,
        )
    }
}

#[cfg_attr(test, derive(Clone))]
#[derive(Serialize)]
pub struct Departure {
    pub due: Tick,
    pub run: ServiceRun,
    pub track: TrackId,
}

#[cfg_attr(test, derive(Clone))]
pub struct HumpSetup {
    pub(in crate::generated) report: HumpReport,
    fixture: FixtureYard,
    world: u64,
    epoch: ScenarioEpoch,
    shift_starts: [Tick; 3],
    start: EventKey,
    opening: OpeningTrain,
    arrivals: Vec<Arrival>,
    departures: Vec<Departure>,
}

impl HumpCard {
    pub(in crate::generated) fn rows(
        &self,
        keys: &mut Keys,
        world: u64,
        epoch: ScenarioEpoch,
    ) -> Result<HumpSetup, WorldError> {
        let day = i32::try_from(epoch.origin().get().div_euclid(DAY))
            .map_err(|_| invalid("hump service date out of range"))?;
        let spec = &self.fixture.spec;
        let run = |symbol| ServiceRun {
            plan: PlanId::new(spec.plan.id),
            version: spec.plan.version,
            service: ServiceSymbol::new(symbol),
            date: ServiceDate::new(day),
            section: 0,
        };
        let train = |keys: &mut Keys, ordinal: u16| -> Result<Inbound, WorldError> {
            let train = keys.mint(2, "hump inbound", u128::from(ordinal))?;
            let cars = (0..self.card.cars_per_train)
                .map(|car| keys.mint(3, "hump car", u128::from(ordinal) << 16 | u128::from(car)))
                .collect::<Result<Vec<_>, _>>()?;
            let digest = Digest::hash(
                &cars
                    .iter()
                    .flat_map(|car| car.to_bytes())
                    .collect::<Vec<_>>(),
            );
            Ok(Inbound {
                run: run(1 + u32::from(ordinal)),
                consist: ConsistRevision {
                    train,
                    rev: 1,
                    digest,
                },
                cars,
            })
        };
        let lengths_mm = vec![self.card.car_length_mm; usize::from(self.card.cars_per_train)];
        let total = self
            .card
            .car_length_mm
            .checked_mul(u64::from(self.card.cars_per_train))
            .ok_or_else(|| invalid("hump train too long"))?;
        let track = spec
            .receiving
            .iter()
            .find(|t| t.id.get() == self.card.opening_track && t.clear_mm >= total)
            .ok_or_else(|| invalid("hump carry-in does not fit"))?;
        let opening = OpeningTrain {
            track: track.id,
            inbound: train(keys, 0)?,
            lengths_mm: lengths_mm.clone(),
        };
        let start = EventKey {
            t: Tick::ZERO,
            round: 0,
            phase: Phase::Yard,
            oseq: 1,
            target: keys.mint(1, "hump yard", u128::from(spec.id.get()))?,
            origin: keys.mint(1, "hump opening", 0)?,
        };
        let n = self.report.arrivals_per_day;
        let mut arrivals = Vec::with_capacity(usize::from(n));
        let mut departures = Vec::with_capacity(usize::from(n));
        if spec.departure.is_empty() {
            return Err(invalid("hump has no departure track"));
        }
        for i in 0..n {
            // Divide absolute offsets once. Accumulating rounded headways
            // would drift by the end of the operating day.
            let at = (2 * i64::from(i) + 1) * DAY / (2 * i64::from(n));
            let due = (i64::from(i) + 1) * DAY / i64::from(n) - 1;
            arrivals.push(Arrival {
                at: Tick::new(at),
                inbound: train(keys, i + 1)?,
                lengths_mm: lengths_mm.clone(),
            });
            departures.push(Departure {
                due: Tick::new(due),
                run: run(2 + u32::from(n) + u32::from(i)),
                track: spec.departure[usize::from(i) % spec.departure.len()].id,
            });
        }
        Ok(HumpSetup {
            report: self.report,
            fixture: self.fixture.clone(),
            world,
            epoch,
            shift_starts: [
                Tick::ZERO,
                Tick::new(self.card.shift_ms),
                Tick::new(2 * self.card.shift_ms),
            ],
            start,
            opening,
            arrivals,
            departures,
        })
    }
}

impl HumpSetup {
    pub fn fixture(&self) -> &FixtureYard {
        &self.fixture
    }
    pub fn opening(&self) -> &OpeningTrain {
        &self.opening
    }
    pub fn arrivals(&self) -> &[Arrival] {
        &self.arrivals
    }
    pub fn departures(&self) -> &[Departure] {
        &self.departures
    }
    pub fn shift_starts(&self) -> [Tick; 3] {
        self.shift_starts
    }

    /// Each fork decodes the same carry-in and starts the endogenous visit
    /// clock. No pre-drawn service durations or synthetic grants are stored.
    pub fn load(&self) -> Result<(YardState, YardOutputs), YardFault> {
        load_opening(
            self.fixture.spec.clone(),
            1,
            self.world,
            0,
            self.start,
            std::slice::from_ref(&self.opening),
        )
    }

    /// Terminal slots and occupancy belong to the resource table. The
    /// line-haul schedule retains its separate route and movement witness.
    pub(in crate::generated) fn resources(
        &self,
        base: Digest,
        yard: Digest,
        epoch: ScenarioEpoch,
        mut record: impl FnMut(&'static str, Digest) -> Digest,
    ) -> Result<Digest, WorldError> {
        if self.epoch != epoch || self.fixture.digest != yard {
            return Err(invalid("foreign terminal setup"));
        }
        let spec = &self.fixture.spec;
        let SortSpec::Hump {
            per_car,
            push_engines,
            trim_leads,
        } = &spec.sort
        else {
            return Err(invalid("not a hump yard"));
        };
        let servers: Vec<_> = spec
            .servers
            .iter()
            .map(|s| (s.count_by_shift, s.service.content()))
            .collect();
        let rules = record(
            "yard_rules",
            root(
                "frr.gen.hump-rules/v1",
                (
                    yard,
                    spec.id.get(),
                    spec.plan.id,
                    spec.plan.version,
                    self.shift_starts,
                    self.fixture.jobs_by_shift,
                    per_car.content(),
                    push_engines,
                    trim_leads,
                    servers,
                ),
            )?,
        );
        let origin = &self.opening.inbound;
        let opening = record(
            "yard_opening",
            root(
                "frr.gen.hump-opening/v1",
                (
                    self.start,
                    self.opening.track,
                    origin.run,
                    origin.consist,
                    &origin.cars,
                    &self.opening.lengths_mm,
                ),
            )?,
        );
        let arrivals: Vec<_> = self.arrivals.iter().map(Arrival::record).collect();
        let schedule = record(
            "yard_schedule",
            root(
                "frr.gen.hump-schedule/v1",
                (epoch, arrivals, &self.departures),
            )?,
        );
        root(
            "frr.gen.hump-resources/v1",
            (base, self.report, self.world, rules, opening, schedule),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        generated::{generate_world, table},
        world::{Evaluator, Role},
    };
    use frr_core::ids::{PrincipalId, PrincipalKind, PrincipalRef};

    #[test]
    fn terminal_commitment_covers_realized_rows() {
        let mut store = Evaluator::default();
        let built = generate_world(&mut store, super::super::ID, 42).unwrap();
        let scorer = store.grant(
            PrincipalRef {
                id: PrincipalId::new(1),
                kind: PrincipalKind::Human,
                registry_head: Digest::hash(b"sealed hump rows"),
            },
            Role::Scorer,
        );
        let truth = store.open(&scorer, &built.sealed).unwrap();
        let tables = truth.generated.unwrap();
        let original = tables.hump_setup(truth.operating).unwrap();
        let base = table("frr.gen.resources/v1", &tables.resources).unwrap();
        let digest = |rows: &HumpSetup| {
            rows.resources(base, tables.yard, truth.operating.epoch, |_, h| h)
                .unwrap()
        };
        let expected = truth.operating.resources;
        assert_eq!(digest(original), expected);
        // Change one value at a time under the same card, epoch and yard
        // pin. Comparing only two differently seeded draws cannot test this.
        let different = |name: &str, change: fn(&mut HumpSetup)| {
            let mut rows = original.clone();
            change(&mut rows);
            assert_ne!(digest(&rows), expected, "unsealed {name}");
            eprintln!("resource digest binds {name}");
        };
        different("opening track", |s| {
            s.opening.track = s.fixture.spec.receiving[1].id
        });
        different("car order", |s| s.opening.inbound.cars.swap(0, 1));
        different("car length", |s| s.opening.lengths_mm[0] += 1);
        different("service stream", |s| s.world ^= 1);
        different("arrival time", |s| s.arrivals[0].at = Tick::new(1));
        different("inbound", |s| s.arrivals[0].inbound.consist.rev += 1);
        different("departure", |s| s.departures[0].run.section += 1);
        different("departure track", |s| {
            s.departures[0].track = s.fixture.spec.departure[1].id
        });
        different("shift plan", |s| s.shift_starts[1] = Tick::new(1));
        different("staffing", |s| {
            s.fixture.spec.servers[0].count_by_shift[2] -= 1
        });
        different("service law", |s| {
            s.fixture.spec.servers[0].service = s.fixture.spec.servers[1].service.clone()
        });
        assert_eq!(digest(original), expected);
    }
}
