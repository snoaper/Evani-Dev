"""Buses, a caravan and a classic saloon."""
import math

from car import BACK, FRONT, SIDE, UP, sym
from car_designs import CARS, bonnet, boot, cab, cowl, exhaust, like, low, paint, sill
from glyph import letters
from surf import bend, facing, lathe, outline, pad, spline, tube
from truck_designs import rod, slab


def places(rows, z, half, gap=.0, mat='moquette', pairs=(-1, 1)):
    """Pairs of passenger seats."""
    def f(m, *_):
        for x in rows:
            for s in pairs:
                for y in (half - .34, half - .79):
                    m.join(pad((.42, .43, .09), .03, mat, n=3), at=(x, s * y, z + .42))
                    b = pad((.08, .43, .66), .035, mat, n=3)
                    b.v = [(p[0] - p[2] * .16, p[1], p[2]) for p in b.v]
                    m.join(b, at=(x - .24, s * y, z + .76))
                rod(m, (x, s * (half - .57), z), (x, s * (half - .57), z + .40), .025, 'steel', 8)
                rod(m, (x - .32, s * (half - 1.00), z + .85), (x - .32, s * (half - 1.00), z + 1.16), .013, 'yellowrail', 8)
    return f


def leaves(at, half, z0, z1, wide=1.20):
    """Folding glass doors on the kerb side only."""
    def f(m, ends, side, top):
        for x in at:
            slab(m, x + wide / 2 + .04, x - wide / 2 - .04, -half - .006, -half + .05, z0 - .03, z1 + .05, 'black', .02)
            for k in (-1, 1):
                a, b = x + k * .012, x + k * (wide / 2 - .01)
                slab(m, a, b, -half - .014, -half, z0, z1, 'gloss', .012)
                slab(m, a + k * .05, b - k * .05, -half - .017, -half, z0 + .12, z1 - .07, 'mirrorglass', .015)
                rod(m, (x + k * .09, -half - .035, z0 + .55), (x + k * .09, -half - .035, z0 + 1.25), .012, 'yellowrail', 8)
    return f


def bus_mirrors(N, half, z):
    def f(m, *_):
        for s in (-1, 1):
            m.join(tube(bend([(N - .60, s * (half - .09), z + .30), (N - .22, s * (half - .10), z + .42), (N + .10, s * (half + .02), z + .46), (N + .20, s * (half + .06), z + .30), (N + .20, s * (half + .06), z + .10)], radius=.10), .020, 'black', 12))
            m.join(pad((.09, .20, .40), .04, 'trim', n=6), at=(N + .20, s * (half + .06), z - .06)), m.join(pad((.004, .165, .35), .002, 'chrome'), at=(N + .153, s * (half + .06), z - .06))
    return f


def route(text, z, h=.17):
    """Lit route number behind the upper glass."""
    def f(m, ends, *_):
        m.join(letters(text, (0, 0, z), h, 1, 'routelight', bold=.13, skin=lambda y, z: ends[0](abs(y), z, 0) + .006))
    return f


