# FrankenRailroads

**A pure-Rust, deterministic simulation system, gym and agent-management platform for the freight railroads of the United States, Canada and Mexico.**

> **Status — partial implementation.** [Today's runnable examples](#what-runs-today) cover deterministic freight movements, maintenance windows, crew duty, fuel, selected commercial journeys and bounded ensembles. The integrated three-country simulation, company gym and agent-management platform remain **DESIGN** or **TARGET**. The comprehensive plan and the [graph of implementation beads](#checking-tracker-integrity) define the remaining work.

FrankenRailroads models a railroad from the track up through operating rights, service, traffic and money. The goal is to let AI agents, operations-research solvers and humans run and score whole simulated railroad companies.

Agents act under an authority model with **no movement or safety-critical effect type at all**: dispatch output is advice, and real-world effects are drafts that humans execute through a named approval path.

Every number the system emits says how it is known. An admitted filing can be reproduced exactly at its own scope. Every model claim about real carrier operations waits for measured error on its own functional.

For the **[offline 3D freight simulator](#compare-distributed-power-on-the-mojave-corridor)**,
bookmark **`franken_railroads/Start.html`** on the prepared drive.
The [drives' viewer](#which-simulator-page-should-i-keep) is **BDX-0106**.
It opens on the Mojave corridor with distributed power. The website has
**BDX-0109**, which runs the same experiments on
[new models and scenery](#inspect-the-train).

| To try this | Open |
| --- | --- |
| Get car 7 to the mill. Compare repairs, terminal crews and train space across 19 customer promises. | [Through freight](#will-the-car-reach-the-mill) · `Start.html#freight` |
| Fit a repair between trains. Compare 61 possible starts, test late access and [follow a car through the terminal](#where-did-the-two-hours-go). | [Work windows](#when-can-the-track-crew-get-in) · `Start.html#work` |
| Follow a two-train meet. [Watch the rear clear](#watch-the-last-axle-and-the-rear-clear), [inspect the consist](#inspect-the-consist-at-a-commit), [size a shipment](#how-many-cars-would-the-same-shipment-need) and [test a ruling grade](#why-does-the-lighter-train-run-faster). | [Train sheet](#follow-a-meet-from-the-dispatch-desk) · `Start.html#sheet` |
| Compare crew events and synthetic costs of two Rust runs. Separate a longer wait from a higher wage by [pricing both timetables at two rates](#how-much-does-the-rate-change-add). | [Shift clock](#where-did-each-shift-go) in Train sheet |

![Westbound locomotive 201 with nine empty cars as the rear clears section 4 at commit 63 of 67](docs/shortline-rolling-stock.png)

*The synthetic Shortline meet, seed 7. The westbound train has cleared
the route. All four employees are still on duty. Follow the [crew
events](#where-did-each-shift-go) to see when the final pay becomes known.*

In the **Mojave experiments**, [Separation](#does-zero-wheel-load-mean-a-gap)
follows a wheel through unloading, clearance and return.
[Crosslevel](#what-can-an-axle-average-hide) compares left and right loads.
[Suspension](#how-does-a-dip-change-traction) shows how a rail dip affects
traction. [Geared drive](#what-happens-when-motor-torque-reverses) follows
motor torque through a reversal. [Wheel slide](#when-does-a-wheel-stop-turning)
shows lock and recovery. [Air brakes](#follow-a-service-application-from-car-to-car)
follows pressure along the train. [Open a saved trial](#reproduce-a-saved-trial)
to restore an experiment or pin the current settings to compare an edit.

---

## What runs today?

The [workspace](Cargo.toml) has 22 library and application crates plus
[xtask](xtask/src/), which assembles the runnable examples. For the
two-train meet, start at [run-physical](xtask/src/run_physical.rs).
The [frr command](crates/frr-cli/) is a separate entry point for the
[verb registry](crates/frr-verbs/) and diagnostics.

| Question | Where to trace the answer |
| --- | --- |
| What world did I load? | [frr-gen](crates/frr-gen/src/) builds the synthetic track, routes and timetable from a card and seed. [frr-net-schema](crates/frr-net-schema/src/) defines the network and rights types. The [operating plan](xtask/src/run_physical/operating.rs) distinguishes the railroad driving a train from the one selling the service. |
| What was planned? | [prepare](xtask/src/run_physical.rs) assembles [freight](xtask/src/run_physical/freight.rs), [work windows](xtask/src/run_physical/work.rs), [clearances](xtask/src/run_physical/equipment.rs), [motive power](xtask/src/run_physical/power.rs), [fuel](xtask/src/run_physical/fuel.rs) and [crew calls](xtask/src/run_physical/crews.rs). It selects matching fresh and restore paths for the supplied cards. |
| What happened? | [MovementReplay](crates/frr-kernel/src/movement.rs) advances the [scheduler](crates/frr-kernel/src/scheduler.rs) in [event-key order](crates/frr-core/src/key.rs). It checks actual entry conditions and records track, car, locomotive and [crew changes](crates/frr-kernel/src/movement/crew_duties.rs). A checkpoint carries the pending work needed to resume. |
| Which train actually carried the car? | [run-freight](xtask/src/run_freight.rs) combines the dated plan with terminal jobs, cutoffs and [onward dispatch](xtask/src/run_freight/onward.rs). [Through freight](#will-the-car-reach-the-mill) follows each car from its original booking through missed connections, replacement trains and customer arrival. |
| What did it cost? | [Duty projection](xtask/src/run_physical/duties.rs) reads committed intervals. The [pricing adapter](xtask/src/run_freight/commercial/crew_pay.rs) passes them to [frr-ledger](crates/frr-ledger/src/crew.rs). The [commercial journey](#price-actual-crew-work-and-settle-the-payable) separately models settlement. |
| How can I run several seeds? | [run-physical-batch](xtask/src/run_physical_batch.rs) runs bounded [world slices](xtask/src/run_physical_batch/runner.rs) through [frr-runtime](crates/frr-runtime/src/) and its [memory store](crates/frr-store/src/memory.rs). Each world has its own checkpoint and event frontier. |
| What did the browser add? | The [sheet exporter](xtask/src/run_physical/sheet.rs) joins observations by event key. The [offline reader](tools/public_rail/sheet.js) validates the sequence. [Dispatch](tools/public_rail/sheet_line.js) interpolates distance. [Rolling stock](tools/public_rail/sheet_stock.js) locates axles and evaluates force. Moving the camera or changing the test grade leaves the recorded events and amounts intact. |

For example, at the westbound turnout the [last axle passes](#watch-the-last-axle-and-the-rear-clear)
94 ms before the kernel releases the section. In the crew journal,
operating time can continue well past a section release. When the
last section clears, the crew still has securement and handover work.
To reproduce a transition, match the full event key. A clock reading
alone can select several different states.

The **Mojave experiments** solve their own dynamics and save trial
recipes. The **Shortline train sheet** observes a Rust run and saves its
recorded events. [Work windows](tools/public_rail/work_panel.js) pairs
those sheets by world and prices the effects of a repair. Its
[planner](tools/public_rail/work_book.js) keeps the hypothetical service
terms separate from the native pay and fuel records. The
[public atlas](#explore-us-rail-geography-and-reported-equipment-offline)
shows reported geography and equipment. Its links and fleet counts do
not assign vehicles or permissions to either simulation.

## Explore US rail geography and reported equipment offline

Open `atlas/map.html` in a modern browser from the prepared external data directory.
The map works offline. Filter by state, recorded owner code or the source's
`NET` field, then click a link to inspect its endpoints and subdivision.
Dashed blue indicates `NET F`, including rail marine connections.
**Chicago to LA** traces an undirected path between two published nodes.
**Equipment** opens the 2025 [STB R-1 filings](https://www.stb.gov/reports-data/economic-data/annual-report-financial-data/)
by reporting group and equipment class.

The Python source explorer is separate from the Rust simulator. It needs Python
3.10+ with SQLite RTree support. The local data directory is on the mounted
16 TB USB drive. Large inputs and outputs stay outside Git.

```sh
data=/Volumes/USBNVME16TB/franken_railroads/public-2026-12-20
python3 -B tools/public_rail/explore.py --root "$data" --name atlas summary
python3 -B tools/public_rail/explore.py --root "$data" --name atlas near -87.639 41.879
python3 -B tools/public_rail/explore.py --root "$data" --name atlas line 522795
python3 -B tools/public_rail/explore.py --root "$data" --name atlas node 414657
python3 -B tools/public_rail/explore.py --root "$data" --name atlas box -87.64 41.878 -87.638 41.88
python3 -B tools/public_rail/explore.py --root "$data" --name atlas route 414657 321401 --net M
python3 -B tools/public_rail/explore.py --root "$data" --name atlas fleet GTC
```

The FRA/BTS North American Rail Network line and node layers were captured
separately in November 2026. Both remain `CapturedUnpinned`. Of 302,774 source
links, 235,703 carry `COUNTRY=US`. Their endpoints resolve to 197,525 distinct
nodes, including seven Canadian and one Mexican node. All 250,204 source
nodes are available for lookup. No coordinate snapping joins disconnected tracks.
The map rounds coordinates to five decimal places. The database keeps the
source geometry, attributes and page hashes. The `parties` table indexes each
recorded owner and trackage rights slot.

`near` ranks up to ten linked nodes within half a degree on each axis. `box`
returns GeoJSON for links whose bounding boxes intersect the window. `route`
minimizes source miles rounded to millionths per link. It includes every
network code by default. Repeat `--net` to select codes and add `--geojson`
for geometries in traversal order with their original vertex orientation.
Filter with `--primary-owner BNSF`, `--owner BNSF` or `--listed-party BNSF` to
match the first owner, any owner, or any owner or trackage-rights slot.
The sample M-only path spans 1,049 links and about 2,115 miles. Connectivity
alone establishes no freight service, dispatch authority or operating rights.

The six reporting groups are BNSF, CSX, GTC, NS, SOO/KCSR and UP. Schedule 710
line 10 includes auxiliary locomotive units. Line 53 combines time-mileage
and other freight cars in service, excluding cabooses. The importer reconciles
both classifications with owned and leased counts, preserves blank cells as
null and records the workbook, sheet and cell references. Subtotals overlap
detail rows. Respondent counts cannot establish a national census, individual
car locations or equipment allocated to these links.

To rebuild offline, use a fresh name. The prepared directory contains the
STB index and original downloads under `stb/` and the verified Week-0 rows
and content-addressed pages under `narn/`. The first command below only
mirrors the two local archive layers and can be skipped on the prepared drive.
The tools refuse a missing mount or existing build directory.

```sh
python3 -B tools/public_rail/capture.py --root "$data" --archive archive
python3 -B tools/public_rail/explore.py --root "$data" --name replay build
python3 -B tools/public_rail/map.py "$data/replay"
FRR_RAIL_SNAPSHOT="$data/replay" python3 -B -m unittest discover -s tools/public_rail -v
```

## Compare distributed power on the Mojave corridor

Open **`franken_railroads/Start.html`** at the root of the prepared USB
drive. Bookmark this file. The same launcher on the scratch SSD opens
the standalone edition. Both start in the **BDX-0106** distributed-power
experiment. The full edition also has the national archive and markings.
The 3D dynamics and the Rust kernel run separate experiments.
The 3D experiment uses FrankenThreeD for rendering and poses and JavaScript reductions
of FrankenSim models for contact, longitudinal and vertical dynamics.
The viewer also reads [kernel train sheets](#why-does-the-rear-still-hold-the-section).
Choose **Final pay** in a sheet to see
[what a five-minute hold costs](#what-does-a-five-minute-hold-cost).

### Run the experiment

1. Under **Power along the train**, select **U2 · middle**. The camera
   follows the middle locomotive's front truck. The three labels give
   wheel slip relative to that locomotive. Choose **Selected unit** in
   the camera menu to see its position between the cars. The upper
   readout follows the selected unit in these two views. Wheel power
   and friction heat below the scene cover the entire train.
2. Seek to zero and press **Run train**. The dashed lines show requested
   effort scaled to the locomotive ratings. Solid lines give actual
   modeled force at the rail. The dark freight blocks show car loading.
   Select a car to inspect the coupler ahead of it.
3. Choose **Compare with head power**. The first run moves all engines
   to the head. The second keeps their positions and removes the delay.
   The last uses your settings. Zero delay needs just two runs. All
   start at the same head station and entry speed, with the same cars
   in the same order and the same total mass.
4. Choose **Try 4 s delay**. Watch the orange compression peak as the
   lead engine starts braking. Click a force history to seek the selected
   train. **Peak draft** and **Peak buff** locate the relevant coupler
   and nearest 20 ms frame. The white diamonds mark the full-resolution
   peaks, which may fall between frames.
5. **Save trial · JSON** includes the comparison after you run it.
   Changing an input clears the prior comparison. **Load example**
   restores the original placement, rolling conditions and controls.

Use **Middle units**, **After freight car** and **Rear units** to move
power among up to six ET44ACs with one to sixty cars. One unit always
leads. A middle block needs cars on both sides. **Car loading** moves
payload toward one end with a linear ramp, keeping the mean load fixed.
At 80% load, heaviest first runs from 100% to 60% of each car's rating.

### What changes when a remote command arrives late?

The example starts 60,889 m along the eastbound model at 18 mph with
three ET44ACs, eighteen 28,600-gallon tank cars at 80% load and 12 mm
of total slack at each connection. The locomotives occupy positions 1,
11 and 21. Rolling resistance is 2‰. Friction falls from 0.34 to 0.09
over a 26 m patch beginning 18 m ahead of the starting head position.
Every unit begins with zero motor torque. The lead requests full
continuous traction at 0 s, coasts at 4 s and requests half dynamic
braking at 6 s. Each remote receives **every** edge after the same
chosen delay. Motor torque responds over time.

| 12-second model run | Peak draft kN | Peak buff kN | Head speed at 12 s, m/s | Drive MJ | Brake MJ |
| --- | ---: | ---: | ---: | ---: | ---: |
| All at head | 1,090.9 | 770.0 | 5.845 | 39.6 | 24.5 |
| Distributed in sync | 377.3 | 377.3 | 5.867 | 39.8 | 26.2 |
| Distributed, 1 s delay | 500.8 | 483.5 | 6.177 | 39.7 | 23.2 |
| Distributed, 4 s delay | 425.2 | 929.2 | 6.433 | 39.6 | 14.2 |

With a four-second delay the remotes first receive the brake command
at 10 s. The comparison holds elapsed time fixed. The trains finish
at different speeds and have done different amounts of braking work.
Compression increases even though peak tension falls. Halving the step
from 0.25 to 0.125 ms changes that compression peak from 929.19 to
929.63 kN. This checks numerical sensitivity for one case.

The `--sweep` experiment crosses two starting stations (60,200 and
60,889 m), three slack values (0, 12 and 25 mm), three load orders,
two command schedules and three delays (0.25, 1 and 4 s). The 108
comparisons reuse the same head and synchronous controls across delays.
These are deterministic scenarios. They have no statistical weights.

* All 54 braking comparisons finished. Against all-head power, tension
  fell in 54/54 and exit speed rose in 54/54. Compression fell in all
  36 shorter-delay cases and rose by 55.2–242.8 kN in all 18 four-second
  cases.
* The other schedule coasts at 3 s and reapplies half traction at 6 s.
  Its 18 all-head controls exceeded modeled gear travel at 7.8945–8.26 s.
  All 54 affected comparisons retain the stop and omit the 12 s difference.
  Exceeding the model's domain gives no evidence of physical breakage.

These results support questions about timing and load distribution
**within this model**. They cannot establish a safe placement or radio
delay. No measured ET44AC remote timing, calibrated gear hysteresis,
initial drawbar preload or surveyed rail profile is available here.
The separate historical [field comparison](#how-does-force-travel-through-the-train)
still misses recorded positions by more than the constant-speed baseline.
To test the mechanism on real equipment, use synchronized command,
wheel speed and calibrated coupler measurements with known vehicle
positions, loading, initial state and track profile.

### Reproduce a saved trial

#### Open a trial without writing code

Use **Start.html → Open trial** below the 3D scene. The viewer reads
a local `frr.axle-experiment/v1` file. On the prepared SSD try
`franken_railroads/evidence-0098/reload.json`. The right wheel is back
on the rail and the cursor reads **1.01150 s**. The train clock rounds
to 1.02 s. Move the event slider to step 40 of 80 to see the first
return step at 1.00650 s. The slider starts at zero.

The viewer rebuilds the train from the installed equipment and corridor,
applies the saved direction, starting position, load, commands, control
settings and rail inputs, then runs the solver again. It checks the
sampled histories, all-step summaries, opposite slip-control run and
any requested event or comparison against the file. The scene always
uses freshly computed states. Opening a file pins the result. A file
saved with a comparison restores **both** runs and keeps the original
reference pinned. Only one reference is held at a time.

* **Pin current trial** captures the settings and inspection point
  without a download. Change a control to see the effect. **Restore
  reference** returns to those settings, selected vehicle, camera
  preset and time. **Unpin** leaves the current experiment on screen.
* **Plot change** shows current minus reference on a common clock.
  Select **Largest sampled change** to move the train to the first
  largest absolute difference in that channel. The plot uses 20 ms
  samples. Selecting a point returns from a detailed event window to
  train playback.
* Peak slip, peak drawbar forces, peak shaft torque and extreme wheel
  loads in the table cover every accepted solver step. Two independent
  peaks can occur on different vehicles at different times. The
  lightest-wheel trace takes the smallest powered wheel force at each
  sample. It can switch wheels. It requires separate rail loads.
  Exit speed, work and travel use the last sampled state.
* When either run stops early the traces end at their own last samples.
  Each column still shows its own results. Full differences and the
  change plot are unavailable. A dash marks an unavailable quantity.
  Review **all** changed settings before attributing a result to one
  of them, especially after changing train size, direction or station.

#### What does halving rail damping change?

Choose **Separation**, **5 ms reload** and **Pin current trial**.
Leave the 45 mph train, 10 mm right dip, 0.6 m length and left friction
patch unchanged. Change **Rail damping** from 1× to 0.5×. Both modeled
trains complete 12 s. On the SSD, **Open trial** with
`franken_railroads/evidence-0099/comparison.json` restores this comparison.

| Quantity | Reference | Half damping | Change |
| --- | ---: | ---: | ---: |
| Head speed at 12 s (m/s) | 20.541243 | 20.541231 | −0.000012 |
| Peak powered slip (m/s) | 0.18215 | 0.20292 | +0.02078 |
| Peak shaft torque (kN·m) | 21.026 | 21.826 | +0.800 |
| Heaviest powered wheel (kN) | 583.004 | 628.651 | +45.647 |
| Openings on 12 wheels | 12 | 18 | +6 |
| Largest gap (mm) | 6.8562 | 9.5070 | +2.6507 |

Changes use unrounded values. Both lightest loads reach zero. On
**Lightest powered wheel → Plot change → Largest sampled change**, the
two minima at **1.98 s** differ by about 100.34 kN. The nearly identical
exit speeds hide a substantial difference in wheel support. This is
sensitivity to a hypothetical coefficient in a reduced model. It gives
no evidence that either setting represents a particular railroad.

Restore the reference and turn off **Allow wheel separation and return**.
The continuous-contact model stops after 0.9975 s, with its final train
sample at 0.98 s. `stopped.json` records this incomplete comparison.

#### Recheck a measurement without changing its time base

Upload readings in **Compare with recorded speeds, coupler forces or
brake pressures**, then pin the trial. After changing a mechanical
assumption, **Recheck readings** recomputes the channel errors on the
same data. The train, orientation, origin, power placement, command
sequence, slip control, brake request, patch location and profile must
still agree. The original checks on vehicle identity, sign, supported
channels and accepted time still apply. Changing the inputs clears the
active errors. Rechecking replaces the active observations. Restoring
the reference brings its original readings back.

The SSD example `rechecked.json` uses two **synthetic** time windows
and a symmetric notch. Doubling the rail damping reduces both individual
root mean square errors by about 4.66 kN. The right-minus-left error
stays at 20.47 kN. No parameter was fitted. Agreement with these
invented readings would provide no independent equipment validation.

**Check the download before sharing it.** The file includes active and
pinned observation records, including their identifiers and source text,
as well as any supplied rail profiles. The viewer does no network upload.
Use **Unpin** and clear active readings by changing an input before
saving a trial without readings.

#### File identity, compatibility and reproduction

From BDX-0099 onward, trial files save the inspection in `inspection`.
Its frame, unit, link, car, freight wheel and gap indices start at zero.
The powered axle
selectors start at one. `focus` distinguishes the event clock from the
nearest train frame. `reference_comparison` contains the reference
inputs and inspection, changed fields, both summaries, any pinned
measurements and `active_minus_reference`. Its reference is a recipe,
so successive saves do not accumulate nested trials. An imported file's
reported identity and comparison result appear in `reopened_from`.
These checks test reproducibility. They cannot authenticate the author
of an uploaded file.

The viewer accepts local trial files up to 96 MB. Rail and observation
inputs retain their separate 2 MB and 16 MB limits. Both editions use
the same route and equipment. Their page IDs differ. New **Save trial**
filenames include the edition, `national` or `standalone`, and the first
twelve digits of the page ID. The national edition uses `archive` in the
wire field `edition_mode`. Check `build_id` inside a file for its full
identity. Renaming an older file does not upgrade its contents.

The early `coupled-views/coupled-trial.json` on the prepared SSD has a
trial schema but no edition, mode or build ID. Keep it as an observation
of the earlier experiment. The viewer leaves the active run in place
and explains which identifying fields are missing. It cannot recover
the original solver from that file.

A changed source,
unsupported setting, invalid selection or disagreement with a
current-edition result leaves the active run in place. For a supported older
edition with a different computed result, review the first differing
field. This also applies if the only difference occurs in a pinned
reference. **Run older inputs in this edition** uses the freshly solved
recipes, discards the old results and labels the fresh comparison. A
malformed reference or unsupported option still prevents reopening.
Older exports without an inspection
use the saved event cursor when present, otherwise a default camera
and the 3.2 s sample or last available frame. A former orbit, unrecorded
selection or missing sensor input cannot be reconstructed.

All **47** identified archived trials from BDX-0091 through BDX-0105
reproduced exactly in offline Chromium on both BDX-0106 editions.
Their **26,594** active frames include a partial reload, saved reference
comparisons and three stopped trials with 50 frames each. Ten files
come from BDX-0091 through BDX-0098, twelve from BDX-0099, one from
BDX-0103 and twelve each from `evidence-0104/standalone/` and
`evidence-0105/standalone/`. The BDX-0097
split-rail file used the former fixed rail coefficients, represented by
unit multipliers.
Node 26.8.1 differed from the Chromium exports on at least one
floating-point field in each of the 47 trials. The numerical test
checked each rerun against a direct solver call in Node, including the
pinned reference. No tolerance is applied to claim a browser match.

The prior pages remain archived by digest. Use `Start.html` for the
current viewer. BDX-0096 and BDX-0100 through BDX-0102 did not ship
viewer trial formats.

| Historical edition | SHA-256 of the archived BDX-0099 page |
| --- | --- |
| National | `6ed2abaafa4ca0e26aeb767ac14ee5d39ecac5c1a34ba11a5a1cf1f1354edacc` |
| Standalone | `6296d8fee56667bbcf7ebce04b7cfe117d80633acd102e7b40146bedf5b4dd6c` |

| Historical edition | SHA-256 of the archived BDX-0103 page |
| --- | --- |
| National | `67ee78e739be779904dc403b5ffa2ca51739b4fa5663326e8ddfbe507fd6bbbe` |
| Standalone | `05302992b73c6ad347e7f9679f6be43b0a9cb9989ebb89ca716e16b870a9978f` |

| Historical edition | SHA-256 of the archived BDX-0104 page |
| --- | --- |
| National | `312fbe24de27b853fec4ec43261778679ea24ee6d68d75a0a4034e187f0e0e22` |
| Standalone | `468d64e8e9f085ac9be896d85663d7e080cf168b8d644eb292f033ecfd20e75b` |

| Historical edition | SHA-256 of the archived BDX-0105 page |
| --- | --- |
| National | `032a09539c23a03457952f7a4193c650eaecf312a6312422544c549253ec1215` |
| Standalone | `d013ef016856dd9c43a2f1a523d8fb4f458f76bde0bcf03081b1292cd0173938` |

| Current edition | SHA-256 of the complete BDX-0106 page |
| --- | --- |
| National | `802d24f43567b7b9847e51af775dac29d3a25aac6592bf4eac34b30f4edfe7fc` |
| Standalone | `e46ebee0fa1b65dfa636e2609851d78f5bae2a803ffb40a4624856f29c71f4c8` |

The two national builds matched byte for byte at 25,358,103 bytes.
The two standalone builds matched at 25,358,121 bytes. The build IDs
inside downloaded trials start with `eb1d09216869` for National and
`5c91803e9316` for Standalone. Check the whole-page hashes above
when replacing an installation. Keep `Start.html` as the bookmark.

On the prepared SSD, `franken_railroads/evidence-0106/standalone/` and
`franken_railroads/evidence-0106/national/` hold **Open trial** downloads
from BDX-0106. The corresponding directories under `evidence-0105/`
retain the preceding edition (National `78256fa2e442`, Standalone
`1bb9ee7c46c2`). The twelve current pairs cover the nine experiments, a pinned
comparison, a stopped trial and a rechecked comparison. All **6,661**
frames per drive matched in Chromium. The only differences were the
build IDs and edition modes, including those in the reopening record.
In these files the national mode is named `archive` because it reads
the public data archive. Use the [separate work
examples](#inspect-the-original-records-on-the-prepared-ssd) for
Work windows and [freight examples](#save-a-plan-and-check-the-native-report)
for Through freight. Each has its own **Open plan**.

Use the [offline test environment](#compare-distributed-power-on-the-mojave-corridor)
and [trial checks](tools/public_rail/test_trial.cjs). `FRR_TWIN` names the
directory containing the page. `FRR_EVIDENCE` names the SSD simulator
root with the historical `evidence-*` directories. `FRR_SHOTS` optionally
saves downloads and screenshots with exclusive filenames. On the other
edition set `FRR_COMPARE_TRIAL` to the first edition's `comparison.json`
for the cross-edition check.

```sh
export FRR_EVIDENCE="$BUILD_SSD/franken_railroads"
export FRR_TWIN="$FRR_EVIDENCE/current"
node tools/public_rail/test_trial.cjs
node tools/public_rail/test_trial.cjs --legacy
node tools/public_rail/test_trial.cjs --browser
node tools/public_rail/test_trial.cjs --browser --edits
node tools/public_rail/test_trial.cjs --browser --older
```

#### Reproduce the solver call directly

The launcher opens `current/index.html#distributed` under the edition's
output directory. Other starting modes are `#coupled` (two leading units),
`#axles` (rigid baseline), `#motion` (stop and restart), `#mojave`
(corridor), `#sheet` (Shortline replay), `#work` (work windows)
and `#freight` (through freight).
Append the mode to
`Start.html` or open the corresponding
current page directly in a new tab.

The download records `edition`, `edition_mode`, `build_id`, profile
digests, source identities, direction, origin, train and solver inputs.
The build ID hashes the assembled page before insertion of the ID itself.
The publication digest covers the final file. In `order`, unit and car
indices start at zero. The UI counts from one. For the same inputs,
`axles.simulate` in `tools/public_rail` reconstructs the trial using the
oriented route and the result of `pass_run.evaluate`. See `run` in
`test_formation.cjs` for the exact call.

Each `command_edges` entry specifies seconds and signed target fraction.
Commands act from that edge forward. At a later edge the saved frame
describes the step just completed. The next step uses the new target.
Each `frames[].units` entry gives commanded fraction, signed rail force,
body speed and net drawbar load. `placement_comparison` gives the
controls, sampled histories, all-step extrema and differences. Compare
`integrated_s` with `last_sample_s` for a stopped run. A null
`selected_minus_head` means the full window was unavailable.

## Drive a freight train across the Mojave corridor

Open `Start.html#mojave` or choose **Mojave corridor** from the
[current simulator](#compare-distributed-power-on-the-mojave-corridor).
The direct corridor link starts at the upper pass
of Tehachapi Loop. Use **Lower pass** and **Upper pass** to see the same
map position at two heights. **Hide terrain** reveals the buried track.
Choose **Start** to begin at the first position that fits the whole train.
Click the elevation profile or choose an arc to jump ahead. **Reverse
direction** puts the new head at the old tail.

The route follows 44 archived California features marked UP, MOJAVE (UP)
and NET M. It runs between nodes 319653 and 322751. Each join requires
both matching node IDs and identical endpoint coordinates. Three features
run opposite to their recorded vertex order. The local tangent plane gives
112.33 km horizontally. The model draws a single alignment even where a
record lists several tracks. Connectivity conveys no operating rights.

Green shows the USGS 3DEP ground sampled along the path at intervals of
10 m or less. Gold shows a **hypothetical rail profile**. The model smooths
the terrain over distance, limits grades to 2.4% and preserves the 77 ft
separation at the loop. The largest difference between modeled rail and
ground is 59.8 m. **Raw ground** removes illustrative cuts and fills from
the 3D view. The profile always retains the original ground samples.
Surveyed grades, bridge decks, tunnel geometry and clearances are unknown.

For two ET44ACs and eighteen 28,600-gallon tank cars at 80% rated load,
18 mph, 33% efficiency and 2‰ rolling resistance, the model estimates
671.8 US gallons for eastbound traction and 268.7 westbound. Each vehicle
contributes force at its own midpoint. The calculation separates positive
wheel work from energy dissipated in braking. It excludes acceleration,
curves, stops, idling and auxiliaries. Total fuel stays unknown. If any
section exceeds the traction or maximum braking force, the report names
the first failure and withholds trip totals. These are constant-speed
experiments with simplified force limits.

**Save experiment** downloads the settings, travel direction, feature
order, grade sections and result. **How the profile was modeled** includes
the path and ground download. The corridor, train and loop work inside the
single HTML file. Keep `terrain/us-runs`, `survey` and `atlas` in place for
the national layers, reviewed images and linked source material.

To rebuild from the pinned local archive, use new directory names.
The builder uses Python 3.11+, NumPy, SciPy, Pillow, lxml, git and esbuild.
Set `BUILD_SSD` to an existing scratch volume. The sibling `franken_threed`
checkout supplies the renderer at commit
`7298f861450f20679ec6d655b6f1a3f2751f9d96`, its `upstream/three.js` r186
checkout and the local `out/browser-probe` JS and Wasm package. The builder
checks the package and Three.js file digests in `twin.py`. If another
build has replaced the live package, the builder also checks dated
`previous-YYYYMMDDTHHMMSSZ` directories inside `out/browser-probe`.
The JS and Wasm files must match both original digests in one directory.
The builder stages those bytes and the committed renderer modules under
`$BUILD_SSD/franken_railroads` before bundling. Switching to a different
runtime requires reviewing and updating the package digests.
Browser tests use Playwright Core and Chromium with WebGPU and WebGL.

Run both builds from the same source. For a national build, keep the
archive read-only and put both verification pages under build scratch.
The name distinguishes a verification copy in the tab, the sheet and
the work planner. The [publisher](#publish-the-current-simulator) uses
only the verified files. The installed national page resolves the
archive links relative to its final location.

```sh
data=/Volumes/USBNVME16TB/franken_railroads/public-2026-12-20
export FRR_LEGACY_ROOT="$data/terrain"
export FRR_CHECK_ROOT="$(mktemp -d "$BUILD_SSD/scratch/national.XXXXXXXX")"
for pass in a b; do
  python3 -B tools/public_rail/mojave.py "$FRR_LEGACY_ROOT" \
    --name "verification-0109-final-$pass" --verify-in "$FRR_CHECK_ROOT"
done
export FRR_TWIN="$FRR_CHECK_ROOT/verification-0109-final-a"
export FRR_TWIN_REPEAT="$FRR_CHECK_ROOT/verification-0109-final-b"
python3 -B -m unittest discover -s tools/public_rail -p test_mojave.py -v
node tools/public_rail/test_mojave.cjs --archive --browser
FRR_TWIN="$FRR_LEGACY_ROOT/current" node tools/public_rail/test_runs.cjs --browser
FRR_TWIN="$FRR_LEGACY_ROOT/current" node tools/public_rail/test_twin.cjs
```

Use `FRR_PLAYWRIGHT_CORE` and `FRR_CHROMIUM` for a nondefault module path
and browser executable. The tests check all 64 rated car models in both
directions and independently compare net wheel work with the change in
potential energy plus rolling work. These offline tools are separate
from the Rust movement replay.

### How do the individual ET44AC axles respond?

Open `Start.html#axles` or select **Axle dynamics**
from **Mojave corridor** to try the current location. The direct link opens
3.2 seconds into a 12-second trial at an entry speed of 18 mph. Drag the
clock to zero to see the torque build up. **Inspect truck** labels the first
three axles of the selected unit. The plot and table follow the selection.
Try **Power off**, **Full dynamic brake**, reversing the train, changing
the load or removing the 26 m patch of lower adhesion.

This is a longitudinal research model. Each powered wheelset has its own
angular velocity, phase, motor response and two elastic shear states.
The rigid reference shares a translational velocity. Each 0.25 ms step solves the
wheel and body impulses together. Positive rim overspeed produces forward
contact force and opposing axle torque. The two wheels on an axle share
the load equally. A quasi-static pitch balance transfers load between
trucks using the previous step's forces. The 3D wheels turn through the
integrated angles. The other trip modes retain their original calculations.

The [Wabtec ratings](https://www.wabteccorp.com/locomotive/heavy-haul-locomotives/et44ac-locomotive)
bound continuous effort, shaft power at the wheels and maximum dynamic
braking. Nominal mass, coupler span and truck wheelbase come from
[TSB R16E0102 §1.3](https://www.tsb.gc.ca/sites/default/files/rapports-reports/rail/R16E0102/eng/r16e0102.pdf#page=10).
Wheel diameter and gearing use [a secondary configuration](https://thedieselshop.us/Data%20ET44AC.HTML).
Four journal centers in [a photograph of CN 3048](https://commons.wikimedia.org/wiki/File:Brampton_ON_CN-3048_GE-ET44AC_2022-02-16.jpg)
give a projective estimate of 14.37 m between truck centers under equal
pitch and straight alignment. The held-out journal differs by 0.44 px.
Perturbing the marks by ±3 px gives 13.84–14.95 m, a sensitivity range
that excludes systematic errors such as foreshortening from truck yaw.
The body and fittings remain illustrative. **Vary mechanical assumptions**
changes truck spacing in both the model and the scene, wheelset inertia,
torque response and the assumed brake power ceiling.

The viewer uses a one-dimensional reduction of FrankenSim's two-region
Iwan law. The external probe identifies both yield displacements and the
hard-region stiffness fraction with equal static and sliding friction.
This specialization requires fixed tangent axes, zero lateral motion and
zero torsion. Retained shear decays exponentially with distance over an
assumed 16 mm renewal length. The work balance separates friction heat,
recoverable energy, patch exit energy and numerical loss. Neither heat
nor brake work gives a temperature. The contact stiffness, friction,
drive response, effective inertia, controller, brake fade and vertical
alignment need independent measurements. Only the individual-car experiment
offers freight air brakes. Suspension motion, lateral forces and curve drag are omitted.
It cannot establish stopping distance, derailment risk or safe operation.

### How does force travel through the train?

Open `Start.html#coupled` or enable **Individual cars and coupler slack**
under **Axle dynamics**. Every locomotive and car now has its own speed
and position. Select any point on **Coupler forces** to seek to a time
and connection. The first row joins vehicles 1 and 2. Green means tension
(draft), orange means compression (buff). Each plot scales to the largest
absolute force in that trial. **Inspect coupler** follows the chosen link.
The two nominal pulling faces give positions along the track. The visual
knuckles pivot to meet between them. This constraint does not model the
contact geometry or local stresses of the castings.

The solver iterates body momentum, wheel reactions and opposing coupler
impulses together. Each body samples grade at its center. Load transfer
uses the previous step's net drawbar reaction. A translational reduction
of FrankenSim's `fs-time` backlash law allows motion in a centered gap.
Past either end, a spring stores energy and a damper resists further
loading. Stroke excludes the free play. The assumed damping coefficient
is 640 kN·s/m. Two identical ends in series use the
[Wabtec Mark 50](https://www.wabteccorp.com/freight-car/end-of-car-systems/draft-gears/mark-50)
travel of 3.25 inches and rated capacity of 38,940 ft·lbf per end as
scales. At 1× stiffness, the spring energy at 165.1 mm of combined stroke
equals twice that capacity. The trial stops before exceeding this stroke.
Installed gear, slack, preload and the actual loading and unloading curves
are unknown. The spring law and forces are unvalidated hypotheses.

Try 12 mm of total free play with the default two engines and 18 tank
cars. The first 20 ms sample with rear draft above 10 kN occurs at
2.10 s. Doubling stiffness moves it to 1.72 s. Keeping nominal stiffness
and increasing play to 25 mm moves it to 2.34 s. These differences describe
the model's sensitivity. The export includes every vehicle's travel and
speed, signed stroke and mean force over the last solver step at each
frame, gear energy and dissipation. Peak forces cover all accepted steps.

**Field comparison** runs the same solver on the five ET44ACs and 102
loaded hoppers in [TSB Table 3](https://www.tsb.gc.ca/sites/default/files/rapports-reports/rail/R16E0102/eng/r16e0102.pdf#page=14).
It scores all five post-entry locations from 19:52:36 through 19:53:22
and the single reported exit speed. Four units have dynamic brakes enabled.
The trial assumes simultaneous commands, a linear handle demand, zero
initial torque and either local slope applied to the whole train.
The reported tonnage equals the sum for the cars. The model adds the
five locomotive masses. The coupled comparison uses 12 mm of slack and
nominal stiffness regardless of the experimental sliders.

| Model | Position RMSE at −0.76% | At −0.84% | Exit mph at −0.76% | At −0.84% |
| --- | ---: | ---: | ---: | ---: |
| Constant 28 mph | 5.36 m | 5.36 m | 28 | 28 |
| Rigid | 8.90 m | 5.66 m | 26.77 | 27.67 |
| Individual vehicles | 9.59 m | 6.16 m | 26.17 | 27.08 |

Both models improve on constant speed for the reported 27 mph exit.
Both do worse on position. The rounded locations, limited grade evidence
and absence of wheel and drawbar telemetry leave the internal response
unvalidated. No parameters were fitted to that outcome.

**Save trial** exports the inputs, source identities, solver settings and
20 ms samples with the unit order starting at the front of the train.
The model stops before rollback or running off the supplied track.
**Compare with recorded speeds, coupler forces or brake pressures** accepts local JSON with schema
`frr.axle-observations/v1`, strings `unit_id` and `source`, `time_zero`
set to `command`, and a `rows` array. Each row needs increasing `seconds`
within the sampled window, `speed_mps`, and `omega_rad_s` with one number
per powered axle, leading axle first. Comparison interpolates the
model at observation times and reports signed bias, RMSE and maximum
absolute error. Confirm sensor units, configuration, initial state and
command history independently. Changing the experiment clears the active
comparison. A [pinned reference](#reproduce-a-saved-trial) retains its readings.

For a load cell, use `frr.coupler-observations/v1`, the same `unit_id`,
`source` and `time_zero`, plus counts `engines` and `cars`, a one-based
`link` from the front, and `positive` set to `draft`. Distributed power
also requires `powered_slots` in order, e.g. `[1, 11, 21]` for the
example. Supply at least two
ordered, nonoverlapping rows with `start_s`, `end_s` and `mean_force_N`.
Each window must span at least one solver step within the integrated
trial. Replay integrates the signed impulse over each window, including
fractional steps, and reports duration-weighted bias and RMSE. The saved
comparison includes per-window observations and residuals. Check sensor
calibration, gear and initial slack independently before interpreting them.

### Follow a service application from car to car

Open **`franken_railroads/Start.html` → Air brakes**. This loads three
coasting locomotives with nine tank cars between each pair on the same
eastbound grade as the distributed-power example. Set replay to **0.25×**,
seek to zero and press **Run train**. Watch the brass pointer travel over
the 10 mm graduations before force develops. **First contact** seeks the
first sampled frame at or after the selected car begins braking. The exact
event time below the plot comes from the 0.25 ms solver.

* Choose a row and time in the force map, or use **Follow** and the
  time slider. Freight car 10 is vehicle 12, just behind the middle
  locomotive. **Inspect cylinder** follows that car through curves.
  FrankenThreeD transforms the piston and slotted lever with the body.
  The lamp, linkage and scale illustrate assumed motion. The 13 catalog
  entries without usable body dimensions have no cylinder view.
* Read pipe, auxiliary reservoir and cylinder **gauge** pressures on the
  same clock. Yellow on the map means higher shoe force. The legend gives
  the scale for this run. The map omits locomotives. The pipe continues
  through them. A sealed tail reflects the pressure wave, so the last car
  can cross a pressure threshold before its neighbor.
* Choose **Compare with air off** to retain the grade, vehicle order,
  motor commands, delay, slack and initial conditions while removing
  car braking. **Isolated car** shuts one valve but leaves the through
  pipe connected. **Release at 7 seconds** starts restoring the head
  target. Changing an input clears stale comparisons. **Load example**
  restores the distributed-power experiment without service brakes.
* Bookmark `Start.html#brakes`. The launcher defaults to distributed
  power when opened without the suffix.

**What changed in the experiment?** At 18 mph, 80% load and a 15 psi
request, the first and last of 18 cars developed force at 3.409 and
4.717 s from trial start. All four cases below completed 12 s. The
head traveled 78.97 m in the held application and 81.25 m with air off.
The exit speeds are still positive.

| Car brakes | Work (MJ) | Head speed (m/s) | Peak draft (kN) | Peak buff (kN) |
| --- | ---: | ---: | ---: | ---: |
| Off | 0 | 5.489 | 11.37 | 11.37 |
| Hold | 12.123 | 4.702 | 43.19 | 56.33 |
| Release at 7 s | 8.119 | 4.961 | 81.14 | 56.14 |
| Hold, car 10 isolated | 11.528 | 4.741 | 43.47 | 63.97 |

Isolating car 10 reduced brake work and increased peak compression in
this example. The `test_brakes.cjs --sweep` command tests the 12 s window
across 6, 18, 36 and 60 cars with 6, 10 and 15 psi reductions,
each held, released or held with the first car after the middle unit
isolated. Both editions produced identical CSVs. All 36 runs finished,
but only 916 of 1,068 enabled car applications reached positive force
within 12 s. At 60 cars and 6 psi, 21 cars developed force under hold
and seven under release. With a 15 psi hold the last car reached force
at 10.850 s. Unreached events remain null. Treat all timings and forces
as **HYPOTHESIS**. This experiment cannot establish a stopping distance,
a safe consist or a real brake's performance.

**Physical assumptions.** The air model in `brakes.js` is a separate
isothermal approximation coupled to the FrankenSim contact and draft
gear reductions. It uses absolute pressure internally. The initial pipe
and auxiliaries are at 90 psi above 101,325 Pa. At 1 s the head target
falls by 4 psi/s until the chosen reduction. Release uses the same rate
in reverse. The head exchanges gas through an acoustic impedance. It
does not clamp the first cell to the target.

* Pipe length equals the initial consist length, with one tap at each
  freight car midpoint. Use a 32 mm bore, Darcy factor 0.023 and
  `c² = RT = 287.05 × 293.15` in SI. Stagger mass flow at cell faces and
  pressure at centers. Advance flow from the pressure gradient with
  semi-implicit friction, then update each cell's gas mass by net flow.
  Cells are at most 2 m. Reject `c Δt / Δx ≥ 0.7`. Halving both step
  and maximum cell length changed first force by at most 8.5 ms and
  final cylinder pressure by under 0.008 psi across the 18 example cars.
* A 1.5 psi excess of auxiliary over pipe opens feed. Transfer from the
  30 L auxiliary toward balance with the pipe over a 0.65 s time constant,
  bounded by cylinder equalization. Close feed when pipe catches up.
  Pipe exceeding auxiliary by 1.75 psi triggers release. Vent the cylinder
  over 1.5 s and recharge from the local pipe over 18 s. These are
  effective time constants. There is no leak, temperature evolution,
  emergency valve or locomotive pneumatic circuit.
* Solve `P × (0.005 + 0.05 x) = mRT` for cylinder pressure in Pa and
  stroke in metres. Travel rises linearly with gauge pressure to 0.1 m
  at 4 psi. Above take-up, multiply excess pressure by 0.05 m² piston
  area, 8× leverage, 0.85 efficiency and 0.30 shoe friction. In this
  direct-force reference, cap force at 0.12 times car weight and omit
  wheel slide. Apply the force at the start of each accepted step
  and integrate work over that body's midpoint displacement. Rejected
  steps advance neither the gas inventory nor the work.

**How far is this from measured pressure?** A provisional search extract
of [TSB R19C0015, p. 67, step 6](https://www.tsb.gc.ca/sites/default/files/rapports-reports/rail/R19C0015/eng/r19c0015.pdf#page=67)
reports a mean cylinder pressure of 21 psi across 13 cars after staged
reductions totaling 15 psi from 90 psi, with a theoretical 38 psi
without leakage. Our sealed equilibrium calculation yields 37.65 psi,
**16.65 psi above the mean** and 0.35 psi below the theoretical value.
In a numerical check with one continuous 15 psi request, all 13 simulated
cylinders were within 0.001 psi of the sealed limit at 18 s. This checks
convergence only. The report extract supplies one aggregate and zero
timing histories. The original stages, hardware and leakage remain
unresolved. Direct requests for the
[TSB report](https://www.tsb.gc.ca/eng/rapports-reports/rail/2019/r19c0015/r19c0015.html)
and [FRA rack report](https://railroads.dot.gov/elibrary/very-long-trains-phase-ii-rack-tests)
returned HTTP 403. Neither response supplied a calibration dataset.
The separate 102-car field comparison above retains its original dynamic
brake commands and omits service air.

**Bring a recording.** Use the same local observation input as for speed.
The following is a format example with invented numbers for arithmetic
testing. The pressure clock starts at the service request, 1 s into
the trial. Count freight cars from one. Count powered slots among all
vehicles, also from one. Channels are `pipe`, `aux` and `cylinder`.

```json
{
  "schema": "frr.pressure-observations/v1",
  "unit_id": "example-only",
  "source": "format example",
  "time_zero": "service_request",
  "cars": 18,
  "powered_slots": [1, 11, 21],
  "sensors": [
    {"car": 10, "channel": "cylinder", "rows": [
      {"seconds": 0, "gauge_psi": 0},
      {"seconds": 5.01, "gauge_psi": 1}
    ]}
  ]
}
```

Use at least two increasing timestamps per distinct gauge. The comparison
interpolates 20 ms samples, rejects out-of-window readings, and reports
model minus observation, bias, RMSE, maximum absolute error and RMSE
from holding the initial pressure fixed. Each reading counts once per
gauge. Verify the clock, instruments, car identities, command sequence
and initial state independently. The file stays local. **Save trial**
includes the uploaded readings in `observations` and residuals in `comparison`.

In that download, `air.design` holds parameters, `air.taps` maps freight
cars to zero-based slots and records 1 psi drop and contact times.
`frames[].air` contains absolute Pa, metres, newtons, joules and the gas
balance in kg. `air_brake_J` is separate from electric `brake_J`.
`air_comparison` includes both runs after comparison. It reports no
full-window difference after an early stop.

To check the solver and the actual offline browser, set `FRR_TWIN` as
above and run the following commands.

```sh
node tools/public_rail/test_axles.cjs
node tools/public_rail/test_axles.cjs --browser
node tools/public_rail/test_coupling.cjs
node tools/public_rail/test_coupling.cjs --browser
node tools/public_rail/test_formation.cjs
node tools/public_rail/test_formation.cjs --browser
node tools/public_rail/test_brakes.cjs
node tools/public_rail/test_brakes.cjs --browser
node tools/public_rail/test_brakes.cjs --sweep
FRR_SHOTS="$(mktemp -d "$BUILD_SSD/scratch/placement.XXXXXXXX")"
echo "$FRR_SHOTS/placement.csv"
FRR_SHOTS="$FRR_SHOTS" node tools/public_rail/test_formation.cjs --sweep
unset FRR_SHOTS
```

The CSV contains one row per scenario with separate head, synchronous
and selected columns. Filter by `matched` before comparing full-window
peaks or final samples. `loading` is −1 for heaviest last, 0 for equal
shares and 1 for heaviest first. `cycle` is the braking program.
`reapply` is the return to traction. The browser test also accepts
`FRR_SHOTS` to save the downloaded trace and views in a fresh folder.

The browser uses the checked-in reduction. Reproduce it outside the
railroad workspace with a local FrankenSim checkout containing revision
`12ff9346957c8e31bee7763d2f09ff585e01c3c6`. The probe reads committed
sources for `fs-tribo::partial_slip` and `fs-math` and leaves both
working trees alone. The single design test emits 15 history samples,
including changing normal load, pauses and reversals. Compare its
results with the checked-in data before considering any model change.

```sh
set -o pipefail
probe_dir=$(mktemp -d "$BUILD_SSD/scratch/contact.XXXXXXXX")
python3 -B tools/public_rail/contact.py --stage "$probe_dir/probe"
(
  cd "$probe_dir/probe" || exit 1
  rch exec -- cargo check -p rail-contact --all-targets --locked -j 1 &&
  rch exec -- cargo test -p rail-contact resolve_longitudinal_memory --locked -j 1 -- --nocapture
) 2>&1 | tee -a "$probe_dir/probe.log"
python3 -B tools/public_rail/contact.py --extract "$probe_dir/probe.log" | diff -u tools/public_rail/contact.json -
```

For the coupler comparison, the probe extracts the scalar effort and
potential methods from the same revision of `fs-time` and exercises them
against `fs-math` at ratio one. The 16 samples check the numerical law.
The browser runs the longitudinal reduction in JavaScript.

```sh
set -o pipefail
gear_dir=$(mktemp -d "$BUILD_SSD/scratch/gear.XXXXXXXX")
python3 -B tools/public_rail/gear_reference.py --stage "$gear_dir/probe"
(
  cd "$gear_dir/probe" || exit 1
  rch exec -- cargo check -p rail-contact --all-targets --locked -j 1 &&
  rch exec -- cargo test -p rail-contact resolve_gap_effort --test gap --locked -j 1 -- --nocapture
) 2>&1 | tee -a "$gear_dir/probe.log"
python3 -B tools/public_rail/gear_reference.py --extract "$gear_dir/probe.log" | diff -u tools/public_rail/gear_reference.json -
```

### When does a wheel stop turning?

Open **`franken_railroads/Start.html` → Wheel slide**. The camera starts
halfway through the leading wheelset's first lock. The car is moving at
5.52 m/s and the rim speed is zero. Drag the time slider back to zero,
choose 0.25× replay and press **Run train**. Watch the gold stripe stop
while the track passes underneath. **Spin up** jumps to the first
recorded frame after rotation resumes. Use **Enter patch**, **Lock**
and **Peak slip** or click the chart to compare different events.

The **Follow** menus in the wheel and air panels select the same
freight car, skipping locomotives. Axle 1 leads and axle 4 trails.
**Wheel cutaway** removes the selected truck frame to expose its two
wheelsets. **Inspect cylinder** follows the corresponding actuating rod.
In FrankenThreeD the wheel rotates about its journal. The shoe and beam
translate on the truck independently of the wheel. The assumed liner
clearance closes by 12 mm per 100 mm piston travel. The scene keeps a
small rendering clearance between tread and liner. Forces come from
the solver, independently of mesh intersections.

**What the comparison measures.** The example starts eastbound at
60.889 km on the modeled Mojave profile. One ET44AC coasts at an initial
18 mph with six 28,600 gallon tank cars at 35% of rated payload, 12 mm
total slack per connection and rolling resistance coefficient 0.002.
The head starts a 15 psi reduction at 1 s and holds it. A hypothetical
26 m section starting 18 m ahead of the initial head changes adhesion
from μ = 0.34 to 0.004. This deliberately severe input has no measured
location on the corridor. **Compare with uniform rail** removes the
section for every axle while keeping the train, command and grade fixed.

| 12 s trial | Uniform rail | With section |
|---|---:|---:|
| Freight wheelsets reaching zero speed out of 24 | 0 | 6 |
| Longest travel under full lock, m | 0 | 17.199 |
| Largest accumulated absolute slip path, m | 0.023 | 21.548 |
| Peak absolute freight rim speed relative to rail, m/s | 0.0033 | 6.1134 |
| Freight shoe work, MJ | 5.844 | 5.290 |
| Freight sliding loss at rail, kJ | 0 | 100.271 |
| Final head speed, m/s | 4.040 | 4.194 |
| Peak draft / buff, kN | 46.41 / 0 | 73.31 / 0 |

For car 1, axle 1, the section begins at 5.58825 s. Rotation stops
at 7.044 s and resumes at 10.06175 s. Over the full trial the axle
travels 76.473 m, its rim rolls through 55.236 m and the absolute slip
path is 21.238 m. Only 16.680 m occur under full lock. During lock the
shoe still holds torque, but its work stops. Sliding at the rail
continues. The largest 5° sector accounts for 14.060 of this axle's
28.541 kJ of rail sliding loss. The dial shows the **whole trial** in
rotating material coordinates. The numeric work readout stops at the
cursor. Its two channels exclude contact renewal and numerical loss.

**How sensitive is that result?** The preselected sweep crosses three
payload fractions (0, 0.35, 1), four section coefficients (0.004,
0.012, 0.025, 0.09) and three reductions (6, 10, 15 psi). All 36 pairs
completed 12 s. At least one axle locked in 12 of the section runs
and none of the uniform controls. The counts were 5, 4 and 3 of 12
at the respective loads. No 6 psi run reached lock. The largest
locked travel was 17.911 m. Peak draft changed by −0.178 to +31.127 kN.
These frequencies describe the chosen inputs only. On the example,
changing assumed wheelset inertia from 100 to 500 kg m² changed
leading axle locked travel from 21.51 to 6.23 m. Halving the integration
step at 220 kg m² changed it by 0.00057 m. Solver convergence leaves
substantial uncertainty about the hardware.

The separate `--limits` check uses one car and one unit or 60 cars
and six units, both inertia extremes and three entry speeds. At 2 mph
it brakes loaded cars, at 18 mph it brakes empty cars and at 60 mph
it powers loaded cars. Five runs completed, six reached the end of
forward motion and one exceeded modeled draft-gear travel. For the
60-car, 2 mph case at 100 kg m², the solver retained 14,014 valid
steps. It checks wheel reversal after the vehicle velocities converge
so a tentative estimate near zero cannot discard the preceding run.

**Mechanics and limits.** Select **Individual cars and coupler slack**,
**Freight air brakes** and **Resolve freight wheel rotation** to use
the model on other arrangements. The reference **Air brakes** preset
keeps its original direct-force calculation. The new option replaces
that force path with the following **HYPOTHESIS**.

* Four rigid wheelsets share each car's static normal load equally,
  corrected for grade at each axle. Each has radius 0.459 m and
  default inertia 220 kg m². Truck axle pitch is 1.83 m. Use catalog
  truck centers when present, otherwise 74% of car length. The export
  flags the estimate. Each wheelset samples the section using its
  car's actual distance and its own offset from the initial train head.
* Divide the previous cylinder's available tangential shoe force
  equally and multiply by radius to get the torque bound. The 0.12
  direct-force cap is inactive. With forward spin positive, solve
  `I Δω = −Δt (T_shoe + r F_rail)` together with every vehicle's
  midpoint impulse. The car receives the signed rail force once.
  A free update that crosses zero is solved again at zero final
  rotation speed. Accept only a holding torque within the bound.
  Sufficient rail torque restarts rotation. There is no automatic
  freight slide protection. A cutout isolates that car's brakes.
* Feed `Δt (r ω_mid − v_mid)` to the same two-region FrankenSim
  contact reduction as the powered axles. Sum its absolute value
  for slip path. Count locked distance only when both step endpoints
  have zero spin. Renew the patch from the rail side even at lock.
  Integrate shoe work as torque times angular displacement. Split
  sliding loss between adjacent material sectors at the midpoint
  angle, wrapping at one revolution. Sector zero begins at the rail.
* The 0.25 ms solver advances rotation, gas and work only on accepted
  steps. The chart samples every 20 ms. Events and sectors cover all
  accepted steps, including any final fraction of a sample. Compare
  `integrated_s`, `last_sample_s` and `reason`. A truncated run has
  no full-window difference.

**Save trial · JSON** includes `freight.axles` in front-to-back order.
Index `4 × car + axle` uses zero-based indices. `slot` locates the body
including intervening locomotives. `frames[].freight` gives phase,
angular speed, torque and its bound, rail loads, friction, work, slip
path and locked distance. Forces describe the last accepted step.
`frames[].air.brake_N` gives available shoe force for the next step.
`air_brake_J` counts shoe work. Freight contact terms are
`freight_heat_J`, `freight_stored_J`, `freight_renewal_J` and
`freight_numerical_J`. The energy balance includes all wheel inertias.
`wheel_comparison` appears after running the uniform control.

**Check an independent record.** Under the observation file control,
load synchronized tachometer and independent ground-speed readings
for the same car. This is a **synthetic format example**.

```json
{
  "schema": "frr.wheel-observations/v1",
  "unit_id": "example",
  "source": "synthetic",
  "time_zero": "trial_start",
  "cars": 6,
  "powered_slots": [1],
  "car": 1,
  "axle": 1,
  "rows": [
    {"seconds": 8.01, "speed_mps": 5, "omega_rad_s": 2},
    {"seconds": 9, "speed_mps": 6, "omega_rad_s": 4}
  ]
}
```

File positions start at one. Supply at least two strictly increasing
in-window timestamps from trial start. The viewer interpolates
the car and wheel channels without fitting a time shift. It reports
model minus observation, bias, RMSE and maximum absolute error in
car speed, spin and relative rim speed. The rolling baseline divides
observed car speed by assumed radius. The local download includes
readings and residuals in `comparison.traces`. Changing trial inputs
clears the comparison. Bookmark `Start.html#slide` on either drive.

There are **no matched field wheel-speed records** here. Before
drawing conclusions about an actual car, check its identity, wheel
diameter and inertia, brake rig, loading, pressure, location, rail
condition, speed reference and clock synchronization independently.
The model omits lateral dynamics, independent left and right loads,
suspension, temperature-dependent friction and heat partition.
It cannot predict flats, wear, thermal damage or safe stopping distance.

With `FRR_TWIN` and Chromium configured as above, reproduce the example,
the paired sweep and the offline controls with these commands.

```sh
node tools/public_rail/test_wheels.cjs
node tools/public_rail/test_wheels.cjs --limits
export FRR_SHOTS="$(mktemp -d "$BUILD_SSD/scratch/wheels.XXXXXXXX")"
node tools/public_rail/test_wheels.cjs --sweep
node tools/public_rail/test_wheels.cjs --browser
unset FRR_SHOTS
```

The sweep writes `wheel-sweep.json`. Set `FRR_SWEEP_COMPARE` to its
absolute path when running the sweep against another edition.

### What happens when motor torque reverses?

Open **`franken_railroads/Start.html` → Geared drive** on either prepared
drive. Bookmark `Start.html#geared` to open the cutaway directly.
The launcher itself defaults to distributed power. Older build directories
and files named `archived-*.html` are historical or rebuild inputs.

1. Start with the first axle. The train enters at 18 mph with one ET44AC
   and six 28,600-gallon tank cars at 35% rated payload. At 4 s the
   command goes from full continuous traction to full dynamic brake.
   At 8 s it returns to full traction. The sign of the transmitted torque
   can lag the command.
2. Choose **First reversal** and **Gear mesh**. Drag the fine time control
   back one step. At 4.14475 s the shaft is in free play. At 4.145 s the
   opposite flank engages. Play the window at 1/200 speed. Gold shows
   transmitted torque, blue shows electric torque reflected to the axle
   and pink dashes show the matched locked shaft. The shaded band on
   the lower plot is the free range of relative travel.
3. Choose **Peak load** to inspect the largest absolute transmitted torque
   on this axle over all accepted steps. **Full trial** returns to the
   50 Hz clock. Select a time and choose **Resolve 100 ms** for another
   window. At the start or end the window is clipped to available steps.
   Select another unit or axle to inspect its own history.
4. **Compare rigid drive** reruns both controls below. Change clearance,
   shaft stiffness, damping, adhesion, payload or command sequence to
   test sensitivity. Under **Individual cars and coupler slack**, this
   option also works with remote power, freight air brakes and freight
   wheel rotation. Each powered axle has its own motor state.
5. **Save trial · JSON** while inspecting the event. The download includes
   `drive.axles` with per-axle extrema and flank counts, the 50 Hz frames,
   the selected `drive_window` with its cursor and solver samples, and
   `drive_comparison` if requested. Leaving a window clears it. Changing a
   model input invalidates comparisons and the previous download link.

#### How to interpret the comparison

The **locked shaft** control gives the strongest comparison here. It uses
the same electrical effort limits and the same combined inertia. It forces
the motor and wheel to keep a fixed speed ratio. The comparison subtracts
the torque accelerating the rotor to recover the load at the shaft.
The **original rigid** trial retains the previous command-dependent limiter
and reports input torque on the combined inertia. Its difference includes
the change in limiter behavior and the measurement location. Only compare
extrema across complete trials. A stopped train keeps its shorter history
and reason. The viewer withholds unmatched differences.

In the preset, the first axle switches flanks twice. At 4.150 s the
calculated shaft torque is −9.051 kN·m against −3.380 kN·m when locked.
This **5.671 kN·m instantaneous difference** is the largest in the 100 ms
window around the first reversal. The largest absolute torque over the
whole run on that axle is 41.548 kN·m at 9.389 s. The two comparisons
answer different questions.

| Integration step | First opposite flank | Largest simultaneous difference in window | Peak on first axle | Total modeled drive damping loss |
| ---: | ---: | ---: | ---: | ---: |
| 500 µs | 4.145 s | 5.737 kN·m | 41.573 kN·m | 89.35 J |
| 250 µs | 4.145 s | 5.671 kN·m | 41.548 kN·m | 86.22 J |
| 125 µs | 4.145 s | 5.636 kN·m | 41.535 kN·m | 84.73 J |

**Sensitivity experiment.** Hold the preset fixed at eastbound station
60,889 m, with slip control, rolling resistance 0.002, baseline μ 0.34,
26 m patch starting 18 m ahead, damping 24 kN·m·s/rad and 250 µs steps.
Cross 0, 0.6 and 1.2 mm total clearance with 4, 12 and 24 MN·m/rad
stiffness and patch μ of 0.025, 0.09 and 0.18. All 27 combinations and
both controls completed 12 s. Each peak covers 48,000 accepted steps
on each of six powered axles. Differences below are geared minus locked.

| Quantity | Lowest difference | Highest difference | Positive cases |
| --- | ---: | ---: | ---: |
| Peak absolute shaft torque | −5.48 N·m | +17.72 N·m | 15/27 |
| Peak absolute powered slip | −0.02775 m/s | +0.00764 m/s | 18/27 |
| Lead exit speed | −0.00176 m/s | +0.00085 m/s | 20/27 |
| Positive motor work | −0.376 kJ | +2.180 kJ | 24/27 |
| Absorbed motor work | −5.233 kJ | +10.797 kJ | 6/27 |

The original rigid comparison yielded +61 to +148 N·m in **all 27**
cases. It would be misleading to attribute that increase to backlash.
The 50 Hz display missed up to 1.09 N·m of the global geared peak in
this sweep. It does miss the time of the brief flank change. The peak
shift between the two finest steps on the first axle alone is about
13 N·m, comparable to many of the whole-run differences. The sign of
such small changes is a poor basis for design decisions.

#### Mechanics, provenance and limits

The [axle solver](tools/public_rail/axles.js) uses the same contact and
longitudinal vehicle models described above. The [drivetrain](tools/public_rail/drivetrain.js)
reuses the angular form of the [backlash law](tools/public_rail/coupling.js)
from FrankenSim `crates/fs-time/src/lie/gyrostat/rotors/backlash.rs` at
`12ff9346957c8e31bee7763d2f09ff585e01c3c6`. This is a JavaScript
reduction of the pinned law. No native solver runs in the browser.

* Let `g = 83/20` from the [secondary configuration](https://thedieselshop.us/Data%20ET44AC.HTML).
  Both reported speeds count forward travel as positive. The external
  gears turn in opposite visual directions. Let `u = motor angular speed / g`,
  `ω = wheel angular speed`, `M = g × motor torque` and `T = shaft torque`.
  The equations are `J du/dt = M − T` and `I dω/dt = T − rF` for contact
  force F and wheel radius r. The defaults assume wheel inertia I of
  540 kg·m² and reflected rotor inertia J of `14 × g²` kg·m². Each enters once.
* The shaft starts unloaded at the center of the gap. Integrate `u − ω`
  to obtain relative travel in radians. The free half-angle is half the
  total pitch-line clearance divided by the assumed 0.332 m gear pitch
  radius. Beyond either flank the excess angle twists a linear spring.
  Its potential secant supplies mean torque over the step. A dashpot
  resists further loading only. The solver iterates shaft torque, motor
  power limit and rail reaction together at the vehicle midpoint.
* Electric torque follows the existing lag and slip response. Its sign
  selects the traction or dynamic-braking ceiling, with low-speed brake
  fade. The model allocates the effort and power bounds equally across
  six motors, uses the larger absolute rotor speed at the step endpoints
  for the power bound and assumes lossless gearing apart from the
  modeled damping. Motor work uses the midpoint rotor speed. Stored
  elastic energy, irreversible loss, contact heat and coupler losses
  are tracked separately. No temperature or fuel curve follows from them.
* [FrankenThreeD](tools/public_rail/render.js) places the cutaway in the
  selected truck. The near wheel and sideframe are removed from view.
  The opposite wheel follows the gear. A massless pinion follows the
  rotor through free play and stays on the engaged flank while the shaft
  twists. The teeth use an assumed 8 mm module and 20° pressure angle.
  The castings, windings, materials and inspection marks are illustrative.
  Only the inspected drive updates every 250 µs in the detail trace.
  The surrounding train follows the nearest available 20 ms frame.

#### Test a paired tachometer record

Supply local JSON to the observation control. The following is a format
example with synthetic numbers. Count unit and axle from one in head-first
order. List one-based powered vehicle positions in `powered_slots`.

```json
{
  "schema": "frr.drive-observations/v1",
  "unit_id": "synthetic",
  "source": "arithmetic only",
  "time_zero": "command",
  "cars": 6,
  "powered_slots": [1],
  "unit": 1,
  "axle": 1,
  "rows": [
    {"seconds": 0, "wheel_rad_s": 14, "motor_rpm": 610},
    {"seconds": 4.145125, "wheel_rad_s": 16, "motor_rpm": 705}
  ]
}
```

Each row must give both speeds at one timestamp, strictly increasing
from the command edge and within accepted time. The viewer interpolates
between solver steps, then reports model minus observed bias, RMSE and
maximum absolute error for each channel. The sensor baseline predicts
motor rpm directly from **observed** wheel speed and the ratio. This is
a separate check from the locked simulation. No clock offset is fitted.

No paired field record or as-built gear drawing was used here. Assessing
a particular locomotive requires its gear and wheel dimensions, rotor
and wheel inertia, clearance and torsional response, controller and
motor maps, actual commands and synchronized shaft and wheel records.
Use independent runs to check residuals against sensor uncertainty.
The present experiment cannot establish tooth stress, durability,
equipment condition or operational limits.

Run the following offline with the viewer and browser paths set as above.
The sweep writes `geared-sweep.json`. The browser test saves the cutaway,
tooth close-up, trace, mobile view and JSON trial. Set `FRR_SWEEP_COMPARE`
to the first sweep file when checking a second edition in a fresh directory.

```sh
export FRR_SHOTS="$(mktemp -d "$BUILD_SSD/scratch/geared.XXXXXXXX")"
node tools/public_rail/test_drive.cjs --sweep
node tools/public_rail/test_drive.cjs --browser
node tools/public_rail/test_render.cjs --browser
unset FRR_SHOTS
```

### How does a dip change traction?

Choose **Suspension** from **Axle dynamics** in the [current viewer](#compare-distributed-power-on-the-mojave-corridor).
For a direct bookmark open `Start.html#suspension` in a new tab.
The preset couples one geared ET44AC and six tank cars at 35% rated load.
It starts at 18 mph, 60,889 m along the eastbound alignment, with a full
traction request and individual wheel slip control. A 5 mm dip, 1.2 m
long, begins 18 m ahead of the pilot. The assumed low-adhesion patch
starts there too. These are deliberately coincident experimental inputs.

1. Choose **Axle 2** in **Primary suspension**, then **Lightest load**.
   The minimum is **290.56 kN at 2.60425 s**. The ordinary 50 Hz trace
   bottoms out at 294.61 kN. Axle 1 happens to reach its minimum exactly
   on a display frame. Check the individual axles before drawing a
   conclusion from a replay.
2. **Rail input**, **Lightest load** and **Heaviest load** each open a
   200 ms window around the event, clipped at the ends of accepted time.
   Scrub the lower slider or play at 1/200 speed. The gold curve shows
   the total vertical force on the wheelset. Blue dashes give the imposed
   height, green the wheel movement and white the spring travel. A positive
   travel extends the spring. The largest load may precede the dip.
3. In the FrankenThreeD cutaway the journal, lower seats and damper bodies
   follow the axle. The upper seats and rods follow the truck. The gold
   index moves past 5 mm marks. Positions use actual modeled travel.
   The view replaces one truck frame with a schematic section. Its castings,
   clearances and spring layout are illustrative. The rail mesh includes
   the imposed offset. It omits elastic rail deflection under the wheel.
   During slow replay this unit's distance, vertical state and selected
   wheel angle follow the solver. Other vehicles keep the nearest 20 ms
   frame's spacing, suspension state and rotation.
4. **Compare flat rail** removes only the height disturbance. The same
   grade, command history, low adhesion, load, damping and suspension model
   remain active. **Full trial** restores the whole train clock. **Save
   trial · JSON** includes the comparison and any active event window.
   Changing an input clears prior results. If the support force reaches
   zero, integration stops before that step. Incomplete pairs have no
   reported difference. There is no impact or recontact model.

#### Reading the experiment

The nominal dip reduced the minimum load across the six powered axles
from 296.63 to 284.78 kN. Peak absolute slip rose from 0.654 to 0.668 m/s.
These extrema can belong to different axles and times.

For a separate sensitivity check we paired **27** 12 s trials with their
flat controls. We held depth at **8 mm**, varied length over 0.6, 1.2
and 3 m, and multiplied primary and secondary damping by 0.5, 1 and 2.
Each speed below covers all nine length and damping combinations. Load
bounds span every axle and accepted step. Δ slip is the trial peak
absolute rim slip minus the corresponding flat peak.

| Entry (mph) | Min–max axle load (kN) | Δ slip range (m/s) | Pairs with lower peak slip |
| ---: | ---: | ---: | ---: |
| 12 | 216.27–397.43 | −0.02170 to +0.02675 | 3/9 |
| 18 | 182.94–420.31 | −0.00996 to +0.03299 | 3/9 |
| 30 | 31.04–659.44 | +0.00324 to +0.02436 | 0/9 |

All 27 pairs finished. Peak slip fell in six and increased in 21.
The largest absolute vertical energy imbalance in the 54 runs was
below 0.000001 J. A separate 10 mm by 0.6 m trial at 30 mph lost
support on the first axle. That stop identifies a model boundary.
None of these results establishes a permissible defect size, safe speed
or actual suspension response.

#### Equations and assumptions

Each locomotive adds 12 degrees of freedom about loaded equilibrium.
Six wheelsets move vertically. Each truck and the deck move vertically
and pitch. Up and nose-up are positive. Truck centers use the existing
photo estimate or the selected override. Both rails have the same input
in this preset. For separate rails and roll use [Crosslevel](#what-can-an-axle-average-hide).
The symmetric preset omits roll, yaw, independent contact, suspension
end stop or nonlinear wheel impact. The grade sets the static normal
load. This experiment does not excite the suspension with grade breaks
or terrain samples.

| Hypothesis | Stiffness per attachment (MN/m) | Damping (kN·s/m) | Count |
| --- | ---: | ---: | ---: |
| Deck to truck center | 10 | 320 | 2 |
| Truck to wheelset | 4 | 50 | 6 |
| Wheelset to imposed rail support | 125 | 120 | 6 |

Each wheelset is assigned 2,200 kg, each truck frame 10,000 kg and the
deck the remainder of nominal mass. Pitch inertia is mass times squared
radius of gyration, 1.55 m for the truck and 6 m for the deck. These
values and rates have no ET44AC calibration. The default offset over
the dip is `−depth · sin²(π x / length)`, with x measured from entry.
Every wheel uses its own station, including the actual displacement of
its locomotive and one step predicted at the previous accepted speed.

[The vertical solver](tools/public_rail/suspension.js) specializes
FrankenSim `crates/fs-time/src/galpha.rs` and `stage.rs` at
`3a6c13fcd1b31f35d2f444b438afc06511c7da7d` to a linear system with
spectral radius one. This is a JavaScript reduction. The Newmark
coefficients are γ = 1/2 and β = 1/4. The solver factors
`M + h C / 2 + h² K / 4` once, solves for midpoint velocity, advances
displacement by `h v_mid` and reflects velocity about the midpoint.
At the 0.25 ms default step the prior accepted tractive and drawbar
forces supply pitch moment. The resulting mean vertical reaction
plus one sixth of projected weight sets each longitudinal friction
limit for this step. Static transfer is disabled in this mode.

The vertical work balance is separate from the longitudinal one.
For each attachment, extension is `B q − y`. Only rail supports have
a moving base y. Work from the dynamic reaction times base displacement
plus pitch moment times pitch increment pays for changes in kinetic
and spring energy and the sum of `h c (extension rate)²`. This checks
the prescribed excitation and the numerical integration. It cannot
validate the rates or establish total vehicle energy across the two
partitioned solves.

#### Bring a profile and paired observations

Load local JSON in **Rail profile**. The following small example is
synthetic. It uses meters along the direction of travel from the initial
pilot and signed millimeters relative to the local rail tangent.

```json
{
  "schema": "frr.rail-profile/v1", "profile_id": "hollow",
  "source": "Synthetic triangle", "datum": "initial_pilot", "positive": "up",
  "rows": [
    {"station_m": 18, "offset_mm": 0},
    {"station_m": 18.8, "offset_mm": -5},
    {"station_m": 19.6, "offset_mm": 0}
  ]
}
```

The viewer linearly interpolates 3 to 10,000 ordered samples and assumes
zero disturbance outside zero-valued ends. Stations must be within
0–5,000 m, spaced at least 50 mm apart. Magnitude is limited to 15 mm,
slope to 8% and file size to 2 MB. These are input bounds. A refusal
restores the synthetic input and displays the reason.

The sensor upload accepts the following paired window format. Values
below exercise the importer and have no evidentiary value.

```json
{
  "schema": "frr.ride-observations/v1", "profile_id": "hollow",
  "unit_id": "test", "source": "Synthetic channels", "time_zero": "command",
  "positive": "up", "unit": 1, "slot": 1, "axle": 1,
  "rows": [
    {"start_s": 2.400125, "end_s": 2.400625, "normal_N": 306000, "deck_mps2": 0.05},
    {"start_s": 2.49025, "end_s": 2.4905, "normal_N": 300000, "deck_mps2": 0}
  ]
}
```

Identify the same profile, powered unit, train position and axle. Indices
start at one. Use 2 to 10,000 disjoint intervals inside accepted time,
each at least one step wide. Supply mean load over both wheels and mean
deck-center vertical acceleration with gravity removed. The replay
integrates overlap with every solver interval and reports duration-weighted
bias and RMSE plus maximum absolute error, model minus observation. It
fits no time shift. Matching IDs alone cannot establish sensor calibration,
consist identity or alignment. Obtain independent synchronized runs and
measured rates, masses and geometry before applying results to a real unit.

The JSON download contains `input.ride`, `ride.design`, per-unit statistics
and vertical work, `frames[].ride`, any `ride_window`, `ride_comparison` and
sensor `comparison`. Displacements are in meters and rotations in radians.
The full local profile and observation details travel with the export.
To reproduce the checks offline, set the browser and viewer paths as above.

```sh
export FRR_SHOTS="$(mktemp -d "$BUILD_SSD/scratch/suspension.XXXXXXXX")"
node tools/public_rail/test_ride.cjs --sweep
node tools/public_rail/test_ride.cjs --browser
node tools/public_rail/test_render.cjs --browser
unset FRR_SHOTS
```

Set `FRR_SWEEP_COMPARE` to the first `suspension-sweep.json` when running
the sweep against a second edition. The check compares all reported fields.

### What can an axle average hide?

Open **`franken_railroads/Start.html` → Crosslevel**. The permanent link
for this view is `Start.html#crosslevel`. The question is whether replacing two different rail
heights by their average changes the predicted lightest wheel load.
All numbers below are **hypothetical model responses**.

1. Choose **Lightest load** on axle 1. At 2.37875 s the left wheel
   carries **155.93 kN** and the right **91.88 kN**. Halving the axle
   total of 247.81 kN would assign about 124 kN to each wheel. The
   50 Hz train replay also misses the right minimum, showing 93.36 kN.
   The event slider advances one 0.25 ms solver step at a time.
2. Read **left** and **right** facing the pilot. Mint is left, dashed
   gold is right. The top graph shows loads on a common scale, the
   lower graph shows the two imposed rail heights. The time of maximum
   roll can differ from the lightest wheel event. Move through the
   200 ms window and compare the spring travel at each journal.
3. **Both wheels** isolates that wheelset in the FrankenThreeD scene.
   The truck frame, other vehicles and motor housing are hidden to
   expose both springs, the shaft and two schematic bearing cages.
   The geared option also shows the 83-tooth driven gear. The cage
   centers orbit at half the inner race surface speed assuming pure
   rolling and a fixed outer ring. These bearings illustrate motion.
   They add no friction or independent inertia. Choose **Left journal**
   or **Right journal** for the damper and travel scale. The remaining
   consist reappears. The display uses the actual small angles without
   amplification. Rail geometry shows the imposed input and omits
   elastic indentation, so judge contact from the computed force.
4. **Compare mean rail** runs a second train with both rails at the
   pointwise mean height. It keeps the friction strip on the selected
   side and solves the dynamics again. **Save trial · JSON** includes
   `ride_comparison`, the currently selected `ride_window` if open,
   per-wheel `pair.left` and `pair.right` readings, the roll parameters
   and the work balance. **Full trial** restores 50 Hz playback.
5. Try swapping **Dip on** and **Loco patch** to mirror the experiment.
   Swap only one to change their relative position. The label refers
   to locomotives. Freight wheels, when enabled, still use an aggregate
   patch. **Suspension** returns to the original symmetric dip and flat
   control. Changing the input invalidates comparisons and old downloads.

#### A matched two-rail experiment

One ET44AC with six 35%-loaded tank cars starts at 18 mph, 60,889 m
along the eastbound model. The command is full continuous traction with
slip control and the geared drive. The right rail falls 8 mm and recovers
over 0.6 m. The left stays level. A 26 m patch changes μ from 0.34 to
0.09 on the left alone. Both disturbances start 18 m ahead. The matched
control has a 4 mm dip on each rail. The minima in the table span all
12 powered wheels over the accepted 12 s. Peaks can occur at different
times and on different axles.

| Modeled quantity | Separate rails | Mean on both |
| --- | ---: | ---: |
| Lightest wheel (kN) | 91.881 | 123.805 |
| Heaviest wheel (kN) | 199.188 | 187.042 |
| Peak absolute wheelset roll (mrad) | 5.564 | 0 |
| Peak absolute rim slip (m/s) | 0.21696 | 0.21185 |
| Deck center vertical RMS (m/s²) | 0.008255 | 0.008255 |

Here a nearly identical center acceleration hides a **31.92 kN**
difference in the minimum wheel load. Step refinement over the first
3 s moves the first right minimum from 91,880.74 N at 4 kHz to
91,880.90 N at 8 kHz. The peak slip contrast changes from +0.00511 to
+0.00474 m/s. Small changes in slip require particular caution.

The sweep pairs all **18** combinations of 12, 18 and 30 mph, 0.6,
1.2 and 1.8 m length, and 5 and 10 mm right dip. All other preset
inputs stay fixed. **17/18** pairs finished. Across those 17 the
active minimum ranged from 76.11 to 145.19 kN. The minimum fell by
3.12 to 39.90 kN relative to the mean control. Peak slip differences
ranged from −0.00144 to +0.03290 m/s. The largest absolute roll work
residual across accepted steps of the 18 active runs was below 5 × 10⁻¹¹ J.

| Entry (mph) | Completed pairs | Change in lightest load (kN) | Pairs with higher peak slip |
| ---: | ---: | ---: | ---: |
| 12 | 6/6 | −29.15 to −4.69 | 6/6 |
| 18 | 6/6 | −39.90 to −3.12 | 6/6 |
| 30 | 5/6 | −35.63 to −6.48 | 4/5 |

At 30 mph with the 10 mm by 0.6 m dip, axle 2 still carried about
141 kN when the proposed right reaction became nonpositive. The model
stopped at **1.6725 s** just before that step. The mean control completed
12 s. The rejected candidate is recorded separately in `ride.refused`.
It never enters the accepted trace, and the comparison reports no delta.
This detects the boundary of the continuous-contact equations. The
[separation experiment](#does-zero-wheel-load-mean-a-gap) repeats that
input with a support that can unload. Neither mode predicts a safe speed.

#### How the two sides interact

The [suspension solver](tools/public_rail/suspension.js) adds nine roll
angles to the 12 vertical and pitch coordinates per powered unit. Both
blocks use the [same midpoint reduction](#equations-and-assumptions) of
FrankenSim. Linear symmetric spring pairs allow their mean and difference
equations to be solved separately. Each side has half the listed pair
stiffness and damping. Positive roll raises the right side. The deck,
truck and wheelset roll radii of gyration are assumed to be 1.35, 1.10
and 0.76 m. Secondary and primary half spacings are 1 and 1.042 m.
The contact arm b is half the rendered rail center spacing, computed
from the configured gauge plus 74 mm.

For imposed heights L and R, the vertical input is `(L + R) / 2`.
The roll input is `d = (R − L) / 2`. The rail spring in the roll block
has extension `b θ − d`. Its signed reaction D is the right force minus
the left. With total axle load N, the two loads are `(N − D) / 2` and
`(N + D) / 2`. Track work in this block sums `D Δd` over the six
axles and balances the change in roll kinetic and elastic energy plus
damping. The export stores the **full** crosslevel R − L in meters.

The [contact solver](tools/public_rail/axles.js) keeps two independent
FrankenSim-derived two-region slip histories on a common wheelset. Each
uses its own normal force, coefficient, elastic storage, dissipation and
patch renewal. The summed longitudinal force and tangent stiffness enter
one angular momentum solve. The exported axle μ is the load-weighted
coefficient. Each wheel's own μ and longitudinal force are in `pair`.
The Crosslevel preset stops at proposed loss of contact. Both modes omit
lateral and flange contact, hunting and yaw from unequal traction.
The geometry, spring rates, roll
inertias and adhesion assumptions still need measurements. No field
record in this experiment validates them for a particular ET44AC.
The separate archived train comparison has five timed positions and
one exit speed. It supplies no wheel forces or paired rail heights.

#### Compare two measured channels

Load a **Rail profile** with both offsets in the same row. These
synthetic examples use the [same station, sign, interpolation and
input bounds](#bring-a-profile-and-paired-observations) on each rail.
Zero station is the initial pilot. The file must identify the direction
used to name the two rails.

```json
{
  "schema": "frr.rail-pair/v1", "profile_id": "paired",
  "source": "Synthetic opposing offsets", "datum": "initial_pilot",
  "positive": "up", "facing": "pilot",
  "rows": [
    {"station_m": 18, "left_mm": 0, "right_mm": 0},
    {"station_m": 18.4, "left_mm": 2, "right_mm": -4},
    {"station_m": 19, "left_mm": 0, "right_mm": 0}
  ]
}
```

In the sensor upload, supply simultaneous **mean upward wheel forces**
in newtons. Unit counts powered units, slot counts all vehicles and
axle counts from the front of the unit. All three start at one.

```json
{
  "schema": "frr.crosslevel-observations/v1", "profile_id": "paired",
  "unit_id": "fixture", "source": "Synthetic time windows",
  "time_zero": "command", "positive": "up", "facing": "pilot",
  "unit": 1, "slot": 1, "axle": 1,
  "rows": [
    {"start_s": 2.367125, "end_s": 2.368375, "left_N": 154000, "right_N": 140000},
    {"start_s": 2.39625, "end_s": 2.4165, "left_N": 165000, "right_N": 151000}
  ]
}
```

Use 2 to 10,000 ordered, disjoint windows inside accepted time, each
at least one step long. The comparator integrates the actual fraction
of each step in a window. Bias, RMSE and maximum absolute error use
model minus observation for the left, right and right-minus-left loads.
Bias and RMSE weight by duration. There is no clock alignment or gain
fitting. Check instrument calibration, direction, vehicle identity and
command history separately. A matching profile ID alone cannot verify
those details.

The prepared SSD keeps the historical Crosslevel trial, sweep and
screenshots in `franken_railroads/evidence-0097/`. These files record
the BDX-0097 experiment. Launch the current simulator from `Start.html`.

To reproduce the experiment use the same offline environment as the
suspension checks. Set `FRR_TWIN` to the directory containing the
current page. With `FRR_SHOTS` set, each command needs fresh output
names. Set `FRR_SWEEP_COMPARE` to the first `twist-sweep.json` to
compare all reported fields with a second edition.

```sh
node tools/public_rail/test_twist.cjs --sweep
node tools/public_rail/test_twist.cjs --browser
node tools/public_rail/test_render.cjs --browser
```

### Does zero wheel load mean a gap?

Open **`franken_railroads/Start.html` → Separation**. The direct link is
`Start.html#separation` on either drive.
The BDX-0098 experiment separates three questions. When does a wheel
stop carrying load? Does it clear the rail? How quickly does force
build when it comes back?

In the preset the first right wheel reaches zero mean load at **0.99775 s**.
Clearance starts about **0.82 ms later**. The model still allows the
left wheel to pull on the shared axle. These are **HYPOTHESIS** results
from an uncalibrated model. None of the wheel forces, gaps or impulses
below were observed on a locomotive.

1. The cutaway opens at the first gap's peak, **1.003 s**. At that
   instant the left wheel carries 163.12 kN and supplies 11.61 kN of
   traction. The right wheel has a 1.548 mm gap and supplies zero
   traction. Look toward the pilot. Left is mint and right is dashed
   gold. Use the readouts for clearance. The 3D rails follow the imposed
   geometry without the modeled elastic indentation.
2. Under **Primary suspension**, use **Lightest load**, **Opening step**,
   **Peak gap** and **Return** on axle 1. The opening and return buttons
   select the first accepted endpoint on the new side of the crossing.
   The description interpolates the crossing inside that step. The
   window contains up to 801 endpoints spaced 0.25 ms apart. Click the
   chart, use the slider's arrow keys, or run it at 1/200 speed.
3. Choose **5 ms reload**. The clock now reads milliseconds from return.
   This 20 ms view has up to 81 endpoints and shades the integration
   interval. The last plot accumulates normal impulse. The first
   returning step contributes **5.30 N·s**. The first five milliseconds
   contribute **1,307.39 N·s**. This includes ordinary load after return.
   It is sensitive to the assumed contact law and the integration window.
4. Choose the second opening. Its peak is 6.788 mm at 1.032 s, after
   axle 1 has left the dip. **Largest gap** searches all powered units
   and finds the second opening on axle 2 at 1.13175 s, **6.856 mm**.
5. **Find a gap missed at 50 Hz** takes you to axle 6. The wheel clears
   the rail at 1.912406 s and returns at 1.919878 s. The dots on the gap
   chart show the 50 Hz observations of the model. The train frames at
   1.90 and 1.92 s both have zero gap. **Full trial** restores that clock.
6. **Compare continuous contact** keeps the rails, rates, friction,
   controller, drive, train and commands fixed. The Crosslevel equations
   stop at 0.9975 s before accepting a negative right reaction, with
   about 155 kN still on axle 1 in the rejected step. The viewer withholds
   full-run differences. The **Crosslevel** preset retains its original
   18 mph inputs and mean-rail comparison.

#### When the answer changes

One ET44AC and six tank cars at 35% load start eastbound at station
60,889 m. The command is full continuous traction with individual
slip control, the geared drive and 12 mm coupler slack. A right-rail
sinusoidal dip 10 mm deep and 0.6 m long starts 18 m ahead of the
initial pilot. A 26 m patch on the **left** begins at the same station,
reducing μ from 0.34 to 0.09. Both perturbations are synthetic. The
preset enters at 45 mph.

Change only **Entry speed** to **30 mph**. This repeats the case that
stopped the continuous-contact study at 1.6725 s. Here the compression-only
solve finishes 12 s. Ten individual wheel steps have zero load, yet
every endpoint remains compressed by at least 0.042 mm in those steps.
During unloading the damper can cancel the elastic reaction before the
spring has extended to its free length.

**Main sweep.** Pair all 18 combinations of three speeds, two lengths
and three depths with continuous-contact controls. Each complete trial
has 12 powered wheels × 48,000 accepted steps. Count each opening once,
including any still open at the cutoff. Count it as missed if no 20 ms
sample falls at an open endpoint. Peak loads are maxima of individual
step means. The six rows below include all combinations.

| Speed (mph) | Length (m) | Depth (mm) | Active / controls finished | Zero-load / open wheel steps | Openings / returns | Missed at 50 Hz | Largest gap (mm) | Peak load (kN) |
| ---: | ---: | ---: | :---: | :---: | :---: | ---: | ---: | ---: |
| 18, 30, 45 | 1.2 | 5, 8, 10 | 9 / 9 | 0 / 0 | 0 / 0 | 0 | 0 | 222.50 |
| 18 | 0.6 | 5, 8, 10 | 3 / 3 | 0 / 0 | 0 / 0 | 0 | 0 | 208.28 |
| 30 | 0.6 | 5, 8, 10 | 3 / 2 | 10 / 0 | 0 / 0 | 0 | 0 | 349.96 |
| 45 | 0.6 | 5 | 1 / 0 | 166 / 143 | 6 / 6 | 3 | 0.742 | 369.51 |
| 45 | 0.6 | 8 | 1 / 0 | 487 / 443 | 12 / 12 | 6 | 4.133 | 495.88 |
| 45 | 0.6 | 10 | 1 / 0 | 658 / 616 | 12 / 12 | 1 | 6.856 | 583.00 |

All **18/18** active runs finished. Of **10,368,000** accepted wheel
steps, 1,321 had zero mean load and 1,202 ended with clearance.
**30/30** openings returned and completed their reload windows, with
zero interrupted events. The slow replay missed **10/30** openings.
Across the **14/18** complete pairs the largest absolute difference
in minimum or maximum wheel load was below 0.000001 N. The four early
control stops are excluded from those differences. At 45 mph the
continuous model stopped at 1.02375, 0.99875 and 0.9975 s respectively
for the three short dips.

**Unmeasured rates matter.** Keep the 10 mm × 0.6 m input. Change
**Rail stiffness** and **Rail damping** independently. These multiply
the effective wheel-to-rail rates. **Suspension damping** changes the
primary and secondary dampers separately from those rail rates. The
table gives **opening count / largest gap in mm** over the first 3 s.
All six axles passed the input in every active run.

| Speed (mph) | Rail stiffness | Damping 0.5× | Damping 1× | Damping 2× |
| ---: | ---: | ---: | ---: | ---: |
| 30 | 0.5× | 6 / 0.733 | 0 / 0 | 0 / 0 |
| 30 | 1× | 6 / 0.348 | 0 / 0 | 0 / 0 |
| 30 | 2× | 6 / 0.269 | 6 / 0.174 | 2 / 0.016 |
| 45 | 0.5× | 12 / 2.407 | 2 / 0.115 | 0 / 0 |
| 45 | 1× | 18 / 9.507 | 12 / 6.856 | 12 / 3.396 |
| 45 | 2× | 24 / 11.295 | 18 / 9.101 | 14 / 5.956 |

At 30 mph, halving damping alone changes the result from no gap to
six openings. At 45 mph, softening the support and doubling damping
eliminates the modeled gaps. Repeating all 18 settings at 8 kHz kept
the same opening, return and missed-event counts in each cell. The
largest changes in the cell maxima were 0.00421 mm and 0.560 kN.
The factors are design probes. They have no assigned probabilities
and give no operating threshold.

#### How a wheel leaves and returns

The [support solver](tools/public_rail/unilateral.js) uses the
[FrankenSim midpoint reduction](#equations-and-assumptions) for the
21 internal coordinates on each powered unit. The contact law below
is a local modeling choice. The two sides interact through both the
heave and the roll of their common wheelset.

* The default support has `k = 62.5 MN/m` and `c = 60 kN·s/m` per
  wheel. At entry each supports one twelfth of the grade-normal weight
  P₀ of the locomotive, about 158.44 kN per wheel. Hold that reference
  indentation fixed. A change in projected gravity acts on each deck,
  truck and wheelset mass. The imposed dip is separate from the nominal
  grade.
* For rail height H, wheelset heave z, roll θ, arm b = 0.7545 m and
  side sign σ (right +1, left −1), signed compression is
  `x = P₀/(12 k) + H − z − σ b θ`. Clearance is `max(0, −x)`. Only
  compression stores energy, `U(x) = k max(0,x)² / 2`.
* Over a step of length h from x to y, the elastic force is the
  secant `[U(y) − U(x)] / (y − x)`, using the derivative at equal
  endpoints. Add `c [max(0,y) − max(0,x)] / h`. Clip the sum at zero.
  This gives the **preceding step's mean force F**. Dissipation is
  `F (y − x) − [U(y) − U(x)]`, including steps limited by zero force.
  A step can carry some impulse and finish with an open gap.
* Remove the bilateral rail links before factoring the internal
  matrices. Iterate all 12 reactions through the two midpoint solves
  until the largest change is at most 10⁻⁷ N. If 32 updates are
  insufficient the solver raises an error. The vertical balance includes work from both
  moving rails, the equilibrium preload, changes in projected weight
  and the delayed pitch moment. It accounts for kinetic and elastic
  energy changes, suspension damping and support loss. The largest
  absolute cumulative residual in the main sweep was below 6.5 × 10⁻⁹ J.
* Each [longitudinal patch](tools/public_rail/axles.js) uses its own
  mean force to cap traction on the shared shaft. With zero force it
  transmits no traction. At zero load or an open endpoint any remaining
  elastic shear is released once. The model books that energy separately
  from heat and patch renewal. The vertical and longitudinal balances
  remain separate. The imposed rail input does work without debiting
  an equivalent longitudinal resistance.
* Only accepted steps enter the event list. Opening and return times
  use linear interpolation of signed compression. Peak clearance uses
  the largest accepted endpoint. Closing speed is the compression
  change divided by h in the returning step. Reload integrates F over
  the first 5 ms from return, counting the first closing step's full
  impulse and prorating the last step over its contacting portion.
  An unmatched opening leaves return fields null. A second opening or
  cutoff during reload leaves the full impulse null.

#### Time resolution and evidence

The same 12 events on six right wheels occur at 1, 2, 4 and 8 kHz
over the preset's first 3 s. These are maximum absolute differences
across corresponding events against the 8 kHz run.

| Rate | Opening (µs) | Return (µs) | Peak gap (mm) | Closing speed (m/s) | 5 ms impulse (N·s) |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 kHz | 49.88 | 134.40 | 0.06055 | 0.11100 | 16.845 |
| 2 kHz | 35.12 | 51.97 | 0.01886 | 0.07963 | 3.330 |
| 4 kHz | 13.82 | 19.26 | 0.00692 | 0.04894 | 0.818 |

The peak step load changes from 583.004 to 583.226 kN between 4 and
8 kHz. Released shear energy changes from 0.807 to 0.150 J, so its
partition is particularly step-sensitive. A small work residual alone
cannot establish physical accuracy. The model treats the rail as a
prescribed point support. Wheel and rail flexibility, the contact
footprint, lateral and flange forces, material damage and measured
return damping remain unresolved. These results cannot establish
derailment risk, safe speed or the response of a specific ET44AC.

#### Export a return or compare instrument readings

**Save trial · JSON** records the inputs, edition, build ID, profile
digests, assumptions and 50 Hz frames. The two closer views add the
currently selected solver window. Use **Full trial** to leave that
window. Changing the inputs discards the old comparison.

| JSON field | Meaning |
| --- | --- |
| `input.ride.unilateral` | Enables independent compression-only contacts on paired rails. The optional `rail_k_factor` and `rail_c_factor` take 0.5, 1 or 2. |
| `ride.unilateral.events` | Unit, vehicle slot, axle and side, opening and return steps and times, peak gap and time, duration, closing speed, impulses and `sampled_50Hz`. Unit, slot and axle start at one. |
| `ride.units[].support` | Initial preload per wheel, work terms, stored energy change, damping loss and solver residuals. |
| `frames[].axles[].pair` | Left and right normal and tractive forces, gap, compression, friction coefficient, elastic shear energy and heat. Axle μ is null if the whole axle is unloaded. |
| `ride.unilateral.released_shear_J` | Cumulative tangential energy released through the last accepted step. Each train frame gives the running amount in `separation_J`. |
| `ride_window.reload` | In the 20 ms view, the selected return and a sample for each contributing step, including time covered, mean force, impulse increment and running sum. |
| `ride_comparison` | Matched control, any rejected candidate and the full-run difference or null. |
| `comparison` | Observation residuals if successfully loaded. `independent_validation` remains null. |

For an instrument check, open **Separation** and load the following
**synthetic** rail profile. The piecewise-linear notch has the same
height on both sides. The identifiers and units follow the
[paired file conventions](#compare-two-measured-channels).

```json
{
  "schema": "frr.rail-pair/v1", "profile_id": "notch",
  "source": "Synthetic symmetric notch", "datum": "initial_pilot",
  "facing": "pilot", "positive": "up",
  "rows": [
    {"station_m": 18, "left_mm": 0, "right_mm": 0},
    {"station_m": 18.25, "left_mm": -15, "right_mm": -15},
    {"station_m": 18.5, "left_mm": 0, "right_mm": 0}
  ]
}
```

Load this second file through the sensor input. The middle interval
lies entirely inside a modeled gap on both sides. The first interval
intentionally disagrees with the model. All three windows count.

```json
{
  "schema": "frr.crosslevel-observations/v1", "profile_id": "notch",
  "unit_id": "fixture", "source": "Synthetic window means",
  "time_zero": "command", "positive": "up", "facing": "pilot",
  "unit": 1, "slot": 1, "axle": 1,
  "rows": [
    {"start_s": 0.990125, "end_s": 0.993375, "left_N": 0, "right_N": 35000},
    {"start_s": 0.997125, "end_s": 1.003375, "left_N": 0, "right_N": 0},
    {"start_s": 1.006125, "end_s": 1.007375, "left_N": 90000, "right_N": 72000}
  ]
}
```

In this example each modeled channel averages 140.27, 0 and 178.48 kN
over the three intervals. Only the opt-in paired comparator accepts
zero wheel forces. A missing, negative or nonnumeric channel is invalid.
The separate archived train comparison provides positions and an exit
speed, with no paired wheel loads or synchronized rail irregularities.

#### What if the wheel leaves again?

Choose **Separation**, then load `evidence-0098/reopening-profile.json`
from the prepared SSD through **Rail profile · local JSON**. Keep
axle 1 and select the **second opening** on the left. Choose **5 ms
reload** and move the slider toward the right. The left wheel returns
at 1.032315 s while the right is still clear. The left opens again at
1.033536 s. The shaded interval ends there, **1.22 ms** after return.
The graph records **38.90 N·s** over that part at 4 kHz. Even after
the clock passes 5 ms, the full `reload_Ns` remains null. The next
return gets its own integral. Compare `reopening.png` and the downloaded
`reopening.json` in the same directory.

This stress test uses nine synthetic paired heights at 0.2 m intervals,
starting at 18 m. It probes how the software handles closely spaced
events. The sharp changes in slope are deliberate. They do not represent
a measured track. At 8 kHz the short interval carries 41.14 N·s, which
illustrates the sensitivity of a pulse only a few samples long.

The `reopening` test runs four paired profiles for 3 s with stiffness
and damping factors (1, 1), (2, 0.5) and (0.5, 2), each at 4 and 8 kHz.
Across **24/24** completed runs it checks 5,184,000 wheel steps. All
1,158 openings returned. Of those, 331 fell between 50 Hz frames.
There were 434 right-side openings that overlapped a left-side opening
on the same axle. Four returns at each resolution were interrupted by
a new gap before 5 ms. These counts include both resolutions and are
separate from the 18-case speed and dip experiment.

#### Reproduce BDX-0098

The prepared SSD stores `separation.json`, `reload.json`, charts,
cutaway images, the reopening example and `separation-sweep.json` under
`franken_railroads/evidence-0098/`. Open the [current viewer](#reproduce-a-saved-trial)
through `Start.html` on either drive and choose **Open trial**. The
historical BDX-0098 pages remain under their digest-named archive paths.

| Historical edition | SHA-256 of the archived BDX-0098 page |
| --- | --- |
| National | `790cc007f64ade14f698a26707460fb0dd947da64e6104393d15a3f9b14f58ad` |
| Standalone | `685d69b1ebf4527cc7e11de383db86f6bf47dde9f788979c460a10cf0fa9a20b` |

Use the [offline test environment](#compare-distributed-power-on-the-mojave-corridor)
with `FRR_CHROMIUM` and `FRR_PLAYWRIGHT_CORE`. Set `FRR_TWIN` to the
folder containing the built page. Set `FRR_LAUNCH` to the matching
`Start.html` to include the launcher check. For fresh captures set
`FRR_SHOTS` to an empty directory. On the other edition use another
empty directory and set `FRR_SWEEP_COMPARE` to the first
`separation-sweep.json`. The comparison checks the speed and rate
sweeps and every reported event, including incomplete fields. The
same command separately tests successive gaps and writes
`reopening-profile.json` when `FRR_SHOTS` is set.

```sh
node tools/public_rail/test_separation.cjs --sweep
node tools/public_rail/test_separation.cjs --browser
node tools/public_rail/test_twist.cjs --sweep
```

The tests also truncate the track immediately before opening, before
return and partway through reload. The first case must publish no
opening, the second must keep an unmatched opening, and the third must
preserve only the observed increments. A distributed-power test checks
12 returns per unit with six freight cars between the locomotives.
Follow the [publication procedure](#publish-the-current-simulator) to
rebuild from the archived inputs and check older bookmarks.

### What does a stop at Tehachapi cost?

Open `Start.html#motion`. Choose **Watch the stop · 20×**. The train approaches the
upper crossing, brakes to rest, waits and starts climbing again. The clock
starts 35 simulated seconds before arrival for this preview. Choose
**Start** to travel from the beginning instead. Click either chart to
move to a point in the trip at its planned speed.

Use **Trip** to compare the through train and a train that stops at the
crossing. Both start and finish at rest. Change **Time stopped** to isolate
the delay spent stationary. **Constant speed** retains the original
experiment. A train that cannot hold a selected speed uphill can still
finish when that speed is a ceiling.

With a 45 mph cap and the tank train, loading, efficiency and drag above,
the eastbound through trip takes 115.2 minutes in the model. A two-minute
stop brings it to 118.0 minutes. Slowing down and regaining speed add
another 46.9 seconds beyond the stop itself and an estimated 2.62 US
gallons for traction. Idle fuel and total fuel remain unknown. The stop
location and duration are hypothetical.

The planner works backward from stops under a constant brake force limit,
then forward under the ET44AC continuous force and tractive power limits.
It splits the path at each change of grade under any vehicle midpoint and
uses steps of at most 20 m. Each step applies one wheel force, limited by
power at the faster end. Braking uses an **assumed** 436 kN per locomotive
down to rest, with a separate stationary hold. The published maximum
does not describe performance across speeds. There is no model of brake
heat, air propagation, adhesion, track speed, real stops or dispatch.
These experiments cannot establish safe train handling.

**Save experiment** includes both trip summaries, the selected speed
trace, dwell and force per step, and any failure. The trace gives arrival
time at each station. Apply its wheel force after the dwell until the next
station. Positive work estimates traction fuel. Braking dissipates energy.
An unavailable trip has no trace or trip totals.

### Inspect the train

Open `Start.html#motion` in either edition.
Choose **Rail level** to watch the wheelsets and running gear, **First car**
to ride alongside the freight, or **Flyover** to see the consist on a bend.
**Lead unit**, **Chase** and **Overview** give front, rear and wide views.
Use the sunset button for dusk. In **Chase**, the headlight follows the
locomotive as it turns. The eye button or **H** hides the controls. Click
the scene or press **H** again to restore them. Use **Equipment** for a
stationary inspection and turn off **Dimensions** to hide the outline.

The [ET44AC photograph](https://commons.wikimedia.org/wiki/File:Brampton_ON_CN-3048_GE-ET44AC_2022-02-16.jpg)
and [Tehachapi landscape](https://commons.wikimedia.org/wiki/File:Tehachapi_Loop.jpg)
informed the design. FrankenThreeD composes local matrices and solves
the truck, wheel, car and scene hierarchies in Rust/Wasm. Its renderer uses
WebGPU on admitted devices and the exact WebGL backend when no adapter is
available. Both paths run offline. The canvas reports the active route in
`data-backend`. An orbit, seek or equipment change can require new GPU
resources. Wait for `data-ready="true"` before capturing the frame.

The wheel tread and rail crown each have a single surface. The tank and its
heads share a continuous profile. During mesh construction, trim plates
clip coincident faces and adjoining solids lose internal contact faces.
This operates within individual opaque parts. The independent overlap test
covers axis-aligned triangles after Float32 conversion, with two micrometres
of coordinate tolerance. It cannot certify dynamic clearances or rule out
every oblique intersection. The cab, running gear, car bodies and weathering are interpretations.
The Sierra Pacific paint and identifiers are fictional.

From BDX-0109 each part is modeled from published sizes where there are
any, and otherwise scaled from photographs or drawn to fit. The
[file that builds it](web/README.md#the-models) says which. FrankenSim cuts the
gear teeth. Track follows AREMA's sizes for 136RE rail, plates, spikes
and ballast. Daylight and haze are calculated from the scattering of
sunlight in air and dust. Trees and shrubs grow as the pass's own species,
placed by height, slope and dryness. Each plant and its exact place are
invented, as are the Shortline's valley and yards. The camera and
lighting controls leave the source data, motion calculations and exported
trip unchanged.

Of the 64 car records, 51 support a modeled body. Four lack extreme
dimensions and show length only. Seven lack tank dimensions and two give
outside diameters larger than their car widths. These nine show the
envelope and running gear. See **Published specifications** for the
original fields.

To rebuild without the national archive, point `FRR_MOJAVE_BASE` at the
BDX-0085 `mojave/index.html` path. The builder [resolves the original](#which-simulator-page-should-i-keep) and verifies its SHA-256,
reads the embedded JSON and bundles the current viewer. The standalone
edition includes the corridor, Tehachapi and equipment. The national and
markings views require the full archive build above.

```sh
export FRR_MOJAVE_BASE="$data/terrain/mojave/index.html"
export FRR_STANDALONE_CHECK_ROOT="$(mktemp -d "$BUILD_SSD/scratch/standalone.XXXXXXXX")"
for pass in a b; do
  python3 -B tools/public_rail/mojave.py "$FRR_STANDALONE_CHECK_ROOT" \
    --name "verification-0109-final-$pass" --verify-in "$FRR_STANDALONE_CHECK_ROOT" \
    --repack-from "$FRR_MOJAVE_BASE"
done
export FRR_TWIN="$FRR_STANDALONE_CHECK_ROOT/verification-0109-final-a"
export FRR_TWIN_REPEAT="$FRR_STANDALONE_CHECK_ROOT/verification-0109-final-b"
python3 -B -m unittest discover -s tools/public_rail -p test_motion.py -v
node tools/public_rail/test_motion.cjs --archive --extremes --browser
node tools/public_rail/test_mojave.cjs --archive --browser
node tools/public_rail/test_scenery.cjs
python3 -B -m unittest discover -s tools/public_rail -p test_render.py -v
node tools/public_rail/test_render.cjs --browser
```

To save the offline browser captures, point `FRR_SHOTS` at an empty
directory for the scenery test. It checks all 64 selections, renders both
directions, checks the controls at narrow widths and compares idle frames
before and after seeking across terrain tiles. Review the images for visual
quality. The pixel checks catch missing detail, blank renders and drift.

### Publish the current simulator

The prepared drives already have BDX-0106. To verify them, use the
[installation checks](#which-simulator-page-should-i-keep). To reproduce
the upgrade on the previous installations, first build the
[national](#drive-a-freight-train-across-the-mojave-corridor) and
[standalone](#inspect-the-train) pairs from commit `5060c3e`, with
`0106` in their names. Later source builds BDX-0109, which isn't
installed on the drives. Use a new scratch directory for each pair. The
builder refuses to leave another launchable page beside an installation. A verification page can run the entire
Shortline experiment offline. Check national layer links through the
installed page.

**Preview the BDX-0105 to BDX-0106 upgrade.** The old whole-page
digests below identify precisely the pages being replaced. Review
`current/index.html` and `Start.html` on each drive. The BDX-0105
verification builds were already outside the installations. The
existing 43 historical bookmarks stay in place.
To apply the reviewed upgrade, add `--apply` to each publication command.
Repeating the preview after an upgrade checks the archived bytes and
proposes no changes.

```sh
data=/Volumes/USBNVME16TB/franken_railroads/public-2026-12-20
export FRR_LEGACY_ROOT="$data/terrain"
old_national=032a09539c23a03457952f7a4193c650eaecf312a6312422544c549253ec1215
old_standalone=d013ef016856dd9c43a2f1a523d8fb4f458f76bde0bcf03081b1292cd0173938

python3 -B tools/public_rail/publish.py "$FRR_LEGACY_ROOT" \
  "$FRR_CHECK_ROOT/verification-0106-final-a/index.html" \
  "$FRR_CHECK_ROOT/verification-0106-final-b/index.html" \
  --home "$(dirname "$data")" --previous "$old_national" --upgrade-launcher

python3 -B tools/public_rail/publish.py "$BUILD_SSD/franken_railroads" \
  "$FRR_STANDALONE_CHECK_ROOT/verification-0106-final-a/index.html" \
  "$FRR_STANDALONE_CHECK_ROOT/verification-0106-final-b/index.html" \
  --previous "$old_standalone" --upgrade-launcher
```

The publisher requires distinct byte-identical exports, checks the
embedded build ID and verifies the national source page and California
layer. For a fresh destination omit `--previous`, `--retire` and
`--upgrade-launcher`. On later upgrades use the [whole-page digest](#file-identity-compatibility-and-reproduction)
of the edition being replaced. Use `--upgrade-launcher` only for a
reviewed launcher migration. BDX-0106 adds `#freight` and preserves
`#work` and `#sheet`. It recognizes the original launcher, the BDX-0103
and BDX-0104 crew-aware launcher and the BDX-0105 work planner
launcher by their exact bytes. It preserves the preceding launcher
beside `Start.html` as `.archived-start-<sha256>.html` and installs the
new launcher last.

Known older `mojave-*` paths forward to the current page and preserve
their original starting modes. To migrate another supported build,
supply `--retire mojave-NAME=SHA256` once per reviewed page on preview
and apply. Its original bytes remain in the same directory as
`archived-<sha256>.html` so relative source links keep working.
`verification-NNNN-final-a` and `-b` must exactly match the edition
being replaced. A missing review, lost archive, unrecognized active
viewer, duplicate current page or downgrade stops promotion. No path
is retired implicitly. Use `--forward-legacy` separately for the seven
fixed archive inputs.

After installation verify the launcher and an earlier bookmark offline.

```sh
FRR_TWIN="$data/terrain/current" FRR_LAUNCH="$(dirname "$data")/Start.html" \
  FRR_BOOKMARK="$data/terrain/mojave-coupled/index.html" \
  node tools/public_rail/test_formation.cjs --browser
```

### Which simulator page should I keep?

Bookmark **`franken_railroads/Start.html`** on each drive. The USB
entry opens **National**. The SSD entry opens **Standalone**. The tab
title, train sheet, work planner and freight desk show **BDX-0106** and the edition.
Use the build ID in a downloaded trial to identify the exact viewer.

- **`Start.html#freight`** opens [Through freight](#will-the-car-reach-the-mill)
  on car 7. Use **Compare plans** to pick a start and **Evidence** to
  check a native report. It works offline on either drive.
- **`Start.html#work`** opens [Work windows](#when-can-the-track-crew-get-in).
  A saved plan names its edition, site, world, duration and planned
  minute. A fine plan also names the latest allowed delay and actual
  start in its filename.
- **`Start.html#sheet`** opens the [train sheet](#why-does-the-rear-still-hold-the-section).
  This viewer reads track-only v1 and crew v2 sheets.
- **`Start.html#separation`** opens the wheel separation experiment.
  The launcher also accepts `#coupled`, `#axles`, `#brakes`, `#slide`,
  `#geared`, `#suspension`, `#crosslevel`, `#motion` and `#mojave`.
  A missing or unknown mode opens distributed power.
- **Verification copy** identifies a scratch export. A page named
  `archived-*.html` is historical evidence. Opening it explicitly runs
  old code. Even a preview with the same BDX number can differ. A page
  marked **Archive · use Start.html** is a preserved copy. Check the
  [current hashes](#file-identity-compatibility-and-reproduction) when
  in doubt. The separate website [pins its own copy](web/README.md#the-simulator).
  Check its edition before opening files. BDX-0103 reads track-only
  sheets, BDX-0104 adds crew v2, BDX-0105 adds Work windows and
  BDX-0106 adds Through freight. BDX-0109, on the website, reads the
  same files as BDX-0106.

There is **one current simulator per drive**. All 38 national and five
standalone historical bookmarks forward to it, including both
`verification-0104-final` paths. This covers the original USB paths
under `terrain` for `twin`, `us-3d`, `us-runs`, their three `-repeat`
copies and `mojave`. Hidden rejected builds, scratch verification
copies and digest-named archives are separate from the live paths.
Before promotion the publisher also checks for loose HTML simulator
copies beside the launcher, the current page and the first level of
bookmark directories. A renamed viewer such as `simulator.html`, or a
preserved viewer whose bytes disagree with its archive name, stops the
upgrade before any page moves. Unrelated guides can stay in place.

**Keep the source directories.** The national viewer still reads the
original `us-runs` layers in place. The builder accepts the pinned original
directly or resolves the exact local forwarder to its verified sibling
`archived-<sha256>.html`. Both cases use the same original digest.
The source resolver never follows an arbitrary target written in HTML.
Direct file consumers that need the old HTML bytes can use
`publish.source_path(index, publish.LEGACY[index.parent.name])` with
a Python `Path` to the old index. The archive comparison checks all
133 original files independently of the extra entry page.

On a second copy of the December USB archive, install the national
edition first. For a preview use the two matching national exports
and the following command. The seven names and digests are fixed in
`publish.py`. All seven, the launcher and the installed page must pass
before the publisher starts changing bookmarks. Add `--apply` after
review. Use this separately from `--previous` and `--retire`. A repeat
rechecks the originals and leaves existing forwarders in place.

```sh
export FRR_LEGACY_ROOT="$data/terrain"
python3 -B tools/public_rail/publish.py "$FRR_LEGACY_ROOT" \
  "$FRR_CHECK_ROOT/verification-0106-final-a/index.html" \
  "$FRR_CHECK_ROOT/verification-0106-final-b/index.html" \
  --home "$(dirname "$data")" --forward-legacy
```

With both drives mounted, run the installation checks below at the
source revision used to build the viewer. The full bookmark test checks
both launchers, every visible historical index and its digest-named
archive, and the four scratch verification pages from the builds above.
It checks the file and embedded build hashes of each displaced page
under `current/` and opens the BDX-0104 and newer archives to verify
their archive labels. Earlier builds predate that label.
Keep both `FRR_CHECK_ROOT` and `FRR_STANDALONE_CHECK_ROOT` set to those
directories. It opens the 43 old bookmarks in offline Chromium, checks edition and build ID,
and selects arc 316552 through the national layer path. Without `--all`
it exercises the seven oldest national paths. The publication test
reconstructs each installed page from archived inputs and exercises
failed migrations on fresh copies under `BUILD_SSD`.

```sh
export FRR_STANDALONE="$BUILD_SSD/franken_railroads/current/index.html"
python3 -B -m unittest discover -s tools/public_rail -p test_publish.py -v
node tools/public_rail/test_bookmarks.cjs --all
FRR_TWIN="$FRR_LEGACY_ROOT/us-runs" FRR_TWIN_REPEAT="$FRR_LEGACY_ROOT/us-runs-repeat" \
  python3 -B -m unittest discover -s tools/public_rail -p test_twin.py -v
FRR_TWIN="$FRR_LEGACY_ROOT/current" node tools/public_rail/test_runs.cjs --census --browser
```

## Replay car supply with weekly public service observations

Open `service/fleet/service.html` on the prepared USB drive. **Car cycles**
compares a hypothetical Barstow–Galesburg round trip under four structural
path filters. **Weekly reports** shows each of the 3,838 source series in the
archived [STB rail service data](https://www.stb.gov/reports-data/rail-service-data/)
with its worksheet coordinates, units, numeric coverage and previous four weeks.
**Customer service** shows the separate Part 1251 reporting periods, regional
and system results, and amendment indicators. The page runs offline.

The EP 724 workbook spans 505 weekly columns from 2017-03-29 to 2026-11-25.
The consolidated edition may contain later revisions. Missing, suppressed or
unparseable entries retain their original cell values in SQLite. Individual
railroad marks and Chicago terminal measures remain separate. Weekly cars
on line and R-1 equipment in service describe different populations.

The default experiment offers one 25-car lot per day from an initially
available pool of 300 cars. Each car is assumed to be 20 m long with 30 t
tare and 90 t payload. Each weekly observation supplies seven consecutive
departure opportunities. A departing lot keeps that week's BNSF system
manifest speed for both directions and the two terminal dwell means as
turnaround proxies. Time includes rear clearance in each direction.
The model assumes all handling fits inside dwell and ignores other trains,
crew changes and power constraints. A missed lot expires. Cars that return
by the departure instant can depart again. The final outstanding balance
includes all lots away immediately after the last departure.

Across 88,375 requested carloads the first-owner path misses 2,950, falling
to 925 with a hypothetical 20% cut in both dwell times. Including seven links
with BNSF in an additional owner slot shortens the path by about 490 miles
and removes those misses in both arms. Both routes use the same assumed
speed. This sensitivity illustrates the cost of treating a recorded owner
field as an itinerary. Neither result measures actual carrier performance.

```sh
data=/Volumes/USBNVME16TB/franken_railroads/public-2026-12-20
python3 -B tools/public_rail/service.py "$data/service" catalog BNSF
python3 -B tools/public_rail/service.py "$data/service" series 8
python3 -B tools/public_rail/service.py "$data/service" local UP
python3 -B tools/public_rail/cycle.py "$data/service" "$data/atlas" --name replay --cars 25 --fleet 300 --cut 20
```

Use Python 3.11+ with SQLite serialization for the service tools. For a
fresh build in a new empty directory under the mounted data root, run
`service.py DIRECTORY mirror archive` and `service.py DIRECTORY build`
before calling `cycle.py`. Keep the existing `atlas` as the second argument.
Each export gets a fresh name. The source archive and the atlas are local
prerequisites. The tools make no network requests.

`cycles.json` records both weekly histories, exact release times, dispatch
shortfalls, final outstanding lots, alternative paths and the fleet-size
comparison. Eight smaller JSON scenarios describe one **latest-week** lot
per path and dwell policy. With the paired workspace executable, the following
commands replay one lot and check all eight scenarios.

```sh
target/debug/xtask replay-corridor --scenario "$data/service/fleet/owner-baseline.json"
FRR_RAIL_SNAPSHOT="$data/atlas" FRR_SERVICE_RUN="$data/service/fleet" \
  python3 -B -m unittest discover -s tools/public_rail -v
```

`replay-corridor` uses two linked `MovementReplay` runs with identical car
IDs and different loads. It checks terminal arrivals, distance, chronology
and cycle duration, returning the usage order and trace for each leg.
It models a supplied path and a synthetic consist. The scenario does not
grant rights or certify any physical timetable. The paired test skips when
the checkout has no debug executable.

## Fill customer orders with named freight cars

```sh
rch exec -- cargo xtask assign-car-orders --scenario fixtures/shortline/car-orders.json
```

This example starts with customer orders and reported empty inventory. Order
100 skips the repair-only car already at the loading yard, selects car 2, and
reserves its empty feeder and loaded train together. The feeder arrives at
00:30 in simulated UTC; loading is planned from 00:30 to 00:40, and the loaded
train reaches its destination terminal at 01:40. Order 101 records a one-car
shortfall because the feeder's only place is taken. At 00:02, a delivered
inventory report makes local car 4 available for order 102, which takes the
later loaded train and is due at 02:40.

Each inventory row names a car, type, reported yard, availability and report
times, stock state, mechanical disposition, and the sites it may serve. Only
`empty_available` stock with `in_service` disposition, the exact requested type,
and explicit site permission can fill an order. Empty site permissions allow
none. An inventory row becomes usable at `reported_ms`; an order delivered
later remains `awaiting_report` until its own report time. The JSON is an
observer report over these authored inputs.

Orders carry their own identity, shipment, promise, priority, count, loading
yard, destination, loading duration, and loading window. Loading must start
inside `[window_start_ms, window_end_ms)` and finish by the window's end.
Readiness at a train's exact boarding cutoff still requires the existing
same-tick event-order proof, which this planning command does not supply. A car
already at the loading yard needs no empty movement; its `empty` field is null.

Within each batch, lower priority numbers go first, followed by order ID.
Eligible cars rank by earliest feasible supply at the loading yard and then car
identity. Every candidate must also have a feasible loaded itinerary. If the
first empty arrival lacks a usable loaded connection, the search tries later
dated arrivals for that same car, retaining their carrier and handoff evidence.
This is
a deterministic temporal selection policy; geographic distance and a global
order-fill optimum are outside its objective. Both journeys use the existing
independent itinerary checker and consume the same dated train-section ledger.
A failed loaded route spends neither empty positioning capacity nor the car.
Changing carriers between positioning and loading requires an explicit matching
handoff that satisfies the departure's connection standard and cutoff; its
evidence appears in `loading_handoff`.

Successive batches retain assignments and capacity. An identical order retry
returns its original result, including any shortfall, and sets `replayed`;
changing the request under that order ID is an error. New requests cannot move
the book's clock backward. The top-level totals count each evaluated order
once, so the example reports three orders, two assigned cars, and one unfilled
car even though order 100 is retried. Each batch also shows its then-current
decisions and capacity use. Invalid input returns exit code 2; a valid plan
with an explicit shortfall returns 0.

This extends the planned car cycle from named empty inventory through terminal
supply and a loaded itinerary. The supplied loading duration is a planning
assumption that includes the required preparation at the loading yard for a
same-carrier departure. Actual customer spotting, loading, release, and loaded movement
still require their physical execution adapters. A planned arrival never
returns an assigned car to available stock. Suitability here is the M1 exact
car-type rule and declared site permission; advanced conditioning and cargo
compatibility rules remain separate work.

## Follow an accepted quote through delivery and cash collection

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/commercial-journey.json --until-ms 100000000
```

The mill accepts a two-car quote before it expires. It orders both cars
after expiry, inside the separate order window. The retry returns the same
acknowledgement and a third car is refused. The two cars share a shipment ID.
Car 1 makes the express. Car 2 misses its connection and keeps its original
promise when rebooked.

The following checkpoints use the same scenario and different values of
`--until-ms`. All amounts are synthetic USD.

| Horizon in ms | Event | Earned so far | Closing cash | Open receivables | Unapplied cash |
|---:|---|---:|---:|---:|---:|
| 30,000,000 | Neither car delivered | $0 | $100 | $0 | $0 |
| 32,000,000 | First terminal arrival | $1,360 | $100 | $1,360 | $0 |
| 40,000,000 | Second terminal arrival | $2,720 | $100 | $2,720 | $0 |
| 50,000,000 | $800 received and $600 applied | $2,720 | $900 | $2,120 | $200 |
| 100,000,000 | Remaining $200 applied | $2,720 | $900 | $1,920 | $0 |

The optional `commercial` section drives the shipper and carrier messages.
Each offer supplies its own RFQ, rate card, clock windows and simulated
release. For a covered change, the scenario supplies the affected contacts
and dated delivery records. The model checks each recipient's notice against
the proposed effective date. Loads cite a shipper and request. Their shipment
IDs come from the committed acknowledgements. Ordinary `batches` can still add
other traffic to the same trains.

Only the active itinerary's committed physical arrival at the destination
terminal earns the through rate. The quoted mileage is a scenario term. A per-ton quote must
match the car’s physical payload. Handling requires a matching `work` entry and detention needs
a `detention` placement and release pair. The report retains unresolved
`pricing_gaps` separately from recognized cents.

The `commercial.management` input supplies opening cash, inclusive reporting
cutoffs and dated settlements. To apply cash, use the charge's `leg` string
(`carrier:shipper:request:car:code`). Each application uses an existing
transfer from the matching party. Late allocations keep the receipt's
original date. This is a single-railroad management projection in simulated
USD. It supplies no real tariff determination or accounting certification.

For a simulated shipper who pays after service, add an instruction to
`commercial.collections` for the exact quoted leg. The shipper sends
`cents` after `pay_after_ms` has elapsed from the charge's earning time.
The railroad applies the receipt `apply_after_ms` later. Both delays can
be zero. A charge for switching needs completed work, and demurrage needs
a release. A missing charge triggers no payment.

Use one positive amount per instructed leg, up to the amount earned.
The instruction reserves transfer `receipt:<leg>` and application
`apply:<leg>`. Keep manual allocations on other legs. For several payments,
write-offs or corrections on one leg, use dated settlements for that leg.
The report adds a collection row when the charge is earned. Its
`received_ms` and `applied_ms` stay null until each event occurs.

## Price actual crew work and settle the payable

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/crew-pay-journey.json --until-ms 100000000
```

With `physical.crew.execute_duties: true` and `commercial.crew_pay`, the
freight journey prices the commercial carrier's actual employee duties.
The fixture reuses employees on later assignments and combines incoming
and onward movement. Each current duty is charged once; prior duty history
and the overlapping incoming replay do not create additional charges.

Each `crew_pay.rates` row names an `employee`, a versioned `id`,
`start_cents`, an hourly rate for each supported activity, and a `rounding`
rule (`floor`, `ceiling` or `half_even`). Rates are authored synthetic USD
cents. The complete example lists all activities, including an explicit
zero rate for rest. Missing employee or activity rates remain visible in
`pricing_gaps`; they are different from an authored unpaid activity.

The pricer totals each activity's actual milliseconds within the assignment
and rounds its amount once using exact integer arithmetic. It recognizes
the start amount and completed activities at the committed final release.
An employee still on duty appears in `pending_duties` and earns no final
payable yet. The output retains the employee, train, assignment, rate
version, quantity and release event for every charge. Declared staffing
without executed duties cannot produce payroll.

Charges enter `commercial.management` as negative open items with family
`crew_pay` and party `crew:<employee>`. Their stable `leg` values can be
used by the existing dated settlement inputs. A negative `cash_moved`
transfer records a payment; a subsequent positive-magnitude `cash_applied`
entry links that transfer to the matching wage leg. Recognizing or applying
a payable does not itself move cash. Later settlements preserve earlier
period closes, and checkpoint resume keeps the same duty and price history.

`commercial.recognized_cents` continues to mean earned freight revenue.
The optional payroll report adds `recognized_crew_cost_cents` and
`revenue_less_crew_cost_cents`. The latter is null while reported duties
or rates are incomplete, or delivered freight has unresolved pricing gaps.
It subtracts crew pay only. The optional fuel lifecycle below adds its own
consumption expense; equipment hire, maintenance and other costs still need
their own actual-cost producers. It is not a
company-profit calculation. `complete_for_reported_duties` applies only
to the commercial carrier's observed duties; another operating carrier's
employees are outside that payroll.

This is an explicit synthetic compensation instrument. It does not infer
real collective agreements, overtime, minimum guarantees, taxes or labor
law from duty limits, and it does not accrue an unfinished duty into a
previously closed period.

## Consume, replenish and value locomotive fuel

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/fuel-journey.json --until-ms 100000000
```

`physical.fuel` adds finite fuel tanks to the journey's named locomotive
fleet. It declares a versioned synthetic `rates` card with nine integer
`ml_per_hour` entries, `tanks` with opening stock and capacity, `pads` at
mapped yards, external `supplies`, and internal `refuels`. Every locomotive
needs a tank, including isolated units. Each movement uses the same notch
that passed its force check; fuel inputs cannot override that notch.

Fuel is consumed by powered locomotives during each actual head traversal.
The replay checks enough stock at entry, commits consumption at head exit,
and retains fractional millilitres across tracks and later duties of the
same locomotive. Overlapping tail-clearance intervals do not burn fuel
twice. An isolated locomotive contributes no powered consumption. A supply
must fit its pad; a refuel must fit the tank, draw real pad stock, and find
the locomotive physically at that pad and released from its train. A future
arrival or a refuel scheduled after the entry phase cannot supply an earlier
departure. A failed event changes neither stock nor the committed prefix.

The physical report's `fuel.events`, `tanks` and `pads` show the committed
quantity evidence. Combined onward execution includes incoming movement, so
commercial pricing uses that one replay instead of adding both reports.
Authored `meter_at_ms` and commercial `management.close_ms` split active
traversals without changing total fuel or rounding. Observation horizons
never add new meter events: an unfinished interval enters the report only
when its next configured meter or head exit commits. Checkpoint resume
preserves stock, fractional carry and the exact event history.

`commercial.fuel.opening_values` supplies an optional whole-stock
`total_cents` for each opening location, such as
`{"location":{"kind":"locomotive","id":102},"total_cents":100000}`.
`commercial.fuel.supplies` prices whole external receipts by their physical
`id`, `supplier`, and optional `total_cents`. These are synthetic USD inputs.
The inventory fold keeps each lot's original acquisition order and offset
range through refuelling. Its cumulative floor allocation preserves every
cent: splitting or transferring a one-cent, three-unit lot still expenses
one cent when all three units are consumed. Missing basis retains physical
quantities and a typed pricing gap; it never becomes free fuel.

An external acquisition opens one `fuel_purchase` payable with the stable
leg `fuel:supply:<id>`. Opening stock, refuelling and consumption create no
supplier obligations. Consumption reduces stock value and creates operating
expense; only an explicit negative `cash_moved` settlement pays a supplier,
and `cash_applied` links it to the purchase. The example buys 100 litres,
refuels locomotive 101, reuses that tank on trains 1 and 3, and pays the
supplier later. `commercial.fuel` reports acquisitions, transfers, priced
issues, groups by attribution and period, closing stock, and gaps. Its
quantities must reconcile exactly with the physical tanks and pads.

`recognized_modeled_fuel_cost_cents` and
`revenue_less_modeled_fuel_cost_cents` expose the priced consumption result;
the latter is null when relevant pricing is incomplete. With crew pricing,
`revenue_less_crew_and_modeled_fuel_cost_cents` includes both expenses. The
fuel card represents inventory of the commercial carrier's named operating
pool. Light-engine fuel needs an explicit
`commercial.fuel.cost_centres` row `{ "unit": 1, "cost_centre": "yard" }`
for each traversed authority unit; an absent mapping leaves an attribution
gap instead of assigning positioning fuel to a freight train.

Named empty supply shares this inventory with loaded service:

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/empty-fuel-journey.json --until-ms 100000000
```

Locomotive 501 works empty trains 50 and 52 before loaded trains 1 and 3.
Its remaining stock and fractional consumption pass through the actual
empty-resource handoff; neither is reset when the car roster changes for
loading. Empty moves use their own authored traction notch. Pads at yards
used only by empty movements remain in the same inventory, and refuelling
requires the locomotive's actual location and release.

The top-level `fuel` report covers the visible journey prefix. Before handoff
it contains only executed empty work; afterward it joins empty and loaded
journals against the original purchase lots. `empty_resources.fuel` retains
the empty prefix, while the final `onward.fuel` includes the whole journey.
An empty movement's later shortage does not prevent observing or saving an
earlier valid prefix. The actual offending event refuses execution before a
success report or checkpoint is published.

This is a synthetic powered-head model, not calibrated engine telemetry or
a total-profit calculation. Idling and yard-work fuel remain unmodeled.
The rate card's provenance and coverage limits remain visible in the reports.

## Pay for contracted terminal handling

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/terminal-handling-journey.json --until-ms 100000000
```

This journey adds a purchased terminal service to the crew-pay example. The
two incoming handling jobs each perform 900,000 ms of actual work. Under
the authored contract below, each completed job earns 1,000 cents plus
900 cents for work, for 3,800 cents in total. The supplier performs the
terminal service; the existing employee rates pay the train crews.

Configure the optional `commercial.terminal_handling` section:

```json
{
  "contracts": [{
    "yard": 2,
    "payer": 1,
    "payee": "junction-terminal-services",
    "id": "synthetic-junction-handling",
    "version": 1,
    "per_job_cents": 1000,
    "cents_per_hour": 3600,
    "rounding": "half_even"
  }]
}
```

Every contract names a mapped physical yard, the railroad responsible for
payment, the supplier, and a pinned identity and version. The two rates are
synthetic USD cents; hourly pricing uses actual work milliseconds and rounds
once per completed job using `floor`, `ceiling` or `half_even`. An explicit
zero rate opens no item. Repeated identical terms fold once; contradictory
terms for the same yard or pinned contract identity are rejected.

The report uses committed terminal starts and completions authenticated
against the car's actual arrival. It includes incoming work and any actual
onward handling without counting the overlapping replays twice. Queue time
does not increase the work charge. A job still in progress appears in
`pending_jobs` with no forecast amount, and completion at the exact
`--until-ms` boundary earns the payable. Each charge retains its supplier,
contract version, complete physical source and stable economic `leg`.

Handling at a yard without a contract remains in `uncontracted_jobs` as
statistics. A contract naming a different payer appears in `excluded_jobs`.
The model does not infer a contract or a payer from the train's operator.
Arithmetic overflow remains a scoped `pricing_gaps` entry instead of
silently saturating or suppressing the affected component. These terms
describe a separately purchased service; authors must not also pay the
same terminal work through employee rates.

Recognized charges enter `commercial.management` as negative open items
with family `terminal_handling` and the contract's `payee`. Use each charge's
`leg` for an explicit later `cash_applied` allocation from a matching
negative `cash_moved` supplier payment. Completing handling creates expense
and a payable; only the dated transfer moves cash. Later settlements and
checkpoint resume retain earlier accounting closes.

`commercial.recognized_cents` remains freight revenue, and the existing
crew-only fields retain their meaning. Configured terminal contracts add
`recognized_terminal_handling_cost_cents`, `recognized_operating_cost_cents`,
`operating_cost_scope` and `revenue_less_recorded_operating_cost_cents`.
The combined cost includes configured crew pay, terminal service charges,
and modeled fuel consumption when its pricing card is present.
The revenue-minus-cost field is null while observed contracted jobs or
configured payroll are incomplete, or freight pricing has gaps.
`complete_for_started_work` covers only this carrier's observed contracted
jobs. The scope excludes uncontracted service and costs without their own
actual producers, including unmodeled fuel activity, equipment hire and maintenance; this
remains a partial operating-cost comparison.

## Protect freight routes during maintenance

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/possession-journey.json --until-ms 100000000
```

This example adds a track possession to the actual crew-pay journey. Configure
`physical.possessions` with entries such as:

```json
{
  "id": 1,
  "tracks": "all",
  "window": { "start": 25000000, "end": 26200000 },
  "setup_ms": 100000,
  "work_ms": 1000000,
  "clearance_ms": 300000
}
```

Each positive `id` identifies one work program. `tracks: "all"` protects every
generated track unit; an explicit list such as `[1, 3]` selects the scenario
`UnitId` values shown in `maintenance.resources`. These IDs belong to that
generated network, rather than a global track registry. Protection includes
the selected tracks' endpoint turnouts. Unknown units and incompatible
overlapping possessions are rejected.

Times and durations use scenario milliseconds. Protection starts at
`window.start`; setup and clearance default to zero, and `work_ms` must be
positive. Actual release follows setup, work and clearance. `window.end`
records the planned deadline: exceeding it produces an `overrun` event and
keeps protection in force until actual release. Here, work completes at
26,100,000 ms and protection releases at 26,400,000 ms, after the planned
26,200,000 ms deadline.

The same protection applies to incoming freight, onward trains, locomotive
positioning and physical empty supply. Delayed empties can delay loading.
Crews already reported retain their original report time; the resulting
mandatory-service wait enters actual duty and can increase crew pay at final
release. Cash still changes only through an explicit settlement.

`physical.maintenance` and the composed `onward.maintenance` report resource
mappings and committed `proposed`, `granted`, `work_started`,
`work_completed`, `overrun` and `released` events. Each event's
`committed_by` identifies its observed boundary; accompanying authored
milestone times describe the program. Horizon reports and checkpoint resume
preserve active protection without publishing future stages.

The scope is synthetic track protection and fixed-duration work. Regulatory
inspections, slow orders, asset-condition changes and maintenance material
costs are not modeled.

## From the empty pool to physical delivery

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/mill-supply-journey.json --until-ms 100000000
```

The mill orders two cars. The optimizer assigns car 1 from the local yard and
car 2 from the remote yard. Car 24 stays in reserve. The remote car arrives
1,800,000 ms later than planned and joins the queue for the mill's single
loading spot. Stop at 17,020,000 ms to see the first release while the second
car is still being prepared. Both releases feed the same local train. One car
misses the express and takes the recovery train.

With `commercial.supply`, the inputs are a homogeneous pool of eligible empty
cars, dated movement reports, loading resources and standing instructions for
each acknowledged order. The reporter supplies departure and arrival times
for remote empties. Each movement carries its checked allocation manifest.
The loading model schedules placement and loading by actual availability,
breaking ties by order ID and car ID. A spot becomes free when loading finishes.
After the loading report is delivered and the instruction delay elapses, the
shipper releases the car on its original shipment and promise. Set the optional
`commercial.supply.loading_report_lag_ms` to model delayed loading reports; it
defaults to zero and is separate from the downstream boarding-miss report lag.
Actual loading completion stays unchanged when its report is delayed. Planning
costs stay outside cash and earnings.

The optional `inventory` table uses the same dated reports as
`assign-car-orders`. With reports enabled, a car must be known, available,
in service, empty, of the pool's type and permitted at every requested site
when planning begins. Excluded cars still occupy storage. Without this table,
the scenario declares the entire pool eligible. In the example, changing
car 2 to `repair_only` sends car 24 in its place.

The shipping instruction fixes the payer, destination and payload. The
example declares 90,000 kg. Omitting `load_kg` uses the loaded mass minus
tare from the Shortline vehicle model. The report records the loading
evidence and original release ID so later recovery can be traced back to
the same car and shipment.

`frr_econ::shipment::instructions::InstructionBook` checks each named assignment
against the full acknowledged order and loading evidence before reserving loaded
trip capacity. Its opaque `LoadedCar` provides the planning release. The complete
binding appears as `instruction` on both the shipping-instruction message and
`commercial.released_cars`. Its source digest joins the checked empty allocation,
named stock, observed movements, loading resources, actual completion and report
delivery. Reordering supply tables preserves that identity. A `loaded` message
appears at report delivery and keeps actual readiness in `completed_ms`; the
instruction binding appears only when the shipper releases the car.

An exact instruction retry returns the original release, including after the
original window expires. Changed lading, destination, payer or evidence cannot
silently rewrite the shipment or reserve another car. The simulated caller
supplies authenticated shipper and committed source facts. Real-carrier
authentication, consignee changes and Rule 11 billing amendments remain outside
this interface.

This scenario uses one pickup train (`east` or `west`). List pool cars as empty and unassigned in the
physical roster. The replay derives pickups, terminal jobs and boarding rows
from filled orders. It checks the loaded consist in the force model and
requires a committed switch and physical departure at the booked origin.
A supply shortfall creates no load or revenue. The empty moves are reported
inputs, while the loaded train runs in the physical simulator.

The pickup train can carry direct and connecting orders together. For a
direct order, set the RFQ and instruction destination to the pickup train's
final yard. Its cars earn the through rate when the rear of the train clears
that terminal. They still use the same handling queue as transferring cars.
For a connecting order, the first arrival starts terminal work and only
the final destination arrival earns the rate. Both kinds of orders appear
in `terminal_service`. Only cars with a transfer generate connection closes.

Loaded releases compete for dated train space before pickup work is created.
When only part of an order can be booked, those cars proceed and the remaining
cars stay loaded at the origin. Their release decisions report
`capacity_exhausted` or `no_itinerary`, and they earn no destination charge.
The same behavior applies when no cars can be booked: the report keeps the
commercial acknowledgements, loading evidence and unmet demand without
creating pickup switches, destination handling or arrivals for the held cars.
Same-tick requests compete by priority and car identity; later releases cannot
take space already committed to an earlier batch.

## Execute empty positioning before loading

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/physical-empty-supply.json --until-ms 100000000
```

This example runs the selected remote empty car through the physical kernel
before admitting it to the mill's loading queue. Car 1 is already local.
The empty optimizer selects car 2 for movement 51; physical train 51 takes
that exact manifest from customer terminal 2 to the mill's yard. The loaded
journey then uses the existing placement, instructions, booking, recovery
and destination-billing path.

Use `commercial.supply.physical_moves` to supply train performance cards and
any additional pool-yard mappings. The named car manifests come from the
checked allocation. This mode refuses authored `move_reports`. All empty trains
share a track and turnout calendar, use the loaded scenario's generated
network and car dimensions, and pass force, consist, operating-rights and
kernel reservation checks. Slower movement or competing empty trains can
delay loading; the earlier allocation remains unchanged.

Departure reports carry the committed departure key. Arrival reports appear
only after actual rear clearance and the committed terminal setout, with both
keys and the exact car list. Their `basis` is `physical_replay`, and the loading
source binds that replay. Authored reports remain available in the original
mode and say `authored_report`; identical authored timestamps do not acquire
physical evidence. Reports before a setout cannot use that future availability,
and checkpoint resume reconstructs the same admitted source.

Empty cars can also change trains at intermediate yards:

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/physical-empty-transfer.json --until-ms 100000000
```

This example joins two feeder trains into a third train at yard 5 before
carrying both empty cars to the mill. Declare finite pools in
`commercial.supply.physical_moves.transfer_yards`, with `yard`, `servers`, and
`handling_ms`. Actual arrivals enter the shared FIFO handling queue. A receiving
train waits for all its allocated cars to arrive, finish handling, and be set
out before committing its pickup. It can start with local stock or form entirely
from the arriving cars. The roster retains the actual pickup order while each
report also gives the allocation's canonical car membership.

`empty_transfer_started`, `empty_transfer_completed`, and `empty_transfer_pickup`
events expose the server, handling interval, incoming movement, and committed
pickup. Departure reports separate `transfer_hold_ms` from `traffic_hold_ms`.
Changing feeder readiness or handling capacity changes the physical loading
availability without silently replacing the previously checked allocation.
Checkpoint prefixes expose only work committed by their requested time.

Named locomotives can serve the empty feeders, their connecting empty train,
and the later loaded services from one finite fleet:

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/empty-power-journey.json --until-ms 100000000
```

Supply one `physical.power` card with duties and any explicit assignments for
every declared empty and loaded train. Empty trains use the same named-power
checker and physical entry guards as loaded freight. With `wait_for_power: true`,
dispatch finds a complete locomotive window and a clear route before reserving
either; departure reports separate `power_hold_ms` from traffic and transfer
waits. Actual locomotive release and turnaround can therefore delay empty
delivery and loading.

The loaded phase inherits each locomotive's actual location and availability.
An independent check joins the empty and loaded duties against the original
fleet, so a phase change cannot reset a unit or omit its previous work.
`empty_resources.power` exposes the committed empty prefix and is included in
checkpoint verification. Loaded power reports become visible only after the
empty phase finishes and retain previous-duty provenance for engines not yet
used again.

The physical supply program currently uses carrier 1 custody. Every empty move
must clear and set out before the initial loaded script and all onward or
locomotive-positioning departures. This explicit phase boundary keeps the
separate empty and loaded track calendars from overlapping. Destination
unloading can follow the loaded journey below.

### Carry named crews through the same journey

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/empty-crew-journey.json --until-ms 100000000
```

A shared `physical.crew` card declares calls for the empty and loaded trains.
Set `execute_duties: true`: continuation requires actual duty journals through
securement, handover and any declared release transport. Fixed calls retain
the existing relief and transport support; `wait_for_crew` uses the same finite
retry policy and joint crew/power/track admission as onward dispatch.

The next roster retains qualifications, authored rest windows, mark-offs and
the original duty-history basis. Proposed and actual histories advance
separately; returning employees join the board behind untouched turns in
release order. Loaded calls cannot precede the final empty crew release.
A crew that reaches the loading yard on an empty train can serve the later
loaded train only when the complete duty and rest checks admit that reuse.

`empty_resources.crews` reports the committed calls, work and releases for
empty movements. Its checkpoints reconstruct the same actual prefix. When
`commercial.crew_pay` is configured, empty duties and one complete loaded/onward
view enter the existing payroll calculation together; incoming duties are
not added a second time. Only committed final release recognizes each duty's
payable, using the authored rates and actual activity intervals.

## Unload delivered cars and return reported empty inventory

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/customer-cycle-journey.json --until-ms 100000000
```

This example follows two named cars from the empty pool, through physical empty
positioning, loading and loaded carriage, into a customer facility with one
unloading spot. The final checked itinerary selects each car's train and
destination, including an accepted recovery. Actual terminal arrival and any
required terminal handling determine when the car can be set out. The kernel
executes that cut before customer spotting starts; a planned delivery cannot
create customer work. Cars held at the origin retain `awaiting_destination`
status and produce no empty inventory.

The optional top-level `unloading` object declares `sites` and `jobs`. Each site
maps a `site` identity to an existing physical `yard` and a positive `spots`
count. A job names its `car` and `site`, plus positive `setout_ms`, `spot_ms` and
`unload_ms` durations. `report_lag_ms` defaults to zero. The example uses
60,000 ms for setout, 300,000 ms for spotting, 1,200,000 ms for unloading and
600,000 ms for reporting. Jobs use deterministic FIFO spot assignments; the
spot is occupied through spotting and unloading and becomes free at completion.
Destination setouts are appended after existing physical cuts to preserve their
committed identities, so an existing later cut can delay this work.

The `unloading.cars` report distinguishes arrival, waiting for a customer spot,
spotting, unloading, `empty_unreported` and `released_empty`. Every admitted job
retains its car, shipment, promise, final itinerary, actual train, custodian and
arrival/setout/placement/completion/report event keys. Payload remains aboard
until the completion transaction, then becomes zero while tare, dimensions,
identity and custody remain unchanged. `release_to_empty_ms` uses the declared
cycle definition of loaded release to physical empty release; report latency
does not add physical unloading time. Existing linehaul and fuel charges keep
their terminal-arrival earning event.

For cars with physical customer work and a quoted `demurrage` term, commercial
billing derives detention from the committed customer placement and unloading
completion. The charge is earned at physical completion, including a horizon
where the empty-release report is still pending. Waiting for a customer spot,
the spotting move, and report latency do not extend this interval. The original
rate card's free time, daily tiers, serving-class and notice requirements still
apply; missing pricing evidence remains an explicit pricing gap. Without a
quoted term, unloading creates no detention charge. The example quotes USD 25
for the first billed day and USD 50 for later days, with zero free hours and
prior notice. These are synthetic terms, not a claim about an applicable
real-world tariff.

The released car's commercial `detention` field names the physical basis and
contains an `episode` only after completion is observed. A configured car
cannot also carry authored `commercial.loads[].detention` timestamps, even
before its loaded release becomes visible. The commercial view remains pending
for contracted detention until that car completes unloading. Completion
recognizes the receivable in the corresponding management period; cash still
changes only through explicit settlements. Checkpoint resume preserves the
same episode, charge identity, earning time and management balances.

Supply an optional `unloading.inventory` table in the `assign-car-orders`
input format to carry equipment facts frozen by the loaded release into the
return inventory. A later inventory report is refused so this cycle cannot
erase a newer assignment or load.
The output's `unloading.inventory` is directly usable by that allocator.
Rows appear only after both the empty-release report and the supplied equipment
facts are delivered. Their location and stock reflect the completed unloading;
car type, mechanical disposition and permitted sites are preserved. Availability
also retains any later restriction in the supplied row. An unloaded repair-only
car stays repair-only and cannot fill a new revenue order.

The unloading snapshot is included in the regular `--checkpoint` / `--resume`
path. Resume authenticates the physical source, facility configuration, committed
work and observation horizon, including prefixes between physical completion
and report delivery. The customer facility is a finite synthetic work pool with
off-network staging; detailed customer-track geometry, switching crew and power
circulation, conditioning, and a second physical shipment using the returned
empty require their own execution models.

## Fulfill accepted quotes with named empty cars

```sh
rch exec -- cargo xtask fulfill-orders --scenario fixtures/shortline/accepted-order-supply.json
```

This synthetic replay releases a USD 1,250 per-car quote, accepts three cars,
and places orders after the offer expires but within the accepted order window.
A lost acknowledgement is retried without creating another shipment or consuming
more volume. The first order receives cars 10 and 20 on the dated movement to the
mill. Car 30 remains in the origin yard. A second, commercially accepted order
has no admissible supply boundary within the planning horizon and stays visibly
unfilled; the final request is refused because the accepted quantity is exhausted.

The command carries the same quote, shipment and full order identity from the
commercial acknowledgement to each named assignment. It uses the existing exact
empty-car optimizer and independently checks its flow before assigning physical
car identities. A car cannot fulfill two orders or depart after being consumed
by an order. Order windows are half-open in milliseconds, even though the
optimizer uses inclusive bucket indices. The output includes exact planned supply
times, each car's route, movement manifests, closing inventory, and explicit
shortfall reasons.

Messages are replayed by `(at_ms, sequence)` and must be delivered by
`planning_at_ms`. The supplied roster is the inventory available at that cut;
all cars must belong to the declared interchangeable car-type pool. Yard storage,
residual movement capacities, movement costs and shortfall costs are supplied by
the scenario. The shortfall cost is a planning preference in USD cents, not a
commercial liability. A low preference can make leaving an order unfilled cheaper
than serving it, so `unfilled_by_minimum_cost_plan` does not by itself prove a
physical shortage.

Exit 0 means the commercial replay and optimal supply plan were produced,
including any reported commercial refusals or unfilled orders. Exit 3 means
physical supply or storage is infeasible; invalid input exits 2. These assignments
are planned empty supply. Placement, loading, loaded-car movement and earned
charges require their own committed execution evidence.


## Track delivery charges and corrections

The `frr_econ::billing::book::Book` API binds an acknowledged shipment, its
frozen rate card and its assigned named cars. It earns the quoted linehaul and
fuel components after final-delivery evidence becomes visible. Charge identities
match `billing::invoice`, so switching between the invoice view and the stateful
book does not create another base liability for the same car.

```rust
let mut bills = frr_econ::billing::book::Book::new(shipment, &rate_card, &assigned_cars)?;
let original = bills.earn(delivery_evidence, as_of)?;
let corrected = bills.correct(&original.references(), corrected_evidence, later_as_of)?;
let current_cents: u128 = bills.active_total_cents();
```

Exact retries return the recorded result. Corrections must reference every
component of the prior base bill; they atomically supersede it while preserving
stable charge IDs and history. The book checks acknowledged quantities, frozen
commercial identity, assigned cars, destination and event chronology. The caller
supplies committed simulation evidence and remains responsible for authenticating
its source.

Handling and detention are calculated by `billing::invoice` only when their own
completed-work or release evidence is supplied. The stateful book does not earn
or revise those components. Planned empty supply earns nothing by itself.

## Dispatch freight across scheduled trains

```sh
rch exec -- cargo xtask dispatch-freight --scenario fixtures/shortline/dispatch-freight.json
```

The highest-priority car takes the single place on the junction express and arrives
at 09:40 UTC. The next car takes the direct service and arrives at 10:10 UTC.
A third through car cannot be booked. Its failed request leaves room on the mill
local for a car that only needs to reach the junction. The report gives each car's
decision and the remaining places on each dated train. Lower priority numbers
dispatch first, with equal priorities ordered by car identity. Each booking is final
for the rest of this batch. Supply a `service_day` on a capacity row to override
the usual number of places for a particular occurrence.

To dispatch against the crew board, supply the employees, their duty histories
and a call for each dated service.

```sh
rch exec -- cargo xtask dispatch-crews --scenario fixtures/shortline/crewed-freight.json
```

In this fixture the quarry turn has already called engineer 101 and conductor
102 when the river express needs them. Car 21 reaches yard 3 at 12:30 UTC
on the staffed valley relief. The report identifies the express as the missing
crew call for car 22. Car 23's destination has no scheduled route. The
scenario supplies its own rest windows, credentials, territories and duty limits.
The regular `dispatch-freight` command accepts the same `crew` and `calls` fields
inside an optional `staffing` object alongside `timetable` and `requests`.

To audit what employees actually did, pass their recorded activity and the
time through which the current activity has been observed.

```sh
rch exec -- cargo xtask audit-crew-duty --scenario fixtures/crew/actual_duty_audit.json
```

This short synthetic fixture deliberately exits with status 1. One employee
finishes securement at tick 6 and waits for transport. The other keeps working
through tick 9. The report identifies the first tour-duty overrun at tick 7
and the first rolling-window overrun at tick 8. Missing prior history is
reported alongside any overrun that the observed work alone proves.

The three-stop example uses one car slot between each adjacent pair of yards.
A car can get off at the junction and another can take that place for the
second section. A through car needs both sections in the same booking.

```sh
rch exec -- cargo xtask dispatch-freight --scenario fixtures/shortline/multistop-freight.json
```

In a multi-stop timetable, each train lists its calls and the blocks it carries
between named pairs of stops. Connections refer to block-movement names.
Capacity rows refer to the physical train and can specify a zero-based
`from_stop` for a single section. Dated capacities take precedence over
recurring capacities, and section-specific rows take precedence within each date.

For a holiday or an extra train, add an item such as
`{"service":"valley-local","service_day":0,"change":"annul"}` to
`timetable.weekly.exceptions`. Use `extra` for a date the weekday pattern
normally omits. A change applies to the whole dated train, including its blocks,
connections and available places.

## Check a loaded consist against alternate routes

```sh
rch exec -- cargo xtask check-equipment-route --scenario fixtures/shortline/equipment-routes.json
```

The second car in the example carries a 4,650 mm load. The 4,400 mm canopy
on the direct route excludes it. The 5,300 mm bypass admits the same consist
at its proposed speed of 6,000 mm/s. The report identifies the span and car
that govern each refusal, along with any speed, spacing or special-movement
conditions on an admitted route. The scenario supplies the operating ratings,
axle loads and clearance profiles.

## Check yard-track capacity

```sh
rch exec -- cargo xtask yard-capacity --scenario fixtures/shortline/yard-capacity.json
```

At 08:30 the interchange track's available space drops from two slots to one.
The inbound mill local and the outbound interchange cut both need that slot until
09:00. The report names both jobs and the time of the conflict. Moving the
outbound job to 09:00 fits because the inbound job releases its slot at that
instant. The command exits 3 for an overload and 2 for invalid or missing supply.

## Allocate yard tracks across dated work windows

```sh
rch exec -- cargo xtask assign-yard-tracks --scenario fixtures/shortline/yard-track-allocation.json
```

Give the allocator dated block jobs and their allowed track, lead and access
choices. It selects a complete minimum-cost assignment over those choices,
checking usable length, permitted co-storage, exposed pull order, and any
declared switching work against the existing dated yard checker. Existing
commitments go in `fixed`, with exactly one placement option each; they keep
their windows and order and do not contribute to the new-job objective.

The example reuses two 100-metre tracks for four blocks across morning and
evening windows. The river block can use only the North bowl, so the mill block
takes its South bowl alternative. The resulting full allocation costs 9 yard
preference points. The JSON report includes selected placements and windows,
peak occupied lengths, and charged lead and crew work. Costs are signed,
scenario-defined preference points; totals use widened integer arithmetic.

`stage` and `rehandle` work requires explicit crew, start time and lead-rate
evidence. The allocator accepts at most 128 new jobs and defaults to 100,000
search checks; set `max_search_nodes` to choose another positive budget. Exit
code 0 means the supplied choices have been searched enough to establish an
optimum, 3 means they are infeasible, and 4 means the budget ended before a
conclusion. An unfinished search returns its best complete feasible allocation
when one has been found. Invalid or missing input evidence returns exit code 2.
This is a bounded exact baseline for finite choices; it does not emit a MILP
bound or execute yard movements.

## Recover a missed freight connection

```sh
rch exec -- cargo xtask recover-freight --scenario fixtures/shortline/missed-connection.json
```

Car 20 misses the junction express. Its miss report reaches the planner at
08:40 UTC, after another release batch has reserved one of the later train's
two places. Recovery books the remaining place and changes the planned delivery
from 09:40 to 10:40. The original 09:40 promise remains visible, together with
the resulting hour of predicted lateness and the previous itinerary.

A recovery scenario can also include the crew board and dated calls.

```sh
rch exec -- cargo xtask recover-freight --scenario fixtures/shortline/missed-connection-crews.json
```

Here the regular recovery train has no crew. Car 20 takes the evening train
and is due at 11:30 UTC. Car 21 keeps its earlier reservation on that train.
With only one evening slot, car 20 keeps its original itinerary and the report
shows which crew call would permit a replacement. If a dated section is full,
the recovery report names the cars holding its slots at the time of the decision,
including slots retained for track the cars have already traveled.

The scenario processes release batches and delivered reports in timestamp order.
Reports precede new releases at the same tick; reports are ordered by identity,
and releases by priority and car identity. Bookings persist across batches.
A successful replacement releases the unused suffix, retains reservations for
the reported traversed prefix, and increments the car's itinerary revision.
A failed replacement leaves the current trip and its reservations intact.
Repeating an identical report returns its recorded decision; changing the payload
under the same report ID or attempting a stale replacement produces a refusal.

Every miss identifies the car, shipment, promise, old revision and missed leg,
with the reported location, arrival, readiness, observation and delivery times.
At an intermediate yard, the replacement still needs an explicit connection and
any required carrier handoff from the last traversed inbound movement. A later
miss at that yard retains the same inbound anchor. The original promise deadline
comes from the initial request and cannot be revised by a miss report.

Set `until_ms` to `31140000` (08:39 UTC) to inspect the bookings before the
report arrives; car 20 still has revision zero. The JSON includes active trips,
immutable prior itineraries, recovery decisions, input and checked-path digests,
and cumulative use of every dated train section. Predicted lateness uses decimal
strings to preserve exact arithmetic.

This command is a finite timetable planning replay over supplied reports. The
`run-freight` command below produces misses from committed boarding events and
supports durable continuation, including a physical-arrival and terminal-work
source. Full yard/gym actuation remains a separate integration.

## Execute a booked connection and recover its miss

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/executed-connection.json --until-ms 32700000
```

Car 20 is booked on the junction express, whose boarding cutoff is 08:20 UTC.
The scenario supplies its actual synthetic arrival at 08:18 and completion of
additional work at 08:25. The connection's eight-minute standard makes the car
ready at 08:26. The kernel commits a missed boarding at the dated cutoff even
though readiness precedes the train's 08:30 departure. These input facts produce
the miss; the scenario contains no prewritten miss report.

The report arrives fourteen minutes after readiness, at 08:40. Until then the
planner retains revision zero and its reservations. Car 21 books one recovery
slot at 08:35. On report delivery, car 20 takes the remaining slot, preserves its
original 09:40 promise and records its new planned delivery of 10:40. Its
previous itinerary and traversed-prefix reservation remain in the history.
If no replacement fits, the old itinerary and its reservations stay intact and
the report names the cars occupying the required space.

Pause before the report arrives, save the combined execution/planning state,
and continue using the identical scenario:

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/executed-connection.json --until-ms 31199999 --checkpoint freight.snapshot
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/executed-connection.json --until-ms 32700000 --resume freight.snapshot
```

The resumed report, trace, itinerary history, reservations and checkpoint digest
match uninterrupted execution. Restore binds the full dated graph, capacities,
pending releases and report schedule, then reconstructs the committed prefix.
It refuses changed scenario inputs, corrupted state and backward horizons.

Each `boardings` row selects one leg booked when that car is released. Cars can
finish loading in different batches and still share a connection. Reservations
carry forward across batches. If a delivered miss changes the booking a later
observation depends on, replay refuses the stale observation before publishing
a checkpoint. In this authored example each row supplies the car's synthetic arrival,
additional work completion and report lag. Effective readiness also includes the checked connection standard
and carrier handoff. When readiness equals the cutoff, `same_tick` must select
`before_close` or `after_close`; the scheduler commits that order and preserves
it across restore. A later ready event or successful replacement never changes
the original boarding outcome. Cars sharing a run, stop and block share one
boarding-close event.

This is a bounded synthetic execution and planning integration. It observes one
booked connection per selected car; this example's supplied arrival facts do not establish
physical train movement, yard work, final shipment delivery or a complete gym
episode. The JSON is an observer report with `reality: no-claim`.

## Recover a connection from physical movement and terminal congestion

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/physical-connection.json --until-ms 32700000
```

This scenario executes the generated railroad through the same force-checked
movement model, admitted departure consists, operating rights and track
reservations as `run-physical`. Its `physical` section embeds the freight source,
explicitly maps physical trains to dated carrying movements, and maps the
generated yard/interchange anchors to planning yards. The adapter verifies the
clock, service occurrence, carrier, both endpoints, checked itinerary witnesses
and actual onboard car identity. Only committed terminal tail clearance counts
as an arrival. Physical boardings cannot supply replacement `arrived_ms` or
`available_ms` values.

Two booked cars arrive together at 07:50:26.135 in simulated UTC. Their terminal
has one handling server, and each requires fifteen minutes of work. Car 1's
work finishes at 08:05:26.135; its carrier handoff makes it eligible at 08:19,
before the 08:20 cutoff. Car 2 waits for the same server, then finishes at
08:20:26.135 and misses. Changing the interchange's `servers` from 1 to 2 lets
both cars complete work in parallel and become ready before the cutoff.

The miss report takes fifteen minutes to arrive, reaching the planner at
08:35:26.135. Car 21 has already booked a recovery slot at 08:35. Car 2 takes the
remaining slot, retaining its 09:40 promise and a planned replacement delivery
at 10:40. Physical arrival, terminal work, boarding and planning each retain
their own committed history; a replacement does not erase the original miss.

The observer JSON includes horizon-bounded `physical.car_arrivals` and
`physical.terminal_completions`, the exact source/start/finish event keys,
queue and work durations, and movement/terminal trace digests. Work is
nonpreemptive FIFO by arrival event and car identity, with the lowest available
server as the deterministic tie-break. Starts occupy servers and completions
release them through kernel transactions. This finite synthetic handling model
does not claim receiving-track admission, car custody transfer, classification
maneuvers, crew eligibility or brake-compliance work.

Physical readiness also carries its actual terminal completion event as a
causal prerequisite. If work finishes at the cutoff tick, the resulting Yard
readiness commits in a later round than its cause and the existing boarding
close. An authored `before_close` preference cannot backdate that physical
completion. The components have separate traces joined by these source keys;
there is no claim of one combined global event queue. Counts of pending report
deliveries include only already observed misses, never privately resolved
future outcomes.

Pause after the miss but just before the report is delivered:

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/physical-connection.json --until-ms 30926134 --checkpoint physical-freight.snapshot
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/physical-connection.json --until-ms 32700000 --resume physical-freight.snapshot
```

The combined snapshot contains physical, terminal, boarding and planning
prefixes. Restore binds the full source, including server counts and job
durations, and checks every component at the recorded observation horizon.
The combined freight snapshot schema is now **v3**, using the timetable's
pinned epoch in every component; regenerate older v1/v2 freight snapshots from
their scenario inputs. Without an `onward` declaration this command follows one
selected connection per initially booked car and plans replacement journeys.
The observer schema is **v2**: `eligible_at_cutoff` counts eligible closes;
`boarded` and `connections_made` require actual qualifying onward departures.
A cutoff result alone credits neither physical carriage nor shipment delivery.

## Execute recovered cars on onward trains

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/physical-journey.json --until-ms 50000000
```

This scenario continues the two selected cars beyond their initial terminal.
The express and recovery trains start with genuine parked freight consists.
After actual handling, the kernel sets the selected cars out of their inbound
consist and picks each eligible car up onto its currently booked outbound train.
These are conserved roster operations, with exact car identities and ordered
cuts. A delayed miss report must actually produce a checked replacement before
that replacement can authorize a pickup. The earlier missed attempt remains
in the history after the later train departs.

The `physical.onward` rows bind named dated movements to physical train IDs,
initial parked cars, locomotive makeup, speed limits and ruling grades. Each
route uses the generated physical network and the same pinned force model as
the incoming services. New running times and rear clearances are calculated
from the post-pickup consists. All incoming and outgoing runs then execute in
one physical replay, with the existing track, turnout, departure-consist and
declared operating-rights checks. Incoming occupations remain fixed; onward
trains wait at their declared terminal staging point until their complete
physical path fits between the already admitted occupations.
An optional `departure_delay_ms` holds an onward train beyond its earliest
admissible departure without changing its booked occurrence.

At the 08:20 simulated cutoff, car 1 is eligible but has not yet made its
connection. Its first committed entry on the 08:30 express supplies that proof.
Car 2's original attempt stays missed; after the delayed report is delivered,
its new readiness and cutoff are executed separately for the 09:30 recovery.
Changing handling capacity can therefore change both the selected train and
the subsequent physical arrival, not just a planner's prediction.

The `onward` report includes each issued original/replacement attempt,
`eligible_awaiting_departure`, `departed`, `arrived`, `missed` and `not_carried`
statuses, actual departure/arrival event keys, committed transfers, conserved
car locations, and `destination_arrivals`. An actual terminal arrival retains
the original service promise alongside planned and realized arrival times.
Neither parked train membership nor cutoff eligibility proves departure.
Arrival means terminal tail clearance; it does not claim a customer spot,
unloading, final shipment delivery or a complete gym episode.

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/physical-journey.json --until-ms 30926134 --checkpoint onward.snapshot
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/physical-journey.json --until-ms 50000000 --resume onward.snapshot
```

The snapshot also contains the combined physical replay and the separate
replacement-boarding replay. Restore checks their exact prefixes against the
recorded horizon. Future itinerary revisions, pickups and departures remain
absent from the observer output until they are issued or committed.

This example is a finite same-owner synthetic operation using declared
off-network terminal staging and nonempty parked outbound consists. Successive
physical transfers, named crew/power checks and carrier changes use the
extensions below. Cross-carrier custody requires the separate authenticated
handoff protocol; a timetable eligibility value alone cannot transfer a car.
Receiving-track geometry, classification maneuvers and brake work remain
separate capabilities.

### Form a service from its arriving customer cars

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/formed-freight-journey.json --until-ms 100000000
```

An onward freight service may declare `cars: []`. This creates a waiting
formation under its operating carrier. Its first committed pickup supplies the
actual consist; its departure still requires the checked car identities, mass,
length, route, and movement authority. A locomotive-positioning service remains
a separate, explicitly car-free service kind.

The example declares both the express and the recovery as waiting formations.
Customer cars released by the loading program supply their freight. Changing
loading or terminal handling can put both cars on one service, or move both
onto the recovery after the original cutoff closes.

A formation that receives no eligible cars remains at its terminal. It has no
physical departure, route occupation, crew call, locomotive reservation,
equipment entry, or crew-pay charge. Its issued missed boarding attempts remain
observable. Invalid train references, duplicate resource rows, and unknown
named locomotives still fail validation even when a service is unused.

Checkpoint restoration preserves the forming state and its carrier. The report
does not expose a pickup or departure before the corresponding event commits.

### Compare promised and actual terminal arrival

The `terminal_service` section of `run-freight` accounts for every car whose
release batch has reached the observation horizon, including requests that
received no itinerary. For each car, it shows the original promise, the
first and current planned delivery times, and the committed destination
arrival event when available. An arrival exactly at the deadline counts as
on time. A recovered car retains its original deadline and counts once.

For an active itinerary with physical coverage of its final leg, a car
still waiting past its deadline shows elapsed overdue time. Its actual
lateness becomes known when it arrives. Cars outside that execution coverage
remain in the denominator under `outside_execution`, including a parked car
with no checked boarding for its trip. These counts measure arrival at the
destination terminal. Customer spotting and unloading require later events.

### Let congestion delay the actual onward departure

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/congested-journey.json --until-ms 50000000
```

The express runs at a lower speed in this variant. The faster recovery train
automatically waits for the shared track and turnout clearances. Its loaded
consist, force-checked running times, original booking cutoff and service
promise stay intact; the wait changes its actual departure and terminal arrival.
The scenario needs no hand-authored recovery delay.

Onward services are considered by their earliest permitted departure, with
ties broken by dated service, stop pair and physical train identity. For each
service, an integer interval sweep finds the earliest start on its selected
path. Track use lasts through rear clearance, and internal turnout use lasts
until the incoming train's rear clears the boundary. Releases at a tick permit
new entries at that same tick. This finite dispatcher keeps the selected path
and constant-speed timing; it does not insert a stop on the main or search
alternate paths.

The `onward.dispatch` rows appear when the requested departure time is reached.
They show `held_for_traffic` with elapsed `traffic_wait_ms` while the train
waits, then `departed` with the committed departure event. Future release times
are not published. A checkpoint taken during the wait resumes to the same
carriage, arrival, reservation history and trace as uninterrupted execution.

## Run the freight journey with named crews

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/crewed-journey.json --until-ms 50000000
```

This congested journey calls an engineer and conductor for every incoming and
onward physical train from one shared roster. Each call uses the planning yard
IDs as its crew terminals. The roster supplies the synthetic duty rules,
qualifications, rest history and availability. Calls select the first eligible
pair and reserve both employees through securement and handover; overlapping
services cannot silently share a person.

The recovery crew reports against the requested departure time, before the
traffic hold. Waiting for the track remains mandatory service in that same duty
tour. The operating interval runs from actual entry through final rear clearance,
and the duty proposal includes the remaining securement and handover. A delay
that exhausts either employee's duty budget therefore prevents admission. An
optional `actual_roster` rechecks the selected employees at physical entry;
it cannot silently replace them with another pair.

Add `physical.crew` with `version`, `territory`, `jurisdiction`, `roster`, and one
`calls` row per physical train. Each row contains `train` and `terms`, using the
same call lead, preparation, securement and handover fields as the standalone
crew scenarios. All trains, including the incoming pair and parked onward
services, must have a call. These are scenario-authored rules, not a declaration
of compliance with a real jurisdiction's current law.

Each employee may declare `operating_carriers`, the carriers whose crew boards
they are authorized to serve. Omission retains the existing synthetic owner
board, `[1]`; `[2]` admits tenant operation, and an explicit empty list admits
none. This authorization is separate from craft certificates and territory
qualifications. First-out selection skips unauthorized employees, and named
assignments and actual entry use the same eligibility check. A person listed
for multiple carriers keeps one duty history and one reservation record across
all their jobs. Physical calls bind to the train's independently selected
operator; timetable-only staffing binds to the dated service's carrier.

The `onward.crews.coverage` report shows calls only after their call time and
names the bound `operating_carrier`. It records physical departure and clearance
only after those events commit. While
a train waits, its elapsed `traffic_wait_ms` grows without exposing its future
entry or clearance. `release_ms`, shown after clearance, is the scheduled end of
the declared securement and handover; it does not claim an actual duty-journal
release. Without onward services, crew coverage appears under `physical.crews`.
Snapshots bind both roster versions and resume the same guarded event prefix.

### Carry freight through successive physical transfers

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/multileg-journey.json --until-ms 50000000
```

The runner follows the remaining legs of each selected itinerary through their
declared physical trains. This scenario carries two cars on the inbound train
and a junction express. At the next terminal, one handling server processes two
one-hour jobs. The first car makes the customer local; the second misses its
cutoff and remains in the terminal's declared custody. Adding a second handling
server allows both cars to continue.

Keep the initial `boardings` entry for each car. Later connections are derived
from actual preceding carriage and completed terminal work. Declare each
onward train in `physical.onward` and its transfer work in `physical.jobs`, using
the numeric inbound train identity:

```json
{ "car": 1, "train": 3, "yard": 3, "duration_ms": 3600000 }
```

Existing `"east"` and `"west"` job names remain valid. A deferred job needs the
actual named car/train arrival at that service's destination; an upstream miss
cannot manufacture that arrival or its work. Declared handling after the final
leg also executes even when no further connection follows.

Every stage retains previously admitted track paths, locomotive duties and
named crew assignments. Shared trains are compiled with all their transferring
cars together. Each shared train occupies one stage. Terminal pools can serve
several stages: an immutable reservation calendar retains earlier jobs' servers,
start and finish times, and event identities. Later jobs enter after the pool's
last admitted arrival/car FIFO key; an earlier arrival that would reorder the
reserved work is refused. Carrier changes use the separately declared and
executed interchange protocol below on the same synthetic physical network.

`onward.executions` reports each reached connection, and
`onward.terminal_completions` gives its authentic arrival, start and finish
events with queue and work durations. `connections_made` counts actual onward
carriage across all reached legs; `missed` includes later cutoff misses.
Intermediate arrivals never count as destination arrivals. Checkpoints preserve
movement, additional boarding and terminal-work prefixes.

### Transfer actual freight custody between carriers

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/cross-carrier-journey.json --until-ms 60000000
```

The incoming carrier delivers a named car at the terminal. Its completed
handling job supplies a real setout; the receiving carrier can pick it up only
after the agreement's custody condition commits. The onward train then moves
that same conserved car under explicitly selected trackage rights. Initial
parked cars declare `external_custodian: 2`, and carrier-2 onward services
declare `operation: "trackage"`. Existing carrier-1 inputs retain owner
operation. Parking validates the whole batch before assembling any train.

`physical.handoffs` declares each attempt's interchange, from/to carriers,
physical yard, offer and acknowledgment times, delivery cutoff, receiving-slot
capacity and admitted members. Each member pins a car, inbound train, lineage,
required documentary evidence, delivered documents and optional receipt time.
The example fixture shows the complete input. Its `custody_on` may be:

- `physical_delivery`: transfer on the actual delivery following setout.
- `confirmed_receipt`: transfer on the confirmed receipt of that delivery.
- `delivery_with_documentation`: transfer when actual delivery and all pinned
  documentary requirements have committed for that car and attempt. Documents
  may arrive before delivery or afterward.

Offer, acknowledgment, delivery, documentation, receipt and custody keep their
own event identities. The delivery cutoff does not turn later paperwork into
an earlier event. Missing qualification leaves the car held; a completed
terminal job alone cannot make it available to the receiving train. A custody
event at the boarding cutoff supplies readiness in a later superdense round,
so the original connection remains missed. A later checked recovery can reuse
the genuine custody transfer without setting out or transferring the car again.

`physical.interchange` and `onward.interchange` expose only committed workflow
events and custody transfers from their respective replay scopes, including
the arrival, setout, delivery and qualifying event keys. `onward.operating`
shows the operator, commercial carrier and admitted right after actual
departure. Checkpoints bind the agreement and its evidence and preserve the
same custody boundary when resumed.

The staged compiler preserves already resolved acknowledgments and refusals.
If a later-added pickup would turn a previously compiled capacity refusal into
an acceptance, the combined schedule is refused. General rescheduling between
simultaneous handoff attempts and their future receiving pickups is unfinished.

This executable scope uses declared terminal receiving slots and off-corridor
setouts. Receiving-track geometry, classification maneuvers, customs releases
and commercial settlement remain separate unfinished adapters. Transit rights
do not grant interchange permission; the pinned handoff declaration supplies
that separate scenario input.

### Carry tenant freight with the host's crew and locomotives

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/haulage-journey.json --until-ms 60000000
```

This journey keeps commercial carrier 2's itinerary and actual custody while
carrier 1 operates the onward trains under declared haulage rights. Each onward
service selects `operation: "haulage"`. The crew board supplies employees
authorized for operator 1, and the finite power pool supplies carrier-1
locomotives. Selecting `"trackage"` instead uses carrier 2's authorized crew
and locomotives on the same route. The host's physical operation never changes
the commercial custody established by the interchange.

Onward haulage requires both `physical.crew` and `physical.power`. The dispatcher
uses the physical operator when looking for crew and locomotive availability,
then independently checks the resulting complete route's operating rights.
Both immediate assignments and the existing finite crew/power waiting policies
are supported. Idle tenant resources cannot substitute for unavailable host
resources. A named employee who loses authorization in `actual_roster` prevents
entry; an eligible spare does not silently replace the issued crew.

`onward.operating` separates `operating_carrier` from `commercial_carrier`.
`onward.crews.coverage` identifies the actual operator and named engineer and
conductor; `onward.power` identifies the assigned locomotive units and their
carrier. The existing reports expose calls and physical events on their own
clocks, including recovery and checkpoint continuation. This is an executable
synthetic haulage operation; the commercial contract and settlement adapter
remain separate work.

### Reuse a terminal's handling capacity on a returning journey

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/reentrant-terminal.json --until-ms 80000000
```

Two cars take five physical legs, revisiting the same terminal before their
final delivery. A long handling job for another actual car still occupies that
terminal's sole server when they return. Both returning jobs wait for the
existing reservation, then complete in FIFO order and supply readiness for the
final train. The original handling jobs and boarding decisions keep their exact
event keys.

The same calendar covers incoming and onward work. With multiple servers,
a later arrival may use a free server while an older long job continues on
another; it does not wait for the terminal's entire previously compiled
schedule to finish. Incoming jobs remain reported under `physical`, while
`onward.terminal_completions` and `onward.pending_terminal_events` count only
onward jobs. Checkpoints retain the complete shared calendar and replay its
committed prefix against the exact physical source.

### Recover a missed later connection

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/multileg-recovery.json --until-ms 70000000
```

This variant adds a later customer rescue service. The second car still misses
the customer local because of its actual FIFO handling delay. Its miss report
names the arrival on the junction express, the completed work, the missed
boarding close and the original itinerary. The initial `boardings` row's
`report_lag_ms` also applies to subsequent misses for that car. Only after that
report is delivered can the car planner issue a checked replacement and
authorize pickup by the rescue train.

The original promise and already traversed reservations remain intact. The
missed attempt stays in `onward.executions`; the replacement has its own
revision and real departure and arrival events. If the delivered report is too
late for the rescue cutoff, the car stays in terminal custody with a recorded
`no_itinerary` outcome. A replacement with further legs continues through the
same physical transfer and terminal-work path.

Candidate services receive fixed stages from their declared connection graph
before recovery selects a route. Each stage resolves its reports and checked
replacements before dispatching the combined custody transfers. A recovery
that would change an already dispatched stage or an earlier planning decision
is refused. This supports finite acyclic service graphs within the existing
append-only terminal reservation scope. Checkpoint continuation preserves the full
report schedule while exposing only reports delivered by the observation
horizon; a future replacement never appears early.

The rescue may also belong to a later dispatch stage, after the missed
connection has already set the car out:

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/held-recovery.json --until-ms 70000000
```

This scenario runs an intervening return feeder with its own freight consist.
The waiting car keeps its original setout. The later rescue emits only a new
pickup, after the observed physical frontier, delivered replacement and
boarding close. Dispatch authenticates the car's exact prior arrival,
completed terminal work, carrier and committed setout at the origin anchor;
an external custodian alone cannot establish the car's location. A later
car movement or pending transfer prevents reuse of stale custody evidence.
`onward.committed_transfers` exposes the actual event key and terminal anchor
for each transfer. Earlier arrivals, work completions and custody transfers
remain identical across dispatch stages and checkpoint continuation.

### Hold an onward train until a complete crew is available

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/crew-held-journey.json --until-ms 70000000
```

This journey has six employees for four physical trains. The express crew is
marked off until 08:45. With one hour of call lead and fifteen minutes of
preparation, its first admissible departure basis is 10:00. The recovery train
then draws its crew from the inbound mill local after that crew's actual
movement, declared securement and handover, and required rest. Existing incoming
calls retain their exact employees, times and destinations.

Add a finite retry policy inside `physical.crew`:

```json
"wait_for_crew": { "retry_ms": 60000, "max_wait_ms": 14400000 }
```

The dispatcher tries the requested departure basis, each later retry tick,
and the exact deadline when it falls between ticks. Each candidate is checked
against the full proposed duty, including any power and traffic waits and all
declared work through final release. It chooses the first complete eligible
pair in board order that preserves every already committed crew assignment,
including later calls. A failed candidate reserves no employees, locomotives
or track. This is a finite dispatch policy over the supplied retry times.

`retry_ms` must be positive, and the policy permits at most 1,024 candidate
calls per train. `max_wait_ms` limits the delay of the crew call's departure
basis; power and traffic waits can extend the actual departure further. When
no candidate can cover the complete duty, the command returns a crew refusal
instead of a successful journey report. The option requires physical onward
services. Omitting it retains the original fixed-call behavior.

Once selected, the call and report times stay fixed and the named crew's
subsequent power and traffic waiting consumes its duty budget. The kernel
independently checks the exact engineer and conductor on the proposed and
actual rosters; it cannot silently substitute another pair. Authored rest
windows, qualifications and duty limits remain required.

`onward.dispatch` reports `held_for_crew` with elapsed `crew_wait_ms`. Crew,
power and traffic wait totals sum to the elapsed departure delay. Crew coverage
appears only once that call has been issued, and actual departure and clearance
remain absent until their events commit. A checkpoint taken during the hold
resumes with the same named employees, conserved cars and physical event trace.

### Execute crew duty through actual release

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/actual-crew-journey.json --until-ms 70000000
```

Set `physical.crew.execute_duties` to `true` to execute the admitted crew work
alongside the physical journey. Crew-phase transactions record report for duty,
preparation and departure waiting, operation, securement, administrative handover,
and final release. Operating activity requires the train's committed entry;
securement requires its final rear clearance. The named engineer and conductor
transition together, and the existing actual-roster entry guard still checks
their authorization before the train takes track. A later entry refusal leaves
the previously committed preparation prefix available in its checkpoint.

`onward.crews.actual_duties` contains one journal per employee and assignment.
Each closed activity includes its actual interval and the event keys that opened
and closed it. Open activity includes its start and opening event, with no future
end or release asserted. In this mode, coverage `release_ms` and `release_event`
stay null until both employees actually release; status progresses through
`awaiting_departure`, `operating`, `securing`, `administrative_handover`, and
`released`. `actual_report_ms` and `report_event` identify the committed report.
Journeys with no onward services expose the same fields under `physical.crews`.

This fixture uses six employees for four trains. Employees 101 and 102 complete
the inbound mill local and later operate the recovery train. Their second
journals retain their first assignment's committed work and the intervening rest
supported by the scenario's authored rest windows. Reuse requires the previous
actual release, the matching report terminal, and a contiguous history. It cannot
borrow a future release or replace earlier work with an empty fresh-crew history.

The independent actual-duty verifier audits every committed crew transition.
Between transitions, the kernel schedules a Crew event at the first illegal
millisecond if continued open activity would cross an authored tour or rolling
limit. It checks both employees and every regime independently; an earlier
finding does not hide another employee's or clause's later deadline. Tied
deadlines share one transaction, and an ongoing violation does not repeatedly
arm the same alarm. The next authored transition audits its own inclusive
boundary when it commits, so a legal release leaves no obsolete timer. A refused
movement or handover still aborts at the previous committed prefix; its attempted
time is not reported as observed duty.

Due events recheck the actual journal at their committed tick. They add an audit
without closing the open activity, inventing movement or asserting future work.
The verifier also extends open activity through the requested observation horizon.
`committed_duty_audits` retains the transaction audits; `actual_duty_audits` shows
the current horizon audit, including violations or incomplete history. Querying
an open interval does not close it or advance the replay. Checkpoints bind the
execution mode, employee facts and work program, and resume the same journals,
pending due events, audits, named assignments and physical event sequence. The
actual-duty replay binding is now v2; regenerate earlier actual-duty checkpoints
from their scenarios. Guard-only replay keeps its existing binding.

This mode executes preparation, operation, securement and optional handover under
the supplied synthetic regimes. En-route relief and incoming crew transport are
described below.
Contact events, cancellation of issued calls, exogenous overtime and automatic
stops at duty limits remain separate work. Omitting `execute_duties` keeps the
existing guard-only behavior and its explicitly scheduled release basis.

### Relieve a crew while retaining the same train, freight and locomotives

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/relief-journey.json --until-ms 60000000
```

This journey delivers car 1 on the same onward train 3 while replacing employees
301 and 302 with employees 501 and 502 at an internal stop. Locomotive 103 stays
with train 3 throughout. The scenario's synthetic tour-duty cap is 8,200,000 ms:
one crew cannot cover the complete journey, but both relief assignments can
cover their own operation and required work through release. The incoming pair
is explicitly stationed at crew terminal 4, which identifies the stopping
anchor; no transport to the train is inferred.

The onward service declares its physical stop:

```json
"dwells": [{ "after_step": 4, "duration_ms": 900001 }]
```

`after_step` is the zero-based passage index on that service's selected physical
route. The stop must be internal, unique and positive in duration. The generator
retimes later head passages and every affected rear clearance, and traffic
admission reserves the resulting full occupations. A long train can retain
several approach links while stopped. Merely reaching the stop with its head
does not release those links. This uses the existing constant-speed travel and
stationary-dwell model; stop suitability and braking support remain authored
operating assumptions.

With `execute_duties: true`, the crew card declares the incoming assignment:

```json
"reliefs": [{
  "train": 3,
  "after_step": 4,
  "terminal": 4,
  "incoming_assignment": 3001,
  "terms": {
    "territories": [7], "jurisdictions": [1],
    "call_before_ms": 3600000, "lead_ms": 3600000,
    "prepare_ms": 900000, "securement_ms": 600000, "handover_ms": 300000
  }
}]
```

The original call covers the outgoing segment. Its operating duty ends at the
stopped head's arrival, followed by its declared securement and handover work.
That work determines the handover tick. The incoming crew must report at the
same anchor before that tick and cover its own preparation, remaining movement,
and final release. The dwell must leave the next movement strictly after the
handover. Multiple reliefs form an ordered chain with distinct assignment IDs.
This explicit mode uses fixed calls; `wait_for_crew` is not combined with it.

At handover, the kernel checks the exact incoming pair against the actual roster
and commits outgoing release plus incoming operation in one Crew transaction.
The physical train, consist, locomotive custody and track reservations stay
intact. Later entry requires that committed handover. An unavailable incoming
employee refuses takeover atomically, retaining the outgoing crew's journal and
the occupied approach; an eligible spare is not silently substituted.

`onward.crews.reliefs` contains only committed handovers, with the stopping anchor,
assignment IDs, both employee pairs and the committing event key. Coverage gives
each assignment's `first_step`, `last_step`, `operating_start_event` and
`operating_stop_event`. The outgoing stop is a head-exit event, so its
`clearance_event` remains null. Incoming operation begins at handover, while its
`departure_event` records the later physical entry. Journals and audits retain
these distinct facts through checkpoint continuation.

### Choose a complete relief chain and crews automatically

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/automatic-relief-journey.json --until-ms 60000000
```

The crew card can provide `relief_candidates` using the same row fields as
`reliefs`. These are alternatives for an unissued train call. The caller first
tries a complete whole-train duty. If that cannot be covered, it tries chains
with the fewest handovers first. Within each handover count it examines stop
combinations in physical route order and chooses the first chain whose complete
named duties can all be covered through final release. Input row order does not
set the preference. A feasible single relief wins over a longer chain.

In this example, an earlier stop at step 2 has no complete crew. The caller skips
it and selects employees 501 and 502 at step 4. Supplying an earlier pair still
requires enough duty budget for that pair's longer incoming segment. Raising the
synthetic duty budget enough to cover the whole job produces no unnecessary
handover.

For a journey that needs two reliefs:

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/automatic-relief-chain-journey.json --until-ms 60000000
```

This synthetic scenario uses a 6,000,000 ms duty cap. Neither the whole job nor
either single split fits. The caller selects step 2 and step 4 together:
employees 601 and 602 travel from depot 6 to the first stop, cover the middle
segment, and hand over to employees 501 and 502 for the final segment. Transport,
preparation, securement and handover all count in the checked duties.

The crew calendar searches complete named assignments together, backtracking
when the first eligible pair would prevent a remaining call from being
covered. The reservation applies only when the whole combination succeeds.
Every accepted commitment retains its employees, duty, location and rest; a
failed candidate consumes no employee. Search has a deterministic work limit,
and exhausting it is an explicit error rather than a claim that no crew exists.
The caller uses the delivered roster only. Its exact choice is passed to the
kernel, which independently checks actual facts at execution; truth-only spares
cannot change the selected stop or replace the chosen employees.

This mode uses `execute_duties: true` and fixed calls, with at most 64 authored
candidate stops and 15 selected handovers per train. Search generates chains
lazily, checks at most 4,096 combinations, and shares one 65,536 employee-pair
check budget across the whole duty and all alternatives for each train. A chain
with an insufficient physical dwell still consumes a combination attempt. A
search bound refuses the plan explicitly; no partial chain is reserved.

Base train calls are processed by chronological call priority, preserving
previously accepted plans as fixed commitments. A train cannot combine
candidates with explicit reliefs, or candidates with `wait_for_crew`. Explicit
reliefs continue to accept authored chains. Physical dwells remain part of the fixed
route whether or not a crew change uses them; this selector does not invent new
stopping points or change the traffic schedule. The supplied candidates and
employee facts are bound into checkpoints, and the ordinary committed relief,
coverage and duty reports describe the selected execution.

### Transport an incoming crew from its staffed terminal

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/transported-relief-journey.json --until-ms 60000000
```

This example combines automatic relief selection with an actual incoming crew
journey. Employees 501 and 502 start at terminal 6, travel for 600,000 ms to the
selected relief point at terminal 4, prepare there, and take over train 3.
Car 1 and locomotive 103 remain with the same train. The earlier unstaffed
candidate is still skipped.

An explicit `reliefs` row or an automatic `relief_candidates` row can add:

```json
"transport": { "from_terminal": 6, "duration_ms": 600000 }
```

The row's existing `terminal` is the destination. The report terminal must be
nonzero and distinct, and travel duration must be positive. Preparation and the
physical handover retain their original times; report and call both move
earlier by the travel duration, preserving the declared call lead. Both
employees must actually be at the report terminal. The caller includes
`DeadheadToAssignment` in the complete duty before searching for eligible pairs,
so travel consumes duty and reserves the same finite employees. An unused
candidate creates no transport reservation or event.

The kernel checks the exact named pair before transport departure. That
transaction opens both factual duty journals at the depot. Arrival separately
closes the travel interval and opens preparation at the relief point; takeover
requires that committed arrival. An actual mark-off refuses departure without
opening either employee's transport duty, and an available truth-only spare
cannot replace the selected pair.

For a selected transported assignment, `onward.crews.transports` contains only
committed departures, including employee identities, assignment, origin,
destination, `departed_by` and `arrived_by`. Before departure the list is empty;
while travelling, `arrived_by` is null and coverage status is
`travelling_to_relief`. Arrival is never published from a planned time alone.
Journals retain the exact deadhead, preparation and operating intervals and
their committing event keys. Fresh and resumed execution use the same program,
and checkpoints bind the declared travel duration.

Travel time is an explicit synthetic scenario assumption. This increment models
the employees' movement and duty, without a road-network model or finite van
fleet. Automatic selection retains its declared-stop and bounded-chain search;
dynamic call cancellation and automatic stopping at duty limits remain open.

### Return outgoing crews before final release

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/returning-relief-chain-journey.json --until-ms 60000000
```

This example extends the two-handover chain with return journeys for all three
crews. The first pair finishes handover at terminal 5, waits, then returns to
terminal 2. The middle pair travels from terminal 6 to its assignment at terminal
5, works to terminal 4, and returns to terminal 6. The final pair completes the
route and travels to terminal 4. Each pair remains committed until its actual
return arrival, while the relieved train continues with the incoming crew and
retains its cars and locomotives.

An explicit `reliefs` row or automatic `relief_candidates` row can specify the
outgoing pair's return:

```json
"outgoing_transport": {
  "to_terminal": 6,
  "wait_ms": 300000,
  "duration_ms": 6000000
}
```

The base train call can independently add `release_transport` with the same
fields. It applies to the last assignment after final-route work, including a
train that needs no relief. The destination must be nonzero and distinct from
the physical train-work endpoint, and travel duration must be positive. Omitted
`wait_ms` means immediate departure; it creates no empty waiting interval.
These options require `execute_duties: true` and fixed calls without
`wait_for_crew`.

Selection checks and reserves the complete duty through return arrival before
issuing any part of the chain. Securement and administrative handover retain
their original boundaries. Handover transfers train responsibility and starts
the outgoing pair's waiting or travel; final release occurs only when return
arrival commits. Rest eligibility and a later employee assignment therefore
start from that final release and its actual terminal. Incoming transport still
ends at the physical handover point even when the outgoing crew is released
elsewhere.

`onward.crews.release_transports` reports actual return departures separately
from incoming `transports`, with named employees, assignment, origin,
destination, `departed_by`, and `arrived_by`. The return list is empty before
departure, and `arrived_by` stays null during travel. Coverage moves through
`awaiting_transport`, `travelling_toward_release`, and `released`; `release_ms`
and `release_event` remain null until arrival. Incoming-only scenarios expose
the same fields under `physical.crews`. Checkpoints preserve each waiting,
departure and arrival boundary and reject changed return assumptions.

The existing synthetic `HosRegime` classifies `AwaitingTransport` and
`DeadheadTowardRelease` as limbo: neither consumes its charged tour-duty budget
nor supplies rest. Incoming `DeadheadToAssignment` continues to consume duty.
The fixture deliberately makes the middle crew's elapsed assignment exceed its
charged-duty cap without inventing rest. These classifications do not implement
country-specific legal rule packs or US monthly limbo limits. Return durations
remain explicit scenario assumptions; road routing and finite transport
vehicles are not modeled.

## Run the freight journey with a finite locomotive fleet

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/powered-journey.json --until-ms 50000000
```

Locomotive 101 powers the inbound mill local, remains held until its final rear
clearance, and becomes available after its declared turnaround. The express then
uses that same unit. Locomotive 102 powers the opposing inbound train, and 103
powers the later recovery. Every incoming and onward train draws from this one
named fleet. A unit at another terminal, still on another train, unserviceable,
or awaiting turnaround cannot fill the duty.

Add `physical.power` with `units` and one `duties` row per physical train. Each
unit gives its ID, carrier, planning-yard ID, availability, serviceability, mass
and length. Each duty gives `train`, `locomotives`, `powered` and `turnaround_ms`.
Omit `assignments` to select the longest-available eligible units with identity
ties, or supply exact named assignments for independent checking. The adapter
requires the same counts and powered counts used by the force model, checks the
aggregate mass and length, and admits only the pinned Shortline locomotive mass.
It binds duties to actual traffic-delayed entry and tail-clearance times.

The `onward.power.fleet` report shows committed locomotive custody, location and
availability at the observation horizon. Future assignments and releases stay
private. For a unit `on_train`, `at_anchor` remains its last pool location until
terminal clearance commits; it is not the train's position along the track.
Without onward services, the same view appears under `physical.power`.
Crew and power cards can be supplied together; every physical entry must satisfy
both guards, and checkpoints bind and restore both histories. This finite
allocator checks the declared routes and schedules. Locomotive transfer planning
uses the explicit positioning services below; automatic transfer planning remains
a separate capability.

### Hold an onward train for its returning locomotive

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/power-held-journey.json --until-ms 50000000
```

Set `physical.power.wait_for_power` to `true` to let finite locomotive supply
delay onward departures. In this fixture locomotive 101 needs one hour of
turnaround after the inbound mill local clears. The 08:30 express waits at the
terminal for that unit, then runs its original force-checked route with the same
cars. Its actual departure and terminal arrival move later; its boarding cutoff
and the cars' service promises remain unchanged.

The dispatcher retains every incoming movement and its power commitment. For
each onward service, in requested-departure order, it finds the earliest window
for a complete serviceable complement at the origin, then checks the physical
route. If traffic pushes the train beyond that power window, it searches again
before reserving either resource. A gap before a later committed duty is usable
only if the new movement returns the unit to the next duty's origin and leaves
enough time for turnaround. This is a finite dispatch policy, not a global
optimization or an inferred locomotive positioning move.

With explicit `assignments`, the same named units must become available. With
automatic selection, eligible units are ordered by their preceding availability
time and identity. A permanently missing complement remains an explicit error.
Omitting `wait_for_power`, or setting it to `false`, preserves the fixed-time
assignment check.

The `onward.dispatch` report distinguishes `held_for_power` and
`held_for_traffic`. Its `power_wait_ms` and `traffic_wait_ms` count only elapsed
waiting at the observation horizon and sum to the total departure delay. The
dispatch rows do not publish the unelapsed part of a wait or a projected
departure. Crew calls keep their
original requested-departure basis, so both kinds of waiting consume duty time;
the crew report also exposes the combined `departure_wait_ms`. An otherwise
eligible crew whose duty budget is exhausted by the wait cannot admit movement.
Checkpoints taken during either hold resume the same named locomotive custody,
physical events, car arrivals and delay attribution as uninterrupted execution.

### Position a locomotive for its next freight assignment

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/positioning-journey.json --until-ms 70000000
```

Locomotive 103 starts at the customer terminal, away from the interchange where
the tenant's freight needs host haulage. Train 5 moves that actual named unit
light to the interchange with its own authorized engineer and conductor. After
rear clearance and its declared turnaround, the same unit becomes available for
the haulage express. Removing the positioning service leaves the express without
its assigned power at the origin. Delaying the positioning unit or increasing
turnaround can delay both the freight departure and the conserved car's arrival.

An onward row with `kind: "locomotive_positioning"` declares this service. Its
`cars` must be empty, and every dated timetable section it covers must offer zero
freight capacity. Both physical crew and power cards are required, including a
call and power duty for the positioning train. Its locomotive count, powered
count, length, force-checked route, operating rights and traffic reservations are
checked through the same path as freight. It consumes real train-distance and
gross-mass-distance while adding no car-distance or shipment arrival.

Positioning services enter the existing dispatch queue in requested-departure
order within their declared stage. Declare a supplying move ahead of the
freight service that needs it, and enable `wait_for_power` when finite availability
or turnaround may hold either service. This executes the supplied positioning
plan; it does not invent a transfer or optimize the fleet's routes.

`onward.locomotive_positioning` shows the service once its requested departure
is reached, with actual departure and arrival event keys appearing only after
commit. The existing crew and power reports retain the named employees and
locomotive custody through the move and later reuse. `onward.totals` measures the
combined incoming and onward movement history through the observation horizon.
Checkpoints preserve those physical, resource and custody prefixes, including
an engine in transit or awaiting turnaround.

## Enforce equipment limits throughout a freight journey

```sh
rch exec -- cargo xtask run-freight --scenario fixtures/shortline/equipment-journey.json --until-ms 50000000
```

Add `physical.equipment` to check every incoming and onward physical departure
against supplied axle-load, clearance, speed and operating-condition limits.
The adapter builds each equipment consist from the actual departure manifest:
cars retain their identities and order after pickups, while named locomotive
assignments supply the individual engines and their dimensions. When power
waiting delays a departure, the equipment checks use the resulting occupied
intervals.

The example carries the same selected cars through the incoming service,
terminal transfers and original or recovered onward service. Equipment
admission uses the existing independent route checker, and the kernel checks
the admitted basis again at each physical entry. Separately supplied entry
facts can expose a changed lading or infrastructure revision when the train
actually reaches that entry.

The observer reports equipment only for committed entries. Future consists and
entry findings stay private. Checkpoints bind the equipment declarations and
resume the same guarded physical prefix. These checks use the scenario's
supplied ratings and geometry; they do not infer missing infrastructure ratings.

## Compare actual freight service under two operating plans

```sh
rch exec -- cargo xtask compare-freight --baseline fixtures/shortline/physical-journey.json --candidate fixtures/shortline/congested-journey.json --until-ms 50000000
```

Both scenarios run through the same simulated time. The report pairs each
released car by car, shipment and original promise. A negative
`candidate_minus_baseline_ms` means the candidate reached the destination
terminal earlier. Each measured delta includes the underlying arrival events.
When either run has yet to record an arrival, the delta stays null and the car
counts toward `without_paired_arrival`. The total covers only pairs with both
arrivals. Each arm also reports its own full service counts.

The two arms must use the same timetable epoch, generated geography, yard
mappings and demand, including readiness, release times, priorities and
deadlines. You can vary the trains, timetable, terminal servers and resource
constraints. Reordering demand rows leaves pairing unchanged.

### Does faster delivery bring cash in sooner?

```sh
rch exec -- cargo xtask compare-freight --baseline fixtures/shortline/commercial-journey.json --add-server-at-yard 2 --until-ms 32000000
```

Use `--add-server-at-yard` in place of `--candidate` to give one physical
yard one more handling server. Both runs start from the same input. The
report records the yard, both server counts and the two input digests.

At 32,000,000 ms the additional server lets car 2 make the express. Its
arrival brings forward $1,360 in synthetic freight earnings and the same
amount in receivables. Both runs still have $100 in cash. Set `--until-ms`
to 50,000,000 to see the baseline catch up. Both runs have now earned
$2,720 and received $800. Of that receipt, $600 has been applied, leaving
$2,120 outstanding and $200 unapplied.

With identical commercial terms, `commercial` compares the booked amounts
from each execution. Each amount has `baseline`, `candidate` and
`candidate_minus_baseline` in decimal strings of USD cents. Commercial
cars carry their own recognized amounts and charge legs. The last ledger
period supplies closing cash, receivables, payables and the unapplied
balance in each direction. Both arms use identical payment instructions
and dated settlements. Only a recorded transfer changes cash.

To see a receipt follow delivery, keep the mill's existing payments for
car 1 and instruct the shipper to send $1,000 one minute after car 2 earns
its linehaul. The railroad applies it 30 seconds later.

```sh
input=$(mktemp ./shortline-collections.XXXXXXXX)
jq '.commercial.collections = [{
  leg: "1:17:8:2:linehaul", cents: 100000, pay_after_ms: 60000, apply_after_ms: 30000
}]' fixtures/shortline/commercial-journey.json > "$input"
rch exec -- cargo xtask compare-freight --baseline "$input" --add-server-at-yard 2 --until-ms 31984680
```

Check `commercial.candidate.collections` for the three timestamps. Car 2
earns its linehaul at 31,894,680 ms. At 31,954,680 ms the extra $1,000
appears in cash and unapplied receipts. At 31,984,680 ms the application
leaves $350 of car 2's linehaul and its $10 fuel charge outstanding.
The baseline receives the same payment at 35,553,367 ms. At 100,000,000 ms
both arms have $1,900 in cash and $920 in receivables.

`operating_cost_scope` names the configured expenses. Check pending work
and pricing gaps in each arm before interpreting a difference. An unknown
amount or margin gives a null delta. The comparison excludes the cost of
installing another server. Scenarios without commercial terms retain the
service-only report.

### Can the railroad cover a supplier payment before the next close?

Set `commercial.cash_floor_cents` to the minimum cash balance you want
to maintain. In this example the railroad starts with $100, needs to
keep $20 on hand and pays a supplier $600 between the express and
recovery receipts.

```sh
input=$(mktemp ./shortline-reserve.XXXXXXXX)
jq '.commercial.cash_floor_cents = 2000 |
    .commercial.collections = [{
      leg: "1:17:8:2:linehaul", cents: 100000, pay_after_ms: 60000, apply_after_ms: 30000
    }] |
    .commercial.management.settlements += [{
      kind: "cash_moved", transfer: "supplier", party: "vendor", at_ms: 33000000, cents: -60000
    }]' fixtures/shortline/commercial-journey.json > "$input"
rch exec -- cargo xtask compare-freight --baseline "$input" --add-server-at-yard 2 --until-ms 100000000
```

Both runs close at $1,300. At 33,000,000 ms the baseline drops to
−$500, so it would need **$520 more at opening** to hold the reserve.
It recovers when the shipper pays at 35,553,367 ms. With the extra
server the receipt arrives before the supplier payment and the lowest
balance is the opening $100.

`run-freight` reports `commercial.liquidity`. In `compare-freight`, look
under `commercial.baseline.liquidity` and `commercial.candidate.liquidity`.
Each shows the first breach, the lowest balance and the first tick ending
back at or above the floor. A null time on a cash point denotes opening.
A null `first_recovery_ms` means no recovery was observed through the cut.
Only recorded cash transfers change these balances.

For transfers at the same millisecond, `payments_first` and
`receipts_first` give the two extremes. The floor is `held` if every
ordering holds it, `breached` if every ordering breaks it, and
`order_unresolved` otherwise. The paired `commercial.extra_opening_cents`
compares the extra cash needed to cover every ordering through the
horizon. The calculation leaves the books and train movements unchanged.

### Does an earlier train return an empty car sooner?

```sh
rch exec -- cargo xtask compare-freight --baseline fixtures/shortline/customer-cycle-journey.json --add-server-at-yard 2 --until-ms 100000000
rch exec -- cargo xtask compare-freight --baseline fixtures/shortline/customer-cycle-journey.json --add-spot-at-site 19 --until-ms 100000000
```

The first command adds handling capacity at the interchange. The second
adds one unloading spot at customer site 19. Each starts from the original
scenario. Use `--candidate` for a scenario with several changes.

To see the unloading queue in isolation, set `servers` to 2 for yard 2 in
a copy of the fixture. Use that copy as the baseline for the second
command. Both cars now make the same express. In the
`extra_spot_returns_a_car_earlier_without_advancing_its_train` test, car 2
finishes unloading at 33,454,682 ms with two spots, 1,499,999 ms sooner
than with one. Its release report arrives at 34,054,682 ms. The test
also marks the returning car as repair-only and checks that the earlier
release preserves that restriction.

For each car with customer work, compare its terminal arrival with
`unloading.candidate_minus_baseline_ms`. The three entries measure when
the customer received the car at the spot (`placement`), when unloading
finished (`physical_empty`), and when the railroad received the release
report (`empty_report`). A negative value means the candidate was earlier.
Each arm retains the underlying events. The inventory row appears only
when the release report and equipment facts have arrived. Its mechanical
restrictions, allowed sites and availability time still apply.

The top-level `unloading` section counts cars with a released job in
either run. Each stage has its own pair count. A missing event, a job in
only one run or a different site leaves the time difference null. With
no pairs the total is null too. A measured zero means the times matched
for that car, or the differences cancelled in the total.

## Distribute empty freight cars

```sh
rch exec -- cargo xtask distribute-empties --scenario fixtures/shortline/empty-car-orders.json
```

The grain elevator and feed mill order seven covered hoppers between them. Five are
available, and the elevator’s train can take three. The minimum-cost plan sends
three cars to the elevator and two to the mill. Its modeled cost is **$26.00**, including
$6.00 for the moves and $20.00 in penalties for the two unfilled requests.

The JSON specifies one pool of interchangeable cars, yard stocks, storage limits,
dated movement slots and order windows (both endpoints included). Movement capacity
is the number of slots already allotted to this pool. Buckets default to one hour.
Use `bucket_ms` to change their duration. Specify a single currency (USD, CAD or
MXN) and express costs in its minor units.

The report lists the movements to make, deliveries, shortages, storage intervals and
remaining cars by yard. Its cost breakdown and flow receipt cover the supplied capacities, costs and
order penalties. With infeasible physical storage it reports `infeasible` and
exits 3. Malformed scenarios exit 2.

To route several pools on the same trains, supply `shared_moves` and a `pools`
array. Each pool lists its eligible moves, car length and gross mass, stock,
storage allotment and orders. Pools commit in ascending priority and pool ID.
Each takes its minimum-cost plan within the remaining car, millimetre and
kilogram limits. The total is the cost of this priority policy. The report
includes the independently checked combined load on each movement.

```sh
rch exec -- cargo xtask distribute-empties --scenario fixtures/shortline/shared-empty-moves.json
```

In this fixture a hopper and one boxcar fit the early service. The second
boxcar takes the later train, delivering all three cars for $4.50.

## Generate a Shortline layout

```sh
rch exec -- cargo xtask gen-topology --card shortline-mini/v1 --seed 42 --report mini.json
```

The mini card generates three customer sites. Use `shortline/v1` for twelve. Omit `--report` to print the JSON. Each report includes the yard and interchange, track lengths in millimetres, the topology digest, and the ordered links on a shortest physical path from the yard to each destination. The same card and seed reproduce the layout. These distances describe connectivity. Operating rights and timetables are separate layers.

### Run a synthetic passing meet

```sh
rch exec -- cargo run --locked -p frr-gen --example shortline_meet -- shortline-mini/v1 42
```

Two trains leave opposite terminals on the generated corridor. The example uses a 250-metre, 600-tonne eastbound train and a 450-metre, 900-tonne westbound train, each with a fixed speed. The timetable selects a passing siding that fits the shorter train and accounts for the rear of the opposing train clearing the shared track. The output gives each train's departure, arrival and rear-clearance times in simulated milliseconds, followed by the combined gross kg·mm over the tracks traversed. This engineering fixture models one meet with off-corridor terminal staging.

### Execute the meet through the kernel

```sh
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 --report completed.json
```

This command derives the train lengths and masses from 28 individually identified cars,
checks the generated timetable independently, and executes head-entry, head-exit and
rear-clearance events through the kernel. Each track unit stays reserved until the owning
train's rear clears it. Movement usage commits with each head exit and accumulates exact
gross kg·mm, car·mm and train distance. The JSON contains the committed usage rows, event
frontier, trace and checkpoint digests. Integer quantities use decimal strings, preserving
their exact value in JSON consumers.

The `car_arrivals` rows name the cars actually aboard when their train's rear
clears the terminal boundary. Each row retains the train, terminal anchor,
committed tick and source event. A head exit or intermediate clearance does not
produce a terminal arrival. Later switching cannot give a newly picked-up car
the arrival history of a car that was set out, and checkpoint continuation
preserves that history. These are movement facts: they do not establish setout,
yard-work completion, connection readiness or shipment delivery.

The replay also admits an explicit synthetic operating leg for each train. The
default `--operation owner` uses carrier 1 for both operation and commercial service.
Two alternatives exercise the same physical meet with different carrier roles:

```sh
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 --operation trackage
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 --operation haulage
```

Trackage uses carrier 2 as the operator and commercial carrier. Haulage keeps
carrier 1 as the physical operator while carrier 2 supplies the commercial service.
The bounded service selector considers complete declared legs and checks ordered
spans, direction, endpoints, traffic and the interval through final rear clearance.
The kernel repeats admission at each actual entry. The JSON `admission` field
identifies the selected permission and leg; movement usage names the actual operator.
The `input_digest` binds the full scenario and operating permissions. The event
`trace` can remain equal when those permissions change without changing physical
event keys or payloads; the input and checkpoint digests distinguish those scenarios.
These are declared synthetic transit rights, not claims about real railroad agreements
or authorization of terminal switching.

Pause after a bounded number of additional events and continue from that state:

```sh
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 --max-events 7 --checkpoint meet.snapshot --report paused.json
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 --resume meet.snapshot --report resumed.json
```

The resumed final report is identical to an uninterrupted execution. A checkpoint binds
the card, seed, roster, physical spans, routes, epoch, event times and issued operating
legs. Restore checks its committed history before continuation; changing the operation
mode, seed or saved state refuses
the resume. The event budget counts new work for this invocation, while report totals are
cumulative. A zero budget inspects the initial or restored state. Omit `--report` to print
the JSON, and use `--checkpoint` on any invocation to save its resulting state.
Give `--resume`, `--checkpoint`, `--report` and `--train-sheet` separate
paths. The saved input cut must remain available for another replay.

The physical arrival and departure observations advance the physical script
binding to version 3. Physical checkpoints created before these features must
be regenerated from their scenario inputs; they cannot silently resume without
the new facts.

### Which tracks were busy in the first five minutes?

```sh
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 \
  --traffic-window 0..300000 --traffic-window 300000..86400000
```

Read `traffic.windows[0].spans` for the first five minutes. Sort by
`occupied_ms` as an integer to find the busiest sections. Each row names
the train-sheet `unit`, link, track kind and length, including unused tracks.
The intervals use elapsed milliseconds, include the start and exclude the
end. Give them in order without overlap. Gaps are allowed.

Three events answer different questions.

| Event | What the section records |
| --- | --- |
| Head enters | One entry and the train's gross kilograms in `entered_gross_kg`. |
| Head leaves | One `head_exits` count and the crossing's full `gross_mass_distance_kg_mm`, matching the movement usage row. |
| Rear clears | Occupation ends. Until then the train contributes time in every window it overlaps, including while stopped. |

A long train can occupy several sections at once, so the sum
`train_span_ms` can exceed elapsed time. For these cards, `route_length_mm`
measures the main line. `track_length_mm` includes sidings, industrial
spurs and terminal leads. Lengths count the infrastructure once per run.

Add `--max-events 7` to inspect a cut. A `partial` window includes only
committed events and elapsed occupation through `frontier_tick_ms`. An
`unobserved` window has no data yet. A `complete` window is final. You
can choose different windows when resuming from the same checkpoint.

### Recheck the loaded train before it enters each track

```sh
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 \
  --freight fixtures/shortline/retimed-freight.json \
  --equipment fixtures/shortline/replay-equipment.json --operation haulage
```

The eastbound train picks up cars 18 and 19. Before each track entry, the
kernel compares the ordered train, its actual car masses and lengths, its
locomotive complement, the dated span and the scheduled speed against the
equipment approval. In this synthetic scenario a low siding clearance can
prevent the proposed route from being admitted (RC-410). If car 18's lading
revision changes after approval, the kernel refuses entry (RC-731) before it
reserves the track or records any mileage for that passage. A checkpoint also
binds the equipment inputs used for that run.

### Run the meet with named crews

```sh
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 \
  --crew fixtures/shortline/replay-crews.json --equipment fixtures/shortline/replay-equipment.json
```

This card checks eligibility. Its coverage rows give the assigned
engineer and conductor and **scheduled** operating and release times.
For committed reports, operating intervals, securement, handover and
final release, [enable duty execution](#what-does-a-five-minute-hold-cost).
A crew card may supply an `actual_roster` with
different availability or qualification evidence. If either named employee
is ineligible, entry fails before the kernel grants track authority. Resume
the checkpoint with the same crew and equipment inputs.

### Assign and reuse individual locomotives

```sh
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 \
  --freight fixtures/shortline/retimed-freight.json \
  --power fixtures/shortline/power-pool.json \
  --equipment fixtures/shortline/replay-equipment.json \
  --crew fixtures/shortline/replay-crews.json
```

The power pool gives each locomotive a stable identity, operator, terminal,
availability time and serviceability status. The default selects the
longest-available eligible units, breaking ties by locomotive identity. In
this fixture the older unserviceable unit 90 is skipped; eastbound takes 101
and westbound takes 201. The existing Shortline force model checks the requested
total and powered locomotive counts. Pool units use that same pinned mass and
traction card and the pool's declared common length.

Assignment checks the complete dated chain. An engine must be at the departure
terminal, belong to the physical operator, and have completed its prior duty
and turnaround. No implicit repositioning connects different locations.
Insufficient power leaves a request unassigned and prevents this physical replay
from starting. Supply `assignments.eastbound` and `assignments.westbound` arrays
of `{"locomotive":101,"powered":true}` to check an explicit allocation instead.

The kernel reserves the named units with the train's first track entry and
releases them at its final rear clearance. A later train can take those units
only after that release has committed and the turnaround has elapsed. Equipment
route checks use the same ordered locomotive identities. Crew, equipment and
power guards operate together. The JSON `power` field shows assignments and the
fleet's current custody, terminal and next availability. While an engine belongs
to a train, its anchor denotes the last pool location, not a claimed arrival.
Checkpoints bind all supplied guards and preserve the committed power state.

One engine can perform both directions when the second departure leaves enough
time for the first train to arrive and turn around:

```sh
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 \
  --freight fixtures/shortline/one-engine-cycle.json \
  --power fixtures/shortline/one-engine-pool.json
```

The timetable uses a direct terminal-to-terminal sequence when one train's rear
clears the entire corridor before the other starts; overlapping services retain
the passing-meet scheduler. The report identifies `schedule_kind` and uses null
siding fields when no passing meet occurs.

This bounded synthetic fleet model uses supplied serviceability and homogeneous
traction units. Fuel consumption, inspection expiry, shops and explicit
repositioning services remain separate integrations. Crew eligibility is checked
when `--crew` is supplied.

### Retime a freight meet after a pickup

```sh
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 --freight fixtures/shortline/retimed-freight.json
```

In this scenario the eastbound train picks up two loaded cars before departure on a
1.2% ruling grade. The generator uses the Shortline traction and resistance cards to
calculate a steady speed for each direction, capped at the service's speed limit.
It reschedules both trains, choosing a siding for the revised lengths and holding the
opposing train until the turnout clears. The report gives the planned head arrival
and tail clearance for each train alongside the kernel's committed usage.

The JSON lists every car once. Each service names its initial cars in consist order,
its locomotive complement, and its operating conditions. Unassigned cars start in
terminal custody. Each pickup or setout identifies the cut by car IDs and the car
immediately ahead of it. Use `null` for an exchange at the head. The time of a
switch must precede that service's ready time. Locomotives contribute to train length
and gross mass. Only freight cars contribute to car-distance.

Both generated cards support this mode and the three `--operation` choices. Resume
with the same freight file, topology card, seed and operation. The input digest binds
the exact bytes of the freight file, departure consists and operating permissions.
Grades are direction-specific synthetic inputs. Timing uses one speed per train
with explicit meet holds and off-corridor terminal staging.

To run the full Shortline with its synthetic elevation profile, pass
`--card shortline/v1` and set `"profile": "profile:sl1-synthetic/v1"`
at the top level of the freight scenario. Omit `ruling_grade_ppm` from
both train entries. The run derives each direction's maximum uphill
grade from the 60-mile spine. The steeper, shorter pitch governs the
reverse trip.

For coefficient sensitivity studies in Rust, use
`ShortlinePerformance::load_sensitivity` with `DavisSensitivity::Scale`
to vary the constant, linear and quadratic resistance terms independently.
`OneNegativeBLoadedCar` applies a negative linear coefficient to one
loaded car in the supplied makeup. Each altered force law has its own
Davis digest.

### Find a freight car’s earliest delivery

```sh
rch exec -- cargo xtask plan-trip --scenario fixtures/shortline/connecting-freight.json
```

Car 20 can take a direct train or change carriers at yard 2. In the supplied timetable
the connecting route arrives at **09:40 UTC**, 30 minutes before the direct service.
Change the handoff’s `eligible_ms` to `30000000` (08:20 UTC) and the car takes the
direct train. The interchange now reaches the express cutoff exactly, and the scenario
supplies no evidence that the car became ready before boarding closed.

The JSON supplies a released car, its original promise, two-stop dated service
occurrences, and explicit connections. Times are elapsed milliseconds from Monday
2026-11-30 00:00 UTC on the synthetic fixed-offset calendar. Each named occurrence
has one pickup block. The cutoff uses the departure’s template week; the arrival must
be representable by that two-stop weekly pattern. A carrier change needs an eligible
handoff between those carriers. The search uses the later of the release and planning
times and independently checks the selected trip against the dated service rows.

The command prints the legs, cutoffs, handoffs, planned delivery, and the digests
of the input, timetable and checked trip. If the car cannot reach its destination,
it reports the first gap and exits 3. Invalid scenario data exits 2. Service times
are timetable inputs; this command plans a trip and makes no real-carrier claim.

For a car released on Friday after both origin cutoffs, run the weekday timetable:

```sh
rch exec -- cargo xtask plan-trip --scenario fixtures/shortline/weekday-freight.json
```

The car boards the following Monday and arrives at 09:40 UTC. In `timetable.weekly`,
each named service has a `service_days` mask from Monday (bit 0) through Sunday
(bit 6). The planner includes occurrences that intersect `[start_ms, end_ms)` and
retains their complete dated stops, including runs already in transit. Each named
connection keeps the number of operating dates between its example departures.
Handoff eligibility shifts with the inbound occurrence on the fixed UTC calendar.

## Contents

- [Design in brief](#design-in-brief)
- [Subsystems](#subsystems)
- [Delivery ladder](#delivery-ladder)
- [Repository layout](#repository-layout)
- [The beads graph](#the-beads-graph)
- [How the plan was produced](#how-the-plan-was-produced)
- [Reading guide](#reading-guide)
- [License](#license)

---

## Design in brief

- **Five layers:** physical, rights, service, traffic and commercial. Each is modelled deterministically and with rights awareness.
- **Network twin from free public data.** Every source carries provenance, and licence lanes are kept physically separate.
- **Sealed synthetic railroads.** Agents run whole companies on these and are scored.
  - The first company is the short line **Shortline-1** (M1). Class I corridors and a three-country aggregate scenario follow.
  - Scoring applies hard requirements first: safety exposure, law, conservation and contracts. Only then does it rank by long-run discounted truth cash value.
- **Earned realism.** Realism is qualified one functional at a time against public evidence. An integrated real-network output says `reality: no-claim` until its own binding inputs and outcomes qualify.
- **Accounting to the cent.** [franken_accounting](#substrates) is the book of record and certifies eligible sampled episodes.
- **Evidence labels everywhere.** Every load-bearing statement carries exactly one label: FACT, FACT[U], DESIGN, TARGET, HYPOTHESIS and so on (plan §0.1).

### Substrates

- **asupersync 0.7.0** and the franken suite of Rust crates.
- **frankensim** and its materials database. FrankenRailroads extends it with a rail materials and physics pack (Rail Mill), gated pack by pack and kept off the critical path.
- **franken_accounting** as the book of record.

The [frr-cli crate](crates/frr-cli/Cargo.toml) already defines the `frr` binary.
The wider design includes `frrd`, `frr-mcp`, `frr-tui`, `frr-release` and
the Gymnasium annex `frr-py`.

## Subsystems

Each subsystem has a codename and a section of the plan.

| Codename | Scope | Plan |
|---|---|---|
| **Gauge** | The epistemic core: the semantic truth model, evidence classes, the universal Claim, the forecast and calibration ledger | Part II, §6–§10 |
| **Waybill** | Source registry, provenance and licence lanes (`frr-src`, `frr-ingest`) | §11 |
| **Roadbed** | Network and rights twin (`frr-net`) | §12 |
| **Fieldbook** | Hidden-infrastructure inference (`frr-infer`) | §13 |
| **Test Track** | Sealed synthetic railroads | §14 |
| **Train Sheet** | The simulation kernel | §15 |
| **Trip Plan** | The operating plan (`frr-plan`) | §16 |
| **Hump** | Yards and terminals (`frr-yard`) | §17 |
| **Section Gang** | Assets, degradation, inspection and maintenance | §18 |
| **Rail Mill** | Materials, physics generators and the frankensim rail-v1 extension | §19 |
| **Extra Board** | Crews, hours of service and workforce (`frr-crew`) | §20 |
| **Yard Check** | Calibration, identifiability and the truth signal | §21 |
| **Tariff** | Commercial: demand, pricing, cost and interchange | §22 |
| **Paymaster** | Accounting through franken_accounting, the truth ledger and the metric engine | §23 |
| **Train Order** | DecisionCards, the value of sample information and the scenario index | §24 |
| **AFE** | The capital program as a set function | §25 |
| **Rule Book** | Regulation and operating rules as versioned data, compliance state machines and disclosure mirrors | §26 |
| **Roundhouse / Interlocking / Dispatcher / Cab** | The gym environment, the authority model, the reference agent and the operator surfaces | Part IV, §27– |

## Delivery ladder

| Rung | Window | First checkable outputs |
|---|---|---|
| **W0** (Week 0) | 2026-11-27 → 2026-12-31 | The EP 724 archive path, which must be filed **before 2026-12-31** |
| **M0** | Months 0–3 (2026-12-01 → 2027-02-28) | Foundations: the core types, registries, the source pipeline and the gate harness |
| **M1 … M6** | The following milestones | Shortline-1, then Class I corridors and the three-country aggregate |
| **MP** | Unordered | Work outside the main ladder |

Delivery is gated: each milestone exit judges its gates and kill criteria from recorded evidence. Plan Part VII has the full ladder.

## Current core APIs

The pure `frr-core` library has no clock, network or filesystem inputs. These internal building blocks are available to the later model crates:

| Module | Available behavior |
|---|---|
| `ids` | Kind-checked world, company, principal and desk identities; ordered desks; distinct generation and belief-revision values; schema IDs, signatures and content references. Fixed-width wire formats retain their kind tags and exact integer bits. |
| `key` | Stable entity keys and arena handles, plus deterministic `EventKey` ordering by tick, round, phase, target, origin and origin sequence. `DpKey` preserves decision priority and desk order. The [scheduler](#current-scheduler-foundation) assigns event keys and tracks per-origin sequences. |
| `time` | Checked scenario ticks and POSIX instants, pinned scenario epochs, Gregorian dates, half-open windows, and separate simulation, delivery and publication cursors. Exact elapsed time is available on an explicitly admitted no-leap POSIX support; other scale conversions return a typed fault. |
| `time::calendar` | Pure civil-time resolution over caller-supplied, content-addressed zone transition tables. Ambiguous and nonexistent labels require explicit resolution evidence; operating days use resolved boundaries, including DST and midnight-crossing rollbacks. Location/purpose assignments are effective-dated and have no implicit geographic fallback. |
| `quantity` | Checked physical quantities, exact rational arithmetic, mass/car distance, native-unit speed thresholds, and reporting residuals. |
| `money` | Checked USD/CAD/MXN minor-unit amounts, dated rational FX quotes, exact selection witnesses, ordered cross-rates, and receipts that replay to the input, output, residual and law. Missing synthetic days and late-publication selections refuse instead of borrowing another rate. |

Money translation uses `ReportScale` with **zero decimal places**, because the reported unit is already the target currency's minor unit. It rounds once and retains the exact residual; JSON monetary amounts and FX quote/residual integers use canonical decimal strings. Paymaster supplies the admitted purpose, source field, applicability and information cutoff. The pure selector verifies those supplied identities; it does not choose legal payment conventions or banking calendars.

Calendar callers supply the transition tables and source digest; the library does not read host time-zone settings or bundle an IANA release or TZif importer. Tests use explicitly synthetic tables. Tables must cover the complete candidate-instant range for a civil label; clipped coverage refuses instead of silently losing a fall-back occurrence.

These are partial foundation deliveries. Clock witnesses, Gauge's claim semantics, the integrated simulation kernel, FA posting/certification, cross-ISA qualification and the remaining bead acceptance evidence are still outstanding. Core and kernel regressions run independently before the workspace's archive-completeness gates so their results remain visible while the Week-0 capture work continues.

## Current scheduler foundation

`frr-kernel` uses the existing core `EventKey` and a four-ary priority queue. Handler children are assigned against the executing event; external work at the current tick enters the next round. Per-origin 64-bit counters make ordering independent of payload arena slots. Backward or stale scheduling raises the plan's RC-522 integrity fault; round/event limits and undeclared same-tick children raise RC-523.

The generic `scheduler::Scheduler<P>` is a kernel assembly component. An adapter prepares record writes, child requests, observations and usage against a read-only view, then supplies a mandatory invariant validator. The scheduler preflights the complete transition and commits the event, writes, children, counters, outputs, trace and frontier together. Refused preparation, validation, ordering or arithmetic leaves the semantic checkpoint unchanged. Same-tick limits count committed events: the last permitted round commits, and a subsequent out-of-limit event refuses before its handler runs.

`checkpoint()` encodes pending events in key order with their canonical payloads, all origin counters, records, committed outputs and trace. `restore()` requires the expected content digest and replay configuration, checks structural and history consistency, and reconstructs fresh arena slots. Configuration identity binds the caller's scenario/code/table digest, epoch, limits and declared same-tick edges. The regression suite compares a restored continuation with an uninterrupted run and rejects malformed checkpoints even when their digests have been recomputed.

This component does not yet implement railroad event adapters, resource authority, car or crew conservation, actor acceptance/idempotency, integrated world forks, or throughput qualification. Opaque adapter records acquire their domain semantics in the adapter's validator. The static zero-delay cycle/variant registry and cross-ISA evidence also remain outstanding; dynamic bounds do not certify those obligations.

### Compare kernel dispatch costs on synthetic trains

The T-KERN-1 experiment gives independent trains a seeded timetable and
counts a day only when every train finishes its events. The four-ary queue
uses the kernel's real child-insertion and frontier rules. The other methods
use a task with a mailbox per train, a fiber per train, or a one-second
time step over active trains. They compare costs on the same inputs.
Only the queue enforces global causal order.

```sh
rch exec -- cargo run --release --locked -p frr-bench -- spike unpinned cards
```

The cards declare 3,800 subdivision events, 1,000,000 regional events and
5,900,000 continental events. Each includes the seed, phase weights,
generated counts and a BLAKE3 digest. Unpinned runs count as contended.

For the full comparison, run `e2e/kernel_spike_throughput.sh` inside a
scheduled Linux allocation with `BENCH_ALLOCATION` matching the applied
affinity (for example `cores=3` on CPU 3) and `FRR_HARNESS_BIN` pointing to
the built harness. The script builds the release benchmark, checks a
one-microsecond spin against the null handler and compares final train
states. The report under `target/bench/t_kern_1_spike/<run_id>/receipt.json`
separates charged CPU time from elapsed time and records peak process
memory and host load. These synthetic results cannot qualify integrated
railroad throughput.

## Run bounded world ensembles

Run generated physical worlds through the runtime's shared admission and slice
accounting with the offline batch command:

```sh
rch exec -- cargo xtask run-physical-batch --card shortline-mini/v1 \
  --seeds 42,43,44 --workers 2 --max-events 100000 --slice-events 256 \
  --report ensemble.json
```

The command constructs each mutable world only after admission and uses the
same checked physical source as `run-physical`. `--freight` selects that
command's authored, force-checked freight source. Completed worlds appear in
canonical seed order, with physical traces, event counts, distance totals and
slice accounting. Input order and worker count do not change a world's
physical result. The successful aggregate is present only when every enrolled
world completes; cancelled or failed batches have no successful aggregate.

### Run an ensemble with named crews and locomotives

Use the same four scenario files and operating agreement as
[`run-physical`](#assign-and-reuse-individual-locomotives). For example,
these two worlds run a synthetic haulage service. Carrier 1 operates
the trains and carrier 2 sells the service.

```sh
set -- --card shortline-mini/v1 --operation haulage \
  --freight fixtures/shortline/retimed-freight.json \
  --equipment fixtures/shortline/replay-equipment.json \
  --crew fixtures/shortline/replay-crews.json \
  --power fixtures/shortline/power-pool.json
rch exec -- cargo xtask run-physical-batch "$@" --seeds 42,7 \
  --workers 2 --slice-events 7 --report haulage.json
rch exec -- cargo xtask run-physical "$@" --seed 42 --report single.json
```

Find seed `"42"` in `haulage.json` under `worlds`. Compare its
`physical.input_digest`, `trace`, `checkpoint_digest` and `totals` with
the corresponding fields of `single.json`. The batch also records
`assignments.admission` for both train legs, the engineers and conductors,
and digests of the equipment scenario and individual power plan. Use
the single run for every car, locomotive and crew deadline. Each seed
starts with a separate copy of the operational state. These are parallel
experiments, so assigning the same locomotive in two worlds does not
double-book it in either one.

The [two-seed test](xtask/tests/run_physical_batch.rs) ran 46 events per
world in this example. The 1-worker drained run used slices of 3 events.
The 2-worker scoped CPU run reversed seed order and used slices of 7.
For each seed the physical trace, checkpoint, movement totals and crew
selections matched standalone replay. The two batch aggregates agreed.
This checks reproducibility under scheduling changes. The three runs
share a kernel and cannot establish physical accuracy.

* `--equipment` checks the actual selected route, departure consist and
  speed. The kernel rechecks the equipment at entry, including cars
  picked up before departure. `--crew` checks the named pair against
  the actual roster when the train tries to enter.
* `--power` requires `--freight`. Change only `--operation` to
  `trackage` and the operator becomes carrier 2. The example pool belongs
  to carrier 1, so it cannot supply these trains. The command reports
  the affected seed and failure under `errors`. No successful aggregate
  is available. `owner` is the default and uses carrier 1 for both roles.
  All three modes describe synthetic rights.
* The runner reads each file once before scheduling. Each file may be
  at most 1 MiB. Keep input, report and checkpoint paths distinct. The
  `scenario` object gives the BLAKE3 digest for each supplied role, the
  operation and total input bytes. The per-world `input_root` binds the
  card, seed and these choices. A different path with the same contents
  is fine. Even a whitespace change alters the file identity.

### How much fuel did each locomotive use?

Add [a fuel card](fixtures/shortline/replay-fuel.json) to either physical
command. This example uses the [freight journey's stock model](#consume-replenish-and-value-locomotive-fuel)
on a two-train meet. Use a fresh directory for checkpoint exports.

```sh
run_fuel_meet() {
  command_name="$1"
  shift
  rch exec -- cargo xtask "$command_name" --card shortline-mini/v1 \
    --freight fixtures/shortline/retimed-freight.json \
    --power fixtures/shortline/power-pool.json \
    --fuel fixtures/shortline/replay-fuel.json "$@"
}
run_fuel_meet run-physical --seed 42 --report fuel-42.json
run_fuel_meet run-physical-batch --seeds 42,7 --max-events 1000 \
  --workers 2 --compute scoped-cpu --slice-events 3 --report fuel-worlds.json
```

`--fuel` requires `--power` and `--freight`. Every named locomotive needs
one tank, including spares and isolated units. Yard 1 is the western
origin of train 1 and yard 2 is the eastern origin of train 2. Read the
corresponding anchors in `power`. In this example a receipt at 100 ms
adds 400,000 mL to pad 11. At 500 ms that pad transfers 350,000 mL to
spare locomotive 102. The two pads finish with 400,000 mL between them.
A transfer redistributes existing stock. Counting it as a purchase would
inflate the fleet's fuel supply.

The example uses a **synthetic** rate of 300,001 mL/h at notch 8 on
locomotives 101 and 201. The rate has an odd last digit to expose
rounding errors. Each train uses the notch from its force check. Only
powered units burn fuel, from head entry to head exit on each section.
The model omits idling, yard work, refueling duration, pricing and
emissions. These numbers are a reproducibility example. They provide
no field estimate of fuel efficiency.

| Seed | Summed powered time (ms) | Whole mL debited | Sum of fractional numerators | Tank stock (whole mL) |
| ---: | ---: | ---: | ---: | ---: |
| 7 | 4,071,416 | 339,285 | 2,871,416 | 4,410,715 |
| 42 | 4,071,417 | 339,285 | 3,171,417 | 4,410,715 |

Both runs committed 51 events, including 15 head exits. Each produced
23 fuel rows. The [interval test](xtask/tests/physical_fuel.rs) checked
both seeds against standalone replay. It recomputed the duration of
each traversal in milliseconds by rounding `1000 × distance_mm / speed_mm_per_s`
up to the next integer. Removing the three meter ticks left every
closing tank, fractional remainder and pad balance unchanged.

* Inspect `fuel.events` in the standalone report. A consumption row
  belongs to the pair `(committed_by, locomotive)`. Several locomotives
  can share a meter event. Each tank carries its own `remainder` across
  readings. Total modeled use in mL is `consumed_ml + sum_remainders /
  3600000`. The two seeds differ by just one millisecond of powered
  travel, which the whole mL column alone hides.
* Compare `fuel.summary` with `worlds[].physical.fuel` for the same seed.
  The batch retains this compact summary alongside each safe checkpoint.
  It counts the 901-byte fuel file in the input budget and binds its
  digest in a v3 source identity. Omitting `--fuel` preserves the earlier
  source identities and omits the fuel fields.

To pause after the first meter reading on seed 42, run the following
commands separately. The capped batch exits 4. The second command
reconstructs the prefix and continues from the checkpoint.

```sh
run_fuel_meet run-physical-batch --seeds 42 --max-events 6 --slice-events 2 \
  --checkpoint-dir fuel-cuts --report fuel-cut.json
run_fuel_meet run-physical --seed 42 --resume fuel-cuts/seed-42.checkpoint \
  --report fuel-resumed.json
```

A pause records only committed readings. The kernel checks exact stock
for the full section **before entry**, including fractional burn already
owed. A later delivery cannot rescue a shortage. A failed batch gives
the seed and cause in `errors`. For an event refusal it also identifies
the attempted tick and event key. Any earlier safe cut remains available
under `checkpoints` and the batch has no successful aggregate. Use
`--slice-events 1` to keep the cut immediately before a refused event.
Changing a fuel burn rate, opening stock or locomotive duty requires a
fresh run. [Crew pay rates](#what-does-a-five-minute-hold-cost) are a
separate input and can reprice a restored duty without changing movement.

### Will the car reach the mill?

Open **Through freight** in the [offline viewer](#which-simulator-page-should-i-keep)
or use **`Start.html#freight`**. You have 19 cars, a repair to fit
between trains and a customer waiting for car 7. Find a way to deliver
it. Then try to keep the original promise to *every* customer.

The experiment runs on the fictional **Shortline Mini** railroad.
**DESIGN** covers its operating rules, equipment, timetable and staffing.
The numbers below are reproducible observations of specific synthetic
Rust runs. The dollar rates and their use in a planning decision are
**HYPOTHESIS**. No real train, company, route, operating right or
economic return is implied.

![The 19 car journeys. The two long salmon bars belong to loads still at East yard at 13:40.](docs/shortline-through-freight.png)

#### Follow one load through two missed connections

1. Keep **Central main**, **15 · 07:25**, **8 min**, **Seed 42** and
   **Standard** (P0). The screen opens at the first report for car **7**.
   The totals across the top describe the final day. The clock, yard and
   live counts describe **08:36:19.234**. The mill wants this load at
   09:38. It is still at East yard at 13:40. Click **No work** to compare
   the same service at the same time. Even without the repair, the
   original plan gets only 17 of the 19 cars to their customers on time.
2. Select **With work**. East clears at **08:05:55.234**. E1 closes at
   08:08. Select **Connection time**. The first six cars occupy the
   receiving team for 19 min 3 s. Car 7 needs another 3 min 21 s.
   It becomes ready at **08:28:19.234**. The planner receives the miss
   eight minutes later. E2's four places belong to 1, 8, 18 and 19.
   Choose one of those numbers in **Connection review** to inspect the
   competing booking, then come back to 7.
3. Turn on **Late spaces +5** (P8). Car 7 gets a replacement itinerary
   on E3 and M3. It actually rides E3. At Junction it misses M3, the
   last mill local. Use **All car events** to compare the first booking
   with the trains that carried the car. A replacement booking contributes
   zero arrivals until a train takes the load to its customer.
4. In **Connection time**, choose **Junction → M3** and **Add Junction ×2**.
   E3 clears at the same instant in both runs. Both teams would need
   4 min 11 s to handle this particular car. The difference comes from
   how soon a team can start. Select a numbered job in the left column
   to visit that yard at the beginning of the overlap.
5. Choose **Replay With work · P12**. Under **Train register** select
   **M3**. Its consist includes car 7. The train reaches the mill at
   **11:15:58.997**, almost 98 minutes late. Unloading this car starts
   50 minutes later. Delivering the load, meeting its promise and
   finishing the customer's work are three different outcomes.

![Car 7 at Junction. One team misses M3. Two teams recover 12 minutes 11 seconds and get the car aboard.](docs/shortline-connection-time.png)

| Measurement for car 7 at Junction | P8, one team | P12, two teams |
| --- | ---: | ---: |
| Rear of E3 clears | 10:39:39.930 | 10:39:39.930 |
| Queue | 20 min 55 s | 8 min 44 s |
| Actual readiness | 11:04:45.930 | 10:52:34.930 |
| Time left at the 11:02 cutoff | 2 min 45.930 s short | 9 min 25.070 s left |
| Last observed location | Junction | Mill |

Each strip covers one team's work during the selected wait. In P12 the
second team works on cars 3, 4 and 6. Only **33 seconds** of the last
job overlap car 7's wait. Adding both teams' busy times would count the
same wall clock twice. The [account](tools/public_rail/through_connection.js)
checks each team separately for a gap or overlap. It compares attempts
by **car and outgoing train**, even after a route revision. If one day
never attempted that connection, it shows the traveled route and leaves
the difference uncomputed.

Time left equals cutoff minus readiness. Its change is the shift in
cutoff less the shifts in incoming clearance, queue, handling, remaining
connection minimum and remaining wait for a revised booking. The last
two terms count only time that has not already elapsed. A change of
12 min 11 s can be attributed to queue time in this pair. Other pairs
can have a different incoming train, changed train lengths and changes in
several terms at once.

#### Who gains when the timetable changes?

In **Compare plans**, open **What changes if I switch just one option?**
Use the car numbers to replay the alternative. These are the final results
for the same seed 42 repair at minute 15. Every row covers the same
19 cars. The two miss columns count events, so a car can contribute twice.

| Service choice | On time | Late | No arrival | Misses at receiving yards | Misses at Junction | Extra cost vs standard without work |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| P0 · standard | 8 | 9 | 2 | 11 | 0 | Incomplete |
| P8 · more space on the late locals | 8 | 10 | 1 | 11 | 1 | Incomplete |
| P12 · P8 and a second Junction team | 8 | 11 | 0 | 11 | 0 | $461.41 |
| P3 · two receiving teams per yard, first locals retimed | 8 | 11 | 0 | 0 | 5 | $291.42 |
| P7 · P3 and a second Junction team | 10 | 9 | 0 | 0 | 3 | $212.11 |

P8 recovers car 6 but moves arrivals for 2–5 and 12–14 **later**.
The viewer compares integer milliseconds, so even a change in how long
the rear takes to clear is visible. P3 gets every first connection yet
loses five at Junction. The [train register](tools/public_rail/through_register.js)
shows actual consists next to cutoff reservations and the scheduled and
observed times of all 11 trains.

If the track crew can move, keep the handback limit at **45** and require
all three job lengths in both worlds. **84 of 256** Central main choices
qualify under the default minimum of zero on time. Every qualifying
choice still has to deliver all 19 cars on every included day.

| Ranking at Central main | Start | Plan | Fewest on time | Largest cost increase | Last customer job across the six days |
| --- | ---: | ---: | ---: | ---: | ---: |
| Most on time, then cost | 22 | P5 | 19 | $39.45 | 10:51:00.309 |
| Lowest cost, then on time | 22 | P0 | 16 | $14.79 | 11:25:52.434 |

Choose **Apply top plan**. P5 adds one team at each receiving yard and
one at Junction. In order of 3, 8 and 18 minutes of work its increases
are $31.59, $31.59 and $39.45 on seed 42, and $31.87, $31.87 and
$39.11 on seed 7. Now require 19 on time. Only P5 and P13 at **07:32**
or **07:35** qualify. Compare P5 with P13 at either start. Buying the
five late spaces costs another $25 each day and changes **none of the
228 arrival times** across the two starts, three job lengths, two
worlds and 19 cars.

Moving the handback limit to minute **41** eliminates all four choices.
At **42** both 07:32 choices qualify. The longest job needs one minute
of setup, 18 minutes of work and one minute to clear after a minute 22
start.

The [planner](tools/public_rail/through_plan.js) evaluates the entire
selected set for every grid cell. The selected seed and duration choose
a day to inspect. **Selected job · both worlds** narrows the comparison
to two days per choice. The service objective maximizes the minimum
number on time. The cost objective minimizes the largest increase over
standard service **without** work on the same seed. Break a tie on the
other objective, then earliest worst customer finish, earlier start and
lower plan number. The worst cost and service can come from different
days. Missing arrivals have no final price. A native refusal disqualifies
the entire choice. There are no probabilities or expected annual savings.

#### What is in a service plan?

At 06:55 the planner books ten loads for the mill and nine empties for
the loader. A promise stays with its car through every revision. Cars
1–7 are due at 09:38, cars 8, 18 and 19 at 10:33. Empties 9–14 are due
at 08:58 and 15–17 at 09:53. The clock stops at 13:40. The rear clearing
the destination by the promise time counts as on time. A miss reaches
the planner eight minutes after the later of readiness and close.

The table gives the **standard** cutoff and places for study cars.
Each local requests departure five minutes after close and already
carries one other car (33–41), even if every study car misses it.
East and West both request departure at 07:10.

| Connection | First local | Second local | Third local |
| --- | --- | --- | --- |
| East yard to Junction | E1 · 08:08 · 7 | E2 · 09:03 · 4 | E3 · 10:13 · 4 |
| West yard to Loader | W1 · 08:22 · 6 | W2 · 09:17 · 4 | W3 · 10:27 · 4 |
| Junction to Mill | M1 · 08:57 · 7 | M2 · 09:52 · 4 | M3 · 11:02 · 4 |

Add the numbers of the selected options to get the plan number.

| Option | Change from P0 |
| --- | --- |
| 1 · Both yards ×2 | Add a second team at each receiving yard. |
| 2 · First trains +12 min | Move E1 and W1 cutoff, requested departure and scheduled arrival 12 minutes later. The mill timetable stays fixed. |
| 4 · Junction ×2 | Add a second team at Junction. |
| 8 · Late spaces +5 | Raise E3, W3 and M3 to 6, 5 and 6 places respectively. |

Each team serves one car at a time in arrival order, breaking ties by
train and car number. Handling takes 150–171 seconds at West yard,
180–201 at East yard and 240–262 at Junction, depending on the car.
Transfers also require at least two minutes at the receiving yard
and four at Junction. Two teams handle empties at the loader in six
minutes per car. One team works at the mill for ten minutes per load.
There are 22 train employees and nine locomotives. Engines 101 and 201
turn from East and West onto E1 and W1 after at least ten minutes.

#### What does the extra service cost?

In **Compare plans → Selected day**, compare the four columns for the
same demand with and without the repair and the service changes. Open
**Change the synthetic rates** to reprice the plans in US cents.

| Default assumption | How it enters one day's estimate |
| --- | --- |
| Train crew | Apply the [engineer and conductor terms](fixtures/shortline/replay-crew-pay.json) for employees 101 and 102 to each train's two actual duties. Include the start payment, report to departure, operation through clearance, ten minutes of securement and the remaining handover. |
| Fuel at $1/L | Price the sum of the head movement meters across the nine tanks. Idling and terminal work have no burn term here. |
| Extra teams at $35 apiece and spaces at $5 per leg | Pay for the whole addition even if it sits idle. P5 costs $105 in teams. P8 costs $25 in places. |
| Late loads at $35 and late empties at $9 per car-hour | Sum positive arrival delays against the original promises by class, weight the two sums and round once. An early car earns no offset. |

The [calculation](tools/public_rail/through_plan.js) rounds each employee
activity, the combined fuel bill and the combined lateness charge to
the nearest cent with ties to even. At minute 22 on seed 42 with the
18-minute repair, P5 adds $7.84 in crew pay and $105 in teams. Fuel
is unchanged and the $73.39 lateness charge disappears. That explains
the $39.45 increase from $2,317.51 to $2,356.96. These are hypothetical
comparisons. The runner posts no such bill. Repair costs, base terminal
staffing, revenue and customer damages are outside this estimate.

#### Read the train graph

Choose **Follow a car → Train graph**. On P12, leave car 7 selected and
click **E3 departs**. The highlighted lines are East, E3 and M3. The
dotted portions connect the arrival of one train to departure on the next.
Try **Overlay no work**. The dashed path traces this same car on its
actual trains in the other run. Switch the main replay with **No work**
to inspect those trains at the same clock reading.

![The three trains that carry car 7 to the mill, with dotted traces through the two terminal waits](docs/shortline-train-graph.png)

- **Read across for time.** Each solid path follows a train's head.
  The ribbon behind it reaches back to its rear. Both ends stop at
  the graph boundaries while the consist enters or draws clear. A gold
  horizontal line is a stopped head. Each industrial spur has a row
  near its switch. Vertical spacing illustrates station order. Use
  **Train register → Section movements** for measured distances in the
  model. A sloping line can cross a station's row without visiting it.
- **Find the meet.** On the default seed 42 job, select **Both in loop**.
  At 07:54:53.667 East enters section 3, on the route through 3 and 10.
  West waits on parallel section 7. Choose **West moves on**. Its head
  enters 2 at 07:55:14.606. Section 7 stays occupied for another 13.188 s,
  until **West clears** at 07:55:27.794. The two trains occupy different
  routes between the switches for **34.127 s**. A crossing of lines on
  the graph alone says nothing about an authority conflict. The overlap
  comes from the two time intervals from entry to rear clearance.
- **Find the wait.** Select a train from the list and choose **Fit train**.
  Choose a stop to inspect a two-sided window around it. In **Train
  register**, E1 waits 175.234 s for engine 101 to finish its turn.
  W1 waits 212.822 s for traffic because E1 needs the line first. The
  viewer reconstructs a candidate earlier start and the conflicting
  section or turnout. **See** jumps only to the recorded holder's time.
- **Check the resources.** Select **Time chart**. Switch among **Section
  use**, **Train duties**, **Car journeys** and **Yard teams**. The row
  and event menus work without a precise click. **Start**, **Last ms**
  and **End** distinguish ownership immediately before a release from the
  state at release. Use the 90, 20 or 2 minute span to look more closely.
  **Compare time since booking** on a car row stops at customer arrival
  or, for a car still in the system, at 13:40. The observation limit is
  never used as a substitute arrival. The team chart continues through
  customer work.
- **Inspect the consist.** Select **Train register → M2 → Watch arrival
  in 3D**. Try **Nose**, **Next axle**, **Rear clear**, then select a
  vehicle in the strip. Compare **Fixed post**, **Follow vehicle**,
  **Leading truck** and **Whole train**. Drag to orbit, pinch or scroll
  to zoom. The time slider now covers the final approach and draw-out.
  The ordinary day clock returns when you leave Trackside. A vehicle can
  appear in the view only if it belongs to the observed consist.

![The M2 local draws past the fixed reference at the synthetic mill, with engine 302 leading.](docs/shortline-mill-local.png)

[The graph](tools/public_rail/through_graph.js) follows the actual
section endpoints for each seed. [The shared clock](tools/public_rail/through_timeline.js)
uses integer milliseconds and millimeters. The head covers a section
in the ceiling of length divided by speed in the corresponding units.
Within that interval, distance advances by the floor of speed times
elapsed time. The rear follows at the accumulated train length.
Drawing out continues beyond the last head exit. The
[fixed post](tools/public_rail/through_profile.js) counts axles from the
[vehicle card](fixtures/shortline/replay-equipment.json) as they pass that
limit. The crossing times are derived from the replay. They are not native
detector reports. [Trackside](tools/public_rail/through_scene.js) uses
straight track, illustrative buildings, equipment shells and landscape.
There is no measured alignment, weather, slack action or independent
suspension solution in this view.

#### Does a car ready exactly at cutoff make the train?

Open **Cutoff lab**. This is a separate experiment without a repair.
Only car 1's first job duration changes within a seed. At **08:08:00.000**
the yard closes E1 in round 0. Completion at the same millisecond sends
readiness in round 1. The nominal same-tick rule cannot put that later
event in an earlier round. A late departure never reopens the cutoff.

| Finish relative to E1 close | E1 carries car 1 | Miss reaches planner | Mill arrival on seed 42 | Mill arrival on seed 7 |
| --- | --- | --- | --- | --- |
| 1 ms before | Yes | No miss | 09:10:52.434 | 09:10:39.457 |
| At close | No | 08:16:00.000 | 10:05:56.372 | 10:05:43.395 |
| 1 ms after | No | 08:16:00.001 | 10:05:56.372 | 10:05:43.395 |

In both worlds the difference between finishing one millisecond early
and exactly at close is **55 min 3.938 s** at the customer. Step through
**E1 departs**, **Before report**, **Report horizon** and **End of day**.
The planner still holds the original booking when the train leaves at
08:13. Each column uses its own report horizon. The failed attempts get
E2 and M2 when the miss arrives. The last column of time observations
is the first one here that can show arrival at the mill.

The [cutoff runner](tools/public_rail/through_close.cjs) stops the native
engine at seven horizons for each of six scenarios. It writes a checkpoint
one millisecond before each report horizon and resumes it to the end.
Each of the six resumed reports has to equal the corresponding uninterrupted
report byte for byte. The first car that caught E1 has no miss, so its
checkpoint uses the equivalent observation time. A second capture repeats
all 42 observations and six resumes. The native checkpoint digest uses
BLAKE3. File comparisons in **Evidence** use SHA-256.

#### How the two operating days fit together

[Work windows](#when-can-the-track-crew-get-in) screens many possible
starts with editable assumptions about later service. Its transfer
calculation lets several cars be handled at once. **Follow through
freight** takes the actual grant minute, site, job, seed and selected
car into a narrower set of fully executed days. Prices and editable
service assumptions from the quick screen stay there. The button
explains when the requested combination has no through run.

1. [Scenario generation](tools/public_rail/through_scenarios.js) sets the
   same [initial manifest and switch](fixtures/shortline/retimed-freight.json),
   seed, topology and work program as the corresponding incoming sheet.
   Two cars, 18 and 19, join East at **07:09:59.999**. The through clock
   uses [Monday, 30 November 2026](xtask/src/plan_trip.rs) as day zero
   in UTC. Add 25,800,000 ms (07:10) to an incoming sheet time.
   **Incoming train sheet** opens the matched movement at rear clearance
   for the selected car, including the correct no-work run.
2. [The freight command](xtask/src/run_freight.rs) joins the dated plan
   to [physical execution](xtask/src/run_freight/physical.rs) and
   [onward dispatch](xtask/src/run_freight/onward.rs). It uses owner
   operation by carrier 1. The incoming [physical command](xtask/src/run_physical.rs)
   uses a separate haulage arrangement. The two executions have their
   own clock origins, event keys, rights and commitments. An event
   number in one journal cannot identify an event in the other.
3. [Extraction](tools/public_rail/through_evidence.cjs) matches the
   incoming locomotive, consist order, route, section head crossings,
   rear clearance and duty release to the paired sheet. It joins native
   jobs, reservations, departures, custody and actual customer arrivals.
   [Packing](tools/public_rail/through_pack.cjs) retains distinct inputs
   and report digests even where several runs share an identical display
   projection. Each site can be opened independently. Its local copy of
   the 32 no-work controls counts only once in the overall totals.
4. [The reader](tools/public_rail/through_book.js) checks booking and
   movement order, terminal staffing, meters, connections and customer
   status before handing a site to the browser. The [time charts](tools/public_rail/through_chart.js)
   use half-open intervals. The [desk](tools/public_rail/through_panel.js)
   only changes selection after a valid load. The browser can compare
   and reprice these runs offline. It cannot execute a new unsupported
   dispatch, expose a live carrier feed or grant authority.

#### Save a plan and check the native report

Select **With work** and **Save plan**. In **Through freight → Open plan**,
choose the original JSON download (up to 64 KiB). This restores the
decision and car. The viewer reconstructs the selected day and ranking,
including eligibility and the winning alternative, then compares the
entire result and site digest before switching. A different edition,
changed record or unsupported choice leaves the old selection intact.
The saved plan omits camera position and playback time.

On either prepared drive, `franken_railroads/evidence-0106/through/`
contains eleven files. Try these four plans in either edition.

| Open plan | What to inspect |
| --- | --- |
| `central-plan.json` | Start 15, P0, car 7. In **Evidence** check `central-report.json`. Switch to **No work** and check `no-work-report.json`. |
| `missed-mill.json` | Same repair, P8. Car 7 reaches Junction and misses M3. |
| `winner.json` | Start 22, P5. In **Compare plans** use **Replay limiting day** and change the ranking objective. |
| `refusal-plan.json` | Entire line, seed 7, start 45, 18 minutes, P15. Use **Check refusal stderr** on `refusal.stderr`. |

**Evidence → Save native scenario** exports the exact runner input for
the selected day, including a control or a refused attempt. The files
`central-input.json`, `no-work-input.json` and `refusal-input.json` are
examples. **Check native report** compares the SHA-256 of uncompressed
stdout, including its final newline (up to 8 MiB). Reformatting JSON
changes those bytes. The check is local and verifies a match to this
edition's capture. It cannot authenticate who ran the command. For
`equal.json`, use **Cutoff lab** with seed 42, **At close** and
**End of day** to get the separate command and hashes.

Run this from the repository root with the captured native executable.
Its SHA-256 is `42ba2022d2731526f2cfb3409324628c07cb1f29bf234bb8f96e78a532c4ef4d`.
The two comparisons below include all the original observer fields.

```sh
set -eo pipefail
export FRR_XTASK="$PWD/target/debug/xtask"
export FRR_EVIDENCE="$BUILD_SSD/franken_railroads"
export FRR_THROUGH_EXAMPLES="$FRR_EVIDENCE/evidence-0106/through"
shasum -a 256 "$FRR_XTASK"
for day in central no-work; do
  "$FRR_XTASK" run-freight --scenario "$FRR_THROUGH_EXAMPLES/$day-input.json" \
    --until-ms 49200000 | cmp - "$FRR_THROUGH_EXAMPLES/$day-report.json"
done
```

#### How much of the grid ran?

There are **7,712 attempts**. Five sites × 16 start minutes (0 to 60
in steps of five, plus 21, 22 and 26) × three work lengths × two seeds
× 16 plans gives 7,680 protected days. Add 32 controls. In **7,620**
completed runs, 141,712 of 144,780 car journeys reached their destination.
Of those arrivals, 85,058 met the original promise and 56,654 were late.
The remaining 3,068 cars were overdue at 13:40. Across 361,008 handling jobs
and 256,026 connection attempts, 39,798 misses led to 36,730 replacement
bookings. One car may need several replacements.

The remaining **92** attempts all involved Entire line at minute 45
or 50. [Onward continuation](xtask/src/run_freight/onward/continuation.rs)
refused to change an earlier boarding outcome. The runner returned
exit 2 with the specific diagnostic and no report. There is no car
outcome or price for those attempts. They cannot establish that a
particular journey was impossible. In **Compare plans** a striped cell
is excluded. **R** identifies a refusal. Use the arrow keys to move and
Enter to select a cell, then inspect its individual days.

The **544** same-binary repeats cover all controls, Central main at
15 and 22, every other site at 25 with 18 minutes of work, and the
full Entire line groups at 45 and 50, including the successful cases.
The cutoff experiments are counted separately. Matching reruns check
reproducibility. They do not validate these rules against a real railroad.

#### Verify the retained runs or capture new ones

Both drives hold the same 357,006,101-byte archive. To check all 16,820
files against the [bundled data](fixtures/shortline/through-freight.json),
continue in the same shell with Node (tested with 26.8.1) and `b3sum`.
Use an empty directory on the build SSD. The test reads the full
native reports, reconstructs the incoming sheets, reconciles the
journeys and requires the packed bytes to match the committed file.

```sh
archive="$FRR_EVIDENCE/evidence-0106/through-freight.tar.gz"
sha=28266f754d7be291333bef037914d5d3c01c5d83ae93f929188bd0e39a7c0852
printf '%s  %s\n' "$sha" "$archive" | shasum -a 256 -c -
root="$(mktemp -d "$BUILD_SSD/scratch/through.XXXXXXXX")"
tar -xzf "$archive" -C "$root"
export FRR_THROUGH_RUNS="$root/days" FRR_THROUGH_SAMPLE="$root/repeat"
export FRR_THROUGH_CLOSE="$root/close-a" FRR_THROUGH_REPEAT_CLOSE="$root/close-b"
node tools/public_rail/test_through_freight.cjs --native
for check in plan connection timeline graph chart; do
  node "tools/public_rail/test_through_$check.cjs"
done
export FRR_TWIN="$FRR_EVIDENCE/current" FRR_LAUNCH="$FRR_EVIDENCE/Start.html"
node tools/public_rail/test_through_browser.cjs --native
node tools/public_rail/test_through_scene.cjs
```

The last two commands use the [offline Chromium setup](#drive-a-freight-train-across-the-mojave-corridor).
For National, set `FRR_TWIN="$FRR_LEGACY_ROOT/current"` and
`FRR_LAUNCH="$(dirname "$data")/Start.html"`. The [browser check](tools/public_rail/test_through_browser.cjs)
compares the downloads with the actual captures and tests narrow layouts,
touch, keyboard, interrupted changes and corrupt files. The [trackside
check](tools/public_rail/test_through_scene.cjs) exercises all 11 trains
in WebGPU and WebGL.

To **rerun** the native sample instead of rereading it, use fresh
output names. This compares new executions with the retained full grid
and first cutoff capture. It requires the pinned executable above.

```sh
fresh="$(mktemp -d "$BUILD_SSD/scratch/through-repeat.XXXXXXXX")"
node tools/public_rail/through_freight.cjs --xtask "$FRR_XTASK" --out "$fresh/repeat" --sample
node tools/public_rail/through_close.cjs --xtask "$FRR_XTASK" --out "$fresh/close-b"
FRR_THROUGH_SAMPLE="$fresh/repeat" FRR_THROUGH_REPEAT_CLOSE="$fresh/close-b" \
  node tools/public_rail/test_through_freight.cjs --native
```

For a completely new sweep, add the following commands after the sample.
The [runner](tools/public_rail/through_freight.cjs) preserves each
input, gzipped stdout or exact refusal bytes and exit code. The
[packer](tools/public_rail/through_pack.cjs) rejects missing and
duplicate cases, linked copies of outputs and differing repeats.
Distinct files alone cannot establish how they were produced.

```sh
node tools/public_rail/through_freight.cjs --xtask "$FRR_XTASK" --out "$fresh/days"
node tools/public_rail/through_close.cjs --xtask "$FRR_XTASK" --out "$fresh/close-a"
node tools/public_rail/through_pack.cjs --runs "$fresh/days" --repeat "$fresh/repeat" \
  --close "$fresh/close-a" --repeat-close "$fresh/close-b" --out "$fresh/through-freight.json"
cmp "$fresh/through-freight.json" fixtures/shortline/through-freight.json
```

### When can the track crew get in?

Open **Work windows** or use **`Start.html#work`**. Two trains have
already called their crews. One carries ten loaded cars east, the other
returns nine empties west. You need the track long enough to set up,
do a repair and clear the site. Taking the track too early can delay
both trains. Taking it too late can miss the handback deadline.

The viewer uses recorded [Rust movement](xtask/src/run_physical.rs)
for **Shortline Mini**. All operating times, crew terms, fuel cards and
prices here are synthetic. The service after each train's arrival is a
separate, editable **HYPOTHESIS**. None of the track numbers identifies
a real-world location. This experiment cannot authorize work or dispatch
trains.

![Shortline work windows with minute 15 selected, minute 25 recommended and both train paths shown](docs/shortline-work-windows.png)

The three prices answer different questions. **$110.49** is the extra
cost of this eight-minute job on seed 42. **$147.08** is the worst
cost of starting at minute 15 across six cases. **$14.24** is the
worst cost at the best five-minute start, minute 25.

#### Try the same repair three ways

1. Leave **Central main**, **8 min**, **Seed 42** and **Hand back by 45**
   in place. The selected start is minute **15**. The chart shows the two
   trains with work in solid colors and their no-work paths dashed. The
   lavender strip spans the protection. Hatching marks hands-on work.
   The vertical axis follows junction order, so slopes show progress
   along this route but cannot give speed in mph.
2. Expand **Trace the delay**. East waits at origin for **929,099 ms**
   because of work on section 11. Then West waits **833,635 ms** because
   East needs section 2. Use **Inspect release** to find the event that
   removes a conflict. The chart cursor and event slider follow it.
3. Choose **Handback** and **Open train sheet**. The selected event is
   commit 27 at `00:25:00.000`. Step by event to separate equal timestamps.
   Use **No work** to inspect the matched run. **Dispatch** shows how
   far each train has traveled, **Shift clock** follows both crews and
   **Final pay** shows the released duties. The planner compares complete
   runs. The sheet shows only the events committed through its cursor.
4. Return to **Work windows**. Under **Which cars catch the connection?**
   choose empty car **9**, then **Inspect car 9 in 3D**. The viewer opens
   the westbound consist at its actual rear clearance. Car 9 departs
   two hours later. Repeat with loaded car **19**. That car still makes
   its original connection. The [terminal timeline](#where-did-the-two-hours-go)
   explains the difference. The [vehicle view](#inspect-the-consist-at-a-commit)
   uses a straight measuring track and synthetic dimensions.
5. Choose **Try minute 25**. With eight minutes of work on seed 42 the
   repair now fits between trains and adds **$0.00**. The green banner
   still shows **$14.24**. It prices the worst of six cases. Expand
   **Compare 6 cases** or press **Show limiting case** to inspect the
   18-minute job on seed 42.
6. Choose **Every minute** and **Try minute 22**. Open **Show limiting
   case** if needed. West now waits **294,503 ms**, leaving **189,375 ms**
   before its first connection closes. Crew pay rises by $7.86 and the
   idle estimate adds $0.98. No extra car misses a departure. Moving the
   start just one minute earlier, to 21, raises the worst cost to
   **$168.68** and delays 14 cars.

#### How much late access can this plan absorb?

**Access up to** sets the uncertainty for every proposed start.
**Replay with** selects a single realization to inspect. A proposal at
22 with up to four minutes of delay tests actual grants at 22, 23, 24,
25 and 26. Changing the displayed seed, duration or delay inside this
set does not let the optimizer pick a more convenient world.

| Permitted starts | Access up to | Hand back by | Proposals that qualify | Best plan | Worst added cost | Most cars later |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Every five minutes | On time | 45 | 6 of 13 | 25 | $14.24 | 0 |
| Every minute | On time | 45 | 26 of 61 | 22 | $8.84 | 0 |
| Every minute | 3 min late | 45 | 23 of 61 | 22 | $14.24 | 0 |
| Every minute | 4 min late | 45 | 22 of 61 | 0 | $107.48 | 14 |
| Every minute | 4 min late | 46 | 23 of 61 | 22 | $25.64 | 6 |
| Every minute | 4 min late | 70 | 47 of 61 | 46 | $0.00 | 0 |

These are **Central main** results with both seeds, all three normal
durations and default service terms. At four minutes late, two of the
30 cases for minute 22 hand back at 46. A deadline of 45 therefore
excludes that proposal. Expand **Compare deadlines** and choose **Test
deadline 46** to examine the trade. Worst added cost falls by **$81.84**.
In the limiting case, West misses its cutoff by **50,625 ms** and six
empties move to the next departure. If the railroad can wait until
minute 70, a plan at 46 can finish after both trains pass without
delaying either one.

- The search fixes the **site** and compares only plans that perform
  the repair. **Test each start against** selects either the displayed
  duration on both seeds or all of 3, 8 and 18 minutes on both. The
  no-work run supplies the cost baseline. It cannot win the job.
- The fine search covers all **61 whole-minute proposals**, 0 through 60,
  with every integer access delay from zero through the chosen limit,
  up to 10 minutes. Even minute 60 can use a native run starting at 70.
  Checking just the endpoints would miss the peak at actual minute 21
  for a start at 12 with up to ten minutes of delay. This is a finite
  search. It makes no claim about an optimum between samples.
- Each scenario has its own program known before the trains leave.
  A late grant selects a different Rust run. It does not model a call
  changing the plan of an already moving train. Switching back to
  five-minute proposals rounds the selected plan to the nearest such
  start and removes access uncertainty.
- A start qualifies only if **all** included cases complete, have enough
  modeled fuel for the extra idle estimate and return the track by the
  deadline, equality included. The ranking minimizes the largest
  incremental cost, then the largest number of cars leaving later,
  then the proposed minute. The worst dollar and car counts can come
  from different cases. No probabilities or average reliability are
  inferred from two seeds.
- The deadline comparison finds the latest actual release needed by
  each proposal and shows the first deadline at which each winning
  start becomes preferable. It cannot cure a crew refusal or estimated
  fuel shortage. Select a deadline to load its most expensive case.
  Stripes mark proposals outside the current constraints.

#### Why can one millisecond hold an entire train?

The [work program](xtask/src/run_physical/work.rs) protects the selected
sections and their end turnouts. Each job takes one minute to set up
and one minute to clear. The requested window is always ten minutes.
For the eight-minute example starting at 15, protection begins at 15,
hands-on work spans 16 through 24, and the release occurs at 25.
The 18-minute job records an overrun at minute 25 and releases at 35.
An overrun and a late handback against the selected deadline answer
different questions.

The [kernel calendar](crates/frr-kernel/src/movement/possession.rs)
checks the complete route in original first-entry order, breaking ties
by train key. In this meet East goes first. Conflicts shift a train's
whole path at origin. Travel times and intermediate dwells stay fixed.
Each section is occupied from head entry until rear clearance. Each
connecting turnout is held from entry to the next section until the
rear clears the previous section. A release at the instant of the next
entry permits that entry.

[Trace the delay](tools/public_rail/work_conflicts.js) reconstructs the
calculation independently. At trial delay `d`, occupation `[a+d,b+d)`
conflicts with reservation `[s,e)` when `a+d < e` and `s < b+d`. Every
integer delay from `d` through `e-a-1` would still conflict. The trace
jumps to `e-a`, tests again and compares the final time of every section
and turnout against the native sheet. A reservation by the earlier train
can block the other even when the work itself is elsewhere.

For **Central main**, seed 42 and eight minutes of work, the first long
enough gap after a train uses the site begins at **00:21:27.997**.
Under **What difference can one millisecond make?**, open the two
additional native runs. The earlier proposal at **00:21:27.996** holds
East for 1,317,095 ms and West for 1,221,631 ms. Estimated added cost is
**$133.76**. At the exact boundary both original paths fit and added cost
is zero. In the latter sheet, step back once from the grant to see the
rear clear at the same time. Proposal, release and grant use different
event phases. The sharp jump comes from whole-route admission at origin.
It says nothing about real crew reaction time or safe working margins.

Site names follow the two generated routes. Section numbers move with
the seed. **Entire line** includes sections outside the two paths.

| Site | Seed 42 | Seed 7 | Native crew refusals among 26 long jobs |
| --- | ---: | ---: | ---: |
| West approach | 5 | 8 | 8 |
| Central main | 11 | 3 | 12 |
| Passing track | 3 | 6 | 2 |
| East approach | 4 | 2 | 4 |
| Entire line | All | All | 22 |

West never traverses the passing section itself. Its passage over an
adjacent turnout still matters in all six passing-track clearance pairs.
The **400 min** stress job uses only the five-minute grid. On the entire
line at minute 0, native crew selection refuses the assignment. Both
required roles encounter the synthetic eight-hour tour limit at tick
27,900,001 ms after reporting at −900,000 ms. No protected train sheet,
departure, fuel consumption or price exists for that attempt. The planner
keeps it visible and excludes the proposal. A higher handback deadline
cannot supply a crew.

#### What enters the price?

The [work window calculation](tools/public_rail/work_book.js) compares
the same manifest and seed with and without work. Both trains carry the
same cars in each comparison. An estimate values only the difference
between their onward departure times. All dollar amounts are synthetic
USD.

| Minute 15, 8-minute job, Central main, seed 42 | Without work | With work | Added |
| --- | ---: | ---: | ---: |
| Rust pay for four released employees | $303.97 | $350.98 | $47.01 |
| Rust fuel consumed in motion | 339,285 mL | 339,285 mL | 0 mL |
| Extra waiting fuel at the assumed rate | 0 mL | 5,876 mL | $5.88 |
| Cars on first departures | 14 | 0 | 14 leave later |
| Estimated time cost of missed connections | Reference | 16 loaded and 12 empty car-hours | $57.60 |
| **Total incremental estimate** | | | **$110.49** |

**Native observations.** Crew pay comes from the priced journals at
release. Both employees on a train accumulate the extra origin wait.
The [movement meter](#how-much-fuel-did-each-locomotive-use) follows
the train head in motion. Moving the same journey later does not add
distance or metered fuel. The kernel also checks actual deliveries,
refuels, tank balances, pad balances and fractional fuel carry.

**Editable service assumptions.** Readiness is the committed **rear**
clearance at destination plus 12 minutes of terminal work plus the
shared queue in milliseconds. Cutoffs are at minute 58 for East and
72 for West. A car ready exactly at cutoff qualifies. The departure is
five minutes later and service repeats every 120 minutes. Cutoff clocks
stay fixed when the work program changes.

The first departures have eight and six spare slots respectively. Cars
tied at readiness board in ascending car number. Later departures each
have room for the entire arriving consist. The first usable cycle for
a late arrival is the ceiling of positive lateness divided by the
interval. A car displaced by capacity on cycle zero goes to cycle one.
Cars 18, 19, 15, 16 and 17 already spill in the default control. A
connection can be poor even when the incremental cost is zero. Check
the first-departure counts in both runs after editing the service.

- Value the sum of additional loaded car-milliseconds at 300 cents
  per car-hour and empties at 80. Divide the combined weighted sum by
  3,600,000 and round once to the nearest cent.
- For each train's single powered locomotive, multiply the extra entry
  delay by 12,000 mL per hour and divide by 3,600,000. Round each to
  whole mL, add the volumes, then price at 100 cents per liter. Round
  to whole cents. All these nonnegative estimates round half upward.
  Compare each extra volume with that unit's remaining fuel. The
  estimate leaves the recorded tank and native charges unchanged.
- With the 18-minute job at minute 25 on seed 42, West has **9,375 ms**
  of spare time. Choose **At cutoff**, then **1 ms late**. Added cost
  changes from **$14.24** to **$23.84**. Six empties each lose two
  hours. The queue applies to both terminals and the control. **Clear
  queue** removes just that delay. **Restore assumptions** also
  restores the handback deadline.

The price excludes track crew wages, equipment rental, starts, yard
moves, downstream running costs and settlement. These connections
are a timetable calculation independent of the [commercial freight
journey](#execute-recovered-cars-on-onward-trains). It does not run
onward trains through the kernel or estimate actual revenue loss.

#### Where did the two hours go?

With the default repair at minute 15, select car **9** and expand
**Car 9 through the terminal**. Both bars share the same clock. The
top row follows the control, the bottom row the repair. The gap before
a bar starts is time the train has yet to arrive. A car can leave
later because it got there later, waited longer after arriving, or both.

| Empty car 9 | No work | With work | Change |
| --- | ---: | ---: | ---: |
| Rear clears | 00:51:56.122 | 01:05:49.757 | +13 min 53.635 s |
| Ready after handling | 01:03:56.122 | 01:17:49.757 | +13 min 53.635 s |
| In terminal | 25 min 3.878 s | 131 min 10.243 s | +106 min 6.365 s |
| Departs | 01:17:00.000 | 03:17:00.000 | **+120 min** |

Now select loaded car **19**. The first eastbound departure already
lacked room for it. Arriving **15 min 29.099 s** later cuts the time
it spends at the terminal by exactly that much. It still takes the
second departure. The two examples illustrate why adding train delay
to the missed connection penalty would count some time twice.

Try **Use all spare time** on car 19. The shared queue becomes
**6,604,766 ms**. East reaches the second cutoff exactly. Both trains
now miss the first departures even in the control, so only pay and
estimated idle fuel differ, **$52.89** in all. **Go 1 ms beyond** sends
all ten loads on the third departure with work. The control loads
still take the second. The extra twenty loaded car-hours cost **$60**
and bring the estimate to **$112.89**. **Clear queue** restores the
original comparison. The buttons test the selected car's booked
departure and change the queue for both terminals in every case.

#### Save, reopen and reproduce the work experiment

**Save plan** downloads a compact `frr.work-plan/v1` JSON recipe for
the selected site, edition, proposal, access delay, rates and ranking
scope. **Open plan** checks the native source hashes and recomputes the
comparison before changing the open plan. Use the original download,
at most 64 KiB. Unsupported editions, changed native data, mismatched
results and incomplete files leave the previous selection in place.
This checks consistency and cannot identify the author. **Open train
sheet** followed by **Save sheet** gives the native event record instead.
Open a saved sheet with **Train sheet → Open JSON** and a Mojave
experiment with **Open trial** below the 3D scene. Opening either
type as a plan cannot replace the active comparison. Local sheets
remain independent of the bundled 3D car bindings and guided stops.

The [generator](tools/public_rail/work_windows.cjs) invokes a native
`xtask run-physical` executable and retains each program, report,
sheet or refusal in a fresh output directory. It uses the
[freight](fixtures/shortline/retimed-freight.json),
[equipment](fixtures/shortline/replay-equipment.json),
[power](fixtures/shortline/power-pool.json),
[fuel](fixtures/shortline/replay-fuel.json),
[roster](fixtures/shortline/replay-crews.json) and
[pay](fixtures/shortline/replay-crew-pay.json) cards. It enables
`execute_duties` on a copy of the roster. The packaging check verifies
the six input files and all three compressed collections. The viewer
decodes one site at a time. It loads the extra minute runs on demand.

| Collection | Protected attempts | Completed | Refused | Files per native generation |
| --- | ---: | ---: | ---: | ---: |
| [Five-minute grid](fixtures/shortline/work-windows.json), 13 starts × 4 jobs × 5 sites × 2 seeds | 520 | 472 | 48 | 1,518 |
| [Additional grants](fixtures/shortline/work-starts.json), 58 starts × 3 jobs × 5 sites × 2 seeds | 1,740 | 1,740 | 0 | 5,226 |
| [Clearance pairs](fixtures/shortline/work-boundaries.json), 2 instants × 3 jobs × 5 sites × 2 seeds | 60 | 60 | 0 | 186 |
| **Total** | **2,320** | **2,272** | **48** | **6,930** |

The two distinct no-work controls are additional and shared across
the collections. The fine search reuses the 13 ordinary start times
and adds the remaining 58 through minute 70. The 60 boundary probes
do not participate in the ranking. All 6,930 files matched byte for
byte across two runs of each generator with the same executable. Its
SHA-256 was `42ba2022d2731526f2cfb3409324628c07cb1f29bf234bb8f96e78a532c4ef4d`.
This identifies the existing executable used here. It does not establish
a fresh build from a particular Git revision.

From the repository root, use Node with `Array.toSorted`, `jq`, the
existing duty-capable executable, and the [browser test environment](#drive-a-freight-train-across-the-mojave-corridor).
The two `--native` checks require the actual paired generations and
the same executable. Without that flag the numerical checks use the
bundled data only. A fresh executable can have a different identity
even if its movements agree. Investigate the difference before changing
any source digest.

```sh
export FRR_XTASK="$PWD/target/debug/xtask"
study=$(mktemp -d "$BUILD_SSD/scratch/shortline-work.XXXXXXXX")
export FRR_WORK_SWEEP="$study/grid-a" FRR_WORK_REPEAT="$study/grid-b"
export FRR_WORK_MINUTES="$study/minutes-a" FRR_WORK_MINUTES_REPEAT="$study/minutes-b"
export FRR_WORK_EDGES="$study/edges-a" FRR_WORK_EDGES_REPEAT="$study/edges-b"
for pass in a b; do
  node tools/public_rail/work_windows.cjs --xtask "$FRR_XTASK" --out "$study/grid-$pass"
  node tools/public_rail/work_windows.cjs --xtask "$FRR_XTASK" --out "$study/minutes-$pass" --minutes
  node tools/public_rail/work_windows.cjs --xtask "$FRR_XTASK" --out "$study/edges-$pass" --boundaries
done
node tools/public_rail/test_work_windows.cjs --native
node tools/public_rail/test_work_timing.cjs --native
export FRR_TWIN="$BUILD_SSD/franken_railroads/current"
export FRR_LAUNCH="$BUILD_SSD/franken_railroads/Start.html"
node tools/public_rail/test_work_browser.cjs
```

The [movement and service tests](tools/public_rail/test_work_windows.cjs)
check every key used for car arrival, crew intervals and charges, work
stages and fuel. They reject mixed seeds, missing cells, false delays,
changed pay or stock, early arrival and unknown failures. The independent
boarding calculation checks 168,112 car departures across four policies
and 2,212 completed grid and minute runs. A refused job has no price.
The [timing tests](tools/public_rail/test_work_timing.cjs) compare
13,420 planned starts across 220 combinations of site, duration set
and access limit. They check the winning start at every deadline from
0 through 90. The [offline browser test](tools/public_rail/test_work_browser.cjs)
uses touch and keyboard controls, checks prices and failure recovery,
matches downloaded sheets to the selected native cases, and opens both
a loaded and an empty car at their own rear-clearance events.

#### Inspect the original records on the prepared SSD

Under `franken_railroads/evidence-0105/work/`, the eight JSON downloads
are byte-identical across the two installed viewers. Use them to
reproduce an example without building anything. To test these exact
files, set `FRR_WORK_EXAMPLES="$BUILD_SSD/franken_railroads/evidence-0105/work"`
in the environment for `test_work_browser.cjs`. BDX-0106 identifies
the three plans as **Historical BDX-0105**. It verifies the original
inputs and results and changes only the edition on a new save. The
five train sheets round-trip with every field intact. Without the sample
directory, set `FRR_SHOTS` to a new empty directory to save fresh
files and exercise the same checks.

| Open with | Files | What to look for |
| --- | --- | --- |
| **Work windows → Open plan** | `plan.json` | Central main, seed 42, start 15, eight minutes of work. Inspect cars 9 and 19. |
| **Work windows → Open plan** | `minute-plan.json` | The limiting case at deadline 46. Planned at 22, granted at 26, 18 minutes of work. |
| **Work windows → Open plan** | `crew-hold.json` | Seed 7, entire line, 400 minutes. Crew refusal, with no protected sheet or price. |
| **Train sheet → Open JSON** | `minute-run.json` | The released duties and actual handback for the minute plan. |
| **Train sheet → Open JSON** | `early.json` and `exact.json` | Central main on seed 42. Compare the two grants one millisecond apart. |
| **Train sheet → Open JSON** | `window-control.json` and `window-run.json` | Passing track on seed 7, minute 25, 18 minutes of work. |

The parent directory holds `grid.tar.gz`, `minutes.tar.gz` and
`edges.tar.gz`. Each contains the original files from one native
generation, including the controls and refusal diagnostics. All 6,930
members matched the second generation byte for byte on readback.
For example, read the two reports for the default comparison directly
from the compressed file. The columns give run name, crew pay in cents,
fuel in mL and committed arrival times in ms by car number.

```sh
python3 -B - <<'PY'
import json, os, tarfile
from pathlib import Path

records = Path(os.environ["BUILD_SSD"]) / "franken_railroads/evidence-0105"
with tarfile.open(records / "grid.tar.gz", "r:gz") as archive:
    for run in ("42-control", "42-central-15-8"):
        report = json.load(archive.extractfile(f"grid/{run}.report.json"))
        pay = report["crew"]["actual"]["summary"]["pay"]["complete_cost_cents"]
        fuel = report["fuel"]["summary"]["consumed_ml"]
        tails = {row["car"]: row["tick_ms"] for row in report["car_arrivals"]
                 if row["car"] in ("9", "19")}
        print(run, pay, fuel, tails)
PY
```

Both reports give **339,285 mL**. Pay rises from **30,397** to
**35,098 cents**. Subtract the arrival times for cars 9 and 19 to
recover the two train delays independently of the planner.

### Follow a meet from the dispatch desk

Choose **Train sheet** or open `Start.html#sheet`. The sheet starts at
the westbound head exit on section 7. The two examples use native
Shortline Mini exports for seed 42. **Crew time & pay** includes the
employee reports, activity changes and releases. **Track only** keeps
the original experiment with its crew eligibility check. These are two
inputs to the same viewer. The 3D Mojave train pauses behind the sheet
and keeps its own clock.

For a guided sequence of stops, expand **Guided replay**. Choose
**Start** to begin at the crew reports or pick a stop from the list.
**Next** follows the event order. Each stop selects its own view,
vehicle or section. Step away to explore, then choose **Revisit**.
**Every axle is past** pauses between two commits. **The cost of
waiting** opens the component comparison at the last release. The
tour uses the selected native example. It disappears for local files,
[work window comparisons](#when-can-the-track-crew-get-in) and custom
references so the example's explanation cannot carry over to a different
run. **Crew time & pay** returns to the original seed-42 example.

1. Press **Play** in **Dispatch**. At 120×, one second on the screen
   represents two minutes in the run. Reduce to 15× to watch a turnout
   passage or use 900× for the full shift. The clock slider visits the
   last committed event at or before the requested time. The upper
   event slider, arrow buttons and event menu can also stop between
   events with identical times. Home and End go to the first and last
   positions when the event slider has focus.
2. Follow the mint train from the left and the gold train from the
   right. They use different branches at the meet. Tap a section
   number or use the section selector. The row below gives the elapsed
   time occupied by a head, held by a rear alone, or held by work.
   It includes the elapsed part of a current hold. **Work & meter**
   selects recorded events touching that section. The list includes
   sections outside both routes.
3. Choose **Compare at same time**. The dotted circles locate the
   other run's heads. In the work example the westbound train is still
   waiting at the boundary when the no-work train has already entered
   section 2. This comparison includes all keys of the other run
   through the displayed time. The active event cursor can stop one
   phase earlier. The **With work** and **No work** buttons instead
   follow the same movement or crew transition between the two runs.
4. Switch to **Time chart** to see both trains over the full recorded
   interval. Switching the display pauses motion. Choose **Final pay**
   to inspect the last release and compare the ledgers. Closing the
   sheet stops replay.

#### Read the track diagram

The [projection](tools/public_rail/sheet_line.js) joins the recorded
endpoint IDs, reversing the westbound route for display. The diagram
compresses long sections. It shows the nine sections used by the two
trains. Three additional sections still count toward work protection.
If the two routes cannot be drawn on a common axis, the section list
and chart remain available.

A thick line shows a train's estimated footprint, the triangle its
head and the white bar its rear after that end has entered the route.
Between events, the estimate advances by
`floor(speed_mm_per_s × elapsed_ms / 1000)` millimetres, bounded by
the section length. At head exit the marker waits at the boundary
until the next entry. After the final head exit it draws the remaining
length beyond the modeled route. The kernel alone supplies the clear
events. A diamond marks the occupied turnout between outgoing head
entry and incoming rear clearance. Hatching marks a rear hold or work.
The source is a fixed timetable with constant traversal speeds and
off-network terminal staging. It supplies no train acceleration,
braking curve, signal aspect or permission to move.

#### Separate a wait from the rear hold

Expand the westbound wait after the rear clears **7** in **With work**.
The next section is **2**. The viewer intersects the wait with
recorded occupancy and work protection on that section, counting each
millisecond once.

| Time from scenario origin | Section 2 | Duration |
|---|---|---:|
| 00:12:24.258 – 00:26:07.058 | Free | 13 min 42.800 s |
| 00:26:07.058 – 00:34:45.507 | Eastbound train | 8 min 38.449 s |
| 00:34:45.507 – 00:36:20.971 | Free | 1 min 35.464 s |

The head waited **23 min 56.713 s** in both timetables. Section 2
was free for **15 min 18.264 s** of that interval. Inferring that the
train could have entered during those minutes would require a separate
feasibility check over the route. The next entry committed at
00:36:20.971. The rear held section 7 another **13.188 s**, the time
to draw 211 metres through at 16 m/s, rounded up to milliseconds.
The five-minute work window shifts the entire meet. It adds no time
to this particular head wait.

#### Watch the last axle and the rear clear

In **Dispatch**, expand the westbound wait on 7 and choose **Watch
the rear clear**. Or choose **Rolling stock**, **West**, **Trackside**
and **Section 7 → 2**. The post stays fixed at 7,108.125 m along the
westbound route. The dots count estimated axle passages. The text beside
them reports the train's recorded hold. Select the head exit, entry,
last axle and rear clearance in turn.

| With work, seed 42 | Time | What changes |
|---|---:|---|
| Head out of 7 | 00:12:24.258 | The head reaches the post. No axle has crossed. |
| Head enters 2 | 00:36:20.971 | West starts through the turnout. Section 7 remains held. |
| First axle, estimated | 00:36:21.065 | The front wheelset passes the post. |
| Last axle, estimated | 00:36:34.065 | All 42 wheelsets have passed. The rear end is still 1.496 m short of the post. |
| Rear clear of 7 | 00:36:34.159 | The kernel releases section 7. |

**Watch at 1×** begins two seconds before the crossing starts. Change
to **¼×** for slow motion. The clip stops at the actual rear-clear
key. For a second example, choose East and **Section 10 → 4**. The
eastbound rear clears 10 at exactly the time West enters 2. Stopping
on that clearance preserves the intervening state. Step forward once
to admit West. A clock jump to the same time includes both events.

The [observer](tools/public_rail/sheet_stock.js) places each axle at
its measured offset in the synthetic card. For the West train, the
last axle trails the head by 209,500 mm. At 16,000 mm/s it passes after
`ceil(209500 × 1000 / 16000) = 13094` ms. The end of the car is
1,500 mm farther back. Rounding the two arrival times up to whole
milliseconds gives a **94 ms** gap. The eastbound gap is **135 ms**.
A count of all axles cannot replace a rear-clear key. The dots are
a demonstration of the geometry, with no sensor or signaling model.

#### Inspect the consist at a commit

**Rolling stock** uses the [freight and switch list](fixtures/shortline/retimed-freight.json),
[power pool](fixtures/shortline/power-pool.json) and
[equipment card](fixtures/shortline/replay-equipment.json) that accompany
the two bundled pairs. The event export alone does not specify all these
dimensions. Opening a local sheet removes this view. Returning to the
bundled examples restores it.

* Rewind before the pickup at −1 ms. East has locomotive 101 and eight
  loaded cars. Advance through the switch. Cars 18 and 19 now follow car
  8. The departure card at the side always describes the planned train.
  The vehicle strip follows the actual switch commits.
* Pick a number on the strip or use the vehicle menu. **L** identifies a
  locomotive, **C** a loaded car and **E** an empty one. The strip puts
  the head on the right for East and on the left for West. The position
  card measures from the train's own origin. Negative positions are still
  outside the route. The section counts list the axles from front to back.
* Choose **Running gear** and turn off **Body** to see the trucks. Drag
  to rotate, scroll or pinch to zoom, and double tap or use **Reset
  camera** to restore the view. **Full train** frames the entire consist.
  The measuring deck marks metres, with a long tick every five metres.
  A yellow post marks a section end.
* Choose **Clearance** to center a single end view. Mint traces the
  authored vehicle outline. Gold traces the free outline. **Vehicle
  limits** shows the raw gaps, 25 mm tolerance, pivot spacing, gross
  limit and equal static load per axle.

| Consist at the selected event | Length | Gross mass | Axles |
|---|---:|---:|---:|
| East before pickup | 190 m | 1,140 t | 38 |
| East after pickup | 232 m | 1,380 t | 46 |
| West with locomotive 201 and nine empties | 211 m | 450 t | 42 |

These are **DESIGN** examples on a tangent. The two locomotives weigh
180 t each. A loaded car weighs 120 t, an empty one 30 t. The [3D
view](tools/public_rail/sheet_stock_scene.js) reuses the offline
FrankenThreeD renderer and [equipment shop](tools/public_rail/iron.js).
The shell, paint, hopper shape, lading, wheel radii and surface detail
illustrate the equipment. Car lengths, pivots, wheelset offsets and
clearance outlines come from the Shortline inputs. The axle rotation
shows rolling without slip. The train stays rigid on a straight track.
Slack, sway, curved clearances and transient wheel loads require other
models. The Mojave experiments have their own inputs and clock.

#### How many cars would the same shipment need?

In **Rolling stock**, choose **East** after the pickup and expand
**Published car sizes**. Keep **All families** selected. The chart
plots each car's published load limit against its length. Pick a point,
tap again for overlapping models or use the model list. The two bars
below share a metre scale. White marks the same 22 m locomotive in both.
Expand **Published figures and source** for the original pounds, date,
URL and SHA-256 of the saved page.

**FACT** about the archive. Of 78 product records, the [catalog
reader](tools/public_rail/catalog.py) could reconcile the light weight,
load limit, gross rail load and a coupled length for 64. The Greenbrier
pages captured on 2026-12-20 give 37 lengths over couplers and 27 over
pulling faces. The panel retains the manufacturer's measurement label.
A well's rating or the distance between truck centers cannot substitute
for a whole car's capacity or length.

**HYPOTHESIS** for this comparison. Assume each loaded car carries the
120,000 kg loaded mass less the 30,000 kg empty mass. Split that cargo as
evenly as possible among identical cars in whole kilograms. The pickup
changes East's shipment from 720 t to 900 t. West returns empty, so the
viewer keeps all nine cars and disables **Fewest by mass**.

| East at 900 t | Limit per car | Car count | Margin across train | Train length | Time past a post |
|---|---:|---:|---:|---:|---:|
| Recorded Shortline consist | — | 10 | — | 232.000 m | 20.939 s |
| [2900 Open-Top Hopper](https://www.gbrx.com/railcars/2900-open-top-hopper/) | 106,616 kg | 10 | 166,160 kg spare | 159.160 m | 14.365 s |
| Same hopper, fewest by mass | 106,616 kg | 9 | 59,544 kg spare | 145.444 m | 13.127 s |
| [53′ Husky-Stack](https://www.gbrx.com/railcars/53-husky-stack-car/) | 76,657 kg | 10 | 133,430 kg short | 255.870 m | 23.093 s |
| Same stack car, fewest by mass | 76,657 kg | 12 | 19,884 kg spare | 302.644 m | 27.315 s |

With **Keep 10 cars**, 51 of the 64 meet the requested weight and 13 fall
short. The comparison withholds gross train mass when the request exceeds
the limit. Choose **Fewest by mass** to see how much one fewer car would
miss by. For example, eleven stack cars fall 56,773 kg short. Twelve
carry 75,000 kg each under this assumption. Across all 64 records, 26
need nine cars, 25 need ten, seven need eleven, two need twelve and
four need thirteen.

The [calculation](tools/public_rail/sheet_catalog.js) converts pounds at
0.45359237 kg/lb, floors each load limit and rounds the sum of the light
weights just once. Add the 180 t engine and the payload for gross train
mass. The time column divides total length by 11.080 m/s and rounds up
to the next whole millisecond. This gives the passing time at a fixed
speed, including the geometry of an overweight request. A container car
and a hopper serve different cargoes. The experiment leaves cargo fit,
volume, availability, track limits, clearance and attainable speed
untested. It cannot change the timetable, fuel meter or payroll.

#### Why does the lighter train run faster?

Choose East after the pickup. Expand **Force balance** and select
**As planned**. The [Shortline performance model](crates/frr-gen/src/performance.rs)
combines the [Davis coefficients](crates/frr-gen/cards/davis-sl1-v1.toml)
and the [traction card](crates/frr-gen/cards/tedb-sl1-v1.toml).
The browser uses integer force numerators with the same denominator
to test each whole mm/s. The graph samples those curves for display.

* Each vehicle contributes `A + Bv + Cv²` resistance, with speed in m/s.
  Grade demand is `mass × 9.80665 × grade_ppm / 1000000` newtons.
* At a positive speed, each powered unit supplies the least of its
  continuous limit, adhesion limit and rail power divided by speed.
  Power scales with notch divided by eight. At rest the continuous
  and adhesion limits apply. Idle supplies zero effort.
* The eastbound load at 1.20% uphill and notch 8 needs 162.398 kN for
  grade and 18.105 kN for rolling resistance at 11.080 m/s. Available
  effort is 180.505 kN. Those displayed values are rounded. The unrounded
  reserve is about 2.630 N. Focus **Test speed** and press Right once
  to cross into a deficit at 11.081 m/s.
* Try **Low adhesion** and 1.50% uphill. Starting effort falls short.
  Switch to West at its planned settings. On level track it can sustain
  the full tested range through 29.166 m/s, but its service limit is
  16.000 m/s.

The lab tests the consist at the cursor. Its controls cannot change
the native replay, price time, move the train or recompute the timetable.
A force surplus says nothing about the time needed to reach that speed.

#### Where did the diesel go?

Expand **Fuel inventory**. It starts with the five locomotive tanks
and two pads in the [fuel card](fixtures/shortline/replay-fuel.json).
Use a **Last** button to jump to the event that last affected that row.
Shaded rows are the locomotives assigned to the trains. L102 is a spare.
A delivery adds 400,000 mL at pad 11. Transferring 350,000 mL from that
pad to L102 changes two balances while leaving the total unchanged.

| Store | Opening mL | Received mL | Sent or burned mL | Final mL |
|---|---:|---:|---:|---:|
| L90 | 0 | 0 | 0 | 0 |
| L101 | 2,000,000 | 0 | 200,433 | 1,799,567 |
| L102 | 200,000 | 350,000 | 0 | 550,000 |
| L201 | 2,000,000 | 0 | 138,852 | 1,861,148 |
| L202 | 200,000 | 0 | 0 | 200,000 |
| Pad 11 | 100,000 | 400,000 | 350,000 | 150,000 |
| Pad 12 | 250,000 | 0 | 0 | 250,000 |

The system balance is `4,750,000 + 400,000 − 339,285 = 4,810,715` mL.
At each debit the viewer checks the whole millilitres against the
notch rate times elapsed milliseconds plus that locomotive's prior
remainder. The divisor is 3,600,000. Final remainders are 2,405,196 for
L101 and 766,221 for L201. The model carries them separately. The meter
covers powered head traversal only. An idling model could change the
result of the five-minute comparison.

#### Compare two files

Use **Open JSON** for the active file and **Compare JSON** for the
reference. The reference may also be compared with a bundled run.
The viewer checks schema, world card, seed, topology, physical
sections, operation, train and crew assignments and metering mode.
A different rate card is allowed. The reference label reports its
commit count and whether the recorded events apart from price match.
Expand **Reference source** to inspect the input, trace, checkpoint
and crew and rate digests. These checks do not authenticate files.
Keep the originals if you need to reproduce a decision.

In Dispatch, compare the reference through the current clock. A
paused reference ends at its own last event. At completion the
difference table reads **active minus reference**. For the built-in
pair it always reads **with work minus no work**. Select a component
to distinguish extra time from different rates. Missing prices stay
unknown. An incomplete run has no final comparison. **Save sheet**
writes the active export only. **Remove reference** returns to the
active file or its bundled pair. Opening another file or changing
examples also clears the reference. All of this runs locally.

The viewer edition and the sheet format have separate versions. A
track-only sheet remains `v1` when opened and saved in the current
viewer. A `v2` sheet records crew events and may include a rate card.
New download names include the format, seed, event count, run status
and the first twelve hex digits of the input and trace digests. A crew
sheet also carries `rates-` and the rate digest prefix, or `unpriced`.
This distinguishes two prices for the same movement. Compare the full
digests in **Source, timing and limits** when reproducing a run. Older
filenames also work. The viewer reads the schema inside the file.

### Why does the rear still hold the section?

Open **Train sheet** at the top of the current viewer on either drive.
For a direct bookmark, use `franken_railroads/Start.html#sheet`. The example
uses the [Shortline work scenario](#can-a-train-enter-when-the-work-window-ends)
from the Rust simulation. It is a synthetic meet on generated track.
The Mojave 3D experiment has its own route, equipment, clock and solver.
Opening the sheet pauses playback. Close it to return to the same trial.

Choose **Track only** to follow the original chart at event **24 of
57** with work enabled. The crew example includes two reports and
two operating transitions before this point. It reaches the same
head exit at event **28 of 67**. On **Time chart**, time runs
left to right. Section numbers at the left identify physical resources.
The middle rows include both routes through the passing location.
Vertical spacing represents track order, without a mileage scale.
Mint is eastbound, gold is westbound and violet marks work protection.
At the white cursor, the right column shows which sections each train
holds. The striped part of a band begins when the head exits. The rear
still occupies the section until it clears.

1. Tap the long striped band on section **7**. The westbound head
   exits at **00:12:24.258**. The train waits **23 min 56.713 s** before
   entering section 2. Meanwhile the eastbound train traverses 3 and 10.
   Press **Rear clear** to jump to **00:36:34.159**. The westbound rear
   still needed 13.188 seconds after the next entry. Charging occupancy
   only to head exit would omit **24 min 9.901 s** on section 7.
2. Choose **Release**. Work has just released 12 sections, but neither
   train has entered. Step forward twice. The clock stays at **00:05:00.000**
   for events 12, 13 and 14. Phase 2 releases protection before phase 3
   admits the trains. A clock alone cannot identify this state.
3. Pick **Overrun**. The crew still holds the sections at the scheduled
   deadline. The stage buttons distinguish completion of the job from
   clearance and release. **Meter** shows an earlier reading taken
   while both trains were idle.
4. Switch to **No work** to inspect the same movement on an earlier
   schedule. A work stage has no counterpart, so the viewer selects the
   first train entry. In the paired exports all 45 movement events shift
   by five minutes, including the last rear clearance. The three early
   meter readings change from six consumption rows to none. Both runs
   consume **339,285 mL** in whole units. The model meters only powered
   head traversal. It excludes idling and yard movements, so it cannot
   estimate the fuel cost of this wait.

Use the arrows to step by commit. **Home** and **End** jump to the limits.
The event selector includes switches and fuel actions as well as train
and work stages. The cards show assigned equipment and crews, departure
mass and length, and current occupancy. A locomotive and a crew member
can have the same serial in their separate registries.

#### Inspect your own run

Use the [run_work_meet helper](#can-a-train-enter-when-the-work-window-ends)
and fresh output names. The two full commands below reproduce the bundled
pair for seed 42. The third stops with the overrun committed.

```sh
run_work_meet run-physical --seed 42 --train-sheet baseline.json --report baseline-run.json
run_work_meet run-physical --seed 42 --possessions fixtures/shortline/replay-work.json \
  --train-sheet work.json --report work-run.json
run_work_meet run-physical --seed 42 --possessions fixtures/shortline/replay-work.json \
  --max-events 10 --checkpoint work.cp --train-sheet paused.json --report paused-run.json
run_work_meet run-physical --seed 42 --possessions fixtures/shortline/replay-work.json \
  --resume work.cp --train-sheet resumed.json --report resumed-run.json
```

Choose **Open JSON** inside the sheet. Select `paused.json` to see a run
with 10 commits and 47 pending events. There is no release or entry yet.
The chart stops at the last commit. An open band touching its right edge
does not imply clearance. The admitted train paths remain listed even if
a train has yet to enter. **Save sheet** writes the same event prefix,
independent of the selected cursor. Use `--resume` with the native
checkpoint to continue a run. Neither a sheet nor an axle experiment
contains a restorable kernel state.

The [exporter](xtask/src/run_physical/sheet.rs) joins committed movement
observations, switching, work stages and fuel transactions by the full
kernel key. The key orders milliseconds, round, phase, target, origin and
origin sequence. A head exit can debit several locomotives in one commit.
A meter can advance the frontier without changing stock. The exporter
checks the count and frontier against the replay. Trace and checkpoint
digests come from that same replay. Wide quantities, signed ticks and
sequence numbers use decimal strings. Entity keys use fixed-width hex.

The [offline reader](tools/public_rail/sheet.js) accepts
`frr.train-sheet/v1` and `frr.train-sheet/v2` from either Shortline card up to 8 MiB, 20,000
commits and 4,096 sections. It checks event order and occupancy,
the declared paths, work stages, fuel intervals and whole-millilitre
accounting with fractional carry. The chart rounds pixel positions.
The cursor uses integer times and separate commit indices. Structural
checks cannot establish the origin of a local file or authenticate its
digests. For that, rerun the pinned scenario in Rust and compare the
trace, checkpoint and complete exported sheet.

The [bundled pair](fixtures/shortline/train-sheet-example.json) came
from two executions of the native command. [Command tests](xtask/tests/physical_sheet.rs)
compare its fields with fresh exports and compare the main report with
and without the sheet. The [viewer tests](tools/public_rail/test_sheet.cjs)
use the same offline environment as the trial checks. To check the
cursor at every cut, set `FRR_SHEETS` to newline-delimited native sheets
from the paired test, including the two complete files, all 58 prefixes
and the six resumed runs. The SSD keeps those 66 exports in
`franken_railroads/evidence-0103/commits.jsonl`, together with the two
viewer downloads `work-sheet.json` and `baseline-sheet.json` and desktop
and phone images. Open the individual JSON files in the viewer.
The newline-delimited file is input for the numerical check below.
All 58 prefix states, including the empty and complete runs, matched
the corresponding cursor positions on the full sheet. All six resumed
exports matched the uninterrupted run. These checks compare two views
of the same simulated events. They cannot validate a real timetable.

```sh
export FRR_TWIN="$BUILD_SSD/franken_railroads/current"
export FRR_SHEETS="$BUILD_SSD/franken_railroads/evidence-0103/commits.jsonl"
node tools/public_rail/test_sheet.cjs
node tools/public_rail/test_sheet.cjs --browser
```

### What does a five-minute hold cost?

Open **Train sheet**. Leave **Crew time & pay** and **With work** selected.
This is the [same two-train meet](#why-does-the-rear-still-hold-the-section)
with actual crew events enabled. **Track only** returns to the original
exports. Both use generated track, fixed calls and synthetic equipment.
Carrier 1 operates the trains. Carrier 2 buys haulage. The [pay
card](fixtures/shortline/replay-crew-pay.json) applies to the operator's
employees. Its rates are **HYPOTHESIS** inputs in US cents.

1. Choose **Report**. The eastbound engineer and conductor have
   reported at −00:15:00.000. Step once to see the second pair report
   at the same instant. All four people have open work. No interval
   has closed and no amount has been earned.
2. Choose **Work release**. Press the right arrow four times. At
   00:05:00.000 the track is released first, both trains enter, then
   each crew begins operating. The clock stays still while closed
   employee time advances from zero to 40 minutes and then 80 minutes.
   Each person completed 15 minutes of preparation and five of waiting.
   **No work** takes you to the matching transition, when available.
3. Choose **Rear clear** in the crew controls. The train has cleared
   its route. One more commit at that tick closes operating time and
   opens securement. Ten minutes of securement and five of handover
   follow. Choose **Release** to see what the first pair earned.
   **End** goes to the last commit. Expand **Time and cost by activity**
   under either train to inspect individual amounts and their closing
   events. The rows list the engineer first and the conductor second.
4. Choose **Final pay** and change **All activity and fees** to
   **Prep & wait**. Compare the four changes with **Operating** and
   **Start fees**. The rate card prices each engineer's additional five
   minutes at 5,400 cents/hour and each conductor's at 4,200 cents/hour.
   The increment is `2 × (450 + 350) = 1,600` cents. This is a check on
   the posted amounts. The viewer never generates prices for open work.

The [bundled seed-42 exports](fixtures/shortline/crew-sheet-example.json)
contain 61 events without the possession and 67 with it. In each run
the two reports start at −00:15:00.000. The following amounts include
the start fee and four activities per person, all posted at release.

| Employee | No work | With work | Extra pay | Released with work |
|---|---:|---:|---:|---:|
| East engineer 101 | $79.02 | $83.52 | $4.50 | 01:00:26.135 |
| East conductor 102 | $60.89 | $64.39 | $3.50 | 01:00:26.135 |
| West engineer 201 | $92.82 | $97.32 | $4.50 | 01:11:56.122 |
| West conductor 202 | $71.24 | $74.74 | $3.50 | 01:11:56.122 |
| **Total** | **$303.97** | **$319.97** | **$16.00** | |

For example, East's engineer spends 2,426,135 ms operating in each
run. Multiplying by 7,200 cents per hour and dividing by 3,600,000
gives 4,852.27 cents. This card rounds each component to the nearest
cent, with ties to even. In the held run, add $18 for preparation and
waiting, $10 for securement, $4 for handover and $3 to start. The
total is $83.52. Preparation and waiting rise from $48 to $64 for the
two crews together. Each of the other components stays fixed.

Across four people, closed time rises from 18,284,514 to 19,484,514
employee-ms. The extra 20 employee-minutes coexist with identical
whole fuel readings of 339,285 mL. The meter counts powered section
traversals and omits idle and yard burn. The last rear clears at
00:56:56.122 with work, fifteen minutes before the last employee
release. These figures describe the synthetic run. The choice of
calls and rates, service rules and occupancy model cannot establish
a real labor agreement, legal duty limit, total delay cost or payment
of cash.

#### Where did each shift go?

Select **Crew time & pay**, **With work**, **Shift clock**, then
**Final pay**. The columns measure elapsed time for **one person** on
each train. The bars share the longer elapsed shift as their scale.
Above them, **Closed employee time** counts closed intervals across
all four people. It can stay fixed while an open shift grows. The
[clock](tools/public_rail/sheet_shift.js) uses the selected key, even
when several transitions fall at the same time.

| Activity after the work hold | East | West |
|---|---:|---:|
| Report through first entry | 20:00.000 | 20:00.000 |
| Head in motion on the route | 40:05.196 | 27:46.221 |
| Waiting between sections | 0:00.000 | 23:56.713 |
| Final head exit through final rear clearance | 0:20.939 | 0:13.188 |
| Securement | 10:00.000 | 10:00.000 |
| Handover | 5:00.000 | 5:00.000 |
| **Elapsed minutes and seconds per person** | **75:26.135** | **86:56.122** |

Head movement, waits between sections and the final rear clearance
make up the operating interval. Earlier rear clearances can overlap
the next head traversal. Adding those clearances a second time would
overstate labor. Switch to **No work** at the last event. Both crews
still spend the same time operating. Only the first row falls, to
15 minutes. This is how a five-minute maintenance delay differs from
the nearly 24-minute meet wait shared by the two timetables.

Try these three checks on **With work**.

* Select **West · Engineer 201** and **Operating**. The longest wait
  links go to head exit #28 and next entry #44. Go back to #43. West
  is still waiting at that key, even though #44 shares the same time.
* Select **East · Engineer 101** and **Operating**. The whole cents and
  remainder reproduce the [posted pay](#what-does-a-five-minute-hold-cost).
  **Began**, **Closed** and **Released** jump to #17, #54 and #65.
  The amount appears only after release. Use **Final pay** to return.
* At #65, choose the westbound engineer. Operating time has already
  closed at #64, while securement is still open. Neither has a posted
  price. At #67, the start fee appears once per person. A verified
  zero, a missing hourly rate, a missing employee rate, an overflow
  and a release with no rate card have different readouts.

The panel reads the native charge and explains the division for its
hourly component. It cannot price an open interval or apportion the
operating charge to a hypothetical avoided wait. The two clocks describe
the event model. They do not predict time lost to braking or acceleration.

#### Reproduce the crew comparison

Use fresh output paths. The first command preserves the original
[roster](fixtures/shortline/replay-crews.json) and produces a compact,
key-sorted card with a trailing newline. The byte representation matters
when comparing input identities.

```sh
jq -cS '.execute_duties = true' fixtures/shortline/replay-crews.json > meet-duties.json
run_crew_meet() {
  command_name="$1"
  shift
  rch exec -- cargo xtask "$command_name" --card shortline-mini/v1 \
    --operation haulage --freight fixtures/shortline/retimed-freight.json \
    --equipment fixtures/shortline/replay-equipment.json --crew meet-duties.json \
    --power fixtures/shortline/power-pool.json \
    --fuel fixtures/shortline/replay-fuel.json "$@"
}
pay=fixtures/shortline/replay-crew-pay.json
work=fixtures/shortline/replay-work.json
run_crew_meet run-physical --seed 42 --crew-pay "$pay" \
  --report normal-run.json --train-sheet normal-crew.json
run_crew_meet run-physical --seed 42 --crew-pay "$pay" --possessions "$work" \
  --report held-run.json --train-sheet held-crew.json
run_crew_meet run-physical --seed 42 --crew-pay "$pay" --possessions "$work" \
  --max-events 16 --checkpoint duty.cp --report cut-run.json --train-sheet cut-crew.json
run_crew_meet run-physical --seed 42 --crew-pay "$pay" --possessions "$work" \
  --resume duty.cp --report restored-run.json --train-sheet restored-crew.json
cmp held-crew.json restored-crew.json
run_crew_meet run-physical-batch --seeds 42,7 --crew-pay "$pay" --possessions "$work" \
  --max-events 1000 --slice-events 3 --workers 2 --compute scoped-cpu --report crew-worlds.json
```

Open `cut-crew.json` locally. The two entries have committed, yet both
pairs still have preparation open. The card schedules appear in
`crew.plan.coverage` in the command report. Only the kernel's committed
keys populate `crew.actual.journals`. An open row gives its start and
opening key. It has no projected end. The [exporter](xtask/src/run_physical/sheet.rs)
emits one Crew event for both employees. A check during open work
may add an audit event without closing an interval. The single-run
`transition_audits` include every reported employee checked at a
transition. The sheet shows checks for the event's train only.

The [ledger](crates/frr-ledger/src/crew.rs) sums milliseconds per person,
duty and activity, multiplies by cents per hour and divides by 3,600,000.
It rounds once per component under the authored rule. The example uses
ties to even. Final release earns the start fee and closed activity
charges together. The physical command estimates labor cost only. It
makes no cash payment or commercial posting. No result establishes
operator wages, employee availability in the field, legal compliance
or safe authority to move.

* Omit `--crew-pay` to execute unpriced work. A missing rate card gives
  a null pay summary. A supplied card must be a regular, non-symlink
  file of at most 1 MiB, distinct from every other input and output.
  Keep the card's rate ID and version consistent across employees.
* Inspect `crew.actual.summary.pay`. The reported open duties are
  pending. Unreported employees have their own count. Missing employee
  and activity rates and amounts outside the ledger's integer range are
  explicit gaps in `crew.actual.pricing.gaps`. A zero rate is valid.
  `known_component_cents` sums posted components. `complete_cost_cents`
  remains null until all four employees are released with no gaps.
  The [viewer](tools/public_rail/sheet_crew.js) checks the exported
  components with integer arithmetic and rejects inconsistent amounts.
* Change only the rate card on resume to reprice the same movement.
  Its digest is separate from the movement trace and checkpoint.
  Priced batches bind the raw rate bytes in `scenario.crew_pay`, each
  world's `input_root` and the aggregate. Compare `physical.crew_duties`
  with the serial summary at the same checkpoint. Retired worlds keep
  a bounded summary. If entry fails, the preceding safe checkpoint
  keeps its own crew totals and the batch has no successful aggregate.
* Omitting `execute_duties` or setting it to false keeps the original
  eligibility checks, event count and v1 sheet. This path rejects
  `--crew-pay`. Keep the original roster for earlier checkpoints.

#### How much does the rate change add?

Suppose the maintenance window moves the first entry five minutes
later **and** each employee earns another $12/hour for preparation and
waiting. The [meet command](tools/public_rail/crew_meet.cjs) runs both
timetables at the original rates. Then it resumes each completed
checkpoint with the alternate card. Only Rust prices the releases.
The command checks the movement inputs, event records, trace and
checkpoint before comparing the two prices of a run.

| Seed 42, synthetic USD | No work | With work | Cost of the hold |
| --- | ---: | ---: | ---: |
| Original rates | $303.97 | $319.97 | $16.00 |
| Higher preparation rate | $315.97 | $335.97 | $20.00 |
| Increase from the rate change | $12.00 | $16.00 | $4.00 |

The two changes together add **$32** to the original no-work run.
The hold alone costs $16. The new rate adds $12 on the original
schedule. The remaining $4 comes from paying the higher rate during the
hold, or four people × 5/60 hour × $12/hour. The command computes
`interaction_cents` from the posted totals so it includes the ledger's
rounding. A fixed fee increase cancels out of the hold comparison.
A missing or overflowing charge leaves every affected difference
`null`. An explicit zero price participates in the comparison.

Use an existing native `xtask` with crew execution support, Node and
`jq`. Run this from the repository root. Set `FRR_XTASK` to your own
executable path if it differs. The output directory must be new.

```sh
export FRR_XTASK="$PWD/target/debug/xtask"
trial=$(mktemp -d "$BUILD_SSD/scratch/crew-rates.XXXXXXXX")
jq '.rates[] |= (.version += 1 |
  (.activities[] | select(.activity == "other_mandatory_service") |
  .cents_per_hour) += 1200)' fixtures/shortline/replay-crew-pay.json > "$trial/alternate.json"
node tools/public_rail/crew_meet.cjs --xtask "$FRR_XTASK" --out "$trial/meet" \
  --compare-pay "$trial/alternate.json" --all-cuts
```

In **Train sheet**, use **Open JSON** for
`42-protected-alternate.sheet.json`. Then use **Compare JSON** for
`42-control-alternate.sheet.json` to see the $20 hold. Change only the
reference to `42-protected.sheet.json` for the $16 rate effect or to
`42-control.sheet.json` for the full $32. The table subtracts the
reference from the active run. The files ending in `.report.json`
contain the crew journals. The `.cp` files are native checkpoints.

On the prepared SSD, open these files directly from
`franken_railroads/evidence-0104/rate-comparison/`. Its parent holds
`alternate.json`, `commits.jsonl`, `track-commits.jsonl` and the
`national/` and `standalone/` viewer downloads. Neither JSONL file
is a single sheet. Use the individual `.sheet.json` files in the viewer.

Omit `--compare-pay` for the original two schedules. Omit `--all-cuts`
for just the completed runs. With that flag, the command also exports
the individual stops, checkpoint resumes and two newline-delimited
inputs for the [viewer checks](tools/public_rail/test_crew_meet.cjs).
Use the [offline test environment](#compare-distributed-power-on-the-mojave-corridor)
for the browser commands.

```sh
export FRR_DUTY_SHEETS="$trial/meet/commits.jsonl"
export FRR_SHEETS="$trial/meet/track-commits.jsonl"
node tools/public_rail/test_sheet_crew.cjs
node tools/public_rail/test_sheet_crew.cjs --browser
node tools/public_rail/test_sheet_line.cjs --browser
node tools/public_rail/test_sheet_shift.cjs --browser
node tools/public_rail/test_crew_meet.cjs --browser
```

The two seed pairs, all 68 protected seed-42 prefixes and 16 resumed
runs supply 88 crew sheets. Each resume reproduced the uninterrupted
report and sheet. The track-only set has two runs, 58 prefixes and six
resumes. Seed 7 went from $304.25 to $320.25 at the original rates.
Both seeds added 1,200,000 employee-ms and zero whole mL of modeled
head-travel fuel. The meter still excludes idling. These are
**HYPOTHESIS** inputs for a synthetic meet. They do not estimate a
real carrier's wages or the total cost of a work window.

#### What changes in a single millisecond?

Use `--seed` to run one world and `--work-ms` to change the time spent
doing the work. The [possession](fixtures/shortline/replay-work.json)
still needs 60 seconds of setup and 60 seconds of clearance. Its
deadline stays at 225 seconds. Keep `--all-cuts` for the original
two-seed experiment above.

```sh
for ms in 105000 105001 23763877 23763878; do
  node tools/public_rail/crew_meet.cjs --xtask "$FRR_XTASK" \
    --seed 42 --work-ms "$ms" --out "$trial/work-$ms"
done
```

At 105,000 ms of work, the crews enter exactly on the deadline.
The first extra millisecond adds an overrun event and **two cents**.
Each conductor's preparation charge goes from exactly 1,312.5 cents
to just above the tie. The rounded amount rises from 1,312 to 1,313.
Each engineer's 1,687.5 cents already rounded up to 1,688. There is
no separate overrun fee.

`protected_trains` reports the change in each train's first committed
entry, the committed release time and each person's
`release_margin_ms`. That margin subtracts the actual release from
the employee's modeled final release deadline. It says nothing about
other constraints that could prevent a later departure.

| Seed | Work duration tested at the limit | Setup through clearance | West crew release | Next millisecond |
| ---: | ---: | ---: | ---: | --- |
| 7 | 23,756,164 ms | 23,876,164 ms | 07:45:00.000 | Crew refused |
| 42 | 23,763,878 ms | 23,883,878 ms | 07:45:00.000 | Crew refused |

In both worlds the westbound employees report at −00:15:00.000.
Their release at 07:45:00.000 uses the full eight hours in the
[synthetic roster](fixtures/shortline/replay-crews.json). The preceding
millisecond leaves one millisecond on both clocks. At one millisecond
over, Rust reports `CrewHold` and `LimitExceeded`. The earlier control
files remain available. There is no protected sheet or comparison
total for a refused assignment.

#### Inspect an interrupted shift

On the prepared SSD, open `evidence-0104/rolling-duty/after.sheet.json`
from **Train sheet**. Use **Duty check** to inspect the third event at
−00:13:19.999. The actual roster includes 19,900,000 ms of earlier
work in a rolling window capped at 20,000,000 ms. The warning occurs
100,001 ms after reporting. All four employees still have open work.
The warning closes no interval and posts no charge. Step back once to
see the last state before the warning. The `resumed.sheet.json` file
reaches the identical event from `before.cp`. Continuing through the
first attempted entry produces a rolling-duty refusal.

For a different kind of incomplete result, open
`evidence-0104/pricing-gaps/incomplete.sheet.json`. All four employees
have been released. The three gaps are a missing activity rate, a
charge that exceeds the ledger range and a missing employee rate.
The $239.23 shown covers only the known charges. In that same directory,
`free.sheet.json` shows a complete $0.00 and `unpriced.sheet.json` has
no rate card. These examples reuse the same movement checkpoint.

### Can a train enter when the work window ends?

The planned deadline and the actual release can differ. In this example
the track stays protected for another 75 seconds after the deadline.
Use the [work card](fixtures/shortline/replay-work.json) with the same
[track possession rules](#protect-freight-routes-during-maintenance)
as the freight journey. The example keeps the crew, equipment, haulage
agreement, power pool and fuel constraints active.

```sh
run_work_meet() {
  command_name="$1"
  shift
  rch exec -- cargo xtask "$command_name" --card shortline-mini/v1 \
    --operation haulage --freight fixtures/shortline/retimed-freight.json \
    --equipment fixtures/shortline/replay-equipment.json \
    --crew fixtures/shortline/replay-crews.json \
    --power fixtures/shortline/power-pool.json \
    --fuel fixtures/shortline/replay-fuel.json "$@"
}
run_work_meet run-physical --seed 42 --report before-work.json
run_work_meet run-physical --seed 42 \
  --possessions fixtures/shortline/replay-work.json --report after-work.json
run_work_meet run-physical-batch --seeds 42,7 --max-events 1000 \
  --possessions fixtures/shortline/replay-work.json --slice-events 3 \
  --workers 2 --compute scoped-cpu --report work-worlds.json
```

Compare the six rows in `after-work.json` under `maintenance.events`
against the train entries in `maintenance.departures`. The first three
stages are proposal and grant at 0 ms, then work start at 60,000 ms.
The deadline passes at 225,000 ms. Work finishes at 240,000 ms.
Clearance runs another 60,000 ms. At 300,000 ms the scheduler commits
the release before either entry. The complete event key orders actions
within the same millisecond.

| Seed | Eastbound rear clear before → after (ms) | Westbound rear clear before → after (ms) |
| ---: | ---: | ---: |
| 7 | 2,426,133 → 2,726,133 | 3,123,836 → 3,423,836 |
| 42 | 2,426,135 → 2,726,135 | 3,116,122 → 3,416,122 |

Both trains and all 19 cars arrived 300,000 ms later on each seed.
Both crews are scheduled to report at −900,000 ms. This card counts
the additional wait as mandatory service when checking eligibility.
To record actual reports and releases, [enable crew events](#what-does-a-five-minute-hold-cost).
The simulator rechecks
operating rights and selects locomotives for the revised movements.
The fuel model omits idling, so waiting changed no final stock. The three
early meter ticks fell before entry and generated no consumption. The
protected run produced 17 fuel rows, down from 23, and 57 total events.

To reproduce the [overrun checkpoint test](xtask/tests/physical_work.rs),
run these commands separately with a new export directory. The first
command stops after ten events and exits 4.

```sh
run_work_meet run-physical-batch --seeds 42 --max-events 10 \
  --possessions fixtures/shortline/replay-work.json --workers 1 \
  --slice-events 2 --checkpoint-dir work-cuts --report work-paused.json
run_work_meet run-physical --seed 42 --resume work-cuts/seed-42.checkpoint \
  --possessions fixtures/shortline/replay-work.json --report work-resumed.json
```

In `checkpoints[0].physical.maintenance`, the paused job shows one active
grant, one overrun and zero releases. No movement or fuel burn has
committed. The same fields appear in `maintenance.summary` in standalone
output. The test restored both seeds from this boundary. Each final
report matched the corresponding uninterrupted replay in full.

`summary.plan` gives planned holds. It orders trains by original first
entry and breaks ties by train ID. Trains wait off the network. Each
keeps its original route, running times, dwell and rear clearance
intervals. A siding in the original timetable describes the selected
route. After a hold the trains might pass at another time or miss
one another entirely. Use `committed_by` on observed events to tell
what has actually happened at a cut.

The card accepts `tracks: "all"` or an array of local unit numbers from
`maintenance.resources`. Protecting a track also covers its endpoint
turnouts. Unit numbers belong to the generated topology of each seed.
An empty `possessions` array can show the mapping before selecting tracks.
The batch includes the card in its byte budget and uses the v4 source
identity only when the option is present. This experiment models fixed
work intervals. It assigns no monetary cost to idle crews or maintenance
and does not optimize departures or reroute trains.

### Bound work and resume a physical world

To measure the default path, add `--compute drained`. Repeat with
`--compute scoped-cpu` to try a lending team on the same seeds and worker
budget. The joining thread runs one of the worlds and counts toward
`--workers`. Both flags write timing and occupancy measurements to stderr
separately from the physical report. Compare completed world counts, traces
and aggregate digests before comparing elapsed time.

`--max-events` is one allowance per world across all slices, and
`--wall-limit-ms` supplies a fixed wall limit. `--queued-worlds`,
`--working-bytes`, `--retained-bytes` and `--checkpoint-bytes` bound enrollment
and the declared worker, result and latest-checkpoint accounts. The checkpoint
limit is per world; the runner retains a bounded latest snapshot rather than
an ever-growing history of slices. These are declared byte accounts, not an
operating-system memory sandbox.

The batch counts the captured files once in retained memory. Each active
world also reserves 32 MiB, twice the checkpoint limit and 32 times the
combined file size for parsing and execution. The four files above total
5,818 bytes. With a 4 MiB checkpoint limit that gives 42,129,216 projected
working bytes per world. A working budget below one world's projection
refuses the batch with zero runner calls.

To stop after five events per world and export the actual safe snapshots:

```sh
rch exec -- cargo xtask run-physical-batch --card shortline-mini/v1 \
  --seeds 42 --workers 1 --max-events 5 --slice-events 2 \
  --checkpoint-dir paused-worlds --report paused-ensemble.json
rch exec -- cargo xtask run-physical --card shortline-mini/v1 --seed 42 \
  --resume paused-worlds/seed-42.checkpoint --report continued-world.json
```

An event-limited batch reports cancellation and exits 4. Its checkpoint
rows describe partial worlds at the last safe slice. Resume with the
same card, seed, operating agreement and files. To repeat the four-file
example, keep the shell arguments from the haulage run.

```sh
rch exec -- cargo xtask run-physical-batch "$@" --seeds 42 --workers 1 \
  --max-events 5 --slice-events 2 --checkpoint-dir haulage-cuts \
  --report paused-haulage.json
# The event-limited command above exits 4. Run the next command separately.
rch exec -- cargo xtask run-physical "$@" --seed 42 \
  --resume haulage-cuts/seed-42.checkpoint --report resumed-haulage.json
```

Use a fresh checkpoint path each time. The standalone continuation gets
its own event budget and verifies the cut against the replay. A changed
crew version or operating agreement cannot reuse that cut. After a
failed entry, a previous completed slice can still be exported. Resuming
it with the same inputs will encounter the same failure. Without
`--checkpoint-dir`, snapshots are available only to the running process.
The batch command uses process-local `MemoryStore` accounting and makes no
daemon authentication, restart-durability or interactive-latency claim.

`frr_runtime::sweep` runs a finite ensemble through the admitted world-job path.
A host application constructs a shared `SweepPool` from its store, admission
configuration and separate cells for admission, slice history, diagnostics and
results. It calls `start` under an existing `DaemonRegion` with a `SweepPlan`
and a `WorldRunner`. The plan supplies a batch request, compartment, stable
world addresses, input roots, resource limits and declared per-world byte
projections.

Each admitted world runs serial event slices on one drained blocking worker.
A slice reserves its allowance durably before execution; subsequent slices
spend the same logical run's remaining events and fixed expiry. The slice
quantum is positive and at most 4,096 events. Finite enrollment must fit the
plan's active-plus-queued and retained-result limits, and simultaneous sweeps
share the pool's admission and memory accounts.

`SweepHandle` observes progress and supports explicit cancellation.
Disconnecting an observer does not cancel the runtime-owned driver; another
connection can use the job ID, principal and compartment to reconnect while
the job remains available. Cancellation stops further reservations and waits
for admitted work to retire. Failed or cancelled ensembles retain safe
checkpoint references and diagnostics, and publish no partial successful
manifest. A complete manifest orders every enrolled world by its stable
address, independently of worker completion order.

Successful output remains charged while its `SweepReport` owns it. Borrow the
rows through `worlds()` and release the report when consumed. Failed durable
retirement writes retain their admission tickets for
`recover_retirements()`; they do not lose ownership or masquerade as live
workers. Unreadable or truncated slice history refuses further admission,
and stale grants are checked before world execution. A fresh pool that cannot
prove an earlier run's monotonic allowance returns `RecoveryRequired` and
preserves any known checkpoint.

The byte projections bound the coordinator's declared accounts; they do not
sandbox arbitrary allocations inside a caller's runner or caller-created
copies. This is the cooperative runtime library path. Daemon command wiring,
non-cooperative external-tool isolation, optional CPU teams and measured
interactive drain-latency qualification remain separate work.

## Repository layout

| Path | What it is |
|---|---|
| [`crates/`](crates/), [`xtask/`](xtask/) | [Runnable architecture](#what-runs-today), simulation code, command dispatch and tests |
| [`fixtures/shortline/`](fixtures/shortline/) | Authored synthetic cards and saved native sheet pairs |
| [`tools/public_rail/`](tools/public_rail/) | Archive readers, offline page builders, dynamics experiments, train-sheet viewer and publisher |
| [`COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md`](COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md) | **The plan** (revision r7, about 4 MB). Parts 0–VII and Appendices A–L |
| [`planning/PLAN_SPINE.md`](planning/PLAN_SPINE.md) | The binding spine that the ten section drafts were written against |
| [`planning/INTEGRATION_DECISIONS.md`](planning/INTEGRATION_DECISIONS.md), [`planning/MOR_FOLD_IN.md`](planning/MOR_FOLD_IN.md) | Binding rulings (ID-nn, MF-nn), reproduced in Appendix L |
| [`planning/PLAN_ERRATA_R7C.md`](planning/PLAN_ERRATA_R7C.md) | Errata to the r7 plan that were found while converting it to beads and polishing them |
| [`planning/research/`](planning/research/) | Surveys R1–R5: frankensim crates, mining-plan template, franken_accounting fit, the asupersync suite and gyms, free rail data sources |
| [`planning/brenner/`](planning/brenner/) | Adversarial hypothesis analysis B1–B8, with the adjudication and verdict register (B8) |
| [`planning/idea_wizard/`](planning/idea_wizard/) | Idea generation and winnowing (30 → 5 → 15) |
| [`planning/drafts/`](planning/drafts/) | The ten parallel section drafts (D1–D11) assembled into the plan |
| [`planning/rounds/`](planning/rounds/) | Plan review and integration rounds R1–R7, with validation reports |
| [`planning/beads/`](planning/beads/) | The conversion and polish pipeline: briefs, conventions, checker scripts, operator rulings, per-round logs and snapshots |
| [`.beads/issues.jsonl`](.beads/issues.jsonl) | **The beads tracker**, the canonical task graph |
| `MOR_CASE.md`, `MOR_CLAIMS.jsonl`, `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`, `.mor/` | Modes-of-reasoning analysis: the case file, audited claims and report |
| `deep_research_prompt.md`, `deep-research-results-chatgpt.md` | The initial industry deep research |

## The beads graph

The plan is converted into a self-contained graph of beads for the [`br`](https://github.com/Dicklesworthstone/beads_rust) tracker. Each bead carries a 13-heading template: background, scope, design detail, unit tests, an e2e script with detailed logging, acceptance criteria, risks and so on. An implementing agent should never need to open the plan.

Use the live checker below to count issues, closures and blocking edges from a single snapshot. The
`selected` result includes counts by type and milestone, the source and the SHA-256 of the checked
fields. The checker also tests for cycles, milestone reversals and §44.4 parser isolation breaches.

**Polish rounds.** Polish continues until the beads reach a steady state.

| Round | Description lines changed |
|---|---|
| 1 | 32.3% |
| 2 | 11.0% |
| 3 | 7.8% |
| 4 | 3.6% |

Round 5 is a narrow cross-model pass, prepared in [`planning/beads/polish/round-5/`](planning/beads/polish/round-5/). Current status is in [`planning/beads/STATE.md`](planning/beads/STATE.md).

### Working with the beads

```bash
br ready --json                 # unblocked work
br show <id> --json             # one bead, in full
br dep tree <id>                # what it waits on
bv --robot-triage               # graph-aware triage (never run bare `bv`; it opens a TUI)

br dep cycles
```

### Checking tracker integrity

Run these read-only commands from the repository root on a fresh clone. They use the checked-in
`.beads/issues.jsonl` export and need only Python 3.9 or later. They run independently of the product build.

```bash
python3 -IB planning/beads/check_tracker.py . --epoch live --json
python3 -IB planning/beads/verify_seed.py . --epoch live --json
```

Once `br` has imported the export locally, add `--from-db` to select a read-only transaction on the
git-ignored `.beads/beads.db`. The result also identifies the export and reports `diverged` when the
checked fields differ, even at equal counts. When the inputs differ, `difference` counts records
unique to each source and changed records they share. It names the first differing ID and field.
Local edits may be ahead of the export. Neither checker imports, writes or synchronizes issues.

```bash
python3 -IB planning/beads/check_tracker.py . --epoch live --json --from-db
python3 -IB planning/beads/verify_seed.py . --epoch live --json --from-db
```

`check_tracker.py` checks graph structure and runs the seed comparison. Pass `--baseline <snapshot.jsonl>`
to detect deletions beyond the seed. `verify_seed.py` runs just the seed comparison. Both accept
`--epoch planning` (the default) for strict historical replay. On the implementation graph, expect
planning checks to reject the later research edge and the structural checker to reject closures.
Live mode requires a date and reason for each closed bead. It accepts the
[reviewed indicator dependency](REVISIONS_TO_COMPREHENSIVE_PLAN_FROM_GEMINI_DEEP_RESEARCH.md)
from BD-0203 (`frr-bf5.1`) to BDX-0033 (`frr-880.8`) only with its December 3, 2026 origin,
CV-13 direct use and indicator rendering purpose. The bids confer no tariff or operating authority.

Exit 0 means the selected checks passed, 1 reports violations and 2 indicates a usage or input fault.
Omit `--json` for text. Run `python3 -IB planning/beads/test_tracker_modes.py -v` for the original
graph tests and `python3 -IB planning/beads/test_tracker_snapshots.py -v` for source isolation,
unexported work and inherited dependencies.

With a built `FRR_HARNESS_BIN`, `e2e/m0_tracker_modes.sh` replays both epochs through the shared
runner and validates its log. A fresh checkout checks the export and requires an explicit input
error for each database request. When the database exists, the script checks it too. If another
writer changes an input during the run, the observation is invalid. Run it again on stable inputs.
Tracker integrity alone cannot certify a gate.

## How the plan was produced

1. **Deep research** into the freight-rail industry, its data and its economics (2026-11-25).
2. **Research surveys R1–R5** of the substrates and the free data sources (2026-11-27).
3. **Adversarial analysis.** This combined Brenner hypothesis rounds B1–B8 with an adjudicated verdict register, a modes-of-reasoning analysis with independently audited claims, and idea winnowing (2026-11-27).
4. **A binding spine**, followed by **ten parallel section drafts** (D1–D10) written against it, assembled into one plan (2026-11-28).
5. **Seven review and integration rounds** (R1–R7), with fresh-eyes validation, ending at plan revision **r7** (2026-11-28).
6. **Conversion to beads.**
   - The §44/§45 seed graph was imported.
   - Twelve slices were elaborated in parallel.
   - Coverage was checked: every implementable plan ID (PO, GATE, KILL, RC, T, FX, …) appears in at least one bead (2026-11-28 → 2026-11-29).
7. **Polish rounds** with fresh agents each round, operator rulings between rounds, and scripted integrity checks (2026-11-29 →).

Plan §0.6 and Appendix K hold the full provenance. [`CHANGELOG.md`](CHANGELOG.md) has the dated timeline.

## Reading guide

- **New readers:** start with the plan's front matter and §0.4, its reading guide by role.
- **Implementers:** start from `br ready`. Each bead is self-contained.
- **Reviewers:** Part VI holds verification, the gate register, risks and open questions. [`planning/PLAN_ERRATA_R7C.md`](planning/PLAN_ERRATA_R7C.md) lists the known plan errata.

## License

FrankenRailroads is licensed under the MIT License with the repository's Anthropic/OpenAI rider, the same terms as frankensim. See [LICENSE](LICENSE) for the exact terms.
