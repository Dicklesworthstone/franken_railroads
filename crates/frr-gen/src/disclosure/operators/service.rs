//! EP 724 service reports and Form 55 system-month marginals.
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Start {
    TrainArrival,
    CustomerRelease,
    InterchangeReceipt,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum End {
    TrainDeparture,
    ActualPlacement,
    ConstructivePlacement,
    InterchangeOffer,
    InterchangeDelivery,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Service {
    Week {
        reporter: String,
        publisher_label: u32,
        days: u8,
        revision: u32,
    },
    Train {
        day: u8,
        train_type: u16,
        mm: u64,
        millis: u64,
        line_haul: bool,
    },
    Visit {
        day: u8,
        terminal: u32,
        start: Start,
        end: End,
        start_ms: i64,
        end_ms: i64,
        run_through: bool,
        stored: bool,
        bad_order: bool,
        maintenance: bool,
    },
}

#[derive(Default)]
struct Dwell {
    processed: u64,
    count: u64,
    millis: u64,
}

fn covered(days: u8, day: u8) -> ResultOf<bool> {
    valid(day < 7)?;
    Ok(days & (1 << day) != 0)
}

pub(super) fn performance(rows: Vec<Service>, w: &ReportWindow) -> ResultOf<Rows> {
    let mut header = None;
    for row in &rows {
        if let Service::Week {
            reporter,
            publisher_label,
            days,
            revision,
        } = row
        {
            valid(
                header.is_none()
                    && (1..=127).contains(days)
                    && (1..=8).contains(&reporter.len())
                    && reporter.bytes().all(|c| c.is_ascii_uppercase()),
            )?;
            valid_day(*publisher_label)?;
            // UP's effective date and the publisher's week label are distinct.
            // No mapping from Wednesday to the filing deadline is assumed.
            let method = match reporter.as_str() {
                "UP" if *publisher_label < 20191211 => {
                    return Err(unverified("UP predecessor arrival/departure definition"));
                }
                "UP" => "UP-2019-12-02",
                _ => "EP724-discovery-v1",
            };
            header = Some((reporter.clone(), *publisher_label, *days, *revision, method));
        }
    }
    let Some((reporter, label, days, revision, method)) = header else {
        if rows.is_empty() {
            return Ok(vec![]);
        }
        return Err(INVALID);
    };
    let mut speed = BTreeMap::new();
    let mut terminals = BTreeMap::<_, Dwell>::new();
    let (mut total_ms, mut count) = (0, 0);
    for row in rows {
        match row {
            Service::Week { .. } => {}
            Service::Train {
                day,
                train_type,
                mm,
                millis,
                line_haul,
            } => {
                if !covered(days, day)? || !line_haul {
                    continue;
                }
                valid(millis > 0)?;
                for class in [None, Some(train_type)] {
                    let (distance, time) = speed.entry(class).or_insert((0, 0));
                    add(distance, mm)?;
                    add(time, millis)?;
                }
            }
            Service::Visit {
                day,
                terminal,
                start,
                end,
                start_ms,
                end_ms,
                run_through,
                stored,
                bad_order,
                maintenance,
            } => {
                // Visit endpoints have already been paired by car, with a
                // terminal named by the reporter. Assign the visit to its end.
                valid(
                    start_ms >= 0 && start_ms < end_ms && (w.start_ms..w.end_ms).contains(&end_ms),
                )?;
                if !covered(days, day)? || run_through {
                    continue;
                }
                if reporter != "UP"
                    && (!matches!(start, Start::TrainArrival)
                        || !matches!(end, End::TrainDeparture))
                {
                    return Err(unverified("non-UP customer or interchange endpoint"));
                }
                let stat = terminals.entry(terminal).or_default();
                add(&mut stat.processed, 1)?;
                if reporter == "UP" && (stored || bad_order || maintenance) {
                    continue;
                }
                let duration = (end_ms - start_ms) as u64;
                add(&mut stat.count, 1)?;
                add(&mut stat.millis, duration)?;
                add(&mut total_ms, duration)?;
                add(&mut count, 1)?;
            }
        }
    }
    let mut result = vec![
        json!({"reporter":reporter,"publisher_label":label,"method":method,
        "days":days,"partial":days!=127,"revision":revision,"release_cut_ms":w.release_cut_ms}),
    ];
    for (class, (mm, ms)) in speed {
        let mph = round(
            u128::from(mm) * 3_600_000_000,
            u128::from(ms) * u128::from(crate::MILE_MM),
        )?;
        result.push(json!({"train_type":class,"mph_x1000":mph}));
    }
    let mut dwell = |terminal: Option<u32>, millis: u64, visits: u64| -> ResultOf<()> {
        if visits > 0 {
            let hours = round(u128::from(millis), 3600 * u128::from(visits))?;
            result.push(json!({"terminal":terminal,"hours_x1000":hours}));
        }
        Ok(())
    };
    // Aggregate before ranking. Neither the number of terminals nor the
    // sum of the ten disclosed means is the system denominator.
    dwell(None, total_ms, count)?;
    let mut ranked = terminals.into_iter().collect::<Vec<_>>();
    ranked.sort_by_key(|(id, s)| (std::cmp::Reverse(s.processed), *id));
    for (id, s) in ranked.into_iter().take(10) {
        dwell(Some(id), s.millis, s.count)?;
    }
    Ok(result)
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Movement {
    Freight,
    YardSwitching,
    Other,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Form55 {
    system: u32,
    class_i: bool,
    month: u32,
    hq_county: Option<u32>,
    movement: Movement,
    mm: u64,
    employee_minutes: u64,
}

#[derive(Default)]
struct Mileage {
    distances: [u64; 3],
    employee_minutes: u64,
    labels: BTreeSet<u32>,
}

/// The only spatial information in a Form 55 export is a provenance label.
/// A consumer must request the supported system and month explicitly.
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct SystemMonth {
    pub system: u32,
    pub month: u32,
    pub hq_labels: BTreeSet<u32>,
    pub freight_miles_x1000: u64,
    pub yard_miles_x1000: u64,
    pub other_miles_x1000: u64,
    pub employee_minutes: u64,
}
impl SystemMonth {
    pub fn at_support(&self, support: ReportSupport, system: u32, month: u32) -> ResultOf<&Self> {
        valid(
            support == ReportSupport::SystemMonth && system == self.system && month == self.month,
        )?;
        Ok(self)
    }
}

pub(super) fn mileage(input: Vec<Form55>) -> ResultOf<Rows> {
    let mut groups = BTreeMap::<_, Mileage>::new();
    for s in input.into_iter().filter(|s| s.class_i) {
        valid((1..=12).contains(&(s.month % 100)) && (1000..=9999).contains(&(s.month / 100)))?;
        let g = groups.entry((s.system, s.month)).or_default();
        if let Some(label) = s.hq_county {
            g.labels.insert(label);
        }
        let column = match s.movement {
            Movement::Freight => 0,
            Movement::YardSwitching => 1,
            Movement::Other => 2,
        };
        add(&mut g.distances[column], s.mm)?;
        add(&mut g.employee_minutes, s.employee_minutes)?;
    }
    groups
        .into_iter()
        .map(|((system, month), g)| {
            let item = SystemMonth {
                system,
                month,
                hq_labels: g.labels,
                employee_minutes: g.employee_minutes,
                freight_miles_x1000: miles_thousandths(g.distances[0])?,
                yard_miles_x1000: miles_thousandths(g.distances[1])?,
                other_miles_x1000: miles_thousandths(g.distances[2])?,
            };
            serde_json::to_value(item).map_err(|_| INVALID)
        })
        .collect()
}
