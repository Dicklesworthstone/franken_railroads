//! BD-0003.2 cases 1–10: `cargo xtask check-caps` over scratch copies of
//! `xtask/fixtures/caps/clean/` (scanned, never compiled), one plant per
//! case; case 8 compares `registries/regions.toml` with the plan's §33.4
//! table.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::caps::{self, Options, Report};

static N: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn fixture(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("caps-{name}-{}-{n}", std::process::id()));
    copy_dir(&root().join("xtask/fixtures/caps/clean"), &d);
    d
}

fn edit(ws: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let p = ws.join(rel);
    let s = fs::read_to_string(&p).unwrap();
    let t = f(s.clone());
    assert_ne!(s, t, "edit of {rel} changed nothing");
    fs::write(&p, t).unwrap();
}

fn append(ws: &Path, rel: &str, text: &str) {
    edit(ws, rel, |s| s + text);
}

fn run(ws: &Path) -> Report {
    let r = caps::run(&Options {
        repo: ws.to_path_buf(),
        registry: PathBuf::from("registries/regions.toml"),
        key_sites: PathBuf::from(caps::KEY_SITES),
    })
    .unwrap_or_else(|(c, e)| panic!("check-caps exit {c}: {e}"));
    eprint!("{}", r.lines());
    r
}

fn only(r: &Report, rule: &str) -> Vec<(String, String)> {
    assert_eq!(
        r.rules(),
        BTreeSet::from([caps::RULES.into_iter().find(|x| *x == rule).unwrap()]),
        "{}",
        r.lines()
    );
    r.findings
        .iter()
        .map(|f| (f.path.clone(), f.detail.clone()))
        .collect()
}

const REGIONS: &str = "crates/fixture-runtime/src/regions.rs";
const MODEL: &str = "crates/fixture-model/src/lib.rs";
const STEP: &str = "crates/fixture-model/src/step.rs";

/// Case 1.
#[test]
fn caps_ceiling_exceeded() {
    let ws = fixture("ceiling");
    edit(&ws, REGIONS, |s| {
        s.replacen(
            "cx.restrict::<CapSet<true, true, false, false, false>>()",
            "cx.restrict::<CapSet<true, true, false, true, false>>()",
            1,
        )
    });
    let f = only(&run(&ws), "caps/ceiling-exceeded");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].1
            .starts_with("SweepRegion: IO = 1 above its ceiling 1,1,0,0,0"),
        "{f:?}"
    );

    // A region alias above its row fails the same way.
    let ws = fixture("ceiling-alias");
    edit(&ws, REGIONS, |s| {
        s.replacen(
            "CapSet<true, true, false, true, false>;",
            "CapSet<true, true, true, true, false>;",
            1,
        )
    });
    let f = only(&run(&ws), "caps/ceiling-exceeded");
    assert_eq!(f.len(), 1);
    assert!(f[0].1.starts_with("DaemonRegion: RANDOM = 1"), "{f:?}");
}

/// Case 2: an unregistered module, and a function whose path only shares a
/// prefix with a registered site.
#[test]
fn caps_unregistered_constructor() {
    let ws = fixture("unregistered");
    append(
        &ws,
        "crates/fixture-runtime/src/lib.rs",
        "pub mod backdoor;\n",
    );
    fs::write(
        ws.join("crates/fixture-runtime/src/backdoor.rs"),
        "use asupersync::cx::{ChildRegionSpec, Cx};\n\npub fn widen(cx: &Cx, spec: ChildRegionSpec) {\n    let _ = cx.open_child_region(spec);\n}\n",
    )
    .unwrap();
    append(
        &ws,
        REGIONS,
        "\npub fn open_sweep_unchecked(cx: &Cx) -> Cx<SweepRegion> {\n    cx.restrict::<SweepRegion>()\n}\n",
    );
    let f = only(&run(&ws), "caps/unregistered-constructor");
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(f.iter().any(|(p, d)| p.ends_with("backdoor.rs")
        && d.contains("open_child_region called in fixture_runtime::backdoor::widen")));
    assert!(f.iter().any(|(p, d)| p == REGIONS
        && d.contains("restrict called in fixture_runtime::regions::open_sweep_unchecked")));
}

