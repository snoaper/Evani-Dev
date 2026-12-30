"""Batch 6: strange plants."""
from batch_06_parts import *  # noqa: F401,F403

AL = 'space-exploration survival-crafting open-world-adventure metroidvania'


def limb(pts, r, m, bump=.1, freq=5., seed=3, seg=14, sm=5, paint=None, flat=1.):
    """Tube whose skin is roughened by noise in proportion to its thickness."""
    tube(pts, r, m, seg, sm, flat=flat)
    R = float(np.mean(r))
    return rework(S.parts[-1], lambda V, N: bump*R*waves(V, freq/R*.12, seed), paint)


def roots(n, r0, L, r, m, seed=1, z=.12, lift=.05):
    """Surface roots snaking out from a trunk and sinking into the ground."""
    for i in range(n):
        a = i*TAU/n+rand(-.25, .25)
        k = L*rand(.7, 1.1)
        q = [(r0*.35*math.cos(a), r0*.35*math.sin(a), z*1.9)]
        for t, h in ((.3, z*.9), (.6, z*.35), (.85, z*.25), (1.1, -.25*z)):
            b = a+rand(-.22, .22)
            q.append(((r0+k*(t-.2))*math.cos(b), (r0+k*(t-.2))*math.sin(b), h+lift*0))
        limb(q, [r, r*.8, r*.6, r*.42, r*.15], m, .16, 5, seed+i, 10, 4)


def mound(r, h, m, seed=2, n=60, rows=14, rough=.1, sy=1., moss_=('#33451f', '#66793a'), dead=('#5a3a20', '#a87a3c'), clear=.3):
    """Uneven patch of forest floor with a feathered edge: damp hollows, moss, pebbles, fallen leaves and twigs."""
    g = np.random.default_rng(seed)
    ph = g.uniform(0, TAU, 4)

    def f(u, v):
        a = u*TAU
        k = 1+rough*(math.sin(3*a+ph[0])+.6*math.sin(5*a+ph[1])+.15*math.sin(9*a+ph[2]))
        q = 1-v
        return r*k*q*math.cos(a), r*k*q*math.sin(a)*sy, h*(1-q*q)**1.3
    sheet(f, n, rows, m.split('#')[0]+'#ffffff', 0, soft=70)
    base = lin('#'+m.split('#')[1])

    def paint(V, N, C):
        k = np.clip(.5+.6*waves(V, 11/r, seed+3)+.25*waves(V, 34/r, seed+4), 0, 1)
        C = mix(mix(base*.55, base*1.55, k), lin(moss_[0])*1.3, np.clip(3*(waves(V, 5/r, seed+6)-.12), 0, .85))
        return C
    rework(S.parts[-1], lambda V, N: h*(.13*waves(V, 6/r, seed)+.05*waves(V, 19/r, seed+1))*(V[:, 2] > .02*h), paint)
    P = S.parts[-1].V
    P = P[(P[:, 2] > .15*h) & (np.hypot(P[:, 0], P[:, 1]/sy) > clear*r)]
    spots = P[g.permutation(len(P))[:64]]
    for i, (x, y, z) in enumerate(spots):
        s = r*sy*g.uniform(.6, 1.3)
        if i < 13:
            rock(.05*s, .04*s, .028*s, (x, y, z-.008*s), 'stone#8d867c', (0, 0, g.uniform(0, 360)), seed=i+seed, sub=1)
        elif i < 26:
            blob(.05*s, (x, y, z-.004*s), 'leaf', (1.3, 1, .28), n=.25, freq=5, sub=2, tint=moss_)
        elif i < 56:
            leaf(.075*s, .04*s, (x, y, z+.006*s), 'leaf', (g.uniform(-25, 25), g.uniform(-20, 5), g.uniform(0, 360)), droop=.5, fold=.35, tint=dead)
        else:
            a, L = g.uniform(0, TAU), .09*s
            tube([(x-L*math.cos(a), y-L*math.sin(a), z+.002*s), (x, y, z+.012*s), (x+L*math.cos(a+.4), y+L*math.sin(a+.4), z+.003*s)], [.005*s, .0042*s, .002*s], 'bark', 5, 3)


def veined(fn, nu, nv, m, t=.004, c=('#2f6a4a', '#8ad0a0'), veins=6, depth=.004):
    """Leaf blade fn(u, v), u along it, with a midrib and side veins in relief and colour."""
    sheet(fn, nu, nv, m, t)
    P = S.parts[-1]
    n = (nu+1)*(nv+1)
    U = np.tile(np.tile(np.linspace(0, 1, nu+1), nv+1), 2)
    W = np.tile(np.repeat(np.linspace(-1, 1, nv+1), nu+1), 2)
    if len(P.V) != 2*n:
        return P
    k = np.exp(-(W/.16)**2)+.6*np.abs(np.sin((U*veins-np.abs(W)*.9)*math.pi))**12*(1-np.abs(W))
    P.tint = mix(c[0], c[1], np.clip(.25+.35*U+.55*k-.15*np.abs(W), 0, 1))
    P.mat = P.mat.split('#')[0]+'#ffffff'
    N = normals(P.local, P.F)
    M = np.linalg.lstsq(np.c_[P.local, np.ones(len(P.local))], P.V, rcond=None)[0]
    d = N[:n]*(depth*k[:n])[:, None]
    P.local = P.local+np.vstack([d, d*.4])
    P.V = np.c_[P.local, np.ones(len(P.local))] @ M
    return P


