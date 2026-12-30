"""Batch 6: trains and railway."""
from batch_06_parts import *  # noqa: F401,F403

RL = 'tycoon driving-and-truck-sim city-builder job-simulator'
GLASS = 'gloss#1c2c38'


def rails(L, gauge=.72, ties=True, m='steel#8a7468'):
    """Flat-bottomed rails on sleepers with chairs and bolts. The rail head is at z = .12."""
    half = [(.062, 0), (.062, .012), (.014, .03), (.011, .078), (.032, .092), (.034, .112), (.027, .12)]
    o = mirror2(half)
    for s in sides():
        extr(o, L, (s*gauge, 0, 0), m, b=0, grain='y')
    if not ties:
        return
    n = int(L/.65)
    ys = [-L/2+.33+i*.65 for i in range(n)]
    for y in ys:
        box(2.3+rand(-.08, .08), .24, .12, (rand(-.03, .03), y, -.122), 'walnut', (0, 0, rand(-.8, .8)), b=.012, grain='x')
    stamp(lambda: (box(.24, .15, .024, (0, 0, -.012), 'rust#6a4a3a', b=0), box(.05, .07, .03, (.085, 0, .01), 'iron', b=.006), box(.05, .07, .03, (-.085, 0, .01), 'iron', b=.006)),
          [((s*gauge, y, 0), (0, 0, 1)) for y in ys for s in sides()])


def wheelset(y, r, m='gunmetal', x=.72, n=1, spokes=0, tread='steel', crank=False, w=.1):
    """Flanged wheels on an axle, resting on the rail head."""
    with node(f'axle_{n}', 0, y, r+.12):
        cyl(.065, x*2, m='darksteel', axis='x', seg=16)
        for s in sides():
            with at(s*x, 0, 0, (0, s*90, 0)):
                lathe([(r*.86, -.05), (r*1.0, -.045), (r*1.0, .045), (r*.985, .052), (r*.86, .055)], m=tread, seg=32)
                lathe([(r*.86, -.075), (r*1.05, -.072), (r*1.075, -.058), (r*1.05, -.042), (r, -.04)], m=tread, seg=32)
                if spokes:
                    lathe([(r*.78, -.04), (r*.87, -.045), (r*.87, .045), (r*.78, .04), (r*.76, 0), (r*.78, -.04)], m=m, seg=32)
                    for i in ring(spokes, 0):
                        tube([(r*.16, 0, 0), (r*.45, 0, 0), (r*.8, 0, 0)], [r*.055, r*.04, r*.05], m, 6, 0, flat=.7)
                    lathe([(0, -.06), (r*.2, -.055), (r*.22, .05), (r*.17, .075), (0, .08)], m=m, seg=24)
                    if crank:
                        a = np.linspace(200, 340, 12)
                        extr(np.vstack([arc(r*.77, 205, 335, 14), arc(r*.42, 335, 205, 10)]), .05, (0, 0, -.02), m, 'xy', b=.008)
                        extr(rrect(r*.34, r*.62, r*.15, 5, 0, -r*.0), .07, (0, r*.2, .01), m, 'xy', b=.012)
                        cyl(.045, .14, (0, r*.4, .06), 'steel', seg=16)
                else:
                    lathe([(r*.86, .03), (r*.6, .012), (r*.4, .02), (r*.3, .045), (r*.27, .085), (r*.12, .1), (0, .1)], m=m, seg=32)
                    lathe([(r*.86, -.05), (r*.5, -.03), (0, -.03)][::-1], m=m, seg=32)


def spring(x, y, z, r=.055, h=.2):
    with at(x, y, z):
        coil(r, .016, 0, h, 3, 'steel', 5, 7)
        for q in (-.012, h-.008):
            cyl(r*1.4, .022, (0, 0, q), 'gunmetal', seg=10, b=0)


def bogie(y, wb=1.1, r=.42, n=1, m='gunmetal', x=.98):
    """Four-wheel truck: axles, side frames, axle boxes, springs and brake gear."""
    for i, k in enumerate((-1, 1)):
        wheelset(y+k*wb/2, r, m, n=n+i)
    z = r+.12
    L = wb/2
    o = spline([(-L-.3, z+.1), (-L-.28, z+.2), (-L*.55, z+.24), (0, z+.16), (L*.55, z+.24), (L+.28, z+.2), (L+.3, z+.1), (L*.55, z+.06), (L*.35, z-.16), (-L*.35, z-.16), (-L*.55, z+.06)], 3, True)
    for s in sides():
        extr(o, .09, (s*x, y, 0), m, 'yz', b=.015, holes=[[(-L*.36, z+.06), (-L*.22, z-.08), (L*.22, z-.08), (L*.36, z+.06), (0, z+.08)]])
        for k in sides():
            box(.13, .24, .24, (s*(x+.015), y+k*L, z-.12), m, b=.02)
            lathe([(0, 0), (.085, 0), (.085, .02), (.06, .04), (0, .045)], (s*(x+.08), y+k*L, z), 'steel', 20, (0, s*90, 0))
            bolts([(s*(x+.08), y+k*L+a*.088, z+b*.088) for a in sides() for b in sides()], .014, (s, 0, 0))
            box(.05, .06, .26, (s*(x-.24), y+k*(L-.5*wb+.1) if wb < .9 else y+k*L*.32, z-.2), 'iron', b=.01)
        for k in sides():
            spring(s*(x+.02), y+k*.09, z-.13, .055, .24)
        rivets([(s*(x+.045), y+a, z+.17-.05*(abs(a) < .2)) for a in np.linspace(-L*.8, L*.8, 7)], .013, (s, 0, 0), m)
    box(x*2, .34, .16, (0, y, z+.02), m, b=.02)
    cyl(.2, .14, (0, y, z+.14), m, seg=20)


def coupler(y, k, z=1.05, buffers=True, m='gunmetal'):
    """Hook, screw link, brake hose and round buffers on the end at y, facing k."""
    with at(0, y, z, (0, 0, 0 if k < 0 else 180)):
        box(.26, .05, .26, (0, -.01, 0), m, c=True, b=.01)
        bolts([(a*.095, -.037, b*.095) for a in sides() for b in sides()], .018, (0, -1, 0))
        tube([(0, -.02, 0), (0, -.17, 0), (0, -.27, -.01), (0, -.3, .06), (0, -.25, .09)], [.042, .04, .035, .025, .01], 'steel', 10, 4)
        tube([(-.05, -.18, .0), (-.055, -.24, -.12), (-.05, -.26, -.25), (.05, -.26, -.25), (.055, -.24, -.12), (.05, -.18, 0)], .016, 'iron', 6, 2)
        for s in (-1, 1):
            tube([(s*.34, 0, .02), (s*.34, -.12, 0), (s*.33, -.16, -.16), (s*.3, -.1, -.3)], .022, 'rubber', 6, 3)
            cyl(.03, .05, (s*.34, -.02, .02), 'paint#c8302a' if s > 0 else 'brass', axis='y', seg=14)
            if buffers:
                with at(s*.75, 0, .05, (90, 0, 0)):
                    lathe([(.13, 0), (.13, .02), (.09, .035), (.085, .16), (.1, .165), (.1, .19), (0, .19)], m=m, seg=22)
                    lathe([(.05, .18), (.05, .3), (.13, .31), (.19, .32), (.19, .34), (.12, .362), (0, .37)], m='steel', seg=26)
                    bolts([(a*.09, b*.09, .02) for a in (-1, 1) for b in (-1, 1)], .014)


def headlamp(r, at_, rot=(90, 0, 0), m='brass', g='glow#fff0c0*1.4'):
    with at(*at_, rot=rot):
        lathe([(0, -r*.9), (r*.55, -r*.85), (r*.92, -r*.3), (r*1.0, 0), (r*1.12, .02*r), (r*1.12, r*.18), (r*1.0, r*.22), (r*.94, r*.1), (0, r*.1)], m=m, seg=20)
        lathe([(0, r*.1), (r*.93, r*.105), (r*.6, r*.2), (0, r*.24)], m=g, seg=24)


def handrail(pts, r=.02, m='brass', n=None):
    """Rail with knobs that stand it off the body."""
    tube(pts, r, m, 8, 0)
    stamp(lambda: ball(r*1.9, m=m, seg=8, rows=5), [(p, (0, 0, 1)) for p in (n or pts)])


def ladder(x0, y, z0, z1, w=.3, m='gunmetal', n=4, face=1):
    for k in sides():
        box(.03, .04, z1-z0, (x0, y+k*w/2, z0), m, b=.006)
    for i in range(n):
        box(.09, w, .025, (x0+face*.02, y, z0+.04+(z1-z0-.12)*i/max(1, n-1)), m, b=.005)


