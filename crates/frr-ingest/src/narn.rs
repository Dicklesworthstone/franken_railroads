//! NTAD North American Rail Network lines (SRC-NA-001) and nodes (SRC-NA-002),
//! BD-0032.2, read from the ArcGIS feature-service capture that WP-02 took at
//! Week 0 (BTS / FRA, public domain; credit FRA and BTS).
//!
//! A snapshot's raw blobs are, in order, the layer description, the layer's
//! object-id list and the query pages. Schema 1.0 of each layer is its field
//! list (names and ArcGIS types) as captured; a layer description or page with
//! any other field list is refused (CV-6), as is a page in another spatial
//! reference than EPSG:4326, a truncated page, or pages that do not hold every
//! listed object id exactly once (an ID-chunked read is checked for coverage,
//! never assumed complete).
//!
//! - **Values.** Text and integers as published; a null stays `None`, and an
//!   attribute whose JSON type is not its field's is refused. Doubles
//!   (`MILES`, `KM`, coordinates) are kept as the shortest decimal text that
//!   reads back as the published double. `MILES` is also given in millimetres
//!   (1 mile = 1,609,344 mm, rounded half up). The service's computed
//!   `Shape__Length` (in degrees) is not kept.
//! - **Owners.** `RROWNER1`–`RROWNER3` cover "dispatching (operational
//!   control), maintenance responsibility, and/or property ownership" (NTAD
//!   dictionary): they are kept as owner role candidates, in order, and never
//!   read as an operating claim. `TRKRGHTS1`–`TRKRGHTS9` are kept as trackage
//!   rights holders, in order. Nulls are left out of both lists.
//! - **Keys.** An arc is keyed by `FRAARCID`, a node by `FRANODEID`. `OBJECTID`
//!   is kept but belongs to this copy of the layer.
//! - **Boundaries.** A node's `BNDRY` code is kept as published (dictionary: 1
//!   state, 2 international, 3 county boundary).
//!
//! [`integrity`] counts the arcs whose end nodes resolve against a nodes table;
//! [`crate::narn_set`] files the release set's coherence receipt.

use std::collections::BTreeSet;

