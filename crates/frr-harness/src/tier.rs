//! `frr-harness::tier` (BD-0051; plan §15.15, §39.3, §39.6): the tier-agreement (TA) test registry,
//! the paired runner that TA tests execute in, and the potency-mutation receipts that prove each TA
//! test can fail. Pure: no asupersync; the only I/O is in [`run_cli_args`].
//!
//! A kill counts only with three things (§39.6): a green unmutated control (`baseline`), evidence that
//! the mutation reached its intended site (`activation`), and the registered discriminating failure.
//! A nonzero exit alone is not a kill; setup, admission, compiler, runner and unrelated failures are
//! [`MutationOutcome::InvalidRun`], which counts as neither killed nor survived.
//!
//! Feature-gated mutant builds are run by `cargo xtask mutants` (one feature per `MutationId`,
//! registered in `crates/frr-harness/mutations/registry.toml`); `frr-harness tier receipt` turns one row
//! of its `frr-mutation-report/1` into a [`MutationReceipt`] under these rules.
//!
//! M0 qualification fixture (HYPOTHESIS: no real tier exists at M0): [`toy`] pairs a deliberately
//! coarse fixed-step running-time tier with the exact constant-force closed form, mirroring TA-7, with
//! the planted grade-sign mutant `mut-tier-toy-grade-sign`.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

use frr_core::digest::Digest;
use frr_core::key::{BuildDigest, EvidenceArtifactRef, ExecutionReceiptRef};
use serde::{Deserialize, Serialize};

use crate::obligations::{MutationId, PoId, TestId};

// The module's only key-construction sites (registries/key_sites.toml, role mint): content-addressed
// references over canonical bytes.
fn execution_ref(digest: Digest) -> ExecutionReceiptRef {
    ExecutionReceiptRef::new_checked(digest)
}

fn evidence_ref(digest: Digest) -> EvidenceArtifactRef {
    EvidenceArtifactRef::new_checked(digest)
}

fn build_ref(digest: Digest) -> BuildDigest {
    BuildDigest::new_checked(digest)
}

// ------------------------------------------------------------------ registry (§15.15)

/// Tier-agreement test identifiers (§15.15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TaId {
    Ta1,
    Ta1D,
    Ta2,
    Ta3,
    Ta4,
    Ta5,
    Ta6,
    Ta7,
}

impl TaId {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ta1 => "TA-1",
            Self::Ta1D => "TA-1D",
            Self::Ta2 => "TA-2",
            Self::Ta3 => "TA-3",
            Self::Ta4 => "TA-4",
            Self::Ta5 => "TA-5",
            Self::Ta6 => "TA-6",
            Self::Ta7 => "TA-7",
        }
    }
}

/// Simulation tiers and references that TA tests compare (§15.15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TierId {
    T0Macro,
    T0MaxPlus,
    T1Meso,
    T2aPointMass,
    T2bLongitudinal,
    MicroOnDemand,
    QueueReference,
    ClosedForm,
}

/// One registered TA test. Thresholds are TARGET (drafter-chosen); field names HYPOTHESIS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaTest {
    pub id: TaId,
    pub lower: TierId,
    pub higher: TierId,
    pub qoi: &'static str,
    pub threshold: &'static str,
    pub fixtures: &'static str,
    pub potency: &'static [&'static str],
}

