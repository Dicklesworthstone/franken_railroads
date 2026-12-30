//! Read the handler declarations from Rust syntax. Declarations must
//! be explicit so computed or ambiguous edges cannot disappear silently.

use super::{Edges, EventKind};
use std::{collections::BTreeSet, fs, path::Path, sync::OnceLock};
use syn::{Expr, ImplItem, ItemImpl, Lit, Stmt, visit::Visit};

#[derive(Default)]
struct Declarations {
    edges: Edges,
    forwarding: usize,
}

fn kind(expr: &Expr) -> EventKind {
    let Expr::Lit(syn::ExprLit {
        lit: Lit::Int(number),
        ..
    }) = expr
    else {
        panic!("same-tick edges require literal top-level declaration indices");
    };
    EventKind::from_index(number.base10_parse().unwrap()).expect("unknown event kind")
}

fn sources(body: &ItemImpl) -> BTreeSet<EventKind> {
    let mut kinds = body.items.iter().filter_map(|item| match item {
        ImplItem::Fn(method) if method.sig.ident == "kind" => Some(&method.block.stmts),
        _ => None,
    });
    let Some([Stmt::Expr(expr, _)]) = kinds.next().map(Vec::as_slice) else {
        panic!("an adapter with same-tick edges must identify its source kind unambiguously");
    };
    assert!(kinds.next().is_none());
    // A single production adapter can carry several outer kinds. Accept
    // only an exhaustive match on self with a direct, name-checked literal
    // per variant. No fallback, guard, delegated call or computed tag.
    let Expr::Match(branch) = expr else {
        return BTreeSet::from([kind(expr)]);
    };
    assert!(matches!(branch.expr.as_ref(), Expr::Path(p) if p.path.is_ident("self")));
    let mut found = BTreeSet::new();
    for arm in &branch.arms {
        assert!(arm.guard.is_none() && arm.attrs.is_empty());
        let syn::Pat::TupleStruct(pat) = &arm.pat else {
            panic!("expected an outer event variant");
        };
        assert_eq!(pat.path.segments.len(), 2);
        assert_eq!(pat.path.segments[0].ident, "Self");
        assert_eq!(pat.elems.len(), 1);
        assert!(matches!(&pat.elems[0], syn::Pat::Wild(_)));
        let tag = kind(&arm.body);
        assert_eq!(
            pat.path.segments[1].ident.to_string(),
            format!("{tag:?}"),
            "wrong source kind"
        );
        assert!(found.insert(tag), "duplicate source declaration");
    }
    assert!(!found.is_empty());
    found
}

fn declared(item: &syn::ImplItemConst) -> Vec<EventKind> {
    if cfg!(feature = "mut-registry-from-comments") {
        eprintln!("MUTANT_ACTIVATED: mut-registry-from-comments");
        let mut children = Vec::new();
        for attr in &item.attrs {
            if attr.path().is_ident("doc")
                && let syn::Meta::NameValue(meta) = &attr.meta
                && let Expr::Lit(syn::ExprLit {
                    lit: Lit::Str(text),
                    ..
                }) = &meta.value
                && let Some(indices) = text.value().trim().strip_prefix("SAME_TICK:")
            {
                for word in indices.split_whitespace() {
                    children.push(EventKind::from_index(word.parse().unwrap()).unwrap());
                }
            }
        }
        return children;
    }
    let Expr::Reference(reference) = &item.expr else {
        panic!("SAME_TICK must be an explicit slice");
    };
    let Expr::Array(children) = &*reference.expr else {
        panic!("SAME_TICK must use declaration indices");
    };
    children.elems.iter().map(kind).collect()
}

impl<'ast> Visit<'ast> for Declarations {
    fn visit_item_impl(&mut self, body: &'ast ItemImpl) {
        let Some((_, path, _)) = &body.trait_ else {
            return;
        };
        let name = &path.segments.last().unwrap().ident;
        if name != "Payload" && name != "Handler" {
            return;
        }
        for item in &body.items {
            let ImplItem::Const(item) = item else {
                continue;
            };
            if item.ident != "SAME_TICK" {
                continue;
            }
            if name == "Handler" {
                // The closure adapter forwards precisely the declaration
                // of its payload. Do not accept a silent replacement by [].
                let Expr::Path(expr) = &item.expr else {
                    panic!("lost Handler::SAME_TICK forwarding")
                };
                let names: Vec<_> = expr
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect();
                assert_eq!(names, ["P", "SAME_TICK"]);
                self.forwarding += 1;
            } else {
                let mut seen = Edges::new();
                let children = declared(item);
                for source in sources(body) {
                    for &child in &children {
                        let edge = (source, child);
                        assert!(seen.insert(edge), "repeated handler declaration {edge:?}");
                        self.edges.insert(edge);
                    }
                }
            }
        }
    }
}

fn scan(dir: &Path, handlers: &mut Declarations) {
    for file in fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        if path.is_dir() {
            scan(&path, handlers);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(&path).unwrap();
            if text.contains("SAME_TICK") {
                handlers.visit_file(
                    &syn::parse_file(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
                );
            }
        }
    }
}

pub(super) fn handlers() -> &'static Edges {
    static EDGES: OnceLock<Edges> = OnceLock::new();
    EDGES.get_or_init(|| {
        let mut declarations = Declarations::default();
        scan(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut declarations,
        );
        assert_eq!(
            declarations.forwarding, 1,
            "kernel Handler declaration changed"
        );
        declarations.edges
    })
}

#[test]
fn docs_cannot_declare_reactions() {
    let code = r"
        impl Payload for Dispatcher {
            /// SAME_TICK: 2
            const SAME_TICK: &'static [u8] = &[1, 4];
            fn kind(&self) -> u8 { 0 }
        }";
    let mut found = Declarations::default();
    found.visit_file(&syn::parse_file(code).unwrap());
    use EventKind::{Net, Train, Yard};
    assert_eq!(found.edges, Edges::from([(Net, Train), (Net, Yard)]));
    eprintln!("a stale comment cannot replace two actual same-tick declarations");
}

#[test]
#[should_panic(expected = "wrong source kind")]
fn multi_kind_adapter_cannot_disguise_exogenous_as_yard() {
    let code = r"
        impl Payload for Dispatcher {
            const SAME_TICK: &'static [u8] = &[1];
            fn kind(&self) -> u8 {
                match self { Self::Train(_) => 1, Self::Exogenous(_) => 4 }
            }
        }";
    Declarations::default().visit_file(&syn::parse_file(code).unwrap());
}
