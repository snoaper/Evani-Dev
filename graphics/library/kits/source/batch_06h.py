"""Batch 6: tanks, guns and war machines."""
from batch_06_parts import *  # noqa: F401,F403

TK = WAR+' vehicular-combat tower-defense'
G, DK, RB = 'gunmetal', 'darksteel', 'rubber#2a2a2c'


def loop_(a, b, z0, R, sag=.03, ra=None, rb=None, za=None, zb=None):
    """Closed track path in (y, z): round the front drum at a and the rear drum at b, flat along the ground at z0."""
    ra, rb = ra or R, rb or R
    za, zb = za if za is not None else z0+R, zb if zb is not None else z0+R
    fa, fb = a+ra*1.05, b-rb*1.05
    P = [(y, z0) for y in np.linspace(fa, fb, 9)]
    t0 = math.atan2(zb-z0, rb*1.05)
    P += [(b+rb*math.sin(t), zb-rb*math.cos(t)) for t in np.linspace(.65, math.pi, 9)]
    P += [(y, np.interp(y, [a, b], [za+ra, zb+rb])-sag*math.sin((y-a)/(b-a)*math.pi)) for y in np.linspace(b, a, 9)[1:-1]]
    P += [(a-ra*math.sin(t), za-ra*math.cos(t)) for t in np.linspace(math.pi, .65, 9)]
    return np.array(P)


def treads(path, w, pitch, x=0., m='darksteel', pad=RB, th=.035):
    """Track of separate links laid along a closed path: web, grouser, guide horn, end connectors and a rubber pad."""
    q = np.vstack([path, path[:1]])
    s = np.r_[0, np.cumsum(np.hypot(*np.diff(q, axis=0).T))]
    n = int(round(s[-1]/pitch))
    p = s[-1]/n
    at_s = lambda d: np.array([np.interp(d % s[-1], s, q[:, i]) for i in (0, 1)])
    P = []
    for i in range(n):
        a, b = at_s(i*p), at_s((i+1)*p)
        d = (b-a)/np.linalg.norm(b-a)
        c = (a+b)/2
        P.append(((x, c[0], c[1]), (0, d[1], -d[0])))

    # stamp aligns +Z only, so links are placed one by one with an explicit frame
    n0 = len(S.parts)
    S.stack.append(np.eye(4))
    try:
        hull([(x*w/2, y*p*.4, -th*.55) for x in sides() for y in sides()]+[(x*w/2, y, th*.35) for x in sides() for y in (-p*.16, 0)], m, 0)
        for e in sides():
            box(w*.1, p*1.06, th*.6, (e*w*.47, 0, -th*.5), m, b=0)
        box(w*.76, p*.34, th*.5, (0, p*.2, 0), pad, b=0)
        hull([(e*w*.035, y*p*.2, -th*.5) for e in sides() for y in sides()]+[(0, y*p*.1, -th*2.6) for y in sides()], m, 0)
    finally:
        S.stack.pop()
    ps = S.parts[n0:]
    del S.parts[n0:]
    Ms = []
    for c, nrm in P:
        nz = np.array(nrm, float)
        ty = np.cross(nz, [1., 0, 0])
        Ms.append((np.c_[[1., 0, 0], ty, nz], np.array(c)))
    for part in ps:
        V = np.vstack([part.V @ R.T+t for R, t in Ms])
        F = np.vstack([part.F+i*len(part.V) for i in range(n)])
        emit(V, F, part.mat, soft=20, grain='xyz'[part.grain])


def road_wheel(r, w, m, s=1, holes=6, tyre=True, seg=22):
    """Dished road wheel with a rubber tyre, hub cap and bolts. It turns about X; s is the outer side."""
    with at(rot=(0, s*90, 0)):
        if tyre:
            lathe([(r*.86, -w/2), (r*.97, -w/2), (r, -w*.42), (r, w/2), (r*.86, w/2)], m='rubber', seg=seg)
        lathe([(0, -w*.4), (r*.88, -w*.4), (r*.88, w*.44), (r*.8, w*.44), (r*.72, w*.12), (r*.32, w*.33), (r*.28, w*.64), (0, w*.7)], m=m, seg=seg, soft=35)
        stamp(lambda: lathe([(r*.03, 0), (r*.03, r*.03), (0, r*.035)], m=DK, seg=6), [((r*.36*math.cos(a), r*.36*math.sin(a), w*.32), (0, 0, 1)) for a in np.arange(6)*TAU/6])
        if holes:
            for a in np.arange(holes)*TAU/holes+.2:
                lathe([(r*.085, 0), (r*.07, r*.012), (0, r*.012)], (r*.6*math.cos(a), r*.6*math.sin(a), w*.195), 'black', 12, (0, 0, 0))


def sprocket(r, w, m, s=1, teeth=13):
    with at(rot=(0, s*90, 0)):
        for z in (-w*.36, w*.36):
            o = []
            for i in range(teeth):
                a = i*TAU/teeth
                for d, k in ((-.17, .88), (-.09, 1.03), (.09, 1.03), (.17, .88)):
                    o.append((r*k*math.cos(a+d*TAU/teeth*1.6), r*k*math.sin(a+d*TAU/teeth*1.6)))
            extr(o, w*.12, (0, 0, z), DK, 'xy', b=0)
        lathe([(0, -w*.4), (r*.72, -w*.4), (r*.72, w*.4), (r*.55, w*.42), (r*.34, w*.62), (r*.3, w*.7), (0, w*.72)], m=m, seg=28)
        bolts([(r*.52*math.cos(a), r*.52*math.sin(a), w*.42) for a in np.arange(8)*TAU/8], r*.05)


def tow(pts, r=.018):
    """Steel cable with spliced eyes."""
    P = spline(pts, 7)
    tube(P, r, G, 8, 0)
    for e, d in ((P[0], P[0]-P[2]), (P[-1], P[-1]-P[-3])):
        d = d/np.linalg.norm(d)
        c = e+d*r*3
        a = math.degrees(math.atan2(d[1], d[0]))
        with at(*c, (0, 0, a)):
            torus(r*2.6, r*.8, m=DK, seg=20, seg2=6)


def lamp_(at_, r=.09, m=G, guard=True):
    with at(*at_, rot=(90, 0, 0)):
        lathe([(0, -r*1.1), (r*.55, -r), (r*.95, -r*.3), (r*1.08, 0), (r*1.08, r*.18), (r*.95, r*.2), (r*.92, r*.05)], m=m, seg=26)
        lathe([(r*.93, r*.06), (r*.6, r*.2), (0, r*.26)], m='glow#fff0c0*1.2', seg=24)
        if guard:
            for a in (0, 90):
                with at(rot=(0, 0, a+45)):
                    tube([(-r*1.25, 0, -r*.4), (-r*1.2, 0, r*.4), (0, 0, r*.62), (r*1.2, 0, r*.4), (r*1.25, 0, -r*.4)], r*.07, G, 6, 3)


def jerrycan(at_, rot=(0, 0, 0), m='paint#4a5238'):
    with at(*at_, rot=rot):
        rbox(.17, .34, .44, .035, m=m, k=2)
        for s in sides():
            for e in sides():
                beam((s*.0855, -.11, .22-e*.14), (s*.0855, .11, .22+e*.14), .012, .03, m, (1, 0, 0))
        for x in (-.05, 0, .05):
            tube([(x, -.1, .43), (x, -.08, .49), (x, .05, .49), (x, .07, .43)], .011, m, 7, 2)
        cyl(.035, .05, (0, .12, .44), G, seg=16)


def mg(L=1.1, m=G, box_=True):
    """Pintle machine gun: receiver, jacketed barrel, spade grips, sights and an ammunition can. Fires along -Y."""
    rbox(.075, .42, .11, .012, (0, .02, -.02), m, k=2)
    box(.05, .3, .025, (0, .02, .09), m, b=.004)
    cyl(.017, L*.62, (0, -.19-L*.31, .045), m, axis='y', seg=14)
    lathe([(.03, 0), (.034, .01), (.034, L*.3), (.026, L*.32)], (0, -.19, .045), m, 18, (90, 0, 0))
    stamp(lambda: lathe([(.0085, 0), (0, .0006)], m='black', seg=7), [((.0342*math.cos(a), -.19-L*(.05+.055*j), .045+.0342*math.sin(a)), (math.cos(a), 0, math.sin(a))) for j in range(5) for a in np.arange(6)*TAU/6+j*.5])
    lathe([(.016, 0), (.026, .02), (.026, .08), (.02, .09), (.013, .09), (.013, .02)], (0, -.19-L*.6, .045), m, 16, (90, 0, 0))
    box(.008, .02, .05, (0, -.2-L*.55, .06), m, b=.002)
    box(.035, .012, .05, (0, .12, .11), m, b=.002)
    for s in sides():
        rod((s*.045, .27, -.01), (s*.045, .27, .11), .015, 'walnut', seg=10)
        box(.02, .07, .02, (s*.045, .245, .1), m, b=.003)
        box(.02, .07, .02, (s*.045, .245, -.02), m, b=.003)
    if box_:
        rbox(.12, .24, .19, .012, (-.11, .0, -.12), 'paint#4a5238', k=2)
        box(.05, .1, .025, (-.055, 0, .055), 'brass', b=.004)
        for i in range(6):
            cyl(.009, .075, (-.06-.004*i, -.045+i*.018, .073), 'brass', axis='y', seg=8)


def hatch(r, at_, m, lid=0, rot=0):
    """Cupola ring with vision blocks and a hinged lid."""
    with at(*at_, rot=(0, 0, rot)):
        lathe([(r*1.25, 0), (r*1.2, r*.45), (r*1.05, r*.55), (r*.98, r*.5)], m=m, seg=36)
        for i in ring(7, 0, 12):
            with at(r*1.16, 0, r*.12):
                box(r*.2, r*.42, r*.3, m=m, b=r*.03)
                box(r*.05, r*.32, r*.14, (r*.09, 0, r*.08), 'gloss#22304a', b=0)
        with at(0, r*.95, r*.54, (lid, 0, 0)):
            lathe([(r, 0), (r, r*.08), (r*.86, r*.16), (0, r*.22)], (0, -r*.95, 0), m, 34)
            tube([(-r*.3, -r*1.5, r*.17), (-r*.28, -r*1.5, r*.32), (r*.28, -r*1.5, r*.32), (r*.3, -r*1.5, r*.17)], r*.045, G, 7, 2)
        for s in sides():
            cyl(r*.09, r*.3, (s*r*.4, r*.98, r*.58), G, axis='x', seg=12)


def barrel(L, r, m, sleeve=None, evac=None, brake='double', bands=()):
    """Main gun along -Y from the origin."""
    lathe([(r*1.5, 0), (r*1.45, L*.06), (r*1.12, L*.09), (r*1.05, L*.35), (r*.9, L*.94)], m=m, seg=30, rot=(90, 0, 0))
    if evac:
        lathe([(r, 0), (r*1.65, r*.9), (r*1.65, L*.13), (r, L*.13+r*.9)], (0, -L*evac, 0), m, 28, (90, 0, 0))
    for b in bands:
        lathe([(r*1.02, -r*.3), (r*1.2, -r*.2), (r*1.2, r*.2), (r*1.02, r*.3)], (0, -L*b, 0), G, 26, (90, 0, 0))
    y = -L*.94
    if brake == 'double':
        lathe([(r*.9, 0), (r*1.35, r*.4), (r*1.35, r*1.4), (r*.95, r*1.6), (r*.95, r*2.4), (r*1.5, r*2.7), (r*1.5, r*3.9), (r*1.2, r*4.3), (r*.68, r*4.3), (r*.62, r*2)], (0, y, 0), G, 28, (90, 0, 0))
        for s in sides():
            box(r*.2, r*.75, r*1.1, (s*r*.92, y-r*2, 0), 'black', c=True, b=0)
        cyl(r*.66, .004, (0, y-r*3.6, 0), 'black', axis='y', seg=22, b=0)
    else:
        lathe([(r*.9, 0), (r*1.18, r*.25), (r*1.18, r*1.5), (r*1.05, r*1.75), (r*.7, r*1.75), (r*.66, r*.4)], (0, y, 0), m, 28, (90, 0, 0))
        cyl(r*.7, .004, (0, y-r*1.2, 0), 'black', axis='y', seg=22, b=0)


def running(h, L, W, tw, wheels, r, z=.12, support=3, holes=6, dual=False, R=.36, front=.72):
    """Both tracks with their wheels, sprockets, idlers, bogie arms and return rollers."""
    for s in sides():
        with node('track_l' if s > 0 else 'track_r', s*(W/2-tw/2), 0, 0):
            a, b = -L/2+R+.06, L/2-R-.06
            path = loop_(a, b, .045, R, .035, za=front, zb=front-.06)
            treads(path, tw, .185)
            i0 = R-.055
            with at(0, a, front):
                sprocket(i0, tw*.62, h, s)
            with at(0, b, front-.06):
                road_wheel(i0*.97, tw*.55, h, s, holes, False)
            ys = np.linspace(a+R*.9, b-R*.9, wheels)
            for j, y in enumerate(ys):
                with at(s*(tw*.12 if dual and j % 2 else 0), y, r+.085):
                    road_wheel(r, tw*.6, h, s, holes)
                beam((-s*tw*.42, y, r+.085), (-s*tw*.42, y+.24, r+.3), .06, .09, DK, (1, 0, 0))
            for y in np.linspace(a+R*1.6, b-R*1.6, support):
                with at(0, y, front+R-.17):
                    road_wheel(.085, tw*.5, h, s, 0, True, 18)


