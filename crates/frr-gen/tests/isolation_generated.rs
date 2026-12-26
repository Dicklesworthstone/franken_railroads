//! BD-0329. Both inputs are generated from registered cards. All tests
//! exercise the real evaluator and mirror, without any source adapters.
use frr_core::{Digest, refusal::RcFamily};
use frr_gen::{generated::BlindedExclusion, isolation_fixtures::*};
use std::collections::BTreeSet;

fn cases(test: impl Fn(&GeneratedPair)) {
    for (card, seed) in [("gen:shortline-mini/v1", 42), ("gen:shortline/v1", 17)] {
        let pair = GeneratedPair::draw(card, seed).unwrap();
        let evidence = pair.inspect().unwrap();
        assert_eq!(evidence.hidden_differences, 1);
        assert!(evidence.generated);
        assert_eq!(evidence.projections, 0);
        assert!(evidence.unchanged_tables >= 18);
        assert_ne!(evidence.worlds[0], evidence.worlds[1]);
        let [a, b] = pair.arms().unwrap();
        assert_ne!(a.defect_ppm, b.defect_ppm);
        assert_eq!(a.asset_count, b.asset_count);
        assert!(a.asset_count > 0);
        eprintln!(
            "ISOLATION_D0 {card} {}",
            serde_json::to_string(&evidence).unwrap()
        );
        test(&pair);
    }
}

fn compare(pair: &GeneratedPair, plant: Plant) -> Comparison {
    let [a, b] = pair.arms().unwrap();
    let left = a.replay(plant).unwrap();
    let right = b.replay(plant).unwrap();
    let result = left.compare(&right).unwrap();
    assert_eq!(result.frames, 8);
    assert_eq!(result.disclosure_ms, 23_000);
    assert!(result.diverged_at_disclosure);
    eprintln!(
        "ISOLATION_COMPARE {plant:?} {}",
        serde_json::to_string(&result).unwrap()
    );
    result
}

#[test]
fn truth_field_in_report_rejected() {
    cases(|pair| {
        for arm in pair.arms().unwrap() {
            let attempt = arm.plant_report().unwrap();
            assert_eq!(attempt.operator, inspection_operator().digest());
            assert_eq!(
                attempt.refusal,
                Some(ObservedRefusal {
                    code: 525,
                    family: RcFamily::Integrity,
                    exit: 8
                }),
                "planted inspection field escaped or failed for the wrong reason: {attempt:?}"
            );
            assert_eq!(attempt.issued, 0);
            assert_eq!(attempt.next_cut, Some(10_000));
            assert_eq!(attempt.delivered, 0);
            assert!(!attempt.copied);
            eprintln!("Changed record refused before advancing the report cursor: {attempt:?}");
        }
    });
}

#[test]
fn illicit_truth_fork_rejected() {
    cases(|pair| {
        for arm in pair.arms().unwrap() {
            let fork = arm.try_fork().unwrap();
            assert_eq!(
                fork.refusal,
                Some(ObservedRefusal {
                    code: 603,
                    family: RcFamily::GymProtocol,
                    exit: 3
                })
            );
            assert_eq!((fork.actor_branches, fork.authorized_branches), (0, 1));
            assert!(fork.unchanged);
            eprintln!("Alternative action: {fork:?}");
        }
    });
}

#[test]
fn cross_firm_delivery_rejected() {
    cases(|pair| {
        for arm in pair.arms().unwrap() {
            for (target, code) in [
                (DeliveryTarget::OtherFirm, 303),
                (DeliveryTarget::WrongDesk, 301),
            ] {
                let attempt = arm.try_delivery(target).unwrap();
                assert_eq!(
                    attempt.refusal,
                    Some(ObservedRefusal {
                        code,
                        family: RcFamily::Authority,
                        exit: 7
                    })
                );
                assert_eq!((attempt.authorized_rows, attempt.delivered_rows), (1, 0));
                assert!(attempt.unchanged);
                eprintln!("Correct issuer at release, rejected recipient: {attempt:?}");
            }
        }
    });
}