use frr_core::{
    digest::ContentHash,
    quantity::{Rational, Rounding},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{
    BlobRef, BlobStore, CanonicalRow, CanonicalTable, ParseRefusal, Parser, ParserVersion,
    SchemaVersion, Snapshot, SrcId, refusal,
};

/// The lines layer's fields (SRC-NA-001 schema 1.0), as captured.
pub const LINE_FIELDS: [(&str, &str); 34] = [
    ("OBJECTID", "esriFieldTypeOID"),
    ("FRAARCID", "esriFieldTypeInteger"),
    ("FRFRANODE", "esriFieldTypeInteger"),
    ("TOFRANODE", "esriFieldTypeInteger"),
    ("STFIPS", "esriFieldTypeString"),
    ("CNTYFIPS", "esriFieldTypeString"),
    ("STCNTYFIPS", "esriFieldTypeString"),
    ("STATEAB", "esriFieldTypeString"),
    ("COUNTRY", "esriFieldTypeString"),
    ("FRADISTRCT", "esriFieldTypeSmallInteger"),
    ("RROWNER1", "esriFieldTypeString"),
    ("RROWNER2", "esriFieldTypeString"),
    ("RROWNER3", "esriFieldTypeString"),
    ("TRKRGHTS1", "esriFieldTypeString"),
    ("TRKRGHTS2", "esriFieldTypeString"),
    ("TRKRGHTS3", "esriFieldTypeString"),
    ("TRKRGHTS4", "esriFieldTypeString"),
    ("TRKRGHTS5", "esriFieldTypeString"),
    ("TRKRGHTS6", "esriFieldTypeString"),
    ("TRKRGHTS7", "esriFieldTypeString"),
    ("TRKRGHTS8", "esriFieldTypeString"),
    ("TRKRGHTS9", "esriFieldTypeString"),
    ("DIVISION", "esriFieldTypeString"),
    ("SUBDIV", "esriFieldTypeString"),
    ("BRANCH", "esriFieldTypeString"),
    ("YARDNAME", "esriFieldTypeString"),
    ("PASSNGR", "esriFieldTypeString"),
    ("STRACNET", "esriFieldTypeString"),
    ("TRACKS", "esriFieldTypeInteger"),
    ("NET", "esriFieldTypeString"),
    ("MILES", "esriFieldTypeDouble"),
    ("KM", "esriFieldTypeDouble"),
    ("TIMEZONE", "esriFieldTypeString"),
    ("Shape__Length", "esriFieldTypeDouble"),
];

/// The nodes layer's fields (SRC-NA-002 schema 1.0), as captured.
pub const NODE_FIELDS: [(&str, &str); 11] = [
    ("OBJECTID", "esriFieldTypeOID"),
    ("FRANODEID", "esriFieldTypeInteger"),
    ("COUNTRY", "esriFieldTypeString"),
    ("STATE", "esriFieldTypeString"),
    ("STFIPS", "esriFieldTypeString"),
    ("CTYFIPS", "esriFieldTypeString"),
    ("STCYFIPS", "esriFieldTypeString"),
    ("FRADISTRCT", "esriFieldTypeSmallInteger"),
    ("PASSNGR", "esriFieldTypeString"),
    ("PASSNGRSTN", "esriFieldTypeString"),
    ("BNDRY", "esriFieldTypeSmallInteger"),
];

fn schema(source: &str) -> SchemaVersion {
    SchemaVersion {
        source: SrcId::new(source).expect("static source id"),
        major: 1,
        minor: 0,
    }
}

/// SRC-NA-001 schema 1.0.
pub fn lines_schema() -> SchemaVersion {
    schema("SRC-NA-001")
}

/// SRC-NA-002 schema 1.0.
pub fn nodes_schema() -> SchemaVersion {
    schema("SRC-NA-002")
}

/// A vertex or point: longitude and latitude in EPSG:4326, as decimal text.
pub type Position = [String; 2];

/// One NARN arc.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NarnArc {
    /// `FRAARCID`.
    pub arc: i64,
    /// `OBJECTID` in this copy of the layer.
    pub object_id: i64,
    /// `FRFRANODE`.
    pub from_node: i64,
    /// `TOFRANODE`.
    pub to_node: i64,
    pub country: String,
    /// `STATEAB`.
    pub state: Option<String>,
    pub state_fips: Option<String>,
    pub county_fips: Option<String>,
    pub state_county_fips: Option<String>,
    pub fra_district: Option<i64>,
    /// `RROWNER1`–`RROWNER3`: dispatching, maintenance or property roles,
    /// unresolved; never an operating claim.
    pub owner_candidates: Vec<String>,
    /// `TRKRGHTS1`–`TRKRGHTS9`.
    pub trackage_rights: Vec<String>,
    pub division: Option<String>,
    pub subdivision: Option<String>,
    pub branch: Option<String>,
    /// `YARDNAME`.
    pub yard: Option<String>,
    /// `PASSNGR`.
    pub passenger: Option<String>,
    pub stracnet: Option<String>,
    /// `TRACKS`, the main tracks.
    pub tracks: Option<i64>,
    pub net: Option<String>,
    pub miles: Option<String>,
    /// `MILES` in millimetres.
    pub length_mm: Option<i64>,
    pub km: Option<String>,
    pub timezone: Option<String>,
    /// The polyline's paths, vertices in published order.
    pub paths: Vec<Vec<Position>>,
}

/// One NARN node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NarnNode {
    /// `FRANODEID`.
    pub node: i64,
    /// `OBJECTID` in this copy of the layer.
    pub object_id: i64,
    pub country: String,
    pub state: Option<String>,
    pub state_fips: Option<String>,
    pub county_fips: Option<String>,
    pub state_county_fips: Option<String>,
    pub fra_district: Option<i64>,
    /// `PASSNGR`.
    pub passenger: Option<String>,
    /// `PASSNGRSTN`.
    pub passenger_station: Option<String>,
    /// `BNDRY`.
    pub boundary: Option<i64>,
    pub point: Position,
}

impl CanonicalRow for NarnArc {
    fn key(&self) -> Vec<u8> {
        self.arc.to_string().into_bytes()
    }

    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(self).expect("NARN arc has only JSON scalars"))
    }
}

impl CanonicalRow for NarnNode {
    fn key(&self) -> Vec<u8> {
        self.node.to_string().into_bytes()
    }

    fn row_hash(&self) -> ContentHash {
        ContentHash::hash(&serde_json::to_vec(self).expect("NARN node has only JSON scalars"))
    }
}

