//! The radial point, holding place and full terminal siding extent
//! come from different scoped decisions. None is a tariff or a quote.
use super::{
    manifest::{PIN, stub},
    railway::*,
};
use frr_core::quantity::Mm;
use frr_net::{
    rights::{
        canada::{Assessment, Holding, Method, Order, Radius, Siding, Witness, Zone},
        view::{Answer, Permission, Predicate},
    },
    schema::{FacilityId, InterchangeId, Jurisdiction, RightId, rights::OperatingAction::Setout},
};

const FAR: u32 = 2;
const NEAR: u32 = 6;

#[derive(Clone, Copy, Debug)]
struct Case {
    holding: &'static str,
    radius: &'static str,
    zone: &'static str,
    order: Option<&'static str>,
}
const EXTENT: Case = Case {
    holding: "ca-place",
    radius: "ca-28",
    zone: "ca-4a",
    order: None,
};
const POINT: Case = Case {
    zone: "ca-4b",
    ..EXTENT
};

fn fields<const N: usize>(name: &str) -> [&'static str; N] {
    stub(name)
        .predicate
        .split('|')
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}
fn measure(s: &str) -> Mm {
    Mm::new(s.parse().unwrap())
}

impl Case {
    fn enroll(self, r: &mut Railway, station: u32) {
        let (first, last, entry, exit) = match station {
            NEAR => (1, 2, "ca-short-entry", "ca-short-terminal"),
            FAR => (3, 4, "ca-through", "ca-terminal"),
            _ => panic!("unmapped interchange"),
        };
        r.grant(first, 1, entry);
        r.grant(last, 2, exit);
        let junction = stub(self.holding);
        let eligible = stub(self.radius);
        let rate = stub(self.zone);
        let terminal = stub(exit);
        for input in [junction, eligible, rate] {
            assert_eq!(input.receipt.span, terminal.receipt.span);
            assert_eq!(input.receipt.cut, terminal.receipt.cut);
            assert_eq!(input.receipt.window, terminal.receipt.window);
        }
        assert_eq!(
            junction.predicate.split('|').next().unwrap(),
            station.to_string()
        );
        r.change(station, station.into(), true, Some(junction));
        // A connected junction can lack the s.111 holding-place predicate.
        // Preserve the missing receipt as evidence without enrolling a finding.
        if junction.premise() == "car_holding" {
            return;
        }
        assert_eq!(junction.premise(), "applies");
        let holding = if junction.predicate.ends_with("dated_agency_finding") {
            Holding::AgencyFinding(junction.claim())
        } else {
            assert!(junction.predicate.ends_with("|holding"));
            Holding::Storage(junction.claim())
        };
        let [low, high, method] = fields(self.radius);
        assert_eq!(method, "straight_line_hypothesis");
        let radius = Radius {
            low: measure(low),
            high: measure(high),
            method: Method::StraightLineHypothesis,
            evidence: eligible.claim(),
        };
        let [near, far, radial, _] = fields(self.zone);
        let siding = Siding {
            near: measure(near),
            far: measure(far),
            carrier: party(2),
            path: vec![directed(terminal.receipt.span)],
            evidence: rate.claim(),
            radius: Radius {
                low: measure(radial),
                high: measure(radial),
                method: Method::StraightLineHypothesis,
                evidence: proof(&format!("siding {radial}")),
            },
        };
        let order = self.order.map(|name| {
            let decision = stub(name);
            let [who, service, which] = fields(name);
            assert_eq!(decision.receipt.span, terminal.receipt.span);
            Order {
                shipper: party(who.parse().unwrap()),
                point: FacilityId::new(service.parse().unwrap()),
                interchange: InterchangeId::new_checked(which.parse().unwrap()),
                valid: validity(decision.receipt.window),
                evidence: decision.claim(),
                rule: decision.rule(),
            }
        });
        let assessment = Assessment {
            right: RightId::new(last),
            interchange: InterchangeId::new_checked(station),
            point: FacilityId::new(3),
            holding,
            radius,
            siding,
            order,
            time: clock(terminal),
            evidence: proof(&format!("interchange {station} {self:?}")),
            interchange_rule: junction.rule(),
            radial_rule: eligible.rule(),
            zone_rule: rate.rule(),
        };
        r.book.interswitching(assessment).unwrap();
    }
    fn run(self) -> Answer {
        let mut r = Railway::new(Jurisdiction::Ca);
        self.enroll(&mut r, FAR);
        r.run(&freight(Setout), during(TEN, TEN + HOUR))
    }
    fn witness(self, answer: &Answer) -> Witness {
        assert_eq!(answer.permission, Permission::Supported);
        assert_eq!(answer.legs.len(), 2);
        let leg = &answer.legs[1];
        assert_eq!(leg.handoff, Some(InterchangeId::new_checked(FAR)));
        assert_eq!(leg.interswitching.len(), 1);
        let w = &leg.interswitching[0];
        assert_eq!(w.right, leg.right);
        assert_eq!(w.siding.path, leg.route);
        assert_eq!(w.point, leg.from_to.destination);
        assert_eq!(w.siding.carrier, leg.operator);
        assert_eq!(w.radius.method, Method::StraightLineHypothesis);
        assert_eq!(w.interchange_rule, stub(self.holding).rule());
        assert_eq!(w.radial_rule, stub(self.radius).rule());
        assert_eq!(w.zone_rule, stub(self.zone).rule());
        assert_eq!(
            w.order.as_ref().map(|o| o.rule),
            self.order.map(|k| stub(k).rule())
        );
        for k in [self.holding, self.radius, self.zone]
            .into_iter()
            .chain(self.order)
        {
            assert!(leg.handoff_evidence.contains(&stub(k).claim()), "{k}");
        }
        eprintln!(
            "PO-NET-17 manifest={PIN} s111={:?} radius={:?} order={:?} zone={:?} assessment={}",
            w.interchange_rule,
            w.radial_rule,
            w.order.as_ref().map(|o| o.rule),
            w.zone_rule,
            w.assessment
        );
        w.clone()
    }
}
fn rejection(a: &Answer, state: Permission, why: Predicate, key: &str) {
    assert_eq!(a.permission, state);
    assert!(a.legs.is_empty());
    assert!(
        a.findings
            .iter()
            .any(|f| f.leg == 1 && f.predicate == why && f.evidence.contains(&stub(key).claim())),
        "{a:?}"
    );
}

