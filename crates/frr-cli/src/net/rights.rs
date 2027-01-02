//! Read the registered Open STB workbook on the NARN excerpt. The
//! quarantined publisher extract is an independent test input only.
pub(super) mod admitted;
mod query;
pub(super) mod record;

use super::{Emit, Excerpts, Input, Layer, Value, json, refuse, release, verb_mode};
use frr_core::{
    ContentHash,
    quantity::Rational,
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{
    CanonicalTable,
    excerpts::STB_R1,
    r1::{self, FiledLine, Miles, Schedule, Scope, StbParser},
};
use frr_net::{
    rights::parity::{Allocation, Area, Binding, Excerpt, Fault, Report, Request, Roster},
    schema::ClaimId,
};

const ROSTER: &[u8] = include_bytes!("../../../../fixtures/net/rights/bnsf-2025.json");
const INPUT: &str = "fixture:bnsf-2025-v1";
const DOUBLE: &str = "fixture:bnsf-2025-double-canada";
const LINES: &[u8] = include_bytes!("../../../../fixtures/ingest/SRC-NA-001/1.0/snapshots.json");
const NODES: &[u8] = include_bytes!("../../../../fixtures/ingest/SRC-NA-002/1.0/snapshots.json");

fn date(v: &Value) -> Option<CivilDate> {
    let mut parts = v.as_str()?.split('-');
    let d = CivilDate::new(
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    )
    .ok()?;
    parts.next().is_none().then_some(d)
}

fn roster(book: &Layer<FiledLine>) -> Option<Roster> {
    let data: Value = serde_json::from_slice(ROSTER).ok()?;
    let filing = &book.table.rows.first()?.filing;
    if data["source"] != filing.source
        || data["revision"] != filing.revision.to_string()
        || data["snapshot"] != book.snapshot.0.to_string()
        || data["respondent"] != filing.respondent
        || data["fiscal_year_end"] != filing.fiscal_year_end
        || data["evidence"].as_str()?.trim().is_empty()
    {
        return None;
    }
    let mut bindings = vec![];
    for b in data["bindings"].as_array()? {
        if b["evidence"].as_str()?.trim().is_empty() {
            return None;
        }
        bindings.push(Binding {
            mark: b["mark"].as_str()?.to_owned(),
            respondent: b["respondent"].as_str()?.to_owned(),
            from: date(&b["from"])?,
            until: date(&b["until"])?,
            arcs: Default::default(),
            evidence: ClaimId::from_digest(ContentHash::hash(b.to_string().as_bytes())),
        });
    }
    Some(Roster {
        respondent: filing.respondent.clone(),
        year_end: date(&data["fiscal_year_end"])?,
        revision: filing.revision,
        authority: ClaimId::from_digest(ContentHash::hash(ROSTER)),
        bindings,
    })
}

fn capture(bytes: &[u8], snapshot: &str) -> Option<UtcMillis> {
    let meta: Value = serde_json::from_slice(bytes).ok()?;
    if meta["input"]["snapshot"] != snapshot {
        return None;
    }
    Some(UtcMillis::new(meta["retrieved_at_ms"].as_i64()?))
}

// Corrupt one operand in a copy. Never rewrite the sealed workbook, the
// filed revision, or the previously computed digest of the source table.
fn double_canada(filing: &CanonicalTable<FiledLine>) -> Option<CanonicalTable<FiledLine>> {
    let mut rows = filing.rows.clone();
    let included = rows.iter().find_map(|r| match &r.schedule {
        Schedule::S700(t) if r.line == 57 && t.scope == Scope::IncludedCanada => {
            t.c_to_i[0]?.as_whole()
        }
        _ => None,
    })?;
    let system = rows.iter_mut().find_map(|r| match &mut r.schedule {
        Schedule::S700(t) if r.line == 57 && t.scope == Scope::System => Some(t),
        _ => None,
    })?;
    let total = system.c_to_i[0]?.as_whole()?.checked_add(included)?;
    system.c_to_i[0] = Some(Miles::parse(&total.to_string()).ok()?);
    Some(CanonicalTable::new(rows))
}

fn exact(miles: Rational) -> String {
    if miles.den.get() == 1 {
        miles.num.to_string()
    } else {
        format!("{}/{}", miles.num, miles.den)
    }
}
fn label<T: std::fmt::Debug>(v: T) -> String {
    format!("{v:?}")
}

fn render(report: &Report) -> Value {
    let cells: Vec<_> = report
        .cells
        .iter()
        .map(|(a, c)| {
            let area = match &a.area {
                Area::State(name) => name.clone(),
                other => label(other),
            };
            json!({
                "area":area,"schedule":a.schedule(),"line":a.line,"column":a.column,
                "filed":c.filed,"mapped":c.unsupported.is_none().then(||exact(c.mapped)),
                "observed_component":exact(c.mapped),"unavailable":exact(c.unavailable),
                "difference":c.difference.map(exact),"unexplained":c.unexplained.map(exact),
                "classes":c.classes.iter().map(label).collect::<Vec<_>>(),
                "unsupported":c.unsupported.map(label),"threshold":c.threshold.map(label)
            })
        })
        .collect();
    let diagnostics: Vec<_> = report
        .diagnostics
        .iter()
        .map(|d| {
            json!({
                "arc":d.arc,"state":d.state,"class":label(d.class),"miles":exact(d.miles),
                "evidence":d.evidence.map(|id|id.digest().to_string()),
            })
        })
        .collect();
    json!({
        "verdict":label(report.verdict),"arithmetic":{"checked":report.identities,"differences":[]},
        "admitted_narn":report.admitted_narn,"vintage_gap_ms":report.vintage_gap_ms,
        "capture_ms":report.capture.map(UtcMillis::get),"absolute_state_miles":exact(report.absolute_state_miles),
        "excluded":report.excluded,"diagnostics":diagnostics,"cells":cells,
        "scope_evidence":report.bindings.iter().map(|b|b.evidence.digest().to_string()).collect::<Vec<_>>(),
        "units":"miles","residual":"mapped - filed","threshold_percent":5,
        "unavailable_intervals":report.unavailable.iter().map(|(key,range)|json!({
            "arc":label(&key.key),"from_mm":range.from.get(),"to_mm":range.to.get()
        })).collect::<Vec<_>>()
    })
}

fn failed(bad: &r1::Arithmetic) -> Value {
    let differences: Vec<_> = bad
        .differences
        .iter()
        .map(|d| {
            json!({
                "schedule":d.schedule,"area":d.scope,"line":d.line,"column":d.column,
                "filed":d.filed.and_then(Miles::as_whole),"calculated":d.calculated_miles,
            })
        })
        .collect();
    json!({"verdict":"Fail","arithmetic":{"checked":bad.checked,"differences":differences},
        "admitted_narn":false,"cells":null,"failure":"FiledArithmetic"})
}

// Emit the exact observed comparison or the failed arithmetic. Neither
// branch asserts complete Class I coverage or an admitted filing.
fn compare(excerpts: &Excerpts, book: &Layer<FiledLine>, plant: bool) -> Option<Value> {
    let roster = roster(book)?;
    let (lines, nodes) = excerpts.narn().ok()?;
    let arcs = release("SRC-NA-001", &lines);
    let points = release("SRC-NA-002", &nodes);
    let mut times = [
        capture(LINES, &arcs.snapshot.0.to_string())?,
        capture(NODES, &points.snapshot.0.to_string())?,
    ];
    times.sort_unstable();
    let excerpt = Excerpt {
        lines: (&arcs, &lines.table),
        nodes: (&points, &nodes.table),
        capture: times,
        assignments: &[],
    };
    let changed;
    let filing = if plant {
        changed = double_canada(&book.table)?;
        &changed
    } else {
        &book.table
    };
    let request = Request {
        filing,
        roster: &roster,
        allocation: &Allocation::default(),
    };
    let report = match excerpt.compare(&request) {
        Ok(r) => render(&r),
        Err(Fault::FiledArithmetic(bad)) => failed(&bad),
        Err(_) => return None,
    };
    Some(json!({
        "verb":"net.rights","op":"parity","served":true,"admitted":false,
        "support":if plant{"PlantedArithmeticControl"}else{"UnadmittedExcerpt"},
        "label":Report::LABEL,"claim_type":"Parity",
        "filing":book.table.rows.first()?.filing,"filing_snapshot":book.snapshot.0.to_string(),
        "roster_digest":roster.authority.digest().to_string(),
        "source_table":book.table.digest.0.to_string(),"compared_table":filing.digest.0.to_string(),
        "lines":arcs.snapshot.0.to_string(),"nodes":points.snapshot.0.to_string(),
        "arcs":lines.table.rows.len(),"report":report
    }))
}

pub(super) fn serve(input: &Input<'_>) -> Option<Emit> {
    let entry = input.entry();
    let fields = input.fields().as_object()?;
    let op = fields.get("op")?.as_str()?;
    let data = match op {
        "query" if fields.len() == 1 => query::run(),
        "parity" if fields.len() == 2 => {
            let key = fields.get("r1")?.as_str()?;
            if key != INPUT
                && key != DOUBLE
                && serde_json::from_slice::<Value>(ROSTER).ok()?["snapshot"] != key
            {
                return None;
            }
            let (excerpts, book) =
                match Excerpts::load().and_then(|e| e.layer(STB_R1, &StbParser).map(|b| (e, b))) {
                    Ok(pair) => pair,
                    Err(err) => return Some(refuse(entry, Some(op), err.code.raw(), &err.detail)),
                };
            compare(&excerpts, &book, key == DOUBLE)
        }
        _ => return None,
    };
    let Some(data) = data else {
        return Some(refuse(
            entry,
            Some(op),
            543,
            "could not bind the selected Roadbed inputs",
        ));
    };
    let mut result = Emit::ok("frr.net.rights", data);
    result.event = entry.event.clone();
    result.mode = verb_mode(entry);
    Some(result)
}
