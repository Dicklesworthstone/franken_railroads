Ledger-mode reports recorded before BD-0003.3 (case 12, `ledger_mode_untouched`). Written by the xtask
binary built at 8923142 running `registry-check docs/delivery --repo <copy> --out <copy>/report.json`
on copies of `xtask/fixtures/ledger/clean` (with `docs/delivery/_template`): `clean` as is, `planted` with
`docs/delivery/receipts/BD-0005/2026-11-30-unit_tests.json` copied to `2026-12-01-unit_tests.json`.
Exits: clean 0, planted 3. Never regenerate these to make
case 12 pass; a difference means the ledger mode changed.
