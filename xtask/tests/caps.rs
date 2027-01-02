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

/// The test directories of pure crates can include out-of-line source
/// scanners. Directory names do not confer permission to read files.
#[test]
fn source_inspector_needs_a_test_build() {
    let ws = fixture("source-inspector");
    let path = "crates/fixture-model/src/tests/schema.rs";
    fs::create_dir_all(ws.join("crates/fixture-model/src/tests")).unwrap();
    append(&ws, MODEL, "\nmod tests { mod schema; }\n");
    fs::write(ws.join(path), "use std::{fs, path::Path};\n").unwrap();
    let findings = only(&run(&ws), "caps/prohibited-io");
    eprintln!("production source inspection in a tests directory: {findings:?}");
    assert_eq!(
        findings,
        [(path.to_string(), "std::fs in a pure crate".to_string())]
    );
    edit(&ws, path, |text| format!("#![cfg(test)]\n{text}"));
    assert_eq!(run(&ws).exit(), caps::EXIT_OK);
    append(&ws, STEP, "\nuse std::fs;\n");
    assert_eq!(only(&run(&ws), "caps/prohibited-io")[0].0, STEP);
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

/// BD-0065.1. Check the real entity allocator, including the refusal
/// when only a similarly named function is registered in its place.
#[test]
fn entity_lifecycle_mint_is_a_single_reviewed_site() {
    assert_key_site(
        "frr_gen::world::address::mint",
        "mint",
        "crates/frr-gen/src/world/address.rs",
        "EntityKey",
    );
}

#[test]
fn t_kern_17_compartment_is_a_fixture_only_at_the_sweep_plan() {
    assert_key_site(
        "frr_bench::t_kern_17::driver::plan",
        "fixture",
        "crates/frr-bench/src/t_kern_17/driver.rs",
        "CompartmentId",
    );
}

/// BDX-0046 and BD-0328.1. Remove one admitted name at a time. A sibling must not
/// authorize the real key constructor, even within the same compiler.
#[test]
fn generator_family_and_hazard_sites_are_exact() {
    let compiler = "crates/frr-gen/src/world/hazard/compile.rs";
    assert_key_site(
        "frr_gen::tyc5::from_registry",
        "mint",
        "crates/frr-gen/src/tyc5.rs",
        "TruthFamilyId",
    );
    assert_key_site(
        "frr_gen::world::hazard::compile::rules",
        "mint",
        compiler,
        "VariantId",
    );
    assert_key_site(
        "frr_gen::world::hazard::compile::compile_cells",
        "mint",
        compiler,
        "VariantId",
    );
    assert_key_site(
        "frr_gen::world::hazard::compile::bin_id",
        "mint",
        compiler,
        "BinId",
    );
}

/// BD-0085.3. The compiler, its fixed control fleet and the wire decoder
/// each need their own site. A neighbouring function grants no authority.
#[test]
fn t2a_segment_control_and_decode_sites_are_exact() {
    let shortline = "xtask/src/micro_t2a/shortline.rs";
    assert_key_site(
        "xtask::micro_t2a::shortline::model",
        "mint",
        shortline,
        "SegId",
    );
    assert_key_site(
        "xtask::micro_t2a::shortline::control_fleets",
        "fixture",
        shortline,
        "EntityKey",
    );
    assert_key_site(
        "frr_micro::table::wire::key",
        "decode",
        "crates/frr-micro/src/table/wire.rs",
        "SegId",
    );
}

/// BDX-0126. The two train tags and the infrastructure tag restore
/// existing identities. A sibling function cannot decode any of them.
#[test]
fn passage_payload_keys_are_guarded_at_decode() {
    assert_key_constructions(
        "frr_kernel::passage::codec::decode",
        "decode",
        "crates/frr-kernel/src/passage/codec.rs",
        &["UnitId", "UnitId", "InfraChangeId"],
    );
}

#[test]
fn crossing_record_stamp_requires_the_admission_site() {
    assert_key_site(
        "frr_ingest::tc_crossings::yard::admit",
        "mint",
        "crates/frr-ingest/src/tc_crossings/yard.rs",
        "RecordStamp",
    );
}

#[test]
fn rights_party_mint_is_separate_from_the_cab_fixture() {
    assert_key_site(
        "frr_net::rights::parties::mint",
        "mint",
        "crates/frr-net/src/rights/parties.rs",
        "PartyId",
    );
    assert_key_constructions(
        "frr_cli::net::rights::query::run",
        "fixture",
        "crates/frr-cli/src/net/rights/query.rs",
        &["RecordStamp", "PartyId", "InterchangeId", "InterchangeId"],
    );
}

fn assert_key_site(site: &str, role: &str, path: &str, key: &str) {
    assert_key_constructions(site, role, path, &[key]);
}

fn assert_key_constructions(site: &str, role: &str, path: &str, keys: &[&str]) {
    let original = root().join(caps::KEY_SITES);
    let registry = caps::load_key_sites(&original).unwrap();
    let mut rows = registry.site.iter().filter(|s| s.site == site);
    assert_eq!(rows.next().expect("registered site").role, role);
    assert!(rows.next().is_none(), "duplicate registration for {site}");
    let text = fs::read_to_string(original).unwrap();
    let changed = text.replacen(site, &format!("{site}_other"), 1);
    assert_ne!(changed, text);
    let copy = fixture(keys[0]).join(caps::KEY_SITES);
    fs::write(&copy, changed).unwrap();
    let report = caps::run(&Options {
        repo: root(),
        registry: PathBuf::from("registries/regions.toml"),
        key_sites: copy.canonicalize().unwrap(),
    })
    .unwrap();
    let hits = only(&report, "caps/key-construction");
    eprintln!("registry points to sibling of {site}: {hits:?}");
    let mut expected: Vec<_> = keys
        .iter()
        .map(|key| {
            (
                path.to_owned(),
                format!("{key}::new_checked in {site}, not a registered key site"),
            )
        })
        .collect();
    let mut actual = hits;
    expected.sort();
    actual.sort();
    assert_eq!(actual, expected);
}

/// A source file called tests.rs can also be a production module. Only an
/// actual test configuration makes these synthetic constructors test-only.
#[test]
fn brake_references_require_registered_sites_outside_test_builds() {
    let ws = fixture("brake-key-sites");
    let path = "crates/fixture-runtime/src/tests.rs";
    let plant = r#"pub fn forge(hash: Blake3) {
    let _ = QualifiedRoleRef::new_checked(hash);
    let _ = BrakeTestRuleRef::new_checked(hash);
    let _ = ExceptionRef::new_checked(hash);
}
"#;
    append(&ws, RUNTIME_LIB, "\nmod tests;\n");
    let scan = || {
        caps::run(&Options {
            repo: ws.clone(),
            registry: PathBuf::from("registries/regions.toml"),
            key_sites: root().join(caps::KEY_SITES),
        })
        .unwrap()
    };
    fs::write(ws.join(path), plant).unwrap();
    let rejected = only(&scan(), "caps/key-construction");
    eprintln!("unregistered yard brake references: {rejected:?}");
    assert_eq!(rejected.len(), 3);
    for ty in ["QualifiedRoleRef", "BrakeTestRuleRef", "ExceptionRef"] {
        assert!(
            rejected.iter().any(|(file, reason)| {
                file == path
                    && reason.contains(&format!(
                        "{ty}::new_checked in fixture_runtime::tests::forge,"
                    ))
            }),
            "missing rejection for {ty}"
        );
    }
    edit(&ws, path, |text| format!("#![cfg(test)]\n{text}"));
    assert_eq!(scan().exit(), caps::EXIT_OK);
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

fn core_service_workspace(name: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let ws = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("caps-bdx0011-{name}-{}-{n}", std::process::id()));
    fs::create_dir_all(ws.join("crates/frr-core/src/service")).unwrap();
    fs::create_dir_all(ws.join("crates/frr-yard/src")).unwrap();
    fs::create_dir_all(ws.join("registries")).unwrap();
    fs::write(
        ws.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/frr-core\", \"crates/frr-yard\"]\n",
    )
    .unwrap();
    fs::write(
        ws.join("crates/frr-core/Cargo.toml"),
        "[package]\nname = \"frr-core\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(ws.join("crates/frr-core/src/lib.rs"), "pub mod service;\n").unwrap();
    fs::copy(
        root().join("crates/frr-core/src/service.rs"),
        ws.join("crates/frr-core/src/service.rs"),
    )
    .unwrap();
    fs::copy(
        root().join("crates/frr-core/src/service/wire.rs"),
        ws.join("crates/frr-core/src/service/wire.rs"),
    )
    .unwrap();
    fs::copy(
        root().join("crates/frr-core/src/service/traffic.rs"),
        ws.join("crates/frr-core/src/service/traffic.rs"),
    )
    .unwrap();
    fs::write(
        ws.join("crates/frr-yard/Cargo.toml"),
        "[package]\nname = \"frr-yard\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nfrr-core = { path = \"../frr-core\" }\n",
    )
    .unwrap();
    fs::write(
        ws.join("crates/frr-yard/src/lib.rs"),
        "pub const YARD: u8 = 1;\n",
    )
    .unwrap();
    fs::copy(
        root().join("xtask/fixtures/caps/clean/registries/regions.toml"),
        ws.join("registries/regions.toml"),
    )
    .unwrap();
    fs::copy(
        root().join("xtask/fixtures/caps/clean/registries/key_sites.toml"),
        ws.join("registries/key_sites.toml"),
    )
    .unwrap();
    ws
}

/// BDX-0011 test 6 (`service-is-data-only`): the committed `frr-core/src/service*.rs`
/// files pass; a planted free `fn expand(&ServiceRun) -> Vec<ServiceRun>`, an inherent
/// behavior method, and a behavior function in `service/traffic.rs` each fail by rule name.
#[test]
fn service_is_data_only_lint() {
    eprintln!(
        "checking caps/service-is-data-only on committed service module and planted behaviors"
    );
    let clean = core_service_workspace("svc-clean");
    let r = run(&clean);
    assert_eq!(r.exit(), caps::EXIT_OK, "{}", r.lines());

    // Plant 1: free function `fn expand(&ServiceRun) -> Vec<ServiceRun>` in service.rs.
    let free_ws = core_service_workspace("svc-free-expand");
    append(
        &free_ws,
        "crates/frr-core/src/service.rs",
        "\npub fn expand(run: &ServiceRun) -> Vec<ServiceRun> {\n    vec![*run]\n}\n",
    );
    let f = only(&run(&free_ws), "caps/service-is-data-only");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].0, "crates/frr-core/src/service.rs");
    assert!(f[0].1.contains("expand"), "{f:?}");

    // Plant 2: inherent behavior method on ServiceRun in service.rs.
    let method_ws = core_service_workspace("svc-method-expand");
    append(
        &method_ws,
        "crates/frr-core/src/service.rs",
        "\nimpl ServiceRun {\n    pub fn expand(&self) -> Vec<ServiceRun> {\n        vec![*self]\n    }\n}\n",
    );
    let f = only(&run(&method_ws), "caps/service-is-data-only");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].0, "crates/frr-core/src/service.rs");
    assert!(f[0].1.contains("expand"), "{f:?}");

    // Plant 3: behavior function in service submodule (BD-0095.1 traffic.rs runs under same lint).
    let sub_ws = core_service_workspace("svc-submod-behavior");
    append(
        &sub_ws,
        "crates/frr-core/src/service/traffic.rs",
        "\npub fn advance_handoff(state: HandoffState) -> HandoffState {\n    state\n}\n",
    );
    let f = only(&run(&sub_ws), "caps/service-is-data-only");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].0, "crates/frr-core/src/service/traffic.rs");
    assert!(f[0].1.contains("advance_handoff"), "{f:?}");
}

