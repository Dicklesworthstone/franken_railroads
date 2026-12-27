//! Synthetic hump workload, using the registered Mini physical approach.
//! The checked yard document stays with Hump. The selected volume and the
//! full world card are scenario inputs, independent of layout identity.
mod rows;

pub use rows::{Arrival, Departure, HumpSetup};

use super::{
    Card, DAY, Digest, Evaluator, GRANT_END, GeneratedWorld, Tick, WorldError, invalid, registry,
    root,
};
use frr_yard::{BlockToTrackPlanRef, FixtureYard, SortSpec, YardId};
use serde::{Deserialize, Serialize};

pub const ID: &str = "gen:hump-fixture/v1";
const CARD: &str = include_str!("../../cards/hump-fixture-v1.toml");
const YARD: &str = include_str!("../../../../fixtures/yard/fx-hump-1.toml");
const MISMATCH: WorldError = WorldError::CardBindingMismatch { card: "fx-hump-1" };

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CardFile {
    schema_version: u16,
    id: String,
    layout: String,
    parameters: Digest,
    yard: String,
    yard_digest: Digest,
    basis: String,
    cars_per_train: u16,
    car_length_mm: u64,
    nominal_sort_ms: i64,
    shift_ms: i64,
    opening_track: u32,
    default_per_mille: u16,
    loads_per_mille: [u16; 8],
}

/// Public scenario metadata. The actual yard digest is read from the
/// materialized table separately from the fixture pin in this report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct HumpReport {
    pub card_digest: Digest,
    pub fx_hump_1_digest: Digest,
    pub basis: &'static str,
    pub load_per_mille: u16,
    pub arrivals_per_day: u16,
}

pub struct HumpCard {
    card: CardFile,
    fixture: FixtureYard,
    report: HumpReport,
}

impl HumpCard {
    /// None selects the card's default load. Only registered variants exist.
    pub fn load(load_per_mille: Option<u16>) -> Result<Self, WorldError> {
        Self::checked(CARD, YARD, load_per_mille)
    }

    /// Check a checkout against the registered world card. Pin the original
    /// yard bytes before decoding, even when the replacement is valid TOML.
    pub fn checked(text: &str, yard: &str, load: Option<u16>) -> Result<Self, WorldError> {
        let card: CardFile = toml::from_str(text).map_err(|_| MISMATCH)?;
        if text != CARD
            || card.schema_version != 1
            || card.id != ID
            || card.yard != "fx-hump-1"
            || card.basis != "Synthetic"
            || card.layout != "gen:shortline-mini/v1"
            || Card::resolve(&card.layout).map(|c| c.digest()) != Some(card.parameters)
        {
            return Err(MISMATCH);
        }
        if Digest::hash(yard.as_bytes()) != card.yard_digest {
            if !cfg!(feature = "mut-hump-skip-digest") {
                return Err(MISMATCH);
            }
            eprintln!("MUTANT_ACTIVATED: mut-hump-skip-digest (substituted fx-hump-1)");
        }
        let fixture = FixtureYard::parse(
            yard,
            YardId::new(2),
            BlockToTrackPlanRef { id: 2, version: 1 },
        )
        .map_err(|_| MISMATCH)?;
        let load_per_mille = load.unwrap_or(card.default_per_mille);
        if !card.loads_per_mille.contains(&load_per_mille) {
            return Err(invalid("unregistered hump load per mille"));
        }
        let arrivals_per_day = card.arrivals(&fixture, load_per_mille)?;
        let report = HumpReport {
            card_digest: root(
                "frr.gen.hump-card/v1",
                (Digest::hash(text.as_bytes()), load_per_mille),
            )?,
            fx_hump_1_digest: card.yard_digest,
            basis: "Synthetic",
            load_per_mille,
            arrivals_per_day,
        };
        Ok(Self {
            card,
            fixture,
            report,
        })
    }

    pub fn report(&self) -> HumpReport {
        self.report
    }

    /// Use the same sealed writer and deterministic resampling policy as
    /// Shortline. Only the checked card can reach the fixture writer.
    pub fn generate(self, store: &mut Evaluator, seed: u64) -> Result<GeneratedWorld, WorldError> {
        let registered = registry::hump(
            &self.card.layout,
            self.fixture.digest,
            self.report.card_digest,
        )?;
        super::assemble(
            store,
            registered,
            seed,
            Tick::new(GRANT_END),
            None,
            None,
            Some(self),
        )
    }
}

impl CardFile {
    fn arrivals(&self, fixture: &FixtureYard, load: u16) -> Result<u16, WorldError> {
        let SortSpec::Hump { per_car, .. } = &fixture.spec.sort else {
            return Err(MISMATCH);
        };
        // A single hump lead sets capacity. Use its nominal time at the
        // middle knot of this synthetic uniform service law. The yard still
        // samples the actual service time at each endogenous visit.
        if self.shift_ms.checked_mul(3) != Some(DAY)
            || self.nominal_sort_ms <= 0
            || per_car.sample(1 << 31).ok() != Some(self.nominal_sort_ms)
            || self.cars_per_train == 0
            || self.car_length_mm == 0
            || self.loads_per_mille != [600, 650, 700, 750, 800, 850, 900, 950]
        {
            return Err(MISMATCH);
        }
        let demand = DAY * i64::from(load);
        let work = self
            .nominal_sort_ms
            .checked_mul(i64::from(self.cars_per_train) * 1000)
            .ok_or(MISMATCH)?;
        if demand % work != 0 {
            return Err(invalid("fractional train in hump day"));
        }
        u16::try_from(demand / work).map_err(|_| MISMATCH)
    }
}
