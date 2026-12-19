//! Compare model and baseline only where both have a resolved loss.
use super::ScoreError;
use frr_core::quantity::Rational;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Skill {
    Ratio(Rational),
    ZeroBaseline,
    NoPairs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedScore<K> {
    pub skill: Skill,
    /// Common case key, candidate loss and baseline loss, in key order.
    pub pairs: Vec<(K, Rational, Rational)>,
    pub candidate_only: usize,
    pub baseline_only: usize,
}

/// Keys must identify the same functional, unit, horizon and realized outcome
/// in both arms. Missing observations contribute neither a loss nor a win.
pub fn paired_skill<K: Ord + Clone>(
    candidate: &BTreeMap<K, Rational>,
    baseline: &BTreeMap<K, Rational>,
) -> Result<PairedScore<K>, ScoreError> {
    if candidate
        .values()
        .chain(baseline.values())
        .any(|loss| *loss < Rational::ZERO)
    {
        return Err(ScoreError::NegativeLoss);
    }
    let mut pairs = Vec::new();
    let mut model_total = Rational::ZERO;
    let mut baseline_total = Rational::ZERO;
    for (key, &model) in candidate {
        if let Some(&reference) = baseline.get(key) {
            model_total = model_total.checked_add(model)?;
            baseline_total = baseline_total.checked_add(reference)?;
            pairs.push((key.clone(), model, reference));
        }
    }
    let skill = if pairs.is_empty() {
        Skill::NoPairs
    } else if baseline_total == Rational::ZERO {
        if cfg!(feature = "mut-score-skill-zero-baseline") {
            eprintln!("MUTANT_ACTIVATED: mut-score-skill-zero-baseline (divide by zero)");
            Skill::Ratio(Rational::ONE.checked_sub(model_total.checked_div(baseline_total)?)?)
        } else {
            Skill::ZeroBaseline
        }
    } else {
        Skill::Ratio(Rational::ONE.checked_sub(model_total.checked_div(baseline_total)?)?)
    };
    Ok(PairedScore {
        skill,
        candidate_only: candidate.len() - pairs.len(),
        baseline_only: baseline.len() - pairs.len(),
        pairs,
    })
}
