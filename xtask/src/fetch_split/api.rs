//! Inspect the declared Rust API of the selected library sources. Resolve
//! imports before visiting signatures so nested use groups and aliases do
//! not disguise std::net. Comments, string literals and function bodies
//! are not signatures. The sandbox separately checks runtime behavior.
use crate::det;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use syn::{Attribute, Item, UseTree, Visibility, visit::Visit};

fn public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn disabled(attrs: &[Attribute], flags: &BTreeSet<String>) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && a.meta
                .require_list()
                .is_ok_and(|m| det::cfg_off(&m.tokens.to_string(), flags))
    })
}

fn name(id: &syn::Ident) -> String {
    id.to_string().trim_start_matches("r#").into()
}

fn imports(tree: &UseTree, path: &mut Vec<String>, add: &mut impl FnMut(&str, &[String])) {
    match tree {
        UseTree::Group(g) => {
            for t in &g.items {
                imports(t, path, add)
            }
        }
        UseTree::Path(p) => {
            path.push(name(&p.ident));
            imports(&p.tree, path, add);
            path.pop();
        }
        UseTree::Glob(_) => add("*", path),
        _ => {
            let (id, alias) = match tree {
                UseTree::Name(n) => (name(&n.ident), None),
                UseTree::Rename(r) => (name(&r.ident), Some(name(&r.rename))),
                _ => unreachable!(),
            };
            if id == "self" {
                if let Some(last) = path.last() {
                    add(alias.as_ref().unwrap_or(last), path);
                }
            } else {
                path.push(id.clone());
                add(alias.as_ref().unwrap_or(&id), path);
                path.pop();
            }
        }
    }
}

mod modules;

type Key = Vec<String>;

/// Use the declaring module's namespace when following an alias. Equal
/// short names in sibling modules need not denote the same thing.
fn qualify(module: &[String], mut path: &[String]) -> Key {
    let mut head = module.to_vec();
    while let Some((first, rest)) = path.split_first() {
        match first.as_str() {
            "crate" => head.clear(),
            "super" => {
                head.pop();
            }
            "self" => {}
            "std" => {
                head.clear();
                break;
            }
            _ => break,
        }
        path = rest;
    }
    head.extend_from_slice(path);
    head
}

// Resolving a Rust glob by prepending paths can grow without bound. A
// child imports its parent's names while the parent reexports the child.
// Propagate only names that exist, into module scopes that exist. Every
// iteration adds a binding or stops, even for mutually recursive globs.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Binding {
    Module(Key),
    Std,
    Net,
    NetworkType,
}

type Names = BTreeMap<String, BTreeSet<Binding>>;

#[derive(Default)]
struct Symbols {
    names: BTreeMap<Key, Names>,
    explicit: BTreeMap<Key, BTreeSet<String>>,
}

impl Symbols {
    fn declare(&mut self, at: &[String], id: &str) {
        self.explicit
            .entry(at.to_vec())
            .or_default()
            .insert(id.into());
    }

    fn add(&mut self, at: &[String], id: &str, value: Binding) -> bool {
        self.names
            .entry(at.to_vec())
            .or_default()
            .entry(id.into())
            .or_default()
            .insert(value)
    }

    fn resolve(&self, path: &[String]) -> BTreeSet<Binding> {
        use Binding::*;
        let mut current = BTreeSet::from([Module(vec![])]);
        for segment in path {
            let mut next = BTreeSet::new();
            for item in current {
                match item {
                    Module(at) if at.is_empty() && segment == "std" => {
                        next.insert(Std);
                    }
                    Module(at) => {
                        if let Some(values) = self.names.get(&at).and_then(|m| m.get(segment)) {
                            next.extend(values.iter().cloned());
                        }
                    }
                    Std if segment == "net" => {
                        next.insert(Net);
                    }
                    Std => {}
                    Net | NetworkType => {
                        next.insert(NetworkType);
                    }
                }
            }
            current = next;
            if current.is_empty() {
                break;
            }
        }
        current
    }

    fn net(&self, at: &[String], path: &[String]) -> bool {
        self.resolve(&qualify(at, path))
            .iter()
            .any(|b| matches!(b, Binding::Net | Binding::NetworkType))
    }

    fn implicit(&mut self, at: &[String], id: &str, value: Binding) -> bool {
        !self.explicit.get(at).is_some_and(|m| m.contains(id)) && self.add(at, id, value)
    }

    fn import(&mut self, at: &[String], alias: &str, target: Binding) -> bool {
        use Binding::*;
        if alias != "*" {
            return self.add(at, alias, target);
        }

        let mut changed = false;
        match target {
            Std => changed = self.implicit(at, "net", Net),
            Net => {
                for ident in [
                    "IpAddr",
                    "Ipv4Addr",
                    "Ipv6Addr",
                    "SocketAddr",
                    "SocketAddrV4",
                    "SocketAddrV6",
                    "TcpListener",
                    "TcpStream",
                    "UdpSocket",
                    "ToSocketAddrs",
                    "Shutdown",
                    "AddrParseError",
                    "Incoming",
                    "Ipv6MulticastScope",
                ] {
                    changed |= self.implicit(at, ident, NetworkType);
                }
            }
            Module(source) => {
                let names = self.names.get(&source).cloned().unwrap_or_default();
                for (name, values) in names {
                    for item in values {
                        changed |= self.implicit(at, &name, item);
                    }
                }
            }
            NetworkType => {}
        }
        changed
    }