def fenders(h, L, W, tw, z, y0=None, y1=None):
    y0, y1 = y0 if y0 is not None else -L/2+.1, y1 if y1 is not None else L/2-.05
    for s in sides():
        x = s*(W/2-tw/2)
        box(tw+.06, y1-y0, .025, (x, (y0+y1)/2, z), h, b=.006)
        for i in range(6):
            y = y0+(i+.5)*(y1-y0)/6
            beam((s*(W/2-tw-.02), y, z-.12), (s*(W/2-.06), y, z-.004), .02, .03, G, (0, 1, 0))
        # drooping mudguards
        for e, yy in ((-1, y0), (1, y1)):
            q = [(0, 0), (.16, -.02), (.3, -.1), (.36, -.22)]
            sheet(lambda u, v: (x+(u-.5)*(tw+.06)*(1 if e < 0 else -1), yy+e*np.interp(v*3, range(4), [p[0] for p in q]), z+.012+np.interp(v*3, range(4), [p[1] for p in q])), 2, 6, h, .02)


def stowage(h, W, tw, z, L):
    """Tools, boxes, spare links and a tow cable along the fenders."""
    for s in sides():
        x = s*(W/2-tw/2)
        rbox(tw*.72, .62, .2, .02, (x, L*.2, z+.026), h, k=2)
        for y in (-.18, .18):
            box(.03, .04, .09, (x+s*tw*.37, L*.2+y, z+.12), G, b=.006)
        box(tw*.6, .02, .012, (x, L*.2, z+.226), G, b=.002)
        if s > 0:
            rod((x-.05, -L*.17, z+.075), (x-.05, L*.07, z+.075), .02, 'paint#6a4a30')
            extr(spline([(-.09, 0), (.09, 0), (.085, .2), (0, .25), (-.085, .2)], 2, True), .015, (x-.05, -L*.17-.2, z+.07), G, 'xy', b=.003)
            for y in (-L*.12, L*.03):
                box(.12, .035, .07, (x-.05, y, z+.03), G, b=.006)
            rod((x+.12, -L*.14, z+.06), (x+.12, L*.08, z+.06), .018, 'paint#6a4a30')
            box(.05, .05, .2, (x+.12, -L*.14, z+.06), G, (90, 0, 0), c=True, b=.01)
        else:
            tow([(x-.08, -L*.24, z+.06), (x+.1, -L*.18, z+.06), (x-.1, -L*.06, z+.055), (x+.08, L*.06, z+.055), (x, L*.09, z+.055)])
            rbox(tw*.6, .34, .16, .02, (x, L*.32, z+.026), 'paint#6a6048', k=2)


def star_(R, at_, rot=(0, 0, 0), m='white'):
    with at(*at_, rot=rot):
        extr(star(5, R, R*.4), .008, m=m, b=0)


def grille(w, l, at_, n=9, m=G):
    with at(*at_):
        box(w, l, .012, m='black', b=0)
        for i in range(n):
            box(w, l/n*.42, .03, (0, -l/2+(i+.5)*l/n, .004), m, (32, 0, 0), b=0)
        for s in sides():
            box(.03, l+.05, .045, (s*(w/2+.015), 0, 0), m, b=.006)
            box(w+.05, .03, .044, (0, s*(l/2+.012), 0), m, b=.006)


def exhaust(at_, m='paint#5a4034'):
    with at(*at_):
        cyl(.095, .55, m=m, axis='x', seg=22, b=.02)
        for x in (-.18, 0, .18):
            torus(.097, .01, (x, 0, 0), G, axis='x', seg=22, seg2=6)
        tube([(.27, 0, 0), (.36, 0, .0), (.38, .05, .05), (.38, .14, .09)], .04, m, 12, 3)


@asset('military', 'tank-medium-olive', TK, 'armour vehicle ww2 battle', most=18500, after=lambda: grime('#7d6c4c', 1.5, add=2500))
def _():
    h, L, W, tw = 'paint#5a6440', 5.6, 2.95, .46
    running(h, L, W, tw, 6, .27)
    w = (W-2*tw)/2-.03
    # welded lower hull, rounded cast nose, sloping glacis and an upper hull over the tracks
    loft([[(-w, y, z) for y, z in ((-2.55, .6), (-2.35, .36), (2.45, .4), (2.62, .95), (-2.5, .95))][::1], [(w, y, z) for y, z in ((-2.55, .6), (-2.35, .36), (2.45, .4), (2.62, .95), (-2.5, .95))]], h, soft=10)
    cyl(.24, 2*w+.02, (0, -2.46, .74), h, axis='x', seg=26, b=.02)
    hull([(x*q, y, z) for x in sides() for q, y, z in ((1.3, -2.12, 1.1), (1.3, 2.4, 1.12), (w, -2.52, .95), (w, 2.55, .95), (1.16, -1.42, 1.62), (1.16, 1.5, 1.62), (1.13, 2.36, 1.5))], h, .02)
    fenders(h, L, W, tw, 1.1)
    stowage(h, W, tw, 1.115, L)
    # driver's hoods, bow gun, lights, spare links, tow shackles, weld seams
    for s in sides():
        with at(s*.55, -1.55, 1.57):
            rbox(.44, .52, .13, .04, m=h, k=2)
            box(.3, .1, .1, (0, -.17, .12), h, b=.015)
            box(.22, .012, .055, (0, -.224, .145), 'gloss#22304a', b=0)
        lamp_((s*.98, -2.12, 1.3), .075)
        rbox(.11, .1, .12, .015, (s*.72, -2.7, .5), G)
        torus(.075, .018, (s*.72, -2.79, .55), DK, rot=(90, 0, 0), seg=20, seg2=7)
    with at(.55, -1.93, 1.32, (-50, 0, 0)):
        ball(.13, m=h, seg=24, rows=12)
        rod((0, 0, .08), (0, -.28, .32), .022, G)
    with at(0, -2.3, 1.03, (40, 0, 0)):
        for i in range(5):
            box(.13, .05, .3, ((i-2)*.155, 0, -.05), DK, b=.01)
            box(.05, .065, .32, ((i-2)*.155, 0, -.06), RB, b=.006)
        box(.84, .03, .05, (0, -.03, .08), G, b=.006)
    for x in (-1.14, 1.14):
        tube([(x, -1.4, 1.622), (x, 1.5, 1.622)], .01, h, 6, 0)
    grille(1.5, .7, (0, 1.12, 1.62), 11)
    grille(.9, .4, (0, 1.95, 1.545), 6)
    for s in sides():
        exhaust((s*.42, 2.72, 1.05))
        star_(.24, (s*1.245, .35, 1.36), (0, 0, 90*s))
        rivets([(s*1.24, y, 1.17) for y in np.linspace(-1.9, 2.3, 15)], .016, (s, 0, 0), h)
    star_(.27, (0, -2.05, 1.27), (-48, 0, 0))
    # cast turret
    with node('turret', 0, -.1, 1.64):
        lathe([(.95, -.02), (.95, .04), (.9, .06)], m=G, seg=48)

        def tur(u, v):
            a = u*TAU
            k = 1+.13*max(0, math.sin(a))**2-.04*math.cos(2*a)
            r = np.interp(v, [0, .12, .5, .82, 1], [.93, 1.0, .93, .66, 0])
            return r*k*math.cos(a), r*k*math.sin(a)*1.08+.1, np.interp(v, [0, .12, .5, .82, 1], [.03, .1, .4, .6, .635])
        sheet(tur, 44, 14, h, 0, soft=70)
        rework(S.parts[-1], lambda V, N: .006*waves(V, 9, 4))
        rbox(.95, .5, .36, .07, (0, 1.12, .1), h)
        with node('gun', 0, -.85, .3):
            sculpt([((-.26, .02, 0), (.26, .02, 0), .19, .19), ((0, -.02, 0), (0, -.22, 0), .15, .12)], .06, 44, h)
            with at(0, -.16, 0):
                barrel(2.5, .062, h, brake='double')
            rod((.24, -.1, .01), (.24, -.42, .01), .018, G)
            cyl(.03, .1, (-.24, -.16, .05), 'black', axis='y', seg=14)
        hatch(.27, (.3, .28, .6), h, 0, 20)
        with at(-.38, .22, .56):
            lathe([(.25, 0), (.25, .06), (.22, .09), (0, .1)], m=h, seg=30)
            for s in sides():
                cyl(.022, .12, (s*.1, .24, .08), G, axis='x', seg=10)
        with node('machine_gun', .3, .02, .86):
            rod((0, 0, -.16), (0, 0, 0), .025, G)
            mg(1.0)
        lathe([(.03, 0), (.026, .06), (.01, .1)], (-.55, .72, .5), G, 12)
        rod((-.55, .72, .58), (-.57, .95, 2.1), .009, 'black', .003, 6)
        for s in sides():
            star_(.2, (s*.985, .22, .28), (0, -s*12, 90*s))
            tube([(s*.86, .75, .42), (s*.99, .78, .44), (s*.98, 1.0, .44), (s*.84, 1.05, .42)], .014, G, 7, 2)
        with at(0, 1.42, .16):
            for i, x in enumerate((-.32, 0, .32)):
                rbox(.3, .17, .26, .05, (x, 0, .02), ('cloth#6a6a48', 'cloth#7a6a4a')[i % 2], k=2)
                box(.03, .185, .27, (x, 0, .015), 'paint#6a5038', b=.004)
            for z in (.02, .24):
                tube([(-.5, -.08, z), (-.5, .11, z), (.5, .11, z), (.5, -.08, z)], .012, G, 7, 0)


