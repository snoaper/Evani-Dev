"""Batch 2: spacecraft."""
from batch_02_kit import *  # noqa: F401,F403

HULL, DARK, MID = 'hull#d5d9dd', 'silver#4a4e54', 'hull#7d848c'


def greeble(x0, x1, y0, y1, z, n, m=MID, h=.12, s=.3, up=1):
    """Small plant boxes, pipes and hatches scattered over a flat deck."""
    for i in range(n):
        w, d, k = s*rand(.35, 1.1), s*rand(.35, 1.3), h*rand(.35, 1)
        x, y = rand(x0+w/2, x1-w/2), rand(y0+d/2, y1-d/2)
        t = pick(0, 0, 0, 1, 2)
        if t == 0:
            rbox(w, d, k, (x, y, z if up > 0 else z-k), m, r=min(w, d, k)*.16, seg=1)
        elif t == 1:
            cyl(min(w, d)*.4, k, (x, y, z if up > 0 else z-k), DARK, seg=14)
        else:
            tube([(x-w/2, y, z), (x-w/2, y, z+up*k*.7), (x+w/2, y, z+up*k*.7), (x+w/2, y, z)], k*.16, DARK, 7, 3)


def thruster(r, L, at_=(0, 0, 0), glow='glow#6fd0ff', m=MID, petals=14, body=True):
    """Engine pointing back along +Y: cowl with bands, petalled nozzle, glowing core with vanes."""
    x, y, z = at_
    with at(x, y, z, (-90, 0, 0)):
        if body:
            lathe([(0, -L*.62), (r*.55, -L*.62), (r*.86, -L*.5), (r, -L*.32), (r, L*.02), (r*.93, L*.07), (0, L*.07)], m=m, seg=26, sm=0)
            for q in (-.3, -.12, .0):
                lathe([(r*.99, q*L-.02*r), (r*1.05, q*L), (r*1.05, q*L+.09*r), (r*.99, q*L+.11*r)], m=DARK, seg=26, sm=1)
        for i in ring(petals):
            q = 180/petals*.93
            loft([[(k*math.cos(math.radians(a)), k*math.sin(math.radians(a)), h) for k, a in ((k0, -q), (k0, q), (k0-.045*r, q), (k0-.045*r, -q))]
                  for k0, h in ((r*.93, L*.05), (r*.96, L*.16), (r*.8, L*.36))], DARK, soft=30)
        lathe([(r*.86, L*.05), (r*.74, L*.33), (r*.70, L*.32), (r*.62, L*.1), (0, L*.1)][::-1], m='silver#2a2c30', seg=24, sm=1)
        lathe([(0, L*.14), (r*.6, L*.11), (r*.62, L*.105)][::-1], m=glow, seg=24, sm=1)
        lathe([(0, L*.24), (r*.12, L*.19), (r*.2, L*.1)][::-1], m=DARK, seg=16, sm=1)
        for i in ring(6, r*.38):
            box(r*.44, r*.035, L*.05, (0, 0, L*.12), DARK, b=0)


def panels(P, m, w=.02):
    """Recessed-looking joint lines laid along paths."""
    for q in P:
        tube(q, w, m, 5, 0, flat=.6)


def hoops(R, stations, m=DARK, w=.03, n=30, sq=1., arc_=None):
    """Bands that follow a hull given as (half width, half height, y, z) stations."""
    Y = [s[2] for s in R]
    a = np.arange(n)*TAU/n if arc_ is None else np.radians(np.linspace(*arc_, n))
    e = 2/(1+sq)
    for y in stations:
        W_, H_, Z = (np.interp(y, Y, [s[i] for s in R]) for i in (0, 1, 3))
        tube(np.c_[(W_+w*.15)*np.sign(np.cos(a))*abs(np.cos(a))**e, np.full(n, y), Z+(H_+w*.15)*np.sign(np.sin(a))*abs(np.sin(a))**e], w, m, 6, 0, arc_ is None)


def armour(q, m, t=.035, gap=.03):
    """Raised armour plate with chamfered edges on four corner points, counter-clockwise seen from outside."""
    q = np.array(q, float)
    c = q.mean(0)
    n = np.cross(q[1]-q[0], q[3]-q[0])
    n /= np.linalg.norm(n)
    d = q-c
    d = d*(1-gap/np.maximum(np.linalg.norm(d, axis=1), .05))[:, None]
    e = d*(1-t*.8/np.maximum(np.linalg.norm(d, axis=1), .05))[:, None]
    loft([c+d-n*.02, c+d+n*t*.4, c+e+n*t], m, soft=20)


def smooth(R, n=5):
    """Splined ship stations, so bands and windows can sit on the same skin."""
    return [tuple(q) for q in spline(R, n)]


def solarwing(x0, x1, w, z, cols, rows, frame='silver#b9bdc2', cell='carpaint#14275a', y=0):
    """Framed panel of solar cells with bright bus lines, seen from both sides."""
    cx, W = (x0+x1)/2, abs(x1-x0)
    box(W-.02, w-.02, .018, (cx, y, z-.009), 'black', b=0)
    cw, ch = (W-.08)/cols, (w-.08)/rows
    for i in range(cols):
        for j in range(rows):
            for s in sides():
                box(cw*.93, ch*.93, .006, (cx-W/2+.04+cw*(i+.5), y-w/2+.04+ch*(j+.5), z+s*.011), cell if (i*3+j) % 7 else 'carpaint#1b3270', c=True, b=0)
    for s in sides():
        rbox(W, .045, .05, (cx, y+s*w/2, z), frame, r=.012, c=True)
        rbox(.045, w, .05, (cx+s*W/2, y, z), frame, r=.012, c=True)


def dish(r, at_=(0, 0, 0), rot=(0, 0, 0), m='paint#e4e6e8'):
    with at(*at_, rot=rot):
        q = [(0, 0), (r*.35, r*.035), (r*.7, r*.17), (r, r*.36)]
        lathe(q+[(r*1.0, r*.39), (r*.98, r*.39), (r*.68, r*.2), (r*.33, r*.07), (0, r*.035)], m=m, seg=36, sm=1)
        torus(r, r*.016, (0, 0, r*.375), DARK, seg=36, seg2=6)
        for i in ring(8):  # back ribs
            tube([(r*.1, 0, -r*.03), (r*.5, 0, r*.06), (r*.95, 0, r*.32)], r*.018, DARK, 5, 2)
        for i in ring(3, 0, 30):
            rod((r*.85, 0, r*.3), (r*.04, 0, r*.8), r*.014, 'silver#b9bdc2')
        lathe([(0, 0), (r*.07, 0), (r*.1, r*.12), (r*.05, r*.18), (0, r*.18)], (0, 0, r*.72), DARK, 16)
        lathe([(0, -r*.12), (r*.1, -r*.12), (r*.12, 0), (0, 0)], m=DARK, seg=16)


