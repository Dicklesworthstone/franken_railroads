//! The coverage rows mirror §11.4 for BD-0032. A covered id alone never
//! creates a parser. Each adapter must register its own version explicitly.
use std::collections::BTreeMap;

use crate::{
    BlobStore, CanonicalTable, CommittedSnapshots, Interpretation, ParseRefusal, Parser,
    ParserVersion, SchemaVersion, Snapshot, SnapshotId, SrcId, TableDigest, refusal,
};

/// Building bead of each covered parser family, independent of adapter features.
pub fn coverage(source: &SrcId) -> Option<&'static str> {
    Some(match source.as_str() {
        "SRC-NA-001" | "SRC-NA-002" | "SRC-NA-003" => "BD-0032.2",
        "SRC-US-041" => "BD-0032.3.1",
        "SRC-US-042" => "BD-0032.3.2",
        "SRC-US-043" | "SRC-US-044" | "SRC-US-045" | "SRC-US-046" | "SRC-US-047" | "SRC-US-048"
        | "SRC-US-049" | "SRC-US-050" | "SRC-US-051" => "BD-0032.3.3",
        "SRC-US-028" | "SRC-US-032" | "SRC-US-094" => "BD-0032.4",
        "SRC-US-021" | "SRC-US-022" | "SRC-US-023" | "SRC-US-024" => "BD-0032.5.1",
        "SRC-US-001" | "SRC-US-002" | "SRC-US-003" => "BD-0032.5.2",
        "SRC-US-014" | "SRC-US-016" | "SRC-US-090" | "SRC-US-093" => "BD-0032.5.3",
        "SRC-MX-001" => "BD-0032.6",
        "SRC-US-052" | "SRC-US-061" | "SRC-US-066" => "BD-0032.7",
        "SRC-US-019" => "BD-0032.8",
        "SRC-CA-004" => "BDX-0124",
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ParserRegistration {
    pub source: SrcId,
    pub schema: SchemaVersion,
    pub parser: ParserVersion,
}

impl ParserRegistration {
    /// Check the result before it escapes the scoped read. Parser::parse
    /// takes &self, but a parser can still change its identity during a run.
    pub(crate) fn verify_output<P: Parser>(
        &self,
        parser: &P,
        table: &CanonicalTable<P::Row>,
    ) -> Result<(), ParseRefusal> {
        if parser.source() != self.source || parser.version() != self.parser {
            return Err(refusal(
                None,
                "parser identity changed during interpretation",
            ));
        }
        if !table.verify() {
            return Err(refusal(None, "parser digest does not match its rows"));
        }
        Ok(())
    }
}

type Run = dyn Fn(&Snapshot, &dyn BlobStore) -> Result<TableDigest, ParseRefusal>;

/// Multiple parser revisions may interpret a schema, but a registration can
/// never be replaced. Resolve a complete version, never the latest revision.
#[derive(Default)]
pub struct ParserRegistry {
    parsers: BTreeMap<ParserRegistration, Box<Run>>,
    records: BTreeMap<(SnapshotId, ParserVersion, SchemaVersion), Interpretation>,
}

impl ParserRegistry {
    /// A type with the same name and methods is not the source contract.
    ///
    /// ```compile_fail,E0277
    /// use frr_ingest::{ParserRegistration, ParserRegistry};
    /// trait Parser {}
    /// struct Shadow;
    /// impl Parser for Shadow {}
    /// fn install(registry: &mut ParserRegistry, registration: ParserRegistration) {
    ///     registry.register(registration, Shadow).unwrap();
    /// }
    /// ```
    pub fn register<P: Parser + 'static>(
        &mut self,
        registration: ParserRegistration,
        parser: P,
    ) -> Result<(), ParseRefusal> {
        if registration.source != parser.source()
            || registration.schema.source != registration.source
        {
            return Err(refusal(None, "parser source does not match registration"));
        }
        if coverage(&registration.source).is_none() {
            return Err(refusal(None, "source has no parser coverage row"));
        }
        if registration.parser != parser.version() {
            return Err(refusal(None, "parser version does not match registration"));
        }
        if self.parsers.contains_key(&registration) {
            return Err(refusal(None, "parser already registered"));
        }
        let identity = registration.clone();
        self.parsers.insert(
            registration,
            Box::new(move |snapshot, blobs| {
                if parser.source() != identity.source || parser.version() != identity.parser {
                    return Err(refusal(None, "parser identity changed after registration"));
                }
                let table = parser.parse(snapshot, blobs)?;
                identity.verify_output(&parser, &table)?;
                Ok(table.digest)
            }),
        );
        Ok(())
    }

    pub fn registrations(&self) -> impl ExactSizeIterator<Item = &ParserRegistration> {
        self.parsers.keys()
    }

    pub fn interpretations(&self) -> impl ExactSizeIterator<Item = &Interpretation> {
        self.records.values()
    }

    /// Re-run even on a repeated request. A changed result is a refusal and
    /// the earlier record stays available. A minor upgrade may re-canonicalize
    /// the same acquisition without relabelling its stored schema.
    pub fn interpret(
        &mut self,
        snapshots: &CommittedSnapshots,
        id: SnapshotId,
        key: &ParserRegistration,
    ) -> Result<Interpretation, ParseRefusal> {
        self.interpret_checked(snapshots, id, key, None)
    }

    /// Read the original bytes and compute a fresh result even when a
    /// record exists. A comparison alone cannot publish an interpretation.
    pub(crate) fn recompute(
        &self,
        snapshots: &CommittedSnapshots,
        id: SnapshotId,
        key: &ParserRegistration,
    ) -> Result<Interpretation, ParseRefusal> {
        let run = self
            .parsers
            .get(key)
            .ok_or_else(|| refusal(None, "unregistered parser or schema"))?;
        let canonical = snapshots.read(id, |snapshot, blobs| {
            let acquired = &snapshot.manifest().schema;
            if acquired.source != key.source
                || acquired.major != key.schema.major
                || acquired.minor > key.schema.minor
            {
                return Err(refusal(None, "snapshot schema incompatible with parser"));
            }
            run(snapshot, blobs)
        })?;
        Ok(Interpretation {
            snapshot: id,
            parser: key.parser,
            schema: key.schema.clone(),
            canonical,
        })
    }

    /// An excerpt has an independently reviewed input and result. Check
    /// both before inserting even the first record for this registration.
    pub(crate) fn interpret_checked(
        &mut self,
        snapshots: &CommittedSnapshots,
        id: SnapshotId,
        key: &ParserRegistration,
        pin: Option<(SnapshotId, TableDigest)>,
    ) -> Result<Interpretation, ParseRefusal> {
        let record = self.recompute(snapshots, id, key)?;
        if pin.is_some_and(|expected| expected != (id, record.canonical)) {
            return Err(refusal(
                None,
                "interpretation does not match pinned excerpt",
            ));
        }
        let previous = self
            .records
            .entry((id, key.parser, key.schema.clone()))
            .or_insert(record.clone());
        if *previous != record {
            return Err(refusal(
                None,
                "interpretation already recorded with a different digest",
            ));
        }
        Ok(record)
    }
}
