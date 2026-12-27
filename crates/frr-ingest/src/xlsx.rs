//! Read the parts of an OOXML workbook (ECMA-376) that a parser needs: the zip
//! container, the sheet list, shared strings and cell values.
//!
//! The reader is small on purpose. It accepts stored and deflated members only
//! (no ZIP64, encryption or multi-disk archive) and checks each member's size
//! and CRC-32. It evaluates no formula (a formula cell reads as its cached
//! value) and applies no number format: a numeric cell keeps its source
//! lexeme, so no float conversion reaches a canonical row. A document type
//! declaration is refused, so no entity is ever expanded.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use frr_core::time::CivilDate;

/// The largest uncompressed member the reader inflates.
pub const MEMBER_LIMIT: u64 = 512 << 20;

const EOCD: [u8; 4] = *b"PK\x05\x06";
const CENTRAL: [u8; 4] = *b"PK\x01\x02";
const LOCAL: [u8; 4] = *b"PK\x03\x04";

/// Why a workbook could not be read. Details name the defect, never source bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XlsxError {
    /// No end-of-directory record, a bad signature or a truncated header.
    NotZip,
    /// ZIP64, multi-disk, encrypted, or a compression method other than stored or deflate.
    Unsupported,
    /// Two members share a name.
    DuplicateMember,
    /// A required part is absent.
    MissingPart(&'static str),
    /// A member inflates to another size or CRC than its directory entry, or past the limit.
    Corrupt,
    /// A part is not UTF-8, or not the XML subset this reader accepts.
    Xml(&'static str),
    /// The workbook has no worksheet of that name.
    NoSheet,
}

impl XlsxError {
    pub const fn detail(self) -> &'static str {
        match self {
            Self::NotZip => "xlsx: not a readable zip container",
            Self::Unsupported => "xlsx: unsupported zip feature",
            Self::DuplicateMember => "xlsx: duplicate zip member",
            Self::MissingPart(part) => part,
            Self::Corrupt => "xlsx: member size or CRC mismatch",
            Self::Xml(what) => what,
            Self::NoSheet => "xlsx: no such worksheet",
        }
    }
}

struct Member {
    name: String,
    method: u16,
    crc: u32,
    compressed: usize,
    size: usize,
    local: usize,
}

fn le16(b: &[u8], at: usize) -> Result<u16, XlsxError> {
    match b.get(at..at.saturating_add(2)) {
        Some(&[x, y]) => Ok(u16::from_le_bytes([x, y])),
        _ => Err(XlsxError::NotZip),
    }
}

fn le32(b: &[u8], at: usize) -> Result<u32, XlsxError> {
    match b.get(at..at.saturating_add(4)) {
        Some(&[w, x, y, z]) => Ok(u32::from_le_bytes([w, x, y, z])),
        _ => Err(XlsxError::NotZip),
    }
}

fn size32(raw: u32) -> Result<usize, XlsxError> {
    if raw == u32::MAX {
        return Err(XlsxError::Unsupported);
    }
    usize::try_from(raw).map_err(|_| XlsxError::Unsupported)
}

