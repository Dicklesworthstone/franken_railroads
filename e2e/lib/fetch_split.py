#!/usr/bin/env python3
"""BD-0034. Prepare content-addressed inputs and check the independent E-SRC run."""
import gzip
import json
import os
from pathlib import Path
import re
import socket
import subprocess
import sys

REPO = Path(__file__).resolve().parents[2]
INGEST = REPO / "fixtures/ingest"
IOWA = REPO / "fixtures/net/A-NET-1/iowa-s1.json"
ROOTS = ("frr-ingest", "frr-net", "frr-infer", "frr-recon", "frr-gen")
GOLDEN = "rebuild.golden"
REGION = "rebuild.roadbed_s1_iowa"
R1 = "rebuild.offline_720_755"
R1_FETCH = "refusal.live_720"
CONTROLS = ("refusal.live_fetch", "refusal.second_registry")


def need(value, reason):
    if not value:
        raise ValueError(reason)


def digest(value):
    need(isinstance(value, str) and re.fullmatch("[a-f0-9]{64}", value), "digest")
    return value


def read(path):
    return json.loads(path.read_bytes())


def wire(obj):
    return json.dumps(obj, separators=(",", ":"), sort_keys=True).encode()


def write(path, obj):
    with path.open("xb") as dest:
        dest.write(wire(obj))


def inventory():
    """Expected table IDs from the committed goldens, independent of Cab."""
    tables = {}
    for expected in sorted(INGEST.rglob("expected.digest")):
        path = expected.parent
        row = read(path / "snapshots.json")
        key = digest(row["input"]["snapshot"])
        need(key not in tables, "duplicate golden snapshot")
        tables[key] = dict(source=row["source"], digest=digest(expected.read_text().strip()),
                           quarantine=row["source"] == "SRC-US-094",
                           synthetic=row["origin"].startswith("synthetic/"))
    return tables


def stage(root, *, r1=False):
    """Unpack the fixture blobs outside the artifact upload tree.

    Waybill reseals the manifest, checks every object digest and supplies
    a scoped reader to each parser. No output folder doubles as a cache.
    """
    need(root.is_absolute(), "absolute scratch root required")
    root.mkdir(mode=0o700, parents=True, exist_ok=False)
    os.umask(0o077)

    def put(row, pieces):
        pin = row["input"]
        blobs = pin.get("blobs") or [pin["blob"]]
        need(len(blobs) == len(pieces), "wrong manifest length")
        lane = "quarantine" if row["source"] == "SRC-US-094" else "open"
        folder = Path("store", lane, "raw", digest(pin["snapshot"]))
        (root / folder).mkdir(parents=True)
        for key, body in zip(blobs, pieces):
            rel = folder / digest(key)
            with (root / rel).open("xb") as f:
                f.write(body)
            if row["source"] == "SRC-US-032":
                # Redirect a real registered input to each prohibited origin.
                # Give the URL cache the right bytes so a content-only check fails.
                live, other = [root / step / rel for step in CONTROLS]
                live.parent.mkdir(parents=True)
                other.parent.mkdir(parents=True)
                cache = root / CONTROLS[1] / "url-cache" / "www.stb.gov" / "r1.xlsx"
                cache.parent.mkdir(parents=True)
                with cache.open("xb") as f:
                    f.write(body)
                live.symlink_to("https://www.stb.gov/r1.xlsx")
                other.symlink_to(cache)
            elif not r1:
                # Keep every other object available in both stores. Otherwise
                # following a redirect would still fail on a missing input,
                # and the result would depend on which parser ran first.
                for step in CONTROLS:
                    sibling = root / step / rel
                    sibling.parent.mkdir(parents=True, exist_ok=True)
                    os.link(root / rel, sibling)

    if r1:
        path = INGEST / "SRC-US-094/1.0"
        for schedule in (720, 755):
            row = read(path / f"schedule{schedule}.json")
            need(row["source"] == "SRC-US-094", "expected a quarantined publisher input")
            put(row, [(path / f"quarantine/{schedule}.txt").read_bytes()])
            pin = row["input"]
            obj = Path("store/quarantine/raw", digest(pin["snapshot"]), digest(pin["blob"]))
            alt = root / R1_FETCH / obj
            alt.parent.mkdir(parents=True)
            if schedule == 720:
                alt.symlink_to("https://www.bnsf.com/25R1.pdf")
            else:
                os.link(root / obj, alt)
        return

    for expected in sorted(INGEST.rglob("expected.digest")):
        path = expected.parent
        row = read(path / "snapshots.json")
        if row["source"] == "SRC-US-094":
            names = ["quarantine/700-702.txt"]
        elif (path / "layer.json").is_file():
            names = ["layer.json", "ids.json", "page-1.json"]
        else:
            names = ["input.xlsx" if (path / "input.xlsx").is_file() else "input.csv"]
        put(row, [(path / name).read_bytes() for name in names])
    census = read(IOWA)
    for role in ("lines", "nodes"):
        row = census[role]
        layer = (INGEST / row["source"] / "1.0/layer.json").read_bytes()
        with gzip.open(REPO / f"fixtures/net/linkage/iowa-{role}.jsonl.gz") as source:
            data = source.read(6_000_001)
        need(len(data) <= 6_000_000, "oversize Iowa extract")
        put(row, [layer, *data.split(b"\n", 1)])


