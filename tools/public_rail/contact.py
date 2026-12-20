"""Stage an offline FrankenSim probe in a fresh directory, or read its output."""
import argparse
import json
import math
from pathlib import Path
import subprocess

REV = "12ff9346957c8e31bee7763d2f09ff585e01c3c6"
HERE = Path(__file__).resolve().parent


def stage(upstream, destination):
    def git(*args):
        return subprocess.check_output(["git", "-C", str(upstream), *args], timeout=60)

    # Use only the pinned leaves, including fs-math's real deterministic math.
    # Never depend on upstream's live working files or edit its workspace.
    destination.mkdir()
    package = destination / "crates" / "rail-contact"
    math_src = destination / "upstream" / "fs-math" / "src"
    inputs = {"LICENSE": destination / "LICENSE"}
    for f in git("ls-tree", "-r", "--name-only", REV, "crates/fs-math/src").decode().splitlines():
        inputs[f] = math_src / Path(f).relative_to("crates/fs-math/src")
    for f in ("partial_slip.rs", "partial_slip/coefficients.rs"):
        inputs["crates/fs-tribo/src/" + f] = package / "src" / f
    for source, out in inputs.items():
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(git("show", REV + ":" + source))
    (package / "src/main.rs").write_bytes((HERE / "contact.rs").read_bytes())
    (destination / "Cargo.toml").write_text(
        '[workspace]\nresolver = "2"\nmembers = ["crates/rail-contact"]\nexclude = ["upstream"]\n'
        '[workspace.dependencies]\nfs-math = { path = "upstream/fs-math" }\n'
        '[workspace.lints.rust]\nunsafe_code = "forbid"\n')
    (package / "Cargo.toml").write_text(
        '[package]\nname = "rail-contact"\nversion = "0.1.0"\nedition = "2024"\n'
        'license-file = "../../LICENSE"\n[lints]\nworkspace = true\n'
        '[dependencies]\nfs-math.workspace = true\n')
    # fs-math is an external dependency with its own x86 CPU feature
    # dispatch. Preserve its upstream lint policy and omit its dev-only deps.
    root = git("show", REV + ":Cargo.toml").decode()
    manifest = git("show", REV + ":crates/fs-math/Cargo.toml").decode()
    (math_src.parent / "Cargo.toml").write_text(
        manifest.split("[dev-dependencies]")[0] + "[lints]\nworkspace = true\n")
    external = destination / "upstream"
    (external / "LICENSE").write_bytes((destination / "LICENSE").read_bytes())
    (external / "Cargo.toml").write_text(
        '[workspace]\nresolver = "2"\nmembers = ["fs-math"]\n' +
        "".join(f"[{section}]" + root.split(f"[{section}]")[1].split("\n[")[0] + "\n"
                for section in ["workspace.package", "workspace.lints.rust"]))
    (destination / "Cargo.lock").write_text(
        'version = 4\n\n[[package]]\nname = "fs-math"\nversion = "0.0.1"\n\n'
        '[[package]]\nname = "rail-contact"\nversion = "0.1.0"\ndependencies = [\n "fs-math",\n]\n')
    (destination / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.100.0"\n')


def extract(log):
    text = log.read_text()
    if "test result: ok. 1 passed; 0 failed;" not in text:
        raise ValueError("Need a successful isolated contact test")
    lines = [line.split("FRR_CONTACT ", 1)[1] for line in text.splitlines()
             if "FRR_CONTACT " in line]
    line, = lines
    model, hard, weak_limit, hard_limit, rows = line.split()
    if model != "fs-tribo/two-region-iwan-frame-transport-v3":
        raise ValueError("Unexpected contact model")
    try:
        samples = json.loads(rows)
    except json.JSONDecodeError as error:
        raise ValueError("Malformed contact samples") from error
    result = dict(revision=REV, model=model, hard=float(hard),
                  limits=[float(weak_limit), float(hard_limit)],
                  columns=["increment_um", "normal_kN", "force_N", "stored_J", "heat_J",
                           "numerical_loss_J"], samples=samples)
    if (not 0 < result["hard"] < 1 or not 0 < result["limits"][0] < 1 < result["limits"][1]
            or len(result["samples"]) != 15
            or any(len(row) != 6 or not all(map(math.isfinite, row)) for row in result["samples"])):
        raise ValueError("Incomplete contact reduction")
    print(json.dumps(result, indent=2, allow_nan=False))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream", type=Path, default=HERE.parents[2] / "frankensim")
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--stage", type=Path)
    action.add_argument("--extract", type=Path)
    args = parser.parse_args()
    if args.stage:
        stage(args.upstream, args.stage)
    else:
        extract(args.extract)
