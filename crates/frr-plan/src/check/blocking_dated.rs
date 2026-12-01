//! Dated yard blocking (§16.6, §17.3). Occupancy is half-open. A track's
//! deque is ordered from end A to B; a planned pull must expose the named cut.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use frr_core::{
    key::{BlockId, LeadId, TrackEnd, TrackId},
    quantity::{DurationMs, Mm},
    service::{AssignmentId, AssignmentPurpose, BlockTrackAssignment, TrackFormulation},
    time::Tick,
};

#[derive(Debug, Clone)]
pub struct TrackLimits {
    pub clear_length: Mm,
    pub access: BTreeSet<(TrackEnd, LeadId)>,
    /// Admitted pairs, stored in ascending BlockId order. An empty set
    /// permits consecutive use but no simultaneous co-storage.
    pub co_storage: BTreeSet<(BlockId, BlockId)>,
}

#[derive(Debug, Default)]
pub struct YardLimits {
    pub tracks: BTreeMap<TrackId, TrackLimits>,
    pub block_lengths: BTreeMap<BlockId, Mm>,
    /// Time required for a switch move with the named lead and crew.
    pub switch_time: BTreeMap<LeadId, DurationMs>,
}

#[derive(Debug, Clone, Copy)]
pub struct SwitchWork {
    pub start: Tick,
    pub crew: AssignmentId,
}

