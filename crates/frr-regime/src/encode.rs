//! Canonical bytes and digests of rows, so a receipt that cites a row is reproducible.
//!
//! Layout: a versioned name ending in a zero byte, then each field in declaration order. Integers are
//! big-endian; a date is its six `CivilDate::to_bytes` bytes; text and lists carry a `u64` length; an
//! `Option` is 0, or 1 and the value; a variant is the one-byte tag written below, then its fields. A
//! window bound is tagged 0 `Exact`, 1 `Between`, 2 `NotBefore`, 3 `NotAfter`, 4 `Open`, 5 `Unbounded`,
//! with instants as `i64` milliseconds and a witness as its 32 bytes.

use frr_claim::{TimeBound, ValidWindow};
use frr_core::Digest;
use frr_core::time::CivilDate;
use frr_src::custody::SourceRef;

use crate::row::{
    DocketAction, DocketKind, DocketStatus, LawStatus, LawVersion, LegalInstrumentKind, LimitBasis,
    RemandState, TextPolicy,
};

const LAW_VERSION: &[u8] = b"frr.regime.law_version.v1\0";
const DOCKET_ACTION: &[u8] = b"frr.regime.docket_action.v1\0";

impl LawVersion {
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Out(LAW_VERSION.to_vec());
        out.u32(self.id.get());
        out.u8(self.jurisdiction.code());
        out.u8(instrument_tag(self.instrument));
        out.text(&self.citation);
        out.text(self.provision.as_str());
        out.status(&self.status);
        out.window(&self.valid);
        out.sources(&self.sources);
        out.date(self.verified_on);
        out.u8(text_policy_tag(self.text_policy));
        out.count(self.limits.len());
        for limit in &self.limits {
            out.limit(limit);
        }
        out.0
    }

    pub fn digest(&self) -> Digest {
        Digest::hash(&self.canonical_bytes())
    }
}

impl DocketAction {
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Out(DOCKET_ACTION.to_vec());
        out.u32(self.id.get());
        out.text(self.docket.as_str());
        out.count(self.targets.len());
        for target in &self.targets {
            out.u32(target.get());
        }
        out.u8(docket_kind_tag(self.kind));
        match &self.status {
            DocketStatus::Open { comments_close } => {
                out.u8(0);
                out.opt_date(*comments_close);
            }
            DocketStatus::UnderReview => out.u8(1),
            DocketStatus::PostJudicialReview => out.u8(2),
            DocketStatus::Decided { date, outcome } => {
                out.u8(3);
                out.date(*date);
                out.text(outcome);
            }
            DocketStatus::Withdrawn => out.u8(4),
        }
        out.date(self.date);
        out.sources(&self.sources);
        out.date(self.verified_on);
        out.0
    }

    pub fn digest(&self) -> Digest {
        Digest::hash(&self.canonical_bytes())
    }
}

struct Out(Vec<u8>);

impl Out {
    fn u8(&mut self, value: u8) {
        self.0.push(value);
    }

    fn u32(&mut self, value: u32) {
        self.0.extend_from_slice(&value.to_be_bytes());
    }

    fn count(&mut self, len: usize) {
        // A usize always fits a u64 on the targets the workspace builds.
        self.0.extend_from_slice(&(len as u64).to_be_bytes());
    }

    fn text(&mut self, text: &str) {
        self.count(text.len());
        self.0.extend_from_slice(text.as_bytes());
    }

    fn date(&mut self, date: CivilDate) {
        self.0.extend_from_slice(&date.to_bytes());
    }

    fn opt_date(&mut self, date: Option<CivilDate>) {
        match date {
            None => self.u8(0),
            Some(date) => {
                self.u8(1);
                self.date(date);
            }
        }
    }

