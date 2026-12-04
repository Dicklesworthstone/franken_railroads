//! BDX-0012 (frr-877.14) tests 1–9 and 11–13: the shared decision and exposure
//! declarations. Golden bytes in `fixtures/core/decision_exposure/` were written
//! by an independent encoder from the documented layout, never by this crate;
//! `MANIFEST.b3` is `b3sum` over them. Test 10 (single home) is plan-check's
//! `single_home.decision_exposure`, exercised in `xtask/tests/plan_check_single_home.rs`.

use frr_core::{
    AttributionBasis, AttributionConvention, Blake3, CapRowId, DeclError, ExposureBoundReceipt,
    ExposureClaimKind, ExposureRegime, InteractionTreatment, InterventionGraphRef,
    InterventionMode, MeasurementCost, MechanismId, ReviewSelection, ReviewerPolicy, RoleRef,
    StandingBasis, VolumeBand,
    ids::{ArtifactDigest, KeyId, PrincipalId, PrincipalKind, PrincipalRef, SigAlg, Signature},
    key::AltId,
    money::{Currency, Money},
    quantity::{DurationMs, Rational},
    time::{Tick, TickInterval, UtcMillis},
};
use std::{collections::BTreeMap, fs, path::PathBuf};

fn d(n: u8) -> Blake3 {
    Blake3::from_bytes([n; 32])
}
fn usd(minor: i128) -> Money {
    Money::new(minor, Currency::Usd)
}
fn q(num: i128, den: u128) -> Rational {
    Rational::new(num, den).unwrap()
}

fn basis(convention: AttributionConvention, interaction: InteractionTreatment) -> AttributionBasis {
    AttributionBasis {
        baseline: AltId::new_checked(7),
        intervention_graph: InterventionGraphRef(d(0x11)),
        convention,
        interaction,
    }
}
fn telescoping(order: &[u32]) -> AttributionConvention {
    AttributionConvention::OrderedTelescoping {
        order: order.iter().map(|&m| MechanismId(m)).collect(),
    }
}
const T: i64 = 86_400_000;
fn cost(track_window: Option<TickInterval>) -> MeasurementCost {
    // USD 400,000.00, 480 staff-minutes, [t, t+4 h), 3 days.
    MeasurementCost {
        money: usd(40_000_000),
        staff_min: 480,
        track_window,
        latency: DurationMs::new(259_200_000),
    }
}
fn window() -> TickInterval {
    TickInterval::new(Tick::new(T), Tick::new(T + 14_400_000)).unwrap()
}
fn policy() -> ReviewerPolicy {
    ReviewerPolicy::new(
        vec![RoleRef(d(0x22)), RoleRef(d(0x21))],
        ReviewSelection::Sampled { share: q(1, 10) },
        Some(d(0x31)),
        d(0x32),
    )
    .unwrap()
}
/// The BD-0342 joint fixture: effect USD 45,000, joint USD 60,000.
fn receipt() -> ExposureBoundReceipt {
    ExposureBoundReceipt {
        payload: d(0x51),
        portfolio: d(0x52),
        horizon: (
            UtcMillis::new(1_700_000_000_000),
            UtcMillis::new(1_700_086_400_000),
        ),
        support: d(0x53),
        model_version: ArtifactDigest::from_digest(d(0x54)),
        expiry: UtcMillis::new(1_700_100_000_000),
        kind: ExposureClaimKind::DeterministicBound,
        level: None,
        effect_bound: usd(4_500_000),
        joint_bound: usd(6_000_000),
        composition: Some(d(0x55)),
        producer: PrincipalRef {
            id: PrincipalId::new(7),
            kind: PrincipalKind::Heuristic,
            registry_head: d(0x56),
        },
        signature: Signature {
            key: KeyId::from_digest(d(0x61)),
            alg: SigAlg(1),
            bytes: vec![0xAB; 64],
        },
    }
}
fn calibrated_netting() -> ExposureBoundReceipt {
    ExposureBoundReceipt {
        kind: ExposureClaimKind::CalibratedRiskLimit,
        level: Some(q(1, 20)),
        effect_bound: usd(-500_000),
        composition: None,
        ..receipt()
    }
}

