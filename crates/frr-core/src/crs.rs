//! Coordinate reference systems, elevation evidence and linear references (BD-0012.4, §32.5).
//!
//! Every angular coordinate carries its [`HorizontalFrame`]. Projected source
//! ordinates stage through [`ProjectedSourcePoint`] and enter [`GeoPoint`] only
//! through a registered [`TransformRegistry`] and [`TransformAdmission`] verified
//! against independent forward controls. Vertical elevation without admitted
//! vertical reference evidence leaves grade unresolved; a horizontal receipt
//! never supplies vertical datum evidence.
//!
//! `GeoPoint` holds angular E7 coordinates only and cannot accept staged
//! projected records or raw projected metres:
//!
//! ```compile_fail,E0308
//! use frr_core::Digest;
//! use frr_core::crs::{GeoPoint, ProjectedSourcePoint};
//! fn join_target(_: GeoPoint) {}
//! let staged = ProjectedSourcePoint::new(
//!     Digest::from_bytes([1; 32]),
//!     "feat:1/v:0",
//!     Digest::from_bytes([2; 32]),
//!     None,
//! );
//! join_target(staged);
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::crs::{EastNorthMetres, GeoPoint};
//! use frr_core::quantity::Rational;
//! fn join_target(_: GeoPoint) {}
//! let projected = EastNorthMetres::new(
//!     Rational::from_integer(2_500_000),
//!     Rational::from_integer(0),
//! );
//! join_target(projected);
//! ```
//!
//! A horizontal transform receipt never stands in for a vertical [`Height`],
//! and horizontal frame ids cannot be substituted for vertical datum ids:
//!
//! ```compile_fail,E0308
//! use frr_core::Digest;
//! use frr_core::crs::{
//!     GeoPoint, Height, HorizontalFrame, HorizontalTransformReceipt, TransformId,
//! };
//! fn elevation(_: Height) {}
//! let pt = GeoPoint::new(-1_020_000_000, 120_000_000, HorizontalFrame::Itrf2008, None, None).unwrap();
//! let receipt = HorizontalTransformReceipt::new(
//!     Digest::from_bytes([3; 32]),
//!     TransformId::from_registered(1),
//!     pt,
//! );
//! elevation(receipt);
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::crs::{FrameId, VerticalDatumId};
//! fn vertical(_: VerticalDatumId) {}
//! vertical(FrameId::from_registered(7));
//! ```
//!
//! ```compile_fail,E0308
//! use frr_core::Digest;
//! use frr_core::crs::{LrsRouteRef, SupportRef};
//! fn route(_: LrsRouteRef) {}
//! route(SupportRef::from_digest(Digest::from_bytes([4; 32])));
//! ```
//!
//! Each `compile_fail` case above has a compiling control below that differs
//! only in the argument's type (stable rustdoc does not check error codes):
//!
//! ```
//! use frr_core::Digest;
//! use frr_core::crs::{GeoPoint, HorizontalFrame, ProjectedSourcePoint};
//! fn join_target(_: GeoPoint) {}
//! let _staged = ProjectedSourcePoint::new(
//!     Digest::from_bytes([1; 32]),
//!     "feat:1/v:0",
//!     Digest::from_bytes([2; 32]),
//!     None,
//! );
//! let pt = GeoPoint::new(-1_020_000_000, 120_000_000, HorizontalFrame::Itrf2008, None, None).unwrap();
//! join_target(pt);
//! ```
//!
//! ```
//! use frr_core::crs::{EastNorthMetres, GeoPoint, HorizontalFrame};
//! use frr_core::quantity::Rational;
//! fn join_target(_: GeoPoint) {}
//! let _projected = EastNorthMetres::new(
//!     Rational::from_integer(2_500_000),
//!     Rational::from_integer(0),
//! );
//! let pt = GeoPoint::new(-1_020_000_000, 120_000_000, HorizontalFrame::Itrf2008, None, None).unwrap();
//! join_target(pt);
//! ```
//!
//! ```
//! use frr_core::Digest;
//! use frr_core::crs::{
//!     GeoPoint, Height, HeightReference, HorizontalFrame, HorizontalTransformReceipt, TransformId,
//!     VerticalDatumId,
//! };
//! fn elevation(_: Height) {}
//! let pt = GeoPoint::new(-1_020_000_000, 120_000_000, HorizontalFrame::Itrf2008, None, None).unwrap();
//! let _receipt = HorizontalTransformReceipt::new(
//!     Digest::from_bytes([3; 32]),
//!     TransformId::from_registered(1),
//!     pt,
//! );
//! let h = Height::new(12_000, VerticalDatumId::from_registered(7), HeightReference::Orthometric);
//! elevation(h);
//! ```
//!
//! ```
//! use frr_core::crs::{FrameId, VerticalDatumId};
//! fn vertical(_: VerticalDatumId) {}
//! let _frame = FrameId::from_registered(7);
//! vertical(VerticalDatumId::from_registered(7));
//! ```
//!
//! ```
//! use frr_core::Digest;
//! use frr_core::crs::{LrsRouteRef, SupportRef};
//! fn route(_: LrsRouteRef) {}
//! let _support = SupportRef::from_digest(Digest::from_bytes([4; 32]));
//! route(LrsRouteRef::from_digest(Digest::from_bytes([4; 32])));
//! ```

use crate::digest::{Digest, DigestError};
use crate::quantity::{Mm, QuantityFault, Rational, Rounding};
use core::fmt;
use serde::{Deserialize, Serialize};

/// Maximum magnitude for angular longitude in 1e-7 degrees (180 degrees).
pub const MAX_LON_E7: i32 = 1_800_000_000;
/// Maximum magnitude for angular latitude in 1e-7 degrees (90 degrees).
pub const MAX_LAT_E7: i32 = 900_000_000;

/// Exact E7 scaling factor (10,000,000 units per degree).
const E7_PER_DEGREE: i128 = 10_000_000;

/// Failure to construct or decode a [`GeoPoint`] due to out-of-range angular coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GeoPointError {
    LongitudeOutOfRange(i32),
    LatitudeOutOfRange(i32),
}

impl fmt::Display for GeoPointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LongitudeOutOfRange(lon) => {
                write!(
                    f,
                    "longitude {lon} e-7 deg outside [-{MAX_LON_E7}, {MAX_LON_E7}]"
                )
            }
            Self::LatitudeOutOfRange(lat) => {
                write!(
                    f,
                    "latitude {lat} e-7 deg outside [-{MAX_LAT_E7}, {MAX_LAT_E7}]"
                )
            }
        }
    }
}

impl std::error::Error for GeoPointError {}

/// Canonical wire decoding error for CRS and linear-reference values.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CrsWireError {
    Length { expected: usize, actual: usize },
    LengthOverflow,
    UnknownTag { kind: &'static str, tag: u8 },
    InvalidUtf8,
    Digest(DigestError),
    GeoPoint(GeoPointError),
}

