"""Batch 1: play and military."""
from batch_01_kit import *  # noqa: F401,F403
from families import text


# ---- sports, toys and arcade
@asset('play', 'football-classic', 'football-soccer team-sports-sim car-soccer', 'ball soccer sport')
def _():
    V, F = ico(0)
    P = np.unique(np.round([V[i]*2/3+V[j]/3 for f in F for i in f for j in f if i != j], 6), axis=0)
    P /= np.linalg.norm(P, axis=1)[:, None]
    ball(.1078, m='rubber', seg=36, rows=24)

    def panel(n, k, c):
        near = P[np.argsort(-(P @ n))[:k]]
        u = near[0]-n*(near[0] @ n)
        u /= np.linalg.norm(u)
        v = np.cross(n, u)
        q = near[np.argsort(np.arctan2(near @ v, near @ u))]
        c0 = q.mean(0)
        e = np.vstack([q[i]+(q[(i+1) % k]-q[i])*t for i in range(k) for t in (0, .33, .67)])
        R = []
        for f, r in ((.975, .1072), (.965, .1094), (.9, .11), (.6, .11), (.3, .11)):
            w = c0+(e-c0)*f
            R.append(w/np.linalg.norm(w, axis=1)[:, None]*r)
        loft(R, c, soft=70)
    for v in V:
        panel(v, 5, 'gloss#17181b')
    for f in F:
        n = V[f].mean(0)
        panel(n/np.linalg.norm(n), 6, 'gloss#f1f1ee')


@asset('play', 'basketball-hoop-stand', 'basketball team-sports-sim', 'court sport')
def _():
    o, g = 'enamel#e2561f', 'enamel#30343a'
    box(.9, 1.3, .22, (0, .9, 0), 'black', b=.05)
    for s in sides():
        cyl(.06, .05, (s*.35, .28, .06), 'rubber', axis='x')
    tube([(0, .9, .2), (0, .8, 1.6), (0, .7, 2.7), (0, .16, 3.3)], .06, g, 12)
    rod((0, .75, 2.4), (0, .12, 3.0), .03, g)
    box(1.8, .04, 1.1, (0, .08, 2.85), 'glass#dcecf2')
    for s in sides():
        box(.05, .06, 1.16, (s*.9, .08, 2.82), 'white')
        box(.04, .05, .42, (s*.29, .066, 3.02), 'paint#d8452b')
        box(.62, .052, .04, (0, .066, 3.02 if s < 0 else 3.42), 'paint#d8452b')
        box(1.84, .064, .05, (0, .08, 2.82 if s < 0 else 3.93), 'white')
    torus(.228, .011, (0, -.22, 3.05), o, seg=36, seg2=8)
    box(.16, .12, .03, (0, .03, 3.03), o)
    for i in range(12):
        for s in sides():
            tube([(.225*(1-.075*j)*math.cos((i+s*j*.5)*TAU/12), -.22+.225*(1-.075*j)*math.sin((i+s*j*.5)*TAU/12), 3.04-.08*j) for j in range(6)], .004, 'rope#f2efe8', 4, 0)


@asset('play', 'tennis-racket', 'tennis-and-racket-sports', 'sport equipment')
def _():
    c = 'gloss#c4302a'
    with at(0, 0, .5):
        tube([(.125*math.cos(t), 0, .165*math.sin(t)) for t in np.linspace(0, TAU, 40, endpoint=False)], .0095, c, 8, 0, True, flat=1.25)
        for i in range(-7, 8):
            x = i*.0155
            h = .165*math.sqrt(1-(x/.125)**2)
            rod((x, .001*(-1)**i, -h), (x, -.001*(-1)**i, h), .0008, 'white', seg=4)
        for i in range(-9, 10):
            z = i*.0168
            w = .125*math.sqrt(1-(z/.165)**2)
            rod((-w, 0, z), (w, 0, z), .0008, 'white', seg=4)
    for s in sides():
        tube([(s*.055, 0, .356), (s*.03, 0, .3), (s*.012, 0, .24)], .0088, c, 8, 4)
    cyl(.0145, .06, (0, 0, .19), 'gloss#1c1c20', seg=8)
    grip(.0165, .19, (0, 0, .015), 'leather#26262a', 12)
    cyl(.0185, .016, m='black', seg=8)
    ball(.033, (.16, -.05, .033), 'fur#cfe04a', seg=20, rows=14)
    a = np.linspace(0, TAU, 40, endpoint=False)
    q = np.c_[np.cos(a)+.35*np.cos(3*a), np.sin(a)-.35*np.sin(3*a), 1.0*np.sin(2*a)]
    tube(q/np.linalg.norm(q, axis=1)[:, None]*.0332, .0011, 'white', 4, 0, True, at_=(.16, -.05, .033))


