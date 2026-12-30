//! BD-0036 test 17 `schema_types_not_redefined`: every network type that
//! `frr-net`'s build exposes is BD-0327's `frr-net::schema` type.
//!
//! Two checks. The field and signature types of the public build API are
//! compared by `TypeId`, against both `frr_net_schema` and the re-export path
//! (which `mut-net-wrap-schema` breaks). And no type defined in `frr-net/src`
//! takes the name of a type that `frr-net-schema` defines or re-exports, so a
//! local look-alike cannot drift unnoticed.

use std::{
    any::TypeId,
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use frr_core::quantity::Mm;
use frr_net::{
    cache::ServedRecord,
    carrier::{self, Carrier, CarrierLink, Census, Cut, SourceArc},
    facility::{FacilityBinding, RecordProjection},
    geodesy, narn, valid_time,
};

fn field<S, F: 'static>(_: fn(&S) -> &F) -> TypeId {
    TypeId::of::<F>()
}

#[test]
fn schema_types_not_redefined() {
    macro_rules! same {
        ($got:expr, $ty:ident) => {{
            let got = $got;
            assert_eq!(got, TypeId::of::<frr_net_schema::$ty>(), stringify!($ty));
            assert_eq!(
                got,
                TypeId::of::<frr_net::schema::$ty>(),
                concat!(stringify!($ty), " via frr_net::schema")
            );
        }};
    }
    same!(field(|l: &CarrierLink| &l.id), LinkId);
    same!(field(|l: &CarrierLink| &l.contract), IdContract);
    same!(field(|l: &CarrierLink| &l.birth), LinkBirthKey);
    same!(field(|l: &CarrierLink| &l.shape), LinkShape);
    same!(field(|c: &Cut| &c.kind), AnchorKind);
    same!(field(|c: &Carrier| &c.registry), LinkIdRegistry);
    same!(field(|s: &FacilityBinding| &s.source), SourceKey);
    same!(field(|s: &FacilityBinding| &s.contract), IdContract);
    same!(field(|s: &FacilityBinding| &s.kind), FacilityKind);
    same!(field(|s: &FacilityBinding| &s.country), Jurisdiction);
    same!(field(|r: &RecordProjection| &r.graph), Graph);
    same!(field(|r: &RecordProjection| &r.receipt), ProjectionReceipt);
    same!(
        field(|r: &ServedRecord| &r.record.receipt),
        ProjectionReceipt
    );
    assert_eq!(
        field(|r: &RecordProjection| &r.facilities),
        TypeId::of::<BTreeMap<frr_net_schema::FacilityId, FacilityBinding>>()
    );
    same!(
        field(|n: &narn::NarnCarrier| &n.coherence_ref),
        CoherenceReceiptRef
    );
    assert_eq!(
        field(|l: &CarrierLink| &l.measures),
        TypeId::of::<Vec<frr_net::schema::SourceMeasureRange>>()
    );
    assert_eq!(
        field(|c: &Carrier| &c.anchors),
        TypeId::of::<BTreeMap<u32, (frr_net::schema::AnchorId, frr_net::schema::AnchorKind)>>()
    );
    assert_eq!(
        field(|n: &narn::NarnCarrier| &n.geodesic),
        TypeId::of::<BTreeMap<u32, Mm>>()
    );
    // Signatures, by coercion to function pointers over the schema's types.
    type CoverageFn = fn(
        &frr_net::schema::ReleaseId,
        &[SourceArc],
        &[(u32, u64, u64)],
        &Census,
    )
        -> Result<frr_net::schema::CarrierCoverage, frr_net::schema::SchemaError>;
    let _: CoverageFn = carrier::coverage;
    let _: fn(
        &frr_net::schema::ValidSpan,
        valid_time::Evidence<'_>,
    ) -> Result<(), valid_time::ValidFault> = valid_time::lint;
    let _: fn(&[Vec<[i64; 2]>]) -> Option<Mm> = geodesy::length;

    // No local type takes a schema name.
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut schema = BTreeSet::new();
    let mut local = BTreeMap::new();
    rust_files(
        &manifest.join("../frr-net-schema/src"),
        &mut |path: &Path, text: &str| {
            schema.extend(defined(text, false));
            if path.ends_with("lib.rs") {
                schema.extend(reexported(text));
            }
        },
    );
    // The planted `mut-net-wrap-schema` wrapper is a deliberate redefinition;
    // it counts only when that mutant is compiled in.
    let mutant = cfg!(feature = "mut-net-wrap-schema");
    rust_files(&manifest.join("src"), &mut |path: &Path, text: &str| {
        for name in defined(text, !mutant) {
            local.insert(name, path.display().to_string());
        }
    });
    eprintln!(
        "schema names: {}; frr-net local types: {:?}",
        schema.len(),
        local.keys().collect::<Vec<_>>()
    );
    assert!(schema.contains("LinkId") && schema.contains("Graph") && schema.contains("TimeBound"));
    let clashes: Vec<_> = local
        .iter()
        .filter(|(name, _)| schema.contains(*name))
        .collect();
    assert!(
        clashes.is_empty(),
        "frr-net redefines schema types: {clashes:?}"
    );
}

fn rust_files(dir: &Path, visit: &mut dyn FnMut(&Path, &str)) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            rust_files(&path, visit);
        } else if path.extension().is_some_and(|e| e == "rs") {
            visit(&path, &fs::read_to_string(&path).unwrap());
        }
    }
}

/// Type names defined by `struct`, `enum`, `type` or `trait` items. With
/// `skip_mutant`, items inside a `mut-` feature-gated module are left out.
fn defined(text: &str, skip_mutant: bool) -> Vec<String> {
    let mut out = Vec::new();
    let (mut gated, mut inside) = (false, false);
    for line in text.lines() {
        if skip_mutant && line.starts_with("#[cfg(feature = \"mut-") {
            gated = true;
            continue;
        }
        if gated && line.starts_with("pub mod ") && line.ends_with('{') {
            inside = true;
        }
        gated = gated && line.starts_with("#[");
        if inside {
            inside = line != "}";
            continue;
        }
        let mut rest = line.trim_start();
        for prefix in ["pub(crate) ", "pub(super) ", "pub "] {
            if let Some(r) = rest.strip_prefix(prefix) {
                rest = r;
                break;
            }
        }
        for keyword in ["struct ", "enum ", "type ", "trait "] {
            if let Some(r) = rest.strip_prefix(keyword) {
                let name: String = r
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if name.starts_with(|c: char| c.is_ascii_uppercase()) {
                    out.push(name);
                }
            }
        }
    }
    out
}

/// Capitalized names in `pub use` lists.
fn reexported(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for block in text.split("pub use ").skip(1) {
        let list = block.split(';').next().unwrap_or_default();
        for word in list.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if word.starts_with(|c: char| c.is_ascii_uppercase()) {
                out.push(word.to_owned());
            }
        }
    }
    out
}
