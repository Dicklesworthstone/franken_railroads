//! Dated, synthetic Shortline-1 resources. Only the evaluator's generated
//! tables can disclose the realized occupation and movement plan.
mod clock;
mod recovery;
pub mod routes;
pub use super::permissions::{SPEED_MM_PER_S, TRAFFIC as LOCAL_TRAFFIC};
pub use recovery::Recovery;
mod hazard;
mod intake;
pub use intake::Intake;
pub mod local;

pub(crate) use hazard::draw_hazard;

use super::{Digest, GeneratedTables, Row, WorldError, invalid, layers::Keys, root};
use crate::{Card, LinkKind, MILE_MM};
pub use clock::YardCalendar;
use frr_core::{
    key::{BlockId, EntityKey, LawVersionId, LeadId, RailroadId, SegId, TrackId, UnitId},
    money::Currency,
    service::{
        AssignmentPurpose, BlockTrackAssignment, DemurrageRuleId, DemurrageRuleRef, PlanId,
        ServiceDate, ServiceSymbol,
    },
    time::{ScenarioEpoch, Tick, ZoneRulesId},
};
use frr_yard::{
    BlockToTrackPlan, BlockToTrackPlanRef, ConsistRevision, EventKey, FixtureYard, Inbound,
    OverflowRule, Phase, ServiceRun, SortSpec, TrackFormulation, TrackSpec, YardDataBasis, YardId,
    YardKind, YardOutputs, YardState,
    arrive::{OpeningTrain, load_opening},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const FLAT: &str = "fx-flat-1";
pub const INSTRUMENT_BOOK: &str =
    include_str!("../../../../scenarios/shortline-1/instrument_book.toml");
const MINUTE: i64 = 60_000;
const WRONG_YARD: WorldError = WorldError::CardBindingMismatch { card: FLAT };

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpeningDuty {
    DeclaredSynthetic,
}

/// Authored elapsed limits for this synthetic job, never a legal determination.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TourTerms {
    pub minimum_rest_ms: u64,
    pub max_tour_duty_ms: u64,
    pub securement_ms: u64,
    pub operating_cents_per_hour: u64,
    pub standby_cents_per_hour: u64,
    pub securement_cents_per_hour: u64,
}

/// A single operating craft for this synthetic local. The credential and
/// territory belong to the named board employee. Real staffing rules require
/// independent operative rows.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    pub carrier: RailroadId,
    pub territory: SegId,
    pub credential_row: LawVersionId,
    pub duty_row: LawVersionId,
    pub credential_evidence: u32,
    pub credential_from_ms: i64,
    pub credential_until_ms: i64,
    pub territory_until_ms: i64,
    pub prior_rest_ms: i64,
    pub call_lead_ms: i64,
    pub engine_ready_ms: i64,
    pub engine_serviceable: bool,
    pub turnaround_ms: u64,
}

impl super::ShortlineCards {
    /// Both Shortline layouts use the same authored synthetic tour and
    /// daily credential terms. The mini supplies its own call lead and board.
    pub fn crew_terms(&self) -> (TourTerms, Assignment) {
        (self.operating.card.tour, self.operating.card.assignment)
    }
}

impl Assignment {
    fn validate(self) -> Result<(), WorldError> {
        if self.carrier.get() == 0
            || self.territory.get() == 0
            || self.credential_row.get() == 0
            || self.duty_row.get() == 0
            || self.credential_evidence == 0
            || self.credential_from_ms >= self.credential_until_ms
            || self.territory_until_ms <= 0
            || self.prior_rest_ms <= 0
            || self.call_lead_ms <= 0
            || self.turnaround_ms == 0
        {
            return Err(invalid(
                "incomplete Shortline crew or locomotive assignment",
            ));
        }
        Ok(())
    }
}

/// Scripted transfers and reporting cutoffs for one synthetic operating day.
/// The two movements are inputs, independent of earned or invoiced amounts.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementTerms {
    pub closes_ms: [i64; 2],
    pub collecting_site: u32,
    pub received_ms: i64,
    pub received_cents: i64,
    pub paid_ms: i64,
    pub paid_cents: i64,
    pub applied_ms: i64,
}

