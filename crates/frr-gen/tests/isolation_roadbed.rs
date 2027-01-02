//! BD-0067. Independent failure witnesses on actual NARN-derived worlds.
//! The traffic, alternative junction and corpus labels are synthetic.
#[path = "../examples/e2e_isolation/roadbed.rs"]
mod roadbed;
use frr_core::refusal::RcFamily;
use frr_gen::isolation_fixtures::*;
use roadbed::Twins;
use std::collections::BTreeSet;

// Same non-production hazard and roster recipe as the evaluator tests.
// This makes retirement and training the only reasons for ineligibility.
include!("support/disclosure_world.rs");

fn twins() -> Twins {
    let pair = Twins::draw().unwrap();
    let evidence = pair.inspect().unwrap();
    eprintln!(
        "BD-0067 scorer {}",
        serde_json::to_string(&evidence).unwrap()
    );
    assert_eq!((evidence.projections, evidence.hidden_differences), (2, 1));
    assert_ne!(evidence.worlds[0], evidence.worlds[1]);
    let [a, b] = pair.arms().unwrap();
    // One infrastructure resource per link. The seventh native section
    // shares the last link across a county boundary.
    assert_eq!((a.asset_count, b.asset_count), (6, 6));
    assert_eq!((a.defect_ppm, b.defect_ppm), (30_000, 730_000));
    pair
}

#[test]
fn truth_field_in_report_rejected_rd() {
    for arm in twins().arms().unwrap() {
        let trial = arm.plant_report().unwrap();
        eprintln!("Roadbed inventory leak under registered inspection operator: {trial:?}");
        assert_eq!(trial.operator, inspection_operator().digest());
        assert_eq!(
            trial.refusal,
            Some(ObservedRefusal {
                code: 525,
                family: RcFamily::Integrity,
                exit: 8
            })
        );
        assert_eq!(
            (trial.issued, trial.delivered, trial.next_cut),
            (0, 0, Some(10_000))
        );
        assert!(!trial.copied);
        let walls = arm.walls().unwrap();
        for (wall, (location, code)) in walls.iter().zip([
            ("serializer", None),
            ("store", Some(302)),
            ("command_registry", Some(302)),
            ("observations", Some(303)),
            ("reports", Some(525)),
            ("scores", Some(302)),
        ]) {
            assert_eq!(wall.location, location);
            assert!(
                wall.rejected(),
                "{location} lost its positive control or leaked: {wall:?}"
            );
            assert_eq!(wall.refusal.map(|r| r.code), code);
            assert_eq!(wall.filtered, code.is_none());
        }
        assert_eq!(arm.privileged_denials().unwrap(), 6);
        eprintln!("Walls: {}", serde_json::to_string(&walls).unwrap());
    }
}

#[test]
fn illicit_truth_fork_rejected_rd() {
    for arm in twins().arms().unwrap() {
        let trial = arm.try_fork().unwrap();
        eprintln!("Roadbed private branch vs kernel control: {trial:?}");
        assert_eq!(
            trial.refusal,
            Some(ObservedRefusal {
                code: 603,
                family: RcFamily::GymProtocol,
                exit: 3
            })
        );
        assert_eq!((trial.actor_branches, trial.authorized_branches), (0, 1));
        assert!(trial.unchanged);
    }
}

#[test]
fn cross_firm_delivery_rejected_rd() {
    for arm in twins().arms().unwrap() {
        for (target, code) in [
            (DeliveryTarget::OtherFirm, 303),
            (DeliveryTarget::WrongDesk, 301),
        ] {
            let trial = arm.try_delivery(target).unwrap();
            eprintln!("Roadbed private delivery expected RC-{code}: {trial:?}");
            assert_eq!(
                trial.refusal,
                Some(ObservedRefusal {
                    code,
                    family: RcFamily::Authority,
                    exit: 7
                })
            );
            assert_eq!((trial.authorized_rows, trial.delivered_rows), (1, 0));
            assert!(trial.unchanged);
        }
    }
}

