//! Evaluator-side enrollment. Only the commitments cross this boundary.
//! Both private inputs must be retained by the evaluator to replay the seal.
use frr_core::Digest;
use frr_gen::{
    generated::{generate_world, mini::ID},
    world::{Evaluator, MINI_ADDRESSES, MiniPanel, RequestKey},
};
use serde::{Deserialize, Serialize};
use std::io::Read;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub campaign: Digest,
    pub selection_family: Digest,
    pub index: u64,
    pub evaluator: Digest,
    pub rotation: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commitments {
    pub request: Request,
    pub campaign_commitment: Digest,
    pub address_commitment: Digest,
    pub address_count: u32,
    pub world_card_digest: Digest,
    pub comparison: Pair,
    pub hazard_card: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub mini_world: Digest,
    pub shortline_world: Digest,
    pub mini_card: Digest,
    pub shortline_card: Digest,
    pub shortline_hazard_digest: Digest,
}

impl Commitments {
    pub(super) fn validate(&self) -> Result<(), &'static str> {
        let p = &self.comparison;
        let r = self.request;
        if self.address_count != MINI_ADDRESSES
            || self.address_count < 32
            || r.index == 0
            || p.mini_world == p.shortline_world
            || [
                r.evaluator,
                r.campaign,
                r.selection_family,
                self.world_card_digest,
                self.address_commitment,
                self.campaign_commitment,
                p.mini_world,
                p.shortline_world,
                p.shortline_card,
                self.hazard_card,
            ]
            .contains(&Digest::from_bytes([0; 32]))
        {
            return Err("incomplete mini evaluator commitments");
        }
        if self.world_card_digest != p.mini_card || self.hazard_card != p.shortline_hazard_digest {
            return Err("mini changed its world or inherited intensity law");
        }
        Ok(())
    }
}

/// Check the public v1 scenario binding independently of both the file and
/// the authority that supplied its pool. No law or candidate is needed.
pub fn world_card() -> Result<Digest, &'static str> {
    generate_world(&mut Evaluator::default(), ID, 42)
        .map(|w| w.report.world_card_digest)
        .map_err(|_| "mini world unavailable")
}

/// A live handle is evaluator-only. It cannot be deserialized from a
/// receipt. The panel remains closed and can be passed to intake only
/// after verifying a registration against this exact enrollment.
pub struct Enrollment {
    evaluator: Evaluator,
    panel: MiniPanel,
    bindings: Commitments,
}

impl Enrollment {
    pub fn commitments(&self) -> &Commitments {
        &self.bindings
    }

    pub(super) fn into_parts(self) -> (Evaluator, MiniPanel) {
        (self.evaluator, self.panel)
    }
}

pub fn seal(request: Request, input: impl Read) -> Result<Enrollment, &'static str> {
    const BAD: &str = "expected separate family and address inputs of 32 bytes each";
    let mut material = Vec::with_capacity(65);
    input.take(65).read_to_end(&mut material).map_err(|_| BAD)?;
    if material.len() != 64
        || material[..32] == material[32..]
        || material.chunks_exact(32).any(|b| b.iter().all(|v| *v == 0))
    {
        return Err(BAD);
    }
    let mut evaluator = Evaluator::default();
    evaluator
        .seal_shortline(
            request.rotation,
            material[..32].try_into().map_err(|_| BAD)?,
        )
        .map_err(|_| "Shortline law enrollment failed")?;
    let key = RequestKey {
        campaign: request.campaign,
        selection_family: request.selection_family,
        index: request.index,
    };
    let panel = MiniPanel::seal(
        &mut evaluator,
        key,
        request.evaluator,
        material[32..].try_into().map_err(|_| BAD)?,
    )
    .map_err(|_| "mini panel seal failed")?;
    if panel.intake().is_some() || panel.roster().is_some() {
        return Err("mini panel already ordered");
    }
    let report =
        crate::gen_world::mini_reference(&mut evaluator).map_err(|_| "mini reference failed")?;
    let digest = |field: &str| -> Result<Digest, &'static str> {
        report
            .pointer(field)
            .and_then(|v| v.as_str()?.parse().ok())
            .ok_or("missing paired commitment")
    };
    let bindings = Commitments {
        request,
        campaign_commitment: panel.campaign_commitment(),
        address_commitment: panel.address_commitment(),
        address_count: MINI_ADDRESSES,
        world_card_digest: panel.world_card_digest(),
        comparison: Pair {
            mini_world: digest("/comparison/mini_world")?,
            mini_card: digest("/comparison/mini_card")?,
            shortline_world: digest("/comparison/shortline_world")?,
            shortline_card: digest("/comparison/shortline_card")?,
            shortline_hazard_digest: digest("/shortline_hazard_digest")?,
        },
        hazard_card: digest("/hazard_digest")?,
    };
    bindings.validate()?;
    Ok(Enrollment {
        evaluator,
        panel,
        bindings,
    })
}
