//! BD-0124. A dependency edge cannot distinguish advice from a constructor.
//! Check concrete movement values at draft and release sites, including
//! associated methods and renamed imports. The closed EffectClass type and
//! payload decoder remain the enforcement points for indirect and dynamic calls.
use super::{ClosureViolation, PackageId, RuleRef, Workspace};
use crate::loc;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};
use syn::{
    Expr, Stmt,
    visit::{self, Visit},
};

pub(super) const RULE: &str = "authz/no-movement-conduit";

#[derive(Default)]
struct Names(BTreeMap<String, String>);

impl Names {
    fn name(&self, ident: &syn::Ident) -> String {
        let mut name = ident.to_string();
        if let Some(raw) = name.strip_prefix("r#") {
            name = raw.to_owned();
        }
        // Imports may be re-exported under a second name. Limit hops in
        // case two modules import unrelated names in opposite directions.
        for _ in 0..self.0.len() {
            let Some(next) = self.0.get(&name) else { break };
            name = next.clone();
        }
        name
    }
}

impl<'ast> Visit<'ast> for Names {
    fn visit_use_rename(&mut self, rename: &'ast syn::UseRename) {
        self.0
            .insert(rename.rename.to_string(), rename.ident.to_string());
    }
    fn visit_item_type(&mut self, alias: &'ast syn::ItemType) {
        if let syn::Type::Path(path) = alias.ty.as_ref()
            && let Some(last) = path.path.segments.last()
        {
            self.0
                .insert(alias.ident.to_string(), last.ident.to_string());
        }
    }
}

fn denies(e: &Expr) -> bool {
    match e {
        Expr::Return(ret) => ret.expr.as_deref().is_none_or(denies),
        Expr::Call(call) => matches!(call.func.as_ref(),Expr::Path(p)
            if p.path.segments.last().is_some_and(|s|s.ident=="Err" || s.ident=="Refuse")),
        Expr::Path(p) => p.path.is_ident("None"),
        Expr::Block(b) => denial_block(&b.block),
        _ => false,
    }
}

fn denial_block(block: &syn::Block) -> bool {
    matches!(block.stmts.as_slice(),[Stmt::Expr(expr,_)] if denies(expr))
}

struct Body<'a> {
    names: &'a Names,
    movement: bool,
    write: bool,
}

fn writes(name: &str) -> bool {
    matches!(
        name,
        "draft" | "standing" | "approve_path" | "begin_send" | "checked_draft" | "checked_standing"
    )
}

impl Body<'_> {
    fn symbol(&mut self, name: &str) {
        match name {
            "MovementSlotAbsent" | "Ec5Movement" => self.movement = true,
            "EffectDraft" | "StandingDelegation" | "SendIntent" => self.write = true,
            _ => {}
        }
    }
}

impl<'ast> Visit<'ast> for Body<'_> {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        if let Some(last) = path.segments.last() {
            self.symbol(&self.names.name(&last.ident));
        }
        visit::visit_path(self, path);
    }
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let Expr::Path(p) = call.func.as_ref()
            && let Some(last) = p.path.segments.last()
        {
            self.write |= writes(&self.names.name(&last.ident));
        }
        visit::visit_expr_call(self, call);
    }
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        self.write |= writes(&call.method.to_string());
        visit::visit_expr_method_call(self, call);
    }
    fn visit_expr_index(&mut self, index: &'ast syn::ExprIndex) {
        if let Expr::Path(p) = index.expr.as_ref()
            && p.path
                .segments
                .last()
                .is_some_and(|s| self.names.name(&s.ident) == "SLOTS")
            && let Expr::Lit(lit) = index.index.as_ref()
            && let syn::Lit::Int(n) = &lit.lit
            && matches!(n.base10_parse::<usize>(), Ok(6))
        {
            self.movement = true;
        }
        visit::visit_expr_index(self, index);
    }
    // A guard returning a refusal on the absent slot is not a conversion.
    fn visit_expr_if(&mut self, expr: &'ast syn::ExprIf) {
        if denial_block(&expr.then_branch) {
            if let Some((_, other)) = &expr.else_branch {
                self.visit_expr(other);
            }
        } else {
            visit::visit_expr_if(self, expr);
        }
    }
    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        if !denies(&arm.body) {
            visit::visit_arm(self, arm);
        }
    }
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let text = loc::mask(&mac.tokens.to_string());
        for token in crate::det::tokens(&text) {
            if let Some(ident) = token.ident() {
                self.symbol(ident);
                self.write |= writes(ident);
            }
        }
    }
    fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {
        // Nested functions are checked separately, under their own names.
    }
}