fn golden() -> BTreeMap<String, Vec<u8>> {
    use AttributionConvention::*;
    use InteractionTreatment::*;
    let mut g: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut put = |name: &str, bytes: Vec<u8>| assert!(g.insert(name.to_owned(), bytes).is_none());
    put(
        "attribution_basis_telescoping_2_1",
        basis(telescoping(&[2, 1]), ExplicitResidual).to_bytes(),
    );
    put(
        "attribution_basis_telescoping_1_2",
        basis(telescoping(&[1, 2]), ExplicitResidual).to_bytes(),
    );
    put(
        "attribution_basis_shapley_exact",
        basis(
            Shapley {
                exact: true,
                approx_bound: None,
            },
            AssignedByConvention,
        )
        .to_bytes(),
    );
    put(
        "attribution_basis_shapley_approx",
        basis(
            Shapley {
                exact: false,
                approx_bound: Some(usd(1_250_000)),
            },
            AssignedByConvention,
        )
        .to_bytes(),
    );
    put(
        "attribution_basis_main_effects",
        basis(MainEffectsPlusInteraction, ExplicitResidual).to_bytes(),
    );
    put("measurement_cost_window", cost(Some(window())).to_bytes());
    put("measurement_cost_no_window", cost(None).to_bytes());
    put("review_selection_every", ReviewSelection::Every.to_bytes());
    put(
        "review_selection_sampled",
        ReviewSelection::Sampled { share: q(1, 10) }.to_bytes(),
    );
    put(
        "review_selection_flagged",
        ReviewSelection::Flagged { rule: d(0x33) }.to_bytes(),
    );
    put("review_selection_none", ReviewSelection::None.to_bytes());
    put("reviewer_policy_sampled", policy().to_bytes());
    put(
        "volume_band",
        VolumeBand {
            lo_per_day: 10,
            hi_per_day: 20,
        }
        .to_bytes(),
    );
    let regime = ExposureRegime {
        cap_rows: vec![CapRowId(1), CapRowId(2)],
        caps: vec![usd(100_000), usd(250_000)],
        claim: ExposureClaimKind::DeterministicBound,
    };
    put("exposure_regime", regime.to_bytes());
    put(
        "standing_basis_identified",
        StandingBasis::Identified { receipt: d(0x41) }.to_bytes(),
    );
    put(
        "standing_basis_trial",
        StandingBasis::StandingTrial {
            decision: d(0x42),
            arm: d(0x43),
        }
        .to_bytes(),
    );
    use InterventionMode as M;
    for (n, m) in [
        ("simulated", M::Simulated),
        ("forecast", M::Forecast),
        ("shadow", M::Shadow),
        ("recommendation_offer", M::RecommendationOffer),
        ("standing_release", M::StandingRelease),
    ] {
        put(&format!("intervention_mode_{n}"), m.to_bytes());
    }
    use ExposureClaimKind as K;
    for (n, k) in [
        ("deterministic_bound", K::DeterministicBound),
        ("calibrated_risk_limit", K::CalibratedRiskLimit),
        ("budget_estimate", K::BudgetEstimate),
    ] {
        put(&format!("exposure_claim_kind_{n}"), k.to_bytes());
    }
    put(
        "interaction_treatment_explicit_residual",
        ExplicitResidual.to_bytes(),
    );
    put(
        "interaction_treatment_assigned_by_convention",
        AssignedByConvention.to_bytes(),
    );
    put("exposure_bound_receipt_joint", receipt().to_bytes());
    put(
        "exposure_bound_receipt_calibrated_netting",
        calibrated_netting().to_bytes(),
    );
    g
}

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/core/decision_exposure")
}
fn fixture(name: &str) -> Vec<u8> {
    fs::read(fixture_dir().join(format!("{name}.bin")))
        .unwrap_or_else(|e| panic!("{name}.bin: {e}"))
}

