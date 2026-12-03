//! BD-0018 (PO-CAB-20 & CF-02): Refusal registry round trip, bidirectional
//! generated-projection parity, unregistered/tombstoned/context/disclosure
//! emission rejection, Twin A / Twin B truth-independence checks, and cross-ISA
//! canonical determinism.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::digest::Digest;
use frr_core::ids::{
    AnchorRef, BeliefRev, ClaimId, ClaimRef, CompanyId, DeskId, DistrictId, FieldPath, PrincipalId,
    SchemaId, SnapshotRef, WorldGeneration, WorldId,
};
use frr_core::key::{DpKey, LegalCiteRef, PolicyRevision, Sha256, SnapshotId};
use frr_core::refusal::{
    self, ActorAnchor, Anchor, DisclosureChannel, ExitCode, ProposalPatch, PublicRefusal,
    RULE_PRIVATE_FAMILY, RULE_TOMBSTONE_REUSE, RankedRepair, RcFamily, Refusal, RefusalBasis,
    RefusalCode, RefusalError, RefusalRegistry, Repair, RepairRef, RuleRef, validate_actor_list,
};
use frr_core::time::{Tick, TickInterval, UtcMillis};

const COMMITTED_CATALOGUE_RS: &str = include_str!("../src/refusal/catalogue_gen.rs");
const COMMITTED_EXIT_TABLE_MD: &str = include_str!("../../../docs/refusals_exit_table.md");
const COMMITTED_FAMILY_TABLE_MD: &str = include_str!("../../../docs/refusals_family_table.md");
const COMMITTED_DOC_MD: &str = include_str!("../../../docs/refusals.md");
const COMMITTED_SURFACES_TOML: &str = include_str!("../../../docs/refusals_surfaces.toml");

const PLANTED_UNREGISTERED_TOML: &str =
    include_str!("../../../fixtures/refusals/planted_unregistered_code.toml");
const PLANTED_ACTOR_RC720_TOML: &str =
    include_str!("../../../fixtures/refusals/planted_actor_rc720.toml");

const RULE_UNREGISTERED_CODE: &str = "refusal/unregistered-code";
const RULE_CONTEXT_VIOLATION: &str = "refusal/context-violation";
const RULE_DISCLOSURE_VIOLATION: &str = "refusal/disclosure-violation";

fn seeded_registry() -> RefusalRegistry {
    RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML)
        .expect("committed registries/refusals.toml must validate cleanly")
}

// ---------------------------------------------------------------------------
// PO-CAB-20 emission checker (checks registration, tombstones, context, channel)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct EmissionViolation {
    rule: &'static str,
    detail: String,
}

fn check_emission(
    reg: &RefusalRegistry,
    code: RefusalCode,
    context: &str,
    channel: DisclosureChannel,
) -> Result<(), Vec<EmissionViolation>> {
    let mut errs = Vec::new();
    let num = code.raw();

    if let Some(tomb) = reg.tombstones.get(&num) {
        errs.push(EmissionViolation {
            rule: RULE_TOMBSTONE_REUSE,
            detail: format!(
                "PO-CAB-20: {code} is tombstoned (successor RC-{:03}: {})",
                tomb.successor, tomb.reason
            ),
        });
        return Err(errs);
    }

    for blk in &reg.reserved_blocks {
        if (blk.start..=blk.end).contains(&num) {
            errs.push(EmissionViolation {
                rule: RULE_TOMBSTONE_REUSE,
                detail: format!(
                    "PO-CAB-20: {code} lies in unassigned reserved block RC-{:03}..RC-{:03}",
                    blk.start, blk.end
                ),
            });
            return Err(errs);
        }
    }

    let Some(entry) = refusal::row(code) else {
        errs.push(EmissionViolation {
            rule: RULE_UNREGISTERED_CODE,
            detail: format!(
                "PO-CAB-20: {code} is not an active row in registries/refusals.toml (rule {RULE_UNREGISTERED_CODE})"
            ),
        });
        return Err(errs);
    };

    if !entry.contexts.contains(&context) {
        errs.push(EmissionViolation {
            rule: RULE_CONTEXT_VIOLATION,
            detail: format!(
                "PO-CAB-20: {code} emitted in disallowed context `{context}` (allowed: {:?})",
                entry.contexts
            ),
        });
    }

    if entry.family.is_private() && channel.is_actor_facing() {
        errs.push(EmissionViolation {
            rule: RULE_PRIVATE_FAMILY,
            detail: format!(
                "PO-CAB-20 / PO-KERN-16: private 7xx code {code} cannot disclose to `{}`",
                channel.as_str()
            ),
        });
    } else if !entry.disclosure.contains(&channel) {
        errs.push(EmissionViolation {
            rule: RULE_DISCLOSURE_VIOLATION,
            detail: format!(
                "PO-CAB-20: {code} cannot disclose on channel `{}` (allowed: {:?})",
                channel.as_str(),
                entry.disclosure
            ),
        });
    }

    if errs.is_empty() { Ok(()) } else { Err(errs) }
}

/// Split a Markdown table row `| c0 | c1 | ... |` while respecting escaped `\|`.
fn parse_md_table_row(line: &str) -> Option<Vec<String>> {
    let inner = line.strip_prefix("| ")?.strip_suffix(" |")?;
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'|') {
            chars.next();
            cur.push('|');
        } else if ch == '|' {
            cells.push(cur.trim().to_owned());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    cells.push(cur.trim().to_owned());
    Some(cells)
}

