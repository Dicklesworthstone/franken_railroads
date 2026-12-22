"""Copies the weekly system train speeds out of the project's copy of the STB's EP 724 workbook.

    python3 web/scripts/weekly_speed.py <service.sqlite> web/data/recorded/speeds.json

Values are the ones each railroad reported, in miles per hour. A week without a value stays null.
"""
import json
import sqlite3
import sys

c = sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True)
weeks = [w for (w,) in c.execute("SELECT week FROM weeks ORDER BY week")]
at = {w: i for i, w in enumerate(weeks)}
series = {}
for reporter, week, value in c.execute(
    "SELECT reporter, week, value FROM service WHERE measure LIKE 'Average Train Speed%' AND variable LIKE 'System%'"
):
    row = series.setdefault(reporter, [None] * len(weeks))
    if value is not None:
        row[at[week]] = round(value, 2)
json.dump({"weeks": weeks, "mph": series}, open(sys.argv[2], "w"), separators=(",", ":"))
for name, row in sorted(series.items()):
    known = [v for v in row if v is not None]
    low = min(known)
    print(name, len(known), "low", low, weeks[row.index(low)], "high", max(known), weeks[row.index(max(known))], "last", row[-1])
