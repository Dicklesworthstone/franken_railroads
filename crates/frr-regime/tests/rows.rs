//! BD-0087.1 tests 1–10: §26.3's rows, `operative`, the snapshot binding and canonical bytes.
//!
//! The statuses of Part 1144, Part 1145 and SOR/2026-141 are the plan's (ERR-4, EV-015; §20.3): Part 1145
//! vacated by the 7th Circuit on 2025-07-08 (No. 24-1811), Part 1144 in force with its repeal proposed in
//! EP 788 (Federal Register 2026-01-09), SOR/2026-141 s.2(1) effective 2028-07-01. Where a test needs a
//! date or docket the plan does not give, such as when a version's window opens, it says so. The source
//! bytes are stand-ins: these tests check that a row resolves to a sealed snapshot, not what a page says.

use frr_claim::{TimeBound, ValidWindow};
use frr_core::Digest;
use frr_core::ids::ClaimId;
use frr_core::lane::{LicenceLane, SrcId};
use frr_core::time::{CivilDate, UtcMillis};
use frr_regime::*;
use frr_src::SchemaVersion;
use frr_src::custody::{
    AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
    Snapshot, UpstreamMeta,
};
use frr_store::object::BlobRef;

const LAW_BYTES: &[u8] = b"stand-in for a retrieved eCFR page";
const DOCKET_BYTES: &[u8] = b"stand-in for a retrieved Federal Register notice";
const URL: &str = "https://www.ecfr.gov/current/title-49";

/// Whether a window holds at a date, written out by hand for test 3.
type Holds = Box<dyn Fn(CivilDate) -> bool>;

fn date(year: i32, month: u8, day: u8) -> CivilDate {
    CivilDate::new(year, month, day).unwrap()
}

fn instant(day: CivilDate) -> UtcMillis {
    day.start_of_day().unwrap()
}

fn witness() -> ClaimId {
    ClaimId::from_digest(Digest::hash(b"operative instrument"))
}

/// `[from, ∞)`, open-ended on the operative instrument's witness.
fn from(day: CivilDate) -> ValidWindow {
    ValidWindow::new(
        TimeBound::Exact(instant(day)),
        TimeBound::Unbounded { witness: witness() },
    )
    .unwrap()
}

/// `[from, to)`.
fn between(from: CivilDate, to: CivilDate) -> ValidWindow {
    ValidWindow::new(
        TimeBound::Exact(instant(from)),
        TimeBound::Exact(instant(to)),
    )
    .unwrap()
}

fn window(start: TimeBound, end: TimeBound) -> ValidWindow {
    ValidWindow::new(start, end).unwrap()
}

fn src() -> SrcId {
    SrcId::new("SRC-US-041").unwrap()
}

fn manifest(
    retrieved: CivilDate,
    bytes: &[u8],
    acquisition: AcquisitionDisposition,
) -> AcquisitionManifest {
    AcquisitionManifest {
        source: src(),
        entry_version: 1,
        schema: SchemaVersion {
            source: src(),
            major: 1,
            minor: 0,
        },
        retrieved_at: instant(retrieved),
        retrieval: Retrieval::Automated {
            client: "frr-fetch/0.1".into(),
            http_status: Some(200),
        },
        raw: vec![BlobRef::for_bytes(bytes)],
        upstream: UpstreamMeta::Absent,
        published: None,
        data_period: DataPeriod {
            from: retrieved,
            to: retrieved,
        },
        licence_evidence: LicenceEvidenceRef::IsEvidence,
        lane: LicenceLane::Open,
        acquisition,
    }
}

fn snapshot(bytes: &[u8]) -> Snapshot {
    Snapshot::seal(manifest(
        date(2026, 11, 20),
        bytes,
        AcquisitionDisposition::CompleteUnpinned,
    ))
}

