//! Registration and validation (§11.4 step 1): admissibility and lane are computed, never hand-set
//! (LIC-1); a deny-class match refuses registration with RC-210 and typed bases; every refused or
//! quarantined source carries at least one typed basis (PO-SRC-12); entries are append-only; a schema
//! minor bump only adds nullable columns; endpoints are Appendix J's text verbatim; roles are read from
//! the RolePlans, never stored on an entry.

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use frr_core::key::SnapshotId;
use frr_core::lane::{LicenceLane, PrivateScope, SrcId};
use frr_core::refusal::{RefusalBasis, RefusalCode};
use serde::Deserialize;

use crate::types::{
    AccessMode, Admissibility, AttributionText, Cadence, DecisionRef, DenyClass, Endpoint,
    EntryVersion, Layer, Licence, MirrorPolicy, PollPolicy, QuarantineReason, Quirk, RailObject,
    RefusalRecord, Registry, SchemaContract, SchemaVersion, SourceEntry, SourceJurisdiction,
    SourceStatus, Verification, VintageSemantics,
};

/// The one source-refusal code at registration (2xx evidence family).
pub const RC_EXCLUDED_SOURCE: u16 = 210;

/// The owner-default label a `ProjectPolicy` basis must carry.
pub const OWNER_DEFAULT_LABEL: &str = "OD-10";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ValidationError {
    /// An entry is filed under another source's id.
    IdMismatch { key: String, entry: String },
    /// Versions are not 1..=n in order, or a registration does not mint n+1.
    NotAppendOnly { id: String, detail: String },
    /// A retired source's id is used again.
    IdTombstoned { id: String },
    /// The stored admissibility or lane is not the computed one.
    AdmissibilityNotComputed {
        id: String,
        version: u32,
        stored: String,
        computed: String,
    },
    /// A quarantined or excluded entry has no refusal record.
    RefusalsMissing { id: String, version: u32 },
    /// A refusal record has no basis.
    EmptyBases { id: String, version: u32 },
    /// An admitted or model-only entry carries refusals.
    RefusalsOnAdmitted { id: String, version: u32 },
    /// An excluded entry carries no RC-210 record.
    ExcludedWithoutRc210 { id: String, version: u32 },
    /// A `ProjectPolicy` basis without the OD-10 owner-default label.
    PolicyBasisUnlabelled { id: String, version: u32 },
    /// An unchecked `Legal` basis with `unresolved_legal = false`.
    LegalSilentlyResolved { id: String, version: u32 },
    /// The schema version names another source.
    SchemaSourceMismatch { id: String, version: u32 },
    /// A minor bump did more than add nullable columns.
    SchemaNotAdditive {
        id: String,
        version: u32,
        detail: String,
    },
    /// The schema is ambiguous or its version does not follow its predecessor.
    SchemaVersionMisuse {
        id: String,
        version: u32,
        detail: String,
    },
    /// An endpoint differs from its Appendix J text, or the source has no App. J row.
    EndpointNotVerbatim {
        id: String,
        version: u32,
        endpoint: String,
    },
    /// A TOML draft is malformed or names a computed or role field.
    Draft { detail: String },
    /// A deny rule carries no basis.
    DenyRuleWithoutBasis { class: DenyClass },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ValidationError {}

/// One deny class (`registries/deny/<class>.toml`, content owned by BD-0026): what it matches and the
/// typed bases RC-210 carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DenyRule {
    pub class: DenyClass,
    /// Endpoint prefixes the class covers.
    pub endpoint_prefixes: Vec<String>,
    /// Provenance ids (`was`) the class covers.
    pub was: Vec<String>,
    pub bases: Vec<RefusalBasis>,
    pub unresolved_legal: bool,
    pub owner_default: Option<String>,
    pub legal_review: Option<DecisionRef>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DenyList {
    pub rules: Vec<DenyRule>,
}

impl DenyList {
    /// The first rule the entry matches by endpoint prefix or provenance id.
    pub fn matching(&self, e: &SourceEntry) -> Option<&DenyRule> {
        self.rules.iter().find(|r| {
            e.endpoints.iter().any(|ep| {
                r.endpoint_prefixes
                    .iter()
                    .any(|p| ep.0.starts_with(p.as_str()))
            }) || e.was.iter().any(|w| r.was.contains(w))
        })
    }
}

/// The policy facts a registration is decided against (acquisition and use policy, deny list, LIC-9,
/// OD-06's source-side filter) and who decides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistrationContext {
    pub deny: DenyList,
    /// The source carries a LIC-9 operating tag.
    pub lic9_operating_tag: bool,
    /// OD-06's source-side filter flags an exposure.
    pub od06_exposure: bool,
    pub decision: DecisionRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterError {
    /// RC-210: the source matches a deny class.
    Refused(Box<RefusalRecord>),
    Invalid(Vec<ValidationError>),
}

fn is_public(l: &Licence) -> bool {
    matches!(
        l,
        Licence::UsPublicDomain | Licence::OglCanada { .. } | Licence::StatCanOpen | Licence::CcBy4
    )
}

/// The admissibility the licence, its evidence and the internal-use decision give (before the deny
/// list, LIC-9 and OD-06 overlays).
pub fn licence_floor(e: &SourceEntry) -> Admissibility {
    use Admissibility::{Admitted, ModelOnly, Quarantined};
    match &e.licence {
        l if is_public(l) => match e.licence_evidence {
            Some(_) => Admitted(LicenceLane::Open),
            None => Quarantined(QuarantineReason::LicenceUnknown),
        },
        Licence::Odbl1 => match e.licence_evidence {
            Some(_) => Admitted(LicenceLane::ShareAlike),
            None => Quarantined(QuarantineReason::LicenceUnknown),
        },
        Licence::PartnerDua(_) => Admitted(LicenceLane::Private),
        Licence::NoExplicitLicence => match (&e.licence_evidence, &e.internal_use) {
            (Some(_), Some(_)) => Admitted(LicenceLane::Private),
            _ => Quarantined(QuarantineReason::TermsUnchecked),
        },
        Licence::ModelOnly => ModelOnly,
        _ => Quarantined(QuarantineReason::LicenceUnknown),
    }
}

/// The private custody scope of an entry admitted to the Private lane.
pub fn private_scope(e: &SourceEntry) -> Option<PrivateScope> {
    match (&e.licence, e.admissibility) {
        (Licence::PartnerDua(d), Admissibility::Admitted(LicenceLane::Private)) => {
            Some(PrivateScope::Partner(d.partner))
        }
        (Licence::NoExplicitLicence, Admissibility::Admitted(LicenceLane::Private)) => {
            Some(PrivateScope::Internal(e.id.clone()))
        }
        _ => None,
    }
}

/// The computed admissibility, or the RC-210 refusal for a deny-class match.
pub fn compute(e: &SourceEntry, ctx: &RegistrationContext) -> Result<Admissibility, RegisterError> {
    if let Some(rule) = ctx.deny.matching(e) {
        if rule.bases.is_empty() {
            return Err(RegisterError::Invalid(vec![
                ValidationError::DenyRuleWithoutBasis { class: rule.class },
            ]));
        }
        let code = RefusalCode::from_registered(RC_EXCLUDED_SOURCE).expect("RC-210 is registered");
        return Err(RegisterError::Refused(Box::new(RefusalRecord {
            code,
            bases: rule.bases.clone(),
            decision: ctx.decision.clone(),
            repair: None,
            unresolved_legal: rule.unresolved_legal,
            owner_default: rule.owner_default.clone(),
            legal_review: rule.legal_review.clone(),
        })));
    }
    Ok(if ctx.lic9_operating_tag {
        Admissibility::Quarantined(QuarantineReason::Lic9OperatingTag)
    } else if ctx.od06_exposure {
        Admissibility::Quarantined(QuarantineReason::Od06Exposure)
    } else {
        licence_floor(e)
    })
}

/// Register `entry` as its source's next version: compute its admissibility (overwriting whatever it
/// carries), check it against its predecessor and the registry's rules, and append it.
pub fn register(
    reg: &mut Registry,
    mut entry: SourceEntry,
    ctx: &RegistrationContext,
) -> Result<EntryVersion, RegisterError> {
    let mut errs = Vec::new();
    let prev = reg.latest(&entry.id).cloned();
    match &prev {
        Some(p) if p.status == SourceStatus::Retired => errs.push(ValidationError::IdTombstoned {
            id: entry.id.as_str().into(),
        }),
        Some(p) if p.version.checked_add(1) != Some(entry.version) => {
            errs.push(ValidationError::NotAppendOnly {
                id: entry.id.as_str().into(),
                detail: format!(
                    "version {} after {} (an edit mints n+1)",
                    entry.version, p.version
                ),
            })
        }
        None if entry.version != 1 => errs.push(ValidationError::NotAppendOnly {
            id: entry.id.as_str().into(),
            detail: format!("a new source starts at version 1, not {}", entry.version),
        }),
        _ => {}
    }
    if !errs.is_empty() {
        return Err(RegisterError::Invalid(errs));
    }
    let computed = compute(&entry, ctx)?;
    if cfg!(feature = "mut-reg-stored-lane") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-reg-stored-lane (registration kept the entry's own admissibility)"
        );
    } else {
        entry.admissibility = computed;
    }
    let mut errs = entry_rules(&entry, prev.as_ref(), reg);
    if !errs.is_empty() {
        // Use the same order as replay when one edit breaks several rules.
        errs.sort();
        errs.dedup();
        return Err(RegisterError::Invalid(errs));
    }
    let id = entry.id.clone();
    let version = entry.version;
    reg.entries.entry(id.clone()).or_default().push(entry);
    Ok(EntryVersion { id, version })
}

