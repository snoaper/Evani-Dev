"""Sanitary ware, showers, taps and mirrors."""
from forge import *


def tap(loc, h=.12, reach=.12, r=.021, mat=None, part='lever', yaw=0):
    """Single-lever mixer facing the front, with aerator and a lever that turns."""
    ch = mat or metal()
    n0 = len(S['objs'])
    lathe([(r*1.28, 0), (r*1.28, .004), (r*1.05, .007), (r, .012), (r, h), (r*.97, h+.002)], ch, r=.0015, cap0=True, cap1=True)
    a = h*.72
    C = [(0, -r*.5, a), (0, -reach*.45, a+.012), (0, -reach*.85, a+.006), (0, -reach, a-.012), (0, -reach-.002, a-.024)]
    tube(C, [r*.68, r*.62, r*.58, r*.56, r*.56], ch, seg=32, cr=7)
    lathe([(r*.5, 0), (r*.5, -.004), (r*.36, -.004), (r*.34, -.001), (.0005, -.001)], metal(rough=.4, c='#9a9c9d'), seg=32, loc=(0, -reach-.002, a-.024))
    lathe([(r*.96, h+.0035), (r, h+.005), (r, h+.02), (r*.9, h+.027), (r*.5, h+.03), (.0005, h+.0305)], ch, r=.004, part=part, cap0=True)
    prism(rrect(.015, .075, .007, cy=-.03), .0055, ch, b=.0024, seg=4, part=part, loc=(0, -.012, h+.031), rot=(-9, 0, 0))
    cyl(.0028, .001, plain('mark', '#b03028', .4), seg=20, b=0, axis='y', loc=(0, -r-.0002, h+.012), part=part)
    M = Matrix.Translation(loc)@Matrix.Rotation(math.radians(yaw), 4, 'Z')
    for o in S['objs'][n0:]:
        o.matrix_world = M@o.matrix_world
    pivot(part, (loc[0], loc[1], loc[2]+h))


def waste(loc, r=.032, plug=True):
    ch = metal()
    lathe([(r, -.004), (r, .0015), (r*.93, .0028), (r*.72, .001), (r*.66, -.008)], ch, r=.0012, loc=loc)
    if plug:
        lathe([(r*.6, .0005), (r*.6, .0045), (r*.5, .006), (.0005, .0066)], ch, r=.0012, loc=loc)
        cyl(r*.7, .002, plain('shadow', '#050505', .6), loc=(loc[0], loc[1], loc[2]-.003), b=0)


def overflow(loc, rot, r=.012):
    lathe([(r*1.35, 0), (r*1.35, .002), (r*1.2, .003), (r, .002), (r*.95, -.004)], metal(), r=.0008, seg=40, loc=loc, rot=rot)
    cyl(r*.97, .001, plain('shadow', '#050505', .6), loc=loc, rot=rot, b=0)