    fn bound(&mut self, bound: TimeBound) {
        match bound {
            TimeBound::Exact(t) => {
                self.u8(0);
                self.0.extend_from_slice(&t.get().to_be_bytes());
            }
            TimeBound::Between {
                not_before,
                not_after,
            } => {
                self.u8(1);
                self.0.extend_from_slice(&not_before.get().to_be_bytes());
                self.0.extend_from_slice(&not_after.get().to_be_bytes());
            }
            TimeBound::NotBefore(t) => {
                self.u8(2);
                self.0.extend_from_slice(&t.get().to_be_bytes());
            }
            TimeBound::NotAfter(t) => {
                self.u8(3);
                self.0.extend_from_slice(&t.get().to_be_bytes());
            }
            TimeBound::Open => self.u8(4),
            TimeBound::Unbounded { witness } => {
                self.u8(5);
                self.0.extend_from_slice(&witness.to_bytes());
            }
        }
    }

    fn window(&mut self, window: &ValidWindow) {
        self.bound(window.start());
        self.bound(window.end());
    }

    fn sources(&mut self, sources: &[SourceRef]) {
        self.count(sources.len());
        for source in sources {
            self.text(&source.url);
            self.date(source.retrieved);
            self.0.extend_from_slice(source.digest.as_bytes());
        }
    }

    fn status(&mut self, status: &LawStatus) {
        match status {
            LawStatus::InForce => self.u8(0),
            LawStatus::Interim { pending } => {
                self.u8(1);
                self.text(pending.as_str());
            }
            LawStatus::Vacated {
                court,
                date,
                cite,
                remand,
            } => {
                self.u8(2);
                self.text(court);
                self.date(*date);
                self.text(cite);
                match remand {
                    RemandState::NoRemand => self.u8(0),
                    RemandState::Pending { docket } => {
                        self.u8(1);
                        self.text(docket.as_str());
                    }
                    RemandState::Resolved { successor } => {
                        self.u8(2);
                        match successor {
                            None => self.u8(0),
                            Some(id) => {
                                self.u8(1);
                                self.u32(id.get());
                            }
                        }
                    }
                }
            }
            LawStatus::NotYetEffective { effective } => {
                self.u8(3);
                self.date(*effective);
            }
            LawStatus::Expired { date } => {
                self.u8(4);
                self.date(*date);
            }
            LawStatus::Repealed { date, by } => {
                self.u8(5);
                self.date(*date);
                self.text(by.as_str());
            }
            LawStatus::Stayed { by, since, until } => {
                self.u8(6);
                self.text(by.as_str());
                self.date(*since);
                self.opt_date(*until);
            }
        }
    }

    fn limit(&mut self, limit: &LimitBasis) {
        match limit {
            LimitBasis::QualifiedPersonResponsibility => self.u8(0),
            LimitBasis::RailroadDesignation => self.u8(1),
            LimitBasis::ApprovalOrCertification => self.u8(2),
            LimitBasis::ProhibitedInContext { context } => {
                self.u8(3);
                self.text(context.as_str());
            }
            LimitBasis::EvidenceUnavailable => self.u8(4),
            LimitBasis::ProjectExclusion { basis } => {
                self.u8(5);
                self.text(basis.as_str());
            }
        }
    }
}

const fn instrument_tag(kind: LegalInstrumentKind) -> u8 {
    match kind {
        LegalInstrumentKind::Statute => 0,
        LegalInstrumentKind::Rule => 1,
        LegalInstrumentKind::Determination => 2,
        LegalInstrumentKind::Order => 3,
        LegalInstrumentKind::Concession => 4,
        LegalInstrumentKind::OperatingRule => 5,
        LegalInstrumentKind::Transitory => 6,
        LegalInstrumentKind::CollectiveAgreement => 7,
        LegalInstrumentKind::Interpretation => 8,
    }
}

const fn text_policy_tag(policy: TextPolicy) -> u8 {
    match policy {
        TextPolicy::PublicDomain => 0,
        TextPolicy::PublishedNoRedistribute => 1,
        TextPolicy::ModelOnly => 2,
    }
}

const fn docket_kind_tag(kind: DocketKind) -> u8 {
    match kind {
        DocketKind::ProposedRule => 0,
        DocketKind::ProposedRepeal => 1,
        DocketKind::FinalRule => 2,
        DocketKind::CourtReview => 3,
        DocketKind::Remand => 4,
        DocketKind::Application => 5,
        DocketKind::ResponsiveApplication => 6,
        DocketKind::PreliminaryAction => 7,
        DocketKind::Determination => 8,
    }
}

