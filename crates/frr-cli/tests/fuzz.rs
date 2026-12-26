//! BD-0055, PO-CAB-4. Each seed and ordinal identifies one independent
//! invocation. Panics enter the real top-level handler in process, without
//! an injection switch on the production binary. Pipe faults use OS pipes.
use frr_cli::{Context, Outcome, refusal_exit, run_guarded_with};
use frr_core::{
    Digest,
    ids::{BeliefRev, Mode, SchemaId},
    refusal::{Anchor, RefusalCode, RefusalRegistry, all_rows, row},
};
use frr_verbs::{Envelope, ReqId};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::Path,
    process::{Command, Stdio},
};

const SEED: u64 = 0xcab0_0055;
const FRR: &str = env!("CARGO_BIN_EXE_frr");

#[derive(Clone, Debug, PartialEq, Eq)]
struct Case {
    args: Vec<String>,
    robot: Option<&'static str>,
    broken_pipe: bool,
    blocked_state: bool,
}

fn case(seed: u64, index: u64) -> Case {
    let d = Digest::hash(&[seed.to_be_bytes(), index.to_be_bytes()].concat());
    let b = d.as_bytes();
    let token = &d.to_string()[..12];
    let mut c = Case {
        args: Vec::new(),
        robot: [None, Some("0"), Some("1"), Some("bogus")][usize::from(b[0] % 4)],
        broken_pipe: index % 64 == 1,
        blocked_state: index % 64 == 2,
    };
    let args = match index % 64 {
        0 => vec![token],
        1 => vec!["--version"],
        2 => vec!["doctor", "plan"],
        // Bare doctor fails its state-dir check here: RC-618, exit 4 (frr-98u.4 owner ruling).
        3 => vec!["doctor"],
        4 => vec!["doctor", "apply", token],
        5 => vec!["release", "approve", "d:x"],
        6 => vec!["decide", "commit", "dp:x", "--expect-rev", "1"],
        7 => vec!["robot", "schema", "frr.dp.batch/1"],
        8 => vec!["robot", "schema", "{malformed"],
        9 => vec!["--version"],
        _ => match b[1] % 6 {
            0 => vec!["robot", "schema", token],
            1 => vec!["decide", "commit", token, "--expect-rev", token],
            2 => vec!["net", "rights", "query", "--unregistered", token],
            3 => vec!["release", token],
            4 => vec!["--version", token],
            _ => {
                let words = [
                    "verbs",
                    "--json",
                    "--cluster",
                    "--",
                    "-h",
                    "💡",
                    "--help",
                    "release",
                    "--robot",
                    token,
                ];
                b[3..3 + usize::from(b[2] % 8) + 1]
                    .iter()
                    .map(|v| words[usize::from(*v) % words.len()])
                    .collect()
            }
        },
    };
    c.args = args.into_iter().map(str::to_owned).collect();
    c
}

fn process(c: &Case) -> Outcome {
    let mut cmd = Command::new(FRR);
    cmd.args(&c.args)
        .env_remove("FRR_ROBOT")
        .env_remove("HOME")
        .env(
            "XDG_STATE_HOME",
            if c.blocked_state {
                Path::new(FRR).join("not-a-directory")
            } else {
                Path::new(FRR).with_extension("absent-state")
            },
        );
    if let Some(value) = c.robot {
        cmd.env("FRR_ROBOT", value);
    }
    if c.broken_pipe {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        cmd.stdout(Stdio::from(writer));
    }
    let out = cmd.output().unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    if stderr.contains("MUTANT_ACTIVATED:") {
        eprint!("{stderr}");
    }
    Outcome {
        exit: out
            .status
            .code()
            .and_then(|v| u8::try_from(v).ok())
            .unwrap_or_else(|| panic!("signal or invalid exit {:?}: {c:?} {stderr}", out.status)),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr,
    }
}

fn panic_case(serializer: bool) -> Outcome {
    let ctx = Context {
        stdout_tty: false,
        frr_robot: Some("1".into()),
        cwd: Path::new(FRR).into(),
        state_home: None,
    };
    run_guarded_with(&["verbs".into()], &ctx, || {
        if !serializer {
            panic!("injected handler panic");
        }
        let env = Envelope::new(
            SchemaId::new("frr.verbs", 1).unwrap(),
            ReqId("fault".into()),
            Mode::Sim,
            Anchor {
                belief_rev: BeliefRev(1),
                snapshot: None,
            },
            (),
        );
        let stdout = env.to_ndjson_line(|_| panic!("injected serialization panic"));
        Outcome {
            stdout,
            stderr: String::new(),
            exit: 0,
        }
    })
}

fn matches_code(code: &str, exit: u8) -> bool {
    code.strip_prefix("RC-")
        .and_then(|s| s.parse().ok())
        .and_then(RefusalCode::from_registered)
        .and_then(row)
        .and_then(|r| r.exit)
        .is_some_and(|e| e.0 == exit)
}

