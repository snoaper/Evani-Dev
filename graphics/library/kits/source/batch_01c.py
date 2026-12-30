"""Batch 1: food and home."""
from batch_01_kit import *  # noqa: F401,F403
import batch_05kit as K
from families import text


# ---- food
@asset('food', 'cheeseburger-deluxe', FOOD, 'fast food meal')
def _():
    # toasted heel, dressed layers, seeded crown
    round_loft([(.046, 0), (.054, .003), (.0575, .010), (.0565, .017), (.052, .0195)], 'food', wob=((3, .01, 0), (7, .006, 0)), tint=lambda V: blend(np.clip(V[:, 2]/.018, 0, 1)**1.5, '#a8642a', '#c98a45', '#f0d3a0'))

    def leafy(m, r0, z, seed, amp=.006, over=.013):
        sheet(lambda u, v: ((r0*v+.008*v*math.sin(u*TAU*3+seed))*math.cos(u*TAU), (r0*v+.008*v*math.sin(u*TAU*3+seed))*math.sin(u*TAU),
                            z+amp*v**3*math.sin(u*TAU*13+seed)+amp*.6*v**4*math.sin(u*TAU*29+seed)-over*max(0, v-.8)*3), 150, 7, m, .0009, tint=('#5f9a2f', '#b8d873') if m == 'leaf' else None)
    leafy('leaf', .066, .0215, 1)
    leafy('leaf', .063, .0235, 4)
    # flame-grilled patty: craggy crust
    def patty(z, seed):
        n = len(S.parts)
        round_loft([(.050, 0), (.0565, .003), (.0585, .0085), (.0565, .014), (.050, .0165), (.030, .0170), (.012, .0172)], 'food', 64, (0, 0, z), wob=((5, .015, 0), (11, .012, 200), (23, .012, 90)))
        p = S.parts[n]
        k = waves(p.local/.06, 12, seed)*.5+waves(p.local/.06, 26, seed+1)*.5
        p.V = p.V+[0, 0, 1]*(k*.0009)[:, None]+p.local*[1, 1, 0]*(k*.030)[:, None]
        p.local = p.V.copy()
        paint(p, lambda V: blend(.5+.6*k, '#2c140b', '#5c3018', '#8a5230'))

    def cheese(z, rot, m='gloss#f2a51e'):
        def f(u, v):
            x, y = (u-.5)*.112, (v-.5)*.112
            r = math.hypot(x, y)
            q = max(0, r-.0555)
            return x*(1-.10*min(1, q*30)), y*(1-.10*min(1, q*30)), z-q*1.15-6*q*q
        sheet(f, 22, 22, m, .0024, rot=(0, 0, rot))
    patty(.0265, 3)
    cheese(.0455, 25)
    patty(.0480, 9)
    cheese(.0668, 68)
    # tomato slices with skin and seeds, onion rings, pickles
    for x, y, r in ((.024, .008, .029), (-.020, .018, .028), (-.006, -.025, .029)):
        with at(x, y, .0692, (rand(-3, 3), rand(-3, 3), rand(0, 90))):
            lathe([(0, 0), (r, 0), (r+.0006, .002), (r, .0045), (0, .0045)], m='gloss#c22a1c', seg=36)
            cyl(r*.90, .0004, (0, 0, .0044), 'gloss#e2674a', seg=32, b=0)
            for i in ring(6, r*.55):
                ball(r*.17, (0, 0, .0046), 'gloss#d9a04a', s=(1.3, .9, .12), seg=12, rows=6)
    for x, y, r in ((.018, -.022, .024), (-.024, .004, .021), (.012, .026, .019)):
        for k in (1, .78):
            torus(r*k, .0016, (x, y, .0752), 'gloss#e9dcee' if k == 1 else 'gloss#b87ab0', (rand(-4, 4), rand(-4, 4), 0), 36, 8)
    for x, y in ((.044, .026), (-.045, -.022), (.030, -.045)):
        with at(x, y, .0775, (rand(-12, 12), rand(-12, 12), 0)):
            lathe([(0, 0), (.0125, 0), (.0130, .0010), (.0125, .0020), (0, .0020)], m='gloss#6f8a2a', seg=28, flute=(14, .03))
            cyl(.0105, .0003, (0, 0, .0019), 'gloss#a9b85a', seg=24, b=0)
    # sauce dribbles
    for a, l in ((20, .012), (95, .018), (160, .010), (235, .020), (300, .013)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        tube([(.045*c, .045*s, .080), (.058*c, .058*s, .079), (.0605*c, .0605*s, .079-l*.6), (.0600*c, .0600*s, .079-l)], [.003, .0032, .0024, .0034], 'gloss#f2dcae' if a % 2 else 'gloss#c2341f', 10, 5)
    pr = spline([(.050, 0), (.0585, .0045), (.0605, .013), (.0570, .024), (.046, .035), (.028, .0425), (.010, .0452), (.001, .0454)], 4)
    round_loft(pr, 'gloss', 64, (0, 0, .0800), wob=((3, .010, 9), (5, .006, 30), (9, .004, 0)), tint=lambda V: blend(V[:, 2]/.045+.10*waves(V/.06, 7, 4), '#f0d09a', '#c98238', '#a9591f', '#8f4617'))
    for i, (x, y) in enumerate(dots(110, .052)):
        r = math.hypot(x, y)
        z = np.interp(r, pr[::-1, 0], pr[::-1, 1])
        t = math.degrees(math.atan2(np.interp(r+.002, pr[::-1, 0], pr[::-1, 1])-np.interp(r-.002, pr[::-1, 0], pr[::-1, 1]), .004))
        if rand() < .85:
            with at(x+rand(-.0015, .0015), y+rand(-.0015, .0015), .0803+z, (0, 0, math.degrees(math.atan2(y, x)))):
                ball(.0019, (0, 0, 0), 'food#f4e6c2', s=(1.0, 1.55, .55), rot=(0, -t, rand(-60, 60)), seg=9, rows=6)


@asset('food', 'pizza-pepperoni-sliced', FOOD, 'italian meal')
def _():
    # round board with handle, grain across
    lathe([(0, 0), (.198, 0), (.204, .003), (.204, .011), (.198, .014), (0, .014)], m='birch', seg=64)
    extr(soften([(.19, -.030), (.27, -.022), (.315, -.026), (.325, 0), (.315, .026), (.27, .022), (.19, .030)], .012), .014, (0, 0, 0), 'birch', 'xy', b=.003, holes=[circ(.007, 20, .302, 0)])
    g = np.random.default_rng(7)
    ph = g.uniform(0, TAU, 6)
    for i in range(8):
        out, lift = (.062, .000) if i == 6 else (.0035, 0)
        with at(0, 0, .0142, (0, 0, i*45+22.5)):
            with at(out, 0, lift):
                h0 = math.radians(21.9)

                def crust(r, t):
                    """Height of the pie at radius r (0..1) and angle t."""
                    b = 1+.10*math.sin(t*9+ph[i % 6])+.06*math.sin(t*23+i)
                    rim = max(0, 1-((r-.915)/.085)**2)**.5*.0165*b if r > .83 else 0
                    return .0052+rim+.0004*math.sin(r*40+t*30)
                # top skin: cheese inside, blistered crust outside
                n = len(S.parts)
                nu, nv = 40, 20
                rs = np.r_[np.linspace(.02, .82, 22), np.linspace(.84, .995, 12), 1.0]
                V, F, C = [], [], []
                for a_, r in enumerate(rs):
                    for b_ in range(nv+1):
                        t = -h0+2*h0*b_/nv
                        z = crust(r, t) if r < 1 else .0015
                        V.append((.176*r*math.cos(t), .176*r*math.sin(t), z))
                        k = .5+.5*math.sin(t*31+r*19+i)*math.sin(r*47+t*9)
                        if r < .845:
                            q_ = waves(np.array([[r*math.cos(t), r*math.sin(t), i*.7]]), 9, 40+i)[0]
                            c = blend([.55+.42*q_+.12*(k-.5)], '#dc9a35', '#f3cf78', '#fbeab8')[0]
                            e_ = min(1, max(0, (r-.785)/.03+.35*math.sin(t*37+i))+max(0, (-q_-.62)*5))
                            c = c*(1-e_)+lin('#b02a14')*e_
                        else:
                            c = blend([.30+.45*(crust(r, t)-.005)/.017+.35*(k-.5)], '#ecc98c', '#cf8f45', '#8a4a1e')[0]
                        C.append(c)
                        if a_ and b_:
                            q = len(V)-1
                            F += [(q-nv-2, q-1, q), (q-nv-2, q, q-nv-1)]
                emit(V, F, 'food', soft=70, tint=np.array(C))
                # cut faces and base
                for s in sides():
                    P = np.array([(.176*r, crust(r, s*h0) if r < 1 else .0015) for r in rs])
                    w = np.vstack([P, [(.176, 0), (.0035, 0)]])
                    with at(0, 0, 0, (0, 0, s*21.9)):
                        q = np.c_[w[:, 0], np.zeros(len(w)), w[:, 1]]
                        m_ = np.array([(p[0], 0, max(0, p[2]*.0)) for p in q])
                        Vv = np.vstack([q[:len(P)], [(p[0], 0, 0) for p in q[:len(P)]]])
                        L_ = len(P)
                        Ff = [f for j in range(L_-1) for f in ((j, j+L_, j+L_+1), (j, j+L_+1, j+1))]
                        emit(Vv, [f[::-1] for f in Ff] if s < 0 else Ff, 'food#e6c48a', soft=30)
                a_ = np.linspace(-h0, h0, 13)
                extr(np.vstack([[(.004, 0)], np.c_[.1755*np.cos(a_), .1755*np.sin(a_)]]), .0016, (0, 0, 0), 'food#c08a4a', 'xy', b=0)
                # cupped pepperoni with darker rims, oil and fat flecks
                for x, y in ((.128, .026), (.112, -.024), (.066, .004)):
                    x, y = x+rand(-.004, .004), y+rand(-.003, .003)
                    with at(x, y, .0052, (rand(-5, 5), rand(-5, 5), rand(0, 360))):
                        r = rand(.0135, .0155)
                        lathe([(0, .0007), (r*.72, .0008), (r*.93, .0021), (r, .0033), (r*1.03, .0026), (r*.98, .0008), (r*.8, 0), (0, 0)][::-1], m='gloss#a3261a', seg=30)
                        torus(r*1.0, .0007, (0, 0, .0031), 'gloss#6a150e', seg=30, seg2=6)
                        for fx, fy in dots(9, r*.66):
                            ball(rand(.0007, .0014), (fx, fy, .0006), 'gloss#e08a62', s=(1, 1, .3), seg=8, rows=4)
                # molten bubbles, basil, oregano, olives
                for rr, t in ((.30, -.10), (.50, .22), (.52, -.24), (.76, .02), (.90*.8, -.33)):
                    ball(rand(.0075, .0115), (.176*rr*math.cos(t), .176*rr*math.sin(t), .0046), 'gloss#fbedc4', s=(1, rand(.7, 1), .17), rot=(0, 0, rand(0, 180)), seg=16, rows=8)
                for k in range(9):
                    rr, t = rand(.2, .80), rand(-.33, .33)
                    box(.0018, .0009, .0004, (.176*rr*math.cos(t), .176*rr*math.sin(t), .0066), 'leaf#4a6a2a', (0, 0, rand(0, 180)), b=0)
                if i % 2 == 0:
                    for k in range(2):
                        leaf(.024, .014, (.176*rand(.40, .72), rand(-.02, .012), .0075), 'leaf', (rand(-10, 10), -14, rand(0, 360)), droop=.6, fold=.35, n=8, t=.0004, tint=('#2f6a28', '#5c9a3c', 'x'))
                else:
                    torus(.0050, .0021, (rand(.08, .13), rand(-.02, .02), .0070), 'gloss#1f1c22', seg=20, seg2=8)
                if i == 6:   # cheese strings where the slice pulls away
                    for y0_, x_, sag in ((-.034, .10, .003), (.030, .085, .002), (.047, .125, .003)):
                        s = 1 if y0_ > 0 else -1
                        o_ = x_*math.tan(h0)*s
                        tube([(x_, o_*.97, .0058), (x_-.022, o_+s*.010, .0052-sag), (x_-.045, o_+s*.021, .0062)], [.0016, .0007, .0018], 'gloss#f7dd95', 6, 4)
    for i in range(14):
        a, d = rand(0, TAU), rand(.186, .200)
        ball(rand(.0010, .0022), (d*math.cos(a), d*math.sin(a), .0150), 'food#d9a868', seg=7, rows=5)


@asset('food', 'birthday-cake-tiered', FOOD+' party-minigames', 'dessert party candles')
def _():
    # footed ceramic stand with pierced rim
    lathe([(0, 0), (.088, 0), (.092, .003), (.088, .008), (.060, .014), (.034, .026), (.024, .045), (.030, .056), (.024, .064), (.040, .080), (.110, .090), (.196, .094), (.206, .099), (.207, .104), (.200, .105), (.19, .101), (0, .101)], m='ceramic', seg=64)
    for i in ring(40, .206):
        ball(.0058, (0, 0, .100), 'ceramic', seg=8, rows=5)
    torus(.0245, .0035, (0, 0, .064), 'gold', seg=36, seg2=8)
    for r, z, h, c in ((.150, .102, .098, '#f3c3cf'), (.100, .200, .090, '#fbf0e0')):
        lathe([(0, 0), (r, 0), (r, h-.012), (r-.004, h-.003), (r-.013, h), (0, h)], (0, 0, z), 'wax'+c, 72)
        # comb-scraped side bands
        for k in range(3):
            torus(r+.0002, .0010, (0, 0, z+.032+k*.0075), 'wax'+c, seg=56, seg2=4)
        # piped shell border at the foot
        n = int(r*190)
        for i in ring(n, r+.0015):
            with at(rot=(0, 0, 90)):
                sdf([((0, 0, .010), None, (.0095, .0095, .0095)), ((.008, 0, .0065), None, (.0055, .0055, .0055))], .006, 14, 'wax#fffaf2') if 0 else ball(.0098, (0, 0, z+.0085), 'wax#fffaf2', s=(.95, 1.15, .92), rot=(18, 0, 0), seg=10, rows=7)
        # chocolate drip: one skin with uneven tongues
        ph = 2.1 if r > .12 else .4

        def drip(u, v, r=r, h=h, z=z, ph=ph):
            a = u*TAU
            k = 13 if r > .12 else 9
            t = .5+.5*math.cos(a*k+.7*math.sin(a*3+ph))
            L = .014+(.018+.022*(.5+.5*math.sin(a*5+ph)))*t**2.2
            if v < .4:
                q = v/.4
                return (r-.030+.026*q)*math.cos(a), (r-.030+.026*q)*math.sin(a), z+h+.0030
            q = (v-.4)/.6
            b = .0034+.0022*q*t
            if q < .22:
                e = q/.22*math.pi/2
                return (r-.004+(.004+b)*math.sin(e))*math.cos(a), (r-.004+(.004+b)*math.sin(e))*math.sin(a), z+h-.004+.007*math.cos(e)
            w = (q-.22)/.78
            return (r+b*(1-w**8))*math.cos(a), (r+b*(1-w**8))*math.sin(a), z+h-.004-L*w
        sheet(drip, 130 if r > .12 else 90, 10, 'gloss#4a2314', 0)
        lathe([(0, .0026), (r-.028, .0026), (0, .0034)], (0, 0, z+h), 'gloss#4a2314', 48)
        # swirled cream rosettes on top
        m = 14 if r > .12 else 8
        for i in ring(m, r-.019 if r > .12 else r-.022):
            if r < .12 and False:
                continue
            t = np.linspace(0, 1, 24)
            q = .0115*(1-t)**.75
            tube(np.c_[q*np.cos(t*TAU*2.6), q*np.sin(t*TAU*2.6), h+z+.0065+.0165*t], .0050*(1-.75*t), 'wax#fffaf2', 6, 0)
            if i % 2 == 0 if isinstance(i, int) else True:
                pass
    # glazed cherries on every rosette of the lower tier, berries and leaves above
    for k, i in enumerate(ring(7, .131, 0)):
        ball(.0085, (0, 0, .2275), 'gloss#a81322', s=(1, 1, .95), seg=18, rows=12)
        tube([(0, 0, .2345), (.003, .002, .246), (.010, .004, .254)], .0007, 'leaf#5d7a2f', 5)
    for i in ring(8, .062, 10):
        pass
    for x, y, m, r in ((0, .012, 'gloss#b3182a', .0135), (.020, -.008, 'gloss#2c3560', .0085), (-.020, -.006, 'gloss#2c3560', .0080), (.004, -.022, 'gloss#7a1f4a', .0095), (-.013, .021, 'gloss#2c3560', .0075)):
        if r > .012:   # strawberry
            lathe([(0, 0), (.004, .001), (.010, .008), (.0140, .018), (.0125, .025), (.006, .028), (0, .0285)][::1], (x, y, .293), m, 24, (180, 0, 0)) if 0 else round_loft([(.0135, 0), (.0142, .006), (.0118, .015), (.0065, .023), (.0015, .027)], m, 26, (x, y, .2935))
            for j in range(34):
                a, t = j*2.4, (j+.5)/34
                rr = np.interp(t*.024, [0, .006, .015, .023], [.0135, .0142, .0118, .0065])
                ball(.0007, (x+rr*math.cos(a), y+rr*math.sin(a), .2935+t*.024), 'food#f0cf7a', s=(.7, .7, 1.3), seg=6, rows=4)
        else:
            ball(r, (x, y, .2925+r*.8), m, seg=16, rows=10)
            torus(r*.32, r*.10, (x, y, .2925+r*1.72), m, seg=12, seg2=5)
    for a in (40, 160, 280):
        leaf(.026, .013, (.012*math.cos(a), .012*math.sin(a), .295), 'leaf', (0, -16, a), droop=.4, fold=.35, n=7, t=.0004, tint=('#2f6a28', '#6aa24a', 'x'))
    # striped candles with wicks and flames
    for k, i in enumerate(ring(7, .050, 12)):
        c = ('#4fa3dc', '#f0b428', '#6cbf5c', '#e05a8a', '#8a6ad0', '#f08a3a', '#3fb8a8')[0]
        with at(0, 0, .2925):
            cyl(.0034, .058, m='wax#fbf6ea', seg=16)
            t = np.linspace(0, 1, 34)
            tube(np.c_[.0031*np.cos(t*22), .0031*np.sin(t*22), .002+.054*t], .0011, 'wax'+c, 6, 0)
            tube([(0, 0, .057), (.0004, 0, .062), (.0012, 0, .0655)], .0005, 'black', 6, 3)
            flame(.021, .0042, (.0008, 0, .0625), 2)
    # confetti sprinkles
    for j in range(90):
        a, z = rand(0, TAU), rand(0, 1)**1.7
        ball(.0013, (.1508*math.cos(a), .1508*math.sin(a), .119+.030*z), 'gloss'+pick('#e2435a', '#3a8ae2', '#f0c030', '#5ac05a', '#8a5ad0'), seg=6, rows=4)


@asset('food', 'sushi-platter', FOOD, 'japanese meal')
def _():
    # bamboo-legged lacquer tray
    loft([[(x*k, y*k, z) for x, y in rrect(.36, .19, .012, 4)] for z, k in ((.018, .985), (.020, 1), (.029, 1), (.031, .99), (.031, .955), (.0285, .945), (.0285, .3))], 'gloss#1d1512', soft=35)
    loft([[(x, y, z) for x, y in rrect(.338, .168, .008, 4)] for z in (.0284, .0292)], 'walnut', soft=30, grain='x')
    for s in sides():
        box(.022, .165, .019, (s*.125, 0, 0), 'gloss#1d1512', b=.003)

    def rice(sx, sy, sz, p, n, seed):
        """A pressed block of rice with single grains standing out of its skin."""
        g = np.random.default_rng(seed)
        blob(1, p, 'food#f3efe4', (sx*.95, sy*.95, sz*.95), n=.05, freq=4, sub=3, seed=seed)
        o = g.normal(size=(n, 3))
        o /= np.linalg.norm(o, axis=1)[:, None]
        V, F = [], []
        e = np.array([(1, 0, 0), (0, 1, 0), (-1, 0, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)])
        f = [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (1, 0, 5), (2, 1, 5), (3, 2, 5), (0, 3, 5)]
        for q in o:
            c = np.array(p)+q*[sx, sy, sz]
            u = np.cross(q, g.normal(size=3))
            u /= np.linalg.norm(u)
            v = np.cross(q, u)
            k = len(V)
            V += [c+u*a*.0031+v*b*.0015+q*d*.0014 for a, b, d in e]
            F += [(a+k, b+k, d+k) for a, b, d in f]
        emit(V, F, 'food#faf7ee', soft=80)
    fish = (('#ee7440', '#fbd0b0', 'salmon'), ('#a8202c', '#c8424a', 'tuna'), ('#ee7440', '#fbd0b0', 'salmon'), ('#f1e3cc', '#e07a55', 'ebi'))
    for i, (c, s_, kind) in enumerate(fish):
        with at(-.132+i*.052, .036, .029, (0, 0, 14)):
            rice(.0145, .0285, .0125, (0, 0, .0115), 150, i+3)

            def top(u, v, o=0.):
                x, y = (u-.5)*.034, (v-.5)*.074
                return x, y, .0235+.0055*math.cos((u-.5)*2.7)-.0135*abs(2*v-1)**2.4+o+.0005*math.sin(v*40)*0
            n = len(S.parts)
            sheet(top, 12, 26, 'gloss', .0060)
            if kind == 'ebi':
                paint(S.parts[n], lambda V: blend(.5+.5*np.sign(np.sin(V[:, 1]*620+np.abs(V[:, 0])*160))*.9, '#f6ece0', '#e8784f'))
                for q in (-1, 1):
                    leaf(.017, .011, (q*.004, -.036, .0155), 'gloss#e2603a', (0, 14, -90+q*22), droop=.2, fold=.2, n=5, t=.001)
                tube([(0, y, .0235+.0055+.0032-.0135*abs(y/.037)**2.4) for y in np.linspace(-.033, .030, 9)], .0009, 'gloss#d96a45', 6, 0)
            else:
                k = 330 if kind == 'salmon' else 210
                paint(S.parts[n], lambda V, k=k, c=c, s_=s_: blend(np.clip(np.sin((V[:, 1]+.55*np.abs(V[:, 0]))*k*1.9)-.72, 0, 1)*3.2, c, s_))
            if i == 1:
                box(.0085, .010, .001, (0, 0, .0), 'leaf#1e3326', b=0)
    # maki: nori wrap, grainy rice faces, salmon, cucumber and avocado cores, roe on two
    for i in range(6):
        with at(-.112+i*.043, -.044, .029, (0, 0, i*33)):
            pipe(.0195, .0184, .0225, m='leaf#17261c', seg=40)
            cyl(.0186, .0218, m='food#f3efe4', seg=32)
            for x, y in dots(46, .0172):
                if math.hypot(x, y) > .0078:
                    ball(.0021, (x, y, .0220), 'food#faf7ee', s=(1.3, .7, .55), rot=(0, 0, rand(0, 180)), seg=6, rows=4)
            box(.0085, .0060, .0236, (-.0022, .0020, 0), 'gloss#ee7440', b=.001)
            box(.0045, .0070, .0234, (.0042, .0008, 0), 'gloss#c9dc8a', b=.001)
            box(.0052, .0024, .0232, (.0040, .0058, 0), 'leaf#3f7a35', b=.0005)
            box(.0070, .0040, .0233, (-.0010, -.0042, 0), 'gloss#a9c04f', b=.001)
            if i in (2, 5):
                for x, y in dots(26, .0115):
                    ball(.0021, (x, y, .0240+.0010*math.cos(x*300)), 'gloss#f2691c', seg=8, rows=6)
    # wasabi leaf, folded ginger rose, sauce, chopsticks on a rest
    with at(.118, .056, .029):
        blob(.0125, (0, 0, .0065), 'food#9dbb58', (1.1, .85, .62), n=.10, freq=3, sub=3)
        for k in range(5):
            tube([(-.009+k*.0045, -.008, .0118), (-.009+k*.0045, 0, .0142), (-.009+k*.0045, .008, .0115)], .0005, 'food#7f9d40', 5, 3)
    with at(.150, .040, .029):
        for k in range(13):
            a, r = k*137.5, .0026+.00105*k
            sheet(lambda u, v: (r*math.cos(math.radians(a+(u-.5)*150))*(1+.35*v), r*math.sin(math.radians(a+(u-.5)*150))*(1+.35*v), .001+.014*v*(1-.035*k)+.0012*math.sin(u*14+k)*v), 9, 4, 'gloss#f0b5a2', .0005)
    lathe([(0, 0), (.015, 0), (.016, .0015), (.024, .010), (.0265, .017), (.0258, .0178), (.0245, .0165), (.0215, .0105), (.013, .0030), (0, .0028)], (.140, -.046, .029), 'ceramic#22303f', 44)
    cyl(.0236, .0006, (.140, -.046, .0428), 'gloss#1c0a05', seg=40, b=0)
    box(.010, .030, .007, (.105, -.083, .029), 'ceramic#e9e4da', b=.003)
    for y, a in ((-.0795, .4), (-.0865, -.5)):
        rod((.176, y, .0385), (-.075, y+a*.012, .0375), .0028, 'gloss#7a1d14', r2=.0014, seg=14)
        rod((.1765, y, .0385), (.150, y+a*.0012, .0384), .0031, 'gold', seg=14)


@asset('food', 'apple-red', FOOD+' virtual-pet', 'fruit')
def _():
    pr = spline([(.0025, .0120), (.0075, .0062), (.0135, .0022), (.0205, .0018), (.0300, .0100), (.0375, .0260), (.0400, .0430), (.0375, .0585), (.0300, .0700), (.0205, .0745), (.0125, .0730), (.0065, .0660), (.0022, .0590)], 6)
    a = np.arange(84)*TAU/84
    R = []
    for r, z in pr:
        low = max(0, 1-z/.03)
        k = 1+(.012+.060*low)*np.cos(a*5)*min(1, r/.012)+.012*np.cos(a*2+.8)+.008*np.cos(a*3+2)
        R.append(np.c_[r*k*np.cos(a), r*k*np.sin(a), z+.0022*low*np.cos(a*5)+.0012*np.cos(a+.6)*r/.04])
    n = len(S.parts)
    loft(R, 'gloss', soft=80, caps=True)
    p = S.parts[n]

    def skin(V):
        th = np.arctan2(V[:, 1], V[:, 0])
        rr = np.hypot(V[:, 0], V[:, 1])
        st = .5+.5*np.sin(th*23+3*np.sin(th*5)+V[:, 2]*60)*np.sin(th*41+V[:, 2]*25)
        g = np.clip(1.25-rr/.020, 0, 1)*np.clip((V[:, 2]-.05)/.012, 0, 1)
        side = np.clip(np.cos(th-2.4)*.55-.05+.18*st, 0, 1)
        c = blend(.25+.6*st-.15*side, '#8a0f14', '#b51a1c', '#d2382a')
        c = c*(1-side[:, None]*.75)+blend(st, '#d98a35', '#e8b04e')*side[:, None]*.75
        c = c*(1-g[:, None])+blend(st, '#8f8a35', '#b9a548')*g[:, None]
        return c
    paint(p, skin)
    # freckles, calyx, woody stem with a cut end, leaf with veins
    skin_ = p.V[(p.V[:, 2] > .012) & (p.V[:, 2] < .070) & (np.hypot(p.V[:, 0], p.V[:, 1]) > .024)]
    for i in S.rng.choice(len(skin_), 170, replace=False):
        ball(rand(.00025, .00045), skin_[i], 'food#dd8f5c', s=(1, 1, .8), seg=6, rows=4)
    for i in ring(5, .0022):
        leaf(.0055, .0026, (0, 0, .0100), 'leaf#5a4a2c', (0, 38, 0), droop=.5, n=4, t=.0003)
    tube([(.0, 0, .058), (.0006, 0, .068), (.0030, .0008, .080), (.0075, .0018, .0905)], [.0016, .0012, .0012, .0021], 'bark#6b4a2c', 12, 7)
    ball(.0021, (.0077, .0018, .0909), 'wood#b08a58', s=(1, 1, .4), rot=(0, 25, 0), seg=12, rows=6)
    with at(.0028, .0008, .0785, (12, -30, -28)):
        def lf(u, v):
            k = u/.42 if u < .42 else (1-u)/.58
            w = .0115*math.sin(min(k, 1)*math.pi/2)**.8*(1+.05*math.sin(u*70))+.0002
            y = (v*2-1)*w
            return .004+.041*u, y, abs(y)*.32-.013*u*u+.0009*math.sin(u*34-abs(v*2-1)*3)*abs(v*2-1)
        sheet(lf, 34, 10, 'leaf', .0005, tint=('#3a7a2a', '#79b04a', 'x'))
        tube([(-.001, 0, .0001)]+[lf(u, .5) for u in np.linspace(0, .97, 9)], [.0008]*4+[.0007, .0006, .0005, .0004, .0003, .0002], 'leaf#a9c274', 6, 0)
        for u in np.linspace(.12, .76, 7):
            for s in sides():
                tube([np.add(lf(u, .5), (0, 0, .0005)), np.add(lf(u+.06, .5+s*.22), (0, 0, .0006)), np.add(lf(u+.13, .5+s*.42), (0, 0, .0005))], [.0003, .0002, .0001], 'leaf#93b860', 4, 2)


@asset('food', 'bread-loaf-rustic', FOOD+' survival-crafting', 'bakery')
def _():
    # olive-wood board, scored sourdough, two cut slices, linen
    loft([[(x*k, y*k, z) for x, y in rrect(.44, .24, .05, 6)] for z, k in ((0, .985), (.003, 1), (.015, 1), (.018, .985))], 'wood#8a6238', soft=30, grain='x')
    n = len(S.parts)
    blob(1, (-.035, .01, .066), 'food', (.135, .080, .054), n=.035, freq=2.5, sub=5, seed=4)
    p = S.parts[n]
    V = p.V-[-.035, .01, .066]
    zf = V[:, 2] < -.046
    V[zf, 2] = -.046-(V[zf, 2]+.046)*-.05
    # slashes open along the crown: a raised ear beside a pale valley
    d = np.full(len(V), 9.)
    side = np.zeros(len(V))
    for k in range(4):
        x0 = -.078+k*.050
        t = (V[:, 0]-x0-.30*V[:, 1])
        m = np.clip(1-(V[:, 1]/.058)**2, 0, 1)*np.clip(V[:, 2]/.03, 0, 1)
        q = np.abs(t)/(.0115*np.maximum(m, .01)**.5)
        side = np.where(q < d, t, side)
        d = np.minimum(d, np.where(m > .02, q, 9))
    open_ = np.clip(1-d, 0, 1)
    ear = np.exp(-((d-1.12)/.20)**2)*(side < 0)
    N = V/np.linalg.norm(V/[.135**2, .080**2, .054**2], axis=1)[:, None]/[.135**2, .080**2, .054**2]
    N /= np.linalg.norm(N, axis=1)[:, None]
    r1, r2 = waves(V/.1, 14, 3), waves(V/.1, 34, 5)
    V = V+N*(-.0060*open_**.7+.0058*ear+.0009*r1+.0006*r2)[:, None]
    p.V = V+[-.035, .01, .066]
    p.local = p.V.copy()
    crust = blend(.42+.34*V[:, 2]/.054+.16*r1+.10*r2+.35*ear, '#e0b070', '#b8702c', '#8a4416', '#4f240e')
    crumb = blend(.5+.4*r2+.3*r1, '#d9ab6c', '#f0d6a4', '#f7e8c8')
    flour = np.clip(.30*np.clip(V[:, 2]/.05, 0, 1)*(np.sin(np.hypot(V[:, 0]*.62, V[:, 1])*520) > .1)*(.6+.8*r2), 0, .42)*(1-open_)*(1-ear)
    c = crust*(1-open_[:, None]**.5)+crumb*open_[:, None]**.5
    paint(p, lambda _: c*(1-flour[:, None])+np.array(lin('#f6efe2'))*flour[:, None])
    # slices, showing an open crumb
    for x, y, a, tilt in ((.150, -.012, 78, 74), (.176, -.018, 70, 83)):
        with at(x, y, .020, (0, 0, a-90)):
            with at(0, 0, .0, (0, tilt-90, 0)):
                o = soften([(-.058, 0), (-.066, .012), (-.064, .042), (-.050, .064), (-.022, .078), (.010, .079), (.044, .068), (.063, .044), (.066, .014), (.058, 0)], .012)
                extr(o, .0125, (0, 0, 0), 'food#a3602a', 'yz', b=.0015)
                extr(inset(o, .0032), .0131, (0, 0, 0), 'food#f2dfb6', 'yz', b=0)
                g = np.random.default_rng(int(a))
                for k in range(80):
                    q = (g.uniform(-.054, .054), g.uniform(.008, .066))
                    if (q[0]/.060)**2+((q[1]-.034)/.042)**2 < .85:
                        for s in sides():
                            ball(g.uniform(.0010, .0036), (s*.0066, q[0], q[1]), 'food#cfa669', s=(.10, 1.25, .85), rot=(g.uniform(0, 180), 0, 0), seg=9, rows=5)
    for i in range(34):
        a, d_ = rand(0, TAU), rand(.0, 1)
        ball(rand(.0009, .0026), (.13+.07*d_*math.cos(a), -.060+.035*d_*math.sin(a), .0188), 'food'+pick('#e6c088', '#b87a3a', '#f0dcb0'), s=(1, .8, .7), seg=7, rows=5)
    # knife
    with at(-.03, -.093, .0195, (0, 0, 4)):
        loft([[(x, y, z) for y, z in ((-h, 0), (h*.8, 0), (h, .0004), (h*.8, .0016), (-h, .0004))] for x, h in ((-.125, .0015), (-.118, .006), (-.09, .0085), (.03, .0095), (.036, .0085))], 'steel', soft=30)
        loft([[(x, y*k, .0010+z*k) for y, z in rrect(.021, .013, .004, 4)] for x, k in ((.034, .85), (.040, 1), (.075, .92), (.120, 1.05), (.138, 1), (.142, .8))], 'walnut', soft=40, grain='x')
        for x in (.055, .085, .115):
            cyl(.0026, .0150, (x, 0, -.0060), 'brass', seg=14)


@asset('food', 'soup-pot-stew', FOOD+' job-simulator', 'kitchen cookware')
def _():
    st = 'steel'
    lathe([(0, 0), (.126, 0), (.133, .002), (.139, .009), (.140, .020), (.140, .160), (.1415, .166), (.1470, .170), (.1480, .1735), (.1460, .1765), (.1400, .1770), (.1355, .1745), (.1345, .168), (.1345, .016), (.128, .010), (0, .010)], m=st, seg=72)
    for z in (.022, .150):
        torus(.1402, .0011, (0, 0, z), st, seg=72, seg2=5)

    # simmering surface with ripples, oil and meniscus
    def soup(u, v):
        r, a = .1342*v, u*TAU
        x, y = r*math.cos(a), r*math.sin(a)
        return x, y, .1370+.0016*math.sin(x*95+1)*math.sin(y*80)+.0008*math.sin(x*210+y*160)+.0030*v**14
    n = len(S.parts)
    sheet(soup, 72, 24, 'gloss', 0)
    paint(S.parts[n], lambda V: blend(.45+.35*waves(V/.13, 5, 2)+.3*waves(V/.13, 12, 3), '#5a1f0c', '#93381a', '#bb5a26'))
    for i, (x, y) in enumerate(dots(52, .124)):
        x, y = x+rand(-.006, .006), y+rand(-.006, .006)
        k = i*7 % 9
        with at(x, y, .1375, (rand(-24, 24), rand(-24, 24), rand(0, 360))):
            if k in (0, 5):       # carrot coins
                lathe([(0, -.004), (.0120, -.004), (.0135, -.0025), (.0135, .0028), (.0120, .0042), (0, .0042)], m='gloss#e07a20', seg=22)
                cyl(.0062, .0003, (0, 0, .0042), 'gloss#f2a24a', seg=16, b=0)
            elif k in (1, 6):     # potato
                sdf([((0, 0, 0), None, (.0105, .009, .0075))], .003, 14, 'food#ecd58c') if 0 else blob(.0118, (0, 0, .0005), 'food#e9d08a', (1, .88, .72), n=.10, freq=1.6, sub=2)
            elif k in (2, 7):     # browned beef
                blob(.0125, (0, 0, 0), 'food#6a3a20', (1.1, .85, .75), n=.22, freq=2.6, sub=3, tint=('#4a2412', '#8f5a34'))
            elif k == 3:          # peas
                for q in range(3):
                    ball(.0043, (rand(-.009, .009), rand(-.009, .009), .002), 'gloss#6fa02c', seg=12, rows=8)
            elif k == 4:          # mushrooms
                extr(soften([(-.012, .002), (-.010, .010), (0, .014), (.010, .010), (.012, .002), (.004, .001), (.0035, -.012), (-.0035, -.012), (-.004, .001)], .002), .0035, (0, 0, .001), 'food#c9a878', 'xy', b=.0008)
            else:
                leaf(.019, .013, (0, 0, .003), 'leaf', (0, -5, 0), droop=.5, fold=.3, n=6, tint=('#2f6a28', '#6aa24a', 'x'))
    for i in range(60):
        x, y = dots(60, .128, 1.)[i]
        with at(x, y, .1392, (0, 0, i*50)):
            if i % 3 == 0:
                torus(rand(.0016, .0036), .0004, (0, 0, 0), 'gloss#e8963a', seg=12, seg2=4)
            else:
                box(.0026, .0013, .0004, (0, 0, .0), 'leaf#4a7a2c', (rand(-15, 15), 0, 0), b=0)
    # riveted loop handles
    for s in sides():
        for y in sides():
            loft([[(s*.1405+s*x, y*.040+u*k, .142+v*k) for u, v in rrect(.030, .024, .006, 3)] for x, k in ((-.001, 1), (.0025, 1), (.0040, .85))], st, soft=35)
            for q in sides():
                ball(.0034, (s*.1440, y*.040+q*.008, .142), st, s=(.6, 1, 1), seg=12, rows=6)
        tube([(s*.142, -.040, .142), (s*.160, -.040, .144), (s*.180, -.026, .147), (s*.184, 0, .148), (s*.180, .026, .147), (s*.160, .040, .144), (s*.142, .040, .142)], [.0055, .0062, .0070, .0074, .0070, .0062, .0055], st, 14, 5)
    # ladle resting on the rim, wooden spoon
    with at(0, 0, 0, (0, 0, 32)):
        tube([(.050, 0, .150), (.090, 0, .165), (.1400, 0, .1835), (.230, 0, .252), (.268, 0, .272), (.282, 0, .262)], [.0058, .0050, .0046, .0046, .0052, .0036], st, 12, 7, flat=1.7)
        with at(.030, 0, .147, (0, -14, 0)):
            lathe([(0, -.022), (.018, -.018), (.030, -.004), (.034, .010), (.0352, .0104), (.0315, -.004), (.019, -.0165), (0, -.0205)], m=st, seg=36)
            ball(.0295, (0, 0, .001), 'gloss#a5441c', s=(1, 1, .16), seg=28, rows=8)
            for k in range(3):
                ball(.0045, (.010*math.cos(k*2.1), .010*math.sin(k*2.1), .005), ('gloss#6fa02c', 'gloss#e07a20', 'food#e9d08a')[k], seg=12, rows=8)


@asset('food', 'ice-cream-cone-triple', FOOD+' bubble-shooter', 'dessert sweet')
def _():
    # waffle cone: one rolled skin with raised lattice and an overlapping seam
    def cone(u, v, o=0.):
        r = .0035+.0255*v
        a = u*TAU*1.06
        q = abs(math.sin(a*5.0+v*13))**7
        w = abs(math.sin(a*5.0-v*13))**7
        k = max(q, w)
        r += .0013*k+.0011*(u > .945)+o
        return r*math.cos(a), r*math.sin(a), .112*v+.0014*math.sin(a*2)*v**8
    n = len(S.parts)
    sheet(cone, 96, 30, 'food', .0012)
    p = S.parts[n]
    rr = np.hypot(p.local[:, 0], p.local[:, 1])-(.0035+.0255*np.clip(p.local[:, 2]/.112, 0, 1))
    paint(p, lambda V: blend(np.clip(rr/.0016, 0, 1), '#d79a4e', '#b06a28'))
    ball(.0036, (0, 0, .0022), 'gloss#4a2314', seg=14, rows=8)

    def scoop(p, r, cols, seed, bits=None):
        """Ball of ice cream with ridges left by the scoop, a ragged skirt and flecks."""
        n = len(S.parts)
        blob(r, p, 'food', (1, 1, .94), n=.0, sub=4, seed=seed)
        q = S.parts[n]
        o = (q.V-np.array(p))/r
        g = waves(o, 5, seed)*.5+waves(o, 13, seed+1)*.35+waves(o, 30, seed+2)*.25
        drag = np.sin(o[:, 2]*22+3*waves(o, 2.2, seed+3)+o[:, 0]*3)
        sk = np.exp(-((o[:, 2]+.62)/.17)**2)
        an = np.arctan2(o[:, 1], o[:, 0])
        k = .022*g+.012*drag*(o[:, 2] > -.4)+sk*(.17+.07*np.sin(an*7+seed)+.06*np.sin(an*13+seed*2)+.05*g)
        q.V = q.V+o*r*k[:, None]
        q.local = q.V.copy()
        paint(q, lambda V: blend(.5+.32*g+.14*drag, *cols))
        if bits:
            for i in range(26):
                a, e = i*2.4, math.asin(np.clip(rand(-.35, .95), -1, 1))
                d = np.array([math.cos(a)*math.cos(e), math.sin(a)*math.cos(e), math.sin(e)])
                bits(np.array(p)+d*r*1.005, d)
    scoop((-.0165, -.002, .128), .0265, ('#e2708c', '#f29ab0', '#f9c4d0'), 1, lambda c, d: rock(.0045, .004, .003, tuple(c-[0, 0, .0015]), 'gloss#c02a48', (rand(0, 90), 0, 0), sub=1))
    scoop((.0175, .004, .129), .0265, ('#3e2114', '#643822', '#80502f'), 2, lambda c, d: rock(.0055, .0035, .003, tuple(c-[0, 0, .0015]), 'gloss#26110a', (rand(0, 90), 0, rand(0, 90)), sub=1))
    scoop((.0, .001, .1610), .0265, ('#ecd9a4', '#f7ecc9', '#fffaf0'), 3, lambda c, d: ball(.0004, tuple(c), 'black', seg=5, rows=3))
    # glossy fudge cap running down, sprinkles, wafer roll, cherry
    c = np.array([0, .001, .1610])

    def fudge(u, v):
        a = u*TAU
        lim = 1.02+.30*math.sin(a*5+.6)+.16*math.sin(a*8+2)
        e = lim*v
        r = .0265*(1.055+.020*(v > .93)-.045*max(0, v-.9)*10)
        return c[0]+r*math.sin(e)*math.cos(a), c[1]+r*math.sin(e)*math.sin(a), c[2]+r*.95*math.cos(e)
    sheet(fudge, 60, 12, 'gloss#3a1a0e', 0)
    for i in range(46):
        a, e = i*2.4, 1.0*math.sqrt((i+.5)/46)
        d = np.array([math.sin(e)*math.cos(a), math.sin(e)*math.sin(a), math.cos(e)*.95])
        t = np.cross(d, S.rng.normal(size=3))
        t = t/np.linalg.norm(t)*.0018
        q = c+d*.0288
        tube([q-t, q+t], .00065, 'gloss'+pick('#e23a4a', '#3a8ae2', '#f0c030', '#5ac05a', '#f7f2ea'), 6, 0)
    with at(-.012, .010, .176, (-14, -22, 0)):
        t = np.linspace(0, 1, 60)
        cyl(.0042, .052, m='food#d9a254', seg=20)
        tube(np.c_[.0043*np.cos(t*34), .0043*np.sin(t*34), .001+.050*t], .0007, 'food#8a4a1e', 5, 0)
        cyl(.0026, .0525, m='gloss#3a1a0e', seg=14)
    ball(.0088, (.006, -.004, .1945), 'gloss#a50d1d', s=(1, 1, .93), seg=26, rows=16)
    tube([(.006, -.004, .2015), (.008, -.003, .210), (.016, 0, .220), (.026, .003, .2235)], [.0006, .0005, .0005, .0009], 'leaf#6d7a2f', 7)


@asset('food', 'coffee-cup-latte', FOOD+' visual-novel', 'drink cafe')
def _():
    # saucer and cup: thin rims, foot rings, a glaze line
    lathe([(0, .0030), (.024, .0030), (.026, 0), (.030, 0), (.032, .0030), (.052, .0062), (.0745, .0140), (.0785, .0160), (.0790, .0172), (.0778, .0180), (.0740, .0170), (.0520, .0090), (.0310, .0062), (.0270, .0074), (.0245, .0066), (0, .0062)], m='ceramic', seg=72)
    torus(.0758, .0005, (0, 0, .0177), 'gold', seg=72, seg2=5)
    with at(0, 0, .0062):
        lathe([(0, .0020), (.0195, .0020), (.0205, 0), (.0232, 0), (.0240, .0025), (.0300, .0080), (.0375, .0220), (.0415, .0400), (.0435, .0560), (.0438, .0572), (.0430, .0580), (.0420, .0570), (.0398, .0400), (.0358, .0230), (.0285, .0100), (.0180, .0060), (0, .0055)], m='ceramic', seg=72)
        torus(.0430, .0005, (0, 0, .0579), 'gold', seg=72, seg2=5)
        tube([(.0395, 0, .0480), (.0480, 0, .0520), (.0600, 0, .0485), (.0625, 0, .0370), (.0560, 0, .0255), (.0440, 0, .0200), (.0355, 0, .0190)], [.0042, .0036, .0034, .0035, .0033, .0034, .0044], 'ceramic', 16, 7, flat=1.35)
        # crema with a poured rosetta, all in one painted skin
        R0 = .0408

        def art(x, y):
            """1 inside white foam, 0 in crema."""
            x, y = x/R0, y/R0
            best = 0
            if x*x+y*y > .80:
                return 0
            for i in range(6):
                c = .52-.235*i
                w = .66-.055*i-(.10 if i == 0 else 0)
                yy = y-c+.62*abs(x)**1.35
                band = 1-abs(yy)/(.062-.006*i)*(1 if abs(x) < w else 9)
                best = max(best, band)
            best = max(best, 1-abs(x)/.028 if -.86 < y < .60 else 0)
            hx, hy = abs(x), y-.60
            best = max(best, 1-((hx-.105)**2+(hy)**2)**.5/.135)
            return min(1, max(0, best*3))
        V, F, C = [(0, 0, .0505)], [], [lin('#f6e9d2') if art(0, 0) > .5 else lin('#a9652e')]
        nr, na = 64, 120
        for i in range(1, nr+1):
            for j in range(na):
                a, r = (j+.5*(i % 2))*TAU/na, R0*i/nr
                x, y = r*math.cos(a), r*math.sin(a)
                k = art(x, y)
                e = r/R0
                V.append((x, y, .0505+.0005*k+.0012*e**16))
                C.append(blend([min(1, max(0, .55-.55*e**6+.18*math.sin(x*900)*math.sin(y*700)))], '#6a3416', '#a9652e', '#c58648')[0]*(1-k)+lin('#f8edda')*k)
        F = [(0, 1+j, 1+(j+1) % na) for j in range(na)]
        for i in range(1, nr):
            for j in range(na):
                o = i % 2
                a, b = 1+(i-1)*na, 1+i*na
                j1 = (j+1) % na
                if o:
                    F += [(a+j, b+j, b+j1), (a+j, b+j1, a+j1)] if False else [(a+j, b+j, b+j1), (a+j, b+j1, a+j1)]
                else:
                    F += [(a+j, b+j, a+j1), (b+j, b+j1, a+j1)]
        emit(V, F, 'gloss', soft=80, tint=np.array(C))
        for i in range(26):
            a = rand(0, TAU)
            ball(rand(.0005, .0011), (.0400*math.cos(a), .0400*math.sin(a), .0515), 'gloss#d9a468', s=(1, 1, .5), seg=8, rows=5)
    # spoon, sugar cubes, little biscuit
    with at(-.004, -.059, .0175, (0, 0, 9)):
        tube([(-.030, 0, .0010), (0, 0, .0035), (.035, 0, .0030), (.052, 0, .0010)], [.0014, .0012, .0017, .0026], 'steel', 10, 6, flat=1.9)
        n = len(S.parts)
        sheet(lambda u, v: (-.0400+.0125*(2*v-1)*1.0, .0078*(2*u-1)*math.sqrt(max(0, 1-(2*v-1)**2))*(1-.12*(2*v-1)), .0004+.0036*((2*u-1)**2*(1-(2*v-1)**2)+(2*v-1)**2)), 14, 16, 'steel', .0008)
    for x, y, a in ((-.060, .014, 20), (-.0565, .0005, -14)):
        with at(x, y, .0128, (0, -14, a)):
            box(.0110, .0110, .0100, (0, 0, 0), 'paper#fbf8f2', b=.0012)
            for i in range(16):
                box(.0006, .0006, .0006, (rand(-.0046, .0046), rand(-.0046, .0046), .0098), 'snow#ffffff', (rand(0, 60), 0, rand(0, 60)), b=0)
    with at(.030, .060, .0142, (-13, 0, -28)):
        extr(rrect(.030, .017, .0045, 5), .0050, (0, 0, 0), 'food#b8702e', 'xy', b=.0012)
        for i in ring(1):
            pass
        for x, y in [(-.0095+i*.0063, j*.0062) for i in range(4) for j in (-.62, .62)]:
            cyl(.0007, .0002, (x, y, .0050), 'food#7a4218', seg=8, b=0)
        for s in sides():
            for i in range(8):
                cyl(.0017, .0050, (-.0122+i*.0035, s*.0085, 0), 'food#b8702e', seg=10, b=.0008)


@asset('food', 'market-stall-fruit', FOOD+' tycoon', 'shop farm')
def _():
    ok, pn = 'wood#8c6238', 'wood#c39a62'
    # frame with braces, plank counter, skirt boards
    for x in sides():
        for y in sides():
            H = 2.46 if y > 0 else 2.02
            box(.075, .075, H, (x*1.09, y*.51, 0), ok, b=.008, grain='z')
        beam((x*1.09, -.51, .12), (x*1.09, .51, .12), .055, .055, ok)
        beam((x*1.09, -.51, 2.02), (x*1.09, .51, 2.46), .06, .06, ok)
        for y in sides():
            beam((x*1.09, y*.49, .40), (x*.78, y*.51, .72), .04, .05, ok)
    for y, z in ((-.51, 2.0), (.51, 2.44)):
        beam((-1.16, y, z), (1.16, y, z), .06, .06, ok)
    beam((-1.09, .51, .12), (1.09, .51, .12), .055, .055, ok)
    for i in range(6):
        tinted(lambda: box(2.36, .176, .038, (0, -.455+i*.182, .742), 'oak', b=.005, grain='x'), .8, 1.1)
    for i in range(9):
        tinted(lambda: box(.238, .022, .50, (-.968+i*.242, -.535, .235), pn, b=.004, grain='z'), .78, 1.05)
        for z in (.29, .68):
            ball(.007, (-.968+i*.242, -.547, z), 'metal#b9bec4', s=(1, .4, 1), seg=7, rows=3)
    beam((-1.09, -.552, .70), (1.09, -.552, .70), .03, .06, ok)
    # striped canvas roof: sagging, scalloped, stitched, with a rope along the front
    n = 14

    def roof(u, v):
        return -1.24+2.48*u, -.80+1.50*v, 2.085+.50*v-.035*math.sin(math.pi*v)-.018*abs(math.sin(u*math.pi*3))*(1-v)+.008*math.sin(u*40)*math.sin(v*9)
    for i in range(n):
        c = 'canvas#b8322a' if i % 2 else 'canvas#efe6d2'
        sheet(lambda u, v: roof((i+u)/n, v), 4, 12, c, .006)
        sheet(lambda u, v: (lambda q: (q[0], q[1]-.006-.012*math.sin(v*2+i), q[2]-(.10+.070*math.sin(u*math.pi)**.7)*v))(roof((i+u)/n, 0)), 10, 4, c, .005)
        tube([(lambda q: (q[0], q[1]-.012-.012*math.sin(2+i), q[2]-(.10+.070*math.sin(u*math.pi)**.7)))(roof((i+u)/n, 0)) for u in np.linspace(0, 1, 9)], .006, 'rope#e8dcc0', 6, 0)
    for x in sides():
        tube([(x*1.09, -.51, 1.62), (x*1.12, -.65, 1.80), (x*1.14, -.78, 1.95)], .012, 'metal#b9bec4', 10)

    # tilted crates heaped with fruit
    def crate(fill):
        for s in sides():
            for z in (0, .072):
                tinted(lambda: box(.415, .016, .062, (0, s*.35, z), pn, b=.003, grain='x'), .8, 1.1)
                tinted(lambda: box(.016, .70, .062, (s*.205, 0, z), pn, b=.003, grain='y'), .8, 1.1)
            for y in sides():
                box(.026, .026, .145, (s*.190, y*.334, -.004), ok, b=.003, grain='z')
        for k in range(4):
            box(.40, .16, .010, (0, -.255+k*.17, 0), pn, b=.002, grain='x')
        box(.385, .67, .004, (0, 0, .052), 'cloth#5b3f6a' if fill == 'plum' else 'cloth#3f5f46', b=0)

    def heap(r, fn, nx, ny, layers=2):
        for l in range(layers):
            for i in range(nx-l):
                for j in range(ny-l):
                    if l == 0 and 0 < i < nx-1 and 0 < j < ny-1 and rand() < .9:
                        continue  # nobody sees the middle of the pile
                    x, y = (i-(nx-l-1)/2)*r*2.02, (j-(ny-l-1)/2)*r*2.0
                    if l and rand() < .34:
                        continue
                    with at(x+rand(-.003, .003), y+rand(-.003, .003), .055+r+l*r*1.45, (rand(-40, 40), rand(-40, 40), rand(0, 360))):
                        fn(r*rand(.94, 1.04))

    def fruit_(m, c, pr, seg=8, stem=None, lobes=0):
        def f(r):
            k = len(S.parts)
            lathe([(a*r, b*r) for a, b in pr], m=m, seg=seg, soft=85, flute=(lobes, .03) if lobes else None)
            q = S.parts[k]
            b_ = rand(0, .25)
            q.tint = blend(np.clip(.35+.42*waves(q.local/r, 2.2, int(rand(0, 99)))+b_, 0, 1), *c)
            q.mat = m+'#ffffff'
            if stem and rand() < .5:
                tube([(0, 0, r*.66), (r*.05, 0, r*.95), (r*.22, 0, r*1.2)], [r*.05, r*.045, r*.07], stem, 4, 0)
        return f
    ap = [(0, -.78), (.30, -.93), (.62, -.80), (.92, -.25), (1, .18), (.88, .62), (.50, .92), (.18, .84), (0, .64)]
    rd = [(0, -.97), (.42, -.88), (.80, -.58), (.99, 0), (.80, .58), (.42, .88), (.10, .96), (0, .92)]
    pe = [(0, -.95), (.40, -.92), (.86, -.55), (.98, -.05), (.72, .50), (.46, .95), (.30, 1.22), (0, 1.30)]
    fr = [('apple', .045, fruit_('gloss', ('#8f1216', '#c22a22', '#dc6a34'), ap, 8, 'wood#5b4028'), 4, 7), ('orange', .046, fruit_('food', ('#d9660f', '#f08a1c', '#f7a53a'), rd, 8), 4, 7),
          ('pear', .042, fruit_('gloss', ('#7d9a2c', '#b4bf45', '#d9c65a'), pe, 8, 'wood#5b4028'), 4, 7), ('lemon', .040, fruit_('food', ('#dfae12', '#f2cf30', '#f8e06a'), [(0, -1.30), (.16, -1.18), (.55, -.85), (.92, -.3), (.95, .25), (.60, .82), (.18, 1.16), (0, 1.34)], 8), 4, 8),
          ('plum', .036, fruit_('gloss', ('#2e1238', '#5a2458', '#8a4a78'), rd, 10, None, 2), 5, 9)]
    for i, (nm, r, fn, nx, ny) in enumerate(fr):
        with at(-.90+i*.45, -.09, .815, (15, 0, 0)):
            crate(nm)
            heap(r, fn, nx, ny)
            if nm in ('orange', 'pear'):
                for _ in range(4):
                    leaf(.07, .032, (rand(-.13, .13), rand(-.25, .25), .055+r*3.6), 'leaf', (0, -10, rand(0, 360)), droop=.5, n=6, tint=('#2f6a28', '#5c9a3c', 'x'))
            # chalk price tag on a stick
            with at(0, -.352, .11, (-8, 0, 0)):
                rod((0, 0, 0), (0, 0, .10), .004, pn, seg=8)
                box(.15, .010, .095, (0, -.004, .075), 'paint#24282c', b=.003)
                K.text(('1.20', '0.90', '1.50', '0.60', '2.10')[i], .045, (0, -.0095, .100), 'paint#f3f0e6', (0, 0, 0), .001)
    for y, h in ((.36, .11),):
        box(2.3, .05, h, (0, y, .78), ok, b=.004)
    # hanging bananas, scales, painted sign, basket on the ground
    for x0 in (-.62, .72):
        with at(x0, -.30, 1.72):
            rod((0, 0, .05), (0, 0, .36), .004, 'rope', seg=6)
            for l in range(2):
                for i in range(7):
                    a = i*51+l*20
                    with at(0, 0, -.07*l, (0, 0, a)):
                        n_ = len(S.parts)
                        tube([(.008, 0, .05), (.045, 0, .02), (.085, 0, -.05), (.095, 0, -.12), (.082, 0, -.165)], [.007, .014, .0185, .016, .005], 'gloss', 5, 2, soft=30)
                        q = S.parts[n_]
                        paint(q, lambda V: blend(np.clip((V[:, 2]+.17)/.22, 0, 1), '#5a4a1e', '#f2c52e', '#efc233', '#f0c83a', '#a9a83a'))
    with at(.02, -.34, 1.58):
        for z, r in ((.40, .0),):
            tube([(0, 0, .42), (.012, 0, .40), (0, 0, .375)], .004, 'metal#b9bec4', 8)
        cyl(.090, .045, (0, 0, .28), 'enamel#2f5f7a', axis='y', seg=40, c=True)
        cyl(.078, .002, (0, -.024, .28), 'paint#f3f0e6', axis='y', seg=36, c=True)
        for k in ring(20, 0, axis='y'):
            box(.002, .0015, .012, (0, -.0258, .062), 'black', b=0)
        with at(0, -.027, .28, (0, 38, 0)):
            box(.004, .002, .066, (0, 0, -.008), 'paint#b3261e', b=0)
        for i in ring(3, 0, 90):
            rod((0, 0, .19), (.115, 0, .020), .0016, 'metal#b9bec4', seg=5)
        lathe([(0, 0), (.09, .002), (.118, .020), (.122, .021), (.120, .014), (.09, -.004), (0, -.006)], m='metal#b9bec4', seg=40)
        for k in range(4):
            with at(.045*math.cos(k*1.7), .045*math.sin(k*1.7), .045):
                fr[0][2](.042)
    with at(0, -.80, 2.13, (-6, 0, 0)):
        for i in range(2):
            tinted(lambda: box(1.30, .024, .128, (0, 0, i*.132), 'wood#5f4128', b=.006, grain='x'), .85, 1.05)
        K.text('FRESH FRUIT', .135, (0, -.0135, .062), 'paint#f3e7c8', (0, 0, 0), .004)
        for s in sides():
            for z in (.06, .20):
                rivet((s*.60, -.013, z), .010, (90, 0, 0))
    with at(.86, -.86, 0):
        a = np.arange(24)*TAU/24
        for j in range(7):
            t = j/6
            r = .150+.045*t
            tube([(r*(1+.022*(-1)**(k+j))*math.cos(b), r*(1+.022*(-1)**(k+j))*math.sin(b), .012+.19*t) for k, b in enumerate(a)], .0165, 'rope#a5743c', 5, 0, True)
        for i in ring(15, 0):
            rod((.150, 0, 0), (.196, 0, .20), .006, 'rope#7d5428', seg=6)
        torus(.200, .013, (0, 0, .212), 'rope#8a5e30', seg=36, seg2=8)
        lathe([(0, .0), (.145, 0), (.145, .006), (0, .006)], m='rope#a5743c', seg=30)
        cyl(.18, .006, (0, 0, .14), 'cloth#3a2a1c', seg=24)
        for x, y in dots(13, .135):
            with at(x, y, .185, (rand(-30, 30), rand(-30, 30), 0)):
                fr[3 if x > 0 else 0][2](.043)


# ---- home
@asset('home', 'armchair-wingback', HOME+' visual-novel', 'seat furniture')
def _():
    c, dk, wd = 'cloth#2f5a4c', 'cloth#24483c', 'walnut'

    # frame rail, plump loose cushion with piping
    box(.66, .60, .13, (0, -.03, .22), c, b=.03)
    loft([[(x*k, y*k-.075, z) for x, y in rrect(.60, .63, .07, 6)] for z, k in ((.348, .96), (.355, .985), (.375, 1), (.452, 1), (.472, .985))], c, soft=60, caps=False)
    pillow((0, -.075, .467), (0, 0, 0), .612, .642, .100, c, dk, 2, (30, 30), 4.5, .55)
    # curved back with deep diamond buttoning
    with at(0, .255, .30, (-11, 0, 0)):
        o = soften(mirror2([(0, 0), (.32, 0), (.345, .25), (.345, .52), (.315, .70), (.22, .79), (.10, .815), (0, .82)]), .03)
        extr(o, .13, (0, .03, 0), c, 'xz', b=.04)
        P = [((x+(.5 if j % 2 else 0))*.125, .245+j*.095) for j in range(6) for x in range(-2, 3)]
        P = [(x, z) for x, z in P if abs(x) < .27 and not (z > .68 and abs(x) > .2)]
        Q = np.array(P)
        nu, nv = 56, 66

        def tuft_(u, v):
            z = .085+.70*v
            hw = float(np.interp(z, [0, .25, .52, .70, .79], [.305, .325, .322, .285, .20]))
            x = (2*u-1)*hw
            d = np.hypot(Q[:, 0]-x, Q[:, 1]-z)
            s = np.sort(d)
            pull = .040*math.exp(-(s[0]/.028)**1.5)+.016*math.exp(-((s[1]-s[0])/.017)**2)*(s[1] < .115)
            e = min(1-abs(2*u-1), 1.6*min(v, 1-v))
            full = .062*(1-math.exp(-e*9))
            return x, -.035-full+pull*min(1, e*8), z
        sheet(tuft_, nu, nv, c, 0)
        for x, z in P:
            y = -.035-.062+.040-.004
            lathe([(0, .000), (.0095, .000), (.0100, .003), (.0065, .0068), (0, .0078)], (x, y+.001, z), dk, 14, (90, 0, 0))
    # scrolled arms and wings
    for s in sides():
        w = [(-.345, .22), (.27, .22), (.36, .60), (.405, .985), (.36, 1.035), (.27, 1.02), (.17, .90), (.115, .73), (.05, .665), (-.10, .635), (-.30, .625), (-.355, .59), (-.36, .50)]
        extr(soften(w, .035), .095, (s*.355, 0, 0), c, 'yz', b=.036)
        n = len(S.parts)
        tube([(s*.372, -.375, .610), (s*.372, -.20, .625), (s*.372, .02, .640), (s*.370, .10, .675), (s*.366, .155, .76), (s*.362, .215, .90)], [.066, .064, .058, .050, .040, .028], c, 22, 7)
        # pleated scroll face, nail heads
        with at(s*.372, -.378, .610, (90, 0, 0)):
            for j in ring(22, 0):
                tube([(.010, 0, .006), (.034, 0, .011), (.060, 0, .003)], [.0035, .0062, .0072], c, 6, 3)
            lathe([(0, .006), (.013, .006), (.013, .012), (.008, .017), (0, .018)], m=dk, seg=20)
        for j in range(17):
            z = .245+j*.0195
            ball(.0052, (s*.355+s*.030, -.350+.004*(z > .5), z), 'brass', s=(1, .6, 1), seg=8, rows=5)
            ball(.0052, (s*.355-s*.030, -.350+.004*(z > .5), z), 'brass', s=(1, .6, 1), seg=8, rows=5)
        tube([(s*.4035, y, z) for y, z in inset(soften(w, .035), .030)], .0048, dk, 6, 0, True)
        # cabriole front legs with carved knees, raked back legs, casters
        tube([(s*.285, -.285, .235), (s*.300, -.305, .175), (s*.292, -.292, .10), (s*.290, -.292, .045), (s*.300, -.315, .018)], [.040, .036, .019, .014, .024], wd, 18, 7)
        ball(.026, (s*.301, -.318, .017), wd, s=(1.1, 1.25, .62), seg=18, rows=10)
        for j in range(3):
            tube([(s*.300+(j-1)*.013, -.337+.006*abs(j-1), .19), (s*.302+(j-1)*.010, -.340+.006*abs(j-1), .165), (s*.298+(j-1)*.004, -.318, .13)], .0042, wd, 8, 4)
        tube([(s*.285, .245, .235), (s*.290, .275, .12), (s*.300, .325, .004)], [.030, .024, .018], wd, 14, 5)
    box(.60, .020, .045, (0, -.327, .195), wd, b=.006)
    for j in range(29):
        ball(.0052, (-.294+j*.021, -.331, .262), 'brass', s=(1, .6, 1), seg=8, rows=5)
    # lumbar cushion with tassels and a folded throw over one arm
    with at(.03, .070, .625, (-20, 8, 4)):
        pillow((0, 0, 0), (90, 0, 0), .41, .30, .13, 'cloth#c99a3c', 'cloth#8a5f1e', 1, (24, 20))
        for x in sides():
            for z in sides():
                with at(x*.200, 0, z*.142, (0, -x*z*45+(0 if z > 0 else 180), 0)):
                    ball(.009, (0, 0, .008), 'cloth#8a5f1e', seg=12, rows=8)
                    for j in ring(9, .003):
                        tube([(0, 0, .012), (.004, 0, .030), (.006, 0, .046)], [.0018, .0020, .0024], 'cloth#8a5f1e', 5, 2)

    def throw(u, v):
        t = np.interp(v, [0, .42, .58, 1], [-.24, -.075, .075, .28])
        a = t/.075 if abs(t) < .075 else math.copysign(1, t)
        x = .374-.077*math.sin(a*math.pi/2)*1.0
        z = .620+.079*math.cos(a*math.pi/2)-max(0, abs(t)-.075)
        r = .006*math.sin(u*31+v*3)*(1+abs(t)*4)
        return x-math.copysign(1, t)*abs(r) if abs(t) > .05 else x, -.235+.24*(u-.5)*(1+.12*abs(t)*3)+.01*math.sin(v*7), z+(r*.4 if abs(t) < .05 else 0)
    n = len(S.parts)
    sheet(throw, 30, 34, 'cloth', .007)
    paint(S.parts[n], lambda V: blend((np.sin(V[:, 1]*150) > .55)*.6+(np.sin((V[:, 2]+np.abs(V[:, 0]-.374))*130) > .6)*.4, '#e3d8c2', '#a8473a'))
    for u in np.linspace(.01, .99, 30):
        for v in (0, 1):
            a = np.array(throw(u, v))
            tube([a, a+[0, 0, -.018], a+[rand(-.003, .003), rand(-.004, .004), -.040]], .0016, 'cloth#e3d8c2', 5, 2)


@asset('home', 'bookshelf-filled', HOME+' tycoon', 'furniture library')
def _():
    w = 'walnut'
    # carcass with fluted stiles, dentilled cornice, plinth and arched apron
    for s in sides():
        box(.030, .30, 1.83, (s*.455, .0, .08), w, b=.004, grain='z')
        box(.055, .022, 1.75, (s*.4425, -.158, .10), w, b=.003, grain='z')
        for q in (-.013, 0, .013):
            box(.006, .006, 1.52, (s*.4425+q, -.170, .21), w, b=.0025, grain='z')
        for z in (.12, 1.78):
            box(.062, .030, .062, (s*.4425, -.160, z), w, b=.004)
            lathe([(0, 0), (.021, 0), (.021, .004), (.014, .007), (.008, .007), (.006, .011), (0, .012)], (s*.4425, -.175, z+.031), w, 24, (90, 0, 0))
    box(.88, .012, 1.80, (0, .142, .09), w, b=0, grain='z')
    for i in range(5):
        box(.004, .003, 1.78, (-.352+i*.176, .1345, .10), 'ebony', b=0)
    box(.98, .35, .055, (0, -.004, .0), w, b=.007)
    box(.955, .335, .035, (0, -.004, .055), w, b=.010)
    box(.96, .33, .030, (0, -.004, 1.905), w, b=.004)
    for i in range(27):
        box(.018, .014, .018, (-.455+i*.035, -.172, 1.935), w, b=0)
    prof = [(0, 0), (.012, .004), (.016, .014), (.030, .030), (.034, .044), (.046, .048), (.046, .062), (0, .062)]
    for i in range(1):
        extr([(-.165-a, 1.948+b) for a, b in prof]+[(.155, 2.010), (.155, 1.948)], .98, (0, 0, 0), w, 'yz', b=.002)
    extr(soften([(-.42, .095), (-.42, .055), (.42, .055), (.42, .095)], .004), .018, (0, -.158, .02), w, 'xz', b=.003)
    H = [.10, .475, .84, 1.20, 1.545]
    pal = ('#6e211d', '#23395a', '#36533a', '#a37a30', '#4a2c4e', '#c9bd9f', '#23242a', '#8a4822', '#2f5f66', '#7c6a4c', '#8f3040')

    def book(x, w_, h, d, z, col, style, lean=0., lay=False):
        with at(x, -.012, z, (0, lean, 0)) if not lay else at(x, -.012, z, (0, 90, lay)):
            y0 = .098-d if not lay else -d/2
            m = 'leather~.5'+col
            # rounded spine, two boards, page block with a hollow at the fore edge
            a = np.radians(np.linspace(180, 360, 7))
            t = .0022
            out = np.c_[w_/2*np.cos(a), y0+.006*np.sin(a)]
            inn = np.c_[(w_/2-t)*np.cos(a[::-1]), y0+.0035+.006*np.sin(a[::-1])]
            o = np.vstack([out, [(w_/2, y0+d), (w_/2-t, y0+d)], inn, [(-w_/2+t, y0+d), (-w_/2, y0+d)]])
            extr(o, h, (0, 0, 0), m, 'xy', b=0)
            box(w_-2*t-.0004, d-.008, h-.008, (0, y0+d/2+.0015, .004), 'paper#e6dcc2', b=0)
            g = 'gold'
            sw = w_*.93
            def band(zz, hh, mm, k=1.0):
                q = np.c_[(sw/2*k)*np.cos(a[1:-1]), y0-.0006+.0064*np.sin(a[1:-1])]
                q2 = np.c_[(sw/2*k)*np.cos(a[1:-1][::-1]), y0+.0010+.006*np.sin(a[1:-1][::-1])]
                extr(np.vstack([q, q2]), hh, (0, 0, zz), mm, 'xy', b=0)
            if style < 3:
                for f in (.12, .27, .62, .86):
                    band(h*f, .0034, g, 1.06) if f in (.12, .86) else None
                band(h*.66, h*.15, 'leather~.5'+('#5a1a18' if style else '#1c1c22'), 1.02)
                for k in range(2):
                    band(h*(.70+.05*k), h*.018, g, .62-.2*k)
            elif style == 3:
                band(h*.70, h*.17, 'paper#ece3cd', 1.0)
                for k in range(2):
                    band(h*(.745+.05*k), h*.016, 'black', .6-.15*k)
            else:
                for f in (.06, .90):
                    band(h*f, .0020, g)
                for k in range(3):
                    band(h*(.36+.11*k), h*.045, g, .42)
    g = np.random.default_rng(11)
    for k, z in enumerate(H):
        box(.885, .285, .024, (0, -.010, z-.024), w, b=.003, grain='x')
        box(.885, .012, .012, (0, -.156, z-.022), w, b=.004, grain='x')
        x = -.428
        gap = {1: (.13, .43), 2: (-.12, .13), 3: (-.43, -.22), 4: (.20, .43)}.get(k, (9, 9))
        run = 0
        while x < .425:
            if gap[0] <= x+.02 < gap[1]:
                x = gap[1]
                continue
            if run <= 0:
                run, col, st, h0 = int(g.integers(2, 6)), pal[g.integers(len(pal))], int(g.integers(5)), g.uniform(.205, .275)
                if k == 4:
                    h0 = min(h0, .26)
                w0, d0 = g.uniform(.020, .038), g.uniform(.165, .205)
            run -= 1
            lim = gap[0] if x < gap[0] else 9
            if x+w0 > min(.428, lim):
                break_ = lim < .428
                x = gap[1] if break_ else 1
                continue
            lean = 0
            if g.random() < .06:
                lean = 7
            if lean:
                x += h0*math.sin(math.radians(lean))*.0+.004
            book(x+w0/2, w0-.0012, h0, d0, z, col, st, -lean if lean else 0)
            x += w0+(h0*math.sin(math.radians(lean)) if lean else 0)
    # objects among the books: ginger jar, stacked volumes, globe, mantel clock, trailing ivy
    lathe([(0, 0), (.034, 0), (.036, .004), (.034, .010), (.052, .045), (.058, .080), (.050, .112), (.030, .130), (.029, .142), (.034, .146), (0, .146)], (.005, -.03, .84), 'ceramic#eef0ee', 40)
    for i in ring(8, .0572):
        with at(.005, -.03, .84+.078):
            for q in range(2):
                torus(.010-.005*q, .0011, (0, 0, 0), 'gloss#1f3f8a', axis='x', seg=12, seg2=4)
    for z in (.022, .118):
        torus(.0425 if z < .05 else .0460, .0014, (.005, -.03, .84+z), 'gloss#1f3f8a', seg=40, seg2=5)
    lathe([(0, .146), (.036, .146), (.036, .152), (.026, .168), (.010, .176), (.010, .182), (.013, .190), (0, .196)], (.005, -.03, .84), 'ceramic#eef0ee', 32)
    for i, (h, t, col) in enumerate(((.24, .036, '#23395a'), (.225, .030, '#8a4822'), (.205, .026, '#36533a'))):
        with at(.28+rand(-.006, .006), -.03, .475+sum((.036, .030, .026)[:i])+t/2, (0, 0, rand(-6, 6))):
            with at(-h/2, 0, 0, (0, 90, 0)):
                with at(0, 0, 0, (0, 0, 0)):
                    book(0, t-.0006, h, .175, 0, col, i, 0) if 0 else None
            box(h, .165, t-.0045, (0, .004, -t/2+.0022), 'paper#e6dcc2', b=0)
            for q in sides():
                box(h+.006, .175, .0022, (0, 0, q*(t/2-.0012)), 'leather~.5'+col, c=True, b=0)
            box(h+.006, .004, t-.001, (0, -.0870, 0), 'leather~.5'+col, c=True, b=.0015)
            box(h*.45, .0012, t*.30, (0, -.0895, 0), 'gold', c=True, b=0)
    with at(.28, -.03, .567):   # globe
        lathe([(0, 0), (.040, 0), (.042, .004), (.030, .010), (.010, .016), (.007, .030), (0, .030)], m='walnut', seg=32)
        n = len(S.parts)
        ball(.060, (0, 0, .100), 'gloss', seg=32, rows=20, rot=(0, 23, 0))
        paint(S.parts[n], lambda V: blend((waves(V/.06, 2.6, 21)*.6+waves(V/.06, 6, 22)*.35 > .16)*(.6+.4*waves(V/.06, 9, 3)), '#2f6f9a', '#a9b060', '#c9a35c'))
        tube([(.069*math.sin(t+.4), 0, .100+.069*math.cos(t+.4)) for t in np.linspace(0, math.pi, 21)], .0030, 'brass', 8, 0, flat=1.6)
    with at(-.33, -.02, 1.20):   # mantel clock
        extr(soften(mirror2([(0, 0), (.078, 0), (.078, .016), (.066, .022), (.062, .075), (.045, .125), (0, .140)]), .006), .060, (0, 0, 0), 'mahogany', 'xz', b=.004)
        lathe([(0, 0), (.040, 0), (.043, .002), (.043, .006), (.038, .008), (.037, .004), (0, .004)], (0, -.030, .078), 'brass', 36, (90, 0, 0))
        cyl(.0365, .0006, (0, -.0342, .078), 'paint#f3eee0', axis='y', seg=32)
        with at(0, -.0355, .078):
            for i in ring(12, .031, axis='y'):
                box(.0016, .0008, .006, (0, 0, -.003), 'black', b=0)
            for a, l in ((305, .018), (60, .027)):
                with at(0, 0, 0, (0, a, 0)):
                    box(.0018, .0010, l, (0, -.0004, 0), 'black', b=0)
    with at(.315, -.03, 1.545):   # ivy
        lathe([(0, 0), (.040, 0), (.043, .003), (.054, .082), (.060, .086), (.060, .100), (.052, .100), (.050, .088), (0, .086)], m='terracotta', seg=32)
        for i in range(9):
            a = math.radians(-160+i*17.5)
            L = (.42, .22, .30, .18, .36, .24, .15, .28, .20)[i]
            d = np.array([math.cos(a), math.sin(a), 0])
            q = spline([(0, 0, .085), d*.055+[0, 0, .125], d*.105+[0, min(0, -.085-d[1]*.105)*.6, .080], d*.120+[0, min(0, -.09-d[1]*.12)*.8, .080-L*.5], d*.125+[rand(-.02, .02), min(0, -.09-d[1]*.12)*.8, .080-L]], 7)
            tube(q, .0013, 'leaf#5a7a3c', 5, 0)
            for j in range(3, len(q), 2):
                s_ = 1 if j % 2 else -1
                leaf(.030*rand(.8, 1.15), .028, q[j], 'leaf', (rand(-20, 20), 35, math.degrees(a)+s_*rand(35, 75)), droop=.35, fold=.2, n=4, shape=.32, tint=('#2f5f2c', '#7fa75a', 'x'))


@asset('home', 'bed-double-cosy', HOME, 'bedroom furniture')
def _():
    w = 'oak'
    # headboard with fielded panels and turned posts, low footboard, rails, slats
    for y, H in ((1.05, 1.18), (-1.05, .62)):
        for s in sides():
            box(.085, .085, H-.10, (s*.865, y, 0), w, b=.010, grain='z')
            lathe([(0, 0), (.048, 0), (.050, .006), (.046, .016), (.024, .022), (.022, .030), (.040, .050), (.046, .072), (.036, .094), (.014, .106), (0, .108)], (s*.865, y, H-.10), w, 28)
        top = H-.13
        extr(soften(mirror2([(0, top+(.13 if y > 0 else .04)), (.42, top+(.10 if y > 0 else .03)), (.825, top), (.825, top-.10), (0, top-.10)]), .02) if 0 else np.vstack([[(-.825, top-.10), (.825, top-.10)], [(x, top+(.13 if y > 0 else .05)*math.cos(x/.825*math.pi/2)**1.2) for x in np.linspace(.825, -.825, 25)]]), .055, (0, y, 0), w, 'xz', b=.010)
        box(1.65, .045, .10, (0, y, .30), w, b=.008, grain='x')
        z0, z1 = .40, top-.10
        for i in range(3):
            x = (i-1)*.55
            box(.055, .042, z1-z0, (x+.275, y, z0), w, b=.004, grain='z') if i < 2 else None
            box(.49, .018, z1-z0, (x, y, z0), w, b=0, grain='z')
            box(.40, .034, z1-z0-.09, (x, y, z0+.045), w, b=.014, grain='z')
    for s in sides():
        box(.032, 2.02, .17, (s*.855, 0, .235), w, b=.006, grain='y')
        for y in (-.62, 0, .62):
            box(.036, .32, .09, (s*.860, y, .275), w, b=.014, grain='y') if 0 else None
    # mattress, fitted sheet
    loft([[(x*k, y*k, z) for x, y in rrect(1.67, 2.07, .055, 5)] for z, k in ((.388, .985), (.400, .997), (.415, 1), (.535, 1), (.555, .994), (.566, .97))], 'cloth~2#efeade', soft=50)
    for z in (.415, .535):
        tube([(x, y, z) for x, y in rrect(1.672, 2.072, .055, 5)], .008, 'cloth#cfc6b2', 8, 0, True)

    def lie(x, y, o):
        """Drape height over the bed at x, y: flat on top, rounded at the edge, hanging in folds."""
        return o
    def quilt(u, v, o=0., y0=-1.075, y1=.46, seed=0):
        t = (2*u-1)*1.205
        a, s = abs(t), math.copysign(1, t)
        y = y0+(y1-y0)*v
        R = .055
        flat = .800
        if a < flat:
            x, z = a, 0.
        elif a < flat+R*math.pi/2:
            q = (a-flat)/R
            x, z = flat+R*math.sin(q), -R*(1-math.cos(q))
        else:
            h = a-flat-R*math.pi/2
            fo = min(1, h/.12)
            x, z = flat+R+.022*fo*(1+math.sin(y*17+seed+s)*.9+.5*math.sin(y*37+s*2)), -R-h
        # puffed squares between the stitch lines, broad wrinkles
        p = abs(math.sin(t*math.pi/.20))**.55*abs(math.sin((y+1.2)*math.pi/.20))**.55
        z += o+.024*p*(1 if a < flat+.02 else .35)+.012*math.sin(t*4+y*3+seed)*math.sin(y*5-t*2)
        x += .020*p*(a > flat+.03)
        e = max(0, .10-v*(y1-y0))
        return s*x, y-.004, .585+z-e*e*9
    n = len(S.parts)
    sheet(lambda u, v: quilt(u, v), 96, 56, 'cloth', 0)
    k = S.parts[n]
    paint(k, lambda V: blend(.5+.5*np.sign(np.sin((V[:, 0]+np.sign(V[:, 0])*np.clip(.60-V[:, 2], 0, 1))*math.pi/.20)*np.sin((V[:, 1]+1.2)*math.pi/.20))*.8, '#345a7c', '#5b86a6')*(1-.10*(np.abs(np.sin(V[:, 1]*math.pi/.05)) > .9))[:, None])
    # turned-down sheet with an embroidered border and folded-back edge
    sheet(lambda u, v: quilt(u, 0, .030+.010*math.sin(v*math.pi), .36+.27*v, 1, 2)[:1]+(.36+.27*v,)+(quilt(u, .5, .034+.012*math.sin(v*math.pi), .36, .63, 2)[2],), 90, 14, 'cloth#f3eee2', .008)
    for q in (.395, .410):
        tube([(lambda p_: (p_[0]*1.004, q, p_[2]+.010))(quilt(u, .5, .034+.012*math.sin((q-.36)/.27*math.pi), .36, .63, 2)) for u in np.linspace(.02, .98, 60)], .0032, 'cloth#b88a3c', 6, 0)

    for s in sides():
        pillow((s*.40, .885, .735), (52, 0, s*2), .70, .46, .20, 'cloth#f5f1e6', None, s)
        pillow((s*.37, .735, .715), (44, 0, -s*4), .64, .42, .18, 'cloth#a9bccb', 'cloth#f3eee2', s+3)
    pillow((.02, .585, .710), (50, 0, 3), .40, .38, .15, 'cloth#b88a3c', 'cloth#7c5a22', 6)
    # knitted throw across the foot
    def throw(u, v):
        x, y, z = quilt(u, (v*.42+.02)/1.0, .030, -1.0, .1, 5)
        return x*1.012, y+.03*math.sin(u*6), z+.006*math.sin(v*70)
    n = len(S.parts)
    sheet(throw, 72, 20, 'cloth~2.4#e6dcc6', .010)
    for s in sides():
        for v in np.linspace(.02, .98, 22):
            a = np.array(throw(1 if s > 0 else 0, v))
            tube([a, a+[0, 0, -.035], a+[rand(-.006, .006), rand(-.008, .008), -.070]], .0045, 'cloth~2#e6dcc6', 5, 2)
    # slippers on the floor by the bed
    for k_ in range(2):
        with at(1.02+k_*.115, -.35+k_*.03, 0, (0, 0, 8-k_*14)):
            extr(soften([(-.040, -.12), (.040, -.12), (.046, .02), (.040, .12), (-.036, .12), (-.044, .02)], .035), .016, (0, 0, 0), 'rubber#3a332e', 'xy', b=.004)
            extr(soften([(-.038, -.118), (.038, -.118), (.044, .02), (.038, .118), (-.034, .118), (-.042, .02)], .035), .008, (0, 0, .015), 'fur~.3#d9cbb0', 'xy', b=.003)
            sheet(lambda u, v: (.049*math.cos(math.pi*u), -.112+.115*v+.012*math.sin(math.pi*u)*(1-v)*-1, .014+(.030+.026*v)*math.sin(math.pi*u)**.7), 18, 8, 'cloth#8c3b3b', .006)


@asset('home', 'floor-lamp-tripod', HOME, 'light furniture')
def _():
    w, br = 'oak', 'brass'
    # three tapered legs with brass ferrules, collar plate, wing nuts
    for i in ring(3, 0, 30):
        a, b = np.array((.335, 0, .010)), np.array((.045, 0, 1.215))
        d = (b-a)/np.linalg.norm(b-a)
        rows = []
        u = np.array([-d[2], 0, d[0]])
        q = np.arange(20)*TAU/20
        for t, rx, ry in ((.045, .0105, .0105), (.30, .0155, .0155), (.62, .0165, .0165), (.90, .0140, .0140), (1.0, .0125, .0125)):
            rows.append(a+(b-a)*t+np.outer(rx*np.cos(q), u)+np.outer(ry*np.sin(q), (0, 1, 0)))
        loft(rows, w, soft=60)
        rod(a+d*.004, a+d*.070, .0095, br, r2=.0125, seg=20)
        ball(.0105, a+d*.004, 'rubber', s=(1, 1, .8), seg=16, rows=9)
        for t in (.42,):
            p = a+(b-a)*t
            rod(p, (0, 0, p[2]-.012), .0042, br, seg=12)
            torus(.0170, .0030, p, br, (0, math.degrees(math.atan2(d[0], d[2])), 0), 24, 8)
        with at(*(b-d*.035)):
            rod((0, -.026, 0), (0, .026, 0), .0040, 'steel', seg=12)
            cyl(.0085, .005, (0, .026, 0), br, axis='y', seg=20, c=True)
            for s in sides():
                ball(.0085, (0, -.030, s*.010), br, s=(.8, .35, 1), seg=14, rows=8)
            cyl(.0050, .010, (0, -.029, 0), br, axis='y', seg=14, c=True)
    lathe([(0, 0), (.012, .001), (.020, .008), (.020, .018), (.012, .024), (0, .025)], (0, 0, .500), br, 28)
    lathe([(0, 0), (.058, 0), (.062, .003), (.062, .010), (.050, .014), (.032, .022), (.026, .040), (.026, .050), (.014, .056), (.011, .070), (.011, .190), (.018, .196), (.018, .205), (.012, .210), (0, .210)], (0, 0, 1.195), br, 44)
    # lampholder, harp, filament bulb, fabric drum shade with rolled hems and seam
    lathe([(0, 0), (.0195, 0), (.0195, .030), (.0215, .034), (.0215, .042), (.0165, .046), (0, .046)], (0, 0, 1.400), 'black', 28)
    for s in sides():
        tube([(s*.014, 0, 1.404), (s*.050, 0, 1.440), (s*.056, 0, 1.530), (s*.035, 0, 1.625), (0, 0, 1.655)], .0022, br, 8, 7)
    lathe([(0, 0), (.0135, 0), (.0135, .022), (.017, .032), (.029, .060), (.030, .078), (.021, .098), (.008, .107), (0, .108)], (0, 0, 1.445), 'glow#ffe7b8*1.6', 28, sm=0)
    lathe([(0, 0), (.007, 0), (.008, .006), (.005, .010), (.008, .018), (.004, .025), (0, .026)], (0, 0, 1.652), br, 18)
    for i in ring(3, 0, 60):
        rod((.004, 0, 1.655), (.1935, 0, 1.655), .0022, br, seg=8)
    n = len(S.parts)
    zs, r0, r1 = (1.355, 1.665), .245, .195

    def shade(u, v, o=0.):
        r = r0+(r1-r0)*v+o+.0010*math.sin(u*TAU*36)
        return r*math.cos(u*TAU), r*math.sin(u*TAU), zs[0]+(zs[1]-zs[0])*v
    sheet(shade, 96, 14, 'cloth', 0)
    paint(S.parts[n], lambda V: blend(np.exp(-((V[:, 2]-1.50)/.10)**2), '#d9c69c', '#fff0cc'))
    sheet(lambda u, v: shade(1-u, v, -.0030), 64, 6, 'glow#ffdca0*.75', 0)
    for z, r in ((zs[0], r0), (zs[1], r1)):
        torus(r-.0010, .0048, (0, 0, z), 'cloth#c4ab78', seg=72, seg2=8)
    tube([(r0+(r1-r0)*t+.001 if 1 else 0, 0, zs[0]+(zs[1]-zs[0])*t) for t in np.linspace(0, 1, 5)], .0022, 'cloth#c4ab78', 6, 0)
    # pull chain with beads, fabric flex down one leg and across the floor to a switch
    for i in range(24):
        ball(.0021, (.032, -.010, 1.408-i*.0060), br, seg=8, rows=6)
    lathe([(0, 0), (.0045, .001), (.0060, .010), (.0030, .020), (0, .021)], (.032, -.010, 1.246), br, 14)
    tube([(-.010, .012, 1.19), (-.10, .070, .80), (-.215, .135, .33), (-.285, .178, .055), (-.33, .23, .0065), (-.42, .30, .0050), (-.50, .24, .0050), (-.56, .32, .0050)], .0034, 'cloth#7a3b2a', 10, 9)
    with at(-.42, .300, .0055, (0, 0, 5)):
        sdf([((0, 0, .006), None, (.026, .009, .006))], .005, 24, 'black')
        box(.014, .009, .004, (0, 0, .0135), 'paint#d9d3c4', (0, 9, 0), b=.001)


@asset('home', 'grandfather-clock', HOME+' survival-horror psychological-horror', 'antique furniture')
def _():
    w, br = 'mahogany', 'brass'

    def mould(W, D, z, prof):
        """Moulding run round the front and sides, swept with mitred corners."""
        R = [[(sx*(W/2+o), sy*(D/2+o), z+h) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for o, h in prof]
        loft(R, w, soft=20)
    # bracket feet, plinth, base with fielded panel
    for x in sides():
        for y in sides():
            extr(soften([(0, 0), (.045, 0), (.060, .040), (.105, .060), (.105, .085), (-.004, .085)], .008), .024, (x*-.285*-1 if 0 else -x*0+x*.285, y*.148, 0), w, 'xz', b=.004, rot=(0, 0, 0 if x < 0 else 180))
            box(.024, .105, .075, (x*.275, y*.105, .008), w, b=.004)
    mould(.52, .29, .075, [(.045, 0), (.047, .004), (.047, .030), (.034, .040), (.020, .046), (.016, .060), (0, .062)])
    box(.52, .29, .42, (0, 0, .13), w, b=.004, grain='z')
    with at(0, -.146, .335):
        extr(rrect(.40, .30, .012, 3), .010, (0, -.002, 0), w, 'xz', b=.004)
        extr(rrect(.33, .23, .012, 3), .016, (0, -.006, 0), w, 'xz', b=.010)
        tube([(a, -.0085, b) for a, b in rrect(.370, .270, .012, 3)], .0022, 'wood#c79a63', 6, 0, True)
    mould(.52, .29, .545, [(0, 0), (.018, .004), (.024, .014), (.010, .022), (.002, .040), (-.030, .050), (-.040, .052)])
    # trunk: frame, glazed door, quarter columns
    for s in sides():
        box(.055, .23, .96, (s*.187, .010, .59), w, b=.004, grain='z')
        with at(s*.205, -.112, .60):
            lathe([(0, 0), (.017, 0), (.017, .010), (.012, .016), (.0125, .030), (.0115, .880), (.012, .905), (.017, .912), (.017, .925), (0, .925)], m=w, seg=30, flute=(12, .07))
            for z in (.004, .915):
                torus(.0165, .0022, (0, 0, z), br, seg=28, seg2=6)
    box(.33, .016, .96, (0, .115, .59), 'wood#4a2418', b=0, grain='z')
    with node('door', -.150, -.108, .60):
        with at(.150, 0, 0):
            o = np.vstack([[(-.148, 0), (.148, 0), (.148, .80)], [(.148*math.cos(t), .80+.115*math.sin(t)) for t in np.linspace(.12, math.pi-.12, 17)], [(-.148, .80)]])
            i_ = np.vstack([[(-.112, .045), (.112, .045), (.112, .79)], [(.112*math.cos(t), .79+.085*math.sin(t)) for t in np.linspace(.12, math.pi-.12, 17)], [(-.112, .79)]])
            extr(o, .020, (0, 0, 0), w, 'xz', b=.004, holes=[i_])
            extr(i_*[1.02, 1.0], .003, (0, .002, 0), 'glass#39403f', 'xz', b=0)
            tube([(a, -.0105, b) for a, b in i_], .0028, br, 8, 0, True)
            cyl(.007, .012, (.130, -.010, .45), br, axis='y', seg=18)
            box(.003, .002, .010, (.130, -.017, .436), 'black', b=0)
            for z in (.10, .74):
                cyl(.0055, .055, (-.151, -.008, z), br, seg=14)
    mould(.44, .24, 1.545, [(-.030, 0), (.010, .004), (.030, .020), (.052, .030), (.056, .040), (.056, .052), (.020, .056)])
    # hood: glazed arch dial, columns, swan-neck pediment
    box(.50, .285, .040, (0, -.004, 1.598), w, b=.005)
    for s in sides():
        box(.030, .255, .47, (s*.222, .008, 1.636), w, b=.003, grain='z')
        with at(s*.222, -.137, 1.638):
            lathe([(0, 0), (.0185, 0), (.0185, .012), (.0125, .018), (.0135, .034), (.0120, .400), (.0125, .425), (.0185, .432), (.0185, .446), (0, .446)], m=w, seg=30, flute=(12, .06))
            for z in (.016, .428):
                torus(.0155, .0030, (0, 0, z), br, seg=28, seg2=6)
    box(.42, .016, .47, (0, .125, 1.636), 'wood#4a2418', b=0)
    box(.42, .010, .44, (0, -.082, 1.645), 'wood#2f160f', b=0)
    mould(.47, .27, 2.085, [(0, 0), (.022, .003), (.026, .016), (.036, .024), (.044, .040), (.044, .050), (0, .052)])
    for s in sides():
        q = spline([(s*.278, 0), (s*.272, .060), (s*.205, .092), (s*.130, .150), (s*.072, .212), (s*.040, .205)], 6)
        lo = np.array([(s*.278, 0), (s*.030, 0), (s*.030, .11)])
        extr(np.vstack([q, lo[::-1]]), .032, (0, -.118, 2.137), w, 'xz', b=.004)
        tube([(a, -.137, 2.137+b) for a, b in q], .0085, w, 10, 0)
        with at(s*.052, -.140, 2.342):
            lathe([(0, 0), (.022, 0), (.024, .003), (.018, .008), (.010, .009), (.008, .013), (0, .014)], m=br, seg=28, rot=(90, 0, 0))
    for x, z in ((0, 2.137), (-.262, 2.137+.055), (.262, 2.137+.055)):
        with at(x, -.115, z):
            box(.040, .040, .12 if x == 0 else .020, (0, 0, 0), w, b=.004)
            lathe([(0, 0), (.012, 0), (.014, .006), (.008, .012), (.022, .032), (.024, .046), (.014, .062), (.006, .072), (.010, .080), (.005, .096), (0, .125)], (0, 0, .12 if x == 0 else .020), br, 26)
    # brass dial with silvered chapter ring, corner scrolls, roman numerals
    y = -.0885
    dial = np.vstack([[(-.178, 1.665), (.178, 1.665), (.178, 1.985)], [(.100+.0, 1.985)], [(.100*math.cos(t), 1.985+.080*math.sin(t)) for t in np.linspace(0, math.pi, 17)][1:-1], [(-.100, 1.985), (-.178, 1.985)]])
    extr(dial, .004, (0, y, 0), 'brass', 'xz', b=.001)
    c = (0, y-.003, 1.825)
    lathe([(.108, 0), (.150, 0), (.152, .001), (.152, .003), (.108, .003), (.108, 0)], c, 'silver', 64, (90, 0, 0))
    lathe([(0, 0), (.106, 0), (.106, .0015), (0, .0015)], c, 'brass', 48, (90, 0, 0))
    rom = ('XII', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', 'XI')
    for i in range(12):
        with at(c[0], c[1]-.0036, c[2], (0, i*30, 0)):
            text(rom[i], .021, (0, 0, .119), 'black', (0, 0, 0), .0008, .0024)
    for i in range(60):
        with at(c[0], c[1]-.0034, c[2], (0, i*6, 0)):
            box(.0011 if i % 5 else .0026, .0008, .005, (0, 0, .1435), 'black', b=0)
    for x in sides():
        for z in sides():
            with at(x*.152, y-.004, 1.825+z*.135):
                for k in range(3):
                    t = np.linspace(0, 1, 14)
                    a0 = math.radians((45 if x*z > 0 else 135)+(0 if z > 0 else 180)+(k-1)*62+180)
                    rr = .021*(1-t*.75)
                    tube(np.c_[.010*math.cos(a0)*(k != 1)+rr*np.cos(a0+t*7), 0*t, .010*math.sin(a0)*(k != 1)+rr*np.sin(a0+t*7)], .0019*(1-.4*t), 'gold', 6, 0)
    # moon phase in the arch
    cyl(.062, .002, (0, y-.003, 2.000), 'gloss#16264e', axis='y', seg=40)
    ball(.024, (.012, y-.004, 2.012), 'gold', s=(1, .15, 1), seg=28, rows=12)
    for a_, r_ in ((20, .045), (60, .050), (110, .046), (150, .050), (175, .030)):
        ball(.0022, (r_*math.cos(math.radians(a_)), y-.0045, 2.0+r_*math.sin(math.radians(a_))), 'gold', s=(1, .4, 1), seg=8, rows=5)
    lathe([(0, 0), (.010, 0), (.008, .004), (.004, .006), (0, .006)], (0, y-.012, 1.825), 'gold', 18, (90, 0, 0))
    with node('hand_hour', 0, y-.008, 1.825):
        with at(0, 0, 0, (0, -56, 0)):
            extr(soften([(-.0035, 0), (.0035, 0), (.0030, .040), (.0125, .056), (.0040, .066), (0, .094), (-.0040, .066), (-.0125, .056), (-.0030, .040)], .002), .0012, (0, 0, 0), 'gloss#15151c', 'xz', b=0)
    with node('hand_minute', 0, y-.0105, 1.825):
        with at(0, 0, 0, (0, 62, 0)):
            extr(soften([(-.0030, -.012), (.0030, -.012), (.0024, .080), (.0080, .094), (.0024, .106), (0, .138), (-.0024, .106), (-.0080, .094), (-.0024, .080)], .002), .0012, (0, 0, 0), 'gloss#15151c', 'xz', b=0)
    for s in sides():
        extr([(s*.200, 1.645), (s*.180, 1.645), (s*.180, 2.080), (s*.200, 2.080)][::s], .012, (0, -.140, 0), w, 'xz', b=.002)
    box(.38, .012, .022, (0, -.140, 1.640), w, b=.002)
    box(.38, .012, .022, (0, -.140, 2.062), w, b=.002)
    box(.362, .002, .41, (0, -.138, 1.655), 'glass#39403f', b=0)
    # pendulum, three weights on cables with pulleys
    with node('pendulum', 0, .020, 1.52):
        with at(0, 0, 0, (0, -4, 0)):
            box(.010, .003, .66, (0, 0, -.66), br, b=.001)
            for q in range(5):
                box(.004, .004, .54, (-.020+q*.010, .001, -.60), br if q % 2 else 'steel', b=.001)
            for z in (-.60, -.06):
                box(.054, .006, .010, (0, 0, z), br, b=.002)
            lathe([(0, -.010), (.040, -.008), (.066, -.002), (.069, 0), (.066, .002), (.040, .008), (0, .010)], (0, 0, -.70), 'gold', 48, axis='y')
            torus(.052, .0018, (0, -.0070, -.70), br, axis='y', seg=44, seg2=6)
            cyl(.0045, .030, (0, 0, -.800), 'steel', seg=14)
    for x, z in ((-.095, 1.02), (0, .90), (.095, 1.10)):
        for q in sides():
            rod((x+q*.011, .070, 1.54), (x+q*.011, .070, z+.255), .0010, 'steel', seg=5)
        lathe([(0, -.004), (.013, -.004), (.011, 0), (.013, .004), (0, .004)], (x, .070, z+.250), br, 24, axis='y')
        rod((x, .070, z+.25), (x, .070, z+.205), .0025, 'steel', seg=8)
        lathe([(0, 0), (.020, 0), (.024, .004), (.024, .012), (.021, .016), (.021, .184), (.024, .188), (.024, .196), (.016, .204), (.006, .208), (0, .208)], (x, .070, z), 'gold', 32)


@asset('home', 'kitchen-stove-range', HOME+' cooking-and-time-management', 'appliance oven')
def _():
    c, bk, st = 'enamel#e9e1cd', 'black', 'chrome'
    # curved legs, body with rounded corners, side panel
    for x in sides():
        for y in sides():
            tube([(x*.335, y*.255, .115), (x*.352, y*.272, .075), (x*.338, y*.258, .035), (x*.350, y*.270, .006)], [.028, .024, .015, .021], st, 18, 6)

    def body():
        loft([[(x*k, y*k, z) for x, y in rrect(.76, .63, .035, 5)] for z, k in ((.105, .975), (.112, .992), (.125, 1), (.880, 1), (.892, .992))], c, soft=35)
    z = [(slab(rrect(.56, .62, .03, x=0, y=.50), s*.3, s*.5), None, .004) for s in sides()]
    panels(body, c, z)
    # hob: black glaze top, raised lip, four cast grates over brass burners
    loft([[(x*k, y*k, z) for x, y in rrect(.785, .655, .03, 5)] for z, k in ((.892, .985), (.897, 1), (.918, 1), (.925, .985), (.925, .955), (.918, .945), (.918, .3))], 'gloss#17181a', soft=35)
    for x in sides():
        for y, r in ((-1, .046), (1, .036)):
            with at(x*.180, y*.142, .918):
                lathe([(0, 0), (r*1.75, 0), (r*1.65, .004), (r*1.15, .003), (r*1.05, .008), (0, .008)], m=st, seg=40)
                lathe([(0, .008), (r*.98, .008), (r*.98, .018), (r*.88, .022), (0, .022)], m='brass', seg=40)
                lathe([(0, .022), (r*.80, .022), (r*.86, .025), (r*.80, .030), (r*.40, .033), (0, .033)], m='blackiron', seg=40)
                for i in ring(24, r*.985):
                    box(.0014, .0030, .006, (0, 0, .010), bk, b=0)
                    if y < 0 and x < 0:
                        tube([(0, 0, .0135), (.006, 0, .0145), (.010, 0, .0215)], [.0022, .0024, .0004], 'glow#4a9aff*1.4', 6, 2)
                for i in ring(4, 0, 45):
                    tube([(.128, 0, .003), (.128, 0, .030), (.118, 0, .040), (.034, 0, .040)], .0058, 'blackiron', 10, 3)
                tube([(a, b, .036) for a, b in rrect(.232, .232, .03, 4)], .0062, 'blackiron', 10, 0, True)
                for i in ring(4):
                    rod((.116, 0, .036), (.062, 0, .040), .0050, 'blackiron', seg=10)
    # splashback with clock, timer knobs and warming shelf
    with at(0, .300, .915):
        o = soften(mirror2([(0, 0), (.385, 0), (.385, .20), (.33, .245), (0, .262)]), .025)
        extr(o, .030, (0, 0, 0), c, 'xz', b=.008)
        box(.80, .13, .014, (0, -.045, .262), st, b=.005)
        for s in sides():
            tube([(s*.34, -.012, .19), (s*.34, -.060, .22), (s*.34, -.095, .258)], .006, st, 10)
        extr(soften([(-.105, .06), (.105, .06), (.125, .20), (-.125, .20)], .02), .010, (0, -.018, 0), 'gloss#17181a', 'xz', b=.003)
        lathe([(0, 0), (.046, 0), (.050, .002), (.050, .008), (.045, .009), (.044, .004), (0, .004)], (0, -.022, .130), st, 40, (90, 0, 0))
        cyl(.0435, .0006, (0, -.0265, .130), 'paint#f4efdf', axis='y', seg=36)
        with at(0, -.0275, .130):
            for i in ring(12, .037, axis='y'):
                box(.0020, .0010, .007, (0, 0, -.003), bk, b=0)
            for a, l in ((310, .020), (65, .031)):
                with at(0, 0, 0, (0, a, 0)):
                    box(.0024, .0012, l, (0, -.0005, 0), bk, b=0)
        for s in sides():
            for k in (.085, .165):
                pass
            box(.10, .008, .040, (s*.215, -.018, .115), 'gloss#17181a', b=.004)
            box(.082, .003, .024, (s*.215, -.023, .123), 'glow#ffcf8a' if s > 0 else 'glow#8a2a18', b=.001)
    # control strip with bakelite knobs
    with at(0, -.322, .835):
        loft([[(x, y, z) for y, z in ((.012, -.050), (-.010, -.046), (-.018, .030), (-.004, .050), (.012, .050))] for x in (-.372, .372)], st, soft=25)
        for i in range(5):
            x = -.27+i*.135
            with at(x, -.0145, -.008, (0, 0, 0)):
                lathe([(0, 0), (.030, 0), (.031, .002), (.028, .004), (0, .004)], m='paint#f4efdf', seg=36, rot=(90, 0, 0))
                for j in range(9):
                    with at(0, -.0042, 0, (0, -120+j*30, 0)):
                        box(.0014, .0008, .005, (0, 0, .0235), bk if j else 'paint#c4281e', b=0)
                a = (0, 40, -80, 0, 110)[i]
                with at(0, 0, 0, (0, a, 0)):
                    lathe([(0, .004), (.0205, .004), (.0195, .016), (.0165, .022), (0, .022)], m='gloss#1b1b1d', seg=30, rot=(90, 0, 0), flute=(15, .03))
                    box(.0085, .014, .036, (0, -.026, 0), 'gloss#1b1b1d', c=True, b=.003)
                    box(.0018, .001, .012, (0, -.0335, .011), 'paint#f4efdf', c=True, b=0)
    # oven door: window with rack and light inside, long handle, vents
    with node('oven_door', 0, -.318, .345):
        extr(rrect(.70, .430, .022, 5, y=.215), .034, (0, 0, 0), c, 'xz', b=.008, holes=[rrect(.44, .205, .025, 5, y=.190)])
        tube([(a, -.0185, b) for a, b in rrect(.452, .217, .030, 5, y=.190)], .0065, st, 10, 0, True)
        extr(rrect(.445, .210, .025, 5, y=.190), .003, (0, -.006, 0), 'glass#3a3026', 'xz', b=0)
        for z in (.140, .215):
            rod((-.215, .010, z), (.215, .010, z), .0022, 'steel', seg=8)
        tube([(-.27, -.016, .372), (-.27, -.052, .376), (-.262, -.060, .376)], .0095, st, 14, 3)
        tube([(.27, -.016, .372), (.27, -.052, .376), (.262, -.060, .376)], .0095, st, 14, 3)
        cyl(.0115, .590, (0, -.060, .376), st, axis='x', seg=24, c=True) if 0 else rod((-.295, -.060, .376), (.295, -.060, .376), .0115, st, seg=24)
        for s in sides():
            ball(.0135, (s*.296, -.060, .376), bk, seg=18)
            lathe([(0, 0), (.017, 0), (.017, .004), (.012, .007), (0, .007)], (s*.27, -.0165, .372), st, 24, (90, 0, 0))
    box(.44, .008, .20, (0, -.305, .435), 'glow#b8642a*.55', b=0)
    with at(0, -.318, .145):   # drawer
        extr(rrect(.70, .160, .022, 5, y=.09), .030, (0, 0, 0), c, 'xz', b=.008)
        tube([(-.12, -.014, .108), (-.12, -.040, .110), (.12, -.040, .110), (.12, -.014, .108)], .0075, st, 14, 4)
        text('HEARTH', .022, (0, -.0165, .040), st, (0, 0, 0), .002)
    # tea towel on the rail
    def towel(u, v):
        t = -.17+.42*v
        a = np.clip(t/.022, -1, 1)
        y = -.378-.0165*math.sin(a*math.pi/2)
        z = .721+.0165*math.cos(a*math.pi/2)-max(0, abs(t)-.022)
        f = .0035*math.sin(u*17+v*2)*min(1, abs(t)*9)
        return .115+.135*u, y+math.copysign(1, -a)*-abs(f)*0-f*(1 if a > 0 else -1), z
    n = len(S.parts)
    sheet(towel, 24, 44, 'cloth', .0025)
    paint(S.parts[n], lambda V: blend(((np.abs(np.sin(V[:, 0]*95)) > .93) | (np.abs(np.sin(V[:, 2]*70)) > .95))*1., '#f2ece0', '#b8433a'))
    # kettle on the back burner, whistle spout and wooden handle
    with at(-.180, .142, .957):
        lathe([(0, 0), (.086, 0), (.094, .004), (.098, .016), (.092, .052), (.074, .088), (.046, .106), (.040, .108), (0, .108)], m='enamel#a83226', seg=56)
        torus(.0955, .0022, (0, 0, .009), st, seg=52, seg2=6)
        lathe([(0, .106), (.041, .106), (.043, .109), (.036, .115), (.012, .121), (0, .121)], m='enamel#a83226', seg=40)
        lathe([(0, .120), (.006, .120), (.005, .126), (.012, .133), (.012, .140), (.006, .145), (0, .146)], m='gloss#1b1b1d', seg=24)
        tube([(.076, 0, .048), (.108, 0, .068), (.128, 0, .098), (.142, 0, .106)], [.020, .015, .011, .010], 'enamel#a83226', 18, 6)
        torus(.0100, .0022, (.1425, 0, .1062), st, (0, 72, 0), 20, 6)
        for s in sides():
            tube([(s*.066, 0, .092), (s*.080, 0, .128), (s*.066, 0, .168), (s*.036, 0, .184)], .0036, st, 10, 6)
        tube([(-.044, 0, .1815), (0, 0, .1900), (.044, 0, .1815)], [.0085, .0110, .0085], 'walnut', 16, 6)


@asset('home', 'retro-television', HOME+' psychological-horror', 'electronics crt vintage')
def _():
    w, gd = 'walnut', 'brass'

    def cab():
        loft([[(x*k, y, .455+z*k2) for x, z in rrect(.66, .47, .055, 7)] for y, k, k2 in ((-.205, .985, .980), (-.200, 1, 1), (.12, 1, 1), (.135, .985, .98), (.205, .72, .66), (.215, .70, .64))], w, soft=35, grain='x')
    panels(cab, w, [], [lambda: slab(rrect(.600, .410, .035, 6, x=0, y=.455), -.4, -.182, 'xz')(0)])
    tube([(a, -.2045, b) for a, b in rrect(.612, .422, .040, 6, x=0, y=.455)], .0050, gd, 8, 0, True)
    # splayed legs with brass caps and stretcher
    for x in sides():
        for y in sides():
            a, b = np.array((x*.225, y*.110, .235)), np.array((x*.285, y*.165, .006))
            rod(a, b, .0175, w, r2=.0095, seg=20)
            rod(b+(a-b)*.16, b, .0122, gd, r2=.0102, seg=20)
            ball(.0100, b, 'rubber', s=(1, 1, .6), seg=14, rows=7)
            lathe([(0, 0), (.030, 0), (.030, .004), (0, .004)], (x*.224, y*.109, .218), gd, 24)
        rod((x*.243, -.127, .165), (x*.243, .127, .165), .0065, w, seg=14)
    # bezel, bulged picture tube with a test card glowing under glass
    with at(-.078, -.186, .455):
        o, i_ = rrect(.415, .372, .05, 8), rrect(.345, .295, .075, 8)
        loft([[(a, y, b) for a, b in o] for y in (.004, -.004)]+[[(a*k, y, b*k) for a, b in o] for y, k in ((-.010, .985),)]+[[(a*k, y, b*k) for a, b in i_] for y, k in ((-.011, 1.05), (-.002, 1.0), (.012, .985))], 'gloss#1a1613', soft=35, caps=False)

        def tube_(u, v, o=0.):
            a, b = 2*u-1, 2*v-1
            x, z = a*math.sqrt(1-b*b*.18)*.178, b*math.sqrt(1-a*a*.18)*.152
            return x, .004-.018*(1-.5*a*a-.5*b*b)-o, z
        bars = ('#c9c9c4', '#c9c23a', '#3ab8c4', '#3aae4a', '#b84ab0', '#b8382e', '#3a4ab8')
        for k, m in enumerate(bars):
            u0, u1 = k/7, (k+1)/7
            sheet(lambda u, v: tube_(u0+(u1-u0)*u, .34+.66*v), 5, 14, 'screen'+m+'*.75', 0)
        for k, m in enumerate(('#23408a', '#d9d9d4', '#5a2a80', '#15171a', '#15171a')):
            sheet(lambda u, v: tube_((k+u)/5, .0+.24*v), 6, 6, 'screen'+m+'*.7', 0)
        sheet(lambda u, v: tube_(u, .24+.10*v), 24, 3, 'screen#2b2d30*.7', 0)
        for r in (.082,):
            tube([(lambda p: (p[0], p[1]-.0012, p[2]))(tube_(.5+r*math.cos(t)/.356*1.0, .56+r*math.sin(t)/.304)) for t in np.linspace(0, TAU, 49)[:-1]], .0016, 'glow#f4f4ee', 6, 0, True)
        for z in range(24):
            tube([(lambda p: (p[0], p[1]-.0004, p[2]))(tube_(u, .03+z*.0405)) for u in np.linspace(.01, .99, 13)], .00045, 'black', 4, 0)
        sheet(lambda u, v: tube_(u, v, .0035), 20, 16, 'glass#8fa8a4', 0)
    # control panel: channel dial with numbers, volume, trim knobs, woven grille
    with at(.212, -.186, .455):
        extr(rrect(.140, .372, .022, 5), .010, (0, 0, 0), 'metal#b39a68', 'xz', b=.003)
        for z, n, a0 in ((.118, 12, 35), (.022, 10, 140)):
            lathe([(0, .004), (.050, .004), (.052, .006), (.050, .009), (.036, .010), (0, .010)], (0, 0, z), 'gloss#1a1613', 44, (90, 0, 0))
            for i in range(n):
                with at(0, -.0100, z, (0, i*360/n, 0)):
                    if n == 12:
                        text(str(i+2 if i < 12 else ''), .0072, (0, 0, .0385), 'paint#efe8d2', (0, 0, 0), .0006, .0012)
                    else:
                        box(.0016, .0008, .0060+.0006*i, (0, 0, .0385), 'paint#efe8d2', b=0)
            with at(0, 0, z, (0, a0, 0)):
                lathe([(0, .010), (.0300, .010), (.0290, .024), (.0240, .029), (0, .029)], m='chrome', seg=44, rot=(90, 0, 0), flute=(22, .025))
                lathe([(0, .029), (.0200, .029), (.0195, .031), (0, .0315)], m=gd, seg=32, rot=(90, 0, 0))
                box(.0032, .0014, .012, (0, -.0318, .006), 'paint#b3261e', b=0)
        for i in range(4):
            lathe([(0, .004), (.0085, .004), (.0080, .014), (.0060, .017), (0, .017)], (-.045+i*.030, 0, -.052), 'chrome', 22, (90, 0, 0), flute=(11, .04))
        extr(rrect(.112, .096, .008, 4, y=-.122), .003, (0, -.005, 0), 'cloth~1.5#6a4a2c', 'xz', b=0)
        for i in range(12):
            rod((-.054, -.0085, -.074-i*.0088), (.054, -.0085, -.074-i*.0088), .0016, gd, seg=8)
        for i in range(3):
            rod((-.034+i*.034, -.0105, -.074), (-.034+i*.034, -.0105, -.171), .0020, gd, seg=8)
    with at(-.078, -.2010, .254):
        text('ORBIT', .013, (0, 0, 0), gd, (0, 0, 0), .0016) if 0 else None
    # rear vents, rabbit-ear aerial on a domed base, doily and a small plant-free top
    louvres(.36, .18, 8, (0, .217, .455), bk if 0 else 'black', (0, 0, 180), .010)
    n = len(S.parts)
    a = np.linspace(0, 1, 2)
    sheet(lambda u, v: ((.125+.010*abs(math.sin(u*TAU*9)))*v*math.cos(u*TAU), (.100+.010*abs(math.sin(u*TAU*9)))*v*math.sin(u*TAU)-.02, .6925+.0008*math.sin(v*40)), 108, 6, 'cloth#f1ebdc', .0012)
    with at(0, -.02, .694):
        lathe([(0, 0), (.052, 0), (.055, .003), (.052, .012), (.036, .026), (.016, .034), (0, .035)], m='gloss#1a1613', seg=40)
        torus(.0530, .0018, (0, 0, .006), gd, seg=40, seg2=6)
        for s in sides():
            ball(.0085, (s*.010, 0, .034), 'chrome', seg=18)
            p0, p1 = np.array((s*.010, 0, .036)), np.array((s*.275, .035, .420))
            for t0, t1, r in ((0, .38, .0034), (.36, .70, .0026), (.68, 1, .0018)):
                rod(p0+(p1-p0)*t0, p0+(p1-p0)*t1, r, 'chrome', seg=12)
            for t in (.37, .69):
                q = p0+(p1-p0)*t
                rod(q, q+(p1-p0)*.012, .0040, 'chrome', seg=12)
            ball(.0058, p1, 'chrome', seg=14)


@asset('home', 'potted-monstera', HOME+' idle-and-incremental', 'plant decor')
def _():
    # glazed planter on a wooden stand
    lathe([(0, 0), (.125, 0), (.132, .004), (.150, .030), (.172, .150), (.176, .235), (.174, .243), (.166, .246), (.160, .241), (.158, .215), (0, .215)], (0, 0, .150), 'ceramic#dfe3dc', 64)
    n = len(S.parts)
    for z, r in ((.178, .1525), (.190, .1555), (.372, .1755)):
        torus(r, .0030, (0, 0, z), 'ceramic#3f6a6a', seg=48, seg2=6)
    for i in ring(4, 0, 45):
        tube([(.182, 0, .315), (.176, 0, .150), (.186, 0, .004)], [.0125, .0145, .0100], 'oak', 16, 4)
        ball(.0125, (.182, 0, .316), 'oak', seg=16, rows=8)
    for a in (45, 135):
        with at(0, 0, .128, (0, 0, a)):
            box(.350, .030, .022, (0, 0, 0 if a < 90 else .0), 'oak', b=.004)
    # soil, moss, bark chips and a coir pole
    n = len(S.parts)
    sheet(lambda u, v: (.158*v*math.cos(u*TAU), .158*v*math.sin(u*TAU), .372+.012*(1-v*v)+.003*math.sin(u*TAU*5+v*9)), 40, 8, 'soil#3a2a1e', 0)
    for i in range(46):
        x, y = dots(46, .148)[i]
        rock(rand(.012, .026), rand(.010, .018), .009, (x, y, .374), 'bark'+pick('#6b4a30', '#4c3524', '#8a6440'), (rand(-20, 20), rand(-20, 20), rand(0, 180)), sub=1)
    moss(.055, (-.075, -.060, .385), (1.2, .9, .3))
    n = len(S.parts)
    round_loft([(.0235*(1+.06*math.sin(k*2.1)), .37+k*.024) for k in range(37)], 'fur~.4#6a4a30', 18, soft=80, wob=((3, .05, 40), (7, .05, 90)))
    for k in range(9):
        torus(.0255, .0016, (0, 0, .44+k*.095), 'rope#c9b48a', (rand(-6, 6), rand(-6, 6), 0), 20, 5)
    # split leaves: real outline with slits and holes, veins, gloss, droop
    def outline(k):
        g = np.random.default_rng(k)
        R, L = [], []
        for side in (1, -1):
            q = []
            for t in np.linspace(0, 1, 72):
                w = .235*math.sin(math.pi*min(1, t**.66*1.0))**.70*(1-.25*t)
                cut = 0
                for j in range(5):
                    c0 = .24+.135*j+.02*side
                    cut = max(cut, max(0, 1-abs(t-c0)/.021)**.5)
                w *= 1-cut*(.68 if t > .16 else 0)
                sl = .10*w/.17*(1 if t > .08 else 0)
                q.append((-.055*math.sin(math.pi*min(1, t/.18))*(t < .18)+.40*t+sl*.55, side*w))
            (R if side > 0 else L).extend(q)
        return R, L

    def leafy(scale, tone, k):
        """Leaf as strips from midrib to margin, so it can fold, droop and carry veins."""
        R, L = outline(k)
        V, F, C = [], [], []
        m = 5
        lo, hi, vein = lin('#1f4f2a'), lin('#4f8f45'), lin('#8fbf6a')
        for side, q in ((1, R), (-1, L)):
            b0 = len(V)
            for i, (x, y) in enumerate(q):
                t = i/(len(q)-1)
                xm = .40*t
                for j in range(m+1):
                    e = j/m
                    px, py = xm+(x-xm)*e, y*e
                    z = .050*e**1.3*(1-.4*t)*1.0-.30*px*px-.11*(abs(py)/.17)**2*.6
                    r = math.sin(t*math.pi*2*7.4)
                    z += .0035*e*(1-e)*4*r
                    V.append((px*scale, py*scale, z*scale))
                    s_ = max(0, 1-e*9)+.55*max(0, r-.88)*7*(1-e*.6)
                    c = lo+(hi-lo)*np.clip(tone+.25*e*0+.18*r, 0, 1)
                    C.append(c+(vein-c)*min(1, s_))
            for i in range(len(q)-1):
                for j in range(m):
                    a, b = b0+i*(m+1)+j, b0+(i+1)*(m+1)+j
                    f = [(a, b, b+1), (a, b+1, a+1)]
                    F += f if side > 0 else [x_[::-1] for x_ in f]
        emit(V, F, 'leaf~1', soft=70, tint=np.array(C))
        S.parts[-1].mat = 'leaf#ffffff'
        tube([(x*scale, 0, (-.30*x*x-.0060)*scale) for x in np.linspace(-.0, .385, 9)], np.linspace(.0045, .0012, 9)*scale, 'leaf#7faa5c', 6, 0)
    for i in range(12):
        z0 = .42+.060*i
        yaw = i*137.5+20
        r = .30-.012*i+rand(-.03, .03)
        h = .17+.10*(i/11)+rand(-.02, .03)
        with at(0, 0, z0-.02, (0, 0, yaw)):
            tube([(.014, 0, -.03), (.050, 0, .05), (r*.55, 0, h*.86), (r*.92, 0, h*1.02), (r, 0, h)], [.0095, .0075, .0055, .0048, .0045], 'leaf#5d8f48', 10, 6)
            with at(r-.008, 0, h, (rand(-14, 14), 34-1.8*i+rand(-6, 6), rand(-14, 14))):
                leafy((.62+.30*math.sin(i*1.9)**2)*(1.12-.028*i), .25+.055*i, i)
    # a new leaf still furled, aerial roots
    with at(0, 0, 1.17, (8, 6, 0)):
        tube([(.01, 0, -.06), (.02, 0, .08), (.045, 0, .22), (.07, 0, .30)], [.006, .012, .011, .001], 'leaf#a9cc6a', 12, 6)
    for i in range(6):
        a = i*1.1
        tube([(.020*math.cos(a), .020*math.sin(a), .52+.07*i), (.050*math.cos(a+.2), .050*math.sin(a+.2), .47+.05*i), (.075*math.cos(a+.3), .075*math.sin(a+.3), .384)], [.0034, .0030, .0014], 'bark#8a6a48', 7, 5)


@asset('home', 'haunted-doll', 'survival-horror psychological-horror escape-room-and-hidden-object', 'toy horror porcelain')
def _():
    pc, dr, lace = 'ceramic#e6d6c4', 'cloth#4a1a26', 'cloth#d3c7ae'
    a = np.arange(84)*TAU/84
    # layered skirt with real folds, torn hem, lace petticoat, seated on the floor
    def skirt(pr, m, depth, nf, tear=0., seed=0):
        rows = []
        for r, z in pr:
            t = np.clip((r-.045)/.12, 0, 1)
            k = 1+depth*t*np.sin(a*nf+2.2*np.sin(a*3+seed)+z*8)+.03*t*np.sin(a*5+seed)
            zz = z-0*a
            if r == pr[0][0] and tear:
                zz = z+tear*np.clip(np.sin(a*17+seed)*np.sin(a*7+1)-.25, 0, 1)+.004*np.sin(a*31)
            rows.append(np.c_[r*k*np.cos(a), r*k*np.sin(a), zz])
        k = len(S.parts)
        loft(rows, m, soft=70, caps=False)
        return S.parts[k]
    skirt([(.176, .010), (.170, .030), (.150, .070), (.120, .105), (.085, .140), (.052, .170)], lace, .06, 17, .010, 2)
    p = skirt([(.168, .036), (.163, .050), (.148, .082), (.124, .115), (.094, .148), (.066, .178), (.050, .200), (.046, .214)], dr, .085, 14, .030, 0)
    paint(p, lambda V: blend(np.clip(.45+.5*waves(V/.15, 4, 4)+.8*np.clip(.07-V[:, 2], 0, 1)*-10*.6, 0, 1), '#1f0a10', '#5a2230', '#75303e'))
    lathe([(0, .012), (.165, .012), (.12, .10), (0, .16)], m='cloth#1a1012', seg=40)
    # bodice, high lace collar, ribbon, buttons
    round_loft([(.044, .205), (.047, .225), (.054, .255), (.058, .280), (.050, .300), (.030, .312), (.024, .318)], dr, 44, soft=70, wob=((2, .10, 0),))
    torus(.0475, .0055, (0, 0, .212), 'cloth#120a0c', seg=40, seg2=8)
    for i in range(4):
        ball(.0046, (0, -.0600+.0035*abs(i-2.2)*.6-(i < 1)*-.006, .232+i*.017), 'gloss#e0d6c4', s=(1, .6, 1), seg=14, rows=8)
    sheet(lambda u, v: ((.026+.030*v)*(1+.07*v*math.sin(u*TAU*15))*math.cos(u*TAU), (.026+.026*v)*(1+.07*v*math.sin(u*TAU*15))*math.sin(u*TAU), .322-.016*v*v+.003*v*math.sin(u*TAU*15+1)), 90, 4, lace, .0010)
    with at(0, -.058, .306, (12, 0, 0)):
        for s in sides():
            sheet(lambda u, v: (s*(.004+.030*u), -.006*math.sin(u*math.pi)-.003*math.sin(v*math.pi), (v-.5)*(.010+.022*u)+.003*math.sin(u*5)), 9, 6, 'cloth#120a0c', .0016)
            sheet(lambda u, v: (s*(.003+.012*v+.008*(u-.5)), -.003-.004*math.sin(v*5), -.004-.052*v), 4, 9, 'cloth#120a0c', .0012)
        ball(.0060, (0, -.004, 0), 'cloth#120a0c', seg=14, rows=8)
    # puffed sleeves, jointed porcelain arms, small hands
    for s in sides():
        n = len(S.parts)
        sdf([((s*.066, 0, .286), None, (.018, .020, .020)), ((s*.086, -.006, .262), None, (.012, .014, .016))], .018, 24, dr)
        torus(.0165, .0050, (s*.098, -.012, .240), lace, (24, s*28, 0), 24, 8)
        el, wr = (s*.112, -.036, .200) if s > 0 else (s*.114, -.030, .198), (s*.082, -.108, .176) if s > 0 else (s*.120, -.100, .152)
        tube([(s*.096, -.010, .244), (s*.107, -.024, .220), el], [.0125, .0115, .0120], pc, 16, 5)
        ball(.0135, el, 'ceramic#cdbba6', seg=18)
        tube([el, tuple((np.array(el)+wr)/2), wr], [.0120, .0110, .0080], pc, 16, 5)
        d = np.array(wr)-el
        d /= np.linalg.norm(d)
        h = np.array(wr)+d*.012
        ball(.0100, h, pc, s=(1, 1, .72), seg=18, rows=10)
        for j in range(4):
            o = np.cross(d, (0, 0, 1))*(j-1.5)*.0048
            tube([h+o, h+o+d*.012-[0, 0, .002], h+o*1.1+d*.020-[0, 0, .007]], [.0030, .0027, .0020], pc, 8, 3)
        tube([h+np.cross(d, (0, 0, 1))*-s*.007, h+np.cross(d, (0, 0, 1))*-s*.013+d*.008], [.0032, .0022], pc, 8, 2)
        # legs in striped stockings and buckled boots
        kn, an = np.array((s*.044, -.135, .050)), np.array((s*.058, -.222, .036))
        n = len(S.parts)
        tube([(s*.035, -.05, .055), kn, (kn+an)/2+[0, 0, .003], an], [.024, .0205, .0185, .0150], 'cloth', 20, 7)
        paint(S.parts[n], lambda V: blend((np.sin((V[:, 1]+V[:, 2]*.2)*520) > 0)*1., '#1a1214', '#c9bfae'))
        with at(*an, rot=(0, 0, s*10)):
            sdf([((0, -.006, .004), None, (.012, .014, .018)), ((0, -.012, .030), None, (.012, .012, .014))], .010, 30, 'gloss#140f11')
            box(.030, .012, .050, (0, .012, -.012), 'gloss#0b0809', b=.004)
            tube([(-.021, -.018, .010), (0, -.0315, .014), (.021, -.018, .010)], .0030, 'leather#0f0a0b', 8, 5, flat=1.8)
            tube([(x_, -.0325, .014+z_) for x_, z_ in rrect(.011, .009, .002, 2)], .0010, 'silver', 6, 0, True)
    # head: sculpted cheeks, nose, brow and lips; crazed porcelain with a hole in the cheek
    cyl(.017, .030, (0, 0, .306), pc, seg=24)
    n = len(S.parts)
    HZ = .378
    ball(.062, (0, 0, HZ), pc, s=(.98, .95, 1.10), seg=56, rows=42)
    p = S.parts[n]
    V = p.V-[0, 0, HZ]

    def bump(V, c, r, h, s_=(1, 1, 1)):
        d = np.linalg.norm((V-np.array(c))/np.array(s_), axis=1)
        return h*np.exp(-(d/r)**2)
    o = V/np.linalg.norm(V, axis=1)[:, None]
    f = np.zeros(len(V))
    for s in sides():
        f += bump(V, (s*.026, -.048, -.018), .016, .0062)-bump(V, (s*.0225, -.056, .006), .0105, .0078, (1.25, 1, .85))+bump(V, (s*.022, -.053, .024), .010, .0024, (1.6, 1, .6))
    f += bump(V, (0, -.060, -.008), .0062, .0105)+bump(V, (0, -.060, .004), .0060, .0045, (.8, 1, 1.8))+bump(V, (0, -.050, -.045), .0110, .0060)+bump(V, (0, -.056, -.0255), .0075, .0040, (1.5, 1, .55))-bump(V, (0, -.057, -.0262), .0040, .0022, (2.4, 1, .28))
    f -= bump(V, (0, 0, -.068), .040, .010)*0
    p.V = p.V+o*f[:, None]
    p.local = p.V.copy()

    def face(V):
        q = V-[0, 0, HZ]
        g = blend(.5+.4*waves(q/.06, 3, 6), '#cfbda6', '#e6d7c4', '#efe4d4')
        for s in sides():
            k = np.exp(-(np.linalg.norm((q-[s*.031, -.047, -.018])/[1, 1, .8], axis=1)/.0125)**2)[:, None]*.55
            g = g*(1-k)+lin('#b8584e')*k
            k = np.exp(-(np.linalg.norm((q-[s*.0225, -.052, .005])/[1.3, 1, 1], axis=1)/.0135)**4)[:, None]*.80
            g = g*(1-k)+lin('#2a1618')*k
        k = (np.exp(-(np.linalg.norm((q-[0, -.0615, -.0262])/[1.55, 1, .62], axis=1)/.0070)**6))[:, None]
        g = g*(1-k)+lin('#6a1218')*k
        c = np.abs(waves(q/.06, 2.6, 31))
        cr = (np.exp(-(c/.018)**2)*np.clip((q[:, 0]-.002)/.02, 0, 1)*np.clip((q[:, 2]+.02)/.02, 0, 1))[:, None]*.85
        return g*(1-cr)+lin('#241a18')*cr
    paint(p, face)
    for s in sides():
        with at(s*.0225, -.0475, HZ+.0055):
            ball(.0098, (0, 0, 0), 'gloss#d8cfc0' if s < 0 else 'gloss#0a0708', seg=28, rows=18)
            if s < 0:
                ball(.0060, (0, -.0056, -.0004), 'gloss#4a6a78', s=(1, .75, 1), seg=22, rows=12)
                ball(.0032, (0, -.0088, -.0004), 'gloss#050505', s=(1, .6, 1), seg=16, rows=8)
            else:
                ball(.0030, (0, -.0078, 0), 'glow#ff2a18*1.8', s=(1, .7, 1), seg=16, rows=8)
            for j in range(9):
                t = math.radians(28+j*15.5)
                tube([(.0102*math.cos(t), -.0050, .0098*math.sin(t)), (.0128*math.cos(t), -.0090, .0132*math.sin(t)), (.0145*math.cos(t), -.0098, .0165*math.sin(t))], [.0006, .0005, .0002], 'black', 4, 2)
        tube([(s*.012, -.0590, HZ+.0215), (s*.022, -.0572, HZ+.0265), (s*.034, -.0490, HZ+.0225)], [.0010, .0014, .0006], 'black', 6, 4)
    for k in range(3):   # dark tears
        tube([(.0195+k*.004, -.0562, HZ-.003), (.0200+k*.0045, -.0580, HZ-.014-k*.002), (.0205+k*.0045, -.0555, HZ-.026-k*.004)], [.0009, .0011, .0004], 'gloss#1a0a0a', 6, 4)
    # hair: cap plus hanging ringlets, one ribbon loose
    hr = 'hair#1c1210'
    n = len(S.parts)
    ball(.0665, (0, .0045, HZ+.004), hr, s=(1.0, .97, 1.08), seg=32, rows=18)
    p = S.parts[n]
    V = p.V-[0, .0045, HZ+.004]
    keep = ~((V[:, 1] < -.018) & (V[:, 2] < .040+.10*np.abs(V[:, 0])*-1+.0) & (np.abs(V[:, 0]) < .056)) & (V[:, 2] > -.052)
    p.F = p.F[keep[p.F].all(1)]
    p.V = p.V+V/.0665*(.0014*np.sin(np.arctan2(V[:, 0], V[:, 2]+.02)*34))[:, None]
    p.local = p.V.copy()
    for j in range(17):   # fringe
        x = -.040+j*.0050
        z = HZ+.0510-.35*abs(x)**1.0*.6
        tube([(x*.62, -.030, HZ+.0665-abs(x)*.25), (x*.90, -.0555+abs(x)*.22, z), (x*1.06, -.0635+abs(x)*.42, z-.0205+rand(-.003, .003))], [.0040, .0042, .0010], hr, 7, 5, flat=1.5)
    for i in range(22):
        an = math.radians(-22+i*(224/21))
        x, y = .0615*math.cos(an), .0575*math.sin(an)+.006
        L = rand(.115, .150)
        t = np.linspace(0, 1, 24)
        r = .0070*(1-.45*t)
        out = np.array([math.cos(an), math.sin(an)])
        X = x+out[0]*(.012*t+.010*np.sin(t*3))+r*np.cos(t*26+i)
        Y_ = y+out[1]*(.012*t+.010*np.sin(t*3))+r*np.sin(t*26+i)
        tube(np.c_[X, Y_, HZ+.016-L*t], .0062*(1-.62*t), hr, 6, 0)
    for s in sides():
        with at(s*.058, -.012, HZ+.040, (0, s*24, s*18)):
            for q in sides():
                sheet(lambda u, v: (.0, q*(.003+.026*u), (v-.5)*(.008+.018*u)+.002*math.sin(u*6)), 8, 5, 'cloth#6a1a26', .0016)
            ball(.0050, (0, 0, 0), 'cloth#6a1a26', seg=12, rows=8)
    # a cracked key in its back, a ragged stuffed rabbit dropped at its side
    with at(0, .058, .262):
        rod((0, -.008, 0), (0, .030, 0), .0034, 'brass', seg=14)
        for s in sides():
            torus(.0100, .0030, (s*.0125, .034, 0), 'brass', axis='y', seg=24, seg2=8)
    with at(.205, -.085, .030, (-8, 6, 24)):
        fb = 'cloth#8a7d6c'
        sdf([(p_, None, (q_, q_, q_)) for p_, q_ in (((0, 0, 0), .020), ((0, 0, .032), .0165), ((-.021, -.009, .008), .0065), ((-.024, -.014, .000), .0060), ((.021, -.009, .008), .0065), ((.024, -.014, .000), .0060), ((-.013, -.020, -.017), .0085), ((-.015, -.030, -.018), .0085), ((.013, -.020, -.017), .0085), ((.015, -.030, -.018), .0085), ((0, .021, -.010), .0075))], .005, 32, fb)
        for s in sides():
            tube([(s*.007, 0, .042), (s*.012, .002, .062), (s*.018, .008, .080)], [.0050, .0062, .0030], fb, 10, 5, flat=1.7)
        ball(.0026, (-.006, -.0145, .034), 'gloss#0a0a0a', seg=12)
        ball(.0030, (0, -.0162, .0285), 'cloth#c98a86', s=(1.2, .6, .8), seg=12, rows=8)
        tube([(0, -.0165, .0262), (0, -.0160, .0235), (.004, -.0150, .0222)], .0005, 'black', 5)
        for j in range(5):
            rod((-.0025, -.0200, -.012+j*.0055), (.0025, -.0198, -.010+j*.0055), .0006, 'black', seg=4)
        for z in (.0155, .0170):
            torus(.0150, .0024, (0, 0, z), 'cloth#6a1a26', seg=24, seg2=6)
        for q in sides():
            rod((.0035, -.0150, .034-q*.0025), (.0085, -.0142, .034+q*.0025), .0005, 'black', seg=4)


@asset('home', 'grand-piano', HOME+' tap-rhythm rhythm-action', 'music instrument')
def _():
    k, gd = 'gloss#0d0d10', 'gold'
    rim = np.vstack([[(-.745, -.42), (.745, -.42)], spline([(.745, -.30), (.740, .05), (.640, .33), (.430, .55), (.290, .83), (.170, 1.12), (-.050, 1.31), (-.350, 1.385), (-.600, 1.31), (-.720, 1.14), (-.745, .95)], 7)])
    # case: hollow rim, soundboard, plate, strings
    extr(rim, .300, (0, 0, .640), k, 'xy', b=.010, holes=[inset(rim, .040)[::1]])
    extr(inset(rim, .030), .020, (0, 0, .655), k, 'xy', b=0)
    n = len(S.parts)
    extr(inset(rim, .040), .012, (0, 0, .800), 'pine', 'xy', b=0, grain='y')
    pl = inset(rim, .055)
    extr(pl, .012, (0, 0, .838), gd, 'xy', b=.003, holes=[soften([(-.60, .10), (-.44, .10), (-.52, .98), (-.62, .98)], .03), soften([(-.38, .10), (-.20, .10), (-.32, 1.10), (-.44, 1.08)], .03), soften([(-.13, .10), (.05, .10), (-.12, 1.05), (-.24, 1.09)], .03), soften([(.12, .10), (.30, .10), (.17, .72), (.02, .88)], .03), soften([(.37, .10), (.54, .10), (.46, .34), (.30, .52)], .03)])
    for x0, y0, x1, y1 in ((-.655, -.20, -.650, 1.15), (-.41, -.20, -.49, 1.18), (-.165, -.20, -.29, 1.17), (.085, -.20, -.02, 1.02), (.335, -.20, .24, .70), (.60, -.20, .57, .24)):
        beam((x0, y0, .862), (x1, y1, .862), .018, .030, gd)
    box(1.36, .13, .030, (0, -.205, .850), gd, b=.006)
    for i in range(48):
        x = -.625+i*.0259
        y1 = float(np.interp(x-.05, [-.70, -.45, -.10, .15, .35, .60], [1.02, 1.10, .95, .68, .42, .10]))
        rod((x, -.18, .884), (x-.10*(y1+.18)*.55, y1, .872), .0011 if i > 13 else .0021, 'steel' if i > 13 else 'copper', seg=4)
        for q in range(2):
            cyl(.0040, .026, (x+q*.004, -.225+(i % 3)*.020, .878), 'steel', seg=6, b=0)
    tube([(-.56, .85, .866), (-.40, .92, .866), (-.10, .72, .866), (.16, .45, .866), (.40, .18, .866)], .012, 'mahogany', 8, 6)
    box(1.24, .030, .024, (0, -.055, .888), 'cloth#7a1f28', b=.006)
    for i in range(44):
        box(.018, .055, .016, (-.60+i*.0282, -.045, .905), k, b=.003)
    # keyboard: 52 naturals and 36 sharps, cheeks, felt, fallboard with lettering
    box(1.50, .20, .062, (0, -.515, .640), k, b=.008)
    for s in sides():
        extr(soften([(-.610, .640), (-.410, .640), (-.410, .930), (-.470, .930), (-.540, .800), (-.610, .775)], .018), .130, (s*.685, 0, 0), k, 'yz', b=.008)
    kw = 1.222/52
    for i in range(52):
        n = len(S.parts)
        box(kw-.0010, .150, .021, (-.611+kw*(i+.5), -.515, .716), 'gloss#f3efe4', b=.0016)
        if i % 7 not in (1, 4) and i < 51:
            loft([[(-.611+kw*(i+1)+x*q, y, z) for x, y in ((-.0055, y0), (.0055, y0), (.0055, -.440), (-.0055, -.440))] for z, y0, q in ((.735, -.536, 1), (.747, -.534, .92), (.7495, -.530, .80))], 'gloss#0b0b0c', soft=25)
    box(1.226, .010, .006, (0, -.436, .738), 'cloth#8a1f2a', b=0)
    box(1.226, .150, .050, (0, -.515, .665), k, b=0) if 0 else None
    with at(0, -.418, .742, (-9, 0, 0)):
        box(1.236, .020, .150, (0, 0, 0), k, b=.006)
        text('LARKSPUR', .030, (0, -.0115, .062), gd, (0, 0, 0), .0012)
    # music desk, scrolled, with an open score
    with at(0, -.215, .945, (-20, 0, 0)):
        o = np.vstack([[(-.36, 0), (.36, 0), (.36, .16)], spline([(.34, .205), (.22, .225), (.10, .265), (0, .275), (-.10, .265), (-.22, .225), (-.34, .205)], 5), [(-.36, .16)]])
        extr(o, .014, (0, 0, 0), k, 'xz', b=.004)
        box(.74, .040, .010, (0, -.020, .012), k, b=.003)
        for s in sides():
            sheet(lambda u, v: (s*(.002+.196*u), -.014-.014*math.sin(u*math.pi)**.7*(1-u*.5), .024+.262*v), 14, 3, 'paper#f3ecd9', .0014)
            for q in range(6):
                for l in range(5):
                    tube([(s*(.018+.165*u), -.0166-.014*math.sin((.09+.84*u)*math.pi)**.7*(1-(.09+.84*u)*.5), .052+q*.037+l*.0042) for u in np.linspace(0, 1, 6)], .00045, 'black', 4, 0)
                for j in range(9):
                    u = .09+.092*j+rand(-.01, .01)
                    y = -.0172-.014*math.sin(u*math.pi)**.7*(1-u*.5)
                    z = .052+q*.037+rand(0, .017)
                    ball(.0024, (s*(.002+.196*u), y, z), 'black', s=(1.25, .25, .9), seg=6, rows=4)
                    box(.0006, .0005, .013, (s*(.002+.196*u)+.0024, y, z), 'black', b=0)
    # raised lid on its prop, front flap folded back, hinges
    with node('lid', -.745, .40, .944, (0, -36, 0)):
        with at(.745, -.40, 0):
            L = np.vstack([[(-.750, -.145), (.752, -.145)], [(x*1.008, y) for x, y in rim[2:] if y > -.14], ])
            extr(L, .020, (0, 0, .002), k, 'xy', b=.006)
            box(1.500, .285, .020, (0, .004, .0235), k, b=.006)
            for x in (-.55, 0, .55):
                box(.060, .030, .004, (x, -.142, .0445), gd, b=.001)
        for y in (-.25, .35, .80):
            cyl(.0065, .060, (0, y, .004), gd, axis='y', seg=14, c=True)
    a, b = np.array((.655, .100, .945)), None
    th = math.radians(36)
    l = 1.20
    b = np.array((-.745+l*math.cos(th), .100, .944+l*math.sin(th)))
    rod(a, b, .0085, k, seg=16)
    ball(.0120, b, gd, seg=16)
    # turned legs with casters, pedal lyre
    for x, y in ((-.62, -.30), (.62, -.30), (-.30, 1.05)):
        with at(x, y, 0):
            box(.135, .135, .070, (0, 0, .572), k, b=.008)
            lathe([(0, .080), (.026, .080), (.030, .092), (.024, .104), (.030, .120), (.033, .150), (.052, .420), (.058, .470), (.050, .492), (.062, .505), (.062, .520), (.050, .532), (.056, .560), (.056, .574), (0, .574)], m=k, seg=36)
            for z, r in ((.112, .0285), (.498, .0580)):
                torus(r, .0035, (0, 0, z), gd, seg=32, seg2=6)
            for s in sides():
                box(.006, .034, .050, (s*.013, .004, .034), gd, b=.002)
            box(.034, .030, .010, (0, .004, .076), gd, b=.002)
            lathe([(0, -.009), (.024, -.009), (.028, -.006), (.028, .006), (.024, .009), (0, .009)], (0, .004, .028), gd, 28, axis='x')
    with at(0, -.27, 0):
        for s in sides():
            tube([(s*.050, 0, .645), (s*.085, 0, .50), (s*.050, 0, .33), (s*.070, 0, .175)], [.016, .019, .015, .016], k, 16, 7)
            rod((s*.022, 0, .64), (s*.022, 0, .16), .0045, gd, seg=10)
            beam((s*.055, .05, .19), (s*.055, .32, .63), .014, .014, k)
        box(.230, .110, .060, (0, 0, .110), k, b=.012)
        for x in (-.060, 0, .060):
            tube([(x, -.040, .118), (x, -.085, .112), (x, -.135, .094), (x, -.165, .088)], [.0075, .0085, .0125, .0140], gd, 14, 6, flat=1.7) if 0 else loft([[(x+q*w, y, z+h) for q, h in ((-1, 0), (-.7, .005), (.7, .005), (1, 0), (.7, -.004), (-.7, -.004))] for y, z, w in ((-.050, .122, .009), (-.090, .116, .010), (-.135, .104, .016), (-.165, .098, .017), (-.178, .095, .009))], gd, soft=45)
    # buttoned bench
    with at(0, -1.02, 0):
        for x in sides():
            for y in sides():
                lathe([(0, 0), (.013, 0), (.017, .012), (.013, .024), (.019, .20), (.024, .33), (.020, .345), (.026, .352), (.026, .372), (0, .372)], (x*.355, y*.135, 0), k, 24)
        box(.80, .36, .055, (0, 0, .368), k, b=.008)
        Q = np.array([((i-2.5+(.5 if j % 2 else 0))*.130-.03, (j-1)*.095) for j in range(3) for i in range(6)])

        def seat(u, v):
            x, y = (u-.5)*.78, (v-.5)*.345
            d = np.sort(np.hypot(Q[:, 0]-x, Q[:, 1]-y))
            e = min(1-abs(2*u-1), .45*(1-abs(2*v-1)))
            return x, y, .420+.055*(1-math.exp(-e*20))-.022*math.exp(-(d[0]/.017)**1.5)-.007*math.exp(-((d[1]-d[0])/.013)**2)
        sheet(seat, 48, 24, 'leather#1c1618', 0)
        for x, y in Q:
            if abs(x) < .37:
                ball(.0080, (x, y, .455), 'leather#1c1618', s=(1, 1, .5), seg=12, rows=6)
