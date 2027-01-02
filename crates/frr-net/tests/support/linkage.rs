//! BD-0036 linkage producer. Exercises the real Form 71 reader, fixture
//! admissions and record projector. These are not headed release grants.
#[path = "linkage/iowa.rs"]
mod iowa;
#[path = "linkage/m0.rs"]
mod m0;

use super::{
    Cell, CivilDate, Grant, LicenceLane, NarnSet, ProjectFault, ProjectionReceipt, SnapshotId,
    UtcMillis,
    admission::{self, ADMITTED_AT},
    ledger,
    parity::{fixture, interpreted, record},
};
use frr_ingest::{
    BlobRef, BlobStore, CanonicalTable, CommittedSnapshots, Interpretation, Parser, Snapshot,
    form71::{Form71CurrentParser, Form71Row, HEADER_1_0, form71_schema},
};
use frr_net::{
    linkage::{Decision, Fault, Form71, Witness, balanced},
    parity::READ_SCOPE,
    schema::{ExclusionReason, LinkedObject, TrackSlot},
};
use frr_src::{
    admission::{AdmissionId, ReadGate},
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        UpstreamMeta,
    },
};

struct Bytes<'a>(&'a [u8]);

impl BlobStore for Bytes<'_> {
    fn read(&self, key: &BlobRef) -> Option<Vec<u8>> {
        (*key == BlobRef::for_bytes(self.0)).then(|| self.0.to_vec())
    }
}

struct Inventory {
    gate: ReadGate,
    admission: AdmissionId,
    snapshot: SnapshotId,
    committed: CommittedSnapshots,
    table: CanonicalTable<Form71Row>,
}

impl Inventory {
    fn read(data: &[u8], retrieved: i64) -> Self {
        let date = CivilDate::new(2026, 11, 29).unwrap();
        let schema = form71_schema();
        let mut committed = CommittedSnapshots::default();
        let input = Snapshot::seal(AcquisitionManifest {
            source: schema.source.clone(),
            entry_version: 1,
            schema: schema.clone(),
            retrieved_at: UtcMillis::new(retrieved),
            retrieval: Retrieval::Archive {
                origin: "test-only Form 71 linkage inputs".into(),
            },
            raw: vec![BlobRef::for_bytes(data)],
            upstream: UpstreamMeta::SocrataRowsUpdatedAt(UtcMillis::new(1_795_956_624_000)),
            published: None,
            data_period: DataPeriod {
                from: date,
                to: date,
            },
            licence_evidence: LicenceEvidenceRef::IsEvidence,
            lane: LicenceLane::Open,
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        });
        let snapshot = committed.commit(input, &Bytes(data)).unwrap();
        let table = Form71CurrentParser
            .parse(committed.snapshot(snapshot).unwrap(), &Bytes(data))
            .unwrap();
        let interp = Interpretation {
            snapshot,
            parser: Form71CurrentParser.version(),
            schema,
            canonical: table.digest,
        };
        let grant = admission::real(interp.id(), snapshot, READ_SCOPE);
        let admission = grant.id();
        let mut gate = ReadGate::default();
        gate.add(grant, interp);
        Self {
            gate,
            admission,
            snapshot,
            committed,
            table,
        }
    }

    fn pin(&self) -> Form71<'_> {
        Form71 {
            gate: &self.gate,
            admission: self.admission,
            path: "open/form71/current",
            committed: &self.committed,
            snapshot: self.snapshot,
            table: &self.table,
        }
    }
}

// Sparse test CSV in the actual export layout. A suspect train speed must
// never suppress otherwise valid crossing geometry.
fn export(sites: &[(&str, &str, &str, &str, &str, &str)]) -> Vec<u8> {
    let header = HEADER_1_0.trim_end_matches('\n');
    let mut out = format!("{header}\n");
    let columns = frr_ingest::csv::iter(header).next().unwrap().unwrap();
    for &(number, state, x, y, position, reason) in sites {
        let mut row = vec![""; columns.len()];
        for (name, value) in [
            ("Crossing ID", number),
            ("State Code", state),
            ("Longitude", x),
            ("Latitude", y),
            ("Crossing Position Code", position),
            ("Reason Description", reason),
            ("Reporting Agency Type", "Railroad"),
            ("Railroad Code", "UP"),
            ("Maximum Timetable Speed", "999"),
        ] {
            let i = columns.iter().position(|s| s.trim() == name).unwrap();
            row[i] = value;
        }
        out.push_str(&row.join(","));
        out.push('\n');
    }
    out.into_bytes()
}

