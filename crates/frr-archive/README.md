# Week-0 archive capture

The frozen inventory identifies what must be preserved. Capture stores raw bytes
under `store/open/raw/<sha256>`, writes an authorized copy on a different
filesystem device, and appends a canonical, hash-chained custody record.

## Capture and verify

```sh
frr-archive capture registries/archive/week0_inventory.toml \
  --out /mnt/archive-primary --second-copy /mnt/archive-backup

frr-archive manifest verify /mnt/archive-primary/week0_manifest.jsonl \
  --store /mnt/archive-primary --second-copy /mnt/archive-backup
```

Both roots must be on genuinely different filesystem devices. Two directories on
the same volume, nested roots, and redirected raw-store directories are refused.
Verification checks both the SHA-256 digest and the recorded byte count. Stored
objects are never overwritten: an existing corrupt object is an integrity error,
and the damaged bytes remain available for investigation.

Use `--target <id>` to select registered targets, or `--targets-file <path>` to
capture IDs in a chosen order. `--recapture` records another retrieval instead of
skipping a previously completed target. Identical bytes deduplicate at the blob
level; distinct acquisition records retain their own custody timestamps.

`--dry-run` writes Planned records without fetching data. It does not clear a
previous HTTP refusal.

## Interrupted and changing datasets

HTTP status and received bytes survive interrupted body reads. Large Socrata and
Opendatasoft exports stream directly to staging files; hashing, CSV validation,
and observation use bounded working memory. A later metadata failure retains the
export and all earlier response bodies as a Partial acquisition.

Socrata capture checks both counts and both dataset version observations.
Opendatasoft capture checks both metadata observations and the exported row
count. A moving version or inconsistent count schedules at most one immediate
retry. The first Partial acquisition is appended before retrying, and the next
attempt receives its own row. Missing or invalid metadata cannot become a
complete pinned acquisition.

ArcGIS capture validates the enumerated object IDs and every returned feature,
rejects duplicates, missing or unexpected IDs, malformed IDs, and transfer-limit
truncation. When supported, the same historic moment is used for enumeration and
every chunk. An otherwise complete read without that capability remains
CapturedUnpinned.

Staging files are retained, including interrupted transfers. Publication and
deduplication preserve the existing canonical object and its inode.

## Redirects

The transport never follows a redirect: a redirect would leave the inventoried
endpoint, and for every target it is a failure. The one exception is the four
NARN data-dictionary and licence targets in `capture::REDIRECT_TARGETS`
(BD-0009.3). Their DOI answers 302 to an ArcGIS item, and the item answers 302
to signed, expiring storage. For those, the tool follows at most three hops,
each to an absolute URL with the endpoint's scheme and no credentials, and
records the row as `Retrieval::Redirected` with a `via` list of
`<status> <target>`. Each recorded target has its credentials, query and
fragment dropped, so the signed query never reaches the manifest or the
report.

## Resolved placeholders

Some inventory targets were frozen as placeholders (`provisional = true`)
before their endpoint or series was known. Once the real files are
inventoried under new target ids and captured, the placeholder has nothing
of its own to fetch. Its disposition is then a `Superseded` row, appended to
the manifest's hash chain while the inventory stays frozen:

```sh
frr-archive manifest supersede registries/archive/week0_inventory.toml \
  --manifest archive/week0_manifest.jsonl --target <placeholder> \
  --by <id>[,<id>...] --reason "<the evidence for the resolution>"
```

The command refuses (exit 3) in these cases:
- the target is not a placeholder, or it already has a disposition;
- a resolving target is of another source, or is itself a placeholder;
- a resolving target's latest row holds no captured bytes.

A `Superseded` row holds no bytes, and a capture run skips its target even
with `--recapture`. `archive audit` passes it only while every resolver
still satisfies those rules (`resolved == true` in the target's record).

## HTTP 403 and manual recovery

An HTTP 403 creates an immutable request note beneath
`<out>/inbox/manual/<SRC-ID>/`. Subsequent runs consult those notes before
requesting the same resource, including when using `--recapture` or an inventory
alias. Automatic retries never bypass a refusal.

Place a permitted manual download in:

```text
<out>/inbox/manual/<SRC-ID>/<target_id>/
```

Include `attestation.json` alongside the downloaded file:

```json
{
  "operator_role": "archive operator",
  "attestation": "Downloaded through the publisher's permitted browser workflow.",
  "retrieved_at": "2026-11-30T12:00:00Z"
}
```

Run capture again for that target. The original attested retrieval time is
preserved, and no HTTP request is needed. Bulk manual drops remain Partial until
their dataset extent can be verified; an attestation alone is not a row-count or
object-ID completeness check.

## Reports and retained chain heads

Each capture/adoption command publishes `<out>/report.json` atomically and keeps
an immutable report under `<out>/archive/reports/`. `--report <path>` can also
write a selected report destination; inputs, manifests, and raw stores are
protected from report-output collisions.

Capture reports include `manifest_head`. Keep a trusted copy outside the
manifest when an exact checkpoint must remain verifiable:

```sh
frr-archive manifest verify /mnt/archive-primary/week0_manifest.jsonl \
  --store /mnt/archive-primary --second-copy /mnt/archive-backup \
  --head 'sha256:<64 lowercase hexadecimal digits from the retained report>'
```

The supplied head must match that exact manifest state. A hash chain alone cannot
detect removal or replacement of its final records without a separately retained
checkpoint. Noncanonical rows, incomplete trailing records, invalid revisions,
and corruption anywhere in the existing chain block further appends.

