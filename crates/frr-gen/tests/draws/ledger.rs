//! HYPOTHESIS, M1 only. The durable family spending index is BD-0225.
//! Use real campaign, intake, pool and world commitments here. Only the
//! accounting and failure/withdrawal transitions are test-local.
use super::*;
use frr_gen::world::{Campaign, Intake, MINI_ADDRESSES, MiniPanel, RequestKey};
use std::{collections::BTreeSet, sync::OnceLock};

const MATERIAL: [u8; 32] = [47; 32];
const ROTATION: [u8; 32] = [23; 32];

fn key(index: u64) -> RequestKey {
    RequestKey {
        campaign: digest("mini discovery"),
        selection_family: digest("same selection across campaign labels"),
        index,
    }
}

fn intake() -> Intake {
    Intake {
        candidate: digest("fixture candidate"),
        baseline: digest("fixture baseline"),
        task: digest("seven-day local"),
        rule: digest("frozen discovery scoring"),
        strata: vec![digest("mini")],
        budget: MINI_ADDRESSES,
        clusters: MINI_ADDRESSES,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Request {
    key: RequestKey,
    precommit: Digest,
    intake: Digest,
}

// Requests that terminate before roster delivery still spend on acceptance.
fn accepted(key: RequestKey) -> Request {
    let mut campaign = Campaign::begin(
        key,
        digest("mini test policy"),
        digest("fixture evaluator"),
        MATERIAL,
    )
    .unwrap();
    Request {
        key,
        precommit: campaign.precommit(),
        intake: campaign.accept(intake()).unwrap(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Replay {
    request: Request,
    addresses: Digest,
    roster: Digest,
    worlds: Vec<Digest>,
    targets: Vec<coverage::Target>,
    validity: Digest,
}

fn draw(material: [u8; 32], request: Intake) -> Replay {
    let mut store = Evaluator::default();
    store.seal_shortline(7, ROTATION).unwrap();
    let key = key(1);
    let mut panel =
        MiniPanel::seal(&mut store, key, digest("fixture evaluator"), material).unwrap();
    let precommit = panel.campaign_commitment();
    let addresses = panel.address_commitment();
    assert!(panel.roster().is_none());
    let roster = panel.accept(request).unwrap();
    let (intake, frozen) = panel.intake().unwrap();
    assert_eq!(roster, frozen);
    let rows = panel.roster().unwrap();
    let validity = rows[0].report.resampling_rule;
    let worlds: Vec<_> = rows
        .iter()
        .map(|w| {
            assert_eq!(w.report.resampling_rule, validity);
            assert_eq!(w.report.world_commitment, w.sealed.commitment().digest());
            w.report.world_commitment
        })
        .collect();
    assert_eq!(worlds.len(), MINI_ADDRESSES as usize);
    assert_eq!(worlds.iter().collect::<BTreeSet<_>>().len(), worlds.len());
    assert_eq!(
        roster,
        digest(("frr.mini.roster/v1", (addresses, intake, &worlds)))
    );
    let targets = rows
        .iter()
        .map(|w| coverage::Target::primary(&store, w))
        .collect();
    Replay {
        request: Request {
            key,
            precommit,
            intake,
        },
        addresses,
        roster,
        worlds,
        targets,
        validity,
    }
}

pub(super) fn targets() -> &'static [coverage::Target] {
    &original().targets
}

fn original() -> &'static Replay {
    static RECORD: OnceLock<Replay> = OnceLock::new();
    RECORD.get_or_init(|| draw(MATERIAL, intake()))
}

// At alpha=1/20 the kth debit is 1/(20*k*(k+1)). Accumulate the
// individual debits, never the telescoping expression used as the oracle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Fraction(u128, u128);

impl Fraction {
    fn plus(self, other: Self) -> Self {
        let n = self
            .0
            .checked_mul(other.1)
            .unwrap()
            .checked_add(other.0.checked_mul(self.1).unwrap())
            .unwrap();
        let d = self.1.checked_mul(other.1).unwrap();
        let (mut a, mut b) = (n, d);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        Self(n / a, d / a)
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
enum Outcome {
    Inconclusive,
    Failed,
    Withdrawn,
}

#[derive(Serialize)]
struct Entry {
    request: Request,
    debit: Fraction,
    panel: Option<Replay>,
    scored: BTreeSet<Digest>,
    outcome: Option<Outcome>,
}

#[derive(Serialize)]
struct Ledger {
    family: Digest,
    spend: Fraction,
    entries: Vec<Entry>,
}

#[derive(Debug, PartialEq, Eq)]
enum Refused {
    Index,
    Retry,
    Closed,
    NotEnrolled,
    Duplicate,
    Replacement,
}

impl Ledger {
    fn new() -> Self {
        Self {
            family: key(1).selection_family,
            spend: Fraction(0, 1),
            entries: vec![],
        }
    }

    fn commit(&mut self, request: Request) -> Result<&mut Entry, Refused> {
        let index = request.key.index;
        if request.key.selection_family != self.family || index == 0 {
            return Err(Refused::Index);
        }
        let n = self.entries.len() as u64;
        if index == n && self.entries.last().is_some_and(|e| e.request == request) {
            return self.current();
        }
        if index != n + 1 || self.entries.last().is_some_and(|e| e.outcome.is_none()) {
            return Err(Refused::Index);
        }
        let i = u128::from(index);
        let debit = Fraction(1, 20 * i * (i + 1));
        self.entries.push(Entry {
            request,
            debit,
            panel: None,
            scored: BTreeSet::new(),
            outcome: None,
        });
        self.spend = self.spend.plus(debit);
        self.current()
    }

    fn current(&mut self) -> Result<&mut Entry, Refused> {
        self.entries
            .last_mut()
            .filter(|e| e.outcome.is_none())
            .ok_or(Refused::Closed)
    }

    fn end(&mut self, outcome: Outcome) {
        self.current().unwrap().outcome = Some(outcome);
    }
}

impl Entry {
    fn bind(&mut self, panel: &Replay) -> Result<(), Refused> {
        if self.request != panel.request || self.panel.as_ref().is_some_and(|r| r != panel) {
            return Err(Refused::Retry);
        }
        self.panel = Some(panel.clone());
        Ok(())
    }

    fn score(&mut self, world: Digest) -> Result<(), Refused> {
        if self.outcome.is_some() {
            return Err(Refused::Closed);
        }
        if !self
            .panel
            .as_ref()
            .is_some_and(|r| r.worlds.contains(&world))
        {
            return Err(Refused::NotEnrolled);
        }
        if !self.scored.insert(world) {
            return Err(Refused::Duplicate);
        }
        Ok(())
    }
}

fn log(case: &str, before: Digest, book: &Ledger, denominator: usize, detail: Value) {
    record(
        case,
        6,
        denominator,
        json!({
            "fixture": "M1 test-local spending", "seed_byte": MATERIAL[0], "rotation_byte": ROTATION[0],
            "family": book.family, "before": before, "after": digest(book),
            "requests": book.entries.len(), "spent": book.spend, "detail": detail
        }),
    );
}

#[test]
fn retry_after_interruption_same_cluster() {
    let panel = original();
    let mut book = Ledger::new();
    let entry = book.commit(panel.request).unwrap();
    entry.bind(panel).unwrap();
    entry.score(panel.worlds[0]).unwrap();
    let before = digest(&book);
    // Regenerate from scratch, then re-enter at the same request index.
    let resumed = draw(MATERIAL, intake());
    let retry = book.commit(resumed.request).unwrap();
    retry.bind(&resumed).unwrap();
    assert_eq!(retry.scored, BTreeSet::from([resumed.worlds[0]]));
    let mut swapped = resumed.clone();
    swapped.worlds.swap(0, 1);
    assert_eq!(retry.bind(&swapped), Err(Refused::Retry));
    assert_eq!(
        digest(&book),
        before,
        "interrupt changed the roster, progress or spend"
    );
    assert_eq!(book.spend, Fraction(1, 40));
    assert!(matches!(book.commit(accepted(key(2))), Err(Refused::Index)));
    log(
        "retry_after_interruption_same_cluster",
        before,
        &book,
        1,
        json!({
            "roster": resumed.roster, "cluster": resumed.worlds[0]
        }),
    );
}

#[test]
fn duplicate_cluster_material_rejected() {
    let panel = original();
    let mut book = Ledger::new();
    let entry = book.commit(panel.request).unwrap();
    entry.bind(panel).unwrap();
    entry.score(panel.worlds[0]).unwrap();
    let before = digest(&book);
    let entry = book.current().unwrap();
    assert_eq!(entry.score(panel.worlds[0]), Err(Refused::Duplicate));
    assert_eq!(
        entry.score(digest("foreign world")),
        Err(Refused::NotEnrolled)
    );
    assert_eq!(entry.scored.len(), 1);
    assert_eq!(before, digest(&book));
    book.current().unwrap().score(panel.worlds[1]).unwrap();
    assert_eq!(book.entries[0].scored.len(), 2);
    log(
        "duplicate_cluster_material_rejected",
        before,
        &book,
        2,
        json!({
            "after_duplicate": before, "unique": book.entries[0].scored,
            "roster": panel.roster, "enrolled": panel.worlds.len()
        }),
    );
}

#[test]
fn inconclusive_advance_spends() {
    let mut book = Ledger::new();
    let before = digest(&book);
    let first = original();
    book.commit(first.request).unwrap().bind(first).unwrap();
    assert_eq!(book.spend, Fraction(1, 40));
    book.end(Outcome::Inconclusive);
    assert!(matches!(book.commit(first.request), Err(Refused::Closed)));
    let mut renamed = key(1);
    renamed.campaign = digest("new label, same selection");
    assert!(matches!(
        book.commit(accepted(renamed)),
        Err(Refused::Index)
    ));
    renamed.index = 2;
    assert_eq!(
        book.commit(accepted(renamed)).unwrap().debit,
        Fraction(1, 120)
    );
    book.end(Outcome::Withdrawn);
    assert!(matches!(
        book.commit(accepted(renamed)),
        Err(Refused::Closed)
    ));
    assert_eq!(book.spend, Fraction(1, 30));
    book.commit(accepted(key(3))).unwrap();
    book.end(Outcome::Failed);
    assert_eq!(book.spend, Fraction(3, 80));
    assert_eq!(book.entries[0].panel.as_ref(), Some(first));
    log(
        "inconclusive_advance_spends",
        before,
        &book,
        3,
        json!({"roster": first.roster, "debits": book.entries.iter().map(|e| e.debit).collect::<Vec<_>>() }),
    );
}

// Only the evaluator can reject a generated route *before* enrollment.
// The frozen rule and attempt bound match generated::build on Shortline.
fn replacement(entry: &Entry, policy: Digest, attempt: u8, cause: &str) -> Result<u8, Refused> {
    #[derive(Serialize)]
    struct Policy {
        rule: &'static str,
        attempts: u8,
    }
    let frozen = Policy {
        rule: "retry-unauthorized-route-by-attempt/v1",
        attempts: 4,
    };
    if entry.panel.is_some()
        || entry.outcome.is_some()
        || !matches!(
            cause,
            "route/disconnected" | "route/outside-operating-permission"
        )
        || attempt >= frozen.attempts - 1
        || digest(("frr.gen.resample/v1", &frozen)) != policy
    {
        return Err(Refused::Replacement);
    }
    Ok(attempt + 1)
}

#[test]
fn replacement_after_failure_rejected() {
    let panel = original();
    let rule = panel.validity;
    let mut book = Ledger::new();
    let entry = book.commit(panel.request).unwrap();
    let invalid = "route/disconnected";
    assert_eq!(replacement(entry, rule, 0, invalid), Ok(1));
    assert_eq!(
        replacement(entry, rule, 2, "route/outside-operating-permission"),
        Ok(3)
    );
    assert_eq!(
        replacement(entry, rule, 3, invalid),
        Err(Refused::Replacement)
    );
    assert_eq!(
        replacement(entry, rule, 0, "candidate/failed"),
        Err(Refused::Replacement)
    );
    assert_eq!(
        replacement(entry, digest("relaxed"), 0, invalid),
        Err(Refused::Replacement)
    );
    entry.bind(panel).unwrap();
    assert_eq!(
        replacement(entry, rule, 0, invalid),
        Err(Refused::Replacement)
    );
    entry.score(panel.worlds[0]).unwrap();
    book.end(Outcome::Failed);
    let before = digest(&book);
    for reason in [invalid, "candidate/failed"] {
        assert_eq!(
            replacement(&book.entries[0], rule, 0, reason),
            Err(Refused::Replacement)
        );
    }
    assert!(matches!(book.commit(panel.request), Err(Refused::Closed)));
    assert_eq!(digest(&book), before);
    assert_eq!(book.spend, Fraction(1, 40));
    log(
        "replacement_after_failure_rejected",
        before,
        &book,
        1,
        json!({
            "rule": rule, "roster": panel.roster, "cluster": panel.worlds[0]
        }),
    );
}

#[test]
fn retired_replay_verifies() {
    // These publicly seeded panels were discovery-only from the outset.
    // Compare all recorded anchors and every enrolled world in order.
    let retired = original();
    let replay = draw(MATERIAL, intake());
    assert_eq!(retired, &replay);
    let wrong_seed = draw([48; 32], intake());
    assert_ne!(retired.request.precommit, wrong_seed.request.precommit);
    assert_ne!(retired.addresses, wrong_seed.addresses);
    assert_ne!(retired.roster, wrong_seed.roster);
    let changed = draw(
        MATERIAL,
        Intake {
            candidate: digest("other candidate"),
            ..intake()
        },
    );
    assert_eq!(retired.request.precommit, changed.request.precommit);
    assert_eq!(retired.addresses, changed.addresses);
    assert_ne!(retired.request.intake, changed.request.intake);
    assert_ne!(retired.roster, changed.roster);
    let mut altered = replay.clone();
    altered.worlds.swap(0, 1);
    assert_ne!(retired, &altered);
    record(
        "retired_replay_verifies",
        6,
        retired.worlds.len(),
        json!({
            "seed_byte": MATERIAL[0], "rotation_byte": ROTATION[0],
            "before": digest(retired), "after": digest(&replay), "request": replay.request,
            "addresses": replay.addresses, "roster": replay.roster,
            "different_seed": wrong_seed.roster, "different_intake": changed.roster,
            "different_order": digest(altered)
        }),
    );
}

#[test]
fn alpha_spending_formula() {
    let mut book = Ledger::new();
    let before = digest(&book);
    for n in 1_u64..=1000 {
        let request = accepted(key(n));
        let debit = book.commit(request).unwrap().debit;
        assert_eq!(book.commit(request).unwrap().debit, debit);
        book.end(Outcome::Inconclusive);
        let i = u128::from(n);
        assert_eq!(debit, Fraction(1, 20 * i * (i + 1)));
        let Fraction(num, den) = book.spend;
        assert_eq!(
            num * (i + 1) * 20,
            den * i,
            "telescoping sum at request {n}"
        );
        assert!(20 * num < den, "spent the family budget at request {n}");
    }
    assert_eq!(book.entries.len(), 1000);
    assert_eq!(book.entries[0].debit, Fraction(1, 40));
    assert_eq!(book.entries[1].debit, Fraction(1, 120));
    assert_eq!(book.spend, Fraction(50, 1001));
    log(
        "alpha_spending_formula",
        before,
        &book,
        book.entries.len(),
        json!({"alpha": Fraction(1,20), "first": book.entries[0].debit, "second": book.entries[1].debit}),
    );
}
