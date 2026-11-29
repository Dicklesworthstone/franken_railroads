# Conversion notes, author x6 (BDX-0030)

Assignment: operator ruling OR1-10, from polish r1 B-gauge-gov proposal P-1. BDX-0030 is a parser-free registration of the TASK-SHORTLINE-E2E task program and its `gen:shortline-mini/v1` variant. It sits under the WP-32 epic (`parent: null`), outside BD-0169's subtree.

## How the closure was checked
- Every figure comes from read-only `br list --json --all` and `br show --json` on 2026-11-29 (1,120 issues). It was computed under br semantics:
  - a node waits on its blockers and on every blocker of each of its ancestors;
  - an edge to an issue also points at the issue's whole subtree;
  - a node also waits on its own subtree.
- The forbidden set is any `wp:WP-07` issue, WP-07 itself, and BD-0036, BD-0305 and their children.
- The checker script is `x6_closure.py`, in the session scratchpad. It writes nothing.

| Root | Before | With x6 edges | Forbidden |
|---|---|---|---|
| BDX-0030 | — | 199 (W0 14, M0 84, M1 101) | none |
| BD-0331 | 251 | 252 (+BDX-0030 only) | none |
| BD-0332 | 252 | 253 | none |
| BD-0271 | 200 | 205 | none |
| BD-0169.1 | 253 | 254 | 15 (BD-0032 and its children; unchanged, by inheritance) |

