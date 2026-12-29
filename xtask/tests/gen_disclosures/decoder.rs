//! Independent canonical row registrations for the 13 discovery cards.
//! No layout is inferred from either the rendered rows or their answers.
use super::*;
use frr_src::{ColumnSpec, KeySpec, SchemaContract, parse::CanonicalDecoder};

fn layouts(series: Series) -> &'static [(&'static str, &'static str)] {
    use Series::*;
    match series {
        Puws => &[(
            "origin_state destination_state commodity cars expansion revenue_band_usd_1000",
            "",
        )],
        Road => &[
            (
                "schedule reporter class joint miles_x1000",
                "schedule reporter class joint",
            ),
            (
                "schedule reporter class joint state road_miles_x1000",
                "schedule reporter class joint state",
            ),
            (
                "schedule reporter category count",
                "schedule reporter category",
            ),
            ("schedule reporter freight_gallons", "schedule reporter"),
        ],
        Tonnage => &[
            (
                "schedule reporter year category history_unsupported track_miles_x1000 million_gtm_per_track_mile_x1000",
                "schedule reporter year category history_unsupported",
            ),
            (
                "schedule reporter year freight_locomotive_kgtm freight_trailing_kgtm passenger_kgtm nonrevenue_kgtm line104_kgtm",
                "schedule reporter year",
            ),
        ],
        Service => &[
            (
                "reporter publisher_label method days partial revision release_cut_ms",
                "reporter publisher_label revision",
            ),
            ("train_type mph_x1000", "train_type"),
            ("terminal hours_x1000", "terminal"),
        ],
        TrainMiles => &[(
            "system month hq_labels freight_miles_x1000 yard_miles_x1000 other_miles_x1000 employee_minutes",
            "system month",
        )],
        Tariffs => &[
            (
                "carrier tariff from_ms until_ms cents surcharge_cents",
                "carrier tariff from_ms",
            ),
            (
                "carrier period commodity tons receipts_cents",
                "carrier period commodity",
            ),
        ],
        Crossings => &[(
            "id crossing reporter filed_ms current event batch combined operators tracks daily weekly seasonal count_year highest_timetable_mph typical_mph warning_activation tracksignaled",
            "crossing id",
        )],
        Incidents => &[(
            "carrier report_id references point_mm basis tons_per_mile",
            "carrier report_id",
        )],
        Emissions => &[(
            "county inventory_year activity_year gallons_x1000 emissions_mg",
            "county inventory_year activity_year",
        )],
        Terrain => &[(
            "s_mm vertical_datum resolution_mm vertical_error_mm dem_mm lidar",
            "s_mm",
        )],
        Mapping => &[
            (
                "layer site region feature present",
                "layer site region feature",
            ),
            (
                "layer site region feature position_mm",
                "layer site region feature",
            ),
        ],
        StateGis => &[
            ("county vintage osm_complete", "county vintage"),
            (
                "county segment vintage track_class control",
                "county segment vintage",
            ),
        ],
        Anchors => &[
            (
                "support corridor from to trains ambiguous",
                "support corridor from to",
            ),
            (
                "support corridor as_of lower upper_exclusive ambiguous",
                "support corridor as_of",
            ),
            (
                "support province from to tonnes ambiguous",
                "support province from to",
            ),
            (
                "support operator origin destination from to tonnes ambiguous",
                "support operator origin destination from to",
            ),
        ],
    }
}

fn column(series: Series, name: &str) -> ColumnSpec {
    let ty = match name {
        "reporter" if series == Series::Service => "text",
        "category" if series == Series::Tonnage => "text",
        "event" | "support" | "basis" | "layer" | "method" | "vertical_datum" => "text",
        "joint"
        | "current"
        | "combined"
        | "seasonal"
        | "warning_activation"
        | "tracksignaled"
        | "partial"
        | "history_unsupported"
        | "ambiguous"
        | "present"
        | "osm_complete" => "bool",
        "operators" | "typical_mph" | "references" | "lidar" | "hq_labels" | "miles_x1000" => {
            "array"
        }
        "daily" => "object",
        "point_mm" | "position_mm" | "dem_mm" | "vertical_error_mm" => "i64",
        _ => "u64",
    };
    let unit = match name {
        "million_gtm_per_track_mile_x1000" => Some("1000 gross ton-miles/track-mile"),
        "track_miles_x1000" => Some("0.001 track mile"),
        "hours_x1000" => Some("0.001 h"),
        "mph_x1000" => Some("0.001 mph"),
        "employee_minutes" => Some("minute"),
        "weekly" => Some("movements/week"),
        n if n.ends_with("miles_x1000") => Some("0.001 mile"),
        n if n.ends_with("_kgtm") => Some("1000 gross ton-miles"),
        n if n.ends_with("_ms") => Some("ms"),
        n if n.ends_with("_mm") => Some("mm"),
        _ => None,
    };
    ColumnSpec {
        name: name.into(),
        ty: ty.into(),
        unit: unit.map(String::from),
        nullable: matches!(
            name,
            "train_type" | "terminal" | "batch" | "daily" | "weekly"
        ) || (series == Series::Tonnage && name == "category"),
        null_tokens: Vec::new(),
    }
}

pub(super) fn registered(series: Series, rule: &DisclosureRule) -> CanonicalDecoder {
    let instructions = catalogue()
        .unwrap()
        .into_iter()
        .find(|c| c.series == series)
        .unwrap();
    assert_eq!(instructions.source, rule.schema.source);
    assert_eq!(instructions.snapshot().unwrap(), rule.source_instructions);
    assert_eq!((rule.schema.major, rule.schema.minor), (1, 0));
    assert_eq!(instructions.support, rule.support);
    let contracts = layouts(series)
        .iter()
        .map(|(names, key)| {
            let columns: Vec<_> = names
                .split_whitespace()
                .map(|n| column(series, n))
                .collect();
            let keys = (!key.is_empty())
                .then(|| KeySpec {
                    fields: key.split_whitespace().map(String::from).collect(),
                    unique_within: "snapshot".into(),
                })
                .into_iter()
                .collect();
            SchemaContract {
                granularity: columns
                    .iter()
                    .map(|c| GranularityContract {
                        field: c.name.clone(),
                        support: serde_json::to_string(&rule.support).unwrap(),
                    })
                    .collect(),
                keys,
                columns,
                ..SchemaContract::default()
            }
        })
        .collect();
    CanonicalDecoder::register(rule.schema.clone(), contracts).unwrap()
}
