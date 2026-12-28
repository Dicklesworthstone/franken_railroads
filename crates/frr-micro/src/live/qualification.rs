//! Qualification is a world input, never a property inferred from a
//! successful integration. The manifest supplies the independently
//! reviewed receipt pin. Differential production belongs to BD-0265.2
//! and BD-0280, not to the live scheduler.

use super::Profile;
use frr_core::{Blake3, quantity::Determinism};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Comparison {
    pub case: Blake3,
    pub reference_ns: u64,
    pub candidate_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Differential {
    /// Digest of this suite's evidence, with its tested inputs and builds.
    pub evidence: Blake3,
    /// Canonical case order. Check the worst case, never the average.
    pub cases: Vec<Comparison>,
}

const EMPTY: Blake3 = Blake3::from_bytes([0; 32]);

impl Differential {
    fn passes(&self) -> bool {
        self.evidence != EMPTY
            && !self.cases.is_empty()
            && self.cases.windows(2).all(|w| w[0].case < w[1].case)
            && self.cases.iter().all(|c| {
                c.case != EMPTY
                    && c.reference_ns > 0
                    && c.candidate_ns > 0
                    && u128::from(c.candidate_ns.abs_diff(c.reference_ns)) * 3600
                        <= u128::from(c.reference_ns)
            })
    }
    fn encode(&self, bytes: &mut Vec<u8>) {
        bytes.extend(self.evidence.as_bytes());
        bytes.extend((self.cases.len() as u64).to_le_bytes());
        for case in &self.cases {
            bytes.extend(case.case.as_bytes());
            bytes.extend(case.reference_ns.to_le_bytes());
            bytes.extend(case.candidate_ns.to_le_bytes());
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoMicro5 {
    pub profile: Blake3,
    pub ta7: Differential,
    pub t_kern_2: Differential,
}

impl PoMicro5 {
    pub fn digest(&self) -> Blake3 {
        let mut bytes = b"frr.micro.live.PO-MICRO-5.v1\0".to_vec();
        bytes.extend(self.profile.as_bytes());
        self.ta7.encode(&mut bytes);
        self.t_kern_2.encode(&mut bytes);
        Blake3::hash(&bytes)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LiveIdentity {
    profile: Blake3,
    receipt: Option<Blake3>,
}

impl LiveIdentity {
    pub(super) fn select(profile: &Profile, reviewed: Option<(Blake3, &PoMicro5)>) -> Self {
        let receipt = reviewed.and_then(|(pin, r)| {
            (pin != EMPTY
                && r.profile == profile.identity()
                && r.ta7.evidence != r.t_kern_2.evidence
                && r.ta7.passes()
                && r.t_kern_2.passes()
                && r.digest() == pin)
                .then_some(pin)
        });
        Self {
            profile: profile.identity(),
            receipt,
        }
    }
    pub fn determinism(self) -> Determinism {
        if self.receipt.is_some() {
            Determinism::D0
        } else {
            Determinism::D2
        }
    }
    pub fn receipt(self) -> Option<Blake3> {
        self.receipt
    }
    pub fn digest(self) -> Blake3 {
        let mut bytes = b"frr.micro.live.world.v1\0".to_vec();
        bytes.extend(self.profile.as_bytes());
        bytes.push(if self.receipt.is_some() { 0 } else { 2 });
        bytes.extend(self.receipt.unwrap_or(EMPTY).as_bytes());
        Blake3::hash(&bytes)
    }
}
