"""BDX-0068. The workload and integer decision rule are fixed before observations."""
from collections import Counter
from functools import lru_cache

from freight_checks import check, decode, encode, sha
from order_oracle import ARMS, arm_bytes

WARM, MEASURE, TIMEOUT_NS = 20, 1000, 30_000_000_000
MAX_BYTES, REDUCED = 64 * 1024 * 1024, 100_000
STRATA = ("repeat", "edit", "first", "bypass", "evict")
MODES = ("solo", "cold", "reuse")
LANES = ("solo", "cold", "reuse", "cold_advice", "reuse_advice", "cold_full", "reuse_full")
QUANTILES = (50, 95, 99)
GRID = "compare-car-orders"
SHADOW = "bundle-reuse"
FOREGROUND = "assign-car-orders"
HOSTS = ("Linux-x86_64", "Darwin-arm64")


def roster(phase):
    check("phase", True, phase in ("warmup", "measured"))
    for i in range(WARM if phase == "warmup" else MEASURE):
        k = i % 3
        yield dict(phase=phase, request=i, stratum=STRATA[i % 5],
                   order=list(MODES[k:]+MODES[:k]),
                   complete=["cold_full", "reuse_full"][::(-1 if i % 2 else 1)])


def retention(stratum):
    return {"bypass": 0, "evict": REDUCED}.get(stratum, MAX_BYTES)


@lru_cache(maxsize=8)
def shadow_input(stratum):
    return encode(dict(schema="frr.shortline-reuse-request/v1", view="grid", mode="reuse",
                       retained_bytes=retention(stratum), evict_oldest=stratum == "evict"))


@lru_cache(maxsize=8)
def arm(index):
    return arm_bytes(list(ARMS)[index])


def foreground_input(sample):
    # Arm 32 repeats 0, arm 1 edits only the feeder after arm 0.
    # Each first-seen foreground has a different, still private, report
    # instant. Every shadow starts in a new process with an empty cache.
    if sample["stratum"] == "first":
        source = decode(arm(0))
        car = next(c for c in source["inventory"] if c["car"] == 4)
        car["reported_ms"] += 1 + sample["request"] + (WARM if sample["phase"] == "measured" else 0)
        return encode(source)
    return arm({"repeat": 32, "edit": 1, "bypass": 64, "evict": 32}[sample["stratum"]])


def inputs(sample):
    return {FOREGROUND: foreground_input(sample), GRID: arm(0), SHADOW: shadow_input(sample["stratum"])}


def verb(lane):
    if lane in MODES:
        return FOREGROUND
    return GRID if lane.startswith("cold") else SHADOW


def schedule(phase):
    return [dict(sample, inputs={k: sha(v) for k, v in inputs(sample).items()})
            for sample in roster(phase)]


def validate_roster(phase, rows):
    planned = schedule(phase)
    check("sample_count", len(planned), len(rows))
    for i, (spec, row) in enumerate(zip(planned, rows, strict=True)):
        check(f"schedule[{i}]", spec, row["spec"])
        check(f"lanes[{i}]", sorted(LANES), sorted(row["runs"]))
        for key, value in row["runs"].items():
            where = f"draw[{i}].{key}"
            check(where+".work", [verb(key), spec["inputs"][verb(key)]],
                  [value["verb"], value["input_sha256"]])
            state = value["state"]
            check(where+".state", True, state in ("ok", "failed", "timeout", "missing", "skipped"))
            if state in ("skipped", "missing"):
                check(where+".elapsed", None, value.get("elapsed_ns"))
                continue
            n = value["elapsed_ns"]
            check(where+".duration", True, type(n) is int and n > 0)
            if state == "timeout":
                check(where+".lower_bound", True, n >= TIMEOUT_NS)
            elif state == "ok":
                check(where+".uncensored", True, n < TIMEOUT_NS)
    return dict(Counter(r["spec"]["stratum"] for r in rows))


def ranks(numbers):
    ordered = sorted(numbers)
    if not ordered:
        raise ValueError("empty sample")
    return {f"p{q}": ordered[(q*len(ordered)-1)//100] for q in QUANTILES}


def tail(series):
    counts = Counter(v["state"] for v in series)
    unavailable = sum(counts[k] for k in ("skipped", "missing", "failed"))
    observed = [v["elapsed_ns"] if v["state"] == "ok" else TIMEOUT_NS
                for v in series if v["state"] in ("ok", "timeout")]
    # No rank after dropping a failed, missing or skipped request. A timeout
    # is right-censored at the common deadline, never at process cleanup.
    quantiles = ranks(observed) if not unavailable else {}
    return dict(enrolled=len(series), counts=dict(counts), ns=quantiles,
                censored=[k for k, v in quantiles.items() if counts["timeout"] and v >= TIMEOUT_NS])


def differences(before, after):
    pairs = list(zip(before, after, strict=True))
    usable = [(a, b) for a, b in pairs if a["state"] == b["state"] == "ok"]
    return dict(enrolled=len(pairs), complete=len(usable),
                ns=ranks([b["elapsed_ns"]-a["elapsed_ns"] for a, b in usable])
                if len(usable) == len(pairs) else None)


def distribution(rows):
    series = {lane: [r["runs"][lane] for r in rows] for lane in LANES}
    pairs = [("solo", "cold"), ("solo", "reuse"), ("cold_full", "reuse_full")]
    return dict(latency={k: tail(v) for k, v in series.items()},
                paired={b+"_minus_"+a: differences(series[a], series[b]) for a, b in pairs})


def thresholds(latency):
    solo = latency["solo"]["ns"]
    interference = {lane: [q for q in ("p50", "p95", "p99")
                           if 100*latency[lane]["ns"][q] > 105*solo[q]]
                    for lane in ("cold", "reuse")}
    cold, reuse = (latency[k]["ns"] for k in ("cold_full", "reuse_full"))
    return dict(interference=interference, benefit=10*reuse["p95"] <= 9*cold["p95"],
                p99_no_regression=reuse["p99"] <= cold["p99"])


def evaluate(phase, rows):
    strata = validate_roster(phase, rows)
    overall = distribution(rows)
    by_stratum = {k: distribution([r for r in rows if r["spec"]["stratum"] == k]) for k in STRATA}
    valid = all(v["counts"] == {"ok": len(rows)} for v in overall["latency"].values())
    targets = thresholds(overall["latency"]) if valid and phase == "measured" else None
    recommend = "disable_shadow"
    if targets:
        if not any(targets["interference"].values()) and targets["benefit"] and targets["p99_no_regression"]:
            recommend = "reuse_candidate"
        elif not targets["interference"]["cold"]:
            recommend = "cold_only"
    return dict(strata=strata, phase=phase, overall=overall, by_stratum=by_stratum, complete=valid,
                targets=targets, timed_recommendation=recommend)


def paired_hosts(reports):
    check("hosts", sorted(HOSTS), sorted(r["host"] for r in reports))
    a, b = reports
    for key in ("revision", "profile", "toolchain", "workload_sha256"):
        check("match."+key, a[key], b[key])
        check("binding."+key, True, bool(a[key]))
    decisions = {r["host"]: r["recommendation"] for r in reports}
    permit = all(r["complete"] and r["eligible"] and r["recommendation"] == "reuse_candidate"
                 for r in reports)
    return dict(revision=a["revision"], profile=a["profile"], hosts=decisions, reuse_permitted=permit)
