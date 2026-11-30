/// A T2 offline fit: floats are allowed here (§36.1).
pub struct Fit {
    pub weight: f64,
}

pub fn fit(xs: &[f64]) -> Fit {
    Fit { weight: xs.iter().sum::<f64>() / 2.0 }
}
