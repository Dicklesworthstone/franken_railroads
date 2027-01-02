//! BD-0039. Read-only Cab rendering of the typed meso measurements.
use frr_core::quantity::Mm;
use frr_ingest::{excerpts::Layer, narn::NarnArc};
use frr_net::{
    carrier::Carrier,
    coverage::{
        Attribution, Ceiling, CountryCoverageRow, CoverageDisposition, CoverageReport, Failure,
        NarnParity, RespondentState, Scope, Verdict, country_code,
    },
    schema::{CarrierCoverage, NativeKey, ReleaseId, SourceKey, SourceMeasureRange},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) const OMISSION: &str = "fixture:mx-omission";

/// The fixture selects *inputs*. Pin both sources, retain the complete
/// denominator and remove whole links only. Respondents here are explicitly
/// synthetic, never inferred from NARN owner candidates.
pub(super) fn plant(
    input: &Layer<NarnArc>,
    lines: &ReleaseId,
    nodes: &ReleaseId,
    carrier: &mut Carrier,
) -> Option<Vec<Attribution>> {
    let spec: Value =
        serde_json::from_str(include_str!("../../tests/fixtures/net_mx_omission.json")).ok()?;
    if spec["lines_snapshot"] != lines.snapshot.0.to_string()
        || spec["nodes_snapshot"] != nodes.snapshot.0.to_string()
    {
        return None;
    }
    let mut assigned = Vec::new();
    for entry in spec["fixture_allocations"].as_array()? {
        let id = entry["arc"].as_i64()?;
        let arc = input.table.rows.iter().find(|a| a.arc == id)?;
        let state = arc.state.as_ref()?;
        if entry["state"].as_str()? != state {
            return None;
        }
        let respondent = entry["respondent"].as_str()?;
        if !respondent.starts_with("fixture-") {
            return None;
        }
        let end = Mm::new(u64::try_from(arc.length_mm?).ok()?);
        assigned.push(Attribution {
            to: RespondentState {
                respondent: respondent.into(),
                state: state.clone(),
            },
            key: SourceKey {
                release: lines.clone(),
                key: NativeKey::FraArc(u32::try_from(id).ok()?),
            },
            range: SourceMeasureRange::new(Mm::new(0), end).ok()?,
            unavailable: false,
        });
    }
    for arc in spec["omit_projected_arcs"].as_array()? {
        let id = u32::try_from(arc.as_u64()?).ok()?;
        let index = carrier
            .links
            .iter()
            .position(|link| link.arcs.len() == 1 && link.arcs[0].0 == id)?;
        carrier.links.remove(index);
    }
    Some(assigned)
}

fn interval(key: &SourceKey, range: SourceMeasureRange) -> Value {
    let NativeKey::FraArc(id) = key.key else {
        unreachable!("NARN source measures")
    };
    json!({"source":key.release.source.as_str(),"revision":key.release.snapshot.0.to_string(),
        "fra_arc_id":id,"from_mm":range.from.get(),"to_mm":range.to.get()})
}

fn measures(c: &CarrierCoverage) -> Value {
    let parents: BTreeMap<_, _> = c
        .by_parent
        .iter()
        .map(|(p, (length, covered))| {
            (
                p.as_str(),
                json!({"source_arc_mm":length,"covered_mm":covered}),
            )
        })
        .collect();
    let uncovered: Vec<_> = c.uncovered.iter().map(|(k, r)| interval(k, *r)).collect();
    let overlaps: Vec<_> = c
        .overlaps
        .iter()
        .map(|(k, r, n)| {
            let mut entry = interval(k, *r);
            entry["multiplicity"] = json!(n);
            entry
        })
        .collect();
    json!({
        "source_arc_mm":c.source_arc_mm,"covered_mm":c.covered_mm,
        "uncovered":uncovered,"overlaps":overlaps,"by_parent":parents,"routed_mm":c.routed_mm,
        "closed_components":c.closed_components,"self_loops":c.self_loops,"parallel_pairs":c.parallel_pairs,
    })
}

