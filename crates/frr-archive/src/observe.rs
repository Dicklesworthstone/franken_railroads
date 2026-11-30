//! What a captured file shows of itself (§11.5 manifest fields
//! `schema_observed` and `observed_coverage`).
//!
//! - CSV: record count (RFC 4180 quoting, embedded newlines), column names,
//!   and the date range of the first column whose every non-empty value is a
//!   date (`YYYY-MM-DD[...]` or `M/D/YYYY`). That range is the data period
//!   actually present.
//! - xlsx: sheet names, read from `xl/workbook.xml` inside the zip container.
//!   Where a workbook keeps its reporting period is not defined by the format,
//!   so workbook coverage is not inferred here; the EP 724 layout is read from
//!   real bytes by BD-0008.

use std::io::Read;

/// Largest decompressed `xl/workbook.xml` read (a zip-bomb bound).
const WORKBOOK_XML_LIMIT: u64 = 16 << 20;

/// What a CSV file shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvObservation {
    /// Records after the header.
    pub records: u64,
    pub header: Vec<String>,
    /// `<min>..<max> (<column>)` over the first all-date column.
    pub coverage: Option<String>,
}

/// Call `f(index, fields)` for each CSV record (index 0 is the header).
/// Blank lines are not records.
fn csv_for_each(bytes: &[u8], mut f: impl FnMut(u64, &[String])) -> u64 {
    let (mut index, mut in_quotes, mut has_data) = (0u64, false, false);
    let (mut field, mut fields): (Vec<u8>, Vec<String>) = (Vec::new(), Vec::new());
    let mut flush = |field: &mut Vec<u8>, fields: &mut Vec<String>, index: &mut u64| {
        fields.push(String::from_utf8_lossy(field).into_owned());
        field.clear();
        f(*index, fields);
        fields.clear();
        *index += 1;
    };
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if in_quotes {
            if b == b'"' {
                if bytes.get(i + 1) == Some(&b'"') {
                    field.push(b'"');
                    i += 1;
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(b);
            }
        } else {
            match b {
                b'"' => {
                    in_quotes = true;
                    has_data = true;
                }
                b',' => {
                    has_data = true;
                    fields.push(String::from_utf8_lossy(&field).into_owned());
                    field.clear();
                }
                b'\n' => {
                    if has_data {
                        flush(&mut field, &mut fields, &mut index);
                    }
                    has_data = false;
                }
                b'\r' => {}
                _ => {
                    has_data = true;
                    field.push(b);
                }
            }
        }
        i += 1;
    }
    if has_data {
        flush(&mut field, &mut fields, &mut index);
    }
    index
}

/// `YYYY-MM-DD` (optionally followed by `T` or a space and a time) or
/// `M/D/YYYY` (optionally followed by a space and a time), as `YYYY-MM-DD`.
pub fn date_value(s: &str) -> Option<String> {
    let s = s.trim();
    let valid = |y: u32, m: u32, d: u32| {
        (1800..=2200).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d)
    };
    let b = s.as_bytes();
    if b.len() >= 10
        && b[4] == b'-'
        && b[7] == b'-'
        && (b.len() == 10 || matches!(b[10], b'T' | b' '))
    {
        let (y, m, d) = (
            s[0..4].parse().ok()?,
            s[5..7].parse().ok()?,
            s[8..10].parse().ok()?,
        );
        return valid(y, m, d).then(|| format!("{y:04}-{m:02}-{d:02}"));
    }
    let date = s.split(' ').next()?;
    let mut parts = date.split('/');
    let (m, d, y) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || m.len() > 2 || d.len() > 2 || y.len() != 4 {
        return None;
    }
    let (m, d, y): (u32, u32, u32) = (m.parse().ok()?, d.parse().ok()?, y.parse().ok()?);
    valid(y, m, d).then(|| format!("{y:04}-{m:02}-{d:02}"))
}

