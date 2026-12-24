//! Synthetic prior tests. All thresholds come from the resolved stream.
mod common;
use common::*;
use frr_degrade::*;
use std::collections::BTreeSet;

fn reference(family: Family) -> CompiledPrior {
    let source = PRIOR_SOURCES.iter().find(|p| p.family == family).unwrap();
    source
        .compile(source.applies[0], Regime::Reference)
        .unwrap()
}

fn apply(
    law: &LoadedLaw<'_>,
    prior: &ConditionState,
    end: i64,
    values: &[i128],
    work: &[Inspection],
) -> ConditionStep {
    assert_eq!(values.len(), law.card().drivers.len());
    let exposure = ExposureSlice {
        installation: prior.cells[0].0,
        from: prior.as_of,
        to: event(end, 0),
        axes: law
            .card()
            .drivers
            .iter()
            .zip(values)
            .map(|(d, &n)| (d.quantity, n))
            .collect(),
    };
    law.advance(prior, &exposure, work, &law.successors(prior).unwrap())
        .unwrap()
}

fn start(law: &LoadedLaw<'_>, cell: u32) -> ConditionState {
    law.initial(event(0, 0), ConditionCellId(cell)).unwrap()
}

fn split(law: &LoadedLaw<'_>, initial: &ConditionState, inspect: bool) -> ConditionState {
    let cut = initial.thresholds[0].threshold / 3;
    let work = [Inspection {
        effect: Effect::Inspect,
        target: installation(1),
        at: event(cut as i64, 0),
    }];
    let prefix = apply(
        law,
        initial,
        cut as i64,
        &[cut],
        if inspect { &work } else { &[] },
    );
    assert!(prefix.findings.is_empty());
    assert_eq!(prefix.next.thresholds[0].draw, initial.thresholds[0].draw);
    assert_eq!(
        prefix.next.thresholds[0].threshold,
        initial.thresholds[0].threshold
    );
    prefix.next
}

fn continue_to(law: &LoadedLaw<'_>, state: &ConditionState, kg: i128) -> ConditionStep {
    let amount = kg - i128::from(state.as_of.t.get());
    apply(law, state, kg as i64, &[amount], &[])
}

#[test]
fn latent_threshold_stable_under_partition() {
    let prior = reference(Family::RailIntegrity);
    let q = query(&prior, Timing::Uniform);
    let law = prior.load(&q, None).unwrap();
    let initial = start(&law, 0);
    let life = initial.thresholds[0].threshold;
    // The supported trajectory is one kg per millisecond. Report just
    // before the draw, exactly at it, and after restarting at an earlier cut.
    assert!(continue_to(&law, &initial, life - 1).findings.is_empty());
    let expected = continue_to(&law, &initial, life);
    // Independent v1 counter expansion and inverse CDF, seed 42,
    // installation 1, ordinals zero and one.
    assert_eq!(life, 26_950_436_462);
    assert_eq!(expected.next.thresholds[0].threshold, 36_399_460_141);
    assert_eq!(expected.findings.len(), 1);
    assert_eq!(expected.findings[0].at, Tick::new(life as i64));
    assert_eq!(expected.next.thresholds[0].draw, law.address(1).unwrap());
    assert_eq!(expected.next.thresholds[0].accrued, 0);
    let prefix = split(&law, &initial, false);
    let checked = law
        .restore(prefix.clone(), law.checkpoint(&prefix).unwrap())
        .unwrap();
    let inspected = split(&law, &initial, true);
    // An administrative remap leaves the installed item in place. The
    // owner and scope may change, neither enters the physical draw address.
    let mut revised = q.clone();
    revised.asset = asset(12);
    revised.scope = WorkScopeRef::new_checked(hash(4));
    let remapped = prior.load(&revised, None).unwrap();
    for (kind, active, state) in [
        ("checkpoint", &law, &checked),
        ("no information", &law, &inspected),
        ("remap", &remapped, &prefix),
    ] {
        let tail = continue_to(active, state, life);
        assert_eq!(
            tail.next, expected.next,
            "{kind} changed lifetime or draw address"
        );
        assert_eq!(
            tail.findings, expected.findings,
            "{kind} moved the crossing"
        );
        assert_eq!(
            state.thresholds[0].accrued + tail.hazards[0].1,
            expected.hazards[0].1
        );
    }
    let extra = continue_to(&law, &prefix, life + 5);
    assert_eq!(extra.findings, expected.findings);
    assert_eq!(extra.next.thresholds[0].accrued, 5);
    eprintln!(
        "three cuts agree with uninterrupted first crossing at {life}ms, successor {:?}",
        expected.next.thresholds[0].draw
    );
}

