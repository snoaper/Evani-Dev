"""House plants. Usage: python house.py [id ...]"""
import math
import sys
import numpy as np
from botany import *

ALL = {}


def plant(id, title, tags, seed=1, tex=2048):
    def deco(fn):
        def go():
            real.reset()
            fn(np.random.default_rng(seed))
            real.export('plants', id, title, tags + ['plant', 'house plant', 'potted'], tex=tex)
        ALL[id] = go
        return fn
    return deco


@plant('snake-plant', 'Snake plant in a concrete pot', ['sansevieria', 'mother in law tongue', 'succulent'], 3)
def snake(r):
    z, rad = pot(r, 'concrete', .13, .22, saucer=False)
    w = profile(.14, .52)

    def bands(c, X, Y, W, s, low, mid, r):
        wav = Y * 34 + 1.1 * low + .5 * mid + 1.4 * np.sin(X * 3 + low)
        b = np.clip(np.sin(wav) * 1.5 + .35 * mid, 0, 1)[..., None]
        c = c * (1 - b) + hexc('8c9b78') * b
        e = np.clip((np.abs(X) / W - .80 + .03 * mid) * 14, 0, 1)[..., None]
        return c * (1 - e) + hexc('c9b85a') * e
    m = leaf_maps('snake', w, 4, 1024, veins=9, parallel=True, dark='1d3520', light='38573a', vein='3f5a3c',
                  vein_w=.01, mid_w=.001, relief=.5, rough=.36, paint=bands, net=0, brown=.5)
    g = Geo(real.material('snake-leaf', maps=m))
    for i in range(19):
        a, q = i * 2.4, rad * .62 * math.sqrt((i + .5) / 19)
        at = [math.cos(a) * q, math.sin(a) * q, z - .02]
        lean = .08 + .28 * q / rad + r.uniform(-.05, .05)
        d = unit([math.cos(a) * lean, math.sin(a) * lean, 1])
        L = r.uniform(.38, .78) * (1.1 - .45 * q / rad)
        leaf(g, at, d, side_of(d, a * 1.3), L, .062 * (.8 + L * .4), w, r, droop=-.1 + .25 * lean, fold=.55,
             wave=.07, twist=r.uniform(-.8, .8), rows=22, cols=6)
    g.build()


@plant('monstera', 'Monstera deliciosa in a white pot', ['swiss cheese plant', 'tropical'], 5)
def monstera(r):
    z, rad = pot(r, 'white', .16, .27, saucer=False)
    w0 = profile(.42, .75)

    def cut(X, Y, W, s, rr):
        ax = np.abs(X)
        heart = W - ax
        notch = np.hypot(X * .8, (Y - .0) * 1.1) - .10
        f = np.abs(s - np.floor(s) - .5)
        depth = .42 + .12 * np.sin(np.floor(s) * 2.3 + rr.uniform(0, 6))
        width = .13 * np.clip((ax / W - depth) / .35, 0, 1) ** .6
        slit = np.where((Y > .12) & (Y < .93) & (ax / W > depth), (f - width) / 7, 1.)
        hole = np.hypot((ax - .17 * W - .05) / 1.9, f * .16) - .017
        hole = np.where((Y > .2) & (Y < .75), hole, 1.)
        return np.minimum.reduce([heart, notch, slit, hole])
    m = leaf_maps('monstera', w0, 6, 1024, veins=7, rise=.62, dark='173a16', light='2f5a22', vein='7f9a52',
                  vein_w=.010, mid_w=.018, rough=.27, mask=cut, brown=.12, net=1500)
    lg = Geo(real.material('monstera-leaf', maps=m, cutout=True))

    def few(X, Y, W, s, rr):  # young leaves are whole hearts with only two or three splits
        ax = np.abs(X)
        f = np.abs(s - np.floor(s) - .5)
        torn = (Y > .3) & (Y < .72) & (ax / W > .55) & ((np.floor(s) + (X > 0)) % 3 == 0)
        return np.minimum.reduce([W - ax, np.hypot(X * .8, Y * 1.1) - .10, np.where(torn, (f - .10 * np.clip((ax / W - .55) / .3, 0, 1)) / 7, 1.)])
    young = Geo(real.material('monstera-young', maps=leaf_maps(
        'monstera-y', w0, 7, 768, veins=7, rise=.62, dark='24501c', light='4b7a2c', vein='93ab60', vein_w=.010, mid_w=.018, rough=.25,
        mask=few, brown=.03, net=1100), cutout=True))
    sg = Geo(real.material('monstera-stem', color=(.09, .17, .045), rough=.42))
    for i in range(22):
        a, t = i * 2.4 + r.uniform(-.2, .2), i / 21
        base = np.array([math.cos(a) * rad * .25, math.sin(a) * rad * .25, z - .01 + .12 * (1 - t) * r.uniform(.2, 1)])
        lean = .28 + .75 * t
        L = r.uniform(.42, .62) * (1.05 - .3 * t)
        pts, d = bow(base, [math.cos(a) * lean, math.sin(a) * lean, 1], L, .55 + .4 * t, 9, r, .02)
        tube(sg, pts, np.linspace(.0075, .0042, 9), 8)
        out = unit([math.cos(a), math.sin(a), -.35 - .5 * r.random()])
        size = r.uniform(.25, .36) * (1 - .2 * t)
        if t < .28:
            size *= .72
        leaf(young if t < .28 else lg, pts[-1] - out * size * .1, out, side_of(out, r.uniform(-.35, .35)), size, size * .93, w0, r,
             droop=.55, fold=.12, wave=.035, rows=13, cols=10, full=True, cup=.12)
    lg.build()
    young.build()
    sg.build()


