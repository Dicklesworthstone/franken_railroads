//! Evaluator-only adapter for the pinned D0 Iowa inference card.
//! Neither the opening nor a successful draw qualifies a public claim.
#[path = "../../../fixtures/net/linkage/iowa_service.rs"]
mod iowa;

use super::{ExitCode, Options};
use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
};
use frr_gen::{
    generated::SCHEMA_VERSION,
    world::{DrawContext, Evaluator, Role, TopologySpec},
};
use frr_net_schema::opening::OpeningFault;
use serde_json::{Value, json};

pub(super) fn accepts(card: &str) -> bool {
    matches!(card, iowa::CARD | "roadbed-iowa/v1")
}

pub(super) fn build(store: &mut Evaluator, opt: &Options<'_>) -> Result<(Value, ExitCode), String> {
    let file = opt
        .opening
        .map(std::fs::read)
        .transpose()
        .map_err(|e| format!("Roadbed opening: {e}"))?;
    let bytes = file.as_deref().unwrap_or(iowa::OPENING);
    let mut report = json!({
        "schema_version":SCHEMA_VERSION,"card":iowa::CARD,"seed":opt.seed,
        "synthetic":true,"reality":"synthetic","audience":"evaluator",
        "opening_digest":Digest::hash(bytes),"pin":iowa::PIN,
    });
    let trial = match iowa::Trial::open(bytes, opt.missed) {
        Ok(trial) => trial,
        Err(fault) => {
            eprintln!("gen-world: Roadbed opening refused ({fault:?})");
            report["built"] = json!(false);
            report["status"] = json!("refused");
            report["refusal"] = json!({
                "reason":format!("{fault:?}"),
                "integrity_failure":fault==OpeningFault::GraphIntegrity,
            });
            return Ok((report, ExitCode::FAILURE));
        }
    };
    let world = trial
        .with_request(|request| {
            store.generate(
                request,
                &DrawContext::default(),
                Digest::hash(&opt.seed.to_be_bytes()),
            )
        })
        .map_err(|e| e.to_string())?;
    let scorer = store.grant(
        PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Human,
            registry_head: Digest::hash(b"gen-world:roadbed/evaluator"),
        },
        Role::Scorer,
    );
    let key = store
        .open(&scorer, &world)
        .map_err(|_| "Roadbed scorer denied")?;
    let receipt = key
        .topology
        .inherited
        .as_ref()
        .ok_or("missing inherited projection")?;
    let roots = key.roots.roadbed.ok_or("missing Roadbed commitments")?;
    let movements = key.movements.ok_or("missing movement truth")?;
    let TopologySpec::NarnInference { segmentation, .. } = &trial.spec.topology else {
        return Err("expected the Roadbed recipe".into());
    };
    report["built"] = json!(true);
    report["status"] = json!("built");
    report["world_digest"] = json!(world.commitment().digest());
    report["world_card_digest"] = json!(trial.spec.scenario_cards.digest());
    report["use_case"] = json!(trial.spec.use_case);
    report["lineage"] = json!({"kind":"RealAdjacency","projection":receipt.digest(),"segmentation":segmentation.digest()});
    report["junction"] = json!(if opt.missed { "missed" } else { "recorded" });
    report["roots"] = json!(roots);
    report["physical_graph"] = json!(key.topology.graph);
    report["truth_digest"] = json!(key.roots.truth);
    report["movement_table"] = json!(movements.digest().map_err(|e| e.to_string())?);
    report["movement_algorithm"] = json!(movements.algorithm());
    Ok((report, ExitCode::SUCCESS))
}
