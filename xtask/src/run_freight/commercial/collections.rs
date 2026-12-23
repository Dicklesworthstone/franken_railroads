//! Explicit synthetic payer actions. There is no default remittance for an
//! earned charge. The same instruction follows the car through a rebooking.
use super::{Program, Resolved};
use frr_core::{quantity::DurationMs, time::Tick};
use frr_econ::{
    billing::{CommercialTrigger, charge_leg},
    pricing::ChargeCode,
};
use frr_ledger::{Management, Settlement};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{borrow::Cow, collections::BTreeSet};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Instruction {
    leg: String,
    cents: i64,
    pay_after_ms: DurationMs,
    apply_after_ms: DurationMs,
}

impl Instruction {
    fn transfer(&self) -> String {
        format!("receipt:{}", self.leg)
    }

    fn application(&self) -> String {
        format!("apply:{}", self.leg)
    }

    fn times(&self, earned: Tick) -> Result<(Tick, Tick), String> {
        let moved = earned
            .checked_add(self.pay_after_ms)
            .map_err(|e| format!("receipt for {}: {e}", self.leg))?;
        let applied = moved
            .checked_add(self.apply_after_ms)
            .map_err(|e| format!("application for {}: {e}", self.leg))?;
        Ok((moved, applied))
    }
}

pub(super) fn validate(program: &mut Program, resolved: &Resolved) -> Result<(), String> {
    if program.collections.is_empty() {
        return Ok(());
    }
    // Derive possible references from the same accepted loads as invoicing.
    // Contingent services still need actual evidence before any money moves.
    let mut quoted = BTreeSet::new();
    let opening = program
        .loads
        .iter()
        .map(|load| (load.car, &resolved.records[&(load.shipper, load.request)]));
    let later = resolved
        .return_car
        .into_iter()
        .flat_map(|car| resolved.returns.values().map(move |record| (car, record)));
    for (car, record) in opening.chain(later) {
        let card = &program.offers[resolved.rates[&record.quote.rfq.id]].rate;
        let mut admit = |code| {
            quoted.insert(charge_leg(record, car, code));
        };
        if card.linehaul.is_some() {
            admit(ChargeCode::Linehaul);
        }
        if card.fuel.is_some() {
            admit(ChargeCode::Fuel);
        }
        if card.demurrage.is_some() {
            admit(ChargeCode::Demurrage);
        }
        for term in &card.accessorials {
            admit(term.kind.into());
        }
    }
    program
        .collections
        .sort_unstable_by(|a, b| a.leg.cmp(&b.leg));
    validate_sources(
        &program.collections,
        &quoted,
        &program.management.settlements,
    )
}

// Reserve both identities even for future settlements. The ledger treats an
// identical retransmission as a retry, which would hide two distinct sources.
fn validate_sources(
    instructions: &[Instruction],
    quoted: &BTreeSet<String>,
    manual: &[Settlement],
) -> Result<(), String> {
    let mut legs = BTreeSet::new();
    let mut transfers = BTreeSet::new();
    let mut applications = BTreeSet::new();
    for action in instructions {
        if !quoted.contains(&action.leg) {
            return Err(format!("collection needs a quoted leg: {}", action.leg));
        }
        if action.cents <= 0 {
            return Err(format!("collection must be positive for {}", action.leg));
        }
        if !legs.insert(&action.leg) {
            return Err(format!("duplicate collection for {}", action.leg));
        }
        transfers.insert(action.transfer());
        applications.insert(action.application());
    }
    for row in manual {
        let overlap = match row {
            Settlement::CashMoved { transfer, .. } => transfers.contains(transfer),
            Settlement::CashApplied {
                id, transfer, leg, ..
            } => legs.contains(leg) || transfers.contains(transfer) || applications.contains(id),
            Settlement::WriteOff { id, leg, .. } => legs.contains(leg) || applications.contains(id),
            Settlement::Correction {
                id, reverses, leg, ..
            } => legs.contains(leg) || applications.contains(id) || applications.contains(reverses),
        };
        if overlap {
            return Err(format!(
                "manual settlement conflicts with collection: {row:?}"
            ));
        }
    }
    Ok(())
}

