"""Read year-end units from the archived 2025 STB R-1 Schedule 710 workbooks."""
from io import BytesIO
from pathlib import PurePosixPath
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from capture import verified

INDEX = "https://www.stb.gov/reports-data/economic-data/annual-report-financial-data/"
UPLOAD = "https://www.stb.gov/wp-content/uploads/"
INDEX_SHA = "c40c26505dcbf96b831cec4c63eb29a83b29954d6d6ac947982aac1209546a6d"
# File, SHA-256, optional member, then (sheet, header row, columns) for pp. 66, 69.
# BNSF's October replacement repeats the same 710 cells. SOO/KCSR's December
# correction is to p.71 only (highway equipment), outside both extracts.
FILES = {
    "BNSF": ("R1-BNSF-2025-REV-SCHEDULES-10-23-2026.xlsx",
             "37a38d85a8140485f90e6dd051b9c8028f50c18be9596d2a845f79403a595dd7",
             None, ("710", 14, "LMN"), ("710 Cont", 21, "NOPQ")),
    "CSX": ("R1-CSX-2025.zip",
            "1d7c1e4b9f85f532d611f5f06f5d2ea224f259e1fba71be40db0f194bc155b8d",
            "2025 Sch 710 & 710S Final.xlsx",
            ("710 landscape", 14, "LMN"), ("710 portrait1", 21, "NOPQ")),
    "GTC": ("R1-GTC-2025.xlsx",
            "7f1a87c0558cfe42c5e003e1510a9e984b2b8543f22f55da2f34267979a5cc07",
            None, ("710-P66.67", 14, "KLM"), ("710-P68.71", 22, "PQRS")),
    "NS": ("R1-NS-2025.xlsx",
           "8751127ab16f8c96ada3ce9e16c2dcf3d6565b5f9faed93fc9542bf65d50f6b2",
           None, ("710 landscape", 15, "LMN"), ("710 portrait", 21, "NOPQ")),
    "SOO/KCSR": ("R1-SOO-KCSR-2025.xlsx",
                 "e6026947390708f74bc6c537b744528eb718226d0ed318cab90f9182984fe8a2",
                 None, ("66 S710", 16, "RTV"), ("69 S710", 26, "EGIK")),
    "UP": ("R1-UP-2025.zip",
           "8ef953c30b6e3c67632a10d917090094f25f9d6eb35daf8e18afec6305faf566",
           "2025 Sch 710 Final.xlsx", ("710-66", 15, "LMN"), ("710-69", 24, "DEFG")),
}
LOCOS = (
    "Diesel freight", "Diesel passenger", "Diesel multiple purpose", "Diesel switching",
    "Diesel subtotal", "Electric", "Other self-powered", "Powered subtotal", "Auxiliary",
    "Locomotive units including auxiliaries",
)
CARS = (
    "Plain box 40 ft", "Plain box 50 ft and longer", "Equipped box", "Plain gondola",
    "Equipped gondola", "Covered hopper", "General open hopper", "Special open hopper",
    "Mechanical refrigerator", "Nonmechanical refrigerator", "TOFC/COFC flat",
    "Multilevel flat", "General flat", "Other flat", "Tank under 22,000 gallons",
    "Tank 22,000 gallons and over", "Other freight", "Freight cars excluding cabooses",
)


def sheets(data, member, names):
    """Only pinned OOXML bytes. Never extract members or execute Excel formulas."""
    if member:
        with ZipFile(BytesIO(data)) as archive:
            data = archive.read(member)
    with ZipFile(BytesIO(data)) as book:
        def xml(path):
            return ET.fromstring(book.read(path))

        refs = {r.get("Id"): r.get("Target") for r in xml("xl/_rels/workbook.xml.rels")}
        strings = ["".join(t.text or "" for t in s.findall(".//{*}t"))
                   for s in xml("xl/sharedStrings.xml")]
        for sheet in xml("xl/workbook.xml").findall(".//{*}sheet"):
            name = sheet.get("name")
            if name not in names:
                continue
            rel = sheet.get("{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id")
            path = PurePosixPath("/xl") / refs[rel]
            cells = {}
            for cell in xml(str(path.relative_to("/"))).findall(".//{*}c"):
                v = cell.findtext("{*}v")
                if v:
                    cells[cell.attrib["r"]] = strings[int(v)] if cell.get("t") == "s" else v
            yield name, cells


