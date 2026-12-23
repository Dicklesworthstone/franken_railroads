//! Enumerate the STB Rail Service Data publisher listing into inventory rows
//! (BD-0007.1 "content built from the STB publisher inventory").
//!
//! The page lists every EP 724 weekly file since 2015 (per-carrier `.xlsx`,
//! `.xls` and `.pdf` under `files/rsir/<folder>/`), the consolidated
//! workbook, the EP 724 methodology PDFs, and the EP 787 OETA/ISP files
//! (`STB-1145-*`, `STB-1251-*`). Every listed document link becomes either a
//! row or an explicit exclusion with a reason, so the enumeration's
//! denominator is visible: `anchors -> unique files -> rows + excluded`.

use std::collections::BTreeSet;

use crate::appj;
use crate::catalog::short_src;
use crate::inventory::{AccessMode, Role, Target};

/// Document extensions the enumeration treats as listed files.
const FILE_EXTS: [&str; 5] = ["xlsx", "xls", "pdf", "csv", "zip"];

/// The capture of the listing page the rows cite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListingCapture {
    pub url: String,
    pub retrieved_at: String,
    pub sha256: String,
}

impl ListingCapture {
    /// `listing_evidence` text: `<url>@<retrieved_at>#sha256:<hex>`.
    pub fn evidence(&self) -> String {
        format!("{}@{}#sha256:{}", self.url, self.retrieved_at, self.sha256)
    }
}

/// One `<a href>` the page lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anchor {
    pub href: String,
    pub text: String,
    pub title_attr: Option<String>,
}

/// A listed file left out of the inventory, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Excluded {
    pub endpoint: String,
    pub reason: String,
}

/// A publisher note on the page: "<date>: <carrier> Correction Report Date <date>".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    pub noted_on: String,
    pub folder: String,
    pub report_date: String,
}

/// The result of enumerating one listing capture.
#[derive(Debug, Clone)]
pub struct Enumeration {
    pub anchors: usize,
    pub unique_files: usize,
    pub targets: Vec<Target>,
    pub excluded: Vec<Excluded>,
    pub corrections: Vec<Correction>,
}

/// Extract every `<a …>…</a>` from `html`.
pub fn anchors(html: &str) -> Vec<Anchor> {
    let lower = html.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(off) = lower[pos..].find("<a") {
        let start = pos + off;
        let after = lower.as_bytes().get(start + 2).copied();
        if !matches!(after, Some(b' ' | b'\t' | b'\n' | b'\r')) {
            pos = start + 2;
            continue;
        }
        let Some(tag_end) = lower[start..].find('>').map(|i| start + i) else {
            break;
        };
        let tag = &html[start..tag_end];
        let Some(close) = lower[tag_end..].find("</a>").map(|i| tag_end + i) else {
            break;
        };
        if let Some(href) = attr(tag, "href") {
            out.push(Anchor {
                href: decode_entities(&href),
                text: collapse(&decode_entities(&strip_tags(&html[tag_end + 1..close]))),
                title_attr: attr(tag, "title").map(|t| collapse(&decode_entities(&t))),
            });
        }
        pos = close + 4;
    }
    out
}

