//! Public desk API. No reference to a book, evaluator, file, clock or run id.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Location {
    Unreported,
    Yard1,
    Yard2,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Observation {
    pub cursor_ms: u8,
    pub car_3: Location,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Action {
    SubmitNow,
    DeferOnce,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Rule {
    pub if_reported: Action,
    pub if_missing: Action,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    pub rule: Rule,
    pub observation: Observation,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Decision {
    pub key: String,
    pub policy_version: u8,
    pub cursor_ms: u8,
    pub action: Action,
}

pub(super) fn decide(input: Input) -> Result<Decision, &'static str> {
    if input.observation.cursor_ms != 0 {
        return Err("invalid public decision input");
    }
    let action = match input.observation.car_3 {
        Location::Unreported => input.rule.if_missing,
        Location::Yard1 | Location::Yard2 => input.rule.if_reported,
    };
    Ok(Decision {
        key: "shortline/order/101/opening".into(),
        policy_version: 1,
        cursor_ms: input.observation.cursor_ms,
        action,
    })
}
