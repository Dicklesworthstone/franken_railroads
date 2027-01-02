//! Registered vocabulary at the comparison boundary. Unknown definitions
//! remain observable but cannot earn parity. Never discard yard suffixes,
//! change a reporter, round a value, or re-date a measurement.
use super::{Clock, Reading, Series, Slot};
use crate::{
    ep724::{CellKey, Ep724Row, Revision},
    portal::PortalRow,
};

/// Both weekly bases contain the same Wednesday. Index by the
/// Saturday at the beginning of that reporting cycle (1970-01-03 = 0).
pub(super) fn reporting_week(key: &CellKey) -> i64 {
    (key.period.days.start.days_since_unix_epoch() - 2).div_euclid(7)
}

fn unit(item: u8) -> &'static str {
    match item {
        1 => "mph",
        2 | 4 => "hours",
        3 | 6 | 7 => "cars",
        5 => "trains",
        8 => "orders",
        9 => "carloads or trains",
        10 => "turns",
        11 => "carloads",
        _ => "",
    }
}

fn legacy_measure(k: &CellKey) -> bool {
    let label = k.measure.as_str();
    match (k.item, label) {
        (
            1,
            "Average Train Speed (MPH)"
            | "Average Train Speed by Train Type and Overall System Average Train Speed reported in Miles per Hour (MPH)",
        )
        | (2, "Average Terminal Dwell Time (Excluding Cars on Run Through Trains) (Hours)")
        | (3, "Cars On Line (Count)" | "Weekly Average Cars On Line by Car Type")
        | (
            4,
            "Average Dwell Time at Origin for Unit Train Shipments (Hours)"
            | "Weekly Average Dwell Time at Origin for Unit Train Shipments Measured in Hours",
        )
        | (5, "Weekly Average Number of Trains Holding Per Day by Train Type and Cause")
        | (
            6,
            "Weekly Average Number of Loaded and Empty Cars in Revenue Service That Have Not Moved 48 Hours Or Greater",
        )
        | (
            7,
            "Weekly total grain cars loaded and billed, reported by State and Type of Car Ordering System",
        )
        | (8, "Grain Car Order Fulfillment Metrics (Count)")
        | (
            9,
            "Coal Unit Train Loadings or Carloadings by Coal Production Region (Count)"
            | "Weekly Average Coal Unit Train Loadings or Carloadings versus Planned Loadings by Coal Production Region",
        )
        | (
            10,
            "Average Grain Shuttle Turns per Month By Region"
            | "Average Grain Shuttle Turns per Month By Region And System versus Planned Turns Per Month (Applicable to Class I Carriers Operating a Grain Shuttle Program)",
        ) => true,
        (2, crate::dwell::WORKBOOK_HOURS) => true,
        (
            11,
            "Weekly Carloads By 22 Commodity Categories"
            | "i. Weekly Originated and Received Carloads by 22 Commodity Categories",
        ) => k.series[0] == "i",
        (11, "Weekly Carloads of Fertilizer") => k.series[0] == "ii",
        _ => false,
    }
}

fn legacy(k: &CellKey) -> (&str, &str, bool) {
    let [category, x, y] = &k.series;
    let known = legacy_measure(k) && (k.item == 11 || category.is_empty());
    if k.item == 11 && category == "ii" && x.is_empty() {
        return ("Fertilizer", y, known);
    }
    if matches!(k.revision, Revision::Consolidated { .. }) && matches!(k.item, 7 | 8 | 10) {
        return (y, x, known);
    }
    (x, y, known)
}

fn agtransport(k: &CellKey) -> (&str, &str, bool) {
    let [_, x, y] = &k.series;
    let (x, y) = match (k.item, k.measure.as_str()) {
        (1, "MPH") => (
            match x.as_str() {
                "Automotive" => "Automotive unit",
                "Coal" => "Coal unit",
                "Crude Oil" => "Crude oil unit",
                "Ethanol" => "Ethanol unit",
                "Grain" => "Grain unit",
                v => v,
            },
            "",
        ),
        (2, "Value") => (
            if x == "System Average" {
                "System"
            } else {
                x.as_str()
            },
            "",
        ),
        (3, "Cars") => (x.as_str(), ""),
        (5, "Trains") | (11, "Carloads") => (x.as_str(), y.as_str()),
        (9, "Loadings_Average") => (x.as_str(), "Loadings Average"),
        (9, "Loadings_Plan") => (x.as_str(), "Loadings Plan"),
        (10, "Average Turns") => (x.as_str(), "Average Turns"),
        (10, "Planned") => (x.as_str(), "Planned Turns"),
        _ => return (x, y, false),
    };
    (x, y, true)
}

