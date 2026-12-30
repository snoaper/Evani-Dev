"""Everything else with wheels, and a boat: tractor, forklift, quad, golf cart, trailer and small things."""
import math
import sys

from bike import bike_wheel
from moto import cast_wheel, loft
from parts import seat, steering, wheel
from glyph import letters, number
from slim import slim
from surf import Mesh, add, bend, lathe, pad, rounded, spline, tube
from truck_designs import rod, slab


def lugged(r, w, rimr, lugs=20, high=.035, seg=8, mat='rubber'):
    """Farm or off-road tyre with slanted bars, about the y axis."""
    h, k = r - rimr, w / 2

    def bars(q, rr, y):
        if rr < r - high * 1.5:
            return 0.
        s = 1 if y > 0 else -1
        t = (q * lugs / 2 / math.pi + (.5 if s > 0 else 0) - abs(y) / k * .42) % 1
        return 0. if t < .40 and abs(y) > k * .03 else -high
    prof = [(rimr, -k * .72), (rimr + h * .12, -k * .86), (rimr + h * .45, -k * .99), (rimr + h * .72, -k), (r - high * 1.2, -k * .95), (r - high * .2, -k * .90)]
    prof += [(r, k * (-.84 + .14 * i)) for i in range(13)] + [(a, -b) for a, b in reversed(prof)]
    return lathe(prof, mat, lugs * seg, ripple=bars)


def disc_wheel(r, w, dish, mat, hub=.09, nuts=8):
    """Pressed steel wheel centre; the outer side is +y."""
    k = w / 2
    m = lathe([(r + .012, -k), (r + .012, -k + .012), (r - .012, -k + .03), (r - .025, -k * .5), (r - .025, k * .5), (r - .012, k - .03), (r + .012, k - .012), (r + .012, k)][::-1], mat, 56)
    m.join(lathe([(r - .02, k * .4), (r * .86, k * .4), (r * .74, dish), (r * .45, dish + .012), (hub, dish), (hub, dish + .05), (hub * .8, dish + .06), (0, dish + .062)], mat, 56))
    m.join(lathe([(0, dish - .06), (r - .02, k * .1)], mat, 40))
    for i in range(nuts):
        q = 2 * math.pi * i / nuts
        m.join(lathe([(.013, 0), (.013, .016), (0, .017)], 'steel', 6), at=(hub * 1.45 * math.cos(q), dish + .008, hub * 1.45 * math.sin(q)))
    return m


def farm_tractor():
    m = Mesh()
    J = m.join
    fx, rx, fr, rr = 1.28, -1.02, .50, .82
    J(loft([(.10, 1.16, .37, .34, 5), (.60, 1.14, .36, .33, 5), (1.30, 1.08, .33, .29, 4.5), (1.80, 1.02, .28, .24, 4), (1.92, .99, .22, .18, 3.5)], 'paint', 48, 36))
    J(loft([(.0, .74, .20, .18, 4), (.9, .72, .19, .17, 4), (1.75, .74, .17, .14, 4)], 'castiron', 32, 20)), J(loft([(-1.30, .82, .24, .24, 4), (-.9, .82, .27, .27, 4), (-.2, .78, .22, .22, 4), (.1, .76, .20, .18, 4)], 'castiron', 32, 22))
    slab(m, 1.88, 1.945, -.17, .17, .84, 1.16, 'black', .02)
    for i in range(9):
        rod(m, (1.945, -.16, .865 + i * .034), (1.945, .16, .865 + i * .034), .006, 'trim', 6)
    for s in (-1, 1):
        J(pad((.05, .13, .085), .03, 'reflector'), at=(1.86, s * .20, 1.10)), J(pad((.012, .12, .075), .006, 'lens'), at=(1.893, s * .20, 1.10)), J(lathe([(.028, -.01), (.02, .01), (0, .014)], 'bulb', 20, 'x'), at=(1.875, s * .20, 1.10))
        for k in range(8):
            slab(m, .65 + k * .085, .71 + k * .085, s * .345, s * (.368 - k * .001), .98, 1.24, 'black', .006)
        slab(m, .15, 1.62, s * .352, s * .366, 1.32, 1.345, 'white', .005)
    J(tube([(1.05, -.42, .95), (1.05, -.42, 1.55), (1.05, -.42, 2.25), (1.03, -.42, 2.34), (.98, -.42, 2.40)], [.045, .045, .032, .032, .032], 'steelwarm', 20)), J(tube([(1.05, -.42, 1.22), (1.05, -.42, 1.24), (1.05, -.42, 1.72), (1.05, -.42, 1.74)], [.045, .075, .075, .045], 'black', 24))
    # Cab
    zb, zt = 1.08, 2.58
    posts = [((.20, .62), (.02, .60)), ((-.52, .80), (-.55, .70)), ((-1.30, .78), (-1.22, .68))]
    for s in (-1, 1):
        for (x0, y0), (x1, y1) in posts:
            J(tube([(x0, s * y0, zb), (x0 + (x1 - x0) * .35, s * y0, zb + .55), (x1, s * y1, zt)], .034, 'black', 10))
        for (a, b), (c, d) in zip(posts, posts[1:]):
            sheet = [[(p[0] + (q[0] - p[0]) * k / 4, s * (p[1] + (q[1] - p[1]) * k / 4), z) for k in range(5)] for z, p, q in ((zb + .02, a, c), (zb + .55, (a[0] + (b[0] - a[0]) * .35, a[1]), (c[0] + (d[0] - c[0]) * .35, c[1])), (zt, b, d))]
            m.grid(sheet, 'glass', flip=s < 0)
            rod(m, (a[0], s * a[1], zb + .02), (c[0], s * c[1], zb + .02), .025, 'black')
    for (p, q) in (posts[0], posts[2]):
        m.grid([[(p[0], y, zb + .03) for y in (-p[1], 0, p[1])], [(q[0], y, zt) for y in (-q[1], 0, q[1])]], 'glass', flip=p[0] < 0), rod(m, (p[0], -p[1], zb + .02), (p[0], p[1], zb + .02), .03, 'black')
    J(pad((1.72, 1.56, .20), .07, 'paint', n=8), at=(-.60, 0, zt + .07)), J(pad((1.50, 1.36, .04), .02, 'lining', n=4), at=(-.60, 0, zt - .03))
    for s in (-1, 1):
        for x, k in ((.24, 1), (-1.45, -1)):
            J(pad((.06, .17, .09), .02, 'black'), at=(x, s * .55, zt + .06)), J(pad((.012, .14, .065), .006, 'bulb'), at=(x + k * .031, s * .55, zt + .06))
        J(tube(bend([(.10, s * .62, 1.75), (.22, s * .98, 1.80), (.22, s * .98, 1.95)], radius=.05), .012, 'black')), J(pad((.05, .20, .32), .025, 'black', n=5), at=(.22, s * .98, 1.88)), J(pad((.004, .17, .28), .002, 'chrome'), at=(.194, s * .98, 1.88))
        # Rear wings, steps
        rows = [[(rx + (rr + .10) * math.cos(q), s * y, rr + (rr + .10) * math.sin(q)) for y in (.52, .64, .80, 1.02, 1.20)] for q in (math.pi * (.14 + .72 * i / 20) for i in range(21))]
        m.grid(rows, 'paint', flip=s < 0), m.grid([[add(p, (0, 0, -.014)) for p in r] for r in rows], 'black', flip=s > 0)
        J(pad((.03, .30, .11), .012, 'redlens'), at=(rx - .84, s * 1.02, rr + .45))
        for k in range(3):
            slab(m, -.05, .28, s * .66, s * .88, .42 + .24 * k, .45 + .24 * k, 'black', .01)
        slab(m, -.06, -.03, s * .84, s * .87, .42, 1.05, 'black', .008), slab(m, .27, .30, s * .84, s * .87, .42, 1.05, 'black', .008)
    slab(m, .18, -1.28, -.62, .62, 1.0, 1.06, 'carpet', .01), J(seat('cloth', .56), at=(-.75, 0, 1.16)), J(steering(.19), at=(-.20, 0, 1.72)), rod(m, (-.05, 0, 1.06), (-.19, 0, 1.70), .035, 'black', 12), J(pad((.20, .50, .26), .06, 'plastic', n=5), at=(.03, 0, 1.46))
    # Axles and linkage
    J(loft([(fx - .10, .55, .10, .07, 3), (fx, .55, .10, .09, 3), (fx + .10, .55, .10, .07, 3)], 'castiron')), rod(m, (fx, -.70, .52), (fx, .70, .52), .055, 'castiron', 16), rod(m, (rx, -.92, rr), (rx, .92, rr), .10, 'castiron', 20)
    for s in (-1, 1):
        J(tube([(-1.2, s * .24, .62), (-1.75, s * .38, .55), (-1.95, s * .40, .55)], .026, 'steelgrey', 8)), rod(m, (-1.25, s * .20, 1.05), (-1.72, s * .36, .56), .018, 'steelgrey')
        for r in (.0,):
            J(tube([(-1.97 + .045 * math.cos(q), s * .40, .55 + .045 * math.sin(q)) for q in (2 * math.pi * i / 16 for i in range(16))], .012, 'steelgrey', 8, closed=True))
    rod(m, (-1.25, 0, .98), (-1.85, 0, .92), .022, 'steelgrey'), slab(m, -1.2, -1.75, -.05, .05, .42, .46, 'castiron', .01), slab(m, 1.86, 2.10, -.26, .26, .58, .84, 'paint', .04)
    a = lugged(rr, .46, .48, 22, .045).join(disc_wheel(.48, .40, -.02, 'rimyellow', .11)).part('wheel_rear')
    b = lugged(fr, .30, .28, 18, .030).join(disc_wheel(.28, .26, .0, 'rimyellow', .07, 6)).part('wheel_front')
    J(slim(a, 9000)), J(slim(b, 6500))
    return m, [(f'wheel_{n}_{e}', f'wheel_{n}', (x, k * y, r), k < 0) for n, x, y, r in (('front', fx, .80, fr), ('rear', rx, .88, rr)) for e, k in (('l', 1), ('r', -1))]


