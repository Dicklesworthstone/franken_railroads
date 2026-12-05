//! BD-0021.2 unit tests 1–17 and 19 for `frr-claim::lint` (test 18, the expected-red marker's
//! retirement, lives with the week-one harness in `frr-harness`).

use frr_claim::lint::*;
use frr_claim::scope::GuaranteeKind;
use frr_core::Blake3;
use frr_core::gauge_wire::{ClaimType, PublicLeg};
use frr_core::lane::PartnerId;

fn pop(n: u8) -> Blake3 {
    Blake3::hash(&[n])
}

fn public(display: Option<ClaimType>) -> ClaimLintView {
    ClaimLintView {
        location: "receipts/r1.json".into(),
        partner_scope: None,
        display_kind: display,
        population: pop(1),
    }
}

fn resolved(kind: Option<ClaimType>) -> ResolvedView {
    ResolvedView {
        kind,
        binding: None,
        population: pop(1),
    }
}

fn allowlist() -> Allowlist {
    Allowlist {
        row: vec![AllowRow {
            case: "b_bookkeeping".into(),
            context: "FA settlement".into(),
            location: "docs/fa/settlement.md#books".into(),
            check_kind: AllowedKind::Integrity,
        }],
    }
}

fn ctx(location: &str, resolved: Option<ClaimType>) -> TextContext {
    TextContext {
        location: location.into(),
        attached_to_claim: true,
        public_support: true,
        resolved,
        verified_partner: false,
    }
}

const REC: ClaimType = ClaimType::Reconciliation {
    partner: PartnerId::new(7),
};

/// Test 1: a public parity Claim whose check resolves to `Reconciliation` -> finding; relabel parity.
#[test]
fn public_reconciliation_kind_fails() {
    let f = lint_claim(&public(Some(REC)), &resolved(Some(REC)));
    assert_eq!(f.len(), 1);
    assert_eq!(
        (f[0].rule, f[0].relabel.as_str()),
        (LintRule::ClaimType, "parity")
    );
    assert!(
        lint_claim(
            &public(Some(ClaimType::Parity)),
            &resolved(Some(ClaimType::Parity))
        )
        .is_empty()
    );
}

/// Test 2: "holdout reconciled within 3%" for a public holdout -> finding; relabel validated (scoped).
#[test]
fn holdout_reconciled_wording_fails() {
    let k = Some(ClaimType::ValidatedScoped(PublicLeg::Holdout));
    let f = lint_text(
        &ctx("templates/holdout.md#summary", k),
        "holdout reconciled within 3%",
        &allowlist(),
    );
    assert_eq!(f.len(), 1);
    assert_eq!(
        (f[0].rule, f[0].relabel.as_str()),
        (LintRule::Wording, "validated (scoped)")
    );
}

/// Test 3: an FA settlement receipt "reconciles the two books" with an Integrity check at its
/// allowlisted location passes (ID-40 case (b) control).
#[test]
fn bookkeeping_control_passes() {
    assert!(
        lint_text(
            &ctx("docs/fa/settlement.md#books", None),
            "This step reconciles the two books.",
            &allowlist()
        )
        .is_empty()
    );
}

/// Test 4: the same wording at a location not allowlisted fails; at the allowlisted location with a
/// resolved `Parity` kind it fails too.
#[test]
fn allowlist_needs_location_and_kind() {
    let text = "This step reconciles the two books.";
    assert_eq!(
        lint_text(&ctx("docs/fa/other.md#books", None), text, &allowlist()).len(),
        1
    );
    assert_eq!(
        lint_text(
            &ctx("docs/fa/settlement.md#books", Some(ClaimType::Parity)),
            text,
            &allowlist()
        )
        .len(),
        1
    );
}