@asset('military', 'tank-modern-desert', TK, 'armour main battle vehicle', most=18500, after=lambda: grime('#d8c49c', 1.6, add=2500))
def _():
    h, L, W, tw = 'paint#b8a070', 6.6, 3.45, .6
    running(h, L, W, tw, 7, .33, R=.36, front=.74, holes=0)
    w = (W-2*tw)/2-.03
    hull([(x*w, y, z) for x in sides() for y, z in ((-3.1, .75), (-2.75, .42), (2.9, .45), (3.1, 1.0), (-2.6, 1.05))], h, .02)
    hull([(x*q, y, z) for x in sides() for q, y, z in ((1.68, -2.7, 1.12), (1.68, 2.95, 1.14), (1.55, -1.75, 1.38), (1.62, 2.9, 1.46), (w, -3.15, .8), (w, -3.2, .95), (1.62, .6, 1.4))], h, .02)
    # composite side skirts with panels, bolts and lifting handles
    for s in sides():
        for i in range(7):
            y = -2.55+i*.83
            box(.075 if i < 4 else .045, .8, .55 if i < 5 else .46, (s*(W/2+.03), y, .64 if i < 5 else .72), h, b=.014)
            bolts([(s*(W/2+.03+(.0375 if i < 4 else .0225)), y+e*.32, 1.1) for e in sides()], .02, (s, 0, 0))
            tube([(s*(W/2+.065), y-.09, .92), (s*(W/2+.1), y-.07, .92), (s*(W/2+.1), y+.07, .92), (s*(W/2+.065), y+.09, .92)], .011, G, 6, 2)
        lamp_((s*1.3, -2.62, 1.27), .08)
        box(.32, .05, .34, (s*1.35, 3.0, .75), 'rubber', b=.01)
        for q in (0, 1):
            box(.12, .03, .06, (s*(1.3-.16*q), 3.0, 1.26), 'glow#ff4030*.7' if q == 0 else 'gloss#c8c8c0', b=.008)
        rbox(.12, .16, .14, .02, (s*.75, -3.2, .62), G)
        torus(.09, .022, (s*.75, -3.33, .68), DK, rot=(90, 0, 0), seg=22, seg2=7)
    with at(0, -2.0, 1.31, (15, 0, 0)):
        lathe([(.33, 0), (.33, .05), (.27, .075), (0, .08)], m=h, seg=34)
        for i in (-1, 0, 1):
            with at(i*.17, -.3, .02, (0, 0, -i*22)):
                rbox(.15, .09, .1, .015, m=h, k=2)
                box(.11, .01, .05, (0, -.046, .035), 'gloss#22304a', b=0)
    grille(2.1, .9, (0, 1.75, 1.44), 12)
    louvres(2.3, .38, 6, (0, 3.03, .98), (0, 0, 180), G, depth=.06)
    with node('turret', 0, .15, 1.42):
        lathe([(1.05, 0), (1.05, .05)], m=G, seg=48)
        # arrowhead armour: flat facets with separate cheek modules and gaps
        hull([(x*a, y, z) for x in sides() for a, y, z in ((.32, -1.35, .12), (1.0, -.55, .06), (1.1, .4, .06), (1.0, 1.35, .14), (.38, -1.2, .56), (.92, -.3, .62), (.92, 1.3, .62), (.32, -1.38, .28))], h, .02)
        for s in sides():
            hull([(s*a, y, z) for a, y, z in ((.36, -1.72, .16), (1.08, -.72, .1), (1.34, -.58, .1), (.42, -1.78, .3), (.4, -1.36, .53), (1.0, -.5, .6), (1.3, -.45, .56))], h, .02)
            for i in range(3):
                y = -.12+i*.5
                hull([(s*a, y+e*.235, z) for e in sides() for a, z in ((1.12, .1), (1.38, .1), (1.02, .6), (1.32, .55))], h, .02)
                bolts([(s*1.36, y+e*.17, .36) for e in sides()], .018, (s, 0, .08))
            # smoke dischargers
            with at(s*1.2, 1.38, .42, (0, 0, 0)):
                box(.1, .34, .22, m=h, b=.015)
                for i in range(6):
                    with at(s*.05, -.1+(i % 3)*.1, .06+(i//3)*.1, (0, s*62, 0)):
                        lathe([(.038, 0), (.038, .15), (.03, .155), (.028, .1), (0, .1)], m=G, seg=14)
            # rear basket
            for z in (.16, .34, .52):
                tube([(s*.05, 2.12, z), (s*.95, 2.12, z), (s*1.02, 2.05, z), (s*1.02, 1.4, z)], .013, G, 7, 2)
            for y in (1.55, 1.85, 2.1):
                rod((s*1.02, y, .14), (s*1.02, y, .54), .011, G, seg=6)
            for x in (.3, .65, .93):
                rod((s*x, 2.12, .14), (s*x, 2.12, .54), .011, G, seg=6)
        box(1.98, .74, .02, (0, 1.74, .14), G, b=0)
        for i, (x, y, sx, sy, sz, c) in enumerate(((-.62, 1.72, .55, .55, .32, 'cloth#8a7a52'), (.05, 1.75, .6, .5, .28, 'cloth#6a6a50'), (.68, 1.7, .5, .56, .38, 'cloth#9a8a62'), (-.2, 1.72, .5, .4, .5, 'cloth#7a6e4c'))):
            rbox(sx, sy, sz, .08, (x, y, .16), c, (0, 0, i*7-8))
            box(.04, sy+.02, sz+.02, (x, y, .155), 'rope#5a5038', (0, 0, i*7-8), b=.004)
        with node('gun', 0, -1.38, .33):
            hull([(x*a, y, z) for x in sides() for a, y, z in ((.27, .1, -.2), (.27, .1, .2), (.2, -.32, -.14), (.2, -.32, .13))], h, .015)
            with at(0, -.28, 0):
                barrel(4.3, .082, h, evac=.5, brake='plain', bands=(.24, .4, .72, .86))
            rbox(.09, .12, .09, .015, (0, -4.42, .09), G, k=2)
            cyl(.026, .08, (.17, -.33, .04), 'black', axis='y', seg=14)
        # commander's cupola, panoramic sight, gunner's sight doors, crosswind mast
        hatch(.29, (.42, .35, .6), h, 0, 15)
        with at(.42, -.42, .6):
            lathe([(.15, 0), (.15, .1), (.12, .13)], m=G, seg=26)
            rbox(.3, .3, .3, .03, (0, 0, .12), h)
            box(.2, .02, .16, (0, -.152, .2), 'gloss#3a2a5a', b=0)
            box(.34, .05, .03, (0, -.16, .42), h, b=.006)
        with at(-.5, -.45, .58):
            rbox(.42, .46, .3, .03, m=h)
            for s in sides():
                box(.13, .02, .17, (s*.095, -.232, .06), 'gloss#7a3a22' if s < 0 else 'gloss#22304a', b=0)
                extr(rrect(.13, .2, .01, 2), .016, (s*.24, -.29, .16), h, rot=(0, 0, -s*35), b=.003)
        lathe([(.24, 0), (.24, .05), (.2, .08), (0, .09)], (-.45, .4, .61), h, 30)
        with node('machine_gun', .42, .06, .92):
            rod((0, .0, -.16), (0, 0, 0), .03, G)
            mg(1.2)
            for s in sides():
                extr(rrect(.2, .36, .03, 3), .014, (s*.17, -.3, .06), h, rot=(0, 0, s*18), b=.003)
        rod((0, 1.2, .6), (0, 1.2, 1.05), .014, G)
        ball(.035, (0, 1.2, 1.06), G, seg=14, rows=8)
        for s in sides():
            lathe([(.045, 0), (.04, .1), (.014, .15)], (s*.8, 1.2, .61), G, 14)
            rod((s*.8, 1.2, .74), (s*.86, 1.5, 2.6), .011, 'black', .004, 6)


@asset('military', 'tank-heavy-winter', TK, 'armour vehicle ww2 snow', most=18500, after=lambda: grime('#5c5042', 1.4, .95, add=2500))
def _():
    h, L, W, tw = 'paint#d4d8d8', 6.2, 3.35, .66
    running(h, L, W, tw, 8, .36, holes=0, dual=True, R=.34, front=.69, support=1)
    w = (W-2*tw)/2-.02
    hull([(x*w, y, z) for x in sides() for y, z in ((-2.95, .8), (-2.7, .42), (2.85, .46), (3.0, 1.1), (-2.75, 1.1))], h, .02)
    # stepped, boxy upper hull with interlocked plates
    box(3.2, 5.0, .52, (0, .3, 1.1), h, b=.018)
    hull([(x*w, y, z) for x in sides() for y, z in ((-2.95, .9), (-2.95, 1.0), (-2.2, 1.18), (-2.2, 1.0))], h, .012)
    box(3.24, .1, .56, (0, -2.22, 1.08), h, (-9, 0, 0), b=.015)
    fenders(h, L, W, tw, 1.08, -2.95, 2.9)
    for s in sides():
        # toothed plate joints
        for i in range(3):
            box(.03, .13, .12, (s*1.6, -2.15+.0, 1.16+i*.16), h, b=.006)
        lamp_((s*1.1, -2.42, 1.3), .085)
        rbox(.13, .3, .24, .02, (s*.95, -3.05, .62), h)
        torus(.1, .026, (s*.95, -3.26, .72), DK, axis='x', seg=22, seg2=7)
    with at(-.62, -2.3, 1.36, (-9, 0, 0)):
        box(.5, .07, .24, (0, 0, -.12), h, b=.02)
        box(.32, .02, .05, (0, -.04, -.02), 'gloss#22304a', b=0)
        for z in (-.09, .09):
            bolts([(x*.2, -.036, z) for x in sides()], .02, (0, -1, 0))
    with at(.68, -2.32, 1.36, (-9, 0, 0)):
        lathe([(.19, 0), (.18, .05), (.12, .08)], m=h, seg=28, rot=(90, 0, 0))
        ball(.12, (0, -.05, 0), h, seg=22, rows=12)
        rod((0, -.12, 0), (0, -.46, -.03), .024, G)
        rivets([(.155*math.cos(a), -.062, .155*math.sin(a)) for a in np.arange(8)*TAU/8], .014, (0, -1, 0), G)
    for s in sides():
        lathe([(.24, 0), (.24, .04), (.2, .06), (0, .065)], (s*.75, -1.85, 1.62), h, 30)
        grille(.62, .62, (s*1.12, 1.45, 1.62), 8)
        grille(.62, .5, (s*1.12, 2.35, 1.62), 6)
        with at(s*.5, 2.98, 1.1):
            lathe([(.13, 0), (.13, .5), (.11, .53)], m='paint#5a4034', seg=22)
            lathe([(.085, .5), (.085, .7), (.07, .7), (.07, .5)], m='paint#4a3024', seg=18)
            for z in (.08, .42):
                torus(.135, .013, (0, 0, z), G, seg=24, seg2=6)
    box(1.1, .75, .06, (0, 1.9, 1.61), h, b=.012)
    bolts([(x*.48, 1.9+y*.3, 1.67) for x in sides() for y in sides()], .024)
    rod((-1.45, -.9, 1.66), (-1.45, .6, 1.66), .022, 'paint#6a4a30')
    tow([(1.4, -1.5, 1.65), (1.47, -.6, 1.64), (1.36, .2, 1.64), (1.45, .9, 1.64)], .022)
    tow([(-1.25, -1.5, 1.65), (-1.2, -.6, 1.64), (-1.28, .2, 1.64), (-1.2, .9, 1.64)], .022)
    with node('turret', 0, -.25, 1.64):
        lathe([(1.0, -.01), (1.0, .05)], m=G, seg=48)
        # horseshoe turret with thick face plate
        a = np.linspace(-20, 200, 26)
        o = np.vstack([[(-.92, -.95), (.92, -.95)], np.c_[1.0*np.cos(np.radians(a)), .35+1.05*np.sin(np.radians(a))]])
        loft([np.c_[inset(o, q), np.full(len(o), z)] for q, z in ((.0, .04), (0, .74), (.015, .76))], h, soft=35)
        for q in range(9):
            t = math.radians(12+q*19.5)
            c, s_ = math.cos(t), math.sin(t)
            if q % 2 == 0:
                with at(1.03*c, .35+1.08*s_, .16, (0, 0, math.degrees(t)-90)):
                    box(.2, .05, .4, (0, .03, 0), DK, b=.01)
                    box(.26, .07, .06, (0, .03, .1), DK, b=.01)
                    box(.26, .07, .06, (0, .03, .26), DK, b=.01)
        with node('gun', 0, -.98, .4):
            box(1.72, .15, .62, (0, .0, -.31), h, b=.03)
            lathe([(.3, 0), (.29, .05), (.21, .16), (.17, .3)], (0, -.07, 0), h, 32, (90, 0, 0))
            with at(0, -.3, 0):
                barrel(3.7, .088, h, brake='double', bands=(.45,))
            for x in (-.5, -.42):
                cyl(.025, .02, (x, -.08, .1), 'black', axis='y', seg=14)
            cyl(.03, .02, (.5, -.08, 0), 'black', axis='y', seg=14)
            bolts([(x*.78, -.076, z) for x in sides() for z in (-.22, .22)], .024, (0, -1, 0))
        hatch(.3, (-.42, .45, .76), h, 0, 0)
        with at(.45, .1, .76):
            box(.55, .42, .05, m=h, b=.012)
            for y in sides():
                cyl(.022, .5, (0, y*.21, .05), G, axis='x', seg=10)
        lathe([(.16, 0), (.15, .06), (.0, .08)], (.05, .75, .76), h, 24)
        with node('machine_gun', -.42, .1, 1.08):
            rod((0, 0, -.18), (0, 0, 0), .025, G)
            mg(1.05)
        # stowage bin
        n0 = len(S.parts)
        hull([(x*.62, y, z) for x in sides() for y, z in ((1.44, .14), (1.86, .16), (1.86, .6), (1.4, .66))], h, .03)
        for x in sides():
            box(.05, .02, .12, (x*.35, 1.87, .4), G, b=.004)
        for s in sides():
            text('7', .32, (s*1.0, -.1, .22), 'paint#a8302a', (0, 0, 90*s), t=.03)
        rod((.7, 1.0, .72), (.74, 1.25, 2.5), .01, 'black', .003, 6)
    # snow lying on the flat plates
    g = np.random.default_rng(7)
    for i, (x, y, z, sx, sy) in enumerate(((-.9, -2.75, 1.1, .7, .3), (.7, -2.7, 1.1, .8, .28), (0, 2.7, 1.625, 1.3, .25), (-1.36, 1.9, 1.63, .28, .6), (.1, .95, 2.4, .5, .4), (.5, -.95, 2.4, .35, .25), (0, 1.55, 2.29, .75, .28), (1.45, 2.6, 1.63, .26, .3), (-1.38, -1.2, 1.63, .25, .5))):
        blob(1, (x, y, z), 'snow', (sx*.5, sy*.55, .05), n=.22, freq=2, sub=2)
    for s in sides():
        for i in range(6):
            blob(.09, (s*(W/2-.1), -2.4+i*.95+g.uniform(-.1, .1), 1.11), 'snow', (1.2, 2.2, .3), n=.2, sub=2)


@asset('military', 'tank-light-scout', TK, 'armour vehicle recon', after=lambda: grime('#7a6c54', 1.3))
def _():
    h, L, W, tw = 'paint#6a7068', 4.4, 2.5, .36
    running(h, L, W, tw, 5, .26, R=.3, front=.62, support=2)
    w = (W-2*tw)/2-.02
    hull([(x*w, y, z) for x in sides() for y, z in ((-2.15, .66), (-1.95, .36), (1.95, .4), (2.12, .9), (-1.6, .98))], h, .02)
    hull([(x*q, y, z) for x in sides() for q, y, z in ((1.2, -1.45, .98), (1.2, 1.95, 1.0), (1.02, -.95, 1.36), (1.06, 1.85, 1.32), (w, -2.18, .7), (w, 2.05, .92))], h, .02)
    fenders(h, L, W, tw, .97)
    stowage(h, W, tw, .985, L)
    # riveted plates
    for s in sides():
        rivets([(s*(1.2-.18*t), y, .99+.36*t) for t in (.12, .92) for y in np.linspace(-1.0, 1.75, 11)], .015, (s, 0, .5), h)
        rivets([(s*w*(.96), -2.0+.0*i, .5) for i in range(1)], .015, (0, -1, 0), h)
        lamp_((s*.85, -1.62, 1.02), .07)
        torus(.065, .016, (s*.55, -2.22, .55), DK, rot=(90, 0, 0), seg=20, seg2=6)
        rbox(.08, .09, .1, .012, (s*.55, -2.14, .5), G)
        grille(.55, .6, (s*.42, 1.4, 1.341), 8)
    rivets([(x, -1.83+.0, .86) for x in np.linspace(-.75, .75, 11)], .015, (0, -.7, .7), h)
    with at(-.38, -1.3, 1.1, (-38, 0, 0)):
        box(.46, .05, .3, (0, 0, -.12), h, b=.012)
        box(.28, .02, .05, (0, -.028, .04), 'gloss#22304a', b=0)
        for x in sides():
            cyl(.02, .1, (x*.13, -.02, .19), G, axis='x', seg=10)
    exhaust((0, 2.2, .98))
    with node('turret', 0, -.05, 1.36):
        lathe([(.72, 0), (.72, .05)], m=G, seg=42)
        o = [(-.42, -.72), (.42, -.72), (.72, -.3), (.74, .45), (.45, .78), (-.45, .78), (-.74, .45), (-.72, -.3)]
        loft([[(x, y, .04) for x, y in o], [(x*.84, y*.84+.02, .56) for x, y in o]], h, soft=10)
        for i in range(8):
            a, b = np.array(o[i]), np.array(o[(i+1) % 8])
            n = np.array([(b-a)[1], -(b-a)[0]])
            n = n/np.linalg.norm(n)
            for t in np.linspace(.12, .88, 4 if np.linalg.norm(b-a) > .6 else 3):
                p = a*(1-t)+b*t
                rivets([(p[0]*.985, p[1]*.985, .1), (p[0]*.855, p[1]*.855+.018, .52)], .013, (n[0], n[1], .25), h)
        with node('gun', 0, -.7, .28):
            box(.5, .14, .34, (0, 0, -.17), h, b=.03)
            lathe([(.13, 0), (.12, .08), (.08, .2)], (0, -.06, 0), h, 26, (90, 0, 0))
            with at(0, -.2, 0):
                barrel(1.55, .045, G, brake='double')
            rod((.17, -.05, 0), (.17, -.55, 0), .02, G)
            lathe([(.034, 0), (.034, .24), (.028, .26)], (.17, -.08, 0), G, 14, (90, 0, 0))
        hatch(.24, (-.24, .2, .56), h, 62, 0)
        with at(.3, .15, .56):
            lathe([(.2, 0), (.2, .04), (.0, .06)], m=h, seg=26)
        with node('machine_gun', .3, -.32, .74):
            rod((0, 0, -.2), (0, 0, 0), .022, G)
            mg(.85)
        with at(-.6, -.42, .5):
            lathe([(.0, -.1), (.09, -.07), (.13, .02), (.135, .06), (.12, .07)], m=G, seg=26, rot=(90, 0, 0))
            lathe([(.12, .055), (.07, .075), (0, .08)], m='glow#fff0c0*1.1', seg=22, rot=(90, 0, 0))
            rod((0, 0, -.12), (0, 0, -.25), .02, G)
        rod((.48, .55, .56), (.52, .8, 2.0), .009, 'black', .003, 6)
        jerrycan((-.32, .88, .1), (0, 0, 90))
        jerrycan((.14, .88, .1), (0, 0, 90))
        box(.94, .24, .02, (-.08, .88, .08), G, b=.004)
        text('12', .24, (.71, .22, .2), 'white', (0, -14, 90), t=.02)
        text('12', .24, (-.71, .42, .2), 'white', (0, 14, -90), t=.02)


def tyre(r, w, m, s=1, rim=.56, lugs=26, nuts=8, chunky=True):
    """Military tyre with chevron lugs on a bolted steel rim; turns about X."""
    with at(rot=(0, s*90, 0)):
        lathe([(r*rim, -w*.42), (r*.72, -w*.5), (r*.9, -w*.47), (r*.965, -w*.36), (r*.975, 0), (r*.965, w*.36), (r*.9, w*.47), (r*.72, w*.5), (r*rim, w*.42)], m='rubber', seg=40, soft=60)
        for z in (-.5, .5):
            torus(r*.8, r*.012, (0, 0, w*z), 'rubber', seg=36, seg2=5)
        lathe([(0, -w*.3), (r*rim*1.02, -w*.38), (r*rim*1.02, w*.4), (r*rim*.92, w*.4), (r*rim*.84, w*.1), (r*rim*.5, w*.2), (r*rim*.42, w*.42), (r*rim*.3, w*.48), (0, w*.48)], m=m, seg=34, soft=35)
        bolts([(r*rim*.62*math.cos(a), r*rim*.62*math.sin(a), w*.17) for a in np.arange(nuts)*TAU/nuts], r*.032)
        for a in np.arange(5)*TAU/5+.3:
            lathe([(r*.05, 0), (r*.04, .004), (0, .004)], (r*rim*.76*math.cos(a), r*rim*.76*math.sin(a), w*.125), 'black', 12)
        S.stack.append(np.eye(4))
        n0 = len(S.parts)
        for e in sides():
            with at(0, 0, 0, (0, 0, 0)):
                hull([(x*w*.0+e*w*q, y*r*.05+e*r*.06*q*2, z) for x in (0,) for q in (.04, .48) for y in sides() for z in (-r*.03, r*.028 if q < .3 else -r*.02)], 'rubber#232326', 0)
        ps = S.parts[n0:]
        del S.parts[n0:]
        S.stack.pop()
        for p in ps:
            Vs = []
            for i in range(lugs):
                a = i*TAU/lugs
                er, et = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
                M = np.c_[[0, 0, 1.], et, er]
                Vs.append(p.V @ M.T+er*r*.972)
            F = p.F if np.linalg.det(np.c_[[0, 0, 1.], [0, 1., 0], [1., 0, 0]]) > 0 else p.F[:, ::-1]
            emit(np.vstack(Vs), np.vstack([F+i*len(p.V) for i in range(lugs)]), 'rubber#232326', soft=15)


@asset('military', 'half-track-truck', TK, 'armour transport vehicle ww2', most=15800, after=lambda: grime('#7d6c4c', 1.4, add=600, kinds=('paint', 'cloth', 'rubber')))
def _():
    h = 'paint#5a6440'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.86, -2.1, .44):
            tyre(.44, .26, h, s)
        with at(s*.84, 0, 0):
            a, b = .12, 1.72
            path = loop_(a, b, .03, .3, .02, za=.42, zb=.4)
            treads(path, .3, .12, m='rubber#26262a', th=.025)
            with at(0, a, .42):
                sprocket(.265, .2, h, s, 11)
            with at(0, b, .4):
                road_wheel(.25, .18, h, s, 5, False)
            for i, y in enumerate(np.linspace(.52, 1.32, 4)):
                with at(0, y, .185):
                    road_wheel(.13, .2, h, s, 0, True, 20)
            for y in (.62, 1.22):
                extr([(-.22, .17), (.22, .17), (.1, .42), (-.1, .42)], .05, (s*.12, y, 0), h, 'yz', b=.01)
            with at(0, .92, .66):
                road_wheel(.07, .18, h, s, 0, True, 16)
            beam((0, a+.1, .5), (0, b-.1, .47), .05, .07, G)
        # flared front wings
        def wing_(u, v):
            q = spline([(-2.68, .5), (-2.56, .82), (-2.1, .97), (-1.62, .86), (-1.3, .6), (-1.0, .58)], 5)
            i = u*(len(q)-1)
            y, z = [np.interp(i, range(len(q)), q[:, j]) for j in (0, 1)]
            return s*(.58+.44*v), y, z-.05*v**4
        sheet(wing_ if s > 0 else (lambda u, v: wing_(u, 1-v)), 24, 6, h, .02, soft=60)
        lamp_((s*.72, -2.62, 1.12), .09)
        rod((s*.72, -2.55, .9), (s*.72, -2.58, 1.04), .02, G)
        box(.36, .72, .035, (s*.84, -.75, .56), h, b=.01)
        for i in range(5):
            box(.32, .03, .008, (s*.84, -1.0+i*.12, .594), G, b=.002)
    # chassis, axles, armoured bonnet with louvres and shuttered radiator
    for s in sides():
        box(.09, 4.9, .15, (s*.36, -.1, .5), G, b=.012)
    cyl(.045, 1.5, (0, -2.1, .44), G, axis='x', seg=14)
    ball(.13, (0, -2.1, .44), G, seg=18, rows=10)
    cyl(.05, 1.5, (0, .12, .42), G, axis='x', seg=14)
    for s in sides():
        for i in range(4):
            tube([(s*.36, -2.55+i*.03, .53-.02*i), (s*.36, -2.1, .41-.02*i), (s*.36, -1.65-i*.03, .53-.02*i)], .016, DK, 6, 4, flat=2.2)
    hull([(x*q, y, z) for x in sides() for q, y, z in ((.5, -2.6, .66), (.5, -2.6, 1.3), (.42, -2.56, 1.42), (.62, -1.0, .66), (.72, -1.0, 1.42), (.6, -1.0, 1.6))], h, .02)
    for i in range(7):
        box(.84, .035, .062, (0, -2.615, .74+i*.083), h, (32, 0, 0), b=.004)
    box(.9, .02, .64, (0, -2.603, .7), 'black', b=0)
    for s in sides():
        louvres(.62, .28, 7, (s*.592, -1.75, .92), (0, 0, s*(90+3.8) if s > 0 else -(90+3.8)), h, depth=.03)
        rivets([(s*(.51+.21*(y+2.6)/1.6), y, 1.32) for y in np.linspace(-2.5, -1.1, 11)], .013, (s, 0, 0), h)
    # winch roller bumper
    box(1.5, .1, .16, (0, -2.92, .5), h, b=.012)
    for s in sides():
        beam((s*.36, -2.5, .57), (s*.36, -2.9, .57), .08, .12, G)
    cyl(.1, .62, (0, -2.98, .6), DK, axis='x', seg=24)
    for i in range(12):
        torus(.105, .013, ((i-5.5)*.045, -2.98, .6), 'steel', axis='x', seg=22, seg2=5)
    # armoured crew box: sides, rear with door, bench seats, windscreen shutter held open
    box(1.96, 3.25, .05, (0, .66, .82), G, b=0)
    for s in sides():
        extr([(-1.0, .84), (2.28, .84), (2.28, 1.78), (-.45, 1.78), (-1.0, 1.52)], .035, (s*.98, 0, 0), h, 'yz', b=.006)
        rivets([(s*1.0, y, z) for z in (.9, 1.72) for y in np.linspace(-.35, 2.2, 18)], .014, (s, 0, 0), h)
        rivets([(s*1.0, y, z) for y in (-.36, .55, 1.4, 2.2) for z in np.linspace(1.02, 1.6, 5)], .014, (s, 0, 0), h)
        extr(rrect(.5, .22, .02, 3), .022, (s*1.002, -.66, 1.42), h, 'yz', b=.005)
        box(.012, .3, .035, (s*1.016, -.66, 1.42), 'black', b=0)
        rbox(.34, 2.3, .09, .03, (s*.76, 1.0, 1.12), 'cloth#6a5440')
        for i in range(5):
            box(.345, .015, .01, (s*.76, .1+i*.46, 1.205), 'leather#3a2a20', b=0)
        rbox(.07, 2.3, .34, .03, (s*.93, 1.0, 1.24), 'cloth#6a5440')
        jerrycan((s*1.1, -.62, .62), (0, 0, 0))
        star_(.26, (s*1.004, .95, 1.31), (0, 0, 90*s))
        for i in range(3):
            tube([(s*1.0, 1.75-.02*i, 1.42+.1*i), (s*1.05, 1.75-.02*i, 1.42+.1*i), (s*1.05, 2.1-.02*i, 1.42+.1*i), (s*1.0, 2.1-.02*i, 1.42+.1*i)], .012, G, 6, 0)
    for s in sides():
        box(.62, .035, .94, (s*.66, 2.28, .84), h, b=.006)
    box(.66, .03, .9, (0, 2.29, .86), h, b=.008)
    for z in (1.02, 1.58):
        cyl(.016, .1, (-.35, 2.32, z), G, seg=10)
    tube([(.2, 2.31, 1.3), (.2, 2.36, 1.3), (.2, 2.36, 1.42), (.2, 2.31, 1.42)], .01, G, 6, 0)
    with at(0, -1.02, 1.5):
        for s in sides():
            box(.05, .03, .44, (s*.93, .08, .02), h, (-20, 0, 0), b=.004)
        box(1.9, .03, .06, (0, .0, 0), h, b=.004)
        box(1.8, .03, .05, (0, .16, .42), h, b=.004)
        box(.05, .03, .44, (0, .08, .02), h, (-20, 0, 0), b=.004)
        for s in sides():
            box(.84, .012, .38, (s*.45, .08, .05), 'glass', (-20, 0, 0), b=0)
        box(1.8, .42, .02, (0, -.12, .5), h, (8, 0, 0), b=.004)
        for s in sides():
            box(.3, .06, .024, (s*.45, -.14, .505), 'black', (8, 0, 0), b=0)
            rod((s*.8, .14, .42), (s*.8, -.26, .46), .01, G, seg=6)
    # cab: wheel, seats, dashboard
    box(1.7, .06, .2, (0, -.92, 1.28), G, b=.01)
    for i in range(3):
        lathe([(.045, 0), (.045, .012), (0, .012)], (.32+i*.12, -.885, 1.4), 'black', 18, (-90, 0, 0))
        torus(.046, .006, (.32+i*.12, -.875, 1.4), 'chrome', axis='y', seg=20, seg2=5)
    with at(.42, -.72, 1.42, (55, 0, 0)):
        torus(.19, .015, m='black', seg=32, seg2=7)
        for i in ring(3, 0):
            rod((0, 0, 0), (.185, 0, 0), .01, G, seg=6)
        rod((0, 0, 0), (0, 0, -.3), .018, G)
    for s in sides():
        rbox(.5, .46, .12, .04, (s*.42, -.42, 1.0), 'cloth#6a5440')
        rbox(.5, .1, .46, .04, (s*.42, -.17, 1.06), 'cloth#6a5440', (-8, 0, 0))
    # gun ring over the co-driver
    with at(-.42, -.3, 1.9):
        torus(.42, .03, m=G, seg=44, seg2=8)
        for a in (40, 140, 220, 320):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            rod((.42*c, .42*s, 0), (.46*c, .4*s, -.42), .022, G)
        with node('machine_gun', 0, -.42, .16):
            rod((0, 0, -.16), (0, 0, 0), .03, G)
            mg(1.15)
            extr(rrect(.5, .42, .05, 3), .015, (0, -.24, .1), h, b=.003, holes=[rrect(.1, .16, .02, 2, 0, -.06)])
    # rolled canvas and packs
    lathe([(0, -.8), (.11, -.8), (.12, -.6), (.115, .6), (.11, .8), (0, .8)], (0, 2.45, 1.55), 'cloth#7a7250', 20, (0, 90, 0))
    for x in (-.5, 0, .5):
        torus(.122, .012, (x, 2.45, 1.55), G, axis='x', seg=22, seg2=6)
    for s in sides():
        rbox(.3, .16, .34, .05, (s*.62, 2.4, 1.0), 'cloth#6a6a48')


@asset('military', 'howitzer-field-gun', TK, 'artillery cannon towed', after=lambda: grime('#7d6c4c', .9))
def _():
    h = 'paint#5a6440'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.86, 0, .55):
            tyre(.55, .22, h, s, lugs=30)
        # split box trails with spades, handles and lunette
        a, b = np.array([s*.22, .12, .56]), np.array([s*1.0, 3.2, .13])
        beam(tuple(a), tuple(b), .13, .17, h)
        for t in (.12, .38, .64, .9):
            p = a+(b-a)*t
            with at(*p, (0, 0, math.degrees(math.atan2((b-a)[1], (b-a)[0]))-90)):
                box(.15, .05, .195, (0, 0, -.0975), h, b=.008)
        with at(*b, (0, 0, -s*14)):
            box(.42, .04, .42, (0, .06, -.32), G, (-14, 0, 0), b=.01)
            for x in (-.12, .12):
                extr([(0, .0), (.26, .12), (.0, .2)], .02, (x, -.24, -.12), G, 'yz', b=.003)
            torus(.075, .02, (0, .16, .05), DK, seg=22, seg2=7)
            for x in sides():
                tube([(x*.07, -.55, .1), (x*.07, -.55, .2), (x*.07, -.25, .19), (x*.07, -.25, .08)], .014, G, 7, 2)
        rod(tuple(a+(b-a)*.3+[0, 0, .12]), tuple(a+(b-a)*.72+[0, 0, .12]), .022, 'walnut')
    cyl(.06, 1.62, (0, 0, .55), G, axis='x', seg=20)
    rbox(.5, .46, .3, .05, (0, .02, .42), h)
    # folding shield with apron, rivets and a sighting slot
    for s in sides():
        pts = np.array([(.22, .42), (.74, .42), (.78, .5), (.78, 1.3), (.56, 1.62), (.22, 1.62)])*[s, 1]
        with at(0, -.36, 0, (-9, 0, 0)):
            extr(pts if s > 0 else pts[::-1], .022, m=h, b=.004)
            rivets([(s*x, -.012, z) for x, z in [(.26, q) for q in np.linspace(.5, 1.55, 8)]+[(.74, q) for q in np.linspace(.55, 1.28, 6)]+[(.4, .47), (.55, .47), (.4, 1.57)]], .014, (0, -1, 0), h)
            box(.42, .03, .04, (s*.49, -.02, .92), h, b=.005)
            apr = np.array([(.22, .16), (.7, .16), (.74, .4), (.22, .4)])*[s, 1]
            extr(apr if s > 0 else apr[::-1], .02, (0, .02, 0), h, b=.004)
            for x in (.32, .62):
                cyl(.016, .1, (s*x, -.01, .41), G, axis='x', seg=10)
        beam((s*.5, -.44, 1.25), (s*.3, .2, .75), .025, .04, G)
    box(.16, .02, .1, (-.42, -.5, 1.18), 'black', (-9, 0, 0), b=0)
    # cradle, recoil cylinders, barrel, breech
    with node('barrel', 0, 0, .98, (-14, 0, 0)):
        hull([(x*q, y, z) for x in sides() for q, y, z in ((.13, -1.25, -.2), (.15, .85, -.26), (.13, -1.25, -.06), (.15, .85, -.06))], h, .02)
        for x in sides():
            box(.02, 1.9, .03, (x*.15, -.2, -.075), G, b=.004)
        for z, r in ((-.17, .055), (.235, .06)):
            lathe([(0, -.02), (r*.7, -.02), (r, .02), (r, 1.5), (r*.72, 1.55), (r*.72, 1.62), (0, 1.62)], (0, .42, z), h if z > 0 else G, 22, (90, 0, 0))
        for y in (.3, -.35, -1.0):
            lathe([(.12, -.03), (.145, -.025), (.145, .025), (.12, .03)], (0, y, .06), G, 26, (90, 0, 0))
            box(.09, .055, .16, (0, y, .13), G, b=.008)
        lathe([(.125, -.7), (.125, .1), (.11, .5), (.095, 1.2), (.088, 2.45), (.088, 2.5)], (0, 0, .06), h, 30, (90, 0, 0))
        with at(0, -2.44, .06):
            lathe([(.088, 0), (.13, .03), (.13, .13), (.095, .16), (.095, .22), (.145, .25), (.145, .37), (.115, .41), (.06, .41), (.055, .2)], m=G, seg=30, rot=(90, 0, 0))
            for s in sides():
                box(.02, .05, .11, (s*.093, -.19, 0), 'black', c=True, b=0)
            cyl(.058, .004, (0, -.33, 0), 'black', axis='y', seg=20, b=0)
        rbox(.33, .36, .34, .03, (0, .82, -.11), G)
        box(.2, .1, .24, (.0, 1.02, -.05), DK, b=.02)
        cyl(.075, .06, (0, 1.05, .06), DK, axis='y', seg=22)
        tube([(.1, 1.04, .12), (.22, 1.08, .16), (.28, 1.1, .08)], .016, G, 8, 3)
        ball(.032, (.285, 1.1, .065), 'black', seg=14, rows=9)
    for s, z in ((-1, .92), (1, .82)):
        rbox(.1, .16, .2, .02, (s*.24, .26, z-.12), h)
        with at(s*.31, .3, z, (0, s*90, 0)):
            torus(.13, .013, m=G, seg=30, seg2=7)
            for i in ring(3, 0):
                rod((0, 0, 0), (.128, 0, 0), .009, G, seg=6)
            rod((.09, .09, 0), (.09, .09, .09), .013, 'walnut', seg=10)
            lathe([(.03, -.07), (.03, .012), (0, .014)], m=G, seg=16)
    with at(-.36, .12, 1.12):
        rod((0, 0, -.2), (0, 0, .05), .02, G)
        rbox(.075, .12, .1, .015, (0, 0, .04), 'black', k=2)
        cyl(.024, .1, (0, .08, .11), 'black', axis='y', seg=14)
        cyl(.018, .002, (0, -.062, .1), 'gloss#3a5a8a', axis='y', seg=14, b=0)
    # shells: two standing, crate with rounds and a spent case
    def shell(live=True):
        lathe([(0, 0), (.058, 0), (.06, .006), (.055, .012), (.055, .02), (.059, .03), (.055, .36), (.05, .37)], m='brass', seg=24)
        if live:
            lathe([(.05, .36), (.05, .47), (.051, .475), (.051, .49), (.05, .495), (.044, .58), (.028, .66), (.014, .705), (0, .71)], m=h, seg=24, sm=1)
            lathe([(.0515, .473), (.0515, .488)], m='copper', seg=24)
            lathe([(.049, .553), (.0445, .59)], m='paint#e8c030', seg=22)
    for i in range(2):
        with at(1.42+i*.16, .55+.06*i, 0):
            shell()
    with at(1.55, 1.25, .06, (90, 0, 62)):
        shell(False)
    with at(1.62, .98, 0, (0, 0, -6)):
        for y in sides():
            box(.86, .025, .1, (0, y*.2, .015), 'pine', b=.004)
            box(.86, .025, .1, (0, y*.2, .13), 'pine', b=.004)
        for x in sides():
            box(.025, .375, .215, (x*.415, 0, .015), 'pine', b=.004)
            for y in sides():
                box(.05, .02, .22, (x*.36, y*.222, .012), 'oak', b=.003)
        box(.84, .4, .02, m='pine', b=0)
        for i in range(3):
            with at(-.36, -.125+i*.125, .1, (0, 90, 0)):
                shell()


