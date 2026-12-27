//! PO-EPI-5 case 2, on the actual Cab NDJSON line.
#[path = "../../frr-claim/tests/common/mod.rs"]
pub mod common;
#[path = "../../frr-claim/tests/support/renderer.rs"]
pub mod renderer;

use frr_claim::{
    Availability, Claim, ClaimValue, EvidenceRead, QualificationRef, Reality,
    nl::{Display, NlRule, code_of},
    proj,
};
use frr_core::{
    ids::{BeliefRev, FieldPath, Mode, PrincipalId, SchemaId},
    refusal::{Anchor, Refusal},
};
use frr_verbs::{
    Cursor, Envelope, NextAction, Omitted, Preconditions, ReqId, RetryDisposition, TypedArgs,
    VerbName, Warning,
};
use renderer::{Sample, desk};
use serde_json::json;

fn envelope(sample: &Sample) -> Envelope<&Claim<i64>> {
    Envelope::new(
        SchemaId::new("frr.claim.get", 1).unwrap(),
        ReqId("test-read".into()),
        Mode::Sim,
        Anchor {
            belief_rev: BeliefRev(4),
            snapshot: None,
        },
        &sample.claim,
    )
}

fn refused(result: Result<String, Box<Refusal>>, case: &str) {
    let err = result.expect_err(case);
    assert_eq!(Some(err.code.raw()), code_of(NlRule::Render), "{case}");
    eprintln!("Cab rejected {case} at {}", err.binding_rule);
}

fn render(sample: &Sample, shown: Display<'_>) -> Result<String, Box<Refusal>> {
    envelope(sample).to_claim_ndjson_line(&sample.request, &sample.evidence, shown)
}

#[test]
fn cab_renderer_sweep() {
    for (i, value) in [i64::MIN, -1, 0, 1, 42, i64::MAX].into_iter().enumerate() {
        let seed = u8::try_from(i).unwrap() * 4 + 40;
        let visible = Sample::issue(seed, ClaimValue::Exact(value), Availability::Current);
        let stale = Sample::issue(seed + 1, ClaimValue::Exact(value), Availability::Stale);
        let hidden = Sample::issue(seed + 2, ClaimValue::StateOnly, Availability::Redacted);
        let denied = Sample::refused(seed + 3);
        for sample in [&visible, &stale, &hidden, &denied] {
            let line = render(sample, sample.display()).unwrap();
            assert!(line.ends_with('\n') && line.lines().count() == 1);
            let payload = json!({
                "claim": sample.claim.id(), "scope": sample.claim.scope(), "features": sample.shape,
                "count": null, "explanation": null, "repair_hint": null,
            });
            // Include the normal token estimator, event, anchor, flags and effect.
            assert_eq!(line, envelope(sample).to_ndjson_line(|_| payload));
        }
        let mut shown = denied.display();
        shown.features = &visible.shape;
        let err = render(&denied, shown).unwrap_err();
        assert_eq!(Some(err.code.raw()), code_of(NlRule::Render));
        assert_eq!(err.binding_rule, format!("NL-{}", NlRule::Nl6 as u8));
        let mut shown = visible.display();
        shown.scope = None;
        refused(render(&visible, shown), "missing scope");
        let mut shown = stale.display();
        shown.features = &visible.shape;
        refused(render(&stale, shown), "fresh display of a stale value");
        for field in ["count", "explanation", "repair"] {
            let mut shown = hidden.display();
            match field {
                "count" => shown.count = Some(0),
                "explanation" => shown.explanation = Some("car total"),
                _ => shown.repair_hint = Some("contact customer"),
            }
            refused(render(&hidden, shown), field);
        }
    }
}

#[test]
fn cab_rechecks_current_delivery_scope_age_and_standing() {
    let mut sample = Sample::issue(71, ClaimValue::Exact(9), Availability::Current);
    let later = proj::encode_at(&sample.claim, desk::at(1)).unwrap();
    let mut shown = sample.display();
    shown.features = &later;
    shown.observed_at = Some(desk::at(1));
    refused(render(&sample, shown), "valid projection at another cutoff");
    let mut env = envelope(&sample);
    env.reality = Reality::calibrated(
        *sample.claim.scope(),
        QualificationRef::new(common::h(190), 1),
    );
    refused(
        env.to_claim_ndjson_line(&sample.request, &sample.evidence, sample.display()),
        "unevidenced promotion",
    );
    let mut meta = sample.evidence.claim_guard_meta(sample.claim.id()).unwrap();
    meta.availability = Availability::Stale;
    sample.evidence.insert_claim_meta(sample.claim.id(), meta);
    refused(
        render(&sample, sample.display()),
        "new assessment after issuance",
    );
    let other = Sample::issue(72, ClaimValue::Exact(9), Availability::Current);
    let err = envelope(&sample)
        .to_claim_ndjson_line(&other.request, &other.evidence, sample.display())
        .unwrap_err();
    assert_eq!(
        err.code.raw(),
        frr_claim::claim::ROW_CROSS_COMPANY_WALL_CODE
    );
    eprintln!("unrelated actor cut cannot render a matching number");
}

#[test]
fn cab_checks_redaction_outside_the_payload() {
    let hidden = Sample::issue(84, ClaimValue::StateOnly, Availability::Redacted);
    let action = NextAction {
        verb: VerbName("claim.get".into()),
        schema: SchemaId::new("frr.claim.get.input", 1).unwrap(),
        args: TypedArgs(vec![]),
        missing: vec![],
        pre: Preconditions {
            anchor: envelope(&hidden).anchor,
            principal: PrincipalId::new(1),
            dp: None,
        },
        why: "retrieve the missing car count".into(),
        retry: RetryDisposition::Fresh,
        render: None,
    };
    for field in ["warning", "next", "omission", "cursor"] {
        let mut reply = envelope(&hidden);
        match field {
            "warning" => reply.warnings.push(Warning {
                code: "hidden".into(),
                detail: Some("3 cars".into()),
            }),
            "next" => reply.next_actions.push(action.clone()),
            "omission" => reply.budget.omitted.push(Omitted {
                path: FieldPath("data.rows".into()),
                count: 0,
                fetch: action.clone(),
            }),
            _ => reply.page.next_cursor = Some(Cursor::new(vec![3])),
        }
        refused(
            reply.to_claim_ndjson_line(&hidden.request, &hidden.evidence, hidden.display()),
            field,
        );
    }
}
