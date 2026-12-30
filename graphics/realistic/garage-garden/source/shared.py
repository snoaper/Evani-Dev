from forge import *
STEEL = dict(kind='steel', dirt=.55, dust=0.)
TOOL = dict(kind='steel', c='#bab7b0', r=.34, dirt=.6, dust=0., rust=.12, brush=.3)
CHROME = dict(kind='steel', c='#d6d5d2', r=.16, age=.12, dirt=.4, dust=0., brush=.15)
DARK = dict(kind='dark', wear=.4, dirt=.3, dust=.1)
BT = dict(kind='galv', dirt=.6)
BLK = dict(kind='plastic', c='#19191b', dirt=.5)
RUB = dict(kind='rubber', dirt=.5)
ASH = dict(kind='wood', t='ash_veneer', tint='#f0e6d6', sat=.85, r=.45, varnish=.45, dirt=.5, dust=0., vary=.1)

def prof2(pts, w):
    """Closed outline from a centre line of (x, y, halfwidth)."""
    P = [Vector((x, y, 0)) for x, y, *_ in pts]; H = [p[2] if len(p) > 2 else w for p in pts]; L, R = [], []
    for i in range(len(P)):
        t = (P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]).normalized(); n = Vector((-t.y, t.x, 0)); L.append(P[i] + n * H[i]); R.append(P[i] - n * H[i])
    return [(p.x, p.y) for p in L + R[::-1]]

def curve(pts, n=6):
    return [tuple(p) for p in smooth_path(pts, n)]

def bodyloft(M, secs, mat, e=3., n=40, k=4, axis='x', **kw):
    """Moulded body: secs are (x, cy, cz, width, height[, exponent]) smoothed along x."""
    S = [(*q, e) if len(q) == 5 else q for q in secs]; out = []
    for i in range(len(S) - 1):
        a, b, c, d = S[max(i - 1, 0)], S[i], S[i + 1], S[min(i + 2, len(S) - 1)]
        for j in range(k + (i == len(S) - 2)):
            t = j / k; h1, h2 = 2 * t ** 3 - 3 * t * t + 1, -2 * t ** 3 + 3 * t * t; g1, g2 = t ** 3 - 2 * t * t + t, t ** 3 - t * t
            def tan(p, q, r, y):
                l, m = q[y] - p[y], r[y] - q[y]; return 0 if l * m <= 0 else 2 * l * m / (l + m)
            out.append([h1 * b[y] + h2 * c[y] + g1 * tan(a, b, c, y) + g2 * tan(b, c, d, y) for y in range(6)] if a is not b or c is not d else [b[y] + (c[y] - b[y]) * t for y in range(6)])
    return M.loft([[(x, cy + u, cz + v) for u, v in superell(w, h, ee, n)] for x, cy, cz, w, h, ee in out], mat, **kw)

def rr(xr, h):
    a, b = xr; return [(b + (h * math.cos(t)), h * math.sin(t)) for t in [-pi / 2 + pi * i / 8 for i in range(9)]] + [(a + h * math.cos(t), h * math.sin(t)) for t in [pi / 2 + pi * i / 8 for i in range(9)]]
