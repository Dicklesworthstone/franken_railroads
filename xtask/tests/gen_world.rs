//! BD-0328. Exercise the dispatched tools, including their failure reports.
use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};
use syn::visit::Visit;

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");
const IMPORT_RULE: &str = "ban/generated-topology-imports";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

fn fresh(label: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let root = repo();
    let staging = root
        .ancestors()
        .find(|p| p.ends_with(".release-staging"))
        .map(Path::to_owned)
        .unwrap_or_else(|| root.parent().unwrap().join(".release-staging"));
    fs::create_dir_all(&staging).unwrap();
    let dir = staging.join(format!(
        "frr-bd0328-{label}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    dir
}

fn run(command: &mut Command, expected: i32) -> Output {
    let out = command.output().unwrap();
    eprintln!(
        "{command:?} -> {:?} {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.status.code(),
        Some(expected),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    out
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn command(dir: &Path, card: &str, name: &str) -> Command {
    let mut cmd = Command::new(XTASK);
    cmd.current_dir(dir)
        .args(["gen-world", "--card", card, "--report", name]);
    cmd
}

#[test]
fn registered_families_check_the_selected_checkout() {
    use xtask::registry::{self, Options};
    const GENERATED: &str = "registries/generated_topology.toml";
    const MOVEMENT: &str = "registries/movement_truth.toml";
    const FRESH: &str = "fixtures/shortline/tyc5/fresh-counts.toml";
    const STALE: &str = "fixtures/shortline/tyc5/stale-batch.toml";
    const INDEX: &str = "registries/generated_topology_fingerprints.bin";
    const PROFILE: &str = "crates/frr-gen/cards/profile-sl1-v1.toml";
    const YARD: &str = "fixtures/yard/fx-flat-1.toml";

    let dir = fresh("family-registries");
    for path in [GENERATED, MOVEMENT, FRESH, STALE, INDEX, PROFILE, YARD] {
        let dest = dir.join(path);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(repo().join(path), dest).unwrap();
    }
    // Keep the actual two registrations. A handcrafted schema here could
    // let the test pass while the main registry still skipped these files.
    let mut schemas: toml::Table =
        toml::from_str(&fs::read_to_string(repo().join(registry::LIST)).unwrap()).unwrap();
    let entries = schemas.get_mut("registry").unwrap().as_array_mut().unwrap();
    entries.retain(|entry| {
        matches!(
            entry["name"].as_str(),
            Some("generated-topology" | "movement-truth")
        )
    });
    assert_eq!(entries.len(), 2);
    fs::write(dir.join(registry::LIST), toml::to_string(&schemas).unwrap()).unwrap();

    let check = || {
        registry::run(&Options {
            repo: dir.clone(),
            target: "registries".into(),
        })
        .unwrap()
    };
    let baseline = check();
    assert_eq!(baseline.exit(), 0, "{:?}", baseline.violations);
    assert_eq!(
        baseline.files[GENERATED],
        ("generated-topology".to_owned(), 2)
    );
    assert_eq!(baseline.files[MOVEMENT], ("movement-truth".to_owned(), 2));
    let rejects = |path: &str, reason: &str| {
        let report = check();
        assert_eq!(report.exit(), 3, "{path}: {reason}");
        assert_eq!(report.violations.len(), 1, "{:?}", report.violations);
        let v = &report.violations[0];
        assert_eq!(v.rule, "registry/schema");
        assert_eq!(v.path, path);
        assert!(v.detail.contains(reason), "{reason}: {v:?}");
        assert_eq!(report.files[path].1, 0);
        eprintln!("detected {path}: {}", v.detail);
    };
    for (file, old, new, path, reason) in [
        (
            GENERATED,
            "customers = 3",
            "customers = 4",
            GENERATED,
            "physical card",
        ),
        (
            GENERATED,
            "attempts = 4",
            "attempts = 0",
            GENERATED,
            "bad generated family inputs",
        ),
        (
            MOVEMENT,
            "fresh-counts.toml",
            "stale-batch.toml",
            MOVEMENT,
            "case binding",
        ),
        (FRESH, "240000", "240001", MOVEMENT, "case binding"),
        (PROFILE, "\n", "\n# stale profile\n", GENERATED, "RC-540"),
        (
            YARD,
            "\n",
            "\n# stale yard\n",
            GENERATED,
            "RC-540: card binding mismatch for fx-flat-1",
        ),
    ] {
        let dest = dir.join(file);
        let original = fs::read_to_string(&dest).unwrap();
        let changed = original.replacen(old, new, 1);
        assert_ne!(original, changed);
        fs::write(&dest, changed).unwrap();
        rejects(path, reason);
        fs::write(&dest, original).unwrap();
    }
    let mut bytes = fs::read(dir.join(INDEX)).unwrap();
    bytes[0] ^= 1;
    fs::write(dir.join(INDEX), bytes).unwrap();
    rejects(GENERATED, "exclusion index");
    fs::copy(repo().join(INDEX), dir.join(INDEX)).unwrap();

    // A forged stale batch with its own matching digest must still
    // disagree with the real crossing counts when replayed.
    let original = fs::read_to_string(dir.join(STALE)).unwrap();
    let changed = original.replace("[1, 1]", "[7, 2]");
    assert_ne!(original, changed);
    let digest = |s: &str| frr_core::Digest::hash(s.as_bytes()).to_string();
    let before = fs::read_to_string(dir.join(MOVEMENT)).unwrap();
    let after = before.replace(&digest(&original), &digest(&changed));
    assert_ne!(before, after);
    fs::write(dir.join(STALE), changed).unwrap();
    fs::write(dir.join(MOVEMENT), after).unwrap();
    rejects(MOVEMENT, "starts disagree");
}

#[test]
fn discovery_seeds_stay_out_of_gen_world_reports() {
    use std::process::Stdio;
    let dir = fresh("discovery");
    let build = |name: &str, material: &[u8]| {
        let mut child = command(&dir, "shortline-mini/v1", name)
            .args(["--family-rotation", "7"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(material).unwrap();
        child.wait_with_output().unwrap()
    };
    let sample = b"test-material-for-discovery-only";
    assert_eq!(sample.len(), 32);
    for bad in [&sample[..31], &[1_u8; 33][..]] {
        let out = build("bad.json", bad);
        assert!(!out.status.success());
        assert!(!dir.join("bad.json").exists());
        assert!(String::from_utf8_lossy(&out.stderr).contains("32 raw bytes"));
    }
    let mut commitments = Vec::new();
    for (name, material) in [
        ("one.json", sample),
        ("same.json", sample),
        ("other.json", &[29; 32]),
    ] {
        let out = build(name, material);
        assert!(
            out.status.success(),
            "discovery generation failed: {}",
            out.status
        );
        let path = dir.join(name);
        let report = read(&path);
        for channel in [&fs::read(path).unwrap(), &out.stdout, &out.stderr] {
            assert!(!channel.windows(32).any(|s| s == material));
            let text = String::from_utf8_lossy(channel);
            assert!(!text.contains("hyperprior") && !text.contains("lambda0"));
        }
        assert_eq!(report["seed"], 42);
        assert_eq!(report["use_case"], "discovery");
        assert_eq!(report["yard_digest"], report["shortline_yard_digest"]);
        assert_eq!(report["hazard_digest"].as_str().unwrap().len(), 64);
        assert_eq!(report["hazard_digest"], report["shortline_hazard_digest"]);
        assert_eq!(report["mini"]["horizon_ms"], 604_800_000);
        assert_eq!(report["mini"]["hazmat_car_mm"], 0);
        assert!(!report.to_string().contains("loaded_car_mm"));
        assert_eq!(report["claims"], serde_json::json!([]));
        commitments.push(report["world_commitment"].clone());
    }
    assert!(commitments[0] == commitments[1] && commitments[1] != commitments[2]);
    eprintln!("Private input width, repeatability, changed seal and public projection checked");
}

#[test]
fn clean_checkout_builds() {
    let dir = fresh("clean");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
    let mut reports = Vec::new();
    for (name, card) in [
        ("mini.json", "shortline-mini/v1"),
        ("shortline.json", "shortline/v1"),
    ] {
        let mut cmd = command(&dir, card, name);
        run(&mut cmd, 0);
        let path = dir.join(name);
        let v = read(&path);
        assert_eq!(v["card"], format!("gen:{card}"));
        assert_eq!(v["reality"], "synthetic");
        assert_eq!(v["built"], true);
        assert_eq!(v["lineage"]["kind"], "Generated");
        assert!(v["claims"].as_array().unwrap().is_empty());
        assert!(v.get("refusal").is_none());
        assert_eq!(v["table_digests"].as_object().unwrap().len(), 19);
        assert_eq!(v["table_digests"]["yard"], v["yard_digest"]);
        assert_eq!(v["world_commitment"].as_str().unwrap().len(), 64);
        assert_eq!(
            v["failed_generation_count"],
            v["failures"].as_array().unwrap().len()
        );
        eprintln!("{card} commitment {}", v["world_commitment"]);
        // A second run cannot replace a historical report.
        run(cmd.args(["--seed", "17"]), 1);
        assert_eq!(read(&path), v);
        reports.push(v);
    }
    assert!(reports[0].get("shortline").is_none());
    let mini = &reports[0];
    assert!(mini.get("hazard_digest").is_none());
    assert!(mini.get("shortline_hazard_digest").is_none());
    assert_eq!(mini["mini"]["rfq_days"], serde_json::json!([1, 4]));
    assert_eq!(mini["mini"]["crew_leaves"], 128);
    assert_eq!(mini["mini"]["return_jobs"], 7);
    assert_eq!(mini["mini"]["witnessed_orders"], 6);
    assert_eq!(mini["mini"]["trajectory_upper_bound"], 8_388_608);
    let full = &reports[1];
    assert_eq!(full["shortline"]["customers"], 12);
    assert_eq!(full["shortline"]["blocks"], 2);
    assert_eq!(full["shortline"]["assigned_tracks"], 4);
    assert_eq!(full["shortline"]["declared_histories"], 1);
    assert_eq!(full["shortline"]["assigned_engines"], 1);
    assert_eq!(full["shortline"]["maintained_tracks"], 1);
    assert_eq!(full["shortline"]["priced_orders"], 12);
    assert_eq!(full["shortline"]["loaded_cars"], 12);
    assert_eq!(full["shortline"]["checked_trips"], 12);
    assert_eq!(full["shortline"]["admitted_routes"], 13);
    assert_eq!(full["shortline"]["witnessed_spots"], 12);
    assert_eq!(full["shortline"]["released_pulls"], 1);
    assert_eq!(full["shortline"]["confirmed_receipts"], 1);
    assert_eq!(full["shortline"]["billed_deliveries"], 12);
    assert_eq!(full["shortline"]["management_closes"], 2);
    for field in ["world_card_digest", "fx_path_digest"] {
        assert_eq!(full[field].as_str().unwrap().len(), 64);
    }
    assert_eq!(reports[0]["yard_digest"], reports[1]["yard_digest"]);
    assert_eq!(
        reports[0]["lineage"]["grammar"],
        reports[1]["lineage"]["grammar"]
    );
    assert_ne!(
        reports[0]["lineage"]["parameters"],
        reports[1]["lineage"]["parameters"]
    );
    assert_ne!(
        reports[0]["world_commitment"],
        reports[1]["world_commitment"]
    );
    run(&mut command(&dir, "gen:missing/v1", "bad.json"), 1);
    run(
        command(&dir, "shortline/v1", "bad.json").args(["--seed", "3", "--seed", "7"]),
        2,
    );
    assert!(!dir.join("bad.json").exists());
}

fn copy_rs(src: &Path, dst: &Path) {
    fs::create_dir(dst).unwrap();
    for e in fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let path = e.path();
        let to = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_rs(&path, &to);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            fs::copy(path, to).unwrap();
        }
    }
}

#[test]
fn planted_adapter_import_fails() {
    let src = repo().join("crates/frr-gen");
    for (name, edge) in [
        ("clean", None),
        ("ingest", Some("frr-ingest")),
        ("roadbed", Some("frr-net")),
    ] {
        let dir = fresh(name);
        fs::copy(src.join("Cargo.toml"), dir.join("Cargo.toml")).unwrap();
        copy_rs(&src.join("src"), &dir.join("src"));
        if let Some(target) = edge {
            let mut f = fs::OpenOptions::new()
                .append(true)
                .open(dir.join("src/lib.rs"))
                .unwrap();
            writeln!(
                f,
                "\n#[cfg(any())]\nuse {} as external;",
                target.replace('-', "_")
            )
            .unwrap();
        }
        let report = dir.join("imports.json");
        run(
            Command::new(XTASK)
                .current_dir(repo())
                .args(["check-deps", "--source-imports"])
                .arg(&dir)
                .arg("--report")
                .arg(&report),
            if edge.is_some() { 3 } else { 0 },
        );
        let out = read(&report);
        assert_eq!(out["scope"], "source-imports");
        assert!(
            out["checked"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r == IMPORT_RULE)
        );
        let findings = out["findings"].as_array().unwrap();
        assert_eq!(findings.len(), usize::from(edge.is_some()), "{out}");
        if let Some(edge) = edge {
            let f = &findings[0];
            assert_eq!(f["from"], "frr-gen");
            assert_eq!(f["to"], edge);
            assert_eq!(f["rule"], IMPORT_RULE);
            assert!(f["detail"].as_str().unwrap().contains("src/lib.rs:"));
        }
        eprintln!("import policy {out}");
    }
}

#[test]
fn public_claim_refused_in_clean_checkout() {
    let dir = fresh("claim");
    let mut cmd = command(&dir, "shortline-mini/v1", "claim.json");
    run(cmd.args(["--claim", "public-network"]), 1);
    let report = read(&dir.join("claim.json"));
    assert_eq!(report["built"], true);
    assert_eq!(report["reality"], "synthetic");
    assert_eq!(report["refusal"]["reason"], "missing_adapter_receipt");
    assert_eq!(report["refusal"]["claim"], "public-network");
    assert_eq!(report["claims"], serde_json::json!([]));
    assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    eprintln!("claim refused without emitting a claim row");
}

// BD-0082. The hosted clean build runs this same test from the export,
// with FRR_REQUIRE_CLEAN_BUILD set. An empty cwd exercises runtime input
// isolation on every build but cannot on its own establish build isolation.
#[test]
fn clean_checkout_complete_cards() {
    let workspace = repo();
    let manifest = fs::read(workspace.join("Cargo.toml")).unwrap();
    let manifest_hash = xtask::ledger::sha256_hex(&manifest);
    if std::env::var_os("FRR_REQUIRE_CLEAN_BUILD").is_some() {
        for absent in [
            "archive",
            "snapshots",
            "sources",
            "registries/archive",
            "crates/frr-net",
            "crates/frr-archive",
            "crates/frr-ingest",
            "crates/frr-infer",
            "crates/frr-cli",
        ] {
            let path = workspace.join(absent);
            assert_eq!(
                fs::symlink_metadata(&path).unwrap_err().kind(),
                std::io::ErrorKind::NotFound,
                "{path:?}"
            );
        }
        eprintln!("adapter-free build manifest {manifest_hash}");
    }
    let dir = fresh("complete-cards");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
    let build = |card: &str, name: &str| {
        use std::process::Stdio;
        let mut child = command(&dir, card, name)
            .args(["--family-rotation", "1", "--seed", "42"])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(&[37; 32]).unwrap();
        assert!(child.wait().unwrap().success(), "generation refused {card}");
        let v = read(&dir.join(name));
        assert_eq!(v["card"], card);
        assert_eq!(v["status"], "built");
        assert_eq!(v["use_case"], "discovery");
        assert_eq!(v["workspace_sha256"], manifest_hash);
        assert_eq!(v["world_digest"], v["world_commitment"]);
        for key in [
            "world_digest",
            "world_card_digest",
            "fx_path_digest",
            "hazard_digest",
        ] {
            assert_eq!(v[key].as_str().unwrap().len(), 64, "{card} {key}");
        }
        assert_eq!(v["claims"], serde_json::json!([]));
        eprintln!("{card} commitment {}", v["world_digest"]);
        v
    };
    let full = build("gen:shortline/v1", "shortline.json");
    let mini = build("gen:shortline-mini/v1", "mini.json");
    assert_ne!(full["world_digest"], mini["world_digest"]);
    assert_ne!(full["world_card_digest"], mini["world_card_digest"]);
    assert_eq!(full["hazard_digest"], mini["hazard_digest"]);
    let pair = &full["comparison"];
    assert_eq!(pair, &mini["comparison"]);
    assert_eq!(pair["shortline_world"], full["world_digest"]);
    assert_eq!(pair["mini_world"], mini["world_digest"]);
    assert_eq!(pair["shortline_card"], full["world_card_digest"]);
    assert_eq!(pair["mini_card"], mini["world_card_digest"]);
    let physical = frr_gen::generated::ShortlineCards::load()
        .unwrap()
        .digests();
    assert_eq!(full["physical_cards"], serde_json::json!(physical));
    assert_eq!(pair["physical"], full["physical_cards"]);
}

#[test]
fn same_yard_digest_across_worlds() {
    use frr_gen::{generated::generate_world, world::Evaluator};
    let flat = frr_core::Digest::hash(include_bytes!("../../fixtures/yard/fx-flat-1.toml"));
    let mut store = Evaluator::default();
    for card in ["gen:shortline/v1", "gen:shortline-mini/v1"] {
        let built = generate_world(&mut store, card, 42).unwrap();
        assert_eq!(built.report.table_digests["yard"], flat, "{card}");
        assert_eq!(built.report.yard_digest, flat, "{card}");
        eprintln!("{card} cites the fx-flat-1 fixture and sealed yard table {flat}");
    }
}

#[test]
fn closure_rule_34() {
    assert_rule_34("BD-0328");
}

#[test]
fn closure_rule_34_parent() {
    // The plan has a single BD-0082 row. ShortlineClosure in
    // test_tracker_modes.py separately walks its four tracker children.
    assert_rule_34("BD-0082");
}

fn assert_rule_34(bead: &str) {
    let out = run(
        Command::new(XTASK)
            .current_dir(repo())
            .args(["plan-check", "--repo"])
            .arg(repo())
            .arg("--workspace")
            .arg(repo()),
        0,
    );
    let last = out
        .stdout
        .split(|c| *c == b'\n')
        .rfind(|s| !s.is_empty())
        .unwrap();
    let summary: Value = serde_json::from_slice(last).unwrap();
    let rule = &summary["facts"]["r7"]["rule34"];
    eprintln!("rule 34 {rule}");
    assert_eq!(summary["violations"], 0);
    assert_eq!(rule["roots"], 6);
    assert_eq!(rule["closure"], 103);
    assert_eq!(rule["forbidden_found"], 0);
    assert!(
        rule["root_beads"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r == bead)
    );
    assert_eq!(rule["crates"]["workspace_checked"], true);
    let entries = rule["crates"]["present_checked"].as_array().unwrap();
    let root = entries
        .iter()
        .find(|e| e["root"] == bead && e["package"] == "frr-gen")
        .expect("absent packages are reported, never counted as passing");
    assert_eq!(root["passed"], true);
    let closure = root["workspace_closure"].as_array().unwrap();
    assert!(closure.iter().any(|p| p == "frr-net-schema"));
    for forbidden in ["frr-net", "frr-ingest", "frr-infer", "frr-src"] {
        assert!(closure.iter().all(|p| p != forbidden), "{root}");
    }
}

#[derive(Default)]
struct RuntimeNames(Vec<String>);

impl<'ast> Visit<'ast> for RuntimeNames {
    fn visit_ident(&mut self, id: &'ast syn::Ident) {
        let name = id.to_string();
        if matches!(
            name.trim_start_matches("r#"),
            "NetState" | "CrewState" | "InfraMember" | "frr_kernel" | "frr_infer"
        ) {
            self.0.push(name);
        }
    }
}

#[test]
fn no_runtime_types_named() {
    for path in [
        "world.rs",
        "world/seal.rs",
        "generated.rs",
        "generated/tables.rs",
        "movement/inference.rs",
    ] {
        let code = fs::read_to_string(repo().join("crates/frr-gen/src").join(path)).unwrap();
        let mut scanner = RuntimeNames::default();
        scanner.visit_file(&syn::parse_file(&code).unwrap());
        assert!(scanner.0.is_empty(), "{path}: {:?}", scanner.0);
        eprintln!("no runtime type imports in {path}");
    }
    let mut negative = RuntimeNames::default();
    negative.visit_file(&syn::parse_file(
        "use frr_kernel::NetState as Network; pub struct Bad(pub Network, pub CrewState, pub Option<InfraMember>);"
    ).unwrap());
    assert_eq!(
        negative.0,
        ["frr_kernel", "NetState", "CrewState", "InfraMember"]
    );
}

// BD-0328.1. Exercise both the real source import checker (including the
// feature-gated source) and the normal/build closure of the registered root.
#[test]
fn family_agnostic_closure() {
    let dir = fresh("movement");
    let krate = repo().join("crates/frr-gen");
    let report = dir.join("check-deps.json");
    run(
        Command::new(XTASK)
            .current_dir(repo())
            .args(["check-deps", "--source-imports"])
            .arg(&krate)
            .arg("--report")
            .arg(&report),
        0,
    );
    let deps = read(&report);
    eprintln!("MOVEMENT_CHECK_DEPS {deps}");
    assert_eq!(deps["scope"], "source-imports");
    assert!(
        deps["checked"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == IMPORT_RULE)
    );
    assert_eq!(deps["findings"], serde_json::json!([]));

    // The pure schema deliberately exports the receipt type. A dependency
    // check alone cannot catch a new use through an alias inside movement.
    #[derive(Default)]
    struct ReceiptUses(usize);

    impl<'ast> Visit<'ast> for ReceiptUses {
        fn visit_ident(&mut self, id: &'ast syn::Ident) {
            if id.to_string().trim_start_matches("r#") == "ProjectionReceipt" {
                self.0 += 1;
            }
        }
    }
    let mut planted = ReceiptUses::default();
    planted
        .visit_file(&syn::parse_file("use frr_net_schema::ProjectionReceipt as Alias;").unwrap());
    assert_eq!(planted.0, 1);
    let mut stack = vec![krate.join("src/movement.rs"), krate.join("src/movement")];
    let mut files = Vec::new();
    while let Some(p) = stack.pop() {
        if p.is_dir() {
            stack.extend(fs::read_dir(p).unwrap().map(|e| e.unwrap().path()));
        } else if p.extension().is_some_and(|ext| ext == "rs") {
            let mut uses = ReceiptUses::default();
            uses.visit_file(&syn::parse_file(&fs::read_to_string(&p).unwrap()).unwrap());
            assert_eq!(uses.0, 0, "receipt dependency in {}", p.display());
            files.push(p.strip_prefix(&krate).unwrap().to_owned());
        }
    }
    files.sort();
    assert!(
        files
            .iter()
            .any(|p| p == Path::new("src/movement/inference.rs"))
    );
    eprintln!("receipt-free movement source {files:?}");
    closure_rule_34();
}

#[test]
fn hump_card_builds_and_refuses_unregistered_loads() {
    let dir = fresh("hump");
    let digest = frr_core::Digest::hash(include_bytes!("../../fixtures/yard/fx-hump-1.toml"));
    let mut worlds = std::collections::BTreeSet::new();
    for (name, load, expected) in [("light", "600", 36), ("busy", "950", 57)] {
        run(
            command(&dir, "gen:hump-fixture/v1", name).args(["--load-per-mille", load]),
            0,
        );
        let v = read(&dir.join(name));
        assert_eq!(v["status"], "built");
        assert_eq!(v["fx_hump_1_digest"], digest.to_string());
        assert_eq!(v["yard_digest"], v["fx_hump_1_digest"]);
        assert_eq!(v["table_digests"]["yard"], v["yard_digest"]);
        assert_eq!(v["hump"]["arrivals_per_day"], expected);
        assert_eq!(v["world_commitment"], v["world_digest"]);
        assert!(worlds.insert(v["world_digest"].as_str().unwrap().to_owned()));
        eprintln!("load={load} world={} yard={digest}", v["world_digest"]);
    }
    for (card, load, exit) in [("hump-fixture/v1", "610", 1), ("shortline/v1", "600", 2)] {
        run(
            command(&dir, card, "missing").args(["--load-per-mille", load]),
            exit,
        );
        assert!(!dir.join("missing").exists());
    }
}
