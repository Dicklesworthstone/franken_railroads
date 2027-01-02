//! BD-0037. Exercise typed holdings with the real cell transactions,
//! including an external (non-inline) object and a process-style reopen.
use frr_core::{
    Digest,
    crs::{GeoPoint, HorizontalFrame},
    key::{Sha256, SnapshotId},
    lane::{AttributionId, LicenceLane, PartnerId, PrivateScope, SrcId, Taint},
    quantity::Mm,
};
use frr_net::{
    ceiling::within_ceiling,
    schema::{
        AnchorId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, Measure,
        NativeKey, PointRef, ReleaseId, SourceKey, SpanRef, TrackSlot,
    },
};
use frr_net_sa::{
    CanonicalRow, CanonicalTable, DATABASE, Fault, Geometry, MicroGraph, MicroTrack, MicroTrackId,
    Physical, QualityMetric, Recipe, SaPageId, Turnout,
};
use frr_src::{
    Registry,
    taint::{ArtifactRead, InputManifest, Principal, ReadSet, Readable, Store, TaintRefusal},
};
use frr_store::memory::MemoryStore;
use std::{collections::BTreeSet, path::Path};

fn principal(lane: LicenceLane, inputs: Vec<Readable>) -> Principal {
    Principal::Recipe {
        lane,
        manifest: InputManifest { inputs },
    }
}

fn grants() -> Vec<Readable> {
    vec![
        Readable::Store(Store::Open),
        Readable::Store(Store::ShareAlike),
    ]
}
fn recipe() -> Recipe {
    Recipe::bind(
        &principal(LicenceLane::ShareAlike, grants()),
        &Registry::default(),
    )
    .unwrap()
}
fn table() -> CanonicalTable {
    let snapshot = SnapshotId(Sha256([1; 32]));
    let release = ReleaseId {
        source: SrcId::new("SRC-OSM-001").unwrap(),
        snapshot,
        published: None,
        data_edit: None,
    };
    let node = |id, kind| CanonicalRow {
        source: SourceKey {
            release: release.clone(),
            key: NativeKey::OsmNode { id, ver: 1 },
        },
        geometry: Geometry::Node {
            position: GeoPoint::new(
                -930000000 + i32::try_from(id).unwrap(),
                420000000,
                HorizontalFrame::Wgs84,
                None,
                None,
            )
            .unwrap(),
            physical: Some(kind),
        },
    };
    let way = CanonicalRow {
        source: SourceKey {
            release: release.clone(),
            key: NativeKey::OsmWay { id: 11, ver: 2 },
        },
        geometry: Geometry::Way {
            nodes: vec![1u64.try_into().unwrap(), 2u64.try_into().unwrap()],
        },
    };
    CanonicalTable {
        snapshot,
        manifest: Digest::hash(b"fixture split"),
        rows: vec![way, node(1, Physical::Switch), node(2, Physical::Signal)],
    }
}

fn graph(page: &CanonicalTable) -> MicroGraph {
    let key = LinkBirthKey::generated(
        page.snapshot,
        AnchorId::new(1),
        AnchorId::new(2),
        8,
        Mm::ZERO,
        Mm::new(600),
    )
    .unwrap();
    let link = LinkVersionRef {
        link: LinkIdRegistry::default().mint(&key).unwrap(),
        geometry_version: GeometryVersionId::new(Digest::hash(b"fixture geometry")),
    };
    let span = SpanRef::linear(link, Mm::ZERO, Mm::new(600), TrackSlot::Main(1)).unwrap();
    let point = PointRef::new(
        link,
        Measure::Linear { s: Mm::new(300) },
        TrackSlot::Main(1),
        None,
    )
    .unwrap();
    MicroGraph {
        tracks: vec![MicroTrack {
            id: MicroTrackId(Digest::hash(b"track")),
            way: page.rows[0].source.clone(),
            span,
        }],
        turnouts: vec![Turnout {
            node: page.rows[1].source.clone(),
            position: point,
        }],
    }
}

