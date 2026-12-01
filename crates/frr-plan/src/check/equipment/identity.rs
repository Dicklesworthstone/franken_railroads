//! Canonical equipment input identity for simulation checkpoints. Counts and
//! variant tags distinguish empty collections, optional limits and different
//! evidence forms. Vehicle, axle, polygon and route order are consequential.
use super::*;

pub fn equipment_basis_digest(
    consist: ConsistRevision,
    vehicles: &[VehicleBasis],
    route: &[EquipmentSpan],
    scenario: Digest,
) -> Digest {
    let mut w = Writer(b"frr.plan.equipment-basis/v1\0".to_vec());
    w.0.extend(scenario.to_bytes());
    w.0.extend(consist.train.to_bytes());
    w.u32(consist.rev);
    w.0.extend(consist.digest.to_bytes());
    w.sequence(vehicles, |w, v| {
        w.0.extend(v.entity.to_bytes());
        w.u32(v.lading_revision);
        w.kind(v.kind);
        w.u32(v.length_mm);
        w.u32(v.truck_centres_mm);
        w.sequence(&v.axles, |w, a| {
            w.u32(a.offset_mm);
            w.u32(a.mass_kg);
        });
        w.outline(&v.loaded_outline);
    });
    w.sequence(route, |w, s| {
        let id = s.span.canonical_bytes();
        w.u64(id.len() as u64);
        w.0.extend(id);
        w.window(s.occupied);
        w.u32(s.restriction_revision);
        w.window(s.restrictions_valid);
        w.sequence(&s.restrictions, |w, r| {
            w.window(r.valid);
            match r.limit {
                Restriction::Closed => w.tag(0),
                Restriction::MaximumGrossKg(m) => {
                    w.tag(1);
                    w.u64(m);
                }
                Restriction::MaximumAxleKg(m) => {
                    w.tag(2);
                    w.u32(m);
                }
                Restriction::Condition(c) => {
                    w.tag(3);
                    w.condition(c);
                }
            }
        });
        w.rating(&s.rating);
        w.option(s.clearance.as_ref(), |w, c| {
            w.evidence(c.evidence);
            w.outline(&c.outline);
            w.u32(c.tolerance_mm);
            match c.curve {
                Curve::Tangent => w.tag(0),
                Curve::Arc {
                    signed_radius_mm,
                    cant_mm,
                    rail_centres_mm,
                } => {
                    w.tag(1);
                    w.0.extend(signed_radius_mm.to_be_bytes());
                    w.0.extend(cant_mm.to_be_bytes());
                    w.u32(rail_centres_mm);
                }
            }
        });
    });
    Digest::hash(&w.0)
}
struct Writer(Vec<u8>);
impl Writer {
    fn tag(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u32(&mut self, v: u32) {
        self.0.extend(v.to_be_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.0.extend(v.to_be_bytes());
    }
    fn window(&mut self, v: TickInterval) {
        self.0.extend(v.start.to_bytes());
        self.0.extend(v.end.to_bytes());
    }
    fn sequence<T>(&mut self, values: &[T], mut write: impl FnMut(&mut Self, &T)) {
        self.u64(values.len() as u64);
        for v in values {
            write(self, v);
        }
    }
    fn option<T>(&mut self, v: Option<T>, write: impl FnOnce(&mut Self, T)) {
        self.tag(u8::from(v.is_some()));
        if let Some(value) = v {
            write(self, value);
        }
    }
    fn outline(&mut self, p: &[Point]) {
        self.sequence(p, |w, p| {
            w.0.extend(p.x_mm.to_be_bytes());
            w.0.extend(p.z_mm.to_be_bytes());
        });
    }
    fn kind(&mut self, k: EquipmentKind) {
        self.tag(match k {
            EquipmentKind::Car => 0,
            EquipmentKind::Locomotive => 1,
        });
    }
    fn evidence(&mut self, e: Evidence) {
        match e {
            Evidence::ScenarioEnvelope(d) => {
                self.tag(0);
                self.0.extend(d.to_bytes());
            }
            Evidence::Estimated => self.tag(1),
            Evidence::Missing => self.tag(2),
        }
    }
    fn condition(&mut self, c: MovementCondition) {
        match c {
            MovementCondition::MaximumSpeedMmS(n) => {
                self.tag(0);
                self.u32(n);
            }
            MovementCondition::SpecialMovement(n) => {
                self.tag(1);
                self.u32(n);
            }
            MovementCondition::HeavyCarSpacing {
                above_kg,
                minimum_gap_mm,
            } => {
                self.tag(2);
                self.u64(above_kg);
                self.u32(minimum_gap_mm);
            }
        }
    }
    fn rating(&mut self, r: &StructureRating) {
        self.u32(r.revision);
        self.evidence(r.evidence);
        self.window(r.valid);
        match &r.form {
            RatingForm::IndividualEquipmentTable(rows) => {
                self.tag(0);
                self.sequence(rows, |w, row| {
                    w.kind(row.kind);
                    w.u32(row.length_mm.start);
                    w.u32(row.length_mm.end);
                    w.u64(row.normal_gross_kg);
                    w.option(row.maximum_gross_kg, Self::u64);
                    w.option(row.max_axle_kg, Self::u32);
                });
            }
            RatingForm::CombinationTable => self.tag(1),
            RatingForm::StandardLoadSystem => self.tag(2),
            RatingForm::InfluenceEnvelope => self.tag(3),
        }
        self.sequence(&r.above_normal, |w, c| w.condition(*c));
        self.sequence(&r.always, |w, c| w.condition(*c));
    }
}