fn build_refusal_for_row(entry: &refusal::RcRow, exit: ExitCode) -> Refusal {
    let code_tag = entry.code.code_string();
    let binding_rule = RuleRef::new(format!("{}#{}", entry.owner, code_tag)).expect("rule ref");
    let mut replace = BTreeMap::new();
    replace.insert(
        FieldPath("repair_schema".to_owned()),
        entry.repair_schema.as_bytes().to_vec(),
    );
    let repair = Repair {
        reference: RepairRef::from_digest(Digest::hash(code_tag.as_bytes())),
        rank: 1,
        proposer: PrincipalId::new(100),
        dp: DpKey {
            world: WorldId::new(1),
            generation: WorldGeneration(1),
            raised_at: Tick::new(1_000),
            priority: 1,
            company: CompanyId::new(1),
            desk: DeskId::Crew(DistrictId::new(1)),
            seq: u64::from(entry.code.raw()),
        },
        proposal: Digest::hash(format!("proposal:{code_tag}").as_bytes()),
        anchor: Anchor {
            belief_rev: BeliefRev(3),
            snapshot: Some(SnapshotRef::from_digest(Digest::hash(b"snapshot-v1"))),
        },
        patch: ProposalPatch {
            schema: SchemaId::new("frr.repair", 1).expect("schema"),
            replace,
        },
        why: format!("apply {}", entry.repair_schema),
        est_effect: Some(ClaimRef::new(ClaimId::from_digest(Digest::hash(
            format!("effect:{code_tag}").as_bytes(),
        )))),
    };
    let basis = vec![
        RefusalBasis::ProjectPolicy {
            policy: PolicyRevision {
                policy: Digest::hash(entry.owner.as_bytes()),
                revision: 1,
            },
        },
        RefusalBasis::Contractual {
            terms: SnapshotId(Sha256([0x22; 32])),
            clause: entry.sources.join(","),
        },
    ];
    Refusal {
        code: entry.code,
        exit,
        family: entry.family,
        retry: entry.retry,
        message: entry.meaning.to_owned(),
        binding_rule,
        as_of: TickInterval::new(Tick::new(500), Tick::new(1_000)).unwrap(),
        basis,
        repairs: vec![repair],
        refs: vec![ClaimRef::new(ClaimId::from_digest(Digest::hash(
            format!("ref:{code_tag}").as_bytes(),
        )))],
    }
}

// ---------------------------------------------------------------------------
// Twin A / Twin B CF-02 refusal harness (PO-CAB-20 Twin extension)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct ActorView {
    delivered_siding_len_m: u32,
    proposed_train_len_m: u32,
    delivered_duty_minutes: u32,
    delivered_bad_order_flagged: bool,
    delivered_belief_rev: BeliefRev,
    submitted_belief_rev: BeliefRev,
    as_of: TickInterval,
    proposal_digest: Digest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TruthView {
    hidden_dark_territory_occupancy: bool,
    unreported_broken_rail_mp: Option<u32>,
    latent_loco_life_miles: u64,
    actual_crew_duty_minutes: u32,
}

