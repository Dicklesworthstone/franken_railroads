//! StatCan table 23-10-0216-01. Every published vector survives a
//! refused sum. COFC/TOFC received is a breakdown of line 66.
use super::pack::{CARS, Cell, Files, TONNES, certified, hash};
use frr_claim::{
    claim::{ClaimRefusal, registered_refusal_by_name},
    nl::{
        self, CalibrationSource, ClosureInput, DerivationDraft, InputBasis, NlOutcome, NlRule,
        ReceiptScope, ShareRequest,
    },
    reduce::{Contribution, DisjointnessWitness, Quantity, reduce_extensive},
    scope::{About, EvidenceClass, EvidenceColour},
};
use frr_core::{
    ids::ClaimId,
    lane::{LicenceLane, Taint},
    refusal::Refusal,
};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    measure: String,
    vector: String,
    value: i64,
}

pub fn select(measure: Option<&str>) -> Result<Files, Box<ClaimRefusal>> {
    match measure {
        Some("tonnes") => Ok(TONNES),
        Some("cars") => Ok(CARS),
        None if cfg!(feature = "mut-recipe-statcan-table-selects-measure") => {
            eprintln!(
                "MUTANT_ACTIVATED: mut-recipe-statcan-table-selects-measure (default to tonnes)"
            );
            Ok(TONNES)
        }
        _ => Err(Box::new(ClaimRefusal::pending_cv6(
            "23-10-0216-01 is not a measure. Supply a specific published vector.",
        ))),
    }
}

pub type Vectors = BTreeMap<String, Cell>;

pub fn publish(files: Files) -> Vectors {
    let body = files.body();
    let (measure, counted) = if files.name == TONNES.name {
        ("tonnes", frr_claim::reduce::CountedObject::Tonne)
    } else {
        assert_eq!(files.name, CARS.name);
        ("cars", frr_claim::reduce::CountedObject::Carload)
    };
    assert_eq!(
        body.counted, counted,
        "{} measure and counted object disagree",
        files.name
    );
    let mut cells = Vectors::new();
    for row in files.rows::<Row>() {
        assert_eq!(measure, row.measure);
        let cell = files.cell(&row.vector, measure, row.value, body.reporter_perimeter);
        assert!(
            cells.insert(row.vector, cell).is_none(),
            "duplicate StatCan vector"
        );
    }
    cells
}

pub fn components(cells: &Vectors) -> Vec<Contribution> {
    [
        "non-intermodal-loaded",
        "intermodal-loaded",
        "us-connections",
    ]
    .map(|k| cells[k].part.clone())
    .into()
}

pub fn total(files: Files, cells: &Vectors) -> Quantity {
    let parts = components(cells);
    reduce_extensive(
        &parts,
        &certified(
            &files.body(),
            &parts,
            "StatCan loaded non-intermodal, loaded intermodal and US connections",
        ),
    )
    .unwrap()
}

pub fn planted(cells: &Vectors, with_declaration: bool) -> Result<Quantity, Box<Refusal>> {
    let mut parts = components(cells);
    parts.push(cells["intermodal-received"].part.clone());
    let mut body = TONNES.body();
    if !with_declaration {
        body.containments.clear();
    }
    if cfg!(feature = "mut-recipe-statcan-sum-receipt") && with_declaration {
        eprintln!(
            "MUTANT_ACTIVATED: mut-recipe-statcan-sum-receipt (treat Part IV as a fourth additive bucket)"
        );
        body.containments.clear();
        return reduce_extensive(
            &parts,
            &certified(&body, &parts, "invalid fourth component"),
        );
    }
    reduce_extensive(
        &parts,
        &DisjointnessWitness::Unproved { recipe: Some(body) },
    )
}

pub fn gateway(
    cell: &Cell,
    independent: Option<(ClaimId, &str)>,
    target: &str,
) -> Result<(), Box<Refusal>> {
    if independent == Some((cell.leaf.id(), target)) {
        return Ok(());
    }
    let row = if cfg!(feature = "mut-recipe-gateway-as-rc202") {
        eprintln!("MUTANT_ACTIVATED: mut-recipe-gateway-as-rc202 (misroute gateway to NL-12)");
        "Unsupported shared-track attribution"
    } else {
        "Unsupported gateway attribution"
    };
    Err(registered_refusal_by_name(
        row,
        format!("no independent mapping to {target}"),
        "StatCan.gateway",
    ))
}

// The very same requested cell and support run through Gauge's actual
// NL-12 check for the distinct shared-track operator question.
pub fn operator(cell: &Cell, independent_support: bool) -> Result<(), Vec<(NlRule, u16)>> {
    let leaf = &cell.leaf;
    let input = ClosureInput {
        id: leaf.id(),
        colour: leaf.colour(),
        class: leaf.class(),
        floor: Default::default(),
        availability: leaf.availability(),
        calibration: leaf.calibration(),
        synthetic: true,
        taint: Taint::default(),
        refused: None,
        restrictions: Default::default(),
        basis: InputBasis::Ordinary,
        activity: None,
    };
    let draft = DerivationDraft {
        id: ClaimId::from_digest(hash("shared-track estimate")),
        about: About::Record,
        requested_colour: EvidenceColour::Unrated,
        requested_class: EvidenceClass::Synthetic,
        requested_availability: leaf.availability(),
        requested_calibration: leaf.calibration(),
        scope_qualification: None,
        attestation: None,
        refused_input: None,
        adjudication: None,
        coverage_model: None,
        session_restrictions: Default::default(),
        audience: Default::default(),
        calibration_source: CalibrationSource::Ledger,
        calibration_receipt: None,
        own_scope: ReceiptScope {
            family: hash("StatCan"),
            scope: leaf.scope().estimand().digest(),
            method: hash("operator share"),
            outcome: leaf.id().digest(),
        },
        offered_as_reported_real: false,
        valid_time: None,
        restamped_activity: None,
        read_capabilities: vec![],
        output_lane: LicenceLane::Open,
        shares: Some(ShareRequest {
            shared_track: true,
            independent_support,
        }),
        geographic_output: false,
        consequential_use: false,
        fit: vec![],
        confirm: vec![],
    };
    nl::check_derivation(&draft, &[input])
        .map(|_| ())
        .map_err(|findings| {
            findings
                .into_iter()
                .filter_map(|f| match f.outcome {
                    NlOutcome::Refuse { code, .. } => Some((f.rule, code)),
                    NlOutcome::Demote { .. } => None,
                })
                .collect()
        })
}