impl fmt::Display for CrsWireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { expected, actual } => {
                write!(f, "CRS wire length {actual}; expected {expected}")
            }
            Self::LengthOverflow => f.write_str("CRS wire length exceeds host usize"),
            Self::UnknownTag { kind, tag } => write!(f, "unknown {kind} tag {tag}"),
            Self::InvalidUtf8 => f.write_str("CRS wire text is not valid UTF-8"),
            Self::Digest(err) => fmt::Display::fmt(err, f),
            Self::GeoPoint(err) => fmt::Display::fmt(err, f),
        }
    }
}

impl std::error::Error for CrsWireError {}

impl From<DigestError> for CrsWireError {
    fn from(value: DigestError) -> Self {
        Self::Digest(value)
    }
}

impl From<GeoPointError> for CrsWireError {
    fn from(value: GeoPointError) -> Self {
        Self::GeoPoint(value)
    }
}

/// Stable CRS refusal faults (HYPOTHESIS type and variant names; BD-0014 maps
/// `DatumMixWithoutTransform` to `RC-106` and registers the remaining three).
///
/// The four variant names are frozen because BD-0014 matches them exhaustively.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum CrsFault {
    UnregisteredFrame,
    UnknownProjection,
    MissingEpoch,
    DatumMixWithoutTransform,
}

impl fmt::Display for CrsFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnregisteredFrame => "horizontal frame is unregistered; coordinate stays staged",
            Self::UnknownProjection => {
                "projected CRS has no admitted inverse transform; coordinate stays staged"
            }
            Self::MissingEpoch => "dynamic horizontal frame requires a declared coordinate epoch",
            Self::DatumMixWithoutTransform => {
                "datum or epoch mix without a registered transform (RC-106)"
            }
        })
    }
}

impl std::error::Error for CrsFault {}

macro_rules! registered_u32_id {
    ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$meta])*
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(u32);

        impl $name {
            pub const fn from_registered(id: u32) -> Self {
                Self(id)
            }

            pub const fn get(self) -> u32 {
                self.0
            }

            pub const fn to_bytes(self) -> [u8; 4] {
                self.0.to_be_bytes()
            }

            pub fn from_bytes(bytes: &[u8]) -> Result<Self, CrsWireError> {
                let raw: [u8; 4] = bytes.try_into().map_err(|_| CrsWireError::Length {
                    expected: 4,
                    actual: bytes.len(),
                })?;
                Ok(Self(u32::from_be_bytes(raw)))
            }
        }
    )+};
}

macro_rules! digest_crs_ref {
    ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$meta])*
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Digest);

        impl $name {
            pub const fn from_digest(digest: Digest) -> Self {
                Self(digest)
            }

            pub const fn digest(self) -> Digest {
                self.0
            }

            pub const fn to_bytes(self) -> [u8; 32] {
                self.0.to_bytes()
            }

            pub fn from_bytes(bytes: &[u8]) -> Result<Self, CrsWireError> {
                Digest::from_slice(bytes)
                    .map(Self)
                    .map_err(CrsWireError::from)
            }
        }
    )+};
}

registered_u32_id! {
    /// Opaque registered horizontal frame identifier for [`HorizontalFrame::OtherRegistered`].
    FrameId,
    /// Opaque registered datum realization identifier.
    RealizationId,
    /// Opaque registered horizontal or vertical coordinate transform identifier.
    TransformId,
    /// Opaque registered vertical datum identifier.
    VerticalDatumId,
}

digest_crs_ref! {
    /// Content-addressed reference to a transform's spatial support area.
    SupportRef,
    /// Content-addressed reference to a linear-referencing route (§12 owns LRS semantics).
    LrsRouteRef,
}

/// Accepted horizontal reference frame tags (§32.5).
///
/// Country alone supplies no datum. [`Self::Unregistered`] preserves unknown
/// source frames in staging and refuses quantitative joins or distances.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum HorizontalFrame {
    Wgs84,
    Nad83_2011,
    Nad83Csrs,
    Itrf2008,
    OtherRegistered(FrameId),
    Unregistered,
}

impl HorizontalFrame {
    pub const fn is_registered(self) -> bool {
        !matches!(self, Self::Unregistered)
    }

    /// Dynamic reference frames that require an explicit [`CoordinateEpoch`]
    /// before quantitative joins or distance operations.
    pub const fn requires_coordinate_epoch(self) -> bool {
        matches!(self, Self::Itrf2008)
    }

    pub fn to_bytes(self) -> Vec<u8> {
        match self {
            Self::Wgs84 => vec![0],
            Self::Nad83_2011 => vec![1],
            Self::Nad83Csrs => vec![2],
            Self::Itrf2008 => vec![3],
            Self::OtherRegistered(id) => {
                let mut out = Vec::with_capacity(5);
                out.push(4);
                out.extend_from_slice(&id.to_bytes());
                out
            }
            Self::Unregistered => vec![5],
        }
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CrsWireError> {
        let mut reader = WireReader::new(bytes);
        let frame = reader.horizontal_frame()?;
        reader.finish()?;
        Ok(frame)
    }
}

/// Dynamic-frame coordinate epoch in thousandths of a decimal year (e.g. 2010.0 is `2_010_000`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoordinateEpoch {
    decimal_year_milli: u32,
}

impl CoordinateEpoch {
    pub const fn new(decimal_year_milli: u32) -> Self {
        Self { decimal_year_milli }
    }

    pub const fn decimal_year_milli(self) -> u32 {
        self.decimal_year_milli
    }

    pub const fn to_bytes(self) -> [u8; 4] {
        self.decimal_year_milli.to_be_bytes()
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CrsWireError> {
        let raw: [u8; 4] = bytes.try_into().map_err(|_| CrsWireError::Length {
            expected: 4,
            actual: bytes.len(),
        })?;
        Ok(Self {
            decimal_year_milli: u32::from_be_bytes(raw),
        })
    }
}

/// Angular longitude and latitude quantized to 1e-7 degrees with an explicit horizontal frame.
///
/// Projected ordinates are never stored here; they stage through [`ProjectedSourcePoint`].
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(try_from = "GeoPointWire")]
pub struct GeoPoint {
    lon_e7: i32,
    lat_e7: i32,
    frame: HorizontalFrame,
    realization: Option<RealizationId>,
    coordinate_epoch: Option<CoordinateEpoch>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GeoPointWire {
    lon_e7: i32,
    lat_e7: i32,
    frame: HorizontalFrame,
    realization: Option<RealizationId>,
    coordinate_epoch: Option<CoordinateEpoch>,
}

impl TryFrom<GeoPointWire> for GeoPoint {
    type Error = GeoPointError;

