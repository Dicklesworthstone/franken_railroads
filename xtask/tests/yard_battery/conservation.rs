//! PO-YARD-3. Compare the live inventory sampled at commits with an
//! independent sum over clipped visit intervals. Windows are [lo, hi).
use super::{fixtures::yards, stages::completed, steps::*};
use frr_harness::tier::{SteadyWindow, little_check};

type Visit = (i64, Option<i64>);
type Sample = (i64, i64);

#[derive(Debug, PartialEq)]
enum Drift {
    Balance,
    CarTime,
}

/// For a half-open event window, compare the inventory immediately
/// *before* each endpoint. A departure at hi is still in the final count.
fn check(samples: &[Sample], visits: &[Visit], lo: i64, hi: i64) -> Result<i128, Drift> {
    assert!(lo <= hi);
    assert!(samples.windows(2).all(|p| p[0].0 <= p[1].0));
    let start = samples.partition_point(|&(at, _)| at < lo);
    let initial = samples[..start].last().map_or(0, |&(_, n)| n);
    let (mut cursor, mut count, mut area) = (lo, initial, 0_i128);
    for &(at, next) in &samples[start..] {
        if at >= hi {
            break;
        }
        area += i128::from(at - cursor) * i128::from(count);
        count = next;
        cursor = at;
    }
    area += i128::from(hi - cursor) * i128::from(count);
    let mut net = 0;
    let mut clipped = 0_i128;
    for &(enter, leave) in visits {
        assert!(leave.is_none_or(|t| t >= enter));
        net += i64::from((lo..hi).contains(&enter));
        net -= i64::from(leave.is_some_and(|t| (lo..hi).contains(&t)));
        let end = leave.unwrap_or(hi).min(hi);
        clipped += i128::from((end - enter.max(lo)).max(0));
    }
    if count - initial != net {
        return Err(Drift::Balance);
    }
    reconcile(area, clipped)
}

fn reconcile(area: i128, clipped: i128) -> Result<i128, Drift> {
    if area == clipped {
        Ok(area)
    } else {
        Err(Drift::CarTime)
    }
}

#[test]
fn po_yard_3_balance() {
    for yard in yards() {
        let mut windows = 0;
        for seed in 0..12 {
            let run = completed(yard, seed);
            let visits: Vec<_> = run
                .visits
                .iter()
                .map(|v| {
                    assert_eq!(v.dwell.yard, yard.spec.id);
                    (v.dwell.arrive.get(), Some(v.dwell.depart.get()))
                })
                .collect();
            let mut edges = vec![-1];
            for &(t, _) in &run.inventory {
                edges.extend([t, t + 1]);
            }
            edges.sort_unstable();
            edges.dedup();
            for (i, &lo) in edges.iter().enumerate() {
                for &hi in &edges[i..] {
                    check(&run.inventory, &visits, lo, hi).unwrap_or_else(|err| {
                        panic!("{} seed {seed} [{lo}, {hi}): {err:?}", yard.name)
                    });
                    windows += 1;
                }
            }
        }
        eprintln!(
            "{}: balance and car-ms over {windows} commit-boundary windows",
            yard.name
        );
    }
}

