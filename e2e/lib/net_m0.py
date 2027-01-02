"""BD-0041. Reopen the six Roadbed runs before joining their PO evidence.

Only exact libtest case names count. Compiled mutations must also fail the
specified case after activation. Inline adversaries are tests which *reject*
a malformed input, so their discriminating assertions must pass normally.
"""

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import net_licence as licence

check = licence.check
STEPS = ("licence", "carrier", "replay", "valid_time", "rights", "linkage")
POS = ((1, 2), (12, 13), (3, 4, 14, 15), (7,), (16, 17), (18,))
HASH = r"[0-9a-f]{64}"
NA = "fixtures/ingest/SRC-NA-00"
NARN = [NA + n + "/1.0/page-1.json" for n in "12"]
IOWA = [f"fixtures/net/linkage/iowa-{file}.gz"
        for file in ("lines.jsonl", "nodes.jsonl", "crossings.csv")]
FIXTURES = (
    NARN + ["crates/frr-cli-sa/tests/net_licence/stores.rs",
            "crates/frr-cli-sa/tests/net_licence/build.rs"],
    NARN + IOWA + ["fixtures/permanent/f-lin-6-anchorless-triangle/data.toml",
                   "crates/frr-net/tests/support/coverage_proofs.rs"],
    NARN + ["crates/frr-net/tests/support/replay.rs", "crates/frr-net/tests/replay/m0.rs",
            "crates/frr-net/tests/rights/m0.rs"],
    ["crates/frr-net/tests/ledger.rs", "crates/frr-net/tests/ledger/m0.rs"],
    ["fixtures/net/rights/m0.json", "fixtures/ingest/SRC-US-032/1.0/input.xlsx",
     "crates/frr-cli/tests/net_m0_rights/railway.rs", "crates/frr-cli/tests/net_m0_rights/parity.rs",
     "crates/frr-cli/tests/net_m0_rights/canada.rs", "crates/frr-cli/tests/net_m0_rights/queries.rs",
     "crates/frr-cli/tests/net_m0_rights/manifest.rs"],
    IOWA + ["crates/frr-net/tests/support/linkage/iowa.rs",
            "crates/frr-net/tests/support/linkage/m0.rs"],
)
# Every case below is required. Keep the module path to disambiguate
# tests with the same last component in different integration targets.
CARRIER = {
    "flin6_closed_triangle_root_invariant": 3,
    "flin7a_self_loop_oriented": 1,
    "flin7b_parallel_degree2_two_links": 2,
    "flin7c_cut_arc_distinct_ids": 1,
}
REPLAY = {
    "m0::flin3_merge_control_both_orders": (3, 2),
    "m0::flin3_realign_control_both_orders": (2, 2),
    "m0::order_dependent_accept": (2, 3),
}


def names(module, words):
    return [f"{module}::{word}" for word in words.split()]


def target(package, binary, cases):
    return (package, binary), sorted(cases)


