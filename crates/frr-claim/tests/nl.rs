//! BD-0021.1 tests 1–21: one planted violation and one control per rule, the rule-implication and
//! renderer checks, the outcome table against the refusal registry, determinism and purity.

use std::collections::BTreeSet;

use frr_claim::nl::*;
use frr_claim::scope::{
    About, Availability, BoundWitnessRef, CalibrationStatus, EvidenceClass, EvidenceColour,
    QualificationRef, VerificationRef,
};
use frr_claim::value::KnowledgeState;
use frr_core::Blake3;
use frr_core::ids::ClaimId;
use frr_core::lane::{LicenceLane, PrivateScope, SrcId, Taint};

fn h(n: u8) -> Blake3 {
    Blake3::hash(&[n])
}

fn cid(n: u8) -> ClaimId {
    ClaimId::from_digest(h(n))
}

fn verified(n: u8) -> EvidenceColour {
    EvidenceColour::Verified {
        witness: VerificationRef::from_digest(h(n)),
    }
}

fn validated(n: u8) -> EvidenceColour {
    EvidenceColour::Validated {
        receipt: QualificationRef::new(h(n), 1),
    }
}

fn input(n: u8) -> ClosureInput {
    ClosureInput {
        id: cid(n),
        colour: verified(n),
        class: EvidenceClass::Measured,
        floor: BTreeSet::new(),
        availability: Availability::Current,
        calibration: CalibrationStatus::Unearned,
        synthetic: false,
        taint: Taint::default(),
        refused: None,
        restrictions: BTreeSet::new(),
        basis: InputBasis::Ordinary,
        activity: None,
    }
}

fn own_scope() -> ReceiptScope {
    ReceiptScope {
        family: h(201),
        scope: h(202),
        method: h(203),
        outcome: h(204),
    }
}

/// A draft that asks for nothing the closure does not give.
fn draft() -> DerivationDraft {
    DerivationDraft {
        id: cid(100),
        about: About::Record,
        requested_colour: EvidenceColour::Unrated,
        requested_class: EvidenceClass::Derived,
        requested_availability: Availability::Current,
        requested_calibration: CalibrationStatus::Unearned,
        scope_qualification: None,
        attestation: None,
        refused_input: None,
        adjudication: None,
        coverage_model: None,
        session_restrictions: BTreeSet::new(),
        audience: BTreeSet::new(),
        calibration_source: CalibrationSource::Ledger,
        calibration_receipt: None,
        own_scope: own_scope(),
        offered_as_reported_real: false,
        valid_time: None,
        restamped_activity: None,
        read_capabilities: vec![],
        output_lane: LicenceLane::Private,
        shares: None,
        geographic_output: false,
        consequential_use: false,
        fit: vec![],
        confirm: vec![],
    }
}

fn ok(d: &DerivationDraft, c: &[ClosureInput]) -> (CheckedLabels, Vec<NlFinding>) {
    check_derivation(d, c).unwrap_or_else(|f| panic!("expected acceptance, got {f:?}"))
}

/// The single refusal a draft gets, as (rule, code).
fn refusals(d: &DerivationDraft, c: &[ClosureInput]) -> Vec<(NlRule, u16)> {
    match check_derivation(d, c) {
        Err(f) => f
            .into_iter()
            .filter_map(|x| match x.outcome {
                NlOutcome::Refuse { code, .. } => Some((x.rule, code)),
                NlOutcome::Demote { .. } => None,
            })
            .collect(),
        Ok(_) => vec![],
    }
}

fn demoted(f: &[NlFinding], rule: NlRule) -> bool {
    f.iter()
        .any(|x| x.rule == rule && matches!(x.outcome, NlOutcome::Demote { .. }))
}

