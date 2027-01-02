//! BD-0290.3. The usual comparison reads the Open STB workbook. The
//! separate publisher known answer is rebuilt only in E-SRC quarantine.
use crate::{
    out::Emit,
    table::{read_without_frrd, usage_reply, verb_mode},
};
use frr_core::ContentHash;
use frr_ingest::{
    excerpts::{Excerpts, R1_720, R1_755},
    r1::{
        R1Schedule720Interpreter, R1Schedule755Interpreter,
        compare::{self, PopulationWitness, Products, REGISTRY, Registry},
    },
};
use frr_verbs::grammar::{Input, Readiness};
use serde_json::{Map, Value, json};
use std::{fs, io::Read, path::Path};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Usage,
    Input,
    Evidence(compare::Error),
}

impl From<compare::Error> for Error {
    fn from(e: compare::Error) -> Self {
        Self::Evidence(e)
    }
}

pub(crate) fn registry() -> Result<Registry, Error> {
    toml::from_str(REGISTRY).map_err(|_| Error::Evidence(compare::Error::Registry))
}

/// In the negative run, the runner supplies its isolated run directory.
/// No CLI argument selects a registry. Allow only an extension of the
/// compiled table with the defined negative control, and label the result.
fn scratch(dir: &Path) -> Result<Registry, Error> {
    let path = dir.join("r1_operands.toml");
    let bad = || Error::Evidence(compare::Error::Registry);
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err(bad());
    }
    let mut raw = String::new();
    fs::File::open(path)
        .and_then(|f| f.take(4097).read_to_string(&mut raw))
        .map_err(|_| bad())?;
    if raw.len() > 4096 || !raw.starts_with(REGISTRY) {
        return Err(bad());
    }
    let reg: Registry = toml::from_str(&raw).map_err(|_| bad())?;
    reg.pair("720TOTAL", "755L104").map_err(|_| bad())?;
    Ok(reg)
}

/// Only the compiled operand registry is available to the command line.
/// A user's working directory or environment cannot enable a control row.
pub(crate) fn local(input: &Input<'_>) -> Option<Emit> {
    respond(input, None)
}

/// The separate shortcut-control executable supplies its own scratch directory.
/// No flag, environment variable or current directory can enable this on `frr`.
pub fn run_shortcut(argv: &[String], ctx: &crate::Context, dir: &Path) -> crate::Outcome {
    crate::run_guarded_with(argv, ctx, || {
        let (ordinary, checked) = crate::run_with_input(argv, ctx);
        let Some(input) = checked.filter(|i| {
            i.entry().verb.name.0 == "src.compare"
                && i.fields() == &json!({"operands":"720TOTAL,755L104"})
        }) else {
            return ordinary;
        };
        let Some(reply) = respond(&input, Some(dir)) else {
            return ordinary;
        };
        let mut out = crate::out::Out::new(crate::robot_mode(&crate::parse(argv), ctx), argv);
        out.diag(crate::DEGRADED_DIAGNOSTIC);
        out.emit(reply);
        out.finish()
    })
}

fn respond(input: &Input<'_>, dir: Option<&Path>) -> Option<Emit> {
    let entry = input.entry();
    let data = match compare(input, dir)? {
        Ok(data) => data,
        Err(Error::Usage) => {
            return Some(usage_reply(
                "bad_input",
                "supply two comma-separated operands and an optional population witness",
                Some("frr src compare --operands 720AD,755L104"),
            ));
        }
        // A CV-6 evidence code for unregistered operands and witnesses is
        // still under review. No residual or grade on an unserved read.
        Err(error) => {
            let mut unavailable = read_without_frrd(entry, None);
            unavailable.data["why"] = json!(match error {
                Error::Evidence(compare::Error::Operand) => "unregistered R-1 operand pair",
                Error::Evidence(compare::Error::Witness) => "unresolved R-1 population witness",
                _ => "the pinned R-1 workbook comparison is unavailable",
            });
            return Some(unavailable);
        }
    };
    let mut reply = Emit::ok("frr.src.compare", data);
    reply.event = entry.event.clone();
    reply.mode = verb_mode(entry);
    Some(reply)
}

/// Use the same checked input as the other Cab surfaces. Mixed EP 724
/// selectors cannot change which cut supplies the R-1 values.
pub fn compare(input: &Input<'_>, plant_dir: Option<&Path>) -> Option<Result<Value, Error>> {
    if input.entry().verb.name.0 != "src.compare" || input.readiness() != Readiness::Complete {
        return None;
    }
    let fields = input.fields().as_object()?;
    let operands = fields.get("operands")?.as_str()?;
    Some(run(fields, operands, plant_dir))
}

fn run(
    fields: &Map<String, Value>,
    operands: &str,
    plant_dir: Option<&Path>,
) -> Result<Value, Error> {
    if fields
        .keys()
        .any(|k| !matches!(k.as_str(), "operands" | "witness"))
    {
        return Err(Error::Usage);
    }
    let Some((a, b)) = operands.split_once(',') else {
        return Err(Error::Usage);
    };
    if a.is_empty() || b.is_empty() || b.contains(',') {
        return Err(Error::Usage);
    }
    let reg = plant_dir.map_or_else(registry, scratch)?;
    let pair = reg.pair(a, b)?;
    let witness = fields
        .get("witness")
        .and_then(Value::as_str)
        .map(PopulationWitness::resolve)
        .transpose()?;
    let set = Excerpts::load().map_err(|_| Error::Input)?;
    let track = set
        .layer(R1_720, &R1Schedule720Interpreter)
        .map_err(|_| Error::Input)?;
    let train = set
        .layer(R1_755, &R1Schedule755Interpreter)
        .map_err(|_| Error::Input)?;
    let products = Products::read(&track.table, &train.table).map_err(|_| Error::Input)?;
    let c = products.compare(pair, witness.as_ref())?;
    let snapshots = [track.snapshot];
    let input = serde_json::to_vec(&snapshots).map_err(|_| Error::Input)?;
    let result = serde_json::to_value(&c).map_err(|_| Error::Input)?;
    Ok(json!({
        "verb":"src.compare","served":true,"admitted":false,
        "source":"SRC-US-032","respondent":"BNSF","year":2025,
        "snapshot_set":snapshots,"snapshot_digest":ContentHash::hash(&input),
        "synthetic":witness.is_some() || plant_dir.is_some(),
        "planted":plant_dir.is_some(),"comparison":result,
        "target_percent":witness.map(|_|"0.1"),
    }))
}
