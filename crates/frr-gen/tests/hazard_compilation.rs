//! BDX-0046. Only synthetic inputs, public method ids, counts and verdicts
//! may reach diagnostics. The child process receives opaque commitments by
//! pipe, never parameters via argv, environment, files or a public report.
use frr_core::{
    Digest,
    ids::{DeskId, PrincipalId, PrincipalKind, PrincipalRef},
    key::{BinId, CovariateId, TruthFamilyId, VariantId},
};
use frr_gen::{
    generated::{GeneratedWorld, generate_hazard_pair, generate_with_hazard},
    isolation_fixtures::Setup,
    world::*,
};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

#[path = "support/hazard_law.rs"]
mod registered;
use registered::{agreement, compile, cov, fixture, laws, variant};

const MINI: &str = "shortline-mini/v1";
const PARENT: &str = "shortline/v1";
const ALL: &[u16] = &[1, 2, 3];

fn principal(id: u32) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(id),
        kind: PrincipalKind::Heuristic,
        registry_head: Digest::hash(b"frr.isolation.synthetic-firms/v1"),
    }
}

fn build(owner: &mut Evaluator, hazard: &HazardCard) -> Result<GeneratedWorld, WorldError> {
    generate_with_hazard(owner, MINI, 42, hazard)
}

fn check_world(owner: &Evaluator, world: &GeneratedWorld, hazard: &HazardCard) {
    let scorer = owner.grant(principal(3), Role::Scorer);
    let key = owner.open(&scorer, &world.sealed).unwrap();
    assert!(key.generated.is_some());
    let stored = key.hazard.unwrap();
    assert!(stored.compiled_commitment().unwrap() == hazard.compiled_commitment().unwrap());
    assert!(stored.canonical_bytes().unwrap() == hazard.canonical_bytes().unwrap());
    assert!(agreement(stored));
}

#[test]
fn constant_law() {
    let card = fixture();
    assert_eq!(card.compiler(), Some(hazard_compiler_digest()));
    let source = card
        .sources()
        .iter()
        .find(|s| s.kind() == HazardSourceKind::Derailment)
        .unwrap();
    assert!(matches!(source.unit(), ExposureUnit::Distance { unit } if unit == "train-mile"));
    for i in 0..3 {
        for (id, n) in (0..3).zip([3_000_000_000, 1_500_000_000, 6_000_000_000]) {
            let q = source.q(BinId::new_checked(i), variant(id));
            assert!(
                q == Some(FixedPointRate::new(n, 12)),
                "constant law mismatch at case {i}/{id}"
            );
        }
    }
    assert!(agreement(&card));
    assert!(
        card.sources()
            .iter()
            .all(|s| s.q(BinId::new_checked(0), variant(4)).is_none())
    );
    eprintln!(
        "{HAZARD_COMPILER} constant_law: 9 constant cells, all 56 independent comparisons passed"
    );
}

#[test]
fn boundary_law() {
    let card = fixture();
    let source = card
        .sources()
        .iter()
        .find(|s| s.kind() == HazardSourceKind::CrossingExposure)
        .unwrap();
    // Left-closed bins on both axes, last axis varying fastest.
    let xs = [
        (-2000, 0),
        (-501, 0),
        (-500, 1),
        (-499, 1),
        (499, 1),
        (500, 2),
        (501, 2),
        (2000, 2),
    ];
    let ys = [(-3000, 0), (-1, 0), (0, 1), (1, 1), (3000, 1)];
    let mut caught = 0;
    let mut checked = 0;
    for (x, ix) in xs {
        for (y, iy) in ys {
            let expected = BinId::new_checked(ix * 2 + iy);
            let actual = source.bin_for(&[(cov(7), y), (cov(2), x)]).unwrap();
            assert!(
                actual == expected,
                "bin mismatch at boundary case {checked}"
            );
            // Plant the wrong edge convention on both axes independently.
            let shifted = source
                .bin_for(&[(cov(2), (x - 1).max(-2000)), (cov(7), (y - 1).max(-3000))])
                .unwrap();
            if shifted != expected {
                caught += 1;
            }
            checked += 1;
        }
    }
    assert_eq!((checked, caught), (40, 16));
    for tuple in [
        vec![(cov(2), -2001), (cov(7), 0)],
        vec![(cov(2), 0), (cov(7), 3001)],
        vec![(cov(2), 0)],
        vec![(cov(2), 0), (cov(2), 0)],
        vec![(cov(2), 0), (cov(8), 0)],
    ] {
        assert!(source.bin_for(&tuple).is_err());
    }
    assert!(agreement(&card));
    eprintln!(
        "MUTANT_ACTIVATED: upper-edge-off-by-one, rejected at {caught} of {checked} boundary cases, 5 bad tuples refused"
    );
}

fn alter(card: &HazardCard, change: impl FnOnce(&mut serde_json::Value)) -> HazardCard {
    let mut wire = serde_json::to_value(card).unwrap();
    change(&mut wire);
    serde_json::from_value(wire).unwrap()
}