def bus(L, roof, rows, colour, band=True, half=1.265, floor=.36, decks=1, glass='glass', rear=None, doors=(), z=(1.22, 2.32), **over):
    N, tail, base = L / 2, -L / 2, .30
    T = lambda h: (h - base) / (roof - .16 - base)
    fx, rx = N - 2.70, rear if rear is not None else tail + 3.25
    n = max(int((N - 1.55 - tail - .55) / 1.42), 1)
    w = (N - 1.55 - tail - .55) / n
    bands = [z] + ([(2.72, 3.72)] if decks == 2 else [])
    windows = [[(N - 1.55 - w * i - .035, a, .06), (N - 1.55 - w * i - .035, b, .06), (N - 1.55 - w * (i + 1) + .035, b, .06), (N - 1.55 - w * (i + 1) + .035, a, .06)] for a, b in bands for i in range(n)]
    windows.append([(N - .42, z[0] - .22, .06), (N - .52, z[1], .08), (N - 1.48, z[1], .06), (N - 1.48, z[0] - .22, .06)])
    top = z[1] + .12
    s = dict(
        axles=(fx, rx), tyre=(.48, .285, .29), rim=(10, 'other', 'steelrim', .02, .13), arch=.055, flare=0., half=half, belt=z[0] - .06, roof=roof, floor=floor, skirt=base, seat_up=.45, limit=97500,
        low=dict(front=spline([(0, N - .10), (T(.6), N - .02), (T(1.0), N), (T(2.0), N - .10), (T(top), N - .20), (1, N - (.42 if decks == 1 else .55))]),
                 rear=spline([(0, tail + .06), (T(.8), tail), (T(top), tail + .03), (1, tail + .14)]), width=spline([(0, half - .03), (T(.8), half), (T(2.2), half - .01), (1, half - .07)]),
                 top=spline([(N, roof - .06), (N - 1, roof - .005), (0, roof), (tail, roof - .03)]), base=lambda x: base, plan=lambda x: 1., corner=(.42, .24), power=(2.6, 3.2), fillet=.11, crown=.05,
                 rows=40 if decks == 1 else 54, cols=(18, 110, 12), cap=6),
        cab=None, side_glass=windows, side_pane=glass, glass_frame='gloss', pillars=[], screen=[(half - .13, z[0] - .27, .10), (half - .19, top + .02, .12), (0, top + .06, .8)],
        rear_glass=[(half - .25, z[0] + .15, .10), (half - .30, z[1], .12)] if rows else None,
        head=[(30, [(half * .66, .66, .05), (half * 1.04, .70, .05), (half * 1.05, .90, .05), (half * .70, .86, .05)])], projectors=[(half * .80, .780, .050), (half * .90, .790, .038)],
        tail=[(168, [(-half * 1.02, .80, .03), (-half * .88, .80, .03), (-half * .88, 1.36, .03), (-half * 1.02, 1.36, .03)])],
        grilles=[([(.52, .44, .03), (.56, .54, .03)], .045)], ducts=[], doors=[], door_names=[], hinges=[],
        seams=[(outline([(N - .34, 0), (N - .34, .62, .05), (N + 1, .62), (N + 1, 0)], (0, 2), .02), None, ('paint', 'trim')), (outline(sym([(.80, .62, .05), (.80, 1.26, .08)]), (1, 2)), BACK, ('paint',)),
               *[(outline([(x + .62, base + .1, .04), (x + .62, .98, .04), (x - .62, .98, .04), (x - .62, base + .1, .04)], (0, 2)), SIDE, ('paint',)) for x in ((fx + rx) / 2 + 1.35, (fx + rx) / 2, (fx + rx) / 2 - 1.35)]],
        zones=[(lambda v: v[2] - .385, 'trim', None)]
            + [(lambda v, a=a, b=b: max(abs(v[2] - (a + b) / 2) - (b - a) / 2 - .05, v[0] - N + .30, tail + .35 - v[0]), 'gloss', SIDE) for a, b in bands if band]
            + ([(outline(sym([(half - .20, 2.72, .10), (half - .25, 3.70, .12)]), (1, 2)), 'mirrorglass', w) for w in (FRONT, BACK)] if decks == 2 else [])
            + ([(outline(sym([(half - .25, z[1] + .17, .04), (half - .28, z[1] + .42, .04)]), (1, 2)), 'gloss', FRONT)] if doors else []), handles=[], handle_mat='trim', mirror=None, seats=[(N - 1.25, half - .55, .64)], seat_mat='cloth', dash=(N - .52, z[0] - .12), drive_y=half - .55, console=False,
        well=(N - .5, tail + .4, half - .13), wipers=[(.95, .12, z[0] - .24, .05), (.05, -.82, z[0] - .20, -.01)], plates=(.50, .58), colours=paint(*colour, .34, .05),
        extra=[places(rows, floor + .10, half), *([deck2([N - 1.9 - .80 * i for i in range(int((L - 3) / .8))], 2.42, half)] if decks == 2 else []), *([route('42 X', z[1] + .295 if decks == 1 else 2.82, .15)] if doors else []), leaves(doors, half, base + .08, z[1] - .02), bus_mirrors(N, half, z[1])], half_extra=None)
    return {**s, **over}


def deck2(rows, z, half):
    seats = places(rows, z, half)

    def f(m, *a):
        slab(m, rows[0] + .95, rows[-1] - .7, -half + .10, half - .10, z - .06, z + .02, 'lining', .02)
        seats(m, *a)
    return f


def units(at, half, roof, size=(1.9, .75, .20)):
    """Air conditioning and battery housings on the roof."""
    def f(m, ends, side, top):
        for x in at:
            m.join(pad((size[0], size[1] * 2, size[2]), .07, 'white', n=8), at=(x, 0, top(x, 0) + size[2] / 2 - .03))
            for i in range(9):
                m.join(pad((.05, size[1] * 1.5, .012), .004, 'black', n=2), at=(x - .6 + i * .15, 0, top(x, 0) + size[2] - .028))
    return f


