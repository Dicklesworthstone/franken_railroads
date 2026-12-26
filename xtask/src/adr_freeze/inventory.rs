//! Extract v1 declarations without loading a feature-selected build of Waybill.
//! The fetch module and macro-generated IDs are part of the wire contract too.

use super::{Row, Table, digest};
use quote::ToTokens;
use std::{collections::BTreeMap, fs, path::Path};
use syn::{Attribute, Fields, Ident, Item, Visibility, parse::ParseStream, punctuated::Punctuated};

pub type Sources = BTreeMap<String, String>;

/// Module paths are the owners printed in the ADR. Read declarations through
/// the crate roots so an orphaned file cannot prove placement.
pub fn sources(root: &Path) -> Result<Sources, String> {
    let mut out = BTreeMap::new();
    for krate in ["frr-core", "frr-src"] {
        load(
            &mut out,
            &root.join("crates").join(krate).join("src"),
            krate,
            "lib",
        )?;
    }
    Ok(out)
}

fn load(out: &mut Sources, dir: &Path, owner: &str, file: &str) -> Result<(), String> {
    let path = dir.join(format!("{file}.rs"));
    let src = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let tree = syn::parse_file(&src).map_err(|e| format!("{owner}: {e}"))?;
    for it in tree.items {
        let Item::Mod(m) = it else { continue };
        if !matches!(m.vis, Visibility::Public(_)) {
            continue;
        }
        let name = m.ident.to_string();
        let relevant = match owner {
            "frr-core" => matches!(name.as_str(), "lane" | "refusal" | "key" | "time"),
            "frr-core::time" => name == "witness",
            _ => {
                owner.starts_with("frr-src")
                    || matches!(owner, "frr-core::lane" | "frr-core::refusal")
            }
        };
        if !relevant {
            continue;
        }
        if m.content.is_some() || m.attrs.iter().any(|a| a.path().is_ident("path")) {
            return Err(format!("{owner}::{name}: review nonstandard module layout"));
        }
        let next = if file == "lib" {
            dir.to_owned()
        } else {
            dir.join(file)
        };
        load(out, &next, &format!("{owner}::{name}"), &name)?;
    }
    if !matches!(owner, "frr-core" | "frr-core::time") {
        out.insert(owner.to_owned(), src);
    }
    Ok(())
}

fn strip_docs(attrs: &mut Vec<Attribute>, docs: &mut String) {
    attrs.retain(|attr| {
        if attr.path().is_ident("doc") {
            docs.push_str(&attr.to_token_stream().to_string());
            false
        } else {
            true
        }
    });
}

fn projected_fields(
    fields: &mut Fields,
    docs: &mut String,
    frozen: Option<&Row>,
) -> Result<Vec<String>, String> {
    let mut members = Vec::new();
    for (i, field) in fields.iter_mut().enumerate() {
        strip_docs(&mut field.attrs, docs);
        if let Some(name) = &mut field.ident {
            if cfg!(feature = "mut-additive-allow-rename")
                && let Some(original) = frozen.and_then(|r| r.members.get(i))
                && *name != original.as_str()
                && let Ok(renamed) = syn::parse_str::<Ident>(original)
            {
                eprintln!("MUTANT_ACTIVATED: mut-additive-allow-rename");
                *name = renamed;
            }
            members.push(name.to_string());
        } else {
            members.push(i.to_string());
        }
    }
    if let Fields::Named(named) = fields {
        if let Some(old) = frozen {
            for field in named.named.iter().skip(old.members.len()) {
                // Only the explicit Option/None convention recorded by this ADR
                // is automatic. In particular an alias can steal an old value.
                let optional = matches!(&field.ty, syn::Type::Path(p) if p.qself.is_none()
                    && p.path.segments.len() == 1 && p.path.segments[0].ident == "Option"
                    && matches!(p.path.segments[0].arguments, syn::PathArguments::AngleBracketed(_)));
                let default = matches!(field.attrs.as_slice(), [a] if a.path().is_ident("serde")
                    && a.parse_args::<Ident>().is_ok_and(|v| v == "default"));
                if !optional || !default {
                    return Err(format!(
                        "{} needs a reviewed default",
                        field.ident.as_ref().unwrap()
                    ));
                }
            }
            while named.named.len() > old.members.len() {
                named.named.pop();
            }
            members.truncate(old.members.len());
        }
        if !named.named.empty_or_trailing() {
            named.named.push_punct(Default::default());
        }
    }
    Ok(members)
}

