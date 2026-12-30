"""Cars built from two cut shells: the lower body and the glasshouse."""
import math

from parts import brake, mirror, seat, steering, wheel
from surf import (Mesh, add, bend, circle, clamp, facing, lathe, outline, pad, shell, smooth, spline, tube)

GAP = .0021


def turned(points, angle, nose, radius=.02):
    """Outline seen from `angle` degrees off the nose towards the left side."""
    c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    f = outline(points, (0, 1), radius)
    return lambda v: f(((nose - v[0]) * s + v[1] * c, v[2]))


def seam(meshes, dist, where=None, mats=('paint',), gap=GAP, name=None):
    """Cut a panel gap; the panel inside becomes its own material name until lips are folded."""
    for m in meshes:
        m.cut(dist, gap, 'gap', where, mats)
        m.cut(dist, -gap, name or mats[0], where, ('gap',))
        m.t = [t for t in m.t if t[3] != 'gap']


def pick(m, mat, d=0., to=None):
    """Copy one material out of a mesh, moved along its normals."""
    o = Mesh()
    ids = {}
    for a, b, c, k in m.t:
        if k == mat:
            tri = []
            for i in (a, b, c):
                if i not in ids:
                    ids[i] = len(o.v)
                    o.v.append(add(m.v[i], m.n[i], d))
                    o.n.append(m.n[i])
                tri.append(ids[i])
            o.t.append(tuple(tri) + (to or mat,))
    return o


