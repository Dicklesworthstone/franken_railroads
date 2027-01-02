//! Resolve each counterexample in a fresh directory. Keep the tested
//! bytes apart from the altered copies and compare every verdict by ID.
use super::*;
#[path = "rejections.rs"]
mod rejections;
use frr_harness::{
    fixtures::{VerificationReport, default_fixtures_root, verify_permanent_fixtures},
    obligations::{
        OBLIGATIONS_TOML, ObligationRegistry, PlanObligationIndex, evidence::*,
        extract_plan_obligations,
    },
    week1::{OBLIGATIONS_REL_PATH, PLAN_DOC_REL},
};

const OTHER: &str = "PO-DET-7";

// A completed replay (including unresolved obligations) is a result. The
// gate reader must check the exact PO verdicts and resolved input digests.
pub(super) fn audit(repo: &Path, root: &Path, candidate: &str) -> Result<Value> {
    let plan = extract_plan_obligations(&fs::read_to_string(repo.join(PLAN_DOC_REL))?);
    let fixtures = verify_permanent_fixtures(&repo.join("fixtures/permanent"))?;
    let report = evaluate(root, &plan, Some(&fixtures), Some(candidate.to_owned()));
    let registry = ObligationRegistry::load_from_path(&root.join(OBLIGATIONS_REL_PATH))?;
    let scopes = registry
        .rows()
        .map(|row| Ok((row.id.as_str(), scope_digest(row)?)))
        .collect::<Result<BTreeMap<_, _>>>()?;
    Ok(json!({"report": report, "scopes": scopes}))
}

const RECEIPTS: &str = "docs/delivery/receipts/BD-0344";

struct Batch<'a> {
    lanes: &'a [Lane; 2],
    fixtures: VerificationReport,
    plan: PlanObligationIndex,
    scope: String,
    required: BTreeMap<String, String>,
}

pub(super) fn advance(text: &str, id: &str, paths: &[String]) -> Result<String> {
    let key = format!("id = \"{id}\"");
    let (before, after) = text.split_once(&key).ok_or("missing obligation")?;
    let row = after.split("[[obligation]]").next().ok_or("missing row")?;
    require(
        row.contains("status = \"pending\""),
        "preexisting transition",
    )?;
    let live = after.replacen(
        "status = \"pending\"",
        &format!("status = \"evidenced\"\nreceipts = {}", json!(paths)),
        1,
    );
    Ok(format!("{before}{key}{live}"))
}

impl<'a> Batch<'a> {
    fn new(lanes: &'a [Lane; 2]) -> Result<Self> {
        let registry = ObligationRegistry::load_from_str(OBLIGATIONS_TOML)?;
        let row = &registry.get(PO).ok_or("missing PO-DET-8")?.row;
        let fixtures = verify_permanent_fixtures(&default_fixtures_root())?;
        let required = fixtures
            .fixtures
            .iter()
            .filter(|f| row.fixtures.iter().any(|id| id.as_str() == f.id))
            .map(|f| (f.id.clone(), f.digest.clone()))
            .collect::<BTreeMap<_, _>>();
        require(required.len() == 2, "missing DR fixtures")?;
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let plan = extract_plan_obligations(&fs::read_to_string(repo.join(PLAN_DOC_REL))?);
        Ok(Self {
            lanes,
            scope: scope_digest(row)?,
            fixtures,
            plan,
            required,
        })
    }

    fn receipt_date(lane: &Lane) -> Result<String> {
        let log = lane.text("log.jsonl")?;
        let first: Value = serde_json::from_str(log.lines().next().ok_or("empty log")?)?;
        let date = first["ts_utc"]
            .as_str()
            .and_then(|d| d.get(..10))
            .ok_or("missing run date")?;
        require(
            date.bytes().all(|b| b.is_ascii_digit() || b == b'-'),
            "invalid run date",
        )?;
        Ok(date.to_owned())
    }

