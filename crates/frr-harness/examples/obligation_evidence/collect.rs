//! The outer cargo run is offloaded as one job. Keep compilation and
//! execution on that same host, as in xtask mutants.
use super::*;
use std::{
    path::PathBuf,
    process::{Command, Output, Stdio},
};

fn capture(root: &Path, name: &str, out: Output, code: i32) -> Result<String> {
    write(&root.join(format!("{name}.stdout")), &out.stdout)?;
    write(&root.join(format!("{name}.stderr")), &out.stderr)?;
    if out.status.code() != Some(code) {
        eprintln!(
            "{name}: {}\n{}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        return Err(format!("{name}: expected exit {code}").into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

fn build(root: &Path) -> Result<BTreeMap<String, PathBuf>> {
    // Cargo links the package binaries for integration tests. Never scan
    // target for an executable, where a later mutant may also be present.
    let output = Command::new("cargo")
        .args([
            "test",
            "--no-run",
            "--locked",
            "--message-format=json",
            "-p",
            "frr-core",
            "--test",
            "amount_result",
            "--test",
            "typed_eq",
            "-p",
            "frr-harness",
            "--test",
            "obligation_evidence",
            "-p",
            "xtask",
            "--test",
            "mutants",
        ])
        .output()?;
    let mut paths = BTreeMap::new();
    for line in capture(root, "build", output, 0)?.lines() {
        let m: Value = serde_json::from_str(line)?;
        if m["reason"] != "compiler-artifact" {
            continue;
        }
        let name = m["target"]["name"].as_str().ok_or("missing target")?;
        let (kind, pkg) = match name {
            "frr_core" => ("lib", "frr-core"),
            "amount_result" | "typed_eq" => ("test", "frr-core"),
            "frr-harness" | "xtask" => ("bin", name),
            _ => continue,
        };
        if m["target"]["kind"] != json!([kind]) {
            continue;
        }
        require(
            m["profile"]["test"] == (kind == "test")
                && m["profile"]["opt_level"] == "0"
                && m["package_id"].as_str().is_some_and(|s| {
                    s.split('#')
                        .next()
                        .is_some_and(|p| p.ends_with(&format!("/{pkg}")))
                })
                && !m["features"]
                    .as_array()
                    .ok_or("missing feature list")?
                    .iter()
                    .any(|f| f.as_str().is_some_and(|s| s.starts_with("mut-"))),
            "wrong package, profile or mutant build",
        )?;
        let path = if kind == "lib" {
            m["filenames"].as_array().and_then(|files| {
                files
                    .iter()
                    .filter_map(Value::as_str)
                    .find(|name| name.ends_with(".rlib"))
            })
        } else {
            m["executable"].as_str()
        }
        .ok_or_else(|| format!("no artifact for {name}"))?;
        require(
            paths
                .insert(name.to_owned(), fs::canonicalize(path)?)
                .is_none(),
            "ambiguous Cargo executable",
        )?;
    }
    require(
        paths.len() == 5,
        "need both test binaries, frr-core, xtask and frr-harness",
    )?;
    Ok(paths)
}

fn compile(root: &Path, library: &Path, arm: &str, op: &str, ty: &str, code: i32) -> Result<()> {
    let mut rustc = Command::new("rustc");
    rustc
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--crate-name=units",
            "--emit=metadata",
            "--error-format=json",
            "--extern",
        ])
        .arg(format!("frr_core={}", library.display()));
    for dir in library.ancestors().skip(1) {
        if dir.ends_with("debug") {
            rustc
                .arg("-L")
                .arg(format!("dependency={}", dir.join("deps").display()));
            break;
        }
    }
    let mut child = rustc
        .arg("-o")
        .arg(root.join(format!("{arm}.rmeta")))
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    writeln!(
        child.stdin.take().ok_or("no compiler input")?,
        "use frr_core::{{money::Money, quantity::CarHours}}; pub fn check(a: Money, b: {ty}) {{let _ = a {op} b;}}"
    )?;
    capture(root, arm, child.wait_with_output()?, code)?;
    Ok(())
}

pub(super) fn run(candidate: &str, parent: &str, dir: &Path) -> Result<()> {
    pinned(candidate, parent)?;
    let host = host_name();
    require(
        HOSTS.contains(&host.as_str()) && cfg!(debug_assertions),
        "expected a reference host in debug",
    )?;
    fs::create_dir(dir)?;
    let root = fs::canonicalize(dir)?;
    let tools = build(&root)?;
    let mut lane = Lane {
        candidate: candidate.to_owned(),
        parent: parent.to_owned(),
        host: host.clone(),
        profile: "debug".into(),
        toolchain: capture(
            &root,
            "toolchain",
            Command::new("rustc").arg("-vV").output()?,
            0,
        )?,
        binaries: BTreeMap::new(),
        files: BTreeMap::new(),
    };
    for (name, path) in &tools {
        lane.binaries.insert(name.clone(), digest(&fs::read(path)?));
    }
    for (suite, expected) in SUITES {
        let list = capture(
            &root,
            &format!("{suite}.list"),
            Command::new(&tools[suite]).arg("--list").output()?,
            0,
        )?;
        controls::inventory(&list, expected)?;
        lane.files.insert(format!("{suite}.list"), list);
    }
    // Enumerate BOTH targets before evaluating either.
    for (suite, _) in SUITES {
        let stdout = capture(
            &root,
            suite,
            Command::new(&tools[suite])
                .arg("--test-threads=1")
                .output()?,
            0,
        )?;
        lane.files.insert(format!("{suite}.stdout"), stdout);
    }
    for (name, op, ty, code) in [
        ("money", "==", "Money", 0),
        ("units", "==", "CarHours", 1),
        ("sum", "+", "CarHours", 1),
    ] {
        compile(&root, &tools["frr_core"], name, op, ty, code)?;
        lane.files.insert(
            format!("{name}.stderr"),
            fs::read_to_string(root.join(format!("{name}.stderr")))?,
        );
    }
    let mutations = root.join("mutations.json");
    let output = Command::new(&tools["xtask"])
        .args(["mutants", "--only", MID, "--only", UNITS, "--report"])
        .arg(&mutations)
        .arg("--capture-dir")
        .arg(root.join("activated"))
        .env("RUST_TEST_THREADS", "1")
        .output()?;
    capture(&root, "mutations", output, 0)?;
    lane.files
        .insert("mutations.json".into(), fs::read_to_string(&mutations)?);
    for id in [MID, UNITS] {
        for stream in ["stdout", "stderr"] {
            let name = format!("{id}.{stream}");
            lane.files.insert(
                name.clone(),
                fs::read_to_string(root.join("activated").join(name))?,
            );
        }
    }
    let child = root.join("child");
    let out = Command::new("bash")
        .arg(format!("e2e/{CHILD}.sh"))
        .env("AMOUNT_RESULT_BIN", &tools["amount_result"])
        .env("TYPED_EQ_BIN", &tools["typed_eq"])
        .env("XTASK_BIN", &tools["xtask"])
        .env("FRR_HARNESS_BIN", &tools["frr-harness"])
        .env("DR_MUTATION_REPORT", &mutations)
        .env("E2E_RUN_DIR", &child)
        .env("E2E_RUN_ID", format!("{parent}-{host}"))
        .env("E2E_SCRIPT", CHILD)
        .env_remove("E2E_PLANT")
        .output()?;
    capture(&root, "child", out, 0)?;
    for name in [
        "plan.json",
        "log.jsonl",
        "case13_control.json",
        "case13_mutant.json",
        "case14_control.json",
        "case14_mutant.json",
        "case14_lint/contracts.json",
        "case14_lint/registries/equations.toml",
    ] {
        lane.files
            .insert(name.into(), fs::read_to_string(child.join(name))?);
    }
    for (name, path) in &tools {
        require(
            lane.binaries[name] == digest(&fs::read(path)?),
            "executable changed during collection",
        )?;
    }
    controls::bind(&lane, candidate, parent, &host)?;
    controls::validate(&lane)?;
    let bytes = serde_json::to_vec(&lane)?;
    write(&root.join("inputs.json"), &bytes)?;
    println!("{} {parent} {host} {}", candidate, digest(&bytes));
    Ok(())
}
