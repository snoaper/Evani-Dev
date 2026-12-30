"""Lorries and buses. A lorry is a cab from the car builder with a chassis and a body behind it."""
import math
from functools import lru_cache

from car import BACK, FRONT, SIDE, UP, sym
from car_designs import CARS, bar, paint
from parts import rim, tyre
from glyph import letters, number
from slim import slim
from surf import Mesh, add, bend, circle, facing, lathe, outline, pad, spline, tube


def slab(m, x0, x1, y0, y1, z0, z1, mat, r=.01, n=3):
    m.join(pad((abs(x1 - x0), abs(y1 - y0), abs(z1 - z0)), r, mat, n=n), at=((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2))


def rod(m, p, q, r, mat='steel', seg=8):
    m.join(tube([p, q], r, mat, seg))


def rivets(m, points, axis='y', sign=1, r=.007, mat='alloy'):
    for p in points:
        m.join(lathe([(r, 0), (r * .7, r * .5 * sign), (0, r * .7 * sign)] if sign > 0 else [(0, -r * .7), (r * .7, -r * .5), (r, 0)], mat, 6, axis), at=p)


@lru_cache(None)
def twin(radius=.50, rimr=.29, width=.27, mat='steelrim'):
    """Pair of rear tyres on a deep-dished wheel; the outer side is +y."""
    m = Mesh()
    a = Mesh().join(tyre(radius, rimr, width, 56)).join(rim(rimr, width * .86, 10, 'other', .15, mat, .13))
    m.join(a, at=(0, width / 2 + .02, 0)).join(tyre(radius, rimr, width, 44), at=(0, -width / 2 - .02, 0))
    m.join(lathe([(.10, -.05), (.10, .06), (.085, .085), (0, .09)], mat, 28), at=(0, width / 2, 0))
    return slim(m, 6400).part('wheel_twin')


def twins(places, track, radius=.50, rimr=.29, width=.27, mat='steelrim'):
    def f(rest):
        rest.join(twin(radius, rimr, width, mat))
        return [(f'wheel_rear{i or ""}_{e}', 'wheel_twin', (x, k * track, radius), k < 0) for i, x in enumerate(places) for e, k in (('l', 1), ('r', -1))]
    return f


def lorry_cab(N, half=1.225, roof=2.95, long=2.05, wr=.50, axle=1.38, colour=(.03, .06, .16), crew=False, **over):
    """Forward-control cab whose nose is at x = N."""
    base, tail = .48, N - long
    T = lambda z: (z - base) / (roof - .16 - base)
    k = roof - 2.95
    top, glass = roof - .42, 1.66 + k * .5
    door = N - 1.62
    windows = [[(N - .40, glass - .02, .05), (N - .46, glass + .35, .3), (N - .60, top, .10), (N - 1.42, top, .07), (N - 1.42, glass - .02, .07)][::-1]]
    doors = [[(N - .28, 1.06, .06), (N - .30, glass, .1), (N - .50, top + .06, .10), (door + .10, top + .06, .06), (door + .10, 1.30, .06), (N - .86, 1.10, .1), (N - .80, 1.06, .05)]]
    names, hinges = ['door_front'], [(N - .30, 1.6)]
    if crew:
        a, b = N - 1.62, N - 2.75
        windows.append([(a, glass - .02, .07), (a, top, .07), (b + .12, top, .07), (b + .12, glass - .02, .07)])
        doors.append([(a + .06, 1.06, .05), (a + .06, top + .06, .06), (b, top + .06, .06), (b, 1.06, .05)])
        names, hinges = ['door_front', 'door_rear'], [*hinges, (a + .06, 1.6)]
    return {**dict(
        axles=(N - axle,), tyre=(wr, .29, .30), rim=(10, 'other', 'steelrim', .02, .13), arch=.07, flare=.0, half=half, belt=glass - .05, roof=roof, floor=1.02, skirt=base, seat_up=.24, limit=97500,
        low=dict(front=spline([(0, N - .05), (T(.62), N - .01), (T(.9), N), (T(glass - .1), N - .03), (T(top), N - .25), (1, N - .40)]),
                 rear=lambda t: tail, width=spline([(0, half - .03), (T(.9), half), (T(glass), half - .005), (1, half - .075)]),
                 top=spline([(N, roof - .10), (N - .6, roof - .02), (N - 1.2, roof), (tail, roof - .01)]), base=lambda x: base, plan=lambda x: 1.,
                 corner=(.34, .10), power=(2.7, 4), fillet=.10, crown=.04, rows=46, cols=(22, 46, 8), cap=6),
        cab=None, side_glass=windows, side_pane='glass', glass_frame='gloss', pillars=[], screen=[(half - .13, glass - .06, .07), (half - .21, top, .10), (0, top + .03, .8)], rear_glass=None,
        head=[(28, [(half * .70, .66, .03), (half * 1.02, .68, .03), (half * 1.02, .86, .03), (half * .66, .84, .03)])], tail=[], projectors=[(half * .74, .755, .050), (half * .86, .765, .040)],
        grilles=[([(.62, 1.00, .04), (.74, 1.12, .06), (.72, 1.44, .05)], .062), ([(.50, .60, .03), (.54, .78, .03)], .045)], ducts=[], bar_r=.012, bar_mat='trim', grille_frame='gloss',
        doors=doors, door_names=names, hinges=hinges,
        seams=[(outline([(N - .24, .0), (N - .24, .92, .04), (N + 1, .94), (N + 1, 0)], (0, 2), .02), None, ('paint', 'trim')),
               (outline(sym([(.86, .97, .05), (.86, glass - .16, .06)]), (1, 2)), FRONT, ('paint',))],
        zones=[(outline([(N - .24, .0), (N - .24, .58, .04), (N + 1, .58), (N + 1, 0)], (0, 2), .02), 'trim', lambda n, p: True),
               (lambda v: v[2] - 1.03, 'trim', SIDE)],
        handles=[(door + .24, 1.40)] + ([(N - 2.62, 1.40)] if crew else []), handle_mat='trim', mirror=None,
        seats=[(N - 1.25, half - .52, .66), (N - 1.25, .52 - half, .66)] + ([(N - 2.45, y, .60) for y in (-.72, -.24, .24, .72)] if crew else []),
        dash=(N - .55, glass - .12), drive_y=half - .52, console=False, well=(N - .45, tail + .2, half - .15),
        wipers=[(.86, .10, glass + .0, .05), (.05, -.70, glass + .03, -.01)], plates=(.69, 0), colours=paint(*colour, .38, .1), half_extra=None), **over}


def fittings(N, half, glass, z=.9):
    """Mirrors, steps, visor and marker lamps of a lorry cab."""
    def f(m, ends, side, top):
        for s in (-1, 1):
            y, x = s * (half + .02), N - .22
            arm = bend([(x - .12, s * (half - .07), glass + .72), (x + .06, y + s * .14, glass + .70), (x + .06, y + s * .14, glass - .02), (x - .10, s * (half - .02), glass - .04)], radius=.05)
            m.join(tube(arm, .013, 'black', 10))
            m.join(pad((.085, .22, .40), .035, 'trim', n=6), at=(x + .055, y + s * .16, glass + .43))
            m.join(pad((.080, .21, .17), .035, 'trim', n=6), at=(x + .055, y + s * .16, glass + .12))
            for zz, h in ((.43, .34), (.12, .125)):
                m.join(pad((.004, .18, h), .002, 'chrome'), at=(x + .010, y + s * .16, glass + zz))
            m.join(pad((.03, .012, .05), .004, 'amber'), at=(N - .46, s * (half + .004), 1.18))
            rod(m, (N - 1.60, s * (half + .025), 1.22), (N - 1.60, s * (half + .025), glass + .60), .012, 'black')
            for k, (z, d) in enumerate(((.60, .02), (.86, .06))):       # entry steps under the door
                a = N - .54 - .02 * k
                if side(a, z) is not None:
                    q = side(a, z)
                    m.join(pad((.34, .010, .15), .005, 'liner'), at=(a, s * (q + .001), z + .06))
                    m.join(pad((.36, .06, .022), .008, 'alloy'), at=(a, s * (q - .012), z - .015))
        roof = top(N - .5, 0, 2.9)
        rows = []                                                      # tinted visor over the windscreen
        for i in range(25):
            y = (half - .16) * (i / 12 - 1)
            z = roof - .30
            x = ends[0](abs(y), z, N - .3)
            rows.append([(x - .01, y, z + .05), (x + .10, y, z - .01), (x + .17, y, z - .12)])
        m.grid(rows, 'darkglass', flip=True), m.grid([[(x - .004, y, z) for x, y, z in r] for r in rows], 'darkglass')
        m.join(tube([r[2] for r in rows], .006, 'black', 8))
        for y in (-.6, 0, .6):
            x = ends[0](abs(y), roof - .27, N - .3)
            rod(m, (x - .01, y, roof - .27), (x + .11, y, roof - .33), .008, 'black')
        z = roof
        for y in (-.70, -.25, .25, .70):
            m.join(pad((.05, .09, .035), .012, 'amber'), at=(N - .62, y, top(N - .62, abs(y), z) + .012))
    return f


def chassis(x0, x1, half, axles, wr=.50, tank=None, lamps=True, guard=True):
    """Frame rails, cross members, rear axles, mudguards, tanks and rear lamps."""
    def f(m, *_):
        for s in (-1, 1):
            slab(m, x0, x1, s * .37, s * .45, .76, .79, 'chassis', .004), slab(m, x0, x1, s * .37, s * .45, .98, 1.01, 'chassis', .004), slab(m, x0, x1, s * .43, s * .45, .77, 1.0, 'chassis', .004)
        k = x0 - .2
        while k > x1:
            slab(m, k, k - .08, -.43, .43, .82, .95, 'chassis', .01)
            k -= .95
        for x in axles:
            rod(m, (x, -half + .5, wr), (x, half - .5, wr), .075, 'chassis', 16)
            m.join(lathe([(0, -.16), (.13, -.12), (.19, 0), (.13, .12), (0, .16)], 'chassis', 24, 'x'), at=(x, 0, wr))
            for s in (-1, 1):
                m.join(tube([(x + .62, s * .50, .74), (x + .3, s * .50, .66), (x, s * .50, .62), (x - .3, s * .50, .66), (x - .62, s * .50, .74)], .035, 'chassis', 8))
                rows = []
                for i in range(15):
                    q = math.pi * (.06 + .88 * i / 14)
                    rows.append([(x + (wr + .075) * math.cos(q), s * (half - .60), wr + (wr + .06) * math.sin(q)), (x + (wr + .075) * math.cos(q), s * (half - .01), wr + (wr + .06) * math.sin(q))])
                m.grid(rows, 'black', flip=s < 0)
                m.grid([[add(p, (0, 0, -.006)) for p in r] for r in rows], 'black', flip=s > 0)
                m.join(pad((.012, .56, .42), .004, 'rubber'), at=(x - wr - .10, s * (half - .31), .50))
        if tank:
            for s, (a, b, mat) in zip((1, -1), tank):
                m.join(lathe([(0, -.0), (.20, .0), (.27, .03), (.27, a - b - .03), (.20, a - b), (0, a - b)], mat, 40, 'x'), at=(b, s * (half - .32), .74))
                for q in (.2, .8):
                    m.join(tube([(b + (a - b) * q, s * (half - .32) + .275 * math.cos(t), .74 + .275 * math.sin(t)) for t in (2 * math.pi * i / 32 for i in range(32))], .012, 'black', 6, closed=True))
        if lamps:
            slab(m, x1 - .02, x1 + .05, -half + .04, half - .04, .56, .70, 'chassis', .012)
            for s in (-1, 1):
                m.join(pad((.05, .42, .13), .015, 'black'), at=(x1 - .02, s * (half - .30), .63))
                for dy, mat in ((-.13, 'redlens'), (0, 'amber'), (.13, 'redlens')):
                    m.join(pad((.02, .115, .10), .01, mat), at=(x1 - .050, s * (half - .30) + dy, .63))
                rod(m, (x1 + .02, s * .41, .65), (x1 + .05, s * .41, .80), .035, 'chassis')
            m.join(pad((.012, .52, .115), .004, 'plate'), at=(x1 - .030, 0, .63)).join(letters(' '.join(number(str(x1))), (x1 - .0372, 0, .63), .076, -1))
    return f


def box(x0, x1, half, z0, z1, mat='white', doors=True):
    """Goods body with aluminium edges, rivets and rear doors."""
    def f(m, *_):
        slab(m, x0, x1, -half + .015, half - .015, z0, z1, mat, .02, 4)
        for s in (-1, 1):
            for z in (z0 + .03, z1 - .03):
                slab(m, x0 + .008, x1 - .008, s * (half - .05), s * half, z - .045, z + .045, 'alloy', .012)
                n = int((x0 - x1) / .16)
                rivets(m, [(x0 - (x0 - x1) * (i + .5) / n, s * half, z) for i in range(n)], 'y', s)
            for x in (x0 - .03, x1 + .03):
                slab(m, x - .045, x + .045, s * (half - .05), s * (half + .001), z0, z1, 'alloy', .015)
            slab(m, x0 + .010, x0 - .03, s * (half - .09), s * half, z0, z1, 'alloy', .012)
            k = 5
            for i in range(k):
                m.join(pad((.06, .014, .035), .005, 'amber'), at=(x0 - (x0 - x1) * (i + .5) / k, s * (half + .004), z0 + .03))
            for z in (z0 + .03, z1 - .03):
                slab(m, x0 + .008, x0 - .05, -half, half, z - .045, z + .045, 'alloy', .012)
            m.join(pad((.02, .05, .035), .005, 'redlens'), at=(x1 - .012, s * (half - .10), z1 - .03))
        if doors:
            for s in (-1, 1):
                slab(m, x1 - .022, x1 + .02, s * .006, s * (half - .055), z0 + .085, z1 - .085, mat, .010, 4)
                for y in (.12, half - .38):
                    rod(m, (x1 - .050, s * y, z0 + .02), (x1 - .050, s * y, z1 - .02), .014, 'steel', 10)
                    for z in (z0 + .03, z0 + .40, z0 + .95, z1 - .4, z1 - .03):
                        m.join(pad((.045, .07, .05), .008, 'steel'), at=(x1 - .038, s * y, z))
                    rod(m, (x1 - .062, s * y, z0 + .62), (x1 - .062, s * (y + .30), z0 + .60), .010, 'steel', 8)
                for i in range(4):
                    z = z0 + .25 + (z1 - z0 - .5) * i / 3
                    m.join(pad((.022, .20, .05), .008, 'steel'), at=(x1 - .030, s * (half - .12), z))
    return f


def guards(x0, x1, half):
    """Side rails that keep cyclists out from under a lorry."""
    def f(m, *_):
        for s in (-1, 1):
            for z in (.58, .86):
                slab(m, x0, x1, s * (half - .045), s * (half - .015), z - .05, z + .05, 'alloy', .010)
            for x in (x0 - .15, (x0 + x1) / 2, x1 + .15):
                slab(m, x - .03, x + .03, s * (half - .08), s * (half - .045), .52, 1.08, 'chassis', .008)
    return f


def tipper(x0, x1, half, z0, z1):
    """Open steel tipping body with ribs and a cab shield."""
    def f(m, *_):
        t = .02
        w = half - .03
        slab(m, x0, x1, -w, w, z0, z0 + .05, 'paint2', .01)
        for s in (-1, 1):
            slab(m, x0, x1, s * (w - t * 2), s * w, z0, z1, 'paint2', .008)
            slab(m, x0 + .01, x1 - .01, s * (w - .05), s * (w + .035), z1 - .06, z1 + .03, 'paint2', .02)
            slab(m, x0 + .01, x1 - .01, s * (w - .02), s * (w + .025), z0 - .02, z0 + .10, 'paint2', .02)
            n = 8
            for i in range(n):
                x = x0 - .05 - (x0 - x1 - .1) * i / (n - 1)
                slab(m, x - .045, x + .045, s * w, s * (w + .055), z0, z1 - .03, 'paint2', .015)
        slab(m, x0, x0 - .04, -w, w, z0, z1 + .10, 'paint2', .01)
        slab(m, x0 + .62, x0 - .02, -w, w, z1 + .08, z1 + .12, 'paint2', .012)
        for y in (-.8, 0, .8):
            slab(m, x0 + .60, x0 - .01, y - .03, y + .03, z1 + .02, z1 + .09, 'paint2', .01)
        slab(m, x1 - .035, x1 + .01, -w + .03, w - .03, z0 + .02, z1 - .10, 'paint2', .012)
        for y in (-.8, -.3, .3, .8):
            slab(m, x1 - .085, x1 - .03, y - .04, y + .04, z0 + .02, z1 - .12, 'paint2', .014)
        rod(m, (x1 - .03, -w - .04, z1 + .0), (x1 - .03, w + .04, z1 + .0), .03, 'steel', 14)
        m.join(lathe([(0, 0), (.085, 0), (.085, .5), (.07, .5), (.07, .78), (0, .78)], 'chrome', 24, 'z'), at=(x0 + .10, 0, .95))
        rod(m, (x1 + .25, -.5, z0 - .06), (x1 + .25, .5, z0 - .06), .05, 'steel', 14)
        # Load of gravel
        rnd = __import__('random').Random(8)
        rows = []
        for i in range(37):
            u = i / 36
            rows.append([(x0 - .05 - (x0 - x1 - .08) * u, -w + .05 + (2 * w - .1) * j / 24, z1 - .28 + .42 * math.sin(math.pi * u) ** .7 * math.sin(math.pi * j / 24) ** .8 + rnd.uniform(-.018, .018)) for j in range(25)])
        m.grid(rows, 'gravel', flip=True)
        if sum(m.n[i][2] for i in range(len(m.n) - 37 * 25, len(m.n))) < 0:
            m.t[-2 * 36 * 24:] = [(a, c, b, k) for a, b, c, k in m.t[-2 * 36 * 24:]]
            m.n[-37 * 25:] = [tuple(-x for x in n) for n in m.n[-37 * 25:]]
    return f


def mixer(x0, x1, half):
    """Concrete drum on its stands, with hopper, chute and spiral stripes."""
    def f(m, *_):
        ln = x0 - x1
        prof = [(.0, 0), (.42, .0), (.62, .10), (1.05, .95), (1.16, 1.5), (1.15, 2.1), (.98, 2.9), (.62, 3.75), (.56, 3.95)]
        k = ln / 4.6
        radius, d, n = spline([(h, r) for r, h in prof[2:]]), Mesh(), 72
        hs = [.10 + 3.85 * i / 60 for i in range(61)]
        twist = lambda h: 1.15 * h                # the painted bands wind round the drum like its mixing blades
        ring = lambda h, r, j: (h * k, r * math.cos(2 * math.pi * j / n + twist(h)), r * math.sin(2 * math.pi * j / n + twist(h)))
        for c0, c1, mat in ((0, 7, 'paint'), (7, 36, 'white'), (36, 43, 'paint'), (43, 72, 'white')):
            d.grid([[ring(h, radius(h), j) for j in range(c0, c1 + 1)] for h in hs], mat)
        for h in (.98, 2.12):
            d.join(lathe([(radius(h) - .01, h * k - .05), (radius(h) + .012, h * k - .045), (radius(h) + .012, h * k + .045), (radius(h) - .01, h * k + .05)], 'white', 72, 'x'))
        d.join(lathe([(0, -.02), (.42, -.02), (.62, .10 * k)], 'white', 56, 'x')).join(lathe([(.56, 3.95 * k), (.585, 3.97 * k), (.50, 3.97 * k), (.48, 3.6 * k), (0, 3.5 * k)], 'steelwarm', 56, 'x'))
        q = math.radians(11)
        turn = lambda p: (-p[0] * math.cos(q) + p[2] * math.sin(q), -p[1], p[2] * math.cos(q) + p[0] * math.sin(q))
        d.v, d.n = [turn(p) for p in d.v], [turn(p) for p in d.n]
        at = (x0 - .32, 0, 2.05)
        m.join(d, at=at)
        slab(m, x0 - .02, x0 - .42, -.55, .55, 1.02, 1.55, 'chassis', .03), slab(m, x0 - .05, x0 - .30, -.38, .38, 1.5, 2.42, 'chassis', .05)
        xb = x0 - .32 - 3.35 * k
        for s in (-1, 1):
            m.join(tube([(xb, s * .45, 1.0), (xb - .05, s * .62, 2.0)], .07, 'chassis', 10)), rod(m, (xb - .7, s * .45, 1.0), (xb - .05, s * .60, 2.0), .05, 'chassis', 10)
            m.join(lathe([(0, -.06), (.13, -.06), (.13, .06), (0, .06)], 'steel', 24, 'x'), at=(xb - .02, s * .50, 2.10))
            rod(m, (x1 + .12, s * .62, .95), (x1 + .02, s * .55, 3.05), .035, 'chassis', 10)
        c = (x1 + .16, 0, 3.32)
        rows = [[(c[0] + a * math.cos(t), a * 1.15 * math.sin(t), c[2] + z) for t in (2 * math.pi * i / 28 for i in range(29))] for a, z in ((.22, -.42), (.30, -.2), (.46, .22), (.48, .24), (.45, .22), (.28, -.2))]
        m.grid(rows, 'paint', flip=False)
        rows = []
        for i in range(13):
            u = i / 12
            p = (x1 + .05 - .95 * u, 0, 2.62 - 1.05 * u)
            rows.append([(p[0] + .10 * math.sin(t), .24 * math.cos(t), p[2] - .20 * math.sin(t)) for t in (math.pi * j / 12 for j in range(13))])
        m.grid(rows, 'steel'), m.grid(rows, 'steel', flip=True)
        for s in (-1, 1):
            for z in range(7):
                rod(m, (x1 + .30, s * (half - .12) - .16, 1.05 + z * .30), (x1 + .30, s * (half - .12) + .10, 1.05 + z * .30), .012, 'steel', 6) if s > 0 else None
            rod(m, (x1 + .30, half - .12 - .16 + (s > 0) * .26, .95), (x1 + .30, half - .12 - .16 + (s > 0) * .26, 3.2), .015, 'steel', 8)
    return f


def fire_body(x0, x1, half, z0, z1):
    """Equipment lockers with roller shutters, hose reels, ladder and beacons."""
    def f(m, *_):
        slab(m, x0, x1, -half + .01, half - .01, z0, z1, 'paint', .03, 4)
        for s in (-1, 1):
            n = 3
            w = (x0 - x1 - .20) / n
            for i in range(n):
                a = x0 - .10 - w * i - .04
                low = z0 + .06 if abs(a - w / 2 - (x1 + 1.35)) > 1.0 else z0 + .32
                slab(m, a, a - w + .08, s * (half - .03), s * (half + .008), low, z1 - .16, 'alloy', .012)
                k = int((z1 - .22 - low) / .055)
                for j in range(k):
                    slab(m, a - .035, a - w + .115, s * (half - .01), s * (half + .016), low + .04 + j * .055, low + .087 + j * .055, 'alloy', .010, 2)
                rod(m, (a - .15, s * (half + .040), low + .10), (a - w + .23, s * (half + .040), low + .10), .013, 'black', 8)
            slab(m, x0 + .0, x1, s * (half - .02), s * (half + .006), z0 - .10, z0 + .02, 'yellow2', .004)
            for i in range(5):
                m.join(pad((.10, .02, .045), .008, 'blue' if i % 2 else 'amber'), at=(x0 - .4 - (x0 - x1 - .8) * i / 4, s * (half + .004), z1 - .08))
        slab(m, x1 - .012, x1 + .02, -half + .10, half - .10, z0 + .30, z1 - .16, 'alloy', .010)
        for j in range(int((z1 - z0 - .55) / .055)):
            slab(m, x1 - .024, x1, -half + .14, half - .14, z0 + .34 + j * .055, z0 + .387 + j * .055, 'alloy', .010, 2)
        for i in range(12):                      # red and yellow chevrons beside the rear shutter
            for s in (-1, 1):
                slab(m, x1 - .010, x1 + .01, s * (half - .095), s * (half - .015), z0 + .1 + i * .13, z0 + .165 + i * .13, 'yellow2', .003, 2)
        # Ladder on the roof
        for y in (-.42, -.02):
            for z in (z1 + .16, z1 + .28):
                slab(m, x0 + 1.1, x1 - .25, y - .02, y + .02, z - .035, z + .035, 'alloy', .008)
        for i in range(17):
            x = x0 + 1.0 - (x0 - x1 + 1.2) * i / 16
            rod(m, (x, -.42, z1 + .16), (x, -.02, z1 + .16), .014, 'alloy', 8), rod(m, (x, -.42, z1 + .28), (x, -.02, z1 + .28), .014, 'alloy', 8)
        for x in (x0 - .3, x1 + .4):
            slab(m, x - .04, x + .04, -.55, .12, z1, z1 + .12, 'chassis', .01)
        slab(m, x0 - .3, x1 + .3, .35, .95, z1, z1 + .24, 'alloy', .02)
        for s in (-1, 1):
            m.join(lathe([(.075, 0), (.08, .02), (.075, .12), (.05, .15), (0, .155)], 'blue', 28, 'z'), at=(x1 + .12, s * (half - .14), z1))
    return f


def curtain(x0, x1, half, z0, z1):
    """Curtain-side body: headboard, roof, buckled side curtains and rear doors."""
    def f(m, *_):
        slab(m, x0, x0 - .06, -half, half, z0, z1, 'white', .015)
        slab(m, x0, x1, -half, half, z1 - .06, z1, 'white', .015), slab(m, x0, x1, -half, half, z0 - .14, z0 + .02, 'chassis', .012)
        for s in (-1, 1):
            slab(m, x0 + .005, x1 - .005, s * (half - .06), s * (half + .005), z1 - .14, z1 + .005, 'alloy', .012)
            n, rows = 150, []
            for z, puff in ((z0 - .02, 0), (z0 + .5, 1), ((z0 + z1) / 2, 1.3), (z1 - .5, 1), (z1 - .12, 0)):
                rows.append([(x0 - .05 - (x0 - x1 - .1) * i / n, s * (half - .012 + puff * (.010 * math.sin(i * .21) + .006 * math.sin(i * .57 + z))), z) for i in range(n + 1)])
            m.grid(rows, 'tarp', flip=s < 0)
            k = 22
            for i in range(k):
                x = x0 - .25 - (x0 - x1 - .5) * i / (k - 1)
                slab(m, x - .022, x + .022, s * (half - .02), s * (half + .016), z0 - .10, z0 + .42, 'black', .003, 2)
                m.join(pad((.055, .022, .075), .006, 'steel', n=2), at=(x, s * (half + .016), z0 + .02))
            for i in range(7):
                m.join(pad((.06, .02, .035), .005, 'amber'), at=(x0 - .5 - (x0 - x1 - 1) * i / 6, s * (half + .003), z0 - .07))
            slab(m, x1 + .06, x1 - .002, s * (half - .07), s * half, z0 - .1, z1, 'alloy', .012)
        b = Mesh()
        box(x1 + .08, x1, half, z0 - .02, z1, 'white', True)(b)
        m.join(b)
    return f



def lorry(title, tags, N, body, rear, tail, half=1.225, roof=2.95, colour=(.03, .06, .16), extra=(), colours=None, twin_track=.92, wr=.50, **more):
    cab_ = lorry_cab(N, half, roof, colour=colour, wr=wr, **more)
    long = more.get('long', 2.05)
    glass = 1.66 + (roof - 2.95) * .5
    s = {**cab_, 'title': title, 'tags': ['truck', 'lorry', *tags], 'more': twins(rear, half - .31, wr),
         'extra': [fittings(N, half, glass), chassis(N - long + .55, tail, half, rear, wr, tank=((N - long - .25, N - long - 1.25, 'alloy'), (N - long - .25, N - long - .95, 'black'))), *body, *extra]}
    s['colours'] = {**s['colours'], **(colours or {})}
    return s


def fifth_wheel(x, z=1.06):
    def f(m, *_):
        d = lathe([(0, 0), (.46, 0), (.50, .02), (.50, .05), (.46, .07), (.07, .07), (.05, .02), (0, .02)], 'castiron', 48, 'z')
        d.cut(outline([(-1, -.07), (-1, .07), (-.02, .07), (-.02, -.07)], (0, 1), .01), 0, 'drop', mats=('castiron',))
        m.join(d, at=(x, 0, z + .07))
        slab(m, x + .3, x - .3, -.55, .55, z - .04, z + .06, 'chassis', .02)
        for s in (-1, 1):
            m.join(lathe([(.075, 0), (.075, 1.9), (.065, 1.9), (.065, 1.5)], 'chrome', 28, 'z'), at=(x + 1.42, s * .98, .95))
        # Air and electric hoses, coiled between the back of the cab and the coupling
        for k, c in enumerate(('hosered', 'hoseblue', 'black')):
            y = -.16 * (k - 1)
            m.join(pad((.05, .10, .08), .015, 'steelgrey'), at=(x + 1.99, y, 1.72))
            pts = [(x + 1.96 - .50 * u + (.026 * math.cos(u * 75) if .08 < u < .92 else 0), y + (.026 * math.sin(u * 75) if .08 < u < .92 else 0), 1.72 - .62 * u - .28 * math.sin(math.pi * u)) for u in (i / 150 for i in range(151))]
            m.join(tube(pts, .0065, c, 6))
        slab(m, x + 1.30, x + .62, -.42, .42, 1.02, 1.05, 'alloy', .008)
    return f


CARS.update({
    'box-truck': lorry('Box delivery truck', ['box', 'delivery', 'goods'], 3.55, [box(1.40, -3.70, 1.225, 1.14, 3.45), guards(-.1, -1.55, 1.225)], (-2.35,), -3.72, colour=(.50, .035, .02), roof=2.70),
    'tipper-truck': lorry('Tipper truck', ['tipper', 'dump truck', 'construction', 'gravel'], 3.70, [tipper(1.45, -3.55, 1.225, 1.20, 2.25)], (-1.30, -2.62), -3.45, colour=(.72, .30, .01),
                          colours={'paint2': ((.60, .24, .01), .5, .1, dict(coat=.3))}),
    'concrete-mixer': lorry('Concrete mixer truck', ['mixer', 'concrete', 'cement', 'construction'], 3.95, [mixer(1.62, -3.60, 1.225)], (-1.25, -2.57), -3.35, colour=(.012, .15, .13)),
    'fire-engine': lorry('Fire engine', ['fire engine', 'fire', 'emergency', 'rescue'], 3.95, [fire_body(.72, -3.85, 1.225, 1.06, 2.98)], (-2.35,), -3.80, colour=(.48, .006, .006), long=3.10, crew=True,
                         extra=[bar(3.0, .95)], colours={'yellow2': ((.80, .84, .05), .4, 0, dict(coat=.6))}),
    'semi-tractor': lorry('Articulated lorry tractor unit', ['tractor unit', 'semi', 'articulated', 'haulage'], 3.05, [fifth_wheel(-1.10)], (-1.25,), -2.35, roof=3.45, colour=(.012, .05, .22), long=2.15),
    'curtain-truck': lorry('Curtain-side truck', ['curtain-side', 'goods', 'haulage', 'delivery'], 4.60, [curtain(2.40, -4.60, 1.225, 1.22, 3.65), guards(1.0, -2.0, 1.225)], (-2.95,), -4.55, roof=2.95, colour=(.62, .62, .60),
                           colours={'tarp': ((.015, .09, .22), .55, 0, dict(tex=('weave', .02)))}),
})