def stalked(r, lg, sg, z, rad, n, w, size, ratio, stalk, lean=(.15, .9), bend=.4, thick=.0035, droop=.5, fold=.15,
            wave=.03, full=False, rows=10, cols=4, nod=.35, cup=0., spread=.3, base=0.):
    """Leaves on their own stalks from the soil, older ones lower and wider."""
    for i in range(n):
        t, a = (i + .5) / n, i * 2.4 + r.uniform(-.25, .25)
        out = np.array([math.cos(a), math.sin(a), 0])
        le = lean[0] + (lean[1] - lean[0]) * t
        L = r.uniform(*stalk) * (1.08 - .35 * t)
        pts, d = bow(out * rad * spread * math.sqrt(t) + UP * (z - .01 + base * r.random()), out * le + UP, L, bend * (.5 + t), 8, r, .02)
        tube(sg, pts, np.linspace(thick, thick * .6, 8), 6)
        dd = unit(d * (1 - nod) + out * nod - UP * nod * .5 * t)
        s = r.uniform(*size) * (1 - .15 * t)
        leaf(lg, pts[-1], dd, side_of(dd, r.uniform(-.3, .3)), s, s * ratio, w, r, droop=droop * r.uniform(.6, 1.3), fold=fold,
             wave=wave, full=full, rows=rows, cols=cols, cup=cup)


def cane(r, lg, sg, base, d, L, n, w, size, ratio, thick, start=.25, ang=1.0, droop=.6, fold=.2, stalk=.12, wave=.03, rows=9,
         cols=4, full=False, bend=.1, spin=2.4, sides=10, cup=0., tip=.5):
    """One upright stem with leaves spiralling up it."""
    pts, _ = bow(base, d, L, bend, 12, r, .03)
    tube(sg, pts, np.linspace(thick, thick * .5, 12), sides, .25)
    a0 = r.uniform(0, 6)
    for i in range(n):
        t = start + (1 - start) * (i + 1) / n
        p = np.array([np.interp(t, np.linspace(0, 1, 12), pts[:, j]) for j in range(3)])
        k = min(int(t * 11), 10)
        ax = unit(pts[k + 1] - pts[k])
        o = rot(side_of(ax), ax, a0 + i * spin + r.normal(0, .15))
        a = ang * (1.15 - (1 - tip) * t) * r.uniform(.85, 1.15)
        dd = unit(o * math.sin(a) + ax * math.cos(a))
        s = r.uniform(*size) * (1 - .35 * max(0, t - .75) / .25)
        st, e = bow(p, dd, s * stalk + thick, .1, 4)
        tube(sg, st, np.full(4, thick * .28), 5, .25)
        leaf(lg, st[-1], e, side_of(e, r.normal(0, .12)), s, s * ratio, w, r, droop=droop * r.uniform(.6, 1.3), fold=fold, wave=wave,
             rows=rows, cols=cols, full=full, cup=cup)
    return pts


def green(name='stem', c=(.10, .19, .05), rough=.45):
    return Geo(real.material(name, color=c, rough=rough))


def blade(name, maps, cutout=False):
    g = Geo(real.material(name, maps=maps, cutout=cutout))
    if any(k in name for k in ('petal', 'flower', 'lip', 'sepal', 'spathe', 'beak', 'plume')):
        g.spread = .35
    return g


@plant('fiddle-leaf-fig', 'Fiddle leaf fig', ['ficus lyrata', 'indoor tree'], 21)
def fiddle(r):
    z, rad = pot(r, 'concrete', .17, .30, saucer=False)
    w = lambda y: np.clip(profile(.75, .32)(y) * (1 - .22 * np.exp(-((np.asarray(y) - .36) / .13) ** 2)), 0, 1)
    lg = blade('fig-leaf', leaf_maps('fig', w, 21, 1024, veins=6, rise=.5, dark='24451b', light='46702c', vein='a9bb74', vein_w=.012,
                                     mid_w=.024, rough=.33, relief=1.2, brown=.35))
    sg = Geo(real.material('fig-bark', maps=sf.smooth_bark('fig', rings=.5)))
    for q, (a, h) in enumerate(((0, 1.25), (2.2, 1.0), (4.1, .8))):
        o = np.array([math.cos(a), math.sin(a), 0]) * .035
        cane(r, lg, sg, o + UP * (z - .02), o * 3 + UP, h, 17, w, (.28, .40), .70, .013, .3, .88, .55, .1, .1, .06, 17, 6, cup=.1)
    lg.build(), sg.build()


@plant('rubber-plant', 'Rubber plant with burgundy leaves', ['ficus elastica'], 22)
def rubber(r):
    z, rad = pot(r, 'sage', .14, .25, saucer=False)
    w = profile(.55, .62)
    lg = blade('rubber-leaf', leaf_maps('rubber', w, 22, 1024, veins=22, rise=.12, dark='23321c', light='43532f', vein='84483c',
                                        vein_w=.004, mid_w=.02, rough=.2, relief=.5, net=0, brown=.1))
    sg = green('rubber-stem', (.10, .055, .04))
    for a, h in ((0, .95), (2.1, .78), (4.3, .62)):
        o = np.array([math.cos(a), math.sin(a), 0]) * .04
        cane(r, lg, sg, o + UP * (z - .02), o * 4 + UP, h, 13, w, (.19, .27), .5, .009, .15, .95, .3, .22, .16, .01, 15, 6)
    lg.build(), sg.build()


