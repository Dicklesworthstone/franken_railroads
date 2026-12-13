//! Explicit stationary work at internal route anchors. The train remains one
//! consist: a dwell delays every rear clearance that requires the head to move
//! beyond the stopping point, including clearances several links behind it.

use super::{Corridor, MeetError, Motion, Passage, Train, duration};
use frr_core::time::Tick;
use frr_net_schema::AnchorId;
use std::collections::BTreeMap;

/// A scenario-authored stop on the selected path. The head arrives at `at`,
/// remains there for this duration, then continues along the same route.
/// Stop suitability and the work performed remain operating-layer obligations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteDwell {
    pub at: AnchorId,
    pub duration_ms: u64,
}

impl Corridor {
    /// Schedule fixed dwells at distinct internal anchors of this route.
    /// The caller supplies a feasible constant-speed travel approximation;
    /// this method does not add a braking curve or infer a permitted stop site.
    ///
    /// Head travel still rounds each link separately. A rear exactly reaching
    /// an anchor clears on head arrival, before that anchor's dwell. If the
    /// rear needs any additional head movement, it remains occupied throughout
    /// the dwell. Empty dwell inputs preserve `schedule_one` exactly.
    pub fn schedule_one_with_dwells(
        &self,
        train: Train,
        dwells: &[RouteDwell],
    ) -> Result<Vec<Passage>, MeetError> {
        let mut passages = self.schedule_one(train)?;
        if dwells.is_empty() {
            return Ok(passages);
        }
        let mut durations = BTreeMap::new();
        for dwell in dwells {
            if dwell.duration_ms == 0 {
                return Err(MeetError::InvalidDwell {
                    at: dwell.at,
                    reason: "duration must be positive",
                });
            }
            if !self.main.iter().skip(1).any(|leg| leg.from == dwell.at) {
                return Err(MeetError::InvalidDwell {
                    at: dwell.at,
                    reason: "stop must be an internal anchor on the selected route",
                });
            }
            if durations.insert(dwell.at, dwell.duration_ms).is_some() {
                return Err(MeetError::InvalidDwell {
                    at: dwell.at,
                    reason: "duplicate stop anchor",
                });
            }
        }
        let tick = |value: i128| {
            i64::try_from(value)
                .map(Tick::new)
                .map_err(|_| MeetError::Overflow)
        };
        let motion = Motion::new(train, &self.main)?;
        let mut delayed = 0_i128;
        for passage in &mut passages {
            delayed = delayed
                .checked_add(i128::from(
                    durations.get(&passage.from).copied().unwrap_or(0),
                ))
                .ok_or(MeetError::Overflow)?;
            passage.enter = tick(
                i128::from(passage.enter.get())
                    .checked_add(delayed)
                    .ok_or(MeetError::Overflow)?,
            )?;
            passage.exit = tick(
                i128::from(passage.exit.get())
                    .checked_add(delayed)
                    .ok_or(MeetError::Overflow)?,
            )?;
        }
        let terminal_distance = *motion.distance.last().ok_or(MeetError::InvalidRoute)?;
        let terminal_exit = passages.last().ok_or(MeetError::InvalidRoute)?.exit;
        let mut clearances = Vec::with_capacity(passages.len());
        for boundary in 1..motion.distance.len() {
            let head_point = motion.distance[boundary]
                .checked_add(u128::from(train.length.get()))
                .ok_or(MeetError::Overflow)?;
            let (start, distance) = if head_point > terminal_distance {
                (terminal_exit, head_point - terminal_distance)
            } else {
                // Strict `<` selects the arriving segment at an exact
                // endpoint, so its downstream dwell has not begun yet.
                let segment = motion.distance.partition_point(|&point| point < head_point) - 1;
                (
                    passages[segment].enter,
                    head_point - motion.distance[segment],
                )
            };
            clearances.push(tick(
                i128::from(start.get())
                    .checked_add(duration(distance, train.speed_mm_per_s)?)
                    .ok_or(MeetError::Overflow)?,
            )?);
        }
        for (passage, clear) in passages.iter_mut().zip(clearances) {
            passage.clear = clear;
        }
        Ok(passages)
    }
}
