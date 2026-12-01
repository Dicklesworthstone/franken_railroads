//! Exclusive internal route boundaries for the fixed physical replay.
//!
//! Track occupancy alone cannot exclude two routes over different links that
//! cross the same turnout. A head waiting at an incoming link's far end stays
//! behind the switch; its outgoing entry starts turnout occupancy, which lasts
//! until the rear clears that incoming link. Terminal staging is outside the
//! replay's resource model, so a first or last endpoint alone supplies no such
//! interval. This model does not infer independent interlocking routes from
//! graph incidence: an internal anchor has one exclusive passage at a time.

use super::{MovementError, MovementScript};

/// The caller has already validated endpoints, chronology and u32 step bounds.
/// Sorting the complete set, rather than checking one selected train pair,
/// also covers mixed directions and more than two trains at a junction.
pub(super) fn check(script: &MovementScript) -> Result<(), MovementError> {
    let mut intervals = Vec::new();
    for run in &script.runs {
        for (index, pair) in run.steps.windows(2).enumerate() {
            intervals.push((
                pair[0].to,
                pair[1].enter,
                pair[0].clear,
                run.train,
                (index + 1) as u32,
            ));
        }
    }
    intervals.sort_unstable();
    for pair in intervals.windows(2) {
        let (anchor, _, clear, first_train, first_step) = pair[0];
        let (next_anchor, enter, _, second_train, second_step) = pair[1];
        // Half-open intervals match Release before Movement at one tick.
        if anchor == next_anchor && enter < clear {
            return Err(MovementError::TurnoutConflict {
                anchor,
                first_train,
                first_step,
                second_train,
                second_step,
            });
        }
    }
    Ok(())
}