def drawbar(x, z=.42, reach=1.25):
    """Caravan or trailer hitch: A-frame, coupling, jockey wheel and handbrake."""
    def f(m, *_):
        tip = (x + reach, 0, z + .03)
        for s in (-1, 1):
            slab_ = tube([(x - .4, s * .62, z), add_(tip, (-.12, s * .03, 0))], .034, 'steelgrey', 8)
            m.join(slab_)
        m.join(pad((.30, .09, .085), .02, 'black', n=5), at=add_(tip, (.02, 0, .01))), m.join(lathe([(.034, -.05), (.040, -.01), (.034, .035), (0, .045)], 'steel', 24, 'z'), at=add_(tip, (.13, 0, 0)))
        rod(m, add_(tip, (-.05, 0, .05)), add_(tip, (-.30, 0, .30)), .012, 'steel'), rod(m, add_(tip, (-.27, 0, .27)), add_(tip, (-.33, 0, .33)), .018, 'grip')
        j = add_(tip, (-.36, .15, 0))
        rod(m, add_(j, (0, 0, -.22)), add_(j, (0, 0, .34)), .024, 'steelgrey', 14), rod(m, add_(j, (0, 0, .34)), add_(j, (.10, 0, .36)), .008, 'steel')
        m.join(lathe([(0, -.028), (.06, -.028), (.095, -.024), (.10, 0), (.095, .024), (.06, .028), (0, .028)], 'rubber', 32), at=(j[0] - .02, j[1], .10))
        m.join(pad((.05, .10, .12), .012, 'steelgrey'), at=(j[0] - .005, j[1], .185))
    return f


def add_(a, b):
    return tuple(p + q for p, q in zip(a, b))


def berth(m, *_):
    """Caravan inside: floor, seating at the front, kitchen and curtains."""
    slab(m, 2.25, -2.35, -1.02, 1.02, .50, .56, 'plywood', .01), slab(m, 1.72, 1.60, -.45, .45, .56, .98, 'plywood', .01)
    for s in (-1, 1):
        slab(m, 2.10, .70, s * .42, s * 1.02, .56, .92, 'plywood', .02), slab(m, 2.08, .72, s * .43, s * .98, .92, 1.05, 'cloth', .04, 6), slab(m, 2.08, .72, s * .90, s * 1.02, 1.05, 1.36, 'cloth', .04, 6)
        slab(m, .40 if s > 0 else -.50, -2.2, s * .50, s * 1.02, .56, 1.40, 'plywood', .015), slab(m, .42 if s > 0 else -.48, -2.22, s * .48, s * 1.03, 1.40, 1.44, 'steelgrey', .012)
        for x in (1.78, .58, -1.02, -2.18):
            rows = [[(x + .10 * (j / 14 - .5) * 2, s * (.985 + .012 * math.sin(j * 1.8)), z) for j in range(15)] for z in (1.16, 1.5, 1.92)]
            m.grid(rows, 'cream'), m.grid(rows, 'cream', flip=True)


def strip(x0, x1, z, r=.0075, mat='chrome'):
    """Bright trim laid along the side of the body; it goes with the doors."""
    def f(car, front, side, *_):
        n = int(abs(x1 - x0) / .03)
        pts = [(x, side(x, z, .8) + .001, z) for x in (x0 + (x1 - x0) * i / n for i in range(n + 1))]
        car.join(tube(pts, r, mat, 8))
    return f


def van_door(x0, x1, half, z0, z1):
    """Caravan door with its own window, on the kerb side."""
    def f(m, *_):
        slab(m, x0 + .025, x1 - .025, -half - .004, -half + .03, z0 - .025, z1 + .025, 'rubber', .02), slab(m, x0, x1, -half - .013, -half, z0, z1, 'paint', .012)
        slab(m, x0 - .10, x1 + .10, -half - .019, -half, z1 - .62, z1 - .14, 'black', .018), slab(m, x0 - .12, x1 + .12, -half - .024, -half, z1 - .60, z1 - .16, 'mirrorglass', .018)
        m.join(pad((.11, .03, .05), .012, 'black'), at=(x1 + .08, -half - .02, (z0 + z1) / 2 - .08)), slab(m, x0 + .05, x1 - .05, -half - .30, -half + .1, z0 - .22, z0 - .18, 'black', .012)
        for s in (-1, 1):
            m.join(pad((.07, .016, .035), .005, 'amber'), at=(x0 + .55, s * (half + .003), .56))
    return f


