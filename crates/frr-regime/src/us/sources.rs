//! Open government text only. The response hash covers the full HTTP body.
//! The Waybill blob contains the archived provision text used by the machine,
//! excluding the host's wrapper, navigation and scripts. These are different
//! objects. The earlier reading dates are those recorded in D5 and §26.3.
//!
//! §21103 keeps the chapeaux, enumerated paragraphs and waiver in order.
//! 77 FR 12408 retains the heading, date and excerpts of IV.A, IV.B.2,
//! IV.D, IV.E.6, V.A.2 and V.D.1. §228.19 is the annual edition PDF text
//! through the amendment note. §236.0 keeps (c)(2) and (d)(2). Blank lines
//! separate citation spans in the LII extracts. Reflow does not change the
//! source capture and requires a new archive pin.

use frr_core::{
    Digest,
    lane::{LicenceLane, SrcId},
    time::{CivilDate, UtcMillis},
};
use frr_src::{
    SchemaVersion,
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        Snapshot, UpstreamMeta,
    },
};
use frr_store::object::BlobRef;

type Date = (i32, u8, u8);
pub(super) fn date((y, m, d): Date) -> CivilDate {
    CivilDate::new(y, m, d).expect("registered civil date")
}

pub(super) struct Document {
    pub source: &'static str,
    pub url: &'static str,
    pub response: &'static str,
    pub text: &'static str,
    pub pin: &'static str,
    pub read_on: Option<Date>,
    captured_ms: i64,
    last_modified: &'static str,
    edition: Option<Date>,
}

pub(super) static STATUTE: Document = Document {
    source: "SRC-US-091",
    url: "https://www.law.cornell.edu/uscode/text/49/21103",
    response: "592804d48ee4d8665aacf216e9e6620fe8e3c33eb1dbe0b86e581fad2ac6503a",
    text: include_str!("../../fixtures/authority/21103.txt"),
    pin: "a794cafb1a725c2872fe22d9b71ff928ff51f5da32128c4054d78b852a996032",
    read_on: Some((2026, 11, 27)),
    captured_ms: 1798835249000,
    last_modified: "Fri, 12 Dec 2025 11:45:56 GMT",
    edition: None,
};

pub(super) static FRA: Document = Document {
    source: "SRC-US-092",
    url: "https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm",
    response: "065c963035812936bf2bf9ef68f09baab59c34cfe376349ccd7b71848ad6ad37",
    text: include_str!("../../fixtures/authority/77-fr-12408.txt"),
    pin: "104c0623f117076ddb0c410c2ff2e212f14b3384bc2d36d9e6f41434a521add5",
    read_on: Some((2026, 11, 27)),
    captured_ms: 1798835254000,
    last_modified: "Tue, 23 Sep 2025 00:32:28 GMT",
    edition: Some((2012, 2, 29)),
};

pub(super) static REPORT: Document = Document {
    source: "SRC-US-070",
    url: "https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/pdf/CFR-2025-title49-vol4-sec228-19.pdf",
    response: "320fc936735c638027fcb29cde169f35f6d5270e76e237d2a91ed060ebef2279",
    text: include_str!("../../fixtures/authority/228.19.txt"),
    pin: "305d5a64cbef1ccf352890659f2ec6b68b93664b804cead3ea317cb295cf66f5",
    read_on: Some((2026, 11, 28)),
    captured_ms: 1798835266000,
    last_modified: "Mon, 21 Dec 2026 17:47:54 GMT",
    edition: Some((2025, 10, 1)),
};

pub(super) static SIGNAL: Document = Document {
    source: "SRC-US-070",
    url: "https://www.law.cornell.edu/cfr/text/49/236.0",
    response: "94a39f3127ff6689e2763f7d38c5960dab0edcb7287373a0dd02bb5814640a7a",
    text: include_str!("../../fixtures/authority/236.0.txt"),
    pin: "baa2f325daa4d1531f1b753739ef18e3f747fc95c524951cc0e6d1dac16cf114",
    read_on: None,
    captured_ms: 1798835261000,
    last_modified: "Tue, 22 Dec 2026 10:57:09 GMT",
    edition: None,
};

pub(super) const DOCUMENTS: [&Document; 4] = [&STATUTE, &FRA, &REPORT, &SIGNAL];

// BD-0103. Government text (a)–(c) and (f)–(j) in source order.
// The plug-rail subparagraphs of (c) are a separate span.
pub(super) static RAIL: Document = Document {
    source: "SRC-US-070",
    url: "https://www.law.cornell.edu/cfr/text/49/213.237",
    response: "58010a9a32e9748de6abf4c2628228ccdce3008c9f31b3e74c5229fde766cd8c",
    text: include_str!("../../fixtures/authority/213.237.txt"),
    pin: "c8cdccb1142e35dbb668e3fdafc04188824c36bb14da9b8458b51547e6c5619d",
    read_on: Some((2026, 11, 27)),
    captured_ms: 1798837046000,
    last_modified: "Tue, 22 Dec 2026 10:57:03 GMT",
    edition: None,
};

impl Document {
    pub fn digest(&self) -> Digest {
        self.pin.parse().expect("registered text digest")
    }

    pub fn snapshot(&self) -> Snapshot {
        let source = SrcId::new(self.source).expect("registered source");
        let day = self.edition.map_or_else(super::capture_day, date);
        Snapshot::seal(AcquisitionManifest {
            source: source.clone(),
            entry_version: 1,
            schema: SchemaVersion {
                source,
                major: 1,
                minor: 0,
            },
            retrieved_at: UtcMillis::new(self.captured_ms),
            retrieval: Retrieval::Archive {
                origin: format!("{}#response-blake3={}", self.url, self.response),
            },
            raw: vec![BlobRef::from_content_hash(self.digest())],
            upstream: UpstreamMeta::LastModified(self.last_modified.into()),
            published: self.edition.map(date),
            data_period: DataPeriod { from: day, to: day },
            // Appendix J designates the government instruments themselves
            // PD. This designation does not extend to the host page.
            licence_evidence: LicenceEvidenceRef::IsEvidence,
            lane: LicenceLane::Open,
            acquisition: AcquisitionDisposition::CompleteUnpinned,
        })
    }
}
