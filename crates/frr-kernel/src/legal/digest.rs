//! Commit the material inputs of the decision, independent of arena order.
//! Static physical specifications are already hashed by PhysicalAuthority.
//! Only selected units and their conflicting windows enter the dynamic cut.
use super::*;
use frr_net_schema::{
    AuthorityRegime,
    rights::{OperatingAction, TravelDirection},
};

fn len(b: &mut Vec<u8>, n: usize) {
    b.extend(u64::try_from(n).expect("in-memory length").to_be_bytes())
}
fn bytes(b: &mut Vec<u8>, v: &[u8]) {
    len(b, v.len());
    b.extend(v)
}
fn option<const N: usize>(b: &mut Vec<u8>, v: Option<[u8; N]>) {
    b.push(u8::from(v.is_some()));
    if let Some(x) = v {
        b.extend(x)
    }
}
impl AuthorityRequest {
    pub fn id(&self) -> RequestId {
        let mut b = b"frr.kernel.authority.request.v1\0".to_vec();
        b.extend(self.train.key().to_bytes());
        b.push(match self.purpose {
            Purpose::Run => 0,
            Purpose::EnterSiding => 1,
            Purpose::HoldMain => 2,
        });
        len(&mut b, self.units.len());
        for u in &self.units {
            b.extend(u.to_bytes());
        }
        RequestId(ContentHash::hash(&b))
    }
}

fn train(b: &mut Vec<u8>, v: &impl AuthorityView, t: &TrainAtUnit) {
    let m = &t.movement;
    b.extend(m.leg.digest().to_bytes());
    b.extend(m.length_mm.to_be_bytes());
    b.extend(m.class.0.to_be_bytes());
    b.extend(m.clear_by.to_bytes());
    b.extend(m.operating_carrier.to_bytes());
    option(b, m.commercial_carrier.map(|c| c.to_bytes()));
    b.push(match m.action {
        OperatingAction::Transit => 0,
        OperatingAction::Pickup => 1,
        OperatingAction::Setout => 2,
        OperatingAction::Interchange => 3,
    });
    bytes(b, m.traffic.as_bytes());
    for pair in [m.leg_endpoints, m.shipment_endpoints] {
        option(b, pair.map(|p| p.origin.to_bytes()));
        option(b, pair.map(|p| p.destination.to_bytes()));
    }
    len(b, t.next);
    len(b, t.position);
    option(b, t.head.map(|u| u.to_bytes()));
    option(b, t.tail.map(|u| u.to_bytes()));
    b.push(u8::from(t.stopped));
    option(b, t.grant.map(|g| g.to_bytes()));
    b.push(u8::from(t.limit.is_some()));
    if let Some(l) = t.limit {
        len(b, l.through);
        b.extend(l.expires.to_bytes())
    }
    b.push(u8::from(m.cut.is_some()));
    if let Some(c) = &m.cut {
        option(b, c.lead.map(|u| u.to_bytes()));
        option(b, c.receiving.map(|u| u.to_bytes()));
        len(b, c.crew.len());
        b.push(u8::from(c.engine.is_some()));
        for id in c.equipment() {
            b.extend(id.to_bytes());
            option(b, v.equipment_holder(id).map(|g| g.to_bytes()))
        }
    }
    len(b, m.path.len());
    for step in &m.path {
        b.extend(step.unit.to_bytes());
        b.extend(step.dispatcher.to_bytes());
        b.push(u8::from(step.direction == Direction::Reverse));
        b.push(u8::from(step.stand_clear));
        b.push(u8::from(step.signal_clear));
        use AuthorityRegime::*;
        let tag = match step.authority {
            SignalIndication => 0,
            TrackWarrant => 1,
            DirectTrafficControl => 2,
            OccupancyControl => 3,
            YardLimits => 4,
            OtherDeclared(_) => 5,
        };
        b.push(tag);
        if let OtherDeclared(n) = step.authority {
            b.extend(n.to_be_bytes())
        }
        len(b, step.path.len());
        for p in &step.path {
            bytes(b, &p.span.canonical_bytes());
            b.push(u8::from(p.direction == TravelDirection::Decreasing))
        }
    }
}

