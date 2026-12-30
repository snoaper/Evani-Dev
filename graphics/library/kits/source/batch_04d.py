"""Batch 4: defence towers, insects and landforms."""
from batch_04_lib import *  # noqa: F401,F403

# ---- defence towers
TD = 'tower-defense base-building-rts auto-battler'
GREY = ('#8f8b80', '#a8a294', '#767268')


def footing(r, m='#6f6c66', n=14, seed=2):
    """Rough field stones and a flagged step round a tower's foot."""
    g = np.random.default_rng(seed)
    cyl(r, .07, m='stone'+m, seg=36, b=.02)
    for i in ring(n, r*.97):
        k = g.uniform(.20, .32)
        rock(k, k*1.25, k*.62, (0, 0, -.01), 'stone'+m, (0, 0, g.uniform(0, 90)), seed=int(g.integers(999)), cuts=10, sub=1)


def slit(r, a, z, h=.42):
    """Arrow loop set in a dressed frame."""
    with at(rot=(0, 0, a+90)):
        box(.10, .10, h, (0, -r+.09, z), 'black', b=0)
        for s in sides():
            box(.05, .07, h+.06, (s*.072, -r+.005, z-.03), 'stone#a8a294', b=.008)
        for zz in (z-.07, z+h+.03):
            box(.24, .09, .055, (0, -r+.002, zz), 'stone#a8a294', b=.008)


def ironed(w, h, at_=(0, 0, 0), tone=GREY):
    """Boarded and strapped door in a stone arch, facing -Y."""
    with at(*at_):
        box(w, .10, h*.98, (0, .06, 0), 'black', b=0)
        for i in range(5):
            x = (i-2)*w/5
            box(w/5-.008, .05, h*.78+.12*h*math.cos(x/w*2.6), (x, 0, 0), 'walnut', b=.005)
        for z in (.16*h, .66*h):
            box(w*.92, .02, .045, (0, -.032, z), 'blackiron', b=.004)
            bolts([(x*w*.2, -.044, z+.022) for x in (-2, -1, 0, 1, 2)], .010, 'iron', (0, -1, 0), hexa=False)
        torus(.040, .008, (w*.3, -.050, h*.42), 'iron', axis='y', seg=18, seg2=6)
        n = 9
        for i in range(n):
            a = math.pi*(i+.5)/n
            with at((w/2+.055)*math.cos(a), -.015, h*.80+(w*.42)*math.sin(a), (0, 90-math.degrees(a), 0)):
                box(w*.215, .15, .115, (0, 0, -.05), 'stone'+tone[i % 2], b=.012, taper=.88)
        for s in sides():
            for i in range(4):
                box(.13+.035*(i % 2), .15, h*.2-.012, (s*(w/2+.06), -.015, i*h*.2), 'stone'+tone[(i+1) % 2], b=.012)
        box(w+.34, .30, .07, (0, -.12, -.03), 'stone'+tone[2], b=.015)


@asset('military', 'tower-archer-outpost', TD, 'defence fortification bow')
def _():
    footing(1.22)
    door_, slits = -90, (0, 125, 215)
    lathe([(0, .03), (.93, .03), (.74, 1.86), (0, 1.86)], m='stone#5c584f', seg=36)
    masonry(.98, .79, .06, 1.86, 10, 22, GREY, holes=[(door_, .34, 0, .82)]+[(a, .12, 1.12, 1.62) for a in slits], seed=4, rough=.03)
    ironed(.52, .86, (0, -.93, .08))
    for a in slits:
        slit(.86, a, 1.15)
    # jettied timber gallery on braces
    z = 1.86
    for i in ring(8, 0, 22.5):
        beam((.72, 0, z-.42), (1.08, 0, z+.02), .09, .09, 'walnut', (0, 1, 0))
        beam((.4, 0, z+.03), (1.20, 0, z+.03), .10, .10, 'walnut')
    for i in range(12):
        x = -1.06+(i+.5)*2.12/12
        l = 2*math.sqrt(1.13**2-x*x*.92)
        box(.166, l, .05, (x, 0, z+.08), 'oak', b=.006)
    z += .13
    tone = ('#8a6238', '#7a5430', '#9c7044')
    for i in ring(8, 1.08, 22.5):
        box(.11, .11, 1.42, (0, 0, z), 'walnut', b=.012)
        box(.15, .15, .06, (0, 0, z), 'blackiron', b=.006)
    g = np.random.default_rng(7)
    for i in ring(8, 1.0, 0):
        # boarded parapet with a firing gap
        for k in range(6):
            box(.035, .125, (.50, .56)[k % 2]+g.uniform(-.02, .02), (0, (k-2.5)*.128, z), 'wood~.6'+tone[(i+k) % 3], b=.005)
        for zz in (.12, .40):
            box(.045, .78, .07, (.035, 0, z+zz), 'walnut', b=.006)
        beam((.02, -.40, z+1.10), (.02, -.14, z+1.40), .06, .06, 'walnut', (1, 0, 0))
        beam((.02, .40, z+1.10), (.02, .14, z+1.40), .06, .06, 'walnut', (1, 0, 0))
        box(.10, .86, .10, (.0, 0, z+1.38), 'walnut', b=.01)
    for i, c in ((3, '#2f7a4a'), (5, '#2f7a4a'), (0, '#a8332a')):
        with at(rot=(0, 0, i*45+90)):
            # round shields hung outside
            with at(0, -1.09, z+.27, (90, 0, 0)):
                lathe([(.19, 0), (.19, .018), (.15, .032), (.05, .058), (0, .062)], m='paint'+c, seg=30)
                torus(.188, .013, (0, 0, .012), 'iron', seg=30, seg2=6)
                ball(.045, (0, 0, .058), 'iron', s=(1, 1, .6), seg=14, rows=8)
                for j in ring(8, .165):
                    ball(.009, (0, 0, .030), 'iron', seg=6, rows=4)
    # shingled roof, finial and pennant
    shingles(1.42, z+1.36, .06, z+2.52, 11, .20, ns=8, t=.032)
    lathe([(1.38, 0), (0, 1.10), (0, 1.02), (1.30, -.02)], (0, 0, z+1.36), 'walnut', 8, soft=10)
    lathe([(0, 0), (.11, 0), (.10, .08), (.05, .12), (.03, .22), (.055, .28), (.03, .34), (.018, .40), (.016, 1.0), (0, 1.0)], (0, 0, z+2.42), 'brass', 18)
    f = lambda u, v: (.02+.72*u, .07*math.sin(u*7)*u**.5, z+3.10+(.30*v-.15)*(1-u*.72)-.05*u)
    sheet(f, 14, 4, 'cloth#2f7a4a', .008)
    # mounted great crossbow
    with node('bow', 0, -.42, z+.62):
        lathe([(.10, -.62), (.07, -.58), (.05, -.30), (.06, -.10), (.09, -.08)], m='iron', seg=18)
        box(.10, 1.06, .09, (0, .02, -.06), 'walnut', b=.012)
        box(.025, 1.02, .012, (0, .02, .03), 'black', b=0)
        P = spline([(-.66, .10, .02), (-.52, -.10, .02), (-.28, -.32, .02), (0, -.40, .02), (.28, -.32, .02), (.52, -.10, .02), (.66, .10, .02)], 4)
        tube(P, [.018+.030*max(0, math.sin(math.pi*i/(len(P)-1))) for i in range(len(P))], 'wood~.4#7a3b26', 10, 0)
        for s in sides():
            for q in (.10, .17):
                torus(.047, .010, (s*q, -.385+q*.35, .02), 'rope', axis='x', seg=14, seg2=5)
            rod((s*.65, .09, .02), (0, .36, .048), .007, 'rope#e0d4b0', seg=6)
        rod((0, .36, .055), (0, -.62, .055), .013, 'birch', seg=10)
        lathe([(.013, 0), (.034, .03), (0, .15)], (0, -.62, .055), 'silver#c8ccd0', 4, (90, 0, 0), soft=5)
        for a in (0, 120, 240):
            with at(0, .28, .055, (0, a, 0)):
                extr([(-.10, .012), (.06, .012), (.03, .045), (-.08, .045)], .004, m='paint#c8302a', plane='yz', b=0)
        box(.06, .05, .05, (0, .37, .02), 'iron', b=.006)
        tube([(0, .22, -.06), (0, .30, -.13), (0, .42, -.13)], .010, 'iron', 7)
    # barrel of arrows
    with at(.55, .45, z):
        lathe([(0, 0), (.13, 0), (.155, .16), (.13, .34), (.115, .34), (.12, .20), (0, .20)], m='oak', seg=20)
        for zz in (.06, .27):
            torus(.142, .008, (0, 0, zz), 'iron', seg=20, seg2=5)
        for i in range(9):
            a = i*2.4
            x, y = .075*math.cos(a), .075*math.sin(a)
            rod((x, y, .15), (x*1.5, y*1.5, .66), .007, 'birch', seg=5)
            for q in (0, 90):
                with at(x*1.42, y*1.42, .56, (0, 0, q)):
                    box(.045, .003, .09, m='white' if i % 3 else 'paint#c8302a', b=0)
    torch((-.52, -.80, 1.02), .42, .8, (0, 0, -33))
    torch((.52, -.80, 1.02), .42, .8, (0, 0, 33))
    # climbing ivy
    P = [(1.0*math.cos(a)*(1-.10*zz), 1.0*math.sin(a)*(1-.10*zz), zz) for a, zz in ((-.62, .1), (-.55, .35), (-.70, .6), (-.52, .85), (-.66, 1.1), (-.40, .5), (-.36, .75))]
    foliage([(p, None) for p in P], .20, 14, .09, .06, tint=('#2f5f26', '#7aa544'))