@plant('peace-lily', 'Peace lily in flower', ['spathiphyllum', 'white flower'], 23)
def lily(r):
    z, rad = pot(r, 'white', .13, .22)
    w = profile(.75, 1.0)
    lg = blade('lily-leaf', leaf_maps('lily', w, 23, 512, veins=13, rise=.5, dark='16360f', light='2f5c1f', vein='4c7334', vein_w=.006,
                                      mid_w=.016, rough=.28, net=0, brown=.2))
    fg = blade('lily-spathe', leaf_maps('spathe', w, 24, 512, veins=8, parallel=True, dark='dcdccb', light='f4f3ea', vein='c9d2ab',
                                        vein_w=.02, mid_w=.02, rough=.5, relief=.5, net=0, brown=.03, petal=True))
    sg, cg = green(), Geo(real.material('spadix', color=(.72, .66, .38), rough=.8))
    stalked(r, lg, sg, z, rad, 46, w, (.2, .32), .33, (.14, .32), (.12, 1.0), .5, .0028, .9, .22, .06, rows=14)
    for i in range(6):
        a = i * 2.4 + .5
        o = np.array([math.cos(a), math.sin(a), 0])
        pts, d = bow(o * rad * .2 + UP * z, o * r.uniform(.1, .4) + UP, r.uniform(.48, .64), .15, 10, r, .01)
        tube(sg, pts, np.linspace(.003, .0022, 10), 8)
        leaf(fg, pts[-1], unit(d + o * .25), side_of(d, r.uniform(-.4, .4)), .14, .085, w, r, droop=-.35, fold=.3, wave=.05, rows=18, cols=8)
        sp, _ = bow(pts[-1], d + o * -.12, .062, 0, 9)
        tube(cg, sp, .0062 * np.sqrt(np.clip(np.sin(np.linspace(.25, 3.0, 9)), .1, 1)), 10)
    lg.build(), fg.build(), sg.build(), cg.build()


@plant('spider-plant', 'Spider plant', ['chlorophytum', 'variegated'], 24)
def spider(r):
    z, rad = pot(r, 'terracotta', .11, .18)
    w = profile(.12, .45)

    def stripe(c, X, Y, W, s, low, mid, rr):
        e = 1 / (1 + np.exp((np.abs(X + .05 * low) / W - .42) * 22))
        return c * (1 - e[..., None]) + hexc('d9deae') * e[..., None]
    lg = blade('spider-leaf', leaf_maps('spider', w, 25, 512, veins=9, parallel=True, dark='2f5a1f', light='5a8a38', vein='a9c47a',
                                        vein_w=.02, mid_w=.02, rough=.42, paint=stripe, net=0, brown=.7))
    sg = green('runner', (.42, .48, .2))
    def tuft(c, n, L, wd, up=1.):
        for i in range(n):
            a, t = i * 2.4, (i + .5) / n
            o = np.array([math.cos(a), math.sin(a), 0])
            d = unit(o * (.25 + 1.1 * t) + UP * up)
            leaf(lg, c + o * .012 * t, d, side_of(d, r.uniform(-.3, .3)), L * r.uniform(.7, 1.1), wd, w, r, droop=2.0 * r.uniform(.6, 1.2), fold=.45,
                 wave=.05, twist=r.uniform(-.8, .8), rows=13, cols=4)
    tuft(np.array([0, 0, z]), 62, .40, .017)
    tuft(np.array([.03, .02, z]), 30, .33, .016)
    for a in (.4, 2.6, 4.5):
        o = np.array([math.cos(a), math.sin(a), 0])
        pts, d = bow(UP * z, o * .8 + UP, r.uniform(.40, .48), 2.4, 16, r, .02)
        pts[:, 2] = np.maximum(pts[:, 2], .02)
        tube(sg, pts, np.full(16, .0014), 5)
        tuft(pts[-1], 16, .13, .010, .3)
    lg.build(), sg.build()


