//! One frozen-force interval. Split at a speed hold, the intersection
//! with a service-brake curve, or a spatial boundary, whichever comes
//! first. No kernel event or simulation tick is allocated for a split.

use super::{Fault, Profile, Q32_32 as Q, fixed::Scalar, profile::Rail};

#[derive(Clone, Copy)]
pub(super) struct Span {
    pub end: Q,
    pub limit: Q,
    pub exit: Q,
    pub row: Rail,
}

#[derive(Clone, Copy)]
pub(super) struct Motion<S> {
    pub distance: S,
    pub velocity: S,
    pub seconds: S,
}

pub(super) struct Piece<S> {
    pub motion: Motion<S>,
    pub arrived: bool,
    pub effort: S,
    pub dynamic: S,
    pub pneumatic: S,
    pub resistance: S,
    pub duty: S,
}

fn free<S: Scalar>(v: S, a: S, seconds: S) -> Result<Motion<S>, Fault> {
    let velocity = v.plus(a.times(seconds)?)?;
    let distance = v.plus(velocity)?.half()?.times(seconds)?;
    Ok(Motion {
        distance,
        velocity,
        seconds,
    })
}

#[derive(Clone, Copy)]
struct Boundary<S> {
    distance: S,
    exit: S,
    twice_decel: S,
}

impl<S: Scalar> Boundary<S> {
    // Keep the braking test in squared speeds. Acceleration and grade
    // changes need no floating-point root, even on the D2 path.
    fn margin(self, m: Motion<S>) -> Result<S, Fault> {
        let left = self.distance.minus(m.distance)?;
        self.exit
            .square()?
            .plus(self.twice_decel.times(left)?)?
            .minus(m.velocity.square()?)
    }

    fn crosses(self, m: Motion<S>) -> Result<bool, Fault> {
        Ok(m.distance >= self.distance || self.margin(m)? <= S::ZERO)
    }

    fn first(self, v: S, a: S, mut high: Motion<S>) -> Result<(Motion<S>, bool), Fault> {
        let mut low = free(v, a, S::ZERO)?;
        // Time is monotone until a train stalls. The service curve can
        // intersect earlier than the end even if a whole step skips both.
        for _ in 0..48 {
            let dt = low.seconds.plus(high.seconds.minus(low.seconds)?.half()?)?;
            if dt == low.seconds || dt == high.seconds {
                break;
            }
            let mid = free(v, a, dt)?;
            if self.crosses(mid)? {
                high = mid;
            } else {
                low = mid;
            }
        }
        if high.distance >= self.distance && high.velocity <= self.exit {
            high.distance = self.distance;
            return Ok((high, true));
        }
        Ok((low, false))
    }
}

pub(super) fn feasible<S: Scalar>(
    profile: &Profile,
    span: Span,
    position: S,
    v: S,
) -> Result<(), Fault> {
    let distance = S::of(span.end).minus(position)?;
    let decel = S::of(profile.decel);
    let end = S::of(span.exit)
        .square()?
        .plus(decel.plus(decel)?.times(distance)?)?;
    let rounding = S::of(Q::from_bits(16))
        .times(v.plus(S::ONE)?)?
        .times(decel.plus(S::ONE)?)?;
    if v.square()? > end.plus(rounding)? {
        return Err(Fault::LateBrake);
    }
    Ok(())
}