/// Test 1: `Verified` + `Estimated` -> `Estimated`; an `About::World` result over `Verified` record
/// inputs is capped at `Validated`; `Verified` + `Validated` -> `Estimated` (HYPOTHESIS order).
#[test]
fn nl01_weakest_colour() {
    let mut e = input(2);
    e.colour = EvidenceColour::Estimated;
    assert_eq!(
        ok(&draft(), &[input(1), e]).0.colour,
        EvidenceColour::Estimated
    );
    let mut d = draft();
    d.about = About::World;
    let c = ok(&d, &[input(1)]).0.colour;
    assert!(!matches!(c, EvidenceColour::Verified { .. }), "{c:?}");
    d.scope_qualification = Some(QualificationRef::new(h(9), 1));
    assert_eq!(
        ok(&d, &[input(1)]).0.colour,
        EvidenceColour::Validated {
            receipt: QualificationRef::new(h(9), 1)
        }
    );
    let mut v = input(3);
    v.colour = validated(3);
    assert_eq!(
        ok(&draft(), &[input(1), v]).0.colour,
        EvidenceColour::Estimated
    );
    // Control: all-Verified record inputs with one witness keep it; asking for more is demoted.
    let mut same = input(4);
    same.colour = verified(1);
    assert_eq!(ok(&draft(), &[input(1), same]).0.colour, verified(1));
    let mut ask = draft();
    ask.requested_colour = verified(1);
    let mut est = input(5);
    est.colour = EvidenceColour::Estimated;
    assert!(demoted(&ok(&ask, &[est]).1, NlRule::Nl1));
}

/// Test 2: `Derived` over `Reported` and `Measured` never yields `Measured`; the floor keeps both
/// classes; terrain-derived grade is `Derived`.
#[test]
fn nl02_floor_survives() {
    let mut r = input(2);
    r.class = EvidenceClass::Reported;
    let mut d = draft();
    d.requested_class = EvidenceClass::Measured;
    let (labels, f) = ok(&d, &[input(1), r]);
    assert_eq!(labels.class, EvidenceClass::Derived);
    assert!(
        labels.floor.contains(&EvidenceClass::Reported)
            && labels.floor.contains(&EvidenceClass::Measured)
    );
    assert!(demoted(&f, NlRule::Nl2));
    let mut terrain = input(3);
    terrain.basis = InputBasis::Terrain;
    assert_eq!(ok(&d, &[terrain]).0.class, EvidenceClass::Derived);
    assert!(
        !demoted(&ok(&draft(), &[input(1)]).1, NlRule::Nl2),
        "control: asking for Derived is not a demotion"
    );
}

/// Test 3: an attestation that also raises colour -> `Refuse(RC-252)`; authority only -> accepted.
#[test]
fn nl03_attestation() {
    let mut d = draft();
    d.attestation = Some(AttestationDelta {
        authority: true,
        colour: true,
        ..AttestationDelta::default()
    });
    assert_eq!(refusals(&d, &[input(1)]), vec![(NlRule::Nl3, 252)]);
    d.attestation = Some(AttestationDelta {
        authority: true,
        ..AttestationDelta::default()
    });
    ok(&d, &[input(1)]);
}

/// Test 4: an input's `Qualified` never propagates; only a receipt for the output's own family,
/// scope, method and outcome qualifies it.
#[test]
fn nl04_calibration_local() {
    let mut q = input(1);
    q.calibration = CalibrationStatus::Qualified {
        receipt: QualificationRef::new(h(50), 1),
    };
    let mut d = draft();
    d.requested_calibration = CalibrationStatus::Qualified {
        receipt: QualificationRef::new(h(50), 1),
    };
    let (labels, f) = ok(&d, &[q.clone()]);
    assert_eq!(labels.calibration, CalibrationStatus::Unearned);
    assert!(demoted(&f, NlRule::Nl4));
    let mut foreign = own_scope();
    foreign.outcome = h(250);
    d.calibration_receipt = Some((QualificationRef::new(h(51), 1), foreign));
    assert_eq!(
        ok(&d, &[q.clone()]).0.calibration,
        CalibrationStatus::Unearned,
        "a receipt for another outcome record"
    );
    d.calibration_receipt = Some((QualificationRef::new(h(51), 1), own_scope()));
    assert_eq!(
        ok(&d, &[q]).0.calibration,
        CalibrationStatus::Qualified {
            receipt: QualificationRef::new(h(51), 1)
        }
    );
}