@asset('play', 'arcade-cabinet-retro', 'classic-arcade-shooter pinball party-minigames', 'machine game')
def _():
    o = np.array([(.36, 0), (.36, 1.72), (.3, 1.78), (-.22, 1.78), (-.3, 1.72), (-.3, 1.5), (-.12, 1.42), (-.03, .98), (-.34, .84), (-.36, .74), (-.24, .66), (-.24, 0)])
    for s in sides():
        extr(o, .025, (s*.33, 0, 0), 'gloss#23306b', 'yz')
        extr([(.3, .2), (.3, .9), (-.0, .5), (-.18, .2)], .004, (s*.3445, 0, 0), 'gloss#f0547a', 'yz', b=0)
        extr([(.3, 1.0), (.3, 1.6), (.02, 1.6), (.12, 1.1)], .004, (s*.3445, 0, 0), 'gloss#3fd2d8', 'yz', b=0)
    box(.63, .56, .7, (0, .07, .02), 'black')
    box(.63, .3, 1.7, (0, .2, .04), 'black')
    with at(0, -.17, .81, (24, 0, 0)):
        box(.63, .36, .03, m='gloss#17181c')
        cyl(.012, .07, (-.18, 0, .03), 'steel')
        ball(.022, (-.18, 0, .105), 'gloss#e23a3a', seg=14)
        cyl(.03, .006, (-.18, 0, .03), 'black')
        for i in range(6):
            cyl(.017, .016, (.02+(i % 3)*.07, .035-(i//3)*.07, .03), ('gloss#f0c030', 'gloss#3a8ae2', 'gloss#e23a3a')[i % 3], seg=16)
    with at(0, .02, .98, (12, 0, 0)):
        box(.63, .04, .46, m='black')
        box(.48, .012, .36, (0, -.022, .05), 'screen#24306a')
        for i in range(5):
            for j in range(3):
                box(.03, .006, .022, (-.14+i*.07, -.03, .28+j*.035), ('glow#ff5a7a', 'glow#5affb0', 'glow#ffd84a')[j], b=0)
        box(.05, .006, .02, (.03, -.03, .09), 'glow#7fe0ff', b=0)
    box(.62, .08, .2, (0, -.25, 1.53), 'glow#ffb23a')
    for i in range(6):
        box(.055, .02, .09, (-.2+i*.08, -.29, 1.585), 'gloss#d8324e')
    box(.63, .5, .03, (0, .03, 1.745), 'gloss#23306b')
    box(.26, .02, .3, (0, -.215, .22), 'darksteel')
    for x in sides():
        box(.05, .012, .07, (x*.06, -.228, .4), 'glow#ff4030')


@asset('play', 'chess-knight-black', 'digital-board-game turn-based-wargame logic-puzzle', 'piece board')
def _():
    m = 'gloss#2c2726'
    lathe([(0, 0), (.019, 0), (.0195, .003), (.0185, .007), (.0155, .009), (.0165, .012), (.0135, .016), (.012, .02), (.0125, .022), (0, .022)], m=m, seg=36)
    o = spline([(-.0095, 0), (.0105, 0), (.0115, .009), (.0095, .02), (.004, .031), (.0015, .0365), (-.0005, .031), (-.0055, .028), (-.0125, .0205), (-.0145, .016), (-.012, .0128),
                (-.0072, .0145), (-.0035, .0142), (-.0075, .0085)], 4, True)
    with at(0, 0, .021, (90, 0, 0)):
        loft([np.c_[inset(o, d), np.full(len(o), z)] for z, d in ((-.0058, .0026), (-.0048, .001), (-.002, 0), (.002, 0), (.0048, .001), (.0058, .0026))], m, soft=60, caps=False)
        for z in sides():
            extr(inset(o, .0026), .0006, (0, 0, z*.0058-.0003), m, 'xy', b=0)
            ball(.0011, (-.0048, .0225, z*.0058), 'gloss#8a8078', seg=8, rows=6)
        for i in range(6):
            t = i/5
            box(.0045, .0016, .0095, (.0112-.0075*t**1.8, .008+.021*t, 0), m, (0, 0, 30), c=True)


@asset('play', 'skateboard-street', 'skate-and-extreme-sports', 'sport ride')
def _():
    def deck(u, v, o=0., k_=1.):
        y = -.4+.8*u
        k = max(0, abs(y)-.28)
        w = (.1*math.sqrt(max(0, 1-(max(0, abs(y)-.3)/.1)**2))+.0005)*k_
        x = (v*2-1)*w
        return x, y*(.6+.4*(k_ if k_ > .9 else 1)), .105+k*.42+.006*(x/.1)**2+o
    sheet(deck, 32, 8, 'wood#d2a062', .009)
    sheet(lambda u, v: deck(u, v, .0052, .985), 32, 8, 'rubber#26262a', .0015)
    sheet(lambda u, v: deck(.32+.36*u, v, -.0052, .8), 16, 6, 'gloss#e2452f', .0015)
    for k in sides():
        with at(0, k*.21, 0):
            box(.055, .08, .012, (0, 0, .088), 'black')
            hull([(-.03, -.02, .088), (.03, -.02, .088), (.03, .025, .088), (-.03, .025, .088), (-.05, -.008, .035), (.05, -.008, .035), (.05, .01, .035), (-.05, .01, .035)], 'steel', soft=30)
            cyl(.004, .21, (0, 0, .03), 'steel', axis='x', seg=8)
            studs([(x*.018, y*.028, .1115) for x in sides() for y in sides()], .0035, 'steel')
        for s in sides():
            with node(f"wheel_{'f' if k < 0 else 'b'}{'l' if s > 0 else 'r'}", s*.085, k*.21, .027):
                cyl(.027, .034, m='gloss#f0ead8', axis='x', seg=24, b=.006)
                cyl(.011, .036, m='steel', axis='x', seg=12)


@asset('play', 'toy-robot-windup', 'idle-and-incremental puzzle-platformer escape-room-and-hidden-object', 'toy tin')
def _():
    c, d, e = 'enamel#c4402f', 'enamel#5a86a0', 'enamel#e8d8a8'
    box(.09, .06, .1, (0, 0, .075), c, b=.008)
    box(.07, .055, .06, (0, 0, .187), d, b=.008)
    cyl(.018, .015, (0, 0, .174), 'steel')
    box(.05, .006, .035, (0, -.031, .115), e)
    for i, c2 in enumerate(('glow#ff5545', 'glow#ffd84a', 'glow#5ae07a')):
        cyl(.0055, .006, (-.015+i*.015, -.036, .132), c2, axis='y', seg=12)
    for s in sides():
        n = 'l' if s > 0 else 'r'
        cyl(.012, .008, (s*.017, -.029, .223), 'glow#ffe9a0', axis='y')
        torus(.013, .002, (s*.017, -.033, .223), 'steel', axis='y', seg=16, seg2=6)
        cyl(.012, .012, (s*.04, 0, .215), 'steel', axis='x')
        with node('leg_'+n, s*.024, 0, .075):
            box(.03, .035, .06, (0, 0, -.06), d)
            box(.038, .065, .018, (0, -.006, -.075), c)
        with node('arm_'+n, s*.053, 0, .155):
            cyl(.014, .014, m='steel', axis='x')
            box(.016, .022, .06, (s*.006, 0, -.055), c)
            pipe(.013, .008, .014, (s*.006, 0, -.066), 'steel', axis='x')
    for i in range(5):
        box(.028, .004, .003, (0, -.0295, .194+i*.004), 'darksteel', b=0)
    rod((0, 0, .245), (0, 0, .27), .002)
    ball(.006, (0, 0, .272), e, seg=10, rows=8)
    with node('key', 0, .032, .125):
        cyl(.003, .02, (0, .01, 0), 'brass', axis='y')
        for s in sides():
            torus(.011, .003, (s*.012, .024, 0), 'brass', axis='y', seg=16, seg2=6)


@asset('play', 'pinball-table', 'pinball classic-arcade-shooter', 'machine arcade')
def _():
    n, g = 'gloss#1d2a5c', 'glow#ff5a6a glow#ffd84a glow#5ad0ff'.split()
    with at(0, 0, .78, (6, 0, 0)):
        for s in sides():
            box(.03, 1.3, .3, (s*.335, 0, 0), n)
            extr(star(5, .09, .04), .004, (s*.3515, .1, .15), 'gloss#ffcf3a', 'yz', b=0)
            box(.025, 1.32, .02, (s*.337, 0, .3), 'chrome')
        for y in sides():
            box(.64, .03, .3 if y > 0 else .22, (0, y*.64, 0), n)
        box(.64, 1.25, .02, (0, 0, .12), 'gloss#2a7f86')
        for i, (x, y) in enumerate(((-.12, .3), (.1, .36), (0, .16))):
            cyl(.05, .03, (x, y, .14), 'white')
            cyl(.058, .02, (x, y, .17), g[i], r2=.045)
        for s in sides():
            with node(f"flipper_{'l' if s < 0 else 'r'}", s*.115, -.42, .14):
                extr([(0, .014), (-s*.085, -.03), (-s*.085, -.042), (0, -.014), (s*.012, 0)], .025, m='gloss#f0f0ea', plane='xy')
            hull([(s*x, y, z) for z in (.14, .175) for x, y in ((.2, -.2), (.2, -.36), (.13, -.38))], 'gloss#e2452f', soft=20)
            for k in range(3):
                box(.05, .012, .035, (s*.24, .0+k*.07, .14), 'glow#ffe08a', (0, 0, s*60))
        torus(.2, .008, (.02, .38, .17), 'chrome', seg=30, seg2=6, arc_=180)
        for i in range(8):
            cyl(.012, .004, (-.1+.028*i, -.12+.03*math.sin(i), .14), g[i % 3], seg=12)
        ball(.0135, (.28, -.3, .153), 'chrome', seg=16)
        box(.64, 1.25, .006, (0, 0, .285), 'glass')
        cyl(.012, .1, (.27, -.7, .1), 'chrome', axis='y')
        ball(.02, (.27, -.76, .1), 'black')
    box(.7, .2, .68, (0, .62, 1.16), n)
    box(.6, .02, .46, (0, .515, 1.32), 'glow#ff9a4a')
    extr(star(8, .2, .11), .01, (0, .5, 1.55), 'glow#ffe27a')
    box(.4, .02, .1, (0, .515, 1.19), 'glow#ff4a2a')
    for x in sides():
        for y in sides():
            box(.045, .045, .76 if y < 0 else .86, (x*.3, y*.58, 0), 'chrome')


@asset('play', 'dice-set-polyhedral', 'digital-board-game isometric-crpg deckbuilder-roguelike tactics-rpg', 'rpg tabletop')
def _():
    from scipy.spatial import ConvexHull
    g, e = (1+5**.5)/2, (-1, 1)
    cube = [(x, y, z) for x in e for y in e for z in e]
    sets = (([(1, 1, 1), (1, -1, -1), (-1, 1, -1), (-1, -1, 1)], '#7a2fb0'), (cube, '#c8282e'),
            ([(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)], '#1f7a4a'),
            (cube+[t for a in e for b in e for t in ((0, a/g, b*g), (a/g, b*g, 0), (b*g, 0, a/g))], '#d88a1e'), ([tuple(v) for v in ico(0)[0]], '#1f5fb0'))
    for i, (P, c) in enumerate(sets):
        P = np.array(P, float)
        P = P/np.linalg.norm(P[0])*.0138
        N = ConvexHull(P).equations[0, :3]
        ax = np.cross(N, (0, 0, -1))
        sn, cs = np.linalg.norm(ax), -N[2]
        if sn > 1e-9:
            k = ax/sn
            K = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]])
            P = P @ (np.eye(3)+sn*K+(1-cs)*K @ K).T
        a = i*TAU/5+.3
        with at(.03*math.cos(a), .03*math.sin(a), -P[:, 2].min(), (0, 0, i*37)):
            hull(P, 'gloss'+c)
            seen = []
            for q in ConvexHull(P).equations:
                if any(np.allclose(q, w, atol=1e-5) for w in seen):
                    continue
                seen.append(q)
                f = P[np.abs(P @ q[:3]+q[3]) < 1e-6]
                c0 = f.mean(0)
                R = np.linalg.norm(f-c0, axis=1).min()
                u = (f[0]-c0)/np.linalg.norm(f[0]-c0)
                v = np.cross(q[:3], u)
                n = 1+len(seen) % 3
                for t in range(n):
                    o = c0+u*R*.26*(t-(n-1)/2)+q[:3]*.00008
                    emit([o+(u*math.cos(w)+v*math.sin(w))*R*.09 for w in np.arange(8)*TAU/8], [(0, j, j+1) for j in range(1, 7)], 'gold')


