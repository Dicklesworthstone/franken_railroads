//! `cargo xtask check-caps` (BD-0003.2; plan §35.2 check row, §33.4 region
//! table, §33.2 FACT on `asupersync@v0.7.0` `CapSet`, `Cx::restrict` and
//! `open_child_region`).
//!
//! Static half only: masks at construction sites and forbidden API reach.
//! Runtime mask verification at dispatch is BD-0043's. Reads
//! `registries/regions.toml` (file name HYPOTHESIS): `[[region]]` rows
//! (`names`, `caps` in `SPAWN,TIME,RANDOM,IO,REMOTE` order, `boundary`),
//! `[[constructor]]` rows (`site` = `crate::module::fn`, `region`) and
//! `[pure] crates`. Rules (names HYPOTHESIS):
//!
//! - `caps/ceiling-exceeded`: a `CapSet<…>` mask with a bit above its
//!   region's row, where the region is the alias name (`type SweepRegion =
//!   CapSet<…>` or `SweepRegionCaps`) or the registered site's region;
//! - `caps/unregistered-constructor`: a literal `CapSet<…>` outside a region
//!   alias, or a `restrict` / `open_child_region` call, outside a
//!   registered site (exact `crate::module::fn` match);
//! - `caps/cx-in-model`: `Cx` named in a pure crate's non-test code;
//! - `caps/prohibited-io`: `std::fs`, `std::net`, `std::process`, `std::env`
//!   (except `std::env::consts`), Unix sockets, `libc::socket`, `socket2`
//!   or tokio fs/net/process reached from a pure crate's non-test code;
//! - `caps/remote-on`: a region row, or a mask, with `REMOTE` = 1;
//! - `caps/key-construction` (BD-0012.1 test 4; §15.4, ID-47): a checked
//!   constructor of a `frr-core::key` value (`[guard] types` ×
//!   `constructors` in `registries/key_sites.toml`, called or passed as a
//!   function) in non-test code outside the declaring module (`home`) and
//!   outside a registered `[[site]]` (exact `crate::module::fn`, role
//!   `mint`, `decode` or `fixture`). Rust visibility cannot confine a
//!   constructor to one sibling crate, so the registry does; a new key row
//!   (BDX-0011) adds its type to `types` and its minting sites as rows.
//!
//! Output: one JSON line per finding, then a summary line, on stdout (and
//! `--out`); exit 0 clean, 2 usage, 3 findings, 5 I/O.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Deserialize;
use serde_json::json;

use crate::det::{self, Tok, Token};
use crate::loc;

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

