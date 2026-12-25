//! PO-EPI-5. No-laundering at issuance and at the two Gauge renderer boundaries.
pub mod common;
#[path = "po_epi_10/desk.rs"]
pub mod desk;
#[path = "support/graph.rs"]
pub mod graph;
#[path = "po_epi_05/issuance.rs"]
mod issuance;
#[path = "support/qualification.rs"]
mod qualification;
#[path = "support/worked.rs"]
pub mod worked;
#[path = "po_epi_05/yc1.rs"]
mod yc1;
#[path = "po_epi_05/yc5.rs"]
mod yc5;

#[path = "po_epi_05/generator.rs"]
mod generator;
#[path = "po_epi_05/properties.rs"]
mod properties;
#[path = "po_epi_05/render.rs"]
mod render;

use frr_claim::nl::NlRule;

#[test]
fn weakest_colour() -> Result<(), String> {
    properties::campaign(NlRule::Nl1)
}

#[test]
fn derived_floor() -> Result<(), String> {
    properties::campaign(NlRule::Nl2)
}

#[test]
fn authority_only() -> Result<(), String> {
    properties::campaign(NlRule::Nl3)
}

#[test]
fn own_qualification() -> Result<(), String> {
    properties::campaign(NlRule::Nl4)
}

#[test]
fn stale_dependency() -> Result<(), String> {
    properties::campaign(NlRule::Nl5)
}

#[test]
fn refused_fill() -> Result<(), String> {
    properties::campaign(NlRule::Nl6)
}

#[test]
fn session_restriction() -> Result<(), String> {
    properties::campaign(NlRule::Nl7)
}

#[test]
fn ledger_score() -> Result<(), String> {
    properties::campaign(NlRule::Nl8)
}

#[test]
fn synthetic_origin() -> Result<(), String> {
    properties::campaign(NlRule::Nl9)
}

#[test]
fn publication_bracket() -> Result<(), String> {
    properties::campaign(NlRule::Nl10)
}

#[test]
fn sharealike_read() -> Result<(), String> {
    properties::campaign(NlRule::Nl11)
}

#[test]
fn shared_track() -> Result<(), String> {
    properties::campaign(NlRule::Nl12)
}

#[test]
fn system_month() -> Result<(), String> {
    properties::campaign(NlRule::Nl13)
}

#[test]
fn excluded_tag() -> Result<(), String> {
    properties::campaign(NlRule::Nl14)
}

#[test]
fn mirror_role() -> Result<(), String> {
    properties::campaign(NlRule::Nl15)
}

#[test]
fn renderer_sweep() -> Result<(), String> {
    render::sweep()
}

#[test]
fn minimal_counterexample_replays_byte_for_byte() -> Result<(), String> {
    generator::replay()
}