@asset('play', 'golf-hole-flag', 'golf-and-mini-golf', 'sport course')
def _():
    lathe([(0, 0), (.9, 0), (.92, .02), (.85, .035), (.057, .04), (.055, .036), (.054, .004), (0, .004)], m='leaf#5fa046', seg=48)
    torus(.056, .003, (0, 0, .039), 'white', seg=28, seg2=6)
    cyl(.008, 2.1, (0, 0, .004), 'white', seg=10)
    for z in (.5, 1.0):
        cyl(.0088, .2, (0, 0, z), 'paint#d8352b', seg=10)
    sheet(lambda u, v: (.008+.5*u, .05*math.sin(u*5.5)*u, 1.72+.34*v), 16, 4, 'cloth#d8352b', .004)
    ball(.0214, (.35, -.4, .058), 'gloss#f4f4f0', seg=18, rows=12)
    for i in range(5):
        tuft(26, .09, .008, .14, at_=(.83*math.cos(i*1.3+.5), .83*math.sin(i*1.3+.5), .015))


# ---- military
@asset('military', 'assault-rifle-carbine', WAR+' battle-royale tactical-fps', 'weapon gun firearm')
def _():
    g, b = 'gunmetal', 'black'
    box(.034, .2, .055, (0, .02, .0), g, b=.006)
    box(.03, .18, .045, (0, .03, -.04), g, b=.006)
    box(.022, .4, .012, (0, -.08, .053), b)
    for i in range(18):
        box(.024, .011, .007, (0, -.27+i*.022, .064), b, b=.001)
    box(.044, .24, .05, (0, -.2, .003), b, b=.012)
    for i in range(5):
        for s in sides():
            box(.006, .028, .012, (s*.022, -.29+i*.045, .022), 'rubber', b=.002)
    cyl(.009, .24, (0, -.42, .028), 'darksteel', axis='y', seg=14)
    cyl(.013, .05, (0, -.54, .028), 'darksteel', axis='y', seg=12)
    box(.01, .015, .05, (0, -.34, .045), b)
    q = np.array([(-.03, 0), (.03, 0), (.022, -.09), (.002, -.17), (-.058, -.155), (-.036, -.08)])
    extr(q, .022, (0, -.03, -.035), g, 'yz', b=.004)
    extr(q*[.6, .8]+[-.005, -.02], .025, (0, -.03, -.035), g, 'yz', b=.002)
    extr([(.055, -.03), (.09, -.03), (.12, -.13), (.085, -.14)], .028, m=b, plane='yz', b=.008)
    tube([(0, .055, -.035), (0, .05, -.075), (0, 0, -.075), (0, -.004, -.035)], .003, g, 6)
    box(.006, .008, .025, (0, .03, -.066), 'darksteel')
    cyl(.014, .14, (0, .19, .025), g, axis='y')
    extr([(.16, .05), (.33, .05), (.335, -.075), (.29, -.075), (.24, -.01), (.16, 0)], .036, m=b, plane='yz', b=.01)
    box(.036, .012, .13, (0, .338, -.08), 'rubber')
    box(.036, .07, .035, (0, .0, .068), b, b=.006)
    cyl(.013, .072, (0, .0, .1), b, axis='y')
    cyl(.0115, .074, (0, .0, .1), 'gloss#a8322a', axis='y')
    box(.003, .05, .018, (.018, .0, .03), 'darksteel')


