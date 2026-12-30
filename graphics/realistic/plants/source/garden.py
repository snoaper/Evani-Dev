"""Garden plants, shrubs and flowers. Usage: python garden.py [id ...]"""
import math
import sys
import numpy as np
from botany import *
from house import blade, cane, frond, green, stalked, succulent_leaf
from trees import serrate

ALL = {}


def plant(id, title, tags, seed=1, tex=1024):
    def deco(fn):
        def go():
            real.reset()
            fn(np.random.default_rng(seed))
            real.export('plants', id, title, tags + ['garden', 'plant'], tex=tex)
        ALL[id] = go
        return fn
    return deco


def ring(a):
    return np.array([math.cos(a), math.sin(a), 0.])


def dark():
    return real.material('shade', color=(.012, .02, .008), rough=1)


def core(prof):
    """Dark heart of a clipped shrub, so no daylight shows through the leaves."""
    lathe('shade', [(p[0], p[2]) for p in prof], dark(), 24)


def shell(r, atlas, bark, points, card, mix=.55, rough=.45, droop=.3, crown=None, tilt=.55):
    """Clipped or rounded shrub: leafy twigs over a surface given as (point, outward) pairs."""
    T = Tree(r, Geo(real.material('stems', maps=bark)), Geo(real.material('leaves', maps=atlas, cutout=True, rough=rough)), .6, card, normal_mix=mix)
    T.twig.depth = .12
    T.crowd = 99  # clipped shrubs are dense on purpose
    T.crown = crown
    for p, o in points:
        d = unit(o + r.normal(0, tilt, 3))
        T.leafcard(np.asarray(p) - d * card * .75, d)
    return T


def box_twigs(name, seed, dark='35591f', light='7a9c42'):
    w = profile(.6, .5)
    lm = leaf_maps(name, w, seed, 256, veins=6, rise=.5, dark=dark, light=light, vein='7d9654', net=0, rough=.35, brown=.05)
    return twig_atlas(name + '-t', lm, False, leafy_twig(w, 16, .105, .55, 1.0, pairs=True, sub=7, droop=.2), size=1024)


@plant('boxwood-ball', 'Clipped boxwood ball', ['buxus', 'topiary', 'shrub'], 61)
def boxball(r):
    R, c = .42, np.array([0, 0, .44])
    pts = []
    for k, n in ((1., 4300), (.9, 700)):
        for i in range(n):
            z = 1 - 2 * (i + .5) / n
            a = i * 2.39996
            o = np.array([math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z])
            q = c + o * R * k * r.uniform(.95, 1.02)
            if q[2] > .02:
                pts.append((q, o))
    twigs = box_twigs('box', 61, '35581f', '7a9a44')  # clears the scene, so it comes first
    core([[0, 0, .44 - .36], *[[.36 * math.sin(a), 0, .44 - .36 * math.cos(a)] for a in np.linspace(.2, 2.94, 14)], [0, 0, .8]])
    T = shell(r, twigs, sf.smooth_bark('box-bark'), pts, .072, mix=.3, crown=c)
    for i in range(9):
        T.limb([0, 0, 0], ring(i * 2.4) * .6 + UP, .4, .011, 5, .15)
    T.finish(.3)


@plant('boxwood-hedge', 'Clipped hedge section, two metres', ['buxus', 'privet', 'border', 'shrub'], 62)
def hedge(r):
    X, Y, Z = 1.0, .28, .95
    pts = []
    def face(n, f, o):
        for _ in range(n):
            pts.append((np.array(f(*r.uniform(-1, 1, 2))) * 1.0 + r.normal(0, .008, 3), np.array(o, float)))
    for k in (1, .88):
        m = .92 if k == 1 else .1
        face(int(2700 * m), lambda u, v: (X * u, -Y * k, Z * (v * .5 + .5) + .01), (0, -1, .15))
        face(int(2700 * m), lambda u, v: (X * u, Y * k, Z * (v * .5 + .5) + .01), (0, 1, .15))
        face(int(1800 * m), lambda u, v: (X * u, Y * v, Z * (.4 + .6 * k)), (0, 0, 1))
        face(int(760 * m), lambda u, v: (X * k, Y * u, Z * (v * .5 + .5) + .01), (1, 0, .1))
        face(int(760 * m), lambda u, v: (-X * k, Y * u, Z * (v * .5 + .5) + .01), (-1, 0, .1))
    twigs = box_twigs('hedge', 62, '3c6324', '86a64c')
    real.obj("shade", [(x * .92, y * .22, z) for z in (.03, .87) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))],
                 [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], dark(), smooth=False)
    T = shell(r, twigs, sf.smooth_bark('hedge-bark'), pts, .085, mix=.2)
    for i in range(14):
        T.limb([-.93 + i * .143, r.normal(0, .05), 0], [r.normal(0, .1), r.normal(0, .1), 1], .7, .012, 5, .06)
    T.finish(.3)


