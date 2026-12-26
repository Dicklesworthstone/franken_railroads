"""BD-0100.1 case 10. Apply the BDX-0011 scanner to the yard leaf alone."""
from pathlib import Path
import runpy


ROOT = Path(__file__).resolve().parents[3]
SRC = ROOT / "crates/frr-yard/src"
SCAN = runpy.run_path(str(ROOT / "tools/plan-check/plan_check.py"))
NAMES = {"TrackEnd", "TrackId", "BlockId", "LeadId", "YardId"}


def declarations(path):
    inherited = {}
    for owner in reversed(list(SCAN["_enclosing_modules"](str(SRC), str(path)))):
        text = Path(owner).read_text(encoding="utf-8")
        inherited.update(SCAN["_declaring_macros"](SCAN["_rust_blanked"](text)))
    for name, line, _ in SCAN["rust_declarations"](path.read_text(encoding="utf-8"), inherited):
        if name in NAMES:
            yield f"{path.relative_to(ROOT)}:{line} declares {name}"


def main():
    shared = set(SCAN["IDS_SHARED_SCALARS"])
    for _, names in SCAN["SERVICE_KEY_HOMES"]:
        shared.update(names)
    if NAMES - shared:
        raise ValueError(f"shared yard keys no longer checked: {sorted(NAMES - shared)}")
    files = sorted(SRC.rglob("*.rs"))
    if SRC / "lib.rs" not in files:
        raise FileNotFoundError(SRC / "lib.rs")
    hits = [hit for path in files for hit in declarations(path)]
    if hits:
        raise ValueError("\n".join(hits))
    control = "pub enum TrackEnd { A, B }\n" + "".join(
        f"pub struct {name}(u32);\n" for name in sorted(NAMES - {"TrackEnd"})
    )
    if {name for name, _, _ in SCAN["rust_declarations"](control)} != NAMES:
        raise ValueError("declaration control failed")
    macros = SCAN["_declaring_macros"]("macro_rules! key { ($n:ident) => { pub struct $n(u32); } }")
    if SCAN["rust_declarations"]("key!(TrackId);", macros) != [("TrackId", 1, "macro")]:
        raise ValueError("inherited TrackId declaration escaped the scanner")
    print(f"BDX-0011: {len(files)} yard files, no local shared keys, 5 direct controls and 1 inherited macro")


if __name__ == "__main__":
    main()
