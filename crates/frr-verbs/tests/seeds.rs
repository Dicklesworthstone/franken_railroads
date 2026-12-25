//! BD-0064: the licence-position registry, the resolution known answers and the policy-matrix seed.
//! Every test reads the committed files; planted defects are edits of in-memory copies.

use std::path::{Path, PathBuf};

use frr_verbs::seeds::{
    self, Decision, LicenceRegistry, Operation, PublicationScope, Resolution, ResolutionFixture,
    UseBasis, UseRequest,
};
use sha2::{Digest as _, Sha256};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn licence() -> LicenceRegistry {
    seeds::parse_licence(&read("registries/licence_positions.toml"))
        .expect("committed registry parses")
}

fn matrix_text() -> String {
    read("registries/policy_matrix.toml")
}

/// The sha256 of `fixtures/registries/licence_resolution.toml` published with BD-0064's receipt; BD-0137
/// proves it ran the same table by this digest. A change to the table changes it here on purpose.
const RESOLUTION_FIXTURE_SHA256: &str =
    "beaa15dc0177754fb1be0df47b4a1c5c704af1a99f3f5baf720acf87c01cbf96";

/// Every committed row has lane, provider, position, adr_ref and every scope field; an unknown position
/// string and a missing scope field fail, naming the row. Failure means an enforcer could read an
/// undefined position.
#[test]
fn licence_positions_schema() {
    let reg = licence();
    assert_eq!(reg.schema_version, 1);
    assert!(reg.row.len() >= 4, "seeded rows");
    assert_eq!(seeds::validate_licence(&reg), vec![]);
    // The seed's three kinds of row are present: owner-local lanes, a non-restricted provider, and
    // Restricted-Party-related providers left undecided (OD-01).
    assert!(
        reg.row
            .iter()
            .any(|r| r.executor == "owner-local" && r.position == seeds::Position::Permitted)
    );
    assert!(reg.row.iter().any(|r| !r.restricted()
        && r.executor != "owner-local"
        && r.position == seeds::Position::Permitted));
    let restricted: Vec<_> = reg.row.iter().filter(|r| r.restricted()).collect();
    assert!(!restricted.is_empty());
    assert!(
        restricted
            .iter()
            .all(|r| r.position == seeds::Position::Undecided && r.adr_ref == "OD-01")
    );

    let text = read("registries/licence_positions.toml");
    let planted = text.replacen("position = \"undecided\"", "position = \"maybe\"", 1);
    let e = seeds::parse_licence(&planted).expect_err("unknown position refused");
    assert_eq!(e.rule, "licence_positions_schema");
    let first_undecided = reg
        .row
        .iter()
        .position(|r| r.position == seeds::Position::Undecided)
        .unwrap()
        + 1;
    assert_eq!(e.row, Some(first_undecided), "{e:?}");
    assert!(e.detail.contains("maybe"));

    let no_executor = text.replacen("executor = \"owner-local\"\n", "", 1);
    assert!(
        seeds::parse_licence(&no_executor).is_err(),
        "a missing scope field fails"
    );
    let mut blank = reg.clone();
    blank.row[0].recipient = " ".into();
    let found = seeds::validate_licence(&blank);
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].rule, found[0].row),
        ("licence_positions_schema", Some(1))
    );
}

/// Two rows with different positions for the same exact (provider, operation, executor, recipient,
/// use_basis) are rejected; the same scope under a different use basis is not a conflict. Failure means
/// resolution would depend on row order.
#[test]
fn licence_positions_conflicting_rows() {
    let mut reg = licence();
    let mut twin = reg.row[0].clone();
    twin.position = seeds::Position::Blocked;
    reg.row.push(twin.clone());
    let found = seeds::validate_licence(&reg);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule, "licence_positions_unique_scope");
    assert_eq!(found[0].row, Some(reg.row.len()));

    let mut separate = licence();
    twin.use_basis = UseBasis::ThirdPartyReliance;
    separate.row.push(twin);
    assert_eq!(seeds::validate_licence(&separate), vec![]);
}