/// Test 1.
#[test]
fn attribution_roundtrip_all_conventions() {
    for name in [
        "telescoping_2_1",
        "telescoping_1_2",
        "shapley_exact",
        "shapley_approx",
        "main_effects",
    ] {
        let bytes = fixture(&format!("attribution_basis_{name}"));
        let value = AttributionBasis::from_bytes(&bytes).unwrap();
        assert_eq!(value.to_bytes(), bytes, "{name} round trip");
        eprintln!("[attribution] {name}: {} bytes, {value:?}", bytes.len());
    }
    let a = Blake3::hash(
        &basis(telescoping(&[2, 1]), InteractionTreatment::ExplicitResidual).to_bytes(),
    );
    let b = Blake3::hash(
        &basis(telescoping(&[1, 2]), InteractionTreatment::ExplicitResidual).to_bytes(),
    );
    assert_ne!(a, b, "two telescoping orders are two bases");
    // Planted: exact Shapley carrying an approximation bound, and approximate Shapley without one.
    let bad_exact = AttributionConvention::Shapley {
        exact: true,
        approx_bound: Some(usd(1)),
    }
    .to_bytes();
    let bad_approx = AttributionConvention::Shapley {
        exact: false,
        approx_bound: None,
    }
    .to_bytes();
    for bad in [bad_exact, bad_approx] {
        assert!(
            matches!(
                AttributionConvention::from_bytes(&bad),
                Err(DeclError::Invalid(_))
            ),
            "{bad:?}"
        );
    }
}

/// Test 2.
#[test]
fn measurement_cost_fields() {
    let with = fixture("measurement_cost_window");
    let without = fixture("measurement_cost_no_window");
    assert_eq!(cost(Some(window())).to_bytes(), with);
    assert_eq!(cost(None).to_bytes(), without);
    assert_ne!(with, without, "track_window None encodes distinctly");
    // Exactly the four §27 fields: 17 (money) + 4 + (1 + 16) + 8.
    assert_eq!(with.len(), 17 + 4 + 17 + 8);
    assert_eq!(
        MeasurementCost::from_bytes(&with).unwrap(),
        cost(Some(window()))
    );
    let mut long = with.clone();
    long.push(0);
    assert_eq!(
        MeasurementCost::from_bytes(&long),
        Err(DeclError::TrailingBytes)
    );
    assert_eq!(
        MeasurementCost::from_bytes(&with[..with.len() - 1]),
        Err(DeclError::Truncated)
    );
}

/// Test 3.
#[test]
fn reviewer_policy_ref_sensitivity() {
    let base = policy();
    let r0 = base.policy_ref();
    assert_eq!(
        r0.0,
        Blake3::hash(&fixture("reviewer_policy_sampled")),
        "ref is BLAKE3 of the encoding"
    );
    let permuted = ReviewerPolicy {
        reviewers: vec![RoleRef(d(0x21)), RoleRef(d(0x22))],
        ..base.clone()
    };
    let literal_unsorted = ReviewerPolicy {
        reviewers: vec![RoleRef(d(0x22)), RoleRef(d(0x21)), RoleRef(d(0x22))],
        ..base.clone()
    };
    assert_eq!(
        permuted.policy_ref(),
        r0,
        "permuting reviewers is not a policy change"
    );
    assert_eq!(
        literal_unsorted.policy_ref(),
        r0,
        "duplicates and order never reach the encoding"
    );
    let changes = [
        ReviewerPolicy {
            reviewers: vec![RoleRef(d(0x21))],
            ..base.clone()
        },
        ReviewerPolicy {
            selection: ReviewSelection::Every,
            ..base.clone()
        },
        ReviewerPolicy {
            auto_accept: None,
            ..base.clone()
        },
        ReviewerPolicy {
            override_rights: d(0x39),
            ..base.clone()
        },
    ];
    for (i, changed) in changes.iter().enumerate() {
        eprintln!("[policy] change {i}: {:?}", changed.policy_ref());
        assert_ne!(
            changed.policy_ref(),
            r0,
            "field change {i} must give a new ReviewerPolicyRef"
        );
    }
    // Planted: a non-canonical (unsorted) reviewer list on the wire fails decode.
    let mut wire = base.to_bytes();
    wire[8..40].copy_from_slice(&[0x22; 32]);
    wire[40..72].copy_from_slice(&[0x21; 32]);
    assert!(matches!(
        ReviewerPolicy::from_bytes(&wire),
        Err(DeclError::Invalid(_))
    ));
}

