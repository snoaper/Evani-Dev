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
    w = profile(.16, .3)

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
        leaf(lg, pts[-1] - out * size * .1, out, side_of(out, r.uniform(-.35, .35)), size, size * .93, w0, r,
             droop=.55, fold=.12, wave=.035, rows=13, cols=10, full=True, cup=.12)
    lg.build()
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
    return Geo(real.material(name, maps=maps, cutout=cutout))


@plant('fiddle-leaf-fig', 'Fiddle leaf fig', ['ficus lyrata', 'indoor tree'], 21)
def fiddle(r):
    z, rad = pot(r, 'concrete', .17, .30, saucer=False)
    w = lambda y: np.clip(profile(.75, .32)(y) * (1 - .22 * np.exp(-((np.asarray(y) - .36) / .13) ** 2)), 0, 1)
    lg = blade('fig-leaf', leaf_maps('fig', w, 21, 1024, veins=6, rise=.5, dark='24451b', light='46702c', vein='a9bb74', vein_w=.012,
                                     mid_w=.024, rough=.33, relief=1.2, brown=.35))
    sg = Geo(real.material('fig-bark', maps=real.haven_maps('bark_brown_02'), tint=(.75, .7, .62)))
    for q, (a, h) in enumerate(((0, 1.25), (2.2, 1.0), (4.1, .8))):
        o = np.array([math.cos(a), math.sin(a), 0]) * .035
        cane(r, lg, sg, o + UP * (z - .02), o * 3 + UP, h, 17, w, (.24, .36), .62, .013, .32, 1.05, .55, .1, .1, .05, 11, 6, cup=.1)
    lg.build(), sg.build()


@plant('rubber-plant', 'Rubber plant with burgundy leaves', ['ficus elastica'], 22)
def rubber(r):
    z, rad = pot(r, 'sage', .14, .25, saucer=False)
    w = profile(.55, .62)
    lg = blade('rubber-leaf', leaf_maps('rubber', w, 22, 1024, veins=22, rise=.12, dark='1a2417', light='33402a', vein='6d3b34',
                                        vein_w=.004, mid_w=.02, rough=.2, relief=.5, net=0, brown=.1))
    sg = green('rubber-stem', (.10, .055, .04))
    for a, h in ((0, .95), (2.1, .78), (4.3, .62)):
        o = np.array([math.cos(a), math.sin(a), 0]) * .04
        cane(r, lg, sg, o + UP * (z - .02), o * 4 + UP, h, 13, w, (.19, .27), .5, .009, .15, .95, .3, .22, .16, .01, 9, 4)
    lg.build(), sg.build()


@plant('peace-lily', 'Peace lily in flower', ['spathiphyllum', 'white flower'], 23)
def lily(r):
    z, rad = pot(r, 'white', .13, .22)
    w = profile(.75, 1.0)
    lg = blade('lily-leaf', leaf_maps('lily', w, 23, 512, veins=13, rise=.5, dark='16360f', light='2f5c1f', vein='4c7334', vein_w=.006,
                                      mid_w=.016, rough=.28, net=0, brown=.2))
    fg = blade('lily-spathe', leaf_maps('spathe', w, 24, 512, veins=8, parallel=True, dark='dcdccb', light='f4f3ea', vein='c9d2ab',
                                        vein_w=.02, mid_w=.02, rough=.5, relief=.5, net=0, brown=.03))
    sg, cg = green(), Geo(real.material('spadix', color=(.72, .66, .38), rough=.8))
    stalked(r, lg, sg, z, rad, 46, w, (.2, .32), .33, (.14, .32), (.12, 1.0), .5, .0028, .9, .22, .06)
    for i in range(6):
        a = i * 2.4 + .5
        o = np.array([math.cos(a), math.sin(a), 0])
        pts, d = bow(o * rad * .2 + UP * z, o * r.uniform(.1, .4) + UP, r.uniform(.48, .64), .15, 10, r, .01)
        tube(sg, pts, np.linspace(.003, .0022, 10), 8)
        leaf(fg, pts[-1], unit(d + o * .25), side_of(d, r.uniform(-.4, .4)), .14, .085, w, r, droop=-.35, fold=.3, wave=.04, rows=14, cols=8)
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
        pts, d = bow(UP * z, o * .8 + UP, r.uniform(.42, .55), 2.5, 16, r, .02)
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
            d = unit(sd * .9 + ax * (.55 + .6 * q))
            s = r.uniform(.065, .085) * (1 - .35 * abs(q - .6))
            leaf(lg, p, d, np.cross(d, np.cross(ax, sd)) if False else unit(np.cross(d, np.cross(sd, ax))), s, s * .46, w, r, droop=.35, fold=.25, wave=.01, rows=6, cols=4)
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
        succulent_leaf(g, th, o * .022 * t + UP * (z + .01), unit(o * (.18 + .95 * t) + UP), L, .042, .015, r, -.45 + r.uniform(-.2, .3), 14, 13)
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
    g.grid(P, UV)
    for i in range(spines if th else 0):
        x = .06 + .86 * i / spines * (rows - 1)
        j = min(int(x), rows - 2)
        for q, sgn in ((0, 1), (1, -1)):
            e = edge[j][q] * (1 - x % 1) + edge[j + 1][q] * (x % 1)
            dd = unit(edge[j][3] * sgn + edge[j][2] * .5)
            tube(th, [e - dd * .001, e + dd * .0022, e + dd * .0045], [.0013, .0008, .0001], 5)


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
        L = r.uniform(.45, .62) if long else r.uniform(.12, .24)
        p, d, pts = o * rad * .35 + UP * z, unit(o * .9 + UP * 1.1), []
        n = max(5, int(L / .035))
        for k in range(n):
            pts.append(p)
            d = unit(d - UP * (.42 if np.hypot(p[0], p[1]) > .10 else .08) + r.normal(0, .1, 3) * [1, 1, .3])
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
            leaf(lg, st[-1], dd, side_of(dd, r.uniform(-.5, .5)), s, s * .82, w, r, droop=.4, fold=.2, wave=.04, rows=8, cols=6)
    lg.build(), sg.build()


if __name__ == '__main__':
    for k in sys.argv[1:] or ALL:
        ALL[k]()