/// Test 5: `Stale` and `Redacted` survive; a one-sided re-assertion stays `Conflicted` and an
/// independent adjudication resolves it; non-observation needs a checked coverage model.
#[test]
fn nl05_conjunction() {
    let with = |a: Availability| {
        let mut i = input(2);
        i.availability = a;
        vec![input(1), i]
    };
    assert_eq!(
        ok(&draft(), &with(Availability::Stale)).0.availability,
        Availability::Stale
    );
    assert_eq!(
        ok(&draft(), &with(Availability::Redacted)).0.availability,
        Availability::Redacted
    );
    let mut d = draft();
    d.adjudication = Some(false);
    assert_eq!(
        ok(&d, &with(Availability::Conflicted)).0.availability,
        Availability::Conflicted
    );
    d.adjudication = Some(true);
    assert_eq!(
        ok(&d, &with(Availability::Conflicted)).0.availability,
        Availability::Current
    );
    let (none, _) = ok(&draft(), &with(Availability::NotObservable));
    assert_eq!(
        (none.availability, none.negative_evidence),
        (Availability::Unknown, false)
    );
    let mut m = draft();
    m.coverage_model = Some(h(77));
    let (neg, _) = ok(&m, &with(Availability::NotObservable));
    assert_eq!(
        (neg.availability, neg.negative_evidence),
        (Availability::Current, true)
    );
    assert!(
        demoted(&ok(&draft(), &with(Availability::Stale)).1, NlRule::Nl5),
        "asking for Current over a Stale input"
    );
}

/// Test 6: a midpoint fill for a refused input -> `Refuse(RC-253)`; a refusal two hops upstream
/// carries the antecedent's own code; a named fallback that reruns guards is accepted.
#[test]
fn nl06_absorbing() {
    let mut r = input(2);
    r.refused = Some(201);
    let mut d = draft();
    d.refused_input = Some(RefusedInputHandling::Fill);
    assert_eq!(
        refusals(&d, &[input(1), r.clone()]),
        vec![(NlRule::Nl6, 253)]
    );
    assert_eq!(
        refusals(&draft(), &[input(1), r.clone()]),
        vec![(NlRule::Nl6, 201)],
        "the antecedent's code is carried"
    );
    d.refused_input = Some(RefusedInputHandling::Fallback {
        names: cid(2),
        reruns_guards: true,
    });
    ok(&d, &[input(1), r.clone()]);
    d.refused_input = Some(RefusedInputHandling::Fallback {
        names: cid(2),
        reruns_guards: false,
    });
    assert_eq!(
        refusals(&d, &[input(1), r]),
        vec![(NlRule::Nl6, 201)],
        "a fallback that skips guards is no fallback"
    );
}

/// Test 7: a digest, a selection and a fitted parameter over a restricted session inherit the
/// restriction; release to a broader audience -> `Refuse(RC-302)`.
#[test]
fn nl07_confidentiality() {
    let mut r = input(1);
    r.restrictions = BTreeSet::from(["desk-a".to_owned()]);
    let mut d = draft();
    d.session_restrictions = BTreeSet::from(["session-7".to_owned()]);
    d.audience = BTreeSet::from(["desk-a".to_owned(), "session-7".to_owned()]);
    let labels = ok(&d, &[r.clone()]).0;
    assert_eq!(
        labels.restrictions,
        BTreeSet::from(["desk-a".to_owned(), "session-7".to_owned()])
    );
    d.audience = BTreeSet::from(["desk-a".to_owned()]);
    assert_eq!(refusals(&d, &[r]), vec![(NlRule::Nl7, 302)]);
}

/// Test 8: a caller-supplied `Qualified` status -> `Refuse(RC-845)`; the ledger-computed status is
/// accepted.
#[test]
fn nl08_caller_score() {
    let mut d = draft();
    d.calibration_source = CalibrationSource::Caller;
    d.requested_calibration = CalibrationStatus::Qualified {
        receipt: QualificationRef::new(h(60), 1),
    };
    assert_eq!(refusals(&d, &[input(1)]), vec![(NlRule::Nl8, 845)]);
    let mut l = draft();
    l.calibration_receipt = Some((QualificationRef::new(h(60), 1), own_scope()));
    l.requested_calibration = CalibrationStatus::Qualified {
        receipt: QualificationRef::new(h(60), 1),
    };
    assert!(matches!(
        ok(&l, &[input(1)]).0.calibration,
        CalibrationStatus::Qualified { .. }
    ));
}