#[test]
fn redraw_per_advance_mutant_fails() {
    let prior = reference(Family::RailIntegrity);
    let law = prior.load(&query(&prior, Timing::Uniform), None).unwrap();
    let initial = start(&law, 0);
    let end = initial.thresholds[0].threshold;
    let full = continue_to(&law, &initial, end);
    let mut mutant = split(&law, &initial, true);
    let correct = continue_to(&law, &mutant, end);
    assert_eq!(correct.findings, full.findings);
    // Plant a fresh, real stream quantile on the second call, retaining
    // even the correct accrued mass and key. Detect it by event time alone.
    let redrawn = full.next.thresholds[0].threshold;
    assert_ne!(redrawn, end);
    mutant.thresholds[0].threshold = redrawn;
    let wrong = continue_to(&law, &mutant, end);
    assert_ne!(
        wrong.findings.first().map(|f| f.at),
        full.findings.first().map(|f| f.at)
    );
    eprintln!("redraw {redrawn} after a split instead of {end} changed first supported tick");
}

#[test]
fn wear_removes_crack_depth() {
    let prior = reference(Family::WearAndRcf);
    let law = prior
        .load(&query(&prior, Timing::AtomicAtEnd), None)
        .unwrap();
    let original = start(&law, 180);
    let step = apply(&law, &original, 10, &[4, 20, 70], &[]);
    assert_eq!(step.next.cells[0].1.0, 130);
    assert_eq!(step.next.thresholds[0].accrued, 4);
    assert_eq!(
        step.findings[0].cause,
        Outcome::Surface {
            growth_um: 20,
            removed_um: 70
        }
    );
    let clamped = step.next.cells[0].1.max(original.cells[0].1);
    assert_ne!(
        clamped,
        ConditionCellId(130),
        "global monotonicity must be detectable"
    );
    let grind = [Inspection {
        target: installation(1),
        effect: Effect::Grind100Um,
        at: event(20, 0),
    }];
    let ground = apply(&law, &step.next, 20, &[0, 0, 0], &grind);
    assert_eq!(ground.next.cells[0].1.0, 30);
    assert_eq!(ground.next.thresholds, step.next.thresholds);
    assert!(matches!(ground.findings[0].cause, Outcome::Work { .. }));
    let smooth = apply(&law, &ground.next, 30, &[6, 2, 70], &[]);
    assert_eq!(smooth.next.cells[0].1.0, 0);
    assert_eq!(smooth.next.thresholds[0].accrued, 10);
    eprintln!(
        "active crack depth 180 + 20 - 70 = 130µm, bounded grind to 30, then 0. Total passes 10"
    );
}

#[test]
fn repairs_are_typed_and_scoped() {
    let prior = reference(Family::TrackGeometry);
    let law = prior.load(&query(&prior, Timing::Uniform), None).unwrap();
    let state = start(&law, 3);
    let exposure = ExposureSlice {
        installation: installation(1),
        from: state.as_of,
        to: event(10, 0),
        axes: vec![(PASSED_KG, 3), (WET_MS, 5)],
    };
    let tamp = |target, effect, at| {
        law.advance(
            &state,
            &exposure,
            &[Inspection { target, effect, at }],
            &DrawKeys::default(),
        )
    };
    let result = tamp(installation(1), Effect::Tamp, event(10, 0)).unwrap();
    assert_eq!(result.next.cells[0].1.0, 2);
    assert_eq!(result.next.thresholds[0].accrued, 13);
    for (target, effect, at, axis) in [
        (installation(2), Effect::Tamp, event(10, 0), OBJECT),
        (installation(1), Effect::Grind100Um, event(10, 0), HISTORY),
        (installation(1), Effect::Tamp, event(9, 0), TIME),
    ] {
        assert_eq!(
            tamp(target, effect, at),
            Err(CardRefusal::OutsideValidity { axis })
        );
    }
    assert_eq!(state, start(&law, 3));
    eprintln!(
        "scoped tamp retains residual condition, wrong installation, category and date refused"
    );
}

