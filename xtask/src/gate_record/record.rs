//! The operator supplies the filing identity. We never infer a reviewer
//! from a successful test. Everything material to the verdict is replayed.
use super::{Decision, Evidence, Options, Result, digest, fault, json, ledger, usage};
use std::fmt::Write;

fn body(text: &str) -> Option<&str> {
    let after = text.strip_prefix("+++\n")?;
    after.split_once("\n+++\n").map(|(_, b)| b.trim())
}

pub(super) fn matches(filed: &str, expected: &str) -> bool {
    match (ledger::front_matter(filed), ledger::front_matter(expected)) {
        (Ok(a), Ok(b)) => !a.is_empty() && a == b && body(filed) == body(expected),
        _ => false,
    }
}

pub(super) fn render(
    opt: &Options<'_>,
    since: &str,
    evidence: &Evidence,
    d: &Decision,
    filed: Option<&str>,
) -> Result<Option<String>> {
    let rule = opt.rule;
    if !evidence.unresolved.is_empty() {
        return Ok(None);
    }
    let Some(first) = evidence.receipts.first() else {
        return Ok(None);
    };
    let original = filed.and_then(|s| ledger::front_matter(s).ok());
    let meta = |k: &str| {
        original
            .as_ref()?
            .get(k)?
            .as_str()
            .filter(|s| !s.trim().is_empty())
    };
    let earliest = evidence
        .receipts
        .iter()
        .map(|r| r.field("date"))
        .fold(since, std::cmp::max);
    let date = opt.date.or_else(|| meta("date")).unwrap_or(earliest);
    if !ledger::is_date(date) || date < earliest {
        if opt.check.is_some() {
            return Ok(None);
        }
        return Err(usage("filing date precedes the key or a cited receipt"));
    }
    let reviewer = opt
        .reviewer
        .or_else(|| meta("reviewer"))
        .unwrap_or("unreviewed");
    if reviewer == "unreviewed" && (filed.is_some() || opt.write.is_some()) {
        return Ok(None);
    }
    if matches!(rule.gate, super::suite::GATE | super::generated::GATE)
        && let Some(path) = opt.write.or(opt.check)
    {
        let rel = format!("docs/delivery/gates/{}/{}-{}.md", rule.gate, date, rule.key);
        if opt.repo.join(path) != opt.repo.join(rel) {
            return Err(usage(
                "decision must use the declared gate, date and check path",
            ));
        }
    }
    if let Some(path) = opt.write {
        let name = format!("{date}-{}.md", rule.key);
        if std::path::Path::new(path)
            .file_name()
            .and_then(|s| s.to_str())
            != Some(&name)
        {
            return Err(usage("record filename does not match its date and key"));
        }
    }
    let links = evidence
        .receipts
        .iter()
        .map(|r| &r.path)
        .collect::<Vec<_>>();
    let source = d
        .host
        .as_ref()
        .and_then(|h| h["host"].as_str())
        .unwrap_or("unverified");
    let mut header = json!({
        "gate":rule.gate,"check":rule.key,"filer":rule.filer,"kind":rule.kind,
        "owner_row":rule.owner,"spec":digest(rule.owner_row.as_bytes()),
        "date":date,"commit":first.field("commit"),"reviewer":reviewer,"measured_by":source,
        "inputs":d.inputs,"scope":{"Profile":d.scope},"supersedes":"",
        "verdict": if d.verdict=="pass" {"Pass"} else {"Fail"},
        "execution":{"tool":"cargo xtask gate-record","config":format!("registries/gate_keys/{}.toml",rule.gate),
            "fixture":d.scope,"result":d.verdict},
        "evidence":{"path":first.path,"sha256":first.sha256},
        "evidence_links":links,"citations":evidence.citations(),
        "denominator":{"unit":"measurements","count":d.figures.len(),"dependence_unit":"allocation and workload"},
        "measured":d.measured,
    });
    if d.verdict == "not-run" {
        header["verdict"] =
            json!({"NotRun":{"cause":d.reason.ok_or_else(||fault("missing scope limit"))?}});
    }
    if rule.gate == super::suite::GATE && d.host.is_none() {
        header["measured_by"] = json!("frr-runtime native-store suite");
        header["denominator"]["dependence_unit"] = json!("store and publication cut");
    }
    if rule.gate == super::generated::GATE {
        super::generated::decorate(&mut header, d);
    }
    if let Some(host) = &d.host {
        header["host"] = host.clone();
    }
    if let Some(reason) = d.reason {
        header["execution"]["reason"] = json!(reason);
    }
    let text = toml::to_string(&header).map_err(fault)?;
    let mut md = format!(
        "+++\n{text}+++\n\n# {} — {}, {date}\n\nVerdict **{}**",
        rule.gate, rule.key, d.verdict
    );
    if let Some(reason) = d.reason {
        write!(md, " ({reason})").map_err(fault)?;
    }
    writeln!(md, "\n\n{}", d.summary.trim()).map_err(fault)?;
    for issue in &evidence.invalid {
        writeln!(md, "\n- {} — {}", issue["path"], issue["rule"]).map_err(fault)?;
    }
    for rec in &evidence.receipts {
        writeln!(md, "\n- {} ({})", rec.path, rec.sha256).map_err(fault)?;
    }
    let t = ledger::front_matter(&md).map_err(fault)?;
    let problems = ledger::record_problems(&t, false);
    if !problems.is_empty() {
        return Err(fault(problems.join(", ")));
    }
    Ok(Some(md))
}
