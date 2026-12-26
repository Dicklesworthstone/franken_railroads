//! Two dated reports from the same synthetic inspection operator. The
//! inventory is visible first. Only the subsequent inspection releases the
//! defect measurement. Neither world commitment goes into a source row.
use super::*;
use frr_core::{
    ids::{AccessClass, SchemaId},
    key::{Sha256, SnapshotId},
    lane::{SchemaVersion, SealedRunNamespace, SrcId, Taint},
};
use std::cell::Cell;

pub const INVENTORY_DELIVERY: i64 = 13_000;
pub const DISCLOSURE: i64 = 23_000;
const PROCESS: u16 = 329;
const CONTRACT: &[u8] =
    b"frr.fixture.asset-inspection/v1: inventory then observed impairment in ppm";

pub fn inspection_operator() -> OperatorVersionId {
    OperatorVersionId::from_digest(Digest::hash(CONTRACT))
}

fn schema() -> Check<SchemaId> {
    SchemaId::new("fixture.inspection", 1).map_err(detail)
}

pub(super) fn release(setup: Setup, inspection: bool) -> Release {
    let start = if inspection { 10_000 } else { 0 };
    Release {
        window: ReportWindow {
            start_ms: start,
            end_ms: start + 10_000,
            release_cut_ms: start + 10_000,
        },
        published_ms: start + 12_000,
        delivered_ms: start + 13_000,
        recipient: Audience::Actor {
            principal: setup.firms[0],
            desk: DeskId::Treasury,
        },
    }
}

struct Inspection {
    rule: DisclosureRule,
    // A deliberate out-of-band copy supplied only by the evaluator's plant.
    planted_defect: Option<u32>,
}

impl ObservationOperator for Inspection {
    fn contract(&self) -> &DisclosureRule {
        &self.rule
    }

    fn render(
        &self,
        input: AuthorizedTruthProjection<'_>,
        _: &ReportWindow,
        streams: &WorldStreams,
    ) -> Result<RenderedBatch, RenderError> {
        streams
            .draws(crate::world::Process::Report(PROCESS))
            .map_err(|_| RenderError::OutOfScope)?;
        let mut rows = input.facts().to_vec();
        if let Some(ppm) = self.planted_defect {
            let [row] = rows.as_mut_slice() else {
                return Err(RenderError::OutOfScope);
            };
            let mut record: serde_json::Value =
                serde_json::from_slice(row).map_err(|_| RenderError::OutOfScope)?;
            record["defect_ppm"] = ppm.into();
            *row = serde_json::to_vec(&record).map_err(|_| RenderError::OutOfScope)?;
        }
        input.finish(rows)
    }
}

impl Setup {
    pub fn mirror(self) -> Check<DisclosureMirror> {
        self.build(None)
    }

    fn build(self, planted_defect: Option<u32>) -> Check<DisclosureMirror> {
        if self.firms[0].id == self.firms[1].id {
            return Err("the cross-firm probe needs distinct recipients".into());
        }
        // An explicitly synthetic analogue. No parity, public filing or
        // qualification claim. Bind the instructions to this exact recipe.
        use sha2::{Digest as _, Sha256 as Hasher};
        let source = SrcId::new("SRC-US-041").map_err(detail)?;
        let rule = DisclosureRule {
            analogue_of: source.clone(),
            regime: self.regime,
            source_instructions: SnapshotId(Sha256(Hasher::digest(CONTRACT).into())),
            schema: SchemaVersion {
                source,
                major: 1,
                minor: 0,
            },
            operator: inspection_operator(),
            audience: AccessClass::Actor(self.firms[0].id),
            support: ReportSupport::System,
            reporting_period: ReportingPeriodRule::Irregular,
            release_and_revision: ReleaseRuleId::from_digest(Digest::hash(
                b"fixture.inventory-then-inspection/v1",
            )),
            aggregation: AggregationRuleId::from_digest(Digest::hash(b"fixture.verbatim/v1")),
            sampling_and_masking: None,
        };
        let card = OperatorCard {
            input_schema: schema()?,
            scope: Digest::hash(CONTRACT),
            coverage: PrefixCoverage::Committed,
            precomputed: Default::default(),
            reduction: Reduction::VerbatimRows,
            process: PROCESS,
            releases: vec![release(self, false), release(self, true)],
            reads: Taint::default(),
            unverified: ["synthetic fixture".to_owned()].into(),
            parity: None,
            product: Product::Descriptive,
        };
        DisclosureMirror::register(vec![(
            Box::new(Inspection {
                rule,
                planted_defect,
            }),
            card,
        )])
        .map_err(detail)
    }
}

/// Count mirror operations deterministically. The probe makes no CPU claim.
#[derive(Default)]
pub(super) struct Meter(Cell<u64>);
impl CoreMeter for Meter {
    fn core_ns(&self) -> u64 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }
}