    fn try_from(wire: GeoPointWire) -> Result<Self, Self::Error> {
        Self::new(
            wire.lon_e7,
            wire.lat_e7,
            wire.frame,
            wire.realization,
            wire.coordinate_epoch,
        )
    }
}

impl GeoPoint {
    /// Constructs a validated angular point.
    ///
    /// Refuses `|lon_e7| > 1_800_000_000` and `|lat_e7| > 900_000_000`.
    pub fn new(
        lon_e7: i32,
        lat_e7: i32,
        frame: HorizontalFrame,
        realization: Option<RealizationId>,
        coordinate_epoch: Option<CoordinateEpoch>,
    ) -> Result<Self, GeoPointError> {
        if !(-MAX_LON_E7..=MAX_LON_E7).contains(&lon_e7) {
            return Err(GeoPointError::LongitudeOutOfRange(lon_e7));
        }
        if !(-MAX_LAT_E7..=MAX_LAT_E7).contains(&lat_e7) {
            return Err(GeoPointError::LatitudeOutOfRange(lat_e7));
        }
        Ok(Self {
            lon_e7,
            lat_e7,
            frame,
            realization,
            coordinate_epoch,
        })
    }

    pub const fn lon_e7(self) -> i32 {
        self.lon_e7
    }

    pub const fn lat_e7(self) -> i32 {
        self.lat_e7
    }

    pub const fn frame(self) -> HorizontalFrame {
        self.frame
    }

    pub const fn realization(self) -> Option<RealizationId> {
        self.realization
    }

    pub const fn coordinate_epoch(self) -> Option<CoordinateEpoch> {
        self.coordinate_epoch
    }

    /// Checks whether two angular points share a registered, epoch-consistent
    /// horizontal frame for a quantitative join or distance computation.
    pub fn check_join_with(&self, other: &Self) -> Result<HorizontalFrame, CrsFault> {
        if !self.frame.is_registered() || !other.frame.is_registered() {
            return Err(CrsFault::UnregisteredFrame);
        }
        if self.frame != other.frame {
            return Err(CrsFault::DatumMixWithoutTransform);
        }
        if self.frame.requires_coordinate_epoch()
            && (self.coordinate_epoch.is_none() || other.coordinate_epoch.is_none())
        {
            return Err(CrsFault::MissingEpoch);
        }
        if self.coordinate_epoch != other.coordinate_epoch {
            return Err(CrsFault::DatumMixWithoutTransform);
        }
        Ok(self.frame)
    }

    /// Computes exact unsigned E7 coordinate deltas `(dlon_e7, dlat_e7)` only
    /// when both points share a registered, epoch-consistent horizontal frame.
    pub fn checked_e7_span(&self, other: &Self) -> Result<(u64, u64), CrsFault> {
        self.check_join_with(other)?;
        let dlon = (i64::from(self.lon_e7) - i64::from(other.lon_e7)).unsigned_abs();
        let dlat = (i64::from(self.lat_e7) - i64::from(other.lat_e7)).unsigned_abs();
        Ok((dlon, dlat))
    }

    /// Checks quantitative join compatibility between `self` and a point
    /// normalized by an admitted [`HorizontalTransformReceipt`].
    pub fn check_join_with_receipt(
        &self,
        receipt: &HorizontalTransformReceipt,
    ) -> Result<HorizontalFrame, CrsFault> {
        self.check_join_with(&receipt.normalized)
    }

    pub fn to_bytes(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(24);
        out.extend_from_slice(&self.lon_e7.to_be_bytes());
        out.extend_from_slice(&self.lat_e7.to_be_bytes());
        out.extend_from_slice(&self.frame.to_bytes());
        match self.realization {
            None => out.push(0),
            Some(id) => {
                out.push(1);
                out.extend_from_slice(&id.to_bytes());
            }
        }
        match self.coordinate_epoch {
            None => out.push(0),
            Some(epoch) => {
                out.push(1);
                out.extend_from_slice(&epoch.to_bytes());
            }
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CrsWireError> {
        let mut reader = WireReader::new(bytes);
        let point = reader.geo_point()?;
        reader.finish()?;
        Ok(point)
    }
}

/// Staging form for projected source ordinates before an admitted inverse projection (§32.5).
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectedSourcePoint {
    raw_object: Digest,
    ordinate_locator: String,
    crs_definition: Digest,
    coordinate_epoch: Option<CoordinateEpoch>,
}

impl ProjectedSourcePoint {
    pub fn new(
        raw_object: Digest,
        ordinate_locator: impl Into<String>,
        crs_definition: Digest,
        coordinate_epoch: Option<CoordinateEpoch>,
    ) -> Self {
        Self {
            raw_object,
            ordinate_locator: ordinate_locator.into(),
            crs_definition,
            coordinate_epoch,
        }
    }

    pub const fn raw_object(&self) -> Digest {
        self.raw_object
    }

    pub fn ordinate_locator(&self) -> &str {
        &self.ordinate_locator
    }

    pub const fn crs_definition(&self) -> Digest {
        self.crs_definition
    }

    pub const fn coordinate_epoch(&self) -> Option<CoordinateEpoch> {
        self.coordinate_epoch
    }
}

/// Receipt proving a [`GeoPoint`] was normalized from a declared source CRS through an admitted transform.
///
/// Carries horizontal normalization only and never fills vertical datum or height fields.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HorizontalTransformReceipt {
    source_crs: Digest,
    admission: TransformId,
    normalized: GeoPoint,
}

impl HorizontalTransformReceipt {
    pub const fn new(source_crs: Digest, admission: TransformId, normalized: GeoPoint) -> Self {
        Self {
            source_crs,
            admission,
            normalized,
        }
    }

    pub const fn source_crs(self) -> Digest {
        self.source_crs
    }

    pub const fn admission(self) -> TransformId {
        self.admission
    }

    pub const fn normalized(self) -> GeoPoint {
        self.normalized
    }
}

/// Declared vertical reference surface for a [`Height`] (§32.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum HeightReference {
    Ellipsoidal,
    Orthometric,
}

/// Integer-millimetre elevation tagged with its vertical datum and reference surface (§32.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Height {
    mm: i64,
    vertical_datum: VerticalDatumId,
    reference: HeightReference,
}

impl Height {
    pub const fn new(mm: i64, vertical_datum: VerticalDatumId, reference: HeightReference) -> Self {
        Self {
            mm,
            vertical_datum,
            reference,
        }
    }

    pub const fn mm(self) -> i64 {
        self.mm
    }

    pub const fn vertical_datum(self) -> VerticalDatumId {
        self.vertical_datum
    }

    pub const fn reference(self) -> HeightReference {
        self.reference
    }
}

/// Admission record for a coordinate transform over a bounded area and control set (§32.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransformAdmission {
    horizontal: TransformId,
    vertical: Option<TransformId>,
    area: SupportRef,
    error_bound_mm: u64,
    controls: Digest,
}

impl TransformAdmission {
    pub const fn new(
        horizontal: TransformId,
        vertical: Option<TransformId>,
        area: SupportRef,
        error_bound_mm: u64,
        controls: Digest,
    ) -> Self {
        Self {
            horizontal,
            vertical,
            area,
            error_bound_mm,
            controls,
        }
    }

    /// Admission with horizontal support only (`vertical: None`).
    pub const fn horizontal_only(
        horizontal: TransformId,
        area: SupportRef,
        error_bound_mm: u64,
        controls: Digest,
    ) -> Self {
        Self {
            horizontal,
            vertical: None,
            area,
            error_bound_mm,
            controls,
        }
    }