/// The §15.15 table, one row per TA id. TA results are verification of approximation, never
/// validation of reality.
pub const TA_TESTS: [TaTest; 8] = [
    TaTest {
        id: TaId::Ta1,
        lower: TierId::T1Meso,
        higher: TierId::T2aPointMass,
        qoi: "segment arrival time, replayed along the realized authority timeline",
        threshold: "within max(60 s, 2%) for >= 95% of train-segments",
        fixtures: "realized authority timelines (Timetable, WP-16)",
        potency: &[
            "one class's table biased by max(2 x per-case tolerance, 15%) on segments >= 20 min; that class, and only it, flagged",
        ],
    },
    TaTest {
        id: TaId::Ta1D,
        lower: TierId::T1Meso,
        higher: TierId::MicroOnDemand,
        qoi: "chosen meet plan and policy ranking on small networks (<= 6 trains, 2-3 sidings)",
        threshold: "identical, or table-chosen plan regret under micro <= 1% of its delay cost, on >= 95% of instances",
        fixtures: "enumerable meet-plan networks (Timetable, WP-16)",
        potency: &[
            "a planted meet whose timing change above tolerance flips the optimal siding",
            "a route reusing one row many times",
            "a meet that changes at a cutoff",
            "a sub-quantum underestimate of an enforced minimum",
        ],
    },
    TaTest {
        id: TaId::Ta2,
        lower: TierId::T0Macro,
        higher: TierId::T1Meso,
        qoi: "mean delay through rho = 0.7 on the registered support",
        threshold: "+-25%; admitted only inside measured rho intervals; T0 refuses with RC-241 outside them and always above rho = 0.85",
        fixtures: "frozen policy, resources, queue regime and worlds (T0, WP-12)",
        potency: &[
            "+15% meso service-time challenger at rho = 0.5 whose delay error crosses tolerance",
            "queries just inside, at and outside the measured edge and in an untested regime",
        ],
    },
    TaTest {
        id: TaId::Ta3,
        lower: TierId::T0MaxPlus,
        higher: TierId::T1Meso,
        qoi: "cycle time and delay propagation, including period-lag fixtures",
        threshold: "exact equality (direct unroll = normalized CSR = meso)",
        fixtures: "period-lag fixtures (T0, WP-12)",
        potency: &[
            "swapping two trains in T1",
            "dropping arc lags",
            "dropping the release lower bound",
        ],
    },
    TaTest {
        id: TaId::Ta4,
        lower: TierId::T1Meso,
        higher: TierId::QueueReference,
        qoi: "W_q and P(W_q > 0) per queue against Erlang C, Pollaczek-Khinchine and an M/G/c reference",
        threshold: "|dW_q| <= max(5% of reference W_q, 2 min); |dP(wait)| <= 0.02; window and roster frozen before observation",
        fixtures: "yard queue fixtures (Hump, WP-19)",
        potency: &[
            "a missing receiving server causing growing inventory",
            "a post-run endpoint filter excluding the mutant's replications",
        ],
    },
    TaTest {
        id: TaId::Ta5,
        lower: TierId::T2aPointMass,
        higher: TierId::T2bLongitudinal,
        qoi: "running time on grades <= 1%",
        threshold: "within 1%",
        fixtures: "grade profiles (Timetable, WP-16)",
        potency: &["dropping draft-gear slack changes forces, not time"],
    },
    TaTest {
        id: TaId::Ta6,
        lower: TierId::T1Meso,
        higher: TierId::T1Meso,
        qoi: "conservation: entity invariants, kg*mm mass-distance, finite-window yard car-time, Little's law",
        threshold: "exact every event; |L - lambda W| / L <= 1% only on eligible steady windows",
        fixtures: "Train Sheet runs (WP-22)",
        potency: &[
            "leaking one car per 10^5 events",
            "a dropped carry-in",
            "an interval counted after window close",
        ],
    },
    TaTest {
        id: TaId::Ta7,
        lower: TierId::T2aPointMass,
        higher: TierId::ClosedForm,
        qoi: "constant-force and exponential-approach running time",
        threshold: "1e-9 relative (f64); 1 s per train-hour for fixed point",
        fixtures: "closed-form cases (Timetable, WP-16)",
        potency: &["a wrong sign on the grade term"],
    },
];

/// The registered row for `id`.
pub fn ta_test(id: TaId) -> &'static TaTest {
    TA_TESTS
        .iter()
        .find(|t| t.id == id)
        .expect("every TaId has exactly one TA_TESTS row")
}

// ------------------------------------------------------------------ paired runner

/// A tier evaluated on fixtures of type `F`, yielding one quantity of interest per fixture.
pub trait Tier<F> {
    fn name(&self) -> &'static str;
    fn evaluate(&self, fixture: &F) -> Result<f64, String>;
}

/// A fixture the runner can name in its receipt.
pub trait NamedFixture {
    fn fixture_id(&self) -> &str;
}

/// Agreement rule: `|lower - higher| <= max(abs, rel * |higher|)` on at least `min_share_permille`
/// of the fixtures (1000 = all).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Agreement {
    pub rel: f64,
    pub abs: f64,
    pub min_share_permille: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PairRow {
    pub fixture: String,
    pub lower: Option<f64>,
    pub higher: Option<f64>,
    pub within: bool,
    pub fault: Option<String>,
}

/// One paired execution of a TA test: both tiers on the same fixtures.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PairedReport {
    pub ta: TaId,
    pub lower: &'static str,
    pub higher: &'static str,
    pub rows: Vec<PairRow>,
    pub share_permille: u16,
    pub passed: bool,
}

/// Why a paired run produced no comparison at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunFault {
    /// No fixtures, or a fixture could not be read or validated.
    Setup(String),
}

