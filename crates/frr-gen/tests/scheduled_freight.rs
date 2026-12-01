use frr_core::{
    quantity::{Kg, Mm},
    time::Tick,
};
use frr_gen::{
    generate_topology,
    movement::{
        accounting::SupportInterval,
        corridor::{Corridor, Train},
    },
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
        let supports: Vec<_> = topology
            .graph
            .spans()
            .iter()
            .map(|span| SupportInterval {
                support: 0,
                link: span.link(),
                start: Mm::ZERO,
                end: span.length(),
                track_count: 1,
            })
            .collect();
        let totals = timetable
            .totals_by_support(&supports, Kg::new(600_000), Kg::new(900_000))
            .unwrap();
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
