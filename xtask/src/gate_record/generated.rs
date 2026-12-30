//! BD-0330. A family release is the three registered M1 cards, not a
//! wildcard over future generated worlds. Replay the indexed observations
//! before the launcher can use a Pass. No parser or Roadbed ledger here.
use super::{Decision, Evidence, Json, Rule, digest, evidence::Receipt, json, ledger};
use frr_core::Digest;
use std::collections::BTreeSet;

mod replay;

pub(super) const GATE: &str = "GATE-GEN-SEAL";
pub(super) const PROFILE: &str = "generated/M1";
pub(super) const RULE: Rule = Rule {
    gate: GATE,
    key: "generated",
    filer: "BD-0330",
    kind: "Integrity",
    owner: "sha256:5fd63599e15eee0cf04e8a148cd48170c187176aa9fe685afab6d7aa1d504251",
    owner_row: "| GATE-GEN-SEAL | **TARGET** · All access and topology admission fixtures pass, and each planted escape is detected. Report the exercised access paths and seed denominators. Each topology family is isolated and sealed by its own receipt before its first sealed run: BD-0330 files the generated family's, and BD-0084 the Roadbed-derived family's with BD-0067's `ProjectionReceipt` case (r7, DR EX-02; was \"Filed by BD-0084 as the seal and custody receipt before any sealed run\"); fail: no sealed run of that family (held register text adopted, r4) | Before M1 sealed runs |\n",
    criterion: "All access and topology admission fixtures pass, and each planted escape is detected. Report the exercised access paths and seed denominators.",
    judge,
};

macro_rules! card {
    ($id:literal, $file:literal) => {
        (
            concat!("gen:", $id, "/v1"),
            concat!("crates/frr-gen/cards/", $id, "-v1.toml"),
            include_bytes!(concat!("../../../crates/frr-gen/cards/", $id, "-v1.toml")).as_slice(),
            $file,
        )
    };
}

pub(super) const CARDS: [(&str, &str, &[u8], &str); 3] = [
    card!("shortline", "shortline_layout.json"),
    card!("shortline-mini", "mini_layout.json"),
    card!("hump-fixture", "hump_fixture.json"),
];

type Checked<T> = Result<T, &'static str>;
fn require(ok: bool, reason: &'static str) -> Checked<()> {
    ok.then_some(()).ok_or(reason)
}
fn hash(v: &Json) -> Checked<&str> {
    v.as_str()
        .filter(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                && s.bytes().any(|b| b != b'0')
        })
        .ok_or("missing content digest")
}
fn items(v: &Json) -> Checked<&[Json]> {
    v.as_array()
        .map(Vec::as_slice)
        .ok_or("missing observations")
}
fn bytes<'a>(r: &'a Receipt, suffix: &str) -> Checked<&'a [u8]> {
    let mut hits = r.artifacts.iter().filter(|(k, _)| k.ends_with(suffix));
    let (_, b) = hits.next().ok_or("missing producer artifact")?;
    require(hits.next().is_none(), "ambiguous producer artifact")?;
    Ok(b)
}
fn decode(data: &[u8]) -> Checked<Json> {
    serde_json::from_slice(data).map_err(|_| "malformed producer artifact")
}

// A declared test list alone is not evidence of an executed suite. Bind it
// to the transcript of this target at the cited revision.
fn suite<'a>(r: &'a Receipt, name: &str, count: usize) -> Checked<BTreeSet<&'a str>> {
    let mut transcripts = r.artifacts.iter().filter(|(k, _)| {
        k.rsplit('/')
            .next()
            .is_some_and(|n| n.starts_with("tests-") && n.ends_with(".txt"))
    });
    let (_, data) = transcripts.next().ok_or("missing unit transcript")?;
    let raw = std::str::from_utf8(data).map_err(|_| "invalid unit transcript")?;
    require(
        transcripts.next().is_none() && raw.lines().any(|l| l == r.field("commit")),
        "unit execution revision mismatch",
    )?;
    let marker = format!("Running tests/{name}.rs (");
    let (_, body) = raw
        .split_once(&marker)
        .ok_or("missing executed test suite")?;
    let target = body
        .split("Running tests/")
        .next()
        .ok_or("test case list")?;
    let names: BTreeSet<_> = target
        .lines()
        .filter_map(|l| l.strip_prefix("test ")?.strip_suffix(" ... ok"))
        .collect();
    require(
        names.len() == count
            && target.contains(&format!(
                "test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;"
            ))
            && names.iter().all(|&name| {
                items(&r.body["tests"]).is_ok_and(|rows| {
                    rows.iter()
                        .any(|t| t["name"] == name && t["verdict"] == "pass")
                })
            }),
        "incomplete producer test suite",
    )?;
    Ok(names)
}