@asset('military', 'frag-grenade', WAR, 'weapon explosive throwable')
def _():
    g = 'enamel#4c5a34'

    def f(u, v):
        t, p = v*math.pi, u*TAU
        k = .029*(1-.09*(abs(math.sin(p*4)) < .25)-.09*(abs(math.sin(t*4)) < .28))
        return k*math.sin(t)*math.cos(p), k*math.sin(t)*math.sin(p), .038-1.25*k*math.cos(t)
    sheet(f, 48, 24, g, 0, soft=35)
    cyl(.012, .018, (0, 0, .07), 'darksteel', seg=14)
    box(.018, .018, .014, (0, 0, .086), 'gunmetal')
    tube([(-.004, 0, .102), (.016, 0, .102), (.031, 0, .088), (.038, 0, .05), (.036, 0, .02)], .0045, g, 6, 4, flat=.35)
    torus(.0125, .0011, (-.016, -.012, .088), 'steel', axis='y', seg=20, seg2=6)
    rod((-.012, 0, .093), (.012, 0, .093), .0012, 'steel', seg=5)


@asset('military', 'main-battle-tank', WAR+' base-building-rts vehicular-combat', 'vehicle armour')
def _():
    g = 'enamel#5b6340'
    hull([(x, y, z) for x in (-1.1, 1.1) for y, z in ((-3.3, 1.05), (-2.7, .5), (3.1, .5), (3.4, 1.2))], g)
    hull([(x, y, z) for x in (-1.75, 1.75) for y, z in ((-3.4, 1.05), (-3.35, 1.15), (-1.9, 1.42), (3.45, 1.42), (3.45, 1.05))], g)
    for s in sides():
        q = np.vstack([arc(.36, 100, 250, 7, -2.95, .7), [(-1.95, .02), (1.95, .02)], arc(.36, -70, 80, 7, 2.95, .7)])
        extr(q, .52, (s*1.43, 0, 0), 'rubber#26241f', 'yz', b=.02)
        p = np.vstack([q, q[:1]])
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]
        for t in np.linspace(0, L[-1], 54, endpoint=False):
            (y, z), (y2, z2) = [[np.interp((t+d) % L[-1], L, p[:, i]) for i in range(2)] for d in (0, .02)]
            box(.6, .14, .05, (s*1.43, y, z), 'blackiron', (math.degrees(math.atan2(z2-z, y2-y)), 0, 0), c=True)
        for i in range(6):
            for r, w, m in ((.33, .3, g), (.24, .32, 'rubber'), (.1, .36, g)):
                cyl(r, w, (s*1.6, -1.95+i*.78, .38), m, axis='x', seg=22)
        for y in (-2.95, 2.95):
            cyl(.3, .34, (s*1.6, y, .7), g, axis='x', seg=12)
        for i in range(5):
            box(.05, 1.18, .42, (s*1.77, -2.4+i*1.2, .85), g, b=.015)
        box(.3, .12, .2, (s*1.2, -3.2, 1.22), 'black')
        cyl(.07, .05, (s*1.2, -3.27, 1.32), 'glow#fff2cc', axis='y')
        cyl(.09, .3, (s*.9, 3.45, 1.2), 'rust', axis='y')
    with node('turret', 0, .1, 1.42):
        b = np.array([(-.7, -1.35), (.7, -1.35), (1.35, -.3), (1.3, 1.3), (.9, 1.7), (-.9, 1.7), (-1.3, 1.3), (-1.35, -.3)])
        cyl(1.05, .1, (0, 0, -.02), 'blackiron', seg=32)
        hull(np.vstack([np.c_[b, np.full(8, .06)], np.c_[b*1.04, np.full(8, .3)], np.c_[b*.78+[0, .12], np.full(8, .78)]]), g)
        cyl(.32, .16, (.45, .35, .76), g, seg=20)
        cyl(.28, .05, (.45, .35, .92), g, seg=20)
        cyl(.27, .06, (-.5, .3, .77), g, seg=20)
        box(.08, .55, .12, (.45, -.1, 1.0), 'gunmetal')
        cyl(.022, .7, (.45, -.6, 1.07), 'gunmetal', axis='y')
        box(2.0, .5, .4, (0, 1.85, .25), g, b=.03)
        for s in sides():
            for i in range(4):
                cyl(.045, .24, (s*1.22, -.35+i*.13, .5), 'gunmetal', rot=(0, s*50, 0))
        rod((-.9, 1.4, .7), (-.95, 1.6, 2.6), .012, 'black')
    with node('gun', 0, -1.15, 1.82):
        box(.62, .5, .46, (0, .02, -.23), g, b=.08)
        cyl(.1, 4.0, (0, -2.1, 0), g, axis='y', seg=18)
        cyl(.14, .7, (0, -2.1, 0), g, axis='y', seg=18)
        pipe(.13, .066, .18, (0, -4.12, 0), g, 18, axis='y')
    for i in range(6):
        box(1.8, .08, .03, (0, 2.2+i*.17, 1.415), 'black')


