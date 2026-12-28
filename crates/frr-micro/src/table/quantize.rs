//! §15.13 separates nearest estimates from conservative enforced times.

use super::{
    BoundUse, EnforcedTimingBound, ExpectedDurationMs, QUANTUM_MS, RunTimeRow, TableError,
};
use crate::tpc::{RawBound, RawRun};
use frr_core::time::Tick;

const Q: u64 = QUANTUM_MS as u64;

fn nonnegative(x: f64) -> Result<(), TableError> {
    if !x.is_finite() || x < 0.0 {
        return Err(TableError::InvalidNumber);
    }
    if x >= i64::MAX as f64 {
        return Err(TableError::Overflow);
    }
    Ok(())
}

fn ticks(quanta: u64) -> Result<Tick, TableError> {
    quanta
        .checked_mul(Q)
        .and_then(|v| i64::try_from(v).ok())
        .map(Tick::new)
        .ok_or(TableError::Overflow)
}

/// Nearest quantum, ties to even. Preserve an input just to either side
/// of a tie by inspecting the original milliseconds before division.
pub fn expected_time(ms: f64) -> Result<ExpectedDurationMs, TableError> {
    nonnegative(ms)?;
    let whole = ms as u64;
    let below = whole / Q;
    let residual = whole % Q;
    let up = residual > Q / 2 || (residual == Q / 2 && (ms.fract() > 0.0 || below % 2 == 1));
    ticks(below + u64::from(up)).map(ExpectedDurationMs)
}

/// Exact ceil(1.02 * ms / 1000) for 50,000 < ms < 2^63. Multiplying
/// an f64 on a quantum edge could otherwise round *down* to that edge.
/// Here the binary exponent minus 52 lies in -37..=10, so both shifted
/// integers (a 53-bit significand times 51, and 50,000) fit in u128.
fn proportional(ms: f64) -> Result<u64, TableError> {
    let bits = ms.to_bits();
    let mantissa = u128::from((bits & ((1_u64 << 52) - 1)) | (1_u64 << 52));
    let exponent = ((bits >> 52) & 0x7ff) as i32 - 1023 - 52;
    let numerator = (mantissa * 51) << exponent.max(0);
    let denominator = (u128::from(Q) * 50) << (-exponent).max(0);
    u64::try_from(numerator.div_ceil(denominator)).map_err(|_| TableError::Overflow)
}

/// Outward rounding. Only headway and occupancy have the declared time
/// margin. The stopping *distance* margin is applied in millimetres.
pub fn duration_with_error(use_: BoundUse, ms: f64) -> Result<Tick, TableError> {
    nonnegative(ms)?;
    let quanta = (ms.ceil() as u64).div_ceil(Q);
    match use_ {
        BoundUse::Headway | BoundUse::Occupancy if ms > 50_000.0 => ticks(proportional(ms)?),
        BoundUse::Headway | BoundUse::Occupancy => ticks(quanta + 1),
        BoundUse::Stopping | BoundUse::Securement | BoundUse::Clearance => ticks(quanta),
    }
}

/// Add max(5 m, 2%) in the distance domain, rounding any fractional
/// millimetre of cover outward. Never add metres to a duration.
pub fn stopping_distance_mm(distance_mm: u64) -> Result<u64, TableError> {
    distance_mm
        .checked_add(distance_mm.div_ceil(50).max(5000))
        .ok_or(TableError::Overflow)
}

pub(super) fn row(run: &RawRun) -> Result<RunTimeRow, TableError> {
    nonnegative(run.fuel_ml_f64)?;
    nonnegative(run.wheel_j_f64)?;
    Ok(RunTimeRow {
        expected_run: expected_time(run.run_ms_f64)?,
        wheel_j: run.wheel_j_f64.round_ties_even() as i64,
        fuel_ml: run.fuel_ml_f64.round_ties_even() as i64,
    })
}

pub(super) fn bound(raw: RawBound) -> Result<EnforcedTimingBound, TableError> {
    let RawBound {
        use_,
        from,
        to,
        value_ms_f64,
    } = raw;
    let elapsed = duration_with_error(use_, value_ms_f64)?;
    Ok(match use_ {
        BoundUse::Headway => EnforcedTimingBound::MinSeparation {
            from,
            to,
            min_ms: elapsed,
        },
        _ => EnforcedTimingBound::MaxDuration {
            from,
            to,
            max_ms: elapsed,
        },
    })
}
