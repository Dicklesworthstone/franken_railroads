//! Each value is a content-addressed graph. Shrinking reduces the number
//! of required parents, quantity, credentials, and choice of changed edge.
use crate::graph::Graph;
use frr_claim::{nl::*, *};
use frr_core::{ContentHash, lane::Taint};
use proptest::{
    collection::vec,
    prelude::*,
    test_runner::{
        Config, RngAlgorithm, TestCaseError, TestCaseResult, TestError, TestRng, TestRunner,
    },
};
use std::{cell::Cell, collections::BTreeSet, fmt};

pub const CASES: u32 = 256;

// Stable across widths and hosts. One stream per rule, including the renderer.
fn seed(rule: NlRule) -> [u8; 32] {
    let mut bytes = [0_u8; 32];
    bytes[..8].copy_from_slice(b"PO-EPI-5");
    bytes[8] = rule as u8;
    bytes
}
fn runner(rule: NlRule) -> TestRunner {
    let config = Config {
        cases: CASES,
        max_shrink_iters: 1024,
        failure_persistence: None,
        ..Config::default()
    };
    TestRunner::new_with_rng(
        config,
        TestRng::from_seed(RngAlgorithm::ChaCha, &seed(rule)),
    )
}

#[derive(Debug, Clone)]
struct Choices {
    salt: u32,
    parent: u8,
    sources: Vec<(i16, u8)>,
    variant: u8,
}

pub struct Sample {
    choices: Choices,
    pub claim: Claim<i64>,
    pub draft: DerivationDraft,
    pub inputs: Vec<ClosureInput>,
    pub selected: usize,
}

impl fmt::Debug for Sample {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sample")
            .field("choices", &self.choices)
            .field("claim", &self.claim.id())
            .field("selected", &self.selected)
            .finish()
    }
}

fn graphs(rule: NlRule) -> impl Strategy<Value = Sample> {
    (
        any::<u32>(),
        any::<u8>(),
        vec((any::<i16>(), 0_u8..5), 2..8),
        0_u8..12,
    )
        .prop_map(move |(salt, parent, sources, variant)| {
            build(
                rule,
                Choices {
                    salt,
                    parent,
                    sources,
                    variant,
                },
            )
        })
}

fn build(rule: NlRule, choices: Choices) -> Sample {
    use NlRule::*;
    let mut graph = Graph::new();
    let selected = usize::from(choices.parent) % choices.sources.len();
    let key = |pos: usize| {
        let mut bytes = choices.salt.to_be_bytes().to_vec();
        bytes.extend((pos as u64).to_be_bytes());
        ContentHash::hash(&bytes)
    };
    let weak = choices.variant % 2 == 1 && rule != Nl8;
    let colour = if weak {
        EvidenceColour::Estimated
    } else {
        EvidenceColour::Verified {
            witness: VerificationRef::from_digest(key(30)),
        }
    };
    let qualification = QualificationRef::new(key(31), 1);
    let refused = || {
        ClaimValue::Refused(*claim::registered_refusal_by_code(
            code_of(Nl12).unwrap(),
            "operator attribution unsupported",
            "NL-12",
        ))
    };
    let mut parents = Vec::new();
    let mut sum = 0;
    for (n, &(quantity, basis)) in choices.sources.iter().enumerate() {
        let amount = i64::from(quantity);
        sum += amount;
        let chosen = n == selected;
        let value = if rule == Nl6 && chosen {
            refused()
        } else {
            ClaimValue::Exact(amount)
        };
        let leaf = graph.leaf(key(n), value, |req| {
            req.class = if rule == Nl9 && chosen {
                EvidenceClass::Synthetic
            } else {
                [
                    EvidenceClass::Reported,
                    EvidenceClass::Measured,
                    EvidenceClass::Imputed,
                    EvidenceClass::Estimated,
                    EvidenceClass::Assumed,
                ][usize::from(basis)]
            };
            req.colour = colour;
            if rule == Nl4 && chosen {
                req.calibration = CalibrationStatus::Qualified {
                    receipt: qualification,
                };
            }
        });
        parents.push(leaf);
    }
    let refs = parents.iter().collect::<Vec<_>>();
    let value = if rule == Nl6 {
        refused()
    } else {
        ClaimValue::Exact(sum)
    };
    let mut request = graph.request(&refs, value);
    if rule == Nl8 {
        request.scope_qualification = Some(qualification);
        request.calibration = CalibrationStatus::Qualified {
            receipt: qualification,
        };
    }
    let claim = Claim::derive(request, &refs, &graph.evidence).unwrap();
    let inputs: Vec<_> = parents
        .iter()
        .map(|c| ClosureInput {
            id: c.id(),
            colour: c.colour(),
            class: c.class(),
            floor: [c.class()].into(),
            availability: c.availability(),
            calibration: c.calibration(),
            synthetic: c.class() == EvidenceClass::Synthetic,
            taint: c.licence().taint().clone(),
            refused: c.refusal_codes().first().map(|v| v.raw()),
            restrictions: BTreeSet::new(),
            basis: InputBasis::Ordinary,
            activity: Some(c.provenance().sources()[0].digest()),
        })
        .collect();
    let scope = ReceiptScope {
        family: key(21),
        scope: key(22),
        method: key(23),
        outcome: key(24),
    };
    let slice = |index: usize| SliceUse {
        slice: inputs[index].id.digest(),
        lineage: [key(index)].into(),
    };
    let session: BTreeSet<_> = [format!("desk-{}", choices.salt)].into();
    let draft = DerivationDraft {
        id: claim.id(),
        about: About::Record,
        requested_colour: colour,
        requested_class: claim.class(),
        requested_availability: Availability::Current,
        requested_calibration: claim.calibration(),
        scope_qualification: None,
        attestation: Some(AttestationDelta {
            authority: true,
            ..Default::default()
        }),
        refused_input: (rule == Nl6).then_some(RefusedInputHandling::Fallback {
            names: inputs[selected].id,
            reruns_guards: true,
        }),
        adjudication: None,
        coverage_model: None,
        session_restrictions: session.clone(),
        audience: session,
        calibration_source: CalibrationSource::Ledger,
        calibration_receipt: (rule == Nl8).then_some((qualification, scope.clone())),
        own_scope: scope,
        offered_as_reported_real: false,
        valid_time: Some(ValidTimeSource::Witnessed),
        restamped_activity: None,
        read_capabilities: vec![Taint::default()],
        output_lane: claim.licence().lane(),
        shares: Some(ShareRequest {
            shared_track: true,
            independent_support: true,
        }),
        geographic_output: true,
        consequential_use: true,
        fit: vec![slice(selected)],
        confirm: vec![slice((selected + 1) % inputs.len())],
    };
    Sample {
        choices,
        claim,
        draft,
        inputs,
        selected,
    }
}