/// The ledger filters the scheduled movements at its inclusive cut. Keep
/// future dates out of the published trace, including the unapplied interval.
pub(super) fn realize(
    instructions: &[Instruction],
    charges: &[CommercialTrigger],
    until: Tick,
    ledger: &mut Cow<'_, Management>,
) -> Result<Vec<Value>, String> {
    let mut trace = Vec::new();
    if instructions.is_empty() {
        return Ok(trace);
    }
    for charge in charges {
        let Ok(i) = instructions.binary_search_by(|a| a.leg.cmp(&charge.leg)) else {
            continue;
        };
        let action = &instructions[i];
        let cents = action.cents;
        if cents.unsigned_abs() > charge.line.amount_cents {
            return Err(format!(
                "collection exceeds earned amount for {}",
                charge.leg
            ));
        }
        let (moved, applied) = action.times(charge.earned_ms)?;
        let transfer = action.transfer();
        let id = action.application();
        let settlements = &mut ledger.to_mut().settlements;
        settlements.push(Settlement::CashMoved {
            transfer: transfer.clone(),
            party: charge.payer.get().to_string(),
            at_ms: moved.get(),
            cents,
        });
        settlements.push(Settlement::CashApplied {
            id: id.clone(),
            transfer: transfer.clone(),
            leg: charge.leg.clone(),
            at_ms: applied.get(),
            cents,
        });
        trace.push(json!({
            "leg": charge.leg, "charge": charge.charge, "payer": charge.payer,
            "earned_ms": charge.earned_ms, "instructed_cents": cents,
            "transfer": (moved <= until).then_some(transfer),
            "received_ms": (moved <= until).then_some(moved),
            "application": (applied <= until).then_some(id),
            "applied_ms": (applied <= until).then_some(applied),
        }));
    }
    Ok(trace)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instruction() -> Instruction {
        Instruction {
            leg: "1:17:8:2:linehaul".into(),
            cents: 100_000,
            pay_after_ms: DurationMs::ZERO,
            apply_after_ms: DurationMs::ZERO,
        }
    }

    #[test]
    fn only_one_positive_instruction_per_quoted_leg() {
        let quoted = BTreeSet::from([instruction().leg]);
        let validate = |rows: &[Instruction]| validate_sources(rows, &quoted, &[]);
        validate(&[instruction()]).unwrap();
        let duplicate = validate(&[instruction(), instruction()]).unwrap_err();
        assert!(duplicate.contains("duplicate collection"), "{duplicate}");
        for cents in [0, -1, i64::MIN] {
            let error = validate(&[Instruction {
                cents,
                ..instruction()
            }])
            .unwrap_err();
            assert!(error.contains("positive"), "{error}");
        }
        for leg in ["1:18:8:2:linehaul", "1:17:8:3:linehaul", "1:17:8:2:storage"] {
            let error = validate(&[Instruction {
                leg: leg.into(),
                ..instruction()
            }])
            .unwrap_err();
            assert!(
                error.contains("quoted leg") && error.contains(leg),
                "{error}"
            );
        }
        eprintln!(
            "rejected duplicate, zero, negative and unbound payer/car/component instructions"
        );
    }

    #[test]
    fn future_manual_settlements_cannot_reuse_collection_sources() {
        use Settlement::*;
        let action = instruction();
        let quoted = BTreeSet::from([action.leg.clone()]);
        let validate = |row| validate_sources(std::slice::from_ref(&action), &quoted, &[row]);
        let at_ms = i64::MAX;
        let other = "1:17:8:1:linehaul";
        validate(CashMoved {
            transfer: "mill".into(),
            party: "17".into(),
            at_ms,
            cents: 80000,
        })
        .unwrap();
        for row in [
            CashMoved {
                transfer: action.transfer(),
                party: "17".into(),
                at_ms,
                cents: action.cents,
            },
            CashApplied {
                id: "a".into(),
                transfer: action.transfer(),
                leg: other.into(),
                at_ms,
                cents: 1,
            },
            CashApplied {
                id: "b".into(),
                transfer: "mill".into(),
                leg: action.leg.clone(),
                at_ms,
                cents: 1,
            },
            WriteOff {
                id: action.application(),
                leg: other.into(),
                approval: "ok".into(),
                at_ms,
                cents: 1,
            },
            WriteOff {
                id: "c".into(),
                leg: action.leg.clone(),
                approval: "ok".into(),
                at_ms,
                cents: 1,
            },
            Correction {
                id: "d".into(),
                reverses: action.application(),
                leg: other.into(),
                at_ms,
                cents: 1,
            },
        ] {
            let error = validate(row).unwrap_err();
            eprintln!("{error}");
            assert!(error.contains("manual settlement conflicts"));
        }
    }

    #[test]
    fn both_clocks_are_checked_even_at_the_last_tick() {
        let mut action = instruction();
        let end = Tick::new(i64::MAX);
        assert_eq!(action.times(end), Ok((end, end)));
        action.apply_after_ms = DurationMs::new(1);
        let error = action.times(end).unwrap_err();
        assert!(
            error.starts_with("application") && error.contains("overflow"),
            "{error}"
        );
        action.pay_after_ms = DurationMs::new(u64::MAX);
        let error = action.times(Tick::new(0)).unwrap_err();
        assert!(
            error.starts_with("receipt") && error.contains("overflow"),
            "{error}"
        );
        eprintln!("zero lag at i64::MAX and independent receipt and application overflows checked");
    }
}