/// BD-0095.1 test 6: the border, handoff and track-use values in `service/traffic.rs` are held to the same
/// rule. The committed file passes. Run expansion there fails, and so does a method that decides whether a
/// customs hold still stands, which is Rule Book's to say.
#[test]
fn service_is_data_only_covers_additions() {
    let traffic = "crates/frr-core/src/service/traffic.rs";
    let clean = core_service_workspace("svc-traffic-clean");
    let r = run(&clean);
    assert_eq!(r.exit(), caps::EXIT_OK, "{}", r.lines());
    for (tag, name, planted) in [
        (
            "svc-traffic-expand",
            "expand",
            "\nfn expand(_: &super::ServiceRun) -> Vec<Tick> {\n    Vec::new()\n}\n",
        ),
        (
            "svc-traffic-hold",
            "stands_at",
            "\nimpl CustomsHold {\n    pub fn stands_at(&self, now: Tick) -> bool {\n        self.expected_end.is_none_or(|end| now < end)\n    }\n}\n",
        ),
    ] {
        let ws = core_service_workspace(tag);
        append(&ws, traffic, planted);
        let f = only(&run(&ws), "caps/service-is-data-only");
        assert_eq!(f.len(), 1, "{tag}: {f:?}");
        assert_eq!(f[0].0, traffic);
        assert!(f[0].1.contains(name), "{tag}: {f:?}");
        eprintln!("{tag}: {}", f[0].1);
    }
}

