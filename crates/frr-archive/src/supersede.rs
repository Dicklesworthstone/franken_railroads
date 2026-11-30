//! `frr-archive manifest supersede` (BD-0009): resolve a provisional
//! inventory placeholder.
//!
//! The Week-0 inventory froze some targets before their endpoint or series
//! was known (`provisional = true`). When the real file is later inventoried
//! under a new target id and captured, the placeholder itself has nothing
//! to fetch, yet "every target has a manifest row or a `Lost` row" still
//! holds it to a disposition. This appends that row: a `Superseded` row
//! with no bytes, naming the resolving targets. The inventory stays frozen
//! (append-only); the manifest records the resolution in its hash chain.
//!
//! A placeholder is resolved only by targets of its own source that are not
//! placeholders themselves and whose latest row holds captured bytes, so a
//! `Superseded` row can never stand in for a capture that did not happen.

use std::collections::BTreeMap;

use crate::inventory::{Inventory, Target};
use crate::manifest::{self, Disposition, Row, Upstream};

/// A disposition that holds a capture with bytes, the only kind that can
/// resolve a placeholder.
pub fn holds_capture(d: &Disposition) -> bool {
    matches!(
        d,
        Disposition::Captured { .. } | Disposition::CapturedUnpinned | Disposition::Partial { .. }
    )
}

/// The latest non-`Planned` row per target.
pub fn latest(rows: &[Row]) -> BTreeMap<&str, &Row> {
    let mut m = BTreeMap::new();
    for r in rows
        .iter()
        .filter(|r| r.disposition != Disposition::Planned)
    {
        m.insert(r.target_id.as_str(), r);
    }
    m
}

/// Why a `Superseded` row for `target` is not (or no longer) honoured, or
/// `None` when every resolving target is of the same source, not itself a
/// placeholder, and holds captured bytes in its latest row.
pub fn unresolved(
    inv: &Inventory,
    latest: &BTreeMap<&str, &Row>,
    target: &Target,
    by: &[String],
) -> Option<String> {
    if !target.provisional {
        return Some(format!(
            "{} is not a provisional placeholder",
            target.target_id
        ));
    }
    if by.is_empty() {
        return Some(format!("{} names no resolving target", target.target_id));
    }
    for b in by {
        let Some(t) = inv.target.iter().find(|t| t.target_id == *b) else {
            return Some(format!("{b} is not in the inventory"));
        };
        if t.src != target.src {
            return Some(format!("{b} belongs to {}, not {}", t.src, target.src));
        }
        if t.provisional {
            return Some(format!("{b} is itself a provisional placeholder"));
        }
        match latest.get(b.as_str()) {
            Some(r) if holds_capture(&r.disposition) && !r.blobs.is_empty() => {}
            _ => return Some(format!("{b} holds no captured row")),
        }
    }
    None
}

