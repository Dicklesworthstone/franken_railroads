use crate::common::{at, car, plan};
use frr_core::{
    Digest,
    ids::EvidenceCutId,
    key::{ShipmentId, YardId},
};
use frr_plan::{
    check::itinerary::{CarryingLeg, ReleasedCar, Transfer},
    schema::ServicePromiseId,
};
use frr_plan_solve::booking::{BookingRequest, FreightBook, Section, SectionCapacity};

pub fn request(
    serial: u64,
    origin: u32,
    destination: u32,
    ready: i64,
    priority: u32,
) -> BookingRequest {
    BookingRequest {
        priority,
        release: ReleasedCar {
            car: car(serial),
            shipment: ShipmentId::new_checked(1000 + serial),
            promise: ServicePromiseId(2000 + serial),
            origin: YardId::new(origin),
            destination: YardId::new(destination),
            ready: at(ready),
        },
    }
}

pub fn book(movements: Vec<CarryingLeg>, transfers: Vec<Transfer>, capacity: u32) -> FreightBook {
    let capacities = movements
        .iter()
        .flat_map(|leg| {
            (leg.board.stop()..leg.set_out.stop()).map(move |from_stop| SectionCapacity {
                section: Section {
                    run: leg.board.run(),
                    from_stop,
                },
                capacity,
            })
        })
        .collect();
    FreightBook::new(
        plan(),
        EvidenceCutId::from_digest(Digest::hash(b"frozen rolling freight inputs")),
        movements,
        transfers,
        capacities,
    )
    .unwrap()
}
