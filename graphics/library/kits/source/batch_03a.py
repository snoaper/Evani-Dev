"""Batch 3: alchemy and dungeon pieces."""
from batch_03_parts import *  # noqa: F401,F403

ALC = RPG+' merge-puzzle'
DUN = RPG+' classic-roguelike action-roguelite'


# ---- alchemy
def flask(profile, liq, fill=.6, seg=18, at_=(0, 0, 0), stopper='cork', sm=5, glass='glass', bubbles=8, wall=.9, rot=(0, 0, 0), lip=True):
    """Thick blown glass vessel with a rolled lip, a meniscus and bubbles rising in the liquid."""
    P = spline(profile, sm if seg > 11 else 2)
    H, r = P[-1][1], P[-1][0]
    with at(*at_, rot=rot):
        z0 = P[:, 1].min()
        inner = [(max(a*wall-.0004, 0), b) for a, b in P[::-2] if b > H*.05]
        lathe([(0, H*.018), (P[0][0]*.7, H*.012), (P[0][0]*.92, z0), *P, *inner, (0, H*.05)], m=glass, seg=seg, soft=70)
        z = np.linspace(H*.055, H*fill, 12 if seg > 11 else 5)
        R = np.interp(z, P[:, 1], P[:, 0])*wall*.985
        lathe([(0, H*.055), *zip(R, z), (R[-1]*.9, H*fill-R[-1]*.05), (0, H*fill-R[-1]*.06)], m=liq, seg=seg, soft=60)
        for i in range(bubbles):
            zz = H*fill*rand(.3, .97)
            q = np.interp(zz, P[:, 1], P[:, 0])*wall
            a = rand(0, TAU)
            dot(rand(.03, .07)*P[:, 0].max(), (q*.93*math.cos(a), q*.93*math.sin(a), zz), glass)
        if lip:
            torus(r*1.02, r*.17, (0, 0, H), glass, seg=seg, seg2=8)
        if stopper == 'cork':
            turn([(0, -r*1.1), (r*.66, -r*1.1), (r*.84, r*.95), (0, r*.95)], r*.12, (0, 0, H), 'wood#b98a58', 16)
        elif stopper == 'glass':
            lathe(spline([(0, -r), (r*.7, -r), (r*.8, r*.1), (r*.42, r*.45), (r*.6, r*.9), (r*1.25, r*2.1), (r*.9, r*3.1), (r*.25, r*3.7), (0, r*3.75)], 4), (0, 0, H), glass, 28, soft=60)
    return P


def ring_at(P, z, k=1.):
    return float(np.interp(z, np.asarray(P)[:, 1], np.asarray(P)[:, 0]))*k


@asset('fantasy', 'mana-potion-tall', ALC, 'bottle flask alchemy blue')
def _():
    P = flask([(.03, .001), (.0345, .008), (.0335, .03), (.0305, .06), (.031, .1), (.0345, .135), (.0335, .152), (.02, .17), (.0128, .182), (.0125, .205), (.015, .212)], 'gloss#0a22a8', .66, stopper='glass', glass='glass#6f9cff')
    # pierced silver mount: foot, waist band and four ribs
    turn([(.0315, -.002), (.038, -.002), (.0385, .006), (.0362, .01), (.0355, .016), (.0342, .016), (.0342, .004)], .0008, m='silver', seg=22)
    for z in (.097, .106):
        torus(ring_at(P, z)+.0012, .0013, (0, 0, z), 'silver', seg=22, seg2=8)
    lathe([(.0318, .097), (.0326, .098), (.0326, .105), (.0318, .106)], m='silver', seg=22)
    for i in ring(4, 0, 45):
        tube([(ring_at(P, z)+.0009, 0, z) for z in np.linspace(.014, .097, 10)], [.0016, .0009, .0009, .0015], 'silver', 7, 0)
        tube([(.0338, 0, .06), (.0365, .004, .066), (.036, .007, .073), (.034, .006, .07)], [.0011, .0005], 'silver', 6)
        tube([(.0338, 0, .06), (.0365, -.004, .066), (.036, -.007, .073), (.034, -.006, .07)], [.0011, .0005], 'silver', 6)
    for i in ring(24, .0333):
        dot(.00115, (0, 0, .1015), 'silver')
    with at(0, -.0345, .1015):
        slab(circ(.0085, 28), .0024, .0008, (0, -.0005, -.0), 'silver')
        slab(star(8, .0072, .0042), .0014, .0004, (0, -.0022, 0), 'silver', n=1)
        ball(.0033, (0, -.003, 0), 'gem#2a7bff', s=(1, .6, 1), seg=16, rows=10)
    lathe([(.0142, 0), (.0162, .001), (.0162, .006), (.0142, .007)], (0, 0, .194), 'silver', 16)
    tube([(.0165, 0, .197), (.024, 0, .201), (.029, 0, .188), (.0315, 0, .16), (.0338, 0, .14)], .0004, 'silver', 5)
    for i in range(3):
        tube([(.02*math.cos(a+i*2.1)*(1-.3*t), .02*math.sin(a+i*2.1)*(1-.3*t), .02+t*.1) for t, a in zip(np.linspace(0, 1, 12), np.linspace(0, 5, 12))], [.0004, .0022, .0004], 'glow#7fc0ff*.9', 6, 2)


@asset('fantasy', 'poison-vial-skull', ALC, 'bottle flask alchemy green toxic')
def _():
    P = flask([(.022, .001), (.031, .009), (.0385, .025), (.0405, .044), (.037, .062), (.026, .077), (.0145, .087), (.0112, .096), (.011, .112), (.0135, .118)], 'gloss#1f6a06', .56, bubbles=14, glass='glass#a8d890')
    bo, dk = '#ded3b8', 'black'
    skull((0, -.0385, .05), .0155, (-4, 0, 0), 34)
    for s in sides():
        dot(.0026, (s*.0048, -.0465, .052), 'glow#a8ff3a*.8')
    for s in sides():  # crossed bones wired behind the skull
        with at(0, -.0395, .036, (0, s*62, 0)):
            tube([(0, 0, -.021), (0, -.0012, -.01), (0, -.0012, .01), (0, 0, .021)], [.0025, .0017, .0017, .0025], 'bone', 10)
            for e in sides():
                for q in sides():
                    ball(.0027, (q*.002, 0, e*.0225), 'bone', seg=10, rows=7)
    coil(.0125, .0011, 5, .0095, (0, 0, .0975), 'rope', 20)
    tube([(.0125, 0, .103), (.02, -.004, .098), (.03, -.0095, .082), (.0385, -.0137, .0685)], [.0011, .001, .0007], 'rope', 6)
    with at(.0385, -.0135, .058, (0, -14, 70)):
        slab(rounded([(-.0075, -.012), (.0075, -.012), (.0075, .008), (.003, .013), (-.003, .013), (-.0075, .008)], .0012, 2, True), .0008, .0002, m='paper~.15', n=1)
        for z in (-.006, -.002, .002):
            rod((-.0045, -.0006, z), (.0045-abs(z)*.5, -.0006, z), .0004, 'black', seg=4)
    # wax run over the cork
    lathe(spline([(.0112, -.004), (.0125, .004), (.012, .011), (.007, .0145), (0, .015)], 3), (0, 0, .119), 'wax#2c4a1c', 26, flute=(7, .05))
    for i in range(6):
        a = i*1.05+.3
        l = rand(.006, .02)
        tube([(.0128*math.cos(a), .0128*math.sin(a), .121), (.0142*math.cos(a), .0142*math.sin(a), .118-l*.4), (.0132*math.cos(a), .0132*math.sin(a), .118-l)], [.0024, .0017, .0024], 'wax#2c4a1c', 8, 4)


