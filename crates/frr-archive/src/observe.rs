//! What a captured file shows of itself (§11.5 manifest fields
//! `schema_observed` and `observed_coverage`).
//!
//! - CSV: record count (RFC 4180 quoting, embedded newlines), column names,
//!   and the date range of the first column whose every non-empty value is a
//!   date (`YYYY-MM-DD[...]` or `M/D/YYYY`). That range is the data period
//!   actually present.
//! - xlsx: sheet names from `xl/workbook.xml`, and the date range over the
//!   workbook's date cells as OOXML defines them: numeric cells whose number
//!   format is a date format (built-in date IDs or a custom code with `d` or
//!   `y`; 1900 or 1904 date system), `t="d"` cells, and string cells whose
//!   whole value is a date. Dates embedded in longer text are not read, and
//!   which sheet or column carries the reporting week is not interpreted; a
//!   workbook with no date cell has no observed coverage.

use std::io::Read;

/// Largest decompressed xlsx part read (a zip-bomb bound).
const XML_LIMIT: u64 = 64 << 20;

/// What a CSV file shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvObservation {
    /// Records after the header.
    pub records: u64,
    pub header: Vec<String>,
    /// `<min>..<max> (<column>)` over the first all-date column.
    pub coverage: Option<String>,
}

/// Incremental CSV record walker: RFC 4180 quoting with embedded newlines;
/// blank lines are not records. Feeding the bytes in any chunking gives the
/// same records as feeding them whole.
#[derive(Default)]
struct CsvWalker {
    index: u64,
    in_quotes: bool,
    /// A `"` inside quotes whose meaning (escape or close) depends on the
    /// next byte, which may be in the next chunk.
    quote_pending: bool,
    // The general column observer is lenient. Period evidence also needs to
    // know whether any row had broken quoting or an embedded bare CR.
    invalid: bool,
    cr_pending: bool,
    has_data: bool,
    field: Vec<u8>,
    fields: Vec<String>,
}

impl CsvWalker {
    fn flush(&mut self, f: &mut impl FnMut(u64, &[String])) {
        self.fields
            .push(String::from_utf8_lossy(&self.field).into_owned());
        self.field.clear();
        f(self.index, &self.fields);
        self.fields.clear();
        self.index += 1;
    }

    /// Call `f(index, fields)` for each record completed in `bytes` (index
    /// 0 is the header).
    fn feed(&mut self, bytes: &[u8], f: &mut impl FnMut(u64, &[String])) {
        for &b in bytes {
            if self.cr_pending {
                self.invalid |= b != b'\n';
                self.cr_pending = false;
            }
            if self.quote_pending {
                self.quote_pending = false;
                if b == b'"' {
                    self.field.push(b'"');
                    continue;
                }
                self.in_quotes = false;
                self.invalid |= !matches!(b, b',' | b'\r' | b'\n');
            }
            if self.in_quotes {
                if b == b'"' {
                    self.quote_pending = true;
                } else {
                    self.field.push(b);
                }
                continue;
            }
            match b {
                b'"' => {
                    self.invalid |= !self.field.is_empty();
                    self.in_quotes = true;
                    self.has_data = true;
                }
                b',' => {
                    self.has_data = true;
                    self.fields
                        .push(String::from_utf8_lossy(&self.field).into_owned());
                    self.field.clear();
                }
                b'\n' => {
                    if self.has_data {
                        self.flush(f);
                    }
                    self.has_data = false;
                }
                b'\r' => self.cr_pending = true,
                _ => {
                    self.has_data = true;
                    self.field.push(b);
                }
            }
        }
    }

    /// End of input: the last record, if unterminated; the record count
    /// including the header.
    fn finish(&mut self, f: &mut impl FnMut(u64, &[String])) -> u64 {
        if self.has_data {
            self.flush(f);
            self.has_data = false;
        }
        self.index
    }
}

/// Walk the same logical records as capture. Require well-formed UTF-8 and
/// CSV framing when interpreting dates, reporter identities and values.
pub(crate) fn checked_csv(bytes: &[u8], mut visit: impl FnMut(u64, &[String])) -> bool {
    if bytes.contains(&0) || std::str::from_utf8(bytes).is_err() {
        return false;
    }
    let mut walker = CsvWalker::default();
    walker.feed(
        bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes),
        &mut visit,
    );
    walker.finish(&mut visit);
    !walker.invalid && (!walker.in_quotes || walker.quote_pending)
}

