//! Stand-alone WP-10 reference controls. This test target has no yard edge.
#[path = "support/queue.rs"]
mod queue;

use frr_harness::tier::{Agreement, TaId, run_paired};
use queue::{COUNT, DAY, DURATION, Design, Metric, Reference, Scores, Service};

#[test]
fn residual_work_known_answer() {
    let mut q = Reference::new(2);
    let waits =
        [(0, 9), (0, 5), (1, 12), (2, 3), (5, 1), (15, 4), (22, 1)].map(|(at, s)| q.wait(at, s));
    assert_eq!(waits, [0, 0, 4, 7, 7, 0, 0]);
    eprintln!("two-server residual work, ties and idle gap {waits:?}");
}

#[test]
fn paired_runner_preserves_roster_and_rejects_lost_waits() {
    let design = Design {
        name: "reference-control",
        servers: 1,
        per_day: 6,
        law: Service::TwoPoint,
    };
    let roster = design.freeze();
    assert!(roster.warmup >= (2 * DAY).max(20 * roster.reference_sojourn_ms));
    assert!(roster.duration >= DURATION.max(50 * roster.reference_sojourn_ms));
    let reference = roster.reference();
    assert_eq!(reference.rows.len(), COUNT);
    assert!(reference.rows.iter().any(|r| r.waiting_at_close != 0));
    let dropped = &reference.rows[1..];
    assert_eq!(
        roster.score(1, dropped.iter().copied()).unwrap_err(),
        "incomplete roster"
    );
    let mut rows = reference.rows.clone();
    rows.reverse();
    assert_eq!(
        roster.score(1, rows.clone()).unwrap().rows[0].address,
        reference.rows[0].address
    );
    assert_eq!(
        roster.score(0, rows.clone()).unwrap_err(),
        "wrong replication address"
    );
    rows[1].followed -= 1;
    assert_eq!(
        roster.score(1, rows.clone()).unwrap_err(),
        "incomplete follow-up"
    );
    rows[1] = rows[0];
    assert_eq!(roster.score(1, rows).unwrap_err(), "duplicate replication");
    let other = Design {
        law: Service::Exponential,
        ..design
    }
    .freeze()
    .reference();
    let report = run_paired(
        TaId::Ta4,
        Agreement {
            abs: 0.02,
            rel: 0.,
            min_share_permille: 1000,
        },
        &Scores("M/M/1", &other),
        &Scores("M/G/1", &reference),
        &[Metric::Seconds, Metric::Probability],
    )
    .unwrap();
    assert!(!report.passed);
    assert!(report.rows[0].lower.unwrap() > report.rows[0].higher.unwrap());
    eprintln!(
        "{COUNT} observations per arm, missing, duplicate, substituted or incomplete records rejected. {report:?}"
    );
}
