//! `frr-harness` (WP-10 Geometry Car; plan §39.9): the acceptance harness that
//! exists, and is red for missing capabilities, from week 1 of M0.
//!
//! Proof layer (§35.2): depends only on pure crates and fixtures; no asupersync.
//! Modules map to the BD-0047 children:
//! - [`criteria`]: BD-0047.1, one runnable case per §43.5/§43.6 M0 and M1 criterion;
//! - [`obligations`]: BD-0047.2, `registries/obligations.toml` and its loader;
//! - [`fixtures`]: BD-0047.3, the §39.5 permanent fixtures under `fixtures/permanent/`.
//! - [`week1`]: BD-0047.4, the minimal week-one checker and integrity lane;
//! - [`e2elog`]: BD-0048, the §45.2 e2e log schema and validator;
//! - [`runner`]: BD-0049, the §45.2 e2e runner contract;
//! - [`harn1`]: BD-0293, GATE-HARN-1 decision rule, receipt parser, and record checks;
//! - [`exit`]: BD-0320, milestone exit evaluator over `docs/delivery/` (§40.1–§40.2, C-17).
//! - [`tier`]: BD-0051, the TA registry, paired runner and potency-mutation receipts (§15.15, §39.6).

macro_rules! define_mutant {
    ($feat:literal, $enabled:ident, $counter:ident, $getter:ident) => {
        pub const $enabled: bool = cfg!(feature = $feat);
        #[cfg(feature = $feat)]
        static $counter: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(0);
        pub fn $getter() -> u64 {
            #[cfg(feature = $feat)]
            {
                $counter.load(::std::sync::atomic::Ordering::Relaxed)
            }
            #[cfg(not(feature = $feat))]
            {
                0
            }
        }
    };
}

macro_rules! impl_str_newtype {
    ($($ty:ident),+ $(,)?) => {$(
        impl $ty {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
        impl ::core::fmt::Display for $ty {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(&self.0)
            }
        }
    )+};
}

pub(crate) use {define_mutant, impl_str_newtype};

pub(crate) fn split_front_matter(text: &str) -> Result<(&str, &str), String> {
    let start = text
        .find('\n')
        .filter(|&i| text[..i].trim_end() == "+++")
        .ok_or("missing opening +++ front matter")?
        + 1;
    let mut end = start;
    for line in text[start..].split_inclusive('\n') {
        if line.trim_end() == "+++" {
            return Ok((&text[start..end], &text[end..]));
        }
        end += line.len();
    }
    Err("unterminated +++ front matter".into())
}

pub(crate) fn front_matter_body(text: &str) -> Result<String, String> {
    split_front_matter(text).map(|(body, _)| body.to_owned())
}

pub(crate) fn is_hex_64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub(crate) fn write_pretty_json(
    path: &std::path::Path,
    val: &impl serde::Serialize,
) -> Result<(), String> {
    if let Some(p) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(p).map_err(|e| format!("create `{}`: {e}", p.display()))?;
    }
    let body = serde_json::to_string_pretty(val).map_err(|e| format!("serialize JSON: {e}"))?;
    std::fs::write(path, format!("{body}\n"))
        .map_err(|e| format!("write `{}`: {e}", path.display()))
}

pub mod claimlint;
pub mod criteria;
pub mod e2elog;
pub mod exit;
pub mod fixtures;
pub mod harn1;
pub mod obligations;
pub mod runner;
pub mod tier;
pub mod week1;
