//! Evaluate a supplied register cut offline. A local draft needs no journal
//! key because it never submits a job or changes the store.
use super::{Emit, Input, Path, Value, json, refuse, usage, verb_mode};
use frr_regime::audit::{Attempt, AuditArchive, AuditError};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::ErrorKind,
};

enum Fault {
    Usage,
    Degraded,
    Io,
}

fn read(path: &Path) -> Result<Vec<u8>, Fault> {
    fs::read(path).map_err(|err| match err.kind() {
        ErrorKind::NotFound => Fault::Degraded,
        _ => Fault::Io,
    })
}

fn evaluate(fields: &Value, cwd: &Path) -> Result<Value, Fault> {
    let file = cwd.join(fields["register"].as_str().ok_or(Fault::Usage)?);
    let blobs = fields["blobs"]
        .as_str()
        .map_or_else(|| file.with_file_name("blobs"), |path| cwd.join(path));
    let archive: AuditArchive = serde_json::from_slice(&read(&file)?).map_err(|_| Fault::Usage)?;
    let cut = archive.register.cut;
    // Read only referenced objects. Each object is read once and the pure
    // evaluator checks the binding against its sealed acquisition manifest.
    let cited = archive
        .register
        .laws
        .iter()
        .flat_map(|row| &row.sources)
        .chain(archive.register.actions.iter().flat_map(|a| &a.sources))
        .map(|s| s.digest);
    let captured = archive
        .dockets
        .observations
        .iter()
        .flat_map(|o| &o.attempts)
        .filter_map(|a| match a {
            Attempt::Captured { digest, .. } => Some(*digest),
            Attempt::Unreachable => None,
        });
    let mut held = BTreeMap::new();
    for digest in cited.chain(captured).collect::<BTreeSet<_>>() {
        held.insert(digest, read(&blobs.join(digest.to_string()))?);
    }
    let receipt = archive.evaluate(&held).map_err(|error| match error {
        AuditError::Register | AuditError::Snapshot => Fault::Degraded,
        AuditError::Revision
        | AuditError::Enrollment
        | AuditError::VerificationTime
        | AuditError::Review => Fault::Usage,
    })?;
    Ok(json!({
        "verb":"regime.audit", "synthetic":receipt.synthetic, "cut":cut,
        "digest":receipt.digest(), "receipt":receipt,
    }))
}

pub(super) fn run(input: &Input<'_>, cwd: &Path) -> Emit {
    let entry = input.entry();
    match evaluate(input.fields(), cwd) {
        Ok(data) => {
            let mut out = Emit::ok("frr.regime.audit", data);
            out.mode = verb_mode(entry);
            out.event = entry.event.clone();
            out
        }
        Err(Fault::Usage) => {
            usage("expected a complete audit archive for the supplied register and docket cut")
        }
        Err(Fault::Degraded) => refuse(
            entry,
            None,
            612,
            "register snapshot index or bound source bytes unavailable",
        ),
        Err(Fault::Io) => refuse(
            entry,
            None,
            613,
            "cannot read the register archive or stored snapshot bytes",
        ),
    }
}
