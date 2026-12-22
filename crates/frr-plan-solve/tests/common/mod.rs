use frr_core::{
    Digest,
    key::{BlockId, EntityKey, EntityKind, EntityKindRegistry, RailroadId, YardId},
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol, WeekTime},
    time::{
        CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
        Tick, UtcMillis, ZoneRules, ZoneRulesId,
    },
};
use frr_plan::{
    check::{
        connections::{AmbiguityRule, PickupStop, expand_pickups},
        itinerary::CarryingLeg,
    },
    schema::PlanVersionRef,
};

pub fn at(minute: i64) -> Tick {
    Tick::new(minute * 60_000)
}

pub fn car(serial: u64) -> EntityKey {
    let kind = EntityKind::new_checked(3, EntityKindRegistry::built_in().unwrap()).unwrap();
    EntityKey::new_checked(kind, serial).unwrap()
}

pub fn plan() -> PlanVersionRef {
    PlanVersionRef {
        plan: PlanId::new(7),
        version: 2,
        digest: Digest::hash(b"rolling freight"),
    }
}

pub fn movement(
    symbol: u32,
    from: u32,
    to: u32,
    departure: i64,
    arrival: i64,
    carrier: u32,
) -> CarryingLeg {
    let issuer = plan();
    let run = ServiceRun {
        plan: issuer.plan,
        version: issuer.version,
        service: ServiceSymbol::new(symbol),
        date: ServiceDate::new(0),
        section: 1,
    };
    let day = CivilDate::new(2026, 11, 30).unwrap();
    let zone = ZoneRulesId::new("Fixture/RollingFreight").unwrap();
    let rules = PinnedZoneRules::new(
        Digest::hash(b"rolling freight UTC"),
        vec![
            ZoneRules::new(
                zone.clone(),
                UtcMillis::new(i64::MIN),
                UtcMillis::new(i64::MAX),
                0,
                vec![],
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let calendar = OperatingCalendar::new(
        zone,
        rules.revision(),
        LocalTime::new(0, 0, 0, 0).unwrap(),
        LocalResolution::RequireOffset,
    );
    let block = BlockId::new_checked(symbol);
    let weekly = |minute| WeekTime::new(u32::try_from(at(minute).get()).unwrap()).unwrap();
    let stops = expand_pickups(
        run,
        &[
            PickupStop {
                departure: weekly(departure),
                pickups: vec![block],
                cutoffs: vec![(block, weekly(departure - 10))],
            },
            PickupStop {
                departure: weekly(arrival),
                pickups: vec![],
                cutoffs: vec![],
            },
        ],
        day,
        ScenarioEpoch::new(day.start_of_day().unwrap(), calendar.digest()),
        &rules,
        &calendar,
        AmbiguityRule::Refuse,
    )
    .unwrap();
    CarryingLeg {
        plan: issuer,
        board: stops[0].clone(),
        set_out: stops[1].clone(),
        from: YardId::new(from),
        to: YardId::new(to),
        carrier: RailroadId::new_checked(carrier),
        block,
        arrival: at(arrival),
    }
}