fn oregon() -> NarnSet {
    let (s, _) = fixture(&[READ_SCOPE], false);
    let mut lines = s.lines_rows.rows;
    lines.retain(|r| r.arc == 300006);
    assert_eq!(lines.len(), 1);
    NarnSet::with_members(
        (
            s.lines,
            CanonicalTable::new(lines),
            s.receipt.lines.retrieved_at_ms,
        ),
        (s.nodes, s.nodes_rows, s.receipt.nodes.retrieved_at_ms),
        false,
        &[READ_SCOPE],
    )
}

const ACTIVE: (&str, &str, &str, &str, &str, &str) =
    ("123456A", "41", "-121.59236", "42.018062", "1", "Re-Open");

#[test]
fn admitted_crossings_bind_custody_and_conserve_every_input() {
    let data = export(&[
        ACTIVE,
        ACTIVE,
        ("123457B", "41", "-121.59236", "42.01857", "1", "Re-Open"),
        ("123458C", "41", "", "", "1", "Closed"),
        ("123459D", "41", "", "", "1", "Re-Open"),
        ("123460E", "41", "0", "0", "1", "Re-Open"),
    ]);
    let mut inv = Inventory::read(&data, ADMITTED_AT - 1);
    let set = oregon();
    let grant = Grant(Cell::new(true));
    let p = interpreted(&set, &grant);
    let req = record(ADMITTED_AT);
    let book = ledger(vec![]);
    let baseline = p.record(&book, &req).unwrap();
    let linked = p.linkage(&book, &req, Some(inv.pin())).unwrap();
    let receipt = &linked.record().receipt;
    assert_eq!(linked.record().graph, baseline.graph);
    assert_eq!(receipt.admitted_inputs, baseline.receipt.admitted_inputs);
    assert!(receipt.snapshots.contains(&inv.snapshot));
    assert_ne!(receipt.merkle_root, baseline.receipt.merkle_root);
    assert_eq!(
        ProjectionReceipt::from_bytes(&receipt.canonical_bytes()).unwrap(),
        receipt.clone().into_canonical()
    );
    let (d, g) = linked.strata().next().unwrap();
    assert!(balanced(d));
    assert_eq!(d.object, LinkedObject::Crossing);
    assert_eq!(g.scope.as_ref().unwrap().state.as_deref(), Some("41"));
    assert_eq!(g.observations.len(), 6);
    assert_eq!(
        (
            d.enumerated,
            d.eligible,
            d.uniquely_linked,
            d.ambiguous,
            d.unmatched
        ),
        (6, 2, 1, 0, 1)
    );
    assert_eq!(
        d.excluded,
        [
            (ExclusionReason::NoGeometry, 1),
            (ExclusionReason::Closed, 1),
            (ExclusionReason::DuplicateSourceRow, 1),
            (ExclusionReason::Sentinel, 1),
        ]
    );
    let find = |decision| {
        g.observations
            .iter()
            .find(|x| x.decision == decision)
            .unwrap()
    };
    let a = &find(Decision::Unique).candidates[0];
    assert!(a.distance.get() < 1_000);
    assert!(a.point.s.offset().get() > 500_000);
    assert_eq!(a.point.track, TrackSlot::Corridor);
    let far = &find(Decision::Unmatched).candidates[0];
    assert!((50_000..60_000).contains(&far.distance.get()));
    inv.table.rows.reverse();
    assert_eq!(p.linkage(&book, &req, Some(inv.pin())).unwrap(), linked);
    let fresh = Inventory::read(&data, ADMITTED_AT);
    let new = p.linkage(&book, &req, Some(fresh.pin())).unwrap();
    assert_eq!(new.record().receipt.linkage, receipt.linkage);
    assert_ne!(new.record().receipt.merkle_root, receipt.merkle_root);
    println!(
        "Form 71 6 rows, 2 eligible, nearest {} mm, unmatched {} mm, root {:?}",
        a.distance.get(),
        far.distance.get(),
        receipt.merkle_root
    );
}