#[test]
fn store_separation() {
    let registry = Registry::default();
    for p in [
        principal(LicenceLane::Open, grants()),
        principal(LicenceLane::ShareAlike, vec![Readable::Store(Store::Open)]),
        principal(
            LicenceLane::ShareAlike,
            vec![Readable::Artifact(ArtifactRead {
                artifact: "a".into(),
                taint: recipe().taint().clone(),
                lic8_metric: false,
            })],
        ),
        principal(LicenceLane::Private, grants()),
        principal(
            LicenceLane::ShareAlike,
            [
                grants(),
                vec![Readable::Store(Store::Private(PrivateScope::Partner(
                    PartnerId::new(3),
                )))],
            ]
            .concat(),
        ),
        principal(
            LicenceLane::ShareAlike,
            [
                grants(),
                vec![Readable::Source(SrcId::new("SRC-OSM-999").unwrap())],
            ]
            .concat(),
        ),
    ] {
        assert_eq!(
            Recipe::bind(&p, &registry).unwrap_err(),
            Fault::Access,
            "{p:?}"
        );
    }
    let mut db = MemoryStore::new();
    let r = recipe();
    for file in [
        "store/open/open.fsqlite",
        "store/private/partner-3.fsqlite",
        "store/quarantine/odbl.fsqlite",
        "store/sharealike/../open/open.fsqlite",
        "store/sharealike/canon.db",
    ] {
        assert!(
            matches!(
                r.attach(Path::new(file), &mut db),
                Err(Fault::WrongDatabase)
            ),
            "{file}"
        );
    }
    let mut store = r.attach(Path::new(DATABASE), &mut db).unwrap();
    let saved = store.insert_canonical(table()).unwrap();
    assert_eq!(saved, store.insert_canonical(table()).unwrap());
    assert_eq!(
        store.canonical(SaPageId(Digest::hash(b"absent"))),
        Err(Fault::WrongHead)
    );
    eprintln!(
        "only {DATABASE} opened with a store grant, pinned {:?}",
        saved.head
    );
}

#[test]
fn taint_by_could_read() {
    let r = recipe();
    let mut db = MemoryStore::new();
    let _idle = r.attach(Path::new(DATABASE), &mut db).unwrap();
    let output = r.derived("calibration".into(), &Taint::default());
    eprintln!("no rows read, fitted artifact {:?}", output.taint);
    assert!(output.taint.share_alike());
    assert!(!output.taint.publishable_open());
    assert_eq!(
        within_ceiling(LicenceLane::Open, &output.taint)
            .unwrap_err()
            .code()
            .unwrap()
            .raw(),
        330
    );
    let private = Taint::new(
        BTreeSet::new(),
        false,
        BTreeSet::from([PrivateScope::Partner(PartnerId::new(1))]),
    );
    assert!(r.derived("joined".into(), &private).taint.internal_only());
}

#[test]
fn metric_terminal() {
    let r = recipe();
    let mut db = MemoryStore::new();
    let mut store = r.attach(Path::new(DATABASE), &mut db).unwrap();
    let input = store.insert_canonical(table()).unwrap();
    let metric = QualityMetric {
        open_root: Digest::hash(b"open root"),
        numerator: 3,
        denominator: 4u64.try_into().unwrap(),
    };
    let recorded = store.record_metric(input.head, metric.clone()).unwrap();
    assert!(recorded.artifact.taint.share_alike() && recorded.artifact.lic8_metric);
    assert_eq!(store.canonical(recorded.head), Err(Fault::Access));
    assert_eq!(store.micro(recorded.head), Err(Fault::Access));
    assert_eq!(
        store.record_metric(recorded.head, metric),
        Err(Fault::Access)
    );
    let artifact = recorded.artifact.artifact.clone();
    let inputs = vec![Readable::Artifact(recorded.artifact)];
    let open = principal(LicenceLane::Open, inputs.clone());
    let refused = ReadSet::for_principal(&open).unwrap_err();
    assert_eq!(refused, TaintRefusal::Lic8MetricRead { artifact });
    assert_eq!(refused.code(), Some(330));
    let sa = principal(LicenceLane::ShareAlike, [grants(), inputs].concat());
    assert_eq!(
        Recipe::bind(&sa, &Registry::default()).unwrap_err(),
        Fault::Access
    );
    eprintln!(
        "terminal scalar {:?} refused as recipe input, RC-330",
        recorded.head
    );
}

