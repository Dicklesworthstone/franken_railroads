"""Exercise the fleet calculation, source refusals and optional USB builds."""
import os
from pathlib import Path
import sqlite3
import subprocess
import unittest

import capture
import cycle
import explore
import service
from test_explore import nodes, link

# The external run chooses data only. Execute the project's own debug target.
XTASK = Path(__file__).resolve().parents[2] / "target/debug/xtask"


def week(day="2026-01-07"):
    return dict(week=day, milli_mph=10000, origin_ms=0, destination_ms=0,
                cells={"milli_mph": "G8", "origin_ms": "G10", "destination_ms": "G13"})


# At 10 mph, one 20 m car and this distance take exactly 12 hours to clear.
TWELVE_HOURS = 120 * 1_609_344 - 20_000


class Readings(unittest.TestCase):
    def test_source_gaps_and_real_zero(self):
        self.assertEqual(service.numeric("0"), 0)
        for token in (None, " ", "Insufficient Data", "4,82", "-", "NaN"):
            with self.subTest(token=token):
                self.assertIsNone(service.numeric(token))
                with self.assertRaisesRegex(ValueError, "impute"):
                    cycle.scaled(token, 1000)
        self.assertEqual(cycle.scaled("38.299999999999997", 3_600_000), 137_880_000)

    def test_spliced_week_or_missing_speed(self):
        header = dict.fromkeys("ABCDEF", "header")
        for bad in ("42823", "42837"):
            with self.assertRaisesRegex(ValueError, "date"):
                service.calendar(header | dict(G="42823", H=bad))
        db = sqlite3.connect(":memory:")
        self.addCleanup(db.close)
        db.row_factory = sqlite3.Row
        db.executescript(service.SCHEMA)
        service.ingest(db, iter([(1,header | dict(G="42823")),
                                (8,dict(A="BNSF",B="1",D="speed",E="Manifest",G="22"))]))
        with self.assertRaisesRegex(ValueError, "missing"):
            cycle.observations(db)
        db.execute("UPDATE series SET reporter='UP'")
        with self.assertRaisesRegex(ValueError, "G8"):
            cycle.observations(db)

    def test_reject_percentage_points_and_date_shift(self):
        row = dict(pk_compilation_line_number="1", report_period_start_date="2026-11-14",
                   report_period_end_date="2026-11-20", fact_value="0.9", measure_scale="1",
                   report_amended_boolean="1", sub_measure="System", railroad_aar_reporting_mark="UP",
                   measure_name_abbreviation="percentage_manifest_delivered_24_hours")
        db = sqlite3.connect(":memory:")
        self.addCleanup(db.close)
        db.executescript(service.SCHEMA)
        for altered in (dict(fact_value="90"),dict(report_period_end_date="2026-11-25")):
            with self.assertRaisesRegex(ValueError, "invalid 1251"):
                service.ingest_local(db, [row | altered])
        service.ingest_local(db, [row])
        with self.assertRaises(sqlite3.IntegrityError):
            service.ingest_local(db, [row | dict(pk_compilation_line_number="2")])

    def test_primary_owner_is_not_trackage_rights(self):
        db = sqlite3.connect(":memory:")
        self.addCleanup(db.close)
        direct = link(1,1,3)
        direct[1]["attributes"].update(RROWNER1="B",TRKRGHTS1="A")
        explore.network(db, nodes(1,2,3), [direct,link(2,1,2),link(3,2,3)])
        self.assertEqual(explore.route(db,1,3)["fraarcids"], [1])
        self.assertEqual(explore.route(db,1,3,["M"],"A")["fraarcids"], [2,3])
        with self.assertRaisesRegex(ValueError, "no selected"):
            explore.route(db,1,3,["M"],"C")
        with self.assertRaisesRegex(ValueError, "endpoint"):
            cycle.corridor(db, "owner")
        self.assertEqual(explore.route(db,1,3,["M"],listed_party="A")["fraarcids"], [1])
        self.assertEqual(explore.route(db,1,3,["M"],owner="A")["fraarcids"], [2,3])