def kick_scooter():
    m, r = Mesh(), .108
    J, fx, rx = m.join, .46, -.44
    J(loft([(-.36, .135, .072, .026, 6), (-.30, .135, .080, .028, 6), (.22, .135, .080, .028, 6), (.30, .137, .070, .027, 5)], 'black', 40, 26)), slab(m, -.30, .24, -.070, .070, .160, .1665, 'rubber', .003)
    for i in range(16):
        slab(m, -.28 + i * .032, -.268 + i * .032, -.064, .064, .165, .1685, 'rubber', .001, 2)
    a = math.radians(15)
    up = (-math.sin(a), 0, math.cos(a))
    foot = add((fx, 0, r), up, .13)
    top = add(foot, up, .86)
    J(tube(bend([(.27, 0, .138), (.36, 0, .16), add(foot, up, .06)], radius=.06), [.030] * 60, 'black', 18)), J(tube([foot, add(foot, up, .13)], .027, 'black', 20)), J(tube([add(foot, up, .13), top], .0205, 'black', 20)), J(tube([add(foot, up, .118), add(foot, up, .142)], .031, 'orangetrim', 20))
    J(pad((.045, .040, .075), .012, 'black'), at=add(foot, up, .19))
    for s in (-1, 1):
        J(tube(bend([add(foot, (0, 0, -.005)), add(foot, (.004, s * .040, -.015)), (fx, s * .042, r)], radius=.02), .011, 'black', 12)), J(lathe([(0, 0), (.016, 0), (.016, .006), (0, .008)], 'steel', 6), at=(fx, s * .052, r), mirror=s < 0)
        J(pad((.17, .012, .040), .005, 'black'), at=(rx + .07, s * .042, r + .004)), J(lathe([(0, 0), (.014, 0), (.014, .007), (0, .008)], 'steel', 6), at=(rx, s * .048, r), mirror=s < 0)
        h = add(top, (.0, s * .235, .012))
        J(tube([add(top, (0, s * .01, .0)), add(top, (0, s * .12, .006)), h], .0125, 'black', 14)), J(tube([add(h, (0, -s * .115 * (1 - i / 30), 0)) for i in range(31)], [.0172 - .0013 * (i % 2) for i in range(31)], 'grip', 16))
        J(tube(bend([add(h, (.010, -s * .13, -.004)), add(h, (.040, -s * .11, -.012)), add(h, (.036, -s * .01, -.014))], radius=.02), .005, 'alloy' if s > 0 else 'black', 8))
    J(pad((.055, .080, .040), .014, 'gloss', n=5), at=add(top, (.0, 0, .012))), J(pad((.045, .038, .040), .012, 'black'), at=add(top, (.035, 0, -.055))), J(lathe([(.016, 0), (.012, .006), (0, .008)], 'bulb', 20, 'x'), at=add(top, (.056, 0, -.055)))
    J(tube(bend([add(top, (.03, .05, -.01)), add(top, (.055, .025, -.12)), add(foot, (.045, .012, .30)), add(foot, (.03, .02, .02)), (fx + .02, .035, r + .03)], radius=.08), .0028, 'black', 8))
    for x, q0, q1 in ((fx, .5, 2.9), (rx, .9, 3.0)):
        rows = [[(x + (r + .012 - .008 * (j / 4) ** 2) * math.cos(q), .030 * j / 4, r + (r + .012 - .008 * (j / 4) ** 2) * math.sin(q)) for j in range(-4, 5)] for q in (q0 + (q1 - q0) * i / 24 for i in range(25))]
        m.grid(rows, 'black'), m.grid([[add(p, (0, 0, -.003)) for p in r_] for r_ in rows], 'black', flip=True)
    J(pad((.014, .045, .020), .006, 'redlens'), at=(rx - .108, 0, r + .070)), J(tube(bend([(-.10, .07, .115), (-.14, .10, .08), (-.17, .15, .008)], radius=.02), .006, 'black', 8))
    w = cast_wheel(r, .050, .066, 5, 'rimblack', False).join(lathe([(0, -.019), (.044, -.019), (.048, -.012), (.048, .012), (.044, .019), (0, .019)], 'enginecase', 40)).part('wheel')
    J(slim(w, 12000))
    return m, [('wheel_front', 'wheel', (fx, 0, r), False), ('wheel_rear', 'wheel', (rx, 0, r), False)]