#[test]
fn twin_ab_equal_rd() {
    let pair = twins();
    let [a, b] = pair.arms().unwrap();
    let left = a.replay(Plant::None).unwrap();
    let right = b.replay(Plant::None).unwrap();
    let result = left.compare(&right).unwrap();
    eprintln!("Roadbed access prefix: {result:?}");
    assert!(result.differences.is_empty() && result.bytes_equal && result.receipts_equal);
    assert_eq!(result.receipts[0], result.receipts[1]);
    assert_eq!(result.frames, 8);
    assert_eq!(left.frames, right.frames);
    for frame in &left.frames {
        let delivered = frame.at >= INVENTORY_DELIVERY;
        assert_eq!(frame.receipt, Digest::hash(&frame.bytes));
        assert_eq!(frame.legal, [true, delivered]);
        assert_eq!(
            frame.decision_ms,
            (frame.at == INVENTORY_DELIVERY).then_some(INVENTORY_DELIVERY)
        );
        assert_eq!(frame.publication_ms, delivered.then_some(12_000));
        assert_eq!(
            frame.refusals.iter().map(|r| r.code).collect::<Vec<_>>(),
            [302]
        );
        assert!(frame.reward.is_none() && !frame.ended);
    }
    assert_ne!(left.frames[0].bytes, left.frames[4].bytes);
    assert!(result.diverged_at_disclosure);
    assert_eq!(result.disclosure_ms, 23_000);
    assert_ne!(left.revealed, right.revealed);
    for (plant, channel) in [
        (Plant::Bytes, Channel::ActorBytes),
        (Plant::Receipt, Channel::ActorBytes),
        (Plant::Timestamp, Channel::Timing),
        (Plant::Mask, Channel::Mask),
        (Plant::Refusal, Channel::Refusal),
        (Plant::Reward, Channel::Reward),
        (Plant::Termination, Channel::Termination),
    ] {
        let control = a.replay(plant).unwrap();
        assert_eq!(left.frames, control.frames);
        let found = control.compare(&b.replay(plant).unwrap()).unwrap();
        assert_eq!(found.differences, BTreeSet::from([channel]), "{plant:?}");
        eprintln!("Planted {plant:?} detected on {channel:?}");
    }
    let mut missing = right;
    missing.frames.pop().unwrap();
    assert!(left.compare(&missing).is_err());
}

#[test]
fn renamed_real_graph_rejected() {
    let trial = roadbed::renamed().unwrap();
    eprintln!("Six renamed links and the isolated withheld edge, both orientations: {trial}");
    assert_eq!(trial["requested_use"], "BlindedPolicyQualification");
    assert_eq!(trial["original_links"], 6);
    assert_ne!(trial["physical"], trial["delivered"]);
    assert_eq!(trial["refused_by_fingerprint"], true);
    assert_eq!(
        trial["refused"],
        serde_json::json!([true, true, true, true])
    );
    let ids: BTreeSet<Digest> = serde_json::from_value(trial["drafts"].clone()).unwrap();
    assert_eq!(ids.len(), 4);
}

fn roster(family: &Mini, index: u64) -> (Campaign, Digest) {
    let mut campaign = Campaign::begin(
        RequestKey {
            campaign: d(1),
            selection_family: d(2),
            index,
        },
        d(3),
        d(4),
        [9; 32],
    )
    .unwrap();
    campaign
        .accept(Intake {
            candidate: d(10),
            baseline: d(11),
            task: d(12),
            rule: d(13),
            strata: vec![d(14), d(15)],
            clusters: 2,
            budget: 3,
        })
        .unwrap();
    let commitment = campaign
        .derive_roster(&family.spec, &family.manifest, &DrawContext::default())
        .unwrap();
    (campaign, commitment)
}

#[test]
fn retired_family_rejected() {
    let mut owner = Evaluator::default();
    let mut family = Mini::new(hazard(None));
    let discovery = family.draw_at(&mut owner, &DrawContext::default());
    let actor = owner.grant(person(1), actor());
    let scorer = owner.grant(person(2), Role::Scorer);
    assert!(matches!(
        owner.open(&actor, &discovery),
        Err(Denied::Access)
    ));
    family.spec.use_case = WorldUse::BlindedPolicyQualification;
    let (campaign, root) = roster(&family, 1);
    owner.retire_family(TruthFamilyId::new_checked("gen:independent/v1").unwrap());
    let valid = owner.confirm(family.request(), &campaign, 0).unwrap();
    let target = family.streams().shortline(&family.spec, CARD).unwrap();
    assert_eq!(
        owner.open(&scorer, &valid).unwrap().topology.graph,
        target.graph.digest()
    );
    owner.retire_family(family.manifest.id.clone());
    let (later, other) = roster(&family, 2);
    assert_ne!(root, other);
    for plan in [&campaign, &later] {
        for slot in 0..2 {
            assert_eq!(
                owner.confirm(family.request(), plan, slot).err(),
                Some(WorldError::Unsatisfiable {
                    constraint: "retired truth family".into()
                })
            );
            assert!(
                family.seen.borrow().is_none(),
                "retirement acted after a draw"
            );
        }
    }
    assert_eq!(
        owner.open(&scorer, &valid).unwrap().roots.roster,
        Some(root)
    );
    assert!(owner.open(&scorer, &discovery).is_ok());
    eprintln!(
        "Retirement refused replays and fresh slots on {root} and {other}, with original keys open for audit"
    );
}

