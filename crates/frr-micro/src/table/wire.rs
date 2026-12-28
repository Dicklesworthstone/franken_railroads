//! The T2a canonical payload. All integers are little endian. The
//! digest is the content address of the complete, unframed payload.
//! Loading validates order and uniqueness without sorting untrusted rows.

use super::{
    AdhesionClass, BoundUse, EnforcedTimingBound as Bound, EntryState, ExitState,
    ExpectedDurationMs, MicroVariant, MovementMilestone as Mark, PneumaticSupport,
    ProducerManifest, QUANTUM_MS, RestrictionProfileId, RunTimeRow, RunTimeTable, TableError,
    TableKey, TonnageRatingRow, TrainClassId, UnitRole,
};
use frr_core::{Blake3, key::SegId, quantity::Determinism, time::Tick};
use frr_net_schema::ProfileDigest;

const TAG: &[u8] = b"frr.micro.run-time.v1\0";
const KEY_LEN: usize = 4 + 4 + 1 + 1 + 32 + 1;

fn validate(t: &RunTimeTable) -> Result<(), TableError> {
    let p = &t.producer;
    if t.quantum_ms != QUANTUM_MS
        || p.variant != MicroVariant::T2aPointMass
        || p.d_class != Determinism::D2
        || p.pneumatic != PneumaticSupport::SimpleOnly
    {
        return Err(TableError::UnsupportedProducer);
    }
    if p.cards.len() != 3
        || p.cards[2] != p.profile.to_content_hash()
        || p.cards[0] == p.cards[1]
        || p.cards[..2].contains(&p.cards[2])
    {
        return Err(TableError::InvalidManifest);
    }
    if !t.rows.windows(2).all(|w| w[0].0 < w[1].0)
        || !t
            .bounds
            .windows(2)
            .all(|w| (w[0].0, w[0].1) < (w[1].0, w[1].1))
        || !t
            .tonnage
            .windows(2)
            .all(|w| (w[0].traversal, w[0].basis) < (w[1].traversal, w[1].basis))
    {
        return Err(TableError::NonCanonical);
    }
    let valid_time = |t: Tick| t.get() >= 0 && t.get() % i64::from(QUANTUM_MS) == 0;
    for (_, row) in &t.rows {
        if !valid_time(row.expected_run.0) || row.wheel_j < 0 || row.fuel_ml < 0 {
            return Err(TableError::InvalidRow);
        }
    }
    for &(key, use_, bound) in &t.bounds {
        let (from, to, duration) = bound.parts();
        if t.row(key).is_none()
            || from == to
            || !valid_time(duration)
            || (use_ == BoundUse::Headway) != matches!(bound, Bound::MinSeparation { .. })
        {
            return Err(TableError::InvalidBound);
        }
    }
    for r in &t.tonnage {
        let masses = &r.supported_gross_kg;
        if masses.first().is_none_or(|&m| m == 0)
            || masses.windows(2).any(|w| w[0] >= w[1])
            || r.max_admitted_gross_kg
                .is_some_and(|m| masses.binary_search(&m).is_err() || t.row(r.traversal).is_none())
        {
            return Err(TableError::InvalidRating);
        }
    }
    Ok(())
}

fn marker(m: Mark) -> u8 {
    match m {
        Mark::Grant => 0,
        Mark::HeadEntry { unit } => 1 + unit as u8,
        Mark::HeadAtTimingPoint => 4,
        Mark::StopComplete => 5,
        Mark::TailClear { unit } => 6 + unit as u8,
        Mark::SecurementComplete => 9,
    }
}

fn put_len(out: &mut Vec<u8>, n: usize) -> Result<(), TableError> {
    out.extend(
        u32::try_from(n)
            .map_err(|_| TableError::Overflow)?
            .to_le_bytes(),
    );
    Ok(())
}