@asset('military', 'sandbag-barricade', WAR+' extraction-shooter', 'cover defence')
def _():
    for r in range(5):
        n = 6-(r % 2)
        for i in range(n):
            x = (i-(n-1)/2)*.44
            with at(x, .14*(x/1.2)**2, .09+r*.145, (0, rand(-4, 4), rand(-6, 6)-10*x)):
                c = pick('canvas#a48f67', 'canvas#998660', 'canvas#ad9a72')
                blob(.24, m=c, s=(1, .62, .37), n=.05, freq=5, sub=2)
                tube([(.2, -.05, 0), (.25, 0, .01), (.2, .05, 0)], .012, c, 6)
    for x in (-.95, -.3, .5):
        tuft(8, .16, .012, .08, at_=(x, -.2, 0))


@asset('military', 'ammo-crate-open', WAR, 'supply loot')
def _():
    g = 'wood#6b6b45'
    for s in sides():
        box(.7, .02, .26, (0, s*.17, .02), g)
        box(.02, .32, .26, (s*.34, 0, .02), g)
        for x in sides():
            box(.05, .015, .28, (x*.27, s*.187, .01), 'blackiron')
        tube([(s*.35, -.07, .2), (s*.39, -.06, .18), (s*.39, .06, .18), (s*.35, .07, .2)], .009, 'rope')
    box(.66, .32, .02, (0, 0, .01), g)
    with node('lid', 0, .185, .28, (-105, 0, 0)):
        box(.72, .37, .025, (0, -.185, 0), g)
        for x in sides():
            box(.05, .36, .01, (x*.27, -.185, .025), 'blackiron')
    for r in range(3):
        for i in range(14):
            with at(-.29+i*.0445, -.105+r*.105, .1):
                lathe([(0, 0), (.0165, 0), (.0165, .1), (.0125, .115), (.0125, .13), (0, .13)], m='brass', seg=12)
                lathe([(.012, .13), (.0115, .15), (.006, .175), (0, .182)], m='copper', seg=12)
    box(.64, .31, .08, (0, 0, .03), 'soil')
    for i in range(4):
        box(.05, .006, .06, (-.14+i*.09, -.181, .13), 'paint#e8d9a0', b=.001)


