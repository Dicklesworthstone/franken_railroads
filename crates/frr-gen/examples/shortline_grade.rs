//! Evaluate the §14.4 constant-grade fixture. Optional inputs vary the loaded
//! cars, powered units (of two locomotives), and signed grade in ppm.
use frr_core::quantity::Rational;
use frr_gen::performance::{Makeup, RailCondition, ShortlinePerformance};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (loaded_cars, powered_locomotives, grade_ppm) = match &args[..] {
        [] => (20, 2, 12_000),
        [cars, powered, grade] => (cars.parse()?, powered.parse()?, grade.parse()?),
        _ => return Err("usage: shortline_grade [LOADED_CARS POWERED_UNITS GRADE_PPM]".into()),
    };
    let makeup = Makeup {
        loaded_cars,
        empty_cars: 0,
        locomotives: 2,
        powered_locomotives,
    };
    let model = ShortlinePerformance::load()?;
    let duty = model.balance(makeup, 8, RailCondition::Dry, grade_ppm, 11_000)?;
    println!(
        "Synthetic §14.4 fixture: {} kg, {powered_locomotives}/2 powered, grade {grade_ppm} ppm",
        duty.gross_mass.get()
    );
    println!("Sustains 11 m/s: {}", duty.net_force_mn >= Rational::ZERO);
    match model.sustaining_speed_mm_s(makeup, 8, RailCondition::Dry, grade_ppm)? {
        Some(v) => println!("Maximum sustainable speed within card limit: {v} mm/s"),
        None => println!("Insufficient effort to start on this grade"),
    }
    Ok(())
}
