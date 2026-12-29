//! Canonical JSON Lines at the adapter-free Waybill boundary. A layout is
//! one closed row kind. Match it by its complete set of column names, never
//! by guessing which source release the offered bytes might describe.
use super::*;
use crate::{ColumnSpec, SchemaContract, SchemaVersion, SrcId, custody::AcquisitionDisposition};
use frr_core::Digest;
use frr_store::object::BlobRef;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub struct CanonicalDecoder {
    schema: SchemaVersion,
    layouts: Vec<SchemaContract>,
    version: ParserVersion,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonRow {
    key: Vec<u8>,
    value: Value,
}

impl JsonRow {
    pub fn value(&self) -> &Value {
        &self.value
    }
}

impl CanonicalRow for JsonRow {
    fn key(&self) -> Vec<u8> {
        self.key.clone()
    }
    fn row_hash(&self) -> Digest {
        Digest::hash(&serde_json::to_vec(&self.value).expect("decoded JSON row"))
    }
}

fn invalid(row: Option<u64>) -> ParseRefusal {
    ParseRefusal {
        code: RefusalCode::from_registered(275).expect("registered interpretation refusal"),
        row,
        detail: "snapshot or row outside canonical JSON contract".into(),
    }
}

fn fixed(value: &Value) -> bool {
    match value {
        Value::Number(n) => n.is_i64() || n.is_u64(),
        Value::Array(items) => items.iter().all(fixed),
        Value::Object(obj) => obj.values().all(fixed),
        _ => true,
    }
}

fn accepts(c: &ColumnSpec, v: &Value) -> bool {
    if v.is_null() {
        return c.nullable;
    }
    match c.ty.as_str() {
        "u64" => v.is_u64(),
        "i64" => v.is_i64(),
        "text" => v.is_string(),
        "bool" => v.is_boolean(),
        "array" => v.is_array() && fixed(v),
        "object" => v.is_object() && fixed(v),
        _ => false,
    }
}

impl CanonicalDecoder {
    /// One source/schema, potentially several distinct row layouts. A layout
    /// with no unique key is a multiset (e.g. masked shipment records).
    /// Physical-unit and support declarations are bound into the parser
    /// version. The admission checks remain responsible for drift and extent.
    pub fn register(
        schema: SchemaVersion,
        layouts: Vec<SchemaContract>,
    ) -> Result<Self, ParseRefusal> {
        let mut shapes = BTreeSet::new();
        for layout in &layouts {
            let names: BTreeSet<_> = layout.columns.iter().map(|c| &c.name).collect();
            if names.is_empty()
                || names.len() != layout.columns.len()
                || layout.columns.iter().any(|c| {
                    c.name.is_empty()
                        || !c.null_tokens.is_empty()
                        || !matches!(
                            c.ty.as_str(),
                            "u64" | "i64" | "text" | "bool" | "array" | "object"
                        )
                })
                || !layout.row_kinds.is_empty()
                || layout.keys.len() > 1
                || layout.keys.iter().any(|k| {
                    k.unique_within != "snapshot"
                        || k.fields.is_empty()
                        || k.fields.iter().any(|f| !names.contains(f))
                        || k.fields.iter().collect::<BTreeSet<_>>().len() != k.fields.len()
                })
                || !shapes.insert(names)
            {
                return Err(invalid(None));
            }
        }
        if layouts.is_empty() {
            return Err(invalid(None));
        }
        let code = Digest::hash(include_bytes!("canonical.rs"));
        let binding = serde_json::to_vec(&(code, &schema, &layouts)).map_err(|_| invalid(None))?;
        Ok(Self {
            schema,
            layouts,
            version: ParserVersion(Digest::hash(&binding)),
        })
    }

    fn decode(&self, bytes: &[u8], seen: &mut BTreeSet<Vec<u8>>) -> Option<JsonRow> {
        let value: Value = serde_json::from_slice(bytes).ok()?;
        let fields = value.as_object()?;
        // Normalization at this boundary could hide duplicate keys or
        // rewrite a public report. Require the exact canonical encoding.
        if serde_json::to_vec(&value).ok()? != bytes {
            return None;
        }
        let layout = self.layouts.iter().find(|layout| {
            layout.columns.len() == fields.len()
                && layout
                    .columns
                    .iter()
                    .all(|c| fields.get(&c.name).is_some_and(|v| accepts(c, v)))
        })?;
        let key = if let Some(spec) = layout.keys.first() {
            let values: BTreeMap<_, _> = spec.fields.iter().map(|f| (f, &fields[f])).collect();
            let key = serde_json::to_vec(&values).ok()?;
            if !seen.insert(key.clone()) {
                return None;
            }
            key
        } else {
            bytes.to_vec()
        };
        Some(JsonRow { key, value })
    }
}

impl Parser for CanonicalDecoder {
    type Row = JsonRow;

    fn source(&self) -> SrcId {
        self.schema.source.clone()
    }

    fn version(&self) -> ParserVersion {
        self.version
    }

    fn parse(
        &self,
        snapshot: &Snapshot,
        blobs: &dyn BlobStore,
    ) -> Result<CanonicalTable<JsonRow>, ParseRefusal> {
        let acquisition = snapshot.manifest();
        let [blob] = acquisition.raw.as_slice() else {
            return Err(invalid(None));
        };
        if acquisition.source != self.schema.source
            || acquisition.schema != self.schema
            || matches!(
                acquisition.acquisition,
                AcquisitionDisposition::Failed { .. }
            )
            || !snapshot.verify()
        {
            return Err(invalid(None));
        }
        let bytes = blobs.read(blob).ok_or_else(|| invalid(None))?;
        if BlobRef::for_bytes(&bytes) != *blob {
            return Err(invalid(None));
        }
        let lines = bytes.strip_suffix(b"\n").ok_or_else(|| invalid(None))?;
        let mut seen = BTreeSet::new();
        let mut rows = Vec::new();
        for (index, line) in lines.split(|b| *b == b'\n').enumerate() {
            rows.push(
                self.decode(line, &mut seen)
                    .ok_or_else(|| invalid(Some(index as u64 + 1)))?,
            );
        }
        Ok(CanonicalTable::new(rows))
    }
}
