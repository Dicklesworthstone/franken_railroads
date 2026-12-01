use std::collections::BTreeSet;

use super::*;
use crate::wire::{Reader, count};
use frr_core::time::{Tick, TickInterval};

impl From<crate::SchemaError> for RightsError {
    fn from(_: crate::SchemaError) -> Self {
        Self::InvalidEncoding
    }
}

impl OperatingPermission {
    const TAG: &'static [u8] = b"frr.net.operating-permission.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        write_permission(&mut out, &self.spec);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, RightsError> {
        let mut reader = Reader::new(bytes, Self::TAG)?;
        let value = Self::new(read_permission(&mut reader)?)?;
        reader.finish()?;
        if value.canonical_bytes() != bytes {
            return Err(RightsError::InvalidEncoding);
        }
        Ok(value)
    }
}

impl OperatingLeg {
    const TAG: &'static [u8] = b"frr.net.operating-leg.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        let spec = &self.spec;
        out.extend_from_slice(&spec.id.to_bytes());
        out.extend_from_slice(&spec.operating_carrier.to_bytes());
        write_carrier(&mut out, spec.commercial_carrier);
        write_route(&mut out, &spec.route);
        out.push(action_tag(spec.action));
        write_string(&mut out, &spec.traffic);
        write_window(&mut out, spec.window);
        write_endpoints(&mut out, spec.leg_endpoints);
        write_endpoints(&mut out, spec.shipment_endpoints);
        write_permission(&mut out, self.permission.spec());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, RightsError> {
        let mut reader = Reader::new(bytes, Self::TAG)?;
        let spec = LegSpec {
            id: OperatingLegId::new(u128::from_be_bytes(reader.array()?)),
            operating_carrier: read_railroad(&mut reader)?,
            commercial_carrier: read_carrier(&mut reader)?,
            route: read_route(&mut reader)?,
            action: read_action(&mut reader)?,
            traffic: read_string(&mut reader)?,
            window: read_window(&mut reader)?,
            leg_endpoints: read_endpoints(&mut reader)?,
            shipment_endpoints: read_endpoints(&mut reader)?,
        };
        let permission = OperatingPermission::new(read_permission(&mut reader)?)?;
        reader.finish()?;
        let value = Self::new(spec, permission)?;
        if value.canonical_bytes() != bytes {
            return Err(RightsError::InvalidEncoding);
        }
        Ok(value)
    }
}

fn write_permission(out: &mut Vec<u8>, spec: &PermissionSpec) {
    out.extend_from_slice(&spec.id.to_bytes());
    match spec.kind {
        OperatingRightKind::DirectOperation => out.push(0),
        OperatingRightKind::Trackage { scope } => {
            out.extend_from_slice(&[
                1,
                match scope {
                    TrScope::Overhead => 0,
                    TrScope::Local => 1,
                    TrScope::Unspecified => 2,
                },
            ]);
        }
        OperatingRightKind::Haulage => out.push(2),
    }
    out.extend_from_slice(&spec.operating_carrier.to_bytes());
    write_carrier(out, spec.commercial_carrier);
    write_route(out, &spec.route);
    count(out, spec.actions.len());
    for action in &spec.actions {
        out.push(action_tag(*action));
    }
    count(out, spec.traffic.len());
    for traffic in &spec.traffic {
        write_string(out, traffic);
    }
    write_window(out, spec.valid);
    count(out, spec.endpoint_constraints.len());
    for constraint in &spec.endpoint_constraints {
        out.push(match constraint.basis {
            EndpointBasis::OperatingLeg => 0,
            EndpointBasis::Shipment => 1,
        });
        write_pair(out, constraint.endpoints);
    }
    out.extend_from_slice(spec.evidence.declaration.as_bytes());
    out.extend_from_slice(&spec.evidence.epoch.to_bytes());
}

fn read_permission(reader: &mut Reader<'_>) -> Result<PermissionSpec, RightsError> {
    let id = RightId::new(u128::from_be_bytes(reader.array()?));
    let kind = match reader.byte()? {
        0 => OperatingRightKind::DirectOperation,
        1 => OperatingRightKind::Trackage {
            scope: match reader.byte()? {
                0 => TrScope::Overhead,
                1 => TrScope::Local,
                2 => TrScope::Unspecified,
                _ => return Err(RightsError::InvalidEncoding),
            },
        },
        2 => OperatingRightKind::Haulage,
        _ => return Err(RightsError::InvalidEncoding),
    };
    let operating_carrier = read_railroad(reader)?;
    let commercial_carrier = read_carrier(reader)?;
    let route = read_route(reader)?;
    let n = reader.count(1)?;
    let mut actions = BTreeSet::new();
    for _ in 0..n {
        if !actions.insert(read_action(reader)?) {
            return Err(RightsError::InvalidEncoding);
        }
    }
    let n = reader.count(8)?;
    let mut traffic = BTreeSet::new();
    for _ in 0..n {
        if !traffic.insert(read_string(reader)?) {
            return Err(RightsError::InvalidEncoding);
        }
    }
    let valid = read_window(reader)?;
    let n = reader.count(33)?;
    let mut endpoint_constraints = Vec::with_capacity(n);
    for _ in 0..n {
        let basis = match reader.byte()? {
            0 => EndpointBasis::OperatingLeg,
            1 => EndpointBasis::Shipment,
            _ => return Err(RightsError::InvalidEncoding),
        };
        endpoint_constraints.push(EndpointConstraint {
            basis,
            endpoints: read_pair(reader)?,
        });
    }
    let evidence = ScenarioRightsEvidence {
        declaration: reader.digest()?,
        epoch: ScenarioEpochId::from_bytes(&reader.array::<32>()?)
            .map_err(|_| RightsError::InvalidEncoding)?,
    };
    Ok(PermissionSpec {
        id,
        kind,
        operating_carrier,
        commercial_carrier,
        route,
        actions,
        traffic,
        valid,
        endpoint_constraints,
        evidence,
    })
}

