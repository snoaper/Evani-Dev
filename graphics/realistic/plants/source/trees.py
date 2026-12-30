"""Garden and street trees. Usage: python trees.py [id ...]"""
import math
import sys
import numpy as np
from botany import *

ALL = {}


def tree(id, title, tags, seed=1, tex=1536):
    def deco(fn):
        def go():
            real.reset()
            fn(np.random.default_rng(seed))
            real.export('plants', id, title, tags + ['tree'], tex=tex)
        ALL[id] = go
        return fn
    return deco


def crown(peak=.34, base=.55, power=.6):
    """Rounded crown: limb length rises from `base` to full at `peak`, then narrows to the top."""
    return lambda t: base + (1 - base) * math.sin(min(t / peak, 1) * math.pi / 2) if t < peak else max(.12, 1 - ((t - peak) / (1.03 - peak)) ** 1.9) ** power


def reach(p, d, env):
    """Distance from p along d to the crown outline: (centre height, radius, height above, depth below)."""
    z, R, up, down = env
    best = 0.
    for t in np.linspace(.05, 2.2, 44) * R:
        q = p + d * t
        h = (q[2] - z) / (up if q[2] > z else down)
        if (q[0] ** 2 + q[1] ** 2) / R ** 2 + h * h > 1:
            break
        best = t
    return max(best, R * .08)


def broadleaf(r, bark, atlas, height, trunk, crown_base=.28, spread=.42, limbs=15, tint=None, leafrough=.55, card=.62,
              angle=(1.15, .45), lift=.35, wander=.13, sub=7, subsub=5, tile=1.1, clear_top=.96, droop=.5, density=1.,
              shape=crown(), flare=.9, lean=.02, env=None):
    """Trunk, limbs, side branches and leafy twigs. `shape` gives limb length up the crown."""
    b = Geo(real.material('bark', maps=bark, tint=tint))
    t = Geo(real.material('leaves', maps=atlas, cutout=True, rough=leafrough))
    T = Tree(r, b, t, tile, card)
    main = T.limb([0, 0, -.05], [r.normal(0, lean), r.normal(0, lean), 1], height * clear_top, trunk, 16, wander * .35, .5,
                  .93, flare, 20)
    az = r.uniform(0, 6)
    for i in range(limbs):
        q = i / (limbs - 1)
        f = crown_base + (.97 - crown_base) * q ** .9
        p, d, rad = T.at(main, f)
        az += 2.4 + r.normal(0, .25)
        a = angle[0] + (angle[1] - angle[0]) * q ** 1.6 + r.normal(0, .13)
        out = np.array([math.cos(az), math.sin(az), 0])
        L = height * spread * shape(q) * r.uniform(.78, 1.2)
        aim = out * math.sin(a) + d * math.cos(a)
        if env:
            L = reach(p, unit(aim + UP * lift * .5), env) * r.uniform(.80, 1.04)
        l1 = T.limb(p, aim, L, min(rad * .72, L * .022 + .01), 9, wander, lift, .86, 0, 8)
        n2 = max(3, round(sub * (1 - .35 * q) * (L / (env[1] if env else height * spread)) ** .7))
        for j in range(n2):
            g = .25 + .72 * (j + r.uniform(0, .6)) / n2
            p2, d2, r2 = T.at(l1, min(g, 1))
            s2 = rot(side_of(d2), d2, (0 if j % 2 else math.pi) + r.normal(0, .5))
            L2 = L * r.uniform(.3, .46) * (1.15 - .5 * g)
            if env:
                L2 = min(max(L2, .16 * env[1]), max(card * .5, reach(p2, unit(d2 * .7 + s2 * .8 + UP * lift * .4), env)))
            l2 = T.limb(p2, d2 * .7 + s2 * .8, L2, r2 * .6, 5, wander * 1.3, lift * .8, .8, 0, 5)
            for k in range(max(2, round(subsub * density))):
                h = .2 + .78 * (k + r.uniform(0, 1)) / max(2, round(subsub * density))
                p3, d3, r3 = T.at(l2, min(h, 1))
                s3 = rot(side_of(d3), d3, r.uniform(0, 6.28))
                L3 = L2 * r.uniform(.22, .4)
                d4 = unit(d3 * .6 + s3 * .9 + UP * .15)
                T.bark.grid(*sliver(p3, d4, L3, max(r3 * .5, .003)))
                for e in (.45, 1.):
                    T.leafcard(p3 + d4 * L3 * e, d4 + r.normal(0, .35, 3))
            T.leafcard(l2[0][-1], l2[1][-1])
        T.leafcard(l1[0][-1], l1[1][-1])
    T.finish(droop)
    return T