/// Every registry rule over every stored version.
pub fn validate(reg: &Registry) -> Result<(), Vec<ValidationError>> {
    let mut errs = Vec::new();
    for (key, versions) in &reg.entries {
        let mut prev: Option<&SourceEntry> = None;
        for (i, e) in versions.iter().enumerate() {
            if &e.id != key {
                errs.push(ValidationError::IdMismatch {
                    key: key.as_str().into(),
                    entry: e.id.as_str().into(),
                });
            }
            let want = u32::try_from(i + 1).unwrap_or(u32::MAX);
            if e.version != want {
                errs.push(ValidationError::NotAppendOnly {
                    id: key.as_str().into(),
                    detail: format!("position {} holds version {}", i + 1, e.version),
                });
            }
            if prev.is_some_and(|p| p.status == SourceStatus::Retired) {
                errs.push(ValidationError::IdTombstoned {
                    id: key.as_str().into(),
                });
            }
            errs.extend(entry_rules(e, prev, reg));
            prev = Some(e);
        }
    }
    errs.sort();
    errs.dedup();
    if errs.is_empty() { Ok(()) } else { Err(errs) }
}

fn adm_wire(a: Admissibility) -> String {
    format!("{a:?}")
}

/// The rules one entry must satisfy (given its predecessor and the registry's App. J table).
fn entry_rules(
    e: &SourceEntry,
    prev: Option<&SourceEntry>,
    reg: &Registry,
) -> Vec<ValidationError> {
    let (id, version) = (e.id.as_str().to_owned(), e.version);
    let mut out = Vec::new();

    // LIC-1: the stored admissibility is the computed one.
    let floor = licence_floor(e);
    let computed_ok = match e.admissibility {
        Admissibility::Admitted(_) | Admissibility::ModelOnly => e.admissibility == floor,
        Admissibility::Quarantined(
            QuarantineReason::LicenceUnknown | QuarantineReason::TermsUnchecked,
        ) => e.admissibility == floor,
        // Policy overlays (LIC-9, OD-06, drift) and deny classes are decided from inputs outside the
        // entry; their refusal records carry the basis.
        Admissibility::Quarantined(_) | Admissibility::Excluded(_) => true,
    };
    if !computed_ok {
        out.push(ValidationError::AdmissibilityNotComputed {
            id: id.clone(),
            version,
            stored: adm_wire(e.admissibility),
            computed: adm_wire(floor),
        });
    }

    // PO-SRC-12: typed, non-empty bases for every refused or quarantined source.
    match e.admissibility {
        Admissibility::Quarantined(_) | Admissibility::Excluded(_) => {
            if e.refusals.is_empty() {
                out.push(ValidationError::RefusalsMissing {
                    id: id.clone(),
                    version,
                });
            }
            let skip = matches!(e.admissibility, Admissibility::Quarantined(_))
                && cfg!(feature = "mut-reg-empty-basis-ok");
            if skip {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-reg-empty-basis-ok (bases check skipped for a quarantined entry)"
                );
            } else if e.refusals.iter().any(|r| r.bases.is_empty()) {
                out.push(ValidationError::EmptyBases {
                    id: id.clone(),
                    version,
                });
            }
        }
        Admissibility::Admitted(_) | Admissibility::ModelOnly => {
            if !e.refusals.is_empty() {
                out.push(ValidationError::RefusalsOnAdmitted {
                    id: id.clone(),
                    version,
                });
            }
        }
    }
    if matches!(e.admissibility, Admissibility::Excluded(_))
        && !e
            .refusals
            .iter()
            .any(|r| r.code.raw() == RC_EXCLUDED_SOURCE)
    {
        out.push(ValidationError::ExcludedWithoutRc210 {
            id: id.clone(),
            version,
        });
    }
    for r in &e.refusals {
        let policy = r
            .bases
            .iter()
            .any(|b| matches!(b, RefusalBasis::ProjectPolicy { .. }));
        if policy
            && !r
                .owner_default
                .as_deref()
                .is_some_and(|l| l.starts_with(OWNER_DEFAULT_LABEL))
        {
            out.push(ValidationError::PolicyBasisUnlabelled {
                id: id.clone(),
                version,
            });
        }
        let legal = r
            .bases
            .iter()
            .any(|b| matches!(b, RefusalBasis::Legal { .. }));
        if legal && r.legal_review.is_none() && !r.unresolved_legal {
            out.push(ValidationError::LegalSilentlyResolved {
                id: id.clone(),
                version,
            });
        }
    }

    // Schema: the version names this source; a contract change needs a bump; a minor bump only adds
    // nullable columns.
    if e.schema.source != e.id {
        out.push(ValidationError::SchemaSourceMismatch {
            id: id.clone(),
            version,
        });
    }
    // Every version needs an unambiguous name lookup. Otherwise a duplicate
    // can keep the old type in the first occurrence and retype it in the last.
    let misuse = |detail: &str| ValidationError::SchemaVersionMisuse {
        id: id.clone(),
        version,
        detail: detail.into(),
    };
    let mut columns = BTreeMap::new();
    for column in &e.contract.columns {
        if columns.insert(column.name.as_str(), column).is_some() {
            out.push(misuse(&format!("duplicate column `{}`", column.name)));
        }
    }
    if let Some(p) = prev {
        let (a, b) = (
            (p.schema.major, p.schema.minor),
            (e.schema.major, e.schema.minor),
        );
        if b < a {
            out.push(misuse("schema version went backwards"));
        } else if b == a && e.contract != p.contract {
            out.push(misuse("contract changed without a schema bump"));
        } else if b.0 == a.0 && b.1 > a.1 {
            if b.1 != a.1 + 1 {
                out.push(misuse("minor version skipped"));
            }
            if let Some(detail) = not_additive(&p.contract, &e.contract, columns) {
                out.push(ValidationError::SchemaNotAdditive {
                    id: id.clone(),
                    version,
                    detail,
                });
            }
        }
    }

    // Endpoints: Appendix J's text, verbatim.
    let appj = reg.appendix_j.get(&e.id);
    for ep in &e.endpoints {
        if !appj.is_some_and(|rows| rows.contains(ep)) {
            out.push(ValidationError::EndpointNotVerbatim {
                id: id.clone(),
                version,
                endpoint: ep.0.clone(),
            });
        }
    }
    out
}

