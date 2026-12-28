use frr_core::{
    Blake3,
    key::{ConsistRevision, EntityKey, EntityKind, EntityKindRegistry, SegId, Sha256, SnapshotId},
    quantity::Mm,
};
use frr_micro::{
    ltd::{AxleLoad, Consist, GradeRun, VehicleMass},
    table::*,
    tpc::*,
};
use frr_net_schema::{
    AnchorId, CorrelatedError, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef,
    Measure, MethodCardId, ProfileSupport, RailProfile, SpanRef, Step, TimeBound, TrackSlot,
    ValidWindow, VerticalDatum,
};

pub const DAVIS: &str = include_str!("../../../frr-gen/cards/davis-sl1-v1.toml");
pub const TEDB: &str = include_str!("../../../frr-gen/cards/tedb-sl1-v1.toml");
// HYPOTHESIS. Exercise by-notch integration, no calibration claim.
pub const RATES: FuelRates =
    FuelRates([5000, 10000, 20000, 30000, 40000, 50000, 60000, 70000, 80000]);
pub const M1: ServiceMinimum = ServiceMinimum {
    sustain_mm_s: 11000,
    require_start: true,
};
pub const TIMING: TimingPoints = TimingPoints {
    entry_mm: 2_000_000,
    protected_exit_mm: 3_000_000,
    target_mm: 5_000_000,
};
pub const END: u64 = 20_000_000;

pub fn cards() -> Cards {
    Cards::parse(DAVIS, TEDB, RATES).unwrap()
}

pub fn analytic_cards(linear: u32) -> Cards {
    // 10 t engine, constant 1 kN to well above the run's maximum speed.
    let davis = format!(
        "[locomotive]\nmass_kg=10000\na_mn=0\nb_mn_s_m={linear}\nc_mn_s2_m2=0\n{}",
        &DAVIS[DAVIS.find("[loaded]").unwrap()..DAVIS.find("[locomotive]").unwrap()]
    );
    let te = TEDB.replace("400000", "1000").replace("105", "360");
    Cards::parse(&davis, &te, RATES).unwrap()
}

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(EntityKind::new_checked(kind, registry).unwrap(), serial).unwrap()
}

pub struct Fleet {
    pub consist: Consist,
    pub kinds: Vec<Vehicle>,
}

impl Fleet {
    pub fn new(kinds: Vec<Vehicle>, masses: &[u32]) -> Self {
        assert_eq!(kinds.len(), masses.len());
        let mut all = Vec::new();
        for (i, &kg) in masses.iter().enumerate() {
            let axles = [2000, 13000]
                .into_iter()
                .map(|offset_mm| AxleLoad {
                    offset_mm,
                    mass_kg: kg / 2,
                })
                .collect();
            assert!(kg.is_multiple_of(2));
            all.push(VehicleMass {
                entity: key(3, i as u64 + 1),
                length_mm: 15000,
                axles,
            });
        }
        let digest = Blake3::hash(
            &masses
                .iter()
                .flat_map(|m| m.to_le_bytes())
                .collect::<Vec<_>>(),
        );
        let revision = ConsistRevision {
            train: key(2, 1),
            rev: 1,
            digest,
        };
        Self {
            consist: Consist::new(revision, &all).unwrap(),
            kinds,
        }
    }

    pub fn loaded(cars: usize, kg: u32) -> Self {
        let mut kinds = vec![Vehicle::Powered; 2];
        kinds.extend(vec![Vehicle::Loaded; cars]);
        let mut masses = vec![180000; 2];
        masses.extend(vec![kg; cars]);
        Self::new(kinds, &masses)
    }

    pub fn train(&self) -> Train<'_> {
        Train {
            consist: &self.consist,
            vehicles: &self.kinds,
        }
    }
}

pub fn timing_test(grade: i32) -> Track {
    Track::new(&profile(None), &[section(0, END, grade)], TIMING, &[], &[]).unwrap()
}

pub fn section(from_mm: u64, to_mm: u64, grade_ppm: i32) -> Section {
    Section {
        rail: GradeRun {
            from_mm,
            to_mm,
            grade_ppm,
        },
        radius_m: Some(0),
        line_mm_s: 90000,
    }
}

pub fn profile(gap: Option<(u64, u64)>) -> RailProfile {
    let release = SnapshotId(Sha256([12; 32]));
    let birth = LinkBirthKey::generated(
        release,
        AnchorId::new(1),
        AnchorId::new(2),
        0,
        Mm::ZERO,
        Mm::new(END),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&birth).unwrap(),
        geometry_version: GeometryVersionId::new(Blake3::hash(b"T2a test geometry")),
    };
    let at = |x| Measure::Linear { s: Mm::new(x) };
    let supported = |a, b| {
        Step::new(
            at(a),
            at(b),
            ProfileSupport::AtGrade {
                alignment_tol_mm: 0,
            },
        )
        .unwrap()
    };
    let support = if let Some((a, b)) = gap {
        vec![
            supported(0, a),
            Step::new(
                at(a),
                at(b),
                ProfileSupport::Unsupported {
                    reason: "ungauged".into(),
                },
            )
            .unwrap(),
            supported(b, END),
        ]
    } else {
        vec![supported(0, END)]
    };
    RailProfile {
        span: SpanRef::linear(link, Mm::ZERO, Mm::new(END), TrackSlot::Corridor).unwrap(),
        valid: ValidWindow::from_raw_bounds(TimeBound::Open, TimeBound::Open),
        datum: VerticalDatum::Other("t2a-test/v1".into()),
        support,
        method: MethodCardId::from_digest(Blake3::hash(b"T2a test method")),
        smoothing_m: 0,
        error: CorrelatedError {
            sd_mm: 0,
            correlation_length_m: 0,
        },
        elevations: Blake3::hash(b"test elevations"),
        grade: Blake3::hash(b"test rail"),
        inputs: vec![release],
    }
}

pub fn model<'a>(cards: &'a Cards, track: &'a Track) -> Tpc<'a> {
    Tpc {
        cards,
        track,
        key: TableKey {
            seg: SegId::new_checked(1),
            class: TrainClassId(7),
            entry: EntryState::Stopped,
            exit: ExitState::Pass,
            restriction: track.restriction_id(),
            adhesion: AdhesionClass::DRY,
        },
        control: Control {
            entry_mm_s: 0,
            notch: 8,
            curve: Some(BrakeCurve {
                class: TrainClassId(7),
                decel_mm_s2: 400,
                pneumatic_mm_s2: 700,
            }),
            curve_ppm_m: 700000,
            release_ms: 5000,
            securement_ms: Some(60000),
        },
        friction: None,
    }
}

pub fn family<'a>(cases: &'a [Train<'a>]) -> LoadingFamily<'a> {
    LoadingFamily {
        id: Blake3::hash(b"Shortline-1 synthetic load family"),
        cases,
    }
}

pub fn rated(model: &Tpc<'_>, fleet: &Fleet) -> TonnageRatingRow {
    model.rate(family(&[fleet.train()]), M1).unwrap().row
}

pub fn close(actual: f64, expected: f64, relative: f64) {
    eprintln!("observed={actual:.14}, expected={expected:.14}, relative tolerance={relative:e}");
    assert!(
        (actual - expected).abs() <= expected.abs() * relative,
        "{actual} vs {expected}"
    );
}