/// The index every test that loads rows starts from: one snapshot of each stand-in page.
fn index() -> SnapshotIndex {
    SnapshotIndex::from_snapshots([&snapshot(LAW_BYTES), &snapshot(DOCKET_BYTES)])
}

fn source(bytes: &[u8]) -> SourceRef {
    SourceRef {
        url: URL.into(),
        retrieved: date(2026, 11, 20),
        digest: Digest::hash(bytes),
    }
}

fn provision(text: &str) -> ProvisionRef {
    ProvisionRef::new(text).unwrap()
}

fn docket(text: &str) -> DocketRef {
    DocketRef::new(text).unwrap()
}

fn law(id: u32, provision_text: &str, status: LawStatus, valid: ValidWindow) -> LawVersion {
    LawVersion {
        id: LawVersionId::new_checked(id),
        jurisdiction: Jurisdiction::Us,
        instrument: LegalInstrumentKind::Rule,
        citation: provision_text.into(),
        provision: provision(provision_text),
        status,
        valid,
        sources: vec![source(LAW_BYTES)],
        verified_on: date(2026, 11, 27),
        text_policy: TextPolicy::PublicDomain,
        limits: vec![],
    }
}

fn action(id: u32, target: LawVersionId, kind: DocketKind, status: DocketStatus) -> DocketAction {
    DocketAction {
        id: DocketActionId::new(id),
        docket: docket("STB EP 788"),
        targets: vec![target],
        kind,
        status,
        date: date(2026, 1, 9),
        sources: vec![source(DOCKET_BYTES)],
        verified_on: date(2026, 11, 27),
    }
}

fn vacated(remand: RemandState) -> LawStatus {
    LawStatus::Vacated {
        court: "7th Cir.".into(),
        date: date(2025, 7, 8),
        cite: "No. 24-1811".into(),
        remand,
    }
}

/// One status of each kind, several with dates on both sides of the test dates.
fn statuses() -> Vec<LawStatus> {
    let by = docket("stand-in staying order");
    vec![
        LawStatus::InForce,
        LawStatus::Interim {
            pending: docket("stand-in interim proceeding"),
        },
        vacated(RemandState::NoRemand),
        vacated(RemandState::Pending {
            docket: docket("stand-in remand docket"),
        }),
        vacated(RemandState::Resolved {
            successor: Some(LawVersionId::new_checked(2)),
        }),
        LawStatus::NotYetEffective {
            effective: date(2026, 3, 1),
        },
        LawStatus::NotYetEffective {
            effective: date(2026, 7, 1),
        },
        LawStatus::Expired {
            date: date(2026, 3, 1),
        },
        LawStatus::Repealed {
            date: date(2026, 7, 1),
            by: docket("stand-in repeal"),
        },
        LawStatus::Stayed {
            by: by.clone(),
            since: date(2026, 3, 1),
            until: None,
        },
        LawStatus::Stayed {
            by,
            since: date(2026, 1, 1),
            until: Some(date(2026, 7, 1)),
        },
    ]
}

/// The §26.3 truth table, written out again on its own: the oracle for test 3.
fn expected(status: &LawStatus, inside: bool, at: CivilDate) -> bool {
    if !inside {
        return false;
    }
    match status {
        LawStatus::InForce | LawStatus::Interim { .. } => true,
        LawStatus::Vacated { .. } => false,
        LawStatus::NotYetEffective { effective } => at >= *effective,
        LawStatus::Expired { date } | LawStatus::Repealed { date, .. } => at < *date,
        LawStatus::Stayed { since, until, .. } => at < *since || (*until).is_some_and(|u| at >= u),
    }
}

