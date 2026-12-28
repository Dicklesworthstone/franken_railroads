//! BD-0029.5 memory-driver adapter. Synthetic cut numbers identify
//! independent acquisitions of the same public rows. Real-origin and
//! bundle witnesses below are scoped to this isolated contract fixture.
use super::{Matrix, reader::Tables};
use frr_core::{
    Digest,
    ids::{AnchorRef, CellId, IdemKey},
    key::{Sha256, SnapshotId},
    time::{UtcMillis, witness::RecordStamp},
};
use frr_ingest::{
    Interpretation,
    narn_set::{self, Capture, CoherenceReceipt, PublisherBundle},
};
use frr_src::{admission::*, check::*, release::*};
use frr_store::{
    cell::{CanonicalBatch, CellFault, CellWrite},
    lease::Lease,
    memory::MemoryStore,
    object::{BlobRef, ObjectStaging},
    read::CellRead,
};
use std::collections::{BTreeMap, BTreeSet};

pub fn key(name: &str) -> IdemKey {
    IdemKey::from_digest(Digest::hash(name.as_bytes()))
}

pub fn reader(name: &str) -> Digest {
    Digest::hash(name.as_bytes())
}

pub fn snapshots(cut: u8) -> [SnapshotId; 2] {
    assert!((1..=3).contains(&cut));
    [
        SnapshotId(Sha256([cut; 32])),
        SnapshotId(Sha256([cut + 32; 32])),
    ]
}

fn admit(i: &Interpretation, roster: ReaderRosterVersion) -> AdmissionReceipt {
    let extent = ExtentDigest(i.canonical.0);
    let checks = DriftKind::ALL
        .iter()
        .map(|kind| {
            (
                *kind,
                DriftCheck::Clear {
                    stat: DriftStat {
                        value: DriftValue::Count(0),
                        threshold: DriftValue::Count(1),
                        reference: None,
                    },
                },
            )
        })
        .collect();
    AdmissionReceipt::admit(AdmissionParts {
        interpretation: i.id(),
        origin: OriginBinding::Real {
            custody: i.snapshot,
        },
        drift: DriftVerdict {
            checks,
            detectors: DetectorSetVersion(reader("matrix/unchanged")),
            semantic_mode: SemanticMonitorMode::Heuristic {
                sensitivity_label: "fixture".into(),
            },
        },
        completeness: CompletenessVerdict {
            expected: extent,
            observed: extent,
            disposition: Completeness::Complete,
        },
        anchor: RecordStamp::new_checked(
            UtcMillis::new(1_796_464_800_000),
            AnchorRef::from_digest(i.id().0),
        ),
        frozen_readers: vec![],
        roster,
        read_policy: ReadPolicyRef(reader("matrix/default")),
        prev: None,
        uses: BTreeSet::from(["default".to_owned()]),
    })
    .unwrap()
}

pub struct Candidate {
    pub set: EligibleRelease,
    pub predecessor: Option<ReleaseSetId>,
    pub roster: ReaderRosterVersion,
    pub runs: Vec<ReaderRunRef>,
}

impl Candidate {
    pub fn prepare(&self, f: &Fixture) -> Result<Promotion, ReleaseFault> {
        prepare_promotion(
            &f.store,
            &f.scope,
            self.set,
            self.predecessor,
            self.roster,
            &self.runs,
        )
    }

    pub fn advance(&self, f: &mut Fixture, k: IdemKey) -> Result<HeadCommit, ReleaseFault> {
        advance_head(
            &mut f.store,
            &f.scope,
            self.set,
            self.predecessor,
            self.roster,
            &self.runs,
            k,
        )
    }
}

// Capture the bytes reachable from the specific historical anchor, not
// from whichever head happens to be current on a subsequent check.
struct Saved {
    cell: CellId,
    at: AnchorRef,
    objects: BTreeMap<BlobRef, Vec<u8>>,
}

impl Saved {
    fn read(store: &MemoryStore, cell: CellId, at: AnchorRef) -> BTreeMap<BlobRef, Vec<u8>> {
        let pin = store.pin(cell, at).expect("historical prefix");
        pin.prefix()
            .head_blobs()
            .into_iter()
            .map(|b| (b, pin.read_blob(&b).unwrap()))
            .collect()
    }

    fn capture(store: &MemoryStore, cell: CellId) -> Self {
        let at = AnchorRef::from_digest(store.head(cell).digest());
        let objects = Self::read(store, cell, at);
        assert_eq!(objects.len(), 1);
        Self { cell, at, objects }
    }
}

pub struct Fixture {
    pub store: MemoryStore,
    pub scope: DefaultScope,
    pub tables: Tables,
    pub gate: ReadGate,
    admissions: BTreeMap<SnapshotId, AdmissionReceipt>,
    cuts: BTreeMap<ReleaseSetId, u8>,
    saved: Vec<Saved>,
    heads: Vec<HeadView>,
}

impl Fixture {
    pub fn new(m: &Matrix) -> Self {
        let mut f = Self {
            store: MemoryStore::new(),
            scope: DefaultScope(m.scope.clone()),
            tables: Tables::load(),
            gate: ReadGate::default(),
            admissions: BTreeMap::new(),
            cuts: BTreeMap::new(),
            saved: Vec::new(),
            heads: Vec::new(),
        };
        let first = f.offer(m.original);
        let reference = reader("reference");
        // Enrol first, even on genesis. There must be a matching reader
        // result for the very first promotion as well as for successors.
        let initial = f.run(reference, first.set.id());
        enroll_reader(
            &mut f.store,
            &f.scope,
            &initial,
            None,
            first.roster,
            key("register"),
        )
        .unwrap();
        let checked = f.offer(m.original);
        checked.advance(&mut f, key("genesis")).unwrap();
        f.save_head();
        f.check(m.original);
        f
    }