    fn receipt(&self, root: &Path, lane: &Lane, plant: &str) -> Result<(String, Vec<u8>)> {
        let date = Self::receipt_date(lane)?;
        let mut tests = vec![];
        let mut artifacts = vec![];
        let mut attach = |key: &str, role: String, bytes: &[u8]| -> Result<()> {
            let path = format!("{}-{key}", lane.host);
            write(&root.join(&path), bytes)?;
            artifacts.push(json!({"role":role,"path":path,"exit_code":0,"sha256":digest(bytes)}));
            Ok(())
        };
        for (suite, names) in SUITES {
            let output = lane.text(&format!("{suite}.stdout"))?;
            for name in names {
                let pass = format!("test {name} ... ok");
                require(
                    output.lines().filter(|l| *l == pass).count() == 1,
                    &format!("missing green control {suite}::{name}"),
                )?;
                tests.push(json!({"name":format!("{suite}::{name}"),"verdict":"pass"}));
            }
            for kind in ["list", "stdout"] {
                let key = format!("{suite}.{kind}");
                let mut text = lane.text(&key)?.to_owned();
                if plant == "edited-output" && key == "typed_eq.stdout" {
                    text = text.replace("case14_control ... ok", "case14_control ... FAILED");
                }
                attach(&key, format!("{kind}:{suite}"), text.as_bytes())?;
            }
        }
        let mut report = lane.text("mutations.json")?.to_owned();
        if matches!(plant, "survived" | "inactive" | "swapped") {
            let mut m: Value = serde_json::from_str(&report)?;
            let row = m["mutants"]
                .as_array_mut()
                .and_then(|rows| rows.iter_mut().find(|r| r["id"] == MID))
                .ok_or("case13 missing")?;
            match plant {
                "survived" => row["verdict"] = json!("Survived"),
                "inactive" => row["activation"] = json!(0),
                _ => row["failed"] = json!(["case14_compile_fail"]),
            }
            report = m.to_string();
        }
        attach("mutations.json", "mutations".into(), report.as_bytes())?;
        let n = tests.len();
        let mut body = json!({"kind":"unit_tests","bead":"BD-0344","date":date,
            "runner":null,"run_dir_digest":null,"lane":lane.host,"commit":lane.candidate,"tests":tests,
            "artifacts":artifacts,"summary":{"profile":lane.profile,"po":PO,"scope_sha256":self.scope,
              "fixtures":self.required,"selected":n,"attempted":n,"passed":n,"failed":0,"skipped":0}});
        match plant {
            "wrong-po" => body["summary"]["po"] = json!(OTHER),
            "miscount" => body["summary"]["attempted"] = json!(n - 1),
            _ => {}
        }
        Ok((
            format!("{RECEIPTS}/{date}-{}.json", lane.host),
            serde_json::to_vec(&body)?,
        ))
    }

    fn run(&self, base: &Path, plant: &str) -> Result<EvidenceReport> {
        let root = base.join(plant);
        fs::create_dir(&root)?;
        fs::create_dir(root.join("registries"))?;
        fs::create_dir_all(root.join(RECEIPTS))?;
        let mut live = OBLIGATIONS_TOML.to_owned();
        let mut index = String::new();
        if plant != "before" {
            let mut previous = format!("sha256:{}", "0".repeat(64));
            let mut refs = vec![];
            for (i, lane) in self.lanes.iter().enumerate() {
                let (path, bytes) =
                    self.receipt(&root, lane, if i == 0 { plant } else { "control" })?;
                write(&root.join(&path), &bytes)?;
                let line = json!({"path":path,"sha256":digest(&bytes),"prev":previous,
                    "supersedes":null,"filed_at":frr_harness::runner::utc_now_iso()})
                .to_string();
                previous = digest(line.as_bytes());
                index.push_str(&line);
                index.push('\n');
                refs.push(path);
            }
            live = advance(&live, PO, &refs)?;
            if plant == "second" {
                live = advance(&live, OTHER, &refs)?;
            }
        }
        write(&root.join(OBLIGATIONS_REL_PATH), live.as_bytes())?;
        write(&root.join("docs/delivery/_index.jsonl"), index.as_bytes())?;
        let report = evaluate(
            &root,
            &self.plan,
            Some(&self.fixtures),
            Some(self.lanes[0].candidate.clone()),
        );
        write(&root.join("evaluated.json"), &serde_json::to_vec(&report)?)?;
        require(
            report.inputs.get(OBLIGATIONS_REL_PATH) == Some(&digest(live.as_bytes())),
            "registry input mismatch",
        )?;
        if plant == "accepted" {
            require(
                historical(&live).is_err(),
                "live status entered historical replay",
            )?;
        }
        Ok(report)
    }
}

