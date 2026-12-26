//! Rule 34 applies to the real generator build, including transitive host
//! dependencies. The Waybill adapter is available only to our test driver.
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use xtask::deps::{self, CargoEnv, DependencyKind, Options, Workspace};

const FORBIDDEN: [&str; 4] = ["frr-net", "frr-ingest", "frr-infer", "frr-src"];

// Cargo's metadata graph also sees conditional edges outside this host.
// Follow normal and build edges, never the test-only composition root.
fn generation_packages(ws: &Workspace) -> BTreeSet<&str> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![&ws.members["frr-gen"]];
    while let Some(from) = stack.pop() {
        if seen.insert(from) {
            stack.extend(
                ws.resolve
                    .iter()
                    .filter(|e| &e.from == from && e.kind != DependencyKind::Dev)
                    .map(|e| &e.to),
            );
        }
    }
    seen.into_iter()
        .map(|id| ws.packages[id].name.as_str())
        .collect()
}

#[test]
fn check_deps_rule_34() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let config = Options {
        workspace: root.to_owned(),
        topology: root.join("registries/topology.toml"),
        rules: root.join("registries/closure_rules.toml"),
        out: Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("gen-check-deps-{}", std::process::id())),
        roots: vec!["frr-gen".into()],
        fixture: None,
        cargo: CargoEnv {
            locked: true,
            ..CargoEnv::default()
        },
        receipts_in: BTreeMap::new(),
    };
    let report = deps::run(&config).expect("xtask check-deps --root frr-gen");
    assert_eq!(report.exit(), 0, "{:#}", report.to_json());
    assert!(
        report
            .rule_names
            .iter()
            .any(|r| r == "ban/generated-topology-adapters")
    );
    let [build] = report.closures_raw.as_slice() else {
        panic!("no unique generator receipt")
    };
    assert!(build.eligible);
    assert_eq!(build.root_id, "frr-gen");
    let linked: BTreeSet<_> = build
        .resolved_packages
        .iter()
        .map(|id| build.name(id))
        .collect();
    let host: BTreeSet<_> = build
        .host_packages
        .iter()
        .map(|id| build.name(id))
        .collect();
    assert!(linked.contains("frr-net-schema"));
    let ws = deps::metadata(root, &config.cargo).expect("locked metadata");
    let all = generation_packages(&ws);
    assert!(all.contains("frr-net-schema"));
    for name in FORBIDDEN {
        assert!(
            !linked.contains(name) && !host.contains(name) && !all.contains(name),
            "generated world reached {name}"
        );
    }
    eprintln!(
        "frr-gen {} compiled target packages and {} host packages, schema linked, no Roadbed ledger or parser. Receipt {}",
        linked.len(),
        host.len(),
        build.unit_evidence.sha256
    );
}

#[test]
fn generated_family_follows_transitive_build_edges() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut ws = deps::metadata(
        root,
        &CargoEnv {
            locked: true,
            ..CargoEnv::default()
        },
    )
    .unwrap();
    let from = ws.members["frr-net-schema"].clone();
    let to = ws.members["frr-net"].clone();
    ws.resolve.push(deps::DependencyEdge {
        from,
        to,
        kind: DependencyKind::Dev,
    });
    assert!(!generation_packages(&ws).contains("frr-net"));
    ws.resolve.last_mut().unwrap().kind = DependencyKind::Build;
    assert!(generation_packages(&ws).contains("frr-net"));
    eprintln!("plant frr-gen -> frr-net-schema -> frr-net detected as a build dependency");
}
