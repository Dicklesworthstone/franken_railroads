"""Build or query the offline STB EP 724 and Part 1251 time series."""
import argparse
import csv
from datetime import date, timedelta
from decimal import Decimal, InvalidOperation
from hashlib import sha256
from io import BytesIO, StringIO
from pathlib import Path
import sqlite3
import sys
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from capture import decode, external, verified
from explore import compact

PINS = {
    "ep724.xlsx": "aeee83416fd826ce413fbcbcdc25837c551cb787863a1d215ac8e0b2b716c307",
    "1251.csv": "be9d26ca8e6bdae876baa8e5c52a23ecae879ca3546312fef370c73b0bfbcfd3",
}
UNITS = {1: "mph", 2: "hours", 3: "cars", 4: "hours", 5: "trains/day", 6: "cars",
         7: "cars", 8: "count", 9: "reported loadings", 10: "turns/month", 11: "carloads"}
CHICAGO = {1: "cars", 2: "trains/day", 3: "cars", 4: "hours", 5: "cars", 6: "cars",
           7: "events", 8: "hours"}
SCHEMA = """
CREATE TABLE source(name TEXT PRIMARY KEY, url TEXT, captured_ms INTEGER, sha256 TEXT);
CREATE TABLE series(rownum INTEGER PRIMARY KEY, reporter TEXT, category INTEGER,
                    subcategory TEXT, measure TEXT, variable TEXT, detail TEXT, unit TEXT);
CREATE TABLE weeks(col TEXT PRIMARY KEY, week TEXT UNIQUE);
CREATE TABLE readings(rownum INTEGER, col TEXT, value REAL, raw TEXT,
                      PRIMARY KEY(rownum,col)) WITHOUT ROWID;
CREATE VIEW service AS SELECT s.*,w.week,r.col||s.rownum AS cell,r.value,r.raw
    FROM readings r JOIN series s USING(rownum) JOIN weeks w USING(col);
CREATE TABLE local_service(pk INTEGER PRIMARY KEY, reporter TEXT, area TEXT, measure TEXT,
    start TEXT, end TEXT, amended INTEGER, fraction REAL, raw TEXT,
    UNIQUE(reporter,area,measure,end));
"""


def mirror(folder, archive):
    """Reproduce a captured input pair without a network request or a new edition."""
    names = {pin: name for name, pin in PINS.items()}
    with (archive / "week0_manifest.jsonl").open("rb") as manifest:
        for line in manifest:
            pin = sha256(line.rstrip(b"\n")).hexdigest()
            if pin not in names:
                continue
            name = names.pop(pin)
            blob, = decode(line, name)["blobs"]
            payload = verified(archive/"store/open/raw"/blob["sha256"], blob["sha256"], blob["bytes"])
            for path, data in ((folder/name, payload), (folder/(name+".source.json"), line)):
                if not path.exists():
                    with path.open("xb") as out:
                        out.write(data)
                if path.read_bytes() != data:
                    raise ValueError(f"unexpected bytes at {path}")
    if names:
        raise ValueError(f"missing archived editions: {list(names.values())}")


def source(folder, name, db):
    raw = (folder / (name + ".source.json")).read_bytes().rstrip(b"\n")
    if sha256(raw).hexdigest() != PINS[name]:
        raise ValueError(f"{name}: source row changed")
    row = decode(raw, name)
    blob, = row["blobs"]
    data = verified(folder / name, blob["sha256"], blob["bytes"])
    db.execute("INSERT INTO source VALUES(?,?,?,?)",
               (name, row["endpoint"], row["retrieved_at"], blob["sha256"]))
    return data


def workbook(data):
    with ZipFile(BytesIO(data)) as book:
        strings = ["".join(t.text or "" for t in s.findall(".//{*}t"))
                   for s in ET.fromstring(book.read("xl/sharedStrings.xml"))]
        with book.open("xl/worksheets/sheet1.xml") as stream:
            for _, row in ET.iterparse(stream):
                if not row.tag.endswith("}row"):
                    continue
                cells = {}
                for cell in row.findall("{*}c"):
                    name = cell.attrib["r"].rstrip("0123456789")
                    value = cell.findtext("{*}v")
                    if value is not None:
                        if name in cells:
                            raise ValueError(f"duplicate cell {cell.attrib['r']}")
                        cells[name] = strings[int(value)] if cell.get("t") == "s" else value
                yield int(row.attrib["r"]), cells
                row.clear()


def numeric(raw):
    # Retain nonnumeric source tokens verbatim and keep their numeric value null.
    if raw is None or not raw.strip():
        return None
    try:
        n = Decimal(raw)
    except InvalidOperation:
        return None
    return float(n) if n.is_finite() else None


