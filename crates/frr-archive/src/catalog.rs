//! Inventory rows that do not come from the STB publisher listing: the STB
//! page itself, the EP 787 Federal Register notice, the Open Data Portal
//! placeholder, the Socrata series and the NARN layers (§11.5 target table).
//!
//! Each source gets at least one `Data` row and one `LicenceEvidence` row, so
//! BD-0026 can cite `LicenceEvidenceRef::Captured` for every SRC.

use crate::appj::{self, TargetClass};
use crate::inventory::{AccessMode, Role, Target};

/// Listing evidence for rows whose obligation comes from the plan, not from a
/// publisher listing.
const FROM_APP_J: &str =
    "plan App. J (no publisher listing; the target is named by the source table)";

#[allow(clippy::too_many_arguments)]
fn row(
    target_id: &str,
    src: &str,
    role: Role,
    expected_title: &str,
    endpoint: &str,
    method: AccessMode,
    expected_support: &str,
    listing_evidence: &str,
) -> Target {
    let class = appj::source(src).map_or(TargetClass::SameWeekLowerUrgency, |s| s.class);
    Target {
        target_id: target_id.to_string(),
        src: src.to_string(),
        class,
        role,
        expected_title: expected_title.to_string(),
        endpoint: endpoint.to_string(),
        method,
        expected_support: expected_support.to_string(),
        listing_evidence: listing_evidence.to_string(),
        known_gap: None,
        revision_of: None,
        publisher_note: None,
        provisional: false,
    }
}

/// A Socrata series: one bulk-export `Data` row and one metadata
/// `LicenceEvidence` row (the view JSON carries the licence field, the row
/// count and `rowsUpdatedAt`).
fn socrata(src: &str, host: &str, dataset: &str, title: &str, support: &str) -> [Target; 2] {
    let short = short_src(src);
    [
        row(
            &format!("{short}-{dataset}-data"),
            src,
            Role::Data,
            title,
            host,
            AccessMode::Soda {
                dataset: dataset.to_string(),
            },
            support,
            FROM_APP_J,
        ),
        row(
            &format!("{short}-{dataset}-licence"),
            src,
            Role::LicenceEvidence,
            &format!("{title} (dataset metadata)"),
            &format!("{host}/api/views/{dataset}.json"),
            AccessMode::HttpFile,
            "Socrata view metadata: licence, row count, rowsUpdatedAt and column schema",
            FROM_APP_J,
        ),
    ]
}

/// `SRC-US-043` -> `us043`, `SRC-NA-001` -> `na001`.
pub fn short_src(src: &str) -> String {
    src.trim_start_matches("SRC-")
        .replace('-', "")
        .to_lowercase()
}

