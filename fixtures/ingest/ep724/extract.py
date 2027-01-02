"""Reproduce the BD-0033 fixtures from local Week-0 captures without fetching.

The default checks bytes. --create only writes absent files. Select by filing
calendar and reporter before looking at any figures. This is a four-filing
window, not a measure of the quality or completeness of the archive.
"""
import csv
import datetime as dt
import hashlib
import io
import json
from pathlib import Path
import struct
import subprocess
import sys
import xml.etree.ElementTree as xml
import zipfile

HERE = Path(__file__).resolve().parent
ARCHIVE = HERE.parents[2] / "archive"
FILINGS = [dt.date(2026, 10, 28) + dt.timedelta(weeks=i) for i in range(4)]
STARTS = {(day - dt.timedelta(days=11)).isoformat() for day in FILINGS}
SUBMITTED = {day.strftime("%m/%d/%Y") for day in FILINGS}
BOOK = "7578938575e690c23991d0a7ff1b8ab8756da9865cc36110de091ab525578e29"


def workbook(raw):
    # Retain all label columns, all BNSF series and all four filing columns.
    # Keep each original cell's type, exact cached lexeme and string index.
    # Re-index rows/columns to a contiguous sheet. No formula recalculation.
    main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
    xml.register_namespace("", main)
    sheet = xml.Element(f"{{{main}}}worksheet")
    data = xml.SubElement(sheet, f"{{{main}}}sheetData")
    out = io.BytesIO()
    with zipfile.ZipFile(io.BytesIO(raw)) as src, zipfile.ZipFile(out, "w") as dst:
        strings = ["".join(s.itertext()) for s in xml.fromstring(src.read("xl/sharedStrings.xml"))]
        selected = dict(zip("ABCDEF", "ABCDEF"))
        with src.open("xl/worksheets/sheet1.xml") as stream:
            for _, row in xml.iterparse(stream):
                if not row.tag.endswith("}row"):
                    continue
                if row.get("r") == "1":
                    for cell in row:
                        if cell.get("t") is not None or cell.findtext("{*}v") is None:
                            continue
                        day = dt.date(1899, 12, 30) + dt.timedelta(days=int(cell.findtext("{*}v")))
                        if day in FILINGS:
                            selected[cell.get("r")[:-1]] = "GHIJ"[FILINGS.index(day)]
                    assert len(selected) == 10
                elif not len(row) or row[0].get("t") != "s" or strings[int(row[0].findtext("{*}v"))] != "BNSF":
                    row.clear()
                    continue
                number = str(len(data) + 1)
                target = xml.SubElement(data, f"{{{main}}}row", r=number)
                for cell in row:
                    column = selected.get(cell.get("r").rstrip("0123456789"))
                    if column:
                        assert cell.find("{*}f") is None
                        cell.set("r", column + number)
                        target.append(cell)
                row.clear()
        assert len(data) == 522
        # Only the workbook parts needed to identify the sheet and its cells.
        for path in ("[Content_Types].xml", "_rels/.rels", "xl/workbook.xml",
                     "xl/_rels/workbook.xml.rels", "xl/sharedStrings.xml",
                     "xl/styles.xml", "xl/theme/theme1.xml", "docProps/core.xml",
                     "docProps/app.xml"):
            dst.writestr(zipfile.ZipInfo(path), src.read(path))
        dst.writestr(zipfile.ZipInfo("xl/worksheets/sheet1.xml"), xml.tostring(sheet))
    return out.getvalue()