pub(super) fn integrate<S: Scalar>(
    profile: &Profile,
    span: Span,
    position: S,
    v: S,
    remaining: S,
) -> Result<Piece<S>, Fault> {
    let limit = S::of(span.limit);
    if v > limit || v < S::ZERO {
        return Err(Fault::Overspeed);
    }
    let decel = S::of(profile.decel);
    let boundary = Boundary {
        distance: S::of(span.end).minus(position)?,
        exit: S::of(span.exit),
        twice_decel: decel.plus(decel)?,
    };
    let margin = boundary.margin(free(v, S::ZERO, S::ZERO)?)?;
    // A quantized intersection is bracketed within one Q time unit.
    // Scale the error budget with this step's velocity and acceleration.
    let [traction, db] = profile.effort(v)?;
    let mut resistance = profile.resistance(span.row, v)?;
    let mut drag = resistance.plus(S::of(span.row.grade_n))?;
    let mass = S::of(profile.mass);
    let mut dt = remaining.smaller(S::ONE);
    let linear = S::of(profile.davis[1]);
    // Integrate B*v at the interval midpoint. The scalar solve is
    // (m + B*dt/2) a = F - R(v). This avoids the first-order arrival
    // bias of treating linear drag as constant for an entire second.
    let half_drag = linear.times(dt)?.half()?;
    let full = traction.minus(drag)?.over(mass.plus(half_drag)?)?;
    let accel_bound = if full < S::ZERO {
        S::ZERO.minus(full)?
    } else {
        full
    };
    let eps = S::of(Q::from_bits(16))
        .times(v.plus(S::ONE)?)?
        .times(accel_bound.plus(decel)?.plus(S::ONE)?)?;
    if margin < S::ZERO.minus(eps)? {
        return Err(Fault::LateBrake);
    }

    let mut a = if v == limit {
        full.smaller(S::ZERO)
    } else {
        full
    };
    let braking = v > boundary.exit && margin <= eps;
    let mut arrived = false;
    let motion = if braking && full >= S::ZERO.minus(decel)? {
        // Land on the target rather than rounding the last second up,
        // overshooting, and moving the train backwards.
        let duration = boundary
            .distance
            .plus(boundary.distance)?
            .over(v.plus(boundary.exit)?)?;
        a = boundary.exit.minus(v)?.over(duration)?;
        if duration <= dt {
            arrived = true;
            Motion {
                distance: boundary.distance,
                velocity: boundary.exit,
                seconds: duration,
            }
        } else {
            free(v, a, dt)?
        }
    } else {
        if a <= S::ZERO && v == S::ZERO {
            return Err(Fault::Stalled);
        }
        let mut m = free(v, a, dt)?;
        if m.velocity > limit {
            dt = limit.minus(v)?.over(a)?;
            m = free(v, a, dt)?;
            m.velocity = limit;
        } else if m.velocity < S::ZERO {
            dt = S::ZERO.minus(v)?.over(a)?;
            m = free(v, a, dt)?;
            m.velocity = S::ZERO;
        }
        if m.distance >= boundary.distance || (!braking && boundary.margin(m)? <= S::ZERO) {
            (m, arrived) = boundary.first(v, a, m)?;
        }
        m
    };
    if motion.seconds <= S::ZERO || motion.distance < S::ZERO || motion.velocity < S::ZERO {
        return Err(Fault::Resolution);
    }
    if a == full {
        resistance = resistance.plus(half_drag.times(a)?)?;
    } else {
        resistance = profile.resistance(span.row, v.plus(motion.velocity)?.half()?)?;
        drag = resistance.plus(S::of(span.row.grade_n))?;
    }
    let demand = if a == full {
        traction
    } else {
        mass.times(a)?.plus(drag)?
    };
    if demand > traction {
        return Err(Fault::Stalled);
    }
    let effort = if demand > S::ZERO { demand } else { S::ZERO };
    let braking_n = effort.minus(demand)?;
    // DB can cut out during the final approach. The service curve must
    // still be physically supported at the lower speed.
    let dynamic = if braking_n > S::ZERO {
        braking_n
            .smaller(db)
            .smaller(profile.effort(motion.velocity)?[1])
    } else {
        S::ZERO
    };
    let pneumatic = braking_n.minus(dynamic)?;
    if pneumatic > S::of(profile.air_n) {
        return Err(Fault::BrakeCapacity);
    }
    let duty = if effort == S::ZERO {
        S::ZERO
    } else if effort == traction {
        S::ONE
    } else {
        effort.over(traction)?
    };
    Ok(Piece {
        motion,
        arrived,
        effort,
        dynamic,
        pneumatic,
        resistance,
        duty,
    })
}
