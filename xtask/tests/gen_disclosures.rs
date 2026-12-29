//! BD-0083.1. Synthetic discovery reports cross Waybill's adapter-free
//! boundary. Source-specific release encoders and parity are BDX-0006.
include!("../../crates/frr-gen/tests/support/disclosure_world.rs");
include!("../../crates/frr-gen/tests/operators/fixture.rs");

#[path = "gen_disclosures/crossings.rs"]
mod crossings;
#[path = "gen_disclosures/decoder.rs"]
mod decoder;
#[path = "gen_disclosures/filings.rs"]
mod filings;
#[path = "gen_disclosures/origin.rs"]
mod origin;
#[path = "gen_disclosures/service.rs"]
mod service;
#[path = "gen_disclosures/trace.rs"]
mod trace;

use frr_core::{
    ids::{AccessClass, AnchorRef},
    lane::{LicenceLane, SchemaVersion, Taint},
    time::{CivilDate, witness::RecordStamp},
};
use frr_gen::disclosure::{operators::*, *};
use frr_src::{admission::*, check::*, custody::*, parse::Parser, release::Roster};
use frr_store::object::{BlobRef, BlobStore};
use rustix::time::{ClockId, clock_gettime};
use serde::Serialize;
use serde_json::{Value, json};

// Reuse the same sealed acquisition and fixture-only drift/extent inputs
// as BD-0065.2. These are not checks against a live source release.
include!("support/mirror_waybill.rs");

struct Clock;
impl CoreMeter for Clock {
    fn core_ns(&self) -> u64 {
        let now = clock_gettime(ClockId::ThreadCPUTime);
        now.tv_sec as u64 * 1_000_000_000 + now.tv_nsec as u64
    }
}

fn digest(value: impl Serialize) -> Digest {
    Digest::hash(&serde_json::to_vec(&value).unwrap())
}

struct Reading {
    batch: RenderedBatch,
    admission: AdmissionReceipt,
    interpretation: Interpretation,
    rows: Vec<Value>,
    facts: Vec<Value>,
    card: Digest,
}

impl Reading {
    fn bundle(&self) -> Value {
        json!({
            "rule": self.batch.rule(), "card": self.card, "manifest": self.batch.manifest(),
            "batch": self.batch.digest(), "decoder": self.interpretation.parser.0,
            "table": self.interpretation.canonical.0, "admission": self.admission.id().0,
            "rows": self.rows, "trace_digest": digest(&self.facts),
            "trace": self.batch.rule().sampling_and_masking.is_none().then_some(&self.facts)
        })
    }
}

fn acquisition(raw: &[u8], schema: SchemaVersion) -> Snapshot {
    // The snapshot carries the whole fixture envelope. The observations
    // retain their own reporting windows and vintage fields inside it.
    dated_acquisition(
        raw,
        schema,
        DataPeriod {
            from: CivilDate::new(2010, 1, 1).unwrap(),
            to: CivilDate::new(2026, 12, 1).unwrap(),
        },
    )
}

fn cuts(series: Series, frames: Vec<Vec<Value>>) -> Vec<Reading> {
    observations(series, frames, window(CUT).end_ms, None)
}

// Apply each arithmetic defect to the renderer's own answer at precisely
// the same committed prefix. Re-seal, deliver and decode the affected
// batch so a malformed header or stale digest cannot "kill" the defect.
struct Plant {
    rule: DisclosureRule,
    prefix: Digest,
    rows: Vec<Value>,
    fault: fn(&mut [Value]),
}

impl ObservationOperator for Plant {
    fn contract(&self) -> &DisclosureRule {
        &self.rule
    }
    fn render(
        &self,
        input: AuthorizedTruthProjection<'_>,
        _: &ReportWindow,
        _: &WorldStreams,
    ) -> Result<RenderedBatch, RenderError> {
        assert_eq!(input.committed_prefix(), self.prefix);
        let mut rows = self.rows.clone();
        (self.fault)(&mut rows);
        assert_ne!(rows, self.rows, "planted fault was not exercised");
        input.finish(
            rows.iter()
                .map(|r| {
                    let mut line = serde_json::to_vec(r).unwrap();
                    line.push(b'\n');
                    line
                })
                .collect(),
        )
    }
}

fn planted(series: Series, reference: &Reading, fault: fn(&mut [Value])) -> Reading {
    let plant = Plant {
        rule: reference.batch.rule().clone(),
        prefix: reference.batch.manifest().committed_prefix,
        rows: reference.rows.clone(),
        fault,
    };
    let result = observations(
        series,
        vec![reference.facts.clone()],
        window(CUT).end_ms,
        Some(plant),
    )
    .pop()
    .unwrap();
    assert_eq!(result.batch.manifest(), reference.batch.manifest());
    assert_ne!(
        result.interpretation.canonical,
        reference.interpretation.canonical
    );
    result
}

