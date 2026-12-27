"""BD-0082. Compare both sealed cards, the physical fixture and a second build."""

import hmac
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_clean_checkout import ABSENT, ROOT, digest, subset_lock, subset_manifest

WORLDS = ("shortline", "shortline-mini")
FILES = dict(zip(WORLDS, ("shortline_layout.json", "mini_layout.json"), strict=True))
PHYSICAL = ("davis", "tedb", "profile")
PROFILE = "profile:sl1-synthetic/v1"


def read(path):
    try:
        value = json.loads(path.read_bytes())
    except (UnicodeError, json.JSONDecodeError) as err:
        raise ValueError(f"invalid {path.name}: {err}") from err
    if not isinstance(value, dict):
        raise ValueError(f"expected a JSON object in {path.name}")
    return value


def write(path, data):
    with path.open("x") as stream:
        json.dump(data, stream, sort_keys=True)
        stream.write("\n")


def binary(key):
    path = Path(os.environ[key]).resolve(strict=True)
    if not path.is_file() or not os.access(path, os.X_OK):
        raise ValueError(f"{key} is not executable")
    return path


def from_workspace(report, manifest):
    observed = report.get("workspace_sha256")
    return isinstance(observed, str) and observed.isascii() and hmac.compare_digest(observed, manifest)


def build(tool, workspace, name, path, material):
    # The evaluator accepts exactly 32 bytes, then EOF. No secret in a
    # command line, environment, file, diagnostic or inherited descriptor.
    if name not in WORLDS:
        raise ValueError("expected a Shortline family")
    return subprocess.run(
        [tool, "gen-world", "--card", f"gen:{name}/v1", "--seed", "42",
         "--family-rotation", "1", "--report", path],
        cwd=workspace, input=material, close_fds=True, timeout=180,
    ).returncode


def citations(full, mini, balance):
    cards = ROOT / "crates/frr-gen/cards"
    parent, child = [tomllib.loads((cards / f"{n}-v1.toml").read_text()) for n in WORLDS]
    physical = {f"{k}:sl1-synthetic/v1": balance.get(k) for k in PHYSICAL}
    yard = parent["operating"]["yard_digest"]
    expected = {"shortline_world": full.get("world_digest"), "mini_world": mini.get("world_digest"),
                "shortline_card": full.get("world_card_digest"), "mini_card": mini.get("world_card_digest"),
                "physical": physical}
    hazard = full.get("hazard_digest")
    checks = {
        "parent": child["parent"] == parent["id"] and child["yard_digest"] == yard,
        "physical": physical == parent["physical"] == full.get("physical_cards"),
        "distinct": (expected["shortline_world"] != expected["mini_world"]
                     and expected["shortline_card"] != expected["mini_card"]),
        "fx": parent["fx"] == child["fx"] == {"series": []},
        "hazard": isinstance(hazard, str) and re.fullmatch("[0-9a-f]{64}", hazard) is not None,
    }
    manifest = digest(ROOT / "Cargo.toml")
    for world, card in ((full, parent), (mini, child)):
        name = card["id"]
        checks[f"{name}.build"] = (world.get("card") == name and world.get("status") == "built"
            and world.get("world_commitment") == world.get("world_digest")
            and from_workspace(world, manifest) and world.get("claims") == []
            and world.get("use_case") == "discovery" and world.get("seed") == 42
            and world.get("lineage", {}).get("parameters") == card["parameters"])
        checks[f"{name}.yard"] = (world.get("yard_digest") == world.get("fx_flat_1_digest")
            == world.get("table_digests", {}).get("yard") == world.get("shortline_yard_digest") == yard)
        checks[f"{name}.hazard"] = world.get("shortline_hazard_digest") == world.get("hazard_digest") == hazard
        checks[f"{name}.comparison"] = world.get("comparison") == expected
        checks[f"{name}.digests"] = all(isinstance(world.get(k), str)
            and re.fullmatch("[0-9a-f]{64}", world[k])
            for k in ("world_digest", "world_card_digest", "fx_path_digest"))
    return {"yard": yard, "hazard": hazard, "physical": physical,
            "parent": full.get("comparison"), "mini": mini.get("comparison"),
            "citation_errors": [key for key, result in checks.items() if not result]}


def clean_workspace(root):
    if root == ROOT:
        raise ValueError("the original checkout is not a clean build")
    present = [p for p in [*ABSENT, "crates/frr-cli"] if os.path.lexists(root / p)]
    if present:
        raise ValueError(f"clean build contains forbidden inputs: {present}")
    manifest, members = subset_manifest((ROOT / "Cargo.toml").read_text())
    if (root / "Cargo.toml").read_text() != manifest:
        raise ValueError("unexpected clean workspace manifest")
    names = [tomllib.loads((root / m / "Cargo.toml").read_text())["package"]["name"] for m in members]
    if (root / "Cargo.lock").read_text() != subset_lock((ROOT / "Cargo.lock").read_text(), names):
        raise ValueError("unexpected clean workspace lock")
    return digest(root / "Cargo.toml")


def observe_rebuild(result, name, old, new):
    manifest = result["workspace_sha256"]
    if new.get("status") == "built" and from_workspace(new, manifest):
        result["built"].append(name)
    result["commitments"][name] = new.get("world_commitment")
    # Rebuild every table and comparison, allowing only build provenance to differ.
    if (new == dict(old, workspace_sha256=manifest) and not from_workspace(old, manifest)
            and new.get("world_commitment") == old.get("world_digest")):
        result["matched"].append(name)


def clean_checkout_complete_cards(out, root, tool, material, plant):
    manifest = clean_workspace(root)
    result = {"workspace_sha256": manifest, "built": [], "matched": [], "commitments": {}}
    for name, file in FILES.items():
        if plant == "requires_snapshot" and name == "shortline-mini":
            # A real input dependency in the second producer, as in BD-0328.
            try:
                (root / "archive/week0_manifest.jsonl").stat()
            except FileNotFoundError as err:
                print(err, file=sys.stderr)
                return 1, dict(result, missing="archive/week0_manifest.jsonl")
        path = out / f"clean_{file}"
        code = build(tool, root, name, path, material)
        if code:
            return code, dict(result, failed=name)
        old, new = read(out / file), read(path)
        observe_rebuild(result, name, old, new)
    return 0, result


def main(args):
    out = Path(os.environ["E2E_RUN_DIR"])
    plant = os.environ.get("E2E_PLANT")
    if args == ["citations"]:
        full, mini = [read(out / file) for file in FILES.values()]
        if plant == "omit_card_citation":
            # Change the input to the cross-card check, preserving the earlier
            # producer artifact and its harness-recorded content address.
            del mini["comparison"]["physical"][PROFILE]
        write(out / "card_citations.json", citations(full, mini, read(out / "balance.json")))
        return 0
    # Read just one copy from the shared pipe. Never buffer a subsequent step's bytes.
    material = os.read(9, 32)
    if len(material) != 32:
        raise ValueError("incomplete evaluator input")
    tool = binary("XTASK_BIN")
    if args == ["rebuild"]:
        root = Path(os.environ["FRR_CLEAN_DIR"]).resolve(strict=True)
        clean = binary("FRR_CLEAN_XTASK_BIN")
        if clean.samefile(tool):
            raise ValueError("clean rebuild needs a separate executable")
        rc, report = clean_checkout_complete_cards(out, root, clean, material, plant)
        write(out / "clean_rebuild.json", report)
        return rc
    name, = args
    return build(tool, ROOT, name, out / FILES[name], material)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
