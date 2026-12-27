//! Seven-day discovery worlds for the exact oracle. Membership is sealed
//! before intake. Only the ordering is resolved after accepting the two
//! comparators. This never grants blinded-policy qualification.
use super::*;
use crate::generated::{
    GeneratedWorld, generate_world,
    mini::{DAYS, ID},
};

pub const MINI_ADDRESSES: u32 = 32;

/// The evaluator retains the pool. No seed, address or observation is
/// returned on the public side of the intake boundary.
pub struct MiniPanel {
    campaign: Campaign,
    addresses: Digest,
    worlds: Vec<GeneratedWorld>,
    roster: Option<(Digest, Digest)>,
}

impl MiniPanel {
    pub fn seal(
        store: &mut Evaluator,
        key: RequestKey,
        evaluator: Digest,
        material: [u8; 32],
    ) -> Result<Self, WorldError> {
        let law = store
            .shortline_law()
            .ok_or_else(|| invalid("no enrolled Shortline law"))?;
        let policy = root(
            "frr.mini.policy/v1",
            (
                ID,
                MINI_ADDRESSES,
                law.compiled_commitment()?,
                "blake3-keyed:campaign,slot;u64be;order-by-intake-and-world",
            ),
        )?;
        let campaign = Campaign::begin(key, policy, evaluator, material)?;
        let mut seen = std::collections::BTreeSet::new();
        let mut worlds = Vec::new();
        let mut members = Vec::new();
        for slot in 0..MINI_ADDRESSES {
            let salt = root("frr.mini.slot/v1", (campaign.precommit(), slot))?;
            let draw = blake3::keyed_hash(&material, salt.as_bytes());
            let mut word = [0; 8];
            word.copy_from_slice(&draw.as_bytes()[..8]);
            let world = generate_world(store, ID, u64::from_be_bytes(word))?;
            let row = store
                .record(&world.sealed)
                .map_err(|_| invalid("lost mini seal"))?;
            let address = row.disclosure.streams.world;
            if !seen.insert(address.philox_world()) {
                return Err(invalid("repeated mini address"));
            }
            members.push((
                slot,
                address.0,
                row.roots.namespace,
                world.sealed.commitment(),
                world.report.world_card_digest,
            ));
            worlds.push(world);
        }
        let addresses = root("frr.mini.pool/v1", (campaign.precommit(), members))?;
        Ok(Self {
            campaign,
            addresses,
            worlds,
            roster: None,
        })
    }

    pub fn address_commitment(&self) -> Digest {
        self.addresses
    }
    pub fn campaign_commitment(&self) -> Digest {
        self.campaign.precommit()
    }
    pub fn world_card_digest(&self) -> Digest {
        self.worlds[0].report.world_card_digest
    }
    /// (intake commitment, ordered roster commitment), absent before intake.
    pub fn intake(&self) -> Option<(Digest, Digest)> {
        self.roster
    }

    pub fn accept(&mut self, request: Intake) -> Result<Digest, WorldError> {
        if request.clusters != MINI_ADDRESSES {
            return Err(invalid("mini intake requires the complete sealed pool"));
        }
        let intake = self.campaign.accept(request)?;
        let mut rank = BTreeMap::new();
        for world in &self.worlds {
            let id = world.sealed.commitment();
            rank.insert(id, root("frr.mini.order/v1", (self.addresses, intake, id))?);
        }
        self.worlds.sort_by_key(|w| rank[&w.sealed.commitment()]);
        let members = self
            .worlds
            .iter()
            .map(|w| w.sealed.commitment())
            .collect::<Vec<_>>();
        let roster = root("frr.mini.roster/v1", (self.addresses, intake, members))?;
        self.roster = Some((intake, roster));
        Ok(roster)
    }

    pub fn roster(&self) -> Option<&[GeneratedWorld]> {
        self.roster.map(|_| self.worlds.as_slice())
    }
}