/// Check the one v2 requirement on the parsed declaration. Removing it from
/// this in-memory view must recover every token of the historical v1 trait.
fn project_parser_v2(item: &mut Item) -> Result<bool, String> {
    let Item::Trait(parser) = item else {
        return Err("Parser v2 must be a trait".into());
    };
    let Some(syn::TraitItem::Fn(source)) = parser.items.get_mut(1) else {
        return Err("Parser v2 requires source immediately after Row".into());
    };
    let mut docs = String::new();
    strip_docs(&mut source.attrs, &mut docs);
    let required = quote::quote! { fn source(&self) -> crate::SrcId; };
    if source.to_token_stream().to_string() != required.to_string() {
        return Err(format!("Parser v2 requires {required}"));
    }
    parser.items.remove(1);
    let original = quote::quote! {
        #[doc = " The source this adapter implements, independent of any offered snapshot."]
    };
    Ok(docs != original.to_string())
}

fn declaration(item: &mut Item, frozen: Option<&Row>) -> Result<Row, String> {
    let mut docs = String::new();
    let mut members = Vec::new();
    match item {
        Item::Struct(s) => {
            strip_docs(&mut s.attrs, &mut docs);
            members = projected_fields(&mut s.fields, &mut docs, frozen)?;
        }
        Item::Enum(e) => {
            strip_docs(&mut e.attrs, &mut docs);
            if e.ident == "Licence"
                && e.variants
                    .iter()
                    .any(|v| v.ident.to_string().eq_ignore_ascii_case("cc0"))
            {
                return Err("review the recorded CC0 decision before adding Cc0".into());
            }
            let limit = frozen.map_or(e.variants.len(), |r| r.members.len());
            for (i, v) in e.variants.iter_mut().enumerate() {
                strip_docs(&mut v.attrs, &mut docs);
                for f in &mut v.fields {
                    strip_docs(&mut f.attrs, &mut docs);
                }
                if i < limit {
                    members.push(v.ident.to_string());
                } else if v.discriminant.is_some()
                    || !v.attrs.is_empty()
                    || v.fields.iter().any(|f| !f.attrs.is_empty())
                {
                    return Err(format!("review wire mapping of added variant {}", v.ident));
                }
            }
            while e.variants.len() > limit {
                e.variants.pop();
            }
            if !e.variants.empty_or_trailing() {
                e.variants.push_punct(Default::default());
            }
        }
        Item::Trait(t) => {
            strip_docs(&mut t.attrs, &mut docs);
            for it in &mut t.items {
                match it {
                    syn::TraitItem::Fn(f) => {
                        strip_docs(&mut f.attrs, &mut docs);
                        members.push(f.sig.ident.to_string());
                    }
                    syn::TraitItem::Type(t) => {
                        strip_docs(&mut t.attrs, &mut docs);
                        members.push(t.ident.to_string());
                    }
                    syn::TraitItem::Const(c) => {
                        strip_docs(&mut c.attrs, &mut docs);
                        members.push(c.ident.to_string());
                    }
                    _ => {}
                }
            }
        }
        Item::Type(t) => strip_docs(&mut t.attrs, &mut docs),
        Item::Fn(f) => strip_docs(&mut f.attrs, &mut docs),
        Item::Impl(imp) => {
            strip_docs(&mut imp.attrs, &mut docs);
            for it in &mut imp.items {
                if let syn::ImplItem::Fn(f) = it {
                    strip_docs(&mut f.attrs, &mut docs);
                    members.push(f.sig.ident.to_string());
                }
            }
        }
        _ => return Err("unsupported declaration".into()),
    }
    Ok(Row {
        members,
        signature: digest(&item.to_token_stream().to_string()),
        docs,
    })
}

fn insert(rows: &mut Table, key: String, row: Row) -> Result<(), String> {
    if rows.insert(key.clone(), row).is_some() {
        return Err(format!("duplicate declaration {key}"));
    }
    Ok(())
}