fn one(before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) -> bool {
    let mut expected = before.clone();
    expected
        .insert(PO.into(), "substantiated".into())
        .as_deref()
        == Some("pending")
        && expected == *after
}

#[test]
fn one_transition_only() {
    let mut before = BTreeMap::from([
        (PO.into(), "pending".into()),
        (OTHER.into(), "pending".into()),
    ]);
    let mut after = before.clone();
    after.insert(PO.into(), "substantiated".into());
    assert!(one(&before, &after));
    after.insert(OTHER.into(), "substantiated".into());
    assert!(!one(&before, &after));
    after.remove(OTHER);
    assert!(!one(&before, &after));
    before.insert(PO.into(), "substantiated".into());
    assert!(!one(&before, &before));
    eprintln!("only a new PO-DET-8 transition with all other results intact is accepted");
}

pub(super) fn reject(result: Result<()>, reason: &str) -> Result<String> {
    let err = result
        .err()
        .ok_or_else(|| format!("false success, expected {reason}"))?
        .to_string();
    require(
        err.contains(reason),
        &format!("expected {reason}, observed {err}"),
    )?;
    Ok(err)
}

pub(super) fn exercise(dir: &Path, lanes: &[Lane; 2], negative: bool) -> Result<Value> {
    fs::create_dir(dir)?;
    let historical_ids = historical(WEEK_ONE)?;
    let batch = Batch::new(lanes)?;
    let before = batch.run(dir, "before")?;
    let live = batch.run(dir, "accepted")?;
    require(
        before.valid()
            && live.valid()
            && one(&before.results, &live.results)
            && live.substantiated == before.substantiated + 1
            && before.total == live.total,
        &format!(
            "expected only {PO} to change, errors {:?} {:?}",
            before.errors, live.errors
        ),
    )?;
    require(
        historical(WEEK_ONE)?.live_ids() == historical_ids.live_ids()
            && historical_ids.all_pending(),
        "historical replay changed",
    )?;
    let mut checks = vec![];
    if negative {
        let date = Batch::receipt_date(&lanes[0])?;
        let path = format!("{RECEIPTS}/{date}-{}.json", lanes[0].host);
        for (name, expected) in rejections::REJECTIONS {
            let report = batch.run(dir, name)?;
            let (po, control) = if name == "second" {
                (OTHER, &live)
            } else {
                (PO, &before)
            };
            let observed = report.results.get(po).ok_or("missing outcome")?;
            let mut actual = control.results.clone();
            actual.insert(po.into(), observed.clone());
            require(
                !report.valid()
                    && report.invalid == 1
                    && report.errors == [format!("{po}: {path}: {expected}")]
                    && observed == &format!("{path}: {expected}")
                    && report.results == actual,
                &format!(
                    "{name}: expected only {po} rejected for {expected}, got {:?}",
                    report.errors
                ),
            )?;
            checks.push(json!({"plant":name,"po":po,"expected":expected,"observed":observed}));
        }
        controls::plants(&lanes[0], &mut checks)?;
    }
    // Only the actual libtest cases count as passed. Unchanged pending
    // obligations are not executions.
    let selected = SUITES.iter().map(|(_, names)| names.len()).sum::<usize>() * lanes.len();
    let mut attempted = 0;
    let mut passed = 0;
    for lane in lanes {
        for (suite, _) in SUITES {
            for line in lane
                .text(&format!("{suite}.stdout"))?
                .lines()
                .filter(|l| l.starts_with("test ") && !l.starts_with("test result:"))
            {
                attempted += 1;
                passed += usize::from(line.ends_with(" ... ok"));
            }
        }
    }
    let changed = live
        .results
        .iter()
        .filter_map(|(id, result)| (before.results.get(id) != Some(result)).then_some(id))
        .collect::<Vec<_>>();
    Ok(
        json!({"changed":changed,"observed":live.results[PO],"expected":"substantiated",
        "historical_pending":historical_ids.entries().len(),"baseline":live.baseline_revision,
        "selected":selected,"attempted":attempted,"unchanged":live.total-changed.len(),"passed":passed,"pending":live.pending,
        "rejected":checks.len(),"refused":checks,"false_successes":0,"skipped":0,"unexecuted":0}),
    )
}
