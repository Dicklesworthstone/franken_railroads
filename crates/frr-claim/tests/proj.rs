//! BD-0019.2 Fixed-shape projection tests (`crates/frr-claim/tests/proj.rs`):
//! Tests 16 (all 6 slot-rule cases) and 17 (`proj_ordinals_golden`).

mod common;

use common::{MemoryEvidenceReader, base_leaf_request, h};
use frr_claim::claim::Claim;
use frr_claim::proj::{
    self, IntervalTag, KnowledgeTag, PresenceMask, RegionTag, RegisteredSummary, ValueTag,
};
use frr_claim::scope::{
    CategoryRef, DistributionRef, MethodCardId, ProjectionRuleRef, ScenarioSpecRef,
};
use frr_claim::value::{
    ClaimValue, CoverageLevel, DomainRule, IntervalKind, RegionSemantics, SensitivityDomain,
};
use frr_core::time::{Bound, Bounds};

const ORDINALS_GOLDEN: &str = include_str!("../../../fixtures/gauge/proj_ordinals_v1.toml");

/// Test 16a (`proj_zero_vs_absent`): exact zero sets `BIT_POINT` while absent
/// (`StateOnly`) clears `BIT_POINT`, so their presence masks and feature bytes differ.
#[test]
fn proj_zero_vs_absent() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let mut r_zero = base_leaf_request(cut, used, prod_access, src_a);
    r_zero.value = ClaimValue::Exact(0);
    let c_zero = Claim::source_leaf(r_zero, &reader).unwrap();

    let mut r_absent = base_leaf_request(cut, used, prod_access, src_a);
    r_absent.value = ClaimValue::StateOnly;
    let c_absent = Claim::source_leaf(r_absent, &reader).unwrap();

    let s_zero = proj::encode(&c_zero);
    let s_absent = proj::encode(&c_absent);
    proj::conforms(&s_zero).unwrap();
    proj::conforms(&s_absent).unwrap();

    assert!(s_zero.presence().has(PresenceMask::BIT_POINT));
    assert_eq!(s_zero.point(), Some(0));
    assert!(!s_absent.presence().has(PresenceMask::BIT_POINT));
    assert!(!s_absent.presence().has_any_numeric());
    assert_ne!(s_zero.presence(), s_absent.presence());
    assert_ne!(s_zero.to_feature_bytes(), s_absent.to_feature_bytes());
}

/// Test 16b (`proj_interval_no_point`): an `Interval` Claim fills only its two
/// bounds and never gains a point, midpoint, or mean slot.
#[test]
fn proj_interval_no_point() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let mut req = base_leaf_request(cut, used, prod_access, src_a);
    req.value = ClaimValue::Interval {
        ends: Bounds::new(Bound::Closed(100), Bound::Closed(200)).unwrap(),
        kind: IntervalKind::Credible(CoverageLevel::from_ppm(900_000).unwrap()),
    };
    let claim = Claim::source_leaf(req, &reader).unwrap();
    let shape = proj::encode(&claim);
    proj::conforms(&shape).unwrap();

    assert_eq!(shape.value_tag(), ValueTag::Interval);
    assert!(!shape.presence().has(PresenceMask::BIT_POINT));
    assert!(shape.point().is_none());
    assert_eq!(shape.interval_lo(), Some(100));
    assert_eq!(shape.interval_hi(), Some(200));
    assert_eq!(shape.interval_tag(), Some(IntervalTag::Credible));
}

/// Test 16c (`proj_quantiles_three_levels`): `{0.1, 0.5, 0.9}` produces
/// exactly three level slots with no implied tails, point, or mean.
#[test]
fn proj_quantiles_three_levels() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let p10 = CoverageLevel::from_ppm(100_000).unwrap();
    let p50 = CoverageLevel::from_ppm(500_000).unwrap();
    let p90 = CoverageLevel::from_ppm(900_000).unwrap();

    let mut req = base_leaf_request(cut, used, prod_access, src_a);
    req.value = ClaimValue::Quantiles(vec![(p10, 12), (p50, 34), (p90, 89)]);
    let claim = Claim::source_leaf(req, &reader).unwrap();
    let shape = proj::encode(&claim);
    proj::conforms(&shape).unwrap();

    assert_eq!(shape.value_tag(), ValueTag::Quantiles);
    assert!(!shape.presence().has(PresenceMask::BIT_POINT));
    assert!(!shape.presence().has(PresenceMask::BIT_SUMMARY));
    assert_eq!(shape.quantiles(), &[(p10, 12), (p50, 34), (p90, 89)]);
}

