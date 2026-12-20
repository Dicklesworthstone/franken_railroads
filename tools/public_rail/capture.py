"""Offline mirror and integrity checks for the two archived NARN layers."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import sys

USB = Path("/Volumes/USBNVME16TB")
LINES = "na001-lines-data"
NODES = "na002-nodes-layer-data"
# Pin the actual Week-0 manifest rows, including the ordered page digests.
# Neither source server supported a historic moment shared across the layers.
ROWS = {
    LINES: "30459c37f59a91290b78edaf3be1ed006d45d74e7dd786839647793baa2f6461",
    NODES: "b7becd43586892ff64a93a2e63c82d3e3c570cee80bd29b4637c9e0eacaed0ec",
}


def external(path):
    root = Path(path).resolve(strict=True)
    if (not USB.is_mount() or not root.is_dir()
            or not root.is_relative_to(USB / "franken_railroads")
            or root.stat().st_dev != USB.stat().st_dev):
        raise ValueError(f"expected mounted {USB}/franken_railroads directory")
    return root


def verified(path, digest, size=None):
    data = path.read_bytes()
    if size is not None and len(data) != size:
        raise ValueError(f"{path}: expected {size} bytes, got {len(data)}")
    if sha256(data).hexdigest() != digest:
        raise ValueError(f"{path}: SHA-256 mismatch")
    return data


def decode(data, source):
    try:
        return json.loads(data)
    except (ValueError, UnicodeError) as error:
        raise ValueError(f"{source}: invalid JSON: {error}") from error


def layers(manifest):
    selected = {}
    with manifest.open("rb") as source:
        for number, raw in enumerate(source, 1):
            row = decode(raw, f"{manifest} line {number}")
            key = row["target_id"]
            if key in ROWS:
                if key in selected or sha256(raw.rstrip(b"\n")).hexdigest() != ROWS[key]:
                    raise ValueError(f"duplicate or altered source row {key}")
                selected[key] = (raw, row)
    if selected.keys() != ROWS.keys():
        raise ValueError(f"missing layers {ROWS.keys() - selected.keys()}")
    return selected


def mirror(archive, root):
    selected = layers(archive / "week0_manifest.jsonl")
    output = root / "narn"
    output.mkdir(exist_ok=True)
    external(output)
    for _, row in selected.values():
        for item in row["blobs"]:
            key = item["sha256"]
            path = output / key
            if not path.exists():
                data = verified(archive / "store/open/raw" / key, key, item["bytes"])
                with path.open("xb") as target:
                    target.write(data)
            verified(path, key, item["bytes"])
        print(row["target_id"], len(row["blobs"]), "files verified")
    index = output / "sources.jsonl"
    if not index.exists():
        with index.open("xb") as target:
            target.writelines(selected[k][0] for k in ROWS)
    layers(index)


def members(ids, pages):
    remaining = set(ids)
    if len(remaining) != len(ids):
        raise ValueError("duplicate OBJECTID in enumeration")
    for key, page in pages:
        if page["spatialReference"]["wkid"] != 4326 or page.get("exceededTransferLimit"):
            raise ValueError(f"{key}: invalid CRS or truncated page")
        for feature in page["features"]:
            oid = feature["attributes"]["OBJECTID"]
            if oid not in remaining:
                raise ValueError(f"{key}: repeated or unexpected OBJECTID {oid}")
            remaining.remove(oid)
            yield key, feature
    if remaining:
        raise ValueError(f"{len(remaining)} missing objects, first OBJECTID {min(remaining)}")


def features(folder, row):
    def read(item):
        digest = item["sha256"]
        return decode(verified(folder / digest, digest, item["bytes"]), digest)

    metadata, roster, *pages = row["blobs"]
    version = row["upstream"]["ArcGis"]
    edit = read(metadata)["editingInfo"]["dataLastEditDate"]
    listing = read(roster)
    if (edit != version["data_last_edit_before"] or edit != version["data_last_edit_after"]
            or listing["objectIdFieldName"] != "OBJECTID"
            or len(listing["objectIds"]) != version["object_ids"]):
        raise ValueError(f"{row['target_id']}: inconsistent source enumeration")
    yield from members(listing["objectIds"], ((p["sha256"], read(p)) for p in pages))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", required=True, type=external)
    parser.add_argument("--archive", type=Path, default=Path("archive"))
    try:
        args = parser.parse_args()
        mirror(args.archive, args.root)
    except (KeyError, OSError, ValueError) as error:
        sys.exit(f"public rail capture: {error}")
