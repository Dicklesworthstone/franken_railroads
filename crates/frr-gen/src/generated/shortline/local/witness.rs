//! Prepare a request and the independently bounded rules checked by frr-yard.
use super::*;
use ManeuverStep::{Couple, Move, Pull, Release, Runaround as Around, Secure, Spot, Uncouple};
use TrackEnd::A;
use frr_core::{
    key::JobId,
    quantity::DurationMs,
    rng::{IntQuantileTable, QUANTILE_KNOTS, QuantizerId},
    service::{
        AssignmentId, AssignmentRef, IndustryStop, LocalService, ServiceDays, ServiceWindowId,
        WeekTime,
    },
};
use frr_yard::{
    AdmittedLocal, CutId, IndustryCall, JobKind, LocalRequest, LocalWorkPlanId, ShiftSpec,
    YardEventKind, YardJob, YardState,
    maneuver::{
        Alignment, Authority, Bypass, ClearPoint, Formation, Limits, LocalWorkPlan, ManeuverRules,
        ManeuverStep, ManeuverWitness, ManeuverWork, MoveMode, Operation, PathElem, Siding,
        SwitchRef, WorkRate,
    },
};
use std::collections::{BTreeMap, BTreeSet};

/// The request, actual alignment and authority stay separate from the
/// proposed sequence. A changed plan must earn its own admission.
pub struct Request {
    pub(super) job: YardJob,
    pub(super) service: LocalService,
    local_time: WeekTime,
    pub(super) calls: Vec<IndustryCall>,
    pub plan: LocalWorkPlan,
    pub(super) rules: ManeuverRules,
}

impl Request {
    pub fn calls(&self) -> &[IndustryCall] {
        &self.calls
    }
    pub fn rules(&self) -> &ManeuverRules {
        &self.rules
    }
    pub(super) fn admit(
        &self,
        yard: &mut YardState,
        plan: Option<&LocalWorkPlan>,
    ) -> Result<AdmittedLocal, ManeuverRefusal> {
        yard.admit_local(
            LocalRequest {
                job: self.job.clone(),
                service: self.service.clone(),
                local_time: self.local_time,
                calls: &self.calls,
                plan,
            },
            &self.rules,
        )
    }

    pub fn check(
        &self,
        yard: &Classified<'_>,
        plan: Option<&LocalWorkPlan>,
    ) -> Result<AdmittedLocal, ManeuverRefusal> {
        self.check_at(&yard.state, yard.at, plan)
    }

    pub fn check_at(
        &self,
        yard: &YardState,
        at: frr_yard::EventKey,
        plan: Option<&LocalWorkPlan>,
    ) -> Result<AdmittedLocal, ManeuverRefusal> {
        if at != self.rules.cut {
            return Err(ManeuverRefusal::NoEscape { step: 0 });
        }
        self.admit(&mut yard.clone(), plan)
    }

    pub fn legal(&self, yard: &Classified<'_>) -> bool {
        self.check(yard, Some(&self.plan)).is_ok()
    }
}

impl Switching {
    fn rates(self) -> BTreeMap<Operation, WorkRate> {
        let rate = |ms: u32, moves, powered| WorkRate {
            duration: Tick::new(i64::from(ms)),
            moves,
            powered,
            crafts: vec![1],
        };
        BTreeMap::from([
            (Operation::Move, rate(self.move_ms, 1, true)),
            (Operation::Couple, rate(self.coupling_ms, 0, true)),
            (Operation::Uncouple, rate(self.coupling_ms, 0, true)),
            (Operation::Runaround, rate(self.runaround_ms, 2, true)),
            (Operation::Spot, rate(self.placement_ms, 1, true)),
            (Operation::Pull, rate(self.placement_ms, 1, true)),
            (Operation::Secure, rate(self.secure_ms, 0, false)),
            (Operation::Release, rate(self.secure_ms, 0, false)),
        ])
    }

    fn placement(self) -> Result<IntQuantileTable, LocalError> {
        let values = vec![i64::from(self.placement_ms); QUANTILE_KNOTS].into_boxed_slice();
        let q = QuantizerId::LINEAR_4097_FLOOR;
        let d = IntQuantileTable::content_digest(&values, q)
            .map_err(|_| Invalid("invalid service curve"))?;
        IntQuantileTable::new(values, q, d).map_err(|_| Invalid("unbound service curve"))
    }

