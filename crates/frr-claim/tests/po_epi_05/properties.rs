use crate::generator::{self, Sample};
use frr_claim::{nl::*, *};
use frr_core::refusal::{RefusalCode, row};
use proptest::{prelude::*, test_runner::TestCaseResult};
use std::collections::BTreeSet;

fn baseline(sample: &Sample) -> TestCaseResult {
    let issued = &sample.claim;
    let inputs = &sample.inputs;
    prop_assert!(issued.verify_id().is_ok());
    prop_assert_eq!(
        issued.provenance().parents(),
        inputs.iter().map(|i| i.id).collect::<Vec<_>>()
    );
    let (labels, findings) = check_derivation(&sample.draft, inputs)
        .map_err(|f| TestCaseError::fail(format!("positive graph refused {f:?}")))?;
    prop_assert!(
        findings.is_empty(),
        "positive graph demoted: {:?}",
        findings
    );
    prop_assert_eq!(labels.class, issued.class());
    prop_assert_eq!(labels.colour, issued.colour());
    prop_assert_eq!(labels.availability, issued.availability());
    prop_assert_eq!(labels.calibration, issued.calibration());
    prop_assert_eq!(&labels.taint, issued.licence().taint());
    prop_assert_eq!(labels.synthetic, issued.class() == EvidenceClass::Synthetic);
    prop_assert_eq!(
        labels.floor,
        inputs.iter().map(|i| i.class).collect::<BTreeSet<_>>()
    );
    prop_assert_eq!(&labels.restrictions, &sample.draft.session_restrictions);
    let projection = proj::encode(issued);
    let display = crate::render::faithful(issued, &projection);
    let doc = display
        .checked(issued, None)
        .map_err(|r| TestCaseError::fail(format!("faithful renderer refused: {r:?}")))?;
    let wire = serde_json::to_value(doc).unwrap();
    prop_assert_eq!(
        &wire["scope"],
        &serde_json::to_value(issued.scope()).unwrap()
    );
    prop_assert_eq!(
        &wire["features"],
        &serde_json::to_value(&projection).unwrap()
    );
    Ok(())
}

fn changed(rule: NlRule, mut graph: Sample) -> TestCaseResult {
    use NlRule::*;
    baseline(&graph)?;
    let old = graph.claim.canonical();
    graph.change(rule)?;
    let result = check_derivation(&graph.draft, &graph.inputs);
    let (computed, findings) = match result {
        Ok((labels, f)) => (Some(labels), f),
        Err(f) => (None, f),
    };
    prop_assert_eq!(
        findings.len(),
        1,
        "expected only {:?}, saw {:?}",
        rule,
        findings
    );
    let finding = &findings[0];
    prop_assert_eq!(finding.rule, rule);
    prop_assert_eq!(finding.at, graph.claim.id());
    prop_assert!(!finding.kill_epi3);
    let changed = &graph.inputs[graph.selected];
    let expected_cause = matches!(rule, Nl6 | Nl9 | Nl13 | Nl14).then_some(changed.id);
    prop_assert_eq!(finding.cause, expected_cause);
    match (code_of(rule), &finding.outcome, computed) {
        (Some(id), NlOutcome::Refuse { code, refusal }, None) => {
            let registered = RefusalCode::from_registered(id).and_then(row).unwrap();
            prop_assert_eq!(*code, id);
            prop_assert_eq!(refusal.code, registered.code);
            prop_assert_eq!(refusal.family, registered.family);
            prop_assert_eq!(refusal.binding_rule.as_str(), format!("NL-{}", rule as u8));
        }
        (
            None,
            NlOutcome::Demote {
                field,
                requested,
                computed,
            },
            Some(labels),
        ) => {
            let (name, expected) = match rule {
                Nl1 => {
                    prop_assert_eq!(labels.colour, changed.colour);
                    ("colour", format!("{:?}", changed.colour))
                }
                Nl2 => {
                    prop_assert_eq!(labels.class, EvidenceClass::Derived);
                    prop_assert!(labels.floor.contains(&changed.class));
                    ("class", "Derived".to_owned())
                }
                Nl4 => {
                    prop_assert_eq!(labels.calibration, CalibrationStatus::Unearned);
                    ("calibration", "Unearned".to_owned())
                }
                Nl5 => {
                    prop_assert_eq!(labels.availability, Availability::Stale);
                    ("availability", "Stale".to_owned())
                }
                _ => return Err(TestCaseError::fail("unexpected demotion")),
            };
            prop_assert_eq!(*field, name);
            prop_assert_ne!(requested, computed);
            prop_assert_eq!(computed, &expected);
        }
        wrong => return Err(TestCaseError::fail(format!("wrong disposition {wrong:?}"))),
    }
    prop_assert_eq!(graph.claim.canonical(), old);
    Ok(())
}

pub fn campaign(rule: NlRule) -> Result<(), String> {
    generator::run(rule, |graph| changed(rule, graph))
}

/// More than one refused antecedent must still be inspected after a
/// legitimate fallback for the first. This regression uses a second code.
#[test]
fn fallback_does_not_clear_another_refused_parent() {
    use NlRule::*;
    let mut graph = generator::example(Nl6);
    let other = (graph.selected + 1) % graph.inputs.len();
    graph.inputs[other].refused = code_of(Nl13);
    let cause = graph.inputs[other].id;
    let a = check_derivation(&graph.draft, &graph.inputs).unwrap_err();
    graph.inputs.reverse();
    let b = check_derivation(&graph.draft, &graph.inputs).unwrap_err();
    assert_eq!(a, b);
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].cause, Some(cause));
    assert!(matches!(&a[0].outcome,NlOutcome::Refuse{code,..} if Some(*code)==code_of(Nl13)));
    eprintln!("independent fallback did not clear {}", cause.digest());
}

#[test]
fn synthetic_in_the_floor_is_still_synthetic() {
    let mut graph = generator::example(NlRule::Nl9);
    let input = &mut graph.inputs[graph.selected];
    input.class = EvidenceClass::Derived;
    input.synthetic = false;
    let result = check_derivation(&graph.draft, &graph.inputs).unwrap();
    eprintln!(
        "synthetic origin from the inherited floor {:?}",
        result.0.class
    );
    assert_eq!(result.0.class, EvidenceClass::Synthetic);
    assert!(result.0.synthetic && result.1.is_empty());
}
