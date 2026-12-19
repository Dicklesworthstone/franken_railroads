//! BD-0069, OR4-03. Keep the real record here, above the pure Gauge crate.
use frr_claim::{FixtureGateUse, FixtureVerdict, LedgerPositionRef};
use frr_core::{Digest, gauge_wire::CheckReceiptRef, key::FallbackId};
use frr_harness::exit::{GateUseDecision, Verdict};

const HARNESS: &str = include_str!("../src/exit.rs");
const GAUGE: &str = include_str!("../../frr-claim/src/guard.rs");

// Declaration order isn't observable through Rust destructuring. Check it in
// the original declarations as well as exercising their types below.
fn names(source: &str, declaration: &str) -> Vec<String> {
    let (_, body) = source.split_once(declaration).expect("missing declaration");
    let (body, _) = body.split_once("\n}").expect("unterminated declaration");
    body.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .map(|line| {
            line.trim_start_matches("pub ")
                .split([':', ',', ' ', '{'])
                .next()
                .unwrap()
                .to_owned()
        })
        .collect()
}

fn conformance(real: &str, fixture: &str) -> Result<(), String> {
    let variants = [
        "Pass",
        "Fail",
        "KillFired",
        "FallbackExercised",
        "NotRun",
        "NotApplicable",
    ];
    for (source, name, expected) in [
        (real, "pub enum Verdict {", variants.as_slice()),
        (fixture, "pub enum FixtureVerdict {", variants.as_slice()),
        (
            real,
            "pub struct GateUseDecision {",
            &[
                "use_spec",
                "request_subject",
                "selected",
                "linkage",
                "verdict",
            ][..],
        ),
        (
            fixture,
            "pub struct FixtureGateUse {",
            &[
                "decision",
                "use_spec",
                "request_subject",
                "selected",
                "verdict",
                "committed_at",
                "visible_to",
            ][..],
        ),
    ] {
        let found = names(source, name);
        if found != expected {
            return Err(format!("{name} expected {expected:?}, found {found:?}"));
        }
    }
    Ok(())
}

fn project(v: &Verdict) -> FixtureVerdict {
    match v {
        Verdict::Pass => FixtureVerdict::Pass,
        Verdict::Fail => FixtureVerdict::Fail,
        Verdict::KillFired { .. } => FixtureVerdict::KillFired,
        Verdict::FallbackExercised { .. } => FixtureVerdict::FallbackExercised,
        Verdict::NotRun { .. } => FixtureVerdict::NotRun,
        Verdict::NotApplicable { .. } => FixtureVerdict::NotApplicable,
    }
}

// The fixture intentionally retains the discriminant only. Supply the
// non-shared payloads from the six known examples for the reverse direction.
fn expand(v: FixtureVerdict) -> Verdict {
    let fallback = || FallbackId::new_checked("fb-alpha").unwrap();
    match v {
        FixtureVerdict::Pass => Verdict::Pass,
        FixtureVerdict::Fail => Verdict::Fail,
        FixtureVerdict::KillFired => Verdict::KillFired {
            fallback: fallback(),
        },
        FixtureVerdict::FallbackExercised => Verdict::FallbackExercised {
            fallback: fallback(),
        },
        FixtureVerdict::NotRun => Verdict::NotRun {
            cause: "not scheduled".into(),
        },
        FixtureVerdict::NotApplicable => Verdict::NotApplicable {
            trigger_basis: "outside trigger".into(),
        },
    }
}

fn shared(spec: Digest, subject: Digest, checks: &[CheckReceiptRef]) -> Vec<u8> {
    let mut bytes = spec.to_bytes().to_vec();
    bytes.extend(subject.to_bytes());
    for check in checks {
        bytes.extend(check.to_canonical_bytes());
    }
    bytes
}

#[test]
fn fixture_gate_use_conforms() {
    conformance(HARNESS, GAUGE).unwrap();
    let seventh = HARNESS.replacen(
        "pub enum Verdict {",
        "pub enum Verdict {\n    ExtraVerdict,",
        1,
    );
    let renamed = GAUGE.replacen("pub use_spec:", "pub use_digest:", 1);
    assert!(
        conformance(&seventh, GAUGE)
            .unwrap_err()
            .contains("ExtraVerdict")
    );
    assert!(
        conformance(HARNESS, &renamed)
            .unwrap_err()
            .contains("use_digest")
    );
    use FixtureVerdict::*;
    for v in [
        Pass,
        Fail,
        KillFired,
        FallbackExercised,
        NotRun,
        NotApplicable,
    ] {
        let real = GateUseDecision {
            use_spec: Digest::hash(b"registered"),
            request_subject: Digest::hash(b"subject"),
            selected: vec![
                CheckReceiptRef::new(Digest::hash(b"B")),
                CheckReceiptRef::new(Digest::hash(b"A")),
            ],
            linkage: None,
            verdict: expand(v),
        };
        let mirror = FixtureGateUse {
            decision: Digest::hash(b"decision"),
            use_spec: real.use_spec,
            request_subject: real.request_subject,
            selected: real.selected.clone(),
            verdict: project(&real.verdict),
            committed_at: LedgerPositionRef::new(Digest::hash(b"ledger"), 11),
            visible_to: vec![],
        };
        assert_eq!(mirror.verdict, v);
        assert_eq!(real.verdict.variant_name(), format!("{v:?}"));
        assert_eq!(
            shared(real.use_spec, real.request_subject, &real.selected),
            shared(mirror.use_spec, mirror.request_subject, &mirror.selected)
        );
        let roundtrip = GateUseDecision {
            use_spec: mirror.use_spec,
            request_subject: mirror.request_subject,
            selected: mirror.selected,
            linkage: None,
            verdict: expand(mirror.verdict),
        };
        assert_eq!(roundtrip, real);
        eprintln!(
            "{}: shared fields and ordered canonical receipt bytes agree",
            real.verdict.variant_name()
        );
    }
}
