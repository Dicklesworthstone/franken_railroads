# ADR-TBA — Parser source identity, API v2

**DESIGN · BD-0028 and BD-0032.1 · 2026-12-26.** The parser API changes at
`865e4f3a9a8b553266f7120d422468ceb77203fd`. The [v1 declarations](ADR-TBA-provenance-licence-freeze.md)
remain the baseline for the stored data and the existing trait members.

## Decision

Require `fn source(&self) -> crate::SrcId;` between `Row` and `version` on
`frr_src::parse::Parser`. A registration claiming SRC-US-021 for an adapter
written for SRC-US-028 could otherwise pass a check against its own key.
The adapter supplies its identity independently of the offered snapshot.
The registry checks that identity at registration and again before parsing.

## Migration

Implement the required method on each adapter and rebuild it. There is no
default source. Keep the registered source, schema and parser version matched
to the acquisition. A changed interpretation gets its own immutable record.
No stored field changes. Existing `Snapshot`, `Interpretation` and
`AdmissionReceipt` records keep their v1 bytes and meaning.

`adr-freeze-check` checks the v2 method before comparing all remaining tokens
with the v1 declaration. A rollback, default implementation, different
receiver or return type fails. Documentation changes still require review.
The registry tests `registration_source_mismatch` and `contract_types_single_home`
exercise the boundary with the same trait.
