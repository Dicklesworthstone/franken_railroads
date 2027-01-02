//! BD-0044. Native compartment storage. One metadata row is the publication
//! boundary. Competing connections may transact concurrently. Conflicts on
//! that row require a fresh session. This profile makes no power-loss claim.
mod sweep;
pub use sweep::NativeSweepStore;

use crate::region::{CellWriterRegion, DaemonRegion, ObjectStoreRegion};
use asupersync::runtime::spawn_blocking::DrainedBlockingHandle;
use frr_core::Digest;
use frr_store::{
    BlobRef, CellFault,
    compartment::Database,
    memory::{
        CrashPlan,
        transaction::{Backend, Image, Session},
    },
    read::PinRegistry,
};
use fsqlite::blocking::Connection;
use serde_json::{Value, json};
use std::{
    cell::Cell,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicU64, Ordering},
    },
};

type Result<T> = std::result::Result<T, CellFault>;
pub type NativeStore = Session<NativeBackend>;
const REV: &str = "b6586d7a50645dbda4e94afb06d4a3a2c789a2ab";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeDurabilityProfile(Value);

impl NativeDurabilityProfile {
    fn observed(root: &Path) -> Result<Self> {
        #[cfg(unix)]
        let filesystem = {
            use std::os::unix::fs::MetadataExt;
            fs::metadata(root).map_err(fault)?.dev().to_string()
        };
        #[cfg(not(unix))]
        let filesystem = root.display().to_string();
        Ok(Self(json!({
            "schema":"frr.native.durability/1","fsqlite":"0.5.1","revision":REV,
            "features":["native"],"extensions":[],"journal":"wal","synchronous":"full",
            "install":["write","file_sync_all","verify","atomic_rename","directory_sync_all"],
            "os":std::env::consts::OS,"filesystem_id":filesystem,
            "scope":"process reopen only","power_loss_qualified":false
        })))
    }

    pub fn digest(&self) -> Digest {
        Digest::hash(self.0.to_string().as_bytes())
    }
    pub fn verify_receipt(&self, receipt: &Value) -> bool {
        receipt["profile"] == self.0
            && receipt["profile_digest"] == self.digest().to_string()
            && receipt["generation"].as_i64().is_some_and(|g| g > 0)
            && receipt["image_digest"]
                .as_str()
                .is_some_and(|d| d.parse::<Digest>().is_ok())
    }
}

fn fault(error: impl std::fmt::Display) -> CellFault {
    eprintln!("native store: {error}");
    CellFault::Durability
}

// The permit is installed only inside the drained dispatch. A retained
// non-Send handle on a worker cannot perform IO in another task.
thread_local! { static ACTIVE: Cell<u64> = const {Cell::new(0)}; }
fn admitted() -> Result<()> {
    (ACTIVE.get() != 0)
        .then_some(())
        .ok_or(CellFault::RegionLimit)
}
struct Retire;
impl Drop for Retire {
    fn drop(&mut self) {
        ACTIVE.set(0);
    }
}

type NativeTask<T> = DrainedBlockingHandle<Result<T>>;

async fn join<T>(mut task: NativeTask<T>) -> Result<T> {
    task.join().await.map_err(|_| CellFault::Durability)?
}

fn dispatch_task<T: Send + 'static>(
    daemon: &DaemonRegion,
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<NativeTask<T>> {
    daemon
        .cx()
        .spawn_blocking_drained(move |cx| {
            let writer = CellWriterRegion::new(&cx).map_err(|_| CellFault::RegionLimit)?;
            let objects = ObjectStoreRegion::new(&cx).map_err(|_| CellFault::RegionLimit)?;
            writer
                .verify_native_io(writer.ceiling())
                .map_err(|_| CellFault::RegionLimit)?;
            objects
                .verify_native_io(objects.ceiling())
                .map_err(|_| CellFault::RegionLimit)?;
            if cx.is_cancel_requested() || ACTIVE.get() != 0 {
                return Err(CellFault::RegionLimit);
            }
            static NEXT: AtomicU64 = AtomicU64::new(1);
            let token = NEXT
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                .map_err(|_| CellFault::RegionLimit)?;
            ACTIVE.set(token);
            let _retire = Retire;
            work()
        })
        .map_err(|_| CellFault::RegionLimit)
}