#[test]
fn part_1144_operative() {
    // The window's start is a stand-in; the plan only says Part 1144 is in force.
    let part_1144 = law(
        1144,
        "49 CFR Part 1144",
        LawStatus::InForce,
        from(date(2020, 1, 1)),
    );
    let repeal = action(
        788,
        part_1144.id,
        DocketKind::ProposedRepeal,
        DocketStatus::Open {
            comments_close: None,
        },
    );
    let at = date(2026, 11, 27);
    assert!(operative(&part_1144, at));
    let register = load_rows(&index(), [Row::Law(part_1144.clone()), Row::Docket(repeal)]).unwrap();
    assert_eq!(register.actions_on(part_1144.id).count(), 1);
    assert_eq!(register.operative(part_1144.id, at), Some(true));
    eprintln!("Part 1144 in force with EP 788 proposing its repeal: operative on {at:?}");
}

#[test]
fn part_1145_not_operative() {
    // The plan names no remand docket, so this one is a stand-in; the window's start is too.
    for remand in [
        RemandState::Pending {
            docket: docket("stand-in remand docket"),
        },
        RemandState::NoRemand,
        RemandState::Resolved { successor: None },
    ] {
        let part_1145 = law(
            1145,
            "49 CFR Part 1145",
            vacated(remand.clone()),
            from(date(2024, 1, 1)),
        );
        for at in [date(2025, 7, 7), date(2025, 7, 8), date(2026, 11, 27)] {
            assert!(!operative(&part_1145, at), "{remand:?} on {at:?}");
        }
        eprintln!("Part 1145 vacated, remand {remand:?}: not operative");
    }
}

/// Test 3, over every status above, eight windows, seven dates and each of the 16 sets of four docket
/// actions. `operative` matches the truth table, and a register holding the actions agrees with it.
#[test]
fn docket_never_changes_operative() {
    let d = date;
    let windows: Vec<(&str, ValidWindow, Holds)> = vec![
        (
            "[2026-01-01, inf)",
            from(d(2026, 1, 1)),
            Box::new(move |at| at >= d(2026, 1, 1)),
        ),
        (
            "[2026-01-01, 2026-07-01)",
            between(d(2026, 1, 1), d(2026, 7, 1)),
            Box::new(move |at| d(2026, 1, 1) <= at && at < d(2026, 7, 1)),
        ),
        (
            "(-inf, 2027-01-01)",
            window(
                TimeBound::Unbounded { witness: witness() },
                TimeBound::Exact(instant(d(2027, 1, 1))),
            ),
            Box::new(move |at| at < d(2027, 1, 1)),
        ),
        (
            "start not before 2026-01-01",
            window(
                TimeBound::NotBefore(instant(d(2026, 1, 1))),
                TimeBound::Unbounded { witness: witness() },
            ),
            Box::new(|_| false),
        ),
        (
            "end not after 2027-01-01",
            window(
                TimeBound::Exact(instant(d(2026, 1, 1))),
                TimeBound::NotAfter(instant(d(2027, 1, 1))),
            ),
            Box::new(|_| false),
        ),
        (
            "start between 2025-12-31 and 2026-03-01",
            window(
                TimeBound::Between {
                    not_before: instant(d(2025, 12, 31)),
                    not_after: instant(d(2026, 3, 1)),
                },
                TimeBound::Unbounded { witness: witness() },
            ),
            Box::new(move |at| at >= d(2026, 3, 1)),
        ),
        (
            "end between 2026-07-01 and 2027-01-01",
            window(
                TimeBound::Exact(instant(d(2026, 1, 1))),
                TimeBound::Between {
                    not_before: instant(d(2026, 7, 1)),
                    not_after: instant(d(2027, 1, 1)),
                },
            ),
            Box::new(move |at| d(2026, 1, 1) <= at && at < d(2026, 7, 1)),
        ),
        (
            "open start",
            window(TimeBound::Open, TimeBound::Unbounded { witness: witness() }),
            Box::new(|_| false),
        ),
    ];
    let ats = [
        d(2025, 12, 31),
        d(2026, 1, 1),
        d(2026, 2, 28),
        d(2026, 3, 1),
        d(2026, 6, 30),
        d(2026, 7, 1),
        d(2027, 1, 1),
    ];
    let id = LawVersionId::new_checked(1);
    let open = DocketStatus::Open {
        comments_close: Some(d(2026, 3, 9)),
    };
    let actions = [
        action(1, id, DocketKind::ProposedRepeal, open.clone()),
        action(2, id, DocketKind::ProposedRule, DocketStatus::UnderReview),
        action(
            3,
            id,
            DocketKind::CourtReview,
            DocketStatus::Decided {
                date: d(2026, 2, 1),
                outcome: "petition denied".into(),
            },
        ),
        action(4, id, DocketKind::FinalRule, DocketStatus::Withdrawn),
    ];
    let index = index();
    let mut cases = 0;
    let mut operative_cases = 0;
    for status in statuses() {
        for (name, valid, inside) in &windows {
            let row = law(1, "49 CFR Part 9999", status.clone(), *valid);
            for at in ats {
                let want = expected(&status, inside(at), at);
                assert_eq!(operative(&row, at), want, "{status:?} in {name} on {at:?}");
                for mask in 0..16_u8 {
                    let docket_rows = actions
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| mask & (1 << i) != 0)
                        .map(|(_, a)| Row::Docket(a.clone()));
                    let rows = std::iter::once(Row::Law(row.clone())).chain(docket_rows);
                    let register = load_rows(&index, rows).unwrap();
                    assert_eq!(
                        register.operative(id, at),
                        Some(want),
                        "{status:?} in {name} on {at:?} with docket set {mask:04b}"
                    );
                    cases += 1;
                    operative_cases += usize::from(want);
                }
            }
        }
    }
    assert!(cases >= 1_000, "{cases}");
    assert!(operative_cases > 0 && operative_cases < cases);
    eprintln!(
        "{cases} cases ({operative_cases} operative): docket actions never changed operation"
    );
}

