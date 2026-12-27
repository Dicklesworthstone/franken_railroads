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