@asset('military', 'anti-air-gun-quad', TK, 'flak artillery turret defence', after=lambda: grime('#7a6c54', .8))
def _():
    g, h = G, 'paint#6a7058'
    # cruciform outriggers with screw jacks
    for i in ring(4, 0, 45):
        beam((.35, 0, .2), (1.38, 0, .13), .18, .14, h)
        for x in (.62, .95):
            box(.05, .2, .165, (x, 0, .1 if x < .8 else .075), h, b=.01)
        with at(1.42, 0, 0):
            lathe([(.2, 0), (.2, .025), (.14, .05), (.05, .07), (.045, .32), (0, .32)], m=g, seg=28)
            coil(.046, .008, .08, .29, 8, g, 6, 14)
            lathe([(.075, -.06), (.085, -.05), (.085, .05), (.075, .06)], (0, 0, .17), h, 24)
            tube([(-.11, 0, .31), (.11, 0, .31)], .014, g, 8, 0)
            for e in sides():
                ball(.022, (e*.11, 0, .31), g, seg=12, rows=8)
        rivets([(x, y*.06, .205-.065*(x-.35)/1.03+.07) for x in np.linspace(.5, 1.25, 7) for y in sides()], .012, (0, 0, 1), h)
    lathe([(0, .06), (.5, .06), (.55, .1), (.55, .32), (.52, .36), (0, .36)], m=h, seg=48)
    bolts([(.48*math.cos(a), .48*math.sin(a), .36) for a in np.arange(12)*TAU/12], .022)
    with node('mount', 0, 0, .38):
        lathe([(0, 0), (.53, 0), (.53, .04), (.5, .07), (0, .08)], m=g, seg=46)
        rbox(.86, 1.0, .06, .02, (0, .22, .075), h)
        for i in range(6):
            box(.7, .02, .008, (0, -.12+i*.13, .134), g, b=.002)
        for s in sides():
            o = spline([(-.38, 0), (.36, 0), (.24, .5), (.15, .88)], 3)
            a = arc(.14, 10, 170, 9, .0, .9)
            extr(np.vstack([[(-.38, 0), (.36, 0)], [(.24, .5)], a, [(-.2, .5)]]), .05, (s*.37, 0, .1), h, 'yz', b=.01, holes=[circ(.1, 20, .02, .33), circ(.055, 16, 0, .62)])
            lathe([(.12, 0), (.12, .02), (.07, .05), (.05, .055), (0, .055)], (s*.395, 0, 1.0), g, 28, (0, s*90, 0))
            bolts([(s*.415, .092*math.cos(q), 1.0+.092*math.sin(q)) for q in np.arange(6)*TAU/6], .014, (s, 0, 0))
            # splinter shield, bent, with rivets
            with at(s*.6, -.42, .42, (-8, 0, -s*20)):
                q = np.array([(-.24, 0), (.2, 0), (.24, .1), (.24, .62), (.12, .82), (-.24, .82)])*[s, 1]
                extr(q if s > 0 else q[::-1], .02, m=h, b=.004)
                rivets([(s*x, -.011, z) for x, z in ((-.2, .06), (-.2, .3), (-.2, .54), (-.2, .77), (.16, .05), (.2, .3), (.2, .56), (.0, .05), (-.05, .78))], .013, (0, -1, 0), h)
            beam((s*.4, -.1, .5), (s*.56, -.4, .62), .03, .05, g)
        # gunner's tractor seat, foot pedals, hand wheels
        with at(0, .66, .3):
            tube([(0, -.3, -.12), (0, -.12, -.1), (0, 0, .0)], .028, g, 10, 3)
            sheet(lambda u, v: ((u-.5)*.42*(1-.25*(1-v)), -.16+.34*v, .04+.05*(2*u-1)**2+.1*max(0, v-.6)**1.4*3-.015*math.sin(v*math.pi)), 16, 12, 'steel', .012, soft=70)
            stamp(lambda: lathe([(.016, 0), (0, .001)], m='black', seg=10), [((x*.09, y*.08, .056+.05*(x*.43)**2), (0, 0, 1)) for x in (-1, 0, 1) for y in (-1, 0)])
            rbox(.36, .06, .26, .03, (0, .22, .16), 'leather#4a3a2a', (-10, 0, 0))
        for s in sides():
            beam((s*.16, -.02, .14), (s*.16, .18, .22), .02, .03, g)
            box(.11, .16, .015, (s*.16, .2, .2), g, (20, 0, 0), b=.004)
            with at(s*.3, .34, .78, (0, s*90, 0)):
                torus(.105, .011, m=g, seg=28, seg2=6)
                for i in ring(3, 0):
                    rod((0, 0, 0), (.1, 0, 0), .008, g, seg=6)
                rod((.075, .07, 0), (.075, .07, -s*0+.075), .012, 'walnut', seg=10)
                rod((0, 0, 0), (0, 0, -.12), .016, g)
            beam((s*.36, .12, .7), (s*.31, .34, .78), .03, .05, g)
        with node('guns', 0, 0, 1.0, (-32, 0, 0)):
            cyl(.065, .86, m=g, axis='x', seg=26)
            for x in sides():
                for z in sides():
                    with at(x*.2, 0, z*.135):
                        rbox(.12, .74, .135, .018, (0, .08, -.0675), g, k=2)
                        box(.075, .5, .02, (0, .06, .067), g, b=.004)
                        lathe([(.045, 0), (.05, .02), (.05, .16), (.032, .2), (.03, .24)], (0, -.28, 0), g, 20, (90, 0, 0))
                        lathe([(.024, 0), (.022, .9), (.02, 1.15)], (0, -.46, 0), g, 16, (90, 0, 0))
                        for j in range(9):
                            lathe([(.024, 0), (.036, .006), (.036, .018), (.024, .024)], (0, -.5-j*.045, 0), DK, 16, (90, 0, 0))
                        lathe([(.02, 0), (.03, .02), (.056, .16), (.052, .17), (.046, .16), (.018, .04)], (0, -1.6, 0), g, 24, (90, 0, 0))
                        stamp(lambda: lathe([(.008, 0), (0, .0008)], m='black', seg=8), [((.043*math.cos(a), -1.6-.095, .043*math.sin(a)), (math.cos(a), .18, math.sin(a))) for a in np.arange(8)*TAU/8])
                        box(.05, .1, .06, (0, .47, -.03), DK, b=.01)
                        # belts from the drums
                        for j in range(7):
                            q = j/6
                            cyl(.0095, .11, (x*(.06+.09*q), .02, .02-.02*math.sin(q*3)*z), 'brass', axis='y', seg=8)
                with at(x*.43, .06, 0):
                    lathe([(0, -.1), (.2, -.1), (.215, -.085), (.215, .085), (.2, .1), (0, .1)], m=h, seg=38, rot=(0, 90, 0))
                    for i in ring(8, 0, 0, 'x'):
                        box(.21, .016, .14, (0, 0, .055), h, b=.003)
                    lathe([(.05, 0), (.05, .02), (0, .024)], (x*.1, 0, 0), g, 20, (0, x*90, 0))
            # ring sight on its arm
            rod((0, -.06, .05), (0, -.3, .34), .014, g)
            with at(0, -.33, .36):
                for r in (.045, .09, .135):
                    torus(r, .005, m=g, axis='y', seg=34, seg2=5)
                for a in (0, 45, 90, 135):
                    with at(rot=(0, a, 0)):
                        rod((-.135, 0, 0), (.135, 0, 0), .003, g, seg=5)
            rod((0, .3, .05), (0, .34, .36), .01, g)
            ball(.013, (0, .34, .365), g, seg=10, rows=7)
    # ammunition boxes and spent cases on the ground
    for x, y, a in ((-1.0, .95, 20), (-.72, 1.15, -8)):
        with at(x, y, 0, (0, 0, a)):
            rbox(.2, .36, .22, .015, m='paint#4a5238', k=2)
            box(.21, .37, .03, (0, 0, .2), 'paint#4a5238', b=.006)
            tube([(0, -.09, .23), (0, -.08, .265), (0, .08, .265), (0, .09, .23)], .009, g, 7, 2)
    for i in range(16):
        a, r = i*2.4+.5, rand(.75, 1.25)
        with at(r*math.cos(a), r*math.sin(a), .0125, (90, 0, rand(0, 360))):
            lathe([(0, 0), (.0125, 0), (.0115, .005), (.0125, .01), (.0105, .08), (.0085, .085)], m='brass', seg=10)