@asset('military', 'tower-cannon-bastion', TD+' artillery', 'defence fortification gun')
def _():
    B = ('#8a8d92', '#a2a4a6', '#6e7178')
    footing(1.62, '#666970', 18)
    # battered eight-sided bastion with quoins
    lathe([(0, .03), (1.32, .03), (1.10, 1.16), (0, 1.16)], m='stone#54575d', seg=8, soft=10)
    masonry(1.40, 1.17, .06, 1.14, 6, 24, B, ns=8, seed=6, rough=.028, holes=[(-67.5, .17, .56, .86), (-112.5, .17, .56, .86), (22.5, .17, .56, .86), (157.5, .17, .56, .86)])
    for a in (-67.5, -112.5, 22.5, 157.5):
        with at(rot=(0, 0, a+90)):
            box(.26, .16, .26, (0, -1.10, .58), 'black', b=0)
            for s in sides():
                box(.055, .20, .30, (s*.155, -1.165, .56), 'stone#a2a4a6', b=.01)
            for z in (.52, .84):
                box(.38, .20, .055, (0, -1.165, z), 'stone#a2a4a6', b=.01)
            for x in (-.06, .06):
                rod((x, -1.21, .57), (x, -1.21, .85), .012, 'blackiron', seg=8)
    z = crown(1.18, 1.14, 8, tones=B, h=.30, ns=0, out=.20, seed=8)
    # iron traversing ring and bed
    for r in (.62, .54):
        torus(r, .018, (0, 0, z+.01), 'iron', seg=48, seg2=6)
    with node('cannon', 0, 0, z+.1):
        lathe([(0, -.07), (.60, -.07), (.60, .00), (.54, .02), (0, .02)], m='walnut', seg=40)
        torus(.60, .016, (0, 0, -.035), 'iron', seg=44, seg2=6)
        bolts([(.52*math.cos(a), .52*math.sin(a), .02) for a in np.arange(12)*TAU/12], .018, 'iron')
        for s in sides():
            extr([(-.42, .02), (.50, .02), (.50, .16), (.32, .24), (.10, .50), (-.10, .56), (-.16, .50), (-.36, .30), (-.42, .20)], .09, (s*.24, 0, 0), 'oak', 'yz', b=.014)
            for a, b in (((-.38, .06), (.46, .06)), ((-.12, .53), (.10, .48))):
                beam((s*.24, a[0], a[1]), (s*.24, b[0], b[1]), .102, .035, 'iron')
            bolts([(s*.292, y, zz) for y, zz in ((-.32, .06), (0, .06), (.38, .06), (-.05, .40), (.2, .22))], .014, 'iron', (s, 0, 0))
            cyl(.075, .05, (s*.30, 0, .50), 'iron', axis='x', seg=20)
        with at(0, 0, .50, (7, 0, 0)):
            G = [(0, -.70), (.035, -.69), (.050, -.655), (.030, -.61), (.040, -.585), (.175, -.53), (.195, -.50), (.182, -.47), (.180, -.10), (.194, -.09), (.194, -.05), (.166, -.03), (.150, .42), (.162, .43), (.162, .47), (.142, .48), (.134, .82), (.172, .90), (.168, .95), (.098, .95), (.090, .70), (0, .70)]
            lathe(G, m='blackiron', seg=36, rot=(90, 0, 0))
            rod((-.31, 0, 0), (.31, 0, 0), .052, 'blackiron', seg=18)
            for y in (.22, -.12):
                tube([(0, y+.05, .17), (0, y+.05, .23), (0, y-.05, .23), (0, y-.05, .17)], .014, 'blackiron', 7)
            torus(.184, .008, (0, .30, 0), 'gold', axis='y', seg=34, seg2=6)
            torus(.165, .008, (0, -.45, 0), 'gold', axis='y', seg=34, seg2=6)
            tube([(0, .47, .175), (0, .47, .22), (.01, .49, .27)], .006, 'rope#e8dcc0', 6)
            ball(.014, (.01, .49, .275), 'glow#ff8a2a*2', seg=8, rows=6)
        # elevating screw
        rod((0, .42, .05), (0, .42, .33), .024, 'brass', seg=10)
        torus(.07, .010, (0, .42, .12), 'brass', seg=20, seg2=6)
    # shot garland, powder, sponge and bucket
    for x, y, k in [(a, b, 0) for a in (0, 1, 2) for b in range(3-a)]+[(0, 0, 1), (1, 0, 1), (0, 1, 1), (0, 0, 2)]:
        ball(.088, (.60+(x+k/3)*.152, .28+(y+x*.5+k*.5)*.176, z+.105+k*.143), 'blackiron', seg=14, rows=9) if y+x < 3-k else None
    extr([(.50, .16), (1.06, .42), (.50, .78)], .03, (0, 0, z), 'oak', 'xy', b=.006)
    with at(-.72, .52, z):
        lathe([(0, 0), (.13, 0), (.165, .20), (.13, .40), (.115, .40), (.115, .375), (0, .375)], m='oak', seg=22)
        for q in (.04, .13, .27, .36):
            torus(.134+.028*math.sin(q/.4*math.pi), .009, (0, 0, q), 'iron', seg=22, seg2=5)
    rod((-.98, .10, z+.02), (-.60, .86, z+.95), .016, 'birch', seg=8)
    rod((-.60, .86, z+.95), (-.565, .93, z+1.035), .055, 'fur#d8d0c0', seg=14)
    # keystone shield over the front
    with at(0, -1.44, 1.32, (0, 0, 0)):
        extr([(-.17, .20), (.17, .20), (.17, .02), (.10, -.13), (0, -.21), (-.10, -.13), (-.17, .02)], .05, m='paint#2f4a7a', b=.012)
        extr([(-.025, .16), (.025, .16), (.025, -.13), (-.025, -.13)], .07, m='gold', b=.004)
        extr([(-.12, .075), (.12, .075), (.12, .03), (-.12, .03)], .068, m='gold', b=.004)
    foliage([((1.42*math.cos(a), 1.42*math.sin(a), h), None) for a, h in ((-.2, .15), (-.1, .4), (.1, .2), (3.3, .2), (3.45, .45))], .18, 12, .09, .05, tint=('#3a5f2a', '#8aa84a'))


@asset('military', 'tower-mage-crystal', TD+' deckbuilder-roguelike', 'defence magic arcane')
def _():
    P = ('#5a5478', '#6e688e', '#484264')
    G = 'glow#b07aff*1.6'
    footing(1.24, '#46405e', 14)
    lathe([(0, .03), (.92, .03), (.62, 1.90), (0, 1.90)], m='stone#38334e', seg=30)
    masonry(.98, .68, .06, 1.90, 11, 20, P, seed=9, rough=.02)
    # spiral of carved fins growing out of the wall
    for i in ring(4, 0, 45):
        q = []
        for t in np.linspace(0, 1, 16):
            a = math.radians(70*t)
            r = np.interp(t, (0, .35, .75, 1), (1.18, .92, .76, 1.02))
            q.append((r*math.cos(a), r*math.sin(a), .05+2.15*t))
        tube(q, [.13, .12, .115, .11, .105, .10, .095, .09, .09, .085, .085, .085, .08, .07, .05, .012], 'stone#7a74a0', 7, 0)
    # lit runes cut into bands
    runes = [((-1, -1), (-1, 1), (1, 0), (-1, -.2)), ((0, -1), (0, 1), (1, .3)), ((-1, 1), (0, 0), (1, 1), (0, 0), (0, -1)), ((-1, -1), (0, 1), (1, -1), (-.5, 0)), ((-1, 0), (0, 1), (1, 0), (0, -1), (-1, 0))]
    for zz, r, n in ((.66, .915, 12), (1.36, .800, 10)):
        torus(r-.005, .030, (0, 0, zz-.13), 'stone#8a84b0', seg=40, seg2=6)
        torus(r-.020, .030, (0, 0, zz+.13), 'stone#8a84b0', seg=40, seg2=6)
        for i in ring(n, r+.034):
            tube([(0, x*.045, zz+y*.065) for x, y in runes[i % 5]], .0085, G, 5, 0)
    # arched door of light
    with at(0, -.96, .07):
        extr([(-.20, 0), (.20, 0), (.20, .50), (.13, .68), (0, .80), (-.13, .68), (-.20, .50)], .06, m='glow#8a5ae0*.8', b=0)
        tube([(-.25, -.02, 0), (-.25, -.02, .52), (-.16, -.02, .74), (0, -.02, .90), (.16, -.02, .74), (.25, -.02, .52), (.25, -.02, 0)], .055, 'stone#8a84b0', 8, 3)
        ball(.055, (0, -.05, .93), 'gem#c89aff', s=(1, .7, 1.4), seg=8, rows=6)
        box(.72, .34, .08, (0, -.10, -.04), 'stone#6e688e', b=.015)
    # flared capital and its floor
    lathe([(.64, 1.86), (.70, 1.90), (.70, 1.96), (.76, 2.02), (.98, 2.12), (1.02, 2.16), (1.02, 2.26), (.95, 2.28), (.93, 2.24), (.30, 2.24), (0, 2.24)], m='stone#6e688e', seg=40, soft=35)
    torus(1.025, .022, (0, 0, 2.21), 'gold', seg=48, seg2=6)
    for r in (.84, .60):
        torus(r, .014, (0, 0, 2.245), G, seg=44, seg2=5)
    for i in ring(12, .72):
        tube([(y*.05, x*.05, 2.246) for x, y in runes[(i*2) % 5]], .008, G, 5, 0)
    # curling stone talons
    for i in ring(4, .90, 45):
        q = spline([(0, 0, 2.20), (.13, 0, 2.48), (.14, 0, 2.86), (-.02, 0, 3.20), (-.24, 0, 3.38)], 4)
        k = len(q)
        tube(q, [.11*(1-t)**.7+.006 for t in np.linspace(0, 1, k)], 'stone#7a74a0', 8, 0)
        for t in (.30, .52):
            j = int(t*k)
            torus(.11*(1-t)**.7+.008, .015, tuple(q[j]), 'gold', seg=20, seg2=6)
        ball(.035, (.005, 0, 2.62), 'gem#c89aff', s=(.7, .8, 1.5), seg=8, rows=6)
    with node('crystal', 0, 0, 3.14):
        H = []
        for i in range(6):
            a = math.radians(60*i+8)
            H += [(.26*math.cos(a), .26*math.sin(a), .16), (.29*math.cos(a+.5), .29*math.sin(a+.5), -.10)]
        hull(H+[(.02, .01, .78), (-.01, .02, -.62), (.05, -.05, .70)], 'gem#9a5aff')
        hull([(x*.45, y*.45, z*.55) for x, y, z in H]+[(0, 0, .5), (0, 0, -.42)], 'glow#d8b0ff*1.6')
        for i in ring(5, .50, 15):
            crystal(.055, .26+.05*(i % 2), (0, 0, -.12+.09*(i % 3)), 'gem#c89aff', (0, 14, i*20))
        for a, r in ((24, .60), (-31, .70)):
            with at(0, 0, .05, (a, a*.4, 0)):
                torus(r, .013, (0, 0, 0), 'gold', seg=60, seg2=6)
                for i in ring(8, r):
                    ball(.024, (0, 0, 0), 'gold', seg=8, rows=6)
    # shards rooted at the foot
    g = np.random.default_rng(3)
    for i in range(12):
        a = i*2.4
        crystal(g.uniform(.05, .09), g.uniform(.22, .50), (1.12*math.cos(a), 1.12*math.sin(a), .04), ('gem#9a5aff', 'gem#c89aff')[i % 2], (-22*math.sin(a), 22*math.cos(a), 0)) if abs(math.sin(a)+1) > .12 else None


@asset('military', 'tower-frost-spire', TD, 'defence magic ice')
def _():
    g = np.random.default_rng(12)
    B = ('#8fa3b6', '#a9bccc', '#728598')
    footing(1.24, '#66788a', 14)
    lathe([(0, .03), (.86, .03), (.56, 1.62), (0, 1.62)], m='stone#4c5c6c', seg=28)
    masonry(.93, .63, .06, 1.60, 9, 18, B, seed=12, rough=.03)
    lathe([(.60, 1.56), (.68, 1.62), (.74, 1.74), (.90, 1.84), (.92, 1.96), (.84, 1.99), (0, 1.99)], m='stone#a9bccc', seg=36, soft=35)
    ices = 'gem#8fd8f4', 'gem#b8ecfa', 'gem#6fc8f0'
    def spike(r, h, p, rot, m, n=6):
        """Ice prism with uneven sides and a skewed point."""
        a = np.sort(np.arange(n)*TAU/n+g.uniform(-.25, .25, n))
        k = g.uniform(.82, 1.12, n)
        b = np.c_[np.cos(a)*k, np.sin(a)*k]*r
        t = h*g.uniform(.60, .80, n)
        o = g.uniform(-.2, .2, 2)*r
        hull(np.vstack([np.c_[b*.72, np.zeros(n)], np.c_[b, t], [[*o, h]]]), m, p, rot)
    # drifts climbing the foot
    def drift(u, v):
        a, r = u*TAU, 1.42-.62*v
        e = .5+.5*math.sin(a*3+1)
        return r*math.cos(a), r*math.sin(a), max(0, (.10+.30*e+.05*math.sin(a*8))*v**.7*(1.12-.25*v))
    toned(drift, 54, 7, 'snow', lambda u, v: blend('#dcebf8', '#ffffff', v), loop=True)
    # ice sheathing one side, spikes erupting all round
    for i in range(20):
        a = i*2.4
        k = 1-.45*(i/20)
        z = .05+1.0*(i/20)
        r = .93-.19*z
        spike(g.uniform(.10, .17)*k, g.uniform(.55, 1.05)*k, (r*math.cos(a), r*math.sin(a), z), (-g.uniform(16, 34)*math.sin(a), g.uniform(16, 34)*math.cos(a), 0), ices[i % 3])
    # icicle fringe
    for i in ring(30, .90):
        h = .10+.30*abs(math.sin(i*1.9)*math.sin(i*.63+1))
        lathe([(0, 0), (.034, 0), (.024, -h*.35), (.012, -h*.7), (0, -h)][::-1], (0, 0, 1.87), 'gem#c8f0fb', 6, soft=60)
    # crown of ice round a glowing heart
    with at(0, 0, 1.97):
        toned(lambda u, v: ((.86-.86*v)*math.cos(u*TAU), (.86-.86*v)*math.sin(u*TAU), (.05+.05*math.sin(u*TAU*5))*min(1, v*5)+.14*v), 40, 6, 'snow', lambda u, v: blend('#c4d8ea', '#ffffff', v), loop=True)
        spike(.27, 1.75, (0, 0, .02), (0, 0, 0), 'gem#6fc8f0', 7)
        hull([(.10*math.cos(a), .10*math.sin(a), z) for a in np.arange(6)*TAU/6 for z in (.25, 1.0)]+[(0, 0, 1.4), (0, 0, .1)], 'glow#c8f4ff*1.5')
        for i in ring(7, .27):
            spike(.125, .78+.32*((i*3) % 4)/3, (0, 0, 0), (0, 20+4*(i % 3), 0), ices[i % 3])
        for i in ring(11, .52, 12):
            spike(.075, .34+.20*((i*5) % 3)/2, (0, 0, 0), (0, 34, 0), ices[(i+1) % 3])
    # floating snow crystals
    for i, (x, y) in enumerate(((-.78, -.45), (.84, -.30), (.35, .80))):
        with at(x, y, 2.75+.17*i, (90, 0, (x < 0)*-24+(x > 0)*20)):
            with at(rot=(0, 0, i*17)):
                for j in range(6):
                    with at(rot=(0, 0, j*60)):
                        rod((0, 0, 0), (.15, 0, 0), .011, 'gem#d8f6ff', .007, 6)
                        for q, l in ((.07, .045), (.11, .032)):
                            for s in sides():
                                rod((q, 0, 0), (q+l*.6, s*l, 0), .008, 'gem#d8f6ff', .005, 5)
    # frozen rune door
    with at(0, -.88, .08):
        tube([(-.22, 0, 0), (-.22, 0, .50), (-.13, 0, .72), (0, 0, .82), (.13, 0, .72), (.22, 0, .50), (.22, 0, 0)], .055, 'stone#a9bccc', 8, 3)
        extr([(-.19, 0), (.19, 0), (.19, .50), (.11, .68), (0, .76), (-.11, .68), (-.19, .50)], .05, m='glow#8fe0ff*.7', b=0)


