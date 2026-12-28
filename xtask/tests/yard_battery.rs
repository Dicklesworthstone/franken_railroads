//! BD-0101. The operator-facing test target brings the real yard and the
//! dependency-isolated WP-10 reference together. No harness edge in Hump.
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