#[test]
fn micro_reopens_at_pinned_open_spans() {
    let mut db = MemoryStore::new();
    let r = recipe();
    let mut store = r.attach(Path::new(DATABASE), &mut db).unwrap();
    let page = table();
    let src = store.insert_canonical(page.clone()).unwrap();
    let expected = graph(&page);
    let saved = store.insert_micro(src.head, expected.clone()).unwrap();
    let mut reopened = db.reopen();
    let store = r.attach(Path::new(DATABASE), &mut reopened).unwrap();
    assert_eq!(store.canonical(src.head).unwrap(), page);
    let (parent, read) = store.micro(saved.head).unwrap();
    assert_eq!(parent, src.head);
    assert_eq!(read.tracks[0].link(), read.turnouts[0].position.link.link);
    assert_eq!(read, expected);
    eprintln!(
        "reopened {:?} against {:?}, link {:?}",
        saved.head,
        parent,
        read.tracks[0].link()
    );
}

#[test]
fn foreign_source_and_ambiguous_holdings_refused() {
    let mut db = MemoryStore::new();
    let r = recipe();
    let mut store = r.attach(Path::new(DATABASE), &mut db).unwrap();
    let page = table();
    let saved = store.insert_canonical(page.clone()).unwrap();
    let mut wrong = page.clone();
    wrong.rows[0].source.release.source = SrcId::new("SRC-NA-001").unwrap();
    assert_eq!(store.insert_canonical(wrong), Err(Fault::InvalidHoldings));
    let mut wrong = page.clone();
    wrong.rows.swap(1, 2);
    assert_eq!(store.insert_canonical(wrong), Err(Fault::InvalidHoldings));
    let mut wrong = page.clone();
    wrong.rows[1].source.key = NativeKey::FraNode(1);
    assert_eq!(store.insert_canonical(wrong), Err(Fault::InvalidHoldings));
    let mut wrong = graph(&page);
    wrong.tracks.push(wrong.tracks[0].clone());
    assert_eq!(
        store.insert_micro(saved.head, wrong),
        Err(Fault::InvalidHoldings)
    );
    let mut wrong = graph(&page);
    wrong.turnouts[0].node = page.rows[2].source.clone();
    assert_eq!(
        store.insert_micro(saved.head, wrong),
        Err(Fault::InvalidHoldings)
    );
    let mut wrong = graph(&page);
    wrong.tracks[0].way.release.snapshot = SnapshotId(Sha256([9; 32]));
    assert_eq!(
        store.insert_micro(saved.head, wrong),
        Err(Fault::InvalidHoldings)
    );
    assert_eq!(store.canonical(saved.head).unwrap(), page);
    eprintln!(
        "rejected foreign key, order, duplicate, signal-as-switch and snapshot substitutions"
    );
}

#[test]
fn staged_page_retains_attribution() {
    let mut db = MemoryStore::new();
    let taint = Taint::new(
        BTreeSet::from([AttributionId::new(Digest::hash(b"fixture attribution"))]),
        false,
        BTreeSet::new(),
    );
    let extra = Readable::Artifact(ArtifactRead {
        artifact: "attributed input".into(),
        taint,
        lic8_metric: false,
    });
    let p = principal(LicenceLane::ShareAlike, [grants(), vec![extra]].concat());
    let r = Recipe::bind(&p, &Registry::default()).unwrap();
    let mut page = table();
    if let Geometry::Way { nodes } = &mut page.rows[0].geometry {
        *nodes = (1u64..40000).map(|n| n.try_into().unwrap()).collect();
    }
    assert!(serde_json::to_vec(&page).unwrap().len() > 65536);
    let mut store = r.attach(Path::new(DATABASE), &mut db).unwrap();
    let saved = store.insert_canonical(page.clone()).unwrap();
    assert_eq!(saved, store.insert_canonical(page.clone()).unwrap());
    let mut reopened = db.reopen();
    assert_eq!(
        recipe()
            .attach(Path::new(DATABASE), &mut reopened)
            .unwrap()
            .canonical(saved.head),
        Err(Fault::Access)
    );
    assert_eq!(
        r.attach(Path::new(DATABASE), &mut reopened)
            .unwrap()
            .canonical(saved.head)
            .unwrap(),
        page
    );
    eprintln!(
        "staged page {:?} denied to the narrower manifest after reopen",
        saved.head
    );
}

