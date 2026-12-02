//! Engineering fixture with two constant-speed trains and a physical passing siding.
use frr_core::{
    quantity::{Kg, Mm},
    time::{Tick, TickInterval},
};
use frr_gen::{
    generate_topology,
    movement::{
        corridor::{Corridor, Train},
        sampling::{MeetSampler, OperatingSetup},
        verify::verify_timetable,
    },
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let sampled = args.last().is_some_and(|arg| arg == "--sampled");
    let positional = &args[..args.len() - usize::from(sampled)];
    let (card, seed) = match positional {
        [] => ("shortline-mini/v1", 42),
        [card, seed] => (card.as_str(), seed.parse::<u64>()?),
        _ => return Err("usage: shortline_meet [CARD SEED] [--sampled]".into()),
    };
    let topology = generate_topology(card, seed)?;
    let corridor = Corridor::from_generated(&topology)?;
    let setup = |length, ready, speed, mass| OperatingSetup {
        train: Train {
            length: Mm::new(length),
            ready: Tick::new(ready),
            speed_mm_per_s: speed,
        },
        gross_mass: Kg::new(mass),
    };
    let east = [
        setup(250_000, 0, 15_000, 600_000),
        setup(380_000, 120_000, 13_000, 850_000),
    ];
    let west = [
        setup(450_000, 0, 12_000, 900_000),
        setup(320_000, 90_000, 14_000, 720_000),
    ];
    let (schedule, selected_east, selected_west) = if sampled {
        let sampler = MeetSampler::new((1, &east), (2, &west))?;
        let report = sampler.schedule(seed, &corridor, 10)?;
        let Some(table) = report.attempts.selected else {
            return Err(format!("no scheduled meet: {:?}", report.attempts.failures).into());
        };
        let &[e, w] = report
            .rows
            .last()
            .ok_or("missing selected operating rows")?;
        println!(
            "Sampled operating rows east={e}, west={w} on attempt {}",
            report.rows.len()
        );
        (table, east[e as usize], west[w as usize])
    } else {
        (
            corridor.schedule(east[0].train, west[0].train)?,
            east[0],
            west[0],
        )
    };
    verify_timetable(
        &topology,
        selected_east.train,
        selected_west.train,
        &schedule,
    )?;
    let (east_mass, west_mass) = (selected_east.gross_mass, selected_west.gross_mass);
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
