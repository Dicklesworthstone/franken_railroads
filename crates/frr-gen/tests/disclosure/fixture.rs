// An ordinary source row in, an ordinary source row out. The Shortline
// generator and timetable, evaluator, accumulators and parser inputs are real.
include!("../support/disclosure_world.rs");

use frr_core::{
    ids::{AccessClass, SchemaId},
    key::{Sha256, SnapshotId},
    lane::{SchemaVersion, SealedRunNamespace, SrcId, Taint},
};
use frr_gen::disclosure::*;
use std::collections::{BTreeMap, BTreeSet};

struct Terminal(DisclosureRule, u16);

impl ObservationOperator for Terminal {
    fn contract(&self) -> &DisclosureRule {
        &self.0
    }

    fn render(
        &self,
        input: AuthorizedTruthProjection<'_>,
        window: &ReportWindow,
        streams: &WorldStreams,
    ) -> Result<RenderedBatch, RenderError> {
        assert!(window.end_ms <= window.release_cut_ms);
        assert_eq!(streams.streams.len(), 1);
        streams
            .draws(Process::Report(self.1))
            .expect("registered process");
        assert!(streams.draws(Process::Demand).is_err());
        assert!(streams.draws(Process::Holdout).is_err());
        let rows = input.facts().to_vec();
        input.finish(rows)
    }
}

fn operator(n: u8) -> OperatorVersionId {
    OperatorVersionId::from_digest(d(n))
}
fn window(cut: i64) -> ReportWindow {
    ReportWindow {
        start_ms: 0,
        end_ms: 10,
        release_cut_ms: cut,
    }
}
fn schema() -> SchemaId {
    SchemaId::new("terminal.dwell", 1).unwrap()
}

fn recipe(n: u8, cut: i64) -> (DisclosureRule, OperatorCard) {
    let source = SrcId::new("SRC-US-041").unwrap();
    let principal = person(1);
    let rule = DisclosureRule {
        analogue_of: source.clone(),
        regime: RegimeVersionId::from_digest(d(7)),
        source_instructions: SnapshotId(Sha256([33; 32])),
        schema: SchemaVersion {
            source,
            major: 1,
            minor: 0,
        },
        operator: operator(n),
        audience: AccessClass::Actor(principal.id),
        support: ReportSupport::NamedTerminal,
        reporting_period: ReportingPeriodRule::Irregular,
        release_and_revision: ReleaseRuleId::from_digest(d(34)),
        aggregation: AggregationRuleId::from_digest(d(35)),
        sampling_and_masking: None,
    };
    let card = OperatorCard {
        input_schema: schema(),
        scope: d(40),
        process: n.into(),
        coverage: PrefixCoverage::Committed,
        precomputed: BTreeMap::new(),
        reduction: Reduction::LatestRows,
        releases: vec![Release {
            window: window(cut),
            published_ms: cut + 2,
            delivered_ms: cut + 3,
            recipient: Audience::Actor {
                principal,
                desk: DeskId::Treasury,
            },
        }],
        reads: Taint::default(),
        unverified: BTreeSet::new(),
        parity: Some(ParityExample {
            filing: SnapshotId(Sha256([39; 32])),
            window: window(cut),
            facts: vec![b"B,14\n".to_vec()],
            expected: vec![b"B,14\n".to_vec()],
        }),
        product: Product::Descriptive,
    };
    (rule, card)
}

fn register(entries: Vec<(DisclosureRule, OperatorCard)>) -> Result<DisclosureMirror, RenderError> {
    DisclosureMirror::register(
        entries
            .into_iter()
            .map(|(rule, card)| {
                let op: Box<dyn ObservationOperator> = Box::new(Terminal(rule, card.process));
                (op, card)
            })
            .collect(),
    )
}

fn draw(mirror: &DisclosureMirror) -> (Evaluator, SealedWorld) {
    let mut store = Evaluator::default();
    let mut family = Mini::new(hazard(None));
    family.spec.disclosure = mirror.id();
    let context = DrawContext {
        records: vec![],
        reports: mirror.report_processes(),
    };
    let sealed = family.draw_at(&mut store, &context);
    let actual = family.streams();
    for report in context.reports {
        actual.draws(Process::Report(report)).unwrap();
    }
    (store, sealed)
}

fn episode_spec(arm: u8) -> EpisodeSpec {
    EpisodeSpec {
        arm: d(arm),
        namespace: SealedRunNamespace(d(44)),
        purpose: Purpose::Qualification,
        mirror_budget_ns: 30_000_000_000,
    }
}

fn row(key: u8, bytes: &[u8]) -> FactDelta {
    FactDelta {
        schema: schema(),
        scope: d(40),
        key: d(key),
        observed_ms: 3,
        change: Change::Insert(Contribution::Row(bytes.to_vec())),
        reads: Taint::default(),
    }
}
