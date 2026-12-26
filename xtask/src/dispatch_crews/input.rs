//! Shared Shortline translation from authored crew evidence into a factual roster.
use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry, RailroadId},
    service::AssignmentRef,
    time::{Tick, TickInterval},
};
use frr_crew::{
    hos::synthetic::{
        ActivityKind, ActivityRecord, DutyHistory, DutyProposal, HistoryBasis, HosRegime,
        RollingCap, StartKind,
    },
    roster::{Certification, CrewJob, Employee, Roster, TerritoryQualification},
};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CrewRoster {
    regimes: Vec<Rule>,
    employees: Vec<Person>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    id: u32,
    version: u32,
    minimum_rest_ms: u64,
    max_tour_duty_ms: u64,
    rolling: Option<RollingCap>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Person {
    employee: u64,
    /// Authored membership of the operating carriers' crew boards. This is
    /// independent of craft certification and does not reset duty history.
    #[serde(default = "frr_crew::roster::default_operating_carriers")]
    operating_carriers: Vec<RailroadId>,
    terminal: u32,
    board_rank: u32,
    certificates: Vec<Certification>,
    territories: Vec<TerritoryQualification>,
    #[serde(default)]
    mark_off: Vec<TickInterval>,
    #[serde(default)]
    rest_windows: Vec<TickInterval>,
    history: History,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    basis: Basis,
    from_ms: i64,
    through_ms: i64,
    records: Vec<ActivityRecord>,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Basis {
    Missing,
    Observed,
    DeclaredRested,
}

impl CrewRoster {
    pub(crate) fn facts(self, scenario: Digest) -> Result<(Vec<Employee>, Vec<HosRegime>), String> {
        let mut regime_ids = BTreeSet::new();
        if self.regimes.is_empty() {
            return Err("crew scenario requires at least one authored regime".into());
        }
        let mut regimes = self
            .regimes
            .into_iter()
            .map(|r| {
                if !regime_ids.insert(r.id) {
                    return Err(format!("duplicate crew regime {}", r.id));
                }
                Ok(HosRegime {
                    scenario,
                    id: r.id,
                    version: r.version,
                    minimum_rest_ms: r.minimum_rest_ms,
                    max_tour_duty_ms: r.max_tour_duty_ms,
                    rolling: r.rolling,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        regimes.sort_by_key(|r| r.id);
        for regime in &regimes {
            frr_crew::plan::validate_regime(regime)
                .map_err(|fault| format!("invalid crew regime {}: {fault:?}", regime.id))?;
        }
        let kind = EntityKindRegistry::built_in()
            .and_then(|r| r.kind(8))
            .map_err(|e| e.to_string())?;
        let employees = self
            .employees
            .into_iter()
            .map(|row| {
                let id = EntityKey::new_checked(kind, row.employee).map_err(|e| e.to_string())?;
                let history = DutyHistory {
                    employee: id,
                    basis: match row.history.basis {
                        Basis::Missing => HistoryBasis::Missing,
                        Basis::Observed => HistoryBasis::Observed,
                        Basis::DeclaredRested => HistoryBasis::DeclaredRested { scenario },
                    },
                    from: Tick::new(row.history.from_ms),
                    through: Tick::new(row.history.through_ms),
                    records: row.history.records,
                };
                Ok(Employee {
                    id,
                    operating_carriers: row.operating_carriers,
                    terminal: row.terminal,
                    board_rank: row.board_rank,
                    certificates: row.certificates,
                    territories: row.territories,
                    mark_off: row.mark_off,
                    rest_windows: row.rest_windows,
                    history,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok((employees, regimes))
    }
    pub(crate) fn build(self, scenario: Digest) -> Result<(Roster, Vec<HosRegime>), String> {
        let (employees, regimes) = self.facts(scenario)?;
        Ok((Roster::new(employees).map_err(|e| e.to_string())?, regimes))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CallTerms {
    pub(crate) territories: Vec<u32>,
    pub(crate) jurisdictions: Vec<u32>,
    call_before_ms: u64,
    lead_ms: u64,
    prepare_ms: u64,
    securement_ms: u64,
    handover_ms: u64,
}

impl CallTerms {
    /// Validate authored terms even when a declared service never receives cars.
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.securement_ms == 0 {
            return Err("crew job needs positive operating and securement times".into());
        }
        Ok(())
    }

    /// Bind crew duty to the full occurrence, including the terminal ends outside a block.
    pub(crate) fn job(
        &self,
        id: AssignmentRef,
        origin: u32,
        destination: u32,
        depart: Tick,
        finish: Tick,
    ) -> Result<CrewJob, String> {
        self.job_with_wait(id, origin, destination, depart, depart, finish)
    }

    /// Keep the original call and report times when traffic delays departure.
    /// Waiting after reporting remains mandatory service in the same duty tour.
    pub(crate) fn job_with_wait(
        &self,
        id: AssignmentRef,
        origin: u32,
        destination: u32,
        requested_depart: Tick,
        actual_depart: Tick,
        finish: Tick,
    ) -> Result<CrewJob, String> {
        let shift = |at: Tick, offset: i128| {
            i64::try_from(i128::from(at.get()) + offset)
                .map(Tick::new)
                .map_err(|_| "crew duty exceeds scenario clock".to_owned())
        };
        if requested_depart > actual_depart {
            return Err("crew job cannot depart before its requested departure".into());
        }
        self.validate()?;
        if actual_depart >= finish {
            return Err("crew job needs positive operating and securement times".into());
        }
        let report = shift(requested_depart, -i128::from(self.prepare_ms))?;
        let call_at = shift(report, -i128::from(self.call_before_ms))?;
        let secure = shift(finish, i128::from(self.securement_ms))?;
        let release = shift(secure, i128::from(self.handover_ms))?;
        let mut suffix = Vec::new();
        for (from, to, activity) in [
            (report, actual_depart, ActivityKind::OtherMandatoryService),
            (actual_depart, finish, ActivityKind::Operating),
            (finish, secure, ActivityKind::Securement),
            (secure, release, ActivityKind::AdministrativeHandover),
        ] {
            if from < to {
                suffix.push(ActivityRecord { from, to, activity });
            }
        }
        Ok(CrewJob {
            id,
            operating_carrier: frr_crew::roster::default_operating_carrier(),
            origin,
            destination,
            territories: self.territories.clone(),
            jurisdictions: self.jurisdictions.clone(),
            call_at,
            lead_ms: self.lead_ms,
            duty: DutyProposal {
                start: StartKind::Report,
                suffix,
            },
        })
    }
}
