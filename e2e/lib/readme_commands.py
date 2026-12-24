"""BDX-0053. Reviewed inputs, independent of any text supplied by Markdown.

The 72 original examples are ordered occurrences from 3cb3260. Additional
cases expand the three named shell helpers and the two archived through
days here, without invoking a shell, sourcing the README or evaluating jq.
"""

from collections import Counter
from dataclasses import dataclass
from pathlib import Path
import re

from freight_checks import check

ROOT = Path(__file__).resolve().parents[2]
SHORT = "fixtures/shortline/"
XT = "rch exec -- cargo xtask "
CARD = "--card shortline-mini/v1"
FREIGHT = "--freight @retimed-freight.json"
EQUIPMENT = "--equipment @replay-equipment.json"
POWER = "--power @power-pool.json"
CREW = "--crew @replay-crews.json"
FUEL = "--fuel @replay-fuel.json"
WORK = "@replay-work.json"
PAY = "@replay-crew-pay.json"
HAUL = f"{CARD} --operation haulage {FREIGHT} {EQUIPMENT} {CREW} {POWER}"
HELPERS = {
    "fuel": f"{CARD} {FREIGHT} {POWER} {FUEL}",
    "work": f"{HAUL} {FUEL}",
    "crew": f"{CARD} --operation haulage {FREIGHT} {EQUIPMENT} --crew meet-duties.json {POWER} {FUEL}",
}


@dataclass(frozen=True)
class Example:
    name: str
    command: str
    args: tuple[str, ...]
    text: str
    original: bool = True
    code: int = 0
    previous: str = ""

    @property
    def binary(self):
        return self.command if self.command in ("shortline_meet", "frr-bench") else "xtask"

    @property
    def argv(self):
        return (self.command, *self.args) if self.binary == "xtask" else self.args


def native(name, command, args, *, original=True, code=0, previous="", text=None):
    # Only these static literals are tokenized. Never split an observed line.
    rendered = (text if text is not None else f"{XT}{command} {args}").replace("@", SHORT).replace("$ARGS", "$@")
    return Example(name, command, tuple(args.replace("@", SHORT).split()), rendered, original, code, previous)


def planned(name, command, source, *, code=0):
    return native(name, command, f"--scenario {source}.json", code=code)


def trip(name, tick=100_000_000, *, fixture=None, suffix="", previous=""):
    file = fixture or name + "-journey"
    return native(name, "run-freight", f"--scenario @{file}.json --until-ms {tick}{suffix}",
                  previous=previous)


def through(day):
    return native("through-" + day, "run-freight",
                  f"--scenario @readme/{day}-input.json --until-ms 49200000", original=False,
                  text='"$FRR_XTASK" run-freight --scenario "$FRR_THROUGH_EXAMPLES/$day-input.json" '
                       '--until-ms 49200000 | cmp - "$FRR_THROUGH_EXAMPLES/$day-report.json"')


def compare(name, target, tick, option="--add-server-at-yard 2"):
    args = f"--baseline {target} {option} --until-ms {tick}"
    text = XT + "compare-freight " + args
    return native(name, "compare-freight", args, original=False,
                  text=text.replace("collections.json", '"$input"').replace("reserve.json", '"$input"'))


def physical(name, args, *, batch=False, code=0, previous="", helper="", positional=False):
    command = "run-physical-batch" if batch else "run-physical"
    if helper:
        text = f"run_{helper}_meet {command} {args}"
        args = f"{HELPERS[helper]} {args}".replace('"$pay"', PAY).replace('"$work"', WORK)
    elif positional:
        text = f'{XT}{command} "$ARGS" {args}'
        args = f"{HAUL} {args}"
    else:
        text = f"{XT}{command} {CARD} {args}"
        args = f"{CARD} {args}"
    return native(name, command, args, original=not (positional or helper),
                  code=code, previous=previous, text=text)


def batch(name, args, **options):
    return physical(name, args, batch=True, **options)