// The predicate names the exact successful check, including the observation
// being compared with the permitted maximum. The scoped receipt then names
// that predicate (or the reason no predicate was established).
impl crate::ScopedRuleReceipt {
    fn put_scope(&self, out: &mut Out) {
        out.u32(self.rule.0.get());
        out.text(self.rule.1.as_str());
        match self.authority {
            Some(id) => {
                out.u8(1);
                out.0.extend_from_slice(id.0.as_bytes());
            }
            None => out.u8(0),
        }
        out.window(&self.window);
        let span = self.span.canonical_bytes();
        out.count(span.len());
        out.0.extend_from_slice(&span);
        out.count(self.operation.movement_kinds.len());
        for kind in &self.operation.movement_kinds {
            out.text(kind);
        }
        match self.operation.max_speed_kmh {
            Some(speed) => {
                out.u8(1);
                out.0.extend_from_slice(&speed.to_be_bytes());
            }
            None => out.u8(0),
        }
        for conditions in [&self.operation.conditions, &self.conditions] {
            out.count(conditions.len());
            for id in conditions {
                out.0.extend_from_slice(id.0.as_bytes());
            }
        }
    }

    pub(crate) fn predicate_ref(
        &self,
        clause: &crate::ClauseEntry,
        request: crate::Operation<'_>,
    ) -> crate::PredicateReceiptRef {
        let mut out = Out(b"frr.regime.predicate.v1\0".to_vec());
        self.put_scope(&mut out);
        out.0.extend_from_slice(&clause.snapshot.0.to_bytes());
        out.0.extend_from_slice(clause.text_digest.as_bytes());
        out.0.extend_from_slice(&request.at.get().to_be_bytes());
        out.text(request.kind);
        match request.speed_kmh {
            Some(speed) => {
                out.u8(1);
                out.0.extend_from_slice(&speed.to_be_bytes());
            }
            None => out.u8(0),
        }
        out.0.extend_from_slice(&self.cut.to_bytes());
        crate::PredicateReceiptRef(Digest::hash(&out.0))
    }

    /// §26.3, in declaration order, using the row encoding above and
    /// Fieldbook's canonical SpanRef. The last 32 bytes identify the cut.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Out(b"frr.regime.scoped_rule.v1\0".to_vec());
        self.put_scope(&mut out);
        match &self.verdict {
            crate::Applicability::Applies { proof } => {
                out.u8(0);
                out.0.extend_from_slice(proof.0.as_bytes());
            }
            crate::Applicability::OutsideScope => out.u8(1),
            crate::Applicability::Unresolved { missing } => {
                out.u8(2);
                out.count(missing.len());
                for premise in missing {
                    out.text(premise.as_str());
                }
            }
        }
        out.0.extend_from_slice(&self.cut.to_bytes());
        out.0
    }

    pub fn receipt_ref(&self) -> crate::ScopedRuleReceiptRef {
        use frr_core::key::Sha256;
        use sha2::Digest as _;
        let bytes = self.canonical_bytes();
        let input = if cfg!(feature = "mut-receipt-ref-over-partial-encoding") {
            eprintln!("MUTANT_ACTIVATED: mut-receipt-ref-over-partial-encoding (omitted cut)");
            bytes
                .strip_suffix(self.cut.to_bytes().as_slice())
                .expect("cut suffix")
        } else {
            bytes.as_slice()
        };
        crate::ScopedRuleReceiptRef::new(Sha256(sha2::Sha256::digest(input).into()))
    }
}

// Register bundles use the same wire primitives as a row. No platform-sized
// integer, map traversal order, or textual debug representation enters a pin.
impl Out {
    fn scope_keys(
        &mut self,
        movement: Option<&crate::MovementRef>,
        parties: impl ExactSizeIterator<Item = frr_core::key::PartyId>,
        territory: impl ExactSizeIterator<Item = crate::RegionRef>,
        class: Option<crate::CarrierClass>,
    ) {
        if let Some(movement) = movement {
            self.u8(1);
            self.text(movement.as_str());
        } else {
            self.u8(0);
        }
        self.count(parties.len());
        for id in parties {
            self.0.extend_from_slice(&id.to_bytes());
        }
        self.count(territory.len());
        for id in territory {
            self.0.extend_from_slice(id.digest().as_bytes());
        }
        self.u8(match class {
            None => 0,
            Some(crate::CarrierClass::ClassI) => 1,
            Some(crate::CarrierClass::ClassII) => 2,
            Some(crate::CarrierClass::ClassIII) => 3,
            Some(crate::CarrierClass::NonUs) => 4,
        });
    }

