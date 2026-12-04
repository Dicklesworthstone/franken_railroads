//! Deterministic big-endian canonical encoding helpers for `frr-claim` (`OPEN-EPI-3`).
//!
//! Every canonical byte stream produced by `frr-claim` uses fixed-width
//! big-endian integers, length-prefixed slices/strings, and explicit variant
//! tags so `ClaimId` and projection vectors are bit-for-bit identical on
//! `x86_64` and `aarch64`.

use frr_core::digest::ContentHash;
use frr_core::ids::{AnchorRef, ClaimId, EvidenceCutId, PrincipalRef, UnitRef};
use frr_core::lane::{AttributionId, LicenceLane, PrivateScope, Taint};
use frr_core::refusal::{Refusal, RefusalBasis, RefusalCode};
use frr_core::time::witness::RecordStamp;
use frr_core::time::{
    AvailabilityWitnessRef, Bound, Bounds, DeliveryCursor, ReleaseStamp, SimCursor,
    SourceArtifactRef, Tick, TickInterval, UtcMillis,
};

pub(crate) fn put_u8(out: &mut Vec<u8>, v: u8) {
    out.push(v);
}

pub(crate) fn put_bool(out: &mut Vec<u8>, v: bool) {
    out.push(u8::from(v));
}

pub(crate) fn put_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}

pub(crate) fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

pub(crate) fn put_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_be_bytes());
}

pub(crate) fn put_i64(out: &mut Vec<u8>, v: i64) {
    out.extend_from_slice(&v.to_be_bytes());
}

pub(crate) fn put_i128(out: &mut Vec<u8>, v: i128) {
    out.extend_from_slice(&v.to_be_bytes());
}

pub(crate) fn put_u128(out: &mut Vec<u8>, v: u128) {
    out.extend_from_slice(&v.to_be_bytes());
}

