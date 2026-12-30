"""Cupboards, drawers, an island, shelves and worktops."""
import math
from kit import *
from kit import _nodes

T = 18                                    # board thickness


def carcass(x0, x1, z0, z1, D, shelves=(), back=True, top='rails', mat='carcass', y0=0, base=True):
    """Boards with a grooved back, edging and shelf-pin holes."""
    box(x0, x0+T, y0, D, z0, z1, mat, .6, 1); box(x1-T, x1, y0, D, z0, z1, mat, .6, 1)
    if base: box(x0+T, x1-T, y0, D-2, z0, z0+T, mat, .6, 1)
    if back: box(x0+T-1, x1-T+1, D-24, D-16, z0, z1, mat, 0)
    if top == 'rails':
        box(x0+T, x1-T, y0, y0+90, z1-T, z1, mat, .6, 1); box(x0+T, x1-T, D-110, D-26, z1-T, z1, mat, .6, 1)
    elif top: box(x0+T, x1-T, y0, D-2, z1-T, z1, mat, .6, 1)
    for i, z in enumerate(shelves):
        with node(f'shelf-{i+1}' if f'shelf-{i+1}' not in _nodes else f'shelf-{i+1}-{len(_nodes)}', ((x0+x1)/2, D/2, z)): box(x0+T+1, x1-T-1, y0+24, D-26, z, z+T, mat, .8, 2)
        for x, s in ((x0+T, 1), (x1-T, -1)):
            for y in (y0+60, D-80): lathe([(0, 0), ((2.5, 0), .3), (2.5, 9), (0, 9)], 'steel-bright', at=(x if s > 0 else x-9, y, z-2.6), axis='x', n=12)
    for x, s in ((x0+T, 1), (x1-T, -1)):                       # rows of pin holes
        for y in (y0+37, D-60):
            for i in range(int((z1-z0-360)//64)): lathe([(0, 0), (2.5, 0)], 'black-gap', at=(x+s*.2, y, z0+180+i*64), axis='x', n=8) if s > 0 else lathe([(0, 0), (2.5, 0)], 'black-gap', at=(x-.2, y, z0+180+i*64), axis='x', n=8).flip()


def legs(xs, ys, h=150):
    for x in xs:
        for y in ys: lathe([(0, 0), ((29, 0), 3), ((29, 8), 2), ((17, 14), 3), ((15, h-24), 1), ((34, h-10), 6), ((34, h), 1), (0, h)], 'black-plastic', at=(x, y, 0), n=24)


def shaker(x0, x1, z0, z1, mat, y=-20, rail=78, t=20, glass=False, grain='z', bars=None):
    """Five-piece door: stiles run full height, rails between, panel set back in a groove with a small bead."""
    ya, yb = y, y+t
    box(x0, x0+rail, ya, yb, z0, z1, mat, 1.3, 3); box(x1-rail, x1, ya, yb, z0, z1, mat, 1.3, 3)
    g = .15
    box(x0+rail+g, x1-rail-g, ya, yb, z0, z0+rail, mat, 1.3, 3, grain='x'); box(x0+rail+g, x1-rail-g, ya, yb, z1-rail, z1, mat, 1.3, 3, grain='x')
    a, b, c, d = x0+rail, x1-rail, z0+rail, z1-rail
    if glass:
        box(a-4, b+4, y+8, y+12, c-4, d+4, 'glass', 0)
        nx, nz = bars or (2, 3)
        for i in range(1, nx): x = a+(b-a)*i/nx; box(x-11, x+11, ya+1, yb-1, c-.5, d+.5, mat, 2, 3)
        for i in range(1, nz): z = c+(d-c)*i/nz; box(a-.5, b+.5, ya+1.4, yb-1.4, z-11, z+11, mat, 2, 3, grain='x')
    else:
        box(a-3, b+3, y+7.5, y+14, c-3, d+3, mat, 0)
    # bead round the panel
    w = 5
    prof = [(0, 0), (w, 0), (w*.55, -w*.35), (w*.2, -w*.95), (0, -w*1.2)]
    ym = y+7.5
    ext([(a+p, ym+q) for p, q in prof], c, d, mat, b=0); ext([(b-p, ym+q) for p, q in prof], c, d, mat, b=0)
    ext([(ym+q, c+p) for p, q in prof], a, b, mat, axis='x', b=0, grain='x'); ext([(ym+q, d-p) for p, q in prof], a, b, mat, axis='x', b=0, grain='x')


def slab(x0, x1, z0, z1, mat, y=-20, t=20, grain='z'): box(x0, x1, y, y+t, z0, z1, mat, 1, 3, grain=grain)


def hinge(x, z, side):
    """Concealed sprung hinge; side is -1 for a left-hung door."""
    s = -side
    lathe([(0, 0), ((17.5, 0), .5), (17.5, 2), (0, 2)], 'nickel', at=(x+s*24, 0, z), axis='y', n=32)
    box(min(x+s*8, x+s*24), max(x+s*8, x+s*24), 2, 13, z-9, z+9, 'nickel', 2, 2); box(min(x+s*2, x+s*13), max(x+s*2, x+s*13), 6, 70, z-8, z+8, 'nickel', 2, 2)
    box(min(x+s*0, x+s*2), max(x+s*0, x+s*2), 34, 60, z-27, z+27, 'nickel', .5)


def cup_pull(x, z, y, mat='nickel', w=88):
    """Pressed half-moon pull with a flange."""
    R = []
    m = 22
    for f, dep in ((1, 0), (1, -6), (.97, -13), (.88, -19.5), (.72, -23.5), (.45, -26), (.2, -26.8), (0, -27)):
        R.append([(x+w/2*f*math.cos(math.pi*i/m), y+dep, z+26*f*math.sin(math.pi*i/m)) for i in range(m+1)])
    I = [[(p[0], p[1]+1.6 if k > 1 else p[1], p[2]) for p in r] for k, r in enumerate(R)]
    o = loft(R, mat, closed=False, cap=(False, False), smooth=70); c = o.clone().flip(); move(c, (0, 1.5, 0)); _nodes[__import__('kit')._cur]['objs'].append(c)
    P = [(w/2+6, -3), (w/2+6, 4)]+[((w/2+6)*math.cos(t), 4+28*math.sin(t)) for t in [math.pi*i/24 for i in range(1, 24)]]+[(-w/2-6, 4), (-w/2-6, -3)]
    ext([(x+p, z+q) for p, q in P], y-1.8, y, mat, axis='y', b=.6)
    for s in (-1, 1): lathe([(0, 0), ((2.6, 0), .2), ((2, -1.2), .4), (0, -1.4)], mat, at=(x+s*(w/2+1), y-1.8, z-.5 if 0 else z+1), axis='y', n=16)


def round_knob(x, z, y, mat='brass', r=16):
    lathe([(0, 1), ((r*.8, 1), 0), ((r*.8, -2), 1), ((r*.36, -4), 2), ((r*.34, -11), 3), ((r, -17), 4), ((r, -23), 4), ((r*.6, -26.5), 6), (0, -27)], mat, at=(x, y, z), axis='y', n=48)


def drawer(x0, x1, z0, z1, D, name, front, box_h=None, y=0):
    """Steel-sided drawer box on runners, with its front."""
    with node(name, ((x0+x1)/2, y, z0)):
        front()
        h = box_h or (z1-z0-60); a, b = x0+30, x1-30; zb = z0+22
        for s, x in ((1, a), (-1, b)): box(min(x, x+s*12), max(x, x+s*12), y+2, y+D-80, zb, zb+h, 'lacquer-grey', 2, 3)
        box(a+4, b-4, y+2, y+D-80, zb+6, zb+20, 'carcass', .5); box(a+4, b-4, y+D-96, y+D-80, zb+6, zb+h, 'carcass', .8)
    for x in (x0+22, x1-22): box(x-6, x+6, 8, D-70, z0+18, z0+44, 'zinc', 1.5)


def base_cupboard():
    W, D, z0, z1 = 500, 560, 150, 870; m = 'lacquer-navy'
    legs((-W/2+50, W/2-50), (108, D-60)); carcass(-W/2, W/2, z0, z1, D, (490,)); box(-W/2, W/2, 50, 68, 6, 148, m, .6)
    with node('door', (-W/2+2, -10, z0)):
        shaker(-W/2+2, W/2-2, z0+1, z1-3, m); round_knob(W/2-40, z1-80, -20)
    for z in (z0+100, z1-100): hinge(-W/2+T, z, -1)


def drawer_unit():
    W, D, z0, z1 = 600, 560, 150, 870; m = 'lacquer-green'
    legs((-W/2+50, W/2-50), (108, D-60)); carcass(-W/2, W/2, z0, z1, D); box(-W/2, W/2, 50, 68, 6, 148, m, .6)
    for i, (a, b) in enumerate(((151, 434), (438, 721), (725, 867))):
        def front(a=a, b=b):
            if b-a > 200: shaker(-W/2+2, W/2-2, a, b, m, rail=66)
            else: box(-W/2+2, W/2-2, -20, 0, a, b, m, 1.6, 3, grain='x')
            for x in (-150, 150): cup_pull(x, (a+b)/2-10 if b-a < 200 else b-40, -20)
        drawer(-W/2, W/2, a, b, D, f'drawer-{i+1}', front, box_h=(80 if b-a < 200 else 180))


def sink_unit():
    W, D, z0, z1 = 800, 560, 150, 870; m = 'lacquer-white'
    legs((-W/2+50, 0, W/2-50), (108, D-60)); carcass(-W/2, W/2, z0, z1, D, back=False, top=None); box(-W/2, W/2, 50, 68, 6, 148, m, .6)
    box(-W/2+T, W/2-T, 0, T, z1-150, z1, 'carcass', .6); box(-W/2+T, W/2-T, D-40, D-22, z1-150, z1, 'carcass', .6)
    box(-W/2+2, W/2-2, -20, 0, 727, z1-3, m, 1.6, 3, grain='x')
    for s in (-1, 1):
        with node('door-left' if s < 0 else 'door-right', (s*(W/2-2), -10, z0)):
            shaker(*sorted((s*(W/2-2), s*1.5)), z0+1, 723, m); bar_v(560, 690, s*38, -20, 6, 'nickel', 30, 16, 5)
        for z in (z0+90, 640): hinge(s*(W/2-T), z, s)
    # trap and pipes
    lathe([(0, 560), ((46, 560), 1), ((46, 566), 1), ((24, 580), 4), ((24, 700), 0), (0, 700)], 'white-plastic', at=(0, 280, 0), n=32) if 0 else None
    tube([(0, 280, 720), (0, 280, 520), (0, 330, 470), (0, 380, 520), (0, 420, 560), (0, 535, 560)], 20, 'white-plastic', bend=36, n=24)
    for z, y in ((640, 280), (560, 280)): lathe([(0, z), ((29, z), 2), ((29, z+26), 2), (0, z+26)], 'white-plastic', at=(0, y, 0), n=12)
    for x, c in ((-90, 'led'), (90, 'x')):
        tube([(x, 540, 168), (x, 520, 168), (x, 520, 420), (x*.4, 480, 700)], 7.5, 'copper-pipe', bend=30, n=16); lathe([(0, 380), ((13, 380), 2), ((13, 420), 2), (0, 420)], 'brass', at=(x, 520, 0), n=6)
        with node('valve-hot' if x < 0 else 'valve-cold', (x, 506, 400)): box(x-22, x+22, 498, 504, 394, 406, 'red-enamel' if x < 0 else 'blue-enamel', 2, 3); lathe([(0, 510), (5, 510), (5, 500), (0, 500)], 'brass', at=(x, 0, 400), axis='y', n=16)


def wall_cupboard():
    W, D, H = 800, 320, 720; m = 'lacquer-white'
    carcass(-W/2, W/2, 0, H, D, (235, 470), top='full')
    for s in (-1, 1):
        with node('door-left' if s < 0 else 'door-right', (s*(W/2-2), -10, 0)):
            shaker(*sorted((s*(W/2-2), s*1.5)), 0, H, m); bar_v(40, 170, s*38, -20, 6, 'nickel', 30, 16, 5)
        for z in (100, H-100): hinge(s*(W/2-T), z, s)


def glazed_cupboard():
    W, D, H = 600, 320, 900; m = 'lacquer-green'
    carcass(-W/2, W/2, 0, H, D, (300, 590), top='full', mat='oak')
    cor = [(0, 0), (0, 10), (6, 14), (10, 26), (24, 40), (32, 44), (32, 58), (0, 58)]
    P = lambda g: [(-W/2-g, D), (-W/2-g, -20-g), (W/2+g, -20-g), (W/2+g, D)]
    loft([[(*p, H+z) for p in P(g)] for g, z in ((-1, 0), (2, 0), (2, 8), (7, 12), (9, 22), (14, 32), (24, 41), (31, 45), (31, 58), (-2, 58))], m, uv='box', smooth=25)
    for s in (-1, 1):
        with node('door-left' if s < 0 else 'door-right', (s*(W/2-2), -10, 0)):
            shaker(*sorted((s*(W/2-2), s*1.5)), 0, H-2, m, rail=52, glass=True, bars=(1, 3)); round_knob(s*26, 120, -20, 'brass', 13)
        for z in (100, H-100): hinge(s*(W/2-T), z, s)
    lathe([(0, H-T-7), ((30, H-T-7), 1), (32, H-T), (0, H-T)], 'steel-bright', at=(0, 150, 0), n=40); lathe([(0, H-T-7.6), (25, H-T-7.6), (25, H-T-7), (0, H-T-7)], 'lamp', at=(0, 150, 0), n=32)


def larder():
    W, D, z0, z1 = 600, 580, 150, 2140; m = 'lacquer-navy'; mid = 868
    legs((-W/2+50, W/2-50), (108, D-60)); carcass(-W/2, W/2, z0, z1, D, (1180, 1480, 1780), top='full'); box(-W/2+T, W/2-T, 0, D-26, mid, mid+T, 'carcass', .8); box(-W/2, W/2, 50, 68, 6, 148, m, .6)
    for s in (-1, 1):
        with node('door-left' if s < 0 else 'door-right', (s*(W/2-2), -10, mid)):
            a = sorted((s*(W/2-2), s*1.5)); shaker(*a, mid+2, z1-2, m, rail=70); bar_v(mid+120, mid+330, s*34, -20, 6, 'brass', 32, 24, 5)
        for z in (mid+110, 1500, z1-110): hinge(s*(W/2-T), z, s)
    for i, (a, b) in enumerate(((151, 508), (512, 866))):
        def front(a=a, b=b): shaker(-W/2+2, W/2-2, a, b, m, rail=70); bar(-105, 105, b-35, -20, 6, 'brass', 32, 24, 5)
        drawer(-W/2, W/2, a, b, D, f'drawer-{i+1}', front, box_h=200)


def worktop(W, D, mat, t=40, name=None, z=0, grain='x', b=2.5, y=-20, cutouts=()):
    o = box(-W/2, W/2, y, y+D, z, z+t, mat, b, 4, grain=grain)
    if cutouts: cut(o, *cutouts); o.smooth = 52
    return o


def island():
    W, D, z0, z1 = 1500, 860, 100, 870; m = 'oak'
    box(-W/2+60, W/2-60, 50, D-110, 0, z0, 'dark-plastic', 1)
    for a, b in ((-W/2+20, -250), (-250, 250), (250, W/2-20)): carcass(a, b, z0, z1, 560, (460,) if a != -250 else (), top='rails')
    for s in (-1, 1): box(*sorted((s*(W/2-20), s*(W/2))), -20, D-60, 0, z1, m, 1.2, 2)
    box(-W/2+20, W/2-20, 560, 580, z0, z1, m, .8, grain='z')
    for s in (-1, 1):
        a, b = sorted((s*(W/2-22), s*252))
        with node('door-left' if s < 0 else 'door-right', (s*(W/2-22), -10, z0)):
            slab(a, b, z0+2, z1-4, m); bar_v(560, 800, s*285, -20, 5, 'black-metal', 30, 30, 4.5)
        for z in (z0+100, z1-100): hinge(s*(W/2-20-T), z, s)
    for i, (a, b) in enumerate(((102, 390), (394, 682), (686, 866))):
        def front(a=a, b=b): slab(-248, 248, a, b, m, grain='x'); bar(-120, 120, b-38, -20, 5, 'black-metal', 30, 30, 4.5)
        drawer(-250, 250, a, b, 560, f'drawer-{i+1}', front, box_h=110 if b-a < 200 else 180)
    box(-W/2-20, W/2+20, -45, D, z1, z1+30, 'marble', 2, 4, grain='x')


def oak_worktop():
    worktop(2000, 620, 'butcher-block', 40, y=0, b=3)


def marble_worktop():
    W, D = 2000, 620
    worktop(W, D, 'marble', 30, y=0, b=2, cutouts=[ext(rr(500, 400, 34, 10, -350, 300), -9, 60, 'black-gap', b=0), lathe([(0, -9), (17.5, -9), (17.5, 60), (0, 60)], 'black-gap', at=(-350, 555, 0), n=40)])
    with node('upstand', (0, D-20, 30)): box(-W/2, W/2, D-20, D, 30.2, 130, 'marble', 2, 3, grain='x')


def granite_worktop():
    W, D = 2000, 620
    worktop(W, D, 'granite', 30, y=0, b=5, cutouts=[ext(rr(560, 490, 8, 6, 380, 310), -9, 60, 'black-gap', b=0)])
    with node('upstand', (0, D-20, 30)): box(-W/2, W/2, D-20, D, 30.2, 130, 'granite', 2, 3, grain='x')


def oak_shelf():
    W, D = 1000, 240
    box(-W/2, W/2, -D/2, D/2, 200, 234, 'oak', 2.5, 4, grain='x')
    for x in (-340, 340):
        box(x-16, x+16, D/2-6, D/2, 0, 200, 'black-metal', 1, 2); box(x-16, x+16, -D/2+24, D/2-2, 194, 200, 'black-metal', 1, 2)
        tube([(x, D/2-4, 30), (x, D/2-60, 60), (x, -D/2+60, 160), (x, -D/2+44, 196)], 1, 'black-metal', bend=70, nb=10, sect=[(-3, -14), (3, -14), (3, 14), (-3, 14)], b=.8)
        for z in (24, 172): lathe([(0, 0), ((6, 0), .5), ((5, -2.4), 1), (0, -3)], 'steel-dark', at=(x, D/2-6, z), axis='y', n=20)
    for i in range(6):
        x = -300+i*120; tube([(x, -60, 195), (x, -60, 170), (x, -74, 156), (x, -88, 170), (x, -88, 178)], 2.6, 'brass', bend=13, n=12); lathe([(0, 197), ((8, 197), 1), (8, 200), (0, 200)], 'brass', at=(x, -60, 0), n=20)


MODELS = {
    'base-cupboard': (base_cupboard, 'Navy base cupboard', 'cupboard cabinet base shaker navy door'),
    'drawer-unit': (drawer_unit, 'Green pan-drawer unit', 'drawers cabinet base shaker green'),
    'sink-unit': (sink_unit, 'White sink cupboard with plumbing', 'cupboard cabinet sink double door pipes'),
    'wall-cupboard': (wall_cupboard, 'White wall cupboard', 'cupboard cabinet wall shaker white'),
    'glazed-cupboard': (glazed_cupboard, 'Glazed wall cupboard', 'cupboard cabinet wall glass oak green'),
    'larder-cupboard': (larder, 'Tall larder cupboard', 'cupboard cabinet larder pantry tall navy'),
    'kitchen-island': (island, 'Oak island with marble top', 'island cabinet oak marble drawers'),
    'oak-worktop': (oak_worktop, 'Oak block worktop', 'worktop countertop oak butcher block'),
    'marble-worktop': (marble_worktop, 'Marble worktop with sink cut-out', 'worktop countertop marble white stone'),
    'granite-worktop': (granite_worktop, 'Granite worktop with hob cut-out', 'worktop countertop granite black stone'),
    'oak-shelf': (oak_shelf, 'Oak shelf with iron brackets', 'shelf oak bracket hooks'),
}
