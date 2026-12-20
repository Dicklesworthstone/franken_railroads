//! BDX-0080. A hypothetical out-and-back on supplied structural links.
//! The two runs share car IDs. Payload changes only during destination dwell.
//! All train timings are proxies. No carrier or operating authority is inferred.
use crate::dispatch_freight::run_scenario_command;
use frr_core::{
    ContentHash,
    key::{EntityKey, EntityKindRegistry, RailroadId, Sha256, SnapshotId, UnitId},
    quantity::{Kg, Mm},
    time::{ScenarioEpoch, Tick, UtcMillis},
};
use frr_kernel::{
    entity::{Car, Consist, EntityRoster},
    movement::{MovementReplay, MovementScript, RunStep, TrackResource, TrainRun},
};
use frr_net_schema::{
    AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256 as Hasher};
use std::{collections::BTreeSet, process::ExitCode};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Link {
    arc: u32,
    from: u64,
    to: u64,
    mm: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    schema: String,
    reference: String,
    links: Vec<Link>,
    cars: u32,
    length_mm: u64,
    tare_kg: u64,
    payload_kg: u64,
    milli_mph: u32,
    destination_ms: u64,
    origin_ms: u64,
    expected_cycle_ms: u64,
}

const OVERFLOW: &str = "corridor time or distance overflow";

impl Scenario {
    // Round each cumulative head and tail position once, so splitting a link
    // never adds a millisecond of running time at every boundary.
    fn time(&self, mm: u64) -> Result<i64, String> {
        let ms = (u128::from(mm) * 3_600_000_000).div_ceil(u128::from(self.milli_mph) * 1_609_344);
        i64::try_from(ms).map_err(|_| OVERFLOW.into())
    }

    fn validate(&self) -> Result<(), String> {
        if self.schema != "frr.structural-cycle/v1" || self.reference.trim().is_empty() {
            return Err("missing scenario version or reference".into());
        }
        if !(1..=4096).contains(&self.links.len())
            || !(1..=500).contains(&self.cars)
            || self.length_mm == 0
            || self.tare_kg == 0
            || self.payload_kg == 0
            || self.milli_mph == 0
        {
            return Err("invalid corridor, consist or speed".into());
        }
        let mut ids = BTreeSet::new();
        let mut nodes = BTreeSet::from([self.links[0].from]);
        let mut at = self.links[0].from;
        for link in &self.links {
            if link.from != at || link.mm == 0 || !ids.insert(link.arc) || !nodes.insert(link.to) {
                return Err(format!("discontinuous, repeated or empty arc {}", link.arc));
            }
            at = link.to;
        }
        Ok(())
    }

    fn leg(
        &self,
        input: ContentHash,
        snapshot: SnapshotId,
        loaded: bool,
        start: i64,
    ) -> Result<(Value, i64), String> {
        let registry = EntityKindRegistry::built_in().map_err(|e| e.to_string())?;
        let entity = |kind, serial| -> Result<EntityKey, String> {
            EntityKey::new_checked(registry.kind(kind).map_err(|e| e.to_string())?, serial)
                .map_err(|e| e.to_string())
        };
        let train = entity(2, if loaded { 1 } else { 2 })?;
        let mut cars = Vec::new();
        for n in 1..=self.cars {
            cars.push(Car {
                key: entity(3, u64::from(n))?,
                tare: Kg::new(self.tare_kg),
                load: Kg::new(if loaded { self.payload_kg } else { 0 }),
                length: Mm::new(self.length_mm),
            });
        }
        let members: Vec<_> = cars.iter().map(|c| c.key).collect();
        let consist = Consist {
            train,
            cars: members.clone(),
        };
        let roster = EntityRoster::new(cars, [consist], []).map_err(|e| e.to_string())?;
        let tail = self
            .length_mm
            .checked_mul(self.cars.into())
            .ok_or(OVERFLOW)?;
        let tick = |mm| {
            start
                .checked_add(self.time(mm)?)
                .map(Tick::new)
                .ok_or_else(|| OVERFLOW.to_string())
        };
        let mut registry = LinkIdRegistry::default();
        let mut resources = Vec::new();
        let mut steps = Vec::new();
        let mut distance = 0_u64;
        for n in 0..self.links.len() {
            let l = &self.links[if loaded { n } else { self.links.len() - 1 - n }];
            let a = AnchorId::new(l.from.into());
            let b = AnchorId::new(l.to.into());
            let unit = UnitId::new_checked(l.arc);
            let length = Mm::new(l.mm);
            let birth = LinkBirthKey::generated(snapshot, a, b, l.arc.into(), Mm::ZERO, length)
                .map_err(|e| format!("link birth: {e:?}"))?;
            let link = LinkVersionRef {
                link: registry
                    .mint(&birth)
                    .map_err(|e| format!("link ID: {e:?}"))?,
                geometry_version: GeometryVersionId::new(input),
            };
            let span = SpanRef::linear(link, Mm::ZERO, length, TrackSlot::Main(1))
                .map_err(|e| format!("link span: {e:?}"))?;
            resources.push(TrackResource {
                unit,
                span,
                from: a,
                to: b,
            });
            let (from, to) = if loaded { (a, b) } else { (b, a) };
            let enter = tick(distance)?;
            distance = distance.checked_add(l.mm).ok_or(OVERFLOW)?;
            let exit = tick(distance)?;
            let clear = tick(distance.checked_add(tail).ok_or(OVERFLOW)?)?;
            if enter >= exit || exit >= clear {
                return Err(format!("arc {} below clock resolution", l.arc));
            }
            steps.push(RunStep {
                unit,
                from,
                to,
                enter,
                exit,
                clear,
            });
        }
        let last = steps.last().ok_or("empty path")?;
        let end = last.clear;
        let terminal = last.to;
        let script = MovementScript {
            input,
            epoch: ScenarioEpoch::new(UtcMillis::new(0), input),
            resources,
            roster,
            runs: vec![TrainRun {
                train,
                railroad: RailroadId::new_checked(1),
                steps,
            }],
        };
        let mut replay = MovementReplay::new(script).map_err(|e| e.to_string())?;
        let result = replay.run(u64::MAX).map_err(|e| e.to_string())?;
        let arrived: BTreeSet<_> = replay
            .arrivals()
            .filter(|r| r.at == terminal && r.train == train && r.committed_by.t == end)
            .map(|r| r.car)
            .collect();
        let arcs: Vec<_> = replay.usage().map(|(_, m)| m.unit.get()).collect();
        if result.pending != 0
            || result.distance_mm != u128::from(distance)
            || arrived != members.into_iter().collect()
            || arcs.len() != self.links.len()
        {
            return Err("incomplete kernel movement".into());
        }
        Ok((
            json!({
                "start_ms":start, "rear_clear_ms":end.get(), "terminal":terminal.get(),
                "cars_arrived":arrived.len(), "events":result.events, "trace":result.trace,
                "arcs":arcs, "distance_mm":distance, "car_mm":result.car_mm.get().to_string(),
                "gross_kg_mm":result.kg_mm.get().to_string()
            }),
            end.get(),
        ))
    }
}

