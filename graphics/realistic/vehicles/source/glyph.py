"""Characters drawn as flat strokes: number plates and route displays. Every number is made up."""
import random

from surf import Mesh

# Strokes on a square from (0, 0) at the lower left to (1, 1)
FONT = {
    '0': [((0, 0), (1, 0), (1, 1), (0, 1), (0, 0))], '1': [((.25, .8), (.55, 1), (.55, 0))],
    '2': [((0, 1), (1, 1), (1, .5), (0, .5), (0, 0), (1, 0))], '3': [((0, 1), (1, 1), (1, 0), (0, 0)), ((.2, .5), (1, .5))],
    '4': [((.75, 0), (.75, 1), (0, .3), (1, .3))], '5': [((1, 1), (0, 1), (0, .55), (1, .55), (1, 0), (0, 0))],
    '6': [((1, 1), (0, 1), (0, 0), (1, 0), (1, .52), (0, .52))], '7': [((0, 1), (1, 1), (.35, 0))],
    '8': [((0, 0), (1, 0), (1, 1), (0, 1), (0, 0)), ((0, .5), (1, .5))], '9': [((1, .45), (0, .45), (0, 1), (1, 1), (1, 0), (0, 0))],
    'C': [((1, 1), (0, 1), (0, 0), (1, 0))], 'F': [((1, 1), (0, 1), (0, 0)), ((0, .52), (.8, .52))], 'H': [((0, 0), (0, 1)), ((1, 0), (1, 1)), ((0, .5), (1, .5))],
    'J': [((1, 1), (1, 0), (0, 0), (0, .3))], 'K': [((0, 0), (0, 1)), ((1, 1), (.08, .45)), ((.35, .62), (1, 0))], 'L': [((0, 1), (0, 0), (1, 0))],
    'M': [((0, 0), (0, 1), (.5, .4), (1, 1), (1, 0))], 'N': [((0, 0), (0, 1), (1, 0), (1, 1))], 'P': [((0, 0), (0, 1), (1, 1), (1, .48), (0, .48))],
    'R': [((0, 0), (0, 1), (1, 1), (1, .5), (0, .5)), ((.45, .5), (1, 0))], 'T': [((0, 1), (1, 1)), ((.5, 1), (.5, 0))], 'V': [((0, 1), (.5, 0), (1, 1))],
    'X': [((0, 0), (1, 1)), ((0, 1), (1, 0))], 'Y': [((0, 1), (.5, .5), (1, 1)), ((.5, .5), (.5, 0))]}


def number(seed):
    """A made-up registration, the same every time for one vehicle."""
    r = random.Random(seed)
    pick = lambda k: ''.join(r.choice('CFHJKLMNPRTVXY') for _ in range(k))
    return pick(2) + f'{r.randrange(10, 99)}', pick(3)


def letters(text, at, h, face=1, mat='black', wide=.52, gap=.30, bold=.15, skin=None):
    """Text centred at `at`, facing +x (face 1) or -x. `skin(y, z)` gives x on a curved surface."""
    m, w, t = Mesh(), h * wide, h * bold / 2
    span = sum(w * (.5 if c == ' ' else 1) for c in text) + h * gap * (len(text) - 1)
    left = -span / 2
    for c in text:
        for line in FONT.get(c, ()):
            pts = [(left + t + p * (w - 2 * t), t + q * (h - 2 * t) - h / 2) for p, q in line]
            for i, (a, b) in enumerate(zip(pts, pts[1:])):
                d = (b[0] - a[0], b[1] - a[1])
                k = (d[0] ** 2 + d[1] ** 2) ** .5
                d = (d[0] / k * t, d[1] / k * t)
                quad = [(a[0] - d[0] + d[1], a[1] - d[1] - d[0]), (b[0] + d[0] + d[1], b[1] + d[1] - d[0]),
                        (b[0] + d[0] - d[1], b[1] + d[1] + d[0]), (a[0] - d[0] - d[1], a[1] - d[1] + d[0])]
                v = []
                for y, z in quad:
                    y, z = at[1] + face * y, at[2] + z
                    v.append(((skin(y, z) if skin else at[0]) + face * i * .00012, y, z))   # strokes that cross never share a plane
                m.grid([[v[0], v[1]], [v[3], v[2]]], mat, flip=False)
        left += w * (.5 if c == ' ' else 1) + h * gap
    m.shade()
    want = [i for i, n in enumerate(m.n) if n[0] * face < 0]
    if want:
        m.t = [(a, c, b, k) for a, b, c, k in m.t]
        m.n = [tuple(-q for q in n) for n in m.n]
    return m