def skateboard():
    m = Mesh()
    L, w, z = .405, .102, .098
    n, k = 60, 16

    def pt(i, j, dz):
        u, v = -1 + 2 * i / n, -1 + 2 * j / k
        half = w * max(1 - max((abs(u) - .72) / .28, 0) ** 2.4, 0) ** .5
        x = u * L
        return (x, v * half, z + dz + .052 * max((abs(u) - .66) / .34, 0) ** 1.7 + .006 * v * v)
    top = [[pt(i, j, .0055) for j in range(k + 1)] for i in range(n + 1)]
    low = [[pt(i, j, -.0055) for j in range(k + 1)] for i in range(n + 1)]
    m.grid(top, 'griptape', flip=True), m.grid(low, 'deckpaint')
    for j, f in ((0, False), (k, True)):
        for a, b, mat in ((0, .33, 'ply1'), (.33, .66, 'ply2'), (.66, 1., 'ply1')):
            m.grid([[add(r[j], (0, 0, -.011 + .011 * a)) for r in top], [add(r[j], (0, 0, -.011 + .011 * b)) for r in top]], mat, flip=not f)
    J = m.join
    for s in (-1, 1):
        x = s * .205
        J(pad((.080, .055, .008), .003, 'alloy'), at=(x, 0, z - .0095)), J(pad((.050, .048, .016), .006, 'alloy', puff=.002), at=(x, 0, z - .020))
        for dx in (-.027, .027):
            for y in (-.0205, .0205):
                J(lathe([(.0045, 0), (.0040, .0012), (0, .0015)], 'steel', 12, 'z'), at=(x + dx, y, z + .0055)), J(lathe([(0, -.010), (.0045, -.010), (.0045, 0)], 'steel', 6, 'z'), at=(x + dx, y, z - .013))
        J(lathe([(0, -.030), (.011, -.030), (.015, -.022), (.015, -.006), (.012, 0)], 'orangetrim', 24, 'z'), at=(x - s * .006, 0, z - .024))
        J(tube([(x, -.068, .034), (x, -.05, .034), (x, -.018, .040), (x, .018, .040), (x, .05, .034), (x, .068, .034)], [.008, .0095, .0125, .0125, .0095, .008], 'alloy', 18)), rod(m, (x, -.104, .034), (x, .104, .034), .004, 'steel', 12)
        J(tube([(x, 0, .042), (x + s * .022, 0, .058), (x + s * .030, 0, .078)], [.012, .010, .007], 'alloy', 14))
        for y in (-1, 1):
            J(lathe([(0, 0), (.0062, 0), (.0062, .006), (0, .006)], 'steel', 6), at=(x, y * .102, .034), mirror=y < 0)
    w = lathe([(.010, -.0165), (.019, -.017), (.024, -.0155), (.027, -.010), (.027, .010), (.024, .0155), (.019, .017), (.010, .0165)], 'cream', 48).join(lathe([(.004, -.013), (.011, -.0135), (.011, .0135), (.004, .013)], 'steel', 28)).part('wheel')
    J(w)
    return m, [(f'wheel_{n_}_{e}', 'wheel', (x, y, .034), False) for n_, x in (('front', .205), ('rear', -.205)) for e, y in (('l', .086), ('r', -.086))]


def wheelbarrow():
    m, r = Mesh(), .20
    J = m.join
    wx = .62

    def ring(k, d=0.):
        """Tray outline at height k from floor (0) to rim (1)."""
        a, b, w0, w1 = .17 + .24 * k, -.28 - .22 * k, .17 + .13 * k, .20 + .15 * k
        pts = [(a, -w0), (a, w0), (b, w1), (b, -w1)]
        return [(x, y, .40 + .30 * k + .05 * k * (x > 0) + d) for x, y in rounded([(p[0] - math.copysign(d, p[0]), p[1] - math.copysign(d, p[1])) for p in pts], .09 + .03 * k, 6)]
    levels = [0, .04, .12, .3, .5, .7, .85, 1]
    outer = [ring(k) for k in levels]
    c = lambda row: [(sum(p[0] for p in row) / len(row), 0, row[0][2])] * (len(row) + 1)
    rows = [c(outer[0])] + [o + o[:1] for o in outer]
    a, b = Mesh(), Mesh()
    a.grid(rows, 'paint', flip=False), b.grid([[add(p, (0, 0, .0025)) for p in q] for q in rows], 'paint', flip=True)
    if sum(p[1] * q[1] for p, q in zip(a.v, a.n)) < 0:
        for q in (a, b):
            q.t, q.n = [(x, z, y, k) for x, y, z, k in q.t], [tuple(-e for e in n) for n in q.n]
    J(a), J(b), J(tube(outer[-1], .0085, 'paint', 10, closed=True))
    for s in (-1, 1):
        J(tube(bend([(wx + .02, s * .075, r), (.44, s * .125, .355), (.10, s * .165, .385), (-.30, s * .235, .40), (-.62, s * .285, .56), (-.86, s * .29, .575)], radius=.12), .0165, 'steelgrey', 14)), J(tube([(-.735 - .004 * i, s * .2885, .5675 + .00025 * i) for i in range(33)], [.0205 - .0016 * (i % 2) for i in range(33)], 'grip', 16))
        J(tube(bend([(-.16, s * .205, .395), (-.26, s * .235, .20), (-.30, s * .245, .012), (-.42, s * .250, .012), (-.40, s * .25, .20), (-.36, s * .248, .42)], radius=.05), .0135, 'steelgrey', 12))
        J(pad((.055, .012, .07), .005, 'steelgrey'), at=(wx, s * .083, r + .005)), rod(m, (.30, s * .14, .37), (.33, s * .10, .52), .010, 'steelgrey')
        for x in (.08, -.20):
            J(lathe([(.011, 0), (.009, .004), (0, .005)], 'steel', 14, 'z'), at=(x, s * .13, .4035))
    rod(m, (-.31, -.245, .13), (-.31, .245, .13), .010, 'steelgrey'), J(tube(bend([(.50, -.115, .345), (.88, -.10, .30), (.88, .10, .30), (.50, .115, .345)], radius=.06), .011, 'steelgrey', 12)), rod(m, (wx, -.095, r), (wx, .095, r), .008, 'steel', 12)
    w = lugged(r, .092, .105, 22, .008, 8).join(disc_wheel(.105, .070, .0, 'paint', .028, 0)).part('wheel')
    J(slim(w, 14000))
    return m, [('wheel', 'wheel', (wx, 0, r), False)]


