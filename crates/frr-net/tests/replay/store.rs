//! S2 writes on the real memory driver. The admitted excerpt exercises
//! custody and publication, never historical coverage or match precision.
use super::*;
use frr_core::{
    ContentHash,
    ids::{AnchorRef, IdemKey},
};
use frr_net::{
    cache::{Access, Denied},
    replay::store::{PublishFault, ReplayHead},
    schema::ProjectionRequest,
};
use frr_src::admission::ReleaseSetId;
use frr_store::{
    BlobRef, CellFault, CellRead, GENESIS_COMMIT_REF, ObjectFault, ObjectStaging, RegionLimits,
    memory::{CrashPlan, CrashPoint, MemoryStore},
};
use std::cell::Cell;

fn key(n: u8) -> IdemKey {
    IdemKey::from_digest(hash(&[n]))
}

fn scope() -> ContentHash {
    hash(b"Open writer, test twin")
}

fn run_pair(pending: bool, test: impl FnOnce(&Replay<'_>, [ContentHash; 2], ReplayHead, &Grant)) {
    let rows = frr_ingest::CanonicalTable::new(
        narn_fixture::resolving(narn_fixture::lines_table())
            .rows
            .into_iter()
            .filter(|r| r.arc == 300_006)
            .collect(),
    );
    let (a, b, _) = test_pair(rows);
    let grant = Grant(Cell::new(true));
    let (p, q) = (pinned(&a, &grant), pinned(&b, &grant));
    let req = request();
    let archive = archive(1);
    let replay = Replay {
        predecessor: &p,
        successor: &q,
        request: &req,
        evidence: evidence(&archive),
    };
    let pair = [a.manifest.id().0, b.manifest.id().0];
    let (v, len) =
        frr_net::carrier::link_version(&a.narn.carrier.links[0], a.lines_rows.digest).unwrap();
    let mut claims = vec![span(v, 0, len.get())];
    if pending {
        claims.push(span(
            line(999, 0, 100_000, 0).footprint().version(),
            0,
            50_000,
        ));
    }
    let initial = ReplayHead::genesis(scope(), a.manifest.id(), ledger(&claims));
    test(&replay, pair, initial, &grant);
}

#[test]
fn checked_import_rejects_well_formed_ledger_with_unwitnessed_instant() {
    use frr_net::schema::{Ledger, TimeBound, ValidWindow};
    run_pair(false, |entry, pair, old, _| {
        let mut data = old.ledger().clone();
        let row = data.claims_map_mut().values_mut().next().unwrap();
        row.time.valid.window =
            ValidWindow::new(TimeBound::Exact(UtcMillis::new(T0)), TimeBound::Open).unwrap();
        assert_eq!(row.time.valid.start_basis, ValidBasis::Unknown);
        let bytes = data.canonical_bytes();
        let loaded = Ledger::from_bytes(&bytes).unwrap();
        assert_eq!(loaded.canonical_bytes(), bytes);
        let bad = ReplayHead::genesis(scope(), old.release(), loaded);
        let mut db = MemoryStore::new();
        assert!(
            matches!(entry.publish(&mut db,&bad,pair,key(1)),Err(PublishFault::Refused(e)) if e.code.raw()==250),
            "the replay writer admitted Exact with Unknown start basis"
        );
        assert_eq!(db.head(old.cell()), GENESIS_COMMIT_REF);
        assert!(db.active_reservations(old.cell()).is_empty());
        assert!(entry.recover(&db, scope(), pair, key(1)).unwrap().is_none());
        entry.publish(&mut db, &old, pair, key(1)).unwrap();
        eprintln!(
            "rejected a decodable invalid source before persistence, accepted the valid original under the same key"
        );
    });
}

#[test]
fn checked_import_rechecks_the_instrument_on_recovery_and_exact_retry() {
    use frr_net::{
        ledger::{self, AuditFault, LedgerStore},
        schema::{InstrumentRef, Ledger, TimeBound, ValidWindow},
        valid_time::{Endpoint, InstrumentEvidence, ValidFault},
    };
    run_pair(false, |entry, pair, old, _| {
        let reference = InstrumentRef::new(hash(b"approved operating instrument"));
        let start = TimeBound::Exact(UtcMillis::new(T0));
        let operative = InstrumentEvidence {
            operative: true,
            start: Some(start),
            end: None,
        };
        let instruments = BTreeMap::from([(reference, operative)]);
        let mut proof = evidence(entry.evidence.archive);
        proof.validity.instruments = &instruments;
        let mut claim = old.ledger().claims_map().values().next().unwrap().clone();
        claim.time.valid.start_basis = ValidBasis::Instrument(reference);
        claim.time.valid.window = ValidWindow::new(start, TimeBound::Open).unwrap();
        let mut ledger = Ledger::empty(hash(b"imported operating record"));
        ledger.admit(vec![claim], proof.validity).unwrap();
        let initial = ReplayHead::genesis(scope(), old.release(), ledger);
        let approved = Replay {
            evidence: proof,
            ..*entry
        };
        let mut db = MemoryStore::new();
        let saved = approved.publish(&mut db, &initial, pair, key(1)).unwrap();
        let head = db.head(initial.cell());
        assert!(!saved.pending());
        let mut changed = saved.head().ledger().clone();
        let event = &mut changed.lineage_mut()[0];
        assert!(event.time.recorded.first_known_at() > approved.request.as_of.cutoff());
        event.time.valid.window = ValidWindow::new(start, TimeBound::Open).unwrap();
        assert_eq!(
            ledger::audit(&changed, approved.evidence.validity),
            Err(AuditFault::EventTime {
                index: 0,
                fault: ValidFault::Unknown(Endpoint::Start)
            })
        );
        let mut db = db.reopen();
        for inputs in [
            BTreeMap::new(),
            BTreeMap::from([(
                reference,
                InstrumentEvidence {
                    operative: false,
                    ..operative
                },
            )]),
            BTreeMap::from([(
                reference,
                InstrumentEvidence {
                    start: Some(TimeBound::Exact(UtcMillis::new(T0 + 1))),
                    ..operative
                },
            )]),
        ] {
            let mut missing = evidence(entry.evidence.archive);
            missing.validity.instruments = &inputs;
            let rejected = Replay {
                evidence: missing,
                ..*entry
            };
            assert!(matches!(rejected.recover(&db,scope(),pair,key(1)),
                Err(PublishFault::Refused(e)) if e.code.raw()==250));
            assert!(matches!(rejected.publish(&mut db,&initial,pair,key(1)),
                Err(PublishFault::Refused(e)) if e.code.raw()==250));
            assert_eq!(db.head(initial.cell()), head);
            assert!(db.active_reservations(initial.cell()).is_empty());
        }
        assert_eq!(
            approved.recover(&db, scope(), pair, key(1)).unwrap(),
            Some(saved.clone())
        );
        assert_eq!(
            approved.publish(&mut db, &initial, pair, key(1)).unwrap(),
            saved
        );
        assert_eq!(db.head(initial.cell()), head);
        eprintln!(
            "reopened genuine later output, refused missing, revoked or shifted authority on both paths and preserved commit {head:?}"
        );
    });
}

#[test]
fn replay_stores_exact_outputs_and_reauthorizes_retries() {
    run_pair(false, |entry, pair, old, grant| {
        let mut db = MemoryStore::new();
        let (candidate, receipt) = entry.prepare(old.ledger(), pair).unwrap();
        let done = entry.publish(&mut db, &old, pair, key(1)).unwrap();
        assert_eq!(done.before(), old.ledger().version());
        assert_eq!(done.head().ledger(), &candidate);
        assert_eq!(done.head().release(), ReleaseSetId(pair[1]));
        assert_eq!(done.receipt_bytes(), receipt.canonical_bytes());
        assert_eq!(done.report_bytes(), receipt.report_bytes());
        assert_eq!(done.queue_bytes(), receipt.report().queue_bytes());
        assert!(!done.pending());
        assert!(db.active_reservations(old.cell()).is_empty());
        let mut db = db.reopen();
        let first = db.head(old.cell());
        let committed = db.committed_state_digest();
        assert_eq!(done.head().commit(), first);
        let pin = db
            .pin(old.cell(), AnchorRef::from_digest(first.digest()))
            .unwrap();
        assert_eq!(pin.prefix().commits.len(), 1);
        assert_eq!(pin.prefix().head_blobs().len(), 4);
        for bytes in [
            done.receipt_bytes(),
            done.report_bytes(),
            done.queue_bytes(),
            &candidate.canonical_bytes(),
        ] {
            assert_eq!(pin.read_blob(&BlobRef::for_bytes(bytes)).unwrap(), bytes);
        }
        assert_eq!(entry.publish(&mut db, &old, pair, key(1)).unwrap(), done);
        assert_eq!(
            entry.publish(&mut db, done.head(), pair, key(1)).unwrap(),
            done
        );
        assert!(
            entry
                .recover(&db, hash(b"other"), pair, key(1))
                .unwrap()
                .is_none()
        );
        assert!(matches!(entry.publish(&mut db, &old, pair, key(2)),
            Err(PublishFault::Cell(CellFault::StaleExpected { current })) if current == first));
        assert!(matches!(
            entry.publish(&mut db, done.head(), pair, key(2)),
            Err(PublishFault::Refused(_))
        ));
        let mut other = request();
        other.region = frr_net::schema::Region("other".into());
        let different = Replay {
            request: &other,
            evidence: evidence(entry.evidence.archive),
            ..*entry
        };
        assert!(matches!(
            different.recover(&db, scope(), pair, key(1)),
            Err(PublishFault::Refused(_))
        ));
        grant.0.set(false);
        for denied in [
            entry.publish(&mut db, &old, pair, key(1)).unwrap_err(),
            entry.recover(&db, scope(), pair, key(1)).unwrap_err(),
        ] {
            assert!(
                matches!(denied, PublishFault::Refused(e) if e.code == RefusalCode::from_registered(302).unwrap())
            );
        }
        assert_eq!(db.committed_state_digest(), committed);
        eprintln!(
            "S2 {first:?} reopens all four objects, stale, other scope, changed request and withdrawn access checked"
        );
    });
}

#[test]
fn pending_diagnostics_are_durable_without_advancing_the_twin() {
    run_pair(true, |entry, pair, old, _| {
        let mut db = MemoryStore::new();
        let (_, receipt) = entry.prepare(old.ledger(), pair).unwrap();
        assert_eq!(receipt.report().orphans, 1);
        let held = entry.publish(&mut db, &old, pair, key(1)).unwrap();
        assert!(held.pending());
        assert_eq!(held.head().release(), old.release());
        assert_eq!(held.head().ledger(), old.ledger());
        assert_eq!(held.receipt_bytes(), receipt.canonical_bytes());
        // A second review is a distinct write, at a new store position.
        let later = entry.publish(&mut db, held.head(), pair, key(2)).unwrap();
        assert_ne!(held.head().commit(), later.head().commit());
        assert_eq!(held.head().ledger(), later.head().ledger());
        let mut db = db.reopen();
        let tip = db.head(old.cell());
        let retry = entry.publish(&mut db, later.head(), pair, key(1)).unwrap();
        assert_eq!(retry, held);
        assert_eq!(db.head(old.cell()), tip);
        assert_eq!(tip, later.head().commit());
        eprintln!(
            "An orphan held the original TwinVersion through two reports and a historical retry"
        );
    });
}

#[test]
fn all_replay_write_crash_cuts_recover_old_or_complete() {
    run_pair(false, |entry, pair, old, _| {
        let (ledger, receipt) = entry.prepare(old.ledger(), pair).unwrap();
        for point in CrashPoint::ALL {
            let count = if matches!(point, CrashPoint::ObjectStaging | CrashPoint::Persistence) {
                4
            } else {
                1
            };
            for nth in 1..=count {
                let mut db = MemoryStore::with_crash_plan(CrashPlan::at(point, nth, 42));
                entry.publish(&mut db, &old, pair, key(1)).unwrap_err();
                assert_eq!(db.crashed_at(), Some(point), "{point:?} #{nth}");
                let mut db = db.reopen();
                let saved = entry.recover(&db, scope(), pair, key(1)).unwrap();
                assert_eq!(saved.is_some(), point == CrashPoint::Acknowledgement);
                assert_eq!(db.head(old.cell()) == GENESIS_COMMIT_REF, saved.is_none());
                let result = entry.publish(&mut db, &old, pair, key(1)).unwrap();
                if let Some(saved) = saved {
                    assert_eq!(saved, result);
                }
                assert_eq!(result.head().ledger(), &ledger);
                assert_eq!(result.receipt_bytes(), receipt.canonical_bytes());
                let pin = db
                    .pin(
                        old.cell(),
                        AnchorRef::from_digest(result.head().commit().digest()),
                    )
                    .unwrap();
                assert_eq!(pin.prefix().commits.len(), 1);
                assert_eq!(pin.prefix().head_blobs().len(), 4);
                eprintln!("replay {point:?} #{nth} recovered a single complete commit");
            }
        }
    });
}

#[test]
fn replay_persistence_limits_and_late_denial_abandon_reservations() {
    struct RevokeOnStaging {
        view: MemoryStore,
        cell: frr_core::ids::CellId,
        tripped: Cell<bool>,
    }
    impl Access for RevokeOnStaging {
        fn authorize(&self, _: &ProjectionRequest) -> Result<(), Denied> {
            if self.view.active_reservations(self.cell).is_empty() {
                return Ok(());
            }
            self.tripped.set(true);
            Err(Denied("revoked before publication"))
        }
    }
    run_pair(false, |entry, pair, old, _| {
        let mut db = MemoryStore::new();
        let unchanged = |db: &MemoryStore| {
            assert_eq!(db.head(old.cell()), GENESIS_COMMIT_REF);
            assert!(db.active_reservations(old.cell()).is_empty());
            assert!(entry.recover(db, scope(), pair, key(1)).unwrap().is_none());
        };
        db.set_persist_fault(true);
        assert!(matches!(
            entry.publish(&mut db, &old, pair, key(1)),
            Err(PublishFault::Object(ObjectFault::Durability))
        ));
        unchanged(&db);
        db.set_persist_fault(false);
        db.set_limits(RegionLimits {
            max_bytes_per_batch: 1,
            ..db.limits()
        });
        assert!(matches!(
            entry.publish(&mut db, &old, pair, key(1)),
            Err(PublishFault::Object(ObjectFault::RegionLimit))
        ));
        unchanged(&db);
        db.set_limits(RegionLimits::default());
        let late = RevokeOnStaging {
            view: db.clone(),
            cell: old.cell(),
            tripped: Cell::new(false),
        };
        let denied = frr_net::parity::NarnProjector {
            access: &late,
            carrier: entry.successor.carrier.clone(),
            pin: frr_net::coverage::ReleasePin {
                ..entry.successor.pin
            },
            mirror: None,
        };
        let alternate = Replay {
            successor: &denied,
            evidence: evidence(entry.evidence.archive),
            ..*entry
        };
        assert!(matches!(alternate.publish(&mut db, &old, pair, key(1)),
            Err(PublishFault::Refused(e)) if e.code == RefusalCode::from_registered(302).unwrap()));
        assert!(late.tripped.get());
        unchanged(&db);
        entry.publish(&mut db, &old, pair, key(1)).unwrap();
        eprintln!(
            "persistence, single-object limit and late grant loss left no reservation or reply"
        );
    });
}

#[test]
fn replay_batch_limit_abandons_all_four_persisted_objects_before_retry() {
    run_pair(false, |entry, pair, old, _| {
        let (candidate, receipt) = entry.prepare(old.ledger(), pair).unwrap();
        let objects = [
            candidate.canonical_bytes(),
            receipt.report_bytes(),
            receipt.report().queue_bytes(),
            receipt.canonical_bytes(),
        ];
        // Independently count the v1 batch: one record digest, four staged
        // payloads, the pair disposition and the saved recovery coordinates.
        let digest = receipt.digest().as_bytes().len();
        let disposition =
            b"frr.net.replay.pair/1\0".len() + key(1).to_bytes().len() + pair.len() * digest;
        let saved =
            old.commit().to_bytes().len() + digest + old.ledger().version().canonical_bytes().len();
        let exact = digest + objects.iter().map(Vec::len).sum::<usize>() + disposition + saved;
        let mut db = MemoryStore::new();
        db.set_limits(RegionLimits {
            max_bytes_per_batch: exact - 1,
            ..db.limits()
        });
        let failure = entry.publish(&mut db, &old, pair, key(1)).unwrap_err();
        eprintln!(
            "four payload lengths {:?}, exact batch {exact}, one byte short: {failure:?}",
            objects.each_ref().map(Vec::len)
        );
        assert!(matches!(
            failure,
            PublishFault::Cell(CellFault::RegionLimit)
        ));
        for payload in &objects {
            assert!(db.blob_exists_in_durable_storage(&BlobRef::for_bytes(payload)));
        }
        assert_eq!(db.head(old.cell()), GENESIS_COMMIT_REF);
        assert!(db.active_reservations(old.cell()).is_empty());
        assert!(entry.recover(&db, scope(), pair, key(1)).unwrap().is_none());
        db.set_limits(RegionLimits {
            max_bytes_per_batch: exact,
            ..db.limits()
        });
        let done = entry.publish(&mut db, &old, pair, key(1)).unwrap();
        assert_eq!(done.head().ledger(), &candidate);
        assert!(db.active_reservations(old.cell()).is_empty());
        assert_eq!(
            entry.recover(&db.reopen(), scope(), pair, key(1)).unwrap(),
            Some(done)
        );
    });
}

#[test]
fn simultaneous_same_key_does_not_leak_the_losing_reservation() {
    // The final access check gives a deterministic interleaving with a
    // second real writer. No synthetic success or manufactured row.
    struct Rival<'a> {
        store: MemoryStore,
        original: &'a Replay<'a>,
        head: &'a ReplayHead,
        pair: [ContentHash; 2],
        won: Cell<Option<frr_core::ids::CellCommitRef>>,
    }
    impl Access for Rival<'_> {
        fn authorize(&self, _: &ProjectionRequest) -> Result<(), Denied> {
            if self.won.get().is_none()
                && !self.store.active_reservations(self.head.cell()).is_empty()
            {
                let winner = self
                    .original
                    .publish(&mut self.store.clone(), self.head, self.pair, key(1))
                    .unwrap();
                self.won.set(Some(winner.head().commit()));
            }
            Ok(())
        }
    }
    run_pair(false, |entry, pair, old, _| {
        let mut db = MemoryStore::new();
        let rival = Rival {
            store: db.clone(),
            original: entry,
            head: &old,
            pair,
            won: Cell::new(None),
        };
        let right = frr_net::parity::NarnProjector {
            access: &rival,
            carrier: entry.successor.carrier.clone(),
            pin: frr_net::coverage::ReleasePin {
                ..entry.successor.pin
            },
            mirror: None,
        };
        let raced = Replay {
            successor: &right,
            evidence: evidence(entry.evidence.archive),
            ..*entry
        };
        let result = raced.publish(&mut db, &old, pair, key(1)).unwrap();
        assert_eq!(rival.won.get(), Some(result.head().commit()));
        assert!(db.active_reservations(old.cell()).is_empty());
        let pin = db
            .pin(
                old.cell(),
                AnchorRef::from_digest(result.head().commit().digest()),
            )
            .unwrap();
        assert_eq!(pin.prefix().commits.len(), 1);
        assert_eq!(
            entry.recover(&db.reopen(), scope(), pair, key(1)).unwrap(),
            Some(result)
        );
        eprintln!("Both writers returned the same commit and neither kept an active reservation");
    });
}

