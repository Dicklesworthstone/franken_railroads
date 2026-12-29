//! Synthetic intervention controls. These do not appoint actual TF-D
//! reference families or assert that either wear response is calibrated.
use super::*;
use frr_core::{ids::EvidenceCutId, key::TruthFamilyId, quantity::Determinism};
use frr_gen::world::{
    Bet7Review, FamilyManifest, FamilyWitness, IndependenceReviewId, WitnessRefusal, WorldUse,
};

const USE: WorldUse = WorldUse::InferenceKnownAnswers;

fn manifest(name: &str, equation: &str, fit: u32) -> FamilyManifest {
    FamilyManifest {
        id: TruthFamilyId::new_checked(name).unwrap(),
        implementation: digest(("fixture implementation", name)),
        equations: digest(equation),
        fitted_parameters: Some(digest(("fixture fit", fit))),
        parameter_evidence: EvidenceCutId::from_digest(digest(("parameter data", name))),
        eligible_uses: vec![USE],
        independence_review: Some(IndependenceReviewId::from_digest(digest((
            "fixture dependency check",
            "candidate",
            name,
            equation,
            fit,
        )))),
        determinism: Determinism::D0,
        hazard_card: None,
    }
}

fn candidate() -> FamilyManifest {
    let mut m = manifest("candidate", "constant growth", 4);
    m.independence_review = None;
    m
}

// Compare two model responses to one additional unit of wear with the
// exact same disclosed traffic. One exposes a flaw, the other removes
// surface cracks. Different private mechanisms, same units and support.
fn contrast() -> (Digest, Vec<FamilyWitness>) {
    let mut store = Evaluator::default();
    let built = world(&mut store, SEED);
    let truth = store
        .open(&store.grant(principal(), Role::Scorer), &built.sealed)
        .unwrap();
    let tables = truth.generated.unwrap();
    let booked: Vec<_> = tables
        .orders
        .iter()
        .map(|r| i64::from(r.value.load_kg))
        .collect();
    let drawn: Vec<_> = tables
        .demand
        .iter()
        .map(|r| 30_000 + i64::from(r.value.word % 50_001))
        .collect();
    let moments = |v: &[i64]| {
        (
            v.len(),
            v.iter().sum::<i64>(),
            v.iter().map(|x| x * x).sum::<i64>(),
        )
    };
    assert_eq!(moments(&booked), moments(&drawn));
    let expose = |wear: i64| {
        booked
            .iter()
            .map(|kg| (kg / 1000) * (2 + wear))
            .sum::<i64>()
    };
    let polish = |wear: i64| {
        drawn
            .iter()
            .map(|kg| (kg / 1000 - 3 * wear).max(0))
            .sum::<i64>()
    };
    let intervention = digest((built.report.world_commitment, "additional wear unit", 0, 1));
    let a = FamilyWitness {
        manifest: manifest("expose", "tonnes*(2+wear)", 2),
        disclosure_moments: digest(moments(&booked)),
        intervention,
        response: expose(1) - expose(0),
    };
    let b = FamilyWitness {
        manifest: manifest("polish", "max(tonnes-3*wear,0)", 3),
        disclosure_moments: digest(moments(&drawn)),
        intervention,
        response: polish(1) - polish(0),
    };
    assert!(a.response > 0 && b.response < 0);
    (built.report.world_commitment, vec![a, b])
}

fn review(panel: &[FamilyWitness]) -> Bet7Review {
    Bet7Review {
        candidate: candidate(),
        use_case: USE,
        require_sign_contrast: true,
        families: panel.to_vec(),
    }
}

fn enroll(claim: Digest, panel: &[FamilyWitness]) -> Evaluator {
    let mut store = Evaluator::default();
    store.freeze_bet7(claim, review(panel)).unwrap();
    store
}

fn refused(
    store: &Evaluator,
    claim: Digest,
    submitted: &[FamilyWitness],
    eligible: usize,
) -> usize {
    let error = store
        .verify_bet7(claim, &candidate(), submitted)
        .unwrap_err();
    assert_eq!(
        error,
        WitnessRefusal { eligible },
        "wrong eligible-family denominator"
    );
    error.eligible
}

