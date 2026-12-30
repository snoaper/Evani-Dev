"""Vans and minibuses: one tall shell from nose to rear doors, drawn from a few lengths."""
from car_designs import CARS, bar, checks, paint, split
from surf import facing, outline, pad, smooth, spline
from car import BACK, SIDE, UP, sym


def van(tail, rear, roof, windows=(), **over):
    """Tail and rear axle position, roof height, and extra side windows as (front x, rear x)."""
    base, belt = .25, 1.14
    T = lambda z: (z - base) / (roof - .105 - base)
    slope = lambda z: 1.92 - (z - 1.17) * 1.03
    top = max(roof - .13, 1.86)
    s = dict(
        axles=(1.62, rear), tyre=(.345, .213, .225), rim=(8, 'other', 'steelrim', .045), arch=.034, flare=.012, half=.965, belt=belt, roof=roof, floor=.32, seat_up=.32, limit=97500,
        low=dict(front=spline([(0, 2.40), (T(.45), 2.48), (T(.70), 2.50), (T(.90), 2.46), (T(1.0), 2.35), (T(1.10), 2.12), (T(1.17), 1.92), (T(1.27), slope(1.27)), (T(1.56), slope(1.56)), (T(1.80), slope(1.80) + .02), (1, slope(1.80) - (roof - 1.9) * .55 - .08)]),
                 rear=spline([(0, tail + .06), (T(.5), tail), (T(1.0), tail + .02), (1, tail + .10)]),
                 width=spline([(0, .90), (T(.40), .935), (T(.75), .955), (T(1.0), .962), (T(1.12), .958), (T(1.8), .885), (1, .885 - (roof - 1.9) * .10)]),
                 top=spline([(1.3, roof - .06), (.9, roof - .015), (0, roof), (tail, roof - .02)]), base=spline([(2.4, .29), (1.9, .25), (tail + .6, .25), (tail, .36)]),
                 plan=spline([(2.55, .955), (1.9, .985), (1.1, 1), (tail + .5, 1), (tail, .985)]),
                 corner=(.52, .16), power=(2.5, 4.2), fillet=.07, crown=.035, rows=58, cols=(24, 70, 12), cap=7),
        cab=None, side_glass=[[(1.47, 1.165, .03), (1.36, 1.31, .15), (.93, 1.765, .12), (.54, 1.785, .04), (.50, 1.165, .04)][::-1], *[[(a, 1.20, .07), (a, 1.77, .07), (b, 1.77, .07), (b, 1.20, .07)] for a, b in windows]],
        side_pane='glass', glass_frame='gloss', pillars=[], screen=[(.80, 1.205, .07), (.68, 1.815, .09), (0, 1.83, .6)], rear_glass=None,
        head=[(35, [(.42, .735, .03), (.80, .720, .05), (1.05, .900, .04), (.92, .960, .10), (.46, .850, .04)])],
        tail=[(172, [(-.965, .78, .02), (-.865, .78, .02), (-.865, 1.17, .02), (-.965, 1.17, .02)])], projectors=[(.64, .815, .042)],
        grilles=[([(.43, .690, .03), (.47, .84, .03), (.40, .87, .03)], .040), ([(.52, .36, .03), (.58, .52, .04)], .040)], ducts=[], bar_r=.006,
        doors=[[(1.20, .35, .06), (1.21, .66, .15), (1.32, .82, .15), (1.53, .98, .10), (1.53, 1.15, .05), (.96, 1.82, .10), (.43, 1.85, .04), (.43, .35, .05)],
               [(.42, .35, .05), (.42, 1.85, .05), (-.62, 1.85, .05), (-.62, .35, .05)]], door_names=['door_front', 'door_slide'], hinges=[(1.45, .9), (.42, .9)],
        seams=[(outline(sym([(2.34, 0, .1), (2.31, .5, .2), (2.16, .76, .12), (1.76, .84, .04), (1.92, .5, .3), (2.01, 0, .8)], 1), (0, 1)), facing(2, 1, .2), ('paint',)),
               (outline(sym([(.80, .47, .04), (.79, top, .07)]), (1, 2)), BACK, ('paint', 'gloss', 'glass')), split(.47, top)],
        zones=[(outline([(1.99, 0), (1.99, .56, .03), (3, .56), (3, 0)], (0, 2), .02), 'trim', lambda n, p: True), (outline([(tail + .14, 0), (tail + .14, .46, .02), (-9, .46), (-9, 0)], (0, 2), .02), 'trim', lambda n, p: True),
               (outline([(1.17, .57), (1.17, .665), (tail + .19, .665), (tail + .19, .57)], (0, 2), .01), 'trim', SIDE),
               (lambda v, f=outline(sym([(2.04, 0, .8), (1.95, .5, .3), (1.80, .84, .03), (1.4, .84)], 1), (0, 1)): max(f(v), v[2] - 1.20), 'trim', UP)],
        handles=[(.60, 1.02), (.28, 1.02)], handle_mat='trim', mirror=(1.28, 1.205), mirror_mat='trim', seats=[(.72, .46, .66), (.72, -.46, .66), (.72, -.08, .60)],
        dash=(1.60, 1.10), drive_y=.46, console=False, well=(1.35, tail + .22, .80), wipers=[(.66, .02, 1.225, .03), (.04, -.60, 1.25, -.015)], plates=(.60, .56),
        colours=paint(.74, .74, .73, .4, .0), half_extra=bulkhead(.32, .84, 1.80) if not windows else None, extra=[handle(tail)])
    return {**s, **over}


