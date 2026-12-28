//! Prove the two-person menus against all reachable duty histories. The
//! reference timetable records only the first-out path. A named alternative
//! has its own rest, release and subsequent turn order.
use crate::family_freeze::menus::{Call, Pair, crew_call};
use frr_core::{
    Digest,
    key::EntityKey,
    service::{AssignmentId, AssignmentRef},
    time::{Tick, TickInterval},
};
use frr_crew::{
    hos::synthetic::{
        ActivityKind, ActivityRecord, DutyHistory, DutyProposal, HistoryBasis, HosRegime, StartKind,
    },
    roster::{CallOutcome, Certification, CrewJob, Employee, Role, Roster, TerritoryQualification},
};
use frr_gen::generated::{GeneratedTables, ShortlineCards, mini::DAYS, shortline::Assignment};

const DAY: i64 = 86_400_000;
const YARD: u32 = 1;
const US: u32 = 1;

pub(super) struct Week {
    pub employees: Vec<Employee>,
    pub calls: Vec<CrewJob>,
    pub regime: HosRegime,
    menus: Vec<[Pair; 2]>,
    reference: Vec<EntityKey>,
}

fn employee(
    t: &GeneratedTables,
    turn: usize,
    id: EntityKey,
    a: Assignment,
    scenario: Digest,
) -> Result<Employee, String> {
    let card = t.mini_card().map_err(|e| e.to_string())?;
    let row = t
        .employees
        .iter()
        .find(|e| e.key == id && e.value.board == t.boards[0].key)
        .ok_or("mini employee not on declared board")?;
    let mut mark_off = Vec::new();
    if row.value.available_at > Tick::ZERO {
        mark_off.push(TickInterval {
            start: Tick::ZERO,
            end: row.value.available_at,
        });
    }
    // Each shift has a dated credential and territory window. Nothing is
    // extended implicitly from day one to cover an expired qualification.
    let mut certificates = Vec::new();
    let mut territories = Vec::new();
    for day in 0..DAYS {
        let offset = i64::from(day) * DAY;
        let interval = |start, end| TickInterval {
            start: Tick::new(start + offset),
            end: Tick::new(end + offset),
        };
        if usize::from(card.off_turn[usize::from(day)]) == turn {
            mark_off.push(interval(0, DAY));
        }
        certificates.push(Certification {
            role: if turn < 2 {
                Role::Engineer
            } else {
                Role::Conductor
            },
            jurisdiction: US,
            valid: interval(a.credential_from_ms, a.credential_until_ms),
        });
        territories.push(TerritoryQualification {
            territory: a.territory.get(),
            valid: interval(0, a.territory_until_ms),
        });
    }
    Ok(Employee {
        id,
        operating_carriers: vec![a.carrier],
        terminal: YARD,
        board_rank: turn as u32,
        certificates,
        territories,
        mark_off,
        rest_windows: vec![TickInterval {
            start: Tick::ZERO,
            end: Tick::new(i64::from(DAYS) * DAY),
        }],
        history: DutyHistory {
            employee: id,
            basis: HistoryBasis::DeclaredRested { scenario },
            from: Tick::ZERO,
            through: Tick::ZERO,
            records: vec![],
        },
    })
}

impl Week {
    pub fn build(t: &GeneratedTables, scenario: Digest) -> Result<Self, String> {
        let card = t.mini_card().map_err(|e| e.to_string())?;
        let (tour, a) = ShortlineCards::load()
            .map_err(|e| e.to_string())?
            .crew_terms();
        let [board] = t.boards.as_slice() else {
            return Err("mini needs one board".into());
        };
        if t.employees.len() != 4
            || board.value.len() != 4
            || t.schedules.len() != usize::from(DAYS)
            || i128::from(a.prior_rest_ms) < i128::from(tour.minimum_rest_ms)
        {
            return Err("incomplete mini week or opening rest".into());
        }
        let employees = board
            .value
            .iter()
            .enumerate()
            .map(|(i, &id)| employee(t, i, id, a, scenario))
            .collect::<Result<Vec<_>, _>>()?;
        let regime = HosRegime {
            scenario,
            id: a.duty_row.get(),
            version: 1,
            minimum_rest_ms: tour.minimum_rest_ms,
            max_tour_duty_ms: tour.max_tour_duty_ms,
            rolling: None,
        };
        let mut calls = Vec::new();
        let mut menus = Vec::new();
        let mut reference = Vec::new();
        let yard = t
            .sites
            .iter()
            .find(|s| s.value.role == "yard")
            .ok_or("missing mini terminal")?
            .key;
        for (day, train) in t.schedules.iter().enumerate() {
            let job = &train.value;
            let mut at = job.ready;
            let mut place = yard;
            let mut suffix = Vec::new();
            for id in &job.legs {
                let (s, leg) = t
                    .services
                    .iter()
                    .zip(&t.legs)
                    .find(|(s, _)| s.key == *id)
                    .ok_or("missing mini movement")?;
                let w = s.value.window;
                if s.value.train != train.key
                    || s.value.origin != place
                    || w.start < at
                    || leg.spec().operating_carrier != a.carrier
                {
                    return Err("mini duty diverges from service".into());
                }
                if w.start > at {
                    suffix.push(ActivityRecord {
                        from: at,
                        to: w.start,
                        activity: ActivityKind::YardOrLocalWork,
                    });
                }
                suffix.push(ActivityRecord {
                    from: w.start,
                    to: w.end,
                    activity: ActivityKind::Operating,
                });
                at = w.end;
                place = s.value.destination;
            }
            let release = at
                .get()
                .checked_add(i64::try_from(tour.securement_ms).map_err(|_| "invalid securement")?)
                .ok_or("release tick overflow")?;
            if place != yard || suffix.is_empty() || release > (day as i64 + 1) * DAY {
                return Err("mini turn did not return to its terminal in the service day".into());
            }
            suffix.push(ActivityRecord {
                from: at,
                to: Tick::new(release),
                activity: ActivityKind::Securement,
            });
            let call = job
                .ready
                .get()
                .checked_sub(card.call_lead_ms)
                .ok_or("call tick overflow")?;
            if call < day as i64 * DAY {
                return Err("call before mini duty day".into());
            }
            calls.push(CrewJob {
                id: AssignmentRef {
                    id: AssignmentId::new(day as u32 + 1),
                    version: 1,
                },
                operating_carrier: a.carrier,
                origin: YARD,
                destination: YARD,
                territories: vec![a.territory.get()],
                jurisdictions: vec![US],
                call_at: Tick::new(call),
                lead_ms: card.call_lead_ms as u64,
                duty: DutyProposal {
                    start: StartKind::Report,
                    suffix,
                },
            });
            menus.push(card.pairs(&board.value, day).map_err(|e| e.to_string())?);
            reference.push(job.crew);
        }
        Ok(Self {
            employees,
            calls,
            regime,
            menus,
            reference,
        })
    }

