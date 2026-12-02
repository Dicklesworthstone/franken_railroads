//! BD-0012.4 (PO-NET-20 core contract) integration tests through the public
//! `frr_core::crs` API, and the kill targets of the §39.6 mutants
//! `mut-crs-geographic-tag-only`, `mut-crs-axis-swap`,
//! `mut-crs-unit-substitution` and `mut-crs-z-datum-inference`
//! (`crates/frr-harness/mutations/registry.toml`).
//!
//! All control expectations are hand-pinned literals from §32.5 (EPSG:6372
//! Mexico ITRF2008 / LCC and SRC-US-014 US survey foot factor `1200/3937`),
//! never computed by the code under test.

use std::collections::BTreeMap;

use frr_core::Digest;
use frr_core::crs::{
    AdmissionCheckError, CoordinateEpoch, CrsFault, CrsWireError, DirectGeoError, ElevationSample,
    ForwardControlPoint, FrameId, GeoPoint, GeoPointError, GradeOutcome, GradeUnresolvedReason,
    Height, HeightReference, HorizontalFrame, HorizontalTransformReceipt, LinearReferenceValue,
    LinearUnit, LrsRouteRef, MAX_LAT_E7, MAX_LON_E7, MilepostEquationSide, MilepostQuery,
    ProjectedAxisOrder, ProjectedCrsSpec, ProjectedSourcePoint, RawZOrdinate, RealizationId,
    SourceCrsDeclaration, SourceCrsKind, SupportRef, TransformAdmission, TransformId,
    TransformRegistry, VerticalDatumId, VerticalEvidence, admit_height_from_z, derive_grade,
    verify_transform_admission,
};
use frr_core::quantity::{Mm, Rational};

fn q(num: i128, den: u128) -> Rational {
    Rational::new(num, den).expect("nonzero rational denominator")
}

/// Offline test-only EPSG:6372 (Mexico ITRF2008 / LCC, GRS 1980) fixture
/// implementing `TransformRegistry`. Delegates staging validation and
/// axis/unit decoding to `frr_core::crs::ProjectedCrsSpec`.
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

    /// EPSG Guidance Note 7-2 Lambert Conic Conformal (2SP) inverse for
    /// EPSG:6372: GRS 1980 (`a = 6_378_137 m`, `1/f = 298.257222101`),
    /// false origin 12° N, 102° W, standard parallels 17.5° N and 29.5° N,
    /// false easting 2,500,000 m, false northing 0 m.
    fn inverse_epsg_6372(easting_m: f64, northing_m: f64) -> (i32, i32) {
        let a = 6_378_137.0_f64;
        let inv_f = 298.257_222_101_f64;
        let f = 1.0 / inv_f;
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
        for _ in 0..12 {
            let s = e * phi.sin();
            phi = std::f64::consts::FRAC_PI_2
                - 2.0 * (t_p * ((1.0 - s) / (1.0 + s)).powf(e / 2.0)).atan();
        }

        let lon_e7 = (lam.to_degrees() * 1e7).round() as i32;
        let lat_e7 = (phi.to_degrees() * 1e7).round() as i32;
        (lon_e7, lat_e7)
    }

    fn rational_to_f64(value: Rational) -> f64 {
        (value.num as f64) / (value.den.get() as f64)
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
        let (lon_e7, lat_e7) = Self::inverse_epsg_6372(
            Self::rational_to_f64(en.easting_m()),
            Self::rational_to_f64(en.northing_m()),
        );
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
    .with_authority_note("Inferred EPSG:6372 from SRC-MX-001 LCC parameters")
}

mod crs {
    use super::*;

