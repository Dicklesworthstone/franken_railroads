//! Local, read-only `net.coverage` over the committed NARN excerpts (BD-0036):
//! carrier build A1 on the excerpt's lines and nodes, and the build's source
//! coverage as an interval union (PO-NET-13), and the step-6 check of geodesic
//! lengths against MILES. `macro_links` counts the macro carrier over the
//! same excerpts (`carrier::macro_arcs`). The excerpts are not an admitted
//! release set, so no coherence verdict is given; no request is submitted and
//! no admission minted.
use std::collections::{BTreeMap, BTreeSet};

use frr_core::lane::{LicenceLane, SrcId};
use frr_ingest::excerpts::{Excerpts, Layer};
use frr_net::{
    carrier::{self, Census},
    geodesy::LengthCheck,
    narn,
    schema::ReleaseId,
};
use frr_verbs::grammar::{Input, Readiness};
use serde_json::{Value, json};

use crate::out::Emit;
use crate::table::{refuse, verb_mode};

pub(crate) fn local(input: &Input<'_>) -> Option<Emit> {
    let entry = input.entry();
    if entry.verb.name.0 != "net.coverage" || input.readiness() == Readiness::Probe {
        return None;
    }
    let fields = input.fields().as_object()?;
    if fields.keys().any(|k| k != "countries") {
        return None;
    }
    // `--countries US,CA` measures those countries' arcs. A bare call stays
    // the M0 unserved read that the Cab roster expects.
    let countries: BTreeSet<String> = fields
        .get("countries")?
        .as_str()?
        .split(',')
        .map(|c| c.trim().to_owned())
        .filter(|c| !c.is_empty())
        .collect();
    if countries.is_empty() {
        return None;
    }
    let mut output = match Excerpts::load().and_then(|excerpts| excerpts.narn()) {
        Ok((lines, nodes)) => Emit::ok(
            "frr.net.coverage",
            coverage(entry.verb.name.0.as_str(), &lines, &nodes, &countries),
        ),
        Err(error) => {
            let mut output = refuse(entry, None, error.code.raw(), &error.detail);
            output.next.clear();
            output
        }
    };
    output.event = entry.event.clone();
    output.mode = verb_mode(entry);
    Some(output)
}

fn release(source: &str, layer: &Layer<impl Sized>) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(source).expect("a registered NARN source"),
        snapshot: layer.snapshot,
        published: None,
        data_edit: layer.edit,
    }
}

/// Build the carrier over every excerpt arc and measure the selected arcs. A
/// build fault on the committed excerpts is reported unserved with its fault.
fn coverage(
    verb: &str,
    lines: &Layer<frr_ingest::narn::NarnArc>,
    nodes: &Layer<frr_ingest::narn::NarnNode>,
    countries: &BTreeSet<String>,
) -> Value {
    let (lines_release, nodes_release) =
        (release("SRC-NA-001", lines), release("SRC-NA-002", nodes));
    let built = narn::sources(&lines.table.rows, &nodes.table.rows)
        .map_err(|fault| format!("{fault:?}"))
        .and_then(|(arcs, source_nodes)| {
            let build = |arcs: &[carrier::SourceArc]| {
                carrier::build(
                    LicenceLane::Open,
                    &lines_release,
                    &nodes_release,
                    arcs,
                    &source_nodes,
                )
                .map_err(|fault| format!("{fault:?}"))
            };
            let full = build(&arcs)?;
            let main = build(&carrier::macro_arcs(&arcs))?;
            Ok((arcs, full, main))
        });
    let (arcs, built, main) = match built {
        Ok(pair) => pair,
        Err(why) => {
            return json!({"verb": verb, "served": false, "why": why});
        }
    };
    let geodesic = match narn::lengths(&lines.table.rows) {
        Ok((geodesic, _)) => geodesic,
        Err(fault) => {
            return json!({"verb": verb, "served": false, "why": format!("{fault:?}")});
        }
    };
    let selected: Vec<_> = arcs
        .into_iter()
        .filter(|a| countries.contains(&a.country))
        .collect();
    // Step 6 over the selected arcs. `sources` and `lengths` read the same
    // rows, so every selected key has a geodesic length.
    let mut length_check = LengthCheck::default();
    let mut geodesic_mm: u64 = 0;
    for arc in &selected {
        let measured = geodesic[&arc.key];
        length_check.add(measured, arc.length);
        geodesic_mm += measured.get();
    }
    type Classes = BTreeMap<(String, String), u64>;
    let keep = |map: &Classes| -> Classes {
        map.iter()
            .filter(|((country, _), _)| countries.contains(country))
            .map(|(k, v)| (k.clone(), *v))
            .collect()
    };
    let census = Census {
        closed_components: keep(&built.census.closed_components),
        self_loops: keep(&built.census.self_loops),
        parallel_pairs: keep(&built.census.parallel_pairs),
    };
    let footprints = built.footprints(&selected);
    match carrier::coverage(&lines_release, &selected, &footprints, &census) {
        Ok(c) => json!({
            "verb": verb, "served": true, "synthetic": false, "admitted": false,
            "coherence": Value::Null,
            "lines": lines_release.snapshot.0.to_string(),
            "nodes": nodes_release.snapshot.0.to_string(),
            "countries": countries,
            "arcs": selected.len(),
            "links": built.links.len(),
            "macro_links": main.links.len(),
            "carrier_root": built.root().to_string(),
            "lengths": {
                "arcs": length_check.arcs, "over": length_check.over,
                "passes": length_check.passes(), "geodesic_mm": geodesic_mm
            },
            "coverage": {
                "source_arc_mm": c.source_arc_mm, "covered_mm": c.covered_mm,
                "uncovered": c.uncovered.len(), "overlaps": c.overlaps.len(),
                "routed_mm": c.routed_mm, "closed_components": c.closed_components,
                "self_loops": c.self_loops, "parallel_pairs": c.parallel_pairs
            }
        }),
        Err(fault) => json!({"verb": verb, "served": false, "why": format!("{fault:?}")}),
    }
}
