//! Follow declared modules from Cargo's actual library target. Test files,
//! loose Rust snippets and disabled modules do not define the library API.
use super::{disabled, name};
use crate::loc;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};
use syn::{Attribute, Expr, Item, Lit, Meta};

pub(super) struct Module {
    pub(super) file: String,
    pub(super) path: Vec<String>,
    pub(super) items: Vec<Item>,
}

fn path_attr(attrs: &[Attribute]) -> Option<PathBuf> {
    for a in attrs {
        if a.path().is_ident("path")
            && let Meta::NameValue(nv) = &a.meta
            && let Expr::Lit(lit) = &nv.value
            && let Lit::Str(s) = &lit.lit
        {
            return Some(s.value().into());
        }
    }
    None
}

struct Loader<'a> {
    package: &'a Path,
    flags: &'a BTreeSet<String>,
    files: BTreeSet<PathBuf>,
    result: Vec<Module>,
}

impl Loader<'_> {
    fn load(&mut self, file: &Path, base: &Path, path: Vec<String>) -> Result<(), String> {
        let canonical = file
            .canonicalize()
            .map_err(|e| format!("{}: {e}", file.display()))?;
        if !self.files.insert(canonical.clone()) {
            return Err(format!("recursive library module: {}", file.display()));
        }
        let src = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let parsed = syn::parse_file(&src).map_err(|e| format!("{}: {e}", file.display()))?;
        if !disabled(&parsed.attrs, self.flags) {
            self.module(file, base, path, parsed.items)?;
        }
        self.files.remove(&canonical);
        Ok(())
    }

    fn module(
        &mut self,
        file: &Path,
        base: &Path,
        path: Vec<String>,
        mut items: Vec<Item>,
    ) -> Result<(), String> {
        for item in &mut items {
            if let Item::Macro(m) = item
                && m.mac.path.is_ident("include")
                && !disabled(&m.attrs, self.flags)
                && let Ok(s) = m.mac.parse_body::<syn::LitStr>()
            {
                let include = file.with_file_name(s.value());
                self.load(&include, base, path.clone())?;
            }
            let Item::Mod(m) = item else { continue };
            if disabled(&m.attrs, self.flags) {
                continue;
            }
            let id = name(&m.ident);
            let mut child = path.clone();
            child.push(id.clone());
            let custom = path_attr(&m.attrs);
            if let Some((_, nested)) = m.content.take() {
                self.module(
                    file,
                    &base.join(custom.unwrap_or_else(|| id.into())),
                    child,
                    nested,
                )?;
                continue;
            }
            if let Some(custom) = custom {
                // In an out-of-line module #[path] is relative to its
                // declaring file, in an inline module to the module directory.
                let parent = file.parent().unwrap_or(base);
                let at = if base == loc::mod_dir(file) {
                    parent
                } else {
                    base
                }
                .join(custom);
                if at.is_file() {
                    self.load(&at, at.parent().unwrap_or(parent), child)?;
                }
                continue;
            }
            let directory = base.join(&id);
            for next in [base.join(format!("{id}.rs")), directory.join("mod.rs")] {
                if next.is_file() {
                    self.load(&next, &directory, child.clone())?;
                }
            }
        }
        self.result.push(Module {
            file: loc::rel(self.package, file),
            path,
            items,
        });
        Ok(())
    }
}

pub(super) fn load(
    source: &Path,
    package: &Path,
    member: bool,
    flags: &BTreeSet<String>,
) -> Result<Vec<Module>, String> {
    let dir = source.parent().ok_or("missing library directory")?;
    // Most registry packages contain no network tokens. Avoid building a
    // full AST for those, but never skip local members or a custom module.
    if !member {
        let mut files = Vec::new();
        loc::walk(dir, &BTreeSet::new(), &mut files)?;
        let mut found = false;
        for file in files {
            if file.extension().is_some_and(|s| s == "rs") {
                let src =
                    fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
                // An extern crate alias and its net use may be in different files.
                if src.contains("net") || src.contains("#[path") || src.contains("include!") {
                    found = true;
                    break;
                }
            }
        }
        if !found {
            return Ok(vec![]);
        }
    }
    let mut loader = Loader {
        package,
        flags,
        files: BTreeSet::new(),
        result: vec![],
    };
    loader.load(source, dir, vec![])?;
    Ok(loader.result)
}