#[derive(Default)]
struct DateCol {
    all_dates: bool,
    min: Option<String>,
    max: Option<String>,
}

/// A year column and a month column read together (Form 55's `Year` and
/// `Report Month`): the span of `YYYY-MM` they hold, if every value parses.
#[derive(Default)]
struct YearMonth {
    year: usize,
    month: usize,
    valid: bool,
    min: Option<(u16, u8)>,
    max: Option<(u16, u8)>,
}

#[derive(Default)]
struct CsvAcc {
    header: Vec<String>,
    cols: Vec<DateCol>,
    year_month: Option<YearMonth>,
}

impl CsvAcc {
    fn record(&mut self, index: u64, fields: &[String]) {
        if index == 0 {
            self.header = fields.to_vec();
            self.cols = fields
                .iter()
                .map(|_| DateCol {
                    all_dates: true,
                    ..DateCol::default()
                })
                .collect();
            let named = |f: &dyn Fn(&str) -> bool| {
                fields
                    .iter()
                    .position(|h| f(&h.trim().to_ascii_lowercase()))
            };
            let year = named(&|h| h == "year");
            let month = named(&|h| h == "month" || h.ends_with(" month"));
            self.year_month = year.zip(month).map(|(year, month)| YearMonth {
                year,
                month,
                valid: true,
                ..YearMonth::default()
            });
            return;
        }
        if let Some(ym) = self.year_month.as_mut().filter(|ym| ym.valid) {
            let y = fields.get(ym.year).map(|v| v.trim().parse::<u16>());
            let m = fields.get(ym.month).map(|v| v.trim().parse::<u8>());
            match (y, m) {
                (Some(Ok(y)), Some(Ok(m)))
                    if (1800..=2200).contains(&y) && (1..=12).contains(&m) =>
                {
                    let ym_v = (y, m);
                    if ym.min.is_none_or(|lo| ym_v < lo) {
                        ym.min = Some(ym_v);
                    }
                    if ym.max.is_none_or(|hi| ym_v > hi) {
                        ym.max = Some(ym_v);
                    }
                }
                _ => ym.valid = false,
            }
        }
        for (c, v) in self.cols.iter_mut().zip(fields) {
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
    }
}

/// [`observe_csv`] over a stream: feed chunks, then [`CsvObserver::finish`].
#[derive(Default)]
pub struct CsvObserver {
    walker: CsvWalker,
    acc: CsvAcc,
}

impl CsvObserver {
    pub fn feed(&mut self, bytes: &[u8]) {
        let acc = &mut self.acc;
        self.walker.feed(bytes, &mut |i, f| acc.record(i, f));
    }

