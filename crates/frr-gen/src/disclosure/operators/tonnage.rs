//! Schedule 720 groups physical track maintained by the respondent.
//! Schedule 755 counts operations, including those over another owner's line.
//! A short ton is exactly 907.18474 kg. One million short tons therefore
//! contributes 907,184,740 kg per mm of traversed track, with no mile factor
//! left in the density comparison.
use super::*;

const MILLION_TONS_KG: u128 = 907_184_740;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MassDistance(i128);
impl MassDistance {
    pub fn record(&mut self, kg: u64, mm: u64) -> ResultOf<()> {
        let moment = i128::from(kg).checked_mul(i128::from(mm)).ok_or(INVALID)?;
        self.0 = self.0.checked_add(moment).ok_or(INVALID)?;
        Ok(())
    }
    pub fn kg_mm(self) -> i128 {
        self.0
    }
    pub fn thousand_gross_ton_miles(self) -> ResultOf<u64> {
        round(
            (self.0 as u128).checked_mul(1000).ok_or(INVALID)?,
            MILLION_TONS_KG * u128::from(crate::MILE_MM),
        )
    }
    fn include(&mut self, d: Self) -> ResultOf<()> {
        self.0 = self.0.checked_add(d.0).ok_or(INVALID)?;
        Ok(())
    }
}