    fn terms(&mut self, terms: &crate::InstrumentTerms) {
        self.scope_keys(
            terms.movement.as_ref(),
            terms.parties.iter().copied(),
            terms.territory.iter().copied(),
            terms.carrier_class,
        );
        self.count(terms.conditions.len());
        for condition in &terms.conditions {
            self.0.extend_from_slice(condition.0.as_bytes());
        }
        if let Some(price) = terms.price_basis {
            self.u8(1);
            self.0.extend_from_slice(price.as_bytes());
        } else {
            self.u8(0);
        }
    }

    fn basis(&mut self, basis: &crate::RegimeBasis) {
        match basis {
            crate::RegimeBasis::Recorded => self.u8(0),
            crate::RegimeBasis::Hypothetical { branch } => {
                self.u8(1);
                self.text(branch.as_str());
            }
        }
    }

    fn laws(&mut self, ids: &[crate::LawVersionId]) {
        self.count(ids.len());
        for id in ids {
            self.u32(id.get());
        }
    }

    fn snapshots(&mut self, rows: &crate::Register, id: crate::RowId) {
        let pins = rows.snapshots(id);
        self.count(pins.len());
        for snapshot in pins {
            self.0.extend_from_slice(&snapshot.0.to_bytes());
        }
    }
}

impl crate::RegimeVersion {
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Out(b"frr.regime.version.v1\0".to_vec());
        out.laws(&self.instruments);
        out.count(self.actions.len());
        for id in &self.actions {
            out.u32(id.get());
        }
        out.0.extend_from_slice(&self.cut.to_bytes());
        let scope = &self.scope;
        out.0.extend_from_slice(scope.action.as_bytes());
        out.scope_keys(
            scope.movement.as_ref(),
            scope.parties.iter().copied(),
            scope.territory.iter().copied(),
            scope.carrier_class,
        );
        out.date(scope.effective);
        out.basis(&self.basis);
        out.0
    }

    pub fn digest(&self) -> Digest {
        Digest::hash(&self.canonical_bytes())
    }
}

impl crate::CabRegister {
    pub fn docket_cursor(&self) -> crate::DocketCursor {
        let mut out = Out(b"frr.regime.docket_cursor.v1\0".to_vec());
        for action in self.rows().actions() {
            out.0.extend_from_slice(action.digest().as_bytes());
            out.u8(u8::from(self.reviewed(action)));
        }
        crate::DocketCursor(Digest::hash(&out.0))
    }
}

pub(crate) fn revision(
    register: &crate::CabRegister,
    rules: &crate::ActionRules,
    cursor: crate::DocketCursor,
    unwitnessed: &std::collections::BTreeSet<crate::LawVersionId>,
) -> crate::RegisterRevision {
    let mut out = Out(b"frr.regime.revision.v1\0".to_vec());
    out.0.extend_from_slice(&register.cut().to_bytes());
    out.u8(u8::from(register.synthetic()));
    out.date(register.as_of());
    out.0.extend_from_slice(cursor.0.as_bytes());
    let rows = register.rows();
    out.count(rows.laws().count());
    for law in rows.laws() {
        out.0.extend_from_slice(law.digest().as_bytes());
        out.u8(u8::from(unwitnessed.contains(&law.id)));
        out.snapshots(rows, crate::RowId::Law(law.id));
    }
    out.count(rows.actions().count());
    for action in rows.actions() {
        out.snapshots(rows, crate::RowId::Docket(action.id));
    }
    out.count(rules.len());
    for (action, requirements) in rules {
        out.0.extend_from_slice(action.as_bytes());
        out.count(requirements.len());
        for (slot, requirement) in requirements {
            out.text(slot.as_str());
            out.u8(match requirement.role {
                crate::InstrumentRole::Authority => 0,
                crate::InstrumentRole::Approval => 1,
                crate::InstrumentRole::PriceBasis => 2,
            });
            out.count(requirement.alternatives.len());
            for (id, terms) in &requirement.alternatives {
                out.u32(id.get());
                out.terms(terms);
            }
        }
    }
    // Only the declared path and its instruments affect the predicate.
    // Display names and elicited probabilities cannot grant authority.
    let mut paths = std::collections::BTreeSet::new();
    for (card, branch) in register.scenarios() {
        let mut path = Out(Vec::new());
        path.date(card.effective);
        path.basis(&branch.basis);
        let mut ids = branch.instruments.clone();
        ids.sort_unstable();
        ids.dedup();
        path.laws(&ids);
        paths.insert(path.0);
    }
    out.count(paths.len());
    for path in paths {
        out.0.extend(path);
    }
    crate::RegisterRevision(Digest::hash(&out.0))
}

