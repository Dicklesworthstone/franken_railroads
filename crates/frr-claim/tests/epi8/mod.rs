//! Shared synthetic issue data, independent byte expectations and registry inputs.
use crate::common::{MemoryEvidenceReader, base_leaf_request, default_clocks, h};
use frr_claim::{proj::PolicyProjection, *};
use frr_core::{
    ContentHash,
    ids::{ClaimId, UnitRef},
    time::{Bound, Bounds, UtcMillis},
};
use serde::Deserialize;
use std::{num::NonZeroU32, sync::OnceLock};

const MANIFEST: &str = include_str!("../../../../fixtures/permanent/gauge/epi8/MANIFEST.toml");
const INPUT: &str = include_str!("../../../../fixtures/permanent/gauge/epi8/claims.toml");
const EXPECTED: &str = include_str!("../../../../fixtures/permanent/gauge/epi8/expected.toml");
const CAPTURE: &str = include_str!("../../../../fixtures/permanent/gauge/epi8/capture.toml");
pub const ORDINALS: &str = include_str!("../../../../fixtures/gauge/proj_ordinals_v1.toml");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub version: u16,
    pub scale: NonZeroU32,
    pub unit: String,
    pub first_known_ms: i64,
    pub observed_ms: i64,
    pub rule: String,
    pub category: String,
    pub basis: String,
    pub samples: [i64; 3],
    pub quantiles: [(u32, i64); 3],
    pub interval: [i64; 2],
    pub credible_ppm: u32,
    pub drop_millinat: u32,
    pub projected: i64,
    pub refusal: u16,
    pub cases: Vec<String>,
    pub wording: std::collections::BTreeMap<String, String>,
}

pub fn fixture() -> &'static Input {
    static DATA: OnceLock<Input> = OnceLock::new();
    DATA.get_or_init(|| {
        let manifest: toml::Table = toml::from_str(MANIFEST).unwrap();
        let files = &manifest["files"];
        assert_eq!(files.as_table().unwrap().len(), 3);
        for (name, text) in [
            ("claims.toml", INPUT),
            ("expected.toml", EXPECTED),
            ("capture.toml", CAPTURE),
        ] {
            assert_eq!(
                files[name].as_str().unwrap(),
                ContentHash::hash(text.as_bytes()).to_string(),
                "{name}"
            );
        }
        assert_eq!(
            manifest["ordinals_blake3"].as_str().unwrap(),
            ContentHash::hash(ORDINALS.as_bytes()).to_string()
        );
        let capture: toml::Table = toml::from_str(CAPTURE).unwrap();
        let row = &capture["capture"][0];
        assert_eq!(row["inputs_digest"], files["claims.toml"]);
        assert_eq!(row["outputs_digest"], files["expected.toml"]);
        for field in [
            "oracle",
            "version",
            "platform",
            "command",
            "captured_by",
            "date",
            "licence",
            "candidate_independence",
        ] {
            assert!(!row[field].as_str().unwrap().trim().is_empty(), "{field}");
        }
        let data: Input = toml::from_str(INPUT).unwrap();
        assert_eq!(data.cases.len(), 13);
        assert_eq!(data.wording.len(), 4);
        eprintln!(
            "BD-0334 reference inputs and expectations verified, manifest BLAKE3 {}",
            ContentHash::hash(MANIFEST.as_bytes())
        );
        data
    })
}

pub fn expected() -> &'static toml::Table {
    static DATA: OnceLock<toml::Table> = OnceLock::new();
    DATA.get_or_init(|| toml::from_str(EXPECTED).unwrap())
}

pub fn leaf(edit: impl FnOnce(&mut SourceLeafRequest<i64>)) -> Claim<i64> {
    let (reader, cut, used, access, source) = MemoryEvidenceReader::standard();
    let mut request = base_leaf_request(cut, used, access, source);
    let d = fixture();
    request.unit = UnitRef::from_digest(ContentHash::hash(d.unit.as_bytes()));
    request.clocks = default_clocks(d.first_known_ms, 50);
    edit(&mut request);
    let claim = Claim::source_leaf(request, &reader).unwrap();
    claim.verify_id().unwrap();
    claim
}

