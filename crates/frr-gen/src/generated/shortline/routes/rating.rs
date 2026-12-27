//! The profile uses one macro spine. A movement needs a dated selection on
//! the exact track slot of its generated meso link. Keep both interval keys.
use super::{Digest, EntityKey, RouteBook, ShortlineSetup, Tick, WorldError, invalid, root};
use frr_assets::{
    Asset, AssetId, AssetKind, AssetRegistry, InstallationId, MappedSpan, MappingLineage,
    MappingVersionId, RecordTime, SpanMapping, SpanRole, TimeBound, TwinVersionRef, ValidWindow,
    rating::{
        CardId, Crossing, EquipmentRatingRow, EquipmentSelector, RatingBook, RatingConditions,
        RatingForm, RatingScope, RatingStatus, ResolvedRating, StructureRating, StructureRatingId,
    },
};
use frr_claim::FixtureEvidence;
use frr_core::{
    key::{EventKey, Phase},
    time::TickInterval,
};
use frr_net_schema::{SpanRef, StructureIntervalRef};
use serde::{Serialize, Serializer};

fn key<S: Serializer>(interval: &StructureIntervalRef, s: S) -> Result<S::Ok, S::Error> {
    (
        Digest::hash(&interval.span.canonical_bytes()),
        interval.s0.offset().get(),
        interval.s1.offset().get(),
    )
        .serialize(s)
}

#[derive(Clone, Debug, Serialize)]
pub struct Bridge {
    #[serde(serialize_with = "key")]
    pub source: StructureIntervalRef,
    #[serde(serialize_with = "key")]
    pub interval: StructureIntervalRef,
    pub asset: AssetId,
    pub installation: InstallationId,
    pub inventory: EntityKey,
}

impl Bridge {
    pub(super) fn project(
        source: StructureIntervalRef,
        track: SpanRef,
        part: SpanRef,
        inventory: EntityKey,
    ) -> Result<Self, WorldError> {
        let interval = StructureIntervalRef::new(track, part.start(), part.end())
            .map_err(|_| invalid("invalid Shortline bridge projection"))?;
        // One bridge installation in this scenario, keyed independently of
        // the track asset whose inventory contains it.
        Ok(Self {
            source,
            interval,
            inventory,
            asset: AssetId::new_checked(1),
            installation: InstallationId::new_checked(1),
        })
    }

    pub fn carried(&self) -> Result<SpanRef, WorldError> {
        SpanRef::linear(
            self.interval.span.link(),
            self.interval.s0.offset(),
            self.interval.s1.offset(),
            self.interval.span.track(),
        )
        .map_err(|_| invalid("invalid carried bridge interval"))
    }
}

impl RouteBook {
    pub fn rating(&self) -> Result<StructureRating, WorldError> {
        self.terms.validate()?;
        let rows = [EquipmentSelector::Car, EquipmentSelector::Locomotive].map(|selector| {
            let d = self
                .terms
                .dimensions(selector == EquipmentSelector::Locomotive);
            EquipmentRatingRow {
                selector,
                length_mm: (d.length_mm, d.length_mm + 1),
                normal_gross_kg: d.normal_gross_kg,
                maximum_gross_kg: None,
                max_axle_kg: Some(d.max_axle_kg),
            }
        });
        Ok(StructureRating {
            id: StructureRatingId(1),
            revision: 1,
            structure: self.bridge.asset,
            interval: self.bridge.interval,
            mapping: MappingVersionId(1),
            form: RatingForm::EquipmentTable(rows.into()),
            conditions: RatingConditions::default(),
            speed_mm_s: None,
            clearance: None,
            valid: (Tick::ZERO, Some(Tick::new(crate::generated::DAY))),
            status: RatingStatus::ScenarioEnvelope {
                card: CardId::from_digest(self.card),
            },
        })
    }
}

impl ShortlineSetup {
    pub fn resolve_bridge(&self, occupied: TickInterval) -> Result<ResolvedRating, WorldError> {
        let bridge = &self.routes.bridge;
        let rating = self.routes.rating()?;
        let issued = EventKey {
            t: Tick::ZERO,
            round: 0,
            phase: Phase::InfraChange,
            target: bridge.inventory,
            origin: bridge.inventory,
            oseq: 1,
        };
        let recorded_at = RecordTime {
            ledger_position: 1,
            anchor: root(
                "frr.gen.shortline.bridge/v1",
                (self.card, self.routes.network, bridge, issued),
            )?,
        };
        let until = self
            .epoch
            .at(Tick::new(crate::generated::DAY))
            .map_err(|_| invalid("bridge date overflow"))?;
        let valid = ValidWindow::new(
            TimeBound::Exact(self.epoch.origin()),
            TimeBound::Exact(until),
        )
        .map_err(|_| invalid("invalid bridge service period"))?;
        let asset = Asset {
            id: bridge.asset,
            kind: AssetKind::Bridge,
            parent: None,
            installed: Some(bridge.installation),
            physical_spec: None,
            responsibility: None,
            valid,
            recorded_at,
        };
        let mapping = SpanMapping {
            id: rating.mapping,
            asset: asset.id,
            installation: asset.installed,
            network_version: TwinVersionRef {
                seq: 1,
                root: self.routes.network,
            },
            coverage: vec![MappedSpan {
                span: bridge.carried()?,
                role: SpanRole::SupportedByAsset,
            }],
            valid,
            recorded_at,
            evidence: vec![],
            lineage: MappingLineage::Initial,
        };
        let mut registry = AssetRegistry::default();
        registry
            .register(asset, Some(mapping))
            .map_err(|_| invalid("invalid Shortline asset mapping"))?;
        let view = registry
            .view(recorded_at)
            .map_err(|_| invalid("missing bridge installation"))?;
        let mut book = RatingBook::default();
        let id = rating.id;
        book.append(issued, rating)
            .map_err(|_| invalid("invalid Shortline rating"))?;
        let crossing = Crossing {
            occupied,
            as_of: EventKey {
                t: occupied.start,
                phase: Phase::Movement,
                ..issued
            },
            scope: RatingScope::Scenario(CardId::from_digest(self.card)),
            epoch: self.epoch,
        };
        // No filing, responsibility or geographic claim is asserted. The
        // empty evidence port cannot satisfy a real-world claim reference.
        book.resolve(id, crossing, &view, &FixtureEvidence::new())
            .map_err(|_| invalid("missing in-force scenario bridge rating"))
    }
}