/// Case 3.
#[test]
fn caps_cx_in_model() {
    let ws = fixture("cx");
    append(
        &ws,
        MODEL,
        "\npub fn tick(cx: &asupersync::cx::Cx, x: u64) -> u64 {\n    let _ = cx;\n    x\n}\n",
    );
    let f = only(&run(&ws), "caps/cx-in-model");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].0, MODEL);
}

/// Case 4.
#[test]
fn caps_prohibited_process() {
    let ws = fixture("process");
    append(
        &ws,
        STEP,
        "\npub fn run() -> bool {\n    std::process::Command::new(\"true\").status().is_ok()\n}\n",
    );
    let f = only(&run(&ws), "caps/prohibited-io");
    assert_eq!(f.len(), 1);
    assert!(f[0].1.starts_with("std::process::Command"), "{f:?}");
}

/// Case 5.
#[test]
fn caps_prohibited_net() {
    let ws = fixture("net");
    append(
        &ws,
        STEP,
        "\nuse std::net::TcpStream;\n\npub fn dial() -> bool {\n    TcpStream::connect(\"127.0.0.1:9\").is_ok()\n}\n",
    );
    let f = only(&run(&ws), "caps/prohibited-io");
    assert_eq!(f.len(), 1);
    assert!(f[0].1.starts_with("std::net::TcpStream"), "{f:?}");
}

/// Case 6; `std::env::consts` is a compile-time constant, not a read.
#[test]
fn caps_env_read() {
    let ws = fixture("env");
    append(
        &ws,
        STEP,
        "\npub const OS: &str = std::env::consts::OS;\n\npub fn home() -> Option<String> {\n    std::env::var(\"HOME\").ok()\n}\n",
    );
    let f = only(&run(&ws), "caps/prohibited-io");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].1.starts_with("std::env::var"), "{f:?}");
}

/// Case 7.
#[test]
fn caps_remote_on() {
    let ws = fixture("remote");
    edit(&ws, "registries/regions.toml", |s| {
        s.replacen("caps = \"1,1,0,0,0\"", "caps = \"1,1,0,0,1\"", 1)
    });
    let f = only(&run(&ws), "caps/remote-on");
    assert_eq!(f.len(), 1);
    assert!(f[0].1.contains("SweepRegion has REMOTE = 1"), "{f:?}");
}

/// The §33.4 table: (names, mask) per row.
fn plan_rows() -> Vec<(Vec<String>, String)> {
    let plan =
        fs::read_to_string(root().join("COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md")).unwrap();
    let at = plan.find("\n### 33.4 ").expect("§33.4");
    let sec = &plan[at..at + plan[at + 1..].find("\n### ").unwrap()];
    let ticks = |cell: &str| -> Vec<String> {
        cell.split('`')
            .skip(1)
            .step_by(2)
            .map(str::to_string)
            .collect()
    };
    sec.lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let cells: Vec<&str> = l.split('|').collect();
            (ticks(cells[1]), ticks(cells[2]).into_iter().next().unwrap())
        })
        .collect()
}

/// Case 8.
#[test]
fn caps_table_matches_plan() {
    let plan = plan_rows();
    assert_eq!(plan.len(), 9, "{plan:?}");
    let (reg, _) = caps::load(&root().join("registries/regions.toml")).unwrap();
    let ours: Vec<(Vec<String>, String)> = reg
        .region
        .iter()
        .map(|r| (r.names.clone(), r.caps.clone()))
        .collect();
    assert_eq!(ours, plan);
    assert!(
        reg.region
            .iter()
            .all(|r| caps::mask(&r.caps).is_some_and(|m| !m[4])),
        "REMOTE stays off"
    );
}

/// Case 9.
#[test]
fn caps_clean_control() {
    let r = run(&fixture("clean"));
    assert_eq!(r.exit(), caps::EXIT_OK);
    assert_eq!(
        r.scanned,
        ["fixture-model", "fixture-runtime", "fixture-shell"]
    );
    assert_eq!(r.absent, ["absent-pure"]);
}

