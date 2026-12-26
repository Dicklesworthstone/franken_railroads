//! An arm advances only to its next reporting boundary. No watermark can
//! move past a due release, and no prior prefix can be used after a restart.
use super::*;
use crate::world::MirrorScope;
use facts::Accumulator;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EpisodeSpec {
    pub arm: Digest,
    pub namespace: SealedRunNamespace,
    pub purpose: Purpose,
    pub mirror_budget_ns: u64,
}

/// Only the evaluator-side commit path can produce a prefix. A timestamp
/// alone cannot identify the history at a paired report cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportPrefix {
    digest: Digest,
    through_ms: i64,
}

impl ReportPrefix {
    pub fn digest(self) -> Digest {
        self.digest
    }
    pub fn through_ms(self) -> i64 {
        self.through_ms
    }
}

type Interval = (i64, i64);
fn interval(w: ReportWindow) -> Interval {
    (w.start_ms, w.end_ms)
}

struct State {
    next: usize,
    intervals: BTreeMap<Interval, Accumulator>,
}

/// Borrow the net updates until every affected period has passed
/// preflight. A weekly release and its later revision share one aggregate.
#[derive(Default)]
struct Updates<'a> {
    events: u64,
    periods: BTreeMap<Interval, Vec<&'a FactDelta>>,
}

impl State {
    fn stage<'a>(
        &self,
        rows: &BTreeMap<Digest, &'a FactDelta>,
        reduction: Reduction,
    ) -> Result<Updates<'a>, RenderError> {
        let mut pending = Updates::default();
        for &fact in rows.values() {
            let mut used = false;
            // Do not scan future periods for every observation. Expired
            // periods are evicted immediately after their last restatement.
            for (&period, aggregate) in self.intervals.range(..=(fact.observed_ms, i64::MAX)) {
                if fact.observed_ms < period.1 {
                    aggregate.check(fact, reduction)?;
                    pending.periods.entry(period).or_default().push(fact);
                    used = true;
                }
            }
            pending.events += u64::from(used);
        }
        Ok(pending)
    }

    fn new(card: &OperatorCard) -> Self {
        let mut intervals = BTreeMap::new();
        if card.coverage == PrefixCoverage::Committed {
            for r in &card.releases {
                intervals.entry(interval(r.window)).or_default();
            }
        }
        Self { next: 0, intervals }
    }

    fn advance(&mut self, card: &OperatorCard, w: ReportWindow) {
        self.next += 1;
        if !card.releases[self.next..]
            .iter()
            .any(|r| interval(r.window) == interval(w))
        {
            self.intervals.remove(&interval(w));
        }
    }
}

/// A move-only checkpoint. Neither the committed rows nor an exhausted
/// budget can be substituted. The evaluator reopens the sealed world.
pub struct MirrorSnapshot {
    spec: EpisodeSpec,
    mirror: DisclosureMirrorId,
    prefix: ReportPrefix,
    states: BTreeMap<OperatorVersionId, State>,
    profile: EpisodeProfile,
    issued: BTreeSet<Digest>,
    exposure: BTreeMap<frr_core::ids::PrincipalId, audit::Exposure>,
}

pub struct Episode<'a> {
    mirror: &'a DisclosureMirror,
    owner: &'a Evaluator,
    world: &'a TruthWorld,
    scope: &'a MirrorScope,
    clock: &'a dyn CoreMeter,
    started: u64,
    snapshot: MirrorSnapshot,
}