// One representative epoch per family. Include mixed time and traffic,
// a bounded environmental dose, device time and a nonuniform load mix.
fn example(family: Family) -> (i64, Vec<i128>) {
    match family {
        Family::RailIntegrity => (10_000, vec![30_000_000_000]),
        Family::WearAndRcf => (10_000, vec![1_500_000, 0, 0]),
        Family::TiesAndTurnouts => (10_000_000_000, vec![10_000_000_000, 90_000_000]),
        Family::TrackGeometry => (10_000, vec![17_999_998_000, 1_000]),
        Family::ContinuousWeldedRail => (18_000_000, vec![180_000_000]),
        Family::Structures => (10_000, vec![2_500_000, 500_000]),
        Family::Wayside => (9_000_000_000, vec![9_000_000_000]),
        Family::Mechanical => (6_000_000_000, vec![5_400_000_000]),
    }
}

#[test]
fn kernel_rows_sum_to_scale() {
    let mut count = 0;
    for row in &PRIOR_SOURCES {
        for &kind in row.applies {
            let prior = row.compile(kind, Regime::Reference).unwrap();
            let q = query(&prior, Timing::Uniform);
            let law = prior.load(&q, None).unwrap();
            let grid = ConditionGrid {
                cells: (0..4).map(ConditionCellId).collect(),
                axes: prior.card.drivers.clone(),
            };
            let (epoch_ms, values) = example(row.family);
            let scenario = DriverScenario {
                axes: grid.axes.iter().copied().zip(values).collect(),
                epoch_ms,
            };
            let action = ActionSpec {
                kind: MowCategory::Inspection,
                scope: q.scope,
                reset: None,
            };
            let kernel = law.kernel(&grid, &scenario, &action).unwrap();
            let model = observation_model(row.family);
            assert_eq!(kernel.observation, model.reference());
            assert_eq!(kernel.weight_scale, 1_u64 << 32);
            assert_eq!(kernel.rows.len(), 4);
            for transition in &kernel.rows {
                let sum: u64 = transition.transitions.iter().map(|t| t.weight).sum();
                assert_eq!(sum, kernel.weight_scale);
                count += 1;
            }
            let mut short = kernel.clone();
            short.rows[3].transitions[0].weight -= 1;
            assert_eq!(
                short.validate(&grid),
                Err(CardRefusal::OutsideValidity { axis: WEIGHTS })
            );
            let predicted = kernel
                .belief(&grid, ConditionCellId(0), model, None)
                .unwrap();
            assert_eq!(predicted.denominator, kernel.weight_scale);
            let positive = kernel
                .belief(&grid, ConditionCellId(0), model, Some(true))
                .unwrap();
            if row.family != Family::WearAndRcf {
                assert_eq!(predicted.weights.len(), 2, "{:?}", row.family);
                assert_eq!(predicted.weights[1].next, ConditionCellId(1));
                assert!(
                    u128::from(positive.weights[1].weight) * u128::from(predicted.denominator)
                        > u128::from(predicted.weights[1].weight)
                            * u128::from(positive.denominator)
                );
                let exposure = ExposureSlice {
                    installation: q.installation,
                    from: event(0, 0),
                    to: event(epoch_ms, 0),
                    axes: scenario
                        .axes
                        .iter()
                        .map(|(axis, n)| (axis.quantity, *n))
                        .collect(),
                };
                let rates = law.risk(&start(&law, 0), &exposure).unwrap();
                assert_eq!(rates.unit, PPB);
                assert_eq!(
                    rates.per_mechanism[0].1,
                    (i128::from(predicted.weights[1].weight) * 1_000_000_000) >> 32
                );
            }
            if row.family == Family::RailIntegrity {
                // Independently test the CDF boundary against the forward quantile.
                let last = predicted.weights[1].weight - 1;
                assert!(prior.quantiles().sample(last as u32).unwrap() <= 30_000_000_000);
                assert!(prior.quantiles().sample((last + 1) as u32).unwrap() > 30_000_000_000);
                let repair = ActionSpec {
                    kind: MowCategory::Rail,
                    reset: Some(ConditionCellId(0)),
                    ..action
                };
                let repaired = law.kernel(&grid, &scenario, &repair).unwrap();
                for r in repaired.rows {
                    assert_eq!(
                        r.transitions,
                        vec![KernelCell {
                            next: ConditionCellId(0),
                            weight: 1_u64 << 32
                        }]
                    );
                }
            }
        }
    }
    assert_eq!(count, 80);
    eprintln!(
        "20 material-specific kernels × 4 rows each. Short weights rejected, conditional observations and risk checked."
    );
}

