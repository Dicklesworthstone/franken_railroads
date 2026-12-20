"""Opt-in BDX-0081 capture. No account, browser impersonation, retries or local fallback."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import re
import shutil
import subprocess
import time
from urllib.parse import unquote, urljoin, urlsplit

from lxml import html

import capture

INDEX = "https://www.gbrx.com/find-your-railcar/"
EXTRA = """5202-grain-covered-hopper 6352-ddg-covered-hopper 4250-corn-covered-hopper
6260-plastic-pellet-covered-hopper 25800-gallon-vcm-pressure-tank-car
28600-gallon-crude-oil-tank-car 20500-gallon-fertilizer-tank-car 29300-gallon-vegetable-oil-tank-car
maxi-stack-i-car maxi-stack-iv-car 52-4014-mill-gondola""".split()
FILMS = {"tehachapi": "Tehachapi_Loop_1.webm",
         "greenhorn": "BNSF_westbound_oil_train_crosses_Greenhorn_Trestle,_Mullan_Pass_MT.webm"}
LOCOS = {
    "et44ac": "https://www.wabteccorp.com/locomotive/heavy-haul-locomotives/et44ac-locomotive",
    "es44ac": "https://www.wabteccorp.com/locomotive/heavy-haul-locomotives/es44ac-locomotive",
    "sd70-a-ce": "https://www.progressrail.com/en/segments/locomotive/locomotives/freight-locomotives/sd70-a-ce",
    "sd70-a-ce-t4": "https://www.progressrail.com/en/segments/locomotive/locomotives/freight-locomotives/sd70-a-ce-t4",
}
BLOCKS = {"401", "403", "429"}


def detail_urls(data):
    for href in html.fromstring(data).xpath("//a/@href"):
        url = urljoin(INDEX, href)
        if re.fullmatch(r"https://www\.gbrx\.com/railcars/[a-zA-Z0-9_-]+/", url):
            yield url


def collect(root, group):
    folder = capture.external(root) / group
    folder.mkdir(exist_ok=group == "films")
    blocked = set()
    existing = {}
    log = folder / "sources.jsonl"
    if log.exists():
        for line in log.read_text().splitlines():
            row = capture.decode(line, log)
            existing[row["file"]] = row
            if row["status"] in BLOCKS:
                blocked.add(urlsplit(row["url"]).hostname)

    def get(name, url):
        host = urlsplit(url).hostname
        if host in blocked:
            return None
        path = folder / name
        if name in existing:
            row = existing[name]
            if not row["accepted"] or row["url"] != url:
                raise ValueError(f"cannot reuse {name}")
            if not name.endswith(".webm"):
                capture.verified(path, row["sha256"], row["bytes"])
            return path
        video = name.endswith(".webm")
        limit = 1_500_000_000 if video else 8_000_000
        if shutil.disk_usage(folder).free < limit+10_000_000_000:
            raise OSError("insufficient USB space")
        time.sleep(2)
        start = datetime.now(timezone.utc).isoformat()
        if path.exists():
            raise ValueError("duplicate capture path")
        proc = subprocess.run(["curl", "-q", "--proto", "=https", "--user-agent", "frr-archive/0.1",
                               "--silent", "--show-error", "--max-time", "1200" if video else "60",
                               "--max-filesize", str(limit), "--dump-header", str(path)+".headers",
                               "--write-out", "%{http_code}", "--output", str(path), "--", url],
                              stdout=subprocess.PIPE, text=True, timeout=1260 if video else 90)
        size, digest = 0, None
        if path.exists():
            size = path.stat().st_size
            with path.open("rb") as f:
                digest = hashlib.file_digest(f, "sha256").hexdigest()
        accepted = proc.returncode == 0 and proc.stdout == "200" and size > 0
        if proc.stdout in BLOCKS:
            blocked.add(host)
        row = dict(file=name, url=url, fetched=start, status=proc.stdout, exit=proc.returncode,
                   bytes=size, sha256=digest, accepted=accepted)
        with (folder / "sources.jsonl").open("a") as f:
            print(json.dumps(row), file=f)
        print(name, proc.stdout, proc.returncode, size, flush=True)
        if proc.returncode == 23:
            raise OSError("USB write fault, retaining partial download")
        return path if accepted else None

    if group == "films":
        for key, filename in FILMS.items():
            page = get(key+".html", "https://commons.wikimedia.org/wiki/File:"+filename)
            if page:
                links = html.fromstring(page.read_bytes()).xpath('//a/@href')
                for href in links:
                    link = href.partition("?")[0]
                    if (re.fullmatch(r"https://upload\.wikimedia\.org/wikipedia/commons/[0-9a-f]/[0-9a-f]{2}/[^/?#]+", link)
                            and unquote(link.split("/")[-1]) == filename):
                        get(key+".webm", link)
                        break
                else:
                    raise ValueError(f"no original file link for {filename}")
    elif group == "railcars":
        index = get("index.html", INDEX)
        urls = set(detail_urls(index.read_bytes())) if index else set()
        urls.update("https://www.gbrx.com/railcars/"+slug+"/" for slug in EXTRA)
        print(len(urls), "distinct product pages", flush=True)
        for url in sorted(urls):
            get(url.split("/")[-2]+".html", url)
    else:
        for slug, url in LOCOS.items():
            get(slug+".html", url)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=capture.external)
    parser.add_argument("group", choices=("films", "railcars", "locomotives"))
    args = parser.parse_args()
    collect(args.root, args.group)
