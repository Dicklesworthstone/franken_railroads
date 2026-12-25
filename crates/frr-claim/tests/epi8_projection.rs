//! PO-EPI-8. Hand-issued cases, masks and bytes shared with Cab, MCP and the annex.
mod common;
mod epi8;

use common::{MemoryEvidenceReader, h};
use epi8::{ORDINALS, claim, expected, fixture, leaf, policy, rc620, rule, vector};
use frr_claim::{
    proj::{self, PolicyProjection},
    *,
};
use frr_core::{
    ContentHash,
    ids::{ClaimId, UnitRef},
    time::{Bound, Bounds, UtcMillis},
};
use std::{collections::BTreeSet, fmt::Write};

fn check_bytes(case: &str, shape: &FixedShape) -> Vec<u8> {
    let bytes = shape.to_feature_bytes();
    let mut hex = String::new();
    for b in &bytes {
        write!(&mut hex, "{b:02x}").unwrap();
    }
    let reference = expected();
    let values = reference["vectors"][case].as_str().unwrap();
    let suffix = reference["suffix"].as_str().unwrap();
    assert_eq!(
        hex,
        format!("{values}{suffix}").replace(' ', ""),
        "hand-written projection {case}"
    );
    bytes
}

#[test]
fn exact_zero_vs_missing() {
    let zero = vector("exact_zero");
    let absent = vector("state_only");
    assert_eq!(zero.point(), Some(0));
    assert_eq!(absent.point(), None);
    assert_eq!(
        zero.presence().bits() ^ absent.presence().bits(),
        PresenceMask::BIT_POINT
    );
    assert_ne!(
        check_bytes("exact_zero", &zero),
        check_bytes("state_only", &absent)
    );
}

#[test]
fn state_only_and_refused_roundtrip() {
    for (name, tag, code) in [
        ("state_only", ValueTag::StateOnly, None),
        ("refused", ValueTag::Refused, Some(202)),
    ] {
        let shape = vector(name);
        let bytes = serde_json::to_vec(&shape).unwrap();
        let back: FixedShape = serde_json::from_slice(&bytes).unwrap();
        proj::conforms(&back).unwrap();
        assert_eq!(back, shape);
        assert_eq!(back.value_tag(), tag);
        assert_eq!(back.refusal_code().map(|r| r.raw()), code);
        assert!(!back.presence().has_any_numeric());
        check_bytes(name, &back);
    }
}

#[test]
fn interval_no_point() {
    let issued = claim("sensitivity");
    let shape = proj::encode(&issued);
    assert_eq!(
        (shape.interval_lo(), shape.interval_hi()),
        (Some(1), Some(21))
    );
    assert_eq!(
        (shape.point(), shape.summary()),
        (None, None),
        "a point or mean was invented"
    );
    assert_eq!(shape.presence().bits() & PresenceMask::NUMERIC_BITS, 6);
    proj::conforms(&shape).unwrap();
    assert_eq!(vector("sensitivity").scale().get(), 10);
    eprintln!("0.1 to 2.1 with no midpoint");
}

#[test]
fn quantile_grid_three_levels() {
    let shape = vector("quantiles");
    assert_eq!(
        shape
            .quantiles()
            .iter()
            .map(|(p, x)| (p.ppm(), *x))
            .collect::<Vec<_>>(),
        [(100_000, 1), (500_000, 10), (900_000, 21)]
    );
    assert_eq!(
        shape.presence().bits() & PresenceMask::NUMERIC_BITS,
        PresenceMask::BIT_QUANTILES
    );
    let mut data = serde_json::to_value(&shape).unwrap();
    data["quantiles"][1] = data["quantiles"][0].clone();
    rc620(proj::conforms(&serde_json::from_value(data).unwrap()).unwrap_err());
}

#[test]
fn equal_intervals_distinct_vectors() {
    let enclosure = vector("sensitivity");
    let credible = vector("credible");
    assert_eq!(
        (enclosure.interval_lo(), enclosure.interval_hi()),
        (credible.interval_lo(), credible.interval_hi())
    );
    assert_eq!(
        enclosure.interval_tag(),
        Some(IntervalTag::CertifiedEnclosure)
    );
    assert_eq!(enclosure.region_tag(), Some(RegionTag::Sensitivity));
    assert_eq!(enclosure.level(), None);
    assert_eq!(credible.interval_tag(), Some(IntervalTag::Credible));
    assert_eq!(credible.region_tag(), None);
    assert_eq!(credible.level().unwrap().ppm(), 800_000);
    assert_ne!(
        enclosure.to_feature_bytes(),
        credible.to_feature_bytes(),
        "identical ends must retain different semantics"
    );
}

