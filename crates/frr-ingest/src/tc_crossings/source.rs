//! One reviewed schema and release. The archive command verifies the HTTP
//! chain separately. No network client or wall clock enters the interpreter.
use super::*;
use frr_core::time::{CivilDate, UtcMillis};
use frr_src::{
    AccessMode, Admissibility, AttributionText, Cadence, ChangeProbe, ColumnSpec, EntryDraft,
    KeySpec, Layer, Licence, LicenceLane, MethodVersion, MirrorPolicy, PollPolicy, Quirk,
    RailObject, RegimeId, RegistrationContext, Registry, RevisionPolicy, Role, RoleAssignment,
    RolePlan, SchemaContract, SliceSelector, SourceBaselineRule, SourceJurisdiction, SourceStatus,
    Verification, VerificationMark, VintageSemantics,
    check::{ExpectedExtentRule, GranularityContract},
    custody::{
        AcquisitionDisposition, AcquisitionManifest, DataPeriod, LicenceEvidenceRef, Retrieval,
        UpstreamMeta,
    },
};
use std::{collections::BTreeSet, time::Duration};

pub const SOURCE: &str = "SRC-CA-004";
pub const RELEASE: &str = "SRC-CA-004/2023/en/1";
pub const TERMS: &str = "Contains information licensed under the Open Government Licence – Canada. https://open.canada.ca/en/open-government-licence-canada";
const PACKAGE: &str = "d0f54727-6c0b-4e5a-aa04-ea1463cf9f4c";
pub(super) const SCOPE: &str = "yard-check.ca.crossing-point.calibrate/1";

// BLAKE3 addresses in snapshot order, independently measured over the five
// terminal bodies. The package includes the publisher and full resource IDs.
const INPUTS: [&str; 5] = [
    "03f0ddebb7c2ec66146012e8566cbd0043339906553ac3851265470f1b79fc11",
    "e71b4358fd41296812e767f3c4e488073221963124d87cbc4d529cbe4d0bf34f",
    "9bfb713d8c7f3be0528117c78d306f50be480c15c9c937c744c9e4d6eb8830db",
    "e00d24379b5dad0b7a3e6b65204d7d1ee28f66af8ebca09a59ce95a560256ffc",
    "bafc32a282371302670175f64bceafeae524b250277ee221f8c298ce02c4468a",
];
// Independently decoded with csv.DictReader, exact Fraction, and the
// PO-SRC table algorithm. These expectations precede the Rust parser.
const EXTENT: &str = "a696fda32784017eca8fbdbecea88c11c34f77ad139a08deecfc01d5863fc4c9";
const TABLE: &str = "a6994385995dd9da496f416dbecc75a2c156ba476d7ea864696f0b30c6f1fff2";
pub(super) const FIRST: UtcMillis = UtcMillis::new(1_798_700_074_095);
const TERMS_FIRST: UtcMillis = UtcMillis::new(1_798_699_933_639);

pub(super) fn id() -> SrcId {
    SrcId::new(SOURCE).expect("TC source ID")
}
/// The package is not an Appendix J HTTP-file allowlist. Still apply
/// source exclusions to each actual HTTP address, including CDN targets.
/// Temporary download query strings never leave the capture compartment.
fn acquisition_endpoints() -> Vec<frr_src::Endpoint> {
    use frr_src::Endpoint;
    let mut paths = vec![
        Endpoint(format!(
            "https://open.canada.ca/data/api/3/action/package_show?id={PACKAGE}"
        )),
        Endpoint("https://open.canada.ca/en/open-government-licence-canada".into()),
    ];
    for (resource, file) in [
        (
            "6c6d0d30-4a78-4217-9f24-5846414345a8",
            "preamble_to_grade_crossings_list-_2023_bilingual_open_data.pdf",
        ),
        (
            "594a421b-e1d2-4cf2-b71c-ac7689338f25",
            "grade_crossing_inventory_data_dictionary.xls",
        ),
        (
            "a53fda5b-134f-449d-a639-9b896065fc21",
            "en-grade-crossing-inventory-2023-update.csv",
        ),
    ] {
        paths.push(Endpoint(format!(
            "https://open.canada.ca/data/dataset/{PACKAGE}/resource/{resource}/download/{file}"
        )));
        paths.push(Endpoint(format!(
            "https://opencanada.blob.core.windows.net/opengovprod/resources/{resource}/{file}"
        )));
    }
    paths
}

