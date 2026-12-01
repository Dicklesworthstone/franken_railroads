//! Engineering fixture with two constant-speed trains and a physical passing siding.
use frr_core::{
    quantity::{Kg, Mm},
    time::{Tick, TickInterval},
};
use frr_gen::{
    generate_topology,
    movement::{
        corridor::{Corridor, Train},
        verify::verify_timetable,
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
    let east = Train {
        length: Mm::new(250_000),
        ready: Tick::ZERO,
        speed_mm_per_s: 15_000,
    };
    let west = Train {
        length: Mm::new(450_000),
        ready: Tick::ZERO,
        speed_mm_per_s: 12_000,
    };
    let schedule = corridor.schedule(east, west)?;
    verify_timetable(&topology, east, west, &schedule)?;
    let east_mass = Kg::new(600_000);
    let west_mass = Kg::new(900_000);
    let totals = schedule.totals_by_coverage(topology.mileage_supports(0), east_mass, west_mass)?;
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
    let first = schedule.east.first().ok_or("empty eastbound path")?;
    let east_clear = schedule.east.last().ok_or("empty eastbound path")?.clear;
    let west_clear = schedule.west.last().ok_or("empty westbound path")?.clear;
    let windows = [TickInterval::new(Tick::ZERO, east_clear.max(west_clear))?];
    let traffic = schedule.span_traffic(first.span, &windows, east_mass, west_mass)?;
    println!(
        "Yard lead during the meet: {} entries, {} gross kg, {} train-ms occupied",
        traffic[0].entries,
        traffic[0].gross_mass.get(),
        traffic[0].train_time.get()
    );
    println!(
        "Route length {} mm, track length {} mm",
        totals[&0].route_length.get(),
        totals[&0].track_length.get()
    );
    println!(
        "Total gross mass-distance: {} kg·mm",
        totals[&0].mass_distance.get()
    );
    Ok(())
}
