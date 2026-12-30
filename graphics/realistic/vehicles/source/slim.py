"""Fewer triangles without moving a vertex: each step slides one vertex onto a neighbour.

Edges between materials, open edges and panel lips stay where they are, and the original
normals are kept, so highlights run the way they did on the dense surface.
"""
import heapq
import math


def slim(mesh, target, bend=.16):
    """Reduce mesh.t to about `target` triangles, cheapest change first."""
    ids, vs, ns, of = {}, [], [], {}
    tris = []
    for a, b, c, m in mesh.t:
        q = []
        for i in (a, b, c):
            if i not in of:
                p, n = mesh.v[i], mesh.n[i]
                k = (round(p[0], 5), round(p[1], 5), round(p[2], 5), round(n[0], 1), round(n[1], 1), round(n[2], 1), mesh.uv.get(i))
                if k not in ids:
                    ids[k] = len(vs)
                    vs.append(p)
                    ns.append(n)
                    of[i] = ids[k]
                else:
                    of[i] = ids[k]
            q.append(of[i])
        if q[0] != q[1] and q[1] != q[2] and q[0] != q[2]:
            tris.append([q[0], q[1], q[2], m])
    uv = {of[i]: mesh.uv[i] for i in of if i in mesh.uv}
    around = [set() for _ in vs]
    for t, (a, b, c, m) in enumerate(tris):
        around[a].add(t)
        around[b].add(t)
        around[c].add(t)
    alive, stamp = len(tris), [0] * len(vs)
    normal = {}

    def face(t):
        n = normal.get(t)
        if n is None:
            a, b, c, _ = tris[t]
            p, q, r = vs[a], vs[b], vs[c]
            x, y, z = q[0] - p[0], q[1] - p[1], q[2] - p[2]
            u, v, w = r[0] - p[0], r[1] - p[1], r[2] - p[2]
            n = (y * w - z * v, z * u - x * w, x * v - y * u)
            k = math.sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) or 1e-12
            n = normal[t] = (n[0] / k, n[1] / k, n[2] / k)
        return n

    def best(v):
        """Cheapest neighbour to slide v onto, as (cost, neighbour)."""
        ts = around[v]
        if not ts or v in uv:
            return None
        edges = {}
        for t in ts:
            a, b, c, m = tris[t]
            nxt, prv = (b, c) if a == v else (c, a) if b == v else (a, b)
            edges.setdefault(nxt, []).append(m)
            edges.setdefault(prv, []).append(m)
        hard = [u for u, ms in edges.items() if len(ms) != 2 or ms[0] != ms[1]]
        if hard and len(hard) != 2:
            return None
        p, nv, found = vs[v], ns[v], None
        for u in hard or edges:
            q, nu = vs[u], ns[u]
            d = (q[0] - p[0], q[1] - p[1], q[2] - p[2])
            ln = math.sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2])
            off = max(abs(d[0] * n[0] + d[1] * n[1] + d[2] * n[2]) for n in map(face, ts))
            turn = 1 - (nv[0] * nu[0] + nv[1] * nu[1] + nv[2] * nu[2])
            cost = off + bend * ln * math.sqrt(max(turn, 0)) + ln * .004
            if turn > .06 and not hard:           # a panel point may not take the shading of an edge
                cost += ln * min(turn * 4, 2)
            if turn > .35:                            # nor may a panel's edge take that of the lip folded behind it
                cost += .05
            if hard:
                w = vs[hard[0] if u == hard[1] else hard[1]]
                e = (q[0] - w[0], q[1] - w[1], q[2] - w[2])
                g = (p[0] - w[0], p[1] - w[1], p[2] - w[2])
                c = (e[1] * g[2] - e[2] * g[1], e[2] * g[0] - e[0] * g[2], e[0] * g[1] - e[1] * g[0])
                cost += 2.5 * math.sqrt(c[0] ** 2 + c[1] ** 2 + c[2] ** 2) / (math.sqrt(e[0] ** 2 + e[1] ** 2 + e[2] ** 2) or 1e-9)
            if found and cost >= found[0]:
                continue
            ok = True
            for t in ts:
                a, b, c, _ = tris[t]
                if u in (a, b, c):
                    continue
                A, B, C = (q if i == v else vs[i] for i in (a, b, c))
                x, y, z = B[0] - A[0], B[1] - A[1], B[2] - A[2]
                f, g, h = C[0] - A[0], C[1] - A[1], C[2] - A[2]
                n = (y * h - z * g, z * f - x * h, x * g - y * f)
                area = math.sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2])
                o = face(t)
                long = max(x * x + y * y + z * z, f * f + g * g + h * h)
                if n[0] * o[0] + n[1] * o[1] + n[2] * o[2] < .8 * area or area < .012 * long:
                    ok = False
                    break
            if ok:
                found = (cost, u)
        return found
    heap, before = [], 9e9
    while alive > target:
        if not heap or alive < before * .88:      # weigh every vertex again now and then, until nothing more can go
            if not heap and before - alive < 50:
                break
            before = alive
            heap = [(b[0], v, b[1], stamp[v]) for v in range(len(vs)) for b in (best(v),) if b]
            heapq.heapify(heap)
            if not heap:
                break
        cost, v, u, s = heapq.heappop(heap)
        if s != stamp[v]:                         # its surroundings changed since: look again
            if around[v]:
                b = best(v)
                if b:
                    heapq.heappush(heap, (b[0], v, b[1], stamp[v]))
            continue
        # The neighbours of both ends must match, or the sheet would pinch
        nv = {i for t in around[v] for i in tris[t][:3]}
        nu = {i for t in around[u] for i in tris[t][:3]}
        gone = [t for t in around[v] if u in tris[t][:3]]
        if len(nv & nu) - 2 != len(gone):
            continue
        for t in gone:
            for i in tris[t][:3]:
                if i != v:
                    around[i].discard(t)
        for t in around[v]:
            if t not in gone:
                q = tris[t]
                q[q.index(v)] = u
                around[u].add(t)
                normal.pop(t, None)
        alive -= len(gone)
        around[v] = set()
        stamp[v] += 1
        for i in {i for t in around[u] for i in tris[t][:3]}:
            stamp[i] += 1
    keep = {t for a in around for t in a}
    mesh.v, mesh.n, mesh.uv = vs, ns, uv
    mesh.t = [tuple(tris[t]) for t in sorted(keep)]
    return mesh
