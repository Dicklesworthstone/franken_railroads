//! Fold only events realized so far. A grant replaces the movement
//! authority and releases a previous stop. A stop can shorten authority,
//! never grant new track. A speed restriction lasts through tail exit.

use super::{Fault, Profile, Q32_32 as Q, motion::Span, profile::metres};
use frr_core::{Blake3, time::Tick};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthorityStep {
    Grant { limit_mm: i64 },
    Stop { at_mm: i64 },
    Restriction { from_mm: i64, to_mm: i64, cap: Q },
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AuthorityTimeline {
    pub events: Vec<(Tick, AuthorityStep)>,
}

impl AuthorityTimeline {
    pub(super) fn prefix(&self, count: usize) -> Result<Blake3, Fault> {
        let mut bytes = b"frr.micro.live.authority.v1\0".to_vec();
        for &(tick, change) in self.events.get(..count).ok_or(Fault::History)? {
            bytes.extend(tick.get().to_le_bytes());
            match change {
                AuthorityStep::Grant { limit_mm } => {
                    bytes.push(0);
                    bytes.extend(limit_mm.to_le_bytes());
                }
                AuthorityStep::Stop { at_mm } => {
                    bytes.push(1);
                    bytes.extend(at_mm.to_le_bytes());
                }
                AuthorityStep::Restriction {
                    from_mm,
                    to_mm,
                    cap,
                } => {
                    bytes.push(2);
                    bytes.extend(from_mm.to_le_bytes());
                    bytes.extend(to_mm.to_le_bytes());
                    bytes.extend(cap.bits().to_le_bytes());
                }
            }
        }
        Ok(Blake3::hash(&bytes))
    }
}

#[derive(Default)]
pub(super) struct Effective {
    stop: Option<i64>,
    caps: Vec<(i64, i64, Q)>,
}

impl Effective {
    pub fn apply(&mut self, step: AuthorityStep, length_mm: i64) -> Result<(), Fault> {
        match step {
            AuthorityStep::Grant { limit_mm } if limit_mm >= 0 => {
                metres(limit_mm)?;
                self.stop = Some(limit_mm);
            }
            AuthorityStep::Stop { at_mm } if at_mm >= 0 => {
                self.stop = self.stop.map(|old| old.min(at_mm));
            }
            AuthorityStep::Restriction {
                from_mm,
                to_mm,
                cap,
            } if from_mm >= 0 && from_mm < to_mm && cap > Q::ZERO => {
                let rear = to_mm.checked_add(length_mm).ok_or(Fault::Overflow)?;
                self.caps.push((from_mm, rear, cap));
            }
            _ => return Err(Fault::Authority),
        }
        Ok(())
    }

    pub fn spans(&self, p: &Profile, position: Q) -> Result<Vec<Span>, Fault> {
        let Some(stop) = self.stop else {
            return Ok(Vec::new());
        };
        let end = stop.min(p.target_mm);
        if metres(end)? < position {
            return Err(Fault::Authority);
        }
        if metres(end)? == position {
            return Ok(Vec::new());
        }

        let entry = p.entry.pos_mm;
        let mut edges = vec![end];
        edges.extend(p.rails.iter().map(|r| r.start_mm).take_while(|&n| n < end));
        for &(start, rear, _) in &self.caps {
            edges.extend([start, rear].into_iter().filter(|&n| entry < n && n < end));
        }
        edges.sort_unstable();
        edges.dedup();

        // If a pass ends just before the end of authority, it must still
        // be possible to make the subsequent stop under the declared curve.
        let mut next = if end == stop || p.stop_at_target() {
            Q::ZERO
        } else {
            let mut speed = approach(Q::ZERO, p.decel, metres(stop - end)?)?;
            for &(start, _, cap) in &self.caps {
                if start >= end && start < stop {
                    speed = speed.min(approach(cap, p.decel, metres(start - end)?)?);
                }
            }
            speed
        };
        let mut spans = Vec::with_capacity(edges.len());
        for w in edges.windows(2).rev() {
            let (a, b) = (w[0], w[1]);
            if metres(b)? <= position {
                break;
            }
            let row = p.rails[p.rails.partition_point(|s| s.start_mm <= a) - 1];
            let limit = self
                .caps
                .iter()
                .filter(|&&(from, rear, _)| from <= a && a < rear)
                .fold(row.limit, |v, c| v.min(c.2));
            let exit = next.min(limit);
            spans.push(Span {
                end: metres(b)?,
                limit,
                exit,
                row,
            });
            next = limit.min(approach(exit, p.decel, metres(b - a)?)?);
        }
        spans.reverse();
        Ok(spans)
    }
}

// v² = u² + 2 a x in Q64.64. All three nonnegative operands are
// bounded by i64::MAX, so even the sum is strictly below 3 * 2^126.
// Floor the integer root to stay on the safe side of the service curve.
fn approach(exit: Q, decel: Q, distance: Q) -> Result<Q, Fault> {
    let positive = |v: Q| u128::try_from(v.bits()).map_err(|_| Fault::Geometry);
    let v = positive(exit)?;
    let squared = v * v + 2 * positive(decel)? * positive(distance)?;
    Ok(Q::from_bits(
        i64::try_from(squared.isqrt()).map_err(|_| Fault::Overflow)?,
    ))
}
