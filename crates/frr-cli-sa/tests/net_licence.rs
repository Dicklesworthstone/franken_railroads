//! BD-0041.1. Whole Open recipe replay in the non-Open test host. The
//! fixture grants are test admissions, never evidence of a live release.
#[path = "../../frr-net/tests/support/admission.rs"]
pub mod admission;
#[path = "net_licence/build.rs"]
mod build;
#[path = "../../frr-net/tests/support/narn.rs"]
mod narn_fixture;
#[path = "net_licence/stores.rs"]
mod stores;

use build::{Plant, Roots};
use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    lane::SrcId,
};
use frr_net::schema::ReleaseId;
use frr_net_sa::{DATABASE, Physical};
use serde_json::json;
use std::{
    env::consts::{ARCH, OS},
    sync::OnceLock,
};

const T0: i64 = 1_767_225_600_000;
const DAY: i64 = 86_400_000;
const SEED: u8 = 42;
fn hash(bytes: &[u8]) -> ContentHash {
    ContentHash::hash(bytes)
}
fn release(source: &str, n: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(source).unwrap(),
        snapshot: SnapshotId(Sha256([n; 32])),
        published: None,
        data_edit: None,
    }
}

struct Trial {
    open: Roots,
    copied: Roots,
    selected: Roots,
}

fn trial(perturbation: u8) -> Trial {
    let root = stores::fresh_root();
    build::provision(&root);
    let tag = stores::populate(&root, perturbation);
    let open = build::run(&root, SEED, Plant::Clean);

    // Planted LIC-5 violations. The first transmits an actual stored value.
    // The second feeds only a branch decision into the Open row selector.
    let copied = build::run(
        &root,
        SEED,
        Plant::Copy(match tag {
            Physical::Switch => "switch",
            Physical::Signal => "signal",
            Physical::Crossing => "crossing",
        }),
    );
    let selected = build::run(&root, SEED, Plant::SelectSecond(tag != Physical::Switch));
    Trial {
        open,
        copied,
        selected,
    }
}

fn baseline() -> &'static Trial {
    static BASE: OnceLock<Trial> = OnceLock::new();
    BASE.get_or_init(|| trial(0))
}

fn perturbations() -> &'static [Trial] {
    static CHANGES: OnceLock<Vec<Trial>> = OnceLock::new();
    CHANGES.get_or_init(|| (1..=20).map(trial).collect())
}

fn absent() -> &'static Roots {
    static ABSENT: OnceLock<Roots> = OnceLock::new();
    ABSENT.get_or_init(|| {
        let root = stores::fresh_root();
        build::provision(&root);
        let check = || {
            for path in [DATABASE, "store/private", "store/sharealike"] {
                assert!(!root.join(path).try_exists().unwrap(), "unexpected {path}");
            }
        };
        check();
        let output = build::run(&root, SEED, Plant::Clean);
        check();
        output
    })
}

fn difference(before: &Roots, after: &Roots) {
    assert_eq!(
        before.keys().collect::<Vec<_>>(),
        after.keys().collect::<Vec<_>>()
    );
    for key in [
        "lines",
        "nodes",
        "carrier",
        "macro_carrier",
        "meso_graph",
        "macro_graph",
        "narn_graph",
        "narn",
        "narn_features",
    ] {
        assert_eq!(
            before[key], after[key],
            "unexpected input or topology change at {key}"
        );
    }
    for key in [
        "claims",
        "ledger",
        "meso",
        "macro",
        "meso_receipt",
        "macro_receipt",
        "narn_receipt",
    ] {
        assert_ne!(before[key], after[key], "read claim must affect {key}");
    }
}

#[test]
fn po_net1_metamorphic_absent() {
    assert_eq!(absent(), &baseline().open);
    eprintln!(
        "all {} Open roots unchanged with both stores absent",
        absent().len()
    );
}

#[test]
fn po_net1_metamorphic_perturbed() {
    let cases = perturbations();
    assert_eq!(cases.len(), 20);
    for (i, case) in cases.iter().enumerate() {
        assert_eq!(case.open, baseline().open, "perturbation {}", i + 1);
    }
    eprintln!("20 seeded native store perturbations left the whole Open build unchanged");
}

#[test]
fn po_net1_mutation_fixture() {
    for case in perturbations() {
        difference(&baseline().copied, &case.copied);
    }
    eprintln!("T-NET-3 copied-tag Killed by claim, projection and receipt changes");
}

#[test]
fn po_net1_selection_only_mutant() {
    assert_eq!(baseline().selected, baseline().open);
    for case in perturbations() {
        difference(&baseline().selected, &case.selected);
        assert_eq!(
            &case.selected,
            changed_seed(),
            "the second Open row alone must reproduce the leak"
        );
    }
    eprintln!("T-NET-3 selection-only Killed without copying any tag");
}

fn changed_seed() -> &'static Roots {
    static OTHER: OnceLock<Roots> = OnceLock::new();
    OTHER.get_or_init(|| {
        let root = stores::fresh_root();
        build::provision(&root);
        build::run(&root, SEED + 1, Plant::Clean)
    })
}

#[test]
fn po_net2_seed_change_detected() {
    difference(absent(), changed_seed());
    eprintln!(
        "seed {SEED} -> {} changed claims and both record projections",
        SEED + 1
    );
}

#[test]
fn po_net2_golden_two_machines() {
    // Emit this machine's observation. The CI join compares both observations
    // at the same revision. No single test binary can assert the second ISA.
    let base = baseline();
    let root = stores::fresh_root();
    build::provision(&root);
    assert_eq!(base.open, build::run(&root, SEED, Plant::Clean));
    let observation = |case: &Trial| {
        json!({
            "open": case.open, "copied": case.copied, "selected": case.selected
        })
    };
    let cases: Vec<_> = perturbations()
        .iter()
        .enumerate()
        .map(|(index, case)| json!({"seed":index + 1, "roots":observation(case)}))
        .collect();
    let report = json!({
        "arch": ARCH, "os": OS, "det": "D0", "recipe": build::RECIPE,
        "seed": SEED, "changed_seed": SEED + 1, "changed": changed_seed(),
        "present": observation(base), "absent": absent(), "perturbed": cases,
    });
    println!("FRR_NET_LICENCE_V1 {report}");
}

#[test]
fn structural_subset_would_drop_input_rows() {
    use narn_fixture::{NarnSet, lines_table, resolving};
    let lines = lines_table();
    assert_eq!(lines.rows.len(), 20);
    let subset = NarnSet::new(resolving(lines), false);
    assert_eq!(subset.lines_rows.rows.len(), 18);
    assert!(matches!(
        subset.receipt.coherence,
        frr_ingest::narn_set::Coherence::StructuralOnly
    ));
    assert_ne!(subset.narn.carrier.root().to_string(), absent()["carrier"]);
    eprintln!("the two unresolved arcs remain visible in the full Mixed fixture");
}
