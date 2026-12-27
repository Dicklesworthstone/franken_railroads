//! Family-level random inputs, independent of world and comparison addresses.
//! All draws are registered Philox words. A rejection advances only the
//! ordinal of its own (source, parameter) pair, never a neighbouring law.
use crate::world::{FixedPointRate, WorldError, invalid};
use frr_core::{
    Digest,
    ids::CardRef,
    key::{EntityKey, EntityKind, EntityKindRegistry},
    rng::{
        ColourTag, DrawKey, OrdinalLawId, ResolvedStream, StreamId, StreamMeaning, StreamRegistry,
        StreamSpec, UsageUnit,
    },
};

const LAW: StreamId = StreamId::new(0x4652_5208);
const SCALE: u64 = 1 << 30;
const UNIT: u64 = 2 * SCALE * SCALE;
const WORD_LIMIT: u64 = 1 << 16;

pub(super) struct Draw {
    world: u64,
    kind: EntityKind,
    streams: StreamRegistry,
}

impl Draw {
    pub(super) fn new(namespace: Digest, prior: Digest) -> Result<Self, WorldError> {
        let kinds =
            EntityKindRegistry::built_in().map_err(|_| invalid("hazard entity registry"))?;
        let kind = kinds.kind(1).map_err(|_| invalid("hazard scenario kind"))?;
        let law = OrdinalLawId::new(1);
        let stream = ResolvedStream::from_spec(
            StreamSpec {
                id: LAW,
                meaning: "Shortline family hazard hyperprior",
                keyed_by: kind,
                exogenous: true,
                unit: UsageUnit::OperatingSetup,
                card: CardRef::from_digest(prior),
                colour: ColourTag::Unrated,
                beyond_card: false,
            },
            StreamMeaning {
                draws: "base log rate, increasing coefficients and latent susceptibility".into(),
                consumer: "frr-gen::generated::shortline::hazard".into(),
            },
            law,
            None,
        )
        .map_err(|_| invalid("hazard stream meaning"))?;
        let streams = StreamRegistry::new(
            kinds,
            [(law, "parameter-local rejection sample word/v1".into())],
            [stream],
        )
        .map_err(|_| invalid("hazard stream registry"))?;
        let mut prefix = [0; 8];
        prefix.copy_from_slice(&namespace.as_bytes()[..8]);
        Ok(Self {
            world: u64::from_be_bytes(prefix),
            kind,
            streams,
        })
    }

    pub(super) fn parameter(&self, source: u16, axis: u16) -> Result<Parameter<'_>, WorldError> {
        let serial = (u64::from(source) << 16) | u64::from(axis);
        let entity = EntityKey::new_checked(self.kind, serial)
            .map_err(|_| invalid("hazard parameter key"))?;
        Ok(Parameter {
            streams: &self.streams,
            at: DrawKey {
                world: self.world,
                stream: LAW,
                entity,
                ordinal: 0,
            },
        })
    }
}

pub(super) struct Parameter<'a> {
    streams: &'a StreamRegistry,
    at: DrawKey,
}

