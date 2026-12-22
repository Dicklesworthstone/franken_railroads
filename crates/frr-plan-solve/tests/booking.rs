mod common;
mod freight;

use common::{at, car, movement};
use freight::{book, request};
use frr_plan_solve::booking::{BookingFault, BookingOutcome, SectionCapacity};

#[test]
fn successive_batches_share_train_space_without_displacing_earlier_cars() {
    let mut book = book(
        vec![
            movement(10, 1, 3, 100, 200, 101),
            movement(11, 1, 3, 110, 220, 101),
        ],
        vec![],
        1,
    );
    book.dispatch(&[request(1, 1, 3, 80, 9)], at(80)).unwrap();
    let later = book.dispatch(&[request(2, 1, 3, 81, 0)], at(81)).unwrap();
    assert!(matches!(
        later.bookings[0].outcome,
        BookingOutcome::Booked(_)
    ));
    assert_eq!(book.active(car(1)).unwrap().trip.planned_delivery, at(200));
    assert_eq!(book.active(car(2)).unwrap().trip.planned_delivery, at(220));
    let full = book.dispatch(&[request(3, 1, 3, 82, 0)], at(82)).unwrap();
    assert!(matches!(
        full.bookings[0].outcome,
        BookingOutcome::Capacity { .. }
    ));
    assert!(book.active(car(3)).is_none());
    assert!(book.utilization().values().all(|usage| usage.booked == 1));
    assert!(book.history(car(1)).unwrap().is_empty());
    assert_eq!(book.last_built_at(), Some(at(82)));
}

#[test]
fn duplicate_or_already_booked_car_refuses_the_entire_batch_without_spending_space() {
    let mut book = book(vec![movement(10, 1, 3, 100, 200, 101)], vec![], 3);
    book.dispatch(&[request(1, 1, 3, 80, 0)], at(80)).unwrap();
    let snapshot = book.utilization().clone();
    let active = book.active(car(1)).unwrap().receipt.itinerary;
    assert_eq!(
        book.dispatch(&[request(2, 1, 3, 81, 0), request(1, 1, 3, 81, 1)], at(81))
            .unwrap_err(),
        BookingFault::AlreadyBooked(car(1)),
    );
    assert_eq!(book.utilization(), &snapshot);
    assert!(book.active(car(2)).is_none());
    assert_eq!(book.active(car(1)).unwrap().receipt.itinerary, active);
    assert_eq!(book.last_built_at(), Some(at(80)));
    let duplicate = request(3, 1, 3, 82, 0);
    assert_eq!(
        book.dispatch(&[duplicate, duplicate], at(82)).unwrap_err(),
        BookingFault::DuplicateCar(car(3)),
    );
    assert_eq!(book.utilization(), &snapshot);
}

#[test]
fn backdated_batch_cannot_obtain_space_before_the_book_frontier() {
    let mut book = book(vec![movement(10, 1, 3, 100, 200, 101)], vec![], 2);
    book.dispatch(&[request(1, 1, 3, 80, 0)], at(80)).unwrap();
    let snapshot = book.utilization().clone();
    assert_eq!(
        book.dispatch(&[request(2, 1, 3, 79, 0)], at(79))
            .unwrap_err(),
        BookingFault::Backdated {
            previous: at(80),
            supplied: at(79)
        },
    );
    assert_eq!(book.utilization(), &snapshot);
    assert!(book.active(car(2)).is_none());
}

#[test]
fn capacity_preview_preserves_prior_reservations_and_requires_a_nondecreasing_identical_section_set()
 {
    let mut book = book(vec![movement(10, 1, 3, 100, 200, 101)], vec![], 1);
    book.dispatch(&[request(1, 1, 3, 80, 0)], at(80)).unwrap();
    let section = *book.utilization().keys().next().unwrap();
    let raised = SectionCapacity {
        section,
        capacity: 2,
    };
    assert_eq!(
        book.preview_with_restored_capacity(&[]).unwrap_err(),
        BookingFault::MissingCapacity(section)
    );
    assert_eq!(
        book.preview_with_restored_capacity(&[raised, raised])
            .unwrap_err(),
        BookingFault::DuplicateCapacity(section)
    );
    let smaller = SectionCapacity {
        section,
        capacity: 0,
    };
    assert_eq!(
        book.preview_with_restored_capacity(&[smaller]).unwrap_err(),
        BookingFault::ReducedCapacity(section)
    );
    let mut elsewhere = raised;
    elsewhere.section.from_stop += 1;
    assert_eq!(
        book.preview_with_restored_capacity(&[elsewhere])
            .unwrap_err(),
        BookingFault::UnexpectedCapacity(elsewhere.section)
    );

    let mut preview = book.preview_with_restored_capacity(&[raised]).unwrap();
    assert_eq!(
        preview.active(car(1)).unwrap().receipt.itinerary,
        book.active(car(1)).unwrap().receipt.itinerary
    );
    preview
        .dispatch(&[request(2, 1, 3, 81, 0)], at(81))
        .unwrap();
    assert_eq!(preview.utilization()[&section].booked, 2);
    assert_eq!(book.utilization()[&section].capacity, 1);
    assert_eq!(book.utilization()[&section].booked, 1);
    assert!(book.active(car(2)).is_none());
    assert_eq!(book.last_built_at(), Some(at(80)));
}