impl crate::audit::Review {
    pub(crate) fn digest(&self) -> Digest {
        let mut out = Out(b"frr.regime.audit_review.v1\0".to_vec());
        out.0.extend_from_slice(self.reviewer.as_bytes());
        out.0.extend_from_slice(self.source.as_bytes());
        out.text(&self.quote);
        out.status(&self.status);
        out.window(&self.valid);
        out.successor(self.successor);
        Digest::hash(&out.0)
    }
}

impl Out {
    fn successor(&mut self, id: Option<crate::LawVersionId>) {
        self.u8(u8::from(id.is_some()));
        if let Some(value) = id {
            self.u32(value.get());
        }
    }

    fn scopes(&mut self, scopes: &[crate::audit::JurisdictionScope]) {
        self.count(scopes.len());
        for scope in scopes {
            self.u8(scope.jurisdiction.code());
            self.laws(&scope.rows);
        }
    }
}

impl crate::audit::AuditReceipt {
    pub fn canonical_bytes(&self) -> Vec<u8> {
        use crate::audit::{Attempt, Disposition};
        let mut out = Out(b"frr.regime.audit.v1\0".to_vec());
        out.0.extend_from_slice(self.register_revision.0.as_bytes());
        out.date(self.today);
        out.u8(u8::from(self.synthetic));
        out.count(self.rows.len());
        for row in &self.rows {
            out.u32(row.row.get());
            out.u8(row.jurisdiction.code());
            out.u8(match row.disposition {
                Disposition::Verified => 0,
                Disposition::Corrected => 1,
                Disposition::Stale => 2,
                Disposition::Unreachable => 3,
                Disposition::PendingReview => 4,
            });
            out.0.extend_from_slice(row.snapshot.as_bytes());
            out.window(&row.valid);
            out.0.extend_from_slice(row.docket.0.as_bytes());
            out.0.extend_from_slice(&row.previous_at.to_bytes());
            out.0.extend_from_slice(&row.verified_at.to_bytes());
            out.0.extend_from_slice(&row.checked_at.to_bytes());
            out.count(row.attempts.len());
            for attempt in &row.attempts {
                match attempt {
                    Attempt::Captured { snapshot, digest } => {
                        out.u8(1);
                        out.0.extend_from_slice(&snapshot.0.to_bytes());
                        out.0.extend_from_slice(digest.as_bytes());
                    }
                    Attempt::Unreachable => out.u8(0),
                }
            }
            out.count(row.pending_actions.len());
            for action in &row.pending_actions {
                out.u32(action.get());
            }
            out.u8(u8::from(row.review.is_some()));
            if let Some(review) = row.review {
                out.0.extend_from_slice(review.as_bytes());
            }
            out.successor(row.successor);
            out.u8(u8::from(row.planted_error));
        }
        out.scopes(&self.releasable);
        out.scopes(&self.blocked);
        out.count(self.by_jurisdiction.len());
        for counts in &self.by_jurisdiction {
            out.u8(counts.jurisdiction.code());
            out.u32(counts.enrolled);
            out.u32(counts.stale);
            out.u32(counts.pending_review);
        }
        out.0
    }

    pub fn digest(&self) -> Digest {
        Digest::hash(&self.canonical_bytes())
    }
}
