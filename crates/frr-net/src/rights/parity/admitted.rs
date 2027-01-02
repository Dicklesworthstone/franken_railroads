//! Record-only R-1 parity. The workbook and both NARN members have
//! independent admissions. No permission follows from a successful match.
use super::{Allocation, Fault, READ_SCOPE, Release, Report, Request, Roster, measure};
use crate::{ceiling::within_ceiling, parity::release_fault, project::ProjectFault};
use frr_claim::InformationCut;
use frr_core::lane::{LicenceLane, Taint};
use frr_ingest::{CommittedSnapshots, Interpretation, ParseRefusal, Parser, SnapshotId, r1};
use frr_net_schema::{Determinism, Level, NetSelection, ProjectionReceipt, ViewMode};
use frr_src::admission::{AdmissionId, ReadGate};

/// The importer supplies an exact source admission, never a precomputed
/// table or a grant derived from the filing selector.
#[derive(Clone, Copy)]
pub struct FilingPin<'a> {
    pub store: &'a CommittedSnapshots,
    pub gate: &'a ReadGate,
    pub path: &'a str,
    pub snapshot: SnapshotId,
    pub admission: AdmissionId,
}

/// One deployment's candidate set for one authenticated record read.
/// Taint includes the roster, allocations and all other readable inputs.
#[derive(Clone, Copy)]
pub struct ParityRead<'a> {
    pub filing: FilingPin<'a>,
    pub roster: &'a Roster,
    pub allocation: &'a Allocation,
    pub releases: &'a [Release<'a>],
    pub taint: &'a Taint,
}

pub struct ParityResult<'a> {
    pub report: Report,
    pub selected: &'a Release<'a>,
    pub projection: ProjectionReceipt,
    pub filing: Interpretation,
    pub admission: AdmissionId,
}

#[derive(Debug)]
pub enum ReadFault {
    Project(ProjectFault),
    FilingUse,
    Parse(ParseRefusal),
    Comparison(Fault),
}

impl From<ProjectFault> for ReadFault {
    fn from(error: ProjectFault) -> Self {
        Self::Project(error)
    }
}

impl<'a> ParityRead<'a> {
    /// Every read rechecks the principal and current source permissions,
    /// including on a request for exactly the same filing and ledger cut.
    pub fn read(self) -> Result<ParityResult<'a>, ReadFault> {
        let base = self.releases.first().ok_or(ProjectFault::ReleaseMismatch)?;
        let request = base.request;
        let before = base.ledger.version();
        for release in self.releases {
            release
                .projector
                .access
                .authorize(release.request)
                .map_err(|_| ProjectFault::AccessDenied)?;
            if release.request != request
                || release.ledger.version() != before
                || release.projector.carrier.cut != base.projector.carrier.cut
            {
                return Err(ProjectFault::ReleaseMismatch.into());
            }
        }
        if request.det != Determinism::D0
            || request.level != Level::Meso
            || !matches!(request.mode, ViewMode::Record)
            || !matches!(request.selection, NetSelection::AsKnown)
            || !matches!(request.as_of.information(), InformationCut::TwinRecord)
            || request.as_of.simulation().is_some()
            || request.lane_ceiling != LicenceLane::Open
        {
            return Err(ProjectFault::AccessDenied.into());
        }
        within_ceiling(LicenceLane::Open, self.taint).map_err(ProjectFault::Ceiling)?;
        let pin = self.filing;
        let admission = pin
            .gate
            .read_member(pin.path, pin.snapshot, READ_SCOPE, pin.admission)
            .map_err(|_| ReadFault::FilingUse)?;
        let known = admission.anchor().first_known_at();
        if known > request.as_of.cutoff() {
            return Err(ProjectFault::ReleaseMismatch.into());
        }
        let acquired = pin
            .store
            .snapshot(pin.snapshot)
            .ok_or(ProjectFault::ReleaseMismatch)?;
        let manifest = acquired.manifest();
        if manifest.retrieved_at > known
            || manifest.lane != LicenceLane::Open
            || manifest.source != r1::StbParser.source()
            || manifest.schema != r1::schema()
        {
            return Err(ProjectFault::ReleaseMismatch.into());
        }
        let table = pin
            .store
            .stb_mileage(pin.snapshot)
            .map_err(ReadFault::Parse)?;
        let filing = Interpretation {
            snapshot: pin.snapshot,
            parser: r1::StbParser.version(),
            schema: r1::schema(),
            canonical: table.digest,
        };
        if !table.verify() || filing.id() != admission.interpretation() {
            return Err(ProjectFault::ReleaseMismatch.into());
        }
        let measurement = measure(
            &Request {
                filing: &table,
                roster: self.roster,
                allocation: self.allocation,
            },
            self.releases,
        )
        .map_err(|error| match error {
            Fault::Coverage(fault) => ReadFault::Project(release_fault(fault)),
            other => ReadFault::Comparison(other),
        })?;
        let projection = measurement.projection;
        if projection.twin_version != before
            || measurement.selected.ledger.version() != before
            || projection.evidence_cut != base.projector.carrier.cut
        {
            return Err(ProjectFault::ReleaseMismatch.into());
        }
        Ok(ParityResult {
            report: measurement.report,
            selected: measurement.selected,
            projection,
            filing,
            admission: pin.admission,
        })
    }
}
