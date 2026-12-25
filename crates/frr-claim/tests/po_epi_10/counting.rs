//! Case 9. Reconcile counted events before asking the production
//! reducers to pool quantities. Preserve native records on every failure.
use super::{
    access::{cursor, delivered_cut},
    desk::*,
};
use crate::common::base_leaf_request;
use frr_claim::*;
use frr_core::{
    ContentHash,
    ids::{EvidenceCutId, UnitRef},
    lane::{LicenceLane, Taint},
    quantity::Rational,
    refusal::Refusal,
    time::{AvailabilityWitnessRef, Bound, Bounds, DeliveryCursor, SourceArtifactRef},
};
use std::collections::BTreeSet;

const INPUT: &str = include_str!("../../../../fixtures/gauge/po_epi_10/counting.toml");

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    miles: [i64; 2],
    hours: [i64; 2],
    published_mph: [i64; 2],
    pooled: [i64; 2],
    arithmetic: [i64; 2],
    time_harmonic: [i64; 2],
    shipment: String,
    tonnes: i64,
    reported_tonnes: [i64; 3],
    countries: [String; 3],
    km: [i64; 3],
    tonne_km: [i64; 3],
    total_workload: i64,
    receipt: String,
    ledgers: [String; 2],
}

fn hash(label: &str) -> ContentHash {
    ContentHash::hash(label.as_bytes())
}
fn number(n: i64) -> Rational {
    Rational::from_integer(n.into())
}
fn ratio([n, d]: [i64; 2]) -> Rational {
    Rational::new(n.into(), d.try_into().unwrap()).unwrap()
}
fn measure(m: &str) -> MeasureRef {
    MeasureRef::from_digest(hash(m))
}

struct Native {
    claim: Claim<i64>,
    part: Contribution,
}

// Only bytes the publisher actually released enter a source address.
// Neither the answer table nor another publisher's records are inputs.
#[derive(Clone, Copy, serde::Serialize)]
struct Record<'a> {
    label: &'a str,
    region: &'a str,
    measure: &'a str,
    value: i64,
    object: Option<&'a str>,
}

impl Record<'_> {
    fn digest(self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(&self).unwrap())
    }

    fn issue(self, ev: &mut FixtureEvidence, key: EvidenceCutId) -> Native {
        let source = self.digest();
        let Self {
            label,
            region,
            measure: m,
            value: n,
            object,
        } = self;
        let read = members(ev, &[source]);
        let access = ev.resolved_cut(key).unwrap().eligible();
        ev.insert_producer_proof(ProducerAccessProof::bound(
            access,
            Taint::default(),
            hash("synthetic record reader"),
        ));
        let mut req = base_leaf_request(key, read, access, SourceArtifactRef::from_digest(source));
        let estimand = EstimandRef::from_digest(hash(&format!("{label}/{m}")));
        ev.insert_estimand(estimand, About::Record);
        let support = Support::new(
            SpatialSupport::Aggregate(AggregateRef::from_digest(hash(region))),
            PeriodRef::from_digest(hash("fixture-week")),
            PopulationRef::from_digest(hash("eligible")),
        );
        req.scope = ScopeKey::new(
            estimand,
            support,
            VintageRef::from_digest(source),
            RoleBinding::NotEvidenceForFitOrScore,
        );
        req.class = EvidenceClass::Synthetic;
        req.colour = EvidenceColour::Unrated;
        req.value = ClaimValue::Exact(n);
        req.unit = UnitRef::from_digest(hash(m));
        req.additivity = if m == "mph" {
            Additivity::Intensive {
                reducer: ReducerRef::from_digest(hash("pooled miles / hours")),
            }
        } else {
            Additivity::Extensive {
                measure: measure(m),
            }
        };
        let claim = Claim::source_leaf(req, ev).unwrap();
        let part = Contribution {
            claim: claim.id(),
            support,
            value: Quantity::new(number(n), claim.unit(), measure(m)),
            counted_key: object.map(|s| CountedKey(hash(s))),
            component: None,
        };
        Native { claim, part }
    }
}

