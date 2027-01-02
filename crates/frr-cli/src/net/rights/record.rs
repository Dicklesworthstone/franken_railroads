//! Serve one authenticated operating request. The projection identifies
//! track support. The answer and its inputs identify a separate artifact.
use super::{Emit, Input, Value, json, query, refuse, verb_mode};
use crate::{net::project, out::NetworkReceipt};
use frr_ingest::narn_set::Coherence;
use frr_net::{
    rights::{
        graph::Rule,
        view::{Answer, ReadFault, RightsRead},
    },
    schema::{Restriction, rights::EndpointPair},
};

fn endpoints(pair: EndpointPair) -> Value {
    json!({"origin":pair.origin.get().to_string(),"destination":pair.destination.get().to_string()})
}

fn rule(value: Rule) -> Value {
    match value {
        Rule::Determination(id) => json!({"determination":id.digest()}),
        Rule::Law(id, receipt) => json!({"law_version":id.get(),"receipt":receipt.0.to_string()}),
    }
}

fn answer(service: &Answer) -> Value {
    let mut data = query::answer(service);
    for (i, leg) in service.legs.iter().enumerate() {
        let row = &mut data["legs"][i];
        row["endpoints"] = endpoints(leg.from_to);
        row["rule"] = json!(leg.rule.map(rule));
        row["passage_mm"] = json!(leg.passage_length.map(|v| v.get()));
        row["haulage_cost_owner"] = json!(leg.haulage_cost_owner.map(|p| p.get()));
        row["restriction_digest"] = json!(Restriction::scope_digest(&leg.restrictions));
        row["endpoint_constraints"] = Value::Array(
            leg.endpoint_constraints
                .iter()
                .map(|c| {
                    json!({
                        "basis":format!("{:?}",c.basis),"endpoints":endpoints(c.endpoints),
                    })
                })
                .collect(),
        );
        row["interswitching"] = Value::Array(leg.interswitching.iter().map(|w|json!({
            "assessment":w.assessment,"right":w.right.get().to_string(),
            "point":w.point.get().to_string(),"holding_evidence":w.holding.evidence().digest(),
            "radius_mm":[w.radius.low.get(),w.radius.high.get()],
            "siding_radius_mm":[w.siding.radius.low.get(),w.siding.radius.high.get()],
            "track_mm":[w.siding.near.get(),w.siding.far.get()],"zone":format!("{:?}",w.zone),
            "order":w.order.as_ref().map(|o|o.evidence.digest()),
            "interchange_rule":rule(w.interchange_rule),"radial_rule":rule(w.radial_rule),"zone_rule":rule(w.zone_rule),
        })).collect());
    }
    data
}

fn read(reader: RightsRead<'_>) -> Result<Emit, u16> {
    let result = reader.read().map_err(|fault| match fault {
        ReadFault::Grant(e) | ReadFault::Projection(e) => e.code().raw(),
        ReadFault::Register(_) => 250,
    })?;
    let physical = &result.physical;
    let receipt = physical.receipt();
    let projection = receipt.digest();
    let before = receipt.twin_version;
    let after = reader.ledger.version();
    let req = reader.service;
    let p = reader.projector;
    let members = project::members(p).map_err(|e| e.code().raw())?;
    let support = match &p.pin.receipt.coherence {
        Coherence::Coherent { .. } => "Coherent",
        Coherence::StructuralOnly => "StructuralOnly",
        Coherence::Mixed { .. } => return Err(250),
    };
    let data = json!({
        "verb":"net.rights","op":"query","served":true,"admitted":true,"support":"BoundReleaseSet",
        "service":{
            "carrier":req.carrier.get(),"shipper":req.shipper.map(|s|s.get()),
            "traffic":req.traffic,"action":format!("{:?}",req.action),"endpoints":endpoints(req.endpoints),
            "budget":req.budget,"effective_ms":physical.at().get(),
            "end_exclusive_ms":physical.leg().map(|w|w.end().get()),
        },
        "as_of_ms":physical.as_of().cutoff().get(),"region":reader.projection.region.0,
        "release_set":p.pin.manifest.id().0,"members":members,"coherence":support,
        "before":{"seq":before.seq,"root":before.root},"after":{"seq":after.seq,"root":after.root},
        "graph_digest":physical.graph().digest(),"projection_receipt":projection,
        "merkle_root":receipt.merkle_root.to_string(),"admitted_inputs":receipt.admitted_inputs.0,
        "evidence_cut":receipt.evidence_cut.digest(),"attributions":result.taint.attribution(),
        "register_claims":result.claims.iter().map(|id|id.digest()).collect::<Vec<_>>(),
        "answer":answer(&result.answer),
    });
    let mut out = Emit::ok("frr.net.rights", data);
    out.network_read = Some((NetworkReceipt::Query(projection), before, after));
    Ok(out)
}

pub(in crate::net) fn serve(input: &Input<'_>, reader: RightsRead<'_>) -> Emit {
    let entry = input.entry();
    let fields = input.fields();
    if fields["op"] != "query" || !fields.as_object().is_some_and(|f| f.len() == 1) {
        return refuse(entry, None, 302, "outside the bound operating request");
    }
    match read(reader) {
        Ok(mut out) => {
            out.event = entry.event.clone();
            out.mode = verb_mode(entry);
            out
        }
        Err(code) => refuse(
            entry,
            Some("query"),
            code,
            "service unavailable for this register, grant and cut",
        ),
    }
}