impl Parameter<'_> {
    fn word(&mut self) -> Result<u32, WorldError> {
        if self.at.ordinal >= WORD_LIMIT {
            return Err(WorldError::BudgetExhausted);
        }
        let word = self
            .streams
            .draw_u32(&self.at)
            .map_err(|_| invalid("hazard draw address"))?;
        self.at.ordinal += 1;
        Ok(word)
    }

    pub(super) fn latent_source(&mut self) -> Result<u16, WorldError> {
        // Uniform over five sources, without modulo bias.
        loop {
            let choice = self.word()? >> 29;
            if choice < 5 {
                return Ok(choice as u16);
            }
        }
    }

    // Von Neumann's alternating series test. For x in [0,1] the chance
    // of n descending uniforms below x is x^n/n!, so even parity accepts
    // with probability exp(-x). Refuse a tie between random values.
    fn unit_trial(&mut self, mut bound: u64) -> Result<bool, WorldError> {
        let mut even = true;
        let mut first = true;
        loop {
            let u = (u64::from(self.word()?) << 29) | (u64::from(self.word()?) >> 3);
            if !first && u == bound {
                return Err(invalid("ambiguous hazard draw order"));
            }
            if u >= bound {
                return Ok(even);
            }
            bound = u;
            first = false;
            even = !even;
        }
    }

    fn accept(&mut self, mut exponent: u128) -> Result<bool, WorldError> {
        while exponent >= u128::from(UNIT) {
            if !self.unit_trial(UNIT)? {
                return Ok(false);
            }
            exponent -= u128::from(UNIT);
        }
        self.unit_trial(exponent as u64)
    }

    // Propose Exp(1) as an independent geometric whole part and a
    // fraction with density proportional to exp(-u) on [0,1). Midpoints
    // at resolution 2^-29 give odd numerators in units of 2^-30.
    // exp(-x) * exp(-(x-1)^2/2) is proportional to exp(-x^2/2).
    fn magnitude(&mut self) -> Result<u64, WorldError> {
        loop {
            let mut x = (u64::from(self.word()? >> 3) << 1) | 1;
            if !self.unit_trial(x * (2 * SCALE))? {
                continue;
            }
            while self.unit_trial(UNIT)? {
                x = x.checked_add(SCALE).ok_or(WorldError::BudgetExhausted)?;
            }
            let d = u128::from(x.abs_diff(SCALE));
            if self.accept(d * d)? {
                return Ok(x);
            }
        }
    }

    pub(super) fn coefficient(&mut self) -> Result<i64, WorldError> {
        // The odd numerator makes a half-tie impossible at scale 1000.
        let milli =
            (u128::from(self.magnitude()?) * 1000 + u128::from(SCALE / 2)) / u128::from(SCALE);
        i64::try_from(milli).map_err(|_| invalid("hazard coefficient overflow"))
    }

    pub(super) fn baseline(&mut self, anchor: u64) -> Result<FixedPointRate, WorldError> {
        let magnitude = self.magnitude()?;
        let negative = self.word()? & 1 == 1;
        baseline(anchor, magnitude, negative)
    }
}

// Quantize the new lognormal *input* to trillionths before giving the
// v2 compiler its lambda0. For z = |N| / 2 <= 8, the tail starting at
// k=65 is below 1 + 8/65 + (8/65)^2 + ... < 2 times the 65th term.
// Backward substitution encloses exp(z). A large draw or ambiguous
// rounding refuses the seal. Never clip the tail or select another seed.
fn baseline(anchor: u64, magnitude: u64, negative: bool) -> Result<FixedPointRate, WorldError> {
    const ONE: u128 = 1_000_000_000_000_000_000_000;
    let error = || invalid("hazard prior outside representable domain");
    if anchor == 0 || magnitude > 16 * SCALE {
        return Err(error());
    }
    let (mut lo, mut hi) = (ONE, 2 * ONE);
    for k in (1..=65_u128).rev() {
        let divisor = k * u128::from(2 * SCALE);
        lo = ONE + lo * u128::from(magnitude) / divisor;
        hi = ONE + (hi * u128::from(magnitude)).div_ceil(divisor);
    }
    let ticks = |bound: u128| {
        let (n, d) = if negative { (ONE, bound) } else { (bound, ONE) };
        let value = n.checked_mul(u128::from(anchor)).ok_or_else(error)?;
        let (whole, rem) = (value / d, value % d);
        let up = rem > d - rem || (rem == d - rem && whole % 2 == 1);
        u64::try_from(whole + u128::from(up)).map_err(|_| error())
    };
    let n = ticks(lo)?;
    if n == 0 || n != ticks(hi)? {
        return Err(error());
    }
    Ok(FixedPointRate::new(n, 12))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lognormal_anchor_scale_and_tail() {
        for (draw, negative, expected) in [
            (0, false, 1_000_000),
            (SCALE, false, 1_648_721),
            (SCALE, true, 606_531),
            (2 * SCALE, false, 2_718_282),
            (2 * SCALE, true, 367_879),
            (16 * SCALE, false, 2_980_957_987),
        ] {
            assert_eq!(
                baseline(1_000_000, draw, negative).unwrap().parts(),
                (expected, 12)
            );
        }
        assert!(baseline(0, SCALE, false).is_err());
        assert!(baseline(1, 16 * SCALE, true).is_err());
        assert!(baseline(1, 16 * SCALE + 1, false).is_err());
        assert!(baseline(u64::MAX, 16 * SCALE, false).is_err());
        eprintln!("Checked exp(0), exp(±0.5), exp(±1), exp(8), zero, tail and overflow refusals");
    }
}