    pub fn finish(mut self) -> CsvObservation {
        let acc = &mut self.acc;
        let total = self.walker.finish(&mut |i, f| acc.record(i, f));
        let coverage = self
            .acc
            .cols
            .iter()
            .zip(&self.acc.header)
            .find_map(|(c, name)| match (c.all_dates, &c.min, &c.max) {
                (true, Some(lo), Some(hi)) => Some(format!("{lo}..{hi} ({name})")),
                _ => None,
            })
            .or_else(|| {
                let ym = self.acc.year_month.as_ref().filter(|ym| ym.valid)?;
                let ((y0, m0), (y1, m1)) = (ym.min?, ym.max?);
                Some(format!(
                    "{y0:04}-{m0:02}..{y1:04}-{m1:02} ({}, {})",
                    self.acc.header[ym.year], self.acc.header[ym.month]
                ))
            });
        CsvObservation {
            records: total.saturating_sub(1),
            header: self.acc.header,
            coverage,
        }
    }
}

/// Records, header and date coverage of a whole CSV file.
pub fn observe_csv(bytes: &[u8]) -> CsvObservation {
    let mut o = CsvObserver::default();
    o.feed(bytes);
    o.finish()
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

fn u16_at(b: &[u8], at: usize) -> Option<usize> {
    Some(usize::from(u16::from_le_bytes(
        b.get(at..at + 2)?.try_into().ok()?,
    )))
}

fn u32_at(b: &[u8], at: usize) -> Option<usize> {
    usize::try_from(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?)).ok()
}

/// One zip central-directory entry.
struct ZipEntry {
    name: String,
    method: usize,
    compressed: usize,
    uncompressed: usize,
    local: usize,
}

/// The central directory of a zip (no ZIP64); `None` when unreadable.
fn zip_entries(zip: &[u8]) -> Option<Vec<ZipEntry>> {
    let tail_start = zip.len().saturating_sub(22 + 65_535);
    let eocd = (tail_start..=zip.len().checked_sub(22)?)
        .rev()
        .find(|&i| zip[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])?;
    let (count, mut at) = (u16_at(zip, eocd + 10)?, u32_at(zip, eocd + 16)?);
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if zip.get(at..at + 4)? != [0x50, 0x4b, 0x01, 0x02] {
            return None;
        }
        let (nlen, elen, clen) = (
            u16_at(zip, at + 28)?,
            u16_at(zip, at + 30)?,
            u16_at(zip, at + 32)?,
        );
        out.push(ZipEntry {
            name: String::from_utf8_lossy(zip.get(at + 46..at + 46 + nlen)?).into_owned(),
            method: u16_at(zip, at + 10)?,
            compressed: u32_at(zip, at + 20)?,
            uncompressed: u32_at(zip, at + 24)?,
            local: u32_at(zip, at + 42)?,
        });
        at += 46 + nlen + elen + clen;
    }
    Some(out)
}

fn zip_read(zip: &[u8], e: &ZipEntry, limit: u64) -> Option<Vec<u8>> {
    if zip.get(e.local..e.local + 4)? != [0x50, 0x4b, 0x03, 0x04] {
        return None;
    }
    let start = e.local + 30 + u16_at(zip, e.local + 26)? + u16_at(zip, e.local + 28)?;
    let data = zip.get(start..start.checked_add(e.compressed)?)?;
    match e.method {
        0 if (e.uncompressed as u64) <= limit => Some(data.to_vec()),
        8 => {
            let mut out = Vec::new();
            flate2::read::DeflateDecoder::new(data)
                .take(limit + 1)
                .read_to_end(&mut out)
                .ok()?;
            (out.len() as u64 <= limit).then_some(out)
        }
        _ => None,
    }
}

/// The uncompressed bytes of one zip member (stored or deflated; no ZIP64).
pub fn zip_member(zip: &[u8], name: &str, limit: u64) -> Option<Vec<u8>> {
    let entries = zip_entries(zip)?;
    zip_read(zip, entries.iter().find(|e| e.name == name)?, limit)
}

/// Sheet names of an xlsx workbook, in workbook order; `None` when the bytes
/// are not a readable xlsx container.
pub fn xlsx_sheet_names(bytes: &[u8]) -> Option<Vec<String>> {
    observe_xlsx(bytes).map(|o| o.sheets)
}

/// What an xlsx workbook shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XlsxObservation {
    pub sheets: Vec<String>,
    /// `<min>..<max> (workbook date cells)`.
    pub coverage: Option<String>,
    pub date_cells: u64,
}

/// Every `<tag ...>` start tag (with `<prefix:tag` too), as the text between
/// the tag name and `>`, and what follows it.
fn start_tags<'a>(xml: &'a str, tag: &str) -> Vec<(&'a str, &'a str)> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find(tag) {
        let before = &rest[..pos];
        let after = &rest[pos + tag.len()..];
        rest = after;
        let opens = before.ends_with('<')
            || before.strip_suffix(':').is_some_and(|b| {
                b.rfind('<').is_some_and(|i| {
                    let prefix = &b[i + 1..];
                    !prefix.is_empty() && prefix.bytes().all(|c| c.is_ascii_alphanumeric())
                })
            });
        if !opens || !after.starts_with([' ', '>', '/']) {
            continue;
        }
        let end = after.find('>').unwrap_or(after.len());
        out.push((&after[..end], after.get(end + 1..).unwrap_or("")));
    }
    out
}

