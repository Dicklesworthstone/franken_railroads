"""BDX-0091. Real files in a fresh scratch tree, with no cleanup or clobber."""
from hashlib import sha256
import os
from pathlib import Path
from tempfile import mkdtemp
import unittest

from publish import identity, launcher, promote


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


if __name__ == "__main__":
    unittest.main()