def sliver(p, d, L, rad):
    """Three-sided twig, cheap enough to use by the thousand."""
    s = side_of(d)
    q = np.cross(d, s)
    a = np.linspace(0, 2 * math.pi, 4)
    ring = np.outer(np.cos(a), s) + np.outer(np.sin(a), q)
    P = np.stack([p + ring * rad, p + d * L + ring * rad * .3])
    return P, np.stack(np.broadcast_arrays(a / 6.28, np.array([[0.], [L]])), -1)


@tree('oak', 'English oak', ['quercus', 'broadleaf', 'park'], 11)
def oak(r):
    w = profile(.95, .6)

    def lobes(X, Y, W, s, rr):
        k = .62 + .38 * np.abs(np.sin(math.pi * (Y * 4.6 + .12 * np.sign(X) + rr.uniform(-.1, .1)))) ** .75
        return W * np.where(Y > .06, k, 1) * 1.02 + .012 - np.abs(X)
    lm = leaf_maps('oak', w, 11, 512, veins=5, rise=.75, dark='2b4417', light='587232', vein='8a9a56', mask=lobes, rough=.5)
    at = twig_atlas('oak', lm, True, leafy_twig(w, 11, .2, .62, 1.15, full=True, sub=5))
    broadleaf(r, sf.bark('oak-bark', ('2a231b', '5f5345', '8f8474'), 260, 4.5, .3, moss=.12, seed=11), at, 13, .42, .2, .5, 32, sub=11, subsub=8, wander=.17, card=.66, droop=.4, angle=(1.3, .55), env=(7.4, 5.7, 5.6, 4.6))


def serrate(w, n=16, d=.07, k=1.0):
    """Toothed edge for leaf_maps."""
    def go(X, Y, W, s, rr):
        f = Y * n + .15 * np.sign(X)
        return W * k * (1 - d + d * 1.6 * (1 - (f - np.floor(f)))) - np.abs(X)
    return go


def palmate(points, spread, sharp=2.2, teeth=.05, centre=.30):
    """Hand-shaped leaf, such as maple. `points` are (angle, reach) from the stalk's end."""
    def go(X, Y, W, s, rr):
        y = Y - centre
        a, q = np.arctan2(X, y), np.hypot(X * .55, y)
        a = np.arctan2(X * .55, y)
        reach = np.full(X.shape, .10)
        for b, L in points:
            for sg in ((1, -1) if b else (1,)):
                reach = np.maximum(reach, L * np.clip(1 - np.abs(a - sg * b) / spread, 0, 1) ** (1 / sharp) * (1 - .42 * np.clip(np.abs(a - sg * b) / spread, 0, 1)))
        reach = reach * (1 - teeth + teeth * 2 * np.abs(((a * 7) % 1) - .5))
        stalk = .012 - np.where(y < 0, np.abs(X * .55), 9)
        return np.maximum(reach - q, stalk)
    return go


def fruit(name, colors, pts, size, r, squash=.9, rough=.3):
    """Round fruit hanging at the given points."""
    g = Geo(real.material(name, maps=sf.smooth_bark(name, colors, 0, rough=rough)))
    z = np.linspace(-1, 1, 9)
    for p in pts:
        s = size * r.uniform(.85, 1.12)
        ax = unit(r.normal(0, .25, 3) + UP)
        tube(g, np.asarray(p) + np.outer(z * s * squash, ax), np.sqrt(np.clip(1 - z ** 2, .02, 1)) * s, 10, size * 5)
    g.build()