/// Test 5: a partner receipt with a verified binding passes; with a wrong agreement revision the
/// `Reconciliation` does not resolve.
#[test]
fn partner_binding_must_verify() {
    let scope = PartnerBinding {
        partner: PartnerId::new(7),
        agreement_revision: 3,
    };
    let view = ClaimLintView {
        partner_scope: Some(scope.clone()),
        display_kind: Some(REC),
        ..public(None)
    };
    let ok = ResolvedView {
        binding: Some(scope.clone()),
        ..resolved(Some(REC))
    };
    assert!(lint_claim(&view, &ok).is_empty());
    let partner_text = TextContext {
        public_support: false,
        verified_partner: reconciliation_resolves(&view, &ok),
        ..ctx("receipts/p.json#summary", Some(REC))
    };
    assert!(
        lint_text(
            &partner_text,
            "agrees with partner records within 2% on support S; reconciled",
            &allowlist()
        )
        .is_empty()
    );
    let wrong = ResolvedView {
        binding: Some(PartnerBinding {
            agreement_revision: 2,
            ..scope
        }),
        ..resolved(Some(REC))
    };
    assert!(!reconciliation_resolves(&view, &wrong));
    assert!(
        lint_claim(&view, &wrong)
            .iter()
            .any(|f| f.rule == LintRule::ClaimType)
    );
}

/// Test 6: a parity receipt shown as prospective -> finding.
#[test]
fn parity_shown_as_prospective_fails() {
    let f = lint_claim(
        &public(Some(ClaimType::ValidatedScoped(PublicLeg::Prospective))),
        &resolved(Some(ClaimType::Parity)),
    );
    assert_eq!(f.len(), 1);
    assert_eq!(
        (f[0].rule, f[0].relabel.as_str()),
        (LintRule::ReceiptResolution, "parity")
    );
}

/// Test 7: a valid receipt for a different reporting population -> finding.
#[test]
fn different_population_fails() {
    let mut r = resolved(Some(ClaimType::Parity));
    r.population = pop(2);
    let f = lint_claim(&public(Some(ClaimType::Parity)), &r);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule, LintRule::ReceiptResolution);
}

fn render(kind: GuaranteeKind, text: &str) -> GuaranteeRendering {
    GuaranteeRendering {
        location: "templates/g.md#v".into(),
        kind,
        text: text.into(),
        qualifier_named: true,
        sensitivity_domain: false,
        witness: false,
        bounds_only: false,
        point_shown: false,
    }
}

/// Test 8: a 0.5-nat sensitivity domain worded "68% confidence" -> finding (DR suite case 1's wording).
#[test]
fn sensitivity_domain_as_confidence_fails() {
    let mut r = render(
        GuaranteeKind::ModelConditional,
        "under the prior of world W the loss is 0.5 nat (68% confidence)",
    );
    r.sensitivity_domain = true;
    assert!(
        lint_guarantee(&r)
            .iter()
            .any(|f| f.relabel == "sensitivity domain")
    );
}

/// Test 9: a renderer filling a missing point for a bounds-only `AmountResult` -> finding (DR suite
/// case 13's wording).
#[test]
fn bounds_only_point_fails() {
    let mut r = render(
        GuaranteeKind::DeterministicEnclosure,
        "the amount lies within [10, 20] over the stated domain; midpoint 15",
    );
    r.bounds_only = true;
    r.point_shown = true;
    assert!(
        lint_guarantee(&r)
            .iter()
            .any(|f| f.relabel == "bounds only")
    );
    r.point_shown = false;
    assert!(lint_guarantee(&r).is_empty());
}

/// Test 10: an enforced reservation worded "cannot lose more than" -> finding; "is reserved up to"
/// passes.
#[test]
fn policy_bound_wording() {
    assert_eq!(
        lint_guarantee(&render(
            GuaranteeKind::PolicyBound,
            "the desk cannot lose more than $2M"
        ))
        .len(),
        1
    );
    assert!(
        lint_guarantee(&render(
            GuaranteeKind::PolicyBound,
            "exposure is reserved up to $2M"
        ))
        .is_empty()
    );
}

/// Test 11: two equal intervals, one `DeterministicEnclosure` and one `ModelConditional`, rendered
/// identically -> finding.
#[test]
fn equal_values_different_kinds_render_differently() {
    let a = render(GuaranteeKind::DeterministicEnclosure, "[4, 6]");
    let b = render(GuaranteeKind::ModelConditional, "[4, 6]");
    assert_eq!(lint_equal_values(&a, &b).len(), 1);
    let b2 = render(GuaranteeKind::ModelConditional, "[4, 6] in the model M3");
    assert!(lint_equal_values(&a, &b2).is_empty());
}