@asset('nature', 'alien-tree-spiral', AL, 'plant flora extraterrestrial')
def _():
    bark = 'bark#6a5890'
    mound(1.0, .1, 'soil#4a3f5a', 4, moss_=('#23405a', '#4fa39a'), dead=('#5a2a5a', '#c070b0'))
    ts = np.linspace(0, 13, 64)
    q = np.array([(.35*math.cos(t)*(1-t/16), .35*math.sin(t)*(1-t/16), 3.25*(t/13)**.96+.02) for t in ts])
    r = np.interp(ts, [0, .7, 2, 13], [.27, .22, .18, .06])
    glow = lambda V, N, C: mix('#5a4a7a', '#c86ad0', np.clip(waves(V, 7, 9)*.8-.1+.25*V[:, 2]/3.2, 0, 1))
    limb(q, list(r), 'bark', .13, 4, 3, 16, 0, glow)
    # a thinner vine wraps the trunk the other way
    w = np.array([p+[(.15+.11*(1-t/13))*math.cos(-2.3*t+1), (.15+.11*(1-t/13))*math.sin(-2.3*t+1), 0] for p, t in zip(q[::1], ts)])
    tube(w[2:58], list(np.linspace(.03, .012, 56)), 'leaf#3fb0a0', 6, 2)
    with at(.35, 0, 0):
        roots(8, .25, .75, .1, bark, 5, .12)
    for i in range(9):
        p = q[12+i*5]
        a = i*2.4
        d = np.array([math.cos(a), math.sin(a), .35])
        k = 1-.05*i
        e = p+d*(.78*k)
        limb([p, p+d*.35*k+[0, 0, .1], p+d*.6*k+[0, 0, .07], e], [.06, .038, .028, .034], bark, .14, 5, i, 9, 4)
        R = .19-.011*i
        # fruit: ribbed gem hung in a curled calyx, with glowing seeds along the seams
        with at(*e, (0, 0, i*31)):
            lathe([(0, -.8*R), (.55*R, -.66*R), (.95*R, -.15*R), (.93*R, .3*R), (.55*R, .72*R), (0, .82*R)], m='gem#ff7ac8', seg=30, sm=2, flute=(8, .09), soft=70)
            for j in ring(8, 0, 22.5):
                tube([(R*k_*1.0, 0, z*R) for k_, z in ((.42, .74), (.8, .42), (.89, 0), (.76, -.4), (.42, -.7))], [.004, .009, .011, .009, .004], 'glow#ffd0f0*1.2', 6, 3)
            for j in ring(5, 0, 10):
                leaf(R*1.5, R*.75, (0, 0, -.8*R), 'leaf#7a4ab0', (0, -8, 0), droop=-.55, fold=.3, t=.005)
            ball(R*.2, (0, 0, R*.85), 'glow#fff0b0*1.3', seg=12, rows=8)
        with at(*(p+d*.35*k+[0, 0, .12]), (0, 0, math.degrees(a)+60)):
            leaf(.3, .11, (0, 0, 0), 'leaf#4ac0a8', (0, -40, 0), droop=.5, t=.004)
            leaf(.24, .09, (0, 0, 0), 'leaf#4ac0a8', (0, -30, 140), droop=.5, t=.004)
    # crown fruit with long streamers
    with at(*q[-1]):
        lathe([(0, -.22), (.17, -.17), (.27, 0), (.25, .1), (.14, .22), (0, .26)], (0, 0, .2), 'gem#ff7ac8', 32, sm=2, flute=(10, .09), soft=70)
        for j in ring(10, 0, 18):
            tube([(.12, 0, .4), (.23, 0, .29), (.253, 0, .2), (.21, 0, .08), (.1, 0, .0)], [.005, .011, .013, .011, .005], 'glow#ffd0f0*1.2', 6, 3)
        for j in ring(7, .05, 9):
            leaf(.62, .16, (0, 0, .0), 'leaf#7a4ab0', (0, -38, 0), droop=.85, fold=.35, n=6, t=.006)
        for j in ring(5, .02, 0):
            tube([(0, 0, .44), (.05, 0, .58), (.14, 0, .62), (.19, 0, .56)], [.011, .009, .006, .004], 'leaf#4ac0a8', 6)
            ball(.02, (.193, 0, .545), 'glow#fff0b0*1.3', seg=10, rows=7)
    for i in range(9):
        a = i*2.4
        tuft(9, .22, .025, .09, 'leaf', (.75*math.cos(a), .75*math.sin(a), .03), tint=('#3a4a8a', '#7ae0d0'))


def shroom(R, H, z, cap, m2='plaster#e0d8c8', gills=36, spots=12, seed=1, seg=48):
    """Mushroom cap with gills, a ragged skirt edge and raised spots; z is the height of the rim."""
    prof = [(0, H), (.3*R, H*.95), (.62*R, H*.72), (.87*R, H*.32), (R, -.02*H), (1.01*R, -.12*H), (.97*R, -.15*H), (.9*R, -.02*H), (.5*R, .1*H), (0, .14*H)]
    lathe(prof, (0, 0, z), cap, seg, sm=3, soft=70)
    P = S.parts[-1]
    base = lin(cap.split('#')[1] and '#'+cap.split('#')[1])

    def paint(V, N, C):
        rr = np.hypot(V[:, 0], V[:, 1])/R
        streak = .5+.5*np.sin(np.arctan2(V[:, 1], V[:, 0])*38+3*waves(V, 5/R, seed))
        k = np.clip(rr**3*.9*(.55+.45*streak), 0, 1)
        return mix(base, lin('#b05ae0'), k)*(.82+.18*np.clip(waves(V, 6/R, seed+2), -1, 1))[:, None]
    rework(P, lambda V, N: .012*R*waves(V, 5/R, seed), paint)
    P.mat = 'gloss#ffffff'
    for i in ring(gills, 0):
        extr([(.16*R, .15*H), (.16*R, .02*H), (.5*R, -.03*H), (.88*R, -.14*H), (.95*R, -.1*H), (.9*R, .0*H), (.5*R, .12*H)], .012*R, (0, 0, z), 'glow#6ff0e0*.7', b=0)
    pr = spline(prof[:5], 6)
    for i in range(spots):
        a, k = i*2.4+seed, (.12+.8*math.sqrt((i+.5)/spots))
        j = int(k*.93*(len(pr)-1))
        p, d = pr[j], pr[min(j+1, len(pr)-1)]-pr[max(j-1, 0)]
        s = R*rand(.045, .085)
        with at(rot=(0, 0, math.degrees(a))):
            with at(p[0], 0, z+p[1]-.1*s, (0, math.degrees(math.atan2(-d[1], d[0])), 0)):
                lathe([(s, -.2*s), (s*.95, .14*s), (s*.55, .38*s), (0, .44*s)], m='glow#6ff0e0*1.1', seg=14)


