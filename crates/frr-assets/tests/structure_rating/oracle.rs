//! Test-only independent statics for the six-car string. All axle forces are
//! equal. Between consecutive loads bending is linear, so for each 1 mm
//! translation it suffices to examine the loaded sections and the supports.
//! This calculation never reads the rating table or the decision under test.
#[derive(Clone, Copy)]
pub struct Moment {
    numerator: u128,
    denominator: u128,
}

impl Moment {
    fn from_influence(sum: u64, span: u64) -> Self {
        // mg/4 newtons × (sum of mm²)/span × 10^-6 kN·m/(N·mm).
        Self {
            numerator: u128::from(sum) * 129_727 * 980_665,
            denominator: 4 * 100_000 * 1_000_000 * u128::from(span),
        }
    }
    pub fn check_tenths(self, expected: u128) {
        assert!(
            (10 * self.numerator).abs_diff(expected * self.denominator) <= self.denominator,
            "moment outside 0.1 kN·m of {expected}/10"
        );
    }
    pub fn exceeds(self, kg: u128) -> bool {
        self.numerator * kg > 7500 * self.denominator * 129_727
    }
    pub fn nearest_kg(self) -> u128 {
        (7500 * 129_727 * self.denominator + self.numerator / 2) / self.numerator
    }
    fn thousandths(self) -> u128 {
        (1000 * self.numerator + self.denominator / 2) / self.denominator
    }
}

pub fn scan(span: i64, length: i64, centres: i64) -> (Moment, Moment) {
    let mut cars = [[0i64; 4]; 6];
    let overhang = (length - centres) / 2;
    for (car, group) in cars.iter_mut().enumerate() {
        let a = i64::try_from(car).unwrap() * length + overhang;
        let b = a + centres;
        *group = [a - 890, a + 890, b - 890, b + 890];
    }
    let axles = cars.as_flattened();
    assert!(axles.is_sorted());
    let (mut peak, mut mid) = (0, 0);
    let (mut first, mut end) = (0usize, 0usize);
    for lead in -span..=6 * length {
        // Distances measured from the right support toward the left.
        while first < axles.len() && axles[first] < lead {
            first += 1;
        }
        while end < axles.len() && axles[end] <= lead + span {
            end += 1;
        }
        let active = &axles[first..end];
        let mut right = 0;
        let mut centre = 0;
        for &offset in active {
            let x = offset - lead;
            right += span - x;
            centre += x.min(span - x) * (span / 2);
        }
        mid = mid.max(centre);
        let mut left = 0;
        for &offset in active {
            let x = offset - lead;
            right -= span - x;
            left += x;
            peak = peak.max(left * (span - x) + x * right);
        }
    }
    let moment =
        |v| Moment::from_influence(u64::try_from(v).unwrap(), u64::try_from(span).unwrap());
    let (absolute, midspan) = (moment(peak), moment(mid));
    eprintln!(
        "span={span} length={length} centres={centres} absolute={} midspan={} (0.001 kN·m)",
        absolute.thousandths(),
        midspan.thousandths()
    );
    (absolute, midspan)
}