#[test]
fn stay_is_successor() {
    let (d0, d1, d2) = (date(2026, 1, 1), date(2026, 3, 1), date(2026, 5, 1));
    let p = "49 CFR Part 1144";
    let before = law(1, p, LawStatus::InForce, between(d0, d1));
    let stayed = law(
        2,
        p,
        LawStatus::Stayed {
            by: docket("stand-in staying order"),
            since: d1,
            until: Some(d2),
        },
        between(d1, d2),
    );
    let lifted = law(3, p, LawStatus::InForce, from(d2));
    let register = load_rows(&index(), [before, stayed, lifted].map(Row::Law)).unwrap();
    let ids: Vec<u32> = register.laws().map(|v| v.id.get()).collect();
    assert_eq!(ids, [1, 2, 3], "every version is kept");
    let on = |at: CivilDate| register.laws().any(|v| operative(v, at));
    for (at, want) in [
        (date(2026, 2, 28), true),
        (d1, false),
        (date(2026, 4, 30), false),
        (d2, true),
        (date(2026, 11, 27), true),
    ] {
        assert_eq!(on(at), want, "{at:?}");
    }
    eprintln!("stayed on [{d1:?}, {d2:?}), operative before and after; versions kept: {ids:?}");
}

#[test]
fn not_yet_effective() {
    let mut sor = law(
        1,
        "SOR/2026-141 s.2(1)",
        LawStatus::NotYetEffective {
            effective: date(2028, 7, 1),
        },
        // A stand-in start; the plan gives only the effective date.
        from(date(2026, 1, 1)),
    );
    sor.jurisdiction = Jurisdiction::Ca;
    sor.citation = "SOR/2026-141".into();
    assert!(!operative(&sor, date(2028, 6, 30)));
    assert!(operative(&sor, date(2028, 7, 1)));
    eprintln!("SOR/2026-141: not operative on 2028-06-30, operative on 2028-07-01");
}

