//! Read RFC 4180 comma-separated text as exported by Socrata: quoted fields
//! may hold commas, line breaks and doubled quotes. A quote inside an unquoted
//! field, an unterminated quote and a ragged record are refused, never repaired.

/// Why a CSV text could not be read, and the 1-based record where it failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CsvError {
    pub record: u64,
    pub detail: &'static str,
}

/// The records of `text`, the header first. A leading byte order mark and a
/// final line break are dropped; every record must have the header's width.
pub fn records(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut after_quote = false;
    let mut chars = text.chars().peekable();
    let fail = |n: usize, detail| CsvError {
        record: u64::try_from(n + 1).unwrap_or(u64::MAX),
        detail,
    };
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                    after_quote = true;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        match c {
            ',' => {
                record.push(std::mem::take(&mut field));
                after_quote = false;
            }
            '\r' | '\n' => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                record.push(std::mem::take(&mut field));
                out.push(std::mem::take(&mut record));
                after_quote = false;
            }
            '"' if field.is_empty() && !after_quote => quoted = true,
            '"' => return Err(fail(out.len(), "csv: quote inside an unquoted field")),
            _ if after_quote => return Err(fail(out.len(), "csv: text after a closing quote")),
            _ => field.push(c),
        }
    }
    if quoted {
        return Err(fail(out.len(), "csv: unterminated quoted field"));
    }
    if !field.is_empty() || !record.is_empty() || after_quote {
        record.push(field);
        out.push(record);
    }
    let width = out.first().map_or(0, Vec::len);
    if width == 0 {
        return Err(fail(0, "csv: no header record"));
    }
    if let Some(n) = out.iter().position(|r| r.len() != width) {
        return Err(fail(n, "csv: a record's width differs from the header's"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_fields_and_line_endings() {
        let r = records("\u{feff}a,b\r\n\"x, y\",\"say \"\"hi\"\"\"\n,\"two\nlines\"\n").unwrap();
        assert_eq!(
            r,
            [
                vec!["a", "b"],
                vec!["x, y", "say \"hi\""],
                vec!["", "two\nlines"]
            ]
        );
    }

    #[test]
    fn malformed_text_refused() {
        assert_eq!(records("a,b\nx\"y,z\n").unwrap_err().record, 2);
        assert!(records("a,b\n\"x,y\n").is_err());
        assert!(records("a,b\n\"x\"y,z\n").is_err());
        assert!(records("a,b\nx\n").is_err());
        assert!(records("").is_err());
    }
}
