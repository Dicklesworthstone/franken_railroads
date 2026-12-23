//! Single-installation D1 renewal law. Quantile samples and accrued
//! exposure survive every observation and reporting boundary.
use super::*;
use frr_core::{
    ids::CardRef,
    key::{EntityKey, EntityKindRegistry},
    rng::{
        ColourTag, OrdinalLawId, ResolvedStream, StreamId, StreamMeaning, StreamRegistry,
        StreamSpec, UsageUnit,
    },
};

pub(crate) fn draw_key(
    prior: &CompiledPrior,
    query: &CardQuery,
    recurrence: u32,
) -> Result<DrawKey, CardRefusal> {
    let kind = EntityKindRegistry::built_in()
        .and_then(|k| k.kind(10))
        .map_err(|_| outside(ADDRESS))?;
    let entity =
        EntityKey::new_checked(kind, query.installation.get()).map_err(|_| outside(ADDRESS))?;
    Ok(DrawKey {
        world: query.world,
        stream: StreamId::new(0x5300_0000 | prior.card.id.0),
        entity,
        ordinal: u64::from(recurrence),
    })
}

/// Service actions supported by the default rows. A relay creates a new
/// installation. It cannot use repair to clear the predecessor's history.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Effect {
    Inspect,
    Repair,
    Grind100Um,
    Tamp,
}

impl Effect {
    pub fn reference(self, scope: WorkScopeRef) -> InterventionEffectRef {
        let mut out = b"frr.section-gang.effect.v1\0".to_vec();
        out.extend(scope.to_bytes());
        out.push(self as u8);
        InterventionEffectRef(ContentHash::hash(&out))
    }

    pub(crate) fn apply(self, cell: ConditionCellId) -> ConditionCellId {
        match self {
            Self::Inspect => cell,
            Self::Repair => ConditionCellId(0),
            Self::Grind100Um => ConditionCellId(cell.0.saturating_sub(100)),
            Self::Tamp => ConditionCellId(cell.0.div_ceil(2)),
        }
    }
}

#[derive(Debug)]
pub struct LoadedLaw<'a> {
    pub(crate) prior: &'a CompiledPrior,
    pub(crate) query: CardQuery,
    streams: StreamRegistry,
    receipt: LoadReceipt,
}

impl<'a> LoadedLaw<'a> {
    pub(crate) fn new(
        prior: &'a CompiledPrior,
        query: &CardQuery,
        receipt: LoadReceipt,
    ) -> Result<Self, CardRefusal> {
        let key = draw_key(prior, query, 0)?;
        let kinds = EntityKindRegistry::built_in().map_err(|_| outside(ADDRESS))?;
        let ordinal = OrdinalLawId::new(1);
        let stream = ResolvedStream::from_spec(
            StreamSpec {
                id: key.stream,
                meaning: "Section Gang installed material threshold",
                keyed_by: key.entity.kind(),
                exogenous: true,
                unit: UsageUnit::ConditionDamage,
                card: CardRef::from_digest(prior.card.version),
                colour: ColourTag::Unrated,
                beyond_card: false,
            },
            StreamMeaning {
                draws: "life exposure per installation and realized recurrence".into(),
                consumer: "frr-degrade::LoadedLaw".into(),
            },
            ordinal,
            Some(prior.thresholds.content()),
        )
        .map_err(|_| outside(ADDRESS))?;
        stream
            .check_quantiles(&prior.thresholds)
            .map_err(|_| outside(DAMAGE))?;
        let streams = StreamRegistry::new(
            kinds,
            [(
                ordinal,
                "zero at installation, one increment per crossing".into(),
            )],
            [stream],
        )
        .map_err(|_| outside(ADDRESS))?;
        Ok(Self {
            prior,
            query: query.clone(),
            streams,
            receipt,
        })
    }

    pub fn receipt(&self) -> LoadReceipt {
        self.receipt
    }
    pub fn card(&self) -> &DegradationCard {
        &self.prior.card
    }
    pub fn family(&self) -> Family {
        self.prior.source.family
    }
    pub fn mechanism(&self) -> MechanismId {
        MechanismId(self.prior.card.id.0)
    }

    pub fn address(&self, recurrence: u32) -> Result<DrawKey, CardRefusal> {
        draw_key(self.prior, &self.query, recurrence)
    }

