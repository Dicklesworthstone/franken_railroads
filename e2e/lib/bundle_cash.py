"""BDX-0065. Audit shipment prices, dated cash, open items and matched comparisons."""

import argparse
import os
import subprocess
import sys
from collections import Counter
from copy import deepcopy
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from execute_bundles import (
    BACK,
    BINDING,
    DAY,
    ask,
    card,
    census,
    check_reference,
    read,
    replay,
    verify,
    verify_counts,
)
from freight_journey import Execution, digest_file, executable, write
from order_oracle import ARMS, Divergence, encode, native_rows, same, sha

FILE = Path(__file__).resolve().parents[2] / "fixtures/shortline/bundle-cash.json"
PIN = digest_file(FILE)
BASE = read(FILE)
ACCOUNTS = {a["order"]: a for a in DAY["accounts"]}
CELLS = {f"cell-{lag}-{wait}": (lag, wait) for lag in range(3) for wait in range(2)}
EXCHANGES = {
    "displaced": (False, False, -50, -50),
    "opposite": (True, False, 30, 30),
    "late": (False, True, -160, -50),
    "waived": (False, False, -40, -40),
}
PAIRS = {
    "staging-failure": (6, "stage_track"),
    "power-failure": (5, "early_power"),
    "tank-failure": (9, "late_fuel"),
    "deferred": (5, "none"),
    "tonnage": (6, "none"),
    "indexed-tonnage": (6, "none"),
    "incomplete-tariff": (6, "none"),
    "unearned-storage": (6, "none"),
    "free": (5, "none"),
    "currency": (5, "none"),
    "unknown-fuel": (5, "none"),
    "restart": (6, "none"),
}
BAD = {
    "unstaged-closure": "denial has no scheduled preposition",
    "missing-account": "incomplete customer map",
    "wrong-account": "customer map or currency differs for order 101",
    "wrong-tonnage": "order 103 billed weight differs from payload",
    "double-switch": "order 100 switching units differ from setout",
    "change-physical": "unmatched physical basis",
    "move-horizon": "invalid inclusive collection calendar",
    "change-balance": "stale or altered settlement checkpoint",
    "change-policy": "stale or altered settlement checkpoint",
}
OUTPUT_FAULTS = {
    "erase-lost": "delta",
    "move-loss": "delta",
    "double-payment": "cash",
    "exchange-receipts": "cash",
    "unknown-transfer": "cash",
    "late-reapplication": "cash",
    "boolean-correction": "cash",
    "double-preparation": "event",
    "hide-sunk": "event",
    "shift-charge": "price",
    "early-rounding": "price",
    "duplicate-switch-credit": "price",
    "wrong-unload": "event",
    "wrong-setout": "event",
    "hide-fuel-gap": "support",
    "premature-cash": "statement",
    "share-twice": "allocation",
    "missing-order": "allocation",
    "missing-idle-customer": "allocation",
    "alias-customer": "allocation",
    "unprice-as-zero": "support",
    "fake-interaction": "interaction",
    "false-ranking": "ranking",
    "disappear-bill": "statement",
    "unapplied-party": "statement",
    "unapplied-time": "statement",
    "unapplied-original": "statement",
    "unapplied-duplicate": "statement",
    "unapplied-balanced": "statement",
    "accounting-authority": "statement",
    "ledger-currency": "statement",
    "unplanned-close": "statement",
    "misordered-receipt": "statement",
    "false-exchange-source": "pair",
}
PLANTS = {BINDING: "binding", **OUTPUT_FAULTS}
PLANT = os.environ.get("FRR_BUNDLE_CASH_PLANT", "")
STEPS = (
    "reference",
    BINDING,
    *CELLS,
    *ARMS,
    *EXCHANGES,
    *PAIRS,
    "partial-cell",
    *BAD,
    *OUTPUT_FAULTS,
    "coverage",
)
FIELDS = ("earned", "incurred", "receipts", "disbursements", "receivables", "payables", "unapplied")


def plan(predicate):
    if PLANT and PLANT not in PLANTS:
        raise ValueError("unknown accounting defect")
    return {
        "bead": "BDX-0065",
        "byte_budget": 128 * 1024 * 1024,
        "plant": PLANT or None,
        "breakdown": {
            "sha256": PIN,
            "physical_sha256": BASE["terms"]["physical_sha256"],
            "seed": DAY["seed"],
            "cells": CELLS,
            "arms": ARMS,
            "exchanges": EXCHANGES,
            "pairs": PAIRS,
            "refusals": BAD,
            "plants": PLANTS,
            "reality": "no-claim",
        },
        "steps": [
            {
                "step": n,
                "object": n + ".json",
                "kind": "artifact_step",
                "fixture_id": PIN,
                "required": True,
                "predicate": predicate,
                "record": ["case_id", "inputs", "expected", "observed", "runs", "first_mismatch", "counts"],
            }
            for n in STEPS
        ],
    }


def request(name):
    data = deepcopy(BASE)
    terms = data["terms"]
    if name in CELLS:
        lag, wait = CELLS[name]
        data["study"].update(lag_ms=lag, wait_ms=wait)
    elif name in EXCHANGES:
        reverse, delay, *_ = EXCHANGES[name]
        data["study"] = {"kind": "substitution", "reverse": reverse, "delay": delay}
        if name == "waived":
            terms["example"].update(switch_cents=0, unpaid_cents=0)
    elif name in PAIRS:
        mask, denial = PAIRS[name]
        data["study"] = {"kind": "pair", "arm": card(mask, denial=denial)["case"]}
    if name == "deferred":
        terms["contracts"][1]["delay"] = True
    if name in ("tonnage", "indexed-tonnage"):
        terms["contracts"][3]["rate"]["linehaul"] = {
            "basis": "per_ton",
            "weight_kg": 90_000,
            "minimum_tons": 100,
            "cents": 95,
        }
    if name == "indexed-tonnage":
        terms["contracts"][3]["rate"]["escalator"] = {"base": 8, "current": 7, "excludes_fuel": True}
    if name == "incomplete-tariff":
        contracts = terms["contracts"]
        handling = contracts[0]["rate"]["accessorials"]
        handling.append(deepcopy(handling[0]))
        contracts[1]["rate"]["demurrage"]["notice_ms"] = None
        contracts[2]["rate"]["linehaul"] = None
    if name == "unearned-storage":
        terms["contracts"][0]["rate"]["accessorials"].append(
            {"kind": "storage", "units": 3, "cents_per_unit": 50}
        )
    if name == "free":
        terms["contracts"][1]["rate"] = {"linehaul": {"basis": "per_car", "cents": 0}}
    if name == "currency":
        terms["contracts"][1]["currency"] = "CAD"
    if name in ("unknown-fuel", "partial-cell"):
        terms["contracts"][1]["rate"]["fuel"] = {
            "applicability": "unresolved",
            "weekly_mills": [3100],
            "strike_mills": 3000,
            "step_mills": 100,
            "basis": {"kind": "per_mile", "miles": 5, "cents_per_step": 1},
        }
    return data