pub(crate) fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    put_u64(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

pub(crate) fn put_str(out: &mut Vec<u8>, s: &str) {
    put_bytes(out, s.as_bytes());
}

pub(crate) fn put_hash(out: &mut Vec<u8>, h: ContentHash) {
    out.extend_from_slice(h.as_bytes());
}

pub(crate) fn put_claim_id(out: &mut Vec<u8>, id: ClaimId) {
    out.extend_from_slice(&id.to_bytes());
}

pub(crate) fn put_cut_id(out: &mut Vec<u8>, id: EvidenceCutId) {
    out.extend_from_slice(&id.to_bytes());
}

pub(crate) fn put_anchor(out: &mut Vec<u8>, a: AnchorRef) {
    out.extend_from_slice(&a.to_bytes());
}

pub(crate) fn put_unit_ref(out: &mut Vec<u8>, u: UnitRef) {
    out.extend_from_slice(&u.to_bytes());
}

pub(crate) fn put_source_artifact(out: &mut Vec<u8>, s: SourceArtifactRef) {
    put_hash(out, s.digest());
}

pub(crate) fn put_utc_millis(out: &mut Vec<u8>, ts: UtcMillis) {
    out.extend_from_slice(&ts.to_bytes());
}

pub(crate) fn put_tick(out: &mut Vec<u8>, t: Tick) {
    out.extend_from_slice(&t.to_bytes());
}

pub(crate) fn put_tick_interval(out: &mut Vec<u8>, iv: TickInterval) {
    put_tick(out, iv.start);
    put_tick(out, iv.end);
}

pub(crate) fn put_record_stamp(out: &mut Vec<u8>, stamp: RecordStamp) {
    out.extend_from_slice(&stamp.to_bytes());
}

pub(crate) fn put_release_stamp(out: &mut Vec<u8>, stamp: ReleaseStamp) {
    put_bytes(out, &stamp.to_bytes());
}

pub(crate) fn put_sim_cursor(out: &mut Vec<u8>, cursor: SimCursor) {
    out.extend_from_slice(&cursor.to_bytes());
}

pub(crate) fn put_principal_ref(out: &mut Vec<u8>, principal: PrincipalRef) {
    out.extend_from_slice(&principal.to_bytes());
}

pub(crate) fn put_delivery_cursor(out: &mut Vec<u8>, cursor: DeliveryCursor) {
    put_bytes(out, &cursor.to_bytes());
}

pub(crate) fn put_availability_witness(out: &mut Vec<u8>, witness: AvailabilityWitnessRef) {
    put_hash(out, witness.digest());
}

pub(crate) fn put_bounds_utc(out: &mut Vec<u8>, bounds: Bounds<UtcMillis>) {
    for b in [bounds.lower(), bounds.upper()] {
        match b {
            Bound::Unbounded => put_u8(out, 0),
            Bound::Closed(ts) => {
                put_u8(out, 1);
                put_utc_millis(out, *ts);
            }
            Bound::Open(ts) => {
                put_u8(out, 2);
                put_utc_millis(out, *ts);
            }
        }
    }
}

pub(crate) fn put_licence_lane(out: &mut Vec<u8>, lane: LicenceLane) {
    put_u8(
        out,
        match lane {
            LicenceLane::Open => 0,
            LicenceLane::ShareAlike => 1,
            LicenceLane::Private => 2,
        },
    );
}

pub(crate) fn put_attribution_id(out: &mut Vec<u8>, id: AttributionId) {
    put_hash(out, id.digest());
}

pub(crate) fn put_taint(out: &mut Vec<u8>, taint: &Taint) {
    put_u64(out, taint.attribution().len() as u64);
    for attr in taint.attribution() {
        put_attribution_id(out, *attr);
    }
    put_bool(out, taint.share_alike());
    put_u64(out, taint.private().len() as u64);
    for scope in taint.private() {
        match scope {
            PrivateScope::Partner(p) => {
                put_u8(out, 0);
                put_u32(out, p.get());
            }
            PrivateScope::Internal(src) => {
                put_u8(out, 1);
                put_str(out, src.as_str());
            }
        }
    }
}

pub(crate) fn put_refusal_code(out: &mut Vec<u8>, code: RefusalCode) {
    put_u16(out, code.raw());
}

pub(crate) fn put_refusal(out: &mut Vec<u8>, refusal: &Refusal) {
    put_refusal_code(out, refusal.code);
    put_u8(out, refusal.exit.0);
    put_str(out, refusal.family.as_str());
    put_str(out, &format!("{:?}", refusal.retry));
    put_str(out, &refusal.message);
    put_str(out, refusal.binding_rule.as_str());
    put_tick_interval(out, refusal.as_of);
    put_u64(out, refusal.basis.len() as u64);
    for b in &refusal.basis {
        match b {
            RefusalBasis::Legal { cite } => {
                put_u8(out, 0);
                put_hash(out, cite.digest());
            }
            RefusalBasis::Contractual { terms, clause } => {
                put_u8(out, 1);
                out.extend_from_slice(&terms.0.to_bytes());
                put_str(out, clause);
            }
            RefusalBasis::Proprietary { holder, terms } => {
                put_u8(out, 2);
                put_str(out, holder);
                put_option(out, terms.as_ref(), |o, t| {
                    o.extend_from_slice(&t.0.to_bytes());
                });
            }
            RefusalBasis::ProjectPolicy { policy } => {
                put_u8(out, 3);
                put_hash(out, policy.policy);
                put_u32(out, policy.revision);
            }
        }
    }
    put_u64(out, refusal.repairs.len() as u64);
    for r in &refusal.repairs {
        put_hash(out, r.reference.digest());
        put_u8(out, r.rank);
        out.extend_from_slice(&r.proposer.to_bytes());
        put_bytes(out, &r.dp.to_bytes());
        put_hash(out, r.proposal);
        put_u64(out, r.anchor.belief_rev.0);
        put_option(out, r.anchor.snapshot.as_ref(), |o, s| {
            o.extend_from_slice(&s.to_bytes());
        });
        put_bytes(out, &r.patch.schema.to_bytes());
        put_u64(out, r.patch.replace.len() as u64);
        for (path, val) in &r.patch.replace {
            put_str(out, &path.0);
            put_bytes(out, val);
        }
        put_str(out, &r.why);
        put_option(out, r.est_effect.as_ref(), |o, c| {
            put_claim_id(o, c.claim_id());
        });
    }
    put_u64(out, refusal.refs.len() as u64);
    for c in &refusal.refs {
        put_claim_id(out, c.claim_id());
    }
}

pub(crate) fn put_option<T, F>(out: &mut Vec<u8>, opt: Option<&T>, f: F)
where
    F: FnOnce(&mut Vec<u8>, &T),
{
    match opt {
        None => put_u8(out, 0),
        Some(v) => {
            put_u8(out, 1);
            f(out, v);
        }
    }
}

pub(crate) fn put_slice<T, F>(out: &mut Vec<u8>, slice: &[T], mut f: F)
where
    F: FnMut(&mut Vec<u8>, &T),
{
    put_u64(out, slice.len() as u64);
    for item in slice {
        f(out, item);
    }
}