/// Runs `lower` and `higher` on every fixture. A tier error or panic on a fixture makes that row
/// disagree (it is a test failure, not a setup fault); an empty fixture set is [`RunFault::Setup`].
pub fn run_paired<F: NamedFixture>(
    ta: TaId,
    rule: Agreement,
    lower: &dyn Tier<F>,
    higher: &dyn Tier<F>,
    fixtures: &[F],
) -> Result<PairedReport, RunFault> {
    if fixtures.is_empty() {
        return Err(RunFault::Setup(format!("{}: no fixtures", ta.label())));
    }
    let eval = |tier: &dyn Tier<F>, f: &F| match catch_unwind(AssertUnwindSafe(|| tier.evaluate(f)))
    {
        Ok(Ok(v)) if v.is_finite() => Ok(v),
        Ok(Ok(v)) => Err(format!("{}: non-finite {v}", tier.name())),
        Ok(Err(e)) => Err(format!("{}: {e}", tier.name())),
        Err(_) => Err(format!("{}: panicked", tier.name())),
    };
    let rows: Vec<PairRow> = fixtures
        .iter()
        .map(|f| {
            let (lo, hi) = (eval(lower, f), eval(higher, f));
            let fault = lo.as_ref().err().or(hi.as_ref().err()).cloned();
            let within = match (&lo, &hi) {
                (Ok(l), Ok(h)) => (l - h).abs() <= rule.abs.max(rule.rel * h.abs()),
                _ => false,
            };
            PairRow {
                fixture: f.fixture_id().to_owned(),
                lower: lo.ok(),
                higher: hi.ok(),
                within,
                fault,
            }
        })
        .collect();
    let agree = rows.iter().filter(|r| r.within).count();
    let share_permille = u16::try_from(agree * 1000 / rows.len()).expect("share <= 1000");
    Ok(PairedReport {
        ta,
        lower: lower.name(),
        higher: higher.name(),
        passed: share_permille >= rule.min_share_permille,
        rows,
        share_permille,
    })
}

fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    out.extend_from_slice(bytes);
}

fn put_opt(out: &mut Vec<u8>, v: Option<f64>) {
    match v {
        Some(v) => {
            out.push(1);
            out.extend_from_slice(&v.to_bits().to_be_bytes());
        }
        None => out.push(0),
    }
}

impl PairedReport {
    /// Canonical encoding: domain, TA label, tier names, then each row (fixture, both values as IEEE
    /// bits, agreement), share and verdict.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        put(&mut out, b"frr.tier.paired-report.v1");
        for s in [self.ta.label(), self.lower, self.higher] {
            put(&mut out, s.as_bytes());
        }
        for r in &self.rows {
            put(&mut out, r.fixture.as_bytes());
            put_opt(&mut out, r.lower);
            put_opt(&mut out, r.higher);
            out.push(u8::from(r.within));
        }
        out.extend_from_slice(&self.share_permille.to_be_bytes());
        out.push(u8::from(self.passed));
        out
    }

    /// The execution receipt reference of this run.
    pub fn receipt(&self) -> ExecutionReceiptRef {
        execution_ref(Digest::hash(&self.canonical_bytes()))
    }
}

// ------------------------------------------------------------------ mutation receipts (§39.3)

/// §39.3 verbatim; this module is the only declarer (CV-14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutationReceipt {
    pub mutation: MutationId,
    pub po: PoId,
    /// Feature-gated mutant of the named crate.
    pub mutant_build: BuildDigest,
    /// The green unmutated control run on the same fixtures.
    pub baseline: ExecutionReceiptRef,
    /// Evidence that the mutation reached its intended site.
    pub activation: EvidenceArtifactRef,
    pub outcome: MutationOutcome,
}

/// §39.3 verbatim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MutationOutcome {
    Killed { by: Vec<TestId> },
    Survived,
    InvalidRun,
}

/// The unmutated control run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BaselineStatus {
    Green,
    Red,
    SetupFailed,
}

/// Building the mutant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutantBuild {
    Built,
    CompileFailed { diagnostic: String },
}

/// Running the built mutant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutantRun {
    Completed { failed: BTreeSet<TestId> },
    SetupFailed(String),
    AdmissionRefused(String),
    RunnerFault(String),
}

/// What the mutation must make fail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Obligation {
    /// The registered discriminating failure: exactly these tests fail.
    Behavioural { discriminating: BTreeSet<TestId> },
    /// The planted source must be rejected by `test` with a diagnostic containing `rule`.
    CompileFail { test: TestId, rule: String },
}

/// Everything observed about one mutant run, from the lane or an in-process run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MutantObservation {
    pub baseline: BaselineStatus,
    pub build: MutantBuild,
    pub activation_hits: u64,
    pub run: MutantRun,
    pub obligation: Obligation,
}

