//! Resolve each parser on the same committed, scoped read as its bytes.
//! Registration resolves metadata alone. No mirror is parsed at freeze time.
use super::{Clock, Days, Edition, Fault, Mirror, Plan, Readings, Stamp, rows};
use crate::{
    CanonicalTable, CommittedSnapshots, Parser, ParserRegistration, SnapshotId, agtransport, csv,
    ep724::{Ep724LegacyParser, Revision},
    portal::{self, Ep724PortalParser, Layout},
};
use frr_core::Digest;
use frr_src::custody::UpstreamMeta;
use std::collections::BTreeMap;

fn verify_role(
    store: &CommittedSnapshots,
    mirror: Mirror,
    id: SnapshotId,
) -> Result<Digest, Fault> {
    let m = store.snapshot(id).ok_or(Fault::Frame)?.manifest();
    if m.source.as_str() != mirror.source() {
        return Err(Fault::Source);
    }
    if mirror.source() == portal::SOURCE {
        if m.schema != Layout::Railroad.schema() || portal::processed(&m.upstream).is_none() {
            return Err(Fault::Source);
        }
        Ok(Ep724PortalParser(Layout::Railroad).version().0)
    } else {
        let d = agtransport::dataset(mirror.source()).ok_or(Fault::Source)?;
        if m.schema != d.schema() || !matches!(m.upstream, UpstreamMeta::SocrataRowsUpdatedAt(_)) {
            return Err(Fault::Source);
        }
        Ok(agtransport::MirrorParser(d).version().0)
    }
}

pub(super) fn registrations(
    store: &CommittedSnapshots,
    plan: &Plan,
) -> Result<BTreeMap<Mirror, Digest>, Fault> {
    plan.mirrors
        .iter()
        .map(|(&m, &s)| Ok((m, verify_role(store, m, s)?)))
        .collect()
}

fn parse<P: Parser>(
    store: &CommittedSnapshots,
    snapshot: SnapshotId,
    parser: P,
) -> Result<(Stamp, CanonicalTable<P::Row>), Fault> {
    store
        .read(snapshot, |sealed, blobs| {
            let registered = ParserRegistration {
                source: parser.source(),
                parser: parser.version(),
                schema: sealed.manifest().schema.clone(),
            };
            let table = parser.parse(sealed, blobs)?;
            registered.verify_output(&parser, &table)?;
            Ok((
                Stamp {
                    snapshot,
                    parser: registered.parser.0,
                    table: table.digest.0,
                },
                table,
            ))
        })
        .map_err(|_| Fault::Interpretation)
}

pub(super) fn primary(store: &CommittedSnapshots, plan: &Plan) -> Result<Edition, Fault> {
    let (stamp, table) = parse(store, plan.primary, Ep724LegacyParser)?;
    let mut readings = Readings::new();
    for row in table.rows {
        let clock = match (row.key.revision, plan.carrier_filing) {
            (Revision::Consolidated { filed, .. }, None) => Clock {
                filing: filed,
                explained: true,
            },
            (Revision::Carrier { .. }, Some(filing)) => filing,
            _ => return Err(Fault::Frame),
        };
        let (slot, cell) = rows::filing(row, clock);
        if readings.insert(slot, cell).is_some() {
            return Err(Fault::Ambiguous);
        }
    }
    Ok(Edition { stamp, readings })
}

// The portal parser retains the reporting mark and unit. Re-read the
// submitted name and scale from the same immutable rows. A matching
// figure, a prefix or a change of reporting perimeter is never an alias.
struct PortalFields {
    code: String,
    scale: String,
    submitted_csx: bool,
}

fn fields(store: &CommittedSnapshots, snapshot: SnapshotId) -> Result<Vec<PortalFields>, Fault> {
    let bytes = store
        .read(snapshot, |sealed, blobs| {
            let [id] = sealed.manifest().raw.as_slice() else {
                return Err(crate::refusal(None, "expected one portal CSV"));
            };
            blobs
                .read(id)
                .ok_or_else(|| crate::refusal(None, "missing portal CSV"))
        })
        .map_err(|_| Fault::Interpretation)?;
    let mut records = csv::iter(std::str::from_utf8(&bytes).map_err(|_| Fault::Interpretation)?);
    let header = records
        .next()
        .and_then(Result::ok)
        .ok_or(Fault::Interpretation)?;
    let index = |name: &str| {
        header
            .iter()
            .position(|s| s == name)
            .ok_or(Fault::Interpretation)
    };
    let code = index("measure_name_analytics")?;
    let scale = index("measure_scale")?;
    let name = index("railroad_name")?;
    let submitted = index("railroad_name_submitted")?;
    records
        .map(|row| {
            let row = row.map_err(|_| Fault::Interpretation)?;
            let get = |i: usize| row.get(i).ok_or(Fault::Interpretation);
            Ok(PortalFields {
                code: get(code)?.clone(),
                scale: get(scale)?.clone(),
                submitted_csx: get(name)? == "CSX TRANSPORTATION" && get(submitted)? == "CSX",
            })
        })
        .collect()
}

pub(super) fn mirror(
    store: &CommittedSnapshots,
    source: Mirror,
    id: SnapshotId,
    calendar: &BTreeMap<Days, Clock>,
) -> Result<Edition, Fault> {
    let version = verify_role(store, source, id)?;
    let mut readings = Readings::new();
    let mut add = |(slot, cell)| {
        if readings.insert(slot, cell).is_some() {
            Err(Fault::Ambiguous)
        } else {
            Ok(())
        }
    };
    let stamp = if source.source() == portal::SOURCE {
        let (stamp, table) = parse(store, id, Ep724PortalParser(Layout::Railroad))?;
        let fields = fields(store, id)?;
        if fields.len() != table.rows.len() {
            return Err(Fault::Interpretation);
        }
        for (row, fields) in table.rows.into_iter().zip(fields) {
            let clock = calendar.get(&row.key.period.days).ok_or(Fault::Frame)?;
            let (mut slot, reading) = rows::published(row, *clock, &fields.scale, &fields.code);
            // Compare by the filed reporter here, without rewriting the
            // portal mark or dropping the original CSXT coverage interval.
            if reading.key.reporter == "CSXT" && fields.submitted_csx {
                slot.series.reporter = "CSX".into();
            }
            add((slot, reading))?;
        }
        stamp
    } else {
        let parser =
            agtransport::MirrorParser(agtransport::dataset(source.source()).ok_or(Fault::Source)?);
        let (stamp, table) = parse(store, id, parser)?;
        for row in table.rows {
            let Revision::Mirror { submitted } = row.key.revision else {
                return Err(Fault::Source);
            };
            add(rows::filing(
                row,
                Clock {
                    filing: submitted,
                    explained: true,
                },
            ))?;
        }
        stamp
    };
    if stamp.parser != version {
        return Err(Fault::Interpretation);
    }
    Ok(Edition { stamp, readings })
}
