"""BD-0066. Compare independent projection, seal and replay reports offline."""

import json
from pathlib import Path
import re
import subprocess
import sys


CARD = "gen:roadbed-iowa/v1"
PIN = "e30531c7c37f9b8f3d496b7b2db8689ad5cc1279f8636ba8aa1b2cf5c8563d0d"
RECEIPT = "1cca994693fbc00307700f3b11e633d89cf101fa97717da5625a6bc331f5d308"
ROOTS = ("inherited", "delivered", "alignment")
MASS_DISTANCE = (180_000 + 30_000 + 63_001) * (738_604 + 16_744_096 + 2_451_073)
# BLAKE3 over the v1 domain and the exact signed big-endian i128 above.
ACCUMULATOR = "b07cc63b58946e8d9bb82432547dfb996ba3fb76a464dcd9bcdde4cb05ff5383"


def read(path):
    with path.open(encoding="utf-8") as src:
        data = json.load(src)
    if not isinstance(data, dict):
        raise ValueError(f"expected an object in {path}")
    return data


def digest(value):
    return isinstance(value, str) and re.fullmatch("[0-9a-f]{64}", value) is not None


def fixture(record):
    return (record.get("synthetic") is True and record.get("reality") == "synthetic"
            and record.get("card") == CARD)


def roots(projection, world):
    actual = world["roots"]
    values = [actual[name] for name in ROOTS]
    lineage = world["lineage"]
    return {
        "synthetic": fixture(projection) and fixture(world),
        "world_digest": world["world_digest"],
        "bound": (
            world["built"] is True and world["seed"] == 42 and world["claims"] == []
            and world["use_case"] == "InferenceKnownAnswers"
            and world["junction"] == "recorded" and lineage["kind"] == "RealAdjacency"
            and digest(world["world_digest"]) and digest(world["opening_digest"])
            and digest(lineage["segmentation"]) and digest(world["truth_digest"])
            and world["pin"] == projection["pin"] == PIN
            and world["opening_digest"] == projection["opening_digest"]
            and lineage["projection"] == projection["projection"] == RECEIPT
            and lineage["segmentation"] == projection["segmentation"]
            and actual["delivered"] == world["physical_graph"]
            and all(digest(value) and value == projection[name]
                    for name, value in zip(ROOTS, values))
        ),
        "distinct": len(set(values)),
        "roots": actual,
    }


def altered(raw, reverse):
    """Keep the exact request, receipt, support and canonical encoding."""
    packet = json.loads(raw)

    def encode():
        return (json.dumps(packet, ensure_ascii=False, separators=(",", ":")) + "\n").encode()

    if encode() != raw:
        raise ValueError("expected the canonical exported Iowa opening")
    graph = bytearray(packet["graph"])
    link = bytes(packet["support"][1]["link"])
    if len(link) != 16 or graph.count(link) != 1:
        raise ValueError("missing or ambiguous idle link")
    start = graph.index(link) + len(link)
    if reverse:
        # Reversal retains an otherwise admissible graph. A decoder rejecting
        # only missing IDs would still let this substitution through.
        pair = graph[start:start + 32]
        if len(pair) != 32 or pair[:16] == pair[16:]:
            raise ValueError("invalid idle edge")
        graph[start:start + 32] = pair[16:] + pair[:16]
    else:
        graph[start - 1] ^= 1
    packet["graph"] = list(graph)
    return encode()


def rejected(code, child):
    return (code == 1 and fixture(child) and child.get("built") is False
            and child.get("status") == "refused" and child.get("claims") == []
            and child.get("pin") == PIN and digest(child.get("opening_digest"))
            and child.get("refusal") == {"reason": "GraphIntegrity", "integrity_failure": True}
            and not any(k in child for k in ("world_digest", "roots", "truth_digest",
                                              "movement_table", "movement_algorithm")))


def tamper(directory, tool, opening):
    result = {"synthetic": True}
    raw = Path(opening).read_bytes()
    for case in ("bit", "reverse"):
        path = directory / f"input-{case}.json"
        with path.open("xb") as out:
            out.write(altered(raw, case == "reverse"))
        report = directory / f"child-{case}.json"
        code = subprocess.run([tool, "gen-world", "--card", CARD, "--opening", path,
                               "--report", report], timeout=90, check=False).returncode
        child = read(report)
        result["synthetic"] &= fixture(child)
        result[case] = {"exit": code, "rejected": rejected(code, child),
                        "world_written": "world_digest" in child,
                        "opening_digest": child["opening_digest"]}
    return result


def compare(world, replay):
    return {
        "synthetic": fixture(world) and fixture(replay),
        "world_digest": replay["world_digest"],
        "accumulator_digest": replay["accumulator_digest"],
        "mass_distance_kg_mm": replay["mass_distance_kg_mm"],
        "traversals": replay["traversals"],
        "bound": (
            replay["seed"] == world["seed"] == 42
            and all(digest(world[k]) and world[k] == replay[k]
                    for k in ("world_digest", "movement_table", "movement_algorithm"))
            and replay["accumulator_digest"] == ACCUMULATOR
            and replay["mass_distance_kg_mm"] == MASS_DISTANCE
            and replay["traversals"] == 2
        ),
    }


def main(step, folder, *args):
    directory = Path(folder)
    world = read(directory / "narn_world_build.json")
    if step == "three_roots":
        result = roots(read(directory / "projection_receipt.json"), world)
    elif step == "tampered_graph":
        result = tamper(directory, *args)
    elif step == "movement_generator":
        driver, = args
        report = directory / "child-movement.json"
        subprocess.run([driver, "movement", "--world", world["world_digest"],
                        "--report", report], timeout=90, check=True)
        result = compare(world, read(report))
    else:
        raise ValueError(step)
    with (directory / f"{step}.json").open("x", encoding="utf-8") as out:
        print(json.dumps(result, sort_keys=True), file=out)


if __name__ == "__main__":
    main(*sys.argv[1:])