/// BDX-0011 test 8 (No upward edge): `cargo metadata` for `frr-core` under default and
/// `--all-features` lists no `frr-*` dependency; planting `frr-yard` in `frr-core/Cargo.toml`
/// fails both `caps/core-upward-edge` and `cargo metadata`.
#[test]
fn frr_core_no_upward_edge() {
    eprintln!(
        "checking frr-core has no frr-* dependency under default and --all-features metadata, plus planted frr-yard failure"
    );
    let default_deps = caps::core_frr_deps_via_metadata(&root(), false).unwrap();
    let all_feat_deps = caps::core_frr_deps_via_metadata(&root(), true).unwrap();
    assert!(
        default_deps.is_empty(),
        "frr-core must have no frr-* dependencies (default): {default_deps:?}"
    );
    assert!(
        all_feat_deps.is_empty(),
        "frr-core must have no frr-* dependencies (--all-features): {all_feat_deps:?}"
    );

    let ws = core_service_workspace("core-upward");
    assert_eq!(run(&ws).exit(), caps::EXIT_OK);
    assert!(
        caps::core_frr_deps_via_metadata(&ws, false)
            .unwrap()
            .is_empty()
    );
    assert!(
        caps::core_frr_deps_via_metadata(&ws, true)
            .unwrap()
            .is_empty()
    );

    // Plant an upward `frr-yard` dependency in `frr-core` (and remove reverse edge so workspace resolves).
    fs::write(
        ws.join("crates/frr-yard/Cargo.toml"),
        "[package]\nname = \"frr-yard\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    append(
        &ws,
        "crates/frr-core/Cargo.toml",
        "\n[dependencies]\nfrr-yard = { path = \"../frr-yard\" }\n",
    );
    let f = only(&run(&ws), "caps/core-upward-edge");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].0, "crates/frr-core/Cargo.toml");
    assert!(f[0].1.contains("frr-yard"), "{f:?}");
    assert_eq!(
        caps::core_frr_deps_via_metadata(&ws, false).unwrap(),
        vec!["frr-yard".to_string()]
    );
    assert_eq!(
        caps::core_frr_deps_via_metadata(&ws, true).unwrap(),
        vec!["frr-yard".to_string()]
    );
}