def toilet():
    c, ch = ceramic(), metal()
    seat = plastic('#f4f4f1', .14)
    # pan: foot, waist, bowl, rim, and down into the bowl
    R = [(0, 0, -.02, .112, .235, 3.2, .20), (.02, 0, -.02, .108, .232, 3.2, .195), (.10, 0, -.02, .098, .225, 3, .185), (.20, 0, -.03, .112, .23, 2.7, .215),
         (.29, 0, -.045, .150, .235, 2.4, .265), (.355, 0, -.05, .176, .235, 2.3, .292), (.385, 0, -.05, .182, .235, 2.3, .298), (.397, 0, -.05, .180, .232, 2.3, .296),
         (.401, 0, -.05, .172, .224, 2.3, .288), (.401, 0, -.06, .140, .175, 2.2, .245), (.396, 0, -.06, .130, .165, 2.2, .235), (.375, 0, -.06, .132, .168, 2.2, .238),
         (.33, 0, -.055, .122, .152, 2.1, .215), (.27, 0, -.04, .095, .12, 2, .165), (.21, 0, -.015, .062, .085, 2, .1), (.17, 0, 0, .05, .065, 2, .07), (.12, 0, .02, .04, .05, 2, .05), (.10, 0, .02, .02, .02, 2, .02)]
    loft(R, c, seg=96, smooth=5, cap0=True, cap1=True)
    # shelf that carries the cistern
    prism(rrect(.35, .2, .05, cy=.235), .05, c, b=.012, seg=5, loc=(0, 0, .377))
    loft([(.12, 0, .2, .085, .115, 4), (.2, 0, .2, .09, .12, 4), (.3, 0, .21, .12, .12, 4), (.37, 0, .22, .165, .115, 4)], c, smooth=5)
    # water
    loft([(.186, 0, -.004, .052, .07, 2, .08), (.1861, 0, -.004, .001, .001)], plain('water', '#dfeef0', .0, trans=1., ior=1.33), seg=48)
    # cistern and lid
    loft([(.402, 0, .245, .178, .078, 6), (.41, 0, .245, .183, .083, 6), (.6, 0, .245, .19, .088, 6), (.765, 0, .245, .194, .09, 6), (.77, 0, .245, .19, .086, 6)], c, seg=96, smooth=4, cap0=True, cap1=True)
    loft([(.7705, 0, .243, .192, .088, 6), (.7715, 0, .243, .2, .097, 6), (.776, 0, .243, .203, .1, 6), (.795, 0, .243, .203, .1, 6), (.803, 0, .243, .2, .097, 6), (.807, 0, .243, .19, .088, 6), (.8085, 0, .243, .12, .05, 4), (.809, 0, .243, .02, .01)], c, seg=96, smooth=3, cap0=True, cap1=True)
    # dual flush button
    lathe([(.031, 0), (.031, .004), (.0285, .0055), (.0275, .004), (.0275, -.002)], ch, r=.0008, n=3, loc=(0, .243, .8085))
    for s in (1, -1):
        w = 1.2 if s > 0 else .8
        pts = [(.0265*cos(a), .0265*sin(a)) for a in np.linspace(-pi/2+.03, pi/2-.03, 24)]
        prism([(s*(x+.0006), y) for x, y in pts], .006, ch, b=.0012, loc=(0, .243, .811), part='flush-'+('full' if s > 0 else 'half'))
    # seat ring and lid
    def ring(z0, th, rxo, ryo, ryfo, rxi, ryi, ryfi, m, part, n=2.3):
        cy = -.05
        prof = [(z0, rxo-.006, rxi+.004), (z0+.004, rxo, rxi), (z0+th*.55, rxo, rxi), (z0+th*.9, rxo-.006, rxi+.006), (z0+th, rxo-.018, rxi+.016)]
        rows = []
        seg = 96
        outer = [(z, ro) for z, ro, _ in prof]
        inner = [(z, ri) for z, _, ri in prof][::-1]
        for z, r in outer:
            k = r-rxo
            rows.append([(*(np.array(se(2*pi*i/seg-pi/2, rxo+k, ryo+k, n, ryfo+k))+(0, cy)), z) for i in range(seg)])
        for z, r in inner:
            k = r-rxi
            rows.append([(*(np.array(se(2*pi*i/seg-pi/2, rxi+k, ryi+k, 2.2, ryfi+k))+(0, cy)), z) for i in range(seg)])
        return grid(rows, m, wrapu=True, wrapv=True, part=part, angle=60)
    ring(.4045, .017, .183, .19, .3, .118, .13, .215, seat, 'seat')
    L = [(.4235, 0, -.05, .178, .185, 2.3, .295), (.4245, 0, -.05, .185, .192, 2.3, .302), (.432, 0, -.05, .186, .193, 2.3, .303), (.4365, 0, -.05, .181, .188, 2.3, .298), (.439, 0, -.05, .165, .172, 2.3, .28), (.4415, 0, -.05, .1, .11, 2.2, .18), (.442, 0, -.05, .01, .01, 2, .01)]
    loft(L, seat, seg=96, smooth=3, cap0=True, cap1=True, part='lid')
    for x in (-.075, .075):
        cyl(.0085, .036, ch, axis='x', loc=(x, .152, .425), part='body')
        lathe([(.016, .402), (.016, .407), (.009, .41), (.0085, .422)], ch, seg=32, r=.0015, loc=(x, .152, 0))
        for y in (.06,):
            lathe([(.011, 0), (.011, .004), (.007, .008), (.0005, .0095)], plastic('#f4f4f1', .2), seg=24, r=.002, loc=(x*1.55, -.01, .03), rot=(0, 78 if x > 0 else -78, 0))
    pivot('seat', (0, .152, .425))
    pivot('lid', (0, .152, .425))
    # inlet pipe and valve
    tube([(-.13, .27, .43), (-.13, .27, .36), (-.15, .29, .25), (-.17, .33, .17)], .0065, metal(brush=(1, 1, .02), rough=.25), cr=8)
    cyl(.012, .025, ch, seg=6, loc=(-.13, .27, .398), b=.001)
    return 'Close-coupled toilet', 'toilet wc loo lavatory cistern seat bathroom fixture', {}


