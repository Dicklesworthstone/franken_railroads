//! Synthetic object checks for e2e/regime_register.sh. The shell runner
//! owns the predicates and log. This producer writes only its observation.
#[path = "../tests/support/cut.rs"]
mod cut;

use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::Path,
};

use frr_core::{Blake3, key::PartyId};
use frr_regime::{
    Applicability, ApplicabilityScope, CarrierClass, InstrumentRole, InstrumentTerms, LawVersionId,
    RegisterArchive, Requirement, Row, RowId, RowLoadError, RuleBook, SnapshotIndex, load_rows,
};
use frr_src::custody::Snapshot;
use serde_json::{Value, json};

fn snapshots(a: RegisterArchive, root: &Path, omit: bool) -> Result<Value, String> {
    let target = a.actions.first().ok_or("missing docket action")?;
    let expected = target
        .sources
        .first()
        .ok_or("missing docket source")?
        .digest;
    let mut sealed = Vec::new();
    for pin in &a.snapshots {
        let snapshot = Snapshot::seal(pin.manifest.clone());
        if snapshot.id() != pin.id {
            return Err("unverified snapshot".into());
        }
        if !omit
            || !snapshot
                .manifest()
                .raw
                .iter()
                .any(|b| b.content_hash() == expected)
        {
            sealed.push(snapshot);
        }
    }
    let removed = a.snapshots.len() - sealed.len();
    let index = SnapshotIndex::from_snapshots(&sealed);
    let rows = a
        .laws
        .iter()
        .cloned()
        .map(Row::Law)
        .chain(a.actions.iter().cloned().map(Row::Docket));
    let loaded = match load_rows(&index, rows) {
        Err(RowLoadError::UnresolvedSource {
            row: RowId::Docket(id),
            digest,
        }) => {
            return Ok(
                json!({"status":"unresolved_source", "removed":removed, "row":id,
                "expected_row":target.id,"missing_digest":digest,"expected_digest":expected}),
            );
        }
        Err(other) => return Err(other.to_string()),
        Ok(loaded) => loaded,
    };
    let total = a.laws.len() + a.actions.len();
    let held = loaded
        .laws()
        .map(|l| RowId::Law(l.id))
        .chain(loaded.actions().map(|a| RowId::Docket(a.id)))
        .filter(|&id| !loaded.snapshots(id).is_empty())
        .count();
    let register = a.open().map_err(|err| format!("archive: {err:?}"))?;
    for law in loaded.laws() {
        register
            .show(law.id, |digest| {
                fs::read(root.join(digest.to_string())).ok()
            })
            .map_err(|err| format!("row {:?}: {err:?}", law.id))?;
    }
    Ok(
        json!({"status":"loaded","total": total,"held":held,"removed":removed,
        "cut":register.cut(),"synthetic":register.synthetic()}),
    )
}

fn stale(mut a: RegisterArchive, age: i64) -> Result<Value, String> {
    let id = LawVersionId::new_checked(1144);
    let law = a
        .laws
        .iter()
        .find(|law| law.id == id)
        .ok_or("missing rule")?;
    let slot = law.provision.clone();
    let today = law
        .verified_on
        .checked_add_days(age)
        .map_err(|e| format!("{e:?}"))?;
    // Isolate the age limit. A pending action would independently refuse.
    a.reviewed_actions = a.actions.iter().map(|action| action.digest()).collect();
    let (ev, _) = cut::pin(&mut a, b"fixture:age", &[]);
    let scope = ApplicabilityScope {
        action: Blake3::hash(b"fixture:current-use"),
        movement: None,
        parties: vec![PartyId::new_checked(1)],
        territory: vec![],
        effective: a.as_of,
        carrier_class: Some(CarrierClass::ClassIII),
    };
    let rule = Requirement {
        role: InstrumentRole::Authority,
        alternatives: BTreeMap::from([(id, InstrumentTerms::default())]),
    };
    let rules = BTreeMap::from([(scope.action, BTreeMap::from([(slot, rule)]))]);
    let register = a.open().map_err(|err| format!("{err:?}"))?;
    let book = RuleBook::new(register, rules, &ev).map_err(|err| format!("{err:?}"))?;
    let (version, verdict) = book.resolve(&scope, scope.effective, book.current_cut());
    let Applicability::Applies { proof } = verdict else {
        return Err(format!("cannot resolve rule: {verdict:?}"));
    };
    let review = book.check_current_use(&version, today, &book.docket_cursor());
    Ok(match review {
        Ok(()) => json!({"status":"admitted","age":age,"version":version.digest(),"proof":proof}),
        Err(err) => {
            let rc = err.refusal();
            json!({"status":"refused","age":age,"version":version.digest(),"proof":proof,
                "code":rc.code.raw(),"exit":rc.exit,"row":err.row,"missing":err.missing})
        }
    })
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [register, mode, out] = args.as_slice() else {
        return Err("expected register, case and output".into());
    };
    let bytes = fs::read(register).map_err(|e| e.to_string())?;
    let archive: RegisterArchive = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if !archive.synthetic {
        return Err("requires a synthetic archive".into());
    }
    let root = Path::new(register).with_file_name("blobs");
    let value = match mode.as_str() {
        "load" => snapshots(archive, &root, false)?,
        "omit" => snapshots(archive, &root, true)?,
        "stale" => stale(archive, 91)?,
        "boundary" => stale(archive, 90)?,
        _ => return Err("unknown register probe".into()),
    };
    let file = File::create_new(out).map_err(|e| e.to_string())?;
    serde_json::to_writer(file, &value).map_err(|e| e.to_string())
}
