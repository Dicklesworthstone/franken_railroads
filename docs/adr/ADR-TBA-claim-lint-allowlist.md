# ADR-TBA: The claim-lint allowlist names each ID-40 use by exact location and check kind

- **Status:** proposed (BD-0021.2, 2026-12-05). It takes a number when it is filed (CV-2).
- **Binding:** GATE-EPI-7 (§7.5), MF-1, ID-40.

## Decision

The GATE-EPI-7 claim lint passes "reconcile", "reconciled" and "reconciliation" wording only where an
allowlist row names that use. The allowlist is `registries/claim_lint_allowlist.toml`, registered in
`registries/_schemas.toml` as `claim-lint-allowlist`, and read into `frr_claim::lint::Allowlist`. Each
`[[row]]` carries four fields.

- **`case`** is `a_partner` or `b_bookkeeping` (ID-40). Case (a) is partner records after M-P admission
  under GATE-YC-PARTNER. Case (b) is bookkeeping, such as receipt-based recovery and ledger integrity.
- **`context`** is the ID-40 use in words.
- **`location`** is exactly one `path#anchor`. It is compared byte for byte, with no prefix and no glob
  match: a row for `docs/fa/settlement.md#books` does not cover `docs/fa/settlement-public.md`
  (BD-0021.2 test 16). The CI driver computes anchors as follows:
  - TOML: the nearest preceding `code`, `name`, `id`, `marker` or `key` line, written
    `<table>.<key>=<value>`.
  - JSON uses the document's `$id`. A receipt without an ID uses `sha256:<hex>:L<line>`,
    binding the exact file bytes and one physical line, counted from one. The `sha256:` prefix
    is reserved. A receipt that supplies an ID with this prefix also uses the computed anchor.
  - Markdown: the first cell of a table row, else the slug of the nearest heading.
- **`check_kind`** is `integrity` for case (b), meaning an engineering Integrity check with no claim
  type. For case (a) it is `reconciliation`, which also needs a verified partner binding: the execution
  manifest binds the scoped admission record (partner, compartment, admission at its agreement revision).

A use whose resolved kind does not match its row is a finding. So is any use at a location that no row
covers. Findings are CI findings, not Cab refusals: they carry no RC code, and each names its relabel
target (parity, validated (scoped) or scored).

## Scope of the scan

`frr-harness claim-lint scan` runs as the week-one case `claim_lint`, which is the
`M0.standing.GATE-EPI-7` criterion. It scans rendered receipts and gate records under `docs/delivery/`,
the registry text that renders into actor envelopes (`registries/refusals.toml`,
`registries/verbs.toml`), the generated schemas under `schemas/`, and the generated refusal docs
`docs/refusals.md` and `docs/refusals_exit_table.md`. These files only name the claim-type vocabulary
itself, so they are not scanned:

- the schema definitions (`registries/_schemas.toml`, `registries/gate_keys/_schema.toml`);
- the delivery README and its record templates;
- this allowlist and this ADR.

ID-40's rule is about labels on Claims, not about naming the type.

## Rows at M0, and pending rows

At M0 the rows cover every use the scan finds. All are case (b): RC-314 "reconcile by key"
(receipt-based recovery) and `econ.reconcile`, the §29 receipt-reconciliation path behind GATE-ECON-2.
The two BD-0023.1 case 3 expectations record the result the engineering check requires when a
public score is offered as partner evidence. They describe a mandatory refusal. Each row covers
only the expectation on line 202 of one immutable receipt. An added outcome or a new filing
needs its own review.

The plan also lists ID-40 case (b) contexts whose text does not exist yet.

- FA settlement;
- cash projection versus truth cash;
- pay quantities versus duty intervals;
- GATE-FA-7;
- GATE-MOW-3;
- the D7 decision-cost "reconciliation line".

Each gets its row, at its exact location, in the change that adds its text. A row cannot name a location
that does not exist yet.

## Consequences

- A new use of the wording fails CI until its owner adds a row with an exact location, and a reviewer
  can see each use in one place.
- At M1, BD-0069's `permitted_wording` replaces the guarantee-wording table that BD-0021.2 carries,
  and BD-0334 checks that the two agree.
- HYPOTHESIS: the file name, the field names, the anchor scheme and the scan scope.