fn native(label: &str, region: &str, m: &str, n: i64, object: Option<&str>) -> Native {
    let row = Record {
        label,
        region,
        measure: m,
        value: n,
        object,
    };
    let mut ev = FixtureEvidence::new();
    let key = cut(&mut ev, &twin(), LicenceLane::Open, None, &[row.digest()]).unwrap();
    row.issue(&mut ev, key)
}

fn assert_refusal(err: &Refusal, code: u16, name: &str) {
    assert_eq!(err.code.raw(), code, "{err:?}");
    assert_eq!(err.code, claim::lookup_row_by_name(name).unwrap().code);
    assert_eq!(err.exit.0, 3);
    eprintln!("{code} {name} via {:?}", err.binding_rule);
}

fn speed_recipe() -> RecipeBody {
    RecipeBody {
        reporter_perimeter: PopulationRef::from_digest(hash("eligible")),
        eligible: EligibilityRuleRef::from_digest(hash("EP724.train-type")),
        start_events: BTreeSet::new(),
        end_events: BTreeSet::new(),
        exclusions: vec![],
        containments: vec![],
        numerator: Some(measure("train-mi")),
        denominator: Some(measure("train-h")),
        calendar: PeriodRef::from_digest(hash("fixture-week")),
        counted: CountedObject::TrainRun,
        dedup_key: Some(DedupKeyRef::from_digest(hash("train-run"))),
    }
}

#[test]
fn miles_and_hours_must_cover_the_same_cells() {
    let [a, b] =
        ["east", "west"].map(|region| native("run", region, "train-mi", 100, Some(region)).part);
    let mut n = [a, b];
    let mut d =
        ["east", "west"].map(|region| native("run", region, "train-h", 2, Some(region)).part);
    let later = |s: Support| {
        Support::new(
            *s.space(),
            PeriodRef::from_digest(hash("next-week")),
            s.population(),
        )
    };
    n[1].support = later(n[1].support);
    d[1].support = later(d[1].support);
    let recipe = speed_recipe();
    d.reverse();
    assert_eq!(reduce_ratio(&n, &d, &recipe).unwrap(), number(50));
    // Both sides still mention east, west, this week and next. No single
    // space × period cell has *both* a distance and a duration any more.
    d[0].support = Support::new(
        *n[1].support.space(),
        n[0].support.target_period(),
        n[0].support.population(),
    );
    d[1].support = later(d[1].support);
    assert_refusal(
        &reduce_ratio(&n, &d, &recipe).unwrap_err(),
        151,
        ROW_INVALID_SUPPORT_OPERATION,
    );
    eprintln!("case 9 permuted pairs pooled, crossed regions and weeks refused");
}

#[test]
fn one_run_missing_hours_is_still_withheld() {
    let miles =
        ["run-a", "run-b"].map(|run| native(run, "railway", "train-mi", 100, Some(run)).part);
    let hours = native("run-a", "railway", "train-h", 2, Some("run-a")).part;
    assert_refusal(
        &reduce_ratio(&miles, &[hours], &speed_recipe()).unwrap_err(),
        151,
        ROW_INVALID_SUPPORT_OPERATION,
    );
    eprintln!("case 9 half the hours withheld cannot yield 100 mph");
}