/// §39.6 classification. `Killed` needs a green baseline, activation evidence and the registered
/// discriminating failure (exactly that set); a compile-fail obligation needs the intended
/// diagnostic. Everything else that fails is `InvalidRun`; a reached site with no failure is
/// `Survived`.
pub fn classify(obs: &MutantObservation) -> MutationOutcome {
    #[cfg(feature = "mut-tier-kill-on-exit")]
    {
        eprintln!("MUTANT_ACTIVATED: mut-tier-kill-on-exit (any failure counts as a kill)");
        if let MutantRun::Completed { failed } = &obs.run
            && !failed.is_empty()
        {
            return MutationOutcome::Killed {
                by: failed.iter().cloned().collect(),
            };
        }
    }
    if obs.baseline != BaselineStatus::Green {
        return MutationOutcome::InvalidRun;
    }
    match &obs.obligation {
        Obligation::CompileFail { test, rule } => match &obs.build {
            MutantBuild::CompileFailed { diagnostic } if diagnostic.contains(rule.as_str()) => {
                MutationOutcome::Killed {
                    by: vec![test.clone()],
                }
            }
            MutantBuild::CompileFailed { .. } => MutationOutcome::InvalidRun,
            MutantBuild::Built => MutationOutcome::Survived,
        },
        Obligation::Behavioural { discriminating } => {
            let (MutantBuild::Built, MutantRun::Completed { failed }) = (&obs.build, &obs.run)
            else {
                return MutationOutcome::InvalidRun;
            };
            if obs.activation_hits == 0 {
                MutationOutcome::InvalidRun
            } else if failed.is_empty() {
                MutationOutcome::Survived
            } else if !discriminating.is_empty() && failed == discriminating {
                MutationOutcome::Killed {
                    by: failed.iter().cloned().collect(),
                }
            } else {
                MutationOutcome::InvalidRun
            }
        }
    }
}

/// Evidence record for activation: the mutation and its site-hit count.
pub fn activation_evidence(mutation: &MutationId, hits: u64) -> EvidenceArtifactRef {
    let mut out = Vec::new();
    put(&mut out, b"frr.tier.activation.v1");
    put(&mut out, mutation.as_str().as_bytes());
    out.extend_from_slice(&hits.to_be_bytes());
    evidence_ref(Digest::hash(&out))
}

fn digest_of(parts: &[&[u8]]) -> Digest {
    let mut out = Vec::new();
    for p in parts {
        put(&mut out, p);
    }
    Digest::hash(&out)
}

// ------------------------------------------------------------------ C-B2-03, C-B2-01, ISA, Little

/// One arm of a stochastic potency pair: keyed outputs from a sequential draw stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StochasticArm {
    pub arm: &'static str,
    pub extra_draws: u32,
    pub outputs: BTreeMap<u32, u64>,
}

/// Comparing an arm with itself (C-B2-03).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfComparison;

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE5_E4B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Service times (s) for `keys` customers from one sequential stream; `extra_before` inserts one
/// unrelated draw before that key, the C-B2-03 potency perturbation.
pub fn stochastic_arm(
    arm: &'static str,
    seed: u64,
    keys: u32,
    extra_before: Option<u32>,
) -> StochasticArm {
    let mut state = seed;
    let mut outputs = BTreeMap::new();
    for k in 0..keys {
        if extra_before == Some(k) {
            splitmix(&mut state);
        }
        outputs.insert(k, 60 + splitmix(&mut state) % 600);
    }
    StochasticArm {
        arm,
        extra_draws: u32::from(extra_before.is_some_and(|e| e < keys)),
        outputs,
    }
}

/// Keys whose common outputs differ between a control and a perturbed arm. Refuses a pair that is
/// the same policy compared with itself (same arm label and the same perturbation).
pub fn common_keyed_differences(
    control: &StochasticArm,
    mutant: &StochasticArm,
) -> Result<Vec<u32>, SelfComparison> {
    if control.arm == mutant.arm || control.extra_draws == mutant.extra_draws {
        return Err(SelfComparison);
    }
    Ok(control
        .outputs
        .iter()
        .filter(|(k, v)| mutant.outputs.get(k).is_some_and(|m| m != *v))
        .map(|(k, _)| *k)
        .collect())
}

/// A toy event run: the output digest covers the time-ordered event log; the frontier monitor counts
/// events processed earlier than an already processed time (C-B2-01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontierRun {
    pub output: Digest,
    pub backward_insertions: u32,
    pub site_hits: u64,
}

/// Processes `events` (time, id) in time order; `backward_insert` holds the first event back and
/// processes it last, which leaves the sorted output log, and so its digest, unchanged.
pub fn frontier_run(events: &[(u64, u32)], backward_insert: bool) -> FrontierRun {
    let mut order: Vec<(u64, u32)> = events.to_vec();
    order.sort_unstable();
    let mut site_hits = 0;
    if backward_insert && order.len() > 1 {
        let first = order.remove(0);
        order.push(first);
        site_hits = 1;
    }
    let (mut frontier, mut backward_insertions) = (0u64, 0u32);
    for &(t, _) in &order {
        if t < frontier {
            backward_insertions += 1;
        }
        frontier = frontier.max(t);
    }
    let mut log = order;
    log.sort_unstable();
    let bytes: Vec<u8> = log
        .iter()
        .flat_map(|(t, id)| t.to_be_bytes().into_iter().chain(id.to_be_bytes()))
        .collect();
    FrontierRun {
        output: digest_of(&[b"frr.tier.frontier-log.v1", &bytes]),
        backward_insertions,
        site_hits,
    }
}

/// Cross-ISA evidence (§39.6): a missing second ISA is unavailable, never failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CrossIsaEvidence {
    Identical,
    Diverged,
    Unavailable,
}

