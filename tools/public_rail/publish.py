"""Promote a byte-repeated Mojave export and route known older bookmarks to it.

The project launcher path stays fixed. Each displaced viewer remains byte-exact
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

# Original December USB pages. Only this exact set is eligible for
# --forward-legacy. In particular, --retire cannot select a data source.
LEGACY = {
    "twin": "3898189774b77ab0dea940d28e9ef793dca05e2126634d1441d8b4bc2e775f63",
    "twin-repeat": "85990dd33052920093d5a257b3027e4ff956bca385a73cc98d5b6a5e00256d1a",
    "us-3d": "2fea8b7505c92ff57ca52c7e5eb1058e3eacabe49d57fd0cb24046fd7a5f115c",
    "us-3d-repeat": "2fea8b7505c92ff57ca52c7e5eb1058e3eacabe49d57fd0cb24046fd7a5f115c",
    "us-runs": "fd90c261bde0cad0952caef36167dfe58ec9297e9259442b484d6b4247b85380",
    "us-runs-repeat": "fd90c261bde0cad0952caef36167dfe58ec9297e9259442b484d6b4247b85380",
    "mojave": "3ab995d2aadd4c9a41896562a51f8632825797ec966a259e2b89b9d9e1b9a7d2",
}


def launcher(target, *, legacy=False, crew_only=False, work_only=False):
    if not re.fullmatch(r"(?:\.\./|(?:[a-zA-Z0-9_-]+/)+)?current/index.html", target):
        raise ValueError("unexpected launcher location")
    # Source resolution depends on the exact historical forwarder bytes.
    # Only Start.html gains new modes. Unknown hashes retain the default.
    modes = '"#coupled","#axles","#motion","#mojave"'
    if not legacy and target != "../current/index.html":
        modes += ',"#brakes","#slide","#geared","#suspension","#crosslevel","#separation","#sheet"'
        if not crew_only:
            modes += ',"#work"'
            if not work_only:
                modes += ',"#freight"'
    return f"""<!doctype html><html lang="en"><meta charset="utf-8">