/// BDX-0011 test 9 (Construction lint): committed `registries/key_sites.toml` guards
/// `TrackId`, `BlockId`, and `LeadId`; planting `TrackId::new_checked` outside a registered
/// site fails `caps/key-construction` and registering the site passes.
#[test]
fn yard_track_keys_construction_lint() {
    eprintln!(
        "checking caps/key-construction enforces registered minting sites for TrackId/BlockId/LeadId"
    );
    let committed = caps::load_key_sites(&root().join(caps::KEY_SITES)).unwrap();
    for key_ty in ["TrackId", "BlockId", "LeadId"] {
        assert!(
            committed.guard.types.iter().any(|t| t == key_ty),
            "committed registries/key_sites.toml must guard {key_ty}"
        );
    }

    let ws = fixture("bdx0011-track-key");
    edit(&ws, KEY_SITES_REL, |s| {
        s.replace("\"TrackId\"]", "\"TrackId\", \"BlockId\", \"LeadId\"]")
    });
    let plant = "\npub fn forge_track_keys() -> (TrackId, BlockId, LeadId) {\n    (TrackId::new_checked(1), BlockId::new_checked(2), LeadId::new_checked(3))\n}\n";
    append(&ws, RUNTIME_LIB, plant);
    let f = only(&run(&ws), "caps/key-construction");
    assert_eq!(f.len(), 3, "{f:?}");
    for expected in [
        "TrackId::new_checked in fixture_runtime::forge_track_keys",
        "BlockId::new_checked in fixture_runtime::forge_track_keys",
        "LeadId::new_checked in fixture_runtime::forge_track_keys",
    ] {
        assert!(
            f.iter().any(|(_, d)| d.contains(expected)),
            "missing {expected} in {f:?}"
        );
    }
    append(
        &ws,
        KEY_SITES_REL,
        "\n[[site]]\nsite = \"fixture_runtime::forge_track_keys\"\nrole = \"mint\"\n",
    );
    assert_eq!(run(&ws).exit(), caps::EXIT_OK);
}