@asset('military', 'tower-flame-brazier', TD, 'defence fire')
def _():
    B = ('#7a5a4c', '#8e6a58', '#5e443a')
    footing(1.24, '#54403a', 14)
    lathe([(0, .03), (.92, .03), (.76, 1.62), (0, 1.62)], m='stone#3e2e28', seg=8, soft=10)
    masonry(1.00, .84, .06, 1.60, 8, 24, B, ns=8, seed=14, rough=.022)
    # molten seams between corner buttresses
    for i in ring(8, 0, 0):
        extr([(.86, .03), (1.17, .03), (1.12, .34), (.98, .46), (.95, 1.30), (1.06, 1.52), (1.10, 1.74), (.78, 1.74)], .17, m='stone#5e443a', b=.02)
        box(.05, .13, .13, (1.09, 0, 1.56), 'glow#ff7a2a*1.3', b=.01)
    lathe([(0, 1.60), (.98, 1.60), (1.08, 1.70), (1.08, 1.82), (1.00, 1.86), (0, 1.86)], m='stone#8e6a58', seg=8, soft=10)
    # lion-mask plaques with flame tongues
    for i in ring(4, 0, 22.5):
        with at(rot=(0, 0, 90)):
            with at(0, -.90, .92, (-6, 0, 0), .55):
                lathe([(.30, 0), (.30, .04), (.26, .07), (.22, .05), (0, .05)], m='bronze', seg=30, rot=(90, 0, 0))
                sculpt([ell((0, -.08, .02), (.13, .09, .15)), ell((0, -.17, -.03), (.07, .07, .055)), ell((0, -.14, -.12), (.055, .06, .04)), cone((-.09, -.13, .09), (-.02, -.16, .065), .024), cone((.09, -.13, .09), (.02, -.16, .065), .024), ell((-.12, -.06, .14), (.04, .03, .045)), ell((.12, -.06, .14), (.04, .03, .045)), ell((0, -.225, -.01), (.03, .02, .02))]+[cone((.14*math.cos(a), -.05, .02+.16*math.sin(a)), (.21*math.cos(a+.2), -.075, .02+.22*math.sin(a+.2)), .035, .012) for a in np.arange(14)*TAU/14], .02, .016, 'gold')
                for s in sides():
                    ball(.018, (s*.05, -.155, .045), 'glow#ff7a2a*1.8', seg=8, rows=6)
    # iron basket
    z = 1.86
    lathe([(0, 0), (.42, 0), (.44, .04), (.30, .10), (.28, .18), (.46, .26), (.74, .46), (.86, .66), (.90, .68), (.88, .74), (.82, .73), (.70, .52), (.44, .36), (0, .34)], (0, 0, z), 'blackiron', 40, soft=45)
    torus(.885, .030, (0, 0, z+.71), 'bronze', seg=48, seg2=8)
    for i in ring(16, 0):
        q = [(.46, 0, z+.25), (.76, 0, z+.45), (.93, 0, z+.72), (.95, 0, z+.95), (1.05, 0, z+1.10)]
        tube(q, [.024, .026, .026, .020, .004], 'blackiron', 7, 3)
    torus(.955, .016, (0, 0, z+.90), 'blackiron', seg=48, seg2=6)
    for i in ring(4, .93, 45):
        torus(.10, .014, (.04, 0, z+.50), 'bronze', axis='x', seg=20, seg2=6)
    # coals, split logs and fire
    g = np.random.default_rng(4)
    cyl(.76, .06, (0, 0, z+.52), 'glow#ff4a10*1.3', seg=30, b=0)
    for i in range(26):
        a, r = i*2.4, .70*math.sqrt((i+.5)/26)
        rock(.21, .18, .15, (r*math.cos(a), r*math.sin(a), z+.545+.10*(1-r/.7)), 'stone#201a18' if i % 4 else 'glow#ff7a1a*1.5', (0, 0, i*40), seed=i, sub=1)
    for i in ring(5, 0, 20):
        rod((.52, .06, z+.62), (.05, 0, z+1.10), .055, 'wood#2e211a', .045, 8)
        ball(.050, (.06, 0, z+1.09), 'glow#ff6a1a*1.4', seg=8, rows=5)
    flame(1.75, .52, (0, 0, z+.58), 6)
    for i in ring(5, .40, 10):
        flame(.85+.15*(i % 2), .20, (0, 0, z+.58), 3)
    for i in range(12):
        a = i*2.4
        ball(.014, ((.25+.3*(i % 3)/2)*math.cos(a), (.25+.3*(i % 3)/2)*math.sin(a), z+1.7+i*.075), 'glow#ffb04a*2', seg=6, rows=4)


@asset('military', 'tower-tesla-coil', TD+' factory-automation', 'defence electric lightning')
def _():
    save(1.3)
    # plated plinth
    extr(circ(1.16, 8, start=22.5), .16, (0, 0, .08), m='concrete', plane='xy', b=.03)
    cyl(1.0, .10, (0, 0, .16), 'gunmetal', seg=40, b=.015)
    bolts([(.93*math.cos(a), .93*math.sin(a), .26) for a in np.arange(16)*TAU/16], .024)
    box(1.10, 1.10, .46, (0, 0, .26), 'paint#c08a2a', b=.03)
    for i in ring(4, 0, 0):
        with at(rot=(0, 0, 90)):
            panel(.82, .32, .018, (0, -.556, .49), 'paint#a87620', bolt=.012)
            if i % 2 == 0:
                vent(.50, .20, 6, (-.10, -.575, .49), 'gunmetal')
                for k, c in enumerate(('#3aff7a', '#ffb02a')):
                    cyl(.020, .02, (.29, -.572, .45+k*.09), 'glow'+c+'*1.4', axis='y', seg=12)
            elif i == 3:
                decal(.60, .10, (0, -.572, .60), n=7)
                extr([(-.10, -.07), (.10, -.07), (0, .10)], .012, (0, -.572, .43), 'paint#f0c020', b=.003)
                extr([(.012, .05), (-.035, -.012), (-.004, -.012), (-.016, -.055), (.034, .010), (.004, .010)], .012, (0, -.580, .425), 'black', b=0)
            else:
                box(.34, .05, .24, (0, -.585, .37), 'gunmetal', b=.01)
                for x in (-.10, 0, .10):
                    lathe([(0, 0), (.036, 0), (.034, .02), (0, .024)], (x, -.61, .52), 'white', 16, (90, 0, 0))
                    beam((x, -.634, .505), (x+.018, -.634, .54), .004, .003, 'paint#c8302a')
    for x in sides():
        for y in sides():
            box(.07, .07, .50, (x*.54, y*.54, .25), 'gunmetal', b=.01)
            # oil-filled capacitors with ribbed insulators
            with at(x*.78, y*.36, .26):
                cyl(.13, .44, m='paint#5a6a74', seg=22, b=.02)
                for zz in (.08, .36):
                    torus(.132, .010, (0, 0, zz), 'steel', seg=22, seg2=5)
                lathe([(.05, .44)]+[(r, .44+.024*k) for k in range(1, 8) for r in ((.055, .034)[k % 2],)]+[(.030, .64), (0, .64)], m='ceramic#7a3a26', seg=16)
                ball(.026, (0, 0, .655), 'copper', seg=10, rows=7)
            tube([(x*.78, y*.36, .91), (x*.74, y*.34, 1.06), (x*.60, y*.24, 1.10), (x*.47, y*.12, .98)], .018, 'copper', 7)
    # primary: flat spiral of copper pipe on insulating combs
    for i in ring(6, .44, 30):
        box(.30, .035, .13, (.0, 0, .72), 'ceramic#e0d8c8', b=.008)
    tube([((.32+.028*t/TAU)*math.cos(t), (.32+.028*t/TAU)*math.sin(t), .875) for t in np.linspace(0, TAU*8.5, 160)], .0115, 'copper', 6, 0)
    # secondary winding on its former
    cyl(.215, .16, (0, 0, .72), 'ceramic#e0d8c8', seg=30)
    H0, H1, N = .90, 2.42, 44
    toned(lambda u, v: ((.200+.010*abs(math.sin(math.pi*v*N)))*math.cos(u*TAU), (.200+.010*abs(math.sin(math.pi*v*N)))*math.sin(u*TAU), H0+(H1-H0)*v), 28, N*4, 'copper#ffffff', lambda u, v: blend('#7a3a1e', '#d8804a', abs(math.sin(math.pi*v*N))), loop=True)
    for zz in (.88, 2.42):
        lathe([(.19, 0), (.24, 0), (.25, .02), (.25, .05), (.24, .07), (.19, .07)], (0, 0, zz), 'ceramic#e0d8c8', 32)
    # glass stand-offs guarding the coil
    for i in ring(3, .60, 90):
        rod((0, 0, .72), (-.18, 0, 2.50), .022, 'ceramic#7a3a26', seg=10)
        for k in range(9):
            t = .10+k*.095
            with at(-.18*t, 0, .72+1.78*t, (0, -5.8, 0)):
                lathe([(.022, 0), (.055, .005), (.050, .022), (.022, .040)], m='ceramic#8a4a30', seg=14)
    # corona ring and toroid
    lathe([(0, 2.49), (.46, 2.49), (.47, 2.505), (.46, 2.52), (.16, 2.54), (.12, 2.66), (0, 2.66)], m='steel', seg=40)
    torus(.52, .17, (0, 0, 2.82), 'chrome', seg=56, seg2=20)
    for r in (.36, .68):
        torus(r, .006, (0, 0, 2.82), 'gunmetal', seg=56, seg2=5)
    cyl(.40, .03, (0, 0, 2.805), 'steel', seg=36, b=.005)
    lathe([(.09, 2.83), (.05, 2.88), (.04, 3.02), (.06, 3.04), (0, 3.05)], m='copper', seg=18)
    ball(.17, (0, 0, 3.18), 'chrome', seg=30, rows=20)
    # branching arcs
    g = np.random.default_rng(31)
    def arc_(p, d, L, w, depth=0):
        q = [np.array(p, float)]
        n = 9
        d = np.array(d, float)/np.linalg.norm(d)
        for k in range(n):
            q.append(q[-1]+d*L/n+g.normal(0, L*.032, 3))
        tube(q, [w*(1-.85*t) for t in np.linspace(0, 1, n+1)], 'glow#8fd8ff*2' if depth else 'glow#d8f2ff*2.2', 5, 0)
        if depth < 2:
            for k in (3, 6):
                e = d+g.normal(0, .55, 3)
                arc_(q[k], e, L*(.45 if depth == 0 else .35), w*.55, depth+1)
    for i in range(6):
        a = i*TAU/6+.35
        up = (.45, -.55, .15, -.25, .6, -.7)[i]
        arc_((.68*math.cos(a), .68*math.sin(a), 2.82+.05*up), (math.cos(a), math.sin(a), up), .75, .019)
    arc_((0, 0, 3.33), (.15, -.1, 1), .55, .017)
    # feed cables and a fenced step
    for s in sides():
        hose((s*.55, .40, .42), (s*1.02, .62, .10), .035, sag=(s*.12, .10, -.02), rings=5)
    hose((.0, .56, .40), (.10, 1.10, .10), .045, sag=(0, .16, -.02), rings=5)


