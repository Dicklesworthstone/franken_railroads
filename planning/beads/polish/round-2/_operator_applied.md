# Conversion rulings: application report

| Ruling | Action | Outcome | Note |
|---|---|---|---|
| OR2-07 | BDX-0002 → BD-0333 | added (qualification) | the M0 receipt shows the rule-34..37 expected-red markers retired (A-01) |
| OR2-07 | BD-0274 → BD-0012.5 | added (build) | EvidenceCutId is declared once, in BD-0012.5 (A-02) |
| OR2-07 | BD-0164.4 → BD-0127 | added (contract) | uses EvalCap { sealed: () } and Env::fork_truth (A-03) |
| OR2-07 | BD-0324 → BD-0153 | added (build) | implements BD-0153.1's ObservationModel trait in frr-recon::obs (A-04) |
| OR2-07 | BD-0108.2 → BD-0086 | added (contract) | the kernel check reads BD-0086's delayed_entry.json vectors (A-05) |
| OR2-07 | BD-0250.3 → BD-0295.1 | added (contract) | imports the §38.3 dialect types (A-06) |
| OR2-16 | BD-0364.1 → BD-0100.2 | added (contract) | test 8 reads BrakeReadiness, single home BD-0100.2 (A-07, F-08) |
| OR2-17 | BD-0317 → BD-0095.1 | added (contract) | CustomsAuthority lives in frr-core (BD-0095.1); the Rule Book customs rows import it (F-09) |
| OR2-29 | BD-0402 → BD-0356 | added (qualification) | the joint-decision demonstration waits for KILL-SUITE-3's disposition (A-09, F-19) |
| OR2-07 | BD-0355.2 → BD-0341 | added (contract) | direct use gets a direct edge; today reached only through BD-0242's subtree (A-10, F-20) |
| OR2-07 | BD-0385.2 → BD-0140 | added (contract) | direct use gets a direct edge (A-11, F-20) |
| OR2-07 | BD-0354.3 → BD-0147.3 | added (contract) | direct use gets a direct edge (A-12, F-20) |
| OR2-07 | BD-0354.3 → BD-0209.1 | added (contract) | direct use gets a direct edge (A-12, F-20) |
| OR2-22 | BD-0082.1 → BD-0082.2 | added (build) | the world card commits the physical-card digests, so it waits on them; reverses the elab-child edge (B-02) |
| OR2-21 | BD-0182.4 → BD-0182.3 | added (contract) | frr-macro maps frr-maxplus's MaxPlusRefusal::NotPeriodic into BoxViolation::NotPeriodic; reverses M2-c's edge (B-05, F-13) |
| ER-E2E | BD-0007 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0007.1 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0007.2 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0007.3 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0007.4 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0008 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0009 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0009.1 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0009.2 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0009.3 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0010 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0011 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0005 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0005.1 → BD-0049 | **refused: milestone W0 would wait on M0** | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0006 → BD-0049 | added (qualification) | ships a §45.2 script (CV-5) |
| ER-E2E | BD-0333 → BD-0049 | added (qualification) | ships a §45.2 script (CV-5) |
| ER-E2E | summary | 2 edges added | precedes the runner (no edge): BD-0001, BD-0002, BD-0003, BD-0003.1, BD-0003.10, BD-0003.11, BD-0003.2, BD-0003.3, BD-0003.4, BD-0003.5, BD-0003.6, BD-0003.7, BD-0003.8, BD-0003.9, BD-0004, BD-0047, BD-0047.4, BD-0048 |
| OR2-08 | BD-0149 → BD-0053 | added (qualification) | its e2e logs `cab_step`s, which run `frr` through frr-cli (CV-8) |
| OR2-08 | BD-0316.1 → BD-0053 | added (qualification) | its e2e logs `cab_step`s, which run `frr` through frr-cli (CV-8) |
| OR2-08 | BD-0147.2 → BD-0053 | added (qualification) | its e2e logs `cab_step`s, which run `frr` through frr-cli (CV-8) |
| OR2-08 | BD-0274 → BD-0053 | added (qualification) | its e2e logs `cab_step`s, which run `frr` through frr-cli (CV-8) |
| OR2-08 | BD-0275 → BD-0053 | added (qualification) | its e2e logs `cab_step`s, which run `frr` through frr-cli (CV-8) |
| OR2-08 | BD-0026 → BD-0053 | added (qualification) | its e2e logs `cab_step`s, which run `frr` through frr-cli (CV-8) |
| OR2-08 | BD-0049 → BD-0053 | **refused: cycle** | its e2e logs `cab_step`s, which run `frr` through frr-cli (CV-8) |
| OR2-08 | BD-0065 → BD-0053 | added (qualification) | its e2e logs `cab_step`s, which run `frr` through frr-cli (CV-8) |
| OR2-08 | summary | 7 edges added | refused or already present (no edge): BD-0049 |