def box_trailer():
    m, r = Mesh(), .27
    J = m.join
    x0, x1, w, z0, z1 = .95, -.95, .60, .46, .84
    slab(m, x0, x1, -w, w, z0 - .012, z0 + .006, 'plywood', .003)
    for s in (-1, 1):
        slab(m, x0, x1, s * (w - .022), s * w, z0, z1, 'galvanised', .006), slab(m, x0 + .01, x1 - .01, s * (w - .030), s * (w + .012), z1 - .02, z1 + .018, 'galvanised', .010), slab(m, x0, x1, s * (w - .05), s * (w + .004), z0 - .06, z0 + .01, 'galvanised', .010)
        for k in range(5):
            slab(m, x0 - .20 - k * .38, x0 - .24 - k * .38, s * w, s * (w + .014), z0, z1 - .02, 'galvanised', .005)
        rows = [[(-.02 + (r + .055) * math.cos(q), s * y, r + (r + .055) * math.sin(q)) for y in (w + .015, w + .06, w + .13, w + .20)] for q in (math.pi * (.02 + .96 * i / 24) for i in range(25))]
        m.grid(rows, 'black', flip=s < 0), m.grid([[add(p, (0, 0, -.006)) for p in q] for q in rows], 'black', flip=s > 0)
        for q in (z0 + .30,):
            J(pad((.05, .018, .07), .006, 'steel'), at=(x1 + .03, s * (w + .012), q)), J(pad((.05, .018, .07), .006, 'steel'), at=(x0 - .03, s * (w + .012), q))
        J(pad((.05, .24, .12), .015, 'black'), at=(x1 - .03, s * (w - .02), z0 - .10))
        for dy, mat in ((-.07, 'redlens'), (.0, 'amber'), (.07, 'redlens')):
            J(pad((.016, .062, .09), .008, mat), at=(x1 - .058, s * (w - .02) + dy, z0 - .10))
        J(pad((.05, .014, .035), .005, 'amber'), at=(.55, s * (w + .008), z0 - .025)), J(pad((.008, .05, .05), .003, 'amber'), at=(x0 + .02, s * (w - .08), z0 - .02))
    for x in (x0, x1):
        slab(m, x - math.copysign(.022, x), x, -w, w, z0, z1, 'galvanised', .006), slab(m, x - math.copysign(.03, x), x + math.copysign(.012, x), -w, w, z1 - .02, z1 + .018, 'galvanised', .010)
        for y in (-.3, 0, .3):
            slab(m, x, x + math.copysign(.014, x), y - .02, y + .02, z0, z1 - .02, 'galvanised', .005)
    J(pad((.010, .40, .11), .004, 'plate'), at=(x1 - .022, 0, z0 + .16)), J(letters(' '.join(number('trailer')), (x1 - .0282, 0, z0 + .16), .060, -1)), rod(m, (-.02, -w - .1, r), (-.02, w + .1, r), .028, 'galvanised', 14)
    slab(m, x0 + .95, x1 + .3, -.035, .035, z0 - .13, z0 - .06, 'galvanised', .010)
    for s in (-1, 1):
        rod(m, (x0 - .15, s * .48, z0 - .07), (x0 + .55, s * .03, z0 - .09), .022, 'galvanised', 10), J(tube([(-.35, s * .5, r + .06), (-.02, s * .5, r + .03), (.32, s * .5, r + .06)], .018, 'black', 8))
    J(pad((.24, .075, .08), .02, 'black', n=5), at=(x0 + 1.02, 0, z0 - .08)), J(lathe([(.032, -.05), (.038, 0), (.030, .03), (0, .036)], 'steel', 24, 'z'), at=(x0 + 1.11, 0, z0 - .08)), rod(m, (x0 + .96, 0, z0 - .05), (x0 + 1.10, 0, z0 + .03), .010, 'orangetrim')
    rod(m, (x0 + .60, .09, .13), (x0 + .60, .09, .66), .021, 'galvanised', 14), rod(m, (x0 + .60, .09, .66), (x0 + .70, .09, .68), .007, 'steel'), J(lathe([(0, -.024), (.05, -.024), (.078, -.02), (.082, 0), (.078, .02), (.05, .024), (0, .024)], 'rubber', 32), at=(x0 + .585, .09, .082)), J(pad((.045, .085, .10), .012, 'galvanised'), at=(x0 + .60, .09, .155))
    w_ = wheel(r, .165, .145, 5, 'other', 'galvanised', .01)
    J(slim(Mesh().join(w_), 9000).part('wheel'))
    return m, [('wheel_l', 'wheel', (-.02, w + .108, r), False), ('wheel_r', 'wheel', (-.02, -w - .108, r), True)]


