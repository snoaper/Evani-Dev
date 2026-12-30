"""Parts that many vehicles share: tyres, rims, brakes, seats, lamps and mirrors."""
import math

from functools import lru_cache

from surf import Mesh, add, circle, lathe, outline, pad, shell, smooth, spline, tube


def tyre(radius=.32, rim=.215, width=.215, treads=60, blocky=.0):
    """Tyre around the y axis, centred on the origin, with a grooved tread and moulded sidewall."""
    h, w = radius - rim, width / 2
    prof = [(rim - .004, -w * .80), (rim + .006, -w * .86), (rim + .014, -w * .90), (rim + h * .30, -w * .99),
            (rim + h * .33, -w * 1.004), (rim + h * .36, -w * 1.0), (rim + h * .52, -w * 1.015),
            (rim + h * .72, -w * .985), (rim + h * .75, -w * .99), (rim + h * .78, -w * .97),
            (rim + h * .90, -w * .90), (rim + h * .965, -w * .80)]
    ribs = [-.74, -.46, -.40, -.13, -.07, .07, .13, .40, .46, .74]
    crown = []
    for i, r in enumerate(ribs):
        z = radius - .010 * (abs(r)) ** 3
        crown.append((z, r * w))
        if i in (1, 3, 5, 7):
            crown += [(z - .007, r * w + .0015), (z - .007, ribs[i + 1] * w - .0015)]
    prof = prof + crown + [(r, -y) for r, y in reversed(prof)]

    def sipes(q, r, y):
        if r < radius - .005:
            return 0.
        s = (q * treads / 2 / math.pi + (abs(y) / w) * 1.2) % 1
        return -.0045 - blocky if s < .17 else 0.
    return lathe(prof, 'rubber', seg=treads * 6, ripple=sipes)


def rim(radius=.215, width=.19, spokes=5, style='twin', dish=.030, mat='alloy', hub=.062):
    """Alloy wheel. The face is a dished disc with the openings cut out of it. Outer side is +y."""
    w, face = width / 2, []
    out = lathe([(radius + .006, w + .001), (radius + .008, w - .004), (radius + .004, w - .012),
                 (radius - .008, w - .016), (radius - .020, w - .034), (radius - .026, .0), (radius - .022, -w + .02),
                 (radius + .004, -w + .008), (radius + .006, -w)], mat, seg=120)
    out.join(lathe([(radius + .006, w + .001), (radius + .001, w + .0025), (radius - .006, w - .002),
                    (radius - .010, w - .010), (radius - .020, w - .034)], mat, seg=120), at=(0, 0, 0))
    y = spline([(0, w - dish - .004), (hub, w - dish), (radius * .55, w - dish + .004), (radius * .85, w - .012),
                (radius - .006, w - .004)])
    m = Mesh()
    rows = []
    for i in range(37):
        r = .024 + (radius - .006 - .024) * i / 36
        rows.append([(r * math.cos(q), y(r), r * math.sin(q)) for q in
                     (2 * math.pi * (k % 240) / 240 for k in range(241))])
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
    for k in range(5):
        q = 2 * math.pi * k / 5 + .3
        m.cut(circle(.050 * math.cos(q), .050 * math.sin(q), .0095), inside='drop', mats=(mat,))
        out.join(lathe([(.0085, -.03), (.0085, -.008), (.0065, -.006), (0, -.006)], 'steel', seg=6),
                 at=(.050 * math.cos(q), w - dish, .050 * math.sin(q)))
    m.lip((mat,), depth=.026, r=.003, steps=3)
    out.join(m)
    out.join(lathe([(.027, -.02), (.026, 0), (.022, .003), (0, .004)], 'black', seg=40), at=(0, w - dish - .003, 0))
    return out


def brake(radius=.145, y=.02):
    m = lathe([(.06, y - .006), (radius, y - .006), (radius, y + .004), (.075, y + .004), (.07, y + .026),
               (.06, y + .03)], 'disc', seg=72)
    m.join(pad((.075, .06, .15), .012, 'caliper', n=6), at=(-radius + .012, y, .02))
    return m


@lru_cache(None)
def wheel(radius=.32, rimr=.215, width=.215, spokes=5, style='twin', mat='alloy', treads=60, dish=.03):
    m = tyre(radius, rimr, width, treads)
    return m.join(rim(rimr, width * .86, spokes, style, dish, mat))


@lru_cache(None)
def seat(mat='cloth', high=.64):
    """Car seat facing +x, with its base at the origin."""
    m = Mesh()
    m.join(pad((.50, .30, .13), .05, mat, puff=.012), at=(0, 0, .20))
    for s in (-1, 1):
        m.join(pad((.48, .11, .15), .05, mat, puff=.01), at=(0, s * .19, .215))
    back = pad((.11, .30, high), .05, mat, puff=.012)
    for s in (-1, 1):
        back.join(pad((.15, .11, high * .85), .05, mat, puff=.01), at=(.025, s * .19, -.04))
    back.join(pad((.10, .27, .18), .05, mat, puff=.012), at=(.01, 0, high / 2 + .13))
    for s in (-1, 1):
        back.join(tube([(0, s * .06, high / 2 - .02), (0, s * .06, high / 2 + .1)], .006, 'steel', 10))
    lean = -.28
    for i, p in enumerate(back.v):
        x, z = p[0], p[2] + high / 2
        back.v[i] = (x * math.cos(lean) + z * math.sin(lean) - .24, p[1], -x * math.sin(lean) + z * math.cos(lean) + .24)
        n = back.n[i]
        back.n[i] = (n[0] * math.cos(lean) + n[2] * math.sin(lean), n[1], -n[0] * math.sin(lean) + n[2] * math.cos(lean))
    return m.join(back)


def steering(r=.185):
    ring = [(0., r * math.cos(2 * math.pi * i / 48), r * math.sin(2 * math.pi * i / 48)) for i in range(48)]
    m = tube(ring, .0155, 'leather', 12, closed=True)
    m.join(pad((.045, .17, .13), .03, 'black', puff=.01))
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
              rows=12, cols=(14, 8, 10), cap=8, mat=mat).both()
    m.join(pad((.004, .19, .115), .002, 'chrome'), at=(-.047, 0, .075))
    m.join(pad((.07, .16, .03), .012, 'trim'), at=(.01, -.12, .012))
    return m
