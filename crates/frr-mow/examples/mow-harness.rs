//! Dev-only scripted Train Sheet grants over a synthetic rail segment.
#[path = "../tests/support/mod.rs"]
pub mod support;

use frr_core::key::Phase;
use frr_mow::{
    desk::{Candidate, propose},
    *,
};
use serde_json::{Value, json};
use std::{fs, io::Write, path::Path};
use support::{Scenario, event, t};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    file.write_all(bytes)?;
    Ok(())
}

fn proposed(s: &Scenario) -> Result<(Possessions, Value)> {
    let report = s.report();
    let proposal = propose(t(s.propose_at), &report, &s.window(), true)
        .map_err(|e| format!("policy {e:?}"))?;
    let window = proposal.proposal.ok_or("desk proposed no work")?;
    let program = s.program();
    program
        .validate(std::slice::from_ref(&window))
        .map_err(|e| format!("program {e:?}"))?;
    let digest = window.digest();
    let mut d = Possessions::default();
    d.propose(event(s.propose_at, s.id(), Phase::Decision), window)
        .map_err(|e| format!("proposal {e:?}"))?;
    let value = json!({"proposal_digest":digest,"program":program.id.digest(),"policy":proposal.policy,"prior":proposal.prior,
        "asset":report.asset.get(),"mapping":report.network.root,
        "proposed":matches!(d.state(s.id()),Some(WindowState::Proposed)),
        "spot_repair":proposal.choice==Candidate::SpotRepair,"alternatives":proposal.alternatives.len()});
    Ok((d, value))
}

fn realized(s: &Scenario) -> Result<Value> {
    let (mut d, proposal) = proposed(s)?;
    let id = s.id();
    let grant = s.grant();
    let work = s.completion(s.area());
    let completed = work.intervention.work;
    d.commit(id, grant.at, Change::Grant(grant))
        .map_err(|e| format!("grant {e:?}"))?;
    d.commit(
        id,
        event(s.start_at, id, Phase::InfraChange),
        Change::Start(s.permit().possession),
    )
    .map_err(|e| format!("start {e:?}"))?;
    d.record_attempt(s.attempt())
        .map_err(|e| format!("attempt {e:?}"))?;
    d.complete(work).map_err(|e| format!("completion {e:?}"))?;
    d.commit(
        id,
        event(s.release_at, id, Phase::Release),
        s.release(WorkDisposition::Completed(vec![completed])),
    )
    .map_err(|e| format!("release {e:?}"))?;
    let transitions = d.transitions();
    let states = transitions
        .iter()
        .map(|x| match x.state {
            WindowState::Proposed => "Proposed",
            WindowState::Granted { .. } => "Granted",
            WindowState::Working { .. } => "Working",
            WindowState::Released { .. } => "Released",
            WindowState::Infeasible { .. } => "Infeasible",
        })
        .collect::<Vec<_>>();
    let facts = d.ledger().usage();
    let [
        UsageEvent::WorkAttempt { at: a, .. },
        UsageEvent::WorkCompleted { at: b, .. },
    ] = facts
    else {
        return Err("wrong usage sequence".into());
    };
    let ordered = states == ["Proposed", "Granted", "Working", "Released"]
        && transitions.windows(2).all(|w| w[0].at < w[1].at)
        && transitions[2].at < *a
        && a < b
        && *b < transitions[3].at
        && transitions[1].state.protection() == Some(s.permit().possession)
        && transitions[1].state.protection() == transitions[2].state.protection();
    Ok(
        json!({"proposal":proposal,"states":states,"ordered":ordered,
        "ticks":transitions.iter().map(|x|x.at.t.get()).collect::<Vec<_>>(),
        "attempt_at":a.t.get(),"complete_at":b.t.get(),
        "attempt":facts[0].digest(),"completion":facts[1].digest(),
        "schedule":s.schedule,"work_id":completed.get(),"attempt_id":s.attempt,
        "possession":s.permit().possession.0,"usage_count":facts.len()}),
    )
}

fn unauthorized(s: &Scenario, registry: &Path) -> Result<Value> {
    let (mut d, _) = proposed(s)?;
    let source: toml::Value = toml::from_str(&fs::read_to_string(registry)?)?;
    let mut matches = source["refusal"]
        .as_array()
        .ok_or("refusal list")?
        .iter()
        .filter(|v| {
            v["meaning"]
                .as_str()
                .is_some_and(|m| m.starts_with("Work without possession:"))
                && v["status"].as_str() == Some("active")
        });
    let row = matches.next().ok_or("missing work refusal")?;
    if matches.next().is_some() {
        return Err("ambiguous work refusal".into());
    }
    let outcome = d.record_attempt(s.attempt());
    let refusal = outcome.err();
    let wire = refusal.and_then(MowRefusal::cab_row);
    let code = wire.map(|r| r.code.raw());
    let exit = wire.and_then(|r| r.exit).map(|x| x.0);
    Ok(json!({
        "proposed":matches!(d.state(s.id()),Some(WindowState::Proposed)),
        "refused":refusal==Some(MowRefusal::NoPossession{window:s.id()}),
        "admitted":outcome==Ok(Recorded::New),
        "usage_count":d.ledger().usage().len(),
        "code":code,"exit":exit,"registry_code":row["code"].as_integer(),
        "registered":code.map(i64::from)==row["code"].as_integer() && exit.map(i64::from)==row["exit"].as_integer() &&
            wire.is_some_and(|r|row["meaning"].as_str()==Some(r.meaning)),
    }))
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [step, input, registry, dir] = args.as_slice() else {
        return Err("expected STEP INPUT REGISTRY DIRECTORY".into());
    };
    let dir = Path::new(dir);
    let saved = dir.join("scenario.toml");
    let data = fs::read(if step == "scenario_digest" {
        Path::new(input)
    } else {
        saved.as_path()
    })?;
    let s: Scenario = toml::from_str(std::str::from_utf8(&data)?)?;
    let value = match step.as_str() {
        "scenario_digest" => {
            save(&saved, &data)?;
            json!({"blake3":ContentHash::hash(&data)})
        }
        "window_proposed" => proposed(&s)?.1,
        "grant_work_release_order" => realized(&s)?,
        "work_without_possession" => unauthorized(&s, Path::new(registry))?,
        "usage_digests" => {
            let trace: Value =
                serde_json::from_slice(&fs::read(dir.join("grant_work_release_order.json"))?)?;
            json!({"attempt":trace["attempt"],"completion":trace["completion"],"usage_count":trace["usage_count"]})
        }
        "replay_digest" => {
            let original = fs::read(dir.join("grant_work_release_order.json"))?;
            let replay = serde_json::to_vec(&realized(&s)?)?;
            json!({"original":ContentHash::hash(&original),"replay":ContentHash::hash(&replay),"equal":original==replay})
        }
        _ => return Err("unknown step".into()),
    };
    save(
        &dir.join(format!("{step}.json")),
        &serde_json::to_vec(&value)?,
    )
}
