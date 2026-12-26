//! BD-0100.1 cases 9 and 10. Keep the operator's closure checker in
//! xtask, outside the production and test dependency graphs of the leaf.
mod deps {
    mod tests {
        use std::collections::BTreeMap;
        use std::fs;
        use std::path::{Path, PathBuf};
        use std::process::Command;
        use xtask::deps::{self, CargoEnv, Options};

        fn repo() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .to_owned()
        }

        #[test]
        fn planted_kernel_edge_fails() {
            const RULE: &str = "ban/yard-kernel";
            let rules = repo().join("registries/closure_rules.toml");
            let config = deps::rules(&deps::load_rules(&rules).unwrap()).unwrap();
            let ban = &config.iter().find(|r| r.rule.name() == RULE).unwrap().rule;
            let live = deps::metadata(
                &repo(),
                &CargoEnv {
                    locked: true,
                    ..CargoEnv::default()
                },
            )
            .unwrap();
            assert!(live.members.contains_key("frr-yard"));
            assert!(
                ban.check_declared(&live.declared, &live.packages)
                    .is_empty()
            );
            assert!(ban.check_workspace(&live).is_empty());
            for plant in [false, true] {
                let ws = Path::new(env!("CARGO_TARGET_TMPDIR"))
                    .join(format!("yard-edge-{}-{plant}", std::process::id()));
                fs::create_dir(&ws).unwrap();
                fs::write(
                    ws.join("Cargo.toml"),
                    "[workspace]\nresolver='2'\nmembers=['crates/*']\n",
                )
                .unwrap();
                for name in ["frr-core", "frr-yard", "frr-kernel"] {
                    let root = ws.join("crates").join(name);
                    fs::create_dir_all(root.join("src")).unwrap();
                    let mut manifest =
                        format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n");
                    let mut src = "pub const ID:u8=0;\n".to_owned();
                    if name == "frr-yard" {
                        manifest.push_str("[dependencies]\nfrr-core = {path='../frr-core'}\n");
                        src.push_str("pub fn value()->u8 {frr_core::ID}\n");
                        if plant {
                            manifest.push_str("frr-kernel = {path='../frr-kernel'}\n");
                            src.push_str("pub fn forbidden()->u8 {frr_kernel::ID}\n");
                        }
                    }
                    fs::write(root.join("Cargo.toml"), manifest).unwrap();
                    fs::write(root.join("src/lib.rs"), src).unwrap();
                }
                // Even an explicitly admitted topology edge cannot lift the leaf ban.
                let topology = ws.join("topology.toml");
                fs::write(
                    &topology,
                    r#"
edge = [
    { from="frr-yard", to="frr-core", kind="normal", feature="" },
    { from="frr-yard", to="frr-kernel", kind="normal", feature="" },
]
[[root]]
id="frr-yard"
package="frr-yard"
target="lib"
lane="open"
asupersync="none"
"#,
                )
                .unwrap();
                let report = deps::run(&Options {
                    topology,
                    rules: rules.clone(),
                    out: ws.join("reports"),
                    roots: vec!["frr-yard".into()],
                    fixture: Some("yard".into()),
                    cargo: CargoEnv::default(),
                    receipts_in: BTreeMap::new(),
                    workspace: ws,
                })
                .unwrap();
                assert_eq!(report.ineligible, 0, "{:?}", report.findings);
                assert_eq!(report.closures.len(), 1);
                if plant {
                    assert_eq!(report.exit(), deps::EXIT_VIOLATIONS);
                    assert!(
                        report
                            .findings
                            .iter()
                            .any(|f| f.rule == RULE && f.root.is_none() && f.edge.is_some()),
                        "{:?}",
                        report.findings
                    );
                    assert!(
                        report.rules_hit().contains("layer/leaves/world"),
                        "{:?}",
                        report.findings
                    );
                } else {
                    assert_eq!(report.exit(), 0, "{:?}", report.findings);
                }
                eprintln!(
                    "check-deps: frr-yard → frr-kernel plant={plant}, rules {:?}",
                    report.rules_hit()
                );
            }
        }

        #[test]
        fn no_local_track_end() {
            // Run the actual BDX-0011 Rust declaration scanner, including
            // enclosing modules' type-generating macros, over the leaf.
            let output = Command::new("python3")
                .current_dir(repo())
                .args(["-IB", "xtask/tests/frr_yard/unique_keys.py"])
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            eprint!("{}", String::from_utf8_lossy(&output.stdout));
        }
    }
}
