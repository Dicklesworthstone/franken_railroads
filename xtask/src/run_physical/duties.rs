//! Actual labor on a two-train physical replay. A proposed call is never
//! elapsed time. Only closed employee intervals contribute to the clock,
//! and the ledger only earns a component at its committed final release.
use crate::run_freight::{CrewPayTerms, price_duties};
use frr_core::{Digest, time::Tick};
use frr_crew::hos::synthetic::ActivityKind;
use frr_kernel::movement::{CrewDutyAudit, CrewDutyJournal, MovementReplay, MovementReport};
use frr_ledger::crew::{CrewPayRate, CrewPricing, price_crew};
use serde::Serialize;
use serde_json::{Value, json};
use std::{fs::File, io::Read, path::Path};

pub(crate) struct RateCard {
    pub digest: Digest,
    pub bytes: u64,
    pub rates: Vec<CrewPayRate>,
}

// The same immutable rates are shared across admitted workers. Resolve
// conflicting IDs even when the cursor precedes the first employee report.
pub(crate) fn read(path: &Path) -> Result<RateCard, String> {
    const LIMIT: u64 = 1 << 20;
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err(format!("crew pay needs a regular file: {}", path.display()));
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take(LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("read crew pay {}: {e}", path.display()))?;
    if bytes.len() as u64 > LIMIT {
        return Err(format!("crew pay input exceeds {LIMIT} bytes"));
    }
    let terms: CrewPayTerms =
        serde_json::from_slice(&bytes).map_err(|e| format!("crew pay card: {e}"))?;
    let rates = terms.rates()?;
    price_crew(&[], &rates, Tick::new(0)).map_err(|e| e.to_string())?;
    Ok(RateCard {
        digest: Digest::hash(&bytes),
        bytes: bytes.len() as u64,
        rates,
    })
}

#[derive(Serialize)]
pub(crate) struct Actual {
    pub summary: Value,
    pub journals: Vec<CrewDutyJournal>,
    pub transition_audits: Vec<CrewDutyAudit>,
    pub pricing: Option<CrewPricing>,
}

pub(crate) fn actual(
    replay: &MovementReplay,
    report: &MovementReport,
    card: Option<&RateCard>,
) -> Result<Option<Actual>, String> {
    let Some(journals) = replay.crew_duty_journals().map_err(|e| e.to_string())? else {
        if card.is_some() {
            return Err("crew pay without executed work".into());
        }
        return Ok(None);
    };
    let audits = replay
        .crew_duty_audits()
        .map_err(|e| e.to_string())?
        .ok_or("missing crew transition audits")?;
    let assignments = replay.crew_coverage();
    let carrier = assignments
        .first()
        .ok_or("missing operating crew")?
        .operating_carrier;
    if assignments.len() != 2 || assignments.iter().any(|a| a.operating_carrier != carrier) {
        return Err("expected two fixed crews for one operating carrier".into());
    }
    let expected = 2 * assignments.len();
    let released = journals.iter().filter(|j| j.released_by.is_some()).count();
    if journals.len() > expected || (report.pending == 0 && released != expected) {
        return Err("physical replay lost a crew release".into());
    }
    // Four employees times at most four intervals spanning signed ticks.
    // Sum in u128 so an aggregate is lossless even above the u64 limit.
    let mut time = [0u128; 4];
    for row in journals.iter().flat_map(|j| &j.closed) {
        let i = match row.record.activity {
            ActivityKind::OtherMandatoryService => 0,
            ActivityKind::Operating => 1,
            ActivityKind::Securement => 2,
            ActivityKind::AdministrativeHandover => 3,
            _ => return Err("unsupported meet duty activity".into()),
        };
        let span = i128::from(row.record.to.get()) - i128::from(row.record.from.get());
        time[i] += u128::try_from(span).map_err(|_| "reversed crew activity")?;
    }
    let frontier = report.frontier;
    let pricing = card
        .map(|terms| {
            // Filter only after validating the entire rate card. This keeps an
            // unused rate from being copied into each checkpoint or summary.
            let rates = terms
                .rates
                .iter()
                .filter(|r| {
                    assignments
                        .iter()
                        .any(|a| a.engineer == r.employee || a.conductor == r.employee)
                })
                .cloned()
                .collect::<Vec<_>>();
            price_duties(
                carrier,
                &journals,
                assignments,
                &rates,
                frontier.map_or(Tick::new(i64::MIN), |k| k.t),
            )
        })
        .transpose()?;
    let pay = pricing.as_ref().zip(card).map(|(p, card)| {
        let known: i128 = p.charges.iter().map(|c| i128::from(c.cents)).sum();
        let complete = released == expected && p.gaps.is_empty() && p.pending.is_empty();
        json!({
            "rates_digest":card.digest,"basis":"synthetic_usd_at_final_release",
            "known_component_cents":known.to_string(),
            "complete_cost_cents":complete.then(||known.to_string()),
            "pending_duties":p.pending.len(),"pricing_gaps":p.gaps.len(),
            "components":p.charges.len()
        })
    });
    let summary = json!({
        "operating_carrier":carrier, "as_of":frontier,
        "expected":expected, "reported":journals.len(), "released":released,
        "open":journals.len()-released, "unreported":expected-journals.len(),
        "closed_employee_ms":time.iter().sum::<u128>().to_string(),
        "closed_ms_by_activity":{
            "other_mandatory_service":time[0].to_string(),"operating":time[1].to_string(),
            "securement":time[2].to_string(),"administrative_handover":time[3].to_string()
        },
        "transition_checks":audits.len(),
        "checks_with_violation":audits.iter().filter(|a|a.report.has_violation()).count(),
        "checks_with_incomplete_history":audits.iter().filter(|a|!a.report.incomplete_history.is_empty()).count(),
        "pay":pay
    });
    Ok(Some(Actual {
        summary,
        journals,
        transition_audits: audits,
        pricing,
    }))
}
