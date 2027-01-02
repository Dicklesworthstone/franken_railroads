//! Private, offline BDX-0124 replay. No capture or live polling capability.
//! Emit only the typed aggregate report. The compressed table is retained
//! in the capture compartment and compared on the second invocation.
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use frr_core::{
    ContentHash,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    time::{CivilDate, UtcMillis},
};
use frr_ingest::{
    SrcId,
    query::Session,
    tc_crossings::{self as tc, Capture, Intake},
};
use frr_src::{
    DecisionRef, DenyList, RegistrationContext, Registry,
    cut::{Audience, AvailabilityEvidence},
    taint::{AgentSession, Capability, Principal, Readable},
};
use serde_json::{Value, json};
use std::{
    env,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
    process::ExitCode,
};

type Result<T> = std::result::Result<T, &'static str>;

fn private(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path).map_err(|_| "storage")?;
    if !metadata.is_dir() || fs::canonicalize(path).map_err(|_| "storage")? != path {
        return Err("compartment");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err("permissions");
        }
    }
    Ok(())
}

fn custody(directory: &Path, write: bool, projection: &[u8]) -> Result<()> {
    let file = directory.join("points.jsonl.gz");
    if write {
        let mut output = GzEncoder::new(
            File::create_new(file).map_err(|_| "new table")?,
            Compression::fast(),
        );
        output.write_all(projection).map_err(|_| "retain table")?;
        output
            .finish()
            .and_then(|f| f.sync_all())
            .map_err(|_| "persist table")?;
    } else {
        if !fs::symlink_metadata(&file).map_err(|_| "table")?.is_file() {
            return Err("table");
        }
        let stored = File::open(file).map_err(|_| "table")?;
        let mut bytes = vec![];
        GzDecoder::new(stored)
            .take(projection.len() as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "table format")?;
        if bytes != projection {
            return Err("replayed points");
        }
    }
    Ok(())
}

fn run(args: &[String]) -> Result<Value> {
    let [mode, root, directory, at, terms, record] = args else {
        return Err("arguments");
    };
    let write = match mode.as_str() {
        "bind" => true,
        "replay" => false,
        _ => return Err("mode"),
    };
    let root = Path::new(root);
    let directory = Path::new(directory);
    private(root)?;
    private(directory)?;
    let base = fs::canonicalize(env::var_os("BUILD_SSD").ok_or("volume")?).map_err(|_| "volume")?;
    if !root.starts_with(&base) || root == base || directory.parent() != Some(root) {
        return Err("compartment");
    }
    let read = |name: &str| {
        let p = root.join(name);
        if !fs::symlink_metadata(&p).map_err(|_| "input")?.is_file() {
            return Err("input");
        }
        fs::read(&p).map_err(|_| "input")
    };
    let instant = |x: &str| x.parse::<i64>().map(UtcMillis::new).map_err(|_| "clock");
    let at = instant(at)?;
    let committed = instant(record)?;
    let raw = [
        read("english-download.body")?,
        read("package.body")?,
        read("preamble-download.body")?,
        read("dictionary-download.body")?,
        read("licence.body")?,
    ];
    let inputs = raw.each_ref().map(|b| ContentHash::hash(b));
    let capture = Capture::bind(raw, at, instant(terms)?).map_err(|_| "release")?;
    let plan = tc::role_plan();
    let mut registry = Registry::default();
    let policy = RegistrationContext {
        deny: DenyList::default(),
        lic9_operating_tag: false,
        od06_exposure: false,
        decision: DecisionRef {
            by: "BDX-0124 local point replay".into(),
            on: CivilDate::new(2026, 12, 31).map_err(|_| "decision")?,
        },
    };
    let mut archive = tc::admit(
        capture,
        &mut registry,
        Intake {
            policy: &policy,
            plan: &plan,
            committed,
        },
    )
    .map_err(|_| "admission")?;
    let id = SrcId::new(tc::SOURCE).map_err(|_| "source")?;
    let entry = registry.latest(&id).ok_or("registration")?;
    let member = Readable::Source(id);
    let principal = Principal::AgentSession(AgentSession {
        capabilities: vec![Capability {
            name: "local TC replay".into(),
            opens: vec![member.clone()],
        }],
        used: vec![member],
    });
    let grant = ContentHash::hash(&plan.id().0.to_bytes());
    let session = Session {
        actor: PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Human,
            registry_head: grant,
        },
        capabilities: &principal,
        grant,
    };
    let before = UtcMillis::new(at.get() - 1);
    let early = match archive.as_of(session, before) {
        Ok(_) => return Err("early observation"),
        Err(e) => e.code().ok_or("unregistered refusal")?.raw(),
    };
    let witness = archive.witness();
    let AvailabilityEvidence::OwnRetrieval { retrieved_at } = witness.evidence else {
        return Err("availability");
    };
    if witness.audience != Audience::Public || witness.snapshot != archive.interpretation().snapshot
    {
        return Err("audience");
    }
    let counts = archive.accounting();
    let result = archive.as_of(session, at).map_err(|_| "witnessed cut")?;
    let a = &result.answer;
    a.cut.verify_id(a.id).map_err(|_| "cut id")?;
    let cut_role = a.cut.roles().ok_or("role")?;
    let mut table = Vec::new();
    for point in &a.table.rows {
        serde_json::to_writer(&mut table, point).map_err(|_| "projection")?;
        table.push(b'\n');
    }
    custody(directory, write, &table)?;
    let reading = result.interpretation;
    #[cfg(feature = "fixture-adapter")]
    let controls = json!(tc::boundary_checks());
    #[cfg(not(feature = "fixture-adapter"))]
    let controls = Value::Null;
    let output = json!({
        "source":entry.id,"version":entry.version,"edition":tc::RELEASE,
        "schema":[reading.schema.major,reading.schema.minor],"parser":reading.parser.0,
        "inputs":inputs,"terms":entry.licence_evidence,"attribution":result.attribution,
        "snapshot":reading.snapshot,"interpretation":reading.id().0,"table":a.table.digest.0,
        "projection":ContentHash::hash(&table),"admission":a.admission.0,"output":a.output_digest,
        "cut":a.id.digest(),"reconstructed":a.cut.reconstructed_first_known(),
        "role_plan":result.role.0,"cut_role":cut_role.digest(),
        "frame_as_of":entry.vintage.as_of,"count_period":entry.vintage.reference_period,
        "available":retrieved_at.get(),"recorded":a.record.first_known_at().get(),
        "before":[before.get(),early],"at":a.cut.as_of().cutoff().get(),
        "scope":entry.roles(&registry.roles).iter().map(|v|v.3).collect::<Vec<_>>(),
        "counts":counts,"controls":controls,
    });
    if archive.access_log().records().len() != 1 {
        return Err("access count");
    }
    Ok(output)
}

fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(case) => {
            eprintln!("TC offline check failed at {case}");
            ExitCode::from(2)
        }
    }
}
