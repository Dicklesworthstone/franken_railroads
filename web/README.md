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
- three.js comes from a local checkout, named in `src/three.ts`. Set `THREE` to use another copy of `three.module.js`.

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

`/simulator/` is one published edition of the 3D simulator, about 20 MB, in `data/simulator.html`, which Git ignores. `src/build.ts` pins its SHA-256. To move to a newer edition, copy it there, update the digest, and open each cutaway to check that its link and numbers still hold.

## Share pictures

The home page, the simulator and each chapter have a 1200x630 picture and a 1200x600 one for X. `scripts/share.ts` photographs the live figures on the built page and sets them beside the chapter's headline. The 3D chapter's card uses a still from `scripts/stage_stills.mjs`:

```sh
bun run build && bun run serve &
bun scripts/share.ts            # or name some: bun scripts/share.ts meet data
bun run build                   # picks up the new pictures and their hashes
```

It needs `playwright-core` and a Chromium; `PLAYWRIGHT` and `CHROME` say where they are.
