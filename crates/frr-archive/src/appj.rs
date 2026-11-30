//! The App. J source table the Week-0 inventory answers to (plan App. J.3,
//! J.4, J.9 and §11.5's target table).
//!
//! A fetcher refuses any URL its source does not list (`SourceEntry.endpoints`
//! rule, BD-0025). The Week-0 inventory applies the same rule early: every
//! row's endpoint must be one of its source's App. J endpoints, a sub-path of
//! one, or a file under a root that the App. J page itself lists (the STB
//! upload folders). [`endpoint_permitted`] is that check.

use serde::{Deserialize, Serialize};

/// What kind of obligation a target is. The class decides which denominator
/// a row enters, so BD-0033's overlap selector never has to guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TargetClass {
    /// SRC-US-041: EP 724 weekly per-carrier files, the consolidated workbook,
    /// the page listing, definitions and methodology.
    Ep724Workbook,
    /// SRC-US-054: EP 787 OETA and ISP files, the final rule and carrier
    /// methodology notes. A separate collection, never an EP 724 mirror.
    Ep787ServiceMetrics,
    /// SRC-US-042: the STB Open Data Portal successor series.
    StbOpenDataPortal,
    /// SRC-US-043 … SRC-US-049: the only series that enter EP 724 overlap
    /// denominators.
    AgTransportEp724Mirror,
    /// SRC-US-050 and SRC-US-051: auction bids and fuel surcharges.
    AgTransportSecondary,
    /// SRC-US-052: the PUWS mirror.
    AgTransportPuwsMirror,
    /// SRC-US-028, SRC-NA-001/002, SRC-US-021/022: same week, lower urgency.
    SameWeekLowerUrgency,
}

/// One App. J source as the Week-0 inventory uses it.
#[derive(Debug)]
pub struct Source {
    pub src: &'static str,
    pub class: TargetClass,
    pub publisher: &'static str,
    /// Endpoints as App. J records them, made absolute with `https://`.
    pub endpoints: &'static [&'static str],
    /// URL roots of files the App. J page lists; a row under one of these
    /// must cite a listing capture in `listing_evidence`.
    pub listed_roots: &'static [&'static str],
    /// Socrata dataset IDs App. J names for this source.
    pub datasets: &'static [&'static str],
    /// Where the endpoint text comes from, and anything inferred.
    pub provenance: &'static str,
}

const STB_PAGE: &str = "https://www.stb.gov/reports-data/rail-service-data/";
const STB_UPLOADS: &str = "https://www.stb.gov/wp-content/uploads/";
const STB_DCMS: &str = "https://dcms-external.s3.amazonaws.com/DCMS_External_PROD/";
const AGTRANSPORT: &str = "https://agtransport.usda.gov";
const DOT_DATA: &str = "https://data.transportation.gov";

/// The STB Rail Service Data page (SRC-US-041's App. J endpoint).
pub const STB_RAIL_SERVICE_DATA: &str = STB_PAGE;

/// The NARN Lines layer (SRC-NA-001's App. J endpoint).
pub const NARN_LINES_LAYER: &str = "https://services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0";

/// The ArcGIS organisation services root that hosts the NARN layers.
pub const NARN_ORG_SERVICES: &str =
    "https://services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services";

/// The FR notice of the EP 787 final rule (SRC-US-054's App. J endpoint).
pub const FR_2026_09189: &str =
    "https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm";

