//! The extension uses a different result type from a Waybill table or
//! A1. It measures the actual bytes behind the synthetic freight snapshot.
use super::*;
use frr_ingest::BlobRef;

fn fixture() -> Address {
    let pin: Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/ingest/SRC-US-066/0.1/snapshots.json"
    ))
    .unwrap();
    Address {
        snapshot: serde_json::from_value(pin["input"]["snapshot"].clone()).unwrap(),
        blob: serde_json::from_value(pin["input"]["blob"].clone()).unwrap(),
        quarantine: false,
    }
}

fn read(store: &dyn Store) -> Result<Vec<Artifact>> {
    let key = fixture();
    let data = store.read(key).ok_or(Fault::Input)?;
    Ok(vec![Artifact {
        name: "fixture.raw",
        snapshots: vec![key.snapshot],
        expected: key.blob.content_hash(),
        actual: ContentHash::hash(&data),
        detail: json!({"size":data.len()}),
    }])
}

#[test]
fn scope_extension_runs() {
    let key = fixture();
    let raw = include_bytes!("../../../../../fixtures/ingest/SRC-US-066/0.1/input.csv");
    assert_eq!(key.blob, BlobRef::for_bytes(raw));
    let root = std::env::temp_dir().join(format!(
        "frr-0034-{}-{}",
        std::process::id(),
        std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let folder = root.join("store/open/raw").join(key.snapshot.0.to_string());
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(key.blob.to_string()), raw).unwrap();
    let mut scope = Scope {
        name: "fixture",
        region: None,
        run: read,
    };
    let output = measure(&scope, &root).unwrap();
    assert_eq!(output["scope"], "fixture");
    assert_eq!(output["artifacts"][0]["equal"], true);
    assert_eq!(output["artifacts"][0]["digest"], key.blob.to_string());
    assert_eq!(output["snapshot_set"], json!([key.snapshot]));
    scope.run = |store| {
        let mut rows = read(store)?;
        rows[0].expected = ContentHash::hash(b"wrong");
        Ok(rows)
    };
    assert_eq!(measure(&scope, &root), Err(Fault::Different));
    scope.run = |store| {
        let mut rows = read(store)?;
        rows[0].snapshots.clear();
        Ok(rows)
    };
    assert_eq!(measure(&scope, &root), Err(Fault::Input));
    scope.run = |store| {
        let mut rows = read(store)?;
        rows.extend(read(store)?);
        Ok(rows)
    };
    assert_eq!(measure(&scope, &root), Err(Fault::Input));
    scope.run = |store| {
        let mut key = fixture();
        key.quarantine = true;
        let _ = store.read(key);
        read(store)
    };
    assert_eq!(measure(&scope, &root), Err(Fault::Input));
    scope.run = |_| Ok(vec![]);
    assert_eq!(measure(&scope, &root), Err(Fault::Input));
    println!(
        "New scope measured {} bytes, rejected wrong digest, missing input, duplicate, swallowed read error and empty report",
        raw.len()
    );
}
