//! BD-0095.3. Exercise compiled targets, including feature unification from
//! a sibling application branch. Each build starts with a fresh target dir.
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::OnceLock,
};
use xtask::deps::{self, BuildClosure, BuildReceipt, CargoEnv, FixtureRun, Options, Report};

const RULE: &str = "Pure checker profile and kernel closure";
const WITNESS: &str = "frr-plan-schema-witness";

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}
fn output(name: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SERIAL: AtomicUsize = AtomicUsize::new(0);
    let n = SERIAL.fetch_add(1, Ordering::Relaxed);
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("id57-{name}-{}-{n}", std::process::id()))
}

fn live() -> &'static Report {
    static REPORT: OnceLock<Report> = OnceLock::new();
    REPORT.get_or_init(|| {
        let ws = repo();
        deps::run(&Options {
            workspace: ws.to_owned(),
            topology: ws.join("registries/topology.toml"),
            rules: ws.join("registries/closure_rules.toml"),
            out: output("live"),
            roots: Vec::new(),
            fixture: None,
            cargo: CargoEnv {
                locked: true,
                ..CargoEnv::default()
            },
            receipts_in: BTreeMap::new(),
        })
        .expect("locked supported selections")
    })
}

fn variant(name: &str) -> Report {
    let r = deps::run_fixture_variant(&FixtureRun {
        base_dir: repo(),
        fixture: "id57",
        variant: name,
        out_dir: &output(name),
        roots: &[],
        cargo: &CargoEnv::default(),
        receipts_in: &BTreeMap::new(),
    })
    .unwrap_or_else(|e| panic!("ID-57 {name}: {e:?}"));
    eprintln!(
        "ID-57 {name}: {} build selections, {} ineligible, findings {:?}",
        r.closures.len(),
        r.ineligible,
        r.findings
    );
    assert_eq!(
        r.ineligible, 0,
        "{name}: cannot count a build error as a rule violation"
    );
    assert!(!r.closures.is_empty());
    r
}
fn clean() -> &'static Report {
    static REPORT: OnceLock<Report> = OnceLock::new();
    REPORT.get_or_init(|| variant("clean"))
}
fn closure<'a>(r: &'a Report, id: &str) -> &'a BuildClosure {
    r.closures_raw
        .iter()
        .find(|c| c.root_id == id)
        .unwrap_or_else(|| panic!("missing {id}: {:?}", r.findings))
}
fn receipt<'a>(r: &'a Report, id: &str) -> &'a BuildReceipt {
    &r.receipts.iter().find(|(name, _)| name == id).unwrap().1
}
fn linked(c: &BuildClosure, name: &str) -> bool {
    c.resolved_packages.iter().any(|p| c.name(p) == name)
}

#[test]
fn clean_workspace_passes() {
    let live = live();
    let topology = deps::load_topology(&repo().join("registries/topology.toml")).unwrap();
    let selections: BTreeSet<_> = topology.root.iter().map(|s| s.id.as_str()).collect();
    assert!(selections.contains("frr-kernel") && selections.contains("frr-plan"));
    assert!(live.rule_names.iter().any(|n| n == RULE));
    assert_eq!(live.exit(), 0, "{:?}", live.findings);
    assert_eq!(live.ineligible, 0);
    assert_eq!(
        live.closures_raw
            .iter()
            .map(|c| c.root_id.as_str())
            .collect::<BTreeSet<_>>(),
        selections
    );
    for s in &topology.root {
        let c = closure(live, &s.id);
        let observed = receipt(live, &s.id);
        assert_eq!(&observed.root, s);
        assert!(c.eligible && !observed.units.is_empty());
        eprintln!(
            "{} {} {:?} {} compiled units",
            s.id,
            s.target,
            s.features,
            observed.units.len()
        );
    }
    let fixture = clean();
    assert_eq!(fixture.exit(), 0, "{:?}", fixture.findings);
    assert_eq!(fixture.closures.len(), 5);
    let gym = closure(fixture, "gym");
    let combined = closure(fixture, "combined");
    assert!(linked(gym, "frr-kernel") && !linked(gym, "frr-plan-solve"));
    assert!(
        linked(combined, "frr-kernel")
            && linked(combined, "frr-plan-solve")
            && linked(combined, "fsci-opt")
    );
    let solver = combined
        .resolved_packages
        .iter()
        .find(|p| combined.name(p) == "frr-plan-solve")
        .unwrap();
    assert!(
        combined.package_features[solver]
            .iter()
            .any(|f| f == "suite-solvers")
    );
}

#[test]
fn plants_a_to_d_fail_with_rule_name() {
    for (plant, root, path) in [
        ("reverse", "plan", "frr-plan -> frr-kernel"),
        ("kernel-solver", "kernel", "frr-kernel -> frr-plan-solve"),
        ("plan-opt", "plan", "frr-plan -> fsci-opt"),
        ("unified", "combined", "solver feature frr-plan/solve"),
    ] {
        let r = variant(plant);
        assert_eq!(r.exit(), deps::EXIT_VIOLATIONS, "{plant}");
        let [f] = r.findings.as_slice() else {
            panic!("{plant}: {:?}", r.findings)
        };
        assert_eq!(f.rule, RULE);
        assert_eq!(f.root.as_deref(), Some(root));
        assert!(f.detail.contains(path), "{plant}: {f:?}");
        if plant == "unified" {
            let unit = |id| {
                receipt(&r, id)
                    .units
                    .iter()
                    .find(|u| u.crate_name == "frr_plan")
                    .unwrap()
            };
            assert!(!unit("gym").features.iter().any(|f| f == "solve"));
            assert!(unit("combined").features.iter().any(|f| f == "solve"));
            assert!(!linked(closure(&r, "gym"), "fsci-opt"));
            assert!(linked(closure(&r, "combined"), "fsci-opt"));
        }
    }
}