/// Compares the digests reported per ISA lane.
pub fn cross_isa(lanes: &BTreeMap<String, Digest>) -> CrossIsaEvidence {
    let mut digests = lanes.values();
    match (digests.next(), lanes.len()) {
        (Some(first), n) if n >= 2 => {
            if digests.all(|d| d == first) {
                CrossIsaEvidence::Identical
            } else {
                CrossIsaEvidence::Diverged
            }
        }
        _ => CrossIsaEvidence::Unavailable,
    }
}

/// One finite observation window, in integer seconds and car-seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteadyWindow {
    pub warmup_s: u64,
    pub duration_s: u64,
    pub mean_sojourn_s: u64,
    /// Inventory integral over the window (L x T).
    pub inventory_car_s: u64,
    /// Car-time of visits wholly inside the window (lambda W x T).
    pub interior_car_s: u64,
    /// Car-time of carry-in and carry-out visits clipped at the window edges.
    pub boundary_car_s: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LittleCheck {
    /// Exact finite-window identity: inventory = interior + boundary.
    pub exact_witness: bool,
    /// Warm-up, duration and boundary share (<= 1%) all admit the uncorrected diagnostic.
    pub eligible: bool,
    /// |L - lambda W| / L in permille, uncorrected.
    pub gap_permille: u64,
    /// The diagnostic passes only on an eligible window with gap <= 10 permille.
    pub diagnostic_passes: bool,
}

const HOUR_S: u64 = 3_600;

/// TA-4/TA-6 steady-window rule: warm-up >= max(48 h, 20 mean sojourns), duration >= max(7 d, 50
/// mean sojourns), boundary contributions <= 1% of the inventory integral.
pub fn little_check(w: &SteadyWindow) -> LittleCheck {
    let exact_witness = w.interior_car_s.checked_add(w.boundary_car_s) == Some(w.inventory_car_s);
    let eligible = w.warmup_s >= (48 * HOUR_S).max(w.mean_sojourn_s.saturating_mul(20))
        && w.duration_s >= (168 * HOUR_S).max(w.mean_sojourn_s.saturating_mul(50))
        && w.boundary_car_s.saturating_mul(100) <= w.inventory_car_s;
    let gap_permille = w
        .inventory_car_s
        .abs_diff(w.interior_car_s)
        .saturating_mul(1000)
        .checked_div(w.inventory_car_s)
        .unwrap_or(1000);
    LittleCheck {
        exact_witness,
        eligible,
        gap_permille,
        diagnostic_passes: eligible && gap_permille <= 10,
    }
}

// ------------------------------------------------------------------ M0 toy pair (HYPOTHESIS)

/// The toy qualification pair: a coarse fixed-step running-time tier against the exact
/// constant-force closed form (TA-7's shape), with the planted grade-sign mutant.
pub mod toy {
    use super::{Cell, NamedFixture, Tier};
    use serde::Deserialize;

    /// Pinned BLAKE3 of `fixtures/harness/tier_toy.toml`.
    pub const FIXTURE_BLAKE3: &str =
        "7760b3b6942d5723571b466f95750c257baa53b8bfdceea024822acfaa26c8b4";
    const GRAVITY_MPS2: f64 = 9.806_65;