pub fn rule() -> ProjectionRuleRef {
    ProjectionRuleRef::from_digest(ContentHash::hash(fixture().rule.as_bytes()))
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Issued {
    ExactZero,
    StateOnly,
    Refused,
    Sensitivity,
    PriorSensitivity,
    Credible,
    Conformal,
    Confidence,
    Quantiles,
    Distribution,
    DistributionMedian,
    Ensemble,
    EnsembleMedian,
    Category,
    Projected,
    Reservation,
}

pub fn claim(case: &str) -> Claim<i64> {
    let case: Issued = serde_json::from_value(case.into()).expect("named BD-0334 input");
    let d = fixture();
    let artifact = ContentHash::hash(&serde_json::to_vec(&d.samples).unwrap());
    leaf(|r| {
        r.value = match case {
            Issued::ExactZero => ClaimValue::Exact(0),
            Issued::StateOnly => ClaimValue::StateOnly,
            Issued::Refused => ClaimValue::Refused(*claim::registered_refusal_by_code(
                d.refusal,
                "unsupported joint use",
                "frr-claim::shared_track",
            )),
            Issued::Sensitivity
            | Issued::PriorSensitivity
            | Issued::Credible
            | Issued::Conformal
            | Issued::Confidence => {
                let level = CoverageLevel::from_ppm(d.credible_ppm).unwrap();
                let calibration = CalibrationRef::from_digest(h(12));
                let kind = match case {
                    Issued::Credible => IntervalKind::Credible(level),
                    Issued::Conformal => IntervalKind::Conformal { level, calibration },
                    Issued::Confidence => IntervalKind::CertifiedEnclosure {
                        region: RegionSemantics::Confidence(ConfidenceRegion::new(
                            level,
                            RegionTarget::Scalar {
                                functional: FunctionalDefinitionId::from_digest(h(13)),
                            },
                            RegionConstruction::ExactPivot {
                                method: MethodCardId::from_digest(h(14)),
                            },
                            vec![],
                            calibration,
                        )),
                    },
                    _ => IntervalKind::CertifiedEnclosure {
                        region: RegionSemantics::Sensitivity(SensitivityDomain::new(
                            DomainRule::LikelihoodDrop {
                                max_drop_millinat: d.drop_millinat,
                                profile_over: vec![],
                            },
                            MethodCardId::from_digest(h(14)),
                        )),
                    },
                };
                r.knowledge = if case == Issued::PriorSensitivity {
                    KnowledgeState::PriorAssisted(PriorSensitivityRef::from_digest(h(17)))
                } else {
                    KnowledgeState::Bounded(BoundWitnessRef::from_digest(h(18)))
                };
                let [lo, hi] = d.interval.map(Bound::Closed);
                ClaimValue::Interval {
                    ends: Bounds::new(lo, hi).unwrap(),
                    kind,
                }
            }
            Issued::Quantiles => ClaimValue::Quantiles(
                d.quantiles
                    .map(|(p, q)| (CoverageLevel::from_ppm(p).unwrap(), q))
                    .to_vec(),
            ),
            Issued::Distribution | Issued::DistributionMedian => {
                ClaimValue::Distribution(DistributionRef::from_digest(artifact))
            }
            Issued::Ensemble | Issued::EnsembleMedian => ClaimValue::Ensemble {
                index: RealizationSpaceRef::from_digest(h(19)),
                artifact,
            },
            Issued::Category => ClaimValue::Category(CategoryRef::from_digest(ContentHash::hash(
                d.category.as_bytes(),
            ))),
            Issued::Projected => ClaimValue::Projected {
                value: d.projected,
                policy: rule(),
                basis: ClaimId::from_digest(ContentHash::hash(d.basis.as_bytes())),
            },
            Issued::Reservation => {
                r.colour = EvidenceColour::Estimated;
                r.guards = GuardReceiptSet::new(vec![GuardWitness::new(
                    promote::policy_bound_guard(),
                    GuardRevisionRef::from_digest(h(88)),
                    h(89),
                    None,
                )]);
                ClaimValue::Exact(50)
            }
        };
    })
}

pub fn policy(claim: &Claim<i64>, summary_rule: Option<ProjectionRuleRef>) -> PolicyProjection {
    PolicyProjection {
        version: fixture().version,
        unit: claim.unit(),
        scale: fixture().scale,
        summary_rule,
    }
}

pub fn vector(case: &str) -> FixedShape {
    let issued = claim(case);
    let spec = policy(&issued, case.ends_with("_median").then(rule));
    let result = spec
        .project(
            &issued,
            UtcMillis::new(fixture().observed_ms),
            |id, requested| {
                assert_eq!(id, issued.id());
                assert_eq!(requested, rule());
                let mut sample = fixture().samples;
                sample.sort_unstable();
                Some(RegisteredSummary::new(requested, sample[1].into()))
            },
        )
        .unwrap();
    proj::conforms(&result).unwrap();
    eprintln!(
        "{case} -> {:?}, mask {:#06x}, knowledge {:?}",
        result.value_tag(),
        result.presence().bits(),
        result.knowledge_tag()
    );
    result
}

pub fn rc620(error: ClaimRefusal) {
    let row = error.refusal().expect("RC-620 must be active");
    eprintln!("{}: {}", row.code, row.message);
    assert_eq!(
        i64::from(row.code.raw()),
        expected()["rc_projection"].as_integer().unwrap()
    );
    assert_eq!(
        i64::from(row.exit.0),
        expected()["exit"].as_integer().unwrap()
    );
    assert_eq!(error.row_name(), Some("Claim projection refused"));
}
