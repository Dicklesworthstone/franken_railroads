use super::{
    CarMm, EntityKey, EntityKindRegistry, GrantId, KgMm, MovementError, PhysicalAuthority,
    RailroadId, TrainMovement, UnitId, UnitSpec,
};

const STATE_TAG: &[u8] = b"frr-kernel/physical-movement-state/v1\0";

#[derive(Clone, Copy)]
pub(super) enum Progress {
    Pending,
    Entered(GrantId),
    Exited(GrantId),
    Cleared,
}

pub(super) struct ReplayState {
    pub(super) authority: PhysicalAuthority,
    pub(super) events: u64,
    pub(super) kg_mm: KgMm,
    pub(super) distance_mm: u128,
    pub(super) car_mm: CarMm,
}

impl ReplayState {
    pub(super) fn new(authority: PhysicalAuthority) -> Self {
        Self {
            authority,
            events: 0,
            kg_mm: KgMm::ZERO,
            distance_mm: 0,
            car_mm: CarMm::ZERO,
        }
    }

    pub(super) fn encode(&self) -> Vec<u8> {
        let mut bytes = STATE_TAG.to_vec();
        bytes.extend_from_slice(&self.events.to_be_bytes());
        bytes.extend_from_slice(&self.kg_mm.get().to_be_bytes());
        bytes.extend_from_slice(&self.distance_mm.to_be_bytes());
        bytes.extend_from_slice(&self.car_mm.get().to_be_bytes());
        write_blob(&mut bytes, &self.authority.canonical_bytes());
        bytes
    }

    pub(super) fn decode(bytes: &[u8], specs: &[UnitSpec]) -> Result<Self, MovementError> {
        let mut reader = Reader(bytes);
        if reader.take(STATE_TAG.len())? != STATE_TAG {
            return Err(MovementError::Snapshot);
        }
        let events = u64::from_be_bytes(reader.fixed()?);
        let kg_mm = KgMm::new(i128::from_be_bytes(reader.fixed()?));
        let distance_mm = u128::from_be_bytes(reader.fixed()?);
        let car_mm = CarMm::new(i128::from_be_bytes(reader.fixed()?));
        if kg_mm.get() < 0 || car_mm.get() < 0 {
            return Err(MovementError::Snapshot);
        }
        let authority_bytes = reader.blob()?;
        let authority = PhysicalAuthority::from_bytes(authority_bytes, specs.to_vec(), Vec::new())?;
        if !reader.0.is_empty() {
            return Err(MovementError::Snapshot);
        }
        let state = Self {
            authority,
            events,
            kg_mm,
            distance_mm,
            car_mm,
        };
        if state.encode() != bytes {
            return Err(MovementError::Snapshot);
        }
        Ok(state)
    }
}

pub(super) struct RunProgress {
    pub(super) states: Vec<Progress>,
}
impl RunProgress {
    pub(super) fn new(steps: usize) -> Self {
        Self {
            states: vec![Progress::Pending; steps],
        }
    }

    pub(super) fn encode(&self) -> Vec<u8> {
        let mut bytes = b"frr-kernel/run-progress/v1\0".to_vec();
        write_len(&mut bytes, self.states.len());
        for state in &self.states {
            match state {
                Progress::Pending => bytes.push(0),
                Progress::Entered(grant) => {
                    bytes.push(1);
                    bytes.extend_from_slice(&grant.to_bytes());
                }
                Progress::Exited(grant) => {
                    bytes.push(2);
                    bytes.extend_from_slice(&grant.to_bytes());
                }
                Progress::Cleared => bytes.push(3),
            }
        }
        bytes
    }

    pub(super) fn decode(bytes: &[u8], steps: usize) -> Result<Self, MovementError> {
        let mut reader = Reader(bytes);
        let tag = b"frr-kernel/run-progress/v1\0";
        if reader.take(tag.len())? != tag || reader.len()? != steps {
            return Err(MovementError::Snapshot);
        }
        let mut states = Vec::new();
        for _ in 0..steps {
            states.push(match reader.take(1)?[0] {
                0 => Progress::Pending,
                1 => Progress::Entered(GrantId::new_checked(u64::from_be_bytes(reader.fixed()?))),
                2 => Progress::Exited(GrantId::new_checked(u64::from_be_bytes(reader.fixed()?))),
                3 => Progress::Cleared,
                _ => return Err(MovementError::Snapshot),
            });
        }
        if !reader.0.is_empty() {
            return Err(MovementError::Snapshot);
        }
        Ok(Self { states })
    }
}

impl TrainMovement {
    pub(super) fn encode(&self) -> Vec<u8> {
        let mut bytes = vec![0]; // UsageEvent::TrainMovement.
        bytes.extend_from_slice(&self.train.to_bytes());
        bytes.extend_from_slice(&self.unit.to_bytes());
        bytes.extend_from_slice(&self.railroad.to_bytes());
        bytes.extend_from_slice(&self.mm.to_be_bytes());
        bytes.extend_from_slice(&self.gross_kg.to_be_bytes());
        bytes
    }

    pub(super) fn decode(bytes: &[u8]) -> Result<Self, MovementError> {
        let mut reader = Reader(bytes);
        if reader.take(1)? != [0] {
            return Err(MovementError::Snapshot);
        }
        let registry = EntityKindRegistry::built_in().map_err(|_| MovementError::Snapshot)?;
        let train = EntityKey::from_bytes(reader.take(8)?, registry)
            .map_err(|_| MovementError::Snapshot)?;
        let unit = UnitId::from_bytes(reader.take(4)?).map_err(|_| MovementError::Snapshot)?;
        let railroad =
            RailroadId::from_bytes(reader.take(4)?).map_err(|_| MovementError::Snapshot)?;
        let mm = u64::from_be_bytes(reader.fixed()?);
        let gross_kg = u64::from_be_bytes(reader.fixed()?);
        if !reader.0.is_empty() || train.kind().code() != 2 || mm == 0 || gross_kg == 0 {
            return Err(MovementError::Snapshot);
        }
        Ok(Self {
            train,
            unit,
            railroad,
            mm,
            gross_kg,
        })
    }
}

pub(super) fn write_len(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend_from_slice(&(value as u64).to_be_bytes());
}
pub(super) fn write_blob(bytes: &mut Vec<u8>, value: &[u8]) {
    write_len(bytes, value.len());
    bytes.extend_from_slice(value);
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], MovementError> {
        let (field, rest) = self
            .0
            .split_at_checked(count)
            .ok_or(MovementError::Snapshot)?;
        self.0 = rest;
        Ok(field)
    }
    fn fixed<const N: usize>(&mut self) -> Result<[u8; N], MovementError> {
        self.take(N)?
            .try_into()
            .map_err(|_| MovementError::Snapshot)
    }
    fn len(&mut self) -> Result<usize, MovementError> {
        usize::try_from(u64::from_be_bytes(self.fixed()?)).map_err(|_| MovementError::Snapshot)
    }
    fn blob(&mut self) -> Result<&'a [u8], MovementError> {
        let count = self.len()?;
        self.take(count)
    }
}