    /// BD-0012.4 test 1 (`crs::geopoint_range`): `GeoPoint` accepts valid angular
    /// bounds and refuses `|lat_e7| > 900_000_000` and `|lon_e7| > 1_800_000_000`
    /// across constructor, serde and binary wire decode.
    #[test]
    fn geopoint_range() {
        let min_corner =
            GeoPoint::new(-MAX_LON_E7, -MAX_LAT_E7, HorizontalFrame::Wgs84, None, None)
                .expect("exact lower angular bounds are valid");
        let max_corner = GeoPoint::new(
            MAX_LON_E7,
            MAX_LAT_E7,
            HorizontalFrame::Nad83_2011,
            Some(RealizationId::from_registered(11)),
            Some(CoordinateEpoch::new(2_010_000)),
        )
        .expect("exact upper angular bounds are valid");
        assert_eq!(min_corner.lon_e7(), -1_800_000_000);
        assert_eq!(min_corner.lat_e7(), -900_000_000);
        assert_eq!(max_corner.lon_e7(), 1_800_000_000);
        assert_eq!(max_corner.lat_e7(), 900_000_000);

        // Out-of-range latitudes refused.
        for bad_lat in [900_000_001, -900_000_001, i32::MAX, i32::MIN] {
            assert_eq!(
                GeoPoint::new(0, bad_lat, HorizontalFrame::Wgs84, None, None),
                Err(GeoPointError::LatitudeOutOfRange(bad_lat)),
                "lat_e7={bad_lat} must be refused"
            );
        }

        // Out-of-range longitudes refused.
        for bad_lon in [1_800_000_001, -1_800_000_001, i32::MAX, i32::MIN] {
            assert_eq!(
                GeoPoint::new(bad_lon, 0, HorizontalFrame::Wgs84, None, None),
                Err(GeoPointError::LongitudeOutOfRange(bad_lon)),
                "lon_e7={bad_lon} must be refused"
            );
        }

        // Canonical binary and JSON wire boundaries also reject out-of-range ordinates.
        let bytes = max_corner.to_bytes();
        assert_eq!(GeoPoint::from_bytes(&bytes), Ok(max_corner));
        let mut bad_bytes = bytes;
        bad_bytes[4..8].copy_from_slice(&(900_000_001_i32).to_be_bytes());
        assert_eq!(
            GeoPoint::from_bytes(&bad_bytes),
            Err(CrsWireError::GeoPoint(GeoPointError::LatitudeOutOfRange(
                900_000_001
            )))
        );

        let json = serde_json::to_string(&max_corner).expect("serialize GeoPoint");
        assert_eq!(
            serde_json::from_str::<GeoPoint>(&json).expect("deserialize valid GeoPoint"),
            max_corner
        );
        let bad_json = r#"{"lon_e7":1800000001,"lat_e7":0,"frame":"Wgs84","realization":null,"coordinate_epoch":null}"#;
        assert!(
            serde_json::from_str::<GeoPoint>(bad_json).is_err(),
            "serde must refuse out-of-range longitude"
        );
        eprintln!(
            "crs::geopoint_range: angular E7 bounds enforced on constructor, binary and JSON"
        );
    }

    /// BD-0012.4 test 2 (`crs::unregistered_refuses`): an `Unregistered` frame
    /// preserves raw values in staging while quantitative joins and distances refuse;
    /// unknown projections and missing required epochs also remain staged and refuse.
    #[test]
    fn unregistered_refuses() {
        let raw_a = GeoPoint::new(
            -991_332_000,
            194_326_000,
            HorizontalFrame::Unregistered,
            None,
            None,
        )
        .expect("Unregistered point preserves raw angular value in staging");
        let raw_b = GeoPoint::new(
            -991_330_000,
            194_328_000,
            HorizontalFrame::Unregistered,
            None,
            None,
        )
        .expect("Unregistered point preserves raw angular value in staging");
        let wgs_pt = GeoPoint::new(
            -991_332_000,
            194_326_000,
            HorizontalFrame::Wgs84,
            None,
            None,
        )
        .expect("valid WGS84 point");

        assert_eq!(raw_a.lon_e7(), -991_332_000);
        assert_eq!(raw_a.lat_e7(), 194_326_000);
        assert_eq!(raw_a.frame(), HorizontalFrame::Unregistered);

        assert_eq!(
            raw_a.check_join_with(&raw_b),
            Err(CrsFault::UnregisteredFrame)
        );
        assert_eq!(
            raw_a.checked_e7_span(&raw_b),
            Err(CrsFault::UnregisteredFrame)
        );
        assert_eq!(
            raw_a.check_join_with(&wgs_pt),
            Err(CrsFault::UnregisteredFrame)
        );
        assert_eq!(
            wgs_pt.checked_e7_span(&raw_b),
            Err(CrsFault::UnregisteredFrame)
        );

        // Staged ProjectedSourcePoint preserves raw object, locator, CRS digest and epoch
        // when frame is Unregistered, projection is unknown, or required epoch is absent.
        let mut registry = Epsg6372FixtureRegistry::new();
        let spec_6372 = epsg_6372_spec();
        let spec_6372_crs = spec_6372.crs_definition();
        let raw_obj = Digest::hash(b"source-object-staging");
        registry.register_spec(spec_6372);
        registry.stage_raw(
            raw_obj,
            "feat:42/v:0",
            Rational::from_integer(0),
            Rational::from_integer(2_500_000),
        );

        let unreg_crs = Digest::hash(b"unknown-datum-lcc");
        let unreg_spec = ProjectedCrsSpec::new(
            unreg_crs,
            HorizontalFrame::Unregistered,
            None,
            false,
            ProjectedAxisOrder::NorthEast,
            LinearUnit::Metre,
        );
        registry.register_spec(unreg_spec);

        let admission = TransformAdmission::horizontal_only(
            TransformId::from_registered(6372),
            SupportRef::from_digest(Digest::hash(b"mx-support")),
            50,
            Digest::hash(b"controls"),
        );

        let staged_unreg = ProjectedSourcePoint::new(raw_obj, "feat:42/v:0", unreg_crs, None);
        assert_eq!(
            registry.transform_projected(&staged_unreg, &admission),
            Err(CrsFault::UnregisteredFrame)
        );
        assert_eq!(staged_unreg.raw_object(), raw_obj);
        assert_eq!(staged_unreg.ordinate_locator(), "feat:42/v:0");
        assert_eq!(staged_unreg.crs_definition(), unreg_crs);

        let unknown_crs = Digest::hash(b"never-registered-projection");
        let staged_unknown = ProjectedSourcePoint::new(
            raw_obj,
            "feat:42/v:0",
            unknown_crs,
            Some(CoordinateEpoch::new(2_010_000)),
        );
        assert_eq!(
            registry.transform_projected(&staged_unknown, &admission),
            Err(CrsFault::UnknownProjection)
        );
        assert_eq!(staged_unknown.crs_definition(), unknown_crs);

        let staged_no_epoch =
            ProjectedSourcePoint::new(raw_obj, "feat:42/v:0", spec_6372_crs, None);
        assert_eq!(
            registry.transform_projected(&staged_no_epoch, &admission),
            Err(CrsFault::MissingEpoch)
        );
        assert_eq!(staged_no_epoch.coordinate_epoch(), None);

        // Dynamic ITRF2008 angular points without a coordinate epoch also refuse joins.
        let itrf_no_epoch = GeoPoint::new(
            -1_020_000_000,
            120_000_000,
            HorizontalFrame::Itrf2008,
            None,
            None,
        )
        .expect("valid angular coordinates");
        let itrf_with_epoch = GeoPoint::new(
            -1_020_000_000,
            120_000_000,
            HorizontalFrame::Itrf2008,
            None,
            Some(CoordinateEpoch::new(2_010_000)),
        )
        .expect("valid angular coordinates");
        assert_eq!(
            itrf_no_epoch.check_join_with(&itrf_with_epoch),
            Err(CrsFault::MissingEpoch)
        );
        eprintln!(
            "crs::unregistered_refuses: Unregistered, unknown projection and missing epoch stay staged and refuse"
        );
    }