- **Cycles.** The closure of BDX-0030 contains none of BD-0331, BD-0332, BD-0271, BD-0169.1 or BD-0169, so none of the three dependent edges creates a cycle.
- **Milestones.** Every producer is M0 or M1, and every dependent is M1. M1 is therefore the only fit.
- **Producers.**
  - Five come from the operator's list, and all five were verified: BD-0126.1, BD-0134, BD-0135, BD-0136 and BD-0273.
  - Four more were verified the same way:
    - BD-0126.2 (`desks.toml` and the DH-*@1 artifacts);
    - BD-0082.1 (the `gen:shortline/v1` card: regime cards, hazard-card endpoints, sale and demand cards);
    - BD-0147.1 (`ValueBasis`; it was **not** in BDX-0030's closure without the edge);
    - BD-0333.3 (the rule-34 predicate, M0).
  - All nine were already in BD-0331's closure, so they add nothing to it.
- **Downstream.** BD-0049 and BD-0048 are already in BDX-0030's closure through BD-0147 → BD-0110 → BD-0103 → BDX-0010 → BD-0014 → BD-0012. The CV-5 batch edge to BD-0049 is therefore acyclic and milestone-consistent.

## Defects found
1. **Two parser paths, of which the texts name one.** BD-0169.1's and BD-0331's text names BD-0169 → BD-0146 → BD-0144 → BD-0141 → BD-0032. OR1-10 names BD-0169 → BD-0146 → BD-0145 → BD-0142 → BD-0032. Both exist in the tracker, and comments CX-x6-01 and CX-x6-02 record the second.
2. **Per-arm ownership rows break pairing (BD-0169.1 Scope).** BD-0169.1 had "F-02 rows `OwnerRule::Default`, candidate `Agent`/`Fixed`". `desks` is a semantic `TaskId` field, so the two arms would score different `TaskId`s, but `CampaignRequest` has one `task`. BDX-0030 adopts a DESIGN choice instead: every desk is `Agent(0)`, F-02 is the artifact made of DH-*@1 entries, and the DH-*@1 digests sit in `TaskSemantics.default_heuristics` as the S-3 defaults. S-6 supports this ("full-company tasks give every desk to agents"), as does §27.4 ("F-02 is all desks owned by their defaults").
3. **§14.4 against §28.3 on the mini's atoms.** §14.4 lists four atom groups that decide acceptance on the mini, while §28.3 says every company task inherits conservation, service, contract and safety. BDX-0030 reads the §14.4 list as non-exhaustive: the mini compiles the full inherited set, which contains the four. If BD-0273 registers a scorer over only those four, its scorer digest and the program's diverge. BD-0273 must then confirm which reading holds before BD-0331's test 14 can pass (HYPOTHESIS reading).
4. **Ownership granularity on the mini.** §14.4 says every non-enumerated "DP kind … is owned by its registered default", but S-6 ownership is per desk, and §27.10 and BD-0331 say the candidate owns every desk. BDX-0030 keeps desks at `Agent(0)` and fixes those DP kinds to their default through BD-0273's frozen mask. That mechanism is HYPOTHESIS, and BD-0273's record must state it.
5. **Mini run-based vacuity has no parser-free owner.** §28.3 requires a known-answer world in which F-02 meets a service obligation and F-01 fails it. BDX-0030 does the static half, and BD-0169.1 keeps the full variant's run-based half. On the mini, BDX-0021's `f02_accepted` gives the F-02 half, but nothing parser-free runs F-01. Proposal only: extend BDX-0021 or BD-0331 with an F-01 leaf on the micro instance.
6. **The scorer digest is coupled only by convention.** BDX-0021 cites BD-0273's scorer record, not BDX-0030's program. BD-0331's test 14 catches a divergence. Proposal only: add BDX-0021 → BDX-0030 [contract], which was checked to be acyclic because BDX-0021 is not in BDX-0030's closure and both are M1. No edge is filed, because the assignment named only three dependents.
7. **OR1-14 is not yet visible in the tracker.** OR1-14 rules BD-0271 → BD-0273, but BD-0271's tracker dependencies on 2026-11-29 do not include BD-0273. With BD-0271 → BDX-0030, BD-0273 enters BD-0271's closure transitively. The direct edge is still the operator's.
8. **No tracker mode for rule 34.** BD-0333.3 checks rule 34 on the plan graph only, yet BD-0331's test 5 needs a tracker recheck and names no producer. BDX-0030's scope item 5, a br-JSONL loader feeding BD-0333.3's predicate, can serve both. This is a suggestion recorded in CX-x6-02.
9. **One-year battery horizon.** BD-0172's 10³ one-year episodes have a different horizon, so any `EV_H` they report needs its own `ValueSpec` and therefore its own `TaskId`. Out of scope here, and flagged for BD-0172.

## HYPOTHESIS labels added
- **Paths and names:**
  - `tasks/shortline_e2e.frtask` and `registries/tasks.toml` (the plan says only "the §27 task registry");
  - `xtask task-register` and its report field names;
  - `e2e/m1_task_shortline_e2e.sh`;
  - the id `t:shortline-e2e-mini@<digest>`. The full id follows §31.11's illustrative `t:shortline-e2e@…`.
- **Value spec:**
  - β = 2/25 per year (the plan's 8% is illustrative);
  - the `sale_model` card;
  - the `on_stop` rows (`Bankrupt` → `Dispose`; `OperatingLicenceLost` and `RegulatoryObligationViolated` → `WindDown`; the mission reasons unreachable);
  - `tail = BoundsOnly`. This one is DESIGN, under §28.4's evidence rule.
- `year_ms` = 31,536,000,000 is DESIGN, derived from the plan's 315,360,000,000 ms over ten years.
- **`ClosureContract`:** the channel, a single `Closed` reason, and a boundary at the next monthly close. For the mini, the boundary is the horizon close.
- **Endpoints:**
  - `Normalization::Both` unit and total cap;
  - zero-baseline assignments other than conflict exposure (the mini's hazmat release is `ZeroStructural`);
  - the mini's single demand variant.
- **Other semantics:**
  - the `adapter_feedback` digest (native, `FeedbackScope::Actor`);
  - fixing non-enumerated mini DP kinds through the mask.
- **Codes:**
  - code 865 for a missing service obligation (conversion-proposed by BDX-0010; it waits for BD-0014's review);
  - the in-place edit of a registered row after intake: CV-6 wording, nearest proposed code 630;
  - a missing or duplicate desk row is a compile refusal with no plan code (CV-6; for BD-0014's registry review).

## Not settled
- Items 3 and 4 above need BD-0273's owner to confirm the frozen record's atom list and its default-fixing mechanism before BD-0331's test 14 can pass.
- Whether BD-0169.1's now-redundant edges to BD-0135, BD-0136 and BD-0273 stay is for the operator; they are harmless.
