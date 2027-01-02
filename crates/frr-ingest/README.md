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

`e2e/ingest_parsers.sh` uses `FRR_BIN` and `FRR_HARNESS_BIN` for 20 steps. Eighteen committed excerpts run between the synthetic freight fixture and the malformed snapshot. Set `E2E_PLANT` to `wrong_root`, `accepted_malformed` or `wrong_repair` to exercise each failure path separately.

## Compare the Week-0 EP 724 releases offline

The `ep724_archive` example reads a local archive with the original November manifest prefix and bodies. It needs the complete SRC-US-041 workbook through 2026-11-18, the SRC-US-042 public railroad layout, all seven SRC-US-043 through SRC-US-049 acquisitions, their metadata and nine separate licence notices. It checks the pinned prefix and each selected body by size and SHA-256. There is no fetch step.

Use a native build of the example and a new private directory outside the archive. Keep the archive local and run the same executable twice.

```sh
out="$(mktemp -d "$BUILD_SSD/frr-ep724-archive.XXXXXXXX")"
"$EP724_ARCHIVE_BIN" archive "$out"
"$EP724_ARCHIVE_BIN" archive "$out" --verify
```

The first pass creates one compressed cell receipt per mirror and `comparison.json`. A second pass recomputes each receipt, checks every decompressed byte and compares the summary. Existing files cannot be replaced. Keep the receipts private. They contain individual readings and original labels.

The frame covers 504 Wednesday filings. A filing groups nearby reporting weeks for the overlap count. Two different periods in the same filing still fail the period comparison. The railroad comparison counts the Chicago gateway cells separately. The portal files item 10 in a separate export outside this acquisition. Unmatched expected cells stay in the denominator. SRC-US-047's published weeks cannot stand in for the workbook's monthly grain turns.

The report uses exact decimal equality and a four-week minimum. Check `series_classes` and `eligible_series_without_comparable_cells` even if the overall comparison passes. The CP, KCS and CPKC label sets indicate an identity change. A shared name gives no right to splice time series. This comparison grants no source admission, licence clearance or substitution authority.

## Canadian crossing points for Yard Check (BDX-0124)

`tc_crossings::Capture::bind` accepts one edition of [Transport Canada's Grade Crossings Inventory](https://open.canada.ca/data/en/dataset/d0f54727-6c0b-4e5a-aa04-ea1463cf9f4c).
`admit` checks the five bodies, source registration, role, complete external ID set and typed table before publishing the candidate registry. Pass the host's actual registration policy, commit clock and `role_plan()`. A session with access to SRC-CA-004 can read `Crossings::as_of` at a witnessed cut. The returned observation includes the cut, admission, interpretation, access proof and attribution. Only point calibration is admitted. This does not establish link traffic, train mix, operating authority or current conditions.

The 2023 bilingual preamble, page 1, describes provincial and federal crossings in Canada. It dates the inventory frame to **2022-12-05**. The data dictionary is headed **2022 Update** (Sheet1 A2). Its English definitions give the following meanings.

| Sheet1 | Input | Meaning |
|---|---|---|
| C6 | TC Number | External identifier, checked for uniqueness within this edition |
| C10–11 | Access and Jurisdiction | Public or private access, federal (F) or provincial (P) jurisdiction |
| C12–13 | Mile and Subdivision | Address in miles from the start of the named subdivision |
| C24 | Trains Daily | Estimated daily freight and passenger movements together |
| C26 | Train Max Speed (mph) | Estimated maximum speed at the point in miles per hour |
| C29 | Tracks | Number of train tracks at the point |

The dictionary does not assign a suppression or service meaning to a dash. The interpreter retains it as unknown. A blank is separate. A reported zero is numeric. Unrecognized codes, invalid numbers, duplicate IDs or header changes refuse the whole interpretation. The decoder keeps raw spellings alongside exact values. Potential copies sharing a subdivision and exact mile remain separate points. Source order and logical record locators stay in private custody under OD-06. Diagnostics omit row numbers for this source.

For the pinned release there are 24,853 physical lines including the header and 24,852 logical data records. Each row with any missing permitted field or shared address is ambiguous. The other rows are accepted. Both remain in the table. The 6,897 ambiguous records include 2,189 sharing an address. There are 20,152 numeric movement estimates including 318 explicit zeroes and 4,700 additional unknowns. No individual estimate period was established. CKAN's 2016 package publication, October 2024 resource modification, December 2024 metadata edit and the unverified April 2026 label supply no availability witness. For this capture, first witnessed availability is **2026-12-31T06:54:34.095Z**, rounded up to the next millisecond. A repeat retrieval uses its own clock.

The package identifies `ca-ogl-lgo` and unrestricted access, but also returns `isopen=false`. The adapter records this discrepancy. Replay gives no permission to publish the source or private projections. Contains information licensed under the [Open Government Licence – Canada](https://open.canada.ca/en/open-government-licence-canada), version 2.0.

### Reproduce the offline checks

Set `FRR_TC_GCI` to the existing owner-only capture directory under `BUILD_SSD`. Only a separately authorized new acquisition into an empty compartment uses `bash e2e/m1_tc_crossings.sh --capture`. It stops on the first transfer refusal or changed release. Keep partial captures. Ordinary replays never fetch missing files.

```sh
rch exec --require-remote -- cargo test --locked -p frr-ingest --lib tc_crossings::
python3 -IB -m unittest discover -s e2e/lib -p 'test_tc_crossings.py'
rch exec --require-remote -- cargo build --locked -p frr-ingest --features fixture-adapter --example tc_crossings
rch exec --require-remote -- cargo build --locked -p frr-harness --bin frr-harness
bash e2e/m1_tc_crossings.sh
```

Point `FRR_TC_GCI_BIN` and `FRR_HARNESS_BIN` at the native binaries if outside the default target directory. The verifier uses Python 3.11+ and `b3sum`. The fixture feature adds isolated negative inputs. It cannot supply the real release. Run separately with `E2E_PLANT=restricted_field`, `schema_drift` or `wrong_clock`. Each must exit 2 at `recheck_as_of` with its own mismatch and a valid two-step log. The private replay directory holds the HTTP inventory, compressed point table, histograms and separate transcripts. Public artifacts contain only aggregate results and replay references.
