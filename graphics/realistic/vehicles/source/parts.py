"""Parts that many vehicles share: tyres, rims, brakes, seats, lamps and mirrors."""
import math

from functools import lru_cache

from surf import Mesh, add, circle, lathe, outline, pad, shell, smooth, spline, tube


def tyre(radius=.32, rim=.215, width=.215, seg=72):
    """Tyre around the y axis: moulded sidewalls, and a tread whose blocks come from the surface map."""
    h, w = radius - rim, width / 2
    side = [(rim - .004, -.80), (rim + .006, -.87), (rim + .014, -.905), (rim + h * .30, -.985), (rim + h * .33, -1.0),
            (rim + h * .37, -.998), (rim + h * .55, -1.012), (rim + h * .73, -.985), (rim + h * .77, -.975),
            (rim + h * .90, -.90), (rim + h * .955, -.835)]
    m = lathe([(r, y * w) for r, y in side], 'rubber', seg)
    m.join(lathe([(r, -y * w) for r, y in reversed(side)], 'rubber', seg))
    top = [(rim + h * .955, -.835), (radius - .0045, -.76)]
    for g in (-.43, -.10, .10, .43):
        z = radius - .006 * abs(g) ** 3
        top += [(z, g - .036), (z - .007, g - .026), (z - .007, g + .026), (z, g + .036)]
    top += [(radius - .0045, .76), (rim + h * .955, .835)]
    t = lathe([(r, y * w) for r, y in top], 'tread', seg)
    n = seg + 1
    for i in range(len(t.v)):
        t.uv[i] = (round((i % n) / seg * 14, 4), round(top[i // n][1] * .5 / .835 + .5, 4))
    return m.join(t)


def rim(radius=.215, width=.19, spokes=5, style='twin', dish=.030, mat='alloy', hub=.062):
    """Alloy wheel. The face is a dished disc with the openings cut out of it. Outer side is +y."""
    w, face = width / 2, []
    out = lathe([(radius + .006, w + .001), (radius + .008, w - .004), (radius + .004, w - .012),
                 (radius - .008, w - .016), (radius - .020, w - .034), (radius - .026, .0), (radius - .022, -w + .02),
                 (radius + .004, -w + .008), (radius + .006, -w)], mat, seg=60)
    out.join(lathe([(radius + .006, w + .001), (radius + .001, w + .0025), (radius - .006, w - .002),
                    (radius - .010, w - .010), (radius - .020, w - .034)], mat, seg=60), at=(0, 0, 0))
    y = spline([(0, w - dish - .004), (hub, w - dish), (radius * .55, w - dish + .004), (radius * .85, w - .012),
                (radius - .006, w - .004)])
    m = Mesh()
    rows = []
    for i in range(12):
        r = .024 + (radius - .006 - .024) * i / 11
        rows.append([(r * math.cos(q), y(r), r * math.sin(q)) for q in
                     (2 * math.pi * (k % 100) / 100 for k in range(101))])
    m.grid(rows, mat, flip=True)
    if sum(n[1] for n in m.n) < 0:
        m.n = [tuple(-x for x in n) for n in m.n]
        m.t = [(a, c, b, k) for a, b, c, k in m.t]
    pitch, holes = 2 * math.pi / spokes, []
    a, b = hub + .012, radius - .017

    def arm(r0, half0, r1, half1, turn=0.):
        """Opening between two radii, given by its half angles in radians."""
        n = 7
        arc = [(r1, half1 - 2 * half1 * i / n) for i in range(n + 1)]
        return [(r * math.cos(q + turn), r * math.sin(q + turn)) for r, q in arc + [(r0, -half0), (r0, half0)]]
    for k in range(spokes):
        c = k * pitch + math.pi / 2
        if style == 'twin':
            holes.append((arm(a + .006, pitch * .20, b, pitch * .335, c + pitch / 2), .010))
            holes.append((arm(a + .030, .012, b, pitch * .085, c), .006))
        elif style == 'split':
            holes.append((arm(a, pitch * .22, b, pitch * .28, c + pitch / 2), .012))
            holes.append((arm(radius * .60, .01, b, pitch * .13, c), .006))
        else:
            holes.append((arm(a + .004, pitch * .24, b, pitch * .37, c + pitch / 2), .012))
    for pts, r in holes:
        m.cut(outline(pts, (0, 2), r), inside='drop', mats=(mat,))
    nuts, ring, big = (5, .050, 1) if hub < .08 else (10, hub * .80, 1.25)      # lorries have ten larger nuts
    for k in range(nuts):
        q = 2 * math.pi * k / nuts + .3
        m.cut(circle(ring * math.cos(q), ring * math.sin(q), .0095 * big), inside='drop', mats=(mat,))
        out.join(lathe([(.0085 * big, -.03), (.0085 * big, -.008 if big == 1 else .016), (.0065 * big, -.006 if big == 1 else .019), (0, -.006 if big == 1 else .019)], 'steel', seg=6),
                 at=(ring * math.cos(q), w - dish, ring * math.sin(q)))
    m.lip((mat,), depth=.026, r=.0025, steps=1)
    out.join(m)
    if hub < .08:
        out.join(lathe([(.027, -.02), (.026, 0), (.022, .003), (0, .004)], 'black', seg=40), at=(0, w - dish - .003, 0))
    else:
        out.join(lathe([(hub * .55, -.02), (hub * .54, .035), (hub * .45, .048), (0, .050)], mat, seg=36), at=(0, w - dish - .003, 0))
    return out


def brake(radius=.145, y=.02):
    m = lathe([(.06, y - .006), (radius, y - .006), (radius, y + .004), (.075, y + .004), (.07, y + .026),
               (.06, y + .03)], 'disc', seg=60)
    m.join(pad((.075, .06, .15), .012, 'caliper', n=4), at=(-radius + .012, y, .02))
    return m


@lru_cache(None)
def wheel(radius=.32, rimr=.215, width=.215, spokes=5, style='twin', mat='alloy', dish=.03, hub=.062):
    m = tyre(radius, rimr, width)
    return m.join(rim(rimr, width * .86, spokes, style, dish, mat, hub))


@lru_cache(None)
def seat(mat='cloth', high=.64, count=3400):
    """Car seat facing +x, with its base at the origin: stitched panels, side bolsters, headrest and runners."""
    m, back = Mesh(), Mesh()
    k = high / .64

    def cushion(rows, half, thick, n=26):
        """Upholstered panel. Rows are (along, face, bolster height, half width); the face dips and is stitched."""
        front, rear = [], []
        for u, f, side_, w, thin in rows:
            a, b = [], []
            for j in range(n + 1):
                t = -1 + 2 * j / n
                q = abs(t)
                lift = side_ * smooth(.50, .80, q) - side_ * 1.5 * smooth(.86, 1.0, q) ** 1.6
                seam_ = .006 * math.exp(-((q - .52) / .035) ** 2)
                a.append((u, half * w * t, f + lift - seam_ + .006 * math.cos(q / .52 * 1.5) * (q < .52)))
                b.append((u, half * w * t * .97, f - thick * (1 - .5 * thin) + (thick * .5) * smooth(.80, 1.0, q) * (1 - thin)))
            front.append(a), rear.append(b)
        g = Mesh()
        for rows_, way in ((front, (0, 0, 1)), (rear, (0, 0, -1)), ([[r[0] for r in rear], [r[0] for r in front]], (0, -1, 0)), ([[r[-1] for r in rear], [r[-1] for r in front]], (0, 1, 0)),
                           ([rear[0], front[0]], (-1, 0, 0)), ([rear[-1], front[-1]], (1, 0, 0))):
            q = Mesh()
            q.grid(rows_, mat)
            if sum(x * y for v in q.n for x, y in zip(v, way)) < 0:
                q = Mesh()
                q.grid(rows_, mat, flip=True)
            g.join(q)
        g.shade()                                 # corners round over like padding
        return g

    def ribs(u0, u1, f, side_, w, steps=22, hem=.03):
        """Rows with rounded ends and shallow stitched flutes across the middle."""
        rows = []
        for i in range(steps + 1):
            t = i / steps
            end = min(t, 1 - t) * (u1 - u0)
            drop = hem * (1 - min(end / hem, 1)) ** 2
            flute = .004 * abs(math.sin(t * math.pi * 6)) ** .5 if .12 < t < .88 else 0
            rows.append((u0 + (u1 - u0) * t, f(t) - drop + flute - .004, side_(t) * min(end / .09, 1), w(t) * (1 - .10 * (1 - min(end / .05, 1)) ** 2), .8 * (1 - min(end / .035, 1)) ** 2))
        return rows
    m.join(cushion(ribs(-.25, .27, lambda t: .272 + .022 * t, lambda t: .040, lambda t: 1 - .05 * t), .258, .125))
    b = cushion(ribs(-.02, high + .02, lambda t: .060 + .022 * math.sin(t * math.pi * .9), lambda t: .060 - .030 * t, lambda t: 1 - .20 * smooth(.45, 1, t)), .262, .115)
    h = cushion(ribs(high + .055, high + .055 + .175, lambda t: .085, lambda t: .003, lambda t: 1 - .10 * abs(2 * t - 1) ** 3, 14, .035), .138, .085, 20)
    for g in (b, h):                             # stand them up: along becomes up, face becomes forward
        g.v, g.n = [(z, -y, x) for x, y, z in g.v], [(z, -y, x) for x, y, z in g.n]
        back.join(g)
    for s in (-1, 1):
        back.join(tube([(.040, s * .06, high - .06), (.040, s * .06, high + .10)], .006, 'steel', 8))
    lean = -.28
    c, s_ = math.cos(lean), math.sin(lean)
    back.v = [(x * c + z * s_ - .215, y, -x * s_ + z * c + .24) for x, y, z in back.v]
    back.n = [(x * c + z * s_, y, -x * s_ + z * c) for x, y, z in back.n]
    m.join(back)
    for s in (-1, 1):
        m.join(pad((.46, .035, .05), .01, 'black', n=3), at=(0, s * .17, .035)), m.join(pad((.30, .025, .09), .012, 'plastic', n=3), at=(-.04, s * .262, .185))
    from slim import slim
    return slim(m, count)


def steering(r=.185):
    ring = [(0., r * math.cos(2 * math.pi * i / 36), r * math.sin(2 * math.pi * i / 36)) for i in range(36)]
    m = tube(ring, .0155, 'leather', 8, closed=True)
    m.join(pad((.045, .17, .13), .03, 'black', puff=.01, n=4))
    for q in (0, math.pi, -math.pi / 2):
        m.join(tube([(0, .05 * math.cos(q), .05 * math.sin(q)), (0, r * math.cos(q), r * math.sin(q))], .013, 'trim', 10))
    lean = .42
    c, s = math.cos(lean), math.sin(lean)
    m.v = [(x * c + z * s, y, -x * s + z * c) for x, y, z in m.v]
    m.n = [(x * c + z * s, y, -x * s + z * c) for x, y, z in m.n]
    return m


def mirror(mat='paint'):
    """Door mirror for the left side, looking forward along +x."""
    m = shell(lambda t: .085 - .02 * t, lambda t: -.045, lambda t: .118 * (1 - .22 * abs(2 * t - 1) ** 3),
              lambda x: .15 + .1 * x, lambda x: .0, corner=(.11, .03), power=(2.2, 4), fillet=.03, crown=.012,
              rows=7, cols=(9, 4, 6), cap=4, mat=mat).both()
    m.join(pad((.004, .185, .098), .002, 'chrome'), at=(-.0465, 0, .070))
    m.join(pad((.07, .16, .03), .012, 'trim'), at=(.01, -.12, .012))
    return m