# ---- trains
@asset('vehicles', 'steam-locomotive', RL+' open-world-adventure', 'train railway engine western', after=lambda: grime('#5a4a3a', 1.6, .5))
def _():
    rails(9.4)
    k, r, d, zc = 'paint#23282e', 'paint#a8302a', 'gunmetal', 1.95
    for i, y in enumerate((-3.3, -2.5)):
        wheelset(y, .32, r, n=i+1, spokes=8)
    for i, y in enumerate((-1.1, .25, 1.6)):
        wheelset(y, .62, r, n=i+3, spokes=13, crank=True)
    # frames, running board and valance
    for s in sides():
        extr([(-3.85, .8), (-3.85, 1.05), (3.3, 1.05), (3.3, .78), (2.3, .78), (2.1, .92), (-1.7, .92), (-2.0, .72), (-3.5, .72)], .06, (s*.5, 0, 0), d, 'yz', b=.01)
        box(.35, 5.38, .035, (s*.86, -.95, 1.383), d, b=.006)
        box(.03, 5.4, .1, (s*1.045, -.95, 1.303), r, b=.006)
        rivets([(s*1.062, y, 1.35) for y in np.linspace(-3.55, 1.65, 20)], .011, (s, 0, 0), 'brass', 6)
        for y in (-3.2, -1.9, -.4, .95):
            tube([(s*.55, y, 1.36), (s*.8, y, 1.2), (s*1.02, y, 1.36)], .022, d, 6, 2)
        # cylinder, slide bars and motion
        with at(s*.88, -2.85, .82, (90, 0, 0)):
            lathe([(0, -.5), (.2, -.5), (.27, -.48), (.29, -.45), (.29, -.38), (.255, -.36), (.255, .36), (.29, .38), (.29, .45), (.27, .48), (.12, .5), (.09, .56), (0, .57)], m=k, seg=32)
            for q in (-.41, .415):
                rivets([(.29*math.cos(a), .29*math.sin(a), q) for a in np.arange(14)*TAU/14], .014, lambda p: p*[1, 1, 0], 'steel', 6)
        box(.3, .62, .26, (s*.86, -2.85, 1.04), k, b=.03)
        cyl(.03, .9, (s*.9, -1.95, .82), 'steel', axis='y', seg=12)
        for z in (.72, .9):
            box(.06, .85, .035, (s*.9, -2.0, z), 'steel', b=.006)
        box(.11, .18, .16, (s*.9, -1.72, .75), 'steel', b=.015)
        pz = .74+.62*.4
        beam((s*.975, -1.1, pz), (s*.975, 1.6, pz), .04, .1, 'steel')
        beam((s*1.03, -1.72, .83), (s*1.03, .25, pz), .035, .085, 'steel')
        for y in (-1.1, .25, 1.6):
            cyl(.095, .06, (s*.978, y, pz), 'steel', axis='x', seg=18)
            cyl(.045, .1, (s*1.0, y, pz), 'brass', axis='x', seg=12)
        beam((s*.98, -1.75, 1.18), (s*1.05, -.2, 1.1), .025, .05, 'steel')
        beam((s*1.05, -.2, 1.1), (s*1.05, .25, pz), .025, .06, 'steel')
        ladder(s*.98, -3.45, .45, 1.38, .3, d, 3, s)
    # boiler, lagging bands and smokebox
    with at(0, 0, zc, (-90, 0, 0)):
        lathe([(.72, -2.6), (.72, -1.0), (.72, .4), (.78, 1.0), (.78, 1.6)], m=k, seg=56)
        lathe([(0, -3.86), (.64, -3.86), (.7, -3.83), (.74, -3.76), (.745, -3.7), (.745, -2.62), (.72, -2.58)], m=d, seg=56)
        lathe([(0, -3.99), (.2, -3.985), (.42, -3.95), (.57, -3.9), (.6, -3.85)], m=d, seg=32)
        for y in (-2.58, -1.9, -1.15, -.4, .38, 1.02):
            q = .725 if y < .5 else .785
            lathe([(q-.01, -.03), (q+.012, -.026), (q+.012, .026), (q-.01, .03)], (0, 0, y), 'brass', 56)
        rivets([(.748*math.cos(a), .748*math.sin(a), y) for y in (-3.72, -2.66) for a in np.arange(24)*TAU/24], .015, lambda p: p*[1, 1, 0], d, 6)
    bolts([(.62*math.cos(a), -3.862, zc+.62*math.sin(a)) for a in np.arange(12)*TAU/12+.13], .024, (0, -1, 0))
    for z in (.18, -.18):
        beam((.6, -3.93, zc+z), (-.05, -3.99, zc+z), .05, .02, d, (0, -1, 0))
    cyl(.035, .5, (.6, -3.92, zc), d, seg=12, c=True)
    lathe([(0, 0), (.1, 0), (.12, .02), (.05, .05), (.045, .1), (0, .1)], (0, -3.97, zc), 'brass', 24, (90, 0, 0))
    rod((0, -4.06, zc-.02), (.17, -4.06, zc-.12), .016, 'steel')
    torus(.11, .014, (0, -4.03, zc), 'steel', axis='y', seg=26, seg2=7)
    # diamond stack, bell, domes, safety valves and whistle
    lathe([(.34, 0), (.27, .05), (.2, .12), (.185, .3), (.18, .52), (.2, .6), (.36, .86), (.43, .97), (.44, 1.05), (.4, 1.11), (.35, 1.14), (.31, 1.1), (.3, 1.0), (.14, .6), (0, .55)], (0, -3.1, 2.6), k, 40, soft=45)
    for z, q in ((.12, .2), (.58, .195), (.98, .44)):
        torus(q, .02, (0, -3.1, 2.6+z), 'brass', seg=36, seg2=7)
    for s in sides():
        tube([(s*.15, -2.42, 2.62), (s*.17, -2.42, 2.95), (0, -2.42, 3.2)], .022, d, 8)
    lathe([(.17, 0), (.165, .03), (.13, .07), (.105, .16), (.085, .22), (.03, .25), (0, .25)], (0, -2.42, 2.82), 'brass', 28, sm=2)
    ball(.035, (0, -2.42, 2.81), 'iron', seg=12, rows=8)
    lathe([(.37, 0), (.3, .06), (.27, .12), (.27, .32), (.24, .42), (.14, .5), (.04, .53), (.04, .58), (0, .59)], (0, -1.55, 2.6), 'brass', 36, sm=2)
    lathe([(.36, 0), (.29, .06), (.27, .12), (.27, .27), (.22, .36), (.1, .4), (0, .41)], (0, -.45, 2.61), k, 34, sm=2)
    torus(.272, .014, (0, -.45, 2.78), 'brass', seg=32, seg2=7)
    for x in (-.09, .09):
        lathe([(.06, 0), (.045, .03), (.04, .16), (.055, .18), (.055, .21), (.02, .23), (.015, .3), (0, .3)], (x, .5, 2.68), 'brass', 18)
    lathe([(.03, 0), (.02, .05), (.02, .1), (.045, .11), (.045, .24), (.02, .27), (0, .28)], (0, .85, 2.72), 'brass', 16)
    for s in sides():
        ys = (-3.55, -2.4, -1.2, 0, 1.2)
        handrail([(s*.86, y, 2.32) for y in ys], .02)
        stamp(lambda: rod((0, 0, 0), (0, 0, .14), .012, 'brass'), [((s*.72, y, 2.24), (s*.9, 0, .5)) for y in ys])
        tube([(s*.27, -1.55, 2.72), (s*.6, -1.45, 2.5), (s*.77, -1.45, 2.0), (s*.77, -1.4, 1.42)], .024, 'copper', 8)
        # air tank and pump under the running board
        with at(s*.82, .3, 1.62, (90, 0, 0)):
            if s > 0:
                lathe([(0, -.55), (.1, -.54), (.15, -.47), (.15, .47), (.1, .54), (0, .55)], m=k, seg=24)
                for q in (-.3, .3):
                    torus(.152, .014, (0, 0, q), 'steel', seg=24, seg2=6)
        if s < 0:
            for z, q in ((1.42, .12), (1.86, .14)):
                lathe([(q*.6, 0), (q, .01), (q, .05), (q*.85, .06), (q*.85, .26), (q, .27), (q, .31), (q*.5, .33), (0, .33)], (s*.86, -.7, z), d if z < 1.5 else 'brass', 22)
    # headlamp box on its bracket
    extr([(-.16, 0), (.16, 0), (.2, .1), (-.2, .1)], .34, (0, -3.72, 2.66), d, b=.012)
    box(.34, .32, .34, (0, -3.74, 2.76), 'brass', b=.02)
    box(.4, .38, .03, (0, -3.74, 3.1), k, b=.008)
    lathe([(.1, 0), (.07, .07), (.08, .1), (0, .12)], (0, -3.74, 3.13), k, 20)
    headlamp(.135, (0, -3.9, 2.93))
    # cab
    box(2.0, 1.88, .08, (0, 2.6, 1.2), 'oak', b=.01)
    z0 = 1.12
    for s in sides():
        extr([(1.65, z0), (3.55, z0), (3.55, 3.28), (1.65, 3.28)], .05, (s*.98, 0, 0), r, 'yz', b=.008,
             holes=[[(1.85, 2.2), (2.5, 2.2), (2.5, 3.0), (1.85, 3.0)], np.vstack([[(2.75, 1.36), (3.38, 1.36)], [(3.38, 2.9), (3.28, 3.02), (2.85, 3.02), (2.75, 2.9)]])])
        for a, b in (((1.82, 2.17), (2.53, 2.17)), ((1.82, 3.03), (2.53, 3.03)), ((1.82, 2.17), (1.82, 3.03)), ((2.53, 2.17), (2.53, 3.03)), ((2.175, 2.2), (2.175, 3.0))):
            beam((s*1.0, *a), (s*1.0, *b), .05, .06, 'oak', (1, 0, 0))
        extr(inset(np.array([(1.72, z0+.07), (2.66, z0+.07), (2.66, 2.08), (1.72, 2.08)]), 0), .012, (s*1.008, 0, 0), 'gold', 'yz', b=.003, holes=[[(1.75, z0+.1), (2.63, z0+.1), (2.63, 2.05), (1.75, 2.05)]])
        text('21', .42, (s*1.012, 2.19, 1.42), 'gold', (0, 0, s*90), t=.02)
        rivets([(s*1.006, y, z) for z in (z0+.03, 3.24) for y in np.linspace(1.7, 3.5, 13)], .012, (s, 0, 0), r, 6)
        handrail([(s*1.05, 3.5, 1.5), (s*1.05, 3.5, 2.7)], .018)
        ladder(s*.95, 3.06, .42, 1.12, .5, d, 3, s)
        torus(.2, .025, (s*.66, 1.66, 2.68), 'brass', axis='y', seg=28, seg2=7)
        cyl(.19, .03, (s*.66, 1.665, 2.68), GLASS, axis='y', seg=26)
    extr([(-.98, z0), (.98, z0), (.98, 3.26), (-.98, 3.26)], .05, (0, 1.69, 0), r, b=.008, holes=[circ(.19, 24, x, 2.68) for x in (-.66, .66)])
    o = [(x, .16*math.sqrt(max(0, 1-(x/1.3)**2))) for x in np.linspace(1.22, -1.22, 15)]
    extr(np.vstack([[(-1.22, -.05), (1.22, -.05)], np.array(o)+[0, .02]]), 2.35, (0, 2.6, 3.3), k, b=.02)
    for y in (1.75, 2.6, 3.45):
        tube([(x, y, z+3.33) for x, z in o], .015, k, 6, 0)
    box(.6, .5, .1, (0, 2.6, 3.44), d, b=.015)
    # backhead, seats and controls seen through the openings
    cyl(.7, .12, (0, 1.86, zc), d, axis='y', seg=30)
    box(.42, .06, .32, (0, 1.95, 1.62), 'iron', b=.02)
    for i, (x, z) in enumerate(((-.3, 2.35), (0, 2.42), (.3, 2.35))):
        lathe([(0, 0), (.085, 0), (.09, .02), (.08, .03), (0, .03)], (x, 1.93, z), 'brass', 18, (-90, 0, 0))
    for i in range(5):
        tube([(-.4+i*.2, 1.92, 2.12), (-.4+i*.2, 2.02, 2.12), (-.4+i*.2, 2.04, 1.98)], .012, 'copper', 6, 3)
    for s in sides():
        box(.36, .4, .07, (s*.72, 2.9, 1.75), 'leather', b=.025)
        box(.3, .3, .5, (s*.72, 2.9, 1.26), d, b=.01)
    # pilot (cowcatcher) of shaped bars
    box(2.0, .16, .26, (0, -3.92, .92), r, b=.02)
    for i in range(13):
        t = (i-6)/6
        tube([(t*.95, -3.98, 1.0), (t*1.0, -4.22+.08*abs(t), .55), (t*1.12, -4.72+.55*abs(t), .2)], [.03, .032, .035], r, 6, 2)
    tube([(-1.12, -4.17, .2), (0, -4.72, .2), (1.12, -4.17, .2)], .045, r, 9, 0)
    tube([(-.98, -4.12, .62), (0, -4.2, .62), (.98, -4.12, .62)], .025, r, 7, 0)
    box(.24, .1, .14, (0, -4.05, .96), 'iron', b=.02)
    coupler(3.6, 1, .95, False)


