//! BD-0085.3 runner operations. Each process consumes the original binary
//! and the pin from the compile step, never a regenerated substitute.
use super::{Blake3, Scenario, TEDB, compile, controls, create, verify};
use frr_micro::table::{RunTimeTable, TableLoadRefusal, load_pinned_table};
use serde_json::{Value, json};
use std::{fs, path::Path};

const TABLE: &str = "sl1-t2a.bin";

fn changed_card() -> Result<String, String> {
    let changed = TEDB.replacen("rail_power_w = 2000000", "rail_power_w = 1000000", 1);
    if changed.len() != TEDB.len()
        || changed
            .bytes()
            .zip(TEDB.bytes())
            .filter(|(a, b)| a != b)
            .count()
            != 1
    {
        return Err("SL1 one-byte power change no longer matches the committed card".into());
    }
    Ok(changed)
}

fn original(s: &Scenario, dir: &Path) -> Result<(Vec<u8>, RunTimeTable), String> {
    let read = |file: &str| fs::read(dir.join(file)).map_err(|e| format!("{file}: {e}"));
    let report: Value =
        serde_json::from_slice(&read("compile.json")?).map_err(|e| e.to_string())?;
    let pin = serde_json::from_value(report["output_digest"].clone()).map_err(|e| e.to_string())?;
    let bytes = read(TABLE)?;
    let table = load_pinned_table(
        &bytes,
        pin,
        &s.world_cards,
        s.rail.profile_digest(),
        &s.store(),
    )
    .map_err(|e| e.to_string())?;
    Ok((bytes, table))
}

// The two negative controls exercise the same loader and report its
// *actual* response. The runner checks the required variant and number.
fn binding(s: &Scenario, bytes: &[u8], pin: Blake3, step: &str) -> Result<Value, String> {
    let mut cards = s.world_cards;
    let mut store = s.store();
    let changed = changed_card()?;
    if matches!(step, "substitute" | "both") {
        store.insert(cards[1], changed.as_bytes().to_vec());
    }
    if matches!(step, "world" | "both") {
        cards[1] = Blake3::hash(changed.as_bytes());
    }
    let result = load_pinned_table(bytes, pin, &cards, s.rail.profile_digest(), &store);
    let err = result.err();
    let status = match &err {
        None => "loaded",
        Some(TableLoadRefusal::CardDigestMismatch { card }) if *card == s.world_cards[1] => {
            "CardDigestMismatch"
        }
        Some(TableLoadRefusal::ManifestNotWorldCards { manifest, world })
            if manifest == &s.world_cards && world == &cards =>
        {
            "ManifestNotWorldCards"
        }
        Some(other) => return Err(format!("unexpected SL1 load failure: {other}")),
    };
    Ok(
        json!({"output_digest":pin, "status":status, "refusal_code":err.map(|e| e.code().raw()),
              "card":s.world_cards[1],"world_card":cards[1]}),
    )
}

fn inspect(s: &Scenario, step: &str, dir: &Path) -> Result<(&'static str, Value), String> {
    let (bytes, table) = original(s, dir)?;
    let pin = table.digest;
    match step {
        "recompile" => {
            let next = compile(s, TEDB)?;
            verify(s, &next)?;
            Ok((
                "recompile",
                json!({"output_digest":next.table.digest, "original":pin,
                "same_bytes":next.bytes == bytes}),
            ))
        }
        "change" | "unchanged" => {
            let changed = changed_card()?;
            let tedb = if step == "change" {
                changed.as_str()
            } else {
                TEDB
            };
            let next = compile(s, tedb)?;
            let different_runs = table
                .rows
                .iter()
                .zip(&next.table.rows)
                .filter(|(a, b)| a != b)
                .count();
            Ok((
                "change",
                json!({"output_digest":next.table.digest, "original":pin,
                "card":next.table.producer.cards[1], "original_card":s.world_cards[1],
                "different_runs":different_runs}),
            ))
        }
        "substitute" | "clean" => Ok(("substitute", binding(s, &bytes, pin, step)?)),
        "world" | "both" => Ok(("world", binding(s, &bytes, pin, step)?)),
        "tonnage" => {
            let mut report = controls(&table)?;
            report["output_digest"] = json!(pin);
            Ok(("tonnage", report))
        }
        _ => Err(format!("unknown SL1 probe {step}")),
    }
}

pub(super) fn run(s: &Scenario, step: &str, dir: &Path) -> Result<Value, String> {
    let (name, mut report) = match step {
        "cards" => (
            "cards",
            json!({"world":s.world, "davis":s.world_cards[0],
            "tedb":s.world_cards[1], "profile":s.world_cards[2]}),
        ),
        "compile" => {
            let c = compile(s, TEDB)?;
            verify(s, &c)?;
            create(&dir.join(TABLE), &c.bytes)?;
            ("compile", c.manifest)
        }
        _ => inspect(s, step, dir)?,
    };
    report["bead"] = json!("BD-0085.3");
    report["claim_type"] = json!("TARGET");
    report["reality"] = json!("no-claim");
    let bytes = serde_json::to_vec(&report).map_err(|e| e.to_string())?;
    create(&dir.join(format!("{name}.json")), &bytes)?;
    Ok(report)
}
