# F-kernel slice notes

Slice: WP-12 (Train Sheet throughput spike), WP-22 (Train Sheet v1), WP-16 (Timetable), WP-35 (T0 screens and tier agreement). 36 beads, 11 of them outline beads. Checker: `python3 -I planning/beads/check_elab.py F-kernel`.

## 1. Splits

| Bead | Kind | Children | Why |
|---|---|---|---|
| BD-0108 | full-detail task | 3 (.1 grant checks 1, 2, 4; .2 `SeparationWitness`/`CouplingAuthorization`/`SecurementProof`; .3 monitors and `ProgressClass`) | three separable deliverables; .2 also homes the r7 witnesses that had no implementation bead (defect D-2) |
| BD-0111 | full-detail task | 6 (.1 world load and digest proof; .2 Yard-phase adapter and `BoardingClosed`; .3 `BrakeReadiness`; .4 RC-734/RC-731 rechecks; .5 §18 degrade adapter; .6 `e2e/kernel_mini_day.sh`) | adapters over five crates (`frr-yard`, `frr-plan`, `frr-assets`, `frr-degrade`, `frr-regime`) plus the integration script |
| BD-0085 | full-detail task | 3 (.1 `::tpc` and tonnage producer; .2 `::ltd` M1; .3 `::table` and the filed artifact) | three modules and three separable deliverables in one bead |
| BD-0182 | outline | 4 | graph and `normalize`; Karp; App. E.8 certificates; `frr-macro` |
| BD-0183 | outline | 2 | two typed receipts (TA-3, TA-2) the acceptance keeps distinct |
| BD-0264 | outline | 2 | `::energy`; fixed-point T2a-live |
| BD-0265 | outline | 2 | PO-MICRO-4 on the oracle; PO-MICRO-5 TA-7 part |
| BD-0278 | outline | 4 | bodies/couplers/DP; brakes and pneumatic state; oracle and `T2b-table`; TA-5 and performance |
| BD-0279 | outline | 2 | TA-1; TA-1D |
| BD-0280 | outline | 2 | T-KERN-1b; T-KERN-2 |
| BD-0364 | outline | 2 | consumer-side scope admission (no home in the plan); fixture |
| BD-0365 | outline | 2 | fixture builders and identity checks; full run and receipt |
| BD-0184, BD-0266 | outline gates | atomic (`**Split:** not needed`) | each files records from receipts produced elsewhere |

Children depend only on siblings; parents keep their seed blockers and acceptance.

## 2. Conversion conventions applied (CONVENTIONS.md)
- **CV-1.** Every gate record path is `docs/delivery/gates/<gate-id>/<YYYY-MM-DD>-<check-key>.md` (BD-0059, BD-0113, BD-0114, BD-0116, BD-0119, BD-0120, BD-0121, BD-0184, BD-0266, BD-0349, WP files). Check keys chosen in this slice: `m0-spike`, `m1-floor`, `m1-d0`, `m1-causality`, `m1-safety-progress`, `m1-replay`, `m1-hos`, `m1-hos-predicate`, `m2-t0`, `m2-ta1`, `m2-ta1d`, `m2-variants`, `m2-producers`. Fallbacks, fired kills and re-scopes go under `docs/delivery/events/`.
- **CV-3 / CV-4.** Every e2e script states CV-4 exits (0 / 2 / 3); `cab_step`s record Cab exit codes per BD-0014's table, never exit 1.
- **CV-5.** No edges to BD-0048 or BD-0049 were added. Beads that ship an e2e script, for the operator batch: BD-0057 (`kernel_spike_throughput.sh`), BD-0085 via .3 (`micro_t2a_compile.sh`), BD-0086 (`micro_table_proofs.sh`), BD-0111 via .6 (`kernel_mini_day.sh`), BD-0112 (`kernel_snapshot_restore.sh`), BD-0113 (`kernel_frontier_causality.sh`), BD-0114 (`kernel_progress_safety.sh`), BD-0115 (`kernel_hos_actual_duty.sh`), BD-0116 (`kernel_d0_replay.sh`), BD-0118 (`kernel_t_kern_1_m1.sh`), BD-0349 (`kernel_separation_securement.sh`), BD-0183 via .2 (`t0_periodic_and_macro.sh`), BD-0265 via .2 (`micro_energy_fixed_point.sh`), BD-0278 via .4 (`micro_t2b_oracle.sh`), BD-0279 via .2 (`tier_ta1_ta1d.sh`), BD-0280 via .2 (`tier_t_kern_1b_t_kern_2.sh`), BD-0364 via .2 (`micro_pneumatic_admission.sh`), BD-0365 via .2 (`micro_rail_profile_grade.sh`).
- **CV-6.** Refusals the plan names without a code, written as "code to be registered in `registries/refusals.toml` by BD-0014's process; HYPOTHESIS": (a) a physical card substituted under the original table manifest (BD-0085, BD-0085.3); (b) a table-set digest mismatch, unsupported schema, or table set not bound to the world's cards at world load (BD-0111.1); (c) a route that first reaches a staffed air-test stop beyond the applicable limit (BD-0111.3). Every RC number used in the slice exists in the plan with the meaning used (RC-106, -221, -241, -402, -406, -411, -412, -523, -524, -720, -721, -722, -731, -732, -733, -734 and the §15.8 table).
- **Slice-local path (not covered by CV-1; operator may align).** Bead test receipts are filed under `docs/delivery/receipts/BD-nnnn/<name>.json` and cited by digest from the CV-1 gate records.

