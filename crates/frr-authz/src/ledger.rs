//! Pure §29.7 transitions. The release service serializes the calls and
//! commits the changes together with the intent, proof and approval nonce.
//! Stage only the affected rows. A failed check publishes no partial charge.
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    CapRowId, CompanyId, DelegationEpoch, Digest, EffectId, Money, OfficerRef, RateScopeRef,
    RcCode, RegisteredOperationId, SendOutcome, UtcMillis, rc,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposureLedger {
    pub company: CompanyId,
    rows: BTreeMap<CapRowId, CapRow>,
    entries: BTreeMap<EffectId, ExposureEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapRow {
    pub cap: Money,
    pub epoch: DelegationEpoch,
    committed: Money,
    pending: Money,
    rate_windows: Vec<RateWindow>,
    suspended: Option<IntendedCap>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateWindow {
    pub max_count: u32,
    pub window_secs: u32,
    pub scope: RateScopeRef,
    admissions: BTreeSet<(UtcMillis, EffectId)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntendedCap {
    pub cap: Money,
    pub decided_by: OfficerRef,
    pub at: UtcMillis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExposureState {
    Reserved,
    SendIntent,
    Released,
    Indeterminate,
    Settled,
    Expired,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposureEntry {
    pub rows: Vec<CapRowId>,
    pub amount: Money,
    pub state: ExposureState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreflightProof {
    pub draft: Digest,
    pub operation: RegisteredOperationId,
    pub route: Digest,
    pub credential: Digest,
    pub heads: Vec<Digest>,
    pub valid_before: UtcMillis,
    pub limited_by: RcCode,
}

fn cap_error() -> RcCode {
    rc(309)
}

impl RateWindow {
    pub fn new(max_count: u32, window_secs: u32, scope: RateScopeRef) -> Result<Self, RcCode> {
        if window_secs == 0 {
            return Err(cap_error());
        }
        Ok(Self {
            max_count,
            window_secs,
            scope,
            admissions: BTreeSet::new(),
        })
    }

    pub fn admissions(&self) -> &BTreeSet<(UtcMillis, EffectId)> {
        &self.admissions
    }

    fn admit(&mut self, now: UtcMillis, effect: EffectId) -> Result<(), RcCode> {
        // (now - length, now]. Widen before subtracting to handle i64::MIN.
        if self.admissions.last().is_some_and(|(at, _)| *at > now) {
            return Err(cap_error());
        }
        let cutoff = i128::from(now.get()) - i128::from(self.window_secs) * 1000;
        while self
            .admissions
            .first()
            .is_some_and(|(at, _)| i128::from(at.get()) <= cutoff)
        {
            self.admissions.pop_first();
        }
        if self.admissions.len() >= self.max_count as usize
            || !self.admissions.insert((now, effect))
        {
            return Err(cap_error());
        }
        Ok(())
    }
}

impl CapRow {
    pub fn new(
        cap: Money,
        epoch: DelegationEpoch,
        rate_windows: Vec<RateWindow>,
    ) -> Result<Self, RcCode> {
        if cap.minor() < 0
            || rate_windows
                .iter()
                .any(|w| w.window_secs == 0 || !w.admissions.is_empty())
        {
            return Err(cap_error());
        }
        let zero = Money::new(0, cap.currency());
        Ok(Self {
            cap,
            epoch,
            committed: zero,
            pending: zero,
            rate_windows,
            suspended: None,
        })
    }

    pub fn committed(&self) -> Money {
        self.committed
    }
    pub fn pending(&self) -> Money {
        self.pending
    }
    pub fn suspended(&self) -> Option<IntendedCap> {
        self.suspended
    }
    pub fn rate_windows(&self) -> &[RateWindow] {
        &self.rate_windows
    }

    fn total(&self) -> Result<Money, RcCode> {
        if self.pending.minor() < 0
            || self.committed.minor() < 0
            || self.cap.minor() < 0
            || self.cap.currency() != self.pending.currency()
        {
            return Err(cap_error());
        }
        let total = self
            .committed
            .checked_add(self.pending)
            .map_err(|_| cap_error())?;
        if total.minor() > self.cap.minor() {
            return Err(cap_error());
        }
        Ok(total)
    }

    fn reconcile(&mut self) -> Result<(), RcCode> {
        let total = self.total()?;
        if let Some(intent) = self.suspended
            && total.minor() <= intent.cap.minor()
        {
            self.cap = intent.cap;
            self.suspended = None;
        }
        Ok(())
    }
}

impl ExposureLedger {
    /// Open a new company ledger. A row copied out of a live ledger cannot
    /// seed an empty entry table with unaccounted charges.
    pub fn new(company: CompanyId, rows: BTreeMap<CapRowId, CapRow>) -> Result<Self, RcCode> {
        for row in rows.values() {
            if row.total()?.minor() != 0
                || row.suspended.is_some()
                || row
                    .rate_windows
                    .iter()
                    .any(|w| w.window_secs == 0 || !w.admissions.is_empty())
            {
                return Err(cap_error());
            }
        }
        Ok(Self {
            company,
            rows,
            entries: BTreeMap::new(),
        })
    }

    pub fn row(&self, id: &CapRowId) -> Option<&CapRow> {
        self.rows.get(id)
    }
    pub fn entry(&self, effect: &EffectId) -> Option<&ExposureEntry> {
        self.entries.get(effect)
    }

    fn change(
        &mut self,
        effect: EffectId,
        entry: ExposureEntry,
        mut edit: impl FnMut(&mut CapRow) -> Result<(), RcCode>,
    ) -> Result<(), RcCode> {
        let mut staged = Vec::with_capacity(entry.rows.len());
        for id in &entry.rows {
            let mut row = self.rows.get(id).ok_or_else(cap_error)?.clone();
            edit(&mut row)?;
            row.reconcile()?;
            staged.push((*id, row));
        }
        self.rows.extend(staged);
        self.entries.insert(effect, entry);
        Ok(())
    }

    /// Each distinct row is charged the whole amount, including the shared
    /// DoA rows. Reuse of an effect id, even after settlement, is refused.
    pub fn try_reserve(
        &mut self,
        effect: EffectId,
        amount: Money,
        rows: &[CapRowId],
        epoch: DelegationEpoch,
    ) -> Result<(), RcCode> {
        if self.entries.contains_key(&effect) || amount.minor() < 0 || rows.is_empty() {
            return Err(cap_error());
        }
        let mut rows = rows.to_vec();
        rows.sort_unstable();
        if rows.windows(2).any(|p| p[0] == p[1]) {
            return Err(cap_error());
        }
        let entry = ExposureEntry {
            rows,
            amount,
            state: ExposureState::Reserved,
        };
        self.change(effect, entry, |row| {
            if row.epoch != epoch {
                return Err(rc(310));
            }
            if row.suspended.is_some() {
                return Err(cap_error());
            }
            row.pending = row.pending.checked_add(amount).map_err(|_| cap_error())?;
            Ok(())
        })
    }

    /// Move a reservation into the committed balance exactly once. Retries
    /// reconcile the same logical intent and never spend another rate slot.
    pub fn try_commit(
        &mut self,
        effect: EffectId,
        now: UtcMillis,
        rate_scope: RateScopeRef,
    ) -> Result<(), RcCode> {
        let mut entry = self.entries.get(&effect).ok_or_else(cap_error)?.clone();
        if entry.state != ExposureState::Reserved {
            return Err(cap_error());
        }
        entry.state = ExposureState::SendIntent;
        let amount = entry.amount;
        self.change(effect, entry, |row| {
            if row.suspended.is_some() {
                return Err(cap_error());
            }
            let mut matched = row.rate_windows.is_empty();
            for window in row
                .rate_windows
                .iter_mut()
                .filter(|w| w.scope == rate_scope)
            {
                matched = true;
                window.admit(now, effect)?;
            }
            if !matched {
                return Err(cap_error());
            }
            row.pending = row.pending.checked_sub(amount).map_err(|_| cap_error())?;
            row.committed = row.committed.checked_add(amount).map_err(|_| cap_error())?;
            Ok(())
        })
    }

    pub fn release_pending(&mut self, effect: EffectId) -> Result<(), RcCode> {
        self.set_entry_state(effect, ExposureState::Cancelled)
    }

    /// After a send, cancellation needs definitive non-application. A negative
    /// lookup, a timeout, or a retry permission cannot release the charge.
    pub fn close_unapplied(
        &mut self,
        effect: EffectId,
        outcome: &SendOutcome,
    ) -> Result<(), RcCode> {
        if !matches!(outcome, SendOutcome::NotApplied { .. }) {
            return Err(cap_error());
        }
        self.transition(effect, ExposureState::Cancelled, true)
    }

    pub fn set_entry_state(
        &mut self,
        effect: EffectId,
        state: ExposureState,
    ) -> Result<(), RcCode> {
        self.transition(effect, state, false)
    }

    fn transition(
        &mut self,
        effect: EffectId,
        state: ExposureState,
        definitive: bool,
    ) -> Result<(), RcCode> {
        use ExposureState::*;
        let mut entry = self.entries.get(&effect).ok_or_else(cap_error)?.clone();
        let before = entry.state;
        let amount = entry.amount;
        entry.state = state;
        match (before, state) {
            (Reserved, Cancelled | Expired) if !definitive => self.change(effect, entry, |row| {
                row.pending = row.pending.checked_sub(amount).map_err(|_| cap_error())?;
                Ok(())
            }),
            (SendIntent | Indeterminate, Released) | (SendIntent, Indeterminate) => {
                self.entries.insert(effect, entry);
                Ok(())
            }
            (Released, Settled | Expired) | (SendIntent | Indeterminate, Cancelled)
                if state != Cancelled || definitive =>
            {
                self.change(effect, entry, |row| {
                    row.committed = row.committed.checked_sub(amount).map_err(|_| cap_error())?;
                    Ok(())
                })
            }
            _ => Err(cap_error()),
        }
    }

    pub fn set_cap(
        &mut self,
        id: CapRowId,
        cap: Money,
        decided_by: OfficerRef,
        at: UtcMillis,
    ) -> Result<(), RcCode> {
        let row = self.rows.get_mut(&id).ok_or_else(cap_error)?;
        if cap.minor() < 0
            || cap.currency() != row.cap.currency()
            || row.suspended.is_some_and(|prior| prior.at > at)
        {
            return Err(cap_error());
        }
        if row.total()?.minor() > cap.minor() {
            row.suspended = Some(IntendedCap {
                cap,
                decided_by,
                at,
            });
        } else {
            row.cap = cap;
            row.suspended = None;
        }
        Ok(())
    }
}
