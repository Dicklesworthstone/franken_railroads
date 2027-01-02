//! Event-driven monitors. The guard and the recheck use the same pure
//! functions. Neither monitor requires that the other be installed.
use super::*;
use frr_core::key::ConsistRevision;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recheck {
    pub mover: TrainKey,
    pub unit: UnitId,
    pub at: EventKey,
    pub cause: SeparationShortfall,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeparationMonitor {
    live: BTreeMap<(UnitId, TrainKey), SeparationCheck>,
    serialized: u64,
}
impl SeparationMonitor {
    pub fn serialized_count(&self) -> u64 {
        self.serialized
    }
    pub fn current(&self, unit: UnitId, mover: TrainKey) -> Option<&SeparationCheck> {
        self.live.get(&(unit, mover))
    }
    pub(super) fn record_serialization(&mut self) {
        self.serialized = self.serialized.saturating_add(1);
    }
    pub(super) fn register(&mut self, check: SeparationCheck) {
        let key = (check.candidate.unit, check.candidate.train);
        if check.witness.is_none() && !self.live.contains_key(&key) {
            self.record_serialization()
        }
        self.live.insert(key, check);
    }
    pub fn on_grant(
        &mut self,
        unit: &AuthorityUnit,
        track: &SharedTrack,
        at: EventKey,
        g: GrantCandidate,
        others: &[GrantCandidate],
    ) -> Result<SeparationBasis, SeparationShortfall> {
        match track.check(unit, at, g, others) {
            Ok(check) => {
                let basis = check.basis();
                self.register(check);
                Ok(basis)
            }
            Err(e) => {
                if e.serializes() {
                    self.record_serialization()
                }
                Err(e)
            }
        }
    }
    pub fn on_event(
        &mut self,
        unit: &AuthorityUnit,
        track: &SharedTrack,
        at: EventKey,
    ) -> Vec<Recheck> {
        let active = self
            .live
            .iter()
            .filter_map(|(&(u, _), c)| (u == unit.id).then_some(c.candidate))
            .collect::<Vec<_>>();
        let mut stops = Vec::new();
        for &g in &active {
            if track.halted(g.train) {
                continue;
            }
            let others = active
                .iter()
                .copied()
                .filter(|o| o.train != g.train)
                .collect::<Vec<_>>();
            match track.check(unit, at, g, &others) {
                Ok(next) => self.register(next),
                Err(cause) => {
                    if cause.serializes() {
                        self.record_serialization()
                    }
                    // Retain ownership while discarding the invalid evidence.
                    let c = self
                        .live
                        .get_mut(&(g.unit, g.train))
                        .expect("registered grant");
                    c.witness = None;
                    c.cap = Some(0);
                    c.at = at;
                    stops.push(Recheck {
                        mover: g.train,
                        unit: g.unit,
                        at,
                        cause,
                    });
                }
            }
        }
        stops
    }
    pub(super) fn clear(&mut self, u: UnitId, t: TrainKey) {
        self.live.remove(&(u, t));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChargeReport {
    pub consist: ConsistRevision,
    pub at: EventKey,
    /// Only positive, committed charge observations belong here.
    pub evidence: PneumaticChargeEvidence,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invalidation {
    pub at: EventKey,
    pub proof: SecurementId,
    pub cut: EntityKey,
    pub cause: SecurementInvalidation,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SecurementMonitor {
    live: BTreeMap<EntityKey, SecurementProof>,
    used: BTreeSet<SecurementId>,
    invalidated: BTreeMap<EntityKey, EventKey>,
    charge: BTreeMap<SecurementId, ChargeReport>,
    released: BTreeMap<EntityKey, (ConsistRevision, EventKey)>,
}
impl SecurementMonitor {
    pub fn current(&self, cut: EntityKey) -> Option<&SecurementProof> {
        self.live.get(&cut)
    }
    pub fn must_secure(&self, cut: EntityKey) -> bool {
        self.invalidated.contains_key(&cut)
    }
    pub fn on_unattend(
        &mut self,
        cut: EntityKey,
        p: &SecurementProof,
        v: &RuleView,
        at: EventKey,
    ) -> Result<SecurementAssessment, SecurementShortfall> {
        use SecurementShortfall::*;
        if p.site.holder != cut {
            return Err(WrongCut);
        }
        if self.current(cut).is_some() {
            return Err(AlreadySecured);
        }
        if self.used.contains(&p.id) {
            return Err(ReusedProof);
        }
        if self.invalidated.get(&cut).is_some_and(|k| v.as_of < *k)
            || self.released.get(&cut).is_some_and(|(_, k)| v.as_of <= *k)
        {
            return Err(StaleProof);
        }
        let assessment = p.check(v, at)?;
        if assessment.adequate == Some(false) {
            return Err(Inadequate);
        }
        self.used.insert(p.id);
        self.invalidated.remove(&cut);
        self.released.remove(&cut);
        self.live.insert(cut, p.clone());
        Ok(assessment)
    }
    /// A cut whose proof has failed is still present. It cannot be
    /// declared released without a new verified proof and known charge.
    pub fn on_event(
        &mut self,
        cut: EntityKey,
        at: EventKey,
        cause: SecurementInvalidation,
    ) -> Option<Invalidation> {
        let proof = self.live.get(&cut)?;
        if at <= proof.committed {
            return None;
        }
        if let SecurementInvalidation::MeansChanged { car } = cause
            && !proof.means.iter().any(|m| match m {
                SecuringMeans::HandBrake { car: id, .. }
                | SecuringMeans::LocomotiveHandBrake { loco: id } => *id == car,
                SecuringMeans::Alternative { .. } => false,
            })
        {
            return None;
        }
        let proof = self.live.remove(&cut)?.id;
        self.charge.remove(&proof);
        self.invalidated.insert(cut, at);
        Some(Invalidation {
            at,
            cut,
            proof,
            cause,
        })
    }
    pub fn observe_charge(
        &mut self,
        cut: EntityKey,
        observation: ChargeReport,
    ) -> Result<(), SecurementShortfall> {
        use SecurementShortfall::*;
        let p = self.current(cut).ok_or(UnknownProof)?;
        if p.consist != observation.consist
            || observation.at <= p.committed
            || self
                .charge
                .get(&p.id)
                .is_some_and(|prev| prev.at >= observation.at)
        {
            return Err(StaleProof);
        }
        let usable = match observation.evidence {
            PneumaticChargeEvidence::State { digest } => {
                digest != frr_core::Blake3::from_bytes([0; 32])
            }
            PneumaticChargeEvidence::Test(test) => test.0 != 0,
            PneumaticChargeEvidence::ConnectedSource { source } => {
                p.air == AirState::ConnectedToAir { source }
            }
        };
        if !usable {
            return Err(Uncharged);
        }
        self.charge.insert(p.id, observation);
        Ok(())
    }
    pub fn on_release(
        &mut self,
        cut: EntityKey,
        r: &SecurementRelease,
    ) -> Result<ConsistRevision, SecurementShortfall> {
        use SecurementShortfall::*;
        let p = self
            .current(cut)
            .filter(|p| p.id == r.proof)
            .ok_or(UnknownProof)?;
        let c = self.charge.get(&p.id).ok_or(Uncharged)?;
        if c.at >= r.at || c.evidence != r.charged || c.consist != p.consist {
            return Err(Uncharged);
        }
        let old = p.consist;
        self.live.remove(&cut);
        self.charge.remove(&r.proof);
        self.released.insert(cut, (old, r.at));
        Ok(old)
    }
    pub fn reattach(
        &mut self,
        cut: EntityKey,
        next: ConsistRevision,
        at: EventKey,
    ) -> Result<(), SecurementShortfall> {
        let &(old, released) = self
            .released
            .get(&cut)
            .ok_or(SecurementShortfall::UnknownProof)?;
        if released >= at
            || old.train != next.train
            || old.rev.checked_add(1) != Some(next.rev)
            || old.digest == next.digest
        {
            return Err(SecurementShortfall::Revision);
        }
        self.released.remove(&cut);
        Ok(())
    }
}