fn xml_attr(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag;
    let pat = format!("{name}=\"");
    while let Some(i) = rest.find(&pat) {
        let ok = i == 0 || rest.as_bytes()[i - 1].is_ascii_whitespace();
        let v = &rest[i + pat.len()..];
        if ok {
            return v
                .find('"')
                .map(|e| crate::listing::decode_entities(&v[..e]));
        }
        rest = v;
    }
    None
}

/// Text of every `<t ...>…</t>` inside `xml`, concatenated.
fn t_text(xml: &str) -> String {
    let mut out = String::new();
    for (tag, after) in start_tags(xml, "t") {
        if tag.ends_with('/') {
            continue;
        }
        if let Some(e) = after.find("</") {
            out.push_str(&crate::listing::decode_entities(&after[..e]));
        }
    }
    out
}

/// Is a number-format code a date format? Quoted text, `[...]` sections and
/// escaped characters are ignored; a date code has a `d` or a `y`.
fn date_format_code(code: &str) -> bool {
    let (mut quoted, mut bracket, mut escaped) = (false, false, false);
    for c in code.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' => escaped = true,
            '"' => quoted = !quoted,
            '[' if !quoted => bracket = true,
            ']' if !quoted => bracket = false,
            'd' | 'D' | 'y' | 'Y' if !quoted && !bracket => return true,
            _ => {}
        }
    }
    false
}

fn builtin_date_format(id: u32) -> bool {
    matches!(id, 14..=17 | 22 | 27..=36 | 50..=58)
}

/// Per cell-style index: is its number format a date format?
fn date_styles(styles: &str) -> Vec<bool> {
    let mut custom = std::collections::BTreeMap::new();
    for (tag, _) in start_tags(styles, "numFmt") {
        if let (Some(id), Some(code)) = (xml_attr(tag, "numFmtId"), xml_attr(tag, "formatCode"))
            && let Ok(id) = id.parse::<u32>()
        {
            custom.insert(id, date_format_code(&code));
        }
    }
    let Some((open, after)) = start_tags(styles, "cellXfs").into_iter().next() else {
        return Vec::new();
    };
    if open.ends_with('/') {
        return Vec::new();
    }
    let section = &after[..after.find("cellXfs>").unwrap_or(after.len())];
    start_tags(section, "xf")
        .iter()
        .map(|(tag, _)| {
            let id = xml_attr(tag, "numFmtId")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0);
            custom
                .get(&id)
                .copied()
                .unwrap_or_else(|| builtin_date_format(id))
        })
        .collect()
}

/// Excel serial day (1900 system from 1899-12-30, or 1904) as `YYYY-MM-DD`.
fn serial_date(serial: f64, date1904: bool) -> Option<String> {
    if !serial.is_finite() || serial < 61.0 || serial >= 2_958_466.0 {
        return None;
    }
    let epoch_days: i64 = if date1904 { -24_107 } else { -25_569 };
    let day = epoch_days + serial.floor() as i64;
    let s = crate::time::format_utc(day * 86_400_000);
    date_value(&s[..10])
}