#[test]
fn same_key_conflicts_on_a_different_admitted_successor() {
    run_pair(false, |entry, pair, old, grant| {
        let mut db = MemoryStore::new();
        let first = entry.publish(&mut db, &old, pair, key(1)).unwrap();
        let mut other = narn_fixture::NarnSet::with_members(
            (
                release("SRC-NA-001", 5),
                entry.successor.pin.lines.clone(),
                T0 + 5 * DAY,
            ),
            (
                release("SRC-NA-002", 6),
                entry.successor.pin.nodes.clone(),
                T0 + 5 * DAY,
            ),
            true,
            &["net.replay"],
        );
        other.manifest = other
            .receipt
            .manifest(Some(old.release()), other.manifest.expected_roster);
        other.admitted.release_set = other.manifest.id();
        let different = [pair[0], other.manifest.id().0];
        assert_ne!(different, pair);
        let right = pinned(&other, grant);
        let changed = Replay {
            successor: &right,
            evidence: evidence(entry.evidence.archive),
            ..*entry
        };
        // Prove the second pair is independently eligible before
        // attributing a refusal to the reused key.
        changed.prepare(old.ledger(), different).unwrap();
        assert!(matches!(
            changed.publish(&mut db, &old, different, key(1)),
            Err(PublishFault::Cell(CellFault::KeyConflict))
        ));
        assert_eq!(db.head(old.cell()), first.head().commit());
        assert_eq!(
            entry.recover(&db, scope(), pair, key(1)).unwrap(),
            Some(first)
        );
        eprintln!("Key conflict preceded stale-head rejection for an eligible different successor");
    });
}

#[test]
fn missing_replay_object_cannot_be_substituted_by_the_reply() {
    run_pair(false, |entry, pair, old, _| {
        for index in 0..4 {
            let mut db = MemoryStore::new();
            let done = entry.publish(&mut db, &old, pair, key(1)).unwrap();
            let anchor = AnchorRef::from_digest(done.head().commit().digest());
            let prefix = db.resolve(old.cell(), anchor).unwrap();
            let id = prefix.commits[0].object_roots[index];
            db.corrupt_drop_blob(BlobRef::from_content_hash(id));
            assert!(matches!(
                entry.recover(&db, scope(), pair, key(1)),
                Err(PublishFault::Corrupt)
            ));
            assert_eq!(db.head(old.cell()), done.head().commit());
            eprintln!("Missing object {index} ({id}) prevented replay recovery");
        }
    });
}