def spray_atlas(name, needle, colors, builder_args, seed=1):
    """Needle-leaf twig pictures for pines, spruces and cypresses."""
    w = profile(.2, .25)
    lm = leaf_maps(name + '-n', w, seed, 256, veins=3, parallel=True, dark=colors[0], light=colors[1], vein=colors[1], vein_w=.05, mid_w=.15,
                   net=0, brown=0, rough=.5)
    n_side, L, wide, ang, twigs, clump = builder_args

    def go(lg, sg, o, r):
        def stem(o, d, length, count):
            pts, _ = bow(o, d, length, 0, 8, r, .02)
            pts[:, 2] = o[2]
            tube(sg, pts, np.linspace(.007, .003, 8), 5)
            for i in range(count):
                t = (.04 + .96 * i / count) if not clump else (.35 + .65 * (i / count) ** .6)
                p = np.array([np.interp(t, np.linspace(0, 1, 8), pts[:, j]) for j in range(3)])
                a = ang * r.uniform(.6, 1.2) * (1 - .45 * t) * (1 if i % 2 else -1)
                dd = unit(rot(unit(d), UP, a) + UP * r.uniform(-.5, .7))
                leaf(lg, p, dd, side_of(dd), L * r.uniform(.75, 1.1), wide, w, r, droop=.15, fold=0, wave=0, rows=4, cols=2)
        stem(o, np.array([0, 1., 0]), .9, n_side * 2)
        for j in range(twigs):
            t = .1 + .7 * j / max(1, twigs)
            stem(o + np.array([0, .9 * t, -.01]), unit([(.9 if j % 2 else -.9), 1, 0]), (.5 - .34 * t), int(n_side * (1.1 - .7 * t)))
    return twig_atlas(name, lm, False, go, seed=seed)


