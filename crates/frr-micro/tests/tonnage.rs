//! The §14.4 ruling grade has a travel row for each dry control.
//! The service ceiling has to distinguish the two makeups anyway.
#[path = "tpc/fixtures.rs"]
pub mod fixtures;
#[path = "support/shortline.rs"]
mod shortline;

use fixtures::*;
use frr_micro::{
    table::{AdhesionClass, TonnageRatingRow, TrainClassId},
    tpc::Vehicle,
};

const MASS: u64 = 2_760_000;

fn check_control(class: u32) -> TonnageRatingRow {
    let table = shortline::filed_table();
    let cards = cards();
    let track = timing_test(12_000);
    let mut calculator = model(&cards, &track);
    calculator.key.class = TrainClassId(class);
    calculator.control.curve.as_mut().unwrap().class = calculator.key.class;
    let mut fleet = Fleet::loaded(20, 120_000);
    if class == 2 {
        fleet.kinds[1] = Vehicle::Isolated;
    }
    assert_eq!(fleet.consist.mass_kg(), MASS);
    let key = calculator.key;
    assert_eq!(key.adhesion, AdhesionClass::DRY);
    assert!(
        table.row(key).is_some(),
        "dry traversal {key:?} is supported"
    );
    let mut rows = table.tonnage.iter().filter(|r| r.traversal == key);
    let filed = rows.next().expect("missing §14.4 rating");
    assert!(rows.next().is_none(), "ambiguous support");
    assert_eq!(table.rating(key, filed.basis), Some(filed));
    assert_eq!(filed.supported_gross_kg, [MASS]);

    // Independent constant-grade run. The family and geometry differ
    // from the generated local, so compare decisions, not basis hashes.
    let force = calculator
        .forces(fleet.train(), TIMING.entry_mm, 11_000)
        .unwrap();
    let engines = if class == 1 { 2.0 } else { 1.0 };
    close(force.effort_n, engines * 2_000_000.0 / 11.0, 1e-12);
    close(force.resistance_n(), 360_890.248, 1e-12);
    let rating = rated(&calculator, &fleet);
    eprintln!(
        "class {class}, 11 m/s, effort {} N against {} N, published {:?}, service {:?}",
        force.effort_n,
        force.resistance_n(),
        filed.max_admitted_gross_kg,
        rating.max_admitted_gross_kg
    );
    assert_eq!(rating.admits(MASS), force.effort_n >= force.resistance_n());
    assert_eq!(rating.max_admitted_gross_kg, filed.max_admitted_gross_kg);
    assert_eq!(rating.admits(MASS), filed.admits(MASS));
    filed.clone()
}

#[test]
fn tonnage_two_locos_pass() {
    let row = check_control(1);
    assert_eq!(row.max_admitted_gross_kg, Some(MASS));
    assert!(row.admits(MASS));
    assert!(!row.admits(MASS - 1), "unlisted load escaped its family");
}

#[test]
fn tonnage_one_isolated_fail() {
    let row = check_control(2);
    assert_eq!(row.max_admitted_gross_kg, None);
    assert!(!row.admits(MASS));
}

#[test]
fn mutant_travel_row_as_rating_fails() {
    let table = shortline::filed_table();
    let row = check_control(2);
    let travel_only = table.row(row.traversal).is_some();
    assert!(travel_only && !row.admits(MASS));
    let low = frr_micro::table::TableKey {
        adhesion: AdhesionClass::LOW,
        ..row.traversal
    };
    assert!(table.row(low).is_none());
    assert!(
        table
            .tonnage
            .iter()
            .any(|r| r.traversal == low && r.max_admitted_gross_kg.is_none())
    );
    eprintln!(
        "isolated engine: dry travel would admit an unsupported load, low adhesion denies even travel"
    );
}
