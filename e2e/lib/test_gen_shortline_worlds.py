"""BD-0082 comparator tests. Only the hosted run builds both real workspaces."""

from copy import deepcopy
import tomllib
import unittest

from gen_shortline_worlds import (ROOT, WORLDS, PROFILE, citations, clean_workspace,
                                  digest, observe_rebuild)


class Comparisons(unittest.TestCase):
    def setUp(self):
        # Unit inputs for the predicates, using the actual declared physical
        # and yard digests. Stand-in commitments here never count as a build.
        cards = [tomllib.loads((ROOT / f"crates/frr-gen/cards/{name}-v1.toml").read_text())
                 for name in WORLDS]
        physical = cards[0]["physical"]
        yard = cards[1]["yard_digest"]
        self.balance = {k.split(":")[0]: v for k, v in physical.items()}
        pair = {"shortline_world": "1"*64, "mini_world": "2"*64, "shortline_card": "3"*64,
                "mini_card": "4"*64, "physical": physical}

        def report(card, name):
            return dict(card=card["id"], status="built", claims=[], seed=42, use_case="discovery",
                        workspace_sha256=digest(ROOT / "Cargo.toml"),
                        lineage={"parameters": card["parameters"]}, comparison=deepcopy(pair),
                        world_digest=pair[f"{name}_world"], world_commitment=pair[f"{name}_world"],
                        world_card_digest=pair[f"{name}_card"], fx_path_digest="5"*64,
                        yard_digest=yard, shortline_yard_digest=yard, fx_flat_1_digest=yard,
                        table_digests={"yard": yard}, hazard_digest="6"*64, shortline_hazard_digest="6"*64)

        self.full = report(cards[0], "shortline")
        self.full["physical_cards"] = physical
        self.mini = report(cards[1], "mini")
        self.assertEqual(self.errors(), [])

    def errors(self):
        return citations(self.full, self.mini, self.balance)["citation_errors"]

    def test_omit_card_citation(self):
        del self.mini["comparison"]["physical"][PROFILE]
        self.assertEqual(self.errors(), ["gen:shortline-mini/v1.comparison"])

    def test_substituted_balancing_fixture(self):
        self.balance["tedb"] = "a"*64
        self.assertIn("physical", self.errors())

    def test_consistent_but_unrelated_mini(self):
        self.mini.update(hazard_digest="b"*64, shortline_hazard_digest="b"*64,
                         world_digest="c"*64, world_commitment="c"*64)
        self.mini["comparison"]["mini_world"] = self.mini["world_digest"]
        self.assertEqual(set(self.errors()), {"gen:shortline-mini/v1.hazard", "gen:shortline/v1.comparison"})

    def test_yard_table_and_fx_omission(self):
        self.mini["table_digests"]["yard"] = "d"*64
        del self.full["fx_path_digest"]
        self.assertEqual(set(self.errors()), {"gen:shortline/v1.digests", "gen:shortline-mini/v1.yard"})

    def test_clean_build_requires_second_manifest_and_all_tables(self):
        with self.assertRaisesRegex(ValueError, "original checkout"):
            clean_workspace(ROOT)
        old = self.full
        clean = dict(old, workspace_sha256="e"*64)
        for new, built, equal in [
            (clean, True, True), (old, False, False),
            (dict(clean, table_digests={}), True, False),
            (dict(clean, status="refused"), False, False),
            (dict(clean, world_commitment="f"*64), True, False),
        ]:
            with self.subTest(changed=[k for k in new if new[k] != clean[k]]):
                result = dict(workspace_sha256=clean["workspace_sha256"], built=[], matched=[], commitments={})
                observe_rebuild(result, "shortline", old, new)
                self.assertEqual(result["built"], ["shortline"] if built else [])
                self.assertEqual(result["matched"], ["shortline"] if equal else [])


if __name__ == "__main__":
    unittest.main()