    fn sample(&self, recurrence: u32, draw: DrawKey) -> Result<LatentThreshold, CardRefusal> {
        if self.address(recurrence)? != draw {
            return Err(outside(ADDRESS));
        }
        let u = self.streams.draw_u32(&draw).map_err(|_| outside(ADDRESS))?;
        let threshold = self
            .prior
            .thresholds
            .sample(u)
            .map_err(|_| outside(DAMAGE))?;
        Ok(LatentThreshold {
            mechanism: self.mechanism(),
            installation: self.query.installation,
            recurrence,
            draw,
            threshold: i128::from(threshold),
            accrued: 0,
        })
    }

    pub fn initial(
        &self,
        at: EventKey,
        cell: ConditionCellId,
    ) -> Result<ConditionState, CardRefusal> {
        self.validate_cell(cell)?;
        Ok(ConditionState {
            cells: vec![(self.query.installation, cell)],
            thresholds: vec![self.sample(0, self.address(0)?)?],
            as_of: at,
        })
    }

    pub(crate) fn validate_cell(&self, cell: ConditionCellId) -> Result<(), CardRefusal> {
        if self.family() != Family::WearAndRcf && cell.0 > 3 {
            return Err(outside(CONDITION));
        }
        Ok(())
    }

    fn validate(
        &self,
        state: &ConditionState,
    ) -> Result<(ConditionCellId, LatentThreshold), CardRefusal> {
        let ([(id, cell)], [clock]) = (&state.cells[..], &state.thresholds[..]) else {
            return Err(outside(CONDITION));
        };
        if *id != self.query.installation
            || clock.installation != *id
            || clock.mechanism != self.mechanism()
        {
            return Err(outside(OBJECT));
        }
        self.validate_cell(*cell)?;
        if clock.draw != self.address(clock.recurrence)? {
            return Err(outside(ADDRESS));
        }
        if !(self.prior.life_floor()..2 * self.prior.life_floor()).contains(&clock.threshold)
            || !(0..clock.threshold).contains(&clock.accrued)
        {
            return Err(outside(DAMAGE));
        }
        Ok((*cell, *clock))
    }

    /// A binding digest for a typed checkpoint held by the owning world.
    pub fn checkpoint(&self, state: &ConditionState) -> Result<ContentHash, CardRefusal> {
        self.validate(state)?;
        let mut out = b"frr.condition.checkpoint.v1\0".to_vec();
        out.extend(self.card().version.to_bytes());
        out.extend(self.query.asset.to_bytes());
        out.extend(self.query.scope.to_bytes());
        out.push(self.query.timing as u8);
        out.push(self.query.history as u8);
        out.extend(state.canonical_bytes());
        Ok(ContentHash::hash(&out))
    }

    /// The pin is supplied by the checkpoint, independently of the decoded
    /// state. In particular a restore never consults the random stream.
    pub fn restore(
        &self,
        snapshot: ConditionState,
        pin: ContentHash,
    ) -> Result<ConditionState, CardRefusal> {
        if self.checkpoint(&snapshot)? != pin {
            return Err(CardRefusal::Unadmitted(pin));
        }
        Ok(snapshot)
    }

    /// Bind actual passage mass and axle axes, leaving the caller to supply
    /// only the independent measurements. No inference from mass-distance.
    pub fn passage(
        &self,
        from: EventKey,
        projection: &Projection,
        other: &[(DriverAxis, i128)],
    ) -> Result<ExposureSlice, CardRefusal> {
        if projection.asset != self.query.asset
            || projection.installation != self.query.installation
        {
            return Err(outside(OBJECT));
        }
        if self.query.timing != Timing::AtomicAtEnd || projection.at <= from {
            return Err(outside(TIME));
        }
        let mut values = other.to_vec();
        let mut measured = false;
        for &driver in &self.card().drivers {
            let amount = match driver.quantity {
                AXLES => i128::from(projection.axles),
                PASSED_KG => projection.passed_kg,
                _ => continue,
            };
            values.push((driver, amount));
            measured = true;
        }
        if !measured {
            return Err(outside(OBJECT));
        }
        Ok(ExposureSlice {
            installation: projection.installation,
            from,
            to: projection.at,
            axes: self.prior.checked_axes(&values)?,
        })
    }