pub fn trains() {
    let d: Data = toml::from_str(INPUT).unwrap();
    let recipe = speed_recipe();
    let runs = ["run-a", "run-b"];
    let miles =
        [0, 1].map(|i| native(runs[i], "railway", "train-mi", d.miles[i], Some(runs[i])).part);
    let hours =
        [0, 1].map(|i| native(runs[i], "railway", "train-h", d.hours[i], Some(runs[i])).part);
    let published =
        [0, 1].map(|i| native(runs[i], "railway", "mph", d.published_mph[i], Some(runs[i])).claim);
    let result = reduce_ratio(&miles, &hours, &recipe).unwrap();
    eprintln!(
        "case 9 pooled {result:?} compared to {:?} and {:?}",
        ratio(d.arithmetic),
        ratio(d.time_harmonic)
    );
    assert_eq!(result, ratio(d.pooled));
    assert_ne!(result, ratio(d.arithmetic));
    assert_ne!(result, ratio(d.time_harmonic));
    assert_refusal(
        &reduce_ratio(&miles, &[], &recipe).unwrap_err(),
        151,
        ROW_INVALID_SUPPORT_OPERATION,
    );
    for (i, claim) in published.iter().enumerate() {
        claim.verify_id().unwrap();
        assert_eq!(claim.value(), &ClaimValue::Exact(d.published_mph[i]));
        assert_eq!(claim.unit(), UnitRef::from_digest(hash("mph")));
        assert!(matches!(claim.additivity(), Additivity::Intensive { .. }));
        assert_eq!(d.miles[i], d.hours[i] * d.published_mph[i]);
    }
}

fn certified(parts: &[Contribution], label: &str) -> DisjointnessWitness {
    DisjointnessWitness::Certified {
        witness: WitnessRef::from_digest(hash(label)),
        disjoint_claims: parts.iter().map(|p| p.claim).collect(),
        recipe: None,
    }
}

pub fn freight() {
    let d: Data = toml::from_str(INPUT).unwrap();
    let load = native("origin load", "CA", "tonnes", d.tonnes, Some(&d.shipment));
    let manifest = [load.part];
    let cargo = reduce_extensive(&manifest, &certified(&manifest, "one sealed shipment")).unwrap();
    assert_eq!(cargo.value, number(100));
    let work = [0, 1, 2].map(|i| {
        let leg = &d.countries[i];
        let value = d.km[i].checked_mul(d.tonnes).unwrap();
        assert_eq!(value, d.tonne_km[i]);
        native("leg workload", leg, "tonne-km", value, Some(leg)).part
    });
    let sum = reduce_extensive(
        &work,
        &certified(&work, "three disjoint runs on consecutive legs"),
    )
    .unwrap();
    assert_eq!(sum.value, number(d.total_workload));
    assert_eq!(d.reported_tonnes, [100; 3]);
    let mut changed = d;
    let sealed_id = load.claim.id();
    let desk = Some(cursor(1, 4));
    let actor = unlinked(&changed, desk);
    let public = unlinked(&changed, None);
    assert_ne!(actor, public);
    changed.shipment.push_str("-revision");
    let other = native(
        "origin load",
        "CA",
        "tonnes",
        changed.tonnes,
        Some(&changed.shipment),
    );
    assert_ne!(other.claim.id(), sealed_id);
    assert_eq!(actor, unlinked(&changed, desk));
    assert_eq!(public, unlinked(&changed, None));
    changed.reported_tonnes[1] += 1;
    assert_ne!(actor, unlinked(&changed, desk));
    assert_ne!(public, unlinked(&changed, None));
    eprintln!(
        "case 9 one sealed shipment, workload {:?}, three native totals retained in both projections",
        sum.value
    );
}