def bidet():
    c = ceramic()
    R = [(0, 0, 0, .118, .235, 3, .20), (.02, 0, 0, .112, .232, 3, .195), (.10, 0, 0, .105, .23, 3, .185), (.22, 0, 0, .125, .235, 2.7, .23), (.32, 0, 0, .165, .24, 2.5, .285),
         (.375, 0, 0, .18, .245, 2.5, .30), (.392, 0, 0, .18, .245, 2.5, .30), (.4, 0, 0, .172, .238, 2.5, .292), (.4005, 0, 0, .15, .21, 2.5, .27), (.4, 0, -.035, .138, .135, 2.3, .222),
         (.392, 0, -.035, .131, .128, 2.3, .215), (.35, 0, -.035, .12, .118, 2.2, .2), (.29, 0, -.03, .085, .085, 2.1, .14), (.262, 0, -.02, .045, .045, 2, .06), (.257, 0, -.015, .02, .02), (.2565, 0, -.015, .002, .002)]
    loft(R, c, seg=96, smooth=5, cap0=True, cap1=True)
    tap((0, .175, .399), .075, .085, .019)
    waste((0, -.017, .2585), .03)
    overflow((0, .083, .355), (75, 0, 0), .009)
    tube([(-.05, .2, .02), (-.05, .26, .05), (-.05, .28, .15)], .006, metal(brush=(1, 1, .02), rough=.25), cr=8)
    return 'Bidet', 'bidet bathroom fixture mixer tap', {}


def pedestal_basin():
    c = ceramic()
    R = [(.66, 0, .1, .07, .09, 3, .08), (.70, 0, .06, .15, .15, 2.8, .16), (.76, 0, .0, .24, .215, 2.8, .235), (.82, 0, 0, .283, .228, 2.9, .262), (.85, 0, 0, .29, .23, 3, .268), (.862, 0, 0, .288, .229, 3, .266),
         (.869, 0, 0, .278, .222, 3, .256), (.87, 0, 0, .262, .21, 3, .242), (.866, 0, -.045, .23, .15, 2.5, .185), (.862, 0, -.045, .22, .142, 2.5, .176), (.845, 0, -.045, .21, .134, 2.4, .167), (.80, 0, -.045, .182, .115, 2.3, .142),
         (.755, 0, -.045, .12, .08, 2.2, .09), (.738, 0, -.045, .05, .04, 2, .04), (.7355, 0, -.045, .02, .02), (.735, 0, -.045, .002, .002)]
    loft(R, c, seg=96, smooth=5, cap0=True, cap1=True)
    loft([(0, 0, .07, .105, .105, 3.4, .115), (.02, 0, .07, .102, .102, 3.4, .112), (.06, 0, .07, .088, .09, 3, .096), (.3, 0, .07, .073, .08, 2.7, .08), (.55, 0, .07, .076, .085, 2.7, .085), (.67, 0, .07, .092, .1, 2.7, .10), (.72, 0, .07, .11, .11, 2.7, .115)], c, seg=80, smooth=6, cap0=True, cap1=True)
    tap((0, .155, .868), .105, .125)
    waste((0, -.045, .738))
    overflow((0, .073, .82), (72, 0, 0), .0095)
    return 'Pedestal basin', 'basin sink washbasin pedestal tap bathroom fixture', {}


def basin_mixer_tap():
    ch = metal()
    n = len(S['objs'])
    tap((0, 0, 0), .15, .135, .0235)
    lathe([(.03, 0), (.03, .0015), (.028, .003)], rubber(), r=.0004)
    # pop-up rod behind the body
    cyl(.0022, .085, ch, loc=(0, .034, .045), seg=20)
    ball(.0055, ch, loc=(0, .034, .09), scale=(1, 1, .8))
    lathe([(.005, 0), (.005, .003), (.003, .005)], ch, loc=(0, .034, 0), seg=24, r=.0006)
    return 'Basin mixer tap', 'tap faucet mixer basin chrome lever bathroom', {}


def bowl_basin():
    c = ceramic('#e9e6df')
    out = [(.055, 0), (.075, 0), (.085, .004), (.13, .035), (.178, .09), (.2, .132), (.2035, .142), (.2015, .146), (.198, .144), (.19, .128), (.165, .084), (.12, .038), (.07, .0175), (.03, .0145), (.0005, .0142)]
    o = lathe([(p[0], p[1]) for p in catmull(out, 5)], c, seg=112, cap0=True, sq=lambda a: 1/((abs(cos(a))/1.18)**2.3+abs(sin(a))**2.3)**(1/2.3))
    waste((0, 0, .0165), .031)
    return 'Countertop bowl basin', 'basin sink vessel bowl countertop bathroom fixture', {}


def drawer_front(w, h, loc, mat, part, bar):
    o = box(w, .019, h, mat, b=.0012, loc=loc, part=part)
    x, y, z = loc
    for s in (-1, 1):
        cyl(.0045, .026, bar, axis='y', loc=(x+s*.085, y-.0215, z+h*.27), part=part, seg=24)
    cyl(.0055, .21, bar, axis='x', loc=(x, y-.036, z+h*.27), part=part, seg=32)
    return o


