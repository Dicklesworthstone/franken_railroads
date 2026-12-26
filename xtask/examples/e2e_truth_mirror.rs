//! BD-0065. The evaluator and the acquisition boundary meet only in this
//! example. Nothing in frr-gen needs a parser, a store or an actor CLI.
include!("../../crates/frr-gen/tests/support/disclosure_world.rs");
include!("../../crates/frr-gen/tests/operators/fixture.rs");

#[path = "truth_mirror/custody.rs"]
mod custody;
#[path = "truth_mirror/delivery.rs"]
mod delivery;

use frr_core::{
    ids::AccessClass,
    lane::{RendererVersion, SealedRunNamespace, SyntheticOrigin, Taint},
};
use frr_gen::disclosure::{operators::*, *};
use rustix::time::{ClockId, clock_gettime};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fs::File,
    io::Write,
    process::ExitCode,
};

struct ThreadClock;
impl CoreMeter for ThreadClock {
    fn core_ns(&self) -> u64 {
        let now = clock_gettime(ClockId::ThreadCPUTime);
        now.tv_sec as u64 * 1_000_000_000 + now.tv_nsec as u64
    }
}

type Probe<T> = Result<T, String>;
fn checked<T, E: std::fmt::Debug>(what: &str, value: Result<T, E>) -> Probe<T> {
    value.map_err(|e| format!("{what}: {e:?}"))
}

struct Shortline {
    mirror: DisclosureMirror,
    owner: Evaluator,
    sealed: SealedWorld,
    // The registration order is also the committed frame order.
    series: Vec<(Series, DisclosureRule)>,
}

impl Shortline {
    fn new() -> Probe<Self> {
        let specs = checked("operator catalogue", catalogue())?;
        let operators: Vec<_> = specs.iter().map(|c| bind(c.series, &[CUT])).collect();
        let series = specs
            .iter()
            .zip(&operators)
            .map(|(c, op)| (c.series, op.contract().clone()))
            .collect();
        let mirror = checked("register", Forward::register(operators))?;
        let (owner, sealed) = setup(&mirror);
        Ok(Self {
            mirror,
            owner,
            sealed,
            series,
        })
    }

    fn begin<'a>(&'a self, owner: &'a Evaluator, sealed: &SealedWorld) -> Probe<Episode<'a>> {
        let mut spec = episode(Purpose::Discovery);
        // The test's step counter is replaced with a real CPU budget.
        spec.mirror_budget_ns = 5_000_000_000;
        checked(
            "mirror begin",
            self.mirror.begin(owner, sealed, spec, &ThreadClock),
        )
    }

    fn frame(&self, change_miles: bool) -> Probe<Vec<FactDelta>> {
        let mut inputs = Vec::new();
        for (s, rule) in &self.series {
            let card = self
                .mirror
                .card(rule.operator)
                .ok_or("missing operator card")?;
            let mut data = facts(*s);
            if change_miles && *s == Series::TrainMiles {
                // One more eligible freight mile in the positive control.
                let prior = data[0]["mm"].as_u64().ok_or("missing movement")?;
                data[0]["mm"] = json!(prior + 1_609_344);
            }
            inputs.extend(frame(card, &data));
        }
        Ok(inputs)
    }

    fn origin(&self) -> SyntheticOrigin {
        SyntheticOrigin {
            world: self.sealed.commitment().digest(),
            renderer: RendererVersion(self.mirror.id().digest()),
            run_namespace: episode(Purpose::Discovery).namespace,
        }
    }

