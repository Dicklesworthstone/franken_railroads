//! Shortline-1 public timing support. The generated local uses its own
//! vehicle IDs, order masses, route geometry and immutable speed rows.
//! The two §14.4 control consists are separate synthetic classes.

use crate::{
    gen_world::{line_speed, timing_inputs},
    run_physical::equipment::{VehicleProfile, consist_revision},
};
use frr_core::{
    Blake3,
    key::{EntityKey, EntityKindRegistry, SegId},
    quantity::Determinism,
};
use frr_gen::{
    LinkKind,
    generated::{GeneratedTables, ShortlineCards, generate_world, shortline::ShortlineSetup},
    profile::ShortlineProfile,
    routes::PhysicalRoutes,
    world::Evaluator,
};
use frr_micro::{
    ltd::{AxleLoad, Consist, GradeRun, VehicleMass},
    table::{
        AdhesionClass, CardStore, EntryState, ExitState, MicroVariant, PneumaticSupport,
        ProducerManifest, TableKey, TrainClassId,
    },
    tpc::{
        BrakeCurve, Cards, Control, FuelRates, Section, TimingPoints, Tpc, Track, Train, Vehicle,
    },
};
use frr_net_schema::RailProfile;
use frr_plan::check::equipment::EquipmentKind;

pub(super) const DAVIS: &str = include_str!("../../../crates/frr-gen/cards/davis-sl1-v1.toml");
pub(super) const TEDB: &str = include_str!("../../../crates/frr-gen/cards/tedb-sl1-v1.toml");
pub(super) const PUBLIC_LAYOUT: u64 = 42;
pub(super) const CONTROL_MASS: u64 = 2_760_000;
const RULING: u32 = 1;
const SPINE: u32 = 2;

// HYPOTHESIS, OPEN-MICRO-4. Microlitres/s per running locomotive.
// All synthetic controller choices in this source enter code_rev.
pub(super) const FUEL: FuelRates =
    FuelRates([5000, 10000, 20000, 30000, 40000, 50000, 60000, 70000, 80000]);

pub(super) struct Scenario {
    pub rail: RailProfile,
    pub sections: Vec<Section>,
    pub world: Blake3,
    pub world_cards: [Blake3; 3],
    pub infra: Blake3,
    pub fleets: Vec<Fleet>,
}

pub(super) struct Fleet {
    pub class: TrainClassId,
    pub name: &'static str,
    pub consist: Consist,
    kinds: Vec<Vehicle>,
    pub control: bool,
}

impl Fleet {
    pub fn train(&self) -> Train<'_> {
        Train {
            consist: &self.consist,
            vehicles: &self.kinds,
        }
    }

    pub fn model<'a>(
        &self,
        cards: &'a Cards,
        track: &'a Track,
        adhesion: AdhesionClass,
    ) -> Tpc<'a> {
        let class = self.class;
        let (segment, exit) = if self.control {
            (RULING, ExitState::Pass)
        } else {
            (SPINE, ExitState::Stop)
        };
        Tpc {
            cards,
            track,
            friction: None,
            key: TableKey {
                seg: SegId::new_checked(segment),
                class,
                entry: EntryState::Stopped,
                exit,
                restriction: track.restriction_id(),
                adhesion,
            },
            control: Control {
                entry_mm_s: 0,
                notch: 8,
                curve_ppm_m: 700_000,
                curve: Some(BrakeCurve {
                    class,
                    decel_mm_s2: 400,
                    pneumatic_mm_s2: 700,
                }),
                release_ms: 5000,
                securement_ms: Some(60_000),
            },
        }
    }
}

fn sections(t: &GeneratedTables, profile: &ShortlineProfile) -> Result<Vec<Section>, String> {
    let net = &t.network;
    let distances = PhysicalRoutes::from_topology(net, net.yard).ok_or("unroutable SL1 yard")?;
    let approach = net
        .links
        .iter()
        .find(|l| l.kind == LinkKind::YardLead)
        .ok_or("missing SL1 yard lead")?
        .length
        .get();
    let mut spans = Vec::new();
    for link in net.links.iter().filter(|link| link.kind == LinkKind::Main) {
        let start = distances
            .path_to(link.from)
            .and_then(|p| u64::try_from(p.distance_mm).ok())
            .and_then(|x| x.checked_sub(approach))
            .ok_or("unlocated SL1 span")?;
        let full = net
            .graph
            .spans()
            .iter()
            .find(|s| s.link().link == link.id)
            .ok_or("missing SL1 main span")?;
        let end = start
            .checked_add(link.length.get())
            .ok_or("span overflow")?;
        spans.push((start, end, line_speed(&t.infra, full)?));
    }
    spans.sort_unstable();
    let mut out: Vec<Section> = Vec::new();
    let mut at = 0;
    for (start, end, line_mm_s) in spans {
        if start != at || end <= start || end > profile.length_mm() {
            return Err("SL1 speed support gap or overlap".into());
        }
        while at < end {
            // BD-0082.2 verifies every interior knot is on the 100 m
            // grid. Also split exactly at link ends between those knots.
            let next = ((at / 100_000 + 1) * 100_000).min(end);
            let sample = profile.sample(at).map_err(|e| e.to_string())?;
            let radius_m = Some(sample.curve_radius_m.unwrap_or(0));
            let grade_ppm = sample.grade_ppm;
            if let Some(last) = out.last_mut()
                && last.rail.grade_ppm == grade_ppm
                && last.radius_m == radius_m
                && last.line_mm_s == line_mm_s
            {
                last.rail.to_mm = next;
            } else {
                out.push(Section {
                    rail: GradeRun {
                        from_mm: at,
                        to_mm: next,
                        grade_ppm,
                    },
                    radius_m,
                    line_mm_s,
                });
            }
            at = next;
        }
    }
    if at != profile.length_mm() {
        return Err("SL1 speed support ends before interchange".into());
    }
    Ok(out)
}

