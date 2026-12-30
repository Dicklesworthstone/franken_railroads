//! Local, read-only `net.coverage` and `net.project` over the committed NARN excerpts (BD-0036):
//! carrier build A1 on the excerpt's lines and nodes, and the build's source
//! coverage as an interval union (PO-NET-13), and the step-6 check of geodesic
//! lengths against MILES. `macro_links` counts the macro carrier over the
//! same excerpts (`carrier::macro_arcs`). The excerpts are not an admitted
//! release set, so no coherence verdict is given; no request is submitted and
//! no admission minted.
use std::collections::{BTreeMap, BTreeSet};

use frr_core::lane::{LicenceLane, SrcId};
use frr_ingest::excerpts::{Excerpts, Layer, NARN_LINES};
use frr_net::{
    carrier,
    coverage::{COUNTRIES, Captured, country_code},
    geodesy::LengthCheck,
    narn, parity,
    schema::{CarrierCoverage, ReleaseId},
};
use frr_verbs::grammar::{Input, Readiness};
use serde_json::{Value, json};

use crate::out::Emit;
use crate::table::{refuse, verb_mode};

mod rows;

pub(crate) fn local(input: &Input<'_>) -> Option<Emit> {
    let entry = input.entry();
    if input.readiness() == Readiness::Probe {
        return None;
    }
    if entry.verb.name.0 == "net.project" {
        return project(input);
    }
    if entry.verb.name.0 != "net.coverage" {
        return None;
    }
    let fields = input.fields().as_object()?;
    if fields.keys().any(|k| k != "countries") {
        return None;
    }
    // `--countries US,CA` measures those countries' arcs. A bare call stays
    // the M0 unserved read that the Cab roster expects.
    let selection = fields.get("countries")?.as_str()?;
    // Explicit, pinned fixture selection follows the local src.query convention.
    let omission = selection == rows::OMISSION;
    let codes = COUNTRIES.map(country_code);
    let countries: BTreeSet<_> = if omission {
        codes.into_iter().collect()
    } else {
        selection.split(',').map(str::trim).collect()
    };
    if countries.is_empty() || countries.iter().any(|c| !codes.contains(c)) {
        return None;
    }
    let mut output = match Excerpts::load().and_then(|excerpts| excerpts.narn()) {
        Ok((lines, nodes)) => Emit::ok(
            "frr.net.coverage",
            coverage(
                entry.verb.name.0.as_str(),
                &lines,
                &nodes,
                &countries,
                omission,
            ),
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

/// A local preview requires the exact lines snapshot. An unknown release,
/// partial request or other scope still needs a release service. Do not
/// manufacture a principal, an admission or a ProjectionReceipt for it.
fn project(input: &Input<'_>) -> Option<Emit> {
    let fields = input.fields().as_object()?;
    let requested = fields.get("release")?.as_str()?;
    if fields.get("mode")?.as_str()? != "narn-parity"
        || fields.get("level").is_some_and(|v| v != "meso")
        || fields.get("lane_ceiling").is_some_and(|v| v != "open")
        || fields
            .keys()
            .any(|k| !matches!(k.as_str(), "release" | "mode" | "level" | "lane_ceiling"))
    {
        return None;
    }
    let entry = input.entry();
    let parsed = Excerpts::load().and_then(|excerpts| {
        if excerpts
            .snapshot_of(NARN_LINES)
            .is_none_or(|id| id.0.to_string() != requested)
        {
            return Ok(None);
        }
        Ok(Some((excerpts.narn_mirror()?, excerpts.narn()?)))
    });
    let (mirror, (lines, nodes)) = match parsed {
        Ok(answer) => answer?,
        Err(error) => {
            let mut output = refuse(entry, None, error.code.raw(), &error.detail);
            output.next.clear();
            return Some(output);
        }
    };
    let l = release("SRC-NA-001", &lines);
    let n = release("SRC-NA-002", &nodes);
    let graph = narn::sources(&lines.table.rows, &nodes.table.rows)
        .map_err(|_| "NARN carrier inputs invalid")
        .and_then(|(arcs, _)| {
            parity::native_graph(&l, &n, &arcs).map_err(|_| "NARN source graph invalid")
        });
    let graph = match graph {
        Ok(g) => g,
        Err(why) => return Some(refuse(entry, None, 543, why)),
    };
    let integrity = frr_ingest::narn::integrity(&lines.table.rows, &nodes.table.rows);
    let mut output = Emit::ok(
        "frr.net.project",
        json!({
            "verb":entry.verb.name.0, "served":true, "mode":"narn-parity", "level":"meso",
            "support":"UnadmittedExcerpt", "admitted":false, "coherence":null,
            "projection_receipt":null, "claim_type":null, "narn_parity":"Unavailable",
            "lines":l.snapshot.0.to_string(), "nodes":n.snapshot.0.to_string(),
            "canonical_table":mirror.table().0.to_string(),
            "graph_digest":graph.digest().to_string(), "feature_root":mirror.digest().to_string(),
            "feature_bytes":mirror.features().map(|(_, b)| b.len()).sum::<usize>(),
            "arcs":graph.edges().len(), "endpoints":graph.anchors().len(),
            "dangling_arcs":integrity.dangling,
        }),
    );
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
    countries: &BTreeSet<&str>,
    omission: bool,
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
    let (arcs, mut built, main) = match built {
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
    let assignments = if omission {
        let Some(spans) = rows::plant(lines, &lines_release, &nodes_release, &mut built) else {
            return json!({"verb":verb,"served":false,"why":"omission fixture does not bind these layers"});
        };
        spans
    } else {
        Vec::new()
    };
    let captured = Captured {
        lines: &lines_release,
        nodes: &nodes_release,
        carrier: &built,
        arcs: &arcs,
        geodesic: &geodesic,
    };
    let report = match captured.observe(&[], &assignments) {
        Ok(r) => r,
        Err(fault) => return json!({"verb":verb,"served":false,"why":format!("{fault:?}")}),
    };
    // Keep the aggregate fields for BD-0036 readers, reducing only selected
    // rows. A partial request is never a fallback decision for all countries.
    let selected: Vec<_> = report
        .rows
        .values()
        .filter(|row| countries.contains(country_code(row.country)))
        .collect();
    let mut length_check = LengthCheck::default();
    let mut geodesic_mm = 0u64;
    let mut by_country = BTreeMap::new();
    for row in &selected {
        length_check.arcs += row.lengths.arcs;
        length_check.over += row.lengths.over;
        geodesic_mm += row.geodesic_mm;
        by_country.insert(country_code(row.country), rows::excerpt(row));
    }
    let total =
        |f: fn(&CarrierCoverage) -> u64| selected.iter().map(|row| f(&row.coverage)).sum::<u64>();
    json!({
        "verb":verb,"served":true,"synthetic":omission,"admitted":false,"coherence":null,
        "fixture":omission.then_some(rows::OMISSION),
        "lines":lines_release.snapshot.0.to_string(),"nodes":nodes_release.snapshot.0.to_string(),
        "countries":countries,"arcs":length_check.arcs,"links":built.links.len(),
        "macro_links":main.links.len(),"carrier_root":built.root().to_string(),
        "lengths":{"arcs":length_check.arcs,"over":length_check.over,"passes":length_check.passes(),"geodesic_mm":geodesic_mm},
        "coverage":{
            "source_arc_mm":total(|c|c.source_arc_mm),"covered_mm":total(|c|c.covered_mm),
            "uncovered":total(|c|c.uncovered.len() as u64),"overlaps":total(|c|c.overlaps.len() as u64),
            "routed_mm":total(|c|c.routed_mm),"closed_components":total(|c|c.closed_components.into()),
            "self_loops":total(|c|c.self_loops.into()),"parallel_pairs":total(|c|c.parallel_pairs.into())
        },
        "rows":by_country,
        "coverage_scope":(selected.len()==COUNTRIES.len()).then(||rows::scope(report.coverage_scope)),
        "respondent_assignments":if omission {"Fixture"} else {"Unavailable"},
        "residuals":rows::residuals(&report),
    })
}