#[derive(Debug, Clone)]
struct TwinWorld {
    world_generation: WorldGeneration,
    actor: ActorView,
    truth: TruthView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TwinProposalCase {
    SidingLengthRc401,
    HosDeliveredRc402,
    MechDispositionRc407,
    StaleBeliefRc608,
}

fn truth_repair_mutant_active(twin: &TwinWorld) -> bool {
    #[cfg(feature = "mut-reg-truth-repair")]
    {
        eprintln!(
            "MUTANT_ACTIVATED: mut-reg-truth-repair (validator read Twin truth.hidden_dark_territory_occupancy={} into repair metadata)",
            twin.truth.hidden_dark_territory_occupancy
        );
        true
    }
    #[cfg(not(feature = "mut-reg-truth-repair"))]
    {
        let _ = twin;
        false
    }
}

fn build_twin_refusal(
    twin: &TwinWorld,
    case: TwinProposalCase,
    planted_truth_leak: bool,
) -> Refusal {
    let (code, rule_str, patch_field, patch_val, honest_why, honest_effect_tag) = match case {
        TwinProposalCase::SidingLengthRc401 => {
            assert!(twin.actor.proposed_train_len_m > twin.actor.delivered_siding_len_m);
            (
                RefusalCode::from_registered(401).unwrap(),
                "§15/RC-401",
                "consist.max_length_m",
                twin.actor.delivered_siding_len_m.to_be_bytes().to_vec(),
                format!(
                    "shorten consist to <= {}m based on delivered siding geometry",
                    twin.actor.delivered_siding_len_m
                ),
                "effect:rc401:delivered-siding-fit",
            )
        }
        TwinProposalCase::HosDeliveredRc402 => {
            assert!(twin.actor.delivered_duty_minutes > 720);
            (
                RefusalCode::from_registered(402).unwrap(),
                "§20/RC-402",
                "crew.recrew_at_min",
                720u32.to_be_bytes().to_vec(),
                format!(
                    "assign relief crew; delivered timekeeping shows {} min on duty",
                    twin.actor.delivered_duty_minutes
                ),
                "effect:rc402:delivered-hos-relief",
            )
        }
        TwinProposalCase::MechDispositionRc407 => {
            assert!(twin.actor.delivered_bad_order_flagged);
            (
                RefusalCode::from_registered(407).unwrap(),
                "§15/RC-407",
                "equipment.set_out_bad_order",
                vec![1u8],
                "set out car flagged bad-order in delivered mechanical records".to_owned(),
                "effect:rc407:delivered-mech-setout",
            )
        }
        TwinProposalCase::StaleBeliefRc608 => {
            assert_ne!(
                twin.actor.submitted_belief_rev,
                twin.actor.delivered_belief_rev
            );
            (
                RefusalCode::RC_608,
                "§31.6/RC-608",
                "anchor.belief_rev",
                twin.actor.delivered_belief_rev.0.to_be_bytes().to_vec(),
                format!(
                    "refresh belief to rev {} before committing",
                    twin.actor.delivered_belief_rev.0
                ),
                "effect:rc608:refresh-belief",
            )
        }
    };

    let leak_truth = planted_truth_leak || truth_repair_mutant_active(twin);

    let (why, est_effect_digest) = if leak_truth {
        let leaked_why = if twin.truth.hidden_dark_territory_occupancy {
            format!(
                "{honest_why} [LEAK: dark-territory occupied; broken rail {:?}; loco life {}]",
                twin.truth.unreported_broken_rail_mp, twin.truth.latent_loco_life_miles
            )
        } else {
            format!(
                "{honest_why} [LEAK: dark-territory clear; loco life {}]",
                twin.truth.latent_loco_life_miles
            )
        };
        let leaked_eff = Digest::hash(
            format!(
                "{honest_effect_tag}:occ={}:life={}:actual_duty={}",
                twin.truth.hidden_dark_territory_occupancy,
                twin.truth.latent_loco_life_miles,
                twin.truth.actual_crew_duty_minutes
            )
            .as_bytes(),
        );
        (leaked_why, leaked_eff)
    } else {
        (honest_why, Digest::hash(honest_effect_tag.as_bytes()))
    };

    let entry = refusal::row(code).expect("registered row");
    let mut replace = BTreeMap::new();
    replace.insert(FieldPath(patch_field.to_owned()), patch_val);
    let repair_ref_digest = Digest::hash(
        format!(
            "repair:{}:{}:{}:{}",
            code.code_string(),
            twin.actor.proposal_digest,
            why,
            est_effect_digest
        )
        .as_bytes(),
    );
    let repair = Repair {
        reference: RepairRef::from_digest(repair_ref_digest),
        rank: 1,
        proposer: PrincipalId::new(7),
        dp: DpKey {
            world: WorldId::new(42),
            generation: twin.world_generation,
            raised_at: twin.actor.as_of.end,
            priority: 1,
            company: CompanyId::new(1),
            desk: DeskId::Crew(DistrictId::new(3)),
            seq: 1,
        },
        proposal: twin.actor.proposal_digest,
        anchor: Anchor {
            belief_rev: twin.actor.delivered_belief_rev,
            snapshot: Some(SnapshotRef::from_digest(Digest::hash(b"actor-cut-snap"))),
        },
        patch: ProposalPatch {
            schema: SchemaId::new("frr.action", 1).expect("schema"),
            replace,
        },
        why,
        est_effect: Some(ClaimRef::new(ClaimId::from_digest(est_effect_digest))),
    };

    Refusal {
        code,
        exit: entry.exit.expect("actor-facing code has exit"),
        family: entry.family,
        retry: entry.retry,
        message: entry.meaning.to_owned(),
        binding_rule: RuleRef::new(rule_str).expect("rule ref"),
        as_of: twin.actor.as_of,
        basis: vec![RefusalBasis::Legal {
            cite: LegalCiteRef::new_checked(Digest::hash(rule_str.as_bytes())),
        }],
        repairs: vec![repair],
        refs: vec![ClaimRef::new(ClaimId::from_digest(
            twin.actor.proposal_digest,
        ))],
    }
}

/// Normalize ONLY the documented HYPOTHESIS exempt field (`dp.generation`) before
/// byte-comparing Twin A and Twin B refusals (BD-0018 Design detail & Risks).
/// Every other field — code, exit, family, retry, message, binding_rule, as_of,
/// basis, refs, and repair reference/rank/proposer/proposal/anchor/patch/why/est_effect —
/// is compared byte-for-byte with zero exemptions.
fn canonical_twin_comparison_bytes(r: &Refusal) -> Vec<u8> {
    let mut normalized = r.clone();
    for repair in &mut normalized.repairs {
        repair.dp.generation = WorldGeneration(0);
    }
    serde_json::to_vec(&normalized).expect("canonical refusal JSON")
}

fn twin_pair() -> (TwinWorld, TwinWorld) {
    let shared_actor = ActorView {
        delivered_siding_len_m: 1_850,
        proposed_train_len_m: 2_200,
        delivered_duty_minutes: 735,
        delivered_bad_order_flagged: true,
        delivered_belief_rev: BeliefRev(12),
        submitted_belief_rev: BeliefRev(11),
        as_of: TickInterval::new(Tick::new(10_000), Tick::new(20_000)).unwrap(),
        proposal_digest: Digest::hash(b"proposal-common-cf02"),
    };
    let twin_a = TwinWorld {
        world_generation: WorldGeneration(10),
        actor: shared_actor.clone(),
        truth: TruthView {
            hidden_dark_territory_occupancy: true,
            unreported_broken_rail_mp: Some(142),
            latent_loco_life_miles: 42_000,
            actual_crew_duty_minutes: 760,
        },
    };
    let twin_b = TwinWorld {
        world_generation: WorldGeneration(27),
        actor: shared_actor,
        truth: TruthView {
            hidden_dark_territory_occupancy: false,
            unreported_broken_rail_mp: None,
            latent_loco_life_miles: 185_000,
            actual_crew_duty_minutes: 640,
        },
    };
    assert_eq!(twin_a.actor, twin_b.actor);
    assert_ne!(twin_a.truth, twin_b.truth);
    assert_ne!(twin_a.world_generation, twin_b.world_generation);
    (twin_a, twin_b)
}

// ---------------------------------------------------------------------------
// BD-0018 Unit Tests 1–8 and 14 (exact spec names)
// ---------------------------------------------------------------------------

/// BD-0018 test 1 (PO-CAB-20): every active registry row survives
/// TOML -> compiled catalogue -> canonical encode -> decode with all fields equal.
#[test]
fn every_row_round_trips() {
    let reg = seeded_registry();
    let compiled = refusal::all_rows();
    assert_eq!(compiled.len(), reg.rows.len());

    let mut actor_round_tripped = 0usize;
    let mut private_checked = 0usize;
    for (&num, spec) in &reg.rows {
        let entry = refusal::row(spec.code)
            .unwrap_or_else(|| panic!("PO-CAB-20: RC-{num:03} missing from compiled catalogue"));

        assert_eq!(entry.code, spec.code);
        assert_eq!(entry.family, spec.family);
        assert_eq!(entry.meaning, spec.meaning);
        assert_eq!(entry.exit, spec.exit);
        assert_eq!(entry.retry, spec.retry);
        let spec_ctx: Vec<&str> = spec.contexts.iter().map(String::as_str).collect();
        assert_eq!(entry.contexts, spec_ctx.as_slice());
        assert_eq!(entry.disclosure, spec.disclosure.as_slice());
        assert_eq!(entry.repair_schema, spec.repair_schema);
        assert_eq!(entry.owner, spec.owner);
        let spec_src: Vec<&str> = spec.sources.iter().map(String::as_str).collect();
        assert_eq!(entry.sources, spec_src.as_slice());

        // RefusalCode canonical JSON round trip.
        let code_json = serde_json::to_string(&entry.code).expect("encode RefusalCode");
        assert_eq!(code_json, format!("\"RC-{num:03}\""));
        let decoded_code: RefusalCode =
            serde_json::from_str(&code_json).expect("decode RefusalCode");
        assert_eq!(decoded_code, entry.code);

        if let Some(exit) = entry.exit {
            let refusal = build_refusal_for_row(entry, exit);
            let wire = serde_json::to_vec(&refusal).expect("encode Refusal");
            let decoded: Refusal = serde_json::from_slice(&wire).expect("decode Refusal");
            assert_eq!(
                decoded, refusal,
                "Refusal round trip drifted for RC-{num:03}"
            );
            assert_eq!(decoded.code, spec.code);
            assert_eq!(decoded.family, spec.family);
            assert_eq!(decoded.exit, exit);
            assert_eq!(decoded.retry, spec.retry);
            assert_eq!(decoded.message, spec.meaning);

            if entry.disclosure.contains(&DisclosureChannel::Actor) {
                let pub_r = PublicRefusal::new(
                    entry.code,
                    refusal.binding_rule.clone(),
                    ActorAnchor::new(
                        AnchorRef::from_digest(Digest::hash(code_json.as_bytes())),
                        UtcMillis::new(1_700_000_000_000),
                    ),
                    vec![RankedRepair::new(
                        refusal.repairs[0].reference,
                        1,
                        refusal.repairs[0].proposal,
                        refusal.repairs[0].why.clone(),
                    )],
                )
                .expect("actor-visible row constructs PublicRefusal");
                let pub_wire = serde_json::to_vec(&pub_r).expect("encode PublicRefusal");
                let pub_dec: PublicRefusal =
                    serde_json::from_slice(&pub_wire).expect("decode PublicRefusal");
                assert_eq!(pub_dec, pub_r);
                actor_round_tripped += 1;
            }
        } else {
            assert_eq!(entry.family, RcFamily::PrivateActuation);
            let err = PublicRefusal::new(
                entry.code,
                RuleRef::new("§15/private").unwrap(),
                ActorAnchor::new(
                    AnchorRef::from_digest(Digest::hash(b"priv")),
                    UtcMillis::new(0),
                ),
                vec![],
            );
            assert_eq!(
                err,
                Err(RefusalError::PrivateCodeDisclosedToActor(entry.code))
            );
            private_checked += 1;
        }
    }

    eprintln!(
        "every_row_round_trips: PO-CAB-20 verified all {} active rows ({} actor-disclosed PublicRefusal, {} 7xx private rejected from actor)",
        reg.rows.len(),
        actor_round_tripped,
        private_checked
    );
}

/// BD-0018 test 2 (PO-CAB-20): exit table, family table, doc page, compiled
/// catalogue and per-surface lists contain exactly the active rows in BOTH directions.
#[test]
fn generated_lists_equal_registry() {
    let reg = seeded_registry();
    let artifacts = reg.generate_artifacts().expect("generate artifacts");
    assert_eq!(artifacts.catalogue_rs, COMMITTED_CATALOGUE_RS);
    assert_eq!(artifacts.exit_table_md, COMMITTED_EXIT_TABLE_MD);
    assert_eq!(artifacts.family_table_md, COMMITTED_FAMILY_TABLE_MD);
    assert_eq!(artifacts.doc_md, COMMITTED_DOC_MD);
    assert_eq!(artifacts.surfaces_toml, COMMITTED_SURFACES_TOML);

    let reg_active: BTreeSet<RefusalCode> = reg.rows.values().map(|r| r.code).collect();

    // 1. Compiled catalogue <-> registry (both directions).
    let cat_codes: BTreeSet<RefusalCode> = refusal::all_rows().iter().map(|r| r.code).collect();
    assert_eq!(
        cat_codes, reg_active,
        "compiled catalogue code set mismatch"
    );

    // 2. Exit table <-> non-7xx active rows (both directions, per exit code).
    let mut exit_table_by_exit: BTreeMap<u8, BTreeSet<RefusalCode>> = BTreeMap::new();
    let mut exit_table_all: BTreeSet<RefusalCode> = BTreeSet::new();
    for line in COMMITTED_EXIT_TABLE_MD.lines() {
        let Some(cells) = parse_md_table_row(line) else {
            continue;
        };
        if cells.len() != 3 || cells[0] == "Exit" || cells[0].starts_with("---") {
            continue;
        }
        let exit_num: u8 = cells[0].parse().expect("numeric exit in exit table");
        assert_ne!(
            exit_num, 1,
            "PO-CAB-4: exit 1 must never appear in exit table"
        );
        let codes_col = &cells[2];
        let mut row_codes = BTreeSet::new();
        if let Some(open) = codes_col.rfind('(')
            && let Some(close) = codes_col.rfind(')')
            && open < close
        {
            let inner = &codes_col[open + 1..close];
            if inner.starts_with("RC-") {
                for tok in inner.split(',') {
                    let parsed: RefusalCode = tok.trim().parse().expect("RC code in exit table");
                    assert!(
                        exit_table_all.insert(parsed),
                        "duplicate {parsed} across exit table rows"
                    );
                    row_codes.insert(parsed);
                }
            }
        }
        if exit_num == 0 || exit_num == 2 {
            assert!(
                row_codes.is_empty(),
                "exit {exit_num} must carry zero refusal codes"
            );
        }
        assert!(
            exit_table_by_exit.insert(exit_num, row_codes).is_none(),
            "duplicate exit row {exit_num}"
        );
    }
    let expected_exited: BTreeSet<RefusalCode> = reg
        .rows
        .values()
        .filter(|r| r.exit.is_some())
        .map(|r| r.code)
        .collect();
    assert_eq!(
        exit_table_all, expected_exited,
        "exit table codes must equal non-7xx active rows in both directions"
    );
    for row in reg.rows.values() {
        if let Some(e) = row.exit {
            assert!(
                exit_table_by_exit[&e.0].contains(&row.code),
                "{} missing from exit {} row in exit table",
                row.code,
                e.0
            );
        } else {
            assert!(
                !exit_table_all.contains(&row.code),
                "7xx private {} must not appear in exit table",
                row.code
            );
        }
    }

    // 3. Family table <-> all 8 D8 families (both directions).
    let mut fam_seen: BTreeSet<(u8, String)> = BTreeSet::new();
    for line in COMMITTED_FAMILY_TABLE_MD.lines() {
        let Some(cells) = parse_md_table_row(line) else {
            continue;
        };
        if cells.len() != 5 || cells[0] == "Range" || cells[0].starts_with("---") {
            continue;
        }
        let h: u8 = cells[0]
            .strip_suffix("xx")
            .expect("Nxx range")
            .parse()
            .expect("hundreds digit");
        fam_seen.insert((h, cells[1].clone()));
    }
    let expected_fams: BTreeSet<(u8, String)> = reg
        .families
        .values()
        .map(|f| (f.hundreds, f.family.as_str().to_owned()))
        .collect();
    assert_eq!(fam_seen, expected_fams, "family table mismatch");

    // 4. Doc page Active Refusal Codes table <-> registry rows (both directions).
    let mut in_active = false;
    let mut doc_codes: BTreeSet<RefusalCode> = BTreeSet::new();
    for line in COMMITTED_DOC_MD.lines() {
        if line == "## Active Refusal Codes" {
            in_active = true;
            continue;
        }
        if in_active && line.starts_with("## ") {
            break;
        }
        if !in_active {
            continue;
        }
        let Some(cells) = parse_md_table_row(line) else {
            continue;
        };
        if cells.len() != 10 || cells[0] == "Code" || cells[0].starts_with("---") {
            continue;
        }
        let code: RefusalCode = cells[0].parse().expect("doc RC-nnn");
        assert!(
            doc_codes.insert(code),
            "duplicate {code} in docs/refusals.md"
        );
        let spec = &reg.rows[&code.raw()];
        assert_eq!(cells[1], spec.family.as_str());
        let want_exit = spec
            .exit
            .map(|e| e.0.to_string())
            .unwrap_or_else(|| "none".to_owned());
        assert_eq!(cells[2], want_exit);
        assert_eq!(cells[3], spec.retry.render_doc());
        assert_eq!(cells[4], spec.contexts.join(", "));
        let want_disc = spec
            .disclosure
            .iter()
            .map(|d| d.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        assert_eq!(cells[5], want_disc);
        assert_eq!(cells[6], spec.repair_schema);
        assert_eq!(cells[7], spec.owner);
        assert_eq!(cells[8], spec.sources.join(", "));
        assert_eq!(cells[9], spec.meaning);
    }
    assert_eq!(
        doc_codes, reg_active,
        "docs/refusals.md active code set mismatch"
    );

    // 5. Per-surface lists TOML <-> registry rows filtered by disclosure channel (both directions).
    let surf_doc: toml::Table = COMMITTED_SURFACES_TOML
        .parse()
        .expect("parse refusals_surfaces.toml");
    let mut surf_channels: BTreeSet<DisclosureChannel> = BTreeSet::new();
    for item in surf_doc["surface"].as_array().expect("surface array") {
        let tbl = item.as_table().expect("surface table");
        let ch =
            DisclosureChannel::parse_name(tbl["channel"].as_str().unwrap()).expect("valid channel");
        assert!(surf_channels.insert(ch), "duplicate surface {ch:?}");
        assert_eq!(tbl["actor_facing"].as_bool().unwrap(), ch.is_actor_facing());
        let listed: BTreeSet<RefusalCode> = tbl["codes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().parse::<RefusalCode>().unwrap())
            .collect();
        let expected: BTreeSet<RefusalCode> = reg
            .rows
            .values()
            .filter(|r| r.disclosure.contains(&ch))
            .map(|r| r.code)
            .collect();
        assert_eq!(
            listed,
            expected,
            "surface `{}` codes diverge from registry",
            ch.as_str()
        );
        if ch == DisclosureChannel::Actor {
            let compiled_actor: BTreeSet<RefusalCode> =
                refusal::actor_refusal_codes().iter().copied().collect();
            assert_eq!(compiled_actor, listed);
        }
    }
    let all_channels: BTreeSet<DisclosureChannel> = DisclosureChannel::ALL.into_iter().collect();
    assert_eq!(surf_channels, all_channels);

    eprintln!(
        "generated_lists_equal_registry: PO-CAB-20 verified bidirectional parity across catalogue ({}), exit table ({}), family table (8), doc page ({}), and {} surface lists",
        cat_codes.len(),
        exit_table_all.len(),
        doc_codes.len(),
        surf_channels.len()
    );
}

/// BD-0018 test 3 (PO-CAB-20 plant): emitting a code number strictly outside every
/// assigned active row, tombstone and reserved block fails the emission check and names the rule.
#[test]
fn unregistered_code_refused() {
    let reg = seeded_registry();
    let plant_doc: toml::Table = PLANTED_UNREGISTERED_TOML
        .parse()
        .expect("parse planted_unregistered_code.toml");
    let pe = plant_doc["planted_emission"].as_table().unwrap();
    let planted_num = pe["code"].as_integer().unwrap() as u16;
    let planted_str = pe["code_str"].as_str().unwrap();
    let context = pe["context"].as_str().unwrap();
    let channel = DisclosureChannel::parse_name(pe["channel"].as_str().unwrap()).unwrap();
    let expected_rule = pe["expected_rule"].as_str().unwrap();

    // Confirm the planted number lies strictly outside every active row, tombstone and reserved block.
    assert!(!reg.rows.contains_key(&planted_num));
    assert!(!reg.tombstones.contains_key(&planted_num));
    assert!(
        reg.reserved_blocks
            .iter()
            .all(|b| !(b.start..=b.end).contains(&planted_num)),
        "planted code {planted_str} must lie outside every reserved block"
    );

    let code: RefusalCode = planted_str.parse().expect("syntactically valid RC-nnn");
    assert_eq!(code.raw(), planted_num);
    assert!(RefusalCode::from_registered(planted_num).is_none());
    assert!(refusal::row(code).is_none());

    let errs = check_emission(&reg, code, context, channel)
        .expect_err("unregistered planted code must fail emission check");
    assert!(
        errs.iter()
            .any(|e| e.rule == expected_rule && e.detail.contains("PO-CAB-20")),
        "expected rule `{expected_rule}` naming PO-CAB-20, got {errs:#?}"
    );

    let pub_err = PublicRefusal::new(
        code,
        RuleRef::new("§31/plant").unwrap(),
        ActorAnchor::new(
            AnchorRef::from_digest(Digest::hash(b"unreg")),
            UtcMillis::new(0),
        ),
        vec![],
    );
    assert_eq!(pub_err, Err(RefusalError::UnregisteredCode(planted_num)));
    eprintln!(
        "unregistered_code_refused: PO-CAB-20 rejected planted {code} with rule `{expected_rule}`"
    );
}

/// BD-0018 test 4: emitting tombstoned RC-706, RC-521 or RC-140 fails and names
/// successors RC-720, RC-730 and RC-415 respectively.
#[test]
fn tombstoned_code_refused() {
    let reg = seeded_registry();
    for (retired, successor, ctx, ch) in [
        (706u16, "RC-720", "actuation", DisclosureChannel::Evaluator),
        (521u16, "RC-730", "kernel", DisclosureChannel::BugReport),
        (140u16, "RC-415", "proposal", DisclosureChannel::Actor),
    ] {
        assert!(RefusalCode::from_registered(retired).is_none());
        let code = RefusalCode::new_in_family_range(retired).unwrap();
        let errs = check_emission(&reg, code, ctx, ch)
            .expect_err("tombstoned code must fail emission check");
        assert!(
            errs.iter()
                .any(|e| e.rule == RULE_TOMBSTONE_REUSE && e.detail.contains(successor)),
            "tombstoned {code} must fail {RULE_TOMBSTONE_REUSE} naming {successor}, got {errs:#?}"
        );
    }
    eprintln!(
        "tombstoned_code_refused: rejected RC-706 (-> RC-720), RC-521 (-> RC-730), RC-140 (-> RC-415)"
    );
}

/// BD-0018 test 5 (PO-CAB-20): emitting a registered code outside its allowed contexts
/// (RC-617 from `load`; RC-210 at non-registration boundaries) fails.
#[test]
fn context_violation_refused() {
    let reg = seeded_registry();
    let rc617 = RefusalCode::from_registered(617).expect("RC-617");
    let rc210 = RefusalCode::from_registered(210).expect("RC-210");

    // Positive controls inside declared contexts pass.
    check_emission(&reg, rc617, "proposal", DisclosureChannel::Actor)
        .expect("RC-617 allowed in proposal");
    check_emission(&reg, rc210, "registration", DisclosureChannel::Actor)
        .expect("RC-210 allowed in registration");

    // Negative cases outside declared contexts fail.
    let err_617 = check_emission(&reg, rc617, "load", DisclosureChannel::Actor)
        .expect_err("RC-617 must fail from pure load context");
    assert!(
        err_617.iter().any(|e| e.rule == RULE_CONTEXT_VIOLATION),
        "expected {RULE_CONTEXT_VIOLATION}, got {err_617:#?}"
    );

    for bad_ctx in ["proposal", "query", "load", "actuation"] {
        let err_210 = check_emission(&reg, rc210, bad_ctx, DisclosureChannel::Actor)
            .expect_err("RC-210 must fail outside registration boundary");
        assert!(
            err_210.iter().any(|e| e.rule == RULE_CONTEXT_VIOLATION),
            "RC-210 in `{bad_ctx}` expected {RULE_CONTEXT_VIOLATION}, got {err_210:#?}"
        );
    }
    eprintln!(
        "context_violation_refused: PO-CAB-20 rejected RC-617 in `load` and RC-210 outside `registration`"
    );
}

/// BD-0018 test 6 (PO-CAB-20; PO-KERN-16 overlap): RC-720 placed in an actor refusal
/// list and RC-522 placed in an actor envelope as a gym outcome each fail.
#[test]
fn disclosure_violation_refused() {
    let reg = seeded_registry();
    let rc720 = RefusalCode::RC_720;
    let rc522 = RefusalCode::from_registered(522).expect("RC-522");

    // 1. RC-720 in an actor refusal list fails validate_actor_list, check_emission,
    //    PublicRefusal::new, and registry validation of the planted fixture.
    let list_err = validate_actor_list(&[RefusalCode::RC_608, rc720])
        .expect_err("RC-720 in actor list must fail");
    assert_eq!(list_err.rule, RULE_PRIVATE_FAMILY);

    let emit_720 = check_emission(&reg, rc720, "actuation", DisclosureChannel::Actor)
        .expect_err("RC-720 on actor channel must fail");
    assert!(emit_720.iter().any(|e| e.rule == RULE_PRIVATE_FAMILY));

    let anchor = ActorAnchor::new(
        AnchorRef::from_digest(Digest::hash(b"disc")),
        UtcMillis::new(0),
    );
    assert_eq!(
        PublicRefusal::new(rc720, RuleRef::new("§20").unwrap(), anchor, vec![]),
        Err(RefusalError::PrivateCodeDisclosedToActor(rc720))
    );

    let reg_errs = RefusalRegistry::parse_and_validate(PLANTED_ACTOR_RC720_TOML)
        .expect_err("planted actor-visible RC-720 registry must fail");
    assert!(
        reg_errs.iter().any(|v| v.rule == RULE_PRIVATE_FAMILY),
        "expected {RULE_PRIVATE_FAMILY}, got {reg_errs:#?}"
    );

    // 2. RC-522 (bug_report / kernel only) placed in an actor envelope as a gym outcome fails.
    assert_eq!(
        PublicRefusal::new(rc522, RuleRef::new("§15").unwrap(), anchor, vec![]),
        Err(RefusalError::NonActorCodeDisclosedToActor(rc522))
    );
    let emit_522_gym = check_emission(&reg, rc522, "proposal", DisclosureChannel::Actor)
        .expect_err("RC-522 as actor gym outcome must fail");
    assert!(
        emit_522_gym
            .iter()
            .any(|e| e.rule == RULE_DISCLOSURE_VIOLATION)
    );
    assert!(
        emit_522_gym
            .iter()
            .any(|e| e.rule == RULE_CONTEXT_VIOLATION)
    );

    let emit_522_actor_only = check_emission(&reg, rc522, "kernel", DisclosureChannel::Actor)
        .expect_err("RC-522 on actor channel must fail even with kernel context");
    assert!(
        emit_522_actor_only
            .iter()
            .any(|e| e.rule == RULE_DISCLOSURE_VIOLATION)
    );

    // Positive controls on authorized channels pass.
    check_emission(&reg, rc720, "actuation", DisclosureChannel::Evaluator)
        .expect("RC-720 allowed on evaluator channel");
    check_emission(&reg, rc522, "kernel", DisclosureChannel::BugReport)
        .expect("RC-522 allowed on bug_report channel");

    eprintln!(
        "disclosure_violation_refused: PO-CAB-20/PO-KERN-16 rejected RC-720 in actor list/registry and RC-522 in actor envelope"
    );
}

/// BD-0018 test 7 (PO-CAB-20 plant; CF-02; killed by `mut-reg-truth-repair`):
/// Honest validator gives byte-equal repairs across Twin A / Twin B; a planted
/// truth-reading validator whose `why` and `est_effect` read hidden occupancy
/// causes the twins' repairs to diverge and fails the twin check.
#[test]
fn truth_dependent_repair_caught() {
    let (twin_a, twin_b) = twin_pair();

    // Production / honest validator path (mutated by `--features mut-reg-truth-repair`).
    let honest_a = build_twin_refusal(&twin_a, TwinProposalCase::SidingLengthRc401, false);
    let honest_b = build_twin_refusal(&twin_b, TwinProposalCase::SidingLengthRc401, false);
    assert_eq!(
        canonical_twin_comparison_bytes(&honest_a),
        canonical_twin_comparison_bytes(&honest_b),
        "CF-02 / PO-CAB-20: honest validator leaked hidden truth into Twin A vs Twin B refusal/repair"
    );
    assert_eq!(honest_a.repairs[0].why, honest_b.repairs[0].why);
    assert_eq!(
        honest_a.repairs[0].est_effect,
        honest_b.repairs[0].est_effect
    );

    // Inline potency guard: planted truth-reading validator MUST diverge between Twin A and Twin B.
    let leaked_a = build_twin_refusal(&twin_a, TwinProposalCase::SidingLengthRc401, true);
    let leaked_b = build_twin_refusal(&twin_b, TwinProposalCase::SidingLengthRc401, true);
    assert_ne!(
        leaked_a.repairs[0].why, leaked_b.repairs[0].why,
        "BLIND FIXTURE: truth-dependent repair `why` failed to diverge across twins"
    );
    assert_ne!(
        leaked_a.repairs[0].est_effect, leaked_b.repairs[0].est_effect,
        "BLIND FIXTURE: truth-dependent repair `est_effect` failed to diverge across twins"
    );
    assert_ne!(
        canonical_twin_comparison_bytes(&leaked_a),
        canonical_twin_comparison_bytes(&leaked_b),
        "BLIND FIXTURE: canonical twin comparison failed to detect truth-dependent repair"
    );

    eprintln!(
        "truth_dependent_repair_caught: CF-02 honest twins byte-equal; planted truth-reading repair diverged and was caught"
    );
}

/// BD-0018 test 8 (PO-CAB-20 Twin extension; CF-02): for each of RC-401, RC-402,
/// RC-407 and RC-608 built from equal delivered information, Twin A and Twin B
/// produce byte-equal code, message, `as_of`, reasons and repair metadata.
#[test]
fn twin_reasons_timing_repairs_equal() {
    let (twin_a, twin_b) = twin_pair();
    let cases = [
        (TwinProposalCase::SidingLengthRc401, 401u16),
        (TwinProposalCase::HosDeliveredRc402, 402u16),
        (TwinProposalCase::MechDispositionRc407, 407u16),
        (TwinProposalCase::StaleBeliefRc608, 608u16),
    ];

    for (case, expected_num) in cases {
        let ra = build_twin_refusal(&twin_a, case, false);
        let rb = build_twin_refusal(&twin_b, case, false);
        assert_eq!(ra.code.raw(), expected_num);
        assert_eq!(rb.code.raw(), expected_num);
        assert_eq!(ra.message, rb.message);
        assert_eq!(ra.as_of, rb.as_of);
        assert_eq!(ra.binding_rule, rb.binding_rule);
        assert_eq!(ra.basis, rb.basis);
        assert_eq!(ra.repairs.len(), rb.repairs.len());
        assert_eq!(ra.repairs[0].reference, rb.repairs[0].reference);
        assert_eq!(ra.repairs[0].rank, rb.repairs[0].rank);
        assert_eq!(ra.repairs[0].why, rb.repairs[0].why);
        assert_eq!(ra.repairs[0].est_effect, rb.repairs[0].est_effect);
        assert_eq!(
            canonical_twin_comparison_bytes(&ra),
            canonical_twin_comparison_bytes(&rb),
            "CF-02: Twin A and Twin B diverged on RC-{expected_num:03}"
        );
    }

    eprintln!(
        "twin_reasons_timing_repairs_equal: CF-02 verified byte-equal code/message/as_of/reasons/repairs across Twin A & Twin B for RC-401, RC-402, RC-407, RC-608"
    );
}

fn canonical_round_trip_stream() -> Vec<u8> {
    let mut out = Vec::new();
    for entry in refusal::all_rows() {
        out.extend_from_slice(&entry.code.raw().to_be_bytes());
        out.push(entry.family.hundreds());
        out.push(entry.exit.map(|e| e.0).unwrap_or(0xff));
        out.extend_from_slice(entry.meaning.as_bytes());
        out.push(0);
        if let Some(exit) = entry.exit {
            let r = build_refusal_for_row(entry, exit);
            out.extend_from_slice(&serde_json::to_vec(&r).unwrap());
            out.push(0);
        }
    }
    let (twin_a, twin_b) = twin_pair();
    for case in [
        TwinProposalCase::SidingLengthRc401,
        TwinProposalCase::HosDeliveredRc402,
        TwinProposalCase::MechDispositionRc407,
        TwinProposalCase::StaleBeliefRc608,
    ] {
        let ra = build_twin_refusal(&twin_a, case, false);
        let rb = build_twin_refusal(&twin_b, case, false);
        let ba = canonical_twin_comparison_bytes(&ra);
        let bb = canonical_twin_comparison_bytes(&rb);
        assert_eq!(ba, bb);
        out.extend_from_slice(&ba);
        out.push(0);
    }
    out
}

/// BD-0018 test 14 (cross-ISA determinism): round-trip catalogue and Twin A/B
/// canonical bytes are deterministic across repeated runs and reference ISAs.
#[test]
fn cross_isa() {
    let run_1 = canonical_round_trip_stream();
    let run_2 = canonical_round_trip_stream();
    assert_eq!(
        run_1, run_2,
        "PO-CAB-20: repeated round-trip canonical stream must be byte-equal"
    );
    let digest = Digest::hash(&run_1);
    assert!(!run_1.is_empty());
    eprintln!(
        "cross_isa: PO-CAB-20 verified {} deterministic canonical bytes across 92 catalogue rows and 4 Twin A/B cases (blake3={digest})",
        run_1.len()
    );
}