fn members(zip: &[u8]) -> Result<Vec<Member>, XlsxError> {
    let last = zip.len().checked_sub(22).ok_or(XlsxError::NotZip)?;
    let lowest = last.saturating_sub(usize::from(u16::MAX));
    // The end record is the last signature whose comment runs exactly to the end.
    let mut eocd = None;
    for i in (lowest..=last).rev() {
        if zip[i..i + 4] == EOCD && usize::from(le16(zip, i + 20)?) == last - i {
            eocd = Some(i);
            break;
        }
    }
    let eocd = eocd.ok_or(XlsxError::NotZip)?;
    let total = le16(zip, eocd + 10)?;
    if le16(zip, eocd + 4)? != 0
        || le16(zip, eocd + 6)? != 0
        || le16(zip, eocd + 8)? != total
        || total == u16::MAX
    {
        return Err(XlsxError::Unsupported);
    }
    let mut at = size32(le32(zip, eocd + 16)?)?;
    let mut names = BTreeSet::new();
    let mut out = Vec::with_capacity(usize::from(total));
    for _ in 0..total {
        if zip.get(at..at.saturating_add(4)) != Some(&CENTRAL[..]) {
            return Err(XlsxError::NotZip);
        }
        if le16(zip, at + 8)? & 1 != 0 {
            return Err(XlsxError::Unsupported);
        }
        let name_len = usize::from(le16(zip, at + 28)?);
        let extra_len = usize::from(le16(zip, at + 30)?);
        let comment_len = usize::from(le16(zip, at + 32)?);
        let name = zip
            .get(at + 46..at + 46 + name_len)
            .ok_or(XlsxError::NotZip)?;
        let name = std::str::from_utf8(name)
            .map_err(|_| XlsxError::Xml("xlsx: member name is not UTF-8"))?
            .to_owned();
        if !names.insert(name.clone()) {
            return Err(XlsxError::DuplicateMember);
        }
        out.push(Member {
            name,
            method: le16(zip, at + 10)?,
            crc: le32(zip, at + 16)?,
            compressed: size32(le32(zip, at + 20)?)?,
            size: size32(le32(zip, at + 24)?)?,
            local: size32(le32(zip, at + 42)?)?,
        });
        at += 46 + name_len + extra_len + comment_len;
    }
    Ok(out)
}

fn inflate(zip: &[u8], m: &Member) -> Result<Vec<u8>, XlsxError> {
    if zip.get(m.local..m.local.saturating_add(4)) != Some(&LOCAL[..]) {
        return Err(XlsxError::NotZip);
    }
    if m.size as u64 > MEMBER_LIMIT {
        return Err(XlsxError::Corrupt);
    }
    let start = m.local
        + 30
        + usize::from(le16(zip, m.local + 26)?)
        + usize::from(le16(zip, m.local + 28)?);
    let end = start.checked_add(m.compressed).ok_or(XlsxError::NotZip)?;
    let data = zip.get(start..end).ok_or(XlsxError::NotZip)?;
    let out = match m.method {
        0 => data.to_vec(),
        8 => {
            let mut out = Vec::with_capacity(m.size);
            flate2::read::DeflateDecoder::new(data)
                .take(m.size as u64 + 1)
                .read_to_end(&mut out)
                .map_err(|_| XlsxError::Corrupt)?;
            out
        }
        _ => return Err(XlsxError::Unsupported),
    };
    let mut crc = flate2::Crc::new();
    crc.update(&out);
    if out.len() != m.size || crc.sum() != m.crc {
        return Err(XlsxError::Corrupt);
    }
    Ok(out)
}

// ------------------------------------------------------------------ XML subset

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tok<'a> {
    Open {
        name: &'a str,
        attrs: &'a str,
        empty: bool,
    },
    Close {
        name: &'a str,
    },
    Text(&'a str),
    CData(&'a str),
}

struct Xml<'a> {
    s: &'a str,
    at: usize,
}

/// The local part of a possibly prefixed name.
fn local(name: &str) -> &str {
    name.rfind(':').map_or(name, |i| &name[i + 1..])
}

/// Index of the `>` that closes the tag starting at `s[0]`, outside quotes.
fn tag_end(s: &str) -> Result<usize, XlsxError> {
    let mut quote = None;
    for (i, b) in s.bytes().enumerate() {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Ok(i),
            None => {}
        }
    }
    Err(XlsxError::Xml("xlsx: unterminated tag"))
}