EXAMPLES = (
    native("corridor", "replay-corridor", "--scenario @readme/owner-baseline.json", original=False,
           text='target/debug/xtask replay-corridor --scenario "$data/service/fleet/owner-baseline.json"'),
    planned("orders", "assign-car-orders", "@car-orders"),
    trip("commercial"),
    trip("crew-pay"),
    trip("fuel"),
    trip("empty-fuel"),
    trip("terminal-handling"),
    trip("possession"),
    trip("mill-supply"),
    trip("empty-supply", fixture="physical-empty-supply"),
    trip("empty-transfer", fixture="physical-empty-transfer"),
    trip("empty-power"),
    trip("empty-crew"),
    trip("customer-cycle"),
    planned("fulfillment", "fulfill-orders", "@accepted-order-supply"),
    planned("dispatch", "dispatch-freight", "@dispatch-freight"),
    planned("crews", "dispatch-crews", "@crewed-freight"),
    planned("duty", "audit-crew-duty", "fixtures/crew/actual_duty_audit", code=1),
    planned("multistop", "dispatch-freight", "@multistop-freight"),
    planned("equipment", "check-equipment-route", "@equipment-routes"),
    planned("yard", "yard-capacity", "@yard-capacity", code=3),
    planned("tracks", "assign-yard-tracks", "@yard-track-allocation"),
    planned("recover", "recover-freight", "@missed-connection"),
    planned("recover-crews", "recover-freight", "@missed-connection-crews"),
    trip("executed", 32_700_000, fixture="executed-connection"),
    trip("executed-cut", 31_199_999, fixture="executed-connection", suffix=" --checkpoint freight.snapshot"),
    trip("executed-resume", 32_700_000, fixture="executed-connection", suffix=" --resume freight.snapshot",
         previous="executed-cut"),
    trip("connection", 32_700_000, fixture="physical-connection"),
    trip("connection-cut", 30_926_134, fixture="physical-connection", suffix=" --checkpoint physical-freight.snapshot"),
    trip("connection-resume", 32_700_000, fixture="physical-connection",
         suffix=" --resume physical-freight.snapshot", previous="connection-cut"),
    trip("physical", 50_000_000),
    trip("physical-cut", 30_926_134, fixture="physical-journey", suffix=" --checkpoint onward.snapshot"),
    trip("physical-resume", 50_000_000, fixture="physical-journey", suffix=" --resume onward.snapshot",
         previous="physical-cut"),
    trip("formed-freight"),
    trip("congested", 50_000_000),
    trip("crewed", 50_000_000),
    trip("multileg", 50_000_000),
    trip("cross-carrier", 60_000_000),
    trip("haulage", 60_000_000),
    trip("reentrant", 80_000_000, fixture="reentrant-terminal"),
    trip("multileg-recovery", 70_000_000, fixture="multileg-recovery"),
    trip("held-recovery", 70_000_000, fixture="held-recovery"),
    trip("crew-held", 70_000_000),
    trip("actual-crew", 70_000_000),
    trip("relief", 60_000_000),
    trip("automatic-relief", 60_000_000),
    trip("automatic-relief-chain", 60_000_000),
    trip("transported-relief", 60_000_000),
    trip("returning-relief-chain", 60_000_000),
    trip("powered", 50_000_000),
    trip("power-held", 50_000_000),
    trip("positioning", 70_000_000),
    trip("equipment-trip", 50_000_000, fixture="equipment-journey"),
    native("paired", "compare-freight", "--baseline @physical-journey.json --candidate @congested-journey.json --until-ms 50000000"),
    compare("extra-server", "@commercial-journey.json", 32_000_000),
    compare("collections", "collections.json", 31_984_680),
    compare("reserve", "reserve.json", 100_000_000),
    compare("cycle-server", "@customer-cycle-journey.json", 100_000_000),
    compare("cycle-spot", "@customer-cycle-journey.json", 100_000_000, "--add-spot-at-site 19"),
    planned("empties", "distribute-empties", "@empty-car-orders"),
    planned("shared", "distribute-empties", "@shared-empty-moves"),
    native("topology", "gen-topology", f"{CARD} --seed 42 --report mini.json"),
    native("meet", "shortline_meet", "shortline-mini/v1 42",
           text="rch exec -- cargo run --locked -p frr-gen --example shortline_meet -- shortline-mini/v1 42"),
    physical("completed", "--seed 42 --report completed.json"),
    physical("trackage", "--seed 42 --operation trackage"),
    physical("haulage-meet", "--seed 42 --operation haulage"),
    physical("paused", "--seed 42 --max-events 7 --checkpoint meet.snapshot --report paused.json"),
    physical("resumed", "--seed 42 --resume meet.snapshot --report resumed.json", previous="paused"),
    native("shift-traffic", "run-physical",
           f"{CARD} --seed 42 --traffic-window 0..300000 --traffic-window 300000..86400000", original=False),
    physical("equipped", f"--seed 42 {FREIGHT} {EQUIPMENT} --operation haulage"),
    physical("meet-crews", f"--seed 42 {CREW} {EQUIPMENT}"),
    physical("meet-power", f"--seed 42 {FREIGHT} {POWER} {EQUIPMENT} {CREW}"),
    physical("cycle", "--seed 42 --freight @one-engine-cycle.json --power @one-engine-pool.json"),
    physical("retimed", f"--seed 42 {FREIGHT}"),
    planned("trip", "plan-trip", "@connecting-freight"),
    planned("weekday", "plan-trip", "@weekday-freight"),
    native("cards", "frr-bench", "spike unpinned cards", original=False,
           text="rch exec -- cargo run --release --locked -p frr-bench -- spike unpinned cards"),
    batch("ensemble", "--seeds 42,43,44 --workers 2 --max-events 100000 --slice-events 256 --report ensemble.json"),
    batch("haulage-batch", "--seeds 42,7 --workers 2 --slice-events 7 --report haulage.json", positional=True),
    physical("haulage-single", "--seed 42 --report single.json", positional=True),
    physical("fuel-single", "--seed 42 --report fuel-42.json", helper="fuel"),
    batch("fuel-batch", "--seeds 42,7 --max-events 1000 --workers 2 --compute scoped-cpu --slice-events 3 --report fuel-worlds.json", helper="fuel"),
    batch("fuel-cut", "--seeds 42 --max-events 6 --slice-events 2 --checkpoint-dir fuel-cuts --report fuel-cut.json",
          helper="fuel", code=4),
    physical("fuel-resume", "--seed 42 --resume fuel-cuts/seed-42.checkpoint --report fuel-resumed.json",
             helper="fuel", previous="fuel-cut"),
    through("central"),
    through("no-work"),
    physical("base-sheet", "--seed 42 --train-sheet baseline.json --report baseline-run.json", helper="work"),
    physical("work-sheet", f"--seed 42 --possessions {WORK} --train-sheet work.json --report work-run.json", helper="work"),
    physical("sheet-cut", f"--seed 42 --possessions {WORK} --max-events 10 --checkpoint work.cp --train-sheet paused.json --report paused-run.json", helper="work"),
    physical("sheet-resume", f"--seed 42 --possessions {WORK} --resume work.cp --train-sheet resumed.json --report resumed-run.json",
             helper="work", previous="sheet-cut"),
    physical("crew-normal", '--seed 42 --crew-pay "$pay" --report normal-run.json --train-sheet normal-crew.json', helper="crew"),
    physical("crew-held-meet", '--seed 42 --crew-pay "$pay" --possessions "$work" --report held-run.json --train-sheet held-crew.json', helper="crew"),
    physical("crew-cut", '--seed 42 --crew-pay "$pay" --possessions "$work" --max-events 16 --checkpoint duty.cp --report cut-run.json --train-sheet cut-crew.json', helper="crew"),
    physical("crew-resume", '--seed 42 --crew-pay "$pay" --possessions "$work" --resume duty.cp --report restored-run.json --train-sheet restored-crew.json',
             helper="crew", previous="crew-cut"),
    batch("crew-batch", '--seeds 42,7 --crew-pay "$pay" --possessions "$work" --max-events 1000 --slice-events 3 --workers 2 --compute scoped-cpu --report crew-worlds.json', helper="crew"),
    physical("before-work", "--seed 42 --report before-work.json", helper="work"),
    physical("after-work", f"--seed 42 --possessions {WORK} --report after-work.json", helper="work"),
    batch("work-batch", f"--seeds 42,7 --max-events 1000 --possessions {WORK} --slice-events 3 --workers 2 --compute scoped-cpu --report work-worlds.json", helper="work"),
    batch("work-cut", f"--seeds 42 --max-events 10 --possessions {WORK} --workers 1 --slice-events 2 --checkpoint-dir work-cuts --report work-paused.json",
          helper="work", code=4),
    physical("work-resume", f"--seed 42 --resume work-cuts/seed-42.checkpoint --possessions {WORK} --report work-resumed.json",
             helper="work", previous="work-cut"),
    batch("limited", "--seeds 42 --workers 1 --max-events 5 --slice-events 2 --checkpoint-dir paused-worlds --report paused-ensemble.json", code=4),
    physical("continued", "--seed 42 --resume paused-worlds/seed-42.checkpoint --report continued-world.json", previous="limited"),
    batch("haulage-cut", "--seeds 42 --workers 1 --max-events 5 --slice-events 2 --checkpoint-dir haulage-cuts --report paused-haulage.json", positional=True, code=4),
    physical("haulage-resume", "--seed 42 --resume haulage-cuts/seed-42.checkpoint --report resumed-haulage.json", positional=True, previous="haulage-cut"),
)
BY_NAME = {case.name: case for case in EXAMPLES}


