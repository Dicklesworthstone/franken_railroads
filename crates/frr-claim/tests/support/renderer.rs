//! BD-0023.1. Use the same delivered cut and typed issuance in the two
//! consumer tests. Only their output adapters differ.
#[path = "../po_epi_10/desk.rs"]
pub mod desk;

use crate::common::{h, leaf_with_value};
use frr_claim::{
    About, Availability, Claim, ClaimUse, ClaimValue, FixedShape, FixtureEvidence,
    ProducerAccessProof,
    claim::registered_refusal_by_code,
    nl::{Display, NlRule, code_of},
    proj,
};
use frr_core::{lane::Taint, time::SourceArtifactRef};

pub struct Sample {
    pub evidence: FixtureEvidence,
    pub claim: Claim<i64>,
    pub request: ClaimUse,
    pub shape: FixedShape,
}

impl Sample {
    pub fn issue(seed: u8, value: ClaimValue<i64>, availability: Availability) -> Self {
        let mut evidence = FixtureEvidence::new();
        let cursor = desk::cursor(1, 4);
        let sources = [h(seed)];
        let cut = desk::delivered_cut(&mut evidence, cursor, &sources).unwrap();
        let read = desk::members(&mut evidence, &sources);
        evidence.insert_producer_proof(ProducerAccessProof::bound(read, Taint::default(), h(33)));
        let mut leaf = leaf_with_value(
            cut,
            read,
            read,
            SourceArtifactRef::from_digest(sources[0]),
            value,
        );
        leaf.availability = availability;
        evidence.insert_estimand(leaf.scope.estimand(), About::Record);
        let claim = Claim::source_leaf(leaf, &evidence).unwrap();
        desk::register(&mut evidence, &claim, None);
        let request = desk::Request::from_claim(
            &mut evidence,
            &claim,
            desk::View {
                cursor: Some(cursor),
                ..desk::View::standard()
            },
        )
        .at(0);
        let shape = proj::encode_at(&claim, desk::at(0)).unwrap();
        Self {
            evidence,
            claim,
            request,
            shape,
        }
    }

    pub fn refused(seed: u8) -> Self {
        let reason =
            registered_refusal_by_code(code_of(NlRule::Nl12).unwrap(), "no assignment", "NL-12");
        Self::issue(seed, ClaimValue::Refused(*reason), Availability::Current)
    }

    pub fn display(&self) -> Display<'_> {
        Display {
            claim: self.claim.id(),
            scope: Some(self.claim.scope()),
            features: &self.shape,
            observed_at: Some(desk::at(0)),
            count: None,
            explanation: None,
            repair_hint: None,
        }
    }
}
