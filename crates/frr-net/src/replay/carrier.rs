//! Bind A2 to the admitted full meso carrier. The old and new pins have
//! independent use checks. No cached graph or caller-supplied geometry
//! can stand in for a matching canonical table and A1 build.
use std::collections::BTreeMap;

use super::{
    ChainageInterval, Evidence, Fault, LineageReport, Station, Survey, SurveyFootprint,
    SurveySection,
};
use crate::{carrier::CarrierLink, coverage::CoverageFault, geodesy, narn, parity::NarnProjector};
use frr_core::{lane::LicenceLane, refusal::Refusal, time::UtcMillis};
use frr_ingest::{TableDigest, narn::NarnArc, narn_set::Coherence};
use frr_net_schema::{Determinism, Ledger, Level, NetSelection, ProjectionRequest, ViewMode};
use frr_src::admission::ReleaseSetManifest;

/// Station a native arc once in A1's canonical source measure, using the
/// cumulative chord lengths as weights. Shared cuts are rounded from
/// the same origin in both orientations. Never bridge a multipart gap.
fn native(row: &NarnArc) -> Result<(Vec<Station>, bool), Fault> {
    let mut vertices = Vec::new();
    for part in narn::parts(row).map_err(|_| Fault::Geometry)? {
        if part.len() < 2 || vertices.last().is_some_and(|v| *v != part[0]) {
            return Err(Fault::Geometry);
        }
        vertices.extend(part);
    }
    let reversed = row.from_node > row.to_node
        || (row.from_node == row.to_node && crate::carrier::reverse_loop(&vertices));
    if reversed {
        vertices.reverse();
    }
    let mut path: Vec<Station> = Vec::new();
    let mut total = 0u64;
    for v in vertices {
        let xyz_mm = geodesy::cartesian_mm(v).ok_or(Fault::Geometry)?;
        if let Some(prev) = path.last() {
            let square: i128 = xyz_mm
                .iter()
                .zip(prev.xyz_mm)
                .map(|(&p, q)| i128::from(p - q).pow(2))
                .sum();
            if square == 0 {
                continue;
            }
            let chord = square.isqrt();
            let nearest = chord + i128::from(square - chord * chord > chord);
            total = total.checked_add(nearest as u64).ok_or(Fault::Overflow)?;
        }
        path.push(Station {
            at_mm: total,
            xyz_mm,
        });
    }
    let length = row
        .length_mm
        .and_then(|m| u64::try_from(m).ok())
        .ok_or(Fault::Release)?;
    if total == 0 || length == 0 {
        return Err(Fault::Geometry);
    }
    for s in &mut path {
        s.at_mm = ((u128::from(s.at_mm) * u128::from(length) + u128::from(total / 2))
            / u128::from(total)) as u64;
    }
    Ok((super::geometry::prepare(&path)?, reversed))
}

fn clip(path: &[Station], range: ChainageInterval, forward: bool) -> Result<Vec<Station>, Fault> {
    if range.start >= range.end || path.last().is_none_or(|s| range.end > s.at_mm) {
        return Err(Fault::Geometry);
    }
    let mut stations = vec![super::geometry::station(path, range.start)];
    stations.extend(
        path.iter()
            .filter(|s| range.start < s.at_mm && s.at_mm < range.end)
            .copied(),
    );
    stations.push(super::geometry::station(path, range.end));
    if !forward {
        stations.reverse();
    }
    for s in &mut stations {
        s.at_mm = if forward {
            s.at_mm - range.start
        } else {
            range.end - s.at_mm
        };
    }
    Ok(stations)
}

impl SurveyFootprint {
    /// Geometry conversion only. The admission boundary is Replay::replay.
    pub fn from_carrier(
        link: &CarrierLink,
        rows: &BTreeMap<u32, &NarnArc>,
        table: TableDigest,
    ) -> Result<Self, Fault> {
        let (version, length) = crate::carrier::link_version(link, table).ok_or(Fault::Geometry)?;
        let mut path: Vec<Station> = Vec::new();
        let mut sections = Vec::new();
        let mut at = 0u64;
        for (&(key, forward), m) in link.arcs.iter().zip(&link.measures) {
            let row = *rows.get(&key).ok_or(Fault::Release)?;
            if i64::from(key) != row.arc {
                return Err(Fault::Release);
            }
            let (stations, reversed) = native(row)?;
            let range = ChainageInterval {
                start: m.from.get(),
                end: m.to.get(),
            };
            let part = clip(&stations, range, forward != reversed)?;
            for mut s in part {
                if s.at_mm == 0
                    && let Some(last) = path.last()
                {
                    if last.xyz_mm != s.xyz_mm {
                        return Err(Fault::Geometry);
                    }
                    continue;
                }
                s.at_mm = s.at_mm.checked_add(at).ok_or(Fault::Overflow)?;
                path.push(s);
            }
            at = at.checked_add(range.length()).ok_or(Fault::Overflow)?;
            let territory = match &row.state {
                Some(state) => format!("{}-{state}", row.country),
                None => row.country.clone(),
            };
            sections.push(SurveySection {
                key,
                territory,
                end_mm: at,
                net: row.net.clone(),
                nodes: [
                    u32::try_from(row.from_node).map_err(|_| Fault::Release)?,
                    u32::try_from(row.to_node).map_err(|_| Fault::Release)?,
                ],
                tracks: row
                    .tracks
                    .map(u32::try_from)
                    .transpose()
                    .map_err(|_| Fault::Release)?,
            });
        }
        if at != length.get() {
            return Err(Fault::Geometry);
        }
        Self::new(version, link.shape, sections, &path)
    }
}

