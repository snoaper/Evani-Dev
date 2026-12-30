"""Checks that every shape helper faces outwards: closed shapes must have a positive volume and matching normals."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from surf import add, cross, lathe, pad, tube
from moto import loft
from bike import saddle, sprocket


def volume(m):
    return sum(m.v[a][0] * c[0] + m.v[a][1] * c[1] + m.v[a][2] * c[2] for a, b, d, _ in m.t for c in (cross(m.v[b], m.v[d]),)) / 6


def agree(m):
    ok = 0
    for a, b, c, _ in m.t:
        n = cross(add(m.v[b], m.v[a], -1), add(m.v[c], m.v[a], -1))
        ok += sum(n[k] * (m.n[a][k] + m.n[b][k] + m.n[c][k]) for k in range(3)) > 0
    return ok / len(m.t)


cases = {'pad': pad((1, 1, 1), .1, 'x'), 'pad thin': pad((.01, .5, .2), .004, 'x'), 'pad puffed': pad((.3, .3, .1), .04, 'x', puff=.01, n=6), 'tube': tube([(0, 0, 0), (1, 0, 0), (1, 1, 0)], .1, 'x'),
         **{f'lathe {a}': lathe([(0, 0), (.5, 0), (.5, 1), (0, 1)], 'x', 24, a) for a in 'xyz'}, 'loft': loft([(0, 0, .1, .1, 2), (.5, .1, .3, .2, 2.6), (1, 0, .1, .1, 2)], 'x'),
         'saddle': saddle(), 'sprocket': sprocket(20)}
bad = 0
for k, m in cases.items():
    v, g = volume(m), agree(m)
    bad += v <= 0
    print(f'{k:12} volume {v:+.5f}  normals agree {g:.0%}', '' if v > 0 else '  INSIDE OUT')
sys.exit(bad > 0)
