# R4 — asupersync, franken suite and gym patterns

> Provenance: subagent survey run 2026-11-27 during the franken_railroads planning session (study phase, before any planning skill). Verbatim hand-back kept as research evidence. Claims inside are the surveying agent's; they were spot-checked, not independently audited, unless the plan cites them with an audit ID.

  I've finished the inventory. Nothing in the projects was modified. I made one empty scratchpad directory early on and wrote nothing to it.
  
  # Asupersync and sibling-project inventory for Franken Railroads (2026-11-27)
  
  ## 0. Headline findings
  
  1. **asupersync is at 0.7.0.** It was tagged `v0.7.0` on 2026-11-21, and `main` HEAD is `9c64d5d89` (2026-11-27). Its README calls it "experimental, pre-1.0 software … the author's own projects run on it in production. No independent production user is known" (`~/projects/asupersync/README.md` FAQ).
  2. **The suite uses several incompatible asupersync versions.** Pins are spread across `=0.5.0`, `0.6.2`, `0.7.0`, git revisions and path dependencies. **fastmcp_rust pins `=0.6.2` and frankensearch pins 0.6.2.** If the railroad uses 0.7.0, Cargo will link two copies. FrankenMining treats "one asupersync package id" as a CI gate (§27.5, "L-5").
  3. **Don't model each train or event as an asupersync task.** Spawn+join costs 4.4–10.7 µs, which is 12–23× tokio. The simulation kernel should be a pure deterministic event engine that takes time and seeds as inputs. asupersync should handle orchestration, the daemon, parallel replications and testing.
  4. **Optimization exists only at small to medium scale.** There is `fsci-opt` `linprog`/`milp`, `fmine-lp` (a sparse PDLP solver, LP only) and `fnx` `network_simplex_int`. No project has an industrial-scale MIP solver.
  5. **Geospatial is thin.** The only R-tree is the SQLite extension `fsqlite-ext-rtree`. There is a KDTree in `fsci-spatial`, UTM/Helmert in `fmine-crs`, and WGS84/ECEF/ENU in `fdop-types`. There is no PROJ/EPSG layer and no time-series database.
  6. **An MCP framework and a TUI framework both exist.** They are `~/projects/fastmcp_rust` (0.14.0, built on asupersync; it was not on your list) and frankentui 0.11.1.
  7. **The gym template is FrankenRobotics §23–24 and §35.** The FrankenNLP plan mentions "gym" exactly once, as a cited benchmark.
  8. **License rider.** asupersync and many siblings ship "MIT + OpenAI/Anthropic Rider". It grants no rights to OpenAI, Anthropic, their affiliates or anyone acting for them. Its definition of "use" includes incorporating the software into "any dataset, training corpus, evaluation harness, or pipeline for machine learning" (`~/projects/asupersync/LICENSE`). That bears directly on an agent gym. FrankenMining tracks it as RISK-17.
  
  ## 1. asupersync (`~/projects/asupersync`)
  
  ### 1.1 Identity and maturity
  - **Workspace members:** the root crate, `asupersync-macros`, `asupersync-browser-core`, `asupersync-tokio-compat`, `asupersync-zstd`, `conformance`, `franken_kernel`, `franken_evidence`, `franken_decision`, `frankenlab` and `drop_unwrap_finder`. `asupersync-wasm` is excluded from the workspace.
  - **Size:** `src/` has about 2.88M lines of `.rs`, including inline test files, and `tests/` has 2,146 files.
  - **Toolchain:** edition 2024 and stable Rust 1.95+. Using `?` on `Outcome` needs nightly (the `nightly-outcome-try` feature).
  - **Releases:** v0.5.0 (2026-09-12), v0.6.0 (11-01), v0.6.2 (11-03) and v0.7.0 (11-21).
  - **Roadmap:**
    - Phases 0, 1 and 3 are complete: deterministic kernel, parallel scheduler with region heap, and actors/supervision.
    - Phase 2 (I/O) is partial.
    - Phase 4 (distributed) has its core done.
    - Phase 5 (formal methods and exploration) is partial.
    - Phase 6 (hardening) is continuous.
  - **Design docs:** `asupersync_plan_v4.md` (invariants I1–I7, §4) and `asupersync_v4_formal_semantics.md`, which gives small-step rules such as SPAWN, CANCEL-REQUEST/ACK/DRAIN/FINALIZE, CLOSE-*, RESERVE/COMMIT/ABORT/LEAK and TICK.
  
  ### 1.2 Core concepts
  
  **Structured concurrency and the region tree**
  - Every task, fiber or actor is owned by exactly one region, and regions form a rooted tree.
  - `close(region)` means quiescence: all children are terminal, finalizers have run (LIFO), and registered obligations are resolved.
  - There are four execution tiers:
    - **Fibers:** `cx::fiber::scope`. They can borrow, run on the same thread, and cost about the same as a tokio task.
    - **Tasks:** `Send`, work-stealing.
    - **Actors:** supervised.
    - **Remote:** named computations with leases.
  - APIs: `cx.spawn`, `cx.spawn_in(&scope, …)`, `JoinSet::new(&scope)`, `Scope::region(...)`. Every async operation takes `&Cx`.
  
  **Cancellation protocol**
  - States: `Running → CancelRequested → Cancelling → Finalizing → Completed(Cancelled)`.
  - Cancellation is cooperative only. It is observed at `cx.checkpoint()` or a cancel-aware await. `cx.masked(...)` defers it, and a task that never checkpoints holds up its region's close.
  - `CancelKind` values: User, Timeout, Deadline, PollQuota, CostBudget, FailFast, RaceLost, ParentCancelled, ResourceUnavailable, Shutdown, LinkedExit. They are ordered by severity, and cleanup budgets scale inversely with severity.
  - Losers are drained: `race!` expands only to `Cx::race_drained*`.
  - `Outcome<T,E>` has four values, `Ok < Err < Cancelled < Panicked`, and that lattice drives how combinators aggregate results.
  
  **Budgets**
  - `Budget{deadline, poll_quota, cost_quota, priority}` composes by `meet` (the tighter constraint wins).
  - On the production runtime, budgets are advisory. Only `Runtime::shutdown_timeout` bounds how long the caller waits.
  - The scheduler has three lanes: Cancel (priority 200–255), Timed (EDF) and Ready. The cancel streak is capped at 16.
  
  **Obligations**
  - `SendPermit` (send or abort), `Ack` (commit or nack), `Lease` (renew or expire).
  - mpsc, oneshot and broadcast use a two-phase `tx.reserve(&cx).await?.send(v)`. Semaphore permits are obligations too.
  - The lab includes a futurelock detector (a task holding obligations that stops being polled) and a configurable `ObligationLeakResponse`.
  - Not tracked by the runtime ledger: session-channel permits, database transaction tokens and registry name leases.
  
  **Capabilities**
  - `Cx<Caps>` carries a sealed row `CapSet<SPAWN, TIME, RANDOM, IO, REMOTE>` (`src/cx/cap.rs`).
  - `Cx::restrict` only narrows; widening is a compile error.
  - Macaroon tokens are in `src/cx/macaroon.rs`.
  - Public I/O entry points take no `Cx` and check authority at runtime (`ASUP-E009`). Threading capabilities through I/O is still open (`asupersync-issue65-criticisms-kpmoy5.5`).
  
  **Lab runtime (deterministic testing and replay)**
  - Configured as `LabConfig::new(seed).max_steps(..).futurelock_max_idle_steps(..).with_default_replay_recording()`, with `run_until_quiescent_with_report()`.
  - Time is virtual, and the same seed gives the same schedule.
  - Schedule exploration is race-guided and deduplicated by trace class (Mazurkiewicz/Foata). Bounded exact exploration exists for single-worker scenarios (`src/lab/exact_dpor.rs`, `ScenarioRunner::explore_schedules`).
  - Chaos injection is seeded: cancellation, delay, budget exhaustion and wakeup storms.
  - Snapshots are restorable and carry content hashes. Failing runs can attach crashpacks with replay commands.
  - FrankenLab scenarios are written in YAML (`src/lab/scenario.rs`). They declare network presets (lan, wan, lossy and others), timed partition/heal faults, participants and oracles.
  - The `frankenlab` crate covers record, replay and minimize. Tests use `#[lab_test]`.
  - Only 12 of the 24 built-in oracles are fed from runtime state (task leak, obligation leak, quiescence, loser drain, region tree, the cancellation protocol and others).
  
  **Supervision (Spork, OTP-style)**
  - `cx.spawn_gen_server`, `spawn_actor`, `spawn_supervised_actor`.
  - `CompiledSupervisor::bind_managed` supports one_for_one, one_for_all and rest_for_one, with restart intensity and backoff (`src/supervision.rs`, `src/app.rs`).
  - `cx.monitor` delivers a DOWN message; `cx.link` and `link_trapping` propagate or trap exits.
  - `AppSpec` declares the topology.
  
  **Channels and synchronization**
  - Channels: mpsc, oneshot, broadcast, watch, and `session`, a typed RPC whose reply is a linear resource.
  - Primitives: Mutex, RwLock, Semaphore, Barrier, Notify, OnceCell and Pool. All are cancel-aware and deterministic under the lab.
  
  **Combinators**
  - quorum, hedge, first_ok, pipeline, map_reduce (bounded admission), circuit_breaker, bulkhead, rate_limit (token bucket and fixed or sliding window), bracket and retry.
  - Scoped variants (`retry_scoped`, `quorum_scoped`, `first_ok_scoped`) drain each attempt's entire subtree.
  
  **Time**
  - `Time` is the logical scheduling clock. The time functions take the current time explicitly: `sleep(now, dur)`, `timeout`, `interval`.
  - Logical clocks can be Lamport, vector or hybrid, and a deadline monitor is available.
  - `UtcTimestamp` is a separate calendar time: nanosecond precision, years 0000–9999, no leap seconds, with RFC 3339 parsing.
  
  **Heavy compute**
  - `cx.spawn_blocking` and `spawn_blocking_drained` (the latter keeps work owned until it actually retires).
  - `Cx::scoped_cpu(worker_cap, f)` (`src/cx/scoped_cpu.rs:362`) is a lending fork/join over scoped OS threads. It can borrow run-local state while observing cancellation and budgets, and it was built for FrankenSim's tile-pool consumers.
  
  **I/O**
  - Reactors: epoll, kqueue, Windows and optional io_uring.
  - TCP, UDP, Unix sockets, DNS, TLS (rustls) and WebSocket.
  - HTTP/1.1 and HTTP/2; HTTP/3 and QUIC are partial.
  - Native gRPC (0.7 adds scoped unary handlers and reflection).
  - Web primitives such as router, extractors and SSE, but not axum parity.
  - Database clients for SQLite, PostgreSQL and MySQL. Redis, NATS and Kafka clients are early, and the filesystem module is a partial blocking-backed facade.
  - Loopback TCP is 1.2–1.6× slower than tokio, and the HTTP/1.1 server handles about half of hyper's requests per second.
  
  **Distributed**
  - Remote named computations with leases, an idempotency store and sagas, over a native V3 TCP+mTLS runtime.
  - RaptorQ snapshot distribution and the ATP file transfer.
  - The README says general production-WAN reliability is unproven.
  
  **WASM / browser**
  - The Browser Edition is a "structured lifecycle ledger … not a scheduler". It is single-threaded and at release-candidate stage, not GA. The npm packages are unpublished.
  - `RuntimeBuilder::browser()` is a preview lane, and `asupersync-wasm` is a fail-closed scaffold.
  
  **tokio-compat**
  - The runtime crate has no transitive tokio dependency.
  - `asupersync-tokio-compat` (`hyper-bridge`, `tokio-io`) provides trait-level adapters only. `Handle::current()` stays unavailable, and reqwest, axum, tonic and sqlx must sit behind a separately managed tokio boundary.
  
  **FrankenSuite foundation crates**
  - `franken_kernel`: TraceId, DecisionId, PolicyId, SchemaVersion.
  - `franken_evidence`: the `EvidenceLedger` schema (posterior, expected loss by action, calibration, top features).
  - `franken_decision`: `DecisionContract`, `LossMatrix`, `Posterior`, `FallbackPolicy`.
  
  **Observability:** `LogEntry` with spans, metrics with optional OTel, a task inspector, and explanations for cancellation chains and blocked tasks.
  
  ### 1.3 Known defects and caveats
  
  The FrankenMining plan (`~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` §31.4, lines 7022–7060) lists five 0.5.0 defects:
  
  | Defect at 0.5.0 | Status now |
  |---|---|
  | (a) A restricted `Cx<cap::None>` could call `open_child_region` and receive `Cx<cap::All>` | Fixed in 0.6.0. Asupersync CHANGELOG around line 774 says it now returns `ChildRegionOpening<Caps>`. |
  | (b) `MacaroonKeyRing::verify` accepted an all-zero signature when no retired key was set | Fixed in 0.6.0, per the mining plan |
  | (c) Legacy third-party caveats could be stripped by the third party | **Unchanged in 0.6.0**, which only adds a protected API. Use first-party caveats only. |
  | (d) Plaintext ATP-over-TCP was not refused off loopback, and its manifest was unauthenticated | Fixed in 0.6.0, per the mining plan |
  | (e) Durable ATP journaling was missing | Added in 0.6.0; 0.6.2 adds `--quic-resume` |
  
  How FrankenMining uses asupersync (§26.6–26.7, lines 5945–6025):
  - It assigns a per-region `CapSet` row. For example, `LawRegion` gets `CapSet<0,0,0,0,0>`, and `EstimationRunRegion` gets SPAWN only, with explicit seeds.
  - Engines "get times and seeds as **inputs**, which is what makes replay deterministic" (INV-010).
  - It has a per-region budget table, with rules such as "partial results are never published (root-last)".
  - It defines durable obligations (OB-SYNC-ACK, OB-SEAL and others) that are lifted so they survive crashes.
  - Supervision allows 5 restarts per 60 s per child. An escalated ledger writer puts the node into read-only degraded mode.
  - Lab CI runs seeds 0..999 per commit and 10⁴ nightly, with DPOR, chaos and a crash at every reserve/commit/publish boundary. "The same seed must give the same trace digest."
  
  The same plan adds three cautions:
  - **Three different `Cx` types** exist: `asupersync::Cx`, `franken_kernel::Cx` and `fs_exec::Cx` (§27.5).
  - **Cargo silently links both asupersync 0.5 and 0.6** in one graph (line 6358).
  - **Rule R-2:** numerical kernels take an `FnMut() -> bool` cancellation closure instead of a `Cx` (line 1952).
  
  FrankenNLP adds a hard rule (`COMPREHENSIVE_PLAN_FOR_FRANKEN_NLP.md` around line 319, "the deadlock saga"): "NEVER enter `spawn_blocking`/`scoped_cpu` while holding an engine lock; NEVER recursively create a scoped CPU team; NEVER nest a second asupersync runtime…; NEVER let a leaf kernel spawn work."
  
  asupersync's own documented limits:
  - Shard lock ordering is checked only in tests.
  - Region heaps have no public allocation API.
  - Budgets are advisory in production.
  - Exact-prefix DPOR is not complete, and there is no proof that the Rust implementation refines the formal model (Lean checks six model invariants).
  - Messaging and filesystem support are early.
  
  ### 1.4 What matters for a large deterministic railroad DES plus an agent daemon
  
  The features that matter most, in order:
  
  1. **Determinism by construction.** Run the event kernel with no ambient TIME, RANDOM or IO, following FrankenMining's `LawRegion` / INV-010 pattern:
     - simulation time as an integer tick;
     - a total-order event key such as `(t, class, seq)`;
     - counter-based RNG keyed by entity (as `fs-rand` does).
     This survives being compiled to WASM separately from asupersync.
  2. **Region tree plus budgets for parallel scenario runs.**
     - One region per sweep. `map_reduce` or `pipeline` with bounded admission feeds replications into `spawn_blocking_drained` or a `scoped_cpu` team.
     - Map `cost_quota` to an event-count budget.
     - On cancel, drain and never publish partial results.
     - Results go to fsqlite, whose `BEGIN CONCURRENT` gives page-level MVCC writers.
  3. **Cancellation protocol for agent episodes.** Request, then drain (finish the current tick and save the final observation), then finalize (write the receipt and release the lease). Do this with checkpoints at tick boundaries.
  4. **Obligations and two-phase channels at the agent boundary:**
     - submit actions as reserve then commit;
     - use `session` reply obligations so a step always produces a response;
     - put leases on episode and session ownership;
     - lift durable obligations, as mining does, for actions that must be acknowledged.
  5. **Capabilities.** Use macaroons with first-party caveats as agent authority, for example "may dispatch subdivision X". Use per-region `CapSet` rows for least authority.
  6. **Spork supervision for the daemon:** AppSpec, rest_for_one for the ledger plus its projections, and one_for_one for sessions.
  7. **Lab runtime to test the daemon, not to be the simulation clock.** Use it for session races, cancellation mid-step, crash at commit, DPOR, chaos and crashpacks, with same-seed digest gates in CI.
  8. **Service surface:** HTTP/2, WebSocket or native gRPC; MCP through fastmcp_rust; broadcast and watch channels to feed frankentui; rate_limit and bulkhead for fairness between agents; priority lanes so interactive steps beat batch work.
  9. **Distributed farms of scenarios** with remote computations, idempotency and leases. This is optional, and its maturity is scoped.
  10. **Pick 0.7.0 and require fastmcp_rust and frankensearch to bump,** enforced by a one-package-id gate.
  
  ## 2. Sibling projects
  
  Methodology:
  - **Rust LOC** counts all `*.rs` lines, excluding `target`, `vendor`, `artifacts`, `.ntm` and `legacy*`. I didn't use the `find | xargs wc -l | tail -1` you suggested: on large trees xargs splits the file list into batches, so `tail -1` shows only the last batch's total.
  - **Tests** counts `*/tests/*.rs` integration-test files only; inline unit tests are not counted.
  - **Pin** is the asupersync dependency.
  
  | Project | Purpose | Ver | Rust LOC | Tests | Pin | Railroad use |
  |---|---|---|---|---|---|---|
  | franken_networkx | NetworkX-compatible graph library (PyO3 + Rust); deterministic tie-break policies | 0.4.1 | 312k | 33 (+~1.1k Py parity) | opt `>=0.3.4,<0.8` | Network topology algorithms (§2.1) |
  | frankengraphdb | Property-graph database: GQL, time-travel (`FOR SYSTEM_TIME AS OF`), branches, DBSP incremental views | 0.0.1 | 1.85M | 1152 | git rev `=0.6.0` | Optional twin store with bitemporal history and scenario branches. README is written "as if" the design were done; FrankenMining kill-gates it unless it shows measured benefit. |
  | frankensqlite | SQLite rewrite with MVCC concurrent writers; FTS5, JSON, R-tree, session extensions | 0.5.1 | 2.20M | 1427 | 0.7.0 | Primary ledger, results store and qualification ledger. API: `fsqlite::Connection::open/execute/query/prepare`. |
  | frankensearch | Two-tier hybrid search (fast embedding, then rerank, plus BM25); `fsfs` CLI | 0.5.0 | 1.26M | 74 | 0.6.2 | Search over operating rules, timetables, bulletins and incident text. API: `TwoTierSearcher`, `open_hybrid`. |
  | frankentui | TUI kernel: Elm-style `update`/`view` runtime, about 70 widgets, charts and sparklines, WASM web backend | 0.11.1 | 1.16M | 316 | opt 0.7.0 | Dispatcher console, string-line charts, agent monitor |
  | frankenscipy | SciPy rewrite with a condition-aware solver portfolio | 0.5.1 | 1.58M | 912 | 0.7.0 | LP/MILP, sparse linear algebra, csgraph, KDTree, ODE integration, statistics (§2.1) |
  | franken_numpy | NumPy rewrite (`fnp-ndarray`, linalg, random, ufunc) | 0.6.0 | 723k | 281 | =0.7.0 | Vectorized train-dynamics arrays; small-matrix oracle |
  | frankenpandas | Pandas rewrite: datetime/period indexes, resample, `merge_asof`, 14+ I/O formats | 0.7.1 | 1.20M | 157 | opt 0.7.0 | Ingesting public datasets (waybill samples, STB, FRA, AAR); KPI analytics |
  | frankentorch | PyTorch rewrite (`ft-autograd`, nn, optim, CPU and Metal kernels) | 0.1.0 | 581k | 26 | 0.7.0 | Policy and forecasting nets. The robotics plan treats it as the CPU trainer and gradient oracle. |
  | frankenjax | JAX transform semantics (jit, grad, vmap, JAXPR IR) | 0.1.0 | 493k | 177 | opt 0.5.0 | Differentiable energy and braking studies (optional) |
  | franken_engine | Native JS/TS runtime for adversarial extension workloads | 0.1.0 | 4.0M (+13M in `artifacts/`) | thousands | feature-gated | Sandbox for untrusted agent-submitted policy scripts |
  | franken_node | Trust-native JS/TS runtime platform | 0.2.0 | 1.55M | 607 | opt 0.7.0 | Same as above, at the platform level |
  | frankenredis | Redis 7.2.4 rewrite (RESP2/3, Sentinel, persistence) | 0.3.0 | 624k | 99 | none | Live pub/sub, sorted-set leaderboards, Streams event feeds |
  | franken_remote | Remote workstation over a tailnet, with HEVC video | 0.1.0 | 654k | 687 | =0.6.2 git | Remote operator access only (low relevance) |
  | frankenmermaid | Mermaid-compatible diagram engine; 18 layouts; SVG, terminal and WASM output; handles 2k–10k-node graphs | 0.6.1 | 394k | 207 | none | Network, process and dependency diagrams in reports. Optional HiGHS backend needs C++. |
  | franken_ocr | CPU OCR and vision-language models (Unlimited-OCR, GOT-OCR2, SmolVLM2, OneChart) | 0.10.0 | 183k | 45 | 0.5.0 | Digitizing scanned track charts, tariffs and forms; chart extraction; VQA on inspection photos |
  | franken_whisper | Pure-Rust Whisper speech recognition with NDJSON robot mode | 0.12.1 | 386k | 42 | =0.5.0 | Transcribing dispatcher and crew radio |
  | franken_threed | Three.js specializer with a Rust/Wasm/WebGPU core | 0.1.0 | 71k | 28 | =0.5.0 | 3D yard and terminal views |
  | franken_drone_geometry_reconstruction | Deterministic drone video to metric digital twin (pose graph, epipolar geometry, evidence ledger) | 0.0.1 | 27k | 1 | none | Bridge, track and right-of-way geometry from flyovers (early) |
  | franken_surveillance_system | Camera sensor fabric: H.264/H.265/MJPEG decode, YOLOX-Nano detector, tracking, MCP | 0.0.1 | 2.22M (+15M `.ntm` copies) | >1k | =0.5.0 / =0.6.2 mixed | Wayside camera inspection, yard and grade-crossing monitoring |
  | franken_lean | Native-Rust Lean 4 toolchain, including `fln-mcp` | 0.0.0 | 1.65M (+4.8M vendor) | 2279 | path (slim profile) | Proofs of interlocking and movement-authority safety invariants |
  | frankensympy | Proof-carrying symbolic mathematics | 0.1.0 | 434k | 390 | path | Deriving train-resistance (Davis) and braking curves; unit and dimension checks |
  | franken_nlp | Single-model (Nanbeige4.2-3B) CPU NLP: extract, NER, classify, judge, redact | 0.1.0 | 474k | 228 | git rev | Contract and tariff extraction; incident-narrative classification |
  | franken_markdown | Markdown to HTML, PDF and WASM (`fmd`) | 0.9.0 | 1.40M | 822 | opt 0.6.2 | Run reports and decision memos |
  | frankenfs | Userspace ext4/btrfs/FAT/NTFS/ZFS with MVCC and RaptorQ repair | 0.2.0 | 1.16M | 176 | 0.7.0 | Low relevance; custody and repair patterns |
  | frankengit | Git-compatible forge for agents, with MCP | 0.0.1 | 1.40M | 1150 | 0.5.0 | Versioning scenarios and policies; handling agent submissions |
  | franken_manim | Rust manim (deterministic 4K rendering) | 0.5.0 | 620k | 325 | git rev | Animated explainers of train movements and string-line replays |
  | frankentts | Qwen3-TTS on CPU | 0.1.12 | 100k | 50 | 0.7.0 | Synthetic radio voice and alerts |
  | franken_agent_detection | Detects coding agents and normalizes their session histories | 0.4.1 | 106k | 52 | opt 0.6.2 | Gym provenance: which agent harness drove a run; ingesting session logs |
  | franken_alignment | Evidence-carrying control of untrusted agents | 0.2.0 | 950k | 1102 | none | Authority and guardrails for agent actions |
  | frankenterm | Terminal multiplexer and agent-swarm platform (flight recorder, MCP) | 0.15.21 | 3.73M | 1206 | =0.6.2 | Operations console; running agent swarms against the gym |
  | franken_doppler_finder | Locates aircraft from audio Doppler and ADS-B | 0.1.0 | 93k | 0 | 0.6.2 | Reusable WGS84/ECEF/ENU, Census gazetteer reverse geocoding, terrain and geoid code |
  | franken_overlap | Textual provenance, approximate alignment, BM25 | 0.1.0 | 58k | 20 | none | Matching tariff and rule texts; tracing where a passage came from |
  | franken_firmware | Replacement Sonos firmware | 0.1.0 | 901k | 200 | git rev | Not relevant; at most embedded wayside-device patterns |
  
  Not on your list but relevant:
  
  | Project | Ver | Rust LOC | Notes |
  |---|---|---|---|
  | `~/projects/fastmcp_rust` | 0.14.0 | 2.35M | MCP server and client framework on asupersync. Crates `fastmcp-{core,protocol,server,client,transport,derive,cli}`; `#[tool]`, `#[resource]` and `#[prompt]` macros; stdio, SSE and WebSocket transports. Official 2026-07-28 conformance: 112 of 115 checks pass with 0 failures. The README still calls the new spec version "under implementation and … unverified". Pinned to `=0.6.2`. |
  | `~/projects/frankensim` | 0.0.1 | 9.6M | `fs-exec` (latency lane on asupersync plus a work-stealing tile lane), `fs-rand` (Philox streams keyed by logical identity, Sobol QMC), `fs-uq` (multilevel Monte Carlo), `fs-race` (e-process racing), `fs-eproc`, `fs-bo`, `fs-dfo` (CMA-ES), `fs-ledger` (on fsqlite), `fs-schedule-e2e` (max-plus makespan). Path dependency on asupersync. |
  | `~/projects/franken_accounting` (FA) | — | 1.19M | Double-entry, bitemporal accounting on fgdb (`fa-journal`, `fa-statements`, `fa-mcp`) for the commercial and capital layers |
  | `~/projects/franken_mining` | 0.1.0 | 576k | Same kind of "company end to end" project; see §2.1 for crates to reuse |
  | `~/projects/dwarf_fortress_mcp` | — | 757k | An MCP control plane for "a delayed, externally changing, partially observed world" (FSS README line 133). The closest existing agent-environment precedent. |
  
  ### 2.1 Specific capability checks
  
  **LP/MIP**
  - `fsci-opt::linprog` (`frankenscipy/crates/fsci-opt/src/linprog.rs:208`): a bounded primal revised simplex plus a Mehrotra interior-point method with crossover. Constraints are dense rows, there is no presolve, and HiGHS is not linked.
  - `fsci-opt::milp` (`lib.rs:1686`): branch-and-bound over linprog relaxations, best-bound order, with gap reporting. Documented as for "small to medium problems". `linear_sum_assignment` (the Hungarian method) is also there.
  - `fmine-lp` (5.2k LOC): restarted PDHG (PDLP) on sparse CSR, a dual bound certified by outward rounding, and MPS read/write. "MILP, QP and decomposition are later slices."
  - `fmine-optimize` (18k LOC): Hochbaum pseudoflow maximum-weight closure on an `i64` CSR graph with an independently checkable certificate, plus TopoSort scheduling.
  - Also: `fs-sos` (an in-house SDP solver) and `fs-truss` (PDHG).
  - **Gap:** nothing can handle MIP at Class I scale (crew pairing, locomotive assignment, blocking plans) without column generation or decomposition built on top.
  
  **Network flow and paths**
  - franken_networkx (`crates/fnx-algorithms/src/`):
    - `network_simplex_int(demands, src, tgt, cap, wt)` in `network_simplex_int.rs:799`: integer min-cost flow on arrays;
    - `preflow_push` (`preflow_push.rs:503`);
    - `max_flow_edmonds_karp`, `minimum_cut_*`;
    - Dijkstra variants: single, multi-source, bidirectional;
    - Bellman-Ford, including `_indexed` variants;
    - `shortest_simple_paths` (k-shortest, `lib.rs:33725`);
    - minimum spanning trees, max/min weight matching, arborescences.
    - Public graphs are string-keyed (`&str`), but CSR snapshots (`DiCsr`) and indexed variants exist.
  - `fsci-sparse` csgraph: `dijkstra`, `bellman_ford`, `johnson`, `floyd_warshall`, `maximum_flow`, `min_weight_full_bipartite_matching`, `minimum_spanning_tree`, `connected_components`.
  
  **Sparse linear algebra**
  - `fsci-sparse` (`src/linalg.rs`): CSR, CSC and COO formats, `spsolve`, `splu`, `spilu`, `cg`, `gmres`, `bicgstab`, `cgs`, `lsqr` and preconditioned variants.
  - `fmine-lp` also has a CSR matrix.
  
  **Geospatial**
  - `fsqlite-ext-rtree`: R-tree and geopoly (6k LOC).
  - `fsci-spatial`: `KDTree`, `ConvexHull`, `Delaunay`, `Voronoi`, distance functions.
  - `fmine-crs`: Snyder UTM forward and inverse, Helmert transforms, local-grid solver.
  - `fdop-types::geo`: WGS84 constants, geodetic↔ECEF, ENU.
  - `fdop-geo`: Census gazetteer reverse geocoding.
  - **Gap:** no PROJ/EPSG catalog, Albers or Lambert projections, in-memory R-tree crate, or shapefile/GeoJSON stack.
  
  **Time-series storage**
  - No dedicated time-series database. Patterns to borrow:
    - FrankenMining's §26.8 telemetry segment log ("Transitions are facts; samples are evidence"): columnar segments sealed every 250 ms, continuity receipts when data is downsampled;
    - fgdb time-travel queries;
    - frankenpandas `resample`;
    - frankenredis Streams.
  
  **MCP server framework**
  - fastmcp_rust is the framework.
  - Existing MCP servers to learn from: `fln-mcp`, `frankenterm-core-mcp`, `fa-mcp`, and MCP surfaces in frankengit and FSS.
  
  **TUI framework**
  - frankentui, with `ftui-runtime`, `ftui-widgets`, `ftui-extras` (charts) and `ftui-web` (WASM). frankensearch also has a TUI built on it.
  
  **Computer vision for inspection imagery**
  - FSS: codecs, a model IR, a scalar executor, YOLOX-Nano on COCO-80 and tracking.
  - franken_ocr: document OCR and vision-language models.
  - FDGR: structure from motion, early.
  - **Gap:** no rail-specific models (rail and tie defects, wheel profiles, car-ID OCR). They would need training, for example with frankentorch.
  
  Reusable FrankenMining crates:
  - `fmine-units`: phantom-typed quantities and `Money`.
  - `fmine-time`: shift calendars.
  - `fmine-numerics`: CVaR, EVPI/EVSI, tropical (max-plus) schedule algebra.
  - `fmine-decide`: DecisionCard and value-of-information ranking.
  - `fmine-calib`: frozen forecast ledger and proper scoring rules.
  - `fmine-capital`, `fmine-ledger` (MMR proofs), `fmine-lab`, `fmine-service` (daemon composition).
  - `fmine-gen`: synthetic mines generated with sealed truth and a scoring harness (BD-127, plan line 8118). This is a ready-made pattern for synthetic railroads.
  
  ## 3. The gym concept
  
  ### 3.1 FrankenRobotics (`~/projects/franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md`, 37,181 lines)
  
  The design lives in §23 "Cortex: the gym" (L12370), §24 "Arena" (L13280), §35 "Numerics and determinism" (L24065) and §39 "The ten-fold test" (L25741). The implemented crates today are `frob-*` (224k LOC); `frob-learn` and `frob-arena` are still plan only. One premise up front: "FrankenSim does not contain what a gym needs" (L648).
  
  **Environment API and episodes**
  - `VecEnv` has `reset(mask, seeds, cx)`, `step(actions, cx)`, `snapshot(worlds)` and `restore(snapshot)` over device-resident views (L12406+).
  - `StepView` carries `obs`, `reward`, `dt_sim`, `terminated`, `truncated`, `invalid`, `needs_reset`, `applied_action`, `final_obs` and `info`.
  - ADR-CORTEX-01 (L12396): "Explicit reset is the default, and the final observation of every ended world is preserved in every mode."
  - E-3 (L12445): "Termination and truncation are different facts." E-4: invalid physics is "a study error, not a transition" and gets zero weight.
  - E-5: a non-finite action is refused "before any state is mutated".
  - Refusals have codes with ranked repairs, for example FROB-REF-521: stepping an ended world.
  
  **Observation and action spaces**
  - E-6: every channel is typed with shape, dtype, unit, frame, validity mask and sample age. Normalization is versioned, and clipping is disclosed.
  - E-8 (L12460): channels are classed `actor`, `critic-only` or `evaluation-only`. "A read outside it is refused."
  - E-9 (L12462): a causality test perturbs future, hidden quantities one at a time.
  - Tasks are declarative data (`.ftask`): observation, action, reward, termination, randomization, curriculum and reset terms, each with units (§23.5).
  
  **Reward and scoring**
  - "Physical discounting" (L12477): γ(Δt) = exp(−β·Δt).
  - "Time-aware rewards" (L12483): running terms are rates integrated over simulated time, event terms count once per event identity, and terminal terms count once. The plan's own counterexample: a per-step penalty gives 500 vs 1,000 at 50 vs 100 Hz.
  - ADR-ARENA-01 (L13310): "Requirements decide acceptance; reward terms train." Requirements are bounded-time temporal-logic predicates with margins made dimensionless by declared scales. Past-time operators can run online; future-time operators are evaluated only offline (FROB-REF-554).
  
  **Determinism and seeds**
  - Five determinism classes: D0 exact, D1 bitwise across backends, D2 bitwise per backend, D3 tolerance, D4 unspecified (L24083+).
  - "The weakest input wins"; a class is "never raised by relabeling."
  - `fast-training` runs are D4: "No number observed during such a run … is evidence" (L24127).
  - INV-NUM-03 (L24192): a world's trajectory doesn't depend on its batch, slot or co-tenant worlds, which implies padding-neutrality rules and no batch normalizers.
  - Randomness is addressed by `(WorldAddr, step, stream_id)` on Philox (L24298). Streams are registered and "keyed by the physical entity they perturb", which makes common random numbers free.
  - Pairing and attribution require D2 replay.
  
  **Curricula**
  - L12531: "Curriculum | A schedule over training distributions only | Evaluation episodes are fixed and never chosen by a curriculum."
  - Randomization must trace to uncertainty "cards" (L12855). Ranges beyond a card are labeled `beyond-card`.
  
  **Anti-reward-hacking**
  - §23.16 (L12872): before a result is reported, it is re-evaluated under perturbations that shouldn't matter. Each produces a flag: `dt-sensitive`, `tier-sensitive`, `parameter-sensitive`, `law-sensitive`, `tolerance-sensitive`, `stiffness-sensitive`, `rate-sensitive`, `mirror-asymmetric`, `leak-sensitive`, `energy-created`.
  - Rank robustness of finalists: a ranking that flips under a model variant is `model-conditional` and cannot be promoted (L12901).
  - §24.20 "Foil bodies" (L14105): deliberately over-capable or degenerate agents probe whether a task can be won by a loophole. A quality-diversity search hunts for cheap behaviors that satisfy the predicate.
  - ADR-CORTEX-08: training gates need negative controls (zero-weight, random, shuffled-label).
  
  **Benchmarks and leaderboards**
  - §23.17 (L12919–12925): "Pairing needs determinism", "Matched compute", "Fixed evaluation episodes", "Holdout retirement". At least 5 seeds, interquartile mean with a stratified bootstrap interval, and e-process pairwise comparisons.
  - The blinded qualification lane (L13873): an e-process "does nothing about an agent that submits fifty candidates to the same held-out scenes until one passes." The fix:
    - each request is committed before any confirmation world exists;
    - request i spends α_i = α/[i·(i+1)] (L13890), and the index advances even for inconclusive requests;
    - confirmation worlds are fresh sealed clusters, and an agent "cannot reset its index by opening another" campaign;
    - the agent receives "a receipt and nothing else".
  - §39: a three-party tournament, "builders / rival advocates / adjudicator" (L25761), with a sealed mission suite and outcome rules written before any measurement.
  - §23.18: an optional Gymnasium adapter (five-result step contract) lets rival Python learning stacks drive the environment. It runs across a process boundary so the core never links Python, and adapter-driven and native episodes must have equal D2 digests.
  
  **Sim-to-real**
  - §30 "Ground": every report prints `reality: no-claim` until real data is admitted (L20187), because "agreement between tiers cannot reveal a wrong card."
  - Reports print the share of model inputs whose provenance is `generic` or `assumed`.
  - A ten-step procedure covers identification, Bayesian card updates, frozen predictions, sealed trials, conformal bands and drift monitoring.
  
  ### 3.2 FrankenNLP (`~/projects/franken_nlp/COMPREHENSIVE_PLAN_FOR_FRANKEN_NLP.md`, 1,488 lines)
  
  The plan has a single "gym" match, at L231: a reported benchmark score ("Claw-Gym 65.0"). It defines no gym. What does transfer is its evaluation discipline:
  - **Named numerics profiles (L106–115).** Every result names one profile (`hf-bf16-eager`, `diagnostic-f32`, `strict-quantized-vN`, `fast-vN`). "'Deterministic' never silently means cross-ISA floating-point bit identity."
  - **Evaluation data discipline (L1158).** "Kernel parity proves faithful execution, not useful tasks." Datasets are registered with license, digest, disjoint dev/calibration/test splits and contamination risk.
  - **Adversarial fixtures (L1170).** Matched clean and adversarial fixtures are required, and "content-injection resistance is only an empirical per-task attack-success metric."
  - **Scorecards (L1171–1173).** Every scorecard states the model recipe, mode, prompt hash and dataset version. "A user scorecard is never promoted into a universal project claim." `qualify` does paired candidate-vs-active replay with receipts.
  
  ### 3.3 What carries over to the railroad gym
  - A `VecEnv` over many railroad worlds, with explicit reset, `final_obs`, and termination kept separate from truncation (a mission deadline vs an episode cap).
  - Typed observation channels with access classes. For example, true car locations would be `evaluation-only`, while the agent sees AEI and EDI reports with their age.
  - Rewards as dollar or ton-mile rates integrated over simulated time.
  - Acceptance by service-plan requirements (dwell, trip-plan compliance, safety) rather than by return.
  - Address-keyed RNG on `(scenario, entity, stream)`.
  - D-classes recorded on every result.
  - Exploitation detectors: tick halving, dispatch-rule variants, and conservation audits for cars, crews and fuel.
  - Foil agents, such as an omniscient dispatcher or a "never move trains" agent.
  - A blinded qualification lane with α-spending and sealed scenario families.
  - `reality: no-claim` until the twin is calibrated against real operating data.
  - Following FrankenMining's `fmine-gen` precedent: synthetic railroads generated with sealed truth.
agentId: a6a1e97b41fa2218a (use SendMessage with to: 'a6a1e97b41fa2218a', summary: '<5-10 word recap>' to continue this agent)
<usage>subagent_tokens: 286873
tool_uses: 78
duration_ms: 932240</usage>