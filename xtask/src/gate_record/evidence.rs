//! Verify the CV-7 envelope and the bytes behind each citation before the
//! rule sees any data. The index is the authority for the receipt itself.
use super::{Json, Options, Result, digest, fault, fs, io, json, ledger};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path},
};

pub(super) struct Receipt {
    pub path: String,
    pub sha256: String,
    pub body: Json,
    pub artifacts: BTreeMap<String, Vec<u8>>,
}

impl Receipt {
    pub fn field(&self, name: &str) -> &str {
        self.body[name].as_str().unwrap_or_default()
    }

    /// CV-7 permits a producer report as envelope fields, in summary, or
    /// as a cited artifact. Never choose between disagreeing versions.
    pub fn producer(&self, field: &str, expected: &str) -> std::result::Result<Json, String> {
        let mut found = None;
        for candidate in [self.body.clone(), self.body["summary"].clone()]
            .into_iter()
            .chain(
                self.artifacts
                    .iter()
                    .filter(|(k, _)| k.ends_with(".json"))
                    .filter_map(|(_, bytes)| serde_json::from_slice(bytes).ok()),
            )
        {
            if candidate[field] == expected {
                if found.as_ref().is_some_and(|first| first != &candidate) {
                    return Err(format!("ambiguous {expected} producer reports"));
                }
                found = Some(candidate);
            }
        }
        found.ok_or_else(|| format!("missing {expected} producer report"))
    }
}

#[derive(Default)]
pub(super) struct Evidence {
    pub receipts: Vec<Receipt>,
    pub invalid: Vec<Json>,
    pub unresolved: BTreeSet<String>,
}

impl Evidence {
    pub fn reject(&mut self, path: &str, why: impl AsRef<str>) {
        self.invalid.push(json!({"path":path,"rule":why.as_ref()}));
    }
    pub fn citations(&self) -> Vec<Json> {
        self.receipts
            .iter()
            .map(|r| {
                json!({
                    "path":r.path,"sha256":r.sha256,"bead":r.field("bead")
                })
            })
            .collect()
    }

    fn resolve(&mut self, root: &Path, path: &str) -> Result<Option<Vec<u8>>> {
        let rel = Path::new(path);
        if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
            self.reject(path, "evidence path outside repository");
            return Ok(None);
        }
        let p = root.join(rel);
        let bytes = fs::canonicalize(&p).and_then(|real| {
            if !real.starts_with(root) {
                return Ok(None);
            }
            fs::read(real).map(Some)
        });
        match bytes {
            Ok(None) => {
                self.reject(path, "evidence path escapes repository");
                Ok(None)
            }
            Ok(data) => Ok(data),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                self.unresolved.insert(path.to_owned());
                Ok(None)
            }
            Err(e) => Err(fault(format!("{path}: {e}"))),
        }
    }

    pub fn read(opt: &Options<'_>) -> Result<Self> {
        let repo = &opt.repo;
        let mut out = Self::default();
        let schema: Json = serde_json::from_str(include_str!(
            "../../../docs/delivery/_template/receipt.schema.json"
        ))
        .map_err(fault)?;
        let (index, issues) = ledger::inspected_index(repo);
        for issue in issues {
            if issue.path.starts_with("docs/delivery/_index.jsonl:") {
                out.reject(&issue.path, issue.detail);
            }
        }
        let mut seen = BTreeSet::new();
        for supplied in &opt.receipts {
            let rel = Path::new(supplied)
                .strip_prefix(repo)
                .unwrap_or(Path::new(supplied));
            let path = rel.to_string_lossy();
            let Some(bytes) = out.resolve(repo, &path)? else {
                continue;
            };
            let sha256 = digest(&bytes);
            if !seen.insert(path.clone()) {
                out.reject(&path, "duplicate input");
                continue;
            }
            if !index.iter().any(|r| r.path == path && r.sha256 == sha256)
                || index.iter().any(|r| r.supersedes.as_deref() == Some(&path))
            {
                out.reject(&path, "receipt is not current at its indexed sha256");
            }
            let Ok(body) = serde_json::from_slice::<Json>(&bytes) else {
                out.reject(&path, "malformed JSON");
                continue;
            };
            let errors = ledger::schema_errors(&schema, &body);
            if !errors.is_empty() {
                out.reject(&path, format!("CV-7 schema: {}", errors.join(", ")));
                continue;
            }
            if body["tests"]
                .as_array()
                .is_some_and(|tests| tests.iter().any(|test| test["verdict"] != "pass"))
                || body["summary"]["failed"].as_u64().is_some_and(|n| n > 0)
                || body["summary"]["unexecuted"]
                    .as_u64()
                    .is_some_and(|n| n > 0)
                || body["summary"]["faults"].as_u64().is_some_and(|n| n > 0)
            {
                out.reject(&path, "receipt contains unsuccessful checks");
            }
            let mut rec = Receipt {
                path: path.to_string(),
                sha256,
                body,
                artifacts: BTreeMap::new(),
            };
            let prefix = format!(
                "docs/delivery/receipts/{}/{}-",
                rec.field("bead"),
                rec.field("date")
            );
            if !path.starts_with(&prefix)
                || !path.ends_with(".json")
                || path[prefix.len()..].contains('/')
            {
                out.reject(&path, "CV-7 path, date or bead mismatch");
            }
            for a in rec.body["artifacts"].as_array().into_iter().flatten() {
                let Some(file) = a["path"].as_str() else {
                    continue;
                };
                if let Some(bytes) = out.resolve(repo, file)? {
                    if digest(&bytes) != a["sha256"] {
                        out.reject(file, "artifact sha256 mismatch");
                    } else if rec.artifacts.insert(file.to_owned(), bytes).is_some() {
                        out.reject(file, "duplicate artifact path");
                    }
                }
            }
            out.receipts.push(rec);
        }
        out.receipts.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }
}