def command():
    """Wrap each checked child separately, including the initial probe."""
    python = [sys.executable, "-IB", str(Path(__file__).resolve()), "inside"]
    if sys.platform == "darwin":
        return ["/usr/bin/sandbox-exec", "-p",
                "(version 1)(allow default)(deny network*)(deny mach-lookup)",
                *python, "darwin"]
    if sys.platform == "linux":
        before = os.readlink("/proc/self/ns/net")
        # Neither the probe nor the reader needs to be root. A uid_map
        # write can fail even after creating both namespaces succeeded.
        return ["unshare", "--user", "--net", "--", *python, before]
    raise OSError("network isolation unavailable")


def isolated(before):
    if sys.platform == "linux":
        return (os.readlink("/proc/self/ns/net") != before and
                {name for _, name in socket.if_nameindex()} == {"lo"})
    if sys.platform == "darwin" and before == "darwin":
        import errno
        try:
            with socket.socket() as sock:
                sock.bind(("127.0.0.1", 0))
        except OSError as exc:
            return exc.errno in (errno.EPERM, errno.EACCES)
    return False


def dns(verified, resolve, host="www.stb.gov"):
    if not verified:
        return dict(status="NotRun", cause="network isolation unavailable", resolved=None)
    try:
        resolve(host, 443)
    except socket.gaierror as exc:
        if exc.errno in (socket.EAI_NONAME, socket.EAI_AGAIN, socket.EAI_FAIL):
            return dict(status="Isolated", resolved=False)
        return dict(status="NotRun", cause="inconclusive DNS probe", resolved=None)
    return dict(status="NotRun", cause="DNS resolved in sandbox", resolved=True)


def inside(before, *argv):
    report = dns(isolated(before), socket.getaddrinfo)
    if not argv:
        print(wire(report).decode())
        return
    need(report["status"] == "Isolated", "rebuild requires a network-off sandbox")
    step = os.environ["FRR_REBUILD_STEP"]
    root = Path(os.environ["FRR_REBUILD_ROOT"])
    need(step in (GOLDEN, REGION, R1, R1_FETCH, *CONTROLS), "unknown sandbox leg")
    if step == R1_FETCH:
        root /= step
        pin = read(INGEST / "SRC-US-094/1.0/schedule720.json")["input"]
        obj = root / "store/quarantine/raw" / digest(pin["snapshot"]) / digest(pin["blob"])
        need(os.readlink(obj) == "https://www.bnsf.com/25R1.pdf", "expected BNSF test redirect")
        attempt = dns(True, socket.getaddrinfo, "www.bnsf.com")
        need(attempt["resolved"] is False, "planted publisher lookup must fail")
    if step in CONTROLS:
        # Exercise the planted access inside the same sandbox as the
        # reader. Cab must independently reject the redirect when loading
        # the unchanged Waybill address, even when the bytes match.
        pin = read(INGEST / "SRC-US-032/1.0/snapshots.json")["input"]
        obj = Path("store/open/raw", digest(pin["snapshot"]), digest(pin["blob"]))
        root /= step
        ref = os.readlink(root / obj)
        if step == CONTROLS[0]:
            from urllib.parse import urlsplit
            url = urlsplit(ref)
            need(url.scheme == "https" and url.hostname == "www.stb.gov", "expected live URL")
            attempt = dns(True, socket.getaddrinfo, url.hostname)
            need(attempt["resolved"] is False, "planted DNS lookup must fail")
        else:
            need(Path(ref) == root / "url-cache/www.stb.gov/r1.xlsx", "expected alternate cache")
            need((root / obj).read_bytes() == (root.parent / obj).read_bytes(),
                 "cache should differ only in provenance")
    os.chdir(root)
    program = os.environ["FRR_REBUILD_BIN"]
    # Cab gets no repository locator, proxy variables or user state.
    os.execve(program, [program, *argv], {"LANG": "C", "PATH": os.defpath})