@asset('military', 'radio-field-set', WAR+' point-and-click-adventure', 'communications electronics')
def _():
    box(.34, .18, .26, (0, 0, 0), 'enamel#59603f', b=.012)
    box(.31, .012, .22, (0, -.09, .02), 'gunmetal')
    box(.1, .01, .07, (-.08, -.098, .15), 'glow#ffd88a')
    rod((-.08, -.105, .155), (-.06, -.105, .205), .0012, 'black', seg=4)
    for x, z, r in ((.06, .18, .022), (.12, .18, .016), (.03, .11, .014), (.08, .11, .014), (.13, .11, .014)):
        cyl(r, .022, (x, -.104, z), 'black', axis='y', seg=16)
        box(.003, .004, r*.8, (x, -.116, z), 'white', b=0)
    for i in range(6):
        box(.09, .006, .005, (-.085, -.098, .05+i*.012), 'black', b=0)
    for x in (.03, .07, .11):
        cyl(.005, .02, (x, -.105, .06), 'steel', axis='y', seg=8, rot=(20, 0, 0))
    tube([(-.1, 0, .255), (-.1, 0, .3), (.1, 0, .3), (.1, 0, .255)], .008, 'leather', sm=0)
    cyl(.012, .04, (.14, .06, .255), 'black')
    rod((.14, .06, .29), (.17, .1, 1.05), .003, 'steel', r2=.0015)
    with at(.27, -.06, .035, (0, 80, 20)):
        box(.045, .04, .15, (0, 0, -.06), 'black', b=.015)
        for z in (-.075, .085):
            cyl(.032, .035, (0, -.015, z), 'black', axis='y')
    tube([(.17, -.08, .05), (.21, -.12, .02), (.24, -.1, .06), (.22, -.06, .03), (.26, -.06, .04)], .004, 'rubber', 6, 6)


