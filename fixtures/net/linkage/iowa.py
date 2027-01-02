"""Extract BD-0041.6 inputs from the local Week-0 archive, or verify existing ones.

The two NARN JSONL records are the selected ID list and a page of original
feature objects. Keep every Iowa line and every referenced node. Form 71
retains the layout and the fields needed for crossing identity and location.
Other fields, including contacts, are blank. These regional extracts have
fixture custody only. No retrieval or release admission occurs here.

Run with --create to write absent fixtures. Existing files are only read.
"""

import argparse
import csv
import gzip
import hashlib
import io
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
ARCHIVE = ROOT / "archive"
PINS = {
    "na001-lines-data": "30459c37f59a91290b78edaf3be1ed006d45d74e7dd786839647793baa2f6461",
    "na002-nodes-layer-data": "b7becd43586892ff64a93a2e63c82d3e3c570cee80bd29b4637c9e0eacaed0ec",
    "us021-m2f8-22s6-data": "83d54ab981b77d4826153e080650e60fd3ed69b4783249f7bfd3ea458a597b40",
}


def require(condition, why):
    if not condition:
        raise ValueError(why)


def members():
    found = {}
    for raw in (ARCHIVE / "week0_manifest.jsonl").read_bytes().splitlines():
        entry = json.loads(raw)
        key = entry["target_id"]
        if key in PINS:
            require(key not in found and hashlib.sha256(raw).hexdigest() == PINS[key], key)
            found[key] = entry["blobs"]
    require(found.keys() == PINS.keys(), "incomplete source inventory")
    return found


def path_for(blob):
    return ARCHIVE / "store/open/raw" / blob["sha256"]


def read(blob):
    data = path_for(blob).read_bytes()
    require(len(data) == blob["bytes"] and hashlib.sha256(data).hexdigest() == blob["sha256"],
            blob["sha256"])
    return data


def layer(blobs, source, field, keys):
    original = ROOT / "fixtures/ingest" / source / "1.0/layer.json"
    require(read(blobs[0]) == original.read_bytes(), source)
    ids = json.loads(read(blobs[1]))["objectIds"]
    pending = set(ids)
    require(len(ids) == len(pending), "duplicate advertised object")
    decoder = json.JSONDecoder()
    selected = {}
    header = None
    for blob in blobs[2:]:
        page = read(blob).decode("utf-8")
        start = page.index('"features":[') + len('"features":[')
        if header is None:
            header = page[:start]
        require(page[:start] == header and page.endswith("]}"), "inconsistent page layout")
        while start < len(page) - 2:
            feature, end = decoder.raw_decode(page, start)
            a = feature["attributes"]
            oid = a["OBJECTID"]
            pending.remove(oid)
            if a[field] in keys:
                selected[oid] = page[start:end]
            elif source == "SRC-NA-001":
                require(a["STATEAB"] != "IA", "Iowa arc missing from A-NET-1")
            require(page[end] in ",]", "malformed page")
            start = end + 1
    require(not pending and len(selected) == len(keys), "incomplete selection")
    order = sorted(selected)
    features = [selected[k] for k in order]
    require({json.loads(f)["attributes"][field] for f in features} == keys, "native key drift")
    roster = json.dumps({"objectIdFieldName": "OBJECTID", "objectIds": order}, separators=(",", ":"))
    return (roster + "\n" + header + ",".join(features) + "]}\n").encode()


def crossings(blob):
    keep = {
        "Crossing ID", "Reporting Agency Type", "Reporting Agency Code", "Railroad Code",
        "Separate Track", "Same Track", "Reason Description", "Revision Date",
        "State Code", "Crossing Type Code", "Crossing Position Code", "Longitude", "Latitude",
    }
    path = path_for(blob)
    with path.open("rb") as f:
        require(hashlib.file_digest(f, "sha256").hexdigest() == blob["sha256"], "Form 71")
    with path.open(encoding="utf-8", newline="") as f:
        header = f.readline().rstrip("\r\n")
        contract = ROOT / "crates/frr-ingest/src/form71_header_1_0.csv"
        require(header == contract.read_text().rstrip("\r\n"), "Form 71 layout drift")
        fields = [c.strip() for c in next(csv.reader([header]))]
        indices = [fields.index(k) for k in keep]
        state = fields.index("State Code")
        output = io.StringIO()
        output.write(header + "\n")
        writer = csv.writer(output, lineterminator="\n")
        count = 0
        for row in csv.reader(f):
            if row[state] == "19":
                require(len(row) == len(fields), "short Iowa row")
                reduced = [""] * len(fields)
                for i in indices:
                    reduced[i] = row[i]
                writer.writerow(reduced)
                count += 1
        require(count == 15281, "Iowa Form 71 count")
        return output.getvalue().encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--create", action="store_true")
    args = parser.parse_args()
    blobs = members()
    with (HERE.parent / "A-NET-1/iowa.csv").open() as census:
        arcs = list(csv.DictReader(census))
    lines = {int(a["arc"]) for a in arcs}
    nodes = {int(a[side]) for a in arcs for side in ("from", "to")}
    require(len(arcs) == len(lines) == 4797 and len(nodes) == 3868, "Iowa frame")
    inputs = {
        "lines.jsonl": layer(blobs["na001-lines-data"], "SRC-NA-001", "FRAARCID", lines),
        "nodes.jsonl": layer(blobs["na002-nodes-layer-data"], "SRC-NA-002", "FRANODEID", nodes),
        "crossings.csv": crossings(blobs["us021-m2f8-22s6-data"][1]),
    }
    for kind, data in inputs.items():
        path = HERE / f"iowa-{kind}.gz"
        if args.create and not path.exists():
            with path.open("xb") as f:
                f.write(gzip.compress(data, compresslevel=6, mtime=0))
        require(gzip.decompress(path.read_bytes()) == data, f"changed {path.name}")
        print(path.name, len(data), hashlib.sha256(data).hexdigest())


if __name__ == "__main__":
    main()