def quad_bike():
    m, r = Mesh(), .30
    J, fx, rx = m.join, .63, -.62
    J(loft([(-.40, .62, .10, .09, 3), (-.10, .72, .13, .11, 3), (.18, .78, .14, .11, 3), (.40, .74, .12, .10, 2.8), (.50, .70, .06, .06, 2.4)], 'paint', 40, 30)), J(loft([(-.72, .78, .10, .035, 3), (-.55, .79, .15, .050, 3), (-.20, .79, .14, .050, 3), (.04, .84, .09, .040, 2.8), (.10, .855, .05, .02, 2.4)], 'saddle', 40, 30))
    J(loft([(-.25, .42, .14, .15, 3.5), (.0, .42, .17, .17, 3.5), (.22, .42, .13, .14, 3.5)], 'enginecase', 32, 20))
    J(loft([(.34, .70, .14, .07, 3), (.60, .72, .19, .085, 3), (.80, .66, .16, .075, 3), (.90, .62, .10, .04, 2.6)], 'paint', 40, 28))
    for s in (-1, 1):
        for x in (fx, rx):
            rows = []
            for i in range(25):
                q = math.pi * (.10 + .80 * i / 24)
                e = 1 - .30 * abs(i / 12 - 1) ** 5
                rows.append([(x + (r + .085) * 1.12 * math.cos(q), s * (.17 + (.44 * e) * j / 32), r + (r + .085) * math.sin(q) * (1 - .05 * (j / 32) ** 3) + .004 * math.exp(-((j / 32 - .30) / .06) ** 2) + .004 * math.exp(-((j / 32 - .72) / .06) ** 2)) for j in range(33)])
            m.grid(rows, 'paint', flip=s < 0), m.grid([[add(p, (0, 0, -.006)) for p in q] for q in rows], 'black', flip=s > 0), J(tube([q[-1] for q in rows], .010, 'black', 8))
            J(tube([(x + .10, s * .16, .36), (x, s * .42, r)], .016, 'frame', 10)), J(tube([(x - .10, s * .16, .36), (x, s * .42, r)], .016, 'frame', 10)), J(tube([(x, s * .17, .48), (x, s * .42, r + .06)], .014, 'frame', 10))
            p0, p1 = (x + .02, s * .20, .66), (x + .02, s * .36, .36)
            d = add(p1, p0, -1)
            rod(m, p0, p1, .012, 'steel', 12), J(tube([add(add(add(p0, d, .1 + .75 * i / 80), (1, 0, 0), .028 * math.cos(i * .55)), (0, 1, 0), .028 * math.sin(i * .55)) for i in range(81)], .0055, 'orangetrim', 7))
        slab(m, -.22, .28, s * .17, s * .44, .30, .325, 'black', .010)
        for i in range(6):
            slab(m, -.18 + i * .08, -.165 + i * .08, s * .20, s * .42, .322, .334, 'alloy', .003, 2)
        turn_ = lambda p: (p[0] * .88 - p[2] * .47, p[1], p[0] * .47 + p[2] * .88)
        for prof, mat in (([(.050, -.03), (.058, -.01), (.058, .014), (.051, .018)], 'black'), ([(.051, .014), (.044, .004), (.024, -.012), (0, -.016)], 'chrome'), ([(.016, -.012), (.014, .002), (0, .006)], 'bulb'), ([(.051, .013), (.034, .020), (0, .023)], 'lens')):
            o = lathe(prof, mat, 32, 'x')
            o.v, o.n = [turn_(p) for p in o.v], [turn_(p) for p in o.n]
            J(o, at=(.872, s * .118, .752))
        J(pad((.03, .08, .045), .012, 'redlens'), at=(rx - .43, s * .22, .60))
        c = (.34, 0, 1.00)
        g0, g1 = (.29, s * .24, 1.06), (.24, s * .385, 1.05)
        J(tube(bend([(.33, 0, .99), (.34, s * .08, 1.02), g0, g1], radius=.05), .0112, 'black', 14)), J(tube([add(g0, add(g1, g0, -1), .1 + .9 * i / 34) for i in range(35)], [.0175 - .0014 * (i % 2) for i in range(35)], 'grip', 16)), J(tube(bend([add(g0, (.03, 0, 0)), add(g0, (.065, s * .04, -.01)), add(g1, (.06, 0, -.012))], radius=.03), .006, 'alloy', 10)), J(pad((.04, .06, .045), .012, 'black'), at=add(g0, (0, -s * .01, 0)))
    J(pad((.10, .15, .07), .025, 'black', n=5), at=(.35, 0, 1.03)), J(pad((.05, .10, .04), .008, 'gloss'), at=(.325, 0, 1.062)), rod(m, (.36, 0, .70), (.34, 0, 1.0), .022, 'black', 14)
    for x0, x1, z, k in ((.44, .86, .87, 1), (-.60, -1.02, .86, -1)):
        J(tube(bend([(x0, -.30, z), (x1, -.30, z), (x1, .30, z), (x0, .30, z), (x0, -.30, z)], radius=.05), .0105, 'frame', 10))
        for i in range(1, 6):
            rod(m, (x0 + (x1 - x0) * i / 6, -.30, z), (x0 + (x1 - x0) * i / 6, .30, z), .0075, 'frame')
        for s in (-1, 1):
            rod(m, (x0 + .1 * k, s * .22, z), (x0 + .1 * k, s * .20, z - .15), .010, 'frame'), rod(m, (x1 - .06 * k, s * .22, z), (x1 - .12 * k, s * .20, z - .18), .010, 'frame')
    J(tube(bend([(.86, -.20, .42), (1.0, -.20, .48), (1.02, -.18, .66), (1.02, .18, .66), (1.0, .20, .48), (.86, .20, .42)], radius=.06), .016, 'frame', 12)), rod(m, (1.01, -.20, .52), (1.01, .20, .52), .014, 'frame'), J(tube([(-.30, -.19, .52), (-.50, -.20, .56), (-.86, -.20, .60), (-.90, -.20, .60)], [.03, .055, .055, .035], 'alloy', 24))
    for x in (fx, rx):
        rod(m, (x, -.44, r), (x, .44, r), .018, 'castiron', 12), slab(m, x - .14, x + .14, -.17, .17, .30, .50, 'frame', .03)
    a = lugged(r, .24, .155, 20, .020).join(disc_wheel(.155, .20, .03, 'rimblack', .045, 4)).part('wheel')
    J(slim(a, 9500))
    return m, [(f'wheel_{n}_{e}', 'wheel', (x, k * .50, r), k < 0) for n, x in (('front', fx), ('rear', rx)) for e, k in (('l', 1), ('r', -1))]


def golf_cart():
    m, r = Mesh(), .225
    J, fx, rx = m.join, .86, -.80
    J(loft([(.62, .52, .50, .20, 4), (.80, .55, .54, .25, 4), (1.00, .52, .52, .23, 3.6), (1.16, .46, .44, .15, 3.2), (1.22, .42, .34, .07, 2.8)], 'paint', 56, 34)), J(loft([(-1.16, .52, .44, .14, 3.4), (-1.05, .55, .55, .20, 4), (-.60, .56, .57, .23, 5), (-.30, .52, .55, .19, 5), (-.24, .48, .52, .14, 5)], 'paint', 56, 34))
    slab(m, .72, -.40, -.52, .52, .255, .30, 'carpet', .015)
    for i in range(12):
        slab(m, .60 - i * .055, .575 - i * .055, -.48, .48, .298, .308, 'rubber', .003, 2)
    for s in (-1, 1):
        slab(m, .74, -.42, s * .50, s * .56, .245, .315, 'trim', .02), J(pad((.46, .52, .12), .045, 'tanleather', puff=.012, n=7), at=(-.52, s * .275, .83)), J(pad((.10, .52, .36), .045, 'tanleather', puff=.012, n=7), at=(-.83, s * .275, 1.12)), J(tube(bend([(-.72, s * .555, .80), (-.70, s * .565, 1.0), (-.44, s * .565, 1.0), (-.42, s * .555, .80)], radius=.05), .012, 'black', 10))
        J(tube(bend([(.72, s * .48, .74), (.52, s * .50, 1.30), (.42, s * .50, 1.80)], radius=.2), .017, 'black', 12)), J(tube(bend([(-1.02, s * .50, .66), (-.98, s * .50, 1.30), (-.92, s * .50, 1.80)], radius=.2), .017, 'black', 12))
        J(loft([(1.10, .575, .03, .04, 2.4), (1.176, .556, .096, .068, 2.6), (1.236, .50, .036, .03, 2.4)], 'gloss', 24, 16, y=s * .235)), J(loft([(1.12, .575, .02, .03, 2.4), (1.18, .555, .085, .058, 2.6), (1.245, .50, .03, .025, 2.4)], 'lens', 24, 16, y=s * .235)), J(loft([(1.14, .575, .015, .02, 2.4), (1.18, .555, .064, .042, 2.6), (1.225, .51, .018, .014, 2.4)], 'bulb', 24, 16, y=s * .235)), J(pad((.03, .13, .06), .02, 'redlens', n=5), at=(-1.135, s * .34, .60))
        for x in (fx, rx):
            m.join(tube([(x + (r + .05) * math.cos(q), s * .555, r + (r + .05) * math.sin(q)) for q in (math.pi * (.0 + i / 24) for i in range(25))], .022, 'trim', 10))
            J(lathe([(0, 0), (r + .045, 0)][::-1], 'liner', 40), at=(x, s * .562, r), mirror=s < 0)
        J(lathe([(.045, 0), (.045, .02), (0, .02)], 'black', 20, 'z'), at=(.40, s * .30, .955))
    slab(m, -.30, -.98, -.52, .52, .74, .78, 'black', .015), rod(m, (-.86, -.50, 1.10), (-.86, .50, 1.10), .016, 'black')
    J(pad((1.72, 1.16, .07), .034, 'cream', n=8, puff=.02), at=(-.26, 0, 1.84)), J(pad((.30, 1.0, .16), .06, 'plastic', n=6), at=(.62, 0, .88)), J(pad((.24, .30, .02), .008, 'black'), at=(.52, -.28, .965))
    m.grid([[(.70, y, .80) for y in (-.47, 0, .47)], [(.515, y, 1.31) for y in (-.485, 0, .485)], [(.425, y, 1.79) for y in (-.485, 0, .485)]], 'glass', flip=False), rod(m, (.515, -.49, 1.31), (.515, .49, 1.31), .009, 'black')
    J(steering(.17), at=(.32, .27, 1.05)), rod(m, (.55, .27, .85), (.33, .27, 1.04), .022, 'black', 12), slab(m, .56, .52, .14, .24, .33, .40, 'black', .01), slab(m, .56, .52, .30, .42, .33, .40, 'black', .01)
    for s in (-1, 1):                            # golf bags
        J(tube([(-1.24, s * .24, .52), (-1.27, s * .24, .62), (-1.32, s * .24, 1.20), (-1.325, s * .24, 1.30)], [.10, .125, .125, .135], 'moquette' if s > 0 else 'leather', 28))
        for k in range(6):
            a, b = .07 * math.cos(k * 1.05), .07 * math.sin(k * 1.05)
            rod(m, (-1.32 + a * .6, s * .24 + b, 1.15), (-1.345 + a, s * .24 + b * 1.3, 1.50 + .03 * (k % 3)), .006, 'steel'), J(loft([(-1.40 + a, 1.52 + .03 * (k % 3), .012, .018, 2.4), (-1.35 + a, 1.53 + .03 * (k % 3), .022, .030, 2.4), (-1.30 + a, 1.53 + .03 * (k % 3), .012, .020, 2.4)], 'steel' if k % 2 else 'black', 14, 10, y=s * .24 + b * 1.3))
    slab(m, -1.10, -1.40, -.42, .42, .44, .48, 'black', .015), J(tube(bend([(-1.15, -.42, .46), (-1.40, -.42, .60), (-1.40, .42, .60), (-1.15, .42, .46)], radius=.05), .012, 'black', 10))
    for x in (fx, rx):
        rod(m, (x, -.46, r), (x, .46, r), .030, 'castiron', 14)
    J(slim(Mesh().join(wheel(r, .125, .19, 10, 'other', 'alloy', .015)), 9000).part('wheel'))
    return m, [(f'wheel_{n}_{e}', 'wheel', (x, k * .49, r), k < 0) for n, x in (('front', fx), ('rear', rx)) for e, k in (('l', 1), ('r', -1))]


