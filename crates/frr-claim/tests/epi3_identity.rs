//! PO-EPI-3. Fixed synthetic Roadbed and Rule Book receipts at Gauge scope.
//! No native proceeding, service, geometry calculation or settlement is simulated here.
mod common;
mod epi;
use common::{base_leaf_request, h};
use frr_claim::{
    identity::{AccessSupport, require_subject},
    *,
};
use frr_core::{
    ContentHash,
    ids::AnchorRef,
    lane::{LicenceLane, Taint},
    money::Jurisdiction::{self, *},
    time::{SourceArtifactRef, UtcMillis},
};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Connection {
    span: String,
    geometry: String,
    holder: String,
    operator: String,
    maintainer: String,
    activity: String,
    resource: String,
    us_orders: [String; 2],
    ca_basis: [String; 2],
    radial_km: u32,
    track_km: u32,
    radius_km: u32,
    zone_4b_track_over_km: u32,
    mx_titles: [String; 2],
    mx_rights: [String; 2],
    mx_tariffs: [String; 2],
}
fn connection() -> Connection {
    epi::input("identity.toml")
}
fn hash(label: &str) -> ContentHash {
    ContentHash::hash(label.as_bytes())
}
fn witness(label: &str) -> WitnessRef {
    WitnessRef::from_digest(hash(label))
}
fn subject(label: &str) -> SubjectRef {
    SubjectRef::Object(LayerObjectVersionRef::from_digest(hash(label)))
}
fn span(label: &str, version: u32) -> SubjectRef {
    SubjectRef::Network(NetSpanVersionRef::new(hash(label), version))
}

// Construct on a resolved, content-checked cut. The title is a source.
// The holder, applicability, and individual measurements are separate citations.
fn leaf(
    target: SubjectRef,
    activity: EstimandRef,
    source: SourceArtifactRef,
    vintage: VintageRef,
    outcome: CategoryRef,
    citations: Vec<WitnessRef>,
) -> Claim<i64> {
    let mut ev = FixtureEvidence::new();
    let time = UtcMillis::new(1_700_000_000_000);
    let anchor = AnchorRef::from_digest(h(50));
    let used = ReadSetRef::from_digest(source.digest());
    let access = ReadSetRef::from_digest(h(32));
    ev.insert_anchor(anchor, time);
    ev.insert_read_set(used, [source.digest()].into());
    ev.insert_read_set(access, [source.digest()].into());
    ev.insert_cut_manifest(
        anchor,
        time,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible: used,
            dependencies: vec![CutDependency {
                digest: source.digest(),
                committed_anchor: anchor,
                committed_at: time,
                kind: DependencyKind::SourceBytes,
                release_bounds: None,
            }],
        },
    );
    let (cut, id) = resolve(
        &AsOf::new(anchor, time, InformationCut::TwinRecord, None),
        LicenceLane::Open,
        None,
        &ev,
    )
    .unwrap();
    ev.insert_resolved_cut(id, cut, [source.digest()].into(), time);
    ev.insert_producer_proof(ProducerAccessProof::bound(access, Taint::default(), h(33)));
    ev.insert_estimand(activity, About::Rule);
    let mut req = base_leaf_request(id, used, access, source);
    let support = Support::new(
        SpatialSupport::Point(target),
        PeriodRef::from_digest(h(11)),
        PopulationRef::from_digest(h(12)),
    );
    req.scope = ScopeKey::new(
        activity,
        support,
        vintage,
        RoleBinding::NotEvidenceForFitOrScore,
    );
    req.value = ClaimValue::Category(outcome);
    req.class = EvidenceClass::Synthetic;
    req.colour = EvidenceColour::Unrated;
    req.provenance = Provenance::new(vec![], vec![source], None, id, used, access, citations);
    let claim = Claim::source_leaf(req.clone(), &ev).unwrap();
    // Cross-check canonical identity through a separate adapter. Replacing
    // the instrument bytes behind an unchanged citation must be refused.
    let (mut reread, ..) = common::MemoryEvidenceReader::standard();
    reread.cuts.insert(id, [source.digest()].into());
    reread.read_sets.insert(used, [source.digest()].into());
    reread.read_sets.insert(access, [source.digest()].into());
    reread.recomputed_digests.insert(source, source.digest());
    assert_eq!(
        Claim::source_leaf(req.clone(), &reread).unwrap().id(),
        claim.id()
    );
    reread
        .recomputed_digests
        .insert(source, hash("substituted instrument"));
    assert_eq!(
        Claim::source_leaf(req, &reread)
            .unwrap_err()
            .code()
            .unwrap()
            .raw(),
        claim::ROW_DIGEST_FAILURE_CODE
    );
    assert_eq!(ev.resolved_cut_eligible(id), Some([source.digest()].into()));
    claim
}

