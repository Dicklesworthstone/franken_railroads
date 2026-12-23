"""Native process boundaries for BDX-0068. Foreground owns its own process and book."""
import os
import selectors
import signal
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from bundle_bench_design import FOREGROUND, GRID, SHADOW, TIMEOUT_NS, verb
from freight_checks import check, sha

ROOT = Path("bench-evidence")
ENV = dict(os.environ, OMP_NUM_THREADS="1", RAYON_NUM_THREADS="1")


def preserve(kind, data):
    # A complete run repeats several gigabytes of identical stdout. Keep
    # each distinct stream once and verify contents on any name collision.
    fingerprint = sha(data)
    path = ROOT / kind / fingerprint
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    try:
        with path.open("xb") as file:
            file.write(data)
    except FileExistsError:
        check(kind+".identical", True, not path.is_symlink() and path.read_bytes() == data)
    return fingerprint


def read(kind, digest):
    if len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
        raise ValueError("invalid stream fingerprint")
    path = ROOT / kind / digest
    check(kind+".file", True, path.is_file() and not path.is_symlink())
    data = path.read_bytes()
    check(kind+".digest", digest, sha(data))
    return data


def launch(binary, name, digest, *, journal=None):
    command = [str(binary), name, "--scenario", str(ROOT / "input" / digest)]
    proc = None
    try:
        with (journal if journal is not None else (ROOT / "children.tsv").open("a")) as log:
            started = time.monotonic_ns()
            proc = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                    stderr=subprocess.PIPE, env=ENV)
            log.write(f"{proc.pid}\t{os.getpid()}\t{started}\t{name}\t{digest}\n")
    except BaseException:
        # If launch succeeded but the PID journal could not be flushed,
        # drain this bounded native command and reap it before propagating.
        if proc is not None:
            proc.communicate()
        raise
    return proc, dict(command=command, pid=proc.pid, start_ns=started, verb=name, input_sha256=digest)


def interrupt(proc, record):
    # Only the recorded, unreaped direct child can be interrupted. Keep the
    # process identity check outside the successful measurement path.
    info = subprocess.run(["ps", "-o", "pid=,ppid=,pgid=,command=", "-p", str(record["pid"])],
                          capture_output=True, text=True, timeout=5, check=False)
    identity = info.stdout.strip().split(None, 3)
    if info.returncode == 0 and len(identity) == 4:
        check("interrupt.ownership", [proc.pid, os.getpid()], list(map(int, identity[:2])))
        record["interrupted_pid"] = proc.pid
        # The Popen signal helpers poll and can reap a process that exits
        # concurrently. Leave wait4 as the only owner of exit accounting.
        os.kill(proc.pid, signal.SIGKILL)


def collect(job, cancel=False):
    proc, record = job
    # On exceptional exits Popen closes both pipe ends and waits. Normal
    # completion uses the per-process wait4 result below.
    with proc:
        return drain(proc, record, cancel)


def drain(proc, record, cancel):
    output, errors = bytearray(), bytearray()
    deadline = record["start_ns"] + TIMEOUT_NS
    expired = False
    usage = None
    # Drain both pipes without mixing them. wait4 supplies this PID's
    # high-water mark even when the second native child overlaps it.
    with selectors.DefaultSelector() as selector:
        selector.register(proc.stdout, selectors.EVENT_READ, output)
        selector.register(proc.stderr, selectors.EVENT_READ, errors)
        if cancel:
            interrupt(proc, record)
        while proc.returncode is None or selector.get_map():
            left = deadline - time.monotonic_ns()
            if left <= 0 and not expired:
                expired = True
                if proc.returncode is None:
                    interrupt(proc, record)
            if selector.get_map():
                for key, _ in selector.select(max(0.001, left / 1e9)):
                    block = os.read(key.fd, 262144)
                    if block:
                        key.data.extend(block)
                    else:
                        selector.unregister(key.fileobj)
                        key.fileobj.close()
            if proc.returncode is None:
                pid, status, stats = os.wait4(proc.pid, os.WNOHANG)
                if pid:
                    usage = stats
                    proc.returncode = os.waitstatus_to_exitcode(status)
    end = time.monotonic_ns()
    elapsed = end-record["start_ns"]
    state = "ok" if proc.returncode == 0 else "failed"
    if cancel and proc.returncode < 0 and "interrupted_pid" in record:
        state = "cancelled"
    elif expired or elapsed >= TIMEOUT_NS:
        state = "timeout"
    record.update(end_ns=end, elapsed_ns=elapsed, state=state, raw_exit=proc.returncode,
                  rss_bytes=usage.ru_maxrss*(1 if sys.platform == "darwin" else 1024),
                  user_ns=round(usage.ru_utime*1e9), system_ns=round(usage.ru_stime*1e9))
    return record, bytes(output), bytes(errors)


def save(capture):
    record, out, err = capture
    record.update(stdout=preserve("stdout", out), stderr=preserve("stderr", err))
    return record


class Slot:
    """One active native advisory job, zero queued. Only the caller collects it."""
    def __init__(self, pool, binary):
        self.pool, self.binary, self.pending = pool, binary, None

    def submit(self, name, digest, cancel=False):
        if self.pending is not None:
            return "queue_full"
        job = launch(self.binary, name, digest)
        try:
            self.pending = self.pool.submit(collect, job, cancel)
        except BaseException:
            collect(job)
            raise
        return "started"

    def finish(self):
        result = self.pending.result()
        self.pending = None
        return result


def paired(pool, binary, spec, mode, fault=None):
    raw = spec["inputs"]
    command = GRID if mode == "cold" else SHADOW
    slot = Slot(pool, binary)
    check("admission", "started", slot.submit(command, raw[command], cancel=fault == "cancel"))
    if fault == "saturated":
        check("saturation", "queue_full", slot.submit(command, raw[command]))
    # Admission, solving, cancellation and completion of a shadow cannot
    # supply or replace any foreground response. No join before the request.
    front = collect(launch(binary, FOREGROUND, raw[FOREGROUND]))
    advice = slot.finish()
    return front, advice


def measure(pool, binary, spec):
    captures = {}
    for condition in spec["order"]:
        if condition == "solo":
            captures[condition] = collect(launch(binary, FOREGROUND, spec["inputs"][FOREGROUND]))
        else:
            captures[condition], captures[condition+"_advice"] = paired(pool, binary, spec, condition)
    for lane in spec["complete"]:
        name = verb(lane)
        captures[lane] = collect(launch(binary, name, spec["inputs"][name]))
    # Do all hashing, evidence IO and correctness checks outside timers.
    return dict(spec=spec, runs={k: save(v) for k, v in captures.items()})


def pressure(binary, spec, fault):
    with ThreadPoolExecutor(max_workers=1) as pool:
        foreground, shadow = paired(pool, binary, spec, "cold", fault)
    return dict(foreground=save(foreground), shadow=save(shadow))
