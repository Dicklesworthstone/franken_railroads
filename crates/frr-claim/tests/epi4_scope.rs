//! PO-EPI-4. Scope, entry-point parity and qualification at a pinned gate-use head.
mod common;
mod epi;
#[path = "support/qualification.rs"]
mod qualification;

use common::{base_leaf_request, h};
use frr_claim::{claim::lookup_row_by_name, promote::*, *};
use frr_core::{
    gauge_wire::CheckReceiptRef, ids::AnchorRef, lane::LicenceLane, time::SourceArtifactRef,
};
use qualification::*;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Records {
    actor: u32,
    heads: [u8; 2],
    runs: [u8; 2],
    decision: u8,
    use_spec: u8,
    subject: u8,
    other_subject: u8,
    conjunction: [u8; 2],
    selected: [u8; 2],
    specifications: [u8; 2],
    superseded: u8,
}

impl Records {
    fn decision(&self) -> FixtureGateUse {
        assert_eq!(self.actor, principal().id.get());
        FixtureGateUse {
            decision: h(self.decision),
            use_spec: h(self.use_spec),
            request_subject: h(self.subject),
            selected: self
                .selected
                .map(|key| CheckReceiptRef::new(h(key)))
                .to_vec(),
            verdict: FixtureVerdict::Pass,
            committed_at: head(self.heads[0]),
            visible_to: vec![principal()],
        }
    }

    fn legs(&self, c: &Case, at: &ClaimUse) -> Vec<CheckReceiptRef> {
        let (decision, spec) = c.record.request.gate_use.unwrap();
        c.ev.verify_gate_use(decision, spec, h(self.subject), at)
            .unwrap()
    }
}

fn fixture() -> (Case, Records) {
    let d: Records = epi::input("scope.toml");
    let mut c = Case::new();
    let input = d.decision();
    assert_eq!(input, gate());
    for (key, spec) in input.selected.iter().zip(d.specifications) {
        let receipt = c.ev.resolve_check(key).unwrap();
        assert_eq!(receipt.specification(), h(spec));
        assert_eq!(receipt.result(), passing_verdict());
        assert_eq!(c.ev.verified_manifest(*key).unwrap().run_root, h(d.runs[0]));
    }
    c.ev.insert_gate_use(input);
    c.positive();
    eprintln!("Shortline-1 pass, ledger {:?}, runs {:?}", d.heads, d.runs);
    (c, d)
}

fn code(row: &str, key: &str) -> u16 {
    let code = lookup_row_by_name(row).unwrap().code.raw();
    assert_eq!(Some(i64::from(code)), epi::expected()[key].as_integer());
    code
}
fn mismatch() -> u16 {
    code("Receipt scope mismatch", "scope_mismatch")
}
fn missing() -> u16 {
    code(
        "Cited as qualified without an admitting qualification receipt.",
        "missing_qualification",
    )
}

// A genuine, inspectable receipt, including its actual evaluation scope and
// standing, is preserved when it cannot qualify the requested outcome.
fn different_receipt(actual: ScopeKey, spec: Option<u8>, subject: Option<u8>) {
    let (mut c, d) = fixture();
    let body = c.ev.claim(c.claim).unwrap();
    let check = check(
        0,
        actual,
        LicenceLane::Open,
        c.record.checks[0].kind,
        h(spec.unwrap_or(d.specifications[0])),
        h(subject.unwrap_or(d.subject)),
        passing_verdict(),
    );
    let key = c.record.checks[0].reference;
    assert_ne!(c.ev.resolve_check(&key).unwrap(), check);
    c.ev.insert_verified_check(check.clone(), manifest(actual));
    c.rejected(mismatch());
    assert_eq!(c.ev.claim(c.claim).unwrap(), body);
    assert_eq!(c.ev.resolve_check(&key).unwrap(), check);
    assert_eq!(c.ev.verified_manifest(key).unwrap().scope, actual);
    assert_eq!(check.result(), passing_verdict());
}