fn limits(b: &mut Vec<u8>, conditions: &Conditions) {
    len(b, conditions.windows.len());
    for w in conditions.windows() {
        b.extend(w.source.to_bytes());
        b.extend(w.from.to_bytes());
        b.extend(w.to.to_bytes());
        len(b, w.units.len());
        for u in &w.units {
            b.extend(u.to_bytes());
        }
    }
    len(b, conditions.orders.len());
    for r in conditions.orders() {
        b.extend(r.source.to_bytes());
        b.extend(r.revision.to_bytes());
        b.extend(r.network_version.canonical_bytes());
        b.extend(r.applies_to.0.to_be_bytes());
        b.extend(r.max_mm_s.to_be_bytes());
        b.extend(r.from.to_bytes());
        option(b, r.to.map(|x| x.to_bytes()));
        len(b, r.coverage.len());
        for (id, s) in &r.coverage {
            b.extend(id.to_bytes());
            bytes(b, &s.canonical_bytes());
        }
    }
}

pub(super) fn view(
    v: &impl AuthorityView,
    reqs: &BTreeMap<RequestId, &AuthorityRequest>,
    rules: &AuthorityRules,
) -> ContentHash {
    let mut b = b"frr.kernel.authority.view.v2\0".to_vec();
    b.extend(v.at().to_bytes());
    b.extend(rules.binding().to_bytes());
    b.extend(v.rule_binding().to_bytes());
    b.extend(ContentHash::hash(&v.physical().canonical_bytes()).to_bytes());
    limits(&mut b, v.conditions());
    let mut keys = BTreeSet::new();
    let mut units = BTreeSet::new();
    len(&mut b, reqs.len());
    for (id, r) in reqs {
        b.extend(id.0.to_bytes());
        keys.insert(r.train);
        for &u in &r.units {
            units.insert(u);
            units.extend(rules.conflicts(u));
        }
    }
    len(&mut b, keys.len());
    for key in keys {
        b.extend(key.key().to_bytes());
        b.push(u8::from(v.conditions().secured(key.key())));
        let timing = v
            .conditions()
            .timing
            .iter()
            .filter(|((t, _), _)| *t == key)
            .collect::<Vec<_>>();
        len(&mut b, timing.len());
        for ((_, u), row) in timing {
            b.extend(u.to_bytes());
            timed(&mut b, *row);
        }
        if let Some(t) = v.train(key) {
            b.push(1);
            train(&mut b, v, &t)
        } else {
            b.push(0)
        }
    }
    len(&mut b, units.len());
    for id in units {
        b.extend(id.to_bytes());
        if rules.track(id).is_some() {
            b.push(u8::from(v.unit(id).in_window));
            if let Some(s) = v.conditions().shared(id) {
                b.push(1);
                protection(&mut b, s);
            } else {
                b.push(0)
            }
        }
    }
    ContentHash::hash(&b)
}

fn timed(b: &mut Vec<u8>, row: TimingRow) {
    b.extend(row.pin.as_bytes());
    row.key.encode(b);
    b.push(row.use_ as u8);
}