<title>FrankenRailroads · Open current simulator</title>
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>body{{background:#11171c;color:#f4f7f9;font:18px system-ui;margin:10%}}a{{color:#8edbcc}}</style>
<h1>FrankenRailroads</h1>
<a href="{target}#distributed">Open the current simulator</a>
<script>
const mode=[{modes}].includes(location.hash)?location.hash:"#distributed"
location.replace("{target}"+mode)
</script></html>
""".encode()


def launcher_for(target, edition):
    number = int(edition[4:])
    return launcher(target, legacy=number < 103, crew_only=103 <= number <= 104, work_only=number == 105)


def exists(path):
    return path.exists() or path.is_symlink()


def regular(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"expected regular file at {path}")
    return path.read_bytes()


def source_path(path, digest):
    """Locate immutable inputs, never follow a link or parse a redirect URL."""
    if path.parent.is_symlink():
        raise ValueError(f"unexpected source folder at {path.parent}")
    data = regular(path)
    if sha256(data).hexdigest() == digest:
        return path
    if (path.name == "index.html" and LEGACY.get(path.parent.name) == digest
            and data == launcher("../current/index.html")):
        saved = path.with_name(f"archived-{digest}.html")
        if sha256(regular(saved)).hexdigest() == digest:
            return saved
    raise ValueError(f"{path}: SHA-256 mismatch")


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


def viewer(data):
    return bool(STAMP.search(data) or (b"FrankenRailroads" in data and b'id="payload">' in data))


def check_other_html(folder, *, indexed=False):
    """Check direct neighbours of a launcher or index, without traversing data trees."""
    for path in sorted(folder.iterdir()):
        if path.name.startswith(".") or path.suffix.lower() not in (".html", ".htm"):
            continue
        if indexed and path.name == "index.html":
            continue
        data = regular(path)
        if indexed and path.name.startswith("archived-"):
            if path.name != f"archived-{sha256(data).hexdigest()}.html":
                raise ValueError(f"changed archive or incorrect digest at {path}")
        elif viewer(data):
            raise ValueError(f"another simulator still opens at {path}, review before publishing")


def check_visible_page(folder, redirects, reviewed):
    """Catch a second launchable viewer even if it was given an arbitrary name."""
    if folder.name.startswith(".") or folder.name == "current" or folder.name in reviewed:
        return
    index = folder/"index.html"
    if not folder.is_dir() or not exists(index):
        return
    if folder.is_symlink():
        raise ValueError(f"unexpected linked page beside simulator {folder}")
    if folder.name in LEGACY:
        # Original inputs may still be awaiting the separate --forward-legacy pass.
        source_path(index, LEGACY[folder.name])
        return
    data = regular(index)
    if data == redirects:
        saved = list(folder.glob("archived-*.html"))
        if len(saved) != 1 or saved[0].name != f"archived-{sha256(regular(saved[0])).hexdigest()}.html":
            raise ValueError(f"missing or changed original behind {index}")
    elif OLD.fullmatch(folder.name) or viewer(data):
        raise ValueError(f"another simulator still opens at {index}, review before publishing")


def check_repeats(root, edition, page, redirects, reviewed):
    """A forgotten verification bookmark must not keep serving an old build."""
    for folder in sorted(root.iterdir()):
        match = REPEAT.fullmatch(folder.name)
        if not match:
            if int(edition[4:]) >= 105:
                check_visible_page(folder, redirects, reviewed)
            continue
        if folder.is_symlink() or not folder.is_dir():
            raise ValueError(f"unsafe verification folder {folder}")
        index = folder/"index.html"
        data = regular(index)
        label = "BDX-"+match[1]
        archives = list(folder.glob("archived-*.html"))
        if data != redirects:
            if archives:
                raise ValueError(f"unexpected archive alongside verification page {index}")
            if label == edition and data == page and int(match[1]) >= 105:
                raise ValueError(f"place verification copies in build scratch, outside {root}")
            if (label == edition and data == page) or folder.name in reviewed:
                continue
            raise ValueError(f"unreviewed verification page {index}, check the edition and --retire")
        if len(archives) != 1:
            raise ValueError(f"expected one preserved verification page in {folder}")
        saved = regular(archives[0])
        if (archives[0].name != f"archived-{sha256(saved).hexdigest()}.html"
                or identity(saved)[0] != label or int(match[1]) >= int(edition[4:])):
            raise ValueError(f"wrong preserved verification page in {folder}")


def promote(root, home, candidate, repeat, previous=None, retire=(), apply=False,
            forward_legacy=False, upgrade_launcher=False):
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
        source_path(root/"us-runs/index.html", mojave.VIEWER)
        source_path(root/"us-runs/lines-CA.js", mojave.CALIFORNIA)
    start = home/"Start.html"
    target = (live/"index.html").relative_to(home).as_posix()
    start_bytes = launcher_for(target, edition)
    prior_start = regular(start) if exists(start) else None
    if upgrade_launcher:
        if forward_legacy or not previous or int(edition[4:]) < 103 or prior_start is None:
            raise ValueError("launcher migration requires a reviewed upgrade to BDX-0103 or newer")
        original = launcher(target, legacy=True)
        if int(edition[4:]) >= 105:
            # Resolve the predecessor from the reviewed page on both initial
            # install and retry. An older launcher archive can coexist, but
            # cannot stand in for the launcher of the identified predecessor.
            prior = live/"index.html"
            if regular(prior) == page:
                prior = live/f"archived-{previous}.html"
            prior_page = regular(prior)
            if sha256(prior_page).hexdigest() != previous:
                raise ValueError("launcher predecessor digest changed")
            release, _ = identity(prior_page)
            original = launcher_for(target, release)
        if prior_start not in (original, start_bytes):
            raise FileExistsError(start)
    elif prior_start is not None and prior_start != start_bytes:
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

    if forward_legacy:
        # A separate, idempotent operation against a verified installation.
        # Require two matching exports in addition to the installed viewer.
        installed = live/"index.html"
        if (standalone or previous or retire or int(edition[4:]) < 95
                or regular(start) != start_bytes or regular(installed) != page
                or installed.samefile(candidate) or installed.samefile(repeat)):
            raise ValueError("require the installed national release and two matching exports")
        for name, digest in LEGACY.items():
            source_path(root/name/"index.html", digest)
            schedule(root/name, redirects, digest)
    else:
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
    check_repeats(root, edition, page, redirects, seen)
    if int(edition[4:]) >= 105:
        # Checking index.html alone misses copies saved as e.g. simulator.html.
        for folder in sorted({home, root}):
            check_other_html(folder)
        for folder in sorted(root.iterdir()):
            if not folder.name.startswith(".") and not folder.is_symlink() and folder.is_dir():
                check_other_html(folder, indexed=True)
    if upgrade_launcher:
        # Validate *before* moving anything, then change the launcher last.
        # The old one still opens the default experiment if interrupted.
        pin = sha256(original).hexdigest()
        saved_start = home/f".archived-start-{pin}.html"
        stage_start = home/f".incoming-start-{build}.html"
        if prior_start == start_bytes:
            if regular(saved_start) != original:
                raise ValueError("changed archived launcher")
        else:
            if exists(saved_start) or exists(stage_start):
                raise FileExistsError("launcher staging or archive path occupied")
            actions.append((start, saved_start, stage_start, start_bytes, pin))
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
    parser.add_argument("--forward-legacy", action="store_true",
                        help="forward the seven reviewed source bookmarks after national installation")
    parser.add_argument("--upgrade-launcher", action="store_true",
                        help="preserve the exact original Start.html and enable current mode bookmarks")
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    promote(args.root, args.home or args.root, args.candidate, args.repeat,
            args.previous, args.retire, args.apply, args.forward_legacy, args.upgrade_launcher)
