//! Separation on a single shared unit. All input belongs to one view and
//! one causal cut. Reservations protect their full uncertainty intervals.
use super::*;
use frr_core::{Blake3, timing::TrainClassId};
use frr_mow::MovementClassSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeparationShortfall {
    MissingPosition(EntityKey),
    BadInterval(EntityKey),
    UnsupportedStop,
    UnsupportedBasis,
    UnknownVisibility,
    LimitedVision,
    Occupied(EntityKey),
    Fouling,
    NoContactRight,
    StopInForce,
}
impl SeparationShortfall {
    pub fn serializes(self) -> bool {
        matches!(
            self,
            Self::MissingPosition(_)
                | Self::UnsupportedStop
                | Self::UnsupportedBasis
                | Self::UnknownVisibility
        )
    }
}

/// A scenario-supplied conservative deceleration, including grade and
/// adhesion effects, and an additional distance allowance for model error.
/// Each component rounds outwards. A stopping *time* never becomes metres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StopPlan {
    pub row: TimingRow,
    pub max_mm_s: u32,
    pub min_decel_mm_s2: u32,
    pub reaction_ms: u32,
    pub error_mm: u64,
    pub classes: MovementClassSet,
    pub basis: SeparationBasis,
}
impl StopPlan {
    pub fn envelope(self) -> Result<StoppingEnvelope, SeparationShortfall> {
        use SeparationShortfall::UnsupportedStop;
        let v = u128::from(self.max_mm_s);
        let a = u128::from(self.min_decel_mm_s2);
        if a == 0 || v == 0 || self.classes.0 == 0 {
            return Err(UnsupportedStop);
        }
        let reaction = u128::from(self.reaction_ms);
        let time = self.row.stopping_time().map_err(|_| UnsupportedStop)?;
        if reaction + (v * 1000).div_ceil(a)
            > u128::try_from(time.get()).map_err(|_| UnsupportedStop)?
        {
            return Err(UnsupportedStop);
        }
        let distance =
            (v * reaction).div_ceil(1000) + (v * v).div_ceil(2 * a) + u128::from(self.error_mm);
        Ok(StoppingEnvelope {
            max_mm_s: self.max_mm_s,
            stop_mm: u64::try_from(distance).map_err(|_| UnsupportedStop)?,
            bound: self.row.identity(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbstractionSupport {
    pub card: CardDigest,
    pub support: Blake3,
    pub class: TrainClassId,
    pub segment: SegId,
    pub max_mm_s: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SharedTrack {
    pub(super) sight: VisibilityBasis,
    pub(super) limits: Vec<FoulingLimit>,
    pub(super) positions: BTreeMap<EntityKey, OccupiedInterval>,
    pub(super) plans: BTreeMap<TrainKey, StopPlan>,
    pub(super) contact: BTreeMap<TrainKey, CouplingAuthorization>,
    pub(super) abstractions: BTreeMap<CardDigest, AbstractionSupport>,
    pub(super) halted: BTreeSet<TrainKey>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrantCandidate {
    pub train: TrainKey,
    pub grant: GrantId,
    pub unit: UnitId,
    pub direction: Direction,
    pub class: MovementClassSet,
    pub length_mm: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeparationCheck {
    pub candidate: GrantCandidate,
    pub at: EventKey,
    pub(super) witness: Option<SeparationWitness>,
    pub(super) cap: Option<u32>,
}
impl SeparationCheck {
    pub fn witness(&self) -> Option<&SeparationWitness> {
        self.witness.as_ref()
    }
    pub fn speed_cap(&self) -> Option<u32> {
        self.cap
    }
    pub fn basis(&self) -> SeparationBasis {
        self.witness
            .as_ref()
            .map_or(SeparationBasis::Serialized, |w| w.basis)
    }
}

impl VisibilityBasis {
    pub fn restricted(range_mm: u64, source: EventKey) -> Self {
        Self::RangeOfVision {
            range_mm,
            fraction_milli: 500,
            source,
        }
    }
    fn check(self, stop: u64, at: EventKey) -> Result<(), SeparationShortfall> {
        let (range, fraction) = match self {
            Self::RangeOfVision {
                range_mm,
                fraction_milli,
                source,
            } if source <= at && (1..=1000).contains(&fraction_milli) => (range_mm, fraction_milli),
            Self::Declared { range_mm, card } if card != Blake3::from_bytes([0; 32]) => {
                (range_mm, 1000)
            }
            _ => return Err(SeparationShortfall::UnknownVisibility),
        };
        if u128::from(stop) * 1000 > u128::from(range) * u128::from(fraction) {
            return Err(SeparationShortfall::LimitedVision);
        }
        Ok(())
    }
}

impl OccupiedInterval {
    pub(super) fn valid(self, unit: &AuthorityUnit, at: EventKey) -> bool {
        self.unit == unit.id
            && self.from_mm < self.to_mm
            && self.to_mm <= unit.length_mm
            && self.as_of <= at
    }

    /// The interval is already widened. Touching has zero clearance,
    /// distinct from actual overlap, which even coupling cannot authorize.
    fn gap(self, other: Self, direction: Direction) -> Result<Option<u64>, SeparationShortfall> {
        if self.to_mm > other.from_mm && self.from_mm < other.to_mm {
            return Err(SeparationShortfall::Occupied(other.holder));
        }
        Ok(match direction {
            Direction::Forward => other.from_mm.checked_sub(self.to_mm),
            Direction::Reverse => self.from_mm.checked_sub(other.to_mm),
        })
    }
    fn fouls(self, limit: FoulingLimit, direction: Direction, stop: u64) -> bool {
        let x = limit.at_mm;
        match direction {
            Direction::Forward => x >= self.from_mm && x <= self.to_mm.saturating_add(stop),
            Direction::Reverse => x <= self.to_mm && x >= self.from_mm.saturating_sub(stop),
        }
    }
}

impl SharedTrack {
    pub fn standing(&self) -> impl Iterator<Item = OccupiedInterval> + '_ {
        self.positions
            .values()
            .filter(|p| p.holder.kind().code() == 5)
            .copied()
    }
    pub fn position(&self, holder: EntityKey) -> Option<OccupiedInterval> {
        self.positions.get(&holder).copied()
    }
    pub fn halted(&self, train: TrainKey) -> bool {
        self.halted.contains(&train)
    }
    pub fn visibility(&self) -> VisibilityBasis {
        self.sight
    }

    fn envelope(
        &self,
        unit: &AuthorityUnit,
        mover: GrantCandidate,
    ) -> Result<(StoppingEnvelope, SeparationBasis), SeparationShortfall> {
        use SeparationShortfall::*;
        let plan = self.plans.get(&mover.train).ok_or(UnsupportedStop)?;
        let env = plan.envelope()?;
        let key = env.bound.0;
        if key.seg != unit.timing_segment
            || mover.class.0 == 0
            || (mover.class.0 & plan.classes.0) != mover.class.0
        {
            return Err(UnsupportedStop);
        }
        match plan.basis {
            SeparationBasis::Intervals => {}
            SeparationBasis::AdmittedAbstraction { card, support } => {
                let row = self.abstractions.get(&card).ok_or(UnsupportedBasis)?;
                if row.support != support
                    || row.class != key.class
                    || row.segment != key.seg
                    || env.max_mm_s > row.max_mm_s
                {
                    return Err(UnsupportedBasis);
                }
            }
            SeparationBasis::Serialized => return Err(UnsupportedBasis),
        }
        Ok((env, plan.basis))
    }

    fn interval(
        &self,
        unit: &AuthorityUnit,
        g: GrantCandidate,
        at: EventKey,
    ) -> Result<OccupiedInterval, SeparationShortfall> {
        let id = g.train.key();
        let pos = self
            .position(id)
            .ok_or(SeparationShortfall::MissingPosition(id))?;
        if !pos.valid(unit, at) || pos.to_mm - pos.from_mm < g.length_mm.min(unit.length_mm) {
            return Err(SeparationShortfall::BadInterval(id));
        }
        Ok(pos)
    }

    /// The candidate and the *other* issued grants come from the ledger.
    /// Never take a list of obstructions from the moving train.
    pub fn check(
        &self,
        unit: &AuthorityUnit,
        at: EventKey,
        mover: GrantCandidate,
        others: &[GrantCandidate],
    ) -> Result<SeparationCheck, SeparationShortfall> {
        use SeparationShortfall::*;
        let train = mover.train;
        if self.halted(train) {
            return Err(StopInForce);
        }
        if mover.unit != unit.id || others.iter().any(|h| h.unit != unit.id || h.train == train) {
            return Err(UnsupportedBasis);
        }
        let mut holders = self
            .positions
            .values()
            .filter(|p| p.holder.kind().code() == 5)
            .copied()
            .collect::<Vec<_>>();
        let contact = self.contact.get(&train);
        if holders.is_empty()
            && others.is_empty()
            && contact.is_none()
            && self.limits.is_empty()
            && (self.interval(unit, mover, at).is_err()
                || self
                    .envelope(unit, mover)
                    .and_then(|(e, _)| self.sight.check(e.stop_mm, at))
                    .is_err())
        {
            return Ok(SeparationCheck {
                candidate: mover,
                at,
                witness: None,
                cap: None,
            });
        }
        if holders.len() + others.len() >= usize::from(unit.capacity) {
            return Err(Occupied(train.key()));
        }
        let pos = self.interval(unit, mover, at)?;
        let (env, basis) = self.envelope(unit, mover)?;
        self.sight.check(env.stop_mm, at)?;
        if self
            .limits
            .iter()
            .any(|&l| l.unit != unit.id || pos.fouls(l, mover.direction, env.stop_mm))
        {
            return Err(Fouling);
        }
        let mut opposing = BTreeMap::new();
        for &other in others {
            let interval = self.interval(unit, other, at)?;
            if other.direction != mover.direction && !self.halted(other.train) {
                let (other_env, _) = self.envelope(unit, other)?;
                self.sight.check(other_env.stop_mm, at)?;
                opposing.insert(interval.holder, other_env.stop_mm);
            }
            holders.push(interval);
        }
        holders.sort_by_key(|p| (p.from_mm, p.to_mm, p.holder));
        let mut joined = None;
        for &holder in &holders {
            let id = holder.holder;
            if !holder.valid(unit, at) {
                return Err(BadInterval(id));
            }
            let Some(gap) = pos.gap(holder, mover.direction)? else {
                continue;
            };
            if let Some(auth) = contact.filter(|c| c.target == id) {
                if auth.grant != mover.grant
                    || auth.mover != train
                    || auth.approach != env
                    || auth.joining_mm_s == 0
                    || auth.joining_mm_s > env.max_mm_s
                    || holder.moving
                    || id.kind().code() != 5
                    || holders.iter().any(|&h| {
                        h.holder != id
                            && pos
                                .gap(h, mover.direction)
                                .is_ok_and(|d| d.is_some_and(|x| x <= gap))
                    })
                    || self
                        .limits
                        .iter()
                        .any(|&l| pos.fouls(l, mover.direction, gap))
                {
                    return Err(NoContactRight);
                }
                joined = Some(auth.joining_mm_s);
            } else if gap
                <= env
                    .stop_mm
                    .saturating_add(opposing.get(&id).copied().unwrap_or(0))
            {
                return Err(Occupied(id));
            }
        }
        if contact.is_some() && joined.is_none() {
            return Err(NoContactRight);
        }
        let witness = SeparationWitness {
            unit: unit.id,
            mover: train,
            holders,
            envelope: env,
            visibility: self.sight,
            fouling: self.limits.clone(),
            basis,
            cut: at,
        };
        Ok(SeparationCheck {
            candidate: mover,
            at,
            witness: Some(witness),
            cap: Some(joined.unwrap_or(env.max_mm_s)),
        })
    }
}
