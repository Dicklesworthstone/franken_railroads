use std::collections::{BTreeMap, BTreeSet};

use frr_claim::{TimeBound, ValidWindow};
use frr_core::{
    ContentHash,
    crs::{GeoPoint, LinearReferenceValue},
    gauge_wire::{decode_civil_instant, encode_civil_instant},
    ids::{ClaimId, EvidenceCutId},
    key::{AssetId, CapitalProjectRef, InterchangeId, PartyId, Sha256, SnapshotId},
    lane::{AttributionId, LicenceLane, PartnerId, PrivateScope, SrcId, Taint},
    time::{CivilDate, CivilInstant, UtcMillis, witness::RecordStamp},
};
use serde::{Serialize, de::DeserializeOwned};

use crate::SchemaError;

pub(crate) fn count(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&(n as u64).to_be_bytes());
}

pub(crate) fn put_bool(out: &mut Vec<u8>, value: bool) {
    out.push(u8::from(value));
}

pub(crate) fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_be_bytes());
}

pub(crate) fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes());
}

pub(crate) fn put_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_be_bytes());
}

pub(crate) fn put_i64(out: &mut Vec<u8>, value: i64) {
    out.extend_from_slice(&value.to_be_bytes());
}

pub(crate) fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    count(out, bytes.len());
    out.extend_from_slice(bytes);
}

pub(crate) fn put_str(out: &mut Vec<u8>, s: &str) {
    put_bytes(out, s.as_bytes());
}

pub(crate) fn put_opt<T>(out: &mut Vec<u8>, opt: Option<&T>, f: impl FnOnce(&T, &mut Vec<u8>)) {
    match opt {
        None => out.push(0),
        Some(v) => {
            out.push(1);
            f(v, out);
        }
    }
}

pub(crate) fn put_vec<T>(out: &mut Vec<u8>, items: &[T], mut f: impl FnMut(&T, &mut Vec<u8>)) {
    count(out, items.len());
    for item in items {
        f(item, out);
    }
}

pub(crate) fn put_set<T>(
    out: &mut Vec<u8>,
    items: &BTreeSet<T>,
    mut f: impl FnMut(&T, &mut Vec<u8>),
) {
    count(out, items.len());
    for item in items {
        f(item, out);
    }
}

pub(crate) fn put_map<K, V>(
    out: &mut Vec<u8>,
    map: &BTreeMap<K, V>,
    mut fk: impl FnMut(&K, &mut Vec<u8>),
    mut fv: impl FnMut(&V, &mut Vec<u8>),
) {
    count(out, map.len());
    for (k, v) in map {
        fk(k, out);
        fv(v, out);
    }
}

pub(crate) fn put_sha256(out: &mut Vec<u8>, hash: Sha256) {
    out.extend_from_slice(&hash.to_bytes());
}

pub(crate) fn put_snapshot(out: &mut Vec<u8>, id: SnapshotId) {
    put_sha256(out, id.0);
}

pub(crate) fn put_src_id(out: &mut Vec<u8>, src: &SrcId) {
    put_str(out, src.as_str());
}

pub(crate) fn put_civil_date(out: &mut Vec<u8>, date: CivilDate) {
    out.extend_from_slice(&date.to_bytes());
}

pub(crate) fn put_utc_millis(out: &mut Vec<u8>, ts: UtcMillis) {
    out.extend_from_slice(&ts.to_bytes());
}

pub(crate) fn put_civil_instant(out: &mut Vec<u8>, instant: &CivilInstant) {
    let encoded =
        encode_civil_instant(instant).expect("validated CivilInstant encodes canonically");
    put_bytes(out, &encoded);
}

pub(crate) fn put_record_stamp(out: &mut Vec<u8>, stamp: RecordStamp) {
    out.extend_from_slice(&stamp.to_bytes());
}

pub(crate) fn put_geo_point(out: &mut Vec<u8>, pt: GeoPoint) {
    put_bytes(out, &pt.to_bytes());
}

pub(crate) fn put_lrv(out: &mut Vec<u8>, lrv: &LinearReferenceValue) {
    put_bytes(out, &lrv.to_bytes());
}

pub(crate) fn put_licence_lane(out: &mut Vec<u8>, lane: LicenceLane) {
    out.push(match lane {
        LicenceLane::Open => 0,
        LicenceLane::ShareAlike => 1,
        LicenceLane::Private => 2,
    });
}

pub(crate) fn put_private_scope(out: &mut Vec<u8>, scope: &PrivateScope) {
    match scope {
        PrivateScope::Partner(p) => {
            out.push(0);
            put_u32(out, p.get());
        }
        PrivateScope::Internal(src) => {
            out.push(1);
            put_src_id(out, src);
        }
    }
}