fn build_fleet(
    setup: &ShortlineSetup,
    train: EntityKey,
    class: u32,
    name: &'static str,
    roster: &[(EntityKey, Vehicle, u64)],
    control: bool,
) -> Result<Fleet, String> {
    let mut equipment = Vec::new();
    let mut masses = Vec::new();
    let mut kinds = Vec::new();
    for &(entity, kind, kg) in roster {
        let engine = matches!(kind, Vehicle::Powered | Vehicle::Isolated);
        let d = setup.routes.terms.dimensions(engine);
        let outline = setup
            .routes
            .loaded(entity, 1, engine)
            .map_err(|e| e.to_string())?;
        let geometry = VehicleProfile::symmetric(
            d.length_mm,
            d.truck_centres_mm,
            &d.axles_mm,
            &outline.outline,
        )?;
        let equipment_kind = if engine {
            EquipmentKind::Locomotive
        } else {
            EquipmentKind::Car
        };
        let item = geometry.vehicle(entity, equipment_kind, 1, kg, u64::from(d.length_mm))?;
        let axles = item
            .axles
            .iter()
            .map(|a| AxleLoad {
                offset_mm: a.offset_mm,
                mass_kg: a.mass_kg,
            })
            .collect();
        masses.push(VehicleMass {
            entity,
            length_mm: d.length_mm,
            axles,
        });
        kinds.push(kind);
        equipment.push(item);
    }
    let revision = consist_revision(train, 1, setup.card, &equipment);
    let consist = Consist::new(revision, &masses).map_err(|e| e.to_string())?;
    Ok(Fleet {
        class: TrainClassId(class),
        name,
        consist,
        kinds,
        control,
    })
}

fn control_fleets(setup: &ShortlineSetup, cards: &Cards) -> Result<Vec<Fleet>, String> {
    let registry = EntityKindRegistry::built_in().map_err(|e| e.to_string())?;
    let entity = |kind, serial| {
        registry
            .kind(kind)
            .and_then(|k| EntityKey::new_checked(k, serial))
            .map_err(|e| e.to_string())
    };
    let mut roster = Vec::new();
    for i in 1..=2 {
        roster.push((
            entity(7, i)?,
            Vehicle::Powered,
            u64::from(cards.mass_kg(Vehicle::Powered)),
        ));
    }
    for i in 1..=20 {
        roster.push((
            entity(3, i)?,
            Vehicle::Loaded,
            u64::from(cards.mass_kg(Vehicle::Loaded)),
        ));
    }
    let train = entity(2, 1)?;
    let both = build_fleet(setup, train, 1, "control-two-powered", &roster, true)?;
    roster[1].1 = Vehicle::Isolated;
    let isolated = build_fleet(setup, train, 2, "control-one-isolated", &roster, true)?;
    if both.consist.mass_kg() != CONTROL_MASS || isolated.consist.mass_kg() != CONTROL_MASS {
        return Err("§14.4 control gross changed".into());
    }
    Ok(vec![both, isolated])
}