fn write_route(out: &mut Vec<u8>, route: &[DirectedSpan]) {
    count(out, route.len());
    for step in route {
        step.span.write(out);
        out.push(match step.direction {
            TravelDirection::Increasing => 0,
            TravelDirection::Decreasing => 1,
        });
    }
}
fn read_route(reader: &mut Reader<'_>) -> Result<Vec<DirectedSpan>, RightsError> {
    let n = reader.count(67)?;
    let mut route = Vec::with_capacity(n);
    for _ in 0..n {
        let span = SpanRef::read(reader)?;
        let direction = match reader.byte()? {
            0 => TravelDirection::Increasing,
            1 => TravelDirection::Decreasing,
            _ => return Err(RightsError::InvalidEncoding),
        };
        route.push(DirectedSpan { span, direction });
    }
    Ok(route)
}

fn write_window(out: &mut Vec<u8>, window: TickInterval) {
    out.extend_from_slice(&window.start.to_bytes());
    out.extend_from_slice(&window.end.to_bytes());
}
fn read_window(reader: &mut Reader<'_>) -> Result<TickInterval, RightsError> {
    let window = TickInterval {
        start: Tick::new(i64::from_be_bytes(reader.array()?)),
        end: Tick::new(i64::from_be_bytes(reader.array()?)),
    };
    validate_window(window)?;
    Ok(window)
}

fn write_pair(out: &mut Vec<u8>, pair: EndpointPair) {
    out.extend_from_slice(&pair.origin.to_bytes());
    out.extend_from_slice(&pair.destination.to_bytes());
}
fn read_pair(reader: &mut Reader<'_>) -> Result<EndpointPair, RightsError> {
    Ok(EndpointPair {
        origin: FacilityId::new(u128::from_be_bytes(reader.array()?)),
        destination: FacilityId::new(u128::from_be_bytes(reader.array()?)),
    })
}
fn write_endpoints(out: &mut Vec<u8>, endpoints: Option<EndpointPair>) {
    match endpoints {
        None => out.push(0),
        Some(pair) => {
            out.push(1);
            write_pair(out, pair);
        }
    }
}
fn read_endpoints(reader: &mut Reader<'_>) -> Result<Option<EndpointPair>, RightsError> {
    match reader.byte()? {
        0 => Ok(None),
        1 => Ok(Some(read_pair(reader)?)),
        _ => Err(RightsError::InvalidEncoding),
    }
}

fn write_carrier(out: &mut Vec<u8>, carrier: Option<RailroadId>) {
    match carrier {
        None => out.push(0),
        Some(carrier) => {
            out.push(1);
            out.extend_from_slice(&carrier.to_bytes());
        }
    }
}
fn read_railroad(reader: &mut Reader<'_>) -> Result<RailroadId, RightsError> {
    Ok(RailroadId::new_checked(u32::from_be_bytes(reader.array()?)))
}
fn read_carrier(reader: &mut Reader<'_>) -> Result<Option<RailroadId>, RightsError> {
    match reader.byte()? {
        0 => Ok(None),
        1 => Ok(Some(read_railroad(reader)?)),
        _ => Err(RightsError::InvalidEncoding),
    }
}

fn action_tag(action: OperatingAction) -> u8 {
    match action {
        OperatingAction::Transit => 0,
        OperatingAction::Pickup => 1,
        OperatingAction::Setout => 2,
        OperatingAction::Interchange => 3,
    }
}
fn read_action(reader: &mut Reader<'_>) -> Result<OperatingAction, RightsError> {
    match reader.byte()? {
        0 => Ok(OperatingAction::Transit),
        1 => Ok(OperatingAction::Pickup),
        2 => Ok(OperatingAction::Setout),
        3 => Ok(OperatingAction::Interchange),
        _ => Err(RightsError::InvalidEncoding),
    }
}
fn write_string(out: &mut Vec<u8>, value: &str) {
    count(out, value.len());
    out.extend_from_slice(value.as_bytes());
}
fn read_string(reader: &mut Reader<'_>) -> Result<String, RightsError> {
    let n = reader.count(1)?;
    let mut bytes = Vec::with_capacity(n);
    for _ in 0..n {
        bytes.push(reader.byte()?);
    }
    String::from_utf8(bytes).map_err(|_| RightsError::InvalidEncoding)
}
