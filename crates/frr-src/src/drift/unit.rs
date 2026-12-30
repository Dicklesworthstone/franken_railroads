use super::*;
use crate::check::{RelTolerance, UnitInvariant};

pub const BLOCKED: &str = "cross_population_magnitude";

/// One evaluated identity. Both sides are at scale 18 (`value · 10^18`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityObservation {
    pub invariant: String,
    pub lhs: i128,
    pub rhs: i128,
    /// The invariant's pinned common reporting population.
    pub population: String,
    /// Each side's population: `None` when the side's terms disagree or one is unknown.
    pub lhs_population: Option<String>,
    pub rhs_population: Option<String>,
    /// Common support between the sides is proved, not assumed.
    pub common_support: bool,
    pub tolerance: RelTolerance,
    /// The published rounding bound, for `RelTolerance::PublishedRounding`.
    pub rounding_bound: Option<Exact>,
}

fn terms(expr: &str) -> Result<Vec<(bool, &str)>, String> {
    let mut out = Vec::new();
    let mut negate = false;
    for (i, tok) in expr.split_whitespace().enumerate() {
        match (i % 2, tok) {
            (1, "+") => negate = false,
            (1, "-") => negate = true,
            (0, name) if name != "+" && name != "-" => out.push((negate, name)),
            _ => return Err(format!("`{expr}`: expected `col (+|-) col ...`")),
        }
    }
    if out.is_empty() || expr.split_whitespace().count() % 2 == 0 {
        return Err(format!("`{expr}`: expected `col (+|-) col ...`"));
    }
    Ok(out)
}