SUITES = (
    dict([
        target("frr-cli-sa", "net_licence", licence.CASES - {"po_net1_human_session"}),
        target("frr-net", "replay", ["po_net1_human_session"]),
        target("frr-net-sa", "firewall", ["store_separation", "taint_by_could_read"]),
    ]),
    dict([target("frr-net", "carrier_proofs", list(CARRIER)
                 + ["closed_links_randomized_metamorphic"]
                 + names("coverage_proofs", """
                     coverage_receipt_check mutant_dup_plus_omission mutant_sum_not_union
                     merge_parallel_is_rejected_even_with_complete_coverage mutant_arc_reversal
                     mutant_seam_loop_span mutant_same_id_geometry_revision
                     parity_passes_coverage_fails iowa_partition_recovers_every_source_interval
                 """))]),
    dict([
        target("frr-net", "replay", list(REPLAY) + names("m0", """
            po_net3_s2_ledger_check po_net3_pending_blocks_promotion
            po_net4_exact_split_merge_rekey po_net4_resurvey_not_failure
            flin1_jaccard_09048 flin1_recovery_99pct flin2_kill_net2_fires flin2_recovery_99pct
            flin3_precision_report one_sided_rekey reuse_offsets_changed_geometry po_net14_three_numbers
        """)),
        target("frr-net", "rights", names("m0", """
            flin4_two_parties_two_rights po_net15_party_relation_property
        """)),
    ]),
    dict([target("frr-net", "ledger", names("m0", """
        lint_every_claim flin5_base_notafter_sep flin5_base_metadata_open flin5_instrument_exact
        flin5_date_only_between flin5_enclosing_lag_between flin5_real_instrument_pair
        historical_cut_before_after endpoint_1000_handoff_round_trip
        endpoint_instrument_start_observed_end release_dates_between statistical_lag_encloses
        publication_in_valid single_basis_both_ends
    """))]),
    dict([target("frr-cli", "net_m0_rights",
                 names("parity", """
                     bnsf_2025_known_answer double_count_canada fractional_joint_length
                     owned_unoperated_in_operated extra_main_track foreign_mileage wrong_operating_class
                     map_tracks3 map_parallel_pair map_cpkc_attribution map_trkrghts_rrowner
                 """) + names("queries", """
                     rv_overhead_local_handoff rv_diamond_no_handoff rv_paso_arrastre_swap
                     rv_short_overhead_vs_long_local rv_handoff_removed_unresolved rv_expired_leg_named
                     rv_validity_1000 rv_end_between_10_11_unresolved rv_destination_substitution
                 """) + names("canada", """
                     ca_zone4b_28km_43tk ca_zone4a_39_43tk ca_swap_distances
                     ca_nearer_junction_missing_s111 ca_agency_finding_positive
                     ca_radial_straddle_unresolved ca_deeming_order_wrong_shipper
                 """) + ["manifest::stub_manifest_digest_bound"])]),
    dict([target("frr-net", "project", names("linkage::m0", """
        receipt_has_denominators_all_kinds denominator_identities grade_separated_not_linked
        yard_centroid_not_linked crossing_yard_separate
    """))]),
)
# In a feature run isolate the named discriminator. The broader §39.6 lane
# still checks the complete integration target against its registry.
FEATURES = {
    "mut-replay-one-sided": "m0::one_sided_rekey",
    "mut-replay-old-offsets": "m0::reuse_offsets_changed_geometry",
    "mut-replay-first-candidate": "m0::order_dependent_accept",
    "mut-replay-combined-rate": "m0::po_net14_three_numbers",
    "mut-rights-merge-marks": "m0::flin4_two_parties_two_rights",
    "mut-rights-centroid-only": "canada::ca_zone4a_39_43tk",
    "mut-rights-far-end-only": "canada::ca_zone4a_39_43tk",
    "mut-linkage-ignore-position": "linkage::m0::grade_separated_not_linked",
    "mut-linkage-yard-centroid": "linkage::m0::yard_centroid_not_linked",
}
INLINE = {
    "copied": "po_net1_mutation_fixture",
    "selected": "po_net1_selection_only_mutant",
    "merge_parallel": "coverage_proofs::merge_parallel_is_rejected_even_with_complete_coverage",
    "mint_v1_min_key": "flin7c_cut_arc_distinct_ids",
    **{case.split("::")[-1]: case for case in (
        names("coverage_proofs", """mutant_dup_plus_omission mutant_sum_not_union
            mutant_arc_reversal mutant_seam_loop_span mutant_same_id_geometry_revision""")
        + names("m0", """release_dates_between statistical_lag_encloses
            publication_in_valid single_basis_both_ends""")
        + names("parity", """double_count_canada fractional_joint_length
            owned_unoperated_in_operated extra_main_track foreign_mileage wrong_operating_class""")
    )},
}


def encoded(value):
    return (json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False)
            + "\n").encode()