def chrome_bumper(x, half, z, k, wrap=.42):
    """Pressed chrome bumper that wraps round the corners."""
    def f(m, ends, side, top):
        pts = []
        for i in range(33):
            q = -1 + 2 * i / 32
            y = q * (half + .015)
            pts.append((x + k * (.045 - wrap * abs(q) ** 7), y, z))
        for r, dz in ((.028, .034), (.034, .0), (.028, -.034)):
            m.join(tube([(p[0] - (0 if dz == 0 else k * .008), p[1], p[2] + dz) for p in pts], r, 'chrome', 12))
        for s in (-1, 1):
            m.join(pad((.06, .05, .17), .022, 'chrome', n=5), at=(x + k * .065, s * .42, z))
    return f


CARS.update({
    'city-bus': bus(11.2, 3.02, [2.0 - .78 * i for i in range(9)], (.02, .20, .34), doors=(4.35, .35), title='City bus', tags=['bus', 'city', 'public transport', 'passenger'], ),
    'coach': bus(12.0, 3.58, [3.6 - .80 * i for i in range(11)], (.70, .70, .69), glass='darkglass', floor=1.05, z=(1.78, 2.95), title='Touring coach', tags=['bus', 'coach', 'touring', 'travel', 'passenger']),
    'double-decker-bus': bus(10.6, 4.32, [1.9 - .80 * i for i in range(7)], (.46, .008, .010), decks=2, doors=(4.05,), title='Double-decker bus', tags=['bus', 'double-decker', 'city', 'public transport', 'passenger']),
    'caravan': dict(
        title='Touring caravan', tags=['caravan', 'trailer', 'camping', 'holiday'], colours=paint(.78, .78, .75, .38, .0),
        axles=(-.25,), tyre=(.325, .185, .195), rim=(6, 'other', 'alloy', .02), arch=.04, flare=0., half=1.12, belt=1.10, roof=2.56, floor=.46, skirt=.34,
        low=dict(front=spline([(0, 2.42), (.15, 2.55), (.35, 2.60), (.60, 2.42), (.85, 2.05), (1, 1.72)]), rear=spline([(0, -2.50), (.2, -2.58), (.6, -2.55), (.88, -2.42), (1, -2.28)]),
                 width=spline([(0, 1.10), (.2, 1.12), (.9, 1.115), (1, 1.09)]), top=spline([(1.7, 2.50), (.9, 2.555), (0, 2.56), (-2.3, 2.50)]), base=lambda x: .36, plan=lambda x: 1.,
                 corner=(.16, .14), power=(3, 3), fillet=.09, crown=.04, rows=40, cols=(12, 70, 12), cap=6),
        cab=None, side_glass=[[(1.75, 1.22, .08), (1.68, 1.86, .10), (.62, 1.86, .10), (.62, 1.22, .10)], [(-1.05, 1.22, .10), (-1.05, 1.86, .10), (-2.15, 1.86, .10), (-2.15, 1.22, .10)]], side_pane='darkglass', glass_frame='gloss', pillars=[],
        screen=[(.86, 1.30, .12), (.84, 1.92, .14)], rear_glass=[(.78, 1.30, .12), (.78, 1.92, .12)], head=[], projectors=[], tail=[(168, [(-1.13, .62, .03), (-.98, .62, .03), (-.98, 1.02, .03), (-1.13, 1.02, .03)])],
        grilles=[], ducts=[], doors=[], door_names=[], hinges=[], seams=[(outline(sym([(.80, .52, .06), (.80, 1.16, .06)]), (1, 2)), FRONT, ('paint',))],
        zones=[(lambda v: v[2] - .47, 'trim', None), (lambda v: abs(v[2] - 1.02 - .10 * math.sin(v[0] * .8)) - .035, 'stripe', SIDE), (lambda v: abs(v[2] - .92 - .10 * math.sin(v[0] * .8 - .2)) - .016, 'stripe', SIDE)], paints=('stripe',),
        handles=[], mirror=None, seats=[], dash=None, console=False, well=(2.0, -2.2, 1.0), wipers=[], plates=(0, .74), extra=[drawbar(2.45), berth, van_door(.35, -.35, 1.12, .62, 2.12), units((.3,), 1.1, 2.5, (.7, .36, .10))]),
})
CARS['caravan']['colours']['stripe'] = ((.02, .10, .22), .4, .1, dict(coat=.6))

