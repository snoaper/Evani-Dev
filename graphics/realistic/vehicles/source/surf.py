"""Vehicle surfaces in plain Python: lofted shells that are cut into panels with real gaps.

X points forward, Y to the vehicle's left and Z up, in metres. Shells are built for the
left half (y >= 0) and mirrored. A cut follows a signed distance, so seals, lips and gaps
all come from the same curve at different distances.
"""
import bisect
import math


def clamp(v, a=0., b=1.):
    return a if v < a else b if v > b else v


def smooth(a, b, v):
    t = clamp((v - a) / (b - a))
    return t * t * (3 - 2 * t)


def add(a, b, k=1.):
    return (a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k)


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(a):
    n = math.sqrt(a[0] ** 2 + a[1] ** 2 + a[2] ** 2) or 1.
    return (a[0] / n, a[1] / n, a[2] / n)


def spline(points):
    """Monotone cubic through (x, y) points: smooth, and never overshoots them."""
    pts = sorted(points)
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    n = len(xs)
    if n == 1:
        return lambda v: ys[0]
    d = [(ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i]) for i in range(n - 1)]
    m = [d[0]] + [0. if d[i - 1] * d[i] <= 0 else 2 * d[i - 1] * d[i] / (d[i - 1] + d[i])
                  for i in range(1, n - 1)] + [d[-1]]

    def f(v):
        v = clamp(v, xs[0], xs[-1])
        i = min(max(bisect.bisect_right(xs, v) - 1, 0), n - 2)
        h = xs[i + 1] - xs[i]
        t = (v - xs[i]) / h
        return ((2 * t ** 3 - 3 * t * t + 1) * ys[i] + (t ** 3 - 2 * t * t + t) * h * m[i]
                + (3 * t * t - 2 * t ** 3) * ys[i + 1] + (t ** 3 - t * t) * h * m[i + 1])
    return f