def forklift():
    m = Mesh()
    J, fx, rx, fr, rr = m.join, .62, -.82, .33, .26
    J(loft([(-1.32, .70, .44, .34, 5), (-1.20, .70, .53, .40, 5), (-.80, .74, .55, .40, 6), (-.52, .72, .54, .38, 6)], 'counterweight', 48, 28)), J(loft([(-.98, 1.10, .40, .10, 5), (-.60, 1.09, .42, .10, 5), (-.16, 1.06, .42, .10, 5)], 'paint', 40, 20))
    slab(m, .68, -.62, -.52, .52, .30, .52, 'paint', .03, 4), slab(m, .45, -.20, -.50, .50, .515, .53, 'rubber', .004), slab(m, .68, .52, -.46, .46, .50, 1.02, 'paint', .04, 4), J(pad((.16, .84, .10), .04, 'plastic', n=5), at=(.52, 0, 1.06))
    for s in (-1, 1):
        J(tube(bend([(.60, s * .46, 1.0), (.42, s * .46, 1.75), (.28, s * .46, 2.12), (-.90, s * .46, 2.12), (-1.02, s * .46, 1.02)], radius=.12), .030, 'black', 14)), slab(m, .30, -.22, s * .50, s * .60, .26, .30, 'black', .01)
        J(pad((.09, .13, .11), .03, 'black', n=5), at=(.50, s * .40, 1.94)), J(lathe([(.045, 0), (.035, .012), (0, .016)], 'bulb', 24, 'x'), at=(.545, s * .40, 1.94)), J(pad((.05, .10, .16), .015, 'redlens'), at=(-1.03, s * .46, 1.52))
        rows = [[(fx + (fr + .05) * math.cos(q), s * y, fr + (fr + .05) * math.sin(q)) for y in (.40, .50, .58)] for q in (math.pi * (.02 + .9 * i / 20) for i in range(21))]
        m.grid(rows, 'paint', flip=s < 0), m.grid([[add(p, (0, 0, -.01)) for p in q] for q in rows], 'black', flip=s > 0)
        # Mast channels, chains, tilt rams
        for y, d, z1 in ((.36, 0, 2.12), (.29, .012, 2.06)):
            slab(m, .96 + d, .99 + d, s * (y - .045), s * (y + .02), .10, z1, 'black', .006), slab(m, .84 + d, .87 + d, s * (y - .045), s * (y + .02), .10, z1, 'black', .006), slab(m, .84 + d, .99 + d, s * (y + .005), s * (y + .02), .10, z1, 'black', .004)
        rod(m, (.915, s * .20, .14), (.915, s * .20, 1.42), .034, 'black', 18), rod(m, (.915, s * .20, 1.42), (.915, s * .20, 2.0), .024, 'chrome', 18), rod(m, (.40, s * .44, .56), (.86, s * .36, .82), .028, 'black', 14)
        for k in range(48):
            J(pad((.010, .022, .024), .003, 'chain', n=2), at=(1.01, s * .115, .42 + k * .033))
        # Forks
        slab(m, 1.045, 1.09, s * .20 - .055, s * .20 + .055, .06, .68, 'steelgrey', .008), J(loft([(1.05, .066, .055, .022, 6), (1.60, .062, .055, .018, 6), (2.02, .056, .050, .012, 5), (2.14, .052, .032, .006, 4)], 'steelgrey', 28, 20, y=s * .20))
    for z in (.12, 1.05, 2.08):
        slab(m, .85, .93, -.38, .38, z, z + .07, 'black', .008)
    for z in (.20, .58):
        slab(m, 1.0, 1.05, -.50, .50, z, z + .10, 'black', .008)
    for i in range(9):
        rod(m, (1.03, -.44 + .11 * i, .66), (1.03, -.44 + .11 * i, 1.22), .009, 'black', 6)
    slab(m, 1.02, 1.04, -.46, .46, 1.20, 1.24, 'black', .006), slab(m, 1.02, 1.04, -.46, -.42, .30, 1.22, 'black', .006), slab(m, 1.02, 1.04, .42, .46, .30, 1.22, 'black', .006)
    for i in range(8):
        slab(m, .22 - i * .145, .18 - i * .145, -.46, .46, 2.10, 2.14, 'black', .008)
    J(seat('leather', .46), at=(-.42, 0, .98)), J(steering(.16), at=(.16, 0, 1.28)), rod(m, (.42, 0, 1.0), (.17, 0, 1.27), .030, 'black', 12)
    for k in range(3):
        rod(m, (.40, -.24 - .06 * k, 1.08), (.36, -.24 - .06 * k, 1.24), .006, 'steel'), J(lathe([(0, -.018), (.014, -.010), (.016, 0), (.012, .014), (0, .018)], 'black', 16, 'z'), at=(.355, -.24 - .06 * k, 1.255))
    J(lathe([(.055, 0), (.055, .02), (.048, .03), (.046, .10), (.03, .125), (0, .13)], 'amber', 28, 'z'), at=(-.78, .34, 2.15)), J(tube([(-1.02, 0, 1.36), (-1.0, 0, 1.36), (-.50, 0, 1.36), (-.48, 0, 1.36)], [.10, .155, .155, .10], 'galvanised', 32))
    for x in (-.88, -.62):
        J(tube([(x, .162 * math.cos(q), 1.36 + .162 * math.sin(q)) for q in (2 * math.pi * i / 30 for i in range(30))], .009, 'black', 8, closed=True)), slab(m, x - .03, x + .03, -.12, .12, 1.18, 1.22, 'black', .01)
    a = lugged(fr, .24, .20, 26, .012).join(disc_wheel(.20, .20, .03, 'white', .06, 6)).part('wheel_front')
    b = lugged(rr, .18, .155, 24, .010).join(disc_wheel(.155, .15, .02, 'white', .05, 5)).part('wheel_rear')
    J(slim(a, 8000)), J(slim(b, 7000))
    return m, [(f'wheel_{n}_{e}', f'wheel_{n}', (x, k * y, r), k < 0) for n, x, y, r in (('front', fx, .49, fr), ('rear', rx, .455, rr)) for e, k in (('l', 1), ('r', -1))]


