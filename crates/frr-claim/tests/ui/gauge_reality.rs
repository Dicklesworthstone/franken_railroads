use frr_claim::{GaugeEnvelope, Reality};

pub fn forged(mut env: GaugeEnvelope, value: Reality) {
    env.set_reality(value);
}

fn main() {}
