//! Only the quarantined, fixed-column BNSF 2025 excerpt. Printed p.73
//! holds both instructions and the table (p.75 starts the 755 instructions).
use super::*;
#[cfg(test)]
const RAW: &[u8] =
    include_bytes!("../../../../../fixtures/ingest/SRC-US-094/1.0/quarantine/720.txt");
#[cfg(test)]
const PIN: &str = include_str!("../../../../../fixtures/ingest/SRC-US-094/1.0/schedule720.json");
#[cfg(test)]
const GOLD: &str = include_str!("../../../../../fixtures/ingest/SRC-US-094/1.0/schedule720.digest");

const INSTRUCTIONS: &str = "BNSF 2025 p.73";

#[cfg(feature = "fixture-adapter")]
pub(crate) fn adapter() -> operating::Publisher<Cell> {
    operating::Publisher {
        instructions: INSTRUCTIONS,
        version: operating::version(&[
            include_bytes!("../schedule720.rs"),
            include_bytes!("publisher.rs"),
        ]),
        read,
    }
}

#[cfg(test)]
impl R1Schedule720Interpreter {
    fn publisher(&self, raw: &[u8]) -> Result<CanonicalTable<Cell>, ParseRefusal> {
        read(raw, operating::quarantined(raw, PIN, INSTRUCTIONS)?)
    }
}

fn read(raw: &[u8], stamp: Stamp) -> Result<CanonicalTable<Cell>, ParseRefusal> {
    let bad = || refusal(None, "720: publisher table layout");
    let mut lines = std::str::from_utf8(raw).map_err(|_| bad())?.lines();
    if lines.next() != Some("BNSF 2025 / 720 / 73") {
        return Err(bad());
    }
    let mut cells = Vec::new();
    for (n, label) in LABELS.iter().enumerate() {
        let row = lines.next().ok_or_else(bad)?;
        let line = n as u16 + 1;
        if !row.is_ascii()
            || row.len() != 238
            || row[..38].trim() != line.to_string()
            || row[232..].trim() != line.to_string()
            || row[38..90].trim() != *label
        {
            return Err(bad());
        }
        for (column, range) in [
            ('b', 90..120),
            ('c', 120..165),
            ('d', 165..202),
            ('e', 202..232),
        ] {
            cells.push(cell(
                &stamp,
                line,
                column,
                operating::printed(line, row[range].trim(), "N/A")?,
            )?);
        }
    }
    if lines.next().is_some() {
        return Err(bad());
    }
    Ok(CanonicalTable::new(cells))
}

#[test]
fn bnsf720_ad_products() {
    let data = R1Schedule720Interpreter.publisher(RAW).unwrap();
    assert_eq!(data.digest.0.to_string(), GOLD.trim());
    let ad = ad_products(&data).unwrap();
    assert_eq!(ad.exact, Rational::new(111_987_446, 100).unwrap());
    assert_eq!((ad.rounded, ad.scale), (111_987_446, 100));
    assert_ne!(ad.rounded, 40_449 * 3_622);
    let mut tamper = RAW.to_vec();
    let offset = RAW.windows(5).position(|s| s == b"54.26").unwrap();
    tamper[offset + 4] = b'7';
    assert!(R1Schedule720Interpreter.publisher(&tamper).is_err());
    assert!(operating::printed(1, "18,84", "N/A").is_err());
    eprintln!(
        "quarantined p73 720 A-D {:?} on 32 cells with changed-byte refusal, root {}",
        ad, data.digest.0
    );
}
