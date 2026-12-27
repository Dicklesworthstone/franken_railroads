//! Small, path-only Cargo workspaces. Every dependency is observed in
//! compiled units. Only the new rule is isolated in the four plant cases
//! so an existing ban cannot hide a disabled ID-57 check.
use super::NAME;
use crate::deps::{self, CargoEnv, EXIT_IO, EXIT_USAGE, FixtureRun, Options, Report};
use frr_gen::{generate_topology, routes::PhysicalRoutes};
use frr_net_schema::TopologyLineage;
use std::{fmt::Write as _, fs, path::Path};

struct Graph<'a> {
    dir: &'a Path,
    topology: String,
}
impl Graph<'_> {
    fn package(
        &mut self,
        name: &str,
        features: &str,
        links: &[(&str, &str)],
        source: &str,
    ) -> std::io::Result<()> {
        let dir = self.dir.join("crates").join(name);
        fs::create_dir_all(dir.join("src"))?;
        let mut cargo = format!(
            "[package]\nname={name:?}\nversion=\"0.1.0\"\nedition=\"2024\"\n[features]\n{features}\n[dependencies]\n"
        );
        for &(dep, mode) in links {
            let (option, feature, kind) = match mode {
                "host" => ("", "", "build"),
                "engines" | "solve" | "routing" => (", optional=true", mode, "normal"),
                "enable" => (", features=[\"solve\"]", "", "normal"),
                _ => ("", "", "normal"),
            };
            if kind == "build" {
                cargo.push_str("[build-dependencies]\n");
                fs::write(
                    dir.join("build.rs"),
                    "fn main() { assert_eq!(fsci_opt::best(&[2,1]),Some(1)); }\n",
                )?;
            }
            writeln!(cargo, "{dep}={{path=\"../{dep}\"{option}}}").unwrap();
            writeln!(
                self.topology,
                "[[edge]]\nfrom={name:?}\nto={dep:?}\nkind={kind:?}\nfeature={feature:?}"
            )
            .unwrap();
        }
        fs::write(dir.join("Cargo.toml"), cargo)?;
        let file = if name == "frr-kernel-command" {
            "main.rs"
        } else {
            "lib.rs"
        };
        fs::write(dir.join("src").join(file), source)
    }
    fn root(&mut self, id: &str, package: &str, features: &[&str]) {
        let target = if package == "frr-kernel-command" {
            "bin:frr-kernel-command"
        } else {
            "lib"
        };
        writeln!(self.topology,"[[root]]\nid={id:?}\npackage={package:?}\ntarget={target:?}\nfeatures={features:?}\nlane=\"open\"").unwrap();
    }
}

fn distances() -> Result<[u64; 2], String> {
    let map = generate_topology("shortline-mini/v1", 42).map_err(|e| e.to_string())?;
    if !matches!(map.lineage, TopologyLineage::Generated { .. }) {
        return Err("non-generated graph".into());
    }
    let routes = PhysicalRoutes::from_topology(&map, map.yard).ok_or("generated yard missing")?;
    let distance = |anchor| {
        let path = routes.path_to(anchor).ok_or("missing generated route")?;
        u64::try_from(path.distance_mm).map_err(|_| "route length overflow")
    };
    Ok([
        distance(map.interchange)?,
        distance(*map.customers.first().ok_or("no generated customer")?)?,
    ])
}