def hatchback():
    fx, rx, wr = 1.32, -1.32, .322
    low = dict(
        front=spline([(0, 2.05), (.18, 2.13), (.42, 2.155), (.62, 2.13), (.82, 2.06), (1, 1.96)]),
        rear=spline([(0, -1.96), (.2, -2.06), (.42, -2.08), (.7, -2.03), (.86, -2.00), (1, -1.97)]),
        width=spline([(0, .835), (.10, .868), (.30, .872), (.50, .882), (.66, .899), (.70, .900), (.76, .886), (1, .842)]),
        top=spline([(2.2, .735), (1.96, .795), (1.6, .885), (1.2, .945), (.9, .965), (0, .955), (-1.0, .985), (-1.6, 1.005), (-2.1, 1.005)]),
        base=spline([(2.15, .185), (1.7, .16), (.9, .165), (-.9, .175), (-1.7, .2), (-2.1, .27)]),
        plan=spline([(2.2, .955), (1.6, .985), (.9, 1), (-.9, 1), (-1.6, .985), (-2.1, .95)]))
    body = shell(**low, corner=(.62, .46), power=(2.35, 2.7), fillet=.055, crown=.035,
                 flare=((fx, wr, .345, .016), (rx, wr, .345, .020)), rows=64, cols=(44, 130, 36), cap=30)
    cabin = shell(front=lambda t: 1.27 - 1.00 * t ** 1.12, rear=lambda t: -1.985 + .30 * t ** 1.5,
                  width=lambda t: .822 - .20 * t ** 1.15,
                  top=spline([(.6, 1.375), (.3, 1.43), (-.2, 1.462), (-.9, 1.452), (-1.5, 1.41), (-1.75, 1.385)]),
                  base=lambda x: .905, corner=(.62, .40), power=(2.5, 2.8), fillet=.085, crown=.045,
                  rows=60, cols=(44, 120, 36), cap=26)
    both = (body, cabin)
    side, front, back, up = facing(1, 1, .30), facing(0, 1, .30), facing(0, -1, .25), facing(2, 1, .45)

    # Wheel arches
    for x in (fx, rx):
        body.cut(circle(x, wr, .352), inside='drop')
        arch = lathe([(.352, .56), (.366, .60), (.366, .84)], 'liner', 72)
        arch.t = [(a, c, b, m) for a, b, c, m in arch.t if min(arch.v[a][2], arch.v[b][2], arch.v[c][2]) > -.16]
        arch.n = [tuple(-q for q in n) for n in arch.n]
        body.join(arch, at=(x, 0, wr))
        disc = lathe([(.366, .56), (.0, .56)], 'liner', 48)
        body.join(disc, at=(x, 0, wr))

    # Glass: a black printed band, then the pane, all from one curve
    dlo = outline([(.72, .965, .02), (.47, 1.125, .3), (.02, 1.350, .12), (-.5, 1.388, .5), (-1.12, 1.362, .10), (-1.52, 1.20, .06),
                   (-1.62, 1.045, .05), (-.4, .985, .8)], (0, 2), .05)
    cabin.cut(dlo, .012, 'trim', side)
    cabin.cut(dlo, 0., 'glass', side, ('trim',))
    pillar = outline([(-.265, .9), (-.225, .9), (-.265, 1.45), (-.325, 1.45)], (0, 2), .002)
    cabin.cut(pillar, 0, 'gloss', side, ('glass',))
    pillar2 = outline([(-1.155, .9), (-1.125, .9), (-1.155, 1.45), (-1.195, 1.45)], (0, 2), .002)
    cabin.cut(pillar2, 0, 'gloss', side, ('glass',))
    screen = outline([(-.67, .93, .05), (.67, .93, .05), (.525, 1.385, .06), (0, 1.41, .6), (-.525, 1.385, .06)], (1, 2))
    wide = facing(0, 1, .12)
    cabin.cut(screen, 0, 'gloss', wide)
    cabin.cut(screen, -.030, 'glass', wide, ('gloss',))
    rear = outline([(-.66, 1.045, .07), (.66, 1.045, .07), (.52, 1.345, .07), (0, 1.36, .6), (-.52, 1.345, .07)], (1, 2))
    cabin.cut(rear, 0, 'gloss', back)
    cabin.cut(rear, -.026, 'glass', back, ('gloss',))

    # Lamps
    lampf = turned([(.42, .628, .02), (.80, .640, .05), (1.10, .752, .015), (.90, .775, .3), (.48, .712, .03)], 38, 2.15)
    ahead, behind = (lambda n, p: p[0] > 1), (lambda n, p: p[0] < -1)
    body.cut(lampf, .0025, 'trim', ahead)
    body.cut(lampf, 0, 'lens', ahead, ('trim',))
    lampr = turned([(-.99, .885, .01), (-.93, .930, .03), (-.50, .915, .03), (-.42, .880, .02), (-.50, .815, .03), (-.80, .800, .05)], 145, -2.08)
    body.cut(lampr, .0025, 'trim', behind)
    body.cut(lampr, 0, 'redlens', behind, ('trim',))

    # Nose and tail trims
    grille = outline([(-.50, .235, .03), (.50, .235, .03), (.60, .43, .04), (.46, .50, .03), (-.46, .50, .03), (-.60, .43, .04)], (1, 2))
    slot = outline([(-.40, .655, .01), (.40, .655, .01), (.42, .690, .01), (-.42, .690, .01)], (1, 2))
    for f in (grille, slot):
        body.cut(f, .008, 'gloss', front)
        body.cut(f, 0, 'hole', front, ('gloss',))
    mesh = pick(body, 'hole', -.030, 'black').refine(2)
    back_of = pick(body, 'hole', -.06, 'liner')
    body.t = [t for t in body.t if t[3] != 'hole']

    def lattice(v):
        # Rounded slots in staggered rows
        r = round(v[2] / .024)
        y = (v[1] + (r % 2) * .03) % .06 - .03
        return math.hypot(max(abs(y) - .017, 0), v[2] - r * .024) - .0082
    mesh.cut(lattice, 0, 'drop', mats=('black',))
    mesh.lip(('black',), .012, .002)
    body.join(mesh).join(back_of)
    duct = turned([(.64, .27, .02), (.84, .29, .02), (.86, .46, .02), (.74, .42, .02)], 32, 2.15)
    body.cut(duct, 0, 'gloss', ahead)
    diff = outline([(-.62, .1), (.62, .1), (.56, .40, .04), (-.56, .40, .04)], (1, 2))
    body.cut(diff, 0, 'trim', back)
    sill = outline([(1.6, .0), (1.6, .232), (-1.6, .245), (-1.6, .0)], (0, 2), .001)
    body.cut(sill, 0, 'trim', side)

    # Panel gaps
    fdoor = outline([(.93, .29, .10), (.90, .80, .3), (.80, 1.06, .1), (.17, 1.412, .10), (-.31, 1.425, .02), (-.262, .955, .02), (-.262, .29, .05)], (0, 2), .05)
    rdoor = outline([(-.270, .29, .05), (-.270, .955, .02), (-.317, 1.425, .02), (-1.10, 1.405, .10), (-1.47, 1.20, .1),
                     (-1.29, .98, .1), (-1.02, .72, .2), (-.92, .52, .15), (-.90, .29, .08)], (0, 2), .05)
    for f in (fdoor, rdoor):
        seam(both, f, side)
    bonnet = outline([(1.90, -.60, .15), (1.985, -.3, .3), (1.985, .3, .3), (1.90, .60, .15), (1.62, .735, .3), (1.06, .745, .02), (1.21, .55, .3), (1.29, 0, .8), (1.21, -.55, .3), (1.06, -.745, .02), (1.62, -.735, .3)], (0, 1))
    cowl = outline([(1.20, .55, .3), (1.28, 0, .8), (1.20, -.55, .3), (1.05, -.745, .02), (.8, -.745), (.8, .745), (1.05, .745, .02)], (0, 1))
    body.cut(cowl, 0, 'trim', up)
    seam((body,), bonnet, up)
    gate = outline([(-.72, .60, .05), (.72, .60, .05), (.76, .95, .1), (.60, 1.38, .10), (-.60, 1.38, .10), (-.76, .95, .1)], (1, 2))
    seam(both, gate, back, ('paint', 'trim', 'redlens'))
    bumpr = outline([(-1.60, .0), (-1.60, .20), (-1.69, .56, .05), (-1.95, .60, .05), (-2.4, .60), (-2.4, 0)], (0, 2), .02)
    seam((body,), bumpr, None)
    bumpf = outline([(1.60, 0), (1.655, .50, .05), (1.70, .63, .03), (2.0, .65, .05), (2.5, .65), (2.5, 0)], (0, 2), .02)
    seam((body,), bumpf, None)
    flap = outline([(-1.40, .80, .04), (-1.40, .93, .04), (-1.56, .93, .04), (-1.56, .80, .04)], (0, 2))

    lens, red = pick(body, 'lens'), pick(body, 'redlens')
    body.push('redlens', 0)
    for m in both:
        m.lip(('paint',), .014, .0016, keep=lambda p: p[1] > .001 and p[2] > .2)
        m.lip(('trim', 'gloss'), .012, .001, keep=lambda p: p[1] > .001 and p[2] > .2)
        m.push('glass', -.0025)
    # Lamp interiors
    bucket = Mesh()
    bucket.join(pick(lens, "lens", -.055, "reflector"))
    for y, r in ((.60, .031), (.70, .031)):
        x, _, z = min(lens.v, key=lambda p: abs(p[1] - y) + abs(p[2] - .69 - (y - .6) * .25))
        x -= .035
        bucket.join(lathe([(r, -.004), (r * .85, .004), (r * .5, .010), (0, .012)], 'bulb', 40, 'x'), at=(x, y, z))
        bucket.join(lathe([(r + .009, -.03), (r + .007, .004), (r + .002, .004), (r, -.004)], 'chrome', 40, 'x'),
                    at=(x, y, z))
    body.join(bucket)
    body.join(pick(red, 'redlens', -.03, 'redin'))

    car = Mesh()
    car.join(body).join(cabin)
    # Inner shell, seen only through gaps and glass
    inner = shell(front=lambda t: 1.92, rear=lambda t: -1.93, width=lambda t: .795, top=lambda x: low['top'](x) - .055,
                  base=lambda x: .175, corner=(.62, .46), power=(2.35, 2.7), fillet=.03, crown=.03, rows=6, cols=(16, 40, 14), cap=6, mat='liner')
    for x in (fx, rx):
        inner.cut(circle(x, wr, .366), inside='drop', mats=('liner',))
    inner.cut(outline([(1.0, -.70), (1.0, .70), (-1.75, .70), (-1.75, -.70)], (0, 1), .1), inside='drop', where=facing(2, 1, .7), mats=('liner',))
    car.join(inner)
    car.join(pad((3.1, .80, .02), .005, 'liner'), at=(.0, .40, .19))
    # Handles, side repeaters
    for x in (-.14, -.79):
        z = .800
        car.join(tube([(x + .10, .893, z), (x + .085, .915, z + .002), (x, .921, z + .004), (x - .085, .915, z + .004), (x - .10, .893, z + .003)],
                      [.010, .0115, .012, .0115, .010], 'paint', 12))
    car = car.both()

    # Things that aren't mirrored
    roll, stop = wheel(wr, .222, .215), brake(.150)
    for s in (1, -1):
        mi = mirror()
        car.join(mi, at=(.66, s * .925, .985), mirror=s < 0)
        for x in (fx, rx):
            car.join(roll, at=(x, s * .775, wr), mirror=s < 0)
            car.join(stop, at=(x, s * .765, wr), mirror=s < 0)
    for y in (.37, -.37):
        car.join(seat(), at=(-.05, y, .24))
    for y in (.37, 0, -.37):
        car.join(seat(high=.56), at=(-.92, y, .24))
    car.join(steering(), at=(.42, .37, .86))
    car.join(pad((.50, 1.42, .20), .08, 'plastic', puff=.01), at=(.80, 0, .84))
    car.join(pad((.20, .30, .06), .03, 'plastic'), at=(.60, .37, .94))
    car.join(pad((.015, .26, .15), .006, 'gloss'), at=(.555, 0, .95))
    car.join(pad((1.1, .20, .22), .04, 'plastic'), at=(.05, 0, .42))
    for y0, y1, x0 in ((.62, -.02, 1.12), (.03, -.52, 1.13)):
        car.join(tube([(x0 - .03, y0 - (y0 - y1) * k / 8, .955 + .008 * math.sin(math.pi * k / 8) + .035 * (1 - abs(y0 - (y0 - y1) * k / 8) / .7)) for k in range(9)], .006, 'black', 8))
    car.join(pad((.008, .52, .112), .004, 'plate'), at=(2.152, 0, .56))
    car.join(pad((.008, .52, .112), .004, 'plate'), at=(-2.073, 0, .70))
    return car