/// Every source the Week-0 inventory must cover (§11.5 target table).
pub const SOURCES: &[Source] = &[
    Source {
        src: "SRC-US-041",
        class: TargetClass::Ep724Workbook,
        publisher: "STB",
        endpoints: &[STB_PAGE],
        listed_roots: &[STB_UPLOADS, STB_DCMS],
        datasets: &[],
        provenance: "App. J.3 row SRC-US-041; files are the ones the page lists",
    },
    Source {
        src: "SRC-US-054",
        class: TargetClass::Ep787ServiceMetrics,
        publisher: "STB",
        endpoints: &[FR_2026_09189, STB_PAGE],
        listed_roots: &[STB_UPLOADS],
        datasets: &[],
        provenance: "App. J.3 row SRC-US-054; files are the ones the STB page lists",
    },
    Source {
        src: "SRC-US-042",
        class: TargetClass::StbOpenDataPortal,
        publisher: "STB",
        endpoints: &["https://opendata.stb.gov"],
        listed_roots: &[],
        datasets: &[],
        provenance: "App. J.3 row SRC-US-042; series rows wait on the OPEN-SRC-1 probe (BD-0009.1)",
    },
    agt(
        "SRC-US-043",
        TargetClass::AgTransportEp724Mirror,
        &["9z94-b4fw"],
    ),
    agt(
        "SRC-US-044",
        TargetClass::AgTransportEp724Mirror,
        &["2wy9-nmz4"],
    ),
    agt(
        "SRC-US-045",
        TargetClass::AgTransportEp724Mirror,
        &["iacs-9uck"],
    ),
    agt(
        "SRC-US-046",
        TargetClass::AgTransportEp724Mirror,
        &["grdc-x6yk"],
    ),
    agt(
        "SRC-US-047",
        TargetClass::AgTransportEp724Mirror,
        &["nwye-ushu"],
    ),
    agt(
        "SRC-US-048",
        TargetClass::AgTransportEp724Mirror,
        &["5pbv-pd4d"],
    ),
    agt(
        "SRC-US-049",
        TargetClass::AgTransportEp724Mirror,
        &["tb7q-kn5i"],
    ),
    agt(
        "SRC-US-050",
        TargetClass::AgTransportSecondary,
        &["cvu8-kpyk"],
    ),
    agt(
        "SRC-US-051",
        TargetClass::AgTransportSecondary,
        &["f883-g4tq"],
    ),
    agt(
        "SRC-US-052",
        TargetClass::AgTransportPuwsMirror,
        &["xve5-xb56"],
    ),
    Source {
        src: "SRC-US-028",
        class: TargetClass::SameWeekLowerUrgency,
        publisher: "FRA",
        endpoints: &[DOT_DATA],
        listed_roots: &[],
        datasets: &["8wvp-gjhh"],
        provenance: "App. J.2 row SRC-US-028 names only `8wvp-gjhh`; the data.transportation.gov host is HYPOTHESIS (the FRA Socrata host App. J gives for SRC-US-021)",
    },
    Source {
        src: "SRC-US-021",
        class: TargetClass::SameWeekLowerUrgency,
        publisher: "FRA",
        endpoints: &[DOT_DATA],
        listed_roots: &[],
        datasets: &["m2f8-22s6"],
        provenance: "App. J.2 row SRC-US-021: https://data.transportation.gov/resource/m2f8-22s6.json and bulk /api/v3/views/m2f8-22s6/export.csv?accessType=DOWNLOAD",
    },
    Source {
        src: "SRC-US-022",
        class: TargetClass::SameWeekLowerUrgency,
        publisher: "FRA",
        endpoints: &[DOT_DATA],
        listed_roots: &[],
        datasets: &["vhwz-raag"],
        provenance: "App. J.2 row SRC-US-022 names only `vhwz-raag`; host as SRC-US-021",
    },
    Source {
        src: "SRC-NA-001",
        class: TargetClass::SameWeekLowerUrgency,
        publisher: "BTS / FRA",
        endpoints: &[
            NARN_LINES_LAYER,
            "https://doi.org/10.21949/1528950",
            "https://usdot.maps.arcgis.com/sharing/rest/content/items/a25803f5d7a84de3a3f68ae21e3ec7d1/data",
        ],
        listed_roots: &[],
        datasets: &[],
        provenance: "App. J.1 row SRC-NA-001 (layer and data dictionary DOI); the item data URL is the DOI's HTTP 302 target, observed 2026-11-30 (the capture tool never follows a redirect)",
    },
    Source {
        src: "SRC-NA-002",
        class: TargetClass::SameWeekLowerUrgency,
        publisher: "BTS / FRA",
        endpoints: &[
            NARN_ORG_SERVICES,
            "https://doi.org/10.21949/1529070",
            "https://usdot.maps.arcgis.com/sharing/rest/content/items/c7a6d42ad2c7477c8e35f2a80d970cac/data",
        ],
        listed_roots: &[],
        datasets: &[],
        provenance: "App. J.1 row SRC-NA-002 records \"Nodes FeatureServer (B1 W4)\" without a URL; only the dictionary DOI is verbatim, the services root is SRC-NA-001's organisation; the item data URL is the DOI's HTTP 302 target, observed 2026-11-30",
    },
];

