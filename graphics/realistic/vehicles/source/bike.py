"""Bicycles: tube frames, spoked wheels and a full chain drive."""
import math

from slim import slim
from surf import Mesh, add, bend, circle, lathe, outline, pad, smooth, tube, unit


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
    for i in range(45):
        t = .5 - .5 * math.cos(math.pi * i / 44)
        x = length * (.5 - t)
        f = math.sqrt(max(1 - max((.13 - t) / .13, (t - .86) / .14, 0) ** 2, 0))       # rounded nose and tail
        half = (.021 + (wide / 2 - .021) * smooth(.26, .80, t)) * max(f, .004)
        top = .012 * smooth(.45, 1, t) + .003 * math.cos(6 * t) - .013 * (1 - f)
        skirt = (.040 - .010 * smooth(.35, .8, t)) * (.30 + .70 * f)
        row = []
        for j in range(29):
            q = math.pi * (j / 28) * 1.20 - math.pi * .10
            y, z = math.cos(q), math.sin(q)
            groove = -.005 * math.exp(-(half * y / .009) ** 2) * smooth(.15, .3, t) * smooth(.92, .8, t)
            row.append((x, half * math.copysign(abs(y) ** .8, y), top + (.020 * z ** .75 if z > 0 else -skirt * abs(z) ** .5) + groove - .010))
        rows.append(row)
    m.grid(rows, mat)
    if sum(n[2] for n in m.n) < 0:
        m.n = [tuple(-x for x in n) for n in m.n]
        m.t = [(a, c, b, k) for a, b, c, k in m.t]
    for j in (4, 24):                             # piping where the top meets the sides
        m.join(tube([(r[j][0], r[j][1] * 1.01, r[j][2]) for r in rows[1:-1]], .0014, 'black', 6))
    under = [[(p[0], p[1] * k, p[2] + .007) for p in (r[0], r[-1])] for r in rows[3:-3] for k in (.90,)]
    m.grid(under, 'black', flip=True)
    for s in (-1, 1):
        m.join(tube(bend([(length * .40, s * .008, -.022), (length * .22, s * .020, -.050), (-length * .16, s * .022, -.050),
                          (-length * .40, s * .035, -.024)], radius=.04), .0035, 'steel', 10))
    return m


def wrap(circles):
    """Chain path round circles in x, z: each is (centre, radius, +1 anticlockwise or -1 clockwise)."""
    ends = []
    for (c0, r0, s0), (c1, r1, s1) in zip(circles, circles[1:] + circles[:1]):
        d = (c1[0] - c0[0], c1[1] - c0[1])
        ln = math.hypot(*d)
        k = (s1 * r1 - s0 * r0) / ln
        h = math.sqrt(1 - k * k)
        u = (d[0] / ln, d[1] / ln)
        n = (-h * u[1] + k * u[0], h * u[0] + k * u[1])
        ends.append(((c0[0] - s0 * r0 * n[0], c0[1] - s0 * r0 * n[1]), (c1[0] - s1 * r1 * n[0], c1[1] - s1 * r1 * n[1])))
    pts = []
    for i, (c, r, s) in enumerate(circles):
        a, b = ends[i - 1][1], ends[i][0]
        q0, q1 = math.atan2(a[1] - c[1], a[0] - c[0]), math.atan2(b[1] - c[1], b[0] - c[0])
        turn = (q1 - q0) * s % (2 * math.pi) * s
        k = max(int(abs(turn) / .13), 2)
        pts += [(c[0] + r * math.cos(q0 + turn * j / k), c[1] + r * math.sin(q0 + turn * j / k)) for j in range(k + 1)]
    return pts


def pitch(teeth):
    return .0127 / 2 / math.sin(math.pi / teeth)


CITY = dict(
    title='City bicycle', tags=['bicycle', 'bike', 'commuter', 'cycle'],
    r=.345, tyre=.040, knobs=0, spokes=32, rear=-.440, front=.630, drop=.068, seat_angle=72.5, head_angle=71, rake=.045,
    seat_tube=.50, saddle_at=.76, fork=.395, head=.145, tubes=(.0165, .0205, .0165), frame='diamond', forks='rigid', brakes='disc',
    bars='swept', stem=(.075, .038), spacer=.034, guards=True, lamps=True, stand=True, rack=False, basket=False, bottle=False,
    ring=44, cogs=(18,), crank=.170, saddle=(.270, .145), flat_pedals=True, stabilisers=False, battery=False, second=0., wheel_mat='rimblack',
    limit=(60000, 34000), colours=None)