#[derive(Default)]
struct FileCheck {
    names: Names,
    hits: BTreeSet<String>,
}
impl FileCheck {
    fn check(&mut self, signature: &syn::Signature, block: &syn::Block) {
        let mut body = Body {
            names: &self.names,
            movement: false,
            write: false,
        };
        body.visit_return_type(&signature.output);
        body.visit_block(block);
        if body.movement && body.write {
            self.hits.insert(signature.ident.to_string());
        }
    }
}
impl<'ast> Visit<'ast> for FileCheck {
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.check(&item.sig, &item.block);
        visit::visit_item_fn(self, item);
    }
    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.check(&item.sig, &item.block);
        visit::visit_impl_item_fn(self, item);
    }
    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        if let Some(block) = &item.default {
            self.check(&item.sig, block);
        }
        visit::visit_trait_item_fn(self, item);
    }
}

pub(super) fn files(w: &Workspace, id: &PackageId) -> Result<BTreeSet<PathBuf>, String> {
    let dir = w
        .packages
        .get(id)
        .and_then(|p| p.source.strip_prefix("path:"))
        .ok_or_else(|| "missing member source".to_owned())?;
    let mut paths = w.source_roots.get(id).cloned().unwrap_or_default();
    let mut all = Vec::new();
    for name in ["src", "generated"] {
        let base = w.root.join(dir).join(name);
        if base
            .try_exists()
            .map_err(|e| format!("{}: {e}", base.display()))?
        {
            loc::walk(&base, &BTreeSet::new(), &mut all)?;
        }
    }
    paths.extend(
        all.into_iter()
            .filter(|p| p.extension().is_some_and(|s| s == "rs")),
    );
    if paths.is_empty() {
        return Err(format!("no production source in {dir}"));
    }
    Ok(paths)
}

fn scan(w: &Workspace, id: &PackageId) -> Result<Vec<String>, String> {
    let mut hits = Vec::new();
    for file in files(w, id)? {
        let relative = loc::rel(&w.root, &file);
        let code = fs::read_to_string(&file).map_err(|e| format!("{relative}: {e}"))?;
        if !["MovementSlotAbsent", "Ec5Movement", "SLOTS"]
            .iter()
            .any(|key| code.contains(key))
        {
            continue;
        }
        let parsed = syn::parse_file(&code).map_err(|e| format!("{relative}: {e}"))?;
        let mut check = FileCheck::default();
        check.names.visit_file(&parsed);
        check.visit_file(&parsed);
        for name in check.hits {
            hits.push(format!("{relative}: {name} connects the EC-5 movement slot to effect construction or release"));
        }
    }
    Ok(hits)
}

/// Check all production members, including crates outside the selected
/// root's dependency closure. Unreadable source is a violation.
pub fn check_movement_conduit(w: &Workspace) -> Vec<ClosureViolation> {
    let mut out = Vec::new();
    for (name, id) in &w.members {
        let details = scan(w, id).unwrap_or_else(|e| vec![format!("cannot check {name}: {e}")]);
        out.extend(details.into_iter().map(|detail| ClosureViolation {
            rule: RuleRef(RULE.into()),
            package: Some(id.clone()),
            edge: None,
            detail,
        }));
    }
    out
}