fn no_retarget(original: SubjectRef, projection: &[SubjectRef], open: bool) {
    let claim = leaf(
        original,
        EstimandRef::from_digest(h(1)),
        SourceArtifactRef::from_digest(h(40)),
        VintageRef::from_digest(h(13)),
        CategoryRef::from_digest(h(15)),
        vec![],
    );
    let body = claim.to_canonical();
    require_subject(&claim, &[original], true).unwrap();
    let error = require_subject(&claim, projection, open).unwrap_err();
    eprintln!("{original:?} → {projection:?} open={open}: {error}");
    assert_eq!(error.row_name(), Some(ROW_INVALID_SUPPORT_OPERATION));
    assert_eq!(body, claim.to_canonical());
    assert_eq!(
        *claim.scope().support().space(),
        SpatialSupport::Point(original)
    );
}
#[test]
fn epi3_split_no_retarget() {
    let d = connection();
    no_retarget(span(&d.span, 1), &[span("east", 1), span("west", 1)], true);
    no_retarget(span(&d.span, 1), &[span("east", 1)], true);
}
#[test]
fn epi3_succession_no_retarget() {
    let d = connection();
    no_retarget(subject(&d.holder), &[subject("surviving-successor")], true);
}
#[test]
fn epi3_geometry_edit_no_retarget() {
    let d = connection();
    no_retarget(
        span(&d.geometry, 1),
        &[span("realigned-interchange-8", 2)],
        true,
    );
}
#[test]
fn epi3_resource_id_reuse_no_retarget() {
    let name = hash(&connection().resource);
    let object = |version| SubjectRef::Scenario(ScenarioObjectRef::new(name, version));
    no_retarget(object(1), &[object(2)], true);
}
#[test]
fn epi3_stale_span() {
    let d = connection();
    no_retarget(span(&d.span, 2), &[span(&d.span, 1)], true);
}
#[test]
fn epi3_unresolved_link() {
    no_retarget(subject(&connection().holder), &[], true);
}
#[test]
fn epi3_closed_component() {
    let carrier = subject(&connection().holder);
    no_retarget(carrier, &[carrier], false);
}
#[test]
fn epi3_wrong_affiliate() {
    let d = connection();
    no_retarget(subject(&d.holder), &[subject(&d.operator)], true);
}

impl Connection {
    fn receipt<'a>(
        &self,
        jurisdiction: Jurisdiction,
        title: &str,
        outcome: &str,
        predicates: &'a [WitnessRef],
    ) -> AccessSupport<'a> {
        AccessSupport {
            jurisdiction: Some(jurisdiction),
            instrument: SourceArtifactRef::from_digest(hash(title)),
            span: NetSpanVersionRef::from_digest(hash(&self.span)),
            activity: EstimandRef::from_digest(hash(&self.activity)),
            holder: witness(&self.holder),
            predicates,
            outcome: CategoryRef::from_digest(hash(outcome)),
        }
    }
    fn render(
        &self,
        r: &AccessSupport<'_>,
        citations: &[WitnessRef],
    ) -> Result<Claim<i64>, ClaimRefusal> {
        let mut cited = vec![witness(&self.holder), witness(&self.geometry)];
        cited.extend_from_slice(citations);
        let c = leaf(
            span(&self.span, 1),
            EstimandRef::from_digest(hash(&self.activity)),
            r.instrument,
            r.vintage()?,
            r.outcome,
            cited,
        );
        r.verify(&c)?;
        Ok(c)
    }
    fn compare(&self, a: AccessSupport<'_>, b: AccessSupport<'_>) {
        let left = self.render(&a, a.predicates).unwrap();
        let right = self.render(&b, b.predicates).unwrap();
        assert_eq!(left.scope().support(), right.scope().support());
        assert_eq!(a.holder, b.holder);
        assert_eq!(left.scope().estimand(), right.scope().estimand());
        for c in [&left, &right] {
            assert!(
                c.provenance()
                    .witnesses()
                    .contains(&witness(&self.geometry))
            );
            assert!(c.provenance().witnesses().contains(&a.holder));
        }
        assert_ne!(left.id(), right.id());
        assert_ne!(left.scope().vintage(), right.scope().vintage());
        assert!(a.verify(&right).is_err());
        assert!(b.verify(&left).is_err());
        assert!(
            self.render(
                &AccessSupport {
                    jurisdiction: None,
                    ..a
                },
                a.predicates
            )
            .is_err()
        );
        assert!(
            AccessSupport {
                jurisdiction: Some(if a.jurisdiction == Some(Us) { Ca } else { Us }),
                ..a
            }
            .verify(&left)
            .is_err()
        );
        assert!(
            AccessSupport {
                holder: witness(&self.operator),
                ..a
            }
            .verify(&left)
            .is_err()
        );
        assert!(
            AccessSupport {
                activity: EstimandRef::from_digest(h(7)),
                ..a
            }
            .verify(&left)
            .is_err()
        );
        assert!(
            AccessSupport {
                span: NetSpanVersionRef::from_digest(h(8)),
                ..a
            }
            .verify(&left)
            .is_err()
        );
        eprintln!(
            "{:?} fixed span and holder, changed instrument changes {:?} → {:?}",
            a.jurisdiction,
            left.id(),
            right.id()
        );
    }
}