#[test]
fn po_yard_3_clipped_car_time() {
    let visits = [
        (0, Some(20)),
        (10, Some(13)),
        (17, Some(25)),
        (20, Some(21)),
    ];
    let timeline = [
        (0, 1),
        (10, 2),
        (13, 1),
        (17, 2),
        (20, 1),
        (20, 2),
        (21, 1),
        (25, 0),
    ];
    assert_eq!(check(&timeline, &visits, 10, 20), Ok(10 + 3 + 3));
    assert_eq!(check(&timeline, &visits, 20, 21), Ok(2));
    let mut early = timeline;
    early[3].0 -= 1;
    assert_eq!(check(&early, &visits, 10, 20), Err(Drift::CarTime));

    // Exact second-aligned steady control. The Little diagnostic is never
    // used as a substitute for either finite-window equality.
    let hour = 3_600;
    let lo = 48 * hour;
    let hi = lo + 168 * hour;
    let intervals: Vec<_> = (lo..hi)
        .step_by(hour as usize)
        .map(|t| (t, Some(t + hour)))
        .collect();
    let counts: Vec<_> = intervals
        .iter()
        .flat_map(|&(t, end)| [(t, 1), (end.unwrap(), 0)])
        .collect();
    let car_s = check(&counts, &intervals, lo, hi)
        .unwrap()
        .try_into()
        .unwrap();
    let window = SteadyWindow {
        warmup_s: lo as u64,
        duration_s: (hi - lo) as u64,
        mean_sojourn_s: hour as u64,
        inventory_car_s: car_s,
        interior_car_s: intervals.len() as u64 * hour as u64,
        boundary_car_s: 0,
    };
    let diagnostic = little_check(&window);
    assert!(diagnostic.exact_witness && diagnostic.eligible);
    assert!(
        !little_check(&SteadyWindow {
            warmup_s: 0,
            ..window
        })
        .eligible
    );
    eprintln!(
        "16 + 2 clipped car-ms, early movement refused. TA-6 eligible diagnostic {diagnostic:?}"
    );
}

#[test]
fn po_yard_3_long_carry_in() {
    let counts = [(0, 1), (51, 2), (54, 1), (1_000_000, 0)];
    let visits = [(0, Some(1_000_000)), (51, Some(54))];
    assert_eq!(check(&counts, &visits, 50, 60), Ok(13));
    assert_eq!(check(&counts, &visits[1..], 50, 60), Err(Drift::CarTime));
    eprintln!("Equal endpoint counts conceal 10 of 13 car-ms if carry-in is lost");
}

#[test]
fn po_yard_3_open_arrival() {
    for yard in yards() {
        let mut desk = Desk::new(yard.spec.clone());
        let train = desk.approach(3, &[(17, 20_000)]);
        let receipt = desk.receive(train, track(1), 20, 61);
        let visits = [(20, None)];
        let close = 70;
        desk.advance(&receipt);
        assert_eq!(check(&desk.inventory, &visits, 0, close), Ok(50));
        assert_eq!(check(&desk.inventory, &visits, 20, close), Ok(50));
        assert_eq!(check(&desk.inventory, &visits, 0, 20), Ok(0));
        // The inspection is a real later commit. Extending the integral
        // to that commit would leak time across the window boundary.
        let after = next(&receipt).0.t.get();
        assert!(after > close);
        let over = check(&desk.inventory, &visits, 0, after).unwrap();
        assert_eq!(reconcile(over, 50), Err(Drift::CarTime));
        eprintln!(
            "{}: open visit clipped at {close} instead of {after}",
            yard.name
        );
    }
}

#[test]
fn po_yard_3_empty_window() {
    assert_eq!(check(&[], &[], 0, 100), Ok(0));
    assert_eq!(check(&[(1, 1)], &[(1, None)], 1, 1), Ok(0));
    assert_eq!(check(&[(1, 1)], &[(1, None)], 2, 2), Ok(0));
    eprintln!("Empty yard, zero width on and after arrival all yield zero car-time");
}

#[test]
fn po_yard_3_leak_1e5_caught() {
    for yard in yards() {
        // Time-shift a real one-car visit. One receipt and one exit
        // per visit, including the very last exit in the denominator.
        let run = completed(yard, 0);
        let dwell = &run.visits[0].dwell;
        let duration = dwell.depart.get() - dwell.arrive.get();
        let spacing = duration + 1;
        let mut counts = Vec::with_capacity(100_000);
        let mut visits = Vec::with_capacity(50_000);
        for i in 0..50_000 {
            let enter = i * spacing;
            visits.push((enter, Some(enter + duration)));
            counts.extend([(enter, 1), (enter + duration, 0)]);
        }
        let hi = 50_000 * spacing;
        assert_eq!(counts.len(), 100_000);
        assert_eq!(
            check(&counts, &visits, 0, hi),
            Ok(50_000 * i128::from(duration))
        );
        counts.last_mut().unwrap().1 = 1;
        assert_eq!(check(&counts, &visits, 0, hi), Err(Drift::Balance));
        eprintln!(
            "{}: one retained car at event 100000 caught by exact balance",
            yard.name
        );
    }
}
