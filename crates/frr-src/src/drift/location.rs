use super::*;
use frr_core::key::SnapshotId;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocationProbe {
    pub url: String,
    pub status: u16,
    /// The `Location` header of a redirect.
    pub location: Option<String>,
    /// A migration notice published by the source.
    pub migration_notice: Option<String>,
}

fn host(url: &str) -> Option<&str> {
    let rest = url.split_once("://")?.1;
    Some(rest.split(['/', '?', '#']).next().unwrap_or(rest))
}

/// `notice` is the snapshot of the captured probe response or migration notice.
pub fn check(probe: &LocationProbe, notice: SnapshotId) -> (DriftCheck, Option<Relocation>) {
    let relocate = DriftCheck::Relocate { notice };
    if let Some(to) = &probe.migration_notice {
        let to = Some(to.clone());
        return (relocate, Some(Relocation::Migrate { to }));
    }
    let moved_host = probe
        .location
        .as_deref()
        .and_then(host)
        .is_some_and(|h| Some(h) != host(&probe.url));
    match probe.status {
        301 | 308 => (
            relocate,
            Some(Relocation::Migrate {
                to: probe.location.clone(),
            }),
        ),
        302 | 303 | 307 if moved_host => (
            relocate,
            Some(Relocation::Migrate {
                to: probe.location.clone(),
            }),
        ),
        404 | 410 => (relocate, Some(Relocation::Migrate { to: None })),
        401 | 403 | 451 => (
            relocate,
            Some(Relocation::Manual(AccessMode::ManualAcquisition {
                instructions: format!(
                    "{} answered HTTP {}; automated polling stops and a human acquires the data under the source's terms",
                    probe.url, probe.status
                ),
            })),
        ),
        200..=399 => (
            DriftCheck::Clear {
                stat: stat(
                    DriftValue::Count(u64::from(probe.status)),
                    DriftValue::Count(399),
                    None,
                ),
            },
            None,
        ),
        s => (
            DriftCheck::NotApplicable {
                reason: format!("HTTP {s} is transient; no location verdict"),
            },
            None,
        ),
    }
}
