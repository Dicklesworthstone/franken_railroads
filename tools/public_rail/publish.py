"""Promote a byte-repeated Mojave export and route known older bookmarks to it.

The project launcher stays fixed. Each displaced viewer remains byte-exact
in its original folder, where its relative links still resolve. Only explicit
names and digests are eligible. Nothing scans for files to remove.
"""
import argparse
from hashlib import sha256
from pathlib import Path
import re
import subprocess

STAMP = re.compile(rb'<span id="edition" data-build="([a-f0-9]{64})">(BDX-[0-9]+)</span>')
OLD = re.compile(r"mojave-(?:axles|coupled|f3d|motion|pass|preview|sierra)(?:-repeat)?|mojave-repeat")
REPEAT = re.compile(r"verification-([0-9]{4})-final-[ab]")


def launcher(target):
    if not re.fullmatch(r"(?:\.\./|(?:[a-zA-Z0-9_-]+/)+)?current/index.html", target):
        raise ValueError("unexpected launcher location")
    return f"""<!doctype html><html lang="en"><meta charset="utf-8">
<title>FrankenRailroads · Open current simulator</title>
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>body{{background:#11171c;color:#f4f7f9;font:18px system-ui;margin:10%}}a{{color:#8edbcc}}</style>
<h1>FrankenRailroads</h1>
<a href="{target}#distributed">Open the current simulator</a>
<script>
const mode=["#coupled","#axles","#motion","#mojave"].includes(location.hash)?location.hash:"#distributed"
location.replace("{target}"+mode)
</script></html>
""".encode()


def exists(path):
    return path.exists() or path.is_symlink()


def regular(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"expected regular file at {path}")
    return path.read_bytes()


def identity(page):
    result = STAMP.search(page)
    if not result or page.count(b'id="edition"') != 1 or b'id="relief">' not in page:
        raise ValueError("missing simulator identity")
    bare = STAMP.sub(rb'<span id="edition">\2</span>', page)
    if sha256(bare).hexdigest() != result[1].decode():
        raise ValueError("simulator content changed")
    return result[2].decode(), result[1].decode()


def move_unused(source, dest):
    if exists(dest):
        raise FileExistsError(dest)
    # Same directory on both APFS and exFAT. No replace, including a
    # competing publisher that won the name between check and move.
    subprocess.run(["mv", "-n", str(source), str(dest)], check=True, timeout=30)
    if exists(source) or not dest.is_file():
        raise FileExistsError(dest)


def promote(root, home, candidate, repeat, previous=None, retire=(), apply=False):
    if root.is_symlink() or home.is_symlink():
        raise ValueError("expected physical directories")
    root, home = root.resolve(strict=True), home.resolve(strict=True)
    live = root/"current"
    if live.is_symlink() or (live.exists() and not live.is_dir()):
        raise ValueError("unsafe current folder")
    page = regular(candidate)
    if candidate.samefile(repeat) or regular(repeat) != page:
        raise ValueError("need distinct matching exports")
    edition, build = identity(page)
    if previous is not None and not re.fullmatch("[a-f0-9]{64}", previous):
        raise ValueError("expected a previous whole-page SHA-256")
    standalone = b'"standalone":true' in page
    if standalone != (home == root):
        raise ValueError("wrong edition for target")
    if not standalone:
        import mojave
        for name, expected in [("index.html", mojave.VIEWER), ("lines-CA.js", mojave.CALIFORNIA)]:
            if sha256(regular(root/"us-runs"/name)).hexdigest() != expected:
                raise ValueError("mismatched national sources")
    start = home/"Start.html"
    start_bytes = launcher((live/"index.html").relative_to(home).as_posix())
    if exists(start) and regular(start) != start_bytes:
        raise FileExistsError(start)
    redirects = launcher("../current/index.html")
    actions = []

    def schedule(folder, new, expected):
        path = folder/"index.html"
        if folder.is_symlink() or (folder.exists() and not folder.is_dir()):
            raise ValueError(f"unsafe output folder {folder}")
        old = regular(path) if exists(path) else None
        if old == new:
            if folder != live or (expected and expected != sha256(new).hexdigest()):
                saved = folder/f"archived-{expected}.html"
                if sha256(regular(saved)).hexdigest() != expected:
                    raise ValueError(f"unexpected archived viewer at {saved}")
            return
        digest = sha256(old).hexdigest() if old is not None else None
        if digest != expected or (old is not None and
                                  (b'FrankenRailroads' not in old or b'id="payload">' not in old)):
            raise ValueError(f"unexpected earlier viewer at {path}")
        if folder == live and old and STAMP.search(old):
            prior, _ = identity(old)
            if int(prior[4:]) > int(edition[4:]):
                raise ValueError("refusing to make an older edition current")
        archive = folder/f"archived-{digest}.html" if old is not None else None
        incoming = folder/f"incoming-{build}.html"
        if exists(incoming) or (archive and exists(archive)):
            raise FileExistsError(folder)
        actions.append((path, archive, incoming, new, digest))

    schedule(live, page, previous)
    seen = set()
    for token in retire:
        name, _, digest = token.partition("=")
        repeat_match = REPEAT.fullmatch(name)
        if name in seen or not (OLD.fullmatch(name) or repeat_match) or not re.fullmatch("[a-f0-9]{64}", digest):
            raise ValueError(f"invalid historical edition {name}")
        if repeat_match:
            # Only retire a reviewed build of the edition being replaced.
            # Validate the archived bytes on subsequent runs as well.
            folder = root/name
            if folder.is_symlink() or digest != previous or not exists(live/"index.html"):
                raise ValueError("expected an exact repeat of the previous edition")
            old = regular(folder/"index.html")
            if old == redirects:
                old = regular(folder/f"archived-{digest}.html")
            prior, _ = identity(old)
            if prior != "BDX-"+repeat_match[1] or int(prior[4:]) >= int(edition[4:]):
                raise ValueError("wrong verification edition")
        seen.add(name)
        schedule(root/name, redirects, digest)
    print(edition, build, "standalone" if standalone else "national", start, flush=True)
    for path, archive, incoming, content, digest in actions:
        print("install" if apply else "preview", path, "preserve", archive, flush=True)
        if not apply:
            continue
        path.parent.mkdir(exist_ok=True)
        with incoming.open("xb") as out:
            out.write(content)
        if regular(incoming) != content:
            raise ValueError("staged page changed")
        if archive:
            if sha256(regular(path)).hexdigest() != digest:
                raise ValueError("previous page changed before publication")
            move_unused(path, archive)
        try:
            move_unused(incoming, path)
        except (OSError, subprocess.SubprocessError):
            if archive and not exists(path):
                move_unused(archive, path)
            raise
        if regular(path) != content or (archive and sha256(regular(archive)).hexdigest() != digest):
            raise ValueError("check published and archived bytes")
    if apply and not exists(start):
        with start.open("xb") as out:
            out.write(start_bytes)
    return len(actions)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, help="terrain directory or standalone output root")
    parser.add_argument("candidate", type=Path)
    parser.add_argument("repeat", type=Path)
    parser.add_argument("--home", type=Path, help="ancestor for Start.html in the national edition")
    parser.add_argument("--previous", help="required SHA-256 when replacing an existing current page")
    parser.add_argument("--retire", action="append", default=[], help="explicit older bookmark NAME=SHA256")
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    promote(args.root, args.home or args.root, args.candidate, args.repeat,
            args.previous, args.retire, args.apply)
