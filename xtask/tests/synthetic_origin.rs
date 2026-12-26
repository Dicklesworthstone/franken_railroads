//! BD-0065.2 tests 4 and 8. This test-only composition root can exercise
//! both sides of the generated-topology adapter boundary.
include!("../../crates/frr-gen/tests/disclosure/fixture.rs");

use rustix::time::{ClockId, clock_gettime};

struct ThreadMeter;
impl CoreMeter for ThreadMeter {
    fn core_ns(&self) -> u64 {
        let now = clock_gettime(ClockId::ThreadCPUTime);
        now.tv_sec as u64 * 1_000_000_000 + now.tv_nsec as u64
    }
}

#[test]
fn cadence_cost_reported() {
    let mirror = register(vec![recipe(1, 10), recipe(2, 15), recipe(3, 20)]).unwrap();
    let (owner, sealed) = draw(&mirror);
    let mut episode = mirror
        .begin(&owner, &sealed, episode_spec(1), &ThreadMeter)
        .unwrap();
    let to = owner.grant(person(1), actor());
    // Build an episode's projected terminal observations and consume each
    // delivered table on the same measured thread. No sleep or filler work.
    let frame: Vec<_> = (0_u32..1024)
        .map(|n| {
            let bytes = format!("T{n},{}\n", n % 121);
            FactDelta {
                key: Digest::hash(&n.to_be_bytes()),
                ..row(1, bytes.as_bytes())
            }
        })
        .collect();
    let bytes = frame
        .iter()
        .map(|f| match &f.change {
            Change::Insert(Contribution::Row(bytes)) => bytes.len() as u64,
            _ => unreachable!("known terminal rows"),
        })
        .sum::<u64>();
    let mut id = 1;
    while let Some(cut) = episode.next_release() {
        let facts = if cut == 10 { frame.as_slice() } else { &[] };
        let prefix = episode.commit(episode.prefix(), cut, facts).unwrap();
        let batch = episode.render(operator(id), window(cut), prefix).unwrap();
        let payload = episode
            .deliver(&batch, &to, Tick::new(cut + 3), None)
            .unwrap();
        let dwell: u64 = std::str::from_utf8(&payload)
            .unwrap()
            .lines()
            .map(|l| l.split_once(',').unwrap().1.parse::<u64>().unwrap())
            .sum();
        assert_eq!(dwell, (0..1024).map(|n| n % 121).sum::<u64>());
        id += 1;
    }
    let profile = episode.profile().unwrap();
    let (charged, total) = profile.mirror_share().unwrap();
    assert_eq!(profile.operators.len(), 3);
    let mut attributed = 0;
    for (id, cost) in &profile.operators {
        assert_eq!(
            (cost.events, cost.rows, cost.reports, cost.bytes),
            (1024, 1024, 1, bytes)
        );
        assert!(
            cost.accumulator_ns > 0 && cost.materialization_ns > 0,
            "{id:?} had no measured work"
        );
        attributed += cost.core_ns();
        let (whole, nanos) = cost.core_seconds();
        assert_eq!(whole * 1_000_000_000 + u64::from(nanos), cost.core_ns());
        eprintln!(
            "operator {} {whole}.{nanos:09} core-seconds, {} rows, {} bytes",
            id.digest(),
            cost.rows,
            cost.bytes
        );
    }
    assert!(attributed <= charged && charged <= total);
    assert_eq!(
        profile.within_limit().unwrap(),
        u128::from(charged) * 10 <= u128::from(total) * 3
    );
    eprintln!(
        "MIRROR_CPU_PROFILE {}",
        serde_json::to_string(&profile).unwrap()
    );
    eprintln!(
        "KILL-GEN-2 diagnostic {charged}/{total} on a mirror-heavy fixture. This is not the registered episode workload."
    );
}

mod waybill {
    use super::*;
    use frr_core::{
        ids::{AnchorRef, IdemKey},
        lane::LicenceLane,
        refusal::RefusalCode,
        time::{CivilDate, witness::RecordStamp},
    };
    use frr_src::{
        Role as SourceRole,
        admission::*,
        check::*,
        custody::*,
        parse::{ParseRefusal, Parser},
        release::*,
    };
    use frr_store::{
        memory::MemoryStore,
        object::{BlobRef, BlobStore},
    };

    include!("support/mirror_waybill.rs");

    fn acquisition(bytes: &[u8], schema: SchemaVersion) -> Snapshot {
        let day = CivilDate::new(2026, 12, 1).unwrap();
        dated_acquisition(bytes, schema, DataPeriod { from: day, to: day })
    }