const fn agt(src: &'static str, class: TargetClass, datasets: &'static [&'static str]) -> Source {
    Source {
        src,
        class,
        publisher: "USDA AMS",
        endpoints: &[AGTRANSPORT],
        listed_roots: &[],
        datasets,
        provenance: "App. J.3–J.5 AgTransport rows: host `agtransport.usda.gov` and the dataset ID",
    }
}

/// Look up an App. J source by SRC ID.
pub fn source(src: &str) -> Option<&'static Source> {
    SOURCES.iter().find(|s| s.src == src)
}

/// True when `endpoint` is one of the source's App. J endpoints, a sub-path or
/// query of one (`<endpoint>/…` or `<endpoint>?…`), or a file under one of
/// its listed roots.
pub fn endpoint_permitted(source: &Source, endpoint: &str) -> bool {
    let under = |base: &str| {
        endpoint == base
            || endpoint.strip_prefix(base).is_some_and(|rest| {
                base.ends_with('/') || rest.starts_with('/') || rest.starts_with('?')
            })
    };
    source.endpoints.iter().any(|e| under(e)) || source.listed_roots.iter().any(|r| under(r))
}

/// True when `endpoint` sits under one of the source's listed roots and not
/// under an App. J endpoint itself, so the row must cite a listing capture.
pub fn needs_listing_capture(source: &Source, endpoint: &str) -> bool {
    !source
        .endpoints
        .iter()
        .any(|e| endpoint == *e || endpoint.starts_with(&format!("{e}?")))
        && source.listed_roots.iter().any(|r| endpoint.starts_with(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_ids_unique_and_cover_section_11_5() {
        let mut ids: Vec<_> = SOURCES.iter().map(|s| s.src).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "duplicate SRC id");
        for want in [
            "SRC-US-041",
            "SRC-US-054",
            "SRC-US-042",
            "SRC-US-043",
            "SRC-US-044",
            "SRC-US-045",
            "SRC-US-046",
            "SRC-US-047",
            "SRC-US-048",
            "SRC-US-049",
            "SRC-US-050",
            "SRC-US-051",
            "SRC-US-052",
            "SRC-US-028",
            "SRC-NA-001",
            "SRC-NA-002",
            "SRC-US-021",
            "SRC-US-022",
        ] {
            assert!(source(want).is_some(), "{want} missing");
        }
    }

    #[test]
    fn endpoint_boundaries() {
        let stb = source("SRC-US-041").unwrap();
        assert!(endpoint_permitted(stb, STB_PAGE));
        assert!(endpoint_permitted(
            stb,
            "https://www.stb.gov/wp-content/uploads/files/rsir/CSX/CSX%20Data%202026-11-04.xlsx"
        ));
        assert!(!endpoint_permitted(stb, "https://www.stb.gov/other/page"));
        assert!(!endpoint_permitted(
            stb,
            "https://evil.example/www.stb.gov/wp-content/uploads/x"
        ));
        let agt = source("SRC-US-043").unwrap();
        assert!(endpoint_permitted(
            agt,
            "https://agtransport.usda.gov/api/views/9z94-b4fw.json"
        ));
        assert!(!endpoint_permitted(
            agt,
            "https://agtransport.usda.gov.evil.example/x"
        ));
        assert!(needs_listing_capture(
            stb,
            "https://www.stb.gov/wp-content/uploads/STB-1145-CSXT.csv"
        ));
        assert!(!needs_listing_capture(stb, STB_PAGE));
    }
}
