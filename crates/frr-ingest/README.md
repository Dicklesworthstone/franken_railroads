# Waybill interpretation

`frr-ingest` reads committed snapshot blobs. It has no fetcher, wall clock, network client or store writer. A successful parse identifies a table. The separate admission checks in `frr-src` govern evidence use.

## Run the framework fixture

From the workspace root with Cab on PATH, run

```sh
frr --robot src interpret --snapshot a483ac9127b9d875207ca47a83129a1743946969b6ccdbd4cd877c69dbdc55e0 --parser fixture.freight.v1
```

This is a local read of synthetic freight schema 0.1. It cannot authorize a submission, publish a table, write a key or admit a FAF vintage. The returned record identifies the snapshot, parser content hash, schema and canonical table digest. The parser hash can also replace the alias. A request for output, a rebuild or a region or scope stays on the daemon path.

The malformed acquisition `6b4e4eec5b2c9e5cc00b15e99f68e00c6ce3a27c9dd67aac21e86010e24346bb` contains a sub-cent charge on data row 2. The refusal reports the field and row, omits its contents and exits 3. Arbitrary filenames and URLs are never opened.

## Interpret a real excerpt

The same verb reads committed excerpts of Week-0 captures: a few public-domain records copied byte for byte, each pinned in its fixture's `snapshots.json`. Pass the pinned snapshot id with the parser `ep724.legacy` (one carrier's weekly EP 724 workbook, SRC-US-041 schema 2.0), `ep724.portal` (STB portal, railroad layout, SRC-US-042 schema 1.0), `ep724.portal.chicago` (schema 2.0), `agtransport.SRC-US-043` through `agtransport.SRC-US-051`, `form71.current` (38 current FRA crossing inventory records, SRC-US-021 schema 1.0), `form71.history` (every superseded version of eight crossings, 30 records, SRC-US-022 schema 1.0, each with its count vintage and content freshness), `narn.lines` (20 NARN arcs, SRC-NA-001 schema 1.0) or `narn.nodes` (30 NARN nodes, SRC-NA-002 schema 1.0). A NARN excerpt is three blobs: the captured layer description byte for byte, an object-id list, and one query page holding the chosen features as captured, re-serialized. The envelope reports `synthetic: false` and `admitted: false`: the rows are real, and reading them admits nothing.

## Register an adapter

1. Define the `SchemaContract`, typed `CanonicalRow`, key, flags and rounding law outside adapter features. Include every field that affects meaning in the row hash. For example, `FreightRow` records rounding on mass and preserves a suspect time without altering the charge.
2. Implement the re-exported `frr_src::parse::Parser`. Read only the supplied `BlobStore`. Report one-based data rows and fixed field names. Use exact decimal and rational helpers from `units`. The short-ton ratio is 907.18474 kg, rounded half even once per complete observation in this fixture.
3. Register the source, schema and parser content version with `ParserRegistry::register`. Section 11.4 coverage is required. `coverage` lists the BD-0032 families. It says nothing about whether an adapter is installed. The framework exercise uses version 0.1 of SRC-US-066 solely for synthetic rows. It does not implement the BD-0032.7 adapter.
4. The trusted importer calls `CommittedSnapshots::commit` with a sealed acquisition and the upstream read side. Complete unpinned acquisitions may be interpreted. Publication still requires independent eligibility evidence. All raw content hashes are checked before the snapshot becomes readable.
5. Call `interpret` with the committed id and registration. A foreign read invalidates the run even if the parser ignores the denial. A different parser version or compatible minor schema upgrade creates another record. A changed digest under the same triple is refused. The registry retains records for its lifetime. Cab returns the content-addressed result without a persistent write.

## Golden fixture harness

Use `fixtures/ingest/<SRC-ID>/<major>.<minor>/`. The freight example includes the unsorted 50-row `input.csv`, `malformed.csv` and `snapshots.json` with the independent blob and acquisition addresses. `expected_rows.jsonl` contains sorted, LF-terminated typed rows. `expected.digest` holds the lowercase Merkle root computed using the custody encoding. These expectations came from independent decimal arithmetic and BLAKE3 over the row, leaf and node bytes.

`Golden::load` accepts the two expected files as strings. `check` recomputes the table binding and compares both the root and every ordered row. `repin` produces a separate proposal only for a changed digest with a nonblank reason. Retain the returned `PinChange` (old root, new root and reason) with the review. The harness never writes fixtures.

Run the schema and adapter suites separately through the remote runner.

```sh
rch exec --require-remote -- cargo test --locked -p frr-ingest --no-default-features
rch exec --require-remote -- cargo test --locked -p frr-ingest --features fixture-adapter
rch exec --require-remote -- cargo test --locked -p frr-cli --test interpret
```

`e2e/ingest_parsers.sh` uses `FRR_BIN` and `FRR_HARNESS_BIN` to run the two framework steps in the parent scenario. `E2E_PLANT=wrong_root` and `E2E_PLANT=accepted_malformed` exercise the two failure paths. The public-source cases belong to their individual adapters.