def vanity_unit():
    w = wood('oak', rot=90, rough=.42)
    side, c = wood('oak', rough=.42), ceramic()
    bar = metal('#2a2a2b', .38, brush=(.03, 1, 1))
    W, D, z0, H = .80, .455, .28, .52
    for s in (-1, 1):
        box(.018, D, H, side, b=.0008, loc=(s*(W/2-.009), 0, z0+H/2))
    box(W-.037, D-.002, .018, w, b=.0006, loc=(0, 0, z0+.009))
    box(W-.037, .012, H-.02, side, b=.0006, loc=(0, D/2-.012, z0+H/2))
    box(W-.037, .018, .05, w, b=.0006, loc=(0, -D/2+.012, z0+H-.026))
    for i, z in enumerate((z0+.128, z0+.379)):
        part = f'drawer-{i+1}'
        drawer_front(W-.004, .2475, (0, -D/2-.0115, z), w, part, bar)
        for s in (-1, 1):
            box(.012, D-.06, .13, plastic('#8d9092', .4), loc=(s*(W/2-.034), .008, z-.03), part=part, b=.001)
        box(W-.08, D-.06, .01, side, loc=(0, .008, z-.09), part=part, b=.001)
        pivot(part, (0, -D/2, z))
    # black steel legs
    leg = metal('#2a2a2b', .42)
    for s in (-1, 1):
        for y in (-.18, .18):
            box(.025, .025, z0-.004, leg, b=.0015, loc=(s*.36, y, z0/2+.002))
            cyl(.014, .005, rubber(), loc=(s*.36, y, .0025))
        box(.02, .335, .02, leg, b=.001, loc=(s*.36, 0, .07))
    # one-piece ceramic top with a moulded bowl
    zt = z0+H+.001
    top = [(zt, 0, 0, .403, .234, 24), (zt+.002, 0, 0, .406, .237, 24), (zt+.02, 0, 0, .407, .238, 24), (zt+.026, 0, 0, .405, .236, 24), (zt+.0285, 0, 0, .398, .229, 20), (zt+.0285, 0, -.01, .39, .22, 18),
           (zt+.028, 0, -.035, .275, .15, 5), (zt+.025, 0, -.035, .266, .141, 5), (zt+.012, 0, -.035, .26, .135, 5), (zt-.045, 0, -.035, .235, .118, 4.5), (zt-.075, 0, -.03, .19, .088, 4), (zt-.086, 0, -.02, .1, .045, 3), (zt-.089, 0, -.015, .03, .03), (zt-.09, 0, -.015, .001, .001)]
    loft(top, c, seg=160, smooth=4, cap0=True, cap1=True)
    tap((0, .165, zt+.027), .115, .14)
    waste((0, -.015, zt-.087))
    overflow((0, .098, zt-.005), (80, 0, 0), .01)
    return 'Oak vanity unit', 'vanity unit basin sink cabinet drawers oak tap bathroom furniture', {}


def freestanding_bath():
    c = ceramic('#f3f2ee')
    R = [(0, 0, 0, .56, .24, 2.6), (.012, 0, 0, .575, .252, 2.6), (.1, 0, 0, .62, .285, 2.6), (.35, 0, 0, .735, .338, 2.6), (.52, 0, 0, .815, .362, 2.6), (.575, 0, 0, .842, .373, 2.6), (.584, 0, 0, .846, .376, 2.6), (.59, 0, 0, .845, .375, 2.6),
         (.594, 0, 0, .838, .368, 2.6), (.592, 0, 0, .829, .359, 2.6), (.575, 0, 0, .82, .35, 2.6), (.5, 0, 0, .785, .334, 2.6), (.33, 0, 0, .695, .305, 2.6), (.2, 0, 0, .6, .265, 2.7), (.15, 0, 0, .5, .21, 2.7), (.135, 0, 0, .35, .13, 2.5), (.132, 0, 0, .05, .04, 2), (.1318, 0, 0, .002, .002)]
    loft(R, c, seg=160, smooth=5, cap0=True, cap1=True)
    waste((0, 0, .134), .034)
    overflow((0, .3375, .5), (78, 0, 0), .017)
    # floor-standing filler behind the bath
    ch, x, y = metal(), .32, .47
    lathe([(.05, 0), (.05, .006), (.045, .01), (.0185, .012), (.0175, .02), (.0175, .93)], ch, r=.002, loc=(x, y, 0), cap0=True, cap1=True)
    tube([(x, y, .86), (x, y, 1.0), (x, y-.21, 1.0), (x, y-.21, .955)], .0145, ch, fil=.05, n=14, seg=28)
    cyl(.0165, .02, ch, loc=(x, y-.21, .95))
    box(.075, .042, .06, ch, b=.006, seg=5, loc=(x, y-.004, .83))
    cyl(.018, .05, ch, axis='y', loc=(x-.018, y-.045, .83), part='lever')
    box(.007, .012, .07, ch, b=.003, loc=(x-.018, y-.062, .858), part='lever')
    pivot('lever', (x-.018, y-.045, .83))
    # hand shower and hose
    tube([(x+.03, y-.03, .94), (x+.03, y-.037, .75)], [.0115, .01], ch, seg=24)
    cyl(.022, .02, ch, axis='y', loc=(x+.03, y-.03, .945))
    tube([(x+.02, y-.02, .79), (x+.09, y-.02, .55), (x+.1, y-.02, .32), (x+.065, y-.025, .2), (x+.035, y-.03, .33), (x+.03, y-.036, .75)], .0062, metal(rough=.22, brush=(.02, .02, 1)), cr=14, seg=14)
    return 'Freestanding bath', 'bath bathtub tub freestanding filler tap shower bathroom fixture', {}