fn survey(p: &NarnProjector<'_>, req: &ProjectionRequest) -> Result<Survey, Fault> {
    let c = &p.carrier;
    let mut region: Vec<_> = req.region.0.split(',').collect();
    region.sort_unstable();
    if req.level != Level::Meso
        || !matches!(req.mode, ViewMode::Record)
        || !matches!(req.selection, NetSelection::AsKnown)
        || req.det != Determinism::D0
        || !req.attrs.0.is_empty()
        || req.as_of.simulation().is_some()
        || region != ["CA", "MX", "US"]
    {
        return Err(Fault::Release);
    }
    p.pin
        .resolve_for(c, req, super::READ_SCOPE)
        .map_err(pin_fault)?;
    if matches!(&p.pin.receipt.coherence, Coherence::Mixed { .. }) {
        return Err(Fault::Release);
    }
    let rows = p
        .pin
        .lines
        .rows
        .iter()
        .map(|row| Ok((u32::try_from(row.arc).map_err(|_| Fault::Release)?, row)))
        .collect::<Result<BTreeMap<_, _>, Fault>>()?;
    if rows.len() != p.pin.lines.rows.len() {
        return Err(Fault::Release);
    }
    let links = c
        .carrier
        .links
        .iter()
        .map(|link| SurveyFootprint::from_carrier(link, &rows, p.pin.lines.digest))
        .collect::<Result<Vec<_>, _>>()?;
    Survey::new(
        c.lines.clone(),
        p.pin.manifest.id(),
        UtcMillis::new(p.pin.receipt.lines.retrieved_at_ms),
        links,
    )
}

fn pin_fault(e: CoverageFault) -> Fault {
    match e {
        CoverageFault::Read(_, _) => Fault::UseDenied,
        _ => Fault::Release,
    }
}

/// Live entry point at the trusted composition root. The caller supplies
/// the writer's record stamp and the frozen judgement commitment. Both
/// pins are resolved for net.replay, independent of any project grant.
pub struct Replay<'a> {
    pub predecessor: &'a NarnProjector<'a>,
    pub successor: &'a NarnProjector<'a>,
    pub request: &'a ProjectionRequest,
    pub evidence: Evidence<'a>,
}

impl Replay<'_> {
    pub fn replay(
        &self,
        old: &Ledger,
        new_release: ReleaseSetManifest,
    ) -> Result<(Ledger, LineageReport), Box<Refusal>> {
        self.checked(old, &new_release, None)
            .map_err(Fault::refusal)
    }
    pub(super) fn checked(
        &self,
        old: &Ledger,
        new_release: &ReleaseSetManifest,
        pair: Option<[frr_core::ContentHash; 2]>,
    ) -> Result<(Ledger, LineageReport), Fault> {
        self.authorize_pair(new_release, pair)?;
        super::check_ledger(
            old,
            self.successor.carrier.lines,
            self.request.as_of.cutoff(),
            &self.evidence,
            false,
        )?;
        let a = survey(self.predecessor, self.request)?;
        let b = survey(self.successor, self.request)?;
        super::analyse_checked(old, &a, &b, &self.evidence)
    }

    pub(super) fn authorize_pair(
        &self,
        new_release: &ReleaseSetManifest,
        pair: Option<[frr_core::ContentHash; 2]>,
    ) -> Result<(), Fault> {
        for p in [self.predecessor, self.successor] {
            p.access
                .authorize(self.request)
                .map_err(|_| Fault::Access)?;
        }
        // Authorize *both* reads before inspecting either table or the
        // predecessor ledger. resolve_for rechecks each member at use.
        for p in [self.predecessor, self.successor] {
            if self.request.lane_ceiling != LicenceLane::Open
                || p.carrier.carrier_taint.lane() != LicenceLane::Open
            {
                return Err(Fault::Lane);
            }
            let receipts = p
                .pin
                .authorize_members(&p.carrier, self.request, super::READ_SCOPE)
                .map_err(pin_fault)?;
            let recorded = self.evidence.recorded.first_known_at();
            if receipts
                .iter()
                .any(|r| r.anchor().first_known_at() > recorded)
                || p.pin.receipt.capture_interval[1] > recorded.get()
            {
                return Err(Fault::Release);
            }
        }
        if pair.is_some_and(|ids| {
            ids != [
                self.predecessor.pin.manifest.id().0,
                self.successor.pin.manifest.id().0,
            ]
        }) || self.successor.pin.manifest != new_release
            || new_release.expected_predecessor != Some(self.predecessor.pin.manifest.id())
            || self.predecessor.carrier.cut != self.successor.carrier.cut
        {
            return Err(Fault::Release);
        }
        Ok(())
    }
}

impl Fault {
    pub(super) fn refusal(self) -> Box<Refusal> {
        let (code, rule) = match self {
            Self::Access => (302, "§12.5"),
            Self::Lane => (330, "NL-11"),
            Self::UseDenied => (306, "OD-01"),
            Self::Attestation => (302, "LIC-5"),
            Self::Release | Self::Holdout | Self::Archive => (250, "§6.3"),
            Self::Geometry | Self::InvalidSupport(_) => (151, "§12.6"),
            Self::Duplicate(_) | Self::Overflow => (543, "§12.6"),
        };
        frr_claim::claim::registered_refusal_by_code(code, format!("{self:?}"), rule)
    }
}
