# Roadbed carrier coverage

`frr net coverage` reads a deployed projection only through its manifest, read gate and authorized evidence cut. The underlying measurement is also available on captured source intervals, before a publisher release or permission to use it is established.

## Recheck the local November NARN inventory

Use the `narn_coverage` example from `frr-net` with a complete local Week-0 archive. Build the native executable through the remote build lane. Keep the captures on the archive host. From the repository root, set `NARN_COVERAGE_BIN` to that executable and run each command separately.

```sh
"$NARN_COVERAGE_BIN" archive
"$NARN_COVERAGE_BIN" archive --reverse
"$NARN_COVERAGE_BIN" archive --redigitize
"$NARN_COVERAGE_BIN" archive --overlap
```

The first two commands should write identical JSON. The second reverses the order of the parsed arcs and nodes before constructing the graph. The third swaps the digitized endpoints and reverses the stored loop vertices after reconstructing the native graph. Only the `carrier_input_redigitized` marker should change. The last command alters intervals on the in-memory carrier after measuring its root. One duplicated millimetre conceals one missing millimetre in a sum. The interval union must lose one millimetre, identify the gap and report multiplicity two on the duplicate. The native feature and original carrier roots stay fixed. The command exits 2 on a failed structural or coverage check, 3 if the diagnostic could not run, and 4 on invalid arguments. Nothing writes to the archive.

The `multi_country` result counts links whose source arcs name different countries and gives each country's measured share. A change of country at a degree-two node can occur without an international boundary marker. A second source such as NRWN can cover adjacent Canadian sections on one link only up to the country boundary. A span with both ends in Canada can still contain a US section. These source labels provide no evidence of a legal crossing or operating authority.

The reader checks the manifest prefix ending at line 6562, the original line and node acquisitions at lines 2476 and 2782 and the separate licence evidence at lines 2007 and 6562. It checks all referenced bodies by size and SHA-256. It then reopens the snapshots through the registered layer interpreters, checks both endpoint keys and coordinates, reconstructs the native graph and builds the junction carrier. Each country has ten NET bins. Undocumented codes, including `F`, go to `Unconfirmed`. Lengths use millimetres. Overlap and gap coordinates are half-open intervals measured from the smaller FRA node key. Self-loops follow the lexicographically smaller ordering of the quantized vertices. The source can reverse the digitized path without moving those intervals.

The length screen compares the [GRS80 inverse](src/geodesy/inverse.rs) with each published `MILES` value. It uses [Karney’s auxiliary-sphere equations](https://arxiv.org/pdf/1109.4448), integrates each part separately in fixed point and rounds once per arc. The published length remains the native measure for the interval union. `geodesic_by_arc_sha256` covers the sorted sequence of unsigned big-endian `FRAARCID` (4 bytes) and measured millimetres (8 bytes). `--redigitize` also recomputes all lengths with the part and vertex orders reversed. The older chord calculation is still available through `geodesy::length` to reproduce the original estimates.

## Regional dated traversal

A dated meso view retains each selected link’s original geometry version, endpoints and offsets. It intersects service evidence with the requested countries in carrier order. If a link crosses an unmarked country boundary, its visible spans can begin inside the link, stop before the far junction or contain a gap. The reported routed length includes only selected, physically traversable spans.

Read `DatedProjection::spans` and `connections` together. The incidence graph alone shows neither service nor authority. A turn requires both approaches at the original anchor. `physically_open` requires two entire links. The rights search can use a supported portion up to a boundary, but it cannot turn an interior cutoff into the far junction or skip an excluded interval. A physical path by itself leaves legal permission unresolved.

## Limits on interpretation

The Federal Railroad Administration and Bureau of Transportation Statistics provided the North American Rail Network data. The two ArcGIS reads are `CompleteUnpinned`. They have separate edit clocks and no shared historic moment. Neither manifest row supplies a coverage period. The diagnostic uses the existing excerpts’ 2026-10-20 edition label as a HYPOTHESIS for the same captures and retains null period evidence. These comparison identities carry no claim about when a connection was operable.

The captured rows have no authorized projection, release-set manifest or respondent assignments. Raw feature parity stays unavailable, routed distance stays zero, and Mexican identities stay provisional. An interval coverage result alone cannot authorize movement, grant rights, establish licence clearance or file GATE-NET-CARRIER.