@asset('vehicles', 'diesel-locomotive', RL, 'train railway engine freight', after=lambda: grime('#5a4c3c', 2., .5))
def _():
    rails(11.4)
    y, b, d = 'paint#e8a020', 'paint#2a3a5a', 'gunmetal'
    bogie(-3.35, 1.35, .45, 1)
    bogie(3.35, 1.35, .45, 3)
    box(2.5, 10.4, .1, (0, 0, 1.42), d, b=.01)
    for s in sides():
        extr([(-5.2, 1.1), (5.2, 1.1), (5.2, 1.44), (-5.2, 1.44)], .06, (s*1.2, 0, 0), d, 'yz', b=.01)
        hz = np.linspace(-5.0, 5.0, 26)
        rivets([(s*1.232, q, 1.15) for q in hz], .012, (s, 0, 0), d, 6)
        box(.012, 10.2, .05, (s*1.232, 0, 1.36), 'white', b=.002)
    # engine hood: doors, louvres, stripes
    box(1.7, 6.4, 1.62, (0, 1.6, 1.5), y, b=.06)
    box(1.5, 6.3, .12, (0, 1.6, 3.1), y, b=.04)
    for s in sides():
        for i in range(8):
            q = -1.2+i*.76
            extr(rrect(.7, 1.12, .03, 3), .03, (s*.858, q+.12, 2.06), y, 'yz', b=.006)
            for z in (1.72, 2.4):
                box(.02, .05, .09, (s*.876, q-.2, z), d, b=.005)
            box(.02, .03, .14, (s*.878, q+.42, 2.0), 'steel', b=.004)
            if i % 2 == 0 or i > 5:
                louvres(.5, .42, 7, (s*.874, q+.12, 2.08), (0, 0, s*90), d, depth=.03)
        box(.014, 6.3, .26, (s*.852, 1.6, 2.72), b, b=.003)
        text('4471', .2, (s*.86, 1.6, 2.75), 'white', (0, 0, s*90), t=.014)
        # walkway handrail with stanchions, end to end
        ys = [-1.45+i*.93 for i in range(8)]
        for z in (1.98, 2.42):
            rod((s*1.2, ys[0], z), (s*1.2, ys[-1], z), .02, 'white', seg=8)
        for q in ys:
            rod((s*1.2, q, 1.5), (s*1.2, q, 2.42), .022, 'white', seg=8)
            ball(.032, (s*1.2, q, 2.42), 'white', seg=10, rows=7)
        tube([(s*1.2, -3.62, 1.5), (s*1.2, -3.62, 2.35), (s*1.2, -3.9, 2.42), (s*1.2, -4.8, 2.42), (s*1.2, -5.0, 2.3), (s*1.2, -5.0, 1.5)], .02, 'white', 8, 4)
        for q in (-4.95, 4.95):
            for i in range(4):
                box(.34, .5, .03, (s*1.08, q, .42+i*.27), d, b=.006)
            box(.04, .04, 1.1, (s*1.24, q-.24, .4), 'white', b=.006)
            box(.04, .04, 1.1, (s*1.24, q+.24, .4), 'white', b=.006)
    # roof: fans under grilles, exhaust, horn
    for i in range(3):
        with at(0, .55+i*1.45, 3.2):
            lathe([(.52, 0), (.56, 0), (.56, .14), (.53, .16), (.5, .15), (.49, .02)], m=d, seg=36)
            cyl(.5, .02, (0, 0, .01), 'black', seg=30, b=0)
            for _k in ring(6, 0):
                box(.42, .13, .012, (.27, 0, .06), 'steel', (28, 0, 0), b=.003)
            cyl(.1, .06, (0, 0, .05), d, seg=18)
            for q in (.2, .34, .47):
                torus(q, .008, (0, 0, .15), 'steel', seg=32, seg2=6)
            for _k in ring(4, 0, 22):
                rod((.05, 0, .15), (.5, 0, .15), .007, 'steel', seg=6)
    box(.3, .5, .2, (0, -.75, 3.2), d, b=.03)
    box(.2, .38, .02, (0, -.75, 3.4), 'black', b=0)
    # cab
    o = np.array([(-1.2, 0), (1.2, 0), (1.2, 1.9), (1.0, 2.3), (-1.0, 2.3), (-1.2, 1.9)])
    front_ = [[(s*.12, 1.3), (s*1.02, 1.3), (s*1.02, 1.86), (s*.9, 2.06), (s*.12, 2.06)][::s] for s in sides()]
    for q in (-3.53, -1.67):
        extr(o, .07, (0, q, 1.5), y, b=.012, holes=front_)
        for h in front_:
            extr(inset(np.array(h) if area2(np.array(h)) > 0 else np.array(h)[::-1], -.028), .1, (0, q, 1.5), 'rubber', b=.01, holes=[inset(np.array(h) if area2(np.array(h)) > 0 else np.array(h)[::-1], .008)])
            extr(h, .02, (0, q, 1.5), GLASS, b=0)
    for s in sides():
        w = [(-3.1, 1.32), (-2.1, 1.32), (-2.1, 1.86), (-3.1, 1.86)]
        extr([(-3.5, 0), (-1.7, 0), (-1.7, 1.9), (-3.5, 1.9)], .07, (s*1.165, 0, 1.5), y, 'yz', b=.012, holes=[w])
        extr(inset(np.array(w), -.03), .1, (s*1.165, 0, 1.5), 'rubber', 'yz', b=.01, holes=[inset(np.array(w), .008)])
        extr(w, .02, (s*1.165, 0, 1.5), GLASS, 'yz', b=0)
        box(.04, .035, .56, (s*1.19, -2.6, 2.8), d, b=.004)
        hull([(s*1.2, a, 3.39) for a in (-3.52, -1.68)]+[(s*1.0, a, 3.8) for a in (-3.52, -1.68)]+[(s*1.12, a, 3.39) for a in (-3.52, -1.68)]+[(s*.94, a, 3.8) for a in (-3.52, -1.68)], y)
        box(.014, 1.8, .26, (s*1.202, -2.6, 2.3), b, b=.003)
        box(.09, .24, .3, (s*1.3, -3.4, 2.95), d, b=.02)
        rod((s*1.2, -3.4, 3.1), (s*1.3, -3.4, 3.1), .015, 'steel')
        handrail([(s*1.25, -1.82, 1.7), (s*1.25, -1.82, 2.7)], .018, 'white')
        cyl(.028, .3, (s*.5, -3.58, 3.12), 'black', axis='x', seg=8)
        rod((s*.5, -3.6, 2.78), (s*.72, -3.6, 3.18), .012, 'black')
        text('4471', .16, (s*1.21, -2.6, 2.02), b, (0, 0, s*90), t=.012)
    box(2.16, 2.16, .1, (0, -2.6, 3.78), b, b=.035)
    for x in (-.09, .09):
        lathe([(.02, 0), (.025, .2), (.04, .3), (.075, .36), (.07, .36), (.03, .29), (0, .28)], (x, -3.0-.1*(x > 0), 3.94), 'brass', 18, (90, 0, 0))
    box(.3, .1, .06, (0, -2.95, 3.87), d, b=.01)
    lathe([(.09, 0), (.09, .03), (.07, .04)], (0, -2.2, 3.87), d, 20)
    lathe([(0, .035), (.068, .04), (.065, .13), (.03, .17), (0, .17)], (0, -2.2, 3.87), 'glow#ff9a2a*1.2', 20)
    rod((.7, -2.0, 3.86), (.7, -1.95, 4.7), .012, 'black', .005)
    # short hood and nose
    hull([(x*.848, a, z) for x in sides() for a, z in ((-3.55, 1.5), (-5.0, 1.5), (-4.98, 2.35), (-4.8, 2.62), (-3.55, 2.68))]+[(x*.72, -4.75, 2.66) for x in sides()], y, soft=18)
    for s in sides():
        beam((s*.72, -5.02, 1.6), (0, -5.02, 2.12), .02, .2, b, (0, 0, 1))
        with at(s*.2, -4.98, 2.36):
            headlamp(.09, (0, -.02, 0), m='steel')
        headlamp(.075, (s*.72, -5.0, 1.7), m='steel', g='glow#ff5030*.9' if s > 0 else 'glow#fff0c0*1.1')
        for i in range(2):
            box(.02, .5, .8, (s*.86, -4.5+i*.56, 1.62), y, b=.005) if i < 1 else None
    # tank and battery boxes below the frame
    extr(rrect(1.9, .72, .16, 6), 3.0, (0, 0, .92), 'black', b=.03)
    for s in sides():
        for q in (-1.0, 0, 1.0):
            box(.02, .08, .74, (s*.955, q, .555), d, b=.004)
        cyl(.06, .05, (s*.96, .5, 1.05), 'paint#c8302a', axis='x', seg=16)
        with at(s*.99, 1.95, .95, (90, 0, 0)):
            lathe([(0, -.32), (.09, -.3), (.13, -.24), (.13, .24), (.09, .3), (0, .32)], m=d, seg=20)
    # plough, couplers and tail
    extr([(-1.15, .25), (1.15, .25), (1.2, 1.1), (-1.2, 1.1)], .06, (0, -5.24, 0), b, b=.012)
    for s in sides():
        beam((s*1.1, -5.3, .3), (s*.35, -5.46, .3), .03, .3, b)
        for i in range(4):
            beam((s*(.2+i*.26), -5.275, .62), (s*(.36+i*.26), -5.275, 1.04), .012, .11, 'white', (0, 0, 1))
    coupler(-5.3, -1, 1.2, False)
    coupler(5.2, 1, 1.2, False)
    box(1.72, .1, 1.6, (0, 4.8, 1.5), y, b=.02)
    for s in sides():
        headlamp(.08, (s*.5, 4.88, 2.7), (-90, 0, 0), 'steel', 'glow#d01f1f*1.2')


