//! Bind one service request to the same record cut as the physical view.
//! A reader never accepts a pre-authorized view or precomputed answer.
use super::{Answer, Cut, Fault, Origin, Register, Request, RightsView, When, verify};
use crate::{
    ceiling::within_ceiling,
    dated::DatedProjection,
    parity::{NarnProjector, release_fault},
    project::ProjectFault,
    rights::parity::READ_SCOPE,
};
use frr_core::lane::{LicenceLane, Taint};
use frr_ingest::CommittedSnapshots;
use frr_net_schema::{ClaimId, Ledger, ProjectionRequest};
use std::collections::BTreeSet;

/// The host resolves the civil instant, record scope, and the exact service
/// being requested. Include every readable deployment input in `taint`.
#[derive(Clone, Copy)]
pub struct RightsRead<'a> {
    pub projector: &'a NarnProjector<'a>,
    pub ledger: &'a Ledger,
    pub projection: &'a ProjectionRequest,
    pub snapshots: &'a CommittedSnapshots,
    pub registry: &'a Register,
    pub when: When,
    pub service: &'a Request,
    pub taint: &'a Taint,
}

pub struct RecordAnswer {
    pub answer: Answer,
    pub physical: DatedProjection,
    /// The checked operating register, including transitive claim parents.
    /// These are the inputs read, even for an unsupported service.
    pub claims: BTreeSet<ClaimId>,
    pub taint: Taint,
}

#[derive(Debug)]
pub enum ReadFault {
    Grant(ProjectFault),
    Projection(ProjectFault),
    Register(Fault),
}

struct Checked<'a> {
    view: RightsView<'a>,
    physical: DatedProjection,
    claims: BTreeSet<ClaimId>,
    taint: Taint,
}

impl RightsRead<'_> {
    pub fn read(&self) -> Result<RecordAnswer, ReadFault> {
        let inputs = self
            .projector
            .carrier
            .valid_at
            .ok_or(ReadFault::Projection(ProjectFault::UnresolvedInstant))?;
        let cut = Cut::record(&self.projection.as_of, self.when, inputs.evidence)
            .ok_or(ReadFault::Register(Fault::Clock))?;
        within_ceiling(LicenceLane::Open, self.taint)
            .map_err(|e| ReadFault::Grant(ProjectFault::Ceiling(e)))?;
        let checked = resolve(
            self.projector,
            self.ledger,
            self.projection,
            self.snapshots,
            self.registry,
            cut,
        )?;
        let taint = checked
            .physical
            .receipt()
            .taint
            .join(&checked.taint)
            .join(self.taint);
        within_ceiling(LicenceLane::Open, &taint)
            .map_err(|e| ReadFault::Grant(ProjectFault::Ceiling(e)))?;
        Ok(RecordAnswer {
            answer: checked.view.query(self.service),
            claims: checked.claims,
            physical: checked.physical,
            taint,
        })
    }
}

impl<'a> RightsView<'a> {
    /// Re-resolve the carrier and read both physical and legal evidence
    /// from the same ledger version, time and release. The cut specifies
    /// the record and leg. Only the projector can supply validity witnesses.
    pub fn record(
        projector: &NarnProjector<'a>,
        ledger: &Ledger,
        request: &ProjectionRequest,
        snapshots: &CommittedSnapshots,
        registry: &'a Register,
        cut: Cut<'a>,
    ) -> Result<Self, Fault> {
        resolve(projector, ledger, request, snapshots, registry, cut)
            .map(|checked| checked.view)
            .map_err(|failure| match failure {
                ReadFault::Grant(_) => Fault::Evidence,
                ReadFault::Projection(_) => Fault::Physical,
                ReadFault::Register(reason) => reason,
            })
    }
}

fn resolve<'a>(
    projector: &NarnProjector<'a>,
    ledger: &Ledger,
    request: &ProjectionRequest,
    snapshots: &CommittedSnapshots,
    registry: &'a Register,
    cut: Cut<'a>,
) -> Result<Checked<'a>, ReadFault> {
    if &request.as_of != cut.as_of || request.lane_ceiling != LicenceLane::Open {
        return Err(ReadFault::Register(Fault::Clock));
    }
    projector
        .authorize_record(request)
        .map_err(ReadFault::Grant)?;
    projector
        .pin
        .resolve_for(&projector.carrier, request, READ_SCOPE)
        .map_err(|f| ReadFault::Grant(release_fault(f)))?;
    let physical = match cut.when {
        When::At(_) => projector.dated(ledger, request, snapshots),
        When::During(leg) => projector.during(ledger, request, snapshots, leg),
    }
    .map_err(ReadFault::Projection)?;
    if matches!(cut.when, When::At(at) if physical.at() != at) {
        return Err(ReadFault::Register(Fault::Clock));
    }
    if physical.receipt().twin_version != ledger.version() {
        return Err(ReadFault::Register(Fault::Ledger));
    }
    let inputs = projector
        .carrier
        .valid_at
        .ok_or(ReadFault::Register(Fault::Clock))?;
    // Matching anchors alone do not imply matching evidence. Use the
    // physical read's witness set for both enrollment and later searches.
    let cut = Cut {
        evidence: inputs.evidence,
        ..cut
    };
    let (claims, taint) =
        verify(ledger, registry, cut, inputs.validity).map_err(ReadFault::Register)?;
    let view = RightsView::index(
        Origin::Record(physical.receipt().merkle_root),
        physical.graph(),
        &physical.partial_lengths,
        physical.spans(),
        physical.connections().turns.clone(),
        registry,
        cut,
    )
    .map_err(ReadFault::Register)?;
    Ok(Checked {
        view,
        physical,
        claims,
        taint,
    })
}
