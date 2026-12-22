"""BDX-0089. The offline packager may never silently switch runtime."""
from pathlib import Path
import os
from tempfile import mkdtemp
from unittest import TestCase

import twin


class Package(TestCase):
    def test_native_work_inputs(self):
        source = twin.HERE.parent.parent/"fixtures/shortline"
        twin.check_work_inputs(source)
        # Even a byte that preserves the decoded card changes the native input.
        files = ("work-windows", "work-boundaries", "work-starts", "through-freight",
                 "retimed-freight", "replay-equipment", "power-pool",
                 "replay-fuel", "replay-crews", "replay-crew-pay")
        for name in files:
            folder = Path(mkdtemp(dir=Path(os.environ["BUILD_SSD"])/"scratch"))
            for card in files:
                file = card+".json"
                twin.stage_file(folder/file, (source/file).read_bytes()+(b" " if card == name else b""))
            with self.assertRaisesRegex(ValueError, rf"{name}\.json: SHA-256 mismatch"):
                twin.check_work_inputs(folder)
        print("Four native datasets and six input cards pinned against byte changes.")

    def test_packaging(self):
        args = twin.render_flags(twin.THREE)
        self.assertIn("--loader:.wasm=binary", args)
        package, = [Path(arg.split("=", 1)[1]) for arg in args if arg.startswith("--alias:f3d-package=")]
        for name, digest in twin.ASSETS.items():
            twin.capture.verified(package/Path(name).name, digest)
        with self.assertRaises(FileNotFoundError):
            twin.render_flags(twin.THREE, root=Path(__file__).parent)
        # The real glue exists, so substituting it for the Wasm must fail by hash.
        with self.assertRaisesRegex(ValueError, "SHA-256 mismatch"):
            twin.capture.verified(package/"f3d_runtime.js", twin.ASSETS["out/browser-probe/f3d_runtime_bg.wasm"])
        print("Verified pinned r186 inputs, renderer entry, Wasm and JS. Rejected missing and substituted package.")

    def test_rotated_browser_probe(self):
        root = Path(mkdtemp(prefix="rail-render-", dir=Path(os.environ["BUILD_SSD"])/"scratch"))
        inputs = twin.probe_inputs(twin.F3D)
        js, wasm = "f3d_runtime.js", "f3d_runtime_bg.wasm"
        live = root/"out/browser-probe"
        old = live/"previous-20261221T061904Z"
        old.mkdir(parents=True)
        twin.stage_file(live/js, inputs[js])
        twin.stage_file(live/wasm, inputs[js])
        twin.stage_file(old/wasm, inputs[wasm])
        # Each pin exists somewhere, but the two files belong to different builds.
        with self.assertRaisesRegex(ValueError, "no complete"):
            twin.probe_inputs(root)
        bogus = live/"previous-untagged"
        bogus.mkdir()
        for name, data in inputs.items():
            twin.stage_file(bogus/name, data)
        (live/"previous-20261221T061905Z").symlink_to(bogus, target_is_directory=True)
        (old/js).symlink_to(live/js)
        with self.assertRaisesRegex(ValueError, "no complete"):
            twin.probe_inputs(root)
        archive = live/"previous-20261221T061906Z"
        archive.mkdir()
        for name, data in inputs.items():
            twin.stage_file(archive/name, data)
        self.assertEqual(twin.probe_inputs(root), inputs)
        with self.assertRaisesRegex(ValueError, "changed renderer input"):
            twin.stage_file(live/wasm, inputs[wasm])
        self.assertEqual((live/wasm).read_bytes(), inputs[js])
        with self.assertRaisesRegex(ValueError, "changed renderer input"):
            twin.stage_file(old/js, inputs[js])
        print("Exact rotated pair recovered. Mixed builds, untagged copies, links and stage collisions refused.")