/// The `Superseded` row resolving `placeholder` by `by`, checked against the
/// inventory and the manifest as it stands. Refused when the placeholder is
/// not provisional or already has a disposition, or when any resolving
/// target fails [`unresolved`]. `prev` is the head of `rows`, the head
/// the row was checked against and must be appended at.
pub fn row(
    inv: &Inventory,
    rows: &[Row],
    placeholder: &str,
    by: &[String],
    reason: &str,
) -> Result<Row, String> {
    let t = inv
        .target
        .iter()
        .find(|t| t.target_id == placeholder)
        .ok_or_else(|| format!("{placeholder} is not in the inventory"))?;
    let l = latest(rows);
    if let Some(r) = l.get(placeholder) {
        return Err(format!(
            "{placeholder} already has a disposition: {:?}",
            r.disposition
        ));
    }
    if let Some(why) = unresolved(inv, &l, t, by) {
        return Err(why);
    }
    let row = Row {
        target_id: t.target_id.clone(),
        src: t.src.clone(),
        role: format!("{:?}", t.role),
        expected_title: t.expected_title.clone(),
        listed_title: None,
        endpoint: t.endpoint.clone(),
        retrieved_at: None,
        retrieval: None,
        blobs: Vec::new(),
        upstream: Upstream::Absent,
        published: None,
        observed_coverage: None,
        schema_observed: None,
        disposition: Disposition::Superseded {
            by: by.to_vec(),
            reason: reason.to_string(),
        },
        second_copy: Vec::new(),
        inventory_digest: inv.inventory.digest.clone(),
        revision_of: None,
        prev: manifest::head(rows),
    };
    manifest::validate_row(&row)?;
    Ok(row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appj::TargetClass;
    use crate::inventory::{self, AccessMode, Role};
    use crate::manifest::{BlobRef, GENESIS, Retrieval, SecondCopy};

    fn target(id: &str, src: &str, provisional: bool) -> Target {
        Target {
            target_id: id.into(),
            src: src.into(),
            class: TargetClass::SameWeekLowerUrgency,
            role: Role::Data,
            expected_title: format!("Fixture {id}"),
            endpoint: format!("https://fixtures.invalid/{id}"),
            method: AccessMode::HttpFile,
            expected_support: format!("fixture {id}"),
            listing_evidence: "offline fixture".into(),
            known_gap: None,
            revision_of: None,
            publisher_note: None,
            provisional,
        }
    }

    fn inv() -> Inventory {
        inventory::freeze(
            vec![
                target("p-placeholder", "SRC-NA-002", true),
                target("r-layer", "SRC-NA-002", false),
                target("q-other-src", "SRC-NA-001", false),
                target("s-second-placeholder", "SRC-NA-002", true),
                target("u-uncaptured", "SRC-NA-002", false),
                target("l-lost", "SRC-NA-002", false),
            ],
            "2026-11-30T00:00:00Z",
            None,
        )
    }

    fn captured(inv: &Inventory, id: &str, disposition: Disposition) -> Row {
        let t = inv.target.iter().find(|t| t.target_id == id).unwrap();
        let sha = "a".repeat(64);
        let bytes = !matches!(disposition, Disposition::Lost { .. });
        Row {
            target_id: id.into(),
            src: t.src.clone(),
            role: "Data".into(),
            expected_title: t.expected_title.clone(),
            listed_title: None,
            endpoint: t.endpoint.clone(),
            retrieved_at: Some(1_796_000_000_000),
            retrieval: Some(Retrieval::Automated {
                client: "frr-archive/0.1".into(),
                http_status: 200,
            }),
            blobs: if bytes {
                vec![BlobRef {
                    sha256: sha.clone(),
                    bytes: 1,
                    media_type: "application/json".into(),
                }]
            } else {
                Vec::new()
            },
            upstream: Upstream::Absent,
            published: None,
            observed_coverage: None,
            schema_observed: None,
            disposition,
            second_copy: if bytes {
                vec![SecondCopy {
                    location: format!("second/store/open/raw/{sha}"),
                    sha256: sha,
                }]
            } else {
                Vec::new()
            },
            inventory_digest: inv.inventory.digest.clone(),
            revision_of: None,
            prev: GENESIS.into(),
        }
    }

    fn rows(inv: &Inventory) -> Vec<Row> {
        vec![
            captured(inv, "r-layer", Disposition::CapturedUnpinned),
            captured(
                inv,
                "q-other-src",
                Disposition::Captured { pinned_cut: None },
            ),
            captured(
                inv,
                "l-lost",
                Disposition::Lost {
                    expected_title: "Fixture l-lost".into(),
                    reason: "HTTP 404".into(),
                    last_attempt: 1_796_000_000_000,
                    expected_support: "fixture".into(),
                },
            ),
        ]
    }

    fn by(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    /// The placeholder resolved by a captured target of its own source: a
    /// valid row with no bytes that names the resolver.
    #[test]
    fn supersede_row_for_resolved_placeholder() {
        let inv = inv();
        let r = row(
            &inv,
            &rows(&inv),
            "p-placeholder",
            &by(&["r-layer"]),
            "resolved by r-layer",
        )
        .unwrap();
        assert_eq!(
            r.disposition,
            Disposition::Superseded {
                by: by(&["r-layer"]),
                reason: "resolved by r-layer".into()
            }
        );
        assert!(r.blobs.is_empty() && r.second_copy.is_empty() && r.retrieval.is_none());
        assert_eq!(r.inventory_digest, inv.inventory.digest);
        assert_eq!(manifest::acquisition_disposition(&r.disposition), None);
    }

    /// Each refusal: not a placeholder, another source's target, a resolver
    /// that is itself a placeholder, one with no row or only a `Lost` row,
    /// an unknown resolver, no resolver, itself, no reason, and a second
    /// disposition for an already resolved placeholder.
    #[test]
    fn supersede_row_refusals() {
        let inv = inv();
        let mut rs = rows(&inv);
        let refuse = |rs: &[Row], target: &str, b: &[&str], reason: &str, want: &str| {
            let e = row(&inv, rs, target, &by(b), reason).unwrap_err();
            assert!(e.contains(want), "{target} by {b:?}: {e}");
        };
        refuse(
            &rs,
            "u-uncaptured",
            &["r-layer"],
            "x",
            "not a provisional placeholder",
        );
        refuse(
            &rs,
            "p-placeholder",
            &["q-other-src"],
            "x",
            "belongs to SRC-NA-001",
        );
        refuse(
            &rs,
            "p-placeholder",
            &["s-second-placeholder"],
            "x",
            "itself a provisional placeholder",
        );
        refuse(
            &rs,
            "p-placeholder",
            &["u-uncaptured"],
            "x",
            "holds no captured row",
        );
        refuse(
            &rs,
            "p-placeholder",
            &["l-lost"],
            "x",
            "holds no captured row",
        );
        refuse(
            &rs,
            "p-placeholder",
            &["zz-unknown"],
            "x",
            "not in the inventory",
        );
        refuse(&rs, "p-placeholder", &[], "x", "names no resolving target");
        refuse(&rs, "p-placeholder", &["r-layer"], " ", "needs a reason");
        refuse(&rs, "zz-unknown", &["r-layer"], "x", "not in the inventory");
        let ok = row(&inv, &rs, "p-placeholder", &by(&["r-layer"]), "x").unwrap();
        rs.push(ok);
        refuse(
            &rs,
            "p-placeholder",
            &["r-layer"],
            "x",
            "already has a disposition",
        );
    }

    /// validate_row: a Superseded row may hold no bytes, must name distinct
    /// resolvers other than itself.
    #[test]
    fn superseded_row_validation() {
        let inv = inv();
        let ok = row(&inv, &rows(&inv), "p-placeholder", &by(&["r-layer"]), "x").unwrap();
        let mut with_bytes = ok.clone();
        let held = captured(&inv, "r-layer", Disposition::CapturedUnpinned);
        with_bytes.blobs = held.blobs;
        with_bytes.second_copy = held.second_copy;
        let e = manifest::validate_row(&with_bytes).unwrap_err();
        assert!(e.contains("holds no bytes"), "{e}");
        let mut itself = ok.clone();
        itself.disposition = Disposition::Superseded {
            by: by(&["p-placeholder"]),
            reason: "x".into(),
        };
        assert!(manifest::validate_row(&itself).is_err());
        let mut twice = ok;
        twice.disposition = Disposition::Superseded {
            by: by(&["r-layer", "r-layer"]),
            reason: "x".into(),
        };
        assert!(manifest::validate_row(&twice).is_err());
    }
}