    fn cost(self, steps: &[ManeuverStep]) -> Result<ManeuverWork, LocalError> {
        let (mut moves, mut engine, mut standing) = (0u16, 0i64, 0i64);
        for step in steps {
            let (time, count) = match step {
                Move { .. } => (self.move_ms, 1),
                Around { .. } => (self.runaround_ms, 2),
                Couple { .. } | Uncouple { .. } => (self.coupling_ms, 0),
                Spot { cars, .. } | Pull { cars, .. } => {
                    let n = u16::try_from(cars.len()).map_err(|_| Invalid("cut too long"))?;
                    (
                        self.placement_ms
                            .checked_mul(u32::from(n))
                            .ok_or(Invalid("placement time overflow"))?,
                        n,
                    )
                }
                Secure { .. } | Release { .. } => {
                    standing += i64::from(self.secure_ms);
                    continue;
                }
            };
            engine += i64::from(time);
            moves = moves
                .checked_add(count)
                .ok_or(Invalid("too many switching moves"))?;
        }
        Ok(ManeuverWork {
            moves,
            engine_ms: Tick::new(engine),
            crew_ms: vec![(1, Tick::new(engine + standing))],
        })
    }
}

fn weekly(setup: &ShortlineSetup, tick: Tick) -> Result<WeekTime, LocalError> {
    let at = setup
        .epoch
        .at(tick)
        .map_err(|_| Invalid("local instant out of range"))?;
    let local = setup
        .calendar
        .rules
        .local_at(at, &setup.calendar.operating)
        .map_err(|_| Invalid("no local clock at instant"))?;
    let day = (local.date().days_since_unix_epoch() + 3).rem_euclid(7);
    let ms = day * 86_400_000 + local.time().millis_since_midnight();
    WeekTime::new(ms as u32).map_err(|_| Invalid("bad local time"))
}

struct Connection {
    home: TrackId,
    destination: TrackId,
    enter: TrackEnd,
    path: Vec<PathElem>,
    setback: u64,
}

impl Connection {
    fn path(&self, inbound: bool) -> Vec<PathElem> {
        if inbound {
            self.path.iter().rev().copied().collect()
        } else {
            self.path.clone()
        }
    }

    fn alignments(&self) -> [Alignment; 2] {
        [
            Alignment {
                path: self.path(false),
                exit: A,
                enter: self.enter,
            },
            Alignment {
                path: self.path(true),
                exit: self.enter,
                enter: A,
            },
        ]
    }

    fn away(&self, mode: MoveMode) -> ManeuverStep {
        Move {
            path: self.path(false),
            mode,
            enter: self.enter,
            clear: ClearPoint {
                track: self.destination,
                foul_mm: self.setback,
            },
        }
    }

    fn back(&self) -> ManeuverStep {
        Move {
            path: self.path(true),
            mode: MoveMode::Pull,
            enter: A,
            clear: ClearPoint {
                track: self.home,
                foul_mm: 0,
            },
        }
    }

    fn drop_cut(
        &self,
        steps: &mut Vec<ManeuverStep>,
        cars: &[EntityKey],
    ) -> Result<(), LocalError> {
        let track = self.destination;
        steps.push(self.away(MoveMode::Shove { protection: 1 }));
        steps.push(Uncouple {
            after: u16::try_from(cars.len()).map_err(|_| Invalid("too many cars"))?,
            leave_on: track,
        });
        steps.push(Spot {
            cars: cars.iter().rev().copied().collect(),
            track,
        });
        steps.push(self.back());
        Ok(())
    }
}
pub(super) struct Visit<'a> {
    pub home: TrackId,
    pub spur: &'a Spur,
    pub approach: Approach,
    pub depart: Tick,
    pub order: Order<'a>,
}
pub(super) enum Order<'a> {
    Spot { count: usize },
    Pull(&'a [EntityKey]),
}