def counts(values):
    """Check the two classifications of the same units. Keep blank cells null."""
    units = []
    for value in values:
        if value is not None and not value.isdecimal():
            raise ValueError(f"invalid unit count {value!r}")
        units.append(None if value is None else int(value))
    ownership = sum(v for v in units[:2] if v is not None)
    service = [v for v in units[2:] if v is not None]
    if ownership != sum(service):
        raise ValueError(f"ownership and service counts disagree {values}")
    return (*units, sum(service) if service else None)


def schedule(cells, layout, locos):
    name, header, cols = layout
    fields, line_col, start, labels = ("hij", "B", 1, LOCOS) if locos else ("ijkl", "A", 36, CARS)
    if [cells.get(f"{col}{header}") for col in cols] != [f"({f})" for f in fields]:
        raise ValueError(f"{name}: wrong Schedule 710 units or columns")
    # Some printed lines span two worksheet rows. The line number can be
    # on the first row and the values on the second.
    lines = list(range(start, start + len(labels)))
    rows = [(i, cells.get(f"{line_col}{i}")) for i in range(header + 1, header + 55)]
    numbered = [(i, n) for i, n in rows if n and n.isdecimal()][:len(lines)]
    if [n for _, n in numbered] != list(map(str, lines)):
        raise ValueError(f"{name}: missing or reordered 710 lines {numbered}")
    totals = {}
    for index, (row, n) in enumerate(numbered):
        end = numbered[index + 1][0] if index + 1 < len(lines) else row + 1
        if locos and n == "10" and name == "66 S710":
            end += 1
        populated = [i for i in range(row, end) if any(f"{c}{i}" in cells for c in cols)]
        if len(populated) > 1:
            raise ValueError(f"{name} line {n}: ambiguous cells")
        i = populated[0] if populated else row
        refs = [f"{c}{i}" for c in cols]
        values = counts([cells.get(ref) for ref in refs])
        totals[int(n)] = values[-1]
        owned, leased, *service, total = values
        yield (int(n), labels[index], owned, leased, total,
               None if locos else service[0], None if locos else service[1],
               name, ",".join(refs))
    checks = {5: range(1, 5), 8: (5, 6, 7), 10: (8, 9)} if locos else {53: range(36, 53)}
    for line, parts in checks.items():
        if totals[line] != sum(totals[i] for i in parts if totals[i] is not None):
            raise ValueError(f"{name}: line {line} does not reconcile with its components")


def ingest(db, folder):
    index = verified(folder / "index.html", INDEX_SHA).decode()
    db.execute("""CREATE TABLE equipment(
        respondent TEXT, year INTEGER, schedule INTEGER, line INTEGER, class TEXT,
        owned_used INTEGER, leased_from_others INTEGER, in_service INTEGER,
        time_mileage INTEGER, other_in_service INTEGER, sheet TEXT, cells TEXT,
        source_url TEXT, sha256 TEXT, member TEXT, PRIMARY KEY(respondent, line))""")
    for carrier, (file, digest, member, locos, cars) in FILES.items():
        if UPLOAD + file not in index:
            raise ValueError(f"{file}: missing from archived STB index {INDEX}")
        data = verified(folder / file, digest)
        book = dict(sheets(data, member, (locos[0], cars[0])))
        for layout in (locos, cars):
            for record in schedule(book[layout[0]], layout, layout == locos):
                db.execute("INSERT INTO equipment VALUES (?,2025,710,?,?,?,?,?,?,?,?,?,?,?,?)",
                           (carrier, *record, UPLOAD + file, digest, member))
