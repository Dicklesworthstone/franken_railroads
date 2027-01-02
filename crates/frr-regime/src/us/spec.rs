//! Portable inputs for the §20 verifier and the §13/15/21 signal consumers.
//! The expected results are data. Loading a case never computes its answer.
use super::{
    HOS, UsBook, UsRule,
    ptc::{Train, Verdict},
};
use frr_core::key::LawVersionId;
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "domain", deny_unknown_fields)]
pub enum Fixture {
    Hours {
        name: String,
        cites: Vec<LawVersionId>,
        clause: String,
        reading: Reading,
        employee: u64,
        carrier: u64,
        month: String,
        opening_minutes: u32,
        events: Vec<Event>,
        expected: HoursVerdict,
    },
    Signal {
        name: String,
        cites: Vec<LawVersionId>,
        services: Vec<Scenario>,
        expected: SignalVerdict,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Reading {
    Standard,
    Id52,
    LiteralSensitivity,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// Offset from the report in minutes. Adjacent starts define half-open intervals.
    pub at: u32,
    pub kind: Activity,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Activity {
    Report,
    Operating,
    Continuation,
    OtherMandatoryService,
    InterimRelease,
    AssignmentRelease,
    AwaitingTransport,
    DeadheadToRelease,
    WreckWork,
    LineOpen,
    FinalRelease,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum HoursVerdict {
    Violation {
        clause: String,
        after_minutes: u32,
    },
    CapReached {
        minutes: u32,
    },
    Limbo {
        charged_minutes: u32,
    },
    AdditionalRest {
        minutes: u32,
    },
    Emergency {
        with_source: bool,
        without_source: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignalVerdict {
    pub c2: Vec<Verdict>,
    pub d2: Vec<Verdict>,
}

/// A missing coverage field is unknown. Never use the observed crossing
/// attribute to fill it. A named approval still needs a real scoped proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub train: Train,
    pub mph: u16,
    pub block: Option<bool>,
    pub installed: Option<bool>,
    pub operational: Option<bool>,
    pub subpart_i: Option<bool>,
    pub cab_ats_atc: Option<bool>,
    pub observed_tracksignaled: Option<bool>,
    pub at_speed: Authority,
    pub continuation: Authority,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Authority {
    Absent,
    Unknown,
    InScope,
    OtherTerritory,
    OtherService,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    Citation,
    Input,
    Verdict,
}

impl Fixture {
    pub fn name(&self) -> &str {
        match self {
            Self::Hours { name, .. } | Self::Signal { name, .. } => name,
        }
    }
    pub fn cites(&self) -> &[LawVersionId] {
        match self {
            Self::Hours { cites, .. } | Self::Signal { cites, .. } => cites,
        }
    }

    /// Reject missing, duplicate, unrelated or unresolvable versions, even
    /// when the same citation label appears on another version.
    pub fn validate(&self, book: &UsBook) -> Result<(), Invalid> {
        let citations = self.cites().iter().copied().collect::<BTreeSet<_>>();
        if citations.len() != self.cites().len()
            || citations.iter().any(|&id| {
                book.rows().law(id).is_none()
                    || UsRule::from_id(id)
                        .is_none_or(|rule| book.clauses().pinned(&rule.citation()).is_none())
            })
        {
            return Err(Invalid::Citation);
        }
        let needed = match self {
            Self::Hours {
                name,
                clause,
                reading,
                employee,
                carrier,
                month,
                opening_minutes,
                events,
                expected,
                ..
            } => {
                let rule = UsRule::from_code(clause)
                    .filter(|r| HOS.contains(r))
                    .ok_or(Invalid::Citation)?;
                let valid_month = month.split_once('-').is_some_and(|(year, m)| {
                    year.len() == 4
                        && year.bytes().all(|b| b.is_ascii_digit())
                        && m.len() == 2
                        && m.parse::<u8>().is_ok_and(|n| (1..=12).contains(&n))
                });
                if !name.starts_with("hos-")
                    || *employee == 0
                    || *carrier == 0
                    || !valid_month
                    || (rule == UsRule::C1) == (*reading == Reading::Standard)
                    || (*opening_minutes > 0 && rule != UsRule::A1)
                    || !timeline(events)
                {
                    return Err(Invalid::Input);
                }
                let valid = match expected {
                    HoursVerdict::Violation {
                        clause: violated, ..
                    } => rule == UsRule::A2 && violated == clause,
                    HoursVerdict::CapReached { .. } => rule == UsRule::A1,
                    HoursVerdict::Limbo { .. } => rule == UsRule::C1,
                    HoursVerdict::AdditionalRest { .. } => rule == UsRule::C4,
                    HoursVerdict::Emergency { .. } => {
                        rule == UsRule::D && events.iter().any(|e| e.kind == Activity::WreckWork)
                    }
                };
                if !valid {
                    return Err(Invalid::Verdict);
                }
                rule.rows().into_iter().chain(UsRule::B.rows()).collect()
            }
            Self::Signal {
                name,
                services,
                expected,
                ..
            } => {
                if !name.starts_with("ptc-") || services.is_empty() {
                    return Err(Invalid::Input);
                }
                if expected.c2.len() != services.len() || expected.d2.len() != services.len() {
                    return Err(Invalid::Verdict);
                }
                BTreeSet::from([UsRule::Block.id(), UsRule::Control.id()])
            }
        };
        if citations != needed {
            return Err(Invalid::Citation);
        }
        Ok(())
    }
}

fn timeline(events: &[Event]) -> bool {
    use Activity::*;
    let [first, body @ .., last] = events else {
        return false;
    };
    if first.kind != Report
        || first.at != 0
        || last.kind != FinalRelease
        || last.at == 0
        || body.is_empty()
        || body.iter().any(|e| matches!(e.kind, Report | FinalRelease))
        || body.iter().filter(|e| e.kind == AssignmentRelease).count() != 1
    {
        return false;
    }
    let mut released = false;
    for pair in events.windows(2) {
        let (event, next) = (&pair[0], &pair[1]);
        let marker = matches!(event.kind, Report | AssignmentRelease | LineOpen);
        if event.at > next.at || (event.at == next.at) != marker {
            return false;
        }
        if event.kind == WreckWork {
            if event.source.as_ref().is_none_or(|s| s.trim().is_empty()) || next.kind != LineOpen {
                return false;
            }
        } else if event.source.is_some() {
            return false;
        }
        if event.kind == AssignmentRelease {
            released = true;
        } else if released != matches!(event.kind, AwaitingTransport | DeadheadToRelease) {
            return false;
        }
    }
    last.source.is_none()
}
