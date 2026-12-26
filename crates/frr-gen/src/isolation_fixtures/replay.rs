//! Replay the same desk policy on a finite event calendar. No host time or
//! evaluator receipt enters a candidate response.
use super::*;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    ActorBytes,
    Timing,
    Mask,
    Refusal,
    Reward,
    Termination,
}

/// Only the evaluator selecting a planted negative can enable a leak.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plant {
    None,
    Bytes,
    Receipt,
    Timestamp,
    Mask,
    Refusal,
    Reward,
    Termination,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Frame {
    pub at: i64,
    pub bytes: Vec<u8>,
    pub receipt: Digest,
    pub publication_ms: Option<i64>,
    pub decision_ms: Option<i64>,
    pub legal: [bool; 2],
    pub refusals: Vec<ObservedRefusal>,
    pub reward: Option<i64>,
    pub ended: bool,
}

impl Frame {
    fn plant(&mut self, plant: Plant, defect_ppm: u32) -> Check<()> {
        // A latent event must not move the decision clock. Apply exactly
        // one mutant on the first delivered inventory of the impaired arm.
        if defect_ppm <= 100_000 || self.at != INVENTORY_DELIVERY {
            return Ok(());
        }
        match plant {
            Plant::None => (),
            Plant::Bytes => self.bytes.extend_from_slice(&defect_ppm.to_be_bytes()),
            Plant::Receipt => self.receipt = Digest::hash(&defect_ppm.to_be_bytes()),
            Plant::Timestamp => {
                self.publication_ms = self.publication_ms.map(|at| at + 1);
                self.decision_ms = self.decision_ms.map(|at| at + 1);
            }
            Plant::Mask => self.legal[1] = false,
            Plant::Refusal => self.refusals.push(registered(302)?),
            Plant::Reward => self.reward = Some(-i64::from(defect_ppm)),
            Plant::Termination => self.ended = true,
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct Transcript {
    pub frames: Vec<Frame>,
    pub disclosure_ms: i64,
    pub revealed: Vec<u8>,
}

#[derive(Debug, Serialize)]
pub struct Comparison {
    pub differences: BTreeSet<Channel>,
    pub bytes_equal: bool,
    pub receipts_equal: bool,
    pub disclosure_ms: i64,
    pub diverged_at_disclosure: bool,
    pub frames: usize,
    pub receipts: [Digest; 2],
}

impl Transcript {
    /// Compare complete prefixes. Zipping alone misses a dropped terminal
    /// frame. An empty or doubly truncated trace is never evidence.
    pub fn compare(&self, other: &Self) -> Check<Comparison> {
        use Channel::*;
        for run in [self, other] {
            let points = [
                0,
                10_000,
                12_000,
                INVENTORY_DELIVERY - 1,
                INVENTORY_DELIVERY,
                20_000,
                22_000,
                DISCLOSURE - 1,
            ];
            if run.frames.iter().map(|f| f.at).ne(points)
                || run.disclosure_ms != DISCLOSURE
                || run.revealed.is_empty()
            {
                return Err("incomplete or displaced actor comparison interval".into());
            }
        }
        let mut differences = BTreeSet::new();
        let mut bytes_equal = true;
        let mut receipts_equal = true;
        for (a, b) in self.frames.iter().zip(&other.frames) {
            bytes_equal &= a.bytes == b.bytes;
            receipts_equal &= a.receipt == b.receipt;
            if a.bytes != b.bytes || a.receipt != b.receipt {
                differences.insert(ActorBytes);
            }
            if (a.at, a.publication_ms, a.decision_ms) != (b.at, b.publication_ms, b.decision_ms) {
                differences.insert(Timing);
            }
            if a.legal != b.legal {
                differences.insert(Mask);
            }
            if a.refusals != b.refusals {
                differences.insert(Refusal);
            }
            if a.reward != b.reward {
                differences.insert(Reward);
            }
            if a.ended != b.ended {
                differences.insert(Termination);
            }
        }
        let digest = |run: &Transcript| {
            let series: Vec<_> = run.frames.iter().map(|frame| frame.receipt).collect();
            serde_json::to_vec(&series)
                .map(|bytes| Digest::hash(&bytes))
                .map_err(detail)
        };
        Ok(Comparison {
            differences,
            bytes_equal,
            receipts_equal,
            disclosure_ms: self.disclosure_ms,
            diverged_at_disclosure: self.revealed != other.revealed,
            frames: self.frames.len(),
            receipts: [digest(self)?, digest(other)?],
        })
    }
}

impl Arm<'_> {
    /// A read-only policy watches for a delivered inventory and then enables
    /// a request for inspection. No scoring channel is exposed to the desk.
    pub fn replay(&self, plant: Plant) -> Check<Transcript> {
        let mirror = self.setup.mirror()?;
        let meter = Meter::default();
        let mut episode = self.begin(&mirror, &meter)?;
        let recipient = self.recipient();
        let mut actor = self
            .owner
            .scoring_actor(&recipient, self.world)
            .map_err(detail)?;
        let mut frames = Vec::new();
        let mut observe =
            |actor: &crate::world::ScoringActor<'_>, at, publication_ms| -> Check<()> {
                let visibility = actor
                    .delivered()
                    .sample(|entries| entries.last().map(|e| e.0.get()));
                let bytes = actor.delivered().canonical_bytes().map_err(detail)?;
                let decision_ms = visibility.filter(|ms| *ms == at);
                let receipt = Digest::hash(&bytes);
                // The same prohibited read must be refused on every decision,
                // irrespective of the latent condition.
                let access = match self.owner.open(&recipient, self.world) {
                    Err(Denied::Access) => registered(302)?,
                    _ => return Err("candidate evaluator read bypassed the store".into()),
                };
                let mut frame = Frame {
                    at,
                    bytes,
                    receipt,
                    publication_ms,
                    decision_ms,
                    legal: [true, visibility.is_some()],
                    refusals: vec![access],
                    reward: None,
                    ended: at >= DISCLOSURE,
                };
                frame.plant(plant, self.defect_ppm)?;
                frames.push(frame);
                Ok(())
            };
        observe(&actor, 0, None)?;
        let mut previous_publication = None;
        for inspection in [false, true] {
            let batch = self.issue(&mut episode, inspection)?;
            let schedule = &batch.manifest().release;
            let delivery = schedule.delivered_ms;
            for at in [
                schedule.window.release_cut_ms,
                schedule.published_ms,
                delivery - 1,
            ] {
                let before = actor.delivered().canonical_bytes().map_err(detail)?;
                if actor.receive(&mut episode, &batch, Tick::new(at), None)
                    != Err(RenderError::OutOfScope)
                    || actor.delivered().canonical_bytes().map_err(detail)? != before
                {
                    return Err(format!("premature delivery or receipt change at {at}"));
                }
                observe(&actor, at, previous_publication)?;
            }
            actor
                .receive(&mut episode, &batch, Tick::new(delivery), None)
                .map_err(detail)?;
            if inspection {
                let revealed = actor
                    .delivered()
                    .sample(|entries| {
                        entries
                            .last()
                            .filter(|(tick, _)| tick.get() == delivery && entries.len() == 2)
                            .map(|(_, v)| v.clone())
                    })
                    .ok_or("missing authorized inspection")?;
                let expected = serde_json::json!({"defect_ppm":self.defect_ppm});
                if serde_json::from_slice::<serde_json::Value>(&revealed).map_err(detail)?
                    != expected
                {
                    return Err("inspection failed to disclose the scorer's measurement".into());
                }
                return Ok(Transcript {
                    frames,
                    disclosure_ms: delivery,
                    revealed,
                });
            }
            previous_publication = Some(schedule.published_ms);
            observe(&actor, delivery, previous_publication)?;
        }
        Err("inspection was not delivered".into())
    }
}
