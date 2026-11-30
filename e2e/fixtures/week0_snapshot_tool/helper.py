"""BD-0007.2 e2e helpers (run with python3 -I).

    helper.py free-port
    helper.py fixture-rows <port> <dead-port> <rows.toml> <listing.html>
    helper.py merge <out.json> key=<json-file> | key=@jsonl:<file> | key=@last:<jsonl> | key=@exists:<path> ...
    helper.py requests <log.jsonl> <path> <out.json>
    helper.py chain <manifest.jsonl> <out.json>
    helper.py flip <manifest.jsonl> <store-root>

`merge` writes null for a source that is missing or not JSON, so a broken
step surfaces as a predicate fault, never as a pass. `chain` re-derives the
hash links independently of frr-archive: each row's `prev` must be
"sha256:" + sha256 of the previous line's bytes, and each line must equal its
sorted-key compact JSON re-serialization.
"""

import hashlib
import json
import os
import socket
import sys

GENESIS = "sha256:" + "0" * 64


def load_json(path):
    try:
        with open(path) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def load_jsonl(path):
    try:
        with open(path) as f:
            return [json.loads(line) for line in f if line.strip()]
    except (OSError, ValueError):
        return None


def free_port():
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    print(port)


def fixture_rows(port, dead, rows_path, listing_path):
    base, gone = f"http://127.0.0.1:{port}", f"http://127.0.0.1:{dead}"
    rows = [
        ("fx-a", "SRC-US-041", "Data", "EP 724 fixture workbook", f"{base}/a.xlsx"),
        ("fx-b", "SRC-US-041", "Data", "EP 724 fixture CSV", f"{base}/b.csv"),
        ("fx-c", "SRC-US-041", "Documentation", "EP 724 fixture methodology", f"{base}/c.pdf"),
        ("fx-blocked", "SRC-US-041", "Data", "EP 724 fixture behind an access control", f"{base}/blocked.xlsx"),
        ("fx-gone", "SRC-US-041", "Data", "EP 724 fixture that cannot be reached", f"{gone}/gone.xlsx"),
    ]
    out = []
    for tid, src, role, title, endpoint in rows:
        out.append(
            "[[target]]\n"
            f'target_id = "{tid}"\nsrc = "{src}"\nclass = "Ep724Workbook"\nrole = "{role}"\n'
            f'expected_title = "{title}"\nendpoint = "{endpoint}"\n'
            f'expected_support = "fixture: weekly dwell by railroad, weeks ending 2026-11-07 to 2026-11-21"\n'
            'listing_evidence = "e2e fixture listing#sha256:fixture"\nprovisional = false\n\n'
            '[target.method]\nkind = "HttpFile"\n'
        )
    with open(rows_path, "w") as f:
        f.write("\n".join(out))
    anchors = "".join(f'<a href="{e}">{t} (listed)</a>\n' for _, _, _, t, e in rows)
    with open(listing_path, "w") as f:
        f.write(f"<html><body>\n{anchors}</body></html>\n")


def merge(out, specs):
    obj = {}
    for spec in specs:
        key, _, src = spec.partition("=")
        if src.startswith("@jsonl:"):
            obj[key] = load_jsonl(src[7:])
        elif src.startswith("@last:"):
            rows = load_jsonl(src[6:])
            obj[key] = rows[-1] if rows else None
        elif src.startswith("@exists:"):
            obj[key] = os.path.isfile(src[8:])
        else:
            obj[key] = load_json(src)
    with open(out, "w") as f:
        json.dump(obj, f, indent=1, sort_keys=True)
        f.write("\n")


def requests(log, path, out):
    seen = [r for r in (load_jsonl(log) or []) if r.get("path") == path]
    with open(out, "w") as f:
        json.dump({"count": len(seen), "user_agents": [r.get("user_agent") for r in seen]}, f)


def chain(manifest, out):
    with open(manifest, "rb") as f:
        lines = [line.rstrip(b"\n") for line in f if line.strip()]
    prev, links_ok, canonical, first_bad = GENESIS, True, True, None
    for i, line in enumerate(lines, 1):
        row = json.loads(line)
        if row.get("prev") != prev and first_bad is None:
            links_ok, first_bad = False, i
        recanon = json.dumps(row, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()
        canonical = canonical and recanon == line
        prev = "sha256:" + hashlib.sha256(line).hexdigest()
    with open(out, "w") as f:
        json.dump({"rows": len(lines), "links_ok": links_ok, "lines_canonical": canonical,
                   "first_bad_line": first_bad, "head": prev}, f)


def flip(manifest, store):
    rows = load_jsonl(manifest) or []
    blob = next(b["sha256"] for r in rows for b in r.get("blobs", []))
    path = os.path.join(store, "store", "open", "raw", blob)
    with open(path, "r+b") as f:
        first = f.read(1)
        f.seek(0)
        f.write(bytes([first[0] ^ 0xFF]))
    print(f"E2E_PLANT=flip_blob_byte: flipped byte 0 of {path}", file=sys.stderr)


def main(argv):
    cmd, args = argv[1], argv[2:]
    if cmd == "free-port":
        free_port()
    elif cmd == "fixture-rows":
        fixture_rows(*args)
    elif cmd == "merge":
        merge(args[0], args[1:])
    elif cmd == "requests":
        requests(*args)
    elif cmd == "chain":
        chain(*args)
    elif cmd == "flip":
        flip(*args)
    else:
        print(f"unknown helper command {cmd}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
