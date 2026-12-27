//! BD-0082.1 §14.4. Synthetic discovery seeds only. Keep the realized
//! parameters and variant commitments out of failure diagnostics.
use frr_core::{
    Digest,
    ids::{DeskId, PrincipalId, PrincipalKind, PrincipalRef},
    key::VariantId,
};
use frr_gen::{
    generated::{GeneratedWorld, generate_with_hazard, generate_world},
    world::{Denied, Evaluator, HazardCard, Role},
};
use std::collections::BTreeSet;

const PARENT: &str = "gen:shortline/v1";

fn principal(id: u32) -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(id),
        kind: PrincipalKind::Heuristic,
        registry_head: Digest::hash(b"Shortline hypothesis test"),
    }
}

fn law<'a>(owner: &'a Evaluator, world: &GeneratedWorld) -> &'a HazardCard {
    owner
        .open(&owner.grant(principal(2), Role::Scorer), &world.sealed)
        .unwrap()
        .hazard
        .unwrap()
}

#[test]
fn hazard_card_sealed() {
    let mut owner = Evaluator::default();
    owner.seal_shortline(1, [31; 32]).unwrap();
    // A replacement is refused before any candidate or world exists.
    assert!(owner.seal_shortline(1, [32; 32]).is_err());
    let full = generate_world(&mut owner, PARENT, 42).unwrap();
    let mini = generate_world(&mut owner, "shortline-mini/v1", 42).unwrap();
    let next = generate_world(&mut owner, PARENT, 43).unwrap();
    let hazard = law(&owner, &full);
    let seal = hazard.compiled_commitment().unwrap();
    assert!(law(&owner, &mini).compiled_commitment().unwrap() == seal);
    assert!(law(&owner, &next).compiled_commitment().unwrap() == seal);
    assert_eq!(hazard.sources().len(), 5);
    let variants = hazard.variants();
    assert!(variants.iter().map(|v| v.variant().get()).eq([1, 2, 3]));
    let digests: BTreeSet<_> = variants.iter().map(|v| v.digest()).collect();
    assert_eq!(digests.len(), 3);
    assert!(
        variants
            .iter()
            .all(|v| v.base() == variants[0].base() && v.base().digest() != v.digest())
    );
    let mut comparisons = 0;
    let mut stressed = 0;
    for source in hazard.sources() {
        let axes = source.bins().edges();
        assert_eq!(source.bins().scale(), 1000);
        assert!(axes.iter().map(|(id, _)| id.get()).eq(1..=6));
        assert!(axes.iter().all(|(_, edges)| edges == &[0]));
        let values = |mask: usize| {
            axes.iter()
                .enumerate()
                .map(|(i, (key, _))| (*key, if mask & (1 << i) == 0 { -1 } else { 0 }))
                .collect::<Vec<_>>()
        };
        let intensity = |mask, variant| {
            let bin = source.bin_for(&values(mask)).unwrap();
            let (ticks, places) = source
                .q(bin, VariantId::new_checked(variant))
                .unwrap()
                .parts();
            assert_eq!(places, 12);
            ticks
        };
        let latent = intensity(0, 3).checked_sub(intensity(0, 0)).unwrap();
        stressed += usize::from(latent != 0);
        let mut bins = BTreeSet::new();
        for mask in 0..64 {
            assert!(bins.insert(source.bin_for(&values(mask)).unwrap()));
            assert!(intensity(mask, 3).checked_sub(intensity(mask, 0)) == Some(latent));
            for bit in 0..6 {
                if mask & (1 << bit) == 0 {
                    for variant in 0..=3 {
                        assert!(intensity(mask | (1 << bit), variant) >= intensity(mask, variant));
                        comparisons += 1;
                    }
                }
            }
        }
        let mut bad = values(0);
        bad[2].1 = 4001;
        assert!(source.bin_for(&bad).is_err());
        assert!(source.bin_for(&bad[..5]).is_err());
    }
    assert_eq!(comparisons, 3840);
    assert_eq!(stressed, 1);

    let actor = owner.grant(
        principal(1),
        Role::Actor {
            desk: DeskId::Treasury,
            uses: vec![],
        },
    );
    let kernel = owner.grant(principal(3), Role::Kernel);
    for grant in [&actor, &kernel] {
        assert!(matches!(
            owner.open(grant, &full.sealed),
            Err(Denied::Access)
        ));
    }
    let view = owner.scoring_actor(&actor, &full.sealed).unwrap();
    let report = serde_json::to_string(&full.report).unwrap();
    let observations = String::from_utf8(view.delivered().canonical_bytes().unwrap()).unwrap();
    for text in [&report, &observations] {
        assert!(!text.contains(&seal.digest().to_string()));
        assert!(!digests.iter().any(|d| text.contains(&d.to_string())));
        for field in ["lambda0", "theta", "hyperprior", "material", "mantissa"] {
            assert!(!text.contains(field));
        }
    }

    let scorer = owner.grant(principal(2), Role::Scorer);
    let before = owner.open(&scorer, &full.sealed).unwrap().roots;
    let retired = hazard.clone();
    owner.seal_shortline(2, [31; 32]).unwrap();
    let fresh = generate_world(&mut owner, PARENT, 42).unwrap();
    let after = owner.open(&scorer, &fresh.sealed).unwrap().roots;
    assert!(law(&owner, &full).compiled_commitment().unwrap() == seal);
    assert!(law(&owner, &fresh).compiled_commitment().unwrap() != seal);
    // Same service realization. Only the hazard-dependent seal moves.
    assert!(before.namespace == after.namespace && before.truth == after.truth);
    assert!(
        before.manifest != after.manifest && full.sealed.commitment() != fresh.sealed.commitment()
    );
    assert!(generate_with_hazard(&mut owner, PARENT, 42, &retired).is_err());
    let mut repeat = Evaluator::default();
    repeat.seal_shortline(1, [31; 32]).unwrap();
    assert!(
        generate_world(&mut repeat, PARENT, 42)
            .unwrap()
            .sealed
            .commitment()
            == full.sealed.commitment()
    );
    eprintln!(
        "Verified five native sources, 3840 monotonic edges, hidden susceptibility, three ARH-09 variants, precommit, rotation and access"
    );
}
