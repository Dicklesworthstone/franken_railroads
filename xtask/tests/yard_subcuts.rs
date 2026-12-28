//! §39.6 discriminators share the real setups and transitions with the
//! yard battery. The mutation lane needs only the two relevant tests.
#[path = "yard_battery/classification.rs"]
pub mod classification;
#[path = "yard_battery/fixtures.rs"]
pub mod fixtures;
#[path = "yard_battery/steps.rs"]
pub mod steps;

use classification::{CLOSE, across, connection};
use fixtures::yards;
use frr_yard::{Tick, YardObs};
use steps::next;

/// Read the completed trace in its own right. A backdated-only defect
/// can satisfy this invariant even though the early car never connected.
#[test]
fn mut_all_at_cut_end_killed() {
    for yard in yards() {
        let mut x = across(yard, false);
        let mut modeled = Vec::new();
        let mut closed = false;
        while !x.pending.schedule.is_empty() {
            let (when, event) = next(&x.pending);
            if !closed && when.t >= Tick::new(CLOSE) {
                x.close(1);
                closed = true;
            }
            x.pending = x.desk.fire(when, event);
            for obs in &x.pending.obs {
                if let YardObs::Sorted {
                    car, modeled: time, ..
                } = obs
                {
                    modeled.push((*car, time.get()));
                }
            }
        }
        assert!(closed);
        eprintln!(
            "{} modeled placements {modeled:?} around cutoff {CLOSE}",
            yard.name
        );
        assert_eq!(modeled, [(x.first, x.times[0]), (x.last, x.times[1])]);
    }
}

/// Require the first placement in live state before the cutoff. Test a
/// real pull and departure with and without the intervening outage.
#[test]
fn mut_backdated_trace_only_killed() {
    for yard in yards() {
        for outage in [false, true] {
            connection(yard, outage);
        }
    }
}