// Inventory public declarations across the shipping modules. The only
// conditional item is the planted entry point. Unknown cfgs are inspected.
#[test]
fn no_export_symbol() {
    use syn::{ImplItemFn, ItemFn, UseTree, Visibility, visit::Visit};
    #[derive(Default)]
    struct Surface {
        symbols: Vec<String>,
    }
    impl Surface {
        fn add(&mut self, vis: &Visibility, name: &syn::Ident) {
            if matches!(vis, Visibility::Public(_)) {
                self.symbols.push(name.to_string());
            }
        }
    }
    impl<'a> Visit<'a> for Surface {
        fn visit_item_fn(&mut self, f: &'a ItemFn) {
            let planted = f.attrs.iter().any(|attr| {
                if !attr.path().is_ident("cfg") {
                    return false;
                }
                let Ok(condition) = attr.parse_args::<syn::MetaNameValue>() else {
                    return false;
                };
                let syn::Expr::Lit(value) = condition.value else {
                    return false;
                };
                condition.path.is_ident("feature")
                    && matches!(value.lit,syn::Lit::Str(s) if s.value()=="mut-sa-export")
            });
            if planted && !cfg!(feature = "mut-sa-export") {
                return;
            }
            self.add(&f.vis, &f.sig.ident);
        }
        fn visit_impl_item_fn(&mut self, f: &'a ImplItemFn) {
            self.add(&f.vis, &f.sig.ident);
        }
        fn visit_item_use(&mut self, u: &'a syn::ItemUse) {
            fn walk(t: &UseTree, items: &mut Vec<String>) {
                match t {
                    UseTree::Path(p) => walk(&p.tree, items),
                    UseTree::Group(g) => {
                        for path in &g.items {
                            walk(path, items);
                        }
                    }
                    UseTree::Rename(r) => items.push(r.rename.to_string()),
                    UseTree::Name(n) => items.push(n.ident.to_string()),
                    UseTree::Glob(_) => panic!("unbounded public glob"),
                }
            }
            if matches!(u.vis, Visibility::Public(_)) {
                walk(&u.tree, &mut self.symbols);
            }
        }
    }
    fn visit(dir: &Path, surface: &mut Surface) {
        for file in std::fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            if path.is_dir() {
                visit(&path, surface)
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                surface
                    .visit_file(&syn::parse_file(&std::fs::read_to_string(path).unwrap()).unwrap());
            }
        }
    }
    let mut surface = Surface::default();
    visit(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut surface,
    );
    surface.symbols.sort();
    #[cfg(feature = "mut-sa-export")]
    assert_eq!(
        frr_net_sa::export(&QualityMetric {
            open_root: Digest::hash(b"fixture"),
            numerator: 3,
            denominator: 4u64.try_into().unwrap()
        }),
        3
    );
    eprintln!(
        "SA_SURFACE {}",
        serde_json::to_string(&surface.symbols).unwrap()
    );
    assert_eq!(
        surface.symbols,
        [
            "CanonicalRow",
            "CanonicalTable",
            "DATABASE",
            "Geometry",
            "Holdings",
            "MicroGraph",
            "MicroTrack",
            "MicroTrackId",
            "Physical",
            "QualityMetric",
            "Receipt",
            "SaPageId",
            "Turnout",
            "attach",
            "bind",
            "canonical",
            "derived",
            "insert_canonical",
            "insert_micro",
            "link",
            "micro",
            "project",
            "record_metric",
            "taint"
        ]
    );
}