    pub const fn horizontal(self) -> TransformId {
        self.horizontal
    }

    pub const fn vertical(self) -> Option<TransformId> {
        self.vertical
    }

    pub const fn area(self) -> SupportRef {
        self.area
    }

    pub const fn error_bound_mm(self) -> u64 {
        self.error_bound_mm
    }

    pub const fn error_bound(self) -> Mm {
        Mm::new(self.error_bound_mm)
    }

    pub const fn controls(self) -> Digest {
        self.controls
    }

    /// Whether the admission's full error bound fits within a decision budget (A-NET-20).
    pub const fn within_budget(self, decision_budget: Mm) -> bool {
        self.error_bound_mm <= decision_budget.get()
    }
}

/// Posted marker label and signed millimetre offset from that marker (§32.5).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinearReferenceValue {
    marker: String,
    offset_mm: i64,
}

impl LinearReferenceValue {
    pub fn new(marker: impl Into<String>, offset_mm: i64) -> Self {
        Self {
            marker: marker.into(),
            offset_mm,
        }
    }

    pub fn marker(&self) -> &str {
        &self.marker
    }

    pub const fn offset_mm(&self) -> i64 {
        self.offset_mm
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(16 + self.marker.len());
        encode_text(&self.marker, &mut out);
        out.extend_from_slice(&self.offset_mm.to_be_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CrsWireError> {
        let mut reader = WireReader::new(bytes);
        let value = reader.linear_reference_value()?;
        reader.finish()?;
        Ok(value)
    }
}

/// Side of a milepost equation on which a linear reference value is read (§32.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum MilepostEquationSide {
    Back,
    Ahead,
}

impl MilepostEquationSide {
    pub const fn tag(self) -> u8 {
        match self {
            Self::Back => 1,
            Self::Ahead => 2,
        }
    }
}

/// Versioned linear-reference lookup query preserving milepost equation side (§32.5).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MilepostQuery {
    route: LrsRouteRef,
    route_revision: Digest,
    marker: LinearReferenceValue,
    equation_side: Option<MilepostEquationSide>,
}

impl MilepostQuery {
    pub fn new(
        route: LrsRouteRef,
        route_revision: Digest,
        marker: LinearReferenceValue,
        equation_side: Option<MilepostEquationSide>,
    ) -> Self {
        Self {
            route,
            route_revision,
            marker,
            equation_side,
        }
    }

    pub const fn route(&self) -> LrsRouteRef {
        self.route
    }

    pub const fn route_revision(&self) -> Digest {
        self.route_revision
    }

    pub const fn marker(&self) -> &LinearReferenceValue {
        &self.marker
    }

    pub const fn equation_side(&self) -> Option<MilepostEquationSide> {
        self.equation_side
    }

    /// Canonical ISA-independent big-endian wire encoding.
    ///
    /// `equation_side` is encoded as `0` (`None`), `1` (`Back`), or `2` (`Ahead`),
    /// keeping back and ahead mileposts at an equation strictly distinct.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(81 + self.marker.marker.len());
        out.extend_from_slice(&self.route.to_bytes());
        out.extend_from_slice(self.route_revision.as_bytes());
        encode_text(&self.marker.marker, &mut out);
        out.extend_from_slice(&self.marker.offset_mm.to_be_bytes());
        out.push(match self.equation_side {
            None => 0,
            Some(side) => side.tag(),
        });
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CrsWireError> {
        let mut reader = WireReader::new(bytes);
        let route = LrsRouteRef::from_digest(reader.digest()?);
        let route_revision = reader.digest()?;
        let marker = reader.linear_reference_value()?;
        let equation_side = match reader.byte()? {
            0 => None,
            1 => Some(MilepostEquationSide::Back),
            2 => Some(MilepostEquationSide::Ahead),
            tag => {
                return Err(CrsWireError::UnknownTag {
                    kind: "MilepostEquationSide",
                    tag,
                });
            }
        };
        reader.finish()?;
        Ok(Self {
            route,
            route_revision,
            marker,
            equation_side,
        })
    }
}

/// Pure port mapping a staged [`ProjectedSourcePoint`] under an admitted
/// [`TransformAdmission`] to a [`HorizontalTransformReceipt`] or a [`CrsFault`].
pub trait TransformRegistry {
    fn transform_projected(
        &self,
        point: &ProjectedSourcePoint,
        admission: &TransformAdmission,
    ) -> Result<HorizontalTransformReceipt, CrsFault>;
}

/// Declared axis order of a projected source CRS.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum ProjectedAxisOrder {
    /// First ordinate is easting, second is northing.
    EastNorth,
    /// First ordinate is northing, second is easting (e.g. EPSG:6372 Mexico ITRF2008 / LCC).
    NorthEast,
}

impl ProjectedAxisOrder {
    /// Reorders a raw `(first, second)` source ordinate pair into `(easting, northing)`.
    pub fn to_easting_northing(self, first: Rational, second: Rational) -> (Rational, Rational) {
        let (easting, northing) = match self {
            Self::EastNorth => (first, second),
            Self::NorthEast => (second, first),
        };
        #[cfg(feature = "mut-crs-axis-swap")]
        let (easting, northing) = {
            // §39.6 planted potency mutant `mut-crs-axis-swap` (BD-0012.4 test 5):
            // swap easting and northing order.
            eprintln!(
                "MUTANT_ACTIVATED: mut-crs-axis-swap (swapped easting/northing for {self:?})"
            );
            (northing, easting)
        };
        (easting, northing)
    }
}

/// Declared linear unit of a projected source CRS.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum LinearUnit {
    /// SI metre (exact factor `1/1` m).
    Metre,
    /// US survey foot (exact factor `1200/3937` m/ft; e.g. SRC-US-014 / EPSG:2264).
    UsSurveyFoot,
}

impl LinearUnit {
    /// Exact rational metres per declared source linear unit.
    pub fn metres_per_unit(self) -> Rational {
        match self {
            Self::Metre => {
                #[cfg(not(feature = "mut-crs-unit-substitution"))]
                let (num, den) = (1_i128, 1_u128);
                #[cfg(feature = "mut-crs-unit-substitution")]
                let (num, den) = {
                    // §39.6 planted potency mutant `mut-crs-unit-substitution`
                    // (BD-0012.4 test 5): read declared metres as US survey feet
                    // (exact factor 1200/3937 m/ft).
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-crs-unit-substitution (read Metre with UsSurveyFoot factor 1200/3937)"
                    );
                    (1_200_i128, 3_937_u128)
                };
                Rational::new(num, den).expect("unit denominator is nonzero")
            }
            Self::UsSurveyFoot => Rational::new(1_200, 3_937).expect("3937 is nonzero"),
        }
    }

    /// Converts an exact ordinate in this linear unit into exact metres.
    pub fn to_metres(self, value: Rational) -> Result<Rational, QuantityFault> {
        value.checked_mul(self.metres_per_unit())
    }
}

