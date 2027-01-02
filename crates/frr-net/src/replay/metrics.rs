//! ID stability is a set statistic. Match precision is scored only on
//! supplied, pair-bound judgements and never feeds the matcher.
use super::{Fault, LineageReport, Survey};
use frr_core::ContentHash;
use frr_net_schema::LinkId;
use frr_src::admission::ReleaseSetId;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rate {
    pub numerator: u64,
    pub denominator: u64,
}
impl Rate {
    /// None is unmeasured. A failed match and no observation differ.
    pub fn per_million(self) -> Option<u32> {
        (self.denominator != 0)
            .then(|| (u128::from(self.numerator) * 1_000_000 / u128::from(self.denominator)) as u32)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Metrics {
    pub persistence: Rate,
    pub jaccard: Rate,
    pub precision: Rate,
    pub labelled_links: u64,
    pub missed_matches: u64,
    pub kill_net_2: bool,
}

impl Metrics {
    pub(super) fn measure(a: &BTreeSet<u32>, b: &BTreeSet<u32>) -> Self {
        let common = a.intersection(b).count() as u64;
        let total = a.union(b).count() as u64;
        let persistence = Rate {
            numerator: common,
            denominator: a.len() as u64,
        };
        let jaccard = if cfg!(feature = "mut-replay-combined-rate") {
            if total != persistence.denominator {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-replay-combined-rate (used old count for Jaccard)"
                );
            }
            persistence
        } else {
            Rate {
                numerator: common,
                denominator: total,
            }
        };
        Self {
            persistence,
            jaccard,
            kill_net_2: 10 * jaccard.numerator < 9 * jaccard.denominator,
            ..Self::default()
        }
    }

    fn score(&mut self, matches: &BTreeSet<LinkId>, truth: &BTreeSet<LinkId>) {
        self.labelled_links += 1;
        self.precision.denominator += matches.len() as u64;
        self.precision.numerator += truth.intersection(matches).count() as u64;
        self.missed_matches += truth.difference(matches).count() as u64;
    }
}

/// An empty truth set denotes no successor. The sample includes negatives
/// and abstentions, even when the matcher proposes nothing.
pub struct Judgement {
    pub old: LinkId,
    pub expected: BTreeSet<LinkId>,
}

/// The caller owns independent sampling and custody of the frozen digest.
/// Computing a digest here cannot establish that provenance.
pub struct Holdout {
    old: ReleaseSetId,
    new: ReleaseSetId,
    truth: BTreeMap<LinkId, BTreeSet<LinkId>>,
    digest: ContentHash,
}
impl Holdout {
    pub fn freeze(
        old: ReleaseSetId,
        new: ReleaseSetId,
        labels: impl IntoIterator<Item = Judgement>,
    ) -> Result<Self, Fault> {
        let mut truth = BTreeMap::new();
        for j in labels {
            if truth.insert(j.old, j.expected).is_some() {
                return Err(Fault::Holdout);
            }
        }
        if old == new || truth.is_empty() {
            return Err(Fault::Holdout);
        }
        let mut bytes = b"frr.net.holdout.v1\0".to_vec();
        bytes.extend(old.0.as_bytes());
        bytes.extend(new.0.as_bytes());
        for (id, targets) in &truth {
            bytes.extend(id.to_bytes());
            bytes.extend((targets.len() as u64).to_be_bytes());
            for t in targets {
                bytes.extend(t.to_bytes());
            }
        }
        Ok(Self {
            old,
            new,
            truth,
            digest: ContentHash::hash(&bytes),
        })
    }
    pub fn digest(&self) -> ContentHash {
        self.digest
    }
    pub(super) fn verify(
        &self,
        a: &Survey,
        b: &Survey,
        expected: ContentHash,
    ) -> Result<(), Fault> {
        if self.digest != expected
            || self.old != a.set
            || self.new != b.set
            || self.truth.iter().any(|(id, targets)| {
                !a.links.contains_key(id) || targets.iter().any(|x| !b.links.contains_key(x))
            })
        {
            return Err(Fault::Holdout);
        }
        Ok(())
    }
}

pub(super) fn score(report: &mut LineageReport, a: &Survey, b: &Survey, sample: Option<&Holdout>) {
    let mut ids: BTreeMap<&str, [BTreeSet<u32>; 2]> = BTreeMap::new();
    for (i, survey) in [a, b].into_iter().enumerate() {
        for s in survey.links.values().flat_map(|f| &f.sections) {
            ids.entry(&s.territory).or_default()[i].insert(s.key);
        }
    }
    for (region, [before, after]) in ids {
        report
            .territories
            .insert(region.to_owned(), Metrics::measure(&before, &after));
    }
    if let Some(sample) = sample {
        for (id, truth) in &sample.truth {
            let matches: BTreeSet<_> = report
                .assignments
                .get(id)
                .into_iter()
                .flatten()
                .map(|m| m.new.link)
                .collect();
            report.overall.score(&matches, truth);
            let regions: BTreeSet<_> = a.links[id]
                .sections
                .iter()
                .map(|s| s.territory.as_str())
                .collect();
            for region in regions {
                if let Some(scores) = report.territories.get_mut(region) {
                    scores.score(&matches, truth);
                }
            }
        }
    }
}