    /// BD-0012.4 test 3 (`crs::datum_mix_fault`): mixing NAD83(CSRS) with Mexican
    /// ITRF2008 without a registered transform yields `CrsFault::DatumMixWithoutTransform`
    /// (which BD-0014 maps to RC-106).
    #[test]
    fn datum_mix_fault() {
        let canadian = GeoPoint::new(
            -793_832_000,
            436_532_000,
            HorizontalFrame::Nad83Csrs,
            Some(RealizationId::from_registered(7)),
            Some(CoordinateEpoch::new(2_010_000)),
        )
        .expect("valid NAD83(CSRS) point");
        let mexican = GeoPoint::new(
            -1_020_000_000,
            120_000_000,
            HorizontalFrame::Itrf2008,
            Some(RealizationId::from_registered(6372)),
            Some(CoordinateEpoch::new(2_010_000)),
        )
        .expect("valid ITRF2008 point");

        assert_eq!(
            canadian.check_join_with(&mexican),
            Err(CrsFault::DatumMixWithoutTransform)
        );
        assert_eq!(
            mexican.check_join_with(&canadian),
            Err(CrsFault::DatumMixWithoutTransform)
        );
        assert_eq!(
            canadian.checked_e7_span(&mexican),
            Err(CrsFault::DatumMixWithoutTransform)
        );

        // Distinct registered custom frames and mismatched dynamic epochs also refuse.
        let other_a = GeoPoint::new(
            0,
            0,
            HorizontalFrame::OtherRegistered(FrameId::from_registered(101)),
            None,
            None,
        )
        .unwrap();
        let other_b = GeoPoint::new(
            0,
            0,
            HorizontalFrame::OtherRegistered(FrameId::from_registered(102)),
            None,
            None,
        )
        .unwrap();
        assert_eq!(
            other_a.check_join_with(&other_b),
            Err(CrsFault::DatumMixWithoutTransform)
        );

        let mexican_2020 = GeoPoint::new(
            -1_020_000_000,
            120_000_000,
            HorizontalFrame::Itrf2008,
            Some(RealizationId::from_registered(6372)),
            Some(CoordinateEpoch::new(2_020_000)),
        )
        .unwrap();
        assert_eq!(
            mexican.check_join_with(&mexican_2020),
            Err(CrsFault::DatumMixWithoutTransform)
        );

        // Positive controls: same frame & epoch join cleanly, and an admitted
        // receipt normalizing into the matching frame also joins cleanly.
        let mexican_second = GeoPoint::new(
            -990_000_000,
            195_000_000,
            HorizontalFrame::Itrf2008,
            Some(RealizationId::from_registered(6372)),
            Some(CoordinateEpoch::new(2_010_000)),
        )
        .unwrap();
        assert_eq!(
            mexican.check_join_with(&mexican_second),
            Ok(HorizontalFrame::Itrf2008)
        );
        assert_eq!(
            mexican.checked_e7_span(&mexican_second),
            Ok((30_000_000, 75_000_000))
        );

        let receipt = HorizontalTransformReceipt::new(
            Digest::hash(b"SRC-MX-001"),
            TransformId::from_registered(6372),
            mexican_second,
        );
        assert_eq!(
            mexican.check_join_with_receipt(&receipt),
            Ok(HorizontalFrame::Itrf2008)
        );
        eprintln!(
            "crs::datum_mix_fault: NAD83(CSRS) vs ITRF2008 without transform refused as DatumMixWithoutTransform"
        );
    }