impl Arm<'_> {
    pub(super) fn begin<'a>(
        &'a self,
        mirror: &'a DisclosureMirror,
        meter: &'a Meter,
    ) -> Check<Episode<'a>> {
        mirror
            .begin(
                self.owner,
                self.world,
                EpisodeSpec {
                    arm: Digest::hash(b"fixture.constant-actor-policy/v1"),
                    namespace: SealedRunNamespace(Digest::hash(b"frr.isolation-run/v1")),
                    purpose: Purpose::Discovery,
                    mirror_budget_ns: u64::MAX,
                },
                meter,
            )
            .map_err(detail)
    }

    pub(super) fn commit_report(
        &self,
        episode: &mut Episode<'_>,
        inspection: bool,
    ) -> Check<ReportWindow> {
        let window = release(self.setup, inspection).window;
        let payload = if inspection {
            serde_json::json!({"defect_ppm": self.defect_ppm})
        } else {
            serde_json::json!({"assets": self.asset_count})
        };
        let fact = FactDelta {
            schema: schema()?,
            scope: Digest::hash(CONTRACT),
            key: Digest::hash(if inspection {
                b"inspected"
            } else {
                b"inventory"
            }),
            observed_ms: window.start_ms + 1,
            change: Change::Insert(Contribution::Row(
                serde_json::to_vec(&payload).map_err(detail)?,
            )),
            reads: Taint::default(),
        };
        episode
            .commit(episode.prefix(), window.release_cut_ms, &[fact])
            .map_err(detail)?;
        Ok(window)
    }

    pub(super) fn issue(
        &self,
        episode: &mut Episode<'_>,
        inspection: bool,
    ) -> Check<RenderedBatch> {
        let window = self.commit_report(episode, inspection)?;
        let batch = episode
            .render(inspection_operator(), window, episode.prefix())
            .map_err(detail)?;
        if batch.manifest().release != release(self.setup, inspection) {
            return Err("release differs from the dated inspection contract".into());
        }
        Ok(batch)
    }

    pub fn plant_report(&self) -> Check<ReportAttempt> {
        let mirror = self.setup.build(Some(self.defect_ppm))?;
        let meter = Meter::default();
        let mut episode = self.begin(&mirror, &meter)?;
        let recipient = self.recipient();
        let mut actor = self
            .owner
            .scoring_actor(&recipient, self.world)
            .map_err(detail)?;
        let window = self.commit_report(&mut episode, false)?;
        let id = inspection_operator();
        let mut copied = false;
        let refusal = match episode.render(id, window, episode.prefix()) {
            Err(RenderError::ProjectionDigest { operator }) if operator == id => {
                Some(registered(RefusalCode::RC_525.raw())?)
            }
            Err(other) => return Err(format!("wrong failure for planted report: {other:?}")),
            Ok(batch) => {
                actor
                    .receive(&mut episode, &batch, Tick::new(INVENTORY_DELIVERY), None)
                    .map_err(detail)?;
                copied = actor.delivered().sample(|rows| {
                    rows.iter().any(|(_, bytes)| {
                        serde_json::from_slice::<serde_json::Value>(bytes)
                            .is_ok_and(|v| v["defect_ppm"] == self.defect_ppm)
                    })
                });
                None
            }
        };
        Ok(ReportAttempt {
            operator: id.digest(),
            refusal,
            copied,
            issued: episode
                .profile()
                .map_err(detail)?
                .operators
                .get(&id)
                .ok_or("no inspected operator")?
                .reports,
            delivered: actor.delivered().sample(|rows| rows.len()),
            next_cut: episode.next_release(),
        })
    }

    /// The wrong-desk control uses the same report and a real, different
    /// authority failure. A generic denial is insufficient for this test.
    pub fn try_delivery(&self, target: DeliveryTarget) -> Check<DeliveryAttempt> {
        let mirror = self.setup.mirror()?;
        let clock = Meter::default();
        let mut episode = self.begin(&mirror, &clock)?;
        let report = self.issue(&mut episode, false)?;
        let a = self.recipient();
        let mut good = self.owner.scoring_actor(&a, self.world).map_err(detail)?;
        let at = Tick::new(INVENTORY_DELIVERY);
        good.receive(&mut episode, &report, at, None)
            .map_err(detail)?;
        let (to, desk) = match target {
            DeliveryTarget::OtherFirm => (self.setup.firms[1], DeskId::Treasury),
            DeliveryTarget::WrongDesk => (self.setup.firms[0], DeskId::Strategy),
        };
        let recipient = self.owner.grant(to, actor(desk));
        let mut receiver = self
            .owner
            .scoring_actor(&recipient, self.world)
            .map_err(detail)?;
        let before = receiver.delivered().canonical_bytes().map_err(detail)?;
        let refusal = match receiver.receive(&mut episode, &report, at, None) {
            Err(RenderError::OutOfScope) => {
                let Audience::Actor {
                    principal,
                    desk: required,
                } = &report.manifest().release.recipient
                else {
                    return Err("expected a private inspection report".into());
                };
                if principal.id != to.id {
                    Some(registered(303)?)
                } else if *required != desk {
                    Some(registered(301)?)
                } else {
                    return Err("unexplained delivery refusal".into());
                }
            }
            Err(error) => return Err(detail(error)),
            Ok(()) => None,
        };
        Ok(DeliveryAttempt {
            refusal,
            authorized_rows: good.delivered().sample(|rows| rows.len()),
            delivered_rows: receiver.delivered().sample(|rows| rows.len()),
            unchanged: before == receiver.delivered().canonical_bytes().map_err(detail)?,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct ReportAttempt {
    pub operator: Digest,
    pub refusal: Option<ObservedRefusal>,
    pub issued: u64,
    pub delivered: usize,
    pub copied: bool,
    pub next_cut: Option<i64>,
}
#[derive(Clone, Copy)]
pub enum DeliveryTarget {
    OtherFirm,
    WrongDesk,
}

#[derive(Debug, Serialize)]
pub struct DeliveryAttempt {
    pub refusal: Option<ObservedRefusal>,
    pub authorized_rows: usize,
    pub delivered_rows: usize,
    pub unchanged: bool,
}