pub(crate) fn put_taint(out: &mut Vec<u8>, taint: &Taint) {
    put_set(out, taint.attribution(), |a, buf| {
        buf.extend_from_slice(a.digest().as_bytes());
    });
    put_bool(out, taint.share_alike());
    put_set(out, taint.private(), |scope, buf| {
        put_private_scope(buf, scope)
    });
}

pub(crate) fn put_time_bound(out: &mut Vec<u8>, b: TimeBound) {
    match b {
        TimeBound::Exact(t) => {
            out.push(0);
            put_utc_millis(out, t);
        }
        TimeBound::Between {
            not_before,
            not_after,
        } => {
            out.push(1);
            put_utc_millis(out, not_before);
            put_utc_millis(out, not_after);
        }
        TimeBound::NotBefore(t) => {
            out.push(2);
            put_utc_millis(out, t);
        }
        TimeBound::NotAfter(t) => {
            out.push(3);
            put_utc_millis(out, t);
        }
        TimeBound::Open => out.push(4),
        TimeBound::Unbounded { witness } => {
            out.push(5);
            out.extend_from_slice(&witness.to_bytes());
        }
    }
}

pub(crate) fn put_valid_window(out: &mut Vec<u8>, w: ValidWindow) {
    put_time_bound(out, w.start());
    put_time_bound(out, w.end());
}

pub(crate) fn put_json_canonical<T: Serialize>(out: &mut Vec<u8>, value: &T) {
    let bytes = serde_json::to_vec(value).expect("D0 schema types serialize deterministically");
    put_bytes(out, &bytes);
}

