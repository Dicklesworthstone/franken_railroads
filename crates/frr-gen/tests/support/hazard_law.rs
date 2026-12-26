//! Three exposure dimensions, five eligible synthetic sources, fourteen
//! bins, four variants and 56 independently checked rates per complete card.
use super::*;
use frr_core::key::ExposureKindId;

pub fn variant(id: u16) -> VariantId {
    VariantId::new_checked(id)
}

pub fn cov(id: u16) -> CovariateId {
    CovariateId::new_checked(id)
}

pub fn term(slope: i64) -> HazardTerm {
    HazardTerm {
        covariate: cov(2),
        coefficient: Coef::new(slope),
        domain: HazardDomain {
            direction: HazardDirection::Increasing,
            minimum: -2000,
            maximum: 2000,
            representatives: vec![-1000, 0, 1000],
        },
    }
}

pub fn laws() -> Vec<HazardLaw> {
    use ExposureUnit::*;
    use HazardSourceKind::*;
    let rows = [
        (
            Derailment,
            Distance {
                unit: "train-mile".into(),
            },
        ),
        (
            FatigueError,
            Duration {
                unit: "on-duty minute".into(),
            },
        ),
        (
            CrossingExposure,
            Occurrence {
                unit: "crossing passage".into(),
            },
        ),
        (
            ConflictExposure,
            Occurrence {
                unit: "switching move".into(),
            },
        ),
        (
            HazmatReleaseGivenDerailment,
            Distance {
                unit: "hazmat car-mile".into(),
            },
        ),
    ];
    (10u16..)
        .zip(rows)
        .map(|(id, (kind, unit))| {
            let mut terms = Vec::new();
            let mut edges = Vec::new();
            let mut n = 1;
            if id <= 12 {
                terms.push(term(if id == 10 { 0 } else { 500 }));
                edges.push((cov(2), vec![-500, 500]));
                n = 3;
            }
            if id == 12 {
                terms.push(HazardTerm {
                    covariate: cov(7),
                    coefficient: Coef::new(-250),
                    domain: HazardDomain {
                        direction: HazardDirection::Decreasing,
                        minimum: -3000,
                        maximum: 3000,
                        representatives: vec![-2000, 2000],
                    },
                });
                edges.push((cov(7), vec![0]));
                n = 6;
            }
            HazardLaw {
                kind,
                exposure: ExposureKindId::new_checked(id),
                unit,
                lambda0: FixedPointRate::new(3, 3),
                terms,
                bins: CovariateBinning::new(edges, 1000).unwrap(),
                latent: LatentCondition {
                    increment: FixedPointRate::new(11, 12),
                    present: (0..n).map(|i| i % 2 == 1).collect(),
                },
            }
        })
        .collect()
}

pub fn compile(
    laws: Vec<HazardLaw>,
    rotation: u64,
    draw: u8,
    variants: &[u16],
) -> Result<HazardCard, WorldError> {
    HazardCard::compile(
        TruthFamilyId::new_checked("gen:shortline/v1").unwrap(),
        HazardHyperpriorId::from_digest(Digest::hash(b"synthetic hazard law")),
        rotation,
        Digest::hash(&[draw]),
        laws,
        variants.iter().copied().map(variant).collect(),
    )
}

pub fn fixture() -> HazardCard {
    compile(laws(), 1, 7, &[1, 2, 3]).unwrap()
}

// Calculated independently using Decimal.exp, precision 90 and 133,
// with rounding applied only at the final scale. Columns are base,
// scaled (lambda0 and theta) by one half, and scaled by two. Rows are
// standardized signed dot products -1, -1/2, 0, 1/2 and 1.
const REFERENCE: [[u64; 3]; 5] = [
    [1103638324, 909795990, 812011699],
    [1819591979, 1168201175, 2207276647],
    [3000000000, 1500000000, 6000000000],
    [4946163812, 1926038125, 16309690971],
    [8154845485, 2473081906, 44334336594],
];

pub fn agreement(card: &HazardCard) -> bool {
    if card.sources().len() != 5 || card.variants().len() != 3 {
        return false;
    }
    let mut count = 0;
    for source in card.sources() {
        let expected: &[usize] = match source.exposure().get() {
            10 => &[2, 2, 2],
            11 => &[1, 2, 3],
            12 => &[2, 0, 3, 1, 4, 2],
            13 | 14 => &[2],
            _ => return false,
        };
        for (bin, &row) in (0u32..).zip(expected) {
            let [base, half, double] = REFERENCE[row];
            let latent = base + if bin % 2 == 1 { 11 } else { 0 };
            for (column, want) in (0..4).zip([base, half, double, latent]) {
                if source.q(BinId::new_checked(bin), variant(column))
                    != Some(FixedPointRate::new(want, 12))
                {
                    return false;
                }
                count += 1;
            }
        }
    }
    count == 56
}
