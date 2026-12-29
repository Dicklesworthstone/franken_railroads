//! Realized-time driver. The full history is supplied for replay. A
//! continuation pins what it has already seen and accepts an append at
//! the current tick, including another event at that tick.

use super::{
    Advance, AuthorityStep, AuthorityTimeline, Fault, LiveTrain, Mark, Milestone, Q32_32 as Q,
    State, authority::Effective, fixed::Scalar, motion, profile::metres,
};
use frr_core::time::Tick;

fn instant(start: Tick, elapsed: Q, end: Tick) -> Result<Tick, Fault> {
    let offset = elapsed
        .ceil_ms()?
        .min(end.checked_sub(start).map_err(|_| Fault::Time)?);
    let at = start.get().checked_add(offset).ok_or(Fault::Time)?;
    // A millisecond endpoint can round up in Q. Choose the first
    // representable tick that covers the elapsed interval.
    if offset > 0 && Q::interval(start.get(), at - 1)? >= elapsed {
        return Ok(Tick::new(at - 1));
    }
    Ok(Tick::new(at))
}

fn window<S: Scalar>(result: &mut Advance, effective: &Effective, to: Tick) -> Result<(), Fault> {
    let train = &mut result.train;
    let from = train.at;
    let ms = to.checked_sub(from).map_err(|_| Fault::Time)?;
    if ms < 0 {
        return Err(Fault::Time);
    }
    train.at = to;
    if train.finished {
        return Ok(());
    }
    let p = &train.profile;
    let spans = effective.spans(p, train.position)?;
    if spans.is_empty() && train.v != Q::ZERO {
        return Err(Fault::Authority);
    }
    let mut position = S::of(train.position);
    let mut v = S::of(train.v);
    let mut elapsed = S::ZERO;
    let duration = S::of(Q::interval(from.get(), to.get())?);
    let previous = train.brake.take();
    let mark = |kind, at, x: S, speed: S| -> Result<Milestone, Fault> {
        Ok(Milestone {
            kind,
            at,
            state: State {
                pos_mm: x.quantize()?.milli()?,
                v: speed.quantize()?,
                notch: p.entry.notch,
            },
        })
    };
    for span in spans {
        let start = instant(from, elapsed.quantize()?, to)?;
        if v > S::of(span.limit) || v < S::ZERO {
            return Err(Fault::Overspeed);
        }
        if train.limit != Some(span.limit) {
            result
                .milestones
                .push(mark(Mark::Limit(span.limit), start, position, v)?);
            train.limit = Some(span.limit);
        }
        let continuing = previous.filter(|b| b.end == span.end && b.exit == span.exit);
        if elapsed >= duration {
            motion::feasible(p, span, position, v)?;
            train.brake = continuing;
            break;
        }
        let mut brake_left = continuing.map(|b| S::of(b.left));
        while elapsed < duration {
            let piece = motion::integrate(
                p,
                span,
                position,
                v,
                duration.minus(elapsed)?,
                &mut brake_left,
            )?;
            train.account.record(&piece, span.row.grade_n)?;
            let next = elapsed.plus(piece.motion.seconds)?;
            if next <= elapsed {
                return Err(Fault::Resolution);
            }
            elapsed = next;
            v = piece.motion.velocity;
            if !piece.arrived {
                position = position.plus(piece.motion.distance)?;
                if position >= S::of(span.end) {
                    return Err(Fault::Resolution);
                }
                continue;
            }
            position = S::of(span.end);
            let at = instant(from, elapsed.quantize()?, to)?;
            if span.end.milli()? == p.clear_mm {
                result
                    .milestones
                    .push(mark(Mark::TailClear, at, position, v)?);
            }
            if v == S::ZERO {
                result
                    .milestones
                    .push(mark(Mark::StopComplete, at, position, v)?);
            }
            if span.end == metres(p.target_mm)? {
                result
                    .milestones
                    .push(mark(Mark::HeadAtTimingPoint, at, position, v)?);
                train.finished = true;
            }
            break;
        }
        if position < S::of(span.end) {
            // The observation ended inside this span. Do not apply a
            // later limit (or report its milestone) at the current head.
            if let Some(left) = brake_left {
                train.brake = Some(motion::Brake {
                    end: span.end,
                    exit: span.exit,
                    left: left.quantize()?,
                });
            }
            break;
        }
    }
    if !train.finished && elapsed < duration {
        // No grant, or the limit has been reached. A moving train cannot
        // disappear into a hold. Only the idle notch consumes fuel here.
        if v != S::ZERO {
            return Err(Fault::Authority);
        }
        train.account.idle(duration.minus(elapsed)?.quantize()?)?;
    }
    train.position = position.quantize()?;
    train.v = v.quantize()?;
    Ok(())
}

pub(super) fn run<S: Scalar>(
    train: &LiveTrain,
    from: Tick,
    to: Tick,
    authority: &AuthorityTimeline,
) -> Result<Advance, Fault> {
    if from != train.at || to < from {
        return Err(Fault::Time);
    }
    if authority.events.windows(2).any(|w| w[0].0 > w[1].0)
        || authority.prefix(train.consumed)? != train.history
    {
        return Err(Fault::History);
    }
    let mut effective = Effective::default();
    let mut result = Advance {
        train: train.clone(),
        milestones: Vec::new(),
    };
    let mut count = 0;
    for &(tick, change) in authority.events.iter().take_while(|(t, _)| *t <= to) {
        let fresh = count >= train.consumed;
        if fresh && tick < from && train.started {
            return Err(Fault::History);
        }
        if fresh && tick > result.train.at {
            window::<S>(&mut result, &effective, tick)?;
        }
        effective.apply(change, train.profile.length_mm)?;
        if fresh
            && tick >= from
            && !result.train.finished
            && matches!(change, AuthorityStep::Grant { .. })
        {
            result.milestones.push(Milestone {
                at: tick,
                kind: Mark::Grant,
                state: result.train.state(),
            });
        }
        count += 1;
    }
    window::<S>(&mut result, &effective, to)?;
    result.train.started = true;
    result.train.consumed = count;
    result.train.history = authority.prefix(count)?;
    Ok(result)
}