fn as_of() -> CivilDate {
    CivilDate::new(2022, 12, 5).expect("preamble p.1")
}
fn reviewed() -> CivilDate {
    CivilDate::new(2026, 12, 31).expect("TC capture day")
}

pub fn role_plan() -> RolePlan {
    RolePlan {
        method: MethodVersion(ContentHash::hash(SCOPE.as_bytes())),
        assignments: vec![RoleAssignment {
            source: id(),
            // No nominal observation year is inferred from the edition.
            slice: SliceSelector {
                states: vec![],
                years: vec![],
                groups: vec![],
            },
            regime: RegimeId(RELEASE.into()),
            role: Role::Calibrate,
        }],
        holdouts: vec![],
        baseline_rule: SourceBaselineRule::LowestErrorOnCommonCases,
    }
}

fn contract(extent: ContentHash) -> SchemaContract {
    let columns: Vec<_> = [
        (1, "identifier", None),
        (5, "access", None),
        (6, "jurisdiction", None),
        (7, "decimal", Some("subdivision_mile")),
        (8, "text", None),
        (19, "decimal", Some("estimated_movements_per_day")),
        (21, "integer", Some("estimated_max_mph")),
        (24, "integer", Some("tracks")),
    ]
    .into_iter()
    .map(|(i, ty, unit)| ColumnSpec {
        name: HEADER[i].into(),
        ty: ty.into(),
        unit: unit.map(str::to_owned),
        nullable: i != 1,
        null_tokens: if i == 1 {
            vec![]
        } else {
            vec!["".into(), "-".into()]
        },
    })
    .collect();
    SchemaContract {
        granularity: columns
            .iter()
            .map(|c| GranularityContract {
                field: c.name.clone(),
                support: "TC crossing point within one release".into(),
            })
            .collect(),
        keys: vec![KeySpec {
            fields: vec![HEADER[1].into()],
            unique_within: RELEASE.into(),
        }],
        columns,
        extent: ExpectedExtentRule::IdList(extent),
        ..SchemaContract::default()
    }
}

fn snapshot(raw: Vec<BlobRef>, at: UtcMillis, licence: LicenceEvidenceRef) -> Snapshot {
    let evidence = licence == LicenceEvidenceRef::IsEvidence;
    // This required interval is the state of the inventory frame (or the
    // witnessed terms), never an observation period for a movement count.
    let day = if evidence { reviewed() } else { as_of() };
    Snapshot::seal(AcquisitionManifest {
        source: id(),
        entry_version: 1,
        schema: schema(),
        retrieved_at: at,
        retrieval: Retrieval::Automated {
            client: "frr-archive/0.1".into(),
            http_status: Some(200),
        },
        raw,
        upstream: UpstreamMeta::Absent,
        published: None,
        data_period: DataPeriod { from: day, to: day },
        licence_evidence: licence,
        lane: LicenceLane::Open,
        acquisition: AcquisitionDisposition::CompleteUnpinned,
    })
}

/// Raw source custody. Deliberately neither printable nor serializable.
pub struct Capture {
    pub(super) inputs: [Vec<u8>; 5],
    pub(super) snapshot: Snapshot,
    pub(super) terms: Snapshot,
    pub(super) expected_ids: ContentHash,
    pub(super) expected_table: ContentHash,
}

impl Capture {
    /// Supply the English CSV, package, preamble, dictionary and terms in that
    /// order, with the completion instants from the verified HTTP receipts.
    /// Later acquisitions still require their own witness.
    pub fn bind(
        inputs: [Vec<u8>; 5],
        retrieved: UtcMillis,
        terms_at: UtcMillis,
    ) -> Result<Self, ParseRefusal> {
        if retrieved < FIRST || terms_at < TERMS_FIRST || terms_at > retrieved {
            return Err(refusal(None, "crossing retrieval chronology"));
        }
        for (body, expected) in inputs.iter().zip(INPUTS) {
            if ContentHash::hash(body) != expected.parse().expect("TC input digest") {
                return Err(refusal(
                    None,
                    "unrecognized crossing release or supporting document",
                ));
            }
        }
        Ok(Self::from_verified(
            inputs,
            retrieved,
            terms_at,
            EXTENT.parse().expect("TC extent"),
            TABLE.parse().expect("TC table"),
        ))
    }

