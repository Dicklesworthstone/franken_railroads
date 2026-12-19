//! The port returns evidence, never an unverified eligibility verdict.
use super::{ClaimRefusal, ForecastRef, ForecastRegistration, UtcMillis, refuse};
use frr_core::time::witness::{
    ClockEvidence, ClockReading, ClockWitness, CommitAnchor, CutoffPrecedence, DisabledHostClock,
    ReadingStatus,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Eligibility {
    Eligible,
    Late,
    Unresolved,
    NoWitness,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScaleFault {
    Undeclared,
    LeapLabel,
}

pub trait ClockWitnessPort {
    /// Sample after this exact durable acknowledgement. Return the actual
    /// covered anchor too, so a cached sample cannot silently change roots.
    fn read_after_durable(
        &mut self,
        anchor: CommitAnchor,
        acknowledged_at: UtcMillis,
    ) -> Result<(CommitAnchor, ClockEvidence), ScaleFault>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForecastCommitWitness {
    pub(super) forecast: ForecastRef,
    reading: Result<ClockReading, ScaleFault>,
    evidence: Option<ClockEvidence>,
}

impl ForecastCommitWitness {
    pub fn forecast(&self) -> ForecastRef {
        self.forecast
    }
    pub fn reading(&self) -> Result<&ClockReading, ScaleFault> {
        self.reading.as_ref().map_err(|e| *e)
    }
    pub fn evidence(&self) -> Option<ClockEvidence> {
        self.evidence
    }

    pub fn scale_refusal(&self) -> Option<ClaimRefusal> {
        match self.reading {
            Err(ScaleFault::Undeclared) => Some(refuse(
                530,
                "Undeclared time scale",
                "no exact commitment instant",
            )),
            Err(ScaleFault::LeapLabel) => Some(refuse(
                531,
                "Leap-second label",
                "no pinned conversion table",
            )),
            Ok(_) => None,
        }
    }

    pub(super) fn eligibility(&self, forecast: ForecastRef, start: UtcMillis) -> Eligibility {
        if self.forecast != forecast {
            return Eligibility::NoWitness;
        }
        let Ok(reading) = &self.reading else {
            return Eligibility::Unresolved;
        };
        if reading.commit() != forecast.anchor || reading.status() != ReadingStatus::Within {
            return Eligibility::NoWitness;
        }
        match reading.precedence_vs(start) {
            CutoffPrecedence::BeforeCutoff => Eligibility::Eligible,
            CutoffPrecedence::AtOrAfterCutoff => Eligibility::Late,
            CutoffPrecedence::Unresolved => Eligibility::Unresolved,
        }
    }
}

pub(super) fn capture(
    clock: &mut impl ClockWitnessPort,
    profile: &ClockWitness,
    entry: &ForecastRegistration,
) -> Result<ForecastCommitWitness, ClaimRefusal> {
    let forecast = entry.forecast;
    let (reading, evidence) = match clock.read_after_durable(forecast.anchor, entry.acknowledged_at)
    {
        Err(error) => (Err(error), None),
        Ok((covered, evidence)) => {
            if covered != forecast.anchor {
                #[cfg(not(feature = "mut-epi13-borrow-reading"))]
                return Err(super::integrity());
                #[cfg(feature = "mut-epi13-borrow-reading")]
                eprintln!(
                    "MUTANT_ACTIVATED: mut-epi13-borrow-reading (use another anchor's evidence)"
                );
            }
            if let ClockEvidence::HostRealtime(sample) = evidence
                && sample.after.is_some_and(|at| at < entry.acknowledged_at)
            {
                return Err(super::integrity());
            }
            #[cfg(feature = "mut-epi13-pre-write-sample")]
            let evidence = if let ClockEvidence::HostRealtime(mut sample) = evidence {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-epi13-pre-write-sample (replace post-ack timestamp)"
                );
                sample.after = Some(sample.before);
                ClockEvidence::HostRealtime(sample)
            } else {
                evidence
            };
            let reading = profile
                .replay_from_evidence(
                    forecast.anchor,
                    evidence.digest(),
                    &evidence.to_bytes(),
                    &DisabledHostClock,
                )
                .map_err(|_| super::integrity())?;
            (Ok(reading), Some(evidence))
        }
    };
    Ok(ForecastCommitWitness {
        forecast,
        reading,
        evidence,
    })
}