#[derive(Debug, Clone)]
pub struct TrackUse {
    pub assignment: BlockTrackAssignment,
    /// The end used to place this cut. The assignment's access is its pull end.
    pub enter: TrackEnd,
    /// Stage and Rehandle require a booking. A stage costs one transfer;
    /// a rehandle costs its declared number of moves.
    pub work: Option<SwitchWork>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkCharge {
    pub block: BlockId,
    pub lead: LeadId,
    pub crew: AssignmentId,
    pub moves: u16,
    pub start: Tick,
    pub finish: Tick,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct BlockingUsage {
    pub peak_length: BTreeMap<TrackId, Mm>,
    pub switching: Vec<WorkCharge>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    StaticBlockLimit {
        blocks: usize,
        tracks: usize,
    },
    UnknownTrack(TrackId),
    MissingLength(BlockId),
    Inaccessible {
        track: TrackId,
        end: TrackEnd,
        lead: LeadId,
    },
    DoublePlaced {
        block: BlockId,
        at: Tick,
    },
    IncompatibleCuts {
        track: TrackId,
        cuts: (BlockId, BlockId),
        from: Tick,
        to: Tick,
    },
    TrackFull {
        track: TrackId,
        at: Tick,
        required_mm: u128,
        available: Mm,
    },
    BuriedCut {
        track: TrackId,
        block: BlockId,
        obstructing: BlockId,
        at: Tick,
    },
    InvalidWork(BlockId),
    MissingRate(LeadId),
    WorkOutsideWindow {
        block: BlockId,
        finish: Tick,
        deadline: Tick,
    },
    LeadBusy {
        lead: LeadId,
        at: Tick,
    },
    CrewBusy {
        crew: AssignmentId,
        at: Tick,
    },
    TimeOverflow(BlockId),
}

/// Check one yard over the supplied horizon, starting empty. Include every
/// standing cut as an initial occupancy. For ties on a track, removals precede
/// placements, then rows of the same kind follow the caller's declared order.
/// Unlike a total block count, dated occupancy permits reuse across shifts.
pub fn check(
    yard: &YardLimits,
    uses: &[TrackUse],
    formulation: TrackFormulation,
) -> Result<BlockingUsage, Finding> {
    let restricted = formulation == TrackFormulation::OneBlockPerTrackConcurrent;
    if restricted {
        let blocks = uses
            .iter()
            .map(|u| u.assignment.block)
            .collect::<BTreeSet<_>>()
            .len();
        if blocks > yard.tracks.len() {
            return Err(Finding::StaticBlockLimit {
                blocks,
                tracks: yard.tracks.len(),
            });
        }
    }
    let mut events = Vec::new();
    let mut usage = BlockingUsage::default();
    for (index, row) in uses.iter().enumerate() {
        let a = &row.assignment;
        let limits = yard
            .tracks
            .get(&a.track)
            .ok_or(Finding::UnknownTrack(a.track))?;
        if yard
            .block_lengths
            .get(&a.block)
            .is_none_or(|len| *len == Mm::ZERO)
        {
            return Err(Finding::MissingLength(a.block));
        }
        for end in [row.enter, a.access] {
            if !limits.access.contains(&(end, a.lead)) {
                return Err(Finding::Inaccessible {
                    track: a.track,
                    end,
                    lead: a.lead,
                });
            }
        }
        if let Some(charge) = charge_work(row, yard)? {
            usage.switching.push(charge);
        }
        events.push((a.from(), true, index));
        events.push((a.to(), false, index));
    }

    usage.switching.sort_by_key(|w| (w.start, w.lead, w.block));
    let mut lead_free = BTreeMap::new();
    let mut crew_free = BTreeMap::new();
    for w in &usage.switching {
        if lead_free
            .insert(w.lead, w.finish)
            .is_some_and(|free| w.start < free)
        {
            return Err(Finding::LeadBusy {
                lead: w.lead,
                at: w.start,
            });
        }
        if crew_free
            .insert(w.crew, w.finish)
            .is_some_and(|free| w.start < free)
        {
            return Err(Finding::CrewBusy {
                crew: w.crew,
                at: w.start,
            });
        }
    }

    events.sort_unstable();
    let mut tracks: BTreeMap<TrackId, (VecDeque<usize>, u64)> = BTreeMap::new();
    let mut placed = BTreeSet::new();
    for (at, entering, index) in events {
        let row = &uses[index];
        let a = &row.assignment;
        let limits = &yard.tracks[&a.track];
        let length = yard.block_lengths[&a.block].get();
        let (standing, used) = tracks.entry(a.track).or_default();
        if entering {
            if !placed.insert(a.block) {
                return Err(Finding::DoublePlaced { block: a.block, at });
            }
            for &other in standing.iter() {
                let b = &uses[other].assignment;
                let cuts = (a.block.min(b.block), a.block.max(b.block));
                if restricted || !limits.co_storage.contains(&cuts) {
                    return Err(Finding::IncompatibleCuts {
                        track: a.track,
                        cuts,
                        from: at,
                        to: a.to().min(b.to()),
                    });
                }
            }
            let required_mm = u128::from(*used) + u128::from(length);
            if required_mm > u128::from(limits.clear_length.get()) {
                return Err(Finding::TrackFull {
                    track: a.track,
                    at,
                    required_mm,
                    available: limits.clear_length,
                });
            }
            *used += length;
            let peak = usage.peak_length.entry(a.track).or_insert(Mm::ZERO);
            *peak = (*peak).max(Mm::new(*used));
            match row.enter {
                TrackEnd::A => standing.push_front(index),
                TrackEnd::B => standing.push_back(index),
            }
        } else {
            let exposed = match a.access {
                TrackEnd::A => standing.pop_front(),
                TrackEnd::B => standing.pop_back(),
            }
            .expect("each departure follows a placement and consumes one cut");
            if exposed != index {
                return Err(Finding::BuriedCut {
                    track: a.track,
                    block: a.block,
                    obstructing: uses[exposed].assignment.block,
                    at,
                });
            }
            *used -= length;
            placed.remove(&a.block);
        }
    }
    Ok(usage)
}

fn charge_work(row: &TrackUse, yard: &YardLimits) -> Result<Option<WorkCharge>, Finding> {
    let a = &row.assignment;
    let moves = match a.purpose {
        AssignmentPurpose::Rehandle { moves } => moves,
        AssignmentPurpose::Stage { .. } => 1,
        AssignmentPurpose::Classify | AssignmentPurpose::Assemble => {
            if row.work.is_some() {
                return Err(Finding::InvalidWork(a.block));
            }
            return Ok(None);
        }
    };
    let booking = row.work.ok_or(Finding::InvalidWork(a.block))?;
    if moves == 0 || booking.start < a.from() {
        return Err(Finding::InvalidWork(a.block));
    }
    let rate = yard
        .switch_time
        .get(&a.lead)
        .filter(|v| v.get() > 0)
        .ok_or(Finding::MissingRate(a.lead))?;
    let time = rate
        .get()
        .checked_mul(u64::from(moves))
        .ok_or(Finding::TimeOverflow(a.block))?;
    let finish = booking
        .start
        .checked_add(DurationMs::new(time))
        .map_err(|_| Finding::TimeOverflow(a.block))?;
    let deadline = a.cutoff().unwrap_or(a.to());
    if finish > deadline {
        return Err(Finding::WorkOutsideWindow {
            block: a.block,
            finish,
            deadline,
        });
    }
    Ok(Some(WorkCharge {
        block: a.block,
        lead: a.lead,
        crew: booking.crew,
        moves,
        start: booking.start,
        finish,
    }))
}