def radial(r, n=9, m=G):
    """Radial engine face: crankcase, finned cylinders and push rods. Faces -Y."""
    lathe([(0, .0), (r*.2, .0), (r*.3, -r*.1), (r*.34, -r*.4), (0, -r*.4)][::-1], m=m, seg=24, rot=(90, 0, 0))
    for i in range(n):
        with at(rot=(0, i*360/n, 0)):
            lathe([(r*.13, r*.3)]+[(r*(.17 if j % 2 else .13), r*(.36+j*.05)) for j in range(9)]+[(r*.15, r*.82), (0, r*.84)], (0, r*.16, 0), DK, 14)
            for e in sides():
                rod((e*r*.07, 0, r*.28), (e*r*.1, r*.04, r*.8), r*.018, 'chrome', seg=6)


def foil(n=11):
    """Closed aerofoil section: (chord fraction, height fraction) pairs, leading edge first, counter-clockwise."""
    t = np.linspace(0, 1, n)
    x = t*t*(3-2*t)
    y = .6*(1.4845*np.sqrt(x)-.63*x-1.758*x**2+1.4215*x**3-.518*x**4)
    up, lo = np.c_[x, y*1.15], np.c_[x, -y*.6]
    return np.vstack([lo[:-1], up[::-1][:-1]])