/// Case 10: two runs, byte-identical JSON lines (with findings present).
#[test]
fn caps_output_stable() {
    let ws = fixture("stable");
    append(
        &ws,
        STEP,
        "\npub fn home() -> Option<String> {\n    std::env::var(\"HOME\").ok()\n}\n",
    );
    append(&ws, MODEL, "\npub fn tick(cx: &Cx) {}\n");
    let go = |n: &str| {
        let out = ws.join(format!("{n}.jsonl"));
        let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["check-caps", "--repo"])
            .arg(&ws)
            .arg("--out")
            .arg(&out)
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(3),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        let file = fs::read(&out).unwrap();
        assert_eq!(file, o.stdout);
        file
    };
    let (a, b) = (go("a"), go("b"));
    assert_eq!(a, b);
    let text = String::from_utf8(a).unwrap();
    assert_eq!(text.lines().count(), 3, "{text}");
    assert!(
        !text.contains(&*root().to_string_lossy()) && !text.contains(&*ws.to_string_lossy()),
        "no host paths"
    );
}

const RUNTIME_LIB: &str = "crates/fixture-runtime/src/lib.rs";
const KEY_SITES_REL: &str = "registries/key_sites.toml";

/// BD-0012.1 test 4 (`lint::key_construction_sites`). Planted: a checked
/// `EntityKey` constructor in a crate with no registered site fails with
/// `caps/key-construction`, as does a new key row's constructor passed as a
/// function value; the same call inside a `#[cfg(test)]` fixture module,
/// inside the declaring module, or at a site registered as data (BDX-0011's
/// way of adding rows) passes.
#[test]
fn key_construction_sites() {
    let plant = "\npub fn mint_anywhere(kind: EntityKind) -> EntityKey {\n    EntityKey::new_checked(kind, 1).unwrap()\n}\n";
    let ws = fixture("key-out-of-site");
    append(&ws, RUNTIME_LIB, plant);
    let f = only(&run(&ws), "caps/key-construction");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].0, RUNTIME_LIB);
    assert!(
        f[0].1
            .contains("EntityKey::new_checked in fixture_runtime::mint_anywhere"),
        "{f:?}"
    );

    // The same call in a test-only fixture module passes.
    let ws = fixture("key-fixture-module");
    append(
        &ws,
        RUNTIME_LIB,
        &format!("\n#[cfg(test)]\nmod fixtures {{\n    use super::*;\n{plant}}}\n"),
    );
    assert_eq!(run(&ws).exit(), caps::EXIT_OK);

    // In the declaring module it is the definition, not a construction site.
    let ws = fixture("key-home");
    append(&ws, RUNTIME_LIB, "pub mod keys;\n");
    fs::write(ws.join("crates/fixture-runtime/src/keys.rs"), plant).unwrap();
    assert_eq!(run(&ws).exit(), caps::EXIT_OK);

    // Registered as data, the out-of-site call passes.
    let ws = fixture("key-registered");
    append(&ws, RUNTIME_LIB, plant);
    append(
        &ws,
        KEY_SITES_REL,
        "\n[[site]]\nsite = \"fixture_runtime::mint_anywhere\"\nrole = \"mint\"\n",
    );
    assert_eq!(run(&ws).exit(), caps::EXIT_OK);

    // A new key row (BDX-0011's YardId): unguarded until it is listed, then
    // its constructor, passed as a function value, needs a registered site.
    let yard = "\npub fn yards(raw: &[u32]) -> Vec<YardId> {\n    raw.iter().copied().map(YardId::new_checked).collect()\n}\n";
    let ws = fixture("key-new-row");
    append(&ws, RUNTIME_LIB, yard);
    assert_eq!(run(&ws).exit(), caps::EXIT_OK, "YardId is not guarded yet");
    edit(&ws, KEY_SITES_REL, |s| {
        s.replace("\"TrackId\"]", "\"TrackId\", \"YardId\"]")
    });
    let f = only(&run(&ws), "caps/key-construction");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].1
            .contains("YardId::new_checked in fixture_runtime::yards"),
        "{f:?}"
    );
    append(
        &ws,
        KEY_SITES_REL,
        "\n[[site]]\nsite = \"fixture_runtime::yards\"\nrole = \"decode\"\n",
    );
    assert_eq!(run(&ws).exit(), caps::EXIT_OK);
}