/// Test 4.
#[test]
fn review_selection_share_bounds() {
    let enc = |num: i128, den: u128| {
        let mut b = vec![1u8];
        b.extend(num.to_be_bytes());
        b.extend(den.to_be_bytes());
        b
    };
    assert!(
        matches!(
            ReviewSelection::from_bytes(&enc(0, 1)),
            Err(DeclError::Invalid(_))
        ),
        "share 0"
    );
    assert!(
        matches!(
            ReviewSelection::from_bytes(&enc(3, 2)),
            Err(DeclError::Invalid(_))
        ),
        "share 3/2"
    );
    assert!(
        matches!(
            ReviewSelection::from_bytes(&enc(-1, 10)),
            Err(DeclError::Invalid(_))
        ),
        "share -1/10"
    );
    assert!(
        matches!(
            ReviewSelection::from_bytes(&enc(2, 20)),
            Err(DeclError::Invalid(_))
        ),
        "unreduced 2/20"
    );
    assert_eq!(
        ReviewSelection::from_bytes(&enc(1, 10)),
        Ok(ReviewSelection::Sampled { share: q(1, 10) })
    );
    assert_eq!(
        ReviewSelection::from_bytes(&enc(1, 1)),
        Ok(ReviewSelection::Sampled { share: q(1, 1) })
    );
    assert_eq!(enc(1, 10), fixture("review_selection_sampled"));
    assert!(
        ReviewerPolicy::new(
            vec![],
            ReviewSelection::Sampled { share: q(3, 2) },
            None,
            d(1)
        )
        .is_err()
    );
}

/// Test 5.
#[test]
fn receipt_level_iff_calibrated() {
    let det_with_level = ExposureBoundReceipt {
        level: Some(q(1, 20)),
        ..receipt()
    };
    let cal_without = ExposureBoundReceipt {
        level: None,
        ..calibrated_netting()
    };
    for bad in [det_with_level, cal_without] {
        assert!(
            matches!(
                ExposureBoundReceipt::from_bytes(&bad.to_bytes()),
                Err(DeclError::Invalid(_))
            ),
            "{bad:?}"
        );
    }
    let ok = calibrated_netting();
    assert_eq!(ExposureBoundReceipt::from_bytes(&ok.to_bytes()), Ok(ok));
}

/// Test 6.
#[test]
fn receipt_signing_bytes() {
    let base = receipt();
    assert_eq!(base.to_bytes(), fixture("exposure_bound_receipt_joint"));
    let sig_len = base.signature.to_bytes().len();
    assert_eq!(
        base.signing_bytes(),
        base.to_bytes()[..base.to_bytes().len() - sig_len],
        "signing bytes = all but signature"
    );
    let resigned = ExposureBoundReceipt {
        signature: Signature {
            bytes: vec![0xCD; 64],
            ..base.signature.clone()
        },
        ..base.clone()
    };
    assert_eq!(resigned.signing_bytes(), base.signing_bytes());
    assert_ne!(
        resigned.receipt_ref(),
        base.receipt_ref(),
        "receipt_ref covers the signature"
    );
    let other = |r: ExposureBoundReceipt| (r.signing_bytes(), r.receipt_ref());
    let variants = [
        (
            "payload",
            ExposureBoundReceipt {
                payload: d(0x71),
                ..base.clone()
            },
        ),
        (
            "portfolio",
            ExposureBoundReceipt {
                portfolio: d(0x71),
                ..base.clone()
            },
        ),
        (
            "horizon",
            ExposureBoundReceipt {
                horizon: (base.horizon.0, UtcMillis::new(1_700_086_400_001)),
                ..base.clone()
            },
        ),
        (
            "support",
            ExposureBoundReceipt {
                support: d(0x71),
                ..base.clone()
            },
        ),
        (
            "model_version",
            ExposureBoundReceipt {
                model_version: ArtifactDigest::from_digest(d(0x71)),
                ..base.clone()
            },
        ),
        (
            "expiry",
            ExposureBoundReceipt {
                expiry: UtcMillis::new(1),
                ..base.clone()
            },
        ),
        (
            "kind",
            ExposureBoundReceipt {
                kind: ExposureClaimKind::BudgetEstimate,
                ..base.clone()
            },
        ),
        ("level", calibrated_netting()),
        (
            "effect_bound",
            ExposureBoundReceipt {
                effect_bound: usd(4_500_001),
                ..base.clone()
            },
        ),
        (
            "joint_bound",
            ExposureBoundReceipt {
                joint_bound: usd(6_000_001),
                ..base.clone()
            },
        ),
        (
            "composition",
            ExposureBoundReceipt {
                composition: None,
                ..base.clone()
            },
        ),
        (
            "producer",
            ExposureBoundReceipt {
                producer: PrincipalRef {
                    id: PrincipalId::new(8),
                    ..base.producer
                },
                ..base.clone()
            },
        ),
    ];
    let (sb, rr) = other(base.clone());
    for (field, v) in variants {
        let (s2, r2) = other(v);
        eprintln!(
            "[signing] {field}: signing changed={} ref changed={}",
            s2 != sb,
            r2 != rr
        );
        assert_ne!(s2, sb, "{field} must be covered by signing_bytes");
        assert_ne!(r2, rr, "{field} must change receipt_ref");
    }
}