pub(crate) struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], tag: &[u8]) -> Result<Self, SchemaError> {
        bytes
            .strip_prefix(tag)
            .map(Self)
            .ok_or(SchemaError::InvalidEncoding)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], SchemaError> {
        let (value, rest) = self
            .0
            .split_first_chunk()
            .ok_or(SchemaError::InvalidEncoding)?;
        self.0 = rest;
        Ok(*value)
    }

    pub fn byte(&mut self) -> Result<u8, SchemaError> {
        Ok(self.array::<1>()?[0])
    }

    pub fn bool(&mut self) -> Result<bool, SchemaError> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }

    pub fn u16(&mut self) -> Result<u16, SchemaError> {
        Ok(u16::from_be_bytes(self.array()?))
    }

    pub fn u32(&mut self) -> Result<u32, SchemaError> {
        Ok(u32::from_be_bytes(self.array()?))
    }

    pub fn u64(&mut self) -> Result<u64, SchemaError> {
        Ok(u64::from_be_bytes(self.array()?))
    }

    pub fn u128(&mut self) -> Result<u128, SchemaError> {
        Ok(u128::from_be_bytes(self.array()?))
    }

    pub fn digest(&mut self) -> Result<ContentHash, SchemaError> {
        Ok(ContentHash::from_bytes(self.array()?))
    }

    pub fn sha256(&mut self) -> Result<Sha256, SchemaError> {
        Ok(Sha256(self.array()?))
    }

    pub fn snapshot(&mut self) -> Result<SnapshotId, SchemaError> {
        Ok(SnapshotId(self.sha256()?))
    }

    /// Reject counts that cannot fit in the input before allocating.
    pub fn count(&mut self, min_width: usize) -> Result<usize, SchemaError> {
        let n = usize::try_from(self.u64()?).map_err(|_| SchemaError::InvalidEncoding)?;
        let cap = self.0.len().checked_div(min_width).unwrap_or(self.0.len());
        (n <= cap).then_some(n).ok_or(SchemaError::InvalidEncoding)
    }

    pub fn bytes(&mut self) -> Result<&'a [u8], SchemaError> {
        let n = self.count(1)?;
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    pub fn string(&mut self) -> Result<String, SchemaError> {
        let raw = self.bytes()?;
        core::str::from_utf8(raw)
            .map(str::to_owned)
            .map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn opt<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, SchemaError>,
    ) -> Result<Option<T>, SchemaError> {
        match self.byte()? {
            0 => Ok(None),
            1 => Ok(Some(f(self)?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }

    pub fn vec<T>(
        &mut self,
        min_width: usize,
        mut f: impl FnMut(&mut Self) -> Result<T, SchemaError>,
    ) -> Result<Vec<T>, SchemaError> {
        let n = self.count(min_width)?;
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(f(self)?);
        }
        Ok(out)
    }

    pub fn set<T: Ord>(
        &mut self,
        min_width: usize,
        mut f: impl FnMut(&mut Self) -> Result<T, SchemaError>,
    ) -> Result<BTreeSet<T>, SchemaError> {
        let n = self.count(min_width)?;
        let mut out = BTreeSet::new();
        for _ in 0..n {
            let item = f(self)?;
            if out.last().is_some_and(|prev| *prev >= item) {
                return Err(SchemaError::InvalidEncoding);
            }
            out.insert(item);
        }
        Ok(out)
    }

    pub fn map<K: Ord, V>(
        &mut self,
        min_width: usize,
        mut fk: impl FnMut(&mut Self) -> Result<K, SchemaError>,
        mut fv: impl FnMut(&mut Self) -> Result<V, SchemaError>,
    ) -> Result<BTreeMap<K, V>, SchemaError> {
        let n = self.count(min_width)?;
        let mut out = BTreeMap::new();
        for _ in 0..n {
            let k = fk(self)?;
            if out.last_key_value().is_some_and(|(prev, _)| *prev >= k) {
                return Err(SchemaError::InvalidEncoding);
            }
            let v = fv(self)?;
            out.insert(k, v);
        }
        Ok(out)
    }

    pub fn src_id(&mut self) -> Result<SrcId, SchemaError> {
        let s = self.string()?;
        SrcId::new(s).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn civil_date(&mut self) -> Result<CivilDate, SchemaError> {
        let raw = self.array::<6>()?;
        CivilDate::from_bytes(&raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn utc_millis(&mut self) -> Result<UtcMillis, SchemaError> {
        let raw = self.array::<8>()?;
        UtcMillis::from_bytes(&raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn civil_instant(&mut self) -> Result<CivilInstant, SchemaError> {
        let raw = self.bytes()?;
        decode_civil_instant(raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn record_stamp(&mut self) -> Result<RecordStamp, SchemaError> {
        let raw = self.array::<40>()?;
        RecordStamp::from_bytes(&raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn geo_point(&mut self) -> Result<GeoPoint, SchemaError> {
        let raw = self.bytes()?;
        GeoPoint::from_bytes(raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn lrv(&mut self) -> Result<LinearReferenceValue, SchemaError> {
        let raw = self.bytes()?;
        LinearReferenceValue::from_bytes(raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn claim_id(&mut self) -> Result<ClaimId, SchemaError> {
        let raw = self.array::<32>()?;
        ClaimId::from_bytes(&raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn evidence_cut_id(&mut self) -> Result<EvidenceCutId, SchemaError> {
        let raw = self.array::<32>()?;
        EvidenceCutId::from_bytes(&raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn party_id(&mut self) -> Result<PartyId, SchemaError> {
        let raw = self.array::<8>()?;
        PartyId::from_bytes(&raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn interchange_id(&mut self) -> Result<InterchangeId, SchemaError> {
        let raw = self.array::<4>()?;
        InterchangeId::from_bytes(&raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn asset_id(&mut self) -> Result<AssetId, SchemaError> {
        let raw = self.array::<8>()?;
        AssetId::from_bytes(&raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn capital_project_ref(&mut self) -> Result<CapitalProjectRef, SchemaError> {
        let raw = self.array::<32>()?;
        CapitalProjectRef::from_bytes(&raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn licence_lane(&mut self) -> Result<LicenceLane, SchemaError> {
        match self.byte()? {
            0 => Ok(LicenceLane::Open),
            1 => Ok(LicenceLane::ShareAlike),
            2 => Ok(LicenceLane::Private),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }

    pub fn private_scope(&mut self) -> Result<PrivateScope, SchemaError> {
        match self.byte()? {
            0 => Ok(PrivateScope::Partner(PartnerId::new(self.u32()?))),
            1 => Ok(PrivateScope::Internal(self.src_id()?)),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }

    pub fn taint(&mut self) -> Result<Taint, SchemaError> {
        let attribution = self.set(32, |r| Ok(AttributionId::new(r.digest()?)))?;
        let share_alike = self.bool()?;
        let private = self.set(5, Self::private_scope)?;
        Ok(Taint::new(attribution, share_alike, private))
    }

    pub fn time_bound(&mut self) -> Result<TimeBound, SchemaError> {
        match self.byte()? {
            0 => Ok(TimeBound::Exact(self.utc_millis()?)),
            1 => {
                let not_before = self.utc_millis()?;
                let not_after = self.utc_millis()?;
                TimeBound::between(not_before, not_after).map_err(|_| SchemaError::InvalidEncoding)
            }
            2 => Ok(TimeBound::NotBefore(self.utc_millis()?)),
            3 => Ok(TimeBound::NotAfter(self.utc_millis()?)),
            4 => Ok(TimeBound::Open),
            5 => Ok(TimeBound::Unbounded {
                witness: self.claim_id()?,
            }),
            _ => Err(SchemaError::InvalidEncoding),
        }
    }

    pub fn valid_window(&mut self) -> Result<ValidWindow, SchemaError> {
        let start = self.time_bound()?;
        let end = self.time_bound()?;
        ValidWindow::new(start, end).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn json_canonical<T: DeserializeOwned>(&mut self) -> Result<T, SchemaError> {
        let raw = self.bytes()?;
        serde_json::from_slice(raw).map_err(|_| SchemaError::InvalidEncoding)
    }

    pub fn finish(self) -> Result<(), SchemaError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(SchemaError::InvalidEncoding)
        }
    }
}
