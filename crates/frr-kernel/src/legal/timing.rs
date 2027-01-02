//! Checked, integer-only consumption of authenticated T2a rows.
//! An occupancy deadline is an observation obligation. It cannot release track.
use super::*;
use frr_core::{
    Blake3,
    timing::{
        BoundUse, EnforcedTimingBound, ExitState, MovementMilestone as Mark, TableKey,
        TimingSource, UnitRole,
    },
};

const HEAD: Mark = Mark::HeadEntry {
    unit: UnitRole::This,
};
const TAIL: Mark = Mark::TailClear {
    unit: UnitRole::This,
};

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum TimingShortfall {
    InvalidPin,
    UnsupportedRow,
    InvalidOrigin,
    EventOrder,
    Overflow,
}

/// Authenticate the table once, then retain only a borrow of the exact
/// producer rows. In particular no estimate column crosses this boundary.
pub struct TimingRows<'a> {
    pin: Blake3,
    rows: &'a [(TableKey, BoundUse, EnforcedTimingBound)],
}
impl<'a> TimingRows<'a> {
    pub fn read(source: &'a impl TimingSource, pin: Blake3) -> Result<Self, TimingShortfall> {
        let rows = source
            .pinned_bounds(pin)
            .ok_or(TimingShortfall::InvalidPin)?;
        if !rows.windows(2).all(|p| (p[0].0, p[0].1) < (p[1].0, p[1].1)) {
            return Err(TimingShortfall::UnsupportedRow);
        }
        Ok(Self { pin, rows })
    }
    pub fn lookup(&self, key: TableKey, use_: BoundUse) -> Result<TimingRow, TimingShortfall> {
        let i = self
            .rows
            .binary_search_by_key(&(key, use_), |r| (r.0, r.1))
            .map_err(|_| TimingShortfall::UnsupportedRow)?;
        let bound = self.rows[i].2;
        let (from, to, time) = bound.parts();
        if time.get() < 0 || from == to {
            return Err(TimingShortfall::InvalidOrigin);
        }
        Ok(TimingRow {
            pin: self.pin,
            key,
            use_,
            bound,
        })
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct TimingRow {
    pub(super) pin: Blake3,
    pub(super) key: TableKey,
    pub(super) use_: BoundUse,
    pub(super) bound: EnforcedTimingBound,
}
impl TimingRow {
    pub fn identity(self) -> (TableKey, BoundUse) {
        (self.key, self.use_)
    }
    pub fn digest(self) -> Blake3 {
        self.pin
    }
    pub(super) fn stopping_time(self) -> Result<Tick, TimingShortfall> {
        match self.bound {
            EnforcedTimingBound::MaxDuration {
                from: Mark::Grant,
                to: Mark::StopComplete,
                max_ms,
            } if self.key.exit == ExitState::Stop
                && self.use_ == BoundUse::Stopping
                && max_ms.get() > 0 =>
            {
                Ok(max_ms)
            }
            _ => Err(TimingShortfall::InvalidOrigin),
        }
    }
    pub fn grant(self, at: EventKey) -> Result<OccupancyClock, TimingShortfall> {
        if self.use_ != BoundUse::Occupancy
            || !matches!(
                self.bound,
                EnforcedTimingBound::MaxDuration {
                    from: HEAD,
                    to: TAIL,
                    ..
                }
            )
        {
            return Err(TimingShortfall::InvalidOrigin);
        }
        Ok(OccupancyClock {
            row: self,
            grant: at,
            head: None,
            deadline: None,
            tail: None,
        })
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct OccupancyClock {
    row: TimingRow,
    grant: EventKey,
    head: Option<EventKey>,
    deadline: Option<Tick>,
    tail: Option<EventKey>,
}

impl OccupancyClock {
    pub fn row(&self) -> TimingRow {
        self.row
    }
    pub fn deadline(&self) -> Option<Tick> {
        self.deadline
    }
    pub fn release(&self) -> Option<EventKey> {
        self.tail
    }
    /// The first late tick stays late even after a delayed clearance.
    pub fn overdue(&self, now: Tick) -> bool {
        self.deadline
            .is_some_and(|end| now > end && self.tail.is_none_or(|tail| tail.t > end))
    }
    pub fn head_entry(&mut self, at: EventKey) -> Result<(), TimingShortfall> {
        if at < self.grant || self.head.is_some() {
            return Err(TimingShortfall::EventOrder);
        }
        #[cfg(feature = "mut-kernel-bound-from-grant")]
        let origin = {
            eprintln!("MUTANT_ACTIVATED: mut-kernel-bound-from-grant");
            self.grant.t
        };
        #[cfg(not(feature = "mut-kernel-bound-from-grant"))]
        let origin = at.t;
        let (_, deadline) = self
            .row
            .bound
            .from_event(HEAD, origin)
            .ok_or(TimingShortfall::Overflow)?;
        self.head = Some(at);
        self.deadline = Some(deadline);
        Ok(())
    }
    pub fn tail_clear(&mut self, at: EventKey) -> Result<(), TimingShortfall> {
        if self.head.is_none_or(|h| at <= h) || self.tail.is_some() {
            return Err(TimingShortfall::EventOrder);
        }
        self.tail = Some(at);
        Ok(())
    }
}
