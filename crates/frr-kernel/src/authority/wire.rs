use super::*;
use frr_core::key::EntityKindRegistry;

const TAG: &[u8] = b"frr.kernel.physical-authority.v1\0";
const POSSESSION_TAG: &[u8] = b"frr.kernel.physical-authority.v2\0";

pub(super) fn spec_digest(
    units: &BTreeMap<UnitId, UnitSpec>,
    segments: &BTreeMap<SegId, SegmentSpec>,
) -> ContentHash {
    let mut out = b"frr.kernel.physical-resources.v1\0".to_vec();
    count(&mut out, units.len());
    for unit in units.values() {
        out.extend_from_slice(&unit.id.to_bytes());
        out.extend_from_slice(&unit.capacity.to_be_bytes());
        out.extend_from_slice(&unit.clear_length.get().to_be_bytes());
        match unit.segment {
            None => out.push(0),
            Some(segment) => {
                out.push(1);
                out.extend_from_slice(&segment.to_bytes());
            }
        }
        count(&mut out, unit.conflicts.len());
        for conflict in &unit.conflicts {
            out.extend_from_slice(&conflict.to_bytes());
        }
    }
    count(&mut out, segments.len());
    for segment in segments.values() {
        out.extend_from_slice(&segment.id.to_bytes());
        out.extend_from_slice(&segment.forward_exit.to_bytes());
        out.extend_from_slice(&segment.reverse_exit.to_bytes());
    }
    ContentHash::hash(&out)
}

fn count(bytes: &mut Vec<u8>, n: usize) {
    bytes.extend_from_slice(&(n as u64).to_be_bytes());
}

pub(super) fn encode(state: &PhysicalAuthority) -> Vec<u8> {
    // Keep existing states and movement traces byte-identical when no work
    // holds are active. Version two adds only actual possession ownership.
    let mut out = if state.possessions.is_empty() {
        TAG
    } else {
        POSSESSION_TAG
    }
    .to_vec();
    out.extend_from_slice(state.binding.as_bytes());
    out.extend_from_slice(&state.next_grant.to_be_bytes());
    count(&mut out, state.grants.len());
    for (id, grant) in &state.grants {
        out.extend_from_slice(&id.to_bytes());
        out.extend_from_slice(&grant.request.train.to_bytes());
        out.extend_from_slice(&grant.request.length.get().to_be_bytes());
        out.extend_from_slice(&(grant.entered as u32).to_be_bytes());
        out.extend_from_slice(&(grant.cleared as u32).to_be_bytes());
        count(&mut out, grant.request.route.len());
        for claim in &grant.request.route {
            out.extend_from_slice(&claim.unit.to_bytes());
            out.push(u8::from(claim.standing));
        }
        count(&mut out, grant.request.directions.len());
        for claim in &grant.request.directions {
            out.extend_from_slice(&claim.segment.to_bytes());
            out.push(match claim.direction {
                Direction::Forward => 0,
                Direction::Reverse => 1,
            });
        }
    }
    if !state.possessions.is_empty() {
        count(&mut out, state.possessions.len());
        for (id, units) in &state.possessions {
            out.extend_from_slice(&id.to_bytes());
            count(&mut out, units.len());
            for unit in units {
                out.extend_from_slice(&unit.to_bytes());
            }
        }
    }
    out
}