/// Both totals in thousand GTM. The 720 operand is the sum of the four
/// class products, never the product of the printed total row. This measures
/// a residual between distinct populations and imposes no equality constraint.
pub fn residual_ppm(class_products: u64, line104: u64) -> ResultOf<i64> {
    let magnitude = round(
        u128::from(class_products.abs_diff(line104)) * 1_000_000,
        u128::from(line104),
    )?;
    let signed = i64::try_from(magnitude).map_err(|_| INVALID)?;
    Ok(if class_products < line104 {
        -signed
    } else {
        signed
    })
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Bin {
    A,
    B,
    C,
    D,
    E,
    F,
}
fn freight(mass: u128, length: u64) -> Bin {
    let unit = MILLION_TONS_KG * u128::from(length);
    if mass >= unit * 20 {
        Bin::A
    } else if mass >= unit * 5 {
        Bin::B
    } else if mass >= unit {
        Bin::C
    } else {
        Bin::D
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Prior {
    year: u16,
    /// Integer part of the previous exact freight moment divided by track mm.
    /// All three classification boundaries are integer kg.
    kg_per_mm: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Usage {
    Line,
    Switching,
    PassengerOnly,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Track {
    class: u8,
    maintained_by: u32,
    track_mm: u64,
    usage: Usage,
    carried: Option<Bin>,
    prior: Option<Prior>,
    passenger_service: bool,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Entry {
    Track {
        reporter: u32,
        year: u16,
        segment: u64,
        track: Track,
    },
    Movement {
        reporter: u32,
        year: u16,
        segment: u64,
        operator: u32,
        mm: u64,
        locomotive_kg: u64,
        trailing_kg: u64,
        passenger_kg: u64,
        nonrevenue_kg: u64,
    },
}

impl Track {
    fn classify(&self, year: u16, current: MassDistance) -> ResultOf<Option<Bin>> {
        match self.usage {
            Usage::PassengerOnly => {
                valid(self.passenger_service && current.0 == 0)?;
                Ok(None)
            }
            Usage::Switching => Ok(Some(Bin::E)),
            Usage::Line => {
                let now = freight(current.0 as u128, self.track_mm);
                let Some(carried) = self.carried else {
                    return Ok(None);
                };
                valid(!matches!(carried, Bin::E | Bin::F))?;
                if now == carried {
                    return Ok(Some(carried));
                }
                let Some(previous) = self.prior.as_ref() else {
                    return Ok(None);
                };
                valid(previous.year.checked_add(1) == Some(year))?;
                let before = freight(u128::from(previous.kg_per_mm), 1);
                Ok(Some(if before == now { now } else { carried }))
            }
        }
    }
}

#[derive(Default)]
struct Traffic {
    freight: MassDistance,
    passenger: MassDistance,
}
#[derive(Default)]
struct Histogram {
    track_mm: u64,
    gross: MassDistance,
}
impl Histogram {
    fn include(&mut self, mm: u64, gross: MassDistance) -> ResultOf<()> {
        add(&mut self.track_mm, mm)?;
        self.gross.include(gross)
    }
}

pub(super) fn project(rows: Vec<Entry>) -> ResultOf<Rows> {
    let mut tracks = BTreeMap::new();
    let mut traffic = BTreeMap::<_, Traffic>::new();
    let mut operating = BTreeMap::<_, [MassDistance; 4]>::new();
    for row in rows {
        match row {
            Entry::Track {
                reporter,
                year,
                segment,
                track,
            } => {
                valid((1..=5).contains(&track.class) && track.track_mm > 0)?;
                valid(tracks.insert((reporter, year, segment), track).is_none())?;
            }
            Entry::Movement {
                reporter,
                year,
                segment,
                operator,
                mm,
                locomotive_kg,
                trailing_kg,
                passenger_kg,
                nonrevenue_kg,
            } => {
                valid(mm > 0)?;
                // Passenger and nonrevenue columns already include their motive
                // power. Only the two freight columns contribute to density.
                let t = traffic.entry((reporter, year, segment)).or_default();
                t.freight.record(locomotive_kg, mm)?;
                t.freight.record(trailing_kg, mm)?;
                t.passenger.record(passenger_kg, mm)?;
                if operator == reporter {
                    let masses = [locomotive_kg, trailing_kg, passenger_kg, nonrevenue_kg];
                    let by_type = operating.entry((reporter, year)).or_default();
                    for (field, mass) in by_type.iter_mut().zip(masses) {
                        field.record(mass, mm)?;
                    }
                }
            }
        }
    }
    let mut bins = BTreeMap::<_, Histogram>::new();
    for ((reporter, year, segment), track) in tracks {
        let t = traffic
            .remove(&(reporter, year, segment))
            .unwrap_or_default();
        if track.maintained_by != reporter || track.class == 5 {
            continue;
        }
        valid(track.passenger_service || t.passenger.0 == 0)?;
        let bin = track.classify(year, t.freight)?;
        if !matches!(track.usage, Usage::PassengerOnly) {
            bins.entry((reporter, year, bin))
                .or_default()
                .include(track.track_mm, t.freight)?;
        }
        if track.passenger_service {
            bins.entry((reporter, year, Some(Bin::F)))
                .or_default()
                .include(track.track_mm, t.passenger)?;
        }
    }
    // An unjoined segment is not evidence that another carrier maintained it.
    valid(traffic.is_empty())?;
    let mut out = vec![];
    for ((reporter, year, bin), h) in bins {
        let miles = miles_thousandths(h.track_mm)?;
        let den = MILLION_TONS_KG * u128::from(h.track_mm);
        let density = round((h.gross.0 as u128).checked_mul(1000).ok_or(INVALID)?, den)?;
        out.push(json!({"schedule":720,"reporter":reporter,"year":year,"category":bin,
            "history_unsupported":bin.is_none(),"track_miles_x1000":miles,"million_gtm_per_track_mile_x1000":density}));
    }
    for ((reporter, year), fields) in operating {
        let mut total = MassDistance::default();
        for f in fields {
            total.include(f)?;
        }
        out.push(json!({"schedule":755,"reporter":reporter,"year":year,
            "freight_locomotive_kgtm":fields[0].thousand_gross_ton_miles()?,
            "freight_trailing_kgtm":fields[1].thousand_gross_ton_miles()?,
            "passenger_kgtm":fields[2].thousand_gross_ton_miles()?,
            "nonrevenue_kgtm":fields[3].thousand_gross_ton_miles()?,
            "line104_kgtm":total.thousand_gross_ton_miles()?}));
    }
    Ok(out)
}