fn unlinked(d: &Data, recipient: Option<DeliveryCursor>) -> [Vec<u8>; 3] {
    let rows = [0, 1, 2].map(|i| Record {
        label: "reported freight",
        region: &d.countries[i],
        measure: "tonnes",
        value: d.reported_tonnes[i],
        object: None,
    });
    let ids = rows.map(Record::digest);
    let mut ev = FixtureEvidence::new();
    let cut_id = if let Some(desk) = recipient {
        delivered_cut(&mut ev, desk, &ids).unwrap()
    } else {
        let archive = twin().anchor();
        let availability = AvailabilityWitnessRef::from_digest(hash("published country returns"));
        ev.insert_availability_witness(
            availability,
            AvailabilityWitnessRecord {
                archive,
                released: Bounds::new(Bound::Closed(at(-2)), Bound::Closed(at(-1))).unwrap(),
                covered_inputs: ids.into(),
            },
        );
        let query = AsOf::new(
            archive,
            at(0),
            InformationCut::PublicHindcast {
                archive,
                availability,
            },
            None,
        );
        let key = cut(&mut ev, &query, LicenceLane::Open, None, &ids).unwrap();
        assert!(ev.resolved_cut(key).unwrap().reconstructed_first_known());
        key
    };
    let reports = rows.map(|r| r.issue(&mut ev, cut_id));
    let separate = reports.each_ref().map(|r| r.part.clone());
    let err =
        reduce_extensive(&separate, &DisjointnessWitness::Unproved { recipe: None }).unwrap_err();
    assert_refusal(&err, 151, ROW_INVALID_SUPPORT_OPERATION);
    assert_eq!(
        separate
            .iter()
            .map(|p| p.claim)
            .collect::<BTreeSet<_>>()
            .len(),
        3
    );
    let mut service = UseService::new_cached();
    [0, 1, 2].map(|i| {
        let r = &reports[i];
        assert_eq!(r.claim.value(), &ClaimValue::Exact(d.reported_tonnes[i]));
        assert_eq!(r.claim.scope().support(), &r.part.support);
        assert!(r.part.counted_key.is_none());
        let p = r.claim.provenance();
        assert_eq!(
            ev.read_set_members(p.used_inputs()).unwrap(),
            [ids[i]].into()
        );
        assert_eq!(
            ev.read_set_members(p.producer_access()).unwrap(),
            ids.into()
        );
        register(&mut ev, &r.claim, None);
        let view = View {
            cursor: recipient,
            ..View::standard()
        };
        let ask = Request::from_claim(&mut ev, &r.claim, view).at(0);
        let first = compare(&ev, &mut service, r.claim.id(), &ask).unwrap();
        assert_eq!(
            first,
            compare(&ev, &mut service, r.claim.id(), &ask).unwrap()
        );
        if recipient.is_some() {
            let projection = recipient::project(&r.claim, &ask, &ev).unwrap();
            assert_eq!(projection.body, r.claim.canonical());
            serde_json::to_vec(&projection).unwrap()
        } else {
            serde_json::to_vec(&(r.claim.canonical(), first)).unwrap()
        }
    })
}

pub fn receipt() {
    let d: Data = toml::from_str(INPUT).unwrap();
    let mut parts = d
        .ledgers
        .each_ref()
        .map(|ledger| native("interchange", ledger, "tonnes", d.tonnes, Some(&d.receipt)).part);
    assert_ne!(parts[0].claim, parts[1].claim);
    // Even an attestation separating report cells cannot supersede evidence
    // that both observations refer to one and the same physical receipt.
    let cells = certified(&parts, "distinct publication cells only");
    let err = reduce_extensive(&parts, &cells).unwrap_err();
    assert_refusal(&err, 152, ROW_DOUBLE_COUNT);
    for p in &mut parts {
        p.counted_key = None;
    }
    let err =
        reduce_extensive(&parts, &DisjointnessWitness::Unproved { recipe: None }).unwrap_err();
    assert_refusal(&err, 151, ROW_INVALID_SUPPORT_OPERATION);
}

pub fn units() {
    let d: Data = toml::from_str(INPUT).unwrap();
    let parts = d
        .countries
        .each_ref()
        .map(|country| native("tonnes by country", country, "tonnes", d.tonnes, None).part);
    let err = reduce_extensive(&parts, &DisjointnessWitness::InferredFromEqualUnits).unwrap_err();
    assert_refusal(&err, 151, ROW_INVALID_SUPPORT_OPERATION);
    // The same units *can* be summed with an actual witness over distinct loads.
    let distinct = d.countries.each_ref().map(|country| {
        native(
            "independent load",
            country,
            "tonnes",
            d.tonnes,
            Some(country),
        )
        .part
    });
    let legitimate = reduce_extensive(
        &distinct,
        &certified(&distinct, "three independent origin loads"),
    )
    .unwrap();
    assert_eq!(legitimate.value, number(300));
}