/// Decoded projected `(easting, northing)` coordinates in exact metres.
///
/// Distinct from [`GeoPoint`]; must pass through a registered inverse projection
/// before becoming angular E7 coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct EastNorthMetres {
    easting_m: Rational,
    northing_m: Rational,
}

impl EastNorthMetres {
    pub const fn new(easting_m: Rational, northing_m: Rational) -> Self {
        Self {
            easting_m,
            northing_m,
        }
    }

    pub const fn easting_m(self) -> Rational {
        self.easting_m
    }

    pub const fn northing_m(self) -> Rational {
        self.northing_m
    }
}

/// Source declaration for a projected CRS, preserving axis order, linear units,
/// target geographic frame, epoch policy and any recorded authority inference.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectedCrsSpec {
    crs_definition: Digest,
    target_frame: HorizontalFrame,
    realization: Option<RealizationId>,
    requires_epoch: bool,
    axis_order: ProjectedAxisOrder,
    linear_unit: LinearUnit,
    authority_note: Option<String>,
}

impl ProjectedCrsSpec {
    pub fn new(
        crs_definition: Digest,
        target_frame: HorizontalFrame,
        realization: Option<RealizationId>,
        requires_epoch: bool,
        axis_order: ProjectedAxisOrder,
        linear_unit: LinearUnit,
    ) -> Self {
        Self {
            crs_definition,
            target_frame,
            realization,
            requires_epoch,
            axis_order,
            linear_unit,
            authority_note: None,
        }
    }

    /// Records any interpretation of an authority identifier separately from
    /// the observed source CRS declaration (§32.5).
    pub fn with_authority_note(mut self, note: impl Into<String>) -> Self {
        self.authority_note = Some(note.into());
        self
    }

    pub const fn crs_definition(&self) -> Digest {
        self.crs_definition
    }

    pub const fn target_frame(&self) -> HorizontalFrame {
        self.target_frame
    }

    pub const fn realization(&self) -> Option<RealizationId> {
        self.realization
    }

    pub const fn requires_epoch(&self) -> bool {
        self.requires_epoch
    }

    pub const fn axis_order(&self) -> ProjectedAxisOrder {
        self.axis_order
    }

    pub const fn linear_unit(&self) -> LinearUnit {
        self.linear_unit
    }

    pub fn authority_note(&self) -> Option<&str> {
        self.authority_note.as_deref()
    }

    /// Validates that a staged [`ProjectedSourcePoint`] satisfies frame registration,
    /// exact CRS declaration match, and required coordinate epoch before projection.
    pub fn check_staged(&self, point: &ProjectedSourcePoint) -> Result<(), CrsFault> {
        if !self.target_frame.is_registered() {
            return Err(CrsFault::UnregisteredFrame);
        }
        if point.crs_definition() != self.crs_definition {
            return Err(CrsFault::UnknownProjection);
        }
        if (self.requires_epoch || self.target_frame.requires_coordinate_epoch())
            && point.coordinate_epoch().is_none()
        {
            return Err(CrsFault::MissingEpoch);
        }
        Ok(())
    }

    /// Decodes a raw `(first, second)` source ordinate pair using this CRS's
    /// declared axis order and linear unit into exact easting and northing metres.
    pub fn decode_to_east_north_metres(
        &self,
        first: Rational,
        second: Rational,
    ) -> Result<EastNorthMetres, QuantityFault> {
        let (raw_easting, raw_northing) = self.axis_order.to_easting_northing(first, second);
        let easting_m = self.linear_unit.to_metres(raw_easting)?;
        let northing_m = self.linear_unit.to_metres(raw_northing)?;
        Ok(EastNorthMetres::new(easting_m, northing_m))
    }
}

/// Whether a source CRS declares direct angular coordinates or projected ordinates.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum SourceCrsKind {
    Geographic {
        frame: HorizontalFrame,
        realization: Option<RealizationId>,
        requires_epoch: bool,
    },
    Projected(ProjectedCrsSpec),
}

/// Complete observed source CRS declaration.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceCrsDeclaration {
    source_crs: Digest,
    kind: SourceCrsKind,
}

/// Failure when decoding a source coordinate pair directly into a [`GeoPoint`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectGeoError {
    Fault(CrsFault),
    Range(GeoPointError),
    Quantity(QuantityFault),
}

impl fmt::Display for DirectGeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fault(err) => fmt::Display::fmt(err, f),
            Self::Range(err) => fmt::Display::fmt(err, f),
            Self::Quantity(err) => fmt::Display::fmt(err, f),
        }
    }
}

impl std::error::Error for DirectGeoError {}

fn degrees_rational_to_e7(degrees: Rational, is_latitude: bool) -> Result<i32, DirectGeoError> {
    let scaled = degrees
        .checked_mul(Rational::from_integer(E7_PER_DEGREE))
        .map_err(DirectGeoError::Quantity)?;
    let (rounded, _) = scaled
        .rounded(Rounding::HalfEven)
        .map_err(DirectGeoError::Quantity)?;
    i32::try_from(rounded).map_err(|_| {
        let sentinel = if rounded < 0 { i32::MIN } else { i32::MAX };
        if is_latitude {
            DirectGeoError::Range(GeoPointError::LatitudeOutOfRange(sentinel))
        } else {
            DirectGeoError::Range(GeoPointError::LongitudeOutOfRange(sentinel))
        }
    })
}

impl SourceCrsDeclaration {
    pub const fn new(source_crs: Digest, kind: SourceCrsKind) -> Self {
        Self { source_crs, kind }
    }

    pub const fn source_crs(&self) -> Digest {
        self.source_crs
    }

    pub const fn kind(&self) -> &SourceCrsKind {
        &self.kind
    }

