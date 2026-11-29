# MOR run 20261127T233033Z — state

**Question.** What architecture, scope, sequencing and evidence discipline should COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md commit to? See MOR_CASE.md, "Decision Contract".

| Phase | Status | Artifact |
|---|---|---|
| 0 Decision contract | done | MOR_CASE.md § Decision Contract |
| 1 Neutral case | done; headings normalized for the validator and errata ERR-1…5 added on 2026-11-27 | MOR_CASE.md |
| 2–3 Operator passes | done (5 passes) | raw/P00-BASELINE.md, raw/P01-PQ2-fermi-continental-scale.md, raw/P02-PQ5-failure-mode-wedge.md, raw/P03-PQ3-normative-authority.md, raw/P04-PQ6-analogy-mining-to-rail.md |
| 5 Normalization | done: 122 claims (117 AUDIT_PENDING, 5 DUPLICATE); validated at phase `normalized` with 0 errors | MOR_CLAIMS.jsonl (normalizer: Codex, GPT family) |
| 6 Independent audit | done. Outcomes: 69 VERIFIED, 40 PARTIALLY_SUPPORTED, 7 HYPOTHESIS, 1 REJECTED, 5 DUPLICATE. Validated at phase `audited` with 0 errors. | audit/AUD_X1.jsonl, audit/AUD_X2.jsonl (GPT-family auditor for Claude-authored P00, P02, P03); audit/AUD_Y.jsonl (fresh Claude subagent for Codex-authored P01, P04) |
| 7 Genuine conflict | done. No genuine conflict survived; three apparent conflicts dissolved (see report). | report § Genuine Conflicts |
| 9 Synthesis | done | MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md; plan amendments in planning/MOR_FOLD_IN.md |
| Final snapshot | done; validated at phase `final` with 0 errors (2026-11-27). Re-snapshot if any root artifact changes. | final/ |

## Authorship and independence

| Pass | Author |
|---|---|
| P00, P02, P03 | Claude subagents |
| P01, P04 | Codex (GPT family) |

- Every auditor comes from the other model family from the pass it audits.
- Audit batches are blinded: author, mode and assignment fields are removed.

## Degradation notes

- A Claude normalizer subagent hit a weekly usage limit before writing anything. Codex re-ran the normalization; no partial ledger was used.
- There was no NTM swarm. Passes ran as independent subagent and Codex processes with read-only access.

## Recovery

- The audit merge is scripted: `scratchpad/mor_merge.py` writes `MOR_CLAIMS.next.jsonl`.
- That file is validated at phase `audited` before it replaces `MOR_CLAIMS.jsonl`.