    pub fn head(&self) -> HeadView {
        read_head(&self.store, &self.scope).unwrap()
    }

    pub fn stale(&self) -> ReleaseFault {
        ReleaseFault::Cell(CellFault::StaleExpected {
            current: self.head().cell_commit,
        })
    }

    pub fn save_head(&mut self) {
        self.heads.push(self.head());
        self.saved
            .push(Saved::capture(&self.store, self.scope.cell()));
    }

    pub fn check(&self, cut: u8) {
        let head = self.head().state.head.expect("committed release set");
        assert_eq!(
            self.cuts.get(&head),
            Some(&cut),
            "reader saw a different cut"
        );
        for id in snapshots(cut) {
            let member = self.gate.read("store/admitted", id, "default").unwrap();
            assert_eq!(member, &self.admissions[&id]);
        }
        for saved in &self.saved {
            assert_eq!(
                Saved::read(&self.store, saved.cell, saved.at),
                saved.objects,
                "rewritten history"
            );
        }
        for view in &self.heads {
            let snapshot = read_head_at(&self.store, &self.scope, view.cell_commit).unwrap();
            assert_eq!(&snapshot, view, "a prior release or reader roster changed");
            let cut = self.cuts[&snapshot.state.head.unwrap()];
            for id in snapshots(cut) {
                let member = self.gate.read("store/admitted", id, "default").unwrap();
                assert_eq!(member.id(), self.admissions[&id].id());
            }
        }
    }

    pub fn restart(&mut self) {
        self.store = self.store.reopen();
    }

    pub fn publish(&mut self, cut: u8, index: usize) {
        let i = self.tables.interpretations(snapshots(cut))[index].clone();
        if self.admissions.contains_key(&i.snapshot) {
            return;
        }
        let a = admit(&i, self.head().state.roster.version());
        let cell = CellId::from_digest(reader("matrix/admissions"));
        // Like the BD-0025.5 reference driver, store each immutable
        // receipt separately from the single mutable release pointer.
        let bytes = a.canonical_bytes();
        assert_eq!(Digest::hash(&bytes), a.id().0);
        let reserved = self
            .store
            .reserve(cell, vec![BlobRef::for_bytes(&bytes)])
            .unwrap();
        let staged = self.store.install(&reserved, &bytes).unwrap();
        self.store.persist(&staged).unwrap();
        let (mut w, _) = self.store.acquire(cell).unwrap();
        w.commit(CellWrite {
            expected: self.store.head(cell),
            proposal: CanonicalBatch::new(vec![a.id().0]).with_staged(staged),
            key: IdemKey::from_digest(a.id().0),
        })
        .unwrap();
        drop(w);
        let saved = Saved::capture(&self.store, cell);
        assert_eq!(saved.objects.get(&BlobRef::for_bytes(&bytes)), Some(&bytes));
        self.saved.push(saved);
        self.admissions.insert(i.snapshot, a.clone());
        self.gate.add(a, i);
    }

    pub fn evidence(&mut self, lines: u8, nodes: u8) -> CoherenceReceipt {
        self.publish(lines, 0);
        self.publish(nodes, 1);
        let [l, n] = [snapshots(lines)[0], snapshots(nodes)[1]];
        let retrieved_at = UtcMillis::new(1_796_464_800_000);
        let data_last_edit = UtcMillis::new(1_796_460_000_000);
        // The bundle always names the lines cut's own nodes, including
        // when someone substitutes another equally sized nodes table.
        let bundle = PublisherBundle {
            evidence: SnapshotId(Sha256([lines + 64; 32])),
            names: BTreeSet::from(snapshots(lines)),
        };
        narn_set::receipt(
            &Capture {
                admission: self.admissions[&l].id(),
                snapshot: l,
                retrieved_at,
                data_last_edit,
                table: &self.tables.lines,
            },
            &Capture {
                admission: self.admissions[&n].id(),
                snapshot: n,
                retrieved_at,
                data_last_edit,
                table: &self.tables.nodes,
            },
            Some(&bundle),
        )
    }

    pub fn bind(
        &self,
        proof: &CoherenceReceipt,
        lines: u8,
        nodes: u8,
    ) -> Result<EligibleRelease, narn_set::SetFault> {
        let state = self.head().state;
        let manifest = proof.manifest(state.head, state.roster.version());
        let lines = &self.admissions[&snapshots(lines)[0]];
        let nodes = &self.admissions[&snapshots(nodes)[1]];
        narn_set::coherent_default(&manifest, proof, &[lines, nodes])
    }

    pub fn run(&self, who: Digest, id: ReleaseSetId) -> ReaderRunRef {
        let members = self.tables.interpretations(snapshots(self.cuts[&id]));
        for i in &members {
            assert_eq!(self.admissions[&i.snapshot].interpretation(), i.id());
        }
        self.tables.run(who, id, &members)
    }

    pub fn offer(&mut self, cut: u8) -> Candidate {
        let proof = self.evidence(cut, cut);
        let set = self.bind(&proof, cut, cut).unwrap();
        let state = self.head().state;
        self.cuts.insert(set.id(), cut);
        let runs = state
            .roster
            .readers()
            .keys()
            .map(|id| self.run(*id, set.id()))
            .collect();
        Candidate {
            set,
            predecessor: state.head,
            roster: state.roster.version(),
            runs,
        }
    }
}