fn registered(out: &Outcome, broken_pipe: bool) -> bool {
    let exit = out.exit;
    if broken_pipe {
        return out.stdout.is_empty()
            && matches_code("RC-613", exit)
            && out.stderr.lines().any(|l| l.starts_with("frr: RC-613:"));
    }
    if out.stdout.starts_with("frr ") {
        let mut codes = out
            .stdout
            .lines()
            .filter_map(|l| l.strip_prefix("refused "));
        let code = codes.next().and_then(|s| s.split_whitespace().next());
        return codes.next().is_none()
            && match code {
                None => matches!(exit, 0 | 2),
                Some(code) => matches!(exit, 3..=9) && matches_code(code, exit),
            };
    }
    let Ok(v) = serde_json::from_str::<Value>(&out.stdout) else {
        return false;
    };
    if !v["event"].is_string() {
        return false;
    }
    match v.get("refusal") {
        None => matches!(exit, 0 | 2),
        Some(r) => {
            matches!(exit, 3..=9)
                && r["exit"] == exit
                && r["code"]
                    .as_str()
                    .is_some_and(|code| matches_code(code, exit))
        }
    }
}

fn fuzz(seed: u64, count: u64) {
    let mut histogram = BTreeMap::<u8, u64>::new();
    let mut first = None;
    let mut unregistered = 0;
    let mut invalid = 0;
    eprintln!("seed={seed} cases={count}");
    for index in 0..count {
        let c = case(seed, index);
        let phase = index % 1000;
        let out = match phase {
            10 | 11 => panic_case(phase == 11),
            _ => process(&c),
        };
        *histogram.entry(out.exit).or_default() += 1;
        let allowed = matches!(out.exit, 0 | 2..=9);
        let valid = registered(&out, c.broken_pipe);
        invalid += u64::from(!allowed);
        unregistered += u64::from(!valid);
        if (!allowed || !valid) && first.is_none() {
            first = Some(
                json!({"index":index,"args":c.args,"robot":c.robot,"exit":out.exit,
                "stderr":out.stderr.chars().take(400).collect::<String>()}),
            );
        }
    }
    let exit1 = histogram.get(&1).copied().unwrap_or(0);
    let report = json!({"seed":seed,"cases":count,"exit_histogram":histogram,"exit1":exit1,
        "invalid_exit":invalid,"unregistered":unregistered,"first_failure":first});
    println!("FRR_FUZZ_REPORT={report}");
    assert_eq!(histogram.values().sum::<u64>(), count);
    assert_eq!((exit1, invalid, unregistered), (0, 0, 0), "{report}");
}

#[test]
fn fuzz_no_exit_one() {
    fuzz(
        SEED,
        if cfg!(feature = "nightly-cab-fuzz") {
            10_000
        } else {
            1_000
        },
    )
}

#[test]
fn nonzero_exit_has_code() {
    for i in [1, 3, 4, 5, 6] {
        let c = case(SEED, i);
        let out = process(&c);
        eprintln!("{c:?} exit {}", out.exit);
        assert!(matches!(out.exit, 3..=9) && registered(&out, c.broken_pipe));
    }
    let doctor = process(&case(SEED, 3));
    assert_eq!(doctor.exit, 4, "bare doctor with an absent state dir");
    assert!(
        doctor.stdout.contains("RC-618"),
        "failing doctor names RC-618: {}",
        doctor.stdout
    );
    let out = frr_cli::run_guarded(
        &["no-such-verb".into()],
        &Context {
            stdout_tty: false,
            frr_robot: None,
            cwd: Path::new(FRR).into(),
            state_home: None,
        },
    );
    assert!(out.exit == 2 && registered(&out, false));
}

#[test]
fn exit_table_matches_registry() {
    let registry =
        RefusalRegistry::parse_and_validate(include_str!("../../../registries/refusals.toml"))
            .unwrap();
    assert_eq!(registry.rows.len(), all_rows().len());
    for r in all_rows() {
        assert_eq!(
            refusal_exit(r),
            registry.rows[&r.code.raw()].exit.map(|e| e.0),
            "RC-{}",
            r.code.raw()
        );
    }
    eprintln!(
        "{} registered refusal exits and regenerated exit table",
        registry.rows.len()
    );
    assert_eq!(
        registry.generate_artifacts().unwrap().exit_table_md,
        include_str!("../../../docs/refusals_exit_table.md")
    );
}

#[test]
fn panic_maps_to_543() {
    for serializer in [false, true] {
        let out = panic_case(serializer);
        eprintln!("serializer={serializer}, exit={}, {}", out.exit, out.stderr);
        assert_eq!(out.exit, 8);
        assert!(registered(&out, false));
        assert_eq!(
            serde_json::from_str::<Value>(&out.stdout).unwrap()["refusal"]["code"],
            "RC-543"
        );
        assert!(out.stderr.contains("bug report"));
    }
}

#[test]
fn closed_stdout_not_exit_one() {
    let c = case(SEED, 1);
    let out = process(&c);
    eprintln!(
        "real pipe without reader, exit={} stderr={}",
        out.exit, out.stderr
    );
    assert_eq!(out.exit, 5);
    assert!(registered(&out, true));
}

#[test]
fn fuzz_seed_replay() {
    let (seed, index) = (SEED, 0);
    let original = case(seed, index);
    let replay = case(seed, index);
    assert_eq!(original, replay);
    let a = process(&original);
    let b = process(&replay);
    eprintln!(
        "seed={seed}, ordinal={index}, argv={:?}, exit={}",
        original.args, a.exit
    );
    assert_eq!(a.exit, 2);
    assert_eq!((a.exit, a.stdout), (b.exit, b.stdout));
}