fn reasons(list: &[Failure]) -> Vec<Value> {
    list.iter()
        .map(|r| match r {
            Failure::NoSourceArcs => json!("NoSourceArcs"),
            Failure::Uncovered => json!("Uncovered"),
            Failure::ZeroLengthLink => json!("ZeroLengthLink"),
            Failure::GeodesicMiles => json!("GeodesicMiles"),
            Failure::MixedRelease => json!("MixedRelease"),
            Failure::PeerFailed(c) => json!({"peer_failed":country_code(*c)}),
        })
        .collect()
}

pub(super) fn scope(s: Scope) -> &'static str {
    match s {
        Scope::All => "All",
        Scope::UsOnly => "UsOnly",
        Scope::Blocked => "Blocked",
    }
}

fn release(r: &ReleaseId) -> Value {
    json!({"source":r.source.as_str(),"revision":r.snapshot.0.to_string(),
        "data_edit_ms":r.data_edit.map(|d|d.get())})
}

pub(super) fn render(r: &CountryCoverageRow) -> Value {
    let (verdict, why) = match &r.verdict {
        Verdict::Pass => ("Pass", Vec::new()),
        Verdict::Fail { reasons: r } => ("Fail", reasons(r)),
    };
    let disposition = match &r.disposition {
        CoverageDisposition::Included => json!({"kind":"Included"}),
        CoverageDisposition::Blocking => json!({"kind":"Blocking"}),
        CoverageDisposition::Omitted {
            country,
            reasons: r,
            fallback,
        } => json!({
            "kind":"Omitted","country":country_code(*country),"reasons":reasons(r),"fallback":scope(*fallback),
        }),
    };
    let by_net: BTreeMap<_, _> = r.by_net.iter().map(|(k, c)| (*k, measures(c))).collect();
    let parity = match r.parity {
        NarnParity::Unavailable => "Unavailable",
        NarnParity::Pass => "Pass",
        NarnParity::Fail => "Fail",
    };
    let mut row = json!({
        "country":country_code(r.country),"lines":release(&r.lines),"nodes":release(&r.nodes),
        "manifest":null,"coherence":null,"support":"UnadmittedExcerpt","provisional_identity":r.provisional_identity,
        "coverage":measures(&r.coverage),"by_net":by_net,
        "lengths":{"arcs":r.lengths.arcs,"over":r.lengths.over,"passes":r.lengths.passes(),"geodesic_mm":r.geodesic_mm},
        "zero_length_links":r.zero_length_links,"narn_parity":parity,
        "verdict":verdict,"reasons":why,"disposition":disposition
    });
    if let Some(s) = &r.support {
        row["support"] = json!("BoundReleaseSet");
        row["manifest"] = json!(s.manifest.id().0);
        row["admitted_inputs"] = json!(s.admitted.digest().0);
        row["coherence_receipt"] = json!(s.manifest.coherence.0);
        row["coherence"] = json!(match &s.coherence {
            frr_ingest::narn_set::Coherence::Coherent { .. } => "Coherent",
            frr_ingest::narn_set::Coherence::StructuralOnly => "StructuralOnly",
            frr_ingest::narn_set::Coherence::Mixed { .. } => "Mixed",
        });
        row["ceiling"] = json!(match s.ceiling {
            Ceiling::Coherent => "Coherent",
            Ceiling::M0ExactPin => "M0ExactPin",
            Ceiling::Mixed => "Mixed",
        });
    }
    row
}

pub(super) fn residuals(r: &CoverageReport) -> Vec<Value> {
    r.residuals.iter().map(|(to,residual)|{
        let intervals:Vec<_>=residual.intervals.iter().map(|(k,i)|interval(k,*i)).collect();
        json!({"respondent":to.respondent,"state":to.state,"unavailable_mm":residual.unavailable_mm,"intervals":intervals})
    }).collect()
}