def clawfoot_bath():
    out, inn, br = enamel('#2f3d3a', .26), ceramic('#f4f3ef'), metal('#cbb07a', .19, spots=.8)
    z0 = .13
    lift = lambda x, y, z: (x, y, z+max(0, (z-z0-.12)/.38)*(.0 if x > 0 else (min(1, -x/.8)**2.2)*.13)+max(0, (z-z0-.12)/.38)*(max(0, x/.8)**3)*.02)
    A = [(z0, 0, 0, .42, .15, 2.3), (z0+.02, 0, 0, .52, .2, 2.4), (z0+.09, 0, 0, .64, .275, 2.5), (z0+.25, 0, 0, .74, .325, 2.5), (z0+.4, 0, 0, .8, .348, 2.5), (z0+.44, 0, 0, .81, .352, 2.5)]
    warp(loft(A, out, seg=144, smooth=8, cap0=True), lift)
    B = [(z0+.438, 0, 0, .81, .352, 2.5), (z0+.436, 0, 0, .828, .37, 2.5), (z0+.45, 0, 0, .842, .384, 2.5), (z0+.468, 0, 0, .836, .378, 2.5), (z0+.475, 0, 0, .82, .362, 2.5), (z0+.468, 0, 0, .803, .345, 2.5), (z0+.44, 0, 0, .79, .334, 2.5),
         (z0+.25, 0, 0, .715, .3, 2.5), (z0+.1, 0, 0, .61, .245, 2.5), (z0+.045, 0, 0, .48, .16, 2.4), (z0+.035, 0, 0, .3, .08, 2.2), (z0+.033, 0, 0, .002, .002)]
    warp(loft(B, inn, seg=144, smooth=6, cap1=True), lift)
    waste((.5, 0, z0+.05), .033)
    # cast feet: a leaf shield, an S-shaped leg and a claw round a ball
    for sx in (-1, 1):
        for sy in (-1, 1):
            n = len(S['objs'])
            tube([(0, .05, .2), (0, .012, .178), (0, -.018, .135), (0, -.012, .085), (0, .003, .055)], [.03, .034, .027, .017, .019], br, seg=28, cr=8, flat=1.35)
            ball(.0245, br, loc=(0, 0, .0245), seg=32)
            for a in (-62, 0, 62, 180):
                q = math.radians(a)
                d = (sin(q), -cos(q))
                tube([(d[0]*.006, d[1]*.006, .066), (d[0]*.024, d[1]*.024, .056), (d[0]*.031, d[1]*.031, .034), (d[0]*.026, d[1]*.026, .012), (d[0]*.0235, d[1]*.0235, .004)], [.0095, .0095, .008, .0055, .002], br, seg=14, cr=6)
            for k, a in enumerate((-46, -23, 0, 23, 46)):
                tube([(0, -.012, .148), (.055*sin(math.radians(a))*.6, -.002, .176), (.075*sin(math.radians(a)), .03, .2-.012*abs(k-2)), (.082*sin(math.radians(a)), .05, .212-.016*abs(k-2))], [.008, .012, .01, .003], br, seg=12, cr=6, flat=.6)
            M = Matrix.Translation((sx*.5, sy*.225, 0))@Matrix.Rotation(math.radians(0 if sy < 0 else 180)+sx*sy*-.45, 4, 'Z')
            for o in S['objs'][n:]:
                o.matrix_world = M@o.matrix_world
    # deck-mounted taps, waste pipe
    for y in (-.09, .09):
        lathe([(.024, 0), (.024, .006), (.014, .012), (.013, .05), (.019, .055), (.019, .062), (.008, .068), (.007, .08)], br, seg=40, r=.002, loc=(.822, y, z0+.485), cap1=True)
        tube([(.822, y, z0+.52), (.775, y, z0+.535), (.735, y, z0+.52), (.728, y, z0+.495)], .0105, br, cr=8, seg=22)
        for a in (0, 90):
            tube([(.822-.03*cos(math.radians(a+20)), y-.03*sin(math.radians(a+20)), z0+.567), (.822+.03*cos(math.radians(a+20)), y+.03*sin(math.radians(a+20)), z0+.567)], [.006, .0045, .0045, .006], br, seg=16, cr=3)
        ball(.009, br, loc=(.822, y, z0+.568), scale=(1, 1, .7))
    tube([(.5, 0, z0+.03), (.5, 0, .06), (.9, 0, .06), (.9, 0, .003)], .02, br, fil=.04, seg=24, n=8)
    return 'Clawfoot bath', 'bath bathtub tub clawfoot roll top vintage brass bathroom fixture', {}


