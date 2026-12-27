#![cfg(test)]
//! A bounded, external-object storage fault model. Preserve the actual
//! committed database, but rebuild the external volume from barriers only.
//! It says nothing about controller caches or fsqlite's own power-loss safety.
use super::*;
use std::{fs::File, io::Write, path::Path};

#[derive(Default)]
struct Volume {
    flushed: Option<Vec<u8>>,
    renamed: bool,
    visible: bool,
}

impl Volume {
    fn record(&mut self, dir: &Path, event: Event) {
        match event {
            Event::FileSynced => {
                let staged: Vec<_> = fs::read_dir(dir)
                    .unwrap()
                    .map(|e| e.unwrap().path())
                    .filter(|p| {
                        p.file_name()
                            .unwrap()
                            .to_string_lossy()
                            .starts_with(".stage-")
                    })
                    .collect();
                assert_eq!(staged.len(), 1);
                self.flushed = Some(fs::read(&staged[0]).unwrap());
            }
            Event::Installed => self.renamed = true,
            Event::DirectorySynced => self.visible = self.renamed,
            _ => {}
        }
    }

    // A separate, fresh volume avoids modifying even the test writer's
    // original image. A visible file without synced contents does not
    // acquire bytes simply because a live read-back succeeded.
    fn restart(&self, source: &Path, blob: BlobRef, lose_directory: bool) -> NativeStore {
        let restored = directory();
        for entry in fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            if name == "initialized" || name.to_string_lossy().starts_with("cells.db") {
                fs::copy(entry.path(), restored.join(name)).unwrap();
            }
        }
        if self.visible
            && !lose_directory
            && let Some(bytes) = &self.flushed
        {
            let mut file = File::create_new(restored.join(blob.to_string())).unwrap();
            file.write_all(bytes).unwrap();
            file.sync_all().unwrap();
        }
        open(restored)
    }
}

fn storage_loss() -> Value {
    exercise(|| {
        let path = directory();
        let bytes = payload(98);
        let blob = BlobRef::for_bytes(&bytes);
        let image = Rc::new(RefCell::new(Volume::default()));
        let mut store = open(path.clone());
        let staged = stage(&mut store, &bytes);
        let device = Rc::clone(&image);
        let source = path.clone();
        instrument(
            move |event| device.borrow_mut().record(&source, event),
            || store.persist(&staged).unwrap(),
        );
        assert_eq!(fs::read(path.join(blob.to_string())).unwrap(), bytes);
        let head = store
            .acquire(cell())
            .unwrap()
            .0
            .commit(request(98, GENESIS_COMMIT_REF, staged))
            .unwrap();
        assert_eq!(store.read(&blob), Some(bytes.clone()));
        let profile = store.backend().owner.profile().0.clone();
        drop(store);

        let volume = image.borrow();
        let recovered = volume.restart(&path, blob, false);
        assert_eq!(recovered.head(cell()), head);
        let readable = recovered.read(&blob).as_deref() == Some(bytes.as_slice());
        let mut control = volume.restart(&path, blob, true);
        assert_eq!(control.head(cell()), head);
        assert_eq!(control.read(&blob), None);
        assert_eq!(
            control.acquire(cell()).err(),
            Some(CellFault::CellCorrupted {
                cell: cell(),
                missing_blob: blob
            })
        );
        json!({
            "model":"external-object-drop-unsynced/1",
            "metadata":"actual closed database preserved",
            "profile":profile, "published":head, "live_readback":true,
            "file_sync":volume.flushed.is_some(), "directory_sync":volume.visible,
            "survived":readable, "lost_directory_control":"cell_corrupted"
        })
    })
}

#[test]
fn fault_models_reported_separately() {
    #[cfg(unix)]
    let process_failure = super::process::trial(CrashPoint::Acknowledgement, 98, false);
    #[cfg(not(unix))]
    let process_failure = json!({"scope":"unavailable","verified":false});
    let receipt = json!({
        "process_failure":process_failure,
        "storage_fault_model":storage_loss()
    });
    crate::native_store::tests::observe_suite("fault-model", receipt.clone());
    eprintln!("BD-0046.1 models {receipt}");
    #[cfg(unix)]
    {
        assert_eq!(receipt["process_failure"]["verified"], true);
        assert_eq!(receipt["process_failure"]["signal"], 9);
    }
    let model = &receipt["storage_fault_model"];
    assert_eq!(model["profile"]["power_loss_qualified"], false);
    assert_eq!(model["profile"]["scope"], "process reopen only");
    assert_eq!(
        model["survived"], true,
        "live readback cannot substitute for durability: {receipt}"
    );
    assert_eq!(model["file_sync"], true);
    assert_eq!(model["directory_sync"], true);
}