/// One owner per provisioned compartment. A second process cannot abandon
/// live reservations. Clones share the lease and active pin census.
#[derive(Clone)]
pub struct NativeCompartment(Arc<Owner>);
struct Owner {
    path: PathBuf,
    database: Database,
    _lock: File,
    profile: NativeDurabilityProfile,
    pins: Arc<Mutex<PinRegistry>>,
    maintenance: RwLock<()>,
}
impl NativeCompartment {
    pub async fn open(daemon: &DaemonRegion, path: impl Into<Database>) -> Result<Self> {
        let path = path.into();
        join(dispatch_task(daemon, move || Self::recover(path))?).await
    }
    fn marker(&self) -> PathBuf {
        self.0.path.join("initialized")
    }
    fn recover(path: impl Into<Database>) -> Result<Self> {
        admitted()?;
        let db = path.into();
        let path = db.directory().canonicalize().map_err(fault)?;
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.join("owner.lock"))
            .map_err(fault)?;
        lock.try_lock().map_err(fault)?;
        let owner = Self(Arc::new(Owner {
            profile: NativeDurabilityProfile::observed(&path)?,
            database: db,
            path,
            pins: Arc::new(Mutex::new(PinRegistry::new())),
            maintenance: RwLock::new(()),
            _lock: lock,
        }));
        let backend = owner.connect(Rc::default())?;
        Session::open(backend, true, CrashPlan::none(0))?;
        // Also finish an initialization interrupted between the first
        // metadata commit and syncing the marker.
        let marker = owner.marker();
        if !marker.try_exists().map_err(fault)? {
            File::create_new(marker)
                .and_then(|f| f.sync_all())
                .map_err(fault)?;
        }
        File::open(&owner.0.path)
            .and_then(|d| d.sync_all())
            .map_err(fault)?;
        Ok(owner)
    }
    pub fn profile(&self) -> &NativeDurabilityProfile {
        &self.0.profile
    }
    fn connect(&self, stamp: Stamp) -> Result<NativeBackend> {
        admitted()?;
        let conn = Connection::open(self.0.path.join(self.0.database.filename())).map_err(fault)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;
            CREATE TABLE IF NOT EXISTS publication (id INTEGER PRIMARY KEY, generation INTEGER NOT NULL,
             profile TEXT NOT NULL, digest TEXT NOT NULL, image BLOB NOT NULL);").map_err(fault)?;
        let mode: String = conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .map_err(fault)?;
        let sync: i64 = conn
            .query_row("PRAGMA synchronous", [], |r| r.get(0))
            .map_err(fault)?;
        if !mode.eq_ignore_ascii_case("wal") || sync != 2 {
            return Err(CellFault::Durability);
        }
        Ok(NativeBackend {
            dispatch: ACTIVE.get(),
            conn,
            owner: self.clone(),
            stamp,
        })
    }

    /// Each operation opens a verified snapshot. Every mutation refreshes it
    /// from the database before checking the caller's epoch and predecessor.
    pub async fn run<T: Send + 'static>(
        &self,
        daemon: &DaemonRegion,
        work: impl FnOnce(&mut NativeStore) -> Result<T> + Send + 'static,
    ) -> Result<(T, Value)> {
        join(self.run_task(daemon, work)?).await
    }

    fn run_task<T: Send + 'static>(
        &self,
        daemon: &DaemonRegion,
        work: impl FnOnce(&mut NativeStore) -> Result<T> + Send + 'static,
    ) -> Result<NativeTask<(T, Value)>> {
        let owner = self.clone();
        dispatch_task(daemon, move || {
            let stamp = Stamp::default();
            let mut store =
                Session::open(owner.connect(stamp.clone())?, false, CrashPlan::none(0))?;
            let result = work(&mut store)?;
            let (generation, digest) = stamp.get().ok_or(CellFault::Durability)?;
            let profile = owner.profile();
            Ok((
                result,
                json!({"profile":profile.0,"profile_digest":profile.digest(),
                "generation":generation,"image_digest":digest}),
            ))
        })
    }
}
type Stamp = Rc<Cell<Option<(i64, Digest)>>>;
pub struct NativeBackend {
    dispatch: u64,
    conn: Connection,
    owner: NativeCompartment,
    stamp: Stamp,
}
impl NativeBackend {
    fn check_dispatch(&self) -> Result<()> {
        if ACTIVE.get() == self.dispatch {
            Ok(())
        } else {
            Err(CellFault::RegionLimit)
        }
    }
}

impl Backend for NativeBackend {
    fn database(&self) -> Option<&Database> {
        Some(&self.owner.0.database)
    }

    fn maintenance_gate(&self) -> &RwLock<()> {
        &self.owner.0.maintenance
    }

    fn pins(&self) -> Arc<Mutex<PinRegistry>> {
        self.owner.0.pins.clone()
    }

