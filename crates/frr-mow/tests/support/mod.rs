//! A synthetic crew and rail on a generated, pinned Main 1.
//! The registry and the degradation kernel are the production crates.
use frr_assets::{
    Asset, AssetKind, AssetRegistry, MappedSpan, MappingLineage, SpanMapping, SpanRole, TimeBound,
    ValidWindow,
};
use frr_core::{
    key::{Phase, Sha256, SnapshotId},
    quantity::Mm,
    service::EvidenceId,
    time::UtcMillis,
};
use frr_degrade::{CompiledPrior, ConditionCellId, DriverScenario, Family, PRIOR_SOURCES, Regime};
use frr_mow::{desk::SegmentReport, *};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, TrackSlot,
};
use serde::Deserialize;

pub const MILE: u64 = 1_609_344;

pub fn hash(n: u64) -> ContentHash {
    ContentHash::hash(&n.to_be_bytes())
}
pub fn t(ms: i64) -> Tick {
    Tick::new(ms)
}
pub fn ev(ms: i64) -> EventKey {
    event(ms, WindowId::new(1).unwrap(), Phase::InfraChange)
}
pub fn event(ms: i64, id: WindowId, phase: Phase) -> EventKey {
    EventKey {
        t: t(ms),
        round: 0,
        phase,
        target: id.0,
        origin: id.0,
        oseq: 1,
    }
}
pub fn evidence(n: u32) -> EvidenceRef {
    EvidenceRef {
        id: EvidenceId::new(n),
        version: 1,
    }
}
pub fn network() -> TwinVersionRef {
    TwinVersionRef {
        seq: 1,
        root: hash(1),
    }
}
pub fn link() -> LinkVersionRef {
    let key = LinkBirthKey::generated(
        SnapshotId(Sha256([7; 32])),
        AnchorId::new(1),
        AnchorId::new(2),
        1,
        Mm::ZERO,
        Mm::new(10 * MILE),
    )
    .unwrap();
    LinkVersionRef {
        link: LinkIdRegistry::default().mint(&key).unwrap(),
        geometry_version: GeometryVersionId::new(hash(2)),
    }
}
pub fn span(a: u64, b: u64) -> SpanRef {
    SpanRef::linear(link(), Mm::new(a), Mm::new(b), TrackSlot::Main(1)).unwrap()
}
pub fn cut() -> RecordTime {
    RecordTime {
        ledger_position: 1,
        anchor: hash(12),
    }
}
pub fn prior() -> CompiledPrior {
    PRIOR_SOURCES
        .iter()
        .find(|p| p.family == Family::RailIntegrity)
        .unwrap()
        .compile(AssetKind::Rail, Regime::Reference)
        .unwrap()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub asset: u64,
    pub installation: u64,
    pub length_mm: u64,
    pub program: u64,
    pub schedule: u64,
    pub job: u64,
    pub window: u64,
    pub maintainer: u64,
    pub attempt: u64,
    pub work: u64,
    pub possession: u64,
    pub start: i64,
    pub end: i64,
    pub minimum_ms: i64,
    pub setup_ms: i64,
    pub release_ms: i64,
    pub propose_at: i64,
    pub grant_at: i64,
    pub start_at: i64,
    pub attempt_at: i64,
    pub complete_at: i64,
    pub release_at: i64,
    pub labor_ms: i64,
    pub equipment_ms: i64,
    pub opening: u32,
    pub passed_kg: i64,
}
pub fn scenario() -> Scenario {
    toml::from_str(include_str!(
        "../../../../fixtures/mow/possession_basic.toml"
    ))
    .unwrap()
}
impl Scenario {
    pub fn id(&self) -> WindowId {
        WindowId::new(self.window).unwrap()
    }
    pub fn area(&self) -> SpanRef {
        span(0, self.length_mm)
    }
    pub fn asset(&self) -> AssetId {
        AssetId::new_checked(self.asset)
    }
    pub fn installed(&self) -> InstallationId {
        InstallationId::new_checked(self.installation)
    }
    pub fn job(&self) -> WorkScopeRef {
        WorkScopeRef::new_checked(hash(self.job))
    }
    pub fn registry(&self) -> AssetRegistry {
        let valid = ValidWindow::new(
            TimeBound::Exact(UtcMillis::new(0)),
            TimeBound::Exact(UtcMillis::new(self.end.checked_add(1).unwrap())),
        )
        .unwrap();
        let record = Asset {
            id: self.asset(),
            kind: AssetKind::Rail,
            parent: None,
            installed: Some(self.installed()),
            physical_spec: None,
            responsibility: None,
            valid,
            recorded_at: cut(),
        };
        let mapping = SpanMapping {
            id: MappingVersionId(1),
            asset: record.id,
            installation: record.installed,
            network_version: network(),
            coverage: vec![MappedSpan {
                span: self.area(),
                role: SpanRole::InstalledOn,
            }],
            valid,
            recorded_at: cut(),
            evidence: vec![],
            lineage: MappingLineage::Initial,
        };
        let mut registry = AssetRegistry::default();
        registry.register(record, Some(mapping)).unwrap();
        registry
    }
    pub fn report(&self) -> SegmentReport {
        let registry = self.registry();
        let view = registry.view(cut()).unwrap();
        let mapping = view.mapping(MappingVersionId(1)).unwrap();
        let p = prior();
        SegmentReport {
            asset: mapping.asset,
            installation: mapping.installation.unwrap(),
            kind: AssetKind::Rail,
            family: Family::RailIntegrity,
            network: mapping.network_version,
            coverage: mapping.coverage.iter().map(|s| s.span).collect(),
            recorded: cut(),
            acquired_at: t(0),
            delivered_at: t(0),
            opening: ConditionCellId(self.opening),
            observed: None,
            epoch: DriverScenario {
                axes: vec![(p.card.drivers[0], i128::from(self.passed_kg))],
                epoch_ms: 10_000,
            },
        }
    }
    pub fn window(&self) -> WorkWindow {
        WorkWindow {
            id: self.id(),
            scope: self.job(),
            network_version: network(),
            affected_spans: vec![self.area()],
            requested: TickInterval::new(t(self.start), t(self.end)).unwrap(),
            minimum_work_ms: self.minimum_ms,
            setup_ms: self.setup_ms,
            release_ms: self.release_ms,
            gang: GangRequirement {
                crafts: vec![(1, 2)],
                equipment: vec![3],
                qualification: vec![evidence(4)],
            },
            prerequisites: vec![WorkPrerequisite::Approval(evidence(3))],
            diversion: None,
        }
    }
    pub fn program(&self) -> MaintenanceProgram {
        MaintenanceProgram {
            id: MaintenanceProgramRef::new_checked(hash(self.program)),
            jobs: vec![self.job()],
            windows: vec![self.id()],
            dependencies: vec![],
            basis: ProgramBasis::Planner { level: 1 },
        }
    }
    pub fn permit(&self) -> WorkPermit {
        WorkPermit {
            window: self.id(),
            possession: SimPossessionRef(hash(self.possession)),
        }
    }
    pub fn grant(&self) -> GrantObservation {
        let w = self.window();
        GrantObservation {
            possession: self.permit().possession,
            at: event(self.grant_at, w.id, Phase::Grant),
            proposal: w.digest(),
            protection: evidence(7),
            occupants: vec![],
            approach_locks: vec![],
            assigned: w.gang,
            met: w.prerequisites,
        }
    }
    pub fn attempt(&self) -> Attempt {
        let time = |kind, amount| WorkQuantity {
            kind,
            qty: Qty {
                amount,
                unit: frr_degrade::MILLISECONDS,
            },
        };
        Attempt {
            permit: self.permit(),
            attempt: WorkAttemptId::new_checked(self.attempt),
            asset: self.asset(),
            installation: Some(self.installed()),
            category: MowCategory::Rail,
            maintainer: MaintainerRef::new_checked(hash(self.maintainer)),
            quantities: vec![
                time(WorkQuantityKind::Labor, self.labor_ms),
                time(WorkQuantityKind::Equipment, self.equipment_ms),
            ],
            at: event(self.attempt_at, self.id(), Phase::InfraChange),
        }
    }
    pub fn completion(&self, area: SpanRef) -> Completion {
        let action = RealizedIntervention {
            work: CompletedWorkId::new_checked(self.work),
            asset: self.asset(),
            installation: Some(self.installed()),
            category: MowCategory::Rail,
            effect: frr_degrade::Effect::Repair.reference(self.job()),
            at: event(self.complete_at, self.id(), Phase::InfraChange),
            source: InterventionSource::Program(MowScheduleRef::new_checked(hash(self.schedule))),
        };
        Completion {
            permit: self.permit(),
            attempt: self.attempt().attempt,
            intervention: action,
            coverage: vec![area],
            quantities: vec![WorkQuantity {
                kind: WorkQuantityKind::ScopeLength,
                qty: Qty {
                    amount: i64::try_from(area.length().get()).unwrap(),
                    unit: MILLIMETRES,
                },
            }],
        }
    }
    pub fn proposed(&self) -> Possessions {
        let mut desk = Possessions::default();
        desk.propose(
            event(self.propose_at, self.id(), Phase::Decision),
            self.window(),
        )
        .unwrap();
        desk
    }
    pub fn granted(&self) -> Possessions {
        let mut d = self.proposed();
        let grant = self.grant();
        d.commit(self.id(), grant.at, Change::Grant(grant)).unwrap();
        d
    }
    pub fn working(&self) -> Possessions {
        let mut d = self.granted();
        d.commit(
            self.id(),
            event(self.start_at, self.id(), Phase::InfraChange),
            Change::Start(self.permit().possession),
        )
        .unwrap();
        d
    }
    pub fn release(&self, disposition: WorkDisposition) -> Change {
        Change::Release {
            possession: self.permit().possession,
            disposition,
        }
    }
}
