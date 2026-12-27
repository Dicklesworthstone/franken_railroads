//! Sealed world parameters, shared by synthetic generators and their consumers.
use frr_core::{
    ContentHash,
    ids::ClaimRef,
    money::{Currency, FxRate, FxRateKind, MoneyFault},
    quantity::ConversionLawId,
    time::CivilDate,
};
use serde::{Deserialize, Serialize};

/// The empty path is explicit, even for a USD-only world.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxPathCard {
    pub series: Vec<FxPathSeries>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxPathSeries {
    pub from: Currency,
    pub to: Currency,
    pub law: ConversionLawId,
    pub rates: Vec<FxRate>,
}

impl FxPathCard {
    /// Address the synthetic observations before issuing the quotes. A reference
    /// to the complete card here would require a hash to include itself. The
    /// final commitment also binds evidence and the D9 selection of every quote.
    pub fn source_claim(&self) -> ClaimRef {
        let mut bytes = b"frr.gen.daily-observations/v1\0".to_vec();
        for s in &self.series {
            bytes.extend([s.from.code(), s.to.code()]);
            bytes.extend(s.law.get().to_be_bytes());
            bytes.extend((s.rates.len() as u64).to_be_bytes());
            for q in &s.rates {
                bytes.extend(q.observation_date().days_since_unix_epoch().to_be_bytes());
                bytes.extend(q.numerator().to_be_bytes());
                bytes.extend(q.denominator().get().to_be_bytes());
            }
        }
        ClaimRef::from_digest(ContentHash::hash(&bytes))
    }

    /// Validate against the books' independently registered directed pairs and
    /// laws, in currency order. The interval includes the first calendar day.
    /// The returned digest is the only path admitted to the scenario seal.
    pub fn validate(
        &self,
        first: CivilDate,
        days: u32,
        required: &[(Currency, Currency, ConversionLawId)],
    ) -> Result<ContentHash, MoneyFault> {
        if days == 0
            || first.checked_add_days(i64::from(days) - 1).is_err()
            || self.series.len() != required.len()
        {
            return Err(MoneyFault::MissingRate);
        }
        let evidence = self.source_claim();
        let mut bytes = b"frr.gen.fx-path/v1\0".to_vec();
        bytes.extend(evidence.to_bytes());
        let mut previous = None;
        for (s, &(from, to, law)) in self.series.iter().zip(required) {
            if from == to || previous >= Some((from, to)) || (s.from, s.to) != (from, to) {
                return Err(MoneyFault::RateDirectionMismatch);
            }
            previous = Some((from, to));
            if s.law != law || s.rates.len() != days as usize {
                return Err(MoneyFault::MissingRate);
            }
            for (offset, quote) in (0..days).zip(&s.rates) {
                let day = first
                    .checked_add_days(i64::from(offset))
                    .map_err(|_| MoneyFault::MissingRate)?;
                if (quote.from(), quote.to()) != (from, to) {
                    return Err(MoneyFault::RateDirectionMismatch);
                }
                if quote.observation_date() != day
                    || quote.rate_kind() != FxRateKind::DailyReference
                    || quote.conversion_law() != law
                    || quote.evidence() != evidence
                {
                    return Err(MoneyFault::MissingRate);
                }
                bytes.extend(quote.digest().to_bytes());
            }
        }
        Ok(ContentHash::hash(&bytes))
    }
}

/// The same digest check protects the raw decoders and the world-level pins.
pub(crate) fn binding_matches(card: &'static str, matches: bool) -> bool {
    if cfg!(feature = "mut-card-digest-skip") && !matches {
        eprintln!("MUTANT_ACTIVATED: mut-card-digest-skip (accepted substituted {card})");
        return true;
    }
    matches
}

/// Versioned parameter cards for the physical topology producer.
/// Route miles measure the spine. Sidings, spurs and terminal leads carry
/// separate positive track lengths in the generated graph.
#[derive(Clone, Copy)]
pub(crate) struct Card {
    pub id: &'static str,
    pub spine_miles: u32,
    pub customers: u32,
    pub siding_every: u32,
}

impl Card {
    pub fn resolve(name: &str) -> Option<Self> {
        match name.strip_prefix("gen:").unwrap_or(name) {
            "shortline-mini/v1" => Some(Self {
                id: "gen:shortline-mini/v1",
                spine_miles: 16,
                customers: 3,
                siding_every: 3,
            }),
            "shortline/v1" => Some(Self {
                id: "gen:shortline/v1",
                spine_miles: 60,
                customers: 12,
                siding_every: 3,
            }),
            _ => None,
        }
    }

    pub fn digest(self) -> ContentHash {
        let mut bytes = b"frr.gen.topology-card.v1\0".to_vec();
        bytes.extend_from_slice(self.id.as_bytes());
        bytes.push(0);
        for value in [self.spine_miles, self.customers, self.siding_every] {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        ContentHash::hash(&bytes)
    }
}