/// Test 7.
#[test]
fn receipt_negative_effect_bound_ok() {
    let netting = calibrated_netting();
    assert_eq!(
        netting.to_bytes(),
        fixture("exposure_bound_receipt_calibrated_netting")
    );
    assert_eq!(
        ExposureBoundReceipt::from_bytes(&netting.to_bytes()),
        Ok(netting)
    );
    let mixed = ExposureBoundReceipt {
        joint_bound: Money::new(6_000_000, Currency::Cad),
        ..receipt()
    };
    let empty = ExposureBoundReceipt {
        horizon: (receipt().horizon.0, receipt().horizon.0),
        ..receipt()
    };
    let inverted = ExposureBoundReceipt {
        horizon: (receipt().horizon.1, receipt().horizon.0),
        ..receipt()
    };
    for (what, bad) in [
        ("mixed currency", mixed),
        ("empty horizon", empty),
        ("inverted horizon", inverted),
    ] {
        assert!(
            matches!(
                ExposureBoundReceipt::from_bytes(&bad.to_bytes()),
                Err(DeclError::Invalid(_))
            ),
            "{what}"
        );
    }
}

/// Test 8.
#[test]
fn regime_and_band_checks() {
    let bytes = fixture("exposure_regime");
    assert!(ExposureRegime::from_bytes(&bytes).is_ok());
    let two_rows_one_cap = ExposureRegime {
        cap_rows: vec![CapRowId(1), CapRowId(2)],
        caps: vec![usd(100_000)],
        claim: ExposureClaimKind::DeterministicBound,
    };
    assert!(matches!(
        ExposureRegime::from_bytes(&two_rows_one_cap.to_bytes()),
        Err(DeclError::Invalid(_))
    ));
    let inverted = VolumeBand {
        lo_per_day: 20,
        hi_per_day: 10,
    };
    assert!(matches!(
        VolumeBand::from_bytes(&inverted.to_bytes()),
        Err(DeclError::Invalid(_))
    ));
    assert_eq!(
        VolumeBand::from_bytes(&fixture("volume_band")),
        Ok(VolumeBand {
            lo_per_day: 10,
            hi_per_day: 20
        })
    );
}

/// Test 9 (runtime half; the compile-fail half is the `compile_fail,E0277`
/// doctests in `frr_core::decision`): autoref probe for a `PartialOrd` impl.
/// When an order exists the probe compares two real values with it, so an
/// ordering mutant's comparison runs.
///
/// The explicit `&` on each probe is the mechanism: whenever `T: PartialOrd`
/// holds clippy sees it as redundant, but without it the `NoOrd` fallback
/// (receiver `&&Probe<T>`) is unreachable, hence the function-scoped allow.
#[test]
#[allow(clippy::needless_borrow)]
fn no_derived_ord() {
    struct Probe<T>(T, T);
    // On a `&Probe<T>` receiver, lookup first tries methods whose receiver is
    // `&Probe<T>` (`HasOrd for Probe<T>`, only if `T: PartialOrd`), then the
    // autoref `&&Probe<T>` (`NoOrd for &Probe<T>`).
    trait HasOrd {
        fn has_ord(&self) -> bool;
    }
    impl<T: PartialOrd + core::fmt::Debug> HasOrd for Probe<T> {
        fn has_ord(&self) -> bool {
            let order = self.0.partial_cmp(&self.1);
            eprintln!("[no_derived_ord] {:?} vs {:?}: {order:?}", self.0, self.1);
            true
        }
    }
    trait NoOrd {
        fn has_ord(&self) -> bool {
            false
        }
    }
    impl<T> NoOrd for &Probe<T> {}
    use ExposureClaimKind as K;
    use InterventionMode as M;
    let kind = (&Probe(K::DeterministicBound, K::BudgetEstimate)).has_ord();
    let mode = (&Probe(M::Simulated, M::StandingRelease)).has_ord();
    let control = (&Probe(1u8, 2u8)).has_ord();
    eprintln!(
        "[no_derived_ord] ExposureClaimKind={kind} InterventionMode={mode} control(u8)={control}"
    );
    assert!(control, "probe control: u8 is PartialOrd");
    assert!(!kind, "ExposureClaimKind must not be ordered");
    assert!(!mode, "InterventionMode must not be ordered");
}

