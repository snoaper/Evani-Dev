"""Batch 5: hexagonal terrain tiles, monsters, construction machines, electronics and flowers."""
from batch_05kit import *  # noqa: F401,F403

HX = '4x-strategy digital-board-game turn-based-wargame auto-battler'


def inhex(k=.8):
    while True:
        x, y = rand(-1, 1), rand(-1, 1)
        if abs(y) < .866*k and abs(y)*.577+abs(x) < k:
            return x, y


def conifer(x, y, z, h, m='#2f5f35'):
    cyl(h*.05, h*.3, (x, y, z), 'bark', seg=7)
    for i in range(3):
        lathe([(0, 0), (h*(.26-.06*i), -h*.02), (h*.02, h*.36), (0, h*.38)], (x, y, z+h*(.2+.22*i)), 'leaf'+m, 9, flute=(5, .06), rot=(0, 0, i*30))


# ---- hexagonal tiles, 2 m corner to corner
GR = 'leaf#ffffff'


@asset('nature', 'hex-tile-grassland', HX, 'tile terrain hexagon meadow')
def _():
    z = hexbase()
    relief = lambda X, Y: .06*np.exp(-((X+.3)**2+(Y-.3)**2)/.16)+.045*np.exp(-((X-.45)**2+(Y+.2)**2)/.1)+.012*smooth(np.c_[X, Y, X*0], 3, 2)+.012  # noqa: E731
    ground(lambda X, Y: (relief(X, Y), lawn(X, Y)), 24)
    top = lambda x, y: z+float(relief(np.array([x]), np.array([y]))[0])*min(1, max(0, (1-hexdist(x, y))/.12))  # noqa: E731
    for r, s in ((.9, .075), (.88, .11)):
        for _ in range(26):
            x, y = inhex_(r, ((.42, -.28, .17),))
            grass(68, .16, s, .010, (x, y, top(x, y)-.006), ('#3f6a26', '#a4c45a'), clump=6)
    # wild flowers in drifts
    it, st = [], []
    for cx, cy, c, e, n in ((-.45, -.3, '#f6f2ea', '#f0c030', 26), (.3, .42, '#e8506a', '#3a1a20', 20), (.05, -.6, '#f4d23a', '#d8902a', 22), (-.6, .25, '#8a7ae0', '#f4e6a0', 18), (.72, .1, '#f6f2ea', '#f0c030', 10)):
        for _ in range(n):
            x, y = cx+S.rng.normal(0, .1), cy+S.rng.normal(0, .08)
            if hexdist(x, y) > .93:
                continue
            b = top(x, y); h = rand(.07, .13); q = np.array([x+rand(-.02, .02), y+rand(-.02, .02), b+h])
            st.append(((x, y, b-.01), q)); A = facing((rand(-.5, .5), rand(-.7, .2), 1), rand(0, 6))
            it.append((q, A, rand(.018, .026), c)); it.append((q+A[:, 2]*.004, A, .006, e))
    strew(star_flower(6, w=.3), it)
    for p, q in st:
        rod(p, tuple(q), .0018, 'leaf#5a8a34', seg=3)
    for x, y, a, b, c in ((.42, -.28, .24, .19, .17), (.57, -.36, .12, .1, .08), (.31, -.41, .09, .08, .05)):
        rock(a, b, c, (x, y, top(x, y)-.02), 'stone#8f8a80', sub=3)
    moss(.07, (.41, -.25, .36), (1, .8, .3))
    for x, y in ((-.18, -.05), (.12, .08), (-.75, -.12)):
        foliage([(np.array([x, y, top(x, y)+.03]), 0)], .06, 40, .05, .03, tint=('#3a6a2a', '#8ab84a'))


@asset('nature', 'hex-tile-forest', HX, 'tile terrain hexagon trees woods')
def _():
    z = hexbase()
    ground(lambda X, Y: (.03+.03*smooth(np.c_[X, Y, X*0], 2.4, 2), lawn(X, Y, 2.6, '#3a4f22', '#5f7f34', '#6b5230')), 22)
    T = ((-.5, .12, .95), (-.12, .47, 1.12), (.34, .3, .98), (.62, -.12, .78), (-.36, -.42, .7), (.7, .34, .62), (-.74, -.12, .56), (-.52, .52, .8), (.24, .66, .66))
    for i, (x, y, h) in enumerate(T):
        fir(x, y, z+.01, h*rand(.95, 1.08), (('#1c4024', '#5a8a48'), ('#22482e', '#6a9a5a'), ('#1f4430', '#4f8a5a'))[i % 3])
    for x, y, h in ((.1, -.1, .62), (.36, -.52, .5)):
        P = [(x, y, z), (x+.015, y, z+h*.35), (x-.01, y+.01, z+h*.7)]
        tube(P, [.036, .026, .014], 'wood#6b5138', 9, 4)
        for i in range(5):
            a = i*1.257+x; tube([(x+.005, y, z+h*(.42+.06*i)), (x+.12*math.cos(a), y+.12*math.sin(a), z+h*(.62+.06*i))], [.011, .004], 'wood#6b5138', 5, 0)
        foliage([(np.array([x+.12*math.cos(i*1.26), y+.12*math.sin(i*1.26), z+h*(.68+.05*(i % 3))]), 0) for i in range(5)]+[(np.array([x, y, z+h*.92]), 0)], .13, 330, .024, .016, tint=('#3a6a1f', '#a4c04a'))
    # fallen mossy log, mushrooms, ferns, stones
    with at(-.02, -.5, z+.055, (0, 0, 24)):
        cyl(.045, .42, m='wood#5a4634', axis='x', seg=13, r2=.038); cyl(.034, .424, m='wood#b08a5a', axis='x', seg=13); rod((.06, 0, .02), (.1, -.05, .09), .012, 'wood#5a4634', .006, 6)
    moss(.1, (-.06, -.51, z+.12), (1.2, .5, .3)); moss(.05, (.1, -.45, z+.12), (1, .6, .3))
    for x, y, s in ((-.62, -.28, 1), (-.57, -.31, .75), (-.65, -.33, .6), (.16, -.4, .7), (.5, -.35, .9), (.54, -.38, .6)):
        with at(x, y, z+.015, s=s):
            lathe([(.013, 0), (.009, .03), (.011, .05), (0, .05)], m='leaf#efe6d2', seg=8); lathe([(.012, .044), (.034, .044), (.036, .05), (.024, .066), (0, .073)], m='gloss#b8321e', seg=14, sm=2); [ball(.0042, (.023*math.cos(a), .023*math.sin(a), .066), 'leaf#f4efe2', seg=5, rows=3) for a in np.arange(5)*1.257]
    for i in range(12):
        x, y = inhex_(.9, [(a, b, .08) for a, b, _ in T]); nf = 6
        C = np.tile([x, y, z+.02], (nf, 1)); A = np.arange(nf)*TAU/nf+rand(0, 1)
        U = np.c_[np.cos(A), np.sin(A), 0*A+.8]; cards(C, U, np.c_[-np.cos(A)*.6, -np.sin(A)*.6, 0*A+1], .11, .05, 'needles#ffffff', np.array([lin(pick('#5a8a30', '#7aa844'))]*nf), .7)
    for i in range(16):
        x, y = inhex_(.95); grass(16, .06, .06, .008, (x, y, z+.01), ('#34521e', '#7a9a44'), clump=4)
    for i in range(6):
        x, y = inhex_(.9); rock(rand(.05, .09), rand(.05, .08), rand(.03, .06), (x, y, z), 'stone#7f7a70', sub=2)


@asset('nature', 'hex-tile-mountain', HX, 'tile terrain hexagon peak snow')
def _():
    S.budget = 34000
    z = hexbase(strata=(('#55524c', .4), ('#666259', .33), ('#74705f', .27)))
    PK = ((.02, .12, 1.12, .62), (-.44, -.16, .62, .42), (.45, -.14, .7, .44), (.3, .5, .55, .36), (-.38, .46, .6, .36))

    def h_(X, Y):
        P = np.c_[X, Y, X*0]
        w = .11*smooth(P, 3.2, 4); v = .11*smooth(P, 3.2, 9)
        H = np.zeros(len(X))
        for i, (x, y, h, r) in enumerate(PK):
            dx, dy = X-x+w, Y-y+v
            d = np.hypot(dx, dy)/r
            a = np.arctan2(dy, dx)
            rib = 1+.2*np.abs(np.sin(a*2.5+i*1.3+2.2*d))-.1
            H = np.maximum(H, h*np.clip(1-d*rib, 0, 1)**1.18)
        return H+.05*np.abs(smooth(P, 8, 5))*np.clip(H*3, .15, 1)+.018*smooth(P, 20, 6)*np.clip(H*3, 0, 1)+.01

    def fn(X, Y):
        H = h_(X, Y)
        e = .012
        sl = np.hypot(h_(X+e, Y)-H, h_(X, Y+e)-H)/e
        P = np.c_[X, Y, H]
        n = smooth(P, 7, 8)
        rk = mix('#5f5b55', '#98938a', .5+.4*smooth(P*[1, 1, 5], 5, 3))
        gr = lawn(X, Y, 3, '#4a6a30', '#7f9a4a', '#8a8258')
        g = np.clip((.17-H+.05*n)*9, 0, 1)*np.clip(1.6-sl, 0, 1)
        sn = np.clip((H-.42+.12*n)*5, 0, 1)*np.clip((3.0-sl)*1.1, .0, 1)
        c = rk*(1-g[:, None])+gr*g[:, None]
        return H, c*(1-sn[:, None])+lin('#f2f6fb')*sn[:, None]
    ground(fn, 46, m='stone', edge=.16, soft=38)
    for i in range(15):
        a = i*2.4; x, y = .8*math.cos(a)*rand(.8, 1), .72*math.sin(a)*rand(.8, 1)
        H = float(h_(np.array([x]), np.array([y]))[0])
        if H < .12 and hexdist(x, y) < .9:
            fir(x, y, z+H*.6, rand(.17, .27), tiers=6)
    for i in range(16):
        x, y = inhex_(.93)
        H = float(h_(np.array([x]), np.array([y]))[0])
        if H < .25:
            rock(rand(.04, .11), rand(.04, .1), rand(.03, .08), (x, y, z+H*min(1, (1-hexdist(x, y))/.16)-.012), 'stone#7f7a72', sub=2)
    for i in range(18):
        x, y = inhex_(.96)
        if float(h_(np.array([x]), np.array([y]))[0]) < .07:
            grass(14, .05, .05, .007, (x, y, z), ('#4a6a30', '#a0b060'), clump=4)


@asset('nature', 'hex-tile-water', HX, 'tile terrain hexagon ocean sea')
def _():
    hexbase(.13, (('#6a5a44', .45), ('#b89c6c', .55)))
    RK = ((.46, .28, .15, .24), (.6, .1, .09, .12), (-.56, -.34, .1, .1))

    def sea(X, Y):
        w = .03*np.sin(X*7+Y*3.5+1.2*np.sin(Y*4))+.016*np.sin(X*13-Y*9)+.012*smooth(np.c_[X, Y, X*0], 6, 2)+.0045*smooth(np.c_[X, Y*1.8, X*0], 15, 9)+.0022*np.sin(X*46+Y*22+3*np.sin(Y*9))
        foam = np.clip((w+.016*smooth(np.c_[X, Y*2.2, X*0], 21, 7)-.058)*70, 0, 1)*.6
        for x, y, r, _ in RK:
            d = np.hypot(X-x, Y-y)/r
            foam = np.maximum(foam, np.clip(1.25-np.abs(d-1.0)*3.2+.35*np.sin(np.arctan2(Y-y, X-x)*7), 0, 1))
        c = mix('#0f4a72', '#3aa0b8', np.clip(.5+w*13, 0, 1))
        return w, c*(1-foam[:, None])+lin('#eef8f8')*foam[:, None]
    ground(sea, 58, .2, 'gloss', edge=.1, soft=80, skirt=.074)
    for x, y, r, h in RK:
        rock(r*2.0, r*1.8, h+.12, (x, y, .13), 'stone#6d6a64', sub=3); rock(r*1.0, r*.9, h*.55, (x+r*.9, y-r*.4, .15), 'stone#7a766e', sub=2)
    moss(.07, (.46, .28, .44), (1, .9, .3)); grass(26, .05, .05, .006, (.47, .28, .42), ('#4a6a30', '#a8b860'), clump=5)
    # gulls on the rock, a sail on the horizon, leaping fish
    for x, y, zz, a in ((.42, .24, .455, 30), (.6, .1, .255, -40)):
        with at(x, y, zz, (0, 0, a), .55):
            ball(.03, (0, 0, .045), 'leaf#f4f4f0', s=(1.5, .8, .8), rot=(0, -14, 0), seg=14, rows=9); ball(.018, (.038, 0, .078), 'leaf#f4f4f0', seg=12, rows=8); lathe([(.006, 0), (0, .024)], (.054, 0, .076), 'leaf#f0a028', 6, (0, 94, 0)); [ball(.026, (-.012, s*.017, .05), 'leaf#9aa4ac', s=(1.5, .35, .6), rot=(0, 8, 0), seg=10, rows=6) for s in sides()]; [rod((.004, s*.01, 0), (0, s*.01, .03), .0025, 'leaf#f0a028', seg=4) for s in sides()]; extr([(-.075, -.012), (-.04, -.012), (-.04, .012), (-.08, .014)], .005, (0, 0, .05), 'leaf#2a2e34', 'xy', b=0)
    with at(-.2, .12, .225, (4, 5, 28)):
        n = 9; X = np.linspace(-.17, .19, n)
        R = []
        for i, x in enumerate(X):
            t = (x+.17)/.36; w = .062*math.sin(min(1, .35+t*1.0)*math.pi/2)*(1-max(0, t-.45)**2*3.1); w = max(w, .003); zt = .07+.03*(2*t-1)**2
            R.append([(x, -w, zt), (x, -w*.86, .02), (x, 0, -.02), (x, w*.86, .02), (x, w, zt), (x, w*.86, zt-.002), (x, 0, .045), (x, -w*.86, zt-.002)])
        loft(R, 'wood#8a5a34', soft=50); tube([r[0] for r in R], .005, 'wood#c89a5a', 5, 0); tube([r[4] for r in R], .005, 'wood#c89a5a', 5, 0); box(.02, .1, .008, (-.04, 0, .06), 'wood#c89a5a', b=0)
        rod((.05, 0, .03), (.05, 0, .4), .006, 'wood#6a4a30', .003, 7); rod((.045, 0, .1), (-.15, 0, .11), .004, 'wood#6a4a30', seg=6)
        sheet(lambda u, v: (.045-(.19*(1-v))*u, .028*math.sin(math.pi*u)*math.sin(math.pi*(v*.8+.15)), .115+.27*v), 9, 9, 'leaf#f3ead2', .002); sheet(lambda u, v: (.058+.12*(1-v)*u, .018*math.sin(math.pi*u), .08+.02*u+.26*v), 6, 7, 'leaf#c8402a', .002)
    with at(.02, -.45, .23, (0, 0, -20)):
        tube([(-.07, 0, -.02), (-.05, 0, .06), (0, 0, .1), (.05, 0, .07), (.075, 0, .02)], [.004, .016, .022, .016, .006], 'gloss#5a8aa8', 10, 4); hull([(-.07, 0, .0), (-.1, .03, -.03), (-.1, -.03, -.03), (-.072, 0, -.02)], 'gloss#3f6a88'); hull([(-.01, 0, .118), (.015, 0, .118), (-.025, 0, .15), (0, .002, .118)], 'gloss#3f6a88'); [ball(.0035, (.055, s*.012, .068), 'gloss#101418', seg=6, rows=4) for s in sides()]


@asset('nature', 'hex-tile-desert', HX, 'tile terrain hexagon dunes sand cactus')
def _():
    z = hexbase(strata=(('#9a6a42', .3), ('#c08a54', .34), ('#d8a868', .36)), stones=('#b07a4a', '#9a6540'))

    def dune(X, Y):
        P = np.c_[X, Y, X*0]
        q = Y*4.2+X*1.1+.9*smooth(P, 1.7, 5)
        t = (q/TAU*1.55) % 1
        prof = np.where(t < .74, (t/.74)**1.5, 1-(t-.74)/.26)
        amp = .055+.075*(.5+.5*smooth(P, 1.5, 8))
        rip = .0045*np.sin(q*13+3*smooth(P, 3, 3))*(t < .74)
        H = prof*amp+rip+.004
        return H, mix('#b98a50', '#efd49a', np.clip(.25+prof*.62+rip*55, 0, 1))
    ground(dune, 44, m='sand', soft=70)
    H = lambda x, y: z+float(dune(np.array([x]), np.array([y]))[0][0])*min(1, max(0, (1-hexdist(x, y))/.12))  # noqa: E731

    def cactus(x, y, h, arms=2):
        r = h*.12; b = H(x, y)-.02
        def col(P, r_, m=22):
            P = spline(P, 4); T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; k = len(P); rg = []
            for i in range(k):
                A = facing(T[i]); e = min(1, (k-1-i)*.45+.02) if i > k-4 else 1; e = math.sqrt(max(0, 1-(1-e)**2))
                rg.append([P[i]+A[:, 0]*r_*e*(1+.13*math.cos(j*TAU*11/m))*math.cos(j*TAU/m)+A[:, 1]*r_*e*(1+.13*math.cos(j*TAU*11/m))*math.sin(j*TAU/m) for j in range(m)])
            C = np.array([lin('#3f7a44' if j % 2 else '#7fb060') for _ in range(k) for j in range(m)])
            loft(rg, 'leaf#ffffff', soft=70, tint=C if len(C) == k*m else None)
            sp = []
            for i in range(1, k-1):
                for j in range(0, m, 4):
                    p = np.array(rg[i][j]); n = unit(p-P[i]); sp.append((p, facing(n+[0, 0, .4]), (.0016, .0016, h*.035), '#f4ecc8'))
            strew(bud_(3), sp)
        col([(x, y, b), (x, y, b+h*.5), (x, y, b+h)], r)
        for i in range(arms):
            a = .4+i*2.6; d = np.array([math.cos(a), math.sin(a), 0]); c = np.array([x, y, b]); t = .38+.16*i
            col([c+d*r*.4+[0, 0, h*t], c+d*r*2.1+[0, 0, h*(t+.03)], c+d*r*2.5+[0, 0, h*(t+.16)], c+d*r*2.4+[0, 0, h*(t+.36)]], r*.66, 14)
        strew(star_flower(6, w=.3, lift=.6), [((x+r*.4*math.cos(i*2.1), y+r*.4*math.sin(i*2.1), b+h-.004), facing((math.cos(i*2.1)*.5, math.sin(i*2.1)*.5, 1)), h*.06, '#e8487a') for i in range(3)])
    cactus(.5, .3, .5); cactus(-.62, -.12, .34, 1); cactus(.3, .52, .26, 1)
    # banded mesa and boulders
    for x, y, r, h in ((-.36, .42, .26, .4), (-.6, .24, .125, .22), (-.1, .56, .13, .17)):
        n = 26; k = [1+.16*math.sin(j*1.1+x*9)+.1*math.sin(j*2.7) for j in range(n)]
        lv = [(0, 1.35, '#c08a54'), (.18, 1.08, '#b0683a'), (.2, 1.02, '#c87a48'), (.42, .95, '#a85a32'), (.46, 1.0, '#d89460'), (.6, .94, '#b86a3c'), (.63, .98, '#c87a48'), (.86, .9, '#a85a32'), (.9, .97, '#dc9c68'), (1, .88, '#e0a874')]
        loft([[(x+r*w*k[j]*math.cos(j*TAU/n), y+r*w*k[j]*math.sin(j*TAU/n), z-.02+h*t) for j in range(n)] for t, w, _ in lv], 'stone#ffffff', soft=35, tint=np.vstack([np.tile(lin(c), (n, 1)) for _, _, c in lv]))
    for x, y, s in ((.1, -.05, .12), (.2, -.12, .07), (-.2, -.52, .1), (.72, -.12, .09), (-.02, -.12, .05)):
        rock(s*1.2, s, s*.8, (x, y, H(x, y)-.015), 'stone#b87c4c', sub=2)
    # sun-bleached skull and dry scrub
    with at(.32, -.42, H(.32, -.42)+.022, (-14, 6, 24)):
        sculpt([((0, .02, .018), None, (.04, .045, .032), 0), ((0, -.02, .008), (0, -.085, -.006), .026, .017)], .012, 64, 'leaf#ece0c4', cuts=[((s*.026, -.012, .022), None, (.012, .013, .012), .004) for s in sides()]+[((s*.008, -.088, .008), None, (.005, .014, .006), .002) for s in sides()], tris=900); [tube([(s*.03, .03, .03), (s*.075, .03, .045), (s*.1, .01, .085)], [.012, .01, .001], 'leaf#d8c8a0', 8, 5) for s in sides()]
    for x, y in ((-.42, -.38), (.05, -.62), (.62, -.32), (-.02, .2)):
        for i in range(9):
            a = i*2.4; tube([(x, y, H(x, y)-.005), (x+.03*math.cos(a), y+.03*math.sin(a), H(x, y)+.05), (x+.075*math.cos(a+.4), y+.075*math.sin(a+.4), H(x, y)+rand(.06, .12))], [.003, .0008], 'leaf#a88a58', 4, 2)
        grass(20, .06, .08, .006, (x, y, H(x, y)-.005), ('#8a7a40', '#d8c888'), clump=5)


@asset('nature', 'hex-tile-farmland', HX+' farming-sim', 'tile terrain hexagon crops field')
def _():
    S.budget = 36000
    z = hexbase(strata=(('#4a3422', .34), ('#5a4029', .34), ('#6a4c30', .32)))
    F = 38.

    def soil(X, Y):
        path = np.exp(-((Y+.06)/.075)**2)
        fur = (.5+.5*np.cos(Y*F))**.8*.032
        n = .006*smooth(np.c_[X, Y, X*0], 14, 3)
        H = (fur+n)*(1-path)+.006
        c = mix('#3f2b1a', '#7a5836', np.clip(fur*24+n*25+.1, 0, 1))
        g = np.clip((hexdist(X, Y)-.9)*14, 0, 1)
        c = c*(1-path[:, None])+lin('#a08458')*path[:, None]
        return H, c*(1-g[:, None])+lawn(X, Y, 4)*g[:, None]
    ground(soil, 40, m='stone', edge=.07, soft=65)
    rows = [i*TAU/F for i in range(-6, 7)]
    stalks, ears, lv = [], [], []
    for y in rows:
        w = (1-abs(y)*.577)*.87
        if abs(y) > .8 or abs(y+.06) < .1:
            continue
        if y > 0:   # wheat
            for x in np.arange(-w, w, .021):
                for _ in range(2):
                    p = np.array([x+rand(-.01, .01), y+rand(-.022, .022), z+.02]); q = p+[rand(-.03, .03), rand(-.02, .02), rand(.17, .23)]
                    stalks.append((p, facing(q-p), (.004, .004, np.linalg.norm(q-p)), pick('#c8a040', '#d8b450', '#b89438'))); ears.append((q-(q-p)*.04, facing(q-p+[rand(-.05, .05), 0, 0]), (.0105, .0105, .046), pick('#e8c058', '#f0d070', '#d8ac48')))
    strew(bud_(3, .5), stalks); strew(([(.5, 0, .3), (0, .5, .3), (-.5, 0, .3), (0, -.5, .3), (0, 0, 0), (0, 0, 1.)], [(0, 1, 5), (1, 2, 5), (2, 3, 5), (3, 0, 5), (1, 0, 4), (2, 1, 4), (3, 2, 4), (0, 3, 4)]), ears, soft=40)
    for y in rows:   # cabbages, pumpkins, carrots in the near beds
        w = (1-abs(y)*.577)*.84
        if y > -.12 or abs(y) > .8:
            continue
        k = round(y/(TAU/F)) % 3
        for x in np.arange(-w, w, (.13, .2, .07)[k]):
            if k == 0:
                with at(x+rand(-.01, .01), y, z+.03, (0, 0, rand(0, 90)), rand(.85, 1.1)):
                    ball(.028, (0, 0, .024), 'leaf#a8cc78', seg=10, rows=6)
                    for r, t, n in ((.05, 62, 4), (.062, 28, 5)):
                        whorl(n, r, r*.95, t, .008, .004, t, c0='#7aa85a', c1='#5a9048' if t < 40 else '#94bc68', edge='#b8d490', cup=.35, ruffle=.12, nu=3, nv=3, shape=.7, base=.4)
            elif k == 1:
                with at(x, y+rand(-.01, .01), z+.022, (rand(-6, 6), 0, rand(0, 90))):
                    lathe([(0, .004), (.025, 0), (.046, .018), (.046, .038), (.026, .055), (.005, .05), (0, .05)], m='gloss'+pick('#e07a1e', '#d86a18'), seg=20, flute=(8, .07), sm=2); tube([(0, 0, .048), (.004, 0, .062), (.012, 0, .07)], [.006, .005], 'leaf#6a7a3a', 5, 2)
                    [leaf(.06, .05, (.02, .02, .01), 'leaf#4f7f34', (0, -30, a), droop=.6, n=3) for a in (20, 150, 260)]
            else:
                tuft(5, .075, .006, .008, at_=(x, y, z+.03), tint=('#4a7a2a', '#8ab84a'), seg=2)
    # scarecrow, fence, barrow of hay
    with at(.02, .27, z, (0, 0, 8)):
        rod((0, 0, 0), (0, 0, .42), .011, 'wood#6b5138', seg=7); rod((-.15, 0, .3), (.15, 0, .3), .008, 'wood#6b5138', seg=6)
        loft([[(x*a, y*b, h) for x, y in circ(1, 12)] for h, a, b in ((.14, .062, .036), (.2, .05, .032), (.3, .056, .032), (.325, .03, .022))], 'leaf#b8402e'); [tube([(s*.04, 0, .305), (s*.13, 0, .295)], [.022, .027], 'leaf#b8402e', 9, 2) for s in sides()]; ball(.036, (0, 0, .365), 'leaf#d8bc84', s=(1, .95, 1.08), seg=14, rows=9); lathe([(0, .068), (.026, .058), (.032, .02), (.066, .01), (.07, .004), (.03, .006), (0, .008)], (0, 0, .375), 'leaf#8a6a34', 18, (-6, 4, 0)); [ball(.0045, (s*.013, -.034, .37), 'gloss#1a120c', seg=6, rows=4) for s in sides()]
        for s in sides():
            [tube([(s*.14, 0, .295), (s*.175+rand(-.01, .01), rand(-.02, .02), .285+rand(-.02, .02))], [.003, .001], 'leaf#d8b450', 4, 0) for _ in range(6)]; [tube([(rand(-.05, .05), rand(-.025, .025), .145), (rand(-.06, .06), rand(-.03, .03), .1)], [.003, .001], 'leaf#d8b450', 4, 0) for _ in range(5)]
    for i in range(7):
        x = -.51+i*.17
        if True:
            hull([(x+a*.011, .755-.0+b*.011, h) for a in sides() for b in sides() for h in (z, z+.13)]+[(x, .755, z+.145)], 'wood#8a6a48')
    [box(1.05, .008, .018, (0, .744, z+h), 'wood#9a7a54', b=0) for h in (.05, .1)]
    with at(.62, -.06, z+.045, (0, 90, 60)):
        cyl(.055, .1, (0, 0, -.05), 'leaf#d8b858', seg=22); [torus(r, .003, (0, 0, .051), 'leaf#b8963c', seg=18, seg2=4) for r in (.018, .036)]; [pipe(.0565, .05, .004, (0, 0, q), 'leaf#8a6a34', 22) for q in (-.02, .02)]