def shower_enclosure():
    c, ch, g = ceramic('#eeeeea'), metal(), glass('#eef6f3', .0)
    al = metal('#d9dadb', .12, brush=(1, 1, .03))
    W, H, zt = .9, 1.95, .045
    tray = loft([(0, 0, 0, .447, .447, 40), (.002, 0, 0, .45, .45, 40), (.038, 0, 0, .45, .45, 40), (.0435, 0, 0, .446, .446, 34), (.045, 0, 0, .438, .438, 30), (.045, 0, 0, .402, .402, 18), (.043, 0, 0, .395, .395, 16), (.03, 0, 0, .37, .37, 12), (.024, 0, 0, .2, .2, 5), (.022, 0, 0, .06, .06), (.0215, 0, 0, .002, .002)], c, seg=160, smooth=3, cap0=True, cap1=True)
    lathe([(.057, 0), (.057, .002), (.05, .0045), (.0005, .006)], ch, r=.001, loc=(0, 0, .0225))
    e = .418
    # wall profiles, corner post
    for (x, y) in ((-e, e), (e, e), (-e, -e)):
        box(.024, .024, H, al, b=.002, loc=(x, y, zt+H/2))
    # sides
    box(.008, 2*e-.02, H-.03, g, b=.0008, loc=(e, 0, zt+H/2))
    box(.018, 2*e-.024, .018, al, b=.0015, loc=(e, 0, zt+.009))
    box(.018, 2*e-.024, .018, al, b=.0015, loc=(e, 0, zt+H-.009))
    # fixed strip and hinged door on the front
    box(.2, .008, H-.03, g, b=.0008, loc=(-e+.112, -e, zt+H/2))
    box(.2, .018, .018, al, b=.0015, loc=(-e+.112, -e, zt+.009))
    x0, dw = -e+.216, 2*e-.23
    box(dw, .008, H-.04, g, b=.0008, loc=(x0+dw/2, -e, zt+H/2+.004), part='door')
    box(dw, .007, .02, plain('seal', '#dfe6e4', .25, trans=.8), b=.001, loc=(x0+dw/2, -e, zt+.018), part='door')
    box(.006, .012, H-.04, plain('seal', '#dfe6e4', .25, trans=.8), b=.001, loc=(x0+dw+.003, -e, zt+H/2+.004), part='door')
    for z in (.25, H-.25):
        box(.048, .02, .062, ch, b=.003, loc=(x0-.027, -e, zt+z))
        box(.048, .02, .062, ch, b=.003, loc=(x0+.027, -e, zt+z), part='door')
        cyl(.009, .066, ch, loc=(x0, -e-.004, zt+z), seg=32)
        for sx in (-1, 1):
            for dz in (-.018, .018):
                cyl(.0045, .002, metal(rough=.25), axis='y', seg=20, b=.0005, loc=(x0+sx*.034, -e-.0105, zt+z+dz), part='body' if sx < 0 else 'door')
    pivot('door', (x0, -e, zt))
    hx = x0+dw-.06
    for sy in (-1, 1):
        tube([(hx, -e+sy*.004, zt+.9), (hx, -e+sy*.045, zt+.9), (hx, -e+sy*.045, zt+1.15), (hx, -e+sy*.004, zt+1.15)], .0085, ch, fil=.014, n=8, seg=24, part='door')
    # header bar bracing the glass
    cyl(.009, 2*e, al, axis='x', loc=(0, -e, zt+H+.004))
    cyl(.009, 2*e, al, axis='y', loc=(e, 0, zt+H+.004))
    return 'Glass shower enclosure', 'shower enclosure cubicle glass door tray bathroom fixture', {}