## 3. Plan defects
- **D-1. No owner for the kernel core types.** No bead names `World`, `run_until`, `EventTxn` or `Handler`. Homed in BD-0105, with truth stop and `ActionStatus` in BD-0106.
- **D-2. No implementation bead for the r7 witnesses.** `SeparationWitness`, `CouplingAuthorization` and `SecurementProof` (§15.7, DR OP-04/OP-07) have only BD-0349's test. Homed in BD-0108.2.
- **D-3. `MaxPlusRefusal` is too narrow.** §15.5 line 6201 has `{ ZeroLagCycle, Overflow, LagTooDeep, NoCycle }`. App. E.8 requires distinguishing no recurring constraint, infeasibility and unresolved work or arithmetic bounds, and BD-0184's acceptance requires infeasible versus exhausted budget. BD-0182.3 proposes `PeriodicVerdict { Feasible, Infeasible, NoRecurringConstraint, Unresolved { WorkBudgetExhausted | ArithmeticBound } }` (HYPOTHESIS names). It needs a §15.5 amendment.
- **D-4. No producer for the T-KERN-2 corridor grade profiles.** BD-0280's own row says so (I2 hand-off). BD-0305 is the mechanism, but no bead runs it on the three corridors with EIS counts.
- **D-5. `::ltd`'s M1 content is unspecified.** BD-0085's title names `::ltd` with no M1 content. HYPOTHESIS (BD-0085.2): the consist model, mass-weighted `TrainGrade` and the analytic two-mass model that BD-0336 uses.
- **D-6. FrontierMonitor had no producer.** Homed in BD-0113 (`frr-harness`).
- **D-7. No bead names the evaluator-side `ExposureIncrement` stream.** §15.18 (out to §28.3) specifies it. See missing-bead proposal P-2.
- **D-8. `BoxViolation` cannot name the measured-box failure.** It has no variant for "ρ ≤ 0.85 but outside every admitted interval", so BD-0182.4 reuses `RhoAbove`. An `OutsideAdmitted { rho_milli, intervals }` variant would be clearer.
- **D-9. The proof-ledger row disagrees with the seed acceptance.** Line 21847 lists PO-KERN-17 as `full | 0182`, but BD-0183's acceptance says it "Proves PO-KERN-17". This slice treats BD-0182 as the mechanism and BD-0183 as the proof.
- **D-10. The quiescence horizon `H_q` has no default.** HYPOTHESIS: 1 simulated hour as a world parameter (BD-0108.3).
- **D-11. PO-MICRO-6's scope thresholds are unquantified.** The plan names repeated-braking, stopping, long-train and severe-grade scopes but gives no thresholds. They are declared scenario parameters in BD-0364.1 (HYPOTHESIS). The plan also has no consumer-side admission bead, so BD-0364.1 adds one.
- **D-12. The §15.6 control-state consumer fixture is owned twice.** It is assigned to "BD-0114 with I2's D3 §13.8 fixture". It is kept in BD-0114 and also exercised in BD-0108.1's unit tests.
- **D-13. Cab verbs may not exist yet.** WP-31's verbs may be missing when BD-0086, BD-0111.6, BD-0118 and BD-0279.2 run. The scripts fall back to library calls and flag this in `flags`.
- **D-14. FX-KERN-11's 142 m envelope is illustrative.** The 0.3 m/s² and 10 s inputs are not rules (BD-0349).
- **D-15. A FACT was read via a mirror.** The ORD-24/18 FACT was read from a railwayage.com copy because railroads.dot.gov returned 403. The plan records this, and BD-0278.2 and BD-0364 copy that provenance.

## 4. Missing-bead proposals (operator decides; none created)
- **P-1.** A WP-08/WP-35 bead that builds admitted `RailProfile`s for T-KERN-2's three corridors with EIS counts from 3DEP terrain evidence (SRC-US-019) through BD-0305. Until it exists, BD-0280.2 files `Unavailable`.
- **P-2.** A WP-22 or WP-27 bead, or a BD-0110 extension, for the evaluator-side `ExposureIncrement` stream: split at every exposure or covariate change, with the `ExposureOccurrence` identity and duplicate rejection.
- **P-3.** A §15.5 amendment bead for D-3 (and D-8), if the operator wants the types in the plan before BD-0182 starts.

## 5. Other HYPOTHESIS labels and drafter-chosen values
- Compute figures stay TARGET/HYPOTHESIS until measured on a scheduled allocation (BD-0057, BD-0059, BD-0118; MF-4, ID-44).
- A-KERN-10: the braking, stopping, securement and relief envelope is assumed conservative for the declared scenario class (BD-0108, BD-0109).
- ABS carrier overlay rule data (BD-0108.1). Adequacy of the 4,097-point quantile tables (BD-0116).
- The PO-MICRO-5 fixed-point bound (BD-0264, BD-0265.2, BD-0280.2).
- The T2b-simple signal speed of 250–280 m/s (BD-0278.2).
- Synthetic defaults (TARGET, drafter-chosen): 75 mm slack, 270 m/s, 1 s DP radio latency, the lost-link timeout, ε_abs = 1 J and ε_rel = 10⁻⁶, and the TA-5 slack-drop force threshold (BD-0278.*, BD-0265.1).
- The plan-to-arc mapping in BD-0182.1's `PeriodicGraph` builder. It uses meso's quantized ticks so TA-3 is exact, and TA-3 is its check.

## 6. Checker warnings
None left. One warning was fixed: `BD-0120.md: ID not in plan: GATE-ID`, a path placeholder now written `<gate-id>`. Two earlier ones were also fixed: BD-0265 and BD-0365 had fewer than 2 enumerated unit cases.