@plant('zz-plant', 'ZZ plant', ['zamioculcas', 'glossy'], 25)
def zz(r):
    z, rad = pot(r, 'black', .13, .22, saucer=False)
    w = profile(.6, .75)
    lg = blade('zz-leaf', leaf_maps('zz', w, 26, 512, veins=7, rise=.7, dark='143010', light='2b5519', vein='3f6b28', vein_w=.007,
                                    mid_w=.02, rough=.16, relief=.5, net=0, brown=.05))
    sg = green('zz-stem', (.11, .17, .05), .4)
    for i in range(17):
        a, t = i * 2.4, (i + .5) / 17
        o = np.array([math.cos(a), math.sin(a), 0])
        L = r.uniform(.45, .72) * (1.05 - .3 * t)
        pts, _ = bow(o * rad * .5 * t + UP * (z - .01), o * (.1 + .55 * t) + UP, L, .55 * t + .15, 14, r, .01)
        tube(sg, pts, np.linspace(.0085, .0025, 14), 8)
        fl = rot(side_of(o * .6 + UP), unit(o * .6 + UP), r.uniform(-.8, .8))
        for k in range(20):
            q = .22 + .78 * (k // 2) / 9.5
            x = min(q, .999) * 13
            p = pts[int(x)] * (1 - x % 1) + pts[int(x) + 1] * (x % 1)
            ax = unit(pts[int(x) + 1] - pts[int(x)])
            sd = unit(fl - ax * np.dot(fl, ax)) * (1 if k % 2 else -1)
            d = unit(sd * .9 + ax * (.55 + .6 * q) + unit(np.cross(ax, fl)) * r.uniform(.15, .5))
            s = r.uniform(.065, .085) * (1 - .35 * abs(q - .6))
            leaf(lg, p, d, np.cross(d, np.cross(ax, sd)) if False else unit(np.cross(d, np.cross(sd, ax))), s, s * .46, w, r, droop=.35, fold=.25, wave=.01, rows=8, cols=4)
    lg.build(), sg.build()


@plant('aloe-vera', 'Aloe vera', ['succulent', 'medicinal'], 26)
def aloe(r):
    z, rad = pot(r, 'terracotta', .11, .19)
    g = blade('aloe-leaf', leaf_maps('aloe', lambda y: np.ones_like(y), 27, 512, veins=6, parallel=True, dark='4a6b45', light='7d9c6c', vein='86a577',
                                     vein_w=.01, mid_w=.001, rough=.42, relief=.3, net=0, brown=.0,
                                     paint=lambda c, X, Y, W, s, low, mid, rr: c + (hexc('c7d3b0') - c) * (np.clip((noise(rr, len(X), len(X) / 70) - 1.9) * 2, 0, .7) * (1 - Y))[..., None]))
    th = Geo(real.material('aloe-spine', color=(.62, .60, .36), rough=.6))
    for i in range(23):
        a, t = i * 2.4 + r.uniform(-.1, .1), (i + .5) / 23
        o = np.array([math.cos(a), math.sin(a), 0])
        L = r.uniform(.24, .36) * (1.0 - .2 * t)
        succulent_leaf(g, th, o * .022 * t + UP * (z + .01), unit(o * (.18 + .95 * t) + UP), L, .042, .015, r, -.45 + r.uniform(-.2, .3), 14, 19)
    g.build(), th.build()


def succulent_leaf(g, th, p, d, L, wide, thick, r, bend, rows=12, spines=0, taper=1.15, variant=None):
    """Fleshy leaf: hollow above, rounded below, with teeth along both edges."""
    s, k = side_of(d), r.integers(4) if variant is None else variant
    a = np.linspace(0, 2 * math.pi, 13)
    P, UV, edge = np.zeros((rows, 13, 3)), np.zeros((rows, 13, 2)), []
    for i in range(rows):
        t = i / (rows - 1)
        up = np.cross(s, d)
        w = max(wide / 2 * (1 - t ** taper) * (.86 + .3 * math.sin(min(t * 4, 1.57))), .0006)
        h = thick * (1 - t * .75) * min(1, w / (wide * .2))
        x, y = np.cos(a) * w, np.sin(a)
        y = np.where(y > 0, y * h * .18 - h * .25 * (1 - np.abs(np.cos(a)) ** 2) + h * .1, y * h * .8)
        P[i] = p + np.outer(x, s) + np.outer(y, up)
        UV[i, :, 0] = (np.abs(a / math.pi - 1) * .9 + .05 + k % 2) / 2
        UV[i, :, 1] = (t * .9 + .05 + 1 - k // 2) / 2
        edge.append((p + s * w, p - s * w, d, s, w))
        d = rot(d, s, -bend / rows)
        p = p + d * L / (rows - 1)
    g.grid(P, UV, tone=leaf_tone(g.n, .6, 0))
    for i in range(spines if th else 0):
        x = .06 + .86 * i / spines * (rows - 1)
        j = min(int(x), rows - 2)
        for q, sgn in ((0, 1), (1, -1)):
            e = edge[j][q] * (1 - x % 1) + edge[j + 1][q] * (x % 1)
            dd = unit(edge[j][3] * sgn + edge[j][2] * .5)
            tube(th, [e - dd * .001, e + dd * .0014, e + dd * .0030], [.0010, .0006, .0001], 4)


@plant('pothos', 'Trailing golden pothos', ['epipremnum', 'devils ivy', 'trailing', 'variegated'], 27)
def pothos(r):
    z, rad = pot(r, 'white', .10, .17, saucer=False)
    w = profile(.42, .85)

    def marble(c, X, Y, W, s, low, mid, rr):
        streak = gaussian_filter(rr.standard_normal(X.shape), (len(X) / 28, len(X) / 80))
        b = np.clip((streak / streak.std() + .5 * low - 1.0) * 1.6, 0, .85)[..., None]
        return c * (1 - b) + hexc('cfd27a') * b
    lg = blade('pothos-leaf', leaf_maps('pothos', w, 28, 512, veins=6, rise=.65, dark='27551a', light='4f8a2c', vein='8fb455', vein_w=.009,
                                        mid_w=.018, rough=.3, paint=marble, net=400, brown=.1))
    sg = green('vine', (.2, .3, .08))
    for i in range(17):
        a = i * 2.4
        o = np.array([math.cos(a), math.sin(a), 0])
        long = i % 3 == 0
        L, turn = r.uniform(.45, .72) if long else r.uniform(.12, .24), r.choice([-1, 1]) * r.uniform(.1, .28)
        p, d, pts = o * rad * .35 + UP * z, unit(o * .9 + UP * 1.1), []
        n = max(5, int(L / .035))
        for k in range(n):
            pts.append(p)
            d = unit(d - UP * (.42 if np.hypot(p[0], p[1]) > .10 else .08) + r.normal(0, .1, 3) * [1, 1, .3])
            if p[2] < .02:  # on the table the vine creeps along in a curve
                d = unit(rot(unit(d * [1, 1, 0]), UP, turn + r.normal(0, .15)) + UP * .02)
            q = p + d * L / n
            q[2] = max(q[2], .012)
            p = q
        tube(sg, pts, np.linspace(.0027, .0018, n), 6)
        for k in range(1, n):
            ax = unit(pts[k] - pts[k - 1])
            ot = unit(o + rot(o, UP, 1.5 if k % 2 else -1.5) * .9 + UP * .55)
            st, e = bow(pts[k], ot, r.uniform(.03, .055), .4, 5)
            tube(sg, st, np.full(5, .0013), 5)
            s = r.uniform(.065, .10)
            dd = unit(o * .45 + e * .4 - UP * .75)
            leaf(lg, st[-1], dd, side_of(dd, r.uniform(-.5, .5)), s, s * .82, w, r, droop=.4, fold=.2, wave=.05, rows=11, cols=4)
    lg.build(), sg.build()


@plant('calathea', 'Striped calathea', ['calathea orbifolia', 'prayer plant'], 28)
def calathea(r):
    z, rad = pot(r, 'black', .13, .2, saucer=False)
    w = profile(.5, .55)

    def stripes(c, X, Y, W, s, low, mid, rr):
        f = np.abs(s - np.floor(s) - .5) * 2
        b = np.clip((f - .5 + .06 * mid) * 6, 0, 1) * np.clip((1 - np.abs(X) / W) * 9, 0, 1)
        return c * (1 - .8 * b[..., None]) + hexc('b4c6a0') * .8 * b[..., None]
    lg = blade('calathea-leaf', leaf_maps('calathea', w, 29, 1024, veins=8, rise=.55, dark='1f4a24', light='37693a', vein='a7bf8f', vein_w=.006,
                                          mid_w=.018, rough=.42, paint=stripes, net=0, brown=.45))
    sg = green()
    stalked(r, lg, sg, z, rad, 34, w, (.16, .25), .82, (.14, .32), (.12, .95), .4, .0032, .7, .1, .05, rows=16, cols=6, nod=.6, cup=.1)
    lg.build(), sg.build()


@plant('dracaena', 'Dracaena marginata', ['dragon tree', 'indoor tree'], 29)
def dracaena(r):
    z, rad = pot(r, 'concrete', .15, .27, saucer=False)
    w = profile(.10, .5)

    def red(c, X, Y, W, s, low, mid, rr):
        e = np.clip((np.abs(X) / W - .74) * 9, 0, 1)[..., None]
        return c * (1 - e) + hexc('6d2a35') * e
    lg = blade('dracaena-leaf', leaf_maps('dracaena', w, 30, 512, veins=8, parallel=True, dark='26431b', light='4a6d2d', vein='6f8b46', vein_w=.02,
                                          mid_w=.02, rough=.38, paint=red, net=0, brown=.5))
    sg = Geo(real.material('dracaena-bark', maps=sf.palm_trunk('dracaena', rings=14)))
    for a, h in ((0, 1.05), (2.2, .72), (4.2, .45)):
        o = np.array([math.cos(a), math.sin(a), 0])
        pts, d = bow(o * .045 + UP * (z - .02), o * .12 + UP, h, .15, 12, r, .06)
        tube(sg, pts, np.linspace(.014, .010, 12), 10, .12)
        n = 78
        for i in range(n):
            t, b = i / n, i * 2.4
            q = pts[-1] - d * .13 * (1 - t)
            oo = np.array([math.cos(b), math.sin(b), 0])
            dd = unit(oo * (1.35 * (1 - t) + .12) + UP * (.35 + t))
            leaf(lg, q, dd, side_of(dd, r.uniform(-.2, .2)), r.uniform(.3, .44), .017, w, r, droop=1.5 * (1.1 - t) * r.uniform(.6, 1.3), fold=.3, wave=.01, rows=9, cols=2)
    lg.build(), sg.build()


@plant('areca-palm', 'Areca palm', ['indoor palm', 'butterfly palm'], 30)
def areca(r):
    z, rad = pot(r, 'white', .17, .29, saucer=False)
    w = profile(.22, .55)
    lg = blade('palm-leaflet', leaf_maps('areca', w, 31, 512, veins=6, parallel=True, dark='33591c', light='648c33', vein='8dab52', vein_w=.02,
                                         mid_w=.03, rough=.4, net=0, brown=.6))
    sg = green('palm-stem', (.33, .36, .10))
    for i in range(20):
        t, a = (i + .5) / 20, i * 2.4
        o = np.array([math.cos(a), math.sin(a), 0])
        pts, _ = bow(o * rad * .4 * math.sqrt(t) + UP * (z - .01), o * (.08 + .5 * t) + UP, r.uniform(.95, 1.45) * (1.1 - .4 * t), .7 + .7 * t, 16, r, .008)
        tube(sg, pts, np.linspace(.0095, .0018, 16), 7)
        frond(r, lg, pts, w, 22, .27, .02, .42)
    lg.build(), sg.build()


def frond(r, lg, pts, w, pairs, long, wide, start=.3, droop=.9, vee=.35, ang=.95, rows=6, cols=2, env=None, curl=0.):
    """Leaflets in pairs along a bent midrib."""
    m = len(pts) - 1
    env = env or (lambda q: math.sin(math.pi * (.16 + .76 * q)) ** .7)
    for k in range(pairs * 2 + 1):
        q = min((k // 2 + .5) / pairs, 1)
        x = min((start + (1 - start) * q) * m, m - 1e-4)
        i = int(x)
        p, ax = pts[i] * (1 - x + i) + pts[i + 1] * (x - i), unit(pts[i + 1] - pts[i])
        s = side_of(ax)
        up = np.cross(s, ax)
        sg = 0 if k == pairs * 2 else 1 if k % 2 else -1
        a = ang * (1.15 - .75 * q)
        d = unit(ax * math.cos(a) + s * sg * math.sin(a) + up * vee * abs(sg) + r.normal(0, .04, 3))
        L = long * env(q) * r.uniform(.9, 1.08)
        leaf(lg, p, d, unit(np.cross(d, up)) if sg else s, L, wide * (.6 + .4 * env(q)), w, r, droop=droop * r.uniform(.6, 1.3), fold=.35, wave=.01, rows=rows, cols=cols)


@plant('boston-fern', 'Boston fern', ['nephrolepis', 'fern'], 31)
def fern(r):
    z, rad = pot(r, 'terracotta', .12, .19)
    w = profile(.18, .4)
    lg = blade('fern-leaflet', leaf_maps('fern', w, 32, 512, veins=10, rise=.5, dark='33591c', light='69913a', vein='86a851', vein_w=.01, mid_w=.03, rough=.55, net=0, brown=.5))
    sg = green('fern-stem', (.2, .18, .06))
    n = 50
    for i in range(n):
        t, a = (i + .5) / n, i * 2.4
        o = np.array([math.cos(a), math.sin(a), 0])
        pts, _ = bow(o * rad * .35 * t + UP * z, o * (.15 + .95 * t) + UP * (1.15 - .3 * t), r.uniform(.3, .46), 1.5 + .7 * t, 12, r, .02)
        pts[:, 2] = np.maximum(pts[:, 2], .01)
        tube(sg, pts, np.linspace(.0016, .0006, 12), 4)
        frond(r, lg, pts, w, 22, .052, .0125, .1, .5, .1, 1.35, 5, 2, lambda q: min(1, q * 7 + .45) * (1 - q ** 2.4) + .1)
    lg.build(), sg.build()


@plant('jade-plant', 'Jade plant', ['crassula ovata', 'money tree', 'succulent'], 32)
def jade(r):
    z, rad = pot(r, 'terracotta', .11, .15)
    g = blade('jade-leaf', leaf_maps('jade', lambda y: np.ones_like(y), 33, 512, veins=4, parallel=True, dark='3f6a2c', light='6b9445', vein='6f9850', vein_w=.01, mid_w=.001, rough=.27, relief=.2,
                                     net=0, brown=0, paint=lambda c, X, Y, W, s, low, mid, rr: c + (hexc('9a4330') - c) * (.8 * np.clip((np.maximum(np.abs(X), Y * 1.02) - .9) * 10, 0, 1))[..., None]))
    b = Geo(real.material('jade-bark', maps=sf.smooth_bark('jade', ('4f4030', '86735a', 'a8987c'), .9)))

    def grow(p, d, L, rd, lev):
        pts, e = bow(p, d, L, -.15, 5, r, .1)
        tube(b, pts, np.linspace(rd, rd * .72, 5), 12, .2)
        k = np.linspace(-.98, .98, 7)  # swollen joint, so the branches grow out of each other
        tube(b, pts[-1] + np.outer(k * rd * .82, e), np.sqrt(1 - k ** 2) * rd * .82, 12, .2)
        if lev:
            a0 = r.uniform(0, 6)
            for k in range(3 if lev == 3 else 2 + (r.random() < .35)):
                s = rot(side_of(e), e, a0 + k * 2.2)
                grow(pts[-1], unit(e + s * r.uniform(.6, 1.) + UP * .15), L * r.uniform(.66, .9), rd * .68, lev - 1)
        for k in range(9 if lev == 0 else 5 if lev == 1 else 2 if lev == 2 else 0):
            q = pts[-1] - e * L * .11 * (k // 2) * (1 if lev == 0 else 1.6)
            s = rot(side_of(e), e, (k // 2) * 1.57 + (k % 2) * math.pi)
            pad(g, q, unit(s + e * (1.3 - .22 * (k // 2))), r.uniform(.026, .038) * (.65 + .12 * (k // 2)), r)
    for k, (a, le, L, rd) in enumerate(((.4, .12, .080, .017), (2.6, .55, .066, .012), (4.7, .62, .060, .011))):
        grow(np.array([math.cos(a), math.sin(a), 0]) * .012 * (1 + k) + UP * (z - .015), unit([math.cos(a) * le, math.sin(a) * le, 1]), L, rd, 3)
    g.build(), b.build()


def pad(g, p, d, L, r, wide=.72, thick=.17, rows=7, tip=.55, cols=8):
    """Plump paddle leaf."""
    s, k = side_of(d, r.uniform(-.3, .3)), r.integers(4)
    up, a, t = np.cross(s, d), np.linspace(0, 2 * math.pi, cols + 1), .5 - .5 * np.cos(np.pi * np.linspace(0, 1, rows))
    peak = .45 + tip * .3
    x = np.where(t < peak, t / peak, 1 + (t - peak) / (1 - peak))
    w = np.sqrt(np.clip(np.sin(np.pi * x / 2), 0, 1)) ** np.where(t < peak, 1.5, 1.) * L * wide / 2
    w = np.maximum(w, np.where(t < peak, L * .07, 1e-4))
    h = np.minimum(L * thick * np.sin(np.pi * np.clip(t * .9 + .07, 0, 1)) ** .6, w)
    P = p + (t[:, None] * L)[..., None] * d + (np.outer(w, np.cos(a)))[..., None] * s + (np.outer(h, np.sin(a)) + (t ** 2 * L * .14)[:, None])[..., None] * up
    UV = np.stack(np.broadcast_arrays((np.cos(a) * .47 + .5 + k % 2) / 2, ((t * .94 + .03 + 1 - k // 2) / 2)[:, None]), -1)
    g.grid(P, UV, tone=leaf_tone(g.n, .6, 0))


@plant('echeveria', 'Echeveria rosette', ['succulent', 'small'], 33, 1024)
def echeveria(r):
    z, rad = pot(r, 'concrete', .06, .075, saucer=False)
    g = blade('echeveria-leaf', leaf_maps('echeveria', lambda y: np.ones_like(y), 34, 512, veins=4, parallel=True, dark='6f907f', light='9db9a4', vein='9db9a4', vein_w=.01, mid_w=.001, rough=.6, relief=.2,
                                          net=0, brown=0, paint=lambda c, X, Y, W, s, low, mid, rr: c + (hexc('b9606a') - c) * (.85 * np.clip((Y - .93 + .015 * low) * 14, 0, 1))[..., None]))
    for i in range(62):
        t, a = i / 62, i * 2.39996
        o = np.array([math.cos(a), math.sin(a), 0])
        d = unit(o * (1.15 - t ** 1.3 * 1.05) + UP * (.12 + 1.1 * t ** 1.5))
        pad(g, o * .009 * (1 - t) + UP * (z + .012 + .022 * t), d, .058 * (1 - .72 * t), r, .66, .15, 13, .9, 16)
    g.build()


def ribbed(name, r, H, R, ribs, z, mat, spine, step, shape, spines=7, slen=.02, tile=.12, base=(0, 0), depth=.2):
    """Cactus body with ribs and spine clusters. `shape(t)` is the radius from soil to crown."""
    rows, cols = 48, ribs * 8
    a, t = np.linspace(0, 2 * math.pi, cols + 1), 1 - (1 - np.linspace(0, 1, rows)) ** 1.7
    crest = np.abs(np.cos(a * ribs / 2)) ** .8
    rad = np.array([shape(x) for x in t])
    k = rad[:, None] * R * (1 - depth + depth * crest)
    c = np.array([*base, z])
    P = np.stack([k * np.cos(a), k * np.sin(a), np.broadcast_to((t * H)[:, None], k.shape)], -1) + c
    g = Geo(mat, name)
    g.grid(P, np.stack(np.broadcast_arrays(a / 6.2832 * max(1, round(6.28 * R / tile)), (t * H / tile)[:, None]), -1))
    g.build()
    for j in range(ribs):
        b = 2 * math.pi * j / ribs
        o = np.array([math.cos(b), math.sin(b), 0])
        n = int(H / step)
        for i in range(1, n + 1):
            x = (i + (j % 2) * .5) / (n + .8)
            if x > .985:
                continue
            q = np.interp(x, t, rad)
            nrm = unit(o - UP * (np.interp(min(x + .02, 1), t, rad) - q) / .02 * R / H)
            p = c + o * q * R + UP * x * H
            tube(spine, [p - nrm * slen * .1, p + nrm * slen * .05], [slen * .10, slen * .06], 5)
            for m in range(spines):
                s = rot(side_of(nrm), nrm, m * 6.28 / max(1, spines - 1) + r.uniform(-.2, .2))
                d = nrm if m == 0 else unit(nrm * .55 + s)
                L = slen * r.uniform(.7, 1.2)
                e, _ = bow(p - nrm * .001, d, L, .2, 3)
                tube(spine, e, [slen * .022, slen * .015, .00003], 3)


def cactus_skin(name, dark, light):
    return real.material(name, rough=.55, maps=leaf_maps(name, lambda y: np.ones_like(y), 40, 512, veins=2, parallel=True, dark=dark, light=light, vein=light, vein_w=.01, mid_w=.0001, relief=.6, net=2600, brown=.0, margin=1.))


@plant('barrel-cactus', 'Golden barrel cactus', ['echinocactus', 'cactus', 'desert'], 34)
def barrel(r):
    z, rad = pot(r, 'terracotta', .13, .15)
    sp = Geo(real.material('spine', color=(.74, .55, .19), rough=.5))
    ribbed('cactus-body', r, .20, .112, 24, z - .012, cactus_skin('barrel-skin', '2c5426', '4c7a3a'), sp, .019, lambda t: max(.02, (1 - abs(2 * t - .9) ** 2.6 / 1.36) ** .5 if t < .999 else .02), 8, .021)
    sp.build()


@plant('column-cactus', 'Column cactus', ['cereus', 'cactus', 'desert'], 35)
def column(r):
    z, rad = pot(r, 'white', .13, .2, saucer=False)
    sk, sp = cactus_skin('column-skin', '2f5c3c', '4f8055'), Geo(real.material('spine', color=(.30, .22, .13), rough=.6))
    for H, R, b in ((.92, .046, (0, .01)), (.62, .040, (.07, -.02)), (.38, .035, (-.062, -.035))):
        ribbed('cactus-body', r, H, R, 7, z - .015, sk, sp, .027, lambda t: (.93 + .07 * math.sin(t * 19)) * max(1e-5, 1 - max(0, (t - .9) / .1) ** 2.4) ** .5, 8, .017, base=b, depth=.33)
    sp.build()


@plant('orchid', 'White moth orchid', ['phalaenopsis', 'flower'], 36)
def orchid(r):
    z, rad = pot(r, 'white', .075, .13, saucer=False)
    w, pw, sw = profile(.5, .4), profile(.42, .3), profile(.7, .6)
    lg = blade('orchid-leaf', leaf_maps('orchid', w, 41, 512, veins=5, parallel=True, dark='234a1b', light='3f6d2c', vein='4a7a34', vein_w=.02, mid_w=.02, rough=.32, relief=.5, net=0, brown=.1))
    fg = blade('orchid-petal', leaf_maps('petal', pw, 42, 512, veins=9, rise=1.1, dark='e6e2e2', light='fbfaf8', vein='e3d8de', vein_w=.012, mid_w=.012, rough=.55, relief=.5, net=0, brown=0, petal=True))
    pg = blade('orchid-lip', leaf_maps('lip', sw, 43, 512, veins=9, rise=1., dark='9c2f63', light='c85a8a', vein='e9b64a', vein_w=.012, mid_w=.05, rough=.5, relief=.5, net=0, brown=0, petal=True))
    sg, ro = green('orchid-stem', (.10, .15, .05)), green('orchid-root', (.42, .46, .33), .7)
    for i in range(6):
        a = (i % 2) * math.pi + r.uniform(-.25, .25)
        o = np.array([math.cos(a), math.sin(a), 0])
        leaf(lg, UP * (z + .006 * i), unit(o * (1.1 - .12 * i) + UP * .8), rot(o, UP, 1.57) * -1, r.uniform(.17, .23), .072, w, r, droop=1.3, fold=.22, wave=.02, rows=12, cols=6)
    for i in range(7):
        a = r.uniform(0, 6.28)
        p, _ = bow(np.array([math.cos(a), math.sin(a), 0]) * .02 + UP * (z + .005), [math.cos(a), math.sin(a), .5], r.uniform(.07, .11), 2.4, 9, r, .1)
        tube(ro, p, np.linspace(.0026, .0022, 9), 6)
    for u, h in ((1, .60), (-1, .50)):
        o = np.array([u * .8, -.6, 0])
        pts, _ = bow(UP * z, unit([u * .10, .02, 1]), h, .12, 10, r, .01)
        arc, _ = bow(pts[-1], unit([u * .35, -.1, 1]), .34, 2.0, 14)
        path = np.concatenate([pts, arc[1:]])
        tube(sg, path, np.linspace(.0034, .0014, len(path)), 7)
        for i in range(8):
            c = path[11 + int(i * 1.4)]
            f = unit([(.25 if i % 2 else -.25) + r.normal(0, .1), -1, -.1 + r.normal(0, .1)])
            q = c + f * .02 + np.array([(.024 if i % 2 else -.024), 0, -.012])
            tube(sg, bow(c, q - c, np.linalg.norm(q - c), .0, 4)[0], np.full(4, .001), 5)
            sc = 1 if i < 6 else .6
            x = unit(np.cross(f, UP))
            y = np.cross(x, f)
            for b, L, W, gg, wp in ((1.57, .042, .024, fg, sw), (3.75, .040, .024, fg, sw), (5.67, .040, .024, fg, sw), (.12, .046, .058, fg, pw), (3.02, .046, .058, fg, pw), (4.71, .022, .022, pg, sw)):
                d = unit(x * math.cos(b) + y * math.sin(b) + f * (.12 if gg is fg else .9))
                leaf(gg, q + d * .002, d, unit(np.cross(d, f)), L * sc, W * sc, wp, r, droop=.35 if gg is fg else -1.2, fold=.03, cup=-.16, wave=.05, rows=12, cols=6)
    for g in (lg, fg, pg, sg, ro):
        g.build()


@plant('pilea', 'Chinese money plant', ['pilea peperomioides', 'round leaves'], 37, 1024)
def pilea(r):
    z, rad = pot(r, 'sage', .085, .14)
    disc = lambda y: np.sqrt(np.clip(1 - (2 * np.asarray(y) - 1) ** 2, 0, 1))
    lg = blade('pilea-leaf', leaf_maps('pilea', disc, 44, 512, veins=4, rise=1.0, dark='2f5f25', light='4f8736', vein='7ea557', vein_w=.007, mid_w=.012, rough=.3, relief=.5, net=0, brown=.1))
    sg = green('pilea-stem', (.22, .27, .11))
    tube(sg, bow(UP * (z - .01), [0, 0, 1], .13, .05, 6)[0], np.linspace(.007, .005, 6), 8)
    for i in range(38):
        t, a = i / 38, i * 2.4
        o = np.array([math.cos(a), math.sin(a), 0])
        pts, d = bow(UP * (z + .03 + .09 * t), o * (1.1 - .7 * t) + UP * (.35 + .8 * t), r.uniform(.09, .15) * (1.1 - .5 * t), .5, 8, r, .03)
        tube(sg, pts, np.linspace(.0016, .0011, 8), 5)
        s = r.uniform(.055, .082) * (1 - .4 * t)
        f = unit(o * .8 + UP * (.55 + .5 * t))
        dn = unit(o - f * np.dot(o, f)) if t < .9 else o
        leaf(lg, pts[-1] + f * .0022 - dn * s * .36, dn, side_of(dn), s, s, disc, r, droop=.25, fold=0, cup=.10, wave=.02, rows=17, cols=8)
    lg.build(), sg.build()


if __name__ == '__main__':
    for k in sys.argv[1:] or ALL:
        ALL[k]()
