//! BD-0037. Rebuild the same small consumer three ways. Both path dependencies
//! are the shipping crates. Only the caller and its topology are fixtures.
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};
use xtask::{
    deps::{self, CargoEnv, Options, Report, Topology},
    lic,
};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}
fn registered() -> Topology {
    let topology = deps::load_topology(&repo().join("registries/topology.toml")).unwrap();
    #[cfg(feature = "mut-sa-open-posture")]
    let topology = {
        let mut changed = topology;
        let row = changed
            .root
            .iter_mut()
            .find(|r| r.id == "frr-net-sa")
            .unwrap();
        row.lane = "open".into();
        eprintln!("MUTANT_ACTIVATED: mut-sa-open-posture (frr-net-sa registered Open)");
        changed
    };
    topology
}

fn build() -> &'static (PathBuf, Report) {
    static RESULT: OnceLock<(PathBuf, Report)> = OnceLock::new();
    RESULT.get_or_init(|| {
        let workspace =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("net-lic-{}", std::process::id()));
        fs::create_dir(&workspace).unwrap();
        fs::create_dir(workspace.join("src")).unwrap();
        let net = repo().join("crates/frr-net");
        let sa = repo().join("crates/frr-net-sa");
        fs::write(
            workspace.join("Cargo.toml"),
            format!(
                r#"
[workspace]
resolver = "2"
[package]
name="lane-consumer"
edition="2024"
version="0.1.0"
[dependencies]
frr-net={{path={net:?}}}
frr-net-sa={{path={sa:?},optional=true}}
[features]
field=[]
both=["dep:frr-net-sa","field"]
[profile.dev]
debug=0
incremental=false
"#
            ),
        )
        .unwrap();
        fs::write(
            workspace.join("src/main.rs"),
            r#"
pub struct Record {
    pub link:frr_net::schema::LinkId,
    #[cfg(feature="field")]
    pub track:frr_net_sa::MicroTrackId,
}
fn main(){println!("{}",std::mem::size_of::<Record>());}
"#,
        )
        .unwrap();
        let topology = workspace.join("topology.toml");
        let t = registered();
        let lane = |id: &str| &t.root.iter().find(|r| r.id == id).unwrap().lane;
        let mut text = String::new();
        // The same composition is legitimate in the ShareAlike profile
        // and a real license breach when presented as Open.
        for (id, features, profile) in [
            ("open", vec![], lane("frr-net")),
            ("combined", vec!["both"], lane("frr-net-sa")),
            ("planted", vec!["both"], lane("frr-net")),
        ] {
            text.push_str(&format!(
                r#"
[[root]]
id="{id}"
package="lane-consumer"
target="bin:lane-consumer"
lane="{profile}"
features={features:?}
"#
            ));
        }
        fs::write(&topology, text).unwrap();
        let out = workspace.join("checked");
        let report = deps::run(&Options {
            workspace: workspace.clone(),
            topology,
            rules: repo().join("registries/closure_rules.toml"),
            out,
            roots: vec![],
            fixture: Some("BD-0037".into()),
            cargo: CargoEnv::default(),
            receipts_in: Default::default(),
        })
        .unwrap_or_else(|(_, s)| panic!("capturing link evidence: {s}"));
        eprintln!("SA_DEPENDENCIES {}", report.to_json());
        (workspace, report)
    })
}

#[test]
fn open_crate_importing_sa_fails_check_deps() {
    let (_, report) = build();
    eprintln!(
        "linked roots {}, findings {:?}",
        report.closures_raw.len(),
        report.findings
    );
    assert_eq!(report.ineligible, 0);
    assert_eq!(report.closures_raw.len(), 3);
    assert_eq!(report.findings.len(), 1);
    let finding = &report.findings[0];
    assert_eq!(finding.rule, "ban/open-sharealike");
    assert_eq!(finding.root.as_deref(), Some("planted"));
    let package = finding.package.as_deref().unwrap();
    assert!(package.starts_with("frr-net-sa@0.1.0 ("), "{package}");
    let edge = finding.edge.as_ref().unwrap();
    assert!(edge.0.starts_with("lane-consumer@0.1.0 ("), "{edge:?}");
    assert_eq!(edge.1, package);
    assert_eq!(edge.2, "normal");
}

