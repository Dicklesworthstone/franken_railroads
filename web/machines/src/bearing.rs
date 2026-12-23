//! A pair of tapered roller rows sharing one journal: which rollers carry the load, and how much.
//!
//! The load on each roller is `fs_machine`'s line contact between a rigid cone and cup. The two rows
//! face each other, so neither can move along the axle, and only the drop of the cone is unknown.

use fs_machine::elements::{RollingBearingKind, RollingBearingSpec};
use fs_machine::{FailureModeCard, FailureModeValidityEnvelope, MachineFrameSpec};

#[derive(Debug, Clone, Copy)]
pub struct Row {
    pub rollers: usize,
    pub pitch_m: f64,
    pub roller_m: f64,
    pub length_m: f64,
    pub cone_deg: f64,
    pub clearance_m: f64,
    pub rating_n: f64,
}

/// Newtons on every roller of one row, starting at the one straight in line with the load.
pub fn loads(row: Row, radial_n: f64) -> Result<Vec<f64>, String> {
    if radial_n <= 0.0 || !radial_n.is_finite() {
        return Err("A bearing needs a load to share out".into());
    }
    // Palmgren: a steel roller sinks 3.84e-5 Q^0.9 / l^0.8 mm into each race, and there are two races.
    let mm = row.length_m * 1000.0;
    let race = 3.84e-5 / mm.powf(0.8);
    let stiffness = (1000.0 / (2.0 * race)).powf(10.0 / 9.0);
    let spec = RollingBearingSpec {
        id: "journal".into(),
        frame: MachineFrameSpec::default(),
        kind: RollingBearingKind::RollerLineContact,
        num_elements: row.rollers,
        pitch_diameter_m: row.pitch_m,
        element_diameter_m: row.roller_m,
        contact_angle_rad: row.cone_deg.to_radians(),
        diametral_clearance_m: row.clearance_m,
        contact_stiffness_kn: stiffness,
        dynamic_load_rating_n: row.rating_n,
        failure_card: FailureModeCard {
            card_id: "iso281-roller".into(),
            mode_name: "rolling_contact_fatigue".into(),
            citation: "ISO 281:2007, line contact".into(),
            validity: FailureModeValidityEnvelope {
                temp_k_range: (230.0, 420.0),
                speed_rpm_range: (0.0, 2000.0),
                load_n_range: (1.0, 2.0e6),
            },
            primary_limit: row.rating_n,
            empirical_only: true,
        },
    };
    let carried = |drop: f64| {
        spec.reaction_and_stiffness(drop, 0.0)
            .map_err(|e| format!("{e:?}"))
    };
    // The force only grows with the drop, so close in on it from both sides.
    let (mut low, mut high) = (0.0, 1e-5);
    while carried(high)?.0[0] < radial_n {
        high *= 2.0;
        if high > 0.05 {
            return Err("The rollers cannot carry this load".into());
        }
    }
    for _ in 0..80 {
        let middle = 0.5 * (low + high);
        if carried(middle)?.0[0] < radial_n {
            low = middle;
        } else {
            high = middle;
        }
    }
    Ok(carried(high)?.2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const ROW: Row = Row {
        rollers: 23,
        pitch_m: 0.18,
        roller_m: 0.021,
        length_m: 0.045,
        cone_deg: 10.0,
        clearance_m: 6e-5,
        rating_n: 9e5,
    };

    #[test]
    fn rollers_balance_the_load_and_only_those_under_it_work() {
        let q = loads(ROW, 80_000.0).unwrap();
        let lean = ROW.cone_deg.to_radians().cos();
        let up: f64 = q
            .iter()
            .enumerate()
            .map(|(i, q)| q * lean * (TAU * i as f64 / 23.0).cos())
            .sum();
        assert!((up - 80_000.0).abs() < 1.0, "{up}");
        assert!(q.iter().all(|&other| other <= q[0]));
        assert_eq!(q[11], 0.0);
        // Stribeck: with some clearance the busiest roller carries four to six times the average.
        let busiest = q[0] / (80_000.0 / 23.0);
        let working = q.iter().filter(|q| **q > 0.0).count();
        println!("busiest roller: {busiest:.2} times the average, {working} loaded");
        assert!(busiest > 4.0 && busiest < 6.5);
    }

    #[test]
    fn no_load_is_refused() {
        assert!(loads(ROW, 0.0).is_err());
    }
}