pub const BITS: [&str; 5] = ["SPAWN", "TIME", "RANDOM", "IO", "REMOTE"];
pub const RULES: [&str; 6] = [
    "caps/ceiling-exceeded",
    "caps/unregistered-constructor",
    "caps/cx-in-model",
    "caps/prohibited-io",
    "caps/remote-on",
    "caps/key-construction",
];
pub const KEY_SITES: &str = "registries/key_sites.toml";
/// Roles a registered key construction site may hold.
pub const KEY_ROLES: [&str; 3] = ["mint", "decode", "fixture"];
const PROHIBITED: [&[&str]; 13] = [
    &["std", "fs"],
    &["std", "net"],
    &["std", "process"],
    &["std", "env"],
    &["std", "os", "unix", "net"],
    &["std", "os", "unix", "process"],
    &["libc", "socket"],
    &["socket2"],
    &["tokio", "fs"],
    &["tokio", "net"],
    &["tokio", "process"],
    &["mio", "net"],
    &["asupersync", "net"],
];
/// Under a prohibited prefix but not I/O.
const ALLOWED: [&[&str]; 1] = [&["std", "env", "consts"]];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionRow {
    pub names: Vec<String>,
    pub caps: String,
    #[serde(default)]
    pub boundary: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constructor {
    pub site: String,
    pub region: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pure {
    #[serde(default)]
    pub crates: Vec<String>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regions {
    pub region: Vec<RegionRow>,
    #[serde(default)]
    pub constructor: Vec<Constructor>,
    #[serde(default)]
    pub pure: Pure,
}

/// `registries/key_sites.toml` `[guard]`: the guarded key types, their
/// checked constructors, and the declaring module (exempt).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyGuard {
    pub home: String,
    #[serde(default)]
    pub extra_homes: Vec<String>,
    pub types: Vec<String>,
    pub constructors: Vec<String>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeySite {
    pub site: String,
    pub role: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeySites {
    pub schema_version: u32,
    pub guard: KeyGuard,
    #[serde(default)]
    pub site: Vec<KeySite>,
}

pub fn load_key_sites(p: &Path) -> Result<KeySites, String> {
    let text = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let k: KeySites = toml::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    let bad = |what: String| Err(format!("{}: {what}", p.display()));
    if k.guard.types.is_empty() || k.guard.constructors.is_empty() || k.guard.home.is_empty() {
        return bad("[guard] needs home, types and constructors".into());
    }
    let mut seen = BTreeSet::new();
    if let Some(t) = k.guard.types.iter().find(|t| !seen.insert(t.as_str())) {
        return bad(format!("guarded type {t} is listed twice"));
    }
    // An extra home is `<module path>::<GuardedType>`: it exempts that one
    // type's construction inside the module that declares it, never the
    // other guarded types (BD-0013.3 `RecordStamp` in `frr_core::time::witness`).
    for e in &k.guard.extra_homes {
        match e.rsplit_once("::") {
            Some((home, ty)) if home.contains("::") && seen.contains(ty) => {}
            _ => {
                return bad(format!(
                    "extra home {e:?} is not <crate>::<module>::<GuardedType> naming a guarded type"
                ));
            }
        }
    }
    let mut sites = BTreeSet::new();
    for s in &k.site {
        if !KEY_ROLES.contains(&s.role.as_str()) {
            return bad(format!(
                "site {} has role {:?}, not one of {KEY_ROLES:?}",
                s.site, s.role
            ));
        }
        if s.site.split("::").count() < 2 || !sites.insert(s.site.as_str()) {
            return bad(format!(
                "key site {:?} is not crate::…::fn or is repeated",
                s.site
            ));
        }
    }
    Ok(k)
}

/// The constructor named at `i` when token `i` is a guarded type followed by
/// `::<…>`? `::` and a guarded constructor (a call or a function value).
fn key_ctor_at<'t>(t: &'t [Token], i: usize, ctors: &BTreeSet<&str>) -> Option<&'t str> {
    let mut j = i + 1;
    if t.get(j)?.tok == Tok::PathSep && t.get(j + 1)?.is('<') {
        let mut depth = 0usize;
        j += 1;
        loop {
            let x = t.get(j)?;
            if x.is('<') {
                depth += 1;
            } else if x.is('>') {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            j += 1;
        }
        j += 1;
    }
    if t.get(j)?.tok != Tok::PathSep {
        return None;
    }
    let name = t.get(j + 1)?.ident()?;
    ctors.contains(name).then_some(name)
}

/// `"1,1,0,1,0"` → bits.
pub fn mask(s: &str) -> Option<[bool; 5]> {
    let v: Vec<&str> = s.split(',').map(str::trim).collect();
    if v.len() != 5 {
        return None;
    }
    let mut m = [false; 5];
    for (i, x) in v.iter().enumerate() {
        m[i] = match *x {
            "0" => false,
            "1" => true,
            _ => return None,
        };
    }
    Some(m)
}

fn show(m: &[bool; 5]) -> String {
    m.iter()
        .map(|b| if *b { "1" } else { "0" })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn load(p: &Path) -> Result<(Regions, BTreeMap<String, [bool; 5]>), String> {
    let text = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let r: Regions = toml::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    let mut ceil = BTreeMap::new();
    for row in &r.region {
        let m = mask(&row.caps).ok_or_else(|| {
            format!(
                "{}: caps {:?} is not five 0/1 values",
                p.display(),
                row.caps
            )
        })?;
        if row.names.is_empty() {
            return Err(format!("{}: a region row has no names", p.display()));
        }
        for n in &row.names {
            if ceil.insert(n.clone(), m).is_some() {
                return Err(format!("{}: region {n} is declared twice", p.display()));
            }
        }
    }
    let mut sites = BTreeSet::new();
    for c in &r.constructor {
        if !ceil.contains_key(&c.region) {
            return Err(format!(
                "{}: constructor {} names unknown region {}",
                p.display(),
                c.site,
                c.region
            ));
        }
        if c.site.split("::").count() < 2 || !sites.insert(&c.site) {
            return Err(format!(
                "{}: constructor site {:?} is not crate::…::fn or is repeated",
                p.display(),
                c.site
            ));
        }
    }
    Ok((r, ceil))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub rule: &'static str,
    pub krate: String,
    pub path: String,
    pub line: usize,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub repo: PathBuf,
    pub registry: PathBuf,
    /// `registries/key_sites.toml` (required; a missing file is a usage
    /// error, so the key lint never silently stops).
    pub key_sites: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub scanned: Vec<String>,
    /// Pure crates the registry lists that are not workspace members.
    pub absent: Vec<String>,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn rules(&self) -> BTreeSet<&'static str> {
        self.findings.iter().map(|f| f.rule).collect()
    }
    pub fn exit(&self) -> u8 {
        if self.findings.is_empty() {
            EXIT_OK
        } else {
            EXIT_VIOLATIONS
        }
    }
    /// JSON lines: one per finding, then the summary.
    pub fn lines(&self) -> String {
        let mut s = String::new();
        for f in &self.findings {
            s += &json!({"rule": f.rule, "crate": f.krate, "path": f.path, "line": f.line, "detail": f.detail}).to_string();
            s.push('\n');
        }
        s += &json!({
            "check": "check-caps",
            "scanned": self.scanned,
            "absent_pure": self.absent,
            "findings": self.findings.len(),
            "rules": RULES.iter().map(|r| (r.to_string(), json!(self.findings.iter().filter(|f| f.rule == *r).count()))).collect::<serde_json::Map<_, _>>(),
            "exit": self.exit(),
        })
        .to_string();
        s.push('\n');
        s
    }
}

/// The module path of a source file under `src/` (`lib.rs`, `main.rs` and
/// `mod.rs` name their directory).
fn module_of(src_rel: &Path) -> Vec<String> {
    let mut segs: Vec<String> = src_rel
        .iter()
        .map(|c| c.to_string_lossy().into_owned())
        .collect();
    if let Some(last) = segs.pop() {
        let stem = last.trim_end_matches(".rs").to_string();
        if !matches!(stem.as_str(), "lib" | "main" | "mod") {
            segs.push(stem);
        }
    }
    segs
}

/// A mask `CapSet<b, b, b, b, b>` starting at token `i` (the `CapSet`
/// identifier), with the index after its `>`.
fn capset_at(t: &[Token], i: usize) -> Option<([bool; 5], usize)> {
    if t.get(i)?.ident() != Some("CapSet") || !t.get(i + 1)?.is('<') {
        return None;
    }
    let mut m = [false; 5];
    let mut j = i + 2;
    for (k, bit) in m.iter_mut().enumerate() {
        *bit = match t.get(j)?.ident()? {
            "true" => true,
            "false" => false,
            _ => return None,
        };
        j += 1;
        let sep = if k == 4 { '>' } else { ',' };
        if !t.get(j)?.is(sep) {
            return None;
        }
        j += 1;
    }
    Some((m, j))
}

/// The alias name when `CapSet` at `i` is the right side of `type X =`
/// (allowing a leading path such as `asupersync::cx::`).
fn alias_of(t: &[Token], i: usize) -> Option<&str> {
    let mut k = i;
    while k >= 2 && t[k - 1].tok == Tok::PathSep && t[k - 2].ident().is_some() {
        k -= 2;
    }
    if k >= 3 && t[k - 1].is('=') && t[k - 3].ident() == Some("type") {
        return t[k - 2].ident();
    }
    None
}

struct Cx<'a> {
    ceil: &'a BTreeMap<String, [bool; 5]>,
    sites: BTreeMap<&'a str, &'a str>,
    key_home: &'a str,
    key_extra_homes: &'a [String],
    key_types: BTreeSet<&'a str>,
    key_ctors: BTreeSet<&'a str>,
    key_sites: BTreeSet<&'a str>,
    out: Vec<Finding>,
}

impl Cx<'_> {
    fn push(&mut self, rule: &'static str, krate: &str, path: &str, line: usize, detail: String) {
        self.out.push(Finding {
            rule,
            krate: krate.to_string(),
            path: path.to_string(),
            line,
            detail,
        });
    }

    fn region_of_alias(&self, name: &str) -> Option<&str> {
        let base = name.strip_suffix("Caps").unwrap_or(name);
        self.ceil
            .keys()
            .map(String::as_str)
            .find(|r| *r == name || *r == base)
    }

    fn check_mask(
        &mut self,
        krate: &str,
        path: &str,
        line: usize,
        region: &str,
        m: [bool; 5],
        how: &str,
    ) {
        let c = self.ceil[region];
        for k in 0..5 {
            if m[k] && !c[k] {
                self.push(
                    "caps/ceiling-exceeded",
                    krate,
                    path,
                    line,
                    format!(
                        "{region}: {} = 1 above its ceiling {} ({how} {})",
                        BITS[k],
                        show(&c),
                        show(&m)
                    ),
                );
            }
        }
        if m[4] {
            self.push(
                "caps/remote-on",
                krate,
                path,
                line,
                format!("{region}: a mask with REMOTE = 1 ({how})"),
            );
        }
    }

    fn scan(&mut self, krate: &str, path: &str, module: &[String], src: &str, pure: bool) {
        let a = loc::analyse(src);
        let toks: Vec<Token> = det::tokens(&a.text)
            .into_iter()
            .filter(|t| !a.is_test(t.line - 1))
            .collect();
        let t = &toks;
        let root = krate.replace('-', "_");
        // Scope stack: (brace depth that closes it, kind, name).
        let mut stack: Vec<(usize, &str, String)> = Vec::new();
        let mut depth = 0usize;
        let mut pending: Option<(&str, String)> = None;
        let mut pending_nest = 0usize;
        let mut seen_lines = BTreeSet::new();
        let mut i = 0;
        while i < t.len() {
            let tok = &t[i];
            let line = tok.line;
            match tok.ident() {
                Some(kw @ ("fn" | "mod")) if t.get(i + 1).and_then(Token::ident).is_some() => {
                    pending = Some((kw, t[i + 1].ident().unwrap().to_string()));
                    pending_nest = 0;
                }
                _ => {}
            }
            // A `;` inside the signature's parentheses or brackets (`[u8; 32]`)
            // does not end the item; only a top-level `;` marks a bodiless one.
            if pending.is_some() && (tok.is('(') || tok.is('[')) {
                pending_nest += 1;
            } else if pending.is_some() && (tok.is(')') || tok.is(']')) {
                pending_nest = pending_nest.saturating_sub(1);
            }
            if tok.is(';') && pending.is_some() && pending_nest == 0 {
                pending = None;
            } else if tok.is('{') {
                depth += 1;
                if let Some((kind, name)) = pending.take() {
                    stack.push((depth, kind, name));
                }
            } else if tok.is('}') {
                if stack.last().is_some_and(|s| s.0 == depth) {
                    stack.pop();
                }
                depth = depth.saturating_sub(1);
            }
            let site = || {
                let mut s = vec![root.clone()];
                s.extend(module.iter().cloned());
                s.extend(stack.iter().filter(|x| x.1 == "mod").map(|x| x.2.clone()));
                let f = match &pending {
                    Some(("fn", n)) => Some(n.clone()),
                    _ => stack
                        .iter()
                        .rev()
                        .find(|x| x.1 == "fn")
                        .map(|x| x.2.clone()),
                };
                f.map(|f| {
                    s.push(f);
                    s.join("::")
                })
            };
            if let Some((m, end)) = capset_at(t, i) {
                if let Some(region) = alias_of(t, i)
                    .and_then(|a| self.region_of_alias(a))
                    .map(str::to_string)
                {
                    self.check_mask(krate, path, line, &region, m, "alias");
                } else if let Some(region) =
                    site().and_then(|s| self.sites.get(s.as_str()).map(|r| r.to_string()))
                {
                    self.check_mask(krate, path, line, &region, m, "site");
                } else if alias_of(t, i).is_none() {
                    let at = site().unwrap_or_else(|| "<module scope>".into());
                    self.push(
                        "caps/unregistered-constructor",
                        krate,
                        path,
                        line,
                        format!("CapSet<{}> in {at}", show(&m)),
                    );
                    if m[4] {
                        self.push(
                            "caps/remote-on",
                            krate,
                            path,
                            line,
                            format!("a mask with REMOTE = 1 in {at}"),
                        );
                    }
                }
                i = end;
                continue;
            }
            let called = matches!(tok.ident(), Some("restrict" | "open_child_region"))
                && i > 0
                && (t[i - 1].is('.') || t[i - 1].tok == Tok::PathSep)
                && t.get(i + 1)
                    .is_some_and(|n| n.is('(') || n.tok == Tok::PathSep);
            if called {
                let at = site();
                if !at.as_deref().is_some_and(|s| self.sites.contains_key(s)) {
                    let name = tok.ident().unwrap();
                    let at = at.unwrap_or_else(|| "<module scope>".into());
                    self.push(
                        "caps/unregistered-constructor",
                        krate,
                        path,
                        line,
                        format!("{name} called in {at}, not a registered site"),
                    );
                }
            }
            if let Some(ty) = tok.ident().filter(|x| self.key_types.contains(x))
                && let Some(ctor) = key_ctor_at(t, i, &self.key_ctors)
            {
                let mut modpath = vec![root.clone()];
                modpath.extend(module.iter().cloned());
                modpath.extend(stack.iter().filter(|x| x.1 == "mod").map(|x| x.2.clone()));
                let modpath = modpath.join("::");
                let home = modpath == self.key_home
                    || modpath.starts_with(&format!("{}::", self.key_home))
                    || self.key_extra_homes.iter().any(|e| {
                        e.rsplit_once("::").is_some_and(|(h, t)| {
                            t == ty && (modpath == h || modpath.starts_with(&format!("{h}::")))
                        })
                    });
                let at = site();
                let registered = at.as_deref().is_some_and(|s| self.key_sites.contains(s));
                if !home && !registered {
                    let at = at.unwrap_or_else(|| format!("{modpath} (module scope)"));
                    self.push(
                        "caps/key-construction",
                        krate,
                        path,
                        line,
                        format!("{ty}::{ctor} in {at}, not a registered key site"),
                    );
                }
            }
            if pure && tok.ident() == Some("Cx") && seen_lines.insert(line) {
                self.push(
                    "caps/cx-in-model",
                    krate,
                    path,
                    line,
                    "a Cx in a pure crate (World compute is 0,0,0,0,0)".into(),
                );
            }
            i += 1;
        }
        if pure {
            let mut lines = BTreeSet::new();
            for p in det::paths(t) {
                let segs: Vec<&str> = p.segs.iter().map(String::as_str).collect();
                let hit = PROHIBITED.iter().any(|pre| segs.starts_with(pre))
                    && !ALLOWED.iter().any(|pre| segs.starts_with(pre));
                if hit && lines.insert(p.line) {
                    self.push(
                        "caps/prohibited-io",
                        krate,
                        path,
                        p.line,
                        format!("{} in a pure crate", segs.join("::")),
                    );
                }
            }
        }
    }
}

pub fn run(opt: &Options) -> Result<Report, (u8, String)> {
    let repo = fs::canonicalize(&opt.repo)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", opt.repo.display())))?;
    let reg_path = if opt.registry.is_absolute() {
        opt.registry.clone()
    } else {
        repo.join(&opt.registry)
    };
    let (regions, ceil) = load(&reg_path).map_err(|e| (EXIT_USAGE, e))?;
    let reg_rel = loc::rel(&repo, &reg_path);
    let keys_path = if opt.key_sites.is_absolute() {
        opt.key_sites.clone()
    } else {
        repo.join(&opt.key_sites)
    };
    let keys = load_key_sites(&keys_path).map_err(|e| (EXIT_USAGE, e))?;
    let mut cx = Cx {
        ceil: &ceil,
        sites: regions
            .constructor
            .iter()
            .map(|c| (c.site.as_str(), c.region.as_str()))
            .collect(),
        key_home: &keys.guard.home,
        key_extra_homes: &keys.guard.extra_homes,
        key_types: keys.guard.types.iter().map(String::as_str).collect(),
        key_ctors: keys.guard.constructors.iter().map(String::as_str).collect(),
        key_sites: keys.site.iter().map(|s| s.site.as_str()).collect(),
        out: Vec::new(),
    };
    for row in &regions.region {
        if mask(&row.caps).is_some_and(|m| m[4]) {
            cx.push(
                "caps/remote-on",
                "",
                &reg_rel,
                0,
                format!(
                    "region {} has REMOTE = 1 ({})",
                    row.names.join(" / "),
                    row.caps
                ),
            );
        }
    }
    let members = loc::members(&repo).map_err(|e| (EXIT_IO, e))?;
    let pure: BTreeSet<&str> = regions.pure.crates.iter().map(String::as_str).collect();
    let mut report = Report::default();
    for (name, dir) in &members {
        let src = dir.join("src");
        let mut files = Vec::new();
        if src.is_dir() {
            loc::walk(&src, &BTreeSet::new(), &mut files).map_err(|e| (EXIT_IO, e))?;
        }
        files.retain(|f| f.extension().is_some_and(|e| e == "rs"));
        files.sort();
        for f in files {
            let text =
                fs::read_to_string(&f).map_err(|e| (EXIT_IO, format!("{}: {e}", f.display())))?;
            let module = module_of(f.strip_prefix(&src).unwrap_or(&f));
            cx.scan(
                name,
                &loc::rel(&repo, &f),
                &module,
                &text,
                pure.contains(name.as_str()),
            );
        }
        report.scanned.push(name.clone());
    }
    let have: BTreeSet<&str> = members.iter().map(|(n, _)| n.as_str()).collect();
    report.absent = pure
        .iter()
        .filter(|c| !have.contains(*c))
        .map(|c| c.to_string())
        .collect();
    cx.out.sort();
    cx.out.dedup();
    report.findings = cx.out;
    Ok(report)
}

/// `cargo xtask check-caps [--repo <dir>] [--registry <toml>] [--key-sites
/// <toml>] [--out <jsonl>]`.
pub fn check(args: &[String]) -> ExitCode {
    let mut opt = Options {
        repo: PathBuf::from("."),
        registry: PathBuf::from("registries/regions.toml"),
        key_sites: PathBuf::from(KEY_SITES),
    };
    let mut out = None;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let Some(v) = it.next() else {
            eprintln!("check-caps: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--repo" => opt.repo = PathBuf::from(v),
            "--registry" => opt.registry = PathBuf::from(v),
            "--key-sites" => opt.key_sites = PathBuf::from(v),
            "--out" => out = Some(PathBuf::from(v)),
            _ => {
                eprintln!("check-caps: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let report = match run(&opt) {
        Ok(r) => r,
        Err((code, e)) => {
            eprintln!("check-caps: {e}");
            return ExitCode::from(code);
        }
    };
    let text = report.lines();
    if let Some(p) = &out
        && let Err(e) = fs::write(p, &text)
    {
        eprintln!("check-caps: {}: {e}", p.display());
        return ExitCode::from(EXIT_IO);
    }
    print!("{text}");
    eprintln!(
        "check-caps: {} crate(s), {} finding(s)",
        report.scanned.len(),
        report.findings.len()
    );
    ExitCode::from(report.exit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_parse() {
        assert_eq!(mask("1,1,0,1,0"), Some([true, true, false, true, false]));
        assert_eq!(mask("1,1,0,1"), None);
        assert_eq!(mask("1,2,0,1,0"), None);
    }

    #[test]
    fn capset_and_alias() {
        let src =
            "pub type SweepRegionCaps = asupersync::cx::CapSet<true, true, false, false, false>;";
        let a = loc::analyse(src);
        let t = det::tokens(&a.text);
        let i = t.iter().position(|x| x.ident() == Some("CapSet")).unwrap();
        assert_eq!(
            capset_at(&t, i).map(|x| x.0),
            Some([true, true, false, false, false])
        );
        assert_eq!(alias_of(&t, i), Some("SweepRegionCaps"));
    }

    #[test]
    fn modules() {
        assert_eq!(module_of(Path::new("lib.rs")), Vec::<String>::new());
        assert_eq!(module_of(Path::new("a/b.rs")), ["a", "b"]);
        assert_eq!(module_of(Path::new("a/mod.rs")), ["a"]);
    }
}
