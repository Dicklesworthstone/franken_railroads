//! Build and inspect the generated physical layer without external source data.
use frr_gen::{SpurApproach, generate_topology, routes::PhysicalRoutes};
use frr_net_schema::TopologyLineage;
use serde_json::{Value, json};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "cargo xtask gen-topology --card <shortline-mini/v1|shortline/v1> --seed <u64> [--report <file>]";

struct Options<'a> {
    card: &'a str,
    seed: u64,
    report: Option<&'a str>,
}

fn parse(args: &[String]) -> Result<Options<'_>, String> {
    let (mut card, mut seed, mut report) = (None, None, None);
    let mut args = args.iter().map(String::as_str);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .filter(|v| !v.is_empty() && !v.starts_with("--"))
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag {
            "--card" if card.is_none() => card = Some(value),
            "--seed" if seed.is_none() => {
                seed = Some(
                    value
                        .parse()
                        .map_err(|_| "expected an unsigned 64-bit seed")?,
                )
            }
            "--report" if report.is_none() => report = Some(value),
            _ => return Err(format!("unknown or repeated option {flag}")),
        }
    }
    Ok(Options {
        card: card.ok_or("--card is required")?,
        seed: seed.ok_or("--seed is required")?,
        report,
    })
}

/// Complete the new file before replacing a previous report.
pub(crate) fn write_report(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut name = path
        .file_name()
        .ok_or_else(|| io::Error::other("invalid report filename"))?
        .to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let pending = path.with_file_name(name);
    let mut output = std::fs::File::create_new(&pending)?;
    let result = output.write_all(bytes).and_then(|()| output.flush());
    drop(output);
    let result = result.and_then(|()| std::fs::rename(&pending, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&pending);
    }
    result
}

fn id(key: u128) -> String {
    format!("{key:032x}")
}

fn build_report(options: &Options<'_>) -> Result<Value, String> {
    let topology = generate_topology(options.card, options.seed).map_err(|e| e.to_string())?;
    let routes = PhysicalRoutes::from_topology(&topology, topology.yard)
        .ok_or("generated yard missing from physical graph")?;
    let mut sites = Vec::new();
    let destinations = std::iter::once(("interchange".to_owned(), topology.interchange)).chain(
        topology
            .customers
            .iter()
            .enumerate()
            .map(|(i, &a)| (format!("customer-{}", i + 1), a)),
    );
    for (name, anchor) in destinations {
        let path = routes
            .path_to(anchor)
            .ok_or_else(|| format!("no physical path to {name}"))?;
        let distance = u64::try_from(path.distance_mm).map_err(|_| "distance exceeds u64")?;
        sites.push(json!({
            "site": name, "anchor": id(anchor.get()), "distance_mm": distance,
            "links_from_yard": path.links.iter().map(|l| id(l.get())).collect::<Vec<_>>(),
        }));
    }
    let links = topology
        .links
        .iter()
        .map(|link| {
            json!({
                "id": id(link.id.get()), "from": id(link.from.get()), "to": id(link.to.get()),
                "kind": link.kind.as_str(), "length_mm": link.length.get(),
                "spur_approach": link.spur_approach.map(|approach| match approach {
                    SpurApproach::Facing => "facing", SpurApproach::Trailing => "trailing",
                }),
            })
        })
        .collect::<Vec<_>>();
    let TopologyLineage::Generated {
        grammar,
        parameters,
    } = &topology.lineage
    else {
        return Err("generated card returned a different topology lineage".into());
    };
    Ok(json!({
        "schema": "frr.generated-physical-topology/v1",
        "card": topology.card, "seed": topology.seed.to_string(),
        "topology_digest": topology.digest(),
        "lineage": { "family": "Generated", "grammar": grammar, "parameters": parameters },
        "graph_digest": topology.graph.digest(),
        "anchors": topology.graph.anchors().iter().map(|a| id(a.get())).collect::<Vec<_>>(),
        "yard": id(topology.yard.get()), "links": links, "sites": sites,
    }))
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let options = match parse(args) {
        Ok(opts) => opts,
        Err(e) => {
            eprintln!("{e}\nUsage: {USAGE}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let result = build_report(&options).and_then(|report| {
        let mut bytes = serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        match options.report {
            Some(path) => write_report(Path::new(path), &bytes),
            None => io::stdout().lock().write_all(&bytes),
        }
        .map_err(|e| e.to_string())
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gen-topology: {e}");
            ExitCode::FAILURE
        }
    }
}
