"""Motorcycles and scooters: cast wheels, forks, finned engines, lofted tanks and seats."""
import math
import sys

from bike import belt, bike_wheel, chain, pitch, rotor, sprocket
from glyph import letters, number
from slim import slim
from surf import Mesh, add, bend, lathe, pad, spline, tube, unit, rounded


def loft(sections, mat, seg=32, n=30, y=0., flat=0.):
    """Smooth closed body along x through sections (x, centre z, half width, half height, roundness).
    `flat` presses the underside flat."""
    sections = sorted(sections)
    f = [spline([(s[0], s[k]) for s in sections]) for k in range(1, 5)]
    a, b, rows = sections[0][0], sections[-1][0], []
    for i in range(n + 1):
        x = a + (b - a) * (.5 - .5 * math.cos(math.pi * i / n))
        zc, w, h, p = (g(x) for g in f)
        if mat in ('paint', 'saddle', 'white'):  # padded and pressed bodies end in a rounded edge, not a saw cut
            e = min(w, h, .06) * .45
            d = 1 - min((x - a) / e, (b - x) / e, 1)
            w, h = w - e * (1 - math.sqrt(max(1 - d * d, 0))), h - e * (1 - math.sqrt(max(1 - d * d, 0)))
        row = []
        for j in range(seg + 1):
            q = 2 * math.pi * (j % seg) / seg
            c, s = math.cos(q), math.sin(q)
            k = 1 - flat if s < 0 else 1
            row.append((x, y + w * math.copysign(abs(c) ** (2 / p), c), zc + h * k * math.copysign(abs(s) ** (2 / p), s)))
        rows.append(row)
    for e, x in ((0, a), (-1, b)):
        c = (x, y, f[0](x))
        rows.insert(0 if e == 0 else len(rows), [c] * (seg + 1))
    m = Mesh()
    m.grid(rows, mat)
    if sum(p[1] * q[1] for p, q in zip(m.v, m.n)) < sum(y * q[1] for q in m.n):
        m.t, m.n = [(p, r, q, k) for p, q, r, k in m.t], [tuple(-x for x in q) for q in m.n]
    return m


def panel(points, y, bulge, mat, radius=.03, grooves=(), bolts=()):
    """Pressed cover on the left side: a rounded outline in x and z with a rolled edge, raised in the middle."""
    pts = rounded(points, radius, 7)
    ring = []
    for i, p in enumerate(pts):                  # even spacing round the outline
        q = pts[(i + 1) % len(pts)]
        n = max(int(math.dist(p[:2], q[:2]) / .012), 1)
        ring += [(p[0] + (q[0] - p[0]) * k / n, p[1] + (q[1] - p[1]) * k / n) for k in range(n)]
    cx, cz = sum(p[0] for p in ring) / len(ring), sum(p[1] for p in ring) / len(ring)
    f = y if callable(y) else lambda x, z: y

    def at(x, z, s):
        return f(x, z) + bulge * (1 - s ** 3.2)
    rows = []
    for s, drop in ((.975, .016), (.994, .012), (1, .006), (.996, .0022), (.985, .0004), (.96, 0), (.90, 0), (.80, 0), (.66, 0), (.48, 0), (.28, 0), (.12, 0), (0, 0)):
        r = [(cx + (x - cx) * s, cz + (z - cz) * s) for x, z in ring]
        rows.append([(x, at(x, z, s) - drop, z) for x, z in r + r[:1]])
    m = Mesh()
    m.grid(rows, mat)
    if sum(n[1] for n in m.n) < 0:
        m = Mesh()
        m.grid(rows, mat, flip=True)

    def on(x, z):
        way = math.atan2(z - cz, x - cx)
        a, b = min(ring, key=lambda p: abs((math.atan2(p[1] - cz, p[0] - cx) - way + math.pi) % (2 * math.pi) - math.pi))
        far = math.hypot(x - cx, z - cz) / math.hypot(a - cx, b - cz)
        return at(x, z, min(max(far, 0), 1))
    for line in grooves:
        fine = [(a[0] + (b[0] - a[0]) * k / 12, a[1] + (b[1] - a[1]) * k / 12) for a, b in zip(line, line[1:]) for k in range(12)] + [line[-1]]
        m.join(tube([(x, on(x, z), z) for x, z in fine], .0024, 'gap', 6))
    for x, z in bolts:
        m.join(lathe([(.0095, -.002), (.0085, .003), (.0045, .0035), (.004, .0012), (0, .0012)], 'steel', 14), at=(x, on(x, z), z))
    return m


def cast_wheel(r, width, rimr, spokes=5, mat='rimblack', double=True):
    """Tyre with a round profile on a cast wheel, about the y axis."""
    w, h = width / 2, r - rimr
    side = [(rimr - .002, -w * .72), (rimr + .010, -w * .86), (rimr + h * .35, -w * .97), (rimr + h * .55, -w)]
    crown = [(r - (h * .45) * abs(k) ** 2.3, w * k) for k in (-.96 + .12 * i for i in range(17))]
    prof = side + crown + [(a, -b) for a, b in reversed(side)]

    def groove(q, rr, y):
        if rr < rimr + h * .5:
            return 0.
        t = (q * 26 / 2 / math.pi + abs(y) / w * 1.1) % 1
        return -.0045 if t < .16 and .12 < abs(y) / w < .80 else 0.
    m = lathe(prof, 'rubber', 156, ripple=groove)
    m.join(lathe([(rimr - .001, -w * .74), (rimr + .006, -w * .78), (rimr + .006, -w * .70), (rimr - .014, -w * .62), (rimr - .024, -w * .3), (rimr - .026, 0),
                  (rimr - .024, w * .3), (rimr - .014, w * .62), (rimr + .006, w * .70), (rimr + .006, w * .78), (rimr - .001, w * .74)][::-1], mat, 72))
    for i in range(spokes):
        for k in ((-.10, .16), (.10, -.16)) if double else ((0, 0),):
            q0, q1 = 2 * math.pi * i / spokes + k[0], 2 * math.pi * i / spokes + k[1]
            pts = [((.035 + (rimr - .055) * t) * math.cos(q0 + (q1 - q0) * t), 0, (.035 + (rimr - .055) * t) * math.sin(q0 + (q1 - q0) * t)) for t in (j / 6 for j in range(7))]
            m.join(tube(pts, [.0155, .0125, .0110, .0105, .0105, .0115, .0150], mat, 10, caps=False))
    m.join(lathe([(0, -w * .8), (.022, -w * .8), (.044, -w * .5), (.044, w * .5), (.022, w * .8), (0, w * .8)], mat, 36))
    return m


def hub(m, x, z, y=.0, size=.062, w=.055):
    m.join(lathe([(0, -w), (size, -w), (size, -w * .5), (size * .7, -w * .3), (size * .7, w * .3), (size, w * .5), (size, w), (0, w)], 'alloy', 36), at=(x, y, z))


