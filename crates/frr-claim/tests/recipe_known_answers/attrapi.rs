//! SICT and the monthly open-data release have distinct supports. A
//! publisher-defined record quotient says nothing about trip length.
use super::pack::{ANNUAL, Files, MONTH, certified, hash};
use frr_claim::{
    reduce::{Contribution, Quantity, reduce_extensive, reduce_ratio},
    scope::{About, PopulationRef},
};
use frr_core::{
    quantity::{Rational, Rounding},
    refusal::Refusal,
};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Printed {
    table: String,
    million_tonne_km: String,
    thousand_tonnes: String,
    printed_km: String,
}

// Convert the decimal before changing units. Never pool the two tables.
fn scaled(decimal: &str, factor: i64) -> i64 {
    let (whole, frac) = decimal.split_once('.').unwrap_or((decimal, ""));
    assert!(
        whole
            .bytes()
            .chain(frac.bytes())
            .all(|c| c.is_ascii_digit())
    );
    let base = 10_i64.pow(frac.len().try_into().unwrap());
    assert_eq!(factor % base, 0);
    format!("{whole}{frac}")
        .parse::<i64>()
        .unwrap()
        .checked_mul(factor / base)
        .unwrap()
}

pub fn print_distance(value: Rational, places: u32) -> String {
    let scale = 10_i128.pow(places);
    let (rounded, _) = value
        .checked_mul(Rational::from_integer(scale))
        .unwrap()
        .rounded(Rounding::HalfEven)
        .unwrap();
    if places == 0 {
        return rounded.to_string();
    }
    format!(
        "{}.{:0width$}",
        rounded / scale,
        rounded % scale,
        width = places as usize
    )
}

#[derive(Debug, PartialEq, Eq)]
pub struct Record {
    pub about: About,
    pub km: Rational,
    pub tonnes: i64,
    pub tonne_km: i64,
    distance_support: PopulationRef,
    mass_support: PopulationRef,
}

// A common population here is the published *record*, never an O-D or
// movement set. Keep the two quantities to refuse unsupported requests.
fn record(
    files: Files,
    key: &str,
    tonne_km: i64,
    tonnes: i64,
    distance_support: PopulationRef,
    mass_support: PopulationRef,
) -> Record {
    let body = files.body();
    let pop = body.reporter_perimeter;
    let distance = files.cell(key, "tonne-km", tonne_km, pop);
    let mass = files.cell(key, "tonnes", tonnes, pop);
    let km = reduce_ratio(&[distance.part], &[mass.part], &body).unwrap();
    Record {
        about: About::Record,
        distance_support,
        mass_support,
        km,
        tonne_km,
        tonnes,
    }
}

pub fn annual() -> Vec<(Record, String)> {
    ANNUAL
        .rows::<Printed>()
        .into_iter()
        .map(|row| {
            let r = record(
                ANNUAL,
                &row.table,
                scaled(&row.million_tonne_km, 1_000_000),
                scaled(&row.thousand_tonnes, 1_000),
                // Cuadro 2.2.11 gives two ambiguous "a" footnotes. Keep
                // the source column identities until a mapping is evidenced.
                PopulationRef::from_digest(super::pack::framed(&[&row.table, "tonne-km"])),
                PopulationRef::from_digest(super::pack::framed(&[&row.table, "net tonnes"])),
            );
            #[cfg(feature = "mut-recipe-float-ratio")]
            let r = {
                eprintln!("MUTANT_ACTIVATED: mut-recipe-float-ratio (round before comparison)");
                let early = (r.tonne_km as f64 / r.tonnes as f64 * 10.0).round();
                Record {
                    km: Rational::new(early as i128, 10).unwrap(),
                    ..r
                }
            };
            (r, row.printed_km)
        })
        .collect()
}

pub fn physical_haul(files: Files, r: &Record) -> Result<Rational, Box<Refusal>> {
    if cfg!(feature = "mut-recipe-attrapi-ratio-as-mean-haul") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-recipe-attrapi-ratio-as-mean-haul (record relabelled as physical)"
        );
        return Ok(r.km);
    }
    // Use the source populations, not the common reporting scope.
    let distance = files.cell("total", "tonne-km", r.tonne_km, r.distance_support);
    let mass = files.cell("total", "tonnes", r.tonnes, r.mass_support);
    reduce_ratio(&[distance.part], &[mass.part], &files.body())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Movement {
    movement: String,
    tonnes: Option<i64>,
    tonne_km: i64,
    #[serde(default)]
    plant: bool,
    pub od: Option<String>,
}

pub struct Monthly {
    pub published: Record,
    pub like: Rational,
    pub net: Vec<String>,
    pub all: Vec<String>,
    pub paired_tonne_km: Rational,
    pub od: BTreeMap<String, i64>,
}

fn extensive(parts: &[Contribution]) -> Quantity {
    reduce_extensive(
        parts,
        &certified(
            &MONTH.body(),
            parts,
            "one distinct movement type per fixture row",
        ),
    )
    .unwrap()
}

pub fn monthly(plant: bool) -> Monthly {
    from_trace(MONTH.rows(), plant)
}

pub fn from_trace(rows: Vec<Movement>, plant: bool) -> Monthly {
    let mut distance = vec![];
    let mut mass = vec![];
    let mut paired = vec![];
    let mut net = vec![];
    let mut all = vec![];
    let mut od = BTreeMap::new();
    let by_distance = PopulationRef::from_digest(hash("all movements"));
    let by_mass = PopulationRef::from_digest(hash("local + remitido"));
    for row in rows.into_iter().filter(|r| !r.plant || plant) {
        let k = row.movement;
        assert!(!all.contains(&k), "movement type repeated {k}");
        all.push(k.clone());
        distance.push(MONTH.cell(&k, "tonne-km", row.tonne_km, by_distance).part);
        if let Some(pair) = row.od {
            assert!(od.insert(pair, row.tonne_km).is_none());
        }
        let included = matches!(k.as_str(), "local" | "remitido");
        if cfg!(feature = "mut-recipe-attrapi-tonnes-all-types")
            && !included
            && row.tonnes.is_some()
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-recipe-attrapi-tonnes-all-types (add received and transit tonnes)"
            );
        } else if !included {
            continue;
        }
        let weight = row.tonnes.expect("required net tonnes");
        mass.push(MONTH.cell(&k, "tonnes", weight, by_mass).part);
        paired.push(MONTH.cell(&k, "tonne-km", row.tonne_km, by_mass).part);
        net.push(k);
    }
    let tonnes = extensive(&mass).value;
    let tonne_km = extensive(&distance).value;
    assert_eq!((tonnes.den.get(), tonne_km.den.get()), (1, 1));
    let published = record(
        MONTH,
        "published totals",
        tonne_km.num.try_into().unwrap(),
        tonnes.num.try_into().unwrap(),
        by_distance,
        by_mass,
    );
    let like = reduce_ratio(&paired, &mass, &MONTH.body()).unwrap();
    let paired_tonne_km = extensive(&paired).value;
    let same = record(
        MONTH,
        "paired movements",
        paired_tonne_km.num.try_into().unwrap(),
        published.tonnes,
        by_mass,
        by_mass,
    );
    assert_eq!(
        physical_haul(MONTH, &same).unwrap(),
        like,
        "the like-population total and the individually paired movements must agree"
    );
    Monthly {
        published,
        like,
        net,
        all,
        paired_tonne_km,
        od,
    }
}