fn replay(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let s: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    s.validate()?;
    let input = ContentHash::hash(bytes);
    let snapshot = SnapshotId(Sha256(Hasher::digest(bytes).into()));
    let dwell = |start: i64, duration| {
        start
            .checked_add(i64::try_from(duration).map_err(|_| OVERFLOW)?)
            .ok_or(OVERFLOW)
    };
    let (loaded, unload) = s.leg(input, snapshot, true, 0)?;
    let (empty, returned) = s.leg(input, snapshot, false, dwell(unload, s.destination_ms)?)?;
    let cycle = dwell(returned, s.origin_ms)?;
    if u64::try_from(cycle) != Ok(s.expected_cycle_ms) {
        return Err(format!(
            "cycle mismatch: kernel {cycle} ms vs scenario {} ms",
            s.expected_cycle_ms
        ));
    }
    Ok((
        json!({
            "schema":"frr.corridor-replay/v1","reference":s.reference,
            "reality":"no-claim","scope":"hypothetical movement with supplied proxy speed and terminal times",
            "input":input, "cycle_ms":cycle,"loaded":loaded,"empty":empty,
        }),
        ExitCode::SUCCESS,
    ))
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    run_scenario_command("replay-corridor", args, replay)
}

#[cfg(test)]
mod tests {
    use super::*;
    // First five NARN M links of the Barstow example, in travel order.
    // EP724 SQ8/SQ13/SQ10 are proxies. The consist is hypothetical.
    fn sample() -> Value {
        json!({
            "schema":"frr.structural-cycle/v1", "reference":"Barstow prefix, 2026-11-25",
            "links":[
                {"arc":334339,"from":326106,"to":326152,"mm":1414705},
                {"arc":328515,"from":326152,"to":326163,"mm":784050},
                {"arc":332368,"from":326163,"to":326170,"mm":360930},
                {"arc":326591,"from":326170,"to":326180,"mm":410260},
                {"arc":330982,"from":326180,"to":326228,"mm":3074492}
            ],
            "cars":25,"length_mm":20000,"tare_kg":30000,"payload_kg":90000,
            "milli_mph":22500,"destination_ms":110880000,"origin_ms":137880000,
            "expected_cycle_ms":250061288
        })
    }

    #[test]
    fn loaded_then_empty() {
        let input = sample().to_string();
        let (report, code) = replay(input.as_bytes()).unwrap();
        assert_eq!(code, ExitCode::SUCCESS);
        assert_eq!(report, replay(input.as_bytes()).unwrap().0);
        eprintln!("kernel round trip {report}");
        assert_eq!(report["loaded"]["terminal"], 326228);
        assert_eq!(report["empty"]["terminal"], 326106);
        assert_eq!(
            report["empty"]["arcs"],
            json!([330982, 326591, 332368, 328515, 334339])
        );
        assert_eq!(report["loaded"]["rear_clear_ms"], 650644);
        assert_eq!(report["empty"]["start_ms"], 111530644);
        for (leg, gross) in [("loaded", "18133311000000"), ("empty", "4533327750000")] {
            assert_eq!(report[leg]["cars_arrived"], 25);
            assert_eq!(report[leg]["gross_kg_mm"], gross);
            assert_eq!(report[leg]["distance_mm"], 6044437);
            assert_eq!(report[leg]["car_mm"], "151110925");
        }
    }

    #[test]
    fn rejects_invalid_route_clock_and_cycle() {
        for (at, value, reason) in [
            ("/links/1/from", 42, "discontinuous"),
            ("/links/1/arc", 334339, "repeated"),
            ("/milli_mph", 0, "speed"),
            ("/links/1/mm", 1, "resolution"),
            ("/expected_cycle_ms", 0, "cycle mismatch"),
            ("/cars", 0, "consist"),
        ] {
            let mut s = sample();
            *s.pointer_mut(at).unwrap() = json!(value);
            let error = replay(s.to_string().as_bytes()).unwrap_err();
            eprintln!("rejected {at}={value}: {error}");
            assert!(error.contains(reason));
        }
    }
}