def shower_column():
    ch, rb = metal(), plastic('#e3e5e6', .4)
    y0 = .0
    # thermostatic bar valve
    z = .12
    cyl(.0225, .2, ch, axis='x', loc=(0, -.055, z), b=.003, seg=56)
    for s in (-1, 1):
        part = 'temperature' if s < 0 else 'flow'
        x = s*.131
        cyl(.024, .055, ch, axis='x', loc=(x, -.055, z), b=.004, part=part, seg=56)
        for k in range(20):
            a = 2*pi*k/20
            cyl(.0016, .034, ch, axis='x', seg=8, b=.0005, loc=(x+s*.004, -.055+.0242*cos(a), z+.0242*sin(a)), part=part)
        cyl(.004, .003, plastic('#b3261e' if s < 0 else '#2456a6', .3), axis='x', loc=(s*.159, -.055, z), part=part, seg=20, b=.0005)
        pivot(part, (x, -.055, z))
        lathe([(.034, 0), (.034, .004), (.018, .013), (.0145, .016), (.0145, .045)], ch, r=.003, loc=(s*.075, 0, z), rot=(90, 0, 0))
    # riser and arm
    tube([(0, -.055, z+.02), (0, -.055, 1.13), (0, -.42, 1.17), (0, -.42, 1.125)], .0115, ch, fil=.07, n=16, seg=28)
    for zz in (.95,):
        cyl(.0145, .03, ch, loc=(0, -.055, zz))
        cyl(.0095, .055, ch, axis='y', loc=(0, -.0275, zz))
        lathe([(.024, 0), (.024, .004), (.02, .007), (.009, .008)], ch, r=.0015, loc=(0, 0, zz), rot=(90, 0, 0), seg=40)
    # rain head
    lathe([(.0005, .006), (.118, .006), (.1235, .004), (.125, .0), (.1235, -.0035), (.118, -.005), (.0005, -.005)][::-1], ch, r=.0012, seg=112, loc=(0, -.42, 1.093))
    ball(.0165, ch, loc=(0, -.42, 1.112))
    cyl(.02, .012, ch, loc=(0, -.42, 1.104), b=.003)
    for k in range(1, 10):
        for j in range(6*k):
            a = 2*pi*j/(6*k)
            lathe([(.0024, 0), (.0018, -.0028), (.0009, -.003), (.0006, -.002)], rb, seg=8, inst='nozzle', loc=(.0118*k*cos(a), -.42+.0118*k*sin(a), 1.0882))
    # slider, hand shower, hose
    cyl(.018, .045, ch, loc=(0, -.055, .72), part='body')
    tube([(0, -.07, .72), (0, -.1, .725)], .013, ch, seg=28)
    n = len(S['objs'])
    tube([(0, 0, -.105), (0, 0, -.02), (0, -.002, .055), (0, -.012, .095)], [.0105, .0125, .012, .016], ch, seg=28, cr=8, part='handset')
    lathe([(.0005, .016), (.03, .014), (.05, .006), (.054, .0), (.053, -.004), (.048, -.0055), (.0005, -.0055)][::-1], ch, r=.002, seg=72, part='handset', loc=(0, -.02, .125), rot=(-80, 0, 0))
    for k in range(1, 6):
        for j in range(6*k):
            a = 2*pi*j/(6*k)
            o = lathe([(.0019, 0), (.0015, -.0022), (.0007, -.0022)], rb, seg=7, part='handset', inst='jet')
            move(o, (.0082*k*cos(a), .0082*k*sin(a), -.0054))
            o.matrix_world = Matrix.Translation((0, -.02, .125))@Matrix.Rotation(math.radians(-80), 4, 'X')
    M = Matrix.Translation((0, -.112, .735))@Matrix.Rotation(math.radians(18), 4, 'X')
    for o in S['objs'][n:]:
        o.matrix_world = M@o.matrix_world
    pivot('handset', (0, -.112, .735))
    tube([(.0, -.055, z-.02), (.0, -.057, z-.075), (.035, -.075, z-.108), (.085, -.1, z-.03), (.1, -.115, .3), (.045, -.1, .52), (.004, -.082, .6), (0, -.08, .635)], .0068, metal(rough=.2, brush=(.02, .02, 1)), cr=16, seg=14)
    lathe([(.0085, 0), (.0095, .012), (.0105, .03)], ch, seg=24, loc=(0, -.0795, .612), rot=(18, 0, 0))
    return 'Rain shower column', 'shower rain head hand shower hose thermostatic valve chrome bathroom fixture', {}


def heated_towel_rail():
    ch = metal()
    H, W = 1.2, .5
    for s in (-1, 1):
        tube([(s*W/2, 0, .04), (s*W/2, 0, H+.04)], .0155, ch, seg=36)
        lathe([(.0155, 0), (.0135, .006), (.0005, .0085)], ch, r=.003, loc=(s*W/2, 0, H+.039), seg=36)
        # valve and tail
        x = s*W/2
        cyl(.013, .02, ch, loc=(x, 0, .034), seg=6, b=.001)
        lathe([(.012, -.004), (.0145, .0), (.0145, .026), (.012, .03)], ch, r=.002, loc=(x, 0, .0), seg=36, cap0=True, cap1=True)
        tube([(x, 0, .012), (x, .075, .012)], .0076, ch, seg=24)
        lathe([(.028, 0), (.028, .003), (.012, .009)], ch, r=.002, loc=(x, .08, .012), rot=(90, 0, 0), seg=40)
        cyl(.0155, .034, ch if s > 0 else plastic('#f0f0ee', .3), axis='x', loc=(x+s*.03, 0, .013), b=.003, part='valve' if s < 0 else 'body', seg=40)
    pivot('valve', (-W/2-.03, 0, .013))
    zs = [.12+i*.048 for i in range(6)]+[.47+i*.048 for i in range(6)]+[.82+i*.048 for i in range(4)]+[1.1+i*.048 for i in range(2)]
    for z in zs:
        P = [(x, -.018*(1-(x/(W/2))**2)-.006, z) for x in np.linspace(-W/2, W/2, 25)]
        tube(P, .011, ch, seg=24)
    for s in (-1, 1):
        for z in (.4, 1.04):
            cyl(.009, .07, ch, axis='y', loc=(s*(W/2-.05), .035, z), seg=28)
            lathe([(.018, 0), (.018, .004), (.009, .01)], ch, r=.002, loc=(s*(W/2-.05), .08, z), rot=(90, 0, 0), seg=36)
            box(.03, .012, .05, ch, b=.003, loc=(s*(W/2-.05), .002, z))
    return 'Heated towel rail', 'towel rail radiator warmer chrome ladder bathroom', {}