    /// BD-0012.4 test 4 (`crs::lcc_origin_6372`): EPSG:6372 (Mexico ITRF2008 / LCC)
    /// origin control E 2,500,000 m, N 0 m -> 102° W, 12° N exactly at E7, plus an
    /// independently anchored non-origin control required for admission (PO-NET-20).
    #[test]
    fn lcc_origin_6372() {
        let spec = epsg_6372_spec();
        let spec_crs = spec.crs_definition();
        let spec_realization = spec.realization();
        let raw_obj = Digest::hash(b"SRC-MX-001:control-fixture");
        let epoch = CoordinateEpoch::new(2_010_000);

        let mut registry = Epsg6372FixtureRegistry::new();
        registry.register_spec(spec);
        // EPSG:6372 axes are northing then easting (NorthEast), in metres.
        // False origin: N = 0 m, E = 2_500_000 m -> 102° W, 12° N exactly at E7.
        registry.stage_raw(
            raw_obj,
            "origin",
            Rational::from_integer(0),
            Rational::from_integer(2_500_000),
        );
        // Independent non-origin control at 99° W, 19.5° N (GRS 1980 LCC 2SP):
        // N = 836_780.072 m, E = 2_813_952.218 m.
        registry.stage_raw(
            raw_obj,
            "non-origin-99W-19.5N",
            q(836_780_072, 1_000),
            q(2_813_952_218, 1_000),
        );

        let origin_source = ProjectedSourcePoint::new(raw_obj, "origin", spec_crs, Some(epoch));
        let non_origin_source =
            ProjectedSourcePoint::new(raw_obj, "non-origin-99W-19.5N", spec_crs, Some(epoch));

        let expected_origin = GeoPoint::new(
            -1_020_000_000,
            120_000_000,
            HorizontalFrame::Itrf2008,
            spec_realization,
            Some(epoch),
        )
        .unwrap();
        let expected_non_origin = GeoPoint::new(
            -990_000_000,
            195_000_000,
            HorizontalFrame::Itrf2008,
            spec_realization,
            Some(epoch),
        )
        .unwrap();

        let origin_ctrl = ForwardControlPoint::new(
            "EPSG:6372 false origin (E 2,500,000 m, N 0 m)",
            true,
            origin_source.clone(),
            expected_origin,
            0,
        );
        let non_origin_ctrl = ForwardControlPoint::new(
            "EPSG:6372 independent non-origin (99° W, 19.5° N)",
            false,
            non_origin_source,
            expected_non_origin,
            0,
        );

        let origin_only = [origin_ctrl.clone()];
        let origin_only_admission = TransformAdmission::horizontal_only(
            TransformId::from_registered(6372),
            SupportRef::from_digest(Digest::hash(b"mexico-bbox")),
            50,
            ForwardControlPoint::canonical_controls_digest(&origin_only),
        );
        assert_eq!(
            verify_transform_admission(&registry, &origin_only_admission, &origin_only),
            Err(AdmissionCheckError::MissingNonOriginControl),
            "PO-NET-20 requires a second independently anchored non-origin control"
        );

        let controls = [origin_ctrl, non_origin_ctrl];
        let controls_digest = ForwardControlPoint::canonical_controls_digest(&controls);
        let admission = TransformAdmission::horizontal_only(
            TransformId::from_registered(6372),
            SupportRef::from_digest(Digest::hash(b"mexico-bbox")),
            50,
            controls_digest,
        );
        assert!(admission.vertical().is_none());
        assert!(admission.within_budget(Mm::new(2_000)));
        assert!(!admission.within_budget(Mm::new(10)));

        let report = verify_transform_admission(&registry, &admission, &controls)
            .expect("EPSG:6372 origin + non-origin controls must verify");
        assert_eq!(report.checked_count(), 2);
        assert!(report.has_non_origin_control());
        assert_eq!(report.controls_digest(), controls_digest);

        let receipt = registry
            .transform_projected(&origin_source, &admission)
            .expect("origin transform must succeed");
        assert_eq!(receipt.source_crs(), spec_crs);
        assert_eq!(receipt.admission(), TransformId::from_registered(6372));
        assert_eq!(receipt.normalized(), expected_origin);
        assert_eq!(receipt.normalized().lon_e7(), -1_020_000_000);
        assert_eq!(receipt.normalized().lat_e7(), 120_000_000);
        eprintln!(
            "crs::lcc_origin_6372: origin (E 2500000, N 0) -> (-1020000000, 120000000) and non-origin verified"
        );
    }