impl<'a> Xml<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            s: s.strip_prefix('\u{feff}').unwrap_or(s),
            at: 0,
        }
    }

    fn next_tok(&mut self) -> Result<Option<Tok<'a>>, XlsxError> {
        loop {
            let rest = &self.s[self.at..];
            if rest.is_empty() {
                return Ok(None);
            }
            if !rest.starts_with('<') {
                let end = rest.find('<').unwrap_or(rest.len());
                self.at += end;
                return Ok(Some(Tok::Text(&rest[..end])));
            }
            if let Some(body) = rest.strip_prefix("<?") {
                let end = body
                    .find("?>")
                    .ok_or(XlsxError::Xml("xlsx: unterminated declaration"))?;
                self.at += end + 4;
                continue;
            }
            if let Some(body) = rest.strip_prefix("<!--") {
                let end = body
                    .find("-->")
                    .ok_or(XlsxError::Xml("xlsx: unterminated comment"))?;
                self.at += end + 7;
                continue;
            }
            if let Some(body) = rest.strip_prefix("<![CDATA[") {
                let end = body
                    .find("]]>")
                    .ok_or(XlsxError::Xml("xlsx: unterminated CDATA"))?;
                self.at += end + 12;
                return Ok(Some(Tok::CData(&body[..end])));
            }
            if rest.starts_with("<!") {
                return Err(XlsxError::Xml(
                    "xlsx: document type declarations are refused",
                ));
            }
            let end = tag_end(rest)?;
            let inner = &rest[1..end];
            self.at += end + 1;
            if let Some(name) = inner.strip_prefix('/') {
                return Ok(Some(Tok::Close {
                    name: local(name.trim_end()),
                }));
            }
            let (inner, empty) = match inner.strip_suffix('/') {
                Some(inner) => (inner, true),
                None => (inner, false),
            };
            let split = inner
                .find(|c: char| c.is_ascii_whitespace())
                .unwrap_or(inner.len());
            if split == 0 {
                return Err(XlsxError::Xml("xlsx: empty element name"));
            }
            return Ok(Some(Tok::Open {
                name: local(&inner[..split]),
                attrs: &inner[split..],
                empty,
            }));
        }
    }
}

/// The entity-decoded value of the attribute whose local name is `name`.
fn attr(attrs: &str, name: &str) -> Result<Option<String>, XlsxError> {
    let mut rest = attrs;
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            return Ok(None);
        }
        let eq = rest
            .find('=')
            .ok_or(XlsxError::Xml("xlsx: attribute without a value"))?;
        let key = rest[..eq].trim_end();
        let after = rest[eq + 1..].trim_start();
        let quote = match after.as_bytes().first() {
            Some(b'"') => '"',
            Some(b'\'') => '\'',
            _ => return Err(XlsxError::Xml("xlsx: unquoted attribute")),
        };
        let close = after[1..]
            .find(quote)
            .ok_or(XlsxError::Xml("xlsx: unterminated attribute"))?;
        if local(key) == name {
            return decode(&after[1..=close]).map(Some);
        }
        rest = &after[close + 2..];
    }
}

/// Replace the five predefined entities and character references.
fn decode(s: &str) -> Result<String, XlsxError> {
    if !s.contains('&') {
        return Ok(s.to_owned());
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 1..];
        let end = tail
            .find(';')
            .ok_or(XlsxError::Xml("xlsx: unterminated entity"))?;
        let entity = &tail[..end];
        let c = match entity {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let code = if let Some(hex) = entity
                    .strip_prefix("#x")
                    .or_else(|| entity.strip_prefix("#X"))
                {
                    u32::from_str_radix(hex, 16)
                } else if let Some(dec) = entity.strip_prefix('#') {
                    dec.parse::<u32>()
                } else {
                    return Err(XlsxError::Xml("xlsx: unknown entity"));
                };
                code.ok()
                    .and_then(char::from_u32)
                    .ok_or(XlsxError::Xml("xlsx: invalid character reference"))?
            }
        };
        out.push(c);
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Undo the `_xHHHH_` escapes OOXML uses for characters XML cannot carry.
fn unescape(s: String) -> String {
    if !s.contains("_x") {
        return s;
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s.as_str();
    while let Some(i) = rest.find("_x") {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let decoded = tail
            .get(2..6)
            .filter(|hex| hex.bytes().all(|b| b.is_ascii_hexdigit()))
            .filter(|_| tail.as_bytes().get(6) == Some(&b'_'))
            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
            .and_then(char::from_u32);
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &tail[7..];
            }
            None => {
                out.push_str("_x");
                rest = &tail[2..];
            }
        }
    }
    out.push_str(rest);
    out
}

