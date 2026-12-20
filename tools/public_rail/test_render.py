"""BDX-0089. The offline packager may never silently switch runtime."""
from pathlib import Path
from unittest import TestCase

import twin


class Package(TestCase):
    def test_packaging(self):
        args = twin.render_flags(twin.THREE)
        self.assertIn("--loader:.wasm=binary", args)
        with self.assertRaises(FileNotFoundError):
            twin.render_flags(twin.THREE, root=Path(__file__).parent)
        path = twin.F3D / "out/browser-probe/f3d_runtime_bg.wasm"
        # The real glue exists, so substituting it for the Wasm must fail by hash.
        with self.assertRaisesRegex(ValueError, "SHA-256 mismatch"):
            twin.capture.verified(path.with_name("f3d_runtime.js"), twin.ASSETS[str(path.relative_to(twin.F3D))])
        print("Verified pinned r186 inputs, renderer entry, Wasm and JS. Rejected missing and substituted package.")