fn card_proof(r: &Receipt, card: (&str, &str, &[u8], &str)) -> Checked<Json> {
    let (id, path, source, file) = card;
    require(
        r.field("kind") == "digest" && r.artifacts.get(path).is_some_and(|b| b == source),
        "world card changed or missing at its registered path",
    )?;
    let report = bytes(r, &format!("/{file}"))?;
    let v = decode(report)?;
    require(
        v["card"] == id
            && v["lineage"]["kind"] == "Generated"
            && v["reality"] == "synthetic"
            && v["claims"] == json!([])
            && v["seed"] == 42
            && v["built"] == true
            && v["status"] == "built"
            && v["world_commitment"] == v["world_digest"],
        "unsupported card observation",
    )?;
    // The world-card identity binds the scenario and FX path. A discovery
    // world's commitment additionally binds private evaluator material.
    // Recompute only the public identity. Never open that pool here.
    let public =
        frr_gen::generated::generate_world(&mut frr_gen::world::Evaluator::default(), id, 42)
            .map_err(|_| "cannot reproduce public card")?
            .report;
    let card = hash(&v["world_card_digest"])?;
    let world = hash(&v["world_digest"])?;
    // A legal route retry is part of a draw. Require every failed attempt
    // in order, followed by a successful attempt inside the registered cap.
    let registry: toml::Table = include_str!("../../../registries/generated_topology.toml")
        .parse()
        .map_err(|_| "generated topology registry")?;
    let policy = &registry["resample"];
    let failures = items(&v["failures"])?;
    require(
        v["resampling_rule"] == public.resampling_rule.to_string()
            && policy["rule"].as_str() == Some("retry-unauthorized-route-by-attempt/v1")
            && policy["attempts"]
                .as_integer()
                .is_some_and(|n| i64::try_from(failures.len()).is_ok_and(|k| k < n))
            && v["failed_generation_count"] == failures.len()
            && failures.iter().enumerate().all(|(i, f)| {
                f["attempt"] == i
                    && matches!(
                        f["cause"].as_str(),
                        Some("route/disconnected" | "route/outside-operating-permission")
                    )
            }),
        "invalid route resampling history",
    )?;
    require(
        card == public.world_card_digest.to_string()
            && v["fx_path_digest"] == public.fx_path_digest.to_string()
            && r.body["world_card_digest"] == card
            && r.body["world_digest"] == world
            && r.body["seed"] == 42,
        "world or card identity mismatch",
    )?;
    require(
        suite(r, "gen_world", 12)?.contains("clean_checkout_complete_cards")
            && suite(r, "physical_cards", 3)?.contains("card_digest_mismatch_refused"),
        "missing card control",
    )?;
    Ok(
        json!({"id":id,"seed":42,"source":digest(source),"report":digest(report),
        "world_card_digest":format!("blake3:{card}"),"world":format!("blake3:{world}"),
        "resampling_rule":v["resampling_rule"],"failed_attempts":failures,
        "receipt":r.path,"sha256":r.sha256}),
    )
}

