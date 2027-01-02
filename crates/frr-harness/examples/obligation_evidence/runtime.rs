//! BD-0046. Run each unfiltered binary once. Keep the original output
//! and separate mutation reports for each producer. Only the normal
//! obligation resolver can accept their combination in a private root.
use super::*;
use collect::capture;
use frr_harness::{
    obligations::{OBLIGATIONS_TOML, ObligationRegistry, ObligationRow, evidence::scope_digest},
    runner::utc_now_iso,
    week1::OBLIGATIONS_REL_PATH,
};
use std::{collections::BTreeSet, path::PathBuf, process::Command};

#[cfg(test)]
#[path = "runtime/tests.rs"]
mod tests;

// Cargo links both integration tests to the same bin path. Finish the
// default run before building native-store, including the bin hash check.
const SUITES: [&str; 5] = [
    "frr-bench/durability-default",
    "frr-bench/durability",
    "frr-bench/lib",
    "frr-store/lib",
    "frr-runtime/lib",
];
const PARTS: [(&str, &str); 5] = [
    ("PO-RT-1", "BD-0046.3"),
    ("PO-RT-1", "BD-0080"),
    ("PO-RT-2", "BD-0046.1"),
    ("PO-RT-3", "BD-0046.2"),
    ("PO-RT-4", "BD-0046.3"),
];

fn row<'a>(registry: &'a ObligationRegistry, po: &str) -> Result<&'a ObligationRow> {
    Ok(&registry.get(po).ok_or("missing runtime obligation")?.row)
}

fn mutations<'a>(row: &'a ObligationRow, owner: &str) -> Vec<&'a str> {
    row.mutations
        .iter()
        .map(|m| m.as_str())
        .filter(|&id| (id == "mut-rt1-per-slice-cap-reset") == (owner == "BD-0080"))
        .collect()
}

fn cargo(action: &str) -> Command {
    let mut cmd = Command::new("rch");
    cmd.args(["exec", "--", "cargo", action, "--locked"]);
    cmd
}

// Select by the package, target, actual Cargo profile and feature set,
// never by the presence of an old executable in the output tree.
fn binaries(suite: &str, messages: &str) -> Result<BTreeMap<String, PathBuf>> {
    let (package, target) = suite.split_once('/').ok_or("missing target")?;
    let lib = target == "lib";
    let native = package != "frr-store" && target != "durability-default";
    let name = if lib {
        package.replace('-', "_")
    } else {
        "durability".into()
    };
    let mut tools = BTreeMap::new();
    for line in messages.lines() {
        let m: Value = serde_json::from_str(line)?;
        if m["reason"] != "compiler-artifact" || !m["executable"].is_string() {
            continue;
        }
        let kind = &m["target"]["kind"];
        let test =
            m["target"]["name"] == name && kind == &json!([if lib { "lib" } else { "test" }]);
        let key = if test {
            suite.into()
        } else if !lib && m["target"]["name"] == package && kind == &json!(["bin"]) {
            format!("{suite}-bin")
        } else {
            continue;
        };
        let features = m["features"].as_array().ok_or("no build features")?;
        require(
            m["package_id"]
                .as_str()
                .and_then(|s| s.split('#').next())
                .is_some_and(|s| s.ends_with(&format!("/crates/{package}")))
                && m["profile"]["opt_level"] == "0"
                && m["profile"]["test"] == test
                && features.iter().any(|f| f == "native-store") == native
                && features
                    .iter()
                    .all(|f| f.as_str().is_some_and(|s| !s.starts_with("mut-"))),
            "wrong package, profile or feature set",
        )?;
        let path = PathBuf::from(m["executable"].as_str().ok_or("no executable")?);
        require(
            path.is_absolute() && tools.insert(key, path).is_none(),
            "ambiguous executable",
        )?;
    }
    require(
        tools.contains_key(suite) && tools.len() == if lib { 1 } else { 2 },
        "missing test or bench binary",
    )?;
    Ok(tools)
}

fn exercise(root: &Path, lane: &mut Lane, suite: &str) -> Result<()> {
    let (package, target) = suite.split_once('/').ok_or("missing suite")?;
    let stem = suite.replace('/', "-");
    let mut build = cargo("test");
    build.args([
        "--no-run",
        "--message-format=json-render-diagnostics",
        "-p",
        package,
    ]);
    if target == "lib" {
        build.arg("--lib");
    } else {
        build.args(["--test", "durability"]);
    }
    if package != "frr-store" && target != "durability-default" {
        build.args(["--features", "native-store"]);
    }
    let messages = capture(root, &format!("{stem}-build"), build.output()?, 0)?;
    let tools = binaries(suite, &messages)?;
    for (key, path) in &tools {
        lane.binaries.insert(key.clone(), digest(&fs::read(path)?));
    }
    for (role, flag) in [("list", "--list"), ("stdout", "--test-threads=1")] {
        let output = Command::new(&tools[suite])
            .current_dir(Path::new("crates").join(package))
            .arg(flag)
            .arg("--color=never")
            .output()?;
        let text = capture(root, &format!("{stem}-{role}"), output, 0)?;
        if role == "stdout" {
            print!("{text}");
        }
        lane.files.insert(format!("{role}:{suite}"), text);
    }
    for (key, path) in tools {
        require(
            lane.binaries[&key] == digest(&fs::read(path)?),
            "binary changed during execution",
        )?;
    }
    Ok(())
}

