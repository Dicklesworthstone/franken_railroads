//! The signal is emitted by a licensed synthetic driver, before any order
//! book exists. It describes the regime that *would* govern a staged car,
//! including when the chosen purchase does not involve staging at all.
use serde::{Deserialize, Serialize};

pub(super) const BUY_MS: i64 = -1;

#[derive(Clone, Copy)]
pub(super) enum Regime {
    Prompt,
    NextTick,
    Delayed,
}

pub(super) const REGIMES: [Regime; 3] = [Regime::Prompt, Regime::NextTick, Regime::Delayed];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Forecast {
    Blind,
    IsolatePrompt,
    IsolateNext,
    IsolateLate,
    Full,
    LateWarning { sensitivity: u8, specificity: u8 },
}

pub(super) const PARTITIONS: [Forecast; 5] = [
    Forecast::Blind,
    Forecast::IsolatePrompt,
    Forecast::IsolateNext,
    Forecast::IsolateLate,
    Forecast::Full,
];

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Driver {
    pub forecast: Forecast,
    pub issued_ms: i64,
    pub delivered_ms: Option<i64>,
    pub expires_ms: i64,
    pub licensed: bool,
}

/// Columns are emitted messages. Rows are exogenous regimes. Frequencies
/// in each row sum to one or twenty, never to an inferred state prior.
pub(super) struct Channel {
    pub names: &'static [&'static str],
    pub frequencies: [[i64; 3]; 3],
    pub scale: i64,
    pub unavailable: Option<&'static str>,
}

impl Driver {
    pub fn calibration(forecast: Forecast) -> Self {
        Self {
            forecast,
            issued_ms: -3,
            delivered_ms: Some(-2),
            expires_ms: 0,
            licensed: true,
        }
    }

    pub fn channel(self) -> Result<Channel, String> {
        use Forecast::*;
        use Regime::*;
        if let LateWarning {
            sensitivity,
            specificity,
        } = self.forecast
            && (sensitivity > 20 || specificity > 20)
        {
            return Err("warning rates must be twentieths from 0 to 20".into());
        }
        if self.expires_ms <= self.issued_ms
            || self.delivered_ms.is_some_and(|at| at < self.issued_ms)
        {
            return Err("invalid synthetic signal clock".into());
        }
        let unavailable = match self.delivered_ms {
            _ if !self.licensed => Some("not_licensed"),
            None => Some("not_delivered"),
            Some(at) if at > BUY_MS => Some("too_late"),
            _ if self.expires_ms <= BUY_MS => Some("expired"),
            _ => None,
        };
        let kind = if unavailable.is_some() {
            Blind
        } else {
            self.forecast
        };
        let names: &[&str] = match kind {
            Blind => &["none"],
            Full => &["green", "amber", "red"],
            _ => &["ordinary", "warning"],
        };
        let scale = if matches!(kind, LateWarning { .. }) {
            20
        } else {
            1
        };
        let frequencies = REGIMES.map(|state| match (kind, state) {
            (Full, Prompt) => [1, 0, 0],
            (Full, NextTick) => [0, 1, 0],
            (Full, Delayed) => [0, 0, 1],
            (IsolatePrompt, Prompt) | (IsolateNext, NextTick) | (IsolateLate, Delayed) => [0, 1, 0],
            (LateWarning { sensitivity, .. }, Delayed) => {
                [20 - i64::from(sensitivity), i64::from(sensitivity), 0]
            }
            (LateWarning { specificity, .. }, _) => {
                [i64::from(specificity), 20 - i64::from(specificity), 0]
            }
            _ => [1, 0, 0],
        });
        Ok(Channel {
            names,
            frequencies,
            scale,
            unavailable,
        })
    }
}