def probe():
    result = dict(status="NotRun", cause="sandbox launch failed", resolved=None)
    try:
        check = subprocess.run(command(), stdout=subprocess.PIPE, timeout=30, check=False)
        if check.returncode == 0:
            result = json.loads(check.stdout)
    except (OSError, subprocess.TimeoutExpired, ValueError) as exc:
        print(type(exc).__name__, file=sys.stderr)
    return result

def members():
    import tomllib
    return tomllib.loads((REPO / "Cargo.toml").read_text())["workspace"]["members"]


def planted_manifests(root):
    """Mirror only the manifests. Cargo still inspects the real library sources."""
    import tomllib
    root.mkdir()
    for item in ("Cargo.lock", "Cargo.toml"):
        with (root / item).open("xb") as out:
            out.write((REPO / item).read_bytes())
    for member in members():
        path = REPO / member
        need(path.is_relative_to(REPO) and ".." not in path.parts, "member location")
        text = (path / "Cargo.toml").read_text()
        # Absolute target paths avoid copying even a single Rust source.
        text = re.sub(r'(?m)^path\s*=\s*"(src/[^"]+)"\s*$',
                      lambda m: "path = " + json.dumps(str(path / m[1])) + "\n", text)
        text = re.sub(r'(\[\[test\]\]\nname = "([a-z_0-9]+)"\n)',
                      lambda m: m[1] + "path = " + json.dumps(str(path / "tests" / (m[2] + ".rs"))) + "\n", text)
        if member == "crates/frr-ingest":
            original = "frr-src.workspace = true"
            need(text.count(original) == 1, "unexpected frr-ingest dependency declaration")
            text = text.replace(original, 'frr-src = { workspace = true, features = ["fetch"] }')
        library = path / "src/lib.rs"
        need(library.is_file(), "missing member library")
        text += "\n[lib]\npath = " + json.dumps(str(library)) + "\n"
        doc = tomllib.loads(text)
        for group in ("bin", "test"):
            for target in doc.get(group, []):
                need(Path(target["path"]).is_file(), "missing target")
        dest = root / member
        dest.mkdir(parents=True)
        with (dest / "Cargo.toml").open("x") as out:
            out.write(text)


def audit(xtask, planted):
    root = REPO
    if planted:
        root = Path.cwd() / "manifests"
        planted_manifests(root)
    report = Path.cwd() / "audit.json"
    child = subprocess.run([xtask, "audit-fetch-split", "--report", report],
                           cwd=root, stdout=subprocess.PIPE, check=False)
    need(report.read_bytes() == child.stdout, "xtask output and report disagree")
    if planted:
        result = read(report)
        need(child.returncode == 3 and result["violations"] == len(result["findings"]) == 1,
             "expected exactly one planted fetch violation")
        hit = result["findings"][0]
        need(hit["location"] == "frr-src/fetch" and
             {"frr-ingest", "frr-net"} <= set(hit["paths"]), "expected the planted dependency path")
    raise SystemExit(child.returncode)


def control_codes(rows):
    """Resolve the reviewed BD-0034 refusals, never a generic fallback with the same exit."""
    codes = []
    for status, family in ((4, "GymProtocol"), (8, "Integrity")):
        matches = [row["code"] for row in rows if row.get("exit") == status
                   and "BD-0034" in row["contexts"] and row["status"] == "active"
                   and row["family"] == family]
        need(len(matches) <= 1, f"ambiguous BD-0034 refusal for exit {status}")
        codes.append(f"RC-{matches[0]:03d}" if matches else None)
    return tuple(codes)