pub(super) fn decode(
    bytes: &[u8],
    mut state: PhysicalAuthority,
) -> Result<PhysicalAuthority, AuthorityError> {
    let (body, possessions) = if let Some(body) = bytes.strip_prefix(TAG) {
        (body, false)
    } else if let Some(body) = bytes.strip_prefix(POSSESSION_TAG) {
        (body, true)
    } else {
        return Err(AuthorityError::InvalidSnapshot);
    };
    let mut r = Reader(body);
    if r.array::<32>()? != state.binding.to_bytes() {
        return Err(AuthorityError::SpecMismatch);
    }
    state.next_grant = r.u64()?;
    if state.next_grant == 0 {
        return Err(AuthorityError::InvalidSnapshot);
    }
    let n = r.count(53)?;
    let registry = EntityKindRegistry::built_in().map_err(|_| AuthorityError::InvalidSnapshot)?;
    let mut previous = 0;
    for _ in 0..n {
        let raw_id = r.u64()?;
        if raw_id <= previous || raw_id >= state.next_grant {
            return Err(AuthorityError::InvalidSnapshot);
        }
        previous = raw_id;
        let id = GrantId::new_checked(raw_id);
        let train =
            EntityKey::from_raw(r.u64()?, registry).map_err(|_| AuthorityError::InvalidSnapshot)?;
        let length = Mm::new(r.u64()?);
        let entered = r.u32()? as usize;
        let cleared = r.u32()? as usize;
        let route_count = r.count(5)?;
        let mut route = Vec::with_capacity(route_count);
        for _ in 0..route_count {
            let unit = UnitId::new_checked(r.u32()?);
            let standing = match r.byte()? {
                0 => false,
                1 => true,
                _ => return Err(AuthorityError::InvalidSnapshot),
            };
            route.push(UnitClaim { unit, standing });
        }
        let direction_count = r.count(5)?;
        let mut directions: Vec<DirectionClaim> = Vec::with_capacity(direction_count);
        for _ in 0..direction_count {
            let segment = SegId::new_checked(r.u32()?);
            let direction = match r.byte()? {
                0 => Direction::Forward,
                1 => Direction::Reverse,
                _ => return Err(AuthorityError::InvalidSnapshot),
            };
            let claim = DirectionClaim { segment, direction };
            if directions.last().is_some_and(|p| p.segment >= segment) {
                return Err(AuthorityError::InvalidSnapshot);
            }
            directions.push(claim);
        }
        if cleared >= route.len()
            || entered > route.len()
            || cleared > entered
            || (cleared > 0 && cleared == entered && entered < route.len())
        {
            return Err(AuthorityError::InvalidSnapshot);
        }
        let request = Reservation {
            train,
            length,
            route,
            directions,
        };
        state
            .validate_request(&request)
            .map_err(|_| AuthorityError::InvalidSnapshot)?;
        let grant = Grant {
            request,
            entered,
            cleared,
        };
        state
            .check_resources(&grant, None)
            .map_err(|_| AuthorityError::InvalidSnapshot)?;
        state.acquire(id, &grant);
        state.grants.insert(id, grant);
    }
    if possessions {
        let count = r.count(20)?;
        if count == 0 {
            return Err(AuthorityError::InvalidSnapshot);
        }
        let mut previous = None;
        for _ in 0..count {
            let id = EntityKey::from_raw(r.u64()?, registry)
                .map_err(|_| AuthorityError::InvalidSnapshot)?;
            if previous.is_some_and(|prior| prior >= id) {
                return Err(AuthorityError::InvalidSnapshot);
            }
            previous = Some(id);
            let n = r.count(4)?;
            let mut units = Vec::with_capacity(n);
            for _ in 0..n {
                let unit = UnitId::new_checked(r.u32()?);
                if units.last().is_some_and(|prior| *prior >= unit) {
                    return Err(AuthorityError::InvalidSnapshot);
                }
                units.push(unit);
            }
            state
                .grant_possession(id, &units)
                .map_err(|_| AuthorityError::InvalidSnapshot)?;
        }
    }
    if !r.0.is_empty() {
        return Err(AuthorityError::InvalidSnapshot);
    }
    Ok(state)
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn array<const N: usize>(&mut self) -> Result<[u8; N], AuthorityError> {
        let (field, rest) = self
            .0
            .split_first_chunk()
            .ok_or(AuthorityError::InvalidSnapshot)?;
        self.0 = rest;
        Ok(*field)
    }
    fn byte(&mut self) -> Result<u8, AuthorityError> {
        Ok(self.array::<1>()?[0])
    }
    fn u32(&mut self) -> Result<u32, AuthorityError> {
        Ok(u32::from_be_bytes(self.array()?))
    }
    fn u64(&mut self) -> Result<u64, AuthorityError> {
        Ok(u64::from_be_bytes(self.array()?))
    }
    fn count(&mut self, width: usize) -> Result<usize, AuthorityError> {
        let n = usize::try_from(self.u64()?).map_err(|_| AuthorityError::InvalidSnapshot)?;
        if n > self.0.len() / width {
            Err(AuthorityError::InvalidSnapshot)
        } else {
            Ok(n)
        }
    }
}
