"""Regression tests for the adapter-free export used by BD-0328."""

import tomllib
import unittest

from gen_clean_checkout import ROOT, export_inputs, subset_lock, subset_manifest


class ExportTests(unittest.TestCase):
    def test_clean_export_carries_only_the_embedded_shortline_book(self):
        _, members = subset_manifest((ROOT / "Cargo.toml").read_text())
        paths = export_inputs(members)
        self.assertIn("crates/frr-gen", paths)
        books = [p for p in paths if p.split("/")[0] == "scenarios"]
        self.assertEqual(books, ["scenarios/shortline-1/instrument_book.toml"])
        book = tomllib.loads((ROOT / books[0]).read_text())
        self.assertEqual(book["demurrage"]["terms"]["serving_class"], "class_iii")

    def test_omitted_parser_leaves_no_materialization_path(self):
        text = """[workspace]
members = ["crates/frr-gen", "crates/frr-cli", "crates/frr-ingest", "crates/frr-net"]
[workspace.dependencies]
frr-gen = { path = "crates/frr-gen" }
frr-ingest = { path = "crates/frr-ingest", default-features = false }
alias = { package = "frr-net", path = "crates/frr-net" }
frr-net-schema = { path = "crates/frr-net-schema" }
serde = { version = "1", features = ["derive"] }
"""
        output, members = subset_manifest(text)
        self.assertEqual(members, ["crates/frr-gen"])
        original = tomllib.loads(text)["workspace"]["dependencies"]
        deps = tomllib.loads(output)["workspace"]["dependencies"]
        self.assertEqual(deps, {k: original[k] for k in ("frr-gen", "frr-net-schema", "serde")})
        self.assertEqual(subset_manifest(output), (output, members))

    def test_reachable_adapter_is_not_silently_pruned(self):
        lock = """version = 4
[[package]]
name = "frr-gen"
version = "0.1.0"
dependencies = ["frr-ingest"]
[[package]]
name = "frr-ingest"
version = "0.1.0"
"""
        with self.assertRaisesRegex(ValueError, "frr-ingest"):
            subset_lock(lock, ["frr-gen"])
        self.assertEqual(subset_lock(lock, ["frr-gen", "frr-ingest"]), lock)


if __name__ == "__main__":
    unittest.main()
