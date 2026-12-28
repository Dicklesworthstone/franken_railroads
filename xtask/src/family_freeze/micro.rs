//! Admission of the independent hand table. This indexes recorded cells.
//! World simulation and independent leaf scoring belong to BDX-0021.
use super::menus::MENUS;
use frr_core::Digest;
use serde::{Deserialize, Serialize};

pub const FIXTURE: &str = "fixtures/shortline/mini-micro-v1.json";
pub const CAPTURE: &str = "fixtures/shortline/mini-micro-v1-capture.md";
pub const FIXTURE_HASH: &str = "071b3a512f4f6b141eba2e1b6fb4c533533e978d58eabaa37274ccde153b4e32";
pub const CAPTURE_HASH: &str = "dc24e073daa75ece929e7f4992e41cf40111a41b586987298008f119ee587e7e";

#[derive(Deserialize)]
struct Table {
    crew_columns: [String; 4],
    leaves: [Row; 16],
    f01: Leaf,
    f02: Leaf,
    optimum: Leaf,
    gap_denominator_cents: i64,
}

#[derive(Deserialize)]
struct Row {
    quote: String,
    car: String,
    ev_cents: [i64; 4],
    failures: [String; 4],
}

#[derive(Deserialize)]
struct Leaf {
    quote: String,
    car: String,
    crew: String,
    ev_cents: i64,
    failure: String,
}

#[derive(Debug, Serialize)]
pub struct KnownAnswer {
    pub micro_fixture: Digest,
    pub capture_record: Digest,
    pub trajectories: usize,
    pub accepted: usize,
    pub optimum_cents: i64,
    pub f02_cents: i64,
    pub gap_denominator_cents: i64,
}

pub fn check(bytes: &[u8], capture: &[u8]) -> Result<KnownAnswer, &'static str> {
    let micro_fixture = Digest::hash(bytes);
    let capture_record = Digest::hash(capture);
    if micro_fixture.to_string() != FIXTURE_HASH || capture_record.to_string() != CAPTURE_HASH {
        return Err("changed mini hand scores or capture record");
    }
    let table: Table = serde_json::from_slice(bytes).map_err(|_| "invalid hand scores")?;
    if table.crew_columns != ["11", "12", "21", "22"] {
        return Err("unexpected mini board columns");
    }
    let mut accepted = 0;
    let mut best = None;
    for (i, row) in table.leaves.iter().enumerate() {
        if row.quote != MENUS[0][i / 4] || row.car != ["A", "B", "C", "D"][i % 4] {
            return Err("missing or reordered hand-score row");
        }
        for (failure, cash) in row.failures.iter().zip(row.ev_cents) {
            match failure.as_str() {
                "pass" => {
                    accepted += 1;
                    best = best.max(Some(cash));
                }
                "spot" | "pull" | "both" => (),
                _ => return Err("unknown micro contract outcome"),
            }
        }
    }
    for leaf in [&table.f01, &table.f02, &table.optimum] {
        let row = table
            .leaves
            .iter()
            .find(|r| r.quote == leaf.quote && r.car == leaf.car)
            .ok_or("missing named leaf")?;
        let j = table
            .crew_columns
            .iter()
            .position(|c| c == &leaf.crew)
            .ok_or("unknown crew turns")?;
        if row.failures[j] != leaf.failure || row.ev_cents[j] != leaf.ev_cents {
            return Err("named leaf disagrees with the hand table");
        }
    }
    let gap = table.optimum.ev_cents.checked_sub(table.f02.ev_cents);
    if table.f01.failure == "pass"
        || table.f02.failure != "pass"
        || table.optimum.failure != "pass"
        || best != Some(table.optimum.ev_cents)
        || gap != Some(table.gap_denominator_cents)
        || table.gap_denominator_cents <= 0
    {
        return Err("vacuous micro contract or inconsistent accepted gap");
    }
    Ok(KnownAnswer {
        micro_fixture,
        capture_record,
        trajectories: table.leaves.len() * table.crew_columns.len(),
        accepted,
        optimum_cents: table.optimum.ev_cents,
        f02_cents: table.f02.ev_cents,
        gap_denominator_cents: table.gap_denominator_cents,
    })
}
