//! Price the company's committed crew work without reusing proposal histories.
//! This adapter owns the kernel-to-ledger boundary; money stays out of replay.

use super::*;
use frr_crew::hos::synthetic::ActivityKind;
use frr_kernel::movement::{CrewCoverage, CrewDutyJournal};
use frr_ledger::crew::{
    ActivityRate, ActualActivity, ActualDuty, CrewPayRate, CrewPricing, PayRounding, price_crew,
};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Terms {
    rates: Vec<Rate>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Rate {
    employee: u64,
    id: String,
    version: u32,
    start_cents: u64,
    rounding: PayRounding,
    activities: Vec<Activity>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Activity {
    activity: ActivityKind,
    cents_per_hour: u64,
}

pub(in crate::run_freight) struct Actual<'a> {
    pub journals: &'a [CrewDutyJournal],
    pub coverage: &'a [CrewCoverage],
}

pub(super) struct Payroll {
    pub report: Value,
    pub cost_cents: i64,
    pub complete: bool,
    pub pending: bool,
}

fn name(activity: ActivityKind) -> &'static str {
    match activity {
        ActivityKind::Operating => "operating",
        ActivityKind::YardOrLocalWork => "yard_or_local_work",
        ActivityKind::Securement => "securement",
        ActivityKind::AdministrativeHandover => "administrative_handover",
        ActivityKind::OtherMandatoryService => "other_mandatory_service",
        ActivityKind::DeadheadToAssignment => "deadhead_to_assignment",
        ActivityKind::CarrierContact => "carrier_contact",
        ActivityKind::AwaitingRelief => "awaiting_relief",
        ActivityKind::AwaitingTransport => "awaiting_transport",
        ActivityKind::DeadheadTowardRelease => "deadhead_toward_release",
        ActivityKind::AwaitingAccommodation => "awaiting_accommodation",
        ActivityKind::InterimRelease => "interim_release",
        ActivityKind::Rest => "rest",
    }
}

impl Terms {
    pub(crate) fn rates(&self) -> Result<Vec<CrewPayRate>, String> {
        let registry = EntityKindRegistry::built_in().map_err(|e| e.to_string())?;
        let kind = registry.kind(8).map_err(|e| e.to_string())?;
        self.rates
            .iter()
            .map(|rate| {
                Ok(CrewPayRate {
                    employee: EntityKey::new_checked(kind, rate.employee)
                        .map_err(|e| e.to_string())?,
                    id: rate.id.clone(),
                    version: rate.version,
                    start_cents: rate.start_cents,
                    rounding: rate.rounding,
                    activities: rate
                        .activities
                        .iter()
                        .map(|row| ActivityRate {
                            activity: name(row.activity).into(),
                            cents_per_hour: row.cents_per_hour,
                        })
                        .collect(),
                })
            })
            .collect()
    }
}

/// Share the factual-duty boundary. Only the commercial journey calls
/// recognize and posts the resulting obligations to management.
pub(crate) fn price_duties(
    carrier: RailroadId,
    journals: &[CrewDutyJournal],
    assignments: &[CrewCoverage],
    rates: &[CrewPayRate],
    until: Tick,
) -> Result<CrewPricing, String> {
    let mut duties = Vec::new();
    for journal in journals {
        let coverage = assignments
            .iter()
            .find(|row| row.train == journal.train && row.assignment == journal.assignment)
            .ok_or("actual crew duty has no matching operating assignment")?;
        if journal.employee != coverage.engineer && journal.employee != coverage.conductor {
            return Err("actual crew duty does not belong to its assigned crew".into());
        }
        // A tenant's freight quote cannot make the host's employees into
        // the tenant's payroll. Haulage fees are a separate instrument.
        if coverage.operating_carrier != carrier {
            continue;
        }
        duties.push(ActualDuty {
            employee: journal.employee,
            train: journal.train,
            assignment: journal.assignment.id.get(),
            assignment_version: journal.assignment.version,
            reported_by: journal.reported_by,
            released_by: journal.released_by,
            activities: journal
                .closed
                .iter()
                .map(|row| ActualActivity {
                    activity: name(row.record.activity).into(),
                    from: row.record.from,
                    to: row.record.to,
                    opened_by: row.opened_by,
                    closed_by: row.closed_by,
                })
                .collect(),
        });
    }
    price_crew(&duties, rates, until).map_err(|e| e.to_string())
}

impl Terms {
    pub(super) fn recognize(
        &self,
        carrier: RailroadId,
        actual: Option<Actual<'_>>,
        until: Tick,
        recognized: &mut Vec<Recognition>,
    ) -> Result<Payroll, String> {
        let actual = actual.ok_or("crew pay requires executed physical crew duties")?;
        let pricing = price_duties(
            carrier,
            actual.journals,
            actual.coverage,
            &self.rates()?,
            until,
        )?;
        let mut total = 0_i64;
        for charge in &pricing.charges {
            total = total
                .checked_add(charge.cents)
                .ok_or("crew payroll exceeds management cents")?;
            recognized.push(Recognition {
                leg: charge.leg.clone(),
                party: format!("crew:{}", charge.duty.employee.serial()),
                family: "crew_pay".into(),
                at_ms: charge.earned_at.get(),
                cents: charge.cents.checked_neg().ok_or("crew payable overflow")?,
            });
        }
        let pending = !pricing.pending.is_empty();
        let complete = pricing.gaps.is_empty() && !pending;
        Ok(Payroll {
            cost_cents: total,
            complete,
            pending,
            report: json!({
                "scope": "actual_duties_of_the_commercial_carrier",
                "basis": "authored_synthetic_usd_rates",
                "recognition": "at_committed_final_release",
                "carrier": carrier,
                "as_of_ms": until,
                "recognized_cents": total,
                "complete_for_reported_duties": complete,
                "charges": pricing.charges,
                "pricing_gaps": pricing.gaps,
                "pending_duties": pricing.pending,
            }),
        })
    }
}