    /// BD-0012.4 test 5a (`crs::plant_geographic_tag_only`): kills
    /// `mut-crs-geographic-tag-only` (decoding projected metres as geographic degrees).
    #[test]
    fn plant_geographic_tag_only() {
        let epoch = Some(CoordinateEpoch::new(2_010_000));

        // Positive control: a genuinely geographic declaration decodes degrees to E7.
        let geo_decl = SourceCrsDeclaration::new(
            Digest::hash(b"ITRF2008-geographic"),
            SourceCrsKind::Geographic {
                frame: HorizontalFrame::Itrf2008,
                realization: Some(RealizationId::from_registered(6372)),
                requires_epoch: true,
            },
        );
        let geo_pt = geo_decl
            .decode_geographic(
                Rational::from_integer(-102),
                Rational::from_integer(12),
                epoch,
            )
            .expect("geographic CRS must decode valid angular degrees");
        assert_eq!(geo_pt.lon_e7(), -1_020_000_000);
        assert_eq!(geo_pt.lat_e7(), 120_000_000);

        // Negative guard: a projected declaration MUST refuse direct geographic decode,
        // even when numeric metre values fall inside [-180, 180] x [-90, 90].
        let proj_spec = epsg_6372_spec();
        let proj_decl = SourceCrsDeclaration::new(
            proj_spec.crs_definition(),
            SourceCrsKind::Projected(proj_spec),
        );
        let refused = proj_decl.decode_geographic(
            Rational::from_integer(12),
            Rational::from_integer(-102),
            epoch,
        );
        assert_eq!(
            refused,
            Err(DirectGeoError::Fault(CrsFault::UnknownProjection)),
            "projected metres must never be decoded directly as geographic degrees"
        );
        eprintln!(
            "crs::plant_geographic_tag_only: projected metres refused direct geographic decode"
        );
    }

    /// BD-0012.4 test 5b (`crs::plant_axis_swap`): kills `mut-crs-axis-swap`
    /// (easting/northing axis order swapped).
    #[test]
    fn plant_axis_swap() {
        // EPSG:6372 declares axes Northing then Easting: raw (N=0, E=2_500_000) -> (E=2_500_000, N=0).
        let (e_ne, n_ne) = ProjectedAxisOrder::NorthEast
            .to_easting_northing(Rational::from_integer(0), Rational::from_integer(2_500_000));
        assert_eq!(e_ne, Rational::from_integer(2_500_000));
        assert_eq!(n_ne, Rational::from_integer(0));

        // EastNorth preserves (E, N).
        let (e_en, n_en) = ProjectedAxisOrder::EastNorth
            .to_easting_northing(Rational::from_integer(2_500_000), Rational::from_integer(0));
        assert_eq!(e_en, Rational::from_integer(2_500_000));
        assert_eq!(n_en, Rational::from_integer(0));

        // Spec-level decode in US survey feet (orthogonal to Metre unit-substitution mutant):
        // EastNorth raw (3_937_000 ft, 0 ft) -> E = 1_200_000 m, N = 0 m.
        let epsg_2264_spec = ProjectedCrsSpec::new(
            Digest::hash(b"SRC-US-014:EPSG:2264:us-ft:EN"),
            HorizontalFrame::Nad83_2011,
            None,
            false,
            ProjectedAxisOrder::EastNorth,
            LinearUnit::UsSurveyFoot,
        )
        .with_authority_note("SRC-US-014 EPSG:2264 US survey feet");
        let en = epsg_2264_spec
            .decode_to_east_north_metres(
                Rational::from_integer(3_937_000),
                Rational::from_integer(0),
            )
            .expect("exact US survey foot decode");
        assert_eq!(en.easting_m(), Rational::from_integer(1_200_000));
        assert_eq!(en.northing_m(), Rational::from_integer(0));
        eprintln!("crs::plant_axis_swap: NorthEast and EastNorth axis ordering preserved");
    }

