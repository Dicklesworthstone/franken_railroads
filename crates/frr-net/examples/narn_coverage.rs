//! BD-0039. Measure the actual November NARN captures without fabricating a
//! release manifest. This is a local comparison, never an admitted projection.
//! Source: Federal Railroad Administration and Bureau of Transportation Statistics.
#[path = "narn_coverage/inputs.rs"]
mod inputs;
use frr_core::{lane::LicenceLane, quantity::Mm};
use frr_ingest::{
    Parser,
    narn::{self as layers, NarnLinesParser, NarnNodesParser},
    narn_replay::{NarnMirror, committed_nodes},
    narn_set,
};
use frr_net::{
    carrier::{self, Carrier, SourceArc},
    coverage::{
        COUNTRIES, Captured, CoverageReport, NET_CLASSES, NarnParity, Verdict, country_code,
    },
    narn, parity,
    schema::{CarrierCoverage, NativeKey, SourceMeasureRange},
};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::{collections::BTreeMap, env, path::Path, process::ExitCode};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Forward,
    Reverse,
    Redigitize,
    Overlap,
}

fn layer(l: &inputs::Layer) -> Value {
    json!({"source":l.id.source.as_str(),"snapshot":l.id.snapshot,"retrieved_at_ms":l.retrieved,
        "licence_evidence":l.notice,"edition_label":"2026-10-20","data_period_evidence":null,
        "arcgis_edit_ms":l.id.data_edit.map(|t|t.get()),"query_pages":l.pages,"object_ids":l.count,
        "disposition":"CompleteUnpinned"})
}

fn measures(row: &CarrierCoverage) -> Result<Value> {
    let key = |k: &NativeKey| match k {
        NativeKey::FraArc(n) => Ok(*n),
        _ => Err("foreign source key"),
    };
    let mut gaps = vec![];
    for (source, range) in &row.uncovered {
        gaps.push((key(&source.key)?, range.from.get(), range.to.get()));
    }
    let mut repeated = vec![];
    for (source, range, n) in &row.overlaps {
        repeated.push((key(&source.key)?, range.from.get(), range.to.get(), n));
    }
    let by_parent: BTreeMap<_, _> = row.by_parent.iter().map(|(s, v)| (s.as_str(), v)).collect();
    Ok(
        json!({"source_arc_mm":row.source_arc_mm,"covered_mm":row.covered_mm,
        "uncovered":gaps,"overlaps":repeated,"by_parent":by_parent,"routed_mm":row.routed_mm,
        "closed_components":row.closed_components,"self_loops":row.self_loops,"parallel_pairs":row.parallel_pairs}),
    )
}

fn countries(report: &CoverageReport, total: &CarrierCoverage) -> Result<Value> {
    if report.projection.is_some()
        || !report.residuals.is_empty()
        || report.rows.len() != COUNTRIES.len()
    {
        return Err("expected a captured inventory only".into());
    }
    let mut data = json!({});
    let mut counts = [0_u64; 5];
    for c in COUNTRIES {
        let row = report.rows.get(&c).ok_or("missing country")?;
        if row.support.is_some()
            || row.parity != NarnParity::Unavailable
            || row.country != c
            || row.by_net.len() != NET_CLASSES.len()
            || row.verdict != row.coverage_verdict()
        {
            return Err("unexpected support, parity or classification".into());
        }
        let m = &row.coverage;
        for (sum, value) in counts.iter_mut().zip([
            m.source_arc_mm,
            m.covered_mm,
            m.closed_components.into(),
            m.self_loops.into(),
            m.parallel_pairs.into(),
        ]) {
            *sum = sum.checked_add(value).ok_or("total overflow")?;
        }
        let mut bins = json!({});
        for k in NET_CLASSES {
            bins[k] = measures(row.by_net.get(k).ok_or("missing NET class")?)?;
        }
        let verdict = match &row.verdict {
            Verdict::Pass => json!({"coverage":"Pass"}),
            Verdict::Fail { reasons } => {
                json!({"coverage":"Fail","reasons":reasons.iter().map(|r|format!("{r:?}")).collect::<Vec<_>>()})
            }
        };
        data[country_code(c)] = json!({"arcs":row.lengths.arcs,"over_half_percent":row.lengths.over,
            "geodesic_mm":row.geodesic_mm,"length_check":row.lengths.passes(),"zero_length_links":row.zero_length_links,
            "raw_parity":"Unavailable","support":null,"provisional_identity":row.provisional_identity,
            "verdict":verdict,"disposition":format!("{:?}",row.disposition),"coverage":measures(m)?,"by_net":bins});
    }
    if counts
        != [
            total.source_arc_mm,
            total.covered_mm,
            total.closed_components.into(),
            total.self_loops.into(),
            total.parallel_pairs.into(),
        ]
    {
        return Err("country totals do not reproduce the carrier".into());
    }
    Ok(data)
}