/// Minor versions preserve the interpretation of existing rows, including
/// their keys, population, units, discriminators and completeness checks.
fn not_additive(
    old: &SchemaContract,
    new: &SchemaContract,
    mut columns: BTreeMap<&str, &crate::types::ColumnSpec>,
) -> Option<String> {
    for (field, changed) in [
        ("keys", old.keys != new.keys),
        ("granularity", old.granularity != new.granularity),
        (
            "unit invariants",
            old.unit_invariants != new.unit_invariants,
        ),
        ("row kinds", old.row_kinds != new.row_kinds),
        ("extent", old.extent != new.extent),
    ] {
        if changed {
            return Some(format!("{field} changed in minor schema version"));
        }
    }
    for c in &old.columns {
        match columns.remove(c.name.as_str()) {
            None => return Some(format!("column `{}` removed or renamed", c.name)),
            Some(n) if n != c => return Some(format!("column `{}` retyped", c.name)),
            Some(_) => {}
        }
    }
    columns
        .into_values()
        .find(|n| !n.nullable)
        .map(|n| format!("added column `{}` is not nullable", n.name))
}

// ---------- TOML drafts (`registries/sources/<SRC-ID>.toml`) ----------

/// One entry version as written in a source file. It has no `admissibility`, `lane` or `role` field:
/// those are computed or read from the RolePlans, and a draft naming one is refused.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryDraft {
    pub id: SrcId,
    pub version: u32,
    #[serde(default)]
    pub was: Vec<String>,
    pub title: String,
    pub publisher: String,
    pub jurisdiction: SourceJurisdiction,
    pub layers: std::collections::BTreeSet<Layer>,
    pub objects: std::collections::BTreeSet<RailObject>,
    pub endpoints: Vec<Endpoint>,
    pub access: AccessMode,
    pub cadence: Cadence,
    pub poll: PollPolicy,
    pub licence: Licence,
    pub licence_evidence: Option<SnapshotId>,
    pub internal_use: Option<DecisionRef>,
    pub attribution: Option<AttributionText>,
    #[serde(default)]
    pub refusals: Vec<RefusalRecord>,
    pub schema: SchemaVersion,
    pub contract: SchemaContract,
    pub vintage: VintageSemantics,
    pub staleness_slo: Duration,
    pub mirror: MirrorPolicy,
    pub status: SourceStatus,
    #[serde(default)]
    pub quirks: Vec<Quirk>,
    pub verification: Verification,
}