// Multiple valid measures share an item number, e.g. crew and power
// delays. A conflicting code keeps the named slot for diagnosis but
// cannot support a definition match.
fn portal<'a>(k: &'a CellKey, code: &str) -> (&'a str, &'a str, bool) {
    let x = &k.series[1];
    let (component, expected) = match (k.item, k.measure.as_str()) {
        (1, "Average Train Speed") => ("", "average_train_speed"),
        (2, "Average Terminal Dwell Time") => ("", "average_terminal_dwell_time"),
        (3, "Average Cars On Line") => ("", "average_cars_on_line"),
        (4, "Average Dwell Time at Origin") => ("", "average_dwell_time_at_origin"),
        (5, "Average Trains Holding Per Day Due to Crew") => {
            ("Crew", "average_trains_holding_crew")
        }
        (5, "Average Trains Holding Per Day Due to Locomotive Power") => {
            ("Locomotive power", "average_trains_holding_locomotive")
        }
        (5, "Average Trains Holding Per Day Due to Other") => {
            ("Other", "average_trains_holding_other")
        }
        (5, "Average Trains Holding Per Day Total") => ("Total", "average_trains_holding_total"),
        (6, "Average Count of Loaded Cars That Have Not Moved in 48+ hours") => {
            ("Loaded", "average_count_loaded_cars_not_moved_48hrs")
        }
        (6, "Average Count of Empty Cars That Have Not Moved in 48+ hours") => {
            ("Empty", "average_count_empty_cars_not_moved_48hrs")
        }
        (7, "Grain Cars Loaded and Billed for All Ordering Systems") => (
            "All Ordering Systems",
            "grain_cars_loaded_billed_all_ordering_systems",
        ),
        (7, "Grain Cars Loaded and Billed for Shuttle or Dedicated Ordering Systems") => (
            "Shuttle / Dedicated Train Service",
            "grain_cars_loaded_billed_shuttle",
        ),
        (7, "Grain Cars Loaded and Billed for Non-Shuttle Systems") => (
            "Other Than Shuttle / Dedicated Train Service",
            "grain_cars_loaded_billed_non_shuttle",
        ),
        (8, "Grain Car Orders Placed") => (
            "Running Total Number of Orders Placed",
            "grain_car_orders_placed",
        ),
        (8, "Grain Car Orders Filled") => {
            ("Running Total of Orders Filled", "grain_car_orders_filled")
        }
        (8, "Grain Car Orders 1-10 Days Past Due") => (
            "Unfilled Orders (1-10 Days Past Due)",
            "grain_car_orders_1_10_days_past",
        ),
        (8, "Grain Car Orders 11+ Days Past Due") => (
            "Unfilled Orders (11+ Days Past Due)",
            "grain_car_orders_11_plus_days_past",
        ),
        (9, "Average Coal Unit Train or Carloadings Planned") => {
            ("Loadings Plan", "coal_unit_train_carloadings_planned")
        }
        (9, "Average Coal Unit Train or Carloadings Actual") => {
            ("Loadings Average", "coal_unit_train_carloadings_actual")
        }
        (10, "Average Grain Shuttle Turns") => ("Average Turns", "grain_shuttle_turns_actual"),
        (10, "Average Grain Shuttle Turns Planned") => {
            ("Planned Turns", "grain_shuttle_turns_planned")
        }
        (11, "Carloads Originated") => ("Originated", "carloads_originated"),
        (11, "Carloads Received") => ("Received", "carloads_received"),
        _ => return (x, &k.measure, false),
    };
    (x, component, code == expected)
}

fn slot(k: &CellKey, label: &str, component: &str, clock: Clock) -> Slot {
    Slot {
        filing: clock.filing,
        series: Series {
            reporter: k.reporter.clone(),
            item: k.item,
            segment: k.segment,
            occurrence: k.occurrence,
            label: label.to_ascii_uppercase(),
            component: component.to_ascii_uppercase(),
        },
    }
}

pub(super) fn filing(row: Ep724Row, clock: Clock) -> (Slot, Reading) {
    let k = &row.key;
    let (label, component, known) = if matches!(k.revision, Revision::Mirror { .. }) {
        agtransport(k)
    } else {
        legacy(k)
    };
    (
        slot(k, label, component, clock),
        Reading {
            unit: unit(k.item).into(),
            definition_known: known,
            explained: clock.explained,
            key: row.key,
            value: row.value,
            gap: row.gap,
            typed_dates: None,
        },
    )
}

pub(super) fn published(row: PortalRow, clock: Clock, scale: &str, code: &str) -> (Slot, Reading) {
    let (label, component, known) = portal(&row.key, code);
    let unit = if scale == "1" {
        row.units
    } else {
        format!("{} × {scale}", row.units)
    };
    (
        slot(&row.key, label, component, clock),
        Reading {
            key: row.key,
            value: row.value,
            gap: row.gap,
            typed_dates: row.filed,
            definition_known: known,
            unit,
            explained: clock.explained,
        },
    )
}