S = CARS['executive-saloon']
CARS['classic-saloon'] = like(
    'executive-saloon', crease=None, modern=False, title='Classic 1960s saloon', tags=['car', 'saloon', 'classic', 'vintage', 'retro', 'four-door'], colours={**paint(.36, .50, .46, .30, .0), 'roofpaint': ((.76, .74, .66), .3, 0, dict(coat=1))},
    axles=(1.36, -1.30), tyre=(.325, .190, .165), rim=(16, 'other', 'chromerim', .020), half=.860, flare=.004, arch=.024, floor=.22, belt=.90, roof=1.45,
    low=low([(0, 2.02), (.25, 2.09), (.55, 2.12), (.85, 2.12), (1, 2.09)], [(0, -2.12), (.25, -2.20), (.6, -2.24), (.9, -2.27), (1, -2.26)], [(0, .815), (.2, .845), (.55, .850), (.78, .860), (.86, .852), (1, .815)],
            [(2.2, .865), (1.9, .895), (1.4, .925), (.9, .945), (0, .945), (-1.0, .950), (-1.8, .945), (-2.3, .925)], [(2.1, .27), (1.6, .22), (-1.6, .22), (-2.2, .30)], [(2.15, .975), (1.6, .99), (.9, 1), (-1.2, 1), (-2.25, .96)],
            corner=(.30, .28), power=(3.2, 3.2), fillet=.05, crown=.03),
    cab=cab(.98, .62, -1.62, .62, .775, .155, [(.6, 1.37), (.2, 1.43), (-.3, 1.45), (-.8, 1.435), (-1.1, 1.40)], base=.89, p=1.05, q=1.1, corner=(.42, .28), power=(2.8, 3)),
    side_glass=[[(.62, .975, .03), (.34, 1.20, .3), (.20, 1.335, .08), (-.4, 1.362, .5), (-1.02, 1.330, .08), (-1.20, .975, .05)]], glass_frame='chromerim', pillars=[(-.25, -.28, .026)],
    screen=[(.64, .955, .07), (.545, 1.350, .08), (0, 1.372, .6)], rear_glass=[(.58, 1.0, .08), (.49, 1.335, .08), (0, 1.352, .6)],
    head=[(10, [(.55, .600, .10), (.76, .600, .10), (.76, .810, .10), (.55, .810, .10)])], projectors=[(.655, .705, .060)],
    tail=[(170, [(-.83, .52, .03), (-.72, .52, .03), (-.72, .80, .04), (-.83, .80, .04)])], grilles=[([(.48, .57, .04), (.48, .79, .05)], .026)], ducts=[], grille_frame='chromerim', bar_mat='chrome', bar_r=.0045,
    doors=[[(.80, .32, .08), (.80, .86, .06), (.66, .955, .04), (.22, 1.365, .08), (-.275, 1.385, .02), (-.246, .93, .02), (-.246, .32, .04)], [(-.254, .32, .04), (-.254, .93, .02), (-.283, 1.385, .02), (-1.04, 1.362, .05), (-1.22, .95, .06), (-1.10, .74, .2), (-.90, .50, .12), (-.88, .32, .06)]],
    hinges=[(.78, .6), (-.26, .6)],
    seams=[bonnet([(2.02, 0, .1), (2.02, .5, .12), (1.98, .68, .06), (.98, .70, .02), (1.0, .4, .3), (1.02, 0, .8)]), (outline(sym([(.70, .50, .05), (.70, 1.2)]), (1, 2)), BACK, ('paint', 'trim')), (outline(sym([(-1.62, 0, .3), (-1.62, .60, .1), (-1.66, .70, .04), (-2.8, .70)], 1), (0, 1)), UP, ('paint',))],
    zones=[(lambda v: 1.392 - v[2], 'roofpaint', None), sill(1.6, -1.6, .25), cowl([(1.01, 0, .8), (.99, .4, .3), (.96, .60, .02), (.7, .60)]),], paints=('roofpaint',), half_extra=strip(1.80, -2.02, .735),
    handles=[(-.10, .820), (-.98, .820)], handle_mat='chrome', mirror=(.50, .965), mirror_mat='chromerim', seat_mat='tanleather', seats=[(-.02, .36, .44), (-.02, -.36, .44), (-.90, .36, .40), (-.90, 0, .40), (-.90, -.36, .40)],
    dash=(.62, .86), drive_y=.36, console=False, well=(.8, -1.4, .66), wipers=[(.50, .02, .975, .02), (-.02, -.46, .99, -.01)], plates=(0, .60), extra=[chrome_bumper(2.12, .86, .46, 1), chrome_bumper(-2.25, .86, .46, -1), exhaust([(-.50, .27)], .020)])