@asset('fantasy', 'stamina-flask-leather', ALC, 'bottle waterskin alchemy')
def _():
    c = '#7a4a2a'
    V = sdf([((0, 0, .058), (0, 0, .125), .058, .037, c), ((.012, 0, .05), None, (.056, .044, .046), 0, c), ((0, 0, .125), (0, 0, .182), .021, .0155, c)], .02, 40, 'leather~.4')
    p = S.parts[-1]
    paint(p, lambda V: mix('#4a2a16', '#9a6236', step(V[:, 2]+.02*waves(V/.05, 2, 3), .0, .1))*(1-.35*np.exp(-(V[:, 0]/.012)**2)*(V[:, 1] < 0))[:, None])
    for z, r in ((.142, .029), (.03, .0625)):  # riveted straps round neck and belly
        n = 40
        P = []
        for a in np.linspace(0, TAU, n, False):
            d = np.array([math.cos(a), math.sin(a)])
            near = V[np.abs(V[:, 2]-z) < .005]
            P.append((*(d*(np.sort(near[:, :2] @ d)[-3]+.0008)), z))
        tube(P, .0044, 'leather~.4#3f2817', 8, 0, True, flat=.45)
        for k in range(0, n, 4):
            dot(.0015, np.array(P[k])*[1.02, 1.02, 1], 'brass', sub=1)
    # side seam: two lapped edges with lacing through eyelets
    zs = np.linspace(.012, .165, 22)
    ys = [front(V, 0, z) for z in zs]
    for s in sides():
        tube([(s*.0045, y-.0008, z) for y, z in zip(ys, zs)], .0032, 'leather~.4#5a3119', 8, 2, flat=.55)
    for i in range(1, 20, 2):
        y, z = ys[i], zs[i]
        for s in sides():
            torus(.0016, .0006, (s*.0072, y-.0024, z), 'brass', axis='y', seg=10, seg2=5)
        rod((-.0072, y-.0034, z-.002), (.0072, y-.0034, z+.004), .0011, 'rope', seg=7)
    rod((-.004, ys[1]-.004, zs[1]), (-.013, ys[1]-.006, zs[1]-.018), .001, 'rope', .0007, 6)
    rod((.004, ys[1]-.004, zs[1]), (.011, ys[1]-.006, zs[1]-.02), .001, 'rope', .0007, 6)
    # embossed sun badge on the belly
    turn([(0, .176), (.0172, .176), (.0195, .18), (.0195, .186), (.017, .19), (.0165, .2), (.0185, .2035), (.0165, .207), (0, .207)], .001, m='brass', seg=18)
    for i in ring(20, .0195):
        dot(.0014, (0, 0, .183), 'brass')
    turn([(0, .2), (.0125, .2), (.0148, .222), (0, .222)], .002, m='wood#b98a58', seg=18)
    ball(.006, (0, 0, .224), 'brass', s=(1, 1, .5), seg=16, rows=8)
    torus(.003, .0009, (0, 0, .2285), 'brass', axis='y', seg=14, seg2=6)
    coil(.0205, .002, 4, .013, (0, 0, .158), 'rope', 20)
    # shoulder strap with a buckle, and a small charm
    st = spline([(-.021, .002, .166), (-.055, .004, .196), (-.098, .008, .19), (-.122, .012, .13), (-.108, .016, .06), (-.056, .006, .03)], 8)
    sheet(lambda u, v: st[int(round(u*(len(st)-1)))]+np.array([0, (v-.5)*.013, 0]), len(st)-1, 2, 'leather~.4#3f2817', .0026)
    for s in sides():
        stitches(st+[0, s*.0048, 0]-[.0016, 0, 0], .003, .0004)
    with at(-.119, .0105, .15, (0, 12, 0)):
        slab(rrect(.021, .015, .003), .002, .0006, (0, 0, 0), 'brass', 'yz', holes=[rrect(.0155, .0095, .0015)], n=2)
        rod((-.0015, -.009, 0), (-.0015, .009, 0), .0009, 'brass')
    tube([(.02, -.004, .165), (.03, -.014, .152), (.034, -.02, .138)], .0009, 'rope', 6)
    with at(.0345, -.021, .127):
        for i, k in enumerate((.0035, .0042, .0032)):
            ball(k, (0, 0, -i*.0068), ('gem#d88a2a', 'bone', 'gem#3a9a5a')[i], seg=14, rows=9)


@asset('fantasy', 'elixir-golden-heart', ALC, 'bottle potion alchemy love')
def _():
    t = np.linspace(0, TAU, 72, endpoint=False)
    h = np.c_[.0036*16*np.sin(t)**3, .0036*(13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t))]
    def heart(k, d, m, lo=None):
        q = h*k
        R = []
        for a in np.linspace(-90, 90, 15):
            c = math.cos(math.radians(a))**.62
            z = d*math.sin(math.radians(a))
            p = q*max(c, .02)+[0, .006*(1-c)]
            if lo is not None:
                p[:, 1] = np.minimum(p[:, 1], lo+.0009*np.sin(p[:, 0]*160))
            R.append(np.c_[p[:, 0], np.full(len(p), z), p[:, 1]+.073])
        loft(R, m, soft=70)
    heart(1, .03, 'glass#ffd9a0')
    heart(.9, .0255, 'gloss#c85a00', .021)
    turn([(.012, .083), (.0105, .1), (.0105, .118), (.0135, .122), (.013, .126), (.0085, .125), (.0085, .09)], .0008, m='glass', seg=18)
    turn([(0, .11), (.0082, .11), (.0098, .138), (0, .138)], .0015, m='wood#b98a58', seg=24)
    for z in (.1, .106, .112):
        torus(.0112, .0011, (0, 0, z), 'gold', seg=18, seg2=8)
    # filigree cradle: heart hoop, feet and scrolling arms
    q = h*1.02+[0, .073]
    tube(np.c_[q[:, 0], np.zeros(len(q)), q[:, 1]], .0017, 'gold', 9, 0, True)
    for s in sides():
        for y in sides():
            tube([(s*.004, y*.004, .017), (s*.014, y*.016, .011), (s*.02, y*.022, .001), (s*.0245, y*.026, .0015)], [.0014, .0018, .0016, .0022], 'gold', 8)
        a = np.linspace(0, 8.2, 40)
        rr = .0125*(1-a/10.5)
        sp = np.c_[s*(.0465+rr*np.cos(a+1.6)), np.zeros(40), .124+rr*np.sin(a+1.6)]
        tube([(s*.0115, 0, .106), (s*.024, 0, .112), (s*.035, 0, .126)]+[tuple(p) for p in sp[1::2]], [.0021, .0019, .0008], 'gold', 8, 3)
        ball(.0022, tuple(sp[-1]), 'gold', seg=12, rows=8)
        for k in range(3):
            leaf(.011-.002*k, .005, (s*(.02+.007*k), 0, .1105+.006*k), 'gold', (0, -35-k*14, 0 if s > 0 else 180), t=.0007, n=5)
    with at(0, -.0285, .062):
        slab(h*.13, .003, .001, m='gold')
        slab(h*.095, .003, .0013, (0, -.0016, 0), 'gem#d8243a')
    for i in range(12):
        a = rand(0, TAU)
        dot(rand(.0008, .002), (.03*math.cos(a)*rand(.2, 1), -.02+rand(0, .035), .068+.024*math.sin(a)), 'glow#fff0a0*.9')


def book(w=.3, d=.22, m='leather#5a2f26', lines=True, open_=True):
    """Open tome with curved leaves, raised cords and ink."""
    for s in sides():
        rbox(w*.52, d*1.05, .006, (s*w*.262, 0, .002), m, .002, rot=(0, -s*2, 0))
        f = lambda u, v, k=0: (s*(.004+u*(w*.485)), (v-.5)*d, .009+(.021-.0025*k)*math.sin(math.pi*min(1, u*.8+.12))**.7*(1-u*.62))
        for k in range(3):
            sheet(lambda u, v: np.array(f(u, v, k))-[s*k*-.0015, 0, k*.004], 14, 2, 'paper~.15', .0024, soft=70)
        if lines:
            for r in range(9):
                v = .13+r*.085
                x1 = .9 if r % 4 != 3 else .55
                if s > 0 and r in (2, 3, 4):
                    continue
                tube([np.array(f(u, 1-v))+[0, 0, .0018] for u in np.linspace(.12, x1, 7)], .0007, 'black', 4, 0)
    for r in (.028, .02):
        c = np.array([w*.25, d*.1])
        tube([(c[0]+r*math.cos(a), c[1]+r*math.sin(a), .0292-.028*abs(c[0]+r*math.cos(a)-w*.2)/w) for a in np.linspace(0, TAU, 20, False)], .0007, 'enamel#a03028', 4, 0, True)
    tube([(0, d*.5, .024), (.004, d*.2, .026), (0, -d*.45, .024), (.006, -d*.6, .006), (.01, -d*.72, .0015)], .003, 'rope#a82a34', 6, flat=.25)


def candle(at_, r=.018, h=.09, m='wax'):
    with at(*at_):
        lathe([(0, 0), (r*1.05, 0), (r, h*.4), (r*1.02, h), (r*.8, h*1.02), (r*.6, h*.95), (0, h*.93)], m=m, seg=16, flute=(3, .03))
        for i in range(5):
            a, l = i*1.3, rand(.25, .75)*h
            tube([(r*.95*math.cos(a), r*.95*math.sin(a), h*.99), (r*1.1*math.cos(a), r*1.1*math.sin(a), h-l*.6), (r*1.02*math.cos(a), r*1.02*math.sin(a), h-l)], [r*.16, r*.12, r*.2], m, 7, 3)
        blob(r*1.5, (0, 0, .001), m, (1, 1, .22), n=.15, sub=2)
        rod((0, 0, h*.92), (r*.1, 0, h*1.1), r*.07, 'black', seg=6)
        lathe(spline([(0, 0), (r*.32, r*.55), (r*.2, r*1.3), (0, r*2.3)], 4), (r*.1, 0, h*1.08), 'glow#ffc14a*1.3', 12)


def turned_leg(h, r, m='walnut', at_=(0, 0, 0), sq=.0):
    lathe(spline([(r*.72, 0), (r*.9, h*.03), (r*.62, h*.07), (r*.55, h*.12), (r*.85, h*.3), (r*.95, h*.45), (r*.6, h*.56), (r*.95, h*.6), (r*.6, h*.64), (r*.8, h*.68)], 3), at_, m, 14, soft=60)
    rbox(r*1.9, r*1.9, h*.32, (at_[0], at_[1], at_[2]+h*.68), m, r*.16, n=2)