// ------------------------------------------------------------------ workbook

/// A cell value as stored. Numbers keep their source lexeme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Number(String),
    Text(String),
    Bool(bool),
    Error(String),
    /// An ISO 8601 date cell (`t="d"`).
    Date(String),
}

/// One cell element. `value` is `None` for a cell written without a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// 1-based column (A = 1).
    pub column: u32,
    pub value: Option<Value>,
}

/// One row element, its cells in increasing column order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// 1-based row number.
    pub index: u32,
    pub cells: Vec<Cell>,
}

impl Row {
    /// The cell element in `column`, if the row wrote one.
    pub fn get(&self, column: u32) -> Option<&Cell> {
        self.cells
            .binary_search_by_key(&column, |c| c.column)
            .ok()
            .map(|i| &self.cells[i])
    }
}

/// The rows of one worksheet, in increasing row order. Rows the sheet does not write are absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub rows: Vec<Row>,
}

/// An opened workbook: its directory, sheet list and shared strings.
pub struct Workbook<'a> {
    zip: &'a [u8],
    members: Vec<Member>,
    sheets: Vec<(String, Option<String>)>,
    shared: Vec<String>,
    date1904: bool,
}

/// The part a relationship target names, relative to `base`'s directory.
fn resolve(base_dir: &str, target: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let target = match target.strip_prefix('/') {
        Some(absolute) => absolute,
        None => {
            parts.extend(base_dir.split('/').filter(|p| !p.is_empty()));
            target
        }
    };
    for seg in target.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            seg => parts.push(seg),
        }
    }
    parts.join("/")
}

/// `Id -> (Type, part)` for every internal relationship.
fn relationships(
    xml: &str,
    base_dir: &str,
) -> Result<BTreeMap<String, (String, String)>, XlsxError> {
    let mut out = BTreeMap::new();
    let mut x = Xml::new(xml);
    while let Some(tok) = x.next_tok()? {
        if let Tok::Open {
            name: "Relationship",
            attrs,
            ..
        } = tok
        {
            if attr(attrs, "TargetMode")?.as_deref() == Some("External") {
                continue;
            }
            let (Some(id), Some(kind), Some(target)) = (
                attr(attrs, "Id")?,
                attr(attrs, "Type")?,
                attr(attrs, "Target")?,
            ) else {
                return Err(XlsxError::Xml("xlsx: incomplete relationship"));
            };
            out.insert(id, (kind, resolve(base_dir, &target)));
        }
    }
    Ok(out)
}

