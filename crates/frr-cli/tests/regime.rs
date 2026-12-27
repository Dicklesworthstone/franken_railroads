//! BD-0087.3 cases 8 and 9 exercise the real registry and CLI, using only
//! the synthetic register under fixtures/regime.
use std::process::Command;

use frr_regime::{RegisterArchive, RegisterReadError};
use frr_verbs::VerbKind;
use serde_json::Value;

const REGISTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/regime/register.json"
);
const BLOBS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/regime/blobs");

fn run(verb: &str, args: &[&str], expected: i32) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_frr"))
        .args(["--robot", "regime", verb])
        .args(args)
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let diagnostics = String::from_utf8(out.stderr).unwrap();
    eprint!("{diagnostics}");
    eprintln!("{verb} {args:?} expected {expected}, got {}", out.status);
    for private in [
        "fixture:private",
        "Synthetic Rule Book fixture.",
        "Not an official record.",
    ] {
        assert!(!stdout.contains(private) && !diagnostics.contains(private));
    }
    assert_eq!(out.status.code(), Some(expected), "{stdout}");
    assert_eq!(stdout.lines().count(), 1, "{stdout}");
    let env: Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
    assert_eq!(env["effect"]["execution_authorized"], false);
    for flag in frr_verbs::envelope::HARD_FALSE_FLAGS {
        assert_eq!(env["flags"][flag], false);
    }
    if expected == 2 {
        assert_eq!(env["event"], "frr.usage/1");
        assert!(env.get("refusal").is_none());
    } else {
        assert_eq!(env["event"], format!("frr.regime.{verb}/1"));
    }
    env
}

#[test]
fn cab_rows_registered() {
    for (name, selector, expected) in [
        ("show", "--row", vec![613]),
        ("branch", "--card", vec![258, 613]),
    ] {
        let entry = frr_cli::registry()
            .lookup(&format!("regime.{name}"))
            .unwrap();
        assert_eq!(entry.verb.kind, VerbKind::Read);
        assert!(!entry.verb.idem.takes_key);
        assert_eq!(
            entry
                .verb
                .refusals
                .iter()
                .map(|rc| rc.raw())
                .collect::<Vec<_>>(),
            expected
        );
        for flag in [selector, "--register", "--blobs"] {
            assert!(entry.flags.iter().any(|f| f == flag));
        }
        let probe = run(name, &[], 0);
        assert_eq!(probe["data"]["served"], false);
        assert!(probe["data"]["result"].is_null());
    }
}

#[test]
fn regime_show_exit_codes() {
    let show = |row: &str, exit| run("show", &["--register", REGISTER, "--row", row], exit);
    let env = show("1144", 0);
    assert_eq!(env["data"]["synthetic"], true);
    assert_eq!(env["data"]["served"], true);
    let view = &env["data"]["result"];
    assert_eq!(view["status"], "InForce");
    let action = &view["actions"][0];
    assert_eq!(action["kind"], "ProposedRepeal");
    assert_eq!(action["docket"], "STB EP 788");
    assert_eq!(
        view["docket_cursor"][0],
        action["verification"]["row_digest"]
    );
    let history = view["verification_history"].as_array().unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0]["verified_on"]["day"], 22);
    assert_eq!(history[1]["verified_on"]["day"], 27);
    assert_ne!(history[0]["row_digest"], history[1]["row_digest"]);
    assert_eq!(history[0]["snapshots"].as_array().unwrap().len(), 1);
    let vacated = show("1145", 0);
    assert_eq!(
        vacated["data"]["result"]["status"]["Vacated"]["remand"]["Pending"]["docket"],
        "24-1811"
    );
    for bad in ["1146", "unknown", "-1", "4294967296"] {
        show(bad, 2);
    }
    run("show", &["--register", REGISTER], 2);
    run(
        "show",
        &[
            "--register",
            REGISTER,
            "--row",
            "1144",
            "--scope",
            "unknown",
        ],
        2,
    );
    let missing = run(
        "show",
        &["--register", REGISTER, "--row", "1144", "--blobs", REGISTER],
        5,
    );
    assert_eq!(missing["refusal"]["code"], "RC-613");
}

#[test]
fn regime_branch_pins_basis() {
    let branch = |card: &str, exit| run("branch", &["--register", REGISTER, "--card", card], exit);
    for card in ["recorded", "mixed", "needs-review"] {
        let no = branch(card, 3);
        assert_eq!(no["refusal"]["code"], "RC-258");
        assert!(no["data"]["result"].is_null());
    }
    let yes = branch("scenario", 0);
    let scenario = &yes["data"]["result"]["branches"][0];
    assert_eq!(
        scenario["basis"]["Hypothetical"]["branch"],
        "scenario-restore-1145"
    );
    assert_eq!(scenario["weight"]["Estimated"]["numerator"], 1);
    assert_eq!(scenario["weight"]["Estimated"]["denominator"], 4);
    let history = branch("historical", 0);
    assert_eq!(
        history["data"]["result"]["branches"][0]["basis"],
        "Recorded"
    );
    assert_eq!(history["data"]["result"]["unresolved_actions"][0], 788);
    branch("missing-card", 2);
    run(
        "branch",
        &[
            "--register",
            REGISTER,
            "--card",
            "recorded",
            "--use",
            "historical",
        ],
        2,
    );
    let absent = run(
        "branch",
        &[
            "--register",
            REGISTER,
            "--card",
            "scenario",
            "--blobs",
            REGISTER,
        ],
        5,
    );
    assert_eq!(absent["refusal"]["code"], "RC-613");
}

fn archive() -> RegisterArchive {
    serde_json::from_slice(&std::fs::read(REGISTER).unwrap()).unwrap()
}

#[test]
fn archive_rechecks_bytes_and_reviews() {
    let read =
        |h: frr_core::Blake3| std::fs::read(std::path::Path::new(BLOBS).join(h.to_string())).ok();
    let mut a = archive();
    let law = a.laws[0].id;
    let docket = a.actions[0].sources[0].digest;
    a.reviewed_actions.push(a.actions[0].digest());
    let reg = a.clone().open().unwrap();
    let view = reg.branch("needs-review", read).unwrap();
    assert!(view.unresolved_actions.is_empty());
    assert_eq!(
        reg.show(law, |h| if h == docket { Some(vec![0]) } else { read(h) })
            .unwrap_err(),
        RegisterReadError::UnreadableSnapshot
    );
    let mut bad = a.clone();
    bad.previous_verifications[0].citation.push_str("changed");
    assert_eq!(bad.open().unwrap_err(), RegisterReadError::InvalidArchive);
    let mut bad = a.clone();
    bad.snapshots[0].manifest.entry_version += 1;
    assert_eq!(bad.open().unwrap_err(), RegisterReadError::InvalidArchive);
    let mut bad = a.clone();
    bad.actions[0].date = bad.actions[0].date.checked_add_days(1).unwrap();
    assert_eq!(bad.open().unwrap_err(), RegisterReadError::InvalidArchive);
    a.cards
        .iter_mut()
        .find(|c| c.card == "historical")
        .unwrap()
        .cut = frr_core::ids::EvidenceCutId::from_digest(frr_core::Blake3::hash(b"other cut"));
    assert_eq!(
        a.open().unwrap().branch("historical", read).unwrap_err(),
        RegisterReadError::BasisNotCurrent
    );
    eprintln!(
        "matching review accepted, corrupt docket bytes, amended history, forged snapshot, stale review and foreign cut rejected"
    );
}
