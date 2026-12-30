"""Garden and street trees. Usage: python trees.py [id ...]"""
import math
import sys
import numpy as np
from botany import *

ALL = {}


def tree(id, title, tags, seed=1, tex=2048):
    def deco(fn):
        def go():
            real.reset()
            fn(np.random.default_rng(seed))
            real.export('plants', id, title, tags + ['tree'], tex=tex)
        ALL[id] = go
        return fn
    return deco


def broadleaf(r, bark, atlas, height, trunk, crown_base=.28, spread=.42, limbs=15, tint=None, leafrough=.55, card=.62,
              angle=(1.15, .45), lift=.35, wander=.13, sub=7, subsub=5, tile=1.1, clear_top=.96, droop=.5, density=1.,
              shape=lambda t: math.sin(math.pi * (.18 + .78 * t)) ** .7, flare=.9, lean=.02):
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
        a = angle[0] + (angle[1] - angle[0]) * q + r.normal(0, .08)
        out = np.array([math.cos(az), math.sin(az), 0])
        L = height * spread * shape(q) * r.uniform(.85, 1.15)
        l1 = T.limb(p, out * math.sin(a) + d * math.cos(a), L, min(rad * .72, L * .022 + .01), 9, wander, lift, .86, 0, 8)
        n2 = max(3, round(sub * (L / (height * spread)) ** .7))
        for j in range(n2):
            g = .25 + .72 * (j + r.uniform(0, .6)) / n2
            p2, d2, r2 = T.at(l1, min(g, 1))
            s2 = rot(side_of(d2), d2, (0 if j % 2 else math.pi) + r.normal(0, .5))
            L2 = L * r.uniform(.3, .46) * (1.15 - .5 * g)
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
    broadleaf(r, sf.bark('oak-bark', ('2a231b', '5f5345', '8f8474'), 260, 4.5, .3, moss=.12, seed=11), at, 13, .42, .2, .5, 22, sub=11, subsub=8, wander=.17, card=.72, droop=.4)


if __name__ == '__main__':
    for k in sys.argv[1:] or ALL:
        ALL[k]()