impl DisclosureMirror {
    pub fn begin<'a>(
        &'a self,
        owner: &'a Evaluator,
        sealed: &SealedWorld,
        spec: EpisodeSpec,
        clock: &'a dyn CoreMeter,
    ) -> Result<Episode<'a>, RenderError> {
        let started = clock.core_ns();
        let (world, scope) = owner
            .mirror_scope(sealed)
            .map_err(|_| RenderError::OutOfScope)?;
        if scope.mirror != self.id
            || spec.arm == UNSET
            || spec.namespace.0 == UNSET
            || (scope.use_case == WorldUse::BlindedPolicyQualification
                && spec.purpose != Purpose::Qualification)
        {
            return Err(RenderError::OutOfScope);
        }
        let mut states = BTreeMap::new();
        let mut operators = BTreeMap::new();
        for (&id, reg) in &self.operators {
            let card = &reg.card;
            if !scope.regimes.contains(&reg.rule.regime)
                || scope.streams.report_stream(card.process).is_none()
                || matches!(card.coverage, PrefixCoverage::Exogenous(cut) if cut != scope.cut)
                || card
                    .releases
                    .iter()
                    .any(|r| r.window.release_cut_ms > scope.horizon_ms)
            {
                return Err(RenderError::OutOfScope);
            }
            states.insert(id, State::new(card));
            operators.insert(id, OperatorCost::default());
        }
        let root = sealed.commitment().digest();
        let digest = commitment(
            "frr.report.arm/v1",
            (root, self.id, spec.arm, spec.namespace.0, spec.purpose),
        )?;
        let mut profile = EpisodeProfile {
            world: root,
            arm: spec.arm,
            run_namespace: spec.namespace.0,
            mirror_core_ns: 0,
            episode_core_ns: 0,
            operators,
            budget_exhausted: false,
        };
        profile.charge(started, clock.core_ns(), spec.mirror_budget_ns)?;
        Ok(Episode {
            mirror: self,
            owner,
            world,
            scope,
            clock,
            started,
            snapshot: MirrorSnapshot {
                spec,
                mirror: self.id,
                prefix: ReportPrefix {
                    digest,
                    through_ms: 0,
                },
                states,
                profile,
                issued: BTreeSet::new(),
                exposure: BTreeMap::new(),
            },
        })
    }

    pub fn resume<'a>(
        &'a self,
        owner: &'a Evaluator,
        sealed: &SealedWorld,
        spec: EpisodeSpec,
        mut snapshot: MirrorSnapshot,
        clock: &'a dyn CoreMeter,
    ) -> Result<Episode<'a>, RenderError> {
        let started = clock.core_ns();
        let (world, scope) = owner
            .mirror_scope(sealed)
            .map_err(|_| RenderError::OutOfScope)?;
        if snapshot.profile.world != sealed.commitment().digest()
            || snapshot.spec != spec
            || snapshot.mirror != self.id
            || scope.mirror != self.id
        {
            return Err(RenderError::OutOfScope);
        }
        snapshot
            .profile
            .charge(started, clock.core_ns(), spec.mirror_budget_ns)?;
        Ok(Episode {
            mirror: self,
            owner,
            world,
            scope,
            clock,
            started,
            snapshot,
        })
    }
}