/// Test 9: a disclosure-mirror row offered as `Reported` real data -> `Refuse(RC-254)`; a kernel KPI
/// keeps synthetic origin through two derivations.
#[test]
fn nl09_synthetic() {
    let mut s = input(1);
    s.synthetic = true;
    s.class = EvidenceClass::Synthetic;
    let mut d = draft();
    d.offered_as_reported_real = true;
    assert_eq!(refusals(&d, &[s.clone()]), vec![(NlRule::Nl9, 254)]);
    let first = ok(&draft(), &[s, input(2)]).0;
    assert!(first.synthetic && first.class == EvidenceClass::Synthetic);
    let mut hop = input(3);
    hop.synthetic = first.synthetic;
    hop.class = first.class;
    let second = ok(&draft(), &[hop, input(4)]).0;
    assert!(second.synthetic, "synthetic lineage is absorbing");
}

/// Test 10: a publication window as a validity bound -> `Refuse(RC-255)`; a re-stamp with unchanged
/// activity leaves the vintage unchanged; C-B1-01 gives [a − L, b] with the lag witness, open without.
#[test]
fn nl10_valid_time() {
    let mut d = draft();
    d.valid_time = Some(ValidTimeSource::PublicationBracket);
    assert_eq!(refusals(&d, &[input(1)]), vec![(NlRule::Nl10, 255)]);
    d.valid_time = Some(ValidTimeSource::Witnessed);
    ok(&d, &[input(1)]);
    let mut a = input(2);
    a.activity = Some(h(88));
    let mut r = draft();
    r.restamped_activity = Some(h(88));
    let (labels, f) = ok(&r, &[a]);
    assert_eq!(labels.vintage, Some(h(88)));
    assert!(demoted(&f, NlRule::Nl10));
    assert_eq!(
        transition_bound(Some(100), Some(7), Some(140)),
        TransitionBound::Closed { from: 93, to: 140 }
    );
    assert_eq!(
        transition_bound(Some(100), None, Some(140)),
        TransitionBound::Open
    );
}

/// Test 11: ShareAlike into an Open output -> `Refuse(RC-330)`; an unused readable ShareAlike
/// capability still taints (LIC-3); mixed Private + ShareAlike is accepted internally, refused Open.
#[test]
fn nl11_sharealike() {
    let sa = Taint::new(BTreeSet::new(), true, BTreeSet::new());
    let mut i = input(1);
    i.taint = sa.clone();
    let mut d = draft();
    d.output_lane = LicenceLane::Open;
    assert_eq!(refusals(&d, &[i]), vec![(NlRule::Nl11, 330)]);
    let mut unused = draft();
    unused.output_lane = LicenceLane::Open;
    unused.read_capabilities = vec![sa.clone()];
    assert_eq!(
        refusals(&unused, &[input(2)]),
        vec![(NlRule::Nl11, 330)],
        "a readable but unused ShareAlike capability"
    );
    let private = Taint::new(
        BTreeSet::new(),
        false,
        BTreeSet::from([PrivateScope::Internal(SrcId::new("SRC-US-001").unwrap())]),
    );
    let mut mixed = input(3);
    mixed.taint = private.join(&sa);
    let internal = ok(&draft(), &[mixed.clone()]).0;
    assert!(internal.taint.share_alike());
    let mut open = draft();
    open.output_lane = LicenceLane::Open;
    assert_eq!(refusals(&open, &[mixed]), vec![(NlRule::Nl11, 330)]);
    let mut clean = draft();
    clean.output_lane = LicenceLane::Open;
    ok(&clean, &[input(4)]);
}

/// Test 12: shared-track operator shares without independent support -> `Refuse(RC-202)`; with it,
/// accepted; NEI fuel offered as operator shares -> refused.
#[test]
fn nl12_shares() {
    let mut d = draft();
    d.shares = Some(ShareRequest {
        shared_track: true,
        independent_support: false,
    });
    assert_eq!(refusals(&d, &[input(1)]), vec![(NlRule::Nl12, 202)]);
    d.shares = Some(ShareRequest {
        shared_track: true,
        independent_support: true,
    });
    ok(&d, &[input(1)]);
    let mut fuel = input(2);
    fuel.basis = InputBasis::NeiInventoryFuel;
    assert_eq!(refusals(&d, &[fuel]), vec![(NlRule::Nl12, 202)]);
}