def bulkhead(x, w, z):
    def f(m, *_):
        m.grid([[(x, 0, .34), (x, w, .34)], [(x, 0, 1.1), (x, w, 1.1)], [(x, 0, z), (x, w - .06, z)]], 'lining', flip=True)
        m.grid([[(x - .01, 0, .34), (x - .01, w, .34)], [(x - .01, 0, 1.1), (x - .01, w, 1.1)], [(x - .01, 0, z), (x - .01, w - .06, z)]], 'lining')
    return f


def handle(tail):
    """Hinges and handle on the rear doors."""
    def f(m, ends, side, top):
        for s in (-1, 1):
            for z in (.72, 1.12, 1.60):
                x = ends[1](s * .81, z, tail)
                m.join(pad((.03, .07, .05), .008, 'trim'), at=(x - .004, s * .81, z))
        x = ends[1](-.08, 1.0, tail)
        m.join(pad((.03, .15, .045), .010, 'trim'), at=(x - .010, -.10, 1.0))
        m.join(pad((.035, .62, .05), .012, 'redlens'), at=(ends[1](.06, top(tail + .1, .3) - .10, tail) + .004, 0, top(tail + .1, .3) - .075))
    return f


def benches(rows, y=(-.62, -.20, .36, .74), z=.32, high=.60):
    return [(x, q * .86, high) for x in rows for q in y]


def poptop(x0, x1, w=.70):
    """Camper roof standing open, with canvas sides."""
    def f(m, ends, side, top):
        n, lo, hi = 24, [], []
        for i in range(n + 1):
            x = x0 + (x1 - x0) * i / n
            z = top(x, 0)
            rise = .05 + .42 * (1 - i / n)
            fold = .016 * (i % 2)
            lo.append((x, w - .03 - fold, z - .03))
            hi.append((x, w - .03 - fold, z + rise))
        for s in (1, -1):
            m.grid([[(x, s * y, z) for x, y, z in lo], [(x, s * y, z) for x, y, z in hi]], 'canvas', flip=s > 0)
            m.grid([[(x, s * (y - .004), z) for x, y, z in lo], [(x, s * (y - .004), z) for x, y, z in hi]], 'canvas', flip=s < 0)
        k = [(lo[0][0], w - .03 - 2 * (w - .03) * i / 30, 0) for i in range(31)]
        for f_ in (True, False):
            m.grid([[(x + .014 * (i % 2), y, lo[0][2]) for i, (x, y, _) in enumerate(k)], [(x + .014 * (i % 2), y, hi[0][2]) for i, (x, y, _) in enumerate(k)]], 'canvas', flip=f_)
        lid = pad((x0 - x1 + .10, 2 * w + .06, .10), .05, 'paint', n=8)
        a, c = (hi[-1][2] - hi[0][2]) / (x0 - x1), ((x0 + x1) / 2, (hi[0][2] + hi[-1][2]) / 2 + .03)
        lid.v = [(x + c[0], y, z + c[1] - a * x) for x, y, z in lid.v]
        m.join(lid)
    return f