@asset('military', 'watchtower-wooden', WAR+' '+TOWN, 'building lookout')
def _():
    for x in sides():
        for y in sides():
            beam((x*1.5, y*1.5, 0), (x*1.05, y*1.05, 4.6), .18, .18, 'pine')
            beam((x*1.0, y*1.0, 4.5), (x*1.0, y*1.0, 6.8), .12, .12, 'pine')
    for k in range(2):
        z0, z1 = .3+k*2.1, 2.3+k*2.1
        w0, w1 = 1.5-.45*z0/4.6, 1.5-.45*z1/4.6
        for i in ring(4):
            beam((w0, -w0, z0), (w1, w1, z1), .05, .12, 'pine', (1, 0, 0))
            beam((w0+.06, w0, z0), (w1+.06, -w1, z1), .05, .12, 'pine', (1, 0, 0))
            beam((w1, -w1, z1), (w1, w1, z1), .07, .12, 'pine')
    planks(2.9, 2.9, .07, 12, (0, 0, 4.6), 'oak', wob=.04)
    for i in ring(4):
        for k in range(8):
            if i == 0 and k in (3, 4):
                continue
            box(.03, .3, .95, (1.32, -1.2+k*.343, 4.67), 'oak', (0, 0, rand(-1, 1)))
        box(.1, 2.7, .08, (1.32, 0, 5.62), 'pine')
    hip(2.4, 2.4, 1.1, (0, 0, 6.8), 'straw', .4)
    for i in range(11):
        x = 1.72-.028*i
        rod((x, -.22, .3+i*.42), (x, .22, .3+i*.42), .025, 'oak', seg=7)
    for s in sides():
        rod((1.76, s*.22, 0), (1.4, s*.22, 5.3), .035, 'oak', seg=8)
    cyl(.2, .2, (0, -1.35, 5.85), 'gunmetal', axis='y')
    cyl(.17, .21, (0, -1.36, 5.85), 'glow#fff2c8', axis='y')