#[derive(Deserialize, PartialEq)]
struct Field {
    name: String,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct Layer {
    fields: Vec<Field>,
}

#[derive(Deserialize)]
struct Ids {
    #[serde(rename = "objectIdFieldName")]
    id_field: String,
    #[serde(rename = "objectIds")]
    ids: Vec<i64>,
}

#[derive(Deserialize)]
struct Reference {
    wkid: i64,
    #[serde(rename = "latestWkid")]
    latest: Option<i64>,
}

#[derive(Deserialize)]
struct Feature {
    attributes: Map<String, Value>,
    geometry: Option<Value>,
}

#[derive(Deserialize)]
struct Page {
    #[serde(rename = "geometryType")]
    geometry_type: String,
    #[serde(rename = "spatialReference")]
    reference: Reference,
    fields: Vec<Field>,
    features: Vec<Feature>,
    #[serde(rename = "exceededTransferLimit", default)]
    exceeded: bool,
}

fn same_fields(got: &[Field], want: &[(&str, &str)]) -> bool {
    got.len() == want.len()
        && got
            .iter()
            .zip(want)
            .all(|(f, (name, kind))| f.name == *name && f.kind == *kind)
}

/// Every feature of a layer capture, checked against the registered fields,
/// the geometry type, EPSG:4326 and the object-id list.
fn features(
    layer: &[u8],
    ids: &[u8],
    pages: &[Vec<u8>],
    fields: &[(&str, &str)],
    geometry: &str,
) -> Result<Vec<Feature>, ParseRefusal> {
    let layer: Layer = serde_json::from_slice(layer)
        .map_err(|_| refusal(None, "layout: the layer description is not ArcGIS JSON"))?;
    if !same_fields(&layer.fields, fields) {
        return Err(refusal(
            None,
            "layout: the layer's fields match no registered NARN schema",
        ));
    }
    let ids: Ids = serde_json::from_slice(ids)
        .map_err(|_| refusal(None, "layout: the object-id list is not ArcGIS JSON"))?;
    if ids.id_field != "OBJECTID" {
        return Err(refusal(None, "layout: the object ids are not OBJECTID"));
    }
    let listed: BTreeSet<i64> = ids.ids.iter().copied().collect();
    if listed.len() != ids.ids.len() {
        return Err(refusal(None, "coverage: the object-id list repeats an id"));
    }
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for page in pages {
        let page: Page = serde_json::from_slice(page)
            .map_err(|_| refusal(None, "layout: a page is not ArcGIS JSON"))?;
        if !same_fields(&page.fields, fields) || page.geometry_type != geometry {
            return Err(refusal(
                None,
                "layout: a page's fields match no registered NARN schema",
            ));
        }
        if page.reference.wkid != 4326 || page.reference.latest.is_some_and(|w| w != 4326) {
            return Err(refusal(None, "layout: a page is not in EPSG:4326"));
        }
        if page.exceeded {
            return Err(refusal(None, "coverage: a page was truncated"));
        }
        for feature in page.features {
            let id = feature
                .attributes
                .get("OBJECTID")
                .and_then(Value::as_i64)
                .ok_or_else(|| refusal(None, "values: a feature without its OBJECTID"))?;
            if !seen.insert(id) {
                return Err(refusal(None, "coverage: two pages hold one object id"));
            }
            out.push(feature);
        }
    }
    if seen != listed {
        return Err(refusal(
            None,
            "coverage: the pages do not hold exactly the listed object ids",
        ));
    }
    Ok(out)
}

/// A feature's attributes, read by their registered types.
struct Attributes<'a> {
    map: &'a Map<String, Value>,
    at: Option<u64>,
}

impl Attributes<'_> {
    fn get(&self, name: &str) -> Result<&Value, ParseRefusal> {
        self.map
            .get(name)
            .ok_or_else(|| refusal(self.at, "layout: a feature lacks a registered attribute"))
    }

    fn text(&self, name: &str) -> Result<Option<String>, ParseRefusal> {
        match self.get(name)? {
            Value::Null => Ok(None),
            Value::String(s) => Ok(Some(s.clone())),
            _ => Err(refusal(
                self.at,
                "values: a text attribute holds another type",
            )),
        }
    }

    fn int(&self, name: &str) -> Result<Option<i64>, ParseRefusal> {
        match self.get(name)? {
            Value::Null => Ok(None),
            v => v
                .as_i64()
                .map(Some)
                .ok_or_else(|| refusal(self.at, "values: an integer attribute holds another type")),
        }
    }

    /// A double attribute as its plain decimal text.
    fn double(&self, name: &str) -> Result<Option<String>, ParseRefusal> {
        match self.get(name)? {
            Value::Null => Ok(None),
            v => number_text(v)
                .map(Some)
                .ok_or_else(|| refusal(self.at, "values: a double attribute holds another type")),
        }
    }

    fn required<T>(&self, v: Option<T>) -> Result<T, ParseRefusal> {
        v.ok_or_else(|| refusal(self.at, "values: a key, end node or country is null"))
    }

    fn list(&self, prefix: &str, n: usize) -> Result<Vec<String>, ParseRefusal> {
        let mut out = Vec::new();
        for k in 1..=n {
            if let Some(v) = self.text(&format!("{prefix}{k}"))? {
                out.push(v);
            }
        }
        Ok(out)
    }
}