    pub(super) fn from_verified(
        inputs: [Vec<u8>; 5],
        retrieved: UtcMillis,
        terms_at: UtcMillis,
        expected_ids: ContentHash,
        expected_table: ContentHash,
    ) -> Self {
        let raw: Vec<_> = inputs.iter().map(|b| BlobRef::for_bytes(b)).collect();
        let terms = snapshot(vec![raw[4]], terms_at, LicenceEvidenceRef::IsEvidence);
        let snapshot = snapshot(raw, retrieved, LicenceEvidenceRef::Captured(terms.id()));
        Self {
            inputs,
            snapshot,
            terms,
            expected_ids,
            expected_table,
        }
    }

    pub(super) fn parser(&self) -> InventoryParser {
        InventoryParser {
            snapshot: self.snapshot.clone(),
            version: ParserVersion(ContentHash::hash(b"frr.ingest.tc-gci/1")),
        }
    }

    pub(super) fn register(
        &self,
        reg: &mut Registry,
        ctx: &RegistrationContext,
        plan: &RolePlan,
    ) -> Result<(), ParseRefusal> {
        if plan != &role_plan()
            || frr_src::roles::validate(plan, &BTreeMap::new()).is_err()
            || reg
                .roles
                .plans
                .values()
                .any(|other| other.method == plan.method && other != plan)
        {
            return Err(refusal(None, "crossing calibration scope"));
        }
        let annual = Duration::from_secs(365 * 86_400);
        let entry =
            EntryDraft {
                id: id(),
                version: 1,
                was: vec!["S-TC-GCI".into()],
                title: "Grade Crossings Inventory".into(),
                publisher: "Transport Canada".into(),
                jurisdiction: SourceJurisdiction::Ca,
                layers: BTreeSet::from([Layer::Physical, Layer::Traffic]),
                objects: BTreeSet::from([RailObject::Crossings]),
                // Appendix A names the CKAN package. Appendix J supplies no
                // literal HTTP-file allowlist for it. Do not mint one here.
                endpoints: vec![],
                access: AccessMode::Ckan {
                    package: PACKAGE.into(),
                },
                cadence: Cadence::Annual,
                poll: PollPolicy {
                    every: annual,
                    change_probe: ChangeProbe::HttpValidators,
                    archive_before: None,
                },
                licence: Licence::OglCanada {
                    version: "2.0".into(),
                },
                licence_evidence: Some(self.terms.id()),
                internal_use: None,
                attribution: Some(AttributionText(TERMS.into())),
                refusals: vec![],
                schema: schema(),
                contract: contract(self.expected_ids),
                vintage: VintageSemantics {
                    reference_period: None,
                    as_of: Some("2022-12-05".into()),
                    revisions: RevisionPolicy::Versioned,
                    freshness: ChangeProbe::HttpValidators,
                },
                staleness_slo: annual,
                mirror: MirrorPolicy::Primary,
                // Access requires an active source. The five byte addresses
                // above freeze the edition independently of its source status.
                status: SourceStatus::Active,
                quirks: vec![Quirk{probe:"CKAN package_show".into(),observed:reviewed(),
                note:concat!(
                    "ca-ogl-lgo and unrestricted, isopen=false. No publication grant. ",
                    "2024-12-09 catalogue edit and unverified April 2026 label are not count dates."
                ).into()}],
                verification: Verification {
                    mark: VerificationMark::VS,
                    probes: vec![
                        ("2023 preamble p.1".into(), reviewed()),
                        (
                            "2022 dictionary Sheet1 C6,C10:C13,C24,C26,C29".into(),
                            reviewed(),
                        ),
                    ],
                },
            }
            .into_entry();
        let cause = || refusal(None, "crossing source registration");
        let mut acquisition = entry.clone();
        acquisition.endpoints = acquisition_endpoints();
        let computed = frr_src::compute(&acquisition, ctx).map_err(|why| match why {
            frr_src::RegisterError::Refused(record) => ParseRefusal {
                code: record.code,
                row: None,
                detail: "excluded crossing source".into(),
            },
            frr_src::RegisterError::Invalid(_) => cause(),
        })?;
        if computed != Admissibility::Admitted(LicenceLane::Open) {
            return Err(cause());
        }
        if let Some(prior) = reg.latest(&id()) {
            let mut same = entry;
            same.admissibility = computed;
            if prior != &same {
                return Err(cause());
            }
        } else {
            frr_src::register(reg, entry, ctx).map_err(|_| cause())?;
        }
        let actual = reg.latest(&id()).ok_or_else(cause)?;
        if actual.admissibility != computed || frr_src::validate(reg).is_err() {
            return Err(cause());
        }
        reg.roles.plans.insert(plan.id(), plan.clone());
        Ok(())
    }
}
