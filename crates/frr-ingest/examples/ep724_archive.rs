//! BD-0033. Offline comparison over the entire November Week-0 acquisition.
//! Run with the archive root and a dedicated private output directory. The
//! dispatcher for registered Cab requests and its refusal codes are separate.
//! No archive state, public claims, approved cuts or source grants are issued.
#[path = "ep724_archive/custody.rs"]
mod custody;

use flate2::{Compression, bufread::GzDecoder, write::GzEncoder};
use frr_core::{Digest, time::CivilDate};
use frr_ingest::{
    ep724::{self, PeriodBasis},
    xwalk::{self, Clock, Frame, Plan, Reason, Receipt, identity},
};
use serde_json::{Value, json};
use std::{
    env,
    fs::File,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::ExitCode,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn calendar(plan: &mut Plan) -> Result<()> {
    // Scheduled Wednesday is a bucket. Never infer a publication clock,
    // re-date a portal observation, or merge the actual Sat/Sun bases.
    let first = CivilDate::new(2017, 3, 29)?;
    for week in 0..504 {
        let filing = first.checked_add_days(week * 7)?;
        for basis in [PeriodBasis::SaturdayFriday, PeriodBasis::SundaySaturday] {
            let period = ep724::period(basis, filing).map_err(|_| "period")?;
            if plan
                .portal_calendar
                .insert(
                    period.days,
                    Clock {
                        filing,
                        explained: true,
                    },
                )
                .is_some()
            {
                return Err("duplicate filing window".into());
            }
        }
    }
    Ok(())
}

fn same_bytes(mut reader: impl Read, bytes: &[u8]) -> Result<()> {
    let mut buf = [0; 65536];
    for chunk in bytes.chunks(buf.len()) {
        let out = &mut buf[..chunk.len()];
        reader.read_exact(out)?;
        if out != chunk {
            return Err("different replay".into());
        }
    }
    if reader.read(&mut buf)? != 0 {
        return Err("trailing content".into());
    }
    Ok(())
}

fn save(path: &Path, bytes: &[u8], verify: bool, gzip: bool) -> Result<()> {
    if !verify {
        let file = File::create_new(path)?;
        if gzip {
            let mut writer = GzEncoder::new(file, Compression::fast());
            writer.write_all(bytes)?;
            writer.finish()?.sync_all()?;
        } else {
            let mut writer = file;
            writer.write_all(bytes)?;
            writer.sync_all()?;
        }
    }
    if !path.symlink_metadata()?.is_file() {
        return Err("expected regular replay object".into());
    }
    let reader = BufReader::new(File::open(path)?);
    if gzip {
        let mut contents = GzDecoder::new(reader);
        same_bytes(&mut contents, bytes)?;
        if !contents.into_inner().fill_buf()?.is_empty() {
            return Err("trailing compressed bytes".into());
        }
    } else {
        same_bytes(reader, bytes)?;
    }
    Ok(())
}

fn census(receipt: &Receipt, expected: u64) -> Result<Value> {
    let report = receipt.report();
    let c = report.overall.counts;
    let observed = receipt.observations().count() as u64;
    if observed != expected
        || c.expected != report.rows.len() as u64
        || c.expected != c.missing + c.noncomparable + c.comparable
        || c.comparable != c.equal + c.divergent
        || c.expected
            != report
                .metrics
                .values()
                .map(|s| s.counts.expected)
                .sum::<u64>()
        || c.expected
            != report
                .series
                .iter()
                .map(|(_, s)| s.counts.expected)
                .sum::<u64>()
    {
        return Err(format!(
            "{} comparison census, observed {observed}, expected {expected}",
            report.source.source()
        )
        .into());
    }
    // An overall Pass can hide a completely absent terminal. Count
    // those series separately from genuinely new mirror-only labels.
    let mut classes = std::collections::BTreeMap::new();
    let mut unmatched_primary = 0_usize;
    for (_, series) in &report.series {
        *classes
            .entry(match series.class {
                xwalk::Class::Pass => "Pass",
                xwalk::Class::Divergent => "Divergent",
                xwalk::Class::InsufficientOverlap => "InsufficientOverlap",
                xwalk::Class::NoLegacySeries => "NoLegacySeries",
            })
            .or_insert(0_usize) += 1;
        unmatched_primary +=
            usize::from(series.eligible_primary > 0 && series.counts.comparable == 0);
    }
    let mut reasons = std::collections::BTreeMap::new();
    let mut partial = 0_u64;
    let mut submitted_csx = 0_u64;
    for row in &report.rows {
        if row.slot.series.reporter == "CSX"
            && row
                .mirror
                .as_ref()
                .is_some_and(|r| r.key.reporter == "CSXT")
        {
            submitted_csx += 1;
        }
        partial += u64::from(row.primary.gap.is_some());
        if let Some(reason) = row.reason {
            *reasons
                .entry(match reason {
                    Reason::Absent => "absent",
                    Reason::Withheld => "withheld",
                    Reason::Revision => "revision",
                    Reason::Definition => "definition",
                    Reason::Unit => "unit",
                    Reason::Period => "period",
                    Reason::Coverage => "coverage",
                    Reason::UnexplainedTime => "unexplained_time",
                    Reason::OutsideBound => "outside_bound",
                })
                .or_insert(0_u64) += 1;
        }
    }
    Ok(
        json!({"overall":report.overall,"receipt":receipt.digest(),"observed":report.observed,
        "observations":observed,"independent":report.independent.len(),
        "chicago_gateway_cells":report.chicago_gateway_cells,"partial":partial,
        "matched_csxt_on_submitted_name":submitted_csx,
        "series":report.series.len(),"series_classes":classes,
        "eligible_series_without_comparable_cells":unmatched_primary,
        "metrics":report.metrics,"reasons":reasons}),
    )
}

fn run(root: &Path, output: &Path, verify: bool) -> Result<()> {
    // Resolve relative paths and shell aliases of the checkout once.
    // Refuse links at the archive root and within its custody tree.
    if !root.symlink_metadata()?.is_dir() {
        return Err("expected an archive directory".into());
    }
    let root = root.canonicalize()?;
    let output = output.canonicalize()?;
    if !output.is_dir() || output.starts_with(&root) {
        return Err("use a separate output directory".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if output.metadata()?.permissions().mode() & 0o077 != 0 {
            return Err("use a private output directory (0700)".into());
        }
    }
    let custody::Archive {
        store,
        mut plan,
        rows,
        evidence,
    } = custody::open(&root)?;
    calendar(&mut plan)?;
    let frame = Frame::freeze(&store, plan).map_err(|e| format!("primary {e:?}"))?;
    let mut report = json!({"manifest_sha256":custody::PREFIX,"licence_evidence":evidence,
        "primary":frame.primary(),"cut":frame.cut(),"frame":frame.id(),"minimum":frame.minimum(),
        "binding":"Week-0 comparison only","admitted":false,"substitution_approved":false,
        "mirrors":{}});
    eprintln!(
        "Frozen {} with {} mirrors",
        frame.id(),
        frame.mirrors().len()
    );
    for (&source, &id) in frame.mirrors() {
        let name = source.source();
        let receipt = xwalk::compare(Some(&frame), &store, source, id)
            .map_err(|e| format!("{name} {e:?}"))?;
        let summary = census(&receipt, rows[&source])?;
        if name == "SRC-US-043" {
            let change = identity::from_dwell_receipt(&frame, &receipt)
                .map_err(|e| format!("{name} identity {e:?}"))?;
            report["identity"] = serde_json::to_value(change)?;
        }
        let bytes = receipt.canonical_bytes().map_err(|_| "receipt")?;
        if Digest::hash(&bytes) != receipt.digest() {
            return Err("receipt changed".into());
        }
        save(
            &output.join(format!("{name}.json.gz")),
            &bytes,
            verify,
            true,
        )?;
        eprintln!(
            "{name} {} {} {}",
            receipt.digest(),
            bytes.len(),
            summary["overall"]
        );
        report["mirrors"][name] = summary;
    }
    let bytes = serde_json::to_vec(&report)?;
    save(&output.join("comparison.json"), &bytes, verify, false)?;
    println!(
        "{}",
        json!({"comparison":Digest::hash(&bytes),"frame":frame.id(),"mirrors":frame.mirrors().len(),"verified_replay":verify})
    );
    Ok(())
}

fn main() -> ExitCode {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    if !(args.len() == 2 || (args.len() == 3 && args[2] == "--verify")) {
        eprintln!("usage: ep724_archive ARCHIVE PRIVATE_DIRECTORY [--verify]");
        return ExitCode::from(4);
    }
    match run(Path::new(&args[0]), Path::new(&args[1]), args.len() == 3) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("EP 724 archive comparison: {error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frr_core::key::{Sha256, SnapshotId};
    use frr_ingest::ep724::Days;

    #[test]
    fn portal_calendar_maps_both_weeks_without_redating() {
        let mut p = Plan::new(SnapshotId(Sha256([1; 32])), Default::default());
        calendar(&mut p).unwrap();
        assert_eq!(p.portal_calendar.len(), 1008);
        for (start, filing) in [
            ((2017, 3, 18), (2017, 3, 29)),
            ((2017, 3, 19), (2017, 3, 29)),
            ((2026, 11, 7), (2026, 11, 18)),
            ((2026, 11, 8), (2026, 11, 18)),
        ] {
            let day = |(y, m, d)| CivilDate::new(y, m, d).unwrap();
            let dates = Days {
                start: day(start),
                end: day(start).checked_add_days(7).unwrap(),
            };
            assert_eq!(
                p.portal_calendar[&dates],
                Clock {
                    filing: day(filing),
                    explained: true
                }
            );
        }
        assert!(calendar(&mut p).is_err());
        println!("504 Wednesday filing buckets with two distinct periods each. Duplicate refused.");
    }

    #[test]
    fn replay_rejects_both_truncation_and_extension() {
        let bytes = vec![9_u8; 65537];
        same_bytes(bytes.as_slice(), &bytes).unwrap();
        assert!(same_bytes(&bytes[..65536], &bytes).is_err());
        assert!(same_bytes(bytes.as_slice(), &bytes[..65536]).is_err());
        let mut bad = bytes.clone();
        bad[65536] = 3;
        assert!(same_bytes(bad.as_slice(), &bytes).is_err());
        println!("All receipt bytes compared, including a changed tail after a full buffer");
    }
}