fn observations(
    series: Series,
    frames: Vec<Vec<Value>>,
    end_ms: i64,
    plant: Option<Plant>,
) -> Vec<Reading> {
    let first = end_ms + 100;
    let times: Vec<_> = (0..frames.len()).map(|i| first + i as i64 * 500).collect();
    let mut op = bind(series, &times);
    if first != CUT {
        // The Gauge trace has a thirty-hour visit. Use its full seven-day
        // period, never rescale the trace to fit the short card example.
        let mut releases = op.card().releases.clone();
        for r in &mut releases {
            r.window.end_ms = end_ms;
        }
        op = Forward::bind(
            series,
            Schedule {
                regime: op.contract().regime,
                scope: op.card().scope,
                audience: op.contract().audience,
                reads: Taint::default(),
                releases,
            },
        )
        .unwrap();
    }
    let rule = op.contract().clone();
    let card = op.card().clone();
    let decoder = decoder::registered(series, &rule);
    let mirror = match plant {
        None => Forward::register(vec![op]),
        Some(p) => DisclosureMirror::register(vec![(Box::new(p), card.clone())]),
    }
    .unwrap();
    let (owner, sealed) = if first == CUT {
        setup(&mirror)
    } else {
        let mut family = Mini::new(hazard(None));
        family.spec.horizon_ms = times.last().unwrap() + 10;
        draw_family(&mirror, family)
    };
    let spec = EpisodeSpec {
        mirror_budget_ns: 5_000_000_000,
        ..episode(Purpose::Discovery)
    };
    let expected = SyntheticOrigin {
        world: sealed.commitment().digest(),
        renderer: RendererVersion(mirror.id().digest()),
        run_namespace: spec.namespace,
    };
    let importer = SyntheticImport::new(expected, rule.schema.clone());
    let desk = owner.grant(person(1), actor());
    let mut e = mirror.begin(&owner, &sealed, spec, &Clock).unwrap();
    let mut reports = Vec::<Reading>::new();
    for (at, values) in times.into_iter().zip(frames) {
        let prev = reports.last().map_or(&[][..], |r| r.facts.as_slice());
        assert!(
            values.len() >= prev.len(),
            "use explicit corrections, never drop a fact"
        );
        let mut changes = Vec::new();
        for (i, mut event) in frame(&card, &values).into_iter().enumerate() {
            if let Some(old) = prev.get(i) {
                if *old == values[i] {
                    continue;
                }
                let Change::Insert(data) = event.change else {
                    panic!("fixture insertion")
                };
                event.change = Change::Correct(data);
            }
            changes.push(event);
        }
        let prefix = e.commit(e.prefix(), at, &changes).unwrap();
        let batch = e
            .render(
                rule.operator,
                ReportWindow {
                    end_ms,
                    ..window(at)
                },
                prefix,
            )
            .unwrap();
        batch.validate().unwrap();
        assert_eq!(batch.rule(), &rule);
        assert_eq!(batch.manifest().committed_prefix, prefix.digest());
        assert_eq!(batch.origin(), expected);
        assert!(
            batch
                .manifest()
                .unverified
                .iter()
                .any(|s| s.starts_with("OPEN-GEN-2"))
        );
        let delivery = e.deliver(&batch, &desk, Tick::new(at + 2), None);
        let bytes = match series {
            Series::Puws | Series::Tariffs => {
                // No distribution review here. Only the evaluator may
                // exercise the canonical decoder on these masked reports.
                assert_eq!(delivery, Err(RenderError::OutOfScope));
                batch.payload()
            }
            _ => delivery.unwrap(),
        };
        assert_eq!(bytes, batch.payload());
        let snap = acquisition(&bytes, rule.schema.clone());
        let table = decoder
            .parse(&snap, &Captured(bytes))
            .unwrap_or_else(|err| panic!("{series:?}: {err:?}"));
        assert!(table.verify());
        let binding = Interpretation {
            snapshot: snap.id(),
            parser: decoder.version(),
            schema: rule.schema.clone(),
            canonical: table.digest,
        };
        let (admission, interpretation) = importer
            .admit(&batch, &snap, &decoder, parts(&binding))
            .unwrap();
        assert_eq!(interpretation, binding);
        assert_eq!(admission.origin(), OriginBinding::Synthetic(expected));
        eligible(&admission, ReadTarget::Synthetic(spec.namespace)).unwrap();
        let rows = table.rows.iter().map(|row| row.value().clone()).collect();
        reports.push(Reading {
            batch,
            admission,
            interpretation,
            rows,
            facts: values,
            card: digest(&card),
        });
    }
    reports
}

fn read(series: Series, values: Vec<Value>) -> Reading {
    cuts(series, vec![values]).pop().unwrap()
}

fn known(series: Series) -> Reading {
    let reading = read(series, facts(series));
    let fixture = sample(series);
    assert_eq!(
        reading.rows.as_slice(),
        fixture["expected"].as_array().unwrap().as_slice(),
        "{series:?} disagrees with the hand-scored trace {}",
        fixture["basis"]
    );
    reading
}

// Include the actual committed cases for the separate parser rerun. The
// parent checks the case names independently of libtest's exit status.
fn record(name: &str, reports: &[Reading], predicate: Value, mutants: &[&str]) {
    assert!(!reports.is_empty());
    let bundle: Vec<_> = reports.iter().map(Reading::bundle).collect();
    let receipt = json!({
        "seed": d(22), "reports": bundle, "predicate": predicate, "mutants": mutants,
    });
    let row = json!({
        "case": name, "po": "PO-GEN-3", "denominator": reports.len(),
        "digest": digest(&receipt), "receipt": receipt
    });
    println!("\nBD00831 {row}");
}