fn fleets(
    t: &GeneratedTables,
    setup: &ShortlineSetup,
    cards: &Cards,
) -> Result<Vec<Fleet>, String> {
    let mut fleets = control_fleets(setup, cards)?;
    let [schedule] = t.schedules.as_slice() else {
        return Err("expected one Shortline local".into());
    };
    let mut roster = Vec::new();
    for &key in &schedule.value.vehicles {
        let row = t
            .vehicles
            .iter()
            .find(|v| v.key == key)
            .ok_or("missing local vehicle")?;
        let engine = row.value.locomotive;
        if row.value.length_mm != u64::from(setup.routes.terms.dimensions(engine).length_mm) {
            return Err("local equipment length mismatch".into());
        }
        let (kind, kg) = if engine {
            (Vehicle::Powered, u64::from(cards.mass_kg(Vehicle::Powered)))
        } else {
            let order = t
                .orders
                .iter()
                .find(|r| r.value.car == key)
                .ok_or("unassigned local car")?;
            let gross = setup
                .local
                .switching
                .tare_kg
                .checked_add(u64::from(order.value.load_kg))
                .ok_or("local car gross overflow")?;
            (Vehicle::Loaded, gross)
        };
        roster.push((key, kind, kg));
    }
    fleets.push(build_fleet(
        setup,
        schedule.key,
        3,
        "local-orders",
        &roster,
        false,
    )?);
    for (_, kind, kg) in &mut roster {
        if *kind == Vehicle::Loaded {
            *kind = Vehicle::Empty;
            *kg = setup.local.switching.tare_kg;
        }
    }
    fleets.push(build_fleet(
        setup,
        schedule.key,
        4,
        "local-empty",
        &roster,
        false,
    )?);
    Ok(fleets)
}

impl Scenario {
    pub fn load() -> Result<Self, String> {
        let cards = ShortlineCards::load().map_err(|e| e.to_string())?;
        let pins = cards.digests();
        let (_, profile) = cards.into_parts();
        let physical = Cards::parse(DAVIS, TEDB, FUEL).map_err(|e| e.to_string())?;
        if physical.card_digests() != [pins.davis, pins.tedb]
            || profile.rail_profile().profile_digest() != pins.profile
        {
            return Err("SL1 card digest mismatch".into());
        }
        let mut store = Evaluator::default();
        let world = generate_world(&mut store, "gen:shortline/v1", PUBLIC_LAYOUT)
            .map_err(|e| e.to_string())?;
        let bound = world
            .report
            .physical_cards
            .as_ref()
            .ok_or("SL1 world has no physical cards")?;
        if bound != &pins {
            return Err("generated world changed the physical cards".into());
        }
        timing_inputs(&store, &world, |t, s| {
            let infra = t.infra.digest().map_err(|e| e.to_string())?;
            if world.report.table_digests.get("infra") != Some(&infra) {
                return Err("generated infrastructure does not match its world".into());
            }
            Ok(Self {
                rail: profile.rail_profile().clone(),
                sections: sections(t, &profile)?,
                world: world.report.world_commitment,
                world_cards: [bound.davis, bound.tedb, bound.profile.to_content_hash()],
                infra,
                fleets: fleets(t, s, &physical)?,
            })
        })
    }

    pub fn manifest(&self, cards: &Cards) -> ProducerManifest {
        let [davis, tedb] = cards.card_digests();
        let profile = self.rail.profile_digest();
        ProducerManifest {
            variant: MicroVariant::T2aPointMass,
            code_rev: super::code_rev(),
            cards: vec![davis, tedb, profile.to_content_hash()],
            profile,
            pneumatic: PneumaticSupport::SimpleOnly,
            d_class: Determinism::D2,
        }
    }

    pub fn store(&self) -> CardStore {
        let profile = self.rail.profile_digest();
        CardStore::from([
            (Blake3::hash(DAVIS.as_bytes()), DAVIS.as_bytes().to_vec()),
            (Blake3::hash(TEDB.as_bytes()), TEDB.as_bytes().to_vec()),
            (profile.to_content_hash(), self.rail.canonical_bytes()),
        ])
    }

    pub fn track(&self, fleet: &Fleet) -> Result<(Track, u64), String> {
        let len = fleet.consist.length_mm();
        let timing = if fleet.control {
            // 404 m, wholly on §14.4's tangent 6-8 km. The one-km
            // curve at 5-6 km is intentionally part of the local run.
            if 6_500_000u64
                .checked_sub(len)
                .is_none_or(|rear| rear < 6_000_000)
                || self.sections.iter().any(|s| {
                    s.rail.from_mm < 7_900_000
                        && s.rail.to_mm > 6_500_000 - len
                        && (s.rail.grade_ppm != 12000 || s.radius_m != Some(0))
                })
            {
                return Err("control support is not the constant 1.2% tangent".into());
            }
            TimingPoints {
                entry_mm: 6_500_000,
                protected_exit_mm: 7_300_000,
                target_mm: 7_900_000,
            }
        } else {
            let target_mm = self.sections.last().ok_or("no SL1 main line")?.rail.to_mm;
            // The local starts fully on the measured alignment, rear at
            // zero. Its head stops at the interchange end of that profile.
            let protected_exit_mm = target_mm.checked_sub(len).ok_or("local longer than main")?;
            TimingPoints {
                entry_mm: len,
                protected_exit_mm,
                target_mm,
            }
        };
        let track =
            Track::new(&self.rail, &self.sections, timing, &[], &[]).map_err(|e| e.to_string())?;
        Ok((track, timing.entry_mm))
    }
}