@asset('vehicles', 'bullet-train-nose', RL+' speed-platformer', 'high speed rail engine', after=lambda: grime('#8a8478', 1.2, .3, .1))
def _():
    rails(14)
    w, b, d = 'gloss#f2f4f5', 'gloss#1f5ab8', 'gunmetal'
    n = 48
    e = np.arange(n)*TAU/n
    Y = [-6.95, -6.8, -6.35, -5.6, -4.6, -3.6, -2.6, -1.4, 0, 3.4, 6.8]
    HW = [.12, .42, .82, 1.13, 1.33, 1.42, 1.465, 1.48, 1.48, 1.48, 1.48]
    LO = [.72, .58, .46, .39, .36, .35, .35, .35, .35, .35, .35]
    HI = [.86, 1.05, 1.32, 1.68, 2.2, 2.75, 3.14, 3.34, 3.4, 3.4, 3.4]

    def at_y(y):
        from scipy.interpolate import PchipInterpolator as Pc
        return tuple(float(Pc(Y, q)(y)) for q in (HW, LO, HI))

    def skin(y, a, off=0.):
        """Point on the body at y and section angle a (0 at the +X side, 90 at the roof)."""
        hw, lo, hi = at_y(y)
        c, s = math.cos(a), math.sin(a)
        p = .52
        return np.array([math.copysign(abs(c)**p, c)*(hw+off), y, (lo+hi)/2+math.copysign(abs(s)**p, s)*((hi-lo)/2+off)])
    ys = np.r_[np.linspace(-6.95, -2.2, 30), np.linspace(-1.9, 6.8, 22)]
    loft([[skin(y, a) for a in e] for y in ys], w, soft=60)

    def patch(y0, y1, a0, a1, m, off=.012, nu=12, nv=8, shape=None, t=0.):
        def f(u, v):
            y = y0+(y1-y0)*u
            p, q = (a0, a1) if shape is None else shape(u)
            return skin(y, p+(q-p)*v, off)
        sheet(f, nu, nv, m, t)
    # windscreen wraps over the nose
    patch(-4.72, -3.15, 0, 0, GLASS, .014, 18, 18, lambda u: (math.pi/2-1.02*math.sin(math.pi*min(1, u*1.2+.12)/2)**.8*(1-.22*u), math.pi/2+1.02*math.sin(math.pi*min(1, u*1.2+.12)/2)**.8*(1-.22*u)))
    beam(skin(-4.62, math.pi/2, .025), skin(-3.2, math.pi/2, .025), .035, .02, w)
    for s in sides():
        rod(skin(-4.75, math.pi/2-s*.35, .03), skin(-4.05, math.pi/2-s*.12, .035), .012, 'black')
        side_ = (lambda a: a) if s > 0 else (lambda a: math.pi-a)
        # window band, door, stripes
        patch(-1.75, 6.7, side_(.05), side_(.3), 'gloss#e4e8ec', .008, 30, 5)
        for i in range(8):
            y = -.55+i*.93
            sheet(lambda u, v: skin(y+(u-.5)*.66, side_(.075+.2*v), .02), 4, 4, GLASS, .012)
        for y0, y1 in ((-2.45, -1.7),):
            for u in (y0, y1):
                tube([skin(u, side_(a), .004) for a in np.linspace(-.42, .5, 14)], .014, d, 6, 0)
            sheet(lambda u, v: skin(-2.3+.45*u, side_(.08+.22*v), .02), 4, 4, GLASS, .012)
            box(.03, .16, .04, tuple(skin(-1.85, side_(-.03), .01)), 'chrome', b=.006)
        patch(-6.6, 6.75, 0, 0, b, .01, 60, 3, lambda u: (side_(-.36+.24*min(1, u*3)), side_(-.12+.09*min(1, u*3)-.18*max(0, 1-u*5))))
        patch(-6.3, 6.75, 0, 0, 'gloss#e0a82a', .011, 60, 2, lambda u: (side_(-.075+.07*min(1, u*3)-.12*max(0, 1-u*5)), side_(-.05+.07*min(1, u*3)-.12*max(0, 1-u*5))))
        # lamp clusters
        sheet(lambda u, v: skin(-6.35+.62*u, side_(.14+.3*v-.22*u*(v-.4)), .012), 8, 5, 'black', .02)
        for i in range(3):
            c = skin(-6.2+i*.17, side_(.22+.012*i), .022)
            ball(.062-.008*i, tuple(c), 'glow#f4f8ff*1.6' if i < 2 else 'glow#ff4a30*1.2', s=(1, 1, 1), seg=16, rows=10)
        # skirt panels over the bogies, with latches
        for i in range(7):
            y = -2.6+i*1.42
            box(.03, 1.36, .4, (s*1.45, y, .22), w, b=.008)
            screws([(s*1.466, y+q*.58, .52) for q in sides()], .018, (s, 0, 0))
            if i in (1, 5):
                louvres(.7, .2, 5, (s*1.466, y, .3), (0, 0, s*90), d, depth=.02)
    for i, y in enumerate((-4.35, -3.15, 3.9, 5.1)):
        wheelset(y, .4, d, n=i+1)
    for y in (-3.75, 4.5):
        box(1.9, 2.0, .2, (0, y, .55), d, b=.03)
    box(2.2, 11, .3, (0, 1.2, .32), d, b=.04)
    # nose hatch seams and coupler cover
    for a in (-.12, .12):
        tube([skin(y, math.pi/2+a*(1+.0*y), .003) for y in np.linspace(-6.85, -5.3, 14)], .007, d, 6, 0)
    tube([skin(-5.3, a, .003) for a in np.linspace(math.pi/2-.12, math.pi/2+.12, 6)], .007, d, 6, 0)
    extr([(-.8, .16), (.8, .16), (.95, .42), (-.95, .42)], .08, (0, -5.95, 0), d, b=.02)
    # pantograph and roof fairings
    rbox(1.5, 2.6, .2, .09, (0, 2.6, 3.33), w)
    rbox(1.3, 1.1, .16, .07, (0, 5.4, 3.35), w)
    for s in sides():
        louvres(.9, .1, 4, (s*.652, 5.4, 3.37), (0, 0, s*90), d, depth=.015)
        rod((s*.42, 1.9, 3.55), (s*.3, 3.3, 3.95), .022, d)
        rod((s*.3, 3.3, 3.95), (s*.36, 2.2, 4.42), .018, d)
        for y in (1.9, 3.2):
            lathe([(.05, 0), (.075, .02), (.05, .04), (.075, .06), (.05, .08), (.04, .1), (0, .1)], (s*.5, y, 3.5), 'ceramic#8a4a34', 16)
    rod((-.3, 3.3, 3.95), (.3, 3.3, 3.95), .02, d)
    for y in (2.12, 2.28):
        tube([(-.75, y, 4.36), (-.55, y, 4.44), (.55, y, 4.44), (.75, y, 4.36)], .018, 'copper', 8, 3)
    text('S-700', .24, (1.505, 5.2, 1.52), b, (0, 0, 90), t=.02)
    text('S-700', .24, (-1.505, 5.2, 1.52), b, (0, 0, -90), t=.02)
    extr(rrect(1.1, 2.1, .1, 4), .08, (0, 6.83, 1.75), d, b=.02)


@asset('vehicles', 'passenger-carriage-red', RL, 'train railway coach', after=lambda: grime('#6a5a48', 1.8, .45))
def _():
    rails(10.4)
    r, c, g, d = 'paint#9a2a2a', 'paint#ecdcb8', 'gold', 'gunmetal'
    bogie(-3.35, 1.15, .42, 1)
    bogie(3.35, 1.15, .42, 3)
    box(2.4, 9.6, .16, (0, 0, 1.05), d, b=.015)
    for s in sides():
        # truss rods, battery and tanks under the floor
        tube([(s*.75, -2.3, 1.05), (s*.75, -1.2, .62), (s*.75, 1.2, .62), (s*.75, 2.3, 1.05)], .025, 'iron', 7, 0)
        for y in (-1.2, 1.2):
            box(.07, .07, .4, (s*.75, y, .64), 'iron', b=.01)
    box(1.1, 1.1, .36, (0, -.2, .66), d, b=.03)
    with at(0, 1.2, .82, (90, 0, 0)):
        lathe([(0, -.55), (.14, -.53), (.2, -.45), (.2, .45), (.14, .53), (0, .55)], m='black', seg=22)
    n, L, W = 9, 9.4, 1.25
    ys = [-3.62+i*.905 for i in range(n)]
    holes = []
    for y in ys:
        a = np.linspace(0, math.pi, 9)
        holes.append(np.vstack([[(y-.32, 2.32), (y+.32, 2.32)], np.c_[y+.32*np.cos(a), 2.88+.12*np.sin(a)]]))
    for s in sides():
        extr([(-L/2, 1.2), (L/2, 1.2), (L/2, 3.4), (-L/2, 3.4)], .07, (s*(W-.035), 0, 0), r, 'yz', b=.01, holes=holes)
        for h, y in zip(holes, ys):
            extr(inset(h, -.045), .05, (s*(W+.004), 0, 0), 'oak', 'yz', b=.01, holes=[inset(h, .012)])
            extr(h, .012, (s*(W-.03), 0, 0), GLASS, 'yz', b=0)
            box(.035, .62, .03, (s*W, y, 2.72), 'oak', b=.005)
            # panelled dado with gilt lining below each window
            extr(rrect(.72, .74, .03, 3, y, 1.78), .02, (s*(W+.004), 0, 0), r, 'yz', b=.006)
            extr(rrect(.64, .66, .03, 3, y, 1.78), .024, (s*(W+.004), 0, 0), g, 'yz', b=.002, holes=[rrect(.61, .63, .025, 3, y, 1.78)])
        for z, h in ((1.26, .05), (2.2, .045), (3.1, .04), (3.3, .06)):
            box(.04, L, h, (s*(W+.008), 0, z), g if h < .05 else r, b=.006)
        text('GRAND CENTRAL', .13, (s*(W+.002), 0, 3.15), g, (0, 0, s*90), t=.014)
        # doors and steps at both ends
        for k in sides():
            y = k*4.36
            box(.05, .56, 2.0, (s*(W+.005), y, 1.24), 'paint#7a2020', b=.01)
            extr(rrect(.36, .68, .05, 4, y, 2.72), .07, (s*(W+.005), 0, 0), GLASS, 'yz', b=.004)
            extr(rrect(.42, .74, .06, 4, y, 2.72), .066, (s*(W+.005), 0, 0), 'oak', 'yz', b=.006, holes=[rrect(.35, .67, .05, 4, y, 2.72)])
            extr(rrect(.38, .8, .04, 4, y, 1.76), .062, (s*(W+.005), 0, 0), 'paint#8a2626', 'yz', b=.006)
            handrail([(s*(W+.09), y-k*.33, 1.6), (s*(W+.09), y-k*.33, 2.6)], .017, g)
            box(.05, .03, .09, (s*(W+.05), y-k*.2, 2.16), g, b=.008)
            for i in range(3):
                box(.3, .52, .035, (s*(1.12+.07*(2-i)), y, .5+i*.27), 'oak', b=.006)
            for q in sides():
                box(.04, .03, .75, (s*1.14, y+q*.27, .48), d, b=.005)
    for k in sides():
        extr([(-W, 1.2), (W, 1.2), (W, 3.4), (-W, 3.4)], .07, (0, k*(L/2-.035), 0), r, b=.01)
        extr(rrect(.95, 2.0, .06, 4, 0, 2.3), .16, (0, k*(L/2+.05), 0), 'black', b=.02)
        for i in range(4):
            extr(rrect(1.0, 2.05, .07, 4, 0, 2.3), .022, (0, k*(L/2+.03+i*.036), 0), 'leather#3a3430', b=.008, holes=[rrect(.9, 1.95, .05, 4, 0, 2.3)])
        for x in sides():
            extr(rrect(.42, .7, .05, 4, x*.85, 2.7), .03, (0, k*(L/2+.005), 0), GLASS, b=.004)
            headlamp(.06, (x*.95, k*(L/2+.02), 2.1), (90*-k, 0, 0), 'brass', 'glow#d01f1f*1.1')
        coupler(k*4.8, k, 1.05)
    # clerestory roof with ribs and ventilators
    a = np.linspace(0, math.pi, 21)
    o = np.c_[1.32*np.sign(np.cos(a))*np.abs(np.cos(a))**.7, .34*np.sin(a)**.8]
    extr(np.vstack([[(-1.32, -.05), (1.32, -.05)], o]), 9.65, (0, 0, 3.42), 'paint#3f444a', b=.02)
    extr(np.vstack([[(-.55, 0), (.55, 0)], np.c_[.6*np.cos(np.linspace(0, math.pi, 13)), .24+.1*np.sin(np.linspace(0, math.pi, 13))]]), 8.6, (0, 0, 3.68), 'paint#3f444a', b=.015)
    for s in sides():
        for i in range(12):
            box(.03, .46, .13, (s*.578, -3.85+i*.7, 3.77), 'glow#ffd890*.7', b=.004)
        tube([(s*1.33, -4.8, 3.4), (s*1.33, 4.8, 3.4)], .028, 'paint#3f444a', 8, 0)
    for i in range(6):
        with at(0, -3.5+i*1.4, 4.0):
            lathe([(.05, 0), (.05, .08), (.13, .09), (.14, .12), (.08, .19), (0, .2)], m=d, seg=20)