    /// BD-0012.4 test 5c (`crs::plant_unit_substitution`): kills
    /// `mut-crs-unit-substitution` (metre read as US survey foot, factor `1200/3937` m/ft).
    #[test]
    fn plant_unit_substitution() {
        // Exact hand-pinned factors: Metre = 1/1, US survey foot = 1200/3937.
        assert_eq!(
            LinearUnit::Metre.metres_per_unit(),
            Rational::from_integer(1)
        );
        assert_eq!(LinearUnit::UsSurveyFoot.metres_per_unit(), q(1_200, 3_937));

        assert_eq!(
            LinearUnit::Metre.to_metres(Rational::from_integer(2_500_000)),
            Ok(Rational::from_integer(2_500_000))
        );
        // SRC-US-014 (EPSG:2264) exact US survey foot conversion: 3_937_000 ft == 1_200_000 m.
        assert_eq!(
            LinearUnit::UsSurveyFoot.to_metres(Rational::from_integer(3_937_000)),
            Ok(Rational::from_integer(1_200_000))
        );

        // Symmetric coordinate pair through ProjectedCrsSpec::decode_to_east_north_metres
        // (orthogonal to axis-swap) must preserve exact metre magnitude.
        let spec = epsg_6372_spec();
        let en = spec
            .decode_to_east_north_metres(
                Rational::from_integer(2_500_000),
                Rational::from_integer(2_500_000),
            )
            .expect("exact metre decode");
        assert_eq!(en.easting_m(), Rational::from_integer(2_500_000));
        assert_eq!(en.northing_m(), Rational::from_integer(2_500_000));
        eprintln!(
            "crs::plant_unit_substitution: Metre (1/1) and US survey foot (1200/3937) kept distinct"
        );
    }

    /// BD-0012.4 test 5d (`crs::plant_z_datum_inference`): kills
    /// `mut-crs-z-datum-inference` (vertical datum inferred from a bare Z ordinate).
    #[test]
    fn plant_z_datum_inference() {
        let raw_obj = Digest::hash(b"SRC-MX-001:3d-linestring");
        let raw_z = RawZOrdinate::new(2_240_000, raw_obj, "feat:7/v:3/z");
        assert_eq!(raw_z.mm(), 2_240_000);
        assert_eq!(raw_z.source_object(), raw_obj);
        assert_eq!(raw_z.locator(), "feat:7/v:3/z");

        let horiz_only_admission = TransformAdmission::horizontal_only(
            TransformId::from_registered(6372),
            SupportRef::from_digest(Digest::hash(b"mx-support")),
            50,
            Digest::hash(b"controls"),
        );
        assert_eq!(
            admit_height_from_z(&raw_z, &horiz_only_admission, None),
            None,
            "bare Z ordinate without vertical evidence must stay in source object"
        );

        let v_tx = TransformId::from_registered(5703);
        let full_admission = TransformAdmission::new(
            TransformId::from_registered(6372),
            Some(v_tx),
            SupportRef::from_digest(Digest::hash(b"mx-support")),
            50,
            Digest::hash(b"controls"),
        );
        assert_eq!(
            admit_height_from_z(&raw_z, &full_admission, None),
            None,
            "vertical admission without VerticalEvidence must still refuse Z inference"
        );

        // Positive control: explicit matching VerticalEvidence + vertical admission promotes Z.
        let evidence = VerticalEvidence::new(
            VerticalDatumId::from_registered(5703),
            HeightReference::Orthometric,
            v_tx,
            Digest::hash(b"GEOID18-grid"),
            25,
        );
        let admitted = admit_height_from_z(&raw_z, &full_admission, Some(&evidence))
            .expect("evidenced Z ordinate promotes to Height");
        assert_eq!(
            admitted,
            Height::new(
                2_240_000,
                VerticalDatumId::from_registered(5703),
                HeightReference::Orthometric,
            )
        );
        eprintln!(
            "crs::plant_z_datum_inference: bare Z without vertical evidence stays in source object"
        );
    }

