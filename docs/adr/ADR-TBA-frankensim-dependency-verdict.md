+++
adr_id = "ADR-TBA-frankensim-dependency-verdict"
bead = "BD-0060"
date = "2026-12-04"
inspected_revision = "fa79f7eb0550e5c0a3af63df5df5819113806056"
reconv_status = "FAIL"
tool_posture = "Usable"
tool_run_receipt_path = "lifts/matdb_tool_run.json"
tool_run_receipt_digest = "sha256:808700cbc4cd2e9b3872a679e9d136ccab75cc45bddbc4ee685c692ac8e9191f"
lifts_manifest_path = "lifts/manifest.toml"
forbidden_crates = [
  "fs-ports",
  "fs-system",
  "fs-exec",
  "fs-matdb",
  "fs-matdb-store",
  "fs-material",
  "fs-tribo",
  "fs-qty",
  "fs-rand",
  "fs-eproc",
  "fs-tropical",
  "fs-math",
  "fs-geom",
  "fs-couple",
]
crate_identification_rule = "repository source first (https://github.com/Dicklesworthstone/frankensim or any path/git source resolving to a frankensim checkout), then crate name (fs-ports, fs-system, and every fs-* crate without a filed GATE-FSIM-RECONV Pass record under docs/delivery/gates/GATE-FSIM-RECONV/)"
+++

# ADR-TBA: frankensim dependency verdict (BD-0060)