/// Sheet names and the date range over the workbook's date cells; `None`
/// when the bytes are not a readable xlsx container.
pub fn observe_xlsx(bytes: &[u8]) -> Option<XlsxObservation> {
    let entries = zip_entries(bytes)?;
    let read = |name: &str| {
        entries
            .iter()
            .find(|e| e.name == name)
            .and_then(|e| zip_read(bytes, e, XML_LIMIT))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
    };
    let workbook = read("xl/workbook.xml")?;
    let sheets: Vec<String> = start_tags(&workbook, "sheet")
        .iter()
        .filter_map(|(tag, _)| xml_attr(tag, "name"))
        .collect();
    let date1904 = start_tags(&workbook, "workbookPr")
        .iter()
        .any(|(tag, _)| matches!(xml_attr(tag, "date1904").as_deref(), Some("1" | "true")));
    let styles = read("xl/styles.xml")
        .map(|s| date_styles(&s))
        .unwrap_or_default();
    let shared: Vec<String> = read("xl/sharedStrings.xml")
        .map(|x| {
            x.split("</si>")
                .filter_map(|chunk| chunk.rfind("<si").map(|i| t_text(&chunk[i..])))
                .collect()
        })
        .unwrap_or_default();
    let (mut lo, mut hi, mut date_cells): (Option<String>, Option<String>, u64) = (None, None, 0);
    for e in entries
        .iter()
        .filter(|e| e.name.starts_with("xl/worksheets/") && e.name.ends_with(".xml"))
    {
        let Some(xml) = zip_read(bytes, e, XML_LIMIT) else {
            continue;
        };
        let xml = String::from_utf8_lossy(&xml);
        for (tag, after) in start_tags(&xml, "c") {
            if tag.ends_with('/') {
                continue;
            }
            let inner = &after[..after.find("</c>").unwrap_or(after.len())];
            let v = || {
                start_tags(inner, "v")
                    .first()
                    .and_then(|(_, a)| a.find("</").map(|i| a[..i].to_string()))
            };
            let kind = xml_attr(tag, "t").unwrap_or_else(|| "n".to_string());
            let date = match kind.as_str() {
                "n" => {
                    let style = xml_attr(tag, "s")
                        .and_then(|s| s.parse::<usize>().ok())
                        .unwrap_or(0);
                    if styles.get(style).copied().unwrap_or(false) {
                        v().and_then(|x| x.trim().parse::<f64>().ok())
                            .and_then(|x| serial_date(x, date1904))
                    } else {
                        None
                    }
                }
                "d" => v().and_then(|x| date_value(&x)),
                "s" => v()
                    .and_then(|x| x.trim().parse::<usize>().ok())
                    .and_then(|i| shared.get(i))
                    .and_then(|x| date_value(x)),
                "inlineStr" => date_value(&t_text(inner)),
                "str" => v().and_then(|x| date_value(&crate::listing::decode_entities(&x))),
                _ => None,
            };
            if let Some(d) = date {
                date_cells += 1;
                if lo.as_ref().is_none_or(|m| &d < m) {
                    lo = Some(d.clone());
                }
                if hi.as_ref().is_none_or(|m| &d > m) {
                    hi = Some(d);
                }
            }
        }
    }
    Some(XlsxObservation {
        sheets,
        coverage: lo
            .zip(hi)
            .map(|(lo, hi)| format!("{lo}..{hi} (workbook date cells)")),
        date_cells,
    })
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

    /// BD-0009.3 test 5 support: Form 55 keeps its period in `Year` and
    /// `Report Month`; the span is the min and max (year, month) pair, not
    /// the min year with the min month. A bad value in either column voids
    /// it, and a real date column still wins.
    #[test]
    fn csv_year_month_coverage() {
        let csv = b"Railroad,Report Month,Year\nA,12,2021\nB,01,2022\nC,08,2026\nD,11,2025\n";
        assert_eq!(
            observe_csv(csv).coverage.as_deref(),
            Some("2021-12..2026-08 (Year, Report Month)")
        );
        assert_eq!(observe_csv(b"Year,Month\n2021,1\n2021,13\n").coverage, None);
        assert_eq!(observe_csv(b"Year,Month\n2021,1\nn/a,2\n").coverage, None);
        assert_eq!(observe_csv(b"Year,Count\n2021,1\n").coverage, None);
        assert_eq!(
            observe_csv(b"Year,Month,Week\n2021,1,2021-01-08\n")
                .coverage
                .as_deref(),
            Some("2021-01-08..2021-01-08 (Week)")
        );
        let mut split = CsvObserver::default();
        split.feed(&csv[..17]);
        split.feed(&csv[17..]);
        assert_eq!(split.finish(), observe_csv(csv));
    }

    /// Feeding a CSV in two pieces split at every byte offset gives the
    /// same observation as feeding it whole (escaped quotes, embedded
    /// newlines and CRLF straddling the split).
    #[test]
    fn csv_observer_chunking_invariant() {
        let text = b"Week,\"Note, \"\"q\"\"\"\r\n2026-11-06,\"a\nb\"\r\n\n2026-11-13,\"\"\"\"\n2026-11-20,x";
        let whole = observe_csv(text);
        assert_eq!(whole.records, 3);
        assert_eq!(whole.header, ["Week", "Note, \"q\""]);
        assert_eq!(
            whole.coverage.as_deref(),
            Some("2026-11-06..2026-11-20 (Week)")
        );
        for cut in 0..=text.len() {
            let mut o = CsvObserver::default();
            o.feed(&text[..cut]);
            o.feed(&text[cut..]);
            assert_eq!(o.finish(), whole, "split at {cut}");
        }
        let mut bytewise = CsvObserver::default();
        for b in text {
            bytewise.feed(std::slice::from_ref(b));
        }
        assert_eq!(bytewise.finish(), whole);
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

    const STYLES: &[u8] = br#"<styleSheet><numFmts count="2"><numFmt numFmtId="164" formatCode="yyyy\-mm\-dd"/><numFmt numFmtId="165" formatCode="0.00&quot;d&quot;"/></numFmts><cellStyleXfs count="1"><xf numFmtId="14"/></cellStyleXfs><cellXfs count="4"><xf numFmtId="0"/><xf numFmtId="14"/><xf numFmtId="164"/><xf numFmtId="165"/></cellXfs></styleSheet>"#;
    const SHARED: &[u8] = br#"<sst><si><t>Week Ending</t></si><si><t>11/7/2026</t></si><si><r><t>Data as of </t></r><r><t>11/30/2026</t></r></si></sst>"#;
    const SHEET: &[u8] = br#"<worksheet><cols><col min="1" max="1"/></cols><sheetData>
<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>2</v></c></row>
<row r="2"><c r="A2" s="1"><v>46347</v></c><c r="B2" s="0"><v>46400</v></c><c r="C2" s="3"><v>46500</v></c></row>
<row r="3"><c r="A3" t="s"><v>1</v></c><c r="B3" t="inlineStr"><is><t>2026-11-14</t></is></c><c r="C3"/></row>
<row r="4"><c r="A4" s="2"><v>46327.5</v></c><c r="B4" t="d"><v>2026-11-10T00:00:00</v></c></row>
</sheetData></worksheet>"#;

    #[test]
    fn xlsx_date_cells_coverage() {
        let z = zip(&[
            ("xl/workbook.xml", WORKBOOK, true),
            ("xl/styles.xml", STYLES, true),
            ("xl/sharedStrings.xml", SHARED, false),
            ("xl/worksheets/sheet1.xml", SHEET, true),
        ]);
        let o = observe_xlsx(&z).unwrap();
        // A2 (built-in 14), A3 (shared "11/7/2026"), B3 (inline), A4 (custom
        // yyyy-mm-dd), B4 (t="d"). Not dates: B2 (General), C2 (0.00"d"),
        // "Data as of 11/30/2026" (date inside longer text), and style 0 even
        // though cellStyleXfs lists 14 first.
        assert_eq!(o.date_cells, 5);
        assert_eq!(
            o.coverage.as_deref(),
            Some("2026-11-01..2026-11-21 (workbook date cells)")
        );

        // 1904 date system: serial 44885 is 2026-11-21.
        let wb1904 = br#"<workbook><workbookPr date1904="1"/><sheets><sheet name="S" sheetId="1"/></sheets></workbook>"#;
        let sheet = br#"<worksheet><sheetData><row><c r="A1" s="1"><v>44885</v></c></row></sheetData></worksheet>"#;
        let z = zip(&[
            ("xl/workbook.xml", wb1904, false),
            ("xl/styles.xml", STYLES, false),
            ("xl/worksheets/sheet1.xml", sheet, false),
        ]);
        assert_eq!(
            observe_xlsx(&z).unwrap().coverage.as_deref(),
            Some("2026-11-21..2026-11-21 (workbook date cells)")
        );

        // Planted negative: numbers without a date style are not dates.
        let z = zip(&[
            ("xl/workbook.xml", WORKBOOK, false),
            ("xl/worksheets/sheet1.xml", sheet, false),
        ]);
        let o = observe_xlsx(&z).unwrap();
        assert_eq!((o.coverage, o.date_cells), (None, 0));
    }

    #[test]
    fn date_format_codes() {
        assert!(date_format_code("mm/dd/yyyy"));
        assert!(date_format_code("[$-409]d-mmm-yy;@"));
        assert!(!date_format_code("0.00\"d\""));
        assert!(!date_format_code("[h]:mm:ss"));
        assert!(!date_format_code("General"));
        assert!(!date_format_code("0\\d"));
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