#[test]
fn default_prior_label_present() {
    let mut versions = BTreeSet::new();
    let mut families = BTreeSet::new();
    for row in &PRIOR_SOURCES {
        assert!(families.insert(row.family as u16));
        for &kind in row.applies {
            for regime in [Regime::Reference, Regime::Adverse] {
                let prior = row.compile(kind, regime).unwrap();
                let card = &prior.card;
                assert_eq!(prior.source().role, CalibrationRole::DefaultEmpiricalPrior);
                assert!(prior.source().provenance.contains("HYPOTHESIS"));
                assert!(!row.state.is_empty() && !row.missing_uncertainty.is_empty());
                assert_eq!(card.population_anchor, None);
                assert_eq!(card.physics, None);
                assert!(!card.drivers.is_empty());
                assert!(versions.insert(card.version));
                assert_eq!(&row.compile(kind, regime).unwrap().card, card);
                let mut q = query(&prior, Timing::Uniform);
                q.regime = regime;
                assert_eq!(
                    prior.load(&q, None).unwrap().receipt().selected,
                    card.version
                );
                eprintln!(
                    "default prior {:?}/{kind:?}/{regime:?} v{} {}",
                    row.family, row.revision, card.version
                );
            }
        }
    }
    assert_eq!(families.len(), 8);
    assert_eq!(versions.len(), 40);
}

#[test]
fn physics_link_refused_at_m1() {
    let mut prior = reference(Family::RailIntegrity);
    let q = query(&prior, Timing::Uniform);
    prior.card.physics = Some(AdmittedSurfaceRef(hash(123)));
    assert_eq!(
        prior.load(&q, None).unwrap_err().reason,
        CardRefusal::Unadmitted(hash(123))
    );
    prior.card.physics = None;
    prior.card.parameters.values[0].1 += 1;
    assert_eq!(
        prior.load(&q, None).unwrap_err().reason,
        CardRefusal::Unadmitted(q.version)
    );
    eprintln!("physics and a changed coefficient under the old content identity both refused");
}

#[test]
fn out_of_support_refused_by_name() {
    let prior = reference(Family::RailIntegrity);
    let alternate = prior
        .source()
        .compile(AssetKind::Rail, Regime::Adverse)
        .unwrap();
    let mut q = query(&prior, Timing::Uniform);
    q.drivers[0].1 = 100_000_000_001;
    let refused = prior.load(&q, None).unwrap_err();
    assert_eq!(refused.requested, q.version);
    assert_eq!(
        refused.reason,
        CardRefusal::OutsideValidity { axis: PASSED_KG }
    );
    assert_eq!(refused.fallback, None);
    q.drivers[0].1 = 1;
    q.regime = Regime::Adverse;
    let outside = CardRefusal::OutsideValidity { axis: REGIME };
    assert_eq!(prior.load(&q, None).unwrap_err().reason, outside);
    let fallback = Some((&alternate, alternate.card.version));
    let law = prior.load(&q, fallback).unwrap();
    assert_eq!(
        law.receipt(),
        LoadReceipt {
            requested: q.version,
            selected: alternate.card.version,
            fallback_reason: Some(outside)
        }
    );
    assert_ne!(law.card().version, prior.card.version);
    assert!(start(&law, 0).thresholds[0].threshold < 20_000_000_000);
    let drift = prior.load(&q, Some((&alternate, hash(9)))).unwrap_err();
    assert_eq!(
        drift.fallback,
        Some((hash(9), CardRefusal::Unadmitted(hash(9))))
    );
    q.regime = Regime::Reference;
    q.history = History::Unknown;
    assert_eq!(
        prior.load(&q, None).unwrap_err().reason,
        CardRefusal::OutsideValidity { axis: HISTORY }
    );
    q.version = hash(11);
    assert_eq!(
        prior.load(&q, fallback).unwrap_err().reason,
        CardRefusal::Unadmitted(hash(11))
    );
    eprintln!(
        "outside {refused:?}, pinned adverse fallback {:?}, history and version refused",
        law.receipt()
    );
}