def registered_controls():
    import tomllib
    rows = tomllib.loads((REPO / "registries/refusals.toml").read_text())["refusal"]
    return control_codes(rows)


def plan(live, foreign):
    checks = ["child_exit == 0", "violations == 0", "len(findings) == 0",
              f"len(crates) == {len(ROOTS)}", 'targets == "all"']
    for root in ROOTS:
        if "crates/" + root in members():
            checks += [f'crates.{root}.status == "Audited"', f"len(crates.{root}.packages) > 0"]
        else:
            checks += [f'crates.{root}.status == "NotRun"', f"len(crates.{root}.cause) > 0"]
    steps = [dict(step="audit.closure", kind="artifact_step", required=True,
                  object="audit.json", predicate=" && ".join(checks)),
             dict(step="sandbox.dns_fails", kind="artifact_step", required=True,
                  object="dns_probe.json",
                  predicate='child_exit == 0 && status == "Isolated" && resolved == false && len(golden) == 23 && len(roadbed) == 2')]
    common = 'reality == "no-claim" && data.verb == "src.interpret"'
    for name, scope, count in ((GOLDEN, "golden", 23), (REGION, "roadbed-s1", 1)):
        tests = [common, "data.offline == true", "data.admitted == false",
                 f'data.scope == "{scope}"', f"len(data.artifacts) == {count}",
                 f'data.snapshot_digest == "{SET_DIGESTS[name]}"']
        for i in range(count):
            tests += [f"data.artifacts[{i}].equal == true",
                      f"data.artifacts[{i}].expected == data.artifacts[{i}].digest"]
        if name == REGION:
            tests += ['data.region == "IA"', 'data.artifacts[0].detail.links == 4042']
        steps.append(dict(step=name, kind="cab_step", required=True, expected_exit=0,
                          fixture_id="snapshot", expected_digest="blake3:" + SET_DIGESTS[name],
                          predicate=" && ".join(tests)))
    for step, code, status in zip(CONTROLS, (live, foreign), (4, 8)):
        steps.append(dict(step=step, kind="cab_step", required=True, expected_exit=status,
                          expected_refusal=code, fixture_id="artifact:sandbox.dns_fails",
                          predicate=common + f" && refusal.exit == {status}"))
    steps.append(dict(step="artifact.po_src_5_receipt", kind="artifact_step", required=True,
                      object="po_src_5.json", predicate='child_exit == 0 && len(crates) == 5 && len(artifacts) == 24 && equal == true && len(controls) == 2'))
    return dict(bead="BD-0034", steps=steps)


SET_DIGESTS = {GOLDEN: "294c8813b0941452da2ca04f4673a2227f338ce9b8b08fbd0e4806d16bd585f0",
               REGION: "911087a7caf489d9fe0424d37f90bdfaafcb9bd99c072f4d094e00aa19bc6798"}


def catalog():
    census = read(IOWA)
    return dict(golden=sorted(inventory()), roadbed=sorted(
        digest(census[member]["input"]["snapshot"]) for member in ("lines", "nodes")))


def verify_artifacts(step, data, tables, census):
    regional = step == REGION
    scope = "roadbed-s1" if regional else "golden"
    ids = catalog()["roadbed" if regional else "golden"]
    need(data["scope"] == scope and data["verb"] == "src.interpret" and
         data["region"] == ("IA" if regional else None) and data["admitted"] is False and
         data["offline"] is True, "wrong Cab scope")
    need(data["snapshot_set"] == ids and data["snapshot_digest"] == SET_DIGESTS[step],
         "snapshot inventory changed")
    remaining = dict(tables)
    names = set()
    items = data["artifacts"]
    need(len(items) == (1 if regional else len(tables)), "artifact count")
    for item in items:
        need(item["name"] not in names, "duplicate artifact")
        names.add(item["name"])
        detail = item["detail"]
        if regional:
            need(item["name"] == "roadbed-s1.IA" and
                 item["snapshots"] == [census[k]["input"]["snapshot"] for k in ("lines", "nodes")],
                 "carrier snapshot pair")
            need((detail["arcs"], detail["endpoints"], detail["links"]) == (4797, 3868, 4042)
                 and detail["source_mm"] == detail["covered_mm"] == 8_321_359_325
                 and detail["coherence"] is None and detail["synthetic"] is False, "Iowa census")
            digest(detail["lines"])
            digest(detail["nodes"])
            wanted = census["carrier_root"]
        else:
            sid, = item["snapshots"]
            row = remaining.pop(sid)
            need(row["source"] == detail["source"] == detail["schema"]["source"]
                 and detail["synthetic"] is row["synthetic"]
                 and detail["quarantined_test_only"] is row["quarantine"], "source disposition")
            digest(detail["parser"])
            digest(detail["interpretation_id"])
            wanted = row["digest"]
        need(item["equal"] is True and item["expected"] == item["digest"] == digest(wanted),
             "pinned artifact digest")
    if not regional:
        need(not remaining and {"form71.current", "form71.history"} <= names, "Fieldbook tables")
    return items