fn inspect(receipts: &[Receipt]) -> Checked<(Json, Vec<String>)> {
    let locate = |bead: &str| receipts.iter().find(|r| r.field("bead") == bead);
    let iso = locate("BD-0329").ok_or("missing generated isolation (PO-GEN-1)")?;
    let disclosure =
        locate("BD-0083").ok_or("missing disclosure and draws (PO-GEN-3 to PO-GEN-6)")?;
    let commit = iso.field("commit");
    require(
        receipts.len() == CARDS.len() + 2
            && commit.len() == 40
            && receipts.iter().all(|r| r.field("commit") == commit),
        "need five CV-7 receipts at a single producer revision",
    )?;
    suite(iso, "isolation_generated", 12)?;
    require(
        suite(disclosure, "gen_disclosure_closure", 1)?.contains("closure_rule_34_bd0083"),
        "missing parser-free closure control",
    )?;
    let cases: BTreeSet<_> = suite(disclosure, "gen_disclosures", 21)?
        .into_iter()
        .chain(suite(disclosure, "draws", 14)?)
        .filter_map(|n| n.rsplit("::").next())
        .collect();
    let twins = replay::isolation(iso)?;
    let mut figures = json!({"seeds":{},"binaries":{},"admitted_operators":[]});
    let mut inputs = Vec::new();
    replay::case_bundle(disclosure, &mut figures, &mut inputs, &cases)?;
    let mut cards = Vec::new();
    let mut worlds: BTreeSet<_> = twins.iter().cloned().collect();
    for card in CARDS {
        let r = receipts
            .iter()
            .find(|r| r.field("bead") == "BD-0082" && r.field("card") == card.0)
            .ok_or("missing M1 world-card seal")?;
        let proof = card_proof(r, card)?;
        for key in ["world_card_digest", "source", "report"] {
            inputs.push(proof[key].as_str().ok_or("missing card input")?.to_owned());
        }
        require(
            worlds.insert(proof["world"].as_str().ok_or("world")?.to_owned()),
            "reused world commitment",
        )?;
        cards.push(proof);
    }
    inputs.extend(worlds.iter().cloned());
    let mut access = replay::WALLS.to_vec();
    access.extend([
        "fork",
        "twin_bytes",
        "cross_firm_delivery",
        "renamed_real_graph",
        "disclosures",
        "draws",
    ]);
    figures["seeds"]["layouts"] = json!([42]);
    figures["seeds"]["isolation"] = json!([{"card":CARDS[1].0,"seed":42,"worlds":twins}]);
    figures["seeds"]["unit_controls"] =
        json!([{"card":CARDS[1].0,"seed":42},{"card":CARDS[0].0,"seed":17}]);
    // Fixed public layout and fixture seeds, never scoring seeds.
    inputs.push(format!(
        "blake3:{}",
        Digest::hash(&serde_json::to_vec(&figures["seeds"]).map_err(|_| "seed encoding")?)
    ));
    for r in [iso, disclosure] {
        inputs.extend(r.artifacts.values().map(|data| digest(data)));
    }
    inputs.sort();
    inputs.dedup();
    figures["access_paths"] = json!(access);
    figures["cards"] = json!(cards);
    figures["worlds"] = json!(worlds);
    figures["fixtures"] = json!({"passed":9,"total":9});
    figures["escapes"] = json!({"detected":4,"planted":4});
    figures["binaries"]["isolation"] = json!("frr-gen/e2e_isolation");
    figures["binaries"]["cards"] = json!("xtask gen-world");
    Ok((figures, inputs))
}

fn judge(evidence: &mut Evidence) -> Decision {
    let mut d=Decision{verdict:"fail",reason:None,figures:vec![],measured:vec![],inputs:vec![],host:None,
        scope:PROFILE.to_owned(),summary:"Evidence does not establish isolation of the generated family. No sealed run may start.".to_owned()};
    if !evidence.unresolved.is_empty() || !evidence.invalid.is_empty() {
        d.reason = Some("invalid-evidence");
        return d;
    }
    match inspect(&evidence.receipts) {
        Err(reason) => d.reason = Some(reason),
        Ok((figures, inputs)) => {
            d.verdict = "pass";
            d.inputs = inputs;
            d.figures.push(figures);
            d.measured = vec![
                json!({"unit":"fixtures passed","value":"9","threshold":"9","comparator":"Eq"}),
                json!({"unit":"planted escapes detected","value":"4","threshold":"4","comparator":"Eq"}),
            ];
            d.summary="The six generated isolation steps and three disclosure and draw steps passed. All four planted faults failed at the specified observation. The denominator counts three layout commitments and two isolation twins. Unit controls and disclosure seeds are reported separately. Only the listed M1 cards are covered. All mirror versions remain discovery fixtures.".to_owned();
        }
    }
    d
}

pub(super) fn decorate(header: &mut Json, d: &Decision) {
    header["measured_by"] = json!("frr-gen generated isolation and disclosure tests");
    header["denominator"] = json!({"unit":"worlds","count":0,"dependence_unit":"world family"});
    if let Some(f) = d.figures.first() {
        header["generated"] = f.clone();
        header["denominator"]["count"] = json!(f["worlds"].as_array().map_or(0, Vec::len));
        header["denominator"]["seeds"] = f["seeds"].clone();
        header["denominator"]["access_paths"] = f["access_paths"].clone();
        header["execution"]["binary"] = f["binaries"].clone();
    }
}