#[test]
fn version_mismatch_rc620() {
    let source = claim("exact_zero");
    let spec = policy(&source, None);
    let artifact = serde_json::to_vec(&spec).unwrap();
    let recorded: PolicyProjection = serde_json::from_slice(&artifact).unwrap();
    let at = UtcMillis::new(fixture().observed_ms);
    let shape = recorded
        .project(&source, at, |_, _| panic!("no summary requested"))
        .unwrap();
    assert_eq!((recorded.version, shape.schema_version()), (1, 1));
    let mut other = serde_json::to_value(&shape).unwrap();
    other["schema_version"] = 2.into();
    let evaluated: FixedShape = serde_json::from_value(other).unwrap();
    assert_ne!(recorded.version, evaluated.schema_version());
    rc620(proj::conforms(&evaluated).unwrap_err());
    for wrong in [
        PolicyProjection {
            version: 2,
            ..recorded
        },
        PolicyProjection {
            unit: UnitRef::from_digest(h(56)),
            ..recorded
        },
    ] {
        rc620(
            wrong
                .project(&source, at, |_, _| panic!("reject before resolving"))
                .unwrap_err(),
        );
    }
}

#[test]
fn distribution_summary_only_by_rule() {
    let d = fixture();
    let at = UtcMillis::new(d.observed_ms);
    for family in ["distribution", "ensemble"] {
        let issued = claim(family);
        let none = proj::encode(&issued);
        assert_eq!((none.summary(), none.projection_rule()), (None, None));
        assert!(!none.presence().has_any_numeric());
        let registered = vector(&format!("{family}_median"));
        assert_eq!(
            (registered.summary(), registered.projection_rule()),
            (Some(10), Some(rule()))
        );
        assert_eq!(
            registered.projection_rule().unwrap().digest(),
            ContentHash::hash(d.rule.as_bytes())
        );
        let spec = policy(&issued, Some(rule()));
        rc620(spec.project(&issued, at, |_, _| None).unwrap_err());
        let unregistered = ProjectionRuleRef::from_digest(ContentHash::hash(b"mean"));
        let mean = d.samples.iter().sum::<i64>() / 3;
        assert_eq!(mean, 8);
        let rejection = spec.project(&issued, at, |id, requested| {
            assert_eq!((id, requested), (issued.id(), rule()));
            Some(RegisteredSummary::new(unregistered, mean.into()))
        });
        rc620(rejection.expect_err("a mean did not satisfy the registered median rule"));
        assert_eq!(proj::encode(&issued), none);
    }
    let refused = claim("refused");
    rc620(
        proj::encode_with_summary(&refused, Some(RegisteredSummary::new(rule(), 10))).unwrap_err(),
    );
}

#[test]
fn category_code_no_number() {
    let s = vector("category");
    assert_eq!(
        s.category().unwrap().digest(),
        ContentHash::hash(fixture().category.as_bytes())
    );
    assert!(!s.presence().has_any_numeric());
    assert_eq!(s.value_tag(), ValueTag::Category);
}

#[test]
fn projected_point_with_rule() {
    let s = vector("projected");
    assert_eq!(s.value_tag(), ValueTag::Projected);
    assert_eq!((s.point(), s.projection_rule()), (Some(10), Some(rule())));
    assert_eq!(
        s.basis(),
        Some(ClaimId::from_digest(ContentHash::hash(
            fixture().basis.as_bytes()
        )))
    );
    let from = |basis| {
        proj::encode(&leaf(|r| {
            r.value = ClaimValue::Projected {
                value: 10,
                policy: rule(),
                basis,
            }
        }))
    };
    let distribution = claim("distribution");
    let first = from(distribution.id());
    assert_eq!(first.basis(), Some(distribution.id()));
    assert_ne!(
        first.to_feature_bytes(),
        from(claim("ensemble").id()).to_feature_bytes()
    );
    let mut data = serde_json::to_value(&first).unwrap();
    data["basis"] = serde_json::Value::Null;
    data["presence"] = (first.presence().bits() & !PresenceMask::BIT_BASIS).into();
    rc620(proj::conforms(&serde_json::from_value(data).unwrap()).unwrap_err());
}

#[test]
fn knowledge_tag_distinct() {
    let a = vector("sensitivity");
    let b = vector("prior_sensitivity");
    assert_eq!(
        (a.knowledge_tag(), b.knowledge_tag()),
        (KnowledgeTag::Bounded, KnowledgeTag::PriorAssisted)
    );
    let mut left = a.to_feature_bytes();
    let right = b.to_feature_bytes();
    assert_ne!(left, right);
    assert_eq!((left[7], right[7]), (1, 2));
    left[7] = right[7];
    assert_eq!(left, right, "knowledge is the only changed field");
}

