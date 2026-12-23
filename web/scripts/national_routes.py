"""Finds each large railroad's route between every pair of its named terminals, for the national twin.

    python3 -I web/scripts/national_routes.py web/data/national

Reads lines.bin.gz, facts.bin.gz and terminals.json from national_data.py and writes routes.json. A railroad's routes keep to links
the federal file lists it on, as owner or tenant, on the main network, sidings and yards (NET M, S and Y), and
minimize the file's own miles. The route is the file's connectivity, not a railroad's operating plan: it says nothing
of how the railroad actually routes its trains.
"""
import gzip
import heapq
import json
import struct
import sys
from pathlib import Path


def read(path):
    """Reads a file national_data.py packed: gzip, then a JSON header, then arrays stored a byte plane at a time and
    perhaps as differences."""
    raw = gzip.decompress(Path(path).read_bytes())
    assert raw[:8] == b"FRRNET2\0"
    n = struct.unpack_from("<I", raw, 8)[0]
    head = json.loads(raw[12:12 + n])
    base = 12 + n
    arrays = {}
    for name, (at, count, fmt, delta) in head["arrays"].items():
        width = struct.calcsize(fmt)
        planes = raw[base + at: base + at + count * width]
        data = bytearray(count * width)
        for k in range(width):
            data[k::width] = planes[k * count:(k + 1) * count]
        values = list(struct.unpack(f"<{count}{fmt}", data))
        for i in range(delta, count if delta else 0):
            values[i] += values[i - delta]
        arrays[name] = values
    return head, arrays


def main(folder):
    folder = Path(folder)
    head, a = read(folder / "lines.bin.gz")
    a.update(read(folder / "facts.bin.gz")[1])
    a["miles"] = [m / 1000 for m in a["miles"]]
    terminals = json.loads((folder / "terminals.json").read_text())
    roads, nets = head["roads"], head["nets"]
    keep = {nets.index(c) for c in "MSY"}
    nx, ny = a["nodes"][0::2], a["nodes"][1::2]
    routes = []
    for road, named in terminals.items():
        bit = 1 << roads.index(road)
        adj = {}
        for i in range(head["links"]):
            if a["net"][i] in keep and a["rights"][i] & bit:
                u, v, w = a["a"][i], a["b"][i], a["miles"][i]
                adj.setdefault(u, []).append((v, w, i, False))
                adj.setdefault(v, []).append((u, w, i, True))
        if not adj:
            continue
        nodes = list(adj)
        # The graph node nearest each terminal's middle, among the largest connected piece of the railroad's track.
        seen, best = set(), []
        for s in nodes:
            if s in seen:
                continue
            piece, stack = [], [s]
            seen.add(s)
            while stack:
                u = stack.pop()
                piece.append(u)
                for v, *_ in adj[u]:
                    if v not in seen:
                        seen.add(v)
                        stack.append(v)
            if len(piece) > len(best):
                best = piece
        main_piece = set(best)
        places = {}
        for name, t in named.items():
            if not t:
                continue
            places[name] = min(main_piece, key=lambda u: (nx[u] - t["x"]) ** 2 + (ny[u] - t["y"]) ** 2)
        names = list(places)
        for src in names:
            dist, via = {places[src]: 0.0}, {}
            heap = [(0.0, places[src])]
            while heap:
                d, u = heapq.heappop(heap)
                if d > dist[u]:
                    continue
                for v, w, link, back in adj[u]:
                    nd = d + w
                    if nd < dist.get(v, float("inf")):
                        dist[v] = nd
                        via[v] = (u, link, back)
                        heapq.heappush(heap, (nd, v))
            for dst in names:
                if dst == src or places[dst] not in dist:
                    continue
                legs, u = [], places[dst]
                while u != places[src]:
                    p, link, back = via[u]
                    legs.append(-(link + 1) if back else link + 1)
                    u = p
                legs.reverse()
                routes.append({"road": road, "from": src, "to": dst, "miles": round(dist[places[dst]], 3), "legs": legs})
        print(f"{road}: {len(adj)} nodes, {len(names)} terminals placed, {sum(r['road'] == road for r in routes)} routes", file=sys.stderr)
    (folder / "routes.json").write_text(json.dumps({"note": "legs are link index + 1, negative when the train runs from b to a", "routes": routes}, separators=(",", ":")))


if __name__ == "__main__":
    main(sys.argv[1])
