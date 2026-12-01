//! Engineering fixture with two constant-speed trains and a physical passing siding.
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (card, seed) = match &args[..] {
        [] => ("shortline-mini/v1", 42),
        [card, seed] => (card.as_str(), seed.parse::<u64>()?),
        _ => return Err("usage: shortline_meet [CARD SEED]".into()),
    };
    let topology = generate_topology(card, seed)?;
    let corridor = Corridor::from_generated(&topology)?;
    let schedule = corridor.schedule(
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
    )?;
    // One reporting region covering all generated track, including both
    // alternatives at the meet. Only traversed track contributes kg·mm.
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
    let totals = schedule.totals_by_support(&supports, Kg::new(600_000), Kg::new(900_000))?;
    println!("Synthetic meet on {} (seed {})", topology.card, seed);
    println!(
        "Siding {:032x} used by the {} train",
        schedule.siding.get(),
        if schedule.east_uses_siding {
            "eastbound"
        } else {
            "westbound"
        }
    );
    for (direction, path) in [("eastbound", &schedule.east), ("westbound", &schedule.west)] {
        let first = path.first().ok_or("empty scheduled path")?;
        let last = path.last().ok_or("empty scheduled path")?;
        println!(
            "{direction}: {} spans, head departure {} ms, head arrival {} ms, rear clear {} ms",
            path.len(),
            first.enter.get(),
            last.exit.get(),
            last.clear.get()
        );
    }
    println!(
        "Total gross mass-distance: {} kg·mm",
        totals[&0].mass_distance.get()
    );
    Ok(())
}