/// Scorer's comparison of two sealed worlds. The public tags are scoped to
/// the pair. They cannot link the hidden intensity law across other reports.
#[derive(Debug, PartialEq, Eq)]
pub struct MiniComparison {
    pub shortline_yard_digest: Digest,
    pub shortline_hazard_digest: Digest,
    pub hazard_digest: Digest,
    pub window: TickInterval,
    pub loaded_car_mm: u128,
    pub hazmat_car_mm: u128,
}

impl Evaluator {
    pub fn mini_comparison(
        &self,
        grant: &Recipient,
        mini: &SealedWorld,
        parent: &SealedWorld,
    ) -> Result<MiniComparison, WorldError> {
        let denied = || invalid("scorer and corresponding Shortline worlds required");
        let sub = self.open(grant, mini).map_err(|_| denied())?;
        let full = self.open(grant, parent).map_err(|_| denied())?;
        let scope = &self.record(mini).map_err(|_| denied())?.disclosure;
        let reference = &self.record(parent).map_err(|_| denied())?.disclosure;
        let t = sub.generated.ok_or_else(denied)?;
        let card = t.mini_card()?;
        let yard = full
            .generated
            .ok_or_else(denied)?
            .shortline_setup(full.operating)?
            .yard_digest;
        if yard != t.yard
            || scope.regimes != reference.regimes
            || scope.use_case != WorldUse::Discovery
            || reference.use_case != WorldUse::Discovery
            || scope.horizon_ms != i64::from(DAYS) * 86_400_000
        {
            return Err(denied());
        }
        let law = sub.hazard.ok_or_else(denied)?;
        if !law
            .sources()
            .iter()
            .any(|s| s.kind() == HazardSourceKind::HazmatReleaseGivenDerailment)
        {
            return Err(invalid("missing conditional hazmat rate"));
        }
        #[cfg(feature = "mut-mini-own-hazard-card")]
        let replacement = {
            eprintln!("MUTANT_ACTIVATED: mut-mini-own-hazard-card (independent mini law)");
            crate::generated::shortline::draw_hazard(999, &[81; 32])?.1
        };
        #[cfg(feature = "mut-mini-own-hazard-card")]
        let law = &replacement;
        let tag = |law: &HazardCard| {
            root(
                "frr.mini.law-tag/v1",
                (mini.id, parent.id, law.compiled_commitment()?),
            )
        };
        let hazard_digest = tag(law)?;
        let shortline_hazard_digest = tag(full.hazard.ok_or_else(denied)?)?;
        if hazard_digest != shortline_hazard_digest {
            return Err(invalid("mini comparison changed the parent intensity law"));
        }
        let window = TickInterval {
            start: Tick::ZERO,
            end: Tick::new(scope.horizon_ms),
        };
        // Integrate only the parts of a scheduled trip preceding each
        // setout. Empty returns and spare cars have no loaded exposure.
        let mut loaded_car_mm = 0_u128;
        for job in &t.schedules {
            let mut cargo = t
                .orders
                .iter()
                .filter(|o| job.value.vehicles.contains(&o.value.car))
                .collect::<Vec<_>>();
            for id in &job.value.legs {
                let (row, leg) = t
                    .services
                    .iter()
                    .zip(&t.legs)
                    .find(|(s, _)| s.key == *id)
                    .ok_or_else(denied)?;
                if row.value.window.start < window.start || row.value.window.end > window.end {
                    return Err(denied());
                }
                for edge in &leg.spec().route {
                    loaded_car_mm += cargo.len() as u128 * u128::from(edge.span.length().get());
                }
                cargo.retain(|o| o.value.destination != row.value.destination);
            }
            if !cargo.is_empty() {
                return Err(invalid("mini load never set out"));
            }
        }
        Ok(MiniComparison {
            shortline_yard_digest: yard,
            shortline_hazard_digest,
            hazard_digest,
            window,
            loaded_car_mm,
            hazmat_car_mm: if card.hazmat { loaded_car_mm } else { 0 },
        })
    }
}