@asset('nature', 'giant-mushroom-glowing', AL, 'fungus plant fantasy cave')
def _():
    mound(1.0, .12, 'soil#4a4038', 6)
    st = 'plaster'
    sk = lambda V, N, C: mix('#8a7f98', '#efe6d4', np.clip(V[:, 2]/1.3+.25*waves(V, 9, 3), 0, 1))
    limb([(0, 0, 0), (.05, 0, .5), (.03, 0, 1.1), (-.05, 0, 1.6), (0, 0, 2.25)], [.4, .25, .19, .17, .27], st, .06, 5, 4, 22, 5, sk)
    for i in ring(14, 0):
        tube([(.36, 0, .06), (.262, 0, .4), (.215, 0, .75)], [.02, .013, .004], 'plaster#d8ccc0', 6, 3)
    # hanging frilled veil
    def veil(u, v):
        a = u*TAU
        r = .2+.3*v**.8+.035*v*math.sin(a*11)
        return -.03+r*math.cos(a), r*math.sin(a), 1.74-.24*v**1.7+.03*v*math.sin(a*11+1.2)-.05*v*math.sin(3*a)
    sheet(veil, 90, 7, 'cloth#efe4d8', .012, soft=70)
    shroom(1.14, .56, 2.13, 'gloss#4a3fc0', gills=44, spots=22)
    for i in range(11):
        a = i*TAU/11+rand(-.15, .15)
        x, y, h = .98*math.cos(a), .98*math.sin(a), rand(.14, .34)
        tube([(x, y, 2.04), (x+.01, y, 2.04-h*.6), (x, y, 2.04-h)], .0045, 'glow#6ff0e0*.7', 5)
        ball(.02, (x, y, 2.03-h), 'glow#6ff0e0*1.1', s=(1, 1, 1.5), seg=10, rows=7)
    for k, (x, y, h, s) in enumerate(((.62, -.36, .55, .27), (-.58, -.38, .78, .3), (-.42, .56, .45, .22), (.76, .12, .3, .16), (-.2, -.62, .28, .15))):
        limb([(x*.92, y*.92, 0), (x*1.03, y, h*.55), (x*1.08, y*1.05, h+.03)], [.09*s/.27, .055*s/.27, .065*s/.27], 'plaster#d8d0c0', .08, 5, k, 12, 4)
        with at(x*1.08, y*1.05, h, (rand(-10, 10), rand(-10, 10), 0)):
            shroom(s, s*.62, 0, 'gloss#4a3fc0', gills=20, spots=8, seed=k+2, seg=30)
    # shelf fungus on the stem, moss and pebbles
    for a, z, s in ((-60, .62, .17), (-85, .8, .13), (150, .95, .15), (30, 1.15, .11)):
        with at(rot=(0, 0, a)):
            with at(.2, 0, z):
                sheet(lambda u, v: (s*(.15+.85*v)*math.sin(math.pi*u)**.6-.02, s*1.1*(.3+.7*v)*math.cos(math.pi*u), .02*math.sin(v*14)*v-.25*s*v*v), 18, 6, 'gloss#e87a4a', .022, soft=70)
    for i in range(16):
        a, r = i*2.4, rand(.45, .9)
        tuft(8, .14, .02, .07, 'leaf', (r*math.cos(a), r*math.sin(a), .06*(1-r)+.03), tint=('#1f5a5a', '#5ad0a0'))
    for i in range(7):
        a, r = i*2.1+.5, rand(.6, .95)
        rock(rand(.1, .2), rand(.08, .16), rand(.06, .1), (r*math.cos(a), r*math.sin(a), .02), 'stone#5a5866', sub=2, seed=i)


@asset('nature', 'pitcher-plant-alien', AL, 'plant flora carnivorous')
def _():
    mound(.62, .09, 'soil#4a4038', 3)
    # broad veined leaves
    for i in range(9):
        L, w, a = rand(.6, .8), rand(.17, .22), i*40+rand(-8, 8)
        with at(0, 0, .07, (0, 0, a)):
            def f(u, v, L=L, w=w):
                k = math.sin(min(1, u/.45)*math.pi/2)**.9 if u < .45 else max(0, 1-((u-.45)/.55)**2)**.75
                s = (2*v-1)
                y = s*(w/2*k+.012)
                return L*u*(1-.12*u), y+.01*math.sin(u*20)*s, .34*u-.52*u*u+.35*abs(y)+.012*math.sin(u*22+s)*abs(s)
            veined(f, 18, 8, 'leaf', .006, ('#23604e', '#9ae0b8'), 7, .005)
    for k, (a, h, s) in enumerate(((-80, .9, 1), (40, .65, .8), (160, .75, .85))):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        p = d*.35+[0, 0, .05]
        limb([(0, 0, .08), tuple(d*.16+[0, 0, .16]), tuple(d*.3+[0, 0, .1]), tuple(p+[0, 0, .06])], [.045, .034, .03, .05], 'leaf#3a7a6a', .1, 5, k, 12, 5)
        with at(*p, (-6, 0, a+90), s):
            spots = lambda V, N, C: mix(mix('#7a9a4a', '#c84a8a', np.clip(V[:, 2]/.55+.1*waves(V, 14, 4), 0, 1)), '#5a1a4a', np.clip(3*(waves(V, 34, 7)-.35), 0, 1)*np.clip(V[:, 2]/.3, 0, 1))
            lathe([(0, 0), (.08, .03), (.15, .18), (.16, .3), (.13, .48), (.12, .6), (.16, .71), (.19, .745), (.15, .7), (.1, .6), (.11, .3), (0, .25)], m='gloss', seg=44, sm=3, soft=70)
            rework(S.parts[-1], lambda V, N: .004*np.cos(np.arctan2(V[:, 1], V[:, 0])*16)*(np.hypot(V[:, 0], V[:, 1]) > .115)+.003*waves(V, 20, 2), spots)
            # lip: ribbed peristome dipping at the front, with inward teeth
            t = np.arange(64)*TAU/64
            rim = np.c_[.182*np.cos(t), .182*np.sin(t), .738+.03*np.sin(t)+.004*np.cos(2*t)]
            tube(rim, .03, 'gloss#f0d04a', 12, 0, True, flat=.75)
            for i in range(40):
                b = i*TAU/40
                with at(.182*math.cos(b), .182*math.sin(b), .738+.03*math.sin(b), (0, 0, math.degrees(b))):
                    tube([(.031, 0, -.008), (.022, 0, .018), (0, 0, .027), (-.022, 0, .018), (-.031, 0, -.004), (-.026, 0, -.04)], [.0035, .004, .004, .004, .0035, .001], 'gloss#d8562a', 6, 2)
            lathe([(0, .5), (.112, .5)], m='liquid#a8ff5a', seg=28)
            cyl(.111, .012, (0, 0, .486), 'glow#a8ff5a*.9', seg=28)
            for i in range(6):
                ball(rand(.008, .018), (rand(-.06, .06), rand(-.06, .06), .5), 'gem#d8ffa0', seg=10, rows=7)
            # lid with veins, held by a spur, and two wing frills down the front
            def lid(u, v):
                w_ = math.sin(math.pi*(u*.86+.14))**.7
                x = (2*v-1)*.19*w_
                return x, .185-.36*u, .77+.24*math.sin(.35+u*2.2)-.5*x*x/.19+.008*math.sin(u*24)*abs(2*v-1)
            veined(lid, 16, 10, 'leaf', .009, ('#7a2a6a', '#f08ac8'), 6, .006)
            tube([(0, .15, .6), (0, .2, .72), (0, .19, .84)], [.02, .017, .014], 'leaf#8a3a7a', 9)
            for q in sides():
                sheet(lambda u, v: (q*(.045+.022*v), -(np.interp(.08+.56*u, [0, .03, .18, .3, .48, .6, .71], [0, .08, .15, .16, .13, .12, .16])-.012+.05*v*(math.sin(math.pi*u)**.5)+.008*v*math.sin(u*50)), .08+.56*u), 40, 3, 'leaf#b8568a', .005)
            for q in range(5):
                ball(.012, (.05*(q-2), -.208, .71-.012*abs(q-2)*0), 'glow#a8ff5a*1.2', seg=10, rows=7)
    # young pitchers and grass
    for a, s in ((-20, .3), (110, .35), (215, .28)):
        c, d = math.cos(math.radians(a)), math.sin(math.radians(a))
        tube([(0, 0, .08), (.13*c, .13*d, .2), (.24*c, .24*d, .13), (.3*c, .3*d, .16), (.31*c, .31*d, .16+.5*s)], [.012, .012, .02, .05, .02], 'leaf#8aa84a', 10, 5)
    for i in range(12):
        a = i*2.4
        tuft(7, .16, .014, .05, 'leaf', (.48*math.cos(a), .48*math.sin(a), .03), tint=('#2a5a3a', '#8ac070'))