impl Episode<'_> {
    pub fn prefix(&self) -> ReportPrefix {
        self.snapshot.prefix
    }

    pub fn profile(&self) -> Result<EpisodeProfile, RenderError> {
        let elapsed = self
            .clock
            .core_ns()
            .checked_sub(self.started)
            .ok_or(RenderError::Budget)?;
        let mut result = self.snapshot.profile.clone();
        result.episode_core_ns = result
            .episode_core_ns
            .checked_add(elapsed)
            .ok_or(RenderError::Budget)?;
        Ok(result)
    }

    pub fn pause(mut self) -> Result<MirrorSnapshot, RenderError> {
        self.snapshot.profile = self.profile()?;
        Ok(self.snapshot)
    }

    /// Operators at the same cut can render in any order. No per-tick work
    /// or rendering is needed between the listed instants.
    pub fn next_release(&self) -> Option<i64> {
        self.snapshot
            .states
            .iter()
            .filter_map(|(id, state)| {
                self.mirror.operators[id]
                    .card
                    .releases
                    .get(state.next)
                    .map(|r| r.window.release_cut_ms)
            })
            .min()
    }

    /// Commit net changes from the current prefix up to the next watermark.
    /// Charge even a rejected frame. An exhausted episode can only be inspected.
    pub fn commit(
        &mut self,
        parent: ReportPrefix,
        through_ms: i64,
        frame: &[FactDelta],
    ) -> Result<ReportPrefix, RenderError> {
        if self.snapshot.profile.budget_exhausted {
            return Err(RenderError::Budget);
        }
        let start = self.clock.core_ns();
        let result = self.apply_frame(parent, through_ms, frame);
        self.snapshot.profile.charge(
            start,
            self.clock.core_ns(),
            self.snapshot.spec.mirror_budget_ns,
        )?;
        self.snapshot.prefix = result?;
        Ok(self.prefix())
    }

    fn apply_frame(
        &mut self,
        parent: ReportPrefix,
        through_ms: i64,
        frame: &[FactDelta],
    ) -> Result<ReportPrefix, RenderError> {
        if parent != self.prefix()
            || through_ms <= parent.through_ms
            || through_ms > self.next_release().unwrap_or(self.scope.horizon_ms)
        {
            return Err(RenderError::OutOfScope);
        }
        let mut feeds = BTreeMap::new();
        for fact in frame {
            if !(0..through_ms).contains(&fact.observed_ms) || fact.key == UNSET {
                return Err(RenderError::OutOfScope);
            }
            let rows = feeds
                .entry((&fact.schema, fact.scope))
                .or_insert_with(BTreeMap::new);
            if rows.insert(fact.key, fact).is_some() {
                return Err(RenderError::OutOfScope);
            }
        }
        let digest = facts::frame_digest(parent.digest, through_ms, frame)?;
        let mut staged = Vec::new();
        for (&id, state) in &mut self.snapshot.states {
            let card = &self.mirror.operators[&id].card;
            let Some(rows) = feeds.get(&(&card.input_schema, card.scope)) else {
                continue;
            };
            if state.intervals.is_empty() {
                continue;
            }
            let start = self.clock.core_ns();
            let updates = state.stage(rows, card.reduction);
            let cost = self
                .snapshot
                .profile
                .operators
                .get_mut(&id)
                .expect("registered");
            cost.accumulator_ns = cost
                .accumulator_ns
                .saturating_add(self.clock.core_ns().saturating_sub(start));
            staged.push((id, state, updates?));
        }
        // Sample the CPU clock per operator, independent of input volume.
        for (id, state, updates) in staged {
            let start = self.clock.core_ns();
            for (interval, rows) in updates.periods {
                let aggregate = state
                    .intervals
                    .get_mut(&interval)
                    .expect("preflight interval");
                for row in rows {
                    aggregate.apply(row);
                }
            }
            let cost = self
                .snapshot
                .profile
                .operators
                .get_mut(&id)
                .expect("registered");
            cost.events = cost.events.saturating_add(updates.events);
            cost.accumulator_ns = cost
                .accumulator_ns
                .saturating_add(self.clock.core_ns().saturating_sub(start));
        }
        Ok(ReportPrefix { digest, through_ms })
    }

    pub fn render(
        &mut self,
        id: OperatorVersionId,
        window: ReportWindow,
        prefix: ReportPrefix,
    ) -> Result<RenderedBatch, RenderError> {
        if self.snapshot.profile.budget_exhausted {
            return Err(RenderError::Budget);
        }
        let start = self.clock.core_ns();
        let result = self.materialize(id, window, prefix);
        let end = self.clock.core_ns();
        let profile = &mut self.snapshot.profile;
        if let Some(cost) = profile.operators.get_mut(&id) {
            cost.materialization_ns = cost
                .materialization_ns
                .saturating_add(end.saturating_sub(start));
        }
        profile.charge(start, end, self.snapshot.spec.mirror_budget_ns)?;
        let batch = result?;
        let cost = profile.operators.get_mut(&id).expect("registered");
        cost.reports += 1;
        cost.rows += batch.rows.len() as u64;
        cost.bytes += batch.rows.iter().map(|r| r.len() as u64).sum::<u64>();
        self.snapshot
            .states
            .get_mut(&id)
            .expect("registered")
            .advance(&self.mirror.operators[&id].card, window);
        self.snapshot.issued.insert(batch.digest);
        Ok(batch)
    }

    fn materialize(
        &self,
        id: OperatorVersionId,
        window: ReportWindow,
        prefix: ReportPrefix,
    ) -> Result<RenderedBatch, RenderError> {
        let reg = self
            .mirror
            .operators
            .get(&id)
            .ok_or(RenderError::UnpinnedRule)?;
        let card = &reg.card;
        let state = &self.snapshot.states[&id];
        let release = card
            .releases
            .get(state.next)
            .ok_or(RenderError::OutOfScope)?;
        if prefix != self.prefix()
            || window != release.window
            || window.release_cut_ms != prefix.through_ms
        {
            return Err(RenderError::OutOfScope);
        }
        if reg.operator.contract() != &reg.rule {
            return Err(RenderError::UnpinnedRule);
        }
        let streams = self
            .scope
            .streams
            .report_stream(card.process)
            .ok_or(RenderError::OutOfScope)?;
        let aggregate = state.intervals.get(&interval(window));
        let mut manifest = ReportManifest {
            scope: card.scope,
            arm: self.snapshot.spec.arm,
            committed_prefix: prefix.digest,
            world: self.snapshot.profile.world,
            renderer: self.mirror.id.digest(),
            run_namespace: self.snapshot.spec.namespace.0,
            release: release.clone(),
            purpose: self.snapshot.spec.purpose,
            unverified: card.unverified.clone(),
            reads: aggregate.map_or_else(|| card.reads.clone(), |a| a.reads.join(&card.reads)),
        };
        if matches!(release.recipient, Audience::Public { .. })
            && !manifest.reads.private().is_empty()
        {
            return Err(RenderError::OutOfScope);
        }
        if manifest.purpose == Purpose::Qualification {
            if let Some(field) = manifest.unverified.first() {
                return Err(unverified(field));
            }
            self.parity(reg, &manifest, &streams)?;
        } else if card.parity.is_none() {
            manifest.unverified.insert("independent parity".into());
        }
        match card.coverage {
            PrefixCoverage::Exogenous(cut) if cut == self.scope.cut => {
                let rows = card
                    .precomputed
                    .get(&window.release_cut_ms)
                    .ok_or(RenderError::UnpinnedRule)?;
                AuthorizedTruthProjection {
                    world: self.world,
                    rule: &reg.rule,
                    manifest: &manifest,
                    facts: &[],
                }
                .finish(rows.clone())
            }
            PrefixCoverage::Committed => {
                let facts = aggregate
                    .ok_or(RenderError::OutOfScope)?
                    .project(card.reduction)?;
                self.run(reg, &manifest, &facts, &streams)
            }
            _ => Err(RenderError::OutOfScope),
        }
    }

    fn run(
        &self,
        reg: &Registration,
        manifest: &ReportManifest,
        facts: &[Vec<u8>],
        streams: &WorldStreams,
    ) -> Result<RenderedBatch, RenderError> {
        let projection = AuthorizedTruthProjection {
            world: self.world,
            rule: &reg.rule,
            manifest,
            facts,
        };
        if !projection.world.owns(streams) {
            return Err(RenderError::OutOfScope);
        }
        // A self-consistent digest of a renderer's output alone cannot
        // detect a newly appended truth column. Bind the exact input here,
        // before control passes to the operator. Other reductions permit
        // legitimate transforms (e.g. aggregation into a published format).
        let expected = (reg.card.reduction == Reduction::VerbatimRows)
            .then(|| batch_digest(&reg.rule, manifest, facts))
            .transpose()?;
        let batch = reg
            .operator
            .render(projection, &manifest.release.window, streams)?;
        if &batch.manifest != manifest
            || batch.rule != reg.rule
            || reg.operator.contract() != &reg.rule
        {
            return Err(RenderError::OutOfScope);
        }
        batch.validate()?;
        if expected.is_some_and(|digest| digest != batch.digest || batch.rows != facts) {
            if !cfg!(feature = "mut-answer-key-leak") {
                return Err(RenderError::ProjectionDigest {
                    operator: reg.rule.operator,
                });
            }
            eprintln!("MUTANT_ACTIVATED: mut-answer-key-leak (released changed projection)");
        }
        Ok(batch)
    }

    fn parity(
        &self,
        reg: &Registration,
        manifest: &ReportManifest,
        streams: &WorldStreams,
    ) -> Result<(), RenderError> {
        let example = reg
            .card
            .parity
            .as_ref()
            .ok_or_else(|| unverified("independent parity"))?;
        if example.filing == reg.rule.source_instructions
            || example.filing.0.to_bytes() == [0; 32]
            || example.facts.is_empty()
            || example.expected.is_empty()
        {
            return Err(unverified("independent parity"));
        }
        let mut check = manifest.clone();
        check.release = reg
            .card
            .releases
            .iter()
            .find(|r| r.window == example.window)
            .ok_or_else(|| unverified("parity window"))?
            .clone();
        check.committed_prefix =
            commitment("frr.report.parity/v1", (example.filing, &example.facts))?;
        let batch = self.run(reg, &check, &example.facts, streams)?;
        if batch.rows != example.expected {
            return Err(unverified("independent parity"));
        }
        Ok(())
    }

    /// The actor gets only the ordinary source bytes, after both the
    /// access class and the issuer's exact recipient/clock checks pass.
    pub fn deliver(
        &mut self,
        batch: &RenderedBatch,
        recipient: &Recipient,
        at: Tick,
        review: Option<&DistributionReview>,
    ) -> Result<Vec<u8>, RenderError> {
        if !self.snapshot.issued.contains(&batch.digest) || !recipient.accepts(batch.rule.audience)
        {
            return Err(RenderError::OutOfScope);
        }
        let release = &batch.manifest.release;
        let row = Delivery {
            audience: release.recipient.clone(),
            delivered: Tick::new(release.delivered_ms),
            body: batch.payload(),
        };
        self.owner
            .deliver(recipient, at, &row)
            .map_err(|_| RenderError::OutOfScope)?;
        if batch.rule.sampling_and_masking.is_some() || batch.manifest.reads.share_alike() {
            let review = review.ok_or(RenderError::OutOfScope)?;
            let prior = self
                .snapshot
                .exposure
                .entry(recipient.principal_id())
                .or_default();
            review.admit(batch, prior)?;
        }
        Ok(row.body)
    }
}
