"""Builds a car from a design: a lower body and a glasshouse (or one shell for vans), cut into real panels.

`car_designs.py` holds the measurements of each vehicle. Run `python3 car.py <id> ...` to build.
"""
import math
import sys

from parts import brake, mirror, seat, steering, wheel
from slim import slim
from cabin import console, dashboard, door_trim, pedals
from glyph import letters, number
from surf import (Mesh, add, circle, clamp, facing, lathe, outline, pad, shell, smooth, tube)

GAP, LIMIT = .0021, 97500                        # panel gap from its centre line; triangles in a vehicle
SIDE, FRONT, BACK, UP = facing(1, 1, .30), facing(0, 1, .30), facing(0, -1, .25), facing(2, 1, .45)


def sym(points, axis=0):
    """Close a half outline by mirroring it; `axis` is the place of y in each point."""
    back = [tuple(-x if i == axis else x for i, x in enumerate(p)) for p in reversed(points) if abs(p[axis]) > 1e-6]
    return [tuple(p) for p in points] + back


def turned(points, angle, nose, radius=.02):
    """Outline seen from `angle` degrees off the nose towards the left side."""
    c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    f = outline(points, (0, 1), radius)
    return lambda v: f(((nose - v[0]) * s + v[1] * c, v[2]))


def seam(meshes, dist, where=None, mats=('paint',), gap=GAP):
    """Cut a panel gap along a curve."""
    for m in meshes:
        for k in mats:
            m.cut(dist, gap, 'gap', where, (k,))
            m.cut(dist, -gap, k, where, ('gap',))
            m.t = [t for t in m.t if t[3] != 'gap']


def pick(m, mat, d=0., to=None, flip=False):
    """Copy one material out of a mesh, moved along its normals."""
    o, ids = Mesh(), {}
    for a, b, c, k in m.t:
        if k == mat:
            tri = []
            for i in (a, b, c):
                if i not in ids:
                    ids[i] = len(o.v)
                    o.v.append(add(m.v[i], m.n[i], d))
                    o.n.append(tuple(-x for x in m.n[i]) if flip else m.n[i])
                tri.append(ids[i])
            o.t.append((tuple(tri[::-1]) if flip else tuple(tri)) + (to or mat,))
    return o


