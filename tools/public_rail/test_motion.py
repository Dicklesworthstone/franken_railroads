"""Verify standalone motion exports against the original BDX-0085 inputs."""
from hashlib import sha256
import os
from pathlib import Path
import unittest

import capture
import mojave
import publish


def block(html, name):
    marker = 'id="' + name + '">'
    return html.split(marker, 1)[1].split("</script>", 1)[0]


class Repack(unittest.TestCase):
    def test_repack(self):
        # A different existing file must fail before any HTML is parsed.
        self.assertRaisesRegex(ValueError, "SHA-256", mojave.repack, Path(__file__))
        here = Path(__file__).parent.resolve()
        self.assertRaisesRegex(ValueError, "bad export", mojave.render, here, "../bad", None, here)
        self.assertRaises(FileExistsError, mojave.render, here.parent, here.name, None, here)
        print("Rejected unpinned source, traversal and existing destination.")

    @unittest.skipUnless(all(os.getenv(key) for key in
                            ("FRR_MOJAVE_BASE", "FRR_TWIN", "FRR_TWIN_REPEAT")),
                         "requires original and both fresh motion exports")
    def test_motion_exports(self):
        source = publish.source_path(Path(os.environ["FRR_MOJAVE_BASE"]), mojave.MOJAVE)
        original = capture.verified(source, mojave.MOJAVE).decode()
        files = [Path(os.environ[key])/"index.html" for key in ("FRR_TWIN", "FRR_TWIN_REPEAT")]
        self.assertFalse(files[0].samefile(files[1]))
        self.assertTrue(all(not p.samefile(source) for p in files))
        page = files[0].read_bytes()
        self.assertEqual(sha256(page).digest(), sha256(files[1].read_bytes()).digest())
        html = page.decode()
        self.assertEqual(block(original, "payload"), block(html, "payload"))
        self.assertNotIn('<script src=', html)
        self.assertIn('id="speedChart"', html)
        adapted = capture.decode(block(html, "relief").encode(), files[0])
        self.assertIs(adapted.pop("standalone"), True)
        self.assertEqual(capture.decode(block(original, "relief").encode(), source), adapted)
        print("Identical standalone pages, intact equipment, all source stations and tiles", sha256(page).hexdigest())
