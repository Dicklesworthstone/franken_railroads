# franken-railroads.com

A static site built with Bun and served by a Cloudflare Worker. It has no npm dependencies.

```sh
bun run build    # writes out/ and checks links, ids and share pictures
bun run serve    # http://127.0.0.1:8791
bun run deploy   # builds, then publishes with wrangler
```

## Where things are

- `src/home.ts` is the top and bottom of the page. Each of the seven chapters is one file in `src/chapter/`, with its copy, figures and share card. `src/parts.ts` has the shared pieces: section, figure, tabs, stat tiles.
- `src/client/` has one file per live figure. A figure's code loads when the reader comes near it.
- `src/facts.ts` reads the numbers used in the copy from the recorded runs and stops the build if one no longer matches.
- `static/site.css` covers the header, search box and buttons. `static/home.css` covers the page and `static/live.css` the figures that run the engine; the build joins those two. `static/twin.css` covers the 3D stage.

## The engine

Most figures run the project’s Rust commands. `engine/` links the `xtask` sources into a `wasm32-wasip1` program. Its build script and the checked-in `engine/dist/frr.wasm` identify the engine used by this site. The proof chapter pairs it with a native `xtask` from the same revision. The ordinary site build uses the saved recording, Python 3 and Bun. It needs no Rust compiler or live service.

### What the proof chapter compares

`scripts/proof-inventory.py` reads the ordered, reviewed examples in `../e2e/lib/readme_commands.py` and checks them against the repository README. The inventory preserves repeats, continued lines, helper expansions and both runs of a loop. Only reviewed literal argument vectors reach the executable. A new or changed example needs review in the shared inventory first.

Each full comparison checks the exit, the SHA-256 and length of both output streams and every named file. Crew duty and yard capacity have specific expected diagnostics. A resumed run consumes its own earlier verified checkpoint. The browser runs these synthetic examples locally. The playground checks the unedited baseline and reports edited results separately.

The page counts README occurrences and comparisons separately. One tile can show what the command prints with its file flags removed. It never checks those files or earns credit for the full command. A full tile can coexist with this shorter version. Additional seeds and editing examples are supplemental. Native batch work, its dependent checkpoints and unsupported flags are listed with reasons. Replaying one build does not establish agreement across CPU architectures or a current test or mutation total.

Select a tile to inspect the command and its hashes. Use the arrow keys to move between tiles. After a failed download or worker error, press **Run comparisons** or **Run** in the editor. Both panels can share the retry. The build checks the inputs and serves versioned assets. The page verifies the recording and engine bytes and checks the worker version before accepting a result.

### Reproduce or update the recording

`data/recorded/parity.json` records the native build command, target, executable checksum, Wasm checksum, engine revision, recorder inputs and any changes relative to its base revision. To repeat the check, point `XTASK_BIN` at that exact native executable. To record a reviewed new pair, first compare the native and Wasm sources, update the engine revision and digest together in `scripts/proof-recording.ts` and identify the native build independently. Keep the old recording until the new one passes.

```sh
# From web/, with XTASK_BIN set to an absolute path
bun scripts/parity.ts engine/dist/frr.wasm "$XTASK_BIN"
bun test test/parity.test.ts

# To produce a candidate, set FRR_NATIVE_REVISION, FRR_NATIVE_SHA256 and
# FRR_NATIVE_BUILD from the matching build and choose a fresh CANDIDATE path.
bun scripts/record-parity.ts "$XTASK_BIN" "$CANDIDATE"
bun scripts/parity.ts engine/dist/frr.wasm "$XTASK_BIN" "$CANDIDATE"
```

`../e2e/web_proof_coverage.sh` uses `FRR_HARNESS_BIN`, `XTASK_BIN`, `FRR_PLAYWRIGHT_CORE` (path to Playwright Core) and Chrome or `FRR_CHROMIUM` (path to Chromium). It builds the site in the run directory using the local simulator page, serves it on loopback and blocks external requests. It checks the real pair, changes one input, injects a different refusal and a changed checkpoint, and tests retries on desktop and at 390 px with reduced motion. For a separate negative run, set `E2E_PLANT` to `drop_batch`, `promote_projection`, `missing_input`, `wrong_reason`, `changed_checkpoint`, `cached_rejection`, `late_answer` or `stuck_busy`. Each control must produce a validated unmet result at its intended step.

