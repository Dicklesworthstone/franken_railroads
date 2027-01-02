//! BD-0036 A1 step 6 (plan §12.6 A1): test 5 `a1_length_check` and the integer
//! geodesic it relies on.
//!
//! The mm goldens come from a Python run of the same integer method. Each is
//! also checked against a float64 Vincenty inverse computed here, so a
//! regenerated golden cannot hide a broken geodesic or unit.

use frr_core::quantity::Mm;
use frr_ingest::{
    CanonicalTable,
    narn::{self, NarnArc},
};
use frr_net::{
    geodesy::{self, LengthCheck},
    narn as roadbed,
};

type Parts = Vec<Vec<[i64; 2]>>;

fn lines_table() -> CanonicalTable<NarnArc> {
    narn::lines(
        include_bytes!("../../../fixtures/ingest/SRC-NA-001/1.0/layer.json"),
        include_bytes!("../../../fixtures/ingest/SRC-NA-001/1.0/ids.json"),
        &[include_bytes!("../../../fixtures/ingest/SRC-NA-001/1.0/page-1.json").to_vec()],
    )
    .unwrap()
}

/// Vincenty's inverse on GRS80 in mm; the independent reference.
fn vincenty_mm([lon1, lat1]: [f64; 2], [lon2, lat2]: [f64; 2]) -> f64 {
    let a = 6_378_137.0_f64;
    let f = 1.0 / 298.257_222_101_f64;
    let b = a * (1.0 - f);
    let l = (lon2 - lon1).to_radians();
    let u1 = ((1.0 - f) * lat1.to_radians().tan()).atan();
    let u2 = ((1.0 - f) * lat2.to_radians().tan()).atan();
    let (su1, cu1, su2, cu2) = (u1.sin(), u1.cos(), u2.sin(), u2.cos());
    let mut lambda = l;
    let (mut ss, mut cs, mut sigma, mut c2a, mut c2sm) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..200 {
        let (sl, cl) = (lambda.sin(), lambda.cos());
        ss = ((cu2 * sl).powi(2) + (cu1 * su2 - su1 * cu2 * cl).powi(2)).sqrt();
        if ss <= 0.0 {
            return 0.0;
        }
        cs = su1 * su2 + cu1 * cu2 * cl;
        sigma = ss.atan2(cs);
        let sa = cu1 * cu2 * sl / ss;
        c2a = 1.0 - sa * sa;
        c2sm = if c2a > 0.0 {
            cs - 2.0 * su1 * su2 / c2a
        } else {
            0.0
        };
        let c = f / 16.0 * c2a * (4.0 + f * (4.0 - 3.0 * c2a));
        let previous = lambda;
        lambda = l
            + (1.0 - c) * f * sa * (sigma + c * ss * (c2sm + c * cs * (-1.0 + 2.0 * c2sm * c2sm)));
        if (lambda - previous).abs() < 1e-13 {
            break;
        }
    }
    let u_sq = c2a * (a * a - b * b) / (b * b);
    let big_a = 1.0 + u_sq / 16384.0 * (4096.0 + u_sq * (-768.0 + u_sq * (320.0 - 175.0 * u_sq)));
    let big_b = u_sq / 1024.0 * (256.0 + u_sq * (-128.0 + u_sq * (74.0 - 47.0 * u_sq)));
    let ds = big_b
        * ss
        * (c2sm
            + big_b / 4.0
                * (cs * (-1.0 + 2.0 * c2sm * c2sm)
                    - big_b / 6.0 * c2sm * (-3.0 + 4.0 * ss * ss) * (-3.0 + 4.0 * c2sm * c2sm)));
    b * big_a * (sigma - ds) * 1000.0
}

fn degrees(q: i64) -> f64 {
    // Quantized vertices stay below 2^53 in magnitude, so this is exact.
    q as f64 / 1e9
}

fn vincenty_parts(parts: &[Vec<[i64; 2]>]) -> f64 {
    parts
        .iter()
        .flat_map(|part| part.windows(2))
        .map(|w| {
            vincenty_mm(
                [degrees(w[0][0]), degrees(w[0][1])],
                [degrees(w[1][0]), degrees(w[1][1])],
            )
        })
        .sum()
}

const D: i64 = 1_000_000_000;