#[test]
fn epi4_scope_estimand_mutation_fails() {
    let s = scope();
    different_receipt(
        ScopeKey::new(
            EstimandRef::from_digest(h(8)),
            *s.support(),
            s.vintage(),
            *s.role(),
        ),
        None,
        None,
    );
}
#[test]
fn epi4_scope_support_mutation_fails() {
    let s = scope();
    different_receipt(
        ScopeKey::new(s.estimand(), yard(7), s.vintage(), *s.role()),
        None,
        None,
    );
}
#[test]
fn epi4_scope_vintage_mutation_fails() {
    let s = scope();
    different_receipt(
        ScopeKey::new(
            s.estimand(),
            *s.support(),
            VintageRef::from_digest(h(8)),
            *s.role(),
        ),
        None,
        None,
    );
}
#[test]
fn epi4_scope_role_mutation_fails() {
    let s = scope();
    different_receipt(
        ScopeKey::new(
            s.estimand(),
            *s.support(),
            s.vintage(),
            role(EvidenceRole::Calibrate),
        ),
        None,
        None,
    );
}
#[test]
fn epi4_integrated_one_unqualified_noclaim() {
    let (mut c, d) = fixture();
    let s = ScopeKey::new(
        scope().estimand(),
        yard(7),
        scope().vintage(),
        *scope().role(),
    );
    let mut req = base_leaf_request(
        c.at.cut(),
        ReadSetRef::from_digest(h(31)),
        ReadSetRef::from_digest(h(32)),
        SourceArtifactRef::from_digest(h(33)),
    );
    req.scope = s;
    req.colour = EvidenceColour::Estimated;
    let binding = Claim::source_leaf(req, &c.ev).unwrap();
    c.ev.insert_claim(
        binding.to_canonical(),
        ClaimGuardMeta {
            scope: s,
            ..c.ev.claim_guard_meta(c.claim).unwrap()
        },
    );
    let ids = [c.claim, binding.id()];
    assert_eq!(
        reality_of(&ids, Some(c.claim), &c.at, &c.ev),
        Reality::NoClaim
    );
    c.record.bindings.push((binding.id(), s));
    c.advance(d.heads[0]);
    c.rejected(missing());
    assert_eq!(
        reality_of(&ids, Some(c.claim), &c.at, &c.ev),
        Reality::NoClaim
    );
}

fn envelope(c: &Case, mode: Mode, anchor: u8) -> GaugeEnvelope {
    GaugeEnvelope::new(
        mode,
        AnchorRef::from_digest(h(anchor)),
        None,
        vec![c.claim],
        None,
    )
}

// An independent fixed-layout serializer for the two concrete envelopes.
// No calls to Gauge's encoder. One Replay claim, no simulation or certificate.
fn reference(c: &Case, calibrated: bool) -> Vec<u8> {
    let mut bytes = vec![1];
    bytes.extend(AnchorRef::from_digest(h(50)).to_bytes());
    bytes.push(0);
    bytes.extend(1_u64.to_be_bytes());
    bytes.extend(c.claim.to_bytes());
    bytes.push(u8::from(calibrated));
    if calibrated {
        bytes.extend(EstimandRef::from_digest(h(1)).to_bytes());
        bytes.extend([0, 1]); // point, asset
        bytes.extend(AssetVersionRef::from_digest(h(2)).to_bytes());
        bytes.extend(PeriodRef::from_digest(h(14)).to_bytes());
        bytes.extend(PopulationRef::from_digest(h(15)).to_bytes());
        bytes.extend(VintageRef::from_digest(h(3)).to_bytes());
        bytes.extend([0, 1]); // assigned, validate
        bytes.extend(RolePlanRef::from_digest(h(4)).to_bytes());
        bytes.extend(SourceSliceRef::from_digest(h(5)).to_bytes());
        bytes.extend(c.record.receipt.to_bytes());
    }
    bytes.push(0);
    bytes
}