class Returns(unittest.TestCase):
    def test_exact_time_and_horizon(self):
        out = cycle.simulate([week()], TWELVE_HOURS, 1, 1, 0)
        self.assertEqual((out["shipped"], out["returned"], out["outstanding"]), (7, 6, 1))
        self.assertEqual(out["pending_ms"], [7*cycle.DAY])
        delayed = cycle.simulate([week() | dict(origin_ms=1)], TWELVE_HOURS, 1, 1, 0)
        self.assertEqual((delayed["shipped"],delayed["missed"],delayed["minimum_no_misses"]), (4,3,2))

    def test_starvation_and_dwell_counterfactual(self):
        out = cycle.simulate([week()], TWELVE_HOURS, 25, 24, 20)
        self.assertEqual((out["shipped"],out["missed"],out["returned"]), (0,175,0))
        w = week() | dict(destination_ms=cycle.DAY)
        ab = cycle.compare({"mm":TWELVE_HOURS}, [w], 1, 1, 100)
        self.assertEqual((ab["extra_carloads"], ab["fleet_difference"]), (3,1))
        self.assertEqual(ab["change"]["history"][0]["leg_ms"], cycle.DAY//2)
        self.assertEqual(ab["baseline"]["history"][0]["leg_ms"], cycle.DAY//2)

    def test_no_future_observations_or_retimed_returns(self):
        base = week() | dict(origin_ms=8*cycle.DAY)
        second = week("2026-01-14")
        first = cycle.simulate([base], TWELVE_HOURS, 1, 1, 0)
        combined = cycle.simulate([base,second], TWELVE_HOURS, 1, 1, 0)
        self.assertEqual(first["history"][0], combined["history"][0])
        self.assertEqual(combined["history"][1]["missed_ms"], [7*cycle.DAY,8*cycle.DAY])
        with self.assertRaisesRegex(ValueError, "consecutive"):
            cycle.simulate([base,base], TWELVE_HOURS,1,1,0)


@unittest.skipUnless(os.getenv("FRR_SERVICE_RUN"), "external replay not selected")
class External(unittest.TestCase):
    def test_replay_all_weeks(self):
        folder = capture.external(os.environ["FRR_SERVICE_RUN"])
        db = service.opened(folder.parent)
        self.addCleanup(db.close)
        result = capture.decode((folder/"cycles.json").read_bytes(), "cycles")
        weeks = cycle.observations(db)
        self.assertEqual((len(weeks), weeks[-1]["milli_mph"], weeks[-1]["cells"]["destination_ms"]),
                         (505,22500,"SQ13"))
        self.assertEqual(tuple(db.execute("SELECT count(*),count(value) FROM readings").fetchone()),
                         (1938190,1650084))
        self.assertEqual(tuple(db.execute("SELECT raw,value FROM readings WHERE rownum=3308 AND col='JR'").fetchone()),
                         ("Insufficient Data", None))
        self.assertEqual(db.execute("SELECT count(*) FROM local_service").fetchone()[0],1113)
        path = result["route"]
        for mode, alt in result["alternatives"].items():
            self.assertEqual(sum(alt["roles"].values()), len(alt["links"]))
            self.assertEqual(alt["mm"], sum(l["mm"] for l in alt["links"]))
            if mode != "unrestricted":
                self.assertEqual(alt["roles"]["unlisted"], 0)
            for policy in ("baseline", "change"):
                name = policy if mode == "primary_owner" else mode+"-"+policy
                original = (folder / (name+".json")).read_bytes()
                replay = cycle.scenario(alt, weeks[-1], result["cars_per_day"], alt[policy]["cut_percent"])
                self.assertEqual(original, explore.compact(replay).encode(), name)
        self.assertEqual(len(result["alternatives"]["owner"]["links"]), 936)
        self.assertEqual(len(result["alternatives"]["unrestricted"]["links"]), 831)
        for policy in ("baseline","change"):
            arm = result[policy]
            self.assertEqual(arm,cycle.simulate(weeks,path["mm"],result["cars_per_day"],result["fleet"],arm["cut_percent"]))
            self.assertEqual(arm["shipped"]+arm["missed"],arm["requested"])
            self.assertEqual(arm["shipped"],arm["returned"]+arm["outstanding"])
            native = capture.decode((folder/(policy+".json")).read_bytes(), policy)
            self.assertEqual(native,cycle.scenario(path,weeks[-1],result["cars_per_day"],arm["cut_percent"]))
            self.assertEqual(native["expected_cycle_ms"],arm["history"][-1]["expected_cycle_ms"])

    def test_every_native_link(self):
        folder = capture.external(os.environ["FRR_SERVICE_RUN"])
        db = explore.opened(folder.parent.parent/"atlas")
        self.addCleanup(db.close)
        route = capture.decode((folder/"cycles.json").read_bytes(),"cycles")["route"]
        self.assertEqual(len(route["links"]),1162)
        at = 326106
        for edge in route["links"]:
            attrs = explore.line(db,edge["arc"])["properties"]
            self.assertEqual((attrs["RROWNER1"],attrs["NET"],edge["from"]),("BNSF","M",at))
            self.assertEqual({at,edge["to"]},{attrs["FRFRANODE"],attrs["TOFRANODE"]})
            self.assertEqual(edge["mm"],round(attrs["MILES"]*1_609_344))
            at = edge["to"]
        self.assertEqual(at,393401)

    @unittest.skipUnless(XTASK.is_file(), "project debug xtask is unavailable")
    def test_native_round_trips(self):
        folder = capture.external(os.environ["FRR_SERVICE_RUN"])
        inputs = sorted(path for path in folder.glob("*.json")
                        if path.name.endswith(("baseline.json","change.json")) and not path.name.startswith("."))
        self.assertEqual(len(inputs), 8)
        for path in inputs:
            with self.subTest(scenario=path.name):
                scenario = capture.decode(path.read_bytes(), path)
                cmd = [XTASK, "replay-corridor", "--scenario", str(path)]
                raw = subprocess.check_output(cmd, timeout=300)
                result = capture.decode(raw, path)
                self.assertEqual(result["cycle_ms"], scenario["expected_cycle_ms"])
                self.assertEqual(result["reality"], "no-claim")
                distance = sum(l["mm"] for l in scenario["links"])
                for leg in ("loaded","empty"):
                    observed = result[leg]
                    arcs = [l["arc"] for l in scenario["links"]]
                    self.assertEqual(observed["arcs"], arcs if leg == "loaded" else arcs[::-1])
                    self.assertEqual(observed["cars_arrived"], scenario["cars"])
                    self.assertEqual(observed["distance_mm"], distance)
                    load = scenario["payload_kg"] if leg == "loaded" else 0
                    gross = (scenario["tare_kg"]+load)*scenario["cars"]
                    self.assertEqual(int(observed["gross_kg_mm"]), gross*distance)
        invalid = subprocess.run([XTASK, "replay-corridor", "--scenario",
                                  str(folder/"cycles.json")], stdout=subprocess.PIPE, timeout=30)
        self.assertEqual((invalid.returncode, invalid.stdout), (2, b""))
