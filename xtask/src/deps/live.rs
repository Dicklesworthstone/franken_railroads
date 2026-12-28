//! BD-0264.2, H-006. Cargo permits the pure micro leaf. Its public event
//! boundary is narrower than the Cargo edge, including behind inactive cfg.

use super::{ClosureViolation, PackageId, RuleRef, Workspace, movement};
use crate::{det, loc};
use quote::ToTokens;
use std::{collections::BTreeSet, fs};
use syn::{
    BinOp, Expr,
    visit::{self, Visit},
};

pub(super) const RULE: &str = "kernel/event-driven-only";

fn words(node: &impl ToTokens) -> Vec<String> {
    let src = node.to_token_stream().to_string();
    det::tokens(&loc::mask(&src))
        .into_iter()
        .filter_map(|t| t.ident().map(str::to_owned))
        .collect()
}

fn clock(node: &impl ToTokens) -> bool {
    words(node).iter().any(|s| {
        matches!(
            s.as_str(),
            "t" | "at"
                | "time"
                | "now"
                | "elapsed"
                | "clock"
                | "tick"
                | "Tick"
                | "dt"
                | "dt_ms"
                | "time_step"
                | "step_ms"
                | "fixed_dt"
                | "DurationMs"
        ) || s.ends_with("_tick")
            || s.ends_with("_ms")
    })
}

#[derive(Default)]
struct EventOnly {
    depth: usize,
    hits: BTreeSet<&'static str>,
}

impl<'ast> Visit<'ast> for EventOnly {
    fn visit_expr(&mut self, e: &'ast Expr) {
        let is_loop = matches!(e, Expr::Loop(_) | Expr::While(_) | Expr::ForLoop(_));
        self.depth += usize::from(is_loop);
        match e {
            Expr::MethodCall(m) if m.method == "step_by" && (clock(m) || self.depth > 0) => {
                self.hits.insert("fixed-stride iteration");
            }
            Expr::Binary(b)
                if self.depth > 0
                    && matches!(b.op, BinOp::AddAssign(_))
                    && (clock(&b.left) || clock(&b.right)) =>
            {
                self.hits.insert("fixed time increment in loop");
            }
            Expr::Assign(a) if self.depth > 0 && clock(&a.left) => {
                let rhs = a.right.to_token_stream().to_string();
                if rhs.contains('+')
                    || words(&a.right).iter().any(|s| {
                        matches!(
                            s.as_str(),
                            "checked_add" | "wrapping_add" | "saturating_add"
                        )
                    })
                {
                    self.hits.insert("time advanced arithmetically in loop");
                }
            }
            Expr::Call(c)
                if self.depth > 0 && words(&c.func).last().is_some_and(|s| s == "advance") =>
            {
                self.hits.insert("live advance inside loop");
            }
            _ => {}
        }
        visit::visit_expr(self, e);
        self.depth -= usize::from(is_loop);
    }

    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        if item.ident == "frr_micro" {
            self.hits.insert("unscoped micro alias");
        }
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if path.leading_colon.is_some()
            && path
                .segments
                .first()
                .is_some_and(|s| s.ident == "frr_micro")
        {
            let names: Vec<_> = path.segments.iter().map(|s| s.ident.to_string()).collect();
            if !permitted(&names) {
                self.hits.insert("absolute path outside event interface");
            }
        }
        visit::visit_path(self, path);
    }
}

fn permitted(names: &[String]) -> bool {
    matches!(names, [_, m, name] if m == "live" &&
        matches!(name.as_str(),"advance"|"Advance"|"AuthorityTimeline"|"AuthorityStep"|
            "Fault"|"LiveTrain"|"Milestone"|"Mark"|"State"))
}

fn scan(w: &Workspace, id: &PackageId) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for path in movement::files(w, id)? {
        let file = loc::rel(&w.root, &path);
        let src = fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))?;
        let tokens = det::tokens(&loc::mask(&src));
        for p in det::paths(&tokens) {
            if p.segs.first().is_none_or(|s| s != "frr_micro") {
                continue;
            }
            // Import only event data and the one allowed call. An alias of
            // the whole module or a glob would obscure the actual boundary.
            if !permitted(&p.segs) {
                out.push(format!(
                    "{file}:{}: outside event interface: {}",
                    p.line,
                    p.segs.join("::")
                ));
            }
        }
        let parsed = syn::parse_file(&src).map_err(|e| format!("{file}: {e}"))?;
        let mut guard = EventOnly::default();
        guard.visit_file(&parsed);
        out.extend(guard.hits.into_iter().map(|hit| format!("{file}: {hit}")));
    }
    Ok(out)
}

pub fn check_live_boundary(w: &Workspace) -> Vec<ClosureViolation> {
    let Some(id) = w.members.get("frr-kernel") else {
        return vec![];
    };
    scan(w, id)
        .unwrap_or_else(|e| vec![format!("cannot check live boundary: {e}")])
        .into_iter()
        .map(|detail| ClosureViolation {
            rule: RuleRef(RULE.into()),
            package: Some(id.clone()),
            edge: None,
            detail,
        })
        .collect()
}