/// Every non-listing row, in a fixed order.
pub fn static_targets(stb_listing_evidence: &str) -> Vec<Target> {
    let mut out = vec![
        row(
            "us041-page-listing",
            "SRC-US-041",
            Role::ListingEvidence,
            "Rail Service Data",
            appj::STB_RAIL_SERVICE_DATA,
            AccessMode::HttpFile,
            "The dated EP 724 publisher listing: every listed workbook, the Open Data Portal migration notice, the metric definitions and the notes on recent changes",
            stb_listing_evidence,
        ),
        row(
            "us041-page-licence",
            "SRC-US-041",
            Role::LicenceEvidence,
            "Rail Service Data",
            appj::STB_RAIL_SERVICE_DATA,
            AccessMode::HttpFile,
            "STB publication of the EP 724 files (US federal work, public domain)",
            stb_listing_evidence,
        ),
        row(
            "us054-page-licence",
            "SRC-US-054",
            Role::LicenceEvidence,
            "Rail Service Data",
            appj::STB_RAIL_SERVICE_DATA,
            AccessMode::HttpFile,
            "STB publication of the EP 787 OETA and ISP files (US federal work, public domain)",
            stb_listing_evidence,
        ),
        row(
            "us054-fr-2026-09189",
            "SRC-US-054",
            Role::Documentation,
            "Federal Register 2026-09189 (EP 787 final rule)",
            appj::FR_2026_09189,
            AccessMode::HttpFile,
            "EP 787 final rule: OETA and ISP definitions; effective 2026-06-07, initial reporting 2026-07-08",
            FROM_APP_J,
        ),
    ];

    let mut portal = row(
        "us042-portal-ep724-series",
        "SRC-US-042",
        Role::Data,
        "EP 724 datasets on the STB Open Data Portal",
        "https://opendata.stb.gov",
        AccessMode::Portal,
        "EP 724 successor series; the series list is unknown until the OPEN-SRC-1 probe",
        FROM_APP_J,
    );
    portal.provisional = true;
    portal.known_gap = Some(
        "Placeholder for the EP 724 successor series family; BD-0009.1's OPEN-SRC-1 probe replaces it with one row per series (appended, never edited)"
            .to_string(),
    );
    let mut portal_licence = row(
        "us042-portal-licence",
        "SRC-US-042",
        Role::LicenceEvidence,
        "STB Open Data Portal",
        "https://opendata.stb.gov",
        AccessMode::HttpFile,
        "Portal terms of use (public domain expected; OPEN-SRC-1)",
        FROM_APP_J,
    );
    portal_licence.provisional = true;
    out.push(portal);
    out.push(portal_licence);

    let agt = "https://agtransport.usda.gov";
    let dot = "https://data.transportation.gov";
    for (src, host, dataset, title, support) in [
        (
            "SRC-US-043",
            agt,
            "9z94-b4fw",
            "Rail terminal dwell (EP 724 mirror)",
            "EP 724 mirror: terminal dwell, Class I (App. J: updated 2026-11-19, last week 2026-11-13; CP and KCS series end 2025-05-02)",
        ),
        (
            "SRC-US-044",
            agt,
            "2wy9-nmz4",
            "Rail train speeds (EP 724 mirror)",
            "EP 724 mirror: train speeds, Class I (App. J: updated 2026-11-19, last week 2026-11-13)",
        ),
        (
            "SRC-US-045",
            agt,
            "iacs-9uck",
            "Trains held short (EP 724 mirror)",
            "EP 724 mirror: trains held short, Class I (App. J: updated 2026-11-19, last week 2026-11-13)",
        ),
        (
            "SRC-US-046",
            agt,
            "grdc-x6yk",
            "Cars on line (EP 724 mirror)",
            "EP 724 mirror: cars on line, Class I (App. J: updated 2026-11-19, last week 2026-11-13)",
        ),
        (
            "SRC-US-047",
            agt,
            "nwye-ushu",
            "Grain shuttle turns (EP 724 mirror)",
            "EP 724 mirror: grain shuttle turns, Class I (App. J: updated 2026-11-19, last week 2026-11-13)",
        ),
        (
            "SRC-US-048",
            agt,
            "5pbv-pd4d",
            "Coal unit train loadings (EP 724 mirror)",
            "EP 724 mirror: coal unit train loadings, Class I (App. J: updated 2026-11-19, last week 2026-11-13)",
        ),
        (
            "SRC-US-049",
            agt,
            "tb7q-kn5i",
            "Rail carloadings (EP 724 mirror)",
            "EP 724 mirror: rail carloadings, Class I (App. J: updated 2026-11-19, last week 2026-11-13)",
        ),
        (
            "SRC-US-050",
            agt,
            "cvu8-kpyk",
            "Secondary railcar auction bids",
            "Secondary railcar auction bids: car supply prices (weekly / as published)",
        ),
        (
            "SRC-US-051",
            agt,
            "f883-g4tq",
            "Railroad fuel surcharges",
            "Railroad fuel surcharges (weekly / as published)",
        ),
        (
            "SRC-US-052",
            agt,
            "xve5-xb56",
            "Public Use Waybill Sample (AgTransport mirror)",
            "Mirror of SRC-US-061 (PUWS); needs a cell-equality check",
        ),
        (
            "SRC-US-028",
            dot,
            "8wvp-gjhh",
            "FRA Form 55 operational data (6 Year View)",
            "System x month train-miles, yard switching miles, employee hours; 2021 to 2026-08",
        ),
        (
            "SRC-US-021",
            dot,
            "m2f8-22s6",
            "FRA Crossing Inventory (Form 71), current",
            "438,967 crossing rows, 265 columns, updated daily",
        ),
        (
            "SRC-US-022",
            dot,
            "vhwz-raag",
            "FRA Crossing Inventory (Form 71) history",
            "Every Form 71 version",
        ),
    ] {
        out.extend(socrata(src, host, dataset, title, support));
    }

    out.push(row(
        "na001-lines-data",
        "SRC-NA-001",
        Role::Data,
        "NTAD North American Rail Network Lines",
        appj::NARN_LINES_LAYER,
        AccessMode::ArcGisRest { page_size: 2000 },
        "302,774 arcs, 34 fields, EPSG:4326; ID-chunked read with no historic moment (CapturedUnpinned)",
        FROM_APP_J,
    ));
    out.push(row(
        "na001-lines-licence",
        "SRC-NA-001",
        Role::LicenceEvidence,
        "NTAD North American Rail Network Lines (layer metadata)",
        &format!("{}?f=json", appj::NARN_LINES_LAYER),
        AccessMode::HttpFile,
        "Layer JSON: licenceInfo, maxRecordCount, editingInfo.dataLastEditDate, supportsQueryWithHistoricMoment",
        FROM_APP_J,
    ));
    out.push(row(
        "na001-dictionary",
        "SRC-NA-001",
        Role::Documentation,
        "NARN Lines data dictionary",
        "https://doi.org/10.21949/1528950",
        AccessMode::HttpFile,
        "Field definitions for the 34 line fields",
        FROM_APP_J,
    ));
    let mut nodes = row(
        "na002-nodes-data",
        "SRC-NA-002",
        Role::Data,
        "NTAD NARN Nodes",
        appj::NARN_ORG_SERVICES,
        AccessMode::ManualAcquisition {
            instructions: "App. J records the Nodes FeatureServer without a URL (B1 W4). Resolve the layer under this organisation's services root, append it as a new ArcGisRest row, then capture it ID-chunked".to_string(),
        },
        "250,204 nodes with BNDRY codes",
        FROM_APP_J,
    );
    nodes.provisional = true;
    out.push(nodes);
    out.push(row(
        "na002-dictionary-licence",
        "SRC-NA-002",
        Role::LicenceEvidence,
        "NARN Nodes data dictionary",
        "https://doi.org/10.21949/1529070",
        AccessMode::HttpFile,
        "Dictionary and use statement for the node layer",
        FROM_APP_J,
    ));
    out
}