/// Test 13: Form 55 system series joined to an HQ county -> `Refuse(RC-201)`; the native system x
/// month Claim is kept.
#[test]
fn nl13_form55() {
    let mut f55 = input(1);
    f55.basis = InputBasis::Form55SystemMonth;
    let mut d = draft();
    d.geographic_output = true;
    assert_eq!(refusals(&d, &[f55.clone()]), vec![(NlRule::Nl13, 201)]);
    ok(&draft(), &[f55]);
}

/// Test 14: an ETT-sourced OSM tag in a fitting closure is refused (RC-210 carried through); an
/// admitted physical tag stays ShareAlike.
#[test]
fn nl14_excluded_tag() {
    let mut ett = input(1);
    ett.basis = InputBasis::ExcludedSourceTag;
    let mut d = draft();
    d.consequential_use = true;
    assert_eq!(refusals(&d, &[ett]), vec![(NlRule::Nl14, 210)]);
    let mut physical = input(2);
    physical.taint = Taint::new(BTreeSet::new(), true, BTreeSet::new());
    assert!(ok(&d, &[physical]).0.taint.share_alike());
}

fn slice(s: u8, lineage: &[u8]) -> SliceUse {
    SliceUse {
        slice: h(s),
        lineage: lineage.iter().map(|n| h(*n)).collect(),
    }
}

/// Test 15: a mirror of a fit slice offered as validation -> `Refuse(RC-256)`; a rekeyed copy batch is
/// the same lineage group; an independent slice is accepted.
#[test]
fn nl15_roles() {
    let mut d = draft();
    d.fit = vec![slice(1, &[10, 11])];
    d.confirm = vec![slice(2, &[11])];
    assert_eq!(
        refusals(&d, &[input(1)]),
        vec![(NlRule::Nl15, 256)],
        "mirror sharing upstream 11"
    );
    d.confirm = vec![slice(3, &[10])];
    assert_eq!(
        refusals(&d, &[input(1)]),
        vec![(NlRule::Nl15, 256)],
        "rekeyed copy batch"
    );
    d.confirm = vec![slice(4, &[20])];
    ok(&d, &[input(1)]);
}

fn view(refused: bool, availability: Availability, redactions: bool) -> ClaimView {
    ClaimView {
        id: cid(1),
        refused,
        availability,
        has_redactions: redactions,
    }
}

fn faithful() -> RenderedProjection {
    RenderedProjection {
        claim: cid(1),
        value_shown: true,
        scope_shown: true,
        availability_shown: Availability::Current,
        leaked_in_counts: false,
        leaked_in_explanation: false,
        leaked_in_repair_hint: false,
    }
}

/// Test 16: a renderer that prints a number for a `Refused` Claim -> `Refuse(RC-257)`, finding NL-6,
/// KILL-EPI-3 trigger recorded.
#[test]
fn render_refusal_value() {
    let f = check_rendering(&faithful(), &view(true, Availability::Current, false));
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule, NlRule::Nl6);
    assert!(matches!(f[0].outcome, NlOutcome::Refuse { code: 257, .. }));
    assert!(f[0].kill_epi3);
    let mut no_value = faithful();
    no_value.value_shown = false;
    assert!(check_rendering(&no_value, &view(true, Availability::Current, false)).is_empty());
}

/// Test 17: a dropped scope, a fresher availability, and a redaction leak in a count, an explanation
/// and a repair hint are each `Refuse(RC-257)`; the faithful projection has no finding.
#[test]
fn render_four_conditions() {
    let code = |f: &[NlFinding]| {
        f.iter()
            .map(|x| matches!(x.outcome, NlOutcome::Refuse { code: 257, .. }))
            .collect::<Vec<_>>()
    };
    let mut p = faithful();
    p.scope_shown = false;
    assert_eq!(
        code(&check_rendering(
            &p,
            &view(false, Availability::Current, false)
        )),
        vec![true]
    );
    assert_eq!(
        code(&check_rendering(
            &faithful(),
            &view(false, Availability::Stale, false)
        )),
        vec![true]
    );
    for leak in 0..3 {
        let mut p = faithful();
        match leak {
            0 => p.leaked_in_counts = true,
            1 => p.leaked_in_explanation = true,
            _ => p.leaked_in_repair_hint = true,
        }
        assert_eq!(
            code(&check_rendering(
                &p,
                &view(false, Availability::Current, true)
            )),
            vec![true],
            "leak {leak}"
        );
    }
    assert!(check_rendering(&faithful(), &view(false, Availability::Current, true)).is_empty());
}