/// Test 11: every declaration is nameable from `frr_core` alone, and frr-core
/// has no `frr-*` dependency.
#[test]
fn core_only_closure() {
    let names = [
        core::any::type_name::<frr_core::AttributionBasis>(),
        core::any::type_name::<frr_core::AttributionConvention>(),
        core::any::type_name::<frr_core::InteractionTreatment>(),
        core::any::type_name::<frr_core::InterventionGraphRef>(),
        core::any::type_name::<frr_core::MechanismId>(),
        core::any::type_name::<frr_core::MeasurementCost>(),
        core::any::type_name::<frr_core::InterventionMode>(),
        core::any::type_name::<frr_core::ReviewerPolicy>(),
        core::any::type_name::<frr_core::ReviewSelection>(),
        core::any::type_name::<frr_core::ReviewerPolicyRef>(),
        core::any::type_name::<frr_core::EligibilityRef>(),
        core::any::type_name::<frr_core::VolumeBand>(),
        core::any::type_name::<frr_core::ExposureRegime>(),
        core::any::type_name::<frr_core::StandingBasis>(),
        core::any::type_name::<frr_core::ExposureClaimKind>(),
        core::any::type_name::<frr_core::ExposureBoundReceipt>(),
        core::any::type_name::<frr_core::ExposureBoundReceiptRef>(),
        core::any::type_name::<frr_core::CapRowId>(),
        core::any::type_name::<frr_core::RoleRef>(),
        core::any::type_name::<frr_core::key::DecisionCardRef>(),
        core::any::type_name::<frr_core::key::PairedRunRef>(),
        core::any::type_name::<frr_core::ids::Signature>(),
    ];
    assert!(
        names.iter().all(|n| n.starts_with("frr_core::")),
        "{names:?}"
    );
    let manifest =
        fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let deps = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap_or("")
        .split("\n[")
        .next()
        .unwrap_or("");
    let frr: Vec<&str> = deps
        .lines()
        .filter(|l| l.trim_start().starts_with("frr-"))
        .collect();
    assert!(
        frr.is_empty(),
        "frr-core must not depend on another frr-* crate: {frr:?}"
    );
}

/// Test 12.
#[test]
fn golden_vectors_stable() {
    let manifest = fs::read_to_string(fixture_dir().join("MANIFEST.b3")).unwrap();
    let mut listed = BTreeMap::new();
    for line in manifest.lines() {
        let (hex, file) = line.split_once("  ").expect("b3sum line");
        listed.insert(file.trim_end_matches(".bin").to_owned(), hex.to_owned());
    }
    let built = golden();
    assert_eq!(
        listed.keys().collect::<Vec<_>>(),
        built.keys().collect::<Vec<_>>(),
        "manifest lists exactly the vectors"
    );
    for (name, bytes) in &built {
        let on_disk = fixture(name);
        let hex: String = Blake3::hash(&on_disk)
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(&hex, &listed[name], "{name}: MANIFEST.b3 digest");
        assert_eq!(
            bytes, &on_disk,
            "{name}: encoding differs from the golden vector"
        );
    }
    eprintln!("[golden] {} vectors match MANIFEST.b3", built.len());
}

/// Test 13.
#[test]
fn standing_basis_roundtrip() {
    let id = fixture("standing_basis_identified");
    let trial = fixture("standing_basis_trial");
    assert_eq!(
        StandingBasis::from_bytes(&id),
        Ok(StandingBasis::Identified { receipt: d(0x41) })
    );
    assert_eq!(
        StandingBasis::from_bytes(&trial),
        Ok(StandingBasis::StandingTrial {
            decision: d(0x42),
            arm: d(0x43)
        })
    );
    assert_ne!(id[0], trial[0], "distinct tags");
    let mut forged = trial.clone();
    forged[0] = 0;
    assert_eq!(
        StandingBasis::from_bytes(&forged),
        Err(DeclError::TrailingBytes),
        "a trial never decodes as identified"
    );
    assert!(matches!(
        StandingBasis::from_bytes(&[2]),
        Err(DeclError::InvalidTag { .. })
    ));
}