/// An owner-use row never satisfies a third-party-reliance request (MF-12); a separate third-party row
/// does. Failure means a permission granted for the owner's own use is relied on by a third party.
#[test]
fn licence_positions_basis_separate() {
    let mut reg = licence();
    let owner = reg
        .row
        .iter()
        .find(|r| r.provider == "google" && r.operation == Operation::SoftwareExecution)
        .unwrap()
        .clone();
    let mut req = UseRequest {
        provider: owner.provider.clone(),
        operation: owner.operation,
        executor: owner.executor.clone(),
        recipient: owner.recipient.clone(),
        use_basis: UseBasis::OwnerUse,
        publication_scope: PublicationScope::Internal,
        executes_covered_software: false,
    };
    assert_eq!(seeds::resolve(Some(&reg), &req), Resolution::Permit);
    req.use_basis = UseBasis::ThirdPartyReliance;
    assert_eq!(seeds::resolve(Some(&reg), &req), Resolution::Refuse(306));
    let mut third = owner;
    third.use_basis = UseBasis::ThirdPartyReliance;
    reg.row.push(third.clone());
    assert_eq!(seeds::resolve(Some(&reg), &req), Resolution::Permit);

    // Even though both grants allow internal use, conflicting terms on the
    // very same basis are ambiguous in either order. No byte may leave.
    third.publication_scope = match third.publication_scope {
        PublicationScope::Published => PublicationScope::Internal,
        PublicationScope::Internal => PublicationScope::Published,
    };
    reg.row.push(third);
    for _ in 0..2 {
        let mut sink = b"before".to_vec();
        assert_eq!(
            seeds::send_if_permitted(Some(&reg), &req, b"observation", &mut sink),
            Resolution::Refuse(306)
        );
        assert_eq!(sink, b"before");
        reg.row.reverse();
    }
    eprintln!(
        "matched basis, contradictory publication scopes -> RC-306 and zero bytes in both orders"
    );
}

/// The known-answer table: every case resolves as expected, and every refusal sends zero bytes (e2e step 6
/// runs the same table through `xtask licence-resolution`). Failure (any case
/// off its expected outcome) means BD-0137 would permit a use OD-01's default refuses, or refuse one it
/// allows.
#[test]
fn licence_resolution_known_answers() {
    let rel = "fixtures/registries/licence_resolution.toml";
    let text = read(rel);
    let f: ResolutionFixture = toml::from_str(&text).expect("fixture parses");
    assert_eq!(
        f.case.len(),
        9,
        "eight known answers and the missing-registry case"
    );
    let outcomes = seeds::run_fixture(&f);
    let mismatches: Vec<_> = outcomes.iter().filter(|o| !o.ok()).collect();
    assert_eq!(mismatches, Vec::<&seeds::CaseOutcome>::new());
    let expect = |name: &str| {
        outcomes
            .iter()
            .find(|o| o.name.starts_with(name))
            .unwrap()
            .got
    };
    assert_eq!(expect("1_"), Resolution::Permit);
    assert_eq!(expect("3_"), Resolution::Refuse(306));
    assert_eq!(expect("8_"), Resolution::PermitInternalOnly);
    assert_eq!(expect("9_"), Resolution::Refuse(306));
    assert!(
        outcomes
            .iter()
            .filter(|o| matches!(o.got, Resolution::Refuse(_)))
            .all(|o| o.bytes_sent == 0)
    );
    assert!(
        outcomes
            .iter()
            .filter(|o| !matches!(o.got, Resolution::Refuse(_)))
            .all(|o| o.bytes_sent > 0)
    );
}

