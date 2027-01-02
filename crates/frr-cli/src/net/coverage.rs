//! BD-0039. A coverage decision always measures the entire enrolled set.
//! Report the source replay separately, even when the carrier lost a link.
use std::collections::BTreeMap;

use frr_core::lane::LicenceLane;
use frr_net::{
    coverage::{Attribution, COUNTRIES, CoverageFault, ParentArc, READ_SCOPE, country_code},
    parity::NarnProjector,
    project::ProjectFault,
    schema::{Determinism, Ledger, ProjectionRequest},
};
use frr_verbs::grammar::Input;
use serde_json::json;

use super::{project, rows};
use crate::{
    out::{Emit, NetworkReceipt},
    table::{refuse, verb_mode},
};

/// Resolved by the deployment for the authenticated coverage reader. Bind
/// the other parents and respondent allocations to this same release and
/// include their read-set taint on the projector. An empty allocation means
/// no respondent evidence, never zero unavailable miles for every carrier.
pub struct CoverageRead<'a> {
    pub projector: &'a NarnProjector<'a>,
    pub ledger: &'a Ledger,
    pub record: &'a ProjectionRequest,
    pub parents: &'a [ParentArc],
    pub assignments: &'a [Attribution],
}

pub(super) fn serve(input: &Input<'_>, reader: CoverageRead<'_>) -> Emit {
    let entry = input.entry();
    match read(input, reader) {
        Ok(mut out) => {
            out.event = entry.event.clone();
            out.mode = verb_mode(entry);
            out
        }
        Err(error) => refuse(
            entry,
            None,
            error.code().raw(),
            "coverage unavailable for this release, selection and grant",
        ),
    }
}

fn read(input: &Input<'_>, reader: CoverageRead<'_>) -> Result<Emit, ProjectFault> {
    let mut selected: Vec<_> = input.fields()["countries"]
        .as_str()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .collect();
    selected.sort_unstable();
    let mut enrolled = COUNTRIES.map(country_code);
    enrolled.sort_unstable();
    if selected != enrolled {
        return Err(ProjectFault::Unsupported("expected all enrolled countries"));
    }
    let p = reader.projector;
    let record = reader.record;
    if record.lane_ceiling != LicenceLane::Open
        || record.det != Determinism::D0
        || record.as_of.simulation().is_some()
    {
        return Err(ProjectFault::AccessDenied);
    }
    let cut = reader.ledger.version();
    // The producer checks the projection selection, both use scopes on
    // both members, the evidence cut, graph partition and exact raw mirror.
    let (report, replay) = p
        .coverage(reader.ledger, record, reader.parents, reader.assignments)
        .map_err(|e| match e {
            CoverageFault::Projection(fault) => fault,
            CoverageFault::Read(role, _) => ProjectFault::UseDenied(role),
            CoverageFault::UnsupportedProjection => ProjectFault::Unsupported("coverage request"),
            _ => ProjectFault::ReleaseMismatch,
        })?;
    let receipt = report
        .projection
        .as_ref()
        .ok_or(ProjectFault::ReleaseMismatch)?;
    let pin = p.pin.manifest;
    let after = reader.ledger.version();
    if after != cut
        || receipt.twin_version != cut
        || replay.receipt().twin_version != cut
        || receipt.coherence != p.carrier.admitted.coherence
        || receipt.admitted_inputs != p.carrier.admitted.digest()
        || report.rows.len() != COUNTRIES.len()
    {
        return Err(ProjectFault::ReleaseMismatch);
    }
    let mut countries = BTreeMap::new();
    for key in COUNTRIES {
        let row = report.rows.get(&key).ok_or(ProjectFault::ReleaseMismatch)?;
        let support = row.support.as_ref().ok_or(ProjectFault::ReleaseMismatch)?;
        if row.country != key || support.use_scope != READ_SCOPE || &support.manifest != pin {
            return Err(ProjectFault::ReleaseMismatch);
        }
        countries.insert(country_code(key), rows::render(row));
    }
    let twin = json!({"seq":cut.seq,"root":cut.root});
    let projection = receipt.digest();
    let parity = replay.receipt().digest();
    let data = json!({
        "verb":"net.coverage","served":true,"admitted":true,"support":"BoundReleaseSet",
        "before":twin,"after":twin,"countries":enrolled,"rows":countries,
        "manifest":{
            "digest":pin.id().0,"contract":pin.contract.0,"members":project::members(p)?,
            "coherence":pin.coherence.0,"expected_roster":pin.expected_roster.0,
            "expected_predecessor":pin.expected_predecessor.map(|p|p.0),
        },
        "coverage_scope":rows::scope(report.coverage_scope),
        "projection_receipt":projection,"evidence_cut":receipt.evidence_cut.digest(),
        "admitted_inputs":receipt.admitted_inputs.0,
        "parity":{"receipt":parity,"feature_root":replay.feature_root(),
            "graph_digest":replay.graph().digest(),"features":replay.features().len()},
        "respondent_assignments":if reader.assignments.is_empty() {"Unavailable"} else {"Supplied"},
        "residuals":rows::residuals(&report),
    });
    let mut out = Emit::ok("frr.net.coverage", data);
    out.network_read = Some((NetworkReceipt::Coverage { projection, parity }, cut, after));
    Ok(out)
}