fn bind(lane: &Lane, revision: &str, batch: &str, host: &str) -> Result<()> {
    let mut tools = SUITES.to_vec();
    tools.extend([
        "frr-bench/durability-default-bin",
        "frr-bench/durability-bin",
    ]);
    controls::bind_tools(lane, revision, batch, host, &tools)?;
    let mut keys = BTreeSet::new();
    for suite in SUITES {
        keys.insert(format!("list:{suite}"));
        keys.insert(format!("stdout:{suite}"));
    }
    for (po, owner) in PARTS {
        keys.insert(format!("{po}-{owner}"));
    }
    require(
        lane.files.keys().eq(keys.iter()),
        "runtime stream inventory differs",
    )
}

fn collect(revision: &str, batch: &str, dir: &Path) -> Result<()> {
    let host = host_name();
    require(
        HOSTS.contains(&host.as_str()) && cfg!(debug_assertions),
        "wrong runtime build",
    )?;
    fs::create_dir(dir)?;
    let root = &fs::canonicalize(dir)?;
    let mut lane = Lane {
        candidate: revision.to_owned(),
        parent: batch.to_owned(),
        host: host.clone(),
        profile: "debug".into(),
        toolchain: capture(
            root,
            "toolchain",
            Command::new("rustc").arg("-vV").output()?,
            0,
        )?,
        binaries: BTreeMap::new(),
        files: BTreeMap::new(),
    };
    for suite in SUITES {
        exercise(root, &mut lane, suite)?;
    }
    let registry = ObligationRegistry::load_from_str(OBLIGATIONS_TOML)?;
    for (po, owner) in PARTS {
        let key = format!("{po}-{owner}");
        let path = root.join(format!("{key}.json"));
        let mut job = cargo("run");
        job.args(["-p", "xtask", "--", "mutants"]);
        let ids = mutations(row(&registry, po)?, owner);
        require(!ids.is_empty(), "no runtime mutation selected")?;
        for id in ids {
            job.args(["--only", id]);
        }
        job.arg("--report")
            .arg(&path)
            .arg("--capture-dir")
            .arg(root.join(format!("{key}-activated")))
            .env("RUST_TEST_THREADS", "1");
        capture(root, &key, job.output()?, 0)?;
        lane.files.insert(key, fs::read_to_string(path)?);
    }
    bind(&lane, revision, batch, &host)?;
    let bytes = serde_json::to_vec(&lane)?;
    write(&root.join("inputs.json"), &bytes)?;
    println!("runtime {revision} {batch} {host} {}", digest(&bytes));
    Ok(())
}

// Materialize each original stream once per host. The same runtime
// executable supplies several POs. Only its full run may be referenced.
fn attach(lane: &Lane, root: &Path, prefix: &str) -> Result<BTreeMap<String, Value>> {
    fs::create_dir_all(root.join(prefix))?;
    let mut artifacts = BTreeMap::new();
    for (key, text) in &lane.files {
        let role = if key.starts_with("PO-RT-") {
            "mutations"
        } else {
            key
        };
        let name = if role == "mutations" {
            format!("{key}.json")
        } else {
            format!("{}.txt", key.replace(['/', ':'], "-"))
        };
        let path = format!("{prefix}/{name}");
        write(&root.join(&path), text.as_bytes())?;
        artifacts.insert(
            key.clone(),
            json!({
                "role": role, "path": path, "sha256": digest(text.as_bytes()), "exit_code": 0
            }),
        );
    }
    Ok(artifacts)
}