#[test]
fn epi3_access_us() {
    epi::verify();
    let d = connection();
    let switch = [witness("registered switching proceeding")];
    let access = [witness("registered access proceeding")];
    let a = d.receipt(Us, &d.us_orders[0], "switching", &switch);
    let b = d.receipt(Us, &d.us_orders[1], "access", &access);
    assert!(d.render(&a, &access).is_err());
    assert!(d.render(&b, &switch).is_err());
    d.compare(a, b);
}

impl Connection {
    fn federal(&self) -> WitnessRef {
        witness(&format!(
            "federal/{}/{}/{}",
            self.holder, self.activity, self.span
        ))
    }
    fn distances(&self) -> [WitnessRef; 3] {
        [
            self.federal(),
            witness(&format!("radial-km/{}", self.radial_km)),
            witness(&format!("whole-siding-track-km/{}", self.track_km)),
        ]
    }
    // This is the single supplied 4B control, not a general zone schedule.
    fn zone_control(&self) -> Option<Claim<i64>> {
        if self.radial_km > self.radius_km || self.track_km <= self.zone_4b_track_over_km {
            return None;
        }
        let citations = self.distances();
        self.render(
            &self.receipt(Ca, &self.ca_basis[0], "4B", &citations),
            &citations,
        )
        .ok()
    }
}
#[test]
fn epi3_access_ca() {
    let d = connection();
    let radial = d.distances();
    let deemed = [d.federal(), witness("deeming decision"), radial[2]];
    let a = d.receipt(Ca, &d.ca_basis[0], "4B", &radial);
    let b = d.receipt(Ca, &d.ca_basis[1], "4B", &deemed);
    assert!(d.render(&a, &deemed).is_err());
    assert!(d.render(&b, &radial).is_err());
    let provincial = [witness("provincial"), radial[1], radial[2]];
    assert!(d.render(&a, &provincial).is_err());
    d.compare(a, b);
}
#[test]
fn epi3_ca_28_43_zone4b() {
    let d = connection();
    let cited = d.distances();
    let c = d.zone_control().unwrap();
    assert_eq!((d.radial_km, d.track_km), (28, 43));
    let expected = epi::expected();
    let zone = CategoryRef::from_digest(hash(expected["zone"].as_str().unwrap()));
    assert_eq!(c.value(), &ClaimValue::Category(zone));
    let a = d.receipt(Ca, &d.ca_basis[0], "4B", &cited);
    assert_ne!(cited[1], cited[2]);
    for w in cited {
        assert!(c.provenance().witnesses().contains(&w));
    }
    for absent in 0..cited.len() {
        let mut incomplete = cited.to_vec();
        incomplete.remove(absent);
        assert!(d.render(&a, &incomplete).is_err());
    }
    eprintln!(
        "supplied 28 radial / 43 by track, both independently cited under federal applicability"
    );
}
#[test]
fn epi3_ca_distance_swap() {
    let mut d = connection();
    let c = d.zone_control().unwrap();
    std::mem::swap(&mut d.radial_km, &mut d.track_km);
    assert!(d.zone_control().is_none());
    assert!(
        d.receipt(Ca, &d.ca_basis[0], "4B", &d.distances())
            .verify(&c)
            .is_err()
    );
    d.track_km = 43;
    assert!(d.zone_control().is_none(), "track alone");
    d.radial_km = 28;
    d.track_km = 28;
    assert!(d.zone_control().is_none(), "radius alone");
    eprintln!("swapped measurements and one-predicate controls do not establish 4B");
}

#[test]
fn epi3_access_mx() {
    let d = connection();
    let proof = |i: usize, j: usize| [witness(&d.mx_rights[i]), witness(&d.mx_tariffs[j])];
    let paso = proof(0, 0);
    let arrastre = proof(1, 1);
    let a = d.receipt(Mx, &d.mx_titles[0], "paso/segment", &paso);
    let b = d.receipt(Mx, &d.mx_titles[1], "arrastre/integral", &arrastre);
    for receipt in [a, b] {
        for wrong in [proof(0, 1), proof(1, 0)] {
            assert!(d.render(&receipt, &wrong).is_err());
        }
        let c = d.render(&receipt, receipt.predicates).unwrap();
        for agent in [&d.operator, &d.maintainer] {
            assert!(
                AccessSupport {
                    holder: witness(agent),
                    ..receipt
                }
                .verify(&c)
                .is_err()
            );
        }
    }
    d.compare(a, b);
}