/// On a private copy, preserve summed length but cover the first
/// millimetre twice in place of the last one. Leave native rows alone.
fn trade_last_for_first(carrier: &mut Carrier) -> Result<u32> {
    for link in &mut carrier.links {
        if let Some(i) = link
            .measures
            .iter()
            .position(|s| s.from == Mm::ZERO && s.to.get() > 1)
        {
            let original = link.arcs[i];
            link.measures[i].to = Mm::new(link.measures[i].to.get() - 1);
            link.arcs.push(original);
            link.measures
                .push(SourceMeasureRange::new(Mm::ZERO, Mm::new(1))?);
            return Ok(original.0);
        }
    }
    Err("no interval for the overlap control".into())
}

/// A degree-two join can cross a country field without carrying BNDRY=2.
/// Measure its actual source sections before any negative control.
fn cross_country(carrier: &Carrier, arcs: &[SourceArc]) -> Result<Value> {
    let country: BTreeMap<_, _> = arcs.iter().map(|a| (a.key, a.country.as_str())).collect();
    let mut pairs = BTreeMap::<String, u64>::new();
    let mut lengths = BTreeMap::<&str, u64>::new();
    for link in &carrier.links {
        if link.arcs.len() < 2 {
            continue;
        }
        let mut codes = Vec::new();
        for (key, _) in &link.arcs {
            codes.push(*country.get(key).ok_or("unknown source arc")?);
        }
        codes.sort_unstable();
        codes.dedup();
        if codes.len() < 2 {
            continue;
        }
        *pairs.entry(codes.join(",")).or_default() += 1;
        for ((key, _), interval) in link.arcs.iter().zip(&link.measures) {
            let mm = lengths.entry(country[key]).or_default();
            *mm = mm
                .checked_add(interval.length().get())
                .ok_or("length overflow")?;
        }
    }
    Ok(json!({"links_by_country_set":pairs, "source_mm":lengths}))
}

fn footprint_total(
    arcs: &[SourceArc],
    lines: &inputs::Layer,
    carrier: &Carrier,
) -> Result<CarrierCoverage> {
    Ok(carrier::coverage(
        &lines.id,
        arcs,
        &carrier.footprints(arcs),
        &carrier.census,
    )?)
}

