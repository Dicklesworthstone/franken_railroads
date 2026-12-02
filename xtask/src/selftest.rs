//! `cargo xtask selftest` (BD-0003.11; plan §44.4 closing paragraph): Corpus
//! A of the planted-violation corpus `tools/plan-check/fixtures/corpus.toml`.
//!
//! Each xtask check runs twice on scratch copies of its clean fixture
//! (`xtask/fixtures/<check>/clean`). The unmodified copy is the clean control
//! and must fail nothing. The copy with the check's one planted violation must
//! fail exactly the manifest's rule name. The plan rules' plants (Corpora B and
//! C) and the clean plan run under `cargo xtask plan-check --corpus`.
//!
//! Output: JSON lines `{"corpus": "A", "id", "step": "clean"|"plant", "rule",
//! "observed", "verdict"}` (with `why` on a failure) in manifest order, then a
//! summary line. The lines hold no paths or times, so two runs are
//! byte-identical. Exit 0 when every control and plant passes, 3 otherwise, 2
//! on a usage or manifest error. Scratch copies go under `--scratch`
//! (`<repo>/target/selftest` by default) and are left in place.

use crate::{caps, deny, det, lifts, loc, registry};
use serde_json::{Value as Json, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const MANIFEST: &str = "tools/plan-check/fixtures/corpus.toml";
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_IO: u8 = 5;

/// Corpus A: manifest id -> fixture directory under `xtask/fixtures/`.
pub const CHECKS: [(&str, &str); 6] = [
    ("check-det", "det"),
    ("check-caps", "caps"),
    ("check-lifts", "lifts"),
    ("registry-check", "registry"),
    ("loc", "loc"),
    ("cargo-deny", "deny"),
];

pub struct Options {
    pub repo: PathBuf,
    pub manifest: PathBuf,
    pub scratch: PathBuf,
    /// Corpus A ids to run; all when empty.
    pub only: Vec<String>,
    /// `YYYY-MM-DD` for cargo-deny's review dates.
    pub today: String,
    pub cargo_deny: PathBuf,
}

/// One Corpus A entry of the manifest.
#[derive(Debug, Clone)]
pub struct Entry {
    pub id: String,
    pub rule: String,
}

/// Corpus A's entries, in manifest order.
pub fn manifest(path: &Path) -> Result<Vec<Entry>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let doc: toml::Table = text
        .parse()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let plants = doc
        .get("plant")
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("{}: no [[plant]] tables", path.display()))?;
    let mut out = Vec::new();
    for p in plants {
        let field = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        if field("corpus") == "A" {
            out.push(Entry {
                id: field("id"),
                rule: field("rule"),
            });
        }
    }
    Ok(out)
}

static N: AtomicUsize = AtomicUsize::new(0);

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for e in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let e = e.map_err(|e| e.to_string())?;
        let dest = to.join(e.file_name());
        if e.file_type().map_err(|e| e.to_string())?.is_dir() {
            copy_dir(&e.path(), &dest)?;
        } else {
            fs::copy(e.path(), &dest).map_err(|e| format!("{}: {e}", dest.display()))?;
        }
    }
    Ok(())
}

fn edit(ws: &Path, rel: &str, f: impl FnOnce(&str) -> String) -> Result<(), String> {
    let p = ws.join(rel);
    let s = fs::read_to_string(&p).map_err(|e| format!("{rel}: {e}"))?;
    let t = f(&s);
    if t == s {
        return Err(format!("the plant changed nothing in {rel}"));
    }
    fs::write(&p, t).map_err(|e| format!("{rel}: {e}"))
}

fn put(ws: &Path, rel: &str, text: &str) -> Result<(), String> {
    let p = ws.join(rel);
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).map_err(|e| format!("{rel}: {e}"))?;
    }
    fs::write(&p, text).map_err(|e| format!("{rel}: {e}"))
}

// ------------------------------------------------------------ cargo-deny

