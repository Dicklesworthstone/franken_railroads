//! Rail profile, map and independent image/DOT observations.
use super::*;
use crate::profile::ShortlineProfile;
use frr_core::{
    ContentHash,
    quantity::{Rational, Rounding},
};
use frr_net_schema::{Measure, ProfileSupport, RailProfile, StructureKind, VerticalDatum};

#[derive(Deserialize)]
#[serde(tag = "source", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Surface {
    Shortline,
    /// A different world's canonical RailProfile and linear knots in the
    /// profile's datum, (chainage mm, rail mm, bare terrain mm).
    Profile {
        record: Vec<u8>,
        knots: Vec<(u64, i32, i32)>,
    },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Survey {
    surface: Surface,
    samples_mm: Vec<u64>,
    resolution_mm: u32,
    vertical_error_mm: i32,
}

fn interpolate(knots: &[(u64, i32, i32)], mm: u64) -> ResultOf<(Rational, Rational)> {
    let pair = knots
        .windows(2)
        .find(|p| (p[0].0..=p[1].0).contains(&mm))
        .ok_or(INVALID)?;
    let (a, b) = (pair[0], pair[1]);
    let at = |x: i32, y: i32| {
        Rational::new(
            i128::from(b.0 - mm) * i128::from(x) + i128::from(mm - a.0) * i128::from(y),
            u128::from(b.0 - a.0),
        )
        .map_err(|_| INVALID)
    };
    Ok((at(a.1, b.1)?, at(a.2, b.2)?))
}

fn level(height: Rational, resolution: u32, bias: i32) -> ResultOf<i64> {
    let step = Rational::from_integer(resolution.into());
    let units = height
        .checked_add(Rational::from_integer(bias.into()))
        .and_then(|v| v.checked_div(step))
        .and_then(|v| v.rounded(Rounding::HalfEven))
        .map_err(|_| INVALID)?
        .0;
    i64::try_from(units.checked_mul(resolution.into()).ok_or(INVALID)?).map_err(|_| INVALID)
}

