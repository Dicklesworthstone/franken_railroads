//! BET-6. Compare paired data, including the decision that consumes the
//! association. A joint plant reassigns values, never clocks or eligibility.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Product {
    Descriptive,
    Decision(JointCheck),
}

impl Product {
    pub(super) fn matches(&self, rule: &DisclosureRule, releases: &[Release]) -> bool {
        match self {
            Self::Descriptive => true,
            Self::Decision(check) => {
                check.support == rule.support
                    && check.valid()
                    && releases.iter().any(|r| r.delivered_ms <= check.decision_ms)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Missingness {
    CompletePairs,
    RequireAll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Statistic {
    MissRateDifference,
}

/// The cluster and case fields are keys in the registered support, not
/// positions in two parallel files. The unit of dwell is pinned in ms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct JointCheck {
    pub report_key: SchemaId,
    pub outcome_key: SchemaId,
    pub support: ReportSupport,
    pub cluster_key: SchemaId,
    pub decision_ms: i64,
    pub outcome_cut_ms: i64,
    pub missingness: Missingness,
    pub statistic: Statistic,
    pub high_dwell_ms: u64,
    pub recovery_cost: u64,
    pub missed_cost: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct JoinKey {
    pub cluster: Digest,
    pub case: Digest,
}

#[derive(Clone, Debug, Serialize)]
pub struct DecisionReport {
    pub key: JoinKey,
    pub eligible: bool,
    pub delivered_ms: i64,
    pub dwell_ms: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Outcome {
    pub key: JoinKey,
    pub released_ms: i64,
    pub missed: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Cohort {
    pub cases: u64,
    pub missed: u64,
    pub recover: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Association {
    pub low: Cohort,
    pub high: Cohort,
}

impl Association {
    pub fn predicts_miss(&self) -> bool {
        u128::from(self.high.missed) * u128::from(self.low.cases)
            > u128::from(self.low.missed) * u128::from(self.high.cases)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct JointDiagnostic {
    pub enrolled: usize,
    pub complete: usize,
    pub observed: Association,
    pub permuted: Association,
    pub flagged: bool,
    pub decision_changed: bool,
    pub changed_cases: Vec<JoinKey>,
    #[serde(serialize_with = "assignment_pairs")]
    pub assignments: BTreeMap<JoinKey, JoinKey>,
}

// JSON object keys cannot carry (cluster, case). Keep both coordinates
// on both sides of the permutation, in canonical target-key order.
fn assignment_pairs<S: serde::Serializer>(
    assignments: &BTreeMap<JoinKey, JoinKey>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(assignments.iter())
}

impl JointCheck {
    fn valid(&self) -> bool {
        self.decision_ms >= 0
            && self.decision_ms < self.outcome_cut_ms
            && self.high_dwell_ms > 0
            && self.recovery_cost > 0
            && self.missed_cost > self.recovery_cost
    }

    fn diagnose(
        &self,
        pairs: impl Iterator<Item = (bool, bool)>,
    ) -> Result<Association, RenderError> {
        let mut groups = [Cohort {
            cases: 0,
            missed: 0,
            recover: false,
        }; 2];
        for (high, missed) in pairs {
            let group = &mut groups[usize::from(high)];
            group.cases += 1;
            group.missed += u64::from(missed);
        }
        for group in &mut groups {
            if group.cases == 0 {
                return Err(unverified("joint support"));
            }
            group.recover = u128::from(group.missed) * u128::from(self.missed_cost)
                > u128::from(group.cases) * u128::from(self.recovery_cost);
        }
        Ok(Association {
            low: groups[0],
            high: groups[1],
        })
    }

    /// A within-cluster adverse permutation: align misses with *low* dwell.
    /// Eligible, complete pairs are the only exchangeable cases. The full
    /// bijection is returned so a caller can independently replay the plant.
    pub fn challenge(
        &self,
        reports: &[DecisionReport],
        outcomes: &[Outcome],
    ) -> Result<JointDiagnostic, RenderError> {
        let index: BTreeMap<_, _> = outcomes.iter().map(|o| (o.key, o)).collect();
        if !self.valid() || index.len() != outcomes.len() || index.len() != reports.len() {
            return Err(RenderError::OutOfScope);
        }
        let mut seen = BTreeSet::new();
        let mut complete = BTreeMap::new();
        let mut clusters = BTreeMap::<Digest, Vec<JoinKey>>::new();
        let mut assignments = BTreeMap::new();
        for report in reports {
            let key = report.key;
            let outcome = index.get(&key).ok_or(RenderError::OutOfScope)?;
            if !seen.insert(key)
                || report.delivered_ms < 0
                || report.delivered_ms > self.decision_ms
                || outcome.released_ms <= self.decision_ms
                || outcome.released_ms > self.outcome_cut_ms
            {
                return Err(RenderError::OutOfScope);
            }
            assignments.insert(key, key);
            if !report.eligible {
                continue;
            }
            match (report.dwell_ms, outcome.missed) {
                (Some(ms), Some(missed)) => {
                    complete.insert(key, (ms >= self.high_dwell_ms, missed));
                    clusters.entry(key.cluster).or_default().push(key);
                }
                _ if matches!(self.missingness, Missingness::RequireAll) => {
                    return Err(unverified("missing pair"));
                }
                _ => {}
            }
        }
        for mut targets in clusters.into_values() {
            let mut sources = targets.clone();
            targets.sort_by_key(|k| (complete[k].0, *k));
            sources.sort_by_key(|k| (!complete[k].1, *k));
            assignments.extend(targets.into_iter().zip(sources));
        }
        let observed = self.diagnose(complete.values().copied())?;
        let permuted = self.diagnose(
            complete
                .iter()
                .map(|(key, (high, _))| (*high, complete[&assignments[key]].1)),
        )?;
        let changed_cases: Vec<_> = complete
            .iter()
            .filter_map(|(key, (high, _))| {
                let changed = if *high {
                    observed.high.recover != permuted.high.recover
                } else {
                    observed.low.recover != permuted.low.recover
                };
                changed.then_some(*key)
            })
            .collect();
        Ok(JointDiagnostic {
            enrolled: reports.len(),
            complete: complete.len(),
            flagged: observed.predicts_miss() && !permuted.predicts_miss(),
            decision_changed: !changed_cases.is_empty(),
            changed_cases,
            observed,
            permuted,
            assignments,
        })
    }
}