#[test]
fn candidate_equation_substitution_refused() {
    let (claim, panel) = contrast();
    let mut store = enroll(claim, &panel);
    let count = store.verify_bet7(claim, &candidate(), &panel).unwrap();
    assert_eq!(count, 2);
    assert!(store.freeze_bet7(claim, review(&panel[..1])).is_err());
    let mut rejected = Vec::new();
    for field in ["equation", "parameters", "implementation", "review", "use"] {
        let mut swapped = panel.clone();
        let m = &mut swapped[0].manifest;
        match field {
            "equation" => m.equations = candidate().equations,
            "parameters" => m.fitted_parameters = candidate().fitted_parameters,
            "implementation" => m.implementation = candidate().implementation,
            "review" => m.independence_review = None,
            _ => m.eligible_uses = vec![WorldUse::Discovery],
        }
        // Check both substitution at intake and overlap in the evaluator's
        // own inputs. Comparing only the submitted bytes would miss the latter.
        let eligible = refused(&store, claim, &swapped, 1);
        refused(&enroll(claim, &swapped), claim, &swapped, 1);
        rejected.push((field, eligible));
    }
    let mut foreign = panel.clone();
    foreign[0].manifest = manifest("unreviewed", "other", 13);
    refused(&store, claim, &foreign, 1);
    refused(&Evaluator::default(), claim, &panel, 0);
    assert_eq!(
        store.verify_bet7(claim, &foreign[0].manifest, &panel),
        Err(WitnessRefusal { eligible: 0 })
    );
    record(
        "candidate_equation_substitution_refused",
        5,
        count,
        json!({
            "seed": SEED, "world": claim, "approved": digest(&panel), "refused_eligible": rejected
        }),
    );
}

#[test]
fn reseeded_renamed_family_refused() {
    let (claim, panel) = contrast();
    let store = enroll(claim, &panel);
    let mut rejected = Vec::new();
    for change in ["repeat", "rename", "refit", "reseed"] {
        let mut alias = panel[0].clone();
        if change != "repeat" {
            alias.manifest.id = TruthFamilyId::new_checked("alternate-name").unwrap();
        }
        if change == "refit" {
            alias.manifest.fitted_parameters = Some(digest("other fit"));
        }
        if change == "reseed" {
            alias.manifest.parameter_evidence =
                EvidenceCutId::from_digest(digest("different seed"));
            alias.response += 1;
        }
        let copy = [panel[0].clone(), alias];
        let eligible = refused(&store, claim, &copy, 1);
        refused(&enroll(claim, &copy), claim, &copy, 1);
        rejected.push((change, eligible));
    }
    let mut extra = panel.clone();
    extra.push(panel[0].clone());
    refused(&store, claim, &extra, 2);
    let mut no_fit = panel;
    for witness in &mut no_fit {
        witness.manifest.fitted_parameters = None;
    }
    let issuer = enroll(claim, &no_fit);
    no_fit.reverse();
    assert_eq!(issuer.verify_bet7(claim, &candidate(), &no_fit), Ok(2));
    record(
        "reseeded_renamed_family_refused",
        5,
        no_fit.len(),
        json!({
            "seed": SEED, "world": claim, "refused_eligible": rejected, "no_fit": digest(no_fit)
        }),
    );
}

#[test]
fn missing_sign_contrast_refused() {
    let (claim, panel) = contrast();
    let owner = enroll(claim, &panel);
    assert_eq!(owner.verify_bet7(claim, &candidate(), &panel), Ok(2));
    let omitted = refused(&owner, claim, &panel[..1], 1);
    let mut rejected = Vec::new();
    for change in [
        "no response",
        "same sign",
        "different task",
        "different disclosure",
    ] {
        let mut altered = panel.clone();
        match change {
            "no response" => altered[1].response = 0,
            "same sign" => altered[1].response = -altered[1].response,
            "different task" => altered[1].intervention = digest("a different dose"),
            _ => altered[1].disclosure_moments = digest("a different scale"),
        }
        refused(&owner, claim, &altered, 1);
        let eligible = refused(&enroll(claim, &altered), claim, &altered, 2);
        rejected.push((change, eligible));
    }
    record(
        "missing_sign_contrast_refused",
        5,
        panel.len(),
        json!({
            "seed": SEED, "world": claim, "matched": panel, "omitted_eligible": omitted,
            "refused_eligible": rejected
        }),
    );
}