def validate(case):
    """An exact match, including the role of every filename and the expected exit."""
    check("bounded_arguments.identity", True, case.name in BY_NAME)
    approved = BY_NAME[case.name]
    check("bounded_arguments.argv", approved.argv, case.argv)
    check("bounded_arguments.contract", approved, case)
    for arg in case.argv:
        check("bounded_arguments.literal", True, bool(re.fullmatch(r"[-a-zA-Z0-9_.,/]+", arg)))
        check("bounded_arguments.relative", False, Path(arg).is_absolute() or ".." in Path(arg).parts)


def baseline():
    check("invocation_identity.unique", len(EXAMPLES), len(BY_NAME))
    counts = Counter(e.command for e in EXAMPLES if e.original)
    check("invocation_identity.baseline", (72, 41, 11, 2, 1, 17),
          (sum(counts.values()), counts["run-freight"], counts["run-physical"],
           counts["run-physical-batch"], counts["shortline_meet"], len(counts)))
    seen = set()
    for case in EXAMPLES:
        validate(case)
        if case.previous:
            check("invocation_identity.previous", True, case.previous in seen)
        seen.add(case.name)
    return counts


def helper_lines(kind):
    return (f"run_{kind}_meet() {{", 'command_name="$1"', "shift",
            XT + '"$command_name" ' + HELPERS[kind].replace("@", SHORT) + ' "$@"', "}")