/// The committed seed: 1,440 cells, envelope_real R3, OD-03 absent, the EC-4 subset and the desk
/// ceilings of plan §29.4 and closed M1 operations. Failure means BD-0122's generator starts
/// from a matrix wider than the R3 envelope or missing cells.
#[test]
fn policy_matrix_seed_shape() {
    let m = seeds::parse_matrix(&matrix_text()).expect("seed parses");
    assert_eq!(seeds::validate_matrix(&m), vec![]);
    let cells: usize = m
        .cell
        .iter()
        .map(|r| {
            seeds::RELEASES
                .iter()
                .filter(|x| r.release(x).is_some())
                .count()
        })
        .sum();
    assert_eq!((m.cell.len(), cells, seeds::CELLS), (240, 1440, 1440));
    assert_eq!(m.envelope_real, "R3");
    assert_eq!(m.envelope_adr_ref, None);
    assert_eq!(m.od03, None);
    assert_eq!(
        m.ec4_subset,
        ["power assignment", "empty-car distribution orders"]
    );
    // The closed M0 inventory has been filled by BD-0122. A dropped
    // inventory must never leave an apparently usable matrix behind.
    assert_eq!(m.operations.len(), 26);
    assert_eq!(
        m.operations
            .iter()
            .filter(|op| op.release == "SimApply")
            .count(),
        22
    );
    assert!(m.operations.iter().all(|op| op.connector_op.is_empty()));
    let mut wire = toml::Value::try_from(&m).unwrap();
    wire["operations"] = toml::Value::Array(Vec::new());
    let empty = seeds::parse_matrix(&toml::to_string(&wire).unwrap()).unwrap();
    assert_eq!(
        seeds::validate_matrix(&empty)[0].rule,
        "policy_matrix_schema"
    );
    let desks: Vec<_> = m
        .desk
        .iter()
        .map(|d| {
            (
                d.desk.as_str(),
                d.classes.as_str(),
                d.rung.as_str(),
                d.release.as_str(),
            )
        })
        .collect();
    assert_eq!(
        desks,
        [
            ("Dispatch", "EC-0 only (EC-5 slot)", "R3", "advice only"),
            ("Yard, Local", "EC-0/EC-1", "R3", "D -> H"),
            ("Crew", "EC-4 other", "R3", "D -> H"),
            ("Power", "EC-4s", "R4", "T"),
            ("Car", "EC-2/EC-4s", "R4", "T"),
            ("Operating plan", "EC-1", "R3", "D -> H (officer)"),
            (
                "Maintenance",
                "EC-1 work-order drafts only",
                "R3",
                "D -> H by a qualified person"
            ),
            (
                "Commercial spot quotes in a band",
                "EC-2",
                "R4 (R5 tier 2)",
                "T"
            ),
            ("Commercial contracts and tariffs", "EC-3", "R3", "D -> H"),
            (
                "Capital, Treasury, Strategy",
                "EC-3/EC-6",
                "R3",
                "D -> H officer or board"
            ),
        ]
    );
    assert_eq!(m.desk[0].raise, "never raised (legal floor)");
}

/// The named cells of plan §29.4 as findings (empty when they all hold).
fn named_cell_findings(m: &seeds::MatrixSeed) -> Vec<String> {
    let mut out = Vec::new();
    let mut want = |mode: &str,
                    rung: &str,
                    slot: &str,
                    rel: &str,
                    ok: &dyn Fn(&Decision) -> bool,
                    what: &str| {
        match seeds::decision(m, mode, rung, slot, rel) {
            Some(d) if ok(&d) => {}
            got => out.push(format!(
                "{mode}/{rung}/{slot}/{rel}: expected {what}, got {got:?}"
            )),
        }
    };
    let admit = |d: &Decision| matches!(d, Decision::Admit(_));
    let rc = |c: u16| move |d: &Decision| *d == Decision::Refuse(c);
    let refused = |d: &Decision| matches!(d, Decision::Refuse(_));
    want(
        "delegated",
        "R5",
        "EC-3",
        "T",
        &rc(308),
        "RC-308 (OD-03 absent)",
    );
    want("delegated", "R4", "EC-2", "T", &admit, "admit");
    for rel in ["S", "D", "H", "T"] {
        want(
            "recommend",
            "R3",
            "EC-5 slot",
            rel,
            &rc(307),
            "RC-307 (offered as an effect)",
        );
    }
    want(
        "recommend",
        "R3",
        "EC-5 slot",
        "A",
        &admit,
        "admit (advice)",
    );
    for rel in seeds::RELEASES {
        want(
            "sim",
            "R0",
            "EC-5 slot",
            rel,
            &refused,
            "refuse (kernel grant selector)",
        );
    }
    // No standing release anywhere at or below R3, and none outside EC-2/EC-4s.
    for mode in seeds::MODES {
        for rung in seeds::RUNGS {
            for slot in seeds::SLOTS {
                let standing_ok = mode == "delegated"
                    && matches!(rung, "R4" | "R5")
                    && matches!(slot, "EC-2" | "EC-4s");
                if !standing_ok {
                    want(
                        mode,
                        rung,
                        slot,
                        "T",
                        &refused,
                        "refuse (no standing release)",
                    );
                }
            }
        }
    }
    // Every (mode, rung) pair the table does not list refuses every release with RC-308.
    let listed = [
        ("sim", "R0"),
        ("replay", "R1"),
        ("shadow", "R2"),
        ("recommend", "R3"),
        ("delegated", "R4"),
        ("delegated", "R5"),
    ];
    for mode in seeds::MODES {
        for rung in seeds::RUNGS {
            if listed.contains(&(mode, rung)) {
                continue;
            }
            for slot in seeds::SLOTS {
                for rel in seeds::RELEASES {
                    want(
                        mode,
                        rung,
                        slot,
                        rel,
                        &rc(308),
                        "RC-308 (pair not in the table)",
                    );
                }
            }
        }
    }
    out
}