    #[derive(Debug, Clone, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ToyFixture {
        pub id: String,
        pub distance_m: f64,
        pub accel_mps2: f64,
        pub grade_permille: f64,
    }

    impl NamedFixture for ToyFixture {
        fn fixture_id(&self) -> &str {
            &self.id
        }
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct FixtureFile {
        schema: String,
        fixture: Vec<ToyFixture>,
    }

    /// Parses the fixture file; a wrong schema, no fixtures or a fixture without positive net
    /// acceleration is a setup error.
    pub fn load(text: &str) -> Result<Vec<ToyFixture>, String> {
        let f: FixtureFile = toml::from_str(text).map_err(|e| format!("toy fixtures: {e}"))?;
        if f.schema != "frr.tier.toy.v1" {
            return Err(format!("toy fixtures: schema {:?}", f.schema));
        }
        if f.fixture.is_empty() {
            return Err("toy fixtures: none".into());
        }
        for x in &f.fixture {
            if !(x.distance_m > 0.0 && net_accel(x, 1.0) > 0.0) {
                return Err(format!(
                    "toy fixture {}: no positive net acceleration",
                    x.id
                ));
            }
        }
        Ok(f.fixture)
    }

    fn net_accel(f: &ToyFixture, grade_sign: f64) -> f64 {
        f.accel_mps2 - grade_sign * GRAVITY_MPS2 * f.grade_permille / 1000.0
    }

    /// Exact time from rest under constant net acceleration: t = sqrt(2 d / a).
    pub struct ClosedForm;

    impl Tier<ToyFixture> for ClosedForm {
        fn name(&self) -> &'static str {
            "toy-closed-form"
        }
        fn evaluate(&self, f: &ToyFixture) -> Result<f64, String> {
            Ok((2.0 * f.distance_m / net_accel(f, 1.0)).sqrt())
        }
    }

    /// In-process mutations of the coarse tier's grade-term site.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mutation {
        None,
        /// TA-7's registered potency mutation: a wrong sign on the grade term.
        GradeSignFlip,
        /// Reaches the site and changes nothing.
        NoOp,
        /// Panics before the site is reached.
        PanicBeforeSite,
    }

    impl Mutation {
        pub fn parse(s: &str) -> Option<Self> {
            match s {
                "grade-sign" => Some(Self::GradeSignFlip),
                "no-op" => Some(Self::NoOp),
                "panic-before-site" => Some(Self::PanicBeforeSite),
                _ => None,
            }
        }
        pub const fn label(self) -> &'static str {
            match self {
                Self::None => "none",
                Self::GradeSignFlip => "grade-sign",
                Self::NoOp => "no-op",
                Self::PanicBeforeSite => "panic-before-site",
            }
        }
    }

    /// Semi-implicit Euler with a fixed step and linear interpolation in the last step: deliberately
    /// coarser than the closed form (relative error about dt / 2t).
    pub struct CoarseStep {
        pub dt_s: f64,
        pub mutation: Mutation,
        /// Activation probe: incremented each time a mutation reaches the grade-term site.
        pub site_hits: Cell<u64>,
    }

    impl CoarseStep {
        pub fn new(mutation: Mutation) -> Self {
            Self {
                dt_s: 1.0,
                mutation,
                site_hits: Cell::new(0),
            }
        }

        fn grade_sign(&self) -> f64 {
            if cfg!(feature = "mut-tier-toy-grade-sign") {
                eprintln!("MUTANT_ACTIVATED: mut-tier-toy-grade-sign (grade term sign flipped)");
                self.site_hits.set(self.site_hits.get() + 1);
                return -1.0;
            }
            match self.mutation {
                Mutation::None => 1.0,
                Mutation::GradeSignFlip => {
                    self.site_hits.set(self.site_hits.get() + 1);
                    -1.0
                }
                Mutation::NoOp | Mutation::PanicBeforeSite => {
                    self.site_hits.set(self.site_hits.get() + 1);
                    1.0
                }
            }
        }
    }

    impl Tier<ToyFixture> for CoarseStep {
        fn name(&self) -> &'static str {
            "toy-coarse-step"
        }
        fn evaluate(&self, f: &ToyFixture) -> Result<f64, String> {
            assert!(
                self.mutation != Mutation::PanicBeforeSite,
                "planted panic before the grade-term site"
            );
            let a = net_accel(f, self.grade_sign());
            if a <= 0.0 {
                return Err(format!("{}: no positive net acceleration", f.id));
            }
            let (mut t, mut x, mut v) = (0.0_f64, 0.0_f64, 0.0_f64);
            while x < f.distance_m {
                if t > 1.0e6 {
                    return Err(format!("{}: did not arrive", f.id));
                }
                let (x0, t0) = (x, t);
                v += a * self.dt_s;
                x += v * self.dt_s;
                t += self.dt_s;
                if x >= f.distance_m {
                    return Ok(t0 + self.dt_s * (f.distance_m - x0) / (x - x0));
                }
            }
            Ok(t)
        }
    }
}

/// The toy TA-7 agreement rule: 2% relative (TARGET; the coarse tier's step error is about 0.5% on
/// the shipped fixtures).
pub const TOY_AGREEMENT: Agreement = Agreement {
    rel: 0.02,
    abs: 0.0,
    min_share_permille: 1000,
};

/// The discriminating failure the toy mutants must produce: the toy TA-7 comparison.
pub fn toy_discriminating() -> TestId {
    TestId::new("tier toy", "TA-7").expect("TA-7 is a clean test id")
}