/// The plain decimal text of a JSON number: the shortest digits that read
/// back as the parsed double, with no exponent (`48`, `0.00001`). serde_json
/// parses doubles correctly rounded (`float_roundtrip`) and prints their
/// shortest digits; this function only moves the decimal point, so no float
/// arithmetic happens here. `None` for anything but a number.
pub fn number_text(v: &Value) -> Option<String> {
    let Value::Number(n) = v else {
        return None;
    };
    let printed = n.to_string();
    let (negative, unsigned) = match printed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, printed.as_str()),
    };
    let (mantissa, exponent) = match unsigned.split_once(['e', 'E']) {
        Some((m, e)) => (m, e.parse::<i64>().ok()?),
        None => (unsigned, 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all = [whole, fraction].concat();
    let significant = all.trim_start_matches('0');
    // The decimal point's position, counted from the first significant digit.
    let point = i64::try_from(whole.len()).ok()? + exponent
        - i64::try_from(all.len() - significant.len()).ok()?;
    let significant = significant.trim_end_matches('0');
    let mut out = String::from(if negative { "-" } else { "" });
    if significant.is_empty() {
        out.push('0');
    } else if point <= 0 {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', usize::try_from(-point).ok()?));
        out.push_str(significant);
    } else {
        let point = usize::try_from(point).ok()?;
        if point >= significant.len() {
            out.push_str(significant);
            out.extend(std::iter::repeat_n('0', point - significant.len()));
        } else {
            out.push_str(&significant[..point]);
            out.push('.');
            out.push_str(&significant[point..]);
        }
    }
    Some(out)
}

/// Miles in millimetres, rounded half up in exact decimal arithmetic; `None`
/// for a negative distance, malformed text or a length too large to hold.
pub fn miles_mm(miles: &str) -> Option<i64> {
    let miles = crate::units::decimal(miles).ok()?;
    if miles < Rational::ZERO {
        return None;
    }
    let (mm, _) = miles
        .checked_mul(Rational::from_integer(1_609_344))
        .ok()?
        .checked_add(Rational::new(1, 2).ok()?)
        .ok()?
        .rounded(Rounding::Floor)
        .ok()?;
    i64::try_from(mm).ok()
}

fn position(v: &Value, at: Option<u64>) -> Result<Position, ParseRefusal> {
    let bad = || refusal(at, "values: a vertex is not a longitude and latitude");
    match v.as_array().map(Vec::as_slice) {
        Some([x, y]) => Ok([
            number_text(x).ok_or_else(bad)?,
            number_text(y).ok_or_else(bad)?,
        ]),
        _ => Err(bad()),
    }
}

fn paths(geometry: Option<&Value>, at: Option<u64>) -> Result<Vec<Vec<Position>>, ParseRefusal> {
    let bad = || refusal(at, "values: an arc without polyline paths");
    let paths = geometry
        .and_then(|g| g.get("paths"))
        .and_then(Value::as_array)
        .filter(|p| !p.is_empty())
        .ok_or_else(bad)?;
    paths
        .iter()
        .map(|path| -> Result<Vec<Position>, ParseRefusal> {
            path.as_array()
                .filter(|p| p.len() >= 2)
                .ok_or_else(bad)?
                .iter()
                .map(|v| position(v, at))
                .collect()
        })
        .collect()
}

/// Interpret a lines capture: the layer description, the object-id list and
/// the query pages.
pub fn lines(
    layer: &[u8],
    ids: &[u8],
    pages: &[Vec<u8>],
) -> Result<CanonicalTable<NarnArc>, ParseRefusal> {
    let features = features(layer, ids, pages, &LINE_FIELDS, "esriGeometryPolyline")?;
    let mut keys = BTreeSet::new();
    let mut rows = Vec::with_capacity(features.len());
    for (n, f) in features.iter().enumerate() {
        let a = Attributes {
            map: &f.attributes,
            at: u64::try_from(n + 1).ok(),
        };
        let miles = a.double("MILES")?;
        let length_mm = miles.as_deref().and_then(miles_mm);
        let row = NarnArc {
            arc: a.required(a.int("FRAARCID")?)?,
            object_id: a.required(a.int("OBJECTID")?)?,
            from_node: a.required(a.int("FRFRANODE")?)?,
            to_node: a.required(a.int("TOFRANODE")?)?,
            country: a.required(a.text("COUNTRY")?)?,
            state: a.text("STATEAB")?,
            state_fips: a.text("STFIPS")?,
            county_fips: a.text("CNTYFIPS")?,
            state_county_fips: a.text("STCNTYFIPS")?,
            fra_district: a.int("FRADISTRCT")?,
            owner_candidates: a.list("RROWNER", 3)?,
            trackage_rights: a.list("TRKRGHTS", 9)?,
            division: a.text("DIVISION")?,
            subdivision: a.text("SUBDIV")?,
            branch: a.text("BRANCH")?,
            yard: a.text("YARDNAME")?,
            passenger: a.text("PASSNGR")?,
            stracnet: a.text("STRACNET")?,
            tracks: a.int("TRACKS")?,
            net: a.text("NET")?,
            miles,
            length_mm,
            km: a.double("KM")?,
            timezone: a.text("TIMEZONE")?,
            paths: paths(f.geometry.as_ref(), a.at)?,
        };
        // Type-checked, not kept.
        a.double("Shape__Length")?;
        if !keys.insert(row.arc) {
            return Err(refusal(a.at, "key: two arcs share a FRAARCID"));
        }
        rows.push(row);
    }
    Ok(CanonicalTable::new(rows))
}

/// Interpret a nodes capture: the layer description, the object-id list and
/// the query pages.
pub fn nodes(
    layer: &[u8],
    ids: &[u8],
    pages: &[Vec<u8>],
) -> Result<CanonicalTable<NarnNode>, ParseRefusal> {
    let features = features(layer, ids, pages, &NODE_FIELDS, "esriGeometryPoint")?;
    let mut keys = BTreeSet::new();
    let mut rows = Vec::with_capacity(features.len());
    for (n, f) in features.iter().enumerate() {
        let a = Attributes {
            map: &f.attributes,
            at: u64::try_from(n + 1).ok(),
        };
        let bad = || refusal(a.at, "values: a node without a point");
        let g = f.geometry.as_ref().ok_or_else(bad)?;
        let coordinate = |name: &str| g.get(name).and_then(number_text);
        let row = NarnNode {
            node: a.required(a.int("FRANODEID")?)?,
            object_id: a.required(a.int("OBJECTID")?)?,
            country: a.required(a.text("COUNTRY")?)?,
            state: a.text("STATE")?,
            state_fips: a.text("STFIPS")?,
            county_fips: a.text("CTYFIPS")?,
            state_county_fips: a.text("STCYFIPS")?,
            fra_district: a.int("FRADISTRCT")?,
            passenger: a.text("PASSNGR")?,
            passenger_station: a.text("PASSNGRSTN")?,
            boundary: a.int("BNDRY")?,
            point: [
                coordinate("x").ok_or_else(bad)?,
                coordinate("y").ok_or_else(bad)?,
            ],
        };
        if !keys.insert(row.node) {
            return Err(refusal(a.at, "key: two nodes share a FRANODEID"));
        }
        rows.push(row);
    }
    Ok(CanonicalTable::new(rows))
}

/// How many arcs' end nodes resolve against a nodes table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Integrity {
    pub arcs: u64,
    /// Both end nodes resolve.
    pub resolved: u64,
    /// Arcs whose from node does not resolve.
    pub dangling_from: u64,
    /// Arcs whose to node does not resolve.
    pub dangling_to: u64,
    /// Arcs with at least one end node unresolved.
    pub dangling: u64,
}

