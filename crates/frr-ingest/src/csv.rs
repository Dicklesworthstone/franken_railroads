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
    let out = iter(text).collect::<Result<Vec<_>, _>>()?;
    if out.is_empty() {
        return Err(CsvError {
            record: 1,
            detail: "csv: no header record",
        });
    }
    Ok(out)
}

/// The records of `text` one at a time, under the rules of [`records`]. The
/// first malformed record ends the iteration with its error; an empty text
/// yields nothing.
pub fn iter(text: &str) -> Records<'_> {
    Records {
        chars: text
            .strip_prefix('\u{feff}')
            .unwrap_or(text)
            .chars()
            .peekable(),
        read: 0,
        width: None,
        failed: false,
    }
}

/// See [`iter`].
pub struct Records<'t> {
    chars: std::iter::Peekable<std::str::Chars<'t>>,
    /// Records yielded so far.
    read: usize,
    width: Option<usize>,
    failed: bool,
}

impl Records<'_> {
    fn fail(&self, detail: &'static str) -> CsvError {
        CsvError {
            record: u64::try_from(self.read + 1).unwrap_or(u64::MAX),
            detail,
        }
    }

    /// The next record's fields, or `None` at the end of the text.
    fn record(&mut self) -> Option<Result<Vec<String>, CsvError>> {
        let mut record: Vec<String> = Vec::new();
        let mut field = String::new();
        let mut quoted = false;
        let mut after_quote = false;
        while let Some(c) = self.chars.next() {
            if quoted {
                if c == '"' {
                    if self.chars.peek() == Some(&'"') {
                        self.chars.next();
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
                    if c == '\r' && self.chars.peek() == Some(&'\n') {
                        self.chars.next();
                    }
                    record.push(field);
                    return Some(Ok(record));
                }
                '"' if field.is_empty() && !after_quote => quoted = true,
                '"' => return Some(Err(self.fail("csv: quote inside an unquoted field"))),
                _ if after_quote => return Some(Err(self.fail("csv: text after a closing quote"))),
                _ => field.push(c),
            }
        }
        if quoted {
            return Some(Err(self.fail("csv: unterminated quoted field")));
        }
        if !field.is_empty() || !record.is_empty() || after_quote {
            record.push(field);
            return Some(Ok(record));
        }
        None
    }
}

impl Iterator for Records<'_> {
    type Item = Result<Vec<String>, CsvError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.failed {
            return None;
        }
        let next = self.record()?.and_then(|record| match self.width {
            None => {
                self.width = Some(record.len());
                Ok(record)
            }
            Some(w) if w == record.len() => Ok(record),
            Some(_) => Err(self.fail("csv: a record's width differs from the header's")),
        });
        match next {
            Ok(_) => self.read += 1,
            Err(_) => self.failed = true,
        }
        Some(next)
    }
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

    #[test]
    fn records_one_at_a_time() {
        let mut it = iter("a,b\n1,2\n3\n4,5\n");
        assert_eq!(it.next(), Some(Ok(vec!["a".to_owned(), "b".to_owned()])));
        assert_eq!(it.next(), Some(Ok(vec!["1".to_owned(), "2".to_owned()])));
        assert_eq!(it.next().unwrap().unwrap_err().record, 3);
        assert_eq!(it.next(), None);
        assert_eq!(iter("").next(), None);
    }
}
