"""Offline controls for SRC-CA-004. No publisher requests or retained source rows."""
import contextlib
import copy
import io
import unittest

import tc_crossings as tc
import tc_replay as replay


def catalogue():
    rows = []
    for rid, kind, role, language, name, size in tc.RESOURCES.values():
        rows.append(dict(id=rid, package_id=tc.PACKAGE, format=kind, state="active",
                         language=language, resource_type=role, size=size,
                         url=f"https://open.canada.ca/data/dataset/{tc.PACKAGE}/resource/{rid}/download/{name}"))
    return dict(organization={"name": "tc", "id": "AEAE485F-42DE-4D33-AFA3-F8A3A76FC663"},
                id=tc.PACKAGE, name=tc.PACKAGE, state="active", private=False, restrictions="unrestricted",
                license_id="ca-ogl-lgo", license_url=tc.LICENCE,
                title_translated={"en": "Grade Crossings Inventory"}, resources=rows)


class InventoryTests(unittest.TestCase):
    def test_package_and_resource_ids_are_exact(self):
        package = catalogue()
        self.assertEqual(set(tc.inventory(package)), {"licence", "preamble", "dictionary", "english"})
        for key, value in [("id", tc.PACKAGE[:8]), ("license_url", tc.LICENCE + "/other"),
                           ("restrictions", "restricted"), ("private", True)]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                tc.inventory(dict(package, **{key: value}))
        rows = package["resources"]
        for key, value in [("language", ["fr"]), ("id", rows[2]["id"][:8]),
                           ("url", rows[2]["url"] + "?redirect=foreign"), ("size", 0)]:
            with self.subTest(field=key), self.assertRaises(ValueError):
                tc.inventory(dict(package, resources=rows[:2] + [dict(rows[2], **{key: value})]))
        with self.assertRaises(ValueError):
            tc.inventory(dict(package, resources=rows + rows))

    def test_no_query_or_opaque_members_in_reports(self):
        terminal = "https://opencanada.blob.core.windows.net/opengovprod/resources/fixture"
        self.assertEqual(tc.safe_url(terminal + "?private=value#other"), terminal)
        self.assertEqual(tc.safe_url(tc.METADATA), tc.METADATA)
        with self.assertRaises(ValueError):
            tc.unique([("one", True), ("one", True)])
        with self.assertRaisesRegex(ValueError, "boundary"):
            replay.lineage(dict.fromkeys(replay.FIELDS | {"extra"}), {})

    def test_month_labels_never_replace_own_retrieval(self):
        at = tc.millis("2026-12-31T06:54:34.094181+00:00")
        self.assertEqual(at, 1798700074095)
        with self.assertRaises(ValueError):
            tc.millis("2026-12-31T06:54:34.094181")
        report = dict(frame_as_of="2022-12-05", count_period=None, recorded=at + 1,
                      available=at, at=at, before=[at - 1, 250], reconstructed=True)
        replay.observation_time(report, at, at + 1)
        for change in [dict(frame_as_of="2024-12-09"), dict(count_period="2023"),
                       dict(before=[at - 1, 251]), dict(available=at - 1), dict(reconstructed=False)]:
            with self.assertRaises(ValueError):
                replay.observation_time({**report, **change}, at, at + 1)

    def test_independent_units_and_gaps(self):
        row = dict(zip(replay.PERMITTED, ("1", "Private", "P", "1.001", "A, B", "15.86", "50", "-")))
        result = replay.project(row, {replay.address(row): 2})
        self.assertEqual(result["trains_daily"]["value"], {"Reported": {"num": 793, "den": 50}})
        self.assertEqual(result["train_max_mph"]["value"], {"Reported": 50})
        self.assertEqual(result["tracks"]["value"], "Unknown")
        self.assertTrue(result["shared_address"])
        self.assertEqual(replay.cell("", int)["value"], "Blank")
        self.assertEqual(replay.cell("0", int)["value"], {"Reported": 0})

    def test_each_plant_changes_only_the_intended_case(self):
        original = dict(frame_as_of="2022-12-05", count_period=None, recorded=6, available=5, at=5,
                        before=[4, 250], reconstructed=True,
                        controls={"permitted": replay.SAMPLE, "restricted": replay.SAMPLE,
                                  "schema": "RC-275 crossing schema",
                                  "duplicate": "RC-275 duplicate crossing identifier",
                                  "range": "RC-275 invalid crossing field"})
        for plant in ["", *replay.PLANTS]:
            case = copy.deepcopy(original)
            if plant:
                diagnostic = io.StringIO()
                with contextlib.redirect_stderr(diagnostic):
                    replay.inject(case, plant)
                self.assertEqual(diagnostic.getvalue(), "MUTANT_ACTIVATED: " + plant + "\n")
            failed = []
            for name in replay.REPLAY[4:]:
                try:
                    if name == "availability":
                        replay.observation_time(case, 5, 6)
                    else:
                        replay.check_control(case["controls"], name)
                except ValueError:
                    failed.append(name)
            self.assertEqual(failed, [replay.PLANTS[plant]] if plant else [])


if __name__ == "__main__":
    unittest.main()