    /// BD-0012.4 test 6 (`crs::height_no_vertical`): a `Height` without vertical
    /// evidence leaves grade `Unresolved`; a horizontal receipt never fills `vertical`;
    /// mismatched vertical datums or references break the profile.
    #[test]
    fn height_no_vertical() {
        let pt_a = GeoPoint::new(
            -1_020_000_000,
            120_000_000,
            HorizontalFrame::Itrf2008,
            None,
            Some(CoordinateEpoch::new(2_010_000)),
        )
        .unwrap();
        let pt_b = GeoPoint::new(
            -1_019_991_000,
            120_000_000,
            HorizontalFrame::Itrf2008,
            None,
            Some(CoordinateEpoch::new(2_010_000)),
        )
        .unwrap();
        let crs_def = Digest::hash(b"SRC-MX-001");
        let h_tx = TransformId::from_registered(6372);
        let receipt_a = HorizontalTransformReceipt::new(crs_def, h_tx, pt_a);
        let receipt_b = HorizontalTransformReceipt::new(crs_def, h_tx, pt_b);

        let horiz_only = TransformAdmission::horizontal_only(
            h_tx,
            SupportRef::from_digest(Digest::hash(b"corridor")),
            50,
            Digest::hash(b"controls"),
        );
        assert_eq!(horiz_only.vertical(), None);

        // 2 m height difference over 100 m run would be a spurious 2% grade
        // (above Shortline-1's 1.2% ruling grade) if computed without vertical evidence.
        let datum_1 = VerticalDatumId::from_registered(5703);
        let datum_2 = VerticalDatumId::from_registered(6647);
        let h_start = Height::new(100_000, datum_1, HeightReference::Orthometric);
        let h_end = Height::new(102_000, datum_1, HeightReference::Orthometric);

        let unevidenced_a = ElevationSample::with_unevidenced_height(receipt_a, h_start);
        let unevidenced_b = ElevationSample::with_unevidenced_height(receipt_b, h_end);
        assert_eq!(
            derive_grade(
                &unevidenced_a,
                &unevidenced_b,
                Mm::new(100_000),
                &horiz_only
            ),
            GradeOutcome::Unresolved(GradeUnresolvedReason::MissingVerticalEvidence)
        );

        // Even when samples carry VerticalEvidence, a horizontal-only TransformAdmission
        // never supplies vertical admission.
        let v_tx = TransformId::from_registered(9001);
        let ev_1 = VerticalEvidence::new(
            datum_1,
            HeightReference::Orthometric,
            v_tx,
            Digest::hash(b"dem-vintage-1"),
            20,
        );
        let evidenced_a = ElevationSample::with_evidenced_height(receipt_a, h_start, ev_1);
        let evidenced_b = ElevationSample::with_evidenced_height(receipt_b, h_end, ev_1);
        assert_eq!(
            derive_grade(&evidenced_a, &evidenced_b, Mm::new(100_000), &horiz_only),
            GradeOutcome::Unresolved(GradeUnresolvedReason::MissingVerticalEvidence)
        );

        // With an admitted vertical transform, mismatched vertical datums or height
        // references leave grade Unresolved (profile breaks at seam).
        let with_vertical = TransformAdmission::new(
            h_tx,
            Some(v_tx),
            SupportRef::from_digest(Digest::hash(b"corridor")),
            50,
            Digest::hash(b"controls"),
        );
        let ev_2 = VerticalEvidence::new(
            datum_2,
            HeightReference::Orthometric,
            v_tx,
            Digest::hash(b"dem-vintage-2"),
            20,
        );
        let other_datum_b = ElevationSample::with_evidenced_height(
            receipt_b,
            Height::new(102_000, datum_2, HeightReference::Orthometric),
            ev_2,
        );
        assert_eq!(
            derive_grade(
                &evidenced_a,
                &other_datum_b,
                Mm::new(100_000),
                &with_vertical
            ),
            GradeOutcome::Unresolved(GradeUnresolvedReason::VerticalDatumMismatch {
                start: datum_1,
                end: datum_2,
            })
        );

        let ev_ellip = VerticalEvidence::new(
            datum_1,
            HeightReference::Ellipsoidal,
            v_tx,
            Digest::hash(b"dem-vintage-1"),
            20,
        );
        let ellip_b = ElevationSample::with_evidenced_height(
            receipt_b,
            Height::new(101_200, datum_1, HeightReference::Ellipsoidal),
            ev_ellip,
        );
        assert_eq!(
            derive_grade(&evidenced_a, &ellip_b, Mm::new(100_000), &with_vertical),
            GradeOutcome::Unresolved(GradeUnresolvedReason::HeightReferenceMismatch {
                start: HeightReference::Orthometric,
                end: HeightReference::Ellipsoidal,
            })
        );

        // Missing heights leave grade Unresolved.
        let no_h_a = ElevationSample::horizontal_only(receipt_a);
        let no_h_b = ElevationSample::horizontal_only(receipt_b);
        assert_eq!(
            derive_grade(&no_h_a, &no_h_b, Mm::new(100_000), &with_vertical),
            GradeOutcome::Unresolved(GradeUnresolvedReason::MissingHeight)
        );

        // Positive control: consistent vertical datum, reference, evidence and
        // admitted vertical transform compute exact 1.2% ruling grade (1200 / 100000 = 3/250).
        let rise_b = ElevationSample::with_evidenced_height(
            receipt_b,
            Height::new(101_200, datum_1, HeightReference::Orthometric),
            ev_1,
        );
        assert_eq!(
            derive_grade(&evidenced_a, &rise_b, Mm::new(100_000), &with_vertical),
            GradeOutcome::Resolved(q(3, 250))
        );
        eprintln!(
            "crs::height_no_vertical: unevidenced/horizontal-only/mismatched vertical leaves grade Unresolved"
        );
    }