@asset('military', 'tower-ballista-siege', TD+' grand-strategy', 'defence wooden bolt')
def _():
    save(1.2)
    g = np.random.default_rng(5)
    H = 2.15
    leg = lambda x, y, z: (x*(1.02-.28*z/H), y*(1.02-.28*z/H), z)
    for x in sides():
        for y in sides():
            beam(leg(x, y, 0), leg(x, y, H), .17, .17, 'walnut')
            rock(.44, .42, .24, (x*1.04, y*1.04, -.03), 'stone', (0, 0, x*30+y*10), seed=int(5+x+2*y), sub=2)
            for z in (.42, 1.15, 1.92):
                p = leg(x, y, z)
                for k in range(4):
                    torus(.135, .017, (p[0], p[1], p[2]-.05+.032*k), 'rope', seg=14, seg2=5)
    for f in range(4):
        with at(rot=(0, 0, f*90)):
            y = lambda z: -(1.02-.28*z/H)-.09
            for z in (.42, 1.15, 1.92):
                w = 1.02-.28*z/H
                beam((-w-.16, y(z)+.06, z), (w+.16, y(z)+.06, z), .11, .11, 'oak')
            a, b = .50, 1.08
            for (z0, z1) in ((.46, 1.10), (1.20, 1.88)):
                w0, w1 = 1.02-.28*z0/H, 1.02-.28*z1/H
                beam((-w0, y(z0)-.01, z0), (w1, y(z1)-.01, z1), .085, .055, 'pine')
                beam((w0, y(z0)-.055, z0), (-w1, y(z1)-.055, z1), .085, .045, 'pine')
                bolts([(0, y((z0+z1)/2)-.09, (z0+z1)/2)], .022, 'iron', (0, -1, 0))
    # platform, kick boards and hide mantlets
    for i in range(3):
        beam((-1.0, (i-1)*.62, H+.05), (1.0, (i-1)*.62, H+.05), .13, .13, 'walnut')
    planks(2.05, 2.05, .055, 12, (0, 0, H+.115), 'oak')
    z = H+.17
    for f in range(4):
        with at(rot=(0, 0, f*90)):
            for x in (-.96, 0) if f else (-.96,):
                box(.09, .09, .62, (x, -.96, z), 'walnut', b=.01)
            if f == 0:
                continue
            for zz in (.28, .55):
                beam((-1.02, -.96, z+zz), (1.02, -.96, z+zz), .055, .055, 'oak')
            if f in (1, 3):
                sheet(lambda u, v: (-.86+1.72*u, -1.005-.02*math.sin(u*9)*v, z+.60-.58*v-.03*math.sin(u*math.pi*4)*(1 if v > .9 else 0)-.02*math.sin(u*math.pi*3)*(1-v)), 18, 6, 'leather'+('#6a4a32' if f == 1 else '#7a5a40'), .014)
                for u in np.linspace(-.82, .82, 9):
                    torus(.040, .006, (u, -.985, z+.565), 'rope', axis='x', seg=12, seg2=4)
    # ladder at the back
    for s in sides():
        beam((s*.20+.45, 1.42, 0), (s*.20+.45, 1.04, H+.42), .055, .055, 'pine')
    for i in range(9):
        t = (i+.8)/10.6
        rod((.21, 1.42-.38*t, t*(H+.42)), (.69, 1.42-.38*t, t*(H+.42)), .022, 'pine', seg=8)
    with node('ballista', 0, 0, z):
        # turntable, stand, stock with slider
        lathe([(0, 0), (.42, 0), (.42, .07), (.36, .09), (0, .09)], m='walnut', seg=32)
        torus(.42, .014, (0, 0, .035), 'iron', seg=34, seg2=5)
        for s in sides():
            extr([(-.26, .08), (.30, .08), (.12, .46), (-.10, .46)], .07, (s*.13, 0, 0), 'oak', 'yz', b=.01)
            bolts([(s*.168, 0, .41)], .034, 'iron', (s, 0, 0))
        with at(0, 0, .46, (4, 0, 0)):
            box(.17, 2.15, .13, (0, .16, -.03), 'oak', b=.012)
            for s in sides():
                box(.030, 2.05, .030, (s*.052, .14, .10), 'walnut', b=.005)
                for y in (-.70, -.15, .45, 1.0):
                    box(.012, .07, .15, (s*.088, y, -.035), 'iron', b=.003)
            # torsion frame: two rope bundles between iron-shod beams
            for zz in (-.16, .28):
                box(1.26, .26, .075, (0, -.70, zz), 'oak', b=.012)
                for s in sides():
                    box(.05, .275, .09, (s*.62, -.70, zz-.007), 'iron', b=.006)
                    box(.05, .275, .09, (s*.18, -.70, zz-.007), 'iron', b=.006)
            for s in sides():
                for x in (.21, .59):
                    box(.06, .22, .375, (s*x, -.70, -.09), 'walnut', b=.01)
                for i in range(9):
                    a = i*TAU/9
                    q = [(s*.40+.052*math.cos(a+s*2.2*t), -.70+.052*math.sin(a+s*2.2*t), -.17+.53*t) for t in np.linspace(0, 1, 7)]
                    tube(q, .021, 'rope', 5, 0)
                for zz, e in ((.355, 1), (-.16, -1)):
                    cyl(.095, .035, (s*.40, -.70, zz if e > 0 else zz-.035), 'bronze', seg=22, b=.006)
                    box(.21, .032, .03, (s*.40, -.70, zz+.035 if e > 0 else zz-.065), 'iron', b=.004)
                A, B_ = np.array((s*.36, -.70, .10)), np.array((s*1.22, -.16, .10))
                tube([A, (A+B_)/2+[0, -.03, 0], B_], [.055, .050, .030], 'wood~.6#7a3b26', 10, 3)
                for t in (.35, .55, .75):
                    p = A+(B_-A)*t
                    with at(*p, (0, 0, 32*s)):
                        torus(.050, .010, (0, -.02, 0), 'rope', axis='x', seg=14, seg2=5)
                rod(tuple(B_+[-s*.02, 0, .01]), (0, .74, .145), .014, 'rope#d8c8a0', seg=7)
                torus(.034, .010, tuple(B_-[s*.02, 0, 0]), 'rope', axis='x', seg=12, seg2=5)
                # windlass
                cyl(.055, .05, (s*.16, 1.12, .02), 'iron', axis='x', seg=16)
                with at(s*.25, 1.12, .02):
                    for i in ring(4, 0, 20, 'x'):
                        rod((0, 0, 0), (0, .24, 0), .015, 'oak', seg=8)
                    cyl(.040, .06, (0, 0, 0), 'iron', axis='x', seg=14)
                rod((s*.05, 1.12, .05), (s*.04, .82, .13), .010, 'rope', seg=6)
            rod((-.27, 1.12, .02), (.27, 1.12, .02), .035, 'walnut', seg=14)
            box(.09, .14, .07, (0, .78, .11), 'bronze', b=.01)
            # the great bolt
            rod((0, .74, .150), (0, -1.12, .150), .030, 'birch', .034, 14)
            lathe([(.036, 0), (.050, .02), (.040, .06), (.085, .12), (0, .38)], (0, -1.12, .150), 'silver#aab0b6', 4, (90, 0, 0), soft=5)
            torus(.038, .010, (0, -1.08, .150), 'rope#c8302a', axis='y', seg=14, seg2=5)
            for a in (90, 210, 330):
                with at(0, .50, .150, (0, a, 0)):
                    extr([(-.24, .025), (.14, .025), (.18, .13), (-.08, .13)], .009, m='paint#c8302a', plane='yz', b=.002)
    # spare bolts in a rack
    for i in range(5):
        x = .60+.075*(i % 3)+.0375*(i//3)
        rod((x, .05, z+.06+.066*(i//3)), (x, .92, z+.06+.066*(i//3)), .026, 'birch', seg=9)
        lathe([(.028, 0), (.055, .05), (0, .20)], (x, .05, z+.06+.066*(i//3)), 'silver#aab0b6', 4, (90, 0, 0), soft=5)
    # banner on the front
    f = lambda u, v: (-.30+.60*u, -.99+.03*math.sin(u*8+v*3)*v, 2.18-(.95-.20*abs(2*u-1))*v)
    sheet(f, 12, 10, 'cloth#8a2a2a', .008)


@asset('military', 'tower-poison-totem', TD+' survivors-like', 'defence jungle voodoo')
def _():
    save(1.2)
    g = np.random.default_rng(8)
    def mound(u, v):
        a, r = u*TAU, 1.22*(1-v)
        return r*math.cos(a), r*math.sin(a), .20*(1-(1-v)**2.2)*(1+.18*math.sin(a*5)+.10*math.sin(a*9+1))
    toned(mound, 48, 8, 'soil', lambda u, v: blend('#5f6a2e', '#5a4028', min(1, v*2.2)+.2*math.sin(u*40)), loop=True)
    GR, BN, RD, TL = '#8aff3a', '#efe6c6', '#c8442a', '#2f9a8a'
    W = ('#7a4f2f', '#8a6238', '#68452a')
    def grain_(P):
        a = np.arctan2(P[..., 1], P[..., 0])
        Q = np.stack([a*2.2, a*0, P[..., 2]*.5], -1)
        return .010*waves(Q.reshape(-1, 3), 3.5, 4).reshape(a.shape)+.005*np.sin(a*34+3*np.sin(P[..., 2]*4))
    def face(z, R, wood, kind):
        q = [cone((0, 0, z+.12), (0, 0, z+.80), R, R*.95, wood)]
        y = -R
        for s in sides():
            q += [cone((s*.07, y-.01, z+.60), (s*.34, y+.10, z+.70 if kind != 1 else z+.58), .072, .060, RD),
                  ell((s*.20, y+.01, z+.47), (.135, .09, .115), BN), ell((s*.20, y-.075, z+.47), (.075, .05, .075), '#1a1410'),
                  ell((s*.31, y+.10, z+.27), (.11, .10, .10), TL if kind == 1 else wood)]
        q += [cone((0, y-.02, z+.60), (0, y-.12, z+.34), .055, .085, TL if kind != 1 else RD), ell((-.065, y-.09, z+.32), (.05, .05, .04), TL if kind != 1 else RD), ell((.065, y-.09, z+.32), (.05, .05, .04), TL if kind != 1 else RD)]
        q += [cone((-.26, y+.05, z+.20), (0, y-.035, z+.215), .055, .055, RD), cone((.26, y+.05, z+.20), (0, y-.035, z+.215), .055, .055, RD),
              cone((-.24, y+.05, z+.045), (0, y-.03, z+.03), .050, .050, RD), cone((.24, y+.05, z+.045), (0, y-.03, z+.03), .050, .050, RD)]
        sculpt(q, .030, .023, 'wood~.7', [ell((0, y-.01, z+.125), (.25, .13, .055))], grain_, base=wood, blur=.008, at_=(0, 0, 0))
        extr([(-.24, z+.08), (.24, z+.08), (.24, z+.17), (-.24, z+.17)], .02, (0, y+.09, 0), 'black', b=0)
        for s in sides():
            ball(.055, (s*.20, y-.095, z+.47), 'glow'+GR+'*1.7', s=(1, .6, 1), seg=14, rows=9)
        for i in range(7):
            x = (i-3)*.062
            l = .10 if i in (1, 5) else .06
            lathe([(.026, 0), (.022, l*.4), (0, l)], (x, y+.005+.35*x*x, z+.175), 'bone', 7, (180, 0, 0))
            if i % 2 == 0:
                lathe([(.024, 0), (.020, .03), (0, .055)], (x, y+.012+.35*x*x, z+.068), 'bone', 7)
    z0 = .16
    for k in range(3):
        R = .50-.035*k
        face(z0+k*.92, R, W[k], k)
        torus(R-.01, .045, (0, 0, z0+k*.92-.015), 'rope', seg=32, seg2=7)
        torus(R-.03, .035, (0, 0, z0+k*.92+.055), 'rope', seg=32, seg2=6)
        # painted notches round the back
        for i in range(8):
            with at(rot=(0, 0, 10+i*22.8)):
                hull([(R*.985, -.05, z0+k*.92+.42), (R*.985, .05, z0+k*.92+.42), (R*.985, 0, z0+k*.92+.56), (R*.90, 0, z0+k*.92+.46), (R*1.02, 0, z0+k*.92+.47)], 'paint'+(BN, RD, TL)[(i+k) % 3])
    # carved wings
    for s in sides():
        with at(s*.36, .04, 2.42, (0, 0, 0)):
            for i in range(6):
                L = .92-.10*i
                a = math.radians(34-17*i)
                d = np.array((s*math.cos(a), 0, math.sin(a)))
                n = np.array((-s*math.sin(a), 0, math.cos(a)))
                P = [(0, 0)]+[(L*t, .075*math.sin(math.pi*min(1, t*.5+.45))) for t in (.3, .6, .85)]+[(L, 0)]+[(L*t, -.075*math.sin(math.pi*min(1, t*.5+.45))) for t in (.85, .6, .3)]
                q = [((d*x+n*y)[0], (d*x+n*y)[2]) for x, y in P]
                extr(q if area2(np.array(q)) > 0 else q[::-1], .045, (0, -.02*i, -.05*i), 'paint'+(RD, BN, TL)[i % 3], b=.010)
                q = [((d*x+n*y*.35)[0], (d*x+n*y*.35)[2]) for x, y in P]
                extr(q if area2(np.array(q)) > 0 else q[::-1], .058, (0, -.02*i, -.05*i), 'wood~.6#4a3020', b=.005)
    # brimming cauldron skull bowl
    zt = z0+2.76
    lathe([(0, 0), (.30, 0), (.40, .06), (.52, .20), (.55, .32), (.60, .35), (.59, .40), (.52, .40), (.47, .30), (0, .27)], (0, 0, zt), 'stone#4a4a40', 36, soft=45)
    for i in ring(12, .555):
        lathe([(.035, 0), (.028, .06), (0, .17)], (0, 0, zt+.30), 'bone', 7, (0, 38, 0))
    toned(lambda u, v: (.51*(1-v)*math.cos(u*TAU), .51*(1-v)*math.sin(u*TAU), zt+.355+.012*math.sin(u*TAU*4+v*9)), 36, 6, 'gloss', lambda u, v: blend('#3a9a12', '#b8ff4a', .5+.5*math.sin(u*TAU*3+v*7)), loop=True)
    for i in range(16):
        a, r = i*2.4, .42*math.sqrt((i+.5)/16)
        ball(g.uniform(.03, .085), (r*math.cos(a), r*math.sin(a), zt+.37), 'gem#9af04a' if i % 3 else 'glow'+GR+'*1.2', seg=14, rows=9)
    for i in range(7):
        ball(.045-.004*i, (.12*math.sin(i*2.1), .12*math.cos(i*1.7), zt+.52+.10*i), 'gem#9af04a', seg=12, rows=8)
    # slime running over the lip
    for a, l in ((-100, .42), (-60, .26), (-128, .22), (20, .34), (100, .30), (165, .24)):
        with at(rot=(0, 0, a)):
            tube([(.50, 0, zt+.365), (.585, 0, zt+.41), (.625, 0, zt+.34), (.585, 0, zt+.22), (.57, 0, zt+.36-l), (.57, 0, zt+.30-l)], [.05, .05, .045, .032, .036, .012], 'gloss#7ae02a', 9, 3)
    # skull offerings, stakes and jungle growth
    for x, y, r in ((-.72, -.62, 24), (.80, -.52, -30)):
        rod((x, y, .10), (x*1.03, y*1.03, .86), .028, 'wood#5a3f2a', seg=9)
        with at(x*1.03, y*1.03, .95, (0, 0, r), .85):
            sculpt([ell((0, .02, .05), (.105, .125, .105)), ell((0, -.06, -.02), (.075, .07, .07)), slab((0, -.075, -.095), (.05, .04, .025), .018)], .03, .013, 'bone', [ell((-.042, -.12, .015), (.030, .05, .030)), ell((.042, -.12, .015), (.030, .05, .030)), ell((0, -.14, -.035), (.014, .04, .022))])
            for s in sides():
                ball(.017, (s*.042, -.095, .015), 'glow'+GR+'*1.6', seg=8, rows=6)
            for i in range(6):
                box(.012, .012, .020, ((i-2.5)*.0145, -.112, -.105), 'bone', b=.002)
        for k in range(3):
            torus(.032, .009, (x, y, .60+.02*k), 'rope', seg=12, seg2=5)
        for k, c in enumerate((RD, TL, BN)):
            with at(x, y, .58, (0, 0, k*50+r)):
                leaf(.24, .05, (.02, 0, 0), 'paint'+c, (0, 65, 0), t=.004)
    for i in range(9):
        a = i*TAU/9+.2
        if abs(math.sin(a)+1) > .25:
            plume([(1.0*math.cos(a), 1.0*math.sin(a), .10), (1.18*math.cos(a), 1.18*math.sin(a), .34), (1.42*math.cos(a), 1.42*math.sin(a), .30)], .15, 12, tint=('#2f6a2a', '#9ac04a'), r=(.012, .003))
    for i in range(6):
        a = i*1.05+.6
        with at(.80*math.cos(a), .80*math.sin(a), .14):
            rod((0, 0, 0), (.01, 0, .12), .018, 'bone', .013, 8)
            lathe([(0, .08), (.035, .065), (.065, .02), (.07, 0), (0, .012)][::-1], (.01, 0, .10), 'gloss#8a3aa0', 16)
            for j in ring(5, .042):
                ball(.010, (0, 0, .152), 'glow'+GR+'*1.1', seg=6, rows=4)


@asset('military', 'tower-gatling-modern', TD+' cover-shooter', 'defence machine gun steel')
def _():
    save(1.2)
    OL, DK = 'paint#5a6a4a', 'paint#48553b'
    # cast pad with embedded plate and hazard edge
    extr(circ(1.18, 6), .22, (0, 0, .11), m='concrete', plane='xy', b=.03)
    extr(circ(.98, 6), .04, (0, 0, .24), m='gunmetal', plane='xy', b=.006)
    for i in ring(6, 0, 30):
        with at(rot=(0, 0, 90)):
            decal(.62, .07, (0, -1.024, .15), n=8)
    for i in ring(3, 0, 30):
        # box-section legs with gussets, foot plates and cross bracing
        beam((.80, 0, .27), (.33, 0, 1.92), .15, .13, 'gunmetal', (0, 1, 0))
        for s in sides():
            beam((.80, s*.072, .30), (.33, s*.072, 1.90), .11, .012, OL, (0, 1, 0))
        box(.34, .30, .035, (.80, 0, .255), 'darksteel', b=.005)
        bolts([(.80+x*.13, y*.11, .29) for x in sides() for y in sides()], .024)
        for s in sides():
            extr([(.64, .29), (.96, .29), (.76, .55)], .014, (0, s*.055, 0), 'gunmetal', b=.002)
    for z, r in ((.72, .665), (1.30, .50)):
        P = [(r*math.cos(math.radians(30+120*k)), r*math.sin(math.radians(30+120*k)), z) for k in range(3)]
        for k in range(3):
            beam(P[k], P[(k+1) % 3], .06, .06, 'gunmetal')
    for k in range(3):
        a, b = math.radians(30+120*k), math.radians(150+120*k)
        rod((.665*math.cos(a), .665*math.sin(a), .75), (.50*math.cos(b), .50*math.sin(b), 1.27), .020, 'steel', seg=8)
        rod((.665*math.cos(b), .665*math.sin(b), .75), (.50*math.cos(a), .50*math.sin(a), 1.27), .020, 'steel', seg=8)
    # power trunk up the middle
    cyl(.13, 1.68, (0, 0, .25), DK, seg=24, b=.01)
    for z in (.45, .95, 1.45):
        torus(.132, .014, (0, 0, z), 'steel', seg=24, seg2=6)
    for s in sides():
        hose((s*.10, .10, .95), (s*.20, .16, 1.95), .028, sag=(s*.10, .12, 0), rings=0)
    box(.30, .16, .42, (0, -.17, .48), OL, b=.02)
    vent(.20, .12, 4, (0, -.256, .78))
    cyl(.018, .02, (-.08, -.255, .60), 'glow#3aff7a*1.4', axis='y', seg=12)
    cyl(.018, .02, (0, -.255, .60), 'glow#ffb02a*1.4', axis='y', seg=12)
    # slewing ring
    cyl(.52, .07, (0, 0, 1.90), 'gunmetal', seg=44, b=.01)
    cyl(.47, .08, (0, 0, 1.97), 'steel', seg=44, b=.008)
    for i in ring(40, .475):
        box(.022, .030, .055, (0, 0, 1.984), 'darksteel', b=0)
    bolts([(.49*math.cos(a), .49*math.sin(a), 1.97) for a in np.arange(14)*TAU/14+.1], .016)
    with node('turret', 0, 0, 2.08):
        cyl(.46, .05, (0, 0, -.03), 'gunmetal', seg=40, b=.008)
        # angular armoured body
        body = [(-.52, .02), (.52, .02), (.66, .16), (.60, .52), (.34, .64), (-.22, .64), (-.50, .46), (-.60, .20)]
        extr(body, .62, (0, 0, 0), OL, 'yz', b=.022)
        for s in sides():
            extr([(-.36, .10), (.42, .10), (.50, .20), (.46, .46), (.26, .54), (-.18, .54), (-.38, .40)], .05, (s*.325, 0, 0), DK, 'yz', b=.012)
            bolts([(s*.352, y, z) for y, z in ((-.30, .16), (.38, .16), (.40, .42), (-.14, .48), (-.32, .36))], .014, n=(s, 0, 0))
            # ammunition drum, feed chute and gun cradle
            with at(s*.52, .16, .30):
                cyl(.21, .22, (0, 0, 0), DK, axis='x', seg=36, b=.018)
                cyl(.15, .245, (0, 0, 0), 'gunmetal', axis='x', seg=28, b=.01)
                for i in ring(6, 0, 0, 'x'):
                    bolts([(s*.124, .115, 0)], .012, n=(s, 0, 0))
            P = spline([(s*.50, -.02, .46), (s*.50, -.20, .54), (s*.47, -.38, .46), (s*.44, -.46, .34)], 6)
            for k, p in enumerate(P):
                e = P[min(k+1, len(P)-1)]-P[max(k-1, 0)]
                with at(*p, (math.degrees(math.atan2(e[2], e[1])), 0, 0)):
                    box(.13-.008*(k % 2), .038, .062-.006*(k % 2), (0, 0, -.031+.003*(k % 2)), 'darksteel' if k % 2 else 'gunmetal', b=.004)
                    cyl(.011, .10, (0, 0, .036), 'brass', axis='x', seg=8)
            box(.20, .34, .20, (s*.44, -.52, .16), 'gunmetal', b=.018)
            box(.10, .30, .12, (s*.33, -.46, .20), OL, b=.01)
            with at(s*.44, -.70, .27):
                cyl(.105, .07, (0, .02, 0), 'gunmetal', axis='y', seg=30, b=.01)
                rod((0, 0, 0), (0, -.98, 0), .020, 'darksteel', seg=10)
                for i in ring(6, .062, 0, 'y'):
                    lathe([(.022, 0), (.022, .22), (.017, .24), (.017, .98), (.021, .985), (.021, 1.04), (.0125, 1.04), (.0125, .96), (0, .96)], (0, 0, 0), 'darksteel', 12, (90, 0, 0))
                for y in (-.30, -.62, -.94):
                    lathe([(.050, -.016), (.092, -.016), (.095, 0), (.092, .016), (.050, .016)], (0, y, 0), 'gunmetal', 28, axis='y')
        # sensor mast, lamp, whip aerial and stencils
        with at(0, -.44, .56):
            box(.20, .24, .15, (0, .06, 0), 'gunmetal', b=.018)
            cyl(.052, .06, (-.045, -.07, .08), 'black', axis='y', seg=24)
            ball(.044, (-.045, -.092, .08), 'glass#3a6a9a', s=(1, .5, 1), seg=20, rows=10)
            cyl(.026, .05, (.055, -.07, .10), 'black', axis='y', seg=18)
            cyl(.021, .052, (.055, -.071, .10), 'glow#ff3a2a*1.5', axis='y', seg=16)
            cyl(.018, .05, (.055, -.07, .045), 'glass#6a3a8a', axis='y', seg=16)
        cyl(.055, .05, (.16, .20, .63), 'gunmetal', seg=20)
        lathe([(0, .10), (.030, .095), (.042, .06), (.042, 0)][::-1], (.16, .20, .68), 'glow#ff8a20*1.3', 20)
        rod((-.20, .28, .62), (-.24, .36, 1.45), .008, 'black', .004, 7)
        cyl(.022, .06, (-.20, .28, .62), 'gunmetal', seg=12)
        panel(.44, .22, .02, (0, .668, .33), DK, (0, 0, 180), bolt=.011)
        vent(.30, .13, 5, (0, .685, .33), 'gunmetal', (0, 0, 180))
        tube([(-.18, .05, .64), (-.18, .05, .70), (-.18, .19, .70), (-.18, .19, .64)], .012, 'steel', 7)


@asset('military', 'tower-watch-beacon', TD+' stealth-action rally-and-off-road', 'defence signal lookout')
def _():
    save(1.4)
    B = ('#9a8468', '#b09a7c', '#7e6a54')
    footing(1.30, '#6e6253', 14)
    # tall battered shaft with an outside stair
    lathe([(0, .03), (.92, .03), (.58, 3.30), (0, 3.30)], m='stone#5a4c3e', seg=32)
    lit = ((1.35, -62), (2.05, -118), (2.75, -50), (2.35, 60), (1.6, 150))
    masonry(.98, .64, .06, 3.26, 15, 18, B, holes=[(-90, .30, 0, .72)]+[(a, .13, z, z+.34) for z, a in lit], seed=21, rough=.022)
    ironed(.44, .76, (0, -.90, .08), B)
    rr = lambda z: .98-.34*(z-.06)/3.2
    for z, a in lit:
        with at(rot=(0, 0, a+90)):
            r = rr(z+.2)
            box(.20, .06, .38, (0, -r+.07, z), 'glow#ffb84a*1.1', b=0)
            for x in (-.05, .05):
                box(.014, .02, .38, (x, -r+.03, z), 'blackiron', b=0)
            for zz in (.12, .25):
                box(.20, .02, .014, (0, -r+.03, z+zz), 'blackiron', b=0)
            for s in sides():
                box(.065, .13, .40, (s*.125, -r+.0, z-.01), 'stone#b09a7c', b=.01)
            box(.36, .15, .06, (0, -r-.01, z-.07), 'stone#b09a7c', b=.012)
            for i in range(5):
                an = math.pi*(i+.5)/5
                with at(.125*math.cos(an), -r, z+.375+.10*math.sin(an), (0, 90-math.degrees(an), 0)):
                    box(.075, .13, .085, (0, 0, -.02), 'stone'+B[i % 2], b=.008, taper=.85)
    N = 26
    for i in range(N):
        z = .24+i*.105
        a = -40+i*13.2
        with at(rot=(0, 0, a)):
            r = rr(z)
            extr([(r-.06, -.13), (r+.34, -.13), (r+.36, .13), (r-.06, .13)], .055, (0, 0, z), 'stone'+B[i % 3], 'xy', b=.008)
            if i % 2 == 0:
                rod((r+.31, 0, z), (r+.31, 0, z+.48), .013, 'blackiron', seg=7)
    q = []
    for i in range(0, N, 2):
        z = .24+i*.105
        a = math.radians(-40+i*13.2)
        q.append(((rr(z)+.31)*math.cos(a), (rr(z)+.31)*math.sin(a), z+.48))
    tube(q, .018, 'blackiron', 6, 3)
    z = crown(.66, 3.24, 9, tones=B, h=.26, out=.26, seed=9)
    # timber canopy on braced posts
    for i in ring(4, .62, 45):
        box(.10, .10, 1.10, (0, 0, z), 'walnut', b=.012)
        box(.15, .15, .06, (0, 0, z), 'stone#b09a7c', b=.01)
    for f in range(4):
        with at(rot=(0, 0, 90*f)):
            e = .62*math.sqrt(.5)
            beam((-e-.12, -e, z+1.07), (e+.12, -e, z+1.07), .10, .10, 'walnut')
            for s in sides():
                beam((s*e, -e, z+.74), (s*(e-.28), -e, z+1.04), .055, .055, 'walnut', (0, 1, 0))
    lathe([(.98, 0), (0, .88), (0, .80), (.92, -.02)], (0, 0, z+1.13), 'walnut', 4, rot=(0, 0, 45), soft=10)
    with at(rot=(0, 0, 45)):
        shingles(1.02, z+1.14, .05, z+2.04, 9, .15, ('#3f5a7a', '#4e6c8e', '#334a66'), ns=4, t=.028)
    lathe([(0, 0), (.09, 0), (.07, .07), (.03, .11), (.05, .17), (.02, .22), (.014, .50), (0, .50)], (0, 0, z+1.98), 'brass', 16)
    for a in (0, 90):
        with at(0, 0, z+2.36, (0, 0, a)):
            beam((-.15, 0, 0), (.15, 0, 0), .012, .012, 'brass')
    extr([(-.18, -.02), (.05, -.02), (.05, -.07), (.17, 0), (.05, .07), (.05, .02), (-.18, .02)], .012, (0, 0, z+2.45), 'brass', b=.003)
    # signal fire in an iron cradle
    lathe([(0, 0), (.20, 0), (.20, .03), (.07, .06), (.06, .20), (.20, .30), (.34, .42), (.36, .46), (.32, .46), (.18, .36), (0, .34)], (0, 0, z), 'blackiron', 28, soft=45)
    for i in ring(10, .345):
        tube([(-.06, 0, z+.34), (.005, 0, z+.44), (.01, 0, z+.56), (.05, 0, z+.62)], [.012, .012, .010, .003], 'blackiron', 6)
    for i in range(12):
        a, r = i*2.4, .26*math.sqrt((i+.5)/12)
        rock(.13, .11, .10, (r*math.cos(a), r*math.sin(a), z+.38), 'stone#201a18' if i % 3 else 'glow#ff7a1a*1.5', (0, 0, i*40), seed=i, sub=1)
    flame(.66, .22, (0, 0, z+.42), 5)
    # long pennant hung from the battlement, wood pile at the foot
    f = lambda u, v: (-.17+.34*u, -.95-.02*math.sin(v*9+u*2)*v, 3.62-(1.15+.16*(1-abs(2*u-1)))*v)
    sheet(f, 8, 12, 'paper#a8332a', .008)
    rod((-.22, -.95, 3.62), (.22, -.95, 3.62), .016, 'brass', seg=10)
    with at(1.08, -.62, .02, (0, 0, 35)):
        for r in range(3):
            for i in range(4-r):
                rod((-.22, (i-(3-r)/2)*.135, .07+r*.115), (.22, (i-(3-r)/2)*.135, .07+r*.115), .066, 'wood#5a4636', seg=10)
                for s in sides():
                    cyl(.056, .006, (s*.221, (i-(3-r)/2)*.135, .07+r*.115), 'pine', axis='x', seg=10, b=0)


# ---- insects
IN = 'open-world-adventure monster-collector walking-sim'


def insect(parts, legs=None, m='gloss', lm=None, lr=.02, k=.02, res=44):
    sdf(parts, k, res, m)
    for x, y, z, a, l, h in legs or ():
        for s in sides():
            r = math.radians(a)
            d = np.array([s*math.cos(r), math.sin(r), 0])
            p = np.array([s*x, y, z])
            tube([p, p+d*l*.45+[0, 0, h], p+d*l*.85+[0, 0, -z*.6], p+d*l+[0, 0, -z+lr*.5]], [lr, lr*.9, lr*.6, lr*.4], lm, 7, 2)


@asset('creatures', 'ladybird-red', IN+' virtual-pet', 'insect bug beetle garden')
def _():
    insect([((0, -.32, .2), None, (.16, .13, .12), 0, '#1a1a1e'), ((0, -.02, .16), None, (.3, .36, .1), 0, '#1a1a1e')], [(.18, y, .14, a, .3, .06) for y, a in ((-.18, -35), (0, 5), (.16, 40))], lm='gloss#1a1a1e')
    for s in sides():
        ball(.34, (s*.006, .02, .15), 'gloss#d02a22', s=(1, 1.12, .82), seg=28, rows=16, lo=0)
        for a, e in ((30, 62), (75, 48), (110, 25), (140, 58), (35, 25)):
            t, p = math.radians(a-90), math.radians(e)
            n = np.array([s*math.cos(p)*abs(math.cos(t)), 1.12*math.cos(p)*math.sin(t), .82*math.sin(p)])
            ball(.052, tuple(n*.335+[0, .02, .15]), 'gloss#1a1a1e', s=(1, 1, .5), rot=(0, s*(90-e), 0), seg=12, rows=7)
        ball(.035, (s*.1, -.42, .24), 'white', seg=10, rows=7); ball(.018, (s*.105, -.45, .245), 'black', seg=8, rows=6)
        tube([(s*.05, -.42, .28), (s*.1, -.52, .37), (s*.16, -.56, .36)], [.01, .008, .015], 'gloss#1a1a1e', 6)
    box(.012, .7, .012, (0, .03, .425), 'gloss#1a1a1e')


@asset('creatures', 'honey-bee', IN+' farming-sim', 'insect bug flying')
def _():
    insect([((0, -.3, .4), None, (.13, .11, .13), 0, '#2a1c14'), ((0, -.08, .42), None, (.16, .17, .16), 0, '#c8902a')], [(.08, y, .32, a, .24, .02) for y, a in ((-.16, -40), (-.06, 0), (.04, 40))], 'fur', 'gloss#1f1612', .014)
    for i in range(6):
        y = .1+i*.07
        r = (.13, .165, .175, .16, .125, .07)[i]
        ball(r, (0, y, .4-.012*i), 'fur#e8aa2a' if i % 2 == 0 else 'fur#241812', s=(1, .42, .95), seg=20, rows=12)
    lathe([(.02, 0), (0, .09)], (0, .5, .33), 'gloss#1f1612', 8, (-100, 0, 0))
    for s in sides():
        ball(.07, (s*.095, -.34, .43), 'gloss#15100d', s=(.7, .9, 1.2), seg=12, rows=9); tube([(s*.04, -.38, .48), (s*.07, -.46, .56), (s*.09, -.55, .53)], .01, 'gloss#1f1612', 6)
        for l, w, a, y in ((.5, .2, 22, -.08), (.34, .15, 46, .03)):
            leaf(l, w, (s*.07, y, .56), 'glass#dcecf4', (0, -24, a if s > 0 else 180-a), t=.004, droop=.1, fold=.05, shape=.65)


@asset('creatures', 'butterfly-monarch', IN, 'insect bug flying garden')
def _():
    with at(0, 0, .28):
        tube([(0, -.16, .02), (0, -.05, .03), (0, .06, .01), (0, .22, -.03)], [.03, .034, .024, .012], 'fur#1f1a18', 10, 4); ball(.034, (0, -.18, .03), 'fur#1f1a18')
        for s in sides():
            tube([(s*.015, -.2, .05), (s*.06, -.31, .11), (s*.09, -.37, .11)], [.004, .003, .008], 'black', 5)
            with node('wing_l' if s > 0 else 'wing_r', s*.015, 0, .03, (0, -s*28, 0)):
                for P, o in (([(0, -.06), (.2, -.3), (.42, -.36), (.45, -.25), (.32, -.05), (.05, .02)], .0), ([(0, .0), (.2, -.03), (.36, .08), (.33, .24), (.18, .3), (.05, .14)], .004)):
                    q = spline(P, 4, True)*[s, 1]
                    q = q if area2(q) > 0 else q[::-1]
                    extr(q, .006, (0, 0, -o), 'cloth#1c1715', 'xy', b=0)
                    c = q.mean(0)
                    for i in range(5):
                        a = np.array(P[0], float)*[s, 1]
                        e = [spline(P, 4, True)[int((.16+.165*i)*len(q))+k*2-1]*[s, 1] for k in range(2)]
                        t = np.array([a+(e[0]-a)*.25, a+(e[0]-a)*.82, a+(e[1]-a)*.82])
                        t = t if area2(t) > 0 else t[::-1]
                        extr(t, .009, (0, 0, -o-.0015), 'cloth#e8812a', 'xy', b=0)
                    for i in range(2, len(q), 2):
                        p = c+(q[i]-c)*.93
                        cyl(.007, .012, (p[0], p[1], -o-.003), 'white', seg=8)


@asset('creatures', 'ant-soldier', IN+' colony-sim', 'insect bug')
def _():
    c = '#7a2f1c'
    insect([((0, -.42, .3), None, (.15, .15, .12), 0, c), ((0, -.2, .28), (0, -.02, .26), .07, .06, c), ((0, .08, .25), None, (.04, .04, .05), 0, c), ((0, .32, .27), None, (.16, .24, .15), 0, '#5a2014')], [(.05, y, .26, a, .42, .12) for y, a in ((-.2, -38), (-.1, 0), (0, 36))], lm='gloss'+c, lr=.018, k=.015, res=56)
    for s in sides():
        ball(.03, (s*.11, -.47, .36), 'gloss#120c0a', seg=10, rows=7); tube([(s*.05, -.54, .35), (s*.13, -.66, .48), (s*.17, -.84, .42)], [.011, .01, .008], 'gloss'+c, 6, 0)
        tube([(s*.06, -.55, .26), (s*.12, -.66, .25), (s*.03, -.74, .25)], [.024, .02, .003], 'gloss#3a150c', 7)


@asset('creatures', 'stag-beetle', IN+' auto-battler', 'insect bug horned')
def _():
    c = 'gloss#2f1f2a'
    insect([((0, -.4, .2), None, (.17, .12, .09), 0, '#241820'), ((0, -.2, .21), None, (.23, .14, .12), 0, '#2f1f2a'), ((0, .16, .16), None, (.22, .34, .09), 0, '#241820')], [(.16, y, .16, a, .34, .08) for y, a in ((-.2, -35), (.02, 8), (.2, 42))], lm=c, lr=.022)
    for s in sides():
        ball(.24, (s*.01, .17, .17), c, s=(1.02, 1.5, .62), seg=26, rows=14, lo=0)
        tube([(s*.09, -.48, .2), (s*.22, -.64, .22), (s*.2, -.84, .25), (s*.05, -.95, .26)], [.04, .038, .028, .005], c, 9); tube([(s*.2, -.72, .23), (s*.11, -.74, .24)], [.022, .003], c, 7, 0)
        ball(.024, (s*.15, -.45, .24), 'gloss#0d0a0c', seg=10, rows=7)
    box(.008, .62, .01, (0, .2, .316), 'black')


@asset('creatures', 'dragonfly-blue', IN, 'insect bug flying pond')
def _():
    c = 'gloss#2a7ab8'
    with at(0, 0, .3):
        ball(.07, (0, -.2, .02), 'gloss#1f4a5a', s=(1.2, .8, .9)); ball(.08, (0, -.04, .02), c, s=(.85, 1.5, 1))
        P = [(0, .06+.075*i, .02+.002*i) for i in range(11)]
        tube(P, [.032, .026, .024, .024, .025, .026, .026, .025, .025, .022, .012], c, 10, 0)
        for i in range(1, 10):
            torus(.0255, .003, P[i], 'black', axis='y', seg=14, seg2=5)
        for s in sides():
            ball(.05, (s*.055, -.225, .035), 'gem#2fc0a0', seg=14, rows=10)
            for y, a, l in ((-.08, -8, .62), (.02, 12, .56)):
                leaf(l, .13, (s*.035, y, .09), 'glass#cfe6f0', (0, -5, a if s > 0 else 180-a), t=.003, droop=.03, fold=.03, shape=.7)
                r = math.radians(a)
                ball(.016, (s*(.035+l*.86*math.cos(r)), y+l*.86*math.sin(r)-.03, .125), 'black', s=(1.6, .6, .4), seg=8, rows=5)
            for y in (-.13, -.08, -.03):
                tube([(s*.03, y, -.02), (s*.09, y-.05, -.09), (s*.07, y-.06, -.2)], [.008, .006, .003], 'black', 5, 0)


@asset('creatures', 'snail-garden', IN+' virtual-pet', 'mollusc shell slow')
def _():
    sdf([((0, -.4, .09), (0, .35, .05), .085, .04, '#c8a878'), ((0, -.4, .09), (0, -.5, .2), .075, .06, '#c8a878')], .03, 38, 'skin')
    P, R = [], []
    for t in np.linspace(0, 1, 70):
        a, r = t*TAU*2.6, .23*(1-t)**1.15+.012
        P.append((.0+.09*t, .02+r*math.cos(a-1.9), .31+r*math.sin(a-1.9))); R.append(.13*(1-t)**1.1+.012)
    for s in sides():
        tube([(x*s, y, z) for x, y, z in P], R, 'gloss#a8683a', 14, 0)
        tube([(x*s+s*r*.8, y, z) for (x, y, z), r in zip(P, R)], [r*.28 for r in R], 'gloss#6a3a1e', 7, 0)
    for s in sides():
        tube([(s*.035, -.52, .24), (s*.06, -.56, .34), (s*.075, -.58, .41)], [.016, .011, .01], 'skin#c8a878', 8); ball(.02, (s*.075, -.58, .42), 'gloss#1c1410', seg=10, rows=8)
        tube([(s*.03, -.56, .17), (s*.045, -.61, .16)], [.012, .006], 'skin#c8a878', 7, 0)


@asset('creatures', 'caterpillar-striped', IN+' virtual-pet', 'insect bug larva')
def _():
    n = 11
    for i in range(n):
        y = -.42+i*.085
        z = .1+.1*max(0, math.sin((i-1.5)/7*math.pi))**2
        r = .088 if 0 < i < n-1 else .08
        ball(r, (0, y, z), 'fur#8ac83a' if i % 2 else 'fur#f0d43a', s=(1, .72, 1), seg=18, rows=12)
        if i > 0 and i not in (4, 5, 6):
            for s in sides():
                rod((s*.05, y, z-.05), (s*.065, y, z-.1), .016, 'gloss#2a2420', .009, 7)
        if i > 0:
            for s in sides():
                ball(.016, (s*.075, y, z+.045), 'gloss#e0502a', seg=8, rows=6)
                rod((s*.03, y, z+r*.9), (s*.05, y, z+r*1.35), .003, 'fur#2a2420', .001, 4)
    ball(.1, (0, -.49, .125), 'fur#d0402a', seg=22, rows=14)
    for s in sides():
        ball(.03, (s*.045, -.57, .155), 'white', seg=12, rows=8); ball(.017, (s*.048, -.592, .158), 'black', seg=10, rows=7); tube([(s*.03, -.5, .21), (s*.05, -.52, .29), (s*.08, -.55, .32)], [.007, .005, .012], 'gloss#2a2420', 6)


@asset('creatures', 'scorpion-desert', IN+' survival-crafting', 'arachnid sand venom')
def _():
    c = '#b8863a'
    insect([((0, -.24, .16), None, (.13, .13, .07), 0, c), ((0, .02, .16), None, (.15, .22, .08), 0, c)], [(.11, y, .15, a, .4, .12) for y, a in ((-.2, -30), (-.1, -8), (.02, 16), (.12, 40))], lm='gloss'+c, lr=.018)
    for i in range(5):
        torus(.146-.012*abs(i-2), .007, (0, -.1+i*.07, .155), 'gloss#8a5f24', axis='y', seg=20, seg2=5, arc_=360)
    P = spline([(0, .2, .17), (0, .42, .22), (0, .56, .42), (0, .5, .66), (0, .28, .78), (0, .1, .74)], 1)
    for i, (y, z) in enumerate(((.26, .175), (.37, .2), (.47, .27), (.53, .37), (.53, .48), (.48, .58), (.39, .65))):
        ball(.062-.002*i, (0, y, z), 'gloss'+c, seg=16, rows=11)
    ball(.055, (0, .28, .68), 'gloss#8a5f24'); tube([(0, .26, .7), (0, .17, .72), (0, .12, .64)], [.03, .018, .002], 'gloss#4a2f14', 8)
    for s in sides():
        tube([(s*.09, -.32, .15), (s*.26, -.42, .2), (s*.26, -.58, .18)], [.028, .034, .028], 'gloss'+c, 9); ball(.075, (s*.25, -.66, .18), 'gloss'+c, s=(.8, 1.25, .7), seg=16, rows=10)
        for q in sides():
            tube([(s*.25+q*.035, -.72, .18), (s*.24+q*.055, -.82, .18), (s*.24+q*.008, -.92, .18)], [.028, .02, .003], 'gloss'+c, 8)
        ball(.014, (s*.03, -.34, .215), 'gloss#0d0a08', seg=8, rows=6)


@asset('creatures', 'moth-luna', IN, 'insect bug flying night')
def _():
    with at(0, 0, .3):
        ball(.05, (0, 0, .02), 'fur#f4f0e4', s=(1, 2.2, .95)); ball(.036, (0, -.13, .025), 'fur#f4f0e4')
        for s in sides():
            plume([(s*.02, -.16, .04), (s*.07, -.24, .07), (s*.13, -.29, .08)], .04, 9, 'fur', ('#c8a04a', '#e0c06a'), .006, .2, .1, (.004, .002), 'fur#c8a04a')
            with node('wing_l' if s > 0 else 'wing_r', s*.03, 0, .035, (0, -s*8, 0)):
                for P, o in (([(0, -.09), (.22, -.24), (.46, -.25), (.42, -.1), (.3, .04), (.03, .04)], 0), ([(0, .0), (.22, .0), (.26, .13), (.16, .3), (.14, .5), (.2, .66), (.12, .66), (.07, .46), (.03, .2)], .005)):
                    q = spline(P, 4, True)*[s, 1]
                    extr(q if s > 0 else q[::-1], .006, (0, 0, -o), 'cloth#a8d8a8', 'xy', b=0)
                tube([(0, -.092, .004), (s*.22, -.243, .004), (s*.46, -.252, .004)], [.012, .009, .004], 'cloth#8a4a6a', 6)
                for x, y in ((.27, -.13), (.17, .1)):
                    cyl(.022, .008, (s*x, y, -.001 if y < 0 else -.006), 'cloth#e8c84a', seg=16); cyl(.011, .0115, (s*x, y, -.0027 if y < 0 else -.0077), 'cloth#5a2a3a', seg=12)


# ---- landforms
LAND = WILD+' god-game'


@asset('nature', 'cliff-face-granite', LAND, 'rock terrain mountain')
def _():
    for i in range(8):
        x = -2.4+i*.67
        rock(rand(.9, 1.3), rand(1.0, 1.6), rand(2.4, 3.9), (x, rand(-.1, .35), 0), 'granite', (0, 0, rand(-20, 20)), cuts=18)
    for i in range(8):
        rock(rand(.4, .9), rand(.4, .8), rand(.25, .7), (-2.6+i*.72+rand(-.2, .2), -.75-rand(0, .4), 0), 'granite', cuts=16, sub=2)
    for i in range(7):
        tuft(26, .24, .02, .1, at_=(-2.1+i*.7, -.75+rand(-.2, .1), .05))


@asset('nature', 'rock-arch-desert', LAND, 'sandstone terrain canyon')
def _():
    def f(z):
        return 'stone'+('#c87a4a', '#b8683c', '#d8946a')[z % 3]
    q = [(-2.3, 0, 0), (-2.2, 0, 1.2), (-1.7, .1, 2.3), (-.6, .1, 3.0), (.7, 0, 3.0), (1.7, 0, 2.2), (2.0, 0, 1.1), (2.1, 0, 0)]
    P = []
    sp = spline(q, 3)
    r = np.interp(np.linspace(0, 1, len(sp)), [0, .2, .5, .8, 1], [.95, .62, .42, .6, .85])
    for i in range(len(sp)-1):
        P.append((tuple(sp[i]), tuple(sp[i+1]), r[i], r[i+1], ('#c87a4a', '#b8683c', '#d8946a')[int(sp[i][2]*2.4) % 3]))
    sdf(P+[((-2.6, .1, .2), None, (1.0, .9, .5), 0, '#b8683c'), ((2.4, 0, .15), None, (.9, .85, .45), 0, '#b8683c')], .18, 46, 'stone', cuts=[((0, 0, -2), None, (9, 9, 2.02))])
    for i in range(7):
        rock(rand(.3, .6), rand(.3, .5), rand(.2, .4), (-1.8+i*.6, -.9+rand(-.2, .2), 0), f(i))


@asset('nature', 'river-rocks-stream', LAND+' fishing', 'water creek terrain')
def _():
    sheet(lambda u, v: ((u-.5)*3.2, (v-.5)*2.6, .05+.16*abs(2*u-1)**2+.02*math.sin(u*14+v*9)), 22, 14, 'soil#6a5a44', .08)
    sheet(lambda u, v: ((u-.5)*1.9+.2*math.sin(v*5), (v-.5)*2.58, .15+.01*math.sin(u*9+v*20)), 16, 24, 'liquid#5fa8c0', .02)
    for i in range(22):
        x, y = rand(-1.4, 1.4), rand(-1.1, 1.1)
        k = rand(.14, .42)
        blob(k*.55, (x, y, .12), 'stone'+pick('#8d8a83', '#6f7276', '#a39a8a'), (1.2, 1, .6), (0, 0, rand(0, 90)), n=.08, sub=2)
    for i in range(12):
        s = -1 if i % 2 else 1
        tuft(22, .3, .018, .08, at_=(s*rand(1.15, 1.5), rand(-1.2, 1.2), .12))


@asset('nature', 'waterfall-cliff', LAND, 'water rock terrain')
def _():
    for i in range(7):
        x = (i-3)*.75
        rock(1.25, 1.4, 3.2 if 1 < i < 5 else rand(3.4, 4.3), (x, .5+(.25 if 1 < i < 5 else rand(-.2, .1)), 0), 'stone#6f7370', (0, 0, rand(-15, 15)), cuts=18)
    for k, (x, w) in enumerate(((-.35, .55), (.2, .7), (.65, .4))):
        sheet(lambda u, v: (x+(u-.5)*w*(1+.2*v)+.03*math.sin(v*11+k), .35-.75*min(1, v*7)**.6-.12*v-.04*math.sin(u*9+k*2)-.03*k, 3.15*(1-max(0, v-.08)/.92)+.05), 10, 18, 'liquid#9fd4e4', .03)
    lathe([(0, .02), (2.1, .02), (2.2, .12), (1.9, .16), (0, .16)], (0, -1.0, 0), 'liquid#4f9ab8', 30, flute=(5, .05))
    for i in range(15):
        a = math.pi*(1.0+i/14)
        rock(rand(.3, .55), rand(.3, .5), rand(.22, .4), (2.15*math.cos(a), -1.0+1.9*math.sin(a), 0), 'stone#6f7370', (0, 0, i*31), sub=2)
    for i in range(18):
        ball(rand(.08, .2), (rand(-.7, .9), rand(-.75, -.45), rand(.14, .28)), 'snow', s=(1, 1, .6), seg=8, rows=5)
    for i in range(5):
        blob(.35, (rand(-2.4, 2.4), .1, rand(3.0, 3.6)), 'leaf', (1, 1, .22), n=.18, freq=4, sub=2, tint=('#3f5f26', '#86a443'))


@asset('nature', 'crater-meteor', LAND+' space-exploration colony-sim', 'impact terrain space rock')
def _():
    sheet(lambda u, v: ((lambda r, a: (r*math.cos(a), r*math.sin(a), .02+np.interp(r, [0, .8, 1.35, 1.6, 1.9, 2.6], [.02, .08, .5, .95, .72, .03])*(1+.13*math.sin(a*5)+.07*math.sin(a*11))))(.03+2.57*v, u*TAU)), 56, 18, 'soil#6a5648', 0)
    with at(.0, 0, .02):
        blob(.55, (0, 0, .35), 'stone#3a3432', (1.1, 1, .85), n=.2, freq=2.4)
        for i in range(12):
            a, e = i*2.4, -.2+1.3*(i/12)
            ball(rand(.05, .1), (.56*math.cos(a)*math.cos(e), .52*math.sin(a)*math.cos(e), .36+.46*math.sin(e)), 'glow#ff6a1f*1.4', seg=10, rows=7)
    for i in range(16):
        a, r = i*2.4, rand(1.0, 2.4)
        rock(rand(.1, .28), rand(.1, .25), rand(.08, .2), (r*math.cos(a), r*math.sin(a), np.interp(r, [0, .8, 1.35, 1.6, 1.9, 2.6], [.02, .08, .5, .92, .7, .02])), 'stone#4a423c', sub=1)


@asset('nature', 'ice-formation-spikes', LAND, 'snow frozen crystal arctic')
def _():
    lathe([(0, 0), (1.4, 0), (1.3, .1), (.9, .24), (0, .34)], m='snow', seg=26, flute=(5, .08), sm=2)
    for i in range(15):
        a, r = i*2.4, .85*math.sqrt(i/15)
        k = 1-r*.7
        crystal(.22*k+.05, rand(1.3, 2.1)*k, (r*math.cos(a), r*math.sin(a), .1), pick('gem#a8dcf0', 'gem#c4ecf8', 'gem#8accec'), (-28*r*math.sin(a), 28*r*math.cos(a), i*31), n=5)
    for i in range(8):
        a = i*.8+.3
        ball(rand(.12, .22), (1.05*math.cos(a), 1.05*math.sin(a), .1), 'snow', s=(1.2, 1, .7), seg=14, rows=8)


@asset('nature', 'volcano-lava-small', LAND, 'mountain fire terrain diorama')
def _():
    sheet(lambda u, v: ((lambda r, a: (r*math.cos(a), r*math.sin(a), max(0, 2.6*(1-(r/2.6)**.62)*1.35 if r > .42 else 1.45+(r/.42)*.02)*(1+.05*math.sin(a*7+r*3))+.03*math.sin(a*13)))(.02+2.55*v, u*TAU)), 60, 26, 'stone#4a3f3c', 0)
    cyl(.42, .05, (0, 0, 1.42), 'glow#ff6a1a*1.6', seg=24)
    for a0, l in ((-1.75, 1.0), (-.6, .7), (2.4, .85), (.9, .5)):
        q = []
        for t in np.linspace(.36, .42+1.95*l, 14):
            a = a0+.14*math.sin(t*5)
            q.append((t*math.cos(a), t*math.sin(a), max(0, 2.6*(1-(t/2.6)**.62)*1.35 if t > .42 else 1.5)*(1+.05*math.sin(a*7+t*3))+.0))
        tube(q, [.09, .13, .12, .1, .05], 'glow#ff5a14*1.4', 8, 0, flat=.5)
    for i in range(7):
        blob(.2+.06*i, (.05*math.sin(i*2), .04*math.cos(i), 1.75+i*.27), 'plaster#6a625f', n=.22, freq=3, sub=2)
    for i in range(8):
        rock(.3, .26, .2, (2.3*math.cos(i*.8), 2.3*math.sin(i*.8), 0), 'stone#3a3230', sub=1)


@asset('nature', 'floating-island-grass', LAND+' 3d-platformer', 'sky terrain fantasy')
def _():
    with at(0, 0, 2.2):
        lathe([(0, -2.0), (.25, -1.7), (.5, -1.2), (1.0, -.75), (1.35, -.3), (1.5, 0), (0, .02)], m='stone#7a6a58', seg=22, flute=(5, .09), sm=2)
        for i in range(11):
            a, r = i*2.4, rand(.4, 1.2)
            rock(.5, .5, rand(.5, 1.0), (r*math.cos(a), r*math.sin(a), -.35-1.1*(1-r/1.3)-.5), 'stone#7a6a58', sub=2)
        lathe([(0, -.1), (1.5, -.12), (1.6, .02), (1.5, .14), (0, .2)], m='leaf#6fae3f', seg=30, flute=(7, .035))
        for i in ring(20, 1.5):
            blob(.17, (0, 0, -.04), 'leaf', (1, 1, 1.3), n=.2, sub=1, tint=('#4f8a2f', '#8ac04f'))
        for i in range(14):
            a, r = i*2.4, 1.3*math.sqrt(rand(.05, 1))
            tuft(16, .2, .02, .06, at_=(r*math.cos(a), r*math.sin(a), .16))
        t = branches(.9, .1, 1, 5, at_=(.4, .3, .15)); foliage([(np.add(p, (.4, .3, .15)), d) for p, d in t], .36, 60, .16, .09)
        rock(.4, .35, .3, (-.6, -.3, .14))
        for i in range(5):
            x, y = rand(-1, .2), rand(-1.0, -.4)
            ball(.035, (x, y, .3), 'leaf'+pick('#f0d04a', '#e86a8a', '#ffffff'), seg=8, rows=5); rod((x, y, .15), (x, y, .3), .006, 'leaf', seg=5)


@asset('nature', 'cave-entrance', LAND+' dungeon-crawler', 'rock terrain dark tunnel')
def _():
    carve(lambda: blob(2.0, (0, .8, .7), 'stone#77756e', (1.25, .85, 1.05), n=.16, freq=1.6), lambda: ball(1.0, (0, -.5, .55), 'stone#3a3836', s=(.85, 1.9, 1.35), seg=22, rows=14), lambda: box(9, 9, 4, (0, 0, -4), 'stone#77756e', b=0))
    for i in range(6):
        a = math.pi*(.12+.76*i/5)
        rock(.6, .7, .6, (1.15*math.cos(a), -.72, .35+1.32*math.sin(a)-.25), 'stone#8a877e', (0, 0, i*40), sub=2)
    for x, l in ((-.45, .5), (-.1, .32), (.3, .55), (.55, .3)):
        lathe([(.09, 0), (.04, -l*.6), (0, -l)], (x, -.45, 1.75-abs(x)*.5), 'stone#8a877e', 7)
    for i in range(9):
        s = -1 if i % 2 else 1
        rock(rand(.3, .7), rand(.3, .6), rand(.2, .5), (s*rand(1.0, 2.3), -1.05-rand(0, .5), 0), 'stone#77756e', sub=2)
    for i in range(8):
        moss(rand(.25, .45), (rand(-1.6, 1.6), .5+rand(-.4, .5), 2.55-abs(rand(0, .3))), (1.3, 1, .3))


@asset('nature', 'stalagmites-cave-glow', LAND+' dungeon-crawler metroidvania', 'underground mushroom crystal')
def _():
    lathe([(0, 0), (1.2, 0), (1.1, .1), (.6, .18), (0, .2)], m='stone#5a5860', seg=22, flute=(4, .08))
    for i in range(12):
        a, r = i*2.4, .95*math.sqrt(i/12)
        h = rand(.7, 1.7)*(1-r*.6)
        lathe([(0, 0), (.2, 0), (.14, h*.2), (.1, h*.5), (.05, h*.8), (0, h)], (r*math.cos(a), r*math.sin(a), .06), 'stone#6a6872', 12, sm=2, flute=(5, .08))
    for i in range(7):
        a = i*.95+.3
        x, y = .95*math.cos(a), .95*math.sin(a)
        rod((x, y, .1), (x, y, .3), .022, 'leaf#b8e0d8'); lathe([(0, .08), (.05, .06), (.09, 0), (0, .015)][::-1], (x, y, .28), 'glow#3fd8c0*.9', 14)
    for i in range(3):
        crystal(.07, rand(.3, .5), (-.5+i*.1, -.7+i*.04, .1), 'gem#7a5af0', (0, (i-1)*24, 0))