/// In-process toy mutation run: baseline (unmutated coarse vs closed form), then the mutant, then the
/// §39.6 classification and its receipt. `fixtures` is `Err` when setup failed.
pub fn toy_mutation_receipt(
    fixtures: Result<Vec<toy::ToyFixture>, String>,
    mutation: toy::Mutation,
    po: PoId,
) -> (MutationReceipt, u64) {
    let id = MutationId::new("tier toy", format!("tier-toy-{}", mutation.label()))
        .expect("toy mutation ids are clean tokens");
    let build = build_ref(digest_of(&[
        b"frr.tier.in-process-mutant.v1",
        id.as_str().as_bytes(),
        env!("CARGO_PKG_VERSION").as_bytes(),
    ]));
    let ta7 = toy_discriminating();
    let obligation = Obligation::Behavioural {
        discriminating: BTreeSet::from([ta7.clone()]),
    };
    let fixtures = match fixtures {
        Ok(f) => f,
        Err(e) => {
            let obs = MutantObservation {
                baseline: BaselineStatus::SetupFailed,
                build: MutantBuild::Built,
                activation_hits: 0,
                run: MutantRun::SetupFailed(e.clone()),
                obligation,
            };
            let receipt = MutationReceipt {
                baseline: execution_ref(digest_of(&[b"frr.tier.setup-failed.v1", e.as_bytes()])),
                activation: activation_evidence(&id, 0),
                outcome: classify(&obs),
                mutation: id,
                po,
                mutant_build: build,
            };
            return (receipt, 0);
        }
    };
    let higher = toy::ClosedForm;
    let base = run_paired(
        TaId::Ta7,
        TOY_AGREEMENT,
        &toy::CoarseStep::new(toy::Mutation::None),
        &higher,
        &fixtures,
    );
    let lower = toy::CoarseStep::new(mutation);
    let mutant = run_paired(TaId::Ta7, TOY_AGREEMENT, &lower, &higher, &fixtures);
    let hits = lower.site_hits.get();
    let (baseline, baseline_ref) = match &base {
        Ok(r) if r.passed => (BaselineStatus::Green, r.receipt()),
        Ok(r) => (BaselineStatus::Red, r.receipt()),
        Err(RunFault::Setup(e)) => (
            BaselineStatus::SetupFailed,
            execution_ref(digest_of(&[b"frr.tier.setup-failed.v1", e.as_bytes()])),
        ),
    };
    let run = match mutant {
        Ok(r) if r.passed => MutantRun::Completed {
            failed: BTreeSet::new(),
        },
        Ok(_) => MutantRun::Completed {
            failed: BTreeSet::from([ta7]),
        },
        Err(RunFault::Setup(e)) => MutantRun::SetupFailed(e),
    };
    let obs = MutantObservation {
        baseline,
        build: MutantBuild::Built,
        activation_hits: hits,
        run,
        obligation,
    };
    let receipt = MutationReceipt {
        activation: activation_evidence(&id, hits),
        outcome: classify(&obs),
        mutation: id,
        po,
        mutant_build: build,
        baseline: baseline_ref,
    };
    (receipt, hits)
}

// ------------------------------------------------------------------ lane reports and CLI

/// Builds the receipt for one row of an `xtask mutants` `frr-mutation-report/1`. The §39.6
/// classification here must agree with the lane's own verdict, or the receipt is refused.
pub fn lane_receipt(
    report: &serde_json::Value,
    mutation: &MutationId,
    po: PoId,
) -> Result<(MutationReceipt, u64), String> {
    let commit = report["commit"].as_str().unwrap_or("");
    let row = report["mutants"]
        .as_array()
        .and_then(|m| {
            m.iter()
                .find(|r| r["id"].as_str() == Some(mutation.as_str()))
        })
        .ok_or_else(|| format!("mutation {mutation} is not in the report"))?;
    let (package, test) = (
        row["package"].as_str().unwrap_or(""),
        row["test"].as_str().unwrap_or(""),
    );
    let base = report["baselines"].as_array().and_then(|b| {
        b.iter()
            .find(|b| b["package"].as_str() == Some(package) && b["test"].as_str() == Some(test))
    });
    let ids = |key: &str| -> Result<BTreeSet<TestId>, String> {
        row[key]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .map(|s| TestId::new("lane report", s).map_err(|e| e.to_string()))
                    .collect()
            })
            .unwrap_or_else(|| Ok(BTreeSet::new()))
    };
    let reason = row["reason"].as_str().unwrap_or("");
    let hits = row["activation"].as_u64().unwrap_or(0);
    let baseline = match base.map(|b| b["ok"].as_bool() == Some(true)) {
        Some(true) => BaselineStatus::Green,
        Some(false) => BaselineStatus::Red,
        None => BaselineStatus::SetupFailed,
    };
    let (build, run) = if reason == "no test result" {
        (
            MutantBuild::CompileFailed {
                diagnostic: reason.into(),
            },
            MutantRun::RunnerFault(reason.into()),
        )
    } else if reason.starts_with("failed to launch") {
        (MutantBuild::Built, MutantRun::RunnerFault(reason.into()))
    } else {
        (
            MutantBuild::Built,
            MutantRun::Completed {
                failed: ids("failed")?,
            },
        )
    };
    let obs = MutantObservation {
        baseline,
        build,
        activation_hits: hits,
        run,
        obligation: Obligation::Behavioural {
            discriminating: ids("kills")?,
        },
    };
    let outcome = classify(&obs);
    let lane = row["verdict"].as_str().unwrap_or("");
    let ours = match &outcome {
        MutationOutcome::Killed { .. } => "Killed",
        MutationOutcome::Survived => "Survived",
        MutationOutcome::InvalidRun => "InvalidRun",
    };
    if lane != ours {
        return Err(format!(
            "{mutation}: tier classification {ours} disagrees with the lane verdict {lane:?}"
        ));
    }
    let base_ok = base.map_or("missing".to_owned(), |b| {
        format!("{}:{}", b["ok"], b["exit_code"])
    });
    Ok((
        MutationReceipt {
            mutant_build: build_ref(digest_of(&[
                b"frr.tier.lane-mutant-build.v1",
                commit.as_bytes(),
                package.as_bytes(),
                mutation.as_str().as_bytes(),
            ])),
            baseline: execution_ref(digest_of(&[
                b"frr.tier.lane-baseline.v1",
                commit.as_bytes(),
                package.as_bytes(),
                test.as_bytes(),
                base_ok.as_bytes(),
            ])),
            activation: activation_evidence(mutation, hits),
            outcome,
            mutation: mutation.clone(),
            po,
        },
        hits,
    ))
}

