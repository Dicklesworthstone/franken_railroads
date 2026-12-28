//! BD-0036 test 9 `lane_ceiling_refusal` (plan §12.5, ID-42, LIC-3): an
//! Open-ceiling request whose read set includes ShareAlike is refused in the
//! 3xx authority/wall family and never widened.

use std::collections::BTreeSet;

use frr_core::{
    lane::{LicenceLane, PartnerId, PrivateScope, Taint},
    refusal::RcFamily,
};
use frr_net::ceiling::{CeilingRefusal, within_ceiling};

#[test]
fn lane_ceiling_refusal() {
    let open = Taint::default();
    let share_alike = Taint::new(BTreeSet::new(), true, BTreeSet::new());
    let partner = Taint::new(
        BTreeSet::new(),
        false,
        BTreeSet::from([PrivateScope::Partner(PartnerId::new(3))]),
    );

    // The read set joins an Open source and a ShareAlike one; the producer
    // need not use the ShareAlike source for it to count.
    let read_set = open.join(&share_alike);
    let refused = within_ceiling(LicenceLane::Open, &read_set).unwrap_err();
    eprintln!("Open ceiling over {:?}: {refused:?}", read_set.lane());
    assert_eq!(
        refused,
        CeilingRefusal {
            ceiling: LicenceLane::Open,
            lane: LicenceLane::ShareAlike,
        }
    );
    let code = refused.code().expect("RC-330 registered");
    assert_eq!(code.raw(), 330);
    assert_eq!(code.family(), Some(RcFamily::Authority));

    // Admission never widens: each read set passes only under a ceiling at or
    // above its own lane.
    let all = read_set.join(&partner);
    for (ceiling, taint, admitted) in [
        (LicenceLane::Open, &open, true),
        (LicenceLane::ShareAlike, &read_set, true),
        (LicenceLane::ShareAlike, &all, false),
        (LicenceLane::Private, &all, true),
        (LicenceLane::Open, &partner, false),
    ] {
        let verdict = within_ceiling(ceiling, taint);
        eprintln!("{ceiling:?} ceiling over {:?}: {verdict:?}", taint.lane());
        assert_eq!(verdict.is_ok(), admitted);
        if let Err(refusal) = verdict {
            assert_eq!(refusal.ceiling, ceiling);
            assert_eq!(refusal.lane, taint.lane());
        }
    }
}
