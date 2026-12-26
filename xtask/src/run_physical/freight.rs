//! Load identity-bearing freight cars and bind the admitted meet to the departure consists.
use super::{RunInputs, key};
use frr_core::{
    ContentHash,
    key::{EntityKey, RailroadId},
    quantity::{Kg, Mm},
    time::Tick,
};
use frr_gen::{
    GeneratedTopology,
    generated::{PROFILE_ID, ShortlineCards},
    movement::freight::{FreightTrain, schedule_freight_services},
    performance::{Makeup, RailCondition, ShortlinePerformance, VehicleClass},
};
use frr_kernel::{
    entity::{Car, Consist, EntityRoster, SwitchWork},
    movement::{DepartureConsist, ScheduledSwitch},
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    cars: Vec<CarRow>,
    east: Service,
    west: Service,
    profile: Option<String>,
    #[serde(default)]
    switches: Vec<Cut>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CarRow {
    id: u64,
    loaded: bool,
    length_mm: u64,
    /// Initial custody for cars outside the authored east/west consists.
    /// This is a scenario starting fact, not an executed custody transfer.
    #[serde(default)]
    external_custodian: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Service {
    cars: Vec<u64>,
    locomotives: u32,
    powered: u32,
    locomotive_length_mm: u64,
    ready_ms: i64,
    speed_limit_mm_s: u32,
    notch: u8,
    rail: Rail,
    ruling_grade_ppm: Option<i32>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Rail {
    Dry,
    Wet,
    LowAdhesion,
}

impl From<Rail> for RailCondition {
    fn from(value: Rail) -> Self {
        match value {
            Rail::Dry => Self::Dry,
            Rail::Wet => Self::Wet,
            Rail::LowAdhesion => Self::LowAdhesion,
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    East,
    West,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cut {
    train: Direction,
    at_ms: i64,
    after: Option<u64>,
    set_out: Vec<u64>,
    pick_up: Vec<u64>,
}

pub(super) struct Admission {
    pub input: ContentHash,
    pub profile: Option<ContentHash>,
    pub ruling_grades_ppm: [i32; 2],
    pub switches: Vec<ScheduledSwitch>,
    pub departures: Vec<DepartureConsist>,
    /// In the same east/west order as departures; each service uses equal-sized power units.
    pub locomotives: [u32; 2],
    pub powered: [u32; 2],
    /// Traction inputs admitted by the force model, eastbound then westbound.
    pub notches: [u8; 2],
    /// Original east/west ready times, before meet scheduling delays entry.
    pub requested_departures: [Tick; 2],
}

fn cars(ids: &[u64]) -> Result<Vec<EntityKey>, String> {
    ids.iter().map(|&id| key(3, id)).collect()
}

impl Service {
    fn departure(
        &self,
        train: EntityKey,
        roster: &EntityRoster,
        loads: &BTreeMap<EntityKey, bool>,
        model: &ShortlinePerformance,
        ruling_grade_ppm: i32,
    ) -> Result<(FreightTrain, DepartureConsist), String> {
        let consist = roster
            .consist(train)
            .ok_or("departure consist has no freight cars")?;
        let count = u32::try_from(consist.cars.len()).map_err(|_| "too many freight cars")?;
        let loaded = consist.cars.iter().filter(|&&car| loads[&car]).count() as u32;
        let locomotive_mass = model
            .vehicle_mass_kg(VehicleClass::Locomotive)
            .get()
            .checked_mul(u64::from(self.locomotives))
            .ok_or("locomotive mass overflow")?;
        if self.locomotives == 0 || self.locomotive_length_mm == 0 {
            return Err("a service needs a locomotive with a positive length".into());
        }
        let locomotive_length = self
            .locomotive_length_mm
            .checked_mul(u64::from(self.locomotives))
            .ok_or("locomotive length overflow")?;
        let car_mass = roster.train_mass(train).map_err(|e| e.to_string())?;
        let car_length = roster.train_length(train).map_err(|e| e.to_string())?;
        let length = car_length
            .checked_add(Mm::new(locomotive_length))
            .map_err(|e| e.to_string())?;
        let spec = FreightTrain {
            makeup: Makeup {
                loaded_cars: loaded,
                empty_cars: count - loaded,
                locomotives: self.locomotives,
                powered_locomotives: self.powered,
            },
            length,
            ready: Tick::new(self.ready_ms),
            speed_limit_mm_s: self.speed_limit_mm_s,
            notch: self.notch,
            rail: self.rail.into(),
            ruling_grade_ppm,
        };
        let admission = DepartureConsist {
            train,
            cars: consist.cars.clone(),
            car_mass,
            car_length,
            locomotive_mass: Kg::new(locomotive_mass),
            locomotive_length: Mm::new(locomotive_length),
            speed_mm_per_s: u64::from(self.speed_limit_mm_s),
        };
        Ok((spec, admission))
    }
}

struct Physics {
    model: ShortlinePerformance,
    ruling_grades_ppm: [i32; 2],
    profile: Option<ContentHash>,
}

impl Scenario {
    fn physics(&self, topology: &GeneratedTopology) -> Result<Physics, String> {
        let Some(card) = &self.profile else {
            return Ok(Physics {
                ruling_grades_ppm: [
                    self.east
                        .ruling_grade_ppm
                        .ok_or("east service requires ruling_grade_ppm or a profile")?,
                    self.west
                        .ruling_grade_ppm
                        .ok_or("west service requires ruling_grade_ppm or a profile")?,
                ],
                profile: None,
                model: ShortlinePerformance::load().map_err(|e| e.to_string())?,
            });
        };
        if card != PROFILE_ID || topology.card != "gen:shortline/v1" {
            return Err(format!(
                "profile {card:?} does not apply to {}",
                topology.card
            ));
        }
        if self.east.ruling_grade_ppm.is_some() || self.west.ruling_grade_ppm.is_some() {
            return Err(
                "a profile and an explicit ruling_grade_ppm cannot govern the same meet".into(),
            );
        }
        let cards = ShortlineCards::load().map_err(|e| e.to_string())?;
        let digest = cards.digests().profile.to_content_hash();
        let (model, profile) = cards.into_parts();
        let end = profile.length_mm();
        let grade = |from, to| {
            profile
                .max_uphill_grade_ppm(from, to)
                .map_err(|e| e.to_string())
        };
        Ok(Physics {
            ruling_grades_ppm: [grade(0, end)?, grade(end, 0)?],
            profile: Some(digest),
            model,
        })
    }
}

pub(super) fn from_bytes(
    bytes: &[u8],
    topology: &GeneratedTopology,
    east: EntityKey,
    west: EntityKey,
) -> Result<RunInputs, String> {
    let scenario: Scenario =
        serde_json::from_slice(bytes).map_err(|e| format!("freight scenario: {e}"))?;
    let Physics {
        model,
        ruling_grades_ppm,
        profile,
    } = scenario.physics(topology)?;
    let owner = RailroadId::new_checked(1);
    let consists = [
        Consist {
            train: east,
            cars: cars(&scenario.east.cars)?,
        },
        Consist {
            train: west,
            cars: cars(&scenario.west.cars)?,
        },
    ];
    let assigned: BTreeSet<_> = consists
        .iter()
        .flat_map(|c| c.cars.iter().copied())
        .collect();
    let mut fleet = Vec::new();
    let mut external = Vec::new();
    let mut loads = BTreeMap::new();
    let tare = model.vehicle_mass_kg(VehicleClass::EmptyCar);
    for row in scenario.cars {
        let car = key(3, row.id)?;
        let custodian = row.external_custodian.unwrap_or(1);
        if !matches!(custodian, 1 | 2) {
            return Err(format!(
                "car {} has unsupported external custodian {custodian}; synthetic custody supports carriers 1 and 2",
                row.id
            ));
        }
        if assigned.contains(&car) && row.external_custodian.is_some() {
            return Err(format!(
                "car {} cannot declare an external custodian while initially assigned to a train",
                row.id
            ));
        }
        let gross = if row.loaded {
            model.vehicle_mass_kg(VehicleClass::LoadedCar)
        } else {
            tare
        };
        fleet.push(Car {
            key: car,
            tare,
            load: Kg::new(
                gross
                    .get()
                    .checked_sub(tare.get())
                    .ok_or("loaded car mass is below tare")?,
            ),
            length: Mm::new(row.length_mm),
        });
        loads.insert(car, row.loaded);
        if !assigned.contains(&car) {
            external.push((car, RailroadId::new_checked(custodian)));
        }
    }
    let roster = EntityRoster::new(fleet, consists, external).map_err(|e| e.to_string())?;
    let mut switches = Vec::new();
    for cut in scenario.switches {
        let (train, service) = match cut.train {
            Direction::East => (east, &scenario.east),
            Direction::West => (west, &scenario.west),
        };
        if cut.at_ms >= service.ready_ms {
            return Err("a departure exchange must occur before the service is ready".into());
        }
        let work = SwitchWork {
            train,
            after: cut.after.map(|id| key(3, id)).transpose()?,
            set_out: cars(&cut.set_out)?,
            pick_up: cars(&cut.pick_up)?,
            custodian: owner,
        };
        switches.push(ScheduledSwitch {
            at: Tick::new(cut.at_ms),
            work,
        });
    }
    switches.sort_by_key(|s| (s.at, s.work.train));
    let mut departure_roster = roster.clone();
    for visit in &switches {
        departure_roster
            .switch(&visit.work)
            .map_err(|e| format!("departure exchange: {e}"))?;
    }
    let (east_spec, mut east_binding) = scenario.east.departure(
        east,
        &departure_roster,
        &loads,
        &model,
        ruling_grades_ppm[0],
    )?;
    let (west_spec, mut west_binding) = scenario.west.departure(
        west,
        &departure_roster,
        &loads,
        &model,
        ruling_grades_ppm[1],
    )?;
    let requested_departures = [east_spec.ready, west_spec.ready];
    let meet = schedule_freight_services(topology, &model, east_spec, west_spec)
        .map_err(|e| e.to_string())?;
    east_binding.speed_mm_per_s = meet.east.train.speed_mm_per_s;
    west_binding.speed_mm_per_s = meet.west.train.speed_mm_per_s;
    let mut input = b"frr.xtask.freight-input.v1\0".to_vec();
    input.extend_from_slice(topology.digest().as_bytes());
    input.extend_from_slice(ContentHash::hash(bytes).as_bytes());
    for card in model.card_digests() {
        input.extend_from_slice(card.as_bytes());
    }
    if let Some(digest) = profile {
        input.extend_from_slice(digest.as_bytes());
    }
    Ok(RunInputs {
        roster,
        specs: [meet.east.train, meet.west.train],
        timetable: meet.timetable,
        admission: Some(Admission {
            input: ContentHash::hash(&input),
            profile,
            ruling_grades_ppm,
            switches,
            locomotives: [scenario.east.locomotives, scenario.west.locomotives],
            powered: [scenario.east.powered, scenario.west.powered],
            notches: [scenario.east.notch, scenario.west.notch],
            requested_departures,
            departures: vec![east_binding, west_binding],
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use frr_kernel::entity::CarLocation;
    use serde_json::{Value, json};

    fn fixture() -> Value {
        serde_json::from_slice(include_bytes!(
            "../../../fixtures/shortline/retimed-freight.json"
        ))
        .unwrap()
    }

    fn admit(value: &Value) -> Result<RunInputs, String> {
        let topology = frr_gen::generate_topology("shortline-mini/v1", 42).unwrap();
        from_bytes(
            &serde_json::to_vec(value).unwrap(),
            &topology,
            key(2, 1).unwrap(),
            key(2, 2).unwrap(),
        )
    }

    #[test]
    fn declared_external_car_custody_is_preserved_beside_legacy_departure_work() {
        let mut value = fixture();
        value["cars"].as_array_mut().unwrap().push(json!({
            "id":30, "loaded":false, "length_mm":21000, "external_custodian":2
        }));
        let admitted = admit(&value).unwrap();
        assert_eq!(
            admitted.roster.location(key(3, 30).unwrap()),
            Some(CarLocation::External(RailroadId::new_checked(2)))
        );
        assert_eq!(
            admitted.roster.location(key(3, 18).unwrap()),
            Some(CarLocation::External(RailroadId::new_checked(1)))
        );
        let departure = &admitted.admission.as_ref().unwrap().departures[0];
        assert!(departure.cars.contains(&key(3, 18).unwrap()));
        assert!(departure.cars.contains(&key(3, 19).unwrap()));
        assert!(!departure.cars.contains(&key(3, 30).unwrap()));
        admitted.roster.verify().unwrap();
        eprintln!(
            "a declared tenant-held car remains external while the legacy owner exchange carries only its own cars"
        );
    }

    #[test]
    fn an_owner_departure_cannot_take_a_tenant_car_from_external_custody() {
        let mut value = fixture();
        value["cars"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row["id"] == 18)
            .unwrap()["external_custodian"] = json!(2);
        let error = match admit(&value) {
            Err(error) => error,
            Ok(_) => panic!("owner departure stole a car from tenant custody"),
        };
        assert!(error.contains("departure exchange"), "{error}");
        eprintln!(
            "authored owner pickup refuses a tenant-held external car instead of silently resetting its custodian"
        );
    }

    #[test]
    fn invalid_initial_custody_declarations_do_not_admit_a_physical_source() {
        for (car, custodian, expected) in [
            (1, 2, "initially assigned to a train"),
            (18, 3, "unsupported external custodian"),
            (18, 0, "unsupported external custodian"),
        ] {
            let mut value = fixture();
            value["cars"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|row| row["id"] == car)
                .unwrap()["external_custodian"] = json!(custodian);
            let error = match admit(&value) {
                Err(error) => error,
                Ok(_) => panic!("invalid custody for car {car} was admitted"),
            };
            assert!(error.contains(expected), "{error}");
        }
        eprintln!(
            "initial train membership and external custody cannot conflict or name an undeclared synthetic carrier"
        );
    }
}