/// Test 18: the §236.0(d)(2) speed-rule fixture with its continuation exception yields `Bounded` with
/// premises; recording it as `Measured` is demoted; an inference without its regime version is refused.
#[test]
fn rule_implication_bounded() {
    let r = RuleInference {
        id: cid(30),
        regime_version: Some(h(31)),
        speed_semantics: "maximum authorized speed".into(),
        exceptions: vec!["§236.0(d)(2) approved continuation".into()],
        witness: BoundWitnessRef::from_digest(h(32)),
        requested_class: EvidenceClass::Measured,
    };
    let (b, f) = rule_implication(&r).unwrap();
    assert_eq!(
        b.knowledge,
        KnowledgeState::Bounded(BoundWitnessRef::from_digest(h(32)))
    );
    assert_eq!(b.class, EvidenceClass::Derived);
    assert_eq!(
        b.premises.2,
        vec!["§236.0(d)(2) approved continuation".to_owned()]
    );
    assert!(demoted(&f, NlRule::RuleImplication));
    let mut no_regime = r;
    no_regime.regime_version = None;
    let e = rule_implication(&no_regime).unwrap_err();
    assert!(matches!(e.outcome, NlOutcome::Refuse { .. }));
}

/// Test 19: every refusing row resolves to an active registry row of the family the table names; a
/// planted unregistered code fails the same check.
#[test]
fn nl_codes_registered() {
    use frr_core::refusal::{RefusalCode, row};
    let check = |code: u16, family: &str| {
        RefusalCode::from_registered(code)
            .and_then(row)
            .is_some_and(|r| format!("{:?}", r.family) == family)
    };
    for (rule, code, family) in OUTCOMES {
        if let Some(c) = code {
            assert!(check(c, family), "{rule:?} -> RC-{c} ({family})");
        }
    }
    assert_eq!(code_of(NlRule::Nl12), Some(202), "RC-202 is the NL-12 code");
    assert!(!check(299, "Evidence"), "a planted unregistered code fails");
    assert!(!check(252, "Authority"), "a planted wrong family fails");
}

/// Test 20: the same closure checked twice gives equal findings, in rule order.
#[test]
fn nl_determinism() {
    let mut d = draft();
    d.output_lane = LicenceLane::Open;
    d.offered_as_reported_real = true;
    d.attestation = Some(AttestationDelta {
        colour: true,
        ..AttestationDelta::default()
    });
    let mut s = input(1);
    s.synthetic = true;
    s.taint = Taint::new(BTreeSet::new(), true, BTreeSet::new());
    let a = check_derivation(&d, &[s.clone(), input(2)]).unwrap_err();
    let b = check_derivation(&d, &[s, input(2)]).unwrap_err();
    assert_eq!(a, b);
    let rules: Vec<NlRule> = a.iter().map(|x| x.rule).collect();
    let mut sorted = rules.clone();
    sorted.sort();
    assert_eq!(rules, sorted);
    assert!(
        rules.contains(&NlRule::Nl3)
            && rules.contains(&NlRule::Nl9)
            && rules.contains(&NlRule::Nl11)
    );
}

/// Test 21: frr-claim still depends on frr-core (and serde) only, and the module reads no clock or file.
#[test]
fn nl_purity() {
    let manifest = include_str!("../Cargo.toml");
    let deps = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap()
        .split("\n[")
        .next()
        .unwrap();
    let names: Vec<&str> = deps
        .lines()
        .filter_map(|l| l.split(['.', ' ', '=']).next())
        .filter(|n| !n.is_empty())
        .collect();
    assert_eq!(names, vec!["frr-core", "serde"]);
    let src = include_str!("../src/nl.rs");
    for banned in [
        "std::fs",
        "std::time",
        "SystemTime",
        "Instant",
        "std::env",
        "std::net",
        "std::process",
    ] {
        assert!(!src.contains(banned), "{banned}");
    }
}