/// Test 12: a witness rendered as a checked bound -> finding.
#[test]
fn witness_as_bound_fails() {
    let mut r = render(
        GuaranteeKind::ExactIdentity,
        "the delay is bounded: it lies within 5 min",
    );
    r.witness = true;
    assert!(lint_guarantee(&r).iter().any(|f| f.relabel == "witness"));
}

/// Test 13: a Claim with `EmpiricalValidation` and `ModelConditional` bases that headlines the
/// stronger -> finding; headlining the weaker and listing both passes.
#[test]
fn headline_the_weakest() {
    let bases = [
        GuaranteeKind::EmpiricalValidation,
        GuaranteeKind::ModelConditional,
    ];
    assert_eq!(
        lint_headline("c#h", &bases, GuaranteeKind::EmpiricalValidation, &bases).len(),
        1
    );
    assert!(lint_headline("c#h", &bases, GuaranteeKind::ModelConditional, &bases).is_empty());
    assert_eq!(
        lint_headline("c#h", &bases, GuaranteeKind::ModelConditional, &bases[1..]).len(),
        1,
        "every basis is reported"
    );
}

/// Test 14: `StatisticalCoverage` "at level 0.9" without its target, and `ModelConditional` "in the
/// model" without naming the model or world -> each finding.
#[test]
fn qualifiers_named() {
    for (k, t) in [
        (GuaranteeKind::StatisticalCoverage, "at level 0.9"),
        (GuaranteeKind::ModelConditional, "in the model"),
    ] {
        let mut r = render(k, t);
        r.qualifier_named = false;
        assert_eq!(lint_guarantee(&r).len(), 1, "{k:?}");
        r.qualifier_named = true;
        assert!(lint_guarantee(&r).is_empty(), "{k:?} with its qualifier");
    }
}

/// Test 15: "RECONCILED", "Reconciles" and "reconciling" on a public Claim each fail;
/// "irreconcilable" in prose outside a Claim context does not.
#[test]
fn case_and_inflection() {
    for w in ["RECONCILED", "Reconciles", "reconciling", "Reconciliation"] {
        assert_eq!(
            lint_text(
                &ctx("t.md#x", Some(ClaimType::Parity)),
                &format!("the series {w} with the panel"),
                &allowlist()
            )
            .len(),
            1,
            "{w}"
        );
    }
    assert!(reconcile_stems("an irreconcilable difference").is_empty());
    let prose = TextContext {
        attached_to_claim: false,
        ..ctx("docs/notes.md#x", None)
    };
    assert!(lint_text(&prose, "an irreconcilable difference", &allowlist()).is_empty());
}

/// Test 16: a row for `docs/fa/settlement.md#books` does not cover `docs/fa/settlement-public.md`
/// (mutant `mut-lint-allowlist-prefix`).
#[test]
fn allowlist_exactness() {
    let f = lint_text(
        &ctx("docs/fa/settlement-public.md#books", None),
        "reconciles the two books",
        &allowlist(),
    );
    assert_eq!(f.len(), 1);
    assert!(
        lint_text(
            &ctx("docs/fa/settlement.md#books", None),
            "reconciles the two books",
            &allowlist()
        )
        .is_empty()
    );
}

/// Test 17: a renderer whose displayed claim type differs from the resolved one -> finding (mutant
/// `mut-lint-trust-display-kind`).
#[test]
fn display_copy_differs() {
    let f = lint_claim(
        &public(Some(ClaimType::KnownAnswer)),
        &resolved(Some(ClaimType::Parity)),
    );
    assert!(f.iter().any(|x| x.rule == LintRule::ReceiptResolution));
}

/// Test 19: linting the same inputs twice gives byte-equal findings, sorted.
#[test]
fn lint_determinism() {
    let run = || {
        let mut all = lint_claim(&public(Some(REC)), &resolved(Some(ClaimType::Parity)));
        all.extend(lint_text(
            &ctx("b.md#x", Some(ClaimType::Parity)),
            "reconciled",
            &allowlist(),
        ));
        all.extend(lint_text(
            &ctx("a.md#x", Some(ClaimType::Parity)),
            "reconciled",
            &allowlist(),
        ));
        all.sort();
        format!("{all:?}")
    };
    assert_eq!(run(), run());
}