#[test]
fn epi4_envelope_no_flags_parity() {
    let (c, _) = fixture();
    let plain = envelope(&c, Mode::Replay, 50);
    assert_eq!(*plain.reality(), Reality::NoClaim);
    assert_eq!(plain.to_canonical_bytes(), reference(&c, false));
    let wire = serde_json::to_value(&plain).unwrap();
    let keys = [
        "mode",
        "anchor",
        "simulation",
        "claims",
        "reality",
        "certificate",
    ];
    assert_eq!(wire.as_object().unwrap().len(), keys.len());
    for name in keys {
        assert!(wire.get(name).is_some(), "{name}");
    }
    for name in ["effect", "flag", "flags"] {
        let mut injected = wire.clone();
        injected[name] = serde_json::json!(true);
        assert!(serde_json::from_value::<GaugeEnvelope>(injected).is_err());
    }
    let decoded: GaugeEnvelope = serde_json::from_value(wire).unwrap();
    assert_eq!(decoded, plain);
    let qualified = decoded.assessed(None, &c.at, &c.ev);
    assert_eq!(qualified.reality(), &c.promote().unwrap());
    assert_eq!(qualified.to_canonical_bytes(), reference(&c, true));
    let forged = serde_json::to_vec(&qualified).unwrap();
    assert!(serde_json::from_slice::<GaugeEnvelope>(&forged).is_err());
    let (unwitnessed, ..) = common::MemoryEvidenceReader::standard();
    assert_eq!(qualified.assessed(None, &c.at, &unwitnessed), plain);
    for (mode, anchor) in [(Mode::Sim, 50), (Mode::Replay, 51)] {
        assert_eq!(
            envelope(&c, mode, anchor)
                .assessed(None, &c.at, &c.ev)
                .reality(),
            &Reality::NoClaim
        );
    }
    #[cfg(feature = "mut-epi-reality-settable")]
    {
        let mut injected = plain.clone();
        injected.set_reality(c.promote().unwrap());
        assert_ne!(injected.reality(), plain.reality());
    }
    eprintln!("external client may inspect standing and cannot assign it");
    let probe = trybuild::TestCases::new();
    probe.pass("tests/ui/gauge_read.rs");
    probe.compile_fail("tests/ui/gauge_reality.rs");
}

#[test]
fn epi4_subject_mismatch() {
    let d: Records = epi::input("scope.toml");
    different_receipt(scope(), None, Some(d.other_subject));
}
#[test]
fn epi4_superseded_spec() {
    let d: Records = epi::input("scope.toml");
    different_receipt(scope(), Some(d.superseded), None);
}
#[test]
fn epi4_descriptive_as_confirmatory() {
    let (mut c, d) = fixture();
    let receipt = c.ev.resolve_check(&d.decision().selected[0]).unwrap();
    let standing = CalibrationStatus::Descriptive {
        scores: ScoreReceiptRef::from_digest(h(45)),
    };
    c.ev.set_qualification_status(c.claim, head(d.heads[0]), standing);
    c.rejected(missing());
    assert_eq!(
        c.ev.qualification_status(c.claim, head(d.heads[0])),
        Some(standing)
    );
    assert_eq!(
        receipt,
        c.ev.resolve_check(&d.decision().selected[0]).unwrap()
    );
}
#[test]
fn epi4_matched_control_passes() {
    epi::verify();
    let (c, d) = fixture();
    assert_eq!(d.legs(&c, &c.at), d.decision().selected);
    assert_eq!(
        reality_of(&[c.claim], None, &c.at, &c.ev),
        c.promote().unwrap()
    );
}

