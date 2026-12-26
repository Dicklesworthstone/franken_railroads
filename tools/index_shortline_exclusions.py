"""Recreate the *exclusion* set from offline Week-0 NARN captures (BD-0328).

The two content pins select exact local bytes. Neither source supports a
historic moment. This provides no positive evidence or public-network receipt.
No parser or capture store is needed by the Rust build. The sorted 128-bit
SHA-256 prefixes are used only for rejection, so a collision is conservative.
"""

import argparse
import hashlib
import json
from decimal import Decimal, ROUND_HALF_EVEN
from pathlib import Path

LINES = "na001-lines-data"
NODES = "na002-nodes-layer-data"
PINS = {
    LINES: "a12d5f40e2e000eab5e03dbd5d9af5a3f4d5f75ec65ff73e60988fb0b9b95c73",
    NODES: "0e0563cca0e6d67017df89a85ed1dc14542b1cbca815beb1ea11f56eef69fbab",
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def verified(archive):
    records = {}
    with (archive / "week0_manifest.jsonl").open("rb") as manifest:
        for line in manifest:
            row = json.loads(line)
            key = row["target_id"]
            if key in PINS and sha(line) == PINS[key]:
                if key in records or row["disposition"] != "CapturedUnpinned":
                    raise ValueError(f"ambiguous capture {key}")
                records[key] = row
    if records.keys() != PINS.keys():
        raise ValueError("missing exact Week-0 denial reference")
    return records


def features(archive, row):
    def read(blob):
        data = (archive / "store/open/raw" / blob["sha256"]).read_bytes()
        if len(data) != blob["bytes"] or sha(data) != blob["sha256"]:
            raise ValueError(f"bad capture {blob['sha256']}")
        return json.loads(data, parse_float=Decimal)

    metadata, inventory, *pages = row["blobs"]
    read(metadata)
    ids = read(inventory)["objectIds"]
    remaining = set(ids)
    if len(remaining) != len(ids) or len(ids) != row["upstream"]["ArcGis"]["object_ids"]:
        raise ValueError("unexpected object count")
    for page in pages:
        layer = read(page)
        if layer["spatialReference"]["wkid"] != 4326:
            raise ValueError("unexpected coordinate system")
        for item in layer["features"]:
            attrs = item["attributes"]
            remaining.remove(attrs["OBJECTID"])
            yield attrs, item["geometry"]
    if remaining:
        raise ValueError("missing features")


def rounded(number):
    return int((Decimal(number) * 10000).to_integral_value(rounding=ROUND_HALF_EVEN))


def build(archive):
    rows = verified(archive)
    entries = set()

    def add(kind, value):
        raw = f"frr.gen.exclusion.v1\0{kind}\0{value}".encode()
        entries.add(hashlib.sha256(raw).digest()[:16])

    # Undirected node bigrams also detect inverted copies of a real path.
    labels = ["DIVISION", "SUBDIV", "BRANCH", "YARDNAME", "PASSNGR"]
    marks = [f"RROWNER{i}" for i in range(1, 4)] + [f"TRKRGHTS{i}" for i in range(1, 10)]
    for attrs, _ in features(archive, rows[LINES]):
        a, b = sorted((attrs["FRFRANODE"], attrs["TOFRANODE"]))
        add("adjacency", f"{a}/{b}")
        for field in labels + marks:
            value = str(attrs[field] or "").strip()
            if value:
                add("name", value.upper())
    for _, point in features(archive, rows[NODES]):
        add("coordinate", f"{rounded(point['x'])}/{rounded(point['y'])}")
    return b"".join(sorted(entries))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("index", type=Path)
    parser.add_argument("--create", action="store_true", help="write a new, absent destination")
    args = parser.parse_args()
    index = build(args.archive)
    if args.create:
        with args.index.open("xb") as out:
            out.write(index)
    elif args.index.read_bytes() != index:
        raise SystemExit("exclusion index does not match the pinned captures")
    print(f"CapturedUnpinned: {len(index) // 16} exclusions, sha256 {sha(index)}")