def wing_loft(stations, m, s=1, thick=1.):
    """Wing from (x, leading y, chord, z, thickness) stations on the s side."""
    f = foil()
    R = [[(s*x, y+c*q[0], z+c*th*thick*q[1]) for q in f] for x, y, c, z, th in stations]
    loft([r if s < 0 else r[::-1] for r in R], m, soft=45)


@asset('military', 'bomber-propeller-plane', TK+' flight', 'aircraft ww2 aeroplane', most=18500, after=lambda: grime('#3a3a30', .1, .3, .3))
def _():
    c, c2 = '#5f6b4c', '#8a94a0'
    n = 40

    def sec(y, rx, ru, rl, zc):
        t = np.arange(n)*TAU/n
        return np.c_[rx*np.cos(t), np.full(n, y), zc+np.where(np.sin(t) > 0, ru, rl)*np.sin(t)]
    st = [(-4.9, .55, .5, .52, 2.62), (-4.4, .84, .8, .82, 2.62), (-3.4, 1.02, 1.02, 1.0, 2.62), (-1.5, 1.08, 1.1, 1.08, 2.62), (1.0, 1.04, 1.06, 1.02, 2.64), (3.5, .84, .88, .78, 2.75), (5.8, .55, .62, .5, 2.92), (7.7, .28, .4, .28, 3.05), (8.4, .1, .18, .12, 3.08)]
    Y = np.linspace(-4.9, 8.4, 46)
    A = np.array(st)
    from scipy.interpolate import PchipInterpolator
    f = PchipInterpolator(A[:, 0], A[:, 1:])
    loft([sec(y, *f(y)) for y in Y], 'paint', soft=70)
    rework(S.parts[-1], None, lambda V, N, C: mix(c2, c, np.clip((V[:, 2]-2.42+.1*np.sin(V[:, 1]*2.3))*9, 0, 1)))
    # panel seams and rivet lines
    for y in (-3.9, -3.0, -2.1, -.8, .5, 1.8, 3.1, 4.4, 5.6, 6.7):
        o = sec(y, *(f(y)*[1.002, 1.002, 1.002, 1]))
        tube(o, .006, 'paint#4a5540', 4, 0, True)
    # glazed nose with frames and a gun
    rn = [(0, 0), (.3, .06), (.47, .22), (.56, .46)]
    lathe([(0, .0), (.28, .05), (.46, .2), (.545, .42), (.55, .5)], (0, -5.4, 2.62), 'gloss#6a90a8', 34, (-90, 0, 0), sm=2)
    for a in range(0, 360, 45):
        with at(0, -5.4, 2.62, (0, a, 0)):
            tube([(0, -.006, .1), (0, .045, .285), (0, .2, .468), (0, .42, .553), (0, .52, .556)], .014, 'paint'+c, 6, 3)
    for r_, y in ((.29, -5.35), (.465, -5.2), (.555, -4.93)):
        torus(r_, .014, (0, y, 2.62), 'paint'+c, axis='y', seg=36, seg2=6)
    rod((0, -5.35, 2.56), (0, -5.95, 2.5), .03, G)
    lathe([(.03, 0), (.045, .02), (.045, .3), (.03, .32)], (0, -5.38, 2.56), G, 14, (96, 0, 0))
    # stepped cockpit glazing
    G_ = [(-3.75, .3, 3.5), (-3.35, .55, 3.98), (-2.4, .56, 4.05), (-1.7, .3, 3.72)]
    hull([(x*w, y, z) for x in sides() for w, y, z in ((.62, -3.85, 3.4), (.5, -3.3, 3.98), (.5, -2.4, 4.04), (.72, -3.2, 3.45), (.72, -2.3, 3.5), (.4, -1.5, 3.66))], 'gloss#5a7a90', .02)
    for s in sides():
        for a, b in (((.62, -3.86, 3.4), (.5, -3.31, 4.0)), ((.5, -3.31, 4.0), (.5, -2.4, 4.06)), ((.73, -3.2, 3.46), (.5, -3.3, 4.0)), ((.74, -2.75, 3.48), (.52, -2.85, 4.03)), ((.73, -2.3, 3.5), (.5, -2.4, 4.06)), ((.21, -3.87, 3.41), (.17, -3.32, 4.0)), ((.5, -2.4, 4.06), (.4, -1.48, 3.68))):
            tube([(s*a[0], a[1], a[2]), (s*b[0], b[1], b[2])], .018, 'paint'+c, 6, 0)
        tube([(s*.63, -3.86, 3.4), (s*.74, -3.2, 3.45), (s*.74, -2.3, 3.5), (s*.4, -1.48, 3.66)], .02, 'paint'+c, 6, 0)
    for q in ((-3.31, 4.0), (-2.86, 4.035), (-2.4, 4.06)):
        tube([(-.5, *q), (.5, *q)], .018, 'paint'+c, 6, 0)
    for s in sides():
        # wings with ailerons, flaps, tips lights
        wing_loft([(.6, -1.55, 3.4, 2.42, .2), (2.6, -1.42, 3.05, 2.5, .18), (5.4, -1.2, 2.5, 2.66, .16), (8.2, -.85, 1.75, 2.85, .13), (9.1, -.58, 1.2, 2.92, .1), (9.45, -.25, .5, 2.95, .06)], 'paint'+c, s)
        for x0, x1, k0, k1 in ((1.1, 4.9, .74, .74), (5.4, 8.6, .74, .74)):
            q = []
            for x in (x0, x1):
                ly, ch, z, th = [np.interp(x, [.6, 2.6, 5.4, 8.2, 9.1], v) for v in ([-1.55, -1.42, -1.2, -.85, -.58], [3.4, 3.05, 2.5, 1.75, 1.2], [2.42, 2.5, 2.66, 2.85, 2.92], [.2, .18, .16, .13, .1])]
                q.append((s*x, ly+ch*.74, z+ch*th*.4))
            tube(q, .014, DK, 5, 0)
            for p in q:
                tube([p, (p[0], p[1]+.55, p[2]-.12)], .012, DK, 5, 0)
        ball(.06, (s*9.42, .0, 2.96), 'glow#ff4030*1.0' if s > 0 else 'glow#40ff60*1.0', seg=14, rows=8)
        with at(s*6.7, -.12, 2.988, (0, -s*3.6, 0)):
            extr(circ(.62, 36), .02, m='paint#27407a', plane='xy', b=0)
            extr(star(5, .6, .24, 90), .02, (0, 0, .006), 'white', 'xy', b=0)
        # nacelles with cowl flaps, exhaust stacks, radial engines and props
        for k, x in enumerate((2.6, 5.4)):
            z, y0 = (2.5, -2.75) if k == 0 else (2.66, -2.45)
            with at(s*x, y0, z):
                lathe([(.4, .06), (.45, .0), (.52, .05), (.57, .3), (.57, .62), (.54, .72)], m='paint'+c, seg=38, rot=(-90, 0, 0), sm=1)
                lathe([(.4, .06), (.4, .5), (0, .5)], m='black', seg=30, rot=(-90, 0, 0))
                lathe([(.52, .74), (.56, 1.0), (.52, 1.8), (.38, 3.0), (.12, 4.3 if k == 0 else 3.9), (0, 4.4 if k == 0 else 4.0)], m='paint'+c, seg=34, rot=(-90, 0, 0), sm=1)
                for i in ring(14, 0, 0, 'y'):
                    box(.2, .17, .012, (0, .8, .56), 'paint'+c, (9, 0, 0), b=.003)
                with at(0, .26, 0):
                    radial(.42)
                for e in sides():
                    tube([(e*.5, .85, -.22), (e*.62, 1.0, -.27), (e*.62, 1.35, -.28)], .06, 'rust#4a3a34', 12, 3)
                with node(f"propeller_{'l' if s > 0 else 'r'}{k+1}", 0, -.28, 0):
                    lathe([(0, 0), (.06, .02), (.12, .1), (.14, .24), (.14, .32), (0, .32)], (0, -.12, 0), 'chrome', 24, (-90, 0, 0), sm=1)
                    for i in ring(3, 0, 20, 'y'):
                        cyl(.05, .16, (.14, .05, 0), 'steel', axis='x', seg=14)
                        def blade(u, v):
                            w = .24*math.sin(math.pi*min(1, .22+.72*u))**.8*(1 if u < .92 else max(.05, 1-((u-.92)/.08)**2)**.5)
                            t = math.radians(38-26*u)
                            q = (v-.5)*w
                            return .14+1.22*u, .05-q*math.sin(t), q*math.cos(t)
                        sheet(blade, 14, 4, 'black', .022, soft=50)
                        sheet(lambda u, v: tuple(np.array(blade(.9+.1*u, v))*[1.002, 1, 1.01]), 3, 4, 'paint#e8c030', .025, soft=50)
        # main gear
        with at(s*2.6, -1.35, 0):
            with at(0, 0, .5):
                tyre(.5, .3, 'steel', s, lugs=1, nuts=8)
            for e in sides():
                rod((e*.2, 0, .5), (e*.17, .1, 1.35), .05, 'chrome')
                rod((e*.17, .1, 1.3), (e*.15, .2, 2.35), .07, 'steel')
                extr([(-.55, 0), (.75, 0), (.65, .6), (-.45, .6)], .025, (e*.38, .3, 1.55), 'paint'+c2, 'yz', b=.005)
            tube([(-.2, 0, .5), (.2, 0, .5)], .04, 'steel', 12, 0)
            rod((0, .15, 1.6), (0, 1.0, 2.35), .04, 'steel')
        # tail
        wing_loft([(.1, 6.5, 1.75, 3.05, .12), (1.8, 6.75, 1.4, 3.1, .1), (3.0, 7.05, .95, 3.14, .08), (3.35, 7.3, .5, 3.15, .06)], 'paint'+c, s)
        tube([(s*.5, 7.65, 3.12), (s*2.9, 7.65, 3.16)], .012, DK, 5, 0)
        for i in range(5):
            with at(s*1.02, 1.0+i*.55, 2.95, (0, -s*12, 0)):
                cyl(.13, .04, m='gloss#22384a', axis='x', seg=22)
                torus(.135, .016, (s*.018, 0, 0), 'paint'+c, axis='x', seg=26, seg2=6)
        with at(s*1.0, 3.0, 2.72, (0, 0, 90*s)):
            extr(circ(.42, 34), .02, (0, .16, 0), 'paint#27407a', b=0)
            extr(star(5, .41, .16), .03, (0, .16, 0), 'white', b=0)
    # fin and rudder, tail turret, top turret, belly bombs, aerials
    o = spline([(6.0, 3.25), (6.9, 3.6), (7.35, 4.7), (7.75, 5.35), (8.35, 5.5), (8.7, 5.0), (8.75, 3.9), (8.55, 3.05)], 5)
    loft([[(e*q, y, z) for y, z in inset(np.array(o), k)] for e, q, k in ((-1, .09, .12), (-1, .06, .0), (1, .06, .0), (1, .09, .12))], 'paint'+c, soft=40)
    for s in sides():
        tube([(s*.093, 8.0, 3.3), (s*.093, 8.03, 5.3)], .01, DK, 5, 0)
        text('42', .5, (s*.092, 7.2 if s > 0 else 7.75, 3.95), 'paint#e8c030', (0, 0, 90*s), t=.03)
    with at(0, 1.1, 3.62):
        lathe([(.52, 0), (.52, .1), (.48, .12)], m=G, seg=34)
        lathe([(.47, .1), (.45, .3), (.34, .5), (.18, .58), (0, .6)], m='gloss#5a7a90', seg=32, sm=1)
        for i in ring(6, 0):
            tube([(.475, 0, .1), (.457, 0, .3), (.347, 0, .505), (.18, 0, .59), (0, 0, .61)], .012, 'paint'+c, 5, 2)
        for s in sides():
            rod((s*.12, -.35, .3), (s*.12, -1.25, .42), .028, G)
            lathe([(.028, 0), (.042, .02), (.042, .4), (.028, .42)], (s*.12, -.38, .303), G, 14, (97.5, 0, 0))
    with at(0, 8.45, 3.05):
        ball(.26, m='gloss#5a7a90', s=(1, 1.1, 1), seg=24, rows=14)
        for s in sides():
            rod((s*.07, .2, .0), (s*.07, .85, -.02), .022, G)
    rod((0, -1.2, 3.7), (0, -1.15, 4.3), .025, 'paint'+c, .015)
    tube([(0, -1.15, 4.28), (0, 3.5, 4.75), (0, 7.75, 5.38)], .006, 'black', 4, 4)
    for s in sides():
        for i in range(3):
            with at(s*.22, -.9+i*1.0, 1.52):
                box(.03, .4, .14, (0, 0, .1), G, b=.004)
                lathe([(0, -.42), (.05, -.38), (.11, -.24), (.13, 0), (.12, .22), (.06, .42), (0, .44)], m='paint#4a5238', seg=20, rot=(-90, 0, 0), sm=1)
                torus(.123, .01, (0, -.17, 0), 'paint#e8c030', axis='y', seg=20, seg2=5)
                for a in (45, 135):
                    with at(0, .4, 0, (0, a, 0)):
                        box(.3, .16, .012, c=True, m='paint#4a5238', b=.002)
    with at(0, 7.0, .3):
        tyre(.26, .16, 'steel', 1, lugs=1, nuts=6)
        for e in sides():
            rod((e*.12, 0, 0), (e*.1, -.12, 1.1), .03, 'steel')
        rod((0, -.12, 1.1), (0, -.25, 2.55), .06, 'steel')