pub(super) fn terrain(input: Vec<Survey>) -> ResultOf<Rows> {
    let mut out = vec![];
    for survey in input {
        let spacing = survey.resolution_mm;
        let bias = survey.vertical_error_mm;
        valid(spacing > 0 && survey.samples_mm.windows(2).all(|p| p[0] < p[1]))?;
        let builtin;
        let decoded;
        let profile = match &survey.surface {
            Surface::Shortline => {
                builtin = Some(ShortlineProfile::load().map_err(|_| INVALID)?);
                builtin.as_ref().ok_or(INVALID)?.rail_profile()
            }
            Surface::Profile { record, knots } => {
                builtin = None;
                decoded = RailProfile::from_bytes(record).map_err(|_| INVALID)?;
                valid(knots.len() >= 2 && knots.windows(2).all(|p| p[0].0 < p[1].0))?;
                let mut bytes = b"frr.gen.shortline-elevations.v1\0".to_vec();
                for &(at, rail, _) in knots {
                    bytes.extend_from_slice(&at.to_be_bytes());
                    bytes.extend_from_slice(&rail.to_be_bytes());
                }
                valid(decoded.elevations == ContentHash::hash(&bytes))?;
                &decoded
            }
        };
        let datum = match &profile.datum {
            VerticalDatum::Navd88 => "NAVD88",
            VerticalDatum::Cgvd2013 => "CGVD2013",
            VerticalDatum::Cgvd28 => "CGVD28",
            VerticalDatum::Other(s) if !s.is_empty() => s,
            _ => return Err(INVALID),
        };
        for mm in survey.samples_mm {
            let section = profile
                .support
                .iter()
                .enumerate()
                .find_map(|(i, s)| {
                    let (Measure::Linear { s: start }, Measure::Linear { s: end }) = (s.s0, s.s1)
                    else {
                        return None;
                    };
                    (start.get() <= mm
                        && (mm < end.get() || (mm == end.get() && i + 1 == profile.support.len())))
                    .then_some(&s.value)
                })
                .ok_or(INVALID)?;
            let (rail, earth) = match (&builtin, &survey.surface) {
                (Some(p), _) => {
                    let sample = p.sample(mm).map_err(|_| INVALID)?;
                    (sample.rail_mm, sample.terrain_mm)
                }
                (_, Surface::Profile { knots, .. }) => interpolate(knots, mm)?,
                _ => return Err(INVALID),
            };
            // Tunnels contribute no rail points. Interpolate terrain beneath
            // decks. A culvert (including an ambiguous structure) stays filled.
            let (surface, rail_return) = match section {
                ProfileSupport::AtGrade { .. } => (earth, true),
                ProfileSupport::Structure(s) => match s.kind {
                    StructureKind::Bridge | StructureKind::Tunnel => (earth, false),
                    StructureKind::Culvert | StructureKind::Unknown => (rail, true),
                },
                ProfileSupport::Unsupported { .. } => return Err(INVALID),
            };
            let dem = level(surface, spacing, bias)?;
            let mut points = vec![json!({"class":"ground","z_mm":dem})];
            if rail_return {
                points.push(json!({"class":"rail","z_mm":level(rail,spacing,bias)?}));
            }
            out.push(
                json!({"s_mm":mm,"vertical_datum":datum,"resolution_mm":spacing,
                "vertical_error_mm":bias,"dem_mm":dem,"lidar":points}),
            );
        }
    }
    Ok(out)
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Feature {
    Law {
        region: u32,
        feature: u16,
        omission_ppm: u32,
        position_mm: u32,
        false_positive_ppm: u32,
        visibility_ppm: u32,
    },
    Site {
        site: u64,
        region: u32,
        feature: u16,
        position_mm: i64,
        present: bool,
        unobstructed: bool,
    },
}

pub(super) fn map(input: Vec<Feature>, noise: &mut Noise) -> ResultOf<Rows> {
    let mut laws = BTreeMap::new();
    let mut sites = BTreeMap::new();
    for item in input {
        match item {
            Feature::Law {
                region,
                feature,
                omission_ppm,
                position_mm,
                false_positive_ppm,
                visibility_ppm,
            } => {
                valid(
                    [omission_ppm, false_positive_ppm, visibility_ppm]
                        .iter()
                        .all(|&p| p <= 1_000_000),
                )?;
                valid(
                    laws.insert(
                        (region, feature),
                        (
                            omission_ppm,
                            position_mm,
                            false_positive_ppm,
                            visibility_ppm,
                        ),
                    )
                    .is_none(),
                )?;
            }
            Feature::Site {
                site,
                region,
                feature,
                position_mm,
                present,
                unobstructed,
            } => {
                valid(
                    sites
                        .insert(site, (region, feature, position_mm, present, unobstructed))
                        .is_none(),
                )?;
            }
        }
    }
    let mut out = vec![];
    for (site, (region, feature, at, present, visible)) in sites {
        let &(omit, error, fp, visibility) = laws.get(&(region, feature)).ok_or(INVALID)?;
        let mapped = if present {
            !noise.chance(site, 0, omit)?
        } else {
            noise.chance(site, 1, fp)?
        };
        if mapped {
            let position = at
                .checked_add(noise.offset(site, 2, error)?)
                .ok_or(INVALID)?;
            out.push(json!({"layer":"map","site":site,"region":region,"feature":feature,"position_mm":position}));
        }
        // The audit frame includes unmapped sites and negative opportunities.
        // Visibility never depends on the mapper's detection or jitter.
        if visible && noise.chance(site, 3, visibility)? {
            out.push(json!({"layer":"audit","site":site,"region":region,"feature":feature,"present":present}));
        }
    }
    Ok(out)
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Layer {
    County {
        county: u32,
        vintage: u32,
        omission_ppm: u32,
        label_error_ppm: u32,
        osm_complete: bool,
    },
    Segment {
        segment: u64,
        county: u32,
        as_of: u32,
        track_class: u8,
        control: u8,
    },
}

pub(super) fn state(input: Vec<Layer>, noise: &mut Noise) -> ResultOf<Rows> {
    let mut counties = BTreeMap::new();
    let mut versions = BTreeMap::new();
    for item in input {
        match item {
            Layer::County {
                county,
                vintage,
                omission_ppm,
                label_error_ppm,
                osm_complete,
            } => {
                valid_day(vintage)?;
                valid(omission_ppm <= 1_000_000 && label_error_ppm <= 1_000_000)?;
                valid(
                    counties
                        .insert(
                            county,
                            (vintage, omission_ppm, label_error_ppm, osm_complete),
                        )
                        .is_none(),
                )?;
            }
            Layer::Segment {
                segment,
                county,
                as_of,
                track_class,
                control,
            } => {
                valid_day(as_of)?;
                valid(track_class <= 9 && control < 5)?;
                valid(
                    versions
                        .insert((county, segment, as_of), (track_class, control))
                        .is_none(),
                )?;
            }
        }
    }
    let mut selected = BTreeMap::new();
    for ((county, id, at), value) in versions {
        if counties.get(&county).is_some_and(|c| at <= c.0) {
            selected.insert((county, id), value);
        }
    }
    let mut out = vec![];
    for (&county, &(vintage, _, _, complete)) in &counties {
        out.push(json!({"county":county,"vintage":vintage,"osm_complete":complete}));
    }
    for ((county, id), (mut class, mut method)) in selected {
        let (vintage, omission, error, _) = counties[&county];
        // Segment numbers are local to a county. Reserve three ordinals
        // per county so the same local ID gets independent draws in each
        // layer, while a correction at one site keeps its original draws.
        let channel = 3 * u64::from(county);
        if noise.chance(id, channel, omission)? {
            continue;
        }
        if noise.chance(id, channel + 1, error)? {
            class = (class + 1) % 10;
        }
        if noise.chance(id, channel + 2, error)? {
            method = (method + 1) % 5;
        }
        out.push(json!({"county":county,"segment":id,"vintage":vintage,"track_class":class,"control":method}));
    }
    Ok(out)
}