#[test]
fn linked_record_cannot_borrow_another_read_or_see_future_rows() {
    let data = export(&[ACTIVE]);
    let mut inv = Inventory::read(&data, ADMITTED_AT - 1);
    let later = Inventory::read(&data, ADMITTED_AT + 1);
    let set = oregon();
    let grant = Grant(Cell::new(true));
    let p = interpreted(&set, &grant);
    let req = record(ADMITTED_AT);
    let book = ledger(vec![]);
    let read = |pin: Form71<'_>| p.linkage(&book, &req, Some(pin));
    assert!(read(inv.pin()).is_ok());
    assert_eq!(read(later.pin()), Err(Fault::Inventory));
    assert!(matches!(
        read(Form71 {
            admission: later.admission,
            ..inv.pin()
        }),
        Err(Fault::Read(_))
    ));
    assert!(matches!(
        read(Form71 {
            gate: &set.gate,
            ..inv.pin()
        }),
        Err(Fault::Read(_))
    ));
    grant.0.set(false);
    assert_eq!(
        read(inv.pin()),
        Err(Fault::Projection(ProjectFault::AccessDenied))
    );
    grant.0.set(true);
    inv.table.rows[0].place.position = "2".into();
    assert_eq!(read(inv.pin()), Err(Fault::Inventory));
    inv.table = CanonicalTable::new(inv.table.rows);
    assert_eq!(read(inv.pin()), Err(Fault::Inventory));
    println!(
        "Rejected future retrieval, wrong member, NARN-only access, revoked principal and both stale and rehashed substitutions"
    );
}

#[test]
fn conflicting_crossing_reports_cannot_be_resolved_by_file_order() {
    let data = export(&[
        ACTIVE,
        ("123456A", "41", "-121.59236", "42.018062", "2", "Re-Open"),
    ]);
    let inv = Inventory::read(&data, ADMITTED_AT - 1);
    let set = oregon();
    let grant = Grant(Cell::new(true));
    let linked = interpreted(&set, &grant)
        .linkage(&ledger(vec![]), &record(ADMITTED_AT), Some(inv.pin()))
        .unwrap();
    let (d, g) = linked.strata().next().unwrap();
    assert_eq!((d.eligible, d.ambiguous, d.uniquely_linked), (1, 1, 0));
    assert!(
        g.observations
            .iter()
            .all(|o| matches!(&o.witness,Witness::Crossing{number,..} if number=="123456A"))
    );
    println!("One crossing, two contradictory filings, zero unambiguous links");
}