# The input transformations are implemented in Python. These strings only
# detect drift in the recipes that readers are told to run.
LEG = 'leg: "1:17:8:2:linehaul", cents: 100000, pay_after_ms: 60000, apply_after_ms: 30000'
INPUT = """}]' fixtures/shortline/commercial-journey.json > "$input" """
BEFORE = {
    "collections": ("input=$(mktemp ./shortline-collections.XXXXXXXX)",
                    "jq '.commercial.collections = [{", LEG, INPUT.strip()),
    "reserve": ("input=$(mktemp ./shortline-reserve.XXXXXXXX)", "jq '.commercial.cash_floor_cents = 2000 |",
                ".commercial.collections = [{", LEG, "}] |", ".commercial.management.settlements += [{",
                'kind: "cash_moved", transfer: "supplier", party: "vendor", at_ms: 33000000, cents: -60000',
                INPUT.strip()),
    "haulage-batch": ("set -- " + HAUL.replace("@", SHORT),),
    "fuel-single": helper_lines("fuel"),
    "through-central": ("set -eo pipefail", 'export FRR_XTASK="$PWD/target/debug/xtask"',
                        'export FRR_EVIDENCE="$BUILD_SSD/franken_railroads"',
                        'export FRR_THROUGH_EXAMPLES="$FRR_EVIDENCE/evidence-0106/through"',
                        'shasum -a 256 "$FRR_XTASK"', "for day in central no-work; do"),
    "crew-normal": ("jq -cS '.execute_duties = true' fixtures/shortline/replay-crews.json > meet-duties.json",
                    *helper_lines("crew"), "pay=" + PAY.replace("@", SHORT), "work=" + WORK.replace("@", SHORT)),
    "crew-batch": ("cmp held-crew.json restored-crew.json",),
    "before-work": helper_lines("work"),
}
AFTER = {
    "corridor": ('FRR_RAIL_SNAPSHOT="$data/atlas" FRR_SERVICE_RUN="$data/service/fleet" '
                 'python3 -B -m unittest discover -s tools/public_rail -v',),
    "through-central": ("done",),
}


def commands(markdown):
    """Return source locations and literal text only. Recognize fenced continuations."""
    marker = None
    rows = []
    pattern = re.compile(r"\bcargo\s+(?:run|xtask)\b|(?:^|/)xtask\s+[\w-]+|"
                         r'^"\$FRR_XTASK"\s+|^run_\w+_meet\s+run-')
    for line, raw in enumerate(markdown.splitlines(), 1):
        value = raw.strip()
        if marker is None:
            opening = re.match(r"(^~{3,}|^\x60{3,})", value)
            if opening:
                marker = opening.group()
                rows, joined = [], ""
            continue
        if value.startswith(marker) and not value.strip(marker[0]):
            if any(pattern.search(text) for _, text in rows) or pattern.search(joined):
                check("invocation_identity.dangling", "", joined)
                yield from rows
            marker = None
            continue
        if not joined:
            if not value or value.startswith("#"):
                continue
            first = line
        if raw.endswith("\\"):
            joined += value[:-1].strip() + " "
        else:
            rows.append((first, joined + value))
            joined = ""
    check("invocation_identity.fence", None, marker)


def inventory(markdown, *, original_only=False):
    baseline()
    actual = iter(commands(markdown))
    locations = {}
    for case in EXAMPLES:
        if original_only and not case.original:
            continue
        if case.name == "through-no-work":
            locations[case.name] = locations["through-central"]
            continue
        for expected in (*BEFORE.get(case.name, ()), case.text, *AFTER.get(case.name, ())):
            line, observed = next(actual, (None, None))
            check(f"invocation_identity.{case.name}.line-{line}", expected, observed)
            if expected == case.text:
                locations[case.name] = line
    check("invocation_identity.unreviewed", None, next(actual, None))
    return locations