    pub(crate) fn increment(
        &self,
        axes: &[(QuantityId, i128)],
        elapsed: i64,
    ) -> Result<i128, CardRefusal> {
        let increment = self.prior.damage(axes)?;
        for &(axis, n) in axes {
            match axis {
                ELAPSED_MS if n != i128::from(elapsed) => return Err(outside(ELAPSED_MS)),
                ENGINE_MS | WET_MS if n > i128::from(elapsed) => return Err(outside(axis)),
                _ => {}
            }
        }
        Ok(increment)
    }

    fn checked_step(
        &self,
        prior: &ConditionState,
        exposure: &ExposureSlice,
    ) -> Result<(ConditionCellId, LatentThreshold, i128, i64), CardRefusal> {
        let (cell, clock) = self.validate(prior)?;
        if exposure.installation != clock.installation {
            return Err(outside(OBJECT));
        }
        if exposure.from != prior.as_of || exposure.to <= exposure.from {
            return Err(outside(TIME));
        }
        let elapsed = exposure
            .to
            .t
            .get()
            .checked_sub(exposure.from.t.get())
            .ok_or_else(|| outside(TIME))?;
        let increment = self.increment(&exposure.axes, elapsed)?;
        if self.query.timing == Timing::Uniform && elapsed == 0 && increment != 0 {
            return Err(outside(TIME));
        }
        Ok((cell, clock, increment, elapsed))
    }

    /// Reserve addresses only. There can be at most two crossings since an
    /// increment is strictly below twice the smallest life. Unused addresses
    /// never cause draws or consume ordinals.
    pub fn successors(&self, state: &ConditionState) -> Result<DrawKeys, CardRefusal> {
        let (_, clock) = self.validate(state)?;
        let keys = [1, 2]
            .into_iter()
            .filter_map(|offset| clock.recurrence.checked_add(offset))
            .map(|n| self.address(n))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(DrawKeys { keys })
    }
}

impl LoadedLaw<'_> {
    pub(crate) fn effect(&self, category: MowCategory) -> Result<Effect, CardRefusal> {
        if category == MowCategory::Inspection {
            return Ok(Effect::Inspect);
        }
        match self.family() {
            Family::TrackGeometry if category == MowCategory::Surfacing => Ok(Effect::Tamp),
            Family::WearAndRcf if category == MowCategory::Rail => Ok(Effect::Grind100Um),
            Family::TrackGeometry | Family::WearAndRcf => Err(outside(HISTORY)),
            _ if category == MowCategory::from(self.query.kind) => Ok(Effect::Repair),
            _ => Err(outside(HISTORY)),
        }
    }

    /// One declared surface epoch applies growth, then removal. A change of
    /// this physical ordering requires two epochs. Administrative cuts may
    /// split the additive dose but may not reorder these two increments.
    pub(crate) fn surface(
        &self,
        cell: ConditionCellId,
        axes: &[(QuantityId, i128)],
    ) -> Result<(ConditionCellId, Option<Outcome>), CardRefusal> {
        if self.family() != Family::WearAndRcf {
            return Ok((cell, None));
        }
        let growth_um = u32::try_from(amount(axes, GROWTH_UM)?).map_err(|_| outside(GROWTH_UM))?;
        let removed_um =
            u32::try_from(amount(axes, REMOVAL_UM)?).map_err(|_| outside(REMOVAL_UM))?;
        let depth = cell
            .0
            .checked_add(growth_um)
            .ok_or_else(|| outside(CONDITION))?;
        let event = (growth_um != 0 || removed_um != 0).then_some(Outcome::Surface {
            growth_um,
            removed_um,
        });
        Ok((ConditionCellId(depth.saturating_sub(removed_um)), event))
    }

    pub(crate) fn after_crossing(&self, cell: ConditionCellId) -> ConditionCellId {
        if self.family() == Family::WearAndRcf {
            // Review on axle count cannot itself change measured crack depth.
            cell
        } else {
            ConditionCellId((cell.0 + 1).min(3))
        }
    }

    fn crossing_tick(
        &self,
        exposure: &ExposureSlice,
        elapsed: i64,
        consumed: i128,
        increment: i128,
    ) -> Result<Tick, CardRefusal> {
        if self.query.timing == Timing::AtomicAtEnd {
            return Ok(exposure.to.t);
        }
        // First millisecond at or beyond the crossing. Round only this
        // timestamp. The next clock receives every remaining damage unit.
        let scaled = consumed
            .checked_mul(i128::from(elapsed))
            .ok_or_else(|| outside(TIME))?;
        let dt = scaled / increment + i128::from(scaled % increment != 0);
        let tick = i128::from(exposure.from.t.get()) + dt;
        i64::try_from(tick)
            .map(Tick::new)
            .map_err(|_| outside(TIME))
    }
}