pub(super) fn encode(t: &RunTimeTable) -> Result<Vec<u8>, TableError> {
    validate(t)?;
    let mut out = TAG.to_vec();
    out.extend(t.quantum_ms.to_le_bytes());
    let p = &t.producer;
    out.push(0); // T2aPointMass, checked above
    out.extend(p.code_rev.as_bytes());
    put_len(&mut out, p.cards.len())?;
    for c in &p.cards {
        out.extend(c.as_bytes());
    }
    out.extend(p.profile.as_bytes());
    out.extend([0, 2]); // SimpleOnly, D2
    put_len(&mut out, t.rows.len())?;
    for (key, row) in &t.rows {
        key.encode(&mut out);
        out.extend(row.expected_run.0.get().to_le_bytes());
        out.extend(row.wheel_j.to_le_bytes());
        out.extend(row.fuel_ml.to_le_bytes());
    }
    put_len(&mut out, t.bounds.len())?;
    for &(key, use_, bound) in &t.bounds {
        key.encode(&mut out);
        let (from, to, elapsed) = bound.parts();
        let upper = u8::from(matches!(bound, Bound::MaxDuration { .. }));
        out.extend([use_ as u8, upper, marker(from), marker(to)]);
        out.extend(elapsed.get().to_le_bytes());
    }
    put_len(&mut out, t.tonnage.len())?;
    for row in &t.tonnage {
        row.traversal.encode(&mut out);
        out.extend(row.basis.as_bytes());
        put_len(&mut out, row.supported_gross_kg.len())?;
        for m in &row.supported_gross_kg {
            out.extend(m.to_le_bytes());
        }
        if let Some(m) = row.max_admitted_gross_kg {
            out.push(1);
            out.extend(m.to_le_bytes());
        } else {
            out.push(0);
        }
    }
    Ok(out)
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], TableError> {
        let (head, rest) = self
            .0
            .split_first_chunk::<N>()
            .ok_or(TableError::BadEncoding)?;
        self.0 = rest;
        Ok(*head)
    }
    fn byte(&mut self) -> Result<u8, TableError> {
        Ok(self.take::<1>()?[0])
    }
    fn u32(&mut self) -> Result<u32, TableError> {
        Ok(u32::from_le_bytes(self.take()?))
    }
    fn i64(&mut self) -> Result<i64, TableError> {
        Ok(i64::from_le_bytes(self.take()?))
    }
    fn hash(&mut self) -> Result<Blake3, TableError> {
        Ok(Blake3::from_bytes(self.take()?))
    }

    /// Validate every length against the remaining bytes before allocating.
    fn list<T>(
        &mut self,
        min_bytes: usize,
        mut item: impl FnMut(&mut Self) -> Result<T, TableError>,
    ) -> Result<Vec<T>, TableError> {
        let n = self.u32()? as usize;
        if n > self.0.len() / min_bytes {
            return Err(TableError::BadEncoding);
        }
        let mut items = Vec::with_capacity(n);
        for _ in 0..n {
            items.push(item(self)?);
        }
        Ok(items)
    }

    fn key(&mut self) -> Result<TableKey, TableError> {
        let seg = SegId::new_checked(self.u32()?);
        let class = TrainClassId(self.u32()?);
        let entry = match self.byte()? {
            0 => EntryState::Stopped,
            1 => EntryState::AtSpeed,
            2 => EntryState::Approach,
            _ => return Err(TableError::BadEncoding),
        };
        let exit = match self.byte()? {
            0 => ExitState::Stop,
            1 => ExitState::Pass,
            2 => ExitState::Approach,
            _ => return Err(TableError::BadEncoding),
        };
        Ok(TableKey {
            seg,
            class,
            entry,
            exit,
            restriction: RestrictionProfileId(self.hash()?),
            adhesion: AdhesionClass(self.byte()?),
        })
    }

    fn milestone(&mut self) -> Result<Mark, TableError> {
        let roles = [UnitRole::This, UnitRole::Next, UnitRole::Protected];
        Ok(match self.byte()? {
            0 => Mark::Grant,
            i @ 1..=3 => Mark::HeadEntry {
                unit: roles[usize::from(i - 1)],
            },
            4 => Mark::HeadAtTimingPoint,
            5 => Mark::StopComplete,
            i @ 6..=8 => Mark::TailClear {
                unit: roles[usize::from(i - 6)],
            },
            9 => Mark::SecurementComplete,
            _ => return Err(TableError::BadEncoding),
        })
    }

    fn bound(&mut self) -> Result<(TableKey, BoundUse, Bound), TableError> {
        let key = self.key()?;
        let use_ = match self.byte()? {
            0 => BoundUse::Headway,
            1 => BoundUse::Occupancy,
            2 => BoundUse::Stopping,
            3 => BoundUse::Securement,
            4 => BoundUse::Clearance,
            _ => return Err(TableError::BadEncoding),
        };
        let tag = self.byte()?;
        let from = self.milestone()?;
        let to = self.milestone()?;
        let time = Tick::new(self.i64()?);
        let value = match tag {
            0 => Bound::MinSeparation {
                from,
                to,
                min_ms: time,
            },
            1 => Bound::MaxDuration {
                from,
                to,
                max_ms: time,
            },
            _ => return Err(TableError::BadEncoding),
        };
        Ok((key, use_, value))
    }
}

pub(super) fn decode(bytes: &[u8]) -> Result<RunTimeTable, TableError> {
    let mut r = Reader(bytes.strip_prefix(TAG).ok_or(TableError::BadEncoding)?);
    let quantum_ms = r.u32()?;
    if r.byte()? != 0 {
        return Err(TableError::UnsupportedProducer);
    }
    let code_rev = r.hash()?;
    if r.u32()? != 3 {
        return Err(TableError::InvalidManifest);
    }
    let cards = vec![r.hash()?, r.hash()?, r.hash()?];
    let profile = ProfileDigest(r.take()?);
    if r.take::<2>()? != [0, 2] {
        return Err(TableError::UnsupportedProducer);
    }
    let producer = ProducerManifest {
        variant: MicroVariant::T2aPointMass,
        code_rev,
        cards,
        profile,
        pneumatic: PneumaticSupport::SimpleOnly,
        d_class: Determinism::D2,
    };
    let rows = r.list(KEY_LEN + 24, |r| {
        let key = r.key()?;
        Ok((
            key,
            RunTimeRow {
                expected_run: ExpectedDurationMs(Tick::new(r.i64()?)),
                wheel_j: r.i64()?,
                fuel_ml: r.i64()?,
            },
        ))
    })?;
    let bounds = r.list(KEY_LEN + 12, Reader::bound)?;
    let tonnage = r.list(KEY_LEN + 32 + 4 + 1, |r| {
        let traversal = r.key()?;
        let basis = r.hash()?;
        let supported_gross_kg = r.list(8, |r| Ok(u64::from_le_bytes(r.take()?)))?;
        let max_admitted_gross_kg = match r.byte()? {
            0 => None,
            1 => Some(u64::from_le_bytes(r.take()?)),
            _ => return Err(TableError::BadEncoding),
        };
        Ok(TonnageRatingRow {
            traversal,
            basis,
            supported_gross_kg,
            max_admitted_gross_kg,
        })
    })?;
    if !r.0.is_empty() {
        return Err(TableError::BadEncoding);
    }
    let table = RunTimeTable {
        quantum_ms,
        rows,
        bounds,
        tonnage,
        producer,
        digest: Blake3::hash(bytes),
    };
    validate(&table)?;
    Ok(table)
}
