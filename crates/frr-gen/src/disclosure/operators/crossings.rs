//! FRA crossing inventory and accident reports. A filed combined row is
//! a historical observation, not a live join against corrected components.
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Movement {
    ThroughDay,
    ThroughNight,
    Switching,
    Transit,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Flow {
    movement: Movement,
    count: u32,
    passenger: u32,
    timetable_mph: u16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Equipment {
    signal: bool,
    ptc: bool,
    continuation: bool,
    ptc_yes_ppm: u32,
    filing_error_ppm: u32,
}

#[derive(Deserialize)]
#[serde(tag = "event", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Filing {
    Report {
        year: u16,
        operators: Vec<u32>,
        tracks: u16,
        flows: Vec<Flow>,
        weekly: bool,
        seasonal: bool,
        typical_mph: [u16; 2],
        warning_activation: bool,
        equipment: Equipment,
    },
    Combine {
        primary: u64,
        components: Vec<u64>,
    },
    Verify {
        prior: u64,
        year: u16,
    },
    Copy {
        prior: u64,
        batch: u64,
    },
    Restamp {
        prior: u64,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Inventory {
    id: u64,
    crossing: u64,
    reporter: u32,
    filed_ms: i64,
    filing: Filing,
}

#[derive(Default, Clone)]
struct Counts {
    day: u64,
    night: u64,
    switching: u64,
    transit: u64,
    passenger: u64,
}
impl Counts {
    fn include(&mut self, other: &Self) -> ResultOf<()> {
        add(&mut self.day, other.day)?;
        add(&mut self.night, other.night)?;
        add(&mut self.switching, other.switching)?;
        add(&mut self.transit, other.transit)?;
        add(&mut self.passenger, other.passenger)
    }
    fn total(&self) -> ResultOf<u64> {
        // Passenger service overlaps the movement classes.
        [self.day, self.night, self.switching, self.transit]
            .into_iter()
            .try_fold(0u64, |s, x| s.checked_add(x).ok_or(INVALID))
    }
}

#[derive(Clone)]
struct Report {
    id: u64,
    crossing: u64,
    reporter: u32,
    at: i64,
    year: u16,
    operators: BTreeSet<u32>,
    tracks: u16,
    counts: Counts,
    weekly: bool,
    seasonal: bool,
    max: u16,
    typical: [u16; 2],
    warning: bool,
    signaled: bool,
    combined: bool,
    action: &'static str,
    batch: Option<u64>,
}
impl Report {
    fn row(&self, current: bool) -> ResultOf<Value> {
        let c = &self.counts;
        let total = c.total()?;
        let daily = (!self.weekly).then(|| {
            json!({"through_day":c.day,"through_night":c.night,
              "switching":c.switching,"transit":c.transit,"passenger":c.passenger,"total":total})
        });
        Ok(
            json!({"id":self.id,"crossing":self.crossing,"reporter":self.reporter,"filed_ms":self.at,
            "current":current,"event":self.action,"batch":self.batch,"combined":self.combined,
            "operators":self.operators,"tracks":self.tracks,"daily":daily,
            "weekly":self.weekly.then_some(total),"seasonal":self.seasonal,
            "count_year":self.year,"highest_timetable_mph":self.max,"typical_mph":self.typical,
            "warning_activation":self.warning,"tracksignaled":self.signaled}),
        )
    }
}

pub(super) fn inventory(
    mut rows: Vec<Inventory>,
    w: &ReportWindow,
    noise: &mut Noise,
) -> ResultOf<Rows> {
    rows.sort_by_key(|r| (r.filed_ms, r.id));
    let mut history = BTreeMap::<u64, Report>::new();
    let mut current = BTreeMap::new();
    let mut order = vec![];
    for Inventory {
        id,
        crossing,
        reporter,
        filed_ms,
        filing,
    } in rows
    {
        valid(
            id > 0 && filed_ms >= 0 && filed_ms <= w.release_cut_ms && !history.contains_key(&id),
        )?;
        let lookup = |prior: &u64| -> ResultOf<&Report> {
            history
                .get(prior)
                .filter(|r| r.crossing == crossing)
                .ok_or(INVALID)
        };
        let mut report = match filing {
            Filing::Report {
                year,
                operators,
                tracks,
                flows,
                weekly,
                seasonal,
                typical_mph,
                warning_activation,
                equipment,
            } => {
                valid(tracks > 0 && year > 0 && !operators.is_empty() && (!seasonal || weekly))?;
                let ids = BTreeSet::from_iter(operators.iter().copied());
                valid(ids.len() == operators.len())?;
                let mut counts = Counts::default();
                let mut max = 0;
                for f in flows {
                    valid(f.passenger <= f.count && (f.count == 0 || f.timetable_mph > 0))?;
                    let slot = match f.movement {
                        Movement::ThroughDay => &mut counts.day,
                        Movement::ThroughNight => &mut counts.night,
                        Movement::Switching => &mut counts.switching,
                        Movement::Transit => &mut counts.transit,
                    };
                    add(slot, u64::from(f.count))?;
                    add(&mut counts.passenger, u64::from(f.passenger))?;
                    max = max.max(f.timetable_mph);
                }
                valid(!weekly || counts.total()? < 7)?;
                valid(typical_mph[0] <= typical_mph[1] && typical_mph[1] <= max)?;
                // Timetable speed and the typical range can differ. Neither
                // infers equipment. An approval can coexist with a truthful
                // Yes. Keep a separate reporting draw for PTC-only territory.
                let ptc = noise.chance(id, 0, equipment.ptc_yes_ppm)?;
                let error = noise.chance(
                    id,
                    if equipment.continuation { 2 } else { 1 },
                    equipment.filing_error_ppm,
                )?;
                Report {
                    id,
                    crossing,
                    reporter,
                    at: filed_ms,
                    year,
                    operators: ids,
                    tracks,
                    counts,
                    weekly,
                    seasonal,
                    max,
                    typical: typical_mph,
                    warning: warning_activation,
                    signaled: (equipment.signal || (equipment.ptc && ptc)) ^ error,
                    combined: false,
                    action: "report",
                    batch: None,
                }
            }
            Filing::Combine {
                primary,
                components,
            } => {
                let mut result = lookup(&primary)?.clone();
                valid(
                    result.reporter == reporter
                        && components.contains(&primary)
                        && components.len() >= 2,
                )?;
                let mut reporters = BTreeSet::new();
                let mut counts = Counts::default();
                for component in components {
                    let r = lookup(&component)?;
                    valid(
                        !r.combined
                            && r.weekly == result.weekly
                            && r.seasonal == result.seasonal
                            && reporters.insert(r.reporter),
                    )?;
                    counts.include(&r.counts)?;
                }
                valid(!result.weekly || counts.total()? < 7)?;
                result.counts = counts;
                result.action = "combined";
                result.combined = true;
                result
            }
            Filing::Verify { prior, year } => {
                let mut r = lookup(&prior)?.clone();
                valid(year >= r.year)?;
                r.year = year;
                r.action = "verified";
                r.batch = None;
                r
            }
            Filing::Copy { prior, batch } => {
                let mut r = lookup(&prior)?.clone();
                r.action = "copied";
                r.batch = Some(batch);
                r
            }
            Filing::Restamp { prior } => {
                let mut r = lookup(&prior)?.clone();
                r.action = "restamped";
                r
            }
        };
        valid(report.reporter == reporter)?;
        report.at = filed_ms;
        report.id = id;
        current.insert((crossing, reporter, report.combined), id);
        order.push(id);
        history.insert(id, report);
    }
    order
        .into_iter()
        .map(|id| {
            let r = &history[&id];
            r.row(current[&(r.crossing, r.reporter, r.combined)] == id)
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Basis {
    Track,
    Route,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Reporter {
    carrier: u32,
    report_id: u64,
    obliged: bool,
    basis: Basis,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Incident {
    incident: u64,
    exposure: u32,
    hazard_ppm: u32,
    point_mm: i64,
    gross_ton_miles: u64,
    track_mm: u64,
    route_mm: u64,
    position_error_mm: u32,
    density_error_ppm: u32,
    reporters: Vec<Reporter>,
}

pub(super) fn incidents(input: Vec<Incident>, noise: &mut Noise) -> ResultOf<Rows> {
    let mut ids = BTreeSet::new();
    let mut incidents = BTreeSet::new();
    let mut out = BTreeMap::new();
    for s in input {
        valid(
            incidents.insert(s.incident)
                && s.hazard_ppm <= 1_000_000
                && s.density_error_ppm <= 1_000_000,
        )?;
        // Linear exposure model with an explicit probability ceiling.
        let chance = s.exposure.saturating_mul(s.hazard_ppm).min(1_000_000);
        if !noise.chance(s.incident, 0, chance)? {
            continue;
        }
        let mut reporters = BTreeMap::new();
        for r in s.reporters.into_iter().filter(|r| r.obliged) {
            valid(ids.insert(r.report_id) && reporters.insert(r.carrier, r).is_none())?;
        }
        valid(!reporters.is_empty())?;
        for (&carrier, r) in &reporters {
            let (basis, mm) = match r.basis {
                Basis::Track => ("track", s.track_mm),
                Basis::Route => ("route", s.route_mm),
            };
            let error = noise.offset(r.report_id, 1, s.density_error_ppm)?;
            let scale = u128::try_from(1_000_000 + error).map_err(|_| INVALID)?;
            let density = round(
                u128::from(s.gross_ton_miles) * u128::from(crate::MILE_MM) * scale,
                u128::from(mm) * 1_000_000,
            )?;
            let point = s
                .point_mm
                .checked_add(noise.offset(r.report_id, 2, s.position_error_mm)?)
                .ok_or(INVALID)?;
            let references = reporters
                .values()
                .filter(|v| v.carrier != carrier)
                .map(|v| v.report_id)
                .collect::<Vec<_>>();
            out.insert(
                r.report_id,
                json!({"carrier":carrier,"report_id":r.report_id,"references":references,
                "point_mm":point,"basis":basis,"tons_per_mile":density}),
            );
        }
    }
    Ok(out.into_values().collect())
}
