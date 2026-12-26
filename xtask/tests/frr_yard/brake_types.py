"""BD-0100.2 case 20. Use the BDX-0011 scanner, including inherited macros."""
from functools import cache
from pathlib import Path
import runpy
import tomllib


ROOT = Path(__file__).resolve().parents[3]
SCAN = runpy.run_path(str(ROOT / "tools/plan-check/plan_check.py"))
NAMES = {
    "TestedScope", "TestResult", "BrakeTestRecord", "BrakeTestKind",
    "BrakeReadiness", "Discharge",
}
OWNER = "crates/frr-yard/src/brake.rs"
PLANT = "crates/frr-kernel/src/duplicate_readiness.rs"


@cache
def macros(path):
    return SCAN["_declaring_macros"](SCAN["_rust_blanked"](Path(path).read_text(encoding="utf-8")))


def declarations(src, path, text):
    inherited = {}
    for parent in reversed(list(SCAN["_enclosing_modules"](str(src), str(path)))):
        inherited.update(macros(parent))
    for name, line, _ in SCAN["rust_declarations"](text, inherited):
        if name in NAMES:
            yield name, str(path.relative_to(ROOT)), line


def violations(hits):
    result = []
    for name in sorted(NAMES):
        owners = [(path, line) for found, path, line in hits if found == name]
        if [path for path, _ in owners] != [OWNER]:
            result.append(f"{name}: " + ", ".join(f"{p}:{n}" for p, n in owners))
    return result


def main():
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    hits = []
    count = 0
    for pattern in workspace["members"]:
        dirs = sorted(ROOT.glob(pattern))
        if not dirs:
            raise ValueError(f"missing member {pattern}")
        for member in dirs:
            src = member / "src"
            files = sorted(src.rglob("*.rs"))
            if not files:
                raise ValueError(f"empty source tree {src}")
            for path in files:
                count += 1
                text = path.read_text(encoding="utf-8")
                if any(name in text for name in NAMES):
                    hits.extend(declarations(src, path, text))
    errors = violations(hits)
    if errors:
        raise ValueError("\n".join(errors))
    # Add one source in memory to the same scan. Never modify the live kernel.
    kernel = ROOT / "crates/frr-kernel/src"
    if not kernel.is_dir():
        raise ValueError("missing kernel")
    hits.extend(declarations(kernel, ROOT / PLANT, "pub struct BrakeReadiness;\n"))
    errors = violations(hits)
    if len(errors) != 1 or OWNER not in errors[0] or PLANT not in errors[0]:
        raise ValueError(f"duplicate readiness did not name both declarations: {errors}")
    print(f"BDX-0011: {len(NAMES)} single owners across {count} files. Rejected {errors[0]}")


if __name__ == "__main__":
    main()