/// The key registry is required and its rows are checked: a missing file,
/// an unknown role and a repeated site are usage errors, never a skip.
#[test]
fn key_sites_registry_refusals() {
    let opts = |ws: &Path| Options {
        repo: ws.to_path_buf(),
        registry: PathBuf::from("registries/regions.toml"),
        key_sites: PathBuf::from(caps::KEY_SITES),
    };
    let ws = fixture("key-missing");
    fs::rename(
        ws.join(KEY_SITES_REL),
        ws.join("registries/key_sites.moved"),
    )
    .unwrap();
    let (code, e) = caps::run(&opts(&ws)).unwrap_err();
    assert_eq!(code, caps::EXIT_USAGE, "{e}");
    for (name, row) in [
        (
            "key-role",
            "\n[[site]]\nsite = \"fixture_runtime::a\"\nrole = \"anything\"\n",
        ),
        (
            "key-repeat",
            "\n[[site]]\nsite = \"fixture_runtime::a\"\nrole = \"mint\"\n\n[[site]]\nsite = \"fixture_runtime::a\"\nrole = \"decode\"\n",
        ),
    ] {
        let ws = fixture(name);
        append(&ws, KEY_SITES_REL, row);
        let (code, e) = caps::run(&opts(&ws)).unwrap_err();
        assert_eq!(code, caps::EXIT_USAGE, "{name}: {e}");
        eprintln!("{name}: {e}");
    }
}

/// The committed guard covers every guarded home module (`frr-core::key` plus
/// any `extra_homes` such as `frr-core::time::witness` for `RecordStamp`) and
/// names no type that is not declared there, so a guarded type added without
/// its guard entry fails here.
#[test]
fn key_sites_cover_key_rs() {
    let keys = caps::load_key_sites(&root().join(caps::KEY_SITES)).unwrap();
    let guarded: BTreeSet<&str> = keys.guard.types.iter().map(String::as_str).collect();
    let mut sources = vec![fs::read_to_string(root().join("crates/frr-core/src/key.rs")).unwrap()];
    for extra in &keys.guard.extra_homes {
        // `<crate>::<module…>::<GuardedType>`: read the declaring module.
        let (module, _ty) = extra.rsplit_once("::").expect("extra home names its type");
        let mut parts = module.split("::");
        let krate = parts.next().expect("crate segment").replace('_', "-");
        let mut path = root().join("crates").join(krate).join("src");
        let rest: Vec<&str> = parts.collect();
        for seg in &rest[..rest.len().saturating_sub(1)] {
            path = path.join(seg);
        }
        let leaf = rest.last().expect("module leaf");
        sources.push(fs::read_to_string(path.join(format!("{leaf}.rs"))).unwrap());
    }
    let mut declared = BTreeSet::new();
    // Types whose own top-level `impl` defines a guarded constructor.
    for src in &sources {
        let mut current: Option<String> = None;
        for line in src.lines() {
            let l = line.trim_start();
            if let Some(mut rest) = line.strip_prefix("impl") {
                // Skip `impl<…>` generics, then take the self type (after `for`).
                if rest.starts_with('<') {
                    let mut depth = 0usize;
                    let end = rest
                        .char_indices()
                        .find(|&(_, c)| {
                            depth = match c {
                                '<' => depth + 1,
                                '>' => depth - 1,
                                _ => depth,
                            };
                            c == '>' && depth == 0
                        })
                        .map_or(rest.len(), |(i, _)| i + 1);
                    rest = &rest[end..];
                }
                let rest = rest.rsplit(" for ").next().unwrap_or(rest);
                current = rest
                    .split(['<', ' ', '{'])
                    .find(|w| !w.is_empty())
                    .map(str::to_string);
            } else if line.starts_with('}') {
                current = None;
            }
            let defines = keys.guard.constructors.iter().any(|c| {
                l.starts_with(&format!("pub fn {c}("))
                    || l.starts_with(&format!("pub const fn {c}("))
            });
            if defines && let Some(t) = &current {
                declared.insert(t.clone());
            }
        }
    }
    // Types the key macros declare (each macro defines `new_checked`).
    let key_src = &sources[0];
    for mac in ["integer_keys! {", "digest_references! {", "text_keys! {"] {
        let at = key_src
            .find(&format!("\n{mac}"))
            .unwrap_or_else(|| panic!("{mac}"));
        let body = &key_src[at + mac.len() + 1..];
        let body = &body[..body.find("\n}").unwrap()];
        for item in body.split(',') {
            let name: String = item
                .trim()
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            if !name.is_empty() {
                declared.insert(name);
            }
        }
    }
    let declared: BTreeSet<&str> = declared.iter().map(String::as_str).collect();
    eprintln!(
        "guarded homes declare {} constructor-bearing types",
        declared.len()
    );
    assert!(
        declared.contains("EntityKey")
            && declared.contains("GateId")
            && declared.contains("TrackId")
            && declared.contains("RecordStamp")
    );
    assert_eq!(
        declared.difference(&guarded).collect::<Vec<_>>(),
        Vec::<&&str>::new(),
        "key/stamp types with a checked constructor missing from [guard] types"
    );
    assert_eq!(
        guarded.difference(&declared).collect::<Vec<_>>(),
        Vec::<&&str>::new(),
        "[guard] types not declared in guarded homes"
    );
}