- `src/client/engine.ts` shares the work among up to six threads. Each command is one run of the program with its own files in memory, supplied by `wasi.ts`.
- `src/client/plan.ts` turns the levers into a scenario file.
- `src/client/rails.ts` finds each railroad's route in `media/rails.json`, a reduced federal rail map from `scripts/rail_graph.py`. `replay-corridor` then runs the train over it.
- `src/play.ts` lists the playground's scenarios and suggested edits.

## The 3D stage

The first chapter is a live 3D train. `src/stage/` draws it with plain three.js and solves it in a worker with the simulator's own code from `tools/public_rail/`.

- `scenes.ts` lists the six experiments: their settings, camera shots, and the sentence each opens with. `charts.ts` draws the chart that is also the timeline.
- `solve.ts` runs a trial or a whole trip. `worker.ts` is the thread around it.
- `world.ts` is the ground and track, `train.ts` the vehicles, `look.ts` the x-ray materials, `rig.ts` the camera, `view.ts` the two passes either side of the divider, and `app.ts` the controls. `view.ts` also drops detail or resolution on a machine that can't keep up.
- `curve.ts` smooths the surveyed line into one a train can take. `horizon.ts` and `relief.ts` draw the mountains, `haze.ts` the air in front of them, and `bore.ts` the dark inside the tunnels.
- `teeth.ts`, `tooth_solver.ts`, `hanger.ts` and `rollers.ts` colour the final drive by what FrankenSim says it carries.
- `data/stage/line.json` and `ground.bin` hold the line, the vehicles and the ground. `scripts/stage_data.ts` takes them from the simulator, and the build cuts the ground into tiles. The tile called `far` is the mountains, from `far.bin`.
- three.js comes from a local checkout, named in `src/three.ts`. Set `THREE` to the root of a three.js checkout containing `build/three.module.js`.

```sh
bun scripts/stage_check.ts              # solves every combination of settings; name a scene to check one
bun scripts/ground_check.ts             # the drawn line and ground against the survey, for all 112 km
bun scripts/hanger_check.ts             # the forces on the traction motor's bearings and nose
node ../tools/public_rail/test_flora.cjs   # each plant's size, shape and cost
node ../tools/public_rail/test_hose.cjs    # the hoses' equilibrium
node scripts/stage_stills.mjs <url>     # takes the tab pictures, the poster and the share card's locomotive
node scripts/hero_film.mjs <url> <new .mkv>   # films the train behind the headline; --cut makes the web copy
```

`stage_check.ts` fails if the solver refuses a setting, or if a scene's opening sentence, the size on its tab or the times on the brake question's card differ from the result. Run it after `tools/public_rail/` changes.

Casting the train's parts takes the page several seconds. `data/stage/kits.bin.gz` holds the slowest parts already cast, plus every part's simplified versions, and `src/stage/kits.ts` reads it. The build uses the file only if it was cast from the current code: the train's modules, every module they reach, and three.js. Otherwise it warns, and the page casts the parts itself. After changing any of that code, serve a build and bake the file again:

```sh
node scripts/kit_bake.mjs http://127.0.0.1:8791/   # opens every scene and setting, then writes data/stage/kits.bin.gz
```

### The models

The stage and the simulator draw the same models, from `tools/public_rail/`. Nothing is downloaded: each part is built from its dimensions when the page loads, and the file that builds it names their sources and says what was scaled from photographs or drawn to fit.