/// Count resolving and dangling arcs.
pub fn integrity(arcs: &[NarnArc], nodes: &[NarnNode]) -> Integrity {
    let known: BTreeSet<i64> = nodes.iter().map(|n| n.node).collect();
    let mut out = Integrity {
        arcs: 0,
        resolved: 0,
        dangling_from: 0,
        dangling_to: 0,
        dangling: 0,
    };
    for arc in arcs {
        let from = known.contains(&arc.from_node);
        let to = known.contains(&arc.to_node);
        out.arcs += 1;
        out.dangling_from += u64::from(!from);
        out.dangling_to += u64::from(!to);
        if from && to {
            out.resolved += 1;
        } else {
            out.dangling += 1;
        }
    }
    out
}

fn version() -> ParserVersion {
    ParserVersion(ContentHash::hash(
        ContentHash::hash(include_bytes!("narn.rs")).as_bytes(),
    ))
}

/// Both NARN layers use the same ordered ArcGIS capture format.
struct CaptureBlobs {
    layer: Vec<u8>,
    ids: Vec<u8>,
    pages: Vec<Vec<u8>>,
}

fn capture(
    snapshot: &Snapshot,
    blobs: &dyn BlobStore,
    schema: SchemaVersion,
) -> Result<CaptureBlobs, ParseRefusal> {
    let manifest = snapshot.manifest();
    if manifest.source != schema.source {
        return Err(refusal(None, "snapshot source is not this dataset's"));
    }
    if manifest.schema != schema {
        return Err(refusal(
            None,
            "layout: schema version matches no registered NARN layer",
        ));
    }
    let mut raw = Vec::with_capacity(manifest.raw.len());
    for blob in &manifest.raw {
        let bytes = blobs
            .read(blob)
            .ok_or_else(|| refusal(None, "capture blob unavailable"))?;
        if BlobRef::for_bytes(&bytes) != *blob {
            return Err(refusal(None, "capture blob hash mismatch"));
        }
        raw.push(bytes);
    }
    if raw.len() < 3 {
        return Err(refusal(
            None,
            "expected a layer description, an object-id list and at least one page",
        ));
    }
    let pages = raw.split_off(2);
    let ids = raw.pop().expect("two blobs remain");
    let layer = raw.pop().expect("one blob remains");
    Ok(CaptureBlobs { layer, ids, pages })
}