/// Test 16d (`proj_equal_intervals_distinct`): identical numeric `[10, 20]`
/// intervals under `CertifiedEnclosure { Sensitivity }` vs `Credible(0.80)`
/// map to distinct feature vectors.
#[test]
fn proj_equal_intervals_distinct() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let bounds = Bounds::new(Bound::Closed(10), Bound::Closed(20)).unwrap();

    let mut r_enc = base_leaf_request(cut, used, prod_access, src_a);
    r_enc.value = ClaimValue::Interval {
        ends: bounds,
        kind: IntervalKind::CertifiedEnclosure {
            region: RegionSemantics::Sensitivity(SensitivityDomain::new(
                DomainRule::Registered {
                    spec: ScenarioSpecRef::from_digest(h(160)),
                },
                MethodCardId::from_digest(h(161)),
            )),
        },
    };
    let c_enc = Claim::source_leaf(r_enc, &reader).unwrap();

    let mut r_cred = base_leaf_request(cut, used, prod_access, src_a);
    r_cred.value = ClaimValue::Interval {
        ends: bounds,
        kind: IntervalKind::Credible(CoverageLevel::from_ppm(800_000).unwrap()),
    };
    let c_cred = Claim::source_leaf(r_cred, &reader).unwrap();

    let s_enc = proj::encode(&c_enc);
    let s_cred = proj::encode(&c_cred);
    proj::conforms(&s_enc).unwrap();
    proj::conforms(&s_cred).unwrap();

    assert_eq!(s_enc.interval_lo(), s_cred.interval_lo());
    assert_eq!(s_enc.interval_hi(), s_cred.interval_hi());
    assert_eq!(s_enc.interval_tag(), Some(IntervalTag::CertifiedEnclosure));
    assert_eq!(s_enc.region_tag(), Some(RegionTag::Sensitivity));
    assert_eq!(s_cred.interval_tag(), Some(IntervalTag::Credible));
    assert_eq!(s_cred.region_tag(), None);
    assert_ne!(s_enc.to_feature_bytes(), s_cred.to_feature_bytes());
}

/// Test 16e (`proj_category_no_number`): `Category` populates its category code
/// and zero numeric slots.
#[test]
fn proj_category_no_number() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let cat = CategoryRef::from_digest(h(165));
    let mut req = base_leaf_request(cut, used, prod_access, src_a);
    req.value = ClaimValue::Category(cat);
    let claim = Claim::source_leaf(req, &reader).unwrap();

    let shape = proj::encode(&claim);
    proj::conforms(&shape).unwrap();
    assert_eq!(shape.value_tag(), ValueTag::Category);
    assert_eq!(shape.category(), Some(cat));
    assert!(!shape.presence().has_any_numeric());
}

/// Test 16f (`proj_distribution_summary_only_by_rule`): without a registered
/// rule, `Distribution` leaves the summary absent; with a registered rule,
/// summary is present and the rule is recorded.
#[test]
fn proj_distribution_summary_only_by_rule() {
    let (reader, cut, used, prod_access, src_a) = MemoryEvidenceReader::standard();
    let mut req = base_leaf_request(cut, used, prod_access, src_a);
    req.value = ClaimValue::Distribution(DistributionRef::from_digest(h(166)));
    let claim = Claim::source_leaf(req, &reader).unwrap();

    // Without registered rule -> summary absent.
    let no_rule = proj::encode(&claim);
    proj::conforms(&no_rule).unwrap();
    assert!(!no_rule.presence().has(PresenceMask::BIT_SUMMARY));
    assert!(no_rule.summary().is_none());
    assert!(no_rule.projection_rule().is_none());

    // With registered rule -> summary present and rule recorded.
    let rule = ProjectionRuleRef::from_digest(h(167));
    let with_rule = proj::encode_with_summary(&claim, Some(RegisteredSummary::new(rule, 512)))
        .expect("registered summary conforms");
    assert!(with_rule.presence().has(PresenceMask::BIT_SUMMARY));
    assert!(with_rule.presence().has(PresenceMask::BIT_PROJECTION_RULE));
    assert_eq!(with_rule.summary(), Some(512));
    assert_eq!(with_rule.projection_rule(), Some(rule));
    assert_ne!(no_rule.to_feature_bytes(), with_rule.to_feature_bytes());
}