def round_mirror():
    fr, mi = metal('#1d1d1e', .4, grime=.2), plain('mirror', '#eef0f0', .0, 1.)
    R = .3
    a = np.linspace(0, 2*pi, 145)[:-1]
    prof = [(R-.0045, -.012), (R-.0045, .014), (R+.0045, .014), (R+.0045, -.012)]
    P = [[(r*sin(t), -y, r*cos(t)) for t in a] for r, y in [tuple(p) for p in rnd2(prof, .0012, True, 3)]]
    grid(P, fr, wrapu=True, wrapv=True)
    # glass with a ground bevel
    G = [[(r*sin(t), -y, r*cos(t)) for t in a] for r, y in ((R-.0046, .0045), (R-.0135, .0062), (R-.0137, .0062), (R*.5, .0062), (.002, .0062))]
    grid(G, mi, wrapu=True, cap1=True, angle=1.2)
    prism([((R-.006)*sin(t), (R-.006)*cos(t)) for t in a[::2]], .006, wood('pine'), axis='y', b=.0005, loc=(0, .008, 0))
    for s in (-1, 1):
        box(.04, .003, .025, metal(rough=.3), b=.0008, loc=(s*.12, .0125, .17))
    return 'Round mirror', 'mirror round black frame bathroom wall', {}


def mirror_cabinet():
    w, mi, al = enamel('#eceded', .3), plain('mirror', '#eef0f0', .0, 1.), metal('#d5d6d7', .16, brush=(1, 1, .04))
    W, H, D = .8, .65, .125
    for s in (-1, 1):
        box(.016, D, H, w, b=.001, loc=(s*(W/2-.008), 0, H/2))
    for z in (.008, H-.008):
        box(W-.033, D-.002, .016, w, b=.001, loc=(0, 0, z))
    box(W-.033, .006, H-.033, w, b=.0005, loc=(0, D/2-.008, H/2))
    box(.016, D-.02, H-.033, w, b=.0008, loc=(.0, .004, H/2))
    for z in (.21, .42):
        for s in (-1, 1):
            box(W/2-.026, D-.035, .006, glass('#dcebe6'), b=.0008, loc=(s*(W/4-.004), .006, z))
            for dx in (-1, 1):
                cyl(.0025, .012, metal(), axis='x', seg=16, b=.0004, loc=(s*(W/4-.004)+dx*(W/4-.018), -.02, z-.006))
    dw = W/2-.0025
    for s in (-1, 1):
        part = 'door-left' if s < 0 else 'door-right'
        x = s*(W/4)
        y = -D/2-.011
        box(dw, .014, H-.002, w, b=.001, loc=(x, y+.001, H/2), part=part)
        hw, hh = dw/2-.0005, H/2-.0015
        rows = [[(x+sx*(hw-i), y-.006-d, H/2+sz*(hh-i)) for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for i, d in ((0, 0), (0, .0025), (.014, .004), (.0142, .004))]
        grid(rows, mi, wrapu=True, cap1=True, part=part, angle=1.2)
        pivot(part, (s*W/2, -D/2-.003, H/2))
    # light bar on top
    box(W*.7, .03, .012, al, b=.003, loc=(0, -.055, H+.0065))
    box(W*.68, .022, .003, plain('lamp', '#ffffff', .4, emit='#fff1dc'), b=.001, loc=(0, -.057, H+.0137))
    for s in (-1, 1):
        box(.03, .05, .006, al, b=.001, loc=(s*.2, -.022, H+.003))
    return 'Mirror cabinet', 'mirror cabinet medicine cupboard light bathroom wall storage', {}


MODELS = [toilet, bidet, pedestal_basin, basin_mixer_tap, bowl_basin, vanity_unit, freestanding_bath, clawfoot_bath, shower_enclosure, shower_column,
          heated_towel_rail, round_mirror, mirror_cabinet]