def conifer(r, bark, atlas, height, trunk, spread, whorls, per, card, start=.08, up=.0, droop=.35, tip=.98, sub=6, shape=None, rough=.6, jitter=.3, bend=0.):
    b = Geo(real.material('bark', maps=bark))
    t = Geo(real.material('needles', maps=atlas, cutout=True, rough=rough))
    T = Tree(r, b, t, 1., card, card * .95, normal_mix=.45)
    T.crowd = 60  # needles overlap closely all the way up
    main = T.limb([0, 0, -.05], [r.normal(0, .015), 0, 1], height * tip, trunk, 18, .02 + bend, .1, .96, .6, 16)
    T.crown = main[0][len(main[0]) // 3] * 1.
    shape = shape or (lambda q: (1 - q) ** .85 * (.75 + .25 * min(1, q * 8)) + .03)
    for i in range(whorls):
        q = (i + r.uniform(-jitter, jitter)) / whorls
        q = min(max(q, 0), 1)
        p, d, rad = T.at(main, start + (1 - start) * q)
        for k in range(per):
            a = i * 1.1 + k * 6.283 / per + r.normal(0, .2)
            o = np.array([math.cos(a), math.sin(a), 0])
            L = max(card * .22, spread * shape(q) * r.uniform(.8, 1.12))
            l1 = T.limb(p, unit(o + UP * (up + .75 * q ** 2 + r.normal(0, .08))), L, max(.006, min(rad * .4, L * .014)), 5, .05, -droop, .85, 0, 5)
            m = max(1, round(sub * L / spread))
            for j in range(m):
                g = .18 + .82 * (j + .5) / m
                p2, d2, _ = T.at(l1, g)
                s2 = side_of(d2) * (1 if j % 2 else -1)
                for sg in (1, -1):
                    T.leafcard(p2, d2 * .55 + s2 * sg * .85 * (1.1 - g * .6) + UP * r.normal(-.1, .2), (1.15 - .35 * g) * min(1, .4 + L / card * .35))
            T.leafcard(l1[0][-2], l1[1][-1], min(.9, .35 + L / card * .35))
    for k in range(5):
        T.leafcard(main[0][-1] - UP * card * .13 * k, UP * 1.6 + r.normal(0, .35, 3), .42 + .05 * k)
    T.finish(.3)


@tree('silver-birch', 'Silver birch', ['betula', 'broadleaf'], 41)
def birch_(r):
    w = profile(.55, .95)
    lm = leaf_maps('birch-l', w, 41, 512, veins=8, rise=.6, dark='3a5c1e', light='6d8f38', vein='9cb066', mask=serrate(w, 13, .13), rough=.48)
    at = twig_atlas('birch-t', lm, True, leafy_twig(w, 11, .13, .76, 1.0, full=True, sub=6, droop=.6))
    broadleaf(r, sf.birch(), at, 13, .16, .27, .27, 32, card=.62, sub=9, subsub=6, angle=(.75, .35), lift=-.45, wander=.12, tile=.9, droop=1.3, flare=.5,
              env=(6.9, 2.8, 6.2, 4.6))


@tree('red-maple-autumn', 'Red maple in autumn', ['acer', 'fall', 'broadleaf'], 42)
def maple(r):
    w = lambda y: np.ones_like(np.asarray(y, float))

    def autumn(c, X, Y, W, s, low, mid, rr):
        t = np.clip(.5 + .25 * low + rr.uniform(-.35, .35), 0, 1)[..., None]
        return (hexc('a3231a') * (1 - t) + hexc('dd7a26') * t) * (.92 + .06 * mid[..., None])
    lm = leaf_maps('maple-l', w, 42, 512, veins=5, rise=1.1, paint=autumn, vein='e0a04c', brown=.15, rough=.5,
                   mask=palmate(((0, .66), (.86, .60), (1.75, .36)), .42, teeth=.10))
    at = twig_atlas('maple-t', lm, True, leafy_twig(w, 8, .2, 1.0, 1.1, pairs=True, full=True, sub=5, droop=.7))
    broadleaf(r, sf.bark('maple-bark', ('3a342e', '6f675c', '9b9385'), 240, 6, .22, seed=42), at, 11, .24, .19, .40, 27, card=.62, sub=9, subsub=8, angle=(1.15, .5),
              lift=.45, wander=.13, env=(5.8, 3.7, 5.2, 3.8))


@tree('weeping-willow', 'Weeping willow', ['salix', 'broadleaf', 'waterside'], 43)
def willow(r):
    w = profile(.6, .9)
    lm = leaf_maps('willow-l', w, 43, 256, veins=9, rise=.5, dark='49682c', light='88a14c', vein='b3bf7c', net=0, rough=.5)
    at = twig_atlas('willow-t', lm, False, leafy_twig(w, 26, .30, .17, .5, droop=.4, stem=.008))
    b = Geo(real.material('bark', maps=sf.bark('willow-bark', ('2f281f', '64584a', '968a78'), 150, 5, .32, seed=43)))
    t = Geo(real.material('leaves', maps=at, cutout=True, rough=.5))
    T = Tree(r, b, t, 1.1, .62, .50, normal_mix=.5)
    main = T.limb([0, 0, -.05], [.03, 0, 1], 4.6, .42, 9, .06, .2, .5, 1., 20)
    T.crown = np.array([0, 0, 4.2])
    for i in range(19):
        a, q = i * 2.4, i / 18
        p, d, rad = T.at(main, .52 + .48 * q)
        o = np.array([math.cos(a), math.sin(a), 0])
        l1 = T.limb(p, o * (1.0 - .65 * q) + UP * 1.05, r.uniform(3.4, 4.6), rad * .5, 9, .1, -.75, .85, 0, 8)
        for j in range(20):
            p2, d2, r2 = T.at(l1, .22 + .78 * (j + r.random()) / 20)
            o2 = unit(np.array([p2[0], p2[1], 0]) + r.normal(0, .9, 3) * [1, 1, 0])
            drop = min(p2[2] - r.uniform(.5, 1.7), 4.8)
            if drop < .5:
                continue
            pts, _ = bow(p2, o2 * 1. + UP * .5, drop * 1.08, 2.3, 9, r, .035)
            tube(T.bark, pts, np.linspace(max(.004, min(r2 * .4, .014)), .002, 9), 3, .5)
            n = int(drop / .2)
            for k in range(n):
                x = (.12 + .88 * k / n) * 8
                m = min(int(x), 7)
                pp, dd = pts[m] + (pts[m + 1] - pts[m]) * (x - m), unit(pts[m + 1] - pts[m])
                T.leafcard(pp, dd + r.normal(0, .16, 3), .85)
    T.finish(.2)


@tree('cherry-blossom', 'Cherry tree in blossom', ['prunus', 'sakura', 'spring', 'flowering'], 44)
def cherry(r):
    pw, lw = profile(.6, .35), profile(.6, .8)
    pm = leaf_maps('sakura', pw, 44, 256, veins=5, rise=.9, dark='eab8c6', light='fbe6ea', vein='e39fb4', net=0, brown=0, rough=.6, relief=.4)

    def go(lg, sg, o, r):
        main, _ = bow(o, [0, 1., 0], .86, 0, 8)
        tube(sg, main, np.linspace(.011, .005, 8), 6)
        for i in range(44):
            t = r.uniform(.12, 1)
            a = r.uniform(-1.4, 1.4)
            c = o + np.array([math.sin(a) * r.uniform(.04, .30) * (1.1 - .4 * t), .86 * t + .06 * math.cos(a), r.uniform(0, .12)])
            f = unit([r.normal(0, .55), r.normal(0, .55), 1])
            tube(sg, np.array([o + [0, .86 * t, 0], c - f * .01]), [.0022, .0018], 3)
            x = side_of(f)
            for k in range(5):
                d = rot(x, f, k * 1.2566 + r.normal(0, .05))
                leaf(lg, c, unit(d + f * .25), np.cross(d, f), .058, .054, pw, r, droop=.3, fold=.05, cup=-.2, wave=.05, rows=5, cols=4)
    at = twig_atlas('sakura-t', pm, False, go, seed=44)
    broadleaf(r, sf.smooth_bark('sakura-bark', ('352a26', '5f4e47', '8a786d'), 1.1), at, 6.2, .17, .26, .50, 28, card=.40, sub=10, subsub=8, angle=(1.2, .75), lift=.3,
              wander=.17, clear_top=.8, shape=crown(.45, .75, .45), droop=.3, leafrough=.65, env=(4., 3.4, 2.5, 2.))


@tree('olive-tree', 'Olive tree', ['olea', 'mediterranean', 'evergreen'], 45)
def olive(r):
    w = profile(.6, .6)
    lm = leaf_maps('olive-l', w, 45, 256, veins=8, rise=.4, dark='4c5b3a', light='8b9873', vein='aab38f', net=0, rough=.5)
    at = twig_atlas('olive-t', lm, False, leafy_twig(w, 11, .14, .24, .9, pairs=True, sub=6, droop=.2))
    broadleaf(r, sf.bark('olive-bark', ('38322b', '756c60', 'a69d8f'), 120, 3, .4, seed=45), at, 5, .24, .3, .42, 28, card=.36, sub=10, subsub=8, angle=(1.25, .7), lift=.4,
              wander=.26, tile=.8, flare=1.3, clear_top=.85, droop=.3, lean=.10, env=(3.1, 2.3, 2., 1.5))


@tree('scots-pine', 'Scots pine', ['pinus', 'conifer', 'evergreen'], 46)
def pine(r):
    at = spray_atlas('pine-t', None, ('2f4a2b', '5e7a4c'), (150, .23, .0055, 1.15, 6, True), 46)
    b = Geo(real.material('bark', maps=sf.bark('pine-bark', ('3a271c', '8a5a3b', 'bd8a63'), 110, 2.6, .3, seed=46)))
    t = Geo(real.material('needles', maps=at, cutout=True, rough=.6))
    T = Tree(r, b, t, 1.2, .72, .72, normal_mix=.45)
    main = T.limb([0, 0, -.05], [.04, .02, 1], 14, .27, 18, .035, .3, .88, .5, 18)
    T.crown = np.array([0, 0, 9.])
    for i in range(24):
        q = i / 23
        p, d, rad = T.at(main, .45 + .54 * q)
        a = i * 2.4 + r.normal(0, .3)
        o = np.array([math.cos(a), math.sin(a), 0])
        l1 = T.limb(p, o + UP * (.1 + .7 * q), 3.6 * math.sin(math.pi * (.3 + .62 * q)) * r.uniform(.75, 1.15), rad * .5, 8, .16, .35, .85, 0, 7)
        for j in range(8):
            p2, d2, r2 = T.at(l1, .3 + .7 * (j + r.random()) / 8)
            l2 = T.limb(p2, d2 * .6 + side_of(d2) * (.9 if j % 2 else -.9) + UP * .35, r.uniform(.6, 1.2), max(r2 * .5, .012), 4, .15, .5, .8, 0, 4)
            for k in range(13):
                p3, d3, _ = T.at(l2, .3 + .7 * (k + r.random()) / 13)
                T.leafcard(p3, d3 * .5 + UP * .55 + r.normal(0, .55, 3), .8)
    T.finish(.15)


@tree('norway-spruce', 'Norway spruce', ['picea', 'conifer', 'evergreen', 'christmas tree'], 47)
def spruce(r):
    at = spray_atlas('spruce-t', None, ('25431f', '56763f'), (62, .075, .011, .95, 9, False), 47)
    conifer(r, sf.bark('spruce-bark', ('33271f', '6a5546', '97806c'), 420, 1.8, .25, seed=47), at, 11, .19, 2.7, 46, 6, .60, .03, .05, .45, sub=10)


@tree('italian-cypress', 'Italian cypress', ['cupressus', 'conifer', 'mediterranean'], 48)
def cypress(r):
    at = spray_atlas('cypress-t', None, ('34502a', '64804a'), (70, .05, .013, .6, 11, False), 48)
    conifer(r, sf.bark('cypress-bark', ('3b3027', '75665a', 'a09184'), 160, 8, .3, seed=48), at, 8, .13, .62, 54, 6, .46, .03, 1.9, -.4, sub=3,
            shape=lambda q: (math.sin(math.pi * (.16 + .8 * q)) ** .7))


@tree('coconut-palm', 'Coconut palm', ['cocos', 'tropical', 'beach'], 49)
def coconut(r):
    w = profile(.12, .6)
    lm = leaf_maps('coco', w, 49, 512, veins=5, parallel=True, dark='365a1f', light='6c8e36', vein='a3b060', vein_w=.03, mid_w=.05, net=0, brown=.8, rough=.42)
    b = Geo(real.material('bark', maps=sf.palm_trunk('coco-trunk', rings=8)))
    t, st = Geo(real.material('frond', maps=lm)), Geo(real.material('frond-stem', color=(.36, .36, .12), rough=.5))
    pts, d = bow([0, 0, -.05], [.32, 0, 1], 8.6, -.42, 26, r, .008)
    rad = .125 + .11 * np.exp(-np.linspace(0, 9, 26)) - .02 * np.linspace(0, 1, 26)
    tube(b, pts, rad, 16, .9, .25, r)
    top = pts[-1]
    from house import frond
    for i in range(27):
        q, a = (i + .5) / 27, i * 2.4 + r.normal(0, .1)
        o = np.array([math.cos(a), math.sin(a), 0])
        f, _ = bow(top + o * .07 - UP * .15 * q, o * (.25 + 1.0 * q) + UP * (1.25 - 1.35 * q), r.uniform(3.0, 3.7), 1.3 + .3 * q, 16, r, .01)
        tube(st, f, np.linspace(.036, .004, 16), 6)
        frond(r, t, f, w, 46, .78, .05, .16, 1.5, -.15, 1.1, 5, 2, lambda x: math.sin(math.pi * (.2 + .74 * x)) ** .8)
    nut = Geo(real.material('coconut', maps=sf.smooth_bark('nut', ('5b6a24', '8b9440', 'b09a52'), .0, rough=.45)))
    for i in range(9):
        a = i * 2.4
        c = top + np.array([math.cos(a), math.sin(a), 0]) * .23 + UP * (-.32 - .1 * (i % 3))
        z = np.linspace(-1, 1, 12)
        tube(nut, c + np.outer(z * .14, unit([math.cos(a) * .35, math.sin(a) * .35, 1])), np.sqrt(np.clip(1 - z ** 2, .0004, 1)) * .105, 14, .4)
        tube(st, np.array([top - UP * .1, c + UP * .13]), [.012, .009], 5)
    for g in (b, t, st, nut):
        g.build()


@tree('lombardy-poplar', 'Lombardy poplar', ['populus', 'broadleaf', 'windbreak', 'column'], 50)
def poplar(r):
    w = profile(.42, .9)
    lm = leaf_maps('poplar-l', w, 50, 256, veins=6, rise=.6, dark='33561c', light='688c35', vein='9db263', mask=serrate(w, 15, .06), rough=.4)
    at = twig_atlas('poplar-t', lm, True, leafy_twig(w, 11, .15, .95, 1.0, full=True, sub=5))
    broadleaf(r, sf.bark('poplar-bark', ('35302a', '716a5e', '9c9586'), 200, 6, .26, seed=50), at, 16, .26, .07, .15, 44, card=.62, sub=6, subsub=4, angle=(.42, .25), lift=.7,
              wander=.08, env=(7.2, 1.45, 8.7, 6.2))


@tree('apple-tree', 'Apple tree with fruit', ['malus', 'orchard', 'fruit'], 51)
def apple(r):
    w = profile(.6, .75)
    lm = leaf_maps('apple-l', w, 51, 256, veins=7, rise=.6, dark='34531f', light='62853a', vein='9aae6c', mask=serrate(w, 18, .05), rough=.5)
    at = twig_atlas('apple-t', lm, True, leafy_twig(w, 10, .19, .6, 1.1, full=True, sub=5))
    T = broadleaf(r, sf.bark('apple-bark', ('3b332b', '776b5d', 'a59b8b'), 260, 2.4, .24, seed=51), at, 4.4, .15, .28, .46, 18, card=.40, sub=10, subsub=7, angle=(1.3, .75), lift=.3,
                  wander=.2, clear_top=.82, env=(2.75, 2.1, 1.75, 1.5))
    c = [p + d * .1 - UP * r.uniform(.10, .20) for p, d, s in T.cards if np.hypot(p[0], p[1]) > .9]
    fruit('apple', ('8c1a16', 'c22f22', 'd5743a'), [c[i] for i in r.choice(len(c), 150, False)], .046, r)


@tree('ginkgo-autumn', 'Ginkgo in autumn yellow', ['ginkgo biloba', 'fall', 'street tree'], 52)
def ginkgo(r):
    w = lambda y: np.ones_like(np.asarray(y, float))

    def fan(X, Y, W, s, rr):
        q, a = np.hypot(X * .62, Y - .12), np.arctan2(X * .62, Y - .12)
        edge = .80 + .02 * np.sin(a * 17) - .22 * np.exp(-(a / .06) ** 2)
        return np.maximum(np.minimum(edge - q, (1.02 - np.abs(a)) * q), .014 - np.where(Y < .16, np.abs(X * .62), 9))
    lm = leaf_maps('ginkgo-l', w, 52, 256, veins=14, parallel=True, dark='c99a1e', light='f0cf45', vein='e2b93a', vein_w=.01, mid_w=.001, mask=fan, net=0, brown=.1, rough=.55)
    at = twig_atlas('ginkgo-t', lm, True, leafy_twig(w, 11, .16, 1.1, 1.2, full=True, sub=5, droop=.3))
    broadleaf(r, sf.bark('ginkgo-bark', ('423a30', '80766a', 'aca294'), 180, 5, .3, seed=52), at, 11, .21, .2, .30, 26, card=.60, sub=9, subsub=7, angle=(1.0, .35), lift=.35, wander=.12,
              shape=crown(.22, .7, .85))


@tree('eucalyptus', 'Eucalyptus', ['gum tree', 'evergreen', 'australia'], 53)
def gum(r):
    w = profile(.6, .95)
    lm = leaf_maps('gum-l', w, 53, 256, veins=10, rise=.8, dark='4d6448', light='87997a', vein='b3ba93', net=0, rough=.42)
    at = twig_atlas('gum-t', lm, False, leafy_twig(w, 9, .34, .17, .9, sub=4, droop=.9))
    broadleaf(r, sf.smooth_bark('gum-bark', ('8a7a68', 'c7b9a5', 'e4dccf'), .35, seed=53), at, 15, .28, .38, .3, 20, card=.70, sub=8, subsub=7, angle=(.8, .4), lift=.55, wander=.18, tile=1.6,
              droop=1.1, shape=lambda t: .75 + .3 * math.sin(3 * t))


@tree('bare-winter-tree', 'Bare tree in winter', ['leafless', 'winter', 'dead tree', 'broadleaf'], 54)
def bare(r):
    b = Geo(real.material('bark', maps=sf.bark('winter-bark', ('2c2722', '61594e', '8d8577'), 240, 5, .28, moss=.1, seed=54)))
    T = Tree(r, b, Geo(real.material('none')), 1.1)

    def split(p, d, L, rad, lev):
        l = T.limb(p, d, L, rad, [3, 4, 5, 6, 7, 9][lev], .13 + .02 * (5 - lev), .25, .45 if lev else .8, .9 if lev == 5 else 0, [3, 3, 4, 6, 10, 20][lev])
        if not lev:
            return
        az = r.uniform(0, 6)
        for k in range(r.integers(1, 4) if lev < 5 else 4):
            s = rot(side_of(l[1][-1]), l[1][-1], az + k * 2.2)
            split(l[0][-1], l[1][-1] + s * r.uniform(.4, .75), L * r.uniform(.66, .86), l[2][-1] * .8, lev - 1)
        for k in range(3 if lev < 5 else 2):
            q, dd, rr = T.at(l, r.uniform(.45, .9))
            s = rot(side_of(dd), dd, az + 1 + k * 2.4)
            split(q, dd * .6 + s * .85, L * r.uniform(.42, .62), rr * .5, max(lev - 2, 0))
    split(np.array([0, 0, -.05]), UP, 2.9, .30, 5)
    b.build()


@tree('fan-palm', 'Mexican fan palm', ['washingtonia', 'tropical', 'street tree'], 55)
def fanpalm(r):
    w = profile(.35, .75)
    lm = leaf_maps('fan', w, 55, 512, veins=5, parallel=True, dark='3a5c24', light='70903f', vein='a0b060', vein_w=.03, mid_w=.04, net=0, brown=.8, rough=.42)
    dm = leaf_maps('fan-dry', w, 56, 256, veins=5, parallel=True, dark='7a6038', light='b0925e', vein='c0a678', vein_w=.03, mid_w=.04, net=0, brown=.5, rough=.8)
    b, t = Geo(real.material('bark', maps=sf.palm_trunk('fan-trunk', rings=12, seed=55))), Geo(real.material('frond', maps=lm))
    dr, st = Geo(real.material('dry-frond', maps=dm)), Geo(real.material('frond-stem', color=(.30, .27, .09), rough=.5))
    pts, _ = bow([0, 0, -.05], [.03, 0, 1], 9, -.02, 20, r, .006)
    tube(b, pts, .17 + .16 * np.exp(-np.linspace(0, 10, 20)), 18, 1., .15, r)
    top = pts[-1]
    for i in range(46):
        q, a = (i + .5) / 46, i * 2.4
        dry = q > .68
        o = np.array([math.cos(a), math.sin(a), 0])
        h = -math.cos(q * math.pi * .98)
        f, e = bow(top + o * .13 - UP * q * .5, o * (1 - .75 * h * h) - UP * h * 1.05, r.uniform(.9, 1.15) if not dry else .7, .35, 7, r, .02)
        tube(st, f, np.linspace(.022, .010, 7), 4)
        s = side_of(e)
        up = np.cross(s, e)
        for k in range(27):
            x = (k / 26 * 2 - 1) * 1.95
            d = unit(e * math.cos(x) + s * math.sin(x) + up * .12)
            leaf(dr if dry else t, f[-1], d, unit(np.cross(d, up)), (.78 - .11 * abs(x)) * r.uniform(.92, 1.05), .062, w, r, droop=(1.5 if dry else .9) * r.uniform(.6, 1.3), fold=.4,
                 wave=.01, rows=6, cols=2)
    for g in (b, t, dr, st):
        g.build()


if __name__ == '__main__':
    for k in sys.argv[1:] or ALL:
        ALL[k]()