#[test]
fn fallback_preserves_both_pins_and_causes() {
    let prior = reference(Family::RailIntegrity);
    let alternate = prior
        .source()
        .compile(AssetKind::Rail, Regime::Adverse)
        .unwrap();
    let wrong_asset = prior
        .source()
        .compile(AssetKind::Weld, Regime::Adverse)
        .unwrap();
    let wrong_family = reference(Family::WearAndRcf);
    let mut q = query(&prior, Timing::Uniform);
    q.regime = Regime::Adverse;
    let bad_pin = hash(17);
    let wrong_object = CardRefusal::OutsideValidity { axis: OBJECT };
    for (other, pin, cause) in [
        (&wrong_asset, wrong_asset.card.version, wrong_object),
        (&wrong_family, wrong_family.card.version, wrong_object),
        (&alternate, bad_pin, CardRefusal::Unadmitted(bad_pin)),
    ] {
        let error = prior.load(&q, Some((other, pin))).unwrap_err();
        assert_eq!(
            *error,
            RefusedLoad {
                requested: prior.card.version,
                reason: CardRefusal::OutsideValidity { axis: REGIME },
                fallback: Some((pin, cause)),
            },
            "lost the primary refusal or misattributed fallback {pin}"
        );
    }
    let valid = Some((&alternate, alternate.card.version));
    let law = prior.load(&q, valid).unwrap();
    assert_eq!(law.receipt().selected, alternate.card.version);
    assert_eq!(start(&law, 0).cells[0].0, q.installation);

    // A valid alternative cannot repair the identity of a corrupt request.
    q.version = bad_pin;
    assert_eq!(
        *prior.load(&q, valid).unwrap_err(),
        RefusedLoad {
            requested: bad_pin,
            reason: CardRefusal::Unadmitted(bad_pin),
            fallback: None,
        }
    );
    eprintln!(
        "Both causes retained for wrong asset, family and pin. Only a pinned adverse variant loaded."
    );
}

#[test]
fn missing_driver_and_unit_mismatch_refused() {
    let prior = reference(Family::TiesAndTurnouts);
    let mut q = query(&prior, Timing::Uniform);
    let (mut tons, value) = q.drivers.pop().unwrap();
    assert_eq!(tons.unit, SHORT_TONS);
    assert_eq!(
        prior.load(&q, None).unwrap_err().reason,
        CardRefusal::MissingDriver(PASSED_SHORT_TONS)
    );
    tons.unit = METRIC_TONNES;
    q.drivers.push((tons, value));
    assert_eq!(
        prior.load(&q, None).unwrap_err().reason,
        CardRefusal::UnitMismatch
    );
    q.drivers[1].0.unit = SHORT_TONS;
    q.drivers.push(q.drivers[1]);
    assert_eq!(
        prior.load(&q, None).unwrap_err().reason,
        CardRefusal::OutsideValidity {
            axis: PASSED_SHORT_TONS
        }
    );
    eprintln!("absent traffic, metric tons under a short-ton axis and duplicate traffic refused");
}

fn epoch_hashes(worker_count: usize, restored: bool) -> Vec<(usize, ContentHash)> {
    std::thread::scope(|scope| {
        let mut workers = Vec::new();
        for worker in 0..worker_count {
            workers.push(scope.spawn(move || {
                let mut steps = Vec::new();
                for i in (worker..PRIOR_SOURCES.len()).step_by(worker_count) {
                    let row = &PRIOR_SOURCES[i];
                    let prior = reference(row.family);
                    let q = query(&prior, Timing::Uniform);
                    let law = prior.load(&q, None).unwrap();
                    let mut state = start(&law, 0);
                    let (epoch, values) = example(row.family);
                    for k in 1..=8 {
                        let step = if restored {
                            let checkpoint = law.checkpoint(&state).unwrap();
                            let new = row.compile(row.applies[0], Regime::Reference).unwrap();
                            let reopened = new.load(&q, None).unwrap();
                            let resumed = reopened.restore(state, checkpoint).unwrap();
                            apply(&reopened, &resumed, k * epoch, &values, &[])
                        } else {
                            apply(&law, &state, k * epoch, &values, &[])
                        };
                        steps.push((i * 8 + k as usize, step.digest()));
                        state = step.next;
                    }
                    // Reference calculation sums full quantiles in
                    // recurrence order until the 8-epoch budget runs out.
                    // It never partitions at epoch boundaries.
                    let expected: (u32, i128) = match row.family {
                        Family::RailIntegrity => (7, 20_243_373_988),
                        Family::WearAndRcf => (8, 539_671),
                        Family::TiesAndTurnouts => (7, 98_984_119_393),
                        Family::TrackGeometry => (8, 8_503_271_874),
                        Family::ContinuousWeldedRail => (7, 166_961_937),
                        Family::Structures => (8, 2_390_508),
                        Family::Wayside => (7, 10_115_454_457),
                        Family::Mechanical => (9, 724_870_379),
                    };
                    let clock = state.thresholds[0];
                    assert_eq!(
                        (clock.recurrence, clock.accrued),
                        expected,
                        "{:?}",
                        row.family
                    );
                }
                steps
            }));
        }
        let mut steps = Vec::new();
        for w in workers {
            steps.extend(w.join().unwrap());
        }
        steps.sort_unstable();
        steps
    })
}

