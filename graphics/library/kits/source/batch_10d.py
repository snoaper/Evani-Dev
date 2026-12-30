"""Batch 10: enchanted forest and starship."""
from parts10 import *  # noqa: F401,F403


# ---- enchanted
FF = 'open-world-rpg open-world-adventure puzzle-platformer'


@asset('nature', 'fairy-house-mushroom', FF+' life-sim', 'enchanted forest toadstool cottage')
def _():
    gz = turf(1.35, 1.25, .1, 3, n=60, L=.17, hole=lambda x, y: math.hypot(x, y) < .62 or (abs(x-.12*math.sin(y*4)) < .2 and y < 0))
    # stem: swollen, fibrous, with a torn skirt
    P = [(0, 0, -.02), (0, 0, .15), (.02, 0, .5), (0, .01, .85), (-.01, .02, 1.25)]
    rad = lambda t, a: np.interp(t, [0, .06, .2, .5, .8, 1], [.66, .63, .56, .46, .42, .47])*(1+.018*np.sin(a*17+t*3)+.012*np.sin(a*31+t*9)+.03*np.sin(a*3+1))
    sweep(path(P, 26), rad, 'plaster', 84, lambda t, a: ramp(.25+.6*t+.12*np.sin(a*17+t*3), '#b89c74', '#e8d9ba', '#f8f0dc'), up=(0, 1, 0))
    sheet(lambda u, v: ((lambda a, r: (r*math.cos(a), r*math.sin(a), 1.06-.16*v-.03*math.sin(a*9)*v))(u*TAU, .43+.15*v+.014*math.sin(u*TAU*18)*v)), 110, 6, 'plaster#efe2c6', .008, soft=80)
    # cap with warts and gills
    cz = lambda q: 1.15+.76*math.sqrt(max(0, 1-(q/1.1)**2.3))
    n = 88
    a = np.arange(n)*TAU/n
    wob = lambda a_, q: 1+(.025*np.sin(a_*3+.6)+.014*np.sin(a_*7))*q
    R = [np.c_[q*wob(a, q)*np.cos(a), q*wob(a, q)*np.sin(a), np.full(n, cz(q))-.03*np.sin(a*3+.6)*q] for q in (.004, .15, .3, .45, .6, .74, .86, .95, 1.03, 1.08, 1.1)]
    R += [np.c_[q*wob(a, q)*np.cos(a), q*wob(a, q)*np.sin(a), z-.03*np.sin(a*3+.6)*q] for q, z in ((1.095, 1.105), (1.06, 1.085), (1.02, 1.1))]
    cap = loft(R[::-1], 'gloss', soft=80)
    paint(cap, lambda p: ramp(np.clip((p[:, 2]-1.05)/.8, 0, 1)+.1*waves(p, 5, 2), '#8e150f', '#c4241a', '#e0402a'))
    sheet(lambda u, v: ((lambda a_, r: (r*math.cos(a_), r*math.sin(a_), 1.09+.12*(1-v)**1.4+.02*(math.sin(u*TAU*60) > 0)))(u*TAU, .4+.63*v)), 240, 3, 'plaster#ecdcb8', 0, soft=25)
    g = np.random.default_rng(5)
    for i in range(44):
        q, b = 1.02*math.sqrt((i+.7)/44), i*2.39996+g.uniform(-.2, .2)
        k = float(wob(b, q))
        z = cz(q)-.03*math.sin(b*3+.6)*q
        e = .02
        nn = unit(((cz(q-e)-cz(q+e))/(2*e)*math.cos(b), (cz(q-e)-cz(q+e))/(2*e)*math.sin(b), 1)) if q < 1.07 else A((math.cos(b), math.sin(b), 0))
        s = g.uniform(.035, .11)*(1.1-.35*q)
        with aim((q*k*math.cos(b), q*k*math.sin(b), z-.006), nn, g.uniform(0, 90)):
            blob(s, (0, 0, 0), 'plaster#fbf4e2', (1, g.uniform(.75, 1), .42), n=.12, freq=2.2, sub=2)
            S.parts[-1].soft = 71
    # front door in a stone arch, plank built with iron straps
    with at(0, -.585, .1, (-7, 0, 0)):
        surround(.42, .72, .075, .13, 'stone#9a9284', (0, 0, 0), 9, 14)
        o = archway(.42, .72, 14)
        extr(o, .05, (0, .0, 0), 'black', b=0)
        for i in range(5):
            x = -.168+.084*i
            top = .51+math.sqrt(max(0, .205**2-x*x))
            box(.08, .04, top-.012, (x, -.035, .006), 'wood#6f8f4e', b=.008)
        for z in (.14, .46):
            box(.36, .012, .035, (-.01, -.06, z), 'blackiron', b=.004)
            tube([(.17, -.062, z+.018), (.19, -.062, z+.045), (.165, -.062, z+.055)], .006, 'blackiron', 7, 4)
            for x in (-.15, -.05, .05, .13):
                rivet((x, -.066, z+.018), (0, -1, 0), .008, 'iron')
        torus(.026, .006, (.12, -.07, .31), 'brass', axis='y', seg=22, seg2=7); lathe([(0, 0), (.02, 0), (.014, .01), (0, .012)], (.12, -.058, .34), 'brass', 18, rot=(90, 0, 0))
        extr(circ(.05, 20, y=.57), .016, (0, -.056, 0), 'walnut', b=.003); extr(circ(.038, 20, y=.57), .02, (0, -.056, 0), 'glow#ffd070*1.2', b=0)
        box(.54, .16, .05, (0, -.05, -.05), 'stone#8f887c', b=.015)
    # round windows with shutters and flower boxes
    for ang in (-50, 52):
        with at(rot=(0, 0, ang)):
            with at(0, -.468, .74, (-3, 0, 0)):
                lathe([(.1, -.04), (.102, .03), (.115, .042), (.135, .042), (.143, .03), (.143, -.04)], m='walnut', seg=44, rot=(90, 0, 0))
                extr(circ(.103, 30), .01, (0, -.012, 0), 'glow#ffcf70*1.25', b=0)
                for r_ in (0, 90):
                    box(.014, .022, .205, (0, -.02, 0), 'walnut', (0, r_, 0), c=True, b=.003)
                for s in sides():
                    with at(s*.15, -.03, 0, (0, 0, s*-22)):
                        extr(np.vstack([arc(.105, -90, 90, 10)*[s, 1]])[::s], .014, (0, 0, 0), 'wood#4f7a8a', b=.003)
                        for z in (-.05, 0, .05):
                            box(.07, .02, .008, (s*.045, -.004, z), 'wood#4f7a8a', b=0)
                box(.27, .085, .06, (0, -.075, -.215), 'walnut', b=.008)
                for i in range(9):
                    x = -.11+.0275*i
                    q = A((x, -.08+.02*(-1)**i, -.12+.02*(i % 3)))
                    for k in range(5):
                        t = k*TAU/5+i
                        ball(.011, q+[.013*math.cos(t), -.008, .013*math.sin(t)], 'leaf'+('#e86a8a', '#f4d060', '#a88af0')[i % 3], s=(1, .5, 1), seg=8, rows=5)
                    ball(.007, q+[0, -.014, 0], 'leaf#f4c030' if i % 3 != 1 else 'leaf#a85a20', seg=8, rows=5)
                blades([((rand(-.12, .12), -.08+rand(-.03, .03), -.165), (rand(-.6, .6), rand(-1, .1), rand(.2, 1)), (0, -1, .3), .07, .02, .4, .1) for _ in range(34)], nu=3)
    # crooked chimney, smoke
    C = path([(.52, .3, 1.5), (.56, .32, 1.8), (.53, .31, 1.98)], 7)
    sweep(C, lambda t, a: .085+.006*np.sin(a*7+t*30), 'brick#8a6a58', 22)
    with at(.53, .31, 1.96):
        lathe([(.06, 0), (.11, 0), (.115, .01), (.115, .04), (.105, .05), (.075, .05), (.06, .03)], m='stone#7f786c', seg=26)
        for i in range(3):
            rod(polar(.085, i*TAU/3, .04), polar(.085, i*TAU/3, .12), .008, 'blackiron')
        lathe([(0, .085), (.02, .08), (.14, 0), (.13, 0), (0, .06)], (0, 0, .11), 'copper', 26)
    smoke([(.55, .31, 2.13), (.6, .3, 2.26), (.7, .27, 2.4)], [.045, .065, .085], 'plaster#eceaea', 4, 3)
    # bushes and moss against the stem
    for x, y, r_ in ((-.62, .1, .2), (.66, .22, .18), (-.4, .52, .2), (.3, .6, .19), (-.66, -.3, .12)):
        foliage([((x, y, gz(x, y)+r_*.75), 0)], r_, 26, .075, .04, tint=('#2f6428', '#8cc052'))
    for x, y, r_ in ((-.5, -.42, .13), (.5, -.4, .1), (.62, -.02, .13)):
        moss(r_, (x, y, gz(x, y)+.02), (1, 1, .3))
    # path, small toadstools, lantern post
    for i in range(6):
        y = -.72-.115*i
        rock(.24-.012*i, .14, .05, (.09*math.sin(i*1.5), y, gz(.09*math.sin(i*1.5), y)-.012), 'stone#8f897c', (0, 0, rand(-20, 20)), sub=2)
    for x, y, h, r_ in ((-.86, -.42, .2, .11), (-.72, -.62, .13, .075), (-.98, -.22, .12, .07), (.92, -.36, .17, .095), (.99, .15, .12, .07)):
        with at(x, y, gz(x, y)-.02, (rand(-8, 8), rand(-8, 8), 0)):
            sweep([(0, 0, 0), (.01, 0, h*.5), (0, 0, h)], lambda t, a: r_*(.32-.1*t), 'plaster#f0e6d0', 14)
            lathe([(r_*.2, h-.01), (r_*.9, h-.02), (r_, h), (r_*.92, h+r_*.35), (r_*.6, h+r_*.68), (0, h+r_*.8)], m='gloss#c4241a', seg=30, sm=2)
            for k in range(5):
                t, q = k*2.4, r_*(.15+.1*k)
                ball(r_*.11, (q*math.cos(t), q*math.sin(t), h+r_*.8*math.sqrt(max(0, 1-(q/r_)**2.2))-.002), 'plaster#fbf4e2', s=(1, 1, .4), seg=10, rows=5)
    with at(.55, -.95, gz(.55, -.95)-.02):
        tube([(0, 0, 0), (.01, 0, .3), (-.01, 0, .52), (-.09, 0, .6), (-.15, 0, .56)], [.018, .015, .013, .01, .007], 'driftwood', 10, 5)
        with at(-.15, 0, .43):
            rod((0, 0, .1), (0, 0, .13), .003, 'blackiron'); lathe([(0, .105), (.012, .1), (.04, .07), (.034, .07), (0, .09)], m='copper', seg=20); lathe([(0, 0), (.03, 0), (.033, .008), (.026, .01), (.0, .01)], m='copper', seg=20); lathe([(0, .01), (.022, .01), (.028, .035), (.024, .068), (0, .07)], m='glow#ffcf60*1.7', seg=18)