def case_for(config, index):
    study = config["study"]
    if study["kind"] == "cell":
        return card(index, study["lag_ms"], study["wait_ms"])
    arm = deepcopy(study["arm"])
    if index == 0:
        arm["mask"] = 0
        if arm["denial"] == "stage_track":
            arm["denial"] = "none"
    return {"world": DAY, "case": arm}


def linehaul(rate, delivery):
    base = rate.get("linehaul")
    if base is None:
        return "missing_linehaul"
    if base["basis"] == "per_ton":
        kg = delivery["unloaded_kg"]
        same("price", "billed load", kg, base["weight_kg"])
        tons = max((kg + 999) // 1000, base["minimum_tons"])
        basis = {"kind": "tons", "tons": tons}
        amount = tons * base["cents"]
    else:
        same("price", "basis", "per_car", base["basis"])
        basis = {"kind": "car"}
        amount = base["cents"]
    index = rate.get("escalator")
    if index:
        if not index["current"] or not index["base"]:
            return "invalid_escalator"
        # The index applies to the entire extended amount. Fraction keeps
        # the half-cent exact even beyond the precision of a float.
        amount = round(Fraction(amount * index["current"], index["base"]))
    return (basis, amount) if amount < 2**64 else "overflow"


def fuel_charge(fuel, index, haul):
    basis = fuel["basis"]
    kind = basis["kind"]
    if fuel["applicability"] == "unresolved":
        return "unresolved_applicability"
    if fuel["applicability"] == "regulated":
        if index and not index["excludes_fuel"] and index["current"] > index["base"]:
            return "ep661_double_dip"
        if kind == "pct_of_linehaul":
            return "ep661_percentage"
        if (kind == "per_mile" and not basis["miles"]) or (
            kind == "per_unit" and basis.get("movement_evidence") is None
        ):
            return "missing_movement_basis"
    else:
        same("price", "fuel applicability", "exempt", fuel["applicability"])
    window = fuel["weekly_mills"]
    if not window:
        return "missing_index_window"
    if not fuel["step_mills"]:
        return "invalid_step"
    mills = round(Fraction(sum(window), len(window)))
    steps = max(0, mills - fuel["strike_mills"]) // fuel["step_mills"]
    if kind == "pct_of_linehaul":
        if isinstance(haul, str):
            return haul
        amount = round(Fraction(haul[1] * steps * basis["basis_points_per_step"], 10_000))
    else:
        units = basis[{"per_mile": "miles", "per_unit": "units"}[kind]]
        amount = units * steps * basis["cents_per_step"]
    return {"kind": "fuel", "index_mills": mills, "steps": steps}, amount


def detention_charge(rule, delivery):
    carrier = rule.get("serving_class")
    if carrier is None:
        return "missing_serving_class"
    if carrier == "class_i":
        return "class_i_invoice_required"
    same("price", "serving class", True, carrier in ("class_ii", "class_iii"))
    placed = delivery["placed"]["t"]
    if rule.get("notice_ms") is None or rule["notice_ms"] >= placed:
        return "missing_prior_notice"
    elapsed = delivery["completed"]["t"] - placed
    if elapsed < 0:
        return "release_before_placement"
    days = (max(0, elapsed - 3_600_000 * rule["free_hours"]) + 86_399_999) // 86_400_000
    early = min(days, rule["first_days"])
    amount = early * rule["first_cents"] + (days - early) * rule["later_cents"]
    return {"kind": "detention", "elapsed_ms": elapsed, "days": days}, amount


def invoice_values(rate, delivery):
    """Reprice every enrolled line, including known lines on an incomplete bill."""
    haul = linehaul(rate, delivery)
    items = {"linehaul": haul}
    if rate.get("fuel") is not None:
        items["fuel"] = fuel_charge(rate["fuel"], rate.get("escalator"), haul)
    handling = rate.get("accessorials", [])
    counts = Counter(row["kind"] for row in handling)
    codes = ("switching", "storage", "lift", "empty_move", "diversion", "weighing")
    same("price", "handling codes", [], sorted(set(counts) - set(codes)))
    for code in codes:
        if not counts[code]:
            continue
        if counts[code] > 1:
            items[code] = "duplicate_service"
            continue
        item = next(row for row in handling if row["kind"] == code)
        if code != "switching" or item.get("units") is None:
            items[code] = "missing_handling_units"
            continue
        same("price", "one switch per car", 1, item["units"])
        same("event", "switch before placement", True, delivery["setout"]["t"] < delivery["placed"]["t"])
        items[code] = ({"kind": "handling", "units": 1}, item["cents_per_unit"])
    if rate.get("demurrage") is not None:
        items["demurrage"] = detention_charge(rate["demurrage"], delivery)
    lines, gaps, total = [], [], 0
    for code, charge in items.items():
        if isinstance(charge, str):
            gaps.append({"code": code, "reason": charge})
            continue
        basis, amount = charge
        if total + amount >= 2**64:
            gaps.append({"code": code, "reason": "overflow"})
            continue
        lines.append({"code": code, "basis": basis, "amount_cents": amount})
        total += amount
    return {"lines": lines, "gaps": gaps, "total_cents": None if gaps else total}


def source_records(config, i, physical, cut):
    terms, study = config["terms"], config["study"]
    if physical is None:
        ex = terms["example"]
        opening = ex["opening_cents"]
        first, second = (
            (ex["high_cents"], ex["low_cents"]) if study["reverse"] else (ex["low_cents"], ex["high_cents"])
        )
        paid = {100: ex["common_cents"], 101 if i else 102: first if i else second}
        sales = {}
        for o, amount in paid.items():
            rate = {"linehaul": {"basis": "per_car", "cents": amount}}
            sales[o] = (invoice_values(rate, None), study["delay"] and o == 101, ex["completed_ms"], "USD")
        work = [
            {
                "id": "example/shared",
                "kind": "fee",
                "service": "example",
                "orders": [100, 102],
                "quantity": 1,
                "amount_cents": ex["unpaid_cents"],
                "cleared": False,
                "at_ms": ex["completed_ms"],
                "source": {"example": "common_fee"},
            }
        ]
        if i:
            work.append(
                {
                    "id": "example/switch",
                    "kind": "commitment",
                    "service": "example",
                    "orders": [101],
                    "quantity": 1,
                    "amount_cents": ex["switch_cents"],
                    "cleared": True,
                    "at_ms": ex["completed_ms"],
                    "source": {"example": "substitution"},
                }
            )
        work = [w for w in work if w["amount_cents"] != 0]
        unperformed = {str(o): "outside_selected_pair" for o in ACCOUNTS if o not in sales}
    else:
        basis = physical["obligations"]
        opening = basis["opening"] + basis["follow_on_opening"]
        work = [r for r in basis["entries"] if r["at_ms"] <= cut]
        contracts = {c["source"]["order"]: c for c in terms["contracts"]}
        sales = {}
        for delivery in physical["deliveries"]:
            o = delivery["source"]["order"]
            contract = contracts[o]
            same("price", "customer", ACCOUNTS[o], delivery["source"])
            same("event", str(o), True, delivery["settlement_eligible"] and o not in sales)
            price = invoice_values(contract["rate"], delivery)
            sales[o] = (price, contract["delay"], delivery["completed"]["t"], contract["currency"])
        unperformed = physical["backlog"]
    return opening, sales, work, unperformed


def events(journal, terms, sales, work, cut):
    """Rebuild every recognition and permitted transfer before looking at the projection."""
    rows = {}
    expected_cash = Counter()
    investment = 0

    def register(leg, party, at, amount, orders, kind):
        same("event", leg + ".once", False, leg in rows)
        rows[leg] = ({"leg": leg, "party": party, "family": kind, "at_ms": at, "cents": amount}, orders)

    for w in work:
        leg = "work/" + w["id"]
        register(leg, "supplier/" + w["service"], w["at_ms"], -w["amount_cents"], w["orders"], w["kind"])
        if w["cleared"]:
            expected_cash[leg, w["at_ms"], -w["amount_cents"]] += 1
        if w["kind"] == "commitment" and w["service"] != BACK:
            investment += w["amount_cents"]
    same("event", "commitment sum", investment, journal["intervention_cents"])
    invoices = {a["order"]: a for a in journal["invoices"]}
    same("event", "invoices", sorted(sales), sorted(invoices))
    same("event", "invoice once", len(sales), len(journal["invoices"]))
    gaps = []
    for o, (price, delay, at, currency) in sales.items():
        invoice = invoices[o]
        leg = f"invoice/{o}/{ACCOUNTS[o]['shipment']}"
        same(
            "price",
            leg,
            [leg, ACCOUNTS[o], at, currency, terms["delayed_ms" if delay else "second_ms"]],
            [
                invoice["leg"],
                invoice["source"]["account"],
                invoice["at_ms"],
                invoice["currency"],
                invoice["due_ms"],
            ],
        )
        same("price", leg + ".pricing", price, invoice["pricing"])
        amount = price["total_cents"] if currency == "USD" else None
        same("support", leg, amount is not None, invoice["supported"])
        if amount is None:
            reason = (
                {"pricing_gaps": price["gaps"]}
                if currency == "USD"
                else {"unsupported_currency": currency, "conversion": None}
            )
            gaps.append({"at_ms": at, "order": o, "customer": ACCOUNTS[o]["customer"], "reason": reason})
            continue
        if amount == 0:
            continue
        register(leg, f"customer/{ACCOUNTS[o]['customer']}", at, amount, [o], "freight")
        if not delay:
            for at_ms, value in [
                (terms["first_ms"], amount // 2),
                (terms["second_ms"], amount - amount // 2),
            ]:
                if at_ms <= cut and value:
                    expected_cash[leg, at_ms, value] += 1
    gaps.sort(key=lambda gap: (gap["at_ms"], gap["order"]))
    same("support", "ordered price gaps", gaps, journal["gaps"])
    by_work = {"work/" + w["id"]: w for w in work}
    seen = set()
    for entry in journal["legs"]:
        r = entry["recognition"]
        leg = r["leg"]
        same("event", leg, True, leg not in seen and leg in rows)
        seen.add(leg)
        same("event", leg + ".ownership", list(rows[leg]), [r, entry["orders"]])
        if leg in by_work:
            w = by_work[leg]
            same(
                "event",
                leg + ".basis",
                {
                    "id": w["id"],
                    "service": w["service"],
                    "quantity": w["quantity"],
                    "cleared": w["cleared"],
                    "event": w["source"],
                },
                entry["source"],
            )
        else:
            same("event", leg + ".source", invoices[entry["orders"][0]]["source"], entry["source"])
    same("event", "all legs", sorted(rows), sorted(seen))
    observed_cash = Counter(
        (flow["leg"], e["at_ms"], e["cents"])
        for flow in journal["flows"]
        if (e := flow["event"])["kind"] == "cash_moved"
    )
    same(
        "cash",
        "one transfer per cleared item",
        sorted(expected_cash.elements()),
        sorted(observed_cash.elements()),
    )
    check_applications(journal["flows"], terms["first_ms"], cut)
    return rows


def check_applications(flows, first, cut):
    """Derive the application clock from each independently checked movement."""
    expected, actual = [], []
    by_id = {e["id"]: e for f in flows if (e := f["event"])["kind"] == "cash_applied"}
    for flow in flows:
        e, leg = flow["event"], flow["leg"]
        at, kind, cents = e["at_ms"], e["kind"], e["cents"]
        # JSON true and 1.0 both compare equal to one in Python. Check
        # primitive types before comparing or accumulating any amounts.
        for key in ("at_ms", "cents"):
            same("cash", f"{leg}.{kind}.{key} integer", True, type(e[key]) is int)
        if kind == "cash_moved":
            transfer = e["transfer"]
            expected.append((leg, transfer, at, "cash_applied", abs(cents)))
            if cents > 0 and at == first:
                if first + 1 <= cut:
                    expected.append((leg, transfer, first + 1, "correction", 1))
                if first + 2 <= cut:
                    expected.append((leg, transfer, first + 2, "cash_applied", 1))
        elif kind == "correction":
            prior = by_id.get(e["reverses"])
            same("cash", leg + ".original application", True, prior is not None)
            actual.append((leg, prior["transfer"], at, kind, cents))
        else:
            same("cash", leg + ".application", "cash_applied", kind)
            actual.append((leg, e["transfer"], at, kind, cents))
    same("cash", "earmarked allocation clock", sorted(expected), sorted(actual))


def bucket():
    return dict.fromkeys(FIELDS, 0)


def settlement_key(event):
    """At a tick moves precede corrections, followed by new applications."""
    phase = {"cash_moved": 0, "correction": 1, "cash_applied": 2}[event["kind"]]
    return event["at_ms"], phase, event["id"] if phase else event["transfer"]


def merge(left, right):
    for key in FIELDS:
        left[key] += right[key]


def fold(rows, flows, opening, cut):
    """Signed journal, separate transfer balances and reversals. No Rust summaries as inputs."""
    state = {leg: {"moved": 0, "applied": 0} for leg, (r, _) in rows.items() if r["at_ms"] <= cut}
    transfers, applications = {}, {}
    names = set()
    for flow in sorted(flows, key=lambda r: settlement_key(r["event"])):
        e, leg = flow["event"], flow["leg"]
        if e["at_ms"] > cut:
            continue
        same("cash", leg + ".recognized", True, leg in state)
        r = rows[leg][0]
        sign = 1 if r["cents"] > 0 else -1
        same("cash", leg + ".incurred", True, e["at_ms"] >= r["at_ms"])
        if e["kind"] == "cash_moved":
            transfer = e["transfer"]
            same("cash", leg + ".unique", True, transfer not in transfers and e["cents"] * sign > 0)
            same("cash", leg + ".party", r["party"], e["party"])
            transfers[transfer] = [leg, e["cents"]]
            state[leg]["moved"] += e["cents"]
            continue
        same(
            "cash", leg + ".applied once", True, e["id"] not in names and e["leg"] == leg and e["cents"] > 0
        )
        names.add(e["id"])
        amount = e["cents"]
        if e["kind"] == "correction":
            same("cash", leg + ".prior", True, e["reverses"] in applications)
            prior = applications[e["reverses"]]
            transfer = prior["transfer"]
            same(
                "cash",
                leg + ".reversal",
                True,
                prior["leg"] == leg and prior["at_ms"] < e["at_ms"] and prior["cents"] >= amount,
            )
            prior["cents"] -= amount
            amount = -amount
        else:
            same("cash", leg + ".application", "cash_applied", e["kind"])
            transfer = e["transfer"]
            applications[e["id"]] = dict(e)
        same("cash", leg + ".transferred", True, transfer in transfers)
        same("cash", leg + ".owner", leg, transfers[transfer][0])
        transfers[transfer][1] -= amount * sign
        same("cash", leg + ".unapplied", True, transfers[transfer][1] * sign >= 0)
        state[leg]["applied"] += amount * sign
        same("cash", leg + ".overpayment", True, abs(state[leg]["applied"]) <= abs(r["cents"]))
    total, unallocated = bucket(), bucket()
    orders = {str(o): bucket() for o in ACCOUNTS}
    customers = {str(a["customer"]): bucket() for a in ACCOUNTS.values()}
    for leg, activity in state.items():
        r, owners = rows[leg]
        value, moved, applied = r["cents"], activity["moved"], activity["applied"]
        balance = value - applied
        same("cash", leg + ".outstanding", True, value * balance >= 0)
        amounts = {
            "earned": max(0, value),
            "incurred": max(0, -value),
            "receipts": max(0, moved),
            "disbursements": max(0, -moved),
            "receivables": max(0, balance),
            "payables": max(0, -balance),
            "unapplied": moved - applied,
        }
        merge(total, amounts)
        for key, n in amounts.items():
            share, remainder = divmod(n, len(owners)) if owners else (0, n)
            unallocated[key] += remainder
            for oid in owners:
                orders[str(oid)][key] += share
                customers[str(ACCOUNTS[oid]["customer"])][key] += share
    closing = opening + total["receipts"] - total["disbursements"]
    same(
        "cash",
        "working balance",
        total["earned"] - total["incurred"],
        closing - opening + total["receivables"] - total["payables"] - total["unapplied"],
    )
    return (
        {
            "orders": orders,
            "customers": customers,
            "unallocated": unallocated,
            "total": total,
            "closing_cash": closing,
        },
        state,
        transfers,
    )


def statement(arm, schedule, rows, opening, cut):
    flows = arm["journal"]["flows"]
    current = opening
    prior = {}
    ledger = arm["management"]
    same(
        "statement",
        "basis currency authority",
        ["management", "USD", "non_authoritative"],
        [ledger["basis"], ledger["currency"], ledger["authority"]],
    )
    periods = ledger["periods"]
    closes = [t for t in schedule if t < cut] + [cut]
    same(
        "statement",
        "calendar",
        [[t, t in schedule] for t in closes],
        [[p["through_ms"], p["scheduled_close"]] for p in periods],
    )
    previous_cut = -1
    for p in periods:
        when = p["through_ms"]
        audit, activity, transfers = fold(rows, flows, opening, when)
        gross = [f["event"] for f in flows if previous_cut < f["event"]["at_ms"] <= when]
        same("statement", "raw settlements", sorted(gross, key=settlement_key), p["settlements"])
        touched = {e["leg"] for e in gross if e["kind"] != "cash_moved"}
        amounts = [e["cents"] for e in gross if e["kind"] == "cash_moved"]
        same(
            "statement",
            "cash statement",
            [
                current,
                sum(max(0, x) for x in amounts),
                sum(max(0, -x) for x in amounts),
                audit["closing_cash"],
            ],
            [p["opening_cash_cents"], p["receipts_cents"], p["payments_cents"], p["closing_cash_cents"]],
        )
        # Reconstruct each advance from the original event. A dictionary
        # keyed only by ID on the statement side would hide duplicate rows.
        movements = {
            event["transfer"]: event
            for f in flows
            if (event := f["event"])["kind"] == "cash_moved" and event["at_ms"] <= when
        }
        unsettled = [
            {
                "transfer": t,
                "party": movements[t]["party"],
                "moved_at_ms": movements[t]["at_ms"],
                "original_cents": movements[t]["cents"],
                "remaining_cents": balance,
            }
            for t, (_, balance) in sorted(transfers.items())
            if balance
        ]
        same(
            "statement",
            "unapplied cash",
            unsettled,
            p["unapplied"],
        )
        expected = []
        for leg, data in activity.items():
            r, _ = rows[leg]
            new = r["at_ms"] > previous_cut
            if not new and not prior.get(leg) and leg not in touched:
                continue
            closing = r["cents"] - data["applied"]
            earned = r["cents"] if new else 0
            expected.append(
                {
                    "leg": leg,
                    "party": r["party"],
                    "family": r["family"],
                    "recognized_at_ms": r["at_ms"],
                    "opening_cents": prior.get(leg, 0),
                    "recognized_cents": earned,
                    "cash_applied_cents": prior.get(leg, 0) + earned - closing,
                    "written_off_cents": 0,
                    "closing_cents": closing,
                }
            )
            prior[leg] = closing
        same("statement", "roll forward", sorted(expected, key=lambda x: x["leg"]), p["open_items"])
        current = audit["closing_cash"]
        previous_cut = when
    same("allocation", "orders customers residue and totals", audit, arm["allocation"])
    return audit["total"]


def check_arm(config, index, arm, physical):
    terms = config["terms"]
    cut = terms["first_ms"] + 1 if config.get("through") == "first_collection" else DAY["horizon_ms"]
    journal = arm["journal"]
    opening, sales, work, pending = source_records(config, index, physical, cut)
    if physical is None:
        study = config["study"]
        same(
            "pair",
            "authored exchange",
            {
                "authored_exchange": True,
                "substitute": bool(index),
                "reverse": study["reverse"],
                "delay": study["delay"],
            },
            arm["source"],
        )
        for bill in journal["invoices"]:
            o = bill["order"]
            at = terms["example"]["completed_ms"]
            proof = {
                "account": ACCOUNTS[o],
                "car": None,
                "unloaded_kg": None,
                "setout": None,
                "service": "authored_settlement_control",
                "placed": {"t": at - 1, "control": o},
                "completed": {"t": at, "control": o},
            }
            same("event", "authored delivery", proof, bill["source"])
    else:
        case = case_for(config, index)["case"]
        outside = config["study"].get("arm", {}).get("denial", "none")
        same(
            "pair",
            "receipt",
            {
                "case": case,
                "outside_event": outside,
                "clock_ms": DAY["horizon_ms"],
                "rule_encoding": case["wait_ms"] * 3,
                "input": physical["input"],
            },
            arm["source"],
        )
        same("pair", "physical case", case, physical["case"])
        same("event", "refusals", physical["refusals"], journal["refusals"])
        deliveries = {r["source"]["order"]: r for r in physical["deliveries"]}
        for bill in journal["invoices"]:
            d = deliveries[bill["order"]]
            same(
                "event",
                "actual delivery",
                {
                    "account": d["source"],
                    "car": d["car"],
                    "unloaded_kg": d["unloaded_kg"],
                    "setout": d["setout"],
                    "service": d["service"],
                    "placed": d["placed"],
                    "completed": d["completed"],
                },
                bill["source"],
            )
    same(
        "event",
        "money and service",
        [opening, sorted(sales), pending],
        [journal["opening_cents"], journal["delivered"], journal["unperformed"]],
    )
    rows = events(journal, terms, sales, work, cut)
    schedule = sorted({terms["first_ms"] + 1, cut})
    totals = statement(arm, schedule, rows, opening, cut)
    net = None if journal["gaps"] else totals["earned"] - totals["incurred"]
    same("support", "point net", net, arm["net_cents"])
    return {
        "cash": totals["receipts"] - totals["disbursements"],
        "net": net,
        "orders": len(arm["allocation"]["orders"]),
        "legs": len(rows),
        "receivables": totals["receivables"],
        "payables": totals["payables"],
        "unallocated": arm["allocation"]["unallocated"],
        "unperformed": len(pending),
        "first_gap": journal["gaps"][:1],
    }


def account_changes(base, arm, partial):
    unpriced = {g["order"] for a in (base, arm) for g in a["journal"]["gaps"]}
    customers = {ACCOUNTS[o]["customer"] for o in unpriced}

    def difference(before, after, supported):
        out = {field: after[field] - before[field] for field in FIELDS}
        out["cash_cents"] = out["receipts"] - out["disbursements"]
        out["net_cents"] = out["earned"] - out["incurred"] if supported and not partial else None
        if not supported:
            out.update(earned=None, receivables=None)
        return out

    a, b = base["allocation"], arm["allocation"]
    out = {"unallocated": difference(a["unallocated"], b["unallocated"], True)}
    for key, gaps in [("orders", unpriced), ("customers", customers)]:
        same("allocation", key + " population", sorted(a[key]), sorted(b[key]))
        out[key] = {i: difference(v, b[key][i], int(i) not in gaps) for i, v in a[key].items()}
    return out


def comparisons(config, report):
    partial = config.get("through") == "first_collection"
    cut = config["terms"]["first_ms"] + 1 if partial else DAY["horizon_ms"]
    same(
        "pair",
        "header",
        [
            "frr.bundle-cash/v1",
            "USD",
            "cent",
            "evaluator_only",
            "no-claim",
            "synthetic_management",
            "equal_whole_cents_per_order_with_unallocated_remainder",
            config["study"],
            "first_collection" if partial else "close",
            cut,
            DAY["horizon_ms"],
        ],
        [
            report[k]
            for k in (
                "schema",
                "currency",
                "unit",
                "scope",
                "reality",
                "authority",
                "allocation",
                "study",
                "through",
                "through_ms",
                "horizon_ms",
            )
        ],
    )
    arms = report["arms"]
    grid = config["study"]["kind"] == "cell"
    same("pair", "population", 16 if grid else 2, len(arms))
    cash, net, count, invested, service = [], [], [], [], []
    gaps = []
    for i, arm in enumerate(arms):
        total = arm["allocation"]["total"]
        cash.append(total["receipts"] - total["disbursements"])
        net.append(arm["net_cents"])
        invested.append(arm["journal"]["intervention_cents"])
        service.append(set(arm["journal"]["delivered"]))
        count.append(len(service[-1]))
        gaps.extend((g["at_ms"], i, g["order"], g) for g in arm["journal"]["gaps"])
        if config["study"]["kind"] != "substitution":
            same("pair", "fixed rule", case_for(config, i)["case"], arm["source"]["case"])
    changes = []
    for i in range(len(arms)):
        value = None if partial or None in (net[0], net[i]) else net[i] - net[0]
        charge = invested[i] - invested[0]
        changes.append(
            dict(
                gained=sorted(service[i] - service[0]),
                displaced=sorted(service[0] - service[i]),
                volume=count[i] - count[0],
                investment_cents=charge,
                cash_cents=cash[i] - cash[0],
                net_cents=value,
                break_even_investment_cents=None if value is None else value + charge,
                **account_changes(arms[0], arms[i], partial),
            )
        )
    comparison = report["comparison"]
    same("delta", "paired changes", changes, comparison["deltas"])
    state = "partial" if partial else "unresolved" if gaps else "complete"
    first = None if not gaps else {"arm": min(gaps)[1], "gap": min(gaps)[3]}
    same("support", "first gap", [state, first], [comparison["status"], comparison["first_gap"]])
    ranks = terms = None
    if grid and state == "complete":
        scores = {"cash": cash, "net": net, "volume": count}
        ranks = {k: [i for i, v in enumerate(a) if v == max(a)] for k, a in scores.items()}
        # Direct inclusion/exclusion, independent of the native in-place transform.
        terms = {
            key: [
                sum(
                    (-1) ** (mask.bit_count() - s.bit_count()) * values[s]
                    for s in range(16)
                    if s & mask == s
                )
                for mask in range(16)
            ]
            for key, values in {"cash_cents": cash, "net_cents": net, "volume": count}.items()
        }
    same("ranking", "all ties", ranks, comparison["ranking"])
    same("interaction", "full cell", terms, comparison["interactions"])
    return {
        "arms": len(arms),
        "status": state,
        "ranking": ranks,
        "first_gap": first,
        "reversals": sum(
            1 for d in changes if d["net_cents"] is not None and d["net_cents"] * d["cash_cents"] < 0
        ),
    }


def ask_cash(ex, name, config, reason=None):
    return ask(ex, name, config, refusal=reason, command="bundle-cash")


def physical_run(ex, config, index):
    scenario = case_for(config, index)
    day = ask(ex, "day-" + str(index), scenario)
    rows = native_rows(read("reference-runs/grid.stdout"))
    verify(day, scenario["case"], rows, read("reference-runs/topology.stdout"))
    return day


def mutate(name, ex):
    owner = {
        "hide-sunk": "staging-failure",
        "shift-charge": "tonnage",
        "early-rounding": "indexed-tonnage",
        "duplicate-switch-credit": "incomplete-tariff",
        "wrong-unload": "tonnage",
        "wrong-setout": "tonnage",
        "hide-fuel-gap": "unknown-fuel",
        "premature-cash": "late",
        "unprice-as-zero": "unknown-fuel",
        "fake-interaction": "cell-0-0",
        "false-ranking": "cell-0-0",
    }.get(name, "displaced")
    clean = read(owner + "-runs/result.stdout")
    config = request(owner)

    def audit(v):
        if owner not in CELLS:
            for i, arm in enumerate(v["arms"]):
                day = read(f"{owner}-runs/day-{i}.stdout") if owner in PAIRS else None
                check_arm(config, i, arm, day)
        return comparisons(config, v)

    audit(clean)
    mutant = deepcopy(clean)
    arm = mutant["arms"][1]
    ledger = arm["journal"]
    if name == "erase-lost":
        mutant["comparison"]["deltas"][1].update(displaced=[], cash_cents=100)
    elif name == "move-loss":
        orders = mutant["comparison"]["deltas"][1]["orders"]
        orders["100"], orders["102"] = orders["102"], orders["100"]
    elif name == "double-payment":
        payment = next(
            f for f in ledger["flows"] if f["event"]["kind"] == "cash_moved" and f["event"]["cents"] < 0
        )
        ledger["flows"].append(deepcopy(payment))
    elif name in ("exchange-receipts", "unknown-transfer"):
        a, b = [
            f["event"]
            for f in mutant["arms"][0]["journal"]["flows"]
            if f["event"]["kind"] == "cash_applied" and f["event"]["at_ms"] == config["terms"]["first_ms"]
        ]
        if name == "exchange-receipts":
            a["transfer"], b["transfer"] = b["transfer"], a["transfer"]
        else:
            a["transfer"] = "missing-receipt"
    elif name == "late-reapplication":
        # Move a single reapplication inside the same period and make the
        # statement agree. Balances and roll-forwards remain identical.
        applied = next(
            e
            for flow in ledger["flows"]
            if (e := flow["event"])["kind"] == "cash_applied"
            and e["at_ms"] == config["terms"]["first_ms"] + 2
        )
        settled = arm["management"]["periods"][-1]["settlements"]
        recorded = next(e for e in settled if e == applied)
        applied["at_ms"] += 1
        recorded["at_ms"] = applied["at_ms"]
        settled.sort(key=settlement_key)
    elif name == "boolean-correction":
        reversal = next(f["event"] for f in ledger["flows"] if f["event"]["kind"] == "correction")
        recorded = next(e for e in arm["management"]["periods"][0]["settlements"] if e == reversal)
        same("activation", "one cent", 1, reversal["cents"])
        recorded["cents"] = reversal["cents"] = True
    elif name == "double-preparation":
        leg = next(row for row in ledger["legs"] if row["recognition"]["family"] == "commitment")
        ledger["legs"].append(deepcopy(leg))
    elif name == "hide-sunk":
        ledger["legs"] = [
            row for row in ledger["legs"] if "preposition/commitment" not in row["recognition"]["leg"]
        ]
    elif name == "shift-charge":
        lines = next(b for b in ledger["invoices"] if b["order"] == 100)["pricing"]["lines"]
        same("activation", "two charges", ["linehaul", "switching"], [line["code"] for line in lines])
        lines[0]["amount_cents"] += 1
        lines[1]["amount_cents"] -= 1
    elif name in ("early-rounding", "duplicate-switch-credit"):
        invoices = mutant["arms"][0]["journal"]["invoices"]
        if name == "early-rounding":
            pricing = next(b for b in invoices if b["order"] == 103)["pricing"]
            same("activation", "indexed extension", 8312, pricing["total_cents"])
            # Rounding 95 * 7/8 before multiplying by 100 loses 12 cents.
            pricing["lines"][0]["amount_cents"] = pricing["total_cents"] = 8300
        else:
            pricing = next(b for b in invoices if b["order"] == 100)["pricing"]
            same(
                "activation",
                "duplicate service",
                [{"code": "switching", "reason": "duplicate_service"}],
                pricing["gaps"],
            )
            pricing["lines"].append(
                {"code": "switching", "basis": {"kind": "handling", "units": 1}, "amount_cents": 100}
            )
    elif name in ("wrong-unload", "wrong-setout"):
        order = 103 if name == "wrong-unload" else 100
        bill = next(b for b in ledger["invoices"] if b["order"] == order)
        leg = next(row for row in ledger["legs"] if row["recognition"]["leg"] == bill["leg"])
        if name == "wrong-unload":
            bill["source"]["unloaded_kg"] -= 1
        else:
            bill["source"]["setout"]["oseq"] += 1
        leg["source"] = deepcopy(bill["source"])
    elif name == "hide-fuel-gap":
        ledger["gaps"][0]["reason"]["pricing_gaps"] = []
    elif name == "premature-cash":
        arm["management"]["periods"][-1]["receipts_cents"] += 110
    elif name == "share-twice":
        arm["allocation"]["orders"]["102"]["payables"] += 7
    elif name == "missing-order":
        arm["allocation"]["orders"].pop("103")
    elif name == "missing-idle-customer":
        same("activation", "idle customer", bucket(), arm["allocation"]["customers"].pop("83"))
    elif name == "alias-customer":
        arm["allocation"]["customers"]["81"]["earned"] += 110
    elif name == "unprice-as-zero":
        arm["net_cents"] = 0
    elif name == "fake-interaction":
        mutant["comparison"]["interactions"]["net_cents"][7] += 1
    elif name == "false-ranking":
        mutant["comparison"]["ranking"]["net"].append(16)
    elif name == "disappear-bill":
        items = arm["management"]["periods"][-1]["open_items"]
        items.remove(next(x for x in items if x["leg"] == "work/example/shared"))
    elif name == "accounting-authority":
        arm["management"]["authority"] = "authoritative"
    elif name == "ledger-currency":
        arm["management"]["currency"] = "CAD"
    elif name == "unplanned-close":
        arm["management"]["periods"][0]["scheduled_close"] = False
    elif name == "misordered-receipt":
        first = arm["management"]["periods"][0]["settlements"]
        first[0], first[1] = first[1], first[0]
    elif name == "false-exchange-source":
        arm["source"]["authored_exchange"] = False
    elif name.startswith("unapplied-"):
        pending = arm["management"]["periods"][0]["unapplied"]
        same("activation", name + ".pending", [1, 1], [r["remaining_cents"] for r in pending])
        if name == "unapplied-party":
            pending[0]["party"] = pending[1]["party"]
        elif name == "unapplied-time":
            pending[0]["moved_at_ms"] += 1
        elif name == "unapplied-original":
            pending[0]["original_cents"] += 1
        elif name == "unapplied-duplicate":
            pending.append(deepcopy(pending[0]))
        elif name == "unapplied-balanced":
            pending[0]["remaining_cents"] += 1
            pending[1]["remaining_cents"] -= 1
        else:
            raise ValueError(name)
    else:
        raise ValueError(name)
    same("activation", name, True, encode(clean) != encode(mutant))
    ex.save("planted", encode(mutant))
    try:
        audit(mutant)
    except Divergence as fault:
        same("detector", name, PLANTS[name], fault.record["check"])
        if PLANT == name:
            raise
        return {
            "activated": True,
            "check": fault.record["check"],
            "where": fault.record["where"],
            "control": sha(encode(clean)),
            "planted": sha(encode(mutant)),
        }
    raise Divergence("unexpected_pass", name, PLANTS[name], "accepted")


def negative(step, ex):
    bad = request("restart")
    if step == "unstaged-closure":
        bad = request("staging-failure")
        bad["study"]["arm"]["mask"] = 5
    elif step == "missing-account":
        bad["terms"]["contracts"].pop()
    elif step == "wrong-account":
        bad["terms"]["contracts"][1]["source"]["customer"] = 81
    elif step == "wrong-tonnage":
        bad = request("tonnage")
        bad["terms"]["contracts"][3]["rate"]["linehaul"]["weight_kg"] -= 1
    elif step == "double-switch":
        bad["terms"]["contracts"][0]["rate"]["accessorials"][0]["units"] = 2
    elif step == "change-physical":
        bad["terms"]["physical_sha256"] = "0" * 64
    elif step == "move-horizon":
        bad["terms"]["second_ms"] = DAY["horizon_ms"] + 1
    else:
        prefix = read("restart-runs/partial.stdout")
        if step == "change-policy":
            bad["study"]["arm"]["wait_ms"] = 1
        elif step == "change-balance":
            prefix["arms"][1]["allocation"]["total"]["receivables"] += 1
        bad["resume"] = prefix
    return ask_cash(ex, "refusal", bad, BAD[step])


def expectation(step):
    return {
        "raw_exit": 2 if step in BAD else 0,
        "detector": PLANTS.get(step),
        "arm": ARMS.get(step),
        "refusal": BAD.get(step),
    }


def replay_case(ex, step, log):
    return replay(ex, step, log, PIN, expectation(step), perform)


def coverage(ex):
    children = Counter()
    arms = 0
    for step in STEPS[:-1]:
        previous = read(step + ".json")
        replay_case(ex, step, previous)
        children.update(run["raw_exit"] for run in previous["runs"])
        verify_counts(previous, STEPS, children, PLANTS, BAD)
        if step in ARMS:
            arms += 1
        elif step in PLANTS:
            same("detector", step, PLANTS[step], previous["observed"]["check"])
        elif step == "restart":
            same(
                "restart",
                "canonical bytes",
                digest_file("restart-runs/result.stdout"),
                digest_file("restart-runs/resumed.stdout"),
            )
    same("coverage", "96 distinct arms", 96, arms)
    # 98 reference + 6 cells + 96 days + 4 exchanges + 12 x 3 pairs,
    # two more restart runs, one unresolved cell and nine refusals.
    same("denominator", "successful and refused children", {0: 243, 2: 9}, dict(children))
    return {
        "arms": arms,
        "physical_cells": len(CELLS),
        "children": sum(children.values()),
        "refusals": children[2],
        "detectors": len(PLANTS),
        "exchanges": len(EXCHANGES),
        "failures": len([d for _, d in PAIRS.values() if d != "none"]),
    }


def perform(ex, step):
    if step == "reference":
        same(
            "input",
            "commercial terms",
            BASE["terms"]["physical_sha256"],
            digest_file(FILE.with_name("execute-bundles.json")),
        )
        return census(ex)
    if step == BINDING:
        return check_reference(ex, replay_case, PLANT == BINDING)
    if step == "coverage":
        return coverage(ex)
    if step in PLANTS:
        return mutate(step, ex)
    if step in BAD:
        return negative(step, ex)
    if step in ARMS:
        lag, wait, mask = ARMS[step]
        cell = f"cell-{lag}-{wait}"
        config = request(cell)
        result = read(cell + "-runs/result.stdout")
        return check_arm(config, mask, result["arms"][mask], physical_run(ex, config, mask))
    config = request(step)
    result = ask_cash(ex, "result", config)
    summary = comparisons(config, result)
    if step in CELLS:
        return summary
    if step == "partial-cell":
        same(
            "support",
            "withhold incomplete cell",
            ["unresolved", None],
            [summary["status"], result["comparison"]["interactions"]],
        )
        # Only the pricing terms changed. Use the same 16 operating days
        # as the priced cell, including any failed orders and sunk work.
        study = config["study"]
        days = {
            mask: key
            for key, (lag, wait, mask) in ARMS.items()
            if (lag, wait) == (study["lag_ms"], study["wait_ms"])
        }
        same("support", "price-only comparison", list(range(16)), sorted(days))
        summary["accounts"] = [
            check_arm(config, mask, arm, read(f"{days[mask]}-runs/day-{mask}.stdout"))
            for mask, arm in enumerate(result["arms"])
        ]
        return summary
    inputs = [None, None] if step in EXCHANGES else [physical_run(ex, config, i) for i in range(2)]
    summary["accounts"] = [check_arm(config, i, arm, inputs[i]) for i, arm in enumerate(result["arms"])]
    change = result["comparison"]["deltas"][1]
    if step in EXCHANGES:
        _, _, cash, net = EXCHANGES[step]
        same(
            "substitution",
            step,
            [cash, net, 0, [101], [102]],
            [change[k] for k in ("cash_cents", "net_cents", "volume", "gained", "displaced")],
        )
        same("substitution", "unpaid fee", 0 if step == "waived" else 7, summary["accounts"][1]["payables"])
        same(
            "substitution",
            "receivable",
            110 if step == "late" else 0,
            summary["accounts"][1]["receivables"],
        )
    if step == "restart":
        before = dict(config, through="first_collection")
        saved = ask_cash(ex, "partial", before)
        comparisons(before, saved)
        for i, arm in enumerate(saved["arms"]):
            check_arm(before, i, arm, inputs[i])
            same("restart", "correction pending", True, arm["allocation"]["total"]["unapplied"] > 0)
        resumed = ask_cash(ex, "resumed", dict(config, resume=saved))
        same("restart", "uninterrupted", result, resumed)
    summary["delta"] = change
    return summary


def run(binary, step):
    index = STEPS.index(step)
    log = {
        "case_id": step,
        "inputs": {},
        "expected": expectation(step),
        "runs": [],
        "first_mismatch": None,
        "observed": None,
        "ok": False,
        "binary_sha256": digest_file(binary),
        "fixture_sha256": PIN,
        "seed": DAY["seed"],
    }
    try:
        log["observed"] = perform(Execution(binary, log), step)
        log["ok"] = True
    except Divergence as e:
        log["first_mismatch"] = e.record
        print(f"{step}: {e}", file=sys.stderr)
    except (KeyError, IndexError, TypeError, ValueError, StopIteration) as e:
        log["first_mismatch"] = {"check": "schema", "where": step, "error": str(e)}
        print(f"{step}: {e}", file=sys.stderr)
    except (OSError, subprocess.SubprocessError) as e:
        log["first_mismatch"] = {"check": "infrastructure", "where": step, "error": str(e)}
        print(f"{step}: {e}", file=sys.stderr)
    seen = [read(s + ".json") for s in STEPS[:index] if Path(s + ".json").is_file()] + [log]
    log["counts"] = {
        "enrolled": len(STEPS),
        "executed": len(seen),
        "passed": sum(r["ok"] for r in seen),
        "failed": sum(not r["ok"] for r in seen),
        "missing": index + 1 - len(seen),
        "unexecuted": len(STEPS) - index - 1,
        "skipped": 0,
        "native_children": sum(len(r["runs"]) for r in seen),
        "activated": sum(r["ok"] and r["case_id"] in PLANTS for r in seen),
        "refusals": sum(r["ok"] and r["case_id"] in BAD for r in seen),
        "unexpected_pass": sum(
            (r["first_mismatch"] or {}).get("check") == "unexpected_pass"
            or (r["case_id"] in BAD and any(c["raw_exit"] == 0 for c in r["runs"]))
            for r in seen
        ),
    }
    write(step + ".json", encode(log) + b"\n")
    if (log["first_mismatch"] or {}).get("check") == "infrastructure":
        return 3
    return 0 if log["ok"] else 2


def main():
    arg = argparse.ArgumentParser(description=__doc__)
    actions = arg.add_subparsers(dest="action", required=True)
    actions.add_parser("plan").add_argument("predicate")
    execute = actions.add_parser("step")
    execute.add_argument("binary", type=executable)
    execute.add_argument("step", choices=STEPS)
    parsed = arg.parse_args()
    if parsed.action == "plan":
        print(encode(plan(parsed.predicate)).decode())
        return 0
    return run(parsed.binary, parsed.step)


if __name__ == "__main__":
    sys.exit(main())