    /// BD-0012.4 test 7 (`crs::milepost_query_roundtrip`): canonical encoding
    /// round-trips `MilepostQuery` and keeps `Back` and `Ahead` equation sides distinct.
    #[test]
    fn milepost_query_roundtrip() {
        let route = LrsRouteRef::from_digest(Digest::hash(b"carrier-subdiv-mainline"));
        let revision = Digest::hash(b"route-vintage-2026-q4");
        let marker = LinearReferenceValue::new("MP-142", -500_000);

        let q_none = MilepostQuery::new(route, revision, marker.clone(), None);
        let q_back = MilepostQuery::new(
            route,
            revision,
            marker.clone(),
            Some(MilepostEquationSide::Back),
        );
        let q_ahead =
            MilepostQuery::new(route, revision, marker, Some(MilepostEquationSide::Ahead));

        assert_ne!(q_back, q_ahead);
        assert_ne!(q_none, q_back);
        assert_ne!(q_none, q_ahead);

        let b_none = q_none.to_bytes();
        let b_back = q_back.to_bytes();
        let b_ahead = q_ahead.to_bytes();

        // Hand-pinned wire layout: 32 (route) + 32 (rev) + 8 (len=6) + 6 ("MP-142") + 8 (offset) + 1 (side) = 87.
        assert_eq!(b_none.len(), 87);
        assert_eq!(b_back.len(), 87);
        assert_eq!(b_ahead.len(), 87);
        assert_eq!(b_none[86], 0);
        assert_eq!(b_back[86], 1);
        assert_eq!(b_ahead[86], 2);
        assert_eq!(&b_back[78..86], &(-500_000_i64).to_be_bytes());
        assert_ne!(b_back, b_ahead);
        assert_ne!(b_none, b_back);
        assert_ne!(b_none, b_ahead);

        assert_eq!(MilepostQuery::from_bytes(&b_none), Ok(q_none.clone()));
        assert_eq!(MilepostQuery::from_bytes(&b_back), Ok(q_back.clone()));
        assert_eq!(MilepostQuery::from_bytes(&b_ahead), Ok(q_ahead.clone()));

        // Malformed wire encodings refused.
        assert!(matches!(
            MilepostQuery::from_bytes(&b_back[..86]),
            Err(CrsWireError::Length { .. })
        ));
        let mut trailing = b_back.clone();
        trailing.push(0);
        assert!(matches!(
            MilepostQuery::from_bytes(&trailing),
            Err(CrsWireError::Length { .. })
        ));
        let mut bad_tag = b_back.clone();
        bad_tag[86] = 3;
        assert_eq!(
            MilepostQuery::from_bytes(&bad_tag),
            Err(CrsWireError::UnknownTag {
                kind: "MilepostEquationSide",
                tag: 3,
            })
        );
        let mut bad_utf8 = b_back;
        bad_utf8[72] = 0xff;
        assert_eq!(
            MilepostQuery::from_bytes(&bad_utf8),
            Err(CrsWireError::InvalidUtf8)
        );

        // JSON serde round-trip preserves Back vs Ahead distinctly.
        let j_back = serde_json::to_string(&q_back).expect("serialize Back MilepostQuery");
        let j_ahead = serde_json::to_string(&q_ahead).expect("serialize Ahead MilepostQuery");
        assert_ne!(j_back, j_ahead);
        assert_eq!(
            serde_json::from_str::<MilepostQuery>(&j_back).unwrap(),
            q_back
        );
        assert_eq!(
            serde_json::from_str::<MilepostQuery>(&j_ahead).unwrap(),
            q_ahead
        );
        eprintln!(
            "crs::milepost_query_roundtrip: canonical wire and JSON round-trip keep Back and Ahead distinct"
        );
    }
}