def bicycle(**spec):
    """Build a bicycle from its geometry. The drive is on the right-hand side."""
    s = {**CITY, **spec}
    r, m, P = s['r'], Mesh(), 'paint'
    rear, front, bb = (s['rear'], 0, r), (s['front'], 0, r), (0, 0, r - s['drop'])
    a, h = math.radians(s['seat_angle']), math.radians(s['head_angle'])
    up, fork = (-math.cos(a), 0, math.sin(a)), (-math.cos(h), 0, math.sin(h))
    seat_top, sp = add(bb, up, s['seat_tube']), add(bb, up, s['saddle_at'])
    crown = add(add(front, fork, s['fork']), (s['rake'] * fork[2], 0, -s['rake'] * fork[0]), -1)
    head = add(crown, fork, s['head'])
    t0, t1, t2 = s['tubes']
    sus = s['forks'] == 'suspension'
    fat = max(s['tyre'] / 2 + .012, .030)

    def bar(p, q, r0, r1=None, mat=P, seg=28, n=5):
        r1 = r1 or r0
        m.join(tube([add(p, add(q, p, -1), i / n) for i in range(n + 1)], [r0 + (r1 - r0) * i / n for i in range(n + 1)], mat, seg))

    def bead(p, d, k):
        """Weld bead where a tube meets another."""
        d = unit(d)
        c, side = add(p, d, t1 + .005), unit((-d[2], 0, d[0]))
        ring = [add(add(c, side, (k + .0006) * math.cos(q)), (0, 1, 0), (k + .0006) * math.sin(q)) for q in (2 * math.pi * i / 40 for i in range(40))]
        m.join(tube(ring, [.0022 + .0005 * (i % 2) for i in range(40)], P, 6, closed=True))
    bar(add(crown, fork, .012), add(head, fork, -.012), t1 + .001)
    for p in (add(crown, fork, .004), add(head, fork, -.004)):
        bar(add(p, fork, -.006), add(p, fork, .006), t1 + .003, mat='black')
    low = add(crown, fork, min(.040, s['head'] * .3))
    stoker = add(bb, (-s['second'], 0, 0)) if s['second'] else None
    if stoker:                                   # tandem: the back rider sits behind the first frame
        rear = (rear[0] - s['second'], 0, r)
        bar(bb, stoker, t1 + .004)
    hub_bb = stoker or bb
    rear_top = add(stoker, up, s['seat_tube'] * .90) if stoker else seat_top
    if s['frame'] == 'diamond':
        high = add(head, fork, -min(.040, s['head'] * .3))
        bar(high, add(seat_top, up, -.030), t0)
        bar(low, bb, t1)
        for u, v, k in ((.40, .425, .0006), (.435, .443, .0006), (.62, .628, .0006), (.638, .663, .0006)):      # painted bands
            d = add(bb, low, -1)
            bar(add(low, d, u), add(low, d, v), t1 + k, mat='white', n=1)
        bead(high, add(seat_top, head, -1), t0)
        bead(low, add(bb, crown, -1), t1)
        if stoker:
            bar(add(seat_top, up, -.030), add(rear_top, up, -.030), t0)
            bar(low, stoker, t0 * .9)
    elif s['frame'] == 'step':
        path = bend([low, add(bb, (.17, 0, .06)), add(bb, (.02, 0, .01))], radius=.16)
        m.join(tube(path, t1 + .004, P, 20))
        path = bend([add(head, fork, -.05), add(bb, (.17, 0, .19)), add(bb, up, .17)], radius=.18)
        m.join(tube(path, t0, P, 18))
    else:                                        # one big beam with a hinge, for folding bikes
        mid = add(bb, (.02, 0, .10))
        m.join(tube(bend([add(low, fork, .03), ((low[0] + mid[0]) / 2, 0, (low[2] + mid[2]) / 2 - .01), mid], radius=.1), t1 + .008, P, 24))
        c = ((low[0] + mid[0]) / 2, 0, (low[2] + mid[2]) / 2 - .008)
        m.join(pad((.030, 2 * t1 + .030, 2 * t1 + .034), .008, 'black'), at=c)
        m.join(tube(bend([add(c, (.0, t1 + .018, .02)), add(c, (.05, t1 + .024, .015)), add(c, (.10, t1 + .018, .012))], radius=.02), .005, 'alloy', 10))
        bar(mid, add(rear_top, up, -.12), t0)
    bar(bb, seat_top, t2)
    if stoker:
        bar(stoker, rear_top, t2)
    for c in ([bb, stoker] if stoker else [bb]):
        m.join(lathe([(.0, -.036), (.017, -.036), (.0215, -.034), (.0215, .034), (.017, .036), (0, .036)], P, 40), at=c)
    if sus:
        slim_ = .016
        bar(add(crown, fork, -.012), add(crown, fork, .012), .024, mat='black')
        m.join(pad((.050, 2 * fat + .105, .034), .014, 'black'), at=add(crown, fork, -.018))
    for e in (-1, 1):
        x = rear[0]
        m.join(tube(bend([(hub_bb[0] - .018, e * .022, bb[2]), (hub_bb[0] - .085 - r * .1, e * (fat + .006), bb[2] + .004), (x * .62 + hub_bb[0] * .38, e * (fat + .026), r - .006), (x - .004, e * .066, r)], radius=.10),
                    t0 * .57, P, 14))
        m.join(tube(bend([add(add(rear_top, up, -.035 if s['frame'] == 'diamond' else -.12), (0, e * .012, 0)), add(add(rear_top, up, -.075 if s['frame'] == 'diamond' else -.15), (-.05, e * (fat + .010), -.03)), (x, e * .066, r + .012)], radius=.12),
                    t0 * .46, P, 14))
        m.join(pad((.036, .006, .034), .003, P), at=(x, e * .066, r + .002))
        if sus:
            y = fat + .030
            top_, axle = add(crown, (0, e * y, 0)), (front[0], e * y, r)
            leg = add(add(axle, (-s['rake'] * fork[2], 0, s['rake'] * fork[0])), fork, .0)
            mid = add(leg, fork, s['fork'] * .56)
            bar(add(top_, fork, .004), mid, slim_, mat='chrome', seg=24)
            bar(add(mid, fork, .008), add(leg, fork, -.02), .0215, .0195, P, 24)
            bar(add(mid, fork, .012), add(mid, fork, -.002), .0232, mat='black', seg=24)
            m.join(pad((.050, .012, .050), .006, P), at=add(axle, (-.012, 0, 0)))
            if e > 0:
                arch = [add(add(leg, fork, s['fork'] * .53), (.012 + .022 * math.sin(math.pi * i / 12), 0, 0)) for i in range(13)]
                m.join(tube([(p[0], y * math.cos(math.pi * i / 12), p[2] + .055 * math.sin(math.pi * i / 12)) for i, p in enumerate(arch)], .010, P, 12))
        else:
            m.join(tube(bend([add(crown, (0, e * .010, 0)), add(crown, add((0, e * (fat + .022), 0), fork, -.012)), add(add(front, fork, s['fork'] * .38), (.012, e * .055, 0)), (front[0], e * .055, r)], radius=.06),
                        .0125 if t1 > .018 else .0115, P, 16))
        m.join(pad((.028, .006, .030), .003, P), at=(front[0], e * .055, r))
        for x in (rear[0], front[0]):
            m.join(lathe([(.0095, 0), (.0095, .006), (.006, .009), (0, .009)], 'steel', 6), at=(x, e * (.069 if x < 0 else .058), r), mirror=e < 0)
    # Seat posts and saddles
    for base in ([0, s['second']] if stoker else [0]):
        st_, sp_ = (seat_top, sp) if not base else (rear_top, add(sp, (-base, 0, -.03)))
        bar(add(st_, up, -.02), sp_, .0136 if s['frame'] != 'fold' else .0165, mat='black' if s['frame'] != 'fold' else 'alloy')
        bar(add(st_, up, -.004), add(st_, up, .012), t2 + .003, mat='alloy')
        m.join(tube(bend([add(st_, (-.02, .006, .004)), add(st_, (-.03, .030, .002)), add(st_, (.02, .034, .0))], radius=.02), .0034, 'alloy', 8))
        m.join(pad((.045, .044, .020), .006, 'alloy'), at=add(sp_, (0, 0, .004)))
        m.join(saddle(*s['saddle']), at=add(sp_, (.012, 0, .058)))
    # Steerer, stem and handlebar
    bar(head, add(head, fork, s['spacer']), .0175 if s['frame'] != 'fold' else .019, mat='black')
    st = add(head, fork, s['spacer'] - .014)
    grip = add(st, (s['stem'][0], 0, s['stem'][1]))
    bar(st, grip, .0165, .0150, 'black')
    bar(add(st, fork, -.018), add(st, fork, .018), .0190, mat='black')
    B = s['bars']
    half = dict(swept=[(0, .05, 0), (-.010, .16, .022), (-.075, .315, .030)], flat=[(0, .06, 0), (-.012, .20, .010), (-.040, .370, .014)],
                high=[(0, .05, 0), (.010, .10, .10), (-.045, .22, .125), (-.120, .300, .115)],
                bmx=[(0, .05, 0), (.004, .175, .185), (-.018, .235, .200), (-.050, .355, .212)],
                drop=[(0, .06, 0), (.0, .195, .0), (.078, .205, -.006), (.088, .212, -.080), (.030, .218, -.132), (-.055, .222, -.140)],
                stoker=None)[B]
    full = [add(grip, (x, -y, z)) for x, y, z in reversed(half)] + [grip] + [add(grip, p) for p in half]
    m.join(tube(bend(full, radius=.06 if B != 'drop' else .055), .0111, 'black' if B != 'bmx' else 'chrome', 16))
    if B == 'bmx':
        bar(add(grip, (.003, -.135, .135)), add(grip, (.003, .135, .135)), .008, mat='chrome')
    if stoker:
        g2 = add(sp, (-.02, 0, -.10))
        bar(add(g2, (.02, 0, 0)), add(g2, (-.10, 0, .08)), .013, mat='black')
        k = [add(g2, (-.24, -.24, .10)), add(g2, (-.10, -.20, .09)), add(g2, (-.10, 0, .08)), add(g2, (-.10, .20, .09)), add(g2, (-.24, .24, .10))]
        m.join(tube(bend(k, radius=.05), .0111, 'black', 14))
        for e in (0, -1):
            m.join(tube([k[e], add(k[e], add(k[1 if not e else -2], k[e], -1), .75)], .0160, 'grip', 16))
    for e in (-1, 1):
        g0, g1 = [add(grip, (p[0], e * p[1], p[2])) for p in (half[-1], half[-2])]
        run = .115 / math.dist(g0, g1) if s['r'] > .28 or B != 'high' else .5
        n = 60
        c = add(g0, add(g1, g0, -1), min(run * 1.20, .80))
        d = unit(add(g1, g0, -1))
        if B != 'drop':
            m.join(tube([add(g0, add(g1, g0, -1), (i / n) * min(run, .75) - .004) for i in range(n + 1)], [.0165 - (.0012 if i % 3 == 0 else 0) + (.002 if i in (0, n) else 0) for i in range(n + 1)], 'grip', 18))
            m.join(tube([add(c, d, -.009), add(c, d, .010)], .0165, 'black', 18))
            o = unit((-d[0], -d[1], 0))
            f = (o[1] * -e, o[0] * e, 0)
            f = f if f[0] > 0 else (-f[0], -f[1], 0)
            m.join(tube(bend([add(c, f, .012), add(add(c, f, .040), o, .012), add(add(add(c, f, .042), o, .060), (0, 0, -.018)), add(add(add(c, f, .024), o, .108), (0, 0, -.018))], radius=.02), .0052, 'alloy', 10))
            out = add(add(c, f, .030), (0, 0, -.008))
        else:
            wrap_ = bend([add(grip, (x, e * y, z)) for x, y, z in half[1:]], radius=.055)
            m.join(tube(wrap_, .0158, 'tape', 18))
            hood = add(grip, (.092, e * .206, .006))
            m.join(tube([add(hood, (-.050, 0, -.008)), hood, add(hood, (.030, 0, .012)), add(hood, (.044, 0, .034))], [.0155, .0172, .0165, .0110], 'grip', 16))
            m.join(tube(bend([add(hood, (.030, 0, .006)), add(hood, (.050, e * .004, -.030)), add(hood, (.030, e * .014, -.085)), add(hood, (.024, e * .020, -.105))], radius=.03), [.006] * 100, 'black', 10))
            out = add(hood, (-.04, -e * .008, -.012))
        if s['brakes'] != 'none':
            hose = [out, add(out, (.050, -e * .05, -.02)), add(crown, (.055, e * .03, .10))]
            if e > 0:
                hose += [add(add(front, fork, s['fork'] * .60), (.022, .050, 0)), add(front, (.004, .067, .10))] if s['brakes'] == 'disc' else [add(crown, (.030, .012, .02))]
            else:
                hose += [add(crown, (-.05, -.03, .02)), add(bb, (.05, -.03, .05)), (hub_bb[0] - .12, .044, bb[2] + .020), (rear[0] * .68 + hub_bb[0] * .32, .070, r + .020), (rear[0] + .034, .052, r + .078)] if s['brakes'] == 'disc' else [add(head, (-.04, -.018, -.02)), add(seat_top, (.03, -.020, -.035)), add(rear_top, (-.055, 0, -.055))]
            m.join(tube(bend(hose, radius=.08 if s['r'] > .28 else .04), .0025, 'black', 8))
    if s['lamps']:
        m.join(lathe([(.021, -.004), (.021, .004), (.017, .012), (.008, .0165), (0, .017)], 'chrome', 36, 'z'), at=add(grip, (.002, .085, .026)))
    # Wheels and brakes
    wa = Mesh().join(bike_wheel(r, s['tyre'], s['spokes'], knobs=s['knobs']))
    wb = Mesh().join(bike_wheel(r, s['tyre'], s['spokes'], hub=.030 if s['battery'] else .018, knobs=s['knobs'], rear=True))
    if s['battery']:
        wb.join(lathe([(.0, -.030), (.070, -.030), (.088, -.022), (.088, .022), (.070, .030), (0, .030)], 'black', 60))
    if s['wheel_mat'] != 'rimblack':
        for w in (wa, wb):
            w.t = [(i, j, k, s['wheel_mat'] if q == 'rimblack' else q) for i, j, k, q in w.t]
    if s['lamps'] or s['stabilisers']:           # spoke reflectors
        for w in (wa, wb):
            for q in (.6, .6 + math.pi):
                g = pad((.075, .010, .024), .004, 'amber', n=5, puff=.001)
                c_, s_ = math.cos(q + math.pi / 2), math.sin(q + math.pi / 2)
                g.v, g.n = ([(x * c_ - z * s_, y_, x * s_ + z * c_) for x, y_, z in k_] for k_ in (g.v, g.n))
                w.join(g, at=(r * .66 * math.cos(q), 0, r * .66 * math.sin(q)))
    parts = Mesh().join(wa.part('wheel_front')).join(wb.part('wheel_rear'))
    if s['brakes'] == 'disc':
        for x, y in ((front[0], .046), (rear[0], .046)):
            m.join(rotor(), at=(x, y, r)).join(rotor(), at=(x, y - .0018, r), mirror=True)
            m.join(pad((.050, .030, .034), .007, 'black'), at=(x + (-.052 if x > 0 else .010), y + .004, r + (.052 if x > 0 else .078)))
    elif s['brakes'] == 'rim':
        w = s['tyre'] / 2
        for p, d in ((add(crown, (.034, 0, .004)), 1), ((rear[0] + (rear_top[0] - rear[0]) * .55, 0, 0), -1)):
            if d < 0:
                q = math.atan2(rear_top[2] - r, rear_top[0] - rear[0])
                p = (rear[0] + (r + .035) * math.cos(q) - .03, 0, r + (r + .035) * math.sin(q) + .01)
            c = front if d > 0 else rear
            v = unit((c[0] - p[0], 0, c[2] - p[2]))
            m.join(tube([add(p, (-.03 * d, 0, 0)), add(p, (.008 * d, 0, 0))], .008, 'black', 14))
            for e in (-1, 1):
                m.join(tube(bend([add(p, (0, -e * .004, 0)), add(add(p, (0, e * (w + .020), 0)), v, .018), add(add(p, (0, e * (w + .014), 0)), v, .052)], radius=.02), [.0075] * 60, 'black', 10))
                m.join(pad((.045, .008, .011), .003, 'rubber'), at=add(add(p, (0, e * (w * .78 + .008), 0)), v, .035 + s['tyre'] * .9))
    if s['guards']:
        for x, s0, s1 in ((rear[0], -.12, math.pi * .98), (front[0], math.pi * .22, math.pi * 1.08)):
            rows, w = [], s['tyre'] / 2 + .007
            for i in range(61):
                q = s0 + (s1 - s0) * i / 60
                rows.append([(x + (r + .010 + .012 * math.cos(j / 6 * 1.25)) * math.cos(q), w * math.sin(j / 6 * 1.25), r + (r + .010 + .012 * math.cos(j / 6 * 1.25)) * math.sin(q)) for j in range(-6, 7)])
            m.grid(rows, 'guard')
            m.grid([[add(p, (p[0] - x, 0, p[2] - r), -.012) for p in row] for row in rows], 'guard', flip=True)
            q = s1 - .35 if x < 0 else s1 - .25
            for e in (-1, 1):
                m.join(tube([(x, e * (.072 if x < 0 else .062), r), (x + (r + .02) * math.cos(q), e * .026, r + (r + .02) * math.sin(q))], .0018, 'steel', 6))
    # Drive
    y, big, cogs = -.046, s['ring'], s['cogs']
    pick_ = cogs[len(cogs) // 2]
    step = .0040
    y0 = y + (len(cogs) // 2) * step * -1
    c0, c1 = (hub_bb[0], hub_bb[2]), (rear[0], r)
    m.join(sprocket(big, y, .74, 'black', 5), at=(bb[0], 0, bb[2]))
    for i, k in enumerate(cogs):
        m.join(sprocket(k, y0 + i * step, .45 if len(cogs) == 1 else .70), at=(rear[0], 0, r))
    if stoker:
        m.join(sprocket(big, y, .74, 'black', 5), at=stoker)
        m.join(sprocket(32, -y, .74, 'black', 5), at=stoker).join(sprocket(32, -y, .74, 'black', 5), at=bb)
        m.join(chain(wrap([((stoker[0], bb[2]), pitch(32), -1), ((bb[0], bb[2]), pitch(32), -1)][::-1]), -y))
    if len(cogs) > 1:
        ja, jb = (rear[0] + .010, r - .082), (rear[0] + .034, r - .150)
        rj = pitch(11)
        m.join(chain(wrap([(c0, pitch(big), -1), (jb, rj, -1), (ja, rj, 1), (c1, pitch(pick_), -1)]), y))
        for c in (ja, jb):
            m.join(sprocket(11, y, .35, 'black'), at=(c[0], 0, c[1]))
            m.join(tube([(c[0], y - .010, c[1]), (c[0], y + .010, c[1])], .006, 'steel', 10))
        for e in (-1, 1):
            m.join(tube([(ja[0], y + e * .008, ja[1]), (jb[0], y + e * .008, jb[1])], [.010, .008], 'black', 10))
        m.join(pad((.034, .026, .040), .009, 'black'), at=(rear[0] + .004, y - .022, r - .040))
        m.join(tube([(rear[0] + .002, y - .026, r - .010), (ja[0], y - .020, ja[1])], .011, 'black', 12))
    else:
        m.join(chain(wrap([(c0, pitch(big), -1), (c1, pitch(pick_), -1)]), y))
    q = -.55
    for c in ([bb, stoker] if stoker else [bb]):
        for e in (-1, 1):
            d = (e * math.cos(q), 0, e * math.sin(q))
            k0, k1 = add(c, (0, -e * .056, 0)), add(add(c, (0, -e * .066, 0)), d, s['crank'])
            bar(add(k0, d, -.014), add(k1, d, .010), .0135, .0100, 'alloy', 16)
            m.join(tube([add(k0, (0, e * .03, 0)), add(k0, (0, -e * .012, 0))], .0150, 'alloy', 24))
            pd = add(k1, (0, -e * .058, 0))
            m.join(tube([add(k1, (0, e * o, 0)) for o in (.009, .0085, -.0085, -.009)], [.010, .0125, .0125, .010], 'alloy', 24)), m.join(tube([add(k0, (0, -e * o, 0)) for o in (.012, .0135)], [.010, .008], 'black', 20))
            m.join(tube([add(k1, (0, -e * .004, 0)), add(pd, (0, -e * .046, 0))], .0068, 'steel', 12))
            if s['flat_pedals']:
                for f in (-1, 1):
                    m.join(pad((.014, .088, .022), .004, 'black'), at=add(pd, (f * .040, 0, 0)))
                    m.join(pad((.082, .010, .018), .004, 'black'), at=add(pd, (0, f * .040, 0)))
                    m.join(pad((.004, .040, .010), .0015, 'amber'), at=add(pd, (f * .0475, 0, 0)))
            else:
                m.join(pad((.070, .052, .014), .006, 'black'), at=pd)
    # Extras
    if s['lamps']:
        for p, mat in ((lathe([(.012, -.030), (.019, -.018), (.0225, .006), (.0225, .014), (.020, .016)], 'black', 32, 'x'), 0), (lathe([(.0205, .014), (.016, .017), (0, .019)], 'bulb', 32, 'x'), 0)):
            m.join(p, at=add(crown, (.060, 0, .050)))
        bar(add(crown, (.0, 0, .045)), add(crown, (.036, 0, .048)), .005, mat='black', seg=10)
        m.join(pad((.022, .050, .034), .008, 'redlens'), at=(rear[0] - r * .76, 0, r * 1.76) if not s['rack'] else (rear[0] - .20, 0, 2 * r + .045))
    if s['stand']:
        z = bb[2]
        m.join(tube(bend([(-.055, .030, z - .006), (-.075, .060, z - .03), (-.150, .150, .012)], radius=.03), .0085, 'alloy', 12))
        m.join(pad((.034, .026, .014), .005, 'black'), at=(-.152, .152, .008))
    if s['rack']:
        z = 2 * r + .050
        loop = bend([(rear[0] + .17, .055, z), (rear[0] - .18, .065, z), (rear[0] - .20, 0, z), (rear[0] - .18, -.065, z), (rear[0] + .17, -.055, z)], radius=.03)
        m.join(tube(loop, .005, 'black', 10))
        for y_ in (-.02, .02):
            bar((rear[0] + .17, y_, z), (rear[0] - .19, y_, z), .004, mat='black', seg=8)
        for x in (.12, 0, -.12):
            bar((rear[0] + x, -.060, z), (rear[0] + x, .060, z), .004, mat='black', seg=8)
        for e in (-1, 1):
            for x in (.08, -.12):
                bar((rear[0] + x, e * .060, z), (rear[0], e * .076, r + .01), .0045, mat='black', seg=8)
    if s['basket']:
        c = add(head, (.20, 0, -.03))
        tops, lows = (.170, .125, .13), (.130, .095, -.11)

        def loop_(k):
            hx, hy, z = [lows[j] + (tops[j] - lows[j]) * k for j in range(3)]
            return [(c[0] + math.copysign(abs(math.cos(q)) ** .5, math.cos(q)) * hy, math.copysign(abs(math.sin(q)) ** .5, math.sin(q)) * hx, c[2] + z) for q in (2 * math.pi * i / 48 for i in range(48))]
        for k in range(9):
            m.join(tube(loop_(k / 8), .0045 if k == 8 else .0022, 'wicker', 6, closed=True))
        for i in range(0, 48):
            a_, b_ = loop_(0)[i], loop_(1)[i]
            m.join(tube([a_, b_], .0024, 'wicker', 5))
        for i in range(-6, 7):
            bar((c[0] - .088, i * .019, c[2] - .11), (c[0] + .088, i * .019, c[2] - .11), .0022, mat='wicker', seg=5, n=2)
        for e in (-1, 1):
            bar(add(head, (.02, e * .02, 0)), (c[0] - .10, e * .05, c[2] + .06), .005, mat='black', seg=8)
    if s['bottle']:
        d = unit(add(low, bb, -1))
        n_ = (-d[2], 0, d[0])
        p = add(add(bb, d, .20), n_, t1 + .040)
        path = [add(p, d, x) for x in (-.03, -.028, .10, .118, .135, .140, .160, .165)]
        m.join(tube(path, [.030, .0345, .0345, .030, .022, .020, .018, .008], 'bottle', 24))
        for x in (.0, .07):
            ring = [add(add(add(p, d, x), n_, .038 * math.cos(q)), (0, 1, 0), .038 * math.sin(q)) for q in (2 * math.pi * i / 24 for i in range(24))]
            m.join(tube(ring, .0024, 'black', 6, closed=True))
    if s['battery']:
        c = add(add(bb, up, .24), (-.052, 0, 0))
        b = pad((.055, .075, .34), .018, 'black', n=6)
        ca, sa = up[2], -up[0]
        b.v = [(x * ca - z * sa, y_, x * sa + z * ca) for x, y_, z in b.v]
        b.n = [(x * ca - z * sa, y_, x * sa + z * ca) for x, y_, z in b.n]
        m.join(b, at=c)
        m.join(pad((.05, .085, .055), .012, 'gloss'), at=add(grip, (.0, 0, .035)))
    if s['stabilisers']:
        for e in (-1, 1):
            m.join(tube(bend([(rear[0], e * .075, r), (rear[0] - .01, e * .10, r - .02), (rear[0] - .01, e * .17, .062)], radius=.03), .0065, 'steel', 10))
            m.join(lathe([(.0, -.013), (.036, -.013), (.050, -.010), (.053, 0), (.050, .010), (.036, .013), (0, .013)], 'rubber', 40), at=(rear[0] - .01, e * .185, .053))
            m.join(lathe([(.0, -.0145), (.034, -.0140), (.034, .0140), (0, .0145)], 'white', 30), at=(rear[0] - .01, e * .185, .053))
        rows = []                                # chain case
        for i in range(41):
            q = 2 * math.pi * i / 40
            x = (rear[0] if math.cos(q) < 0 else 0) + (.075 if math.cos(q) > 0 else .045) * math.cos(q)
            rows.append((x, (r if math.cos(q) < 0 else bb[2]) + (.075 if math.cos(q) > 0 else .045) * math.sin(q)))
        mid = (rear[0] / 2, (r + bb[2]) / 2)
        m.grid([[(mid[0], y - .012, mid[1])] * 41, [(x, y - .012, z) for x, z in rows]], 'guard', flip=False)
        m.grid([[(x, y - .012, z) for x, z in rows], [(x, y + .010, z) for x, z in rows]], 'guard', flip=False)
    # Fittings: bolts, clamps, badge, reflectors, cage arms and the battery's lock and lights
    def screw(p, d, k=.0045, mat='steel'):
        d = unit(d)
        m.join(tube([add(p, d, -.002), add(p, d, k * .9), add(p, d, k)], [k, k, k * .75], mat, 6)), m.join(tube([add(p, d, k), add(p, d, k * 1.04)], k * .45, 'black', 6))
    cap = add(head, fork, s['spacer'])
    m.join(tube([cap, add(cap, fork, .004), add(cap, fork, .0055)], [.0182, .0182, .015], 'black', 24)), screw(add(cap, fork, .005), fork)
    ahead = (fork[2], 0, -fork[0])
    if s['frame'] != 'fold':
        for y_ in (-.016, .016):
            for z_ in (-.0115, .0115):
                screw(add(add(add(grip, ahead, .0165), (0, y_, 0)), fork, z_), ahead, .0035)
        m.join(pad((.012, .046, .036), .004, 'black', n=4), at=add(grip, ahead, .010))
    for o in (-.012, .012):
        screw(add(add(st, fork, o), (-.012, .014, 0)), (-.3, 1, 0), .0035)
    b0 = add(add(add(crown, fork, s['head'] * .55), ahead, t1 + .0015), (0, 0, 0))
    m.join(tube([add(b0, ahead, -.002), add(b0, ahead, .0008), add(b0, ahead, .0014)], [.0125, .0125, .010], 'alloy', 28))
    if len(cogs) > 1:                            # one lever and one nut hold each wheel
        for x in (rear[0], front[0]):
            m.join(tube(bend([(x, .066 if x < 0 else .056, r), (x, .084 if x < 0 else .074, r), (x - .018, .086 if x < 0 else .076, r + .028), (x - .026, .080 if x < 0 else .070, r + .046)], radius=.008), .0042, 'alloy', 8))
    for k_ in range(5):                          # chainring bolts
        q_ = 2 * math.pi * k_ / 5 + .3
        ro = pitch(big) * .66
        screw((bb[0] + ro * math.cos(q_), y - .004, bb[2] + ro * math.sin(q_)), (0, -1, 0), .0042)
    if s['bottle']:
        for e in (-1, 1):
            m.join(tube([add(add(p, d, -.034), (0, e * .012, 0)), add(add(p, d, -.034), n_, -.036), add(add(p, d, .072), n_, -.038)], .0024, 'black', 6))
        m.join(tube([add(add(p, d, -.034), n_, -.034), add(add(p, d, -.036), n_, .030)], .0030, 'black', 6))
        for x in (.0, .064):
            screw(add(add(add(bb, d, .20 + x), n_, t1), (0, 0, 0)), n_, .0045)
        m.join(tube([add(p, d, .030), add(p, d, .036)], .0349, 'frameblue', 24)), m.join(tube([add(p, d, .160), add(p, d, .172), add(p, d, .176)], [.009, .009, .006], 'black', 16))
    if s['battery']:
        for t_, k_, mat_ in ((.09, .0045, 'steel'), (-.09, .006, 'rubber')):
            c_ = add(add(c, up, t_), (0, .0375, 0))
            m.join(tube([add(c_, (0, -.002, 0)), add(c_, (0, .002, 0)), add(c_, (0, .0026, 0))], [k_ * 1.6, k_ * 1.6, k_], mat_, 20))
        for i in range(4):
            m.join(pad((.006, .003, .003), .0008, 'lime' if i < 3 else 'gloss', n=2), at=add(add(c, up, .125), (.012 - .010 * i, .0376, 0)))
        m.join(tube(bend([add(c, up, -.165), add(add(c, up, -.190), (-.01, .02, 0)), (rear[0] * .4, .062, r - .03), (rear[0] + .03, .070, r - .012), (rear[0], .066, r)], radius=.05), .0032, 'black', 8))
        m.join(tube([add(add(c, up, -.10), (.026, 0, 0)), add(add(c, up, .10), (.026, 0, 0))], .012, 'trim', 10))
    if s['brakes'] == 'none':                    # stunt pegs
        for e in (-1, 1):
            m.join(tube([(rear[0], e * .070, r), (rear[0], e * .072, r), (rear[0], e * .168, r), (rear[0], e * .170, r)], [.014, .019, .019, .016], 'alloy', 24))
    slim(m, s['limit'][0])
    slim(parts, s['limit'][1])
    copies = [('wheel_front', 'wheel_front', front, False), ('wheel_rear', 'wheel_rear', rear, False)]
    return m.join(parts), {'wheel_front': (0, 0, 0), 'wheel_rear': (0, 0, 0)}, copies


def coat(r, g, b, rough=.32, metal=.4):
    return {'paint': ((r, g, b), rough, metal, dict(coat=1))}


BIKES = {
    'city-bicycle': {},
    'road-bicycle': dict(
        title='Road racing bicycle', tags=['bicycle', 'bike', 'road', 'racing', 'drop bars'], colours=coat(.50, .012, .014),
        r=.336, tyre=.027, spokes=24, rear=-.408, front=.590, drop=.070, seat_angle=73.5, head_angle=73, seat_tube=.52, saddle_at=.735, fork=.372, head=.150,
        tubes=(.0150, .0210, .0150), brakes='rim', bars='drop', stem=(.105, .022), spacer=.030, guards=False, lamps=False, stand=False, bottle=True,
        ring=50, cogs=(11, 12, 13, 14, 15, 17, 19, 21, 23, 25), saddle=(.275, .132), flat_pedals=False),
    'mountain-bicycle': dict(
        title='Mountain bicycle', tags=['bicycle', 'bike', 'mountain', 'trail', 'suspension'], colours=coat(.015, .13, .055),
        r=.366, tyre=.058, knobs=64, rear=-.438, front=.735, drop=.058, seat_angle=74, head_angle=66.5, seat_tube=.42, saddle_at=.70, fork=.500, head=.110, rake=.044,
        tubes=(.0180, .0240, .0170), forks='suspension', bars='flat', stem=(.045, .012), spacer=.026, guards=False, lamps=False, stand=False,
        ring=32, cogs=(11, 13, 15, 17, 20, 24, 28, 33, 38, 44)[:8], saddle=(.262, .142), bottle=True),
    'bmx-bicycle': dict(
        title='BMX bicycle', tags=['bicycle', 'bike', 'bmx', 'stunt', 'street'], colours=coat(.55, .16, .008),
        r=.254, tyre=.054, knobs=48, spokes=36, rear=-.345, front=.600, drop=-.040, seat_angle=71, head_angle=74, seat_tube=.235, saddle_at=.36, fork=.312, head=.115, rake=.030,
        tubes=(.0165, .0200, .0140), brakes='none', bars='bmx', stem=(.048, .018), spacer=.026, guards=False, lamps=False, stand=False, ring=25, cogs=(9,), crank=.172, saddle=(.245, .125)),
    'childs-bicycle': dict(
        title="Child's bicycle with stabilisers", tags=['bicycle', 'bike', 'child', 'kids', 'training wheels'], colours=coat(.03, .30, .55, .35, .0),
        r=.200, tyre=.044, knobs=0, spokes=20, rear=-.285, front=.440, drop=-.020, seat_angle=69, head_angle=69, seat_tube=.22, saddle_at=.335, fork=.250, head=.110, rake=.028,
        tubes=(.0140, .0165, .0140), frame='step', brakes='rim', bars='high', stem=(.030, .020), spacer=.045, guards=True, lamps=False, stand=False, ring=28, cogs=(16,), crank=.100,
        saddle=(.215, .135), stabilisers=True, wheel_mat='white'),
    'folding-bicycle': dict(
        title='Folding bicycle', tags=['bicycle', 'bike', 'folding', 'commuter', 'compact'], colours=coat(.012, .013, .015, .35, .6),
        r=.208, tyre=.038, spokes=28, rear=-.400, front=.620, drop=-.080, seat_angle=70, head_angle=71, seat_tube=.30, saddle_at=.690, fork=.250, head=.130, rake=.026,
        tubes=(.0170, .0230, .0190), frame='fold', brakes='rim', bars='flat', stem=(.020, .020), spacer=.370, guards=True, lamps=True, stand=True, rack=True, ring=46, cogs=(11,)),
    'electric-bicycle': dict(
        title='Electric step-through bicycle', tags=['bicycle', 'bike', 'electric', 'e-bike', 'step-through', 'basket'], colours=coat(.55, .60, .55, .35, .1),
        r=.345, tyre=.046, rear=-.480, front=.660, seat_angle=70, head_angle=69, seat_tube=.46, saddle_at=.72, head=.190, frame='step', bars='swept', stem=(.040, .050), spacer=.070,
        rack=True, basket=True, battery=True, saddle=(.262, .185), ring=42, cogs=(20,)),
    'tandem-bicycle': dict(
        title='Tandem bicycle', tags=['bicycle', 'bike', 'tandem', 'two riders'], colours=coat(.012, .070, .20),
        rear=-.440, second=.690, head=.165, stand=False, bottle=True, ring=46, limit=(64000, 34000)),
}


if __name__ == '__main__':
    import sys
    from finish import write
    for id in sys.argv[1:] or BIKES:
        s = {**CITY, **BIKES[id]}
        body, pivots, wheels = bicycle(**BIKES[id])
        write(body, id, s['title'], ['vehicle', *s['tags']], pivots, wheels, s['colours'])
