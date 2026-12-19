//! Exercise the real command twice at a refusal boundary. A failed attempt
//! must leave the prior checkpoint usable for the identical observation.
use super::{parsed, path, run};
use serde_json::Value;
use std::{fs, path::Path};

pub fn refusal_prefix(
    file: &Path,
    tick: i64,
    view: &str,
    cause: &str,
    phase: &str,
    fields: &[&str],
) -> Value {
    let saved = path("before-refusal");
    let prefix = parsed(run(
        file,
        tick - 1,
        &["--checkpoint", saved.to_str().unwrap()],
    ));
    let bytes = fs::read(&saved).unwrap();
    let resume = ["--resume", saved.to_str().unwrap()];
    let mut stderr = None;
    for resumed in [false, true] {
        let failed = path("failed-entry");
        let mut flags = vec!["--checkpoint", failed.to_str().unwrap()];
        if resumed {
            flags.extend(resume);
        }
        let output = run(file, tick, &flags);
        let message = String::from_utf8(output.stderr).unwrap();
        eprintln!(
            "{view} resumed={resumed} exit={:?} stdout_bytes={} checkpoint={} prefix_tanks={} prefix_pads={} stderr={message}",
            output.status.code(),
            output.stdout.len(),
            failed.exists(),
            prefix["fuel"]["tanks"],
            prefix["fuel"]["pads"]
        );
        assert_eq!(output.status.code(), Some(2), "{message}");
        assert!(output.stdout.is_empty(), "refusal published a report");
        assert!(!failed.exists(), "refusal published a checkpoint");
        assert_eq!(
            fs::read(&saved).unwrap(),
            bytes,
            "refusal changed the prefix"
        );
        assert!(
            message.starts_with(&format!(
                "run-freight: {view} execution: physical fuel: {cause} "
            )),
            "{message}"
        );
        for field in fields
            .iter()
            .copied()
            .chain([&*format!("at_ms={tick}"), &*format!("phase={phase}")])
        {
            assert!(
                message.split_whitespace().any(|s| s == field),
                "missing {field} in {message}"
            );
        }
        for field in ["round=", "target=", "origin=", "oseq="] {
            assert!(
                message
                    .split_whitespace()
                    .any(|s| s.strip_prefix(field).is_some_and(|v| !v.is_empty())),
                "missing {field} in {message}"
            );
        }
        if let Some(direct) = stderr.replace(message.clone()) {
            assert_eq!(message, direct, "resume changed the refused event");
        }
    }
    assert_eq!(parsed(run(file, tick - 1, &resume)), prefix);
    prefix
}