impl DegradationLaw for LoadedLaw<'_> {
    fn advance<W: InterventionView>(
        &self,
        prior: &ConditionState,
        exposure: &ExposureSlice,
        work: &[W],
        draws: &DrawKeys,
    ) -> Result<ConditionStep, CardRefusal> {
        let (mut cell, mut clock, increment, elapsed) = self.checked_step(prior, exposure)?;
        if !draws.keys.is_empty() && !self.successors(prior)?.keys.starts_with(&draws.keys) {
            return Err(outside(ADDRESS));
        }
        let installation = clock.installation;
        let finding = |at, cause| FindingRef {
            installation,
            mechanism: self.mechanism(),
            at,
            cause,
            card: self.card().version,
            evidence: self.card().evidence,
        };
        let mut findings = Vec::new();
        let mut next = draws.keys.iter();
        let mut left = increment;
        while left >= clock.threshold - clock.accrued {
            left -= clock.threshold - clock.accrued;
            let at = self.crossing_tick(exposure, elapsed, increment - left, increment)?;
            findings.push(finding(
                at,
                Outcome::Crossing {
                    recurrence: clock.recurrence,
                    draw: clock.draw,
                },
            ));
            cell = self.after_crossing(cell);
            let recurrence = clock
                .recurrence
                .checked_add(1)
                .ok_or_else(|| outside(ADDRESS))?;
            clock = self.sample(recurrence, *next.next().ok_or_else(|| outside(ADDRESS))?)?;
        }
        clock.accrued += left;
        let (active, surface) = self.surface(cell, &exposure.axes)?;
        cell = active;
        if let Some(event) = surface {
            findings.push(finding(exposure.to.t, event));
        }

        // Work is an ordered, consequential boundary. An ambiguous batch,
        // work on another item or an interior effect must be split first.
        if work.len() > 1 {
            return Err(outside(HISTORY));
        }
        if let Some(item) = work.first() {
            if item.at() != exposure.to {
                return Err(outside(TIME));
            }
            if item.asset() != self.query.asset || item.installation() != Some(installation) {
                return Err(outside(OBJECT));
            }
            let effect = self.effect(item.category())?;
            if item.effect() != effect.reference(self.query.scope) {
                return Err(outside(HISTORY));
            }
            cell = effect.apply(cell);
            if effect != Effect::Inspect {
                findings.push(finding(
                    exposure.to.t,
                    Outcome::Work {
                        work: item.work(),
                        effect: item.effect(),
                    },
                ));
            }
        }
        Ok(ConditionStep {
            next: ConditionState {
                cells: vec![(installation, cell)],
                thresholds: vec![clock],
                as_of: exposure.to,
            },
            findings,
            hazards: vec![(self.mechanism(), increment)],
        })
    }

    fn kernel(
        &self,
        grid: &ConditionGrid,
        scenario: &DriverScenario,
        action: &ActionSpec,
    ) -> Result<TransitionKernel, CardRefusal> {
        self.compile_kernel(grid, scenario, action)
    }

    /// Report the probability of at least one crossing conditional on
    /// survival to the accrued dose. Never condition on the hidden draw.
    fn risk(
        &self,
        state: &ConditionState,
        exposure: &ExposureSlice,
    ) -> Result<RiskRates, CardRefusal> {
        let (_, clock, increment, _) = self.checked_step(state, exposure)?;
        let prior = self.words_through(clock.accrued)?;
        let after = self.words_through(clock.accrued + increment)?;
        let remaining = WORDS - prior;
        if remaining == 0 {
            return Err(outside(DAMAGE));
        }
        let ppb = i128::from(after - prior) * 1_000_000_000 / i128::from(remaining);
        Ok(RiskRates {
            per_mechanism: vec![(self.mechanism(), ppb)],
            unit: PPB,
        })
    }
}