    pub fn prove(&self) -> Result<usize, String> {
        if self.calls.len() != usize::from(DAYS) || self.employees.len() != 4 {
            return Err("mini call count changed".into());
        }
        let board = Roster::new(self.employees.clone())
            .map_err(|e| format!("invalid mini board: {e:?}"))?;
        self.branch(&board, 0, true)
    }

    fn branch(&self, board: &Roster, day: usize, reference: bool) -> Result<usize, String> {
        let Some(job) = self.calls.get(day) else {
            return Ok(1);
        };
        let rules = std::slice::from_ref(&self.regime);
        let mut automatic = board.clone();
        let CallOutcome::Call {
            engineer,
            conductor,
            ..
        } = automatic
            .assign(job, rules)
            .map_err(|e| format!("invalid mini call: {e:?}"))?
        else {
            return Err(format!("mini call {} held", day + 1));
        };
        let chosen = [engineer, conductor];
        let expected = self.menus[day];
        if !expected.contains(&chosen)
            || (reference && engineer != self.reference[day])
            || (day == 0 && chosen != expected[0])
        {
            return Err("first-out assignment absent from the frozen mini menu".into());
        }
        let report = job.duty.suffix.first().ok_or("no duty report")?.from;
        let release = job.duty.suffix.last().ok_or("no final release")?.to;
        let mut leaves = 0;
        let mut accepted = Vec::new();
        for eng in &self.employees[..2] {
            for cond in &self.employees[2..] {
                let pair = [eng.id, cond.id];
                let named = [(Role::Engineer, eng.id), (Role::Conductor, cond.id)];
                let mut next = board.clone();
                let Ok(deadlines) = next.assign_named(job, &named, rules) else {
                    continue;
                };
                // The synthetic board checks certification at report. The
                // mini also requires uninterrupted coverage until release.
                for (role, id) in named {
                    let e = next.employee(id).ok_or("crew member lost on release")?;
                    if !e.certificates.iter().any(|c| {
                        c.role == role
                            && c.jurisdiction == US
                            && c.valid.start <= report
                            && c.valid.end >= release
                    }) || e.history.through != release
                        || !deadlines
                            .iter()
                            .any(|d| d.employee == id && d.final_release >= release)
                    {
                        return Err("mini qualifications or duty end before release".into());
                    }
                }
                accepted.push((pair, next));
            }
        }
        if !accepted.iter().map(|(pair, _)| *pair).eq(expected) {
            return Err(format!(
                "complete eligible rosters changed on day {}",
                day + 1
            ));
        }
        // The binding lists pairs by identity. The board can rotate the
        // first-out pair, which must also lead the menu on non-default paths.
        accepted.sort_by_key(|(pair, _)| *pair != chosen);
        let ordered: Vec<_> = accepted.iter().map(|(pair, _)| *pair).collect();
        let menu = crew_call(&ordered)?;
        if menu.first() != Some(&Call::Assign(chosen)) || menu.len() != accepted.len() {
            return Err("frozen menu missed an eligible turn".into());
        }
        for (action, (pair, next)) in menu.into_iter().zip(accepted) {
            if action != Call::Assign(pair) {
                return Err("mini crew action broke a roster".into());
            }
            leaves += self.branch(&next, day + 1, reference && pair == chosen)?;
        }
        Ok(leaves)
    }
}