@asset('nature', 'crystal-flower-cluster', AL+' match-3', 'plant flora gem')
def _():
    rock(.78, .68, .2, m='stone#4a4660', sub=3)
    for i in range(16):
        a, r = i*2.4, rand(.22, .36)
        crystal(rand(.018, .035), rand(.07, .17), (r*math.cos(a), r*math.sin(a)*.9, .06), 'gem'+pick('#7a5af0', '#4ac0f0', '#f05a9a'), (rand(-35, 35), rand(-35, 35), 0))
    for k, (x, y, h, c, s) in enumerate(((0, 0, .78, '#7a5af0', 1.15), (.2, -.12, .5, '#f05a9a', .95), (-.21, .03, .57, '#4ac0f0', 1), (.03, .22, .42, '#f0a83a', .85), (-.08, -.22, .33, '#5ae0a0', .7))):
        limb([(x*.9, y*.9, .1), (x*1.15+.02, y*1.2, h*.4), (x*1.35-.01, y*1.35, h*.75), (x*1.5, y*1.5, h)], [.022, .014, .012, .018], 'leaf#4f8a88', .1, 5, k, 10, 5)
        with at(x*1.5, y*1.5, h, (y*50, -x*50+4, k*20)):
            for i in ring(5, .008, 36):
                leaf(.075*s, .032*s, (0, 0, -.012), 'leaf#4f8a88', (0, -20, 0), droop=.4, t=.003)
            for n, L, w, tl, m, st in ((8, .2, .036, 72, 'gem'+c, 0), (7, .17, .032, 48, 'gem'+c, 25), (5, .12, .025, 24, 'gem'+c, 10)):
                for i in ring(n, .012, st):
                    crystal(w*s, L*s, (0, 0, .0), m, (0, tl, 0), n=5, tip=.45, base=.35)
            for i in ring(6, .012, 0):
                rod((0, 0, 0), (.022*s, 0, .1*s), .0025, 'gold', .0018, 5)
                ball(.0065*s, (.023*s, 0, .105*s), 'glow#fff4d0*1.1', seg=10, rows=7)
            crystal(.014*s, .12*s, (0, 0, 0), 'glow#fff4d0*1.1', n=5)
        for j, s_ in enumerate((1, -1, 1)):
            z = h*(.3+.17*j)
            w = .05

            def f(u, v, L=.17):
                q = math.sin(min(1, u/.4)*math.pi/2) if u < .4 else max(0, 1-(u-.4)/.6)**.8
                y_ = (2*v-1)*(w/2*q+.003)
                return L*u, y_, .1*u-.15*u*u+.4*abs(y_)
            with at(np.interp(z, [.1, h], [x*.9, x*1.5]), np.interp(z, [.1, h], [y*.9, y*1.5]), z, (0, -22, s_*70+k*50+j*40)):
                veined(f, 10, 6, 'leaf', .003, ('#2f6a70', '#a0e8d8'), 5, .002)
    for i in range(10):
        a = i*2.4
        tuft(6, .09, .012, .04, 'leaf', (.3*math.cos(a), .27*math.sin(a), .09), tint=('#2a5a60', '#7ad0c0'))
    # fallen shards
    for i in range(7):
        a = i*.9+.3
        crystal(.016, .07, (.42*math.cos(a), .38*math.sin(a), .012), 'gem'+pick('#7a5af0', '#f05a9a', '#4ac0f0'), (90, 0, rand(0, 360)))


