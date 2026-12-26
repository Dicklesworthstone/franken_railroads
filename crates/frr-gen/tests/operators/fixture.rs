// Shortline Mini fixture inputs and dated schedule shared with BD-0065's
// composition root. Only the tests and driver read the expected rows.
const CUT: i64 = 80_000_100;

fn fixture(s: Series) -> &'static str {
    match s {
        Series::Puws => include_str!("../../cards/operators/puws.json"),
        Series::Road => include_str!("../../cards/operators/road.json"),
        Series::Tonnage => include_str!("../../cards/operators/tonnage.json"),
        Series::Service => include_str!("../../cards/operators/service.json"),
        Series::TrainMiles => include_str!("../../cards/operators/train_miles.json"),
        Series::Tariffs => include_str!("../../cards/operators/tariffs.json"),
        Series::Crossings => include_str!("../../cards/operators/crossings.json"),
        Series::Incidents => include_str!("../../cards/operators/incidents.json"),
        Series::Emissions => include_str!("../../cards/operators/emissions.json"),
        Series::Terrain => include_str!("../../cards/operators/terrain.json"),
        Series::Mapping => include_str!("../../cards/operators/mapping.json"),
        Series::StateGis => include_str!("../../cards/operators/state_gis.json"),
        Series::Anchors => include_str!("../../cards/operators/anchors.json"),
    }
}

fn sample(s: Series) -> Value {
    serde_json::from_str(fixture(s)).expect("hand-computed example")
}

fn facts(s: Series) -> Vec<Value> {
    sample(s)["facts"].as_array().unwrap().clone()
}

fn window(cut: i64) -> ReportWindow {
    ReportWindow {
        start_ms: 0,
        end_ms: 80_000_000,
        release_cut_ms: cut,
    }
}

fn bind(s: Series, cuts: &[i64]) -> Forward {
    let Role::Actor { desk, .. } = actor() else {
        panic!("Shortline actor")
    };
    let schedule = Schedule {
        regime: RegimeVersionId::from_digest(d(7)),
        scope: d(s as u8 + 41),
        audience: AccessClass::Actor(person(1).id),
        releases: cuts
            .iter()
            .map(|&cut| Release {
                window: window(cut),
                published_ms: cut + 1,
                delivered_ms: cut + 2,
                recipient: Audience::Actor {
                    principal: person(1),
                    desk,
                },
            })
            .collect(),
        reads: Taint::default(),
    };
    Forward::bind(s, schedule).expect("registered analogue")
}

fn setup(mirror: &DisclosureMirror) -> (Evaluator, SealedWorld) {
    draw_family(mirror, Mini::new(hazard(None)))
}

fn draw_family(mirror: &DisclosureMirror, mut family: Mini) -> (Evaluator, SealedWorld) {
    let mut owner = Evaluator::default();
    family.spec.disclosure = mirror.id();
    let context = DrawContext {
        records: vec![],
        reports: mirror.report_processes(),
    };
    let sealed = family.draw_at(&mut owner, &context);
    let streams = family.streams();
    for n in context.reports {
        streams.draws(Process::Report(n)).expect("report stream");
    }
    (owner, sealed)
}

fn episode(purpose: Purpose) -> EpisodeSpec {
    EpisodeSpec {
        arm: d(31),
        namespace: SealedRunNamespace(d(32)),
        purpose,
        mirror_budget_ns: 1_000_000,
    }
}

fn delta(card: &OperatorCard, n: usize, row: &Value) -> FactDelta {
    let mut key = [0; 32];
    key[0..2].copy_from_slice(&card.process.to_be_bytes());
    key[24..].copy_from_slice(&(n as u64).to_be_bytes());
    FactDelta {
        schema: card.input_schema.clone(),
        scope: card.scope,
        key: Digest::from_bytes(key),
        observed_ms: 3,
        change: Change::Insert(Contribution::Row(serde_json::to_vec(row).unwrap())),
        reads: Taint::default(),
    }
}

fn frame(card: &OperatorCard, values: &[Value]) -> Vec<FactDelta> {
    values
        .iter()
        .enumerate()
        .map(|(i, v)| delta(card, i, v))
        .collect()
}
