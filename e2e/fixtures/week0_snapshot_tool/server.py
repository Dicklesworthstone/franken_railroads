"""BD-0007.2 e2e fixture server (loopback only, ephemeral port).

Serves three capturable files (an xlsx workbook, a CSV, a PDF), a 403 target,
and 404 for anything else. Every request's path and User-Agent is appended to
--log as one JSON line. Exits when its parent (the e2e script) is gone or
after 600 seconds.

    python3 -I server.py --port-file <path> --log <jsonl> --parent-pid <pid>
"""

import argparse
import io
import json
import os
import sys
import threading
import time
import zipfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def workbook():
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml", "<Types/>")
        z.writestr(
            "xl/workbook.xml",
            '<workbook><sheets><sheet name="Terminal Dwell" sheetId="1"/>'
            '<sheet name="Cars Online" sheetId="2"/></sheets></workbook>',
        )
        z.writestr(
            "xl/styles.xml",
            '<styleSheet><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs></styleSheet>',
        )
        # Week-ending dates 2026-11-07, 11-14 and 11-21 as Excel serials in a
        # date-formatted column; the dwell values are plain numbers.
        z.writestr(
            "xl/worksheets/sheet1.xml",
            "<worksheet><sheetData>"
            '<row r="2"><c r="A2" s="1"><v>46333</v></c><c r="B2"><v>24.1</v></c></row>'
            '<row r="3"><c r="A3" s="1"><v>46340</v></c><c r="B3"><v>23.8</v></c></row>'
            '<row r="4"><c r="A4" s="1"><v>46347</v></c><c r="B4"><v>25.0</v></c></row>'
            "</sheetData></worksheet>",
        )
    return buf.getvalue()


FILES = {
    "/a.xlsx": workbook(),
    "/b.csv": b"Week Ending,Railroad,Dwell\n11/21/2026,BNSF,24.1\n11/7/2026,UP,23.8\n11/14/2026,CSXT,25.0\n",
    "/c.pdf": b"%PDF-1.4\n% BD-0007.2 fixture methodology note\n%%EOF\n",
}
LOCK = threading.Lock()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port-file", required=True)
    ap.add_argument("--log", required=True)
    ap.add_argument("--parent-pid", type=int, required=True)
    args = ap.parse_args()

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            with LOCK, open(args.log, "a") as f:
                f.write(json.dumps({"path": self.path, "user_agent": self.headers.get("User-Agent")}) + "\n")
            if self.path in FILES:
                status, body = 200, FILES[self.path]
            elif self.path == "/blocked.xlsx":
                status, body = 403, b"forbidden"
            else:
                status, body = 404, b"not found"
            self.send_response(status)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Last-Modified", "Wed, 25 Nov 2026 10:00:00 GMT")
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *a):
            pass

    srv = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    tmp = args.port_file + ".tmp"
    with open(tmp, "w") as f:
        f.write(str(srv.server_address[1]))
    os.replace(tmp, args.port_file)

    def watchdog():
        deadline = time.monotonic() + 600
        while os.getppid() == args.parent_pid and time.monotonic() < deadline:
            time.sleep(0.5)
        srv.shutdown()

    threading.Thread(target=watchdog, daemon=True).start()
    srv.serve_forever()
    return 0


if __name__ == "__main__":
    sys.exit(main())