#[test]
fn release_local_yards_cannot_corroborate_or_grant_themselves() {
    let (s, _) = fixture(&[READ_SCOPE], false);
    let mut lines = s.lines_rows.rows;
    lines.retain(|r| r.net.as_deref() == Some("Y") || r.arc == 300006);
    let set = NarnSet::with_members(
        (
            s.lines,
            CanonicalTable::new(lines),
            s.receipt.lines.retrieved_at_ms,
        ),
        (s.nodes, s.nodes_rows, s.receipt.nodes.retrieved_at_ms),
        false,
        &[READ_SCOPE],
    );
    let grant = Grant(Cell::new(true));
    let p = interpreted(&set, &grant);
    let book = ledger(vec![]);
    let mut req = record(ADMITTED_AT);
    let linked = p.linkage(&book, &req, None).unwrap();
    let observed = |r: &frr_net::linkage::LinkedRecord| {
        r.strata()
            .filter(|(d, _)| d.object == LinkedObject::Yard)
            .map(|(d, g)| {
                assert!(balanced(d));
                assert_eq!((d.enumerated, d.eligible, d.unmatched), (1, 1, 1));
                let scope = g.scope.as_ref().unwrap();
                assert_eq!(scope.release, set.lines);
                let [one] = g.observations.as_slice() else {
                    panic!("one yard per state expected")
                };
                assert!(one.candidates.is_empty());
                let Witness::Yard {
                    arc,
                    within_twice_mm,
                    length,
                    service_access,
                } = &one.witness
                else {
                    panic!("missing source footprint")
                };
                assert_eq!(*within_twice_mm, 0);
                assert!(length.get() > 0);
                assert!(service_access.is_none());
                (*arc, scope.state.clone().unwrap())
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let sites = observed(&linked);
    assert_eq!(
        sites,
        [
            (300024, "02".to_owned()),
            (328175, "06".to_owned()),
            (722929, "AB".to_owned())
        ]
        .into()
    );
    req.region.0 = "US".into();
    let usa = p.linkage(&book, &req, None).unwrap();
    let mut domestic = sites.clone();
    domestic.remove(&722929);
    assert_eq!(observed(&usa), domestic);
    assert_ne!(
        linked.record().receipt.merkle_root,
        usa.record().receipt.merkle_root
    );
    println!("Three isolated Y witnesses {sites:?}, all unmatched, no service grants");
}

#[test]
fn regional_index_keeps_stations_but_excludes_the_foreign_half_of_a_link() {
    // Only the labels are synthetic. The two original paths meet at
    // 312188. Their private test bundle deliberately has no border anchor.
    let (base, _) = fixture(&[READ_SCOPE], false);
    let mut rows = base.lines_rows.rows;
    rows.retain(|r| matches!(r.arc, 304795 | 315860));
    for r in &mut rows {
        if r.arc == 315860 {
            r.country = "CA".into();
        } else {
            r.net = Some("Y".into());
        }
    }
    let set = NarnSet::with_members(
        (
            super::release("SRC-NA-001", 51),
            CanonicalTable::new(rows),
            super::T0,
        ),
        (super::release("SRC-NA-002", 52), base.nodes_rows, super::T0),
        true,
        &[READ_SCOPE],
    );
    assert_eq!(set.narn.carrier.links.len(), 1);
    let grant = Grant(Cell::new(true));
    let projector = interpreted(&set, &grant);
    let data = export(&[
        ("123456A", "41", "-121.67538", "42.07782", "1", "Re-Open"),
        ("123457B", "41", "-121.70544", "42.11167", "1", "Re-Open"),
    ]);
    let inventory = Inventory::read(&data, ADMITTED_AT - 1);
    let book = ledger(vec![]);
    let mut req = record(ADMITTED_AT);
    let all = projector
        .linkage(&book, &req, Some(inventory.pin()))
        .unwrap();
    req.region.0 = "US".into();
    let us = projector
        .linkage(&book, &req, Some(inventory.pin()))
        .unwrap();
    assert_eq!(all.record().graph, us.record().graph);
    let mut domestic = None;
    for (view, scoped) in [(&all, false), (&us, true)] {
        let mut seen = 0;
        for (counts, group) in view.strata() {
            assert!(balanced(counts));
            for entry in &group.observations {
                seen += 1;
                match &entry.witness {
                    Witness::Crossing { number, .. } if number == "123456A" => {
                        assert_eq!(entry.decision, Decision::Unique);
                        let point = entry.candidates[0].point;
                        assert_eq!(*domestic.get_or_insert(point), point);
                    }
                    Witness::Crossing { number, .. } => {
                        assert_eq!(number, "123457B");
                        assert_eq!(entry.candidates.is_empty(), scoped);
                        assert_eq!(
                            entry.decision,
                            if scoped {
                                Decision::Unmatched
                            } else {
                                Decision::Unique
                            }
                        );
                    }
                    Witness::Yard {
                        within_twice_mm,
                        service_access,
                        ..
                    } => {
                        // Only the continuation over the seam is close
                        // to the yard. The yard cannot support itself.
                        assert_eq!(*within_twice_mm == 0, scoped);
                        assert_eq!(entry.candidates.is_empty(), scoped);
                        assert!(service_access.is_none());
                    }
                }
            }
        }
        assert_eq!(seen, 3);
    }
    eprintln!(
        "Regional linkage kept the US station and dropped the excluded section for both inventory types"
    );
}

#[test]
fn crossing_requires_shared_support_even_with_an_identical_mark() {
    let (s, _) = fixture(&[READ_SCOPE], false);
    let mut lines = s.lines_rows.rows;
    lines.retain(|r| matches!(r.arc, 300006 | 304977));
    let inv = Inventory::read(&export(&[ACTIVE]), ADMITTED_AT - 1);
    let evaluate = |arcs| {
        let set = NarnSet::with_members(
            (
                s.lines.clone(),
                CanonicalTable::new(arcs),
                s.receipt.lines.retrieved_at_ms,
            ),
            (
                s.nodes.clone(),
                s.nodes_rows.clone(),
                s.receipt.nodes.retrieved_at_ms,
            ),
            false,
            &[READ_SCOPE],
        );
        let grant = Grant(Cell::new(true));
        let r = interpreted(&set, &grant)
            .linkage(&ledger(vec![]), &record(ADMITTED_AT), Some(inv.pin()))
            .unwrap();
        let (_, g) = r.strata().next().unwrap();
        let o = &g.observations[0];
        assert_eq!(o.candidates.len(), 2);
        assert!(o.candidates.iter().all(|c| c.distance.get() < 10_000));
        o.decision
    };
    assert_eq!(evaluate(lines.clone()), Decision::Unique);
    let i = lines.iter().position(|r| r.arc == 304977).unwrap();
    let mut unknown = lines.clone();
    unknown[i].owner_candidates.clear();
    unknown[i].trackage_rights.clear();
    assert_eq!(evaluate(unknown), Decision::Ambiguous);
    // Keep the mark and geometry but use disjoint anchor pairs. An
    // overlap of marks is not proof of a shared corridor.
    lines[i].from_node = 312320;
    lines[i].to_node = 312465;
    assert_eq!(evaluate(lines), Decision::Ambiguous);
    println!(
        "Oregon doublet at corridor resolution, missing holder and distinct support both withheld"
    );
}