def calendar(header):
    keys = list(header)
    if keys[:6] != list("ABCDEF") or len(keys) <= 6:
        raise ValueError("unexpected EP724 header")
    weeks = {}
    previous = None
    for col in keys[6:]:
        current = date(1899, 12, 30) + timedelta(days=int(header[col]))
        if previous is not None and current - previous != timedelta(days=7):
            raise ValueError(f"nonweekly or duplicated date in {col}")
        weeks[col] = current.isoformat()
        previous = current
    return weeks


def ingest(db, rows):
    number, header = next(rows)
    if number != 1:
        raise ValueError("missing date header")
    weeks = calendar(header)
    db.executemany("INSERT INTO weeks VALUES(?,?)", weeks.items())
    for rownum, r in rows:
        reporter, category = r["A"], int(r["B"])
        units = CHICAGO if reporter == "Chicago" else UNITS
        db.execute("INSERT INTO series VALUES(?,?,?,?,?,?,?,?)",
                   (rownum, reporter, category, r.get("C"), r["D"], r.get("E"), r.get("F"), units[category]))
        db.executemany("INSERT INTO readings VALUES(?,?,?,?)",
                       [(rownum, col, numeric(r.get(col)), r.get(col)) for col in weeks])


def ingest_local(db, rows):
    for r in rows:
        start = date.fromisoformat(r["report_period_start_date"])
        end = date.fromisoformat(r["report_period_end_date"])
        raw = r["fact_value"]
        n = numeric(raw)
        if (n is None or not 0 <= n <= 1 or r["measure_scale"] != "1"
                or r["report_amended_boolean"] not in ("0", "1")
                or end-start != timedelta(days=6)):
            raise ValueError(f"invalid 1251 row {r['pk_compilation_line_number']}")
        db.execute("INSERT INTO local_service VALUES(?,?,?,?,?,?,?,?,?)",
                   (int(r["pk_compilation_line_number"]), r["railroad_aar_reporting_mark"],
                    r["sub_measure"], r["measure_name_abbreviation"], start.isoformat(), end.isoformat(),
                    int(r["report_amended_boolean"]), n, raw))


def build(folder):
    output = folder / "service.sqlite"
    if output.exists():
        raise ValueError(f"{output} already exists")
    db = sqlite3.connect(":memory:")
    db.execute("PRAGMA temp_store=MEMORY")
    db.executescript(SCHEMA)
    ingest(db, workbook(source(folder, "ep724.xlsx", db)))
    ingest_local(db, csv.DictReader(StringIO(source(folder, "1251.csv", db).decode())))
    db.commit()
    counts = db.execute("SELECT count(*),count(value),count(raw) FROM readings").fetchone()
    local = db.execute("SELECT count(*) FROM local_service").fetchone()[0]
    if counts[0] != 3838 * 505 or local != 1113:
        raise ValueError("incomplete source inventory")
    # SQLite serialize finishes in memory. A truncated write must not be published.
    data = db.serialize()
    partial = folder / "service.building"
    with partial.open("xb") as destination:
        destination.write(data)
    if partial.read_bytes() != data:
        raise ValueError("USB readback mismatch")
    partial.rename(output)
    db.close()
    return dict(ep724_slots=counts[0], numeric=counts[1], explicit_tokens=counts[2], part1251=local)


def opened(folder):
    path = external(folder) / "service.sqlite"
    db = sqlite3.connect(path.as_uri()+"?mode=ro&immutable=1", uri=True)
    db.row_factory = sqlite3.Row
    db.execute("PRAGMA temp_store=MEMORY")
    db.execute("PRAGMA mmap_size=536870912")
    return db


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=external)
    actions = parser.add_subparsers(dest="command", required=True)
    actions.add_parser("mirror").add_argument("archive", type=Path)
    actions.add_parser("build")
    actions.add_parser("catalog").add_argument("reporter")
    actions.add_parser("series").add_argument("row", type=int)
    actions.add_parser("local").add_argument("reporter")
    args = parser.parse_args()
    if args.command == "mirror":
        mirror(args.folder, args.archive)
        return
    if args.command == "build":
        print(compact(build(args.folder)))
        return
    db = opened(args.folder)
    if args.command == "catalog":
        rows = db.execute("SELECT * FROM series WHERE reporter=? ORDER BY rownum", (args.reporter,))
    elif args.command == "series":
        rows = db.execute("SELECT * FROM service WHERE rownum=? ORDER BY week", (args.row,))
    else:
        rows = db.execute("SELECT * FROM local_service WHERE reporter=? ORDER BY end,pk", (args.reporter,))
    output = [dict(r) for r in rows]
    if not output:
        raise ValueError("no matching reported series")
    print(compact(dict(sources=[dict(r) for r in db.execute("SELECT * FROM source ORDER BY name")],
                       rows=output)))
    db.close()


if __name__ == "__main__":
    try:
        main()
    except (OSError, KeyError, ValueError, sqlite3.Error) as exc:
        sys.exit(f"STB service: {exc}")