def excerpts(raw, source):
    # The selected records occupy one physical line apiece. Keep all bytes
    # except the record terminator and preserve the publisher's input order.
    lines = io.BytesIO(raw)
    header = next(lines).rstrip(b"\r\n")
    count = len(next(csv.reader([header.decode()])))
    extract = [header]
    identities = {}
    for line in lines:
        if b"BNSF" not in line and source != 43:
            continue
        row = next(csv.reader([line.decode()], strict=True))
        assert len(row) == count
        if source == 42:
            keep = row[0] == "BNSF" and row[7] in STARTS
        else:
            keep = row[5] == "BNSF" and row[1] in SUBMITTED
        if keep:
            extract.append(line.rstrip(b"\r\n"))
        if source == 43 and row[5] in ("CP", "KCS", "CPKC"):
            key = row[5], row[6]
            date = dt.datetime.strptime(row[0], "%m/%d/%Y").date()
            # Keep the last appearance of each predecessor spelling and
            # the first appearance of each successor spelling.
            newer = key in identities and date > identities[key][0]
            if key not in identities or (newer if key[0] != "CPKC" else date < identities[key][0]):
                identities[key] = date, line.rstrip(b"\r\n")
    if source == 43:
        assert len(identities) == 45
        check("cpkc.csv", b"\n".join([header] + [identities[k][1] for k in sorted(identities)]) + b"\n")
    assert len(extract) > 1
    return b"\n".join(extract) + b"\n"


def seal(src, origin, retrieved, raw, upstream, first, last):
    # Independently encode frr.src.acquisition-manifest/1 for these excerpts.
    def number(n):
        return struct.pack(">q", n)

    def field(b):
        return number(len(b)) + b

    def date(d):
        return number(d.year) + bytes([d.month, d.day])

    blob = subprocess.check_output(["b3sum"], input=raw).split()[0].decode()
    clock = (b"\x03" + field(upstream.encode()) if isinstance(upstream, str)
             else b"\x01" + number(upstream))
    manifest = (field(b"frr.src.acquisition-manifest/1") + field(src.encode()) + number(1)
                + field(src.encode()) + number(1) + number(0) + number(retrieved)
                + b"\x02" + field(origin.encode()) + number(1) + field(bytes.fromhex(blob))
                + clock + b"\x00" + date(first) + date(last) + b"\x01\x00\x01")
    return dict(source=src, origin=origin, retrieved_at_ms=retrieved, upstream=upstream,
                first=first.isoformat(), last=last.isoformat(), blob=blob,
                snapshot=hashlib.sha256(manifest).hexdigest())


def check(name, raw):
    path = HERE / name
    if sys.argv[1:] == ["--create"] and not path.exists():
        with path.open("xb") as out:
            out.write(raw)
    if raw != path.read_bytes():
        raise ValueError(f"archive excerpt differs at {name}")
    print(name, len(raw), hashlib.sha256(raw).hexdigest())


def main():
    if sys.argv[1:] not in ([], ["--create"]) or not __debug__:
        raise SystemExit("run with python3 -IB extract.py [--create]")
    rows = [json.loads(line) for line in (ARCHIVE / "week0_manifest.jsonl").read_text().splitlines()
            if "SRC-US-04" in line]
    pins = []
    for n in range(41, 50):
        src = f"SRC-US-{n:03}"
        candidates = [(row, blob) for row in rows if row["src"] == src
                      and "Captured" in row["disposition"] for blob in row["blobs"]
                      if (blob["sha256"] == BOOK if n == 41 else
                          blob["media_type"] == "text/csv" and
                          (n != 42 or row["target_id"] == "us042-ods-ep724-public-data"))]
        row, blob = candidates[0]
        assert all(b["sha256"] == blob["sha256"] for _, b in candidates)
        digest = blob["sha256"]
        raw = (ARCHIVE / "store/open/raw" / digest).read_bytes()
        assert len(raw) == blob["bytes"] and hashlib.sha256(raw).hexdigest() == digest
        excerpt = workbook(raw) if n == 41 else excerpts(raw, n)
        check(src + (".xlsx" if n == 41 else ".csv"), excerpt)
        cut = row["disposition"]["Captured"]["pinned_cut"]
        if n == 41:
            cut = row["upstream"]["Http"]["last_modified"]
        elif n > 42:
            cut = int(cut.removeprefix("rowsUpdatedAt=")) * 1000
        origin = f"week0 BNSF four filings {row['target_id']} {digest}"
        first = dt.date(2026, 9, 1) if n == 41 else dt.date(2026, 10, 17 + (n == 49))
        last = dt.date(2026, 11, 13 + (n == 49))
        pins.append(seal(src, origin, row["retrieved_at"], excerpt, cut, first, last))
    check("snapshots.json", (json.dumps(pins, indent=2) + "\n").encode())


if __name__ == "__main__":
    main()