/// JSON object for a receipt plus the flat fields e2e predicates read.
pub fn receipt_json(receipt: &MutationReceipt, hits: u64) -> serde_json::Value {
    let (outcome, by) = match &receipt.outcome {
        MutationOutcome::Killed { by } => {
            ("Killed", by.iter().map(|t| t.as_str().to_owned()).collect())
        }
        MutationOutcome::Survived => ("Survived", Vec::new()),
        MutationOutcome::InvalidRun => ("InvalidRun", Vec::new()),
    };
    serde_json::json!({
        "schema": "frr.tier.mutation-receipt.v1",
        "receipt": receipt,
        "outcome": outcome,
        "killed_by": by,
        "activation_hits": hits,
        "activation": (hits > 0).then(|| receipt.activation.digest().to_string()),
    })
}

fn fixtures_from(path: &str) -> Result<(String, Vec<toy::ToyFixture>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("toy fixtures {path}: {e}"))?;
    let text =
        String::from_utf8(bytes.clone()).map_err(|_| format!("toy fixtures {path}: not UTF-8"))?;
    Ok((Digest::hash(&bytes).to_string(), toy::load(&text)?))
}

/// `frr-harness tier <fixture|qualify|mutate|receipt> ... [--out <path>]` (CLI names HYPOTHESIS).
/// Exit 0 with a JSON object, 2 usage, 3 refusal.
pub fn run_cli_args(args: &[String]) -> (i32, String, String) {
    let (args, out) = match args.iter().position(|a| a == "--out") {
        Some(i) if i + 1 < args.len() => (&args[..i], Some(args[i + 1].clone())),
        _ => (args, None),
    };
    let po = || PoId::new("PO-MICRO-1").expect("PO-MICRO-1 is a live PO id");
    let result: Result<serde_json::Value, (i32, String)> = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["fixture", path] => fixtures_from(path).map_err(|e| (3, e)).map(|(digest, f)| {
            serde_json::json!({"fixture_digest": digest, "pinned": toy::FIXTURE_BLAKE3, "matches": digest == toy::FIXTURE_BLAKE3, "fixtures": f.len()})
        }),
        ["qualify", path] => fixtures_from(path).map_err(|e| (3, e)).and_then(|(digest, f)| {
            run_paired(TaId::Ta7, TOY_AGREEMENT, &toy::CoarseStep::new(toy::Mutation::None), &toy::ClosedForm, &f)
                .map_err(|RunFault::Setup(e)| (3, e))
                .map(|r| serde_json::json!({"fixture_digest": digest, "receipt": r.receipt().digest().to_string(), "report": r, "passed": r.passed}))
        }),
        ["mutate", path, m] => match toy::Mutation::parse(m) {
            None => Err((2, format!("unknown toy mutation {m:?} (grade-sign, no-op, panic-before-site)"))),
            Some(m) => {
                let (r, hits) = toy_mutation_receipt(fixtures_from(path).map(|(_, f)| f), m, po());
                Ok(receipt_json(&r, hits))
            }
        },
        ["receipt", report, mutation] => (|| {
            let text = std::fs::read_to_string(report).map_err(|e| (3, format!("{report}: {e}")))?;
            let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| (3, format!("{report}: {e}")))?;
            let id = MutationId::new("cli", *mutation).map_err(|e| (2, e.to_string()))?;
            let (r, hits) = lane_receipt(&value, &id, po()).map_err(|e| (3, e))?;
            Ok(receipt_json(&r, hits))
        })(),
        _ => Err((2, "usage: frr-harness tier <fixture <toml> | qualify <toml> | mutate <toml> <mutation> | receipt <mutation-report.json> <mutation-id>> [--out <path>]".into())),
    };
    match result {
        Ok(v) => {
            let text = serde_json::to_string_pretty(&v).expect("serializable") + "\n";
            if let Some(p) = out
                && let Err(e) = std::fs::write(&p, &text)
            {
                return (5, String::new(), format!("tier: write {p}: {e}\n"));
            }
            (0, text, String::new())
        }
        Err((code, msg)) => (code, String::new(), format!("tier: {msg}\n")),
    }
}