@asset('nature', 'hex-tile-village', HX+' city-builder', 'tile terrain hexagon houses town')
def _():
    S.budget = 36000
    z = hexbase()

    def g(X, Y):
        P = np.c_[X, Y, X*0]
        d = np.minimum(np.abs(X-.06*np.sin(Y*4)), np.where(X > 0, np.abs(Y+.06-.05*X), 9)); d = np.minimum(d, np.hypot(X, Y-.02)-.13)
        p = np.clip((.085-d+.015*smooth(P, 9, 2))*22, 0, 1)
        return .012+.012*smooth(P, 3, 4)*(1-p)-.004*p, lawn(X, Y, 2.4)*(1-p[:, None])+mix('#8a7250', '#b89a70', .5+.5*smooth(P, 12, 6))*p[:, None]
    ground(g, 27)
    for w, d, h, x, y, a, r in ((.4, .28, .2, -.46, .3, 90, 'clay#a04a34'), (.36, .27, .19, .44, .38, -78, 'clay#566a78'), (.34, .26, .18, -.44, -.34, 96, 'clay#8a5a3a'), (.36, .26, .19, .44, -.36, -100, 'clay#a04a34')):
        cottage(w, d, h, (x, y, z+.012), a, r)
    # chapel with a spire
    with at(-.02, .62, z+.01):
        box(.19, .26, .17, m='stone#a8a090', b=0); gable2(.26, .19, .13, (0, 0, .17), 'clay#566a78', 'stone#a8a090', .015, .008, (0, 0, 90), .04, .045); box(.12, .1, .3, (0, -.16, 0), 'stone#b0a898', b=.004); minispire(.15, .24, (0, -.16, .3), 'clay#566a78'); rod((0, -.16, .53), (0, -.16, .6), .004, 'gloss#e2ab3c', seg=5); box(.03, .004, .005, (0, -.16, .578), 'gloss#e2ab3c', b=0); box(.05, .01, .09, (0, -.212, 0), 'walnut', b=0); cyl(.017, .01, (0, -.212, .17), 'glow#ffcf7a*.8', axis='y', seg=12); [box(.03, .012, .06, (0, -.212, .22), 'gloss#1d1f22', b=0)]
    # well, stall, cart, woodpile, washing, fences, hedges
    with at(0, .02, z+.01):
        drum(.058, .055, m='stone#8f8878', course=.02, block=.03, depth=.008, bev=0); cyl(.047, .004, (0, 0, .054), 'gloss#24506a', seg=16); [rod((s*.058, 0, .04), (s*.058, 0, .15), .006, 'walnut', seg=5) for s in sides()]; gable2(.13, .11, .05, (0, 0, .145), 'clay#8a5a3a', None, .012, .005, tw=.03, th=.03); rod((-.058, 0, .11), (.058, 0, .11), .007, 'wood#8a6a48', seg=6)
    with at(.2, -.13, z+.012, (0, 0, 8)):
        box(.15, .07, .05, m='wood#9a7448', b=.002); [rod((a*.07, b*.045, 0), (a*.07, b*.045, .13 if b < 0 else .155), .004, 'walnut', seg=5) for a in sides() for b in sides()]; [sheet(lambda u, v: (-.085+.17*(i+u)/6, -.065+.13*v, .13+.03*v-.006*math.sin(math.pi*v)), 1, 4, 'leaf#c8382c' if i % 2 else 'leaf#f0e8d4', .002) for i in range(6)]; strew(ico(1), [((-.06+.013*(i % 10), -.02+.018*(i//10), .054), None, .0075, pick('#c8301f', '#e8a02a', '#6aa03a')) for i in range(30)], 'gloss')
    with at(-.17, -.62, z+.045, (0, 0, 30)):
        box(.13, .075, .008, m='wood#8a6238', b=0); [box(.13, .005, .03, (0, s*.036, .004), 'wood#8a6238', b=0) for s in sides()]; blob(.045, (0, 0, .028), 'leaf#d8b450', (1.2, .7, .6), n=.12, freq=6, sub=2)
        for s in sides():
            with at(0, s*.05, 0):
                pipe(.036, .028, .008, m='walnut', seg=16, axis='y'); [rod((0, 0, 0), (.03*math.cos(a), 0, .03*math.sin(a)), .003, 'walnut', seg=4) for a in np.arange(6)*TAU/6]
            rod((.06, s*.025, .0), (.15, s*.025, -.03), .004, 'walnut', seg=5)
    rod((.63, -.02, z), (.63, -.02, z+.14), .005, 'walnut', seg=5); rod((.8, .12, z), (.8, .12, z+.14), .005, 'walnut', seg=5); tube([(.63, -.02, z+.135), (.715, .05, z+.122), (.8, .12, z+.135)], .0015, 'leaf#e8e0cc', 4, 3); [sheet(lambda u, v: (.65+.036*(i+.8*u), -.003+.0296*(i+.8*u)+.006*math.sin(v*5+i), z+.124-.055*v), 3, 3, 'leaf'+c, .001) for i, c in enumerate(('#f0ece0', '#7aa0c8', '#e8c8a0', '#f0ece0'))]
    for x, y, h in ((-.78, .02, .36), (.12, -.72, .3), (.76, -.12, .3), (.3, .7, .34), (-.32, .68, .3), (-.7, .3, .28)):
        fir(x, y, z, h, tiers=7)
    for x0, y0, x1, y1 in ((-.68, -.08, -.28, -.12), (-.66, -.58, -.36, -.68), (.28, -.66, .58, -.6)):
        n = 7
        for i in range(n):
            t = i/(n-1); x, y = x0+(x1-x0)*t, y0+(y1-y0)*t; box(.012, .008, .06, (x, y, z), 'wood#a88a60', (0, rand(-4, 4), 0), b=0)
        [beam((x0, y0, z+q), (x1, y1, z+q), .006, .009, 'wood#a88a60') for q in (.022, .045)]
    for x, y in ((-.27, .02), (.25, .16), (-.2, -.48), (.24, -.5), (-.68, .52), (.7, .3)):
        foliage([(np.array([x, y, z+.03]), 0), (np.array([x+.05, y+.02, z+.025]), 0)], .04, 40, .03, .02, tint=('#3a6a2a', '#8ab84a'))
    for _ in range(26):
        x, y = inhex_(.95, ((0, .02, .16),))
        if abs(x) > .12:
            grass(14, .05, .035, .005, (x, y, z+.004), ('#4a6a26', '#a4c45a'), clump=5)


@asset('nature', 'hex-tile-castle', HX+' grand-strategy', 'tile terrain hexagon fortress keep')
def _():
    S.budget = 36000
    z = hexbase()
    w, q_, c, rf = 'stone#a09a8c', 'stone#b8b0a0', 'stone#6d675b', 'clay#44608a'

    def g(X, Y):
        P = np.c_[X, Y, X*0]
        d = np.hypot(X, Y-.03)
        hill = .15*np.clip((.86-d)*4.5, 0, 1)**1.3
        p = np.clip((.07-np.abs(X))*24, 0, 1)*(Y < -.3)
        rk = np.clip(np.abs(d-.72)*-14+1.3+.6*smooth(P, 5, 2), 0, 1)*(1-p)
        k = lawn(X, Y, 2.4)
        k = k*(1-rk[:, None])+mix('#6a655a', '#98917f', .5+.5*smooth(P, 9, 3))*rk[:, None]
        yard = (d < .5)[:, None]*.8
        k = k*(1-yard)+lin('#a89472')*yard
        return hill+.012*smooth(P, 4, 4)*(1-p)+.006, k*(1-p[:, None])+lin('#a8906a')*p[:, None]
    ground(g, 27)
    z += .15
    A = circ(.52, 6, start=30)+[0, .03]
    for i in range(6):
        x, y = A[i]
        with at(x, y, z-.05):
            drum(.098, .43, m=w, course=.072, block=.09, depth=.014, bev=0, r2=.09); cyl(.117, .05, (0, 0, .42), q_, seg=18, b=.004)
            for k in ring(8, .1035):
                box(.024, .042, .035, (0, 0, .47), q_, b=0)
            conetiles(.118, .2, (0, 0, .47), rf, .045, .055, .007, .003); rod((0, 0, .66), (0, 0, .76), .004, 'gloss#e2ab3c', seg=5); sheet(lambda u, v: (.075*u, .008*math.sin(u*7), .715+(.024-.02*u)*(2*v-1)), 6, 1, 'leaf#c8302a', .0015); [box(.012, .01, .055, (0, -.105, k), 'gloss#1d1f22', b=0) for k in (.18, .32)]
        p, q = A[i], A[(i+1) % 6]
        m_, L = (p+q)/2, np.linalg.norm(q-p)
        a = math.degrees(math.atan2(*(q-p)[::-1]))
        with at(m_[0], m_[1], z-.05, (0, 0, a if (np.array([math.sin(math.radians(a)), -math.cos(math.radians(a))]) @ (m_-[0, .03])) > 0 else a+180)):
            gate = i == 3
            hole = [(-.075, .075, 0, .19)] if gate else ()
            box(L, .06, .27, m=c, b=0); box(L, .1, .02, (0, 0, .27), q_, b=0)
            with at(s=.1):
                masonry(10*L-1.4, 2.7, w, .55, 1.05, .16, .03, [tuple(10*q for q in e) for e in hole], (0, -.32, 0), bev=0)
            for k in range(6):
                box(.036, .02, .04, (-.19+k*.076, -.042, .29), q_, b=0)
            if gate:
                extr(np.vstack([[(-.062, 0), (.062, 0)], arc(.062, 0, 180, 8, 0, .12)]), .02, (0, -.034, 0), 'gloss#1d1f22', b=0); archstones(.062, 7, (0, -.045, .12), q_, .025, .018); [box(.022, .018, .12, (s*.075, -.045, 0), q_, b=0) for s in sides()]
                [box(.006, .006, .13, (-.05+k*.02, -.05, .05), 'forged', b=0) for k in range(6)]; [box(.12, .006, .005, (0, -.05, .07+k*.035), 'forged', b=0) for k in range(3)]
    # keep, hall and yard
    with at(.03, .12, z):
        with at(s=.1):
            walls(2.7, 2.7, 5.6, m=w, course=.7, block=1.1, core=c, depth=.16, bev=0)
        box(.33, .33, .03, (0, 0, .56), q_, b=.004)
        for f in range(4):
            with at(rot=(0, 0, 90*f)):
                [box(.036, .026, .045, (-.135+k*.09, -.15, .59), q_, b=0) for k in range(4)]; [box(.026, .012, .06, (x, -.143, h), 'glow#ffcf7a*.8', b=0) or box(.042, .01, .08, (x, -.142, h-.01), q_, b=0) for x in (-.06, .06) for h in (.2, .38)]
        minispire(.22, .2, (0, 0, .59), rf); rod((0, 0, .78), (0, 0, .95), .005, 'gloss#e2ab3c', seg=6); sheet(lambda u, v: (.15*u, .012*math.sin(u*7), .9+(.032-.016*u)*(2*v-1)), 9, 2, 'leaf#c8302a', .002); box(.07, .02, .12, (0, -.145, 0), 'walnut', b=0)
        with at(0, -.158, .3):
            extr([(-.03, .0), (-.03, .11), (.03, .11), (.03, 0), (0, -.03)][::-1], .003, m='leaf#c8302a', b=0); extr(star(4, .02, .008), .003, (0, -.003, .05), 'gloss#e2ab3c', b=0)
    cottage(.2, .13, .09, (-.27, -.02, z), 70, 'clay#8a5a3a', 'stone#a8a090', cols=6, rows=3); cottage(.15, .11, .075, (.27, -.14, z), -60, 'clay#8a5a3a', cols=5, rows=3)
    drum(.03, .03, (-.02, -.18, z), 'stone#8f8878', .015, .022, .005, bev=0); [cask(.016, .036, (x, y, z)) for x, y in ((-.14, -.17), (-.17, -.15), (.13, -.02))]
    for i in range(14):
        a = i*2.4; x, y = .86*math.cos(a), .76*math.sin(a)
        if abs(x) > .14 and hexdist(x, y) < .95:
            fir(x, y, z-.15, rand(.16, .25), tiers=6) if i % 3 else rock(.1, .08, .07, (x, y, z-.16), 'stone#8f897b', sub=2)
    for _ in range(26):
        x, y = inhex_(.95, ((0, .03, .8),))
        if abs(x) > .1:
            grass(14, .05, .04, .006, (x, y, z-.146), ('#4a6a26', '#a4c45a'), clump=5)


@asset('nature', 'hex-tile-swamp', HX, 'tile terrain hexagon marsh bog')
def _():
    z = hexbase(strata=(('#2f281c', .36), ('#3f3524', .34), ('#4f452c', .3)), stones=('#5a5648', '#6b6452'))
    PL = ((-.3, .2, .36, .27), (.38, -.2, .4, .3), (-.32, -.46, .26, .18), (.1, .05, .2, .16), (.4, .5, .2, .13))

    def g(X, Y):
        P = np.c_[X, Y, X*0]
        d = np.min([np.sqrt(((X-x)/a)**2+((Y-y)/b)**2) for x, y, a, b in PL], axis=0)+.13*smooth(P, 5, 2)
        H = np.clip((d-1)*.12, -.05, .035)+.014*smooth(P, 6, 5)*(d > 1)
        k = mix('#4a4426', '#6f7f36', np.clip((d-1.05)*2.4, 0, 1)*(.65+.35*smooth(P, 4, 3)))
        return H, k*(np.clip(.45+(d-.8)*2, .35, 1))[:, None]
    ground(g, 36)
    ground(lambda X, Y: (0*X-.006, mix('#2f3a22', '#5f7038', .5+.5*smooth(np.c_[X, Y, X*0], 7, 6))), 14, z-.012, 'liquid', .04, 80, 0, .9)
    for i in range(22):
        x, y, a, b = PL[i % 5]; t, r = rand(0, TAU), .75*math.sqrt(rand()); X, Y = x+a*r*math.cos(t), y+b*r*math.sin(t); R = rand(.03, .055)
        with at(X, Y, z+.0007*i, (0, 0, rand(0, 360))):
            lathe([(0, .002), (R*.95, .002), (R*1.03, .008), (R, .008), (R*.9, .0045), (0, .004)], m='leaf'+pick('#6f9a42', '#5a8638', '#86a84a'), seg=16); [rod((0, 0, .0045), (R*.9*math.cos(q), R*.9*math.sin(q), .0052), .0012, 'leaf#a8c070', seg=3) for q in np.arange(6)*1.047]
            if i in (1, 8, 12):
                whorl(7, .034, .015, 40, .004, .008, c0='#f0d8e4', c1='#fbeef4', nu=3, nv=2); whorl(6, .026, .012, 64, .002, .009, 25, c0='#f0c8da', c1='#fbeef4', nu=3, nv=2); ball(.006, (0, 0, .014), 'leaf#f0b82a', seg=8, rows=5)
    # drowned trees with roots and hanging moss
    for x, y, h, l in ((.08, .42, .85, .06), (.72, .16, .62, -.08), (-.7, -.08, .55, .05)):
        K = '#5f5646'
        T = [(x, y, z-.02), (x+l*.5, y, z+h*.3), (x+l*.2, y+.02, z+h*.62), (x+l, y, z+h)]
        tube(T, [.055, .036, .024, .006], 'wood'+K, 11, 5)
        for i in range(6):
            a = i*1.05+x; tube([(x+l*.2, y, z+.1), (x+.07*math.cos(a), y+.07*math.sin(a), z+.045), (x+.15*math.cos(a+.2), y+.15*math.sin(a+.2), z-.02)], [.018, .016, .006], 'wood'+K, 6, 4)
        for i in range(7):
            t = .42+.075*i; p = spline(T, 10)[int(t*30)]; a = i*2.4; L = h*(.42-.035*i)
            e = p+[L*math.cos(a)*.85, L*math.sin(a)*.85, L*.35]; mid = p+(e-p)*.5+[0, 0, -.02+.05*(i % 2)]
            tube([p, mid, e], [.013, .009, .003], 'wood'+K, 6, 4); tube([mid, mid+[.05*math.cos(a+1), .05*math.sin(a+1), .07]], [.006, .0015], 'wood'+K, 5, 0)
            C = np.array([mid*(1-q)+e*q for q in (0, .3, .6, .9)]); n = len(C); A = np.array([rand(0, 3) for _ in range(n)])
            cards(C, np.tile([0, 0, -1.], (n, 1)), np.c_[np.cos(A), np.sin(A), 0*A], h*.17*rand(.7, 1.2), .04, 'needles#ffffff', np.array([lin(pick('#7f8a5a', '#98a070'))]*n), .1)
    # reeds, cattails, fungus, frog, fireflies
    for i in range(20):
        x, y, a, b = PL[i % 5]; t = rand(0, TAU); X, Y = x+a*1.1*math.cos(t), y+b*1.1*math.sin(t)
        if hexdist(X, Y) > .92:
            continue
        grass(18, .04, rand(.17, .26), .009, (X, Y, z-.01), ('#3a4a20', '#98a85a'), clump=5, lean=.25)
        if i % 2:
            for k in range(3):
                h = rand(.22, .31); q = np.array([X+rand(-.03, .03), Y+rand(-.03, .03), z-.01]); rod(tuple(q), tuple(q+[.01, 0, h]), .0028, 'leaf#7a8a44', seg=4); lathe([(0, 0), (.009, .003), (.0105, .01), (.0105, .052), (.008, .058), (0, .06)], tuple(q+[.0085, 0, h*.8]), 'leaf#5f3a20', 8)
    for x, y, zz in ((.13, .37, .2), (.15, .38, .27), (.68, .1, .18), (-.65, -.13, .16)):
        lathe([(0, 0), (.03, .004), (.034, .009), (.02, .02), (0, .024)], (x, y, z+zz), 'glow#8adcc0*.45', 12, (8, 0, 0))
    with at(.42, -.24, z+.004, (0, 0, -120), .8):
        lathe([(0, .0), (.07, 0), (.074, .006), (0, .005)], m='leaf#6f9a42', seg=18); sculpt([((0, .0, .03), None, (.026, .032, .02), 0), ((0, -.026, .04), None, (.022, .02, .015), 0), *[((s*.024, .014, .024), None, (.013, .024, .015), 0) for s in sides()], *[((s*.013, -.028, .054), None, (.008, .008, .008), 0) for s in sides()], *[((s*.018, -.018, .028), (s*.026, -.036, .009), .006, .005) for s in sides()]], .008, 56, 'gloss#5f9a34', tris=800); [ball(.0052, (s*.0155, -.033, .057), 'gloss#e0b020', seg=8, rows=6) or ball(.0032, (s*.0172, -.0365, .0575), 'gloss#0c0c08', seg=6, rows=4) for s in sides()]
    [ball(.005, (*inhex_(.8), z+rand(.12, .45)), 'glow#e8ff80*2', seg=5, rows=3) for _ in range(12)]


@asset('nature', 'hex-tile-snow', HX, 'tile terrain hexagon tundra ice winter')
def _():
    z = hexbase(strata=(('#4f5a66', .34), ('#66727e', .3), ('#8fa4b4', .36)), stones=('#7a8894', '#5f6a76'))
    pond = lambda X, Y: np.hypot((X-.2)/.44, (Y+.38)/.27)+.09*np.sin(np.arctan2(Y+.38, X-.2)*3+1)  # noqa: E731

    def g(X, Y):
        P = np.c_[X, Y, X*0]
        d = pond(X, Y)
        H = (.045+.04*smooth(P, 1.9, 3)+.008*np.sin(Y*26+X*7+3*smooth(P, 2.4, 6)))
        k = np.clip((d-1)*3.2, 0, 1); k = k*k*(3-2*k)
        return H*k-.02*(d < 1.02)+.03*np.exp(-((d-1.25)/.16)**2), mix('#b8cfe4', '#fafcff', np.clip(.55+H*7*k+.25*smooth(P, 5, 9), 0, 1))
    ground(g, 40, m='snow', soft=75)
    P = np.array([(.2+.47*math.cos(a)/(1+.09*math.sin(3*a+1)), -.38+.29*math.sin(a)/(1+.09*math.sin(3*a+1))) for a in np.arange(40)*TAU/40])
    extr(P, .03, (0, 0, z-.022), 'gloss#7ab8d4', 'xy', b=0)
    for s in ([(-.1, -.36), (.04, -.33), (.16, -.4), (.34, -.36), (.5, -.42)], [(.04, -.33), (.1, -.22), (.18, -.16)], [(.16, -.4), (.14, -.5), (.2, -.6)], [(.34, -.36), (.4, -.27)], [(.14, -.5), (.02, -.52)]):
        tube([(x, y, z+.0085) for x, y in s], .0022, 'snow', 4, 3)
    for x, y, h in ((-.48, .3, .82), (.06, .55, .98), (.52, .2, .74), (-.66, -.14, .56), (-.22, .1, .6), (.4, .56, .6)):
        fir(x, y, z+.03, h, ('#2a5048', '#6a9a8a'), snow=.85, tiers=10)
    for x, y, a, b, c in ((-.38, -.42, .24, .2, .17), (-.55, -.5, .13, .12, .1), (.72, -.18, .15, .13, .12)):
        rock(a, b, c, (x, y, z), 'stone#6f7a86', sub=3); blob(a*.42, (x, y, z+c*.98), 'snow', (1.05, .95, .32), n=.1, freq=3, sub=3)
    for x, y, h, t in ((.6, -.02, .2, 8), (.65, .02, .13, 24), (.56, .03, .11, -20), (.66, -.05, .09, 30)):
        crystal(h*.17, h, (x, y, z+.01), 'gem#9ad8f4', (t*.6, t, 0))
    # snowman, sledge, hare tracks
    with at(-.06, -.12, z+.03, (0, 0, -10)):
        for r, h in ((.085, .07), (.062, .185), (.045, .272)):
            ball(r, (0, 0, h), 'snow', s=(1, 1, .92), seg=24, rows=15)
        lathe([(.012, 0), (.006, .03), (0, .05)], (0, -.042, .272), 'leaf#e8782a', 8, (92, 0, 0)); [ball(.0065, (s*.017, -.041, .287), 'gloss#15161a', seg=7, rows=5) for s in sides()]; [ball(.0065, (0, -.061+.0*i, .17+.028*i), 'gloss#15161a', seg=7, rows=5) for i in range(3)]; [ball(.0035, (.022*math.sin(a), -.042, .26-.007*math.cos(a)+.002), 'gloss#15161a', seg=5, rows=4) for a in (-1, -.5, 0, .5, 1)]
        lathe([(.066, 0), (.066, .005), (.04, .007), (.037, .055), (0, .056)], (0, 0, .306), 'leaf#23262c', 22); pipe(.0385, .036, .012, (0, 0, .313), 'leaf#c8302a', 22); tube([(.05*math.cos(a), .05*math.sin(a), .231+.003*math.sin(a*3)) for a in np.arange(14)*TAU/14], .012, 'leaf#c8302a', 8, 0, True); sheet(lambda u, v: (.028+.024*u, -.047-.012*v, .232-.075*v), 2, 5, 'leaf#c8302a', .008)
        for s in sides():
            tube([(s*.055, 0, .2), (s*.12, -.01, .235), (s*.155, -.015, .275)], [.005, .003], 'wood#5a4634', 5, 3); tube([(s*.12, -.01, .235), (s*.15, -.02, .235)], .0025, 'wood#5a4634', 4, 0)
    for i in range(13):
        t = i/12; x, y = -.78+.95*t, -.24+.12*math.sin(t*5)-.02*t
        [ball(.011, (x+q*.012, y+q*.016, z+.036), 'gloss#a8c0d8', s=(1.4, .8, .25), seg=8, rows=5) for q in sides()] if pond(x, y) > 1.3 else None


# ---- monsters
MON = RPG+' soulslike action-roguelite survivors-like'


def limbs(J, col, size=1., curl=(.35, .35), m='derma', claw=None, palm=None, tint=None, clawl=.03):
    """Hands on the ends of the arms of a body(). Returns their grip points."""
    out = []
    for i, s in enumerate(sides()):
        p, d, e, a = J['arms'][i]
        n = palm[i] if palm else (-s*.8, .45, 0)
        hand(p, d, n, s, col, size, curl[i], m, claw, tint=tint, clawl=clawl)
        n = unit(np.asarray(n, float)-d*(np.asarray(n, float) @ d))
        out.append(p+d*.092*size+n*.03*size)
    return out


def rags(r, z, n, l, m, at_=(0, 0, 0), w=.07, tilt=8, ry=None, seed=0):
    """Torn strips hanging round a waist or hem."""
    for i in ring(n):
        a = TAU*i/n
        k = l*rand(.55, 1.1)
        ww = w*rand(.8, 1.3)
        R = r*(ry or r)/math.hypot((ry or r)*math.cos(a), r*math.sin(a))
        g = rand(-.4, .4)
        sheet(lambda u, v: (R+.012*math.sin(u*9+i)*v+math.sin(math.radians(tilt))*k*v, (u-.5)*ww*(1-.45*v*abs(math.sin(i*1.7)))+g*.05*v, z-k*v*(1-.22*abs(math.sin(u*8+i*2)))), 6, 6, m, .004, at_)


@asset('creatures', 'orc-warrior', MON, 'monster enemy humanoid')
def _():
    thrift(3)
    g, dk = '#6d8c48', '#46602f'
    H, h = 2.0, 2.0/1.8
    tn = blotch(8, .3, 4, '#3c5228')
    arms = (((-.4, .04, 1.17), (-.43, -.24, 1.04)), ((.41, .06, 1.13), (.45, -.1, .87)))
    legs = (((-.17, -.06, .5), (-.2, .03, .1)), ((.17, -.03, .5), (.21, .05, .1)))
    J = body(g, H, 1.28, arms, legs, lean=-.05, muscle=1.22, neck=1.35, tint=tn, part='coat', res=130)
    tr = dict(low='#4a3828', top='#4a3828', m='strap', bump=folds((8, 8, 5), .007, 3))
    body(g, H, 1.3, arms, legs, lean=-.05, part='legs', grow=.008, res=100, clip=[((0, 0, 1.03), (0, 0, 1)), ((0, 0, .17), (0, 0, -1))], **tr)
    grip_, _l = limbs(J, g, 1.3, (1, .45), claw='ivory', palm=((.9, .1, .25), (-.9, .2, 0)), tint=tn, clawl=.016)
    c = J['head']+[0, -.05, -.02]
    tusk = [((s*.026, -.088, -.07), None, (.012, .011, .011), 0, dk) for s in sides()]
    head(tuple(c), g, 1.24, brow=1.55, jaw=1.45, cheek=1.2, nose=1.35, ears='point', age=1.2, glow=None, eye=('#e8d9a0', '#b03a10'), tint=tn, lid=dk, scowl=1.2, bump=lambda p: .0012*smooth(p, 90, 5), mouth='#3f4a2a', extra=tusk, wide=1.06)
    for s in sides():
        tube([tuple(c+np.array([s*.03, -.094, -.073])*1.24), tuple(c+np.array([s*.037, -.116, -.055])*1.24), tuple(c+np.array([s*.035, -.113, -.017])*1.24)], [.0125, .0105, .001], 'ivory', 9)
        J['a'] = J['arms'][0 if s < 0 else 1][3]
    # topknot and braids
    ball(.082, tuple(c+[0, .035, .1]), 'strap#1a1512', s=(.62, 1.15, .72), seg=18, rows=12, lo=5)
    tube([tuple(c+[0, .05, .15]), tuple(c+[0, .1, .22]), tuple(c+[0, .19, .16]), tuple(c+[0, .215, .02])], [.028, .032, .026, .006], 'strap#1a1512', 9)
    G = []
    for i in range(190):
        a, q = i*2.39996, .55+.5*rand()
        o = np.array([math.cos(a), math.sin(a)*.6, math.sin(a)*.8])
        G.append([c+[0, .055, .165]+o*.022, c+[0, .1, .222]+o*.036*q, c+[0, .185, .165]+o*.044*q, c+[0, .225, .02]+o*.05*q, c+[0, .235, -.10-.12*rand()]+o*[.05, .03, .02]*q])
    hair(G, .013, ('#0d0a09', '#2e221b'), centre=tuple(c+[0, .13, .1]))
    locks(c, 150, .11, .017, ('#0d0a09', '#2e221b'), lambda d: d[2] > .66 and d[1] > -.12, .074*1.3, .093*1.26, .083*1.26, comb=lambda d: (-d[0]*2.5, .45-d[1], 1.6), drop=0, lift=.05, up=.056)
    torus(.031, .008, tuple(c+[0, .064, .175]), 'brass', rot=(-35, 0, 0), seg=18, seg2=7)
    # pauldrons: three lames, rim, rivets, spikes
    for i, s in enumerate(sides()):
        a = J['arms'][i][3]
        with at(a[0]+s*.012, a[1]-.005, a[2]+.03, (0, s*24, 0)):
            for k in range(3):
                lathe([(.128-.004*k, -.05), (.134-.004*k, -.045), (.124, .01), (.092, .058), (.045, .084), (0, .09)][:6 if k == 0 else 3]+([(.112, .02)] if k else []), (s*.022*k, 0, -.045*k), 'iron', 28, sm=2)
                torus(.131-.004*k, .006, (s*.022*k, 0, -.047-.045*k), 'brass', seg=28, seg2=7)
            for j in ring(10, .124):
                ball(.006, (0, 0, -.03), 'brass', seg=8, rows=5)
            for j, (x, y, l) in enumerate(((s*.045, 0, .11), (0, -.062, .075), (0, .062, .075))):
                with at(x, y, .068-.008*(j > 0), (-y*700, x*500, 0)):
                    lathe([(.026, 0), (.024, .006), (.014, l*.5), (0, l)], m='ivory', seg=12); torus(.0245, .005, (0, 0, .004), 'iron', seg=16, seg2=6)
    # baldric, belts, buckle, loincloth
    ys = lambda x, z: -.185-.02*math.cos(x*8)  # noqa: E731
    P = [(-.19, -.1, 1.665), (-.13, -.185, 1.55), (-.03, -.215, 1.42), (.08, -.205, 1.28), (.17, -.14, 1.15), (.215, .02, 1.07)]
    tube(P, .034, 'strap#3a2618', 10, 5, flat=.26)
    for q in spline(P, 3)[1:-1:2]:
        ball(.0085, tuple(q-[0, .011, 0]), 'brass', seg=8, rows=5)
    for z, r, k, mm in ((1.075, .212, .03, 'strap#2e1f14'), (1.02, .222, .02, 'strap#553621')):
        tube([(r*math.cos(t), -.012+r*.74*math.sin(t), z+.012*math.sin(t)) for t in np.arange(28)*TAU/28], k, mm, 10, 0, True, flat=.32)
    with at(0, -.183, 1.07, (6, 0, 0)):
        lathe([(.058, 0), (.056, .012), (.045, .017), (.038, .012), (0, .015)], m='iron', seg=26, rot=(90, 0, 0)); extr(star(4, .034, .012), .008, (0, -.02, 0), 'brass')
    for q, yy in ((1, -.19), (-1, .165)):
        sheet(lambda u, v: ((u-.5)*(.25-.05*v), yy-q*(.028*v+.012*math.sin(u*11+v*3)*(.3+v)), 1.05-(.52+.05*math.sin(u*17))*v), 18, 16, 'strap#5a3e28', .014)
        sheet(lambda u, v: ((u-.5)*(.16-.03*v), yy-q*(.044+.028*v+.01*math.sin(u*9+v*3)*(.3+v)), 1.05-.4*v-.05*abs(u-.5)*-1*v), 12, 12, 'strap#6b2a1c', .006)
    for i in range(3):
        with at(-.2+.02*i, -.1+.075*i, .98, (0, 0, 0)):
            sculpt([((0, 0, 0), None, (.022, .02, .026), 0), ((0, -.012, -.018), None, (.014, .012, .014), 0)], .006, 30, 'ivory', cuts=[((s*.0085, -.02, .001), None, (.0055, .006, .0065), .001) for s in sides()])
            rod((0, 0, .02), (0, 0, .055), .003, 'strap#a98d5d', seg=6)
    # bracers and fur boots
    for i in (0, 1):
        p, d, e, a = J['arms'][i]
        for k in range(4):
            q = e+(p-e)*(.3+.19*k)
            with framed(q, d, (0, -1, 0)):
                pipe(.068-.0055*k, .05-.004*k, .044, (0, 0, -.022), 'strap#3a2618' if k % 2 else 'iron', seg=20)
        an = J['legs'][i][0]
        boot(an, (-1, 1)[i], 'strap#33241a', 1.28, .2, cuff=None)
        for k in range(5):
            torus(.069+.004*math.sin(k*2), .016, (an[0], an[1]+.012, .2+.036*k), 'strap#6a5038' if k > 2 else 'strap#4a3424', seg=22, seg2=8, rot=(rand(-6, 6), rand(-6, 6), 0))
    # great axe through the right fist
    p, d, _e, _a = J['arms'][0]
    ax = unit(np.cross(d, (1, .15, 0)))
    ax = ax if ax[2] > 0 else -ax
    with framed(grip_, -ax, (0, -1, 0)):
        tube([(0, 0, -.52), (.004, 0, .1), (0, 0, .72)], [.021, .018, .021], 'strap#4a2f1e', 12, 4)
        grip(.0235, .3, (0, 0, -.12), 'strap#3a2618', 14); cyl(.03, .05, (0, 0, -.56), 'iron', seg=14); lathe([(.028, 0), (.022, .03), (0, .1)], (0, 0, .72), 'iron', 12)
        cyl(.034, .2, (0, 0, .47), 'iron', seg=8)
        for s in sides():
            e = spline([(.03, .51), (.12, .47), (.2, .37), (.245, .47), (.255, .57), (.245, .67), (.2, .77), (.12, .67), (.03, .63)], 4)
            c0 = np.array([.05, .57])
            R = [np.c_[(c0+(e-c0)*k)[:, 0]*s, np.full(len(e), t), (c0+(e-c0)*k)[:, 1]] for k, t in ((.55, -.017), (.86, -.011), (1., 0), (.86, .011), (.55, .017))]
            loft(R[::s], 'metal#8f949a', soft=22)
            for z in (.53, .61):
                ball(.007, (s*.06, -.017, z), 'brass', seg=8, rows=5); ball(.007, (s*.06, .017, z), 'brass', seg=8, rows=5)


@asset('creatures', 'zombie-shambling', MON+' survival-horror military-fps', 'monster undead enemy')
def _():
    thrift(3)
    g = '#94a07c'
    H = 1.74
    tn = blotch(10, .5, 9, '#5a4a4a')
    arms = (((-.27, -.2, 1.3), (-.2, -.46, 1.32)), ((.3, -.1, 1.17), (.25, -.36, 1.12)))
    legs = (((-.12, -.07, .5), (-.17, -.02, .1)), ((.13, .02, .5), (.17, .16, .12)))
    J = body(g, H, .86, arms, legs, lean=-.09, muscle=.8, neck=.8, tint=tn, part='arms', res=110)
    body(g, H, .86, arms, legs, lean=-.09, muscle=.8, neck=.8, tint=tn, part='shirt', res=90)
    wound = ((-.07, -.2, 1.22), None, (.062, .06, .05), .008)
    P = lambda q: q  # noqa: E731
    sh = blotch(12, .55, 2, '#2f2a22')
    shirt = '#6f7466'
    body(shirt, H, .88, arms, legs, top=shirt, lean=-.09, muscle=.85, part='shirt', grow=.014, m='weave', tint=sh, res=130, bump=lambda p: folds((9, 9, 4), .009, 5)(p)+.05*np.clip(1-np.linalg.norm((p-np.array([-.07, -.17, 1.22]))/[.07, .2, .055], axis=-1), 0, 1),
         clip=[((0, 0, .94), (0, 0, -1)), ((0, -.09, 1.5), (0, -.25, 1))])
    for i, s in enumerate(sides()):
        p, d, e, a = J['arms'][i]
        n = .62 if s > 0 else 1.12
        q = a+(e-a)*n if n < 1 else e+(p-e)*.3
        body(shirt, H, .88, arms, legs, top=shirt, lean=-.09, part='arms', grow=.013, m='weave', tint=sh, res=95, bump=folds((14, 14, 14), .007, 6+i), only=lambda P, i=i: [(*v[:-1], shirt) for v in P[6*i:6*i+6]], clip=[(tuple(q/H*1.8), tuple(unit(d if n > 1 else e-a)))])
        with framed(q, d if n > 1 else unit(e-a), (0, -1, 0)):
            rags(.05, .012, 7, .075, 'weave'+shirt, w=.045)
    body(g, H, .9, arms, legs, low='#4a4540', top='#4a4540', m='weave', part='legs', grow=.013, res=130, bump=folds((9, 9, 5), .009, 8), tint=blotch(9, .5, 6, '#2a211a'), clip=[((0, 0, 1.0), (0, 0, 1)), ((0, 0, .2), (0, 0, -1))])
    for i, s in enumerate(sides()):
        an, d, k = J['legs'][i]
        with framed(np.array([an[0], an[1], .205])+(k-an)*.02, d, (0, -1, 0)):
            rags(.052, .0, 7, .08, 'weave#4a4540', w=.05)
    tube([(.142*math.cos(t), -.01+.108*math.sin(t), .95+.01*math.sin(t*2)) for t in np.arange(26)*TAU/26], .019, 'strap#33261c', 9, 0, True, flat=.35); box(.05, .012, .04, (.02, -.124, .93), 'strap#5a4a3a')
    with framed((0, 0, .945), (0, 0, -1), (0, -1, 0)):
        rags(.15, .0, 12, .13, 'weave'+shirt, w=.075, ry=.115)
    # open ribs
    with at(-.068, -.142, 1.17):
        ball(.052, (0, .025, .012), 'gloss#5a1512', s=(1, .5, .95), seg=20, rows=12)
        for i in range(4):
            tube([(-.05, .012, -.028+i*.024), (-.02, -.02, -.022+i*.025), (.02, -.026, -.018+i*.025), (.05, .0, -.016+i*.024)], [.0055, .0068, .006, .005], 'ivory', 8)
        for i in range(5):
            tube([(rand(-.03, .03), -.015, -.03), (rand(-.04, .04), -.032, -.075), (rand(-.03, .03), -.024, -.13)], [.007, .005, .001], 'gloss#4a100e', 7)
    limbs(J, g, .97, (.42, .3), claw='gloss#4a4030', palm=((.15, .1, -1), (-.1, .15, -1)), tint=tn, clawl=.012)
    c = J['head']+[.012, -.04, -.012]
    head(tuple(c), g, .98, brow=1.1, jaw=.86, cheek=.8, nose=.7, eye=('#dcd6b0', '#a8b49a'), ears='round', age=2.4, sunk=.004, tint=tn, lid='#5a4a4a', mouth='#6a5548', gape=.011, bump=lambda p: .0022*smooth(p, 60, 5))
    for i in range(7):
        x = (i-3)*.0062
        lathe([(.003, 0), (.0024, .004), (.0008, .0072)], tuple(c+[x, -.0935+abs(x)*.25, -.0585]), 'ivory#b8a878', 6, (180, 0, 0))
        if i not in (2, 5):
            lathe([(.003, 0), (.0024, .004), (.0008, .006)], tuple(c+[x, -.0895+abs(x)*.25, -.0765]), 'ivory#b8a878', 6)
    with at(*(c+[.043, -.052, .09])):
        sculpt([((0, 0, 0), None, (.026, .026, .018), 0, '#6a1c18'), ((.008, -.006, .006), None, (.013, .014, .01), 0, '#a89a7a')], .004, 36, 'gloss', bump=lambda p: .0024*smooth(p, 160, 3), rot=(35, 25, 0))
    bald = lambda d: d[2] > -.35 and (d[1] > -.3 or d[2] > .7) and not (d[0] > .15 and d[1] < .0) and math.sin(d[0]*7+1)*math.sin(d[1]*6)*math.sin(d[2]*8+2) > -.5
    locks(c, 330, lambda d: .05+.09*max(0, 1-d[2]), .0105, ('#17120e', '#4a3c2e'), bald, .083, .106, .098, comb=lambda d: (d[0]*1.2, .7, -1.1), drop=.9, lift=.12)
    boot(J['legs'][0][0], -1, 'strap#3a3028', 1., .17); boot(J['legs'][1][0], 1, 'strap#3a3028', 1., .17)


@asset('creatures', 'werewolf-howling', MON+' survival-horror', 'monster wolf enemy beast')
def _():
    thrift(2.6)
    f, dk, lt = '#6b615a', '#3a3432', '#a39482'
    H, h = 2.05, 2.05/1.8
    arms = (((-.42, .1, 1.18), (-.52, -.18, .98)), ((.42, .1, 1.18), (.52, -.18, .98)))
    P, hands = [], []
    P += [((0, .03, .98), None, (.145, .12, .12), 0, f), ((0, -.01, 1.12), None, (.125, .1, .14), 0, lt), ((0, -.02, 1.33), None, (.2, .145, .18), 0, f), ((0, -.09, 1.33), None, (.12, .08, .13), 0, lt), ((0, .02, 1.46), (0, -.02, 1.62), .11, .085, f)]
    for i, s in enumerate(sides()):
        e, q = (np.array(v) for v in arms[i])
        a = np.array([s*.23, .0, 1.44])
        hands.append((q*h, unit(q-e), e*h, a*h))
        P += [(tuple(a), None, (.095, .095, .095), 0, f), (tuple(a), tuple(e), .068, .045, f), (tuple(a+(e-a)*.5-[0, .025, 0]), None, (.052, .052, .09), 0, f), (tuple(e), tuple(q), .05, .034, f), (tuple(e+(q-e)*.2), tuple(e+(q-e)*.5), .056, .042, f), ((s*.09, -.08, 1.38), None, (.09, .05, .065), 0, f),
              ((s*.12, .04, .95), None, (.095, .1, .11), 0, f), ((s*.12, .0, .92), (s*.17, -.15, .6), .1, .066, f), ((s*.17, -.15, .6), (s*.18, .11, .3), .062, .036, f), ((s*.17, -.1, .56), (s*.175, .02, .42), .062, .045, f), ((s*.18, .11, .3), (s*.19, -.0, .07), .036, .036, dk),
              ((s*.19, -.0, .05), (s*.2, -.1, .035), .042, .044, dk)]
        for j in range(4):
            x = s*.2+(j-1.5)*.027
            P.append(((x, -.09, .04), (x*1.0+(j-1.5)*.008, -.155, .025), .021, .017, dk))
    P += [((0, .1, .98), (0, .34, .86), .04, .066, f), ((0, .34, .86), (0, .5, .6), .068, .06, f), ((0, .5, .6), (0, .53, .42), .055, .01, dk)]
    fr = lambda p: .009*np.sin(smooth(p*[1, 1, .35], 16, 3)*7)*np.clip((p[..., 2]-.3)*3, .15, 1)  # noqa: E731
    tn = lambda V, C: C*(.72+.42*np.clip(.5+.5*smooth(V*[1, 1, .3], 17, 3), 0, 1))[:, None]  # noqa: E731
    with at(s=h):
        sculpt(P, .026, 150, 'pelt', bump=fr, tint=tn)

        def comb(p):
            x, y, z = p.T
            arm = np.abs(x) > .27*h
            return np.c_[np.where(arm, np.sign(x)*.25, x*.4), np.where(z < 1.0*h, .25, y*.5+np.where(arm, -.2, 0)), np.full(len(p), -1.)]
        long = lambda p: h*(.045+.05*np.exp(-((p[:, 2]/h-1.44)/.16)**2)+.03*np.exp(-((p[:, 2]/h-.95)/.09)**2)+.02*(p[:, 1] > .3*h))  # noqa: E731
        fur(long, comb, n=2600, w=.55, lift=.30, bend=.5, vary=.2, where=lambda p: p[:, 2] > .13*h)
        fur(lambda p: long(p)*.7, comb, [S.parts[-2]], 1500, .5, .22, vary=.2, where=lambda p: p[:, 2] > .13*h)
        for s in sides():
            for j in range(4):
                x = s*.2+(j-1.5)*.035
                tube([(x, -.165, .034), (x*1.01, -.19, .03), (x*1.01, -.205, .004)], [.01, .008, .001], 'gloss#17130f', 8)
        # head thrown back
        with at(0, -.035, 1.66, (-38, 0, 0)):
            M = [((0, .015, .05), None, (.085, .1, .08), 0, f), ((0, -.05, .045), (0, -.19, .035), .058, .034, f), ((0, -.19, .04), None, (.031, .032, .026), 0, f), ((0, -.02, .0), None, (.07, .08, .07), 0, f)]
            for s in sides():
                M += [((s*.05, -.055, .075), None, (.03, .035, .018), 0, f), ((s*.06, -.03, .02), None, (.035, .05, .04), 0, lt), ((s*.022, -.17, .025), None, (.018, .04, .016), 0, lt)]
            gum = [((0, -.12, .004), None, (.042, .13, .018), .008)]
            sculpt(M, .017, 110, 'pelt', cuts=gum+[((s*.036, -.1, .068), None, (.017, .018, .011), .005) for s in sides()]+[((s*.012, -.222, .042), None, (.006, .008, .005), .002) for s in sides()], bump=lambda p: .0035*np.sin(smooth(p*[1, .4, 1], 38, 5)*6)*np.clip((p[..., 1]+.15)*9, 0, 1), tint=tn)
            A = np.linalg.inv(S.stack[-1])
            loc = lambda p: p @ A[:3, :3].T+A[:3, 3]  # noqa: E731
            back = S.stack[-1][:3, :3] @ np.array([0, .9, -.35])
            fur(lambda p: h*(.018+.055*np.clip((loc(p)[:, 1]+.09)*7, 0, 1)), tuple(back), n=1000, w=.5, lift=.30, vary=.2,
                where=lambda p: (loc(p)[:, 1] > -.155) & ((loc(p)[:, 2] > .012) | (loc(p)[:, 1] > -.03)) & (np.hypot((np.abs(loc(p)[:, 0])-.036)/.02, (loc(p)[:, 1]+.095)/.02) > 1))
            with at(0, -.02, -.01, (30, 0, 0)):
                sculpt([((0, .0, -.01), (0, -.14, -.012), .038, .021, f), ((0, -.145, -.008), None, (.022, .022, .016), 0, f), ((0, .02, -.01), None, (.052, .04, .035), 0, f)], .014, 80, 'pelt', cuts=[((0, -.09, .02), None, (.026, .085, .022), .004)], tint=tn)
                tube([(0, .0, .006), (0, -.06, .016), (0, -.12, .014), (0, -.15, .022)], [.022, .021, .017, .008], 'gloss#b04a55', 12, 4, flat=.4)
                for s in sides():
                    for j in range(6):
                        y, big = -.045-.02*j, j == 5
                        lathe([(.0062+.003*big, 0), (.004+.002*big, .012+.012*big), (0, .02+.02*big)], (s*(.026-.0018*j), y-.004*big, .002), 'ivory', 8)
            for s in sides():
                for j in range(7):
                    y, big = -.055-.021*j, j == 5
                    lathe([(.0066+.0035*big, 0), (.0042+.002*big, .012+.012*big), (0, .02+.023*big)], (s*(.037-.0025*j), y, .012), 'ivory', 8, (180, 0, 0))
                ball(.0125, (s*.037, -.0885, .069), 'glow#ffb020*1.2', seg=14, rows=9); ball(.005, (s*.04, -.0995, .071), 'black', s=(.6, .7, 1.3), seg=10, rows=7)
                tube([(s*.022, -.105, .079), (s*.04, -.1, .084), (s*.056, -.08, .08)], [.004, .008, .004], 'pelt'+dk, 8)
                sculpt([((s*.05, .035, .085), (s*.078, .06, .2), .031, .004, f), ((s*.05, .03, .09), None, (.034, .026, .034), 0, f)], .008, 56, 'pelt', cuts=[((s*.058, .008, .108), (s*.076, .036, .182), .02, .003, .003)], tint=lambda V, C: C*.85)
            ball(.02, (0, -.222, .055), 'gloss#120f10', s=(1.05, .8, .75), seg=16, rows=11)
    for i, s in enumerate(sides()):
        p, d, e, a = hands[i]
        hand(p, d, (-s*.3, -.9, .2), s, dk, 1.45, .5, 'pelt', 'gloss#17130f', spread=.24, clawl=.05)


@asset('creatures', 'mummy-wrapped', MON+' survival-horror', 'monster undead egypt enemy')
def _():
    b, dk = '#cdb98c', '#7a6644'
    H, h = 1.8, 1.
    arms = (((-.28, -.13, 1.2), (-.24, -.42, 1.24)), ((.29, -.04, 1.14), (.27, -.32, 1.02)))
    legs = (((-.11, -.06, .5), (-.14, -.08, .1)), ((.115, .0, .5), (.15, .12, .1)))

    # bandage courses: a slanted saw wave gives every turn its own raised lip
    def wrap(p):
        q = p[..., 2]*1.0+.32*p[..., 0]*np.sin(p[..., 2]*7)+.16*p[..., 1]+.012*smooth(p, 7, 4)
        s = (q/.043) % 1
        q2 = p[..., 2]-.4*p[..., 0]+.1*p[..., 1]+.01*smooth(p, 6, 8)
        s2 = (q2/.071) % 1
        return -.0085*s-.005*np.where(s2 < .55, 1, 0)*(1-s2)+.002*smooth(p, 30, 5)

    def dirt(V, C):
        q = V[:, 2]+.32*V[:, 0]*np.sin(V[:, 2]*7)+.16*V[:, 1]+.012*smooth(V, 7, 4)
        s = (q/.043) % 1
        k = np.clip(1-s*3.5, 0, 1)*.55+.35*np.clip(smooth(V, 6, 3), 0, 1)
        return C*(1-k)[:, None]+lin(dk)*k[:, None]*.7
    J = body(b, H, .92, arms, legs, lean=-.045, muscle=.85, neck=.95, m='wrap', bump=wrap, tint=dirt, res=210, k=.02)
    hands = limbs(J, b, 1., (.4, .55), m='wrap', palm=((.2, .1, -1), (-.2, .15, -1)), claw='gloss#4a3a26', clawl=.01, tint=lambda V, C: C*(.72+.28*np.sin(V[:, 2]*420+V[:, 0]*160))[:, None])
    c = J['head']+[0, -.02, -.012]
    with at(*c):
        wr = lambda p: -.0052*((((p[..., 2]+.35*p[..., 0]+.12*p[..., 1])/.027) % 1))-.0028*(((p[..., 2]-.5*p[..., 0])/.045) % 1)  # noqa: E731
        sculpt([((0, .015, .045), None, (.081, .1, .09), 0, b), ((0, -.028, -.015), None, (.064, .068, .088), 0, b), ((0, -.04, -.08), None, (.045, .045, .034), 0, b), ((0, -.09, .012), (0, -.102, -.012), .01, .013, b), ((0, .02, -.08), (0, .02, -.14), .055, .055, b)], .012, 120, 'wrap', bump=wr,
               cuts=[((s*.032, -.1, .012), None, (.021, .024, .0125), .003) for s in sides()]+[((0, -.1, -.062), None, (.027, .022, .009), .003)],
               tint=lambda V, C: C*(.6+.4*(((V[:, 2]+.35*V[:, 0]+.12*V[:, 1])/.027) % 1))[:, None])
        for s in sides():
            ball(.0115, (s*.032, -.0775, .012), 'glow#8aff4a*1.5', seg=14, rows=9)
        for i in range(6):
            lathe([(.0036, 0), (.0025, .005), (.001, .008)], ((i-2.5)*.0078, -.083, -.055), 'ivory#a08c5c', 6, (180, 0, 0))
    # loose ends
    for i in range(9):
        a, z, l = i*2.4, rand(.75, 1.4), rand(.12, .34)
        r = np.interp(z, [.7, .95, 1.1, 1.3, 1.45], [.13, .15, .13, .165, .17])
        o = np.array([r*math.cos(a), .72*r*math.sin(a), z])
        d = unit([math.cos(a), math.sin(a), 0])
        t = np.array([-d[1], d[0], 0])
        sheet(lambda u, v: o+d*(.004+.055*math.sin(v*2.4)+.012*math.sin(v*9+i))+t*(u-.5)*.032*(1-.3*v)+np.array([0, 0, -l*v+.01*math.sin(u*20)*v]), 4, 14, 'wrap#c4b083', .0025)
    for (p, d, e, a), s, l in ((J['arms'][0], -1, .42), (J['arms'][1], 1, .3)):
        q = e+(p-e)*.75
        sheet(lambda u, v: q+np.array([s*(.01+.03*math.sin(v*3)), .0+(u-.5)*.036+.05*math.sin(v*4+s), -.025-l*v]), 4, 18, 'wrap#c4b083', .0025)
    # scarab pectoral and collar
    for k in range(3):
        n = 26
        for i in range(n):
            t = math.radians(200+140*i/(n-1))
            r = .105+.02*k
            ball(.0085, (r*1.12*math.cos(t), -.045+r*.95*math.sin(t)*.8-.02*k, 1.505-.05*k*abs(math.sin(t))-.028*abs(math.sin(t))), ('gold', 'gloss#1f8a94', 'gloss#a8322a')[k], s=(.8, 1, 1.2), seg=8, rows=6)
    with at(0, -.17, 1.33, (-8, 0, 0)):
        ball(.028, m='gloss#1f8a94', s=(.85, .5, 1.1), seg=18, rows=12); ball(.0135, (0, -.004, .03), 'gold', s=(1, .6, .8), seg=12, rows=8)
        for s in sides():
            for k in range(6):
                with at(s*.02, 0, .0, (0, s*(52-k*17), 0)):
                    box(.0095, .006, .052-.003*k, (s*.003, 0, .006), ('gold', 'gloss#a8322a', 'gloss#1f8a94')[k % 3], b=.002)
    for i in (0, 1):
        an = J['legs'][i][0]
        with at(an[0], an[1], 0, (0, 0, (-8, 8)[i])):
            sculpt([((0, .012, .13), (0, .012, .05), .046, .042), ((0, .03, .035), None, (.036, .042, .035), 0), ((0, -.03, .045), (0, -.12, .026), .038, .031), *[(((j-2)*.014, -.12, .02), ((j-2)*.016, -.158+abs(j-1.2)*.007, .014), .0125, .011) for j in range(5)]], .012, 80, 'wrap',
                   bump=lambda p: -.005*(((p[..., 2]-.55*p[..., 1])/.028) % 1), tint=lambda V, C: (np.ones_like(C)*lin(b))*(.62+.38*(((V[:, 2]-.55*V[:, 1])/.028) % 1))[:, None], clip=[((0, 0, .002), (0, 0, -1))])


@asset('creatures', 'vampire-lord', MON+' cinematic-choice-adventure', 'monster undead gothic enemy')
def _():
    sk = '#e0d6d0'
    H = 1.88
    h = H/1.8
    arms = (((-.32, .03, 1.2), (-.27, -.24, 1.3)), ((.32, .06, 1.17), (.3, -.13, 1.0)))
    J = body(sk, H, .95, arms, lean=0, muscle=.95, top='#17151b', m='weave', part='coat', grow=.012, res=150, bump=folds((10, 10, 5), .0055, 3), only=lambda P: [(*q[:-1], '#17151b') for q in P if not (q[1] is not None and q[2] == .06)], clip=[((0, 0, .99), (0, 0, -1))])
    body(sk, H, .97, arms, low='#121117', top='#121117', m='weave', part='legs', res=130, grow=.008, bump=folds((9, 9, 5), .005, 7), clip=[((0, 0, 1.06), (0, 0, 1)), ((0, 0, .3), (0, 0, -1))])
    body(sk, H, .95, arms, part='shirt', res=60, only=lambda P: [q for q in P if q[1] is not None and q[2] == .06])
    # brocade waistcoat with gold piping and buttons
    vest = '#7d1622'
    body(vest, H, .955, arms, top=vest, m='weave', part='shirt', grow=.023, res=130, only=lambda P: [(*q[:-1], vest) for q in P if q[1] is None], clip=[((0, 0, .985), (.0, 0, -1)), ((0, 0, 1.5), (0, 0, 1)), ((0, -.052, 1.2), (0, 1, 0)), ((.1, 0, 1.2), (1, -.1, .0)), ((-.1, 0, 1.2), (-1, -.1, 0))],
         tint=lambda V, C: C*(1+.55*(np.sin(V[:, 0]*150)*np.sin(V[:, 2]*110) > .45))[:, None])
    for s in sides():
        tube([(s*.105, -.108, 1.045), (s*.108, -.125, 1.22), (s*.105, -.13, 1.4), (s*.075, -.105, 1.52)], .0045, 'gold', 8, 5)
        # lapels
        loft([[(s*.03, -.118, 1.56), (s*.085, -.1, 1.575), (s*.088, -.09, 1.57), (s*.035, -.108, 1.555)], [(s*.055, -.142, 1.46), (s*.155, -.115, 1.475), (s*.155, -.105, 1.47), (s*.055, -.13, 1.455)], [(s*.075, -.15, 1.36), (s*.12, -.135, 1.36), (s*.12, -.125, 1.36), (s*.075, -.138, 1.355)], [(s*.088, -.132, 1.2), (s*.1, -.126, 1.2), (s*.1, -.118, 1.2), (s*.088, -.12, 1.2)]], 'gloss#2a2430', soft=40, sm=3)
    for i in range(6):
        z = 1.08+i*.062
        ball(.0085, (0, -.148-.012*math.sin((z-1.05)*5.5), z), 'gold', s=(1, .6, 1), seg=12, rows=7)
    tube([(.0, -.155, 1.17), (.045, -.16, 1.13), (.09, -.145, 1.18)], .0022, 'gold', 6)
    # coat tails and belt sash
    for s in sides():
        sheet(lambda u, v: (s*(.02+.16*u+.03*v), .125+.05*v-.11*u*u+.008*math.sin(u*14)*v, 1.05-.5*v*(1-.25*u)), 14, 12, 'weave#17151b', .008)
    tube([(.15*math.cos(t), -.004+.12*math.sin(t), 1.045) for t in np.arange(28)*TAU/28], .024, 'gloss#5a0f1a', 10, 0, True, flat=.3)
    # cravat with ruby
    for k in range(4):
        sheet(lambda u, v: ((u-.5)*(.045+.03*v+.008*k), -.118-.028*math.sin(v*2.2)-.006*k+.009*math.sin(u*16+k), 1.575-.028*k-(.075)*v), 12, 8, 'weave#f0ece4', .003)
    with at(0, -.158, 1.548, (82, 0, 0)):
        lathe([(.016, 0), (.0165, .004), (.012, .007), (.011, .005)], m='gold', seg=20); ball(.0115, (0, 0, .004), 'gem#d01a30', s=(1, 1, .6), seg=16, rows=9)
    # high collar and cape, scarlet inside
    out, inn = 'velvet#1b1620', 'velvet#9c1626'
    R = lambda u, v, k: ((.215+.13*v**.8+k*.0)*math.sin((u-.5)*3.9), .02+(.17+.19*v)*math.cos((u-.5)*3.9)*.85, 1.565-1.5*v)  # noqa: E731

    def cape(k):
        def f(u, v):
            x, y, z = R(u, v, 0)
            w = .022*(.15+v)*math.cos(u*46)*(1 if abs(u-.5) < .49 else 0)
            q = 1+(w+k)/math.hypot(x, y)
            return x*q, y*q+.05*v*v, z+.018*math.cos(u*46)*v*v*0
        return f
    sheet(cape(.006), 92, 18, out, 0); sheet(lambda u, v: cape(-.002)(1-u, v), 92, 18, inn, 0)
    for u0 in (0, 1):
        tube([cape(.002)(u0, v) for v in np.linspace(0, 1, 12)], .007, 'gold', 8, 0)
    tube([cape(.002)(u, 1) for u in np.linspace(0, 1, 93)], .006, 'gold', 6, 0)
    col = lambda k: (lambda u, v: ((.125+.075*v+k)*math.sin((u-.5)*4.4), .015+(.1+.05*v+k)*math.cos((u-.5)*4.4), 1.545+.235*v*(.55+.45*abs(math.sin((u-.5)*3.6))**.7)))  # noqa: E731
    sheet(lambda u, v: col(.005)(u, v), 32, 8, out, 0); sheet(lambda u, v: col(-.002)(1-u, v), 32, 8, inn, 0)
    tube([col(.0015)(u, 1) for u in np.linspace(0, 1, 33)], .0042, 'gold', 7, 0)
    for s in sides():
        ball(.02, (s*.115, -.105, 1.555), 'gold', s=(1, .6, 1), seg=14, rows=9)
    chain((-.1, -.125, 1.55), (.1, -.125, 1.55), .02, .0028, 'gold', .055)
    # hands, cuffs and goblet
    g, l = limbs(J, sk, .98, (.62, .22), palm=((.95, 0, .2), (-.9, .3, 0)), claw='gloss#3a3234', clawl=.014)
    for i in (0, 1):
        p, d, e, a = J['arms'][i]
        with framed(p, d, (0, -1, 0)):
            pipe(.0445, .036, .055, (0, 0, .012), 'weave#141217', seg=22); torus(.0445, .0032, (0, 0, .064), 'gold', seg=24, seg2=6); torus(.044, .0035, (0, 0, .014), 'gold', seg=24, seg2=6)
            for j in range(12):
                with at(rot=(0, 0, j*30)):
                    leaf(.03, .024, (.028, 0, .004), 'weave#f0ece4', (0, 52, 0), droop=.1, t=.0015)
    with at(g[0]+.004, g[1]-.012, g[2]-.055):
        lathe([(0, 0), (.034, .0), (.035, .004), (.012, .012), (.006, .022), (.0055, .045), (.0095, .052), (.0055, .06), (.007, .082), (.03, .1), (.04, .125), (.041, .155), (.039, .156), (.037, .126), (.027, .104), (0, .092)], m='silver', seg=28, sm=0)
        cyl(.0385, .002, (0, 0, .143), 'liquid#7a0a16', seg=26); torus(.0408, .002, (0, 0, .128), 'gold', seg=28, seg2=6)
        for j in ring(6, .0405):
            ball(.004, (0, 0, .135), 'gem#c0182c', seg=8, rows=5)
    # head
    c = J['head']+[0, -.018, .0]
    head(tuple(c), sk, .99, brow=1.15, jaw=.88, cheek=1.15, nose=1.02, eye=('#f2e6e0', '#d01018'), ears='point', age=.5, lid='#9a7078', mouth='#8a3038', scowl=.8, gape=.0025, tint=lambda V, C: C*(1-.28*np.exp(-(((np.abs(V[:, 0])-.032)/.02)**2+((V[:, 2]-.004)/.016)**2))*(V[:, 1] < -.05))[:, None])
    for s in sides():
        lathe([(.0032, 0), (.002, .006), (0, .013)], tuple(c+[s*.0115, -.094, -.056]), 'white', 8, (180, 0, 0))
        tube([tuple(c+[s*.012, -.0915, .035]), tuple(c+[s*.032, -.092, .044]), tuple(c+[s*.056, -.074, .046])], [.0028, .0045, .0012], 'weave#141014', 7, 4)
    hr = '#17131a'
    sculpt([((0, .026, .052), None, (.076, .092, .081), 0), ((0, .055, -.005), None, (.068, .060, .085), 0)], .012, 84, 'strap~.2'+hr, at_=tuple(c), cuts=[((0, -.15, -.02), None, (.075, .1, .095), .004)], clip=[((0, -.03, -.045), (0, -.8, -.5))])
    line = lambda d: d[2] > .60-.35*abs(d[0])+.25*(abs(d[0]) < .22) if d[1] < -.30 else (d[2] > -.15 if d[1] < .05 else d[2] > -.75)
    for w, up, n in ((.020, .046, 240), (.013, .049, 190)):
        locks(c, n, lambda d: .13+.04*d[2], w, ('#0b090d', '#2c2630'), line, .078, .098, .086, comb=lambda d: (d[0]*.15, 1.5, -.45-.4*(d[1] > 0)), drop=.25, lift=.045, up=up)
    for i in (0, 1):
        boot(J['legs'][i][0], (-1, 1)[i], 'gloss#0f0d10', 1.02, .36, cuff='gloss#241c22')


@asset('creatures', 'cyclops-giant', MON, 'monster giant enemy humanoid')
def _():
    thrift(3)
    k, dk = '#bd8763', '#8a5640'
    tn = blotch(7, .32, 5, '#7a4634')
    H = 3.7
    q = H/1.8
    arms = (((-.44, .03, 1.12), (-.46, -.2, .93)), ((.45, .06, 1.12), (.48, -.13, .86)))
    legs = (((-.18, -.05, .48), (-.21, .03, .1)), ((.18, -.03, .48), (.22, .02, .1)))
    J = body(k, H, 1.5, arms, legs, belly=.075, lean=-.05, muscle=1.12, neck=1.75, m='skin', tint=lambda V, C: tn(V, C)*(1-.18*np.exp(-((V[:, 0]/.012)**2+((V[:, 2]-1.06)/.014)**2))[:, None]), res=170, shoulder=.98, bump=lambda p: .003*smooth(p, 24, 6)-.0*p[..., 0])
    g, l = limbs(J, k, 2.75, (1, .5), 'skin', palm=((.9, .15, .2), (-.9, .3, 0)), tint=tn, claw='ivory#a8946a', clawl=.012)
    c = J['head']+[0, -.1, .03]
    r = 2.5
    with at(*c, s=r):
        P = [((0, .02, .04), None, (.084, .095, .085), 0, k), ((0, -.025, -.025), None, (.07, .064, .085), 0, k), ((0, -.04, -.085), None, (.064, .05, .036), 0, k), ((0, -.088, -.105), None, (.03, .018, .02), 0, k), ((-.05, -.08, .058), (.05, -.08, .058), .0115, .0115, k), ((-.03, -.088, .066), (.03, -.088, .066), .0105, .0105, k),
             ((0, -.095, -.018), (0, -.112, -.033), .012, .02, k), ((0, -.084, -.062), None, (.034, .018, .018), 0, k), ((-.03, -.094, -.0605), (.03, -.094, -.0605), .0055, .0055, '#8a4a40'), ((-.026, -.093, -.081), (.026, -.093, -.081), .0075, .0075, '#8a4a40')]
        for s in sides():
            P += [((s*.05, -.062, -.022), None, (.026, .022, .02), 0, k), ((s*.018, -.1, -.034), None, (.011, .012, .009), 0, k), ((s*.058, -.015, -.075), None, (.02, .03, .028), 0, k)]
        sculpt(P, .010, 170, 'skin', bump=lambda p: .0011*smooth(p, 70, 4), cuts=[((0, -.112, .018), None, (.036, .036, .027), .006), ((-.034, -.104, -.0705), (0, -.112, -.068), .0050, .0050, .002), ((.034, -.104, -.0705), (0, -.112, -.068), .0050, .0050, .002)]+[((s*.0095, -.123, -.043), None, (.0052, .006, .005), .002) for s in sides()]+[((-.045, -.09, .092+.012*i), (.045, -.09, .092+.012*i), .0012, .0012, .005) for i in range(2)], tint=tn)
        eyeball((0, -.067, .017), (.05, -1, -.04), .0305, '#c07a1c', .42, .52, '#efe4d0', lid='skin'+dk, open_=.60, seg=40)
        for i in range(16):
            a = i*2.4
            u = np.array([math.cos(a), 0, math.sin(a)*.6])
            n = lambda f: tuple(np.array([0, -.067, .017])+.0308*unit(np.array([u[0]*f, -1, u[2]*f])))  # noqa: E731
            tube([n(1.25), n(.95+.1*(i % 2)), n(.72)], [.0006, .0004, .0002], 'gloss#b04038', 5, 3)
        for i in range(26):
            x = -.046+.092*i/25
            tube([(x, -.094+abs(x)*.25, .072), (x*1.1, -.107+abs(x)*.25, .079), (x*1.2, -.106+abs(x)*.25, .07-.004*(i % 3))], [.0025, .002, .0003], 'leather#2e1c14', 5, 2)
        for s in sides():
            tube([(s*.024, -.093, -.078), (s*.03, -.121, -.066), (s*.029, -.12, -.03)], [.0085, .0075, .0008], 'ivory', 10)
            sculpt([((s*.083, .01, -.012), None, (.011, .017, .022), 0, k), ((s*.09, .018, .014), None, (.012, .022, .024), 0, k), ((s*.095, .025, .025), (s*.112, .042, .045), .012, .003, k)], .006, 40, 'skin', cuts=[((s*.1, .008, .006), None, (.009, .013, .018), .003)])
            torus(.0085, .0016, (s*.092, .0, -.036), 'gold', axis='x', seg=18, seg2=6)
        V = [(.0245, 0), (.027, .004), (.024, .014), (.0225, .016), (.019, .034), (.0175, .036), (.012, .056), (0, .078)]
        lathe(V, (0, -.052, .108), 'ivory#c8b48a', 20, (16, 0, 0)); torus(.0275, .005, (0, -.0505, .109), 'skin'+dk, seg=22, seg2=8, rot=(16, 0, 0))
    # pelt kilt, skull belt
    def kilt(off, z0, l, w):
        return lambda u, v: ((.415+off+.05*v+w*math.sin(u*TAU*13))*math.cos(u*TAU), -.09+(.345+off+.05*v+w*math.sin(u*TAU*13))*math.sin(u*TAU)-.04*(1-v), z0-l*v*(1+.16*math.sin(u*TAU*9)+.1*math.sin(u*TAU*23)))
    sheet(kilt(0, 1.98, .72, .012), 110, 10, 'leather#5e412a', .03); sheet(kilt(.03, 2.0, .3, .02), 110, 6, 'leather#7d5c3c', .03)
    fur(.16, (0, 0, -1), n=700, w=.42, lift=.25)
    tube([(.45*math.cos(t), -.125+.39*math.sin(t), 1.99) for t in np.arange(36)*TAU/36], .055, 'leather#3a2618', 10, 0, True, flat=.35)
    for x, s in ((0, 1.25), (-.24, .85), (.24, .85)):
        with at(x, -.53+abs(x)*.45, 1.98, (0, 0, x*110), s):
            sculpt([((0, 0, .02), None, (.07, .075, .068), 0), ((0, -.025, -.04), None, (.045, .045, .045), 0)], .02, 50, 'ivory', cuts=[((e*.027, -.072, .012), None, (.02, .02, .021), .004) for e in sides()]+[((0, -.075, -.018), None, (.008, .02, .012), .003)]+[((t*.012, -.075, -.062), None, (.0025, .02, .02), .001) for t in range(-2, 3)])
    for i in (0, 1):
        p, d, e, a = J['arms'][i]
        for j in range(5):
            with framed(e+(p-e)*(.42+.12*j), d, (0, -1, 0)):
                torus(.108-.004*j, .022, m='leather#4a3020', seg=26, seg2=9, rot=(rand(-7, 7), rand(-7, 7), 0))
        an, s = J['legs'][i][0], (-1, 1)[i]
        with at(an[0], an[1], 0, (0, 0, s*12), 2.05):
            sculpt([((0, .012, .15), (0, .012, .05), .054, .052, k), ((0, .035, .04), None, (.045, .048, .04), 0, k), ((0, -.03, .055), (0, -.13, .032), .05, .045, k), *[((s*(j-1.6)*-.021, -.13, .028), (s*(j-1.6)*-.024, -.178+.008*j, .021), .021-.0022*j, .019-.0022*j, k) for j in range(5)]], .012, 84, 'skin', tint=tn, clip=[((0, 0, .002), (0, 0, -1))])
            for j in range(5):
                ball(.012-.0014*j, (s*(j-1.6)*-.024, -.19+.008*j, .03-.002*j), 'ivory#b09a70', s=(1, .8, .5), seg=10, rows=6)
    # club: tree root bound in iron
    p, d, _e, _a = J['arms'][0]
    with framed(g, (.02, .1, -1), (0, -1, 0)):
        w = lambda p_: .02*smooth(p_*[1, 1, .35], 9, 3)+.008*smooth(p_*[1, 1, .3], 26, 4)  # noqa: E731
        sculpt([((0, 0, -1.55), (0, 0, -.2), .14, .075), ((0, 0, -.2), (.0, 0, .45), .072, .06), ((.03, 0, .5), None, (.09, .085, .07), 0), ((0, 0, -1.6), None, (.22, .21, .26), 0), ((.05, -.1, -1.35), None, (.12, .12, .13), 0), ((-.1, .06, -1.2), None, (.1, .1, .1), 0)], .05, 150, 'bark', bump=w)
        for z, R in ((-1.75, .215), (-1.42, .218), (-1.05, .15)):
            pipe(R+.022, R-.02, .075, (0, 0, z), 'iron', 28)
            for j in ring(9, R+.02):
                with at(0, 0, z+.037, (0, 90, 0)):
                    lathe([(.028, 0), (.02, .03), (0, .11)] if z < -1.2 else [(.016, 0), (.012, .01), (0, .014)], m='iron', seg=9)


@asset('creatures', 'ghost-floating', MON+' virtual-pet maze-chase', 'monster spirit halloween')
def _():
    c0, c1 = '#8fc6e8', '#f6fbff'
    col = lambda V, C: mix(c0, c1, np.clip((V[:, 2]-.1)/.45, 0, 1)**.8)*(1-.1*np.clip(smooth(V, 9, 4), 0, 1))[:, None]  # noqa: E731
    P = [((0, 0, .78), None, (.2, .19, .2), 0), ((0, 0, .72), (0, .02, .4), .2, .225), ((0, .02, .4), (0, .04, .22), .225, .235)]
    for s in sides():
        P += [((s*.17, -.02, .6), (s*.31, -.1, .64), .075, .055), ((s*.31, -.1, .64), (s*.345, -.15, .73), .055, .042), ((s*.325, -.165, .735), (s*.31, -.185, .77), .02, .014), ((s*.35, -.17, .75), (s*.35, -.19, .795), .02, .014), ((s*.372, -.16, .74), (s*.385, -.175, .78), .018, .013)]

    def drape(p):
        a = np.arctan2(p[..., 1]-.02, p[..., 0])
        t = np.clip((.62-p[..., 2])/.5, 0, 1)
        return -t*(.022*np.cos(a*9+p[..., 2]*3)+.008*np.cos(a*17+1))
    def hem(p):
        a = np.arctan2(p[..., 1]-.02, p[..., 0])
        z = .1+.035*np.cos(a*9+.4)+.02*np.cos(a*5)
        return np.maximum(drape(p), -9)+np.where(p[..., 2] < z, (z-p[..., 2])*3, 0)
    sculpt(P, .035, 190, 'gloss', bump=hem, tint=col, cuts=[((0, .03, .02), None, (.19, .19, .3), .02), ((0, -.2, .665), None, (.034, .05, .042), .008), *[((s*.075, -.215, .785), None, (.045, .05, .062), .012) for s in sides()]], soft=85)
    ball(.05, (0, -.135, .663), 'gloss#1c2c48', s=(.9, .5, 1.1), seg=22, rows=14); ball(.028, (0, -.163, .642), 'gloss#e87a8c', s=(1, .55, .6), seg=16, rows=10)
    for s in sides():
        ball(.05, (s*.075, -.152, .785), 'gloss#16223a', s=(.8, .6, 1.12), seg=26, rows=18); ball(.014, (s*.075+.014, -.184, .812), 'glow#ffffff', seg=12, rows=8); ball(.007, (s*.075-.012, -.184, .762), 'glow#bfe4ff', seg=10, rows=7)
        ball(.03, (s*.135, -.146, .71), 'gloss#f2a4b4', s=(1, .3, .6), seg=16, rows=9, rot=(0, 0, s*38))
        tube([(s*.045, -.186, .868), (s*.08, -.18, .884), (s*.115, -.156, .872)], [.003, .0065, .002], 'gloss#9cc4dc', 8)
    # trailing wisps
    for i in range(5):
        a = i*TAU/5+.5
        x, y = .15*math.cos(a), .15*math.sin(a)+.03
        tube([(x, y, .16), (x*1.25, y*1.2, .09), (x*1.05+.03, y*1.1+.03, .045), (x*1.4, y*1.3+.05, .0)], [.03, .021, .013, .001], 'gloss#8fc6e8', 10, 5)
    for i in range(7):
        a = i*2.4
        ball(.007+.004*(i % 3), (.4*math.cos(a), .3*math.sin(a)+.05, .25+.09*i), 'glow#a8e0ff*1.2', seg=10, rows=7)


@asset('creatures', 'mimic-chest', MON, 'monster treasure trap enemy')
def _():
    thrift(2)
    fl, dk = '#a0304a', '#5a1428'
    def boards(w, h, t, n, at_, axis='x'):
        for i in range(n):
            hh = h/n
            box(w, t, hh-.004, (at_[0], at_[1], at_[2]+hh*i), 'wood'+pick('#7a4a28', '#85532e', '#6b4022'), grain='x', b=.006)
    for s in sides():
        boards(.78, .34, .035, 4, (0, s*.232, .03))
        with at(s*.385, 0, .03, (0, 0, 90)):
            boards(.44, .34, .035, 4, (0, 0, 0))
    box(.72, .44, .03, (0, 0, .02), 'wood#5a361e')
    for x in (-.33, 0, .33):
        for s in sides():
            box(.06, .012, .345, (x, s*.255, .028), 'iron'); nails([(x+q*.017, s*.262, z) for q in sides() for z in (.06, .18, .34)], .008, 'iron#8a8d90', (0, s, 0))
        box(.06, .52, .012, (x, 0, .008), 'iron')
    for x in sides():
        for y in sides():
            box(.05, .05, .36, (x*.388, y*.236, .015), 'iron', b=.008); lathe([(.034, 0), (.04, .02), (.026, .035), (0, .036)], (x*.36, y*.21, -.02), 'iron', 16)
        torus(.045, .009, (x*.42, 0, .2), 'iron', axis='x', seg=22, seg2=8); box(.02, .09, .05, (x*.408, 0, .22), 'iron')
    # gums: a wet ridge that grips every tooth, with a dark throat below
    rim = lambda t: (.36*np.sign(math.cos(t))*abs(math.cos(t))**.35, .215*np.sign(math.sin(t))*abs(math.sin(t))**.35)  # noqa: E731
    P = [(*rim(t), .372) for t in np.linspace(0, TAU, 40, endpoint=False)]
    sculpt([(P[i], P[(i+1) % 40], .03+.006*math.sin(i*2.1), .03+.006*math.sin((i+1)*2.1), fl) for i in range(40)], .01, 120, 'gloss', bump=lambda p: .003*smooth(p, 34, 3), tint=blotch(18, .35, 5, dk))
    sheet(lambda u, v: ((u-.5)*.7, (v-.5)*.4, .35-.14*math.sin(math.pi*u)*math.sin(math.pi*v)+.008*math.sin(u*31)*math.cos(v*23)), 28, 18, 'gloss#4a0f1e', 0)

    def fang(l, r, bend=.012):
        p = tube([(0, 0, -.012), (0, -bend*.3, l*.45), (0, bend, l)], [r, r*.72, r*.04], 'ivory', 12, 6)
        z = p.local[:, 2]
        p.tint, p.mat = mix('#8a6238', '#efe4c4', np.clip(z/l*2.2, 0, 1)), 'ivory#ffffff'
    for i in range(9):
        with at(-.32+i*.08, -.222+.01*(i % 2), .392, (rand(-7, 7), rand(-9, 9), 0)):
            fang(.075+.055*((i+1) % 2)+rand(0, .02), .0215)
    for s in sides():
        for i in range(4):
            with at(s*.36, -.13+i*.09, .392, (0, s*rand(4, 14), s*90)):
                fang(rand(.05, .085), .017)
    with node('lid', 0, .25, .385, (-46, 0, 0)):
        n = 7
        for i in range(n):
            a = math.pi*(i+.5)/n
            with at(0, -.25+.243*math.cos(a), .02+.243*math.sin(a), (math.degrees(a)-90, 0, 0)):
                box(.78, .108, .03, (0, 0, -.015), 'wood'+pick('#7a4a28', '#85532e', '#6b4022'), grain='x', b=.006)
        for x in sides():
            extr(np.vstack([arc(.236, 0, 180, 18, -.25, .02), [(-.486, -.0), (-.014, -.0)]]), .03, (x*.374, 0, 0), 'wood#6b4022', 'yz')
        for x in (-.33, 0, .33):
            extr(np.vstack([arc(.272, 0, 180, 22, -.25, .02), arc(.255, 180, 0, 22, -.25, .02)]), .06, (x, 0, 0), 'iron', 'yz', b=.003)
            for a in (18, 60, 90, 120, 162):
                r = math.radians(a)
                nails([(x+q*.017, -.25+.271*math.cos(r), .02+.271*math.sin(r)) for q in sides()], .008, 'iron#8a8d90', (0, math.cos(r), math.sin(r)))
        for s in sides():
            box(.8, .02, .045, (0, -.25+s*.25, -.005), 'iron')
        L = [(.36*np.sign(math.cos(t))*abs(math.cos(t))**.35, -.25+.215*np.sign(math.sin(t))*abs(math.sin(t))**.35, .0) for t in np.linspace(0, TAU, 40, endpoint=False)]
        sculpt([(L[i], L[(i+1) % 40], .029, .029, fl) for i in range(40)], .01, 120, 'gloss', bump=lambda p: .003*smooth(p, 34, 7), tint=blotch(18, .35, 8, dk))
        sheet(lambda u, v: ((u-.5)*.7, -.25+(v-.5)*.42, .02+.17*math.sin(math.pi*u)**.5*math.sin(math.pi*v)+.009*math.sin(v*44)), 20, 24, 'gloss#5a1428', 0)
        for i in range(9):
            with at(-.32+i*.08, -.472-.006*(i % 2), -.016, (180+rand(-7, 7), rand(-9, 9), 0)):
                fang(.07+.06*(i % 2)+rand(0, .02), .0215, -.012)
        for s in sides():
            for i in range(4):
                with at(s*.36, -.38+i*.09, -.016, (180, 0, s*90)):
                    fang(rand(.05, .08), .016)
        box(.1, .02, .11, (0, -.505, -.03), 'brass', b=.006); cyl(.012, .012, (0, -.514, .03), 'black', axis='y'); box(.008, .01, .03, (0, -.515, -.01), 'black', b=0)
    # tongue with a groove and taste buds
    T = spline([(0, .1, .36), (0, -.06, .445), (.02, -.25, .455), (.07, -.35, .36), (.11, -.385, .2), (.1, -.44, .1), (.06, -.52, .07), (.09, -.58, .1)], 6)
    W = np.interp(np.linspace(0, 1, len(T)), [0, .3, .7, .92, 1], [.085, .1, .085, .05, .006])
    rings = []
    D = np.gradient(T, axis=0)
    for p, d, w in zip(T, D, W):
        d = unit(d); x = np.array([1., 0, 0]); x = unit(x-d*(x @ d)); nn = np.cross(d, x)
        nn = nn if nn @ np.array([0, -1, 1.]) > 0 else -nn
        t = np.arange(24)*TAU/24
        up = np.where(np.sin(t) > 0, .3-.2*np.exp(-(np.cos(t)/.18)**2), .26)*np.sin(t)
        rings.append(p+w*(np.cos(t)[:, None]*x+up[:, None]*nn))
    loft(rings, 'gloss#d2506c', soft=75)
    for i in range(70):
        j = 6+int(rand(0, len(T)-14))
        d = unit(D[j]); x = unit(np.array([1., 0, 0])-d*d[0]); nn = np.cross(d, x); nn = nn if nn @ np.array([0, -1, 1.]) > 0 else -nn
        u = rand(-.75, .75)
        u += .15*np.sign(u)
        ball(.0052, tuple(T[j]+W[j]*(u*x+.24*math.sqrt(max(0, 1-u*u))*nn)), 'gloss#e87a90', seg=7, rows=5)
    # eyes on stalks and grasping legs
    for s in sides():
        tube([(s*.2, .12, .36), (s*.23, .07, .5), (s*.19, .0, .585)], [.036, .026, .032], 'gloss'+fl, 12); ball(.058, (s*.19, -.012, .605), 'gloss#f2e9a8', seg=26, rows=18); ball(.03, (s*.187, -.05, .608), 'gloss#e8941a', s=(1, .6, 1), seg=20, rows=12); ball(.017, (s*.185, -.0655, .608), 'black', s=(.4, .4, 1.35), seg=14, rows=10)
        ball(.0625, (s*.19, -.006, .607), 'gloss'+fl, seg=24, rows=14, lo=22, rot=(18, s*14, 0)); ball(.0615, (s*.19, -.008, .603), 'gloss'+fl, seg=24, rows=14, hi=-34, rot=(-8, 0, 0))
        for y in sides():
            Q = [(s*.37, y*.17, .1), (s*.5, y*.24, .23), (s*.6, y*.27, .12), (s*.62, y*.29, .012)]
            tube(Q, [.036, .032, .022, .012], 'gloss'+fl, 12, 6)
            ball(.034, Q[1], 'gloss'+dk, seg=14, rows=9)
            for j in range(3):
                a = math.radians((-35, 0, 35)[j]+(0 if s > 0 else 180))
                tube([(Q[3][0], Q[3][1], .018), (Q[3][0]+.045*math.cos(a), Q[3][1]+.045*math.sin(a), .022), (Q[3][0]+.075*math.cos(a), Q[3][1]+.075*math.sin(a), .0)], [.013, .01, .001], 'ivory#3a2a22', 8)
    for i in range(16):
        a = i*2.4
        with at(.24*math.cos(a)*rand(.3, 1), .02+.1*math.sin(a), .3+.012*(i % 3), (rand(-30, 30), rand(-30, 30), 0)):
            cyl(.022, .004, m='gold', seg=16, b=.001)


@asset('creatures', 'treant-guardian', MON+' tactics-rpg', 'monster tree forest ent')
def _():
    thrift(2)
    b, lt = '#6a523c', '#8a7252'
    P = [((0, .02, .95), (0, 0, 2.0), .36, .34, b), ((0, -.02, 2.05), (0, -.03, 2.65), .37, .27, b), ((0, .0, 2.6), (0, .05, 3.0), .25, .14, b), ((0, -.1, 1.55), None, (.27, .27, .4), 0, lt)]
    roots, twigs = [], []
    for s in sides():
        P += [((s*.2, 0, 1.0), (s*.34, -.05, .5), .24, .18, b), ((s*.34, -.05, .5), (s*.36, .0, .12), .18, .2, b), ((s*.3, 0, 2.1), (s*.62, .02, 2.16), .24, .19, b), ((s*.62, .02, 2.16), (s*1.0, .06, 1.72), .17, .125, b), ((s*1.0, .06, 1.72), (s*1.04, -.34, 1.3), .13, .115, b), ((s*1.04, -.34, 1.3), (s*1.04, -.42, 1.17), .13, .12, b), ((s*.66, .05, 2.25), (s*.82, .1, 2.6), .1, .03, b), ((s*.5, .1, 2.3), (s*.5, .2, 2.72), .07, .02, b)]
        for i in range(6):
            a = math.radians(-90+(i-2)*52)+rand(-.15, .15)
            p1 = (s*.36+.27*math.cos(a), .27*math.sin(a), .07)
            l = rand(.42, .6)
            P += [((s*.36, 0, .13), p1, .1, .062, b), (p1, (s*.36+l*math.cos(a+.25), l*math.sin(a+.25), .02), .06, .015, b)]
        for i in range(4):
            x = s*1.04+(i-1.5)*.075
            k1 = (x+(i-1.5)*.03, -.55, .98-.02*(i % 2))
            P += [((x, -.43, 1.13), k1, .05, .038, b), (k1, (x+(i-1.5)*.02, -.5, .76), .036, .01, b)]
        P += [((s*.95, -.4, 1.15), (s*.86, -.52, 1.05), .048, .036, b), ((s*.86, -.52, 1.05), (s*.88, -.55, .9), .034, .01, b)]
        P += [((s*.03, -.29, 2.47), (s*.25, -.24, 2.56), .055, .045, b), ((s*.13, -.27, 2.22), None, (.07, .06, .05), 0, b)]
    P += [((0, -.28, 2.4), (0, -.42, 2.22), .05, .07, b), ((-.12, -.3, 2.02), (.12, -.3, 2.02), .05, .05, b), ((0, -.31, 1.94), (.03, -.36, 1.62), .06, .012, '#5f7a34'), ((-.09, -.3, 1.95), (-.1, -.34, 1.72), .05, .01, '#5f7a34'), ((.1, -.3, 1.95), (.12, -.33, 1.75), .05, .01, '#5f7a34')]

    def rind(p):
        a = np.arctan2(p[..., 1], p[..., 0])
        q = p*np.array([1, 1, .22])
        r = np.abs(smooth(q, 13, 3))
        return -.028*np.clip(r, 0, 1)**.6-.01*smooth(p, 24, 4)+.012

    def tn(V, C):
        r = np.clip(np.abs(smooth(V*[1, 1, .22], 13, 3)), 0, 1)**.6
        n = np.clip(smooth(V, 4, 11)*1.6-.15, 0, 1)*np.clip(.35+V[:, 2]*.2, 0, 1)
        C = C*(.5+.75*r)[:, None]
        return C*(1-n)[:, None]+lin('#5f7a34')*(n*(.6+.5*r))[:, None]
    sculpt(P, .055, 200, 'bark', bump=rind, tint=tn, cuts=[((s*.135, -.36, 2.41), None, (.085, .1, .055), .02) for s in sides()]+[((0, -.36, 2.095), None, (.15, .12, .032), .015), ((.27, -.26, 1.5), None, (.05, .09, .1), .02)], soft=62)
    for s in sides():
        ball(.055, (s*.135, -.262, 2.41), 'glow#b8ff4a*1.4', s=(1.15, .7, .75), seg=20, rows=12); ball(.02, (s*.135, -.3, 2.41), 'glow#f4ffd0*1.4', seg=12, rows=8)
    tips = []
    for i in range(11):
        a = i*2.4
        k = .55+.45*((i*7) % 11)/11
        e = np.array([.62*k*math.cos(a), .56*k*math.sin(a)+.08, 3.35+.35*(1-k)+.12*(i % 3)])
        m1 = np.array([.3*k*math.cos(a), .26*k*math.sin(a)+.06, 3.02])
        tube([(.09*math.cos(a), .05+.09*math.sin(a), 2.72), tuple(m1), tuple(e)], [.085, .055, .015], 'bark'+b, 9, 5); tips.append((e, 0))
        for j in range(2):
            q = m1+(e-m1)*rand(.3, .7)
            t = q+np.array([rand(-.22, .22), rand(-.22, .22), rand(.08, .25)])
            tube([tuple(q), tuple((q+t)/2+[0, 0, .03]), tuple(t)], [.025, .017, .005], 'bark'+b, 6, 3); tips.append((t, 0))
    tips += [((s*.82, .1, 2.62), 0) for s in sides()]+[((s*.5, .2, 2.74), 0) for s in sides()]
    foliage(tips[:-4]+[(np.array([0, .08, 3.75]), 0)], .3, 95, .15, .085, tint=('#2f5f22', '#97c050')); foliage(tips[-4:], .16, 60, .11, .06, tint=('#3f7a2a', '#a8cc58'))
    # moss, shelf fungus, hanging vines, a nest
    for x, y, z, r, s in ((-.62, -.02, 2.3, .2, 1), (.6, .0, 2.31, .17, 1), (.0, .3, 1.95, .16, .7), (-.36, -.18, .52, .13, .7)):
        V = foliage([(np.array([x, y, z]), 0)], r*.7, 130, .05, .022, tint=('#4a6a22', '#a4b84a'), flat=.45)
    for x, z, r in ((-.33, 1.62, .1), (-.35, 1.5, .075), (-.31, 1.74, .06), (.36, .75, .08)):
        with at(x, -.12, z, (0, 0, 200 if x < 0 else -20)):
            lathe([(0, 0), (r*.7, .004), (r, .022), (r*.93, .034), (r*.5, .046), (0, .05)], m='food#c8803a', seg=22)
            torus(r*.985, .007, (0, 0, .024), 'food#f0dcb0', seg=22, seg2=7)
    for i in range(6):
        s = -1 if i % 2 else 1
        x, y, z = s*(.55+.12*(i//2)), rand(-.1, .1), 2.12-.06*(i//2)
        l = rand(.45, .8)
        P = [(x, y-.1, z), (x+.03, y-.16, z-l*.4), (x-.02, y-.13, z-l*.75), (x+.02, y-.15, z-l)]
        tube(P, .008, 'leaf#4a6a2a', 6, 4)
        Q = spline(P, 5)
        for j, q in enumerate(Q[2::1]):
            blade_leaf(.07, .042, tuple(q), (0, 25, j*137), '#3f7028', '#86b04a', nu=4)


@asset('creatures', 'eyeball-monster-tentacle', MON+' monster-collector', 'monster floating eye enemy')
def _():
    thrift(3)
    c, dk, lt = '#7d4a92', '#43235a', '#c07ab0'
    with at(0, 0, .8):
        P = [((0, .03, 0), None, (.36, .34, .35), 0, c)]
        for s in sides():
            pts = [(.31*math.cos(a), -.2-.1*math.sin(a), .02+s*(.075+.17*math.sin(a))) for a in np.linspace(0, math.pi, 13)]
            P += [(pts[i], pts[i+1], .052, .052, lt if s < 0 else c) for i in range(12)]
        for i in range(9):
            a = math.radians(8+i*20.5)
            d = np.array([math.cos(a), .22+.1*(i % 2), math.sin(a)])
            P += [(tuple(d*.3), tuple(d*.4+[0, .02, 0]), .06, .032, c)]
        for i in range(11):
            a = i*2.39996
            r = .23*math.sqrt((i+.7)/11)
            P += [((r*math.cos(a), .02+r*math.sin(a), -.24), (r*1.1*math.cos(a), .02+r*1.1*math.sin(a), -.37), .06, .042, dk)]

        def skin(p):
            return .006*smooth(p, 13, 3)+.0035*smooth(p, 34, 5)-.012*np.clip(smooth(p, 9, 9)-.35, 0, 1)
        sculpt(P, .02, 165, 'gloss', bump=skin, tint=blotch(11, .55, 4, dk), cuts=[((0, -.42, .02), None, (.27, .3, .2), .02)])
        e = np.array([0, -.075, .02])
        ball(.272, tuple(e), 'gloss#f0e6da', seg=48, rows=32)
        # iris: a dished disc with radial fibres
        N, K = 64, 7
        V, C = [], []
        for j in range(K):
            t = j/(K-1)
            r = .055+.085*t
            for i in range(N):
                a = i*TAU/N
                V.append((r*math.cos(a), -math.sqrt(.272**2-r*r)-.004+.004*(1-t)*t, r*math.sin(a)))
                f = .55+.45*math.sin(i*2.1+j)*math.sin(i*.7)
                C.append(mix('#ffd23a', '#c8481a', t)*(.7+.45*f) if t < .97 else lin('#4a1a10'))
        emit(np.array(V)+e, [f for j in range(K-1) for i in range(N) for f in ((j*N+i, (j+1)*N+i, (j+1)*N+(i+1) % N), (j*N+i, (j+1)*N+(i+1) % N, j*N+(i+1) % N))], 'gloss', soft=80, tint=np.array(C))
        ball(.06, tuple(e+[0, -.268, 0]), 'gloss#08060a', s=(.5, .16, 1.05), seg=26, rows=16)
        ball(.024, tuple(e+[.05, -.268, .062]), 'glow#ffffff', s=(1, .3, 1), seg=14, rows=9, rot=(0, 0, 10))
        for i in range(30):
            a = i*TAU/30+rand(-.08, .08)
            q = lambda r, t: tuple(e+.2735*unit([math.sin(r)*math.cos(t), -math.cos(r), math.sin(r)*math.sin(t)]))  # noqa: E731
            w = rand(.55, .72)
            tube([q(1.25, a), q(1.0, a+.05), q(.8, a-.04), q(w, a+.03)], [.0034, .0026, .0018, .0004], 'gloss#b8303a', 6, 4)
            if i % 2:
                tube([q(.95, a+.03), q(.8, a+.12), q(w+.06, a+.15)], [.0018, .0012, .0003], 'gloss#b8303a', 5, 3)
        for i in range(9):
            a = math.radians(8+i*20.5)
            d = np.array([math.cos(a), .22+.1*(i % 2), math.sin(a)])
            p = d*.385+[0, .02, 0]
            l = .17+.05*(i % 3)
            tip = p+d*l+[0, -.09, .035*(i % 2)]
            Q = spline([p-d*.03, p+d*l*.45+[0, .05, 0], tip], 7)
            tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, .8, 1], [.034, .02, .027])*(1+.09*np.cos(np.arange(len(Q))*math.pi)), 'gloss'+c, 14, 0)
            ball(.046, tuple(tip), 'gloss#f0e6da', seg=24, rows=16); u = unit([-tip[0]*.35, -1, -tip[2]*.25])
            ball(.023, tuple(tip+u*.031), 'gloss#c8321e', seg=18, rows=11); ball(.0125, tuple(tip+u*.0465), 'gloss#08060a', seg=12, rows=8)
            ball(.0495, tuple(tip+[0, .006, .003]), 'gloss'+c, seg=22, rows=13, lo=15, rot=(12, 0, 0)); ball(.0502, tuple(tip+[0, .006, -.002]), 'gloss'+dk, seg=22, rows=13, hi=-28, rot=(-14, 0, 0))
        for i in range(11):
            a = i*2.39996
            r = .253*math.sqrt((i+.7)/11)
            x, y = math.cos(a), math.sin(a)
            l = rand(.3, .45)
            w = i*1.3
            Q = spline([(r*x, .02+r*y, -.35), (r*1.35*x, .02+r*1.35*y, -.35-l*.35), (r*1.1*x+.05*math.sin(w), .02+r*1.1*y+.05*math.cos(w), -.35-l*.7), (r*1.7*x, .02+r*1.7*y, -.35-l*.95), (r*1.9*x+.04*math.cos(w), .02+r*1.9*y+.04*math.sin(w), -.35-l*.85)], 7)
            tube(Q, [.043, .034, .023, .013, .003], 'gloss'+dk, 14, 0)
            D = np.gradient(Q, axis=0)
            for j in range(3, len(Q)-3, 2):
                d = unit(D[j]); n = unit(np.array([x, y, .2])-d*(np.array([x, y, .2]) @ d)); g = np.cross(d, n)
                R = np.interp(j/len(Q), [0, .25, .5, .75, 1], [.043, .034, .023, .013, .003])
                for s in sides():
                    q = Q[j]-n*R*.86+g*s*R*.42
                    ball(R*.3, tuple(q), 'gloss'+lt, seg=8, rows=5)


# ---- construction machines
CON = 'job-simulator driving-and-truck-sim city-builder tycoon'
Y_ = 'body#e8a41a'
GM = 'gunmetal'


def hatch(w, h, at_, rot=(0, 0, 0), m=Y_, louvres=0, t=.018):
    """Service door standing proud of a panel, facing -Y: hinges, latch and optional louvres."""
    with at(*at_, rot=rot):
        box(w, t, h, m=m, b=.006)
        for z in (.18, .78):
            cyl(.012, h*.1, (-w/2-.004, -t*.4, h*z), 'darksteel', seg=10)
        box(.05, .02, .09, (w*.4, -t*.6, h*.46), 'trim', b=.005)
        for i in range(louvres):
            box(w*.62, .02, .022, (-w*.04, -t*.55, h*(.2+.6*i/max(1, louvres-1))), 'trim', (-28, 0, 0), b=.002)


@asset('vehicles', 'excavator-tracked', CON, 'construction digger machine')
def _():
    thrift(3.5)
    for s in sides():
        crawler(3.5, .52, .82, (s*1.02, 0, 0), side=s)
        beam((s*.35, -.55, .58), (s*.95, -.95, .42), .3, .26, GM); beam((s*.35, .55, .58), (s*.95, .95, .42), .3, .26, GM)
    box(1.1, 1.5, .34, (0, 0, .42), GM); cyl(.62, .16, (0, 0, .76), 'darksteel', seg=40)
    for i in ring(16, .56, 11):
        cyl(.022, .02, (0, 0, .9), 'steel', seg=6, b=0)
    with node('upper', 0, 0, .95):
        box(2.45, 3.0, .22, (0, .45, 0), GM, b=.03)
        # counterweight with a rounded tail
        q = np.vstack([[(-1.2, .0), (1.2, .0)], arc(1.55, 38, 142, 18, 0, -.55)])
        with at(0, 1.42, .16):
            extr(np.c_[q[:, 0], q[:, 1]], 1.0, m=Y_, plane='xy', b=.07); extr(np.c_[q[:, 0], q[:, 1]]*1.012, .12, (0, 0, .1), 'trim', 'xy', b=.02)
            for s in sides():
                torus(.06, .016, (s*.7, .45, 1.0), 'darksteel', axis='y', seg=20, seg2=8)
            grille(.7, .42, (0, 1.01, .36), (0, 0, 180), 7)
        # engine house, side doors, walkway, tanks
        box(2.3, .95, .92, (0, .98, .2), Y_, b=.05); box(1.9, .8, .07, (0, .98, 1.12), Y_, b=.025)
        for i in range(5):
            box(1.5, .05, .03, (0, .72+i*.13, 1.185), 'trim', b=.008)
        for s in sides():
            hatch(.82, .72, (s*1.155, .98, .28), (0, 0, s*90), Y_, 6)
        box(.95, 1.35, .62, (.68, -.2, .2), Y_, b=.045); hatch(.78, .42, (.68, -.885, .28), m=Y_); box(.8, 1.1, .02, (.68, -.2, .82), 'darksteel', b=0)
        for i in range(9):
            box(.7, .03, .012, (.68, -.65+i*.11, .84), 'steel', b=0)
        cyl(.07, .05, (.9, .2, .82), 'trim', seg=18); rails([(1.13, -.8, .82), (1.13, .4, .82)], .019, Y_, h=.62); rails([(.28, .55, 1.12), (1.1, .55, 1.12), (1.1, 1.4, 1.12)], .016, Y_, h=.42, mid=False)
        exhaust((.62, 1.22, 1.15), .045, .5)
        cab(1.02, 1.55, 1.75, (-.7, -.26, .22), Y_, roof='body#d89214', sill=.33); mirror((-1.2, -.98, 1.0), (-1.42, -1.12, 1.62)); beacon((-.7, .22, 2.02), .06)
        ladder((-1.24, -.5, -.42), (-1.24, -.5, .16), .42, 3, GM, .018, (0, 1, 0))
        for s in sides():
            box(.05, .62, .5, (.1+s*.23, -.85, .16), Y_, b=.012); lamp((.68+s*.22, -.91, .73), .055, square=True)
        text('X340', .17, (1.178, .98, .02), 'trim', (0, 0, 90), t=.012)
    with node('boom', .1, -.95, 1.45):
        P = spline([(.18, -.18), (-.55, .62), (-1.35, 1.45), (-1.95, 1.7), (-2.75, 1.42), (-2.86, 1.2), (-2.7, 1.12), (-1.95, 1.3), (-1.5, 1.05), (-.75, .22), (.05, -.3)], 4, True)
        extr(P, .34, m=Y_, plane='yz', b=.02)
        for s in sides():
            extr(inset(P, .055), .012, (s*.176, 0, 0), 'body#d89214', 'yz', b=.003)
            ram((s*.3, -.42, -.5), (s*.3, -1.28, 1.02), .078); lamp((s*.1, -1.86, 1.82), .05, (0, -1, -.4), square=True)
        cyl(.13, .5, m='darksteel', axis='x', seg=24); cyl(.11, .62, (0, -1.28, 1.02), 'darksteel', axis='x', seg=20)
        ram((0, -1.35, 1.76), (0, -2.98, 1.86), .078, .6)
        for y, z in ((-1.35, 1.72), ):
            for s in sides():
                extr([(-.14, -.12), (.14, -.12), (.05, .13), (-.05, .13)], .03, (s*.12, y, z), Y_, 'yz')
        hoses([(.0, -.1, .15), (0, -.8, 1.08), (0, -1.5, 1.72), (0, -2.1, 1.8), (0, -2.75, 1.6)], 4, .045); text('TITAN', .17, (.186, -1.75, 1.42), 'trim', (0, -14, 90), t=.01)
    with node('stick', .1, -3.72, 2.74):
        P = [(-.02, .62), (.13, .56), (.21, .1), (.14, -.35), (-.0, -2.05), (-.16, -2.05), (-.26, -.1), (-.2, .3)]
        extr(spline(P, 3, True), .28, m=Y_, plane='yz', b=.018)
        for s in sides():
            extr(inset(spline(P, 3, True), .05), .012, (s*.145, 0, 0), 'body#d89214', 'yz', b=.003)
            for z in (-.0, -1.95):
                cyl(.1, .04, (s*.164, 0 if z == 0 else -.08, z), 'darksteel', axis='x', seg=20); bolts([(s*.18, (0 if z == 0 else -.08), z)], .03, n=(s, 0, 0))
        ram((0, -.3, .25), (0, -.36, -1.4), .066, .55); hoses([(0, -.18, .5), (0, -.3, .3), (0, -.33, -.2)], 2)
        for s in sides():
            beam((s*.17, -.36, -1.4), (s*.17, -.02, -1.62), .04, .1, 'darksteel', (0, 0, 1)); beam((s*.13, -.36, -1.4), (s*.13, -.52, -1.98), .04, .1, 'darksteel', (0, 1, 0))
    with node('bucket', .1, -3.82, .72):
        out = spline([(.02, .12), (.2, .02), (.32, -.2), (.28, -.46), (.06, -.63), (-.25, -.68), (-.56, -.62)], 5)
        inn = spline([(-.53, -.58), (-.25, -.63), (.04, -.58), (.23, -.43), (.27, -.2), (.16, -.0), (.0, .06)], 5)
        extr(np.vstack([out, inn]), .92, m='metal#4c5056', plane='yz', b=.004)
        side_ = np.vstack([out, [(-.5, -.5), (-.24, -.12)]])
        for s in sides():
            extr(side_, .035, (s*.45, 0, 0), 'metal#4c5056', 'yz', b=.005); extr([(-.6, -.62), (-.5, -.46), (-.26, -.1), (-.2, -.13), (-.44, -.5), (-.5, -.64)], .055, (s*.462, 0, 0), 'steel#8a8f95', 'yz', b=.006)
            box(.04, .3, .3, (s*.17, -.03, -.02), 'metal#4c5056', b=.01)
        cyl(.055, .46, (0, 0, 0), 'steel', axis='x', seg=18); cyl(.05, .46, (0, -.12, .16), 'steel', axis='x', seg=18)
        for y, z in ((.15, -.55), (.29, -.3)):
            box(.9, .05, .03, (0, y+.03, z), 'steel#8a8f95', (-58 if z < -.4 else -90, 0, 0), b=.005)
        for i in range(5):
            with at(-.38+i*.19, -.55, -.62, (8, 0, 0)):
                box(.1, .14, .075, (0, 0, -.035), 'darksteel', b=.012); hull([(x*.042, 0, z) for x in sides() for z in (-.03, .035)]+[(x*.022, -.2, z) for x in sides() for z in (-.012, .0)], 'steel#a8adb3', (0, -.05, 0))
    soiled(1.1, '#80694c')


@asset('vehicles', 'bulldozer-yellow', CON, 'construction dozer machine')
def _():
    thrift(3.5)
    for s in sides():
        crawler(3.3, .56, 1.0, (s*1.02, .22, 0), side=s, shoes=36, rollers=7)
        box(.6, 2.3, .07, (s*1.02, .25, 1.04), Y_, b=.02); box(.05, .5, .2, (s*1.3, 1.1, .92), Y_)
        for i in range(8):
            box(.5, .035, .012, (s*1.02, -.6+i*.22, 1.11), 'darksteel', b=0)
    box(1.35, 3.1, .62, (0, .12, .45), GM, b=.04)
    # bonnet: sloping sides, louvred doors, radiator guard
    loft([[(x, y, z) for x, z in ((-.56, 1.02), (.56, 1.02), (.56, 1.62), (.42, 1.86), (-.42, 1.86), (-.56, 1.62))] for y in (.08, -1.5)], Y_, soft=20)
    box(1.2, .14, .98, (0, -1.55, .96), Y_, b=.04); grille(.96, .74, (0, -1.63, 1.06), n=9, m='darksteel', t=.04)
    for i in range(3):
        box(.05, .05, .78, (-.24+i*.24, -1.66, 1.04), Y_, b=.012)
    for s in sides():
        hatch(.68, .5, (s*.565, -1.08, 1.08), (0, 0, s*90), Y_, 6); hatch(.62, .5, (s*.565, -.36, 1.08), (0, 0, s*90), Y_, 4); lamp((s*.44, -1.58, 2.02), .085, guard=True); rod((s*.44, -1.55, 1.9), (s*.44, -1.53, 2.0), .02, 'trim')
    text('DOZER', .12, (.572, -.72, .93), 'trim', (0, 0, 90), t=.01)
    exhaust((.3, -.75, 1.84), .055, .75); cyl(.085, .18, (-.28, -.9, 1.84), 'trim', seg=20); lathe([(.05, 0), (.12, .04), (.12, .1), (0, .14)], (-.28, -.9, 2.0), 'trim', 22)
    cab(1.45, 1.4, 1.62, (0, .78, 1.08), Y_, 'body#d89214', sill=.3); beacon((.45, 1.1, 2.75), .065)
    for s in sides():
        mirror((s*.72, .1, 1.9), (s*.95, -.02, 2.35)); ladder((s*1.33, .3, .5), (s*1.33, .3, 1.05), .36, 2, GM, .02, (0, 1, 0)); rails([(s*.8, 1.35, 1.1), (s*.8, .2, 1.1)], .018, Y_, h=.55, mid=False)
        for z in (.25, .5, .75):
            lamp((s*.45, 1.52, 2.55), .05, (0, 1, -.2), square=True) if z == .25 else None
    box(1.3, .5, .55, (0, 1.6, .95), Y_, b=.05); grille(1.0, .35, (0, 1.86, 1.05), (0, 0, 180), 5)
    with node('blade', 0, -1.4, .5):
        yf = lambda v: -.98+.3*(2*v-1)**2-.06*v  # noqa: E731
        sheet(lambda u, v: ((u-.5)*3.3, yf(v), -.45+1.3*v), 12, 16, 'body#e8a41a', .055, soft=70)
        box(3.34, .14, .035, (0, -.74, -.485), 'steel#a0a5ab', (18, 0, 0), b=.006)
        for i in range(9):
            bolts([(-1.5+i*.375, -.748, -.41)], .022, n=(0, -1, -.35))
        for s in sides():
            extr([(-1.02, -.46), (-.6, -.48), (-.62, .84), (-.98, .86), (-.82, .2)], .05, (s*1.66, 0, 0), Y_, 'yz', b=.01); extr([(-1.02, -.48), (-.66, -.48), (-.68, -.2), (-.92, -.18)], .062, (s*1.67, 0, 0), 'steel#a0a5ab', 'yz', b=.006)
            box(.14, .05, 1.1, (s*.5, -.62, -.4), Y_, b=.01); box(.14, .05, 1.1, (s*1.2, -.62, -.4), Y_, b=.01)
            beam((s*1.4, 1.4, -.06), (s*1.4, -.62, -.18), .15, .24, Y_); cyl(.15, .24, (s*1.4, 1.4, -.06), 'darksteel', axis='x', seg=22); beam((s*1.36, .2, .0), (s*1.3, -.66, .5), .08, .08, GM)
            ram((s*.62, .12, .95), (s*.56, -.68, .1), .062, .6)
        box(3.1, .05, .12, (0, -.6, .55), Y_, b=.01); box(3.1, .05, .12, (0, -.6, -.2), Y_, b=.01)
        hoses([(.3, .1, .8), (.35, -.25, .75), (.3, -.55, .5)], 2, .06)
    with node('ripper', 0, 1.75, .7):
        box(1.6, .24, .26, (0, .42, -.12), GM, b=.03)
        for s in sides():
            beam((s*.5, -.05, .18), (s*.5, .4, .06), .1, .14, Y_); beam((s*.5, -.05, -.12), (s*.5, .4, -.02), .1, .12, Y_); ram((s*.3, .0, .42), (s*.3, .45, .1), .05)
        for x in (-.62, 0, .62):
            extr([(.32, .2), (.52, .2), (.62, -.15), (.56, -.5), (.4, -.66), (.42, -.45), (.38, -.1)], .075, (x, 0, 0), 'darksteel', 'yz', b=.012); hull([(x+a*.045, .44+c, d) for a in sides() for c, d in ((0, -.5), (.13, -.5), (-.1, -.7), (.02, -.64))], 'steel#a0a5ab')
    soiled(1.2, '#80694c')


@asset('vehicles', 'dump-truck-mining', CON+' factory-automation', 'construction hauler lorry')
def _():
    thrift(3.5)
    ax = (-2.1, 1.9)
    for s in sides():
        box(.28, 6.3, .5, (s*.5, .1, 1.02), GM, b=.04)
    for y in (-2.9, -1.0, .6, 2.9):
        box(1.1, .22, .34, (0, y, 1.08), GM)
    for y in ax:
        cyl(.24, 2.6, (0, y, 1.05), 'darksteel', axis='x', seg=24); ball(.46, (0, y, 1.05), GM, s=(1, .9, .9), seg=26, rows=16)
    n = 0
    for y in ax:
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*(1.62 if y < 0 else 1.5), y, 1.05):
                tyre(1.05, .74 if y < 0 else 1.08, rim=Y_, side=s, hub=.5, tread='lug', n=16, nuts=10)
            if y < 0:
                ram((s*1.0, y+.35, 1.2), (s*1.0, y+.3, 2.2), .11)
    # nose: bonnet, radiator, bumper, decks and stairs
    box(2.5, 1.5, 1.05, (0, -2.65, 1.42), Y_, b=.07); grille(1.7, 1.0, (0, -3.43, 1.46), n=10, m='darksteel', frame='trim', t=.05); box(3.5, .34, .42, (0, -3.42, .92), GM, b=.05); hazard(3.3, .12, (0, -3.6, 1.06), n=22)
    box(4.1, 1.95, .12, (0, -2.58, 2.5), Y_, b=.03); box(4.0, 1.85, .012, (0, -2.58, 2.62), 'darksteel', b=0)
    for i in range(12):
        box(3.86, .03, .012, (0, -3.42+i*.153, 2.631), GM, b=0)
    for s in sides():
        box(.08, 1.5, .5, (s*1.95, -2.5, 2.05), Y_, b=.02); beam((s*1.24, -3.0, 1.7), (s*1.9, -3.1, 2.48), .1, .1, GM)
        for z in (1.36, 1.68):
            lamp((s*1.18, -3.62, z), .115)
        text('770', .3, (s*1.265, -2.62, 1.75), 'trim', (0, 0, s*90), t=.012)
    rails([(.2, -3.48, 2.626), (1.98, -3.48, 2.626), (1.98, -1.7, 2.626)], .026, h=.95); rails([(-1.98, -1.7, 2.626), (-1.98, -3.48, 2.626), (.2, -3.48, 2.626)], .026, h=.95)
    for x0, z0, z1, n_ in ((1.2, .52, 2.55, 8), (-1.2, .52, 2.55, 8)):
        with at(x0, -3.72, 0):
            for i in range(n_):
                box(.56, .2, .03, (0, -.02+(i)*.012, z0+(z1-z0)*i/(n_-1)), 'steel', b=.004)
            for s in sides():
                beam((s*.3, -.05, z0-.1), (s*.3, .08, z1+.05), .03, .16, GM, (0, 1, 0)); rod((s*.32, -.14, z0+.5), (s*.32, .06, z1+.9), .02, 'paint#e8a81c')
    cab(1.55, 1.45, 1.62, (-.95, -2.35, 2.62), Y_, 'body#d89214', sill=.36); box(1.1, 1.2, .95, (1.05, -2.1, 2.62), Y_, b=.06); hatch(.8, .7, (1.05, -2.71, 2.72), m=Y_, louvres=5); beacon((-.95, -2.0, 4.32), .08); exhaust((.35, -1.9, 2.62), .07, .9)
    mirror((-1.7, -3.0, 3.6), (-2.05, -3.15, 3.95), .26, .5); mirror((1.9, -3.4, 3.4), (2.1, -3.5, 3.95), .26, .5)
    for s in sides():
        cyl(.36, 1.5, (s*.98, -.05, 1.1), 'metal#6a6d72', axis='y', seg=28)
        for y in (-.5, .4):
            pipe(.38, .355, .07, (s*.98, y, 1.1), 'trim', 28, axis='y')
    with node('bed', 0, 2.9, 1.65):
        beam((0, .5, .3), (0, -4.4, -.05), 3.2, .12, Y_); beam((0, -4.36, 0), (0, -4.85, 1.8), 3.2, .12, Y_); beam((0, -4.8, 1.78), (0, -6.35, 1.98), 3.75, .11, Y_)
        for s in sides():
            extr([(.52, .3), (.34, 1.62), (-4.85, 1.86), (-4.4, -.05)], .11, (s*1.62, 0, 0), Y_, 'yz', b=.02)
            beam((s*1.64, .36, 1.66), (s*1.64, -4.86, 1.9), .24, .16, Y_); beam((s*1.7, .4, .42), (s*1.7, -4.4, .12), .16, .2, Y_)
            for i in range(7):
                y = .02-i*.72
                beam((s*1.71, y, .3), (s*1.71, y-.06, 1.72), .15, .16, Y_, (1, 0, 0))
            box(.09, 1.5, .2, (s*1.83, -5.55, 1.78), Y_, (7, 0, 0), b=.02)
            ram((s*.5, -2.2, -.35), (s*.5, -3.1, .0), .14, .7)
        for i in range(6):
            beam((-1.58, .1-i*.75, .16-i*.053), (1.58, .1-i*.75, .16-i*.053), .16, .16, GM)
        for i in range(4):
            beam((-1.2+i*.8, -4.95, 1.86), (-1.2+i*.8, -6.3, 2.05), .12, .07, Y_)
        hazard(3.5, .13, (0, -6.41, 1.92), n=20)
    for i in range(22):
        a, k = i*2.4, math.sqrt(i/22)
        x, y = 1.25*k*math.cos(a), .75+2.0*k*math.sin(a)
        d = rand(.5, 1.0)*(1.1-.4*k)
        rock(d*1.1, d, d*.8, (x, y, 3.0-.65*k*k+.12*(y > 1)), pick('stone#7a6a58', 'stone#6d5f50', 'stone#86755f'), (rand(-20, 20), rand(-20, 20), rand(0, 90)), sub=2)
    V = blob(1.0, (0, .8, 2.45), 'stone#6b5a48', (1.52, 2.35, .8), n=.06, freq=5, sub=3)
    soiled(1.7, '#8c7455')


@asset('vehicles', 'cement-mixer-truck', CON, 'construction concrete lorry')
def _():
    thrift(3.5)
    r = 'body#d4502a'
    for s in sides():
        box(.14, 7.3, .28, (s*.42, .1, .78), GM, b=.015)
    for y in (-3.2, -2.04, -.4, .6, 1.9, 3.2):
        box(.8, .12, .2, (0, y, .82), GM)
    n = 0
    for y in (-2.6, 1.3, 2.5):
        cyl(.1, 1.9, (0, y, .52), 'darksteel', axis='x', seg=18); ball(.26, (0, y, .52), GM, seg=22, rows=14) if y > 0 else None
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*(1.06 if y < 0 else .98), y, .52):
                tyre(.52, .3 if y < 0 else .54, rim='steel', side=s, hub=.56, tread='block', n=26, nuts=10, holes=8)
            q = spline([(-.62, -.12), (-.6, .28), (-.36, .58), (0, .66), (.36, .58), (.6, .28), (.62, -.12)], 3)
            if y > 0 or True:
                extr(np.vstack([q, q[::-1]*.955]), .5 if y > 0 else .34, (s*(1.0 if y > 0 else 1.05), y, .52), 'trim', 'yz', b=.006)
    # cab-over with real glazing
    with at(0, -2.78, .8):
        hullc = lambda: loft([[(x*1.17, y, z) for x, y in ((-1, -.86), (1, -.86), (1, .84), (-1, .84))] for z in (.0, 1.0)]+[[(x*w, y0 if y < 0 else .84, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w, y0 in ((1.05, 1.17, -.86), (1.86, 1.08, -.66), (2.02, 1.0, -.52))], r, soft=30)  # noqa: E731
        carve(hullc, lambda: box(2.04, 1.5, 1.72, (0, .0, .12), 'trim', b=.03), lambda: extr([(-1.02, 1.08), (1.02, 1.08), (.94, 1.78), (-.94, 1.78)], .7, (0, -.75, 0), 'trim'),
              lambda: extr([(-.66, 1.06), (.42, 1.06), (.42, 1.76), (-.5, 1.76)], 4, m='trim', plane='yz'), lambda: box(4, .72, .55, (0, .16, -.35), 'trim'))
        hull([(x*a, y, z) for x in sides() for a, y, z in ((1.03, -.85, 1.06), (.95, -.665, 1.8), (1.03, -.835, 1.06), (.95, -.65, 1.8))], 'glass#8fb4c0')
        for s in sides():
            hull([(s*(a+e), y, z) for e in (0, .012) for a, y, z in ((1.15, -.66, 1.06), (1.15, .42, 1.06), (1.085, .42, 1.77), (1.085, -.5, 1.77))], 'glass#8fb4c0'); beam((s*1.16, -.3, 1.06), (s*1.1, -.26, 1.77), .03, .04, 'trim', (0, 1, 0))
            for y in (-.7, .46):
                box(.012, .014, .98, (s*1.172, y, .06), 'trim', b=0)
            box(.03, .16, .035, (s*1.185, .3, .82), 'trim', b=.008); box(.3, .36, .04, (s*1.02, -.05, -.2), GM); box(.3, .3, .04, (s*1.02, -.05, -.45), GM)
            tube([(s*1.18, .54, .4), (s*1.24, .56, .6), (s*1.24, .56, 1.5), (s*1.16, .56, 1.65)], .014, 'chrome', 8)
            mirror((s*1.12, -.62, 1.75), (s*1.36, -.85, 1.68), .2, .46); lamp((s*.88, -.86, .2), .12, square=True); box(.12, .04, .1, (s*1.1, -.86, .36), 'glow#ff9a1a', b=.01)
            seat((s*.5, .2, .55), .46, h=.62); beam((s*.3-.25, -.9, 1.1), (s*.3+.2, -.8, 1.52), .012, .02, 'trim', (0, 1, 0))
        box(2.0, .3, .4, (0, -.62, .64), 'trim', b=.05); steering((.5, -.4, 1.12), .2, -40, .3)
        grille(1.35, .42, (0, -.875, .46), n=6, m='trim', frame='chrome'); box(2.38, .24, .3, (0, -.84, -.12), GM, b=.05); box(.5, .02, .11, (0, -.965, .0), 'white', b=.004); text('MIXCO', .13, (0, -.885, .9), 'white', t=.02)
        extr([(-.35, 0), (.55, 0), (.55, .22), (.1, .2)], 1.6, (0, .1, 1.99), r, 'yz', b=.03)
        for i in range(3):
            ball(.035, (-.5+i*.5, -.5, 2.03), 'glow#ffb040', s=(1.3, 1, .7), seg=12, rows=7)
        beacon((.7, .5, 2.02), .07)
    exhaust((-.95, -1.72, .9), .07, 2.1, 'chrome'); cyl(.3, 1.3, (.86, -.7, .75), 'steel', axis='y', seg=30); cyl(.3, 1.3, (-.86, -.7, .75), 'metal#8a8d92', axis='y', seg=30)
    for x in (.86, -.86):
        for y in (-1.1, -.3):
            pipe(.315, .298, .06, (x, y, .75), 'trim', 30, axis='y')
    c = 'body#e9e4d6'
    with node('drum', 0, .85, 2.2, (12, 0, 0)):
        pr = [(0, -2.35), (.55, -2.32), (.66, -2.2), (.95, -1.5), (1.15, -.95), (1.2, -.2), (1.2, .3), (1.08, .9), (.78, 1.75), (.62, 2.2), (.6, 2.32), (.5, 2.34), (.5, 2.2), (.66, 1.7), (0, 1.0)]
        lathe(pr, m=c, seg=44, rot=(-90, 0, 0), sm=0)
        for y, rr in ((-1.02, 1.16), (.42, 1.19), (1.42, .915)):
            torus(rr, .016, (0, y, 0), c, axis='y', seg=44, seg2=7)
        pipe(1.02, .8, .13, (0, 1.32, 0), 'steel', 44, axis='y')
        for k in range(2):
            W = 9
            T = np.linspace(-2.05, 1.85, 90)
            V, F = [], []
            for i, t in enumerate(T):
                for j in range(W):
                    tt = t+(j/(W-1)-.5)*.34
                    rr = np.interp(tt, [q[1] for q in pr[1:11]], [q[0] for q in pr[1:11]])+.014
                    a = -t*1.75+k*math.pi
                    V.append((rr*math.cos(a), tt, rr*math.sin(a)))
            F = [f for i in range(89) for j in range(W-1) for f in ((i*W+j, i*W+j+1, (i+1)*W+j+1), (i*W+j, (i+1)*W+j+1, (i+1)*W+j))]
            p = emit(V, F, 'paint'+r[4:])
            nn = np.cross(p.V[p.F[0][1]]-p.V[p.F[0][0]], p.V[p.F[0][2]]-p.V[p.F[0][0]])
            if nn @ (p.V[p.F[0][0]]-S.stack[-1][:3, 3]-S.stack[-1][:3, 1]*V[0][1]) < 0:
                p.F = p.F[:, ::-1]
        hatch(.42, .34, (1.19, -.2, -.17), (0, 0, 90), c)
    for s in sides():
        beam((s*.42, 2.55, 1.0), (s*.62, 2.5, 1.95), .16, .14, GM); cyl(.12, .16, (s*.55, 2.12, 1.62), 'darksteel', axis='y', seg=20); beam((s*.42, -1.2, 1.0), (s*.3, -1.35, 1.75), .16, .14, GM); beam((s*.42, 3.4, 1.0), (s*.5, 3.05, 2.7), .1, .1, GM)
    box(.8, .5, .5, (0, -1.42, 1.35), GM, b=.04); cyl(.26, .2, (0, -1.35, 1.75), 'darksteel', axis='y', seg=24, rot=(12, 0, 0))
    loft([[(x*w, y*d, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w, d in ((3.55, .52, .42), (3.1, .4, .32), (2.86, .2, .2))], c, (0, 3.4, 0), soft=10, caps=True); box(1.12, .92, .05, (0, 3.4, 3.53), 'trim', b=.01)
    P = [(-.24, .13), (-.2, -.02), (0, -.1), (.2, -.02), (.24, .13)]
    Q = np.array(P)
    with at(0, 3.62, 2.55, (-48, 0, 0)):
        loft([np.vstack([np.c_[Q[:, 0], np.full(5, y), Q[:, 1]], np.c_[Q[::-1, 0]*.88, np.full(5, y), Q[::-1, 1]+.03]]) for y in (0, .55, 1.1, 1.65)], 'steel', soft=40)
        for y in (.1, .8, 1.55):
            box(.53, .04, .03, (0, y, -.12), GM)
    ladder((.7, 3.72, .9), (.62, 3.55, 3.2), .36, 8, 'steel', .017); box(.5, .4, .03, (.95, 3.35, 2.6), 'steel'); box(2.3, .08, .16, (0, 3.75, .62), GM); hazard(2.2, .1, (0, 3.795, .65), (0, 0, 180), 14)
    for s in sides():
        box(.3, .05, .13, (s*.85, 3.8, .84), 'trim', b=.01); box(.12, .03, .1, (s*.92, 3.825, .855), 'glow#d01f1f', b=.01); box(.1, .03, .1, (s*.78, 3.825, .855), 'glow#ff9a1a', b=.01)
    soiled(1.0, '#8f8778', .7)


@asset('vehicles', 'tower-crane', CON+' colony-sim', 'construction lifting machine')
def _():
    y = 'body#e8b020'
    box(4.4, 4.4, .55, m='concrete', b=.06); box(2.2, 2.2, .35, (0, 0, .52), 'concrete#8f8d86', b=.04)
    for x in sides():
        for q in sides():
            box(.42, .42, .06, (x*.72, q*.72, .86), 'darksteel'); bolts([(x*.72+i*.14, q*.72+j*.14, .92) for i in sides() for j in sides()], .035, n=(0, 0, 1)); box(.9, .9, .5, (x*1.6, q*1.6, .5), 'concrete#9c9a92', b=.05); torus(.1, .025, (x*1.6, q*1.6, 1.02), 'darksteel', axis='x', seg=16, seg2=7)

    def lattice(a, b, w, n, m=y, r=.05, up=(0, 1, 0), tri=False, horiz=True):
        a, b = np.asarray(a, float), np.asarray(b, float)
        d = unit(b-a)
        u = unit(np.cross(d, up)); v = np.cross(d, u)
        C = [u*-w/2, u*w/2, -v*w*.85] if tri else [(u*i+v*j)*w/2 for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        k = len(C)
        for c in C:
            beam(tuple(a+c), tuple(b+c), r*2, r*2, m, tuple(v))
        for q in range(n):
            p0, p1 = a+(b-a)*q/n, a+(b-a)*(q+1)/n
            for i in range(k):
                s, t = (C[i], C[(i+1) % k]) if q % 2 else (C[(i+1) % k], C[i])
                rod(tuple(p0+s), tuple(p1+t), r*.55, m, seg=6)
                if horiz:
                    rod(tuple(p0+C[i]), tuple(p0+C[(i+1) % k]), r*.5, m, seg=6)
            if q % 3 == 0:
                for c in C:
                    with at(*(p0+c)):
                        box(r*3.2, r*3.2, r*3.2, m='darksteel', c=True, b=r*.3)
    lattice((0, 0, .9), (0, 0, 20), 1.44, 15)
    ladder((.0, .55, 1.0), (.0, .55, 19.8), .42, 48, 'steel', .02)
    for z in (6.5, 12.5):
        for q in (.35, 1.0):
            box(.62, .5, .04, (.33 if q < .5 else -.33, .35, z+q*3), 'steel', b=0)
    with node('slew', 0, 0, 20):
        cyl(1.05, .16, m=GM, seg=36); cyl(.92, .3, (0, 0, .15), 'darksteel', seg=36); cyl(1.05, .14, (0, 0, .42), GM, seg=36)
        for i in ring(18, .98):
            cyl(.035, .05, (0, 0, .55), 'steel', seg=6, b=0)
        lattice((0, 0, .5), (0, 0, 4.6), 1.0, 4); box(.7, .7, .12, (0, 0, 4.55), GM)
        for s in sides():
            cyl(.2, .12, (s*.2, 0, 4.72), 'darksteel', axis='x', seg=24)
        lattice((0, -.6, 1.2), (0, -18.2, 1.2), 1.0, 18, up=(0, 0, 1), tri=True); lattice((0, .6, 1.0), (0, 7.4, 1.0), 1.0, 6, up=(0, 0, 1), r=.045)
        cab(1.25, 1.5, 1.7, (1.32, -.9, -.45), y, 'white', sill=.28, wheelm=False)
        box(1.3, 7.0, .05, (0, 4.0, 1.52), 'steel', b=.01); rails([(-.62, .6, 1.55), (-.62, 4, 1.55), (-.62, 7.4, 1.55)], .025, h=1.0); rails([(.62, .6, 1.55), (.62, 4, 1.55), (.62, 7.4, 1.55)], .025, h=1.0)
        for k in range(4):
            box(1.3, .52, 1.9, (0, 5.1+k*.58, -1.0), 'concrete#a8a59c', b=.04); hazard(1.0, .14, (0, 4.83+k*.58, -.85), n=6, t=.03) if k == 0 else None
            for s in sides():
                rod((s*.4, 5.1+k*.58, .85), (s*.4, 5.1+k*.58, 1.1), .05, 'darksteel', seg=8)
        # winch
        cyl(.32, .8, (0, 3.2, 2.0), 'steel', axis='x', seg=26); [cyl(.42, .05, (q*.42, 3.2, 2.0), GM, axis='x', seg=28) for q in sides()]; box(.4, .6, .5, (.0, 4.0, 1.58), y, b=.03)
        for q in ((0, -13.0, 2.05), (0, -6.4, 2.05), (0, 6.9, 1.55)):
            for s in sides():
                rod((s*.2, 0, 4.75), (s*(.2 if q[1] < 0 else .45), q[1], q[2]), .035, 'steel', seg=6)
        rod((0, 2.95, 2.25), (0, .1, 4.95), .018, 'steel', seg=5); rod((0, -.1, 4.95), (0, -12.9, 1.05), .018, 'steel', seg=5)
        for i, (px, py, pz) in enumerate(((0, -18.3, 2.2), (0, 0, 4.9), (0, 7.4, 2.7))):
            ball(.12, (px, py, pz), 'glow#ff3020*1.4', seg=12, rows=7); rod((px, py, pz-.5), (px, py, pz), .03, 'trim', seg=6)
        box(2.6, .05, .75, (0, -3.2, 1.34), 'white', (0, 0, 90)); text('LIFTEX', .42, (.04, -3.2, 1.5), 'paint#c8302a', (0, 0, 90)); text('LIFTEX', .42, (-.04, -3.2, 1.5), 'paint#c8302a', (0, 0, -90))
    with node('hook', 0, -13, 20.95):
        box(1.0, 1.1, .16, (0, 0, -.02), GM, b=.02)
        for x in sides():
            for q in sides():
                cyl(.13, .1, (x*.5, q*.42, .16), 'darksteel', axis='x', seg=20)
            cyl(.18, .07, (x*.24, 0, -.08), 'steel', axis='x', seg=24)
            for q in sides():
                rod((x*.24, q*.17, -.08), (x*.24, q*.17, -8.0), .02, 'steel', seg=5)
            cyl(.24, .08, (x*.24, 0, -8.05), 'steel', axis='x', seg=26); extr([(-.32, -.35), (.32, -.35), (.36, .1), (.2, .36), (-.2, .36), (-.36, .1)], .06, (x*.34, 0, -8.05), y, 'yz', b=.015)
        box(.62, .42, .3, (0, 0, -8.62), y, b=.04); cyl(.08, .22, (0, 0, -8.82), 'steel', seg=16)
        tube([(0, 0, -8.8), (0, -.02, -8.98), (0, -.2, -9.18), (0, -.12, -9.45), (0, .12, -9.5), (0, .27, -9.3), (0, .25, -9.15)], [.075, .08, .09, .1, .095, .06, .02], 'body#c8302a', 12, 6)


@asset('vehicles', 'forklift-warehouse', CON+' factory-automation', 'warehouse lift truck')
def _():
    thrift(4.9)
    o = 'body#e87418'
    low = lambda: extr(spline([(-.62, .2), (-.66, .5), (-.5, .62), (-.2, .56), (.2, .56), (.32, .8), (1.0, .82), (1.2, .62), (1.24, .3), (1.05, .18)], 4, True), 1.08, m=o, plane='yz', b=.045)  # noqa: E731
    carve(low, *[lambda y=y, r=r: cyl(r, 3, (0, y, r*.86), 'trim', axis='x', seg=32) for y, r in ((-.5, .39), (.75, .33))])
    q = np.vstack([[(-.53, 0), (.53, 0)], arc(.72, 42, 138, 14, 0, -.18)])
    with at(0, .8, .5):
        extr(q, .72, m=o, plane='xy', b=.06); extr(q*1.01, .09, (0, 0, .12), 'trim', 'xy', b=.01)
        grille(.5, .3, (0, .54, .3), (0, 0, 180), 6); lamp((.36, .47, .58), .055, (0, 1, 0), lit='glow#e02a20', square=True); lamp((-.36, .47, .58), .055, (0, 1, 0), lit='glow#e02a20', square=True)
    cyl(.15, .56, (0, .92, 1.42), 'body#9aa4a8', axis='x', seg=28); [pipe(.16, .148, .05, (s*.16, .92, 1.42), 'trim', 28, axis='x') for s in sides()]; cyl(.05, .06, (.31, .92, 1.42), 'brass', axis='x', seg=14); box(.6, .34, .08, (0, .92, 1.2), 'trim')
    n = 0
    for y, r, x in ((-.5, .33, .53), (.75, .27, .5)):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*x, y, r):
                tyre(r, .21, rim='steel', side=s, tread='block', n=22, nuts=6, hub=.58)
    box(.8, .5, .02, (0, -.35, .6), 'rubber', b=.004); box(.72, .3, .31, (0, -.53, .59), 'trim', b=.06); seat((0, .28, .88), .48, h=.5)
    steering((0, -.2, 1.12), .165, -55, .4); [rod((.2+i*.05, -.42, .88), (.21+i*.05, -.38, 1.06), .008, 'steel') or ball(.018, (.21+i*.05, -.38, 1.07), ('trim', 'gloss#c8302a', 'trim')[i], seg=12, rows=8) for i in range(3)]
    for s in sides():
        tube([(s*.5, -.5, .672), (s*.49, -.46, 1.2), (s*.46, -.2, 2.02), (s*.45, .1, 2.09), (s*.45, .72, 2.09), (s*.47, .84, 1.95), (s*.5, 1.0, 1.15)], .034, 'trim', 12, 6); lamp((s*.4, -.36, 1.98), .06, (0, -1, -.2)); box(.18, .32, .03, (s*.55, -.02, .34), 'darksteel')
        mirror((s*.46, -.3, 1.85), (s*.62, -.38, 1.95), .12, .17); box(.04, .22, .22, (s*.515, .5, .62), 'trim', b=.01)
        # mast: outer and inner channels with rollers, chain and lift ram
        for x, w_, yy, h_ in ((.36, .075, -.84, 2.2), (.27, .06, -.86, 2.12)):
            box(.018, .13, h_, (s*x, yy, .08), GM, b=.004)
            for q in sides():
                box(w_, .016, h_, (s*(x-w_/2+.008), yy+q*.058, .08), GM, b=.003)
        chain((s*.1, -.87, .55), (s*.1, -.87, 2.1), .1, .011, 'darksteel'); cyl(.036, 1.35, (s*.18, -.78, .15), GM, seg=18); cyl(.022, .7, (s*.18, -.78, 1.5), 'chrome', seg=14); cyl(.055, .04, (s*.1, -.85, 2.12), 'steel', axis='x', seg=20)
        rod((s*.33, -.75, .85), (s*.33, -.42, .62), .03, 'chrome')
        text('25', .16, (s*.546, .1, .64), 'trim', (0, 0, s*90), t=.006)
    for i in range(7):
        rod((-.44, .02+i*.115, 2.09), (.44, .02+i*.115, 2.09), .016, 'trim', seg=8)
    for z in (.14, 1.1, 2.14):
        box(.78, .05, .09, (0, -.76, z), GM, b=.01)
    hoses([(.0, -.8, .5), (0, -.82, 1.4), (0, -.86, 2.1), (0, -.92, 1.6), (0, -.95, .6)], 2, .045, .011)
    with node('forks', 0, -.9, .12):
        for z in (.08, .46):
            box(1.0, .05, .1, (0, -.05, z), 'darksteel', b=.008)
        for x in (-.42, -.2, 0, .2, .42):
            box(.035, .03, 1.0, (x, -.05, .2), 'darksteel', b=.006)
        box(.9, .03, .05, (0, -.05, 1.18), 'darksteel', b=.006)
        for s in sides():
            extr([(-.075, .56), (-.12, .56), (-.125, .06), (-.16, .02), (-1.2, .0), (-1.22, -.012), (-.12, -.045), (-.085, -.02)][::-1], .125, (s*.27, 0, .05), 'steel#7d8288', 'yz', b=.006); hazard(.12, .12, (s*.27, -.128, .32), n=2)
    beacon((0, .62, 2.12), .05)
    soiled(.35, '#6a655c', .5)


@asset('vehicles', 'road-roller', CON, 'construction steamroller compactor')
def _():
    thrift(3.5)
    with node('drum', 0, -1.45, .72):
        lathe([(.0, -.93), (.6, -.93), (.6, -.98), (.7, -.98), (.72, -.96), (.72, .96), (.7, .98), (.6, .98), (.6, .93), (0, .93)], m='steel#a8adb2', seg=56, axis='x', soft=25)
        for s in sides():
            cyl(.3, .08, (s*.95, 0, 0), GM, axis='x', seg=28); cyl(.17, .14, (s*1.0, 0, 0), 'darksteel', axis='x', seg=22)
            for i in ring(10, .24, axis='x'):
                cyl(.022, .05, (s*.995, 0, 0), 'steel', axis='x', seg=6, b=0)
            for i in ring(4, .44, 45, axis='x'):
                cyl(.075, .015, (s*.935, 0, 0), 'trim', axis='x', seg=20)
    for s in sides():
        extr(spline([(-1.72, .68), (-1.6, .92), (-1.3, 1.0), (-.4, 1.12), (-.3, .92), (-.4, .72), (-1.2, .58), (-1.55, .52)], 4, True), .1, (s*1.12, 0, 0), Y_, 'yz', b=.02); cyl(.2, .05, (s*1.18, -1.45, .72), GM, axis='x', seg=24); bolts([(s*1.2, -1.45+.14*math.cos(i*TAU/6), .72+.14*math.sin(i*TAU/6)) for i in range(6)], .02, n=(s, 0, 0))
        with node('wheel_l' if s > 0 else 'wheel_r', s*.72, 1.3, .7):
            tyre(.7, .52, rim=Y_, side=s, hub=.52, tread='lug', n=18, nuts=10)
        box(.05, .5, .4, (s*.86, .2, .72), Y_, b=.015)
    for y in (-2.24, -.66):
        beam((-1.07, y, .98 if y < -1 else .98), (1.07, y, .98), .12, .14, Y_); box(1.9, .03, .16, (0, y+(.09 if y < -1 else -.08), .86), 'rubber', (24 if y < -1 else -24, 0, 0))
    for s in sides():
        beam((s*1.12, -2.24, 1.04), (s*1.12, -1.6, .84), .09, .14, Y_)
    box(2.34, .26, .32, (0, -.42, .82), Y_, b=.03); box(.7, .8, .5, (0, -.05, .6), GM); cyl(.13, .75, (0, -.12, .52), 'darksteel', seg=20); [ram((s*.28, -.4, .72), (s*.3, .3, .72), .05) for s in sides()]
    extr(spline([(.45, .72), (.45, 1.5), (.62, 1.62), (1.7, 1.52), (2.08, 1.28), (2.1, .78)], 4)[:, :], 1.02, m=Y_, plane='yz', b=.05)
    grille(.8, .5, (0, 2.115, .84), (0, 0, 180), 8, 'trim')
    for s in sides():
        hatch(.8, .5, (s*.512, 1.05, .9), (0, 0, s*90), Y_, 6); lamp((s*.4, 2.08, 1.3), .055, (0, 1, 0), lit='glow#e02a20', square=True)
    exhaust((.32, 1.3, 1.52), .045, .55)
    box(1.55, 1.25, .1, (0, .2, 1.1), Y_, b=.025); box(1.4, 1.0, .014, (0, .1, 1.2), 'rubber', b=0); seat((0, .5, 1.42), .5, h=.5); box(.7, .22, .62, (0, -.32, 1.18), 'trim', b=.05); steering((0, -.08, 1.86), .19, -50, .3)
    for i in range(3):
        cyl(.045, .02, (-.2+i*.2, -.2, 1.72), 'white', axis='y', seg=18, rot=(-20, 0, 0))
    for x in sides():
        tube([(x*.7, -.36, 1.15), (x*.69, -.33, 2.4), (x*.68, -.22, 2.68)], .032, 'trim', 12, 5); tube([(x*.7, .78, 1.15), (x*.69, .76, 2.4), (x*.68, .66, 2.68)], .032, 'trim', 12, 5); rails([(x*.76, -.3, 1.18), (x*.76, .72, 1.18)], .017, Y_, h=.55); lamp((x*.55, -.42, 2.6), .07); mirror((x*.7, -.33, 2.2), (x*.92, -.42, 2.35), .14, .24)
        ladder((x*.84, -.05, .42), (x*.84, -.05, 1.12), .36, 3, GM, .017, (0, 1, 0))
    extr(rrect(1.75, 1.6, .16, 5), .06, (0, .22, 2.7), Y_, 'xy', b=.025); extr(rrect(1.5, 1.35, .12, 5), .035, (0, .22, 2.755), 'body#d89214', 'xy', b=.012); beacon((.55, .65, 2.77), .065)
    hazard(.9, .1, (0, 2.12, .76), (0, 0, 180), 6); text('R12', .22, (0, -.56, .86), 'trim')
    soiled(1.0, '#6f6455', .65)


@asset('vehicles', 'wheel-loader', CON, 'construction front loader machine')
def _():
    thrift(3.5)
    n = 0
    for y in (-1.35, 1.35):
        cyl(.13, 1.8, (0, y, .76), 'darksteel', axis='x', seg=20); ball(.27, (0, y, .76), GM, seg=22, rows=14)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*1.05, y, .76):
                tyre(.76, .56, rim=Y_, side=s, hub=.52, tread='lug', n=18, nuts=12)
            q = spline([(-.86, .1), (-.78, .52), (-.45, .82), (.0, .92), (.45, .82), (.78, .52), (.86, .2)], 4)
            extr(np.vstack([q, q[::-1]*.955]), .5, (s*1.05, y, .76), 'trim' if y < 0 else Y_, 'yz', b=.008)
    extr([(-1.9, .55), (-1.95, .95), (-1.45, 1.55), (-.75, 1.62), (-.45, 1.2), (-.45, .6)], .95, m=Y_, plane='yz', b=.04); cyl(.17, .95, (0, -.2, .55), 'darksteel', seg=22); box(.5, .5, .12, (0, -.2, .62), GM); box(.5, .5, .12, (0, -.2, 1.2), GM); [ram((s*.35, -.55, .8), (s*.35, .25, .8), .055) for s in sides()]
    box(1.1, 2.3, .5, (0, 1.2, .62), GM, b=.04)
    extr(spline([(.86, 1.1), (.86, 1.95), (1.0, 2.08), (1.9, 1.98), (2.42, 1.72), (2.52, 1.3), (2.5, .95), (2.3, .82), (1.0, .85)], 4, True), 1.4, m=Y_, plane='yz', b=.07); box(1.5, .3, .5, (0, 2.42, .62), GM, b=.06); grille(1.05, .62, (0, 2.53, .98), (0, 0, 180), 9)
    for s in sides():
        hatch(.95, .55, (s*.702, 1.55, 1.2), (0, 0, s*90), Y_, 7); lamp((s*.52, 2.5, 1.72), .055, (0, 1, .1), lit='glow#e02a20', square=True); rails([(s*.62, .95, 2.02), (s*.62, 2.1, 1.88)], .018, Y_, h=.42, mid=False)
        ladder((s*.92, .2, .35), (s*.86, .2, 1.35), .4, 4, GM, .018, (0, 1, 0)); mirror((s*.7, -.35, 2.3), (s*.95, -.5, 2.55)); lamp((s*.62, -1.55, 1.75), .085, guard=True); rod((s*.6, -1.45, 1.5), (s*.62, -1.52, 1.68), .022, 'trim')
        P = spline([(-.55, 1.72), (-.75, 1.45), (-1.7, 1.42), (-2.3, 1.05), (-2.72, .62), (-2.82, .76), (-2.4, 1.3), (-1.75, 1.7), (-.7, 1.78)], 4, True)
        extr(P, .13, (s*.55, 0, 0), Y_, 'yz', b=.018); ram((s*.55, -.75, 1.0), (s*.55, -1.75, 1.42), .072); cyl(.1, .24, (s*.55, -.62, 1.62), 'darksteel', axis='x', seg=22)
        text('L90', .2, (s*.712, 2.15, 1.55), 'trim', (0, 0, s*90), t=.008)
    cyl(.09, 1.0, (0, -1.72, 1.52), GM, axis='x', seg=20); extr([(-1.78, .92), (-1.62, .95), (-1.6, 2.02), (-1.75, 2.05), (-1.88, 1.5)], .11, m=Y_, plane='yz', b=.015); ram((0, -.6, 1.75), (0, -1.68, 1.96), .075); beam((0, -1.72, .98), (0, -2.62, 1.02), .1, .13, GM); hoses([(.12, -.5, 1.5), (.14, -1.0, 1.7), (.1, -1.6, 1.6)], 3, .04)
    exhaust((.42, 1.2, 2.03), .05, .6); cyl(.09, .14, (-.38, 1.35, 2.03), 'trim', seg=20); lathe([(.05, 0), (.13, .04), (.13, .1), (0, .14)], (-.38, 1.35, 2.15), 'trim', 22)
    cab(1.42, 1.35, 1.78, (0, .24, 1.32), Y_, 'body#d89214', sill=.28); beacon((.4, .6, 3.13), .065)
    with node('bucket', 0, -2.65, .7):
        out = spline([(-.08, .56), (.04, .42), (.1, .05), (-.05, -.38), (-.38, -.6), (-1.05, -.66)], 5)
        inn = spline([(-1.05, -.63), (-.38, -.555), (-.1, -.35), (.045, .05), (-.01, .39), (-.12, .52)], 5)
        extr(np.vstack([out, inn]), 2.72, m=Y_, plane='yz', b=.004)
        for s in sides():
            extr(np.vstack([out, [(-.78, -.28), (-.42, .25)]]), .045, (s*1.36, 0, 0), Y_, 'yz', b=.008); extr([(-1.06, -.67), (-.8, -.26), (-.4, .3), (-.34, .26), (-.74, -.32), (-.96, -.68)], .065, (s*1.373, 0, 0), 'steel#a0a5ab', 'yz', b=.008); box(.07, .3, .5, (s*.55, .16, -.18), GM, b=.015); cyl(.07, .3, (s*.55, .08, -.02), 'darksteel', axis='x', seg=18)
        box(.07, .3, .5, (0, .14, .106), GM, b=.015); cyl(.06, .3, (0, .04, .32), 'darksteel', axis='x', seg=18)
        box(2.7, .2, .04, (0, -1.0, -.665), 'steel#a0a5ab', b=.008); box(2.6, .06, .05, (0, .12, .1), Y_, b=.01); box(2.6, .05, .05, (0, -.06, .53), Y_, b=.01)
        for i in range(8):
            with at(-1.22+i*.349, -1.08, -.645, (6, 0, 0)):
                box(.12, .16, .07, (0, .03, -.035), 'darksteel', b=.012); hull([(x*.05, 0, z) for x in sides() for z in (-.028, .032)]+[(x*.026, -.2, z) for x in sides() for z in (-.018, -.006)], 'steel#b0b5ba', (0, -.04, 0))
    soiled(1.2, '#80694c')


@asset('vehicles', 'cherry-picker-lift', CON, 'boom lift platform truck')
def _():
    thrift(3.5)
    b, w = 'body#2a74b0', 'body#e6e8ea'
    box(1.15, 2.7, .34, (0, 0, .5), b, b=.04); box(1.5, 1.2, .3, (0, 0, .56), b, b=.05)
    n = 0
    for y in (-.98, .98):
        cyl(.075, 1.6, (0, y, .43), 'darksteel', axis='x', seg=18); box(.3, .3, .26, (0, y, .3), GM, b=.04)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*.9, y, .43):
                tyre(.43, .33, rim=w, side=s, hub=.56, tread='lug', n=16, nuts=8)
        hazard(1.1, .1, (0, y+math.copysign(.38, y), .6), (0, 0, 0 if y < 0 else 180), 8)
    for s in sides():
        for y in (-.4, .4):
            torus(.06, .014, (s*.6, y, .5), 'darksteel', axis='x', seg=18, seg2=7)
    with node('turntable', 0, .2, .88):
        cyl(.56, .08, m='darksteel', seg=40); box(1.3, 2.2, .1, (0, .35, .08), GM, b=.03)
        for s in sides():
            extr(spline([(-.6, .16), (-.62, .55), (-.45, .72), (.9, .76), (1.32, .62), (1.38, .3), (1.3, .16)], 3, True), .36, (s*.5, 0, 0), b, 'yz', b=.045); hatch(.85, .38, (s*.684, .3, .24), (0, 0, s*90), b, 5); text('EWP 21', .12, (s*.692, .95, .42), 'white', (0, 0, s*90), t=.006)
            box(.05, .9, .75, (s*.24, .75, .16), GM, b=.012)
        box(.62, .3, .5, (0, 1.38, .18), GM, b=.05); box(.3, .06, .34, (-.5, -.64, .3), 'trim', b=.02); [cyl(.02, .02, (-.6+i*.07, -.675, .48+.08*(j)), ('gloss#c8302a', 'gloss#3fa84a', 'gloss#e8b020')[(i+j) % 3], axis='y', seg=14) for i in range(4) for j in range(2)]; beacon((.5, 1.0, .76), .055)
    # telescopic boom, jib and levelling rams
    A0, A1 = np.array((0, 1.02, 1.72)), np.array((0, -1.25, 4.25))
    B1 = np.array((0, -2.45, 5.6))
    beam(tuple(A0), tuple(A1), .3, .36, w, (0, 1, 1)); beam(tuple(A1-unit(A1-A0)*.5), tuple(B1), .22, .27, 'body#c4c9ce', (0, 1, 1)); d = unit(A1-A0)
    beam(tuple(A1-d*.12), tuple(A1+d*.02), .34, .4, 'trim', (0, 1, 1)); beam(tuple(A0+d*1.1), tuple(A0+d*2.4), .306, .12, b, (0, 1, 1)); cyl(.17, .56, tuple(A0), 'darksteel', axis='x', seg=26)
    ram((0, .1, 1.3), (0, -.22, 2.78), .085, .55); hoses([tuple(A0+d*.3+[.2, 0, 0]), tuple(A0+d*1.6+[.22, 0, .05]), tuple(A1+[.2, 0, .1]), tuple((A1+B1)/2+[.17, 0, -.1]), tuple(B1+[.12, 0, 0])], 2, .04, .015)
    for i in range(7):
        q = A0+d*(.5+i*.42)
        box(.04, .1, .12, (.175, q[1], q[2]-.06), 'trim', (-48, 0, 0), b=.01)
    cyl(.13, .36, tuple(B1), 'darksteel', axis='x', seg=22); beam(tuple(B1), (0, -2.95, 5.98), .16, .2, w, (0, 1, 1)); ram((0, -2.2, 5.15), (0, -2.86, 5.75), .045)
    with node('basket', 0, -2.95, 6.0):
        box(.5, .14, .5, (0, .0, -.1), GM, b=.02); box(1.9, .95, .05, (0, -.58, -.1), GM, b=.012)
        for i in range(13):
            box(.02, .9, .012, (-.84+i*.14, -.58, -.05), 'steel', b=0)
        for x in sides():
            box(.02, .94, .14, (x*.94, -.58, -.05), 'paint#e8a81c', b=.004)
        for y in (-1.045, -.115):
            box(1.88, .02, .14, (0, y, -.05), 'paint#e8a81c', b=.004)
        for z in (.4, .72, 1.05):
            tube([(-.93, -.11, z), (-.93, -1.05, z), (.93, -1.05, z), (.93, -.11, z)], .022, 'paint#e8a81c', 10, 0, True)
        for x in (-.93, -.31, .31, .93):
            for y in (-1.05, -.11):
                rod((x, y, -.05), (x, y, 1.05), .022, 'paint#e8a81c', seg=10)
        tube([(-.8, -1.1, 1.05), (-.8, -1.15, 1.12), (.8, -1.15, 1.12), (.8, -1.1, 1.05)], .03, 'rubber', 10, 3)
        with at(.35, -.95, .86, (24, 0, 0)):
            box(.6, .2, .2, m='trim', b=.025); box(.52, .02, .12, (0, .1, .04), GM, b=.004)
            for i in range(5):
                rod((-.22+i*.11, .04, .19), (-.22+i*.11, .05, .27), .009, 'steel'); ball(.02, (-.22+i*.11, .05, .28), ('gloss#c8302a', 'trim', 'trim', 'trim', 'gloss#3fa84a')[i], seg=12, rows=8)
        box(.3, .04, .22, (-.4, -1.08, .45), 'white', b=.006); text('230KG', .055, (-.4, -1.102, .53), 'trim')
    soiled(.55, '#857a68', .6)


@asset('vehicles', 'farm-tractor-green', 'farming-sim driving-and-truck-sim job-simulator', 'agriculture machine')
def _():
    thrift(3.5)
    g, dk, ye = 'body#2a7836', 'body#1f5f2a', 'body#e8c22a'
    n = 0
    for y, r, w, x in ((-1.3, .55, .34, .78), (.95, .94, .56, .93)):
        cyl(.09 if y < 0 else .14, 1.4, (0, y, r), 'darksteel', axis='x', seg=18)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*x, y, r):
                tyre(r, w, rim=ye, side=s, hub=.58, tread='lug', n=16 if y < 0 else 20, nuts=8, holes=0 if y < 0 else 6)
    box(.42, 2.7, .36, (0, -.32, .56), GM, b=.04); box(.5, .7, .6, (0, .9, .6), GM, b=.08); ball(.3, (0, .95, .92), GM, s=(1.1, 1, .8), seg=24, rows=14)
    # engine under a sculpted bonnet
    box(.46, 1.15, .42, (0, -.95, .82), 'metal#3f4347', b=.03)
    for s in sides():
        for i in range(4):
            cyl(.045, .1, (s*.26, -1.3+i*.22, 1.08), 'metal#6a6d70', axis='x', seg=16)
        tube([(s*.29, -1.35, 1.08), (s*.31, -1.0, 1.05), (s*.3, -.62, 1.1)], .035, 'metal#6a5a50', 10); cyl(.055, .2, (s*.27, -.62, .84), ye if s < 0 else 'white', seg=18)
    R = []
    for y, w, z0, z1 in ((-2.02, .27, 1.02, 1.36), (-1.98, .32, .98, 1.46), (-1.8, .355, 1.1, 1.545), (-1.2, .37, 1.2, 1.6), (-.55, .4, 1.2, 1.64), (-.1, .43, 1.15, 1.66)):
        R.append([(-w, y, z0), (w, y, z0), (w, y, z0+(z1-z0)*.6), (w*.94, y, z1-.05), (w*.72, y, z1), (0, y, z1+.018), (-w*.72, y, z1), (-w*.94, y, z1-.05), (-w, y, z0+(z1-z0)*.6)])
    loft(R, g, soft=38, sm=3); box(.62, .22, .56, (0, -1.9, .72), GM, b=.05); grille(.46, .5, (0, -2.045, .86), n=9, m='trim', frame=dk)
    for s in sides():
        box(.012, 1.3, .06, (s*.402, -.85, 1.36), ye, (1.6, 0, s*-1.8), b=0); text('FIELD', .1, (s*.4, -.55, 1.45), ye, (0, 0, s*90-s*2), t=.012); lamp((s*.2, -2.035, 1.4), .062, square=True); lamp((s*.5, -.02, 2.72), .055, square=True)
        beam((s*.72, -1.3, .56), (0, -1.3, .66), .14, .14, GM); ram((s*.12, -1.16, .62), (s*.58, -1.16, .56), .03)
        # rear mudguards
        q = arc(1.04, 12, 172, 22)
        extr(np.vstack([q, q[::-1]*.965]), .52, (s*.92, .95, .9), g, 'yz', b=.01); extr(np.vstack([[(-1.0, .1), (1.0, .2)], arc(1.0, 12, 172, 18)]), .03, (s*.67, .95, .9), g, 'yz', b=.006); box(.12, .05, .09, (s*1.05, 1.86, 1.44), 'glow#e02a20', b=.012); box(.1, .05, .08, (s*1.05, .12, 1.72), 'glow#ff9a1a', b=.012)
        ladder((s*.78, -.18, .45), (s*.7, -.18, 1.1), .3, 3, GM, .017, (0, 1, 0)); mirror((s*.6, .02, 2.2), (s*.95, -.12, 2.42), .17, .3)
        beam((s*.28, 1.35, .62), (s*.38, 2.05, .5), .05, .08, 'darksteel'); rod((s*.34, 1.85, .54), (s*.24, 1.55, 1.15), .02, 'steel'); beam((s*.18, 1.4, 1.2), (s*.26, 1.62, 1.16), .05, .06, 'darksteel')
        with at(s*.42, -2.12, .62):
            pass
    for i in range(6):
        box(.055, .1, .34, (-.19+i*.076, -2.1, .6), 'metal#3f4347', b=.01)
    box(.5, .06, .08, (0, -2.06, .9), GM); exhaust((.3, -1.05, 1.6), .045, .95, 'chrome'); lathe([(.05, 0), (.05, .16), (.085, .18), (.085, .28), (0, .31)], (-.26, -1.05, 1.6), 'trim', 22)
    cab(1.18, 1.22, 1.68, (0, .6, 1.06), g, ye, sill=.24, rake=.12); beacon((-.42, .95, 2.78), .055); rod((0, 1.35, .72), (0, 1.72, .72), .035, 'steel'); pipe(.11, .09, .12, (0, 1.52, .72), 'trim', 20, axis='y'); box(.16, .4, .05, (0, 1.75, .42), GM); cyl(.03, .16, (0, 1.88, .4), 'steel', seg=12)
    soiled(1.1, '#6b5237')


# ---- electronics
EL = HOME+' job-simulator tycoon'
ALU, INK = 'paint#b2b8c0', 'gloss#0c0e12'


def slab(w, h, r, t, at_=(0, 0, 0), m=ALU, plane='xy', b=None, n=6, holes=(), rot=(0, 0, 0)):
    """Plate with rounded corners."""
    extr(rrect(w, h, r, n), t, at_, m, plane, b=b, holes=holes, rot=rot)


def dots(nx, ny, p, at_, r=.0008, m=INK, n=(0, 0, 1), keep=None):
    """Drilled grille: one flat disc per hole."""
    A = facing(n)
    c = [(np.asarray(at_, float)+A[:, 0]*(i-(nx-1)/2)*p+A[:, 1]*(j-(ny-1)/2)*p, A, r, '#0c0e12') for i in range(nx) for j in range(ny) if keep is None or keep((i-(nx-1)/2)*p, (j-(ny-1)/2)*p)]
    strew(([(math.cos(i*TAU/6), math.sin(i*TAU/6), 0) for i in range(6)], [(0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5)]), c, m.split('#')[0])


def keys(rows, at_, pitch=.019, h=.002, m='plastic#23262b', cap=None, gap=.0028, leg='#9aa0aa', mark=True, slope=.86):
    """Keyboard: rows of key widths in pitches, each key a dished cap with a printed letter."""
    x0, y0, z0 = at_
    it = []
    for r, row in enumerate(rows):
        W = sum(abs(w) for w in row)
        x = x0-W*pitch/2
        for i, w in enumerate(row):
            if w > 0:
                k, d = w*pitch-gap, pitch-gap
                c = cap(r, i) if cap else m
                a, b = k/2, d/2
                s = 1-(1-slope)*min(1, h/.008)
                V = [(-a, -b, 0), (a, -b, 0), (a, b, 0), (-a, b, 0), (-a*s, -b*s, h*.9), (a*s, -b*s, h*.9), (a*s, b*s, h), (-a*s, b*s, h)]
                with at(x+w*pitch/2, y0-r*pitch, z0):
                    hull(V, c)
                if mark and w < 1.4:
                    it.append(((x+w*pitch/2-k*.12, y0-r*pitch+d*.12, z0+h+.0001), None, (min(k, d)*.13, d*.19, 1), leg))
            x += abs(w)*pitch
    bars = ((0, 0, .3, 1), (-.7, 0, .3, 1), (.7, 0, .3, 1), (0, .8, 1, .25), (0, 0, 1, .25), (0, -.8, 1, .25))
    for g, u in enumerate(((1, 2, 3, 4), (1, 5), (0, 3), (1, 2, 4), (1, 3, 5), (1, 2, 5), (1, 3, 4, 5))):   # A L T H C U E
        q = it[g::7]
        if q:
            V = [(x+s*w, y+t*h_, 0) for x, y, w, h_ in (bars[b] for b in u) for s, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            strew((V, [f for b in range(len(u)) for f in ((b*4, b*4+1, b*4+2), (b*4, b*4+2, b*4+3))]), q, 'glow')


def panel(at_, w, h, m, n=(0, -1, 0), d=.0004):
    """Flat picture element standing on XZ and facing -Y."""
    box(w, d, h, at_, m, b=0)


ANSI = ([1]*13+[2], [1.5]+[1]*12+[1.5], [1.75]+[1]*11+[2.25], [2.25]+[1]*10+[2.75], [1.25, 1.25, 1.25, 6.25, 1.25, 1.25, 1.25, 1.25])


@asset('home', 'laptop-open', EL+' stealth-action', 'computer electronics')
def _():
    slab(.33, .23, .012, .0125, (0, 0, .002), ALU, b=.0022); slab(.3, .2, .008, .0016, (0, 0, .0006), 'rubber#1c1d20', b=0)
    [slab(.05, .008, .0039, .002, (x, y, 0), 'rubber#1c1d20') for x in (-.12, .12) for y in (-.09, .09)]
    slab(.284, .104, .005, .0004, (0, .036, .0143), 'plastic#15171a', b=0)
    keys(([1]*14, *ANSI[:4], [1, 1, 1, 1.25, 5, 1.25, 1, 1, 1, 1]), (0, .0793, .0146), .01915, .0012, 'plastic#24272c')
    slab(.112, .07, .006, .0006, (0, -.066, .0143), 'paint#a2a8b1', b=.0002)
    for s in sides():
        dots(5, 38, .0026, (s*.1525, .036, .0147), .0008)
        for i, (y, w) in enumerate(((.07, .009), (.05, .009), (.025, .0135))):
            box(.0012, w, .0035, (s*.1648, y, .0065), INK, b=0); box(.0014, w*.6, .001, (s*.1648, y, .0077), 'gold' if s < 0 else 'steel', b=0)
    cyl(.0052, .27, (0, .1125, .0135), 'plastic#1a1c20', axis='x', seg=16)
    with node('screen', 0, .114, .0145, (-18, 0, 0)):
        slab(.33, .218, .012, .0055, (0, .0025, .11), ALU, 'xz', b=.0018); slab(.322, .21, .009, .0008, (0, -.0005, .11), INK, 'xz', b=0)
        panel((0, -.0012, .0155), .306, .19, 'screen#17365c*.8')
        cyl(.0016, .0006, (0, -.0012, .2098), 'gloss#26324a', axis='y', seg=10); ball(.0005, (.006, -.0012, .2098), 'glow#5aff7a*1.4', seg=6, rows=4)
        # a drawing program: model on the left, layers and curves on the right
        panel((0, -.0016, .1955), .306, .0095, 'screen#22262e'); [cyl(.0019, .0003, (-.147+i*.0065, -.002, .2003), 'glow'+c, axis='y', seg=10) for i, c in enumerate(('#ff5f57', '#febc2e', '#28c840'))]
        panel((-.146, -.0016, .0155), .014, .18, 'screen#262b34'); [slab(.0068, .0068, .0015, .0002, (-.146, -.0021, .186-i*.0125), 'glow'+('#5a9aff' if i == 2 else '#7d8794')+'*.7', 'xz', b=0, n=3) for i in range(9)]
        panel((.112, -.0016, .0155), .082, .18, 'screen#1e2229')
        for i in range(6):
            panel((.112, -.002, .178-i*.0118), .076, .0105, 'screen#2f5fae' if i == 1 else 'screen#2a2f39'); panel((.081, -.0024, .1797-i*.0118), .0075, .007, 'glow'+('#f0a030', '#e05a7a', '#4cc08a', '#5a9aff', '#c8a0ff', '#f0e0a0')[i]+'*.7'); panel((.106-.004*(i % 3), -.0024, .182-i*.0118), .032-.008*(i % 3), .0022, 'glow#c8d0dc*.7')
        panel((.112, -.002, .062), .076, .04, 'screen#14181f'); tube([(.0765+.071*t, -.0025, .068+.018*t+.012*math.sin(t*5.5)) for t in np.linspace(0, 1, 18)], .0006, 'glow#ffb44a*1.2', 4, 0); tube([(.0765+.071*t, -.0025, .09-.012*t+.008*math.sin(t*7)) for t in np.linspace(0, 1, 18)], .0006, 'glow#4ad0ff*1.2', 4, 0)
        for i in range(4):
            panel((.112, -.002, .05-i*.0085), .076, .003, 'screen#363c48'); cyl(.0024, .0003, (.085+.017*i, -.0024, .0515-i*.0085), 'glow#dfe6f0*.9', axis='y', seg=10)
        panel((-.034, -.0016, .024), .206, .09, 'screen#f0a878*.75'); panel((-.034, -.0019, .11), .206, .076, 'screen#6a86c8*.75'); cyl(.017, .0003, (-.0, -.0022, .117), 'glow#fff0c0*1.1', axis='y', seg=26)
        for i, (c, b, a, f) in enumerate((('#7a6aa8', .082, .02, 21), ('#4f4a86', .068, .016, 30), ('#2f3560', .054, .012, 40), ('#182040', .04, .008, 55))):
            X = np.linspace(-.137, .069, 26); extr(np.vstack([[(-.137, .024)], np.c_[X, b+a*np.sin(X*f+i*2)+a*.4*np.sin(X*f*2.7+i)], [(.069, .024)]])[::-1], .0003, (0, -.0025-.0003*i, 0), 'screen'+c+'*.9', b=0)


@asset('home', 'desktop-computer-setup', EL, 'pc monitor keyboard electronics')
def _():
    S.budget = 30000
    # curved monitor on an arm stand
    R = 1.1
    P = lambda x, z, d=0.: ((R-d)*math.sin(x/R)-.1, .13-R+(R-d)*math.cos(x/R), z)  # noqa: E731
    def bow(w, z0, z1, d, t, m, x0=0., n=16):
        X = np.linspace(x0-w/2, x0+w/2, n)
        loft([[P(x, z0, d), P(x, z1, d), P(x, z1, d-t), P(x, z0, d-t)] for x in X], m, soft=30)
    bow(.62, .15, .51, 0, .018, 'plastic#1f2125'); bow(.606, .163, .502, .0012, .002, INK); bow(.6, .168, .498, .0022, .0014, 'screen#0f1b2c*.9')
    # what is on it: a driving game
    bow(.599, .33, .42, .0028, .0008, 'screen#e8785a*.8'); bow(.6, .4, .4975, .0033, .0007, 'screen#6a3f8a*.8')
    q = lambda x, z, d: P(x, z, d)  # noqa: E731
    cyl(.05, .0007, q(0, .355, .004), 'glow#ffe08a*1.2', axis='y', seg=34)
    X = np.linspace(-.3, .3, 40)
    for i, (c, b, a, f) in enumerate((('#5a3a7a', .35, .028, 17), ('#2a2350', .335, .022, 29))):
        z = b+a*np.abs(np.sin(X*f+i))+a*.4*np.sin(X*f*2.3); loft([[P(x, .325, .0046+i*.0008), P(x, h, .0046+i*.0008), P(x, h, .0042+i*.0008), P(x, .325, .0042+i*.0008)] for x, h in zip(X, z)], 'screen'+c, soft=10)
    bow(.6, .168, .334, .0062, .0006, 'screen#2a1f4a*.8')
    for i in range(-7, 8):
        loft([[P(i*.012+.0007*s, .333, .0068) for s in (-1, 1)]+[P(i*.012+.0007*s, .333, .0064) for s in (1, -1)], [P(i*.075+.0025*s, .169, .0068) for s in (-1, 1)]+[P(i*.075+.0025*s, .169, .0064) for s in (1, -1)]], 'glow#ff5ac8*1.1') if abs(i*.075) < .3 else None
    [bow(.6, z, z+.0012, .0068, .0004, 'glow#ff5ac8*1.1') for z in (.32, .3, .272, .235, .19)]
    hull([P(x, z, .0075+d) for d in (0, .0006) for x, z in ((-.06, .19), (.06, .19), (.066, .215), (.04, .24), (-.04, .24), (-.066, .215))], 'screen#141a30'); [bow(.026, .212, .22, .0085, .0004, 'glow#ff4040*1.5', s*.044, 4) for s in sides()]; bow(.07, .222, .236, .0085, .0004, 'glow#58d8ff*.8', 0, 6)
    text('128', .035, P(.22, .185, .0085), 'glow#ffffff*1.2', (0, 0, -11.5), t=.0005); text('LAP 2/3', .014, P(-.22, .472, .0085), 'glow#ffffff*1.2', (0, 0, 11.5), t=.0005)
    box(.11, .03, .11, (-.1, .152, .28), 'plastic#26292e', b=.006); lathe([(.026, 0), (.024, .1), (.02, .32), (0, .32)], (-.1, .185, .012), 'gunmetal', 22); box(.05, .05, .05, (-.1, .175, .305), 'gunmetal', b=.008)
    lathe([(0, 0), (.1, 0), (.102, .003), (.098, .009), (.03, .012), (0, .012)], (-.1, .17, 0), 'gunmetal', 44)
    # keyboard, mat, mouse
    slab(.78, .3, .012, .003, (.0, -.17, 0), 'cloth#23262e', b=.001)
    slab(.445, .142, .008, .016, (-.12, -.17, .003), 'gunmetal', b=.003); slab(.43, .128, .005, .001, (-.12, -.17, .019), 'glow#5a3aff*.7', b=0)
    pal = ('plastic#2b2f36', 'plastic#3d434d', 'plastic#e0622a')
    keys((ANSI[0]+[-.25, 1, 1, 1], ANSI[1]+[-.25, 1, 1, 1], ANSI[2]+[-3.25], ANSI[3]+[-1.25, 1, -1], ANSI[4]+[-.25, 1, 1, 1]), (-.12, -.127, .0195), .0236, .0105, cap=lambda r, i: pal[2] if (r, i) in ((0, 0), (2, 12)) else (pal[1] if i == 0 or i > 11 or r == 4 else pal[0]), gap=.0036)
    tube([(-.12, -.1, .012), (-.13, .0, .006), (-.06, .06, .005), (-.02, .2, .006)], .0028, 'rubber#1c1d20', 7)
    sculpt([((.22, -.17, .016), None, (.03, .058, .018), 0), ((.22, -.155, .026), None, (.025, .038, .015), 0)], .01, 70, 'plastic#24272c', clip=[((0, 0, .0035), (0, 0, -1))], tris=1500)
    box(.0012, .055, .004, (.22, -.198, .0385), INK, (17, 0, 0), b=0); cyl(.0085, .0065, (.22, -.198, .038), 'rubber#3a3d42', axis='x', seg=18); torus(.0087, .0009, (.22, -.198, .038), 'glow#ff4a8a*1.5', axis='x', seg=18, seg2=5); tube([(.22, -.115, .012), (.225, -.03, .005), (.24, .1, .006), (.3, .2, .006)], .0022, 'rubber#1c1d20', 7)
    # tower with a glass side
    X0 = .42
    for y in (-.21, .31):
        box(.2, .02, .42, (X0, y, .02), 'plastic#1b1d21', b=.004)
    box(.2, .52, .014, (X0, .05, .012), 'plastic#1b1d21', b=.003); box(.2, .52, .014, (X0, .05, .43), 'plastic#1b1d21', b=.003); box(.006, .5, .41, (X0+.096, .05, .02), 'gunmetal', b=0); box(.004, .5, .4, (X0-.098, .05, .026), 'glass#8fa0ac', b=0)
    [cyl(.012, .012, (X0+x, y, 0), 'rubber#17181a', seg=14) for x in (-.08, .08) for y in (-.17, .27)]
    box(.004, .3, .3, (X0+.09, .12, .1), 'plastic#17201c', b=0)
    box(.045, .3, .115, (X0, .06, .115), 'plastic#2b2e34', b=.006); box(.003, .3, .012, (X0-.0225, .06, .2), 'enamel#c8ccd4', b=.001); box(.002, .12, .006, (X0-.0238, .12, .203), 'glow#a05aff*1.4', b=0)
    for k in range(3):   # graphics card stood up to show its fans
        with at(X0-.0228, -.037+.097*k, .158, (0, -90, 0)):
            torus(.041, .0028, m='enamel#c8ccd4', seg=36, seg2=6); cyl(.039, .001, m=INK, seg=30); lathe([(.012, 0), (.012, .004), (0, .005)], m='plastic#3a3e46', seg=20); [hull([(.012, -.003, .001), (.012, .003, .003), (.037, .007, .0008), (.036, .017, .003), (.012, .001, .0034)], 'plastic#4a4e58', rot=(0, 0, q*360/9)) for q in range(9)]
    with at(X0+.075, .12, .33, (0, -90, 0)):
        cyl(.045, .03, m='gunmetal', seg=30, b=.004); cyl(.038, .004, (0, 0, .03), INK, seg=30); torus(.04, .003, (0, 0, .033), 'glow#3fd0ff*1.5', seg=32, seg2=6); [box(.05-.01*k, .004, .0008, (0, .01-.01*k, .0342), 'glow#e8f4ff*1.1', b=0) for k in range(3)]
        [tube([(-.02, s*.012, .02), (-.05, s*.02, .035), (-.08, .06+s*.015, .02), (-.09, .15, .0)], .006, 'rubber#1c1d20', 9) for s in sides()]
    for k in range(4):
        box(.03, .005, .12, (X0+.07, -.03-.012*k, .24), 'enamel#c8ccd4', b=.001); box(.031, .0052, .008, (X0+.07, -.03-.012*k, .353), 'glow'+('#ff4a8a', '#a05aff', '#3fd0ff', '#4affa0')[k]+'*1.6', b=0)
    [tube([(X0+.07, -.1, .2+k*.004), (X0+.04, -.13, .16+k*.004), (X0+.06, -.1, .06+k*.004), (X0+.08, .1, .05)], .0022, 'rubber'+('#1c1d20', '#c8302a', '#d8a020')[k % 3], 5) for k in range(6)]; box(.17, .2, .08, (X0+.005, .19, .03), 'plastic#1f2125', b=.004)
    for i in range(3):   # front fans behind a mesh
        z = .1+i*.128
        c = 'glow'+('#3fd0ff', '#a05aff', '#ff4a8a')[i]+'*1.5'
        with at(X0, -.2215, z):
            pipe(.062, .055, .012, m='plastic#26292e', seg=34, axis='y'); torus(.056, .0032, (0, -.007, 0), c, axis='y', seg=36, seg2=6); cyl(.018, .012, (0, -.001, 0), 'plastic#17181b', axis='y', seg=20); cyl(.008, .001, (0, -.0075, 0), c, axis='y', seg=14)
            for k in range(7):
                a = k*TAU/7; g = lambda r, t: (r*math.cos(a+t), (.003 if t > .2 else -.004), r*math.sin(a+t)); loft([[g(r, 0+r*6), g(r, .42+r*6), (g(r, .42+r*6)[0], g(r, .42+r*6)[1]+.0015, g(r, .42+r*6)[2]), (g(r, r*6)[0], g(r, r*6)[1]+.0015, g(r, r*6)[2])] for r in (.017, .035, .052)], 'plastic#3a3e46', soft=30)
    slab(.03, .012, .005, .002, (X0-.06, -.19, .444), 'glow#ffffff*.9'); [box(.012, .006, .001, (X0-.02+k*.02, -.19, .4442), INK, b=0) for k in range(3)]
    # headset stand is left to its own model; a mug of pens keeps the scale honest
    lathe([(0, 0), (.036, 0), (.038, .004), (.038, .09), (.036, .092), (.0345, .09), (.0345, .006), (0, .006)], (-.36, .06, 0), 'gloss#e8e2d4', 34); tube([(-.396, .06, .072), (-.42, .06, .066), (-.42, .06, .03), (-.396, .06, .022)], .0055, 'gloss#e8e2d4', 9); [rod((-.36+.012*math.cos(k*2), .06+.012*math.sin(k*2), .01), (-.36+.032*math.cos(k*2), .06+.032*math.sin(k*2), .15+.01*k), .0035, 'gloss'+c, seg=7) for k, c in enumerate(('#e0b020', '#c8302a', '#2f6fc0', '#1c1d20'))]


@asset('home', 'smartphone-modern', EL, 'mobile phone electronics')
def _():
    with at(0, 0, .037, (-62, 0, 0)):
        slab(.0745, .1545, .0115, .0072, m='chrome', plane='xz', b=.0022, n=8); slab(.0715, .1515, .0102, .0008, (0, -.0034, 0), INK, 'xz', b=.0003, n=8)
        slab(.0735, .1535, .011, .0008, (0, .0036, 0), 'gloss#2c3c50', 'xz', b=.0003, n=8)
        slab(.0672, .1465, .0084, .0003, (0, -.0039, 0), 'screen#141c40', 'xz', b=0, n=7)
        # painted wallpaper: dunes under a night sky
        X = np.linspace(-.0332, .0332, 24)
        for i, (c, b, a, f) in enumerate((('#3a2f78', .02, .012, 70), ('#7a3f8a', .002, .012, 88), ('#d8586a', -.016, .01, 104), ('#f0985a', -.034, .008, 130))):
            z = b+a*np.sin(X*f+i*1.9); extr(np.vstack([[(-.0335, -.045-.004*i), (.0335, -.045-.004*i)], np.c_[X, z][::-1]]), .0002, (0, -.0042-.0002*i, 0), 'screen'+c+'*.8', b=0)
        extr(np.vstack([[(-.0335, -.0565)], arc(.0083, 180, 270, 7, -.0252, -.0648), arc(.0083, 270, 360, 7, .0252, -.0648), [(.0335, -.044), (-.0335, -.044)]]), .0002, (0, -.0045, 0), 'screen#f0985a*.8', b=0)
        text('9:41', .0062, (-.0215, -.0047, .0626), 'glow#ffffff*1.2', t=.0002); [box(.0011, .0002, .0014+.0009*k, (.014+k*.0018, -.0047, .063), 'glow#ffffff*1.2', b=0) for k in range(4)]; slab(.0068, .0034, .001, .0002, (.0265, -.0047, .0648), 'glow#5aff8a*1.1', 'xz', b=0, n=3); slab(.022, .0066, .0033, .0004, (0, -.0045, .0655), INK, 'xz', b=0); cyl(.0016, .0003, (.0068, -.0049, .0655), 'gloss#1f2c58', axis='y', seg=14)
        text('TUE 14', .0036, (0, -.0052, .0515), 'glow#ffe0d0*1.1', t=.0002); text('09 41', .0135, (0, -.0052, .034), 'glow#ffffff*1.3', t=.0003)
        C = ('#e84a3a', '#3fb86a', '#f0b030', '#4a9af0', '#f4f4f4', '#a05ae0', '#20b8c8', '#f07ab0', '#2a2e38', '#ff8a3a', '#5ad0a0', '#e8e4d8')
        for r in range(3):
            for k in range(4):
                x, z = -.0235+k*.01565, .017-r*.0172
                slab(.0118, .0118, .0029, .0006, (x, -.0053, z), 'gloss'+C[r*4+k], 'xz', b=.0002, n=5)
                w = 'glow#ffffff*1.05' if C[r*4+k] not in ('#f4f4f4', '#e8e4d8') else 'glow#e0483a'
                q = (r*4+k) % 6
                with at(x, -.0058, z):
                    if q == 0: torus(.0032, .0005, m=w, axis='y', seg=18, seg2=4)
                    elif q == 1: extr([(-.0025, -.0032), (.0036, 0), (-.0025, .0032)], .0002, m=w, b=0)
                    elif q == 2: extr(star(5, .0038, .0018), .0002, m=w, b=0)
                    elif q == 3: [box(.0013, .0002, .002+.0016*j, (-.0026+.0026*j, 0, -.003), w, b=0) for j in range(3)]
                    elif q == 4: slab(.007, .005, .0008, .0002, m=w, plane='xz', b=0, n=3); cyl(.0014, .0003, (0, -.0001, 0), 'glow#3a3f4a', axis='y', seg=12)
                    else: extr([(0, -.0036), (.0034, .0002), (.0022, .003), (0, .0018), (-.0022, .003), (-.0034, .0002)], .0002, m=w, b=0)
        slab(.0605, .0168, .0062, .0003, (0, -.0053, -.0588), 'glow#ffffff*.42', 'xz', b=0, n=6)
        for k in range(4):
            slab(.0118, .0118, .0029, .0006, (-.0222+k*.0148, -.0057, -.0588), 'gloss'+('#3fc860', '#3a8af0', '#f0f0f0', '#e8453a')[k], 'xz', b=.0002, n=5); cyl(.0028, .0002, (-.0222+k*.0148, -.0062, -.0588), 'glow'+('#ffffff', '#ffffff', '#e8453a', '#ffffff')[k], axis='y', seg=14)
        slab(.024, .0011, .0005, .0002, (0, -.0054, -.0705), 'glow#ffffff', 'xz', b=0, n=3)
        box(.0012, .0034, .011, (.0374, 0, .024), 'chrome', b=.0004); [box(.0012, .0034, .009, (-.0374, 0, z), 'chrome', b=.0004) for z in (.03, .017)]; box(.0012, .0034, .0045, (-.0374, 0, .047), 'paint#e0622a', b=.0004)
        slab(.0095, .003, .0014, .0004, (0, 0, -.0773), INK, 'xy', b=0, n=4); [cyl(.0007, .0004, (s*(.011+.0032*k), 0, -.0773), INK, seg=8) for s in sides() for k in range(5)]
        with at(-.0155, .0048, .0535):   # camera island
            slab(.034, .0345, .009, .0018, m='gloss#25323f', plane='xz', b=.0006, n=7)
            for x, z in ((-.0078, .0078), (-.0078, -.0078), (.0072, 0)):
                cyl(.0066, .0026, (x, .0017, z), 'chrome', axis='y', seg=28); cyl(.0056, .0008, (x, .003, z), INK, axis='y', seg=26); ball(.0032, (x, .0024, z), 'gloss#1c2c6a', s=(1, .5, 1), seg=16, rows=8)
            cyl(.0022, .0006, (.0078, .0012, .0108), 'glow#fff4d8*.9', axis='y', seg=14)
    # walnut stand with a charging puck and cable
    extr([(-.012, 0), (.07, 0), (.07, .009), (.046, .0548), (.0405, .0517), (-.012, .0238)], .056, m='walnut', plane='yz', b=.0022)
    [cyl(.004, .001, (x, y, -.0008), 'rubber#1c1d20', seg=12) for x in (-.02, .02) for y in (-.004, .06)]
    tube([(0, .056, .02), (0, .075, .012), (.012, .1, .0025), (.05, .105, .0025), (.075, .08, .0025)], .0018, 'cloth#d8d8d4', 8); rod((0, .046, .024), (0, .06, .018), .003, 'gloss#e8e8e4', seg=12)


@asset('home', 'game-console-controller', EL+' party-minigames', 'gamepad electronics joypad')
def _():
    c, d = '#2a2d34', '#e6e6e2'
    top = [((-.045, .004, .027), (.045, .004, .027), .023, .023, d), ((-.055, 0, .026), None, (.031, .034, .021), 0, d), ((.055, 0, .026), None, (.031, .034, .021), 0, d)]
    top += [((s*.056, -.004, .024), (s*.077, -.066, .02), .0255, .0165, d) for s in sides()]+[((0, -.006, .025), None, (.045, .026, .019), 0, d)]
    V = sculpt(top, .011, 118, 'wax#e2e3e0', clip=[((0, 0, .0219), (0, .06, -1))], tris=6500, soft=60); sculpt(top, .011, 100, 'plastic~.3'+c, clip=[((0, 0, .0211), (0, -.06, 1))], tris=3500, soft=60); sculpt(top, .011, 60, INK, clip=[((0, 0, .024), (0, 0, 1)), ((0, 0, .019), (0, 0, -1))], grow=-.0008, tris=900)
    Z = lambda x, y, r=.006: float(V[(np.hypot(V[:, 0]-x, V[:, 1]-y) < r) | (np.hypot(V[:, 0]-x, V[:, 1]-y) < np.hypot(V[:, 0]-x, V[:, 1]-y).min()+1e-4)][:, 2].max())  # noqa: E731
    # sticks in dished wells
    for x, y in ((-.027, -.021), (.027, -.021)):
        with at(x, y, Z(x, y, .012)-.0005, (-4, 0, 0)):
            lathe([(.0155, -.004), (.0155, .0022), (.0145, .0032), (.0125, .0026), (.0105, -.001), (0, -.002)], m='gloss#1c1e23', seg=34); lathe([(.0095, -.002), (.0062, .002), (.0045, .004), (.0045, .0095)], m='rubber#1b1c1f', seg=20)
            lathe([(.004, .0085), (.0088, .0095), (.0099, .0112), (.0099, .0136), (.0088, .0148), (.0068, .0143), (.0045, .0132), (0, .0128)], m='rubber#232428', seg=34); strew(bud_(4, .5, .5), [((.0094*math.cos(k*TAU/36), .0094*math.sin(k*TAU/36), .0142), None, (.0012, .0012, .0016), '#2c2d31') for k in range(36)], 'rubber')
    # pad and face buttons
    with at(-.0585, .008, Z(-.0585, .008, .012)-.0004, (0, -5, 0)):
        lathe([(.0155, -.004), (.0155, .0012), (.0147, .002), (.0138, .0012), (0, .0006)], m='gloss#1c1e23', seg=34)
        q = .0042; w = .0128
        extr([(q, q), (w, q), (w, -q), (q, -q), (q, -w), (-q, -w), (-q, -q), (-w, -q), (-w, q), (-q, q), (-q, w), (q, w)][::-1], .0042, (0, 0, .001), 'plastic#2f333b', 'xy', b=.0012)
        [extr([(-.0014, .0074), (.0014, .0074), (0, .0102)], .0002, (0, 0, .0052), 'glow#8a93a0*.7', 'xy', b=0, rot=(0, 0, a)) for a in (0, 90, 180, 270)]
    with at(.0585, .008, Z(.0585, .008, .012)-.0002, (0, 5, 0)):
        lathe([(.0205, -.005), (.0205, .0002), (.0198, .001), (.0185, .0004), (0, 0)], m='gloss#1c1e23', seg=34)
        for a, k, l in ((0, '#d8322a', 'B'), (90, '#e8b82a', 'Y'), (180, '#2f7fd0', 'X'), (270, '#3fa84a', 'A')):
            r = math.radians(a); x, y = .0118*math.cos(r), .0118*math.sin(r)
            lathe([(.0052, 0), (.0052, .0036), (.0046, .0046), (.003, .0052), (0, .0054)], (x, y, 0), 'gloss'+k, 22)
            with at(x, y, .0055, (-90, 0, 0)):
                text(l, .0045, (0, 0, 0), 'glow#ffffff*.9', t=.0003)
    # triggers, bumpers, middle keys, lights, seam screws and port
    for s in sides():
        with at(s*.054, .0245, .0345, (0, 0, -s*13)):
            extr(rrect(.036, .012, .004, 4), .011, (0, 0, 0), 'gloss#2a2d34', 'xy', b=.002)
        with at(s*.056, .029, .017, (0, 0, -s*13)):
            loft([[(x, y, z) for x, y in rrect(.03*k, .014*k, .004, 4, 0, o)] for z, k, o in ((-.006, .7, .009), (0, .95, .006), (.009, 1, .001), (.014, .94, 0))], 'plastic#2a2d34', soft=60)
        slab(.0075, .0034, .0016, .002, (s*.0155, .0125, Z(s*.0155, .0125)-.0008), 'rubber#3a3d44', b=.0005)
        dots(5, 3, .0024, (s*.0085, -.006, Z(s*.0085, -.006)+.0003), .0007)
    lathe([(.0082, -.002), (.0082, .0016), (.0072, .0024), (0, .0026)], (0, .0155, Z(0, .0155)-.0002), 'gloss#1c1e23', 26); torus(.0074, .0006, (0, .0155, Z(0, .0155)+.002), 'glow#4fd0ff*1.6', seg=28, seg2=5); extr(star(4, .0044, .0016), .0004, (0, .0155, Z(0, .0155)+.0023), 'glow#dff6ff*1.2', 'xy', b=0)
    [ball(.0011, (-.0066+.0044*k, .004, Z(0, .004)+.0002), 'glow#5aff9a*1.5' if k < 2 else 'gloss#17181b', seg=8, rows=5) for k in range(4)]
    box(.011, .004, .0045, (0, .026, .026), INK, b=.0008)
    tube([(0, .028, .028), (0, .05, .022), (.02, .085, .004), (.07, .1, .003), (.1, .075, .003), (.085, .05, .003), (.05, .058, .003), (.045, .09, .0068), (.09, .12, .003)], .0019, 'rubber#1c1d20', 8, 6)


@asset('home', 'headphones-over-ear', EL+' tap-rhythm', 'music audio electronics')
def _():
    L, D = 'strap~.3#7a4a2a', 'gunmetal'
    A = np.linspace(.08, math.pi-.08, 26)
    band = lambda a, r, w, z=.1: (r*.86*math.cos(a), w, z+r*math.sin(a))  # noqa: E731
    loft([[band(a, .1, -.012), band(a, .1, .012), band(a, .1035, .0105), band(a, .1035, -.0105)] for a in A], 'steel', soft=30)
    # stitched leather over a padded crown
    loft([[band(a, .0975+q[1]*(.75+.25*math.sin(a)**2), q[0]*(.75+.25*math.sin(a))) for q in ((-.017, .0), (-.0145, -.0055), (-.006, -.0085), (.006, -.0085), (.0145, -.0055), (.017, 0), (.0145, .0095), (0, .0105), (-.0145, .0095))] for a in np.linspace(.42, math.pi-.42, 24)], L, soft=70)
    strew(bud_(4, .5, .5), [(np.array(band(a, .1085, s*.0125)), facing((math.cos(a), 0, math.sin(a))), (.0022, .0008, .0012), '#e8d8b8') for s in sides() for a in np.linspace(.55, math.pi-.55, 44)], 'leaf')
    for s in sides():
        with at(s*.0845, 0, .104):
            box(.007, .026, .02, (0, 0, -.012), D, b=.002); [box(.0014, .0012, .0035, (s*.0042, -.006+.004*k, -.006), INK, b=0) for k in range(4)]; bolts([(s*.0035, 0, .003)], .0022, 'darksteel', (s, 0, 0), False)
        with at(s*.083, 0, .055, (0, s*5, 0)):
            box(.0045, .012, .03, (s*.0025, 0, .027), 'steel', b=.001)
            tube([(s*.002, .046*math.cos(a), .046*math.sin(a)) for a in np.linspace(-.15, math.pi+.15, 22)], .0032, 'steel', 9, 0); [cyl(.005, .009, (s*.002, q*.0455, 0), D, axis='y', seg=16) for q in sides()]
            with at(rot=(0, s*90, 0)):
                lathe([(.036, -.009), (.041, -.007), (.0425, 0), (.0415, .007), (.038, .0115), (.0335, .0125), (.032, .0105), (.0265, .0098), (.0245, .0125), (.012, .0135), (0, .0138)], m='enamel#26282d', seg=48); torus(.0378, .0013, (0, 0, .0117), 'copper', seg=48, seg2=6); torus(.0245, .0009, (0, 0, .0125), 'copper', seg=40, seg2=5)
                dots(23, 23, .0021, (0, 0, .0137), .0007, keep=lambda x, y: .0135 < math.hypot(x, y) < .0225)
                N, M = 48, 12   # pleated leather cushion
                loft([[((.0305+(.0118+.0007*math.cos(k*TAU*12/N))*math.cos(t))*math.cos(k*TAU/N), (.0365+(.0118+.0007*math.cos(k*TAU*12/N))*math.cos(t))*math.sin(k*TAU/N), -.0175+.0105*math.sin(t)) for t in np.arange(M)*TAU/M] for k in list(range(N))+[0]], L, soft=75, caps=False)
                cyl(.024, .001, (0, 0, -.0125), 'cloth#1c1d20', seg=30)
                text('L' if s < 0 else 'R', .016, (0, 0, -.0128), 'cloth#6a6d74', (90, 0, 0), t=.0006)
    # cable with a braided sleeve, coiled on the table
    C = [(-.084, -.012, .015), (-.09, -.03, .006), (-.06, -.075, .003), (0, -.1, .003), (.05, -.08, .003), (.04, -.04, .003), (-.01, -.035, .0035), (-.04, -.07, .0065), (0, -.11, .0055), (.065, -.105, .003), (.1, -.07, .003)]
    tube(C, .0017, 'cloth#2a2b30', 8, 7); rod((-.0835, -.01, .022), (-.085, -.014, .011), .003, D, seg=12); rod((.098, -.072, .0035), (.112, -.058, .0035), .0034, D, seg=14); rod((.112, -.058, .0035), (.123, -.047, .0035), .0017, 'gold', seg=12); [torus(.0018, .0003, (.1155+.003*k, -.0545+.003*k, .0035), INK, (90, 0, 45), seg=12, seg2=4) for k in range(2)]


@asset('home', 'camera-dslr', EL+' point-and-click-adventure walking-sim', 'photo electronics lens')
def _():
    B, G = 'plastic~.3#212327', 'strap~.25#1b1c1f'
    w = lambda k, y, z: [(-.069, .002), (-.062, 0), (.064, 0), (.07, .006), (.0715, .05), (.066, .074), (.05, .081), (.034, .083), (.024, .097), (.013, .1045), (-.013, .1045), (-.024, .097), (-.034, .083), (-.05, .083), (-.066, .078), (-.0715, .062)]  # noqa: E731
    prof = spline(w(0, 0, 0), 4, True)
    loft([[(x*k, y, .05+(z-.05)*k) for x, z in prof] for y, k in ((-.025, .955), (-.022, .99), (-.016, 1), (.018, 1), (.024, .985), (.027, .95))], B, soft=50)
    # leatherette wrap and the hand grip
    sculpt([((-.056, -.022, .012), (-.054, -.028, .064), .0165, .0165), ((-.056, -.01, .012), (-.056, -.01, .07), .017, .015)], .01, 70, G, clip=[((0, 0, .002), (0, 0, -1))], tris=2200); extr(rrect(.05, .06, .006, 4, .046, .036), .0016, (0, -.0252, 0), G, b=.0006)
    lathe([(.0085, -.004), (.0085, .002), (.0078, .003), (.006, .0022), (0, .002)], (-.0545, -.034, .0755), 'chrome', 22, (24, 0, 0)); cyl(.0098, .005, (-.0545, -.0335, .0725), B, seg=26, rot=(24, 0, 0)); lathe([(.006, 0), (.006, .003), (.0055, .0035), (0, .0035)], (-.054, -.018, .0795), 'plastic#3a3d44', 16, flute=(16, .05))
    # lens: knurled rings, engraved scales, coated glass
    with at(.012, -.024, .043, (90, 0, 0)):
        lathe([(.0345, 0), (.0345, .004), (.032, .005), (.032, .01)], m='chrome', seg=44)
        lathe([(.0315, .009), (.034, .011), (.034, .026), (.0325, .0275), (.0325, .029), (.0365, .031), (.0365, .058), (.035, .06), (.035, .0625), (.036, .064), (.036, .08), (.0345, .082), (.0345, .086), (.0372, .0885), (.0372, .1), (.0355, .1015), (.033, .1005), (.0325, .094)], m=B, seg=56)
        for z0, z1, n, r in ((.033, .056, 44, .0367), (.066, .078, 56, .0362)):
            strew(([(-1, -1, 0), (1, -1, 0), (1, 1, 0), (-1, 1, 0), (-.6, -.96, 1), (.6, -.96, 1), (.6, .96, 1), (-.6, .96, 1)], [(4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4), (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7)]), [((r*math.cos(a)*.994, r*math.sin(a)*.994, (z0+z1)/2), np.c_[(-math.sin(a), math.cos(a), 0), (0, 0, 1.), (math.cos(a), math.sin(a), 0)], (TAU*r/n*.32, (z1-z0)/2, .0013), '#1b1c1f') for a in np.arange(n)*TAU/n], 'rubber', soft=20)
        torus(.0348, .0011, (0, 0, .084), 'gloss#c8302a', seg=56, seg2=6); torus(.0328, .0009, (0, 0, .0282), 'chrome', seg=48, seg2=5)
        for i, t in enumerate(('24', '35', '50', '70')):
            with at(rot=(0, 0, 118-19*i)):
                with at(.0342, 0, .0165, (0, 0, 90)):
                    text(t, .005, (0, 0, 0), 'glow#e8eaec*.7', t=.0002)
        lathe([(.0325, .095), (.027, .088), (.0265, .084), (0, .082)], m='gloss#0e0f14', seg=44); torus(.0268, .0007, (0, 0, .0878), 'chrome', seg=44, seg2=5)
        ball(.0265, (0, 0, .0835), 'gloss#1f1f5c', s=(1, 1, .28), seg=36, rows=14, lo=0); ball(.0125, (.0, 0, .0895), 'gloss#3a1f6a', s=(1, 1, .16), seg=24, rows=8, lo=0); ball(.0042, (-.0095, .0105, .0895), 'glow#c8e4ff*.8', s=(1.3, .8, .2), seg=12, rows=6)
    # prism hump, hot shoe, dials
    text('ORA', .0095, (0, -.0246, .0865), 'glow#eef0f2*.9', t=.0024); slab(.022, .02, .002, .002, (0, .009, .1035), 'steel'); [box(.003, .02, .0014, (s*.0082, .009, .1062), 'steel', b=0) for s in sides()]; [cyl(.0011, .0004, (x, y, .1055), 'gold', seg=8) for x, y in ((0, .009), (-.004, .004), (.004, .004), (0, .015))]
    lathe([(.0125, 0), (.0125, .0085), (.0118, .0095), (0, .0095)], (.0465, .0, .0795), 'gunmetal', 32, flute=(26, .035)); [box(.0008, .0028, .0003, (.0465+.0085*math.sin(a), .0085*math.cos(a), .0891), 'glow#eef0f2*.8', (0, 0, -math.degrees(a)), b=0) for a in np.arange(10)*TAU/10]; box(.001, .0045, .0003, (.0465, .0135, .0821), 'glow#ffffff', b=0)
    slab(.026, .017, .002, .0008, (-.0475, .006, .0818), 'screen#8fa89a*.35'); text('125', .005, (-.05, .004, .0828), INK, (-90, 0, 0), t=.0002)
    # back: screen, eyecup, wheel and keys
    slab(.066, .046, .003, .003, (-.012, .0285, .033), INK, 'xz', b=.0008); box(.057, .0008, .038, (-.012, .0302, .014), 'screen#5a8ac0*.7', b=0); extr([(-.0405, .014), (.0165, .014), (.0165, .026), (.004, .033), (-.01, .024), (-.022, .037), (-.0405, .022)], .0004, (0, .0308, 0), 'screen#22463a', b=0); cyl(.0035, .0004, (.006, .0308, .044), 'glow#fff0b0*1.2', axis='y', seg=16)
    extr(rrect(.032, .021, .005, 4, 0, .088), .009, (0, .031, 0), 'rubber#17181a', b=.002, holes=[rrect(.02, .0115, .003, 3, 0, .088)]); box(.021, .001, .0125, (0, .0285, .0818), 'gloss#2a3550', b=0)
    lathe([(.0125, 0), (.0125, .002), (.0115, .003), (.007, .0028), (.0065, .0038), (0, .0038)], (.045, .0265, .032), B, 30, (-90, 0, 0), flute=(24, .02)); [cyl(.0034, .0026, (x, .028, z), 'plastic#3a3d44', axis='y', seg=14) for x, z in ((.034, .057), (.045, .057), (.056, .057), (.034, .012), (.045, .012))]; ball(.0012, (.056, .0282, .012), 'glow#ff4030*1.5', seg=8, rows=5)
    # woven strap on steel eyelets
    for s in sides():
        torus(.0042, .001, (s*.073, 0, .066), 'steel', axis='y', seg=18, seg2=6)
    P = spline([(-.076, 0, .064), (-.105, .02, .035), (-.112, .06, .006), (-.06, .105, .003), (.01, .092, .006), (.07, .11, .003), (.115, .062, .006), (.105, .02, .036), (.076, 0, .064)], 7)
    T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; n = len(P); R = []
    for i in range(n):
        t = min(i, n-1-i)/8; wd = np.array([0, 0, 1.])*max(0, 1-t)+np.array([.15, .1, 1.])*min(1, t)
        o = unit(np.cross(T[i], np.cross(wd, T[i]))); u = np.cross(T[i], o); h = .0055 if t < 1.4 else .0095
        c = P[i]+[0, 0, max(0, h-P[i][2]+.001)]
        R.append([c+o*h-u*.0009, c+o*h+u*.0009, c-o*h+u*.0009, c-o*h-u*.0009])
    loft(R, 'cloth#2a2c33', soft=30); loft([[a+(a-c)*.0+(b-a)*1.25+(d-a)*.42, a+(b-a)*1.25+(d-a)*.58, a+(d-a)*.58-(b-a)*.25, a+(d-a)*.42-(b-a)*.25] for a, b, c, d in R[10:-10]], 'cloth#c8302a', soft=30)


@asset('home', 'television-flat-screen', EL, 'tv electronics living room')
def _():
    slab(1.35, .78, .012, .028, (0, .006, .49), 'plastic#1b1d21', 'xz', b=.004); slab(1.342, .772, .01, .004, (0, -.0095, .49), INK, 'xz', b=.0008); box(1.0, .035, .42, (0, .03, .16), 'plastic#212327', b=.01)
    [box(.7, .003, .006, (0, .0485, .2+k*.018), INK, b=0) for k in range(10)]
    W, z0, z1, Y = .662, .117, .864, -.0125
    panel((0, Y, z0), 2*W, z1-z0, 'screen#3a7ac8*.75')
    lay = [0]
    def pic(poly, c, k=.8, m='screen'):   # one flat layer of the picture, each a hair in front of the last
        lay[0] += 1; extr(poly, .0004, (0, Y-.0005-.00045*lay[0], 0), m+c+'*%s' % k, b=0)
    X = np.linspace(-W, W, 48)
    for i, (b, c) in enumerate(((.73, '#5a96d8'), (.62, '#86b8e8'), (.53, '#c0dcee'), (.47, '#f4dcb0'))):
        pic(np.vstack([[(-W, z0), (W, z0)], [(W, b), (-W, b)]]), c)
    pic(circ(.052, 30, .33, .66), '#fff2c0', 1.1, 'glow')
    for x, z, s in ((-.42, .76, 1), (-.33, .745, .75), (.1, .79, .8), (.17, .782, .6), (.52, .75, .7)):
        pic([(p, max(q, z-.012*s)) for p, q in circ(.075*s, 24, x, z, .03*s)], '#f6fafc')
    ridge = lambda b, a, f, p, s=1.: np.c_[X, b+a*np.abs(np.sin(X*f+p))**s+a*.35*np.sin(X*f*2.9+p*2)+a*.14*np.sin(X*f*7.3)]  # noqa: E731
    for b, a, f, p, c in ((.44, .16, 3.1, .5, '#8aa0c4'), (.4, .13, 4.3, 1.8, '#64809c'), (.37, .085, 5.5, .2, '#4a6a62'), (.34, .05, 6.4, 2.2, '#3a5c3e')):
        r = ridge(b, a, f, p, 1.2); pic(np.vstack([[(-W, z0), (W, z0)], r[::-1]]), c)
        if b > .39:
            for x0 in ((-.52, .47) if b > .43 else (-.12,)):   # snow on the tops
                j = [k for k in range(48) if abs(X[k]-x0) < .1 and r[k, 1] > b+a*.72]
                if len(j) > 2:
                    T = r[j]; low = np.c_[T[:, 0], T[:, 1]-.03-.018*np.sin(np.arange(len(j))*2.2)]; low[0, 1], low[-1, 1] = T[0, 1]-.002, T[-1, 1]-.002; pic(np.vstack([low, T[::-1]]), '#f0f6fc')
    pic([(-W, .27), (W, .27), (W, .345), (-W, .345)], '#4a90b8'); [pic([(x, z), (x+w, z), (x+w*.9, z+.004), (x+.02, z+.004)], '#c8e8f4') for x, z, w in ((-.5, .32, .2), (.1, .305, .3), (-.2, .29, .25), (.36, .328, .16))]
    pic(np.vstack([[(-W, z0), (W, z0)], np.c_[X, .265+.03*np.sin(X*3.2+.4)+.006*np.sin(X*31)][::-1]]), '#5a9440'); pic(np.vstack([[(-W, z0), (W, z0)], np.c_[X, .19+.03*np.sin(X*4.4+2)+.006*np.sin(X*37)][::-1]]), '#3f7430')
    for x, z, h in ((-.55, .2, .27), (-.46, .19, .2), (-.6, .17, .17), (.5, .19, .24), (.59, .18, .3), (.42, .17, .15)):
        pic([(x-h*.24, z), (x+h*.24, z), (x+h*.13, z+h*.32), (x+h*.19, z+h*.32), (x+h*.09, z+h*.62), (x+h*.12, z+h*.62), (x, z+h), (x-h*.12, z+h*.62), (x-h*.09, z+h*.62), (x-h*.19, z+h*.32), (x-h*.13, z+h*.32)], '#1f4a34')
    pic([(-.02, .2), (.12, .2), (.12, .262), (.05, .3), (-.02, .262)], '#a8482e'); pic([(-.034, .256), (.134, .256), (.05, .308)], '#5a2a22'); pic([(.035, .2), (.065, .2), (.065, .24), (.035, .24)], '#ffd890', 1, 'glow')
    box(.09, .012, .01, (0, -.004, .094), 'plastic#1b1d21', b=.002); ball(.0025, (0, -.0115, .0985), 'glow#ff3a2a*1.6', seg=8, rows=6)
    for s in sides():   # splayed cast feet
        for q in sides():
            tube([(s*.44, 0, .115), (s*.455, q*.03, .06), (s*.47, q*.13, .008), (s*.472, q*.165, .006)], [.011, .009, .006, .005], 'gunmetal', 10, 5, flat=1.5)
            slab(.03, .024, .009, .003, (s*.472, q*.165, 0), 'rubber#1c1d20')
    # soundbar, cables and remote
    slab(.96, .075, .034, .058, (0, -.12, .004), 'cloth#2a2c32', b=.006, n=7); slab(.966, .079, .036, .004, (0, -.12, .06), 'gunmetal', b=.001, n=7); [slab(.05, .05, .02, .004, (s*.4, -.12, 0), 'rubber#1c1d20') for s in sides()]; [cyl(.0065, .0014, (-.03+.02*k, -.12, .064), 'plastic#3a3d44', seg=14) for k in range(4)]; [ball(.002, (.43+.008*k, -.1555, .03), 'glow#ffffff*1.2', seg=6, rows=4) for k in range(3)]
    tube([(.05, .06, .2), (.06, .1, .1), (.1, .12, .005), (.3, .15, .005)], .004, 'rubber#1c1d20', 7); tube([(-.05, .055, .22), (-.06, .09, .1), (-.1, .06, .006), (-.12, -.07, .008), (-.12, -.085, .02)], .003, 'rubber#1c1d20', 7)
    with at(.6, -.2, .0, (0, 0, 24)):
        slab(.042, .16, .012, .016, (0, 0, .002), 'plastic#26282d', b=.004); torus(.012, .003, (0, .025, .018), 'plastic#4a4e56', seg=24, seg2=7); cyl(.006, .002, (0, .025, .018), 'plastic#4a4e56', seg=16); cyl(.0045, .002, (-.012, .064, .018), 'gloss#d8302a', seg=12); [slab(.008, .005, .002, .002, (x, y, .018), 'rubber#5a5e66', n=3) for x in (-.012, 0, .012) for y in (-.012, -.026, -.04, -.054)]


@asset('home', 'desk-lamp-articulated', EL, 'light electronics study')
def _():
    c = 'enamel#c8372a'
    lathe([(0, .002), (.084, .002), (.09, 0), (.092, .004), (.09, .011), (.078, .018), (.05, .023), (.026, .029), (.02, .036), (0, .036)], m=c, seg=52); torus(.0905, .0015, (0, 0, .004), 'rubber#1c1d20', seg=48, seg2=5)
    with at(.052, -.022, .0225, (12, 12, 0)):
        lathe([(.009, 0), (.009, .003), (.0075, .004), (0, .004)], m='chrome', seg=20); lathe([(.0052, .003), (.0052, .0065), (.0042, .008), (0, .0085)], m='gloss#1c1d20', seg=16)
    lathe([(.018, 0), (.016, .012), (.013, .016), (.013, .026), (0, .026)], (0, 0, .034), 'chrome', 24)

    def knob(p, r=.012, w=.034):
        with at(*p):
            cyl(r, w, m='chrome', axis='x', seg=22, b=.0015); lathe([(r*.5, 0), (r*1.25, .001), (r*1.25, .008), (r*1.05, .01), (0, .01)], (w/2, 0, 0), 'plastic#1c1d20', 24, (0, 90, 0), flute=(12, .07)); lathe([(r*.7, 0), (r*.7, .003), (0, .004)], (-w/2, 0, 0), 'chrome', 6, (0, -90, 0), soft=20)

    def coil(a, b, r=.0062, n=26):
        a, b = np.asarray(a, float), np.asarray(b, float); A = facing(b-a); L = np.linalg.norm(b-a)
        t = np.linspace(0, 1, n*9)
        tube([a+(b-a)*(.12+.76*u)+(A[:, 0]*math.cos(u*n*TAU)+A[:, 1]*math.sin(u*n*TAU))*r for u in t], .0011, 'steel', 4, 0); [tube([a+(b-a)*u, a+(b-a)*(u+.12*s)], .001, 'steel', 4, 0) for u, s in ((0, 1), (1, -1))]

    def strut(L):
        for s in sides():
            for y in (-.007, .007):
                tube([(s*.011, y, 0), (s*.011, y, L)], .0028, 'chrome', 10, 0)
            [box(.004, .02, .012, (s*.011, 0, z-.006), c, b=.001) for z in (.02, L-.02)]
    with node('arm', 0, 0, .072, (-28, 0, 0)):
        strut(.26); knob((0, 0, 0)); knob((0, 0, .26)); [coil((s*.018, .012, .03), (s*.018, .012, .15)) for s in sides()]; [rod((s*.011, .007, z), (s*.021, .012, z), .0018, 'steel', seg=7) for s in sides() for z in (.03, .15)]
    with node('arm_upper', 0, 0.1221, 0.3016, (58, 0, 0)):
        strut(.24); knob((0, 0, .24), .01, .03); [coil((s*.018, .012, .03), (s*.018, .012, .13), n=22) for s in sides()]; [rod((s*.011, .007, z), (s*.021, .012, z), .0018, 'steel', seg=7) for s in sides() for z in (.03, .13)]
    with node('head', 0, -0.0815, 0.4287, (28, 0, 0)):
        lathe([(.0125, .062), (.02, .058), (.024, .046), (.0245, .024), (.03, .012), (.05, -.012), (.066, -.04), (.075, -.066), (.0765, -.07), (.0752, -.0705), (.0735, -.066)], m=c, seg=52, sm=2)
        lathe([(.0735, -.066), (.0645, -.04), (.0485, -.013), (.0285, .01), (0, .014)], m='gloss#f4efe2', seg=44, sm=2); torus(.0758, .0012, (0, 0, -.0705), 'chrome', seg=52, seg2=6)
        [slab(.004, .012, .0018, .003, (.0235*math.cos(a), .0235*math.sin(a), .035), INK, 'xz', rot=(0, 0, math.degrees(a)+90)) for a in np.arange(8)*TAU/8]; lathe([(.009, .058), (.009, .072), (.0072, .075), (0, .075)], m='gloss#1c1d20', seg=16)
        lathe([(.0125, .014), (.0135, .008), (.0135, -.006), (.012, -.01)], m='brass', seg=22); [torus(.0135, .0008, (0, 0, .004-.004*k), 'brass', seg=20, seg2=5) for k in range(3)]; lathe([(.0115, -.009), (.014, -.02), (.0255, -.038), (.028, -.05), (.0245, -.062), (.013, -.071), (0, -.0735)], m='glow#fff0c4*1.6', seg=28, sm=3)
        box(.008, .02, .016, (0, .03, .022), 'chrome', b=.002)
    tube([(0.0070, 0.0097, 0.0668), (0.0070, 0.0725, 0.1807), (0.0070, 0.1316, 0.3168), (0.0070, 0.0267, 0.3753), (0.0060, -0.0613, 0.4421), (0.0000, -0.1037, 0.5132), (0.0000, -0.1157, 0.4932)], .0022, 'cloth#c8c0b0', 7, 6)
    tube([(0, .086, .008), (0, .12, .004), (.05, .16, .003), (.13, .15, .003), (.15, .1, .003)], .0025, 'cloth#c8c0b0', 8)


@asset('home', 'speaker-tower-pair', EL+' tap-rhythm', 'audio music hifi electronics')
def _():
    for s in sides():
        with at(s*.28, 0, 0, (0, 0, -s*8)):
            box(.27, .33, .022, (0, 0, .022), 'gloss#17181b', b=.004)
            for x in sides():
                for y in sides():
                    lathe([(.0015, 0), (.008, .012), (.0085, .02), (.012, .021), (.012, .024), (0, .024)], (x*.118, y*.147, 0), 'brass', 18)
            # curved walnut cabinet
            n = 9; o = [(.105*q, -.14) for q in (1, -1)]
            side = [(-.105-.012*math.sin(t*math.pi), -.14+.28*t) for t in np.linspace(0, 1, n)]
            P = np.vstack([[(.105, -.14)], [(-.105, -.14)], side[1:-1], [(-.085, .14)], [(.085, .14)], [(-x, y) for x, y in side[1:-1][::-1]]])
            extr(P[::-1], .9, (0, 0, .044), 'wood#6a3f24', 'xy', b=.004, grain='z', soft=40)
            slab(.2, .885, .01, .012, (0, -.1435, .494), 'gloss#1c1d21', 'xz', b=.003, holes=[circ(r*1.02, 40, 0, z-.494) for z, r in ((.17, .078), (.365, .078), (.58, .068), (.765, .044))])

            def driver(z, r, cone, surround='rubber#17181a', plug=True):
                with at(0, -.1495, z, (90, 0, 0)):
                    lathe([(r*1.2, -.002), (r*1.2, .003), (r*1.16, .005), (r*1.03, .0045), (r*1.0, .001)], m='enamel#2b2d32', seg=52)
                    lathe([(r*1.01, .001), (r*.985, .006), (r*.93, .0095), (r*.875, .007), (r*.86, .001)], m=surround, seg=48, sm=2)
                    lathe([(r*.865, .001), (r*.6, -.004), (r*.3, -.0085), (0, -.009)], m=cone, seg=48)
                    [torus(r*k, .0007, (0, 0, h), cone, seg=44, seg2=4) for k, h in ((.75, -.001), (.6, -.0035), (.45, -.006))]
                    if plug:
                        lathe([(r*.24, -.009), (r*.23, -.004), (r*.17, .006), (r*.07, .0125), (0, .014)], m='copper', seg=30, sm=2)
                    else:
                        ball(r*.32, (0, 0, -.0085), cone, s=(1, 1, .45), seg=26, rows=9, lo=0)
                bolts([(1.1*r*math.cos(a), -.1545, z+1.1*r*math.sin(a)) for a in np.arange(6)*TAU/6+.3], .0036, 'darksteel', washer=False)
            driver(.17, .078, 'carbon#3a3d44', plug=False); driver(.365, .078, 'carbon#3a3d44', plug=False); driver(.58, .068, 'carbon#d0a030')
            with at(0, -.1495, .765, (90, 0, 0)):   # tweeter in its waveguide
                lathe([(.052, -.002), (.052, .003), (.05, .0045), (.042, .003), (.026, -.004), (.0175, -.0055)], m='enamel#2b2d32', seg=44); ball(.0165, (0, 0, -.0065), 'gold', s=(1, 1, .75), seg=26, rows=9, lo=0); torus(.0172, .0012, (0, 0, -.005), 'rubber#17181a', seg=30, seg2=6)
                [tube([(.024*math.cos(a), .024*math.sin(a), -.004), (0, 0, .006)], .0008, 'chrome', 5, 0) for a in np.arange(3)*TAU/3+.5]
            bolts([(.046*math.cos(a), -.1535, .765+.046*math.sin(a)) for a in np.arange(4)*TAU/4+.785], .003, 'darksteel', washer=False)
            slab(.05, .014, .002, .002, (0, -.1505, .872), 'copper', 'xz', b=.0005); text('AURIS', .008, (0, -.152, .868), INK, t=.0006)
            # port, terminals and lead at the back
            with at(0, .139, .24, (-90, 0, 0)):
                lathe([(.044, 0), (.042, .004), (.034, .003), (.029, -.01), (.028, -.02), (0, -.02)], m='gloss#17181b', seg=34)
            slab(.09, .06, .006, .004, (0, .1405, .12), 'gunmetal', 'xz'); [lathe([(.009, 0), (.009, .012), (.0075, .014), (0, .014)], (x, .142, .12), 'gloss'+k, 16, (-90, 0, 0), flute=(10, .06)) for x, k in ((-.02, '#c8302a'), (.02, '#1c1d20'))]
            tube([(-.02, .155, .12), (-.02, .18, .08), (-.04*s, .2, .006), (-.12*s, .24, .005)], .004, 'cloth#c8b48a', 8)


@asset('home', 'boombox-retro', EL+' tap-rhythm', 'radio cassette music electronics')
def _():
    Si, Bk = 'enamel#c4c8cc', 'plastic#212327'
    H = [circ(.088, 44, s*.195, -.03) for s in sides()]; slab(.62, .3, .018, .112, (0, .018, .16), Bk, 'xz', b=.006); slab(.624, .304, .02, .03, (0, -.052, .16), Si, 'xz', b=.004, holes=H); slab(.59, .27, .012, .006, (0, -.067, .16), Bk, 'xz', b=.002, holes=H)
    [slab(.05, .03, .008, .008, (x, y, .003), 'rubber#17181a') for x in (-.24, .24) for y in (-.04, .045)]
    for s in sides():
        with at(s*.195, -.0695, .13, (90, 0, 0)):
            lathe([(.105, -.004), (.105, .005), (.1, .009), (.093, .0095), (.09, .006), (.09, 0)], m='chrome', seg=56); lathe([(.0905, .001), (.087, .005), (.081, .0065), (.076, .003), (.074, -.002)], m='rubber#17181a', seg=48, sm=2); lathe([(.075, -.002), (.05, -.011), (.024, -.018), (0, -.018)], m='rubber#2a2b2f', seg=48); ball(.026, (0, 0, -.017), 'chrome', s=(1, 1, .55), seg=30, rows=9, lo=0)
            [torus(r, .0012, (0, 0, .0075), 'gunmetal', seg=44, seg2=4) for r in (.028, .046, .064, .082)]; [tube([(.014*math.cos(a), .014*math.sin(a), .0075), (.092*math.cos(a), .092*math.sin(a), .0075)], .0012, 'gunmetal', 5, 0) for a in np.arange(16)*TAU/16]
            [lathe([(.0045, .008), (.0045, .0105), (0, .0115)], (.0975*math.cos(a), .0975*math.sin(a), 0), 'darksteel', 6, soft=20) for a in np.arange(4)*TAU/4+.785]
        with at(s*.262, -.0705, .262, (90, 0, 0)):   # horn tweeters
            lathe([(.026, -.002), (.026, .003), (.024, .0045), (.02, .003), (.009, -.004), (0, -.002)], m='chrome', seg=32)
    # cassette deck behind a window, with the tape in view
    slab(.158, .112, .006, .008, (0, -.0735, .118), Si, 'xz', b=.002, holes=[rrect(.138, .088, .004, 3)]); box(.14, .002, .09, (0, -.0695, .073), 'plastic#15161a', b=0)
    slab(.1, .064, .004, .004, (0, -.0725, .12), 'plastic#e8e2d0', 'xz', b=.0008); slab(.088, .032, .003, .001, (0, -.0746, .129), 'paint#e0622a', 'xz', b=0); box(.088, .0012, .006, (0, -.0752, .121), 'paint#f0c040', b=0); text('MIX 84', .0085, (0, -.0752, .1335), 'paint#f4f0e4', t=.001); slab(.034, .013, .003, .0014, (0, -.0748, .1145), 'plastic#2a2c30', 'xz', b=0)
    for s in sides():
        with at(s*.021, -.0745, .1145, (90, 0, 0)):
            pipe(.0062, .0042, .003, m='gloss#f0ece0', seg=20); [box(.0016, .002, .003, (.0036*math.cos(a), .0036*math.sin(a), 0), 'gloss#f0ece0', (0, 0, math.degrees(a)+90), b=0) for a in np.arange(6)*TAU/6]
    box(.134, .0012, .084, (0, -.0775, .076), 'glass', b=0)
    # tuner dial with a lit scale, meters, sliders and knobs
    slab(.2, .056, .005, .006, (0, -.072, .262), 'chrome', 'xz', b=.0015); box(.19, .001, .046, (0, -.0755, .239), 'glow#f4dfa0*.6', b=0)
    for r, (a, b) in enumerate((('FM', 88), ('AM', 53))):
        z = .273-.02*r; text(a, .0065, (-.086, -.0762, z-.003), INK, t=.0003); [box(.0006, .0004, .0055 if k % 5 == 0 else .003, (-.072+k*.0052, -.0763, z), INK, b=0) for k in range(31)]; [text(str(b+k*(4 if r == 0 else 22)), .005, (-.072+k*.026, -.0763, z-.008), INK, t=.0003) for k in range(6)]
    box(.0012, .0012, .042, (.022, -.0772, .241), 'glow#ff3a20*1.4', b=0); box(.196, .001, .052, (0, -.0785, .236), 'glass', b=0)
    for k in range(5):
        x = -.062+k*.018; box(.002, .002, .034, (x, -.0705, .188), INK, b=0); box(.011, .009, .0055, (x, -.0745, .196+.017*(.5+.5*math.sin(k*2.1))), 'chrome', b=.0012)
    for x, r in ((.045, .0165), (.0775, .0115)):
        lathe([(r, 0), (r, .012), (r*.92, .0145), (0, .0145)], (x, -.07, .205), 'chrome', 34, (90, 0, 0), flute=(28, .025)); box(.0014, .0006, r*.7, (x, -.0848, .205+r*.15), 'paint#e0622a', b=0)
    for s in sides():
        for k in range(8):
            box(.0055, .002, .0035, (s*(.012+.0072*k), -.0705, .1805), ('glow#4aff7a*1.4' if k < 5 else 'glow#ffb020*1.4') if k < 6-(s > 0) else 'plastic#17181a', b=0)
    for i in range(6):   # piano keys
        with at(-.0625+i*.025, -.035, .31, (6 if i == 1 else 0, 0, 0)):
            box(.0225, .042, .012, m='chrome' if i else 'gloss#c8302a', b=.0025)
            q = [(-.003, -.0035), (.0035, 0), (-.003, .0035)] if i == 1 else circ(.003, 14) if i == 0 else rrect(.006, .006, .0005, 2)
            extr(q, .0004, (0, -.004, .012), INK, 'xy', b=0)
    text('THUNDER 9000', .0115, (-.0, -.0702, .2925), 'chrome', t=.002)
    for s in sides():   # handle brackets
        extr(np.vstack([[(-.02, .29), (.02, .29)], arc(.017, 0, 180, 10, 0, .392)]), .014, (s*.302, .006, 0), 'chrome', 'yz', b=.003); cyl(.011, .005, (s*.3115, .006, .392), 'gunmetal', axis='x', seg=22)
    rod((-.296, .006, .392), (.296, .006, .392), .0085, 'chrome', seg=16); loft([[(x, .006+r*1.05*math.cos(t), .392+r*math.sin(t)) for t in np.arange(16)*TAU/16] for x, r in ((-.17, .0095), (-.166, .0145), (-.08, .0165), (0, .017), (.08, .0165), (.166, .0145), (.17, .0095))], 'rubber#1c1d20', soft=70); [torus(.0168, .0012, (x, .006, .392), 'rubber#1c1d20', axis='x', seg=22, seg2=5) for x in np.linspace(-.13, .13, 14)]
    with at(.235, .062, .305):
        cyl(.007, .014, m='chrome', seg=16); [rod((.012*a*3.0, .0, .008+.11*a), (.012*(a+1)*3.0, 0, .008+.11*(a+1)), r, 'chrome', seg=10) for a, r in ((0, .0034), (1, .0026), (2, .0019))]; ball(.0042, (.108, 0, .34), 'chrome', seg=12, rows=8)


# ---- flowers
FL = WILD+' farming-sim life-sim'


def compound(P, d, L=.07, c0='#1f4a24', c1='#4f8a3a', n=5, m='leaf'):
    """Rose leaf: serrated leaflets in pairs along a midrib, with one at the tip."""
    d = unit(d)
    a = math.degrees(math.atan2(d[1], d[0]))
    P = np.asarray(P, float)
    Q = [P, P+d*L*.9+[0, 0, L*.22], P+d*L*1.9+[0, 0, L*.12]]
    stalk(Q, [.0016, .0009], '#5a7a34', '#6a8a3a', 6, 4)
    for i in range((n-1)//2):
        t = (.45+.42*i)
        q = Q[0]+(Q[2]-Q[0])*t+[0, 0, L*.15*math.sin(math.pi*min(t, 1))]
        for s in sides():
            blade_leaf(L*(.78+.12*i), L*.48, tuple(q), (0, 8, a+s*62), c0, c1, .35, .22, .42, .09, 11, .05)
    blade_leaf(L, L*.6, tuple(Q[2]), (0, 12, a), c0, c1, .4, .22, .42, .09, 13, .05)


@asset('nature', 'rose-red-single', FL, 'flower garden bloom')
def _():
    P = spline([(0, 0, 0), (.008, .002, .13), (-.004, 0, .27), (.018, 0, .41)], 8)
    stalk(P, np.linspace(.0052, .0038, len(P)), '#3a5a26', '#5f8a38', 12, 0)
    for i in range(11):
        p = P[2+2*i]; a = i*2.4
        with at(*(p+[.004*math.cos(a), .004*math.sin(a), 0]), rot=(0, 0, math.degrees(a))):
            loft([[(.0, y, z) for y, z in ((-.0018, -.005), (.0018, -.005), (.0014, .005), (-.0014, .005))], [(.0045, y, z) for y, z in ((-.001, -.004), (.001, -.004), (.0008, .001), (-.0008, .001))], [(.0098, 0, -.0042), (.0098, .0002, -.0042), (.0098, .0002, -.004), (.0098, 0, -.004)]], 'leaf#8a4a34', soft=60)
    compound(P[7], (1, -.35, .25), .062); compound(P[13], (-1, -.2, .3), .058); compound(P[19], (.35, 1, .35), .05); compound(P[4], (-.3, -1, .2), .05, n=5); compound(P[10], (.6, -.8, .35), .056); compound(P[16], (.5, .85, .4), .052); compound(P[21], (.55, -.8, .45), .040); compound(P[22], (.9, .2, .5), .036, n=3)
    with at(*P[-1], rot=(24, 10, 0)):
        lathe([(.0036, -.004), (.007, .0), (.0095, .008), (.008, .016), (0, .016)], m='leaf#5a8a3a', seg=18, sm=2)
        for i in range(5):
            with at(0, 0, .012, (0, 0, i*72+10)):
                petal(.042, .0105, 'leaf', (.006, 0, 0), (0, 28, 0), .15, -.35, .3, c0='#4a7a30', c1='#7aa84a', nu=7, nv=2)
        # petals in a golden spiral: tight and upright at the heart, rolled back at the rim
        n = 34
        for i in range(n):
            t = i/(n-1)
            tilt = 90-3*t-36*t**2.6
            L, w = .033+.021*t**.8, .022+.04*t**.75
            with at(0, 0, .012-.003*t, (0, 0, i*137.5)):
                petal(L, w, 'leaf', (.0012+.0085*t, 0, 0), (rand(-3, 3), -tilt, 0), .52-.2*t, .14-.44*t**1.7, .62, c0='#4a0610', c1='#a00f22', edge='#d8303c', ruffle=.05*t, nu=13, nv=14, base=.5, phase=i)
        for i in range(7):
            a = i*2.1+.3; r = .03+.006*(i % 3); ball(.0010+.0004*(i % 2), (r*math.cos(a), r*math.sin(a), .0515-.004*(i % 3)), 'glass#f4dfe2', seg=9, rows=6)
    # one closed bud on a side shoot
    B = spline([P[15], P[15]+[-.028, -.012, .05], P[15]+[-.042, -.02, .1]], 6); stalk(B, .0024, '#4a7a30', '#6a9a40', 9, 0)
    with at(*B[-1], rot=(8, -14, 0)):
        lathe([(.0024, -.002), (.0055, .003), (.0048, .009), (0, .01)], m='leaf#5a8a3a', seg=14)
        for i in range(9):
            with at(0, 0, .006, (0, 0, i*137.5)):
                petal(.026, .02, 'leaf', (.0008+.0003*i, 0, 0), (0, -89+i*.6, 0), .55, .06-.008*i, .55, c0='#5a0a16', c1='#a81426', edge='#c8283a', nu=9, nv=9, base=.5)
        for i in range(5):
            with at(0, 0, .007, (0, 0, i*72)):
                petal(.024, .0085, 'leaf', (.0045, 0, 0), (0, -78, 0), .3, -.12, .3, c0='#4a7a30', c1='#7aa84a', nu=5, nv=2)


@asset('nature', 'sunflower-tall', FL, 'flower garden bloom yellow')
def _():
    P = spline([(0, 0, 0), (.02, 0, .5), (-.015, 0, 1.05), (0, -.02, 1.42), (0, -.075, 1.5)], 8)
    stalk(P, np.linspace(.019, .0125, len(P)), '#5a7a34', '#8aa84a', 14, 0)
    strew(bud_(3, .5), [(P[i]+np.array([math.cos(a), math.sin(a), 0])*.0155, facing((math.cos(a), math.sin(a), .2)), (.0014, .0014, .009), '#c8d49a') for i, a in ((int(rand(1, len(P)-3)), rand(0, TAU)) for _ in range(260))])
    for i, (t, L) in enumerate(((3, .36), (5, .38), (8, .40), (10, .37), (12, .35), (15, .31), (17, .27), (20, .22), (22, .17))):
        a = i*137.5+20; p = P[t]; d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0]); q = p+d*.11+[0, 0, .055]
        stalk([p, p+d*.06+[0, 0, .045], q], [.0075, .0045], '#6a8a3a', '#8aa84a', 8, 4)
        with at(*q, rot=(0, 0, a)):
            V, F, C = [], [], []
            nu, X = 13, (-1, -.72, -.38, -.05, 0, .05, .38, .72, 1)
            for j in range(nu+1):
                u = j/nu; w = L*.43*(math.sin(math.pi*min(1, u**.62*.98+.015))**.8)*(1+.05*(1 if j % 2 else -1)*(0 < j < nu))
                for v in X:
                    k = abs(v)*w; x = L*u*(1-.12*u)-.1*L*abs(v)**2*(1-u)*(u < .25)
                    V.append((x, v*w, .3*k*(1-u*.6)-.42*L*u*u+.012*math.sin(u*14+abs(v)*5)*abs(v)-(.006 if v == 0 else 0)))
                    g = mix('#2f5a22', '#6f9a3a', .35+.35*u+.25*(.5+.5*math.cos(abs(v)*3-u*24))**6); C.append(lin('#b0c47a') if abs(v) < .02 else g)
            k = len(X); F = [f for j in range(nu) for i_ in range(k-1) for f in ((j*k+i_, (j+1)*k+i_, (j+1)*k+i_+1), (j*k+i_, (j+1)*k+i_+1, j*k+i_+1))]
            emit(V, F, 'leaf', soft=70, tint=np.array(C))
    with at(0, -.094, 1.507, (74, 0, 0)):
        lathe([(0, -.04), (.02, -.04), (.055, -.026), (.092, -.006), (.1, .008), (.092, .004), (0, .002)], m='leaf#6a8a3a', seg=36, sm=2)
        for k, (n, L, w, t, z) in enumerate(((19, .062, .03, -24, -.012), (19, .056, .028, 6, -.004))):
            whorl(n, L, w, t, .085, z, k*9.5, c0='#4a6a2a', c1='#8aac4a', nu=5, nv=2, shape=.3, curl=-.2)
        for n, L, w, t, z, s in ((22, .15, .044, 2, .004, 0), (22, .138, .042, 13, .009, 8.2), (18, .115, .038, 24, .013, 3)):
            whorl(n, L, w, t, .086, z, s, jit=5, c0='#d8860f', c1='#f6bc1c', edge='#fbd34a', cup=.22, curl=-.12, shape=.45, vein=1.2, nu=8, nv=6)
        lathe([(0, .008), (.045, .013), (.08, .024), (.094, .014), (.09, .0)], m='leaf#3a2412', seg=36, sm=2)
        it = []
        for i in range(620):
            r = .0915*math.sqrt((i+.5)/620); a = i*2.39996; h = .012+.012*math.sin(min(1, r/.082)*math.pi/2)**2
            c = '#3f2814' if r < .03 else ('#5f3a18' if r < .052 else ('#8a5a1c' if r < .072 else '#d89a24'))
            it.append(((r*math.cos(a), r*math.sin(a), h), facing((-.35*math.cos(a), -.35*math.sin(a), 1), a), (.0052, .0052, .008+.004*(r > .06)), lin(c)*rand(.8, 1.15)))
        strew(bud_(4), it, soft=30)
    # a bee at work
    with at(.035, -.128, 1.53, (62, 0, 30), .8):
        ball(.007, (-.008, 0, .009), 'leaf#d8981c', s=(1.6, 1, 1), seg=14, rows=9); [torus(.0068, .0014, (x, 0, .009), 'leaf#2a1a0c', axis='x', seg=14, seg2=5) for x in (-.011, -.006)]; ball(.0062, (.004, 0, .0095), 'leaf#8a5a20', seg=12, rows=8); ball(.0045, (.0115, 0, .0088), 'leaf#2a1a0c', seg=10, rows=7); [sheet(lambda u, v: (.002-.018*u, s*(.003+.009*u+.007*(v-.5)*math.sin(math.pi*min(1, u+.1))*2), .0155+.003*u), 5, 2, 'glass', .0003) for s in sides()]


@asset('nature', 'tulips-cluster', FL, 'flower garden bloom spring')
def _():
    T = (('#8a0f16', '#d8302a', '#f0603a'), ('#c87a10', '#f4c02e', '#fbe07a'), ('#b03a68', '#ee86ac', '#fbd0dc'), ('#4a1f7a', '#8a4ac0', '#b88ae0'), ('#d8dcb0', '#f6f2ea', '#ffffff'), ('#c04a10', '#f07e2c', '#f8c050'), ('#8a0f16', '#e0382e', '#fbe07a'))
    for i, c in enumerate(T):
        a, r = i*2.4, .03+.026*i
        x, y, h, b = r*math.cos(a), r*math.sin(a), rand(.29, .39), rand(.01, .035)
        P = spline([(x, y, 0), (x+b*.25*math.cos(a), y+b*.25*math.sin(a), h*.5), (x+b*math.cos(a), y+b*math.sin(a), h)], 7)
        stalk(P, np.linspace(.0062, .005, len(P)), '#5f8a4a', '#a0bc78', 11, 0)
        op = (0, 7, 0, 4, 11, 0, 3)[i]
        with at(*P[-1], rot=(-b*400*math.sin(a), b*400*math.cos(a), rand(0, 90)), s=(1, 1.06, .95, 1, 1.05, 1, .96)[i]):
            c0, c1, c2 = (lin(q) for q in c)
            for k in range(6):   # three inner and three outer petals round one egg-shaped cup
                q, nu, nv, V, C = k % 2, 14, 10, [], []
                ph = rand(0, 9)
                for j in range(nu+1):
                    u = j/nu
                    r = np.interp(u, [0, .08, .22, .42, .62, .82, 1], [.004, .013, .0235, .0285, .0275, .0235+op*.0008, .0185+op*.0021])
                    hw = math.radians(66)*max(1e-3, math.sin(math.pi*(.20+.80*u))**.72 if u > .375 else math.sin(math.pi*(.20+.80*u))**.45)
                    for i_ in range(nv+1):
                        v = 2*i_/nv-1
                        a_ = math.radians(k*60)+hw*v*(1 if u > .1 else .8)
                        rr = r+(.0022 if q else 0)+.0016*abs(v)**3*u*(1 if q else -.2)-.0011*math.exp(-(v/.12)**2)*math.sin(math.pi*u)+.0008*math.sin(u*9+ph)*v
                        V.append((rr*math.cos(a_), rr*math.sin(a_), .074*(1-(1-u)**1.25*.98)-.003*v*v*u+.001*q))
                        m_ = c0+(c1-c0)*min(1, u*2.2)
                        w_ = np.clip((abs(v)-.55)/.45, 0, 1)*.55*u+max(0, u-.86)*2.2
                        C.append(np.clip((m_+(c2-m_)*min(.9, w_))*(.94+.08*math.cos(v*22+ph)*(1-u*.5)), 0, 1))
                n_ = nv+1
                sheet_ = [f for j in range(nu) for i_ in range(nv) for f in ((j*n_+i_, (j+1)*n_+i_+1, (j+1)*n_+i_), (j*n_+i_, j*n_+i_+1, (j+1)*n_+i_+1))]
                emit(V, sheet_, 'leaf', soft=80, tint=np.array(C))
            ball(.008, (0, 0, .002), 'leaf#a0bc78', seg=10, rows=6)
            lathe([(.0045, 0), (.004, .022), (.007, .026), (.004, .03), (0, .03)], (0, 0, .004), 'leaf#c8d08a', 9, flute=(3, .2))
            for k in range(6):
                t = k*TAU/6+.5; tube([(.003*math.cos(t), .003*math.sin(t), .004), (.011*math.cos(t), .011*math.sin(t), .022)], .0009, 'leaf#e8e0a0', 4, 0); ball(.0026, (.0115*math.cos(t), .0115*math.sin(t), .026), 'leaf#2a1a2a', s=(1, 1, 2), seg=6, rows=5)
        for k in range(3):
            g = a*57+k*125; L = rand(.21, .3); w = rand(.036, .05)
            with at(x, y, 0, (0, 0, g)):
                V, C, nu = [], [], 13
                for j in range(nu+1):
                    u = j/nu; th = math.radians(84-66*u**1.7-8*k); W = w*math.sin(math.pi*min(1, .22+u*.78))**.75/2+.0003
                    if j == 0:
                        px, pz = .005, 0
                    else:
                        px += L/nu*math.cos(th); pz += L/nu*math.sin(th)
                    for v in (-1, -.5, 0, .5, 1):
                        cp = abs(v)**1.5*W*(.95-.6*u)
                        V.append((px-math.sin(th)*cp, v*W+.004*math.sin(u*9+k)*v*v, pz+math.cos(th)*cp)); C.append(mix('#4a7a50', '#8ab488', .2+.6*u+.15*(abs(v) == .5))*(1 if v else .88))
                emit(V, [f for j in range(nu) for i_ in range(4) for f in ((j*5+i_, (j+1)*5+i_, (j+1)*5+i_+1), (j*5+i_, (j+1)*5+i_+1, j*5+i_+1))], 'leaf', soft=80, tint=np.array(C))
    bed(.225, .020, ('#3f2b1c', '#6f5236'), clods=190)
    for i in range(12):
        a = i*2.4; rock(rand(.01, .022), rand(.01, .02), .01, (.2*math.sqrt(rand())*math.cos(a), .2*math.sqrt(rand())*math.sin(a), .008), 'stone#8a7a68', sub=1)
    grass(70, .2, .05, .004, (0, 0, .008), ('#4a7a2a', '#9ac05a'), clump=5)


@asset('nature', 'daisy-patch', FL, 'flower meadow bloom white')
def _():
    bed(.225, .014, lambda X, Y: lawn(X*8, Y*8, 2, '#3f5a24', '#6a8a38', '#6b5a36'), 'moss', .002, clods=70, size=.008)
    for i in range(15):
        a, r = i*2.4, .05*math.sqrt(i)
        x, y, h = r*math.cos(a), r*math.sin(a), rand(.15, .27)
        l = np.array([rand(-.02, .02)+x*.18, rand(-.02, .02)+y*.18, 0]); P = [(x, y, 0), np.array([x, y, h*.55])+l*.3, np.array([x, y, h])+l]
        stalk(P, [.0022, .0017], '#4a7230', '#7a9a4a', 7, 5)
        shut = i in (6, 11)
        with at(*P[-1], rot=(24+rand(-10, 10), rand(-14, 14), rand(0, 90)), s=rand(.85, 1.08)):
            lathe([(.0018, -.004), (.006, -.0025), (.0095, .001), (.008, .003), (0, .003)], m='leaf#5a8238', seg=14)
            if shut:
                whorl(16, .026, .0072, 74, .006, .001, c0='#f0e4e4', c1='#f8d4da', edge='#e88a9c', nu=5, nv=2, cup=.4, curl=.2); continue
            whorl(21, .034, .0086, 6, .0075, .001, 0, c0='#e8ecd8', c1='#fbfaf6', nu=6, nv=4, cup=.18, curl=-.12, shape=.72, vein=.8); whorl(17, .031, .008, 15, .007, .0025, 8, c0='#e8ecd8', c1='#ffffff', nu=6, nv=4, cup=.18, curl=-.1, shape=.72, vein=.8)
            ball(.0088, (0, 0, .001), 'leaf#d8961c', s=(1, 1, .55), seg=18, rows=8, lo=0)
            strew(bud_(4), [((.0088*math.sqrt(k/90)*math.cos(k*2.4), .0088*math.sqrt(k/90)*math.sin(k*2.4), .001+.0046*math.sqrt(1-.92*k/90)), facing((.5*math.cos(k*2.4)*math.sqrt(k/90), .5*math.sin(k*2.4)*math.sqrt(k/90), 1)), (.0014, .0014, .0018), '#f6c62c' if k > 25 else '#d8a820') for k in range(90)], soft=30)
        for k in range(4):
            blade_leaf(rand(.05, .075), .017, (x, y, .006), (0, -28, k*90+a*50), '#3a6226', '#6f9a3c', .5, .2, .68, .1, 9)
    grass(380, .232, .13, .0038, (0, 0, .004), ('#3f6a26', '#a0c05a'), clump=6)
    it = []
    for i in range(26):   # clover between the stems
        a, r = i*2.4, .21*math.sqrt(i/26); c = np.array([r*math.cos(a), r*math.sin(a), rand(.02, .045)])
        it += [(c+np.array([math.cos(t), math.sin(t), 0])*.0055, None, (.0062, .0062, .004), pick('#4f8a34', '#6aa044')) for t in (0, 2.09, 4.19)]
    strew(([(math.cos(j*TAU/7), math.sin(j*TAU/7), .25) for j in range(7)]+[(0, 0, 0)], [(j, (j+1) % 7, 7) for j in range(7)]), it)


@asset('nature', 'lavender-bush', FL, 'flower herb garden purple')
def _():
    bed(.2, .022, ('#5a4a38', '#8a765c'), clods=170, seed=5)
    grass(420, .1, .27, .0055, (0, 0, .01), ('#5f7a60', '#b4c8a4'), clump=8, lean=.75, dry=.03)
    B, L, st = [], [], []
    for i in range(62):
        a, k = i*2.39996, math.sqrt((i+.5)/62)
        d = np.array([math.cos(a), math.sin(a), 0]); b = d*.05*k+[0, 0, .015]
        e = d*(.03+.24*k)+[rand(-.015, .015), rand(-.015, .015), .52-.13*k*k+rand(-.04, .04)]
        m = (b+e)/2+[0, 0, .035]-d*.02
        P = spline([b, m, e], 6); st.append(P)
        u = unit(P[-1]-P[-2]); n = 8
        for j in range(n):
            q = P[-1]-u*(.055-.0095*j) if j else P[-1]-u*.085
            A = facing(u, j*.7)
            for f in range(6 if j < n-1 else 4):
                t = f*TAU/(6 if j < n-1 else 4); o = A[:, 0]*math.cos(t)+A[:, 1]*math.sin(t); r = .0052*(1-.07*j)
                B.append((q+o*r*.4, facing(o+u*.75, f), (.0062*(1-.05*j), .0062*(1-.05*j), .0115*(1-.05*j)), pick('#6a4ab0', '#7a5ac4', '#5a3f9a')))
                if (f+j) % 2:
                    B.append((q+o*r*1.7+u*.004, facing(o+u*.5, f), (.0048, .0048, .004), pick('#a890e4', '#b8a4ee', '#9478d8')))
        for j in range(4):
            q = P[3+j*2]; o = facing(u, j*1.57); [L.append((q, facing(s*o[:, 0]+u*.9, 0), (.005, .0018, .04), pick('#8aa088', '#a4b89c'))) for s in sides()]
    strew(bud_(4), B, soft=35); strew(bud_(4), L, soft=40)
    for P in st:
        tube(P, [.0017, .0012], 'leaf#8a9f78', 4, 0)
    for i in range(9):
        a = i*.7; rock(rand(.02, .04), rand(.02, .035), rand(.012, .022), (.175*math.cos(a), .175*math.sin(a), 0), 'stone#a89c8a', sub=2)
    with at(.17, -.11, .46, (20, -25, 40), 1.1):   # butterfly
        lathe([(0, -.012), (.0016, -.008), (.002, 0), (.0015, .007), (0, .01)], m='leaf#2a2018', seg=8, axis='x')
        for s in sides():
            for L_, w, a, c in ((.03, .026, 38, '#f0a030'), (.023, .022, 118, '#e88a28')):
                petal(L_, w, 'leaf', (0, 0, .001), (0, -34, s*a), .1, .0, .72, c0='#5a2a10', c1=c, edge='#241408', nu=6, nv=6, vein=1)


@asset('nature', 'orchid-potted', FL+' virtual-pet', 'flower houseplant pink')
def _():
    lathe([(0, .004), (.038, .004), (.04, 0), (.047, 0), (.052, .02), (.061, .075), (.064, .088), (.0665, .09), (.067, .099), (.064, .101), (.059, .099), (.056, .075), (0, .075)], m='ceramic#1f6a72', seg=44, sm=0, soft=40); torus(.0585, .0016, (0, 0, .06), 'gold', seg=48, seg2=7); lathe([(0, 0), (.07, 0), (.082, .009), (.083, .013), (.079, .013), (.068, .005), (0, .005)], (0, 0, -.004), 'ceramic#1f6a72', 44)
    for i in range(44):   # bark chips and moss
        a, r = i*2.4, .052*math.sqrt(i/44); rock(rand(.012, .02), rand(.008, .013), rand(.006, .01), (r*math.cos(a), r*math.sin(a), .078+.006*(1-r/.052)), 'wood'+pick('#6a4630', '#8a5f3e', '#543624'), (rand(-30, 30), rand(-30, 30), rand(0, 180)), sub=1)
    for i in range(5):   # silver air roots
        a = i*1.3+.4; tube([(.01*math.cos(a), .01*math.sin(a), .09), (.045*math.cos(a), .045*math.sin(a), .1), (.071*math.cos(a+.2), .071*math.sin(a+.2), .098), (.079*math.cos(a+.35), .079*math.sin(a+.35), .06-.012*i)], [.0032, .0032, .003, .0018], 'leaf#a8b8a0', 7, 6)
    for i in range(6):
        a = i*180+(i//2)*38+12; L = (.21, .2, .18, .17, .12, .11)[i]; V, C, nu = [], [], 13
        with at(0, 0, .085, (0, 0, a)):
            for t in (0, 1):
                for j in range(nu+1):
                    u = j/nu; w = .062*math.sin(math.pi*min(1, .16+u*.84))**.55/2+.0004
                    x, z = L*(u-.12*u*u), L*(.62*u-.85*u*u)*(1 if i < 4 else 1.7)
                    for v in (-1, -.6, 0, .6, 1):
                        V.append((x, v*w, z+abs(v)*w*.38*(1-.5*u)-(.0035 if v == 0 else 0)-t*.0026*(1-abs(v)**3))); C.append(mix('#1f4f24', '#4f8a44', .25+.5*u+.2*(v != 0))*(1 if not t else .8))
            n = (nu+1)*5; F = [f for j in range(nu) for k in range(4) for f in ((j*5+k, (j+1)*5+k, (j+1)*5+k+1), (j*5+k, (j+1)*5+k+1, j*5+k+1))]
            emit(V, F+[(n+a_, n+c, n+b) for a_, b, c in F], 'gloss', soft=80, tint=np.array(C))
    P = spline([(.004, 0, .09), (.022, 0, .24), (.032, 0, .39), (.08, -.004, .5), (.17, -.01, .53), (.27, -.02, .47), (.32, -.024, .41)], 9)
    stalk(P, np.linspace(.0034, .0016, len(P)), '#4a6a34', '#7a6a3a', 9, 0); rod((.012, .008, .08), (.036, .008, .44), .0021, 'wood#b0885a', seg=8)
    for z in (.2, .36):
        x = np.interp(z, P[:20, 2], P[:20, 0]); torus(.0062, .0014, (x, .004, z), 'gloss#e88ab0', seg=14, seg2=6)
    [lathe([(.0036, 0), (.0046, .004), (.003, .009)], tuple(P[k]), 'leaf#8a9a5a', 9) for k in (4, 9, 14)]
    for i in range(8):
        p = P[21+int(i*3.9)]; s = 1-.055*i
        if i > 5:
            ball(.0115*s*(1.25-.12*(i-5)), tuple(p+[0, -.006, -.014]), 'leaf#d898b0', s=(.85, .8, 1.15), seg=14, rows=9); tube([p, p+[0, -.004, -.008]], .0014, 'leaf#8a8a4a', 5, 0); continue
        q = p+[0, -.022, -.024+.012*(i % 2)]; tube([p, p+[0, -.012, -.004], q+[0, .008, .002]], .0016, 'leaf#a88a6a', 6, 4)
        with at(*q, rot=(80+rand(-7, 7), rand(-8, 8), (i % 2)*30-15), s=s):
            for a, L, w in ((90, .038, .023), (214, .037, .022), (326, .037, .022)):
                with at(rot=(0, 0, a)):
                    petal(L, w, 'leaf', (.002, 0, 0), (0, -7, 0), .12, .05, .5, c0='#e07aa8', c1='#f8dce8', nu=8, nv=6, vein=1.1, base=.35)
            for a in (12, 168):
                with at(0, 0, .0022, (0, 0, a)):
                    petal(.043, .052, 'leaf', (.002, 0, 0), (0, -9, 0), .1, .04, .6, c0='#e878a8', c1='#fbe2ec', edge='#fdf2f6', nu=9, nv=8, vein=1.2, base=.3, ruffle=.03)
            with at(0, -.003, .003):   # lip with raised side lobes, and the column above it
                with at(rot=(0, 0, -90)):
                    petal(.024, .02, 'leaf', (.004, 0, 0), (0, -28, 0), .4, .35, .55, c0='#f0b838', c1='#b01a5a', edge='#8a0f48', nu=8, nv=6, base=.5, vein=1)
                for t in sides():
                    with at(t*.003, 0, .001, (0, 0, -90+t*52)):
                        petal(.015, .012, 'leaf', (0, 0, 0), (0, -62, 0), .5, -.1, .6, c0='#f4d070', c1='#c02a6a', nu=5, nv=4, base=.6, vein=1.2)
                tube([(0, .002, .001), (0, 0, .009), (0, -.004, .013)], [.0036, .0044, .0034], 'leaf#f6d8e4', 10, 4); ball(.0026, (0, -.0055, .0125), 'leaf#e8c040', seg=9, rows=6); ball(.004, (0, -.004, .004), 'leaf#e8b030', s=(1, .8, .7), seg=9, rows=6)


@asset('nature', 'water-lily-pond', FL+' fishing', 'flower lotus pad water')
def _():
    N = 48
    edge = lambda a: .62*(1+.05*math.sin(a*3+.4)+.03*math.sin(a*5))  # noqa: E731
    A = np.arange(N)*TAU/N
    loft([[(edge(a)*k*math.cos(a), edge(a)*k*math.sin(a), z) for a in A] for z, k in ((0, .97), (.028, .95), (.03, .9), (.012, .8), (.006, .4))], 'stone#4a4436', soft=60)
    terrain(lambda X, Y: (.0+.0018*np.sin(np.hypot(X-.28, Y+.3)*70)*np.exp(-np.hypot(X-.28, Y+.3)*7), mix('#1c4a4a', '#4f8f88', np.clip(.5+.5*smooth(np.c_[X, Y, X*0], 4, 3)-.2, 0, 1))), .605, 20, (0, 0, .03), 'liquid', False, 0, 85)
    for i in range(34):   # stones round the bank
        a = i*TAU/34+rand(-.05, .05); r = edge(a)*rand(.96, 1.04); s = rand(.06, .11)
        rock(s*1.2, s*.9, s*.75, (r*math.cos(a), r*math.sin(a), 0), 'stone'+pick('#8a857a', '#9d968a', '#747066'), sub=2)
    [moss(.05, (edge(a)*math.cos(a), edge(a)*math.sin(a), .08), (1, .8, .3)) for a in (.6, 2.3, 3.6, 5.2)]

    def pad(x, y, r, a, c0, c1, lift=.0):
        n, m = 40, 5
        V, C = [], []
        for j in range(m+1):
            k = j/m
            for i in range(n+1):
                t = math.radians(11+338*i/n)
                w = r*k*(1+.02*math.sin(t*7))
                z = .0045+(.011*max(0, k-.86)/.14 if k > .86 else 0)+.0012*math.sin(t*9)*k+lift*k*math.cos(t)
                V.append((w*math.cos(t), w*math.sin(t), z)); v = (.5+.5*math.cos((338*i/n)*TAU/360*17/.94))**8
                C.append(mix(c0, c1, .25+.45*k)*(1-.0*v)+.09*v*(1-k*.5) if k < .97 else lin('#8a4a3a'))
        F = [f for j in range(m) for i in range(n) for f in ((j*(n+1)+i, (j+1)*(n+1)+i, (j+1)*(n+1)+i+1), (j*(n+1)+i, (j+1)*(n+1)+i+1, j*(n+1)+i+1))]
        emit(V, F, 'leaf', (x, y, .031), (0, 0, a), soft=70, tint=np.clip(np.array(C), 0, 1))
    for i, (x, y, r, a) in enumerate(((0, .06, .19, 20), (-.33, -.08, .145, 200), (.33, -.14, .165, 100), (.25, .3, .125, 300), (-.2, .34, .13, 60), (.02, -.37, .12, 150), (-.42, .17, .08, 10), (.13, -.2, .07, 250), (-.17, -.33, .06, 90), (.44, .12, .075, 180))):
        pad(x, y, r, a, *(('#2a5a30', '#6fa04a'), ('#33663a', '#86ac50'), ('#2f5f34', '#5f9450'))[i % 3])

    def lily(x, y, k, c, op=0):
        with at(x, y, .04, (rand(-6, 6), rand(-6, 6), rand(0, 90)), k):
            whorl(5, .1, .036, 14-op, .012, -.004, 10, c0='#5a7a44', c1='#8a9a5a', edge='#c88a90', nu=7, nv=4, cup=.35, curl=.25)
            for n, L, w, t, z, s in ((10, .115, .042, 20, 0, 0), (10, .108, .04, 36, .003, 18), (9, .094, .036, 52, .006, 5), (7, .075, .03, 68, .009, 25)):
                whorl(n, L, w, t-op, .014, z, s, jit=4, c0=c[0], c1=c[1], edge=c[2], nu=9, nv=6, cup=.42, curl=.22, shape=.52, vein=.7)
            for i in range(46):
                a = i*2.4; r = .018*math.sqrt((i+4)/50); tube([(r*.5*math.cos(a), r*.5*math.sin(a), .008), (r*1.0*math.cos(a), r*math.sin(a), .026), (r*.75*math.cos(a), r*.75*math.sin(a), .038)], [.0014, .0009], 'leaf'+pick('#f4b01c', '#f8cc3a'), 3, 0)
            ball(.009, (0, 0, .012), 'leaf#e8a018', seg=12, rows=7)
    lily(.02, .06, 1, ('#d8508a', '#f4a4c4', '#fbdce8')); lily(-.33, -.07, .74, ('#f0dca0', '#fbf6ee', '#ffffff')); lily(.27, .3, .62, ('#c03a6a', '#e87aa4', '#f8c4d8'), 4)
    tube([(.2, -.42, .02), (.2, -.41, .08), (.21, -.4, .12)], .005, 'leaf#6a7a44', 7, 4)
    with at(.21, -.4, .118, (6, 8, 0)):
        [whorl(5, .062, .03, 84-k*4, .003+.002*k, .0, k*36, c0='#6a8a4a' if k else '#d8508a', c1='#a8a45a' if k else '#f0a0c0', nu=6, nv=4, cup=.5, curl=.08) for k in range(2)]
    for x, y in ((-.5, .32), (.5, .3), (-.54, -.26)):
        grass(26, .035, .3, .009, (x, y, .02), ('#3f6a30', '#98b45a'), clump=6, lean=.3)
        for k in range(3):
            h = rand(.3, .4); q = np.array([x+rand(-.03, .03), y+rand(-.03, .03), .02]); rod(tuple(q), tuple(q+[.01, 0, h]), .003, 'leaf#7a8a44', seg=5); lathe([(0, 0), (.009, .003), (.011, .01), (.011, .06), (.008, .066), (0, .068)], tuple(q+[.008, 0, h*.78]), 'leaf#5f3a20', 10)
    with at(-.02, -.36, .135, (0, -8, 60)):   # dragonfly
        tube([(-.05, 0, .004), (-.02, 0, .002), (0, 0, 0)], [.0016, .002, .0026], 'gloss#1f6a8a', 7, 3); ball(.0058, (.006, 0, .001), 'gloss#2a8aa0', s=(1.4, 1, 1), seg=10, rows=7); ball(.0052, (.0165, 0, .001), 'gloss#3aa88a', s=(.8, 1.2, 1), seg=10, rows=7)
        for s in sides():
            for x, a in ((.008, 78), (.002, 104)):
                petal(.045, .011, 'glass', (x, s*.002, .004), (0, -6, s*a), .02, .02, .7, c0='#ffffff', c1='#ffffff', nu=5, nv=2)


@asset('nature', 'poppy-field-patch', FL, 'flower meadow bloom red')
def _():
    bed(.25, .016, lambda X, Y: lawn(X*7, Y*7, 2, '#4a5a28', '#7a8a3c', '#7a6238'), 'moss', .002, clods=70, size=.008, seed=7)
    for i in range(15):
        a, r = i*2.4, .062*math.sqrt(i)
        x, y, h = r*math.cos(a), r*math.sin(a), rand(.29, .48)
        l = np.array([rand(-.03, .03)+x*.15, rand(-.03, .03)+y*.15, 0])
        kind = 'bud' if i in (4, 9, 13) else ('pod' if i in (7, 12) else 'open')
        P = [(x, y, 0), np.array([x, y, h*.5])-l*.3, np.array([x, y, h])+l]
        if kind == 'bud':
            P += [P[-1]+np.array([.014, 0, .012]), P[-1]+np.array([.026, 0, -.004])]
        P = spline(P, 6); stalk(P, np.linspace(.0024, .0017, len(P)), '#5a7a34', '#8a9a4a', 7, 0)
        strew(bud_(3), [(P[int(rand(1, len(P)-1))], facing((math.cos(t), math.sin(t), .3)), (.0006, .0006, .0065), '#a8a878') for t in (rand(0, TAU) for _ in range(22))])
        with at(*P[-1], rot=(24+rand(-14, 14), rand(-16, 16), rand(0, 90)) if kind != 'bud' else (0, 158, 0), s=rand(.88, 1.1)):
            if kind == 'open':
                op = rand(16, 40)
                for k in range(4):
                    q = k % 2
                    with at(0, 0, .001*q, (0, 0, k*90+rand(-6, 6))):
                        petal(.052, .078-.006*q, 'leaf', (.0015, 0, 0), (0, -op-6*q, 0), .34, -.12, .66, c0='#2a0a0c', c1='#d8261a', edge='#f04a2c', ruffle=.16, nu=9, nv=12, base=.35, phase=k*2.+i, vein=1.0)
                lathe([(.0025, 0), (.007, .004), (.008, .01), (.0065, .014), (.0085, .0155), (.007, .0175), (0, .018)], m='leaf#5a6a3a', seg=16, flute=(8, .06))
                for k in range(26):
                    t = k*2.4; r_ = .013+.005*(k % 3)/2; tube([(.003*math.cos(t), .003*math.sin(t), .002), (r_*math.cos(t), r_*math.sin(t), .013+.003*(k % 2))], .0005, 'leaf#2a1620', 3, 0); ball(.0019, (r_*math.cos(t), r_*math.sin(t), .0145+.003*(k % 2)), 'leaf#1f1420', s=(1, 1, 1.4), seg=5, rows=4)
            elif kind == 'pod':
                lathe([(.002, 0), (.0045, .002), (.0095, .012), (.0098, .02), (.007, .027), (.0115, .0285), (.0118, .031), (.004, .033), (0, .033)], m='leaf#9aa468', seg=20, flute=(10, .05)); [rod((0, 0, .0332), (.0105*math.cos(t), .0105*math.sin(t), .0315), .0006, 'leaf#6a5a3a', seg=3) for t in np.arange(10)*TAU/10]
            else:
                lathe([(.0018, 0), (.0062, .004), (.0088, .013), (.0072, .022), (.0025, .027), (0, .0275)], m='leaf#6a8a40', seg=14, sm=2); [petal(.02, .009, 'leaf', (.006, 0, .006), (0, -86, q), .4, .1, c0='#c81f18', c1='#e84028', nu=4, nv=3) for q in (10,)]
                strew(bud_(3), [((.0085*math.cos(t)*math.sin(f), .0085*math.sin(t)*math.sin(f), .013-.012*math.cos(f)), facing((math.cos(t), math.sin(t), 0)), (.0006, .0006, .005), '#c0c08a') for t, f in ((rand(0, TAU), rand(.4, 2.6)) for _ in range(40))])
        for k in range(2):   # feathery leaves
            g = math.radians(k*170+a*60); d = np.array([math.cos(g), math.sin(g), 0]); L = rand(.1, .15); o = np.array([x, y, .005]); Q = spline([o, o+d*L*.5+[0, 0, L*.55], o+d*L+[0, 0, L*.5]], 5); stalk(Q, [.0013, .0005], '#5a7a34', '#7a9a44', 4, 0)
            for j in range(2, len(Q), 1):
                for s in sides():
                    leaf(L*.3*(1-.05*j), L*.075, tuple(Q[j]), 'leaf#6a8e3e', (0, -12, math.degrees(g)+s*46), droop=.3, n=3)
    grass(400, .262, .23, .004, (0, 0, .004), ('#4a6a2a', '#bcc468'), clump=6, dry=.25)
    for i in range(3):   # ears of wild barley
        a = i*2.1+.8; b = np.array([.19*math.cos(a), .19*math.sin(a), 0]); e = b*1.1+[0, 0, .4]; rod(tuple(b), tuple(e), .0014, 'leaf#c8b060', seg=4)
        strew(bud_(4), [(e+[0, 0, .007*j], facing((math.cos(j*1.57), math.sin(j*1.57), 1.6)), (.006, .006, .013), '#d8bc64') for j in range(9)]); strew(bud_(3), [(e+[0, 0, .007*j], facing((math.cos(j*1.57), math.sin(j*1.57), 4)), (.0006, .0006, .06), '#e0cc84') for j in range(9)])


@asset('nature', 'hydrangea-bush-blue', FL, 'flower shrub garden')
def _():
    S.budget = 34000
    H = ((0, 0, .53, .115), (.23, .06, .42, .1), (-.21, .12, .45, .105), (.09, -.24, .4, .11), (-.17, -.17, .38, .095), (.06, .26, .4, .1), (.29, -.13, .29, .08), (-.32, -.03, .3, .085), (-.08, -.32, .24, .075))
    for x, y, z, r in H:
        stalk([(x*.18, y*.18, 0), (x*.55, y*.55, z*.5), (x, y, z)], [.0085, .005], '#6a5a3a', '#7a9a4a', 8, 4)
    for i in range(62):
        a, k = i*2.39996, math.sqrt((i+.5)/62)
        z = .1+.33*(1-k*k)+rand(-.03, .05); d = np.array([math.cos(a), math.sin(a)])
        blade_leaf(rand(.13, .18), rand(.085, .11), (*(d*.23*k), z), (rand(-14, 14), rand(-22, 14), math.degrees(a)+rand(-25, 25)), '#245226', '#6a9c44', .55, .22, .45, .08, 11, .04, veins=6)
    it, ey = [], []
    pal = ('#5a84dc', '#7a9eea', '#96b4f2', '#8a86e0', '#a89cec')
    for x, y, z, r in H:
        ball(r*.8, (x, y, z), 'leaf#3f5a9a', seg=16, rows=11); n = int(140*(r/.115)**1.6); c = np.array([x, y, z]); h0 = int(rand(0, 3))
        for i in range(n):
            q = 1-1.72*(i+.5)/n; a = i*2.39996; o = np.array([math.sqrt(1-q*q)*math.cos(a), math.sqrt(1-q*q)*math.sin(a), q])
            p = c+o*r*rand(.93, 1.05); A = facing(o+S.rng.normal(0, .16, 3), rand(0, 1.5)); col = lin(pal[(h0+int(rand(0, 3))) % 5]); col = col*(1-.25*(q < -.2)) if rand() > .06 else lin('#d8e0b8')
            it.append((p, A, .0172*rand(.88, 1.1), col)); ey.append((p+A[:, 2]*.0025, A, (.0036, .0036, .003), '#f0ecc8'))
    V, F = [(0, 0, .06)], []
    for i in range(4):   # four broad overlapping petals to each floret
        a = i*TAU/4; f = lambda r_, t, z: (r_*math.cos(a+t), r_*math.sin(a+t), z)  # noqa: E731
        k = len(V); V += [f(.72, -.68, .1), f(1.12, -.3, .22), f(1.12, .3, .26), f(.72, .68, .16)]; F += [(0, k, k+1), (0, k+1, k+2), (0, k+2, k+3)]
    strew((V, F), it, soft=70); strew(bud_(4), ey, soft=30)
    bed(.24, .024, ('#3f2c1c', '#6a4e34'), clods=190, seed=9)
    for i in range(16):
        a = i*2.4; r = .23*math.sqrt(rand(.3, 1)); petal(.016, .014, 'leaf', (r*math.cos(a), r*math.sin(a), .01), (0, -6, a*50), .2, .1, c0='#7a9eea', c1='#b8c8f4', nu=3, nv=2)


@asset('nature', 'venus-flytrap-giant', FL+' monster-collector survivors-like', 'carnivorous plant enemy')
def _():
    S.budget = 36000
    bed(.34, .078, ('#33281a', '#5f6a34'), amp=.008, freq=16, clods=170, size=.02, seed=11)
    for i in range(12):
        a = i*2.4; rock(rand(.04, .09), rand(.035, .08), rand(.03, .06), (.29*math.cos(a), .29*math.sin(a), .0), 'stone#6f6a5c', sub=2)
    # winged leaf stalks lying round the root
    for i in range(9):
        a = i*40+rand(-9, 9); L = rand(.34, .46)
        blade_leaf(L, .14, (0, 0, .055), (rand(-10, 10), -30+rand(-7, 7), a), '#2f5a24', '#86ac44', .75, .35, .72, .07, 13, .06, veins=6)
        [tube([(.05*math.cos(math.radians(a+q)), .05*math.sin(math.radians(a+q)), .06), (.17*math.cos(math.radians(a+q)), .17*math.sin(math.radians(a+q)), .1), (.25*math.cos(math.radians(a+q*1.4)), .25*math.sin(math.radians(a+q*1.4)), .03)], [.009, .006, .0015], 'leaf#6a4a34', 6, 4) for q in (20,)] if i % 2 else None

    def trap(r, op):
        """Two hinged lobes opening along +X, each with a glossy red mouth, hairs and curved teeth."""
        nu, nv = 18, 8
        for s in sides():
            with at(rot=(0, -s*op/2-8, 0)):
                def P(u, v, off=0.):
                    f = math.pi*(u-.5)*.97
                    x, y = r*1.85*v*math.cos(f)**.8, r*1.02*(math.sin(f)*(.42+.58*v))
                    k = math.sin(math.pi*min(1, v*.92+.04))
                    return np.array([x, y, s*(r*.42*k*(math.cos(f)**.5*.8+.2)+off)])
                for o, m, c0, c1, c2 in ((r*.05, 'leaf', '#4f8030', '#9cc04a', '#c8403a'), (0, 'gloss', '#6a0c1c', '#d8283c', '#f0a060')):
                    V, C = [], []
                    for i in range(nu+1):
                        for j in range(nv+1):
                            u, v = i/nu, j/nv; V.append(P(u, v, o*(1-v**6))); e = max(0, v-.72)/.28; b = mix(c0, c1, v*.85+.1*math.sin(u*40)*v); C.append(b*(1-e)+lin(c2)*e*.9+b*e*.1)
                    F = [f for i in range(nu) for j in range(nv) for f in ((i*(nv+1)+j, (i+1)*(nv+1)+j, (i+1)*(nv+1)+j+1), (i*(nv+1)+j, (i+1)*(nv+1)+j+1, i*(nv+1)+j+1))]
                    if (s > 0) == (m == 'leaf'):
                        F = [(a, c, b) for a, b, c in F]
                    emit(V, F[::1], m+'#ffffff', soft=80, tint=np.clip(np.array(C), 0, 1))
                tube([P(u, 1) for u in np.linspace(0, 1, 24)], r*.045, 'leaf#b8c860', 7, 0)
                for i in range(15):
                    u = .05+.9*i/14; p = P(u, 1); d = unit(p*[1, 1, 0]+[r*.2, 0, 0]); L = r*(.42+.12*math.sin(math.pi*u))
                    tube([p, p+d*L*.45-[0, 0, s*L*.32], p+d*L*.62-[0, 0, s*L*.95]], [r*.042, r*.028, r*.003], 'leaf#e8ecb4', 6, 3)
                for u, v in ((.32, .5), (.68, .5), (.5, .68)):
                    p = P(u, v); tube([p, p-[0, 0, s*r*.17], p-[r*.03, 0, s*r*.26]], [r*.014, r*.002], 'leaf#5a0a18', 5, 2)
                for i in range(12):
                    p = P(rand(.2, .8), rand(.3, .8)); ball(r*rand(.012, .024), tuple(p-[0, 0, s*r*.015]), 'gloss#f08a9a', seg=7, rows=5)
        tube([P_ for P_ in [np.array([0, y, 0]) for y in np.linspace(-r*.44, r*.44, 7)]], [r*.05, r*.11, r*.12, r*.11, r*.05], 'leaf#7a9a3c', 9, 2)
    for a, h, r, op, l in ((-90, .82, .2, 52, .2), (28, .6, .135, 40, .22), (158, .66, .15, 62, .23), (-28, .34, .085, 30, .26), (212, .3, .075, 18, .25)):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0]); e = np.cross(d, [0, 0, 1])
        P = spline([(0, 0, .05), d*l*.1+e*.05+[0, 0, h*.38], d*l*.35-e*.03+[0, 0, h*.8], d*l*.8+[0, 0, h*1.02], d*l*1.15+[0, 0, h]], 6); n = len(P); k = r/.2
        stalk(P, [(.036-.012*i/n+.003*math.sin(i*1.6))*max(.42, k) for i in range(n)], '#4a6a2a', '#a0b84a', 12, 0)
        for i in range(3, n-4, 3):   # thorns
            t = i*1.9; o = unit(np.array([math.cos(t), math.sin(t), .3])); q = P[i]+o*.024*max(.42, k); rod(tuple(q), tuple(q+o*.03*max(.5, k)+[0, 0, .008]), .0055*max(.5, k), 'leaf#a85a3a', .0005, 6)
        with at(*P[-1], rot=(0, 0, a)):
            trap(r, op)
    with at(.02, -.52, 1.0, (0, 0, 60)):   # its next meal
        ball(.013, (0, 0, 0), 'gloss#1f2a3a', s=(1.5, 1, 1), seg=12, rows=8); ball(.009, (.02, 0, .002), 'gloss#2a2a30', seg=10, rows=7); [ball(.005, (.025, s*.006, .004), 'gloss#a8281e', seg=8, rows=6) for s in sides()]; [petal(.034, .014, 'glass', (.004, s*.004, .009), (0, -24, s*138), .05, .05, .7, c0='#ffffff', c1='#ffffff', nu=5, nv=2) for s in sides()]; [tube([(q*.007, s*.008, -.006), (q*.01, s*.02, -.012), (q*.012, s*.024, -.024)], .001, 'gloss#1a1a1e', 4, 2) for s in sides() for q in (-1, 0, 1)]