/// The value of attribute `name` in a start tag (double- or single-quoted).
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(off) = lower[from..].find(name) {
        let i = from + off;
        let before_ok = i > 0 && lower.as_bytes()[i - 1].is_ascii_whitespace();
        let rest = lower[i + name.len()..].trim_start();
        if before_ok && rest.starts_with('=') {
            let value_start = tag.len() - rest.len() + 1;
            let value = tag[value_start..].trim_start();
            let quote = value.chars().next()?;
            if quote == '"' || quote == '\'' {
                let body = &value[1..];
                return body.find(quote).map(|end| body[..end].to_string());
            }
            let end = value
                .find(|c: char| c.is_whitespace())
                .unwrap_or(value.len());
            return Some(value[..end].to_string());
        }
        from = i + name.len();
    }
    None
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Decode the HTML entities a WordPress page emits: the named basics and
/// numeric references.
pub fn decode_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(semi) = rest.find(';').filter(|&j| j <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..semi];
        let decoded = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ => name
                .strip_prefix("#x")
                .or_else(|| name.strip_prefix("#X"))
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &rest[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Make a listed href absolute against the STB page.
pub fn absolute(href: &str) -> String {
    let href = href.trim();
    if href.starts_with("https://") || href.starts_with("http://") {
        href.to_string()
    } else if let Some(rest) = href.strip_prefix("//") {
        format!("https://{rest}")
    } else if href.starts_with('/') {
        format!("https://www.stb.gov{href}")
    } else {
        format!("{}{href}", appj::STB_RAIL_SERVICE_DATA)
    }
}

/// Percent-decode a URL path segment for titles and IDs (never for endpoints).
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    let hex = |c: u8| {
        char::from(c)
            .to_digit(16)
            .and_then(|d| u8::try_from(d).ok())
    };
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2]))
        {
            out.push(h * 16 + l);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn extension(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let last = path.rsplit('/').next()?;
    let (_, ext) = last.rsplit_once('.')?;
    let ext = ext.to_ascii_lowercase();
    FILE_EXTS.contains(&ext.as_str()).then_some(ext)
}

/// The first `YYYY-MM-DD` in `s`.
pub fn iso_date(s: &str) -> Option<String> {
    let b = s.as_bytes();
    (0..b.len().saturating_sub(9)).find_map(|i| {
        let w = &b[i..i + 10];
        let digits = |r: std::ops::Range<usize>| w[r].iter().all(u8::is_ascii_digit);
        (digits(0..4) && w[4] == b'-' && digits(5..7) && w[7] == b'-' && digits(8..10))
            .then(|| s[i..i + 10].to_string())
    })
}

/// `MM-DD-YY` anywhere in `s` as `20YY-MM-DD` (the anchor text of 2015-era files).
fn short_date(s: &str) -> Option<String> {
    let b = s.as_bytes();
    (0..b.len().saturating_sub(7)).find_map(|i| {
        let w = &b[i..i + 8];
        let digits = |r: std::ops::Range<usize>| w[r].iter().all(u8::is_ascii_digit);
        let bounded = i == 0 || !b[i - 1].is_ascii_digit();
        let end_ok = b.get(i + 8).is_none_or(|c| !c.is_ascii_digit());
        (bounded
            && end_ok
            && digits(0..2)
            && w[2] == b'-'
            && digits(3..5)
            && w[5] == b'-'
            && digits(6..8))
        .then(|| {
            format!(
                "20{}-{}-{}",
                &s[i + 6..i + 8],
                &s[i..i + 2],
                &s[i + 3..i + 5]
            )
        })
    })
}

/// `M-DD-YYYY` / `MM-DD-YYYY` as `YYYY-MM-DD`.
fn us_date(s: &str) -> Option<String> {
    let mut parts = s
        .trim_matches(|c: char| !c.is_ascii_digit())
        .split(['-', '/']);
    let (m, d, y) = (parts.next()?, parts.next()?, parts.next()?);
    let (m, d, y): (u32, u32, u32) = (m.parse().ok()?, d.parse().ok()?, y.parse().ok()?);
    (parts.next().is_none() && (1..=12).contains(&m) && (1..=31).contains(&d) && y > 1999)
        .then(|| format!("{y:04}-{m:02}-{d:02}"))
}

/// Publisher correction notes in the page text.
pub fn corrections(html: &str) -> Vec<Correction> {
    let text = collapse(&decode_entities(&strip_tags(html)));
    let words: Vec<&str> = text.split(' ').collect();
    let mut out = Vec::new();
    for i in 0..words.len() {
        if i >= 4 && words.get(i..i + 3) == Some(&["Correction", "Report", "Date"][..]) {
            let Some(report_date) = words.get(i + 3).and_then(|d| us_date(d)) else {
                continue;
            };
            let noted_on = words[i - 4..i - 1]
                .join(" ")
                .trim_end_matches(':')
                .to_string();
            out.push(Correction {
                noted_on,
                folder: words[i - 1].to_string(),
                report_date,
            });
        }
    }
    out
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-')
        .chars()
        .take(56)
        .collect::<String>()
        .trim_end_matches('-')
        .to_string()
}

/// A stable ID: readable slug plus 8 hex of the endpoint's sha256.
pub fn target_id(src: &str, endpoint: &str) -> String {
    let path = endpoint.split(['?', '#']).next().unwrap_or(endpoint);
    let mut segs = path.rsplit('/');
    let file = percent_decode(segs.next().unwrap_or_default());
    let folder = percent_decode(segs.next().unwrap_or_default());
    let hash = &crate::sha256_hex(endpoint.as_bytes())[..8];
    format!(
        "{}-{}-{hash}",
        short_src(src),
        slug(&format!("{folder} {file}"))
    )
}

pub(crate) const CSXT_GAP: &str = "CSXT system outage of 2026-10-27: EP 724 and EP 787 data for the week ending 2026-10-30 omit 2026-10-27 to 2026-10-29; CSX committed to restated reports if the data are recovered (STB notice of 2026-11-05). A restatement is a separate target with revision_of set.";

// Reproduce the frozen obligations through the last pre-BDX-0129 enumeration.
// Only the *description* is versioned. Observations always use the CSV itself.
const LAST_LEGACY_LISTING: &str = "2026-12-02T21:00:50Z";
const LEGACY_PERIOD: &str = ", weekly time series since 2026-07-08";
const ROW_PERIOD: &str = ", weekly reporting periods as recorded in the data";

/// Correcting our description alone does not constitute a publisher revision.
pub(crate) fn corrected_service_description(old: &Target, new: &Target) -> bool {
    old.src == "SRC-US-054"
        && old.role == Role::Data
        && old
            .expected_support
            .strip_suffix(LEGACY_PERIOD)
            .is_some_and(|prefix| new.expected_support.strip_suffix(ROW_PERIOD) == Some(prefix))
}

/// Classify one listed file.
fn classify(
    endpoint: &str,
    title: &str,
    corrections: &[Correction],
    evidence: &str,
    legacy_listing: bool,
) -> Result<Target, String> {
    let decoded = percent_decode(endpoint);
    let file = decoded.rsplit('/').next().unwrap_or_default().to_string();
    let ext = extension(endpoint).unwrap_or_default();
    let expected_title = if title.is_empty() {
        file.clone()
    } else {
        title.to_string()
    };

    let (src, role, support, known_gap, note) = if let Some(rest) =
        decoded.split("/files/rsir/").nth(1)
    {
        let folder = rest.split('/').next().unwrap_or_default().to_string();
        let date = iso_date(&file).or_else(|| short_date(title));
        let what = if folder == "All Class 1 Railroads" {
            "EP 724 consolidated workbook, all Class I railroads (discontinued after 2026-12-31)"
                .to_string()
        } else {
            format!(
                "EP 724 weekly report, reporter folder {folder}, report date {}, format {ext}",
                date.as_deref().unwrap_or("not in the file name")
            )
        };
        let gap = ((folder == "CSX" && date.as_deref() == Some("2026-11-04"))
            || folder == "All Class 1 Railroads")
            .then(|| {
                format!(
                    "{CSXT_GAP} Report date 2026-11-04 is taken as the filing for that week (HYPOTHESIS: Wednesday filing for the prior reporting week)."
                )
            });
        let note = corrections
            .iter()
            .find(|c| c.folder == folder && date.as_deref() == Some(c.report_date.as_str()))
            .map(|c| {
                format!(
                    "Publisher correction noted {}: the {} file for report date {} was updated in place; the bytes listed now are the corrected version",
                    c.noted_on, c.folder, c.report_date
                )
            });
        ("SRC-US-041", Role::Data, what, gap, note)
    } else if file.starts_with("STB-1145-") || file.starts_with("STB-1251-") {
        let role = if file.contains("Methodology") {
            Role::Documentation
        } else {
            Role::Data
        };
        let reporter = file
            .trim_end_matches(&format!(".{ext}"))
            .split('-')
            .nth(2)
            .unwrap_or_default()
            .to_string();
        let period = if legacy_listing || role != Role::Data {
            LEGACY_PERIOD
        } else {
            ROW_PERIOD
        };
        let what = format!(
            "EP 787 {} ({}), reporter {reporter}{period}",
            if file.starts_with("STB-1145-") {
                "49 CFR 1145.8 OETA and ISP reports"
            } else {
                "STB-1251 OETA and ISP reports"
            },
            if role == Role::Data {
                "data"
            } else {
                "carrier methodology"
            },
        );
        let gap = (role == Role::Data && (reporter == "CSXT" || reporter == "ALL"))
            .then(|| CSXT_GAP.to_string());
        ("SRC-US-054", role, what, gap, None)
    } else if file.contains("ep_770") {
        return Err("EP 770 service compilation: not a §11.5 Week-0 target class".to_string());
    } else if ext == "pdf" {
        let what = if file.to_ascii_lowercase().contains("methodology") {
            "EP 724 carrier methodology (metric definitions)".to_string()
        } else {
            format!("EP 724 documentation linked from the listing (anchor text {title:?})")
        };
        ("SRC-US-041", Role::Documentation, what, None, None)
    } else {
        return Err(format!(
            "listed .{ext} file outside the EP 724 and EP 787 folders"
        ));
    };

    Ok(Target {
        target_id: target_id(src, endpoint),
        src: src.to_string(),
        class: appj::source(src)
            .expect("SRC-US-041 and SRC-US-054 are App. J sources")
            .class,
        role,
        expected_title,
        endpoint: endpoint.to_string(),
        method: AccessMode::HttpFile,
        expected_support: support,
        listing_evidence: evidence.to_string(),
        known_gap,
        revision_of: None,
        publisher_note: note,
        provisional: false,
    })
}

/// Enumerate a listing capture: every listed file becomes a row or an
/// exclusion.
pub fn enumerate(html: &str, capture: &ListingCapture) -> Enumeration {
    let all = anchors(html);
    let corrections = corrections(html);
    let evidence = capture.evidence();
    let legacy_listing = crate::time::parse_utc(&capture.retrieved_at)
        .zip(crate::time::parse_utc(LAST_LEGACY_LISTING))
        .is_some_and(|(date, last)| date <= last);
    let mut seen = BTreeSet::new();
    let mut targets = Vec::new();
    let mut excluded = Vec::new();
    let mut unique_files = 0;
    let mut anchor_files = 0;
    for a in &all {
        let endpoint = absolute(&a.href);
        if extension(&endpoint).is_none() {
            continue;
        }
        anchor_files += 1;
        if !seen.insert(endpoint.clone()) {
            continue;
        }
        unique_files += 1;
        let title = if a.text.is_empty() {
            a.title_attr.clone().unwrap_or_default()
        } else {
            a.text.clone()
        };
        match classify(&endpoint, &title, &corrections, &evidence, legacy_listing) {
            Ok(t) => targets.push(t),
            Err(reason) => excluded.push(Excluded { endpoint, reason }),
        }
    }
    Enumeration {
        anchors: anchor_files,
        unique_files,
        targets,
        excluded,
        corrections,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<p>Notes October 9, 2026: CPKC Correction Report Date 10-07-2026 CPKC submitted</p>
<a href="https://www.stb.gov/wp-content/uploads/files/rsir/CSX/CSX%20Data%202026-11-04.xlsx">Nov 4</a>
<A class="x" HREF='/wp-content/uploads/STB-1145-CSXT.csv'><img src="i.png" /></A>
<a href="https://www.stb.gov/wp-content/uploads/files/rsir/CPKC/CPKC%20Data%202026-10-07.xlsx" title="t">Oct&nbsp;7 &amp; more</a>
<a href="https://www.stb.gov/wp-content/uploads/files/rsir/CSX/csx_data_2015-07-08.pdf">07-08-15.pdf</a>
<a href="https://www.stb.gov/wp-content/uploads/files/rsir/CSX/CSX%20Data%202026-11-04.xlsx">dup</a>
<a href="https://www.stb.gov/wp-content/uploads/service_compilation_ep_770.csv">here</a>
<a href="/reports-data/">not a file</a>
<abbr>no</abbr>"#;

    fn capture() -> ListingCapture {
        ListingCapture {
            url: appj::STB_RAIL_SERVICE_DATA.to_string(),
            retrieved_at: "2026-11-30T03:04:31Z".to_string(),
            sha256: "00".repeat(32),
        }
    }

    #[test]
    fn anchors_parse_quotes_case_and_entities() {
        let a = anchors(PAGE);
        for x in &a {
            eprintln!("{x:?}");
        }
        assert_eq!(a.len(), 7);
        assert_eq!(a[1].href, "/wp-content/uploads/STB-1145-CSXT.csv");
        assert_eq!(a[1].text, "");
        assert_eq!(a[2].text, "Oct 7 & more");
        assert_eq!(a[2].title_attr.as_deref(), Some("t"));
    }

    #[test]
    fn enumeration_denominator_is_explicit() {
        let e = enumerate(PAGE, &capture());
        eprintln!("rows {:#?}\nexcluded {:#?}", e.targets, e.excluded);
        assert_eq!(e.anchors, 6, "six file anchors (one duplicate)");
        assert_eq!(e.unique_files, 5);
        assert_eq!(e.targets.len() + e.excluded.len(), e.unique_files);
        assert_eq!(e.excluded.len(), 1);
        assert!(e.excluded[0].reason.contains("EP 770"));
    }

    #[test]
    fn gaps_corrections_and_dates_land_on_the_right_rows() {
        let e = enumerate(PAGE, &capture());
        let by_end = |s: &str| e.targets.iter().find(|t| t.endpoint.contains(s)).unwrap();
        assert!(
            by_end("CSX%20Data%202026-11-04")
                .known_gap
                .as_deref()
                .unwrap()
                .contains("2026-10-30")
        );
        let csxt = by_end("STB-1145-CSXT.csv");
        assert_eq!(csxt.src, "SRC-US-054");
        assert_eq!(
            csxt.endpoint,
            "https://www.stb.gov/wp-content/uploads/STB-1145-CSXT.csv"
        );
        assert_eq!(csxt.expected_title, "STB-1145-CSXT.csv");
        assert!(csxt.known_gap.is_some());
        let cpkc = by_end("CPKC%20Data%202026-10-07");
        assert!(
            cpkc.publisher_note
                .as_deref()
                .unwrap()
                .contains("October 9, 2026")
        );
        assert!(cpkc.known_gap.is_none());
        assert!(
            by_end("csx_data_2015-07-08.pdf")
                .expected_support
                .contains("2015-07-08")
        );
    }

    #[test]
    fn dates_and_ids() {
        assert_eq!(
            iso_date("CSX Data 2026-11-04.xlsx").as_deref(),
            Some("2026-11-04")
        );
        assert_eq!(short_date("07-08-15.xlsx").as_deref(), Some("2015-07-08"));
        assert_eq!(short_date("2026-11-04"), None);
        assert_eq!(us_date("7-29-2026").as_deref(), Some("2026-07-29"));
        assert_eq!(us_date("13-01-2026"), None);
        let id = target_id(
            "SRC-US-041",
            "https://x/files/rsir/CSX/CSX%20Data%202026-11-04.xlsx",
        );
        assert!(
            id.starts_with("us041-csx-csx-data-2026-11-04-xlsx-"),
            "{id}"
        );
        assert_ne!(
            id,
            target_id(
                "SRC-US-041",
                "https://x/files/rsir/CSX/CSX%20Data%202026-11-04.xls"
            )
        );
    }

    #[test]
    fn entity_decoding() {
        assert_eq!(
            decode_entities("a &amp; b &#8211; c &#x41; &bogus; &"),
            "a & b \u{2013} c A &bogus; &"
        );
    }
}
