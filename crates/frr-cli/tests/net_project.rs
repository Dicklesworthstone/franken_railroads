//! BD-0036 Cab to Roadbed. Fixture admissions only. Compare actual
//! authorizations, receipt IDs and member readings with the typed projection.
use serde_json::Value;

#[test]
fn argv_never_supplies_release_authority() {
    for flags in [
        &[
            "--mode",
            "record",
            "--lane-ceiling",
            "open",
            "--level",
            "meso",
        ][..],
        &["--view", "dated-traversal", "--as-of", "2026-01-02"],
        &["--level", "macro", "--cursor", "abc", "--limit", "1"],
    ] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_frr"))
            .args(["--robot", "net", "project"])
            .args(flags)
            .output()
            .unwrap();
        eprint!("{}", String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success(), "{out:?}");
        let env: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(env["event"], "frr.net.project/1");
        assert_eq!(env["data"]["served"], false, "{flags:?} {env}");
        assert_eq!(env["reality"], "no-claim");
        assert!(env.get("read_scope").is_none());
        assert!(env["artifact_digest"].is_null() && env["data"]["projection_receipt"].is_null());
        for field in ["anchor_before", "anchor_after", "receipt_refs"] {
            assert!(env.get(field).is_none(), "unbound read issued {field}");
        }
    }
    eprintln!("unbound Cab cannot serve record, dated or paged results on argv authority");
}

#[cfg(feature = "firewall-fixture")]
#[path = "../../frr-net/tests/support/admission.rs"]
pub mod admission;
#[cfg(feature = "firewall-fixture")]
#[path = "../../frr-net/tests/support/replay.rs"]
pub mod cases;
#[cfg(feature = "firewall-fixture")]
#[path = "../../frr-net/tests/support/narn.rs"]
mod narn_fixture;
#[cfg(feature = "firewall-fixture")]
#[path = "../../frr-net/tests/support/structural.rs"]
mod structural;
#[cfg(feature = "firewall-fixture")]
use cases::{DAY, T0, hash, release};

#[cfg(feature = "firewall-fixture")]
#[path = "net_project/coverage.rs"]
mod coverage;

#[cfg(feature = "firewall-fixture")]
#[path = "net_project/ledger.rs"]
mod ledger;

#[cfg(feature = "firewall-fixture")]
#[path = "net_project/promoted.rs"]
mod promoted;

#[cfg(feature = "firewall-fixture")]
#[path = "net_project/filing.rs"]
mod filing;

#[cfg(feature = "firewall-fixture")]
#[path = "net_project/operating.rs"]
mod operating;

#[cfg(feature = "firewall-fixture")]
#[path = "net_project/rights.rs"]
mod rights;

#[cfg(feature = "firewall-fixture")]
#[path = "net_project/service.rs"]
mod service;

#[cfg(feature = "firewall-fixture")]
mod bound {
    use super::{Value, cases, hash, narn_fixture, structural};
    use cases::{Grant, pinned, prior, request};
    use frr_cli::{Context, Roadbed, run_with_roadbed};
    use frr_core::{
        ids::{PrincipalId, PrincipalKind, PrincipalRef},
        lane::Taint,
        time::{
            CivilDate, CivilInstant, LocalDateTime, LocalTime, LocalTimeEvidence, UtcMillis,
            ZoneRulesId,
        },
    };
    use frr_ingest::CommittedSnapshots;
    use frr_net::{
        cache::ProjectionCache,
        parity::{NarnProjector, READ_SCOPE},
        project::ValidAtInputs,
        schema::{Ledger, Level, NetSelection, ProjectionRequest, ViewMode},
        shards::PageAudience,
    };
    use serde_json::json;
    use std::cell::Cell;