fn run(root: &Path, mode: Mode) -> Result<bool> {
    let inputs::Pair {
        store,
        lines,
        nodes,
    } = inputs::open(root)?;
    let (mirror, line_table) = NarnMirror::read_with_table(&store, lines.id.snapshot)
        .map_err(|e| format!("line interpretation {e:?}"))?;
    let node_table = committed_nodes(&store, nodes.id.snapshot)
        .map_err(|e| format!("node interpretation {e:?}"))?;
    drop(store);
    if !line_table.verify()
        || !node_table.verify()
        || line_table.digest != mirror.table()
        || line_table.rows.len() as u64 != lines.count
        || node_table.rows.len() as u64 != nodes.count
        || mirror.features().len() != line_table.rows.len()
    {
        return Err("capture did not reproduce the inventory".into());
    }
    let mut output = json!({"schema":"frr.net.captured_coverage/v1","manifest_prefix_sha256":inputs::PREFIX,
        "credit":"Federal Railroad Administration and Bureau of Transportation Statistics",
        "admitted":false,"valid_time":null,"projection":null,"joint_cut":null,"release_set":null,
        "period_label":"HYPOTHESIS from the same registered excerpts",
        "lines":layer(&lines),"nodes":layer(&nodes),
        "tables":[line_table.digest.0,node_table.digest.0],"parsers":[NarnLinesParser.version().0,NarnNodesParser.version().0],
        "raw_feature_root":mirror.digest(),"raw_parity":"Unavailable"});
    drop(mirror);
    let integrity = layers::integrity(&line_table.rows, &node_table.rows);
    let mismatches = narn_set::incidence_mismatches(&line_table.rows, &node_table.rows);
    output["integrity"] = json!({"endpoints":integrity,"incidence_mismatches":mismatches,
        "tolerance_degrees":narn_set::INCIDENCE_TOLERANCE_DEG});
    let (mut arcs, mut points) =
        narn::sources(&line_table.rows, &node_table.rows).map_err(|e| format!("sources {e:?}"))?;
    let (geodesic, lengths) =
        narn::lengths(&line_table.rows).map_err(|e| format!("lengths {e:?}"))?;
    // Bind every rounded distance, independently of row order. Comparing
    // only a country's total could conceal equal and opposite errors.
    let mut distances = Sha256::new();
    for (&key, mm) in &geodesic {
        distances.update(key.to_be_bytes());
        distances.update(mm.get().to_be_bytes());
    }
    output["geodesic_by_arc_sha256"] = json!(format!("{:x}", distances.finalize()));
    if mode == Mode::Redigitize {
        let mut reversed = line_table.rows;
        for arc in &mut reversed {
            arc.paths.reverse();
            for path in &mut arc.paths {
                path.reverse();
            }
        }
        let check = narn::lengths(&reversed).map_err(|e| format!("reversed lengths {e:?}"))?;
        if check.0 != geodesic || check.1 != lengths {
            return Err("A1 lengths changed under reversed digitization".into());
        }
    } else {
        drop(line_table);
    }
    drop(node_table);
    if mode == Mode::Reverse {
        arcs.reverse();
        points.reverse();
    }
    let graph = parity::native_graph(&lines.id, &nodes.id, &arcs)?;
    if graph.edges().len() != arcs.len() {
        return Err("native incidence changed".into());
    }
    output["native"] =
        json!({"root":graph.digest(),"edges":graph.edges().len(),"anchors":graph.anchors().len()});
    drop(graph);
    if mode == Mode::Redigitize {
        // Change only A1's input. The native feature root, incidence and
        // length check must continue to describe the archived bytes.
        for arc in &mut arcs {
            std::mem::swap(&mut arc.from, &mut arc.to);
            arc.vertices.reverse();
        }
        output["carrier_input_redigitized"] = json!(true);
    }
    let mut built = carrier::build(LicenceLane::Open, &lines.id, &nodes.id, &arcs, &points)
        .map_err(|e| format!("build {e:?}"))?;
    output["original_carrier"] =
        json!({"root":built.root(),"links":built.links.len(),"anchors":built.anchors.len()});
    output["multi_country"] = cross_country(&built, &arcs)?;
    if mode == Mode::Overlap {
        output["planted_interval_defect"] = json!({"arc":trade_last_for_first(&mut built)?,
            "gap_mm":1,"duplicated_mm":1});
    }
    let total = footprint_total(&arcs, &lines, &built)?;
    let capture = Captured {
        lines: &lines.id,
        nodes: &nodes.id,
        arcs: &arcs,
        carrier: &built,
        geodesic: &geodesic,
    };
    let report = capture
        .observe(&[], &[])
        .map_err(|e| format!("coverage {e:?}"))?;
    if report.rows.values().map(|r| r.lengths.over).sum::<u64>() != lengths.over
        || report.rows.values().map(|r| r.lengths.arcs).sum::<u64>() != lengths.arcs
    {
        return Err("country length checks did not reproduce the population".into());
    }
    output["total"] = measures(&total)?;
    output["coverage_scope"] = json!(format!("{:?}", report.coverage_scope));
    output["countries"] = countries(&report, &total)?;
    println!("{output}");
    Ok(integrity.dangling == 0
        && mismatches == 0
        && report.rows.values().all(|r| r.verdict == Verdict::Pass))
}