fn denied(card: HazardCard, owner: &mut Evaluator) {
    assert!(card.commitment().is_err());
    assert!(HazardCard::from_bytes(&card.canonical_bytes().unwrap()).is_err());
    assert!(build(owner, &card).is_err());
}

#[test]
fn fail_before_seal() {
    let mut owner = Evaluator::default();
    let card = fixture();
    let mut refused = 0;
    for columns in [&[1, 2][..], &[1, 1, 3], &[0, 1, 2], &[1, 2, 4]] {
        assert!(compile(laws(), 1, 7, columns).is_err());
        refused += 1;
    }
    for case in 0..12 {
        let mut laws = laws();
        match case {
            0 => {
                laws[0].unit = ExposureUnit::Duration {
                    unit: "train-mile".into(),
                }
            }
            1 => {
                laws[1].unit = ExposureUnit::Duration {
                    unit: "second".into(),
                }
            }
            2 => laws[1].terms[0].coefficient = Coef::new(-1),
            3 => laws[0].lambda0 = FixedPointRate::new(u64::MAX, 0),
            4 => laws[1].terms[0].coefficient = Coef::new(4001),
            5 => laws[2].terms[1].domain.representatives = vec![0, 2000],
            6 => {
                laws[1].latent.present.pop();
            }
            7 => {
                laws[2].terms.pop();
            }
            8 => laws[1].exposure = laws[0].exposure,
            9 => laws[0].terms[0].domain.maximum = 100,
            10 => laws[2].terms[0].covariate = cov(7),
            _ => {
                // In-range output, but independent bounds cannot certify
                // the final tick. No acceptance by widening the budget.
                laws[0].lambda0 = FixedPointRate::new(1_000_000_000_000_000_000, 12);
                laws[0].terms[0].coefficient = Coef::new(1);
            }
        }
        assert!(
            compile(laws, 1, 7, ALL).is_err(),
            "false acceptance in case {case}"
        );
        refused += 1;
    }
    for edges in [vec![0, 0], vec![1, -1]] {
        assert!(CovariateBinning::new(vec![(cov(2), edges)], 1).is_err());
        refused += 1;
    }
    // A raw serde value must face the same checks as a fresh compilation.
    denied(
        alter(&card, |c| {
            c["sources"][0]["q"].as_array_mut().unwrap().pop();
        }),
        &mut owner,
    );
    denied(
        alter(&card, |c| {
            c["sources"][0]["q"][0][2]["mantissa"] = 1.into();
        }),
        &mut owner,
    );
    denied(
        alter(&card, |c| {
            c["sources"][0]["law"]["latent"]["present"][1] = false.into();
        }),
        &mut owner,
    );
    assert_eq!(refused, 18);
    let good = build(&mut owner, &card).unwrap();
    check_world(&owner, &good, &card);
    eprintln!(
        "{HAZARD_COMPILER} fail_before_seal: 18 invalid inputs and 3 stored corruptions refused, valid retry passed"
    );
}