pub fn observe_csv(bytes: &[u8]) -> CsvObservation {
    struct Col {
        all_dates: bool,
        min: Option<String>,
        max: Option<String>,
    }
    let mut header = Vec::new();
    let mut cols: Vec<Col> = Vec::new();
    let total = csv_for_each(bytes, |index, fields| {
        if index == 0 {
            header = fields.to_vec();
            cols = (0..fields.len())
                .map(|_| Col {
                    all_dates: true,
                    min: None,
                    max: None,
                })
                .collect();
            return;
        }
        for (c, v) in cols.iter_mut().zip(fields) {
            if !c.all_dates || v.trim().is_empty() {
                continue;
            }
            match date_value(v) {
                Some(d) => {
                    if c.min.as_ref().is_none_or(|m| &d < m) {
                        c.min = Some(d.clone());
                    }
                    if c.max.as_ref().is_none_or(|m| &d > m) {
                        c.max = Some(d);
                    }
                }
                None => c.all_dates = false,
            }
        }
    });
    let coverage =
        cols.iter()
            .zip(&header)
            .find_map(|(c, name)| match (c.all_dates, &c.min, &c.max) {
                (true, Some(lo), Some(hi)) => Some(format!("{lo}..{hi} ({name})")),
                _ => None,
            });
    CsvObservation {
        records: total.saturating_sub(1),
        header,
        coverage,
    }
}

fn u16_at(b: &[u8], at: usize) -> Option<usize> {
    Some(usize::from(u16::from_le_bytes(
        b.get(at..at + 2)?.try_into().ok()?,
    )))
}

fn u32_at(b: &[u8], at: usize) -> Option<usize> {
    usize::try_from(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?)).ok()
}

/// The uncompressed bytes of one zip member (stored or deflated; no ZIP64).
pub fn zip_member(zip: &[u8], name: &str, limit: u64) -> Option<Vec<u8>> {
    let tail_start = zip.len().saturating_sub(22 + 65_535);
    let eocd = (tail_start..=zip.len().checked_sub(22)?)
        .rev()
        .find(|&i| zip[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])?;
    let (entries, mut at) = (u16_at(zip, eocd + 10)?, u32_at(zip, eocd + 16)?);
    for _ in 0..entries {
        if zip.get(at..at + 4)? != [0x50, 0x4b, 0x01, 0x02] {
            return None;
        }
        let (method, csize, usize_) = (
            u16_at(zip, at + 10)?,
            u32_at(zip, at + 20)?,
            u32_at(zip, at + 24)?,
        );
        let (nlen, elen, clen) = (
            u16_at(zip, at + 28)?,
            u16_at(zip, at + 30)?,
            u16_at(zip, at + 32)?,
        );
        let local = u32_at(zip, at + 42)?;
        let entry_name = zip.get(at + 46..at + 46 + nlen)?;
        at += 46 + nlen + elen + clen;
        if entry_name != name.as_bytes() {
            continue;
        }
        if zip.get(local..local + 4)? != [0x50, 0x4b, 0x03, 0x04] {
            return None;
        }
        let start = local + 30 + u16_at(zip, local + 26)? + u16_at(zip, local + 28)?;
        let data = zip.get(start..start.checked_add(csize)?)?;
        return match method {
            0 if (usize_ as u64) <= limit => Some(data.to_vec()),
            8 => {
                let mut out = Vec::new();
                flate2::read::DeflateDecoder::new(data)
                    .take(limit + 1)
                    .read_to_end(&mut out)
                    .ok()?;
                (out.len() as u64 <= limit).then_some(out)
            }
            _ => None,
        };
    }
    None
}

/// Sheet names of an xlsx workbook, in workbook order; `None` when the bytes
/// are not a readable xlsx container.
pub fn xlsx_sheet_names(bytes: &[u8]) -> Option<Vec<String>> {
    let xml = zip_member(bytes, "xl/workbook.xml", WORKBOOK_XML_LIMIT)?;
    let xml = String::from_utf8_lossy(&xml);
    let mut names = Vec::new();
    let mut rest = xml.as_ref();
    while let Some(pos) = rest.find("sheet ") {
        let before = &rest[..pos];
        rest = &rest[pos + 6..];
        if !(before.ends_with('<') || before.ends_with(':')) {
            continue;
        }
        let tag = &rest[..rest.find('>').unwrap_or(rest.len())];
        if let Some(i) = tag.find("name=\"") {
            let v = &tag[i + 6..];
            if let Some(end) = v.find('"') {
                names.push(crate::listing::decode_entities(&v[..end]));
            }
        }
    }
    Some(names)
}