    fn collect(modules: &[modules::Module], flags: &BTreeSet<String>) -> Self {
        let mut scope = Self::default();
        let mut pending = Vec::new();
        let mut types = Vec::new();
        for m in modules {
            let at = m.path.as_slice();
            if let Some((id, parent)) = at.split_last() {
                scope.declare(parent, id);
                scope.add(parent, id, Binding::Module(m.path.clone()));
            }
            for item in &m.items {
                match item {
                    Item::Use(u) if !disabled(&u.attrs, flags) => {
                        imports(&u.tree, &mut vec![], &mut |a, p| {
                            if a != "*" {
                                scope.declare(at, a);
                            }
                            pending.push((at, a.to_owned(), qualify(at, p)));
                        });
                    }
                    Item::ExternCrate(c) if c.ident == "std" && !disabled(&c.attrs, flags) => {
                        if let Some((_, a)) = &c.rename {
                            scope.declare(at, &name(a));
                            scope.add(at, &name(a), Binding::Std);
                        }
                    }
                    Item::Type(t) if !disabled(&t.attrs, flags) => {
                        scope.declare(at, &name(&t.ident));
                        types.push((at, t));
                    }
                    Item::Struct(t) if !disabled(&t.attrs, flags) => {
                        scope.declare(at, &name(&t.ident))
                    }
                    Item::Enum(t) if !disabled(&t.attrs, flags) => {
                        scope.declare(at, &name(&t.ident))
                    }
                    Item::Union(t) if !disabled(&t.attrs, flags) => {
                        scope.declare(at, &name(&t.ident))
                    }
                    Item::Trait(t) if !disabled(&t.attrs, flags) => {
                        scope.declare(at, &name(&t.ident))
                    }
                    _ => {}
                }
            }
        }
        loop {
            let mut changed = false;
            for (at, alias, path) in &pending {
                for target in scope.resolve(path) {
                    changed |= scope.import(at, alias, target);
                }
            }
            for &(at, t) in &types {
                let mut probe = Probe(&scope, at, false);
                probe.visit_type(&t.ty);
                if probe.2 {
                    changed |= scope.add(at, &name(&t.ident), Binding::NetworkType);
                }
            }
            if !changed {
                return scope;
            }
        }
    }

    fn inspect(&self, module: &modules::Module, flags: &BTreeSet<String>) -> bool {
        let mut probe = Probe(self, &module.path, false);
        for item in &module.items {
            match item {
                Item::Use(u) if public(&u.vis) && !disabled(&u.attrs, flags) => {
                    imports(&u.tree, &mut vec![], &mut |_, p| {
                        probe.2 |= self.net(&module.path, p)
                    })
                }
                Item::Fn(f) if public(&f.vis) && !disabled(&f.attrs, flags) => {
                    probe.visit_signature(&f.sig)
                }
                Item::Struct(s) if public(&s.vis) && !disabled(&s.attrs, flags) => {
                    probe.visit_generics(&s.generics);
                    for f in &s.fields {
                        if public(&f.vis) && !disabled(&f.attrs, flags) {
                            probe.visit_type(&f.ty)
                        }
                    }
                }
                Item::Union(u) if public(&u.vis) && !disabled(&u.attrs, flags) => {
                    probe.visit_item_union(u)
                }
                Item::Enum(e) if public(&e.vis) && !disabled(&e.attrs, flags) => {
                    probe.visit_item_enum(e)
                }
                Item::Type(t) if public(&t.vis) && !disabled(&t.attrs, flags) => {
                    probe.visit_item_type(t)
                }
                Item::Trait(t) if public(&t.vis) && !disabled(&t.attrs, flags) => {
                    probe.visit_item_trait(t)
                }
                Item::Static(s) if public(&s.vis) && !disabled(&s.attrs, flags) => {
                    probe.visit_type(&s.ty)
                }
                Item::Const(c) if public(&c.vis) && !disabled(&c.attrs, flags) => {
                    probe.visit_type(&c.ty)
                }
                Item::Impl(i) if !disabled(&i.attrs, flags) => {
                    if let Some((_, path, _)) = &i.trait_ {
                        probe.visit_path(path);
                        probe.visit_type(&i.self_ty);
                        probe.visit_generics(&i.generics);
                    }
                    for impl_item in &i.items {
                        match impl_item {
                            syn::ImplItem::Fn(f)
                                if public(&f.vis) && !disabled(&f.attrs, flags) =>
                            {
                                probe.visit_signature(&f.sig)
                            }
                            syn::ImplItem::Type(t) if !disabled(&t.attrs, flags) => {
                                probe.visit_type(&t.ty)
                            }
                            syn::ImplItem::Const(c)
                                if (i.trait_.is_some() || public(&c.vis))
                                    && !disabled(&c.attrs, flags) =>
                            {
                                probe.visit_type(&c.ty)
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            if probe.2 {
                return true;
            }
        }
        false
    }
}

struct Probe<'a>(&'a Symbols, &'a [String], bool);
impl<'ast> Visit<'ast> for Probe<'_> {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let parts: Vec<_> = path.segments.iter().map(|s| name(&s.ident)).collect();
        self.2 |= self.0.net(self.1, &parts);
        syn::visit::visit_path(self, path);
    }
    fn visit_block(&mut self, _: &'ast syn::Block) {}
    fn visit_attribute(&mut self, _: &'ast Attribute) {}
}

pub(super) fn exposed(
    source: &Path,
    package: &Path,
    member: bool,
    flags: &BTreeSet<String>,
) -> Result<Vec<String>, String> {
    let modules = modules::load(source, package, member, flags)?;
    let symbols = Symbols::collect(&modules, flags);
    let locations: BTreeSet<_> = modules
        .iter()
        .filter(|m| symbols.inspect(m, flags))
        .map(|m| m.file.clone())
        .collect();
    Ok(locations.into_iter().collect())
}
