//! HYPOTHESIS v1. Big-endian kind, adapter/version, inner tag and fields.
//! 0xb1 is disjoint from the older movement adapter's stage at offset one.
//! NodeRef uses the carrier's 128-bit anchor identity, never an interchange ID.
use crate::{EntityKey, KernelFault, scheduler::Payload};
use frr_core::{
    key::{EntityKindRegistry, InfraChangeId, UnitId},
    service::BorderCrossingId,
};
use frr_crew::hos::{EmployeeRef, ExceptionKind};
pub use frr_net_schema::AnchorId as NodeRef;

pub const CODEC: u8 = 0xb1;
const BAD: KernelFault = KernelFault::InvalidSnapshot("train/exogenous payload");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TrainKey(EntityKey);

impl TryFrom<EntityKey> for TrainKey {
    type Error = KernelFault;
    fn try_from(key: EntityKey) -> Result<Self, Self::Error> {
        if key.kind().code() != 2 {
            return Err(KernelFault::InvalidInput("expected Train key"));
        }
        Ok(Self(key))
    }
}

impl TrainKey {
    pub const fn key(self) -> EntityKey {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainEvent {
    Depart {
        train: TrainKey,
    },
    EnterUnit {
        train: TrainKey,
        unit: UnitId,
    },
    ClearUnit {
        train: TrainKey,
        unit: UnitId,
    },
    BeginStop {
        train: TrainKey,
    },
    Arrive {
        train: TrainKey,
        at: NodeRef,
    },
    BorderPassage {
        train: TrainKey,
        crossing: BorderCrossingId,
    },
}

impl TrainEvent {
    pub const fn train(self) -> TrainKey {
        match self {
            Self::Depart { train }
            | Self::EnterUnit { train, .. }
            | Self::ClearUnit { train, .. }
            | Self::BeginStop { train }
            | Self::Arrive { train, .. }
            | Self::BorderPassage { train, .. } => train,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExoEvent {
    Infra { change: InfraChangeId },
    Weather { cell: u32 },
    MarkOff { employee: EmployeeRef },
    Emergency { class: ExceptionKind },
    Border { input: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailEvent {
    Train(TrainEvent),
    Exogenous(ExoEvent),
}

// The wire tags are independent of the crew crate's declaration order.
fn cause_tag(class: ExceptionKind) -> u8 {
    use ExceptionKind::*;
    match class {
        WreckOrReliefTrain => 0,
        Casualty => 1,
        Accident => 2,
        TrackObstruction => 3,
        ActOfGod => 4,
        Derailment => 5,
        MajorEquipmentFailure => 6,
        UnknownUnforeseeable => 7,
        CaEmergencySituation => 8,
        CaSafetyRisk => 9,
    }
}

fn cause(tag: u8) -> Result<ExceptionKind, KernelFault> {
    use ExceptionKind::*;
    Ok(match tag {
        0 => WreckOrReliefTrain,
        1 => Casualty,
        2 => Accident,
        3 => TrackObstruction,
        4 => ActOfGod,
        5 => Derailment,
        6 => MajorEquipmentFailure,
        7 => UnknownUnforeseeable,
        8 => CaEmergencySituation,
        9 => CaSafetyRisk,
        _ => return Err(BAD),
    })
}

fn entity(bytes: &[u8]) -> Result<EntityKey, KernelFault> {
    EntityKey::from_bytes(bytes, EntityKindRegistry::built_in().map_err(|_| BAD)?).map_err(|_| BAD)
}

impl Payload for RailEvent {
    // Arrive can issue exactly one passage. A disturbance can issue one stop.
    // Neither reaction schedules further children.
    const SAME_TICK: &'static [u8] = &[1];

    fn kind(&self) -> u8 {
        match self {
            Self::Train(_) => 1,
            Self::Exogenous(_) => 8,
        }
    }

    fn encode(&self) -> Vec<u8> {
        use ExoEvent::*;
        use TrainEvent::*;
        let mut bytes = Vec::with_capacity(27);
        bytes.extend([self.kind(), CODEC]);
        match *self {
            Self::Train(event) => {
                bytes.push(match event {
                    Depart { .. } => 0,
                    EnterUnit { .. } => 1,
                    ClearUnit { .. } => 2,
                    BeginStop { .. } => 3,
                    Arrive { .. } => 4,
                    BorderPassage { .. } => 5,
                });
                bytes.extend(event.train().key().to_bytes());
                match event {
                    EnterUnit { unit, .. } | ClearUnit { unit, .. } => {
                        bytes.extend(unit.to_bytes())
                    }
                    Arrive { at, .. } => bytes.extend(at.to_bytes()),
                    BorderPassage { crossing, .. } => bytes.extend(crossing.get().to_be_bytes()),
                    Depart { .. } | BeginStop { .. } => {}
                }
            }
            Self::Exogenous(event) => match event {
                Infra { change } => {
                    bytes.push(0);
                    bytes.extend(change.to_bytes());
                }
                Weather { cell } => {
                    bytes.push(1);
                    bytes.extend(cell.to_be_bytes());
                }
                MarkOff { employee } => {
                    bytes.push(2);
                    bytes.extend(employee.to_bytes());
                }
                Emergency { class } => bytes.extend([3, cause_tag(class)]),
                Border { input } => {
                    bytes.push(4);
                    bytes.extend(input.to_be_bytes());
                }
            },
        }
        bytes
    }

    fn decode(bytes: &[u8]) -> Result<Self, KernelFault> {
        use ExoEvent::*;
        use TrainEvent::*;
        let &[kind, CODEC, tag, ref rest @ ..] = bytes else {
            return Err(BAD);
        };
        let number = |field: &[u8]| -> Result<u32, KernelFault> {
            Ok(u32::from_be_bytes(field.try_into().map_err(|_| BAD)?))
        };
        match kind {
            1 => {
                let (raw, field) = rest.split_at_checked(8).ok_or(BAD)?;
                let train = TrainKey::try_from(entity(raw)?).map_err(|_| BAD)?;
                Ok(Self::Train(match tag {
                    0 if field.is_empty() => Depart { train },
                    1 => EnterUnit {
                        train,
                        unit: UnitId::new_checked(number(field)?),
                    },
                    2 => ClearUnit {
                        train,
                        unit: UnitId::new_checked(number(field)?),
                    },
                    3 if field.is_empty() => BeginStop { train },
                    4 => Arrive {
                        train,
                        at: NodeRef::from_bytes(field.try_into().map_err(|_| BAD)?),
                    },
                    5 => BorderPassage {
                        train,
                        crossing: BorderCrossingId::new(number(field)?),
                    },
                    _ => return Err(BAD),
                }))
            }
            8 => Ok(Self::Exogenous(match tag {
                0 => Infra {
                    change: InfraChangeId::new_checked(number(rest)?),
                },
                1 => Weather {
                    cell: number(rest)?,
                },
                2 => {
                    let employee = entity(rest)?;
                    if employee.kind().code() != 8 {
                        return Err(BAD);
                    }
                    MarkOff { employee }
                }
                3 if rest.len() == 1 => Emergency {
                    class: cause(rest[0])?,
                },
                4 => Border {
                    input: number(rest)?,
                },
                _ => return Err(BAD),
            })),
            _ => Err(BAD),
        }
    }
}