/// Is this blob an xlsx workbook (by media type or file name)?
pub fn is_xlsx(media_type: &str, name: &str) -> bool {
    media_type == "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        || name.to_ascii_lowercase().ends_with(".xlsx")
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    /// A minimal zip writer for tests: stored or deflated members.
    pub(crate) fn zip(members: &[(&str, &[u8], bool)]) -> Vec<u8> {
        let (mut out, mut cd) = (Vec::new(), Vec::new());
        for (name, data, deflate) in members {
            let body = if *deflate {
                let mut e =
                    flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
                e.write_all(data).unwrap();
                e.finish().unwrap()
            } else {
                data.to_vec()
            };
            let method: u16 = if *deflate { 8 } else { 0 };
            let offset = out.len() as u32;
            let (n, c, u) = (name.len() as u16, body.len() as u32, data.len() as u32);
            out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04, 20, 0, 0, 0]);
            out.extend_from_slice(&method.to_le_bytes());
            out.extend_from_slice(&[0; 8]); // time, date, crc (not checked)
            out.extend_from_slice(&c.to_le_bytes());
            out.extend_from_slice(&u.to_le_bytes());
            out.extend_from_slice(&n.to_le_bytes());
            out.extend_from_slice(&[0, 0]);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(&body);
            cd.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02, 20, 0, 20, 0, 0, 0]);
            cd.extend_from_slice(&method.to_le_bytes());
            cd.extend_from_slice(&[0; 8]);
            cd.extend_from_slice(&c.to_le_bytes());
            cd.extend_from_slice(&u.to_le_bytes());
            cd.extend_from_slice(&n.to_le_bytes());
            cd.extend_from_slice(&[0; 12]);
            cd.extend_from_slice(&offset.to_le_bytes());
            cd.extend_from_slice(name.as_bytes());
        }
        let (cd_offset, cd_len, count) = (out.len() as u32, cd.len() as u32, members.len() as u16);
        out.extend_from_slice(&cd);
        out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0]);
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&cd_len.to_le_bytes());
        out.extend_from_slice(&cd_offset.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out
    }

    pub(crate) const WORKBOOK: &[u8] = br#"<?xml version="1.0"?><workbook xmlns:r="r"><sheets><sheet name="Dwell" sheetId="1" r:id="rId1"/><sheet name="Cars &amp; Trains" sheetId="2" r:id="rId2"/></sheets></workbook>"#;

    #[test]
    fn csv_counts_quotes_and_coverage() {
        let csv = b"week,\"yard, name\",cars\r\n2026-11-07,\"A \"\"x\"\"\",3\r\n2026-10-31T00:00:00.000,\"B\nsplit\",4\r\n\r\n2026-11-14,C,5";
        let o = observe_csv(csv);
        assert_eq!(o.records, 3);
        assert_eq!(o.header, ["week", "yard, name", "cars"]);
        assert_eq!(o.coverage.as_deref(), Some("2026-10-31..2026-11-14 (week)"));
        // A column with one non-date value is not a date column.
        let o = observe_csv(b"d,e\n11/4/2026,\nnot a date,2026-01-02\n");
        assert_eq!(o.coverage.as_deref(), Some("2026-01-02..2026-01-02 (e)"));
        assert_eq!(observe_csv(b"a,b\n1,2\n").coverage, None);
        assert_eq!(observe_csv(b"").records, 0);
    }

    #[test]
    fn date_values() {
        assert_eq!(date_value("11/4/2026").as_deref(), Some("2026-11-04"));
        assert_eq!(
            date_value("2026-11-04 10:00").as_deref(),
            Some("2026-11-04")
        );
        assert_eq!(date_value("2026-13-04"), None);
        assert_eq!(date_value("2026-11-041"), None);
        assert_eq!(date_value("1/2/26"), None);
        assert_eq!(date_value("12"), None);
    }

    #[test]
    fn xlsx_sheet_names_stored_and_deflated() {
        for deflate in [false, true] {
            let z = zip(&[
                ("[Content_Types].xml", b"<Types/>", deflate),
                ("xl/workbook.xml", WORKBOOK, deflate),
            ]);
            assert_eq!(
                xlsx_sheet_names(&z),
                Some(vec!["Dwell".to_string(), "Cars & Trains".to_string()])
            );
        }
        // Planted negatives: not a zip; a zip without the workbook; a truncated zip.
        assert_eq!(xlsx_sheet_names(b"%PDF-1.7 not a workbook"), None);
        assert_eq!(
            xlsx_sheet_names(&zip(&[("other.xml", b"<x/>", true)])),
            None
        );
        let z = zip(&[("xl/workbook.xml", WORKBOOK, true)]);
        assert_eq!(xlsx_sheet_names(&z[..z.len() / 2]), None);
    }

    #[test]
    fn zip_member_respects_limit() {
        let big = vec![b'a'; 4096];
        let z = zip(&[("xl/workbook.xml", &big, true)]);
        assert_eq!(
            zip_member(&z, "xl/workbook.xml", 4096).map(|v| v.len()),
            Some(4096)
        );
        assert_eq!(zip_member(&z, "xl/workbook.xml", 4095), None);
    }
}