#[test]
fn topology_witness_plants() {
    let plan = closure(clean(), "plan");
    assert!(linked(plan, "frr-crew") && !linked(plan, "frr-kernel"));
    let reverse = variant("reverse");
    assert_eq!(reverse.rules_hit(), BTreeSet::from([RULE]));
    for (variant_name, member) in [("leaf", "frr-yard"), ("private", "frr-plan")] {
        let r = variant(variant_name);
        assert_eq!(r.exit(), deps::EXIT_VIOLATIONS);
        let [fault] = r.findings.as_slice() else {
            panic!("{variant_name}: {:?}", r.findings)
        };
        assert_eq!(fault.rule, "topology/kernel-import");
        assert!(
            fault.detail.contains("frr_kernel") && fault.detail.contains(member),
            "{fault:?}"
        );
    }
}

#[test]
fn schema_witness_has_no_kernel() {
    let r = live();
    let c = closure(r, WITNESS);
    let rc = receipt(r, WITNESS);
    let library = receipt(r, "frr-plan");
    assert!(!library.root.test);
    assert!(rc.root.test);
    assert_eq!(rc.root.package, library.root.package);
    assert_eq!(rc.root.target, "lib");
    assert_eq!(c.profile.0, "test");
    assert_eq!(closure(r, "frr-plan").profile.0, "dev");
    assert_ne!(rc.binary, library.binary);
    assert_ne!(rc.binary_sha256, library.binary_sha256);
    for (name, profile) in [("frr-plan", "dev"), (WITNESS, "test")] {
        let entry = r.closures.iter().find(|row| row["root"] == name).unwrap();
        assert_eq!(entry["profile"], profile, "wrong profile for {name}");
    }
    assert!(
        rc.units
            .iter()
            .any(|u| u.id == rc.root_unit && u.test && u.crate_name == "frr_plan")
    );
    assert!(c.eligible && linked(c, "frr-plan") && linked(c, "frr-core") && linked(c, "frr-crew"));
    for id in c.resolved_packages.iter().chain(&c.host_packages) {
        assert!(
            !matches!(c.name(id), "frr-kernel" | "frr-plan-solve" | "fsci-opt"),
            "{id:?}"
        );
    }
    eprintln!(
        "Schema test oracle {}, output {}, no kernel or solver",
        rc.root_unit, rc.binary_sha256
    );
}

#[test]
fn missing_unit_evidence_ineligible() {
    let r = clean();
    let complete = receipt(r, "combined");
    let c = closure(r, "combined");
    let mut ws = deps::Workspace {
        packages: c.packages.clone(),
        ..deps::Workspace::default()
    };
    ws.members
        .insert(complete.root.package.clone(), c.root.clone());
    let audit = |rc: &BuildReceipt| deps::closure(&complete.root, rc, c.unit_evidence.clone(), &ws);
    assert!(audit(complete).0.eligible);
    let mut missing = complete.clone();
    missing.units.retain(|u| u.crate_name != "frr_kernel");
    let mut unknown = complete.clone();
    unknown
        .units
        .iter_mut()
        .find(|u| u.crate_name == "fsci_opt")
        .unwrap()
        .package = deps::PackageId("unresolved-optimizer".into());
    let mut duplicate = complete.clone();
    duplicate.units.push(duplicate.units[0].clone());
    let mut stale = complete.clone();
    let stale_root = stale.root_unit.clone();
    stale
        .units
        .iter_mut()
        .find(|u| u.id == stale_root)
        .unwrap()
        .features
        .clear();
    for (label, rc) in [
        ("unresolved extern", &missing),
        ("unknown package", &unknown),
        ("duplicate unit", &duplicate),
        ("wrong selection", receipt(r, "gym")),
        ("wrong features", &stale),
    ] {
        let (bad, faults) = audit(rc);
        eprintln!("{label}: {faults:?}");
        assert!(!bad.eligible, "{label}");
        assert!(
            faults
                .iter()
                .any(|v| v.rule.0 == "units/incomplete-evidence")
        );
    }
}

#[test]
fn optional_external_solver_and_declared_feature_owner() {
    let external = variant("external");
    assert_eq!(external.rules_hit(), BTreeSet::from([RULE]));
    assert!(linked(closure(&external, "plan"), "good_lp"));
    assert!(
        external
            .findings
            .iter()
            .any(|f| f.detail.contains("frr-plan -> good_lp"))
    );
    let misplaced = variant("misowned");
    let [f] = misplaced.findings.as_slice() else {
        panic!("{:?}", misplaced.findings)
    };
    assert_eq!(f.rule, RULE);
    assert!(f.root.is_none() && f.detail.contains("frr-crew declares suite-solvers"));
}

#[test]
fn host_only_and_command_and_inline_solver() {
    let host = variant("host");
    let kernel = closure(&host, "kernel");
    assert_eq!(host.exit(), 0);
    assert!(
        kernel
            .host_packages
            .iter()
            .any(|p| kernel.name(p) == "fsci-opt")
    );
    assert!(!linked(kernel, "fsci-opt"));
    for (fixture, target, reason) in [
        ("command", "command", "frr-kernel-command -> frr-plan-solve"),
        ("feature-only", "combined", "solver feature frr-plan/solve"),
    ] {
        let r = variant(fixture);
        assert_eq!(r.rules_hit(), BTreeSet::from([RULE]));
        assert!(
            r.findings
                .iter()
                .any(|f| f.root.as_deref() == Some(target) && f.detail.contains(reason))
        );
    }
}