/// BD-0013.3 test 9 (`witness::record_stamp_shape` construction-lint leg):
/// `RecordStamp::new_checked` outside its declaring module and outside any
/// registered ledger minting site fails `caps/key-construction`; registering
/// the site or declaring it inside `extra_homes` passes.
#[test]
fn record_stamp_construction_lint() {
    let plant = "\npub fn spoof_stamp(ts: i64, anchor: [u8; 32]) -> RecordStamp {\n    RecordStamp::new_checked(ts, anchor)\n}\n";
    let ws = fixture("record-stamp-unregistered");
    edit(&ws, KEY_SITES_REL, |s| {
        s.replace("\"TrackId\"]", "\"TrackId\", \"RecordStamp\"]")
    });
    append(&ws, RUNTIME_LIB, plant);
    let f = only(&run(&ws), "caps/key-construction");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].0, RUNTIME_LIB);
    assert!(
        f[0].1
            .contains("RecordStamp::new_checked in fixture_runtime::spoof_stamp"),
        "{f:?}"
    );

    // Registering the ledger minting site passes.
    append(
        &ws,
        KEY_SITES_REL,
        "\n[[site]]\nsite = \"fixture_runtime::spoof_stamp\"\nrole = \"mint\"\n",
    );
    assert_eq!(run(&ws).exit(), caps::EXIT_OK);

    // Declaring module listed in `extra_homes` for RecordStamp passes without a [[site]] row.
    let ws = fixture("record-stamp-extra-home");
    edit(&ws, KEY_SITES_REL, |s| {
        s.replace(
            "home = \"fixture_runtime::keys\"",
            "home = \"fixture_runtime::keys\"\nextra_homes = [\"fixture_runtime::witness::RecordStamp\"]",
        )
        .replace("\"TrackId\"]", "\"TrackId\", \"RecordStamp\"]")
    });
    append(&ws, RUNTIME_LIB, "pub mod witness;\n");
    fs::write(ws.join("crates/fixture-runtime/src/witness.rs"), plant).unwrap();
    assert_eq!(run(&ws).exit(), caps::EXIT_OK);

    // The extra home exempts only its own type: another guarded type minted in
    // the same module is still an unregistered construction.
    let other = "\npub fn spoof_track(n: u32) -> TrackId {\n    TrackId::new_checked(n)\n}\n";
    let witness = ws.join("crates/fixture-runtime/src/witness.rs");
    let mut src = fs::read_to_string(&witness).unwrap();
    src.push_str(other);
    fs::write(&witness, src).unwrap();
    let f = only(&run(&ws), "caps/key-construction");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].1
            .contains("TrackId::new_checked in fixture_runtime::witness::spoof_track"),
        "{f:?}"
    );
}

/// An extra home must name a guarded type: a bare module path, or one whose
/// last segment is not in `types`, is refused at load.
#[test]
fn key_sites_extra_home_must_name_guarded_type() {
    let base = fs::read_to_string(root().join(caps::KEY_SITES)).unwrap();
    for (tag, bad) in [
        ("bare-module", "extra_homes = [\"frr_core::time::witness\"]"),
        (
            "unguarded-type",
            "extra_homes = [\"frr_core::time::witness::NotAKey\"]",
        ),
    ] {
        let text = base.replacen(
            "extra_homes = [\"frr_core::time::witness::RecordStamp\"]",
            bad,
            1,
        );
        assert_ne!(text, base, "{tag}: replacement must modify the registry");
        let dir =
            std::env::temp_dir().join(format!("frr-caps-extra-home-{tag}-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let p = dir.join("key_sites.toml");
        fs::write(&p, text).unwrap();
        let err = caps::load_key_sites(&p).expect_err(tag);
        assert!(err.contains("extra home"), "{tag}: {err}");
    }
}