#[test]
fn ca_zone4b_28km_43tk() {
    let w = POINT.witness(&POINT.run());
    assert_eq!(w.radius.low, Mm::new(28_000_000));
    assert_eq!(w.radius.high, w.radius.low);
    assert_eq!(w.siding.near, Mm::new(43_000_000));
    assert_eq!(w.siding.near, w.siding.far);
    assert_eq!(fields::<4>(POINT.zone)[3], "4B");
    assert_eq!(w.zone, Zone::FourB);
}

#[test]
fn ca_zone4a_39_43tk() {
    let a = EXTENT.witness(&EXTENT.run());
    let b = POINT.witness(&POINT.run());
    assert_eq!(a.siding.near, Mm::new(39_000_000));
    assert_eq!(a.siding.far, b.siding.far);
    assert_eq!(a.siding.path, b.siding.path);
    assert_eq!(a.radius, b.radius);
    assert_eq!(a.holding, b.holding);
    assert_ne!(a.assessment, b.assessment);
    assert_eq!(fields::<4>(EXTENT.zone)[3], "4A");
    assert_eq!(a.zone, Zone::FourA);
    assert_eq!(b.zone, Zone::FourB);
}

#[test]
fn ca_swap_distances() {
    let swapped = Case {
        zone: "ca-swap",
        radius: "ca-43",
        ..POINT
    };
    assert_eq!(stub(swapped.radius).premise(), "outside");
    rejection(
        &swapped.run(),
        Permission::OutsideScope,
        Predicate::CanadianRadius,
        swapped.radius,
    );
    let only_siding = Case {
        zone: swapped.zone,
        ..POINT
    };
    assert_eq!(stub(swapped.zone).premise(), "outside");
    rejection(
        &only_siding.run(),
        Permission::OutsideScope,
        Predicate::CanadianZone,
        swapped.zone,
    );
}

#[test]
fn ca_nearer_junction_missing_s111() {
    let mut r = Railway::new(Jurisdiction::Ca);
    let near = Case {
        holding: "ca-no-holding",
        radius: "ca-near-radius",
        zone: "ca-near-zone",
        order: None,
    };
    near.enroll(&mut r, NEAR);
    let q = freight(Setout);
    let absent = r.run(&q, at(TEN));
    rejection(
        &absent,
        Permission::Unresolved,
        Predicate::CanadianHoldingPlace,
        near.holding,
    );
    assert_eq!(absent.handoffs.len(), 1);
    assert_eq!(absent.adjacency.len(), 1);
    POINT.enroll(&mut r, FAR);
    let alternate = r.run(&q, at(TEN));
    let far = POINT.witness(&alternate);
    assert_eq!(alternate.adjacency.len(), 2);
    assert_eq!(alternate.handoffs.len(), 2);
    assert!(
        alternate
            .findings
            .iter()
            .any(|f| f.predicate == Predicate::CanadianHoldingPlace
                && f.evidence.contains(&stub(near.holding).claim()))
    );
    assert!(
        !alternate.legs[1]
            .handoff_evidence
            .contains(&stub(near.holding).claim())
    );
    assert!(measure(fields::<3>(near.radius)[1]) < far.radius.low);
    assert!(span(6).length() < span(2).length());
}

#[test]
fn ca_agency_finding_positive() {
    let missing = Case {
        holding: "ca-no-place",
        ..POINT
    };
    rejection(
        &missing.run(),
        Permission::Unresolved,
        Predicate::CanadianHoldingPlace,
        missing.holding,
    );
    let finding = Case {
        holding: "ca-agency",
        ..POINT
    };
    let w = finding.witness(&finding.run());
    assert_eq!(
        w.holding,
        Holding::AgencyFinding(stub(finding.holding).claim())
    );
    assert_ne!(w.assessment, POINT.witness(&POINT.run()).assessment);
}

#[test]
fn ca_radial_straddle_unresolved() {
    let case = Case {
        radius: "ca-straddle",
        ..POINT
    };
    assert_eq!(stub(case.radius).premise(), "radius");
    rejection(
        &case.run(),
        Permission::Unresolved,
        Predicate::CanadianRadius,
        case.radius,
    );
}

#[test]
fn ca_deeming_order_wrong_shipper() {
    let other = Case {
        radius: "ca-43",
        order: Some("ca-other"),
        ..POINT
    };
    assert_eq!(stub("ca-other").premise(), "outside");
    rejection(
        &other.run(),
        Permission::OutsideScope,
        Predicate::CanadianOrder,
        "ca-other",
    );
    let named = Case {
        order: Some("ca-order"),
        ..other
    };
    let w = named.witness(&named.run());
    assert_eq!(stub("ca-order").premise(), "applies");
    assert_eq!(w.order.unwrap().shipper, party(70));
    assert!(w.radius.low > Mm::new(30_000_000));
    assert_eq!(w.zone, Zone::FourB);
}