@asset('military', 'fighter-biplane-red', TK+' flight', 'aircraft ww1 aeroplane', after=lambda: grime('#4a3226', .5, .4, .25))
def _():
    r, w = 'cloth#b8302a', 'walnut'
    n = 28

    def sec(y, a, b, z, p):
        t = np.arange(n)*TAU/n
        x, q = np.cos(t), np.sin(t)
        return np.c_[np.sign(x)*np.abs(x)**p*a, np.full(n, y), z+np.sign(q)*np.abs(q)**p*b]
    # tapering fuselage: metal cowl panel in front, fabric over stringers behind
    loft([sec(*q) for q in ((-1.72, .43, .43, 1.5, 1), (-1.5, .43, .45, 1.5, .95), (-1.0, .42, .47, 1.5, .8), (-.7, .41, .47, 1.5, .72))], 'paint#b8302a', soft=60)
    loft([sec(*q) for q in ((-.7, .41, .47, 1.5, .72), (.2, .39, .45, 1.5, .66), (1.0, .33, .4, 1.52, .66), (2.2, .2, .3, 1.57, .7), (3.3, .08, .2, 1.62, .8), (3.7, .035, .13, 1.64, 1))], r, soft=60, sm=3)
    for s in sides():
        for z in (-.2, .0, .2):
            tube([(s*.402, -.6, 1.5+z), (s*.385, .2, 1.5+z), (s*.325, 1.0, 1.52+z*.85), (s*.197, 2.2, 1.57+z*.6), (s*.08, 3.3, 1.62+z*.4)], .009, r, 5, 4)
        rivets([(s*.415, -1.62+i*.12, 1.68) for i in range(8)], .009, (s, 0, 0), 'steel')
        louvres(.4, .2, 5, (s*.42, -1.1, 1.36), (0, 0, 90*s), 'paint#b8302a', depth=.02)
    # rotary engine in an open cowl
    lathe([(.36, .34), (.44, .4), (.47, .32), (.475, .12), (.45, .03), (.4, .0), (.34, .05), (.36, .3)][::-1], (0, -2.12, 1.5), 'steel', 44, (-90, 0, 0), sm=1)
    cyl(.35, .02, (0, -1.85, 1.5), 'black', axis='y', seg=30)
    with at(0, -2.03, 1.5):
        radial(.35)
    with node('propeller', 0, -2.24, 1.5):
        lathe([(0, 0), (.075, .01), (.09, .03), (.09, .1), (0, .1)], (0, -.06, 0), 'steel', 26, (-90, 0, 0))
        bolts([(.055*math.cos(a), -.052, .055*math.sin(a)) for a in np.arange(6)*TAU/6], .011, (0, -1, 0))
        for s in (0, 180):
            with at(rot=(0, s+25, 0)):
                def blade(u, v):
                    wd = .19*(.45+.55*math.sin(math.pi*min(1, u*.85+.12)))*(1 if u < .88 else max(.02, 1-((u-.88)/.12)**2)**.5)
                    t = math.radians(50-34*u)
                    q = (v-.5)*wd
                    return 1.18*u, -q*math.sin(t), q*math.cos(t)+.02*math.sin(u*math.pi)
                sheet(blade, 18, 6, 'walnut', .035, soft=60)
                sheet(lambda u, v: tuple(np.array(blade(.84+.158*u, v*.33+.02))*[1.004, 1, 1]+[0, .003, 0]), 4, 2, 'brass', .06, soft=60)
    # two wings with ribs under the fabric, scalloped trailing edge and black-and-white insignia
    for z, sp, ly, ch, dh in ((1.13, 3.5, -1.2, 1.25, .035), (2.6, 3.95, -1.5, 1.32, .02)):
        f = foil(9)
        k = 38
        X = np.linspace(-sp, sp, k+1)
        R = []
        for i, x in enumerate(X):
            e = min(1, (sp-abs(x))/.35)
            c = ch*(.55+.45*math.sqrt(max(0, 1-(1-e)**2)))
            rib = 1.06 if i % 2 == 0 else .97
            te = 1. if i % 2 == 0 else .985
            R.append([(x, ly+(ch-c)*.45+c*q[0]*te, z+abs(x)*dh+c*.105*rib*q[1]+.02) for q in f])
        loft([r_ for r_ in R[::-1]], r, soft=50)
        for s in sides():
            for i in range(1, k//2, 2):
                x = X[k//2]+s*i*2*sp/k
                if abs(x) < sp-.3:
                    P = [(x, ly+ch*q, z+abs(x)*dh+ch*.105*1.06*np.interp(q, f[len(f)//2:, 0][::-1], f[len(f)//2:, 1][::-1])+.021) for q in (.03, .12, .3, .55, .8, .97)]
                    tube(P, .008, r, 5, 0)
            if z > 2:
                x = s*2.95
                with at(x, ly+ch*.45, z+abs(x)*dh+ch*.105*.5+.0465, (0, -s*1.2-0, 0)):
                    sheet(lambda u, v: (.46*v*math.cos(u*TAU), .46*v*math.sin(u*TAU), .012-.05*max(0, (.46*v*math.sin(u*TAU)+.1))**1.0-.0*v), 30, 4, 'white', 0)
                    for a in (0, 90):
                        with at(0, 0, .006, (0, 0, a)):
                            sheet(lambda u, v: ((u-.5)*.74, (v-.5)*(.16+.12*abs(2*u-1)), .012-.05*max(0, (((v-.5)*(.16+.12*abs(2*u-1))) if a == 0 else (u-.5)*.74)+.1)), 10, 3, 'black', 0)
            # aileron hinge line
            tube([(s*(sp-1.4), ly+ch*.76, z+(sp-1.4)*dh+ch*.05), (s*(sp-.35), ly+ch*.76, z+(sp-.35)*dh+ch*.05)], .01, 'black', 5, 0)
    for s in sides():
        # streamlined struts with metal shoes, flying and landing wires
        for x in (2.45,):
            for y in (-.98, -.3):
                a, b = np.array([s*x, y, 1.13+x*.035+.08]), np.array([s*x, y-.28, 2.6+x*.02])
                tube([tuple(a), tuple(a*.7+b*.3), tuple(a*.3+b*.7), tuple(b)], [.024, .034, .034, .024], 'oak', 10, 2)
                for p, q in ((a, b), (b, a)):
                    d = (q-p)/np.linalg.norm(q-p)
                    rod(tuple(p-d*.03), tuple(p+d*.1), .034, 'steel', .03, 12)
        for y in (-.98, -.3):
            tube([(s*.36, y, 1.86), (s*.5, y-.28, 2.62)], .024, 'oak', 10, 0)
        for y in (-.98, -.32):
            rod((s*.45, y, 1.2), (s*2.45, y-.26, 2.62), .0055, 'steel', seg=5)
            rod((s*.52, y-.25, 2.58), (s*2.45, y+.02, 1.27), .0055, 'steel', seg=5)
        rod((s*2.45, -.98, 1.25), (s*2.45, -.58, 2.62), .005, 'steel', seg=5)
        rod((s*2.45, -.3, 1.25), (s*2.45, -1.26, 2.62), .005, 'steel', seg=5)
        # wheels: fabric discs, laced tyres; vee struts and bungee
        with node('wheel_l' if s > 0 else 'wheel_r', s*.78, -1.15, .34):
            with at(rot=(0, s*90, 0)):
                lathe([(.27, -.04), (.3, -.05), (.335, -.03), (.34, 0), (.335, .03), (.3, .05), (.27, .04)], m='rubber#4a4644', seg=44, soft=70)
                for e in sides():
                    lathe([(.275, e*.035), (.06, e*.075), (0, e*.078)] if e > 0 else [(0, -.078), (.06, -.075), (.275, -.035)], m='cloth#b8302a', seg=38)
                lathe([(.04, .07), (.04, .1), (0, .105)], m='steel', seg=16)
        for y in (-1.5, -.62):
            tube([(s*.66, -1.15, .36), (s*.33, y, 1.16)], .026, 'steel', 10, 0)
        for i in range(5):
            torus(.045, .011, (s*(.6+.02*i), -1.15, .345), 'rope#d8c8a0', axis='x', seg=16, seg2=6)
        # twin machine guns with ring sights
        with at(s*.13, -1.05, 1.99):
            rbox(.07, .46, .1, .012, (0, .12, -.02), G, k=2)
            lathe([(.034, 0), (.036, .01), (.036, .62), (.028, .64), (.014, .64), (.014, .5)], (0, -.1, .03), G, 18, (90, 0, 0))
            stamp(lambda: lathe([(.008, 0), (0, .0005)], m='black', seg=6), [((.0362*math.cos(a), -.18-.075*j, .03+.0362*math.sin(a)), (math.cos(a), 0, math.sin(a))) for j in range(7) for a in np.arange(7)*TAU/7+j*.4])
            box(.03, .04, .03, (0, .33, .08), G, b=.004)
            box(.02, .05, .16, (0, 0, -.17), G, b=.004)
        # tailplane
        wing_loft([(.03, 2.85, .95, 1.76, .06), (.6, 2.95, .85, 1.76, .055), (1.05, 3.15, .6, 1.76, .05), (1.22, 3.35, .28, 1.76, .04)], r, s)
        tube([(s*.05, 3.42, 1.785), (s*1.1, 3.45, 1.78)], .008, 'black', 5, 0)
        rod((s*.75, 3.2, 1.75), (s*.1, 3.25, 1.5), .014, 'steel')
        rod((s*.4, 3.2, 1.79), (s*.03, 3.45, 2.25), .004, 'steel', seg=5)
    cyl(.022, 1.62, (0, -1.15, .34), 'steel', axis='x', seg=14)
    for a in (55, -55):
        rod((-.62, -1.0, .42), (.62, -1.0, 1.05), .005, 'steel', seg=5) if a > 0 else rod((.62, -1.0, .42), (-.62, -1.0, 1.05), .005, 'steel', seg=5)
    # comma rudder with cross, cockpit coaming, instruments, seat, windscreen
    o = np.array(spline([(3.5, 1.72), (3.35, 2.1), (3.55, 2.42), (3.9, 2.42), (4.08, 2.1), (4.05, 1.72), (3.85, 1.48), (3.62, 1.52)], 5, True))
    loft([[(e*q, y, z) for y, z in inset(o, k)] for e, q, k in ((-1, .03, .05), (-1, .02, 0), (1, .02, 0), (1, .03, .05))], 'cloth#f4f0e4', soft=40)
    for s in sides():
        for a in (0, 90):
            with at(s*.032, 3.78, 1.96, (a, 0, 0)):
                extr([(-.045, -.05), (-.2, -.075), (-.2, .075), (-.045, .05), (.045, .05), (.2, .075), (.2, -.075), (.045, -.05)][::-1], .006, m='black', plane='yz', b=0)
    t = np.linspace(0, TAU, 36, endpoint=False)
    tube(np.c_[.265*np.cos(t), .12+.34*np.sin(t), 1.945+.012*np.cos(2*t)], .035, 'leather#6a3f22', 12, 0, True)
    extr(np.c_[.255*np.cos(t), .12+.33*np.sin(t)], .01, (0, 0, 1.92), 'black', 'xy', b=0)
    rbox(.36, .1, .4, .04, (0, .36, 1.78), 'leather#7a4a2a', (-12, 0, 0))
    sheet(lambda u, v: (.24*math.sin((u-.5)*2.2), -.2-.1*math.cos((u-.5)*2.2)+.08*v, 1.95+.24*v), 14, 3, 'glass', .008)
    tube([(.24*math.sin(a), -.12-.1*math.cos(a), 2.19) for a in np.linspace(-1.1, 1.1, 9)], .008, 'brass', 6, 0)
    for i, x in enumerate((-.11, 0, .11)):
        lathe([(.036, 0), (.036, .012), (.03, .016), (0, .013)], (x, -.17, 1.9), 'brass', 18, (-90, 0, 0))
    lathe([(.05, 0), (.05, .02), (.03, .035), (0, .04)], (0, -.55, 1.965), 'brass', 18)
    rod((0, 3.3, 1.48), (0, 3.62, 1.12), .022, 'oak')
    box(.05, .12, .014, (0, 3.64, 1.1), 'steel', (-20, 0, 0), b=.003)


@asset('military', 'missile-truck-heavy', TK, 'vehicle rocket artillery mobile', most=18500, after=lambda: grime('#7a6a4e', 1.7, add=3000))
def _():
    h, d = 'paint#55604a', 'paint#48523e'
    for i, y in enumerate((-2.9, -1.6, 1.4, 2.6)):
        for s in sides():
            with node(f"wheel_{'l' if s > 0 else 'r'}{i+1}", s*1.05, y, .56):
                tyre(.56, .4, d, s, lugs=26)
        cyl(.07, 1.8, (0, y, .56), G, axis='x', seg=16)
        ball(.2, (0, y, .56), G, s=(1, .9, 1), seg=20, rows=12)
        for s in sides():
            for j in range(3):
                tube([(s*.5, y-.5+j*.05, .78-.03*j), (s*.5, y, .64-.03*j), (s*.5, y+.5-j*.05, .78-.03*j)], .02, DK, 6, 4, flat=2)
    for s in sides():
        box(.12, 7.2, .28, (s*.42, 0, .82), G, b=.014)
    for y in np.linspace(-3.2, 3.3, 8):
        box(.74, .1, .2, (0, y, .86), G, b=.01)
    cyl(.05, 3.8, (0, .5, .72), DK, axis='y', seg=14)
    # forward cab: faceted armoured shell, split screens, doors, grille, steps
    hull([(x*a, y, z) for x in sides() for a, y, z in ((1.22, -3.85, 1.02), (1.22, -3.92, 1.45), (1.2, -3.86, 1.78), (1.02, -3.42, 2.5), (.98, -3.3, 2.58), (1.02, -1.98, 2.6), (1.22, -1.92, 1.75), (1.22, -1.92, 1.02))], h, .03)
    for s in sides():
        with at(s*.53, -3.645, 2.145, (-31.5, 0, 0)):
            extr(rrect(.92, .62, .05, 4), .03, m='rubber', b=.006)
            extr(rrect(.85, .55, .04, 4), .045, m='gloss#22303a', b=0)
            tube([(-.3*s, -.03, -.33), (-.22*s, -.045, -.1), (.05*s, -.045, .12)], .009, 'black', 6, 2)
        with at(s*1.215, -2.72, 1.1, (0, 0, 90*s)):
            extr(rrect(1.0, .78, .04, 4, 0, .4), .03, m=h, b=.006)
            with at(0, .0, .83, (-13.5, 0, 0)):
                extr([(-.42, 0), (.42, 0), (.42, .52), (-.2 if s > 0 else -.42, .52), (-.42, .2) if s > 0 else (-.42, .5)], .03, (0, -.012, .0), 'gloss#22303a', b=0)
                tube([(-.44, -.02, -.02), (.44, -.02, -.02), (.44, -.02, .55), (-.44, -.02, .55)], .016, 'rubber', 6, 0, True)
            box(.16, .03, .04, (-.32*s, -.025, .55), G, b=.008)
            for z in (.12, .68):
                cyl(.018, .1, (.5*s, -.018, z), G, seg=10)
        for i in range(2):
            box(.12, .5, .04, (s*1.2, -3.15 if i else -3.15, .55+.26*i), G, b=.008)
            for y in sides():
                rod((s*1.2, -3.15+y*.22, .55), (s*1.2, -3.15+y*.22, 1.05), .014, G, seg=6)
        tube([(s*1.18, -3.72, 1.85), (s*1.45, -3.82, 1.95), (s*1.45, -3.78, 2.4), (s*1.05, -3.42, 2.45)], .016, G, 8, 3)
        rbox(.05, .2, .4, .02, (s*1.45, -3.74, 1.98), 'black', (0, 0, s*12), k=2)
        # light clusters, tow hooks, fenders, tanks
        with at(s*.88, -3.95, 1.1):
            rbox(.46, .1, .26, .03, m=G, k=2)
            for e in sides():
                lamp_((e*.11, -.07, .13), .075, guard=False)
        torus(.09, .024, (s*.62, -4.12, .78), DK, rot=(90, 0, 0), seg=22, seg2=7)
        for y0 in (-2.25, 2.0):
            q = [(y0-1.28, .92), (y0-1.2, 1.12), (y0-1.0, 1.2), (y0+1.0, 1.2), (y0+1.2, 1.12), (y0+1.28, .92)]
            if y0 > 0:
                sheet(lambda u, v: (s*(.82+.45*(v if s > 0 else 1-v)), np.interp(u*5, range(6), [p[0] for p in q]), np.interp(u*5, range(6), [p[1] for p in q])), 10, 1, d, .02, soft=30)
        with at(s*1.0, -.1, .92):
            if s > 0:
                cyl(.3, 1.3, m=d, axis='y', seg=34, b=.05)
                for y in (-.42, .42):
                    torus(.305, .018, (0, y, 0), G, axis='y', seg=34, seg2=6)
                lathe([(.06, 0), (.06, .04), (0, .05)], (0, .15, .3), G, 18)
            else:
                rbox(.5, 1.3, .52, .03, (0, 0, -.27), d)
                for i in (-1, 0, 1):
                    extr(rrect(.38, .42, .02, 2), .02, (-.252, i*.42, -.01), h, 'yz', b=.004)
                    box(.03, .1, .03, (-.268, i*.42, .1), G, b=.006)
        # stabiliser legs
        with at(s*1.08, 3.3, .3):
            box(.2, .2, .8, (0, 0, .25), h, b=.015)
            cyl(.06, .4, (0, 0, -.08), 'chrome', seg=18)
            lathe([(.24, 0), (.24, .03), (.09, .08), (.07, .13)], (0, 0, -.2), G, 26)
    louvres(1.05, .48, 8, (0, -3.93, 1.05), (0, 0, 0), G, depth=.06)
    box(2.46, .2, .26, (0, -4.02, .72), G, b=.02)
    text('307', .15, (0, -4.125, .79), 'white', t=.02)
    # roof: hatch, beacons, air horns, antenna; exhaust stack and spare wheel behind the cab
    lathe([(.3, 0), (.3, .05), (.25, .08), (0, .09)], (.45, -2.6, 2.59), h, 32)
    for s in sides():
        lathe([(.06, 0), (.06, .02), (.05, .02), (.045, .1), (0, .12)], (s*.85, -3.1, 2.58), 'glow#ff9a20*.9', 18)
        lathe([(.012, 0), (.014, .2), (.04, .32), (.036, .32), (.01, .2)], (-.4+s*.06, -2.9, 2.64), 'chrome', 16, (90, 0, 0))
        box(.03, .04, .06, (-.4+s*.06, -3.0, 2.585), G, b=.004)
    rod((-.8, -2.1, 2.6), (-.82, -1.95, 4.0), .012, 'black', .004, 6)
    lathe([(.09, 0), (.1, .03), (.1, .9), (.06, .95), (.055, 1.3), (.045, 1.3), (.045, .9)], (.85, -1.7, 1.35), 'rust#6a5a50', 22)
    lathe([(.108, .1), (.115, .12), (.115, .82), (.108, .84)], (.85, -1.7, 1.35), G, 24)
    with at(-.55, -1.62, 1.85, (0, 0, 90)):
        tyre(.5, .34, d, 1, lugs=24)
    # flat deck with treadplate
    box(2.5, 4.5, .1, (0, 1.25, 1.21), d, b=.012)
    stamp(lambda: box(.055, .013, .006, m=G, b=0), [((-1.1+i*.2, -.8+j*.21, 1.31), (0, 0, 1)) for i in range(12) for j in range(20) if abs(-1.1+i*.2) > .82], spin=[45 if (i % 2) else -45 for i in range(240)])
    # elevated launcher: frame, four ribbed canisters with frangible lids, one missile showing
    with node('launcher', 0, 2.75, 1.45, (-28, 0, 0)):
        for s in sides():
            beam((s*.62, .15, 0), (s*.62, -3.85, 0), .12, .16, G)
        for y in np.linspace(-3.6, 0, 6):
            box(1.36, .09, .1, (0, y, -.05), G, b=.01)
        cyl(.09, 1.9, m=G, axis='x', seg=24)
        for i in range(2):
            for j in range(2):
                with at((i-.5)*.98, -1.75, .56+j*.94):
                    R = .43
                    o = rrect(2*R, 2*R, .09, 4)
                    extr(o, 4.3, m=h, b=.012)
                    for k, y in enumerate(np.linspace(-1.95, 1.95, 7)):
                        extr(rrect(2*R+.045, 2*R+.045, .1, 4), .07, (0, y, 0), h, b=.01)
                    for q in sides():
                        for z in (-.2, .2):
                            box(.02, 3.8, .05, (q*(R+.006), 0, z-.025), d, b=.004) if (i*2-1) == q else None
                    if j == 1 and i == 0:
                        # lid swung open with the warhead inside
                        extr(rrect(2*R-.1, 2*R-.1, .06, 4), .03, (0, -2.145, 0), 'black', b=0)
                        lathe([(0, 0), (.05, .06), (.14, .34), (.21, .72), (.22, .8)], (0, -2.78, 0), 'white', 30, (-90, 0, 0), sm=2)
                        lathe([(.2215, .74), (.2225, .8)], (0, -2.78, 0), 'paint#c8302a', 30, (-90, 0, 0))
                        with at(0, -2.16, R+.03, (62, 0, 0)):
                            extr(rrect(2*R, 2*R, .09, 4, 0, R), .05, m=d, b=.01)
                            extr(rrect(2*R-.16, 2*R-.16, .06, 4, 0, R), .07, m=G, b=.01)
                    else:
                        extr(rrect(2*R-.04, 2*R-.04, .08, 4), .06, (0, -2.165, 0), 'paint#c8a030', b=.012)
                        for a in (45, 135):
                            with at(0, -2.198, 0, (0, a, 0)):
                                box(1.0, .012, .035, c=True, m=d, b=.002)
                        bolts([(x*.34, -2.195, z) for x in (-1, 0, 1) for z in (-.34, .34)]+[(x*.34, -2.195, 0) for x in sides()], .02, (0, -1, 0))
                    extr(rrect(2*R-.1, 2*R-.1, .06, 4), .05, (0, 2.165, 0), G, b=.01)
                    tube([(0, 2.18, 0), (0, 2.3, -.05), (0, 2.3, -.3), (0, 2.18, -.44)], .03, 'rubber', 8, 4)
                    if i*2-1 > 0:
                        text('M'+'12'[j], .26, (R+.03, -.3, -.12), 'white', (0, 0, 90), t=.02)
                    else:
                        text('M'+'34'[j], .26, (-R-.03, -.3, -.12), 'white', (0, 0, -90), t=.02)
    for s in sides():
        rod((s*.5, .55, 1.3), (s*.5, .12, 2.05), .1, h, .1, 24)
        rod((s*.5, .2, 1.95), (s*.5, -.05, 2.42), .06, 'chrome', seg=20)
        cyl(.05, .22, (s*.5, .55, 1.33), G, axis='x', seg=16)
        extr([(-.3, 0), (.3, 0), (.13, .36), (-.13, .36)], .08, (s*.8, 2.75, 1.3), G, 'yz', b=.012)
        with at(s*1.1, 3.62, 1.0):
            box(.24, .05, .12, m=G, b=.01)
            box(.1, .02, .07, (-s*.05, .03, .025), 'glow#ff4030*.7', b=.004)
            box(.08, .02, .07, (s*.055, .03, .025), 'glow#ffa030*.6', b=.004)
            box(.34, .02, .4, (0, -.05, -.45), 'rubber', b=.004)
    box(2.4, .12, .14, (0, 3.6, .86), G, b=.012)