@asset('scifi', 'cargo-freighter', 'space-trading-sim space-exploration 4x-strategy', 'spaceship transport hauler')
def _():
    y = 'hull#c49a3e'
    R = smooth([(.95, .62, -9.6, .12), (1.45, 1.02, -9.15, .22), (1.7, 1.25, -7.8, .3), (1.75, 1.3, -6.4, .3), (1.35, 1.0, -5.7, .1)])
    ship(R, y, 36, 1, sq=3.4)
    hoops(R, (-8.9, -7.4, -6.3), DARK, .045, sq=3.4)
    # bridge: a glazed cab set on the bow
    rbox(2.5, 1.7, .95, (0, -7.55, 1.32), y, r=.16, seg=3, taper=(.86, .8))
    for i in range(5):
        with at((i-2)*.42, -8.33+.0*i, 1.68, (-11, 0, 0)):
            rbox(.40, .1, .46, m=DARK, r=.03)
            rbox(.33, .05, .37, (0, -.045, .045), 'gloss#1b3a52', r=.03)
    for s in sides():
        for i in range(3):
            with at(s*1.17, -8.0+i*.44, 1.68, (0, -s*11, s*90)):
                rbox(.40, .1, .46, m=DARK, r=.03)
                rbox(.33, .05, .37, (0, -.045, .045), 'gloss#1b3a52', r=.03)
    rbox(2.3, 1.5, .12, (0, -7.5, 2.24), DARK, r=.04)
    greeble(-.9, .9, -8.0, -7.0, 2.36, 7, y, .2, .4)
    greeble(-1, 1, -6.7, -5.9, 1.45, 7, y, .3, .5)
    for s in sides():
        rbox(.16, .9, .5, (s*1.72, -7.0, .1), DARK, r=.05)
        for k in range(3):
            cyl(.07, .06, (s*1.8, -7.3+k*.3, .34), 'glow#ffe2a0', axis='x', seg=12)
        lathe([(0, 0), (.1, .02), (.16, .2), (.13, .2), (0, .1)], (s*.8, -9.4, -.35), DARK, 16, rot=(90, 0, 0))
        with at(s*1.665, -8.2, -.1, (0, 0, s*82)):
            text('HX-07', .30, (0, 0, 0), 'black', t=.03, w=.045)
        ball(.09, (s*.8, -9.55, -.35), 'glow#f4f8ff', seg=12, rows=6)
    with at(0, -9.62, .12):  # bow docking collar
        lathe([(.36, -.1), (.46, -.1), (.46, .06), (.40, .1), (.36, .1), (.34, .0), (0, .0)], m=DARK, seg=28, rot=(90, 0, 0), sm=1)
        for k in range(8):
            a = k*math.pi/4
            cyl(.03, .03, (.42*math.cos(a), -.1, .42*math.sin(a)), 'silver#b9bdc2', axis='y', seg=8)
    # open truss spine
    for x in sides():
        for z in (-.62, .5):
            rod((x*.34, -5.8, z), (x*.34, 6, z), .085, DARK, seg=10)
    for i in range(20):
        q = -5.6+i*.6
        for x in sides():
            rod((x*.34, q, -.62 if i % 2 else .5), (x*.34, q+.6, .5 if i % 2 else -.62), .045, 'silver#8f949a', seg=8)
        for z in (-.62, .5):
            rod((-.34, q, z), (.34, q, z), .045, DARK, seg=8)
    for x, z in ((0, -.05), (.12, .2), (-.12, .2)):
        rod((x, -5.8, z), (x, 6, z), .07, ('copper', 'hull#a8452f', 'silver#b9bdc2')[int((x > 0)-(x < 0))], seg=10)
    cols = ('hull#3a6480', 'hull#9c4030', 'hull#66744a', 'hull#b9b3a4')
    for i in range(4):
        for s in sides():
            for k in range(2):
                c, cy, cz = cols[(i*3+k+(s > 0)*2) % 4], -4.25+i*2.72, -1.6+k*1.72
                with at(s*1.32, cy, cz):
                    box(1.5, 2.46, 1.48, (0, 0, .02), c, b=.02)
                    for a in sides():  # frame posts and corner castings
                        for b in sides():
                            rbox(.12, .12, 1.58, (a*.72, b*1.2, -.03), c, r=.02, seg=1)
                            for q in (-.05, 1.44):
                                box(.17, .17, .13, (a*.72, b*1.2, q), DARK, b=0)
                        for q in (-.02, 1.45):
                            rbox(.1, 2.3, .1, (a*.73, 0, q), c, r=.02, seg=1)
                    for j in range(9):  # corrugation on the outer side
                        box(.05, .13, 1.32, (s*.765, -1.0+j*.25, .1), c, b=.02)
                    for b in (-.28, .28):
                        rod((b*1.0, -1.27, .06), (b, -1.27, 1.45), .022, 'silver#b9bdc2', seg=6)
                rbox(.5, .3, .14, (s*.5, cy, cz-.1), DARK, r=.03, seg=1)
    # engine block
    rbox(4.3, 2.5, 2.5, (0, 6.9, -1.25), y, r=.3, seg=4)
    rbox(3.2, 1.6, .5, (0, 6.8, 1.15), y, r=.14)
    greeble(-1.4, 1.4, 6.1, 7.6, 1.62, 14, MID, .35, .6)
    for s in sides():
        for k in range(5):
            box(.1, 1.6, .16, (s*2.14, 6.9, -.75+k*.34), DARK, (0, s*25, 0), b=.02)
        rbox(.5, 1.5, .7, (s*2.2, 6.9, -1.3), DARK, r=.1)
    box(4.36, .3, .4, (0, 5.85, .3), DARK, b=.03)
    for x in (-1.4, 0, 1.4):
        thruster(.62, 2.2, (x, 8.35, -.05), 'glow#ffb35a')
    tube([(0, 6.7, 1.6), (0, 6.75, 2.5)], [.12, .07], DARK, 10, 0)
    dish(.62, (0, 6.75, 2.55), (40, 0, 0))
    for x, h in ((-1.1, 1.6), (1.0, 1.1)):
        rod((x, 7.2, 1.6), (x, 7.2, 1.6+h), .03, 'silver#b9bdc2', r2=.012)
        ball(.06, (x, 7.2, 1.62+h), 'glow#ff4030', seg=10, rows=6)