class Mesh:
    def __init__(self):
        self.v, self.n, self.t = [], [], []          # t holds (a, b, c, material)
        self.uv = {}                                 # own texture coordinates, by vertex

    def grid(self, rows, mat, flip=False, normals=None):
        """Rows of equal length become a sheet. Normals come from the sheet itself."""
        base, w = len(self.v), len(rows[0])
        for r in rows:
            self.v += r
            self.n += [(0., 0., 0.)] * w
        first = len(self.t)
        for i in range(len(rows) - 1):
            for j in range(w - 1):
                a, b = base + i * w + j, base + (i + 1) * w + j
                for tri in ((a, a + 1, b + 1), (a, b + 1, b)):
                    if len({self.v[k] for k in tri}) == 3:
                        self.t.append((tri[::-1] if flip else tri) + (mat,))
        self.shade(first, base)

    def shade(self, first=0, base=0):
        """Average normals over triangles from `first`; vertices at one place share them."""
        acc = {}
        for a, b, c, _ in self.t[first:]:
            p, q, r = self.v[a], self.v[b], self.v[c]
            n = cross(add(q, p, -1), add(r, p, -1))
            for k in (p, q, r):
                k = (round(k[0], 5), round(k[1], 5), round(k[2], 5))
                s = acc.get(k, (0., 0., 0.))
                acc[k] = (s[0] + n[0], s[1] + n[1], s[2] + n[2])
        for i in range(base, len(self.v)):
            p = self.v[i]
            n = acc.get((round(p[0], 5), round(p[1], 5), round(p[2], 5)), (0., 0., 1.))
            if abs(p[1]) < 1e-5 and abs(n[1]) > 0 and self.half:
                n = (n[0], 0., n[2])
            self.n[i] = unit(n)

    half = False

    def cut(self, dist, iso=0., inside=None, where=None, mats=('paint',)):
        """Split along dist == iso. Triangles inside become `inside`; 'drop' removes them."""
        val, mid, out = {}, {}, []

        def f(i):
            if i not in val:
                d = dist(self.v[i]) - iso
                val[i] = d if abs(d) > 2e-5 else 2e-5
            return val[i]

        def edge(a, b):
            k = (a, b) if a < b else (b, a)
            if k not in mid:
                t = f(k[0]) / (f(k[0]) - f(k[1]))
                p, q = self.v[k[0]], self.v[k[1]]
                n, m = self.n[k[0]], self.n[k[1]]
                self.v.append(tuple(p[j] + (q[j] - p[j]) * t for j in range(3)))
                self.n.append(unit(tuple(n[j] + (m[j] - n[j]) * t for j in range(3))))
                mid[k] = len(self.v) - 1
            return mid[k]
        for tri in self.t:
            a, b, c, m = tri
            if m not in mats or (where and not where(unit(tuple(
                    self.n[a][j] + self.n[b][j] + self.n[c][j] for j in range(3))), self.v[a])):
                out.append(tri)
                continue
            s = [f(i) < 0 for i in (a, b, c)]
            into = m if inside is None else inside
            if all(s):
                out.append((a, b, c, into))
            elif not any(s):
                out.append(tri)
            else:
                ids = (a, b, c)
                k = next(i for i in range(3) if s[i] != s[(i + 1) % 3] and s[i] != s[(i + 2) % 3])
                p, q, r = ids[k], ids[(k + 1) % 3], ids[(k + 2) % 3]
                e, g = edge(p, q), edge(p, r)
                one, two = (into, m) if s[k] else (m, into)
                out += [(p, e, g, one), (e, q, r, two), (e, r, g, two)]
        self.t = [t for t in out if t[3] != 'drop']

    def near(self, dist, size, reach=None, where=None, mats=('paint',)):
        """Split long edges close to a curve, so thin or tight shapes cut cleanly."""
        for _ in range(6):
            val, mark = {}, {}
            for a, b, c, m in self.t:
                if m not in mats or (where and not where(self.n[a], self.v[a])):
                    continue
                for e in ((a, b), (b, c), (c, a)):
                    k = (min(e), max(e))
                    if k in mark:
                        continue
                    ln = math.dist(self.v[k[0]], self.v[k[1]])
                    mark[k] = None
                    if ln > size:
                        for i in k:
                            if i not in val:
                                val[i] = abs(dist(self.v[i]))
                        if min(val[k[0]], val[k[1]]) < (reach or ln * .75):
                            self.v.append(tuple((p + q) / 2 for p, q in zip(self.v[k[0]], self.v[k[1]])))
                            self.n.append(unit(add(self.n[k[0]], self.n[k[1]])))
                            mark[k] = len(self.v) - 1
            if not any(x is not None for x in mark.values()):
                return
            out = []
            for a, b, c, m in self.t:
                x, y, z = (mark.get((min(e), max(e))) for e in ((a, b), (b, c), (c, a)))
                k = sum(q is not None for q in (x, y, z))
                if not k:
                    out.append((a, b, c, m))
                    continue
                if k == 3:
                    out += [(a, x, z, m), (x, b, y, m), (z, y, c, m), (x, y, z, m)]
                    continue
                while x is None or (k == 2 and y is None):
                    a, b, c, x, y, z = b, c, a, y, z, x
                if k == 1:
                    out += [(a, x, c, m), (x, b, c, m)]
                else:
                    out += [(x, b, y, m), (a, x, y, m), (a, y, c, m)]
            self.t = out

    def lip(self, mats, depth=.012, r=.0015, to=None, keep=None, steps=2):
        """Fold the open edges of these materials inwards, as pressed sheet metal does."""
        for mat in mats:
            seen = {}
            for a, b, c, m in self.t:
                if m == mat:
                    for e in ((a, b), (b, c), (c, a)):
                        seen[e] = seen.get(e, 0) + 1
            place, edges = {}, []
            for a, b in seen:
                pa, pb = (tuple(round(x, 5) for x in self.v[i]) for i in (a, b))
                place.setdefault((pa, pb), []).append((a, b))
            for (pa, pb), es in place.items():
                if (pb, pa) not in place and pa != pb and not (abs(pa[1]) < 1e-4 and abs(pb[1]) < 1e-4):
                    if keep is None or keep(pa):
                        edges.append(es[0] + (pa, pb))
            side = {}
            for a, b, pa, pb in edges:
                d = unit(cross(add(self.v[b], self.v[a], -1), self.n[a]))
                for k in (pa, pb):
                    side[k] = add(side.get(k, (0., 0., 0.)), d)
            rings = {}

            def ring(i, key):
                if key not in rings:
                    p, n, s = self.v[i], self.n[i], unit(side[key])
                    if abs(p[1]) < 1e-4:
                        s = unit((s[0], 0., s[2]))
                    ids = []
                    for k in range(steps + 2):
                        q = min(k, steps) / steps * math.pi / 2
                        pos = add(add(p, s, r * math.sin(q)), n, -r * (1 - math.cos(q)) - (depth if k > steps else 0))
                        ids.append(len(self.v))
                        self.v.append(pos)
                        self.n.append(unit(add(tuple(x * math.cos(q) for x in n), s, math.sin(q))))
                    rings[key] = ids
                return rings[key]
            for a, b, pa, pb in edges:
                p, q = ring(a, pa), ring(b, pb)
                for k in range(len(p) - 1):
                    self.t += [(p[k], p[k + 1], q[k + 1], to or mat), (p[k], q[k + 1], q[k], to or mat)]

    def push(self, mat, d):
        """Move one material along its normals, for glass that sits below its frame."""
        new = {}
        for k, (a, b, c, m) in enumerate(self.t):
            if m == mat:
                for i in (a, b, c):
                    if i not in new:
                        new[i] = len(self.v)
                        self.v.append(add(self.v[i], self.n[i], d))
                        self.n.append(self.n[i])
                self.t[k] = (new[a], new[b], new[c], m)

    def join(self, o, at=(0, 0, 0), turn=0., scale=1., mirror=False):
        """Add another mesh, turned about Z by `turn` radians or mirrored in y."""
        c, s, base, y = math.cos(turn), math.sin(turn), len(self.v), -1 if mirror else 1

        def rot(p):
            q = (p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2])
            return (q[0], q[1] * y, q[2])
        self.v += [add(rot(tuple(x * scale for x in p)), at) for p in o.v]
        self.n += [rot(n) for n in o.n]
        self.uv.update({i + base: c for i, c in o.uv.items()})
        self.t += [((a, c2, b) if mirror else (a, b, c2)) + (m[:-1] + 'r' if mirror and m.endswith('_l') else m,) for a, b, c2, m in
                   ((a + base, b + base, c + base, m) for a, b, c, m in o.t)]
        return self

    def part(self, name, inside=lambda p: True):
        """Give triangles whose middle passes `inside` to a separate moving part."""
        for k, (a, b, c, m) in enumerate(self.t):
            p = tuple((self.v[a][j] + self.v[b][j] + self.v[c][j]) / 3 for j in range(3))
            if '@' not in m and inside(p):
                self.t[k] = (a, b, c, f'{m}@{name}')
        return self

    def refine(self, times=1):
        """Split every triangle in four, for finer cuts on a small region."""
        for _ in range(times):
            mid, out = {}, []

            def half(a, b):
                k = (min(a, b), max(a, b))
                if k not in mid:
                    self.v.append(tuple((p + q) / 2 for p, q in zip(self.v[a], self.v[b])))
                    self.n.append(unit(add(self.n[a], self.n[b])))
                    mid[k] = len(self.v) - 1
                return mid[k]
            for a, b, c, m in self.t:
                x, y, z = half(a, b), half(b, c), half(c, a)
                out += [(a, x, z, m), (x, b, y, m), (z, y, c, m), (x, y, z, m)]
            self.t = out
        return self

    def both(self):
        o = Mesh()
        o.v, o.n, o.t = list(self.v), list(self.n), list(self.t)
        return self.join(o, mirror=True)