#[test]
fn geodesic_reference_segments() {
    // (name, parts, integer mm golden, tolerance against Vincenty in mm)
    let cases: Vec<(&str, Parts, u64, f64)> = vec![
        ("equator 1°", vec![vec![[0, 0], [D, 0]]], 111_319_491, 1.0),
        ("meridian 1°", vec![vec![[0, 0], [0, D]]], 110_574_388, 1.0),
        (
            "1,350 km chord, bisected",
            vec![vec![[-100 * D, 40 * D], [-85 * D, 45 * D]]],
            1_349_579_058,
            30.0,
        ),
        (
            "two parts, gap not counted",
            vec![
                vec![[-90 * D, 35 * D], [-90 * D, 35 * D + 10_000_000]],
                vec![
                    [-89 * D, 35 * D],
                    [-89 * D + 10_000_000, 35 * D],
                    [-89 * D + 10_000_000, 35 * D + 5_000_000],
                ],
            ],
            2_576_991,
            1.0,
        ),
        (
            "repeated vertex",
            vec![vec![[-90 * D, 35 * D], [-90 * D, 35 * D]]],
            0,
            0.0,
        ),
    ];
    for (name, parts, golden, tolerance) in cases {
        let got = geodesy::length(&parts).expect(name).get();
        let reference = vincenty_parts(&parts);
        let gap = (got as f64 - reference).abs();
        eprintln!("{name}: integer {got} mm, Vincenty {reference:.3} mm, |gap| {gap:.3} mm");
        assert_eq!(got, golden, "{name}: golden");
        assert!(gap <= tolerance, "{name}: {gap} mm off Vincenty");
    }
    assert_eq!(geodesy::length(&[]), Some(Mm::new(0)));
    for off in [[180 * D + 1, 0], [0, 90 * D + 1], [0, -90 * D - 1]] {
        assert_eq!(geodesy::length(&[vec![[0, 0], off]]), None, "{off:?}");
    }
    // A chord longer than the semi-major axis is refused, not bisected.
    assert_eq!(
        geodesy::length(&[vec![[0, 0], [90 * D, 0]]]),
        None,
        "90° chord"
    );
}

/// Python goldens for the committed SRC-NA-001 excerpt, by `FRAARCID`.
const EXCERPT: [(u32, u64); 20] = [
    (300006, 1_127_272),
    (300024, 143_805),
    (301550, 74_340),
    (304795, 5_813_046),
    (304972, 4_012_655),
    (304977, 1_128_163),
    (315770, 33_749),
    (315859, 2_362_521),
    (315860, 1_216_238),
    (315862, 3_921_939),
    (315863, 107_552),
    (315864, 215_789),
    (315865, 269_405),
    (328175, 21_443),
    (533302, 63_136),
    (534075, 36_193),
    (534076, 4_030_208),
    (700028, 85_234),
    (722929, 1_195),
    (900034, 439_297),
];

#[test]
fn a1_length_screen_preserves_claim_and_checks_both_tails() {
    // Independent GRS80 inverse via PROJ 9.5.1 gives 1,349,579,034.207 mm.
    // The old chord approximation is 24 mm longer on this segment.
    let mut arc = lines_table().rows.remove(0);
    arc.paths = vec![vec![
        ["-100".into(), "40".into()],
        ["-85".into(), "45".into()],
    ]];
    let key = u32::try_from(arc.arc).unwrap();
    // Exact bracketing of 200 * distance against 201 and 199 times
    // the claim. A shift in either direction changes a real verdict.
    for (claim, over) in [
        (1_342_864_710, 1),
        (1_342_864_711, 0),
        (1_356_360_838, 0),
        (1_356_360_839, 1),
    ] {
        arc.length_mm = Some(claim);
        let lines = std::slice::from_ref(&arc);
        let (measured, check) = roadbed::lengths(lines).unwrap();
        let (native, _) = roadbed::sources(lines, &[]).unwrap();
        eprintln!("claim {claim}, measured {:?}, {check:?}", measured[&key]);
        assert_eq!(native[0].length.get(), u64::try_from(claim).unwrap());
        assert_eq!(measured[&key], Mm::new(1_349_579_034));
        assert_eq!(check, LengthCheck { arcs: 1, over });
        assert_eq!(check.passes(), over == 0);
    }
}

#[test]
fn karney_inverse_matches_grs80_reference_in_both_directions() {
    // Independently evaluated using PROJ 9.5.1, Geod(ellps="GRS80").
    // Latitude 1° and the diagonal chord deliberately differ from v1.
    let references = [
        ([0, 0], [D, 0], 111_319_491),
        ([0, 0], [0, D], 110_574_389),
        ([-100 * D, 40 * D], [-85 * D, 45 * D], 1_349_579_034),
        ([15 * D, 40 * D], [-50 * D, 40 * D], 5_418_722_591),
        ([0, 0], [60 * D, 0], 6_679_169_448),
        ([0, 89 * D], [180 * D, 89 * D], 223_387_730),
        ([25 * D, 90 * D], [-85 * D, 40 * D], 5_572_436_699),
        ([-D, -90 * D], [113 * D, -90 * D], 0),
        ([0, -42 * D], [-1_000_000, -42_000_002_000], 82_851),
        (
            [179_990_000_000, 52 * D],
            [-179_990_000_000, 52 * D],
            1_373_560,
        ),
        ([-180 * D, 49 * D], [180 * D, 49 * D], 0),
    ];
    for (p, q, mm) in references {
        for (a, b) in [(p, q), (q, p)] {
            assert_eq!(
                geodesy::karney_length(&[vec![a, b]]),
                Some(Mm::new(mm)),
                "{a:?} -> {b:?}"
            );
        }
    }
    for point in [
        [180 * D + 1, 0],
        [0, -90 * D - 1],
        [i64::MIN, 0],
        [0, i64::MAX],
    ] {
        assert_eq!(geodesy::karney_length(&[vec![point]]), None);
    }
    for end in [60 * D + 1, 90 * D, 180 * D] {
        assert_eq!(geodesy::karney_length(&[vec![[0, 0], [end, 0]]]), None);
    }
    eprintln!(
        "{} bidirectional GRS80 vectors and seven domain refusals",
        references.len()
    );
}