impl SettlementTerms {
    fn validate(self, customers: u32) -> Result<(), WorldError> {
        let [first, last] = self.closes_ms;
        if first <= 0
            || last != super::DAY
            || !(1..=customers).contains(&self.collecting_site)
            || self.received_cents <= 0
            || self.paid_cents <= 0
            || self.received_ms.min(self.paid_ms) <= first
            || self.applied_ms <= self.received_ms.max(self.paid_ms)
            || self.applied_ms > last
        {
            return Err(invalid("invalid Shortline cash or close schedule"));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OperatingCard {
    currency: Currency,
    route_miles: u32,
    customers: u32,
    interchanges: u32,
    yard: String,
    yard_digest: Digest,
    yard_zone: ZoneRulesId,
    instrument_book: Digest,
    demurrage_rule: [u32; 2],
    history: OpeningDuty,
    tour: TourTerms,
    switching: local::Switching,
    hazard: hazard::Prior,
    pub(super) intake: Intake,
    pub(super) exchange: local::ExchangeTerms,
    settlement: SettlementTerms,
    assignment: Assignment,
    maintenance: recovery::Work,
    routes: routes::Terms,
    switching_cents_per_hour: u64,
    receiving_track: u32,
    classification_tracks: [u32; 2],
    assembly_tracks: [u32; 2],
    classification_minutes: [u16; 3],
    assembly_minutes: [u16; 3],
}

/// The tariff consumer resolves the terms with frr-econ. The generator
/// binds the exact registered source and the versioned reference only.
#[derive(Deserialize)]
struct Book {
    schema_version: u16,
    currency: Currency,
    demurrage: Rule,
}
#[derive(Deserialize)]
struct Rule {
    id: u32,
    version: u32,
}

pub(super) struct OperatingBinding {
    pub calendar: YardCalendar,
    pub fixture: FixtureYard,
    pub card: OperatingCard,
    pub digest: Digest,
}

pub(super) fn flat_yard(
    text: &str,
    name: &str,
    expected: Digest,
) -> Result<FixtureYard, WorldError> {
    let yard = FixtureYard::parse(
        text,
        YardId::new(1),
        BlockToTrackPlanRef { id: 1, version: 1 },
    )
    .map_err(|_| WRONG_YARD)?;
    let spec = &yard.spec;
    let [lead] = &spec.leads[..] else {
        return Err(WRONG_YARD);
    };
    let units = spec.tracks().map(|t| t.unit).collect::<BTreeSet<_>>();
    if name != FLAT
        || yard.name != name
        || yard.digest != expected
        || expected != Digest::hash(super::registry::YARD.as_bytes())
        || spec.kind != YardKind::Flat
        || spec.basis != YardDataBasis::Synthetic
        || !matches!(spec.sort, SortSpec::Flat { leads: 1, .. })
        || yard.jobs_by_shift != [1; 3]
        || !spec.staging.is_empty()
        || [
            spec.receiving.len(),
            spec.bowl.len(),
            spec.departure.len(),
            spec.interchange.len(),
            spec.rip.len(),
        ] != [2, 6, 2, 1, 1]
        || units.len() != 12
        || lead.serves.len() != 12
        || spec
            .tracks()
            .any(|t| !lead.serves.contains(&t.id) || t.access.iter().any(|&(_, id)| id != lead.id))
    {
        return Err(WRONG_YARD);
    }
    Ok(yard)
}

impl OperatingCard {
    pub(super) fn bind(
        self,
        parameters: Card,
        source: &str,
        yard: &str,
    ) -> Result<OperatingBinding, WorldError> {
        let fixture = flat_yard(yard, &self.yard, self.yard_digest)?;
        self.switching.validate()?;
        self.exchange.validate()?;
        self.assignment.validate()?;
        self.maintenance.validate()?;
        self.routes.validate()?;
        self.settlement.validate(self.customers)?;
        self.hazard.validate()?;
        self.intake.validate(self.customers)?;
        let book: Book =
            toml::from_str(INSTRUMENT_BOOK).map_err(|_| invalid("Shortline book encoding"))?;
        if self.currency != Currency::Usd
            || self.currency != book.currency
            || self.route_miles != parameters.spine_miles
            || self.customers != parameters.customers
            || self.interchanges != 1
            || self.switching_cents_per_hour == 0
            || [
                self.tour.operating_cents_per_hour,
                self.tour.standby_cents_per_hour,
                self.tour.securement_cents_per_hour,
            ]
            .contains(&0)
            || self.tour.minimum_rest_ms == 0
            || self.tour.securement_ms == 0
            || self.tour.securement_ms >= self.tour.max_tour_duty_ms
            || self.assembly_minutes[0] < self.classification_minutes[2]
            || self.assembly_minutes[2] > 8 * 60
        {
            return Err(invalid("inconsistent Shortline operating parameters"));
        }
        if book.schema_version != 1
            || self.instrument_book != Digest::hash(INSTRUMENT_BOOK.as_bytes())
            || self.demurrage_rule != [book.demurrage.id, book.demurrage.version]
        {
            return Err(WorldError::CardBindingMismatch {
                card: "shortline-1/instrument_book",
            });
        }
        Ok(OperatingBinding {
            calendar: YardCalendar::chicago(&self.yard_zone)?,
            fixture,
            card: self,
            digest: Digest::hash(source.as_bytes()),
        })
    }
}

#[derive(Debug, Serialize)]
pub struct TrackResource {
    pub track: TrackId,
    pub unit: UnitId,
    pub clear_mm: u64,
    pub cars: Vec<EntityKey>,
    pub lengths_mm: Vec<u64>,
}

#[derive(Debug, Serialize)]
pub struct LeadOccupation {
    pub lead: LeadId,
    pub resource: EntityKey,
    pub train: EntityKey,
    pub consist: Vec<EntityKey>,
    pub service: ServiceRun,
    pub start: EventKey,
    pub world: u64,
}

impl LeadOccupation {
    fn revision(&self) -> ConsistRevision {
        let digest = Digest::hash(
            &self
                .consist
                .iter()
                .skip(1)
                .flat_map(|c| c.to_bytes())
                .collect::<Vec<_>>(),
        );
        ConsistRevision {
            train: self.train,
            rev: 1,
            digest,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct BlockWindow {
    pub cars: Vec<EntityKey>,
    pub length_mm: u64,
    pub classify: BlockTrackAssignment,
    pub assemble: BlockTrackAssignment,
}

#[derive(Debug, Serialize)]
pub struct CrewStart {
    pub history: OpeningDuty,
    pub board: EntityKey,
    pub through: Tick,
    pub switching_cents_per_hour: u64,
}

#[derive(Debug, Serialize)]
pub struct ShortlineSetup {
    pub card: Digest,
    pub yard_digest: Digest,
    pub epoch: ScenarioEpoch,
    pub calendar: YardCalendar,
    pub currency: Currency,
    pub instrument_book: Digest,
    pub demurrage: DemurrageRuleRef,
    pub tracks: Vec<Row<TrackResource>>,
    pub lead: LeadOccupation,
    pub blocks: Vec<BlockWindow>,
    pub crew: Vec<Row<CrewStart>>,
    pub tour: TourTerms,
    pub local: local::LocalSetup,
    pub intake: Intake,
    pub exchange: local::ExchangeTerms,
    pub settlement: SettlementTerms,
    pub assignment: Assignment,
    pub recovery: Recovery,
    pub routes: routes::RouteBook,
    #[serde(skip)]
    fixture: FixtureYard,
}

impl ShortlineSetup {
    pub fn yard(&self) -> &FixtureYard {
        &self.fixture
    }

    /// The locomotive holds the approach. Its cars are already on the
    /// receiving track at tick zero. Decode the committed order and start
    /// the yard's inspection law with that world's visit clock.
    pub fn open_yard(&self) -> Result<(YardState, YardOutputs), WorldError> {
        let layout = &self.fixture.spec;
        let mut occupied = self.tracks.iter().filter(|r| !r.value.cars.is_empty());
        let track = &occupied
            .next()
            .ok_or_else(|| invalid("no Shortline carry-in"))?
            .value;
        if occupied.next().is_some() || self.lead.consist.get(1..) != Some(track.cars.as_slice()) {
            return Err(invalid("receiving cut differs from the local consist"));
        }
        let opening = OpeningTrain {
            track: track.track,
            inbound: Inbound {
                run: self.lead.service,
                consist: self.lead.revision(),
                cars: track.cars.clone(),
            },
            lengths_mm: track.lengths_mm.clone(),
        };
        let (mut yard, outputs) = load_opening(
            layout.clone(),
            layout.plan.version,
            self.lead.world,
            0,
            self.lead.start,
            &[opening],
        )
        .map_err(|_| invalid("failed to load Shortline receiving cut"))?;
        yard.install_plan(BlockToTrackPlan {
            version: layout.plan.version,
            assign: self
                .blocks
                .iter()
                .flat_map(|b| [b.classify.clone(), b.assemble.clone()])
                .collect(),
            overflow: OverflowRule::Hold,
            formulation: TrackFormulation::Dated,
        })
        .map_err(|_| invalid("unusable Shortline dated plan"))?;
        Ok((yard, outputs))
    }

    pub(super) fn resources(
        &self,
        base: Digest,
        yard: Digest,
        epoch: ScenarioEpoch,
    ) -> Result<Digest, WorldError> {
        if self.yard_digest != yard
            || self.fixture.digest != yard
            || self.epoch != epoch
            || self.calendar.operating.rule_revision() != self.calendar.rules.revision()
            || self.calendar.operating.digest() != epoch.calendar_rules()
        {
            return Err(invalid("foreign Shortline opening inputs"));
        }
        root("frr.gen.shortline-resources/v1", (base, self))
    }
}

fn window(
    block: BlockId,
    purpose: AssignmentPurpose,
    tracks: &[TrackSpec],
    id: u32,
    times: [u16; 3],
    length: u64,
) -> Result<BlockTrackAssignment, WorldError> {
    let track = tracks
        .iter()
        .find(|t| t.id.get() == id && t.clear_mm >= length)
        .ok_or_else(|| invalid("no usable Shortline block track"))?;
    let &[(end, lead)] = track.access.as_slice() else {
        return Err(WRONG_YARD);
    };
    let [from, cutoff, to] = times.map(|minute| Tick::new(i64::from(minute) * MINUTE));
    BlockTrackAssignment::new(block, track.id, from, to, purpose, end, lead, Some(cutoff))
        .map_err(|_| invalid("bad Shortline block interval or cutoff"))
}

impl OperatingBinding {
    pub(super) fn booking_start(&self) -> Result<Tick, WorldError> {
        Ok(self.card.intake.slot(0, self.card.customers)?.start)
    }

    pub(super) fn release_time(&self) -> Tick {
        Tick::new(i64::from(self.card.assembly_minutes[2]) * MINUTE)
    }

    pub(super) fn mini_local(
        &self,
        t: &GeneratedTables,
        keys: &mut Keys,
    ) -> Result<local::LocalSetup, WorldError> {
        local::build(t, keys, self.card.switching)
    }

    fn blocks(&self, t: &GeneratedTables) -> Result<Vec<BlockWindow>, WorldError> {
        let mut blocks = Vec::new();
        let spec = &self.fixture.spec;
        let mut used = BTreeSet::new();
        let width = t.orders.len() / self.card.classification_tracks.len();
        if width == 0 || width * 2 != t.orders.len() {
            return Err(invalid("uneven local blocks"));
        }
        for (i, vehicles) in t.vehicles[1..].chunks_exact(width).enumerate() {
            let block = BlockId::new_checked(i as u32 + 1);
            let cars: Vec<_> = vehicles.iter().map(|r| r.key).collect();
            let length_mm = cars
                .iter()
                .try_fold(0_u64, |length, car| {
                    let vehicle = t
                        .vehicles
                        .iter()
                        .find(|v| v.key == *car && !v.value.locomotive)?;
                    length.checked_add(vehicle.value.length_mm)
                })
                .ok_or_else(|| invalid("missing block vehicle"))?;
            let classify = window(
                block,
                AssignmentPurpose::Classify,
                &spec.bowl,
                self.card.classification_tracks[i],
                self.card.classification_minutes,
                length_mm,
            )?;
            let assemble = window(
                block,
                AssignmentPurpose::Assemble,
                &spec.departure,
                self.card.assembly_tracks[i],
                self.card.assembly_minutes,
                length_mm,
            )?;
            if !used.insert(classify.track) || !used.insert(assemble.track) {
                return Err(invalid("simultaneous local block use"));
            }
            blocks.push(BlockWindow {
                cars,
                length_mm,
                classify,
                assemble,
            });
        }
        Ok(blocks)
    }

    pub(super) fn rows(
        &self,
        keys: &mut Keys,
        t: &GeneratedTables,
        epoch: ScenarioEpoch,
        recovery: Recovery,
        profile: &crate::profile::ShortlineProfile,
    ) -> Result<ShortlineSetup, WorldError> {
        let [train] = t.schedules.as_slice() else {
            return Err(invalid("one local required"));
        };
        let schedule = &train.value;
        let net = &t.network;
        let route_mm: u64 = net
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::Main)
            .map(|l| l.length.get())
            .sum();
        if t.yard != self.fixture.digest
            || schedule.ready < self.release_time()
            || route_mm != u64::from(self.card.route_miles) * MILE_MM
            || net.customers.len() != self.card.customers as usize
            || t.orders.len() != net.customers.len()
            || t.vehicles.len() != t.orders.len() + 1
            || t.sites
                .iter()
                .filter(|s| s.value.role == "interchange")
                .count()
                != self.card.interchanges as usize
            || !t.resources.iter().any(|r| {
                r.key == schedule.initial_resource && r.value.occupied_by == Some(train.key)
            })
            || !t
                .vehicles
                .iter()
                .map(|v| v.key)
                .eq(schedule.vehicles.iter().copied())
            || t.vehicles
                .iter()
                .any(|v| v.value.initial_resource != schedule.initial_resource)
        {
            return Err(invalid("opening local differs from Shortline card"));
        }
        let spec = &self.fixture.spec;
        if !t.vehicles.first().is_some_and(|v| v.value.locomotive)
            || t.vehicles[1..].iter().any(|r| r.value.locomotive)
        {
            return Err(invalid("expected one leading engine"));
        }
        let yard = t
            .sites
            .iter()
            .find(|r| r.value.role == "yard")
            .ok_or_else(|| invalid("no yard site"))?
            .key;
        let vehicles = &t.vehicles;
        let service_day = i32::try_from(epoch.origin().get().div_euclid(super::DAY))
            .map_err(|_| invalid("invalid service day"))?;
        let tracks = spec
            .tracks()
            .map(|t| {
                let key = keys.mint(1, "flat track", u128::from(t.id.get()))?;
                let (cars, lengths_mm) = if t.id.get() == self.card.receiving_track {
                    vehicles[1..]
                        .iter()
                        .map(|r| (r.key, r.value.length_mm))
                        .unzip()
                } else {
                    (Vec::new(), Vec::new())
                };
                Ok(Row::new(
                    key,
                    TrackResource {
                        track: t.id,
                        unit: t.unit,
                        clear_mm: t.clear_mm,
                        cars,
                        lengths_mm,
                    },
                ))
            })
            .collect::<Result<Vec<_>, WorldError>>()?;
        let crew = t
            .employees
            .iter()
            .map(|employee| {
                if !t
                    .boards
                    .iter()
                    .any(|b| b.key == employee.value.board && b.value.contains(&employee.key))
                {
                    return Err(invalid("employee absent from Shortline board"));
                }
                Ok(Row::new(
                    employee.key,
                    CrewStart {
                        history: self.card.history,
                        board: employee.value.board,
                        through: Tick::ZERO,
                        switching_cents_per_hour: self.card.switching_cents_per_hour,
                    },
                ))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if !t
            .employees
            .iter()
            .any(|e| e.key == schedule.crew && e.value.available_at <= schedule.ready)
        {
            return Err(invalid("local starts without its crew"));
        }
        let [id, version] = self.card.demurrage_rule;
        let setup = ShortlineSetup {
            card: self.digest,
            yard_digest: t.yard,
            epoch,
            calendar: self.calendar.clone(),
            currency: self.card.currency,
            instrument_book: self.card.instrument_book,
            demurrage: DemurrageRuleRef {
                id: DemurrageRuleId::new(id),
                version,
            },
            tracks,
            lead: LeadOccupation {
                lead: spec.leads[0].id,
                resource: schedule.initial_resource,
                train: train.key,
                consist: schedule.vehicles.clone(),
                service: ServiceRun {
                    plan: PlanId::new(spec.plan.id),
                    version: spec.plan.version,
                    service: ServiceSymbol::new(1),
                    date: ServiceDate::new(service_day),
                    section: 0,
                },
                world: net.seed,
                start: EventKey {
                    t: Tick::ZERO,
                    round: 0,
                    phase: Phase::Yard,
                    oseq: 1,
                    target: yard,
                    origin: train.key,
                },
            },
            blocks: self.blocks(t)?,
            crew,
            tour: self.card.tour,
            intake: self.card.intake.clone(),
            exchange: self.card.exchange,
            settlement: self.card.settlement,
            assignment: self.card.assignment,
            recovery,
            routes: routes::RouteBook::build(t, profile, self.card.routes.clone(), self.digest)?,
            local: local::build(t, keys, self.card.switching)?,
            fixture: self.fixture.clone(),
        };
        setup.recovery.verify(t, &setup)?;
        let bridge = setup.routes.bridge.carried()?;
        let mut crossed = false;
        for i in 0..t.services.len() {
            let path = setup.service_path(t, i)?;
            for visit in path.intervals.iter().filter(|v| v.section.span == bridge) {
                let rating = setup.resolve_bridge(visit.occupied)?;
                if rating.carried() != bridge {
                    return Err(invalid("mismatched Shortline bridge rating"));
                }
                crossed = true;
            }
        }
        if !crossed {
            return Err(invalid("bridge absent from Shortline service"));
        }
        setup.classified(t)?;
        Ok(setup)
    }
}