fn shared_strings(xml: &str) -> Result<Vec<String>, XlsxError> {
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    let mut in_t = false;
    let mut phonetic = 0_u32;
    let mut x = Xml::new(xml);
    while let Some(tok) = x.next_tok()? {
        match tok {
            Tok::Open {
                name: "si", empty, ..
            } => {
                if empty {
                    out.push(String::new());
                } else {
                    current = Some(String::new());
                }
            }
            Tok::Close { name: "si" } => out.push(unescape(
                current
                    .take()
                    .ok_or(XlsxError::Xml("xlsx: unbalanced shared string"))?,
            )),
            Tok::Open {
                name: "rPh",
                empty: false,
                ..
            } => phonetic += 1,
            Tok::Close { name: "rPh" } => phonetic = phonetic.saturating_sub(1),
            Tok::Open {
                name: "t",
                empty: false,
                ..
            } => in_t = true,
            Tok::Close { name: "t" } => in_t = false,
            Tok::Text(text) if in_t && phonetic == 0 => {
                if let Some(c) = current.as_mut() {
                    c.push_str(&decode(text)?);
                }
            }
            Tok::CData(text) if in_t && phonetic == 0 => {
                if let Some(c) = current.as_mut() {
                    c.push_str(text);
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Column number of an A1 reference, which must name `row`.
fn column_of(a1: &str, row: u32) -> Result<u32, XlsxError> {
    let split = a1
        .find(|c: char| !c.is_ascii_uppercase())
        .unwrap_or(a1.len());
    let (letters, digits) = a1.split_at(split);
    if letters.is_empty() || letters.len() > 3 {
        return Err(XlsxError::Xml("xlsx: bad cell reference"));
    }
    if digits.parse::<u32>().ok() != Some(row) {
        return Err(XlsxError::Xml("xlsx: cell reference outside its row"));
    }
    Ok(letters
        .bytes()
        .fold(0, |n, b| n * 26 + u32::from(b - b'A' + 1)))
}

fn cell_value(
    kind: Option<&str>,
    v: Option<String>,
    inline: Option<String>,
    shared: &[String],
) -> Result<Option<Value>, XlsxError> {
    Ok(match kind.unwrap_or("n") {
        "n" => v.filter(|s| !s.is_empty()).map(Value::Number),
        "s" => match v {
            None => None,
            Some(i) => {
                let i: usize = i
                    .trim()
                    .parse()
                    .map_err(|_| XlsxError::Xml("xlsx: bad shared string index"))?;
                let text = shared
                    .get(i)
                    .ok_or(XlsxError::Xml("xlsx: shared string index out of range"))?;
                Some(Value::Text(text.clone()))
            }
        },
        "str" => v.map(|s| Value::Text(unescape(s))),
        "inlineStr" => inline.map(|s| Value::Text(unescape(s))),
        "b" => match v.as_deref() {
            None => None,
            Some("1") => Some(Value::Bool(true)),
            Some("0") => Some(Value::Bool(false)),
            Some(_) => return Err(XlsxError::Xml("xlsx: bad boolean cell")),
        },
        "e" => v.map(Value::Error),
        "d" => v.map(Value::Date),
        _ => return Err(XlsxError::Xml("xlsx: unknown cell type")),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Capture {
    None,
    V,
    T,
}

fn parse_sheet(xml: &str, shared: &[String]) -> Result<Sheet, XlsxError> {
    let mut rows: Vec<Row> = Vec::new();
    let mut in_data = false;
    let mut open_row: Option<Row> = None;
    let mut open_cell: Option<(u32, Option<String>)> = None;
    let mut v: Option<String> = None;
    let mut inline: Option<String> = None;
    let mut capture = Capture::None;
    let mut x = Xml::new(xml);
    while let Some(tok) = x.next_tok()? {
        match tok {
            Tok::Open {
                name: "sheetData",
                empty,
                ..
            } => in_data = !empty,
            Tok::Close { name: "sheetData" } => in_data = false,
            Tok::Open {
                name: "row",
                attrs,
                empty,
            } if in_data => {
                if open_row.is_some() {
                    return Err(XlsxError::Xml("xlsx: nested row"));
                }
                let previous = rows.last().map_or(0, |r| r.index);
                let index = match attr(attrs, "r")? {
                    Some(r) => r
                        .parse::<u32>()
                        .map_err(|_| XlsxError::Xml("xlsx: bad row number"))?,
                    None => previous + 1,
                };
                if index <= previous {
                    return Err(XlsxError::Xml("xlsx: rows out of order"));
                }
                let row = Row {
                    index,
                    cells: Vec::new(),
                };
                if empty {
                    rows.push(row);
                } else {
                    open_row = Some(row);
                }
            }
            Tok::Close { name: "row" } if in_data => rows.push(
                open_row
                    .take()
                    .ok_or(XlsxError::Xml("xlsx: unbalanced row"))?,
            ),
            Tok::Open {
                name: "c",
                attrs,
                empty,
            } if in_data => {
                let row = open_row
                    .as_mut()
                    .ok_or(XlsxError::Xml("xlsx: cell outside a row"))?;
                let previous = row.cells.last().map_or(0, |c| c.column);
                let column = match attr(attrs, "r")? {
                    Some(a1) => column_of(&a1, row.index)?,
                    None => previous + 1,
                };
                if column <= previous {
                    return Err(XlsxError::Xml("xlsx: cells out of order"));
                }
                let kind = attr(attrs, "t")?;
                if empty {
                    row.cells.push(Cell {
                        column,
                        value: cell_value(kind.as_deref(), None, None, shared)?,
                    });
                } else {
                    open_cell = Some((column, kind));
                    v = None;
                    inline = None;
                }
            }
            Tok::Close { name: "c" } if in_data => {
                let (column, kind) = open_cell
                    .take()
                    .ok_or(XlsxError::Xml("xlsx: unbalanced cell"))?;
                let value = cell_value(kind.as_deref(), v.take(), inline.take(), shared)?;
                open_row
                    .as_mut()
                    .ok_or(XlsxError::Xml("xlsx: cell outside a row"))?
                    .cells
                    .push(Cell { column, value });
                capture = Capture::None;
            }
            Tok::Open {
                name: "v",
                empty: false,
                ..
            } if open_cell.is_some() => {
                v = Some(String::new());
                capture = Capture::V;
            }
            Tok::Open {
                name: "is",
                empty: false,
                ..
            } if open_cell.is_some() => inline = Some(String::new()),
            Tok::Open {
                name: "t",
                empty: false,
                ..
            } if inline.is_some() => capture = Capture::T,
            Tok::Close { name: "v" | "t" } => capture = Capture::None,
            Tok::Text(text) if capture != Capture::None => {
                let text = decode(text)?;
                let target = if capture == Capture::V {
                    &mut v
                } else {
                    &mut inline
                };
                if let Some(s) = target.as_mut() {
                    s.push_str(&text);
                }
            }
            Tok::CData(text) if capture != Capture::None => {
                let target = if capture == Capture::V {
                    &mut v
                } else {
                    &mut inline
                };
                if let Some(s) = target.as_mut() {
                    s.push_str(text);
                }
            }
            _ => {}
        }
    }
    if open_row.is_some() || open_cell.is_some() {
        return Err(XlsxError::Xml("xlsx: unterminated sheet data"));
    }
    Ok(Sheet { rows })
}

impl<'a> Workbook<'a> {
    /// Read the directory, the sheet list and the shared strings.
    pub fn open(zip: &'a [u8]) -> Result<Self, XlsxError> {
        let mut book = Self {
            zip,
            members: members(zip)?,
            sheets: Vec::new(),
            shared: Vec::new(),
            date1904: false,
        };
        let workbook = book
            .text("xl/workbook.xml")?
            .ok_or(XlsxError::MissingPart("xlsx: no xl/workbook.xml"))?;
        let rels = book
            .text("xl/_rels/workbook.xml.rels")?
            .ok_or(XlsxError::MissingPart("xlsx: no workbook relationships"))?;
        let rels = relationships(&rels, "xl")?;
        let mut x = Xml::new(&workbook);
        while let Some(tok) = x.next_tok()? {
            match tok {
                Tok::Open {
                    name: "workbookPr",
                    attrs,
                    ..
                } => {
                    book.date1904 =
                        matches!(attr(attrs, "date1904")?.as_deref(), Some("1" | "true"));
                }
                Tok::Open {
                    name: "sheet",
                    attrs,
                    ..
                } => {
                    let (Some(name), Some(id)) = (attr(attrs, "name")?, attr(attrs, "id")?) else {
                        return Err(XlsxError::Xml("xlsx: incomplete sheet entry"));
                    };
                    let part = rels
                        .get(&id)
                        .filter(|(kind, _)| kind.ends_with("/worksheet"))
                        .map(|(_, part)| part.clone());
                    book.sheets.push((name, part));
                }
                _ => {}
            }
        }
        let shared = rels
            .values()
            .find(|(kind, _)| kind.ends_with("/sharedStrings"))
            .map(|(_, part)| part.clone());
        if let Some(part) = shared {
            let xml = book.text(&part)?.ok_or(XlsxError::MissingPart(
                "xlsx: shared strings part is absent",
            ))?;
            book.shared = shared_strings(&xml)?;
        }
        Ok(book)
    }

    fn text(&self, part: &str) -> Result<Option<String>, XlsxError> {
        let Some(member) = self.members.iter().find(|m| m.name == part) else {
            return Ok(None);
        };
        String::from_utf8(inflate(self.zip, member)?)
            .map(Some)
            .map_err(|_| XlsxError::Xml("xlsx: part is not UTF-8"))
    }

    /// Sheet names in workbook order, worksheets and other sheets alike.
    pub fn sheet_names(&self) -> Vec<&str> {
        self.sheets.iter().map(|(name, _)| name.as_str()).collect()
    }

    /// Whether serial dates count from 1904-01-01 rather than the 1900 system.
    pub const fn date1904(&self) -> bool {
        self.date1904
    }

    /// The cells of the worksheet named `name`.
    pub fn sheet(&self, name: &str) -> Result<Sheet, XlsxError> {
        let part = self
            .sheets
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|(_, part)| part.as_deref())
            .ok_or(XlsxError::NoSheet)?;
        let xml = self
            .text(part)?
            .ok_or(XlsxError::MissingPart("xlsx: worksheet part is absent"))?;
        parse_sheet(&xml, &self.shared)
    }
}

/// The civil date of a whole serial day in the workbook's date system. The 1900
/// system counts a fictitious 1900-02-29 as serial 60, so serials through 60
/// are refused rather than silently shifted.
pub fn serial_date(serial: i64, date1904: bool) -> Option<CivilDate> {
    let epoch = if date1904 {
        CivilDate::new(1904, 1, 1)
    } else {
        if serial <= 60 {
            return None;
        }
        CivilDate::new(1899, 12, 30)
    };
    if serial < 0 {
        return None;
    }
    epoch.ok()?.checked_add_days(serial).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_entities_and_references() {
        assert_eq!(decode("a&amp;b&#65;&#x42;&lt;").unwrap(), "a&bAB<");
        assert!(decode("&nbsp;").is_err());
        assert!(decode("&amp").is_err());
    }

    #[test]
    fn ooxml_escapes() {
        assert_eq!(unescape("A_x000D__x000A_B".into()), "A\r\nB");
        assert_eq!(unescape("keep_x12_".into()), "keep_x12_");
    }

    #[test]
    fn a1_columns() {
        assert_eq!(column_of("A7", 7).unwrap(), 1);
        assert_eq!(column_of("AA7", 7).unwrap(), 27);
        assert_eq!(column_of("SG1", 1).unwrap(), 501);
        assert!(column_of("A8", 7).is_err());
    }

    #[test]
    fn serial_dates() {
        assert_eq!(serial_date(42823, false), CivilDate::new(2017, 3, 29).ok());
        assert_eq!(serial_date(46339, false), CivilDate::new(2026, 11, 13).ok());
        assert_eq!(serial_date(60, false), None);
        assert_eq!(serial_date(0, true), CivilDate::new(1904, 1, 1).ok());
    }

    #[test]
    fn doctype_refused() {
        let mut x = Xml::new("<!DOCTYPE x [<!ENTITY a \"b\">]><x/>");
        assert!(x.next_tok().is_err());
    }

    #[test]
    fn attributes_by_local_name() {
        let attrs = r#" name="Rail &amp; Service" sheetId="1" r:id='rId1'"#;
        assert_eq!(
            attr(attrs, "name").unwrap().as_deref(),
            Some("Rail & Service")
        );
        assert_eq!(attr(attrs, "id").unwrap().as_deref(), Some("rId1"));
        assert_eq!(attr(attrs, "missing").unwrap(), None);
    }
}
