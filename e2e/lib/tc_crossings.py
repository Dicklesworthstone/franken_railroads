"""BDX-0124. Explicit public acquisition only. No network work during interpretation."""

from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import time
from urllib.parse import urlsplit, urlunsplit

PACKAGE = "d0f54727-6c0b-4e5a-aa04-ea1463cf9f4c"
METADATA = f"https://open.canada.ca/data/api/3/action/package_show?id={PACKAGE}"
CLIENT = "frr-archive/0.1"


def utc():
    return datetime.now(timezone.utc).isoformat()


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def unique(pairs):
    result = {}
    for name, value in pairs:
        check(name not in result, "duplicate metadata key")
        result[name] = value
    return result


def read(path):
    return json.loads(path.read_bytes(), object_pairs_hook=unique)


def sha(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def write(path, value):
    with path.open("x", encoding="utf-8") as file:
        print(json.dumps(value, sort_keys=True, allow_nan=False), file=file)


def safe_url(url):
    if url == METADATA:
        return METADATA
    item = urlsplit(url)
    return urlunsplit((item.scheme, item.hostname, item.path, "", ""))


def capture(root, key, url, limit):
    # Single hop, no cookie jar, automatic redirects or retries. Preserve
    # response bytes even on a block, timeout, transfer or write failure.
    body = root / (key + ".body")
    headers = root / (key + ".headers")
    receipt = root / (key + ".json")
    check(not any(os.path.lexists(f) for f in (body, headers, receipt)), "capture already attempted")
    check(shutil.disk_usage(root).free > limit + 100_000_000, "insufficient capture space")
    time.sleep(2)
    started = utc()
    result = subprocess.run([
        "curl", "-q", "--proto", "=https", "--user-agent", CLIENT,
        "--silent", "--show-error", "--max-time", "120", "--max-filesize", str(limit),
        "--dump-header", str(headers), "--write-out", "%{http_code}", "--output", str(body),
        # The publisher can issue a temporary query on the public download.
        # Keep it off the command line and outside all public receipts.
        "--config", "-",
    ], input="url = " + json.dumps(url) + "\n", stdout=subprocess.PIPE, text=True, check=False)
    record = {"source": "SRC-CA-004", "package": PACKAGE, "client": CLIENT, "url": safe_url(url),
              "started": started, "finished": utc(), "status": result.stdout, "exit": result.returncode,
              "bytes": body.stat().st_size if body.exists() else 0,
              "sha256": sha(body) if body.exists() else None,
              "headers": sha(headers) if headers.exists() else None}
    write(receipt, record)
    print(key, record["status"], record["exit"], record["bytes"], record["sha256"], flush=True)
    check(result.returncode == 0, "incomplete transfer, retain capture")
    return record


def private(directory):
    root = Path(directory)
    base = Path(os.environ["BUILD_SSD"]).resolve(strict=True)
    check(root.is_absolute() and root.resolve(strict=True) == root and root.is_relative_to(base)
          and root != base and root.is_dir() and root.stat().st_mode & 0o077 == 0
          and root.stat().st_uid == os.getuid(),
          "use a dedicated private directory under BUILD_SSD")
    return root


def package(root):
    record = read(root / "package.json")
    body = root / "package.body"
    check(record["url"] == METADATA and record["exit"] == 0 and record["status"] == "200",
          "publisher metadata unavailable")
    check(sha(body) == record["sha256"] and body.stat().st_size == record["bytes"],
          "metadata digest mismatch")
    data = read(body)
    check(data["success"] is True and data["result"]["id"] == PACKAGE, "wrong catalogue package")
    return data["result"]


LICENCE = "https://open.canada.ca/en/open-government-licence-canada"
RESOURCES = {
    "preamble": ("6c6d0d30-4a78-4217-9f24-5846414345a8", "PDF", "guide", ["en", "fr"],
                 "preamble_to_grade_crossings_list-_2023_bilingual_open_data.pdf", 221_917),
    "dictionary": ("594a421b-e1d2-4cf2-b71c-ac7689338f25", "XLS", "terminology", ["en", "fr"],
                   "grade_crossing_inventory_data_dictionary.xls", 34_816),
    "english": ("a53fda5b-134f-449d-a639-9b896065fc21", "CSV", "dataset", ["en"],
                "en-grade-crossing-inventory-2023-update.csv", 4_000_479),
}


def inventory(data):
    org = data["organization"]
    check(org["name"] == "tc" and org["id"] == "AEAE485F-42DE-4D33-AFA3-F8A3A76FC663"
          and data["id"] == data["name"] == PACKAGE
          and data["state"] == "active" and data["private"] is False
          and data["restrictions"] == "unrestricted" and data["license_id"] == "ca-ogl-lgo"
          and data["license_url"] == LICENCE
          and data["title_translated"]["en"].strip() == "Grade Crossings Inventory",
          "wrong publisher, identity or terms")
    # isopen is false in the CKAN response. Expose the discrepancy to
    # licence review separately from public, unauthenticated acquisition.
    result = {"licence": LICENCE}
    for label, (rid, kind, role, langs, file, size) in RESOURCES.items():
        rows = [r for r in data["resources"] if r["id"] == rid]
        check(len(rows) == 1, "missing or duplicate resource")
        row = rows[0]
        url = f"https://open.canada.ca/data/dataset/{PACKAGE}/resource/{rid}/download/{file}"
        check(row["package_id"] == PACKAGE and row["state"] == "active"
              and row["format"] == kind and row["language"] == langs
              and row["resource_type"] == role and row["size"] == size and row["url"] == url,
              "changed resource")
        result[label] = url
    return result


def stored(root, key, url):
    record = read(root / (key + ".json"))
    body = root / (key + ".body")
    headers = root / (key + ".headers")
    check(record["source"] == "SRC-CA-004" and record["package"] == PACKAGE
          and record["client"] == CLIENT and record["url"] == url
          and record["exit"] == 0 and record["bytes"] == body.stat().st_size
          and record["sha256"] == sha(body) and record["headers"] == sha(headers),
          "unverified response")
    return record


def redirect(root, key):
    rid, _, _, _, file, _ = RESOURCES[key]
    target = f"https://opencanada.blob.core.windows.net/opengovprod/resources/{rid}/{file}"
    lines = (root / (key + ".headers")).read_text(encoding="latin1").splitlines()
    locations = [line.split(":", 1)[1].strip() for line in lines if line.lower().startswith("location:")]
    check(len(locations) == 1, "expected one download redirect")
    address = locations[0]
    check(address.partition("?")[0] == target and "#" not in address and address.isascii()
          and all(c.isprintable() and c not in ' "\\[]{}' for c in address), "unexpected redirect")
    return address


# Exact bodies, including the two clocks in the CKAN response. Never fall
# forward to a newer release when a stored response is missing or different.
PINS = {
    "package": "d857182b807b6cf529839dc20a2f918d9e43d97627da2e27d681c3ebac2a91d1",
    "licence": "a4b2d099ea34eeee5c1304a4930c075142887c5c25a220d9c82ffce9820f0d0d",
    "preamble": "c2caff928dac96938853acdf389399803568f9c877be62f13e7e82d55a53944c",
    "dictionary": "0965c31a6fd7ca7a7ba93296ca158aa71f49396a76c93ebe00927be00079753e",
    "english": "5ab3f3b75b20b186800cee244a482a65451ea1c7841fb136c827f69058708a41",
}
MEDIA = {"package": "application/json", "licence": "text/html",
         "preamble": "application/pdf", "dictionary": "application/vnd.ms-excel",
         "english": "text/csv"}


def instant(value):
    parsed = datetime.fromisoformat(value)
    check(parsed.tzinfo == timezone.utc, "missing UTC clock")
    return parsed


def millis(value):
    # Never put a claim on the eligible side by rounding down.
    delta = instant(value) - datetime(1970, 1, 1, tzinfo=timezone.utc)
    return (delta.days * 86400 + delta.seconds) * 1000 + (delta.microseconds + 999) // 1000


def received(root, key, url, status, media):
    for suffix in (".json", ".headers", ".body"):
        entry = (root / (key + suffix)).lstat()
        check(stat.S_ISREG(entry.st_mode) and entry.st_uid == os.getuid()
              and entry.st_mode & 0o077 == 0 and entry.st_nlink == 1, "unsafe response file")
    row = stored(root, key, url)
    check(set(row) == {"source", "package", "client", "url", "started", "finished",
                       "status", "exit", "bytes", "sha256", "headers"}
          and type(row["exit"]) is int and type(row["bytes"]) is int
          and row["status"] == status and row["bytes"] > 0
          and instant(row["started"]) <= instant(row["finished"]), "incomplete capture")
    lines = (root / (key + ".headers")).read_text(encoding="latin1").splitlines()
    check([s.split()[1] for s in lines if s.startswith("HTTP/")] == [status], "wrong HTTP status")
    for field, expected in [("content-type", media), ("content-length", str(row["bytes"]))]:
        actual = [line.split(":", 1)[1].strip().split(";")[0] for line in lines
                  if line.lower().startswith(field + ":")]
        check(actual == [expected], "wrong response metadata")
    return row


def verify(root):
    """Offline only. Return a sanitized chain with no header text or download query."""
    chain = {}

    def hop(name, url, status, media):
        record = received(root, name, url, status, media)
        if chain:
            previous = chain[next(reversed(chain))]
            check((instant(record["started"]) - instant(previous["finished"])).total_seconds() >= 2,
                  "overlapping or unspaced capture")
        chain[name] = record
        return record

    check(hop("package", METADATA, "200", MEDIA["package"])["sha256"] == PINS["package"],
          "new catalogue version")
    items = inventory(package(root))
    check(hop("licence", LICENCE, "200", MEDIA["licence"])["sha256"] == PINS["licence"],
          "new licence version")
    for key, resource in RESOURCES.items():
        hop(key, items[key], "302", "text/html")
        terminal = hop(key + "-download", safe_url(redirect(root, key)), "200", MEDIA[key])
        check(terminal["bytes"] == resource[5] and terminal["sha256"] == PINS[key],
              "new resource version")
    return chain


def main(argv):
    if len(argv) != 2 or argv[0] != "capture":
        raise ValueError("expected capture PRIVATE_DIR")
    os.umask(0o077)
    root = private(argv[1])
    check(not any(root.iterdir()), "capture requires an empty compartment")
    # A failure at any point preserves everything and stops this invocation.
    # Offline reads never re-enter this branch to fill in missing responses.
    capture(root, "package", METADATA, 8_000_000)
    check(received(root, "package", METADATA, "200", MEDIA["package"])["sha256"] == PINS["package"],
          "new catalogue version")
    items = inventory(package(root))
    capture(root, "licence", items["licence"], 4_000_000)
    check(received(root, "licence", LICENCE, "200", MEDIA["licence"])["sha256"] == PINS["licence"],
          "new licence version")
    for key in RESOURCES:
        capture(root, key, items[key], 8_000_000)
        received(root, key, items[key], "302", "text/html")
        location = redirect(root, key)
        terminal = key + "-download"
        capture(root, terminal, location, 8_000_000)
        row = received(root, terminal, safe_url(location), "200", MEDIA[key])
        check(row["sha256"] == PINS[key], "new resource version")
    verify(root)


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (OSError, KeyError, TypeError, ValueError, IndexError) as error:
        print("TC inventory capture stopped", type(error).__name__, file=sys.stderr)
        sys.exit(2)