@asset('vehicles', 'freight-wagon-box', RL, 'train railway boxcar cargo', after=lambda: grime('#7a6a54', 2., .5))
def _():
    rails(8.4)
    w, d, k_ = 'wood~.55#8a4a30', 'gunmetal', 'iron'
    bogie(-2.5, 1.05, .4, 1)
    bogie(2.5, 1.05, .4, 3)
    box(2.24, 7.9, .1, (0, 0, 1.07), 'walnut', b=.01)
    for s in sides():
        extr([(-4.0, .92), (4.0, .92), (4.0, 1.18), (-4.0, 1.18)], .07, (s*1.17, 0, 0), d, 'yz', b=.012)
        rivets([(s*1.208, y, z) for y in np.linspace(-3.9, 3.9, 28) for z in (.97, 1.13)], .012, (s, 0, 0), d, 6)
        tube([(s*.6, -1.9, 1.02), (s*.6, -1.0, .62), (s*.6, 1.0, .62), (s*.6, 1.9, 1.02)], .025, k_, 7, 0)
    box(2.3, 7.7, 2.3, (0, 0, 1.2), 'wood#4a2a1c', b=0)
    for s in sides():
        for i in range(27):
            y = -3.77+i*.29
            if not -.95 < y < 1.25:
                box(.05, .275, 2.4+rand(-.01, .01), (s*(1.19+rand(0, .008)), y, 1.185), w, b=.008, grain='z')
        # steel posts, diagonals and rivets
        for y in (-3.86, -2.45, -1.05, 1.35, 2.62, 3.86):
            box(.05, .12, 2.44, (s*1.235, y, 1.16), k_, b=.008)
            rivets([(s*1.262, y, z) for z in np.linspace(1.26, 3.5, 8)], .016, (s, 0, 0), k_, 6)
        for a, b in (((-2.45, 3.5), (-3.86, 1.25)), ((-2.45, 3.5), (-1.05, 1.25)), ((1.35, 1.25), (2.62, 3.5)), ((3.86, 1.25), (2.62, 3.5))):
            beam((s*1.232, *a), (s*1.232, *b), .035, .09, k_, (0, 1, 0))
        for z in (1.17, 3.5):
            box(.06, 7.84, .09, (s*1.236, 0, z), k_, b=.008)
        # sliding door on a track, with rollers and hasp
        with node('door_l' if s > 0 else 'door_r', s*1.29, .15, 1.2):
            for i in range(7):
                box(.05, .285, 2.28, (0, -.87+i*.29, 0), w, b=.008, grain='z')
            for z in (.06, 1.08, 2.14):
                box(.035, 2.0, .1, (s*.035, 0, z), k_, b=.006)
                rivets([(s*.054, y, z+.05) for y in np.linspace(-.9, .9, 7)], .014, (s, 0, 0), k_, 6)
            for y in sides():
                box(.036, .1, 2.24, (s*.036, y*.95, .02), k_, b=.006)
            for q in (0, 1):
                beam((s*.034, -.9, .16+q*1.02), (s*.034, .9, 1.08+q*1.02), .03, .08, k_, (0, 1, 0))
            box(.05, .06, .3, (s*.07, .78, .85), 'steel', b=.01)
            for y in sides():
                box(.03, .1, .24, (s*.02, y*.7, 2.2), k_, b=.008)
                cyl(.06, .03, (s*.03, y*.7, 2.42), 'steel', axis='x', seg=16)
        box(.05, 4.4, .06, (s*1.3, 1.2, 3.55), k_, b=.008)
        box(.09, 4.4, .035, (s*1.31, 1.2, 1.12), k_, b=.006)
        for y in np.linspace(-.8, 3.3, 6):
            box(.12, .05, .08, (s*1.27, y, 3.54), k_, b=.008)
        for i in range(6):
            tube([(s*1.24, -3.76, 1.32+i*.4), (s*1.31, -3.74, 1.32+i*.4), (s*1.31, -3.36, 1.32+i*.4), (s*1.24, -3.34, 1.32+i*.4)], .015, 'steel', 7, 0)
        tube([(s*1.2, -3.8, .92), (s*1.2, -3.8, .55), (s*1.2, -3.3, .55), (s*1.2, -3.3, .92)], .022, k_, 7, 0)
        box(.02, .46, .3, (s*1.235, -1.45, 2.99), 'paper', b=.003)
        text('4072', .11, (s*1.25, -1.45, 3.08), 'black', (0, 0, s*90), t=.012)
    for k in sides():
        for i in range(8):
            box(2.36, .05, .28, (0, k*3.87, 1.18+i*.293), w, b=.008, grain='x')
        extr([(-1.18, 0), (1.18, 0), (0, .34)], .05, (0, k*3.87, 3.53), w, b=.008)
        for x in (-1.14, -.4, .4, 1.14):
            box(.1, .05, 2.4, (x, k*3.915, 1.16), k_, b=.008)
        coupler(k*4.0, k, 1.05, False)
        # brake wheel
        if k > 0:
            rod((.75, 4.03, 1.1), (.75, 4.03, 3.75), .02, 'steel')
            torus(.2, .016, (.75, 4.03, 3.75), k_, seg=26, seg2=7)
            for a in range(3):
                q = a*math.pi/3
                rod((.75-.2*math.cos(q), 4.03-.2*math.sin(q), 3.75), (.75+.2*math.cos(q), 4.03+.2*math.sin(q), 3.75), .011, k_)
    # sheet-metal roof with standing seams and a plank walkway
    al = math.degrees(math.atan2(.34, 1.3))
    for s in sides():
        with at(0, 0, 3.92, (0, s*al, 0)):
            box(1.38, 8.06, .04, (s*.69, 0, 0), 'paint#4a4f55', b=.008)
            for i in range(14):
                box(1.36, .035, .035, (s*.69, -3.9+i*.6, .035), 'paint#4a4f55', b=.008)
    for i in range(3):
        box(.17, 7.9, .04, ((i-1)*.19, 0, 4.02), 'driftwood', b=.006, grain='y')
    for i in range(9):
        box(.66, .06, .09, (0, -3.7+i*.925, 3.94), k_, b=.008)


@asset('vehicles', 'tanker-wagon-oil', RL, 'train railway cargo fuel', after=lambda: grime('#6a5c48', 2.2, .45))
def _():
    rails(8.6)
    t, d, zc = 'gloss#23262b', 'gunmetal', 2.3
    bogie(-2.6, 1.05, .4, 1)
    bogie(2.6, 1.05, .4, 3)
    for s in sides():
        extr([(-4.1, .92), (4.1, .92), (4.1, 1.18), (-4.1, 1.18)], .07, (s*.95, 0, 0), d, 'yz', b=.012)
        rivets([(s*.988, y, 1.05) for y in np.linspace(-3.95, 3.95, 30)], .013, (s, 0, 0), d, 6)
    for y in np.linspace(-4.05, 4.05, 9):
        box(1.9, .1, .2, (0, y, .94), d, b=.012)
    # shell with dished ends, weld seams and riveted straps
    with at(0, 0, zc, (-90, 0, 0)):
        lathe([(0, -3.84), (.3, -3.82), (.65, -3.74), (.95, -3.58), (1.09, -3.4), (1.15, -3.2), (1.15, -1.6), (1.15, 0), (1.15, 1.6), (1.15, 3.2), (1.09, 3.4), (.95, 3.58), (.65, 3.74), (.3, 3.82), (0, 3.84)], m=t, seg=60, soft=60)
        for z in (-3.18, -1.07, 1.07, 3.18):
            torus(1.151, .011, (0, 0, z), t, seg=60, seg2=6)
        rivets([(1.152*math.cos(a), 1.152*math.sin(a), z+q) for z in (-3.18, 3.18) for q in (-.06, .06) for a in np.arange(30)*TAU/30], .013, lambda p: p*[1, 1, 0], t, 6)
    for y in (-2.6, 0, 2.6):
        a = np.radians(np.linspace(-150, -30, 19))
        extr(np.vstack([np.c_[1.15*np.cos(a), 1.15*np.sin(a)], [(.95, -1.12), (-.95, -1.12)]]), .22, (0, y, zc), d, b=.015)
        q = np.radians(np.linspace(-30, 210, 40))
        extr(np.vstack([np.c_[1.175*np.cos(q), 1.175*np.sin(q)], np.c_[1.148*np.cos(q[::-1]), 1.148*np.sin(q[::-1])]]), .1, (0, y, zc), 'steel', b=.004, soft=40)
        for s in sides():
            box(.12, .14, .14, (s*1.05, y, zc-.62), d, b=.015)
            bolts([(s*1.05, y+k*.035, zc-.48) for k in sides()], .02)
    # dome, manway, valves, vent
    lathe([(.52, 0), (.48, .06), (.46, .12), (.46, .3), (.5, .32), (.5, .36), (.46, .4), (.3, .45), (0, .47)], (0, 0, 3.4), t, 38)
    bolts([(.48*math.cos(a), .48*math.sin(a), 3.76) for a in np.arange(14)*TAU/14], .018)
    lathe([(.18, 0), (.18, .05), (.15, .07), (0, .08)], (0, 0, 3.85), 'steel', 24)
    torus(.1, .014, (0, 0, 3.97), 'paint#c8302a', seg=22, seg2=7)
    rod((0, 0, 3.9), (0, 0, 3.98), .015, 'steel')
    for x in sides():
        lathe([(.05, 0), (.05, .1), (.07, .12), (.07, .16), (.03, .2), (.03, .26), (0, .27)], (x*.3, 0, 3.82), 'brass', 16)
    # walkway and rails round the dome
    for s in sides():
        box(.34, 2.1, .03, (s*.72, 0, 3.36), 'steel', (0, s*0, 0), b=.005)
        for y in (-.95, 0, .95):
            beam((s*.8, y, 3.36), (s*.98, y, 2.95), .04, .04, d)
        for y in (-1.02, 0, 1.02):
            rod((s*.87, y, 3.38), (s*.87, y, 4.1), .018, 'white', seg=8)
        for z in (3.75, 4.1):
            rod((s*.87, -1.02, z), (s*.87, 1.02, z), .018, 'white', seg=8)
        # curved ladder
        q = [(1.0, .75), (1.27, 1.5), (1.32, 2.3), (1.2, 2.95), (.9, 3.4)]
        P = spline(q, 5)
        for k in sides():
            tube([(s*x, k*.22, z) for x, z in P], .022, 'white', 8, 0)
        for i in range(9):
            p = P[int(1+i*(len(P)-2)/8.5)]
            rod((s*p[0], -.22, p[1]), (s*p[0], .22, p[1]), .015, 'white', seg=7)
        handrail([(s*1.24, y, 2.05) for y in (-3.3, -2.0, -.7)], .02, 'white')
        handrail([(s*1.24, y, 2.05) for y in (.7, 2.0, 3.3)], .02, 'white')
        # sign panels that follow the shell
        for y0, y1, m, z0, z1 in ((.55, 2.45, 'paint#e8a020', -.12, .5), (-2.35, -.55, 'white', .03, .36)):
            sheet(lambda u, v: (s*1.157*math.cos(z0+(z1-z0)*v), y0+(y1-y0)*(u if s > 0 else 1-u), zc+1.157*math.sin(z0+(z1-z0)*v)), 4, 6, m, .01)
        with at(s*1.158, 1.5, zc+.02, (0, 0, s*90)):
            with at(rot=(-10, 0, 0)):
                text('OIL', .4, (0, -.012, .02), 'black', t=.02)
        with at(s*1.175, -1.45, zc+.1, (0, 0, s*90)):
            with at(rot=(-10, 0, 0)):
                text('T-317', .2, (0, 0, .0), 'black', t=.03)
        with at(s*1.15, 2.98, 2.42, (0, 0, s*90)):
            extr([(0, -.17), (.17, 0), (0, .17), (-.17, 0)], .02, (0, -.0, 0), 'paint#e8402a', b=.004)
    # bottom outlet and pipework
    lathe([(.14, 0), (.14, .3), (.18, .32), (.18, .38)], (0, 0, .8), d, 22)
    cyl(.08, 1.7, (0, 0, .82), 'steel', axis='x', seg=18)
    for s in sides():
        lathe([(.08, 0), (.13, .0), (.13, .05), (.1, .06), (.1, .12), (0, .13)], (s*.85, 0, .82), 'paint#c8302a', 20, (0, s*90, 0))
        torus(.12, .013, (s*.55, 0, 1.0), 'paint#c8302a', seg=22, seg2=7)
    for k in sides():
        coupler(k*4.1, k, 1.05)