/// Test 17 (`proj_ordinals_golden`): the four fixed-shape tag enums' `#[repr(u8)]`
/// ordinals equal the committed golden table (`fixtures/gauge/proj_ordinals_v1.toml`).
#[test]
fn proj_ordinals_golden() {
    let actual_sections: [(&str, Vec<(&str, u8)>); 4] = [
        (
            "ValueTag",
            vec![
                ("Exact", ValueTag::Exact as u8),
                ("Interval", ValueTag::Interval as u8),
                ("Quantiles", ValueTag::Quantiles as u8),
                ("Distribution", ValueTag::Distribution as u8),
                ("Ensemble", ValueTag::Ensemble as u8),
                ("Category", ValueTag::Category as u8),
                ("Projected", ValueTag::Projected as u8),
                ("StateOnly", ValueTag::StateOnly as u8),
                ("Refused", ValueTag::Refused as u8),
            ],
        ),
        (
            "KnowledgeTag",
            vec![
                ("Identified", KnowledgeTag::Identified as u8),
                ("Bounded", KnowledgeTag::Bounded as u8),
                ("PriorAssisted", KnowledgeTag::PriorAssisted as u8),
                ("Unidentified", KnowledgeTag::Unidentified as u8),
                ("Unresolved", KnowledgeTag::Unresolved as u8),
                ("ScenarioAxis", KnowledgeTag::ScenarioAxis as u8),
            ],
        ),
        (
            "IntervalTag",
            vec![
                ("CertifiedEnclosure", IntervalTag::CertifiedEnclosure as u8),
                ("FeasibleSet", IntervalTag::FeasibleSet as u8),
                ("Credible", IntervalTag::Credible as u8),
                ("Predictive", IntervalTag::Predictive as u8),
                ("Conformal", IntervalTag::Conformal as u8),
            ],
        ),
        (
            "RegionTag",
            vec![
                ("Sensitivity", RegionTag::Sensitivity as u8),
                ("Confidence", RegionTag::Confidence as u8),
                ("Probabilistic", RegionTag::Probabilistic as u8),
            ],
        ),
    ];

    let mut current_section: Option<&str> = None;
    let mut parsed_count = 0usize;
    for raw_line in ORDINALS_GOLDEN.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("schema_version") {
            continue;
        }
        if let Some(sec) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            current_section = Some(sec);
            continue;
        }
        let sec = current_section.expect("key before section header");
        let (name, val_str) = line.split_once('=').expect("key = ordinal line");
        let expected: u8 = val_str.trim().parse().expect("u8 ordinal");
        let (_, entries) = actual_sections
            .iter()
            .find(|(s, _)| *s == sec)
            .unwrap_or_else(|| panic!("unknown golden section {sec}"));
        let &(_, actual) = entries
            .iter()
            .find(|(n, _)| *n == name.trim())
            .unwrap_or_else(|| panic!("unknown variant {sec}::{}", name.trim()));
        assert_eq!(
            actual,
            expected,
            "frozen ordinal mismatch for {sec}::{}",
            name.trim()
        );
        parsed_count += 1;
    }
    assert_eq!(parsed_count, 9 + 6 + 5 + 3);
    eprintln!(
        "[test 17 proj_ordinals_golden] all 23 frozen ordinals match fixtures/gauge/proj_ordinals_v1.toml"
    );
}