class Probe:
    """Where a straight line along one axis meets the outside of a mesh."""

    def __init__(self, meshes, axis, sign=1, cell=.05):
        self.axis, self.sign, self.cell, self.bins = axis, sign, cell, {}
        self.u, self.w = [k for k in range(3) if k != axis]
        self.half = all(m.half for m in meshes)       # half a body answers for both sides
        for m in meshes:
            for t in m.t:
                p = [m.v[i] for i in t[:3]]
                a, b = [q[self.u] for q in p], [q[self.w] for q in p]
                for i in range(int(min(a) // cell), int(max(a) // cell) + 1):
                    for j in range(int(min(b) // cell), int(max(b) // cell) + 1):
                        self.bins.setdefault((i, j), []).append(p)

    def __call__(self, a, b, default=None):
        best = None
        if self.half:
            a, b = abs(a) if self.u == 1 else a, abs(b) if self.w == 1 else b
        for p in self.bins.get((int(a // self.cell), int(b // self.cell)), ()):
            (x0, y0), (x1, y1), (x2, y2) = ((q[self.u], q[self.w]) for q in p)
            d = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
            if abs(d) < 1e-12:
                continue
            s = ((a - x0) * (y2 - y0) - (x2 - x0) * (b - y0)) / d
            t = ((x1 - x0) * (b - y0) - (a - x0) * (y1 - y0)) / d
            if s > -.01 and t > -.01 and s + t < 1.01:
                v = p[0][self.axis] * (1 - s - t) + p[1][self.axis] * s + p[2][self.axis] * t
                best = v if best is None or v * self.sign > best * self.sign else best
        return default if best is None else best


def blades(front, f, z0, z1, step, depth=.022, r=.0035, wide=1.1, mat='black', lean=.5):
    """Grille bars that follow the bodywork, inside outline f. Left half only."""
    m, z = Mesh(), z0
    while z < z1:
        run = []
        for i in range(int(wide / .02) + 1):
            y = i * .02
            x = front(y, z)
            if x is not None and f((x, y, z)) < -.001:
                run.append((x - depth, y, z))
            elif len(run) > 1:
                m.join(tube(run, r, mat, 6))
                run = []
            else:
                run = []
        if len(run) > 1:
            m.join(tube(run, r, mat, 6))
        z += step
    return m


def frame(mesh, mat, f, keep, depth=.05):
    mesh.lip((mat,), depth, .002, steps=1, keep=lambda p: abs(f(p)) < .0025 and keep(p))


def well(x, z, r):
    """Wheel opening: round above the axle, straight down below it."""
    ring = circle(x, z, r)
    return lambda v: ring(v) if v[2] >= z else abs(v[0] - x) - r


def sculpt(s):
    """Body creases: a shoulder line that climbs to the rear, a hollow lower door and a kick above the sill."""
    rise, deep = s['crease']
    axles, half, b, reach = s['axles'], s['half'], s['belt'], s['tyre'][0] + s['arch']

    def shape(x, y, z):
        if y < half * .72:
            return x, y, z
        line = b * (.835 + rise * (1 - (x + 1.6) / 3.2))
        edge = min(abs(x - a) for a in axles) - reach
        door = smooth(.0, .30, edge) if axles[-1] < x < axles[0] else 0
        ends = smooth(axles[0] + .75, axles[0] + .1, x) * smooth(axles[-1] - .75, axles[-1] - .1, x)
        crest = deep * .55 * math.exp(-abs(z - line) / (.030 if z < line else .055)) * ends
        hollow = deep * math.exp(-((z - b * .56) / (b * .15)) ** 2) * door
        kick = deep * .45 * math.exp(-abs(z - b * .36) / .030) * door
        return x, y + crest - hollow + kick, z
    return shape


def pressed(panels, half):
    """Shallow hollows stamped into flat van sides: (x0, x1, z0, z1, depth), with soft edges."""
    def shape(x, y, z):
        if y > half * .72:
            for x0, x1, z0, z1, d in panels:
                k = min(x - x0, x1 - x, (z - z0) * 1.6, (z1 - z) * 1.6)
                y -= d * smooth(0, .09, k)
        return x, y, z
    return shape


def bonnet_lines(s):
    """Two soft ridges along the bonnet, closing in towards the nose."""
    a, b = s['axles'][0] - .10, s['axles'][0] + .72

    def ridge(x, y):
        k = smooth(a, a + .25, x) * smooth(b, b - .25, x)
        return .0075 * k * math.exp(-((abs(y) - (.52 - .16 * (x - a))) / .045) ** 2) if k else 0
    return ridge


def details(s, m, ends, side, top):
    """Small things every modern car carries: aerial fin, fuel flap, reflectors, parking sensors and rear wiper."""
    from moto import loft
    half, belt = s['half'], s['belt']
    x = next((x / 50 for x in range(-90, -20) if top(x / 50, 0, 0) > s['roof'] - .055), None)
    if x is not None and not s['chop']:
        z = top(x + .06, 0)
        m.join(loft([(x - .035, z + .020, .006, .034, 2.6), (x + .02, z + .016, .020, .032, 2.4), (x + .09, z + .004, .024, .018, 2.4), (x + .13, z - .004, .008, .008, 2.2)], 'gloss', 24, 16))
    rx, z0, r = s['axles'][-1] + .02, belt * .885, .078
    loop = []
    for i in range(41):
        q = 2 * math.pi * i / 40
        a, b = math.cos(q), math.sin(q)
        a, b = math.copysign(abs(a) ** .55, a) * r, math.copysign(abs(b) ** .55, b) * r * .92
        y = side(rx + a, z0 + b)
        if y is None:
            break
        loop.append((rx + a, -y, z0 + b))
    if len(loop) == 41:
        m.join(tube(loop, .0016, 'gap', 6))
    tail = ends[1]
    for y in (-.60, -.24, .24, .60):
        x = tail(abs(y), belt * .55)
        if x is not None:
            m.join(lathe([(.011, .0), (.0105, -.002), (0, -.0025)][::-1], 'paint', 16, 'x'), at=(x, y, belt * .55)), m.join(lathe([(.0135, .001), (.0115, -.0005)][::-1], 'gap', 16, 'x'), at=(x, y, belt * .55))
    for k in (-1, 1):
        rows = []
        for i in range(9):
            y = half * (.62 + .022 * i)
            x = tail(y, belt * .40)
            if x is not None:
                rows.append([(x - .004, k * y, belt * .40 + d) for d in (-.016, .016)])
        if len(rows) > 2:
            m.grid(rows, 'redlens', flip=k > 0)
    if s['rear_glass'] and not s['chop']:         # high brake lamp
        z1 = max(p[1] for p in s['rear_glass']) - .012
        x = tail(0, z1)
        if x is not None:
            m.join(pad((.016, .24, .014), .004, 'redlens', n=3), at=(x - .002, 0, z1))
    if s['rear_glass'] and s['rear_wiper']:
        z1 = min(p[1] for p in s['rear_glass'])
        path = [(tail(.02 + .30 * i / 8, z1 + .035 + .02 * math.sin(i / 8 * 2), 0) - .012, .02 + .30 * i / 8, z1 + .035 + .02 * math.sin(i / 8 * 2)) for i in range(9)]
        m.join(tube(path, [.011] + [.006] * 8, 'black', 8)), m.join(lathe([(0, -.022), (.018, -.020), (.020, .0)], 'black', 20, 'x'), at=(path[0][0] + .004, .02, path[0][2]))


def build(s):
    """Design to (mesh, pivots, wheel copies)."""
    from car_designs import BASE
    s = {**BASE, **s}
    fx, rx, wr = s['axles'][0], s['axles'][-1], s['tyre'][0]
    skirt = s['floor'] if s['skirt'] is None else s['skirt']
    axles, belt, half = s['axles'], s['belt'], s['half']
    arch = wr + s['arch']
    low = {'corner': (.62, .46), 'power': (2.35, 2.7), 'fillet': .055, 'crown': .035, 'rows': 30,
           'cols': (26, 66, 22), 'cap': 9, **s['low']}
    if s['crease']:
        low.update(shape=sculpt(s), ridge=bonnet_lines(s), rows=38)
    if s['press']:
        low.update(shape=pressed(s['press'], s['half']))
    body = shell(**low, flare=[(x, wr, arch - .007, s['flare']) for x in axles])
    shells, cabin = (body,), None
    ahead, behind = (lambda n, p: p[0] > fx - .3 and n[2] < .9), (lambda n, p: p[0] < rx + .3 and n[2] < .9)
    nose, tail = max(p[0] for p in body.v), min(p[0] for p in body.v)
    if s['cab']:
        hi = {'corner': (.62, .40), 'power': (2.5, 2.8), 'fillet': .06, 'crown': .045, 'rows': 16,
              'cols': (18, 34, 18), 'cap': 8, **s['cab']}
        cabin = shell(**hi)
        shells = (body, cabin)
        n = sum(hi['cols']) + 1
        wide, foot = low['width'](1), []
        for i in range(n):                       # the glasshouse outline where it meets the lower body
            col = [cabin.v[i + n * k] for k in range(hi['rows'])]
            foot.append(next((p for p in col if p[2] > low['top'](p[0]) - low['crown'] * (p[1] / wide) ** 2 - .035), col[0])[:2])
        cabin.cut(lambda v: v[2] - low['top'](v[0]) + low['crown'] * (v[1] / wide) ** 2 + .070, inside='drop')
        x0, x1 = min(p[0] for p in foot), max(p[0] for p in foot)
        near = [(clamp(x, x0 + .04, x1 - .04), y * .955) for x, y in foot]
        body.cut(outline(near[::3] + [(x, -y) for x, y in near[-2:0:-3]], (0, 1), .001), 0, 'drop', UP)
    upper, deck = cabin or body, hi if cabin else low
    glazed = facing(1, 1, .15)

    # Wheel arches and their liners
    for x in axles:
        ring = well(x, wr, arch)
        body.near(ring, .03)
        body.cut(ring, inside='drop')
        body.lip(('paint',), .045, .003, steps=1, keep=lambda p: abs(ring(p)) < .003)
        a, b, top = arch + .012, half - .10, s['tyre'][2]
        tub = lathe([(a, half - top - .14), (a, b)], 'liner', 48)
        tub.t = [(p, r, q, m) for p, q, r, m in tub.t]
        tub.n = [tuple(-q for q in n) for n in tub.n]
        tub.join(lathe([(a, half - top - .14), (.0, half - top - .14)], 'liner', 48))
        tub.t = [t for t in tub.t if all(tub.v[i][2] > skirt - wr - .02 for i in t[:3])]
        body.join(tub, at=(x, 0, wr))

    # Glass: a black printed band, then the pane
    for pts in s['side_glass']:
        f = outline(pts, (0, 2), .05)
        for m in shells[-1:]:
            m.near(f, .04, where=glazed)
            m.cut(f, .012, s['glass_frame'], glazed)
            m.cut(f, 0., s['side_pane'], glazed, (s['glass_frame'],))
    for x0, x1, w in s['pillars']:
        w *= 1.6
        f = outline([(x0 - w, belt - .02), (x0 + w, belt - .02), (x1 + w, s['roof']), (x1 - w, s['roof'])], (0, 2), .002)
        upper.near(f, .03, where=glazed, mats=(s['side_pane'],))
        upper.cut(f, 0, 'gloss', glazed, (s['side_pane'],))
    screens = []
    for pts, where, band in ((s['screen'], facing(0, 1, .12), .030), (s['rear_glass'], facing(0, -1, .10), .026)):
        if pts:
            f = outline(sym(pts), (1, 2))
            screens.append(f)
            upper.near(f, .05, where=where)
            upper.cut(f, 0, 'gloss', where)
            upper.cut(f, -band, 'glass', where, ('gloss',))

    front = Probe((upper,), 0) if s['chop'] else None
    for f in s['chop']:                          # open tops lose their roof: only the windscreen's own surface stays
        f = (lambda v: v[0] - front(v[1], v[2], 9.) + .05) if f == 'behind' else f
        upper.cut(f, 0, 'drop', mats=('paint', 'gloss', 'glass', 'trim'))
    for f in s['bed']:
        body.cut(f, 0, 'drop', UP)

    # Lamps
    lamps = []
    for pts, angle, end, where, mat in [(p, a, nose, ahead, 'lens') for a, p in s['head']] + [(p, a, tail, behind, 'redlens') for a, p in s['tail']]:
        f = turned(pts, angle, end)
        lamps.append((f, mat))
        for m in shells:
            m.near(f, .025, where=where)
            m.cut(f, .0025, 'trim', where)
            m.cut(f, 0, mat, where, ('trim',))

    # Openings in the nose, with real bars behind them
    probe = Probe((body,), 0)
    openings = [(outline(sym(p), (1, 2)), FRONT, p, st) for p, st in s['grilles']] + [(turned(p, a, nose), ahead, None, st) for a, p, st in s['ducts']]
    bars = Mesh()
    for f, w, pts, step in openings:
        body.near(f, .03, where=w)
        body.cut(f, .008, s['grille_frame'], w)
        body.cut(f, 0, 'hole', w, (s['grille_frame'],))
        zs = [p[2] for t in body.t if t[3] == 'hole' for p in (body.v[t[0]],) if f(p) < .001]
        if zs and step:
            bars.join(blades(probe, f, min(zs) + step / 2, max(zs), step, mat=s['bar_mat'], r=s['bar_r']))
    back_of = pick(body, 'hole', -.050, 'liner')
    body.t = [t for t in body.t if t[3] != 'hole']
    for f, *_ in openings:
        frame(body, s['grille_frame'], f, lambda p: p[0] > fx)
    for f, mat, where in s['zones']:
        for m in shells:
            m.near(f, .05, where=where)
            m.cut(f, 0, mat, where)

    # Panel gaps
    doors = [outline(p, (0, 2), .05) for p in s['doors']]
    skin = ('paint', 'trim', 'gloss', s['side_pane'], s['glass_frame'], *s['paints'])
    skin = tuple(dict.fromkeys(skin))
    for f in doors:
        seam(shells, f, SIDE, skin)
    for f, where, mats in s['seams']:
        seam(shells, f, where, mats + s['paints'])

    inside = Mesh()
    for f in doors:
        card = pick(body, 'paint', -.055, 'plastic', True)
        for k in s['paints']:
            card.join(pick(body, k, -.055, 'plastic', True))
        card.cut(f, -.03, 'keep', mats=('plastic',))
        card.t = [(a, b, c, 'plastic') for a, b, c, k in card.t if k == 'keep' and card.v[a][1] > .2]
        inside.join(card)
    for k in ('paint', 'gloss', 'trim', *s['paints']):
        sheet = pick(upper, k, -.020, 'lining', True)
        sheet.cut(lambda v: v[2] - belt - .025, 0, 'drop', mats=('lining',))
        sheet.cut(lambda v: deck['top'](v[0]) - deck['crown'] * (v[1] / deck['width'](1)) ** 2 - v[2] - .010, 0, 'drop', mats=('lining',))
        inside.join(sheet)

    lens, red = pick(body, 'lens'), pick(upper if cabin is None else body, 'redlens')
    if cabin:
        red.join(pick(cabin, 'redlens'))
    for m in shells:
        m.lip(('paint', *s['paints']), .018, .0012, steps=1, to='gap', keep=lambda p: p[1] > .001 and p[2] > skirt and min(well(x, wr, arch)(p) for x in axles) > .004)
        m.lip(('trim', 'gloss'), .019, .001, steps=1, keep=lambda p: p[1] > .001 and p[2] > skirt and all(abs(f(p)) > .012 for f, *_ in openings))
        m.push('glass', -.0025)
        if s['side_pane'] == 'darkglass':
            m.push('darkglass', -.0025)
    # Lamp interiors: reflector bowl, projectors and light guides
    bucket = pick(lens, 'lens', -.055, 'reflector')
    skin_x = Probe((lens,), 0)
    for y, z, r in s['projectors']:
        x = skin_x(y, z)
        if x is None:
            print('projector misses the lamp', y, z)
            continue
        x -= .035
        bucket.join(lathe([(r, -.004), (r * .85, .004), (r * .5, .010), (0, .012)], 'bulb', 24, 'x'), at=(x, y, z))
        bucket.join(lathe([(r + .009, -.03), (r + .007, .004), (r + .002, .004), (r, -.004)], 'chrome', 24, 'x'), at=(x, y, z))
    for f, mat in lamps:
        src, k, d = (lens, 'drl', .018) if mat == 'lens' else (red, 'redin', -.0008)
        glow = pick(src, mat, -d, k)
        glow.cut(f, -.015, 'drop', mats=(k,))
        glow.cut(lambda v: min(-f(v), .05), .007, 'drop', mats=(k,))
        # keep only the ring that belongs to this lamp
        glow.t = [t for t in glow.t if abs(f(glow.v[t[0]])) < .03]
        bucket.join(glow)
    bucket.join(pick(red, 'redlens', -.03, 'redback'))
    car = Mesh().join(body)
    if cabin:
        car.join(cabin)
    if s['chop']:
        inside.t = [t for t in inside.t if t[3] != 'lining']
    car.join(inside).join(bucket).join(bars).join(back_of)

    # Inner shell and a closed floor, seen through gaps and glass
    inner = shell(front=lambda t: min(nose, low['front'](t)) - .23, rear=lambda t: max(tail, low['rear'](t)) + .15, width=lambda t: half - .105,
                  top=lambda x: min(low['top'](x), belt + .05) - .055, base=lambda x: s['floor'], corner=low['corner'], power=low['power'], fillet=.03,
                  crown=.03, rows=5, cols=(8, 24, 8), cap=3, mat='liner')
    x0, x1, y1 = s['well']
    for x in axles:
        inner.cut(circle(x, wr, arch + .014), inside='drop', mats=('liner',))
    inner.cut(outline([(x0, -y1), (x0, y1), (x1, y1), (x1, -y1)], (0, 1), .1), inside='drop', where=facing(2, 1, .7), mats=('liner',))
    car.join(inner)
    n, under = 40, []
    e0, e1 = tail + .17, nose - .25
    for i in range(n + 1):
        x = e0 + (e1 - e0) * i / n
        round_ = min(1., ((x - e0) / .42 + .02), ((e1 - x) / .58 + .02))
        w = half - .040 if all(abs(x - a) > arch + .01 for a in axles) else half - s['tyre'][2] - .13
        w = min(w, (half - .045) * (1 - (1 - round_) ** 2.5) ** .4)
        under.append([(x, w * j / 4, s['floor'] + .004) for j in range(5)])
    car.grid(under, 'liner')
    xs = [e0 + .3 + (e1 - e0 - .6) * i / 60 for i in range(61)]      # inner face of the sills
    run = []
    for x in xs + [None]:
        if x is not None and all(abs(x - a) > arch + .02 for a in axles):
            run.append([(x, half - .052, s['floor'] + .02), (x, half - .052, s['floor'] + .20)])
        elif run:
            if len(run) > 1:
                g = Mesh()
                g.grid(run, 'carpet')
                if g.n[0][1] > 0:
                    g = Mesh()
                    g.grid(run, 'carpet', flip=True)
                car.join(g)
            run = []
    car.grid([[add(p, (0, 0, .03)) for p in r] for r in under], 'carpet', flip=True)
    side = Probe(shells, 1)
    for x, z in s['handles']:
        path = []
        for dx, out in ((.10, -.004), (.085, .018), (0, .025), (-.085, .018), (-.10, -.004)):
            path.append((x + dx, side(x + dx, z, half - .02) + out, z + (.10 - dx) * .01))
        car.join(tube(path, [.010, .0115, .012, .0115, .010], s['handle_mat'], 10))
    if s['half_extra']:
        s['half_extra'](car, Probe(shells, 0), side, Probe(shells, 2), Probe(shells, 0, -1))
    names = s['door_names']
    outer = Mesh().join(car)
    outer.t = [t for t in car.t if t[3] not in ('liner', 'carpet')]
    for name, f in zip(names, doors):
        outer.part(f'{name}_l', lambda p, f=f: p[1] > .3 and f(p) < 0)
    car.t = [t for t in car.t if t[3] in ('liner', 'carpet')] + outer.t

    # Things that aren't mirrored
    rest, stop = Mesh(), brake(min(.150, s['tyre'][1] - .055))
    track = half - s['tyre'][2] / 2 - .017
    for k in (1, -1):
        if s['mirror']:
            x, z = s['mirror']
            rest.join(Mesh().join(mirror(s['mirror_mat'])).part(f'{names[0]}_l'), at=(x, k * (side(x - .02, z + .01, half - .1) + .095), z), mirror=k < 0)
        for x in axles:
            rest.join(stop, at=(x, k * (track - .010), wr), mirror=k < 0)
    roof = None if s['chop'] else Probe(shells, 2)
    for i, (x, y, high) in enumerate(s['seats']):
        for _ in range(8 if roof else 0):        # keep head restraints and seat backs clear of the roof and rear window
            up, poke = s['floor'] + s['seat_up'] + .24, 0
            for u, wide in ((high + .23, .14), (high + .02, .20)):
                for back in (-.02, -.075):
                    for dy in (-wide, 0, wide):
                        over = roof(x - .215 - .276 * u + back, y + dy)
                        poke = max(poke, up + .961 * u + .035 - over) if over is not None else poke
            if poke <= 0:
                break
            if high > .44:
                high = max(high - poke - .005, .44)
            else:
                x += .03
        rest.join(seat(s['seat_mat'], high, 3400 if i < 3 or len(s['seats']) < 7 else 1500), at=(x, y, s['floor'] + s['seat_up']))
    if s['dash']:
        x, z = s['dash']
        w = s['drive_y']
        rest.join(steering(), at=(x - .38, w, z + .02))
        rest.join(dashboard(half, w, s['modern'], s['modern'] or half > 1.1), at=(x, 0, z))
        rest.join(pedals(w), at=(x + .02, 0, s['floor'] + .03))
        if s['console']:
            rest.join(console(), at=(x - .20, 0, s['floor'] + .345))
        for name, pts in zip(names, s['doors']):
            x0, x1 = min(p[0] for p in pts), max(p[0] for p in pts)
            long = clamp((x1 - x0) * .56, .30, .62)
            xm, zm = (x0 + x1) / 2 - (.02 if x0 > axles[-1] + .6 else -.10), belt - .17
            y = side(xm, zm)
            if y is not None and name != 'door_slide':
                for k in (1, -1):
                    rest.join(door_trim(long).part(f'{name}_l'), at=(xm, k * (y - .062), zm), mirror=k < 0)
    if s['wipers']:
        sx = Probe(shells, 0)
        for y0, y1, z0, dz in s['wipers']:
            path = [(sx(abs(y0 + (y1 - y0) * k / 8), z0 + dz * k / 8, 0) + .010, y0 + (y1 - y0) * k / 8, z0 + dz * k / 8) for k in range(9)]
            rest.join(tube(path, .006, 'black', 8))
    ends = Probe(shells, 0), Probe(shells, 0, -1)
    for z, p, k in ((s['plates'][0], probe, 1), (s['plates'][1], ends[1], -1)):
        if z:
            x = max((p(y, z + dz, 0) for y in (0, .12, .25) for dz in (-.05, .05)), key=lambda q: q * k)
            rest.join(pad((.008, .52, .112), .004, 'plate'), at=(x + k * .017, 0, z))
            rest.join(letters(' '.join(number(s['title'])), (x + k * .0222, 0, z), .076, k))
            rest.join(pad((.060, .54, .13), .012, 'black'), at=(x - k * .017, 0, z))
    if s['crease']:
        details(s, rest, ends, side, Probe(shells, 2))
    if s['extra']:
        [f(rest, ends, side, Probe(shells, 2)) for f in s['extra']]
    more = s['more'](rest) if s['more'] else []   # extra moving parts: (name, part, place, half turn)
    rim_ = s['rim']
    w = Mesh().join(wheel(*s['tyre'], *rim_))
    slim(w, 6600 if len(axles) == 2 else 5000)
    count = {}
    for t in rest.t:
        count[t[3].partition('@')[2]] = count.get(t[3].partition('@')[2], 0) + 1
    used = len(rest.t) + 2 * len(axles) * len(w.t) + sum(count[p] for _, p, _, _ in more) - sum(count[p] for p in {q[1] for q in more})
    want = 2 * 15000                             # keep enough triangles for the bodywork; thin the fittings instead
    if s['limit'] - used < want:
        fixed, loose = Mesh(), Mesh()
        for o, some in ((fixed, [t for t in rest.t if '@' not in t[3]]), (loose, [t for t in rest.t if '@' in t[3]])):
            o.v, o.n, o.uv, o.t = list(rest.v), list(rest.n), dict(rest.uv), some
        over = want - (s['limit'] - used)
        rest = slim(fixed, max(len(fixed.t) - over, 8000)).join(loose)
        used -= over
    slim(car, max(int((s['limit'] - used) / 2), 9000))
    car = car.both().join(rest).join(w.part('wheel'))
    pivots = {'wheel': (0, 0, 0)}
    for name, (x, z) in zip(names, s['hinges']):
        for e, k in (('l', 1), ('r', -1)):
            pivots[f'{name}_{e}'] = (x, k * (half - .035), z)
    ends = ['front', 'rear', 'rear2'] if len(axles) < 4 else ['front', 'front2', 'rear', 'rear2']
    wheels = [(f'wheel_{n}_{e}', 'wheel', (x, k * track, wr), k < 0)
              for n, x in zip(ends, axles) for e, k in (('l', 1), ('r', -1))] + more
    pivots.update({p: (0, 0, 0) for _, p, _, _ in more})
    return car, pivots, wheels


if __name__ == '__main__':
    import truck_designs, van_designs, bus_designs   # noqa: F401,E401  (they add their vehicles)
    from car_designs import BASE, CARS
    from finish import write
    for id in sys.argv[1:] or CARS:
        design = {**BASE, **CARS[id]}
        write(*(lambda b, p, w: (b, id, design['title'], ['vehicle', *design['tags']], p, w))(*build(design)), colours=design.get('colours'))