#[test]
fn karney_rounds_only_the_whole_arc() {
    let measure = |parts: Parts| geodesy::karney_length(&parts).unwrap().get();
    assert_eq!(measure(vec![]), 0);
    assert_eq!(measure(vec![vec![], vec![[0, 0]]]), 0);
    // One step is 0.111319... mm. Splitting at a path boundary must
    // neither round each half separately nor count the 90 degree gap.
    let tiny = vec![[0, 0], [4, 0]];
    let far = vec![[90 * D, 0], [90 * D + 4, 0]];
    assert_eq!(measure(vec![tiny.clone()]), 0);
    assert_eq!(measure(vec![far.clone(), tiny.clone()]), 1);
    assert_eq!(measure(vec![tiny, far]), 1);
    let dense = (0..=10_000).map(|x| [x, 0]).collect();
    assert_eq!(measure(vec![dense]), 1_113);
    // Equal coordinates and paths with different numbers of inserted
    // vertices are allowed. A change in quadrature order on the same
    // equatorial geodesic must still agree at the final millimetre.
    let steps = [0, 110_000_000, 120_000_000, 7 * D, 7 * D, 32 * D, 60 * D];
    assert_eq!(measure(vec![steps.map(|x| [x, 0]).to_vec()]), 6_679_169_448);
    eprintln!("Disconnected, sub-mm and dense chainage conserved through the single rounding");
}

#[test]
fn a1_length_check() {
    let claim = Mm::new(1_000_000);
    let run = |over: u64, geodesic: u64| {
        let mut check = LengthCheck::default();
        for i in 0..1000 {
            let g = if i < over { geodesic } else { 1_000_000 };
            check.add(Mm::new(g), claim);
        }
        check
    };
    // 1.5% of arcs differ from MILES by more than 0.5%, in either direction:
    // the receipt fails.
    for geodesic in [1_005_001, 994_999] {
        let check = run(15, geodesic);
        eprintln!(
            "1.5% over at {geodesic}: {check:?} passes={}",
            check.passes()
        );
        assert_eq!((check.arcs, check.over), (1000, 15));
        assert!(!check.passes());
    }
    // Exactly 0.5% is not over, and exactly 1% of the arcs over still passes.
    assert_eq!(run(10, 1_005_000).over, 0);
    let one_percent = run(10, 1_005_001);
    assert_eq!(one_percent.over, 10);
    assert!(one_percent.passes());
    // The FACT baseline: deviations up to 0.27% at p99 pass.
    let mut baseline = LengthCheck::default();
    for i in 0..1000_u64 {
        let off = if i >= 990 { 2_700 } else { i % 27 * 100 };
        baseline.add(Mm::new(1_000_000 - off), claim);
    }
    eprintln!("p99 0.27% baseline: {baseline:?}");
    assert_eq!(baseline.over, 0);
    assert!(baseline.passes());

    // The committed excerpt passes on its own geometry, at the goldens, each
    // near Vincenty.
    let lines = lines_table();
    let (geodesic, check) = roadbed::lengths(&lines.rows).unwrap();
    eprintln!("excerpt: {check:?}");
    assert_eq!((check.arcs, check.over), (20, 0));
    assert!(check.passes());
    let got: Vec<(u32, u64)> = geodesic.iter().map(|(k, mm)| (*k, mm.get())).collect();
    assert_eq!(got, EXCERPT.to_vec());
    for arc in &lines.rows {
        let parts: Parts = arc
            .paths
            .iter()
            .map(|part| {
                part.iter()
                    .map(|[x, y]| {
                        let q = |t: &str| (t.parse::<f64>().unwrap() * 1e9).round() as i64;
                        [q(x), q(y)]
                    })
                    .collect()
            })
            .collect();
        let key = u32::try_from(arc.arc).unwrap();
        let reference = vincenty_parts(&parts);
        let gap = (geodesic[&key].get() as f64 - reference).abs();
        assert!(gap <= 2.0, "arc {key}: {gap} mm off Vincenty");
    }
    // A unit slip (metres taken for mm) fails the check on the same arcs.
    let mut metres = LengthCheck::default();
    for arc in &lines.rows {
        let key = u32::try_from(arc.arc).unwrap();
        metres.add(
            Mm::new(geodesic[&key].get() / 1000),
            Mm::new(u64::try_from(arc.length_mm.unwrap()).unwrap()),
        );
    }
    assert_eq!(metres.over, 20);
    assert!(!metres.passes());
}
