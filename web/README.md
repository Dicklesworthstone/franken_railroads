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

Most figures run the project's own commands. `engine/` compiles the `xtask` command sources, which it reaches by symlink, to `engine/dist/frr.wasm` for `wasm32-wasip1`. After those sources change, rebuild it and check it against the native program:

```sh
engine/build.sh
bun scripts/record-parity.ts    # hashes the documented commands' native output
bun scripts/parity.ts           # runs them in the WebAssembly engine and compares every byte
```

- `src/client/engine.ts` shares the work among up to six threads. Each command is one run of the program with its own files in memory, supplied by `wasi.ts`.
- `src/client/plan.ts` turns the levers into a scenario file.
- `src/client/rails.ts` finds each railroad's route in `media/rails.json`, a reduced federal rail map from `scripts/rail_graph.py`. `replay-corridor` then runs the train over it.
- `src/play.ts` lists the playground's scenarios and suggested edits.

## The 3D stage

The first chapter is a live 3D train. `src/stage/` draws it with plain three.js and solves it in a worker with the simulator's own code from `tools/public_rail/`.

- `scenes.ts` lists the six experiments: their settings, camera shots, and the sentence each opens with. `charts.ts` draws the chart that is also the timeline.
- `solve.ts` runs a trial or a whole trip. `worker.ts` is the thread around it.
- `world.ts` is the ground and track, `train.ts` the vehicles, `look.ts` the x-ray materials, `rig.ts` the camera, `view.ts` the two passes either side of the divider, and `app.ts` the controls.
- `data/stage/line.json` and `ground.bin` hold the line, the vehicles and the ground. `scripts/stage_data.ts` takes them from the simulator, and the build cuts the ground into tiles.
- three.js comes from a local checkout, named in `src/three.ts`. Set `THREE` to the root of a three.js checkout containing `build/three.module.js`.

```sh
bun scripts/stage_check.ts              # solves every combination of settings; name a scene to check one
node scripts/stage_stills.mjs <url>     # takes the tab pictures, the poster and the share card's locomotive
```

`stage_check.ts` fails if the solver refuses a setting, or if a scene's opening sentence, the size on its tab or the times on the brake question's card differ from the result. Run it after `tools/public_rail/` changes.

## Where the numbers come from

| Data | Made by |
| --- | --- |
| `data/normal-crew.json`, `data/held-crew.json` | `data/export-sheets.sh` |
| `data/recorded/{journey,comparison,empties,refusals}.json` | `data/record-runs.py`, from the plans in `data/plans/` |
| `data/recorded/forces.json` | `data/record-forces.cjs` |
| `data/recorded/{cutaway,profile}.json` | `scripts/cutaway_readings.py` |
| `data/recorded/speeds.json` | `scripts/weekly_speed.py` |
| `media/net-*.webp` | `scripts/network_layers.py` |
| `media/dusk.*`, `media/cut-*.webp`, `data/stills/` | frames from `scripts/film_scene.mjs` |

The meet figure and the 3D stage import `tools/public_rail/` directly, so they use the 3D simulator's own sheet reader and solvers. Results that a figure doesn't compute are typed from the project README; when one changes there, search `src/chapter/` for the old value.

## The simulator

The site build pins the **BDX-0106 Standalone** viewer, 25,358,121 bytes.
The [drive installation guide](../README.md#which-simulator-page-should-i-keep)
lists both editions. The home page's **Follow car 7** link opens
`/simulator/#freight`. [Through freight](../README.md#will-the-car-reach-the-mill)
replays saved Rust runs in the viewer. The site's command playground
uses the separate WebAssembly engine.

`src/build.ts` checks the input page's SHA-256
(`e46ebee0fa1b65dfa636e2609851d78f5bae2a803ffb40a4624856f29c71f4c8`)
and checks its edition against `data/stage/line.json`. The site inserts
share tags after the title, so the served HTML has a different file hash.
The default input is the Git-ignored `data/simulator.html`. To check a
build against the SSD copy from this directory, use a fresh output folder.

```sh
export SIMULATOR="$BUILD_SSD/franken_railroads/current/index.html"
export OUT_DIR="$(mktemp -d "$BUILD_SSD/scratch/rail-site.XXXXXXXX")"
bun run build
bun scripts/stage_check.ts
node ../tools/public_rail/test_through_web.cjs
```

The last command serves the build on loopback and opens all five simulator
targets in Chromium. It checks the stage data and every simulator byte
outside the share tags. It follows car 7 from a missed connection to a
mill arrival with extra capacity and a second Junction team. Set
`FRR_PLAYWRIGHT_CORE` and `FRR_CHROMIUM` for nondefault paths.

For an upgrade, verify the new standalone pair first. Preserve the previous
local input and output outside the served tree, for example under
`.archive/<edition>-<build-id>/`. Point `data/simulator.html` at the verified
copy before running `bun scripts/stage_data.ts`. That extractor reads the
local file even when `SIMULATOR` is set. Review the extracted line and
ground, update the pin and run the checks above. Open each cutaway to
check its link and numbers. Publishing the site is a separate step.

## Share pictures

The home page, the simulator and each chapter have a 1200x630 picture and a 1200x600 one for X. `scripts/share.ts` photographs the live figures on the built page and sets them beside the chapter's headline. The 3D chapter's card uses a still from `scripts/stage_stills.mjs`:

```sh
bun run build && bun run serve &
bun scripts/share.ts            # or name some: bun scripts/share.ts meet data
bun run build                   # picks up the new pictures and their hashes
```

It needs `playwright-core` and a Chromium; `PLAYWRIGHT` and `CHROME` say where they are.