def digest(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def one(pattern, output, label):
    hits = re.findall(pattern, output, re.MULTILINE)
    check(len(hits) == 1, f"{label} has {len(hits)} observations")
    return hits[0]


def transcript(output, cases, code, feature=None):
    """Parse the actual test lines and the libtest footer independently."""
    rows = re.findall(r"^test ([\w:]+) \.\.\. (.+)$", output, re.MULTILINE)
    missing = sorted(set(cases) - {name for name, _ in rows})
    check(not missing, f"missing cases {missing}")
    check(sorted(name for name, _ in rows) == sorted(cases), "unexpected or repeated test")
    summary = one(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; "
                  r"0 ignored; 0 measured; \d+ filtered out;", output, "test result")
    activations = re.findall(r"^MUTANT_ACTIVATED: ([^ \n]+)", output, re.MULTILINE)
    failed = 1 if feature else 0
    status = "FAILED" if feature else "ok"
    check(code == (101 if feature else 0) and all(result == status for _, result in rows)
          and summary == (status, str(len(cases) - failed), str(failed)), "wrong test outcome")
    check(set(activations) == ({feature} if feature else set()), "unexpected mutant activation")
    if feature:
        check(cases == [FEATURES[feature]], "failure is not the discriminator")
        check(one(r"^failures:\s*\n    ([\w:]+)\n\ntest result:", output, "failure set")
              == cases[0], "wrong final failure")
        check(f"MUTANT_ACTIVATED: {feature}" in body(output, cases[0]),
              f"{feature} not activated by {cases[0]}")
    return len(activations)


def body(output, case):
    parts = re.split(r"^---- ([\w:]+) stdout ----\n", output, flags=re.MULTILINE)
    bodies = [text for name, text in zip(parts[1::2], parts[2::2]) if name == case]
    check(len(bodies) == 1, f"{case} did not emit one observation")
    return bodies[0]


def ordered(output, cases):
    """Reconstruct every visit from the keys that actually entered the algorithm."""
    results = {}
    for name, width in cases.items():
        text = body(output, name)
        roots = set()
        observations = []
        carrier = cases is CARRIER
        tag = "CARRIER" if carrier else "REPLAY"
        for line in text.splitlines():
            if not line.startswith(f"FRR_NET_{tag}_V1 "):
                continue
            _, mask, left, right, root = line.split()
            check(re.fullmatch(HASH, root) and int(root, 16), f"{name} empty root")
            roots.add(root)
            observations.append([int(mask), left, right])
        check(len(roots) == 1, f"{name} absent or inconsistent roots")
        def keys(value, size):
            group = [int(x) for x in value.split(",")]
            check(len(group) == len(set(group)) == size, f"{name} wrong link set")
            return group
        if carrier:
            check(len(observations) == 2 << width, f"{name} incomplete carrier order runs")
            for index, (mask, order, arcs) in enumerate(observations):
                check((mask, int(order)) == divmod(index, 2), f"{name} missing direction/order")
                first = observations[index - index % 2][2]
                check(keys(arcs, width) == keys(first, width)[::1 - 2 * (index % 2)],
                      f"{name} did not reverse arc order")
        else:
            check(len(observations) == 4, f"{name} missing replay permutations")
            for index, (mask, old, new) in enumerate(observations):
                check(index == mask, f"{name} missing order mask")
                for side, value in enumerate((old, new)):
                    first = observations[0][side + 1]
                    stride = -1 if mask & (1 << side) else 1
                    check(keys(value, width[side]) == keys(first, width[side])[::stride],
                          f"{name} did not reverse side {side}")
        results[name] = {"root": roots.pop(), "runs": observations}
    return results


def twin(output, case):
    before, first, after, last = one(
        rf"^FRR_NET_TWIN_V1 (\d+) ({HASH}) (\d+) ({HASH})$", body(output, case), case)
    check(int(after) == int(before) + 1 and first != last and int(first, 16) and int(last, 16),
          f"{case} invalid TwinVersion transition")
    return {"before": {"seq": int(before), "root": first},
            "after": {"seq": int(after), "root": last}}


def observations(index, outputs, peer, revision):
    if index == 0:
        local = licence.decode("\n".join(outputs.values()))
        local["revision"] = revision
        for name in licence.PHASES:
            licence.phase(name, local)
        check(peer is not None, "PO-NET-2 needs the other ISA's net_licence baseline.json")
        pair = [local, peer] if local["report"]["os"] == "linux" else [peer, local]
        return licence.compare(*pair, revision)
    if index == 1:
        text = outputs["carrier_proofs"]
        table, receipt = one(rf"^test admissions US (\d+)/\1 mm, table=({HASH}) receipt=({HASH})$",
                             body(text, "coverage_proofs::coverage_receipt_check"),
                             "US receipt")[1:]
        return {"orders": ordered(text, CARRIER), "table": table, "receipt": receipt,
                "coverage_scope": "TestAdmissions"}
    if index == 2:
        text = outputs["replay"]
        controls = body(text, "m0::flin3_precision_report")
        pairs = re.findall(rf"^F-LIN-3 constructed control, reverse=(true|false) holdout=({HASH}) ",
                           controls, re.MULTILINE)
        check([x[0] for x in pairs] == ["false", "true"] and pairs[0][1] == pairs[1][1],
              "missing precision reversal or changed holdout")
        return {"orders": ordered(text, REPLAY), "holdout": pairs[0][1],
                "versions": twin(text, "m0::po_net3_s2_ledger_check"),
                "lineage_scope": "ConstructedControls"}
    if index == 3:
        return {"versions": twin(outputs["ledger"], "m0::historical_cut_before_after")}
    if index == 4:
        text = outputs["net_m0_rights"]
        manifest = one(rf"^PO-NET-17 synthetic manifest=({HASH}) addresses=\d+ checked ",
                       body(text, "manifest::stub_manifest_digest_bound"), "stub manifest")
        report, stub = one(rf"^PO-NET-16 parity_report=(blake3:{HASH}) manifest=({HASH}) scope=UnadmittedExcerpt$",
                           body(text, "parity::bnsf_2025_known_answer"), "BNSF parity")
        check(stub == manifest and set(re.findall(r"manifest=(\w+)", text)) == {manifest},
              "different M0 rule manifests")
        return {"manifest": manifest, "parity": report, "scope": "UnadmittedExcerpt"}
    text = outputs["project"]
    receipt = one(rf"^BD-0041\.6 Iowa .* receipt ({HASH})$",
                  body(text, "linkage::m0::receipt_has_denominators_all_kinds"), "Iowa receipt")
    other = one(rf"^BD-0041\.6 IA projection=({HASH}) ",
                body(text, "linkage::m0::crossing_yard_separate"), "Iowa baseline")
    check(receipt == other, "Iowa projection changed between cases")
    return {"iowa_receipt": receipt}


def cases_for(index):
    return [case for cases in SUITES[index].values() for case in cases]


def commands(index):
    for (package, binary), cases in SUITES[index].items():
        yield package, binary, cases, None
    for feature, case in FEATURES.items():
        for (package, binary), cases in SUITES[index].items():
            if case in cases:
                yield package, binary, [case], feature


def argv(package, binary, cases, feature):
    args = ["rch", "exec", "--require-remote", "--", "cargo", "test",
            "--locked", "--color", "never", "-p", package, "--test", binary]
    if feature:
        args += ["--features", f"frr-net/{feature}"]
    return args + ["--", "--test-threads=1", "--show-output", "--exact", *cases]


def run_suite(index, directory, execute):
    step = STEPS[index]
    outputs, logs, mutations = {}, {}, {}
    for package, binary, cases, feature in commands(index):
        name = f"{step}-{feature or binary}.log"
        path = directory / name
        args = argv(package, binary, cases, feature)
        if execute:
            result = subprocess.run(args, cwd=ROOT, stdout=subprocess.PIPE, check=False)
            with path.open("xb") as file:
                file.write(encoded({"argv": args, "exit": result.returncode}))
                file.write(result.stdout)
        data = path.read_bytes()
        line, text = data.split(b"\n", 1)
        header = json.loads(line, object_pairs_hook=licence.unique)
        check(header["argv"] == args and type(header["exit"]) is int, f"{name} wrong child")
        code = header["exit"]
        output = text.decode()
        try:
            count = transcript(output, cases, code, feature)
        except ValueError as error:
            raise ValueError(f"{name} exit={code} {error}") from error
        logs[name] = digest(data)
        if feature:
            mutations[feature] = {"case": cases[0], "activation": count,
                                  "failure": cases[0], "verdict": "Killed"}
        else:
            outputs[binary] = output
            for mutant, case in INLINE.items():
                if case in cases:
                    mutations[mutant] = {"case": case, "expected": "reject",
                                         "observed": "reject", "verdict": "Killed"}
    return outputs, logs, mutations


def fixture_hashes(index):
    targets = [f"crates/{package}/tests/{binary}.rs" for package, binary in SUITES[index]]
    return {path: digest((ROOT / path).read_bytes())
            for path in sorted(set(FIXTURES[index] + targets))}


def report(index, directory, revision, execute):
    step = STEPS[index]
    fixtures = fixture_hashes(index)
    outputs, logs, mutants = run_suite(index, directory, execute)
    peer = None
    if index == 0:
        dest = directory / "peer.json"
        if execute:
            source = os.getenv("FRR_NET_M0_PEER")
            check(source, "PO-NET-2 requires a peer net_licence baseline.json at this revision")
            with dest.open("xb") as file:
                file.write(Path(source).read_bytes())
        peer = licence.read(dest)
        logs[dest.name] = digest(dest.read_bytes())
    details = observations(index, outputs, peer, revision)
    check(fixtures == fixture_hashes(index), f"{step} input changed during run")
    return {"bead": f"BD-0041.{index + 1}", "revision": revision,
            "step": step, "cases": sorted(cases_for(index)), "logs": logs,
            "fixtures": fixtures, "mutants": mutants, "observations": details,
            "passed": len(cases_for(index)), "killed": len(mutants)}


def join(reports):
    """One reference per M0 obligation. The full evidence stays in the six files."""
    check(len(reports) == len(STEPS), "missing child report")
    entries = {}
    for index, (step, row) in enumerate(zip(STEPS, reports)):
        check(row["step"] == step and row["bead"] == f"BD-0041.{index + 1}",
              f"wrong child for {step}")
        check(row["revision"] == reports[0]["revision"], "mixed revisions")
        cases = sorted(cases_for(index))
        check(row["cases"] == cases and row["passed"] == len(cases), f"{step} incomplete tests")
        needed = {k: v for k, v in {**FEATURES, **INLINE}.items() if v in cases}
        mutants = row["mutants"]
        check(mutants.keys() == needed.keys() and row["killed"] == len(needed),
              f"{step} missing mutant")
        for name, case in needed.items():
            m = mutants[name]
            check(m["verdict"] == "Killed" and m["case"] == case, f"{name} survived")
            if name in FEATURES:
                check(m["failure"] == case and type(m["activation"]) is int
                      and m["activation"] > 0, f"{name} not activated")
            else:
                check(m["expected"] == m["observed"] == "reject", f"{name} not rejected")
        details = row["observations"]
        if step in ("carrier", "replay"):
            expected = CARRIER if step == "carrier" else REPLAY
            orders = details["orders"]
            check(orders.keys() == expected.keys(), f"{step} missing order test")
            for case, width in expected.items():
                runs = orders[case]["runs"]
                expected_order = ([[m, str(n)] for m in range(1 << width) for n in range(2)]
                                  if step == "carrier" else [[i] for i in range(4)])
                check([run[:len(expected_order[0])] for run in runs] == expected_order,
                      f"{case} incomplete input orders")
        check(row["fixtures"] == fixture_hashes(index), f"{step} fixtures changed")
        for po in POS[index]:
            entries[f"PO-NET-{po}"] = {
                "part": "M0", "suite": row["bead"], "report": digest(encoded(row)),
                "fixtures": row["fixtures"], "mutants": mutants,
            }
    return entries


def validate(bundle, reports):
    expected = join(reports)
    actual = bundle["obligations"]
    for po, entry in expected.items():
        check(po in actual and encoded(actual[po]) == encoded(entry), f"missing or stale {po}")
    check(actual.keys() == expected.keys(), "unknown PO")
    check(bundle["bead"] == "BD-0041" and bundle["revision"] == reports[0]["revision"]
          and bundle["count"] == len(expected) == 12, "wrong M0 bundle")


def bundle(directory, revision, plant=None):
    reports = []
    for index, step in enumerate(STEPS):
        row = report(index, directory, revision, False)
        check((directory / f"{step}.json").read_bytes() == encoded(row),
              f"{step} report differs from its test logs")
        reports.append(row)
    entries = join(reports)
    data = {"bead": "BD-0041", "revision": revision, "count": len(entries),
            "obligations": entries, "scope": "M0 tests only, no gate or release decision"}
    if plant == "missing_po":
        entries.pop("PO-NET-13")
    elif plant == "one_order":
        reports[1]["observations"]["orders"][next(iter(CARRIER))]["runs"].pop()
    elif plant == "surviving_mutant":
        reports[2]["mutants"]["mut-replay-one-sided"]["verdict"] = "Survived"
    elif plant:
        raise ValueError(f"unknown plant {plant}")
    validate(data, reports)
    return data


def head():
    # The other host supplies the same commit, not a working-tree snapshot.
    args = ["git", "--no-optional-locks"]
    revision = subprocess.check_output(args + ["rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    check(re.fullmatch("[0-9a-f]{40}", revision), "invalid commit")
    check(os.getenv("GITHUB_SHA", revision) == revision, "wrong CI commit")
    changed = subprocess.check_output(args + [
        "status", "--porcelain", "--untracked-files=normal", "--", ".cargo", "Cargo.toml",
        "Cargo.lock", "rust-toolchain.toml", "crates", "fixtures", "registries",
        "e2e/lib/net_licence.py", "e2e/lib/net_m0.py", "e2e/net_m0_po_battery.sh"
    ], cwd=ROOT, text=True)
    check(not changed, f"source differs from the peer revision {revision} {changed[:200]}")
    return revision


def main(step):
    check(step in (*STEPS, "bundle"), "unknown step")
    directory = Path(os.environ["E2E_RUN_DIR"])
    code = 0
    try:
        revision = head()
        if step == "bundle":
            data = bundle(directory, revision, os.environ.get("E2E_PLANT"))
        else:
            data = report(STEPS.index(step), directory, revision, True)
        check(revision == head(), "commit changed during evidence collection")
    except (ValueError, OSError, TypeError, KeyError, IndexError, subprocess.CalledProcessError) as err:
        print(step, err, file=sys.stderr)
        data, code = {"step": step, "error": str(err)}, 2
    with (directory / f"{step}.json").open("xb") as file:
        file.write(encoded(data))
    return code


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