- **Status:** accepted (BD-0060, `2026-12-04`, within M0 week-4 deadline `2026-12-28`). Takes an `ADR-nn` number when filed (CV-2).
- **Plan anchors:** §19.4, §19.7, §19.11 (`GATE-FSIM-RECONV`, `KILL-KERN-FSDEP`, `KILL-MAT-2`, `KILL-MAT-5`), §15, §34.1–§34.4, §35.2, §43.2, §43.13–§43.14, App. F.1, App. L (`MF-8`).
- **Inspected revision:** `fa79f7eb0550e5c0a3af63df5df5819113806056` (§34.2 survey revision, `frankensim` `0.0.1`, `2026-11-27`, isolated checkout outside this workspace's Cargo graph).

## 1. Verdict summary

1. **`GATE-FSIM-RECONV`: `FAIL`.** Both the `one-asupersync-identity` clause and the `matching-toolchain` clause fail under direct measurement (§3 below).
2. **Standing kills remain in force:**
   - **`KILL-KERN-FSDEP`**: no Cargo dependency on `fs-ports`, `fs-system`, or any other frankensim crate in any `frr-*` or `xtask` manifest (normal, build, dev, target-scoped, or patch).
   - **`KILL-MAT-2`**: no M0–M2 main-ladder deliverable may wait on upstream frankensim landing, the external pack validator, or a linked oracle.
   - **`KILL-MAT-5`**: linked consumption remains rejected; only **`Lift`**, **`Pattern`**, **`Tool`**, and **`Oracle`** postures are permitted.
3. **`Tool` posture (`xtask matdb-pack` / `matdb-catalog`): `Usable`.** All four §19.4 invocations completed against an upstream `data/matdb/seed-v1` manifest inside an isolated pinned checkout on frankensim's own `nightly-2026-07-06` toolchain with bit-identical pack outputs across two compiles, catalog source discovery, exact in-support evaluation, and typed refusal on out-of-support extrapolation (§4 below). Running the external tool does **not** grant linked-use admission (§19.7).
4. **Relationship between `lifts/manifest.toml` and `registries/lifts.toml` (resolves BD-0060 HYPOTHESIS):**
   - **`lifts/manifest.toml`** (WP-13, SHA-256 `sha256:ed32f66774ce7794841a59aa1ba147e09de53a7c6278819b08cc6111fc07e26b`) is the complete upstream candidate consumption inventory across the closed posture set `{Lift, Pattern, Oracle, Tool, Bridge, Defer}`.
   - **`registries/lifts.toml`** (BD-0003.3) is the active lifted-file ledger for files physically present in `crates/` with `// frr-lift:` headers and on-disk `local_sha256` verification.
   - **`cargo xtask check-lifts`** validates both files and cross-checks every landed `Lift` row (`registry_lift_id`, starting with `LIFT-PHILOX-1`) for exact agreement on `revision`, `source_path`, `original_digest`, and `licence`.

## 2. Binding constraints and non-goals

- **MF-8 (frankensim nuance):** frankensim has Pareto shortest-path search for geometry conversion (`fs-geom`), not transport network flow, discrete-event simulation, queueing, general LP/MIP, or currency. Nothing railroad-operational is asked of it.
- **Mining rule R-1 (E012):** no frankensim type appears in any `frr-*` authority type; units and imperial conversions live in §32 and `frr-core` (no `fs-qty` or `fs-matdb` types cross the boundary).
- **Mining rule R-2 (E012):** long-running pure lifted code takes a polled `FnMut() -> bool` cancellation closure rather than an async runtime handle, avoiding `fs-exec` and `asupersync` coupling.
- **OD-01 and licence separation (FACT, E047):** frankensim's root `LICENSE` (`sha256:32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`, MIT with OpenAI/Anthropic Rider) is inherited by selected leaf crates (`license-file.workspace = true`). Software lift licence compliance is separate from material data-source rights (`packs/rail-v1`, BD-0177).
- **Out-of-admission refusal code:** calling a lifted capability outside its registered `ConsumerAdmission` problem class, size, or arithmetic class refuses with **`RC-533`** (5xx integrity, exit 8; BD-0062 owns the admission records).

## 3. Measured `GATE-FSIM-RECONV` evaluation (FACT)

**Workspace baseline (`franken_railroads`):**
- `rust-toolchain.toml`: `channel = "1.100.0"` (stable, edition 2024).
- Target runtime pin (BD-0043.1 / BD-0062 / E040): `asupersync =0.7.0` (`v0.7.0`, `d4e24e82e22d0d87efab0534d2de9dc39d4cb282`). Current workspace `Cargo.lock` (`sha256:62cc433877d4347aebac95acfd2050e7c9f562141d9d49428ac3429740683678`) has `0` `asupersync` packages today.

**Measured upstream frankensim locks and toolchain:**

| Lock / pin | SHA-256 digest | Resolved `asupersync` package IDs | Count | Upstream toolchain |
|---|---|---|---|---|
| Committed survey lock (`fa79f7eb0550e5c0a3af63df5df5819113806056:Cargo.lock`) | `sha256:44deac9b3c402900b2bc6ecd8224e5db6929d2afb9188676847bbd25981af97a` | `[(asupersync, 0.6.2, <path/local>)]` | 1 (combined with `=0.7.0`: **2**) | `nightly-2026-07-06` |
| Committed local `HEAD` lock (`34c57d0587b58f1e4e00b637471754b98a10052e:Cargo.lock`) | `sha256:d5f21ea3a91e496e8bb0797a5f4907033ebafe727de56d9de8736b2cef04920c` | `[(asupersync, 0.4.11, registry+https://github.com/rust-lang/crates.io-index), (asupersync, 0.5.0, <path/local>)]` | **2** | `nightly-2026-07-06` |
| Working tree lock (`/Users/jemanuel/projects/frankensim/Cargo.lock`, observed `2026-12-04`) | `sha256:a05fa66a29e913f2fb8740725ef04505ef71d5e852af534d8594381befd863d8` | `[(asupersync, 0.7.0, <path/local>)]` | 1 (sibling path `../asupersync`) | `nightly-2026-07-06` |
| `constellation.lock` (`fa79f7eb` & `HEAD`, `lock_hash = 25a19cff1f79eb84`) | — | pins `asupersync 0.5.0` at `7a0f2f55047c9405118d1717c74e51c27ec95196` | — | — |

**Failing clauses:**
1. **`one-asupersync-identity`:** committed survey lock resolves `0.6.2` (`<path/local>`) while working lock resolves `0.7.0` (`<path/local>`), committed `HEAD` lock resolves **2** identities (`0.4.11` crates.io + `0.5.0` path/local), and `crates/fs-exec/Cargo.toml` still hard-codes sibling path `../../../asupersync`. A hypothetical combined consumer closure fails `GATE-SUITE-ONEASUP`.
2. **`matching-toolchain`:** frankensim pins `nightly-2026-07-06` (required by `#![feature]` gates in `fs-qty` and `fs-simd`), which disagrees with `franken_railroads`'s pinned stable `1.100.0`.

**Verdict:** `GATE-FSIM-RECONV = FAIL` (BD-0062 files the formal gate record in `docs/delivery/gates/GATE-FSIM-RECONV/`).

## 4. External pack-compiler run (`Tool` posture: `Usable`, FACT)

Executed in an isolated pinned checkout of `fa79f7eb0550e5c0a3af63df5df5819113806056` outside this repository (with sibling `frankenscipy` pinned at `constellation.lock` commit `44c93c16bd84d52537acf47c56c698d46f344635`, since `fa79f7eb`'s `fs-math` dev-dep pins `fsci-special = "=0.4.0"`). Full structured receipt committed at `lifts/matdb_tool_run.json` (`sha256:92b70fee3aa76f632b3bee31e8bd2424a081430473a0373c4e9739357ec4f1f6`); FoggySpring files and indexes the CV-7 ledger copy at `docs/delivery/receipts/BD-0060/2026-12-04-matdb_tool_run.json`.

- **Tool revision:** `fa79f7eb0550e5c0a3af63df5df5819113806056`
- **Toolchain:** `nightly-2026-07-06` (`rustc 1.99.0-nightly (3659db0d3 2026-07-05)`)
- **Tool binary digest:** `sha256:395aeac87acddbd00af5c08ff10b99795e9a1237b6021fe902e424bf60902076`
- **Upstream seed manifest (no rail rows):** `data/matdb/seed-v1/aluminum-6061-t6-cryogenic/manifest.tsv` (`sha256:64ad4590f1ad61625efbd99cf7681912248aaebcabecc5e24c5093bf74b01a51`)
- **Separate schema fields (§19.2):** `source_manifest_version = frankensim.matdb-manifest.v3`, `compiled_family = FSMATPK`, `compiled_schema_version = 3`
- **Canonical steps 2–5 receipt digest:** `sha256:808700cbc4cd2e9b3872a679e9d136ccab75cc45bddbc4ee685c692ac8e9191f`

| Step | Invocation | Exit | Observed outcome & digests |
|---|---|---|---|
| 1a/1b | `xtask matdb-pack --manifest data/matdb/seed-v1/aluminum-6061-t6-cryogenic/manifest.tsv --out <out>` (twice) | `0`, `0` | Equal compiled `.fsmatpk` digest across both runs: `sha256:476a5a9e876b95ba500841505ee8d68508c9ddad36d83a52ce0d27511891bdcb` (`pack_hash = a6fa59a3fc08c9e0d283d6f8d9ca21b1f82ff3b9bb3807738ea39a89945cb632`, `27750 bytes`, `169 decisions`); equal stdout `sha256:81c770fb...` and stderr `sha256:1b4c44a7...` |
| 2 | `xtask matdb-catalog --pack aluminum-6061-t6-cryogenic` | `0` | Lists `source\taluminum-6061-t6-cryogenic` (note §19.4 FACT: compiles from source directory, does not decode `--out`); stdout `sha256:8db347a1...`, stderr empty |
| 3 | `xtask matdb-catalog --pack aluminum-6061-t6-cryogenic --property young-modulus --at temperature=200 --at source-pressure-known=0` | `0` | Returns exact tabulated SI value `young-modulus=73558542000` Pa (`73.558542 GPa`, `ExactTabulated { at: 200.0 }`); stdout `sha256:b6089a45...`, stderr empty |
| 4 | `xtask matdb-catalog --pack aluminum-6061-t6-cryogenic --property young-modulus --at temperature=400 --at source-pressure-known=0` | `1` | Typed refusal on stderr (`sha256:34a47a50...`, stdout empty): `extrapolation refused: the query point is outside the validity of every one of the 1 claim(s) for 'young-modulus'` |

**Posture consequence:** BD-0177 (`packs/rail-v1`) is cleared to run `matdb-pack` and `matdb-catalog` in an external pinned subprocess lane under this receipt schema, while keeping `KILL-MAT-2` intact so any future upstream breakage degrades cleanly to `Unproven` without blocking M0–M2.

## 5. Candidate consumption inventory (`lifts/manifest.toml`)

All 14 named candidates from BD-0060 Scope item 2 at revision `fa79f7eb0550e5c0a3af63df5df5819113806056` (licence `LICENSE (MIT with OpenAI/Anthropic Rider)` for every row):

| ID | Candidate | Posture | Source path | Known-answer test / Reopen gate |
|---|---|---|---|---|
| `FSIM-PHILOX-4X32` | `fs-rand::philox4x32_10` | `Lift` (landed `LIFT-PHILOX-1`) | `crates/fs-rand/src/philox.rs` | `rng::philox::tests::philox_random123_kat` |
| `FSIM-SYSTEM-SNAPSHOT` | `fs-system::snapshot_fork_pattern` | `Pattern` | `crates/fs-system/src/system/snapshot.rs` | Pattern only (§15.11) |
| `FSIM-EPROC-PAIRWISE-RACE` | `fs-eproc::PairwiseRace` | `Lift` (planned) | `crates/fs-eproc/src/lib.rs` | `eproc::pairwise_race::tests::pairwise_race_decision_preservation_kat` |
| `FSIM-TROPICAL-KARP` | `fs-tropical::karp_oracle` | `Oracle` | `crates/fs-tropical/src/lib.rs` | Small-case `<= 256` node `f64` oracle beside integer `frr-maxplus` (App. E.8, FD-FSIM-RAIL-13) |
| `FSIM-MATH-DET` | `fs-math::det` | `Defer` | `crates/fs-math/src/det.rs` | Reopen: `OPEN-MICRO-2` |
| `FSIM-TRIBO-HERTZ` | `fs-tribo::hertz_baselines` | `Lift` (planned) | `crates/fs-tribo/src/lib.rs` | `wheelrail::hertz::tests::hertz_sphere_and_cylinder_handbook_kat` |
| `FSIM-TRIBO-ARCHARD` | `fs-tribo::archard_wear` | `Lift` (planned) | `crates/fs-tribo/src/lib.rs` | `wheelrail::archard::tests::archard_prescribed_sliding_kat` |
| `FSIM-MAT-PARIS-WALKER` | `fs-material::paris_walker_crack_growth` | `Lift` (planned) | `crates/fs-material/src/fatigue/crack_growth.rs` | `fatigue::paris::tests::closed_form_centre_crack_plate_kat` |
| `FSIM-MAT-PALMGREN-MINER` | `fs-material::palmgren_miner` | `Lift` (planned) | `crates/fs-material/src/fatigue.rs` | `fatigue::miner::tests::palmgren_miner_handbook_kat` |
| `FSIM-MAT-RAINFLOW-SN` | `fs-material::RainflowMiner_SnCurve` | `Lift` (planned; BDX-0003) | `crates/fs-material/src/fatigue.rs` | `fatigue::rainflow::tests::rainflow_miner_sn_curve_handbook_kat` |
| `FSIM-MAT-STRESS-WALKER-RESOLVER` | `fs-material::stress_life_walker_resolver` | `Pattern` | `crates/fs-material/src/fatigue/walker.rs` | Kept distinct from lifts (imports `fs-matdb` & `fs-qty`; §19.7, R-1) |
| `FSIM-XTASK-MATDB-PACK` | `xtask::matdb_pack_and_catalog` | `Tool` | `xtask/src/matdb_pack.rs` (+ `catalog.rs`) | External pinned subprocess validator (`Usable`) |
| `FSIM-PORTS-COMPONENT` | `fs-ports::Component` | `Defer` | `crates/fs-ports/src/component.rs` | Reopen: `GATE-FSIM-RECONV` (`KILL-KERN-FSDEP`) |
| `FSIM-SYSTEM-KERNEL` | `fs-system::kernel` | `Defer` | `crates/fs-system/src/lib.rs` | Reopen: `GATE-FSIM-RECONV` (`KILL-KERN-FSDEP`) |

## 6. Rules for CI enforcement (`BD-0061`)

BD-0061 must enforce the following mechanically in `xtask check-deps` (`fsim-dep-ban`):

1. **Scope:** every workspace package (`crates/*`, `xtask`), every dependency kind (`normal`, `build`, `dev`), every target (`cfg(...)`), and every build-unit receipt.
2. **Forbidden crate set:** at least `fs-ports`, `fs-system`, and every `fs-*` crate from frankensim (`fs-exec`, `fs-matdb`, `fs-matdb-store`, `fs-material`, `fs-tribo`, `fs-qty`, `fs-rand`, `fs-eproc`, `fs-tropical`, `fs-math`, `fs-geom`, `fs-couple`, and all other workspace members of `frankensim`) not covered by a filed `GATE-FSIM-RECONV` record with verdict `Pass` under `docs/delivery/gates/GATE-FSIM-RECONV/`.
3. **Crate-identification rule:** match by **repository source first** (`https://github.com/Dicklesworthstone/frankensim`, or any local path / git source whose manifest resides inside a frankensim checkout), and by **crate name second** (`fs-ports`, `fs-system`, and `fs-*`), so a renamed or republished frankensim crate is still caught.
4. **Failure reporting:** cite rule `fsim-dep-ban`, the offending dependency edge path, and kill `KILL-KERN-FSDEP`.
5. **Reopening:** a ban lifts for a specific named crate only when a filed `GATE-FSIM-RECONV` `Pass` record names that crate and closure.

## 7. Open items and revisit triggers

- **`OPEN-MAT-1` (platform owner, M1):** recheck the `fs-ports` Component contract and upstream accepted-work menu at prospective handoff; default is data and existing-leaf oracles first, new law implementations upstream only after Component freeze.
- **`A-MAT-5` (HYPOTHESIS):** the upstream Component menu and `FSMATPK` pack format remain usable on the collaboration timetable; if false, keep the pinned external validation path and local generators (`KILL-MAT-2`).
- **`OPEN-SUITE-1`:** exact released-artifact sources and toolchains are resolved by the first admitted lock (BD-0062); an inspected commit is an inspection reference, not a linked build admission.
- **Revisit trigger:** this ADR is never edited in place to flip `reconv_status`; a future passing `GATE-FSIM-RECONV` evaluation is recorded in a superseding ADR and filed gate record.
