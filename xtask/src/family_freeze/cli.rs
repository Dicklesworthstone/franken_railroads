//! CLI for pre-intake registration and independent read-only checks.
use super::{
    panel,
    registration::{self as reg, Failure},
};
use frr_core::Digest;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    process::ExitCode,
    time::{SystemTime, UNIX_EPOCH},
};

const USAGE: &str = "family-freeze --root <repo> --check --pin <trusted manifest BLAKE3> [--intake-ms <UTC ms>] [--report <new file>]
family-freeze --root <repo> --probe <registration|micro|ordering|edit|fields|unversioned_edit> --pin <digest> --report <new file>
family-freeze --root <repo> --register <reviewed request JSON>
Registration reads the evaluator's existing 32-byte Shortline rotation material, then 32 independent pool bytes, from stdin. Keep both in evaluator custody. The reviewer supplies request {campaign, selection_family, index, evaluator, rotation}, commit and reviewer in JSON. Save the printed manifest pin independently for all consumers.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Decision {
    request: panel::Request,
    commit: String,
    reviewer: String,
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), Failure> {
    let mut file = File::create_new(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            Failure::Rewrite
        } else {
            Failure::Invalid
        }
    })?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| Failure::Invalid)
}

fn register(root: &Path, decision: &Path) -> Result<Value, Failure> {
    if cfg!(any(
        feature = "mut-freeze-horizon-6d",
        feature = "mut-freeze-four-atom-scorer",
        feature = "mut-freeze-unversioned-edit"
    )) {
        return Err(Failure::Invalid);
    }
    if root
        .join(reg::MANIFEST)
        .try_exists()
        .map_err(|_| Failure::Invalid)?
    {
        return Err(Failure::Rewrite);
    }
    let bytes = fs::read(decision).map_err(|_| Failure::Invalid)?;
    let approval: Decision = serde_json::from_slice(&bytes).map_err(|_| Failure::Invalid)?;
    let enrolled = panel::seal(approval.request, std::io::stdin().lock()).map_err(|message| {
        eprintln!("{message}");
        Failure::Invalid
    })?;
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Failure::Invalid)?
        .as_millis()
        .try_into()
        .map_err(|_| Failure::Invalid)?;
    let bundle = reg::prepare(root, &enrolled, &approval.commit, &approval.reviewer, ms)?;
    let pin = Digest::hash(&bundle.manifest);
    reg::verify(root, &bundle, pin, None)?;
    let [receipt, resolution] = reg::paths(ms)?;
    // The manifest publishes the decision last. Never replace a prior v1
    // registration or leave a readable manifest pointing at partial files.
    for (path, contents) in [
        (receipt.as_str(), &bundle.receipt),
        (resolution.as_str(), &bundle.resolution),
        (reg::MANIFEST, &bundle.manifest),
    ] {
        let p = root.join(path);
        fs::create_dir_all(p.parent().ok_or(Failure::Invalid)?).map_err(|_| Failure::Invalid)?;
        write_new(&p, contents)?;
    }
    probe(root, "registration", pin, None)
}

fn probe(root: &Path, step: &str, pin: Digest, intake: Option<u64>) -> Result<Value, Failure> {
    let registration = reg::load(root, pin, intake)?;
    let record = registration.record();
    let ms = registration.registered_at_ms();
    let [receipt, resolution] = reg::paths(ms)?;
    match step {
        "registration" => Ok(json!({"status":"registered","family":record["family"],
            "manifest_digest":pin, "instance_digest":record["instance_digest"],
            "registered_at_ms":ms, "receipt":receipt,"resolution":resolution,
            "receipt_sha256":registration.receipt_digest()})),
        "micro" => serde_json::to_value(reg::hand_scores(root)?).map_err(|_| Failure::Invalid),
        "ordering" => registration.order_probe(),
        "edit" | "unversioned_edit" => Ok(registration.revision_probe(step == "unversioned_edit")),
        "fields" => Ok(record.clone()),
        _ => Err(Failure::Invalid),
    }
}

fn dispatch(args: &[String]) -> Result<Value, Failure> {
    let [flag, root, rest @ ..] = args else {
        return Err(Failure::Invalid);
    };
    if flag != "--root" {
        return Err(Failure::Invalid);
    }
    let repo = Path::new(root);
    let parse = |s: &str| {
        if s.is_empty()
            && !repo
                .join(reg::MANIFEST)
                .try_exists()
                .map_err(|_| Failure::Invalid)?
        {
            return Err(Failure::Unregistered);
        }
        s.parse::<Digest>().map_err(|_| Failure::Invalid)
    };
    match rest {
        [cmd, decision] if cmd == "--register" => register(repo, Path::new(decision)),
        [cmd, opt, pin] if cmd == "--check" && opt == "--pin" => {
            probe(repo, "registration", parse(pin)?, None)
        }
        [cmd, opt, pin, when, value]
            if cmd == "--check" && opt == "--pin" && when == "--intake-ms" =>
        {
            probe(
                repo,
                "registration",
                parse(pin)?,
                Some(value.parse().map_err(|_| Failure::Invalid)?),
            )
        }
        [cmd, step, opt, pin] if cmd == "--probe" && opt == "--pin" => {
            probe(repo, step, parse(pin)?, None)
        }
        _ => Err(Failure::Invalid),
    }
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args,[s] if matches!(s.as_str(),"-h"|"--help")) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let (opts, output) = match args {
        [opts @ .., flag, path] if flag == "--report" => (opts, Some(path)),
        _ => (args, None),
    };
    let (report, status) = match dispatch(opts) {
        Ok(v) => (v, 0),
        Err(error) => {
            if error == Failure::Invalid {
                eprintln!("{USAGE}");
            }
            (error.report(), error.exit())
        }
    };
    if let Some(path) = output {
        if let Err(error) = write_new(Path::new(path), format!("{report}\n").as_bytes()) {
            eprintln!("unable to create a new mini freeze report at {path}");
            return ExitCode::from(error.exit());
        }
    } else {
        println!("{report}");
    }
    ExitCode::from(status)
}
