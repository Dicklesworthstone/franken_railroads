"""BDX-0063. Independent finite experiment over the actual order receipts.

The comparator and the timing report are never inputs to the objective.
The source fixture determines the history, the feasibility walk checks the
book, and the Cartesian product below visits every encoded action map.
"""
from fractions import Fraction
from itertools import product

from order_oracle import (ARMS, PIN, Divergence, arm_bytes, decode, inspect,
                          native_rows, same, sha)


KEY = {world: key for key, world in ARMS.items()}
LAW = (10, 3, 7)
BASE_HISTORIES = tuple(enumerate(LAW))
PARTITIONS = ("blind", "isolate_prompt", "isolate_next", "isolate_late", "full")
ACCURACY = (10, 12, 15, 16, 18, 19, 20)
TIMELINE = ["signal_delivery", "investment", "opening_stock", "submission"]
ACTIONS = ("submit_now", "defer_once")
N = 64


def policy(index):
    mask, encoding = divmod(index, 4)
    return dict(mask=mask, encoding=encoding)


def rule(index):
    return dict(if_reported=ACTIONS[index % 2], if_missing=ACTIONS[index // 2 % 2])


def stock(mask, lag, tick=0):
    # The investment is fixed before we read this inventory. A report on the
    # cursor is visible, just one tick later is indistinguishable from absent.
    raw = arm_bytes(KEY[lag, 0, mask])
    visible = {c["car"]: c["yard"] for c in decode(raw)["inventory"] if c["reported_ms"] <= tick}
    return dict(cursor_ms=tick, car_3=f"yard{visible[3]}" if 3 in visible else "unreported")


def act(response, observation):
    branch = "if_missing" if observation["car_3"] == "unreported" else "if_reported"
    return dict(key="shortline/order/101/opening", policy_version=1, cursor_ms=0, action=response[branch])


def dot(left, right):
    return sum(a*b for a, b in zip(left, right, strict=True))


def fraction(n, d):
    if d <= 0:
        raise Divergence("mass", "denominator", "positive", d)
    return dict(numerator=n, denominator=d)


class Roster:
    """A checked book for every distinct mask, lag and first submission."""
    def __init__(self, grid):
        # The input transport may have an arbitrary order. Verify cardinality
        # and keys before indexing so that duplicate rows cannot disappear.
        ordered = sorted(grid["cases"], key=lambda r: (r["lag_ms"], r["wait_ms"], r["mask"]))
        self.books = native_rows(dict(grid, cases=ordered))
        self.fills = {}
        self.visited = self.feasible = 0
        for key, row in self.books.items():
            raw = arm_bytes(key)
            info = inspect(raw, row["report"], baseline=key, attempts=row["attempts"])
            self.visited += info["visited"]
            self.feasible += info["feasible"]
            self.fills[ARMS[key]] = info["filled"]

        self.rows = []
        aliases = {}
        for i in range(N):
            p = policy(i)
            mask = p["mask"]
            price = sum(cost for bit, cost in [(8, 20), (4, 10), (2, 10), (1, 50)] if mask & bit)
            waits, fills, receipts, outcomes = [], [], [], []
            for lag in range(3):
                decision = act(rule(i), stock(mask, lag))
                wait = ACTIONS.index(decision["action"])
                key = KEY[lag, wait, mask]
                waits.append(wait)
                receipts.append(sha(arm_bytes(key)))
                fills.append(self.fills[lag, wait, mask])
                outcomes.append(100 * (fills[-1]-2) - price - 10*wait)
            canonical = aliases.setdefault((mask, *waits), p["encoding"])
            self.rows.append(dict(policy=p, purchase_cost=price, submitted_ms=waits,
                                  scenario_sha256=receipts, distinct_fills=fills, payoff=outcomes,
                                  representative=canonical))
        self.envelope = [max(r["payoff"][s] for r in self.rows) for s in range(3)]
        for r in self.rows:
            r["regret"] = [v-u for v, u in zip(self.envelope, r["payoff"], strict=True)]

    def canonical(self, index):
        return 4*(index//4) + self.rows[index]["representative"]

    def bind(self, key, raw, observed):
        """Bind opaque path digests as well as the independently walked facts."""
        same("scenario", key, sha(arm_bytes(key)), sha(raw))
        same("binding", key+".input_digest", self.books[key]["report"]["input_digest"],
             observed["input_digest"])
        same("replay", key, self.books[key]["report"], observed)
        checked = inspect(raw, observed)
        same("fill", key, self.fills[ARMS[key]], checked["filled"])


def channel(kind, sensitivity=None, specificity=None):
    """Exogenous message frequencies in each true regime, independent of mask."""
    if kind == "late_warning":
        return {"ordinary": (specificity, specificity, 20-sensitivity),
                "warning": (20-specificity, 20-specificity, sensitivity)}
    if kind == "blind":
        return {"none": (1, 1, 1)}
    if kind == "full":
        return {"green": (1, 0, 0), "amber": (0, 1, 0), "red": (0, 0, 1)}
    isolated = PARTITIONS.index(kind) - 1
    return {"ordinary": tuple(int(i != isolated) for i in range(3)),
            "warning": tuple(int(i == isolated) for i in range(3))}


def search(roster, messages, histories=BASE_HISTORIES, *, budget=None, order=range(N)):
    """Brute force full triples as well as pairs. Group aliases only at the end."""
    mass = [0, 0, 0]
    for state, count in histories:
        if count < 0:
            raise Divergence("mass", str(state), "nonnegative", count)
        mass[state] += count
    scale = sum(col[0] for col in messages.values())
    same("driver", "frequency totals", [scale]*3, [sum(row) for row in zip(*messages.values(), strict=True)])
    weights = [[a*b for a, b in zip(mass, col, strict=True)] for col in messages.values()]
    scores = [[dot(row["payoff"], w) for row in roster.rows] for w in weights]
    active = [j for j, w in enumerate(weights) if sum(w)]
    if not active:
        raise Divergence("mass", "support", "nonempty", mass)
    size = len(messages)
    required = N**size
    best, visited, raw_ties = None, 0, []
    for mapping in product(order, repeat=size):
        if visited == budget:
            return dict(status="unresolved", required=required, visited=visited)
        total = sum(column[i] for column, i in zip(scores, mapping, strict=True))
        visited += 1
        if best is None or total > best:
            best, raw_ties = total, [mapping]
        elif total == best:
            raw_ties.append(mapping)
    same("enumeration", "visited", required, visited)
    same("enumeration", "policy roster", list(range(N)), sorted(order))
    grouped = {tuple(roster.canonical(i) if j in active else None for j, i in enumerate(m))
               for m in raw_ties}

    def worst(mapping):
        return max(roster.rows[mapping[j]]["regret"][s] for j in active
                   for s, count in enumerate(weights[j]) if count)

    picked = min(grouped, key=lambda m: (worst(m), m))
    cells, instructions = [], []
    for j, (name, counts) in enumerate(zip(messages, weights, strict=True)):
        indices = sorted({m[j] for m in grouped if m[j] is not None})
        i = picked[j]
        row = roster.rows[i] if i is not None else {}
        response = rule(i) if i is not None else None
        cells.append(dict(**{"class": name}, mass=sum(counts), state_weights=counts,
                          choice=row.get("policy"), rule=response, regret=row.get("regret"),
                          ties=[policy(k) for k in indices], submitted_ms=row.get("submitted_ms"),
                          contribution=0 if i is None else scores[j][i]))
        if i is not None:
            instructions.append(dict(signal=name, mask=i//4, rule=response))
    # Each observed class permits one independently chosen rule. Its Cartesian
    # tie set must equal the set of complete maximizing maps, including aliases.
    ties = list(product(*(c["ties"] or [None] for c in cells)))
    same("enumeration", "co-winners", len(grouped), len(ties))
    upper = dot(roster.envelope, mass) * scale
    if best > upper or (size == 3 and best != upper):
        raise Divergence("bound", "state maxima", upper, best)
    return dict(status="complete", visited=visited, encoded_ties=len(raw_ties), distinct_ties=len(grouped),
                classes=cells, instructions=instructions, worst_regret=worst(picked),
                value=fraction(best, sum(mass)*scale), scale=scale)


def offer(kind="isolate_late", *, rates=None, law=LAW, fees=None, budget=4096, delay=0, **clock):
    forecast = dict(kind=kind)
    if rates is not None:
        forecast = dict(kind="late_warning", sensitivity=rates[0], specificity=rates[1])
    driver = dict(forecast=forecast, licensed=True, issued_ms=-3, delivered_ms=-2, expires_ms=0)
    driver.update(clock)
    return dict(source_sha256=PIN, law=list(law) if law is not None else None,
                driver=driver, mapping_budget=budget, latency_tenths=delay,
                fee_tenths=[0]*len(channel(**forecast)) if fees is None else list(fees))


def support_only(roster):
    costs = [max(r["regret"]) for r in roster.rows]
    winners = sorted({roster.canonical(i) for i, v in enumerate(costs) if v == min(costs)})
    fallback = dict(choice=policy(winners[0]), worst_regret=min(costs), ties=[policy(i) for i in winners])
    return dict(status="support_only", criterion="worst_regret", fallback=fallback,
                recommendation=[dict(signal="none", mask=winners[0]//4, rule=rule(winners[0]))])


def compare(roster, study):
    """Compare exact expected net benefits, without rounding the quoted fee."""
    driver = study["driver"]
    delivered = driver["delivered_ms"]
    reason = None
    if not driver["licensed"]:
        reason = "not_licensed"
    elif delivered is None:
        reason = "not_delivered"
    elif delivered >= 0:
        reason = "too_late"
    elif driver["expires_ms"] < 0:
        reason = "expired"
    if study["law"] is None:
        if study["mapping_budget"] < N:
            return dict(status="unresolved", reason="incomplete_coverage", required=N), None
        return support_only(roster), None
    history = tuple(enumerate(study["law"]))
    blind = search(roster, channel("blind"), history)
    fallback = blind["classes"][0]
    messages = channel("blind") if reason else channel(**driver["forecast"])
    # Production can take three separable maxima. The independent bound
    # below still visits all triples when the offer admits all three cells.
    required = {1: N, 2: N**2, 3: 3*N}[len(messages)]
    if study["mapping_budget"] < required:
        return dict(status="unresolved", reason="incomplete_coverage", required=required), None
    if reason:
        return dict(status="unavailable", reason=reason, buy=False, value=blind["value"],
                    fallback=fallback, recommendation=blind["instructions"]), blind
    proposal = search(roster, messages, history)
    units = proposal["value"]["denominator"]
    total = proposal["value"]["numerator"]
    fees = Fraction(0)
    for cell, quote in zip(proposal["classes"], study["fee_tenths"], strict=True):
        if cell["mass"] and quote is None:
            return dict(status="unresolved", reason="unpriced_branch"), proposal
        if cell["mass"]:
            fees += Fraction(cell["mass"], units) * Fraction(quote, 10)
    before = Fraction(blind["value"]["numerator"], blind["value"]["denominator"])
    gain = Fraction(total, units) - before
    ceiling = gain - Fraction(study["latency_tenths"], 10)
    net = ceiling - fees

    def exact(value, denominator=10*units):
        n = value * denominator
        same("arithmetic", "whole numerator", 1, n.denominator)
        return fraction(n.numerator, denominator)

    frequencies = [list(row)+[0]*(3-len(row)) for row in zip(*messages.values(), strict=True)]
    return dict(status="compared", classes=proposal["classes"], fallback=fallback,
                comparisons=required, separable=len(messages) == 3, worst_regret=proposal["worst_regret"],
                scale=proposal["scale"], frequency=frequencies, buy=net > 0,
                recommendation=(proposal if net > 0 else blind)["instructions"],
                value=proposal["value"], act_now=blind["value"], fee=exact(fees),
                gross_gain=exact(gain, units), net_gain=exact(net), fee_ceiling=exact(ceiling),
                chosen_value=exact(before+max(net, 0)),
                full_information=fraction(dot(roster.envelope, study["law"]), sum(study["law"]))), proposal


def histories(study, instructions):
    """Only the protected evaluator can attach a regime to a public trace."""
    if not instructions:
        raise Divergence("purchase", "instructions", "at least one", instructions)
    blind = instructions[0]["signal"] == "none"
    messages = channel("blind") if blind else channel(**study["driver"]["forecast"])
    # With no weights, check every support member and never compute a mean.
    law = study["law"]
    for name, frequencies in messages.items():
        for lag, count in enumerate(frequencies):
            if count and (law is None or law[lag]):
                yield name, lag


def trace(instruction, lag):
    mask = instruction["mask"]
    observation = stock(mask, lag)
    decision = act(instruction["rule"], observation)
    wait = ACTIONS.index(decision["action"])
    return dict(events=[dict(signal=instruction["signal"]),
                        dict(mask=mask, rule=instruction["rule"]), observation, decision],
                receipt=KEY[lag, wait, mask])


def check_history(study, instructions, traces):
    """Stop at the first illegal decision, even when the total is unchanged."""
    expected = list(histories(study, instructions))
    same("coverage", "emissions", sorted(expected), sorted(traces))
    by_signal = {r["signal"]: r for r in instructions}
    same("coverage", "subscriptions", sorted({s for s, _ in expected}), sorted(by_signal))
    same("coverage", "one rule per signal", len(instructions), len(by_signal))
    for name, lag in expected:
        legal = trace(by_signal[name], lag)
        actual = traces[name, lag]
        for event, correct, observed in zip(TIMELINE, legal["events"], actual["events"], strict=True):
            same(event, f"{name}.{lag}", correct, observed)
        same("receipt", f"{name}.{lag}", legal["receipt"], actual["receipt"])


def expand(study, instructions):
    by_signal = {r["signal"]: r for r in instructions}
    return {(s, lag): trace(by_signal[s], lag) for s, lag in histories(study, instructions)}


def header(roster, report):
    fields = dict(schema="frr.shortline-report-warning/v1", reality="no-claim", scope="evaluator_only",
                  source_sha256=PIN, unit="synthetic_utility", purchase_ms=-1,
                  order=TIMELINE, bits=dict(F=1, S=2, E=4, L=8),
                  tie_break=["least_worst_regret", "mask", "encoding"], envelope=roster.envelope)
    same("experiment", "header", fields, {k: v for k, v in report.items()
                                         if k not in ("policies", "calibration", "study", "result")})
    ordered = sorted(report["policies"], key=lambda x: (x["policy"]["mask"], x["policy"]["encoding"]))
    same("payoffs", "policies", roster.rows, ordered)
