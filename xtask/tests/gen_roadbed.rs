//! BD-0066. Drive the real gen-world process from a directory without a checkout.
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

fn fresh(label: &str) -> PathBuf {
    let base = std::env::var_os("BUILD_SSD")
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    let epoch = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = base.join(format!("frr-{label}-{}-{epoch}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    dir
}

fn command(dir: &Path, card: &str, report: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
    cmd.current_dir(dir)
        .args(["gen-world", "--card", card, "--report", report]);
    cmd
}

fn run(cmd: &mut Command, expected: i32) {
    let output = cmd.output().unwrap();
    eprintln!(
        "{cmd:?} -> {:?} {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.status.code(),
        Some(expected),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn roadbed_iowa_dispatch_replays_and_binds_each_root() {
    use frr_core::Digest;
    use frr_net_schema::opening::MesoOpening;
    let dir = fresh("roadbed");
    let path = repo().join("fixtures/net/linkage/roadbed.json");
    let canonical = fs::read(&path).unwrap();
    let packet = MesoOpening::from_bytes(&canonical).unwrap();
    let opened = packet.commitment().unwrap();
    let (_, projection) = packet.resolve_inputs(opened).unwrap();
    let run_card = |id: &str, name: &str, mode: &str, seed: &str| {
        run(
            command(&dir, id, name)
                .args(["--seed", seed, "--junction", mode, "--opening"])
                .arg(&path),
            0,
        );
        read(&dir.join(name))
    };
    let recorded = run_card("roadbed-iowa/v1", "recorded", "recorded", "42");
    let id = "gen:roadbed-iowa/v1";
    run(&mut command(&dir, id, "default"), 0);
    assert_eq!(recorded, read(&dir.join("default")));
    let missed = run_card(id, "missed", "missed", "42");
    let next = run_card(id, "next", "recorded", "43");
    for world in [&recorded, &missed, &next] {
        assert_eq!(world["card"], id);
        assert_eq!(world["status"], "built");
        assert_eq!(world["reality"], "synthetic");
        assert_eq!(world["use_case"], "InferenceKnownAnswers");
        assert_eq!(world["claims"], serde_json::json!([]));
        assert_eq!(world["lineage"]["kind"], "RealAdjacency");
        assert_eq!(
            world["lineage"]["projection"],
            projection.digest().to_string()
        );
        assert_eq!(
            world["opening_digest"],
            Digest::hash(&canonical).to_string()
        );
        assert_eq!(world["pin"], opened.to_string());
        let roots = &world["roots"];
        let digests = ["inherited", "delivered", "alignment"]
            .map(|k| roots[k].as_str().unwrap().parse::<Digest>().unwrap());
        assert_eq!(std::collections::BTreeSet::from(digests).len(), 3);
    }
    for field in [
        "truth_digest",
        "movement_table",
        "physical_graph",
        "movement_algorithm",
    ] {
        assert_eq!(recorded[field], missed[field], "{field}");
    }
    assert_eq!(recorded["physical_graph"], recorded["roots"]["delivered"]);
    assert_ne!(recorded["world_digest"], missed["world_digest"]);
    assert_eq!(recorded["roots"]["inherited"], missed["roots"]["inherited"]);
    for k in ["delivered", "alignment"] {
        assert_ne!(recorded["roots"][k], missed["roots"][k]);
    }
    assert_eq!(recorded["roots"], next["roots"]);
    assert_ne!(recorded["movement_table"], next["movement_table"]);
    assert_ne!(recorded["world_digest"], next["world_digest"]);
    run(
        command(&dir, id, "public").args(["--claim", "public-network"]),
        1,
    );
    let public = read(&dir.join("public"));
    assert_eq!(public["refusal"]["reason"], "missing_adapter_receipt");
    assert_eq!(public["claims"], serde_json::json!([]));
    eprintln!(
        "Iowa {:?} and missed junction {:?} preserve physical input, public claim refused",
        recorded["world_digest"], missed["world_digest"]
    );
}

#[test]
fn roadbed_refuses_an_altered_opening_before_writing_a_world() {
    use frr_net_schema::opening::MesoOpening;
    let dir = fresh("roadbed-refusal");
    let bytes = include_bytes!("../../fixtures/net/linkage/roadbed.json");
    let original = MesoOpening::from_bytes(bytes).unwrap();
    let id = "roadbed-iowa/v1";
    for (name, expected) in [
        ("bit", "GraphIntegrity"),
        ("reversed", "GraphIntegrity"),
        ("support", "InputCommitment"),
    ] {
        let mut packet = original.clone();
        let link = &packet.support[1].link;
        let at = packet
            .graph
            .windows(link.len())
            .position(|w| w == link)
            .unwrap();
        match name {
            "bit" => packet.graph[at + 15] ^= 1,
            "reversed" => packet.graph[at + 16..at + 48].rotate_left(16),
            _ => packet.support[0].sections[0].length_mm += 1,
        }
        let file = dir.join(format!("{name}.json"));
        fs::write(&file, packet.canonical_bytes().unwrap()).unwrap();
        run(command(&dir, id, name).arg("--opening").arg(&file), 1);
        let r = read(&dir.join(name));
        assert_eq!(r["built"], false);
        assert_eq!(r["refusal"]["reason"], expected);
        assert_eq!(
            r["refusal"]["integrity_failure"],
            expected == "GraphIntegrity"
        );
        for field in ["world_digest", "roots", "truth_digest", "movement_table"] {
            assert!(r.get(field).is_none(), "{name} leaked {field}");
        }
    }
    for (card, flags) in [
        ("shortline/v1", ["--opening", "packet.json"]),
        ("hump-fixture/v1", ["--junction", "missed"]),
        (id, ["--junction", "renamed"]),
        (id, ["--family-rotation", "1"]),
        (id, ["--load-per-mille", "800"]),
    ] {
        run(command(&dir, card, "unused").args(flags), 2);
        assert!(!dir.join("unused").exists());
    }
    eprintln!("One bit, reversed idle edge, changed support and five invalid requests refused");
}