#[test]
fn expired_and_repealed_boundaries() {
    let end = date(2027, 1, 1);
    for status in [
        LawStatus::Expired { date: end },
        LawStatus::Repealed {
            date: end,
            by: docket("stand-in repeal"),
        },
    ] {
        let row = law(
            1,
            "49 CFR Part 9999",
            status.clone(),
            from(date(2026, 1, 1)),
        );
        assert!(operative(&row, date(2026, 12, 31)), "{status:?}");
        assert!(!operative(&row, end), "{status:?}");
        eprintln!("{status:?}: operative on 2026-12-31, not on 2027-01-01");
    }
}

#[test]
fn outside_valid_window() {
    let start = TimeBound::Exact(instant(date(2020, 1, 1)));
    let end = TimeBound::Exact(instant(date(2026, 7, 1)));
    let row = law(
        1,
        "49 CFR Part 9999",
        LawStatus::InForce,
        window(start, end),
    );
    assert!(operative(&row, date(2026, 6, 30)));
    assert!(!operative(&row, date(2026, 7, 1)));
    assert!(!operative(&row, date(2019, 12, 31)));
    // An end known only to come no later than a date, a start known only to come no earlier, and an
    // open start: none certainly contains the date, so the law is not operative there.
    for valid in [
        window(start, TimeBound::NotAfter(instant(date(2027, 1, 1)))),
        window(
            TimeBound::NotBefore(instant(date(2020, 1, 1))),
            TimeBound::Unbounded { witness: witness() },
        ),
        window(TimeBound::Open, end),
    ] {
        let row = law(1, "49 CFR Part 9999", LawStatus::InForce, valid);
        assert!(!operative(&row, date(2026, 6, 30)), "{valid:?}");
    }
    eprintln!(
        "in force, window ends 2026-07-01: operative on 2026-06-30, not on 2026-07-01 or 2019-12-31"
    );
}