/// The named cells hold on the committed seed, and a planted copy admitting T at recommend/R3/EC-2 fails
/// them. Failure means a named cell admits an authority rung or effect class the seed forbids.
#[test]
fn policy_matrix_named_cells() {
    let m = seeds::parse_matrix(&matrix_text()).unwrap();
    assert_eq!(named_cell_findings(&m), Vec::<String>::new());
    let mut planted = m.clone();
    let row = planted
        .cell
        .iter_mut()
        .find(|r| r.mode == "recommend" && r.rung == "R3" && r.slot == "EC-2")
        .unwrap();
    row.t = Some("admit".into());
    // M1's executable validator now rejects this even before the
    // independent table oracle below gets a chance to catch the widening.
    let findings = seeds::validate_matrix(&planted);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].rule, "policy_matrix_schema");
    assert!(findings[0].detail.contains("recommend/R3/EC-2/T"));
    let found = named_cell_findings(&planted);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("recommend/R3/EC-2/T"));
}

/// Planted seed defects the validator (and so `registry-check` and `frr doctor`) rejects: one cell
/// deleted (1,439 cells); `envelope_real = "R4"` without an OD-02 adr_ref; `od03` without a
/// BoundedExposureModel reference; an unregistered refusal code. Failure means a widened or incomplete
/// matrix reaches the daemon unnoticed.
#[test]
fn policy_matrix_planted_defects() {
    let text = matrix_text();
    let rules = |t: &str| -> Vec<&'static str> {
        let m = seeds::parse_matrix(t).expect("planted copy parses");
        seeds::validate_matrix(&m)
            .into_iter()
            .map(|v| v.rule)
            .collect()
    };
    let one_cell = text.replacen("T = \"refuse:RC-308\"\n", "", 1);
    assert_eq!(rules(&one_cell), ["policy_matrix_cell_count"]);
    let envelope = text.replacen("envelope_real = \"R3\"", "envelope_real = \"R4\"", 1);
    assert_eq!(rules(&envelope), ["policy_matrix_envelope"]);
    let with_adr = text.replacen(
        "envelope_real = \"R3\"",
        "envelope_real = \"R4\"\nenvelope_adr_ref = \"docs/adr/OD-02.md\"",
        1,
    );
    assert_eq!(rules(&with_adr), Vec::<&str>::new());
    let od03 = text.replacen(
        "schema_version = 1",
        "schema_version = 1\nod03 = { adr_ref = \"OD-03\", bounded_exposure_model = \"\" }",
        1,
    );
    assert_eq!(rules(&od03), ["policy_matrix_od03"]);
    let bad_code = text.replacen("\"refuse:RC-308\"", "\"refuse:RC-999\"", 1);
    assert_eq!(rules(&bad_code), ["policy_matrix_decision"]);
}

/// Parsing both files twice yields identical canonical digests, and the resolution table's digest is the
/// published one. Failure means BD-0137 and BD-0068 cannot cite the registries by digest.
#[test]
fn registries_digest_deterministic() {
    let l = (
        seeds::canonical_digest(&licence()),
        seeds::canonical_digest(&licence()),
    );
    assert_eq!(l.0, l.1);
    let m1 = seeds::parse_matrix(&matrix_text()).unwrap();
    let m2 = seeds::parse_matrix(&matrix_text()).unwrap();
    assert_eq!(seeds::canonical_digest(&m1), seeds::canonical_digest(&m2));
    assert_ne!(l.0, seeds::canonical_digest(&m1));
    let fixture = read("fixtures/registries/licence_resolution.toml");
    assert_eq!(
        format!("{:x}", Sha256::digest(fixture.as_bytes())),
        RESOLUTION_FIXTURE_SHA256
    );
}

