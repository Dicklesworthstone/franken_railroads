"""Export a local, self-contained rail map from a finished explorer snapshot."""
import argparse
import base64
import gzip
from pathlib import Path
import sqlite3
import sys

from capture import decode, external
from explore import compact, opened, route


def payload(db):
    links = []
    for row in db.execute("SELECT id,attrs,paths FROM lines ORDER BY id"):
        a = decode(row["attrs"], row["id"])
        paths = decode(row["paths"], row["id"])
        owners = [a[f"RROWNER{i}"] for i in range(1, 4) if a.get(f"RROWNER{i}")]
        rights = [a[f"TRKRGHTS{i}"] for i in range(1, 10) if a.get(f"TRKRGHTS{i}")]
        # Keep separate parts and every vertex. Quantize only the display copy.
        geometry = [[round(v * 100000) for p in path for v in p] for path in paths]
        links.append([row["id"], a["STATEAB"], a["NET"], owners, rights, a["SUBDIV"],
                      a.get("YARDNAME"), a["FRFRANODE"], a["TOFRANODE"], a["MILES"], geometry])
    fleet = [dict(r) for r in db.execute("SELECT * FROM equipment ORDER BY respondent,line")]
    return {"links": links, "fleet": fleet, "trace": route(db, 414657, 321401, ["M"])}


def export(db, output):
    template = Path(__file__).with_name("map.html").read_text()
    raw = compact(payload(db)).encode()
    data = base64.b64encode(gzip.compress(raw, compresslevel=5, mtime=0)).decode("ascii")
    if template.count("__SNAPSHOT__") != 1:
        raise ValueError("expected one snapshot slot")
    with output.open("x") as f:
        f.write(template.replace("__SNAPSHOT__", data))
    print(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot", type=external)
    args = parser.parse_args()
    try:
        connection = opened(args.snapshot)
        try:
            export(connection, args.snapshot / "map.html")
        finally:
            connection.close()
    except (ValueError, OSError, sqlite3.Error) as error:
        sys.exit(f"public rail map: {error}")