    struct Line(String, u32);
    impl CanonicalRow for Line {
        fn key(&self) -> Vec<u8> {
            self.0.as_bytes().to_vec()
        }
        fn row_hash(&self) -> Digest {
            Digest::hash(&[self.0.as_bytes(), &self.1.to_be_bytes()].concat())
        }
    }

    /// A minimal fixture parser using the ordinary Parser and BlobStore
    /// interfaces. Neither the bytes nor the parser distinguish provenance.
    struct Lines {
        source: frr_src::SrcId,
        change_rows_after_digest: bool,
    }
    impl Parser for Lines {
        type Row = Line;
        fn source(&self) -> frr_src::SrcId {
            self.source.clone()
        }
        fn version(&self) -> ParserVersion {
            ParserVersion(d(72))
        }
        fn parse(
            &self,
            snapshot: &Snapshot,
            blobs: &dyn BlobStore,
        ) -> Result<CanonicalTable<Line>, ParseRefusal> {
            let bad = || ParseRefusal {
                code: RefusalCode::from_registered(201).unwrap(),
                row: None,
                detail: "expected a line id and whole miles".into(),
            };
            let raw = snapshot
                .manifest()
                .raw
                .first()
                .and_then(|blob| blobs.read(blob))
                .ok_or_else(bad)?;
            let text = std::str::from_utf8(&raw).map_err(|_| bad())?;
            let mut rows = Vec::new();
            for line in text.lines() {
                let (name, miles) = line.split_once(',').ok_or_else(bad)?;
                rows.push(Line(name.to_owned(), miles.parse().map_err(|_| bad())?));
            }
            let mut table = CanonicalTable::new(rows);
            if self.change_rows_after_digest {
                table.rows.clear();
            }
            Ok(table)
        }
    }

