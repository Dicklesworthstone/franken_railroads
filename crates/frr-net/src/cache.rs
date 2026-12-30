//! The projection cache (BD-0036 tests 10 and 11; plan §12.3, §12.5).
//!
//! This slice caches whole projections in memory. The key is a digest of
//! every input the projector reads:
//! - the request, ledger version and whether the read resolves named sites;
//! - for both carriers, identity, source arcs, measured footprints and census;
//! - each source arc's geodesic length;
//! - both releases and the admitted inputs;
//! - the evidence cut, the carrier taint and the staleness report.
//!
//! A hit also rechecks the selected claims' full taint and projected root.
//! A `ValidAt` projection is never stored: it reads the caller's
//! evidence reader, which has no digest. The plan's shard-level cache, with
//! registered invalidation of neighbouring shards, aggregates and priors, is
//! not built.
//!
//! Current access is rechecked on every retrieval, warm hits included, before
//! any input or cached result is read (§12.5). A cached projection never
//! stands in for authorization.

use std::collections::BTreeMap;

use frr_core::{ContentHash, lane::PrivateScope, time::CivilDate};
use frr_net_schema::{
    Graph, Ledger, NetSelection, ProjectionReceipt, ProjectionRequest, ReleaseId,
};

use crate::{
    carrier::{Carrier, SourceArc},
    coverage::ReleasePin,
    facility::RecordProjection,
    parity::NarnProjector,
    project::{CarrierProjector, ProjectFault},
};

const KEY_TAG: &[u8] = b"frr.net.projection_cache_key.v3\0";

/// The service's current authorization of a request.
pub trait Access {
    /// Whether the authenticated principal may read `req` now.
    fn authorize(&self, req: &ProjectionRequest) -> Result<(), Denied>;
}

/// Access refused at retrieval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Denied(pub &'static str);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CacheFault {
    Denied(Denied),
    Project(ProjectFault),
}

/// A projection as served, and whether it came from the cache.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Served {
    pub graph: Graph,
    pub receipt: ProjectionReceipt,
    pub warm: bool,
}

/// The admitted record preserves its facility bindings on hits and misses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServedRecord {
    pub record: RecordProjection,
    pub warm: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ProjectionCache {
    entries: BTreeMap<ContentHash, RecordProjection>,
}

impl ProjectionCache {
    /// Recheck the principal, information cut and both release admissions
    /// before any cache lookup, with the same scope as a cold record.
    pub fn record(
        &mut self,
        projector: &NarnProjector<'_>,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<ServedRecord, ProjectFault> {
        projector.authorize_record(req)?;
        let p = &projector.carrier;
        let key = input_key(p, ledger, req, true);
        if let Some(record) = self.current(key, p, ledger, req)? {
            return Ok(ServedRecord { record, warm: true });
        }
        self.rebuild(key, p, ledger, req, Some(&projector.pin))
    }

    /// Authorize, then serve the cached projection for these exact inputs or
    /// project and cache it.
    pub fn project(
        &mut self,
        projector: &CarrierProjector<'_>,
        ledger: &Ledger,
        req: &ProjectionRequest,
        access: &dyn Access,
    ) -> Result<Served, CacheFault> {
        let skip_warm = cfg!(feature = "mut-net-warm-skips-access");
        if !skip_warm {
            access.authorize(req).map_err(CacheFault::Denied)?;
        }
        let key = input_key(projector, ledger, req, false);
        if let Some(record) = self
            .current(key, projector, ledger, req)
            .map_err(CacheFault::Project)?
        {
            if skip_warm {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-net-warm-skips-access (warm hit served without the access recheck)"
                );
            }
            return Ok(Served {
                graph: record.graph,
                receipt: record.receipt,
                warm: true,
            });
        }
        if skip_warm {
            access.authorize(req).map_err(CacheFault::Denied)?;
        }
        let served = self
            .rebuild(key, projector, ledger, req, None)
            .map_err(CacheFault::Project)?;
        Ok(Served {
            graph: served.record.graph,
            receipt: served.record.receipt,
            warm: served.warm,
        })
    }

    fn current(
        &self,
        key: ContentHash,
        p: &CarrierProjector<'_>,
        ledger: &Ledger,
        req: &ProjectionRequest,
    ) -> Result<Option<RecordProjection>, ProjectFault> {
        if let Some(record) = self.entries.get(&key)
            && p.current_record(ledger, req, record)?
        {
            return Ok(Some(record.clone()));
        }
        Ok(None)
    }

    fn rebuild(
        &mut self,
        key: ContentHash,
        p: &CarrierProjector<'_>,
        ledger: &Ledger,
        req: &ProjectionRequest,
        pin: Option<&ReleasePin<'_>>,
    ) -> Result<ServedRecord, ProjectFault> {
        let record = p.record(ledger, req, pin)?;
        // A dated projection also reads the caller's evidence reader, which
        // has no digest to key on, so it is served cold and never stored.
        if !matches!(req.selection, NetSelection::ValidAt { .. }) {
            self.entries.insert(key, record.clone());
        }
        Ok(ServedRecord {
            record,
            warm: false,
        })
    }
}

fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    out.extend_from_slice(bytes);
}