- `casting.js` makes cast steel. Shapes are distance fields joined with fillets, then meshed and thinned. `solids.js` and `forge.js` have the turned, pressed and welded parts, the paint and the weathering.
- `running.js` has the trucks, wheels and tread brakes; `drive.js` the traction motor, gears and axle springs; `couplers.js` the couplers; `rigging.js` the cars' brake linkage and `loco_brake.js` the locomotive's; `hose.js` and `lines.js` the air hoses and the jumper cable. `cars.js` and `locomotive.js` have the bodies.
- `flora.js` grows the plants by species, and `planting.js` says which stand where by height, slope and dryness. `track.js`, `soil.js`, `strewn.js` and `meadow.js` are the ground by the train; `grading.js` and `earthworks.js` the cuttings, banks and tunnels; `sky.js` and `daylight.js` the light.
- The simulator's own scenes use `land.js` for the surveyed corridor, `vale.js`, `shortline.js`, `yards.js` and `site.js` for the invented Shortline, and `turns.js` to let several scenes share a page.

Files that a worker or a plain script imports must not touch the DOM: `casting.js`, `pile.js`, `planting.js`, `grading.js`, `hose.js`, `loco_brake.js`, `final_drive.js`, `sky.js` and `vale.js`.

### FrankenSim in the browser

`machines/` is a small Rust crate that compiles three FrankenSim models to WebAssembly for the stage: the contact between the final drive's gear teeth, the stress inside the teeth, and how a tapered roller bearing's load is shared by its rollers. The gears' outlines, in `tools/public_rail/gear_teeth.json`, are cut by the same crate. The rest of the motion comes from the JavaScript solvers in `tools/public_rail/`, which are reductions of FrankenSim laws; the hoses have a solver of their own.

```sh
machines/build.sh               # needs ../../frankensim; writes machines/dist, which is committed
node machines/bake.mjs          # cuts the teeth again, for new tooth counts or a new module
```

It's a workspace of its own because no `frr-*` crate may depend on FrankenSim (`docs/adr/ADR-TBA-frankensim-dependency-verdict.md`).

## Where the numbers come from

| Data | Made by |
| --- | --- |
| `data/normal-crew.json`, `data/held-crew.json` | `data/export-sheets.sh` |
| `data/recorded/{journey,comparison,empties,refusals}.json` | `data/record-runs.py`, from the plans in `data/plans/` |
| `data/recorded/forces.json` | `data/record-forces.cjs` |
| `data/recorded/{cutaway,profile}.json` | `scripts/cutaway_readings.py` |
| `data/recorded/speeds.json` | `scripts/weekly_speed.py` |
| `media/net-*.webp` | `scripts/network_layers.py` |
| `media/dusk.*`, `data/stills/dusk.jpg` | `scripts/hero_film.mjs` |
| `media/scene-*.webp`, `data/stills/twin-*.png` | `scripts/stage_stills.mjs` |
| `data/stills/geared.jpg`, `data/stills/readings.json` | `scripts/simulator_still.mjs`, from the pinned simulator |
| `data/stage/far.bin` | `scripts/far_ground.py`, from the archived USGS heights |
| `data/stage/tunnels.json` | `scripts/tunnels.ts`, from the ground and the line |

The meet figure and the 3D stage import `tools/public_rail/` directly, so they use the 3D simulator's own sheet reader and solvers. Results that a figure doesn't compute are typed from the project README; when one changes there, search `src/chapter/` for the old value.

## The national twin

Open `/simulator/` to explore the 235,703 US links in the federal North American
Rail Network file. Pick a railroad and a report week. The six largest railroads
file these weekly EP 724 observations with the Surface Transportation Board.
Open **How it works** to see the assumptions about train sizes, destinations
and departure times. The map shows simulated movements. The reports give no
train positions or authority to operate.

The CPKC report changes on May 14, 2025. Through May 7, the speed chart and
headline use the unweighted mean of available CP and KCS system readings.
The cars on line figure adds their published counts. On May 7 those were
24,961 and 30,263, for a sum of 55,224. A car could appear in both reports.
From May 14 onward the chart and counts use CPKC's single report. The line
breaks when the reporters change or data is missing. Expand the categories
to distinguish a published zero from an absent observation. The map keeps
the published hundredths when adding readings and rounds the result for
display. For example, the June 15, 2022 mean of 25.55 mph shows as 25.6.