@asset('vehicles', 'mine-cart-ore', RL+' dungeon-crawler endless-runner', 'mining rail trolley gold')
def _():
    d, ru = 'gunmetal', 'rust#7a5a48'
    o = mirror2([(.04, 0), (.04, .008), (.01, .02), (.008, .048), (.022, .056), (.022, .07)])
    for s in sides():
        extr(o, 2.4, (s*.36, 0, 0), 'steel#8a7468', b=0, grain='y')
    for i in range(5):
        y = -.96+i*.48
        box(1.05+rand(-.06, .06), .17+rand(-.02, .02), .09, (rand(-.02, .02), y, -.088), 'walnut', (0, 0, rand(-3, 3)), b=.012, grain='x')
        for s in sides():
            for k in sides():
                box(.022, .022, .05, (s*.36+k*.044, y+k*.03, .0), 'iron', (0, k*8, 0), b=.004)
    for i in range(16):
        s = rand(.04, .1)
        rock(s*1.3, s, s*.7, (rand(-.55, .55), rand(-1.15, 1.15), -.09), 'stone#6a6560', sub=1)
    n = 0
    for y in (-.4, .4):
        cyl(.035, .84, (0, y, .24), 'darksteel', axis='x', seg=14)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*.38, y, .24):
                with at(rot=(0, s*90, 0)):
                    lathe([(.14, -.03), (.17, -.028), (.17, .022), (.165, .028), (.14, .03)], m='steel', seg=28)
                    lathe([(.14, -.045), (.195, -.043), (.198, -.034), (.17, -.026)], m='steel', seg=28)
                    for _i in ring(6, 0):
                        extr([(.03, -.022), (.145, -.016), (.145, .016), (.03, .022)], .022, (0, 0, -.012), 'iron', 'xy', b=.004)
                    lathe([(0, -.04), (.05, -.04), (.052, .03), (.036, .042), (.036, .06), (0, .062)], m='iron', seg=20)
                    bolts([(0, 0, .06)], .017)
    # chassis with springs, axle boxes and a brake
    for s in sides():
        extr([(-.62, .3), (.62, .3), (.62, .38), (-.62, .38)], .05, (s*.27, 0, 0), 'walnut', 'yz', b=.008)
        for y in (-.4, .4):
            box(.07, .13, .15, (s*.27, y, .17), 'iron', b=.014)
            bolts([(s*.306, y+k*.04, .27) for k in sides()], .011, (s, 0, 0))
    for y in (-.56, 0, .56):
        box(.6, .07, .07, (0, y, .32), 'walnut', b=.008)
    beam((.33, .1, .3), (.6, -.16, .84), .03, .02, 'iron', (0, 1, 0))
    grip(.02, .12, (.598, -.158, .83), 'leather#3e2a1c', 5, (0, 27, -40))
    # flared tub of riveted plates with angle-iron corners
    A = np.array([(-.36, -.52, .4), (.36, -.52, .4), (.36, .52, .4), (-.36, .52, .4)])
    B = np.array([(-.5, -.72, .98), (.5, -.72, .98), (.5, .72, .98), (-.5, .72, .98)])
    for i in range(4):
        a, b, c, e = A[i], A[(i+1) % 4], B[(i+1) % 4], B[i]
        L = lambda u, v: (a+(b-a)*u)*(1-v)+(e+(c-e)*u)*v
        nr = np.cross(b-a, e-a)
        nr = nr/np.linalg.norm(nr)
        k = 3 if i % 2 else 2
        sd = int(S.rng.integers(1000))
        for j in range(k):
            sheet(lambda u, v: L((j+u)/k, v)+nr*(.006*(j % 2)-.02*math.sin(math.pi*v)*math.sin(math.pi*(j+u)/k*2+sd) if .02 < v < .98 else 0), 6, 6, ru, .024)
            if j:
                beam(L(j/k, .02)+nr*.02, L(j/k, .98)+nr*.02, .055, .018, 'iron', nr)
                rivets([L(j/k, v)+nr*.03 for v in np.linspace(.1, .9, 6)], .011, nr, 'iron', 8)
        for v in (.07, .5):
            beam(L(.01, v)+nr*.018, L(.99, v)+nr*.018, .05, .016, 'iron', nr)
            rivets([L(u, v)+nr*.028 for u in np.linspace(.06, .94, 9 if i % 2 else 7)], .011, nr, 'iron', 8)
        beam(a, e, .06, .06, 'iron', nr+[0, 0, .01])
    box(.74, 1.06, .04, (0, 0, .385), ru, b=.006)
    tube([tuple(p) for p in B], .032, 'iron', 8, 0, True)
    for y in sides():
        tube([(-.12, y*.7, .83), (-.12, y*.8, .85), (.12, y*.8, .85), (.12, y*.7, .83)], .014, 'iron', 8, 3)
        tube([(0, y*.56, .33), (0, y*.75, .33), (0, y*.8, .37), (0, y*.77, .4)], [.022, .02, .014, .006], 'iron', 8, 4)
    # heaped ore with gold nuggets and veins
    for i in range(58):
        a, k = i*2.39996, math.sqrt((i+.5)/58)
        q = rand(.13, .23)*(1.1-.3*k)
        rock(q, q*rand(.8, 1.1), q*.8, (.42*k*math.cos(a), .62*k*math.sin(a), .8+.24*(1-k*k)), 'stone#6a6560' if i % 3 else 'stone#57534f', (rand(-25, 25), rand(-25, 25), rand(0, 180)), sub=1 if i % 2 else 2)
    for i in range(22):
        a, k = i*2.39996+1, math.sqrt((i+.5)/22)*.9
        q = rand(.05, .11)
        blob(q*.5, (.42*k*math.cos(a), .62*k*math.sin(a), .96+.24*(1-k*k)), 'gold', (1.2, 1, .8), (rand(0, 90), rand(0, 90), 0), n=.16, freq=2.6, sub=2)


@asset('vehicles', 'tram-city-vintage', RL+' open-world-crime-sandbox', 'streetcar trolley public transport', after=lambda: grime('#6a5e4c', 1.5, .4))
def _():
    rails(9.4, ties=False)
    for s in sides():
        box(.3, 9.4, .03, (s*.72, 0, -.03), 'stone#77777a', b=0)
    g, c, d, gd = 'paint#2f6a4a', 'paint#f0e6cc', 'gunmetal', 'gold'
    for i, y in enumerate((-1.35, 1.35)):
        wheelset(y, .36, d, n=i+1)
    # truck frame between the wheels
    for s in sides():
        extr(spline([(-2.1, .46), (-1.9, .64), (-.8, .62), (0, .54), (.8, .62), (1.9, .64), (2.1, .46), (1.75, .3), (1.0, .3), (.5, .42), (-.5, .42), (-1.0, .3), (-1.75, .3)], 3, True), .06, (s*.94, 0, 0), d, 'yz', b=.01)
        for y in (-1.35, 1.35):
            box(.1, .26, .26, (s*.95, y, .35), d, b=.02)
            lathe([(0, 0), (.08, 0), (.08, .02), (.05, .035), (0, .04)], (s*1.0, y, .48), 'steel', 18, (0, s*90, 0))
            for k in sides():
                spring(s*.95, y+k*.3, .5, .05, .16)
    box(2.16, 7.9, .2, (0, 0, .62), d, b=.02)
    # lower body: rounded ends, panelling and gilt lines
    W, L = 1.15, 4.1

    def plan(k=0., n=9):
        return rrect(2*W+2*k, 2*L+2*k, .34+k, n)
    extr(plan(), .92, (0, 0, .82), g, 'xy', b=.01)
    extr(plan(.02), .07, (0, 0, .8), g, 'xy', b=.015)
    extr(plan(.028), .06, (0, 0, 1.72), c, 'xy', b=.015)
    extr(plan(-.12), .02, (0, 0, 1.77), 'oak', 'xy', b=0)
    for z in (.95, 1.62):
        tube(np.c_[plan(.002), np.full(36, z)], .009, gd, 6, 0, True)
    # window posts and glass, open so the seats show
    ys = [-2.62+i*.905 for i in range(8)]
    for s in sides():
        for y in ys:
            box(.09, .11, .92, (s*(W-.05), y, 1.76), c, b=.012)
        box(.03, 7*.905, .5, (s*(W-.05), .55, 1.8), 'glass', b=0)
        box(.05, 6.4, .05, (s*(W-.05), .55, 2.3), c, b=.008)
        for i in range(7):
            box(.02, .74, .26, (s*(W-.05), ys[i]+.452, 2.38), 'glow#ffe2a8*.5', b=.004)
            box(.03, .8, .035, (s*(W-.02), ys[i]+.452, 1.79), 'oak', b=.006)
        # folding doors at the front
        for q in (0, 1):
            y = -3.62+q*.42
            box(.05, .4, 1.98, (s*(W+.012), y+.1, .7), c, b=.012)
            extr(rrect(.28, .86, .04, 4, y+.1, 2.14), .06, (s*(W+.012), 0, 0), GLASS, 'yz', b=.004)
            extr(rrect(.26, .5, .03, 4, y+.1, 1.2), .058, (s*(W+.012), 0, 0), g, 'yz', b=.005)
        handrail([(s*(W+.08), -3.86, 1.1), (s*(W+.08), -3.86, 2.2)], .017, 'brass')
        handrail([(s*(W+.08), -2.96, 1.1), (s*(W+.08), -2.96, 2.2)], .017, 'brass')
        for i in range(2):
            box(.28, .86, .035, (s*(1.2-.02*i), -3.4, .36+i*.25), 'oak', b=.006)
        text('CITY TRAMWAYS', .2, (s*(W+.006), .7, 1.18), gd, (0, 0, s*90), t=.012)
        louvres(.6, .16, 4, (s*(W+.004), 3.2, 1.0), (0, 0, s*90), g, depth=.02)
        # benches inside
        for i in range(6):
            y = -1.9+i*.9
            box(.72, .4, .05, (s*.62, y, 1.8), 'oak', b=.01)
            for k in range(3):
                box(.72, .02, .09, (s*.62, y+.2, 1.8+k*.12), 'oak', b=.005)
    for k in sides():
        with at(rot=(0, 0, 0 if k < 0 else 180)):
            for x, w in ((0, .92), (-.8, .4), (.8, .4)):
                with at(x, -L+.045+(.07 if x else 0), 1.78, (0, 0, x*22)):
                    extr(rrect(w, .82, .04, 4, 0, .43), .02, m=GLASS, b=0)
                    extr(rrect(w+.09, .92, .05, 4, 0, .43), .07, m=c, b=.012, holes=[rrect(w, .82, .04, 4, 0, .43)])
            rod((-.1, -L-.02, 1.84), (.2, -L-.02, 2.5), .01, 'black')
            headlamp(.15, (0, -L-.04, 1.32), g='glow#fff0c0*1.3')
            for s in sides():
                headlamp(.05, (s*.85, -L-.0, 1.06), m='brass', g='glow#d01f1f*1.1')
            text('7', .26, (.55, -L-.01, 1.2), gd, t=.014)
            # route box, fender and coupling
            rbox(1.0, .14, .27, .03, (0, -L-.02, 2.68), 'black')
            box(1.06, .16, .03, (0, -L-.02, 2.95), c, b=.008)
            text('CITY 7', .15, (0, -L-.095, 2.74), 'glow#ffd84a')
            box(1.7, .1, .14, (0, -L-.06, .62), d, b=.02)
            for i in range(9):
                tube([(-.8+i*.2, -L-.08, .62), (-.8+i*.2, -L-.32, .42), (-.8+i*.2, -L-.5, .2)], .016, d, 6, 2)
            tube([(-.84, -L-.5, .2), (.84, -L-.5, .2)], .024, d, 8, 0)
            tube([(0, -L-.04, .74), (0, -L-.2, .74), (0, -L-.24, .8)], [.035, .03, .012], 'steel', 8, 3)
    # curved roof with a raised deck lit by small windows
    extr(plan(.06), .1, (0, 0, 2.64), c, 'xy', b=.04)
    loft([np.c_[plan(q), np.full(36, z)] for q, z in ((.06, 2.72), (.02, 2.79), (-.14, 2.86), (-.34, 2.9))], c, soft=60)
    extr(rrect(1.5, 6.6, .3, 7), .26, (0, 0, 2.86), c, 'xy', b=.02)
    extr(rrect(1.66, 6.8, .34, 7), .06, (0, 0, 3.1), g, 'xy', b=.02)
    for s in sides():
        for i in range(10):
            box(.02, .44, .13, (s*.75, -2.7+i*.6, 2.94), GLASS, b=.004)
            box(.03, .5, .02, (s*.755, -2.7+i*.6, 3.07), 'oak', b=.003)
    for i in range(4):
        lathe([(.06, 0), (.06, .05), (.12, .07), (.1, .11), (0, .13)], (0, -2.5+i*.9, 3.15), d, 18)
    # trolley pole on its sprung base
    lathe([(.26, 0), (.26, .05), (.16, .08), (.12, .16), (0, .17)], (0, 1.0, 3.15), d, 26)
    for s in sides():
        with at(s*.09, 1.05, 3.32, (-68, 0, 0)):
            coil(.035, .009, 0, .5, 9, 'steel', 6, 9)
    rod((0, .95, 3.33), (0, 3.9, 4.7), .032, d, .02)
    for s in sides():
        lathe([(.05, 0), (.075, .008), (.06, .02), (.03, .026)], (0, 3.93, 4.74), 'brass', 20, (0, s*90, 0))
    tube([(0, 3.85, 4.66), (.0, 3.9, 4.2), (0, 4.12, 3.2), (0, 4.16, 2.0)], .008, 'rope', 6)


