use frr_core::{
    quantity::{Kg, Mm},
    time::Tick,
};
use frr_gen::{
    generate_topology,
    movement::corridor::{Corridor, Train},
};

#[test]
fn scheduled_freight_uses_actual_track_and_each_single_track_link_is_exclusive() {
    for (card, direct_length) in [
        ("shortline-mini/v1", 26_649_504_i128),
        ("shortline/v1", 97_460_640_i128),
    ] {
        let topology = generate_topology(card, 42).unwrap();
        let timetable = Corridor::from_generated(&topology)
            .unwrap()
            .schedule(
                Train {
                    length: Mm::new(250_000),
                    ready: Tick::ZERO,
                    speed_mm_per_s: 15_000,
                },
                Train {
                    length: Mm::new(450_000),
                    ready: Tick::ZERO,
                    speed_mm_per_s: 12_000,
                },
            )
            .unwrap();
        let totals = timetable
            .totals_by_coverage(
                topology.mileage_supports(0_u32),
                Kg::new(600_000),
                Kg::new(900_000),
            )
            .unwrap();
        let named = timetable
            .totals_by_coverage(
                topology.mileage_supports(card),
                Kg::new(600_000),
                Kg::new(900_000),
            )
            .unwrap();
        assert_eq!(named.len(), 1);
        assert_eq!(named[card], totals[&0]);
        assert_eq!(
            i128::from(totals[&0].route_length.get()),
            direct_length - 900_000
        );
        let siding_mass = if timetable.east_uses_siding {
            600_000
        } else {
            900_000
        };
        // The generator's passing siding is exactly 10 m longer than the
        // main it bypasses. Both trains traverse both terminal leads.
        assert_eq!(
            totals[&0].mass_distance.get(),
            direct_length * 1_500_000 + 10_000 * siding_mass
        );

        if card == "shortline-mini/v1" {
            assert_eq!(totals[&0].track_length.get(), 28_885_351);
            // Independent integer evaluation of seed 42's chainages and
            // per-link travel times, with a rear-clearance hold at the meet.
            let east = timetable.east.last().unwrap();
            let west = timetable.west.last().unwrap();
            assert_eq!((east.exit.get(), east.clear.get()), (1_902_947, 1_919_614));
            assert_eq!((west.exit.get(), west.clear.get()), (3_092_037, 3_129_537));
        }

        for east in &timetable.east {
            for west in &timetable.west {
                if east.span.link() == west.span.link() {
                    assert!(
                        east.clear <= west.enter || west.clear <= east.enter,
                        "opposing trains overlap on {:?}",
                        east.span.link()
                    );
                }
            }
        }
    }
}
