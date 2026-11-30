//! A caller may retain a writable handle to a streamed source after filing it.
//! Published raw custody must own different bytes, not another name for that file.

use std::fs::{self, File};
use std::io::{Seek, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use frr_archive::{sha256_hex, store};

#[test]
fn source_write_after_publish_keeps_raw_hash() {
    let parent = Path::new(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(parent).unwrap();
    let root = parent.join(format!(
        "staged-source-isolation-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();

    let original = b"the captured upstream body";
    let hash = sha256_hex(original);
    let staged = store::staging_path(&root, "mutable-source").unwrap();
    let mut caller = File::create_new(&staged).unwrap();
    caller.write_all(original).unwrap();
    caller.sync_all().unwrap();

    assert_eq!(
        store::file_staged(&root, &staged, &hash).unwrap(),
        store::Put::Written
    );
    assert!(staged.exists(), "the caller's source remains available");

    // Keep using the handle opened before publication. Merely renaming or
    // hard-linking that inode into the raw store cannot isolate this write.
    caller.set_len(0).unwrap();
    caller.rewind().unwrap();
    caller
        .write_all(b"caller changed its original source")
        .unwrap();
    caller.sync_all().unwrap();

    assert_eq!(
        fs::read(&staged).unwrap(),
        b"caller changed its original source"
    );
    assert_eq!(fs::read(store::blob_path(&root, &hash)).unwrap(), original);
    assert!(store::rehash_sized(&root, &hash, original.len() as u64).unwrap());
}