@asset('city', 'railway-crossing-signal', RL, 'level crossing barrier lights', after=lambda: grime('#6a5e4c', 1., .5))
def _():
    d, w, r = 'gunmetal', 'white', 'paint#c8302a'
    box(.62, .62, .16, m='concrete', b=.025)
    lathe([(.17, 0), (.17, .02), (.1, .035), (.075, .1), (.062, .13)], (0, 0, .16), d, 26)
    bolts([(.135*math.cos(a), .135*math.sin(a), .18) for a in np.arange(6)*TAU/6], .016)
    cyl(.055, 3.2, (0, 0, .2), w, seg=22)
    for i in range(3):
        lathe([(.0555, 0), (.058, .004), (.058, .146), (.0555, .15)], (0, 0, .5+i*.3), 'black', 22)
    # crossbuck with edge trim and bolts
    for a in (45, -45):
        with at(0, -.085-.032*(a > 0), 2.95, (0, a, 0)):
            extr(rrect(1.34, .2, .03, 5), .02, m=w, b=.005)
            extr(rrect(1.3, .164, .024, 5), .024, m=r, b=.002, holes=[rrect(1.265, .13, .018, 5)])
            for s in sides():
                extr(rrect(.26, .12, .01, 4, s*.49, 0), .026, m=r, b=.002)
    bolts([(0, -.132, 2.95)], .028, (0, -1, 0))
    box(.12, .07, .3, (0, -.045, 2.8), d, b=.012)
    # lamps: target board, hood, ribbed lens; the second pair sits below
    cyl(.035, .92, (0, 0, 2.2), d, axis='x', seg=16)
    lathe([(.09, -.06), (.09, .06), (.06, .07)], (0, 0, 2.2), d, 20)
    for s in sides():
        with at(s*.36, -.05, 2.2, (90, 0, 0)):
            lathe([(0, -.11), (.09, -.1), (.12, -.04), (.13, 0), (.25, 0), (.255, .008), (.25, .016), (.135, .018), (.128, .03), (0, .03)], m='black', seg=36)
            m = 'glow#ff3020*1.4' if s > 0 else 'gem#8a1a14'
            lathe([(0, .028), (.122, .03), (.115, .05), (.07, .068), (0, .074)], m=m, seg=30)
            for q in (.045, .08, .108):
                torus(q, .0035, (0, 0, .069-.24*q*q*6.2*.6), m, seg=26, seg2=6)
        n = 14
        a = np.radians(np.linspace(-20, 200, n))
        with at(s*.36, -.05, 2.2):
            sheet(lambda u, v: (.134*math.cos(math.radians(-20+220*u)), -.02-.2*v*(.45+.55*math.sin(math.radians(max(0, min(180, -20+220*u))))), .134*math.sin(math.radians(-20+220*u))), 18, 3, 'black', .006)
    # bell
    lathe([(.0, 0), (.05, 0), (.06, .02), (.05, .05), (0, .05)], (0, 0, 3.4), d, 20)
    lathe([(.15, 0), (.152, .012), (.135, .03), (.115, .085), (.07, .13), (.02, .145), (0, .145)], (0, 0, 3.45), 'brass', 30, sm=2)
    ball(.022, (0, 0, 3.61), 'steel', seg=12, rows=8)
    tube([(.05, .02, .25), (.075, .03, 1.4), (.07, .02, 2.15)], .012, 'rubber', 7)
    # gate mechanism cabinet
    rbox(.36, .32, .85, .03, (0, .33, .1), d)
    extr(rrect(.28, .5, .02, 4), .012, (0, .497, .6), d, b=.004)
    louvres(.18, .1, 4, (0, .5, .25), (0, 0, 180), d, depth=.012)
    box(.02, .02, .06, (.1, .51, .55), 'steel', b=.004)
    text('DANGER', .035, (-.183, .33, .72), 'paint#f2b61c', (0, 0, -90), t=.004)
    with node('barrier', 0, .2, 1.0, (0, 0, 0)):
        lathe([(0, -.2), (.1, -.2), (.12, -.18), (.12, .18), (.1, .2), (0, .2)], (0, .13, 0), d, 26, (90, 0, 0))
        bolts([(.075*math.cos(a), -.07, .075*math.sin(a)) for a in np.arange(6)*TAU/6], .014, (0, -1, 0))
        for y in (-.04, .3):
            extr(spline([(-.75, -.1), (-.7, .1), (-.2, .1), (.2, .06), (.35, .035), (.35, -.035), (.2, -.06), (-.2, -.12)], 3, True), .035, (0, y, 0), d, b=.008) if y < 0 else None
        rbox(.34, .16, .26, .03, (-.62, -.01, -.13), d)
        rivets([(-.62+k*.12, -.092, q) for k in sides() for q in (-.08, .08)], .013, (0, -1, 0), 'steel')
        for i in range(10):
            z = .066-.0028*i
            box(.402, .05, z*2, (.5+i*.4, -.04, 0), r if i % 2 else w, c=True, b=.006)
        box(.02, .058, .1, (4.31, -.04, 0), 'rubber', c=True, b=.006)
        # hanging skirt rods and lamps
        for i in range(15):
            rod((.55+i*.26, -.04, -.03), (.55+i*.26, -.04, -.42), .009, 'steel', seg=7)
        rod((.5, -.04, -.42), (4.24, -.04, -.42), .011, r)
        for x in (1.3, 2.7, 4.2):
            lathe([(.045, 0), (.05, .01), (.05, .025), (.04, .03)], (x, -.04, .055), d, 18)
            lathe([(.04, 0), (.038, .05), (.02, .075), (0, .08)], (x, -.04, .08), 'glow#ff3020*1.3', 18)