fn put_date(out: &mut Vec<u8>, date: CivilDate) {
    out.extend_from_slice(&date.year().to_be_bytes());
    out.extend_from_slice(&[date.month(), date.day()]);
}

fn put_release(out: &mut Vec<u8>, release: &ReleaseId) {
    put(out, release.source.as_str().as_bytes());
    out.extend_from_slice(&release.snapshot.0.0);
    match release.published {
        Some(date) => {
            out.push(1);
            put_date(out, date);
        }
        None => out.push(0),
    }
    match release.data_edit {
        Some(edit) => {
            out.push(1);
            out.extend_from_slice(&edit.get().to_be_bytes());
        }
        None => out.push(0),
    }
}

fn put_carrier(out: &mut Vec<u8>, carrier: &Carrier, arcs: &[SourceArc]) {
    out.extend_from_slice(carrier.root().as_bytes());
    // The identity root binds the immutable birth keys and shapes. The
    // projection selects and measures today's source intervals, which may
    // change without minting another identity. Bind those inputs separately.
    out.extend_from_slice(&(carrier.links.len() as u64).to_be_bytes());
    for link in &carrier.links {
        out.extend_from_slice(&link.id.to_bytes());
        out.extend_from_slice(&(link.arcs.len() as u64).to_be_bytes());
        for (arc, forward) in &link.arcs {
            out.extend_from_slice(&arc.to_be_bytes());
            out.push(u8::from(*forward));
        }
        out.extend_from_slice(&(link.measures.len() as u64).to_be_bytes());
        for span in &link.measures {
            out.extend_from_slice(&span.from.get().to_be_bytes());
            out.extend_from_slice(&span.to.get().to_be_bytes());
        }
    }
    let counts = &carrier.census;
    for bin in [
        &counts.closed_components,
        &counts.self_loops,
        &counts.parallel_pairs,
    ] {
        out.extend_from_slice(&(bin.len() as u64).to_be_bytes());
        for ((country, class), count) in bin {
            put(out, country.as_bytes());
            put(out, class.as_bytes());
            out.extend_from_slice(&count.to_be_bytes());
        }
    }
    out.extend_from_slice(&(arcs.len() as u64).to_be_bytes());
    for arc in arcs {
        for n in [arc.key, arc.from, arc.to] {
            out.extend_from_slice(&n.to_be_bytes());
        }
        out.extend_from_slice(&arc.length.get().to_be_bytes());
        put(out, arc.country.as_bytes());
        match &arc.net {
            Some(net) => {
                out.push(1);
                put(out, net.as_bytes());
            }
            None => out.push(0),
        }
    }
}

fn input_key(
    p: &CarrierProjector<'_>,
    ledger: &Ledger,
    req: &ProjectionRequest,
    sites: bool,
) -> ContentHash {
    let mut out = KEY_TAG.to_vec();
    out.push(u8::from(sites));
    put(&mut out, &req.canonical_bytes());
    let version = ledger.version();
    out.extend_from_slice(&version.seq.to_be_bytes());
    out.extend_from_slice(version.root.as_bytes());
    put_carrier(&mut out, p.carrier, p.arcs);
    put_carrier(&mut out, p.macro_carrier, p.macro_arcs);
    out.extend_from_slice(&(p.geodesic.len() as u64).to_be_bytes());
    for (key, mm) in p.geodesic {
        out.extend_from_slice(&key.to_be_bytes());
        out.extend_from_slice(&mm.get().to_be_bytes());
    }
    put_release(&mut out, p.lines);
    put_release(&mut out, p.nodes);
    out.extend_from_slice(p.admitted.digest().0.as_bytes());
    // The manifest digest binds IDs. A cold projection also checks the
    // resolved custody snapshots and copies the resolved coherence reference.
    out.extend_from_slice(p.admitted.coherence.0.as_bytes());
    for member in p.admitted.members.values() {
        match member.snapshot {
            Some(id) => {
                out.push(1);
                out.extend_from_slice(&id.0.0);
            }
            None => out.push(0),
        }
    }
    out.extend_from_slice(&p.cut.to_bytes());
    let taint = &p.carrier_taint;
    out.extend_from_slice(&(taint.attribution().len() as u64).to_be_bytes());
    for id in taint.attribution() {
        out.extend_from_slice(id.digest().as_bytes());
    }
    out.push(u8::from(taint.share_alike()));
    out.extend_from_slice(&(taint.private().len() as u64).to_be_bytes());
    for scope in taint.private() {
        match scope {
            PrivateScope::Partner(partner) => {
                out.push(0);
                out.extend_from_slice(&partner.get().to_be_bytes());
            }
            PrivateScope::Internal(source) => {
                out.push(1);
                put(&mut out, source.as_str().as_bytes());
            }
        }
    }
    put_date(&mut out, p.staleness.oldest_input);
    out.extend_from_slice(&(p.staleness.stale_sources.len() as u64).to_be_bytes());
    for (source, days) in &p.staleness.stale_sources {
        put(&mut out, source.as_str().as_bytes());
        out.extend_from_slice(&days.to_be_bytes());
    }
    ContentHash::hash(&out)
}
