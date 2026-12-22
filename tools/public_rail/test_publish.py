"""BDX-0091. Real files in a fresh scratch tree, with no cleanup or clobber."""
from hashlib import sha256
import os
from pathlib import Path
from tempfile import mkdtemp
import unittest

from publish import LEGACY, identity, launcher, move_unused, promote, source_path


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as out:
        out.write(data)
    return path


def specimen(release):
    bare = (f'FrankenRailroads<span id="edition">BDX-{release}</span>'
            'id="payload">{} id="relief">{"standalone":true}').encode()
    stamp = sha256(bare).hexdigest().encode()
    return bare.replace(b'id="edition"', b'id="edition" data-build="'+stamp+b'"')


@unittest.skipUnless(os.getenv("BUILD_SSD"), "requires external scratch")
class Publication(unittest.TestCase):
    def setUp(self):
        parent = Path(os.environ["BUILD_SSD"])/"scratch"
        self.root = Path(mkdtemp(dir=parent, prefix="rail-publish-"))
        self.a = write(self.root/"a.html", specimen("0091"))
        self.b = write(self.root/"b.html", specimen("0091"))
        self.live = self.root/"current/index.html"
        self.old = write(self.root/"mojave-axles/index.html", specimen("0088"))
        self.old_digest = sha256(self.old.read_bytes()).hexdigest()
        self.retire = "mojave-axles="+self.old_digest

    def install(self, **kw):
        return promote(self.root, self.root, self.a, self.b, apply=True, **kw)

    def test_publication(self):
        self.assertEqual(promote(self.root, self.root, self.a, self.b, retire=[self.retire]), 2)
        self.assertFalse(self.live.exists())
        self.assertEqual(self.install(retire=[self.retire]), 2)
        self.assertEqual(self.install(retire=[self.retire]), 0)
        self.assertEqual(self.old.read_bytes(), launcher("../current/index.html"))
        self.assertEqual(self.old.with_name("archived-"+self.old_digest+".html").read_bytes(), specimen("0088"))
        self.assertEqual(self.live.read_bytes(), specimen("0091"))
        self.assertEqual((self.root/"Start.html").read_bytes(), launcher("current/index.html"))
        a = write(self.root/"c.html", specimen("0092"))
        b = write(self.root/"d.html", specimen("0092"))
        self.assertRaises(ValueError, promote, self.root, self.root, a, b, apply=True)
        digest = sha256(self.live.read_bytes()).hexdigest()
        self.assertEqual(promote(self.root, self.root, a, b, previous=digest, apply=True), 1)
        self.assertEqual(self.live.with_name("archived-"+digest+".html").read_bytes(), specimen("0091"))
        self.assertEqual(self.live.read_bytes(), specimen("0092"))
        print("Dry run, bookmark, exact archived pages, idempotent re-run and next promotion.")

    def test_upgrade_launcher(self):
        old = launcher("current/index.html", legacy=True)
        start = write(self.root/"Start.html", old)
        data = write(self.live, specimen("0099")).read_bytes()
        digest = sha256(data).hexdigest()
        saved = self.root/(".archived-start-"+sha256(old).hexdigest()+".html")
        a = write(self.root/"next-a.html", specimen("0103"))
        b = write(self.root/"next-b.html", specimen("0103"))

        def promote_pair(apply, upgrade=True):
            return promote(self.root, self.root, a, b, previous=digest, apply=apply,
                           upgrade_launcher=upgrade)

        self.assertRaises(FileExistsError, promote_pair, True, False)
        self.assertEqual(promote_pair(False), 2)
        self.assertFalse(saved.exists())
        self.assertEqual(start.read_bytes(), old)
        self.assertEqual(self.live.read_bytes(), data)
        self.assertEqual(promote_pair(True), 2)
        self.assertEqual(promote_pair(True), 0)
        self.assertEqual(saved.read_bytes(), old)
        self.assertEqual(start.read_bytes(), launcher("current/index.html"))
        for mode in [b"#brakes", b"#slide", b"#geared", b"#suspension", b"#crosslevel",
                     b"#separation", b"#sheet"]:
            self.assertIn(mode, start.read_bytes())
            self.assertNotIn(mode, old)
        self.assertEqual(launcher("../current/index.html"), launcher("../current/index.html", legacy=True))
        print("Launcher-only mode additions, exact original preserved, preview and repeat.")

    def test_launcher_preflight(self):
        old = launcher("current/index.html", legacy=True)
        for case in ("altered", "occupied", "linked", "missing", "wrong-backup"):
            root = self.root/case
            live = write(root/"current/index.html", specimen("0099"))
            previous = sha256(live.read_bytes()).hexdigest()
            start = root/"Start.html"
            saved = root/(".archived-start-"+sha256(old).hexdigest()+".html")
            if case == "altered":
                write(start, old+b" ")
            elif case == "linked":
                start.symlink_to(write(root/"copy", old))
            elif case == "occupied":
                write(start, old)
                write(saved, old)
            elif case == "wrong-backup":
                write(start, launcher("current/index.html"))
                write(saved, old+b" ")
            a = write(root/"next-a", specimen("0103"))
            b = write(root/"next-b", specimen("0103"))
            self.assertRaises((ValueError, FileExistsError), promote, root, root, a, b,
                              previous=previous, apply=True, upgrade_launcher=True)
            self.assertEqual(live.read_bytes(), specimen("0099"))
        print("Launcher alias, missing, changed or occupied archive stopped before viewer promotion.")

    def test_verification_bookmarks(self):
        self.install()
        old = write(self.root/"verification-0091-final-a/index.html", self.a.read_bytes())
        digest = sha256(self.a.read_bytes()).hexdigest()
        retire = ["verification-0091-final-a="+digest]
        a = write(self.root/"c.html", specimen("0092"))
        b = write(self.root/"d.html", specimen("0092"))
        def upgrade(**kw):
            return promote(self.root, self.root, a, b, previous=digest, apply=True, **kw)
        self.assertRaises(ValueError, upgrade, retire=["verification-0091-final-a="+self.old_digest])
        write(self.root/"verification-0090-final-a/index.html", self.a.read_bytes())
        self.assertRaises(ValueError, upgrade, retire=["verification-0090-final-a="+digest])
        self.assertEqual(self.live.read_bytes(), specimen("0091"))
        self.assertEqual(upgrade(retire=retire), 2)
        self.assertEqual(upgrade(retire=retire), 0)
        self.assertEqual(old.read_bytes(), launcher("../current/index.html"))
        self.assertEqual(old.with_name("archived-"+digest+".html").read_bytes(), specimen("0091"))
        self.assertRaises(ValueError, self.install, previous=sha256(a.read_bytes()).hexdigest())
        self.assertEqual(self.live.read_bytes(), specimen("0092"))
        print("Verified previous repeats, preserved originals, refused mismatched names and downgrade.")

    def test_missing_current_archive(self):
        self.install()
        self.assertRaises(ValueError, self.install, previous=self.old_digest)
        self.assertRaises(ValueError, self.install, previous="../wrong")
        self.assertEqual(self.live.read_bytes(), specimen("0091"))

    def test_refusals(self):
        self.assertRaises(ValueError, identity, self.a.read_bytes()+b"changed")
        self.assertRaises(ValueError, promote, self.root, self.root, self.a, self.a, apply=True)
        self.assertRaises(ValueError, promote, self.root, self.root, self.a, self.old, apply=True)
        for item in ["mojave", "us-runs", "../other", "current", "mojave-f3d"]:
            self.assertRaises(ValueError, self.install, retire=[item+"="+self.old_digest])
        self.assertRaises(ValueError, self.install, retire=[self.retire, self.retire])
        self.assertRaises(ValueError, self.install, retire=["mojave-axles="+"0"*64])
        (self.root/"mojave-sierra").symlink_to(self.old.parent, target_is_directory=True)
        self.assertRaises(ValueError, self.install, retire=["mojave-sierra="+self.old_digest])
        write(self.root/"Start.html", b"unrelated")
        self.assertRaises(FileExistsError, self.install, retire=[self.retire])
        self.assertFalse(self.live.exists())
        self.assertEqual(self.old.read_bytes(), specimen("0088"))
        print("Refused substitutions, aliasing, pinned folders, symlinks and launcher collisions.")

    def test_interrupted_stage(self):
        build = identity(self.a.read_bytes())[1]
        path = write(self.live.with_name("incoming-"+build+".html"), b"partial")
        self.assertRaises(FileExistsError, self.install, retire=[self.retire])
        self.assertFalse(self.live.exists())
        self.assertEqual(path.read_bytes(), b"partial")
        self.assertEqual(self.old.read_bytes(), specimen("0088"))
        print("Existing partial export untouched, no stale publication.")

    def test_orphaned_bookmark(self):
        folder = self.root/"mojave-coupled"
        write(folder/"index.html", launcher("../current/index.html"))
        entry = "mojave-coupled="+self.old_digest
        self.assertRaises(ValueError, self.install, retire=[entry])
        write(folder/("archived-"+self.old_digest+".html"), b"other bytes")
        self.assertRaises(ValueError, self.install, retire=[entry])
        self.assertFalse(self.live.exists())
        print("Refused an existing bookmark without its exact prior contents.")


    def test_source(self):
        pin = LEGACY["us-runs"]
        redirect = launcher("../current/index.html")
        for name, data in [("changed", redirect+b" "), ("stale", redirect),
                           ("link", redirect), ("missing", redirect)]:
            path = write(self.root/name/"us-runs/index.html", data)
            backup = path.with_name(f"archived-{pin}.html")
            if name == "link":
                backup.symlink_to(self.old)
            elif name != "missing":
                write(backup, b"unrelated")
            self.assertRaises(ValueError, source_path, path, pin)
        self.assertRaises(ValueError, self.install, forward_legacy=True)
        self.assertFalse(self.live.exists())
        print("Unknown launcher bytes, absent, substituted and symlinked backups refused.")

    @unittest.skipUnless(os.getenv("FRR_LEGACY_ROOT") and os.getenv("FRR_STANDALONE"),
                         "requires both installed editions")
    def test_rebuild(self):
        import mojave
        import twin
        root = Path(os.environ["FRR_LEGACY_ROOT"])
        standalone = Path(os.environ["FRR_STANDALONE"])
        for base, target in [(None, root/"current/index.html"),
                             (root/"mojave/index.html", standalone)]:
            source, model = mojave.inputs(root, base)
            rendered = mojave.page(source, model, twin.THREE)
            self.assertEqual(sha256(rendered).digest(), sha256(target.read_bytes()).digest())
            print("Rebuilt from preserved inputs", target, sha256(rendered).hexdigest())

    @unittest.skipUnless(os.getenv("FRR_LEGACY_ROOT"), "requires installed national viewer and inputs")
    def test_migration(self):
        # Fresh SSD copies of all seven real inputs. The last entry
        # deliberately fails after the others have passed preflight.
        data = Path(os.environ["FRR_LEGACY_ROOT"])
        current = (data/"current/index.html").read_bytes()
        home = self.root/"national"
        root = home/"terrain"
        live = write(root/"current/index.html", current)
        a = write(root/"build-a/index.html", current)
        b = write(root/"build-b/index.html", current)
        write(home/"Start.html", launcher("terrain/current/index.html"))
        write(root/"us-runs/lines-CA.js", (data/"us-runs/lines-CA.js").read_bytes())
        originals = {name: source_path(data/name/"index.html", pin).read_bytes()
                     for name, pin in LEGACY.items()}
        self.assertEqual(len(originals), 7)
        for name, content in originals.items():
            if name != "mojave":
                write(root/name/"index.html", content)

        def migrate(first=a, repeat=b, apply=True):
            return promote(root, home, first, repeat, forward_legacy=True, apply=apply)

        self.assertRaises(ValueError, migrate, live)
        self.assertRaises(ValueError, migrate, a, a)
        self.assertRaises(ValueError, migrate, self.a, self.b)
        wrong = write(root/"mojave/index.html", originals["twin"])
        self.assertRaises(ValueError, migrate)
        first = root/"twin/index.html"
        self.assertEqual(first.read_bytes(), originals["twin"])
        move_unused(wrong, wrong.with_name("wrong-page.html"))
        write(wrong, originals["mojave"])
        archive = wrong.with_name("archived-"+LEGACY["mojave"]+".html")
        write(archive, b"partial")
        self.assertRaises(FileExistsError, migrate)
        self.assertEqual(first.read_bytes(), originals["twin"])
        move_unused(archive, archive.with_name("partial.html"))
        self.assertEqual(migrate(apply=False), 7)
        self.assertEqual(first.read_bytes(), originals["twin"])
        self.assertEqual(migrate(), 7)
        self.assertEqual(migrate(), 0)
        self.assertEqual(live.read_bytes(), current)
        for name, original in originals.items():
            index = root/name/"index.html"
            self.assertEqual(index.read_bytes(), launcher("../current/index.html"))
            saved = source_path(index, LEGACY[name])
            self.assertEqual(original, saved.read_bytes())
            self.assertEqual(saved.name, "archived-"+sha256(original).hexdigest()+".html")
        move_unused(archive, archive.with_name("preserved.html"))
        self.assertRaises(ValueError, migrate)
        print("Seven genuine sources preserved. Wrong target, late failure, partial backup and re-run checked.")


if __name__ == "__main__":
    unittest.main()