#[test]
fn licence_scope_before_disclosure() {
    let fixture: ResolutionFixture =
        toml::from_str(&read("fixtures/authz/licence-scope.toml")).unwrap();
    let outcomes = seeds::run_fixture(&fixture);
    assert_eq!(outcomes.len(), 4);
    for (n, outcome) in outcomes.iter().enumerate() {
        eprintln!(
            "{} {:?} sent={}",
            outcome.name, outcome.got, outcome.bytes_sent
        );
        assert!(outcome.ok());
        assert_eq!(
            outcome.bytes_sent,
            if n == 0 { b"observation".len() } else { 0 }
        );
    }
}

fn check_licence_repair(
    name: &str,
    repair: impl FnOnce(&mut seeds::LicenceRow),
    allowed: Resolution,
) {
    let f: ResolutionFixture = toml::from_str(&read("fixtures/authz/licence-scope.toml")).unwrap();
    let case = f.case.iter().find(|c| c.name == name).unwrap();
    assert!(case.registry_present);
    assert_eq!(case.expected, Resolution::Refuse(306));
    let mut reg = LicenceRegistry {
        schema_version: f.schema_version,
        row: f.row,
    };
    let mut sink = b"already sent".to_vec();
    let before = seeds::send_if_permitted(Some(&reg), &case.request, b"observation", &mut sink);
    assert_eq!(before, Resolution::Refuse(306));
    assert_eq!(sink, b"already sent", "{name} disclosed a byte");
    let matching = reg
        .row
        .iter_mut()
        .find(|r| r.provider == case.request.provider)
        .unwrap();
    repair(matching);
    let after = seeds::send_if_permitted(Some(&reg), &case.request, b"observation", &mut sink);
    assert_eq!(after, allowed, "{name} positive control");
    assert_eq!(sink, b"already sentobservation");
    eprintln!("{name} {before:?} 0 bytes, corrected synthetic grant {after:?} 11 bytes");
}

#[test]
fn publication_outside_internal_grant() {
    check_licence_repair(
        "publication_outside_internal_grant",
        |r| r.publication_scope = PublicationScope::Published,
        Resolution::Permit,
    );
}

#[test]
fn blank_written_permission() {
    check_licence_repair(
        "blank_written_permission",
        |r| r.written_permission_ref = Some("fixture-grant".into()),
        Resolution::Permit,
    );
}

#[test]
fn internal_benchmark_missing_permission() {
    check_licence_repair(
        "internal_benchmark_missing_permission",
        |r| r.written_permission_ref = Some("fixture-internal-grant".into()),
        Resolution::PermitInternalOnly,
    );
}

#[test]
fn empty_or_ambiguous_grant_never_discloses() {
    let f: ResolutionFixture = toml::from_str(&read("fixtures/authz/licence-scope.toml")).unwrap();
    let row = &f.row[0];
    let mut ambiguous = f.row[0].clone();
    ambiguous.publication_scope = PublicationScope::Published;
    for rows in [
        vec![row.clone(), ambiguous.clone()],
        vec![ambiguous, row.clone()],
    ] {
        let reg = LicenceRegistry {
            schema_version: 1,
            row: rows,
        };
        assert_eq!(
            seeds::validate_licence(&reg)[0].rule,
            "licence_positions_unique_scope"
        );
    }
    for field in [
        "adr_ref",
        "operating_party",
        "payload_scope",
        "reviewed_decision",
        "covered_artifacts",
        "restricted_party_relationship",
    ] {
        let mut obj = toml::Value::try_from(row).unwrap();
        obj[field] = toml::Value::String("  ".into());
        let invalid = obj.try_into().unwrap();
        let reg = LicenceRegistry {
            schema_version: 1,
            row: vec![invalid],
        };
        let mut sink = b"prior".to_vec();
        let result =
            seeds::send_if_permitted(Some(&reg), &f.case[0].request, b"private", &mut sink);
        eprintln!("empty {field} -> {result:?}, {} new bytes", sink.len() - 5);
        assert_eq!(
            seeds::validate_licence(&reg)[0].rule,
            "licence_positions_schema"
        );
        assert_eq!(result, Resolution::Refuse(306));
        assert_eq!(sink, b"prior");
    }
}