BLOCKS = checks(.87, .15, .42, 1.25, -2.92, 'green2', 'yellow2', 2)

CARS.update({
    'panel-van': van(-2.45, -1.52, 1.98, title='Panel van', tags=['van', 'delivery', 'work', 'panel']),
    'parcel-van': van(-2.95, -1.92, 2.38, title='High-roof parcel van', tags=['van', 'delivery', 'parcel', 'high-roof', 'courier'], colours=paint(.045, .075, .16, .4, .1)),
    'camper-van': van(-2.45, -1.52, 1.98, [(.32, -.52), (-.76, -2.18)], title='Camper van', tags=['van', 'camper', 'holiday', 'pop-top', 'motorhome'],
                      colours={**paint(.66, .60, .47, .4, 0), 'lower': ((.10, .24, .22), .36, .1, dict(coat=1))}, paints=('lower',), rim=(5, 'other', 'chromerim', .03),
                      rear_glass=[(.66, 1.20, .07), (.62, 1.76, .08)], zones=None, extra=[poptop(.62, -1.90)], seats=[(.72, .46, .66), (.72, -.46, .66), (-1.45, .40, .56), (-1.45, 0, .56), (-1.45, -.40, .56)]),
    'minibus': van(-2.95, -1.92, 2.22, [(.32, -.52), (-.72, -1.62), (-1.76, -2.72)], title='Minibus', tags=['van', 'minibus', 'bus', 'passenger', 'shuttle'], colours=paint(.36, .37, .38, .36, .7),
                   rear_glass=[(.66, 1.20, .07), (.60, 1.90, .08)], seats=[(.72, .46, .66), (.72, -.46, .66), *benches((-.35, -1.20, -2.10))]),
})
A = van(-2.95, -1.92, 2.42)
CARS['ambulance'] = {**A, 'title': 'Ambulance', 'tags': ['van', 'ambulance', 'emergency', 'medical'], 'paints': ('green2', 'yellow2'),
                     'colours': {**paint(.78, .74, .12, .4, 0), 'green2': ((.005, .16, .06), .4, 0, dict(coat=.6)), 'yellow2': ((.80, .86, .05), .4, 0, dict(coat=.6))},
                     'zones': [*A['zones'], *BLOCKS], 'extra': [*A['extra'], bar(.55, .62), bar(-2.62, .62)]}
B = van(-2.45, -1.52, 1.98)
CARS['camper-van']['zones'] = [*B['zones'][:2], B['zones'][3], (lambda v: v[2] - 1.08 + .115 * smooth(1.35, 2.2, v[0]), 'lower', None)]

# Side pressings: a tall hollow where there are no windows, a low one along every van
for id_, back_, high_, blind_ in (('panel-van', -2.45, 1.98, 1), ('parcel-van', -2.95, 2.38, 1), ('ambulance', -2.95, 2.42, 1), ('camper-van', -2.45, 1.98, 0), ('minibus', -2.95, 2.22, 0)):
    CARS[id_]['press'] = [(-.52, .34, .72, 1.06, .010), (back_ + .30, -.72, .92, 1.10, .008)] + ([(-.54, .34, 1.17, 1.76, .014), (back_ + .26, -.72, 1.17, 1.76, .014)] if blind_ else [])