#[test]
fn one_family_one_card() {
    let card = fixture();
    let mut ordered = laws();
    ordered[2].terms.reverse();
    ordered.reverse();
    let permuted = compile(ordered, 1, 7, &[3, 1, 2]).unwrap();
    let canonical = card.canonical_bytes().unwrap();
    let commitment = card.compiled_commitment().unwrap();
    assert!(permuted.canonical_bytes().unwrap() == canonical);
    let reopened = HazardCard::from_bytes(&canonical).unwrap();
    assert!(reopened.compiled_commitment().unwrap() == commitment);
    let mut owner = Evaluator::default();
    let mini = build(&mut owner, &card).unwrap();
    check_world(&owner, &mini, &card);
    let full = generate_with_hazard(&mut owner, PARENT, 42, &permuted).unwrap();
    check_world(&owner, &full, &card);
    let mirror = Setup {
        regime: RegimeVersionId::from_digest(Digest::hash(b"synthetic-local/v1")),
        firms: [principal(1), principal(2)],
    }
    .mirror()
    .unwrap();
    let twins = generate_hazard_pair(&mut owner, MINI, 42, &mirror, &card).unwrap();
    assert!(twins[0].sealed.commitment() != twins[1].sealed.commitment());
    for twin in twins {
        check_world(&owner, &twin, &card);
    }
    let disrupted = generate_with_hazard(&mut owner, MINI, 43, &card).unwrap();
    check_world(&owner, &disrupted, &card);

    let mut modified = laws();
    // Coefficient changes while all representatives of this source are
    // zero. The q table is identical. Omitting the law would alias seals.
    modified[3].bins = CovariateBinning::new(vec![(cov(2), vec![])], 1000).unwrap();
    let mut zero = registered::term(0);
    zero.domain.representatives = vec![0];
    modified[3].terms = vec![zero];
    let before = compile(modified.clone(), 1, 7, ALL).unwrap();
    modified[3].terms[0].coefficient = Coef::new(1);
    let after = compile(modified, 1, 7, ALL).unwrap();
    assert!(agreement(&before) && agreement(&after));
    assert!(before.commitment().unwrap() != after.commitment().unwrap());
    let omit_law = |card: &HazardCard| {
        let value = serde_json::to_value(card).unwrap();
        value["sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["q"].clone())
            .collect::<Vec<_>>()
    };
    assert!(omit_law(&before) == omit_law(&after));
    assert!(build(&mut owner, &after).is_err());
    let mut changed = laws();
    changed[1].terms[0].coefficient = Coef::new(600);
    let different = compile(changed, 1, 7, ALL).unwrap();
    assert!(different.commitment().unwrap() != commitment);
    assert!(build(&mut owner, &different).is_err());
    let other_compiler = alter(&card, |c| {
        c["compilation"]["version"] =
            serde_json::to_value(Digest::hash(b"unsupported compiler")).unwrap();
    });
    assert!(canonical != other_compiler.canonical_bytes().unwrap());
    denied(other_compiler, &mut owner);
    let reused = compile(laws(), 2, 7, ALL).unwrap();
    assert!(build(&mut owner, &reused).is_err());
    let fresh = compile(laws(), 2, 8, ALL).unwrap();
    assert!(fresh.commitment().unwrap() != commitment);
    let next = build(&mut owner, &fresh).unwrap();
    assert!(next.sealed.commitment() != mini.sealed.commitment());
    assert!(next.report.table_digests == mini.report.table_digests);
    check_world(&owner, &next, &fresh);
    check_world(&owner, &mini, &card);
    eprintln!(
        "MUTANT_ACTIVATED: intensity-only commitment aliases equal cells, full seal distinguished the two laws"
    );
    eprintln!(
        "{HAZARD_COMPILER} one_family_one_card: six protected opens, new rotation, rejected reused draw"
    );
}

#[test]
fn evaluator_only() {
    let card = fixture();
    let mut owner = Evaluator::default();
    let world = build(&mut owner, &card).unwrap();
    let actor = owner.grant(
        principal(1),
        Role::Actor {
            desk: DeskId::Treasury,
            uses: Vec::new(),
        },
    );
    let kernel = owner.grant(principal(2), Role::Kernel);
    for grant in [&actor, &kernel] {
        assert!(matches!(
            owner.open(grant, &world.sealed),
            Err(Denied::Access)
        ));
    }
    let belief = owner.scoring_actor(&actor, &world.sealed).unwrap();
    let public = serde_json::to_string(&world.report).unwrap();
    let delivered = String::from_utf8(belief.delivered().canonical_bytes().unwrap()).unwrap();
    let bad = alter(&card, |c| {
        c["sources"][0]["q"][0][2]["mantissa"] = 1.into();
    });
    let failure = match build(&mut owner, &bad) {
        Ok(_) => panic!("forged card reached actor"),
        Err(e) => e.to_string(),
    };
    let sensitive = [
        card.compiled_commitment().unwrap().digest().to_string(),
        Digest::hash(&[7]).to_string(),
        "lambda0".into(),
        "theta".into(),
        "mantissa".into(),
        "latent-condition-increment".into(),
        "3000000000".into(),
    ];
    for channel in [&public, &delivered, &failure] {
        assert!(
            !sensitive.iter().any(|needle| channel.contains(needle)),
            "protected channel leaked"
        );
    }
    let legacy: String = include_str!("fixtures/hazard-v1.hex")
        .split_whitespace()
        .collect();
    let encoded = (0..legacy.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&legacy[i..i + 2], 16).unwrap())
        .collect::<Vec<_>>();
    let archived = HazardCard::from_bytes(&encoded).unwrap();
    assert!(archived.canonical_bytes().unwrap() == encoded);
    assert!(archived.compiler().is_none());
    assert!(archived.compiled_commitment().is_err());
    assert!(build(&mut owner, &archived).is_err());
    check_world(&owner, &world, &card);
    eprintln!(
        "{HAZARD_COMPILER} evaluator_only: actor and kernel denied, 3 public channels clean, legacy bytes preserved"
    );
}

#[test]
fn clean_process_repeats_mapping_and_seal() {
    let card = fixture();
    let mut owner = Evaluator::default();
    let world = build(&mut owner, &card).unwrap();
    check_world(&owner, &world, &card);
    let protected = [
        card.compiled_commitment().unwrap().digest(),
        world.sealed.commitment().digest(),
    ];
    const CHILD: &str = "FRR_TEST_HAZARD_REPLAY_CHILD";
    if std::env::var_os(CHILD).is_some() {
        for item in protected {
            let mut expected = [0u8; 32];
            std::io::stdin().read_exact(&mut expected).unwrap();
            assert!(item.as_bytes() == &expected, "protected replay mismatch");
        }
        return;
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "clean_process_repeats_mapping_and_seal",
            "--test-threads=1",
        ])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for item in protected {
            stdin.write_all(item.as_bytes()).unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        output.status.success() && stdout.contains("1 passed; 0 failed") && stderr.is_empty(),
        "fresh process did not confirm exactly one clean replay"
    );
    eprintln!("{HAZARD_COMPILER} 56 cells, 2 fresh seals, protected comparisons passed");
}