// Include every data-dependent shortfall premise. BTreeMap traversal and
// normalized fouling limits make different delivery orders converge.
fn protection(b: &mut Vec<u8>, s: &SharedTrack) {
    match s.sight {
        VisibilityBasis::Unknown => b.push(0),
        VisibilityBasis::Declared { range_mm, card } => {
            b.push(1);
            b.extend(range_mm.to_be_bytes());
            b.extend(card.as_bytes());
        }
        VisibilityBasis::RangeOfVision {
            range_mm,
            fraction_milli,
            source,
        } => {
            b.push(2);
            b.extend(range_mm.to_be_bytes());
            b.extend(fraction_milli.to_be_bytes());
            b.extend(source.to_bytes());
        }
    }
    len(b, s.limits.len());
    for l in &s.limits {
        b.extend(l.turnout.0.to_be_bytes());
        b.extend(l.at_mm.to_be_bytes());
    }
    len(b, s.positions.len());
    for p in s.positions.values() {
        b.extend(p.holder.to_bytes());
        b.extend(p.from_mm.to_be_bytes());
        b.extend(p.to_mm.to_be_bytes());
        b.extend(p.as_of.to_bytes());
        b.push(u8::from(p.moving));
    }
    len(b, s.plans.len());
    for (&t, p) in &s.plans {
        b.extend(t.key().to_bytes());
        timed(b, p.row);
        b.extend(p.max_mm_s.to_be_bytes());
        b.extend(p.min_decel_mm_s2.to_be_bytes());
        b.extend(p.reaction_ms.to_be_bytes());
        b.extend(p.error_mm.to_be_bytes());
        b.extend(p.classes.0.to_be_bytes());
        match p.basis {
            SeparationBasis::Intervals => b.push(0),
            SeparationBasis::Serialized => b.push(1),
            SeparationBasis::AdmittedAbstraction { card, support } => {
                b.push(2);
                b.extend(card.as_bytes());
                b.extend(support.as_bytes());
            }
        }
    }
    len(b, s.abstractions.len());
    for a in s.abstractions.values() {
        b.extend(a.card.as_bytes());
        b.extend(a.support.as_bytes());
        b.extend(a.class.0.to_be_bytes());
        b.extend(a.segment.to_bytes());
        b.extend(a.max_mm_s.to_be_bytes());
    }
    len(b, s.contact.len());
    for a in s.contact.values() {
        b.extend(a.mover.key().to_bytes());
        b.extend(a.target.to_bytes());
        b.extend(a.grant.to_bytes());
        b.extend(a.joining_mm_s.to_be_bytes());
        b.extend(a.approach.max_mm_s.to_be_bytes());
        b.extend(a.approach.stop_mm.to_be_bytes());
        a.approach.bound.0.encode(b);
        b.push(a.approach.bound.1 as u8);
    }
    len(b, s.halted.len());
    for t in &s.halted {
        b.extend(t.key().to_bytes())
    }
}

impl AuthorityRules {
    /// Compile once per network. Display projections never participate in
    /// either a decision or its binding.
    pub(crate) fn bind(
        network: frr_net_schema::TwinVersion,
        clock: OperatingClock,
        physical: &PhysicalAuthority,
        tracks: &BTreeMap<UnitId, Track>,
        segments: &BTreeMap<SegId, SegmentLayout>,
        locks: &BTreeMap<UnitId, BTreeSet<IlId>>,
    ) -> ContentHash {
        let mut b = b"frr.kernel.authority.rules.v1\0".to_vec();
        b.extend(network.canonical_bytes());
        b.extend(clock.tick_zero.get().to_be_bytes());
        b.extend(clock.epoch.to_bytes());
        b.extend(physical.specification_digest().to_bytes());
        len(&mut b, tracks.len());
        for (&id, track) in tracks {
            b.extend(id.to_bytes());
            let u = &track.unit;
            b.extend(u.control.digest().to_bytes());
            b.extend(u.dispatcher.to_bytes());
            b.extend(u.length_mm.to_be_bytes());
            b.push(u.tracks);
            b.push(match track.usage {
                TrackUse::Through => 0,
                TrackUse::Siding => 1,
                TrackUse::Receiving => 2,
                TrackUse::Yard => 3,
            });
            b.extend(u.coverage.valid.from.to_be_bytes());
            option(&mut b, u.coverage.valid.to.map(|k| k.to_be_bytes()));
            let mut spans = u
                .coverage
                .spans
                .iter()
                .map(|s| s.canonical_bytes())
                .collect::<Vec<_>>();
            spans.sort_unstable();
            len(&mut b, spans.len());
            for span in spans {
                bytes(&mut b, &span)
            }
        }
        len(&mut b, segments.len());
        for (id, layout) in segments {
            b.extend(id.to_bytes());
            len(&mut b, layout.units.len());
            for unit in &layout.units {
                b.extend(unit.to_bytes());
            }
        }
        len(&mut b, locks.len());
        for (id, ids) in locks {
            b.extend(id.to_bytes());
            len(&mut b, ids.len());
            for lock in ids {
                b.extend(lock.0.to_be_bytes());
            }
        }
        ContentHash::hash(&b)
    }
}