    fn transaction<T>(&self, apply: impl FnOnce(Image) -> Result<(Option<Image>, T)>) -> Result<T> {
        self.check_dispatch()?;
        let db = &self.conn;
        db.execute_batch("BEGIN CONCURRENT").map_err(fault)?;
        struct Rollback<'a>(&'a Connection, bool);
        impl Drop for Rollback<'_> {
            fn drop(&mut self) {
                if self.1 {
                    let _ = self.0.execute_batch("ROLLBACK");
                }
            }
        }
        let mut guard = Rollback(db, true);
        let profile = self.owner.profile().digest().to_string();
        let count: i64 = db
            .query_row("SELECT count(*) FROM publication", [], |r| r.get(0))
            .map_err(fault)?;
        let (generation, image) = match count {
            0 if !self.owner.marker().try_exists().map_err(fault)? => (0, Image::default()),
            1 => {
                let (gen_id, saved, digest, bytes): (i64, String, String, Vec<u8>) = db
                    .query_row(
                        "SELECT generation,profile,digest,image FROM publication WHERE id=1",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                    )
                    .map_err(fault)?;
                let actual = Digest::hash(&bytes);
                if gen_id <= 0 || saved != profile || digest != actual.to_string() {
                    return Err(CellFault::Durability);
                }
                self.stamp.set(Some((gen_id, actual)));
                (gen_id, serde_json::from_slice(&bytes).map_err(fault)?)
            }
            _ => return Err(CellFault::Durability),
        };
        #[cfg(test)]
        rt2::observe(rt2::Event::FenceCheck);
        let (next, output) = apply(image)?;
        if let Some(image) = next {
            let bytes = serde_json::to_vec(&image).map_err(fault)?;
            let digest = Digest::hash(&bytes);
            let seq = generation.checked_add(1).ok_or(CellFault::Durability)?;
            let changed = if generation == 0 {
                db.execute(
                    "INSERT INTO publication VALUES (1,?1,?2,?3,?4)",
                    (seq, profile, digest.to_string(), bytes),
                )
            } else {
                db.execute(
                    "UPDATE publication SET generation=?1,digest=?2,image=?3 WHERE id=1 AND generation=?4",
                    (seq, digest.to_string(), bytes, generation),
                )
            }
            .map_err(fault)?;
            if changed != 1 {
                return Err(CellFault::Durability);
            }
            #[cfg(test)]
            rt2::observe(rt2::Event::MetadataCommit);
            db.execute_batch("COMMIT").map_err(fault)?;
            #[cfg(test)]
            rt2::observe(rt2::Event::Acknowledgement);
            self.stamp.set(Some((seq, digest)));
        } else {
            db.execute_batch("ROLLBACK").map_err(fault)?;
        }
        guard.1 = false;
        Ok(output)
    }
    fn read_external(&self, blob: BlobRef) -> Result<Option<Vec<u8>>> {
        self.check_dispatch()?;
        match fs::read(self.owner.0.path.join(blob.to_string())) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(fault(e)),
        }
    }
    fn install_external(&self, blob: BlobRef, bytes: &[u8]) -> Result<()> {
        self.check_dispatch()?;
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = &self.owner.0.path;
        if let Some(existing) = self.read_external(blob)? {
            if existing != bytes {
                return Err(CellFault::Durability);
            }
        } else {
            let tmp = dir.join(format!(
                ".stage-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let mut file = File::create_new(&tmp).map_err(fault)?;
            file.write_all(bytes).map_err(fault)?;
            #[cfg(test)]
            rt2::observe(rt2::Event::Persistence);
            #[cfg(not(all(test, feature = "mut-rt2-readback-as-durable")))]
            file.sync_all().map_err(fault)?;
            #[cfg(all(test, not(feature = "mut-rt2-readback-as-durable")))]
            rt2::observe(rt2::Event::FileSynced);
            #[cfg(all(test, feature = "mut-rt2-readback-as-durable"))]
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt2-readback-as-durable (relying only on readback of {blob})"
            );
            drop(file);
            if BlobRef::for_bytes(&fs::read(&tmp).map_err(fault)?) != blob {
                return Err(CellFault::Durability);
            }
            fs::rename(&tmp, dir.join(blob.to_string())).map_err(fault)?;
            #[cfg(test)]
            rt2::observe(rt2::Event::Installed);
        }
        File::open(dir).and_then(|d| d.sync_all()).map_err(fault)?;
        #[cfg(test)]
        rt2::observe(rt2::Event::DirectorySynced);
        Ok(())
    }
}

#[cfg(all(test, unix))]
pub(crate) mod process;
#[cfg(all(test, unix))]
mod restart;
#[cfg(test)]
pub(crate) mod rt2;
#[cfg(test)]
pub(crate) mod tests;
