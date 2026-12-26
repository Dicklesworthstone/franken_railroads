//! Earlier activity determines allocation weights, never the gallons.
//! Keep shares exact through county clipping and carrier aggregation.
use super::*;
use frr_core::quantity::Rational;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Clip {
    county: u32,
    mm: u64,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Entry {
    Fuel {
        carrier: u32,
        class: u8,
        inventory_year: u16,
        activity_year: u16,
        gallons: u64,
        mg_per_gallon: u32,
    },
    Link {
        link: u64,
        year: u16,
        carriers: Vec<u32>,
        exposure: u64,
        length_mm: u64,
        clips: Vec<Clip>,
    },
}

fn plus(value: &mut Rational, delta: Rational) -> ResultOf<()> {
    *value = value.checked_add(delta).map_err(|_| INVALID)?;
    Ok(())
}
fn mul(value: Rational, other: Rational) -> ResultOf<Rational> {
    value.checked_mul(other).map_err(|_| INVALID)
}
fn as_units(r: Rational, scale: u64) -> ResultOf<u64> {
    let n = u128::try_from(r.num).map_err(|_| INVALID)?;
    round(
        n.checked_mul(u128::from(scale)).ok_or(INVALID)?,
        r.den.get(),
    )
}

pub(super) fn emissions(input: Vec<Entry>) -> ResultOf<Rows> {
    let mut fuel = BTreeMap::new();
    let mut links = BTreeMap::new();
    let mut vintage = None;
    for item in input {
        match item {
            Entry::Fuel {
                carrier,
                class,
                inventory_year,
                activity_year,
                gallons,
                mg_per_gallon,
            } => {
                valid((1..=3).contains(&class) && activity_year < inventory_year)?;
                valid(
                    *vintage.get_or_insert((inventory_year, activity_year))
                        == (inventory_year, activity_year),
                )?;
                valid(
                    fuel.insert(carrier, (class, gallons, mg_per_gallon))
                        .is_none(),
                )?;
            }
            Entry::Link {
                link,
                year,
                carriers,
                exposure,
                length_mm,
                clips,
            } => {
                valid(
                    !carriers.is_empty()
                        && length_mm > 0
                        && links
                            .insert(link, (year, carriers, exposure, length_mm, clips))
                            .is_none(),
                )?;
            }
        }
    }
    if links.is_empty() && fuel.is_empty() {
        return Ok(vec![]);
    }
    let (inventory_year, activity_year) = vintage.ok_or(INVALID)?;
    let mut weights = BTreeMap::<u32, BTreeMap<u32, Rational>>::new();
    for (year, carriers, exposure, length, clips) in links.into_values() {
        valid(year == activity_year)?;
        let mut eligible = BTreeSet::new();
        let mut class_i = 0_u128;
        for &c in &carriers {
            valid(eligible.insert(c))?;
            class_i += u128::from(fuel.get(&c).ok_or(INVALID)?.0 == 1);
        }
        let mut covered = 0;
        for clip in clips {
            valid(clip.mm > 0)?;
            add(&mut covered, clip.mm)?;
            for &c in &carriers {
                let weight = if fuel[&c].0 == 1 {
                    let share =
                        Rational::new(i128::from(exposure), class_i).map_err(|_| INVALID)?;
                    mul(
                        share,
                        Rational::new(i128::from(clip.mm), u128::from(length))
                            .map_err(|_| INVALID)?,
                    )?
                } else {
                    Rational::from_integer(i128::from(clip.mm))
                };
                plus(
                    weights
                        .entry(c)
                        .or_default()
                        .entry(clip.county)
                        .or_insert(Rational::ZERO),
                    weight,
                )?;
            }
        }
        valid(covered == length)?;
    }
    let mut totals = BTreeMap::new();
    for (carrier, (_, gallons, factor)) in fuel {
        let county = weights.remove(&carrier).ok_or(INVALID)?;
        let mut denominator = Rational::ZERO;
        for &m in county.values() {
            plus(&mut denominator, m)?;
        }
        let rate = Rational::from_integer(i128::from(gallons))
            .checked_div(denominator)
            .map_err(|_| INVALID)?;
        for (id, m) in county {
            let (volume, emissions) = totals.entry(id).or_insert((Rational::ZERO, Rational::ZERO));
            let allocated = mul(m, rate)?;
            plus(volume, allocated)?;
            plus(
                emissions,
                mul(allocated, Rational::from_integer(i128::from(factor)))?,
            )?;
        }
    }
    totals.into_iter().map(|(county,(volume,mass))|{
        Ok(json!({"county":county,"inventory_year":inventory_year,"activity_year":activity_year,
            "gallons_x1000":as_units(volume,1000)?,"emissions_mg":as_units(mass,1)?}))
    }).collect()
}

/// Anchors retain reference dates, support identifiers and ambiguous matches.
/// A tier is an interval, never a fabricated count at the midpoint.
#[derive(Serialize, Deserialize)]
#[serde(tag = "support", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Anchor {
    Corridor {
        corridor: u32,
        from: u32,
        to: u32,
        trains: u32,
        ambiguous: bool,
    },
    Tier {
        corridor: u32,
        as_of: u32,
        lower: u32,
        upper_exclusive: Option<u32>,
        ambiguous: bool,
    },
    Canada {
        province: u16,
        from: u32,
        to: u32,
        tonnes: u64,
        ambiguous: bool,
    },
    Mexico {
        operator: u32,
        origin: u16,
        destination: u16,
        from: u32,
        to: u32,
        tonnes: u64,
        ambiguous: bool,
    },
}

pub(super) fn anchors(input: Vec<Anchor>) -> ResultOf<Rows> {
    input
        .into_iter()
        .map(|row| {
            match row {
                Anchor::Tier {
                    as_of,
                    lower,
                    upper_exclusive,
                    ..
                } => {
                    valid_day(as_of)?;
                    valid(upper_exclusive.is_none_or(|u| u > lower))?;
                }
                Anchor::Corridor { from, to, .. }
                | Anchor::Canada { from, to, .. }
                | Anchor::Mexico { from, to, .. } => {
                    valid_day(from)?;
                    valid_day(to)?;
                    valid(from < to)?;
                }
            }
            serde_json::to_value(row).map_err(|_| INVALID)
        })
        .collect()
}