def finned(m, base, up, height, wide, fins=9, mat='enginecase'):
    """Air-cooled cylinder: a stack of fins on a barrel, leaning along `up`."""
    fwd = (up[2], 0, -up[0])
    b = Mesh()
    for i in range(fins):
        z = height * (i + .5) / fins
        k = 1. if i < fins * .7 else 1.06
        b.join(pad((wide[0] * k, wide[1] * k, .0045), .002, mat, n=4), at=(0, 0, z))
    b.join(lathe([(wide[1] * .40, 0), (wide[1] * .40, height)], mat, 28, 'z'))
    b.join(pad((wide[0] * .92, wide[1] * .86, height * .24), .018, mat, puff=.004), at=(0, 0, height * 1.08))
    for p in range(len(b.v)):
        x, y, z = b.v[p]
        b.v[p] = add(add((base[0], base[1] + y, base[2]), fwd, x), up, z)
        x, y, z = b.n[p]
        n = add(tuple(q * x for q in fwd), up, z)
        b.n[p] = (n[0], y, n[2])
    m.join(b)


def fairing(m):
    """Side panels of a sports motorcycle: a cut sheet with folded edges, a stripe and an air outlet."""
    from surf import outline
    top = spline([(-.30, .335), (-.16, .455), (.04, .600), (.20, .755), (.36, .905), (.56, .915)])
    low = spline([(-.30, .235), (-.14, .165), (.12, .170), (.26, .300), (.38, .560), (.56, .790)])
    wide = spline([(-.30, .150), (-.05, .195), (.20, .225), (.40, .205), (.56, .165)])
    rows = []
    for i in range(61):
        x = -.30 + .86 * i / 60
        row = []
        for j in range(31):
            v = j / 30
            z = low(x) + (top(x) - low(x)) * v
            crease = .020 * math.exp(-((v - .62) / .10) ** 2)
            row.append((x, wide(x) - .085 * max(.42 - v, 0) ** 1.4 * 2.2 - .040 * max(v - .72, 0) / .28 + crease, z))
        rows.append(row)
    p = Mesh()
    p.grid(rows, 'paint')
    if sum(n[1] for n in p.n) < 0:
        p = Mesh()
        p.grid(rows, 'paint', flip=True)
    p.cut(outline([(-.34, .300), (-.02, .330), (.34, .600), (.60, .840), (.60, .800), (.36, .545), (.02, .285), (-.34, .262)], (0, 2), .01), 0, 'white')
    vent = outline([(-.06, .405), (.10, .430), (.235, .600), (.19, .640), (.04, .520)], (0, 2), .018)
    p.cut(vent, 0, 'drop', mats=('paint', 'white'))
    for a, b in (((-.05, .43), (.12, .455)), ((.0, .47), (.17, .515)), ((.06, .515), (.21, .57))):
        for s in (-1, 1):
            m.join(tube([(a[0], s * .176, a[1]), ((a[0] + b[0]) / 2, s * .196, (a[1] + b[1]) / 2 - .004), (b[0], s * .200, b[1])], .007, 'black', 8))
    p.lip(('paint', 'white'), .016, .002, steps=1)
    back = Mesh().join(p)
    back.v = [(x, y - .003, z) for x, y, z in back.v]
    back.n = [tuple(-q for q in n) for n in back.n]
    back.t = [(a, c, b, 'black') for a, b, c, _ in back.t]
    p.join(back)
    for x, z in ((-.24, .285), (.30, .66), (.46, .87), (.10, .20)):
        v = (z - low(x)) / (top(x) - low(x))
        y = wide(x) - .085 * max(.42 - v, 0) ** 1.4 * 2.2 - .040 * max(v - .72, 0) / .28 + .020 * math.exp(-((v - .62) / .10) ** 2)
        p.join(lathe([(.0095, -.002), (.0085, .0025), (.004, .003), (.0035, .001), (0, .001)], 'steel', 14), at=(x, y, z))
    m.join(p.both())


KINDS = {
    'naked-motorcycle': dict(title='Street motorcycle', tags=['motorcycle', 'motorbike', 'naked', 'street'], colours={'paint': ((.45, .010, .010), .3, .4, dict(coat=1))},
                             rear=(-.70, .315, .180), front=(.72, .300, .120), rake=25, fork=.70),
    'cruiser-motorcycle': dict(title='Cruiser motorcycle', tags=['motorcycle', 'motorbike', 'cruiser', 'chrome', 'v-twin'], colours={'paint': ((.055, .004, .010), .28, .5, dict(coat=1))},
                               rear=(-.80, .320, .180), front=(.86, .330, .110), rake=33, fork=.80),
    'sports-motorcycle': dict(title='Sports motorcycle', tags=['motorcycle', 'motorbike', 'sports', 'faired', 'racing'], colours={'paint': ((.010, .10, .42), .3, .3, dict(coat=1))},
                              rear=(-.69, .315, .190), front=(.70, .300, .120), rake=24, fork=.64),
    'dirt-motorcycle': dict(title='Off-road motorcycle', tags=['motorcycle', 'motorbike', 'dirt', 'motocross', 'off-road'], colours={'paint': ((.70, .20, .005), .42, 0, dict(coat=.4))},
                            rear=(-.72, .325, .110), front=(.75, .350, .085), rake=27, fork=.80),
    'motor-scooter': dict(title='Motor scooter', tags=['scooter', 'moped', 'city', 'motorcycle', 'step-through'], colours={'paint': ((.30, .52, .42), .32, 0, dict(coat=1))},
                          rear=(-.62, .235, .110), front=(.68, .235, .100), rake=26, fork=.66),
}