In `src/national/`, `map.ts` draws the WebGL2 map, `ops.ts` turns the reports into
trips and `report.ts` renders their source readings and chart. `app.ts` ties the
selected week to the visible trains and report. The WebAssembly engine runs
`replay-corridor` once for each eligible route and active train type. Repeated
departures reuse that clock. Changing weeks clears old results immediately.
On a phone, watch the progress beside the clock while a panel is open.
On short landscape screens, zoom and Fit stay to the left of the report.

The app checks the week labels and reporter columns against the edition it
was built with. If a file is incomplete, **Retry reports** reloads the local
inputs without leaving the map. **Retry trips** restarts a failed replay for
the selected week. Each download and each dispatched trip has a one-minute
timeout. Timing the whole week can take several minutes.

The data comes from the public-data drive, read only:

```sh
python3 -I scripts/national_data.py <atlas/rail.sqlite> <service/service.sqlite> data/national
python3 -I scripts/national_routes.py data/national   # each railroad's route between its reporting terminals
```

`lines.bin.gz` (2.3 MB) is what the map draws first. `facts.bin.gz` holds the link and node numbers, miles, subdivisions and yards. `tiles/` holds full shapes in 200 km squares for close zoom. `service.json` holds 505 weeks of reports, and `terminals.json` places each named terminal on the railroad's own yard tracks.

### Ride a simulated train

Click a moving train to board at the map clock, or choose **Ride a train in 3D** for
the one nearest the map centre. To see the mountains, choose **Donner Pass** or
**Marias Pass** in the scenic menu and press **Ride in 3D**. These six stops replay
a passage through that point in the selected week. The map starts timing those
trips early so you can board while the rest of the week runs. Each train still needs
its own completed `replay-corridor` result.

The map clock pauses while the ride is open. Use the four camera buttons or drag to orbit.
In **Chase** or **Above**, **Along the train** selects a vehicle. The arrow keys move one
vehicle at a time. On departure, cars appear as they enter the mapped route. **Cab** stays
with the lead engine and **Lineside** watches the train pass.
**Pause** holds the scene. **Route** seeks within
the local section, from up to two kilometres behind where you boarded to as far as 26 km
ahead. **Replay** returns to the start of that section. Escape, Back and **Back to the map**
work while loading too. They restore the map's prior play setting on a visible page.
If another trip fails while you ride, the map stays paused and focus moves to
**Retry trips**. Press Enter to retry the selected week at the same map time.

**Fast** opens with a moving train, shadows and terrain. The ground refines as the
local tiles arrive. **High** and **Ultra** add more expensive lighting and image effects
on supported hardware. When the sun is low the ride opens in **Daylight**, using the
sun at 2 pm. Switch to **Trip light** for the modeled local sun. The lighting choice
leaves the trip clock and train position alone.

**Details** shows the modeled speed, location and terrain fit. **Fine elevation** means
there is enough height data to fit the rail at the lead engine. Grade needs support
20 metres on each side as well. **Regional relief** can draw the landscape without
supplying a numeric rail elevation. Unsupported ground can be interpolated for drawing
and stays unavailable in the readout. Photo coverage follows the camera's subject.
When full track shapes are slow or missing, the ride uses the simplified line from
the same map and says so in **Details**. Reopening the ride tries full detail again.
The panel identifies system-wide speed estimates and assumed track counts. The
trains, equipment, rail profile, vegetation and light are modeled. The weekly reports
give no live positions.

### Where the ground comes from