// Bind each generated ID to its own invocation argument and to the generating
// macro body. Appending a sibling ID cannot silently change the old definition.
fn generated(
    rows: &mut Table,
    owner: &str,
    tree: &syn::File,
    call: &syn::ItemMacro,
) -> Result<(), String> {
    let Some(ident) = call.mac.path.get_ident() else {
        return Err(format!("{owner}: unrecognized item macro"));
    };
    let name = ident.to_string();
    if owner == "frr-core::key" && name != "digest_references" {
        return Ok(());
    }
    if !matches!(
        (owner, name.as_str()),
        ("frr-core::key", "digest_references")
            | ("frr-src::types", "hash_newtype")
            | ("frr-src::admission", "hash_ref")
    ) {
        return Err(format!("{owner}: review generated declarations in {name}!"));
    }
    let body = tree
        .items
        .iter()
        .find_map(|item| match item {
            Item::Macro(m) if m.ident.as_ref() == Some(ident) => {
                Some(m.to_token_stream().to_string())
            }
            _ => None,
        })
        .ok_or_else(|| format!("missing {owner}::{name} template"))?;
    let args = call
        .mac
        .parse_body_with(|input: ParseStream<'_>| {
            Punctuated::<_, syn::Token![,]>::parse_terminated_with(input, |s| {
                Ok((s.call(Attribute::parse_outer)?, s.parse::<Ident>()?))
            })
        })
        .map_err(|e| format!("{owner}::{name}: {e}"))?;
    for (mut attrs, id) in args {
        if owner == "frr-core::key" && id != "LegalCiteRef" {
            continue;
        }
        let mut docs = String::new();
        strip_docs(&mut attrs, &mut docs);
        let signature = digest(&format!("{} {}", body, quote::quote!(#(#attrs)* #id)));
        insert(
            rows,
            format!("{owner}::{id}"),
            Row {
                members: vec!["0".into()],
                signature,
                docs,
            },
        )?;
    }
    Ok(())
}

pub(super) fn extract(files: &Sources, frozen: &Table) -> Result<(Table, bool), String> {
    let mut rows = Table::new();
    let mut review_source = false;
    for (owner, source) in files {
        let mut tree = syn::parse_file(source).map_err(|e| format!("{owner}: {e}"))?;
        for it in &tree.items {
            if let Item::Macro(m) = it
                && m.ident.is_none()
                && owner != "frr-core::time::witness"
            {
                generated(&mut rows, owner, &tree, m)?;
            }
        }
        for it in &mut tree.items {
            let name = match it {
                Item::Struct(s) if matches!(s.vis, Visibility::Public(_)) => s.ident.to_string(),
                Item::Enum(e) if matches!(e.vis, Visibility::Public(_)) => e.ident.to_string(),
                Item::Type(t) if matches!(t.vis, Visibility::Public(_)) => t.ident.to_string(),
                Item::Trait(t) if matches!(t.vis, Visibility::Public(_)) => t.ident.to_string(),
                Item::Fn(f)
                    if owner == "frr-src::taint"
                        && f.sig.ident == "taint_of"
                        && matches!(f.vis, Visibility::Public(_)) =>
                {
                    f.sig.ident.to_string()
                }
                Item::Impl(i)
                    if owner == "frr-core::lane"
                        && i.trait_.is_none()
                        && matches!(i.self_ty.as_ref(), syn::Type::Path(t) if t.path.is_ident("Taint")) =>
                {
                    "Taint::lattice".into()
                }
                Item::Union(u) if matches!(u.vis, Visibility::Public(_)) => {
                    return Err(format!("{owner}: review public union {}", u.ident));
                }
                _ => continue,
            };
            if (owner == "frr-core::key"
                && !matches!(name.as_str(), "Sha256" | "SnapshotId" | "PolicyRevision"))
                || (owner == "frr-core::time::witness" && name != "RecordStamp")
            {
                continue;
            }
            let key = format!("{owner}::{name}");
            if key == "frr-src::parse::Parser" {
                review_source = project_parser_v2(it)?;
            }
            let row = declaration(it, frozen.get(&key)).map_err(|e| format!("{key}: {e}"))?;
            insert(&mut rows, key, row)?;
        }
    }
    Ok((rows, review_source))
}
