//! BD-0101. The operator-facing test target brings the real yard and the
//! dependency-isolated WP-10 reference together. No harness edge in Hump.
#[path = "yard_battery/access.rs"]
mod access;
#[path = "yard_battery/boarding.rs"]
mod boarding;
#[path = "yard_battery/classification.rs"]
mod classification;
#[path = "yard_battery/conservation.rs"]
mod conservation;
#[path = "yard_battery/fixtures.rs"]
mod fixtures;
#[path = "yard_battery/queues.rs"]
mod queues;
#[path = "yard_battery/receiving.rs"]
mod receiving;
#[path = "../../crates/frr-harness/tests/support/queue.rs"]
mod reference;
#[path = "yard_battery/stages.rs"]
mod stages;
#[path = "yard_battery/steps.rs"]
mod steps;

#[test]
fn po_yard_2_subcut_opposite_sides() {
    for yard in fixtures::yards() {
        classification::connection(yard, false);
    }
}

#[test]
fn po_yard_2_lead_outage_between() {
    for yard in fixtures::yards() {
        classification::connection(yard, true);
    }
}

#[test]
fn po_yard_4_assigned_or_overflow_with_cause() {
    for yard in fixtures::yards() {
        classification::assignment_trace(yard);
    }
}