    fn commitment(&self) -> Probe<Value> {
        let grant = self.owner.grant(person(2), Role::Scorer);
        let key = checked("scorer", self.owner.open(&grant, &self.sealed))?;
        let (again, replay) = setup(&self.mirror);
        let (other, changed) = draw_family(&self.mirror, Mini::new(hazard(Some(7))));
        let altered = checked(
            "perturbed scorer",
            other.open(&other.grant(person(2), Role::Scorer), &changed),
        )?;
        let hazard_id = |answer: &AnswerKey<'_>| {
            let card = answer.hazard.ok_or("empty hazard slot")?;
            checked("hazard card", card.commitment())
        };
        let equal_inputs = key.roots.truth == altered.roots.truth
            && key.roots.observations == altered.roots.observations
            && key.roots.namespace == altered.roots.namespace;
        let covered = hazard_id(&key)? != hazard_id(&altered)?
            && key.roots.manifest != altered.roots.manifest
            && self.sealed.commitment() != changed.commitment();
        let foreign = matches!(again.open(&grant, &replay), Err(Denied::Access));
        let roles = [
            Role::Reader,
            actor(),
            Role::Regulator {
                filings: vec![d(3)],
                capability: d(4),
            },
            Role::Critic {
                summaries: vec![d(5)],
            },
            Role::Learner {
                targets: vec![d(6)],
            },
            Role::PrivilegedOracle,
            Role::PrivilegedFoil,
            Role::Kernel,
        ];
        let refused = roles
            .into_iter()
            .map(|role| self.owner.grant(person(1), role))
            .filter(|to| matches!(self.owner.open(to, &self.sealed), Err(Denied::Access)))
            .count();
        Ok(
            json!({"scorer_opened":true,"replayed":self.sealed.commitment()==replay.commitment(),
            "hazard_covered":covered,"other_inputs_equal":equal_inputs,"foreign_refused":foreign,
            "non_scorers_refused":refused}),
        )
    }

    fn render(&self) -> Probe<Value> {
        let pins: BTreeMap<Series, Digest> = checked(
            "Shortline answers",
            serde_json::from_str(include_str!(
                "../../crates/frr-gen/cards/operators/shortline_batches.json"
            )),
        )?;
        let mut episode = self.begin(&self.owner, &self.sealed)?;
        let prefix = checked(
            "report frame",
            episode.commit(episode.prefix(), CUT, &self.frame(false)?),
        )?;
        let mut batches = Vec::new();
        let mut named = BTreeSet::new();
        let mut matched = 0;
        let mut synthetic = 0;
        for (s, rule) in &self.series {
            let batch = checked(
                "release",
                episode.render(rule.operator, window(CUT), prefix),
            )?;
            checked("batch framing", batch.validate())?;
            let meta = batch.manifest();
            if batch.rule() == rule
                && rule.validate().is_ok()
                && meta.committed_prefix == prefix.digest()
                && meta.release.window == window(CUT)
            {
                named.insert(rule.operator);
            }
            let reference = pins.get(s).ok_or("missing fixture pin")?;
            matched += usize::from(batch.digest() == *reference);
            let origin = batch.origin() == self.origin()
                && meta.purpose == Purpose::Discovery
                && meta.unverified.iter().any(|f| f.starts_with("OPEN-GEN-2"));
            synthetic += usize::from(origin);
            batches.push(json!({"series":s,"operator":batch.rule().operator.digest(),
                "digest":batch.digest(),"expected":reference,"synthetic":origin,
                "rows":batch.rows().len(),"release":meta.release}));
        }
        Ok(
            json!({"batches":batches,"named":named.len(),"synthetic_batches":synthetic,
            "matching":matched,"pinned":pins.len(),"complete":episode.next_release().is_none(),
            "renderer":self.mirror.id().digest(),"prefix":prefix.digest()}),
        )
    }

    fn report(&self, case: &str) -> Probe<Value> {
        let mut row = match case {
            "world_commitment" => self.commitment()?,
            "render" => self.render()?,
            "actor_fetch_truth" => self.actor_fetch(),
            "twin_bytes" => self.twins()?,
            "render_future" => self.future()?,
            "admit_synthetic_origin" => self.admit()?,
            _ => return Err(format!("unknown case {case}")),
        };
        row["world"] = json!(self.sealed.commitment().digest());
        row["synthetic"] = json!(true);
        row["case"] = json!(case);
        Ok(row)
    }
}

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [case, flag, path] = args.as_slice() else {
        eprintln!("expected CASE --report PATH");
        return ExitCode::from(4);
    };
    if flag != "--report"
        || !matches!(
            case.as_str(),
            "world_commitment"
                | "render"
                | "actor_fetch_truth"
                | "twin_bytes"
                | "render_future"
                | "admit_synthetic_origin"
        )
    {
        return ExitCode::from(4);
    }
    let result = Shortline::new().and_then(|world| world.report(case));
    let (record, code) = match result {
        Ok(r) => (r, 0),
        Err(reason) => (json!({"case":case, "first_mismatch":reason}), 2),
    };
    if let Err(e) = File::create_new(path).and_then(|mut f| writeln!(f, "{record}")) {
        eprintln!("cannot write {path}: {e}");
        return ExitCode::from(3);
    }
    ExitCode::from(code)
}
