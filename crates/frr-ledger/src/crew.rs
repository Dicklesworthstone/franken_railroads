//! Synthetic USD crew pay from committed, released employee duties (BD-0301).
//!
//! The caller authenticates actual activity and release events. Historical duty
//! prefixes and planned activity must not be supplied. Payroll eligibility is
//! authored explicitly per activity; hours-of-service classification is not a
//! wage rule. This first instrument supports a start amount and hourly activity
//! rates, not overtime, minimum guarantees, distance or real labor agreements.
//!
//! A duty becomes payable only on actual final release. An unfinished duty is
//! reported as pending, without a forecast amount. This preserves immutable
//! recognition dates when management statements are rebuilt at later horizons.

use frr_core::{
    key::{EntityKey, EventKey, Phase},
    time::Tick,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Each activity's elapsed milliseconds are summed for one employee duty before
/// applying this rounding law once. Splitting an interval cannot change pay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PayRounding {
    Floor,
    Ceiling,
    HalfEven,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityRate {
    pub activity: String,
    pub cents_per_hour: u64,
}

/// Exactly one pinned rate per employee in this synthetic scenario. The same
/// (id, version) may be shared only when its terms are identical. A zero rate
/// explicitly declares an unpaid activity; a missing activity is a pricing gap.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewPayRate {
    pub id: String,
    pub version: u32,
    pub employee: EntityKey,
    pub start_cents: u64,
    pub rounding: PayRounding,
    pub activities: Vec<ActivityRate>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActualActivity {
    pub activity: String,
    pub from: Tick,
    pub to: Tick,
    pub opened_by: EventKey,
    pub closed_by: EventKey,
}

/// Only the current assignment's closed factual intervals belong here. A
/// pending duty may have an unclosed suffix, whose planned end is not an input.
/// Complete actual logs may be queried at an earlier horizon; no future release
/// or unreported duty produces a charge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActualDuty {
    pub employee: EntityKey,
    pub train: EntityKey,
    pub assignment: u32,
    pub assignment_version: u32,
    pub reported_by: EventKey,
    pub released_by: Option<EventKey>,
    pub activities: Vec<ActualActivity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct CrewDutyId {
    pub employee: EntityKey,
    pub train: EntityKey,
    pub assignment: u32,
    pub assignment_version: u32,
}

impl ActualDuty {
    pub fn id(&self) -> CrewDutyId {
        CrewDutyId {
            employee: self.employee,
            train: self.train,
            assignment: self.assignment,
            assignment_version: self.assignment_version,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CrewCharge {
    pub duty: CrewDutyId,
    pub rate_id: String,
    pub rate_version: u32,
    /// "start" or "activity:<authored activity name>".
    pub kind: String,
    /// Zero for a start amount; elapsed milliseconds for an hourly component.
    pub quantity_ms: u64,
    /// Positive magnitude of the payable. The management recognition is negative.
    pub cents: i64,
    pub earned_at: Tick,
    pub earned_by: EventKey,
    /// Stable across retries and independent of rate-card input order.
    pub leg: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CrewGapReason {
    MissingRate,
    MissingActivityRate,
    Overflow,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CrewPricingGap {
    pub duty: CrewDutyId,
    pub kind: String,
    pub reason: CrewGapReason,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CrewPricing {
    pub charges: Vec<CrewCharge>,
    pub gaps: Vec<CrewPricingGap>,
    pub pending: Vec<CrewDutyId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CrewPricingError {
    InvalidRate {
        employee: EntityKey,
        reason: &'static str,
    },
    ConflictingRate(EntityKey),
    ConflictingRateIdentity {
        id: String,
        version: u32,
    },
    InvalidDuty {
        duty: CrewDutyId,
        reason: &'static str,
    },
    ConflictingDuty(CrewDutyId),
    OverlappingDuties {
        first: CrewDutyId,
        second: CrewDutyId,
    },
}

impl std::fmt::Display for CrewPricingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "synthetic crew pay: {self:?}")
    }
}

impl std::error::Error for CrewPricingError {}

type DutyKey = (EntityKey, u32, u32);

fn duty_key(duty: &ActualDuty) -> DutyKey {
    (duty.employee, duty.assignment, duty.assignment_version)
}

fn activity_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn normalize_rates(
    rates: &[CrewPayRate],
) -> Result<BTreeMap<EntityKey, CrewPayRate>, CrewPricingError> {
    let mut by_employee = BTreeMap::<EntityKey, CrewPayRate>::new();
    let mut by_identity = BTreeMap::<(String, u32), EntityKey>::new();
    for row in rates {
        let invalid = |reason| CrewPricingError::InvalidRate {
            employee: row.employee,
            reason,
        };
        if row.employee.kind().code() != 8 {
            return Err(invalid("rate employee has the wrong entity kind"));
        }
        if row.id.is_empty()
            || row.id.trim() != row.id
            || row.id.chars().any(char::is_control)
            || row.version == 0
        {
            return Err(invalid(
                "rate needs a nonempty identity and positive version",
            ));
        }
        let mut row = row.clone();
        row.activities.sort_by(|a, b| a.activity.cmp(&b.activity));
        for (index, rate) in row.activities.iter().enumerate() {
            if !activity_name(&rate.activity) {
                return Err(invalid(
                    "activity names use lowercase ASCII, digits and underscores",
                ));
            }
            if index > 0 && row.activities[index - 1].activity == rate.activity {
                return Err(invalid("activity rate is repeated"));
            }
        }
        let identity = (row.id.clone(), row.version);
        if let Some(employee) = by_identity.get(&identity) {
            let known = &by_employee[employee];
            if (known.start_cents, known.rounding, &known.activities)
                != (row.start_cents, row.rounding, &row.activities)
            {
                return Err(CrewPricingError::ConflictingRateIdentity {
                    id: row.id,
                    version: row.version,
                });
            }
        }
        if let Some(known) = by_employee.get(&row.employee) {
            if known != &row {
                return Err(CrewPricingError::ConflictingRate(row.employee));
            }
        } else {
            by_identity.insert(identity, row.employee);
            by_employee.insert(row.employee, row);
        }
    }
    Ok(by_employee)
}

fn normalize_duties(
    duties: &[ActualDuty],
) -> Result<BTreeMap<DutyKey, ActualDuty>, CrewPricingError> {
    let mut unique = BTreeMap::<DutyKey, ActualDuty>::new();
    for duty in duties {
        let invalid = |reason| CrewPricingError::InvalidDuty {
            duty: duty.id(),
            reason,
        };
        if duty.employee.kind().code() != 8 || duty.train.kind().code() != 2 {
            return Err(invalid("employee or train has the wrong entity kind"));
        }
        let in_scope = |event: EventKey| event.phase == Phase::Crew && event.target == duty.train;
        if !in_scope(duty.reported_by)
            || duty.released_by.is_some_and(|event| !in_scope(event))
            || duty
                .activities
                .iter()
                .any(|row| !in_scope(row.opened_by) || !in_scope(row.closed_by))
        {
            return Err(invalid(
                "duty events must name this train in the Crew phase",
            ));
        }
        let mut duty = duty.clone();
        duty.activities
            .sort_by_key(|row| (row.from, row.to, row.opened_by, row.closed_by));
        let mut through = duty.reported_by.t;
        let mut previous = duty.reported_by;
        for row in &duty.activities {
            if !activity_name(&row.activity)
                || row.from != through
                || row.from >= row.to
                || row.opened_by.t != row.from
                || row.closed_by.t != row.to
                || row.opened_by < previous
                || row.opened_by >= row.closed_by
            {
                return Err(invalid(
                    "activities must be contiguous, positive and match their events",
                ));
            }
            through = row.to;
            previous = row.closed_by;
        }
        if let Some(released) = duty.released_by
            && (duty.activities.is_empty()
                || released <= duty.reported_by
                || released < previous
                || released.t != through)
        {
            return Err(invalid(
                "final release must close the complete factual duty",
            ));
        }
        let key = duty_key(&duty);
        if let Some(known) = unique.get(&key) {
            if known != &duty {
                return Err(CrewPricingError::ConflictingDuty(duty.id()));
            }
        } else {
            unique.insert(key, duty);
        }
    }

    let mut chronological: Vec<_> = unique.values().collect();
    chronological.sort_by_key(|d| (d.employee, d.reported_by, duty_key(d)));
    for pair in chronological.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a.employee == b.employee
            && a.released_by
                .is_none_or(|released| released > b.reported_by)
        {
            return Err(CrewPricingError::OverlappingDuties {
                first: a.id(),
                second: b.id(),
            });
        }
    }
    Ok(unique)
}

fn hourly_cents(ms: u64, rate: u64, rounding: PayRounding) -> Option<i64> {
    const HOUR: u128 = 3_600_000;
    let numerator = u128::from(ms).checked_mul(u128::from(rate))?;
    let whole = numerator / HOUR;
    let remainder = numerator % HOUR;
    let up = match rounding {
        PayRounding::Floor => false,
        PayRounding::Ceiling => remainder != 0,
        PayRounding::HalfEven => remainder * 2 > HOUR || (remainder * 2 == HOUR && whole % 2 == 1),
    };
    i64::try_from(whole.checked_add(u128::from(up))?).ok()
}

fn component(
    result: &mut CrewPricing,
    duty: &ActualDuty,
    rate: &CrewPayRate,
    kind: String,
    quantity_ms: u64,
    cents: Option<i64>,
    released: EventKey,
) {
    match cents {
        Some(cents) if cents > 0 => result.charges.push(CrewCharge {
            duty: duty.id(),
            rate_id: rate.id.clone(),
            rate_version: rate.version,
            leg: format!(
                "crew:{}:{}:{}:{}",
                duty.employee.serial(),
                duty.assignment,
                duty.assignment_version,
                kind
            ),
            kind,
            quantity_ms,
            cents,
            earned_at: released.t,
            earned_by: released,
        }),
        Some(_) => (), // An explicitly free component creates no open item.
        None => result.gaps.push(CrewPricingGap {
            duty: duty.id(),
            kind,
            reason: CrewGapReason::Overflow,
        }),
    }
}

/// Price factual, fully released duties through an inclusive observation tick.
///
/// Exact repeated inputs are idempotent. Conflicting identities, overlapping
/// employee duties and malformed events reject the complete call. Missing rates
/// and arithmetic overflow are scoped gaps; other priceable components remain
/// available. All output vectors have canonical employee/duty/component order.
/// The caller supplies the authenticated scenario and rate pin: this pure
/// function never infers wages, cash payments, or a legal payment schedule.
pub fn price_crew(
    duties: &[ActualDuty],
    rates: &[CrewPayRate],
    until: Tick,
) -> Result<CrewPricing, CrewPricingError> {
    let rates = normalize_rates(rates)?;
    let duties = normalize_duties(duties)?;
    let mut result = CrewPricing::default();
    for duty in duties.values() {
        if duty.reported_by.t > until {
            continue;
        }
        let Some(released) = duty.released_by.filter(|event| event.t <= until) else {
            result.pending.push(duty.id());
            continue;
        };
        let Some(rate) = rates.get(&duty.employee) else {
            result.gaps.push(CrewPricingGap {
                duty: duty.id(),
                kind: "duty".into(),
                reason: CrewGapReason::MissingRate,
            });
            continue;
        };
        component(
            &mut result,
            duty,
            rate,
            "start".into(),
            0,
            i64::try_from(rate.start_cents).ok(),
            released,
        );
        let mut quantities = BTreeMap::<&str, u64>::new();
        for row in &duty.activities {
            let elapsed = u64::try_from(i128::from(row.to.get()) - i128::from(row.from.get()))
                .map_err(|_| CrewPricingError::InvalidDuty {
                    duty: duty.id(),
                    reason: "activity duration is outside unsigned milliseconds",
                })?;
            let quantity = quantities.entry(&row.activity).or_default();
            *quantity = quantity
                .checked_add(elapsed)
                .ok_or(CrewPricingError::InvalidDuty {
                    duty: duty.id(),
                    reason: "activity duration sum overflow",
                })?;
        }
        for (activity, quantity) in quantities {
            let kind = format!("activity:{activity}");
            let Some(activity_rate) = rate.activities.iter().find(|row| row.activity == activity)
            else {
                result.gaps.push(CrewPricingGap {
                    duty: duty.id(),
                    kind,
                    reason: CrewGapReason::MissingActivityRate,
                });
                continue;
            };
            component(
                &mut result,
                duty,
                rate,
                kind,
                quantity,
                hourly_cents(quantity, activity_rate.cents_per_hour, rate.rounding),
                released,
            );
        }
    }
    Ok(result)
}
