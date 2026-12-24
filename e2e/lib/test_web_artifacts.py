"""BDX-0127. Small input fixtures for the replay reader, never browser evidence."""

import shutil
import sys
import tempfile
import unittest
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from web_artifacts import BrowserRun, read, save, sha


class ReplayFiles(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.run_dir = Path(tempfile.mkdtemp(prefix="frr-web-replay-"))
        print("Replay parser fixtures", cls.run_dir)
        cls.job = BrowserRun("unit", "portal", "portal-browser.cjs", {"entries": ["one"], "controls": ["two"]},
                            {}, None, None, None)
        cls.rows = {}
        site = cls.run_dir / cls.job.first / "site"
        for step in cls.job.cases:
            folder = cls.run_dir / step
            folder.mkdir()
            labels = ["browser"]
            if step == cls.job.first:
                labels.insert(0, "build")
                site.mkdir()
                (site / "index.html").write_text("unit fixture")
                save(folder / "site.json", {"index.html": sha(site / "index.html")})
            calls = []
            for label in labels:
                command = (["bun", "run", "build"] if label == "build" else
                           ["node", str(cls.job.driver), step, str(site), str(folder)])
                call = dict(argv=command, cwd="unit", exit=0)
                calls.append(call)
                save(folder / (label + ".invocation.json"), call)
                for stream in ("stdout", "stderr"):
                    (folder / (label + "." + stream)).write_bytes(b"")
            save(folder / "browser.json", {"unit": step})
            save(folder / "events.jsonl", {"name": step})
            (folder / "chart-example.png").write_bytes(b"parser fixture, not a screenshot")
            save(folder / "checks.json", {"checked": 1, "violations": 0})
            refs = {str(p.relative_to(cls.run_dir)): sha(p) for p in folder.iterdir() if p.is_file()}
            cls.rows[step] = dict(step=step, replay=refs, calls=calls, site_sha256=sha(site.parent / "site.json"),
                                  **read(folder / "checks.json"))

    def test_replay_binds_build_and_browsers(self):
        for step, row in self.rows.items():
            with self.subTest(step=step):
                self.job.verify_files(self.run_dir, row)
                print("checked", step, "with", len(row["calls"]), "child commands and", len(row["replay"]), "files")

    def test_missing_replay_reference(self):
        for key in self.rows["controls"]["replay"]:
            with self.subTest(file=key):
                row = deepcopy(self.rows["controls"])
                del row["replay"][key]
                with self.assertRaisesRegex(ValueError, "missing|incomplete"):
                    self.job.verify_files(self.run_dir, row)

    def test_changed_replay(self):
        row = deepcopy(self.rows["controls"])
        row["replay"]["controls/browser.json"] = sha(self.run_dir / "entries/browser.json")
        with self.assertRaisesRegex(ValueError, "changed replay input"):
            self.job.verify_files(self.run_dir, row)

    def test_site_bytes_must_match_roster(self):
        # The saved roster and its hash can survive edits to the actual page.
        for change in ("edited", "extra"):
            with self.subTest(change=change):
                run = Path(tempfile.mkdtemp(prefix="frr-altered-site-"))
                copy = shutil.copytree(self.run_dir / "entries", run / "entries")
                file = "index.html" if change == "edited" else "other.html"
                (copy / "site" / file).write_text("different site")
                with self.assertRaisesRegex(ValueError, "changed site files"):
                    self.job.verify_files(run, self.rows["entries"])

    def test_escaped_replay(self):
        # A relative link outside the step must fail even with a matching hash.
        test_dir = Path(tempfile.mkdtemp(prefix="frr-escaped-replay-"))
        for step in self.rows:
            (test_dir / step).symlink_to(self.run_dir / step, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "outside"):
            self.job.verify_files(test_dir, self.rows["controls"])
        linked = Path(tempfile.mkdtemp(prefix="frr-linked-site-"))
        copy = shutil.copytree(self.run_dir / "entries", linked / "entries")
        (copy / "site" / "linked").symlink_to(self.run_dir / "controls", target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "linked site file"):
            self.job.verify_files(linked, self.rows["entries"])

    def test_child_commands_must_match(self):
        for step in self.rows:
            for change in ("omitted", "different input", "changed exit"):
                with self.subTest(step=step, change=change):
                    row = deepcopy(self.rows[step])
                    if change == "omitted":
                        row["calls"].pop(0)
                    elif change == "different input":
                        row["calls"][-1]["argv"][2] = "another-step"
                    else:
                        row["calls"][-1]["exit"] = 2
                    with self.assertRaisesRegex(ValueError, "child commands"):
                        self.job.verify_files(self.run_dir, row)


if __name__ == "__main__":
    unittest.main()
