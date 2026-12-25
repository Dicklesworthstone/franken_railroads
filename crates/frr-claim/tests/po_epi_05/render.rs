use crate::{
    generator::{self, Sample},
    graph::Graph,
};
use frr_claim::{nl::*, *};
use frr_core::ContentHash;
use proptest::{prelude::*, test_runner::TestCaseResult};

pub fn faithful<'a>(claim: &'a Claim<i64>, features: &'a FixedShape) -> Display<'a> {
    Display {
        claim: claim.id(),
        scope: Some(claim.scope()),
        features,
        observed_at: None,
        count: None,
        explanation: None,
        repair_hint: None,
    }
}

#[derive(Clone, Copy, Debug)]
enum Surface {
    Reference,
    GeneratedDoc,
}

impl Surface {
    fn check(
        self,
        claim: &Claim<i64>,
        shown: Display<'_>,
    ) -> Result<Vec<u8>, Box<frr_core::refusal::Refusal>> {
        let features = shown.features;
        let doc = shown.checked(claim, None)?;
        Ok(match self {
            Self::Reference => features.to_feature_bytes(),
            Self::GeneratedDoc => serde_json::to_vec(&doc).unwrap(),
        })
    }
}

fn check(sample: Sample) -> TestCaseResult {
    let mut g = Graph::new();
    let input = sample.claim.id().digest();
    let source = |suffix: u8| {
        let mut bytes = input.to_bytes().to_vec();
        bytes.push(suffix);
        ContentHash::hash(&bytes)
    };
    let refused = g.leaf(
        source(1),
        ClaimValue::Refused(*claim::registered_refusal_by_code(
            code_of(NlRule::Nl12).unwrap(),
            "no assignment",
            "NL-12",
        )),
        |_| {},
    );
    let stale = g.leaf(source(2), sample.claim.value().clone(), |r| {
        r.availability = Availability::Stale
    });
    let hidden = g.leaf(source(3), ClaimValue::StateOnly, |r| {
        r.availability = Availability::Redacted
    });
    let number = proj::encode(&sample.claim);
    let redacted = proj::encode(&hidden);
    for surface in [Surface::Reference, Surface::GeneratedDoc] {
        for c in [&sample.claim, &refused, &stale, &hidden] {
            let shape = proj::encode(c);
            let encoded = surface.check(c, faithful(c, &shape)).unwrap();
            match surface {
                Surface::Reference => prop_assert_eq!(encoded, shape.to_feature_bytes()),
                Surface::GeneratedDoc => {
                    let doc: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
                    prop_assert_eq!(&doc["claim"], &serde_json::to_value(c.id()).unwrap());
                    prop_assert_eq!(&doc["scope"], &serde_json::to_value(c.scope()).unwrap());
                    prop_assert_eq!(&doc["features"], &serde_json::to_value(shape).unwrap());
                }
            }
        }
        let denied = |c: &Claim<i64>, display: Display<'_>, case: &str| -> TestCaseResult {
            let result = surface.check(c, display);
            let Err(reason) = result else {
                return Err(TestCaseError::fail(format!("{surface:?} allowed {case}")));
            };
            prop_assert_eq!(
                Some(reason.code.raw()),
                code_of(NlRule::Render),
                "wrong rejection for {:?} {}",
                surface,
                case
            );
            let expected = if case == "value" {
                NlRule::Nl6
            } else {
                NlRule::Render
            };
            prop_assert_eq!(
                reason.binding_rule.as_str(),
                format!("NL-{}", expected as u8),
                "wrong predicate for {:?} {}",
                surface,
                case
            );
            Ok(())
        };
        denied(&refused, faithful(&refused, &number), "value")?;
        let mut scope = faithful(&sample.claim, &number);
        scope.scope = None;
        denied(&sample.claim, scope, "scope")?;
        denied(&stale, faithful(&stale, &number), "availability")?;
        for what in ["count", "explanation", "repair"] {
            let mut shown = faithful(&hidden, &redacted);
            match what {
                "count" => shown.count = Some(0),
                "explanation" => shown.explanation = Some("three cars on hidden track"),
                _ => shown.repair_hint = Some("contact the withheld owner"),
            }
            denied(&hidden, shown, what)?;
        }
    }
    Ok(())
}

pub fn sweep() -> Result<(), String> {
    generator::run(NlRule::Render, check)
}

#[test]
fn valid_shape_does_not_authorize_a_different_value() {
    let mut g = Graph::new();
    let source = ContentHash::hash(b"car count");
    let real = g.leaf(source, ClaimValue::Exact(31), |_| {});
    let replacement = g.leaf(
        ContentHash::hash(b"siding capacity"),
        ClaimValue::Exact(90),
        |_| {},
    );
    let wrong = proj::encode(&replacement);
    proj::conforms(&wrong).unwrap();
    let result = faithful(&real, &wrong).checked(&real, None).err().unwrap();
    assert_eq!(Some(result.code.raw()), code_of(NlRule::Render));
    eprintln!(
        "individually valid shapes cannot be swapped: {}",
        result.code
    );
}