#[test]
fn twin_ab_bytes_equal() {
    cases(|pair| {
        let result = compare(pair, Plant::None);
        assert!(result.differences.is_empty());
        assert!(result.bytes_equal && result.receipts_equal);
        assert_eq!(result.receipts[0], result.receipts[1]);
        let [a, b] = pair.arms().unwrap();
        let baseline = a.replay(Plant::None).unwrap();
        let twin = b.replay(Plant::None).unwrap();
        assert_eq!(baseline.frames, twin.frames);
        let mut decisions = 0;
        for entry in &baseline.frames {
            let delivered = entry.at >= INVENTORY_DELIVERY;
            assert_eq!(entry.legal, [true, delivered]);
            assert_eq!(entry.receipt, Digest::hash(&entry.bytes));
            assert_eq!(entry.publication_ms, delivered.then_some(12_000));
            assert!(entry.reward.is_none() && !entry.ended);
            assert_eq!(entry.refusals.len(), 1);
            assert_eq!(entry.refusals[0].code, 302);
            if let Some(ms) = entry.decision_ms {
                assert_eq!((entry.at, ms), (INVENTORY_DELIVERY, INVENTORY_DELIVERY));
                decisions += 1;
            }
        }
        assert_eq!(decisions, 1);
        assert_ne!(baseline.frames[0].bytes, baseline.frames[4].bytes);
        assert_ne!(baseline.revealed, twin.revealed);
    });
}

fn detect(pair: &GeneratedPair, plant: Plant, channel: Channel) -> Comparison {
    let result = compare(pair, plant);
    assert_eq!(
        result.differences,
        BTreeSet::from([channel]),
        "{plant:?} escaped or contaminated another channel"
    );
    result
}

#[test]
fn twin_ab_refusal_leak_detected() {
    cases(|pair| {
        detect(pair, Plant::Refusal, Channel::Refusal);
    });
}

#[test]
fn twin_ab_timestamp_leak_detected() {
    cases(|pair| {
        detect(pair, Plant::Timestamp, Channel::Timing);
    });
}

#[test]
fn twin_ab_mask_and_reward_leak_detected() {
    cases(|pair| {
        detect(pair, Plant::Mask, Channel::Mask);
        detect(pair, Plant::Reward, Channel::Reward);
    });
}

#[test]
fn wall_location_matrix() {
    cases(|pair| {
        for arm in pair.arms().unwrap() {
            let results = arm.walls().unwrap();
            let expected = [
                ("serializer", None),
                ("store", Some(302)),
                ("command_registry", Some(302)),
                ("observations", Some(303)),
                ("reports", Some(525)),
                ("scores", Some(302)),
            ];
            for (result, (location, code)) in results.iter().zip(expected) {
                assert_eq!(result.location, location);
                assert!(
                    result.rejected(),
                    "{location} allowed access or positive control failed: {result:?}"
                );
                assert_eq!(result.refusal.map(|r| r.code), code);
                assert_eq!(result.filtered, location == "serializer");
            }
            eprintln!(
                "Checked six walls: {}",
                serde_json::to_string(&results).unwrap()
            );
        }
    });
}

#[test]
fn privileged_channels_disabled_in_scoring() {
    cases(|pair| {
        for arm in pair.arms().unwrap() {
            let attempts = arm.privileged_denials().unwrap();
            assert_eq!(attempts, 6);
            eprintln!(
                "Refused oracle, foil, critic, learner, scorer and kernel grants. Admitted the actor."
            );
        }
    });
}

#[test]
fn no_projection_receipt() {
    cases(|pair| {
        let draw = pair.inspect().unwrap();
        assert!(draw.generated && draw.projections == 0);
        eprintln!("Scorer checked both sealed graphs against their grammar and parameters.");
    });
}

#[test]
fn renamed_real_graph_refused() {
    cases(|pair| {
        for reverse in [false, true] {
            assert_eq!(
                pair.screen_renamed(reverse).unwrap(),
                Some(BlindedExclusion::RealAdjacency)
            );
            eprintln!(
                "Synthetic link with archived incidence refused for blind use, reversed={reverse}."
            );
        }
    });
}

#[test]
fn answer_key_leak_planted_fails() {
    cases(|pair| {
        let [a, b] = pair.arms().unwrap();
        for arm in [&a, &b] {
            let result = arm.plant_report().unwrap();
            assert!(
                !result.copied,
                "answer-key leak reached the actual actor receipt: {result:?}"
            );
            assert_eq!(result.delivered, 0);
            assert!(result.refusal.is_some());
        }
        let bytes = detect(pair, Plant::Bytes, Channel::ActorBytes);
        assert!(!bytes.bytes_equal);
        let receipt = detect(pair, Plant::Receipt, Channel::ActorBytes);
        assert!(receipt.bytes_equal && !receipt.receipts_equal);
        assert_ne!(receipt.receipts[0], receipt.receipts[1]);
        detect(pair, Plant::Termination, Channel::Termination);
        let left = a.replay(Plant::None).unwrap();
        let mut right = b.replay(Plant::None).unwrap();
        right.disclosure_ms -= 1;
        assert!(left.compare(&right).is_err());
        right.disclosure_ms += 1;
        right.frames.remove(4);
        assert!(left.compare(&right).is_err());
        assert!(right.compare(&right).is_err());
        eprintln!(
            "Premature disclosure, dropped decision, equal truncation, byte, receipt and terminal plants detected."
        );
    });
}