@asset('fantasy', 'alchemy-table', ALC+' cooking-and-time-management', 'laboratory workbench furniture')
def _():
    for i in range(5):
        rbox(1.5-rand(0, .014), .146, .05, (rand(-.004, .004), -.3+i*.15, .82), 'walnut', .008, n=2)
    for s in sides():
        rbox(.05, .72, .035, (s*.62, 0, .787), 'walnut', .008, n=1)
        for y in sides():
            turned_leg(.79, .052, 'walnut', (s*.66, y*.27, 0))
            bolt((s*.715, y*.27, .7), .009, 'steel#3b3c40', (90, 0, s*90), 'round')
        rbox(.03, .46, .1, (s*.66, 0, .68), 'walnut', .006, n=1)
        rbox(.03, .46, .035, (s*.66, 0, .2), 'walnut', .006, n=1)
    for y in sides():
        rbox(1.24, .028, .12, (0, y*.275, .67), 'walnut', .006, n=1)
    for i in range(4):
        rbox(1.32, .118, .024, (0, -.18+i*.12, .235), 'walnut', .004, n=1)
    with node('drawer', .1, -.292, .685):
        rbox(.42, .02, .088, (0, 0, 0), 'walnut', .005, n=2)
        rbox(.36, .008, .055, (0, -.012, .016), 'walnut', .003, n=1)
        tube([(-.035, -.014, .048), (-.03, -.034, .04), (.03, -.034, .04), (.035, -.014, .048)], .0045, 'brass', 8)
    # retort stand, burner and condenser
    with at(-.46, .1, .87):
        rbox(.2, .13, .014, (0, -.03, 0), 'steel#3b3c40', .005)
        rod((0, 0, .01), (0, 0, .5), .007, 'steel', seg=14)
        for z in (.27, .4):
            turn([(0, 0), (.014, 0), (.014, .024), (0, .024)], .003, (0, 0, z), 'brass', 16)
            rod((.012, 0, z+.012), (.03, 0, z+.012), .003, 'brass')
            ball(.006, (.032, 0, z+.012), 'brass', seg=10, rows=7)
            rod((0, 0, z+.012), (0, -.06, z+.012), .004, 'steel')
        torus(.05, .004, (0, -.11, .282), 'steel', seg=18, seg2=8)
    flask([(.026, .001), (.058, .014), (.075, .05), (.066, .09), (.038, .115), (.0195, .135), (.016, .165), (.016, .2), (.02, .206)], 'liquid#8a1fc4', .4, 16, (-.46, -.01, 1.11), None)
    turn([(0, 0), (.045, 0), (.04, .012), (.028, .02), (.036, .045), (.03, .062), (.012, .066), (.012, .082), (0, .082)], .003, (-.46, -.01, .87), 'brass', 16)
    flame(.1, .028, (-.46, -.01, .948), 5)
    turn([(0, 0), (.0145, 0), (.017, .03), (0, .03)], .002, (-.46, -.01, 1.305), 'wood#b98a58', 16)
    tube([(-.46, -.01, 1.32), (-.46, -.01, 1.36), (-.42, -.01, 1.395), (-.34, 0, 1.36), (-.24, .0, 1.29)], .007, 'glass', 16)
    with at(-.18, .005, 1.245, (0, 122, 0)):
        lathe(spline([(.01, -.11), (.02, -.1), (.024, 0), (.02, .1), (.01, .11)], 4), m='glass', seg=24)
        coil(.0125, .0035, 7, .19, (0, 0, -.095), 'copper', 14)
    rod((-.18, .1, .87), (-.18, .1, 1.24), .006, 'steel')
    rod((-.18, .1, 1.235), (-.18, .02, 1.245), .004, 'steel')
    cyl(.045, .01, (-.18, .1, .87), 'steel#3b3c40')
    tube([(-.09, .006, 1.19), (-.055, .006, 1.165), (-.05, .006, 1.1), (-.05, .006, 1.07)], .006, 'glass', 16)
    flask([(.04, .001), (.056, .01), (.05, .04), (.03, .09), (.0165, .13), (.0145, .17), (.0185, .178)], 'liquid#3fc0a0', .34, 16, (-.05, .005, .87), None)
    turn([(0, 0), (.035, 0), (.038, .01), (.03, .02), (.05, .045), (.058, .072), (.054, .076), (.046, .066), (.03, .035), (0, .028)], .002, (.19, -.16, .87), 'marble#4f5358', 30)
    tube([(.18, -.165, .91), (.215, -.14, .95), (.25, -.115, 1.0)], [.013, .008, .011], 'marble#4f5358', 14)
    box(.3, .055, .02, (.5, .2, .87), 'oak')
    box(.3, .055, .014, (.5, .2, .935), 'oak')
    for s in sides():
        box(.016, .055, .09, (.5+s*.142, .2, .87), 'oak')
    for i, c in enumerate(('#d8453a', '#e0a02a', '#4a9a5a', '#3f7fd0', '#d05aa8')):
        flask([(.004, .0), (.0115, .006), (.0125, .02), (.0125, .12), (.0145, .125)], 'liquid'+c, rand(.3, .7), 10, (.39+i*.055, .2, .888), None, bubbles=0)
    with at(.5, -.13, .87, (0, 0, -12)):
        book()
    candle((.05, .24, .87), .02, .11)
    turn([(0, 0), (.05, 0), (.055, .012), (.05, .012), (.045, .005), (0, .005)], .002, (.05, .24, .87), 'brass', 16)
    tube([(.31, -.02, .915), (.34, .0, .955), (.4, .02, 1.02)], [.0014, .002, .001], 'bone', 6)
    P = np.array([(.32+.008*i, -.013+.0035*i, .925+.0095*i) for i in range(10)])
    feathers(np.vstack([P, P]), np.r_[np.tile([(.5, .5, 1)], (10, 1)), np.tile([(.5, -.6, .7)], (10, 1))], np.tile([(-.7, 0, .7)], (20, 1)), .035, .012, lin('#e8e4da'), two=True)
    flask([(.018, .0), (.024, .004), (.024, .025), (.012, .034), (.012, .04)], 'liquid#15151c', .7, 11, (.3, -.03, .87), None, bubbles=0)
    for i, (x, c) in enumerate(((-.42, '#8a6a4a'), (-.12, '#5a6f7a'), (.2, '#7a4038'))):
        with at(x, rand(-.05, .05), .259):
            lathe(spline([(0, 0), (.05, 0), (.066, .05), (.06, .13), (.044, .165), (.05, .18), (.042, .182), (.036, .165), (0, .16)], 2), m='ceramic'+c, seg=14)
            lathe([(.052, .172), (.056, .178), (.045, .19), (.03, .198), (0, .2)], m='rope#c8b88a', seg=26, flute=(9, .04))
            torus(.0465, .003, (0, 0, .169), 'rope', seg=18, seg2=6)
            slab(rrect(.05, .035, .004), .002, .0005, (0, -.066, .08), 'paper~.15', n=1)
    for i in range(3):
        rbox(.17-.01*i, .22, .035, (.47, .01, .259+i*.036), 'leather'+('#4a3a6b', '#6b2f2a', '#2f4a3a')[i], .004, rot=(0, 0, 8-i*9), n=2)


@asset('fantasy', 'cauldron-witch-bubbling', ALC, 'pot brew halloween magic')
def _():
    lathe(spline([(0, .1), (.13, .105), (.25, .165), (.335, .29), (.362, .42), (.335, .55), (.285, .63), (.272, .662), (.3, .69), (.335, .705)], 4).tolist()+[(.342, .716), (.335, .73), (.3, .73), (.268, .7), (.25, .66), (.29, .55), (.3, .42), (0, .4)], m='blackiron', seg=28, soft=60)
    for z, r in ((.5, .353), (.24, .306)):
        torus(r, .007, (0, 0, z), 'blackiron', seg=28, seg2=8)
    for i in ring(16, .352):
        with at(rot=(0, 90, 0)):
            lathe([(.011, -.004), (.0105, .003), (.006, .008), (0, .009)], (-.532, 0, 0), 'blackiron', 10)
    # brew with a swirl, bubbles and overflow
    g = 'glow#5fd83a*.8'
    def s(u, v):
        a, r = u*TAU, .262*v
        return r*math.cos(a), r*math.sin(a), .635+.010*math.sin(a*3+r*38)*v
    sheet(s, 48, 10, g, .004)
    for i in range(26):
        a, r = i*2.4, .235*math.sqrt((i+.4)/26)
        dot(rand(.012, .05), (r*math.cos(a), r*math.sin(a), .638), 'glow#8af05a*.7')
    for i in range(5):
        a, r = i*1.7+.4, rand(.05, .18)
        dot(rand(.01, .022), (r*math.cos(a), r*math.sin(a), rand(.74, .95)), 'glow#b0ff7a*.7')
    for i, a in enumerate((-1.9, -1.2, .3, 2.2)):
        c, q = math.cos(a), math.sin(a)
        l = rand(.12, .3)
        tube([(.27*c, .27*q, .69), (.325*c, .325*q, .737), (.35*c, .35*q, .715), (.31*c, .31*q, .66), (.342*c, .342*q, .72-l*.8), (.366*c, .366*q, .72-l*1.1)], [.02, .03, .026, .018, .014, .02], g, 10, 5, flat=.8)
        dot(.0225, (.366*c, .366*q, .72-l*1.1), g, (1, 1, 1.3), 2)
    for i in ring(3, .24, 30):
        tube([(-.03, 0, .2), (.05, 0, .12), (.075, 0, .05), (.06, 0, .018)], [.045, .038, .026, .032], 'blackiron', 14)
        ball(.036, (.062, 0, .018), 'blackiron', s=(1.1, 1, .5), seg=16, rows=8)
    for q in sides():
        with at(q*.352, 0, .56):
            slab(rrect(.09, .09, .02), .02, .006, (0, 0, 0), 'blackiron', 'yz')
            torus(.022, .008, (q*.018, 0, 0), 'blackiron', axis='y', seg=20, seg2=8)
            torus(.062, .009, (q*.036, 0, -.055), 'blackiron', (0, q*14, 0), axis='x', seg=18, seg2=9)
    # fire bed
    for i in range(9):
        with at(rot=(0, 0, i*40+rand(-9, 9))):
            tube([(.05, 0, .06), (.17, rand(-.02, .02), .045), (.34, rand(-.02, .02), .026)], [.022, .028, .024], 'bark', 10, 4)
            cyl(.0225, .006, (.341, 0, .027), 'pine', axis='x', seg=10)
    for i in range(22):
        a, r = rand(0, TAU), rand(.03, .2)
        rock(rand(.02, .04), rand(.02, .04), rand(.015, .03), (r*math.cos(a), r*math.sin(a), rand(0, .03)), pick('glow#ff5a1a*.8', 'stone#2a2624', 'glow#c8300a*.6'), sub=1)
    for a in range(7):
        flame(rand(.13, .22), .05, (.27*math.cos(a*.9+.3), .27*math.sin(a*.9+.3), .03), 4)
    stones(13, .43, .1, 'stone', flat=.7)
    # ladle
    tube([(-.05, .02, .6), (.05, .06, .8), (.17, .12, 1.03), (.2, .135, 1.09)], [.013, .012, .014, .016], 'walnut', 16)
    torus(.016, .004, (.212, .142, 1.115), 'iron', (35, 0, 0), axis='y', seg=18, seg2=7)
    # a few things still floating
    for a in (0.6, 3.6):
        with at(.17*math.cos(a), .17*math.sin(a), .645):
            eye((0, 0, .008), (math.cos(a)*.2, -.5, 1), .026, '#c8301a')
    tube([(-.1, -.12, .64), (-.12, -.16, .69), (-.09, -.19, .7), (-.08, -.2, .66)], [.011, .009, .007, .003], 'bone', 8)


