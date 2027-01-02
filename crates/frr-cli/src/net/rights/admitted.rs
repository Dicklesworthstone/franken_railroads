//! An admitted mileage comparison is a record read, never a grant of
//! operating rights. The input may name only the deployment's pinned filing.
use super::{Emit, Input, Report, Value, exact, json, refuse, render, verb_mode};
use crate::{net::project, out::NetworkReceipt};
use frr_core::ContentHash;
use frr_ingest::narn_set::Coherence;
use frr_net::{
    rights::parity::{Allocation, ParityRead, ReadFault},
    schema::SourceKey,
};

fn source_id(key: &SourceKey) -> ContentHash {
    ContentHash::hash(&key.canonical_bytes())
}

// These are the dated allocations actually used for this filing. Changing
// a binding or its evidence must be visible even if the totals coincide.
fn scope(report: &Report, allocation: &Allocation) -> Value {
    let bindings: Vec<_> = report.bindings.iter().map(|b| json!({
        "mark":b.mark,"respondent":b.respondent,"from":b.from,"until":b.until,
        "arcs":b.arcs.iter().map(source_id).collect::<Vec<_>>(),"evidence":b.evidence.digest(),
    })).collect();
    let joint: Vec<_> = report.joint.iter().map(|(key, share)| json!({
        "key":source_id(key),"fraction":exact(share.fraction),"evidence":share.evidence.digest(),
    })).collect();
    let mut tracks: Vec<_> = allocation
        .multiple_tracks
        .iter()
        .map(|t| {
            (
                source_id(&t.representative),
                source_id(&t.parallel),
                t.evidence.digest(),
            )
        })
        .collect();
    tracks.sort_unstable();
    json!({"bindings":bindings, "joint":joint, "multiple_tracks":tracks})
}

fn compare(reader: ParityRead<'_>) -> Result<Emit, u16> {
    let result = reader.read().map_err(|fault| match fault {
        ReadFault::FilingUse => 306,
        ReadFault::Parse(error) => error.code.raw(),
        ReadFault::Project(error) => error.code().raw(),
        ReadFault::Comparison(_) => 250,
    })?;
    let p = result.selected.projector;
    let members = project::members(p).map_err(|e| e.code().raw())?;
    let support = match &p.pin.receipt.coherence {
        Coherence::Coherent { .. } => "Coherent",
        Coherence::StructuralOnly => "StructuralOnly",
        Coherence::Mixed { .. } => return Err(250),
    };
    let manifest = p.pin.manifest;
    let network = json!({
        "digest":manifest.id().0, "contract":manifest.contract.0,"members":members,
        "coherence":manifest.coherence.0,"verdict":support,"expected_roster":manifest.expected_roster.0,
        "expected_predecessor":manifest.expected_predecessor.map(|id|id.0),
    });
    let receipt = &result.projection;
    let projection = receipt.digest();
    let before = receipt.twin_version;
    let after = result.selected.ledger.version();
    let admission = result.admission.0;
    let report = &result.report;
    let filing = &result.filing;
    let taint = reader
        .releases
        .iter()
        .fold(receipt.taint.join(reader.taint), |t, r| {
            t.join(&r.projector.carrier.carrier_taint)
        });
    let data = json!({
        "verb":"net.rights","op":"parity","served":true,"admitted":true,
        "support":"BoundReleaseSet","label":Report::LABEL,"claim_type":"Parity",
        "filing":report.filing,"filing_snapshot":filing.snapshot.0.to_string(),
        "filing_admission":admission,"filing_interpretation":filing.id().0,
        "roster_digest":report.authority.digest(),"allocation":scope(report,reader.allocation),
        "source_table":filing.canonical.0,"compared_table":filing.canonical.0,
        "lines":p.carrier.lines.snapshot.0.to_string(),"nodes":p.carrier.nodes.snapshot.0.to_string(),
        "arcs":p.pin.lines.rows.len(),"manifest":network,"report":render(report),
        "before":{"seq":before.seq,"root":before.root},"after":{"seq":after.seq,"root":after.root},
        "projection_receipt":projection,"admitted_inputs":receipt.admitted_inputs.0,
        "evidence_cut":receipt.evidence_cut.digest(),"attributions":taint.attribution(),
    });
    let mut out = Emit::ok("frr.net.rights", data);
    out.network_read = Some((
        NetworkReceipt::Rights {
            projection,
            admission,
        },
        before,
        after,
    ));
    Ok(out)
}

pub(in crate::net) fn serve(input: &Input<'_>, reader: ParityRead<'_>) -> Emit {
    let entry = input.entry();
    let fields = input.fields();
    if fields["op"] != "parity"
        || fields["r1"] != reader.filing.snapshot.0.to_string()
        || !fields.as_object().is_some_and(|f| f.len() == 2)
    {
        return refuse(entry, None, 302, "outside the bound comparison");
    }
    match compare(reader) {
        Ok(mut out) => {
            out.event = entry.event.clone();
            out.mode = verb_mode(entry);
            out
        }
        Err(code) => refuse(
            entry,
            Some("parity"),
            code,
            "comparison unavailable for this filing, grant and cut",
        ),
    }
}
