"""BDX-0082 bounded USB capture. Offline tests never invoke this entry point."""
import argparse
from pathlib import Path
import re
from urllib.parse import quote, unquote, urlencode

from lxml import etree

import capture
import catalog
import collect

SOURCES = capture.decode(Path(__file__).with_name("sources.json").read_bytes(), "inventory")
COMMONS = "https://commons.wikimedia.org/"
GBRX = "https://www.gbrx.com/"


def page_url(title):
    return COMMONS + "wiki/File:" + quote(title.replace(" ", "_"))


def descriptions(get):
    for key, title in SOURCES["films"].items():
        get(key+".html", page_url(title))


def media_url(doc, title):
    for href in doc.xpath("//a/@href"):
        link = href.partition("?")[0]
        if (re.fullmatch(r"https://upload\.wikimedia\.org/wikipedia/commons/[0-9a-f]/[0-9a-f]{2}/[^/?#]+", link)
                and unquote(link.split("/")[-1]) == title.replace(" ", "_")):
            return link
    raise ValueError(f"missing WebM original for {title}")


def attribution(data, title):
    doc = catalog.document(data)
    rows = [catalog.text(r) for r in doc.xpath("//tr")]
    def field(label):
        values = [s[len(label)+1:] for s in rows if s.startswith(label+" ")]
        if len(values) != 1 or not values[0]:
            raise ValueError(f"check {label} for {title}")
        return values[0]
    terms = [catalog.text(e) for e in doc.xpath('//*[contains(@class,"licensetpl_short")]')]
    if len(terms) != 1 or not re.fullmatch(r"CC BY(-SA)? (3|4)\.0", terms[0]):
        raise ValueError(f"check license for {title}")
    _, kind, version = terms[0].split()
    license_url = "https://creativecommons.org/licenses/"+kind.lower()+"/"+version+"/"
    if not any(href.removeprefix("https:").startswith(license_url[6:]) for href in doc.xpath("//a/@href")):
        raise ValueError(f"missing license link for {title}")
    youtube = {h for h in doc.xpath("//a/@href") if re.fullmatch(
        r"https://www\.youtube\.com/watch\?v=[a-zA-Z0-9_-]{11}", h)}
    return dict(title=title, credit=field("Author"), date=field("Date"), license=license_url,
                page=page_url(title), original=media_url(doc, title), youtube=sorted(youtube))


def videos(root, get):
    pages = {r["file"]:r for r in records(root / "commons")}
    for key, title in SOURCES["films"].items():
        row = pages.get(key+".html")
        if row and row["accepted"] and row["url"] == page_url(title):
            info = attribution(catalog.read_page(root / "commons", row), title)
            get(key+".webm", info["original"])


def records(folder):
    return [capture.decode(line, folder) for line in (folder/"sources.jsonl").read_text().splitlines()]


def locations(data):
    parser = etree.XMLParser(resolve_entities=False, no_network=True)
    return [e.text for e in etree.fromstring(data, parser).iter("{*}loc") if e.text]


def models(root, get):
    previous = catalog.inventory(root.parent / "railfan/railcars")
    known = {r["url"] for r in previous.values()}
    sitemap = get("railcars-sitemap.xml", GBRX+"railcars-sitemap.xml")
    urls = set()
    if not sitemap:
        index = get("sitemap-index.xml", GBRX+"sitemap_index.xml")
        for loc in locations(index.read_bytes()) if index else []:
            if re.fullmatch(r"https://www\.gbrx\.com/railcars?-sitemap\d*\.xml", loc) and loc != GBRX+"railcars-sitemap.xml":
                sitemap = get(loc.split("/")[-1], loc)
                if sitemap:
                    break
    if sitemap:
        for url in locations(sitemap.read_bytes()):
            if re.fullmatch(r"https://www\.gbrx\.com/railcars/[a-zA-Z0-9_-]+/", url):
                urls.add(url)
    else:
        for group in ("covered-hoppers", "tank-cars", "gondolas", "boxcars", "intermodal"):
            page = get("section-"+group+".html", GBRX+group+"/")
            if page:
                urls.update(collect.detail_urls(page.read_bytes()))
    print(len(urls), "listed models,", len(urls-known), "new", flush=True)
    for url in sorted(urls-known)[:100]:
        get(url.split("/")[-2]+".html", url)


def metadata_url(category, continuation=None):
    query = dict(action="query", format="json", formatversion=2, generator="categorymembers",
                 gcmtitle="Category:"+category, gcmtype="file", gcmlimit=50,
                 prop="imageinfo|coordinates", iiprop="url|sha1|size|extmetadata",
                 iiextmetadatafilter="GPSLatitude|GPSLongitude|DateTimeOriginal|LicenseShortName|LicenseUrl|Artist")
    if continuation:
        query.update({k:continuation[k] for k in ("continue", "gcmcontinue")})
    return COMMONS+"w/api.php?"+urlencode(query)


def metadata(get):
    for i, category in enumerate(SOURCES["categories"]):
        cursor = None
        for j in range(4):
            file = get(f"photos-{i:02}-{j}.json", metadata_url(category, cursor))
            if not file:
                break
            data = capture.decode(file.read_bytes(), file)
            if data.get("error") or data.get("warnings"):
                raise ValueError(str(data)[:300])
            cursor = data.get("continue")
            if not cursor or "gcmcontinue" not in cursor:
                break


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("root", type=capture.external)
    p.add_argument("group", choices=["descriptions", "models", "metadata", "videos"])
    args = p.parse_args()
    folder = args.root / (args.group if args.group in ("models", "videos") else "commons")
    folder.mkdir(exist_ok=True)
    get = collect.collector(folder, video_limit=750_000_000)
    if args.group == "models":
        models(args.root, get)
    elif args.group == "descriptions":
        descriptions(get)
    elif args.group == "videos":
        videos(args.root, get)
    else:
        metadata(get)