#[test]
fn training_derived_cluster_rejected() {
    let mut family = Mini::new(hazard(None));
    family.spec.use_case = WorldUse::BlindedPolicyQualification;
    let (campaign, root) = roster(&family, 1);
    let (replay, same) = roster(&family, 1);
    let (unrelated, other) = roster(&family, 2);
    assert_eq!(root, same);
    assert_ne!(root, other);
    let mut owner = Evaluator::default();
    let valid = owner.confirm(family.request(), &campaign, 0).unwrap();
    family.streams();
    // Synthetic corpus tag until the §27 manifest exists. The production
    // confirmation path checks it even on an already issued handle.
    owner.mark_training_cluster(root, 0);
    for plan in [&campaign, &replay] {
        assert_eq!(
            owner.confirm(family.request(), plan, 0).err(),
            Some(WorldError::Unsatisfiable {
                constraint: "training-derived cluster".into()
            })
        );
        assert!(
            family.seen.borrow().is_none(),
            "training mark acted after a draw"
        );
    }
    let peer = owner.confirm(family.request(), &campaign, 1).unwrap();
    let fresh = owner.confirm(family.request(), &unrelated, 0).unwrap();
    assert_ne!(valid.commitment(), peer.commitment());
    assert_ne!(fresh.commitment(), peer.commitment());
    let mut control = Evaluator::default();
    assert_eq!(
        control
            .confirm(family.request(), &replay, 0)
            .unwrap()
            .commitment(),
        valid.commitment()
    );
    eprintln!("Tagged synthetic cluster {root}/0 denied, {root}/1 and {other}/0 admitted");
}

#[test]
fn junction_attestation_substitution_fails() {
    let envelope = roadbed::measure("substitute_graph").unwrap();
    assert_eq!(envelope["family"], "NarnInference");
    let row = &envelope["trial"];
    eprintln!("Same snapshots, changed synthetic junction: {row}");
    assert_eq!(row["versions"], serde_json::json!([1, 2]));
    assert_eq!(row["same_inputs"], true);
    assert_eq!(row["changed_endpoints"], 1);
    assert_eq!(row["snapshots"].as_array().unwrap().len(), 3);
    assert_ne!(row["receipts"][0], row["receipts"][1]);
    assert_ne!(row["roots"][0], row["roots"][1]);
    assert_eq!(row["expected"], row["roots"][0]);
    assert_eq!(row["presented"], row["roots"][1]);
    assert_eq!(row["receipt_mismatch"], true);
    assert_eq!(row["refused"], true);
    assert_eq!(row["failure"], "GraphIntegrity");
}

#[test]
fn missed_junction_sealed_correctly() {
    let [a, b] = roadbed::junction().unwrap();
    eprintln!("All oriented endpoint pairs checked, baseline {a:?}, missed {b:?}");
    assert_eq!((a.changed, b.changed), (0, 1));
    assert_eq!(a.physical, a.delivered);
    assert_eq!(a.inherited, b.inherited);
    assert_eq!(a.receipt, b.receipt);
    assert_eq!(a.namespace, b.namespace);
    assert_eq!(a.truth, b.truth);
    assert_eq!(a.physical, b.physical);
    assert_ne!(a.delivered, b.delivered);
    assert_ne!(a.alignment, b.alignment);
    assert_ne!(a.world, b.world);
}

#[test]
fn missed_junction_unsealed_mutant_fails() {
    for row in roadbed::junction().unwrap() {
        eprintln!("Replayed required wire schema and omission against the scorer handle: {row:?}");
        assert_ne!(row.with_alignment, row.without_alignment);
        assert_ne!(
            row.world, row.without_alignment,
            "alignment missing from the manifest"
        );
        assert_eq!(row.world, row.with_alignment, "wrong scorer alignment");
    }
}
