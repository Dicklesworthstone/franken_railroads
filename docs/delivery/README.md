# docs/delivery/

This directory holds the gate ledger and the delivery log. The delivery log lives here and never in the plan (§0.7).

## Contract

- **Layout** (conventions CV-1, CV-7, CV-9, CV-10 and CV-12): `gates/<GATE-ID>/`, `uses/`, `events/`, `receipts/<bead-key>/` and `_template/`.
- **Record format.** BD-0005 defines it. `cargo xtask registry-check docs/delivery` checks it (ledger mode, BD-0005.1).
- **Receipts** are named `receipts/<bead-key>/<YYYY-MM-DD>-<suite>.json` (CV-7).