impl Classified<'_> {
    /// A new six-car exercise on the block carrying C4's actual car.
    pub fn c4_request(&self, approach: Approach) -> Result<Request, LocalError> {
        let local = &self.setup.local;
        let spur = local
            .spurs
            .iter()
            .find(|s| s.ordinal == 4)
            .ok_or(Invalid("missing C4"))?;
        let block = self
            .setup
            .blocks
            .iter()
            .find(|b| b.cars.contains(&spur.car))
            .ok_or(Invalid("missing C4 block"))?;
        self.prepare(Visit {
            home: block.classify.track,
            spur,
            approach,
            depart: local.trial_depart,
            order: Order::Spot {
                count: block.cars.len(),
            },
        })
    }

    pub(super) fn prepare(&self, visit: Visit<'_>) -> Result<Request, LocalError> {
        let spare = self
            .setup
            .yard()
            .spec
            .bowl
            .iter()
            .find(|b| {
                b.id != visit.home && !self.setup.blocks.iter().any(|r| r.classify.track == b.id)
            })
            .map(|b| b.id);
        SwitchingCut {
            at: self.at,
            yard: &self.state,
            lead: self.setup.lead.lead,
            symbol: self.setup.lead.service.service,
            engine: self.setup.local.road_engine,
        }
        .propose(
            &self.setup.local,
            visit,
            spare,
            |when| weekly(self.setup, when),
            |cars| self.length(cars),
        )
    }
}

/// Observed position immediately before a switch. Both sizes of local
/// use one plan builder, including measured bypass clearance and rates.
pub struct SwitchingCut<'a> {
    pub at: frr_yard::EventKey,
    pub yard: &'a YardState,
    pub lead: frr_core::key::LeadId,
    pub symbol: frr_core::service::ServiceSymbol,
    pub engine: EntityKey,
}

