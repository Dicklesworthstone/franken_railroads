//! Synthetic inputs shared by §18.3 and the ordered movement check. A row
//! digest covers the exact UTF-8 prefix through the gross field (no newline).
use frr_assets::{rating::*, *};
use frr_core::{
    key::{EntityKey, EntityKindRegistry, EventKey, Phase},
    time::{ScenarioEpoch, Tick, TickInterval},
};
use frr_net_schema::StructureIntervalRef;

const DESIGN: &str = concat!(
    "PO-ASSET-10/1,ScenarioEnvelope,simple-absolute-mm,25000,7500,6,980665,1780,",
    "129727,12190,7320,18290,13410,2435,nearest-kg",
);
const DATA: &str = include_str!("span_25m.csv");
pub const RID: StructureRatingId = StructureRatingId(17);

pub fn card() -> CardId {
    CardId::from_digest(ContentHash::hash(DATA.as_bytes()))
}

pub fn rows() -> Vec<EquipmentRatingRow> {
    let rows: Vec<_> = DATA
        .lines()
        .skip(1)
        .map(|line| {
            let (input, digest) = line.rsplit_once(',').expect("derivation digest");
            assert_eq!(
                ContentHash::hash(input.as_bytes()).to_string(),
                digest,
                "fixture inputs changed"
            );
            let mut fields = input.rsplitn(5, ',');
            let normal_gross_kg = fields.next().unwrap().parse().unwrap();
            let high = fields.next().unwrap().parse().unwrap();
            let low = fields.next().unwrap().parse().unwrap();
            assert_eq!(fields.next(), Some("Car"));
            assert_eq!(fields.next(), Some(DESIGN));
            eprintln!("PO-ASSET-10 Car [{low}, {high}) mm at {normal_gross_kg} kg {digest}");
            EquipmentRatingRow {
                selector: EquipmentSelector::Car,
                length_mm: (low, high),
                normal_gross_kg,
                maximum_gross_kg: None,
                max_axle_kg: None,
            }
        })
        .collect();
    assert_eq!(rows.len(), 2);
    rows
}

pub fn rating(span: SpanRef) -> StructureRating {
    assert_eq!(span.length().get(), 25_000);
    StructureRating {
        id: RID,
        revision: 1,
        structure: AssetId::new_checked(11),
        interval: StructureIntervalRef::new(span, span.start(), span.end()).unwrap(),
        mapping: MappingVersionId(4),
        form: RatingForm::EquipmentTable(rows()),
        conditions: RatingConditions::default(),
        speed_mm_s: None,
        clearance: None,
        valid: (Tick::new(0), None),
        status: RatingStatus::ScenarioEnvelope { card: card() },
    }
}

pub fn event(t: i64, seq: u64) -> EventKey {
    let key = EntityKey::new_checked(EntityKindRegistry::built_in().unwrap().kind(2).unwrap(), 9)
        .unwrap();
    EventKey {
        t: Tick::new(t),
        round: 0,
        phase: Phase::InfraChange,
        target: key,
        origin: key,
        oseq: seq,
    }
}

pub fn crossing(occupied: TickInterval) -> Crossing {
    Crossing {
        occupied,
        as_of: event(100, 1),
        scope: RatingScope::Scenario(card()),
        epoch: ScenarioEpoch::new(UtcMillis::new(0), card().digest()),
    }
}

pub fn cut(position: u64) -> RecordTime {
    RecordTime {
        ledger_position: position,
        anchor: ContentHash::hash(&position.to_be_bytes()),
    }
}

pub fn bridge(span: SpanRef) -> (Asset, SpanMapping) {
    let id = AssetId::new_checked(11);
    let asset = Asset {
        id,
        kind: AssetKind::Bridge,
        parent: None,
        installed: Some(InstallationId::new_checked(12)),
        physical_spec: None,
        responsibility: None,
        valid: ValidWindow::new(
            TimeBound::Exact(UtcMillis::new(0)),
            TimeBound::Exact(UtcMillis::new(100)),
        )
        .unwrap(),
        recorded_at: cut(1),
    };
    let mapping = SpanMapping {
        id: MappingVersionId(4),
        asset: id,
        installation: asset.installed,
        network_version: TwinVersionRef {
            seq: 1,
            root: card().digest(),
        },
        coverage: vec![MappedSpan {
            span,
            role: SpanRole::SupportedByAsset,
        }],
        valid: asset.valid,
        recorded_at: asset.recorded_at,
        evidence: vec![],
        lineage: MappingLineage::Initial,
    };
    (asset, mapping)
}

pub fn registry(span: SpanRef) -> AssetRegistry {
    let (asset, mapping) = bridge(span);
    let mut registry = AssetRegistry::default();
    registry.register(asset, Some(mapping)).unwrap();
    registry
}