/// The single-world and scoped CPU mappers share the typed sweep constructor.
/// Granting permission to the mapper instead must leave the real call unregistered.
#[test]
fn sweep_dispatch_uses_the_region_constructor() {
    let file = "registries/regions.toml";
    let registered = "frr_runtime::region::restrict_sweep";
    let (regions, _) = caps::load(&root().join(file)).unwrap();
    let sites: Vec<_> = regions
        .constructor
        .iter()
        .filter(|site| site.region == "SweepRegion")
        .map(|site| site.site.as_str())
        .collect();
    assert_eq!(sites, [registered]);

    let copy = fixture("sweep-constructor").join(file);
    let text = fs::read_to_string(root().join(file)).unwrap();
    fs::write(
        &copy,
        text.replacen(registered, "frr_runtime::sweep::map_worlds", 1),
    )
    .unwrap();
    let report = caps::run(&Options {
        repo: root(),
        registry: copy.canonicalize().unwrap(),
        key_sites: PathBuf::from(caps::KEY_SITES),
    })
    .unwrap();
    let hits = only(&report, "caps/unregistered-constructor");
    eprintln!("sweep constructor moved to the mapper: {hits:?}");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].0, "crates/frr-runtime/src/region.rs");
    assert!(hits[0].1.contains(registered));
}

/// BD-0043.1 Case 3: `xtask check-caps` passes on the real workspace (with
/// `frr_runtime::region::open_child_region_checked` as the single registered
/// `open_child_region` call site) and fails `caps/unregistered-constructor`
/// when a second `open_child_region` call is planted outside `frr-runtime`.
#[test]
fn open_child_region_single_site() {
    let real = run(&root());
    assert_eq!(
        real.exit(),
        caps::EXIT_OK,
        "real workspace check-caps must pass: {}",
        real.lines()
    );

    let ws = fixture("bd0043-second-open-child-region");
    let shell_lib = "crates/fixture-shell/src/lib.rs";
    append(
        &ws,
        shell_lib,
        "\npub fn rogue_open(cx: &Cx) { let _ = cx.open_child_region(spec); }\n",
    );
    let hits = only(&run(&ws), "caps/unregistered-constructor");
    assert!(
        hits.iter()
            .any(|(p, d)| p == shell_lib && d.contains("open_child_region")),
        "expected caps/unregistered-constructor on rogue open_child_region outside runtime crate, got {hits:?}"
    );
}
