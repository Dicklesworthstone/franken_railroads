"""Records the runs the website shows besides the two train sheets, by calling the project's own commands.

    python3 web/data/record-runs.py        (from the repository root)

recorded/journey.json     run-freight on the commercial journey, at the README's last horizon
recorded/comparison.json  compare-freight on the README's cash floor example, one yard server against two
recorded/empties.json     distribute-empties with one to seven cars on hand
recorded/refusals.json    five plans with one thing broken in each (plans/), and what run-physical said
"""
import json
import subprocess

DATA = "web/data"
SHORT = "fixtures/shortline"


def xtask(*args):
    r = subprocess.run(["rch", "exec", "--", "cargo", "xtask", *args], capture_output=True, text=True)
    return r.returncode, r.stdout, r.stderr


def save(name, value):
    with open(f"{DATA}/recorded/{name}", "w") as f:
        json.dump(value, f, indent=1)
        f.write("\n")


def journey():
    code, out, err = xtask("run-freight", "--scenario", f"{SHORT}/commercial-journey.json", "--until-ms", "100000000")
    assert code == 0, err
    save("journey.json", json.loads(out))


def empties():
    runs = {}
    for n in range(1, 8):
        code, out, err = xtask("distribute-empties", "--scenario", f"{DATA}/plans/empties-{n}.json")
        assert code == 0, err
        runs[n] = json.loads(out)
    save("empties.json", runs)


MEET = {
    "--operation": "haulage",
    "--freight": f"{SHORT}/retimed-freight.json",
    "--equipment": f"{SHORT}/replay-equipment.json",
    "--crew": f"{DATA}/meet-duties.json",
    "--power": f"{SHORT}/power-pool.json",
    "--fuel": f"{SHORT}/replay-fuel.json",
}
BROKEN = {
    "crew-expired": {"--crew": f"{DATA}/plans/crew-expired.json"},
    "car-too-tall": {"--equipment": f"{DATA}/plans/car-too-tall.json"},
    "axle-too-heavy": {"--equipment": f"{DATA}/plans/axle-too-heavy.json"},
    "no-locomotive": {"--power": f"{DATA}/plans/no-locomotive.json"},
    "dry-tank": {"--fuel": f"{DATA}/plans/dry-tank.json"},
}


def comparison():
    """The README's cash floor example, run by compare-freight against one more yard server."""
    with open(f"{SHORT}/commercial-journey.json") as f:
        plan = json.load(f)
    c = plan["commercial"]
    c["cash_floor_cents"] = 2000
    c["collections"] = [{"leg": "1:17:8:2:linehaul", "cents": 100000, "pay_after_ms": 60000, "apply_after_ms": 30000}]
    c["management"]["settlements"].append(
        {"kind": "cash_moved", "transfer": "supplier", "party": "vendor", "at_ms": 33000000, "cents": -60000}
    )
    with open(f"{DATA}/plans/cash-floor.json", "w") as f:
        json.dump(plan, f, indent=1)
    code, out, err = xtask("compare-freight", "--baseline", f"{DATA}/plans/cash-floor.json", "--add-server-at-yard", "2", "--until-ms", "100000000")
    assert code == 0, err
    save("comparison.json", json.loads(out))


def refusals():
    runs = {}
    for name, change in {"as-planned": {}, **BROKEN}.items():
        options = [x for pair in {**MEET, **change}.items() for x in pair]
        code, out, err = xtask("run-physical", "--card", "shortline-mini/v1", "--seed", "42", *options)
        said = [l for l in err.splitlines() if not any(w in l for w in ("rch::", "at rch/", "Finished", "Running", "Compiling", "Blocking")) and l.strip()]
        runs[name] = {"exit": code, "stderr": said, "stdout_bytes": len(out), "stdout_head": out[:600] if code else ""}
    save("refusals.json", runs)


if __name__ == "__main__":
    # The commands share one build directory, so they run one after another.
    for step in (journey, comparison, empties, refusals):
        step()
        print("recorded", step.__name__)