The map and rides share [Mapzen Terrain Tiles](https://registry.opendata.aws/terrain-tiles/).
The site serves a shaded overview and requests individual elevation grids as the train
moves. The 398 regional grids cover the full shapes of 616 service routes and a 24 km
viewing margin. A route can still cross a masked pixel. The six scenic locations add
108 finer grids and 108 photographs from [The National Map](https://basemap.nationalmap.gov/).
Beyond these areas the browser can request additional Terrarium heights and USGS
photographs. Boarding works with those services blocked.

`data/national/relief/sources.json` records the source URLs, retrieval dates,
attribution, checksums, units and masked pixel counts. The build checks the route
and shape editions and hashes every published tile. `scripts/terrain_inventory.py`
defines the dated acquisition list. The site build and tests use saved data only.
To reproduce the derivatives, set `CAPTURE` to the preserved directory containing
`inventory.json`, `captures.jsonl` and the originals. Use NumPy, Pillow and fresh output
directories on the build drive. The rolling stock comes from the stage models and
requires `FRR_CHROMIUM` and `FRR_PLAYWRIGHT_CORE` as below.

```sh
# From web/
out="$(mktemp -d "$BUILD_SSD/scratch/ride.XXXXXXXX")"
python3 -IB scripts/terrain_pack.py "$CAPTURE" "$out/relief"
diff -qr data/national/relief "$out/relief"
bun scripts/ride_models.ts "$out/ride"
diff -qr data/ride "$out/ride"
```

### Checking the ride

From `web/`, run `bun test test/` and `python3 -IB test/test_terrain.py`. For the
loopback browser checks set `FRR_HARNESS_BIN`, `FRR_CHROMIUM` and `FRR_PLAYWRIGHT_CORE`
to the local runner executable, Chrome executable and Playwright Core directory.
Use Node 22 or later and Chrome with WebGPU and WebGL2. Run the following at the
repository root with a fresh output path. The recovery script withholds local layers
to test ground gaps, known Terrarium images and the full train builder. Run separately
with `E2E_PLANT=missing_as_zero` to require a failure at `test_ground_coverage`.

```sh
out="$(mktemp -d "$BUILD_SSD/scratch/ride-check.XXXXXXXX")"
E2E_RUN_DIR="$out/recovery" bash e2e/web_ride_recovery.sh
site="$out/recovery/load_national_ride/site"
for mode in matched default early scenic phone faults weeks shapes travel entry entry-stage; do
  node web/scripts/relief-browser.cjs "$mode" "$site" "$out/$mode" || break
done
```

The companion checks the same built site with off-site requests stalled and blocked.
`matched` uses 2 pm lighting for comparison with `before` on a saved pre-change build.
`default` checks the ordinary opening and light switch. Both wait for the full week,
then board the same Iowa train twice in one tab. `events.jsonl` separates the opening
map, first moving train, completed week, first GPU draw with controls and later terrain
detail. `early` checks a CN train on regional terrain alone. It and the `scenic`
and `phone` runs board before the week finishes. `faults` withholds, swaps
and delays elevation grids and cancels a ride. Each run saves screenshots, hashes
and browser observations in its own directory.

`weeks` changes the selected report while the kernel is busy and follows an
intermodal train's rear engine. `shapes` tests a failed map zoom and a delayed
track download. `travel` seeks past the edge of the Iowa detail while an external
request is stalled. Its checkerboard photos exercise the cache only. `entry`
rewinds and advances a departing train at North Platte. `entry-stage` repeats
that journey with the full train builder by withholding a model pack.

For comparable timings, set `BEFORE` to a preserved build from before the
change, with the same map data and WebAssembly engine. Run `before` under the
same conditions as `matched`. The two separate `service` runs observe actual
worker messages, including each scenario and its full output.
They compare the 2,990 pairs by content, ignoring worker order and host timing.

```sh
node web/scripts/relief-browser.cjs before "$BEFORE" "$out/before"
node web/scripts/relief-browser.cjs service "$BEFORE" "$out/prior-week"
node web/scripts/relief-browser.cjs service "$site" "$out/current-week" "$out/prior-week/service.json"
```

## The 3D train simulator

The one-train simulator is at `/simulator/train/`. The site build pins the **BDX-0109 Standalone** viewer, 26,153,114 bytes.
Saved links such as `/simulator/#brakes` still open the corresponding viewer
controls. The map recognizes the 14 named train views in `src/portal.ts`
before it fetches track or service data. It keeps query parameters, leaves
other fragments on the map and reserves `#ride` for its own train rides.
The prepared drives still have BDX-0106, which the
[drive installation guide](../README.md#which-simulator-page-should-i-keep)
describes. The home page's **Follow car 7** link opens
`/simulator/train/#freight`. [Through freight](../README.md#will-the-car-reach-the-mill)
replays saved Rust runs in the viewer. The site's command playground
uses the separate WebAssembly engine.

`src/build.ts` checks the input page's SHA-256
(`8bba5cce78e6cb285e9bbf8eda532975bbc03f8d7f27acb786a030e5fd73b4a5`)
and checks its edition against `data/stage/line.json`. The site inserts
share tags and a hash navigation listener after the title, so the served
HTML has a different file hash.
The default input is the Git-ignored `data/simulator.html`. To check a
build against [another verified copy](../README.md#inspect-the-train), use a
fresh output folder.

```sh
export SIMULATOR="$FRR_TWIN/index.html"
export OUT_DIR="$(mktemp -d "$BUILD_SSD/scratch/rail-site.XXXXXXXX")"
bun run build
bun scripts/stage_check.ts
node ../tools/public_rail/test_through_web.cjs
```

The last command serves the build on loopback and opens all six home links,
both simulator pages and all 14 named views from both paths in Chromium.
It checks the stage data and every simulator byte outside the pinned
insertion. It follows car 7 from a missed connection to a
mill arrival with extra capacity and a second Junction team. Set
`FRR_PLAYWRIGHT_CORE` and `FRR_CHROMIUM` for nondefault paths.

For the complete route and weekly report checks use the browser and runner
settings in [Checking the ride](#checking-the-ride), plus `b3sum`, the installed
native `xtask` from the same sources as the WebAssembly engine, and read-only
access to the two source databases. From the repository root run

```sh
export FRR_PUBLIC=/Volumes/USBNVME16TB/franken_railroads/public-2026-12-20
export FRR_NATIVE="$PWD/target/debug/xtask"
python3 -IB e2e/lib/test_web_artifacts.py
out="$(mktemp -d "$BUILD_SSD/scratch/rail-routes.XXXXXXXX")"
E2E_RUN_DIR="$out/routes" bash e2e/web_simulator_routes.sh
E2E_RUN_DIR="$out/negative" E2E_PLANT=wrong_cars bash e2e/web_simulator_routes.sh
```

The Python tests check the replay reader with small fixtures. The unplanted
browser run should exit 0. The planted run should exit 2 with exactly one
difference at `compare_charts`, field `pair.online`. Exit 3 means a runner
fault. The checks rebuild the 250 national files in scratch, compare four
full weeks and replay a real input for each active railroad and train type
on the default week. Set `FRR_NATIVE_BUILD` to the known build options when
available. The run records binary hashes and available dependency files.
Retain the original build records to establish common source provenance.

For an upgrade, verify the new standalone pair first. Preserve the previous
local input and output outside the served tree, for example under
`.archive/<edition>-<build-id>/`. Point `data/simulator.html` at the verified
copy before running `bun scripts/stage_data.ts`. That extractor reads the
local file even when `SIMULATOR` is set. Review the extracted line and
ground, update the pin and run the checks above. The page has to stay
under Cloudflare's 25 MiB for one file; BDX-0109 is 60 KB short of it.
Retake its share picture with `node scripts/simulator_still.mjs`. Open each cutaway to
check its link and numbers. Publishing the site is a separate step.

## Share pictures

The home page, both simulators and each chapter have a 1200x630 picture and
a 1200x600 one for X. `scripts/share.ts` photographs the built map for
`network` and live figures for the chapter headlines. The 3D chapter's card
uses a still from `scripts/stage_stills.mjs`, the `train` card uses
`scripts/simulator_still.mjs` and the home page uses the first frame of its film.

```sh
bun run build && bun run serve &
bun scripts/share.ts            # or name some: bun scripts/share.ts meet data
bun run build                   # picks up the new pictures and their hashes
```

It needs `playwright-core` and a Chromium; `PLAYWRIGHT` and `CHROME` say where they are.