fn workspace(dir: &Path, variant: &str, mm: [u64; 2]) -> std::io::Result<()> {
    fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nmembers=[\"crates/*\"]\nexclude=[\"crates/good_lp\"]\nresolver=\"3\"\n",
    )?;
    let mut g = Graph {
        dir,
        topology: String::new(),
    };
    let crew = format!("pub const DISTANCES: [u64;2] = {mm:?};\n");
    let crew_features = if variant == "misowned" {
        "suite-solvers=[]"
    } else {
        ""
    };
    g.package("frr-crew", crew_features, &[], &crew)?;
    if variant == "leaf" {
        g.package(
            "frr-yard",
            "",
            &[],
            "#[cfg(any())] use frr_kernel::Scheduler as S;\n",
        )?;
    }
    g.package(
        "fsci-opt",
        "",
        &[],
        "pub fn best(routes:&[u64])->Option<u64>{ routes.iter().copied().min() }\n",
    )?;

    let mut plan = String::from("pub fn routes()->[u64;2]{ frr_crew::DISTANCES }\n");
    let mut links = vec![("frr-crew", "")];
    let features = match variant {
        "reverse" => {
            links.push(("frr-kernel", ""));
            plan.push_str("pub fn reverse()->u64{frr_kernel::distance()}\n");
            ""
        }
        "private" => {
            plan.push_str(
                "#[cfg(any())] use frr_kernel::{WorldIdentity as World,TraceDigest,DClass};\n",
            );
            ""
        }
        "external" => {
            g.package(
                "good_lp",
                "",
                &[],
                "pub fn best(paths:&[u64])->Option<u64>{paths.iter().copied().min()}\n",
            )?;
            links.push(("good_lp", "routing"));
            plan.push_str("#[cfg(feature=\"routing\")] pub fn minimum()->Option<u64>{good_lp::best(&routes())}\n");
            "routing=[\"dep:good_lp\"]"
        }
        "plan-opt" => {
            links.push(("fsci-opt", ""));
            plan.push_str("pub fn minimum()->Option<u64>{fsci_opt::best(&routes())}\n");
            ""
        }
        "unified" => {
            links.push(("fsci-opt", "solve"));
            plan.push_str("#[cfg(feature=\"solve\")] pub fn minimum()->Option<u64>{fsci_opt::best(&routes())}\n");
            "solve=[\"dep:fsci-opt\"]"
        }
        "feature-only" => {
            plan.push_str("#[cfg(feature=\"solve\")] pub fn minimum()->Option<u64>{routes().into_iter().min()}\n");
            "solve=[]"
        }
        "host" => {
            links.push(("fsci-opt", "host"));
            ""
        }
        _ => "",
    };
    g.package("frr-plan", features, &links, &plan)?;
    let solver_feature = matches!(variant, "unified" | "feature-only");
    let plan_mode = if solver_feature { "enable" } else { "" };
    g.package(
        "frr-plan-solve",
        "suite-solvers=[]",
        &[("frr-plan", plan_mode), ("fsci-opt", "")],
        "pub fn shortest()->Option<u64>{fsci_opt::best(&frr_plan::routes())}\n",
    )?;
    match variant {
        "reverse" => g.package(
            "frr-kernel",
            "",
            &[("frr-crew", "")],
            "pub fn distance()->u64{frr_crew::DISTANCES[0]}\n",
        )?,
        "kernel-solver" => g.package(
            "frr-kernel",
            "",
            &[("frr-plan-solve", "")],
            "pub fn distance()->u64{frr_plan_solve::shortest().unwrap()}\n",
        )?,
        _ => g.package(
            "frr-kernel",
            "",
            &[("frr-plan", "")],
            "pub fn distance()->u64{frr_plan::routes()[0]}\n",
        )?,
    }
    let mut cmd = vec![("frr-kernel", "")];
    let mut main = "fn main(){ println!(\"{}\",frr_kernel::distance()); }\n";
    if variant == "command" {
        cmd.push(("frr-plan-solve", ""));
        main = "fn main(){ assert!(frr_plan_solve::shortest().unwrap() <= frr_kernel::distance()); }\n";
    }
    g.package("frr-kernel-command", "", &cmd, main)?;
    g.package("frr-gym","engines=[\"dep:frr-plan-solve\",\"frr-plan-solve/suite-solvers\"]",
        &[("frr-kernel",""),("frr-plan-solve","engines")],
        "pub fn distance()->u64{frr_kernel::distance()}\n#[cfg(feature=\"engines\")] pub fn best()->Option<u64>{frr_plan_solve::shortest()}\n")?;
    match variant {
        "clean" => {
            g.root("kernel", "frr-kernel", &[]);
            g.root("command", "frr-kernel-command", &[]);
            g.root("plan", "frr-plan", &[]);
            g.root("gym", "frr-gym", &[]);
            g.root("combined", "frr-gym", &["engines"]);
        }
        "external" => g.root("plan", "frr-plan", &["routing"]),
        "leaf" => g.root("yard", "frr-yard", &[]),
        "command" => g.root("command", "frr-kernel-command", &[]),
        "kernel-solver" | "host" => g.root("kernel", "frr-kernel", &[]),
        "unified" | "feature-only" => {
            g.root("gym", "frr-gym", &[]);
            g.root("combined", "frr-gym", &["engines"]);
        }
        _ => g.root("plan", "frr-plan", &[]),
    }
    fs::write(dir.join("topology.toml"), g.topology)
}

