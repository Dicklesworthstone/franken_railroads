use frr_claim::{GaugeEnvelope, Reality};

pub fn inspect(env: &GaugeEnvelope) -> &Reality {
    env.reality()
}

fn main() {}