impl Sample {
    /// Change only the field named by the rule. Other permissions, evidence
    /// IDs, roles, and the issued body remain fixed for the paired check.
    pub fn change(&mut self, rule: NlRule) {
        use NlRule::*;
        let input = &mut self.inputs[self.selected];
        let d = &mut self.draft;
        match rule {
            Nl1 => {
                input.colour = if input.colour == EvidenceColour::Estimated {
                    EvidenceColour::Unrated
                } else {
                    EvidenceColour::Estimated
                }
            }
            Nl2 => d.requested_class = EvidenceClass::Measured,
            Nl3 => {
                let delta = d.attestation.as_mut().unwrap();
                match self.choices.variant % 3 {
                    0 => delta.colour = true,
                    1 => delta.class = true,
                    _ => delta.support = true,
                }
            }
            Nl4 => d.requested_calibration = input.calibration,
            Nl5 => input.availability = Availability::Stale,
            Nl6 => d.refused_input = Some(RefusedInputHandling::Fill),
            Nl7 => d.audience.clear(),
            Nl8 => d.calibration_source = CalibrationSource::Caller,
            Nl9 => d.offered_as_reported_real = true,
            Nl10 => d.valid_time = Some(ValidTimeSource::PublicationBracket),
            Nl11 => d.read_capabilities[0] = Taint::new(BTreeSet::new(), true, BTreeSet::new()),
            Nl12 => d.shares.as_mut().unwrap().independent_support = false,
            Nl13 => input.basis = InputBasis::Form55SystemMonth,
            Nl14 => input.basis = InputBasis::ExcludedSourceTag,
            Nl15 => {
                d.confirm[0]
                    .lineage
                    .insert(*d.fit[0].lineage.first().unwrap());
            }
            RuleImplication | Render => panic!("not a derivation case"),
        }
    }
}

pub fn run(rule: NlRule, check: impl Fn(Sample) -> TestCaseResult) {
    let count = Cell::new(0);
    let min = Cell::new(usize::MAX);
    let max = Cell::new(0);
    eprintln!(
        "PO-EPI-5 {rule:?} ChaCha seed={:02x?} cases={CASES}",
        seed(rule)
    );
    runner(rule)
        .run(&graphs(rule), |graph| {
            let n = graph.inputs.len();
            min.set(min.get().min(n));
            max.set(max.get().max(n));
            check(graph)?;
            count.set(count.get() + 1);
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{rule:?} seed={:02x?} {failure}", seed(rule)));
    assert_eq!(count.get(), CASES);
    assert_eq!((min.get(), max.get()), (2, 7));
    eprintln!(
        "{rule:?}: {} accepted graphs with 2–7 required inputs",
        count.get()
    );
}

/// Deliberately check the false proposition that a mirror is independent.
/// The runner must return the smallest two-source counterexample, and a
/// fresh runner must produce identical original and minimal Claim bytes.
pub fn replay() {
    use std::cell::RefCell;
    let shrink = || {
        let trace = RefCell::new(Vec::new());
        let rule = NlRule::Nl15;
        let failure = runner(rule).run(&graphs(rule), |mut sample| {
            sample.change(rule);
            let d = &sample.draft;
            trace
                .borrow_mut()
                .push(sample.claim.canonical().body().to_owned());
            if role_overlaps(&d.fit, &d.confirm).is_empty() {
                Ok(())
            } else {
                Err(TestCaseError::fail("mirrored target"))
            }
        });
        let Err(TestError::Fail(reason, minimal)) = failure else {
            panic!("expected mirror counterexample")
        };
        assert_eq!(reason.to_string(), "mirrored target");
        assert_eq!(minimal.inputs.len(), 2);
        assert!(trace.borrow().len() > 1);
        eprintln!(
            "shrank {} graphs to two inputs, claim {}",
            trace.borrow().len(),
            minimal.claim.id().digest()
        );
        (trace.into_inner(), minimal.claim.canonical())
    };
    assert_eq!(shrink(), shrink());
}

pub fn example(rule: NlRule) -> Sample {
    use proptest::strategy::ValueTree;
    graphs(rule).new_tree(&mut runner(rule)).unwrap().current()
}