fn main() -> ExitCode {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let (dir, mode) = match args.as_slice() {
        [dir] => (dir, Mode::Forward),
        [dir, flag] if flag == "--reverse" => (dir, Mode::Reverse),
        [dir, flag] if flag == "--redigitize" => (dir, Mode::Redigitize),
        [dir, flag] if flag == "--overlap" => (dir, Mode::Overlap),
        _ => {
            eprintln!("usage: narn_coverage ARCHIVE [--reverse|--redigitize|--overlap]");
            return ExitCode::from(4);
        }
    };
    match run(Path::new(dir), mode) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(2),
        Err(e) => {
            eprintln!("NARN diagnostic: {e}");
            ExitCode::from(3)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frr_core::{
        key::{Sha256, SnapshotId},
        lane::SrcId,
    };
    use frr_net::schema::ReleaseId;

    #[test]
    fn unchanged_measure_sum_cannot_hide_a_terminal_gap() {
        let id = |source: &str, n| ReleaseId {
            source: SrcId::new(source).unwrap(),
            snapshot: SnapshotId(Sha256([n; 32])),
            published: None,
            data_edit: None,
        };
        let (lines, nodes) = (id("SRC-NA-001", 1), id("SRC-NA-002", 2));
        let arcs = COUNTRIES.map(|country| {
            let code = country_code(country);
            let key = u32::from(code.as_bytes()[0]);
            SourceArc {
                key,
                from: key,
                to: key + 1000,
                country: code.into(),
                net: Some("F".into()),
                length: Mm::new(100),
                vertices: Vec::new(),
            }
        });
        let geodesic = arcs.iter().map(|a| (a.key, a.length)).collect();
        let mut built = carrier::build(LicenceLane::Open, &lines, &nodes, &arcs, &[]).unwrap();
        let observe = |c: &Carrier| {
            let r = Captured {
                lines: &lines,
                nodes: &nodes,
                arcs: &arcs,
                carrier: c,
                geodesic: &geodesic,
            }
            .observe(&[], &[])
            .unwrap();
            let total = carrier::coverage(&lines, &arcs, &c.footprints(&arcs), &c.census).unwrap();
            (countries(&r, &total).unwrap(), total)
        };
        let (clean, c) = observe(&built);
        for code in ["US", "CA", "MX"] {
            assert_eq!(clean[code]["by_net"]["Unconfirmed"]["covered_mm"], 100);
            assert_eq!(clean[code]["verdict"]["coverage"], "Pass");
            assert_eq!(clean[code]["raw_parity"], "Unavailable");
            assert!(clean[code]["support"].is_null());
        }
        assert_eq!(
            cross_country(&built, &arcs).unwrap()["source_mm"],
            json!({})
        );
        let mut chain = arcs.clone();
        chain[0].to = chain[1].from;
        let linked = carrier::build(LicenceLane::Open, &lines, &nodes, &chain, &[]).unwrap();
        assert_eq!(
            cross_country(&linked, &chain).unwrap(),
            json!({"links_by_country_set":{"CA,US":1}, "source_mm":{"US":100,"CA":100}})
        );
        let victim = trade_last_for_first(&mut built).unwrap();
        let (changed, bad) = observe(&built);
        let code = &arcs.iter().find(|a| a.key == victim).unwrap().country;
        assert_eq!(
            built
                .footprints(&arcs)
                .iter()
                .map(|(_, s, e)| e - s)
                .sum::<u64>(),
            c.source_arc_mm
        );
        assert_eq!((bad.source_arc_mm, bad.covered_mm), (300, 299));
        assert_eq!(changed[code]["verdict"]["coverage"], "Fail");
        assert_eq!(
            changed[code]["coverage"]["uncovered"],
            json!([[victim, 99, 100]])
        );
        assert_eq!(
            changed[code]["coverage"]["overlaps"],
            json!([[victim, 0, 1, 2]])
        );
        println!(
            "Source {victim} has a one mm gap and depth two at the origin. Raw sum remained 300 mm."
        );
    }
}