    /// Decodes a geographic source coordinate pair `(lon_deg, lat_deg)` into a [`GeoPoint`].
    ///
    /// Refuses projected declarations (`CrsFault::UnknownProjection`): projected
    /// ordinates must stage through [`ProjectedSourcePoint`] and enter via an
    /// admitted [`TransformRegistry`].
    pub fn decode_geographic(
        &self,
        first: Rational,
        second: Rational,
        coordinate_epoch: Option<CoordinateEpoch>,
    ) -> Result<GeoPoint, DirectGeoError> {
        match &self.kind {
            SourceCrsKind::Geographic {
                frame,
                realization,
                requires_epoch,
            } => {
                if !frame.is_registered() {
                    return Err(DirectGeoError::Fault(CrsFault::UnregisteredFrame));
                }
                if (*requires_epoch || frame.requires_coordinate_epoch())
                    && coordinate_epoch.is_none()
                {
                    return Err(DirectGeoError::Fault(CrsFault::MissingEpoch));
                }
                let lon_e7 = degrees_rational_to_e7(first, false)?;
                let lat_e7 = degrees_rational_to_e7(second, true)?;
                GeoPoint::new(lon_e7, lat_e7, *frame, *realization, coordinate_epoch)
                    .map_err(DirectGeoError::Range)
            }
            SourceCrsKind::Projected(spec) => {
                #[cfg(not(feature = "mut-crs-geographic-tag-only"))]
                let target: Option<(&ProjectedCrsSpec, Rational, Rational)> = {
                    let _ = (spec, first, second, coordinate_epoch);
                    None
                };
                #[cfg(feature = "mut-crs-geographic-tag-only")]
                let target: Option<(&ProjectedCrsSpec, Rational, Rational)> = {
                    // §39.6 planted potency mutant `mut-crs-geographic-tag-only`
                    // (BD-0012.4 test 5): decode projected metres directly as
                    // geographic degrees instead of refusing and staging.
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-crs-geographic-tag-only (decoding projected metres directly as geographic degrees)"
                    );
                    Some((spec, first, second))
                };
                match target {
                    None => Err(DirectGeoError::Fault(CrsFault::UnknownProjection)),
                    Some((spec, first, second)) => {
                        let en = spec
                            .decode_to_east_north_metres(first, second)
                            .map_err(DirectGeoError::Quantity)?;
                        let lon_e7 = degrees_rational_to_e7(en.easting_m(), false)?;
                        let lat_e7 = degrees_rational_to_e7(en.northing_m(), true)?;
                        GeoPoint::new(
                            lon_e7,
                            lat_e7,
                            spec.target_frame(),
                            spec.realization(),
                            coordinate_epoch,
                        )
                        .map_err(DirectGeoError::Range)
                    }
                }
            }
        }
    }
}

/// Independently anchored forward control point required to qualify a [`TransformAdmission`] (§32.5, PO-NET-20).
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForwardControlPoint {
    label: String,
    is_origin: bool,
    source: ProjectedSourcePoint,
    expected_geographic: GeoPoint,
    max_error_e7: u32,
}

impl ForwardControlPoint {
    pub fn new(
        label: impl Into<String>,
        is_origin: bool,
        source: ProjectedSourcePoint,
        expected_geographic: GeoPoint,
        max_error_e7: u32,
    ) -> Self {
        Self {
            label: label.into(),
            is_origin,
            source,
            expected_geographic,
            max_error_e7,
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub const fn is_origin(&self) -> bool {
        self.is_origin
    }

    pub const fn source(&self) -> &ProjectedSourcePoint {
        &self.source
    }

    pub const fn expected_geographic(&self) -> GeoPoint {
        self.expected_geographic
    }

    pub const fn max_error_e7(&self) -> u32 {
        self.max_error_e7
    }

    /// Canonical BLAKE3 digest over an ordered slice of forward control points.
    pub fn canonical_controls_digest(controls: &[Self]) -> Digest {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&(controls.len() as u64).to_be_bytes());
        for control in controls {
            encode_text(&control.label, &mut bytes);
            bytes.push(u8::from(control.is_origin));
            bytes.extend_from_slice(control.source.raw_object().as_bytes());
            encode_text(control.source.ordinate_locator(), &mut bytes);
            bytes.extend_from_slice(control.source.crs_definition().as_bytes());
            match control.source.coordinate_epoch() {
                None => bytes.push(0),
                Some(epoch) => {
                    bytes.push(1);
                    bytes.extend_from_slice(&epoch.to_bytes());
                }
            }
            bytes.extend_from_slice(&control.expected_geographic.to_bytes());
            bytes.extend_from_slice(&control.max_error_e7.to_be_bytes());
        }
        Digest::hash(&bytes)
    }
}

/// Outcome of verifying a [`TransformAdmission`] against independent forward controls.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlVerificationReport {
    controls_digest: Digest,
    checked_count: usize,
    has_non_origin_control: bool,
}

impl ControlVerificationReport {
    pub const fn controls_digest(&self) -> Digest {
        self.controls_digest
    }

    pub const fn checked_count(&self) -> usize {
        self.checked_count
    }

    pub const fn has_non_origin_control(&self) -> bool {
        self.has_non_origin_control
    }
}

/// Reason a [`TransformAdmission`] failed control verification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AdmissionCheckError {
    Fault(CrsFault),
    MissingNonOriginControl,
    ControlsDigestMismatch {
        expected: Digest,
        actual: Digest,
    },
    SourceCrsMismatch {
        expected: Digest,
        actual: Digest,
    },
    AdmissionIdMismatch {
        expected: TransformId,
        actual: TransformId,
    },
    FrameMismatch {
        expected: HorizontalFrame,
        actual: HorizontalFrame,
    },
    RealizationMismatch {
        expected: Option<RealizationId>,
        actual: Option<RealizationId>,
    },
    EpochMismatch {
        expected: Option<CoordinateEpoch>,
        actual: Option<CoordinateEpoch>,
    },
    ControlResidualExceeded {
        label: String,
        dlon_e7: u64,
        dlat_e7: u64,
        max_error_e7: u32,
    },
}

impl fmt::Display for AdmissionCheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fault(err) => fmt::Display::fmt(err, f),
            Self::MissingNonOriginControl => {
                f.write_str("transform admission requires at least one non-origin forward control")
            }
            Self::ControlsDigestMismatch { expected, actual } => {
                write!(
                    f,
                    "controls digest mismatch: expected {expected}, got {actual}"
                )
            }
            Self::SourceCrsMismatch { expected, actual } => {
                write!(
                    f,
                    "receipt source_crs mismatch: expected {expected}, got {actual}"
                )
            }
            Self::AdmissionIdMismatch { expected, actual } => {
                write!(
                    f,
                    "receipt admission id mismatch: expected {}, got {}",
                    expected.get(),
                    actual.get()
                )
            }
            Self::FrameMismatch { expected, actual } => {
                write!(
                    f,
                    "control frame mismatch: expected {expected:?}, got {actual:?}"
                )
            }
            Self::RealizationMismatch { expected, actual } => {
                write!(
                    f,
                    "control realization mismatch: expected {expected:?}, got {actual:?}"
                )
            }
            Self::EpochMismatch { expected, actual } => {
                write!(
                    f,
                    "control epoch mismatch: expected {expected:?}, got {actual:?}"
                )
            }
            Self::ControlResidualExceeded {
                label,
                dlon_e7,
                dlat_e7,
                max_error_e7,
            } => write!(
                f,
                "control {label:?} residual ({dlon_e7}, {dlat_e7}) e-7 deg exceeds max {max_error_e7}"
            ),
        }
    }
}

impl std::error::Error for AdmissionCheckError {}

