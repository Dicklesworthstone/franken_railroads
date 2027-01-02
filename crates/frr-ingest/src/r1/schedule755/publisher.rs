//! SRC-US-094 remains test-only. The four printed pages are transcribed
//! as left line | freight | passenger | right line, preserving empty fields.
use super::*;

#[cfg(test)]
const RAW: &[u8] =
    include_bytes!("../../../../../fixtures/ingest/SRC-US-094/1.0/quarantine/755.txt");
#[cfg(test)]
const PIN: &str = include_str!("../../../../../fixtures/ingest/SRC-US-094/1.0/schedule755.json");
#[cfg(test)]
const GOLD: &str = include_str!("../../../../../fixtures/ingest/SRC-US-094/1.0/schedule755.digest");

const INSTRUCTIONS: &str = "BNSF 2025 pp.75-76";

#[cfg(feature = "fixture-adapter")]
pub(crate) fn adapter() -> operating::Publisher<Cell> {
    operating::Publisher {
        instructions: INSTRUCTIONS,
        version: operating::version(&[
            include_bytes!("../schedule755.rs"),
            include_bytes!("publisher.rs"),
        ]),
        read,
    }
}

#[cfg(test)]
impl R1Schedule755Interpreter {
    fn publisher(&self, raw: &[u8]) -> Result<CanonicalTable<Cell>, ParseRefusal> {
        read(raw, operating::quarantined(raw, PIN, INSTRUCTIONS)?)
    }
}

fn read(raw: &[u8], stamp: Stamp) -> Result<CanonicalTable<Cell>, ParseRefusal> {
    let bad = || refusal(None, "755: publisher table layout");
    let mut rows = std::str::from_utf8(raw).map_err(|_| bad())?.lines();
    if rows.next() != Some("BNSF 2025 / 755 / 77-80") {
        return Err(bad());
    }
    let mut cells = Vec::with_capacity(252);
    for line in lines() {
        let mut row = rows.next().ok_or_else(bad)?.split('|');
        let label = line.to_string();
        if row.next() != Some(label.as_str()) {
            return Err(bad());
        }
        for col in ['b', 'c'] {
            let amount = operating::printed(line, row.next().ok_or_else(bad)?, "XXXXXX")?;
            cells.push(cell(&stamp, line, col, amount)?);
        }
        if row.next() != Some(label.as_str()) || row.next().is_some() {
            return Err(bad());
        }
    }
    if rows.next().is_some() {
        return Err(bad());
    }
    Ok(CanonicalTable::new(cells))
}

#[test]
fn bnsf755_line104() {
    let table = R1Schedule755Interpreter.publisher(RAW).unwrap();
    assert_eq!(table.digest.0.to_string(), GOLD.trim());
    let totals = filed(&table).unwrap();
    let total = totals.line104_million_gtm;
    assert_eq!(
        total.exact,
        Rational::new(1_119_892_875, 1000).unwrap(),
        "p.80 line 104(b) in millions of gross ton-miles"
    );
    assert_eq!((total.rounded, total.scale), (1_119_892_875, 1000));
    assert_eq!(
        totals.thousand_gtm,
        ByType {
            locomotive: Some(Rational::from_integer(93_923_919)),
            trailing: Some(Rational::from_integer(1_015_901_482)),
            passenger: None,
            nonrevenue: Some(Rational::from_integer(10_067_474)),
        }
    );
    assert_eq!(totals.filed_minus_populated_million_gtm, Rational::ZERO);
    let mut changed = RAW.to_vec();
    let i = RAW.windows(5).position(|s| s == b"1,119").unwrap();
    changed[i + 4] = b'8';
    assert!(R1Schedule755Interpreter.publisher(&changed).is_err());
    eprintln!(
        "quarantined pp.77-80, 252 cells, p.80 104(b) {total:?}, changed byte refused, root {}",
        table.digest.0
    );
}
