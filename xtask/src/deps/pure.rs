//! ID-57. Inspect only paths descending from the selected kernel or
//! plan unit. A solver linked by a sibling of the kernel is allowed.
use super::{
    BuildClosure, ClosureRule, ClosureViolation, Matcher, PackageId, RuleRef, RuleRow, Workspace,
    adjacency, path_matching, path_text,
};

pub(super) mod fixtures;

pub(super) const NAME: &str = "Pure checker profile and kernel closure";
const PLAN: &str = "frr-plan";
const SOLVE: &str = "frr-plan-solve";
const KERNEL: &str = "frr-kernel";

pub(super) struct Rule {
    protected: Matcher,
    solvers: Matcher,
    features: Vec<String>,
}

impl Rule {
    pub(super) fn new(row: &RuleRow, protected: Matcher, solvers: Matcher) -> Result<Self, String> {
        if row.name != NAME
            || ![KERNEL, "frr-kernel-command", PLAN]
                .iter()
                .all(|n| protected.hit(n))
            || ![SOLVE, "fsci-opt"].iter().all(|n| solvers.hit(n))
            || !["solve", "suite-solvers"]
                .iter()
                .all(|&name| row.solver_features.iter().any(|f| f == name))
        {
            return Err(format!(
                "{NAME}: missing protected root, solver package or feature"
            ));
        }
        Ok(Self {
            protected,
            solvers,
            features: row.solver_features.clone(),
        })
    }

    fn prohibited(&self, c: &BuildClosure, package: &PackageId, start: &str) -> Option<String> {
        let name = c.name(package);
        if matches!(start, PLAN | SOLVE) && name == KERNEL {
            return Some("reverse kernel dependency".into());
        }
        // The solver is a separate permitted sibling. Its own closure
        // may link optimizers, but may never reach the kernel.
        if start == SOLVE {
            return None;
        }
        if self.solvers.hit(name) || crate::kernel_closure::forbidden(name) == Some("kernel/solver")
        {
            return Some(format!("solver package {name}"));
        }
        let features = c.package_features.get(package)?;
        features
            .iter()
            .find(|f| self.features.contains(f))
            .map(|f| format!("solver feature {name}/{f}"))
    }
}

impl ClosureRule for Rule {
    fn name(&self) -> &str {
        NAME
    }

    fn check_workspace(&self, w: &Workspace) -> Vec<ClosureViolation> {
        w.members
            .iter()
            .filter(|(name, _)| name.as_str() != SOLVE)
            .filter(|(_, id)| {
                w.declared_features
                    .get(*id)
                    .is_some_and(|f| f.contains("suite-solvers"))
            })
            .map(|(name, id)| ClosureViolation {
                rule: RuleRef(NAME.into()),
                edge: None,
                package: Some(id.clone()),
                detail: format!("{name} declares suite-solvers, which belongs only to {SOLVE}"),
            })
            .collect()
    }

    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        let adj = adjacency(&c.resolved_edges);
        for start in &c.resolved_packages {
            let name = c.name(start);
            let selected_command = start == &c.root && self.protected.hit(&c.root_id);
            if !(self.protected.hit(name) || selected_command || name == SOLVE) {
                continue;
            }
            let hit = |id: &PackageId| self.prohibited(c, id, name).is_some();
            let path = if hit(start) {
                vec![start]
            } else if let Some(path) = path_matching(&adj, start, hit) {
                path
            } else {
                continue;
            };
            let Some(&target) = path.last() else { continue };
            let edge = path.iter().rev().nth(1).and_then(|&source| {
                c.resolved_edges
                    .iter()
                    .find(|e| &e.from == source && &e.to == target)
                    .cloned()
            });
            let why = self
                .prohibited(c, target, name)
                .expect("selected a forbidden package");
            return Err(ClosureViolation {
                rule: RuleRef(NAME.into()),
                edge,
                package: Some(target.clone()),
                detail: format!(
                    "{why} along {} for {} ({}, {})",
                    path_text(c, &path),
                    c.root_id,
                    c.target.0,
                    c.profile.0
                ),
            });
        }
        Ok(())
    }
}
