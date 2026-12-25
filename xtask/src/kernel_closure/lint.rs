//! Run Clippy against the package with its own configuration even if Cargo
//! was invoked at the virtual workspace root. Check the diagnostic codes, so
//! a missing compiler or an unrelated Rust error cannot kill a plant.
use crate::deps::CargoEnv;
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

pub fn clippy(workspace: &Path) -> Result<BTreeSet<String>, String> {
    let dir = workspace
        .join("crates/frr-kernel")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !dir.join("clippy.toml").is_file() {
        return Err("kernel Clippy configuration missing".into());
    }
    #[cfg(feature = "mut-kernel-hashset-allowed")]
    let dir = {
        let original =
            std::fs::read_to_string(dir.join("clippy.toml")).map_err(|e| e.to_string())?;
        let altered = original.replace("\"std::collections::HashSet\",", "");
        if altered == original {
            return Err("missing HashSet plant site".into());
        }
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let temp = std::env::temp_dir().join(format!(
            "frr-58-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&temp).map_err(|e| e.to_string())?;
        use std::io::Write;
        std::fs::File::create_new(temp.join("clippy.toml"))
            .and_then(|mut f| f.write_all(altered.as_bytes()))
            .map_err(|e| e.to_string())?;
        eprintln!(
            "MUTANT_ACTIVATED: mut-kernel-hashset-allowed removed HashSet from the Clippy list"
        );
        temp
    };
    let out = CargoEnv {
        locked: true,
        ..CargoEnv::default()
    }
    .command(
        workspace,
        &[
            "clippy",
            "-p",
            "frr-kernel",
            "--lib",
            "--no-deps",
            "--message-format=json",
        ],
    )
    .env("CLIPPY_CONF_DIR", dir)
    .output()
    .map_err(|e| format!("kernel clippy: {e}"))?;
    let mut rules = BTreeSet::new();
    let mut kernel = false;
    for line in std::str::from_utf8(&out.stdout)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let record: Value = serde_json::from_str(line).map_err(|e| format!("Clippy JSON: {e}"))?;
        if record["target"]["name"] != "frr_kernel" {
            continue;
        }
        if record["reason"] == "compiler-artifact" {
            kernel = true;
        }
        let m = &record["message"];
        if m["level"] == "error" {
            let rendered = m["rendered"]
                .as_str()
                .unwrap_or("unrendered compiler error");
            eprintln!("{rendered}");
            let rule = m["code"]["code"].as_str().unwrap_or_default();
            if !matches!(
                rule,
                "clippy::disallowed_types"
                    | "clippy::disallowed_methods"
                    | "clippy::float_arithmetic"
            ) {
                return Err(format!("unrelated kernel diagnostic: {rendered}"));
            }
            rules.insert(rule.to_owned());
        }
    }
    if out.status.success() != rules.is_empty() || (out.status.success() && !kernel) {
        return Err(format!(
            "incomplete kernel clippy run ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(rules)
}
