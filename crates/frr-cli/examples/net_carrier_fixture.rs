//! BD-0036. Isolated test deployment for e2e/net_carrier_build.sh.
//! The fixed StructuralOnly slice has two fixture admissions. It can never
//! select operator data or install a grant in the standalone Cab.
#[path = "../../frr-net/tests/support/admission.rs"]
pub mod admission;
#[path = "../../frr-net/tests/support/replay.rs"]
pub mod cases;
#[path = "net_carrier_fixture/coverage.rs"]
mod coverage;
#[path = "../tests/net_project/filing.rs"]
mod filing;
#[path = "../tests/net_project/ledger.rs"]
mod ledger;
#[path = "../../frr-net/tests/support/narn.rs"]
mod narn_fixture;
#[path = "../tests/net_project/operating.rs"]
mod operating;
#[path = "net_carrier_fixture/rights.rs"]
mod rights;
#[path = "../../frr-net/tests/support/structural.rs"]
mod structural;

use cases::{DAY, T0, hash, release};
use frr_cli::{Context, Roadbed, run_with_roadbed};
use frr_core::{
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    lane::Taint,
    time::{
        CivilDate, CivilInstant, LocalDateTime, LocalTime, LocalTimeEvidence, UtcMillis,
        ZoneRulesId,
    },
};
use frr_ingest::{CommittedSnapshots, narn_replay::NarnMirror, narn_set::Coherence};
use frr_net::{
    admitted::NarnReader,
    cache::ProjectionCache,
    parity::READ_SCOPE,
    project::ValidAtInputs,
    schema::{NetSelection, ViewMode},
    shards::PageAudience,
};
use frr_src::admission::MemberRole;
use serde_json::{Value, json};
use std::{cell::Cell, process::ExitCode};

fn manifest(
    set: &narn_fixture::NarnSet,
    store: &CommittedSnapshots,
    source: NarnReader<'_>,
    grant: &cases::Grant,
) -> Value {
    // The full excerpt includes dangling endpoints. Retain this negative
    // and reject the same geometry from another release under this gate.
    let (full, _) = structural::fixture(&[READ_SCOPE], false);
    assert!(matches!(full.narn.coherence, Coherence::Mixed { .. }));
    let subset = narn_fixture::resolving(narn_fixture::lines_table());
    assert_eq!(subset.digest, set.lines_rows.digest);
    let (foreign, _, _) = cases::test_pair(subset);
    assert!(
        source
            .load(
                &foreign.manifest,
                &foreign.receipt,
                store,
                grant,
                &cases::request(),
                Taint::default()
            )
            .is_err()
    );

    let mut members = json!({});
    for (role, path, snapshot) in [
        (MemberRole::NarnLines, source.lines_path, set.lines.snapshot),
        (MemberRole::NarnNodes, source.nodes_path, set.nodes.snapshot),
    ] {
        let receipt = set
            .gate
            .read_member(path, snapshot, READ_SCOPE, set.manifest.members[&role])
            .unwrap();
        let member = &set.admitted.members[&role];
        assert_eq!(member.admission, receipt.id());
        assert_eq!(member.interpretation, receipt.interpretation());
        assert_eq!(member.snapshot, Some(snapshot));
        members[format!("{role:?}")] = json!({
            "admission":receipt.id().0, "interpretation":receipt.interpretation().0,
            "snapshot":snapshot.0.to_string(),
        });
    }
    let (mirror, rows) = NarnMirror::read_with_table(store, set.lines.snapshot).unwrap();
    assert_eq!(rows.digest, set.lines_rows.digest);
    let lengths = rows
        .rows
        .iter()
        .map(|a| (a.arc, a.length_mm.unwrap()))
        .collect::<Vec<_>>();
    let carrier = &set.narn.carrier;
    let head = ledger::on_join(set).version();
    json!({
        "fixture":true, "release_set":set.manifest.id().0, "members":members,
        "coherence":set.manifest.coherence.0,"verdict":set.receipt.coherence,
        "admitted_inputs":set.admitted.digest().0,"version":{"seq":head.seq,"root":head.root},
        "feature_root":mirror.digest(),"feature_bytes":mirror.features().map(|(_, raw)|raw.len()).sum::<usize>(),
        "lengths":lengths,"footprints":carrier.footprints(&set.narn.arcs),
        "links":carrier.links.len(),"census":{
            "closed_components":carrier.census.closed_total(),
            "self_loops":carrier.census.self_loop_total(),
            "parallel_pairs":carrier.census.parallel_total(),
        },
    })
}

fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let case = std::env::var("FRR_NET_CARRIER_CASE").unwrap_or_default();
    if let Some(scenario) = case.strip_prefix("rights-") {
        return rights::serve(&args, scenario);
    }
    let countries = matches!(case.as_str(), "coverage" | "mx-omission");
    let scopes: &[&str] = if countries {
        &[READ_SCOPE, frr_net::coverage::READ_SCOPE]
    } else {
        &[READ_SCOPE]
    };
    let (set, store) = structural::structural_for(scopes);
    let grant = cases::Grant(Cell::new(true));
    let source = NarnReader {
        gate: &set.gate,
        lines_path: "open/narn/lines",
        nodes_path: "open/narn/nodes",
    };
    let record = cases::request();
    let mut selection = record.clone();
    if countries || args.windows(2).any(|w| w == ["--mode", "narn-parity"]) {
        selection.mode = ViewMode::NarnParity(set.lines.clone());
        selection.selection = NetSelection::SourceRelease(set.lines.clone());
    }
    let loaded = source
        .load(
            &set.manifest,
            &set.receipt,
            &store,
            &grant,
            &selection,
            Taint::default(),
        )
        .unwrap();
    if args.is_empty() && !countries {
        println!("{}", manifest(&set, &store, source, &grant));
        return ExitCode::SUCCESS;
    }
    let prior = cases::pinned(&set, &grant);
    let mut projector = loaded.projector(
        source,
        &grant,
        prior.carrier.cut,
        prior.carrier.staleness.clone(),
    );
    if countries {
        return coverage::serve(&args, projector, case == "mx-omission");
    }
    let evidence = frr_claim::FixtureEvidence::new();
    let instant = CivilInstant::new(
        LocalDateTime::new(
            CivilDate::new(2026, 1, 2).unwrap(),
            LocalTime::new(0, 0, 0, 0).unwrap(),
        ),
        ZoneRulesId::new("Etc/UTC").unwrap(),
        hash(b"tzdata-2026a"),
        LocalTimeEvidence::None,
    );
    let (book, instruments) = match case.as_str() {
        "charted" => ledger::charted(&set),
        "no-claim" => (cases::prior(), Default::default()),
        _ => (ledger::on_join(&set), Default::default()),
    };
    let validity = frr_net::valid_time::Evidence {
        instruments: &instruments,
        lags: &std::collections::BTreeMap::new(),
    };
    projector.carrier.valid_at = Some(ValidAtInputs {
        instant: &instant,
        at: UtcMillis::new(T0 + DAY),
        evidence: &evidence,
        validity,
    });
    match case.as_str() {
        "" | "warm" | "charted" | "no-claim" => {}
        "share-alike" => {
            // The service loaded Open inputs. At use, the caller has also
            // read ShareAlike material. Cab must enforce the current taint.
            projector.carrier.carrier_taint =
                Taint::new(Default::default(), true, Default::default());
        }
        _ => panic!("unknown test principal or cache setting"),
    }
    let ctx = Context::from_process();
    let invoke = |cache: &mut ProjectionCache| {
        run_with_roadbed(
            &args,
            &ctx,
            Roadbed {
                projector: &projector,
                ledger: &book,
                record: &record,
                snapshots: &store,
                audience: PageAudience {
                    principal: PrincipalRef {
                        id: PrincipalId::new(4),
                        kind: PrincipalKind::Human,
                        registry_head: hash(b"test roster"),
                    },
                    key: &[23; 32],
                },
                cache,
            },
        )
    };
    let mut cache = ProjectionCache::default();
    let cold = invoke(&mut cache);
    if case == "warm" {
        assert_eq!(cold.exit, 0);
        assert!(cache.record(&projector, &book, &record).unwrap().warm);
        assert!(
            cache
                .record_page(&projector, &book, &record, None)
                .unwrap()
                .reused
        );
        let warm = invoke(&mut cache);
        assert_eq!(cold, warm);
        warm.deliver().into()
    } else {
        cold.deliver().into()
    }
}