    fn audience() -> PageAudience<'static> {
        PageAudience {
            principal: PrincipalRef {
                id: PrincipalId::new(4),
                kind: PrincipalKind::Human,
                registry_head: hash(b"test roster"),
            },
            key: &[23; 32],
        }
    }

    pub(super) struct Cab<'a> {
        pub(super) p: NarnProjector<'a>,
        book: Ledger,
        req: ProjectionRequest,
        snapshots: CommittedSnapshots,
        cache: ProjectionCache,
    }

    impl<'a> Cab<'a> {
        pub(super) fn new(p: NarnProjector<'a>, snapshots: CommittedSnapshots) -> Self {
            Self {
                p,
                book: prior(),
                req: request(),
                snapshots,
                cache: ProjectionCache::default(),
            }
        }
        fn dispatch(&mut self, words: &[&str]) -> (u8, Value) {
            let ctx = Context {
                cwd: std::env::current_dir().unwrap(),
                state_home: None,
                stdout_tty: false,
                frr_robot: None,
            };
            let argv = words.iter().map(|s| s.to_string()).collect::<Vec<_>>();
            let result = run_with_roadbed(
                &argv,
                &ctx,
                Roadbed {
                    projector: &self.p,
                    ledger: &self.book,
                    record: &self.req,
                    snapshots: &self.snapshots,
                    audience: audience(),
                    cache: &mut self.cache,
                },
            );
            assert_eq!(result.stdout.lines().count(), 1);
            assert!(!result.stdout.contains("store/staging"));
            assert!(!result.stderr.contains("store/staging"));
            let env: Value = serde_json::from_str(&result.stdout).unwrap();
            assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
            (result.exit, env)
        }
        fn run(&mut self, words: &[&str], code: u16) -> Value {
            let (exit, env) = self.dispatch(words);
            assert_eq!(env["reality"], "no-claim", "{words:?} {env}");
            assert_eq!(env["read_scope"], "record", "{words:?} {env}");
            if code == 0 {
                assert_eq!(exit, 0, "{words:?} {env}");
                assert_eq!(env["data"]["served"], true);
                assert_eq!(env["data"]["support"], "BoundReleaseSet");
                assert_eq!(env["event"], "frr.net.project/1");
                assert_eq!(
                    env["artifact_digest"],
                    format!(
                        "blake3:{}",
                        env["data"]["projection_receipt"]["digest"]
                            .as_str()
                            .unwrap()
                    )
                );
                let version = self.book.version();
                let anchor = format!("{}:{}", version.seq, version.root);
                assert_eq!(env["anchor_before"], anchor);
                assert_eq!(env["anchor_after"], anchor);
                assert_eq!(env["receipt_refs"], json!([env["artifact_digest"]]));
            } else {
                assert_eq!(
                    env["refusal"]["code"],
                    format!("RC-{code}"),
                    "{words:?} {env}"
                );
                assert_eq!(exit, if (300..400).contains(&code) { 7 } else { 3 });
                assert!(env["artifact_digest"].is_null() && env["page"]["next_cursor"].is_null());
                for field in ["anchor_before", "anchor_after", "receipt_refs"] {
                    assert!(
                        env.get(field).is_none(),
                        "refused projection disclosed {field}"
                    );
                }
                for field in [
                    "projection_receipt",
                    "release_set",
                    "members",
                    "graph_digest",
                    "feature_root",
                    "shards",
                    "turns",
                ] {
                    assert!(env["data"][field].is_null());
                }
            }
            env
        }
        pub(super) fn project(&mut self, flags: &[&str], code: u16) -> Value {
            self.run(&[&["net", "project"][..], flags].concat(), code)
        }
    }

    pub(super) const RECORD: &[&str] = &[
        "--level",
        "meso",
        "--mode",
        "record",
        "--lane-ceiling",
        "open",
    ];

    #[test]
    fn same_cut_receipt_on_cold_warm_and_every_shard_then_revoke() {
        let (set, store) = structural::structural_for(&[READ_SCOPE]);
        let grant = Grant(Cell::new(true));
        let source = frr_net::admitted::NarnReader {
            gate: &set.gate,
            lines_path: "open/narn/lines",
            nodes_path: "open/narn/nodes",
        };
        let loaded = source
            .load(
                &set.manifest,
                &set.receipt,
                &store,
                &grant,
                &request(),
                Taint::default(),
            )
            .unwrap();
        let prior = pinned(&set, &grant);
        let projector = loaded.projector(
            source,
            &grant,
            prior.carrier.cut,
            prior.carrier.staleness.clone(),
        );
        let mut cab = Cab::new(projector, store);
        let head = cab.book.version();
        let expected = prior.record(&cab.book, &cab.req).unwrap();
        let cold = cab.project(RECORD, 0);
        let data = &cold["data"];
        assert_eq!(data["before"], json!({"seq":head.seq,"root":head.root}));
        assert_eq!(data["after"], data["before"]);
        assert_eq!(data["coherence"], "StructuralOnly");
        assert_eq!(data["release_set"], json!(set.manifest.id().0));
        let r = &data["projection_receipt"];
        assert_eq!(r["digest"], json!(expected.receipt.digest()));
        assert_eq!(r["coherence"], json!(set.manifest.coherence.0));
        assert_eq!(r["admitted_inputs"], json!(set.admitted.digest().0));
        assert_eq!(data["graph_digest"], json!(expected.graph.digest()));
        for (role, member) in &set.admitted.members {
            let row = &data["members"][format!("{role:?}")];
            assert_eq!(row["admission"], json!(member.admission.0));
            assert_eq!(row["interpretation"], json!(member.interpretation.0));
            assert_eq!(row["snapshot"], member.snapshot.unwrap().0.to_string());
        }
        assert_eq!(data["length_check"]["arcs"], 18);
        let counts = &r["coverage"];
        assert_eq!(counts["source_arc_mm"], counts["covered_mm"]);
        assert_eq!(counts["covered_mm"], expected.receipt.coverage.covered_mm);
        assert_eq!(
            counts["closed_components"],
            expected.receipt.coverage.closed_components
        );
        assert_eq!(counts["self_loops"], expected.receipt.coverage.self_loops);
        assert_eq!(
            counts["parallel_pairs"],
            expected.receipt.coverage.parallel_pairs
        );
        assert_eq!(data["length_check"]["passes"], true);
        assert_eq!(r["conservation"]["within_tolerance"], true);
        assert_eq!(cab.project(RECORD, 0), cold);
        let first = cab.project(&["--level", "meso", "--limit", "1"], 0);
        let cursor = first["page"]["next_cursor"].as_str().unwrap();
        let resume = ["--level", "meso", "--cursor", cursor, "--limit", "1"];
        let mut page = first.clone();
        let mut ordered = vec![];
        let mut edges = 0;
        loop {
            assert_eq!(page["data"]["projection_receipt"], *r);
            assert_eq!(page["data"]["graph_digest"], data["graph_digest"]);
            let one = page["data"]["shards"].as_array().unwrap();
            assert_eq!(one.len(), 1);
            ordered.push(one[0].clone());
            edges += one[0]["links"].as_u64().unwrap();
            let Some(next) = page["page"]["next_cursor"].as_str() else {
                break;
            };
            assert!(ordered.len() < 256);
            page = cab.project(&["--level", "meso", "--limit", "1", "--cursor", next], 0);
        }
        assert_eq!(edges, expected.receipt.counts.links);
        assert_eq!(json!(ordered), data["shards"]);
        assert_eq!(cab.book.version(), head);
        let mut macro_req = cab.req.clone();
        macro_req.level = Level::Macro;
        let broad = cab.p.record(&cab.book, &macro_req).unwrap();
        let view = cab.project(&["--level", "macro"], 0);
        assert_eq!(
            view["data"]["projection_receipt"]["digest"],
            json!(broad.receipt.digest())
        );
        cab.project(&["--level", "macro", "--cursor", cursor], 332);
        cab.project(&["--level", "meso", "--cursor", "bad"], 332);
        grant.0.set(false);
        cab.project(&resume, 302);
        cab.project(RECORD, 302);
        grant.0.set(true);
        cab.p.pin.nodes_path = "store/staging/nodes";
        cab.project(&resume, 306);
        cab.project(RECORD, 306);
        cab.p.pin.nodes_path = "open/narn/nodes";
        cab.p.carrier.carrier_taint = Taint::new(Default::default(), true, Default::default());
        cab.project(&["--level", "meso", "--lane-ceiling", "open"], 330);
        cab.project(&resume, 330);
        eprintln!(
            "test-only record {} shards, {edges} links, exact receipts, member, lane and principal rechecked",
            ordered.len()
        );
    }

    #[test]
    fn rejected_verb_cannot_inherit_authority_or_mislabel_a_source_read() {
        let (set, _) = structural::fixture(&[READ_SCOPE], false);
        let grant = Grant(Cell::new(true));
        let mut cab = Cab::new(pinned(&set, &grant), CommittedSnapshots::default());
        let denied = cab.run(&["net", "coverage", "--countries", "US,CA,MX"], 302);
        assert_eq!(denied["event"], "frr.net.coverage/1");
        assert!(denied["data"]["rows"].is_null());
        let (exit, source) =
            cab.dispatch(&["src", "compare", "--freeze-frame", "week0-bnsf-2026-11-18"]);
        assert_eq!(exit, 7, "{source}");
        assert_eq!(source["event"], "frr.src.compare/1");
        assert_eq!(source["refusal"]["code"], "RC-302");
        assert_eq!(source["reality"], "no-claim");
        assert!(source.get("read_scope").is_none() && source["data"]["served"].is_null());
        assert!(source["artifact_digest"].is_null() && source["data"]["frame"].is_null());
        eprintln!("bound record scope restricted to network reads, no cross-verb fallback");
    }

    #[test]
    fn parity_requires_exact_mirror_and_use_and_never_falls_back() {
        let (set, mirror) = structural::fixture(&[READ_SCOPE], false);
        let grant = Grant(Cell::new(true));
        let mut p = pinned(&set, &grant);
        p.mirror = Some(&mirror);
        let mut cab = Cab::new(p, CommittedSnapshots::default());
        let mut req = cab.req.clone();
        req.mode = ViewMode::NarnParity(set.lines.clone());
        req.selection = NetSelection::SourceRelease(set.lines.clone());
        let expected = cab.p.replay(&cab.book, &req).unwrap();
        let digest = expected.receipt().digest();
        let graph = expected.graph().digest();
        let release = set.lines.snapshot.0.to_string();
        let args = ["--mode", "narn-parity", "--release", &release];
        let env = cab.project(&args, 0);
        assert_eq!(env["claim_type"], "Parity");
        let data = &env["data"];
        assert_eq!(data["projection_receipt"]["digest"], json!(digest));
        assert_eq!(data["graph_digest"], json!(graph));
        assert_eq!(data["coherence"], "Mixed");
        assert_eq!(data["feature_root"], json!(mirror.digest()));
        assert_eq!(data["features"], 20);
        assert_eq!(
            data["feature_bytes"],
            mirror.features().map(|(_, b)| b.len()).sum::<usize>()
        );
        cab.project(&["--mode", "narn-parity", "--release", "latest"], 302);
        cab.project(
            &[
                "--mode",
                "narn-parity",
                "--release",
                &release,
                "--limit",
                "1",
            ],
            620,
        );
        cab.project(
            &[
                "--level",
                "meso",
                "--mode",
                "record",
                "--release",
                "fixture:lic2-meso-v1",
            ],
            620,
        );
        cab.project(&["--level", "meso", "--lane-ceiling", "private"], 302);
        cab.run(&["net", "coverage", "--countries", "US"], 302);
        grant.0.set(false);
        cab.project(&args, 302);
        grant.0.set(true);
        cab.p.mirror = None;
        cab.project(&args, 250);
        let (other, _, _) = cases::test_pair(narn_fixture::resolving(narn_fixture::lines_table()));
        Cab::new(pinned(&other, &grant), CommittedSnapshots::default()).project(RECORD, 306);
        eprintln!(
            "fixture mirror {} bound to 20 features, receipt {digest}, Mixed retained",
            mirror.digest()
        );
    }

    #[test]
    fn structural_joins_remain_unresolved_at_the_pinned_civil_instant() {
        let (set, store) = structural::structural_for(&[READ_SCOPE]);
        let grant = Grant(Cell::new(true));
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
        let at = UtcMillis::new(cases::T0 + cases::DAY);
        let (charted_book, instruments) = super::ledger::charted(&set);
        let absent = std::collections::BTreeMap::new();
        let validity = frr_net::valid_time::Evidence {
            instruments: &instruments,
            lags: &std::collections::BTreeMap::new(),
        };
        let mut p = pinned(&set, &grant);
        p.carrier.valid_at = Some(ValidAtInputs {
            instant: &instant,
            at,
            evidence: &evidence,
            validity,
        });
        let mut cab = Cab::new(p, store);
        let mut req = cab.req.clone();
        req.attrs.0 = NarnProjector::traversal_attributes();
        req.selection = NetSelection::ValidAt { t: instant.clone() };
        let expected = cab.p.dated(&cab.book, &req, &cab.snapshots).unwrap();
        let args = ["--view", "dated-traversal", "--as-of", "2026-01-02"];
        let env = cab.project(&args, 0);
        let data = &env["data"];
        assert_eq!(data["at_ms"], at.get());
        assert_eq!(data["coherence"], "StructuralOnly");
        assert_eq!(
            data["projection_receipt"]["digest"],
            json!(expected.receipt().digest())
        );
        assert_eq!(
            data["turns"]["Unresolved"],
            expected.connections().turns.len()
        );
        assert!(!expected.connections().turns.is_empty());
        assert_eq!(data["turns"]["Traversable"], 0);
        assert_eq!(data["spans"]["Unresolved"], expected.spans().len());
        assert_eq!(data["spans"]["Traversable"], 0);
        assert_eq!(data["projection_receipt"]["coverage"]["routed_mm"], 0);
        assert_eq!(data["turns"]["unverified_join"], 0);
        cab.book = super::ledger::on_join(&set);
        let on_join = cab.project(&args, 0);
        let observed = &on_join["data"];
        assert_eq!(observed["coherence"], "StructuralOnly");
        assert_eq!(
            observed["turns"]["Unresolved"],
            expected.connections().turns.len()
        );
        assert_eq!(observed["turns"]["unverified_join"], 1);
        assert_eq!(observed["turns"]["Traversable"], 0);
        assert_eq!(observed["projection_receipt"]["coverage"]["routed_mm"], 0);
        assert_ne!(observed["before"], data["before"]);
        cab.book = charted_book;
        let charted = cab.project(&args, 0);
        let turns = &charted["data"]["turns"];
        assert_eq!(turns["Traversable"], 1);
        assert_eq!(turns["unverified_join"], 0);
        assert_eq!(turns["Unresolved"], expected.connections().turns.len() - 1);
        assert_eq!(
            charted["data"]["projection_receipt"]["coverage"]["routed_mm"],
            0
        );
        cab.p
            .carrier
            .valid_at
            .as_mut()
            .unwrap()
            .validity
            .instruments = &absent;
        let missing = cab.project(&args, 250);
        assert!(missing["data"]["turns"].is_null());
        assert!(missing["data"]["projection_receipt"].is_null());
        grant.0.set(false);
        cab.project(&args, 302);
        grant.0.set(true);
        cab.p.carrier.valid_at.as_mut().unwrap().validity = validity;
        assert_eq!(
            cab.project(&args, 0)["artifact_digest"],
            charted["artifact_digest"]
        );
        cab.project(&["--view", "dated-traversal", "--as-of", "2026-01-03"], 302);
        grant.0.set(false);
        cab.project(&args, 302);
        eprintln!(
            "test-only dated turns {}, spans {}, no inferred traversal",
            data["turns"], data["spans"]
        );
    }
}