fn receipt(
    row: &ObligationRow,
    owner: &str,
    lane: &Lane,
    artifacts: &BTreeMap<String, Value>,
    date: &str,
) -> Result<Vec<u8>> {
    let po = row.id.as_str();
    let suites = row
        .tests
        .iter()
        .map(|test| {
            test.as_str()
                .split_once("::")
                .map(|(suite, _)| suite)
                .ok_or("unqualified runtime test")
        })
        .collect::<std::result::Result<BTreeSet<_>, _>>()?;
    let mut selected = vec![&artifacts[&format!("{po}-{owner}")]];
    let mut tests = vec![];
    for suite in suites {
        require(SUITES.contains(&suite), "unknown runtime target")?;
        let list = format!("list:{suite}");
        let output = format!("stdout:{suite}");
        let passed = lane
            .text(&output)?
            .lines()
            .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(" ... ok"))
            .collect::<BTreeSet<_>>();
        for name in lane
            .text(&list)?
            .lines()
            .filter_map(|l| l.strip_suffix(": test"))
        {
            require(
                passed.contains(name),
                &format!("missing pass: {suite}::{name}"),
            )?;
            tests.push(json!({"name":format!("{suite}::{name}"),"verdict":"pass"}));
        }
        selected.extend([&artifacts[&list], &artifacts[&output]]);
    }
    let n = tests.len();
    Ok(serde_json::to_vec_pretty(&json!({
        "kind":"unit_tests", "bead":owner, "date":date, "lane":lane.host, "commit":lane.candidate,
        "runner":null, "run_dir_digest":null, "tests":tests, "artifacts":selected,
        "summary":{"profile":lane.profile, "po":po, "scope_sha256":scope_digest(row)?,
             "fixtures":{}, "selected":n, "attempted":n, "passed":n, "failed":0, "skipped":0,
             "batch":lane.parent, "toolchain":lane.toolchain, "binaries":lane.binaries}
    }))?)
}

fn resolve(lanes: &[Lane; 2], root: &Path, initial: &str) -> Result<()> {
    let registry = ObligationRegistry::load_from_str(initial)?;
    let mut live = initial.to_owned();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let filed = utc_now_iso();
    let date = &filed[..10];
    let ledger = "docs/delivery/_index.jsonl";
    let mut index = fs::read_to_string(repo.join(ledger))?;
    require(index.ends_with('\n'), "incomplete delivery index")?;
    let mut previous = digest(index.lines().next_back().ok_or("empty index")?.as_bytes());
    let mut refs: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    fs::create_dir(root)?;
    for lane in lanes {
        let prefix = format!("docs/evidence/BD-0046/{date}/{}/{}", lane.parent, lane.host);
        let artifacts = attach(lane, root, &prefix)?;
        for (po, owner) in PARTS {
            let bytes = receipt(row(&registry, po)?, owner, lane, &artifacts, date)?;
            let dir = format!("docs/delivery/receipts/{owner}");
            fs::create_dir_all(root.join(&dir))?;
            let path = format!(
                "{dir}/{date}-{}-{}-{}.json",
                po.to_ascii_lowercase(),
                lane.host,
                lane.parent
            );
            require(!repo.join(&path).exists(), "receipt already filed")?;
            write(&root.join(&path), &bytes)?;
            let line = json!({"path":path,"sha256":digest(&bytes),"prev":previous,
                "supersedes":null,"filed_at":filed})
            .to_string();
            previous = digest(line.as_bytes());
            index.push_str(&line);
            index.push('\n');
            refs.entry(po).or_default().push(path);
        }
    }
    for (po, paths) in &refs {
        live = replay::advance(&live, po, paths)?;
    }
    fs::create_dir(root.join("registries"))?;
    write(&root.join(OBLIGATIONS_REL_PATH), live.as_bytes())?;
    write(&root.join(ledger), index.as_bytes())?;
    let audit = replay::audit(&repo, root, &lanes[0].candidate)?;
    let report: frr_harness::obligations::evidence::EvidenceReport =
        serde_json::from_value(audit["report"].clone())?;
    require(
        report.valid(),
        &format!("runtime receipts refused: {:?}", report.errors),
    )?;
    require(
        refs.len() == 4
            && refs.keys().all(|po| {
                report
                    .results
                    .get(*po)
                    .is_some_and(|v| v == "substantiated")
            }),
        "incomplete runtime obligations",
    )?;
    write(
        &root.join("audit.json"),
        &serde_json::to_vec_pretty(&audit)?,
    )?;
    Ok(())
}

pub(super) fn run(action: &str, args: &[String]) -> Result<()> {
    let [revision, batch, dir, rest @ ..] = args else {
        return Err("expected REV RUN NEW_DIR".into());
    };
    pinned(revision, batch)?;
    let root = Path::new(dir);
    match (action, rest) {
        ("runtime-collect", []) => collect(revision, batch, root),
        ("runtime-replay", [linux, first, macos, second]) => {
            let load = |path: &str, pin: &str, host: &str| -> Result<Lane> {
                let lane = controls::decode(&fs::read(path)?, pin)?;
                bind(&lane, revision, batch, host)?;
                Ok(lane)
            };
            let lanes = [
                load(linux, first, HOSTS[0])?,
                load(macos, second, HOSTS[1])?,
            ];
            resolve(&lanes, root, OBLIGATIONS_TOML)?;
            println!(
                "{revision} verified all four runtime obligations in the review copy for {batch}"
            );
            Ok(())
        }
        _ => Err("expected runtime-collect or runtime-replay with two pinned inputs".into()),
    }
}
