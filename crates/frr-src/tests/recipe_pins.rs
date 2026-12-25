//! BDX-0020. Exercise Waybill's actual pin on the exact segment files
//! whose recipe bodies are independently checked in frr-claim.
#[path = "../../../fixtures/gauge/recipes/segment.rs"]
mod segment;
use frr_core::ContentHash;
use frr_src::cut::{ReportingPopulationRecipe, SeriesSegment};
use segment::Segment;
use std::collections::BTreeSet;

#[test]
fn recipe_pins_bind_the_published_series() {
    let mut recipes = BTreeSet::new();
    let mut registered = BTreeSet::new();
    for text in [
        include_str!("../../../fixtures/gauge/recipes/up-ep724-dwell/segment.toml"),
        include_str!("../../../fixtures/gauge/recipes/statcan-23-10-0216-tonnes/segment.toml"),
        include_str!("../../../fixtures/gauge/recipes/statcan-23-10-0216-cars/segment.toml"),
        include_str!("../../../fixtures/gauge/recipes/attrapi-annual-2025-record/segment.toml"),
        include_str!("../../../fixtures/gauge/recipes/attrapi-monthly-perimeter/segment.toml"),
    ] {
        let row: Segment<ReportingPopulationRecipe> = toml::from_str(text).unwrap();
        let start = row.start();
        assert!(recipes.insert(row.recipe.0), "two recipes share a pin");
        assert_eq!(
            row.predecessor,
            row.predecessor_key
                .as_deref()
                .map(|s| ContentHash::hash(s.as_bytes()))
        );
        let Some(source) = row.source else {
            assert_eq!(
                row.source_label.as_deref(),
                Some("SICT Anuario Estadístico 2025, p. 83")
            );
            assert!(row.predecessor.is_none() && row.continuity.is_none());
            eprintln!(
                "annual statistic pinned at {} without asserting a source registration",
                row.recipe.0
            );
            continue;
        };
        let segment = SeriesSegment {
            source,
            series: row.series,
            recipe: row.recipe,
            valid: (start, None),
            predecessor: row.predecessor,
            continuity: row.continuity,
        };
        assert!(segment.continuity.is_none());
        if segment.source.as_str() == "SRC-US-041" {
            assert_eq!(row.definition_version, "UP-2019-12-02");
            assert_eq!(row.publisher_label.as_deref(), Some("week of 2019-12-11"));
            assert_eq!(row.period_mapping.as_deref(), Some("unresolved"));
            assert!(segment.predecessor.is_some());
        }
        eprintln!(
            "{} {} {} {}",
            segment.source, segment.series, row.period, segment.recipe.0
        );
        assert!(registered.insert((segment.source, segment.series)));
    }
    assert_eq!(recipes.len(), 5);
    assert_eq!(registered.len(), 4);
}