#[test]
fn stepping_deterministic() {
    let expected = epoch_hashes(1, false);
    assert_eq!(expected.len(), 64);
    assert_eq!(
        expected.iter().map(|s| s.1).collect::<BTreeSet<_>>().len(),
        64
    );
    for workers in [1, 2, 8] {
        for restored in [false, true] {
            assert_eq!(
                epoch_hashes(workers, restored),
                expected,
                "{workers} workers, restore={restored}"
            );
        }
    }
    let prior = reference(Family::RailIntegrity);
    let law = prior.load(&query(&prior, Timing::Uniform), None).unwrap();
    let mut state = start(&law, 0);
    let pin = law.checkpoint(&state).unwrap();
    state.thresholds[0].accrued += 1;
    assert_eq!(law.restore(state, pin), Err(CardRefusal::Unadmitted(pin)));
    let mut q = query(&prior, Timing::Uniform);
    q.installation = installation(1_u64 << 48);
    assert_eq!(
        prior.load(&q, None).unwrap_err().reason,
        CardRefusal::OutsideValidity { axis: ADDRESS }
    );
    eprintln!(
        "64 step hashes, worker counts 1/2/8, fresh and restored. Drift and out-of-range ID refused."
    );
}

#[test]
fn atomic_crossing_and_wrong_successor() {
    let prior = reference(Family::RailIntegrity);
    let law = prior
        .load(&query(&prior, Timing::AtomicAtEnd), None)
        .unwrap();
    let state = start(&law, 0);
    let exposure = ExposureSlice {
        installation: installation(1),
        from: event(0, 0),
        to: event(10, 2),
        axes: vec![(PASSED_KG, state.thresholds[0].threshold)],
    };
    for keys in [
        vec![],
        vec![law.address(0).unwrap()],
        vec![law.address(2).unwrap()],
    ] {
        let err = law
            .advance::<Inspection>(&state, &exposure, &[], &DrawKeys { keys })
            .unwrap_err();
        assert_eq!(err, CardRefusal::OutsideValidity { axis: ADDRESS });
    }
    let step = law
        .advance::<Inspection>(&state, &exposure, &[], &law.successors(&state).unwrap())
        .unwrap();
    assert_eq!(step.findings[0].at, Tick::new(10));
    assert_eq!(step.next.thresholds[0].draw, law.address(1).unwrap());
    assert_eq!(step.next.thresholds[0].accrued, 0);
    eprintln!(
        "atomic crossing occurred only at the resolved event. Missing, old and skipped ordinals refused."
    );
}

#[test]
fn jointly_impossible_load_spectrum_refused() {
    let prior = reference(Family::Structures);
    let mut q = query(&prior, Timing::AtomicAtEnd);
    q.drivers[0].1 = 4;
    q.drivers[1].1 = 5;
    let invalid = CardRefusal::OutsideValidity {
        axis: HIGH_LOAD_CYCLES,
    };
    assert_eq!(prior.load(&q, None).unwrap_err().reason, invalid);
    q.drivers[1].1 = 4;
    let law = prior.load(&q, None).unwrap();
    let state = start(&law, 0);
    let step = apply(&law, &state, 1, &[4, 4], &[]);
    assert_eq!(step.next.thresholds[0].accrued, 32);
    let invalid_dose = ExposureSlice {
        installation: q.installation,
        from: state.as_of,
        to: event(1, 0),
        axes: vec![(AXLES, 4), (HIGH_LOAD_CYCLES, 5)],
    };
    assert_eq!(law.risk(&state, &invalid_dose), Err(invalid));
    eprintln!(
        "four high-load cycles among four axles accepted, five refused on load and evaluation"
    );
}