#[test]
fn combined_profile_is_non_open() {
    let (_, report) = build();
    for (id, sa) in [("open", false), ("combined", true)] {
        let c = report
            .closures_raw
            .iter()
            .find(|c| c.root_id == id)
            .unwrap();
        let linked = |name: &str| c.resolved_packages.iter().any(|p| c.name(p) == name);
        eprintln!(
            "{id} selected {:?}, includes SA {}",
            c.licence_lane,
            linked("frr-net-sa")
        );
        assert!(linked("frr-net"));
        assert_eq!(linked("frr-net-sa"), sa);
        assert_eq!(c.licence_lane.0, if sa { "sharealike" } else { "open" });
        assert!(
            report
                .findings
                .iter()
                .all(|f| f.root.as_deref() != Some(id))
        );
    }
}

#[test]
fn sa_record_references_open_only() {
    let (ws, report) = build();
    // Both types compile with both grants. Keep the field and remove
    // only the dependency in the Open fixture. Require the exact rustc
    // error at the field, not an arbitrary nonzero build status.
    assert!(report.receipts.iter().any(|(id, _)| id == "combined"));
    let check = Command::new("cargo")
        .current_dir(ws)
        .args([
            "check",
            "--locked",
            "--offline",
            "--features",
            "field",
            "--message-format=json",
            "--target-dir",
        ])
        .arg(ws.join("negative"))
        .output()
        .unwrap();
    eprintln!("{}", String::from_utf8_lossy(&check.stderr));
    assert_eq!(check.status.code(), Some(101));
    let errors: Vec<_> = String::from_utf8(check.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|m| m["reason"] == "compiler-message" && m["message"]["level"] == "error")
        .collect();
    assert_eq!(errors.len(), 1, "{errors:#?}");
    let m = &errors[0]["message"];
    eprintln!("{}", m["rendered"]);
    assert_eq!(m["code"]["code"], "E0433");
    assert!(m["spans"].as_array().unwrap().iter().any(|s| {
        s["is_primary"] == true
            && s["text"][0]["text"]
                .as_str()
                .is_some_and(|s| s.contains("track:frr_net_sa::MicroTrackId"))
    }));
    let map: lic::LicMap =
        toml::from_str(include_str!("../../registries/lic_enforcement.toml")).unwrap();
    let denied = map.lic2.restricted.into_iter().collect();
    for name in ["MicroTrackId", "SaPageId"] {
        let source = format!(
            "use frr_net_sa::{name} as Restricted; struct Open {{ value:Option<Restricted> }}"
        );
        assert!(
            !lic::scan_lic2("open.rs", &source, &denied).is_empty(),
            "{name}"
        );
    }
}

#[test]
fn topology_rows_registered() {
    let mut t = registered();
    let rows: Vec<_> = t
        .root
        .iter()
        .filter(|r| r.package == "frr-net-sa")
        .collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].lane, "sharealike");
    assert_eq!(rows[0].target, "lib");
    assert_eq!(rows[0].asupersync, "none");
    let ws = deps::metadata(
        repo(),
        &CargoEnv {
            locked: true,
            ..CargoEnv::default()
        },
    )
    .unwrap();
    let clean = deps::undeclared_edges(&ws, &t);
    assert!(clean.is_empty(), "{clean:?}");
    let mut count = 0;
    t.edge.retain(|e| {
        if e.from == "frr-net-sa" {
            count += 1;
            false
        } else {
            true
        }
    });
    let missing = deps::undeclared_edges(&ws, &t);
    eprintln!("removed {count} SA declarations, detected {missing:?}");
    assert_eq!(count, 4);
    assert_eq!(missing.len(), count);
    assert!(
        missing
            .iter()
            .all(|v| v.rule.0 == "topology/undeclared-edge")
    );
}