/// Evaluate the invariant's two sides over one row. `population_of` maps a column to the
/// reporting population it covers.
pub fn observe(
    inv: &UnitInvariant,
    row: &Row,
    population_of: &BTreeMap<String, String>,
    common_support: bool,
    rounding_bound: Option<Exact>,
) -> Result<IdentityObservation, String> {
    let side = |expr: &str| -> Result<(i128, Option<String>), String> {
        let mut sum: i128 = 0;
        let mut pops: BTreeSet<Option<&String>> = BTreeSet::new();
        for (negate, col) in terms(expr)? {
            let cell = row
                .get(col)
                .ok_or_else(|| format!("{}: column `{col}` is absent", inv.id))?;
            let v = Exact::parse(cell)?.at18();
            sum = if negate {
                sum.checked_sub(v)
            } else {
                sum.checked_add(v)
            }
            .ok_or_else(|| format!("{}: `{expr}` overflows", inv.id))?;
            pops.insert(population_of.get(col));
        }
        let pop = match pops.len() {
            1 => pops.into_iter().next().flatten().cloned(),
            _ => None,
        };
        Ok((sum, pop))
    };
    let (lhs, lhs_population) = side(&inv.identity.lhs)?;
    let (rhs, rhs_population) = side(&inv.identity.rhs)?;
    Ok(IdentityObservation {
        invariant: inv.id.clone(),
        lhs,
        rhs,
        population: inv.identity.population.clone(),
        lhs_population,
        rhs_population,
        common_support,
        tolerance: inv.tolerance,
        rounding_bound,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityOutcome {
    Holds { invariant: String, stat: DriftStat },
    Fails { invariant: String, stat: DriftStat },
    Discrepancy { invariant: String, reason: String },
}

/// Judge one identity: relative error `|lhs − rhs| / |rhs|` against the tolerance, in exact ppm.
pub fn judge(
    obs: &IdentityObservation,
    th: &Thresholds,
    reference: Option<ContentHash>,
) -> IdentityOutcome {
    let pinned = Some(&obs.population);
    if obs.lhs_population.as_ref() != pinned || obs.rhs_population.as_ref() != pinned {
        return IdentityOutcome::Discrepancy {
            invariant: obs.invariant.clone(),
            reason: format!(
                "reporting populations {:?} and {:?} are not the pinned `{}`",
                obs.lhs_population, obs.rhs_population, obs.population
            ),
        };
    }
    if !obs.common_support {
        return IdentityOutcome::Discrepancy {
            invariant: obs.invariant.clone(),
            reason: "common support between the two sides is not proved".into(),
        };
    }
    let diff = obs.lhs.abs_diff(obs.rhs);
    let (value, threshold) = match obs.tolerance {
        RelTolerance::Ppm(p) => {
            let tol = p.min(th.identity_max_ppm);
            let rhs = obs.rhs.unsigned_abs();
            let ppm = match (diff, rhs) {
                (0, _) => 0,
                (_, 0) => u64::MAX,
                _ => Frac { n: diff, d: rhs }.ceil_times(1_000_000),
            };
            (DriftValue::Count(ppm), DriftValue::Count(u64::from(tol)))
        }
        RelTolerance::PublishedRounding => {
            let Some(bound) = obs.rounding_bound else {
                return IdentityOutcome::Discrepancy {
                    invariant: obs.invariant.clone(),
                    reason: "the published rounding bound is not supplied".into(),
                };
            };
            let bound = bound.at18().unsigned_abs();
            if bound == 0 {
                (
                    DriftValue::Count(u64::try_from(diff).unwrap_or(u64::MAX)),
                    DriftValue::Count(0),
                )
            } else {
                // The error in millionths of the bound, against the whole bound.
                let of_bound = Frac { n: diff, d: bound }.ceil_times(1_000_000);
                (DriftValue::Count(of_bound), DriftValue::Count(1_000_000))
            }
        }
    };
    let s = stat(value, threshold, reference);
    let invariant = obs.invariant.clone();
    if value.exceeds(threshold) {
        IdentityOutcome::Fails { invariant, stat: s }
    } else {
        IdentityOutcome::Holds { invariant, stat: s }
    }
}

/// The value of `field` keyed by `key_fields` (joined with U+001F). Rows must already be restricted
/// to like support; a repeated key is refused.
pub fn values(
    rows: &[Row],
    key_fields: &[&str],
    field: &str,
) -> Result<BTreeMap<String, Exact>, String> {
    let mut out = BTreeMap::new();
    for r in rows {
        let mut key = Vec::with_capacity(key_fields.len());
        for k in key_fields {
            key.push(
                r.get(*k)
                    .ok_or_else(|| format!("key column `{k}` is absent"))?
                    .as_str(),
            );
        }
        let key = key.join("\u{1f}");
        let cell = r
            .get(field)
            .ok_or_else(|| format!("value column `{field}` is absent"))?;
        if out.insert(key.clone(), Exact::parse(cell)?).is_some() {
            return Err(format!("key `{key}` repeats"));
        }
    }
    Ok(out)
}

/// The no-identity factor test over matched keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorScan {
    pub matched: u64,
    /// Matched keys whose value changed.
    pub changed: u64,
    /// The factor (or inverse) within the band of the median changed ratio.
    pub factor: Option<Factor>,
    /// Matched keys whose ratio is within the band of that factor.
    pub moved: u64,
    pub fires: bool,
}

/// The median is the lower median over the matched keys whose value changed (HYPOTHESIS: "median
/// ratio … on 12% of keys" is satisfiable only over the changed keys, since the median over all
/// matched keys is 1 whenever fewer than half move).
pub fn factor_scan(
    old: &BTreeMap<String, Exact>,
    new: &BTreeMap<String, Exact>,
    th: &Thresholds,
) -> FactorScan {
    let one = Frac { n: 1, d: 1 };
    let (mut matched, mut changed) = (0u64, 0u64);
    let mut ratios = Vec::new();
    for (key, o) in old {
        let Some(n) = new.get(key) else { continue };
        matched += 1;
        match Exact::ratio(*n, *o) {
            Some(r) if r.cmp(one) == Ordering::Equal => {}
            Some(r) => {
                changed += 1;
                ratios.push(r);
            }
            None if n.at18() == o.at18() => {}
            None => changed += 1,
        }
    }
    ratios.sort_by(|a, b| a.cmp(*b));
    let near = |r: Frac, f: Factor| {
        let f = Frac::of(f);
        r.cmp(f.pct(100u64.saturating_sub(th.factor_band_pct))) != Ordering::Less
            && r.cmp(f.pct(100u64.saturating_add(th.factor_band_pct))) != Ordering::Greater
    };
    let factor = ratios
        .get(ratios.len().saturating_sub(1) / 2)
        .and_then(|m| {
            th.factors
                .iter()
                .flat_map(|f| [Some(*f), f.inverse()])
                .flatten()
                .find(|f| near(*m, *f))
        });
    let moved = factor.map_or(0, |f| ratios.iter().filter(|r| near(**r, f)).count());
    let moved = u64::try_from(moved).unwrap_or(u64::MAX);
    let fires = factor.is_some()
        && matched > 0
        && u128::from(moved) * 100 >= u128::from(th.factor_min_share_pct) * u128::from(matched);
    FactorScan {
        matched,
        changed,
        factor,
        moved,
        fires,
    }
}

/// Aggregate: a failed identity, then a firing factor scan, quarantine; a discrepancy is a
/// notice; otherwise clear, or not applicable when there was nothing to test.
pub fn check(
    outcomes: &[IdentityOutcome],
    scan: Option<&FactorScan>,
    th: &Thresholds,
    reference: Option<ContentHash>,
) -> DriftCheck {
    for o in outcomes {
        if let IdentityOutcome::Fails { invariant, stat } = o {
            return DriftCheck::Quarantine {
                stat: stat.clone(),
                reason: format!(
                    "unit identity `{invariant}` fails: {:?} against {:?}",
                    stat.value, stat.threshold
                ),
            };
        }
    }
    let share = |s: &FactorScan| {
        stat(
            DriftValue::Ratio {
                numerator: s.moved,
                denominator: nz(s.matched),
            },
            DriftValue::Ratio {
                numerator: th.factor_min_share_pct,
                denominator: nz(100),
            },
            reference,
        )
    };
    if let Some(s) = scan.filter(|s| s.fires) {
        return DriftCheck::Quarantine {
            stat: share(s),
            reason: format!(
                "factor jump: the median changed ratio is within ±{}% of {:?}; {} of {} matched keys moved by it",
                th.factor_band_pct, s.factor, s.moved, s.matched
            ),
        };
    }
    let discrepancies = outcomes
        .iter()
        .filter(|o| matches!(o, IdentityOutcome::Discrepancy { .. }))
        .count();
    if discrepancies > 0 {
        return DriftCheck::Notice {
            stat: stat(count(discrepancies), DriftValue::Count(0), reference),
            blocked_uses: uses(&[BLOCKED]),
        };
    }
    if let Some(IdentityOutcome::Holds { stat, .. }) = outcomes.first() {
        return DriftCheck::Clear { stat: stat.clone() };
    }
    match scan.filter(|s| s.matched > 0) {
        Some(s) => DriftCheck::Clear { stat: share(s) },
        None => DriftCheck::NotApplicable {
            reason: "no unit invariant and no matched keys".into(),
        },
    }
}
