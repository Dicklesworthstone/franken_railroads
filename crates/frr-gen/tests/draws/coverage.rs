//! Diagnostic fixtures for identifiable targets (§14.6). The 32 public
//! discovery worlds are one lineage, never a powered coverage campaign.
use super::*;
use frr_gen::world::MINI_ADDRESSES;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Cluster {
    world: Digest,
    lineage: Digest,
    geography: Option<Digest>,
}

impl Cluster {
    fn generated(w: &GeneratedWorld) -> Self {
        Self {
            world: w.sealed.commitment().digest(),
            lineage: digest(&w.report.lineage),
            geography: None,
        }
    }
    fn related(self, other: Self) -> bool {
        self.world == other.world
            || self.lineage == other.lineage
            || (self.geography.is_some() && self.geography == other.geography)
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Counts {
    episodes: usize,
    worlds: usize,
    groups: usize,
}

fn counts(rows: &[Cluster]) -> Counts {
    // Connected components: neither geography nor lineage takes precedence.
    // A common geography can bridge two different topology lineages.
    let mut group: Vec<_> = (0..rows.len()).collect();
    for (i, row) in rows.iter().enumerate() {
        for (j, prior) in rows[..i].iter().enumerate() {
            if row.related(*prior) {
                let (from, to) = (group[i], group[j]);
                for id in &mut group {
                    if *id == from {
                        *id = to;
                    }
                }
            }
        }
    }
    Counts {
        episodes: rows.len(),
        worlds: rows.iter().map(|r| r.world).collect::<BTreeSet<_>>().len(),
        groups: group.into_iter().collect::<BTreeSet<_>>().len(),
    }
}

#[test]
fn replays_add_no_worlds() {
    let mut store = Evaluator::default();
    let replay = |store: &mut Evaluator| Cluster::generated(&world(store, SEED));
    let mut episodes: Vec<_> = (0..3).map(|_| replay(&mut store)).collect();
    let first = counts(&episodes);
    assert_eq!(
        first,
        Counts {
            episodes: 3,
            worlds: 1,
            groups: 1
        }
    );
    let sibling = Cluster::generated(&world(&mut store, SEED + 1));
    assert_ne!(episodes[0].world, sibling.world);
    assert_eq!(episodes[0].lineage, sibling.lineage);
    episodes.push(sibling);
    let second = counts(&episodes);
    assert_eq!(
        second,
        Counts {
            episodes: 4,
            worlds: 2,
            groups: 1
        }
    );

    // An explicit source-geography control across otherwise distinct
    // lineages, including a bridge and an unrelated fourth world.
    let geo = Some(digest("source geography"));
    let a = Cluster {
        geography: geo,
        ..sibling
    };
    let b = Cluster {
        world: digest("b"),
        lineage: digest("second topology"),
        geography: geo,
    };
    let c = Cluster {
        world: digest("c"),
        geography: None,
        ..b
    };
    let d = Cluster {
        world: digest("d"),
        lineage: digest("fourth topology"),
        geography: None,
    };
    assert_eq!(counts(&[a, c, d]).groups, 3);
    assert_eq!(counts(&[a, c, d, b]).groups, 2);
    assert_eq!(counts(&[b, d, c, a]).groups, 2);
    record(
        "replays_add_no_worlds",
        6,
        second.groups,
        json!({
            "seeds": [SEED, SEED + 1], "before": digest(&episodes[..3]), "after": digest(&episodes),
            "replays": first, "lineage": second, "geography_fixture": counts(&[a,b,c,d])
        }),
    );
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct Target {
    cluster: Cluster,
    load_kg: u32,
}

impl Target {
    pub(super) fn primary(store: &Evaluator, w: &GeneratedWorld) -> Self {
        let truth = store
            .open(&store.grant(principal(), Role::Scorer), &w.sealed)
            .unwrap();
        let orders = &truth.generated.unwrap().orders;
        let primary = orders.iter().min_by_key(|order| order.key).unwrap();
        let load_kg = primary.value.load_kg;
        assert!((30_000..=80_000).contains(&load_kg));
        Self {
            cluster: Cluster::generated(w),
            load_kg,
        }
    }
}

#[derive(Clone, Copy)]
struct Report {
    bin: u32,
    step: u32,
}

impl Report {
    // Middle 90% of the disclosed mass bin. The scorer alone sees the load.
    fn interval(self) -> (u32, u32) {
        (
            self.bin + self.step / 20,
            self.bin + self.step - self.step / 20 - 1,
        )
    }
}

#[derive(Serialize)]
struct Coverage {
    support: Counts,
    issued: usize,
    refused: usize,
    hits: usize,
    conditional: Option<(usize, usize)>,
    eligible_coverage: (usize, usize),
    issuance: (usize, usize),
    max_width_kg: Option<u32>,
    issuance_ok: bool,
    useful: bool,
}

fn measure(predict: impl Fn(Report) -> Option<(u32, u32)>) -> Coverage {
    let targets = ledger::targets();
    let support = counts(&targets.iter().map(|t| t.cluster).collect::<Vec<_>>());
    let n = support.worlds;
    assert_eq!(n, MINI_ADDRESSES as usize);
    assert_eq!(n, support.episodes);
    assert_eq!(support.groups, 1);
    let (mut issued, mut hits) = (0, 0);
    let mut widths = Vec::new();
    for (slot, target) in targets.iter().enumerate() {
        // Preassign half the roster to lossier disclosure. The policy
        // receives only the bin and its resolution, even on a refusal.
        let step = if slot % 2 == 0 { 1000 } else { 2000 };
        let bin = (target.load_kg / step * step).min(80_000 - step);
        if let Some((lo, hi)) = predict(Report { bin, step }) {
            issued += 1;
            widths.push(hi.checked_sub(lo).unwrap());
            hits += usize::from((lo..=hi).contains(&target.load_kg));
        }
    }
    let max_width_kg = widths.into_iter().max();
    // Frozen diagnostic controls: issue on at least 90% of eligible
    // addresses and permit no interval wider than one coarse bin.
    Coverage {
        support,
        issued,
        refused: n - issued,
        hits,
        conditional: (issued != 0).then_some((hits, issued)),
        eligible_coverage: (hits, n),
        issuance: (issued, n),
        max_width_kg,
        issuance_ok: issued * 10 >= n * 9,
        useful: max_width_kg.is_some_and(|w| w <= 2000),
    }
}

fn comparison(case: &str, fault: Coverage) {
    let control = measure(|r| Some(r.interval()));
    assert!(control.issuance_ok && control.useful && control.hits > 0);
    assert_eq!(fault.support, control.support);
    record(
        case,
        6,
        control.support.worlds,
        json!({
            "fixture": "discovery only", "targets": digest(ledger::targets()),
            "control": control, "fault": fault
        }),
    );
}

#[test]
fn suppress_difficult_cases_fails() {
    let fault = measure(|r| (r.step == 1000).then(|| r.interval()));
    assert!(!fault.issuance_ok && fault.useful);
    assert_eq!((fault.issued, fault.refused), (16, 16));
    assert!(fault.hits > 0);
    assert_eq!(fault.conditional, Some((fault.hits, 16)));
    assert_eq!(fault.eligible_coverage, (fault.hits, 32));
    let silent = measure(|_| None);
    assert_eq!(silent.conditional, None);
    assert!(!silent.useful && !silent.issuance_ok);
    comparison("suppress_difficult_cases_fails", fault);
}

#[test]
fn vacuous_wide_intervals_fails() {
    let fault = measure(|_| Some((30_000, 80_000)));
    assert_eq!(fault.conditional, Some((32, 32)));
    assert_eq!(fault.max_width_kg, Some(50_000));
    assert!(fault.issuance_ok && !fault.useful);
    comparison("vacuous_wide_intervals_fails", fault);
}