fn separate_runs(c: &mut Case, d: &Records) {
    let check = c.ev.resolve_check(&d.decision().selected[1]).unwrap();
    let m = CheckManifest {
        run_root: h(d.runs[1]),
        ..manifest(scope())
    };
    assert_ne!(h(d.runs[0]), m.run_root);
    assert_eq!(check.result(), passing_verdict());
    c.ev.insert_verified_check(check, m);
    assert_eq!(d.legs(c, &c.at), d.decision().selected);
}
#[test]
fn epi4_gate_use_different_runs_fail() {
    let (mut c, d) = fixture();
    separate_runs(&mut c, &d);
    assert!(c.record.same_run);
    c.rejected(mismatch());
}
#[test]
fn epi4_gate_use_same_run_pass() {
    let (c, d) = fixture();
    let selected = d.legs(&c, &c.at);
    assert_eq!(selected, d.decision().selected);
    for leg in selected {
        assert_eq!(c.ev.verified_manifest(leg).unwrap().run_root, h(d.runs[0]));
    }
    assert!(c.record.same_run);
    c.positive();
}
#[test]
fn epi4_gate_use_registered_conjunction_pass() {
    let (mut c, d) = fixture();
    separate_runs(&mut c, &d);
    c.rejected(mismatch());
    let join = FixtureGateUse {
        decision: h(d.conjunction[0]),
        use_spec: h(d.conjunction[1]),
        committed_at: head(d.heads[1]),
        ..d.decision()
    };
    c.record.request.gate_use = Some((join.decision, join.use_spec));
    c.record.same_run = false;
    c.advance(d.heads[1]);
    assert!(c.promote().is_err(), "unregistered join must fail");
    c.ev.insert_gate_use(join.clone());
    assert_eq!(d.legs(&c, &c.at), join.selected);
    c.positive();
}
#[test]
fn epi4_gate_use_head12_vs_head11() {
    let (mut c, d) = fixture();
    let past = c.replay();
    c.advance(d.heads[1]);
    let late = FixtureGateUse {
        committed_at: head(d.heads[1]),
        ..d.decision()
    };
    c.ev.insert_gate_use(late.clone());
    let visible = |at| {
        c.ev.verify_gate_use(late.decision, late.use_spec, late.request_subject, at)
    };
    let expected = epi::expected();
    for (i, at) in [&past, &c.at].into_iter().enumerate() {
        assert_eq!(
            Some(visible(at).is_ok()),
            expected["eligible_heads"][i].as_bool()
        );
    }
    let denied = visible(&past).unwrap_err();
    assert_eq!(denied.code.raw(), claim::ROW_STALE_ANCHOR_CODE);
    assert_eq!(
        promote(c.claim, c.record.request, &past, &c.ev).unwrap_err(),
        denied
    );
    assert_eq!(visible(&c.at).unwrap(), late.selected);
    c.positive();
}
#[test]
fn epi4_gate_use_undelivered_unchanged() {
    let (mut c, d) = fixture();
    let mut service = UseService::new_cached();
    service.assess(c.claim, &c.at, &c.ev).unwrap();
    let body = c.ev.claim(c.claim).unwrap();
    let absent =
        c.ev.verify_gate_use(h(168), h(d.use_spec), h(d.subject), &c.at)
            .unwrap_err();
    for verdict in [FixtureVerdict::Pass, FixtureVerdict::Fail] {
        c.ev.insert_gate_use(FixtureGateUse {
            visible_to: vec![],
            verdict,
            ..d.decision()
        });
        let denied = service.assess(c.claim, &c.at, &c.ev).unwrap_err();
        assert_eq!(denied, absent);
        assert_eq!(
            serde_json::to_vec(&c.promote().unwrap_err()).unwrap(),
            serde_json::to_vec(&absent).unwrap()
        );
        assert_eq!(c.ev.claim(c.claim).unwrap(), body);
        assert_eq!(reality_of(&[c.claim], None, &c.at, &c.ev), Reality::NoClaim);
    }
    c.ev.insert_gate_use(d.decision());
    c.positive();
}