/// The SRC-NA-001 parser.
pub struct NarnLinesParser;

impl Parser for NarnLinesParser {
    type Row = NarnArc;

    fn source(&self) -> SrcId {
        lines_schema().source
    }

    fn version(&self) -> ParserVersion {
        version()
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<NarnArc>, ParseRefusal> {
        let raw = capture(snapshot, blobs, lines_schema())?;
        lines(&raw.layer, &raw.ids, &raw.pages)
    }
}

/// The SRC-NA-002 parser.
pub struct NarnNodesParser;

impl Parser for NarnNodesParser {
    type Row = NarnNode;

    fn source(&self) -> SrcId {
        nodes_schema().source
    }

    fn version(&self) -> ParserVersion {
        version()
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<NarnNode>, ParseRefusal> {
        let raw = capture(snapshot, blobs, nodes_schema())?;
        nodes(&raw.layer, &raw.ids, &raw.pages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(json: &str) -> String {
        number_text(&serde_json::from_str(json).unwrap()).unwrap()
    }

    #[test]
    fn decimals_read_back() {
        let values = [
            0.748608041862279_f64,
            -113.813216686629,
            1.0e-5,
            1.5e-7,
            48.0,
            0.0,
            1.0e16,
            1.23456e22,
            -42.019051600371,
        ];
        for v in values {
            // Written in scientific notation, read back as plain text equal to
            // Rust's shortest float display.
            let t = text(&format!("{v:e}"));
            assert_eq!(t, format!("{v}"));
            assert_eq!(t.parse::<f64>().unwrap(), v, "{t}");
        }
        assert_eq!(text("48.0"), "48");
        assert_eq!(text("1e-5"), "0.00001");
        assert_eq!(text("-0.0"), "-0");
        assert_eq!(text("7"), "7");
        assert_eq!(number_text(&Value::from("1.5")), None);
    }

    #[test]
    fn miles_to_millimetres() {
        assert_eq!(miles_mm("1"), Some(1_609_344));
        assert_eq!(miles_mm("0.748608041862279"), Some(1_204_768));
        // 0.50002 mm rounds up; 0.49986 mm rounds down.
        assert_eq!(miles_mm("0.0000003107"), Some(1));
        assert_eq!(miles_mm("0.0000003106"), Some(0));
        assert_eq!(miles_mm("-0.1"), None);
        assert_eq!(miles_mm("1e3"), None);
    }
}
