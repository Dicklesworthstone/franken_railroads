//! BD-0036. Only a composition holding a resolved release, a reader and a
//! twin cut can serve these requests. Cab does not mint admissions or
//! resolve a date, and never chooses a newer release for a caller.
use frr_core::{ContentHash, lane::LicenceLane};
use frr_ingest::{CommittedSnapshots, narn_set::Coherence};
use frr_net::{
    cache::ProjectionCache,
    geodesy::LengthCheck,
    parity::NarnProjector,
    project::ProjectFault,
    schema::{
        Determinism, Ledger, Level, NetSelection, ProjectionReceipt, ProjectionRequest, ViewMode,
    },
    shards::{PageAudience, PageFault},
    traversal::{Gap, Traversability},
};
use frr_verbs::{Cursor, grammar::Input};
use serde_json::{Value, json};

use crate::{
    out::{Emit, NetworkReceipt},
    table::{refuse, verb_mode},
};

/// Borrow exactly one deployment's authorized inputs. `record` supplies
/// the TwinRecord cut, region and record attributes. The access check on
/// `projector` must be for the same authenticated principal as `audience`.
/// The session owns its key, pinned versions and retention policy.
pub struct Roadbed<'a> {
    pub projector: &'a NarnProjector<'a>,
    pub ledger: &'a Ledger,
    pub record: &'a ProjectionRequest,
    pub snapshots: &'a CommittedSnapshots,
    pub audience: PageAudience<'a>,
    pub cache: &'a mut ProjectionCache,
}

pub(super) fn serve(input: &Input<'_>, reader: Roadbed<'_>) -> Emit {
    let entry = input.entry();
    match read(input, reader) {
        Ok(mut output) => {
            output.event = entry.event.clone();
            output.mode = verb_mode(entry);
            output
        }
        Err(PageFault::StaleContinuation) => {
            refuse(entry, None, 332, "page outside this projection or session")
        }
        Err(PageFault::Project(fault)) => {
            // Do not render internal paths, role names, claim contents or
            // the difference between a missing and a restricted member.
            refuse(
                entry,
                None,
                fault.code().raw(),
                "projection unavailable for this request and grant",
            )
        }
    }
}

fn read(input: &Input<'_>, reader: Roadbed<'_>) -> Result<Emit, PageFault> {
    let unsupported = || ProjectFault::Unsupported("net.project selector");
    let f = input.fields();
    let p = reader.projector;
    let mut req = reader.record.clone();
    if !matches!(req.mode, ViewMode::Record)
        || !matches!(req.selection, NetSelection::AsKnown)
        || req.det != Determinism::D0
        || req.as_of.simulation().is_some()
        || req.lane_ceiling != LicenceLane::Open
        || f.get("lane_ceiling").is_some_and(|v| v != "open")
    {
        return Err(ProjectFault::AccessDenied.into());
    }
    let level = match f["level"].as_str() {
        Some("macro") => Level::Macro,
        Some("meso") | None => Level::Meso,
        _ => return Err(unsupported().into()),
    };
    req.level = level;
    let before = reader.ledger.version();
    let paged = f.get("cursor").is_some() || f.get("limit").is_some();
    let mut next = None;
    let (graph, receipt, mut data) = match (f["mode"].as_str(), f["view"].as_str()) {
        (None, Some("dated-traversal")) if level == Level::Meso && !paged => {
            let valid = p.carrier.valid_at.ok_or(ProjectFault::AccessDenied)?;
            let date = valid.instant.local().date();
            let day = format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day());
            if f["as_of"] != day {
                return Err(ProjectFault::AccessDenied.into());
            }
            req.selection = NetSelection::ValidAt {
                t: valid.instant.clone(),
            };
            req.attrs.0 = NarnProjector::traversal_attributes();
            let view = p.dated(reader.ledger, &req, reader.snapshots)?;
            let turns = states(view.connections().turns.values().copied());
            let spans = states(view.spans().map(|(_, state)| state));
            (
                view.graph().digest(),
                view.receipt().clone(),
                json!({
                    "mode":"record","view":"dated-traversal","as_of":day,"at_ms":view.at().get(),
                    "physical_only":true,"turns":turns,"spans":spans,
                }),
            )
        }
        (Some("narn-parity"), None) if level == Level::Meso && !paged => {
            let lines = p.carrier.lines;
            if f["release"] != lines.snapshot.0.to_string() {
                return Err(ProjectFault::AccessDenied.into());
            }
            req.mode = ViewMode::NarnParity(lines.clone());
            req.selection = NetSelection::SourceRelease(lines.clone());
            let view = p.replay(reader.ledger, &req)?;
            (
                view.graph().digest(),
                view.receipt().clone(),
                json!({
                    "mode":"narn-parity","claim_type":"Parity","release":lines.snapshot.0.to_string(),
                    "feature_root":view.feature_root(),"features":view.features().len(),
                    "feature_bytes":view.features().map(|(_,_,raw)| raw.len()).sum::<usize>(),
                }),
            )
        }
        (Some("record") | None, None)
            if f.get("release").is_none()
                && (f.get("level").is_some() || f.get("mode").is_some()) =>
        {
            let rule = input.entry().verb.paging.ok_or_else(unsupported)?;
            let limit = f["limit"].as_u64().unwrap_or(u64::from(rule.limit_default));
            let mut scan = reader.cache.record_pages(p, reader.ledger, &req)?;
            let mut page = match f["cursor"].as_str() {
                Some(token) => scan.resume(token, &reader.audience)?,
                None => scan.page(None)?,
            };
            let mut shards = Vec::new();
            loop {
                let graph = &page.shard.graph;
                shards.push(json!({"digest":graph.digest(),"links":graph.edges().len(),"anchors":graph.anchors().len()}));
                let Some(position) = page.next else { break };
                if shards.len() as u64 >= limit {
                    next = Some(Cursor::new(
                        position.cursor(&reader.audience).to_bytes().to_vec(),
                    ));
                    break;
                }
                page = scan.page(Some(position))?;
            }
            (
                page.graph_digest,
                page.receipt,
                json!({"mode":"record","shards":shards}),
            )
        }
        _ => return Err(unsupported().into()),
    };
    let after = reader.ledger.version();
    if receipt.twin_version != before
        || after != before
        || receipt.coherence != p.carrier.admitted.coherence
        || receipt.admitted_inputs != p.carrier.admitted.digest()
    {
        return Err(ProjectFault::ReleaseMismatch.into());
    }
    let digest = receipt.digest();
    describe(p, &req, graph, &receipt, digest, &mut data)?;
    let mut output = Emit::ok("frr.net.project", data);
    output.network_read = Some((NetworkReceipt::Projection(digest), before, after));
    output.next_cursor = next;
    Ok(output)
}

