//! BD-0016 (`frr-877.5`): frozen quantity, money, FX, coordinate, calendar,
//! elapsed-time and metamorphic core-substrate fixtures across reference ISAs.
//!
//! Test names are `core_fixtures::case_01` … `core_fixtures::case_17`, backed by
//! independently computed §39.10 capture records in `fixtures/core_fixtures/cases_v1.toml`
//! (never generated from `frr` or `frr-core` output).
//!
//! When `FRR_CORE_FIXTURES_REPORT_DIR` is set (by `e2e/m0_core_fixtures.sh`),
//! each case writes `<dir>/<case_id>.json` with its verified fixture digest,
//! outcome digest, law versions, refusal codes and pass/fail status before any
//! assertion panic propagates, so `frr-harness e2e artifact-step` records genuine
//! predicate verdicts (exit 2) rather than missing-output faults.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};

use frr_core::crs::{
    AdmissionCheckError, CoordinateEpoch, CrsFault, DirectGeoError, ElevationSample,
    ForwardControlPoint, GeoPoint, GradeOutcome, GradeUnresolvedReason, Height, HeightReference,
    HorizontalFrame, HorizontalTransformReceipt, LinearUnit, ProjectedAxisOrder, ProjectedCrsSpec,
    ProjectedSourcePoint, RawZOrdinate, RealizationId, SourceCrsDeclaration, SourceCrsKind,
    SupportRef, TransformAdmission, TransformId, TransformRegistry, VerticalDatumId,
    VerticalEvidence, admit_height_from_z, derive_grade, verify_transform_admission,
};
use frr_core::ids::{ClaimRef, EvidenceCutId};
use frr_core::money::{
    CrossRate, CrossRateLeg, Currency, ExactMonetaryArithmetic, FxLegDirection, FxRate, FxRateKind,
    FxRateRecord, FxSelectionRequest, FxSelectionWitness, MonetaryArithmetic, Money, MoneyFault,
    select_rate,
};
use frr_core::quantity::{
    ConversionLawId, Determinism, ExactSpeed, Gross, Kg, KgMm, MassDistance, MeasureUnitId, Mm,
    Payload, QuantityFault, Rational, ReportScale, ReportUnit, Rounding, SpeedUnit,
};
use frr_core::refusal::{IntoNativeRefusal, NativeRefusalMapping, RcFamily, RefusalCode, row};
use frr_core::time::{
    CalendarArithmetic, CalendarAssignment, CalendarAssignments, CalendarFault, CivilDate,
    CivilInstant, ConversionPolicy, LocalDateTime, LocalResolution, LocalTime, LocalTimeEvidence,
    OperatingCalendar, PinnedZoneRules, TimeScale, UtcMillis, ZoneRules, ZoneRulesId,
    ZoneTransition,
};
use frr_core::{ContentHash, Digest};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureFile {
    meta: FixtureMeta,
    case: Vec<CaseFixture>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureMeta {
    schema_version: u32,
    bead: String,
    case_count: usize,
    fixture_set_digest: String,
    zone_rules_revision_digest: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseFixture {
    id: String,
    family: String,
    po: String,
    oracle: String,
    version: String,
    platform: String,
    command: String,
    captured_by: String,
    date: String,
    licence: String,
    candidate_independence: String,
    inputs_digest: String,
    outputs_digest: String,
    fixture_digest: String,
    mutants: Vec<String>,
    expected_refusal_codes: Vec<String>,
    conversion_law_ids: Vec<u32>,
    zone_rule_digest: String,
    frame_ids: Vec<String>,
    transform_ids: Vec<u32>,
    inputs_canonical: String,
    expected_canonical: String,
}

#[derive(Debug, Serialize)]
struct CaseReport {
    case_id: String,
    family: String,
    po: String,
    passed: bool,
    fixture_set_digest: String,
    fixture_digest: String,
    inputs_digest: String,
    expected_outcome_digest: String,
    outcome_digest: String,
    refusal_codes: Vec<String>,
    law_versions: LawVersionsReport,
    mutants: Vec<String>,
    capture_record: CaptureRecordReport,
    host_isa: String,
    failure: Option<String>,
}

#[derive(Debug, Serialize)]
struct LawVersionsReport {
    conversion_law_ids: Vec<u32>,
    zone_rule_digest: String,
    frame_ids: Vec<String>,
    transform_ids: Vec<u32>,
}

#[derive(Debug, Serialize)]
struct CaptureRecordReport {
    oracle: String,
    version: String,
    platform: String,
    captured_by: String,
    date: String,
    licence: String,
    candidate_independence: String,
}

struct CaseOutcome {
    actual_canonical: String,
    observed_refusal_codes: Vec<String>,
}

fn fixture_file_path() -> PathBuf {
    if let Ok(explicit) = std::env::var("FRR_CORE_FIXTURES_FILE")
        && !explicit.trim().is_empty()
    {
        return PathBuf::from(explicit);
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("fixtures/core_fixtures/cases_v1.toml")
}

fn load_and_verify_fixtures() -> FixtureFile {
    let path = fixture_file_path();
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read core fixtures `{}`: {e}", path.display()));
    let file: FixtureFile = toml::from_str(&raw)
        .unwrap_or_else(|e| panic!("failed to parse core fixtures `{}`: {e}", path.display()));
    assert_eq!(file.meta.schema_version, 1, "expected schema_version == 1");
    assert_eq!(file.meta.bead, "BD-0016", "expected bead == BD-0016");
    assert_eq!(file.meta.case_count, 17, "expected case_count == 17");
    assert_eq!(file.case.len(), 17, "expected 17 fixture cases");

    let mut set_lines = String::new();
    let mut seen_ids = BTreeSet::new();
    for c in &file.case {
        assert!(
            seen_ids.insert(c.id.as_str()),
            "duplicate case id `{}` in {}",
            c.id,
            path.display()
        );
        set_lines.push_str(&format!("{}={}\n", c.id, c.fixture_digest));
    }
    let recomputed_set = ContentHash::hash(set_lines.as_bytes()).to_string();
    assert_eq!(
        recomputed_set,
        file.meta.fixture_set_digest,
        "fixture_set_digest mismatch in {}",
        path.display()
    );
    assert_eq!(
        file.meta.zone_rules_revision_digest,
        ContentHash::hash(b"synthetic/BD-0013.2/2026-known-answers/v1").to_string(),
        "zone_rules_revision_digest mismatch in {}",
        path.display()
    );
    file
}

fn verify_capture_record(spec: &CaseFixture) {
    assert!(
        !spec.oracle.trim().is_empty(),
        "{}: capture record missing oracle",
        spec.id
    );
    let oracle_lc = spec.oracle.to_ascii_lowercase();
    assert!(
        !oracle_lc.contains("frr-core") && !oracle_lc.contains("frr_core"),
        "{}: §39.10 violation — oracle must be independent of candidate path: {}",
        spec.id,
        spec.oracle
    );
    assert!(
        !spec.version.trim().is_empty()
            && !spec.platform.trim().is_empty()
            && !spec.command.trim().is_empty()
            && !spec.captured_by.trim().is_empty()
            && !spec.date.trim().is_empty()
            && !spec.licence.trim().is_empty()
            && !spec.candidate_independence.trim().is_empty(),
        "{}: §39.10 capture record must populate all provenance fields",
        spec.id
    );
    let actual_in = ContentHash::hash(spec.inputs_canonical.as_bytes()).to_string();
    assert_eq!(
        actual_in, spec.inputs_digest,
        "{}: inputs_digest mismatch against inputs_canonical",
        spec.id
    );
    let actual_out = ContentHash::hash(spec.expected_canonical.as_bytes()).to_string();
    assert_eq!(
        actual_out, spec.outputs_digest,
        "{}: outputs_digest mismatch against expected_canonical",
        spec.id
    );
    let composite = format!(
        "{}\n{}\n{}\n",
        spec.id, spec.inputs_digest, spec.outputs_digest
    );
    let actual_fix = ContentHash::hash(composite.as_bytes()).to_string();
    assert_eq!(
        actual_fix, spec.fixture_digest,
        "{}: fixture_digest mismatch",
        spec.id
    );
}

fn write_case_report(report: &CaseReport) {
    let Ok(dir) = std::env::var("FRR_CORE_FIXTURES_REPORT_DIR") else {
        return;
    };
    if dir.trim().is_empty() {
        return;
    }
    let dir_path = PathBuf::from(dir);
    fs::create_dir_all(&dir_path)
        .unwrap_or_else(|e| panic!("failed to create report dir `{}`: {e}", dir_path.display()));
    let path = dir_path.join(format!("{}.json", report.case_id));
    let body = serde_json::to_string_pretty(report).expect("serialize CaseReport");
    fs::write(&path, format!("{body}\n"))
        .unwrap_or_else(|e| panic!("failed to write report `{}`: {e}", path.display()));
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "panic without string payload".to_owned()
    }
}

fn run_fixture_case<F>(case_id: &str, f: F)
where
    F: FnOnce(&CaseFixture) -> CaseOutcome,
{
    let fixtures = load_and_verify_fixtures();
    let spec = fixtures
        .case
        .iter()
        .find(|c| c.id == case_id)
        .unwrap_or_else(|| panic!("missing case `{case_id}` in cases_v1.toml"));
    verify_capture_record(spec);

    let host_isa = format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS);
    let build_report = |passed: bool,
                        outcome_digest: String,
                        refusal_codes: Vec<String>,
                        failure: Option<String>| CaseReport {
        case_id: spec.id.clone(),
        family: spec.family.clone(),
        po: spec.po.clone(),
        passed,
        fixture_set_digest: fixtures.meta.fixture_set_digest.clone(),
        fixture_digest: spec.fixture_digest.clone(),
        inputs_digest: spec.inputs_digest.clone(),
        expected_outcome_digest: spec.outputs_digest.clone(),
        outcome_digest,
        refusal_codes,
        law_versions: LawVersionsReport {
            conversion_law_ids: spec.conversion_law_ids.clone(),
            zone_rule_digest: spec.zone_rule_digest.clone(),
            frame_ids: spec.frame_ids.clone(),
            transform_ids: spec.transform_ids.clone(),
        },
        mutants: spec.mutants.clone(),
        capture_record: CaptureRecordReport {
            oracle: spec.oracle.clone(),
            version: spec.version.clone(),
            platform: spec.platform.clone(),
            captured_by: spec.captured_by.clone(),
            date: spec.date.clone(),
            licence: spec.licence.clone(),
            candidate_independence: spec.candidate_independence.clone(),
        },
        host_isa: host_isa.clone(),
        failure,
    };

    match catch_unwind(AssertUnwindSafe(|| f(spec))) {
        Ok(outcome) => {
            let outcome_digest = ContentHash::hash(outcome.actual_canonical.as_bytes()).to_string();
            let canonical_ok = outcome.actual_canonical == spec.expected_canonical;
            let digest_ok = outcome_digest == spec.outputs_digest;
            let refusals_ok = outcome.observed_refusal_codes == spec.expected_refusal_codes;
            let passed = canonical_ok && digest_ok && refusals_ok;
            let failure = if passed {
                None
            } else {
                Some(format!(
                    "canonical_ok={canonical_ok} digest_ok={digest_ok} refusals_ok={refusals_ok}; expected_digest={} actual_digest={outcome_digest}",
                    spec.outputs_digest
                ))
            };
            write_case_report(&build_report(
                passed,
                outcome_digest.clone(),
                outcome.observed_refusal_codes.clone(),
                failure,
            ));
            assert_eq!(
                outcome.actual_canonical, spec.expected_canonical,
                "{case_id}: actual canonical output differs from §39.10 pinned oracle"
            );
            assert_eq!(
                outcome_digest, spec.outputs_digest,
                "{case_id}: outcome digest mismatch"
            );
            assert_eq!(
                outcome.observed_refusal_codes, spec.expected_refusal_codes,
                "{case_id}: observed refusal codes mismatch"
            );
            eprintln!(
                "core_fixtures::{case_id} ({}, {}): PASS fixture={} outcome={outcome_digest} isa={host_isa}",
                spec.family, spec.po, spec.fixture_digest
            );
        }
        Err(payload) => {
            let msg = panic_message(payload.as_ref());
            write_case_report(&build_report(
                false,
                "panic-before-digest".to_owned(),
                Vec::new(),
                Some(msg),
            ));
            resume_unwind(payload);
        }
    }
}

fn fmt_rat(r: Rational) -> String {
    let c = r.canonical();
    format!("{}/{}", c.num, c.den.get())
}

fn fmt_whole_or_rat(r: Rational) -> String {
    let c = r.canonical();
    if c.den.get() == 1 {
        c.num.to_string()
    } else {
        format!("{}/{}", c.num, c.den.get())
    }
}

fn q(num: i128, den: u128) -> Rational {
    Rational::new(num, den).expect("nonzero denominator")
}

fn law7() -> ConversionLawId {
    ConversionLawId::from_registered(7)
}

fn digest_byte(b: u8) -> Digest {
    Digest::from_bytes([b; 32])
}

fn civil(year: i32, month: u8, day: u8) -> CivilDate {
    CivilDate::new(year, month, day).expect("valid civil date")
}

fn local_time(hour: u8, minute: u8) -> LocalTime {
    LocalTime::new(hour, minute, 0, 0).expect("valid local time")
}

fn local_dt(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> LocalDateTime {
    LocalDateTime::new(civil(year, month, day), local_time(hour, minute))
}

fn utc_instant(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> UtcMillis {
    UtcMillis::new(
        civil(year, month, day)
            .start_of_day()
            .expect("start_of_day")
            .get()
            + local_time(hour, minute).millis_since_midnight(),
    )
}

fn fx_cut(day: u8) -> UtcMillis {
    UtcMillis::new(
        civil(2026, 11, day)
            .start_of_day()
            .expect("start_of_day")
            .get()
            + 18 * 3_600_000,
    )
}

fn fx_witness(day: u8, field: &str) -> FxSelectionWitness {
    FxSelectionWitness {
        purpose: digest_byte(3),
        principal_cut: EvidenceCutId::from_digest(digest_byte(6)),
        source_series: "fixture-series".into(),
        source_field: field.into(),
        source_release: digest_byte(4),
        admission: digest_byte(5),
        observation_date: civil(2026, 11, day),
        applies_from: civil(2026, 11, day),
        applies_until: civil(2026, 11, day).checked_add_days(1).expect("next day"),
        published_at: UtcMillis::new(fx_cut(day).get() - 2_000),
        available_at: UtcMillis::new(fx_cut(day).get() - 1_000),
        information_cut: fx_cut(day),
        source_scale: 2,
        target_scale: 2,
    }
}

fn fx_record(
    from: Currency,
    to: Currency,
    num: u128,
    den: u128,
    witness: FxSelectionWitness,
) -> FxRateRecord {
    let rate = FxRate::new(
        from,
        to,
        num,
        den,
        witness.observation_date,
        FxRateKind::DailyReference,
        ClaimRef::from_digest(digest_byte(1)),
        law7(),
        witness.digest(),
    )
    .expect("valid FxRate");
    FxRateRecord::new(rate, witness).expect("valid FxRateRecord")
}

/// Offline test-only EPSG:6372 (Mexico ITRF2008 / LCC 2SP, GRS 1980) fixture
/// registry exercising `frr_core::crs::ProjectedCrsSpec` and `TransformRegistry`.
struct Epsg6372FixtureRegistry {
    specs: BTreeMap<Digest, ProjectedCrsSpec>,
    raw_ordinates: BTreeMap<(Digest, String), (Rational, Rational)>,
}

impl Epsg6372FixtureRegistry {
    fn new() -> Self {
        Self {
            specs: BTreeMap::new(),
            raw_ordinates: BTreeMap::new(),
        }
    }

    fn register_spec(&mut self, spec: ProjectedCrsSpec) {
        self.specs.insert(spec.crs_definition(), spec);
    }

    fn stage_raw(&mut self, raw_object: Digest, locator: &str, first: Rational, second: Rational) {
        self.raw_ordinates
            .insert((raw_object, locator.to_owned()), (first, second));
    }

    fn inverse_epsg_6372(easting_m: f64, northing_m: f64) -> (i32, i32) {
        let a = 6_378_137.0_f64;
        let f = 1.0 / 298.257_222_101_f64;
        let e2 = 2.0 * f - f * f;
        let e = e2.sqrt();
        let phi0 = 12.0_f64.to_radians();
        let lam0 = (-102.0_f64).to_radians();
        let phi1 = 17.5_f64.to_radians();
        let phi2 = 29.5_f64.to_radians();
        let fe = 2_500_000.0_f64;
        let fn_val = 0.0_f64;

        let m_fn = |phi: f64| phi.cos() / (1.0 - e2 * phi.sin().powi(2)).sqrt();
        let t_fn = |phi: f64| {
            let s = e * phi.sin();
            (std::f64::consts::FRAC_PI_4 - phi / 2.0).tan() / ((1.0 - s) / (1.0 + s)).powf(e / 2.0)
        };

        let m1 = m_fn(phi1);
        let m2 = m_fn(phi2);
        let t0 = t_fn(phi0);
        let t1 = t_fn(phi1);
        let t2 = t_fn(phi2);

        let n = (m1.ln() - m2.ln()) / (t1.ln() - t2.ln());
        let big_f = m1 / (n * t1.powf(n));
        let r0 = a * big_f * t0.powf(n);

        let de = easting_m - fe;
        let dn = r0 - (northing_m - fn_val);
        let r_p = de.hypot(dn).copysign(n);
        let t_p = (r_p / (a * big_f)).powf(1.0 / n);
        let theta_p = de.atan2(dn);
        let lam = theta_p / n + lam0;

        let mut phi = std::f64::consts::FRAC_PI_2 - 2.0 * t_p.atan();
        for _ in 0..15 {
            let s = e * phi.sin();
            phi = std::f64::consts::FRAC_PI_2
                - 2.0 * (t_p * ((1.0 - s) / (1.0 + s)).powf(e / 2.0)).atan();
        }

        let lon_e7 = (lam.to_degrees() * 1e7).round() as i32;
        let lat_e7 = (phi.to_degrees() * 1e7).round() as i32;
        (lon_e7, lat_e7)
    }
}

impl TransformRegistry for Epsg6372FixtureRegistry {
    fn transform_projected(
        &self,
        point: &ProjectedSourcePoint,
        admission: &TransformAdmission,
    ) -> Result<HorizontalTransformReceipt, CrsFault> {
        let Some(spec) = self.specs.get(&point.crs_definition()) else {
            return Err(CrsFault::UnknownProjection);
        };
        spec.check_staged(point)?;
        let Some(&(first, second)) = self
            .raw_ordinates
            .get(&(point.raw_object(), point.ordinate_locator().to_owned()))
        else {
            return Err(CrsFault::UnknownProjection);
        };
        let en = spec
            .decode_to_east_north_metres(first, second)
            .map_err(|_| CrsFault::UnknownProjection)?;
        let east_m = (en.easting_m().num as f64) / (en.easting_m().den.get() as f64);
        let north_m = (en.northing_m().num as f64) / (en.northing_m().den.get() as f64);
        let (lon_e7, lat_e7) = Self::inverse_epsg_6372(east_m, north_m);
        let normalized = GeoPoint::new(
            lon_e7,
            lat_e7,
            spec.target_frame(),
            spec.realization(),
            point.coordinate_epoch(),
        )
        .map_err(|_| CrsFault::UnknownProjection)?;
        Ok(HorizontalTransformReceipt::new(
            point.crs_definition(),
            admission.horizontal(),
            normalized,
        ))
    }
}

fn epsg_6372_spec() -> ProjectedCrsSpec {
    let crs_def = Digest::hash(b"SRC-MX-001:Mexico_ITRF2008_LCC:metres:NE");
    ProjectedCrsSpec::new(
        crs_def,
        HorizontalFrame::Itrf2008,
        Some(RealizationId::from_registered(6372)),
        true,
        ProjectedAxisOrder::NorthEast,
        LinearUnit::Metre,
    )
    .with_authority_note("EPSG:6372 Mexico ITRF2008 / LCC (metres, NorthEast)")
}

fn calendar_fixture_rules() -> PinnedZoneRules {
    let make_dst = |name: &str, initial: i32, spring_hour: u8, fall_hour: u8| {
        ZoneRules::new(
            ZoneRulesId::new(name).expect("valid zone id"),
            utc_instant(2025, 12, 1, 0, 0),
            utc_instant(2027, 2, 1, 0, 0),
            initial,
            vec![
                ZoneTransition {
                    at: utc_instant(2026, 3, 8, spring_hour, 0),
                    seconds_east: initial + 3600,
                },
                ZoneTransition {
                    at: utc_instant(2026, 11, 1, fall_hour, 0),
                    seconds_east: initial,
                },
            ],
        )
        .expect("valid zone rules")
    };
    PinnedZoneRules::new(
        Digest::hash(b"synthetic/BD-0013.2/2026-known-answers/v1"),
        vec![
            make_dst("America/New_York", -18_000, 7, 6),
            make_dst("America/Chicago", -21_600, 8, 7),
            make_dst("America/Matamoros", -21_600, 8, 7),
            ZoneRules::new(
                ZoneRulesId::new("America/Monterrey").expect("valid zone id"),
                utc_instant(2025, 12, 1, 0, 0),
                utc_instant(2027, 2, 1, 0, 0),
                -21_600,
                vec![],
            )
            .expect("valid Monterrey rules"),
        ],
    )
    .expect("valid PinnedZoneRules")
}

mod core_fixtures {
    use super::*;

    /// BD-0016 case 1 (PO-DET-1): 3-leg split vs whole movement and regrouping
    /// by yard, carrier, and day preserve exact KgMm, short-ton-miles, and tonne-km.
    /// Also kills `mut-leg-rounding` (first failing step for `E2E_PLANT=leg_rounding`)
    /// and `mut-qty-unit-substitution`.
    #[test]
    fn case_01() {
        run_fixture_case("case_01", |_| {
            let mass = Kg::new(1_000);
            let legs = [Mm::new(1_000_000), Mm::new(2_000_000), Mm::new(3_000_000)];
            let mut three_leg_total = KgMm::ZERO;
            let mut per_leg_stm = Rational::ZERO;
            let mut per_leg_tkm = Rational::ZERO;
            for leg in legs {
                let prod = mass.checked_mul_mm(leg).expect("leg KgMm");
                three_leg_total = three_leg_total.checked_add(prod).expect("sum KgMm");
                per_leg_stm = per_leg_stm
                    .checked_add(prod.short_ton_miles().expect("leg stm"))
                    .expect("sum leg stm");
                per_leg_tkm = per_leg_tkm
                    .checked_add(prod.tonne_kilometers().expect("leg tkm"))
                    .expect("sum leg tkm");
            }
            let whole = mass.checked_mul_mm(Mm::new(6_000_000)).expect("whole KgMm");
            assert_eq!(three_leg_total, whole);
            let whole_stm = whole.short_ton_miles().expect("whole stm");
            let whole_tkm = whole.tonne_kilometers().expect("whole tkm");

            // Under mut-leg-rounding, per_leg_stm (0/1) diverges from whole_stm (4/1)
            // and from the exact oracle (781250000000/190100562267); report per_leg_stm
            // when legs disagree with whole so the outcome digest captures the exact defect.
            let reported_stm = if per_leg_stm == whole_stm {
                whole_stm
            } else {
                per_leg_stm
            };
            let reported_tkm = if per_leg_tkm == whole_tkm {
                whole_tkm
            } else {
                per_leg_tkm
            };

            let movements: &[(&str, &str, u8, u64, u64)] = &[
                ("Y-A", "C-1", 1, 90_000, 1_500_000),
                ("Y-A", "C-2", 1, 80_000, 2_250_000),
                ("Y-A", "C-1", 2, 70_000, 1_750_000),
                ("Y-B", "C-1", 1, 60_000, 3_000_000),
                ("Y-B", "C-2", 2, 50_000, 2_500_000),
                ("Y-B", "C-2", 1, 40_000, 4_000_000),
            ];
            let mut flat = KgMm::ZERO;
            let mut by_yard: BTreeMap<&str, KgMm> = BTreeMap::new();
            let mut by_carrier: BTreeMap<&str, KgMm> = BTreeMap::new();
            let mut by_day: BTreeMap<u8, KgMm> = BTreeMap::new();
            for &(yard, carrier, day, kg, mm) in movements {
                let prod = Kg::new(kg).checked_mul_mm(Mm::new(mm)).expect("movement");
                flat = flat.checked_add(prod).expect("flat sum");
                *by_yard.entry(yard).or_insert(KgMm::ZERO) = by_yard
                    .get(yard)
                    .copied()
                    .unwrap_or(KgMm::ZERO)
                    .checked_add(prod)
                    .expect("yard sum");
                *by_carrier.entry(carrier).or_insert(KgMm::ZERO) = by_carrier
                    .get(carrier)
                    .copied()
                    .unwrap_or(KgMm::ZERO)
                    .checked_add(prod)
                    .expect("carrier sum");
                *by_day.entry(day).or_insert(KgMm::ZERO) = by_day
                    .get(&day)
                    .copied()
                    .unwrap_or(KgMm::ZERO)
                    .checked_add(prod)
                    .expect("day sum");
            }
            fn sum_groups<K>(m: &BTreeMap<K, KgMm>) -> (KgMm, Rational, Rational) {
                let mut acc = KgMm::ZERO;
                let mut stm_acc = Rational::ZERO;
                let mut tkm_acc = Rational::ZERO;
                for &v in m.values() {
                    acc = acc.checked_add(v).expect("group kgmm");
                    stm_acc = stm_acc
                        .checked_add(v.short_ton_miles().expect("group stm"))
                        .expect("group stm sum");
                    tkm_acc = tkm_acc
                        .checked_add(v.tonne_kilometers().expect("group tkm"))
                        .expect("group tkm sum");
                }
                (acc, stm_acc, tkm_acc)
            }
            let flat_stm = flat.short_ton_miles().expect("flat stm");
            let flat_tkm = flat.tonne_kilometers().expect("flat tkm");
            let (yard_kgmm, yard_stm, yard_tkm) = sum_groups(&by_yard);
            let (carrier_kgmm, carrier_stm, carrier_tkm) = sum_groups(&by_carrier);
            let (day_kgmm, day_stm, day_tkm) = sum_groups(&by_day);

            let yard_eq = yard_kgmm == flat && yard_stm == flat_stm && yard_tkm == flat_tkm;
            let carrier_eq =
                carrier_kgmm == flat && carrier_stm == flat_stm && carrier_tkm == flat_tkm;
            let day_eq = day_kgmm == flat && day_stm == flat_stm && day_tkm == flat_tkm;

            let actual_canonical = [
                format!("three_leg_kg_mm={}", three_leg_total.get()),
                format!("three_leg_stm={}", fmt_rat(reported_stm)),
                format!("three_leg_tkm={}", fmt_rat(reported_tkm)),
                format!("regroup_kg_mm={}", flat.get()),
                format!("regroup_stm={}", fmt_rat(flat_stm)),
                format!("regroup_tkm={}", fmt_rat(flat_tkm)),
                format!("regroup_yard_eq={yard_eq}"),
                format!("regroup_carrier_eq={carrier_eq}"),
                format!("regroup_day_eq={day_eq}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 2 (PO-DET-1): kills `mut-leg-rounding` and `mut-qty-unit-substitution`
    /// (km read as statute mile) directly on sub-1-stm legs and exact tonne-km conversions.
    #[test]
    fn case_02() {
        run_fixture_case("case_02", |_| {
            let mass = Kg::new(1_000);
            let leg1 = MassDistance::<Gross>::from_movement(mass, Mm::new(1_000_000)).expect("l1");
            let leg2 = MassDistance::<Gross>::from_movement(mass, Mm::new(2_000_000)).expect("l2");
            let leg3 = MassDistance::<Gross>::from_movement(mass, Mm::new(3_000_000)).expect("l3");
            let payload_ctrl =
                MassDistance::<Payload>::from_movement(mass, Mm::new(6_000_000)).expect("payload");

            let leg1_stm = leg1.short_ton_miles().expect("leg1 stm");
            let leg2_stm = leg2.short_ton_miles().expect("leg2 stm");
            let leg3_stm = leg3.short_ton_miles().expect("leg3 stm");
            let sum_legs_stm = leg1_stm
                .checked_add(leg2_stm)
                .expect("sum12")
                .checked_add(leg3_stm)
                .expect("sum123");
            let leg1_tkm = leg1.tonne_kilometers().expect("leg1 tkm");
            let whole_tkm = payload_ctrl.tonne_kilometers().expect("whole tkm");

            let actual_canonical = [
                format!("leg1_stm={}", fmt_rat(leg1_stm)),
                format!("leg2_stm={}", fmt_rat(leg2_stm)),
                format!("leg3_stm={}", fmt_rat(leg3_stm)),
                format!("sum_legs_stm={}", fmt_rat(sum_legs_stm)),
                format!("leg1_tkm={}", fmt_rat(leg1_tkm)),
                format!("whole_tkm={}", fmt_rat(whole_tkm)),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 3 (PO-DET-1): `Kg(u64::MAX) × Mm(u64::MAX)` refuses with overflow
    /// and emits no receipt.
    #[test]
    fn case_03() {
        run_fixture_case("case_03", |_| {
            let mul_res = Kg::new(u64::MAX).checked_mul_mm(Mm::new(u64::MAX));
            let add_res = KgMm::new(i128::MAX).checked_add(KgMm::new(1));
            let receipt_emitted = mul_res
                .and_then(|kgmm| kgmm.short_ton_miles())
                .and_then(|stm| {
                    let scale = ReportScale::new(2, Rounding::HalfEven, law7())?;
                    stm.report(
                        ReportUnit::new(MeasureUnitId::from_registered(1)),
                        scale,
                        Digest::hash(b"overflow-source"),
                    )
                })
                .is_ok();

            let actual_canonical = [
                format!(
                    "mul_outcome={}",
                    match mul_res {
                        Err(QuantityFault::Overflow) => "Err(Overflow)",
                        _ => "Unexpected",
                    }
                ),
                format!(
                    "add_max_plus_one={}",
                    match add_res {
                        Err(QuantityFault::Overflow) => "Err(Overflow)",
                        _ => "Unexpected",
                    }
                ),
                format!("receipt_emitted={receipt_emitted}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 4 (PO-DET-1, PO-DET-5): ±2.5 (and ±3.5 odd-tie controls) at 0 dp
    /// under all five `Rounding` modes produce sign-correct literals and exact residuals.
    #[test]
    fn case_04() {
        run_fixture_case("case_04", |_| {
            let unit = ReportUnit::new(MeasureUnitId::from_registered(2));
            let src = Digest::hash(b"BD-0016:case_04:rounding-ties");
            let mut lines = Vec::new();
            let cases_list = [
                ("+5/2", q(5, 2), Rounding::ExactRequired),
                ("-5/2", q(-5, 2), Rounding::ExactRequired),
                ("+5/2", q(5, 2), Rounding::HalfEven),
                ("-5/2", q(-5, 2), Rounding::HalfEven),
                ("+5/2", q(5, 2), Rounding::TowardZero),
                ("-5/2", q(-5, 2), Rounding::TowardZero),
                ("+5/2", q(5, 2), Rounding::Floor),
                ("-5/2", q(-5, 2), Rounding::Floor),
                ("+5/2", q(5, 2), Rounding::Ceiling),
                ("-5/2", q(-5, 2), Rounding::Ceiling),
                ("+7/2", q(7, 2), Rounding::HalfEven),
                ("-7/2", q(-7, 2), Rounding::HalfEven),
            ];
            for (label, value, mode) in cases_list {
                let scale = ReportScale::new(0, mode, law7()).expect("0 dp scale");
                let mode_name = format!("{mode:?}");
                match value.report(unit, scale, src) {
                    Ok(rep) => {
                        assert_eq!(
                            rep.exact_value().expect("exact reconstruction"),
                            value,
                            "{label} under {mode_name} must reconstruct exactly"
                        );
                        lines.push(format!(
                            "{label}:{mode_name}={};res={}",
                            rep.scaled_integer(),
                            fmt_rat(rep.residual().value())
                        ));
                    }
                    Err(QuantityFault::Inexact) => {
                        lines.push(format!("{label}:{mode_name}=Err(Inexact)"));
                    }
                    Err(other) => {
                        lines.push(format!("{label}:{mode_name}=Err({other:?})"));
                    }
                }
            }
            CaseOutcome {
                actual_canonical: lines.join("\n"),
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 5 (PO-DET-5): `ExactSpeed` equality (`78125/8382 mph == 15 km/h`)
    /// and ±0.00001 km/h neighbours with pinned cross-products; kills `mut-input-rounding`.
    #[test]
    fn case_05() {
        run_fixture_case("case_05", |_| {
            let threshold = ExactSpeed::new(234_375, 25_146, SpeedUnit::Mph).expect("threshold");
            let limit = ExactSpeed::new(15, 1, SpeedUnit::Kmh).expect("15 km/h");
            let above = ExactSpeed::new(1_500_001, 100_000, SpeedUnit::Kmh).expect("15.00001");
            let below = ExactSpeed::new(1_499_999, 100_000, SpeedUnit::Kmh).expect("14.99999");

            let eq_cross_lhs = u128::from(threshold.numerator())
                * 25_146_u128
                * u128::from(limit.denominator().get());
            let eq_cross_rhs = u128::from(limit.numerator())
                * 15_625_u128
                * u128::from(threshold.denominator().get());
            assert_eq!(eq_cross_lhs, eq_cross_rhs);

            let above_lhs =
                1_500_001_u128 * 15_625_u128 * u128::from(threshold.denominator().get());
            let thresh_rhs = u128::from(threshold.numerator()) * 25_146_u128 * 100_000_u128;
            let below_lhs =
                1_499_999_u128 * 15_625_u128 * u128::from(threshold.denominator().get());

            let cmp_limit = threshold.checked_cmp(limit).expect("cmp limit");
            let cmp_above = above.checked_cmp(threshold).expect("cmp above");
            let cmp_below = below.checked_cmp(threshold).expect("cmp below");
            assert_eq!(limit.checked_cmp(threshold), Ok(cmp_limit.reverse()));
            assert_eq!(threshold.checked_cmp(above), Ok(cmp_above.reverse()));
            assert_eq!(threshold.checked_cmp(below), Ok(cmp_below.reverse()));

            let actual_canonical = [
                format!(
                    "reduced_threshold_mph={}/{}",
                    threshold.numerator(),
                    threshold.denominator().get()
                ),
                format!("eq_cross_product={eq_cross_lhs}"),
                format!("cmp_limit={cmp_limit:?}"),
                format!("above_lhs={above_lhs}"),
                format!("thresh_rhs={thresh_rhs}"),
                format!("cmp_above={cmp_above:?}"),
                format!("below_lhs={below_lhs}"),
                format!("cmp_below={cmp_below:?}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 6 (PO-DET-5): `60.12345 mph` same- and mixed-unit controls,
    /// `u32::MAX` intermediate guard, and 15 km/h executable cap (`4166 mm/s`, residual `2/3`).
    /// Kills `mut-input-rounding` and `mut-cap-round-up`.
    #[test]
    fn case_06() {
        run_fixture_case("case_06", |_| {
            let speed = ExactSpeed::new(6_012_345, 100_000, SpeedUnit::Mph).expect("60.12345 mph");
            let same_hi = ExactSpeed::new(6_012_346, 100_000, SpeedUnit::Mph).expect("hi");
            let same_lo = ExactSpeed::new(6_012_344, 100_000, SpeedUnit::Mph).expect("lo");
            let mixed_hi = ExactSpeed::new(9_676, 100, SpeedUnit::Kmh).expect("96.76 km/h");
            let mixed_lo = ExactSpeed::new(9_675, 100, SpeedUnit::Kmh).expect("96.75 km/h");
            let cap15_speed = ExactSpeed::new(15, 1, SpeedUnit::Kmh).expect("15 km/h");

            let intermediate_num = u128::from(speed.numerator()) * 25_146_u128;
            assert!(intermediate_num > u128::from(u32::MAX));
            let exact_kmh = speed
                .native_value()
                .checked_mul(q(25_146, 15_625))
                .expect("exact kmh");
            let narrow_kmh = ExactSpeed::new(
                exact_kmh.num.unsigned_abs(),
                exact_kmh.den.get(),
                SpeedUnit::Kmh,
            );
            let cmp_same_hi = speed.checked_cmp(same_hi).expect("cmp same hi");
            let cmp_same_lo = speed.checked_cmp(same_lo).expect("cmp same lo");
            let cmp_mixed_hi = speed.checked_cmp(mixed_hi).expect("cmp mixed hi");
            let cmp_mixed_lo = speed.checked_cmp(mixed_lo).expect("cmp mixed lo");
            let exact_mms = speed.millimeters_per_second().expect("exact mm/s");
            let cap15 = cap15_speed.executable_cap(law7()).expect("cap 15 km/h");
            let cap60 = speed.executable_cap(law7()).expect("cap 60.12345 mph");

            let actual_canonical = [
                format!(
                    "reduced_mph={}/{}",
                    speed.numerator(),
                    speed.denominator().get()
                ),
                format!("intermediate_num={intermediate_num}"),
                format!("exact_kmh={}", fmt_rat(exact_kmh)),
                format!(
                    "narrow_kmh_outcome={}",
                    match narrow_kmh {
                        Err(QuantityFault::OutOfWireRange) => "Err(OutOfWireRange)",
                        _ => "Unexpected",
                    }
                ),
                format!("cmp_same_hi={cmp_same_hi:?}"),
                format!("cmp_same_lo={cmp_same_lo:?}"),
                format!("cmp_mixed_hi={cmp_mixed_hi:?}"),
                format!("cmp_mixed_lo={cmp_mixed_lo:?}"),
                format!("exact_mms={}", fmt_rat(exact_mms)),
                format!("cap_15kmh_mms={}", cap15.mm_per_second()),
                format!("cap_15kmh_residual={}", fmt_rat(cap15.residual().value())),
                format!("cap_60mph_mms={}", cap60.mm_per_second()),
                format!("cap_60mph_residual={}", fmt_rat(cap60.residual().value())),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 7 (PO-DET-5): planted D4 producer beneath a D0 replay leaves
    /// integrated determinism class D4; kills `mut-weakest-min`.
    #[test]
    fn case_07() {
        run_fixture_case("case_07", |_| {
            use Determinism::{D0, D1, D2, D3, D4};
            let f1 = Determinism::weakest([D0, D4]);
            let f2 = Determinism::weakest([D0, D2, D4, D1]);
            let f3 = Determinism::weakest([D0]);
            let f4 = Determinism::weakest([D3, D1, D2]);

            let actual_canonical = [
                format!("fold_d0_d4={f1:?}"),
                format!("fold_mixed={f2:?}"),
                format!("fold_d0={f3:?}"),
                format!("fold_d3_d1_d2={f4:?}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 8 (PO-DET-1): mixed-currency add, stale FX rate and `i128` overflow
    /// all refuse; `MoneyFault::RegistryAlias` maps to `RC-532`.
    /// Kills `mut-mixed-currency-add` and `mut-stale-rate`.
    #[test]
    fn case_08() {
        run_fixture_case("case_08", |_| {
            let usd = Money::new(100, Currency::Usd);
            let cad = Money::new(100, Currency::Cad);
            let mixed_add = ExactMonetaryArithmetic.checked_add(usd, cad);
            assert_eq!(usd.checked_add(cad), mixed_add);

            let mut stale_w = fx_witness(27, "CAD-per-USD");
            stale_w.published_at = UtcMillis::new(fx_cut(27).get() + 1);
            stale_w.available_at = UtcMillis::new(fx_cut(27).get() + 1);
            let stale_res = stale_w.validate();

            let max_add =
                Money::new(i128::MAX, Currency::Usd).checked_add(Money::new(1, Currency::Usd));
            let min_neg = Money::new(i128::MIN, Currency::Mxn).checked_neg();

            let alias_code = match MoneyFault::RegistryAlias.map_refusal() {
                NativeRefusalMapping::Registered(c) => c.code_string(),
                other => format!("Unexpected({other:?})"),
            };

            let actual_canonical = [
                format!(
                    "mixed_add={}",
                    match mixed_add {
                        Err(MoneyFault::CurrencyMismatch) => "Err(CurrencyMismatch)",
                        _ => "Unexpected",
                    }
                ),
                format!(
                    "stale_rate={}",
                    match stale_res {
                        Err(MoneyFault::MissingRate) => "Err(MissingRate)",
                        _ => "Unexpected",
                    }
                ),
                format!(
                    "i128_max_add={}",
                    match max_add {
                        Err(MoneyFault::Overflow) => "Err(Overflow)",
                        _ => "Unexpected",
                    }
                ),
                format!(
                    "i128_min_neg={}",
                    match min_neg {
                        Err(MoneyFault::Overflow) => "Err(Overflow)",
                        _ => "Unexpected",
                    }
                ),
                format!("registry_alias_code={alias_code}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: vec![alias_code],
            }
        });
    }

    /// BD-0016 case 9 (PO-DET-1): cross-rate `1.35 CAD/USD` and `0.075 CAD/MXN`
    /// compose to exact `18 MXN/USD` (`USD 10 -> MXN 180`); delaying MXN leg past
    /// the information cut refuses (`mut-stale-rate`).
    #[test]
    fn case_09() {
        run_fixture_case("case_09", |_| {
            let leg_cad_usd = fx_record(
                Currency::Usd,
                Currency::Cad,
                135,
                100,
                fx_witness(27, "CAD-per-USD"),
            );
            let leg_cad_mxn = fx_record(
                Currency::Mxn,
                Currency::Cad,
                75,
                1_000,
                fx_witness(27, "CAD-per-MXN"),
            );
            let cross = CrossRate::compose(
                vec![
                    CrossRateLeg {
                        record: leg_cad_usd.clone(),
                        direction: FxLegDirection::Forward,
                    },
                    CrossRateLeg {
                        record: leg_cad_mxn,
                        direction: FxLegDirection::Inverse,
                    },
                ],
                fx_cut(27),
                ClaimRef::from_digest(digest_byte(8)),
                law7(),
            )
            .expect("valid exact 18 MXN/USD cross-rate");
            let rate = cross.rate();
            let scale = ReportScale::new(0, Rounding::ExactRequired, law7()).expect("scale");
            let (mxn_out, receipt) = ExactMonetaryArithmetic
                .translate(Money::new(1_000, Currency::Usd), rate, scale)
                .expect("exact translation USD 10 -> MXN 180");
            assert_eq!(mxn_out.currency(), Currency::Mxn);
            assert_eq!(receipt.verify(rate), Ok(()));

            let mut late_w = fx_witness(27, "CAD-per-MXN");
            late_w.information_cut = UtcMillis::new(fx_cut(27).get() + 2_000);
            late_w.published_at = UtcMillis::new(fx_cut(27).get() + 1);
            late_w.available_at = UtcMillis::new(fx_cut(27).get() + 1);
            let late_leg = fx_record(Currency::Mxn, Currency::Cad, 75, 1_000, late_w);
            let late_outcome = CrossRate::compose(
                vec![
                    CrossRateLeg {
                        record: leg_cad_usd,
                        direction: FxLegDirection::Forward,
                    },
                    CrossRateLeg {
                        record: late_leg,
                        direction: FxLegDirection::Inverse,
                    },
                ],
                fx_cut(27),
                ClaimRef::from_digest(digest_byte(8)),
                law7(),
            );

            let actual_canonical = [
                format!(
                    "cross_rate={}/{}",
                    rate.numerator(),
                    rate.denominator().get()
                ),
                format!("translated_mxn_minor={}", mxn_out.minor()),
                format!("residual={}", fmt_rat(receipt.residual().value())),
                format!(
                    "late_leg_outcome={}",
                    match late_outcome {
                        Err(MoneyFault::MissingRate) => "Err(MissingRate)",
                        _ => "Unexpected",
                    }
                ),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 10 (PO-DET-1): Banxico FIX / DOF / para_pagos columns carry
    /// distinct values; registered payment selection selects previous banking day's
    /// DOF rate (order-independent) and refuses late publication (`mut-stale-rate`).
    #[test]
    fn case_10() {
        run_fixture_case("case_10", |_| {
            let mut candidates = Vec::new();
            for (field, obs_day, value) in [
                ("FIX", 25, 18_u128),
                ("DOF", 26, 19),
                ("para_pagos", 27, 20),
            ] {
                let mut w = fx_witness(obs_day, field);
                w.source_series = "fixture-Banxico-table".into();
                w.applies_from = civil(2026, 11, 27);
                w.applies_until = civil(2026, 11, 28);
                w.information_cut = fx_cut(27);
                candidates.push(fx_record(Currency::Usd, Currency::Mxn, value, 1, w));
            }
            let req = FxSelectionRequest {
                from: Currency::Usd,
                to: Currency::Mxn,
                observation_date: civil(2026, 11, 26),
                applies_on: civil(2026, 11, 27),
                rate_kind: FxRateKind::DailyReference,
                purpose: digest_byte(3),
                principal_cut: EvidenceCutId::from_digest(digest_byte(6)),
                source_series: "fixture-Banxico-table".into(),
                source_field: "DOF".into(),
                information_cut: fx_cut(27),
            };
            let selected = *select_rate(&candidates, &req).expect("select DOF");
            candidates.reverse();
            let selected_rev = *select_rate(&candidates, &req).expect("select DOF reversed");

            let wrong_day = FxSelectionRequest {
                observation_date: civil(2026, 11, 27),
                ..req.clone()
            };
            let wrong_day_res = select_rate(&candidates, &wrong_day);

            let mut late = fx_witness(26, "DOF");
            late.information_cut = fx_cut(27);
            late.published_at = UtcMillis::new(fx_cut(27).get() + 1);
            let late_res = late.validate();

            let actual_canonical = [
                format!(
                    "selected_payment_rate={}/{}",
                    selected.numerator(),
                    selected.denominator().get()
                ),
                format!(
                    "reversed_order_rate={}/{}",
                    selected_rev.numerator(),
                    selected_rev.denominator().get()
                ),
                format!(
                    "wrong_day_outcome={}",
                    match wrong_day_res {
                        Err(MoneyFault::MissingRate) => "Err(MissingRate)",
                        _ => "Unexpected",
                    }
                ),
                format!(
                    "late_publication_outcome={}",
                    match late_res {
                        Err(MoneyFault::MissingRate) => "Err(MissingRate)",
                        _ => "Unexpected",
                    }
                ),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 11 (PO-NET-20): EPSG:6372 origin E 2,500,000 m, N 0 m maps to
    /// 102° W, 12° N; independently anchored non-origin control (99° W, 19.5° N) is
    /// required for admission; datum mix without transform refuses as RC-106 (exit 3).
    #[test]
    fn case_11() {
        run_fixture_case("case_11", |_| {
            let spec = epsg_6372_spec();
            let crs_def = spec.crs_definition();
            let realization = spec.realization();
            let raw_obj = Digest::hash(b"BD-0016:SRC-MX-001:controls");
            let epoch = CoordinateEpoch::new(2_010_000);

            let mut registry = Epsg6372FixtureRegistry::new();
            registry.register_spec(spec);
            registry.stage_raw(
                raw_obj,
                "origin",
                Rational::from_integer(0),
                Rational::from_integer(2_500_000),
            );
            registry.stage_raw(
                raw_obj,
                "non-origin-99W-19.5N",
                q(836_780_072, 1_000),
                q(2_813_952_218, 1_000),
            );

            let origin_src = ProjectedSourcePoint::new(raw_obj, "origin", crs_def, Some(epoch));
            let non_origin_src =
                ProjectedSourcePoint::new(raw_obj, "non-origin-99W-19.5N", crs_def, Some(epoch));

            let expected_origin = GeoPoint::new(
                -1_020_000_000,
                120_000_000,
                HorizontalFrame::Itrf2008,
                realization,
                Some(epoch),
            )
            .expect("origin GeoPoint");
            let expected_non_origin = GeoPoint::new(
                -990_000_000,
                195_000_000,
                HorizontalFrame::Itrf2008,
                realization,
                Some(epoch),
            )
            .expect("non-origin GeoPoint");

            let origin_ctrl = ForwardControlPoint::new(
                "EPSG:6372 origin",
                true,
                origin_src.clone(),
                expected_origin,
                0,
            );
            let non_origin_ctrl = ForwardControlPoint::new(
                "EPSG:6372 independent non-origin (99W, 19.5N)",
                false,
                non_origin_src.clone(),
                expected_non_origin,
                0,
            );

            let origin_only = [origin_ctrl.clone()];
            let origin_only_adm = TransformAdmission::horizontal_only(
                TransformId::from_registered(6372),
                SupportRef::from_digest(Digest::hash(b"mexico-bbox")),
                50,
                ForwardControlPoint::canonical_controls_digest(&origin_only),
            );
            let origin_only_res =
                verify_transform_admission(&registry, &origin_only_adm, &origin_only);

            let controls = [origin_ctrl, non_origin_ctrl];
            let full_adm = TransformAdmission::horizontal_only(
                TransformId::from_registered(6372),
                SupportRef::from_digest(Digest::hash(b"mexico-bbox")),
                50,
                ForwardControlPoint::canonical_controls_digest(&controls),
            );
            let report =
                verify_transform_admission(&registry, &full_adm, &controls).expect("admit 6372");
            let origin_rcpt = registry
                .transform_projected(&origin_src, &full_adm)
                .expect("transform origin");
            let non_origin_rcpt = registry
                .transform_projected(&non_origin_src, &full_adm)
                .expect("transform non-origin");

            let canadian = GeoPoint::new(
                -756_972_000,
                454_215_000,
                HorizontalFrame::Nad83Csrs,
                None,
                Some(epoch),
            )
            .expect("Canadian NAD83(CSRS)");
            let mix_fault = origin_rcpt
                .normalized()
                .check_join_with(&canadian)
                .expect_err("datum mix without transform must refuse");
            let (rc_code, rc_exit) = match mix_fault.map_refusal() {
                NativeRefusalMapping::Registered(code) => {
                    let meta = row(code).expect("RC-106 in catalogue");
                    assert_eq!(meta.family, RcFamily::Domain);
                    (code.code_string(), meta.exit.expect("RC-106 exit").0)
                }
                other => panic!("expected RC-106, got {other:?}"),
            };

            let actual_canonical = [
                format!("origin_lon_e7={}", origin_rcpt.normalized().lon_e7()),
                format!("origin_lat_e7={}", origin_rcpt.normalized().lat_e7()),
                format!(
                    "non_origin_lon_e7={}",
                    non_origin_rcpt.normalized().lon_e7()
                ),
                format!(
                    "non_origin_lat_e7={}",
                    non_origin_rcpt.normalized().lat_e7()
                ),
                format!(
                    "origin_only_admission={}",
                    match origin_only_res {
                        Err(AdmissionCheckError::MissingNonOriginControl) => {
                            "Err(MissingNonOriginControl)"
                        }
                        _ => "Unexpected",
                    }
                ),
                format!("full_admission_checked_count={}", report.checked_count()),
                format!("datum_mix_fault={mix_fault:?}"),
                format!("datum_mix_refusal_code={rc_code}"),
                format!("datum_mix_exit_code={rc_exit}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: vec![rc_code],
            }
        });
    }

    /// BD-0016 case 12 (PO-NET-20): kills all four CRS mutants —
    /// `mut-crs-geographic-tag-only`, `mut-crs-axis-swap`,
    /// `mut-crs-unit-substitution` (m vs ftUS) and `mut-crs-z-datum-inference`.
    #[test]
    fn case_12() {
        run_fixture_case("case_12", |_| {
            let epoch = Some(CoordinateEpoch::new(2_010_000));
            let proj_spec = epsg_6372_spec();
            let proj_decl = SourceCrsDeclaration::new(
                proj_spec.crs_definition(),
                SourceCrsKind::Projected(proj_spec.clone()),
            );
            let direct_geo = proj_decl.decode_geographic(
                Rational::from_integer(12),
                Rational::from_integer(-102),
                epoch,
            );

            let ne_en = proj_spec
                .decode_to_east_north_metres(
                    Rational::from_integer(0),
                    Rational::from_integer(2_500_000),
                )
                .expect("NE decode");
            let metre_factor = LinearUnit::Metre.metres_per_unit();
            let ftus_factor = LinearUnit::UsSurveyFoot.metres_per_unit();
            let ftus_m = LinearUnit::UsSurveyFoot
                .to_metres(Rational::from_integer(3_937_000))
                .expect("ftUS to metres");

            let raw_z = RawZOrdinate::new(2_240_000, Digest::hash(b"3d-line"), "feat:1/v:0/z");
            let horiz_adm = TransformAdmission::horizontal_only(
                TransformId::from_registered(6372),
                SupportRef::from_digest(Digest::hash(b"mx-support")),
                50,
                Digest::hash(b"controls"),
            );
            let bare_z = admit_height_from_z(&raw_z, &horiz_adm, None);

            let v_tx = TransformId::from_registered(5703);
            let full_adm = TransformAdmission::new(
                TransformId::from_registered(6372),
                Some(v_tx),
                SupportRef::from_digest(Digest::hash(b"mx-support")),
                50,
                Digest::hash(b"controls"),
            );
            let v_ev = VerticalEvidence::new(
                VerticalDatumId::from_registered(5703),
                HeightReference::Orthometric,
                v_tx,
                Digest::hash(b"GEOID18"),
                25,
            );
            let evidenced_z = admit_height_from_z(&raw_z, &full_adm, Some(&v_ev))
                .expect("evidenced Z promotes to Height");

            let actual_canonical = [
                format!(
                    "projected_direct_geo={}",
                    match direct_geo {
                        Err(DirectGeoError::Fault(CrsFault::UnknownProjection)) => {
                            "Err(UnknownProjection)"
                        }
                        _ => "Unexpected",
                    }
                ),
                format!(
                    "ne_decoded_en={},{}",
                    fmt_whole_or_rat(ne_en.easting_m()),
                    fmt_whole_or_rat(ne_en.northing_m())
                ),
                format!("metre_factor={}", fmt_rat(metre_factor)),
                format!("us_survey_foot_factor={}", fmt_rat(ftus_factor)),
                format!("us_ft_3937000_m={}", fmt_rat(ftus_m)),
                format!(
                    "bare_z_without_evidence={}",
                    if bare_z.is_none() { "None" } else { "Some" }
                ),
                format!("evidenced_z_mm={}", evidenced_z.mm()),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 13 (PO-NET-20): accepted horizontal control leaves grade
    /// `Unresolved` when vertical evidence or admission is absent; datum mix -> RC-106.
    #[test]
    fn case_13() {
        run_fixture_case("case_13", |_| {
            let epoch = Some(CoordinateEpoch::new(2_010_000));
            let pt_a = GeoPoint::new(
                -1_020_000_000,
                120_000_000,
                HorizontalFrame::Itrf2008,
                None,
                epoch,
            )
            .expect("pt_a");
            let pt_b = GeoPoint::new(
                -1_019_991_000,
                120_000_000,
                HorizontalFrame::Itrf2008,
                None,
                epoch,
            )
            .expect("pt_b");
            let h_tx = TransformId::from_registered(6372);
            let v_tx = TransformId::from_registered(9001);
            let rcpt_a = HorizontalTransformReceipt::new(Digest::hash(b"SRC-MX-001"), h_tx, pt_a);
            let rcpt_b = HorizontalTransformReceipt::new(Digest::hash(b"SRC-MX-001"), h_tx, pt_b);

            let horiz_only = TransformAdmission::horizontal_only(
                h_tx,
                SupportRef::from_digest(Digest::hash(b"corridor")),
                50,
                Digest::hash(b"controls"),
            );
            let with_vert = TransformAdmission::new(
                h_tx,
                Some(v_tx),
                SupportRef::from_digest(Digest::hash(b"corridor")),
                50,
                Digest::hash(b"controls"),
            );

            let datum = VerticalDatumId::from_registered(5703);
            let h_start = Height::new(100_000, datum, HeightReference::Orthometric);
            let h_end_unev = Height::new(102_000, datum, HeightReference::Orthometric);
            let h_end_ev = Height::new(101_200, datum, HeightReference::Orthometric);

            let unev_grade = derive_grade(
                &ElevationSample::with_unevidenced_height(rcpt_a, h_start),
                &ElevationSample::with_unevidenced_height(rcpt_b, h_end_unev),
                Mm::new(100_000),
                &horiz_only,
            );
            let ev = VerticalEvidence::new(
                datum,
                HeightReference::Orthometric,
                v_tx,
                Digest::hash(b"dem-v1"),
                20,
            );
            let horiz_adm_grade = derive_grade(
                &ElevationSample::with_evidenced_height(rcpt_a, h_start, ev),
                &ElevationSample::with_evidenced_height(rcpt_b, h_end_ev, ev),
                Mm::new(100_000),
                &horiz_only,
            );
            let missing_h_grade = derive_grade(
                &ElevationSample::horizontal_only(rcpt_a),
                &ElevationSample::horizontal_only(rcpt_b),
                Mm::new(100_000),
                &with_vert,
            );
            let ev_grade = derive_grade(
                &ElevationSample::with_evidenced_height(rcpt_a, h_start, ev),
                &ElevationSample::with_evidenced_height(rcpt_b, h_end_ev, ev),
                Mm::new(100_000),
                &with_vert,
            );

            let rc106 = match CrsFault::DatumMixWithoutTransform.map_refusal() {
                NativeRefusalMapping::Registered(c) => c.code_string(),
                other => format!("Unexpected({other:?})"),
            };

            let fmt_grade = |g: GradeOutcome| match g {
                GradeOutcome::Unresolved(GradeUnresolvedReason::MissingVerticalEvidence) => {
                    "Unresolved(MissingVerticalEvidence)".to_owned()
                }
                GradeOutcome::Unresolved(GradeUnresolvedReason::MissingHeight) => {
                    "Unresolved(MissingHeight)".to_owned()
                }
                GradeOutcome::Resolved(r) => format!("Resolved({})", fmt_rat(r)),
                other => format!("Unexpected({other:?})"),
            };

            let actual_canonical = [
                format!("unevidenced_grade={}", fmt_grade(unev_grade)),
                format!("horiz_only_admission_grade={}", fmt_grade(horiz_adm_grade)),
                format!("missing_height_grade={}", fmt_grade(missing_h_grade)),
                format!("evidenced_grade={}", fmt_grade(ev_grade)),
                format!("datum_mix_refusal_code={rc106}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: vec![rc106],
            }
        });
    }

    /// BD-0016 case 14 (PO-DET-2): spring gap, both fall-back occurrences,
    /// operating-day cut (`America/Chicago 06:00`), and calendar fault refusal mapping.
    /// (Clock-type plant `publication-as-valid` is enforced at compile time by
    /// `frr-core/src/time.rs` `compile_fail,E0308` doctest on `ReleaseStamp`.)
    #[test]
    fn case_14() {
        run_fixture_case("case_14", |_| {
            let rules = calendar_fixture_rules();
            let ny_gap = OperatingCalendar::new(
                ZoneRulesId::new("America/New_York").expect("zone"),
                rules.revision(),
                local_time(0, 0),
                LocalResolution::FirstValidInstantAfterGap,
            );
            let ny_fold = OperatingCalendar::new(
                ZoneRulesId::new("America/New_York").expect("zone"),
                rules.revision(),
                local_time(0, 0),
                LocalResolution::RequireOffset,
            );
            let chi = OperatingCalendar::new(
                ZoneRulesId::new("America/Chicago").expect("zone"),
                rules.revision(),
                local_time(6, 0),
                LocalResolution::RequireOffset,
            );

            let gap_label = local_dt(2026, 3, 8, 2, 30);
            let gap_none = rules.resolve_local(gap_label, &ny_gap, LocalTimeEvidence::None);
            let gap_first = rules
                .resolve_local(
                    gap_label,
                    &ny_gap,
                    LocalTimeEvidence::Occurrence(LocalResolution::FirstValidInstantAfterGap),
                )
                .expect("first valid after gap");

            let fold_label = local_dt(2026, 11, 1, 1, 30);
            let fold_none = rules.resolve_local(fold_label, &ny_fold, LocalTimeEvidence::None);
            let fold_early = rules
                .resolve_local(
                    fold_label,
                    &ny_fold,
                    LocalTimeEvidence::Occurrence(LocalResolution::EarlierOccurrence),
                )
                .expect("earlier occurrence");
            let fold_late = rules
                .resolve_local(
                    fold_label,
                    &ny_fold,
                    LocalTimeEvidence::Occurrence(LocalResolution::LaterOccurrence),
                )
                .expect("later occurrence");

            let op_1059 = rules
                .operating_day(UtcMillis::new(1_781_521_140_000), &chi)
                .expect("op day 10:59Z");
            let op_1100 = rules
                .operating_day(UtcMillis::new(1_781_521_200_000), &chi)
                .expect("op day 11:00Z");
            let (sp_from, sp_to) = rules
                .operating_interval(civil(2026, 3, 7), &chi)
                .expect("spring op day");
            let (fl_from, fl_to) = rules
                .operating_interval(civil(2026, 10, 31), &chi)
                .expect("fall op day");

            // Calendar fault adapter check (BD-0014 registry contract).
            assert!(matches!(
                CalendarFault::NonexistentLocalTime.map_refusal(),
                NativeRefusalMapping::PendingRegistryReview { .. }
            ));
            assert!(matches!(
                CalendarFault::AmbiguousLocalTime.map_refusal(),
                NativeRefusalMapping::PendingRegistryReview { .. }
            ));
            let rc530 = match CalendarFault::UndeclaredScale.map_refusal() {
                NativeRefusalMapping::Registered(c) => {
                    assert_eq!(c, RefusalCode::RC_530);
                    c.code_string()
                }
                other => panic!("expected RC-530, got {other:?}"),
            };

            let actual_canonical = [
                format!(
                    "spring_gap_none={}",
                    match gap_none {
                        Err(CalendarFault::NonexistentLocalTime) => "Err(NonexistentLocalTime)",
                        _ => "Unexpected",
                    }
                ),
                format!("spring_gap_first_valid_ms={}", gap_first.get()),
                format!(
                    "fall_back_none={}",
                    match fold_none {
                        Err(CalendarFault::AmbiguousLocalTime) => "Err(AmbiguousLocalTime)",
                        _ => "Unexpected",
                    }
                ),
                format!("fall_back_earlier_ms={}", fold_early.get()),
                format!("fall_back_later_ms={}", fold_late.get()),
                format!(
                    "op_day_1059z={:04}-{:02}-{:02}",
                    op_1059.year(),
                    op_1059.month(),
                    op_1059.day()
                ),
                format!(
                    "op_day_1100z={:04}-{:02}-{:02}",
                    op_1100.year(),
                    op_1100.month(),
                    op_1100.day()
                ),
                format!(
                    "spring_op_day_ms={}",
                    sp_to.checked_sub(sp_from).expect("spring dur")
                ),
                format!(
                    "fall_op_day_ms={}",
                    fl_to.checked_sub(fl_from).expect("fall dur")
                ),
                format!("undeclared_scale_code={rc530}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: vec![rc530],
            }
        });
    }

    /// BD-0016 case 15 (PO-DET-2): Nuevo Laredo (`America/Matamoros`) fold
    /// `06:30Z` / `07:30Z` vs Monterrey (`America/Monterrey`) unambiguous `07:30Z`;
    /// kills `mut-calendar-country-level-assignment`.
    #[test]
    fn case_15() {
        run_fixture_case("case_15", |_| {
            let rules = calendar_fixture_rules();
            let border = OperatingCalendar::new(
                ZoneRulesId::new("America/Matamoros").expect("zone"),
                rules.revision(),
                local_time(0, 0),
                LocalResolution::RequireOffset,
            );
            let inland = OperatingCalendar::new(
                ZoneRulesId::new("America/Monterrey").expect("zone"),
                rules.revision(),
                local_time(0, 0),
                LocalResolution::RequireOffset,
            );
            let mk = |loc: &str, cal: OperatingCalendar| {
                CalendarAssignment::new(
                    loc,
                    "operating-day",
                    utc_instant(2026, 1, 1, 0, 0),
                    utc_instant(2027, 1, 1, 0, 0),
                    cal,
                    Digest::hash(b"BD-0016:mx-locality"),
                )
                .expect("assignment")
            };
            let assignments = CalendarAssignments::new(vec![
                mk("MX/Nuevo-Laredo", border),
                mk("MX/Monterrey", inland.clone()),
            ])
            .expect("assignments");

            let at = UtcMillis::new(1_793_518_200_000); // 2026-11-01T07:30:00Z
            let label = local_dt(2026, 11, 1, 1, 30);

            let nl_row = assignments
                .assignment_at("MX/Nuevo-Laredo", "operating-day", at)
                .expect("Nuevo Laredo assignment");
            let mty_row = assignments
                .assignment_at("MX/Monterrey", "operating-day", at)
                .expect("Monterrey assignment");

            let nl_none = rules.resolve_local(label, nl_row.calendar(), LocalTimeEvidence::None);
            let nl_early = rules
                .resolve_local(
                    label,
                    nl_row.calendar(),
                    LocalTimeEvidence::Occurrence(LocalResolution::EarlierOccurrence),
                )
                .expect("Nuevo Laredo earlier");
            let nl_late = rules
                .resolve_local(
                    label,
                    nl_row.calendar(),
                    LocalTimeEvidence::Occurrence(LocalResolution::LaterOccurrence),
                )
                .expect("Nuevo Laredo later");
            let mty = rules
                .resolve_local(label, mty_row.calendar(), LocalTimeEvidence::None)
                .expect("Monterrey unambiguous");

            let country_only = CalendarAssignments::new(vec![mk("MX", inland)]).expect("country");
            let country_refused = country_only
                .assignment_at("MX/Nuevo-Laredo", "operating-day", at)
                .is_err();

            let actual_canonical = [
                format!(
                    "nuevo_laredo_none={}",
                    match nl_none {
                        Err(CalendarFault::AmbiguousLocalTime) => "Err(AmbiguousLocalTime)",
                        _ => "Unexpected",
                    }
                ),
                format!("nuevo_laredo_earlier_ms={}", nl_early.get()),
                format!("nuevo_laredo_later_ms={}", nl_late.get()),
                format!("monterrey_unambiguous_ms={}", mty.get()),
                format!("country_only_refused={country_refused}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }

    /// BD-0016 case 16 (PO-DET-2): demurrage elapsed time across spring DST
    /// (`2026-03-07 08:00 -> 2026-03-10 08:30 America/New_York`) equals `71.5 h`
    /// (`257,400,000 ms`), not `72.5 h`; kills `mut-calendar-elapsed-local-time`.
    #[test]
    fn case_16() {
        run_fixture_case("case_16", |_| {
            let rules = calendar_fixture_rules();
            let cal = OperatingCalendar::new(
                ZoneRulesId::new("America/New_York").expect("zone"),
                rules.revision(),
                local_time(0, 0),
                LocalResolution::RequireOffset,
            );
            let placed_local = local_dt(2026, 3, 7, 8, 0);
            let released_local = local_dt(2026, 3, 10, 8, 30);
            let placed = rules
                .resolve_local(placed_local, &cal, LocalTimeEvidence::None)
                .expect("placed");
            let released = rules
                .resolve_local(released_local, &cal, LocalTimeEvidence::None)
                .expect("released");
            let support = ConversionPolicy::NoLeapInSupport {
                from: placed,
                to: released,
            };
            let placed_civil = CivilInstant::new(
                placed_local,
                cal.zone_rules().clone(),
                rules.revision(),
                LocalTimeEvidence::None,
            );
            let released_civil = CivilInstant::new(
                released_local,
                cal.zone_rules().clone(),
                rules.revision(),
                LocalTimeEvidence::None,
            );
            let elapsed = rules
                .elapsed_between(
                    &placed_civil,
                    &released_civil,
                    &cal,
                    TimeScale::PosixMs,
                    support,
                )
                .expect("elapsed");
            let naive_diff = utc_instant(2026, 3, 10, 8, 30)
                .checked_sub(utc_instant(2026, 3, 7, 8, 0))
                .expect("naive");
            let utc_fault = rules
                .elapsed_between(
                    &placed_civil,
                    &released_civil,
                    &cal,
                    TimeScale::Utc,
                    ConversionPolicy::RefuseLeapLabels,
                )
                .expect_err("UTC without leap table refuses");
            let rc530 = match utc_fault.map_refusal() {
                NativeRefusalMapping::Registered(c) => c.code_string(),
                other => format!("Unexpected({other:?})"),
            };

            let actual_canonical = [
                format!("placed_utc_ms={}", placed.get()),
                format!("released_utc_ms={}", released.get()),
                format!("elapsed_ms={elapsed}"),
                format!("naive_local_diff_ms={naive_diff}"),
                format!("utc_without_table_code={rc530}"),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: vec![rc530],
            }
        });
    }

    /// BD-0016 case 17 (§39.8 metamorphic, PO-DET-1 & PO-NET-20):
    /// short tons <-> kg round trip is exact identity, and EPSG:6372 CRS round trip
    /// stays within declared E7 quantization across five Mexico corridor points.
    #[test]
    fn case_17() {
        run_fixture_case("case_17", |_| {
            let short_ton_kg = q(45_359_237, 50_000);
            let unit_kg = ReportUnit::new(MeasureUnitId::from_registered(10));
            let scale_kg = ReportScale::new(0, Rounding::HalfEven, law7()).expect("0 dp kg");
            let samples: &[i128] = &[0, 1, 907, 908, 1_000, 907_185, 10_000_000];
            let mut exact_rt_count = 0usize;
            let mut max_quant_err = 0_i128;

            for &kg_val in samples {
                let original = Rational::from_integer(kg_val);
                let short_tons = original
                    .checked_div(short_ton_kg)
                    .expect("kg -> short tons");
                let back_kg = short_tons
                    .checked_mul(short_ton_kg)
                    .expect("short tons -> kg");
                assert_eq!(
                    back_kg, original,
                    "exact short-ton round-trip for {kg_val} kg"
                );
                let reported = back_kg
                    .report(unit_kg, scale_kg, Digest::hash(b"BD-0016:metamorphic-mass"))
                    .expect("report kg");
                let err = (reported.scaled_integer() - kg_val).abs();
                if err > max_quant_err {
                    max_quant_err = err;
                }
                exact_rt_count += 1;
            }

            // EPSG:6372 forward -> mm-quantized projected -> inverse E7 round trip.
            let spec = epsg_6372_spec();
            let crs_def = spec.crs_definition();
            let raw_obj = Digest::hash(b"BD-0016:metamorphic-crs");
            let epoch = CoordinateEpoch::new(2_010_000);
            let mut registry = Epsg6372FixtureRegistry::new();
            registry.register_spec(spec);

            // Independently oracle-computed EPSG:6372 (E_mm, N_mm) for 5 corridor points.
            let pts: &[(&str, i32, i32, i128, i128)] = &[
                ("origin", -1_020_000_000, 120_000_000, 2_500_000_000, 0),
                (
                    "non_origin_99W_19.5N",
                    -990_000_000,
                    195_000_000,
                    2_813_952_218,
                    836_780_072,
                ),
                (
                    "mexico_city",
                    -991_332_000,
                    194_326_000,
                    2_800_163_326,
                    829_057_519,
                ),
                (
                    "monterrey",
                    -1_003_161_000,
                    256_866_000,
                    2_668_225_458,
                    1_516_270_507,
                ),
                (
                    "nuevo_laredo",
                    -995_075_000,
                    274_763_000,
                    2_745_567_456,
                    1_714_915_665,
                ),
            ];
            let adm = TransformAdmission::horizontal_only(
                TransformId::from_registered(6372),
                SupportRef::from_digest(Digest::hash(b"mexico-corridor")),
                50,
                Digest::hash(b"controls"),
            );
            let mut max_lon_err = 0_i32;
            let mut max_lat_err = 0_i32;
            for &(name, lon_e7, lat_e7, e_mm, n_mm) in pts {
                // EPSG:6372 axis order is NorthEast (northing first, easting second).
                registry.stage_raw(raw_obj, name, q(n_mm, 1_000), q(e_mm, 1_000));
                let src = ProjectedSourcePoint::new(raw_obj, name, crs_def, Some(epoch));
                let rcpt = registry
                    .transform_projected(&src, &adm)
                    .expect("inverse CRS");
                let dl = (rcpt.normalized().lon_e7() - lon_e7).abs();
                let dp = (rcpt.normalized().lat_e7() - lat_e7).abs();
                assert!(
                    dl <= 1 && dp <= 1,
                    "{name}: CRS round-trip exceeded 1 E7 quantization bound: dlon={dl}, dlat={dp}"
                );
                if dl > max_lon_err {
                    max_lon_err = dl;
                }
                if dp > max_lat_err {
                    max_lat_err = dp;
                }
            }

            let actual_canonical = [
                format!("short_ton_kg_exact_roundtrips={exact_rt_count}"),
                format!("short_ton_kg_quantized_max_err_num={max_quant_err}"),
                format!("crs_roundtrip_points={}", pts.len()),
                format!("crs_roundtrip_max_lon_e7_err={max_lon_err}"),
                format!("crs_roundtrip_max_lat_e7_err={max_lat_err}"),
                "crs_quantization_bound_e7=1".to_owned(),
            ]
            .join("\n");

            CaseOutcome {
                actual_canonical,
                observed_refusal_codes: Vec::new(),
            }
        });
    }
}