@asset('scifi', 'orbital-shuttle', 'space-exploration flight colony-sim', 'spaceship spaceplane')
def _():
    w, k = 'paint#e6e5e0', 'ceramic#26282b'
    R = smooth([(.03, .03, -6.35, -.42), (.42, .36, -6.0, -.36), (.8, .68, -5.3, -.22), (1.08, .98, -4.3, -.06), (1.2, 1.15, -3.2, 0), (1.2, 1.17, 0, 0), (1.2, 1.17, 4.2, 0), (1.12, 1.08, 5.0, 0)], 5)
    Y = [q[2] for q in R]
    n = 36
    a = np.arange(n)*TAU/n
    def sec(y, o=0.):
        W_, H_, Z = (np.interp(y, Y, [q[i] for q in R]) for i in (0, 1, 3))
        c, s_ = np.cos(a), np.sin(a)
        flat = np.where(s_ < 0, .86, 1.)
        e = np.where(s_ < 0, .62, 1.)
        return np.c_[(W_+o)*np.sign(c)*abs(c)**e, np.full(n, y), Z+(H_+o)*flat*np.sign(s_)*abs(s_)**e]
    loft([sec(y) for y in Y], w)
    # tile belly and nose cap a little proud of the white blanket
    bl = np.r_[n//2:n, 0]
    ys = [q for q in Y if q > -5.95]
    loft(np.array([sec(y, .018)[np.r_[n//2, n//2+1:n, 0]] for y in ys]), k, closed=False, caps=False, soft=60)
    loft([sec(y, .02) for y in Y if y < -5.6], 'ceramic#4a4744')
    for y in np.arange(-5, 5, .62):  # tile courses
        q = sec(y, .021)[bl]
        tube(q, .007, 'black', 4, 0)
    # cargo bay doors with hinges, seam and radiators
    for s in sides():
        th = np.radians(np.linspace(88, 22, 12))
        loft([[(s*1.216*math.cos(t), y, 1.186*math.sin(t)) for t in th][::1 if s < 0 else -1] for y in (-2.5, -.95, .6, 2.15, 3.7)], w, closed=False, caps=False, soft=60)
        for y in np.linspace(-2.5, 3.7, 5):
            tube([(s*1.225*math.cos(t), y, 1.195*math.sin(t)) for t in th], .014, 'silver#8f949a', 5, 0)
        tube([(s*1.225*math.cos(th[-1]), y, 1.195*math.sin(th[-1])) for y in (-2.5, 3.7)], .02, 'silver#8f949a', 6, 0)
        for y in np.linspace(-2.2, 3.4, 9):
            rbox(.05, .16, .07, (s*1.14, y, .43), DARK, r=.015, c=True)
    rod((0, -2.5, 1.2), (0, 3.7, 1.2), .016, 'silver#5a5e64')
    # cockpit windows laid on the skin: six forward, two overhead
    def pt(t, y, o):
        W_, H_, Z = (np.interp(y, Y, [q[i] for q in R]) for i in (0, 1, 3))
        return (W_+o)*math.sin(math.radians(t)), y-o*.8, Z+(H_+o)*math.cos(math.radians(t))
    for t, dt, ya, yb in [*[((i-2.5)*25, 11, -4.98, -4.52) for i in range(6)], (-15, 11, -4.05, -3.7), (15, 11, -4.05, -3.7)]:
        for e, o, m in ((1., .02, k), (.74, .032, 'gloss#101c26')):
            ym, h = (ya+yb)/2, (yb-ya)/2*e
            loft([[pt(t+dt*e*q, ym+h*v, o) for q in np.linspace(-1, 1, 6)] for v in (1, .5, 0, -.5, -1)], m, closed=False, caps=False, soft=60)
    with at(-1.2, -3.0, .12, (0, 0, -90)):  # crew hatch
        torus(.34, .022, m='silver#8f949a', axis='y', seg=28, seg2=6)
        cyl(.33, .04, m=w, axis='y', seg=28)
        cyl(.09, .07, m='gloss#101c26', axis='y', seg=16)
    # double-delta wing with elevons, black leading edge
    foil = lambda y0, y1, t: [(y0, 0), (y0+.05*(y1-y0), t*.3), (y0+(y1-y0)*.22, t*.5), (y0+(y1-y0)*.5, t*.46), (y1, .02), (y1, -.02), (y0+(y1-y0)*.4, -t*.2), (y0+.05*(y1-y0), -t*.18)]
    st = [(.95, -3.1, 4.55, .42), (1.5, -.9, 4.6, .34), (1.95, .55, 4.62, .28), (2.9, 1.9, 4.66, .2), (3.75, 2.95, 4.7, .13), (3.82, 3.2, 4.68, .05)]
    for s in sides():
        loft([[(s*x, y, z-.82) for y, z in foil(a0, b0, t)] for x, a0, b0, t in st], w, soft=35)
        loft([[(s*(x-.02 if x < 1 or x > 3.8 else x), y+.005, z-.837) for y, z in np.array(foil(a0, b0, t))[[4, 5, 6, 7, 0]]] for x, a0, b0, t in st][:: 1], k, closed=True, soft=35)
        tube([(s*x, a0-.0, -.815) for x, a0, _, t in st], [.07, .06, .045, .03], 'ceramic#5a5652', 8, 0)
        for x0, x1 in ((1.35, 2.35), (2.42, 3.6)):  # elevons
            rbox(x1-x0, .62, .085, (s*(x0+x1)/2, 4.88, -.81), w, r=.03, c=True, rot=(-5, 0, 0))
        for i in range(4):
            rod((s*(1.4+i*.6), 1.2+i*.6, -.62+.0*i), (s*(1.4+i*.6), 4.5, -.76), .008, 'silver#8f949a', seg=5)
        # manoeuvring pods
        P = smooth([(.05, .05, 2.3, 0), (.3, .3, 2.9, 0), (.46, .44, 3.7, 0), (.48, .46, 5.0, 0), (.4, .38, 5.35, 0)], 4)
        with at(s*.86, 0, .84):
            ship(P, w, 24, 1)
            hoops(P, (3.2, 4.4), 'silver#8f949a', .012)
            lathe([(.1, 0), (.17, .16), (.28, .5), (.26, .5), (.13, .14), (0, .1)][::1], (0, 5.3, 0), DARK, 22, rot=(-90, 0, 0))
            for q in range(3):
                cyl(.05, .05, (s*.44, 4.5+q*.17, .1), 'black', axis='x', seg=12)
    # fin with split rudder
    st = [(0, 2.5, 5.0, .3), (.35, 2.95, 5.05, .27), (2.4, 4.75, 5.95, .14), (2.5, 5.0, 5.95, .05)]
    loft([[(x*1.0, y, 1.0+h) for y, x in foil(a0, b0-.42, t)] for h, a0, b0, t in st], w, soft=35)
    loft([[(-t*.22, b0-.40, 1.0+h), (t*.22, b0-.40, 1.0+h), (t*.1, b0+.08, 1.0+h), (-t*.1, b0+.08, 1.0+h)] for h, a0, b0, t in st[:3]], w, soft=20)
    tube([(0, a0-.01, 1.0+h) for h, a0, _, _ in st], .035, 'ceramic#5a5652', 8, 0)
    # main engines with coolant-tube bells
    for x, z in ((0, .52), (-.52, -.3), (.52, -.3)):
        with at(x, 4.95, z, (-90+(-4 if z > 0 else 5), 0, 0)):
            ball(.34, (0, 0, .05), 'ceramic#4a4744', seg=20)
            q = [(.13, .2), (.2, .36), (.33, .7), (.43, 1.15)]
            lathe(spline(q, 4).tolist()+spline([(.415, 1.15), (.31, .7), (.18, .36), (0, .3)], 3).tolist(), m=DARK, seg=28, sm=1)
            for h in np.linspace(.4, 1.13, 8):
                torus(float(np.interp(h, [.2, .36, .7, 1.15], [.13, .2, .33, .43]))+.004, .012, (0, 0, h), 'silver#8f949a', seg=28, seg2=5)
    rbox(1.7, .75, .1, (0, 5.3, -.98), k, r=.03, c=True)
    for s in sides():
        with at(s*1.215, .5, .18, (0, 0, s*90)):
            text('AURORA', .3, m='gloss#1b2a44', t=.02, w=.045)


@asset('scifi', 'flying-saucer', 'classic-arcade-shooter shoot-em-up 3d-platformer', 'ufo alien spaceship')
def _():
    s0, s1 = 'shine#aab4ba', 'silver#6d747a'
    prof = spline([(1.0, .0), (1.35, .03), (1.6, .14), (2.6, .4), (3.35, .62)], 4).tolist()
    top = spline([(3.36, .9), (2.6, 1.14), (1.95, 1.34), (1.62, 1.5)], 4).tolist()
    lathe([(0, .02)]+prof+[(3.52, .7), (3.56, .76), (3.52, .82)]+top+[(1.5, 1.54), (0, 1.54)], m=s0, seg=56, sm=1, soft=35)
    for r, z in ((3.05, .985), (2.35, 1.215), (2.05, .27)):
        torus(r, .022, (0, 0, z), s1, seg=56, seg2=6)
    for i in ring(24):  # plate joints and rivets, above and below
        tube([(1.68, 0, 1.475), (2.35, 0, 1.222), (3.1, 0, .975), (3.42, 0, .86)], .011, s1, 5, 2)
        tube([(1.62, 0, .14), (2.6, 0, .392), (3.42, 0, .63)], .011, s1, 5, 1)
        with at(rot=(0, 0, 7.5)):
            if i % 2:  # lamp in a bezel
                with at(2.7, 0, 1.1, (0, 19, 0)):
                    lathe([(0, -.02), (.17, -.02), (.18, .03), (.145, .05), (.13, .03), (0, .03)], m=s1, seg=22, sm=1)
                    ball(.125, (0, 0, .025), ('glow#ff5a4a', 'glow#ffd84a', 'glow#4affd0')[(i//2) % 3], s=(1, 1, .55), seg=18, rows=8, lo=0)
            else:  # vent grille
                with at(2.7, 0, 1.105, (0, 19, 0)):
                    rbox(.42, .3, .04, m=s1, r=.015, c=True)
                    for k in range(5):
                        box(.36, .022, .03, (0, -.1+k*.05, .025), 'black', (30, 0, 0), c=True, b=0)
        for r, z in ((3.24, .935), (1.8, 1.44)):
            ball(.022, (r, 0, z), s1, seg=6, rows=4)
    for i in ring(20):
        with at(3.53, 0, .76):
            rbox(.09, .34, .07, m='glow#8affd8' if i % 2 else s1, r=.02, c=True)
    # dome with frame, cockpit and pilot
    torus(1.5, .07, (0, 0, 1.55), s1, seg=48, seg2=10)
    ball(1.46, (0, 0, 1.54), 'glass#9affc8', s=(1, 1, .86), lo=0, seg=36, rows=18)
    for i in ring(4, 0, 45):
        tube([(1.47*math.cos(t), 0, 1.54+1.265*math.sin(t)) for t in np.radians(np.linspace(0, 90, 12))], .028, s1, 7, 0)
    lathe([(0, 0), (1.2, 0), (1.25, .04), (1.0, .07), (0, .08)], (0, 0, 1.53), s1, 40)
    with at(0, .1, 1.6):
        rbox(.7, .6, .18, (0, .1, .1), 'leather#4a2f5a', r=.08, seg=3)
        rbox(.72, .16, .85, (0, .42, .2), 'leather#4a2f5a', r=.07, rot=(-10, 0, 0), seg=3)
        sk = '#86c46e'
        V = sdf([((0, .15, .3), (0, .12, .62), .14, .1, '#4d5a78'), ((0, .1, .6), (0, .08, .8), .045, .045, sk), ((0, .02, 1.02), None, (.23, .23, .2), 0, sk), ((0, -.06, .88), None, (.13, .13, .13), 0, sk),
                 *[((s*.14, .12, .58), (s*.3, -.04, .4), .045, .035, '#4d5a78') for s in sides()], *[((s*.3, -.04, .4), (s*.2, -.34, .42), .032, .026, sk) for s in sides()],
                 *[((s*.08, .1, .3), (s*.12, -.24, .28), .08, .05, '#4d5a78') for s in sides()]], .035, 56, 'skin')
        for s in sides():
            ball(.085, (s*.105, front(V, s*.105, .99)+.045, .985), 'gloss#0c0d12', s=(.8, .6, 1.25), rot=(0, s*24, 0), seg=18, rows=12)
            tube([(s*.08, .02, 1.2), (s*.12, 0, 1.33), (s*.17, -.02, 1.4)], [.012, .008], 'skin'+sk, 7)
            ball(.026, (s*.175, -.02, 1.41), 'glow#ffe06a', seg=10, rows=6)
        rbox(1.0, .3, .36, (0, -.55, 0), s1, r=.08, seg=3, rot=(18, 0, 0))
        for i in range(9):
            cyl(.03, .03, (-.36+i*.09, -.5, .37-.03*(i % 2)), ('glow#ff5a4a', 'glow#6affb0', 'glow#ffd84a')[i % 3], seg=10)
        rod((.12, -.36, .3), (.12, -.4, .48), .014, s1)
        ball(.03, (.12, -.4, .49), 'gloss#c01818', seg=10, rows=6)
    # underside: drive ring, emitter and legs
    torus(1.32, .1, (0, 0, .06), 'glow#6affb0', seg=48, seg2=10)
    lathe([(0, -.2), (.3, -.18), (.55, -.08), (.62, .04), (0, .04)], m=s1, seg=32)
    ball(.22, (0, 0, -.19), 'glow#c8ffe8', s=(1, 1, .4), seg=18, rows=8)
    for i in ring(3, 1.95, 30):
        lathe([(.0, 0), (.24, 0), (.2, -.14), (0, -.14)][::-1], (0, 0, .26), s1, 20)
        tube([(0, 0, .2), (.28, 0, -.3), (.5, 0, -.72)], [.09, .07, .055], 'silver#9aa0a5', 12, 0)
        rod((.02, 0, .1), (.34, 0, -.58), .035, 'silver#d0d4d8')
        lathe([(0, 0), (.3, 0), (.32, .03), (.24, .08), (.08, .12), (0, .14)], (.5, 0, -.84), s1, 24)


@asset('scifi', 'interceptor-twin-boom', 'space-dogfighting rail-shooter arena-fps', 'spaceship fighter')
def _():
    d, g = 'hull#4a5665', 'hull#d09a2a'
    R = smooth([(.03, .03, -3.1, -.04), (.14, .11, -2.7, -.03), (.34, .27, -1.8, 0), (.47, .4, -.7, .04), (.5, .42, .3, .05), (.42, .34, 1.2, .02), (.3, .28, 1.65, 0)])
    ship(R, d, 28, 1, sq=1.35)
    hoops(R, (-2.35, -1.5, .75), DARK, .012, sq=1.35)
    ship(smooth([(.034, .034, -3.13, -.04), (.147, .117, -2.7, -.03), (.215, .172, -2.42, -.02)]), g, 28, 1, sq=1.35)
    for a in (0, 35, 145, 180, -40, -140):  # panel joints along the hull
        t = math.radians(a)
        tube([(w*math.copysign(abs(math.cos(t))**.85, math.cos(t)), y, z+h*math.copysign(abs(math.sin(t))**.85, math.sin(t))) for w, h, y, z in R if -2.3 < y < 1.2], .006, 'black', 5, 0)
    # bubble canopy over a visible seat
    C = smooth([(.05, .03, -1.62, .27), (.2, .2, -1.2, .33), (.27, .3, -.6, .37), (.2, .24, .1, .38), (.04, .04, .6, .4)], 4)
    ship(C, 'glass#e8a23a', 24, 1)
    for y in (-1.05, -.15):
        w, h, z = (np.interp(y, [q[2] for q in C], [q[i] for q in C]) for i in (0, 1, 3))
        tube([((w+.004)*math.cos(t), y, z+(h+.004)*math.sin(t)) for t in np.linspace(0, math.pi, 16)], .014, DARK, 7, 0)
    rbox(.26, .28, .1, (0, -.5, .33), 'leather#26221f', r=.03)
    rbox(.26, .08, .34, (0, -.32, .36), 'leather#26221f', r=.03, rot=(-14, 0, 0))
    rbox(.3, .12, .12, (0, -.98, .36), 'black', r=.03)
    for s in sides():
        tube([(s*w_, y, z_) for w_, y, z_ in ((.09, -1.58, .3), (.21, -1.2, .335), (.275, -.6, .375), (.205, .1, .39), (.05, .58, .41))], .016, DARK, 7)
        # intakes with splitter and dark throat
        carve(lambda s=s: rbox(.26, 1.25, .34, (s*.53, .35, -.17), d, r=.07, seg=3), lambda s=s: rbox(.19, .5, .25, (s*.54, -.3, -.125), 'black', r=.04))
        for k in range(3):
            box(.18, .02, .015, (s*.54, -.12, -.07+k*.08), DARK, b=0)
        # wing with panel breaks, flap and pylon
        foil = lambda a, b, t: [(a, 0), (a+.04*(b-a), t*.36), (a+.3*(b-a), t*.5), (a+.65*(b-a), t*.3), (b, .006), (b, -.006), (a+.5*(b-a), -t*.3), (a+.04*(b-a), -t*.3)]
        loft([[(s*x, y, z) for y, z in foil(a, b, t)] for x, a, b, t in ((.4, -.75, 1.05, .2), (1.0, -.52, .98, .15), (1.6, -.3, .92, .11))], d, soft=30)
        rbox(.7, .28, .035, (s*1.05, 1.06, 0), g, r=.012, c=True, rot=(-6, 0, 0))
        box(.05, .9, .018, (s*1.02, .2, .062), g, b=.004)
        for x in (.75, 1.3):
            rod((s*x, -.45, .066), (s*x, .8, .03), .006, 'black', seg=5)
        # booms
        with at(s*1.78, 0, 0):
            B = smooth([(.02, .02, -2.8, 0), (.13, .13, -2.3, 0), (.22, .22, -1.5, 0), (.27, .27, -.3, 0), (.27, .27, 1.3, 0), (.24, .24, 2.0, 0)], 4)
            ship(B, g, 24, 1)
            hoops(B, (-1.7, -.6, .7, 1.6), DARK, .016)
            loft([[(x*q[0]*1.02, q[2], q[1]*1.02*math.sqrt(max(0, 1-x*x))) for x in np.linspace(-.42, .42, 7)] for q in B if -1.6 < q[2] < 1.6], d, closed=False, caps=False, soft=60)
            thruster(.235, 1.1, (0, 2.12, 0), 'glow#ff8a3a', DARK, 12, body=False)
            for k, (h, m_) in enumerate(((.95, d), (-.62, d))):
                q = np.sign(h)
                loft([[(x, y, q*.16+z) for y, x in foil(a, b, t)] for z, a, b, t in ((0, .75, 2.05, .1), (h*.9, 1.65, 2.42, .05), (h, 1.8, 2.42, .025))], m_, soft=30)
                loft([[(x, y, q*.16+z) for x, y in ((-t, b), (t, b), (t*.5, b+.16), (-t*.5, b+.16))] for z, b, t in ((h*.18, 2.12, .035), (h*.85, 2.40, .02))], g, soft=20)
            ball(.035, (0, 2.1, 1.12), 'glow#ff4030' if s < 0 else 'glow#40ff70', seg=10, rows=6)
            for k in range(3):
                box(.05, .17, .03, (s*.262, .1+k*.24, 0), 'black', c=True, b=.008)
        # cannon and missile
        with at(s*.98, -.55, -.13):
            rbox(.13, .55, .14, (0, .15, -.07), DARK, r=.03)
            pipe(.034, .02, 1.15, (0, -.55, 0), 'silver#83888e', 16, axis='y')
            pipe(.05, .032, .2, (0, -1.08, 0), DARK, 16, axis='y')
        with at(s*1.4, .3, -.2):
            rbox(.05, .5, .12, m=DARK, r=.015)
            lathe([(0, -.72), (.025, -.67), (.05, -.55), (.055, -.4), (.055, .6), (.045, .64), (0, .64)], (0, .0, -.05), 'paint#d9dcdf', 18, rot=(-90, 0, 0))
            pipe(.0575, .05, .05, (0, -.35, -.05), 'paint#b3261e', 18, axis='y')
            for a in (45, 135):
                with at(0, .55, -.05, (0, a, 0)):
                    box(.26, .16, .01, m=DARK, c=True, b=0)
    thruster(.29, 1.2, (0, 1.7, .0), 'glow#ff8a3a', DARK, body=False)
    greeble(-.2, .2, .75, 1.4, .33, 7, DARK, .07, .16)


@asset('scifi', 'battle-cruiser', '4x-strategy space-exploration competitive-rts', 'spaceship capital warship')
def _():
    g, l = 'hull#7d8792', 'hull#98a1ab'
    def slab(p, z, h, b, m):
        """Hull plate with wide chamfers above and below."""
        p = np.array(p, float)
        p = p if area2(p) > 0 else p[::-1]
        loft([np.c_[inset(p, o) if o else p, np.full(len(p), z+k)] for k, o in ((0, b), (h*.38, 0), (h*.62, 0), (h, b))], m, soft=20)
    hull0 = np.array([(3.5, 11), (3.5, 5), (2.9, 3), (1.3, -11), (.75, -16), (.3, -16.6), (-.3, -16.6), (-.75, -16), (-1.3, -11), (-2.9, 3), (-3.5, 5), (-3.5, 11)])
    slab(hull0, -1.0, 1.9, .55, g)
    slab(hull0*[.80, .86]+[0, .4], .78, .75, .3, l)
    slab([(1.75, 9.6), (1.75, 2.0), (1.1, -1.4), (-1.1, -1.4), (-1.75, 2), (-1.75, 9.6)], 1.45, .7, .22, g)
    slab([(1.0, 3), (.3, -13.5), (-.3, -13.5), (-1.0, 3)], -1.5, .7, .25, 'hull#5d6670')
    # stepped bridge tower
    for w, d, h, y, z, m in ((2.5, 3.6, .9, 6.0, 2.1, l), (1.8, 2.5, .8, 6.2, 2.95, g), (3.2, 1.2, .62, 5.7, 3.7, l), (1.1, 1.3, .5, 6.1, 4.28, g)):
        rbox(w, d, h, (0, y, z), m, r=.12, taper=.92)
    for z, w, y, n in ((3.95, 2.7, 5.12, 14), (3.3, 1.4, 4.98, 7), (2.5, 2.1, 4.24, 10)):
        for i in range(n):
            box(w/n*.6, .06, .11, (-w/2+w*(i+.5)/n, y, z), 'glow#a8e0ff', b=0)
    for s in sides():
        rod((s*1.2, 5.8, 4.2), (s*1.2, 5.9, 5.6), .05, DARK, r2=.02)
        rbox(.5, .3, .3, (s*1.45, 5.7, 4.28), DARK, r=.06)
    dish(.42, (0, 6.3, 4.85), (-55, 0, 25))
    tube([(0, 6.6, 4.7), (0, 6.7, 6.4)], [.09, .03], DARK, 10, 0)
    for z in (5.3, 5.8):
        rod((-.45, 6.65, z), (.45, 6.65, z), .025, DARK)
    # triple turrets on barbettes
    for y, z, r in ((-9.2, 1.5, 0), (-6.2, 1.5, 0), (-3.1, 1.52, 0), (9.0, 2.14, 180)):
        with node(f'turret_{int(y+20)}', 0, y, z, (0, 0, r)):
            lathe([(0, 0), (.78, 0), (.8, .05), (.72, .12), (.72, .2), (0, .2)], m=DARK, seg=28)
            t = np.array([(-.5, -.85), (.5, -.85), (.78, -.3), (.72, .7), (-.72, .7), (-.78, -.3)])
            loft([np.c_[t*k, np.full(6, h)] for k, h in ((.96, .18), (1, .3), (.9, .62), (.8, .66))], l, soft=20)
            for x in (-.32, 0, .32):
                rbox(.2, .3, .2, (x, -.86, .32), DARK, r=.04)
                pipe(.07, .045, 1.5, (x, -1.6, .42), 'silver#767b81', 14, axis='y')
                pipe(.092, .05, .22, (x, -2.28, .42), DARK, 14, axis='y')
            for s in sides():
                rbox(.16, .3, .1, (s*.5, .2, .64), DARK, r=.03)
    edge = lambda y: float(np.interp(y, [-16, -11, 3, 5], [.75, 1.3, 2.9, 3.5]))
    # armour belt: staggered plates over both chamfers and the main deck, with a red recognition band
    tone = ('hull#87919c', 'hull#737d88', 'hull#8f99a4', 'hull#7b8590')
    for s in sides():
        for row, (xa, za, xb, zb) in enumerate(((0, .20, .27, .53), (.29, .56, .53, .88), (.0, -.30, .27, -.64), (.29, -.67, .53, -.98))):
            y = -15.6+.35*(row % 2)
            k = 0
            while y < 4.7:
                ln = pick(.8, 1.1, 1.5)
                y1 = min(y+ln, 5)
                y1 = next((q for q in (-12.6, -11.0) if y < q-.01 < y1+.3), y1)
                p = [(s*(edge(y)-xa), y, za), (s*(edge(y1)-xa), y1, za), (s*(edge(y1)-xb), y1, zb), (s*(edge(y)-xb), y, zb)]
                armour(p if (s > 0) == (row < 2) else p[::-1], 'hull#8c3129' if -12.6 < y < -11.0 else tone[(k*3+row) % 4])
                y, k = y1, k+1
        for y0, y1 in zip(np.arange(-12.6, 1, 1.05), np.arange(-11.55, 2, 1.05)):
            a, b = edge(y0)*.8-.38, edge(y1)*.8-.38
            for u, v in ((.03, .5), (.5, 1)):
                p = [(s*a*u, y0, 1.53), (s*a*v, y0, 1.53), (s*b*v, y1, 1.53), (s*b*u, y1, 1.53)]
                armour(p if s > 0 else p[::-1], 'hull#8c3129' if y0 < -11.5 else pick('hull#a0a9b2', 'hull#8e98a2', 'hull#98a1ab'), .025)
        for k in range(6):  # sponson and tower armour
            y = 5.35+k*.86
            p = [(s*3.3, y, .755), (s*4.2, y, .755), (s*4.2, y+.86, .755), (s*3.3, y+.86, .755)]
            armour(p if s > 0 else p[::-1], tone[k % 4], .03)
    for s in sides():
        for i in range(34):  # hull lights in three decks
            y = -11+i*.44
            if i % 5 == 4:
                continue
            for k, z in enumerate((-.12, .12)):
                if (i+k) % 3:
                    box(.05, .16, .05, (s*(edge(y)+.0), y, z), 'glow#ffe2a0', b=0)
        for i in range(6):  # broadside point-defence
            y = -8+i*2.1
            with at(s*(edge(y)-.42), y, .84, (0, 0, s*90)):
                ball(.17, (0, 0, .0), DARK, seg=14, rows=8)
                for q in sides():
                    rod((q*.05, 0, .06), (q*.05, -.5, .16), .022, 'silver#767b81')
        for i in range(3):  # armour strakes
            y = -9+i*4.6
            rbox(.12, 1.42, .34, (s*(edge(y)-.02), y, -.17), l, r=.04, rot=(0, 0, -s*6.5), seg=1)
        # engine sponsons with radiators
        rbox(1.15, 5.8, 1.5, (s*3.75, 8.0, -.75), g, r=.22, seg=3)
        for k in range(9):
            box(.09, .36, 1.0, (s*4.33, 5.9+k*.52, -.5), DARK, b=.02)
        thruster(.5, 1.9, (s*3.75, 11.0, 0), 'glow#ff7a3a', DARK, body=False)
        rbox(.7, 2.6, .5, (s*2.55, 7.6, 1.35), l, r=.1)
        for k in range(4):  # missile hatches
            rbox(.42, .42, .06, (s*2.55, 6.7+k*.6, 1.84), DARK, r=.02, seg=1)
    greeble(-1.6, -.4, -1, 2, 1.52, 1, g)
    greeble(-1.3, 1.3, 2.0, 4.0, 2.14, 16, g, .22, .4)
    greeble(-1.3, 1.3, 7.6, 8.3, 2.14, 6, g, .2, .3)
    greeble(-2.2, 2.2, 8.2, 10.4, 1.49, 20, 'hull#6a737d', .25, .45)
    for s in sides():
        greeble(min(s*.6, s*1.1), max(s*.6, s*1.1), -7, -2, 1.52, 12, g, .12, .3)
        greeble(min(s*1.3, s*2.1), max(s*1.3, s*2.1), 0, 4, 1.52, 12, g, .2, .4)
    for x in (-2.1, -.72, .72, 2.1):
        thruster(.62, 2.2, (x, 11.1, 0), 'glow#ff7a3a', DARK, body=False)


@asset('scifi', 'escape-pod', SCI+' survival-crafting', 'spaceship capsule crash')
def _():
    w, o = 'hull#dedcd2', 'hull#c8502a'
    prof = spline([(1.02, .04), (1.24, .28), (1.27, .7), (1.19, 1.25), (.95, 1.85), (.62, 2.22), (.42, 2.36)], 5)
    R_ = lambda z: float(np.interp(z, prof[:, 1], prof[:, 0]))
    lathe([(0, .02)]+prof.tolist()+[(0, 2.36)], m=w, seg=44, sm=1)
    lathe([(0, -.16), (.62, -.12), (1.0, -.02), (1.27, .2), (1.3, .3), (1.27, .4), (1.2, .4), (0, .3)], m='ceramic#2a2623', seg=44, sm=1)
    for r in (.45, .8, 1.1):
        torus(r, .012, (0, 0, float(np.interp(r, [0, .62, 1.0, 1.27], [-.16, -.12, -.02, .2]))), 'black', seg=40, seg2=5)
    lathe([(R_(1.05)-.01, 1.02), (R_(1.05)+.03, 1.04), (R_(1.18)+.03, 1.2), (R_(1.2)-.01, 1.22)], m=o, seg=44, sm=1)
    for z in (.52, 1.0, 1.24, 1.9):  # ring frames and vertical seams with rivets
        torus(R_(z)+.002, .014, (0, 0, z), 'silver#83888e', seg=44, seg2=6)
    for i in ring(12, 0, 15):
        tube([(R_(z)+.003, 0, z) for z in np.linspace(.45, 2.3, 9)], .009, 'silver#83888e', 5, 0)
        for z in np.linspace(.6, 2.1, 9):
            ball(.013, (R_(z)+.002, .045, z), 'silver#83888e', seg=6, rows=4)
    # hatch with porthole, hinges, latch wheel
    with at(0, -R_(1.35)+.0, 1.30, (-15, 0, 0)):
        lathe([(0, 0), (.5, 0), (.52, .03), (.5, .09), (.44, .11), (0, .1)], m='hull#c9c6ba', seg=36, rot=(90, 0, 0))
        torus(.515, .03, (0, -.02, 0), 'rubber', axis='y', seg=36, seg2=8)
        lathe([(.2, .09), (.29, .09), (.3, .15), (.26, .18), (.2, .16)], m='silver#6d7278', seg=28, rot=(90, 0, 0), sm=1)
        ball(.215, (0, -.11, 0), 'gloss#16303f', s=(1, .35, 1), seg=24)
        for i in ring(10, .25, axis='y'):
            screw((0, -.175, 0), .018, (90, 0, 0), hexa=True)
        for z in (-.18, .18):
            rbox(.16, .07, .1, (-.54, -.05, z), 'silver#6d7278', r=.02, c=True)
            cyl(.032, .14, (-.6, -.06, z), 'silver#b9bdc2', c=True)
        tube([(.36, -.1, -.12), (.4, -.19, -.1), (.4, -.19, .1), (.36, -.1, .12)], .018, 'paint#e0b020', 8, 3)
    for i in (1, 2, 3):  # small portholes
        with at(rot=(0, 0, i*90)):
            with at(0, -R_(1.5)+.02, 1.5, (-22, 0, 0)):
                torus(.17, .032, m='silver#6d7278', axis='y', seg=26, seg2=8)
                ball(.16, m='gloss#16303f', s=(1, .3, 1), seg=20)
                for k in ring(8, .17, axis='y'):
                    screw((0, -.03, 0), .012, (90, 0, 0))
    for i in ring(4, 0, 45):  # thruster quads
        with at(R_(1.72)+.03, 0, 1.7, (0, -28, 0)):
            rbox(.2, .3, .32, m='silver#5a5f66', r=.05, seg=3, c=True)
            for a, b in ((90, 0), (-90, 0), (0, 1), (0, -1)):
                with at(.06, .15*np.sign(a), .16*b, (-a, 0, 0) if a else (0 if b > 0 else 180, 0, 0)):
                    lathe([(.028, 0), (.06, .1), (.052, .1), (0, .02)], m='silver#3a3d42', seg=16, sm=1)
        with at(R_(.75), 0, .75):
            rbox(.05, .3, .2, m='paint#e0b020', r=.02, c=True)
            for k in range(3):
                box(.056, .05, .2, (0, -.09+k*.09, 0), 'black', (28, 0, 0), c=True, b=0)
    for i in ring(4):  # shock-strut legs
        rbox(.16, .26, .34, (1.2, 0, .32), 'silver#5a5f66', r=.04, c=True)
        rod((1.22, 0, .34), (1.62, 0, -.22), .065, 'silver#83888e', seg=14)
        rod((1.42, 0, .06), (1.72, 0, -.36), .042, 'chrome', seg=12)
        for s in sides():
            rod((1.12, s*.3, .28), (1.55, 0, -.13), .028, 'silver#5a5f66')
        lathe([(0, 0), (.27, 0), (.29, .025), (.25, .06), (.09, .1), (.07, .14), (0, .15)], (1.72, 0, -.5), 'silver#6d7278', 26)
    # parachute cap, beacon, grab rails
    lathe([(0, 0), (.42, 0), (.44, .04), (.4, .2), (.32, .28), (0, .3)], (0, 0, 2.34), o, 32)
    torus(.415, .02, (0, 0, 2.42), 'silver#83888e', seg=32, seg2=6)
    lathe([(0, 0), (.1, 0), (.1, .03), (.07, .04), (0, .04)], (0, 0, 2.63), DARK, 18)
    ball(.075, (0, 0, 2.68), 'glow#ff4a3a', s=(1, 1, 1.2), seg=16, lo=-20)
    rod((.22, .1, 2.6), (.24, .12, 3.15), .012, 'silver#b9bdc2', r2=.005)
    for s in sides():
        tube([(s*.62, -.98, .75), (s*.66, -1.1, .8), (s*.62, -1.06, 1.35), (s*.57, -.93, 1.4)], .02, 'paint#e0b020', 8, 3)
    with at(0, -R_(.68)-.004, .5):
        text('EP-04', .15, m='black', t=.012)


@asset('scifi', 'communications-satellite', 'space-exploration space-trading-sim', 'orbit antenna solar')
def _():
    s0 = 'silver#b9bdc2'
    # crinkled foil body
    def crumple(V):
        d = waves(V, 9, 3)*.007+waves(V, 21, 4)*.004
        n = V-np.array([0, 0, .75])
        return V+n/np.linalg.norm(n, axis=1)[:, None]*d[:, None]
    rbox(1.0, 1.0, 1.44, (0, 0, .03), 'gold#d99c30', r=.03, n=15, warp=crumple)
    for z in (0, .74, 1.45):
        for s in sides():
            rbox(1.08, .06, .07, (0, s*.51, z), s0, r=.015)
            rbox(.06, 1.08, .07, (s*.51, 0, z), s0, r=.015)
    for x in sides():
        for y in sides():
            rbox(.065, .065, 1.5, (x*.51, y*.51, 0), s0, r=.015)
            for z in (.04, .78, 1.49):
                screw((x*.545, y*.51, z), .018, (0, x*90, 0))
    # equipment on the front and back
    for q, (x, z, w, h) in enumerate(((-.22, .2, .4, .4), (.25, .16, .3, .3), (.0, 1.1, .6, .26))):
        rbox(w, .09, h, (x, -.55, z), ('paint#e4e6e8', DARK, 'paint#e4e6e8')[q], r=.025)
        for k in range(4):
            screw((x+(-1 if k % 2 else 1)*(w/2-.04), -.6, z+(.04 if k < 2 else h-.04)), .012, (90, 0, 0))
        if q == 2:
            for k in range(8):
                box(.045, .03, .2, (x-.24+k*.068, -.61, z+.03), s0, b=0)
    lathe([(0, 0), (.09, 0), (.1, .02), (.1, .22), (.08, .24), (.075, .2), (0, .16)], (.25, -.6, .32), 'silver#3a3d42', 22, rot=(90, 0, 0))
    ball(.075, (.25, -.77, .32), 'gloss#1a2c55', s=(1, .4, 1), seg=16)
    tube([(-.3, -.58, .6), (-.34, -.62, .8), (-.2, -.6, .95), (-.1, -.58, 1.1)], .016, 'copper', 7)
    tube([(-.24, -.58, .6), (-.27, -.62, .82), (-.13, -.6, .97), (-.03, -.58, 1.1)], .012, 'black', 6)
    # solar arrays on yokes
    for s in sides():
        lathe([(0, 0), (.13, 0), (.14, .04), (.1, .1), (.08, .2), (0, .2)], (s*.5, 0, .78), DARK, 22, rot=(0, s*90, 0))
        rod((s*.65, 0, .78), (s*.95, 0, .78), .04, s0)
        for y in sides():
            rod((s*.93, 0, .78), (s*1.1, y*.6, .78), .025, s0)
        rod((s*1.1, -.62, .78), (s*1.1, .62, .78), .028, s0)
        for i in range(3):
            x = s*(1.13+i*1.36)
            solarwing(x, x+s*1.28, 1.5, .78, 6, 5)
            for y in (-.5, 0, .5) if i < 2 else ():
                rbox(.12, .1, .06, (x+s*1.32, y, .78), DARK, r=.015, c=True)
    # dishes and horns
    tube([(0, 0, 1.5), (0, .05, 1.62)], [.1, .07], DARK, 14, 0)
    dish(.82, (0, .05, 1.7), (14, 0, 0))
    for x, y in ((.33, .33), (-.33, .33)):
        lathe([(0, 0), (.035, 0), (.035, .1), (.12, .34), (.11, .34), (0, .12)][::1], (x, y, 1.5), 'copper', 20)
    with at(-.36, -.36, 1.5):  # helical antenna
        cyl(.09, .02, m=s0)
        rod((0, 0, 0), (0, 0, .42), .012, 'white')
        helix(.045, .38, 7, .006, (0, 0, .03), 'copper')
    rod((.36, -.36, 1.5), (.5, -.5, 2.15), .008, s0, r2=.004)
    for x in sides():
        for y in sides():
            lathe([(.02, 0), (.05, .1), (.043, .1), (0, .03)], (x*.4, y*.4, 0), DARK, 14, rot=(180, 0, 0), sm=1)
    lathe([(.06, 0), (.1, .1), (.2, .34), (.19, .34), (.08, .1), (0, .06)], (0, 0, 0), DARK, 26, rot=(180, 0, 0), sm=1)


@asset('scifi', 'space-station-ring', 'space-exploration colony-sim space-trading-sim', 'orbital habitat')
def _():
    w, l = 'hull#d9dcde', 'glow#ffe2a0'
    with at(0, 0, 0, (78, 0, 0)):
        # habitat ring: rounded box section with bays
        sec = np.array([(-.62, -.72), (.45, -.78), (.8, -.45), (.86, 0), (.8, .45), (.45, .78), (-.62, .72), (-.78, .45), (-.78, -.45)])
        lathe([(8+x, z) for x, z in sec]+[(8+sec[0, 0], sec[0, 1])], m=w, seg=96, sm=1, soft=25)
        for s in sides():
            torus(8.55, .07, (0, 0, s*.8), DARK, seg=72, seg2=5)
            torus(7.55, .05, (0, 0, s*.78), DARK, seg=72, seg2=4)
        for i in ring(24):
            rbox(.42, .34, 1.7, (8.0+.72, 0, -.85), 'hull#7d848c', r=.06, seg=1)
            for s in sides():
                rbox(1.5, .3, .1, (8.02, 0, s*.79-.05), 'hull#7d848c', r=.03, seg=1)
            with at(rot=(0, 0, 7.5)):
                for k in range(3):  # lit windows on rim and inner face
                    for z in (-.3, .16):
                        box(.06, .24, .16, (8.84-.0, -.42+k*.42, z), l if (i+k) % 4 else 'gloss#22303c', b=0)
                if i % 3 == 0:
                    rbox(.5, .9, .14, (8.1, 0, .74), DARK, r=.04, seg=1)
                    cyl(.16, .1, (8.1, 0, .86), 'hull#c8502a', seg=14)
                elif i % 3 == 1:
                    for k in range(4):
                        box(.62, .1, .06, (8.0, -.3+k*.2, .78), 'gloss#22303c', b=0)
        for i in ring(4):  # spokes: tube, truss and lift car
            rod((1.2, 0, 0), (7.3, 0, 0), .3, w, seg=18)
            for x in np.linspace(1.9, 6.7, 6):
                pipe(.35, .29, .14, (x, 0, 0), 'hull#7d848c', 11, axis='x')
            for s in sides():
                rod((1.4, s*.5, 0), (7.2, s*.5, 0), .05, DARK)
                for k in range(10):
                    rod((1.4+k*.58, s*(.5 if k % 2 else .3), 0), (1.98+k*.58, s*(.3 if k % 2 else .5), 0), .03, DARK, seg=4)
            rbox(.7, .5, .3, (3.2+1.2*(i % 3), 0, .3), 'hull#c8502a', r=.08)
            lathe([(.3, 0), (.62, .25), (.62, .4)], (6.95, 0, 0), 'hull#7d848c', 18, axis='x', sm=1)
        # hub: stacked modules
        lathe([(0, -3.2), (.9, -3.2), (1.1, -3.0), (1.1, -2.2), (1.45, -1.9), (1.45, 1.6), (1.1, 1.9), (1.1, 2.7), (.8, 3.0), (0, 3.0)], m=w, seg=36, soft=25)
        for z in (-3.0, -2.25, -1.6, -.8, .8, 1.45, 2.6):
            r = 1.14 if z < -2 or z > 1.8 else 1.48
            pipe(r+.04, r-.05, .13, (0, 0, z), 'hull#7d848c', 28)
        for i in ring(12, 1.46, 15):
            for z in (-1.3, -.45, 1.12):
                box(.05, .3, .18, (0, 0, z), l if i % 3 else 'gloss#22303c', b=0)
        for i in ring(6, 1.12, 30):
            rbox(.2, .4, .5, (0, 0, 2.0), DARK, r=.05, seg=1)
            cyl(.13, .3, (.05, 0, -2.6), 'hull#c8502a', axis='x', seg=14)
        # docking end with petals and a parked tug
        pipe(.72, .5, .5, (0, 0, -3.7), DARK, 28)
        for i in ring(4, .62, 45):
            rbox(.12, .3, .34, (0, 0, -3.98), 'silver#b9bdc2', r=.04, seg=1)
        with at(0, 0, -4.1):
            lathe([(0, -2.1), (.4, -2.1), (.62, -1.75), (.62, -.4), (.42, -.05), (0, -.05)], m='hull#d8a02e', seg=26, soft=25)
            for i in ring(4, .62, 45):
                rbox(.24, .24, .7, (0, 0, -1.6), DARK, r=.06, seg=1)
            torus(.3, .06, (0, 0, -2.1), DARK, seg=20, seg2=8)
        # mast with solar arrays, radiators, antennas
        tube([(0, 0, 3.0), (0, 0, 6.6)], .16, 'silver#83888e', 14, 0)
        for s in sides():
            rod((0, 0, 4.6), (s*1.4, 0, 4.6), .09, 'silver#83888e')
            with at(0, 0, 4.6, (90, 0, 0)):
                solarwing(s*1.4, s*5.2, 1.7, 0, 9, 4)
            with at(0, 0, 6.2, (0, 0, 90)):
                box(.1, .1, .1, m=DARK)
                rbox(2.0, .05, .9, (s*1.25, 0, -.45), 'hull#eceeef', r=.02, seg=1)
                for k in range(6):
                    box(.03, .09, .86, (s*(.45+k*.32), 0, -.43), 'silver#b9bdc2', b=0)
        dish(.7, (0, 0, 6.65), (20, 0, 0))
        rod((.3, 0, 6.5), (.35, .1, 7.7), .02, 'silver#b9bdc2')


@asset('scifi', 'moon-lander', 'space-exploration walking-sim', 'lunar module apollo')
def _():
    f, s0 = 'gold#cf922c', 'silver#b3b7bb'

    def crumple(a, fr=5, seed=3):
        def g(V):
            c = V.mean(0)
            n = V-c
            return V+n/np.maximum(np.linalg.norm(n, axis=1), 1e-9)[:, None]*(waves(V, fr, seed)*a+waves(V, fr*2.7, seed+1)*a*.5)[:, None]
        return g

    def octa(r, h, z, m, c=.72):
        """Eight-sided foil-wrapped stage, crumpled."""
        a = np.radians(22.5+np.array([-0, 45, 90, 135, 180, 225, 270, 315]))
        p = np.c_[np.cos(a), np.sin(a)]*r
        q = np.vstack([p[i]+(p[(i+1) % 8]-p[i])*np.linspace(0, 1, 9)[:-1, None] for i in range(8)])
        rings = [np.c_[q*k, np.full(len(q), zz)] for k, zz in ((.97, 0), (1, .04), *[(1, h*t) for t in np.linspace(.12, .88, 8)], (1, h-.04), (.97, h))]
        p_ = loft(rings, m, soft=24)
        p_.V += (crumple(.022)(p_.V)-p_.V)
        return p_
    with at(0, 0, 1.25):
        octa(2.12, 1.35, 0, f)
    for i in ring(8, 0):
        rbox(.05, .09, 1.35, (2.0, .83, 1.25), s0, r=.015, seg=1, rot=(0, 0, 22.5))
    for z in (1.22, 2.55):
        lathe([(2.17, 0), (2.17, .08), (2.08, .08), (2.08, 0), (2.17, 0)], (0, 0, z), s0, 8, rot=(0, 0, 22.5), sm=1)
    # black panels and equipment bays
    for i in (1, 3, 5, 7):
        with at(rot=(0, 0, i*45)):
            rbox(.06, 1.2, .8, (1.98, 0, 1.5), 'hull#2a2c2f', r=.02)
            for k in range(3):
                rbox(.08, .32, .28, (2.02, -.38+k*.38, 1.75), s0, r=.02, seg=1)
    # descent bell
    q = spline([(.2, .1), (.3, -.1), (.52, -.45), (.72, -.86)], 4)
    lathe(q[::-1].tolist()+(q-[.025, 0]).tolist(), (0, 0, 1.2), 'silver#4a4744', 32, sm=1)
    for z in (-.3, -.6, -.84):
        torus(float(np.interp(-z, [-.1, .1, .45, .86], [.2, .3, .52, .72]))+.006, .018, (0, 0, 1.2+z), s0, seg=32, seg2=6)
    # legs
    for i in ring(4, 0, 0):
        a, b = np.array([2.05, 0, 2.45]), np.array([3.65, 0, .32])
        rod(a, b, .1, f, seg=14)
        rod(a+(b-a)*.62, b, .07, s0, seg=14)
        for z in (.2, .4, .6):
            p = a+(b-a)*z
            pipe(.125, .1, .07, tuple(p), 'silver#5a5f66', 14, rot=(0, math.degrees(math.atan2(b[0]-a[0], b[2]-a[2])), 0))
        for s in sides():
            rod((1.95, s*.72, 1.4), (3.1, 0, 1.05), .06, f, seg=12)
            rod((1.95, s*.72, 2.4), (2.75, 0, 1.52), .045, s0)
            rod((1.95, s*.72, 1.4), (1.95, s*.72, 2.4), .04, s0)
        ball(.1, tuple(b), s0, seg=14)
        lathe([(0, .02), (.32, .0), (.46, .06), (.52, .14), (.5, .15), (.42, .09), (.3, .05), (.1, .1), (.06, .22), (0, .22)], (3.65, 0, .02), s0, 30, sm=1)
        for k in range(8):
            t = math.radians(k*45)
            rod((3.65+.1*math.cos(t), .1*math.sin(t), .1), (3.65+.44*math.cos(t), .44*math.sin(t), .11), .013, s0, seg=5)
    # ladder and porch on the front leg, which faces -Y
    with at(rot=(0, 0, -90)):
        for s in sides():
            rod((2.28, s*.24, 2.42), (3.5, s*.24, .78), .028, s0)
        for i in range(8):
            t = i/7.5
            rod((2.3+1.17*t, -.24, 2.38-1.57*t), (2.3+1.17*t, .24, 2.38-1.57*t), .022, s0)
        rbox(.75, .9, .05, (2.3, 0, 2.6), s0, r=.015)
        for s in sides():
            tube([(2.62, s*.42, 2.65), (2.62, s*.42, 3.1), (1.9, s*.42, 3.1), (1.75, s*.42, 3.0)], .02, s0, 7, 2)
    # ascent stage: faceted cabin, tanks, docking tunnel
    g, k = 'hull#a4a8ac', 'hull#2b2d30'
    cab = [(-1.05, -1.35, .15), (1.05, -1.35, .15), (-1.2, -1.45, 1.0), (1.2, -1.45, 1.0), (-.75, -1.2, 1.75), (.75, -1.2, 1.75), (-1.2, .1, 0), (1.2, .1, 0), (-1.4, .1, .9), (1.4, .1, .9), (-.95, .1, 1.95), (.95, .1, 1.95)]
    with at(0, 0, 2.66):
        hull(cab, g)
        hull([(x*.98, y, z) for x, y, z in ((-1.1, .05, .05), (1.1, .05, .05), (-1.25, .05, 1.2), (1.25, .05, 1.2), (-.95, .05, 1.8), (.95, .05, 1.8), (-1.0, 1.3, .1), (1.0, 1.3, .1), (-1.1, 1.35, 1.0), (1.1, 1.35, 1.0), (-.8, 1.25, 1.6), (.8, 1.25, 1.6))], k)
        for s in sides():
            ball(.62, (s*1.2, .55, .62), f, s=(.8, 1, 1), seg=22)
            ball(.36, (s*.75, 1.35, .75), g, seg=18)
            # triangular windows, angled in
            A = np.array([(s*.28, -1.42, 1.0), (s*.86, -1.42, 1.02), (s*.72, -1.27, 1.52)])
            n_ = np.cross(A[1]-A[0], A[2]-A[0])
            n_ = n_/np.linalg.norm(n_)*np.sign(-np.cross(A[1]-A[0], A[2]-A[0])[1])
            m_ = A.mean(0)
            hull(np.vstack([m_+(A-m_)*1.28+n_*.05, m_+(A-m_)*1.28-n_*.12]), k)
            hull(np.vstack([A+n_*.075, A-n_*.1]), 'gloss#101a22')
            for q in range(5):
                rod((s*(1.02-.0*q), -1.38-.02*q, .2+q*.15), (s*(1.28), -.1, .15+q*.17), .008, 'silver#5a5f66', seg=5)
            # thruster quads on booms
            for y in (-1.0, 1.05):
                with at(s*1.5, y, 1.15):
                    rod((-s*.35, 0, 0), (0, 0, 0), .05, s0)
                    rbox(.2, .2, .2, m='silver#5a5f66', r=.04, c=True)
                    for r in ((0, 0, 0), (180, 0, 0), (90, 0, 0), (0, s*90, 0)):
                        with at(rot=r):
                            lathe([(.03, .08), (.09, .27), (.08, .27), (0, .13)], m='silver#4a4744', seg=16, sm=1)
        rbox(.86, .1, .9, (0, -1.42, .02), k, r=.04)
        rbox(.76, .13, .8, (0, -1.43, .07), g, r=.05)
        lathe([(0, 0), (.05, 0), (.05, .03), (0, .04)], (.25, -1.5, .45), s0, 14, rot=(90, 0, 0))
        lathe([(.0, 0), (.46, 0), (.46, .3), (.5, .32), (.5, .38), (.38, .4), (0, .36)], (0, .05, 1.82), s0, 28)
        greeble(-.7, .7, .5, 1.15, 1.6, 6, k, .2, .3)
        rod((-.75, -.6, 1.75), (-.8, -.7, 2.3), .03, s0)
        dish(.4, (-.8, -.72, 2.33), (38, -14, 0))
        rod((.7, .5, 1.7), (.75, .5, 2.9), .014, s0)
        lathe([(0, 0), (.13, 0), (.2, .12), (0, .12)], (.55, -.55, 1.8), k, 16)
    with at(1.53, -1.56, 1.65, (0, 0, 45)):
        box(.5, .02, .3, (0, 0, 0), 'paint#e8e6e0', b=0)


@asset('scifi', 'asteroid-mining-ship', 'space-trading-sim space-exploration idle-and-incremental', 'spaceship drill industrial')
def _():
    y = 'hull#d0902a'
    k = 'silver#4a4e54'
    rbox(2.2, 3.3, 1.5, (0, .5, .05), y, r=.22, seg=4)
    for q in (-.6, .5, 1.6):  # frame hoops
        rbox(2.34, .2, 1.62, (0, q, -.01), k, r=.12, seg=2)
    # cockpit module with framed glass
    hull([(-.7, -2.45, .35), (.7, -2.45, .35), (-.75, -2.5, .72), (.75, -2.5, .72), (-.55, -2.0, 1.55), (.55, -2.0, 1.55), (-.8, -1.0, .2), (.8, -1.0, .2), (-.85, -1.0, 1.1), (.85, -1.0, 1.1), (-.65, -1.0, 1.7), (.65, -1.0, 1.7)], y, soft=20)
    A = np.array([(-.60, -2.475, .8), (.60, -2.475, .8), (.47, -2.03, 1.48), (-.47, -2.03, 1.48)])
    n_ = np.array([0, -.84, .55])
    hull(np.vstack([A+n_*.03, A-n_*.2]), 'gloss#18303f')
    for a, b in ((0, 1), (1, 2), (2, 3), (3, 0)):
        beam(A[a]+n_*.03, A[b]+n_*.03, .08, .07, k, tuple(n_))
    beam((A[0]+A[1])/2+n_*.035, (A[2]+A[3])/2+n_*.035, .06, .06, k, tuple(n_))
    for s in sides():
        hull([(s*q, a, b) for q in (.6, .8+.03) for a, b in ((-2.2, .85), (-1.2, .85), (-1.2, 1.28), (-1.95, 1.28))], 'gloss#18303f')
        # floodlights
        with at(s*.55, -1.75, 1.74, (0, 0, s*8)):
            rbox(.3, .2, .22, m=k, r=.04)
            cyl(.085, .02, (0, -.105, .11), 'glow#fff2cc', axis='y')
        # articulated grabs
        P = [np.array(p) for p in ((s*1.12, -.7, .35), (s*1.95, -1.9, .75), (s*1.85, -3.3, .1), (s*1.25, -4.05, -.05))]
        for a, b, w in ((0, 1, .3), (1, 2, .24), (2, 3, .18)):
            beam(P[a], P[b], w, w*1.1, y if a < 2 else k)
            d = P[b]-P[a]
            u = np.array([0, 0, w*.8])
            rod(P[a]+d*.12+u, P[a]+d*.55+u, .055, k, seg=12)
            rod(P[a]+d*.55+u, P[a]+d*.9+u*.7, .032, 'chrome', seg=12)
        for p, r in zip(P[:3], (.25, .2, .16)):
            cyl(r, r*1.9, tuple(p), k, c=True, seg=22)
            for q in sides():
                screw(tuple(p+[0, 0, q*r*.95]), r*.35, (0 if q > 0 else 180, 0, 0), hexa=True)
        for t in (-1, 0, 1):
            tube([P[3], P[3]+[t*.16-s*.05, -.2, t*.02], P[3]+[t*.12-s*.12, -.5, 0]], [.06, .055, .012], 'silver#83888e', 9, 3)
        # tanks and engines
        lathe([(0, -1.1), (.35, -1.06), (.56, -.9), (.6, -.7), (.6, .7), (.56, .9), (.35, 1.06), (0, 1.1)], (s*1.72, .6, .75), 'hull#c9ccd0', 28, rot=(90, 0, 0))
        for q in (-.55, .55):
            pipe(.64, .58, .12, (s*1.72, .6+q, .75), k, 28, axis='y')
        rbox(.5, .5, .5, (s*1.25, .6, .4), k, r=.08)
        thruster(.46, 1.7, (s*1.62, 2.55, .5), 'glow#6ad0ff', k)
        beam((s*1.0, 2.0, .6), (s*1.6, 2.2, .5), .5, .4, y)
        # hazard stripes and hoses
        for i in range(6):
            box(.03, .1, .3, (s*1.17, -.25+i*.12, .75), 'black' if i % 2 else 'paint#f0d020', (22, 0, 0), b=0)
        tube([(s*.9, -.7, 1.3), (s*1.15, -1.3, 1.25), (s*1.3, -1.4, .95), (s*1.4, -1.25, .68)], .045, 'rubber', 9)
        tube([(s*.8, -1.2, -.35), (s*.85, -1.0, -.45), (s*.85, 1.8, -.45), (s*.8, 2.1, -.3)], .07, k, 10, 3)
        for q in (-.6, 1.4):
            rod((s*.85, q, -.45), (s*.7, q, .1), .05, k)
    with node('drill', 0, -2.35, .1, (90, 0, 0)):
        lathe([(0, 0), (.44, 0), (.5, .06), (.5, .4), (.44, .48), (0, .48)], m=k, seg=30)
        for i in ring(8, .47, 22):
            rbox(.1, .14, .3, (0, 0, .09), 'silver#83888e', r=.03, seg=1)
        lathe([(0, .45), (.4, .45), (.37, .6), (.27, 1.0), (.13, 1.45), (0, 1.62)], m='silver#8f949a', seg=30)
        for j in range(3):  # cutting flights with teeth
            t = np.linspace(0, .94, 40)
            r = .41-.38*t
            a = t*11+j*TAU/3
            q = np.c_[r*np.cos(a), r*np.sin(a), .5+1.12*t]
            tube(q, [.055, .045, .02], 'silver#5a5f66', 8, 0)
            for i in range(2, 36, 4):
                d = q[i]*[1, 1, 0]
                d /= np.linalg.norm(d)
                rod(q[i], q[i]+d*.09+[0, 0, .05], .022, 'gold#b98a3a', r2=.004, seg=7)
    # ore hopper
    carve(lambda: rbox(1.9, 1.9, .62, (0, 1.15, 1.5), k, r=.06, taper=1.12), lambda: rbox(1.7, 1.7, .6, (0, 1.15, 1.66), k, r=.05, taper=1.12))
    for s in sides():
        for i in range(4):
            rbox(.07, .1, .56, (s*1.02, .45+i*.47, 1.52), y, r=.02, seg=1, rot=(0, s*7, 0))
    for i in range(16):
        a = i*2.4
        r = .19*math.sqrt(i)
        rock(rand(.35, .6), rand(.35, .55), rand(.3, .45), (r*math.cos(a), 1.15+r*math.sin(a), 1.7+.22*(1-r)), pick('stone#6e6055', 'stone#7d6c5a', 'stone#5a504a'), (0, 0, rand(0, 180)), sub=2)
        if i % 5 == 0:
            crystal(.08, .24, (r*math.cos(a)+.1, 1.05+r*math.sin(a), 2.0), 'gem#3aa8d8', (rand(-30, 30), rand(-30, 30), 0))
    greeble(-.5, .5, -.95, -.05, 1.55, 6, k, .25, .35)
    rod((.7, -.2, 1.5), (.7, -.2, 2.5), .025, 'silver#b9bdc2')
    ball(.05, (.7, -.2, 2.52), 'glow#ff4030', seg=10, rows=6)
    with at(-1.1, 1.05, .42, (0, 0, -90)):
        text('M-7', .34, (0, -.075, 0), 'black', t=.03, w=.06)