def checked_rebuilds(run):
    import hashlib
    audit_report = read(run / "audit.json")
    need(audit_report["check"] == "audit-fetch-split" and audit_report["targets"] == "all"
         and audit_report["violations"] == 0 and audit_report["findings"] == []
         and audit_report["lock_sha256"] == "sha256:" + hashlib.sha256((REPO / "Cargo.lock").read_bytes()).hexdigest(),
         "dependency closure")
    crates = audit_report["crates"]
    need(set(crates) == set(ROOTS), "audited root roster")
    for k, item in crates.items():
        if "crates/" + k in members():
            need(item["status"] == "Audited" and item["cause"] is None and item["packages"],
                 "missing consumer evidence")
        else:
            need(item["status"] == "NotRun" and item["cause"] and not item["packages"],
                 "missing NotRun cause")
    check = read(run / "dns_probe.json")
    need(check == dict(status="Isolated", resolved=False, **catalog()), "isolation and input set")
    tables, census = inventory(), read(IOWA)
    artifacts = []
    for step in (GOLDEN, REGION):
        env = read(run / "steps" / step / "envelope.json")
        need(env["event"] == "frr.src.interpret/1" and env["reality"] == "no-claim"
             and not env.get("refusal") and not any(env["flags"].values()), "rebuild envelope")
        artifacts.extend(verify_artifacts(step, env["data"], tables, census))
    return dict(obligation="PO-SRC-5", crates=crates,
          lock_sha256=audit_report["lock_sha256"], sandbox=check, snapshot_digests=SET_DIGESTS,
          artifacts=artifacts, equal=all(a["equal"] for a in artifacts))


def receipt(run):
    codes = registered_controls()
    need(all(codes), "unregistered BD-0034 refusal")
    result = checked_rebuilds(run)
    for step, wanted, status in zip(CONTROLS, codes, (4, 8)):
        env = read(run / "steps" / step / "envelope.json")
        need(env["data"]["verb"] == "src.interpret" and "artifacts" not in env["data"]
             and env["refusal"]["code"] == wanted and env["refusal"]["exit"] == status,
             "wrong rebuild refusal")
    return dict(result, controls=dict(zip(CONTROLS, codes)))


def main(args):
    mode, *rest = args
    if mode in ("stage", "stage-r1"):
        stage(Path(rest[0]), r1=mode == "stage-r1")
    elif mode == "inside":
        inside(*rest)
    elif mode == "probe":
        print(wire(probe()).decode())
    elif mode == "audit":
        audit(rest[0], os.environ.get("E2E_PLANT") == "fetch_dep")
    elif mode == "plan":
        print(wire(plan(*registered_controls())).decode())
    elif mode == "controls":
        codes = registered_controls()
        need(all(codes) or not any(codes), "partial BD-0034 refusal registration")
        if not all(codes):
            print("BD-0034 refusal codes not registered. Both controls and receipt remain unexecuted.",
                  file=sys.stderr)
            raise SystemExit(2)
    elif mode == "setup":
        result = probe()
        if result.get("status") == "Isolated":
            stage(Path(os.environ["FRR_REBUILD_ROOT"]))
        write(Path("dns_probe.json"), dict(**result, **catalog()))
    elif mode == "--robot":
        sandbox = command()
        os.execvpe(sandbox[0], [*sandbox, *args], os.environ)
    elif mode == "receipt":
        write(Path("po_src_5.json"), receipt(Path.cwd()))
    else:
        raise SystemExit(4)


if __name__ == "__main__":
    main(sys.argv[1:])