/// The fixture advisory database's URL and the directory cargo-deny derives
/// from it (as in `tests/deny.rs`).
const DB_URL: &str = "https://fixture.invalid/frr/advisory-db";
const DB_DIR: &str = "advisory-db-772d7cbaaadc5dd7";

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let o = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !o.status.success() {
        return Err(format!(
            "git {args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// Commit the fixture's advisory snapshot and write the committed policy
/// with the database moved to it.
fn deny_prepare(repo: &Path, ws: &Path, today: &str) -> Result<(), String> {
    let db = ws.join("dbs").join(DB_DIR);
    copy_dir(&ws.join("advisory-db"), &db)?;
    git(&db, &["init", "-q"])?;
    git(&db, &["add", "-A"])?;
    git(&db, &["commit", "-q", "-m", "fixture advisories"])?;
    let rev = git(&db, &["rev-parse", "HEAD"])?;
    let policy =
        fs::read_to_string(repo.join("deny.toml")).map_err(|e| format!("deny.toml: {e}"))?;
    let mut out = Vec::new();
    for line in policy.lines() {
        if line.trim_start().starts_with("# frr-advisory-snapshot:") {
            out.push(format!(
                "# frr-advisory-snapshot: url={DB_URL} rev={rev} dir={DB_DIR} date={today}"
            ));
        } else if line.starts_with("db-path = ") {
            out.push(format!("db-path = \"{}\"", ws.join("dbs").display()));
        } else if line.starts_with("db-urls = ") {
            out.push(format!("db-urls = [\"{DB_URL}\"]"));
        } else {
            out.push(line.to_string());
        }
    }
    put(ws, "deny.toml", &(out.join("\n") + "\n"))
}

// ------------------------------------------------------------ registry

/// Regenerate the fixture's three artifacts from its refusal registry, so the
/// planted registry change shows only its own rule (as in
/// `tests/lifts_registry.rs`).
fn registry_regenerate(ws: &Path) -> Result<(), String> {
    let text =
        fs::read_to_string(ws.join("registries/refusals.toml")).map_err(|e| e.to_string())?;
    let doc: toml::Table = text.parse().map_err(|e| format!("refusals.toml: {e}"))?;
    let rows: Vec<&toml::Table> = doc
        .get("code")
        .and_then(|v| v.as_array())
        .ok_or("refusals.toml: no [[code]] rows")?
        .iter()
        .filter_map(|v| v.as_table())
        .collect();
    let cols: Vec<String> = ["id", "name", "exit"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    put(
        ws,
        "generated/refusals.tsv",
        &registry::render_tsv(&rows, &cols),
    )?;
    let ids: Vec<&str> = rows
        .iter()
        .filter_map(|r| r.get("id").and_then(|v| v.as_str()))
        .collect();
    put(
        ws,
        "docs/generated/refusals.md",
        &ids.iter().map(|i| format!("## {i}\n")).collect::<String>(),
    )?;
    put(
        ws,
        "src/refusal_dispatch.rs",
        &ids.iter()
            .map(|i| format!("\"{i}\" => Some(1),\n"))
            .collect::<String>(),
    )
}

// ------------------------------------------------------------ plants

const DET_CLOCK: &str = "\npub fn stamp() -> u64 {\n    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)\n}\n";

/// Plant `id`'s one violation in the workspace `ws`.
fn plant(id: &str, ws: &Path) -> Result<(), String> {
    match id {
        // `SystemTime::now()` in the strict crate `pure` (BD-0003.1).
        "check-det" => edit(ws, "crates/pure/src/lib.rs", |s| s.to_string() + DET_CLOCK),
        // A SweepRegion restricted to IO = 1, above its ceiling (BD-0003.2).
        "check-caps" => edit(ws, "crates/fixture-runtime/src/regions.rs", |s| {
            s.replacen(
                "cx.restrict::<CapSet<true, true, false, false, false>>()",
                "cx.restrict::<CapSet<true, true, false, true, false>>()",
                1,
            )
        }),
        // A lifted file edited after registration (BD-0003.3).
        "check-lifts" => edit(ws, "crates/alpha/src/lifted/philox.rs", |s| {
            s.replace("0xD251_1F53", "0xD251_1F54")
        }),
        // RC-706, an App. B.6 tombstone, reused as a live code (BD-0003.3).
        "registry-check" => {
            edit(ws, "registries/refusals.toml", |s| {
                match s.find("\n[[tombstone]]") {
                    Some(at) => format!(
                        "{}\n[[code]]\nid = \"RC-706\"\nname = \"planted\"\nexit = 3\nfamily = \"planted\"\n{}",
                        &s[..at],
                        &s[at..]
                    ),
                    None => s.to_string(),
                }
            })?;
            registry_regenerate(ws)
        }
        // Crate `alpha` one production line over its cap, with no
        // budget-protocol record (BD-0003.4).
        "loc" => edit(ws, "crates/alpha/src/lib.rs", |s| {
            s.to_string() + "pub const SIX: u32 = 6;\n"
        }),
        // A GPL-licensed dependency, which the licence policy refuses
        // (BD-0003.5).
        "cargo-deny" => edit(ws, "crates/frr-core/Cargo.toml", |s| {
            s.to_string() + "gpl-dep = { path = \"../../vendor/gpl-dep\" }\n"
        }),
        _ => Err(format!("no Corpus A plant for {id}")),
    }
}

/// Run `id`'s check on `ws` and return the rule names that fail.
fn observe(id: &str, ws: &Path, opt: &Options) -> Result<BTreeSet<String>, String> {
    let own = |s: BTreeSet<&str>| s.into_iter().map(str::to_string).collect();
    let err = |(c, e): (u8, String)| format!("{id} exit {c}: {e}");
    let repo = ws.to_path_buf();
    match id {
        "check-det" => det::run(&det::Options {
            registry: ws.join("registries/determinism.toml"),
            repo,
            fixture: Some("clean".into()),
            locked: false,
            online: false,
        })
        .map(|r| own(r.rules_hit()))
        .map_err(err),
        "check-caps" => caps::run(&caps::Options {
            repo,
            registry: PathBuf::from("registries/regions.toml"),
            key_sites: PathBuf::from(caps::KEY_SITES),
        })
        .map(|r| own(r.rules()))
        .map_err(err),
        "check-lifts" => lifts::run(&lifts::Options {
            repo,
            lifts: PathBuf::from("registries/lifts.toml"),
        })
        .map(|r| own(r.rules()))
        .map_err(err),
        "registry-check" => registry::run(&registry::Options {
            repo,
            target: "registries".into(),
        })
        .map(|r| own(r.rules()))
        .map_err(err),
        "loc" => loc::run(&loc::Options {
            caps: ws.join("registries/loc_caps.toml"),
            lifts: ws.join("registries/lifts.toml"),
            repo,
            base: None,
        })
        .map(|r| own(r.rules_hit()))
        .map_err(err),
        "cargo-deny" => deny::run(&deny::Options {
            config: ws.join("deny.toml"),
            repo,
            today: opt.today.clone(),
            cargo_deny: opt.cargo_deny.clone(),
        })
        .map(|r| {
            r.failed()
                .into_iter()
                .map(|c| format!("deny/{c}"))
                .collect()
        })
        .map_err(err),
        _ => Err(format!("{id} is not an xtask check of Corpus A")),
    }
}

/// A fresh scratch copy of `id`'s clean fixture, prepared to run.
fn workspace(id: &str, step: &str, opt: &Options) -> Result<PathBuf, String> {
    let dir = CHECKS
        .iter()
        .find(|(c, _)| *c == id)
        .map(|(_, d)| *d)
        .ok_or_else(|| format!("{id} is not an xtask check of Corpus A"))?;
    let n = N.fetch_add(1, Ordering::SeqCst);
    let ws = opt
        .scratch
        .join(format!("{id}-{step}-{}-{n}", std::process::id()));
    copy_dir(
        &opt.repo.join("xtask/fixtures").join(dir).join("clean"),
        &ws,
    )?;
    if id == "cargo-deny" {
        deny_prepare(&opt.repo, &ws, &opt.today)?;
    }
    Ok(ws)
}

fn step(e: &Entry, name: &str, opt: &Options) -> Json {
    let got = workspace(&e.id, name, opt).and_then(|ws| {
        if name == "plant" {
            plant(&e.id, &ws)?;
        }
        observe(&e.id, &ws, opt)
    });
    let mut line = json!({"corpus": "A", "id": e.id, "step": name, "rule": e.rule});
    let why = match &got {
        Err(err) => Some(err.clone()),
        Ok(seen) if name == "clean" && !seen.is_empty() => {
            Some("the clean control must fail nothing".to_string())
        }
        Ok(seen) if name == "plant" && *seen != BTreeSet::from([e.rule.clone()]) => {
            Some(format!("the plant must fail exactly {}", e.rule))
        }
        Ok(_) => None,
    };
    line["observed"] = json!(got.unwrap_or_default());
    line["verdict"] = json!(if why.is_some() { "fail" } else { "pass" });
    if let Some(w) = why {
        line["why"] = json!(w);
    }
    line
}

/// The report lines (controls and plants in manifest order, then the
/// summary) and the exit status.
pub fn run(opt: &Options) -> Result<(Vec<Json>, u8), (u8, String)> {
    let entries = manifest(&opt.manifest).map_err(|e| (EXIT_USAGE, e))?;
    if let Some(x) = opt
        .only
        .iter()
        .find(|x| !entries.iter().any(|e| &e.id == *x))
    {
        return Err((EXIT_USAGE, format!("--only {x}: no Corpus A entry")));
    }
    let mut lines = Vec::new();
    for (id, _) in CHECKS {
        if !entries.iter().any(|e| e.id == id) {
            lines.push(
                json!({"corpus": "A", "id": id, "step": "manifest", "observed": [],
                "verdict": "fail", "why": "the manifest has no Corpus A entry for this check"}),
            );
        }
    }
    for e in entries
        .iter()
        .filter(|e| opt.only.is_empty() || opt.only.contains(&e.id))
    {
        lines.push(step(e, "clean", opt));
        lines.push(step(e, "plant", opt));
    }
    let count = |s: &str, v: &str| {
        lines
            .iter()
            .filter(|l| l["step"] == s && l["verdict"] == v)
            .count()
    };
    let failed = lines.iter().filter(|l| l["verdict"] == "fail").count();
    let code = if failed == 0 { 0 } else { EXIT_VIOLATIONS };
    let summary = json!({"check": "selftest", "corpus": "A", "controls_passed": count("clean", "pass"),
        "plants_passed": count("plant", "pass"), "failed": failed, "exit": code});
    lines.push(summary);
    Ok((lines, code))
}

/// `cargo xtask selftest [--repo <dir>] [--manifest <toml>] [--scratch <dir>]
/// [--only <id>]… [--today YYYY-MM-DD] [--out <jsonl>]`; `CARGO_DENY` names
/// the cargo-deny binary.
pub fn check(args: &[String]) -> ExitCode {
    let mut repo = PathBuf::from(".");
    let (mut manifest, mut scratch, mut out) = (None, None, None);
    let mut only = Vec::new();
    let mut today = deny::today_utc();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(v) = it.next() else {
            eprintln!("selftest: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => repo = PathBuf::from(v),
            "--manifest" => manifest = Some(PathBuf::from(v)),
            "--scratch" => scratch = Some(PathBuf::from(v)),
            "--only" => only.push(v.clone()),
            "--today" => today = v.clone(),
            "--out" => out = Some(PathBuf::from(v)),
            _ => {
                eprintln!("selftest: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let opt = Options {
        manifest: manifest.unwrap_or_else(|| repo.join(MANIFEST)),
        scratch: scratch.unwrap_or_else(|| repo.join("target/selftest")),
        only,
        today,
        cargo_deny: PathBuf::from(
            std::env::var("CARGO_DENY").unwrap_or_else(|_| "cargo-deny".into()),
        ),
        repo,
    };
    let (lines, code) = match run(&opt) {
        Ok(r) => r,
        Err((c, e)) => {
            eprintln!("selftest: {e}");
            return ExitCode::from(c);
        }
    };
    let body: String = lines.iter().map(|l| format!("{l}\n")).collect();
    if let Some(p) = &out
        && let Err(e) = fs::write(p, &body)
    {
        eprintln!("selftest: {}: {e}", p.display());
        return ExitCode::from(EXIT_IO);
    }
    print!("{body}");
    ExitCode::from(code)
}