/// Isolate one registered rule. The independent generic bans in the
/// shipping registry would still detect a kernel-to-solver path if this
/// particular rule stopped working. Their verdicts must not kill its plant.
fn policy(file: &Path, source: bool) -> Result<String, String> {
    let text = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let mut registry: toml::Table = toml::from_str(&text).map_err(|e| e.to_string())?;
    let name = if source {
        "topology/kernel-import"
    } else {
        NAME
    };
    let rows = registry
        .get_mut("rule")
        .and_then(toml::Value::as_array_mut)
        .ok_or("missing rule rows")?;
    rows.retain(|r| r.get("name").and_then(toml::Value::as_str) == Some(name));
    if rows.len() != 1 {
        return Err(format!("expected one live {name} rule"));
    }
    #[cfg(feature = "plant-kernel-closure-off")]
    if !source {
        eprintln!("E2E_PLANT=rule_disabled: omitting {NAME} on the ID-57 fixture");
        rows.clear();
    }
    toml::to_string(&registry).map_err(|e| e.to_string())
}

pub(in crate::deps) fn run(req: &FixtureRun<'_>) -> Result<Report, (u8, String)> {
    let variant = req.variant;
    if !matches!(
        variant,
        "clean"
            | "reverse"
            | "kernel-solver"
            | "plan-opt"
            | "unified"
            | "leaf"
            | "private"
            | "command"
            | "host"
            | "feature-only"
            | "external"
            | "misowned"
    ) {
        return Err((EXIT_USAGE, format!("unknown ID-57 fixture {variant}")));
    }
    let file = req.base_dir.join("registries/closure_rules.toml");
    let policy =
        policy(&file, matches!(variant, "leaf" | "private")).map_err(|s| (EXIT_USAGE, s))?;
    let lengths = distances().map_err(|s| (EXIT_IO, s))?;
    fs::create_dir_all(req.out_dir).map_err(io)?;
    let dir = deps::fresh_dir(req.out_dir, "graph");
    fs::create_dir(&dir).map_err(io)?;
    let dir = dir.canonicalize().map_err(io)?;
    workspace(&dir, variant, lengths).map_err(io)?;
    let rules = dir.join("closure_rules.toml");
    fs::write(&rules, policy).map_err(io)?;
    let mut cargo = CargoEnv {
        locked: false,
        online: false,
        cargo_home: req.cargo.cargo_home.clone(),
    };
    let lock = cargo
        .command(&dir, &["generate-lockfile"])
        .output()
        .map_err(io)?;
    if !lock.status.success() {
        return Err((
            EXIT_IO,
            format!(
                "fixture lockfile: {}",
                String::from_utf8_lossy(&lock.stderr)
            ),
        ));
    }
    cargo.locked = true;
    let opt = Options {
        topology: dir.join("topology.toml"),
        workspace: dir,
        rules,
        cargo,
        out: req.out_dir.to_path_buf(),
        roots: req.roots.to_vec(),
        fixture: Some(format!("id57/{variant}")),
        receipts_in: req.receipts_in.clone(),
    };
    eprintln!("ID-57 {variant}: generated shortline-mini/v1 seed 42, distances {lengths:?} mm");
    deps::run(&opt)
}

fn io(e: std::io::Error) -> (u8, String) {
    (EXIT_IO, e.to_string())
}