def rowing_boat():
    """Clinker-built wooden boat with overlapping planks, ribs, thwarts and oars."""
    m = Mesh()
    J = m.join
    beam = spline([(-1.75, .50), (-1.2, .62), (-.3, .70), (.6, .62), (1.3, .36), (1.70, .13), (1.86, .015)])
    sheer, keel = spline([(-1.75, .60), (-.4, .52), (.8, .57), (1.86, .78)]), spline([(-1.75, .16), (-1.2, .08), (0, .05), (1.0, .07), (1.6, .20), (1.86, .46)])
    full = spline([(-1.75, 2.2), (0, 2.5), (1.2, 1.7), (1.86, 1.15)])
    nx, planks = 60, 8

    def side(x, t, d=0.):
        """Point on the hull at girth t, 0 at the keel and 1 at the rail."""
        q = t * math.pi / 2
        p = full(x)
        return (x, max(beam(x) * math.sin(q) ** (2 / p) - d, .0), sheer(x) - (sheer(x) - keel(x)) * max(math.cos(q), 0) ** (2 / p) + d * .6 * math.cos(q))
    xs = [-1.75 + 3.61 * i / nx for i in range(nx + 1)]
    for s in (1, -1):
        for k in range(planks):
            t0, t1 = k / planks, (k + 1) / planks
            mat = 'plank1' if k % 2 else 'plank2'
            out = [[side(x, t0 - .035 if k else 0, .0), side(x, (t0 + t1) / 2, .005), side(x, t1, .010)] for x in xs]
            inn = [[side(x, t0, .012), side(x, (t0 + t1) / 2, .017), side(x, t1, .022)] for x in xs]
            f = lambda rows: [[(a, b * s, c) for a, b, c in r] for r in rows]
            m.grid(f(out), 'boatpaint' if k < planks - 1 else 'varnish', flip=s < 0), m.grid(f(inn), mat, flip=s > 0), m.grid(f([[a[0], b[0]] for a, b in zip(out, inn)]), mat, flip=s < 0)
        rail = [(x, s * (side(x, 1)[1] - .002), side(x, 1)[2] + .004) for x in xs]
        J(tube(rail, .020, 'varnish', 10)), J(tube([(x, s * max(side(x, .90, .025)[1], .0), side(x, .90)[2]) for x in xs[4:-4]], .013, 'varnish', 8))
        for i in range(15):                      # steamed ribs
            x = -1.55 + i * .20
            J(tube([(p[0], p[1] * s, p[2]) for p in (side(x, .06 + .92 * j / 16, .026) for j in range(17))], .010, 'plank2', 6))
            for k in range(1, planks):
                p = side(x, (k + .02) / planks, -.001)
                J(lathe([(.006, 0), (0, .003)], 'copper', 6), at=(p[0], p[1] * s, p[2]), mirror=s < 0)
        x, z = -.12, sheer(-.12)
        J(pad((.16, .045, .035), .010, 'varnish'), at=(x, s * (beam(x) - .010), z + .032)), J(lathe([(.010, 0), (.010, .05)], 'galvanised', 12, 'z'), at=(x, s * (beam(x) - .010), z + .045))
        J(tube([(x + .032 * math.sin(q), s * (beam(x) - .010), z + .128 - .040 * math.cos(q)) for q in (-2.5 + 5.0 * i / 20 for i in range(21))], .0065, 'galvanised', 8))
        # Oar resting across the thwarts
        a, b = (-1.52, s * .20, .475), (.75, s * .13, .54)
        J(tube([a, add(a, add(b, a, -1), .05), add(a, add(b, a, -1), .055), add(a, add(b, a, -1), .85), b], [.017, .017, .023, .019, .017], 'varnish', 14))
        J(loft([(.71, .539, .018, .017, 2), (.83, .543, .045, .010, 2.4), (1.03, .549, .066, .007, 3), (1.19, .553, .068, .006, 3.4), (1.23, .554, .056, .004, 3)], 'white', 28, 22, y=s * .125)), J(tube([add(a, add(b, a, -1), .50), add(a, add(b, a, -1), .60)], .0235, 'leather', 14))
    # Transom, stem, keel, thwarts and floor
    end = [side(-1.75, t / 24) for t in range(25)]
    edge = [(p[0], -p[1], p[2]) for p in reversed(end)] + end[1:]
    c = (-1.75, 0, .42)
    m.grid([[c] * len(edge), edge], 'varnish', flip=True), m.grid([[add(c, (.024, 0, 0))] * len(edge), [add(p, (.024, 0, 0)) for p in edge]], 'varnish'), J(tube([edge[0], (-1.752, 0, .605), edge[-1]], .016, 'varnish', 8))
    J(tube([(x, 0, keel(x) - .012) for x in xs], .020, 'varnish', 8)), J(tube([(1.84, 0, .43), (1.872, 0, .60), (1.885, 0, .83)], [.022, .024, .020], 'varnish', 10))
    for x, w in ((-1.42, .40), (-.45, .26), (.62, .24)):
        b = beam(x) - .055
        for k in range(2 if w < .3 else 3):
            n = 2 if w < .3 else 3
            slab(m, x - w / 2 + w * k / n + .004, x - w / 2 + w * (k + 1) / n - .004, -b, b, .405, .430, 'plank1' if k % 2 else 'plank2', .005)
    for y in (-.21, -.105, 0, .105, .21):
        slab(m, -1.35, .95, y - .045, y + .045, .128, .143, 'plank2' if abs(y) in (0, .21) else 'plank1', .004)
    J(lathe([(.030, 0), (.030, .008), (.012, .012), (0, .012)], 'steel', 20, 'x'), at=(1.86, 0, .66)), J(tube([(1.90 + .024 * math.cos(q), 0, .64 + .024 * math.sin(q)) for q in (2 * math.pi * i / 24 for i in range(24))], .005, 'steel', 8, closed=True))
    rope = [(1.40 + (.10 + .0 * i) * math.cos(i * .5), .10 * math.sin(i * .5), .315 + i * .00065) for i in range(100)]
    J(tube(rope, .008, 'rope', 8))
    return m, []


