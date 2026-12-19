//! BDX-0036. The shell layer cannot link the proof layer. Ask only the
//! adjacent, installed evaluator to replay the ledger in read-only mode.
//! Neither PATH nor the repository under examination selects an executable.

use super::{Check, Class, DoctorEnv, EXIT_REPORT_REL, Status, unmet_uses};
use crate::{
    Context,
    out::{intent, meta_event},
};
use frr_core::digest::Digest;
use frr_verbs::NextAction;
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

#[derive(Debug, Clone)]
pub struct VerifiedExit {
    report: Value,
    optional: BTreeSet<String>,
}

type Proof = Result<VerifiedExit, String>;
type Inspection = Result<(Value, Proof), String>;

pub(super) fn inspect(repo: Option<&Path>) -> Option<Inspection> {
    let repo = repo?;
    let path = repo.join(EXIT_REPORT_REL);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => return Some(Err(format!("{EXIT_REPORT_REL}: {e}"))),
    };
    let report: Value = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(e) => return Some(Err(format!("{EXIT_REPORT_REL}: {e}"))),
    };
    let proof = verify(repo, &report, &bytes);
    Some(Ok((report, proof)))
}

fn verify(repo: &Path, report: &Value, bytes: &[u8]) -> Proof {
    if report["milestone"] != "M0" {
        return Err("missing or foreign milestone in exit report".into());
    }
    let exe = std::env::current_exe()
        .map_err(|e| format!("cannot locate evaluator: {e}"))?
        .with_file_name(format!("frr-harness{}", std::env::consts::EXE_SUFFIX));
    let result = Command::new(exe)
        .args(["exit-eval", "M0", "--verify", "--ledger"])
        .arg(repo.join("docs/delivery"))
        .output()
        .map_err(|e| {
            format!("cannot verify M0 uses, install a matching frr-harness beside frr ({e})")
        })?;
    if !result.status.success() {
        return Err(format!(
            "cannot verify M0 uses: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    let reply: Value = serde_json::from_slice(&result.stdout)
        .map_err(|e| format!("invalid exit verifier reply: {e}"))?;
    let after =
        fs::read(repo.join(EXIT_REPORT_REL)).map_err(|e| format!("{EXIT_REPORT_REL}: {e}"))?;
    if bytes != after || reply["report_digest"] != json!(Digest::hash(bytes)) {
        return Err("exit report changed during verification".into());
    }
    let optional = serde_json::from_value(reply["optional_uses"].clone())
        .map_err(|e| format!("invalid optional use roster: {e}"))?;
    Ok(VerifiedExit {
        report: report.clone(),
        optional,
    })
}

struct Assessment {
    status: Status,
    current: bool,
    detail: String,
    items: Vec<Value>,
}

fn assess(report: Option<&Result<Value, String>>, proof: Option<&Proof>) -> Assessment {
    let invalid = |detail: String, items| Assessment {
        status: Status::Fail,
        current: false,
        detail,
        items,
    };
    let report = match report {
        None => {
            return Assessment {
                status: Status::MissingCapability,
                current: false,
                detail: format!(
                    "no evaluator report at {EXIT_REPORT_REL} (run frr-harness exit-eval M0)"
                ),
                items: vec![],
            };
        }
        Some(Err(e)) => return invalid(e.clone(), vec![]),
        Some(Ok(r)) => r,
    };
    let mut items = unmet_uses(report);
    let verified = match proof {
        Some(Ok(v)) if v.report == *report => v,
        Some(Err(e)) => return invalid(e.clone(), items),
        _ => {
            return invalid(
                "no matching verification for this exit report".into(),
                items,
            );
        }
    };
    for item in &mut items {
        item["optional"] = json!(
            verified
                .optional
                .contains(item["use"].as_str().unwrap_or_default())
        );
    }
    let (status, detail) = if report["verdict"] == "Met" {
        (Status::Pass, "required M0 exit uses are met")
    } else {
        (Status::Fail, "required M0 exit uses are unmet")
    };
    Assessment {
        status,
        current: true,
        detail: detail.into(),
        items,
    }
}

pub(super) fn gate_checks(env: &DoctorEnv) -> Vec<Check> {
    let a = assess(env.exit_report.as_ref(), env.exit_verification.as_ref());
    let mut out = vec![];
    // A foreign fixture may illustrate a predicate, but cannot certify M0.
    // Keep optional predicates on the summary, outside the failing checks.
    if a.current || a.items.is_empty() {
        let mut c = Check::new("milestone.M0.exit_uses", Class::Gate, a.status, &a.detail);
        let optional: Vec<_> = a.items.iter().filter(|u| u["optional"] == true).collect();
        c.extra = json!({"current": a.current, "optional_unmet": optional});
        out.push(c);
    }
    for u in a.items.into_iter().filter(|u| u["optional"] != true) {
        let path = u["use"].as_str().unwrap_or("?");
        let mut c = Check::new(
            &format!("milestone.M0.use:{path}"),
            Class::Gate,
            Status::Fail,
            format!(
                "{} is unmet for {path} ({})",
                u["gate"].as_str().unwrap_or("?"),
                a.detail
            ),
        );
        c.extra = json!({"predicate": {"missing": u["missing"], "would_meet": u["would_meet"]},
            "gate": u["gate"], "use": path, "consumer": u["consumer"], "current": a.current});
        out.push(c);
    }
    out
}

pub(crate) fn exit_action(status: Status, current: bool) -> NextAction {
    let (command, why) = if current {
        (
            "frr-harness exit-eval M0",
            "review the unmet required predicates and their evidence before re-evaluating",
        )
    } else if status == Status::MissingCapability {
        (
            "frr-harness exit-eval M0",
            "obtain the missing M0 use report",
        )
    } else {
        (
            "frr-harness exit-eval M0 --verify",
            "check the report against current M0 evidence before relying on it",
        )
    };
    intent(
        "exit-eval",
        meta_event("frr.exit.eval.input"),
        command.into(),
        why,
    )
}

pub(crate) fn attention(ctx: &Context) -> (Value, Option<NextAction>) {
    let a = match inspect(ctx.repo_root().as_deref()) {
        None => assess(None, None),
        Some(Err(e)) => assess(Some(&Err(e)), None),
        Some(Ok((report, proof))) => assess(Some(&Ok(report)), Some(&proof)),
    };
    let action = (a.status != Status::Pass).then(|| exit_action(a.status, a.current));
    let mut row = json!({
        "source": "gates_near_threshold", "report": EXIT_REPORT_REL,
        "status": if a.current { "present" } else { a.status.wire() },
        "current": a.current, "exit_uses": a.status.wire(), "detail": a.detail, "items": a.items,
    });
    if a.status == Status::MissingCapability {
        row["owner"] = json!("BD-0320 report (frr-harness exit-eval)");
    }
    (row, action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_report_never_passes() {
        for report in [
            json!({}),
            Value::Null,
            json!({"milestone":"M0","verdict":"Met"}),
            json!({"milestone":"M0","uses":[]}),
            json!({"milestone":"M0","uses":[{"met":"true"}]}),
            json!({"milestone":"M0","verified":true,"uses":[{"met":true}],"verdict":"Met"}),
        ] {
            let env = DoctorEnv {
                exit_report: Some(Ok(report.clone())),
                ..Default::default()
            };
            let checks = gate_checks(&env);
            eprintln!("rejecting {report}: {checks:?}");
            assert!(!checks.is_empty());
            assert!(checks.iter().all(|c| c.status == Status::Fail));
        }
    }

    #[test]
    fn fixture_is_evidence_only_for_fixture() {
        let mut fixture: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/exit_eval_m0_fixture.json"
        ))
        .unwrap();
        for all_met in [false, true] {
            if all_met {
                fixture["uses"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|u| u["met"] == true);
                fixture["verdict"] = json!("Met");
            }
            let env = DoctorEnv {
                exit_report: Some(Ok(fixture.clone())),
                ..Default::default()
            };
            let checks = gate_checks(&env);
            eprintln!("foreign fixture, all met={all_met}: {checks:?}");
            assert_eq!(checks.len(), 1);
            assert_eq!(checks[0].status, Status::Fail);
            assert_eq!(checks[0].extra["current"], false);
            if !all_met {
                assert_eq!(
                    checks[0].extra["predicate"]["missing"],
                    json!(["CheckKey: check-b"])
                );
            }
        }
    }
}
