//! Synthetic Shortline common-carrier notice fixture (§22.8, §27.10).
//!
//! One change supplies the complete contacts for its own rates or terms and
//! evidence of delivery of that specific change. The scenario determines the
//! kind of change. Publication alone supplies no evidence of personal delivery.

use frr_core::{
    key::PartyId,
    quantity::DurationMs,
    time::{CivilDate, ScenarioEpoch, Tick, TimeFault},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const DAY_MS: i64 = 86_400_000;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeChange {
    pub kind: ChangeKind,
    pub effective_ms: Tick,
    pub published_ms: Option<Tick>,
    pub contacts: Vec<Contact>,
    pub deliveries: Vec<Delivery>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    RateIncrease,
    /// Any service-term change, including one alongside a rate decrease.
    ServiceTerms,
    /// Decrease with unchanged service terms.
    RateDecrease,
    Contract,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contact {
    pub party: PartyId,
    pub kind: ContactKind,
    pub at_ms: Tick,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContactKind {
    Request,
    Shipment,
    Contract,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    pub party: PartyId,
    pub delivered_ms: Tick,
    pub method: Method,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    Written,
    Electronic,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct NoticeEvidence {
    pub allowed: bool,
    pub covered: bool,
    pub kind: ChangeKind,
    pub effective_ms: Tick,
    pub lookback_start_ms: Tick,
    pub released_ms: Tick,
    pub published_ms: Option<Tick>,
    pub recipients: Vec<Recipient>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Recipient {
    pub party: PartyId,
    pub qualified: bool,
    pub contact_kind: ContactKind,
    pub contact_ms: Tick,
    pub delivery: Option<Delivery>,
    pub eligible_ms: Option<Tick>,
    pub status: Status,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Timely,
    Missing,
    Late,
    OutsideWindow,
    Contract,
    Uncovered,
}

/// Preserve the UTC time of day and clip Feb 29 to Feb 28.
/// A fixed 365-day subtraction would lose a day across a leap year.
fn prior_year(epoch: ScenarioEpoch, at: Tick) -> Result<Tick, TimeFault> {
    let instant = epoch.at(at)?.get();
    let date = CivilDate::from_unix_day(instant.div_euclid(DAY_MS))?;
    let year = date.year().checked_sub(1).ok_or(TimeFault::Overflow)?;
    let day = if (date.month(), date.day()) == (2, 29) {
        28
    } else {
        date.day()
    };
    let prior = CivilDate::new(year, date.month(), day)?.start_of_day()?;
    epoch.tick_at(prior.checked_add(DurationMs::new(instant.rem_euclid(DAY_MS) as u64))?)
}

impl NoticeChange {
    /// Check the proposed effective instant with only evidence visible by the
    /// release tick. Waiting longer to release cannot cure a premature change.
    pub fn evaluate(
        &self,
        epoch: ScenarioEpoch,
        released_ms: Tick,
    ) -> Result<NoticeEvidence, TimeFault> {
        let covered = matches!(
            self.kind,
            ChangeKind::RateIncrease | ChangeKind::ServiceTerms
        );
        let start = prior_year(epoch, self.effective_ms)?;
        let qualifies = |c: &Contact| {
            covered
                && c.kind != ContactKind::Contract
                && (start..self.effective_ms).contains(&c.at_ms)
        };

        // Select one witness per party. Retain the latest qualifying reason
        // even when the same party subsequently arranged contract traffic.
        let rank = |c: &Contact| (qualifies(c), c.at_ms, c.kind);
        let mut contacts = BTreeMap::<PartyId, Contact>::new();
        for &c in self.contacts.iter().filter(|c| c.at_ms <= released_ms) {
            let prior = contacts.entry(c.party).or_insert(c);
            if rank(&c) > rank(prior) {
                *prior = c;
            }
        }
        let mut deliveries = BTreeMap::<PartyId, Delivery>::new();
        for &d in self
            .deliveries
            .iter()
            .filter(|d| d.delivered_ms <= released_ms)
        {
            let prior = deliveries.entry(d.party).or_insert(d);
            *prior = d.min(*prior);
        }

        let mut allowed = self.effective_ms <= released_ms;
        let mut recipients = Vec::with_capacity(contacts.len());
        for (party, c) in contacts {
            let qualified = qualifies(&c);
            let delivery = deliveries.get(&party).copied();
            let eligible_ms = delivery
                .filter(|_| qualified)
                .map(|d| {
                    d.delivered_ms
                        .checked_add(DurationMs::new(20 * DAY_MS as u64))
                })
                .transpose()?;
            let status = if !covered {
                Status::Uncovered
            } else if c.kind == ContactKind::Contract {
                Status::Contract
            } else if !qualified {
                Status::OutsideWindow
            } else {
                match eligible_ms {
                    Some(at) if at <= self.effective_ms => Status::Timely,
                    Some(_) => Status::Late,
                    None => Status::Missing,
                }
            };
            allowed &= !qualified || status == Status::Timely;
            recipients.push(Recipient {
                party,
                qualified,
                contact_kind: c.kind,
                contact_ms: c.at_ms,
                delivery,
                eligible_ms,
                status,
            });
        }
        Ok(NoticeEvidence {
            allowed,
            covered,
            kind: self.kind,
            effective_ms: self.effective_ms,
            lookback_start_ms: start,
            released_ms,
            published_ms: self.published_ms.filter(|at| *at <= released_ms),
            recipients,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frr_core::Digest;

    fn epoch(year: i32, month: u8, day: u8) -> ScenarioEpoch {
        ScenarioEpoch::new(
            CivilDate::new(year, month, day)
                .unwrap()
                .start_of_day()
                .unwrap(),
            Digest::hash(b"synthetic UTC"),
        )
    }

    fn change() -> NoticeChange {
        serde_json::from_str(
            r#"{
            "kind":"rate_increase","effective_ms":0,"published_ms":-3000000000,
            "contacts":[
                {"party":17,"kind":"request","at_ms":-2500000000},
                {"party":18,"kind":"shipment","at_ms":-35000000000},
                {"party":19,"kind":"contract","at_ms":-2500000000}
            ],
            "deliveries":[{"party":17,"method":"electronic","delivered_ms":-1728000000}]
        }"#,
        )
        .unwrap()
    }

    fn check(change: &NoticeChange) -> NoticeEvidence {
        change.evaluate(epoch(2026, 11, 30), Tick::ZERO).unwrap()
    }

    #[test]
    fn notice_11101c_recipients() {
        let mut row = change();
        let evidence = check(&row);
        assert!(evidence.covered && evidence.allowed);
        let recipients = evidence.recipients;
        assert_eq!(recipients[0].status, Status::Timely);
        assert_eq!(recipients[0].eligible_ms, Some(Tick::ZERO));
        assert_eq!(recipients[1].status, Status::OutsideWindow);
        assert_eq!(recipients[2].status, Status::Contract);
        row.deliveries[0].delivered_ms = Tick::new(-20 * DAY_MS + 1);
        assert!(!check(&row).allowed, "one millisecond short");
        assert_eq!(check(&row).recipients[0].status, Status::Late);
        // Releasing the offer later cannot make the original date valid.
        assert!(
            !row.evaluate(epoch(2026, 11, 30), Tick::new(1))
                .unwrap()
                .allowed
        );
        row.effective_ms = Tick::new(1);
        assert!(!check(&row).allowed, "not yet effective");
        assert!(
            row.evaluate(epoch(2026, 11, 30), Tick::new(1))
                .unwrap()
                .allowed
        );
    }

    #[test]
    fn staggered_deliveries_and_contract_traffic() {
        let mut row = change();
        row.kind = ChangeKind::ServiceTerms;
        row.contacts[1].at_ms = Tick::new(-30 * DAY_MS);
        row.contacts.push(Contact {
            kind: ContactKind::Contract,
            at_ms: Tick::new(-1),
            ..row.contacts[0]
        });
        row.deliveries.push(Delivery {
            party: row.contacts[1].party,
            method: Method::Written,
            delivered_ms: Tick::new(-19 * DAY_MS),
        });
        let evidence = check(&row);
        assert!(!evidence.allowed);
        assert_eq!(evidence.recipients[0].status, Status::Timely);
        assert_eq!(evidence.recipients[1].status, Status::Late);
        row.deliveries.push(Delivery {
            delivered_ms: Tick::new(-21 * DAY_MS),
            ..row.deliveries[1]
        });
        let corrected = check(&row);
        assert!(corrected.allowed);
        row.deliveries.reverse();
        row.contacts.reverse();
        assert_eq!(
            check(&row),
            corrected,
            "first delivery governs, independent of input order"
        );
    }

    #[test]
    fn publication_and_future_delivery_cannot_supply_notice() {
        let mut row = change();
        row.deliveries[0].delivered_ms = Tick::new(1);
        let result = check(&row);
        assert!(!result.allowed);
        assert_eq!(result.recipients[0].status, Status::Missing);
        assert_eq!(result.recipients[0].delivery, None);
        row.deliveries.clear();
        assert_eq!(check(&row), result);
        for kind in [ChangeKind::RateDecrease, ChangeKind::Contract] {
            row.kind = kind;
            let evidence = check(&row);
            assert!(!evidence.covered && evidence.allowed);
        }
    }

    #[test]
    fn prior_twelve_months_are_half_open_and_include_leap_days() {
        for (year, month, day, span) in [(2024, 3, 1, 366), (2024, 2, 29, 366), (2025, 3, 1, 365)] {
            let mut row = change();
            row.effective_ms = Tick::new(123);
            let start = 123 - span * DAY_MS;
            row.contacts[0].at_ms = Tick::new(start);
            row.contacts[1].at_ms = Tick::new(start - 1);
            row.contacts[2].kind = ContactKind::Request;
            row.contacts[2].at_ms = row.effective_ms;
            let evidence = row
                .evaluate(epoch(year, month, day), row.effective_ms)
                .unwrap();
            assert_eq!(evidence.lookback_start_ms, Tick::new(start));
            assert_eq!(
                evidence
                    .recipients
                    .iter()
                    .map(|r| r.qualified)
                    .collect::<Vec<_>>(),
                [true, false, false]
            );
        }
    }

    #[test]
    fn time_overflow_cannot_admit_a_change() {
        let mut row = change();
        row.effective_ms = Tick::new(i64::MAX);
        assert_eq!(
            row.evaluate(epoch(2026, 11, 30), row.effective_ms),
            Err(TimeFault::Overflow)
        );
    }
}