# ---- distances ---------------------------------------------------------------

def rounded(points, radius=.03, steps=6):
    """Closed outline with rounded corners. A point may carry its own radius as a third value."""
    out, n = [], len(points)
    for i, p in enumerate(points):
        a, b, r = points[i - 1], points[(i + 1) % n], p[2] if len(p) > 2 else radius
        u, w = (a[0] - p[0], a[1] - p[1]), (b[0] - p[0], b[1] - p[1])
        lu, lw = math.hypot(*u), math.hypot(*w)
        k = min(r, lu * .49, lw * .49)
        s = (p[0] + u[0] / lu * k, p[1] + u[1] / lu * k)
        e = (p[0] + w[0] / lw * k, p[1] + w[1] / lw * k)
        for j in range(steps + 1):
            t = j / steps
            out.append(tuple((1 - t) ** 2 * s[q] + 2 * t * (1 - t) * p[q] + t * t * e[q] for q in (0, 1)))
    return out


def outline(points, axes=(0, 2), radius=.03, mirror=False):
    """Signed distance to a closed outline seen along one axis; negative inside."""
    poly = rounded(points, radius)
    segs = list(zip(poly, poly[1:] + poly[:1]))
    lo = [min(p[k] for p in poly) - .06 for k in (0, 1)]
    hi = [max(p[k] for p in poly) + .06 for k in (0, 1)]
    i, j = axes

    size, cells = .04, {}
    reach = size * .7072

    def to(x, y, seg):
        (ax, ay), (bx, by) = seg
        dx, dy = bx - ax, by - ay
        t = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy or 1)
        t = 0. if t < 0 else 1. if t > 1 else t
        return (x - ax - dx * t) ** 2 + (y - ay - dy * t) ** 2

    def within(x, y):
        inside = False
        for (ax, ay), (bx, by) in segs:
            if (ay > y) != (by > y) and x < ax + (y - ay) / (by - ay) * (bx - ax):
                inside = not inside
        return inside

    def cell(c):
        # Only the segments that can be nearest somewhere in this square, and its side if it is clear of the curve
        x, y = (c[0] + .5) * size, (c[1] + .5) * size
        d = [math.sqrt(to(x, y, s)) for s in segs]
        least = min(d)
        cells[c] = [s for s, q in zip(segs, d) if q <= least + 2 * reach + 1e-9], (within(x, y) if least > reach else None)
        return cells[c]

    def f(v):
        x, y = v[i], v[j]
        if x < lo[0] or y < lo[1] or x > hi[0] or y > hi[1]:
            return .06
        c = (int(x // size), int(y // size))
        some, inside = cells.get(c) or cell(c)
        d = math.sqrt(min([to(x, y, s) for s in some]))
        if inside is None:
            inside = within(x, y)
        return -d if inside else d
    return f


def circle(x, z, r, axes=(0, 2)):
    return lambda v: math.hypot(v[axes[0]] - x, v[axes[1]] - z) - r


def facing(axis, sign=1, least=.25):
    return lambda n, p: n[axis] * sign > least


# ---- shells ------------------------------------------------------------------

def shell(front, rear, width, top, base, plan=None, corner=(.5, .4), power=(2.6, 3.), fillet=.05,
          crown=.03, flare=(), rows=44, cols=(34, 90, 28), cap=26, bend=5, mat='paint', shape=None, ridge=None):
    """Half of a closed body. Functions of height fraction t: front, rear (x) and width (half, y).
    Functions of x: top, base (z) and plan (a width factor). `flare` holds (x, z, radius, out)."""
    m = Mesh()
    m.half = True
    plan = plan or (lambda x: 1.)

    def rim(t):
        xf, xr, w, pts = front(t), rear(t), width(t), []
        fit = min(1., .62 * (xf - xr) / (corner[0] + corner[1]))      # keep some straight side on short roofs
        c0, c1 = corner[0] * fit, corner[1] * fit
        a, b = xf - c0, xr + c1
        for i in range(cols[0]):
            q = i / cols[0] * math.pi / 2
            pts.append((a + c0 * math.cos(q) ** (2 / power[0]), w * math.sin(q) ** (2 / power[0])))
        for i in range(cols[1]):
            pts.append((a + (b - a) * i / cols[1], w))
        for i in range(cols[2] + 1):
            q = i / cols[2] * math.pi / 2
            pts.append((b - c1 * math.sin(q) ** (2 / power[1]),
                        w * max(math.cos(q), 0.) ** (2 / power[1]) if i < cols[2] else 0.))
        return [(x, y * plan(x)) for x, y in pts]
    full = width(1.)

    def deck(x, y):
        return top(x) - crown * (y / full) ** 2 + (ridge(x, y) if ridge else 0)
    sheet = []
    for i in range(rows + 1):
        t = i / rows
        row = []
        for x, y in rim(t):
            lo = base(x)
            z = lo + t * (deck(x, y) - fillet - lo)
            for fx, fz, fr, out in flare:
                d = math.hypot(x - fx, z - fz)
                y += out * (1 - smooth(fr, fr * 1.42, d)) * smooth(.3, .8, y / full)
            if shape:
                x, y, z = shape(x, y, z)
            row.append((x, y, z))
        sheet.append(row)
    edge = rim(1.)
    n = len(edge)
    inward = []
    for i, p in enumerate(edge):
        a, b = edge[max(i - 1, 0)], edge[min(i + 1, n - 1)]
        d = (b[0] - a[0], b[1] - a[1])
        k = math.hypot(*d) or 1.
        inward.append((-d[1] / k, d[0] / k) if 0 < i < n - 1 else ((-1., 0.) if i == 0 else (1., 0.)))
    # The shoulder leaves the side along its own slope, so a raked pillar flows into the roof.
    ring, curves = [], []
    for p, q, d in zip(sheet[-1], sheet[-2], inward):
        up = unit(add(p, q, -1))
        k = min(fillet / max(up[2], .35), fillet * 2)
        mid = (p[0] + up[0] * k, max(p[1] + up[1] * k, 0.))
        end = (mid[0] + d[0] * fillet, max(mid[1] + d[1] * fillet, 0.))
        if curves:                                # neighbours may not cross on tight corners
            mid, end = (min(mid[0], curves[-1][1][0]), mid[1]), (min(end[0], ring[-1][0]), end[1])
        curves.append((p, mid + (deck(*mid),), end + (deck(*end),)))
        ring.append(end)
    for i in range(1, bend + 1):
        u = i / bend
        sheet.append([tuple((1 - u) ** 2 * p[k] + 2 * u * (1 - u) * q[k] + u * u * e[k] for k in range(3))
                      for p, q, e in curves])
    m.grid(sheet, mat)
    lo, hi = min(p[0] for p in ring), max(p[0] for p in ring)
    tip = min(.15, (hi - lo) * .35)
    # The deck shares its outer row with the fillet, so the join shades as one surface.
    deckrows = []
    for i in range(cap + 1):
        k = 1 - i / cap
        deckrows.append([(p[0] + (clamp(p[0], lo + tip, hi - tip) - p[0]) * (1 - k),
                          p[1] * k) for p in ring])
    m.grid([[(x, y, deck(x, y)) for x, y in r] for r in deckrows], mat)
    m.shade()
    return m


def lathe(profile, mat, seg=96, axis='y', ripple=None):
    """Turn (radius, height) points about an axis. Heights run along +axis.
    An outer surface runs from low to high, an inner one from high to low."""
    m, rows = Mesh(), []
    for r, h in profile:
        row = []
        for i in range(seg + 1):
            q = 2 * math.pi * (i % seg) / seg
            rr = r + (ripple(q, r, h) if ripple else 0)
            a, b = rr * math.cos(q), rr * math.sin(q)
            row.append((a, h, b) if axis == 'y' else (a, b, h) if axis == 'z' else (h, a, b))
        rows.append(row)
    m.grid(rows, mat, flip=axis == 'y')
    return m


def tube(path, r, mat, seg=14, closed=False, caps=True):
    """Round bar along points; `r` is a number or one radius per point."""
    n, m = len(path), Mesh()
    up, rows = None, []
    for i, p in enumerate(path):
        a = path[(i - 1) % n if closed else max(i - 1, 0)]
        b = path[(i + 1) % n if closed else min(i + 1, n - 1)]
        d = unit(add(b, a, -1))
        if up is None:
            up = unit(cross(d, (0, 0, 1) if abs(d[2]) < .9 else (1, 0, 0)))
        up = unit(add(up, d, -(up[0] * d[0] + up[1] * d[1] + up[2] * d[2])))
        w, k = cross(d, up), r if isinstance(r, (int, float)) else r[i]
        rows.append([add(add(p, up, k * math.cos(q)), w, k * math.sin(q))
                     for q in (2 * math.pi * (j % seg) / seg for j in range(seg + 1))])
    if closed:
        rows.append(rows[0])
    m.grid(rows, mat)
    if caps and not closed:
        for row, p, f in ((rows[0], path[0], True), (rows[-1], path[-1], False)):
            m.grid([row, [p] * len(row)], mat, flip=f)
    return m


def bend(points, step=.02, radius=.05):
    """Polyline with rounded corners, for bars and pipes."""
    out = [points[0]]
    for a, p, b in zip(points, points[1:], points[2:]):
        u, w = add(a, p, -1), add(b, p, -1)
        lu, lw = math.dist(a, p), math.dist(b, p)
        k = min(radius, lu * .49, lw * .49)
        s, e = add(p, u, k / lu), add(p, w, k / lw)
        for j in range(9):
            t = j / 8
            out.append(tuple((1 - t) ** 2 * s[q] + 2 * t * (1 - t) * p[q] + t * t * e[q] for q in range(3)))
    return out + [points[-1]]


def pad(size, r, mat, at=(0, 0, 0), puff=0., n=4):
    """Rounded block, optionally puffed out like upholstery."""
    m, h = Mesh(), [s / 2 for s in size]
    r, n = min([r] + [x * .98 for x in h]), max(n, 3)

    def place(q, half):
        """Row q of n. Flat faces get a row where the rounding ends, so the edge's shading stays at the edge."""
        c = half * (-.5 * math.cos(math.pi * q / n) + q / n - .5)
        if half * (.5 * math.cos(math.pi / n) + .5 - 1 / n) > half - r:
            return c
        return (-half if q == 0 else half if q == n else (half - r * .999) * (2 * (q - 1) / (n - 2) - 1))
    for ax in range(3):
        for sg in (-1, 1):
            u, w, rows = (ax + 1) % 3, (ax + 2) % 3, []
            for i in range(n + 1):
                row = []
                for j in range(n + 1):
                    p = [0., 0., 0.]
                    p[ax] = sg * h[ax]
                    for k, q in ((u, i), (w, j)):
                        p[k] = place(q, h[k])
                    core = [clamp(p[k], -h[k] + r, h[k] - r) for k in range(3)]
                    d = unit(tuple(p[k] - core[k] for k in range(3)))
                    a, b = p[u] / h[u], p[w] / h[w]
                    out = puff * (1 - a * a) * (1 - b * b)
                    row.append(tuple(core[k] + d[k] * r + (sg * out if k == ax else 0) + at[k] for k in range(3)))
                rows.append(row)
            m.grid(rows, mat, flip=sg > 0)
    m.shade()
    return m