impl EntryDraft {
    /// The entry this draft describes, with admissibility not yet computed (registration computes it).
    pub fn into_entry(self) -> SourceEntry {
        SourceEntry {
            id: self.id,
            version: self.version,
            was: self.was,
            title: self.title,
            publisher: self.publisher,
            jurisdiction: self.jurisdiction,
            layers: self.layers,
            objects: self.objects,
            endpoints: self.endpoints,
            access: self.access,
            cadence: self.cadence,
            poll: self.poll,
            licence: self.licence,
            licence_evidence: self.licence_evidence,
            internal_use: self.internal_use,
            attribution: self.attribution,
            admissibility: Admissibility::Quarantined(QuarantineReason::LicenceUnknown),
            refusals: self.refusals,
            schema: self.schema,
            contract: self.contract,
            vintage: self.vintage,
            staleness_slo: self.staleness_slo,
            mirror: self.mirror,
            status: self.status,
            quirks: self.quirks,
            verification: self.verification,
        }
    }
}

/// Parse a source file: one `[[version]]` table per entry version.
pub fn parse_source_file(text: &str) -> Result<Vec<EntryDraft>, ValidationError> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct File {
        version: Vec<EntryDraft>,
    }
    toml::from_str::<File>(text)
        .map(|f| f.version)
        .map_err(|e| ValidationError::Draft {
            detail: e.to_string(),
        })
}