@asset('nature', 'tree-swing-lanterns', FF+' visual-novel', 'magical oak rope garden')
def _():
    gz = turf(1.75, 1.45, .16, 5, n=90, L=.2)
    # hand-shaped oak: buttressed trunk and heavy limbs
    bk = lambda t, a: ramp(.45+.25*np.sin(a*9+t*14)+.2*np.sin(a*4-t*9), '#3a2c20', '#6a5442', '#8a7460')

    def limb(P, r, n=24, seg=16, ridge=.06):
        ph = rand(0, 6)
        q = path(P, n)
        sweep(q, lambda t, a: np.interp(t, np.linspace(0, 1, len(r)), r)*(1+ridge*np.sin(a*7+t*8+ph)+ridge*.6*np.sin(a*12-t*15)), 'bark', seg, bk)
        return q
    n = 30
    q = path([(0, 0, -.05), (.03, 0, .35), (-.05, .03, 1.0), (.02, 0, 1.7), (.0, .05, 2.2)], n)
    sweep(q, lambda t, a: np.interp(t, [0, .06, .16, .4, .8, 1], [.44, .33, .25, .205, .2, .17])*(1+.24*np.maximum(0, 1-t*5)*np.cos(a*5+.5)+.07*np.sin(a*9+t*7)+.04*np.sin(a*17-t*12)), 'bark', 40, bk)
    for i in range(6):       # roots
        a = i*TAU/6+.3
        limb([(.2*math.cos(a), .2*math.sin(a), .2), (.42*math.cos(a+.1), .42*math.sin(a+.1), .12), (.7*math.cos(a+.25), .66*math.sin(a+.25), gz(.7*math.cos(a+.25), .66*math.sin(a+.25))+.01), (.92*math.cos(a+.2), .84*math.sin(a+.2), gz(.92*math.cos(a+.2), .84*math.sin(a+.2))-.05)], [.12, .08, .05, .02], 14, 12)
    L = {}
    L['swing'] = limb([(0, 0, 1.75), (.4, -.12, 2.1), (.95, -.25, 2.2), (1.5, -.36, 2.28), (1.85, -.45, 2.5)], [.15, .12, .1, .07, .03], 26, 18)
    T = []
    for P, r in (([(0, .02, 2.05), (-.35, .1, 2.45), (-.8, .05, 2.65), (-1.2, -.05, 2.95)], [.13, .1, .06, .02]), ([(0, .05, 2.1), (.12, .25, 2.6), (.3, .5, 3.0), (.35, .7, 3.35)], [.13, .09, .06, .02]), ([(-.02, .02, 1.9), (-.3, -.25, 2.25), (-.5, -.6, 2.5), (-.62, -.85, 2.8)], [.11, .08, .05, .02]), ([(0, .05, 2.15), (.05, 0, 2.7), (-.1, -.05, 3.15), (-.05, 0, 3.55)], [.13, .09, .05, .02])):
        b = limb(P, r)
        T += [b[-1], b[-7]]
        for k in (-8, -13):
            d = unit(A((rand(-1, 1), rand(-1, 1), .7)))
            c = limb([b[k], b[k]+d*.22, b[k]+d*.45+[0, 0, .08]], [.035, .022, .01], 8, 8)
            T.append(c[-1])
    T += [L['swing'][-1], L['swing'][-6]+[0, 0, .15], L['swing'][-12]+[.05, .05, .25]]
    foliage([((float(t[0]), float(t[1]), float(t[2])) if np.ndim(t[0]) == 0 else tuple(t[0]), 0) for t in T], .5, 70, .17, .1, flat=.8, tint=('#38692a', '#9cc65a'))
    # hollow with a lit window of glow
    with aim((-.03, -.2, 1.15), (0, -1, 0)):
        tube([(.06*math.cos(t), .09*math.sin(t), 0) for t in np.arange(20)*TAU/20], .02, 'bark#5a4634', 9, 0, True)
        ball(.06, (0, 0, -.03), 'black', s=(.95, 1.45, .5), seg=18, rows=10)
        for s in sides():
            ball(.0085, (s*.022, .02, .006), 'glow#ffe060*1.8', seg=10, rows=6)
    # swing hung from two real knots
    with node('swing', 1.02, -.27, 2.2):
        for s in sides():
            twist([(s*.25, 0, .02), (s*.252, 0, -.8), (s*.25, 0, -1.5)], .0125, 'rope#b89a68', turns=17)
            for k in range(3):
                torus(.1, .013, (s*.25+.024*(k-1), 0, .015), 'rope#b89a68', axis='x', seg=24, seg2=7)
            twist([(s*.25, 0, -1.5), (s*.25, -.05, -1.57), (s*.25, 0, -1.63), (s*.25, .05, -1.57), (s*.25, 0, -1.5)], .01, 'rope#b89a68', turns=5)
        extr(rrect(.68, .21, .03, 4), .034, (0, 0, -1.575), 'wood#a87c4c', 'xy', b=.008)
        B = []
        for s in sides():
            for i in range(34):
                z = -.05-.042*i
                a = i*2.4
                p = A((s*.25+.016*math.cos(a), .016*math.sin(a), z))
                B.append((p, (math.cos(a), math.sin(a), rand(-.5, .4)), (0, 0, 1), rand(.05, .08), .034, .35, .1))
                if i % 4 == 1:
                    for k in range(5):
                        t = k*TAU/5
                        ball(.0125, p+[.02*math.cos(a)+.012*math.cos(t), .02*math.sin(a)-.006, .012*math.sin(t)], 'leaf'+('#f4a8c4', '#fdf2e4', '#c8a8f4')[i//4 % 3], s=(1, .6, 1), seg=8, rows=5)
                    ball(.008, p+[.02*math.cos(a), .02*math.sin(a)-.013, 0], 'leaf#f4c840', seg=8, rows=5)
        blades(B, cols=('#3a6a28', '#9ac85a'), nu=3)
        with at(-.02, 0, -1.541, (0, 0, 8)):
            cushion(.36, .17, .06, m='weave#a83a5a', tufts=(2, 1))
    # paper and brass lanterns
    for i, (x, y, z, z1) in enumerate(((.45, -.42, 1.5, 2.15), (-.55, -.62, 1.65, 2.5), (-.25, -.42, 1.35, 2.2), (1.6, -.4, 1.62, 2.3), (-.95, .0, 1.8, 2.7))):
        tube([(x, y, z+.2), (x+.004, y, z1)], .004, 'rope', 6, 0)
        with at(x, y, z):
            if i % 2:
                lathe([(.03, 0), (.07, .02), (.098, .06), (.1, .095), (.082, .14), (.045, .165), (.03, .165)], m='glow#ffc058*1.35', seg=60, soft=30, flute=(12, .03))
                for zz, rr in ((0, .033), (.165, .033)):
                    lathe([(0, -.006), (rr, -.006), (rr, .008), (0, .008)], (0, 0, zz), 'walnut', 22)
                tube([(0, 0, -.006), (0, 0, -.05)], .003, 'cloth#c83a4a', 5, 0); lathe([(0, 0), (.009, 0), (.006, -.02), (.012, -.07), (0, -.07)], (0, 0, -.045), 'cloth#c83a4a', 14)
            else:
                lathe([(0, 0), (.058, 0), (.062, .006), (.062, .016), (.05, .02), (0, .02)], m='brass', seg=30); lathe([(.045, .02), (.048, .025), (.048, .115), (.045, .12)], m='glass#ffe8c0', seg=26)
                lathe([(0, .02), (.02, .02), (.02, .065), (0, .068)], m='plaster#f8f0dc', seg=16); lathe([(0, 0), (.011, .012), (.008, .03), (0, .045)], (0, 0, .066), 'glow#ffc040*2.4', 14)
                for k in range(4):
                    tube([polar(.054, k*TAU/4+.4, .015), polar(.056, k*TAU/4+.4, .07), polar(.054, k*TAU/4+.4, .125)], .0035, 'brass', 6, 2)
                lathe([(.062, .118), (.064, .124), (.05, .14), (.02, .16), (.012, .17), (0, .172)], m='brass', seg=30); torus(.016, .003, (0, 0, .186), 'brass', axis='y', seg=18, seg2=6)
    for i in range(30):
        x, y = rand(-1.4, 1.4), rand(-1.2, -.3)
        with at(x, y, gz(x, y)-.01):
            h = rand(.1, .2)
            tube([(0, 0, 0), (.01, 0, h*.5), (.02, 0, h)], .0035, 'leaf#5a8a3a', 5, 2)
            c = pick('#f4a8c4', '#fdf2e4', '#a8a0f4', '#f4d868')
            blades([((.02, 0, h), (math.cos(k*TAU/6), math.sin(k*TAU/6), .35), (0, 0, 1), .034, .02, .1, 0) for k in range(6)], cols=(c, c), nu=2); ball(.008, (.02, 0, h+.003), 'leaf#f0c030' if c != '#f4d868' else 'leaf#a86020', seg=8, rows=5)


@asset('nature', 'magic-beanstalk-giant', FF+' endless-runner', 'fairytale vine cloud climb')
def _():
    n = 84
    skin = lambda t, a: ramp(.35+.4*t+.2*np.sin(a*8+t*40), '#2c5420', '#4f8a30', '#8cc04c')
    ax = lambda t: A((.09*math.sin(t*4), .07*math.sin(t*3+1), 5.2*t-.05))
    for ph, r, m0 in ((0, .15, .17), (2.1, .125, .17), (4.2, .11, .17)):
        P = A([ax(t)+[(m0-.05*t)*math.cos(ph+t*13), (m0-.05*t)*math.sin(ph+t*13), 0] for t in np.linspace(0, 1, n)])
        sweep(P, lambda t, a, r=r, ph=ph: r*np.interp(t, [0, .05, .12, 1], [1.5, 1.15, 1, .42])*(1+.06*np.sin(a*8+t*40)+.05*np.sin(t*70+ph)), 'leaf', 20, skin)
    B, B2 = [], []
    for i in range(30):
        t = .05+.88*i/30
        a = math.radians(i*137.5)
        c = ax(t)
        o = A((math.cos(a), math.sin(a), 0))
        p = c+o*.2
        L = (.95-.42*t)*rand(.85, 1.1)
        # heart-shaped leaf on its stalk, veined and cupped
        e = p+o*L*.28+[0, 0, .12*L]
        tube([c+o*.12, p+o*.04+[0, 0, .02], e], [.03, .022, .014], 'leaf#6a9a3c', 9, 4)
        side_ = A((-math.sin(a), math.cos(a), 0))
        tw = rand(-.25, .25)

        def lf(u, v, e=e, o=o, s=side_, L=L, tw=tw):
            x = 2*u-1
            w = .43*L*(math.sin(math.pi*min(1, (v*.93+.07)))**.62)*(1-.42*v)*1.15
            back = -.13*L*abs(x)**.8*(1-v)**4
            along = L*v+back
            q = e+o*along*math.cos(.25)+s*(x*w)
            lift = .11*L*abs(x)**1.3-.55*L*v*v*.62+.012*L*math.cos(x*5*math.pi+v*16)*abs(x)+tw*x*w
            return q+A((0, 0, lift))
        f = sheet(lf, 14, 14, 'leaf', .006, soft=80)
        uv = A([(2*(k % 15)/14-1, (k//15)/14) for k in range(225)]*2)
        vein = np.clip(1-np.abs(uv[:, 0])*9, 0, 1)+.6*np.clip(1-np.abs(((uv[:, 1]-.35*np.abs(uv[:, 0]))*7) % 1-.5)*5, 0, 1)*(np.abs(uv[:, 0]) > .05)
        if len(f.V) == 450:
            f.tint = ramp(np.clip(.25+.3*uv[:, 1]+.4*vein, 0, 1), '#2f6a22', '#58962e', '#a4d45c'); f.mat = 'leaf#ffffff'
        if i % 3 == 1:       # tendrils
            k = np.linspace(0, 1, 40)
            b0 = p+[0, 0, .1]
            d = unit(o+side_*.6)
            rr = .075*(1-.75*k)
            tube(b0+d*(.45*k)[:, None]+side_*(rr*np.sin(k*20)*np.minimum(1, k*4))[:, None]+A((0, 0, 1))*(rr*np.cos(k*20)*np.minimum(1, k*4)+.35*k)[:, None], np.linspace(.016, .003, 40), 'leaf#8ab84a', 7, 0)
        if i % 4 == 2:       # bean pods with swelling seeds, some glowing open
            q = c+side_*.2
            P = path([q, q+side_*.08+[0, 0, -.1], q+side_*.1+[0, 0, -.3], q+side_*.05+[0, 0, -.56]], 40)
            sweep(P, lambda t, a: np.interp(t, [0, .08, .16, .85, 1], [.01, .02, .048, .044, .003])*(1+.2*np.abs(np.sin(t*TAU*3))), 'gloss', 14, lambda t, a: ramp(t+.1*np.sin(a), '#9acc4a', '#6aa838'), flat=.7)
        if i % 6 == 4:
            for k in range(6):
                b = k*TAU/6
                leaf(.12, .075, tuple(p+[0, 0, .1]), 'leaf#f4e8fa', (0, -35, math.degrees(b)), droop=.5, t=.003)
            ball(.028, p+[0, 0, .12], 'leaf#f0c040', seg=14, rows=8)
    # sunlit cloud deck round the crown
    with at(ax(1)[0], ax(1)[1], 0):
        prims = [((x, y, z), None, (r*.8, r*.76, r*.62)) for x, y, z, r in ((0, 0, 5.12, .72), (.62, .18, 5.05, .5), (-.6, -.12, 5.08, .54), (.22, -.52, 5.02, .48), (-.22, .5, 5.06, .48), (.98, -.05, 4.98, .3), (-1.0, .1, 5.0, .32), (.7, -.42, 4.97, .3), (-.62, -.52, 4.98, .32), (.1, .1, 5.42, .46), (-.35, .02, 5.36, .38), (.42, -.12, 5.34, .36), (.45, -.62, 5.0, .26), (-.95, -.3, 5.0, .26), (.1, .75, 5.02, .3), (.75, .5, 5.04, .32))]
        V = sdf(prims, .03, 66, 'plaster')
        p = S.parts[-1]
        paint(p, lambda q: ramp((q[:, 2]-4.75)/.7+.12*waves(q, 4, 2), '#b8cce8', '#eef3fc', '#fffdf6'))
    # burst earth and stones at the foot
    gz = turf(1.0, .95, .16, 4, n=70, L=.18, hole=lambda x, y: math.hypot(x, y) < .4)
    for i in range(7):
        a = i*TAU/7+.3
        P = path([(.2*math.cos(a), .2*math.sin(a), .22), (.42*math.cos(a+.15), .42*math.sin(a+.15), .24), (.66*math.cos(a+.3), .66*math.sin(a+.3), .1), (.82*math.cos(a+.3), .82*math.sin(a+.3), -.05)], 14)
        sweep(P, lambda t, q: (.085-.06*t)*(1+.08*np.sin(q*5+t*9)), 'leaf', 12, lambda t, q: ramp(.3+.3*np.sin(q*5+t*9)+.2*t, '#4a4a26', '#5f7a34'))
        rock(.16+.05*(i % 3), .15, .12, (.55*math.cos(a+.75), .55*math.sin(a+.75), .06), 'stone#7f7a70', (0, 0, i*40), sub=2)
    for i in range(3):       # spare magic beans
        blob(.03, (.62+.07*i, -.5+.03*i*(-1)**i, gz(.62+.07*i, -.5)+.012), 'gloss'+('#8a5ad8', '#3aa8c8', '#d8709a')[i], (1.4, .9, .8), n=.05, sub=2)


@asset('nature', 'firefly-jar-glowing', FF+' visual-novel life-sim', 'magic lantern night', 27000)
def _():
    lathe([(0, .002), (.04, .003), (.047, 0), (.053, .004), (.056, .012), (.0565, .055), (.056, .098), (.052, .11), (.0455, .118), (.0435, .123), (.0435, .131), (.0455, .133), (.0455, .136), (.042, .137), (.0425, .13)], m='glass', seg=56)
    # embossed oval and seams on the glass
    for s in sides():
        tube([(.0568*math.sin(.42*math.cos(t)), s*-.0568*math.cos(.42*math.cos(t)), .058+.028*math.sin(t)) for t in np.arange(36)*TAU/36], .0008, 'glass', 6, 0, True)
    lathe([(0, .1365), (.0445, .1365), (.0475, .1355), (.0482, .133), (.0482, .124), (.0475, .1225), (.0465, .1225)], m='brass', seg=112, flute=(56, .012))
    lathe([(0, .1366), (.035, .1366), (.0365, .1385), (.038, .1366)], m='brass', seg=44)
    for i in range(9):
        r, a = (0, 0) if i == 0 else (.013 if i < 4 else .025, i*TAU/(3 if i < 4 else 5))
        cyl(.0021, .0006, (r*math.cos(a), r*math.sin(a), .1366), 'black', seg=12, b=0)
        torus(.0023, .0004, (r*math.cos(a), r*math.sin(a), .1368), 'brass', seg=12, seg2=4)
    # twine round the neck with a bow and tag, wire bail
    for k in range(4):
        twist([(.0463*math.cos(t), .0463*math.sin(t), .1115+.0026*k) for t in np.linspace(0, TAU, 17)], .0013, 'rope#b89a68', turns=26)
    for s in sides():
        tube([(0, -.047, .116), (s*.012, -.053, .124), (s*.021, -.053, .117), (s*.011, -.052, .1115), (0, -.0475, .116)], .0011, 'rope#b89a68', 6, 5); tube([(0, -.047, .116), (s*.006, -.054, .102), (s*.011, -.058, .088)], .0011, 'rope#b89a68', 6, 4)
        coil((s*.0475, 0, .1295), (s*.054, 0, .1295), .0022, .0007, 3, 'steel')
    with at(.013, -.0595, .073, (6, 12, 0)):
        extr([(-.009, -.015), (.009, -.015), (.009, .01), (.005, .015), (-.005, .015), (-.009, .01)], .0007, m='paper#d8bc88', b=0, holes=[circ(.0016, 8, y=.0105)])
        text('GLOW', .0042, (0, -.0004, -.004), 'paint#5a3a20', t=.0003)
    tube([(-.0535, 0, .1295), (-.058, 0, .15), (-.05, 0, .182), (-.026, 0, .206), (0, 0, .213), (.026, 0, .206), (.05, 0, .182), (.058, 0, .15), (.0535, 0, .1295)], .0011, 'steel', 8, 6)
    lathe([(0, -.02), (.0035, -.02), (.0048, -.015), (.0052, 0), (.0048, .015), (.0035, .02), (0, .02)], (0, 0, .2125), 'wood#8a5a34', 18, axis='x')
    # terrarium floor: moss, pebbles, fern, twig, tiny mushrooms
    p = sheet(lambda u, v: (.0508*v*math.cos(u*TAU), .0508*v*math.sin(u*TAU), .0105+.0055*(1-v*v)+.0018*math.sin(v*9+u*19)), 48, 12, 'fur~.05', 0, soft=80)
    paint(p, lambda q: ramp(.5+.5*waves(q*20, 5, 3), '#2f4a1c', '#55782c', '#86a848'))
    B = []
    for i in range(170):
        a, r = i*2.4, .047*math.sqrt(i/170)
        B.append(((r*math.cos(a), r*math.sin(a), .012), (rand(-.6, .6), rand(-.6, .6), 1), (math.cos(a), math.sin(a), .2), rand(.004, .009), .0011, .2, .1))
    blades(B, cols=('#3f6424', '#b0d060'), nu=2)
    for i in range(3):
        a = 1.9+i*.5
        plume([(-.018, .012, .013), (-.018+.012*math.cos(a), .012+.01*math.sin(a), .036), (-.018+.026*math.cos(a), .012+.018*math.sin(a), .046)], .011, 9, w=.004, r=(.0007, .0003)) if i else plume([(-.018, .012, .013), (-.02, .014, .045), (-.012, .008, .066)], .012, 11, w=.004, r=(.0007, .0003))
    tw = path([(-.036, -.01, .014), (-.012, -.004, .038), (.012, .006, .062), (.03, .01, .092)], 14)
    sweep(tw, lambda t, a: (.0028-.0018*t)*(1+.12*np.sin(a*4+t*20)), 'bark#5a4634', 10)
    tube([tw[7], tw[7]+[.004, -.012, .008], tw[7]+[.002, -.02, .018]], [.0016, .0011, .0005], 'bark#5a4634', 7, 3)
    for x, y, h in ((.024, -.02, .014), (.03, -.012, .009), (.017, -.027, .008)):
        rod((x, y, .012), (x, y, .012+h), .0011, 'plaster#f0e6d0', seg=8); lathe([(0, .004), (.003, .003), (.0048, 0), (.002, .0004), (0, .0004)], (x, y, .0115+h), 'gloss#c83a2a', 16)
    for i in range(9):
        a = i*2.4+.6
        rock(.007, .006, .004, (.043*math.cos(a), .043*math.sin(a), .0125), 'stone#8a857a', (0, 0, i*50), sub=1)
    # fireflies: dark wing cases, amber head, lit tail, some perched
    F = [(.012, -.018, .05), (-.024, -.012, .07), (.02, .018, .082), (-.008, .024, .058), (.0, -.03, .086), (-.03, .012, .092), (.032, -.008, .064), (.006, .004, .104)]
    F = [(q, None) for q in F]+[(tuple(tw[9]+[0, 0, .003]), 1), (tuple(tw[4]+[0, 0, .0033]), 1)]
    for i, (q, perch) in enumerate(F):
        with at(*q, rot=(rand(-25, 25), rand(-20, 20), i*67) if not perch else (-24, 0, -70), s=1.45):
            ball(.0021, (0, .0036, -.0002), 'glow#e4ff50*4', s=(1.25, 1.7, 1.1), seg=14, rows=9)
            ball(.0019, (0, 0, 0), 'black', s=(1, 1.5, .8), seg=12, rows=7); ball(.0014, (0, -.0032, .0002), 'gloss#c8582a', s=(1.15, .9, .8), seg=10, rows=6)
            for s in sides():
                tube([(s*.0005, -.0042, .0004), (s*.0014, -.006, .0012), (s*.0022, -.0072, .001)], .00018, 'black', 4, 2)
                leaf(.0068, .0026, (s*.0006, -.0016, .0012), 'gloss#3a2418', (0, -24 if not perch else -4, 90-s*(48 if not perch else 9)), droop=.05, t=.0002)
                if not perch:
                    leaf(.0095, .0044, (s*.0006, -.0006, .0012), 'glass#e8f4ff', (0, -12, 90-s*78), droop=.05)
                for k in range(3):
                    tube([(s*.0012, -.002+.0016*k, -.0006), (s*.0026, -.0024+.002*k, -.001), (s*.0032, -.0026+.0022*k, -.0024)], .00016, 'black', 4, 2)
    for i in range(16):
        ball(rand(.0004, .0009), (rand(-.03, .03), rand(-.03, .03), rand(.03, .112)), 'glow#e8ff90*2.4', seg=7, rows=4)


@asset('fantasy', 'forest-shrine-mossy', FF+' dungeon-crawler', 'ancient altar spirit stone')
def _():
    m, m2 = 'stone#868a7e', 'stone#74786c'
    turf(1.75, 1.5, .06, 7, n=70, L=.24, hole=lambda x, y: abs(x) < 1.05 and abs(y) < .9)
    # stepped plinth from separate weathered blocks
    g = np.random.default_rng(3)
    for i in range(3):
        w, d = 2.2-.4*i, 1.75-.36*i
        z = .02+.17*i
        box(w-.1, d-.1, .16, (0, .1*i, z+.012), m2, b=.01)
        k = 5-i
        for s in sides():
            for j in range(k):
                x = -w/2+w*(j+.5)/k
                box(w/k-.012, .2, .17*g.uniform(.94, 1.0), (x, .1*i+s*(d/2-.1)+g.uniform(-.012, .012), z), m, (g.uniform(-.8, .8), g.uniform(-.8, .8), g.uniform(-1.5, 1.5)), b=.022)
            for j in range(k-2):
                y = -d/2+.2+(d-.4)*(j+.5)/(k-2)
                box(.2, (d-.4)/(k-2)-.012, .17*g.uniform(.94, 1.0), (s*(w/2-.1)+g.uniform(-.012, .012), .1*i+y, z), m, (g.uniform(-.8, .8), 0, g.uniform(-1.5, 1.5)), b=.022)
    # torii-like gate: tapered posts with carved bands
    for s in sides():
        with at(s*.52, .27, .53, (0, s*-1.6, 0)):
            box(.38, .38, .13, m=m, b=.025); box(.3, .3, .05, (0, 0, .13), m2, b=.012)
            box(.25, .25, 1.36, (0, 0, .17), m, b=.02, taper=.86)
            for z in (.42, 1.2):
                box(.27, .27, .05, (0, 0, z), m2, b=.012)
            for k in range(3):       # glowing runes cut in the face
                with at(0, -.1235+.004*k, .55+.2*k):
                    P = (((-.03, 0), (0, .05), (.03, 0), (0, -.05), (-.03, 0)), ((0, -.05), (0, .05), (.035, .015)), ((-.03, .05), (.03, .02), (-.03, -.015), (.03, -.05)))[(k+(s > 0)) % 3]
                    tube([(x, 0, z) for x, z in P], .0055, 'glow#5affc8*1.5', 6, 0)
    beam((-.86, .27, 1.88), (.86, .27, 1.9), .2, .17, m, (0, 0, 1))
    o = spline([(-1.12, .22), (-.8, .1), (0, .06), (.8, .1), (1.12, .22), (1.14, .3), (.8, .24), (0, .21), (-.8, .24), (-1.14, .3)], 5, True)
    extr(o, .46, (0, .27, 1.95), m2, b=.025, soft=40)
    extr(o*[1.05, .55]+[0, .17], .56, (0, .27, 1.96), m, b=.02, soft=40)
    box(.24, .1, .26, (0, .27, 1.94), m, b=.015)
    # sacred rope with tassels and folded paper
    P = path([(-.5, .1, 1.74), (-.25, .07, 1.62), (0, .055, 1.58), (.25, .07, 1.62), (.5, .1, 1.74)], 12)
    twist(P, .042, 'rope#d8bc7c', turns=6)
    for x in (-.32, -.1, .12, .34):
        z = 1.565+.36*x*x
        for k in range(16):
            a = k*TAU/16
            tube([(x+.012*math.cos(a), .06+.012*math.sin(a), z), (x+.024*math.cos(a), .06+.024*math.sin(a), z-.09), (x+.03*math.cos(a), .06+.03*math.sin(a), z-.17)], .0045, 'rope#d8bc7c', 5, 2)
        torus(.017, .006, (x, .06, z-.035), 'cloth#c83a34', seg=18, seg2=6)
    for x in (-.21, .01, .23):
        z = 1.56+.36*x*x
        for k in range(4):
            box(.06, .003, .065, (x+(.018 if k % 2 else -.018), .035-.006*k, z-.075-.055*k), 'paper#fbf8ee', (8 if k % 2 else -8, 14 if k % 2 else -14, 0), b=0)
    # altar with bowl, offerings and the spirit stone
    box(.62, .4, .06, (0, .1, .87), m, b=.02); box(.46, .28, .3, (0, .1, .57), m2, b=.02); box(.54, .34, .05, (0, .1, .53), m, b=.015)
    torus(.075, .006, (0, -.043, .72), 'glow#5affc8*1.4', axis='y', seg=28, seg2=5); extr(star(4, .06, .018), .006, (0, -.043, .72), 'glow#5affc8*1.4', b=0)
    lathe([(0, 0), (.06, 0), (.05, .02), (.1, .06), (.12, .1), (.11, .1), (.09, .065), (0, .04)], (0, .1, .93), 'bronze', 36)
    with node('spirit', 0, .1, 1.24):
        q = blob(.125, (0, 0, 0), 'glow#4ae8b8*1.2', (.85, .85, 1.25), n=.05, freq=2.5, sub=4)
        for i, (r, rot) in enumerate(((.2, (62, 10, 0)), (.245, (105, 35, 0)))):
            torus(r, .006, m='glow#a8ffe4*1.7', rot=rot, seg=56, seg2=6)
            with at(rot=rot):
                for k in range(3):
                    with at(*polar(r, k*TAU/3+i), s=.026):
                        hull([(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1.6), (0, 0, -1.6)], 'glow#d8fff4*1.8')
        for k in range(12):
            a = k*2.4
            ball(rand(.006, .012), (rand(.16, .34)*math.cos(a), rand(.1, .3)*math.sin(a), rand(-.2, .34)), 'glow#b8ffe8*2.2', seg=8, rows=5)
    # stone lanterns
    for s in sides():
        with at(s*.84, -.62, .19, (0, 0, s*4)):
            lathe([(0, 0), (.13, 0), (.135, .03), (.1, .06), (.055, .08), (.05, .2), (.056, .21), (.056, .235), (.05, .245), (.052, .34), (.09, .37), (.14, .4), (.145, .425), (0, .425)], m=m, seg=30, soft=35)
            for x in sides():
                for y in sides():
                    box(.034, .034, .13, (x*.066, y*.066, .425), m, b=.006)
            box(.09, .09, .1, (0, 0, .43), 'glow#8affd0*1.6', b=0)
            R = [np.c_[rrect(2*w_, 2*w_, w_*.12, 3), np.full(len(rrect(1, 1, .1, 3)), z)] for w_, z in ((.1, .55), (.21, .565), (.215, .59), (.13, .65), (.06, .7), (.04, .705))]
            loft(R, m2, soft=40); lathe([(0, 0), (.045, 0), (.03, .02), (.05, .05), (.035, .085), (0, .11)], (0, 0, .7), m, 20)
            mossy([(.05, .03, .68)], .07, n=5, h=.03)
    for x, y, c in ((-.22, -.26, '#c83a34'), (.2, -.3, '#e8e0cc')):
        lathe([(0, 0), (.035, 0), (.05, .03), (.052, .05), (.046, .05), (.03, .012), (0, .012)], (x, y, .53), 'ceramic'+c, 26)
        for k in range(5):
            ball(.018, (x+.02*math.cos(k*1.3), y+.02*math.sin(k*1.3), .568+.008*(k % 2)), 'skin#d86a3a' if c[1] == 'e' else 'plaster#f8f0e0', seg=12, rows=8)
    # moss and trailing ivy
    for x, y, z, r_ in ((-.72, .3, 2.3, .2), (.45, .2, 2.27, .22), (.92, .32, 2.32, .13), (-.9, -.5, .24, .15), (.55, -.68, .24, .16), (-.35, -.52, .41, .14), (.78, .35, .41, .15), (-.75, .1, .41, .13), (.0, -.8, .24, .17), (-.9, .5, .24, .2)):
        moss(r_, (x, y, z), (1, .8, .2))
    V = []
    for s in sides():
        for k in range(3):
            P = path([(s*(.56+.1*k), .03+.06*k, 2.1), (s*(.62+.08*k), -.02+.04*k, 1.8-.1*k), (s*(.6+.06*k), .06, 1.5-.25*k)], 16)
            tube(P, .006, 'bark', 5, 0)
            V += [(p, (s*rand(-.3, 1), rand(-1, .1), rand(-.6, .3)), (0, -1, .4), rand(.06, .1), .055, .3, .05) for p in P for _ in range(3)]
    blades(V[::2], cols=('#2c4a1e', '#7a9f42'), nu=3)
    foliage([(tuple(p), 0) for p, *_ in V[4::9]], .1, 12, .06, .04, tint=('#2f5a22', '#86ac48'))
    for x, y in ((-1.3, .55), (1.32, .5), (1.4, -.55), (-1.42, -.35)):
        foliage([((x, y, .24), 0)], .17, 22, .1, .035, tint=('#3a6a2a', '#9cc05a'))


@asset('nature', 'giant-lily-frog-throne', FF+' 3d-platformer', 'pond magic flower water')
def _():
    lathe([(0, -.03), (1.32, -.03), (1.36, 0), (1.36, .03), (1.32, .045), (0, .045)], m='soil#4a4030', seg=60)
    q = sheet(lambda u, v: (1.33*v*math.cos(u*TAU), 1.33*v*math.sin(u*TAU), .052+.006*math.sin(v*34)*(v < .97)), 80, 30, 'liquid', 0, soft=80)
    paint(q, lambda p: ramp(.5+.5*waves(p, 2.4, 3), '#123f4a', '#1f6a72', '#4aa0a0'))
    for i in range(20):
        a = i*TAU/20+.1
        rock(.2, .16, .12, (1.35*math.cos(a), 1.35*math.sin(a), .0), pick('stone#7d7a70', 'stone#6a6c64', 'stone#8a8272'), (0, 0, i*47), sub=2)

    def lily(x, y, r, a, z=.062):
        with at(x, y, z, (0, 0, a)):
            def f(u, v):
                t = .16+u*(TAU-.32)
                w = 1+.02*math.sin(t*9)*v
                rim = max(0, (v-.86)/.14)
                return r*v*w*math.cos(t)*(1-.03*rim), r*v*w*math.sin(t)*(1-.03*rim), .075*r*1.2*rim**1.6+.006*math.cos(t*17)*v+.012*math.sin(t*2+x*9)*v
            p = sheet(f, 84, 14, 'leaf', .01, soft=70)
            L = p.local
            t, k = np.arctan2(L[:, 1], L[:, 0]), np.hypot(L[:, 0], L[:, 1])/r
            vein = np.clip((np.cos(t*17)-.86)*9, 0, 1)*(k > .06)
            c = ramp(.2+.5*k+.12*waves(L/r, 6, 4), '#2a6a34', '#4c9a44', '#86c05a')
            c = c*(1-.55*vein[:, None])+lin('#c0e08a')*.55*vein[:, None]
            c = np.where((k > .965)[:, None], lin('#8a4a4a'), c)
            p.tint, p.mat = c, 'leaf#ffffff'
            for _ in range(5):
                b, d = rand(.4, 5.8), rand(.3, .8)*r
                ball(rand(.008, .018), (d*math.cos(b), d*math.sin(b), .018), 'gem#d8f4ff', s=(1, 1, .6), seg=12, rows=6)
    lily(0, 0, .74, -90, .066); lily(-.9, .52, .36, 40); lily(.86, .58, .33, 160); lily(.82, -.62, .3, 60); lily(-.72, -.74, .24, 200)

    def bloom(L, n0=11, cols=('#d8528a', '#f4a0c4', '#fde4ee')):
        for n, l, w, tl, z, k in ((n0, 1., .42, 16, 0, 0), (n0-1, .94, .4, 38, .02, .4), (n0-2, .8, .36, 58, .045, .8), (n0-4, .6, .3, 74, .06, 1)):
            for i in range(n):
                with at(0, 0, z*L, (0, 0, (i+.5*k)*360/n)):
                    with at(.1*L, 0, 0, (0, -tl, 0)):
                        def f(u, v, l=l, w=w):
                            x = 2*u-1
                            h = w*L/2*math.sin(math.pi*min(1, v*.9+.09))**.75*(1-.12*v)
                            return l*L*v, x*h, .16*L*x*x*math.sin(math.pi*min(1, v+.1))+.2*L*v*v-.02*L*math.cos(x*9)*v
                        p = sheet(f, 7, 9, 'leaf', .004, soft=80)
                        paint(p, lambda P, k=k: ramp(P[:, 0]/(l*L)*.55+.3*k+.05*np.sin(P[:, 1]*160/L), cols[2], cols[1], cols[0]))
    with at(0, .3, .1):
        bloom(.56)
        lathe([(0, .02), (.1, .02), (.14, .08), (.15, .13), (.13, .145), (0, .15)], m='leaf#e8b830', seg=52, flute=(26, .04))
        for i in range(34):
            a = i*2.4
            r = .13+.03*(i % 2)
            tube([(r*math.cos(a), r*math.sin(a), .1), (r*1.25*math.cos(a), r*1.25*math.sin(a), .19), (r*1.2*math.cos(a), r*1.2*math.sin(a), .23)], [.005, .005, .008], 'leaf#f4c838', 6, 2)
    with at(-.72, -.74, .09, s=.42):
        bloom(.42, 9, ('#e8c0f0', '#f8e8fa', '#ffffff')); ball(.07, (0, 0, .06), 'leaf#f0c040', s=(1, 1, .7), seg=18, rows=9)
    # the frog king
    with at(0, .17, .245, s=1.12):
        g, b_ = '#5a9e3c', '#e4e6b0'
        pr = [((0, .055, .13), None, (.125, .12, .125)), ((0, -.02, .115), None, (.105, .1, .105)), ((0, -.035, .29), None, (.125, .11, .078)), ((0, -.02, .22), None, (.09, .08, .06))]
        for s in sides():
            pr += [((s*.068, -.045, .352), None, (.04, .04, .042)), ((s*.1, .07, .07), (s*.185, -.04, .115), .062, .05), ((s*.185, -.04, .115), (s*.15, -.02, .025), .045, .026), ((s*.15, -.02, .022), (s*.19, -.15, .014), .024, .016),
                   ((s*.095, -.05, .2), (s*.135, -.115, .12), .034, .026), ((s*.135, -.115, .12), (s*.105, -.17, .05), .024, .017)]
        V = sdf(pr, .022, 74, 'gloss')
        p = S.parts[-1]

        def skin_(P):
            x, y, z = P.T
            c = ramp(.5+.5*waves(P, 14, 5), '#3f7e2a', '#6cb040')
            sp = np.clip((waves(P, 26, 9)-.42)*5, 0, 1)*(z > .1)*(y > -.12)
            c = c*(1-sp[:, None])+lin('#2c5a1c')*sp[:, None]
            fr = np.clip((-y-.06-.35*np.maximum(0, z-.3))*22, 0, 1)*np.clip((.29-z)*30, 0, 1)*np.clip((.095-np.abs(x))*40, 0, 1)
            return c*(1-fr[:, None])+lin(b_)*fr[:, None]
        paint(p, skin_)
        for s in sides():
            for foot, L_, hh in (((s*.19, -.15, .012), .07, 1), ((s*.105, -.17, .045), .045, 0)):
                for k in (-1, 0, 1):
                    a = math.radians(-90+k*32+s*12)
                    e = A(foot)+[L_*math.cos(a), L_*math.sin(a), -.006 if hh else -.012]
                    tube([foot, (A(foot)+e)/2+[0, 0, .004], e], [.012, .008, .007], 'gloss'+g, 9, 3); ball(.0115, e, 'gloss#86c458', s=(1, 1, .6), seg=12, rows=7)
            e = A((s*.074, -.068, .366))
            with aim(e, (s*.38, -1, .12)):
                ball(.031, (0, 0, 0), 'gloss#e8b428', seg=26, rows=16); ball(.017, (0, 0, .0195), 'gloss#0c0c0a', s=(1.35, .8, .72), seg=18, rows=10); ball(.0045, (-.008, .008, .0305), 'gloss#ffffff', seg=10, rows=6)
            tube([(s*.043, -.085, .372), (s*.06, -.088, .393), (s*.084, -.078, .397), (s*.104, -.052, .384)], .0065, 'gloss'+g, 9, 5)
            ball(.0035, (s*.014, front(V, s*.014, .318)-.0005, .318), 'black', s=(1, .5, .8), seg=8, rows=5)
        tube([(x, front(V, x, .272+.9*x*x)-.0012, .272+.9*x*x) for x in np.linspace(-.1, .1, 17)], [.0015]+[.0036]*4+[.0015], 'gloss#27481a', 7, 0)
        with at(0, -.01, .372, (-6, 0, 6)):
            lathe([(.052, 0), (.058, 0), (.06, .004), (.058, .008), (.058, .02), (.06, .024), (.058, .028), (.052, .028)], m='gold', seg=44)
            for i in range(8):
                with at(rot=(0, 0, 45*i)):
                    extr([(-.018, 0), (.018, 0), (.006, .03), (0, .048), (-.006, .03)], .005, (0, -.0565, .024), 'gold', b=.001); ball(.006, (0, -.0565, .075), 'gold', seg=12, rows=8)
                    ball(.0055, (0, -.059, .014), 'gem#d83048' if i % 2 else 'gem#3a78e0', s=(1, .6, 1.1), seg=12, rows=7)
            lathe([(0, .055), (.03, .05), (.05, .024), (.05, .01), (0, .01)], m='cloth#8a1a3a', seg=26)
        # sceptre: a dandelion wand
        rod((.118, -.2, .03), (.108, -.165, .36), .0045, 'gold', seg=10); ball(.02, (.1075, -.163, .372), 'gem#f0a0d0', seg=18, rows=12); torus(.021, .0035, (.1075, -.163, .372), 'gold', axis='y', seg=24, seg2=6)
    # reeds, cattails and a dragonfly
    for x, y in ((-1.12, .12), (1.14, .05), (-.35, 1.12)):
        blades([((x+rand(-.08, .08), y+rand(-.08, .08), .02), (rand(-.25, .25), rand(-.2, .2), 1), (0, -1, .1), rand(.6, 1.1), .035, .06, .05) for _ in range(11)], cols=('#3a5c26', '#9ab44e'), nu=5)
        for k in range(3):
            h = rand(.8, 1.15)
            e = (x+rand(-.1, .1), y+rand(-.07, .07))
            tube([(x, y, 0), (*e, h)], .007, 'leaf#7a8f3e', 6, 0)
            with at(*e, h):
                lathe([(0, 0), (.02, .004), (.024, .015), (.024, .13), (.018, .145), (0, .15)], m='fur~.2#5e3a22', seg=18); rod((0, 0, .15), (0, 0, .21), .003, 'leaf#b09a5a')
    with at(.62, -.3, .78, (0, 10, 30)):
        tube([(0, .14, .01), (0, .02, 0), (0, -.02, .002)], [.004, .0055, .011], 'gloss#2a8ac0', 9, 3)
        for s in sides():
            ball(.0085, (s*.007, -.035, .004), 'gem#3ac08a', seg=12, rows=8)
            for y, a in ((-.012, 12), (.008, -14)):
                leaf(.14, .032, (0, y, .008), 'glass#d8f0ff', (0, -8, (0 if s > 0 else 180)+s*a), droop=.05, fold=.05)


@asset('nature', 'crystal-geode-split', 'survival-crafting colony-sim puzzle-platformer', 'amethyst mineral cave gem')
def _():
    rq = lambda a: .5*(1+.06*np.sin(a*3)+.05*np.sin(a*5+1)+.022*np.sin(a*11))

    def half(at_, rot, k, n, sd):
        with at(*at_, rot, k):
            m = 96
            a = np.arange(m)*TAU/m
            g = np.random.default_rng(sd)
            w = lambda e, s: 1+.05*np.sin(a*4+e*5+s)+.03*np.sin(a*9-e*7+s)
            E = np.linspace(0, math.pi/2*.985, 15)
            out = [np.c_[rq(a)*np.cos(a)*math.cos(e)**.8*w(e, sd), rq(a)*.9*np.sin(a)*math.cos(e)**.8*w(e, sd), np.full(m, -.44*math.sin(e))*w(e, sd+2)] for e in E]
            p = loft(out[::-1], 'stone', soft=80, caps=False)
            paint(p, lambda q: ramp(.5+.5*waves(q, 6, sd), '#3a3430', '#5f564c', '#857a6c'))
            # agate bands on the sawn rim, then the druse
            bands = ((1, '#5a5048'), (.965, '#c8b8a8'), (.945, '#8a6a9a'), (.915, '#ece4f0'), (.895, '#a898b8'), (.87, '#f4f0f6'), (.845, '#8a68b8'), (.81, '#5a2f94'))
            R = [np.c_[rq(a)*np.cos(a)*q*w(0, sd), rq(a)*.9*np.sin(a)*q*w(0, sd), np.full(m, .001-.05*max(0, .9-q))] for q, _ in bands]
            for (r0, r1), (_, c) in zip(zip(R, R[1:]), bands[1:]):
                i = np.arange(m)
                j = (i+1) % m
                V = np.vstack([r0, r1])
                emit(V, np.vstack([np.c_[i, j, j+m], np.c_[i, j+m, i+m]]), 'gloss'+c, soft=60)
            E = np.linspace(0, math.pi/2*.98, 9)
            q = loft([np.c_[r_*np.cos(a), r_*.9*np.sin(a), z] for r_, z in ((rq(a)*.81*math.cos(e)**.8, np.full(m, -.004-.36*math.sin(e))) for e in E)], 'gem#5a2a9a', caps=False, soft=30)
            q.F = q.F[:, ::-1]
            H = np.arange(6)*TAU/6
            for i in range(n):
                e, b = math.asin(min(1, ((i+.5)/n)**.75))*.98, i*2.39996+g.uniform(-.1, .1)
                r_ = float(rq(b))*.8*math.cos(e)**.8
                c = A((r_*math.cos(b), r_*.9*math.sin(b), -.01-.35*math.sin(e)))
                d = unit(A((0, 0, .12))-c+g.normal(0, .07, 3))
                L = g.uniform(.07, .17)*(1.45 if e > .8 else .9)
                rr = L*g.uniform(.2, .3)
                with aim(c-d*.02, d, g.uniform(0, 60)):
                    tl = g.uniform(-.25, .25, 2)*rr
                    V = np.vstack([np.c_[rr*.9*np.cos(H), rr*.9*np.sin(H), np.zeros(6)], np.c_[rr*np.cos(H), rr*np.sin(H), np.full(6, L*.72)+g.uniform(-.05, .05, 6)*L], [[tl[0], tl[1], L*1.08]]])
                    pp = hull(V, 'gem')
                    c0, c1 = pick(('#4a1a8a', '#b078f0'), ('#5a28a8', '#d8b0fa'), ('#3f1678', '#9a5ae0'))
                    paint(pp, lambda P: ramp(P[:, 2]/L, c0, c1))
    half((-.12, .06, .47), (50, 6, 8), 1, 150, 1)
    half((.72, -.42, .3), (28, -20, -30), .55, 60, 6)
    # matrix, chips and loose points
    for x, y, s_ in ((-.62, -.42, .16), (.28, -.62, .12), (-.66, .32, .2), (.36, .36, .22), (-.3, -.62, .08), (.05, -.72, .06), (1.05, -.05, .1)):
        rock(s_*1.2, s_, s_*.75, (x, y, 0), 'stone#5f564c', (0, 0, x*200), sub=2)
    for i in range(9):
        a = i*2.4
        with at(-.05+.62*math.cos(a)*.8, -.5+.22*math.sin(a), .022, (90, 0, rand(0, 360)), .06):
            H = np.arange(6)*TAU/6
            hull(np.vstack([np.c_[.3*np.cos(H), .3*np.sin(H), np.full(6, z)] for z in (-.5, .45)]+[[[0, 0, 1], [0, 0, -.95]]]), 'gem'+pick('#7a3ac8', '#a868ec', '#c89cf4'))


@asset('buildings', 'treehouse-rope-ladder', FF+' life-sim', 'kids forest cabin tree')
def _():
    gz = turf(2.1, 2.0, .16, 8, n=80, L=.26, hole=lambda x, y: math.hypot(x, y) < .5)
    bk = lambda t, a: ramp(.45+.25*np.sin(a*11+t*16)+.2*np.sin(a*5-t*9), '#3a2c20', '#64503e', '#8a7460')

    def limb(P, r, n=22, seg=16):
        ph = rand(0, 6)
        q = path(P, n)
        sweep(q, lambda t, a: np.interp(t, np.linspace(0, 1, len(r)), r)*(1+.06*np.sin(a*7+t*8+ph)+.035*np.sin(a*12-t*15)), 'bark', seg, bk)
        return q
    q = path([(0, 0, -.05), (.04, .02, .6), (-.05, 0, 1.6), (0, .05, 3.0), (.05, 0, 4.2), (0, .05, 5.0)], 44)
    sweep(q, lambda t, a: np.interp(t, [0, .04, .1, .3, .7, 1], [.72, .56, .44, .37, .3, .12])*(1+.26*np.maximum(0, 1-t*8)*np.cos(a*5+.5)+.06*np.sin(a*11+t*9)+.04*np.sin(a*19-t*14)), 'bark', 40, bk)
    for i in range(5):
        a = i*TAU/5+.4
        limb([(.35*math.cos(a), .35*math.sin(a), .25), (.75*math.cos(a+.1), .75*math.sin(a+.1), .13), (1.25*math.cos(a+.25), 1.2*math.sin(a+.25), .02)], [.16, .1, .03], 12, 12)
    T = []
    for a, z, l, h in ((.3, 3.55, 1.5, .8), (1.5, 3.7, 1.35, .9), (2.6, 3.5, 1.5, .8), (3.7, 3.8, 1.3, .9), (4.9, 3.75, 1.35, .85), (5.7, 4.2, 1.0, .9), (.9, 4.4, .9, 1.0), (3.1, 4.5, .9, 1.0)):
        o = A((math.cos(a), math.sin(a), 0))
        b = limb([q[-14]*[1, 1, 0]+[0, 0, z], o*l*.4+[0, 0, z+h*.35], o*l*.75+[0, 0, z+h*.7], o*l+[0, 0, z+h]], [.14, .1, .06, .02], 16, 12)
        T += [b[-1], b[-5]]
        for s in sides():
            d = unit(o+A((-o[1], o[0], 0))*s*.9+[0, 0, .5])
            c = limb([b[8], b[8]+d*.28, b[8]+d*.55], [.05, .03, .012], 8, 8)
            T.append(c[-1])
    T.append(q[-1])
    foliage([((float(t[0]), float(t[1]), float(t[2])) if np.ndim(t[0]) == 0 else tuple(t[0]), 0) for t in T], .6, 70, .22, .13, flat=.8, tint=('#33642a', '#96c052'))
    # deck: joists, braces, separate boards
    z0 = 2.1
    for s in sides():
        beam((s*.9, -1.5, z0-.08), (s*.9, 1.3, z0-.08), .12, .16, 'walnut', (0, 0, 1))
        for y in sides():
            beam((s*1.28, y*1.12-.1, z0-.1), (s*.22, y*.2, 1.05), .11, .11, 'walnut', (0, 1, 0))
            bolt((s*1.2, y*1.12-.1-.06, z0-.17), (0, -1, 0), .02, 'iron')
    for y in (-1.35, -.1, 1.15):
        beam((-1.42, y, z0-.05), (1.42, y, z0-.05), .1, .1, 'walnut', (0, 0, 1))
    for i in range(17):
        x = -1.4+.175*i
        box(.166, 2.8+rand(-.06, .06), .05, (x, -.1+rand(-.03, .03), z0), 'wood#a57c4e', (0, 0, rand(-.4, .4)), b=.008)
        for y in (-1.35, 1.15):
            rivet((x, y, z0+.05), (0, 0, 1), .011, 'iron')
    # cabin: lapped boards, shingle roof
    with at(.28, .33, z0+.05):
        W, D, H = 1.9, 1.55, 1.25
        c = 'wood#b08a60'
        for i in range(9):
            z = .008+.139*i
            for s in sides():
                box(.035, D, .15, (s*(W/2), 0, z), c, (0, s*-5, 0), b=.004)
            box(W, .035, .15, (0, D/2, z), c, (5, 0, 0), b=.004)
            for s in sides():
                box(.6, .035, .15, (s*.65, -D/2, z), c, (-5, 0, 0), b=.004)
        box(.7, .035, .26, (0, -D/2, 1.0), c, b=.004)
        for x in sides():
            for y in sides():
                box(.1, .1, H+.02, (x*(W/2), y*(D/2), 0), 'walnut', b=.01)
        # gable ends
        for s in sides():
            extr([(-D/2-.02, 0), (D/2+.02, 0), (0, .64)], .05, (s*(W/2-.01), 0, H), c, 'yz', b=0)
            for k in range(4):
                z = .13*k+.02
                w = (D+.04)*(1-z/.64)
                box(.012, w, .01, (s*(W/2+.018), 0, H+z), 'walnut', b=0)
        ang = math.degrees(math.atan2(.68, D/2))
        LL = math.hypot(D/2, .68)+.22
        for s in sides():
            with at(0, 0, H+.7, (0, 0, 0 if s < 0 else 180)):
                with at(rot=(ang, 0, 0)):
                    box(W+.36, LL, .035, (0, -LL/2, -.05), 'walnut', b=.006)
                    for r_ in range(8):
                        y = -LL+.02+.128*r_
                        for k in range(11):
                            w = (W+.4)/11
                            x = -(W+.4)/2+w*(k+.5)+(w/2 if r_ % 2 else 0)-.02
                            if abs(x) < (W+.44)/2:
                                box(w*.93, .2, .02, (x, y+.08, -.012+rand(-.003, .003)), pick('wood#5a6f5c', 'wood#4f6452', 'wood#677c62'), (-5+rand(-1.5, 1.5), 0, rand(-2, 2)), b=.004)
        beam((-W/2-.22, 0, H+.725), (W/2+.22, 0, H+.725), .13, .05, 'walnut')
        # door ajar, lit inside
        box(.62, .02, .96, (0, -D/2+.07, 0), 'glow#ffc870*.9', b=0)
        with node('door', -.31, -D/2-.02, .01, (0, 0, -28)):
            for i in range(4):
                box(.146, .035, .95, (.078+.152*i, 0, 0), 'wood#3f6a86', b=.006)
            for z in (.16, .72):
                box(.58, .018, .07, (.305, -.026, z), 'wood#34586f', b=.004); box(.22, .01, .03, (.12, -.038, z+.02), 'blackiron', b=.002)
            beam((.06, -.026, .22), (.55, -.026, .74), .06, .018, 'wood#34586f', (0, -1, 0)); ball(.024, (.55, -.045, .48), 'brass', seg=16, rows=10)
            extr(star(5, .06, .025), .012, (.305, -.034, .56), 'paint#f0c840', b=.002)
        for s in sides():
            box(.05, .07, 1.0, (s*.345, -D/2-.012, 0), 'walnut', b=.006)
        box(.76, .08, .06, (0, -D/2-.012, 1.0), 'walnut', b=.006)
        for p_, r_ in (((-.65, -D/2-.03, .5), 0), ((-W/2-.03, 0, .5), -90)):
            window(.38, .44, p_, (0, 0, r_), frame='wood#e8e0cc', lit='glow#ffd078*1.1')
            with at(*p_, (0, 0, r_)):
                for s in sides():
                    box(.13, .02, .46, (s*.285, -.012, 0), 'wood#3f6a86', b=.005)
                    for k in range(5):
                        box(.1, .008, .012, (s*.285, -.024, .07+.08*k), 'wood#34586f', b=0)
        with at(.65, -D/2-.05, .82):       # name board
            box(.34, .025, .15, m='pine', b=.006, rot=(0, -4, 0)); text('FORT', .075, (0, -.014, .037), 'paint#c83a2a', t=.006)
    # railings of rough poles and rope netting
    rl = ([(-1.4, 1.25, z0), (-1.4, .4, z0), (-1.4, -.5, z0), (-1.4, -1.43, z0), (-1.02, -1.43, z0)], [(-.34, -1.43, z0), (.5, -1.43, z0), (1.4, -1.43, z0), (1.4, -.6, z0)])
    for P in rl:
        P = A(P)
        for p in P:
            tube([p-[0, 0, .012], p+[rand(-.015, .015), 0, .35], p+[0, 0, .7]], [.038, .034, .036], 'bark#7a624a', 10, 2); lathe([(0, .012), (.03, 0), (0, -.004)], tuple(p+[0, 0, .7]), 'wood#c8a070', 12)
        for z in (.35, .63):
            tube([p+[0, 0, z+rand(-.015, .015)] for p in P], .026, 'bark#7a624a', 9, 0)
        for a, b in zip(P, P[1:]):
            L = np.linalg.norm(b-a)
            u = (b-a)/L
            k = int(L/.13)
            for i in range(k):
                x = L*i/k
                tube([a+u*x+[0, 0, .05], a+u*min(L, x+.3)+[0, 0, .35]], .0055, 'rope', 5, 0); tube([a+u*min(L, x+.3)+[0, 0, .05], a+u*x+[0, 0, .35]], .0055, 'rope', 5, 0)
            for q_ in (a, b):
                twist([q_+[.04, 0, .33], q_+[0, .045, .35], q_+[-.04, 0, .37], q_+[0, -.045, .36], q_+[.04, 0, .345]], .009)
    # rope ladder with knotted rungs
    for s in sides():
        twist([(-.68+s*.22, -1.46, z0+.1), (-.68+s*.22, -1.54, z0-.1), (-.68+s*.225, -1.56, 1.1), (-.68+s*.23, -1.55, .1)], .02, 'rope#c0a06c', turns=20)
    for i in range(8):
        z = .27+.235*i
        tube([(-.95, -1.558, z+.008), (-.68, -1.56, z-.004), (-.41, -1.558, z+.006)], .024, 'wood#c8a070', 12, 3)
        for s in sides():
            torus(.03, .012, (-.68+s*.225, -1.558, z), 'rope#c0a06c', axis='x', seg=16, seg2=7)
    # bucket on a pulley, lantern, bunting
    beam((1.05, -.5, z0+1.5), (1.62, -1.0, z0+1.52), .07, .07, 'walnut')
    with at(1.6, -.98, z0+1.4):
        torus(.05, .014, m='iron', axis='y', seg=24, seg2=8); rod((0, -.03, 0), (0, .03, 0), .012, 'iron')
    tube([(1.65, -.98, z0+1.4), (1.65, -.98, 1.42)], .009, 'rope', 7, 0)
    with at(1.65, -.98, 1.1):
        lathe([(0, 0), (.1, 0), (.13, .2), (.12, .2), (.092, .012), (0, .012)], m='pine', seg=26)
        for z, r in ((.04, .108), (.15, .125)):
            torus(r, .006, (0, 0, z), 'iron', seg=30, seg2=6)
        tube([(-.125, 0, .19), (-.08, 0, .3), (0, 0, .33), (.08, 0, .3), (.125, 0, .19)], .005, 'iron', 7, 4)
        for i in range(6):
            ball(.04, (.055*math.cos(i*1.1), .055*math.sin(i*1.1), .19), 'gloss#c8342a', s=(1, 1, .9), seg=14, rows=9)
    P = path([(-1.4, -1.45, z0+.72), (-.2, -1.3, z0+1.05), (.9, -.9, z0+1.35)], 13)
    tube(P, .005, 'rope', 5, 0)
    for i, p in enumerate(P[1:-1]):
        extr([(-.06, 0), (.06, 0), (0, -.13)][::-1], .003, tuple(p), 'cloth'+('#d8503a', '#f0c040', '#3a8ab0', '#6aa84a')[i % 4], b=0, rot=(rand(-12, 12), 6, 12))


@asset('nature', 'moonflower-glowing-night', FF+' farming-sim', 'magic plant bioluminescent')
def _():
    p = blob(.5, (0, 0, .0), 'stone', (1, .86, .28), n=.14, freq=3, sub=5, seed=5)
    paint(p, lambda q: ramp(.5+.5*waves(q, 9, 4)+.25*(q[:, 2] > .09), '#2a3038', '#48525c', '#5f7a78'))
    for i in range(6):
        a = i*TAU/6+.3
        rock(.2, .17, .13, (.46*math.cos(a), .4*math.sin(a), -.02), 'stone#46505a', (0, 0, i*60), sub=2)

    def bloom(L, c):
        """Trumpet petals fused into a star, with glowing veins and stamens."""
        n = 6
        for layer, (l, tl, w, k) in enumerate(((1., 22, .52, .0), (.82, 44, .44, .5))):
            for i in range(n):
                with at(0, 0, .01+.02*L*layer, (0, 0, (i+k)*60)):
                    with at(.05*L, 0, 0, (0, -tl, 0)):
                        def f(u, v, l=l, w=w):
                            x = 2*u-1
                            h = w*L/2*math.sin(math.pi*min(1, v*.93+.05))**.7*(1-.25*v)
                            return l*L*v, x*h, .1*L*x*x+.28*L*v*(1-v)*1.2-.3*L*v**3+.01*L*math.sin(v*22+x*4)*abs(x)
                        p = sheet(f, 8, 12, 'leaf', .0025, soft=80)
                        paint(p, lambda P: ramp(P[:, 0]/(l*L)*1.05, '#fdfcff', c[0], c[1]))
                        tube([(l*L*v, 0, f(.5, v)[2]+.004) for v in np.linspace(.05, .88, 9)], [.0035, .0008], 'glow'+c[0]+'*1.7', 5, 0)
                        for s in sides():
                            tube([A(f(.5+s*.32*min(1, v*1.7)*.6, v))+[0, 0, .003] for v in np.linspace(.08, .7, 7)], [.002, .0006], 'glow'+c[0]+'*1.5', 5, 0)
        lathe([(0, 0), (.05*L, 0), (.085*L, .05*L), (.08*L, .1*L), (0, .1*L)], m='glow'+c[0]+'*1.3', seg=24)
        for k in range(9):
            a = k*TAU/9
            r = .2+.05*(k % 2)
            e = A((r*L*math.cos(a), r*L*math.sin(a), (.52-.08*(k % 2))*L))
            tube([(.04*L*math.cos(a), .04*L*math.sin(a), .05*L), e*[.55, .55, .7], e], .0028, 'glow#fff4b8*1.4', 5, 3); ball(.011, e, 'glow#fff0a0*2.3', s=(1, 1, 1.3), seg=10, rows=7)
    C = {'b': ('#8ed4ff', '#2a5ac8'), 'v': ('#c8a4ff', '#6a34c8'), 'g': ('#90ffe0', '#1f9a90')}
    for x, y, h, b, c, L, yaw in ((.02, .06, .98, .14, 'b', .24, 10), (-.2, -.04, .68, -.2, 'v', .2, -30), (.24, -.06, .52, .16, 'g', .185, 35), (.02, .24, .8, -.12, 'b', .18, -10)):
        P = path([(x, y, .08), (x+b*.15, y, .08+h*.45), (x+b*.7, y-.02, .08+h*.85), (x+b, y-.07, .08+h)], 20)
        sweep(P, lambda t, a: (.018-.006*t)*(1+.12*np.sin(a*5+t*12)), 'leaf', 12, lambda t, a: ramp(t+.15*np.sin(a*5+t*12), '#1c3f40', '#3f8a7c'))
        with at(*P[-1], (38, 0, yaw)):
            for k in range(5):
                leaf(.07, .03, (0, 0, -.012), 'leaf#2f6a60', (0, -30, 72*k), droop=.5, t=.002)
            bloom(L, C[c])
        for k in range(5):
            q = P[3+3*k]
            a = k*2.4+x*9
            l = rand(.2, .28)*(1.1-.13*k)

            def lf(u, v, q=q, a=a, l=l):
                X = 2*u-1
                w = l*.24*math.sin(math.pi*min(1, v*.93+.05))**.8
                o, s = A((math.cos(a), math.sin(a), 0)), A((-math.sin(a), math.cos(a), 0))
                return q+o*l*v+s*X*w+A((0, 0, .45*l*v-.75*l*v*v+.18*l*abs(X)*w/l*2+.004*math.sin(v*20)*abs(X)))
            f = sheet(lf, 8, 12, 'leaf', .002, soft=80)
            uv = A([(2*(i % 9)/8-1, (i//9)/12) for i in range(117)]*2)
            if len(f.V) == 234:
                f.tint = ramp(np.clip(.25+.45*uv[:, 1]+.35*(np.abs(uv[:, 0]) < .1), 0, 1), '#173a3e', '#2c6c68', '#62b8a4'); f.mat = 'leaf#ffffff'
            tube([A(lf(.5, v))+[0, 0, .003] for v in np.linspace(.03, .9, 8)], [.0022, .0006], 'glow#5ad8d0*1', 5, 0)
    with at(-.33, .13, .1):       # closed bud
        P = path([(0, 0, 0), (-.03, 0, .2), (-.02, -.01, .4)], 12)
        tube(P, .009, 'leaf#2c6c68', 9, 0)
        with at(*P[-1], (12, 0, 0)):
            sweep(path([(0, 0, 0), (0, 0, .05), (0, 0, .12), (0, 0, .16)], 20), lambda t, a: np.interp(t, [0, .3, .7, 1], [.012, .034, .024, .002])*(1+.12*np.cos(a*3+t*7)), 'leaf', 24, lambda t, a: ramp(t+.15*np.cos(a*3+t*7), '#2c6c68', '#6a4ac8', '#c8a4ff'))
    # glowing mushrooms, moss and motes
    for x, y, h, r in ((-.12, -.27, .17, .06), (-.05, -.33, .1, .04), (.16, -.3, .13, .048), (-.38, -.08, .15, .05), (.4, .08, .12, .045), (.34, -.2, .07, .03)):
        with at(x, y, .07, (rand(-9, 9), rand(-9, 9), 0)):
            sweep([(0, 0, 0), (.008, 0, h*.5), (0, 0, h)], lambda t, a: r*(.26-.1*t), 'plaster#cfe0ea', 12)
            q = lathe([(r*.16, h-.002), (r*.92, h-.006), (r, h+.002), (r*.94, h+r*.32), (r*.62, h+r*.66), (r*.2, h+r*.84), (0, h+r*.86)], m='gloss', seg=30, sm=2)
            paint(q, lambda P: ramp(np.hypot(P[:, 0], P[:, 1])/r, '#1f5a9a', '#3f9ad8', '#a8ecff'))
            lathe([(r*.17, h-.004), (r*.9, h-.008)], m='glow#6ae0ff*1.7', seg=56, flute=(28, .0))
            for k in range(6):
                t, d = k*2.4, r*(.2+.11*k)
                ball(r*.08, (d*math.cos(t), d*math.sin(t), h+r*.86*math.sqrt(max(0, 1-(d/r)**2.3))), 'glow#d0f8ff*1.8', s=(1, 1, .5), seg=8, rows=5)
    B = []
    for i in range(150):
        a, r = i*2.4, .5*math.sqrt(i/150)
        x, y = r*math.cos(a), .86*r*math.sin(a)
        B.append(((x, y, .13*math.sqrt(max(0, 1-(r/.52)**2))-.01), (rand(-.6, .6), rand(-.6, .6), 1), (math.cos(a), math.sin(a), .2), rand(.06, .16), .011, .3, .1))
    blades(B, cols=('#14343a', '#3f8f86', '#8ae8d0'), nu=3)
    for i in range(22):
        ball(rand(.004, .011), (rand(-.45, .45), rand(-.38, .38), rand(.35, 1.3)), 'glow#c8f4ff*2.3', seg=9, rows=6)


@asset('fantasy', 'wishing-fountain-moon', FF+' visual-novel', 'magic water statue crescent')
def _():
    m, g = 'marble#dfe2ea', 'gold'
    lathe([(0, 0), (1.3, 0), (1.32, .02), (1.32, .07), (1.28, .09), (1.2, .1), (1.17, .13), (1.15, .2), (1.15, .38), (1.17, .42), (1.22, .45), (1.25, .49), (1.25, .54), (1.23, .565), (1.06, .565), (1.03, .54), (1.02, .2), (0, .18)], m=m, seg=96, soft=40)
    for i in range(12):       # panels, pilasters and inlaid stars
        with at(rot=(0, 0, 30*i)):
            box(.12, .05, .3, (0, -1.155, .115), m, b=.012); box(.15, .06, .035, (0, -1.158, .1), m, b=.008); box(.15, .06, .035, (0, -1.158, .395), m, b=.008)
            with at(rot=(0, 0, 15)):
                extr(star(5, .062, .026), .016, (0, -1.147, .265), g, b=.003); torus(.085, .006, (0, -1.147, .265), g, axis='y', seg=36, seg2=6)
    for i in range(24):
        a = i*TAU/24
        q = polar(1.145, a, .566)
        ball(.014, q, 'glow#a8d8ff*1.6', s=(1, 1, .5), seg=12, rows=6)

    def pool(r, z, sd, amp, rings=30, drops=()):
        def f(u, v):
            x, y = r*v*math.cos(u*TAU), r*v*math.sin(u*TAU)
            h = 0
            for dx, dy in drops:
                d = math.hypot(x-dx, y-dy)
                h += amp*math.cos(d*42)*math.exp(-d*7)
            return x, y, z+h+amp*.25*math.sin(x*9+sd)*math.cos(y*8)
        p = sheet(f, 96, rings, 'liquid', 0, soft=85)
        return paint(p, lambda P: ramp(.5+.5*waves(P, 3.4/r, sd)+(P[:, 2]-z)/amp*.12, '#1c4f86', '#3f94c8', '#c0ecfa'))
    n = 8
    D = [(.82*math.cos(i*TAU/n), .82*math.sin(i*TAU/n)) for i in range(n)]
    pool(1.03, .455, 2, .007, 34, D)
    # baluster and scalloped upper basin
    lathe([(.0, 0), (.3, 0), (.3, .06), (.26, .09), (.17, .12), (.13, .18), (.12, .26), (.15, .33), (.175, .39), (.17, .45), (.12, .53), (.1, .58), (.13, .61), (.13, .635), (.1, .65), (0, .65)], (0, 0, .2), m, 52, soft=45)
    for i in range(10):
        a = i*TAU/10
        with at(*polar(.165, a, .59), rot=(0, 0, math.degrees(a))):
            leaf(.16, .075, (0, 0, -.1), m, (0, -78, 0), droop=-.25, t=.012, fold=.3)
    k = 132
    a = np.arange(k)*TAU/k
    fl = lambda r, w: r*(1+w*np.cos(a*12))
    loft([np.c_[fl(r, w)*np.cos(a), fl(r, w)*np.sin(a), np.full(k, z)+.012*w/.045*np.cos(a*12)] for r, z, w in ((.1, .84, 0), (.2, .86, .02), (.38, .93, .04), (.52, 1.02, .045), (.58, 1.09, .045), (.595, 1.12, .045), (.585, 1.135, .045), (.565, 1.13, .045), (.5, 1.055, .04), (.3, 1.0, .02), (.05, .99, 0))], m, soft=60)
    pool(.545, 1.098, 5, .004, 16, [(0, 0)])
    # falling water: strands that thicken and break into foam
    for i in range(n):
        t0 = i*TAU/n
        o, s = A((math.cos(t0), math.sin(t0), 0)), A((-math.sin(t0), math.cos(t0), 0))
        P = path([o*.55+[0, 0, 1.112], o*.63+[0, 0, 1.13], o*.72+[0, 0, 1.03], o*.785+[0, 0, .8], o*.82+[0, 0, .455]], 26)
        sweep(P, lambda t, a: np.interp(t, [0, .2, .7, 1], [.012, .015, .012, .02])*(1+.16*np.sin(a*3+t*22)), 'glass#d4f0ff', 14, up=tuple(s), flat=2.1)
        for j in (-1, 1):
            tube(P+s*j*.018*np.linspace(0, 1, 26)[:, None]*(1+.3*np.sin(np.arange(26)))[:, None], .0045, 'glow#dff6ff*.7', 6, 0)
        for j in range(9):
            b = j*2.4
            ball(rand(.008, .02), P[-1]+[.045*math.cos(b)*rand(.3, 1), .045*math.sin(b)*rand(.3, 1), .006], 'gloss#f4fbff', s=(1, 1, .7), seg=9, rows=6)
    # crescent with a face in profile, a seated star
    lathe([(0, 0), (.13, 0), (.135, .02), (.1, .045), (.07, .07), (.075, .1), (.055, .13), (0, .14)], (-.02, 0, 1.06), m, 36)
    cz = 1.68
    th = np.linspace(.62, TAU-.62, 54)
    P = np.c_[.36*np.cos(th)-.03, 0*th, cz+.36*np.sin(th)]
    sweep(P, lambda t, a: .003+.125*np.sin(t*math.pi)**.85*(1+.02*np.sin(a*2)), 'gloss', 36, lambda t, a: ramp(.6+.25*np.sin(t*40+a*3)*.4+.2*np.cos(a), '#d8c488', '#f4eac4', '#fffaf0'), up=(0, 1, 0), flat=1.35)
    with at(-.225, 0, cz):       # brow, nose, lips and closed eyes facing the star
        sweep(path([(.05, 0, .1), (.105, 0, .045), (.135, 0, .012), (.1, 0, -.01)], 12), lambda t, a: np.interp(t, [0, .6, 1], [.012, .026, .018]), 'gloss#f4eac4', 14)
        for z, r in ((-.05, .017), (-.076, .02)):
            ball(r, (.1, 0, z), 'gloss#f0d8b0', s=(1, 1.3, .7), seg=18, rows=10)
        for s in sides():
            tube([(.092, s*.045, .036), (.074, s*.072, .024), (.05, s*.09, .032)], .0045, 'gold', 8, 4)
            for j in range(4):
                t = .2+.22*j
                b = A((.092-.042*t, s*(.045+.045*t), .036-.016*math.sin(t*math.pi)))
                tube([b, b+[.008, s*.008, -.014]], [.0025, .0006], 'gold', 5, 0)
            ball(.026, (.045, s*.075, -.03), 'gloss#f0c0a0', s=(.6, .5, .8), seg=14, rows=8)
    with node('star', .2, 0, cz+.02):
        for s in sides():
            o = star(5, .125, .052)
            V = np.vstack([np.c_[o[:, 0], np.zeros(10), o[:, 1]], [[0, s*.045, 0]]])
            F = A([(i, (i+1) % 10, 10) for i in range(10)])
            emit(V, F if s < 0 else F[:, ::-1], 'glow#ffe68a*1.35', soft=5)
        torus(.155, .004, m='gold', axis='y', seg=48, seg2=6)
    tube([(.2, 0, cz+.175), (.2, 0, cz+.26), (.19, 0, cz+.3)], .003, 'gold', 6, 3)
    for i in range(3):
        extr(star(4, .035-.006*i, .009), .008, (.02+.11*i, -.02, cz+.42+.09*(i % 2)), 'glow#fff4c0*1.9', b=0)
    # coins beneath the surface and on the rim
    for i in range(34):
        a, r = i*2.4, .3+.68*math.sqrt(i/34)
        with at(r*math.cos(a), r*math.sin(a), .464+.003*(i % 3), (rand(-7, 7), rand(-7, 7), 0)):
            lathe([(0, 0), (.024, 0), (.026, -.001), (.03, -.001), (.03, .005), (.026, .005), (.024, .004), (0, .004)], m=pick(g, g, 'copper', 'silver'), seg=26)
    for x, a in ((1.15, .4), (1.12, .52), (1.15, 2.2)):
        lathe([(0, 0), (.03, 0), (.03, .005), (0, .005)], (x*math.cos(a), x*math.sin(a), .567), g, 24)


# ---- starship
SS = 'space-exploration space-dogfighting extraction-shooter'


@asset('scifi', 'captain-chair-bridge', SS, 'starship command seat')
def _():
    d, c, w = 'gunmetal', 'leather~.6#273248', 'plastic#c9ced4'
    # round dais with lit slots and a swivel bearing
    lathe([(0, 0), (.6, 0), (.62, .015), (.62, .05), (.59, .065), (.56, .065), (.55, .055), (.52, .055), (.51, .065), (.47, .085), (.3, .09), (.29, .08), (0, .08)], m=d, seg=80, soft=35)
    lathe([(.518, .0555), (.518, .062), (.552, .062), (.552, .0555)], m='glow#3ad8ff*1.8', seg=80)
    for i in range(12):
        with at(rot=(0, 0, 30*i)):
            box(.07, .035, .02, (0, -.535, .05), d, b=.004); screw((0, -.42, .0868), (0, 0, 1), .008, 'steel')
    lathe([(.29, .08), (.26, .09), (.26, .115), (.2, .125), (.11, .15), (.1, .17), (.1, .33), (.12, .345), (.2, .385), (.24, .4), (.24, .42), (0, .42)], m='steel', seg=52)
    lathe([(.101, .2), (.116, .205), (.116, .3), (.101, .305)], m='rubber', seg=48, flute=(24, .02))
    # seat pan and shell
    sq = lambda w_, y0, y1, z, r=.25: [(x*w_, (y0+y1)/2+q*(y1-y0)/2, z) for x, q in rrect(2, 2, r, 5)]
    loft([sq(.2, -.2, .22, .41), sq(.3, -.3, .3, .44), sq(.35, -.36, .33, .48), (sq(.36, -.37, .34, .54)), sq(.34, -.35, .32, .56)], w, soft=50)
    loft([sq(.352, -.363, .333, .496), sq(.364, -.375, .345, .5), sq(.364, -.375, .345, .512), sq(.352, -.363, .333, .516)], d, soft=35)
    cushion(.5, .56, .15, (0, -.045, .61), c, tufts=(2, 3))
    for s in sides():
        with at(s*.285, -.045, .635, (0, s*18, 0)):
            cushion(.12, .54, .13, m=c, tufts=(1, 1))
    # tall winged back: outer shell, light strips, segmented pads
    with at(0, .3, .56, (-11, 0, 0)):
        st = [(.0, .3, .1), (.12, .345, .12), (.4, .36, .125), (.62, .37, .13), (.74, .33, .12), (.86, .235, .11), (1.02, .215, .1), (1.1, .17, .08), (1.12, .1, .06)]
        R = []
        for z, hw, th in st:
            o = []
            for x, y in rrect(2, 2, .45, 5):
                o.append((x*hw, y*th/2+.02-.075*abs(x)**2.2*(hw/.36), z))
            R.append(o)
        loft(R, w, sm=2, soft=60)
        for k in range(4):
            with at(0, -.05, .14+.145*k, (90, 0, 0)):
                cushion(.44-.008*k, .14, .09, m=c, tufts=(1, 1))
        for s in sides():
            for k in range(2):
                with at(s*.262, -.085, .2+.27*k, (90, 0, s*0)):
                    with at(rot=(0, s*-28, 0)):
                        cushion(.1, .255, .085, m=c, tufts=(1, 1))
            tube([(s*.352, -.07, .06), (s*.366, -.08, .35), (s*.376, -.083, .6), (s*.335, -.06, .74), (s*.243, -.03, .85), (s*.222, -.025, 1.02)], .0065, 'glow#3ad8ff*1.9', 8, 5)
        with at(0, -.06, .92, (90, 0, 0)):
            cushion(.34, .2, .1, m=c, tufts=(1, 1))
        extr(star(4, .038, .012), .01, (0, .085, .8), 'gold', b=.002)
        # dark inlays, seams and orange tabs on the shell's front edges
        for s in sides():
            tube([(s*.312, -.075, .12), (s*.332, -.082, .35), (s*.338, -.084, .58), (s*.302, -.064, .72)], .011, d, 8, 6, flat=.6)
            for z in (.14, .56):
                screw((s*.35, -.09, z), (0, -1, 0), .007, 'steel')
        # spine and hoses at the back
        for k in range(6):
            rbox(.12-.006*k, .06, .1, (0, .1, .05+.115*k), d, r=.016)
        for s in sides():
            hose([(s*.09, .1, .02), (s*.13, .13, .2), (s*.12, .12, .5), (s*.07, .09, .66)], .014, 26)
    # armrests with consoles
    for s in sides():
        sweep(path([(s*.33, .2, .5), (s*.42, .24, .58), (s*.44, .2, .72), (s*.44, .05, .765)], 14), lambda t, a: .042-.004*t, w, 18, up=(0, 1, 0), flat=.8)
        loft([[(s*.44+x*wx, y, .775+z*wz+dz) for x, z in rrect(2, 2, .5, 4)] for y, wx, wz, dz in ((.24, .03, .015, 0), (.2, .055, .03, 0), (-.1, .062, .032, .0), (-.24, .078, .028, -.004), (-.38, .08, .022, -.016), (-.42, .06, .012, -.02))], d, soft=40)
        with at(s*.44, .08, .818):
            cushion(.105, .27, .045, m=c, tufts=(1, 1))
        with at(s*.44, -.265, .802, (5, 0, 0)):
            box(.13, .21, .006, m='gloss#0a0e14', b=.002)
            for i in range(9):
                x, y = -.04+.04*(i % 3), -.07+.036*(i//3)
                rbox(.03, .026, .008, (x, y, .005), 'glow'+('#ffb03a', '#3ad8ff', '#5aff8a', '#ff5a4a')[(i*5+i//3) % 4]+'*1.4', r=.003, sub=1)
            for i in range(5):
                box(.1*(1-.15*i), .004, .001, (-.05*.15*i, .045+.011*i, .006), 'glow#3ad8ff*1.2', b=0)
            if s < 0:
                lathe([(0, 0), (.02, 0), (.021, .004), (.021, .014), (.018, .018), (0, .018)], (.036, .075, .005), 'steel', 48, flute=(16, .04))
    with at(.44, -.4, .79, (-8, 0, 0)):        # flight stick
        lathe([(0, 0), (.03, 0), (.032, .008), (.022, .016), (.012, .03), (0, .03)], m='rubber', seg=26)
        sweep(path([(0, 0, .02), (0, -.004, .06), (0, .004, .1), (0, -.012, .15)], 14), lambda t, a: np.interp(t, [0, .2, .5, .8, 1], [.01, .018, .016, .02, .013]), 'rubber#26282c', 18)
        ball(.007, (0, -.03, .135), 'gloss#d8302a', seg=12, rows=8); ball(.008, (.008, -.012, .163), 'gloss#ffb03a', s=(1, 1, .7), seg=12, rows=7)
        tube([(0, -.016, .1), (0, -.03, .095), (0, -.03, .075)], .004, 'steel', 7, 4)
    # holographic side display on an arm
    tube([(-.5, -.1, .76), (-.58, -.16, .84), (-.6, -.26, .95)], .012, 'steel', 12, 5); ball(.02, (-.5, -.1, .765), d, seg=16, rows=10)
    screen(.3, .2, (-.58, -.33, 1.03), rot=(-16, 0, 34), seed=4)
    # footrest
    for s in sides():
        beam((s*.15, -.3, .44), (s*.16, -.5, .19), .03, .05, 'steel', (1, 0, 0))
    with at(0, -.53, .175, (16, 0, 0)):
        extr(rrect(.44, .2, .05, 5), .022, m=d, plane='xy', b=.005)
        for i in range(6):
            box(.34, .01, .006, (0, -.06+.024*i, .01), 'rubber', b=.002)
        box(.38, .006, .008, (0, -.1015, -.002), 'glow#3ad8ff*1.6', b=0)


@asset('scifi', 'corridor-segment-starship', SS+' first-person-puzzle survival-horror', 'spaceship hallway interior modular', 24000)
def _():
    w, d, wh = 'metal#aab0b8', 'gunmetal', 'plastic#d8dce0'
    box(2.5, 3.0, .1, m=d, b=.01)
    # tread plates with raised studs, side channels with light and cable trays
    for s in sides():
        for i in range(4):
            y = -1.12+i*.747
            extr(rrect(.86, .7, .05, 3), .035, (s*.46, y, .117), 'steel#7d848c', 'xy', b=.008)
            for j in range(3):
                for k in range(4):
                    with at(s*.46-.285+.19*k, y-.21+.21*j, .1345, (0, 0, 45 if (j+k) % 2 else -45)):
                        emit([(-.06, 0, 0), (0, -.012, .0), (.06, 0, 0), (0, .012, 0), (0, 0, .007)], [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)], 'steel', soft=10)
            for x in sides():
                for q in sides():
                    screw((s*.46+x*.38, y+q*.3, .1345), (0, 0, 1), .012, 'steel')
        box(.05, 2.98, .03, (s*.955, 0, .1), 'glow#3ad8ff*1.6', b=0)
        for y in np.linspace(-1.35, 1.35, 10):
            box(.1, .05, .045, (s*.955, y, .1), d, b=.008)
    # wall: lower kick, middle bay, upper cove
    P = [(1.05, .1), (1.3, .62), (1.38, .78), (1.38, 1.72), (1.28, 1.9), (.88, 2.36)]
    for s in sides():
        for y in (-1, 0, 1):
            for j, (a, b) in enumerate(zip(P, P[1:])):
                a, b = A(a), A(b)
                L = np.linalg.norm(b-a)
                an = math.degrees(math.atan2(b[1]-a[1], b[0]-a[0]))
                with at(s*(a+b)[0]/2, y, (a+b)[1]/2, (0, 0, 90 if s < 0 else -90)):
                    tl = 90-an
                    with at(rot=(-tl, 0, 0)):
                        if j in (0, 4):
                            panel(.86, L-.03, .04, (0, .02, 0), wh, .035)
                            if j == 0:
                                vent(.5, L*.5, 5, (0, -.008, 0))
                            else:
                                box(.6, .01, .04, (0, -.004, 0), 'glow#dff2ff*1.5', b=0)
                        elif j == 2:
                            panel(.86, L-.03, .04, (0, .05, 0), w, .03, False)
                            if (y+s) % 2 == 0 and y:
                                screen(.6, .36, (0, .02, .22), seed=int(5+y+s*2)); vent(.34, .16, 4, (-.2, .022, -.24)); panel(.3, .3, .02, (.24, .022, -.26), wh, .02)
                                text('0'+str(int(4+y+s)), .1, (.24, .01, -.31), 'enamel#e07a1a', t=.004)
                            elif y == 0 and s > 0:      # emergency locker and extinguisher
                                panel(.5, .74, .035, (-.08, .018, 0), 'enamel#b83020', .03); box(.36, .012, .3, (-.08, -.002, -.05), 'glass', b=0)
                                with at(-.08, -.04, -.3):
                                    lathe([(0, 0), (.055, 0), (.06, .01), (.06, .28), (.045, .32), (.018, .34), (.018, .37), (0, .37)], m='enamel#d83828', seg=30); lathe([(.0605, .08), (.0615, .08), (.0615, .2), (.0605, .2)], m='paper#f4f0e4', seg=30)
                                    tube([(0, -.01, .37), (.03, -.03, .4), (.075, -.02, .3), (.078, 0, .1)], .009, 'rubber', 9, 5); box(.07, .02, .012, (.01, 0, .375), 'black', b=.004)
                                text('FIRE', .07, (-.08, -.001, .27), 'white', t=.005)
                            else:
                                panel(.72, .3, .03, (0, .016, .28), wh, .03); panel(.72, .42, .03, (0, .016, -.17), wh, .03)
                                for k in range(6):
                                    box(.055, .01, .055, (-.26+.104*k, -.002, .21), 'glow'+('#5aff8a', '#3ad8ff', '#ffb03a')[k % 3]+'*1.2', b=.003) if k % 2 else box(.055, .012, .055, (-.26+.104*k, -.002, .21), d, b=.006)
                                tube([(-.22, .0, -.2), (-.22, -.05, -.2), (.22, -.05, -.2), (.22, 0, -.2)], .014, 'enamel#e8b030', 10, 0)
                        else:
                            box(.9, .03, L+.01, (0, .02, -L/2), d, b=.006)
        # ribs between bays
        for y in (-1.44, -.5, .5, 1.44):
            for a, b in zip(P, P[1:]):
                beam((s*(a[0]-.035), y, a[1]), (s*(b[0]-.035), y, b[1]), .1, .15, d, (0, 1, 0))
            for k, p in enumerate(P[1:-1]):
                with aim((s*(p[0]-.09), y, p[1]), (-s, 0, 0)):
                    extr(circ(.05, 8), .05, m='steel', plane='xy', b=.008)
            box(.012, .05, .7, (s*1.262, y, .9), 'glow#ffb03a*1', b=0) if abs(y) < 1 else None
        # pipes and conduit in the cove
        for z, x, r, m in ((2.02, 1.12, .035, 'copper'), (2.1, 1.04, .025, 'enamel#c8302a'), (2.17, .985, .02, 'enamel#e8b030')):
            rod((s*x, -1.49, z), (s*x, 1.49, z), r, m, seg=14)
            for y in (-.95, .05, 1.0):
                lathe([(r, -.03), (r*1.35, -.028), (r*1.35, .028), (r, .03)], (s*x, y, z), 'steel', 16, axis='y')
    # ceiling: beams, light coffers, duct and a hatch
    box(2.0, 3.0, .08, (0, 0, 2.4), d, b=.01)
    for y in (-1, 0, 1):
        extr(rrect(.62, .78, .08, 4), .06, (0, y, 2.38), wh, 'xy', b=.012, holes=[rrect(.5, .66, .05, 4)])
        box(.52, .68, .01, (0, y, 2.379), 'glow#eef8ff*1.6', b=0)
        for x in (-.12, .12):
            box(.02, .66, .03, (x, y, 2.355), wh, b=.004)
    for s in sides():
        hose([(s*.55, -1.48, 2.33), (s*.52, -.5, 2.3), (s*.56, .5, 2.31), (s*.54, 1.48, 2.33)], .05, 60)
    for y in (-1.44, -.5, .5, 1.44):
        box(1.8, .15, .09, (0, y, 2.29), d, b=.015)
    # outer hull: armour tiles, hoops, service pipes and hatches, so the piece holds up from outside too
    for y in (-1, 0, 1):
        for x in (-.62, .62):
            with at(x, y, 2.5, (-90, 0, 0)):
                panel(.62, .84, .05, (0, 0, 0), wh, .06)
        extr(rrect(.44, .84, .05, 3), .05, (0, y, 2.5), w, 'xy', b=.012)
        for k in range(5):
            box(.34, .04, .03, (0, y-.24+.08*k, 2.52), d, (24, 0, 0), b=.006)
    for s in sides():
        for y in (-1.44, -.5, .5, 1.44):
            tube([(s*.3, y, 2.5), (s*.93, y, 2.5), (s*1.42, y, 1.94), (s*1.5, y, 1.72), (s*1.5, y, .78), (s*1.4, y, .56), (s*1.12, y, .06)], .05, d, 8, 0)
            for z in (.86, 1.64):
                bolt((s*1.55, y, z), (s, 0, 0), .026, 'steel')
        for y in (-1, 0, 1):
            with at(s*1.47, y, 1.25, (0, 0, s*90)):
                panel(.72, .74, .05, (0, 0, 0), wh if y else 'enamel#e07a1a', .06)
                vent(.4, .16, 2, (0, -.033, -.2)); extr(rrect(.2, .1, .02, 3), .016, (.16, -.03, .24), d, b=.004)
        for z, r_, m_ in ((.98, .034, 'copper'), (.89, .024, 'enamel#e8b030')):
            rod((s*1.545, -1.49, z-.16), (s*1.545, 1.49, z-.16), r_, m_, seg=14)
    rod((-.27, -1.49, 2.56), (-.27, 1.49, 2.56), .035, 'steel'); rod((.27, -1.49, 2.56), (.27, 1.49, 2.56), .035, 'copper')


@asset('vehicles', 'hover-bike-speeder', SS+' anti-gravity-racer', 'futuristic motorbike flying')
def _():
    c, d, st = 'carpaint#d8661a', 'gunmetal', 'steel'

    def pod(S_, m, n=26, e=2.6, sm=4, x0=0., ax=1.):
        return loft([np.c_[x0+q[:, 0], q[:, 1:]] for q in [section(w, zb, zt, y, n, e, cr, tu) for y, w, zb, zt, cr, tu in spline(S_, sm)]], m, soft=65)
    # frame spine and power core
    pod([(-1.45, .05, .5, .58, 0, 0), (-1.0, .1, .44, .62, 0, 0), (0, .12, .38, .66, 0, .2), (.9, .11, .42, .68, 0, .2), (1.25, .06, .5, .64, 0, 0)], d, 22, 4)
    # upper bodywork: nose cowl, tank, seat pan and tail
    pod([(-1.62, .02, .69, .72, 0, 0), (-1.5, .07, .665, .765, .1, 0), (-1.2, .135, .64, .86, .25, .1), (-.85, .19, .64, .985, .4, .1), (-.55, .2, .64, 1.03, .45, .1), (-.2, .175, .66, .99, .4, .1), (.0, .13, .67, .9, .3, 0)], c, 30, 2.4)
    pod([(.62, .13, .7, .84, .2, 0), (.85, .15, .7, .93, .3, .2), (1.1, .125, .76, .99, .35, .3), (1.4, .06, .88, 1.02, .2, .2), (1.52, .02, .95, 1.0, 0, 0)], c, 28, 2.4)
    # racing stripe, number plate
    for s in sides():
        tube([(s*.06, y, z) for y, z in ((-1.35, .845), (-1.1, .925), (-.8, 1.0), (-.5, 1.028), (-.2, .984))], .012, 'plastic#f2eee4', 9, 5, flat=.35)
        with at(s*.198, -.62, .8, (0, 0, 90*s)):
            with at(rot=(s*0-8, 0, 0)):
                extr(circ(.085, 32), .012, m='plastic#f2eee4', b=.002); text('7', .1, (0, -.008, -.05), 'black', t=.004)
        # side intake
        with at(s*.186, -.98, .73, (0, 0, s*72)):
            vent(.2, .1, 4, d=.025)
    with at(0, .32, .865, (-3, 0, 0)):
        cushion(.27, .66, .12, m='leather#26282e', tufts=(1, 3))
    with at(0, .68, .955, (62, 0, 0)):
        cushion(.23, .16, .08, m='leather#26282e', tufts=(1, 1))
    # windshield
    sheet(lambda u, v: ((u-.5)*(.34-.1*v), -.92+.3*v+.28*(2*u-1)**2*(1-.3*v), .95+.27*v-.12*(2*u-1)**2), 20, 10, 'gem#58a8c8', .006, soft=80)
    # dash and handlebars
    with at(0, -.47, 1.06, (0, 0, 180)):
        screen(.18, .1, rot=(-40, 0, 0), seed=3)
    for s in sides():
        tube([(s*.05, -.5, .98), (s*.16, -.48, 1.07), (s*.28, -.4, 1.08), (s*.42, -.33, 1.04)], .013, st, 12, 5)
        g0, g1 = A((s*.29, -.395, 1.078)), A((s*.43, -.325, 1.037))
        with aim(g0, g1-g0):
            L = float(np.linalg.norm(g1-g0))
            lathe([(.013, 0), (.022, 0), (.024, .006), (.019, .012), (.018, L*.5), (.019, L-.006), (.022, L), (.018, L+.01), (0, L+.012)], m='rubber#1f2023', seg=48, flute=(12, .05))
        tube([(s*.27, -.42, 1.075), (s*.31, -.45, 1.07), (s*.43, -.39, 1.035)], .005, st, 8, 5)
        tube([(s*.26, -.42, 1.06), (s*.2, -.6, .98), (s*.12, -.7, .9)], .006, 'rubber', 7, 5)
        # mirrors
        tube([(s*.25, -.42, 1.09), (s*.3, -.44, 1.18), (s*.36, -.42, 1.21)], .006, st, 8, 4)
        ball(.05, (s*.39, -.42, 1.22), c, s=(1.1, .4, .7), seg=22, rows=12); ball(.045, (s*.39, -.405, 1.22), 'chrome', s=(1.05, .15, .64), seg=20, rows=8)
        # foot pegs
        rod((s*.1, .12, .5), (s*.27, .16, .5), .014, st, seg=14); knurl(.02, .1, (s*.25, .16, .5), 'rubber', 10, 'x')
        # front steering vanes on parallelogram links
        for z in (.52, .62):
            rod((s*.08, -1.25, z), (s*.26, -1.55, z-.08), .016, st, seg=12)
        with at(s*.29, -1.62, .46):
            pod([(-.46, .012, -.012, .012, 0, 0), (-.35, .06, -.035, .03, 0, 0), (0, .085, -.045, .045, 0, 0), (.3, .075, -.04, .04, 0, 0), (.42, .04, -.02, .02, 0, 0)], c, 20, 2.6, x0=0)
            extr(rrect(.1, .56, .04, 4), .02, (0, -.0, -.045), d, 'xy', b=.004); extr(rrect(.066, .5, .03, 4), .012, (0, 0, -.054), 'glow#3ad8ff*2', 'xy', b=0)
            extr([(-.14, 0), (.22, 0), (.26, .13), (.16, .13)], .014, (s*.07, 0, .02), c, 'yz', b=.004)
        # side engines: nacelle, intake fan, ribbed exhaust
        with at(s*.37, .85, .62):
            beam((-s*.26, -.15, .02), (0, -.12, 0), .2, .06, d, (0, 0, 1)); beam((-s*.26, .2, .02), (0, .2, 0), .14, .05, d, (0, 0, 1))
            with at(rot=(-90, 0, 0)):
                lathe([(.088, -.5), (.105, -.515), (.122, -.5), (.142, -.36), (.148, -.1), (.14, .14), (.132, .2)], m=c, seg=52, soft=50)
                lathe([(.088, -.5), (.095, -.4), (.095, -.36), (0, -.36)], m=d, seg=40)
                for i in range(11):
                    with at(0, 0, -.41, (0, 0, i*360/11)):
                        box(.07, .004, .034, (.055, 0, 0), st, (42, 0, 0), b=.001)
                lathe([(0, -.49), (.012, -.475), (.03, -.42), (.03, -.38), (0, -.38)], m=st, seg=24)
                for k in range(4):
                    lathe([(.12, .2+.05*k), (.135-.006*k, .205+.05*k), (.135-.006*k, .235+.05*k), (.12, .24+.05*k)], m=st, seg=44)
                lathe([(.118, .2), (.12, .4), (.108, .47), (.098, .47), (.1, .4), (.085, .36), (0, .36)], m='darksteel', seg=44)
                lathe([(0, .365), (.084, .365), (.07, .39), (.03, .43), (0, .45)], m='glow#ff8a2a*2.2', seg=30)
                for i in range(8):
                    box(.004, .03, .1, tuple(polar(.1, i*TAU/8, .39)), 'darksteel', (0, 0, math.degrees(i*TAU/8)), b=0)
                for k in (-.28, .02):
                    lathe([(.143, k-.014), (.153, k-.012), (.153, k+.012), (.143, k+.014)], m=d, seg=52)
            extr(rrect(.13, .6, .05, 4), .03, (0, -.05, -.15), d, 'xy', b=.005); extr(rrect(.09, .54, .035, 4), .014, (0, -.05, -.164), 'glow#3ad8ff*2', 'xy', b=0)
            extr([(-.12, 0), (.34, 0), (.42, .2), (.28, .2)], .014, (s*.05, 0, .12), c, 'yz', b=.004, rot=(0, s*24, 0))
            hose([(-s*.05, -.38, .1), (-s*.16, -.55, .12), (-s*.26, -.6, .06)], .02, 14)
        lamp((s*.055, -1.485, .7), (s*.12, -1, -.05), .033, 'chrome', 'glow#fff4d8*2.2')
        for k in range(3):
            box(.01, .02, .05, (s*(.03+.02*k), 1.5-.04*k, .93), 'glow#ff2a2a*2', b=0)
    coil((0, -.35, .4), (0, -.35, .58), .045, .008, 5, 'gloss#e8b030')
    for i in range(8):       # exposed heat sink
        box(.27, .012, .13, (0, -.2+.045*i, .5), st, b=.002)


@asset('scifi', 'cargo-drone-carrier', SS+' factory-automation', 'delivery quadcopter crate flying')
def _():
    b, d, o = 'plastic#e4e7ea', 'gunmetal', 'plastic#e8761a'
    q = lambda w, y0, y1, z, r=.4: [(x*w, (y0+y1)/2+y*(y1-y0)/2, z) for x, y in rrect(2, 2, r, 6)]
    loft([q(.22, -.3, .3, .97), q(.31, -.41, .4, .99), q(.35, -.47, .45, 1.04), q(.36, -.485, .46, 1.09), q(.34, -.46, .44, 1.14), q(.27, -.36, .36, 1.21), q(.18, -.24, .26, 1.25), q(.05, -.08, .1, 1.262)], b, soft=60)
    loft([q(.352, -.476, .455, 1.062), q(.366, -.492, .467, 1.066), q(.366, -.492, .467, 1.082), q(.352, -.476, .455, 1.086)], o, soft=35)
    # visor with sensor cluster
    sweep(path([(-.27, -.34, 1.1), (-.17, -.46, 1.1), (0, -.492, 1.1), (.17, -.46, 1.1), (.27, -.34, 1.1)], 22), lambda t, a: np.interp(t, [0, .12, .88, 1], [.012, .05, .05, .012]), 'gloss#0c1016', 16, up=(0, 0, 1), flat=.8)
    for x, r, m in ((-.13, .032, 'gem#3a4ac0'), (0, .04, 'glow#ff4a3a*1.8'), (.13, .032, 'gem#3a4ac0')):
        with aim((x, -.528+.6*x*x, 1.1), (x*1.2, -1, 0)):
            lathe([(r*.9, -.02), (r*1.15, -.01), (r*1.15, .008), (r*.95, .012), (r*.85, .002), (0, .002)], m='steel', seg=30); ball(r*.82, (0, 0, .002), m, s=(1, 1, .5), seg=22, rows=10)
    # top deck: panel, beacon, antennas, vents
    extr(rrect(.3, .42, .07, 5), .02, (0, .0, 1.245), o, 'xy', b=.006)
    text('RX', .1, (0, 0, 1.2565), 'white', rot=(-90, 0, 0), t=.006)
    for s in sides():
        for i in range(4):
            box(.05, .012, .012, (s*.215, -.05+.035*i, 1.232), 'black', (0, s*24, 0), b=.003)
        rod((s*.13, .3, 1.2), (s*.16, .36, 1.42), .004, d, .002); ball(.008, (s*.16, .36, 1.42), d, seg=10, rows=6)
    lathe([(0, 0), (.03, 0), (.03, .012), (.024, .016), (.022, .035), (.012, .046), (0, .048)], (0, .27, 1.225), 'glow#ff3a2a*2', 24)
    for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))):
        p = A((sx*.8, sy*.8, 1.2))
        P = path([(sx*.24, sy*.3, 1.1), (sx*.46, sy*.5, 1.15), tuple(p-[sx*.08, sy*.08, 0])], 14)
        sweep(P, lambda t, a: np.interp(t, [0, .3, 1], [.062, .042, .035]), b, 18, flat=.7)
        for s in sides():
            tube(P+[s*sy*sx*.02, -s*.02, .028], .004, 'glow#3ad8ff*1.5' if s > 0 else 'black', 6, 0)
        # duct ring with struts
        lathe([(.392, -.045), (.402, -.05), (.42, -.04), (.428, -.01), (.428, .03), (.418, .052), (.402, .06), (.39, .05), (.386, .0)][::1]+[(.392, -.045)], tuple(p+[0, 0, .03]), b, 72, soft=45)
        lathe([(.4275, -.012), (.431, -.01), (.431, .012), (.4275, .014)], tuple(p+[0, 0, .035]), o, 72)
        for k in range(4):
            a = k*TAU/4+TAU/8
            with at(*(p+[0, 0, -.0]), rot=(0, 0, math.degrees(a))):
                loft([[(x, y*w_, z*h_) for y, z in rrect(2, 2, .6, 3)] for x, w_, h_ in ((.04, .012, .02), (.2, .008, .014), (.392, .01, .02))], d)
        lathe([(0, -.05), (.045, -.045), (.055, -.03), (.055, .05), (.045, .062), (.02, .066), (0, .066)], tuple(p), d, 34)
        for k in range(10):
            box(.004, .012, .06, tuple(p+polar(.056, k*TAU/10, -.02)), 'copper', (0, 0, k*36), b=0)
        ball(.018, p+[sx*.31, sy*.31, .035], 'glow'+('#ff3a2a' if sx < 0 else '#4aff8a')+'*2', seg=14, rows=8)
        with node('rotor_%d' % i, *(p+[0, 0, .085])):
            for k in range(3):
                with at(rot=(0, 0, k*120)):
                    loft([[(x, y0+w_*math.cos(t)*1.0, z0+.0035*math.sin(t)-w_*math.cos(t)*tw) for t in np.arange(12)*TAU/12] for x, w_, y0, z0, tw in ((.02, .012, 0, 0, .5), (.08, .03, .004, .001, .42), (.2, .034, .006, .003, .28), (.32, .025, .012, .004, .18), (.372, .01, .022, .004, .1))], 'plastic#22252a', sm=2, soft=70)
                    box(.03, .042, .004, (.33, .012, .005), o, (9, 0, 0), b=0)
            lathe([(0, -.012), (.026, -.012), (.028, 0), (.02, .02), (0, .028)], m='chrome', seg=26)
    # skids with dampers
    for s in sides():
        for y in (-.36, .36):
            tube([(s*.27, y, 1.0), (s*.38, y*1.12, .86), (s*.44, y*1.25, .5), (s*.45, y*1.3, .03)], .016, d, 12, 5)
            rod((s*.28, y*.9, .98), (s*.415, y*1.17, .68), .009, 'chrome'); coil((s*.3, y*.93, .93), (s*.38, y*1.09, .76), .02, .004, 5, o)
        tube([(s*.45, -.72, .07), (s*.45, -.62, .02), (s*.45, .62, .02), (s*.45, .7, .05)], .02, d, 12, 4)
        for y in (-.42, .42):
            lathe([(.021, -.07), (.029, -.065), (.029, .065), (.021, .07)], (s*.45, y, .02), 'rubber', 20, axis='y')
        # clamp arms on the load
        for y in (-.17, .17):
            tube([(s*.24, y, 1.0), (s*.345, y, .97), (s*.36, y, .9), (s*.36, y, .72)], .016, 'steel', 12, 3); box(.03, .08, .14, (s*.335, y, .66), 'rubber', b=.008)
            rod((s*.2, y, .93), (s*.33, y, .95), .01, 'chrome')
    # crate
    c = 'enamel#2f5f90'
    box(.6, .6, .46, (0, 0, .43), c, b=.012)
    for a in range(4):
        with at(rot=(0, 0, 90*a)):
            for k in range(5):
                box(.05, .016, .34, (-.18+.09*k, -.3, .49), c, b=.006)
            for z in (.425, .845):
                box(.63, .035, .05, (0, -.3, z), 'steel', b=.006)
            for s in sides():
                box(.035, .05, .4, (s*.3, -.3, .46), 'steel', b=.006)
                extr([(0, 0), (.1, 0), (0, .1)] if s < 0 else [(0, 0), (0, .1), (-.1, 0)], .012, (s*.315, -.322, .42), 'steel', b=.003); extr([(0, 0), (0, -.1), (.1, 0)] if s < 0 else [(0, 0), (-.1, 0), (0, -.1)], .012, (s*.315, -.322, .9), 'steel', b=.003)
    extr(rrect(.27, .2, .015, 3), .006, (0, -.312, .66), 'plastic#f2eee4', b=.001)
    text('12', .11, (-.04, -.3165, .605), 'black', t=.003); extr([(-.035, 0), (.035, 0), (0, .055)], .003, (.08, -.3165, .64), o, b=0)


@asset('scifi', 'space-probe-deep', SS+' 4x-strategy', 'satellite antenna exploration gold')
def _():
    g, st, d = 'gold', 'steel', 'gunmetal'
    lathe([(0, 0), (.42, 0), (.43, .01), (.43, .03), (.4, .045), (.1, .07), (.06, .1), (.045, .13), (.04, .85), (.05, .87), (.05, .9), (0, .9)], m='gloss#15171b', seg=64)
    lathe([(.432, .012), (.436, .014), (.436, .026), (.432, .028)], m='brass', seg=64)
    text('DEEP PROBE', .03, (0, -.31, .0565), 'brass', rot=(-78, 0, 0), t=.002)
    with at(0, 0, 1.3, (0, 18, 0)):
        rod((0, 0, -.45), (0, 0, -.1), .035, 'gloss#15171b')
        # ten-sided bus wrapped in crinkled foil, each bay different
        extr(circ(.4, 10), .3, m=d, plane='xy', b=.015)
        for i in range(10):
            a = 36*i+18
            with at(rot=(0, 0, a+90)):
                k = 2*.4*math.sin(math.pi/10)
                y = -.4*math.cos(math.pi/10)
                g_ = np.random.default_rng(i)
                gx, ph = g_.uniform(14, 26, 2), g_.uniform(0, 6, 3)
                def foil(u, v):
                    e = min(u, 1-u, v, 1-v)*8
                    return (u-.5)*k*.94, y-.012-.007*min(1, e)*(math.sin(u*gx[0]+v*9+ph[0])+math.sin(v*gx[1]-u*7+ph[1])+.6*math.sin((u+v)*37+ph[2]))*.6, -.14+.28*v
                if i % 3 != 2:
                    sheet(foil, 13, 13, g, .004, soft=24)
                else:
                    panel(k*.92, .27, .02, (0, y-.008, 0), st, .02)
                    for r_ in range(6):
                        box(k*.7, .01, .018, (0, y-.022, -.1+.036*r_), 'chrome', (28, 0, 0), b=.002)
        for z in (-.158, .158):
            tube([(*p, z) for p in circ(.405, 10)], .01, st, 8, 0, True)
        # dish with ribs, feed struts and horn
        prof = lambda r: .02+.42*(r/.96)**2
        rs = np.linspace(.0, .96, 14)
        lathe([(r, .2+prof(r)) for r in rs]+[(.975, .2+prof(.96)+.004), (.975, .2+prof(.96)-.012)]+[(r, .2+prof(r)-.014) for r in rs[::-1]], m='plastic#eef0f0', seg=88, soft=70)
        for i in range(24):
            a = i*TAU/24
            tube([(r*math.cos(a), r*math.sin(a), .2+prof(r)-.022) for r in (.12, .4, .68, .95)], .007, 'plastic#d4d8d8', 6, 0)
        for r in (.36, .66):
            torus(r, .004, (0, 0, .2+prof(r)+.003), 'plastic#c4cacc', seg=64, seg2=5)
        for a in (.5, 2.594, 4.688):
            for s in sides():
                rod((.6*math.cos(a+s*.12), .6*math.sin(a+s*.12), .2+prof(.6)), (.07*math.cos(a), .07*math.sin(a), 1.02), .008, st, seg=10)
        lathe([(0, 0), (.16, .0), (.165, .01), (.12, .05), (.06, .07), (0, .072)], (0, 0, 1.02), 'plastic#eef0f0', 48)
        lathe([(0, 0), (.055, 0), (.055, .05), (.07, .14), (.075, .2), (.068, .2), (.045, .12), (0, .12)], (0, 0, .2), g, 34)
        # magnetometer boom: triangular lattice
        N = 12
        q = [(.05*math.cos(a), .05*math.sin(a)) for a in (.52, 2.62, 4.71)]
        for i in range(3):
            rod((.38, *q[i]), (2.3, *q[i]), .006, st, seg=8)
        for k in range(N):
            x0, x1 = .4+k*.158, .4+(k+1)*.158
            for i in range(3):
                rod((x0, *q[i]), (x1, *q[(i+1) % 3]), .0035, st, seg=5); rod((x0, *q[i]), (x0, *q[(i+1) % 3]), .0035, st, seg=5)
        for x in (1.2, 2.34):
            rbox(.12, .13, .13, (x, 0, -.065), g, r=.012); lathe([(0, 0), (.035, 0), (.03, .05), (0, .055)], (x, 0, .065), 'black', 20)
        # power source on its own boom: finned canisters
        for s in sides():
            beam((-.38, s*.06, 0), (-1.05, s*.03, -.04), .02, .03, st)
        for k in range(3):
            x = -.58-.14*k
            rod((x, -.055, -.015), (x, .055, -.015), .008, st)
        for k in range(2):
            with at(-1.24-.36*k, 0, -.05, (0, 90, 0)):
                lathe([(0, -.16), (.075, -.16), (.085, -.15), (.085, .15), (.075, .16), (0, .16)], m=d, seg=32)
                for i in range(6):
                    with at(rot=(0, 0, 60*i)):
                        extr([(.08, -.14), (.175, -.11), (.175, .11), (.08, .14)], .008, m='darksteel', b=.0015)
        # scan platform with two cameras and a spectrometer
        with at(.0, -.4, -.05):
            tube([(0, 0, 0), (0, -.2, -.02), (0, -.42, -.09)], .022, st, 14, 3); ball(.045, (0, -.43, -.09), d, seg=22, rows=14)
            rbox(.3, .2, .16, (0, -.56, -.18), g, r=.014)
            for x, r in ((-.075, .058), (.075, .042)):
                with aim((x, -.66, -.1), (0, -1, 0)):
                    lathe([(0, 0), (r, 0), (r, .06), (r*1.12, .07), (r*1.12, .13), (r*.98, .135), (r*.95, .06), (0, .05)], m='black', seg=36); ball(r*.88, (0, 0, .06), 'gem#4a3ac8', s=(1, 1, .3), seg=26, rows=10); torus(r*1.02, .003, (0, 0, .134), 'chrome', seg=32, seg2=5)
            box(.07, .16, .07, (.2, -.55, -.14), 'plastic#eef0f0', b=.008); vent(.09, .06, 3, (0, -.665, -.02), d=.012)
        # whip antennas, thrusters, star tracker, golden record
        for s in sides():
            tube([(s*.1, .36, -.1), (s*.7, .95, -.25), (s*1.25, 1.4, -.42)], [.01, .007, .004], st, 8, 4); rbox(.05, .05, .05, (s*.1, .37, -.125), d, r=.008)
            for z in (-.05, .05):
                with aim((s*.395, .14, z), (s, .3, 0)):
                    lathe([(.0, 0), (.012, 0), (.01, .012), (.024, .05), (.021, .05), (.006, .012), (0, .012)], m='darksteel', seg=22)
        with at(rot=(0, 0, 36*1+18+90)):
            with aim((0, -.41, 0), (0, -1, 0)):
                lathe([(0, 0), (.1, 0), (.1, .008), (0, .009)], m=g, seg=48)
                for r in (.035, .05, .065, .08):
                    torus(r, .0012, (0, 0, .009), 'brass', seg=40, seg2=4)
                lathe([(0, .008), (.02, .008), (.018, .014), (0, .014)], m=d, seg=20)


@asset('scifi', 'planetarium-orrery-machine', 'puzzle-platformer escape-room-and-hidden-object space-exploration', 'planets solar system model')
def _():
    b, w = 'brass', 'walnut'
    lathe([(0, 0), (.44, 0), (.46, .012), (.46, .035), (.44, .05), (.41, .055), (.4, .075), (.37, .085), (.36, .1), (.2, .12), (.14, .15), (.1, .2), (.085, .26), (.1, .3), (.1, .32), (.075, .345), (.07, .42), (.085, .52), (.11, .58), (.115, .62), (.09, .65), (.1, .68), (.14, .7), (.15, .72), (.15, .75), (0, .75)], m=w, seg=72, soft=45)
    for r, z, t in ((.462, .024, .005), (.362, .101, .004), (.103, .31, .006), (.152, .735, .006)):
        torus(r, t, (0, 0, z), b, seg=64, seg2=8)
    for i in range(3):
        with at(rot=(0, 0, 120*i)):
            lathe([(0, -.04), (.03, -.035), (.042, -.018), (.03, 0), (0, 0)], (0, -.39, .012), b, 24)
    # month ring engraved round the plinth
    for i in range(72):
        a = i*TAU/72
        with at(*polar(.385, a, .0815), rot=(0, 0, math.degrees(a))):
            box(.022 if i % 6 == 0 else .011, .0018, .002, m=b, b=0)
    # drive case: stacked gears seen between two plates
    for z in (.755, .845):
        extr(circ(.17, 48), .008, (0, 0, z), b, 'xy', b=.002)
    for i in range(3):
        q = polar(.15, i*TAU/3+.3, .757)
        lathe([(0, 0), (.009, 0), (.006, .01), (.006, .075), (.009, .086), (0, .088)], tuple(q), b, 16)
    for i, (x, y, r, z, m) in enumerate(((0, 0, .1, .772, b), (.085, .06, .045, .79, 'copper'), (-.09, .03, .05, .808, 'steel'), (.02, -.09, .05, .824, 'copper'))):
        with at(x, y, z, (90, 0, i*9)):
            cog(int(r*420), r, r*.12, .008, m, 5 if r > .08 else 4)
    rod((0, 0, .74), (0, 0, 1.2), .016, b, seg=20)
    # radiant sun with rays
    with at(0, 0, 1.32):
        ball(.12, m='glow#ffb62a*1.5', seg=44, rows=28)
        lathe([(.0, -.125), (.02, -.13), (.026, -.15), (.018, -.17), (0, -.17)], m=b, seg=24)
        for i in range(16):
            a = i*TAU/16
            L = .1 if i % 2 else .07
            P = path([(.122*math.cos(a), 0, .122*math.sin(a)), ((.12+L*.5)*math.cos(a+.05*(i % 2)), 0, (.12+L*.5)*math.sin(a+.05*(i % 2))), ((.12+L)*math.cos(a-.03*(i % 2)), 0, (.12+L)*math.sin(a-.03*(i % 2)))], 9)
            sweep(P, lambda t, q: .017*(1-t)**.8+.0008, 'gold', 10, up=(0, 1, 0), flat=.4)
    def globe(r, pos, fn, n=40):
        q = ball(r, (0, 0, 0), 'gloss', seg=n, rows=n*2//3)
        q.tint, q.mat = np.clip(fn(q.local/r), 0, 1), 'gloss#ffffff'
        return q
    bands = lambda cs, f, k: (lambda P: ramp(.5+.5*np.sin(P[:, 2]*f+k*waves(P, 3, 2)), *cs))
    crat = lambda cs, f: (lambda P: ramp(.5+.6*waves(P, f, 5), *cs))

    def earth(P):
        l = waves(P*[1, 1, 1.2], 2.1, 12)
        c = np.where((l > .12)[:, None], ramp(.5+.5*waves(P, 6, 3), '#3f8a3a', '#b8a860'), ramp(.5+.4*l, '#164a9a', '#2f7ac8'))
        c = np.where((np.abs(P[:, 2]) > .88)[:, None], lin('#f4f8fc'), c)
        k = np.clip((waves(P*[1, 1, 2.2], 3.4, 8)-.38)*4, 0, 1)[:, None]
        return c*(1-k)+k
    Pn = ((.27, 40, .034, crat(('#6a5e52', '#b8a894'), 5), 'copper'), (.38, 200, .05, bands(('#d8a850', '#f4dc9a'), 7, 1.4), 'steel'), (.52, 318, .054, earth, 'copper'), (.66, 110, .042, crat(('#8a3418', '#d87a44'), 3), 'steel'),
          (.86, 245, .1, bands(('#a86a44', '#f0d8b4', '#c89468', '#f8ecd8'), 13, 1.2), 'copper'), (1.08, 20, .08, bands(('#c8a464', '#f0e0b0'), 11, .5), 'steel'))
    for i, (R, a, r, fn, gm) in enumerate(Pn):
        z = .875+.042*i
        H = 1.32-z
        lathe([(R-.0035, z-.0035), (R+.0035, z-.0035), (R+.0035, z+.0035), (R-.0035, z+.0035), (R-.0035, z-.0035)], (0, 0, 0), b, 72) if i % 2 else None
        with node('orbit_%d' % (i+1), 0, 0, z):
            with at(rot=(0, 0, a)):
                lathe([(0, -.012), (.04, -.012), (.042, -.008), (.042, .008), (.036, .013), (0, .013)], m=b, seg=32)
                with at(0, 0, -.006, (90, 0, 0)):
                    cog(26, .06, .007, .008, gm, 0)
                # tapered arm with counterweight and planet spindle
                loft([[(x, y*w_, q*h_) for y, q in rrect(2, 2, .7, 3)] for x, w_, h_ in ((-.1, .005, .005), (0, .012, .007), (R*.5, .007, .006), (R, .008, .006))], b)
                lathe([(0, -.018), (.014, -.014), (.018, 0), (.014, .014), (0, .018)], (-.11, 0, 0), b, 22, axis='x')
                lathe([(0, -.014), (.012, -.012), (.012, .012), (.007, .016), (.0045, .03), (.0045, H-r*.9), (.009, H-r*.88), (.006, H-r*.8), (0, H-r*.8)], (R, 0, 0), b, 16)
                for k in range(3 if R > .5 else 1):
                    torus(.0095, .0025, (R*(.3+.2*k), 0, 0), 'gold', axis='x', seg=16, seg2=6)
                with at(R, 0, H, (0, 14, 0)):
                    globe(r, None, fn, 44 if r > .07 else 34)
                    ball(.005, (0, 0, r), b, seg=10, rows=6)
                    if i == 2:
                        with at(rot=(0, -14, 0)):
                            tube([(0, 0, -r-.02), (.05, 0, -r-.015), (.1, 0, -.03), (.1, 0, -.012)], .0025, b, 7, 4)
                            with at(.1, 0, 0):
                                globe(.015, None, crat(('#8a8a8a', '#e0e0e0'), 4), 20)
                    if i == 4:
                        ball(.017, (r*.86, -r*.42, -.03), 'gloss#b8482a', s=(.45, 1, .55), rot=(0, 0, -26), seg=16, rows=8)
                    if i == 5:
                        for r0, r1, m in ((1.28, 1.52, '#a8864c'), (1.56, 1.86, '#d8bc84'), (1.92, 2.08, '#8f7444')):
                            lathe([(r*r0, -.0012), (r*r1, -.0012), (r*r1, .0012), (r*r0, .0012), (r*r0, -.0012)], m='gloss'+m, seg=64, rot=(12, 0, 0))
    with node('crank', .09, 0, .6):
        lathe([(0, 0), (.026, 0), (.026, .008), (.014, .016), (.014, .05), (0, .05)], m=b, seg=26, rot=(0, 90, 0))
        sweep(path([(.045, 0, 0), (.05, 0, -.04), (.052, 0, -.1)], 8), lambda t, a: .009-.002*t, b, 14, flat=.6)
        rod((.052, 0, -.1), (.07, 0, -.1), .005, 'steel'); lathe([(0, 0), (.009, 0), (.014, .02), (.012, .055), (.006, .064), (0, .065)], (.066, 0, -.1), w, 22, rot=(0, 90, 0))


@asset('military', 'hover-tank-plasma', SS+' tank-combat arena-fps', 'futuristic armour cannon')
def _():
    c, c2, d = 'enamel#5c6b4c', 'enamel#48563c', 'gunmetal'
    # sloped hull from stacked outlines
    o = lambda f, b, w, wf, wb: [(-wf, -f), (wf, -f), (w, -f+.7), (w, b-.35), (wb, b), (-wb, b), (-w, b-.35), (-w, -f+.7)]
    slabs([(.5, o(1.75, 1.85, 1.05, .7, .85)), (.72, o(2.3, 2.02, 1.25, .8, 1.05)), (.8, o(2.32, 2.05, 1.27, .8, 1.05)), (1.13, o(1.5, 1.9, 1.1, .75, .95)), (1.18, o(1.35, 1.85, 1.0, .7, .9))], c, soft=20)
    # unit markings: numbers, stripes and stars on the skirts and hull
    for s in sides():
        with at(s*1.972, -1.4, .7, (0, 0, 90*s)):
            text('21', .17, (0, -.006, -.17), 'paint#e8e4d0', t=.006)
        with at(s*1.972, 1.4, .61, (0, 0, 90*s)):
            extr(star(5, .11, .044), .008, (0, -.006, 0), 'paint#e8e4d0', b=0); torus(.135, .008, (0, -.006, 0), 'paint#e8e4d0', axis='y', seg=36, seg2=5)
        for k in range(3):       # hazard bars on the pod noses
            box(.05, .5, .006, (s*1.58-.14+.14*k, -1.45, .981), 'paint#d8a020', (0, 0, 28), b=0)
        for y in (-.75, -.05, .65, 1.35):
            box(.62, .02, .012, (s*1.58, y, .974), 'black', b=0)
            for k in (-.2, .2):
                bolt((s*1.58+k, y+.3, .98), (0, 0, 1), .018, 'steel', washer=False)
        with at(s*1.58, .3, .98):          # filler cap
            lathe([(0, 0), (.09, 0), (.095, .008), (.09, .022), (.05, .026), (0, .026)], m=c2, seg=28); rbox(.1, .02, .018, (0, 0, .024), d, r=.006)
    # reactive armour tiles on the glacis
    for r_ in range(2):
        for i in range(4):
            t = (.25+.42*r_)
            y, z = -2.3+.82*t, .81+.32*t
            with at(-.51+.34*i, y, z, (21.5, 0, 0)):
                box(.31, .3, .05, (0, 0, .015), c2, b=.012)
                for x in sides():
                    for q in sides():
                        bolt((x*.12, q*.11, .065), (0, 0, 1), .014, 'steel', washer=False)
    for s in sides():
        # headlamps in guards, tow hooks
        lamp((s*.88, -1.98, .87), (s*.15, -1, .1), .085, d, 'glow#e8faff*1.9')
        for k in (-.06, .06):
            tube([(s*.88+k, -1.9, .78), (s*.89+k, -2.1, .82), (s*.89+k, -2.1, .93), (s*.88+k, -1.9, .98)], .009, d, 8, 3)
        torus(.06, .018, (s*.5, -2.33, .66), 'steel', axis='x', seg=22, seg2=9)
        # hover pods: armoured skirts over thruster banks
        X = 1.58
        P = lambda k, z: [(s*X+x*.36*k, y) for x, y in ((-1, -1.7), (-.4, -2.05), (.4, -2.05), (1, -1.7), (1, 1.75), (.5, 2.05), (-.5, 2.05), (-1, 1.75))][::1]
        slabs([(.36, P(.82, 0)), (.44, P(.98, 0)), (.78, P(1, 0)), (.95, P(.72, 0)), (.98, P(.6, 0))], c, soft=20)
        for i in range(5):
            y = -1.4+.7*i
            with at(s*(X+.365), y, .61, (0, 0, 90*s)):
                panel(.62, .36, .05, (0, 0, 0), c2, .05, True)
                if i % 2:
                    vent(.34, .16, 4, (0, -.03, 0), d, .02)
            with at(s*X, y, .33):
                lathe([(0, .06), (.2, .06), (.24, .03), (.25, -.03), (.22, -.05), (.19, -.03), (.17, .02), (0, .02)], m=d, seg=30); lathe([(0, .0), (.165, .0), (.14, -.02), (0, -.03)], m='glow#3ad8ff*2', seg=26)
        for y in (-1.0, .2, 1.4):
            beam((s*1.02, y, .74), (s*1.3, y, .72), .22, .1, d, (0, 0, 1))
        # stowage and exhausts
        with aim((s*.5, 1.98, .92), (0, 1, .08)):
            lathe([(.2, -.1), (.2, .1), (.17, .16), (.15, .16), (.14, .02), (0, .02)], m='darksteel', seg=40); lathe([(0, .02), (.138, .02), (.09, .06), (0, .1)], m='glow#ff8a2a*2', seg=30)
            for i in range(8):
                box(.05, .012, .07, tuple(polar(.185, i*TAU/8, .1)), 'darksteel', (0, 0, i*45), b=.002)
    for i in range(6):
        box(.9, .05, .03, (0, 1.05+.12*i, 1.185), d, (24, 0, 0), b=.006)
    with node('turret', 0, .15, 1.18):
        lathe([(0, 0), (.9, 0), (.92, .02), (.92, .06), (.86, .09), (0, .09)], m=d, seg=60)
        for i in range(24):
            bolt(polar(.89, i*TAU/24, .078), (0, 0, 1), .013, 'steel', washer=False)
        T = lambda f, b, w, wf, wb, m_=.35: [(-wf, -f), (wf, -f), (w, -f+m_), (w, b-.3), (wb, b), (-wb, b), (-w, b-.3), (-w, -f+m_)]
        slabs([(.09, T(.8, 1.0, .82, .35, .6)), (.26, T(1.02, 1.15, 1.0, .42, .7)), (.32, T(1.02, 1.15, 1.0, .42, .7)), (.6, T(.62, .95, .7, .36, .52)), (.63, T(.55, .9, .64, .32, .48))], c, soft=20)
        for s in sides():
            # cheek plates, smoke launchers, side number
            with at(s*.69, -.77, .3, (0, 0, s*41)):
                if True:
                    extr([(-.3, -.12), (.3, -.12), (.24, .16), (-.24, .16)], .06, (0, -.03, 0), c2, b=.014)
                    for x in (-.2, .2):
                        bolt((x, -.062, .08), r=.02, m='steel', washer=False); bolt((x, -.062, -.06), r=.02, m='steel', washer=False)
            with at(s*.93, .3, .48, (0, s*32, 0)):
                for k in range(4):
                    with at(0, -.2+.12*k, 0, (52, 0, s*-20)):
                        lathe([(0, 0), (.042, 0), (.045, .01), (.045, .17), (.036, .175), (.034, .13), (0, .13)], m=d, seg=24)
                box(.06, .5, .06, (0, -.02, -.03), 'steel', b=.01)
            with at(s*.885, .5, .43, (0, 0, 90*s)):
                with at(rot=(-46, 0, 0)):
                    text('07', .17, (0, -.02, -.07), 'paint#e8e4d4', t=.02)
        # mantlet and twin-rail plasma cannon
        with node('barrel', 0, -.95, .32):
            loft([[(x*w_, y, z*h_) for x, z in rrect(2, 2, .4, 4)] for y, w_, h_ in ((.15, .2, .13), (0, .3, .19), (-.12, .3, .19), (-.22, .22, .15))], d, soft=35)
            for s in sides():
                loft([[(s*.105+x*.045, y, z*h_) for x, z in rrect(2, 2, .4, 3)] for y, h_ in ((-.15, .11), (-.9, .1), (-2.0, .075), (-2.12, .06))], c2, soft=35)
                box(.012, 1.7, .03, (s*.152, -1.1, -.015), 'glow#3affc0*1.5', b=0)
            tube([(0, -.2, 0), (0, -2.05, 0)], .035, 'glow#4affc8*2.1', 16, 0)
            for k in range(6):
                y = -.42-.29*k
                extr(rrect(.35-.012*k, .26-.012*k, .05, 4), .07, (0, y, 0), 'steel' if k % 2 else d, b=.012, holes=[rrect(.3-.012*k, .2-.012*k, .03, 3)])
            for k in range(26):
                torus(.05, .007, (0, -.32-.065*k, 0), 'copper', axis='y', seg=16, seg2=5)
            extr(rrect(.36, .28, .06, 5), .18, (0, -2.127, .001), d, b=.02, holes=[rrect(.13, .13, .05, 5)])
            for s in sides():
                hose([(s*.2, .05, .12), (s*.24, -.3, .16), (s*.17, -.62, .13)], .026, 18)
        # cupola, hatch, sight, antennas, coax
        with at(.27, .35, .62):
            lathe([(0, 0), (.25, 0), (.26, .02), (.26, .07), (.23, .09), (.21, .09), (.2, .1), (.05, .13), (0, .13)], m=c2, seg=48)
            for i in range(7):
                a = i*TAU/7
                with at(*polar(.235, a, .05), rot=(0, 0, math.degrees(a)+90)):
                    box(.1, .05, .06, m=d, b=.008); box(.07, .01, .03, (0, -.024, .015), 'gem#5ab0d8', b=0)
            tube([(-.06, .0, .125), (-.06, 0, .15), (.06, 0, .15), (.06, 0, .125)], .009, 'steel', 9, 0)
        with at(-.3, .1, .62):
            rbox(.26, .3, .2, m=d, r=.03); box(.2, .02, .1, (0, -.152, .06), 'gloss#0a0e14', b=.005); box(.15, .01, .02, (0, -.164, .1), 'glow#ff4a3a*1.8', b=0); lathe([(0, 0), (.03, 0), (.03, .03), (0, .035)], (.05, -.155, .085), 'gem#5a3ac8', 20, rot=(90, 0, 0))
        for x, h in ((-.52, 1.15), (-.42, .7)):
            lathe([(0, 0), (.03, 0), (.025, .05), (.012, .08), (0, .08)], (x, .72, .6), 'rubber', 20); tube([(x, .72, .66), (x-.02, .77, .6+h*.6), (x-.05, .86, .6+h)], [.007, .005, .003], 'steel', 7, 4)
        for k in range(2):
            rbox(.5, .16, .2, (-.0+(k-.5)*.6, 1.19, .2), c2, r=.02)
            for x in sides():
                box(.03, .17, .22, ((k-.5)*.6+x*.15, 1.19, .19), 'leather#3a2c20', b=.004)


@asset('scifi', 'suit-locker-rack', SS, 'astronaut equipment storage helmet')
def _():
    d, w = 'gunmetal', 'metal#b4bac2'
    box(1.34, .66, .06, m=d, b=.012); box(1.24, .56, .05, (0, 0, .06), 'steel', b=.01)
    vent(.8, .035, 2, (0, -.335, .032), d=.012)
    # cabinet with ribbed back, lit sides and header
    box(1.28, .04, 2.1, (0, .28, .1), w, b=.004)
    for i in range(9):
        box(.05, .02, 1.9, (-.52+.13*i, .255, .2), d if i % 2 else 'metal#9aa2ac', b=.005)
    for s in sides():
        loft([[(s*.62+x*.045, y, z) for x, y in ((-1, -.3), (1, -.27), (1, .29), (-1, .29))] for z in (.1, 2.2)], w, soft=20)
        box(.016, .016, 1.9, (s*.572, -.285, .2), 'glow#3ad8ff*1.5', b=0)
        for k in range(4):
            with at(s*.667, .02, .42+.48*k, (0, 0, 90*s)):
                panel(.46, .42, .014, m='metal#9aa2ac', r=.03)
    slabs([(2.18, [(-.67, -.33), (.67, -.33), (.67, .31), (-.67, .31)]), (2.22, [(-.69, -.36), (.69, -.36), (.69, .32), (-.69, .32)]), (2.36, [(-.69, -.32), (.69, -.32), (.69, .32), (-.69, .32)]), (2.4, [(-.62, -.24), (.62, -.24), (.62, .28), (-.62, .28)])], d, soft=20)
    with at(0, -.345, 2.29, (-16, 0, 0)):
        box(.66, .01, .09, (0, 0, -.045), 'gloss#0a0e14', b=.003); text('SUIT 04', .052, (-.08, -.0065, -.026), 'glow#3ad8ff*1.7', t=.002)
        for i in range(4):
            box(.02, .004, .045, (.2+.03*i, -.007, -.022), 'glow'+('#5aff8a' if i < 3 else '#ff5a4a')+'*1.5', b=0)
    for x in (-.35, .35):
        box(.3, .1, .01, (x, -.12, 2.17), 'glow#f0faff*1.7', b=0)
    # hanging bar, hooks
    rod((-.57, .1, 2.05), (.57, .1, 2.05), .018, 'chrome', seg=18)
    # side storage: gloves shelf, tether, tank
    with at(-.44, .06, .11):
        for s in sides():
            with at(0, -.09+.13*(s > 0), 0):
                lathe([(0, 0), (.06, 0), (.065, .01), (.065, .46), (.05, .51), (.02, .53), (.02, .56), (0, .56)], m='plastic#e8eaec' if s > 0 else 'enamel#e07a1a', seg=32); lathe([(.0655, .1), (.067, .1), (.067, .16), (.0655, .16)], m='plastic#2a5ab0', seg=32); lathe([(0, .56), (.03, .56), (.03, .6), (0, .61)], m='brass', seg=20)
                torus(.0665, .006, (0, 0, .36), 'black', seg=30, seg2=6)
    with at(.45, .12, 1.5):
        t = np.linspace(0, 1, 120)
        tube(np.c_[.07*np.sin(t*TAU*6)+0*t, -.02-.05*t, -.16+.16*np.cos(t*TAU*6)], .0075, 'rope#e8761a', 7, 0); rod((0, .12, .02), (0, -.09, .02), .01, 'steel'); torus(.03, .006, (0, -.1, -.33), 'chrome', axis='y', seg=20, seg2=7)
    # the suit, with its own folds, joints and pack
    W, o = 'cloth#e8eaec', 'cloth#e07a1a'
    sdf([((0, .05, 1.0), (0, .05, 1.35), .17, .2, '#ffffff')]+[q for s in sides() for q in (((s*.17, .05, 1.42), (s*.33, .03, 1.1), .09, .075, '#ffffff'), ((s*.33, .03, 1.1), (s*.34, -.02, .82), .075, .065, '#ffffff'), ((s*.1, .05, .95), (s*.13, .03, .55), .11, .085, '#ffffff'), ((s*.13, .03, .55), (s*.13, .03, .25), .085, .08, '#ffffff'))], .03, 66, W)
    for s in sides():
        [torus(q, .014, p, o, rot=r, seg=22, seg2=6) for q, p, r in ((.092, (s*.13, .03, .45), (0, 0, 0)), (.072, (s*.337, -.0, .95), (8, 0, 0)))]; sdf([((s*.13, .05, .17), (s*.13, -.08, .15), .075, .065, '#ffffff')], .01, 24, 'rubber#4a5058'); torus(.066, .015, (s*.34, -.02, .83), 'chrome', seg=20, seg2=6); ball(.06, (s*.345, -.03, .75), 'rubber#4a5058', s=(.8, 1, 1.2), seg=14, rows=9)
    torus(.13, .025, (0, .05, 1.55), 'chrome', seg=28, seg2=8); ball(.175, (0, .04, 1.72), 'gloss#f0f2f4', seg=32, rows=20); ball(.15, (0, -.02, 1.73), 'gem#d8902a', s=(1, 1, .85), seg=28, rows=16); box(.24, .08, .16, (0, -.15, 1.2), 'plastic#c8ccd2', b=.02); [cyl(.014, .02, (-.07+i*.045, -.2, 1.28), 'gloss'+q, axis='y', c=True, seg=10) for i, q in enumerate(('#d8302a', '#f0b030', '#3aa04a', '#3a7ad0'))]; [tube([(s*.09, -.14, 1.24), (s*.2, -.2, 1.1), (s*.18, .1, 1.05)], .016, 'rubber#4a5058', 7) for s in sides()]; extr([(0, 0), (.08, 0), (.08, .05), (0, .05)], .01, (.08, -.155, 1.42), 'paint#2a5ab0', b=0)


@asset('scifi', 'warp-core-column', SS+' first-person-puzzle', 'starship engine reactor')
def _():
    d, st = 'gunmetal', 'steel'
    # octagonal deck and ceiling collars
    for z, h, r in ((0, .07, 1.02), (.07, .1, .96)):
        extr(circ(r, 8, start=22.5), h, (0, 0, z+h/2), d, 'xy', b=.02)
    for i in range(8):
        with at(rot=(0, 0, 45*i)):
            box(.5, .02, .025, (0, -.945, .035), 'glow#3a9aff*1.7', b=0)
            extr([(-.27, 0), (.27, 0), (.19, .24), (-.19, .24)], .014, (0, -.6, .176), st, 'xy', b=.003, rot=(0, 0, 0)) if i != 0 else None
            for x in (-.2, .2):
                screw((x, -.87, .1705), (0, 0, 1), .014, st)
    lathe([(.62, .17), (.6, .22), (.52, .26), (.5, .32), (.42, .36), (.4, .46), (.33, .5), (.3, .56), (0, .56)], m=st, seg=64, soft=35)
    lathe([(0, 3.02), (.3, 3.02), (.33, 3.08), (.4, 3.12), (.42, 3.22), (.52, 3.26), (.54, 3.34), (.64, 3.38), (.66, 3.44), (0, 3.44)], m=st, seg=64, soft=35)
    extr(circ(.9, 8, start=22.5), .14, (0, 0, 3.5), d, 'xy', b=.02); extr(circ(.7, 8, start=22.5), .06, (0, 0, 3.6), d, 'xy', b=.015)
    for z in (.41, 3.17):
        for i in range(16):
            bolt(polar(.41, i*TAU/16, z), (math.cos(i*TAU/16), math.sin(i*TAU/16), 0), .016, 'chrome', washer=False)
    # containment tube and plasma: twisted filaments round a bright spine
    lathe([(.232, .55), (.24, .56), (.24, 3.01), (.232, 3.02)], m='glass#a8d8ff', seg=48)
    t = np.linspace(0, 1, 90)
    tube(np.c_[.012*np.sin(t*40), .012*np.cos(t*33), .56+2.46*t], .05+.016*np.sin(t*62), 'glow#d8f4ff*2.4', 14, 0)
    for k in range(3):
        a = t*TAU*3.2+k*TAU/3
        r = .12+.03*np.sin(t*24+k)
        tube(np.c_[r*np.cos(a), r*np.sin(a), .56+2.46*t], .013+.006*np.sin(t*50+k), 'glow'+('#4a9aff', '#7ad0ff', '#6a6aff')[k]+'*2', 8, 0)
    for i in range(24):
        a = i*2.4
        ball(rand(.007, .016), (rand(.08, .2)*math.cos(a), rand(.08, .2)*math.sin(a), .65+2.3*i/24), 'glow#c8f0ff*2.3', seg=9, rows=6)
    # field coils: wound rings between clamps, alternately lit
    for i in range(8):
        z = .72+.3*i
        lathe([(.246, z-.05), (.3, z-.055), (.335, z-.04), (.335, z+.04), (.3, z+.055), (.246, z+.05)], m=d if i % 2 else 'metal#8e96a0', seg=56, soft=35)
        if i % 2:
            for k in range(5):
                torus(.337, .007, (0, 0, z-.026+.013*k), 'copper', seg=52, seg2=6)
        else:
            lathe([(.334, z-.014), (.341, z-.012), (.341, z+.012), (.334, z+.014)], m='glow#3a9aff*2', seg=56)
        for k in range(6):
            with at(rot=(0, 0, 60*k+30*(i % 2))):
                box(.05, .06, .13, (.335, 0, z-.065), st, b=.008)
    # four struts with injectors and coolant pipes
    for a in (45, 135, 225, 315):
        with at(rot=(0, 0, a)):
            sweep(path([(.82, 0, .17), (.82, 0, .7), (.66, 0, 1.25), (.62, 0, 1.85), (.66, 0, 2.45), (.78, 0, 3.0), (.78, 0, 3.43)], 34), lambda t, q: .058+.006*np.cos(q*2), st, 18, up=(0, 1, 0), flat=.75)
            for s in sides():
                tube([(.72, s*.09, .17), (.72, s*.09, .75), (.57, s*.1, 1.3), (.54, s*.1, 1.85), (.57, s*.1, 2.4), (.69, s*.09, 2.95), (.69, s*.09, 3.43)], .021, 'copper' if s > 0 else 'enamel#2f6fb8', 12, 5)
                for z in (1.45, 2.25):
                    fitting((.548, s*.1, z), (0, 0, 1), .021)
            for z in (1.3, 1.85, 2.4):
                rbox(.1, .28, .09, (.6, 0, z-.045), d, r=.014)
            with aim((.56, 0, 1.85), (-1, 0, 0)):
                lathe([(0, 0), (.055, 0), (.06, .02), (.06, .08), (.045, .1), (.045, .14), (.03, .17), (.022, .23), (0, .23)], m='chrome', seg=30); lathe([(.0605, .035), (.064, .037), (.064, .063), (.0605, .065)], m='glow#ffb03a*1.8', seg=30)
            box(.02, .03, .4, (.875, 0, .3), 'glow#3a9aff*1.5', b=0)
    # operator console
    with at(0, -.98, .17):
        extr([(-.18, 0), (.14, 0), (.14, .84), (.06, .98), (-.2, .78), (-.12, .62)], .7, m=d, plane='yz', b=.018)
        with at(0, -.076, .893, (-52.5, 0, 0)):
            box(.6, .012, .24, (0, .0, -.12), 'gloss#0a0e14', b=.003)
            for i in range(3):
                screen(.18, .1, (-.19+.19*i, -.006, .055), ('#3a9aff', '#5aff8a', '#ffb03a')[i], seed=i+3)
            for i in range(20):
                box(.036, .012, .02, (-.24+.053*(i % 10), -.01, -.045-.036*(i//10)), 'glow'+('#ff5a3a', '#ffc83a', '#5aff8a', '#3ad8ff')[(i*7+i//10) % 4]+'*1.4' if i % 3 else st, b=.003)
        vent(.4, .22, 6, (0, -.128, .3), d); box(.6, .02, .012, (0, -.17, .7), 'glow#3a9aff*1.6', b=0)
        for s in sides():
            tube([(s*.25, -.2, .77), (s*.25, -.25, .8), (0, -.26, .8)], .012, 'chrome', 11, 4)


@asset('buildings', 'space-elevator-station', 'space-exploration city-builder 4x-strategy', 'futuristic launch cable tower')
def _():
    c, d, g = 'plastic#e6e9ec', 'gunmetal', 'gem#2a4a6a'
    # plaza: ringed ground slab, landing pads, trees
    lathe([(0, 0), (3.5, 0), (3.52, .04), (3.45, .08), (3.0, .09), (2.98, .07), (2.8, .07), (2.78, .1), (2.4, .14), (0, .14)], m='concrete#a8aeb2', seg=88, soft=30)
    lathe([(2.8, .071), (2.8, .085), (2.96, .085), (2.96, .071)], m='glow#3ad8ff*1.3', seg=88)
    # flared tower body with window bands
    H = [(2.1, .14), (1.98, .3), (1.55, .62), (1.2, 1.1), (.93, 1.8), (.76, 2.6), (.66, 3.4), (.62, 4.1)]
    pr = A(spline(H, 5))
    rz = lambda z: float(np.interp(z, pr[:, 1], pr[:, 0]))
    n = 80
    a = np.arange(n)*TAU/n
    loft([np.c_[r*(1+.035*np.cos(a*10))*np.cos(a), r*(1+.035*np.cos(a*10))*np.sin(a), np.full(n, z)] for r, z in pr], c, soft=60)
    for z, h_, k in ((.75, .1, 40), (1.15, .1, 32), (1.55, .09, 28), (2.0, .09, 24), (2.45, .08, 22), (2.9, .08, 20), (3.35, .08, 20)):
        r = rz(z+h_/2)*1.036
        lathe([(rz(z)*1.03, z), (r+.012, z), (rz(z+h_)*1.036+.012, z+h_), (rz(z+h_)*1.03, z+h_)], m=g, seg=60)
        for i in range(k):
            t = i*TAU/k
            if (i*7+int(z*10)) % 5 < 3:
                with at(*polar(r+.013, t, z+h_*.18), rot=(0, 0, math.degrees(t)+90)):
                    box(.06*r**.4, .008, h_*.62, m='glow#ffe0a0*1.4', b=0)
    for z in (1.4, 2.7, 3.7):
        r = rz(z)*1.04
        lathe([(r-.03, z-.03), (r+.05, z-.025), (r+.07, z), (r+.05, z+.025), (r-.03, z+.03)], m=d, seg=64); lathe([(r+.068, z-.008), (r+.076, z-.006), (r+.076, z+.006), (r+.068, z+.008)], m='glow#3ad8ff*1.8', seg=64)
    # five buttress legs carrying transit tubes to pads
    for i in range(5):
        with at(rot=(0, 0, 72*i)):
            sweep(path([(2.95, 0, .05), (2.75, 0, .55), (2.1, 0, 1.25), (1.35, 0, 2.2), (.85, 0, 3.4), (.7, 0, 3.95)], 34), lambda t, q: np.interp(t, [0, .2, 1], [.2, .16, .08])*(1+.05*np.cos(q*4)), c, 20, up=(0, 1, 0), flat=.7)
            tube([(2.98, 0, .5), (2.2, 0, 1.38), (1.42, 0, 2.34), (.9, 0, 3.5)], .014, 'glow#3ad8ff*1.6', 7, 5)
            for k in range(4):       # struts back to the tower
                t = .3+.17*k
                q = path([(2.95, 0, .05), (2.75, 0, .55), (2.1, 0, 1.25), (1.35, 0, 2.2), (.85, 0, 3.4), (.7, 0, 3.95)], 34)[int(t*33)]
                rod(tuple(q), (rz(q[2]-.1), 0, q[2]-.1), .03, d, seg=8)
            lathe([(.0, .08), (.52, .08), (.54, .1), (.54, .15), (.5, .17), (0, .17)], (2.98, 0, 0), c, 44)
            with at(2.98, 0, .1705):
                lathe([(.38, 0), (.38, .004), (.42, .004), (.42, 0)], m='paint#e8a020', seg=40)
                for k in sides():
                    box(.05, .26, .004, (k*.1, 0, 0), 'white', b=0)
                box(.2, .05, .004, m='white', b=0)
                for k in range(8):
                    ball(.016, polar(.49, k*TAU/8, .004), 'glow#5aff8a*2', s=(1, 1, .7), seg=9, rows=5)
            with at(rot=(0, 0, 36)):
                for x, y in ((2.55, -.35), (2.62, .3), (2.35, 0)):
                    with at(x, y, .13):
                        rod((0, 0, 0), (0, 0, .1), .014, 'bark'); blob(.13, (0, 0, .2), 'leaf#4a7a3a', (1, 1, .9), n=.25, freq=4, sub=2)
                with at(3.0, 0, .09, (0, 0, 90)):      # hangar huts
                    rbox(.42, .3, .16, m=c, r=.03); box(.24, .01, .1, (0, -.151, .02), g, b=0); box(.3, .08, .04, (0, .04, .16), d, b=.008)
    # shuttle on one pad
    with at(2.98*math.cos(math.radians(-72)), 2.98*math.sin(math.radians(-72)), .2, (0, 0, 20)):
        bodyshell([(-.3, .015, .05, .07), (-.22, .06, .02, .12), (0, .09, .01, .17), (.2, .08, .02, .16), (.28, .05, .04, .13)], c, n=20, e=2.4)
        for s in sides():
            extr([(.05, -.05), (.24, .12), (.24, .2), (.05, .14)] if s > 0 else [(-.05, -.05), (-.05, .14), (-.24, .2), (-.24, .12)], .014, (0, 0, .06), c, 'xy', b=.003); rod((s*.05, .27, .08), (s*.05, .31, .08), .025, d, seg=12)
        ball(.045, (0, -.17, .12), 'gem#2a4a6a', s=(.9, 1.4, .6), seg=14, rows=8)
    # saucer hub
    lathe([(.6, 4.05), (.75, 4.12), (1.35, 4.27), (1.55, 4.36), (1.6, 4.42), (1.58, 4.48), (1.5, 4.52), (1.48, 4.6), (1.3, 4.68), (.9, 4.74), (.55, 4.78), (.5, 4.86), (.42, 4.94), (0, 4.94)], m=c, seg=80, soft=45)
    lathe([(1.592, 4.4), (1.612, 4.405), (1.612, 4.43), (1.592, 4.437)], m='glow#3ad8ff*1.9', seg=80)
    lathe([(1.47, 4.525), (1.5, 4.525), (1.488, 4.598), (1.46, 4.598)], m=g, seg=80)
    for i in range(44):
        if i % 4:
            t = i*TAU/44
            with at(*polar(1.497, t, 4.54), rot=(0, 0, math.degrees(t)+90)):
                box(.13, .008, .04, m='glow#ffe0a0*1.4', b=0)
    for i in range(16):
        with at(rot=(0, 0, 22.5*i)):
            box(.55, .035, .02, (1.1, 0, 4.71), d, (0, 9, 0), b=.004)
            box(.5, .04, .04, (1.0, 0, 4.18), d, (0, -14, 0), b=.006)
    for i in range(4):
        with at(rot=(0, 0, 90*i+20)):
            tube([(.8, 0, 4.74), (.8, 0, 5.15)], .012, d, 7, 0); sheet(lambda u, v: (.8+.14*v*math.cos(u*TAU), .14*v*math.sin(u*TAU), 5.1+.07*v*v), 18, 4, c, .008) if i % 2 else ball(.02, (.8, 0, 5.16), 'glow#ff4a3a*2', seg=10, rows=6)
    # ribbon cables rising to the counterweight, with the climber
    for i in range(3):
        t = i*TAU/3
        rod((.19*math.cos(t), .19*math.sin(t), 4.9), (.19*math.cos(t), .19*math.sin(t), 10.2), .022, 'steel', seg=8)
    rod((0, 0, 4.9), (0, 0, 10.2), .04, 'darksteel', seg=12)
    for z in np.arange(5.4, 10.1, .52):
        if abs(z-7.1) > .75:
            lathe([(.14, -.012), (.23, -.015), (.23, .015), (.14, .012), (.14, -.012)], (0, 0, z), d, 28)
            for i in range(3):
                rod((0, 0, z), polar(.19, i*TAU/3, z), .012, d, seg=6)
    lathe([(.0, 10.15), (.2, 10.15), (.26, 10.2), (.26, 10.28), (.12, 10.36), (.03, 10.4), (.02, 10.7), (0, 10.72)], m=c, seg=36); ball(.035, (0, 0, 10.74), 'glow#ff4a3a*2.2', seg=14, rows=8)
    with node('climber', 0, 0, 7.1):
        lathe([(.1, -.66), (.26, -.62), (.38, -.45), (.45, -.2), (.47, .1), (.44, .36), (.34, .58), (.2, .68), (.1, .7)], m=c, seg=60, sm=1, soft=60)
        lathe([(.468, .0), (.476, .01), (.472, .15), (.46, .16)], m=g, seg=60)
        for i in range(14):
            t = i*TAU/14
            with at(*polar(.476, t, .03), rot=(0, 0, math.degrees(t)+90)):
                box(.12, .01, .095, m='glow#ffe0a0*1.4' if i % 3 else g, b=0)
        for z, r in ((-.2, .452), (.36, .444)):
            torus(r, .018, (0, 0, z), d, seg=60, seg2=8)
        lathe([(.452, -.275), (.445, -.29), (.435, -.33), (.42, -.33)], m='glow#ffb03a*1.9', seg=60)
        for i in range(3):
            with at(rot=(0, 0, 120*i+60)):
                box(.05, .16, .5, (.45, 0, -.3), d, b=.012); lathe([(0, 0), (.05, 0), (.07, -.09), (.05, -.09), (0, -.04)], (.45, 0, -.3), 'darksteel', 20)
                extr([(.4, -.1), (.86, -.2), (.86, .06), (.4, .16)], .015, (0, 0, .2), 'gloss#1a2f5a', b=.003)
                for k in range(3):
                    box(.006, .02, .25, (.5+.12*k, 0, .2-.14), 'steel', b=0)
