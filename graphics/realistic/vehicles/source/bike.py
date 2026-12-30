"""Bicycles: tube frames, spoked wheels and a full chain drive."""
import math

from slim import slim
from surf import Mesh, add, bend, circle, lathe, outline, pad, tube, unit


def bike_wheel(r=.340, width=.034, spokes=32, hub=.018, knobs=0, rear=False):
    """Wheel about the y axis: tyre, box rim, crossed spokes with nipples, hub and valve."""
    w = width / 2
    c, n = r - w, 22
    tread = [(c + w * math.cos(q), w * math.sin(q)) for q in
             (-math.pi * .80 + math.pi * 1.6 * i / n for i in range(n + 1))]

    def grip(q, rr, y):
        if rr < r - w * .55:
            return 0.
        if knobs:
            s = (q * knobs / 2 / math.pi + (.5 if abs(y) > w * .35 else 0)) % 1
            return .0035 if s < .55 else 0.
        return -.0007 if (q * 150 / 2 / math.pi + abs(y) / w * 2) % 1 < .25 else 0.
    m = lathe(tread, 'rubber', (knobs * 6 if knobs else 96), ripple=grip if knobs else None)
    ri = c - w * .75
    b = w * .78
    m.join(lathe([(ri - .017, -.004), (ri - .012, -b * .85), (ri + .004, -b), (ri + .008, -b), (ri + .008, b),
                  (ri + .004, b), (ri - .012, b * .85), (ri - .017, .004), (ri - .017, -.004)], 'rimblack', 96))
    fl = .034 if not rear else .032
    for i in range(spokes):
        side = 1 if i % 2 else -1
        lead = 1 if (i // 2) % 2 else -1
        q = 2 * math.pi * i / spokes
        h = q + lead * 1.18
        fr = .024
        a = (fr * math.cos(h), side * (fl - .0015), fr * math.sin(h))
        e = ((ri - .016) * math.cos(q), side * .002, (ri - .016) * math.sin(q))
        m.join(tube([a, e], .0010, 'steel', 4, caps=False))
        d = unit(add(a, e, -1))
        m.join(tube([e, add(e, d, .013)], .0021, 'steel', 5))
    m.join(lathe([(.0, -.050), (.009, -.050), (.011, -.044), (.011, -fl - .003), (.0285, -fl - .0015), (.0285, -fl + .0015),
                  (hub, -fl + .006), (hub * .8, 0), (hub, fl - .006), (.0285, fl - .0015), (.0285, fl + .0015), (.011, fl + .003),
                  (.011, .044), (.009, .050), (0, .050)], 'alloy', 48))
    q = math.pi / spokes
    m.join(tube([((ri - .017) * math.cos(q), 0, (ri - .017) * math.sin(q)), ((ri - .055) * math.cos(q), 0, (ri - .055) * math.sin(q))],
                [.0032, .0026], 'black', 8))
    return m


def rotor(r=.08):
    """Vented brake disc: a flat ring with slots, on six arms."""
    m = Mesh()
    rows = [[(k * math.cos(q), 0., k * math.sin(q)) for q in (2 * math.pi * (i % 180) / 180 for i in range(181))]
            for k in (.020 + (r - .020) * j / 14 for j in range(15))]
    m.grid(rows, 'disc', flip=True)
    for i in range(6):
        t = 2 * math.pi * i / 6
        pts = [(k * math.cos(q + t), k * math.sin(q + t)) for k, q in
               [(r - .017, .40 - .8 * j / 6) for j in range(7)] + [(.029, -.25), (.029, .25)]]
        m.cut(outline(pts, (0, 2), .004), inside='drop', mats=('disc',))
    for i in range(36):
        t, k = 2 * math.pi * i / 36, r - .0065 - (i % 3 - 1) * .0032
        m.cut(circle(k * math.cos(t), k * math.sin(t), .0021), inside='drop', mats=('disc',))
    m.lip(('disc',), .0018, .0003, steps=1)
    return m


def sprocket(teeth, y=0., hole=.62, mat='steel', arms=0):
    """Toothed ring of half-inch pitch, centred on the axle."""
    r = .0127 / 2 / math.sin(math.pi / teeth)
    n = teeth * 8
    tooth = [0, .0, -.0030, -.0046, -.0046, -.0030, 0, .0026]
    out = [((r + .0008 + tooth[i % 8]) * math.cos(2 * math.pi * i / n), (r + .0008 + tooth[i % 8]) * math.sin(2 * math.pi * i / n))
           for i in range(n)]
    m, k, h = Mesh(), r * hole, .0011
    ring = [(k * math.cos(2 * math.pi * i / n), k * math.sin(2 * math.pi * i / n)) for i in range(n)]
    for s in (1, -1):
        rows = [[(p[0], y + s * h, p[1]) for p in loop + loop[:1]] for loop in (ring, out)]
        m.grid(rows, mat, flip=s > 0)
    m.grid([[(p[0], y + s * h, p[1]) for p in out + out[:1]] for s in (-1, 1)], mat, flip=True)
    m.grid([[(p[0], y + s * h, p[1]) for p in ring + ring[:1]] for s in (1, -1)], mat, flip=True)
    for i in range(arms):
        q = 2 * math.pi * i / arms + .3
        m.join(tube([(0, y, 0), ((k + .004) * math.cos(q), y, (k + .004) * math.sin(q))], [.011, .006], mat, 8))
    return m


def belt(a, ra, b, rb):
    """Loop of points round two circles in x, z, starting along the top run."""
    dx, dz = b[0] - a[0], b[1] - a[1]
    d, base = math.hypot(dx, dz), math.atan2(dz, dx)
    off = math.acos((ra - rb) / d)
    pts = []
    for c, r, s, e in ((b, rb, base + off, base - off), (a, ra, base - off, base + off - 2 * math.pi)):
        n = 24
        pts += [(c[0] + r * math.cos(s + (e - s) * i / n), c[1] + r * math.sin(s + (e - s) * i / n)) for i in range(n + 1)]
    return pts


def chain(loop, y=0., mat='chain'):
    """Roller chain laid along a closed loop: plates, rollers and pins at half-inch pitch."""
    seg = [math.dist(p, q) for p, q in zip(loop, loop[1:] + loop[:1])]
    total = sum(seg)
    n = round(total / .0127 / 2) * 2
    pts, i, run = [], 0, 0.
    for k in range(n):
        s = total * k / n
        while run + seg[i] < s:
            run += seg[i]
            i += 1
        t = (s - run) / seg[i]
        p, q = loop[i], loop[(i + 1) % len(loop)]
        pts.append((p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t))
    m = Mesh()
    shape = [(math.cos(q), math.sin(q)) for q in (2 * math.pi * j / 10 for j in range(10))]
    for k in range(n):
        p, q = pts[k], pts[(k + 1) % n]
        d = (q[0] - p[0], q[1] - p[1])
        ln = math.hypot(*d)
        u = (d[0] / ln, d[1] / ln)
        w = .0026 if k % 2 else .0036
        poly = []
        for cx, cz in shape:
            along = (ln if cx > 0 else 0.) + cx * .0038
            pinch = .0040
            poly.append((p[0] + u[0] * along - u[1] * cz * pinch, p[1] + u[1] * along + u[0] * cz * pinch))
        for s in (1, -1):
            a, b = y + s * w, y + s * (w - .0009)
            loop3 = [(x, a, z) for x, z in poly]
            mid = ((p[0] + q[0]) / 2, a, (p[1] + q[1]) / 2)
            m.grid([[mid] * 11, loop3 + loop3[:1]], mat, flip=s > 0)
            m.grid([loop3 + loop3[:1], [(x, b, z) for x, z in poly + poly[:1]]], mat, flip=s > 0)
        m.join(tube([(p[0], y - .0042, p[1]), (p[0], y + .0042, p[1])], .0017, mat, 6))
        m.join(tube([(p[0], y - .0024, p[1]), (p[0], y + .0024, p[1])], .0036, mat, 8, caps=False))
    return m


def saddle(length=.270, wide=.145, mat='saddle'):
    """Padded saddle with its nose towards +x, on two rails."""
    m, rows = Mesh(), []
    for i in range(41):
        t = i / 40
        x = length * (.5 - t)
        half = .018 + (wide / 2 - .018) * (3 * max(t - .28, 0) ** 2 / .52 - 2 * max(t - .28, 0) ** 3 / .37 if t < .98 else 1)
        half = min(half, wide / 2) * math.sqrt(max(1 - (2 * t - 1) ** 14, .02))
        top = .006 * math.cos(math.pi * 2 * t) + .010 * t
        row = []
        for j in range(25):
            q = math.pi * (j / 24) * 1.24 - math.pi * .12
            y, z = math.cos(q), math.sin(q)
            groove = -.006 * math.exp(-(half * y / .010) ** 2) * (1 if .12 < t < .9 else 0)
            row.append((x, half * y, top + (.030 if z > 0 else .045) * math.copysign(abs(z) ** .7, z) + groove - .02))
        rows.append(row)
    m.grid(rows, mat)
    if sum(n[2] for n in m.n) < 0:
        m.n = [tuple(-x for x in n) for n in m.n]
        m.t = [(a, c, b, k) for a, b, c, k in m.t]
    nose = rows[0]
    m.grid([nose, [(p[0] + .004, p[1] * .9, p[2] * .9 - .001) for p in nose], [(length / 2 + .006, p[1] * .55, p[2] * .6 - .008) for p in nose], [(length / 2 + .008, 0, -.012)] * len(nose)], mat, flip=False)
    under = [[(p[0], p[1] * k, -.034) for p in (r[0], r[-1])] for r in rows for k in (.97,)]
    m.grid(under, 'black', flip=True)
    for s in (-1, 1):
        m.join(tube(bend([(length * .40, s * .008, -.022), (length * .22, s * .020, -.050), (-length * .16, s * .022, -.050),
                          (-length * .40, s * .035, -.024)], radius=.04), .0035, 'steel', 10))
    return m


def city():
    """Diamond-frame city bicycle with disc brakes, mudguards and one sprocket."""
    r, m = .345, Mesh()
    rear, front, bb = (-.440, 0, r), (.630, 0, r), (0, 0, r - .068)
    a = math.radians(72.5)
    up = (-math.cos(a), 0, math.sin(a))
    seat_top, sp = add(bb, up, .50), add(bb, up, .76)
    fork = (-math.cos(math.radians(71)), 0, math.sin(math.radians(71)))
    crown = add(add(front, fork, .395), (.045 * fork[2], 0, .045 * -fork[0]), -1)
    head = add(crown, fork, .145)
    P = 'paint'

    def bar(p, q, r0, r1=None, mat=P, seg=20, oval=0.):
        n = 14
        r1 = r1 or r0
        t = tube([add(p, add(q, p, -1), i / n) for i in range(n + 1)], [r0 + (r1 - r0) * i / n for i in range(n + 1)], mat, seg)
        m.join(t)
    bar(add(crown, fork, .012), add(head, fork, -.012), .0215)
    for p in (add(crown, fork, .004), add(head, fork, -.004)):
        bar(add(p, fork, -.006), add(p, fork, .006), .0235, mat='black')
    bar(add(head, fork, -.040), add(seat_top, up, -.030), .0165)
    bar(add(crown, fork, .040), bb, .0205)
    bar(bb, seat_top, .0165)
    # Weld beads, which show where tubes meet
    for p, d, k in ((add(head, fork, -.040), add(seat_top, head, -1), .0165), (add(crown, fork, .040), add(bb, crown, -1), .0205),
                    (seat_top, up, .0165)):
        d = unit(d)
        c = add(p, d, .0255 if k != .0165 or p is not seat_top else -.004)
        side = unit((-d[2], 0, d[0]))
        ring = [add(add(c, side, (k + .0006) * math.cos(q)), (0, 1, 0), (k + .0006) * math.sin(q)) for q in (2 * math.pi * i / 40 for i in range(40))]
        m.join(tube(ring, [.0022 + .0005 * (i % 2) for i in range(40)], P if p is not seat_top else 'black', 6, closed=True))
    m.join(lathe([(.0, -.036), (.017, -.036), (.0215, -.034), (.0215, .034), (.017, .036), (0, .036)], P, 40), at=bb)
    for s in (-1, 1):
        m.join(tube(bend([(-.018, s * .022, bb[2]), (-.120, s * .034, bb[2] + .004), (-.30, s * .062, r - .006), (rear[0] - .004, s * .066, r)], radius=.10),
                    .0095, P, 14))
        m.join(tube(bend([add(add(seat_top, up, -.035), (0, s * .012, 0)), add(add(seat_top, up, -.075), (-.05, s * .040, -.03)), (rear[0], s * .066, r + .012)], radius=.12),
                    .0075, P, 14))
        m.join(pad((.036, .006, .034), .003, P), at=(rear[0], s * .066, r + .002))
        m.join(tube(bend([add(crown, (0, s * .010, 0)), add(crown, add((0, s * .054, 0), fork, -.012)), add(add(front, fork, .15), (.012, s * .055, 0)), (front[0], s * .055, r)], radius=.06),
                    .0125, P, 16))
        m.join(pad((.028, .006, .030), .003, P), at=(front[0], s * .055, r))
        for x in (rear[0], front[0]):
            m.join(lathe([(.0095, 0), (.0095, .006), (.006, .009), (0, .009)], 'steel', 6), at=(x, s * (.069 if x < 0 else .058), r), mirror=s < 0)
    # Seat post, clamp and saddle
    bar(add(seat_top, up, -.02), sp, .0136, mat='black')
    bar(add(seat_top, up, -.004), add(seat_top, up, .012), .0195, mat='alloy')
    m.join(pad((.045, .044, .020), .006, 'alloy'), at=add(sp, (0, 0, .004)))
    m.join(saddle(), at=add(sp, (.012, 0, .058)))
    # Steerer spacers, stem, handlebar, grips, levers and bell
    bar(head, add(head, fork, .034), .0175, mat='black')
    st = add(head, fork, .020)
    grip = add(st, (.075, 0, .038))
    bar(st, grip, .0165, .0150, 'black')
    bar(add(st, fork, -.018), add(st, fork, .018), .0190, mat='black')
    bars = bend([add(grip, (-.075, -.315, .030)), add(grip, (-.010, -.16, .022)), add(grip, (0, -.05, 0)), grip,
                 add(grip, (0, .05, 0)), add(grip, (-.010, .16, .022)), add(grip, (-.075, .315, .030))], radius=.06)
    m.join(tube(bars, .0111, 'black', 16))
    for s in (-1, 1):
        g0, g1 = add(grip, (-.0752, s * .3155, .030)), add(grip, (-.0265, s * .200, .0244))
        n = 60
        m.join(tube([add(g0, add(g1, g0, -1), i / n) for i in range(n + 1)], [.0165 - (.0012 if i % 3 == 0 else 0) + (.002 if i in (0, n) else 0) for i in range(n + 1)],
                    'grip', 18))
        c = add(grip, (-.018, s * .178, .0235))
        m.join(tube([add(c, (0, -s * .008, 0)), add(c, (0, s * .010, 0))], .0165, 'black', 18))
        m.join(tube(bend([add(c, (.012, 0, -.006)), add(c, (.040, s * .012, -.014)), add(c, (.030, s * .070, -.022)), add(c, (-.006, s * .122, -.020))], radius=.02),
                    .0052, 'alloy', 10))
        hose = [add(c, (.030, -s * .004, -.008)), add(c, (.085, -s * .07, -.02)), add(crown, (.055, s * .03, .12))]
        hose += [add(add(front, fork, .25), (.022, .050, 0)), add(front, (.004, .067, .10))] if s > 0 else [add(crown, (-.05, -.03, .02)), add(bb, (.05, -.03, .05)), (-.12, .044, bb[2] + .020), (-.30, .070, r + .020), (rear[0] + .034, .052, r + .078)]
        m.join(tube(bend(hose, radius=.08), .0025, 'black', 8))
    m.join(lathe([(.021, -.004), (.021, .004), (.017, .012), (.008, .0165), (0, .017)], 'chrome', 36, 'z'), at=add(grip, (.002, .085, .026)))
    # Wheels, rotors, calipers and mudguards
    w = bike_wheel(r, .040)
    parts = Mesh().join(Mesh().join(w).part('wheel_front')).join(Mesh().join(bike_wheel(r, .040, rear=True)).part('wheel_rear'))
    for x, y in ((front[0], .046), (rear[0], .046)):
        m.join(rotor(), at=(x, y, r)).join(rotor(), at=(x, y - .0018, r), mirror=True)
        m.join(pad((.050, .030, .034), .007, 'black'), at=(x + (-.052 if x > 0 else .010), y + .004, r + (.052 if x > 0 else .078)))
    for x, s0, s1 in ((rear[0], -.12, math.pi * .98), (front[0], math.pi * .22, math.pi * 1.08)):
        rows = []
        for i in range(61):
            q = s0 + (s1 - s0) * i / 60
            row = []
            for j in range(-6, 7):
                k = j / 6 * 1.25
                rr = r + .010 + .012 * math.cos(k)
                row.append((x + rr * math.cos(q), .027 * math.sin(k), r + rr * math.sin(q)))
            rows.append(row)
        m.grid(rows, 'guard')
        m.grid([[add(p, (p[0] - x, 0, p[2] - r), -.004) for p in row] for row in rows], 'guard', flip=True)
        q = s1 - .35 if x < 0 else s1 - .25
        for s in (-1, 1):
            m.join(tube([(x, s * (.072 if x < 0 else .062), r), (x + (r + .02) * math.cos(q), s * .026, r + (r + .02) * math.sin(q))], .0018, 'steel', 6))
    # Drive on the right-hand side
    y, big, small = -.046, 44, 18
    m.join(sprocket(big, y, .74, 'black', 5), at=(bb[0], 0, bb[2])).join(sprocket(small, y, .45), at=(rear[0], 0, r))
    rb, rs = .0127 / 2 / math.sin(math.pi / big), .0127 / 2 / math.sin(math.pi / small)
    m.join(chain(belt((rear[0], r), rs, (bb[0], bb[2]), rb), y))
    q = -.55
    for s in (-1, 1):
        d = (s * math.cos(q), 0, s * math.sin(q))
        c0, c1 = add(bb, (0, -s * .056, 0)), add(add(bb, (0, -s * .066, 0)), d, .170)
        bar(add(c0, d, -.014), add(c1, d, .010), .0135, .0100, 'alloy', 16)
        m.join(tube([add(c0, (0, s * .03, 0)), add(c0, (0, -s * .012, 0))], .0150, 'alloy', 24))
        pd = add(c1, (0, -s * .058, 0))
        m.join(tube([add(c1, (0, -s * .004, 0)), add(pd, (0, -s * .046, 0))], .0068, 'steel', 12))
        for f in (-1, 1):
            m.join(pad((.014, .088, .022), .004, 'black'), at=add(pd, (f * .040, 0, 0)))
            m.join(pad((.082, .010, .018), .004, 'black'), at=add(pd, (0, f * .040, 0)))
            m.join(pad((.004, .040, .010), .0015, 'amber'), at=add(pd, (f * .0475, 0, 0)))
    # Lamps and kickstand
    m.join(lathe([(.012, -.030), (.019, -.018), (.0225, .006), (.0225, .014), (.020, .016)], 'black', 32, 'x'), at=add(crown, (.060, 0, .050)))
    m.join(lathe([(.0205, .014), (.016, .017), (0, .019)], 'bulb', 32, 'x'), at=add(crown, (.060, 0, .050)))
    bar(add(crown, (.0, 0, .045)), add(crown, (.036, 0, .048)), .005, mat='black', seg=10)
    m.join(pad((.022, .050, .034), .008, 'redlens'), at=(rear[0] - .262, 0, r + .262))
    m.join(tube(bend([(-.055, .030, bb[2] - .006), (-.075, .060, bb[2] - .03), (-.150, .150, .012)], radius=.03), .0085, 'alloy', 12))
    m.join(pad((.034, .026, .014), .005, 'black'), at=(-.152, .152, .008))
    slim(m, 48000)
    slim(parts, 30000)
    copies = [('wheel_front', 'wheel_front', front, False), ('wheel_rear', 'wheel_rear', rear, False)]
    return m.join(parts), {'wheel_front': (0, 0, 0), 'wheel_rear': (0, 0, 0)}, copies


if __name__ == '__main__':
    from finish import write
    body, pivots, wheels = city()
    write(body, 'city-bicycle', 'City bicycle', ['bicycle', 'bike', 'commuter', 'cycle', 'vehicle'], pivots, wheels)