#[test]
fn unresolved_snapshot_refused() {
    let index = index();
    let mut stray = law(
        7,
        "49 CFR Part 1144",
        LawStatus::InForce,
        from(date(2020, 1, 1)),
    );
    let missing = Digest::hash(b"bytes no snapshot holds");
    stray.sources.push(SourceRef {
        url: URL.into(),
        retrieved: date(2026, 11, 20),
        digest: missing,
    });
    let error = load_rows(&index, [Row::Law(stray.clone())]).unwrap_err();
    let row = RowId::Law(stray.id);
    assert_eq!(
        error,
        RowLoadError::UnresolvedSource {
            row,
            digest: missing
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("LawVersionId(7)") && message.contains(&missing.to_string()),
        "{message}"
    );
    eprintln!("refused: {message}");

    // What a failed acquisition brought back is not a source.
    const ERROR_PAGE: &[u8] = b"stand-in for a 503 page";
    let failed = Snapshot::seal(manifest(
        date(2026, 11, 20),
        ERROR_PAGE,
        AcquisitionDisposition::Failed {
            reason: "HTTP 503".into(),
        },
    ));
    let with_failed = SnapshotIndex::from_snapshots([&snapshot(LAW_BYTES), &failed]);
    let mut cites_failed = law(
        8,
        "49 CFR Part 1145",
        LawStatus::InForce,
        from(date(2020, 1, 1)),
    );
    cites_failed.sources = vec![source(ERROR_PAGE)];
    assert_eq!(
        load_rows(&with_failed, [Row::Law(cites_failed.clone())]),
        Err(RowLoadError::UnresolvedSource {
            row: RowId::Law(cites_failed.id),
            digest: Digest::hash(ERROR_PAGE),
        })
    );

    // A row that cites nothing, and two rows with one id.
    let mut bare = law(
        9,
        "49 CFR Part 1146",
        LawStatus::InForce,
        from(date(2020, 1, 1)),
    );
    bare.sources.clear();
    assert_eq!(
        load_rows(&index, [Row::Law(bare)]),
        Err(RowLoadError::NoSource {
            row: RowId::Law(LawVersionId::new_checked(9))
        })
    );
    let twice = law(
        10,
        "49 CFR Part 1147",
        LawStatus::InForce,
        from(date(2020, 1, 1)),
    );
    assert_eq!(
        load_rows(&index, [Row::Law(twice.clone()), Row::Law(twice)]),
        Err(RowLoadError::Duplicate {
            row: RowId::Law(LawVersionId::new_checked(10))
        })
    );

    // A resolved row is bound to every snapshot holding its bytes: here two retrievals of the same page.
    let again = Snapshot::seal(manifest(
        date(2026, 11, 21),
        LAW_BYTES,
        AcquisitionDisposition::CompleteUnpinned,
    ));
    let first = snapshot(LAW_BYTES);
    let both = SnapshotIndex::from_snapshots([&first, &again]);
    let ok = law(
        11,
        "49 CFR Part 1148",
        LawStatus::InForce,
        from(date(2020, 1, 1)),
    );
    let register = load_rows(&both, [Row::Law(ok.clone())]).unwrap();
    let mut held = vec![first.id(), again.id()];
    held.sort_unstable();
    assert_ne!(held[0], held[1]);
    assert_eq!(register.snapshots(RowId::Law(ok.id)), held.as_slice());
    eprintln!("a row citing bytes held by two snapshots is bound to both");
}

#[test]
fn limits_field_present() {
    let mut row = law(
        1144,
        "49 CFR Part 1144",
        LawStatus::InForce,
        from(date(2020, 1, 1)),
    );
    let value = serde_json::to_value(&row).unwrap();
    assert_eq!(value["limits"], serde_json::json!([]));
    let mut without = value.clone();
    without.as_object_mut().unwrap().remove("limits");
    let error = serde_json::from_value::<LawVersion>(without)
        .unwrap_err()
        .to_string();
    assert!(error.contains("missing field `limits`"), "{error}");
    assert_eq!(serde_json::from_value::<LawVersion>(value).unwrap(), row);

    row.limits = vec![
        LimitBasis::ProjectExclusion {
            basis: PremiseRef::new("ID-51").unwrap(),
        },
        LimitBasis::ProhibitedInContext {
            context: PremiseRef::new("stand-in context").unwrap(),
        },
        LimitBasis::QualifiedPersonResponsibility,
    ];
    let text = serde_json::to_string(&row).unwrap();
    assert_eq!(serde_json::from_str::<LawVersion>(&text).unwrap(), row);

    // The other row type, a field that isn't one, and a blank reference.
    let repeal = action(
        788,
        row.id,
        DocketKind::ProposedRepeal,
        DocketStatus::Open {
            comments_close: None,
        },
    );
    let text = serde_json::to_string(&repeal).unwrap();
    assert_eq!(serde_json::from_str::<DocketAction>(&text).unwrap(), repeal);
    let mut extra = serde_json::to_value(&row).unwrap();
    extra["note"] = serde_json::json!("not a field");
    assert!(serde_json::from_value::<LawVersion>(extra).is_err());
    let mut blank = serde_json::to_value(&row).unwrap();
    blank["provision"] = serde_json::json!(" ");
    assert!(serde_json::from_value::<LawVersion>(blank).is_err());
    assert_eq!(ProvisionRef::new(""), Err(RefError("ProvisionRef")));
    eprintln!("limits: present when empty, refused when left out; rows round-trip; {text}");
}

fn text(s: &str) -> Vec<u8> {
    [&(s.len() as u64).to_be_bytes()[..], s.as_bytes()].concat()
}

fn ymd(year: i32, month: u8, day: u8) -> Vec<u8> {
    [&year.to_be_bytes()[..], &[month, day]].concat()
}

/// The bytes are written out by hand, so a field moved, a width changed or a native-endian write shows,
/// and the digest is BLAKE3 of exactly these bytes on every target.
#[test]
fn canonical_encoding_deterministic() {
    assert_eq!(instant(date(2026, 1, 1)).get(), 1_767_225_600_000);
    let mut row = law(
        1144,
        "49 CFR 1144.2",
        LawStatus::InForce,
        from(date(2026, 1, 1)),
    );
    row.citation = "49 CFR Part 1144".into();
    row.limits = vec![LimitBasis::ProjectExclusion {
        basis: PremiseRef::new("ID-51").unwrap(),
    }];
    let source = [
        &1_u64.to_be_bytes()[..],
        &text(URL),
        &ymd(2026, 11, 20),
        Digest::hash(LAW_BYTES).as_bytes(),
    ]
    .concat();
    let expected = [
        &b"frr.regime.law_version.v1\0"[..],
        &1144_u32.to_be_bytes(),
        &[0, 1], // Us, Rule
        &text("49 CFR Part 1144"),
        &text("49 CFR 1144.2"),
        &[0], // InForce
        &[0], // start: Exact
        &1_767_225_600_000_i64.to_be_bytes(),
        &[5], // end: Unbounded
        &witness().to_bytes(),
        &source,
        &ymd(2026, 11, 27),
        &[0], // PublicDomain
        &1_u64.to_be_bytes(),
        &[5], // ProjectExclusion
        &text("ID-51"),
    ]
    .concat();
    assert_eq!(row.canonical_bytes(), expected);
    assert_eq!(row.canonical_bytes(), row.clone().canonical_bytes());
    assert_eq!(row.digest(), Digest::hash(&expected));

    let repeal = action(
        788,
        row.id,
        DocketKind::ProposedRepeal,
        DocketStatus::Open {
            comments_close: None,
        },
    );
    let docket_source = [
        &1_u64.to_be_bytes()[..],
        &text(URL),
        &ymd(2026, 11, 20),
        Digest::hash(DOCKET_BYTES).as_bytes(),
    ]
    .concat();
    let expected_action = [
        &b"frr.regime.docket_action.v1\0"[..],
        &788_u32.to_be_bytes(),
        &text("STB EP 788"),
        &1_u64.to_be_bytes(),
        &1144_u32.to_be_bytes(),
        &[1],    // ProposedRepeal
        &[0, 0], // Open, no comment deadline
        &ymd(2026, 1, 9),
        &docket_source,
        &ymd(2026, 11, 27),
    ]
    .concat();
    assert_eq!(repeal.canonical_bytes(), expected_action);
    assert_eq!(repeal.digest(), Digest::hash(&expected_action));

    // Every status above encodes differently, and so does dropping the limit.
    let mut seen = std::collections::BTreeSet::new();
    for status in statuses() {
        let mut other = row.clone();
        other.status = status.clone();
        assert!(seen.insert(other.canonical_bytes()), "{status:?}");
    }
    let mut no_limits = row.clone();
    no_limits.limits.clear();
    assert_ne!(no_limits.digest(), row.digest());
    eprintln!(
        "law version {} bytes, digest {}; docket action {} bytes, digest {}",
        expected.len(),
        row.digest(),
        expected_action.len(),
        repeal.digest()
    );
}

#[test]
fn premise_survives_signoff() {
    use frr_core::key::{RoleRef, SignoffRequirement};
    let premise = PremiseRef::new("ID-51").unwrap();
    let required = SignoffRequirement {
        role: RoleRef(frr_core::Digest::hash(b"reviewer")),
        basis: premise.clone(),
    };
    let wire = serde_json::to_value(&required).unwrap();
    eprintln!("Rule Book to sign-off {wire}");
    assert_eq!(wire["basis"], "ID-51");
    assert_eq!(
        serde_json::from_value::<SignoffRequirement>(wire).unwrap(),
        required
    );
    let back: frr_core::key::PremiseRef = premise;
    assert_eq!(String::from(back), "ID-51");
    for text in ["", " ID-51", "ID-51 "] {
        assert_eq!(PremiseRef::new(text), Err(RefError("PremiseRef")));
        assert!(serde_json::from_value::<PremiseRef>(text.into()).is_err());
    }
}