@asset('nature', 'tentacle-weed-purple', AL+' survival-horror', 'plant flora creepy')
def _():
    mound(.85, .09, 'soil#3a3440', 8, moss_=('#2f2450', '#7a5aa8'), dead=('#3a2030', '#8a5470'), clear=.55)
    fl = lambda V, N, C: mix('#3a1f4a', '#a85ac0', np.clip(.35+.5*waves(V, 11, 3)+.7*V[:, 2], 0, 1))
    lathe([(0, 0), (.55, 0), (.42, .13), (.27, .24), (.2, .3), (.13, .29), (.09, .2), (0, .17)], m='leather', seg=44, sm=3, soft=70)
    rework(S.parts[-1], lambda V, N: .03*np.cos(np.arctan2(V[:, 1], V[:, 0])*9+1.2*waves(V, 3, 2))*np.clip((np.hypot(V[:, 0], V[:, 1])-.1)/.2, 0, 1)+.012*waves(V, 14, 5), fl)
    for i in range(20):
        a = i*TAU/20
        rod((.15*math.cos(a), .15*math.sin(a), .285), (.07*math.cos(a), .07*math.sin(a), .26+.03*(i % 2)), .014, 'bone#e8dcc0', .001, 7)
    ball(.085, (0, 0, .2), 'glow#d8a0ff*.9', s=(1, 1, .5), seg=20, rows=10)
    for i in range(11):
        a = i*2.4
        d = np.array([math.cos(a), math.sin(a), 0])
        n = np.array([-d[1], d[0], 0])*(1 if i % 2 else -1)
        h = rand(.75, 1.5)
        q = spline([d*.17+[0, 0, .1], d*.3+[0, 0, h*.35], d*.24+n*.13+[0, 0, h*.7], d*.4+n*.07+[0, 0, h], d*.56-n*.05+[0, 0, h*.97], d*.6-n*.12+[0, 0, h*.84], d*.52-n*.13+[0, 0, h*.8]], 7)
        r = np.interp(np.linspace(0, 1, len(q)), [0, .15, .6, 1], [.085, .058, .032, .006])
        limb(q, list(r), 'leather', .1, 6, i, 12, 0, lambda V, N, C: mix('#3f2150', '#c878d8', np.clip(.12+.75*V[:, 2]/h+.25*waves(V, 18, i), 0, 1)))
        # suckers along the inner side, in pairs, with glowing throats
        T = np.gradient(q, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        P = []
        for j in range(5, len(q)-3, 2):
            o = -d-T[j]*np.dot(-d, T[j])
            o /= np.linalg.norm(o)+1e-9
            b = np.cross(T[j], o)
            for s in sides():
                e = o*.8+b*s*.6
                P.append((q[j]+e*r[j]*.93, e, r[j]))
        stamp(lambda: lathe([(.38, -.1), (.4, .18), (.29, .24), (.2, .06)], m='leather#e0a8d0', seg=8), P)
        stamp(lambda: lathe([(.21, .1), (0, .14)], m='glow#d8a0ff*.9', seg=8), P)
    for i in range(14):
        a = i*2.4+.4
        r = rand(.5, .75)
        x, y = r*math.cos(a), r*math.sin(a)
        if i % 3:
            tuft(6, .15, .013, .06, 'leaf', (x, y, .03), tint=('#2a2440', '#8a5ab0'))
        else:
            tube([(x, y, 0), (x+.02, y, .1), (x+.06, y+.02, .15), (x+.08, y+.02, .11)], [.022, .015, .01, .004], 'leather#8a4aa8', 9, 4)


@asset('nature', 'pod-plant-hatching', AL+' survival-horror tower-defense', 'egg alien flora')
def _():
    mound(.78, .12, 'soil#4a4038', 5)
    roots(9, .2, .62, .07, 'bark#5a6a44', 3, .12)
    fl = lambda V, N, C: mix(mix('#3a4a2a', '#9ab85a', np.clip(.45+.5*waves(V, 8, 3)+.3*V[:, 2], 0, 1)), '#b8486a', np.clip((V[:, 2]-.72)*3.2, 0, .85))
    lathe([(0, .05), (.2, .08), (.32, .28), (.345, .5), (.3, .74), (.215, .92), (.15, .955), (.17, .85), (.19, .7), (.2, .4), (0, .3)], m='leather', seg=48, sm=3, soft=70)
    rework(S.parts[-1], lambda V, N: (.016*np.abs(np.cos(np.arctan2(V[:, 1], V[:, 0])*4+.5*waves(V, 4, 6)))**.5+.007*waves(V, 22, 5))*(np.hypot(V[:, 0], V[:, 1]) > .2), fl)
    for i in ring(8, 0, 22.5):
        tube([(.24, .02, .12), (.345, .0, .36), (.358, -.02, .56), (.3, .0, .78), (.22, 0, .92)], [.012, .012, .01, .009, .005], 'bark#6a7a3a', 7, 4)
        tube([(.355, -.015, .5), (.34, .07, .58), (.3, .11, .68)], [.007, .005, .002], 'bark#6a7a3a', 5, 3)
    # four thick petals peeling back, fleshy and vein-ribbed inside, toothed at the edge
    for i in ring(4, 0, 45):
        def f(u, v):
            w = .2*math.sin(math.pi*(.28+.7*u))**.75*(1-.25*u)
            s = 2*v-1
            x, z = np.interp(u, np.linspace(0, 1, 7), [.17, .2, .26, .34, .42, .48, .5]), np.interp(u, np.linspace(0, 1, 7), [.88, .98, 1.06, 1.1, 1.08, 1.0, .9])
            c = (1-s*s)
            return x-.05*(1-c)*(1-u), s*w, z+.055*(1-c)*(1-.2*u)+.012*math.sin(u*18)*abs(s)**2
        veined(f, 20, 12, 'leather', .03, ('#7a2a4a', '#f08a90'), 6, .008)
        for s in sides():
            for q in np.linspace(.2, .85, 6):
                p, o = np.array(f(q, .5+.5*s)), np.array(f(q, .5+.38*s))
                e = p-o
                rod(tuple(p-e*.2), tuple(p+e*.9+[0, 0, .035]), .011, 'bone#e8e0b0', .001, 6)
    cyl(.186, .02, (0, 0, .72), 'glow#c8ff4a*1.2', seg=30)
    for i in range(16):
        a, r = i*2.4, .16*math.sqrt(i/16)
        s = rand(.025, .05)
        ball(s, (r*math.cos(a), r*math.sin(a), .74), 'gem#d8ff7a', s=(1, 1, .8), seg=14, rows=9)
    # hatchling: a slick larva rising from the slime
    sculpt([((0, 0, .72), (0, -.02, .92), .075, .06, '#b8d860'), ((0, -.02, .92), (0, -.07, 1.02), .06, .072, '#cfe87a'), ((0, -.1, 1.0), (0, -.14, .975), .04, .028, '#e0f090')], .03, 44, 'gloss', lambda V, N: .004*np.sin(V[:, 2]*190)*(V[:, 2] < .95))
    eyes(.042, -.118, 1.045, .019, 'black')
    for s in sides():
        tube([(s*.03, -.05, 1.08), (s*.06, -.06, 1.16), (s*.09, -.1, 1.19)], [.009, .006, .004], 'gloss#b8d860', 7)
        ball(.012, (s*.092, -.103, 1.192), 'glow#c8ff4a*1.2', seg=10, rows=7)
    for i in range(16):
        a, z = i*2.4, .2+.55*(i/16)
        r = np.interp(z, [.08, .28, .5, .74, .92], [.2, .33, .358, .315, .22])
        with at(r*math.cos(a), r*math.sin(a), z):
            ball(.03, m='glow#c8ff4a*.9', s=(1, 1, .8), seg=12, rows=8)
            torus(.03, .009, m='leather#5a6a34', axis='z', rot=(0, 90, math.degrees(a)), seg=16, seg2=6)
    # slime strings and small unopened pods
    for a in (20, 110, 200, 290):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        tube([(.3*c, .3*s, 1.04), (.24*c, .24*s, .9), (.12*c, .12*s, .74)], [.008, .004, .009], 'gem#d8ff7a', 6, 3)
    for a, k in ((-30, .13), (75, .1), (190, .12)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        with at(.6*c, .6*s, .02, (12*s, 12*c, a)):
            lathe([(0, 0), (.6*k, .05*k), (k, .8*k), (.75*k, 1.7*k), (.2*k, 2.2*k), (0, 2.25*k)], m='leather#8aa04a', seg=24, sm=3, flute=(6, .08))
            for j in ring(3, 0):
                tube([(.72*k, 0, .1*k), (1.05*k, 0, .8*k), (.78*k, 0, 1.7*k)], .008, 'bark#6a7a3a', 6, 3)


@asset('nature', 'fern-giant-prehistoric', AL+' walking-sim', 'plant jungle jurassic')
def _():
    mound(.6, .1, 'soil#4a3a2a', 3)
    roots(7, .16, .42, .05, 'bark#4a3626', 9, .09)
    limb([(0, 0, 0), (.02, 0, .4), (0, 0, .82)], [.17, .125, .15], 'bark#5a4430', .1, 5, 2, 18, 5)
    # overlapping leaf-base scars in a spiral, then the fibrous crown
    for i in range(46):
        a, z = i*2.4, .1+.68*i/46
        with at(.004, 0, z, (0, 0, math.degrees(a))):
            hull([(.09, -.034, -.035), (.09, .034, -.035), (.1, 0, .06), (.155, -.022, -.015), (.155, .022, -.015), (.172, 0, .03), (.12, 0, .075)], 'bark'+pick('#5a4430', '#4a3626', '#6a5238'), .004)
    for i in range(20):
        a = i*2.4
        rod((.1*math.cos(a), .1*math.sin(a), .72), (.17*math.cos(a), .17*math.sin(a), .9+rand(-.03, .05)), .006, 'fur#9a7a48', .001, 5)
    for i in range(15):
        a = i*2.4
        d = np.array([math.cos(a), math.sin(a), 0])
        n = np.array([-d[1], d[0], 0])*rand(-.12, .12)
        k = 1-.32*(i/15)
        z = .05*i
        plume(spline([d*.05+[0, 0, .78], d*.45*k+[0, 0, 1.18+z*.7], d*.95*k+n+[0, 0, 1.22+z], d*1.35*k+n*1.8+[0, 0, .98+z], d*1.55*k+n*2.2+[0, 0, .72+z]], 3), .29, 34, 'leaf', ('#2a5f2a', '#9ad058'), .03, .35, .3, (.022, .003), 'leaf#6a8a3a')
    # unfurling fiddleheads with curled tips
    for i in range(5):
        a = i*2.1+.4
        with at(.05*math.cos(a), .05*math.sin(a), .8, (0, 0, math.degrees(a))):
            t = np.linspace(0, 2.3*TAU, 34)
            R = .085*(1-t/(2.55*TAU))
            H = .38+.05*(i % 3)
            q = np.vstack([[(0, 0, 0), (.0, 0, H*.5), (.01, 0, H*.85)], np.c_[.1-R*np.cos(t), .0*t, H+R*np.sin(t)]])
            tube(q, list(np.interp(np.linspace(0, 1, len(q)), [0, .1, 1], [.022, .019, .006])), 'leaf#9ab84a', 8, 0)
            stamp(lambda: rod((0, 0, 0), (0, 0, .02), .003, 'fur#b8905a', .0006, 4), [((x+.016*c, y, z), (c, s, .2)) for (x, y, z), c, s in zip(q[3:26:2], np.cos(np.arange(12)*2.), np.sin(np.arange(12)*2.))])
    for i in range(10):
        a = i*2.4
        tuft(8, .16, .02, .06, 'leaf', (.38*math.cos(a), .38*math.sin(a), .05), tint=('#2f5a2a', '#8ab850'))


@asset('nature', 'coral-reef-colourful', AL+' fishing', 'underwater sea plant')
def _():
    rock(1.55, 1.15, .32, m='stone#7a7468', cuts=16, sub=4)
    # staghorn corals: knobbly limbs with pale growing tips
    for x, y, c, h, n, sd in ((-.45, .12, '#e8504a', .72, 7, 1), (.45, .17, '#f0a03a', .6, 6, 2)):
        with at(x, y, .16):
            k = len(S.parts)
            tips = branches(h, .055, 1, n, m='leather'+c, spread=38, up=.7, gnarl=.05, start=.2, ratio=.65)
            for p in S.parts[k:]:
                rework(p, lambda V, N: .006*waves(V, 34, sd), lambda V, N, C: mix(c, '#fff0d8', np.clip((V[:, 2]-h*.75)*1.8+.25*waves(V, 30, sd), 0, .75)))
                p.mat = 'leather#ffffff'
            for t in tips:
                p = np.asarray(t[0] if isinstance(t, (tuple, list)) else t, float)
                ball(.017, tuple(p[:3]), 'leather#fff0d8', seg=10, rows=7)
    # sea fan: branching lattice in a fan outline
    with at(.02, .3, .22, (4, 0, 6)):
        g = np.random.default_rng(5)

        def grow(p, a, L, r, lv):
            q = [p]
            for i in range(3):
                a += g.uniform(-.13, .13)
                q.append(q[-1]+np.array([math.sin(a), .0, math.cos(a)])*L/3)
            tube([tuple(v) for v in q], [r, r*.75], 'leather#a84ac0', 5, 2, flat=.8)
            if lv:
                for s in sides():
                    grow(q[-1], a+s*g.uniform(.24, .42), L*.82, r*.75, lv-1)
                if lv > 2:
                    grow(q[-1], a+g.uniform(-.1, .1), L*.8, r*.7, lv-2)
        grow(np.array([0, 0, -.05]), 0, .2, .02, 4)
    # brain coral with meandering grooves
    blob(.21, (-.17, -.3, .28), 'leather', (1.2, 1, .75), n=.03, freq=2, sub=4)
    rework(S.parts[-1], lambda V, N: .012*np.tanh(3*np.sin(14*waves(V, 5, 3))), lambda V, N, C: mix('#a87a1a', '#f8e070', .5+.5*np.tanh(3*np.sin(14*waves(V, 5, 3)))))
    # tube sponges
    for i in range(10):
        a = i*2.4
        x, y, h = .12+.13*math.cos(a), -.24+.11*math.sin(a), rand(.16, .4)
        with at(x, y, .17, (rand(-9, 9), rand(-9, 9), 0)):
            lathe([(0, 0), (.033, 0), (.04, h*.4), (.047, h*.9), (.048, h), (.036, h+.004), (.028, h*.8), (0, h*.6)], m='leather', seg=20, sm=2, soft=70)
            rework(S.parts[-1], lambda V, N: .003*waves(V, 60, i), lambda V, N, C: mix('#1f7a80', '#8af0d0', np.clip(V[:, 2]/h+.2*waves(V, 40, i), 0, 1)))
    # table coral
    with at(.62, -.18, .2, (0, 6, 0)):
        lathe([(0, 0), (.05, 0), (.03, .1), (.07, .17), (.2, .215), (.21, .23), (.15, .24), (0, .235)], m='leather', seg=36, sm=2, soft=70)
        rework(S.parts[-1], lambda V, N: .006*waves(V, 26, 3), lambda V, N, C: mix('#2f6ac0', '#a8d8ff', np.clip(np.hypot(V[:, 0], V[:, 1])/.2-.3+.2*waves(V, 30, 2), 0, 1)))
        stamp(lambda: lathe([(.011, 0), (.009, .022), (.005, .022), (0, .012)], m='leather#a8d8ff', seg=7), [((r*math.cos(a), r*math.sin(a), .234), (0, 0, 1)) for r, a in ((.2*math.sqrt(i/60)*.93, i*2.4) for i in range(60))])
    # anemone with tentacles and a clownfish in it
    with at(-.52, -.3, .19):
        lathe([(0, 0), (.09, 0), (.07, .05), (.1, .09), (.07, .11), (0, .1)], m='leather#c85a8a', seg=24, sm=2)
        for i in range(34):
            a, r = i*2.4, .09*math.sqrt(i/34)
            c, s = math.cos(a), math.sin(a)
            k = rand(.8, 1.2)
            w = rand(-.02, .02)
            tube([(r*c, r*s, .1), (r*1.5*c+w, r*1.5*s, .16*k), (r*2.0*c, r*2.0*s+w, .21*k)], [.0085, .007, .0085], 'leather#f8a0c0', 6, 2)
            ball(.0105, (r*2.0*c, r*2.0*s+w, .213*k), 'leather#fde0ea', seg=8, rows=6)
    with at(-.38, -.45, .5, (0, 0, 65)):
        L = .17
        n0 = len(S.parts)
        ball(.5*L, m='gloss', s=(.36, 1, .52), seg=28, rows=18)

        def stripe(V, N, C):
            t = V[:, 1]/(.5*L)
            w = np.clip(1.6-np.abs(t+.45)*11, 0, 1)+np.clip(1.6-np.abs(t-.1-1.5*V[:, 2])*10, 0, 1)+np.clip(1.6-np.abs(t-.72)*13, 0, 1)
            e = np.clip(2.3-np.abs(t+.45)*11, 0, 1)+np.clip(2.3-np.abs(t-.1-1.5*V[:, 2])*10, 0, 1)+np.clip(2.3-np.abs(t-.72)*13, 0, 1)
            return mix(mix('#f0701a', '#101014', e), '#ffffff', w)
        rework(S.parts[n0], None, stripe)
        for pts in (spline([(.07, .02), (.12, .05), (.13, .02), (.125, -.03), (.12, -.05), (.07, -.02)], 3, True), spline([(-.04, .035), (.0, .062), (.035, .05), (.05, .03)], 3, True), spline([(-.0, -.035), (.03, -.058), (.045, -.03)], 3, True)):
            extr(pts, .004, m='gloss#f0701a', plane='yz', b=.001)
        for s in sides():
            leaf(.04, .035, (s*.025, -.02, -.008), 'gloss#f0701a', (0, 20*s, 65 if s > 0 else 115), droop=.1, t=.002)
            ball(.0095, (s*.0185, -.062, .012), 'black', seg=10, rows=7)
    # starfish, urchin, kelp, shells
    with at(.33, -.47, .19, (14, 0, 10)):
        n0 = len(S.parts)
        sculpt([((0, 0, 0), (.085*math.cos(a), .085*math.sin(a), 0), .024, .01) for a in np.arange(5)*TAU/5+.3], .014, 44, 'leather', lambda V, N: .002*np.clip(waves(V, 150, 3), 0, 1), lambda V, N, C: mix('#e8622a', '#ffd890', np.clip(1.5*waves(V, 150, 3)-.3, 0, 1)))
    with at(.0, -.5, .2):
        ball(.035, m='black', seg=16, rows=10)
        for i in range(46):
            z = 1-1.55*(i+.5)/46
            q = math.sqrt(1-z*z)
            d = np.array([q*math.cos(i*2.4), q*math.sin(i*2.4), z])
            rod(tuple(d*.03), tuple(d*.092), .0035, 'gloss#3a2050', .0005, 4)
    for i in range(6):
        x, y = -.05+.1*i-.35, .42+.05*math.sin(i*2)
        h = rand(.5, .85)
        w = .035
        def kelp(u, v, x=x, y=y, h=h, i=i):
            return x+.05*math.sin(u*5+i)+(v-.5)*w*math.sin(math.pi*(.1+.85*u))**.6*(1+.0*v), y+.03*math.sin(u*7+i)+.012*math.sin(u*40)*(v-.5), .1+h*u
        sheet(kelp, 26, 2, 'leaf#6a8a2a', .003)
    for i in range(14):
        x, y = .3+rand(-.12, .1), .02+rand(-.1, .08)
        h = rand(.12, .2)
        tube([(x, y, .18), (x+.02*math.sin(i), y, .18+h*.6), (x+.05*math.sin(i*2), y, .18+h)], [.011, .009, .006], 'leather#f08ab0', 6)
        ball(.013, (x+.05*math.sin(i*2), y, .18+h), 'leather#fbd0e0', seg=9, rows=6)


@asset('nature', 'vine-wall-overgrown', AL+' dungeon-crawler', 'ivy ruin plant jungle')
def _():
    # weathered masonry: every block chipped on its own, dark mortar behind
    tops = {}
    for r in range(6):
        off = .15 if r % 2 else 0
        for c in range(4):
            if r > 3 and c > 3-(r-3):
                continue
            w = .6 if c+(r % 2) else .3
            x = -1.05+c*.62+off
            box(w+rand(-.012, .004), .4+rand(-.035, .03), .33, (x, rand(-.012, .012), r*.345), 'stone'+pick('#8a8578', '#7f7c72', '#96907f', '#848878'), (0, 0, rand(-1.2, 1.2)), b=.03)
            tops[r] = x+w/2
    for r in range(1, 6):
        if r in tops:
            box(tops[r]+1.12, .3, .03, ((tops[r]-1.18)/2, 0, r*.345-.02), 'soil#4a463c', b=0)
    for i in range(9):
        a = rand(.0, 1.3)
        rock(rand(.12, .28), rand(.1, .24), rand(.1, .17), (.5+a*.6, rand(-.55, .5), .03), 'stone#8a8578', sub=2, seed=i)
    # creepers with side shoots and two-tone lobed leaves
    V0 = []
    for i in range(10):
        x = -1.2+i*.245
        h = 2.05 if x < -.1 else (1.65 if x < .45 else 1.25)
        h *= rand(.75, 1)
        q = [(x+.1*math.sin(z*3+i)+.05*math.sin(z*9+i*2), -.225-.015*math.sin(z*5), z) for z in np.linspace(.0, h, 11)]
        limb(q, [.026, .017, .006], 'bark#5a4a30', .14, 5, i, 8, 2)
        Q = spline(q, 4)
        for j, p in enumerate(Q[2:]):
            if rand() < .8:
                s = 1 if j % 2 else -1
                V0.append((p, rand(.085, .15), s, rand(-35, 35)))
        for j in (12, 24, 33):
            p = Q[j]
            s = 1 if (i+j) % 2 else -1
            e = [tuple(p), tuple(p+[s*.09, -.03, .05]), tuple(p+[s*.18, -.02, .03]), tuple(p+[s*.25, -.03, -.05])]
            tube(e, [.009, .006, .003], 'bark#6a5a38', 5, 3)
            for t in spline(e, 3)[2:]:
                V0.append((t, rand(.07, .12), pick(-1, 1), rand(-40, 40)))
    o = spline([(0, 0), (.16, -.3), (.38, -.46), (.5, -.26), (.74, -.3), (.78, -.1), (1, 0), (.78, .1), (.74, .3), (.5, .26), (.38, .46), (.16, .3)], 1, True)
    ring_ = np.array(o)
    V, F, C = [], [], []
    for p, k, s, a in V0:
        n = sum(map(len, V))
        c1 = lin(pick('#2f6a2c', '#417f34', '#58983e', '#35702f'))
        th = math.radians(-90+s*52+a)
        cu = rand(.1, .32)
        tl = rand(.35, .9)
        pts = np.vstack([[(.42, 0)], ring_])
        lx, ly = pts[:, 0]*k, pts[:, 1]*k*.95
        out = tl*lx*.6+cu*np.abs(ly)*-.9-.5*lx*lx/k*.5
        W = np.c_[p[0]+lx*math.cos(th)-ly*math.sin(th), p[1]-.019-out, p[2]+lx*math.sin(th)+ly*math.cos(th)]
        V.append(W)
        m = len(ring_)
        for i in range(m):
            F.append((n, n+1+i, n+1+(i+1) % m))
        t = np.r_[.95, np.full(m, .15)]
        t[1] = t[1+m//2] = .9
        C.append(c1+(lin('#b8d880')-c1)*(t*.55)[:, None])
    emit(np.vstack(V), F, 'leaf#ffffff', soft=60, tint=np.vstack(C))
    for i in range(9):
        x, z = rand(-1.1, .3), rand(.35, 1.75)
        with at(x, -.29, z, (90, 0, rand(-20, 20))):
            for j in ring(5, .006, i*20):
                leaf(.055, .042, (0, 0, 0), 'cloth#f0609a', (0, -28, 0), droop=.6, fold=.2, t=.0015)
            for j in ring(4, .005):
                rod((0, 0, 0), (.006, 0, .03), .0014, 'gloss#f8d84a', .002, 5)
            ball(.008, (0, 0, .004), 'gloss#f8d84a', seg=10, rows=7)
    # moss cushions on ledges, ferns and grass at the foot
    for i in range(16):
        r = i % 6
        if r not in tops:
            continue
        x = -1.25+(tops[r]+1.2)*rand(.05, .95)
        n0 = len(S.parts)
        blob(rand(.05, .11), (x, -.19, r*.345+.335), 'leaf#5f8a34', (1.5, .55, .35), n=.2, freq=3, sub=2)
        rework(S.parts[n0], lambda V, N: .005*waves(V, 110, i))
    for i in range(12):
        tuft(13, .3, .018, .08, at_=(-1.25+i*.21, -.3-.06*(i % 3), 0))
    for x in (-.95, .15, .75):
        for j in range(6):
            a = -160+j*28
            d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
            b = np.array([x, -.34, 0])
            plume([b, b+d*.14+[0, 0, .2], b+d*.3+[0, 0, .16]], .07, 13, 'leaf', ('#2f6a2f', '#90c858'), .014, .3, .3, (.006, .002))


@asset('nature', 'thorn-bramble-barrier', AL+' tower-defense dungeon-crawler', 'hazard plant spikes')
def _():
    mound(1.42, .07, 'soil#4a3c34', 4, sy=.4)
    paint = lambda V, N, C: mix('#3a2430', '#8a5a5a', np.clip(.4+.6*waves(V, 16, 5)+.15*V[:, 2], 0, 1))
    for i in range(10):
        q = [(-1.2+rand(0, .5), rand(-.3, .3), -.02)]
        for k in range(4):
            q.append((-1.0+k*.55+rand(-.2, .2), rand(-.35, .35), rand(.2, 1.1)))
        q.append((1.2-rand(0, .4), rand(-.3, .3), -.02))
        r = rand(.03, .06)
        P = spline(q, 6)
        limb(P, [r*1.15, r*.85, r*1.15], 'bark', .22, 5, i, 9, 0, paint)
        T = np.gradient(P, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        # curved rose thorns on swollen bases
        for j in range(2, len(P)-2, 2):
            d = S.rng.normal(size=3)
            d -= T[j]*d.dot(T[j])
            d /= np.linalg.norm(d)
            b = P[j]+d*r*.7
            L = r*rand(2.2, 3.4)
            tube([tuple(b), tuple(b+d*L*.35+T[j]*L*.04), tuple(b+d*L*.75+T[j]*L*.17), tuple(b+d*L+T[j]*L*.42)], [r*.62, r*.36, r*.17, .0006], 'bone#d8b090', 6, 1)
        for j in range(5, len(P)-4, 7):
            d = S.rng.normal(size=3)
            d[2] = abs(d[2])
            d /= np.linalg.norm(d)
            e = P[j]+d*.16
            tube([tuple(P[j]), tuple(P[j]+d*.09+T[j]*.02), tuple(e)], [.009, .006, .004], 'bark#6a4a4a', 6, 3)
            a = math.degrees(math.atan2(d[1], d[0]))
            for s, k in ((0, 1), (55, .8), (-55, .8)):
                leaf(.13*k, .07*k, tuple(P[j]+d*(.16 if s == 0 else .11)), 'leaf'+pick('#5a3a4a', '#4a5a34', '#6a6a3a'), (0, -10, a+s), droop=.4, t=.002, n=5)
    # berry clusters and dead leaves on the ground
    for i in range(9):
        x, y, z = rand(-.9, .9), rand(-.3, .3), rand(.35, .95)
        tube([(x, y, z+.12), (x, y, z+.05)], .0035, 'bark#6a4a4a', 5, 0)
        for j in range(13):
            a, e = j*2.4, 1-2*(j+.5)/13
            c = math.sqrt(1-e*e)
            ball(.0165, (x+.027*c*math.cos(a), y+.027*c*math.sin(a), z+.03*e), 'gloss#8a1f42', seg=8, rows=5)
    for i in range(14):
        leaf(.11, .06, (rand(-1.2, 1.2), rand(-.42, .42), .02), 'leaf'+pick('#7a4a2a', '#8a6a3a'), (rand(-15, 15), -8, rand(0, 360)), droop=.15, t=.002)