@asset('military', 'jerry-can-fuel', WAR+' survival-crafting', 'container petrol')
def _():
    g = 'enamel#5c5f3e'
    extr([(-.17, 0), (.17, 0), (.175, .02), (.175, .36), (.1, .44), (-.17, .44), (-.175, .42), (-.175, .02)], .15, m=g, b=.03)
    for s in sides():
        for a, b in (((-.12, .06), (.12, .34)), ((.12, .06), (-.12, .34))):
            beam((a[0], s*.077, a[1]), (b[0], s*.077, b[1]), .03, .014, g, (0, 1, 0))
        tube([(-.14, s*.077, .04), (.14, s*.077, .04), (.14, s*.077, .36), (-.14, s*.077, .36)], .006, g, 6, 0, True)
    for y in (-.05, 0, .05):
        tube([(-.13, y, .435), (-.12, y, .48), (.02, y, .48), (.03, y, .435)], .009, g, 8, 0)
    cyl(.028, .05, (.125, 0, .39), 'darksteel', rot=(0, 42, 0))
    cyl(.034, .018, (.157, 0, .427), 'darksteel', rot=(0, 42, 0))
    beam((.12, 0, .46), (.185, 0, .42), .02, .008, 'steel')


@asset('military', 'parachute-supply-drop', 'battle-royale extraction-shooter military-fps', 'airdrop crate')
def _():
    box(1.2, 1.2, .9, (0, 0, .12), 'wood#7a6a45', b=.02)
    for i in ring(4):
        for y in (-.5, .5):
            box(.03, .12, .94, (.61, y, .1), 'pine')
        for z in (.12, .9):
            box(.03, 1.2, .12, (.614, 0, z), 'pine')
        box(.012, .1, .98, (.634, 0, .1), 'cloth#c98a2a')
    planks(1.3, 1.3, .03, 6, (0, 0, .09), 'pine')
    for y in (-.5, 0, .5):
        box(1.3, .1, .09, (0, y, 0), 'pine')
    n = 16

    def canopy(a, v):
        t = v*1.45
        r = 2.1*math.sin(t)*(1-.05*abs(math.cos(a*n/2))*v)
        return r*math.cos(a), r*math.sin(a), 3.7+1.5*math.cos(t)
    for k in range(n):
        sheet(lambda u, v: canopy((k+u)*TAU/n, .06+.94*v), 3, 8, 'cloth#d8622a' if k % 2 else 'cloth#efe8d8', .012)
        rod(canopy(k*TAU/n, 1), (.06*math.cos(k*TAU/n), .06*math.sin(k*TAU/n), 1.93), .006, 'rope', seg=4)
    for x in sides():
        for y in sides():
            rod((0, 0, 1.95), (x*.58, y*.58, 1.02), .014, 'cloth#3a3a34', seg=6)
    cyl(.08, .1, (0, 0, 1.88), 'gunmetal')


@asset('military', 'cannon-field-bronze', 'grand-strategy artillery naval-combat real-time-tactics', 'weapon historic napoleonic')
def _():
    w = 'wood#7a8a8a'
    for s in sides():
        with node(f"wheel_{'l' if s > 0 else 'r'}", s*.72, 0, .7):
            cartwheel(.7, .09, m=w, spokes=12)
        beam((s*.2, -.35, .74), (s*.15, 1.0, .42), .09, .2, w)
    cyl(.05, 1.5, (0, 0, .7), 'iron', axis='x')
    beam((0, .75, .48), (0, 2.1, .1), .24, .16, w)
    torus(.09, .018, (0, 2.18, .12), 'iron', seg=18, seg2=6)
    cyl(.045, .54, (0, -.12, .95), 'bronze', axis='x')
    with node('barrel', 0, -.1, .95, (94, 0, 0)):
        lathe([(0, -.78), (.03, -.78), (.045, -.74), (.03, -.7), (.05, -.66), (.17, -.62), (.175, -.55), (.155, -.53), (.15, -.1), (.158, -.08), (.158, -.05), (.14, -.03), (.12, .85),
               (.13, .87), (.13, .9), (.115, .92), (.12, 1.0), (.145, 1.06), (.135, 1.1), (.062, 1.1), (.06, .6), (0, .6)], m='bronze', seg=32)
    for x, y, z in ((.95, .8, .055), (1.06, .8, .055), (1.005, .9, .055), (1.005, .83, .145)):
        ball(.056, (x, y, z), 'blackiron', seg=16)