/// Verifies a [`TransformAdmission`] through `registry` against independently
/// anchored forward controls, requiring at least one non-origin control (PO-NET-20).
pub fn verify_transform_admission<R: TransformRegistry>(
    registry: &R,
    admission: &TransformAdmission,
    controls: &[ForwardControlPoint],
) -> Result<ControlVerificationReport, AdmissionCheckError> {
    let has_non_origin_control = controls.iter().any(|control| !control.is_origin());
    if !has_non_origin_control {
        return Err(AdmissionCheckError::MissingNonOriginControl);
    }
    let controls_digest = ForwardControlPoint::canonical_controls_digest(controls);
    if controls_digest != admission.controls() {
        return Err(AdmissionCheckError::ControlsDigestMismatch {
            expected: admission.controls(),
            actual: controls_digest,
        });
    }
    for control in controls {
        let receipt = registry
            .transform_projected(control.source(), admission)
            .map_err(AdmissionCheckError::Fault)?;
        if receipt.source_crs() != control.source().crs_definition() {
            return Err(AdmissionCheckError::SourceCrsMismatch {
                expected: control.source().crs_definition(),
                actual: receipt.source_crs(),
            });
        }
        if receipt.admission() != admission.horizontal() {
            return Err(AdmissionCheckError::AdmissionIdMismatch {
                expected: admission.horizontal(),
                actual: receipt.admission(),
            });
        }
        let expected = control.expected_geographic();
        let actual = receipt.normalized();
        if actual.frame() != expected.frame() {
            return Err(AdmissionCheckError::FrameMismatch {
                expected: expected.frame(),
                actual: actual.frame(),
            });
        }
        if actual.realization() != expected.realization() {
            return Err(AdmissionCheckError::RealizationMismatch {
                expected: expected.realization(),
                actual: actual.realization(),
            });
        }
        if actual.coordinate_epoch() != expected.coordinate_epoch() {
            return Err(AdmissionCheckError::EpochMismatch {
                expected: expected.coordinate_epoch(),
                actual: actual.coordinate_epoch(),
            });
        }
        let dlon = (i64::from(actual.lon_e7()) - i64::from(expected.lon_e7())).unsigned_abs();
        let dlat = (i64::from(actual.lat_e7()) - i64::from(expected.lat_e7())).unsigned_abs();
        if dlon > u64::from(control.max_error_e7()) || dlat > u64::from(control.max_error_e7()) {
            return Err(AdmissionCheckError::ControlResidualExceeded {
                label: control.label().to_owned(),
                dlon_e7: dlon,
                dlat_e7: dlat,
                max_error_e7: control.max_error_e7(),
            });
        }
    }
    Ok(ControlVerificationReport {
        controls_digest,
        checked_count: controls.len(),
        has_non_origin_control,
    })
}

/// Raw Z ordinate remaining in its immutable source object until admitted
/// vertical reference evidence is supplied (§32.5).
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawZOrdinate {
    mm: i64,
    source_object: Digest,
    locator: String,
}

impl RawZOrdinate {
    pub fn new(mm: i64, source_object: Digest, locator: impl Into<String>) -> Self {
        Self {
            mm,
            source_object,
            locator: locator.into(),
        }
    }

    pub const fn mm(&self) -> i64 {
        self.mm
    }

    pub const fn source_object(&self) -> Digest {
        self.source_object
    }

    pub fn locator(&self) -> &str {
        &self.locator
    }
}

/// Vertical reference evidence required to promote a raw Z ordinate or compute a grade (§32.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerticalEvidence {
    datum: VerticalDatumId,
    reference: HeightReference,
    vertical_transform: TransformId,
    vintage_or_grid: Digest,
    uncertainty_mm: u64,
}

impl VerticalEvidence {
    pub const fn new(
        datum: VerticalDatumId,
        reference: HeightReference,
        vertical_transform: TransformId,
        vintage_or_grid: Digest,
        uncertainty_mm: u64,
    ) -> Self {
        Self {
            datum,
            reference,
            vertical_transform,
            vintage_or_grid,
            uncertainty_mm,
        }
    }

    pub const fn datum(self) -> VerticalDatumId {
        self.datum
    }

    pub const fn reference(self) -> HeightReference {
        self.reference
    }

    pub const fn vertical_transform(self) -> TransformId {
        self.vertical_transform
    }

    pub const fn vintage_or_grid(self) -> Digest {
        self.vintage_or_grid
    }

    pub const fn uncertainty_mm(self) -> u64 {
        self.uncertainty_mm
    }
}

/// Promotes a [`RawZOrdinate`] to an admitted [`Height`] only when both
/// `admission.vertical()` and matching [`VerticalEvidence`] are present.
///
/// Without vertical evidence, returns `None` so the Z ordinate stays in the
/// source object; a horizontal admission never fills vertical datum metadata.
pub fn admit_height_from_z(
    raw_z: &RawZOrdinate,
    admission: &TransformAdmission,
    evidence: Option<&VerticalEvidence>,
) -> Option<Height> {
    let resolved = match (admission.vertical(), evidence) {
        (Some(vertical_transform), Some(ev)) if ev.vertical_transform() == vertical_transform => {
            Some((ev.datum(), ev.reference()))
        }
        _ => None,
    };
    #[cfg(feature = "mut-crs-z-datum-inference")]
    let resolved = resolved.or_else(|| {
        // §39.6 planted potency mutant `mut-crs-z-datum-inference`
        // (BD-0012.4 test 5): infer a vertical datum from a bare Z ordinate
        // without vertical reference evidence.
        eprintln!(
            "MUTANT_ACTIVATED: mut-crs-z-datum-inference (inferred vertical datum from raw Z={} mm)",
            raw_z.mm()
        );
        Some((
            VerticalDatumId::from_registered(0),
            HeightReference::Orthometric,
        ))
    });
    resolved.map(|(datum, reference)| Height::new(raw_z.mm(), datum, reference))
}

/// Horizontal geometry slice endpoint with optional elevation and vertical reference evidence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ElevationSample {
    horizontal: HorizontalTransformReceipt,
    height: Option<Height>,
    vertical_evidence: Option<VerticalEvidence>,
}

impl ElevationSample {
    /// Horizontal geometry admitted without vertical height or evidence.
    pub const fn horizontal_only(horizontal: HorizontalTransformReceipt) -> Self {
        Self {
            horizontal,
            height: None,
            vertical_evidence: None,
        }
    }

    /// Endpoint carrying a [`Height`] without accompanying [`VerticalEvidence`].
    pub const fn with_unevidenced_height(
        horizontal: HorizontalTransformReceipt,
        height: Height,
    ) -> Self {
        Self {
            horizontal,
            height: Some(height),
            vertical_evidence: None,
        }
    }

    /// Endpoint carrying a [`Height`] paired with its [`VerticalEvidence`].
    pub const fn with_evidenced_height(
        horizontal: HorizontalTransformReceipt,
        height: Height,
        vertical_evidence: VerticalEvidence,
    ) -> Self {
        Self {
            horizontal,
            height: Some(height),
            vertical_evidence: Some(vertical_evidence),
        }
    }

    pub const fn horizontal(&self) -> HorizontalTransformReceipt {
        self.horizontal
    }

    pub const fn height(&self) -> Option<Height> {
        self.height
    }

    pub const fn vertical_evidence(&self) -> Option<VerticalEvidence> {
        self.vertical_evidence
    }
}

/// Why a vertical profile grade remained unresolved (§32.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum GradeUnresolvedReason {
    MissingHeight,
    MissingVerticalEvidence,
    VerticalDatumMismatch {
        start: VerticalDatumId,
        end: VerticalDatumId,
    },
    HeightReferenceMismatch {
        start: HeightReference,
        end: HeightReference,
    },
    ZeroHorizontalRun,
}