    #[test]
    fn synthetic_origin_absorbing() {
        let mirror = register(vec![recipe(1, 10)]).unwrap();
        let (owner, sealed) = draw(&mirror);
        let spec = episode_spec(1);
        let mut e = mirror.begin(&owner, &sealed, spec, &ThreadMeter).unwrap();
        let prefix = e
            .commit(e.prefix(), 10, &[row(2, b"L2,7\n"), row(1, b"L1,12\n")])
            .unwrap();
        let rendered = e.render(operator(1), window(10), prefix).unwrap();
        let received = e
            .deliver(
                &rendered,
                &owner.grant(person(1), actor()),
                Tick::new(13),
                None,
            )
            .unwrap();
        let captured = Captured(b"L1,12\nL2,7\n".to_vec());
        assert_eq!(received, captured.0);
        let schema = rendered.rule().schema.clone();
        let snap = acquisition(&captured.0, schema.clone());
        let parser = Lines {
            source: schema.source.clone(),
            change_rows_after_digest: false,
        };
        let parsed = parser.parse(&snap, &captured).unwrap();
        let interp = Interpretation {
            snapshot: snap.id(),
            parser: parser.version(),
            schema: schema.clone(),
            canonical: parsed.digest,
        };
        let real = AdmissionReceipt::admit(parts(&interp)).unwrap();
        let expected = SyntheticOrigin {
            world: sealed.commitment().digest(),
            renderer: RendererVersion(mirror.id().digest()),
            run_namespace: spec.namespace,
        };
        let importer = SyntheticImport::new(expected, schema.clone());
        let foreign = Lines {
            source: frr_src::SrcId::new("SRC-US-028").unwrap(),
            change_rows_after_digest: false,
        };
        assert_eq!(
            importer.admit(&rendered, &snap, &foreign, parts(&interp)),
            Err(ImportError::WrongScope),
            "an adapter for another source cannot admit identical bytes"
        );
        let stale = Lines {
            source: schema.source.clone(),
            change_rows_after_digest: true,
        };
        assert_eq!(
            importer.admit(&rendered, &snap, &stale, parts(&interp)),
            Err(ImportError::WrongInterpretation),
            "a substituted table cannot carry forward the old digest"
        );
        let (synth, synthetic_interp) = importer
            .admit(&rendered, &snap, &parser, parts(&interp))
            .unwrap();
        assert_eq!(synthetic_interp, interp);
        assert_eq!(synth.interpretation(), real.interpretation());
        assert_ne!(synth.id(), real.id());
        assert_eq!(synth.origin(), OriginBinding::Synthetic(expected));
        for other in [
            SyntheticOrigin {
                world: d(70),
                ..expected
            },
            SyntheticOrigin {
                renderer: RendererVersion(d(71)),
                ..expected
            },
            SyntheticOrigin {
                run_namespace: SealedRunNamespace(d(72)),
                ..expected
            },
        ] {
            assert!(matches!(
                SyntheticImport::new(other, schema.clone()).admit(
                    &rendered,
                    &snap,
                    &parser,
                    parts(&interp)
                ),
                Err(ImportError::WrongScope)
            ));
        }
        let other = acquisition(b"L1,13\nL2,7\n", schema.clone());
        assert!(matches!(
            importer.admit(&rendered, &other, &parser, parts(&interp)),
            Err(ImportError::WrongSnapshot)
        ));
        let changed = SchemaVersion {
            minor: 1,
            ..schema.clone()
        };
        assert!(matches!(
            SyntheticImport::new(expected, changed).admit(
                &rendered,
                &snap,
                &parser,
                parts(&interp)
            ),
            Err(ImportError::WrongScope)
        ));
        let mut substituted = parts(&interp);
        substituted.interpretation = InterpretationId(d(99));
        assert!(matches!(
            importer.admit(&rendered, &snap, &parser, substituted),
            Err(ImportError::WrongInterpretation)
        ));

        let mut reads = ReadGate::default();
        reads.add(synth.clone(), synthetic_interp);
        let path = "store/open/raw/lines";
        let rc = RefusalCode::from_registered(254).expect("RC-254");
        for (target, label) in [
            (ReadTarget::RealCut(SourceRole::Calibrate), "calibrate"),
            (ReadTarget::RealCut(SourceRole::Validate), "validate"),
            (ReadTarget::RealMonitor, "monitor"),
        ] {
            assert_eq!(
                eligible(&synth, target),
                Err(EligibilityError::SyntheticOfferedAsReal { code: Some(rc) })
            );
            assert!(reads.read(path, snap.id(), label).is_err());
            assert!(reads.read_for(path, snap.id(), label, target).is_err());
            assert_eq!(
                reads.read_for(
                    path,
                    snap.id(),
                    label,
                    ReadTarget::Synthetic(spec.namespace)
                ),
                Ok(&synth)
            );
            assert!(
                reads
                    .read_for(
                        path,
                        snap.id(),
                        label,
                        ReadTarget::Synthetic(SealedRunNamespace(d(91)))
                    )
                    .is_err()
            );
        }
        reads.add(real.clone(), interp);
        assert_eq!(reads.read(path, snap.id(), "calibrate"), Ok(&real));
        assert_eq!(
            reads.read_for(
                path,
                snap.id(),
                "validate",
                ReadTarget::RealCut(SourceRole::Validate)
            ),
            Ok(&real)
        );
        assert_eq!(
            reads.read_for(path, snap.id(), "monitor", ReadTarget::RealMonitor),
            Ok(&real)
        );

        let mut store = MemoryStore::new();
        let scope = DefaultScope("lines/default".into());
        let roster = Roster::default().version();
        let promote = |store: &mut MemoryStore, receipt: &AdmissionReceipt, predecessor| {
            let manifest = ReleaseSetManifest {
                contract: ReleaseSetContractRef(d(82)),
                members: BTreeMap::from([(MemberRole::NarnLines, receipt.id())]),
                coherence: CoherenceReceiptRef(d(83)),
                expected_predecessor: predecessor,
                expected_roster: roster,
            };
            advance_head(
                store,
                &scope,
                EligibleRelease::for_default(&manifest, &[receipt])?,
                predecessor,
                roster,
                &[],
                IdemKey::from_digest(d(84)),
            )
        };
        let rejected = Err(ReleaseFault::Ineligible(
            EligibilityError::SyntheticOfferedAsReal { code: Some(rc) },
        ));
        assert_eq!(promote(&mut store, &synth, None), rejected);
        assert_eq!(read_head(&store, &scope).unwrap().state.head, None);
        let advanced = promote(&mut store, &real, None).unwrap();
        let before = read_head(&store, &scope).unwrap();
        assert_eq!(before.state.head, Some(advanced.head));
        assert_eq!(promote(&mut store, &synth, Some(advanced.head)), rejected);
        assert_eq!(read_head(&store, &scope).unwrap(), before);
        eprintln!(
            "Same source bytes, table and interpretation. Different admission ids. Real CAS advanced, synthetic CAS, Calibrate, Validate and Monitor refused with RC-254."
        );
    }
}
