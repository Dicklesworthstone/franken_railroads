//! Boundary with the two D4 CrewScenario roots. The v1 generator commits
//! board order and per-employee availability. Qualifications, agreements
//! and call tables come from the pinned scenario roster, never from guessed
//! defaults. The generator imports no crew types.
use super::{Board, BoardId, CrewPlanRef, Employee, EmployeeRef, EntityKey, HosValue, Tick};
use frr_core::Digest;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RosterDetails {
    pub boards: Vec<Board>,
    pub employees: Vec<Employee>,
}

impl HosValue for RosterDetails {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScenarioRoster {
    pub details: RosterDetails,
    pub available_at: BTreeMap<EmployeeRef, Tick>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RosterDecodeError {
    Digest(&'static str),
    Encoding(&'static str),
    BoardOrder(BoardId),
    Membership(EmployeeRef),
    Employee(EmployeeRef),
    Incomplete,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row<T> {
    schema_version: u16,
    key: EntityKey,
    value: T,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Availability {
    board: BoardId,
    available_at: Tick,
}

// frr-gen::generated::tables::table commits (domain, (version, rows)).
// Decode in place against the supplied world roots, not a rehashed subset.
fn rows<T: DeserializeOwned + Serialize>(
    domain: &'static str,
    (root, bytes): (Digest, &[u8]),
) -> Result<Vec<Row<T>>, RosterDecodeError> {
    if Digest::hash(bytes) != root {
        return Err(RosterDecodeError::Digest(domain));
    }
    let invalid = RosterDecodeError::Encoding(domain);
    let (tag, (version, rows)): (&str, (u16, Vec<Row<T>>)) =
        serde_json::from_slice(bytes).map_err(|_| invalid)?;
    let mut keys = BTreeSet::new();
    if tag != domain
        || version != 1
        || rows.is_empty()
        || rows
            .iter()
            .any(|r| r.schema_version != version || !keys.insert(r.key))
        || serde_json::to_vec(&(tag, (version, &rows))).map_err(|_| invalid)? != bytes
    {
        return Err(invalid);
    }
    Ok(rows)
}

impl ScenarioRoster {
    pub fn decode(
        boards: (Digest, &[u8]),
        employees: (Digest, &[u8]),
        (reference, details): (CrewPlanRef, &[u8]),
    ) -> Result<Self, RosterDecodeError> {
        let boards = rows::<Vec<EmployeeRef>>("frr.gen.boards/v1", boards)?;
        let employees = rows::<Availability>("frr.gen.employees/v1", employees)?;
        if Digest::hash(details) != reference.0 {
            return Err(RosterDecodeError::Digest("crew roster"));
        }
        let details = RosterDetails::from_canonical_bytes(details)
            .map_err(|_| RosterDecodeError::Encoding("crew roster"))?;
        if boards.len() != details.boards.len() || employees.len() != details.employees.len() {
            return Err(RosterDecodeError::Incomplete);
        }
        let mut orders: BTreeMap<_, _> = boards
            .into_iter()
            .map(|r| (BoardId(r.key), r.value))
            .collect();
        let mut arrivals: BTreeMap<_, _> =
            employees.into_iter().map(|r| (r.key, r.value)).collect();
        let mut membership = BTreeMap::new();
        for board in &details.boards {
            if orders.remove(&board.id).as_ref() != Some(&board.order) {
                return Err(RosterDecodeError::BoardOrder(board.id));
            }
            for &employee in &board.order {
                if membership.insert(employee, board.id).is_some() {
                    return Err(RosterDecodeError::Membership(employee));
                }
            }
        }
        let mut available_at = BTreeMap::new();
        for employee in &details.employees {
            let record = arrivals
                .remove(&employee.id)
                .ok_or(RosterDecodeError::Employee(employee.id))?;
            if employee.id.kind().code() != 8 {
                return Err(RosterDecodeError::Employee(employee.id));
            }
            if membership.remove(&employee.id) != Some(record.board) {
                return Err(RosterDecodeError::Membership(employee.id));
            }
            available_at.insert(employee.id, record.available_at);
        }
        if !membership.is_empty() {
            return Err(RosterDecodeError::Incomplete);
        }
        Ok(Self {
            details,
            available_at,
        })
    }
}