/// Result of deriving a grade between two endpoints on integer-millimetre horizontal run (§32.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GradeOutcome {
    /// Exact signed rise-over-run ratio (`(end_mm - start_mm) / horizontal_run_mm`).
    Resolved(Rational),
    /// Grade cannot be established; profile breaks at an unresolved seam.
    Unresolved(GradeUnresolvedReason),
}

/// Derives an exact signed grade ratio over `horizontal_run` only when `admission`
/// carries an admitted vertical transform and both endpoints share consistent,
/// evidenced vertical support (§32.5, Test 6).
///
/// A [`HorizontalTransformReceipt`] never supplies vertical datum evidence: if
/// `admission.vertical()` is `None` or either endpoint lacks matching
/// [`VerticalEvidence`], the grade remains [`GradeOutcome::Unresolved`].
pub fn derive_grade(
    start: &ElevationSample,
    end: &ElevationSample,
    horizontal_run: Mm,
    admission: &TransformAdmission,
) -> GradeOutcome {
    if horizontal_run.get() == 0 {
        return GradeOutcome::Unresolved(GradeUnresolvedReason::ZeroHorizontalRun);
    }
    let (Some(h_start), Some(h_end)) = (start.height(), end.height()) else {
        return GradeOutcome::Unresolved(GradeUnresolvedReason::MissingHeight);
    };
    let (Some(admitted_vertical), Some(ev_start), Some(ev_end)) = (
        admission.vertical(),
        start.vertical_evidence(),
        end.vertical_evidence(),
    ) else {
        return GradeOutcome::Unresolved(GradeUnresolvedReason::MissingVerticalEvidence);
    };
    if ev_start.vertical_transform() != admitted_vertical
        || ev_end.vertical_transform() != admitted_vertical
        || ev_start.datum() != h_start.vertical_datum()
        || ev_end.datum() != h_end.vertical_datum()
        || ev_start.reference() != h_start.reference()
        || ev_end.reference() != h_end.reference()
    {
        return GradeOutcome::Unresolved(GradeUnresolvedReason::MissingVerticalEvidence);
    }
    if h_start.vertical_datum() != h_end.vertical_datum() {
        return GradeOutcome::Unresolved(GradeUnresolvedReason::VerticalDatumMismatch {
            start: h_start.vertical_datum(),
            end: h_end.vertical_datum(),
        });
    }
    if h_start.reference() != h_end.reference() {
        return GradeOutcome::Unresolved(GradeUnresolvedReason::HeightReferenceMismatch {
            start: h_start.reference(),
            end: h_end.reference(),
        });
    }
    let delta_mm = i128::from(h_end.mm()) - i128::from(h_start.mm());
    match Rational::new(delta_mm, u128::from(horizontal_run.get())) {
        Ok(ratio) => GradeOutcome::Resolved(ratio),
        Err(_) => GradeOutcome::Unresolved(GradeUnresolvedReason::ZeroHorizontalRun),
    }
}

fn encode_text(text: &str, out: &mut Vec<u8>) {
    out.extend_from_slice(&(text.len() as u64).to_be_bytes());
    out.extend_from_slice(text.as_bytes());
}

struct WireReader<'a> {
    bytes: &'a [u8],
}

impl<'a> WireReader<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], CrsWireError> {
        if len > self.bytes.len() {
            return Err(CrsWireError::Length {
                expected: len,
                actual: self.bytes.len(),
            });
        }
        let (head, tail) = self.bytes.split_at(len);
        self.bytes = tail;
        Ok(head)
    }

    fn byte(&mut self) -> Result<u8, CrsWireError> {
        Ok(self.take(1)?[0])
    }

    fn i32(&mut self) -> Result<i32, CrsWireError> {
        let raw: [u8; 4] = self.take(4)?.try_into().expect("fixed 4-byte slice");
        Ok(i32::from_be_bytes(raw))
    }

    fn i64(&mut self) -> Result<i64, CrsWireError> {
        let raw: [u8; 8] = self.take(8)?.try_into().expect("fixed 8-byte slice");
        Ok(i64::from_be_bytes(raw))
    }

    fn u64(&mut self) -> Result<u64, CrsWireError> {
        let raw: [u8; 8] = self.take(8)?.try_into().expect("fixed 8-byte slice");
        Ok(u64::from_be_bytes(raw))
    }

    fn digest(&mut self) -> Result<Digest, CrsWireError> {
        Digest::from_slice(self.take(32)?).map_err(CrsWireError::from)
    }

    fn text(&mut self) -> Result<String, CrsWireError> {
        let len = usize::try_from(self.u64()?).map_err(|_| CrsWireError::LengthOverflow)?;
        let raw = self.take(len)?;
        let text = core::str::from_utf8(raw).map_err(|_| CrsWireError::InvalidUtf8)?;
        Ok(text.to_owned())
    }

    fn linear_reference_value(&mut self) -> Result<LinearReferenceValue, CrsWireError> {
        let marker = self.text()?;
        let offset_mm = self.i64()?;
        Ok(LinearReferenceValue::new(marker, offset_mm))
    }

    fn horizontal_frame(&mut self) -> Result<HorizontalFrame, CrsWireError> {
        match self.byte()? {
            0 => Ok(HorizontalFrame::Wgs84),
            1 => Ok(HorizontalFrame::Nad83_2011),
            2 => Ok(HorizontalFrame::Nad83Csrs),
            3 => Ok(HorizontalFrame::Itrf2008),
            4 => Ok(HorizontalFrame::OtherRegistered(FrameId::from_bytes(
                self.take(4)?,
            )?)),
            5 => Ok(HorizontalFrame::Unregistered),
            tag => Err(CrsWireError::UnknownTag {
                kind: "HorizontalFrame",
                tag,
            }),
        }
    }

    fn geo_point(&mut self) -> Result<GeoPoint, CrsWireError> {
        let lon_e7 = self.i32()?;
        let lat_e7 = self.i32()?;
        let frame = self.horizontal_frame()?;
        let realization = match self.byte()? {
            0 => None,
            1 => Some(RealizationId::from_bytes(self.take(4)?)?),
            tag => {
                return Err(CrsWireError::UnknownTag {
                    kind: "Option<RealizationId>",
                    tag,
                });
            }
        };
        let coordinate_epoch = match self.byte()? {
            0 => None,
            1 => Some(CoordinateEpoch::from_bytes(self.take(4)?)?),
            tag => {
                return Err(CrsWireError::UnknownTag {
                    kind: "Option<CoordinateEpoch>",
                    tag,
                });
            }
        };
        GeoPoint::new(lon_e7, lat_e7, frame, realization, coordinate_epoch)
            .map_err(CrsWireError::from)
    }

    fn finish(self) -> Result<(), CrsWireError> {
        if self.bytes.is_empty() {
            Ok(())
        } else {
            Err(CrsWireError::Length {
                expected: 0,
                actual: self.bytes.len(),
            })
        }
    }
}