fn states(values: impl Iterator<Item = Traversability>) -> Value {
    let (mut usable, mut closed, mut unresolved, mut unverified) = (0_u64, 0_u64, 0_u64, 0_u64);
    for state in values {
        match state {
            Traversability::Traversable => usable += 1,
            Traversability::Unavailable => closed += 1,
            Traversability::Unresolved(gap) => {
                unresolved += 1;
                unverified += u64::from(gap == Gap::UnverifiedJoin);
            }
        }
    }
    json!({"Traversable":usable,"Unavailable":closed,"Unresolved":unresolved,"unverified_join":unverified})
}

/// Return only the two resolved member bindings. Never return the gate's
/// store paths, publisher narratives, licence text or grant object.
pub(super) fn members(p: &NarnProjector<'_>) -> Result<Value, ProjectFault> {
    let admitted = p.carrier.admitted;
    let pin = p.pin.receipt;
    let member = |e: &frr_ingest::narn_set::MemberEvidence| {
        let m = admitted
            .members
            .values()
            .find(|m| m.admission.0.to_string() == e.admission)
            .ok_or(ProjectFault::ReleaseMismatch)?;
        Ok::<_, ProjectFault>(
            json!({"snapshot":e.snapshot,"admission":m.admission.0,"interpretation":m.interpretation.0}),
        )
    };
    Ok(json!({"NarnLines":member(&pin.lines)?,"NarnNodes":member(&pin.nodes)?}))
}

fn describe(
    p: &NarnProjector<'_>,
    req: &ProjectionRequest,
    graph: ContentHash,
    r: &ProjectionReceipt,
    digest: ContentHash,
    data: &mut Value,
) -> Result<(), ProjectFault> {
    let c = &p.carrier;
    let admitted = c.admitted;
    let pin = p.pin.receipt;
    let (level, arcs) = match req.level {
        Level::Macro => ("macro", c.macro_arcs),
        Level::Meso => ("meso", c.arcs),
        Level::Micro => return Err(ProjectFault::Unsupported("level")),
    };
    let mut lengths = LengthCheck::default();
    for arc in arcs
        .iter()
        .filter(|a| req.region.0.split(',').any(|code| code == a.country))
    {
        let length = c
            .geodesic
            .get(&arc.key)
            .ok_or(ProjectFault::MissingLength(arc.key))?;
        lengths.add(*length, arc.length);
    }
    let coverage = &r.coverage;
    let conservation = r.conservation;
    let twin = json!({"seq":r.twin_version.seq,"root":r.twin_version.root});
    data["verb"] = json!("net.project");
    data["served"] = json!(true);
    data["support"] = json!("BoundReleaseSet");
    data["release_set"] = json!(admitted.release_set.0);
    data["members"] = members(p)?;
    data["level"] = json!(level);
    data["region"] = json!(req.region.0);
    data["graph_digest"] = json!(graph);
    data["before"] = twin.clone();
    data["after"] = twin;
    data["coherence"] = json!(match &pin.coherence {
        Coherence::Coherent { .. } => "Coherent",
        Coherence::StructuralOnly => "StructuralOnly",
        Coherence::Mixed { .. } => "Mixed",
    });
    data["projection_receipt"] = json!({
        "digest":digest,"merkle_root":r.merkle_root.to_string(),"request":r.request.to_string(),
        "admitted_inputs":r.admitted_inputs.0,"coherence":r.coherence.0,
        "evidence_cut":r.evidence_cut.digest(),"share_alike":r.taint.share_alike(),
        "publishable_open":r.taint.publishable_open(),
        "counts":{"anchors":r.counts.anchors,"links":r.counts.links,"claims":r.counts.claims,"refused":r.counts.refused},
        "coverage":{
            "source_arc_mm":coverage.source_arc_mm,"covered_mm":coverage.covered_mm,
            "routed_mm":coverage.routed_mm,"overlaps":coverage.overlaps.len(),"uncovered":coverage.uncovered.len(),
            "closed_components":coverage.closed_components,"self_loops":coverage.self_loops,"parallel_pairs":coverage.parallel_pairs,
        },
        "conservation":{"source_mm":conservation.source_mm,"projected_mm":conservation.projected_mm,
            "unexplained_mm":conservation.unexplained_mm,"within_tolerance":conservation.within_tolerance},
    });
    data["length_check"] =
        json!({"arcs":lengths.arcs,"over":lengths.over,"passes":lengths.passes()});
    Ok(())
}