@asset('buildings', 'railway-station-small', RL, 'train platform building')
def _():
    br, tr, w, d = 'brick', 'paint#2f5a4a', 'white', 'blackiron'
    # platform with coping stones, tactile strip and ramp
    box(11.94, 5.54, .84, m='brick#9a6a52', b=.01)
    box(11.6, 4.7, .06, (0, .4, .83), 'concrete', b=.005)
    for i in range(20):
        box(.59, .5, .12, (-5.705+i*.6, -2.6, .8), 'stone#b4b0a6', b=.015)
    for i in range(20):
        for y in (2.68,):
            box(.59, .3, .1, (-5.705+i*.6, y, .81), 'stone#b4b0a6', b=.012)
    box(11.8, .1, .012, (0, -2.2, .888), 'paint#e8c040', b=.003)
    zp = .89
    # building shell with openings
    X = (-2.5, -1.4, 1.4, 2.5)
    W, H = 6.4, 3.0

    def arch(x, w_, z0, z1, n=9):
        a = np.linspace(0, math.pi, n)
        return np.vstack([[(x-w_/2, z0), (x+w_/2, z0)], np.c_[x+w_/2*np.cos(a), z1+w_*.18*np.sin(a)]])
    wins = [arch(x, .72, .85, 2.15) for x in X]
    dr = arch(0, 1.3, .02, 2.25)
    with at(0, 0, zp):
        extr([(-W/2, 0), (W/2, 0), (W/2, H), (-W/2, H)], .24, (0, -.28, 0), br, b=0, holes=wins+[dr])
        extr([(-W/2, 0), (W/2, 0), (W/2, H), (-W/2, H)], .24, (0, 2.47, 0), br, b=0)
        for s in sides():
            sw = [arch(y, .72, .85, 2.15) for y in (.45, 1.75)]
            extr([(-.39, 0), (2.58, 0), (2.58, H), (1.1, H+1.5), (-.39, H)], .24, (s*(W/2-.12), 0, 0), br, 'yz', b=0, holes=sw)
            for h, y in zip(sw, (.45, 1.75)):
                sash(h, y, (s*(W/2-.12), 0, 0), 90*s, .72, w)
            torus(.26, .05, (s*(W/2), 1.1, H+.55), 'stone#cfc8b8', axis='x', seg=26, seg2=7)
            cyl(.25, .06, (s*(W/2-.02), 1.1, H+.55), GLASS, axis='x', seg=24)
            # stone quoins
            for i in range(9):
                box(.3 if i % 2 else .42, .05, .3, (s*(W/2-.14), -.4, .02+i*.333), 'stone#cfc8b8', b=.012)
                box(.05, .42 if i % 2 else .3, .3, (s*W/2, -.24, .02+i*.333), 'stone#cfc8b8', b=.012)
        box(W+.1, 3.1, .3, (0, 1.1, 0), 'stone#b4b0a6', b=.02)
        box(6.1, 2.6, .02, (0, 1.1, .3), 'oak', b=0)
        for h, x in zip(wins, X):
            sash(h, x, (0, -.28, 0), 0, .72, w, lit=True)
        # double door
        for s in sides():
            box(.6, .06, 2.1, (s*.31, -.26, .02), tr, b=.008)
            extr(rrect(.4, .85, .03, 4, s*.31, 1.55), .08, (0, -.26, 0), 'glow#ffe0a0*.4', b=.004)
            extr(rrect(.42, .62, .03, 4, s*.31, .5), .075, (0, -.26, 0), 'paint#3a6e5a', b=.008)
            box(.03, .05, .3, (s*.07, -.31, .95), 'brass', b=.008)
        extr(inset(dr, -.09), .1, (0, -.41, 0), 'stone#cfc8b8', b=.02, holes=[inset(dr, .012)])
    # roof: slates, ridge tiles, bargeboards, gutters, chimneys
    zr = zp+H
    rise, run = 1.55, 1.5
    al = math.degrees(math.atan2(rise, run))
    SL = math.hypot(rise, run)+.42
    for s in sides():
        with at(0, 1.1, zr+rise+.02, (0, 0, 0 if s < 0 else 180)):
            with at(rot=(al, 0, 0)):
                box(W+.8, SL, .06, (0, -SL/2, -.01), 'walnut', b=.005)
                rows = 11
                for r in range(rows):
                    y = -SL+(r+.5)*SL/rows
                    with at(0, y-.03, .055+.012, (5, 0, 0)):
                        box(W+.86, SL/rows*1.22, .028, (0, 0, 0), 'tile#5c6066', b=.004, c=True)
        with at(0, 1.1+s*(1.5+.27), zr-.23):
            with at(rot=(0, 90, 0)):
                extr(np.vstack([arc(.075, 90, 270, 9), arc(.06, 270, 90, 9)]), W+.8, m=tr, plane='xy', at_=(0, 0, -(W+.8)/2), b=0)
        for k in sides():
            beam((k*(W/2+.42), 1.1, zr+rise+.02), (k*(W/2+.42), 1.1+s*1.78, zr-.29), .06, .2, w)
            tube([(k*(W/2-.1), 1.1+s*1.7, zr-.28), (k*(W/2-.1), 1.1+s*1.55, zr-.5), (k*(W/2-.1), 1.1+s*1.55, zp+.05)], .045, tr, 9, 2) if s > 0 else None
    for i in range(17):
        lathe([(.1, -.215), (.1, .2), (.12, .205), (.12, .235), (.1, .24)], (-3.4+i*.427, 1.1, zr+rise+.02), 'tile#5c6066', 14, (0, 90, 0))
    for x in sides():
        box(.62, .62, 1.5, (x*2.3, 1.1, zr+.75), br, b=.008)
        box(.76, .76, .1, (x*2.3, 1.1, zr+2.1), 'stone#cfc8b8', b=.02)
        box(.7, .7, .1, (x*2.3, 1.1, zr+2.25), br, b=.01)
        for k in sides():
            lathe([(.1, 0), (.085, .05), (.085, .3), (.11, .32), (.11, .36), (.08, .36), (.07, .1)], (x*2.3+k*.15, 1.1, zr+2.34), 'terracotta', 18)
        lathe([(.06, 0), (.02, .1), (.05, .2), (.02, .32), (0, .5)], (x*(W/2+.42), 1.1, zr+rise+.12), w, 14, sm=2)
    # platform canopy on cast-iron columns
    CX = (-3.45, -1.15, 1.15, 3.45)
    for x in CX:
        with at(x, -1.95, zp):
            lathe([(.16, 0), (.16, .08), (.13, .12), (.13, .4), (.1, .46), (.065, .52), (.058, 1.7), (.06, 2.0), (.1, 2.06), (.075, 2.12), (.12, 2.22), (.12, 2.28)], m=tr, seg=24)
            lathe([(.0585, .55), (.0585, 1.68)], m=tr, seg=24, flute=(10, .07))
            torus(.1, .018, (0, 0, .47), 'gold', seg=22, seg2=7)
            for a in (0, 90, 180):
                with at(rot=(0, 0, a)):
                    # curled bracket
                    tube([(.06, 0, 1.75), (.2, 0, 1.98), (.48, 0, 2.24)], .02, tr, 8, 5)
                    t = np.linspace(0, 1.6*TAU, 22)
                    tube(np.c_[.25+.085*(1-t/12.5)*np.cos(t), 0*t, 2.13+.085*(1-t/12.5)*np.sin(t)], .011, tr, 6, 0)
    zc = zp+2.28
    box(7.6, .12, .16, (0, -1.95, zc), tr, b=.012)
    ca = math.degrees(math.atan2(.55, 2.35))
    with at(0, -.3, zc+.72, (ca, 0, 0)):
        for i in range(19):
            box(.05, 2.35, .06, (-3.78+i*.42, -1.15, -.03), tr, b=.006)
        box(7.76, 2.36, .02, (0, -1.15, .035), 'glass#9fc4c0', b=0)
        for i in range(19):
            box(.035, 2.36, .022, (-3.78+i*.42, -1.15, .057), tr, b=.004)
    yv, zv = -.3-2.4*math.cos(math.radians(ca)), zc+.72-2.36*math.sin(math.radians(ca))
    box(7.8, .06, .14, (0, yv, zv-.05), w, b=.01)
    vp = lambda x: [(x-.09, .0), (x-.09, -.2), (x, -.3), (x+.09, -.2), (x+.09, 0)]
    for i in range(41):
        extr(vp(-3.8+i*.19)[::-1], .025, (0, yv, zv-.04), w if i % 2 else tr, b=.004)
    rbox(2.7, .12, .46, .03, (0, yv-.03, zv+.12), tr)
    extr(rrect(2.6, .38, .03, 4, 0, .23), .13, (0, yv-.04, zv+.12), 'gold', b=.004, holes=[rrect(2.55, .33, .025, 4, 0, .23)])
    text('STATION', .24, (0, yv-.1, zv+.23), w, t=.04)
    for x in (-1.1, 1.1):
        rod((x, yv, zv+.5), (x, yv+.8, zv+.32), .015, d)
    # clock hung from the canopy
    with at(0, -1.45, zc-.42):
        rod((0, 0, .3), (0, 0, .75), .02, d)
        lathe([(.0, -.08), (.3, -.08), (.34, -.09), (.35, -.05), (.35, .05), (.34, .09), (.3, .08), (0, .08)], m=d, seg=36, rot=(90, 0, 0))
        for f in (0, 180):
            with at(rot=(0, 0, f)):
                cyl(.3, .02, (0, -.077, 0), 'ceramic#f4f0e4', axis='y', seg=34, b=0)
                for i in range(12):
                    a = i*TAU/12
                    box(.015, .01, .05, (.25*math.cos(a), -.09, .25*math.sin(a)), 'black', (0, 90-math.degrees(a), 0), c=True, b=0)
                beam((0, -.093, 0), (.1, -.093, .1), .006, .022, 'black', (0, 0, 1))
                beam((0, -.097, 0), (-.05, -.097, .21), .006, .015, 'black', (1, 0, 0))
    # benches, lamps, luggage trolley and planters
    for x in sides():
        with at(x*4.75, .75, zp):
            for s in sides():
                tube([(s*.7, -.3, 0), (s*.7, -.26, .38), (s*.7, .1, .4), (s*.7, .24, .95)], .024, d, 8, 4)
                tube([(s*.7, .22, 0), (s*.7, .1, .4)], .024, d, 8, 0)
                tube([(s*.7, -.26, .38), (s*.7, -.27, .62), (s*.7, .14, .66)], .02, d, 8, 4)
            for i in range(4):
                box(1.6, .085, .028, (0, -.24+i*.1, .405), 'oak', b=.006)
            for i in range(4):
                with at(0, .125+i*.032, .5+i*.12, (-74, 0, 0)):
                    box(1.6, .085, .026, m='oak', c=True, b=.006)
        with at(x*5.5, -1.7, zp):
            lathe([(.14, 0), (.14, .06), (.08, .12), (.06, .5), (.045, .56), (.035, 2.3), (.06, 2.36), (.03, 2.42)], m=d, seg=20)
            tube([(-.22, 0, 2.2), (.22, 0, 2.2)], .014, d, 7, 0)
            lathe([(.05, 0), (.13, .05), (.17, .34), (.18, .36)], (0, 0, 2.4), 'glow#fff0c0*1.1', 6, soft=5)
            lathe([(.2, 0), (.21, .02), (.12, .12), (.03, .16), (.02, .24), (0, .25)], (0, 0, 2.76), d, 18)
        with at(x*3.0, -.72, zp):
            lathe([(0, 0), (.16, 0), (.2, .05), (.24, .26), (.27, .28), (.27, .32), (.22, .32), (.2, .26), (0, .26)], m='terracotta', seg=24)
            foliage([((0, 0, .42), (0, 0, 1))], .2, 40, .1, .05)
            for i in range(7):
                a = i*2.4
                blob(.045, (.17*math.cos(a), .17*math.sin(a), .5+.05*(i % 2)), 'leaf#e0506a', n=.2, sub=1)
    with at(4.0, -1.15, zp, (0, 0, 14)):
        for i, (a, b, c, m) in enumerate(((.7, .3, .42, 'leather#7a4a2a'), (.55, .26, .34, 'leather#4a3a5a'), (.36, .22, .2, 'leather#8a6a3a'))):
            z = (0, .43, .78)[i]
            rbox(a, b, c, .03, (0, 0, z), m)
            for s in sides():
                box(.04, b+.01, c+.008, (s*a*.3, 0, z-.002), 'leather#3a2618', b=.004)
                box(.05, .014, .05, (s*a*.3, -b/2-.006, z+c*.62), 'brass', b=.006)
            tube([(-.07, -b/2-.005, z+c*.6), (-.06, -b/2-.04, z+c*.7), (.06, -b/2-.04, z+c*.7), (.07, -b/2-.005, z+c*.6)], .011, 'leather#3a2618', 7, 4)


def sash(h, x, at_, turn, w, frame, lit=False):
    """Sash window filling the arched opening h: frame, glass, bars, stone sill and head."""
    with at(*at_, rot=(0, 0, turn)):
        k = x if turn >= 0 else -x
        h = h if turn >= 0 else (h*[-1, 1])[::-1]
        z0, z1 = h[:, 1].min(), h[:, 1].max()
        extr(h, .02, (0, .03, 0), 'glow#ffe0a0*.4' if lit else GLASS, b=0)
        extr(h, .09, (0, -.0, 0), frame, b=.01, holes=[inset(h, .055)])
        box(w, .07, .05, (k, .0, (z0+z1)/2), frame, b=.008)
        box(.03, .05, z1-z0-.04, (k, .0, z0+.02), frame, b=.005)
        box(w+.24, .3, .1, (k, -.08, z0-.092), 'stone#cfc8b8', b=.015)
        extr(np.vstack([inset(h, -.15)[2:], inset(h, -.004)[2:][::-1]]), .08, (0, -.12, 0), 'stone#cfc8b8', b=.012)
        box(.14, .1, .3, (k, -.13, z1-.03), 'stone#cfc8b8', b=.015, taper=(1.25, 1))