@plant('lavender', 'Lavender bush', ['lavandula', 'purple flowers', 'herb', 'mediterranean'], 63)
def lavender(r):
    w = profile(.25, .35)
    lg = blade('lavender-leaf', leaf_maps('lav', w, 63, 256, veins=4, parallel=True, dark='5a6f56', light='93a68a', vein='a2b299', net=0, brown=.1, rough=.7))
    fg = blade('lavender-flower', leaf_maps('lavf', profile(.6, .4), 64, 256, veins=4, parallel=True, dark='5a4488', light='a08bc6', vein='8a72b4', net=0, brown=0, rough=.75, petal=True))
    sg = green('lavender-stem', (.19, .24, .14), .7)
    pw = profile(.6, .4)
    for i in range(170):
        t, a = (i + .5) / 170, i * 2.4
        d = unit(ring(a) * (.05 + 1.0 * t) + UP)
        L = r.uniform(.42, .56) * (1 - .12 * t)
        pts, e = bow(ring(a) * .09 * math.sqrt(t), d, L, .22 * t, 7, r, .025)
        tube(sg, pts, np.linspace(.0013, .0009, 7), 3)
        for k in range(11):
            q = r.uniform(.03, .52)
            p = pts[int(q * 6)] + (pts[int(q * 6) + 1] - pts[int(q * 6)]) * (q * 6 % 1)
            dd = unit(d + rot(side_of(d), d, r.uniform(0, 6.28)) * .8)
            leaf(lg, p, dd, side_of(dd), r.uniform(.04, .065), .0048, w, r, droop=.3, fold=.2, wave=0, rows=4, cols=2)
        for k in range(24):
            q = 1 - .017 * (k // 4) - (.03 if k >= 20 else 0)
            p = pts[-1] - e * L * (1 - q) * 1.0
            dd = unit(e * .8 + rot(side_of(e), e, k * 1.57 + (k // 4) * .7))
            leaf(fg, p, dd, side_of(dd), .0125, .0065, pw, r, droop=-.3, fold=.4, wave=0, rows=3, cols=2)
    for g in (lg, fg, sg):
        g.build()


def rose_bloom(g, c, f, R, r):
    """Rose of overlapping curved shells: a tight spiral heart, then wider petals whose lips roll outward."""
    x, y = side_of(f), np.cross(f, side_of(f))
    a0, k0, wide_open = r.uniform(0, 6.28), 0, r.uniform(.75, 1.15)
    for n, s, h, half, curl, cols in ((3, .15, .66, 1.75, .02, 7), (4, .27, .69, 1.3, .05, 6), (5, .44, .66, 1.0, .12, 5),
                                      (5, .66, .56, .85, .22, 5), (6, .92, .36, .74, .34, 5)):
        s = s * (wide_open if s > .3 else 1)
        for k in range(n):
            a = a0 + k0 + k * 6.283 / n + r.normal(0, .09)
            v, u = np.linspace(0, 1, 6)[:, None], np.linspace(-1, 1, cols)[None]
            hh = h * r.uniform(.92, 1.08)
            ang = a + u * half * (.45 + .55 * np.sin(np.pi * np.clip(v * .72 + .04, 0, 1)))
            roll = np.clip((v - .62) / .38, 0, 1) ** 2
            rad = s * (.16 + .84 * v ** .75) + u * .035 + curl * roll * (1 - .3 * u ** 2)
            up = hh * v ** 1.15 - (.5 * curl + .02) * roll - .13 * hh * v * np.abs(u) ** 3 + .02 * np.sin(u * 4 + k) * v
            P = c + R * (rad[..., None] * (np.cos(ang)[..., None] * x + np.sin(ang)[..., None] * y) + up[..., None] * f)
            q = r.integers(4)
            UV = np.stack(np.broadcast_arrays((u * .45 + .5 + q % 2) / 2, (v * .92 + .04 + 1 - q // 2) / 2), -1)
            g.grid(P, UV, tone=leaf_tone(g.n, .35, 0) * (.72 + .28 * min(1, s * 1.6)))
        k0 += .9


@plant('rose-bush', 'Red rose bush', ['rosa', 'flowering', 'shrub'], 65)
def rose(r):
    w, pw = profile(.6, .7), profile(.5, .16)
    lm = leaf_maps('rose', w, 65, 256, veins=7, rise=.7, dark='22401a', light='4c6f30', vein='7f9a5a', mask=serrate(w, 14, .1), rough=.4)
    lg = blade('rose-leaf', lm, True)
    fg = blade('rose-petal', leaf_maps('rosep', pw, 66, 256, veins=9, rise=1., dark='6d0713', light='b01828', vein='8d0f1d', net=0, brown=0, rough=.6, relief=.4, petal=True))
    sg = green('rose-stem', (.10, .14, .05), .6)
    def leaflets(p, d):
        q, e = bow(p, d, .085, .5, 5)
        tube(sg, q, np.linspace(.0011, .0008, 5), 3)
        s = side_of(e)
        for k, (at, a) in enumerate(((4, 0), (3, 1.1), (3, -1.1), (2, 1.2), (2, -1.2))):
            dd = rot(e, np.cross(s, e), a)
            leaf(lg, q[at], dd, rot(s, np.cross(s, e), a), r.uniform(.036, .05), .031, w, r, droop=.5, fold=.2, rows=4, cols=2, full=True)
    for i in range(16):
        a, t = i * 2.4, i / 15
        pts, e = bow(ring(a) * .05, ring(a) * (.1 + .75 * t) + UP, r.uniform(.6, .9) * (1.05 - .25 * t), .25, 10, r, .05)
        tube(sg, pts, np.linspace(.006, .003, 10), 6)
        ends = [(pts[-1], e)]
        for k in range(4):
            j = r.integers(4, 9)
            d = unit(unit(pts[j + 1] - pts[j]) + rot(side_of(e), e, r.uniform(0, 6.28)) * .9)
            q, ee = bow(pts[j], d, r.uniform(.14, .26), .1, 6, r, .04)
            tube(sg, q, np.linspace(.003, .002, 6), 5)
            ends.append((q[-1], ee))
            for m in range(4):
                leaflets(q[m + 1], unit(d * .4 + rot(side_of(d), d, m * 2.4) + UP * .2))
        for m in range(13):
            j = 2 + m * 7 // 13
            d = unit(pts[j + 1] - pts[j])
            leaflets(pts[j] + (pts[j + 1] - pts[j]) * r.random(), unit(d * .4 + rot(side_of(d), d, m * 2.4)))
        for q, ee in ends:
            if r.random() < .52:
                rose_bloom(fg, q, unit(ee + ring(a) * .4), r.uniform(.034, .046), r)
    for g in (lg, fg, sg):
        g.build()


@plant('hydrangea', 'Blue hydrangea', ['hortensia', 'flowering', 'shrub'], 67)
def hydrangea(r):
    w, pw = profile(.65, .6), profile(.55, .4)
    lg = blade('hydrangea-leaf', leaf_maps('hyd', w, 67, 512, veins=8, rise=.7, dark='2a4a1c', light='587c34', vein='8ea864', mask=serrate(w, 20, .06), rough=.5, relief=1.3), True)
    one = lambda y: np.ones_like(np.asarray(y, float))

    def floret(X, Y, W, s, rr):
        x, y = X / 1.02, (Y - .5) * 2
        a, q = np.arctan2(y, x), np.hypot(x, y)
        f = np.abs((a / 1.5708 + .5) % 1 - .5) * 2
        return .80 * (1 - f ** 3.2) ** .5 + .05 * np.sin(a * 3 + rr.uniform(0, 6)) + .07 - q

    def tint(c, X, Y, W, s, low, mid, rr):
        a, q = np.arctan2((Y - .5) * 2, X), np.hypot(X, (Y - .5) * 2)
        f = np.abs((a / 1.5708 + .5) % 1 - .5) * 2
        k = rr.uniform(0, .5)
        c = hexc('7f97d4') * (1 - k) + hexc('a99bd8') * k + (.05 * low + .02 * mid)[..., None]
        c = c * (1 - .28 * np.clip(f - .72, 0, 1)[..., None] * 3) + .10 * np.clip(q - .3, 0, 1)[..., None]
        eye = np.clip((.10 - q) * 30, 0, 1)[..., None]
        return c * (1 - eye) + hexc('e8ecd2') * eye
    fm = leaf_maps('hydp', one, 68, 256, veins=1, parallel=True, vein='a9bce6', vein_w=.0001, mid_w=.0001, net=0, brown=0, rough=.65, relief=.5, mask=floret, paint=tint)
    fg, sg = blade('hydrangea-flower', fm, True), green('hydrangea-stem', (.17, .19, .08), .6)
    for i in range(17):
        t, a = (i + .5) / 17, i * 2.4
        o = ring(a)
        pts, e = bow(o * .10 * math.sqrt(t), o * (.05 + .95 * t) + UP, r.uniform(.62, .78) * (1 - .1 * t), .1, 9, r, .03)
        tube(sg, pts, np.linspace(.0055, .0038, 9), 6)
        for k in range(12):
            j = 2 + (k // 2) * 6 // 6
            d = unit(pts[min(j + 1, 8)] - pts[min(j, 7)])
            s = rot(side_of(d), d, (k // 2) * 1.57 + (k % 2) * math.pi)
            dd = unit(s + d * .45)
            L = r.uniform(.12, .17)
            leaf(lg, pts[min(j, 8)], dd, side_of(dd), L, L * .66, w, r, droop=.7, fold=.18, wave=.04, rows=7, cols=4, full=True)
        c, R = pts[-1] + e * .035, r.uniform(.07, .092)
        for k in range(150):
            z = 1 - 1.62 * (k + .5) / 150
            b = k * 2.39996
            x = side_of(e)
            f = unit(e * z + (x * math.cos(b) + np.cross(e, x) * math.sin(b)) * math.sqrt(max(0, 1 - z * z)))
            q = c + f * R * r.uniform(.90, 1.05)
            f = unit(f + r.normal(0, .22, 3))
            d = rot(side_of(f), f, r.uniform(0, 1.57))
            S = r.uniform(.030, .038)
            leaf(fg, q - d * S / 2, d, np.cross(d, f), S, S, one, r, droop=.5, fold=0, cup=.22, wave=0, rows=3, cols=2, full=True)
    for g in (lg, fg, sg):
        g.build()


@plant('ornamental-grass', 'Fountain grass with plumes', ['pennisetum', 'grass', 'border'], 69)
def fountain(r):
    w = profile(.08, .5)
    lg = blade('grass-blade', leaf_maps('fgrass', w, 69, 256, veins=5, parallel=True, dark='4d662c', light='93a256', vein='a9b36b', vein_w=.05, mid_w=.06, net=0, brown=.9, rough=.55,
                                        paint=lambda c, X, Y, W, s, low, mid, rr: c + (hexc('b89f5e') - c) * (np.clip(Y * 1.3 - .75 + .15 * low, 0, 1) * .8)[..., None]))
    pg = blade('grass-plume', leaf_maps('plume', w, 70, 256, veins=3, parallel=True, dark='a08b6d', light='dccfb2', vein='cdbd9c', net=0, brown=0, rough=.85))
    sg = green('grass-stem', (.42, .38, .19), .6)
    for i in range(620):
        t, a = r.random(), r.uniform(0, 6.283)
        d = unit(ring(a) * (.12 + .75 * t) + UP)
        leaf(lg, ring(a) * .11 * math.sqrt(t) + UP * .004, d, side_of(d, r.uniform(-.3, .3)), r.uniform(.6, .98), .0075, w, r, droop=1.2 * (.3 + t) * r.uniform(.7, 1.2), fold=.4, wave=0, rows=9, cols=2)
    for i in range(38):
        t, a = (i + .5) / 38, i * 2.4
        pts, e = bow(ring(a) * .07 * t, ring(a) * (.08 + .5 * t) + UP, r.uniform(.85, 1.1), .5 + .5 * t, 12, r, .01)
        tube(sg, pts, np.linspace(.0016, .0009, 12), 4)
        for k in range(130):
            x = 9 + 2 * k / 130
            j = min(int(x), 10)
            p, d = pts[j] + (pts[j + 1] - pts[j]) * (x - j), unit(pts[j + 1] - pts[j])
            dd = unit(d * .8 + rot(side_of(d), d, k * 2.4))
            leaf(pg, p, dd, side_of(dd), .028 * math.sin(math.pi * (.15 + .8 * k / 130)) ** .5 * r.uniform(.8, 1.3), .0030, w, r, droop=.2, fold=0, wave=0, rows=3, cols=1)
    for g in (lg, pg, sg):
        g.build()


@plant('hosta', 'Variegated hosta', ['shade plant', 'border'], 71)
def hosta(r):
    w = profile(.5, .75)

    def cream(c, X, Y, W, s, low, mid, rr):
        e = np.clip((np.abs(X) / W - .74 + .05 * low + .05 * mid) * 14, 0, 1)[..., None]
        return c * (1 - e) + hexc('d6d9a0') * e
    lg = blade('hosta-leaf', leaf_maps('hosta', w, 71, 512, veins=7, parallel=True, dark='3a6330', light='648c4b', vein='4f7a3c', vein_w=.05, mid_w=.02, rough=.5, relief=1.6, paint=cream, net=0, brown=.2))
    sg = green('hosta-stem', (.24, .34, .12))
    stalked(r, lg, sg, .01, .16, 64, w, (.17, .25), .72, (.14, .32), (.15, 1.3), .55, .0042, .9, .22, .05, rows=10, cols=8, nod=.7, cup=.06)
    lg.build(), sg.build()


def bloom_ring(g, c, f, n, L, wide, w, r, up=.1, droop=.2, twist=0., rows=6, cols=2, fold=.1, cup=0., start=0., jitter=.05):
    x = side_of(f)
    for k in range(n):
        d0 = rot(x, f, start + k * 6.283 / n + r.normal(0, jitter))
        leaf(g, c, unit(d0 + f * up), np.cross(d0, f), L * r.uniform(.92, 1.06), wide, w, r, droop=droop, fold=fold, cup=cup, wave=.02, rows=rows, cols=cols)


def seed_head(g, c, f, R, n, size, r, dome=.25):
    x, y = side_of(f), np.cross(f, side_of(f))
    for i in range(n):
        q, a = math.sqrt((i + .5) / n), i * 2.39996
        p = c + (x * math.cos(a) + y * math.sin(a)) * R * q + f * R * dome * (1 - q * q)
        d = unit(f + (x * math.cos(a) + y * math.sin(a)) * .5 * q)
        tube(g, [p - d * size, p + d * size * .6, p + d * size * 1.5], [size * .5, size * .45, size * .08], 4, .05)


@plant('sunflower', 'Sunflowers', ['helianthus', 'yellow flower', 'summer'], 72)
def sunflower(r):
    w, pw = profile(.4, .75), profile(.45, .55)
    lg = blade('sunflower-leaf', leaf_maps('sunl', w, 72, 512, veins=6, rise=.8, dark='31541f', light='648a38', vein='9db36a', mask=serrate(w, 12, .08), rough=.65, relief=1.3), True)
    fg = blade('sunflower-petal', leaf_maps('sunp', pw, 73, 256, veins=6, parallel=True, dark='eab208', light='ffdc3a', vein='f0c21c', net=0, brown=.1, rough=.6, relief=.6, petal=True))
    sg, hd = green('sunflower-stem', (.21, .30, .09), .7), Geo(real.material('sunflower-seeds', color=(.055, .028, .012), rough=.85))
    rim = Geo(real.material('sunflower-florets', color=(.42, .20, .02), rough=.8))
    for x, y, H, a in ((0, 0, 1.75, -1.4), (.30, .1, 1.45, -.8), (-.28, .12, 1.3, -2.1)):
        pts, e = bow([x, y, 0], [r.normal(0, .04), r.normal(0, .04), 1], H, .02, 12, r, .02)
        f = unit(ring(a) + UP * .22)
        neck = np.array([pts[-1], pts[-1] + UP * .05 + f * .01, pts[-1] + UP * .075 + f * .05])
        path = np.concatenate([pts, neck[1:]])
        tube(sg, path, np.linspace(.013, .0085, len(path)), 9)
        c = path[-1] + f * .012
        for i in range(18):
            j = 1 + i * 9 // 18
            b = i * 2.4
            st, ee = bow(pts[j], ring(b) + UP * .7, .10, .9, 6)
            tube(sg, st, np.linspace(.0042, .003, 6), 6)
            L = r.uniform(.24, .35) * (1.12 - .033 * i)
            leaf(lg, st[-1], ee, side_of(ee), L, L * .82, w, r, droop=.9, fold=.15, wave=.04, rows=9, cols=6, full=True)
        bloom_ring(lg, c - f * .018, f, 22, .09, .033, w, r, .1, -.4, rows=4, cols=2)
        bloom_ring(fg, c, f, 24, .165, .047, pw, r, .12, .35, fold=.25, rows=7, cols=4)
        bloom_ring(fg, c + f * .003, f, 22, .145, .043, pw, r, .32, .3, start=.14, fold=.25, rows=7, cols=4)
        seed_head(hd, c + f * .006, f, .092, 620, .0044, r, .16)
        bloom_ring(rim, c + f * .012, f, 0, .01, .01, pw, r)
        sx, sy = side_of(f), np.cross(f, side_of(f))
        for k in range(190):
            b, q = k * 2.4, .092 * r.uniform(.88, 1.1)
            o = sx * math.cos(b) + sy * math.sin(b)
            tube(rim, [c + o * q, c + o * q + unit(f + o * .3) * .013], [.0022, .001], 4, .05)
    for g in (lg, fg, sg, hd, rim):
        g.build()


@plant('tulips', 'Bed of tulips', ['tulipa', 'spring flowers', 'bulb'], 74)
def tulips(r):
    w, pw = profile(.35, .75), profile(.55, .38)
    lg = blade('tulip-leaf', leaf_maps('tull', w, 74, 256, veins=9, parallel=True, dark='4b6d4b', light='86a37a', vein='9cb48e', net=0, brown=.2, rough=.55, relief=.7))
    fs = []
    for n, (a, b, v) in enumerate((('b3161c', 'dd3d2c', 'c02a22'), ('e2a412', 'f7d047', 'e9b727'), ('c24a7c', 'ec93b4', 'd76a95'))):
        fs.append(blade(f'tulip-petal-{n}', leaf_maps(f'tulp{n}', pw, 75 + n, 256, veins=8, parallel=True, dark=a, light=b, vein=v, net=0, brown=0, rough=.45, relief=.5, petal=True)))
    sg = green('tulip-stem', (.22, .33, .14))
    for i in range(27):
        at = np.array([(i % 9 - 4) * .105 + r.normal(0, .02), (i // 9 - 1) * .13 + r.normal(0, .02), 0])
        pts, e = bow(at, [r.normal(0, .06), r.normal(0, .06), 1], r.uniform(.33, .43), .06, 8, r, .02)
        tube(sg, pts, np.linspace(.0042, .0033, 8), 7)
        for k in range(3):
            d = unit(ring(r.uniform(0, 6.28)) * .35 + UP)
            leaf(lg, at, d, side_of(d), r.uniform(.2, .29), .046, w, r, droop=.5, fold=.45, wave=.07, rows=9, cols=4)
        g = fs[r.integers(3)]
        x, op = side_of(e), r.uniform(.12, .32)
        for k in range(6):
            o = rot(x, e, k * 1.0472)
            leaf(g, pts[-1] + o * (.002 if k % 2 else .004), unit(o * 1.2 + e * .7), np.cross(o, e), .068, .048, pw, r, droop=-1.35 + op * 1.2, fold=0, cup=-.42, wave=.01, rows=9, cols=6)
    for g in (lg, sg, *fs):
        g.build()


@plant('daisies', 'Clump of oxeye daisies', ['leucanthemum', 'white flowers', 'meadow', 'wildflower'], 78)
def daisies(r):
    w, pw = profile(.7, .5), profile(.5, .22)
    lg = blade('daisy-leaf', leaf_maps('daisl', w, 78, 256, veins=6, rise=.6, dark='2f521f', light='5c8237', vein='86a05c', mask=serrate(w, 8, .16), net=0), True)
    fg = blade('daisy-petal', leaf_maps('daisp', pw, 79, 256, veins=3, parallel=True, dark='dfe0dc', light='fbfbf8', vein='e6e7e2', vein_w=.03, net=0, brown=0, rough=.6, relief=.8, petal=True))
    sg, ey = green('daisy-stem', (.16, .25, .07)), Geo(real.material('daisy-eye', color=(.78, .43, .02), rough=.8))
    for i in range(210):
        a, q = r.uniform(0, 6.283), .22 * math.sqrt(r.random())
        d = unit(ring(a) * r.uniform(.4, 1.4) + UP * r.uniform(.3, 1))
        leaf(lg, ring(a) * q + UP * .004, d, side_of(d), r.uniform(.06, .12), .024, w, r, droop=.8, fold=.2, rows=5, cols=4, full=True)
    for i in range(34):
        a, q = i * 2.4, .2 * math.sqrt((i + .5) / 34)
        pts, e = bow(ring(a) * q, ring(a) * 1.6 * q + UP, r.uniform(.3, .48), .12, 9, r, .03)
        tube(sg, pts, np.linspace(.0016, .0011, 9), 5)
        for k in range(4):
            d = unit(ring(r.uniform(0, 6.28)) + UP)
            leaf(lg, pts[1 + k], d, side_of(d), .04, .010, w, r, rows=4, cols=2, full=True)
        f = unit(e + ring(r.uniform(0, 6.28)) * r.uniform(.05, .5))
        bloom_ring(fg, pts[-1], f, 22, .024, .0078, pw, r, .06, r.uniform(.0, .45), rows=5, cols=2, fold=.15, jitter=.07)
        seed_head(ey, pts[-1] + f * .001, f, .0084, 90, .0007, r, .3)
    for g in (lg, fg, sg, ey):
        g.build()


@plant('daffodils', 'Clump of daffodils', ['narcissus', 'spring flowers', 'bulb', 'yellow flower'], 80)
def daffodils(r):
    w, pw = profile(.08, .25), profile(.5, .45)
    lg = blade('daffodil-leaf', leaf_maps('dafl', w, 80, 256, veins=7, parallel=True, dark='3f6a3c', light='6f9660', vein='83a873', net=0, brown=.3, rough=.5))
    fg = blade('daffodil-petal', leaf_maps('dafp', pw, 81, 256, veins=6, parallel=True, dark='f0c51c', light='fbe25a', vein='eec630', net=0, brown=0, rough=.6, relief=.5, petal=True))
    cg, sg = Geo(real.material('daffodil-trumpet', color=(.86, .37, .01), rough=.6)), green('daffodil-stem', (.18, .30, .09))
    for i in range(120):
        a, q = i * 2.4, .13 * math.sqrt((i + .5) / 120)
        d = unit(ring(a) * (.05 + 2.4 * q) + UP)
        leaf(lg, ring(a) * q, d, side_of(d, r.uniform(-.7, .7)), r.uniform(.26, .38), .013, w, r, droop=.55 * r.uniform(.2, 1.5), fold=.3, wave=0, rows=9, cols=2)
    for i in range(15):
        a, q = i * 2.4, .11 * math.sqrt((i + .5) / 15)
        pts, e = bow(ring(a) * q, ring(a) * 1.2 * q + UP, r.uniform(.33, .43), .03, 14, r, .012)
        f = unit(ring(-1.57 + r.normal(0, .8)) + UP * r.uniform(-.1, .2))
        path = np.concatenate([pts, [pts[-1] + UP * .010 + f * .002, pts[-1] + UP * .017 + f * .007, pts[-1] + UP * .020 + f * .015, pts[-1] + UP * .018 + f * .03]])
        tube(sg, path, np.linspace(.0034, .0024, len(path)), 6)
        c = path[-1]
        bloom_ring(fg, c, f, 6, .039, .027, pw, r, .12, .12, rows=10, cols=6, fold=.06, cup=-.15)
        x, y, b = side_of(f), np.cross(f, side_of(f)), np.linspace(0, 6.2832, 37)
        prof = [(.006, 0), (.0078, .008), (.0092, .017), (.0125, .025), (.0165, .0285), (.0155, .029), (.0115, .0245), (.0084, .016), (.007, .006), (.0005, .003)]
        P = np.array([[c + f * (h + (.0015 * math.sin(9 * t) if h > .024 else 0)) + (x * math.cos(t) + y * math.sin(t)) * (q_ * (1 + (.06 * math.sin(9 * t) if h > .024 else 0))) for t in b] for q_, h in prof])
        cg.grid(P, np.zeros((*P.shape[:2], 2)))
    for g in (lg, fg, cg, sg):
        g.build()


@plant('agave', 'Blue agave', ['succulent', 'desert', 'mexico'], 82)
def agave(r):
    g = blade('agave-leaf', leaf_maps('agave', lambda y: np.ones_like(y), 82, 512, veins=5, parallel=True, dark='587a78', light='93aca4', vein='89a59c', vein_w=.01, mid_w=.001, rough=.6, relief=.3, net=0, brown=0,
                                      paint=lambda c, X, Y, W, s, low, mid, rr: c + (hexc('b3b58c') - c) * np.clip((np.abs(X) - .86 + .02 * mid) * 12, 0, .8)[..., None]))
    th = Geo(real.material('agave-spine', color=(.055, .028, .02), rough=.45))
    for i in range(48):
        t, a = i / 48, i * 2.39996
        d = unit(ring(a) * (1.25 - 1.15 * t) + UP * (.22 + t))
        L = (.62 - .16 * t) * r.uniform(.93, 1.05)
        succulent_leaf(g, th, ring(a) * .07 * (1 - t) + UP * (.03 + .13 * t), d, L, .115 - .03 * t, .022, r, -.35 - .2 * (1 - t), 13, 15, 2.3)
    g.build(), th.build()


@plant('bird-of-paradise', 'Bird of paradise', ['strelitzia', 'tropical', 'orange flower'], 83, 2048)
def bird(r):
    w, pw = profile(.6, .6), profile(.3, .8)
    lg = blade('strelitzia-leaf', leaf_maps('strel', w, 83, 1024, veins=26, rise=.35, dark='2c5230', light='54804a', vein='9fb27a', vein_w=.003, mid_w=.028, rough=.4, relief=.8, net=0, brown=.5))
    og = blade('strelitzia-sepal', leaf_maps('strelo', pw, 84, 256, veins=5, parallel=True, dark='dd6208', light='f98f1c', vein='e87512', net=0, brown=0, rough=.45, petal=True))
    bg = blade('strelitzia-petal', leaf_maps('strelb', pw, 85, 256, veins=4, parallel=True, dark='1d2f8a', light='3a55c0', vein='2a40a5', net=0, brown=0, rough=.4, petal=True))
    beak = blade('strelitzia-beak', leaf_maps('strelk', pw, 86, 256, veins=5, parallel=True, dark='4c6a45', light='7f9168', vein='8a5a4a', net=0, brown=.4, rough=.45))
    sg = green('strelitzia-stem', (.19, .27, .11))
    stalked(r, lg, sg, .01, .16, 27, w, (.34, .46), .40, (.6, .95), (.06, .55), .2, .0095, .45, .28, .03, rows=14, cols=6, nod=.25, spread=.8)
    for i in range(5):
        a = -1.57 + (i - 2) * .75
        o = ring(a)
        pts, e = bow(o * .12, o * .32 + UP, r.uniform(.95, 1.15), .1, 10, r, .01)
        tube(sg, pts, np.linspace(.0085, .007, 10), 8)
        d = unit(o + UP * .18)
        c, s = pts[-1], np.cross(d, UP)
        for sd in (1, -1):
            leaf(beak, c - d * .02, d, unit(UP + s * .25 * sd), .20, .036, pw, r, droop=0, fold=0, cup=.5 * sd, wave=0, rows=10, cols=4)
        for k in range(5):
            u = unit(d * (.9 - .32 * k) + UP * 1.15 + s * r.normal(0, .14))
            leaf(og, c + d * (.045 - .006 * k), u, rot(s, u, r.normal(0, .4)), r.uniform(.105, .125), .024, pw, r, droop=-.15, fold=.45, wave=0, rows=8, cols=4)
        for k in range(2):
            u = unit(d + UP * (.55 + .25 * k))
            leaf(bg, c + d * .05, u, s, .10, .014, pw, r, droop=0, fold=.7, wave=0, rows=7, cols=2)
    for g in (lg, og, bg, beak, sg):
        g.build()


@plant('banana-plant', 'Banana plant', ['musa', 'tropical', 'large leaves'], 87, 2048)
def banana(r):
    w = profile(.28, .32)

    def torn(X, Y, W, s, rr):
        k = np.floor(s)
        f = np.abs(s - k - .5)
        pick = np.modf(np.abs(np.sin(k * 12.9 + rr.uniform(0, 9)) * 4375.5))[0]
        ax = np.abs(X) / W
        depth = .25 + .7 * np.modf(pick * 7.3)[0]
        gap = np.where((pick < .30) & (ax > depth), (f - .16 * np.clip((ax - depth) / .5, 0, 1)) / 26, 1.)
        return np.minimum(W - np.abs(X), gap)
    lg = blade('banana-leaf', leaf_maps('banana', w, 87, 1024, veins=30, rise=.18, dark='3c6e22', light='76a43c', vein='b9c77c', vein_w=.0028, mid_w=.035, rough=.38, relief=.8, net=0, brown=.9, mask=torn), True)
    sg = green('banana-midrib', (.38, .45, .15))
    tk = Geo(real.material('banana-trunk', maps=sf.bark('banana-trunk', ('4a3a22', '8a8347', 'b3b36e'), 60, 14, .12, .5, seed=87, rough=.6)))
    for x, y, H, n, k in ((0, 0, 1.55, 9, 1.), (.32, .2, .8, 6, .62)):
        pts, _ = bow([x, y, 0], [r.normal(0, .05), 0, 1], H, .03, 12, r, .01)
        tube(tk, pts, np.linspace(.105, .058, 12) * (.55 + .45 * k), 16, .7, .1, r)
        for i in range(n):
            t, a = (i + .5) / n, i * 2.4
            o = ring(a)
            st, e = bow(pts[-1] - UP * .1, o * (.10 + .75 * t) + UP, .5 * k, .5 * t, 8, r, .01)
            tube(sg, st, np.linspace(.03, .016, 8) * k, 8)
            L = r.uniform(1.3, 1.6) * k
            leaf(lg, st[-1], e, side_of(e, r.normal(0, .15)), L, L * .30, w, r, droop=.5 + 1.0 * t, fold=.25, wave=.05, rows=18, cols=8, full=True)
    for g in (lg, sg, tk):
        g.build()


@plant('grass-tuft', 'Tuft of long meadow grass', ['grass', 'meadow', 'ground cover'], 88)
def tuft(r):
    w = profile(.05, .5)
    g = blade('grass-blade', leaf_maps('tuft', w, 88, 256, veins=4, parallel=True, dark='3a5c1f', light='82a146', vein='93ad58', vein_w=.06, mid_w=.08, net=0, brown=1., rough=.55,
                                       paint=lambda c, X, Y, W, s, low, mid, rr: c + (hexc('c0ab6a') - c) * np.clip(rr.uniform(-.5, .5) + (Y - .6) * 1.2, 0, .8)[..., None]))
    for i in range(1300):
        a, q = r.uniform(0, 6.283), .16 * r.random() ** .6
        L = r.uniform(.12, .38) * (1.15 - 2 * q)
        d = unit(ring(a) * r.uniform(0, .9) * (.3 + 4 * q) + ring(r.uniform(0, 6.3)) * .15 + UP)
        leaf(g, ring(a) * q, d, side_of(d, r.uniform(-1, 1)), L, r.uniform(.0035, .0065), w, r, droop=1.3 * r.random() ** 1.5, fold=.3, wave=0, rows=6, cols=2)
    g.build()


@plant('sword-fern', 'Woodland fern', ['polystichum', 'fern', 'forest', 'shade plant'], 89)
def swordfern(r):
    w = profile(.2, .5)
    lg = blade('fern-leaflet', leaf_maps('sfern', w, 89, 256, veins=12, rise=.4, dark='28481a', light='587e32', vein='769352', mask=serrate(w, 14, .16), net=0, brown=.5, rough=.5), True)
    sg = green('fern-stem', (.19, .12, .045), .7)
    for i in range(27):
        t, a = (i + .5) / 27, i * 2.4
        pts, _ = bow(ring(a) * .04, ring(a) * (.12 + .95 * t) + UP, r.uniform(.62, .9), 1.1 + .4 * t, 14, r, .02)
        pts[:, 2] = np.maximum(pts[:, 2], .01)
        tube(sg, pts, np.linspace(.0034, .0008, 14), 5)
        frond(r, lg, pts, w, 30, .105, .02, .14, .45, .05, 1.3, 5, 2, lambda q: min(1, .45 + q * 5) * (1 - q ** 2.2) + .07)
    lg.build(), sg.build()


@plant('ivy', 'Trailing ivy over the ground', ['hedera', 'climber', 'ground cover'], 90)
def ivy(r):
    def lobed(X, Y, W, s, rr):
        y = Y - .22
        a, q = np.arctan2(X * .6, y), np.hypot(X * .6, y)
        R = np.full(X.shape, .14)
        for b, L in ((0, .74), (1.0, .58), (-1.0, .58), (2.05, .34), (-2.05, .34)):
            R = np.maximum(R, L * (1 - .75 * np.clip(np.abs(a - b) / .62, 0, 1) ** .8))
        return np.maximum(R - q, .012 - np.where(y < 0, np.abs(X * .6), 9))
    one = lambda y: np.ones_like(np.asarray(y, float))
    lm = leaf_maps('ivy', one, 90, 512, veins=3, rise=1.3, dark='1c3a1a', light='3c6230', vein='a5b98c', vein_w=.012, mid_w=.012, mask=lobed, rough=.36, net=900, brown=.05)
    lg, sg = blade('ivy-leaf', lm, True), Geo(real.material('ivy-stem', maps=sf.smooth_bark('ivy-bark')))
    for i in range(22):
        a = i * 2.4 + r.normal(0, .3)
        p, d, pts = ring(a) * .03 + UP * .02, ring(a), []
        n = r.integers(14, 24)
        for k in range(n):
            pts.append(p)
            d = unit(d + r.normal(0, .24, 3) * [1, 1, .25] + UP * ((.045 - p[2]) * 6))
            p = p + d * .036
            p[2] = max(p[2], .008)
        tube(sg, pts, np.linspace(.0035, .0013, n), 5, .3)
        for k in range(1, n):
            for m in range(2):
                o = unit(rot(d, UP, r.uniform(-1.6, 1.6)) * .6 + UP)
                st, e = bow(pts[k], o, r.uniform(.03, .085), .5, 4)
                tube(sg, st, np.full(4, .0009), 3, .3)
                f = unit(e * [1, 1, 0] + ring(r.uniform(0, 6.3)) * .7 + UP * .12)
                L = r.uniform(.045, .078) * (1.1 - .4 * k / n)
                leaf(lg, st[-1], f, side_of(f, r.uniform(-.4, .4)), L, L * 1.12, one, r, droop=.6, fold=.1, wave=.03, rows=5, cols=4, full=True)
    lg.build(), sg.build()


if __name__ == '__main__':
    for k in sys.argv[1:] or ALL:
        ALL[k]()
