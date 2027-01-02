//! BDX-0049. Collect on each reference host, then exercise the real live
//! resolver in private directories. No mode writes a delivery filing.
//! `audit REPO LEDGER_ROOT CANDIDATE` replays a supplied registry against
//! REPO's plan and verified permanent fixtures for artifact-only gate checks.
#[path = "obligation_evidence/collect.rs"]
mod collect;
#[path = "obligation_evidence/controls.rs"]
mod controls;
#[path = "obligation_evidence/replay.rs"]
mod replay;
#[path = "obligation_evidence/runtime.rs"]
mod runtime;

use frr_harness::criteria::sha256_hex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, env, fs, io::Write, path::Path, process::ExitCode};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HOSTS: [&str; 2] = ["x86_64-linux", "aarch64-macos"];
const SUITES: [(&str, &[&str]); 2] = [
    (
        "amount_result",
        &[
            "case13_control",
            "case13_bounded_never_point",
            "unpaired_bounded",
            "paired_point",
            "pairing_label_plants",
            "sign_crossing",
            "overflow_bound",
            "unsupported_point_unresolved",
            "constructor_checks",
        ],
    ),
    ("typed_eq", &["case14_control", "case14_compile_fail"]),
];
const MID: &str = "mut-dr-13-midpoint";
const UNITS: &str = "mut-dr-14-units";
const CHILD: &str = "m0_dr_case_13_14";
const PO: &str = "PO-DET-8";

fn require(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(message.to_owned().into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", sha256_hex(bytes))
}

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

// Text is carried byte-for-byte so the receiving lane can revalidate the
// original digest, the log, and both complete libtest streams independently.
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Lane {
    candidate: String,
    parent: String,
    host: String,
    profile: String,
    toolchain: String,
    binaries: BTreeMap<String, String>,
    files: BTreeMap<String, String>,
}

impl Lane {
    fn text(&self, name: &str) -> Result<&str> {
        self.files
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| format!("missing {name} in {}", self.host).into())
    }

    fn json(&self, name: &str) -> Result<Value> {
        Ok(serde_json::from_str(self.text(name)?)?)
    }
}

fn pinned(candidate: &str, parent: &str) -> Result<()> {
    require(
        candidate.len() == 40
            && candidate
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            && option_env!("GITHUB_SHA") == Some(candidate),
        "candidate differs from this build",
    )?;
    require(
        !parent.is_empty()
            && parent.len() <= 100
            && parent
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        "invalid batch run id",
    )
}

fn read_lane(file: &str, pin: &str, candidate: &str, parent: &str, host: &str) -> Result<Lane> {
    let bytes = match fs::read(file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(format!("missing {host} batch input").into());
        }
        other => other?,
    };
    let lane = controls::decode(&bytes, pin)?;
    controls::bind(&lane, candidate, parent, host)?;
    Ok(lane)
}

fn stage(action: &str, args: &[String]) -> Result<Value> {
    let [candidate, parent, x86, x86_digest, arm, arm_digest] = args else {
        return Err("expected the two pinned inputs".into());
    };
    pinned(candidate, parent)?;
    require(
        env::var("E2E_RUN_ID").as_deref() == Ok(parent.as_str()),
        "unrelated parent run",
    )?;
    let lanes = [
        read_lane(x86, x86_digest, candidate, parent, HOSTS[0])?,
        read_lane(arm, arm_digest, candidate, parent, HOSTS[1])?,
    ];
    for lane in &lanes {
        controls::validate(lane)?;
    }
    let mut output = match action {
        "controls" => controls::report(&lanes)?,
        "transition" | "negatives" => {
            replay::exercise(Path::new(action), &lanes, action == "negatives")?
        }
        _ => return Err("unknown stage".into()),
    };
    output["candidate"] = json!(candidate);
    output["parent"] = json!(parent);
    output["inputs"] = json!([x86_digest, arm_digest]);
    output["host"] = json!(host_name());
    Ok(output)
}

fn host_name() -> String {
    format!("{}-{}", env::consts::ARCH, env::consts::OS)
}

fn main() -> ExitCode {
    let argv = env::args().skip(1).collect::<Vec<_>>();
    match argv.as_slice() {
        [cmd, args @ ..] if matches!(cmd.as_str(), "runtime-collect" | "runtime-replay") => {
            match runtime::run(cmd, args) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{cmd}: {e}");
                    ExitCode::from(3)
                }
            }
        }
        [cmd, repo, root, revision] if cmd == "audit" => {
            match replay::audit(Path::new(repo), Path::new(root), revision) {
                Ok(report) => {
                    println!("{report}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("audit: {e}");
                    ExitCode::from(3)
                }
            }
        }
        [cmd, candidate, parent, dir] if cmd == "collect" => {
            match collect::run(candidate, parent, Path::new(dir)) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("collect: {e}");
                    ExitCode::from(3)
                }
            }
        }
        [cmd, output, rest @ ..]
            if rest.len() == 6
                && matches!(cmd.as_str(), "controls" | "transition" | "negatives") =>
        {
            let (object, code) = match stage(cmd, rest) {
                Ok(result) => (result, 0),
                Err(e) => {
                    eprintln!("{cmd}: {e}");
                    // Preserve infrastructure faults as runner faults, so
                    // they cannot count as a rejected counterexample.
                    if e.is::<std::io::Error>() {
                        return ExitCode::from(3);
                    }
                    (json!({"first_mismatch":e.to_string()}), 2)
                }
            };
            if let Err(e) = write(Path::new(output), object.to_string().as_bytes()) {
                eprintln!("write {output}: {e}");
                return ExitCode::from(3);
            }
            ExitCode::from(code)
        }
        _ => {
            eprintln!("expected collect REV RUN NEW_DIR or STAGE OUT REV RUN X86 SHA ARM SHA");
            ExitCode::from(4)
        }
    }
}