impl SwitchingCut<'_> {
    /// Single-car service on the fixed-day mini clock. Only the as-drawn
    /// and reverse approaches preserve the real yard and assigned power.
    pub fn spot(
        &self,
        local: &LocalSetup,
        spur: &Spur,
        home: TrackId,
        depart: Tick,
        reverse: bool,
        epoch: frr_core::time::ScenarioEpoch,
    ) -> Result<Request, LocalError> {
        let clock = |tick| {
            let t = epoch.at(tick).map_err(|_| Invalid("mini clock overflow"))?;
            let ms = (t.get() + 3 * 86_400_000).rem_euclid(7 * 86_400_000);
            WeekTime::new(ms as u32).map_err(|_| Invalid("bad mini weekday"))
        };
        let cut = self
            .yard
            .tracks
            .iter()
            .find(|r| r.track == home && r.cars.len() == 1)
            .ok_or(Invalid("expected one classified car"))?;
        let visit = Visit {
            home,
            spur,
            depart,
            approach: if reverse {
                Approach::Reverse
            } else {
                Approach::AsDrawn
            },
            order: Order::Spot { count: 1 },
        };
        self.propose(local, visit, None, clock, |cars| {
            if cars != cut.cars {
                return Err(Invalid("wrong mini cut"));
            }
            Ok(cut.used_mm)
        })
    }

    fn propose(
        &self,
        local: &LocalSetup,
        visit: Visit<'_>,
        spare: Option<TrackId>,
        clock: impl Fn(Tick) -> Result<WeekTime, LocalError>,
        length: impl Fn(&[EntityKey]) -> Result<u64, LocalError>,
    ) -> Result<Request, LocalError> {
        let Visit {
            home,
            spur,
            approach,
            depart,
            order,
        } = visit;
        let lead = self.lead;
        let rates = local.switching;
        let track = spur.track;
        let end = depart
            .checked_add(DurationMs::new(300_000))
            .map_err(|_| Invalid("local window overflow"))?;
        let local_time = clock(depart)?;
        let stop = IndustryStop {
            customer: spur.customer,
            tracks: vec![track],
            capacity_mm: spur.clear_mm,
            window: (local_time, clock(end)?),
            switch_time: rates.placement()?,
        };
        let pickup = matches!(order, Order::Pull(_));
        let serial = 1000 + 2 * spur.ordinal + u32::from(pickup);
        let assignment = AssignmentRef {
            id: AssignmentId::new(1),
            version: 1,
        };
        let job_id = JobId(u64::from(serial));
        let symbol = self.symbol;
        let engine = match approach {
            Approach::CustomerSwitcher => local.switcher,
            Approach::SecondEngine => local.helper,
            _ => self.engine,
        };
        let job = YardJob {
            id: job_id,
            kind: JobKind::Industry,
            engine,
            assignment,
            shift: ShiftSpec {
                shift: 0,
                start: local_time,
                len: Tick::new(300_000),
                days: 127,
            },
            leads: vec![lead],
        };
        let service = LocalService {
            symbol,
            home: self.yard.spec,
            days: ServiceDays::new(127).map_err(|_| Invalid("invalid service days"))?,
            on_duty: local_time,
            stops: vec![stop],
            max_cars: 6,
            assignment,
        };
        let mut engines = BTreeMap::from([(self.engine, local.engine_mm)]);
        if approach == Approach::SecondEngine {
            engines.insert(local.helper, rates.helper_mm);
        }
        if approach == Approach::CustomerSwitcher {
            engines.insert(local.switcher, rates.switcher_mm);
        }
        let line = |to: TrackId, enter, setback| Connection {
            home,
            destination: to,
            enter,
            setback,
            path: vec![
                PathElem::Track(home),
                PathElem::Lead(lead),
                PathElem::Switch(SwitchRef(to.get())),
                PathElem::Track(to),
            ],
        };
        let customer = line(track, spur.entry, rates.setback_mm);
        let mut routes = customer.alignments().to_vec();
        let mut sidings = BTreeMap::from([(
            track,
            Siding {
                clear_mm: spur.clear_mm,
                access: vec![(spur.entry, lead)],
            },
        )]);
        let limits = BTreeMap::from([(
            track,
            Limits {
                foul_mm: rates.setback_mm,
                ..Limits::default()
            },
        )]);
        let mut reserved = vec![home, track];
        let mut runarounds = BTreeMap::new();
        let mut unavailable = BTreeSet::new();
        let bypass = match approach {
            Approach::LongRunaround | Approach::RunaroundOut | Approach::Trap => Some(Runaround {
                track: local.control_track,
                usable_mm: rates.long_runaround_mm,
            }),
            Approach::ShortRunaround | Approach::SplitAndDouble => Some(Runaround {
                track: local.control_track,
                usable_mm: rates.short_runaround_mm,
            }),
            _ => spur.runaround,
        };
        if let Some(via) = bypass {
            reserved.push(via.track);
            sidings.insert(
                via.track,
                Siding {
                    clear_mm: via.usable_mm,
                    access: vec![(A, lead)],
                },
            );
            runarounds.insert(
                (home, via.track),
                Bypass {
                    lead,
                    switches: vec![SwitchRef(30), SwitchRef(31)],
                },
            );
            if approach == Approach::RunaroundOut {
                unavailable.insert(via.track);
            }
        }
        let formation = |order| Formation {
            order,
            on: home,
            head_toward: A,
        };
        let mut cuts = BTreeMap::new();
        let mut steps = Vec::new();
        let slot = CutId(local.cut);
        let on = |id| {
            self.yard
                .tracks
                .iter()
                .find(|r| r.track == id)
                .map(|r| r.cars.as_slice())
                .ok_or(Invalid("unknown switching track"))
        };
        let cars = on(home)?;
        let mut requested = Vec::new();
        let (start, finish, action) = match order {
            Order::Pull(standing) => {
                if !cars.is_empty() || standing.is_empty() || on(track)? != standing {
                    return Err(Invalid("pickup differs from customer inventory"));
                }
                let cut = CutId(local.pickup);
                cuts.insert(cut, standing.to_vec());
                steps.extend([
                    customer.away(MoveMode::Pull),
                    Secure { cut },
                    Release { cut },
                    Couple {
                        target: cut,
                        at: spur.entry,
                    },
                    Pull {
                        cars: standing.to_vec(),
                        track,
                    },
                    customer.back(),
                ]);
                requested.extend_from_slice(standing);
                let mut tail = standing.to_vec();
                tail.reverse();
                tail.push(engine);
                (vec![engine], tail, YardEventKind::Pull)
            }
            Order::Spot { count } => {
                let cut = cars
                    .get(..count)
                    .filter(|_| count > 0)
                    .ok_or(Invalid("incomplete local cut"))?;
                let mut start = cars.to_vec();
                let mut finish = cars[count..].to_vec();
                let facing = match approach {
                    Approach::Reverse => !spur.facing,
                    Approach::Trailing | Approach::CustomerSwitcher => false,
                    _ => spur.facing,
                };
                if facing {
                    start.insert(0, self.engine);
                } else {
                    start.push(engine);
                }
                finish.push(engine);
                if approach == Approach::SecondEngine {
                    // Leave the road engine on an empty bowl track. The rear
                    // helper now controls the shove. Recover both after work.
                    let park = spare.ok_or(Invalid("no spare bowl for relief engine"))?;
                    reserved.push(park);
                    start.push(engine);
                    let relief = line(park, A, 0);
                    routes.extend(relief.alignments());
                    cuts.insert(slot, vec![self.engine]);
                    steps.extend([
                        relief.away(MoveMode::Pull),
                        Uncouple {
                            after: 1,
                            leave_on: park,
                        },
                        relief.back(),
                    ]);
                    customer.drop_cut(&mut steps, cut)?;
                    steps.extend([
                        relief.away(MoveMode::Pull),
                        Couple {
                            target: slot,
                            at: A,
                        },
                        relief.back(),
                    ]);
                    finish.insert(0, self.engine);
                } else if approach == Approach::SplitAndDouble {
                    let via = bypass.ok_or(Invalid("no splitting track"))?.track;
                    if count != cars.len() || count < 2 {
                        return Err(Invalid("doubling needs the entire cut"));
                    }
                    let (first, second) = cut.split_at(count / 2);
                    cuts.insert(slot, second.to_vec());
                    steps.push(Uncouple {
                        after: 1 + first.len() as u16,
                        leave_on: home,
                    });
                    steps.push(Around {
                        via,
                        cut_mm: length(first)?,
                    });
                    customer.drop_cut(&mut steps, first)?;
                    steps.push(Couple {
                        target: slot,
                        at: A,
                    });
                    steps.push(Around {
                        via,
                        cut_mm: length(second)?,
                    });
                    customer.drop_cut(&mut steps, second)?;
                    requested.extend(first.iter().rev().chain(second.iter().rev()).copied());
                } else if facing && (bypass.is_none() || approach == Approach::Trap) {
                    steps.extend([
                        customer.away(MoveMode::Pull),
                        Uncouple {
                            after: 1,
                            leave_on: track,
                        },
                        Spot {
                            cars: cut.iter().rev().copied().collect(),
                            track,
                        },
                        customer.back(),
                    ]);
                } else {
                    if facing {
                        let via = bypass.ok_or(Invalid("no facing runaround"))?.track;
                        steps.push(Around {
                            via,
                            cut_mm: length(cars)?,
                        });
                    }
                    customer.drop_cut(&mut steps, cut)?;
                }
                if requested.is_empty() {
                    requested.extend(cut.iter().rev().copied());
                }
                (start, finish, YardEventKind::Spot)
            }
        };
        let calls = requested
            .into_iter()
            .map(|car| IndustryCall {
                action,
                car,
                customer: spur.customer,
                track,
                window: ServiceWindowId::new(serial),
            })
            .collect();
        let authorities = reserved
            .iter()
            .map(|&id| {
                (
                    id,
                    vec![Authority {
                        from: depart,
                        to: end,
                        grant: None,
                    }],
                )
            })
            .collect();
        let rules = ManeuverRules {
            cut: self.at,
            depart,
            arriving: formation(start),
            engines_mm: engines,
            sidings,
            limits,
            routes,
            runarounds,
            protections: BTreeSet::from([1]),
            cuts,
            secured: BTreeSet::new(),
            authorities,
            rates: rates.rates(),
            unavailable,
            switches_out: BTreeSet::new(),
        };
        let witness = ManeuverWitness {
            start: rules.arriving.clone(),
            end: formation(finish),
            reservations: reserved.into_iter().map(|r| (r, depart, end)).collect(),
            work: rates.cost(&steps)?,
            steps,
            cut: self.at,
        };
        Ok(Request {
            job,
            service,
            local_time,
            calls,
            plan: LocalWorkPlan {
                id: LocalWorkPlanId(job_id.0),
                job: job_id,
                service: symbol,
                witness,
            },
            rules,
        })
    }
}
