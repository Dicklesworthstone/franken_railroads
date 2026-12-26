//! Operator audit of declared factual employee journals in a synthetic scenario.
use frr_core::{
    key::{EntityKey, EntityKindRegistry},
    time::Tick,
};
use frr_crew::{
    hos::synthetic::{ActivityRecord, DutyHistory, HistoryBasis, HosRegime},
    verify::{ActualDuty, VerifyReport, verify},
};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, process::ExitCode};

const USAGE: &str = "cargo xtask audit-crew-duty --scenario <facts.json>";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    schema_version: u32,
    regime: HosRegime,
    employees: Vec<EmployeeFacts>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmployeeFacts {
    employee_serial: u64,
    history: History,
    actual: ActualDuty,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    from: Tick,
    through: Tick,
    basis: HistoryBasis,
    records: Vec<ActivityRecord>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    WithinLimits,
    Violation,
    InsufficientEvidence,
}

#[derive(Serialize)]
struct Audit {
    scope: &'static str,
    scenario: frr_core::Digest,
    regime_id: u32,
    regime_version: u32,
    status: Status,
    employees: Vec<EmployeeAudit>,
}

#[derive(Serialize)]
struct EmployeeAudit {
    employee_serial: u64,
    evidence_cut: Tick,
    status: Status,
    report: VerifyReport,
}

fn audit(bytes: &[u8]) -> Result<Audit, String> {
    let mut input: Input = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if input.schema_version != 1 {
        return Err(format!(
            "unsupported crew audit schema {}",
            input.schema_version
        ));
    }
    if input.employees.is_empty() {
        return Err("at least one employee journal is required".into());
    }
    input.employees.sort_by_key(|e| e.employee_serial);
    if let Some(pair) = input
        .employees
        .windows(2)
        .find(|pair| pair[0].employee_serial == pair[1].employee_serial)
    {
        return Err(format!(
            "duplicate employee serial {}",
            pair[0].employee_serial
        ));
    }
    let registry = EntityKindRegistry::built_in().map_err(|e| e.to_string())?;
    let code = registry
        .records()
        .find(|k| k.name == "Employee")
        .ok_or("Employee kind is absent from registry")?
        .code;
    let kind = registry.kind(code).map_err(|e| e.to_string())?;
    let mut employees = Vec::with_capacity(input.employees.len());
    let mut finding = false;
    let mut unknown = false;
    for facts in input.employees {
        let key = EntityKey::new_checked(kind, facts.employee_serial).map_err(|e| e.to_string())?;
        let h = facts.history;
        let history = DutyHistory {
            employee: key,
            from: h.from,
            through: h.through,
            basis: h.basis,
            records: h.records,
        };
        let report = verify(key, &history, &facts.actual, &input.regime).map_err(|reason| {
            format!(
                "employee {} has invalid duty inputs: {reason:?}",
                facts.employee_serial
            )
        })?;
        let status = if report.has_violation() {
            finding = true;
            Status::Violation
        } else if !report.incomplete_history.is_empty() {
            unknown = true;
            Status::InsufficientEvidence
        } else {
            Status::WithinLimits
        };
        employees.push(EmployeeAudit {
            employee_serial: facts.employee_serial,
            evidence_cut: facts.actual.through,
            status,
            report,
        });
    }
    Ok(Audit {
        scope: "authored_synthetic_duty",
        scenario: input.regime.scenario,
        regime_id: input.regime.id,
        regime_version: input.regime.version,
        status: if finding {
            Status::Violation
        } else if unknown {
            Status::InsufficientEvidence
        } else {
            Status::WithinLimits
        },
        employees,
    })
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [arg] if arg=="--help" || arg=="-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let [flag, path] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    };
    if flag != "--scenario" {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    }
    let path = Path::new(path);
    let result = fs::read(path)
        .map_err(|e| e.to_string())
        .and_then(|bytes| audit(&bytes));
    match result {
        Ok(report) => {
            let clear = matches!(report.status, Status::WithinLimits);
            match serde_json::to_string_pretty(&report) {
                Ok(json) => println!("{json}"),
                Err(error) => {
                    eprintln!("audit-crew-duty: {error}");
                    return ExitCode::FAILURE;
                }
            }
            if clear {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("audit-crew-duty {}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FACTS: &str = include_str!("../../fixtures/crew/actual_duty_audit.json");

    #[test]
    fn legal_open_work_at_the_limit_and_missing_history_have_distinct_results() {
        let mut input: serde_json::Value = serde_json::from_str(FACTS).unwrap();
        input["employees"][1]["actual"]["through"] = 6.into();
        let control = audit(&serde_json::to_vec(&input).unwrap()).unwrap();
        assert!(matches!(control.status, Status::WithinLimits));
        input["employees"][1]["history"]["basis"] = "missing".into();
        let missing = audit(&serde_json::to_vec(&input).unwrap()).unwrap();
        assert!(matches!(missing.status, Status::InsufficientEvidence));
        assert!(!missing.employees[1].report.incomplete_history.is_empty());
        input["employees"][1]["actual"]["through"] = 9.into();
        let mixed = audit(&serde_json::to_vec(&input).unwrap()).unwrap();
        assert!(matches!(mixed.status, Status::Violation));
        assert!(matches!(mixed.employees[1].status, Status::Violation));
        assert!(!mixed.employees[1].report.incomplete_history.is_empty());
        assert_eq!(mixed.employees[1].report.violations.len(), 2);
        input["employees"][1]["employee_serial"] = 1.into();
        assert!(
            matches!(audit(&serde_json::to_vec(&input).unwrap()),Err(message) if message.contains("duplicate employee"))
        );
    }
}