@asset('fantasy', 'mortar-and-pestle', ALC, 'alchemy herb tool')
def _():
    m = 'stone~.2#8a8880'
    lathe(rounded([(0, 0), (.052, 0), (.057, .006), (.056, .013), (.045, .02), (.036, .03), (.039, .038), (.052, .055), (.0635, .082), (.068, .104), (.073, .109), (.0735, .117), (.069, .121), (.061, .117), (.057, .1), (.045, .068), (.025, .052), (0, .047)], .004, 3), m=m, seg=28, soft=60)
    for z, r in ((.0345, .0385), (.099, .0672)):
        torus(r, .0021, (0, 0, z), m, seg=24, seg2=8)
    for i in ring(12, .0607):  # carved leaf frieze
        with at(0, 0, .078, (0, 17, 0)):
            slab(spline([(0, -.012), (.007, -.002), (0, .013), (-.007, -.002)], 4, True), .0032, .0012, (0, 0, 0), m, 'yz', n=2)
    for i in ring(24, .0672):
        dot(.0026, (0, 0, .1035), 'brass')
    lathe([(.0655, .0915), (.0672, .0915), (.0692, .0985), (.0678, .0985)], m='brass', seg=28)
    for s in sides():
        tube([(s*.069, 0, .105), (s*.086, 0, .104), (s*.087, 0, .086), (s*.066, 0, .078)], [.006, .005, .005, .004], m, 10)
    blob(.037, (0, 0, .068), 'leaf', (1, 1, .3), n=.22, freq=6, sub=3, tint=('#4a6a24', '#9ab850'))
    with at(.004, .002, .066, (0, 30, 22)):
        lathe(spline([(0, 0), (.014, .002), (.0195, .014), (.0165, .032), (.0105, .055), (.0092, .1), (.0125, .13), (.016, .143), (.0125, .156), (0, .159)], 5), m=m, seg=18, soft=70)
        torus(.0112, .0016, (0, 0, .122), m, seg=18, seg2=7)
    for i in range(20):
        a = rand(0, 360)
        r = rand(.004, .024)
        leaf(rand(.018, .028), .012, (r*math.cos(math.radians(a)), r*math.sin(math.radians(a)), .08), 'leaf#5f9a45', (0, rand(-32, -4), a+rand(-40, 40)), t=.0006, n=5, tint=('#3f7a30', '#86b85a'))
    for i in range(22):
        a, r = rand(0, TAU), .036*math.sqrt(rand())
        dot(rand(.0018, .0034), (r*math.cos(a), r*math.sin(a), .083), pick('gem#b02a3a', 'food#c8a04a', 'leaf#7fa04a'))
    for x, y, a in ((.1, -.05, 30), (-.095, -.045, 200), (.075, -.08, 100)):  # sprigs on the bench
        with at(x, y, .003, (0, 0, a)):
            tube([(-.03, 0, 0), (0, .003, .002), (.032, 0, .001)], [.0014, .0009], 'leaf#6a7a3a', 6)
            for k in range(7):
                for s in sides():
                    leaf(.017-.0012*k, .0075, (-.022+k*.008, 0, .001), 'leaf#5f9a45', (0, -8, s*55), t=.0005, n=4, tint=('#3f7a30', '#86b85a'))


@asset('fantasy', 'crystal-ball-fortune', RPG+' interactive-fiction', 'magic divination seer')
def _():
    g = 'gold'
    lathe(rounded([(0, 0), (.078, 0), (.086, .005), (.086, .011), (.078, .016), (.07, .02), (.058, .03), (.053, .042), (.058, .05), (.068, .055), (.069, .062), (.06, .066), (.05, .062), (.03, .052), (0, .05)], .003, 3), m=g, seg=32, soft=60)
    for i in ring(40, .0815):
        dot(.0026, (0, 0, .0138), g)
    for i in ring(20, .0565):
        with at(0, 0, .036, (0, 12, 0)):
            slab(spline([(0, -.008), (.0038, 0), (0, .009), (-.0038, 0)], 3, True), .003, .001, m=g, plane='yz', n=2)
    for i in ring(4, .062, 45):  # clawed feet that rise to hold the ball
        tube([(.0, 0, .058), (.022, 0, .066), (.031, 0, .085), (.0285, 0, .108), (.0215, 0, .12)], [.0085, .0075, .0055, .004, .0008], g, 12)
        for s in sides():
            tube([(.012, s*.004, .062), (.022, s*.018, .072), (.0225, s*.025, .09), (.017, s*.027, .099)], [.005, .0045, .003, .0006], g, 10)
        ball(.013, (.02, 0, .008), g, s=(1.2, .9, .62), seg=18, rows=10)
        for q in (-1, 0, 1):
            tube([(.026, q*.006, .01), (.036, q*.0095, .008), (.041, q*.0115, .001)], [.0045, .0038, .0008], g, 8)
    for i in ring(4, .0695, 0):
        ball(.0058, (0, 0, .059), 'gem#7a2ad0', s=(.6, 1, .8), seg=16, rows=10)
        torus(.0058, .0011, (.0003, 0, .059), g, axis='x', seg=20, seg2=6)
    ball(.085, (0, 0, .142), 'glass#c9b8f0', seg=24, rows=16)
    for i in range(9):  # curling smoke and a storm of sparks inside
        a, k = i*2.4, rand(.6, 1)
        q = []
        for t in np.linspace(0, 1, 12):
            r = .05*k*math.sin(math.pi*(t*.9+.05))
            q.append((r*math.cos(a+t*4.4), r*math.sin(a+t*4.4), .082+.118*t*k+.01))
        tube(q, [.0008, .0065*k, .009*k, .005*k, .0006], ('glow#a070ff*.7', 'glow#5f8aff*.7', 'glow#d880ff*.6')[i % 3], 8, 2, flat=.55)
    ball(.012, (0, 0, .145), 'glow#f4e8ff*1.2', seg=16, rows=10)
    for i in range(30):
        n = S.rng.normal(size=3)
        n *= rand(.03, .075)/np.linalg.norm(n)
        dot(rand(.0006, .0016), tuple(n+[0, 0, .142]), 'glow#fff0c8*1.2')