#[test]
fn ordinals_golden() {
    let golden: toml::Table = toml::from_str(ORDINALS).unwrap();
    assert_eq!(
        golden["schema_version"].as_integer(),
        Some(i64::from(proj::PROJ_VOCAB_SCHEMA_VERSION))
    );
    // Check the serialized byte and the declaration against the original golden.
    let wire = vector("exact_zero").to_feature_bytes();
    assert_eq!(wire[2], 0);
    macro_rules! check {
        ($tag:ident, $($v:ident),+) => {{
            let section = golden[stringify!($tag)].as_table().unwrap();
            let mut seen = BTreeSet::new();
            $(
                let actual = $tag::$v as u8;
                assert_eq!(section[stringify!($v)].as_integer(),Some(i64::from(actual)), "{}::{}", stringify!($tag), stringify!($v));
                assert!(seen.insert(actual));
            )+
            assert_eq!(section.len(),seen.len());
        }};
    }
    check!(
        ValueTag,
        Exact,
        Interval,
        Quantiles,
        Distribution,
        Ensemble,
        Category,
        Projected,
        StateOnly,
        Refused
    );
    check!(
        KnowledgeTag,
        Identified,
        Bounded,
        PriorAssisted,
        Unidentified,
        Unresolved,
        ScenarioAxis
    );
    check!(
        IntervalTag,
        CertifiedEnclosure,
        FeasibleSet,
        Credible,
        Predictive,
        Conformal
    );
    check!(RegionTag, Sensitivity, Confidence, Probabilistic);
    eprintln!("all 23 schema-v1 ordinals are unique within their tag set");
}

#[test]
fn epi8_vectors_isa_stable() {
    let d = fixture();
    let mut vectors = BTreeSet::new();
    let mut all = Vec::new();
    for case in &d.cases {
        let shape = vector(case);
        assert_eq!(
            shape.unit(),
            UnitRef::from_digest(ContentHash::hash(d.unit.as_bytes()))
        );
        assert_eq!(shape.scale(), d.scale);
        assert_eq!(shape.age_millis(), Some(1000));
        assert_eq!(shape.calibration(), CalibrationStatus::Unearned);
        assert_eq!(shape.guard_count(), 0);
        assert!(!shape.policy_bound());
        let bytes = check_bytes(case, &shape);
        all.extend(&bytes);
        assert!(vectors.insert(bytes), "collision for {case}");
    }
    assert_eq!(
        vectors.len(),
        expected()["vectors"].as_table().unwrap().len()
    );
    eprintln!(
        "{}: {} distinct vectors, BLAKE3 {}",
        std::env::consts::ARCH,
        vectors.len(),
        ContentHash::hash(&all)
    );
}

#[test]
fn observation_age_and_evidence_follow_the_delivered_claim() {
    let d = fixture();
    let at = UtcMillis::new(d.observed_ms);
    let issued = claim("exact_zero");
    assert_eq!(proj::encode(&issued).age_millis(), None);
    rc620(proj::encode_at(&issued, UtcMillis::new(d.first_known_ms - 1)).unwrap_err());
    let stale = leaf(|r| r.availability = Availability::Stale);
    assert_eq!(
        proj::encode_at(&stale, at).unwrap().age_millis(),
        Some(1000)
    );
    let unknown = leaf(|r| r.availability = Availability::Unknown);
    let unknown = proj::encode_at(&unknown, at).unwrap();
    assert_eq!(unknown.age_millis(), None);
    assert!(!unknown.presence().has(PresenceMask::BIT_AGE));
    let exact = vector("exact_zero").to_feature_bytes();
    let estimated = leaf(|r| {
        r.value = ClaimValue::Exact(0);
        r.colour = EvidenceColour::Estimated;
    });
    let synthetic = leaf(|r| {
        r.value = ClaimValue::Exact(0);
        r.class = EvidenceClass::Synthetic;
    });
    for other in [estimated, synthetic] {
        let status = policy(&other, None)
            .project(&other, at, |_, _| None)
            .unwrap();
        assert_ne!(status.to_feature_bytes(), exact);
    }
    eprintln!("age checked at an explicit cutoff, including stale and unknown availability");
}

#[test]
fn wide_quantity_cannot_be_silently_clipped() {
    let (reader, cut, used, access, source) = MemoryEvidenceReader::standard();
    let make = |value| {
        Claim::source_leaf(
            common::leaf_with_value(cut, used, access, source, value),
            &reader,
        )
        .unwrap()
    };
    let last = i128::MAX as u128;
    let at = UtcMillis::new(fixture().observed_ms);
    assert_eq!(
        proj::encode_at(&make(ClaimValue::Exact(last)), at)
            .unwrap()
            .point(),
        Some(i128::MAX)
    );
    let level = CoverageLevel::from_ppm(800_000).unwrap();
    for value in [
        ClaimValue::Exact(last + 1),
        ClaimValue::Projected {
            value: u128::MAX,
            policy: rule(),
            basis: claim("distribution").id(),
        },
        ClaimValue::Interval {
            ends: Bounds::new(Bound::Closed(0), Bound::Open(last + 1)).unwrap(),
            kind: IntervalKind::Credible(level),
        },
        ClaimValue::Quantiles(vec![(level, last + 1)]),
    ] {
        rc620(proj::encode_at(&make(value), at).expect_err("saturation on policy path"));
    }
}