def motorcycle(id):
    k = KINDS[id]
    m = Mesh()
    (rx, rr, rw), (fx, fr, fw) = k['rear'], k['front']
    naked, cruiser, sport, dirt, scoot = (id.startswith(q) for q in ('naked', 'cruiser', 'sports', 'dirt', 'motor-s'))
    a = math.radians(k['rake'])
    up = (-math.sin(a), 0, math.cos(a))
    fwd = (up[2], 0, -up[0])
    axle = (fx, 0, fr)
    off = .045
    foot = add(axle, fwd, -off)                  # the steering line passes behind the axle
    top = add(foot, up, k['fork'])
    yoke = add(foot, up, k['fork'] - .16)
    J = m.join

    def rod(p, q, r, mat='steel', seg=14):
        J(tube([p, q], r, mat, seg))

    def both(p, q, r, mat='steel', seg=14):
        for s in (-1, 1):
            rod((p[0], p[1] * s, p[2]), (q[0], q[1] * s, q[2]), r, mat, seg)

    # Wheels
    if dirt or cruiser:
        fwheel, rwheel = bike_wheel(fr, fw, 36, .03, 40 if dirt else 0), bike_wheel(rr, rw, 36, .03, 34 if dirt else 0, rear=True)
        hub(fwheel, 0, 0), hub(rwheel, 0, 0, size=.080, w=.070)
        if cruiser:
            for w in (fwheel, rwheel):
                w.t = [(p, q, r, 'chrome' if x == 'rimblack' else x) for p, q, r, x in w.t]
    else:
        rim_ = .216 if not scoot else .155
        mat = 'rimblack' if not scoot else 'alloy'
        fwheel, rwheel = cast_wheel(fr, fw, rim_, 5 if not scoot else 5, mat, not scoot), cast_wheel(rr, rw, rim_, 5, mat, not scoot)
    parts = Mesh().join(fwheel.part('wheel_front')).join(rwheel.part('wheel_rear'))

    # Fork, yokes, brakes
    gap = fw / 2 + .042
    if not scoot:
        for s in (-1, 1):
            c = (0, s * gap, 0)
            low, mid, high = add(foot, c), add(add(foot, up, k['fork'] * .46), c), add(top, c)
            usd = sport or dirt
            J(tube([add(low, up, -.03), mid], .0205 if usd else .0270, 'fork' if usd else 'alloy', 20))
            J(tube([mid, high], .0275 if usd else .0205, 'forkgold' if usd else 'chrome', 20))
            J(tube([add(mid, up, -.012), add(mid, up, .008)], .0295, 'black', 20))
            J(pad((.075, .022, .085), .012, 'alloy'), at=add(add(axle, (-.022, 0, 0)), c))
            J(lathe([(0, -.012), (.017, -.012), (.017, .012), (0, .012)], 'steel', 6), at=add(axle, (0, s * (gap + .016), 0)))
        for q in (yoke, add(top, up, -.02)):
            J(pad((.070, 2 * gap + .070, .032), .013, 'black', n=5), at=add(q, fwd, -.008))
    else:
        J(tube([add(foot, up, .28), top], .024, 'black', 18))
        for s in (-1, 1):
            J(tube(bend([add(foot, up, .30), add(add(foot, up, .26), (0, s * gap, 0)), add(axle, (-.02, s * gap, .0))], radius=.05), .0175, 'black', 14))
    discs = (-1, 1) if (naked or sport) else (1,)
    dr = .155 if not (scoot or dirt) else (.105 if scoot else .130)
    for s in discs:
        J(rotor(dr), at=(fx, s * (gap - .030), fr), mirror=s < 0), J(rotor(dr), at=(fx, s * (gap - .034), fr), mirror=s > 0)
        J(pad((.055, .050, .105), .014, 'caliper'), at=(fx - dr * .80, s * (gap - .026), fr + dr * .52))
        J(tube(bend([(fx - dr * .8, s * (gap - .01), fr + dr * .85), add(yoke, (.03, s * gap * .8, -.05)), add(top, (.04, s * .06, .02))], radius=.08), .004, 'black', 8))
    J(rotor(.110), at=(rx, -rw / 2 - .012, rr)), J(rotor(.110), at=(rx, -rw / 2 - .016, rr), mirror=True)
    J(pad((.085, .046, .050), .012, 'caliper'), at=(rx + .04, -rw / 2 - .018, rr + .100))

    # Mudguards
    def guard(c, r, w, q0, q1, mat, drop=.010):
        rows = []
        for i in range(33):
            q = q0 + (q1 - q0) * i / 32
            pinch = .55 + .45 * math.sin(math.pi * min(max(i / 32, .04), .96)) ** .5
            rows.append([(c[0] + (r + drop * 1.6 - .035 * (1 - math.cos(j / 7 * 1.35))) * math.cos(q), w * pinch * math.sin(j / 7 * 1.35), c[2] + (r + drop * 1.6 - .035 * (1 - math.cos(j / 7 * 1.35))) * math.sin(q)) for j in range(-7, 8)])
        J_ = Mesh()
        J_.grid(rows, mat), J_.grid([[add(p, unit((p[0] - c[0], 0, p[2] - c[2])), -.004) for p in r_] for r_ in rows], mat, flip=True)
        m.join(J_)
    if dirt:
        J(loft([(fx - .30, fr + .43, .055, .012, 3), (fx - .05, fr + .46, .075, .014, 3), (fx + .22, fr + .42, .062, .010, 3), (fx + .34, fr + .37, .030, .006, 2.5)], 'paint'))
    else:
        guard(axle, fr, fw / 2 + .016, .30 if cruiser else .75, 2.75 if cruiser or scoot else 2.55, 'paint')
        both(add(axle, (0, gap - .004, 0)), (fx + (fr + .0) * math.cos(1.9), fw / 2 + .012, fr + (fr - .02) * math.sin(1.9)), .006, 'black')

    # Handlebar, controls, mirrors, dials
    grip_z = .05 if naked else .13 if cruiser else -.10 if sport else .09 if dirt else .06
    back = -.05 if naked or dirt else -.20 if cruiser else -.02 if sport else -.07
    wide = .36 if not sport else .31
    c = add(top, (.01, 0, .025))
    for s in (-1, 1):
        g1, g0 = add(c, (back - .035, s * wide, grip_z)), add(c, (back + .005, s * (wide - .135), grip_z + (.012 if not sport else .02)))
        inner = [add(c, (0, s * .04, 0)), add(c, (.012, s * .11, grip_z * .6))] if not sport else [add(add(top, up, -.06), (.0, s * gap, 0))]
        J(tube(bend([*inner, g0, g1], radius=.05), .0112, 'black' if not cruiser else 'chrome', 14))
        J(tube([add(g0, add(g1, g0, -1), .04 + .96 * i / 40) for i in range(41)], [.0172 - .0014 * (i % 2) for i in range(41)], 'grip', 16))
        rod(add(g1, (0, s * .012, 0)), g1, .0165, 'alloy')
        J(pad((.040, .060, .042), .012, 'black'), at=add(g0, (.0, -s * .020, 0)))
        lever = [add(g0, (.030, s * .0, -.004)), add(g0, (.062, s * .045, -.010)), add(g1, (.060, -s * .02, -.012)), add(g1, (.050, s * .010, -.010))]
        J(tube(bend(lever, radius=.03), .0062, 'alloy' if not cruiser else 'chrome', 10))
        if not scoot or s > 0:
            J(pad((.055, .062, .036), .010, 'black'), at=add(g0, (.045, -s * .022, .036)))
        if not dirt:
            if sport:
                m0, m1 = (fx - .20, s * .10, .985), (fx - .15, s * .30, 1.12)
            else:
                m0, m1 = add(g0, (.02, -s * .03, .03)), add(g0, (.045, s * .075, .145))
            J(tube(bend([m0, add(m1, (0, -s * .03, -.03)), m1], radius=.03), .0058, 'black' if not cruiser else 'chrome', 10))
            J(loft([(-.014, 0, .066, .040, 3.2), (.004, 0, .066, .039, 3), (.022, 0, .046, .028, 2.6), (.032, 0, .012, .010, 2.3)], 'black' if not cruiser else 'chrome', 32, 18), at=add(m1, (.002, s * .045, .01)))
            J(pad((.004, .118, .064), .002, 'chrome'), at=add(m1, (-.0145, s * .045, .01)))
        else:                                    # hand guards
            J(tube(bend([add(g1, (.0, s * .02, 0)), add(g1, (.085, s * .0, -.005)), add(g0, (.085, 0, -.005)), add(g0, (.02, -s * .05, .0))], radius=.04), [.012] * 60, 'paint', 8))
            J(pad((.012, .150, .075), .006, 'paint', puff=.004), at=add(g1, (.088, -s * .065, .0)))
        J(tube(bend([add(g0, (.05, -s * .03, .02)), add(c, (.13, s * .10, -.05)), add(yoke, (.02, s * .05, .02)), (.10, s * .05, .70) if not scoot else add(yoke, (.0, s * .02, -.10))], radius=.06), .0042, 'black', 8))
    if dirt:
        rod(add(c, (.006, -.13, .075)), add(c, (.006, .13, .075)), .020, 'plastic')
    if cruiser:
        J(lathe([(.062, -.05), (.070, 0), (.070, .012), (.062, .016)], 'chrome', 40, 'z'), at=add(c, (.05, 0, .055))), J(lathe([(.062, .013), (0, .014)], 'gloss', 40, 'z'), at=add(c, (.05, 0, .055)))
    elif naked:                                  # speedometer and rev counter
        for s in (-1, 1):
            for prof, mat in (([(0, -.045), (.030, -.040), (.042, -.010), (.044, .012)], 'black'), ([(.044, .010), (.045, .016), (.040, .018), (.039, .013)], 'chrome'), ([(.040, .012), (0, .012)], 'gloss')):
                o = lathe(prof, mat, 36, 'z')
                o.v, o.n = ([(p[0] * .85 - p[2] * .53, p[1], p[0] * .53 + p[2] * .85) for p in q] for q in (o.v, o.n))
                J(o, at=add(c, (.070, s * .050, .060)))
            for i in range(9):                   # marks round the dial, and a needle
                q = math.radians(215 - 31 * i)
                u, v = .033 * math.sin(q), -.033 * math.cos(q)
                J(pad((.006, .0022, .0015), .0005, 'white', n=2), at=add(c, (.070 + u * .85 - .0135 * .53, s * .050 + v, .060 + u * .53 + .0135 * .85)))
            J(tube([add(c, (.070 - .0140 * .53, s * .050, .060 + .0140 * .85)), add(c, (.070 - .018 * .85 - .0140 * .53, s * .050 + .018, .060 - .018 * .53 + .0140 * .85))], .0011, 'orangetrim', 6))
        J(pad((.03, .14, .03), .010, 'black'), at=add(c, (.055, 0, .020)))
    else:
        J(pad((.030, .155, .085), .012, 'gloss'), at=add(c, (.055, 0, .045)) if not sport else (fx - .19, 0, 1.0)), J(pad((.05, .165, .070), .014, 'black'), at=add(c, (.075, 0, .025)))

    # Lamps
    if naked or cruiser:
        p, r = add(c, (.135, 0, -.10)), .078 if naked else .092
        shell_ = 'black' if naked else 'chrome'
        J(lathe([(0, -.105), (r * .45, -.098), (r * .85, -.055), (r, 0), (r + .006, .010), (r + .006, .022), (r - .004, .026)], shell_, 44, 'x'), at=p)
        J(lathe([(r - .004, .022), (r * .6, .031), (0, .035)], 'lens', 44, 'x'), at=p)
        J(lathe([(r - .006, .016), (r * .7, -.018), (r * .3, -.045), (0, -.050)], 'reflector', 40, 'x'), at=p), J(lathe([(.020, -.045), (.020, -.01), (0, -.004)], 'bulb', 20, 'x'), at=p)
        both(add(p, (-.02, r + .002, 0)), add(p, (-.13, gap - .01, .01)), .009, 'black')
        for s in (-1, 1):
            J(lathe([(0, -.035), (.018, -.025), (.023, 0), (.023, .008)], shell_, 20, 'x'), at=add(p, (-.05, s * (r + .085), -.02))), J(lathe([(.022, .008), (.012, .016), (0, .018)], 'amber', 20, 'x'), at=add(p, (-.05, s * (r + .085), -.02)))
            rod(add(p, (-.06, s * r * .7, -.01)), add(p, (-.06, s * (r + .07), -.02)), .007, 'black')
    if dirt:
        J(pad((.012, .20, .22), .006, 'white', puff=.012, n=6), at=add(c, (.10, 0, -.10)))
        J(pad((.020, .118, .070), .010, 'black', n=5), at=add(c, (.114, 0, -.135)))
        J(pad((.010, .100, .052), .005, 'reflector', n=5), at=add(c, (.122, 0, -.135))), J(pad((.012, .100, .052), .006, 'lens', n=5), at=add(c, (.125, 0, -.135)))
        J(lathe([(.015, 0), (.013, .008), (0, .010)], 'bulb', 24, 'x'), at=add(c, (.126, 0, -.135)))

    # Engine, frame, exhaust
    ex, ez = (.02, .40) if not cruiser else (.05, .36)
    if not scoot:
        J(loft([(ex - .28, ez + .02, .09, .10, 3), (ex - .14, ez, .135, .145, 3.2), (ex + .06, ez - .02, .145, .135, 3.2), (ex + .20, ez - .02, .10, .10, 3)], 'enginecase'))
        for s in (-1, 1):
            for dx, r in ((.06, .105), (-.14, .080)):
                J(lathe([(r * 1.0, .0), (r, .030), (r * .86, .042), (r * .4, .046), (0, .046)], 'enginecase' if not cruiser else 'chrome', 40), at=(ex + dx, s * .125, ez - .01), mirror=s < 0)
                for i in range(7):
                    q = 2 * math.pi * i / 7
                    J(lathe([(.0065, 0), (.0065, .008), (0, .009)], 'steel', 6), at=(ex + dx + r * .92 * math.cos(q), s * .160, ez - .01 + r * .92 * math.sin(q)), mirror=s < 0)
        if cruiser:
            for lean, x in ((-24, ex - .05), (24, ex + .07)):
                u = (math.sin(math.radians(lean)), 0, math.cos(math.radians(lean)))
                finned(m, (x, 0, ez + .10), u, .23, (.155, .155), 10)
                head_ = add((x, 0, ez + .10), u, .27)
                both(add(head_, (0, .085, 0)), (ex + .01, .150, ez + .06), .009, 'chrome')
            J(lathe([(0, 0), (.085, .0), (.095, .015), (.085, .055), (0, .062)], 'chrome', 40), at=(ex + .01, -.12, ez + .30), mirror=True)
        else:
            u = (math.sin(math.radians(20 if not dirt else 4)), 0, math.cos(math.radians(20 if not dirt else 4)))
            finned(m, (ex + .08, 0, ez + .09), u, .20, (.155, .28 if not dirt else .150), 8)
        for s in (-1, 1):
            t0 = .019 if not sport else .026
            cradle = bend([add(yoke, (-.03, s * .03, .05)), (ex + .28, s * .10, ez + .02), (ex + .17, s * .12, ez - .19), (ex - .16, s * .12, ez - .19), (ex - .28, s * .115, ez + .10), (ex - .24, s * .10, ez + .38)], radius=.07)
            J(tube(cradle, t0 * .82, 'frame', 14))
            J(tube(bend([add(yoke, (-.03, s * .035, .12)), (.10, s * .115, .80 if not cruiser else .70), (ex - .25, s * .105, ez + .36), (-.60, s * .075, .800) if naked else (-.52, s * .080, .845) if sport else (-.56, s * .070, .855) if dirt else (rx + .06, s * .11, .64)], radius=.12), t0, 'frame', 16))
            J(tube(bend([(ex - .26, s * .11, ez + .02), (rx + .20, s * (rw / 2 + .035), rr + .02), (rx, s * (rw / 2 + .042), rr)], radius=.08), [.026] * 40, 'frame' if not sport else 'alloy', 16))
            J(pad((.095, .020, .060), .008, 'alloy'), at=(rx - .005, s * (rw / 2 + .042), rr)), J(lathe([(0, -.012), (.017, -.012), (.017, .012), (0, .012)], 'steel', 6), at=(rx, s * (rw / 2 + .058), rr))
            peg = (ex - .16, s * .15, ez - .12) if not cruiser else (ex + .34, s * .15, ez - .10)
            if cruiser:
                rod((ex + .19, s * .11, ez - .17), add(peg, (.02, -s * .01, 0)), .012, 'frame')
            rod(peg, add(peg, (-.0, s * .105, 0)), .0125, 'rubber'), J(tube(bend([add(peg, (0, 0, 0)), add(peg, (.06, s * .03, -.01)), add(peg, (.15, s * .05, .02)), add(peg, (.15, s * .09, .02))], radius=.02), .0065, 'steel', 10))
        if not cruiser and not dirt:             # radiator
            J(pad((.034, .30, .24), .010, 'radiator', n=4), at=(ex + .33, 0, ez + .15))
            for i in range(24):
                J(pad((.003, .27, .003), .001, 'black', n=2), at=(ex + .3485, 0, ez + .05 + i * .0085))
        for s in ((-1, 1) if cruiser else (0,)):
            p0, p1 = ((rx + .16, s * (rw / 2 + .06), .64), (rx + .04, s * (rw / 2 + .06), rr + .03)) if cruiser else ((-.28, 0, .74), (-.33, 0, .42))
            d = add(p1, p0, -1)
            rod(add(p0, d, .15), p1, .012, 'steel', 12)
            pts = [add(add(add(p0, d, .15 + .7 * i / 96), (1, 0, 0), .028 * math.cos(i * .52)), (0, 1, 0), .028 * math.sin(i * .52)) for i in range(97)]
            J(tube(pts, .0052, 'chrome' if cruiser else 'paint', 7)), rod(p0, add(p0, d, .3), .020, 'black')
        # Intakes, air box, coils and wiring fill the space under the tank
        if naked or dirt:
            zz = .66 if naked else .70
            J(pad((.17, .20 if naked else .15, .17), .035, 'plastic', n=6), at=(ex - .20, 0, zz))
            for y in ((-.075, -.025, .025, .075) if naked else (0,)):
                J(tube([(ex - .12, y, zz - .01), (ex - .07, y, zz - .015), (ex + .05, y, zz - .03)], [.024, .021, .021] if naked else [.034, .030, .030], 'rubber', 18))
                J(pad((.045, .040 if naked else .07, .065), .010, 'alloy'), at=(ex - .045, y, zz - .015))
                rod((ex + .12, y, ez + .30), (ex + .145, y, ez + .375 if naked else ez + .34), .009, 'black')
            both((ex - .02, .115, zz + .05), (ex + .20, .110, zz + .09), .006, 'black')
            J(tube(bend([(ex + .28, .10, .72), (ex + .20, .135, .62), (ex + .02, .140, .56), (ex - .22, .115, .50)], radius=.07), .010, 'rubber', 12))
            J(pad((.055, .035, .055), .010, 'steel'), at=(ex + .20, -.105, .745 if naked else .70))
        if naked:
            for s in (-1, 1):                    # side covers and radiator shrouds
                J(panel([(-.375, .725), (-.12, .735), (-.085, .665), (-.135, .565), (-.255, .575), (-.350, .655)], .118, .020, 'paint', .030, [[(-.33, .690), (-.13, .690)]], [(-.345, .700), (-.135, .600)]), mirror=s < 0)
                J(panel([(.215, .785), (.325, .815), (.425, .640), (.415, .505), (.375, .490), (.295, .640)], .160, .014, 'paint', .028, [[(.265, .765), (.345, .690), (.395, .545)]], [(.325, .790), (.392, .525)]), mirror=s < 0)
                for j in range(3):
                    J(pad((.030, .008, .007), .003, 'black', n=2), at=(-.225 - .042 * j, s * .1385, .630))
            J(lathe([(.036, 0), (.036, .008), (.030, .014), (.012, .016), (0, .016)], 'chrome', 32, 'z'), at=(.10, 0, .976))
            both((-.40, .125, .735), (-.70, .095, .800), .009, 'black')
        if cruiser:
            J(pad((.10, .17, .13), .03, 'black', n=5), at=(ex - .17, 0, .56)), J(tube(bend([(.32, .09, .74), (.20, .13, .62), (.05, .15, .52), (-.14, .13, .46)], radius=.07), .008, 'black', 10))
            J(lathe([(.045, -.012), (.052, 0), (.045, .012), (.018, .018), (0, .018)], 'chrome', 32), at=(ex + .24, .12, .66))      # horn
        # Exhaust
        if cruiser:
            for i, x0 in enumerate((ex + .15, ex - .10)):
                J(tube(bend([(x0, -.09, ez + .24), (x0 + .09 - i * .02, -.18, ez + .20), (x0 + .06, -.19, ez - .12 + i * .10), (x0 - .12, -.195, ez - .17 + i * .10), (rx + .22, -.20, ez - .15 + i * .10)], radius=.09), .0215, 'chrome', 20))
                J(lathe([(.028, .13), (.034, .10), (.043, 0), (.043, -.42), (.036, -.44), (.033, -.42)][::-1], 'chrome', 32, 'x'), at=(rx + .15, -.20, ez - .15 + i * .10))
        elif dirt:
            J(tube(bend([(ex + .16, -.04, ez + .20), (ex + .27, -.08, ez + .10), (ex + .16, -.17, ez + .06), (ex - .10, -.17, ez + .22), (-.30, -.13, .72)], radius=.08), .0195, 'steel', 18))
            J(tube([(-.28, -.13, .71), (-.33, -.135, .725), (-.62, -.15, .80), (-.66, -.15, .81)], [.024, .046, .046, .030], 'alloy', 28))
        else:
            for y in (-.075, -.025, .025, .075):
                J(tube(bend([(ex + .20, y, ez + .24), (ex + .28, y, ez + .18), (ex + .24, y * .9, ez - .12), (ex + .06, y * .5 - .02, ez - .20), (ex - .14, -.06, ez - .19)], radius=.08), .0175, 'steelwarm', 16))
            J(tube(bend([(ex - .10, -.06, ez - .19), (ex - .26, -.10, ez - .18), (ex - .33, -.17, ez - .06)], radius=.08), .026, 'steel', 18))
            e0, e1 = (ex - .33, -.17, ez - .06), (rx + .03, -.205, rr + .22 if naked else rr + .30)
            J(tube([add(e0, add(e1, e0, -1), t) for t in (0, .12, .16, .95, 1.0, .99)], [.028, .050, .055, .055, .044, .030], 'black' if sport else 'alloy', 30))
        # Chain
        y, big, small = rw / 2 + .012, 42, 16
        q0, q1 = (ex - .20, ez), (rx, rr)
        J(sprocket(big, y, .70, 'steel', 5), at=(rx, 0, rr)), J(sprocket(small, y, .40), at=(q0[0], 0, q0[1]))
        J(chain(belt(q1, pitch(big), q0, pitch(small)), y))
        J(tube(bend([(rx + .10, y, rr + .115), (ex - .24, y + .002, ez + .070)], radius=.02), .011, 'black', 8))

    # Tank, seat, side panels, tail
    if naked:
        J(loft([(-.24, .83, .070, .045, 2.6), (-.14, .845, .120, .085, 2.8), (.06, .870, .165, .115, 2.7), (.20, .875, .165, .110, 2.6), (.30, .855, .105, .080, 2.4), (.34, .84, .05, .04, 2.2)], 'paint', 44, 36, flat=.25))
        J(loft([(-.68, .860, .075, .035, 2.6), (-.52, .850, .120, .042, 2.8), (-.38, .815, .140, .040, 2.8), (-.20, .800, .115, .040, 2.8), (-.08, .815, .070, .030, 2.4)], 'saddle', 36, 34))
        J(loft([(-.84, .855, .028, .018, 2.4), (-.70, .825, .085, .040, 2.6), (-.45, .765, .130, .045, 2.8), (-.22, .735, .125, .040, 2.6)], 'paint', 36, 26))
        tail = (-.845, .845)
    elif cruiser:
        J(loft([(-.24, .755, .055, .035, 2.3), (-.12, .770, .110, .075, 2.5), (.10, .800, .150, .105, 2.5), (.26, .820, .125, .090, 2.4), (.36, .825, .050, .045, 2.2)], 'paint', 44, 36, flat=.35))
        J(lathe([(.034, 0), (.034, .010), (.028, .016), (0, .018)], 'chrome', 30, 'z'), at=(.12, .05, .895))
        J(loft([(-.50, .720, .150, .055, 2.6), (-.38, .670, .175, .050, 2.8), (-.24, .665, .140, .045, 2.8), (-.10, .705, .070, .035, 2.4)], 'saddle', 40, 34)), J(loft([(-.86, .775, .080, .030, 2.4), (-.72, .775, .120, .036, 2.6), (-.52, .745, .110, .032, 2.6)], 'saddle', 36, 24))
        guard((rx, 0, rr), rr + .025, rw / 2 + .034, .45, 2.95, 'paint', .016)
        for s in (-1, 1):
            J(tube(bend([(-.44, s * .125, .62), (-.70, s * .130, .715), (-.92, s * .125, .70)], radius=.1), .013, 'chrome', 12)), J(pad((.23, .10, .19), .03, 'black', n=5), at=(-.235, s * .085, .50)), J(panel([(-.375, .605), (-.115, .620), (-.095, .500), (-.125, .400), (-.335, .395), (-.375, .490)], .128, .024, 'paint', .035, [], [(-.350, .585), (-.130, .595), (-.145, .420)]), mirror=s < 0), J(lathe([(.030, -.002), (.030, .003), (.026, .005), (0, .006)], 'chrome', 32), at=(-.235, s * .152, .505), mirror=s < 0)
        tail = (rx - .33, .60)
    elif sport:
        J(loft([(-.22, .84, .080, .045, 2.6), (-.10, .85, .150, .095, 3), (.08, .875, .175, .120, 2.9), (.20, .875, .150, .110, 2.7), (.30, .855, .080, .070, 2.4)], 'paint', 44, 36, flat=.25))
        J(loft([(-.46, .835, .110, .028, 3), (-.32, .800, .140, .030, 3), (-.16, .795, .100, .030, 2.8)], 'saddle', 32, 24)), J(loft([(-.72, .955, .055, .022, 2.6), (-.56, .925, .085, .030, 2.8), (-.46, .895, .075, .030, 2.8)], 'saddle', 28, 18))
        J(loft([(-.86, .960, .020, .012, 2.3), (-.72, .925, .080, .042, 2.6), (-.50, .845, .125, .062, 2.8), (-.26, .765, .125, .050, 2.6)], 'paint', 40, 30))
        # Fairing: nose with a black mask and twin lamps, screen, and cut side panels
        J(loft([(.38, .885, .175, .115, 2.6), (.50, .890, .185, .120, 2.5), (.64, .865, .150, .092, 2.4), (.76, .825, .085, .050, 2.2), (.815, .800, .018, .012, 2)], 'paint', 48, 34))
        J(loft([(.340, .885, .10, .06, 3), (.392, .885, .160, .102, 2.8), (.398, .885, .155, .098, 2.8)], 'black', 36, 10))
        J(loft([(.255, 1.098, .080, .010, 2.4), (.36, 1.070, .118, .042, 2.3), (.50, 1.000, .130, .056, 2.2), (.64, .922, .085, .030, 2.1)], 'darkglass', 40, 26, flat=.5))
        for s in (-1, 1):
            J(loft([(.575, .850, .040, .036, 2.4), (.67, .842, .070, .044, 2.6), (.780, .812, .026, .018, 2.2)], 'gloss', 28, 20, y=s * .074))
            for x, y, z, r in ((.728, .082, .834, .026), (.692, .126, .842, .018)):
                J(lathe([(r + .006, -.03), (r + .005, .008), (r, .008), (r - .002, -.004)], 'chrome', 28, 'x'), at=(x, s * y, z)), J(lathe([(r - .001, .0), (r * .6, .009), (0, .012)], 'bulb', 28, 'x'), at=(x, s * y, z))
        fairing(m)
        for s in (-1, 1):                        # twin alloy spars instead of bare tubes
            J(loft([(-.30, .47, .012, .055, 5), (-.24, .56, .020, .070, 5), (-.05, .70, .022, .060, 5), (.15, .775, .022, .050, 5), (.32, .815, .015, .035, 4)], 'alloy', 28, 26, y=s * .125))
        J(loft([(-.34, .720, .090, .040, 3), (-.10, .765, .130, .050, 3), (.20, .790, .130, .055, 3), (.32, .800, .080, .040, 3)], 'black', 32, 20))
        tail = (-.855, .945)
    elif dirt:
        J(loft([(-.12, .875, .070, .040, 2.6), (.04, .885, .110, .085, 2.7), (.18, .880, .125, .100, 2.7), (.28, .860, .070, .065, 2.4)], 'paint', 40, 30, flat=.2))
        J(loft([(-.80, .945, .060, .022, 2.8), (-.50, .930, .085, .030, 2.8), (-.20, .915, .080, .030, 2.8), (.10, .960, .060, .026, 2.6), (.16, .970, .035, .018, 2.4)], 'saddle', 32, 34))
        J(loft([(-1.02, .950, .040, .010, 2.6), (-.85, .905, .085, .020, 2.8), (-.55, .860, .100, .030, 2.8), (-.36, .850, .060, .030, 2.6)], 'paint', 36, 28))
        for s in (-1, 1):
            J(panel([(-.06, .845), (.13, .900), (.30, .845), (.425, .700), (.405, .590), (.335, .570), (.20, .665), (.06, .760)], lambda x, z: .128 + .07 * min(max((x - .02) / .3, 0), 1), .018, 'paint', .035, [[(.03, .815), (.20, .800), (.375, .655)], [(.10, .775), (.22, .735), (.345, .610)]], [(-.015, .838), (.15, .868), (.395, .625)]), mirror=s < 0)
            J(panel([(-.665, .855), (-.40, .865), (-.150, .845), (-.130, .690), (-.20, .640), (-.40, .640), (-.55, .725)], .112, .018, 'white', .035, [[(-.60, .820), (-.40, .828), (-.18, .812)]], [(-.62, .840), (-.175, .675), (-.42, .665)]), mirror=s < 0)
        J(pad((.24, .20, .012), .005, 'alloy'), at=(ex, 0, ez - .205))
        tail = (-.95, .895)
    else:                                        # scooter body
        J(loft([(-.86, .60, .040, .05, 2.4), (-.76, .60, .130, .130, 2.7), (-.55, .575, .180, .175, 2.8), (-.34, .555, .165, .190, 2.8), (-.20, .53, .135, .190, 2.8), (-.15, .52, .095, .165, 2.5), (-.115, .51, .035, .10, 2.2)], 'paint', 48, 40))
        J(loft([(-.80, .765, .070, .025, 2.6), (-.66, .775, .125, .045, 2.8), (-.42, .765, .150, .045, 2.8), (-.22, .745, .110, .040, 2.7), (-.14, .73, .05, .025, 2.4)], 'saddle', 40, 34))
        J(loft([(-.24, .285, .150, .040, 4), (-.05, .275, .170, .035, 4), (.18, .275, .170, .035, 4), (.32, .290, .140, .045, 3.6)], 'paint', 40, 24)), J(pad((.36, .27, .012), .005, 'rubber'), at=(.03, 0, .315))
        for i in range(7):
            J(pad((.34, .012, .008), .003, 'rubber'), at=(.03, -.105 + .035 * i, .323))
        rows = []                                # leg shield
        for i in range(27):
            t = i / 26
            w = .175 + .055 * math.sin(math.pi * min(t * 1.15, 1)) - .10 * max(t - .72, 0) / .28
            x, z = .345 + .030 * math.sin(math.pi * t) - .06 * t, .27 + .66 * t
            rows.append([(x + .115 - .125 * (abs(j) / 12) ** 2.2, w * j / 12, z) for j in range(-12, 13)])
        s1 = Mesh()
        s1.grid(rows, 'paint', flip=True), s1.grid([[add(p, (-.016, 0, 0)) for p in r] for r in rows], 'trim')
        if sum(n[0] for n in s1.n[:len(rows) * 25]) < 0:
            s1.t, s1.n = [(p, r, q, k_) for p, q, r, k_ in s1.t], [tuple(-x for x in n) for n in s1.n]
        J(s1)
        edge = [r[-1] for r in rows] + [p for p in reversed(rows[-1])][1:-1] + [r[0] for r in reversed(rows)]
        J(tube([add(p, (-.008, 0, 0)) for p in edge], .011, 'chrome', 10))
        J(loft([(c[0] - .06, c[2] + .035, .075, .040, 2.6), (c[0] + .05, c[2] + .030, .120, .070, 2.6), (c[0] + .125, c[2] + .013, .082, .074, 2.1), (c[0] + .135, c[2] + .012, .070, .066, 2)], 'paint', 40, 26))
        p = (c[0] + .150, 0, c[2] + .012)
        J(lathe([(.074, -.03), (.076, .024), (.068, .032)], 'chrome', 44, 'x'), at=p), J(lathe([(.068, .030), (.045, .042), (0, .047)], 'lens', 40, 'x'), at=p), J(lathe([(.067, .024), (.04, .002), (0, -.010)], 'reflector', 40, 'x'), at=p), J(lathe([(.016, -.008), (.016, .016), (0, .020)], 'bulb', 20, 'x'), at=p)
        for s in (-1, 1):
            J(loft([(.36, .70, .012, .018, 2.4), (.41, .70, .028, .026, 2.4), (.445, .70, .010, .014, 2.4)], 'amber', 20, 14, y=s * .150)), J(loft([(-.83, .64, .010, .018, 2.4), (-.79, .64, .026, .026, 2.4), (-.74, .64, .010, .018, 2.4)], 'amber', 20, 14, y=s * .118))
        J(tube([add(foot, up, t) for t in (.27, .30, .38, .48, .58, .64, .66)], [.026, .040, .056, .060, .054, .040, .024], 'paint', 32))   # nose over the steering column
        J(tube([add(add(foot, up, .32 + .025 * i), fwd, .057 + .004 * math.sin(i / 10 * math.pi)) for i in range(11)], .006, 'chrome', 10))
        for s in (-1, 1):
            J(tube([(-.20 - .058 * i, s * (.128 + .056 * math.sin(math.pi * min((i + 1.2) / 9.5, 1)) ** .8), .565 + .004 * i) for i in range(10)], .0055, 'chrome', 10))
            for i in range(5):
                J(pad((.075, .010, .007), .003, 'black', n=2), at=(-.40 + .006 * i, s * (.171 - .0035 * i), .505 - .019 * i))
        # Engine and gearbox beside the rear wheel, silencer on the other side
        J(loft([(rx - .09, rr + .01, .025, .070, 2.8), (rx + .02, rr + .01, .040, .090, 2.8), (rx + .30, rr + .05, .040, .085, 2.8), (rx + .40, rr + .06, .025, .070, 2.6)], 'enginecase', 32, 28, y=rw / 2 + .055))
        for i in range(8):
            J(pad((.20, .008, .006), .002, 'enginecase', n=2), at=(rx + .18, rw / 2 + .096, rr + .015 + i * .011))
        J(tube([(rx + .30, -rw / 2 - .05, rr - .03), (rx + .20, -rw / 2 - .075, rr + .01), (rx + .16, -rw / 2 - .08, rr + .02), (rx - .16, -rw / 2 - .08, rr + .08), (rx - .18, -rw / 2 - .08, rr + .085)], [.016, .030, .050, .050, .034], 'black', 26))
        J(pad((.26, .006, .075), .003, 'steel'), at=(rx + .0, -rw / 2 - .133, rr + .05))
        both((rx, rw / 2 + .06, rr + .04), (rx + .03, rw / 2 + .04, rr + .30), .016, 'black')
        J(pad((.012, .30, .10), .004, 'black'), at=(.02, 0, .24))
        guard((rx, 0, rr), rr, rw / 2 + .018, .9, 2.9, 'black')
        J(tube(bend([(-.76, .10, .76), (-.90, .09, .79), (-.94, 0, .79), (-.90, -.09, .79), (-.76, -.10, .76)], radius=.05), .009, 'chrome', 12))
        tail = (-.862, .62)
    # Tail lamp, indicators and plate
    tx, tz = tail
    J(pad((.030, .115 if not scoot else .13, .036), .012, 'redlens', n=5), at=(tx, 0, tz)), J(pad((.020, .10, .024), .008, 'redin'), at=(tx + .006, 0, tz))
    if not dirt:
        low = (tx - .02, 0, tz - .20) if not scoot else (tx + .015, 0, tz - .13)
        J(tube(bend([(tx + .08, 0, tz - .03), (tx + .01, 0, tz - .09), add(low, (.012, 0, .02))], radius=.03), .014, 'black', 10))
        J(pad((.010, .190, .140), .004, 'black'), at=add(low, (.004, 0, -.02))), J(pad((.006, .180, .130), .003, 'plate'), at=add(low, (-.004, 0, -.02)))
        [J(letters(t, add(low, (-.0078, 0, d)), .044, -1)) for t, d in zip(number(id), (.008, -.048))]
        if not scoot:
            for s in (-1, 1):
                p = (tx + .04, s * .135, tz - .06)
                rod((tx + .05, 0, tz - .055), p, .006, 'black'), J(loft([(p[0] - .045, 0, .010, .010, 2.2), (p[0] - .01, 0, .020, .017, 2.4), (p[0] + .03, 0, .008, .008, 2.2)], 'amber', 16, 12, y=p[1]), at=(0, 0, p[2]))
    # Small things: tyre valves, fork reflectors, oil filler, level glass, linkage and cables
    if not scoot:
        for s in (-1, 1):
            if not dirt:
                J(pad((.040, .005, .022), .002, 'amber', n=3), at=add(add(add(foot, up, k['fork'] * .40), fwd, .004), (0, s * (gap + .029), 0)))
            J(tube([add(add(foot, up, k['fork'] * .46 + .012), (0, s * gap, 0)), add(add(foot, up, k['fork'] * .46 + .024), (0, s * gap, 0))], [.030, .026], 'rubber', 18))
        J(lathe([(.020, 0), (.020, .010), (.014, .014), (.014, .020), (0, .021)], 'black', 8), at=(ex + .165, .135, ez + .045)), J(lathe([(.017, 0), (.019, .004), (.015, .006)], 'alloy', 24), at=(ex - .035, .128, ez - .105)), J(lathe([(.015, .003), (0, .004)], 'gloss', 20), at=(ex - .035, .128, ez - .105))
        J(tube([(ex - .15, .150, ez - .10), (ex - .235, .150, ez - .015)], .0045, 'steel', 8)), J(tube([(ex - .235, .125, ez - .015), (ex - .235, .158, ez - .015)], .009, 'steel', 10))
        J(tube(bend([(ex + .15, .150, ez + .075), (ex + .28, .150, ez + .16), (.24, .10, .70), (.27, .06, .86)], radius=.07), .0042, 'black', 8))
        J(tube(bend([(ex - .10, -.150, ez - .10), (ex - .24, -.150, ez - .05), (rx + .12, -rw / 2 - .045, rr + .06), (rx + .06, -rw / 2 - .03, rr + .09)], radius=.06), .0045, 'black', 8))
        J(pad((.050, .035, .045), .010, 'alloy', n=4), at=(ex - .16, -.150, ez - .055)), J(pad((.028, .030, .050), .006, 'reflector', n=4), at=(ex - .30, -.115, ez + .16)), J(lathe([(.017, 0), (.017, .010), (0, .012)], 'black', 16, 'z'), at=(ex - .30, -.115, ez + .185))
        for j in range(4):
            J(tube([(ex + .02 + .035 * j, .149, ez + .100), (ex + .02 + .035 * j, .149, ez + .104)], .006, 'steel', 6))
        if dirt:                                 # kick starter
            J(tube(bend([(ex - .14, -.17, ez + .02), (ex - .15, -.215, ez + .06), (ex - .19, -.215, ez + .20), (ex - .19, -.29, ez + .21)], radius=.02), .009, 'steel', 10))
    # Side stand
    z = ez - .18 if not scoot else .25
    J(tube(bend([(-.10, .13, z), (-.16, .20, z * .55), (-.19, .265, .015)], radius=.04), .0105, 'black', 12)), J(pad((.055, .035, .010), .004, 'black'), at=(-.19, .272, .007))
    slim(m, 62000)
    slim(parts, 34000)
    copies = [('wheel_front', 'wheel_front', (fx, 0, fr), False), ('wheel_rear', 'wheel_rear', (rx, 0, rr), False)]
    return m.join(parts), {'wheel_front': (0, 0, 0), 'wheel_rear': (0, 0, 0)}, copies


if __name__ == '__main__':
    from finish import write
    for id in sys.argv[1:] or KINDS:
        k = KINDS[id]
        body, pivots, wheels = motorcycle(id)
        write(body, id, k['title'], ['vehicle', *k['tags']], pivots, wheels, k['colours'])
