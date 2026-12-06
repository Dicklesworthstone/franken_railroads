//! BD-0025.3 tests 1-3: the `Taint` lattice laws (PO-SRC-2's lattice evidence). BD-0012.1's
//! `lane::taint_join_props` is the declarer's regression check of the same laws.

use std::collections::BTreeSet;

use frr_core::Blake3;
use frr_core::lane::{AttributionId, LicenceLane, PartnerId, PrivateScope, SrcId, Taint};

/// splitmix64: a fixed-seed generator, so every run draws the same pairs.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn scopes() -> Vec<PrivateScope> {
    vec![
        PrivateScope::Partner(PartnerId::new(1)),
        PrivateScope::Partner(PartnerId::new(2)),
        PrivateScope::Partner(PartnerId::new(3)),
        PrivateScope::Internal(SrcId::new("SRC-US-001").unwrap()),
    ]
}

fn obligation(i: u8) -> AttributionId {
    AttributionId::new(Blake3::from_bytes([i; 32]))
}

fn draw(rng: &mut Rng, all: &[PrivateScope]) -> Taint {
    let bits = rng.next();
    let attribution = (0..6u8)
        .filter(|i| bits >> i & 1 == 1)
        .map(obligation)
        .collect();
    let private = all
        .iter()
        .enumerate()
        .filter(|(i, _)| bits >> (8 + i) & 1 == 1)
        .map(|(_, s)| s.clone())
        .collect();
    Taint::new(attribution, bits >> 16 & 1 == 1, private)
}

/// `big` carries every obligation, scope and share-alike bit of `small`.
fn covers(big: &Taint, small: &Taint) -> bool {
    big.attribution().is_superset(small.attribution())
        && big.private().is_superset(small.private())
        && (big.share_alike() || !small.share_alike())
}

#[test]
fn taint_join_monotone() {
    let all = scopes();
    let mut rng = Rng(0x0025_0003);
    let mut sharealike_cases = 0u32;
    for _ in 0..10_000 {
        let (a, b, c) = (
            draw(&mut rng, &all),
            draw(&mut rng, &all),
            draw(&mut rng, &all),
        );
        if a.share_alike() != b.share_alike() {
            sharealike_cases += 1;
        }
        let ab = a.join(&b);
        assert!(
            covers(&ab, &a),
            "join shrank its left side: {a:?} v {b:?} = {ab:?}"
        );
        assert!(
            covers(&ab, &b),
            "join shrank its right side: {a:?} v {b:?} = {ab:?}"
        );
        assert_eq!(ab, b.join(&a), "join is not commutative");
        assert_eq!(ab.join(&c), a.join(&b.join(&c)), "join is not associative");
        assert_eq!(a.join(&a), a, "join is not idempotent");
        assert!(covers(&ab.join(&c), &ab), "taint shrank along a chain");
    }
    // The draw must exercise the share-alike bit in both directions, or the test proves nothing.
    assert!(
        sharealike_cases > 1_000,
        "only {sharealike_cases} mixed share-alike pairs"
    );
}

#[test]
fn lane_order() {
    let scope = scopes()[0].clone();
    for sa in [false, true] {
        for private in [false, true] {
            for attributed in [false, true] {
                let t = Taint::new(
                    if attributed {
                        BTreeSet::from([obligation(9)])
                    } else {
                        BTreeSet::new()
                    },
                    sa,
                    if private {
                        BTreeSet::from([scope.clone()])
                    } else {
                        BTreeSet::new()
                    },
                );
                let want = match (private, sa) {
                    (true, _) => LicenceLane::Private,
                    (false, true) => LicenceLane::ShareAlike,
                    (false, false) => LicenceLane::Open,
                };
                assert_eq!(
                    t.lane(),
                    want,
                    "sa={sa} private={private} attributed={attributed}"
                );
                assert_eq!(t.publishable_open(), want == LicenceLane::Open);
            }
        }
    }
    assert!(LicenceLane::Private > LicenceLane::ShareAlike);
    assert!(LicenceLane::ShareAlike > LicenceLane::Open);
}

#[test]
fn internal_only() {
    let scope = BTreeSet::from([scopes()[1].clone()]);
    let both = Taint::new(BTreeSet::new(), true, scope.clone());
    assert!(
        both.internal_only(),
        "share-alike plus a Private scope is LIC-6 internal-only"
    );
    assert!(!both.publishable_open());
    assert_eq!(both.lane(), LicenceLane::Private);
    // The join of a share-alike input and a Private input lands there too.
    let sa = Taint::new(BTreeSet::new(), true, BTreeSet::new());
    let private = Taint::new(BTreeSet::new(), false, scope);
    assert!(sa.join(&private).internal_only());
    for t in [sa, private, Taint::default()] {
        assert!(!t.internal_only(), "{t:?} is not internal-only");
    }
}