@asset('fantasy', 'rune-stones-set', RPG+' match-3', 'magic glyph tablets')
def _():
    G = ([(-.3, -.5), (-.3, .5), (.35, .2), (-.3, 0)], [(-.3, -.5), (.3, .5)], [(-.35, .5), (.35, -.5)], [(-.3, -.5), (0, .5), (.3, -.5)], [(-.3, .5), (.3, 0), (-.3, -.5)], [(-.3, -.5), (-.3, .5), (.3, -.5), (.3, .5)])
    X = ([], [(-.3, .5), (.3, -.5)], [(-.35, 0), (.35, 0)], [(-.18, -.1), (.18, -.1)], [(-.3, -.5), (-.3, .5)], [])
    for i, g in enumerate(G):
        c = ('#58d0ff', '#ff8a3a', '#7af06a', '#c07aff', '#ffd84a', '#ff5a7a')[i]
        with at((i % 3-1)*.092, (i//3-.5)*.108, 0, (0, 0, rand(-14, 14))):
            V, F = ico(4)
            P = np.sign(V)*np.abs(V)**.72*[.036, .044, .0125]
            P[:, :2] *= (1+.07*waves(np.c_[V[:, :2], V[:, 2]*0], 1.7, i+3))[:, None]
            P = P+V*(waves(V, 5, i+20)*.0007)[:, None]
            seg = [(np.array(a)*[.037, .042], np.array(b)*[.037, .042]) for st in (g, X[i]) for a, b in zip(st, st[1:])]
            d = np.min([np.linalg.norm(P[:, :2]-a-np.clip(((P[:, :2]-a) @ (b-a))/((b-a) @ (b-a)), 0, 1)[:, None]*(b-a), axis=1) for a, b in seg], axis=0)
            P[:, 2] -= np.where(V[:, 2] > 0, .0042*(1-step(d, .0018, .0046)), 0)
            for k in range(5):  # knapped edges
                n = np.r_[S.rng.normal(size=2), rand(-.6, .9)]
                n /= np.linalg.norm(n)
                h = (P @ n).max()-.0032
                P -= np.maximum(P @ n-h, 0)[:, None]*n
            emit(P, F, 'stone#77787c', (0, 0, .0125), soft=40)
            for st in (g, X[i]):
                if st:
                    q = np.array(st)*[.037, .042]
                    q = [a+(b-a)*t for a, b in zip(q, q[1:]) for t in np.linspace(0, 1, 6)]
                    q = [(*p, .0128+np.sort(P[np.argsort(np.hypot(*(P[:, :2]-p).T)+9*(P[:, 2] < 0))[:4], 2])[1]) for p in q]
                    tube(q, .0019, f'glow{c}*1.2', 8, 0, flat=.7)
    # the bag they came in
    with at(.02, .125, 0):
        def f(u, v):
            a = u*TAU
            r = np.interp(v, [0, .06, .35, .7, .82, .9, 1], [.002, .034, .05, .036, .0165, .024, .034])*(1+(.02+.11*step(np.array([v]), .55, .95)[0])*math.cos(a*11+v*2))
            return r*math.cos(a)*1.15, r*math.sin(a), np.interp(v, [0, .06, .35, .7, .82, .9, 1], [.002, .001, .02, .056, .072, .08, .09])
        sheet(f, 66, 16, 'cloth#5a3a6b', .0016)
        coil(.0195, .0018, 2.5, .005, (0, 0, .069), 'rope#d8b04a', 26)
        for s in sides():
            tube([(s*.004, -.02, .071), (s*.018, -.034, .06), (s*.02, -.05, .03), (s*.03, -.062, .003)], .0014, 'rope#d8b04a', 7)
            ball(.0042, (s*.03, -.063, .0045), 'gold', seg=12, rows=8)


@asset('fantasy', 'ingredient-shelf-apothecary', ALC, 'jars herbs shop furniture')
def _():
    w = 'walnut'
    for s in sides():
        rbox(.04, .27, 1.52, (s*.5, 0, .05), w, .006, n=1)
        for k in range(3):
            rbox(.01, .05, 1.36, (s*.523, -.085+k*.085, .13), w, .004, n=1)
    slab(np.vstack([[(-.55, .05), (-.55, 0), (-.42, 0)], spline([(-.38, .03), (-.2, .055), (0, .035), (.2, .055), (.38, .03)], 5), [(.42, 0), (.55, 0), (.55, .05), (.55, .09), (-.55, .09)]]), .3, .006, (0, 0, 0), w)
    for i in range(4):
        z = .1+i*.42
        rbox(.965, .25, .028, (0, 0, z), w, .005, n=1)
        slab(np.vstack([[(-.48, .05), (-.48, 0)], spline([(-.4, .004), (-.2, .03), (0, .012), (.2, .03), (.4, .004)], 4), [(.48, 0), (.48, .05)]]), .014, .003, (0, -.126, z-.045 if i else z-.02), w, n=1)
    for k in range(8):
        box(.119, .012, 1.44, (-.42+k*.12, .127, .1), 'pine')
    rbox(1.12, .3, .035, (0, 0, 1.56), w, .012)
    rbox(1.08, .28, .025, (0, 0, 1.535), w, .008, n=1)
    slab(np.vstack([[(-.5, 0), (.5, 0)], spline([(.5, .04), (.3, .05), (.16, .12), (0, .15), (-.16, .12), (-.3, .05), (-.5, .04)], 5)]), .03, .006, (0, -.12, 1.595), w)
    turn([(0, 0), (.034, 0), (.034, .006), (0, .012)], .002, (0, -.136, 1.66), 'brass', 30, rot=(90, 0, 0))
    for i in range(4):
        n = 6 if i < 3 else 5
        for k in range(n):
            x, z = -.4+k*.8/(n-1), .128+i*.42
            q = (i*2+k*3) % 7
            c = pick('#c0452f', '#3f8fd0', '#6fb03a', '#b04fc0', '#e0a030')
            if q == 0:
                flask([(.04, .001), (.047, .008), (.046, .11), (.03, .14), (.024, .155), (.031, .163)], 'liquid'+c, rand(.4, .7), 24, (x, rand(-.03, .03), z), bubbles=3, sm=3)
            elif q == 1:
                lathe(spline([(0, 0), (.042, 0), (.055, .05), (.05, .11), (.036, .14), (.043, .15), (.036, .152), (0, .15)], 4), (x, 0, z), 'ceramic'+pick('#c9b48a', '#7f9aa5', '#a8654a'), 16)
                for zz in (.045, .075):
                    torus(ring_at([(.055, .05), (.0545, .075), (.054, .045)][::-1], zz)+.0006, .0014, (x, 0, z+zz), 'ceramic#3f5a78', seg=18, seg2=6)
                lathe(spline([(.041, .15), (.036, .162), (.012, .168), (.009, .175), (.013, .186), (0, .192)], 3), (x, 0, z), 'walnut', 16)
            elif q == 2:
                xx = x-.06
                for j in range(4):
                    b = rand(.024, .034)
                    h = rand(.18, .25)
                    cc = pick('leather#6b2f2a', 'leather#2f4a3a', 'leather#4a3a6b', 'leather#7a5a2a')
                    with at(xx+b/2, -.02, z, (0, rand(-1, 3) if j == 3 else 0, 0)):
                        rbox(b, .16, h, m=cc, r=.004, n=2)
                        box(b*.8, .15, h-.008, (0, .006, .0045), 'paper~.15', b=0)
                        for f in (.2, .5, .8):
                            box(b*1.04, .006, .005, (0, -.0795, h*f), 'gold' if f != .5 else cc, b=.001)
                    xx += b+.002
            elif q in (3, 4):
                bx, by, bh = .13, .18, .09
                for s in sides():
                    rbox(.01, by, bh, (x+s*bx/2, 0, z), 'oak', .002, n=1)
                    rbox(bx, .01, bh, (x, s*by/2, z), 'oak', .002, n=1)
                box(bx, by, .01, (x, 0, z), 'oak')
                for j in range(15):
                    dot(rand(.012, .02), (x+rand(-.045, .045), -.072+.0105*j, z+bh-.012+rand(0, .014)), pick(*(('food#c88a3a', 'food#d8a050') if q == 3 else ('leaf#a86ab0', 'leaf#8a4a98'))))
            elif q == 5:
                foliage([((x, 0, z+.12), 0)], .062, 60, .06, .026)
                lathe(spline([(0, 0), (.036, 0), (.05, .07), (.054, .085), (.046, .086), (0, .075)], 3), (x, 0, z), 'terracotta', 16)
            else:
                candle((x-.02, 0, z), .022, .13)
                skull((x+.04, -.04, z+.028), .034, (0, 0, 20), 12, False)
    for x in (-.42, -.3, .33, .44):  # herbs drying from the cornice
        with at(x, -.155, 1.53):
            rod((0, .01, .02), (0, 0, -.04), .0014, 'rope', seg=5)
            for k in range(9):
                a = k*2.4
                tube([(0, 0, -.03), (.012*math.cos(a), .012*math.sin(a), -.08), (.022*math.cos(a), .02*math.sin(a), -.15)], .0012, 'leaf#7a7a3a', 4, 2)
            foliage([((0, 0, -.13), 0)], .035, 26, .03, .012, tint=('#5a6a34', '#a89a5a') if x < 0 else ('#6a4a7a', '#b08ac0'), flat=1.5)


# ---- dungeon pieces, on a 2 m grid
def course(w, z, h=.12, d=.5, n=3, m='stone#6f6c66'):
    """Plinth or coping laid in n stones."""
    x = -w/2
    for i in range(n):
        l = w/n+(rand(-.06, .06) if i < n-1 else 0)
        l = w/2-x if i == n-1 else l
        block(l-.012, d, h, (x+l/2, 0, z), m, cell=.2, r=.022, rough=.005, chips=3)
        x += l


def wall_dress():
    """Moss, roots and settled damage that make a wall tile look old."""
    for i in range(16):
        x = rand(-.95, .95)
        moss((rand(.03, .08)), (x, -.235, .125+rand(-.01, .02)), (1.5, .7, .35))
    for i in range(9):
        moss(rand(.03, .06), (rand(-.9, .2), rand(-.2, -.05), 2.62), (1.5, 1.2, .3))
    for x, z, l in ((-.72, 2.5, .95), (-.55, 2.5, .6), (-.84, 2.5, .5), (-.64, 2.5, 1.2), (-.42, 2.5, .35), (.62, 2.5, .3), (.74, 2.5, .5)):
        q = [(x, -.235, z+.03)]
        for k in range(6):
            q.append((q[-1][0]+rand(-.05, .05), -.232-rand(0, .015), q[-1][2]-l/6))
        tube(q, [.007, .005, .002], 'leaf#5a6a2a', 5, 2)
        for p in q[1:]:
            for s in sides():
                for _ in range(2):
                    o = np.array([rand(-.035, .035), rand(-.012, .0), rand(-.04, .04)])
                    leaf(rand(.05, .09), rand(.045, .07), tuple(np.array(p)+o), 'leaf', (0, rand(20, 62), -90+s*rand(5, 85)), n=4, shape=.32, tint=pick(('#2c4a1a', '#6f9440'), ('#3c5f22', '#90ac50'), ('#4c5a1c', '#a8a848')))


@asset('fantasy', 'dungeon-wall-straight', DUN, 'modular tile stone 2m')
def _():
    masonry(2, 2.5)
    course(2, 0)
    course(2, 2.5)
    wall_dress()


@asset('fantasy', 'dungeon-wall-torch', DUN, 'modular tile stone light 2m')
def _():
    masonry(2, 2.5)
    course(2, 0)
    course(2, 2.5)
    with at(0, -.235, 1.5):
        slab(spline([(0, -.2), (.045, -.13), (.07, 0), (.05, .12), (.075, .17), (0, .22), (-.075, .17), (-.05, .12), (-.07, 0), (-.045, -.13)], 4, True), .025, .008, m='blackiron')
        rivets([(0, -.013, z) for z in (-.14, .165)], .013, 'blackiron')
        tube([(0, 0, -.09), (0, -.1, -.1), (0, -.17, -.05), (0, -.18, .02)], [.014, .013, .011, .01], 'blackiron', 10)
        a = np.linspace(0, 6.5, 22)
        tube([(0, -.075+(.036-.0045*t)*math.cos(t+1.4), -.012+(.036-.0045*t)*math.sin(t+1.4)) for t in a], .0055, 'blackiron', 8, 2)
        turn([(.026, 0), (.03, .01), (.05, .05), (.055, .07), (.05, .075), (.043, .052), (.026, .016), (.026, 0)], .003, (0, -.18, .03), 'blackiron', 20)
        for i in range(5):
            a = i*TAU/5
            tube([(.05*math.cos(a), -.18+.05*math.sin(a), .1), (.066*math.cos(a), -.18+.066*math.sin(a), .14), (.058*math.cos(a), -.18+.058*math.sin(a), .175)], [.007, .006, .003], 'blackiron', 8)
        tube([(0, -.18, -.22), (.002, -.18, -.02), (0, -.18, .18)], [.02, .024, .032], 'walnut', 14)
        torus(.0225, .005, (0, -.18, -.2), 'blackiron', seg=18, seg2=7)
        coil(.042, .011, 5, .085, (0, -.18, .13), 'canvas#4a3624', 16, 8, R2=.036)
        flame(.3, .07, (0, -.18, .2), 7)
        for i in range(9):
            dot(rand(.003, .006), (rand(-.06, .06), -.18+rand(-.05, .05), rand(.38, .62)), 'glow#ffb040*1.2', sub=0)
    wall_dress()


@asset('fantasy', 'dungeon-corner-pillar', DUN, 'modular column stone')
def _():
    d = 'stone#6f6c66'
    block(.74, .74, .17, m=d, cell=.12, r=.02, chips=5)
    block(.64, .64, .1, (0, 0, .165), 'stone', cell=.12, r=.015, chips=3)
    lathe(rounded([(0, 0), (.31, 0), (.325, .035), (.31, .07), (.275, .08), (.27, .11), (.285, .125), (.275, .15), (.25, .155), (0, .155)], .012, 2), (0, 0, .262), 'stone', 32)
    for i in range(4):  # clustered drums
        z = .41+i*.42
        lathe(rounded([(0, 0), (.232, 0), (.24, .012), (.24, .402), (.232, .414), (0, .414)], .005, 1), (0, 0, z), sl(), 48, flute=(8, .075), soft=40)
        if i:
            torus(.222, .008, (0, 0, z-.003), 'stone#56534e', seg=11, seg2=6)
    for z in (1.18, 1.3):
        pipe(.262, .22, .035, (0, 0, z), 'blackiron', 24)
    slab(rrect(.09, .16, .02), .03, .006, (0, -.255, 1.24), 'blackiron')
    torus(.055, .011, (0, -.29, 1.21), 'blackiron', (12, 0, 0), axis='y', seg=24, seg2=8)
    chain((0, -.3, 1.15), (0, -.3, .7), .07, .008, 'blackiron')
    torus(.045, .012, (0, -.3, .65), 'blackiron', (0, 25, 0), axis='y', seg=22, seg2=8)
    lathe(rounded([(0, 0), (.25, 0), (.265, .02), (.25, .045), (.245, .07), (.28, .13), (.32, .165), (0, .165)], .01, 2), (0, 0, 2.09), 'stone', 32)
    for i in ring(4, .25, 45):  # carved leaves under the slab
        sheet(lambda u, v: (.02+.11*u**1.6, (v-.5)*.17*(1-u**2*.55), .015+.15*u-.05*max(0, u-.75)*4*(u-.75)*4), 8, 6, 'stone#a39e92', .025, (0, 0, 2.08))
    block(.62, .62, .09, (0, 0, 2.245), 'stone', cell=.12, r=.015, chips=3)
    block(.7, .7, .165, (0, 0, 2.33), d, cell=.12, r=.02, chips=5)
    for i in range(18):
        a = rand(0, TAU)
        moss(rand(.02, .05), (.33*math.cos(a), .33*math.sin(a), .175 if i % 2 else .02), (1.3, 1.3, .3))


@asset('fantasy', 'dungeon-floor-flagstones', DUN, 'modular tile ground 2m')
def _():
    box(2, 2, .09, m='soil#3f3a34', b=0)
    T = ((-.5, -.5, 1, 1), (.25, -.75, .5, .5), (.75, -.75, .5, .5), (.5, -.25, 1, .5), (-.75, .25, .5, .5), (-.25, .25, .5, .5), (.35, .5, .7, 1), (-.5, .75, 1, .5), (.85, .25, .3, .5), (.85, .75, .3, .5))
    for x, y, w, d in T:
        block(w-.03, d-.03, .1+rand(0, .015), (x, y, .035), 'stone'+pick('#8d8a83', '#7f7c76', '#98948b', '#77736c'), (rand(-.7, .7), rand(-.7, .7), 0), cell=.085, r=.02, rough=.007, chips=5)
    # one slab has split, with rubble and weeds in the joint
    for p in ([(-.95, -.2), (-.7, -.34), (-.55, -.3), (-.38, -.5), (-.1, -.62), (-.02, -.6)], [(-.55, -.3), (-.42, -.12), (-.3, -.03)], [(.2, .2), (.33, .35), (.3, .55), (.5, .7)]):
        tube([(x, y, .143) for x, y in p], [.003, .009, .007, .002], 'stone#38352f', 6, 3, flat=.6)
    for i in range(14):
        rock(rand(.02, .05), rand(.02, .05), rand(.012, .03), (rand(-.6, .1), rand(-.7, -.1), .138), sl(), sub=1)
    joints = [(0, rand(-1, 1)) for _ in range(7)]+[(rand(-1, 1), 0) for _ in range(9)]+[(-.5, rand(.05, .5)) for _ in range(3)]+[(rand(-1, 0), .5) for _ in range(5)]+[(.7, rand(0, 1)) for _ in range(5)]
    for x, y in joints:
        x, y = np.clip(x, -.94, .94), np.clip(y, -.94, .94)
        moss(rand(.03, .06), (x, y, .118), (1.2, 1.2, .35))
    with at(.25, -.75, .146):  # iron drain let into one slab
        extr(rrect(.27, .27, .03, 4), .016, m='blackiron', plane='xy', holes=[rrect(.205, .205, .012, 3)], b=.004)
        box(.2, .2, .004, (0, 0, .001), 'black', b=0)
        for k in range(5):
            box(.012, .21, .01, (-.08+k*.04, 0, .003), 'blackiron', b=.003)
        rivets([(p*.118, q*.118, .016) for p in sides() for q in sides()], .009, 'blackiron', (0, 0, 0))
    torus(.05, .009, (.48, .52, .158), 'blackiron', (78, 0, 30), axis='z', seg=22, seg2=8)
    dot(.018, (.48, .55, .145), 'blackiron', (1, 1, .7), 2)
    for x, y in ((0, -.45), (-.5, .3), (.7, .72), (.02, .03), (.5, -.02), (-.98, .5), (-.02, .8)):
        tuft(18, .12, .009, .02, at_=(x, y, .11), lean=.6)


@asset('fantasy', 'dungeon-door-ironbound', DUN+' escape-room-and-hidden-object', 'modular gate wood 2m')
def _():
    masonry(2, 2.5, skip=lambda x, z, a, b: (a < .72 and b > -.72) and z < 2.0 or abs(x) < .62)
    for s in sides():  # fill the courses the arch cuts
        for r in range(6):
            block(.28, .44, .394, (s*.855, 0, r*.4167+.012), sl(), cell=.17, r=.018, chips=2)
    for r in range(3):
        for s in sides():
            block(.36, .38, .14, (s*.19, 0, 2.35), sl(), cell=.2, r=.015, chips=2) if not r else None
    for s in sides():
        block(.3, .38, .3, (s*.5, 0, 2.2), sl(), cell=.2, r=.015, chips=2)
        for k in range(4):
            block(.24+.05*(k % 2), .5, .43, (s*(.625+.025*(k % 2)), 0, k*.44), 'stone#a39e92', cell=.13, r=.025, chips=3)
    for i in range(9):
        a = 180*(i+.5)/9
        with at(0, 0, 1.76, (0, 90-a, 0)):
            key = i == 4
            block(.212, .5+.06*key, .23+.07*key, (0, 0, .515), 'stone#a39e92', cell=.11, r=.018, chips=2)
    course(2, 2.5)
    slab(rrect(1.1, .5, .02), .05, .01, (0, 0, .0), 'stone#7b7872', 'xy')
    with node('door', -.52, 0, .05):
        for i in range(5):
            x0, x1 = i*.208, (i+1)*.208
            top = lambda x: 1.71+math.sqrt(max(0, .52**2-(x-.52)**2))
            xs = np.linspace(x0+.003, x1-.003, 6)
            extr([(x0+.003, 0), (x1-.003, 0)]+[(x, top(x)) for x in xs[::-1]], .085+rand(-.004, .004), m='walnut', b=.009, grain='z')
        for z in (.3, .95, 1.55):  # strap hinges with split curls
            for f in sides():
                extr(rounded([(-.01, -.042), (.7, -.034), (.8, -.06), (.9, -.085), (.86, -.045), (.93, 0), (.86, .045), (.9, .085), (.8, .06), (.7, .034), (-.01, .042)], .012, 2, True), .014, (0, f*.049, z), 'blackiron', b=.004)
            rivets([(.07+i*.145, -.0565, z) for i in range(5)], .017, 'blackiron')
            cyl(.03, .12, (-.012, -.045, z-.06), 'blackiron', seg=16)
        tube([(.02, 0, .02), (.02, 0, 1.70)]+[(.52-.5*math.cos(a), 0, 1.71+.5*math.sin(a)) for a in np.linspace(.12, math.pi-.12, 12)]+[(1.02, 0, 1.7), (1.02, 0, .02)], .022, 'blackiron', 6, 0, flat=2.4)
        slab(rounded([(-.055, -.12), (.055, -.12), (.055, .1), (0, .14), (-.055, .1)], .015, 3, True), .022, .006, (.88, -.052, 1.18), 'iron')
        torus(.07, .013, (.88, -.088, 1.16), 'iron', (10, 0, 0), axis='y', seg=26, seg2=9)
        dot(.024, (.88, -.075, 1.232), 'iron', sub=2)
        slab(rounded([(-.03, -.045), (.03, -.045), (.03, .045), (-.03, .045)], .008, 2, True), .012, .003, (.88, -.05, .82), 'iron')
        box(.008, .01, .028, (.88, -.056, .805), 'black'); cyl(.008, .01, (.88, -.056, .835), 'black', axis='y', seg=12)
        with at(.52, 0, 1.86):  # barred spy hatch
            slab(rrect(.26, .2, .02), .115, .008, m='blackiron', holes=[rrect(.19, .13, .01)])
            box(.2, .09, .14, (0, 0, 0), 'black', c=True)
            for i in range(3):
                rod((-.055+i*.055, -.052, -.07), (-.055+i*.055, -.052, .07), .008, 'iron')
    for i in range(12):
        moss(rand(.025, .06), (pick(-1, 1)*rand(.55, .95), -.24, rand(0, .04)), (1.4, .8, .4))


@asset('fantasy', 'dungeon-portcullis-gate', DUN+' base-building-rts', 'modular iron bars 2m')
def _():
    for s in sides():
        for k in range(5):
            for q in ((-.145, .145) if k % 2 else (0,)):
                block(.27, .5 if q == 0 else .235, .408, (s*.865, q*.9, k*.416), sl() if k % 2 else 'stone#a39e92', cell=.12, r=.022, chips=4)
        box(.05, .16, 2.05, (s*.725, 0, 0), 'stone#56534e')
    for i in range(5):
        block(.392, .48+.04*(i == 2), .42+.05*(i == 2), (-.8+i*.4, 0, 2.08), 'stone#a39e92', cell=.12, r=.02, chips=3)
    for s in sides():  # guide wheels and hoist chains
        cyl(.075, .05, (s*.45, -.27, 2.36), 'blackiron', axis='y', seg=20)
        cyl(.03, .09, (s*.45, -.28, 2.36), 'iron', axis='y', seg=14)
        chain((s*.45, -.32, 2.3), (s*.45, -.07, 2.05), .07, .009, 'iron')
    with node('portcullis', 0, 0, .25):
        for i in range(7):
            x = -.66+i*.22
            box(.044, .044, 1.95, (x, 0, 0), 'blackiron', b=.006)
            lathe([(0, -.17), (.012, -.12), (.034, -.02), (.034, .012), (0, .013)], (x, 0, 0), 'steel', 4, (0, 0, 45), soft=20)
        for i in range(5):
            z = .1+i*.42
            for f in sides():
                box(1.44, .016, .056, (0, f*.03, z), 'blackiron', b=.004)
            for k in range(7):
                bolt((-.66+k*.22, -.038, z+.028), .013, 'iron', kind='round')
    for i in range(12):
        moss(rand(.025, .06), (pick(-1, 1)*rand(.75, .95), -.245, rand(0, .05)), (1.3, .8, .4))


@asset('fantasy', 'dungeon-stairs-stone', DUN, 'modular steps 2m')
def _():
    for i in range(8):
        cut = [-.95, -.95+rand(.5, .72), .3+rand(-.1, .16), .95]
        for a, b in zip(cut, cut[1:]):
            c, w = (a+b)/2, b-a-.012
            block(w, .3, .17, (c, -.86+i*.25, .16*i-.006), sl(), (rand(-.6, .6), 0, 0), cell=.1, r=.022, rough=.007, chips=4)
        if i:
            box(1.88, .25*(8-i), .15, (0, -1+.25*i+.125*(8-i), .16*(i-1)), 'stone#6f6c66', b=0)
    for s in sides():
        for k in range(5):
            y = -.8+k*.4
            block(.23, .398, .2+.256*k+.14, (s*1.08, y, 0), sl(), cell=.17, r=.02, chips=2)
        for k in range(4):  # coping
            y0, y1 = -.98+k*.49, -.98+(k+1)*.49
            q = math.degrees(math.atan2(.64, 1))
            with at(s*1.08, (y0+y1)/2, .42+(y0+y1+1.96)/2*.64-.02, (q, 0, 0)):
                block(.29, .575, .11, (0, 0, 0), 'stone#a39e92', cell=.13, r=.022, chips=3)
        block(.33, .33, .62, (s*1.08, -1.1, 0), 'stone#a39e92', cell=.12, r=.025, chips=4)
        block(.39, .39, .08, (s*1.08, -1.1, .62), 'stone#8d8a83', cell=.12, r=.02, chips=3)
        lathe(rounded([(0, 0), (.09, 0), (.1, .02), (.07, .04), (.12, .09), (.13, .15), (.1, .22), (0, .26)], .012, 3), (s*1.08, -1.1, .7), 'stone#a39e92', 22)
    for i in range(26):
        k = int(rand(0, 8))
        moss(rand(.025, .05), (pick(-1, 1)*rand(.6, .94), -.98+k*.25+.24, .16*(k+1)-.01), (1.4, .9, .4))
    for i in range(10):
        k = int(rand(0, 8))
        rock(rand(.03, .06), rand(.03, .05), rand(.02, .04), (rand(-.8, .8), -.9+k*.25, .16*(k+1)-.005), sl(), sub=1)


@asset('fantasy', 'sarcophagus-carved', DUN+' survival-horror', 'tomb coffin crypt')
def _():
    a, b, d = 'stone~.4#a39e92', 'stone~.4', 'stone~.4#6f6c66'
    block(1.14, 2.34, .13, m=d, cell=.16, r=.025, chips=6)
    box(1.02, 2.2, .06, (0, 0, .13), b, b=.02)
    box(.86, 2.04, .62, (0, 0, .19), b, b=.01)
    for s in sides():
        for i in range(4):  # arcade of niches with small mourners
            y = -.765+i*.51
            with at(s*.43, y, .23, (0, 0, s*90)):
                o = np.vstack([[(-.21, 0), (.21, 0), (.21, .28)], arc(.3, 45, 90, 6, -.09, .28)*[1, 1], arc(.3, 90, 135, 6, .09, .28), [(-.21, .28)]])
                h = np.array(o)*[.8, .84]+[0, .025]
                extr([(-.25, -.02), (.25, -.02), (.25, .54), (-.25, .54)], .045, m=a, holes=[h], b=.008)
                lathe([(0, 0), (.075, 0), (.06, .1), (.05, .22), (.062, .27), (.04, .3), (0, .3)], (0, .0, .035), a, 16, flute=(5, .07))
                dot(.034, (0, -.01, .365), a)
                tube([(-.045, 0, .285), (-.035, -.045, .22), (0, -.06, .255)], .015, a, 8)
                tube([(.045, 0, .285), (.035, -.045, .22), (0, -.06, .255)], .015, a, 8)
        for i in range(5):
            y = -1.02+i*.51
            lathe([(0, 0), (.045, 0), (.045, .03), (.028, .05), (.028, .47), (.045, .5), (.045, .54), (0, .54)], (s*.455, y, .22), a, 11, soft=60)
    with at(0, -1.02, .2):  # shield on the foot end
        slab(mirror2(spline([(0, .06), (.1, .14), (.15, .3), (.15, .46)], 4)), .05, .015, (0, -.02, 0), a)
        slab(rrect(.03, .36, .006, 2, 0, .28), .02, .005, (0, -.05, 0), b)
        slab(rrect(.24, .03, .006, 2, 0, .34), .02, .005, (0, -.05, 0), b)
    with node('lid', 0, 0, .81, (0, 0, 4)):
        block(1.04, 2.22, .1, m=a, cell=.15, r=.03, chips=5)
        box(.86, 2.02, .05, (0, 0, .095), b, b=.015)
        c = '#a39e92'
        rbox(.42, .3, .12, (0, .78, .14), a, .04, .05)
        for s in sides():
            for y in sides():
                dot(.03, (s*.21, .78+y*.14, .19), a, sub=2)
        P = [((0, .79, .33), None, (.1, .125, .105), 0, c), ((0, .74, .385), None, (.018, .035, .028), 0, c), ((0, .7, .33), (0, .62, .3), .06, .07, c),
             ((-.13, .56, .28), (.13, .56, .28), .085, .085, c), ((0, .5, .27), (0, .12, .25), .165, .135, c), ((0, .1, .24), (0, -.8, .2), .15, .13, c)]
        for s in sides():
            P += [((s*.2, .54, .27), (s*.225, .24, .26), .06, .05, c), ((s*.225, .24, .27), (s*.05, .16, .385), .046, .036, c), ((s*.085, -.05, .27), (s*.075, -.78, .26), .085, .06, c),
                  ((s*.07, -.8, .25), (s*.09, -.9, .33), .05, .035, c), ((s*.105, .84, .3), (s*.1, .62, .27), .035, .03, c)]
        C = [((s*.037, .705, .395), None, (.024, .03, .016)) for s in sides()]+[((0, .655, .365), None, (.03, .006, .02))]
        sdf(P, .024, 78, 'stone~.4', cuts=C)
        for s in sides():  # closed lids, brows and moustache
            dot(.017, (s*.037, .706, .386), a, (1.1, .7, .6), 2)
            tube([(s*.012, .748, .412), (s*.04, .752, .405), (s*.066, .735, .385)], [.004, .008, .003], a, 7, 4)
            tube([(0, .69, .412), (s*.03, .676, .4), (s*.05, .65, .37)], [.007, .008, .003], a, 7, 4)
            for y in sides():
                tube([(s*.21, .78+y*.14, .19), (s*.25, .78+y*.18, .165)], [.012, .024], a, 9, 2)
        for i in range(7):  # folds of the robe
            x = (i-3)*.042
            tube([(x, .05, .385-abs(x)*.5), (x*1.2, -.4, .345-abs(x)*.6), (x*1.45, -.8, .3-abs(x)*.6)], [.008, .014, .017], a, 8)
        extr([(-.032, .3), (.032, .3), (.026, -.7), (0, -.8), (-.026, -.7)], .03, (0, 0, .405), b, 'xy', b=.009)
        for s in sides():
            tube([(s*.0, .3, .425), (s*.1, .28, .42), (s*.13, .25, .41)], [.02, .017, .013], b, 10)
        tube([(0, .3, .425), (0, .42, .435)], .017, a, 10)
        dot(.027, (0, .445, .438), b, sub=2)
        torus(.103, .013, (0, .825, .335), a, (78, 0, 0), seg=26, seg2=8)
        for i in range(7):
            q = math.radians(-60+i*20)
            slab(rounded([(-.012, 0), (.012, 0), (.016, .03), (0, .042), (-.016, .03)], .004, 2, True), .014, .004, (.105*math.sin(q), .84, .335+.105*math.cos(q)), a, rot=(0, math.degrees(q), 0), n=1)
        for i in range(24):  # letters cut round the edge of the lid
            y = -.95+i*.083
            for s in sides():
                box(.012, rand(.02, .05), .008, (s*.475, y, .098), 'stone#56534e')
    for i in range(14):
        moss(rand(.03, .06), (pick(-1, 1)*rand(.45, .56), rand(-1.1, 1.1), .125), (1, 1.4, .35))
    with at(.72, -.75, 0):
        candle((0, 0, 0), .035, .16)
        candle((.09, .06, 0), .03, .09)


@asset('fantasy', 'spike-trap-floor', DUN+' puzzle-platformer', 'modular hazard tile 2m')
def _():
    X = (-.6, -.2, .2, .6)
    box(1.8, 1.8, .03, (0, 0, .005), 'black', b=0)
    for x in X:  # sixteen worn plates, each with its own iron-lined hole
        for y in X:
            extr(rrect(.388, .388, .025, 3), .095, (x, y, .025), sl(), 'xy', holes=[circ(.092, 20)], b=.012)
            pipe(.105, .08, .012, (x, y, .117), 'rust', 11)
    for s in sides():
        for k in range(4):
            block(.49, .2, .125, (-.75+k*.5, s*.9, 0), 'stone#6f6c66', cell=.1, r=.02, chips=3)
            block(.2, .39, .125, (s*.9, -.6+k*.4, 0), 'stone#6f6c66', cell=.1, r=.02, chips=3)
    with node('spikes', 0, 0, 0):
        for x in X:
            for y in X:
                h = rand(.5, .56)
                lathe([(.052, .04), (.052, .15), (.044, .17), (.04, .2), (.024, .4), (0, h)], (x, y, 0), 'steel', 8, soft=20)
                torus(.052, .006, (x, y, .15), 'blackiron', seg=11, seg2=6)
                r = lambda z: float(np.interp(z, [.2, .4, .55], [.04, .024, .003]))
                if (x*7+y*3) % 1 < .55:
                    for k in range(4):
                        a, z = rand(0, TAU), rand(.28, .42)
                        tube([(r(z+.06)*math.cos(a), r(z+.06)*math.sin(a), z+.06), (r(z)*math.cos(a), r(z)*math.sin(a), z), (r(z-.05)*math.cos(a), r(z-.05)*math.sin(a), z-.05)], [.002, .006, .004], 'gloss#5a0c0a', 6, 2, at_=(x, y, 0))
    skull((.42, -.4, .175), .1, (20, 10, 25), 22)
    for x, y, a in ((-.42, .02, 30), (.05, .4, 100), (-.35, -.42, 70)):
        with at(x, y, .14, (0, 0, a)):
            bone(.3)


def bone(L, r=.013, m='bone', res=0):
    """Long bone lying along X, centred."""
    tube([(-L*.5, 0, 0), (-L*.38, 0, .002), (0, .004, .004), (L*.38, 0, .002), (L*.5, 0, 0)], [r*1.7, r*1.1, r*.85, r*1.1, r*1.6], m, 10, 3)
    for s in sides():
        for t in sides():
            dot(r*1.35, (s*L*.505, t*r*.95, 0), m, (1.1, 1, 1))


@asset('fantasy', 'skull-pile-bones', DUN+' survival-horror', 'remains decor')
def _():
    for x, y, z, r, q in ((0, -.13, .115, .1, (0, 0, 8)), (-.25, .02, .115, .095, (0, 12, -28)), (.24, .04, .115, .1, (0, -8, 30)), (0, .16, .11, .1, (0, 0, 160)), (.03, -.01, .275, .1, (-6, 6, -14)), (-.2, -.28, .09, .085, (18, 0, -40))):
        skull((x, y, z), r, q, 21, jaw=z > .2 or x == 0)
    for i in range(13):
        with at(rand(-.38, .38), rand(-.32, .3), rand(.02, .07), (0, rand(-12, 12), rand(0, 360))):
            bone(rand(.2, .32), rand(.01, .014))
    with at(.33, -.24, .015, (0, 0, 30)):  # rib cage half sunk in the pile
        tube([(0, -.16, .03), (0, 0, .05), (0, .16, .03)], .014, 'bone', 10)
        for i in range(9):
            dot(.02, (0, -.15+i*.0375, .055), 'bone', (1.1, .6, 1), 1)
        for i in range(6):
            for s in sides():
                k = .1-.007*abs(i-2)
                tube([(0, -.12+i*.048, .055), (s*k, -.12+i*.05, .07), (s*k*1.25, -.13+i*.05, .02), (s*k*.9, -.14+i*.05, -.01)], [.007, .008, .006, .004], 'bone', 7, 4)
    for i in range(24):
        rock(rand(.01, .03), rand(.01, .03), rand(.008, .02), (rand(-.45, .45), rand(-.4, .36), 0), pick('bone#c9bd9f', 'stone', 'bone'), sub=1)
    with at(-.36, -.2, .02, (0, 84, 15)):  # a rusted dagger
        blade([(.018, 0), (.015, .12), (0, .2)], .006, 'rust')
        box(.09, .016, .012, (0, 0, -.012), 'rust')
        grip(.01, .08, (0, 0, -.09), 'leather#3f2817', 6)
        dot(.014, (0, 0, -.1), 'rust')
    candle((.12, -.3, 0), .022, .06)