def wheelchair():
    m, r, c = Mesh(), .305, .095
    J, rx, fx = m.join, -.10, .36
    for s in (-1, 1):
        y = s * .235
        J(tube(bend([(-.24, y, 1.0), (-.215, y, .90), (-.20, y, .20), (.24, y, .20), (.29, y, .50), (-.20, y, .50)], radius=.05), .0125, 'frameblue', 14)), J(tube([(-.36, y, .945), (-.30, y, .950), (-.235, y, .935)], .0125, 'frameblue', 14)), J(tube([(-.37 + .0035 * i, y, .9455) for i in range(33)], [.0185 - .0014 * (i % 2) for i in range(33)], 'grip', 16))
        J(tube(bend([(-.19, y, .69), (.12, y, .69), (.16, y, .64), (.16, y, .50)], radius=.05), .0105, 'frameblue', 12)), J(pad((.27, .055, .035), .014, 'leather', n=5), at=(-.04, y, .712)), J(pad((.29, .006, .17), .003, 'black'), at=(-.02, y - s * .012, .60))
        J(tube(bend([(.27, y, .47), (.35, y * .92, .42), (.45, y * .72, .13), (.50, y * .70, .115)], radius=.05), .0110, 'frameblue', 12)), J(pad((.15, .16, .012), .005, 'black', n=4), at=(.50, y * .50, .105)), J(tube(bend([(.37, y * .92, .36), (.345, 0, .335), (.37, -y * .92, .36)], radius=.1), .012, 'black', 8)) if s > 0 else None
        J(tube([(-.20, y, .24), (.23, -y, .48)], .0100, 'frameblue', 12)), rod(m, (-.20, y, .48), (.24, y, .48), .0100, 'frameblue', 12)
        J(tube([(fx - .03, y, .195), (fx - .03, y, .275)], .016, 'black', 14)), rod(m, (.23, y, .235), (fx - .03, y, .235), .012, 'frameblue', 12)
        for k in (-1, 1):
            J(tube(bend([(fx - .03, y + k * .002, .195), (fx - .035, y + k * .024, .18), (fx - .055, y + k * .024, c)], radius=.02), .006, 'alloy', 10))
        rod(m, (rx, y, r), (rx, s * .285, r), .010, 'steel', 12), J(pad((.05, .016, .08), .006, 'black'), at=(rx, y, r)), J(tube(bend([(.08, y + s * .02, .47), (.11, y + s * .045, .56), (.10, y + s * .045, .60)], radius=.02), .007, 'black', 10)), rod(m, (.07, y, .47), (.075, y + s * .06, .47), .007, 'steel')
    seat_ = [[(-.20 + .46 * i / 12, .225 * j / 8, .505 - .022 * (1 - (j / 8) ** 2)) for j in range(-8, 9)] for i in range(13)]
    m.grid(seat_, 'cloth', flip=True), m.grid([[add(p, (0, 0, -.004)) for p in q] for q in seat_], 'cloth'), J(pad((.42, .41, .055), .025, 'cloth', puff=.012, n=8), at=(.03, 0, .525))
    back = [[(-.205 - .028 * (1 - (j / 8) ** 2) - .012 * i / 12, .225 * j / 8, .56 + .37 * i / 12) for j in range(-8, 9)] for i in range(13)]
    m.grid(back, 'cloth'), m.grid([[add(p, (-.004, 0, 0)) for p in q] for q in back], 'cloth', flip=True)
    w = bike_wheel(r, .028, 28).join(tube([(.262 * math.cos(q), .040, .262 * math.sin(q)) for q in (2 * math.pi * i / 72 for i in range(72))], .0085, 'alloy', 12, closed=True))
    for k in range(6):
        q = 2 * math.pi * k / 6
        rod(w, (.262 * math.cos(q), .040, .262 * math.sin(q)), (.268 * math.cos(q), .010, .268 * math.sin(q)), .004, 'steel', 6)
    J(slim(w, 17000).part('wheel_rear')), J(cast_wheel(c, .030, .062, 5, 'rimblack', False).part('wheel_front'))
    return m, [(f'wheel_{n}_{e}', f'wheel_{n}', (x, k * y, z), k < 0 and n == 'rear') for n, x, y, z in (('front', fx - .055, .235, c), ('rear', rx, .285, r)) for e, k in (('l', 1), ('r', -1))]


def coat(r, g, b, rough=.36, metal=.1, c=1):
    return {'paint': ((r, g, b), rough, metal, dict(coat=c))}


THINGS = {
    'farm-tractor': (farm_tractor, 'Farm tractor', ['tractor', 'farm', 'agriculture', 'machine'], coat(.018, .16, .035)),
    'electric-scooter': (kick_scooter, 'Electric kick scooter', ['scooter', 'electric', 'kick scooter', 'city'], {}),
    'skateboard': (skateboard, 'Skateboard', ['skateboard', 'board', 'sport', 'street'], {}),
    'wheelbarrow': (wheelbarrow, 'Wheelbarrow', ['wheelbarrow', 'garden', 'building site', 'tool'], coat(.03, .20, .07, .45, 0, .5)),
    'box-trailer': (box_trailer, 'Car box trailer', ['trailer', 'box', 'towing', 'galvanised'], {}),
    'quad-bike': (quad_bike, 'Quad bike', ['quad', 'atv', 'off-road', 'farm'], coat(.45, .018, .012)),
    'golf-cart': (golf_cart, 'Golf cart', ['golf cart', 'buggy', 'electric', 'resort'], coat(.62, .62, .56, .35, 0)),
    'forklift': (forklift, 'Forklift truck', ['forklift', 'warehouse', 'lift truck', 'industrial'], {**coat(.78, .30, .008, .40, 0), 'counterweight': ((.035, .036, .038), .5, .1, dict(coat=.4))}),
    'rowing-boat': (rowing_boat, 'Wooden rowing boat', ['boat', 'rowing', 'wooden', 'lake', 'oars'], {}),
    'wheelchair': (wheelchair, 'Wheelchair', ['wheelchair', 'mobility', 'hospital', 'medical'], {'frameblue': ((.02, .06, .22), .3, .6, dict(coat=1))}),
}


if __name__ == '__main__':
    from finish import write
    for id in sys.argv[1:] or THINGS:
        make, title, tags, colours = THINGS[id]
        body, copies = make()
        loose = {c[1] for c in copies}
        moving = sum(len([t for t in body.t if t[3].endswith('@' + p)]) * sum(c[1] == p for c in copies) for p in loose)
        still = [t for t in body.t if '@' not in t[3]]
        if moving + len(still) > 97500:
            fixed, parts = Mesh(), Mesh()
            for o, some in ((fixed, still), (parts, [t for t in body.t if '@' in t[3]])):
                o.v, o.n, o.uv, o.t = list(body.v), list(body.n), dict(body.uv), some
            body = slim(fixed, 97500 - moving).join(parts)
        write(body, id, title, ['vehicle', *tags], {p: (0, 0, 0) for p in loose}, copies, colours)
