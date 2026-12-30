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
    rich(2.5)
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
    rich(1.9)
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
    rich(1.0)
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
    rich(4.4)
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
    rich(1.9)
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
    rich(3.3)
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
    rich(1.4)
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


def bugleg(P, r, m, spines=0, claw=True, hair=None):
    """Jointed leg through hip, knee, ankle and toe with a swollen thigh, barbed shin and hooked foot."""
    a, b, c, d = (np.array(p, float) for p in P)
    ball(r*1.25, a, m, seg=12, rows=8)
    up = lambda p, q, t, h: p+(q-p)*t+np.array([0, 0, h])
    L = np.linalg.norm(b-a)
    tube([a, up(a, b, .35, L*.05), up(a, b, .75, L*.04), b], [r*.8, r*1.25, r*1.0, r*.72], m, 9, 3)
    ball(r*.80, b, m, seg=10, rows=7)
    tube([b, up(b, c, .5, 0), c], [r*.62, r*.60, r*.42], m, 8, 2)
    n = 5
    for i in range(n):
        p, q = c+(d-c)*i/n, c+(d-c)*(i+.92)/n
        lathe_between(p, q, r*.36*(1-.08*i), r*.44*(1-.08*i), m)
    if claw:
        f = (d-c)/max(1e-9, np.linalg.norm(d-c))
        s = np.cross(f, (0, 0, 1))
        for e in sides():
            tube([d, d+f*r*1.1+s*e*r*.7, d+f*r*1.5+s*e*r*.9-np.array([0, 0, r*.5])], [r*.26, r*.18, r*.03], m, 5, 0)
    for i in range(spines):
        t = (i+1)/(spines+1)
        p = b+(c-b)*t
        o = np.cross(c-b, (0, 0, 1))
        o = o/np.linalg.norm(o)*(1 if i % 2 else -1)
        e = p+o*r*1.5+(c-b)/np.linalg.norm(c-b)*r*1.2
        tube([p, e], [r*.22, r*.02], m, 5, 0)


def lathe_between(p, q, r0, r1, m, seg=8):
    p, q = np.asarray(p, float), np.asarray(q, float)
    tube([p, p+(q-p)*.55, q], [r0*.8, r1, r1*.75], m, seg, 0)


def fuzz(P, N, L, tones, w=.10, m='fur', seed=1, lay=(0, 0, 0), curl=.25):
    """Coat of separate tapering hairs. P, N are roots and normals, L the hair length."""
    g = np.random.default_rng(seed)
    P, N = np.asarray(P, float), np.asarray(N, float)
    V, F, T, Q = [], [], [], []
    for p, n in zip(P, N):
        Q += [n]*4
        d = n+np.asarray(lay)+g.normal(0, curl, 3)
        d /= np.linalg.norm(d)
        s = np.cross(d, g.normal(size=3))
        s /= np.linalg.norm(s)
        l = L*g.uniform(.65, 1.25)
        c = tones(p) if callable(tones) else tones[g.integers(len(tones))]
        c = np.asarray(lin(c) if isinstance(c, str) else c)*g.uniform(.8, 1.2)
        k = len(V)
        u = np.cross(d, s)
        for i in range(3):
            a = i*TAU/3
            V.append(p-n*L*.08+(s*math.cos(a)+u*math.sin(a))*l*w)
            T.append(c*.72)
        V.append(p+d*l)
        T.append(c*1.15)
        F += [(k, k+1, k+3), (k+1, k+2, k+3), (k+2, k, k+3)]
    if S.size and S.lean > 1.6:
        n = int(len(P)*1.6/S.lean)
        F, V, T, Q = F[:n*3], V[:n*4], T[:n*4], Q[:n*4]
    emit(np.array(V), np.array(F), m+'#ffffff', soft=70, tint=np.clip(np.array(T)*1.5, 0, 1), nrm=np.array(Q)/np.linalg.norm(Q, axis=1)[:, None])


def on_ball(n, c, r, zmin=-.4, seed=1):
    """Evenly spread points and normals on an ellipsoid."""
    i = np.arange(n)+.5
    z = zmin+(1-zmin)*(i/n)
    a = i*2.39996+seed
    d = np.c_[np.sqrt(1-z*z)*np.cos(a), np.sqrt(1-z*z)*np.sin(a), z]
    r = np.asarray(r, float)*np.ones(3)
    k = d/r
    return np.asarray(c)+d*r, k/np.linalg.norm(k, axis=1)[:, None]


def bugeye(p, r, m, rot=(0, 0, 0), s=(1, 1, 1), n=60, tone=None):
    """Compound eye: a dome of tiny lenses."""
    with at(*p, rot, s):
        ball(r, (0, 0, 0), m, seg=26, rows=17)
        if n and tone:
            P, N = on_ball(n, (0, 0, 0), r*1.0, -.2)
            V, F = [], []
            for q, d in zip(P, N):
                u = np.cross(d, (0, 0, 1.01))
                u /= max(1e-9, np.linalg.norm(u))
                v = np.cross(d, u)
                k = len(V)
                V += [q+d*r*.05]+[q+(u*math.cos(a)+v*math.sin(a))*r*.085 for a in np.arange(6)*TAU/6]
                F += [(k, k+1+j, k+1+(j+1) % 6) for j in range(6)]
            emit(V, F, tone, soft=20)


def scalewing(out, s, veins, tone, under=None, w=.010, vs=(0, .12, .3, .5, .68, .8, .86, .90, .94, .97, 1), bow=.05, m='cloth~.3', t=.004, ripple=0.):
    """Butterfly wing: outline from the shoulder round to the shoulder, veins as shares of the rim, tone(u, v, k)
    with k = 1 on a vein. Upper and lower faces are coloured separately."""
    P = spline(out, 7)
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    d /= d[-1]
    o = P[0]
    us = [0., .012]
    for i, q in enumerate(veins):
        lo = (veins[i-1] if i else 0)+w*2
        us += list(np.linspace(lo, q-w*2, 5)[1:-1])+[q-w*1.8, q-w*.8, q+w*.8, q+w*1.8]
    us += list(np.linspace(veins[-1]+w*2, .985, 4)[1:])+[1.]
    us = np.array(sorted(us))
    K = lambda u: 1. if min(abs(u-q) for q in veins) < w or u < .012 or u > .984 else 0.
    def f(e):
        def g_(u, v):
            q = np.array([np.interp(u, d, P[:, i]) for i in (0, 1)])
            p = o+(q-o)*v
            z = bow*math.sin(v*math.pi*.75)+ripple*math.sin(u*TAU*len(veins)*.5)*v**2
            return s*p[0], p[1], z-e*t*(1-v**6)
        return g_
    under = under or (lambda u, v, k: tone(u, v, k)*.6+.25)
    toned(f(0), 0, 0, m, lambda u, v: tone(u, v, K(u)), us=us, vs=np.array(vs), flip=s < 0)
    toned(f(1), 0, 0, m, lambda u, v: under(u, v, K(u)), us=us, vs=np.array(vs), flip=s > 0)


def netwing(L, w, s, at_, rot, m='glass#dcecf4', vein='gloss#3a2a1c', r=.0028, stigma=None, cells=9, sweep_=.12, tip=.72):
    """Clear insect wing with a net of raised veins, growing along s X."""
    with at(*at_, rot):
        up = lambda t: w*.42*max(0, math.sin(math.pi*min(1, t**.8)))**.6*(.55+.45*t)
        dn = lambda t: -w*.62*max(0, math.sin(math.pi*min(1, t**tip)))**.75*(.6+.4*t)
        f = lambda u, v: (s*L*(.01+.98*u), sweep_*L*u*u*.3+dn(u)+(up(u)-dn(u))*v, .02*L*math.sin(u*3)+.006*L*math.sin(v*TAU*1.5))
        sheet(f, 14, 5, m, 0)
        P = lambda q: [f(u, v) for u, v in q]
        T_ = np.linspace(.0, 1, 15)
        tube(P([(t, 1) for t in T_]), [r*1.9*(1-.5*t) for t in T_], vein, 6, 0)
        tube(P([(t, 0) for t in T_]), r*.8, vein, 5, 0)
        for v0, v1 in ((.82, .88), (.62, .66), (.44, .40), (.24, .18)):
            tube(P([(t, v0+(v1-v0)*t) for t in np.linspace(.02, .985, 11)]), [r*1.1*(1-.55*t) for t in np.linspace(0, 1, 11)], vein, 5, 0)
        V = [1., .85, .64, .42, .21, 0.]
        for j in range(5):
            for i in range(cells):
                u = (i+.6+.45*(j % 2))/(cells+.6)
                if u < .97:
                    tube(P([(u, V[j]), (u+.012, V[j+1])]), r*.55, vein, 4, 0)
        if stigma:
            a = [f(u, v) for u, v in ((.84, .995), (.90, .995), (.90, .87), (.84, .87))]
            hull([(x, y, z+e) for x, y, z in a for e in (-.003, .003)], stigma)


@asset('creatures', 'ladybird-red', IN+' virtual-pet', 'insect bug beetle garden')
def _():
    k, red = 'gloss#1a1a1e', '#d4281e'
    # belly, thorax and head
    sculpt([ell((0, .03, .115), (.28, .36, .075), '#1f1c1e'), ell((0, -.30, .15), (.20, .12, .12), '#141416')], .03, .02, 'gloss', base='#1a1a1e')
    # two shells parted a touch at the back, folded wings showing between
    spots = [((.17, -.10), .062), ((.20, .10), .058), ((.075, .06), .050), ((.13, .24), .050), ((.05, -.27), .042)]
    for s in sides():
        def f(u, v):
            # u from the spine to the rim, v from front to back
            y = -math.cos(math.pi*v)
            c = max(0, 1-y*y)**.5
            a = u*math.pi/2*1.12
            x = .335*c*math.sin(a)+.006+.022*max(0, v-.35)**1.2
            return s*x, .035+.385*y, .125+.29*c**.92*math.cos(a)
        def tone(u, v):
            q = blend('#8e140e', red, .35+.65*max(0, math.cos(u*1.5)))
            if u < .02 or u > .985:
                q = q*.45
            return q
        toned(f, 30, 40, 'gloss', tone, flip=s < 0, soft=80)
        def lay(x, y, up):
            v = math.acos(np.clip((.035-y)/.385, -1, 1))/math.pi
            c = max(1e-6, 1-math.cos(math.pi*v)**2)**.5
            a = math.asin(np.clip((x-.006-.022*max(0, v-.35)**1.2)/(.335*c), .02, .985))
            p = np.array(f(a/(math.pi/2*1.12), v))
            n = np.array((p[0]/.335**2, (y-.035)/.385**2, (p[2]-.125)/.29**2))
            return p+n/np.linalg.norm(n)*up
        for (x, y), r_ in spots:
            V = [lay(x, y, .0042)]+[lay(x+r_*q*math.cos(a)*(1+.05*math.sin(3*a+x*40)), y+r_*q*math.sin(a), e) for q, e in ((.4, .0042), (.75, .0040), (.96, .0030), (1.0, -.002)) for a in np.arange(26)*TAU/26]
            F = [(0, 1+i, 1+(i+1) % 26) for i in range(26)]+[t for k_ in range(3) for i in range(26) for t in ((1+k_*26+i, 27+k_*26+i, 27+k_*26+(i+1) % 26), (1+k_*26+i, 27+k_*26+(i+1) % 26, 1+k_*26+(i+1) % 26))]
            emit(V, F if s > 0 else np.array(F)[:, ::-1], 'gloss#17161a', soft=80)
        toned(lambda u, v: tuple(np.array(f(u, v))-np.array((0, 0, .010))), 8, 12, 'gloss', lambda u, v: blend('#3a1210', '#3a1210', 0), flip=s > 0)
        sheet(lambda u, v: (s*(.02+.13*u*(1-v*.6)), .30+.20*v, .20-.09*v+.02*u), 5, 6, 'glass#c8a878', .004)
    # triangle plate, collar shield with white cheeks
    hull([(-.045, -.335, .245), (.045, -.335, .245), (0, -.265, .335), (0, -.25, .30), (0, -.34, .22)], k)
    def shield(u, v):
        a = (u-.5)*math.pi*1.02
        return .245*math.sin(a)*(.80+.20*v), -.335-.125*math.cos(a)*.35+.09*v-.10*(1-v), .135+.155*max(0, math.cos(a))**.8*(.55+.45*v)
    def cheeks(u, v):
        w = np.clip((abs(u-.5)-.28)/.03, 0, 1)*np.clip((.92-v)/.05, 0, 1)
        return np.array(lin('#1b1b1f'))*(1-w)+np.array(lin('#f2ecdc'))*w
    toned(shield, 48, 12, 'gloss', cheeks, flip=False)
    sculpt([ell((0, -.465, .155), (.105, .075, .075), '#18181b'), ell((0, -.525, .125), (.05, .035, .03), '#2a2224'), cone((-.03, -.545, .115), (-.012, -.585, .10), .014, .006, '#3a2a22'), cone((.03, -.545, .115), (.012, -.585, .10), .014, .006, '#3a2a22')], .02, .012, 'gloss')
    for s in sides():
        bugeye((s*.090, -.485, .180), .036, 'gloss#0e0e12', (0, s*35, 0), (1, 1, .85), 40, 'gloss#3a3a48')
        ball(.022, (s*.050, -.505, .205), 'white', s=(1.3, .8, .5), rot=(25, s*20, 0), seg=14, rows=8)
        q = spline([(s*.055, -.525, .185), (s*.10, -.60, .235), (s*.16, -.645, .24), (s*.20, -.665, .22)], 3)
        tube(q, .0075, 'gloss#3a2a1e', 7, 0)
        for i, p in enumerate(q[2::2]):
            ball(.0105+.002*i, p, 'gloss#2a1f18', seg=8, rows=6)
        for y, x1, y1, x2, y2, x3, y3 in ((-.27, .34, -.40, .42, -.50, .45, -.58), (-.02, .40, -.04, .50, -.05, .59, -.07), (.17, .36, .27, .43, .40, .49, .48)):
            bugleg([(s*.17, y, .10), (s*x1, y1, .155), (s*x2, y2, .035), (s*x3, y3, .012)], .024, k, 4)


@asset('creatures', 'honey-bee', IN+' farming-sim', 'insect bug flying')
def _():
    k = 'gloss#1f1612'
    z = .42
    # thorax and head under a dense coat
    sculpt([ell((0, -.08, z), (.150, .160, .145), '#e0a838')], .02, .016, 'fur~.14', disp=lambda P: .004*np.sin(P[..., 0]*120+np.sin(P[..., 1]*80)*2)*np.sin(P[..., 2]*110))
    sculpt([ell((0, -.31, z-.02), (.105, .075, .115), '#1f1612'), cone((0, -.36, z-.09), (0, -.385, z-.135), .045, .030, '#2a1d16'), cone((0, -.22, z-.01), (0, -.16, z), .05, .05, '#1f1612')], .02, .014, 'gloss')
    P, N = on_ball(620, (0, -.08, z), (.148, .158, .143), -.75)
    fuzz(P, N, .055, ('#f0b840', '#f8cc66', '#d89a30'), .065, seed=2, lay=(0, .5, 0), curl=.35)
    P, N = on_ball(140, (0, -.31, z-.01), (.080, .060, .105), -.35, 5)
    fuzz(P, N, .032, ('#c8902a', '#e8c06a'), .06, seed=4)
    # abdomen of overlapping plates, banded, with a hair fringe on each
    R = [(.0, .030), (.05, .115), (.13, .155), (.22, .165), (.31, .150), (.39, .115), (.455, .065), (.505, .012)]
    sp = spline([(a, b, 0) for a, b in R], 5)
    rr = lambda t: float(np.interp(t, sp[:, 0], sp[:, 1]))
    ax = lambda t: np.array([0, .085+t, z-.015-.30*t*t-.05*t])
    edges = [.0, .075, .155, .235, .315, .390, .450, .505]
    for i in range(7):
        a, b = edges[i], edges[i+1]
        def f(u, v):
            t = a+(b+.018-a)*v
            o = rr(min(t, .5049))*(1+.05*v)*(.94 if v == 0 else 1)
            c = ax(t)
            return o*math.cos(u*TAU)*1.0, c[1], c[2]+o*math.sin(u*TAU)*.94
        def tone(u, v):
            am, dk = '#e09a20', '#1f140e'
            q = np.clip((v-(.42 if i < 5 else .1))/.10, 0, 1)
            c = np.array(blend(am, dk, q))
            return c*(.75+.25*math.sin(u*TAU))+.02
        toned(f, 34, 8, 'gloss', tone, loop=True, flip=False)
        if i < 6:
            n = 110
            A = np.arange(n)*TAU/n+i
            c = ax(a+.012)
            o = rr(a+.012)
            Q = np.c_[o*np.cos(A), np.full(n, c[1]), c[2]+o*.94*np.sin(A)]
            fuzz(Q, np.c_[np.cos(A), np.full(n, .4), np.sin(A)], .030, ('#e8c070', '#c89a48'), .06, seed=20+i, lay=(0, .9, 0))
    lathe([(.012, 0), (.008, .03), (0, .075)], tuple(ax(.497)), k, 8, (-112, 0, 0))
    for s in sides():
        bugeye((s*.082, -.325, z+.005), .062, 'gloss#120d0a', (0, 0, s*20), (.62, .80, 1.25), 70, 'gloss#3a2c24')
        ball(.012, (s*.020, -.350, z+.080), 'gloss#3a2418', seg=8, rows=6)
        q = [(s*.028, -.378, z+.01), (s*.055, -.455, z+.075), (s*.085, -.51, z+.045), (s*.105, -.555, z+.0)]
        tube(q[:2], [.010, .010], k, 7, 0)
        for i in range(9):
            t = i/9
            p = np.array([np.interp(t, (0, .5, 1), [q[j][c] for j in (1, 2, 3)]) for c in range(3)])
            e = np.array([np.interp(t+.10, (0, .5, 1.1), [q[j][c] for j in (1, 2, 3)]) for c in range(3)])
            lathe_between(p, e, .009, .0115, k, 7)
        # mandibles and tongue
        tube([(s*.035, -.385, z-.115), (s*.040, -.415, z-.145), (s*.010, -.425, z-.165)], [.014, .012, .003], 'gloss#6a3a1a', 7)
        netwing(.52, .20, s, (s*.085, -.09, z+.115), (0, -s*22, s*26), cells=7, r=.0026)
        netwing(.36, .15, s, (s*.085, .00, z+.105), (0, -s*20, s*48), cells=5, r=.0022)
        for y, x1, y1, z1, x2, y2, x3, y3 in ((-.17, .19, -.27, .35, .23, -.34, .24, -.41), (-.08, .24, -.08, .37, .30, -.05, .345, -.06), (.02, .22, .12, .37, .27, .23, .30, .32)):
            bugleg([(s*.085, y, z-.11), (s*x1, y1, z1), (s*x2, y2, .10), (s*x3, y3, .012)], .017, k, 3)
        # pollen baskets
        blob(.040, (s*.262, .20, .165), 'food~.1#f0b428', (.75, .8, 1.35), n=.14, freq=6, sub=3)
    tube([(0, -.395, z-.145), (0, -.41, z-.21), (0, -.385, z-.25)], [.011, .008, .004], 'gloss#8a4a20', 7)


@asset('creatures', 'butterfly-monarch', IN, 'insect bug flying garden')
def _():
    z = .34
    K, O = np.array(lin('#17110f')), '#f08a1e'
    with at(0, 0, z):
        sculpt([ell((0, -.06, .012), (.036, .070, .036), '#1b1615'), ell((0, -.155, .018), (.030, .026, .028), '#1b1615'), cone((0, .01, .004), (0, .23, -.035), .026, .012, '#2a2220')], .012, .007, 'gloss', disp=lambda P: .0022*np.sin(P[..., 1]*230)*(P[..., 1] > .02))
        P, N = on_ball(420, (0, -.06, .012), (.035, .068, .035), -.6)
        fuzz(P, N, .020, ('#2a2422', '#15100f', '#4a403c'), .06, seed=3)
        # white polka dots on head and thorax
        for x, y, q in ((.018, -.170, .038), (.022, -.125, .040), (.030, -.09, .030), (.028, -.04, .036), (.033, -.06, .012)):
            for s in sides():
                ball(.0062, (s*x, y, q), 'white', seg=8, rows=5)
        for s in sides():
            bugeye((s*.024, -.166, .018), .017, 'gloss#0c0a0a', (0, 0, 0), (.8, 1, 1.1), 0)
            q = spline([(s*.010, -.175, .040), (s*.05, -.27, .095), (s*.095, -.36, .115), (s*.115, -.395, .112)], 5)
            tube(q, [.0032]*(len(q)-1)+[.0032], 'gloss#17110f', 6, 0)
            tube([q[-3], q[-1], q[-1]+(q[-1]-q[-3])*.35], [.003, .0085, .004], 'gloss#17110f', 8, 3)
            for y, a, l in ((-.10, -50, .15), (-.06, -8, .16), (-.02, 34, .17)):
                r = math.radians(a)
                d = np.array([s*math.cos(r), math.sin(r), 0])
                p = np.array([s*.015, y, -.015])
                tube([p, p+d*l*.45+[0, 0, -.035], p+d*l*.6+[0, 0, -.16], p+d*l*.8+[0, 0, -.20]], [.005, .0055, .0035, .002], 'gloss#17110f', 6, 0)
            with node('wing_l' if s > 0 else 'wing_r', s*.015, 0, .012, (0, -s*28, 0)):
                def fore(u, v, k):
                    q = np.array(blend('#c85a10', O, min(1, v*1.5)))
                    tip = u < .46 and v > .56+.55*max(0, u-.18)
                    if k or v > .855 or tip or u < .05:
                        q = K.copy()
                    return q
                def hind(u, v, k):
                    return K.copy() if k or v > .84 else np.array(blend('#d8691a', '#f59a2c', min(1, v*1.3)))
                pale = lambda fn: lambda u, v, k: fn(u, v, k) if fn(u, v, k)[0] < .05 else np.array(lin('#e8b468'))
                FW = [(0, -.05), (.17, -.235), (.34, -.365), (.455, -.405), (.495, -.365), (.478, -.27), (.43, -.17), (.385, -.075), (.335, .005), (.21, .015), (.10, .010), (0, -.02)]
                HW = [(0, -.03), (.13, -.045), (.27, -.035), (.365, .03), (.395, .12), (.365, .215), (.295, .285), (.205, .325), (.125, .305), (.07, .215), (.03, .10), (0, .0)]
                vs = (0, .1, .25, .4, .52, .6, .7, .8, .835, .855, .90, .95, 1)
                scalewing(FW, s, [.24, .33, .41, .48, .55, .62, .69, .77], fore, pale(fore), .007, vs, .025, ripple=.003)
                with at(0, 0, -.007):
                    scalewing(HW, s, [.20, .30, .39, .48, .57, .66, .75, .84], hind, pale(hind), .007, vs, .02, ripple=.003)
                # beads: white scales printed on both faces
                for out, off, rows in ((FW, 0, ((.925, .20, .80, 22, .0062), (.965, .16, .82, 27, .0045))), (HW, -.007, ((.90, .14, .90, 22, .0065), (.955, .12, .92, 28, .0048)))):
                    q = spline(out, 7)
                    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
                    d /= d[-1]
                    B = [(v, a+(b-a)*(i+.5)/n, r) for v, a, b, n, r in rows for i in range(n)]
                    if off == 0:
                        B += [(.74, .30, .011), (.72, .37, .010), (.78, .25, .010), (.68, .27, .009), (.64, .33, .008), (.80, .43, .009)]
                    for v, u, r in B:
                        c = np.array([np.interp(u, d, q[:, i]) for i in (0, 1)])
                        c = np.array(out[0])+(c-np.array(out[0]))*v
                        zz = (.025 if off == 0 else .02)*math.sin(v*math.pi*.75)+off+.003*math.sin(u*TAU*4)*v*v
                        col = 'gloss#f6f0e2' if r < .008 else 'gloss#f8b866'
                        for e, fl in ((.0016, 1), (-.0056, -1)):
                            n = 7
                            V = [(s*c[0], c[1], zz+e)]+[(s*c[0]+r*math.cos(a), c[1]+r*1.15*math.sin(a), zz+e) for a in np.arange(n)*TAU/n]
                            emit(V, [(0, 1+i, 1+(i+1) % n)[::fl] for i in range(n)], col)


@asset('creatures', 'ant-soldier', IN+' colony-sim', 'insect bug')
def _():
    c, dk, lt = '#8a3420', '#4a170d', '#a84a2a'
    m = 'gloss'
    groove = lambda P: -.006*np.exp(-(P[..., 0]/.010)**2)*(P[..., 1] < -.36)*(P[..., 2] > .30)
    # broad soldier's head
    sculpt([ell((0, -.44, .345), (.150, .150, .115), c), ell((-.075, -.375, .365), (.085, .095, .085), c), ell((.075, -.375, .365), (.085, .095, .085), c), slab((0, -.575, .305), (.075, .030, .035), .02, dk)], .035, .012, m, [ell((0, -.27, .42), (.035, .06, .05))], groove, base=c, shade=mottled(.85, 1.1, 14))
    # ridged thorax and two nodes
    sculpt([ell((0, -.205, .325), (.070, .090, .070), c), ell((0, -.095, .310), (.060, .075, .058), c), ell((0, .010, .285), (.055, .070, .055), lt), cone((-.028, .035, .325), (-.040, .075, .385), .012, .002, dk), cone((.028, .035, .325), (.040, .075, .385), .012, .002, dk)], .018, .0095, m, disp=lambda P: .003*np.sin(P[..., 1]*160), base=c)
    sculpt([ell((0, .105, .285), (.030, .026, .055), dk), ell((0, .165, .285), (.036, .028, .052), dk), cone((0, .06, .265), (0, .22, .275), .018, .020, dk)], .010, .008, m, base=dk)
    # banded gaster
    ex = [.180, .265, .355, .445, .53, .6215]
    R = lambda y: .185*max(0, 1-((y-.40)/.222)**2)**.55
    for i in range(5):
        a, b = ex[i], ex[i+1]
        def f(u, v):
            y = a+(b+.012-a)*v
            r = R(min(y, .6215))*(1+.035*v)
            return r*math.cos(u*TAU), y, .300-.10*(y-.2)+r*.86*math.sin(u*TAU)
        toned(f, 32, 7, m, lambda u, v: np.array(blend('#5e2113', '#3a120b', v))*(1.0+.35*math.sin(u*TAU)) if v < .84 else np.array(lin('#b06a3a')), loop=True)
        n = 26
        A = np.arange(n)*TAU/n+i
        y = a+(b-a)*.55
        r = R(y)*1.01
        fuzz(np.c_[r*np.cos(A), np.full(n, y), .300-.10*(y-.2)+r*.86*np.sin(A)], np.c_[np.cos(A), np.full(n, .7), np.sin(A)], .040, ('#c89a5a', '#e0b878'), .035, seed=i)
    lathe([(.018, 0), (.010, .02), (0, .05)], (0, .605, .258), m+dk, 8, (-95, 0, 0))
    for s in sides():
        bugeye((s*.142, -.450, .385), .034, 'gloss#120c0a', (0, s*55, 0), (1, 1.2, .8), 50, 'gloss#4a3a34')
        # toothed sickle jaws
        q = spline([(s*.060, -.585, .300), (s*.150, -.675, .300), (s*.150, -.780, .295), (s*.050, -.845, .290), (s*.002, -.850, .288)], 4)
        tube(q, [.036*(1-t)**.55+.004 for t in np.linspace(0, 1, len(q))], m+dk, 10, 0, flat=.75)
        for t in (.42, .56, .70, .82):
            p = np.array(q[int(t*(len(q)-1))])
            tube([p+[-s*.008, .004, 0], p+[-s*.050, .030, 0]], [.014, .002], m+'#2a0c06', 6, 0)
        # elbowed antennae with beaded clubs
        a, b, e = np.array((s*.055, -.560, .365)), np.array((s*.185, -.700, .530)), np.array((s*.250, -.960, .430))
        ball(.017, a, m+lt, seg=10, rows=7)
        tube([a, (a+b)/2+[0, 0, .018], b], [.011, .010, .014], m+lt, 8, 3)
        for i in range(10):
            p, q_ = b+(e-b)*(i/10), b+(e-b)*((i+.95)/10)
            h = np.array([0, 0, .05*math.sin(math.pi*i/10)])
            lathe_between(p+h, q_+h, .0095, .0115+.0035*max(0, i-6), m+lt)
        for y, x1, y1, z1, x2, y2, x3, y3 in ((-.21, .26, -.36, .43, .36, -.52, .40, -.64), (-.10, .32, -.10, .45, .47, -.11, .58, -.13), (.01, .27, .17, .45, .42, .36, .48, .50)):
            bugleg([(s*.05, y, .265), (s*x1, y1, z1), (s*x2, y2, .10), (s*x3, y3, .012)], .021, m+c, 4)


@asset('creatures', 'stag-beetle', IN+' auto-battler', 'insect bug horned')
def _():
    ch, dk = '#4a2028', '#241519'
    m = 'gloss'
    sculpt([ell((0, .16, .150), (.225, .36, .080), '#2a1a18'), ell((0, -.20, .165), (.20, .13, .08), '#2a1a18')], .03, .022, m, base='#2a1a18')
    # pronotum with a rolled rim; broad square head
    sculpt([ell((0, -.225, .215), (.245, .125, .105), dk), cone((-.235, -.27, .185), (-.225, -.135, .180), .026, .026, dk), cone((.235, -.27, .185), (.225, -.135, .180), .026, .026, dk), cone((-.20, -.115, .195), (.20, -.115, .195), .024, .024, dk)], .022, .0125, m, disp=lambda P: -.006*np.exp(-(P[..., 0]/.012)**2)*(P[..., 2] > .25), base=dk)
    sculpt([slab((0, -.415, .205), (.165, .075, .050), .045, dk), cone((-.15, -.36, .245), (-.06, -.40, .275), .022, .016, dk), cone((.15, -.36, .245), (.06, -.40, .275), .022, .016, dk), ell((0, -.50, .195), (.06, .035, .028), dk), slab((0, -.33, .19), (.12, .04, .035), .03, dk)], .025, .0125, m, [ell((0, -.44, .285), (.07, .06, .028))], base=dk)
    for s in sides():
        def f(u, v):
            y = -.10+.62*v
            w = .245*(max(0, 1-(max(0, v-.30)/.72)**2.6))**.5*(1-.10*max(0, .25-v)/.25)
            h = .165*(max(0, 1-(max(0, v-.25)/.77)**2.4))**.55*min(1, (v+.05)/.13)**.4
            a = u*math.pi/2*1.10
            return s*(.004+w*math.sin(a)), y, .150+h*max(-.05, math.cos(a))
        def tone(u, v):
            q = np.array(blend('#6a2a30', '#2f161c', abs(u-.35)*1.5))
            return q*(.55 if u < .03 or u > .96 or v > .985 else 1)*(.90+.10*math.cos(u*math.pi*14))
        us = np.linspace(0, 1, 43)
        toned(f, 0, 0, m, tone, us=us, vs=np.r_[0, .015, .04, np.linspace(.08, .97, 26), .99, 1], flip=s < 0)
        # raised lines on the shell
        for u in (.24, .48, .70):
            q = [np.array(f(u, v))+[0, 0, .001] for v in np.linspace(.06, .88, 20)]
            tube(q, [.0045*math.sin(math.pi*t)**.5+.0005 for t in np.linspace(.02, .98, 20)], m+'#7a343a', 5, 0)
        bugeye((s*.172, -.445, .225), .026, 'gloss#0d0a0c', (0, 0, 0), (1, 1.1, 1), 40, 'gloss#4a4048')
        # antlers: sculpted, forked and toothed
        T_ = [cone((s*.105, -.475, .210), (s*.215, -.600, .235), .048, .040), cone((s*.215, -.600, .235), (s*.245, -.745, .262), .040, .032), cone((s*.245, -.745, .262), (s*.195, -.885, .285), .032, .024), cone((s*.195, -.885, .285), (s*.110, -.955, .295), .023, .008), cone((s*.195, -.885, .285), (s*.215, -.985, .305), .020, .006), cone((s*.245, -.735, .260), (s*.125, -.765, .262), .024, .007)]
        for t in (.25, .45, .65, .85):
            p = np.array((s*.245, -.745, .262))*(1-t)+np.array((s*.195, -.885, .285))*t
            T_.append(cone(p, p+[-s*.045, -.006, 0], .013, .003))
        for q in T_:
            q['c'] = '#5a1f22'
        T_[0]['c'] = dk
        sculpt(T_, .020, .0105, m, base='#5a1f22')
        # antennae: long scape, comb club
        tube([(s*.135, -.490, .185), (s*.250, -.525, .205), (s*.275, -.560, .200)], [.009, .008, .010], m+dk, 7, 2)
        for i in range(6):
            lathe_between((s*(.275+.012*i), -.560-.018*i, .200), (s*(.287+.012*i), -.578-.018*i, .200), .007, .009, m+dk, 7)
        for i in range(4):
            tube([(s*(.335+.010*i), -.655-.020*i, .200), (s*(.310+.010*i), -.695-.020*i, .196)], [.008, .011], m+'#3a2420', 7, 0)
        # palps and golden belly fringe
        tube([(s*.03, -.52, .165), (s*.055, -.57, .150), (s*.05, -.60, .135)], [.009, .008, .005], m+'#5a2a1e', 6)
        for y, x1, y1, z1, x2, y2, x3, y3 in ((-.24, .38, -.34, .205, .50, -.46, .55, -.58), (.02, .41, .03, .215, .56, .10, .66, .13), (.18, .37, .32, .205, .48, .50, .54, .62)):
            bugleg([(s*.17, y, .125), (s*x1, y1, z1), (s*x2, y2, .055), (s*x3, y3, .012)], .029, m+dk, 6)
        P = [(s*(.21*math.cos(a)+.0), .16+.33*math.sin(a), .135) for a in np.linspace(-1.2, 1.3, 90)]
        fuzz(P, [(s*math.cos(a), math.sin(a), -.2) for a in np.linspace(-1.2, 1.3, 90)], .035, ('#c88a3a', '#a8682a'), .04, seed=5)
    hull([(-.040, -.112, .285), (.040, -.112, .285), (0, -.040, .322), (0, -.10, .33), (0, -.10, .27)], m+dk)


@asset('creatures', 'dragonfly-blue', IN, 'insect bug flying pond')
def _():
    m, bl, dk = 'gloss', '#2a8ad0', '#10181c'
    with at(0, 0, .30):
        # thorax with slanting stripes, waisted neck, face
        stripe = lambda P: np.where((np.sin((P[..., 1]*1.0+P[..., 2]*.8)*62) > .25)[..., None], np.array(lin('#17242a')), np.array(lin('#3aa0dc')))/np.maximum(np.array(lin('#ffffff')), 1e-6)
        sculpt([ell((0, -.055, .020), (.068, .105, .078)), ell((0, .030, .030), (.050, .070, .055)), cone((0, -.15, .02), (0, -.19, .02), .026, .024)], .02, .0085, m, shade=lambda P: stripe(P))
        P, N = on_ball(180, (0, -.05, .025), (.066, .10, .074), -.3)
        fuzz(P, N, .022, ('#9ab0b4', '#c8d4d4'), .035, seed=2)
        sculpt([ell((0, -.225, .005), (.050, .035, .045), '#2f6a5a'), ell((0, -.250, -.020), (.034, .022, .026), '#c8d06a'), ell((0, -.245, -.048), (.026, .020, .012), dk)], .010, .0075, m, base='#2f6a5a')
        # ten-ringed abdomen
        R = [(0, .034), (.06, .030), (.12, .021), (.25, .022), (.45, .026), (.62, .027), (.72, .024), (.80, .017)]
        rr = lambda t: float(np.interp(t, [a for a, _ in R], [b for _, b in R]))
        ed = [0, .05, .12, .205, .29, .375, .46, .545, .625, .695, .755]
        yz = lambda t: (.075+t, .022+.05*t-.10*t*t)
        for i in range(10):
            a, b = ed[i], ed[i+1]
            def f(u, v):
                t = a+(b-a)*v
                r = rr(t)*(.90+.12*math.sin(math.pi*min(1, v*1.1+.05)))
                y, z = yz(t)
                return r*math.cos(u*TAU), y, z+r*math.sin(u*TAU)
            def tone(u, v):
                top = math.sin(u*TAU)
                if v > .80 or v < .04 or (top > .78 and v > .35):
                    return np.array(lin('#101a20'))
                return np.array(blend('#1f5f9a', '#5ac4f0', .5+.5*top))
            toned(f, 20, 10, m, tone, loop=True)
        for s in sides():
            y, z = yz(.75)
            leaf(.050, .016, (s*.008, y, z), m+dk, (0, 0, 90-s*14), t=.005)
            bugeye((s*.040, -.222, .034), .050, 'gem#1f9a8a', (0, s*30, 0), (.92, 1, 1.02), 110, 'gem#4ad0b8')
            for i, (y0, a, L, w) in enumerate(((-.075, -7, .62, .145), (.012, 11, .585, .170))):
                netwing(L, w, s, (s*.030, y0, .092-.006*i), (0, -s*(7-3*i), s*a), 'glass#cfe6f0', 'gloss#1a1a1c', .0026, 'gloss#2a1c14', 15, .05, .62)
            tube([(s*.016, -.252, .045), (s*.030, -.290, .062)], [.003, .0008], m+dk, 5, 0)
            for y0, x1, y1, z1, x2, y2, z2 in ((-.12, .075, -.19, -.045, .060, -.235, -.135), (-.08, .100, -.115, -.070, .085, -.150, -.185), (-.03, .110, -.030, -.080, .100, -.070, -.215)):
                a, b, c = np.array((s*.030, y0, -.030)), np.array((s*x1, y1, z1)), np.array((s*x2, y2, z2))
                tube([a, b], [.0085, .0055], m+dk, 7, 0)
                tube([b, c], [.0050, .0030], m+dk, 6, 0)
                tube([c, c+[0, -.022, -.012]], [.0035, .001], m+dk, 5, 0)
                for t in (.2, .35, .5, .65, .8):
                    p = b+(c-b)*t
                    tube([p, p+[-s*.016, .004, -.006]], [.0013, .0003], m+dk, 4, 0)


@asset('creatures', 'snail-garden', IN+' virtual-pet', 'mollusc shell slow')
def _():
    sk = '#b89a6c'
    # foot with a frilled skirt and pebbled skin
    def skin(P):
        x, y, z = P[..., 0], P[..., 1], P[..., 2]
        Q = (P*[1, .7, 1]).reshape(-1, 3)
        a = np.abs(waves(Q, 46, 6)).reshape(x.shape)
        return -.0065*np.exp(-(a/.16)**2)*(z > .035)+.010*np.sin(y*46+np.sin(x*20))*np.exp(-((z-.015)/.022)**2)
    B = [cone((0, -.36, .075), (0, .06, .070), .080, .085, sk, w=1), cone((0, .06, .060), (0, .52, .012), .075, .012, '#a88a5c')]
    B += [cone((0, -.30, .10), (0, -.44, .185), .085, .072, sk), cone((0, -.44, .185), (0, -.535, .215), .072, .060, '#c4a878'), ell((0, -.575, .185), (.050, .038, .042), '#c4a878')]
    B += [ell((0, -.04, .022), (.135, .44, .026), '#d8c09a'), ell((0, .02, .15), (.10, .16, .08), '#8a6a44')]
    sculpt(B, .045, .0125, 'gloss', [ell((0, 0, -.10), (.4, 1, .10))], skin, base=sk, shade=lambda P: (.80+.30*np.clip(P[:, 2]/.22, 0, 1))*(.93+.10*np.clip(waves(P, 30, 2), -1, 1)))
    # coiled shell: a growing whorl with growth lines, bands and a flared lip
    n = 118
    A, C, R_ = [], [], []
    for i in range(n):
        t = i/(n-1)
        a = -TAU*3.1*(1-t)
        k = math.exp(a*.150)
        A.append(a)
        R_.append(.122*k)
        C.append(((1-k)*.150-.03, .055-.172*k*math.cos(a-1.05), .335+.172*k*math.sin(a-1.05)))
    C, R_ = np.array(C), np.array(R_)
    T_ = np.gradient(C, axis=0)
    T_ /= np.linalg.norm(T_, axis=1)[:, None]
    for sd in (1,):
        m_ = 26
        V, T = [], []
        for i in range(n):
            x = np.array((1., 0, 0))
            o = np.cross(T_[i], x)
            rib = 1+.030*math.sin(A[i]*26)**4+.012*math.sin(A[i]*61)
            flare = 1+.16*max(0, (i-n+7)/6)**2
            for j in range(m_):
                b = j*TAU/m_
                r = R_[i]*rib*flare
                V.append(C[i]+x*math.cos(b)*r*1.02+o*math.sin(b)*r)
                w = math.sin(b)
                band = max(math.exp(-((math.cos(b)-q)/.13)**2) for q in (-.62, .0, .62))
                base = np.array(blend('#d8a866', '#a8663a', .5+.5*math.sin(A[i]*5.2+w)))
                q = base*(1-.72*band*(.75+.25*math.sin(A[i]*13)))+np.array(lin('#4a2414'))*.72*band
                T.append(q*(.82+.22*math.sin(A[i]*26)**2)*(.75 if i < n-8 else 1.1))
        F = [f for i in range(n-1) for j in range(m_) for f in ((i*m_+j, (i+1)*m_+j, (i+1)*m_+(j+1) % m_), (i*m_+j, (i+1)*m_+(j+1) % m_, i*m_+(j+1) % m_))]
        V, F = np.array(V), np.array(F)
        a_, b_, c_ = V[F].transpose(1, 0, 2)
        if np.einsum('ij,ij->i', a_, np.cross(b_-a_, c_-a_)).sum() < 0:
            F = F[:, ::-1]
        # the core pinches to a point on either side
        emit(V, F, 'gloss#ffffff', soft=80, tint=np.clip(np.array(T), 0, 1))
        ball(R_[0]*1.02, C[0], 'gloss#8a5230', seg=16, rows=10)
        q = [C[-1]+np.array((1., 0, 0))*math.cos(b)*R_[-1]*1.17+np.cross(T_[-1], (1., 0, 0))*math.sin(b)*R_[-1]*1.17 for b in np.arange(26)*TAU/26]
        tube(q, .011, 'gloss#f0dcb4', 8, 0, True)
        hull([p-T_[-1]*h for h in (.02, .035) for p in np.array(q)*.96+C[-1]*.04], 'gloss#8a6a44', soft=60)
    # eye stalks and feelers
    for s in sides():
        q = spline([(s*.035, -.525, .250), (s*.060, -.565, .345), (s*.085, -.590, .440), (s*.100, -.610, .490)], 4)
        tube(q, [.021-.010*t+.0018*math.sin(t*60) for t in np.linspace(0, 1, len(q))], 'gloss#b89a6c', 12, 0)
        ball(.0225, q[-1]+[0, 0, .006], 'gloss#c4a878', seg=16, rows=11)
        ball(.0150, q[-1]+[s*.003, -.012, .013], 'gloss#120d0a', seg=14, rows=10)
        ball(.0040, q[-1]+[s*.004, -.0245, .021], 'white', seg=8, rows=5)
        tube([(s*.032, -.590, .170), (s*.050, -.635, .150), (s*.060, -.665, .138)], [.012, .010, .008], 'gloss#c4a878', 9)
        ball(.010, (s*.061, -.668, .137), 'gloss#d8c09a', seg=9, rows=6)
    tube([(-.026, -.600, .160), (0, -.607, .154), (.026, -.600, .160)], .0045, 'gloss#5a4028', 6)
    # glistening trail
    sheet(lambda u, v: ((u-.5)*.19*(1-.55*v**2+.10*math.sin(v*17+u*2))*max(.02, 1-v**6)+.035*math.sin(v*5), .42+.46*v, .002+(.007+.003*math.sin(v*23+u*9))*math.sin(u*math.pi)), 14, 36, 'liquid~.5#b9b49a', .003)


@asset('creatures', 'caterpillar-striped', IN+' virtual-pet', 'insect bug larva')
def _():
    n = 12
    C, R_ = [], []
    for i in range(n):
        t = i/(n-1)
        y = -.40+.93*t
        z = .098+.115*max(0, math.sin((i-2.0)/6.5*math.pi))**2*(i < 9)
        C.append((.03*math.sin(t*5), y-.03*math.sin((i-2)/6.5*math.pi)*(2 < i < 9), z))
        R_.append(.092*(1-.32*max(0, t-.72)/.28))
    C, R_ = np.array(C), np.array(R_)
    G = spline(C, 12)
    def rad(t, a):
        i = t*(n-1)
        f = (i+.5) % 1
        return float(np.interp(i, np.arange(n), R_))*(.80+.20*max(0, math.sin(math.pi*f))**.5+.018*math.sin(TAU*f*2)*(math.sin(a) > -.4))
    def tone(t, a):
        f = (t*(n-1)+.5) % 1
        up = math.sin(a)
        c = np.array(lin('#9ad43a')) if up > -.35 else np.array(lin('#c8e08a'))
        if up > -.45:
            if .30 < f < .44 or .58 < f < .72:
                c = np.array(lin('#1c1a18'))
            elif .44 <= f <= .58:
                c = np.array(lin('#f6d23a'))
        if f < .10 or f > .90:
            c = c*.55
        return c
    sweep(G, rad, 'gloss', tone, n=30)
    for i in range(n):
        c, r = C[i], R_[i]
        for s in sides():
            # orange warts with bristles, breathing holes
            for a, k in ((38, 1), (78, .8)):
                p = c+r*.99*np.array([s*math.cos(math.radians(a)), 0, math.sin(math.radians(a))])
                ball(.0165*k, p, 'gloss#f0702a', seg=12, rows=8)
                o = np.array([s*math.cos(math.radians(a)), 0, math.sin(math.radians(a))])
                fuzz([p+o*.010]*5, [o]*5, .070, ('#2a2420', '#5a4a3a'), .022, seed=i*4+int(a)+(s > 0), curl=.42)
            ball(.0085, c+r*np.array([s*.99, 0, -.02]), 'gloss#1c1a18', s=(.5, .8, 1.3), seg=8, rows=6)
            if i in (0, 1, 2):
                p = c+np.array([s*r*.50, -.01, -r*.72])
                tube([p, p+[s*.018, -.012, -.030], p+[s*.004, -.030, -c[2]+r*.72+.006]], [.018, .013, .003], 'gloss#2a2220', 8, 2)
            elif i in (7, 8, 9, 11):
                p = c+np.array([s*r*.52, 0, -r*.62])
                lathe([(.012, 0), (.030, .0), (.036, .010), (.030, .022), (.027, .05), (.033, .075), (0, .085)], (p[0], p[1], .001), 'gloss#a8d85a', 14) if c[2] < .14 else None
                fuzz([(p[0]+.030*math.cos(q), p[1]+.030*math.sin(q), .008) for q in np.arange(10)*TAU/10], [(math.cos(q), math.sin(q), -.3) for q in np.arange(10)*TAU/10], .012, ('#4a3a20',), .12, seed=9) if c[2] < .14 else None
    # glossy head with mouthparts and little horns
    H = np.array((C[0][0], -.482, .118))
    sculpt([ell(H, (.092, .080, .096), '#d8452a'), ell(H+[-.036, -.012, .018], (.062, .066, .078), '#d8452a'), ell(H+[.036, -.012, .018], (.062, .066, .078), '#d8452a'), ell(H+[0, -.066, -.050], (.036, .024, .022), '#7a1f14')], .014, .0095, 'gloss', disp=lambda P: -.006*np.exp(-((P[..., 0]-H[0])/.007)**2)*(P[..., 2] > H[2]), base='#d8452a')
    for s in sides():
        ball(.0290, H+[s*.043, -.070, .022], 'white', seg=20, rows=14)
        ball(.0185, H+[s*.044, -.0865, .024], 'gloss#17120f', seg=16, rows=11)
        ball(.0055, H+[s*.050, -.1035, .033], 'white', seg=8, rows=6)
        tube([H+[s*.022, -.075, -.062], H+[s*.024, -.100, -.080], H+[s*.006, -.104, -.088]], [.012, .011, .003], 'gloss#3a120c', 7)
        tube([H+[s*.056, -.066, -.036], H+[s*.076, -.100, -.034]], [.009, .004], 'gloss#f0a04a', 7, 0)
        q = spline([H+[s*.040, -.010, .080], H+[s*.066, -.035, .160], H+[s*.105, -.070, .195]], 5)
        tube(q, [.010-.004*t for t in np.linspace(0, 1, len(q))], 'gloss#1c1a18', 8, 0)
        ball(.0135, q[-1], 'gloss#f0702a', seg=12, rows=8)
        q = spline([C[-1]+[s*.030, .03, .05], C[-1]+[s*.045, .075, .10], C[-1]+[s*.06, .125, .115]], 4)
        tube(q, [.009-.007*t for t in np.linspace(0, 1, len(q))], 'gloss#1c1a18', 8, 0)
    ball(R_[-1]*.86, C[-1]+[0, .022, 0], 'gloss#9ad43a', seg=20, rows=13)
    # leaf being eaten
    def lf(u, v):
        y = -.62+1.30*v
        w = .235*max(0, math.sin(math.pi*v**.85))**.8
        return (u-.5)*2*w+.05, y, .0085+.030*abs(2*u-1)**1.5+.012*math.sin(v*9)
    toned(lf, 14, 34, 'gloss', lambda u, v: np.array(blend('#3f7a2a', '#8abf4a', abs(2*u-1)))*(1.25 if abs(u-.5) < .02 or abs(math.sin((v*1.0-abs(u-.5)*.35)*40)) > .96 else 1))
    toned(lambda u, v: tuple(np.array(lf(u, v))-[0, 0, .006*math.sin(math.pi*u)]), 6, 16, 'gloss', lambda u, v: np.array(lin('#7aa04a')), flip=True)


@asset('creatures', 'scorpion-desert', IN+' survival-crafting', 'arachnid sand venom')
def _():
    c, dk, lt = '#b8823a', '#6a4218', '#d8b070'
    m = 'gloss'
    gr = lambda P: .0022*(np.abs(waves(P.reshape(-1, 3), 70, 5)).reshape(P.shape[:-1]) > .55)
    # carapace
    sculpt([ell((0, -.285, .165), (.135, .125, .062), c), slab((0, -.345, .165), (.090, .055, .036), .03, c), ell((0, -.27, .215), (.024, .030, .016), dk), cone((-.03, -.30, .216), (-.055, -.20, .215), .010, .010, dk), cone((.03, -.30, .216), (.055, -.20, .215), .010, .010, dk)], .022, .0105, m, disp=gr, base=c)
    # seven overlapping back plates and pale belly
    W = (.140, .152, .160, .162, .156, .142, .116)
    for i in range(7):
        y0 = -.185+i*.062
        def f(u, v):
            a = math.pi*(-.06+1.12*u)
            w = np.interp(i+v, range(7), W)*(1+.025*v)
            return -w*math.cos(a), y0+.074*v, .150+(.068+.012*v)*max(-.4, math.sin(a))
        toned(f, 26, 6, m, lambda u, v: np.array(blend(dk, c, min(1, v*2.2)))*(1 if v < .8 else .72)*(1+.12*math.sin(u*math.pi)), flip=True)
        for x in (-.075, 0, .075):
            ball(.0075, (x, y0+.060, .233-.030*(abs(x)/.075)), m+dk, s=(1, 1.4, .7), seg=8, rows=5)
    sculpt([ell((0, .02, .130), (.150, .235, .040), lt), ell((0, -.28, .135), (.105, .10, .035), lt)], .03, .020, m, base=lt)
    # five ridged tail joints arched over, venom bulb and sting
    J = [np.array(p) for p in ((0, .245, .165), (0, .365, .200), (0, .470, .290), (0, .525, .415), (0, .510, .550), (0, .420, .665), (0, .300, .705))]
    for i in range(6):
        a, b = J[i], J[i+1]
        r = .060-.0035*i
        d = (b-a)/np.linalg.norm(b-a)
        up = np.cross(d, (1, 0, 0))
        up = up if up[2] > 0 or i > 2 else -up
        q = [cone(a+d*r*.40, b-d*r*.55, r*.88, r*1.0, c)]
        for s in sides():
            q += [cone(a+d*r*.4+[s*r*.62, 0, 0]+up*r*.55, b-d*r*.35+[s*r*.70, 0, 0]+up*r*.62, r*.16, r*.22, dk)]
            q += [cone(a+d*r*.4+[s*r*.55, 0, 0]-up*r*.60, b-d*r*.35+[s*r*.60, 0, 0]-up*r*.70, r*.14, r*.18, dk)]
        if i < 5:
            sculpt(q, .012, .0088, m, base=c)
            ball(r*.70, b, m+dk, seg=14, rows=10)
    a = J[5]
    sculpt([ell(a+[0, -.075, .022], (.052, .075, .055), '#8a5420'), cone(a+[0, -.135, .020], a+[0, -.205, -.010], .026, .017, dk), cone(a+[0, -.205, -.010], a+[0, -.235, -.075], .016, .003, '#1f120a')], .018, .0085, m, base='#8a5420')
    ball(.009, a+[0, -.236, -.088], 'gem#a8e84a', s=(1, 1, 1.5), seg=10, rows=8)
    for s in sides():
        # arms and heavy pincers
        A, B_, D = np.array((s*.095, -.345, .150)), np.array((s*.255, -.405, .235)), np.array((s*.300, -.575, .195))
        ball(.034, A, m+c, seg=14, rows=9)
        sculpt([cone(A, B_, .026, .036, c), cone(B_, D, .036, .040, c), cone(B_+[0, 0, .03], D+[0, 0, .032], .010, .010, dk), cone(A+[0, 0, .022], B_+[0, 0, .03], .008, .010, dk)], .014, .0098, m, base=c)
        ball(.034, B_, m+dk, seg=14, rows=9)
        H = D+[s*.004, -.075, 0]
        K = [ell(H, (.068, .098, .054), c), ell(H+[s*.020, .010, .01], (.050, .075, .050), c), cone(H+[s*.030, -.065, 0], H+[s*.050, -.165, .008], .030, .021, c), cone(H+[s*.050, -.165, .008], H+[s*.010, -.265, .006], .021, .004, dk), cone(H+[-s*.05, .04, .035], H+[-s*.01, -.07, .042], .009, .008, dk), cone(H+[s*.02, .05, .050], H+[s*.035, -.08, .036], .009, .008, dk)]
        sculpt(K, .018, .0100, m, base=c)
        with at(*(H+[-s*.034, -.070, 0]), (0, 0, s*8)):
            sculpt([ell((0, 0, 0), (.026, .030, .030), dk), cone((0, 0, 0), (-s*.026, -.095, .004), .025, .018, c), cone((-s*.026, -.095, .004), (s*.012, -.200, .004), .018, .004, dk)], .012, .0095, m, base=c)
            for i in range(6):
                ball(.0062, (-s*(.006-.004*i), -.050-.022*i, .002), m+dk, seg=6, rows=4)
        for i in range(6):
            ball(.0062, H+[s*(.018-.001*i), -.110-.022*i, .004], m+dk, seg=6, rows=4)
        # jaws, eyes, combs
        tube([(s*.030, -.390, .150), (s*.034, -.440, .148), (s*.012, -.462, .138)], [.024, .020, .004], m+dk, 9)
        ball(.0100, (s*.014, -.285, .230), 'gloss#0d0a08', seg=10, rows=7)
        for i in range(3):
            ball(.0060, (s*(.070+.008*i), -.372+.014*i, .196), 'gloss#0d0a08', seg=8, rows=5)
        for i in range(8):
            tube([(s*(.03+.012*i), -.115+.004*i, .100), (s*(.032+.012*i), -.085+.004*i, .080)], [.006, .003], m+lt, 5, 0)
        for y, x1, y1, z1, x2, y2, x3, y3 in ((-.295, .290, -.305, .250, .400, -.330, .470, -.350), (-.225, .310, -.195, .270, .455, -.185, .540, -.185), (-.155, .305, -.060, .275, .450, -.010, .540, .020), (-.085, .275, .080, .270, .400, .190, .475, .265)):
            bugleg([(s*.115, y, .135), (s*x1, y1, z1), (s*x2, y2, .075), (s*x3, y3, .012)], .021, m+c, 3)
        P, N = on_ball(26, H, (.066, .10, .054), -.3)
        fuzz(P, N, .040, ('#d8b880', '#a88850'), .022, seed=7)


@asset('creatures', 'moth-luna', IN, 'insect bug flying night')
def _():
    g_, pk = '#a8dcae', '#8a3f62'
    with at(0, 0, .32):
        sculpt([ell((0, -.045, .018), (.046, .075, .044), '#f2ecdc'), ell((0, -.135, .020), (.032, .030, .030), '#f2ecdc'), cone((0, .04, .010), (0, .150, -.012), .040, .020, '#efe6d2')], .016, .010, 'snow~.2', disp=lambda P: .003*np.sin(P[..., 1]*170+np.sin(P[..., 0]*90)))
        for c, r, n, L in (((0, -.045, .018), (.045, .074, .043), 330, .036), ((0, -.130, .022), (.030, .028, .029), 90, .022), ((0, .080, .002), (.036, .080, .034), 240, .030)):
            P, N = on_ball(n, c, r, -.8)
            fuzz(P, N, L, ('#fbf7ea', '#f6eed8', '#ffffff'), .075, 'snow~.2', seed=n, lay=(0, .9, 0), curl=.35)
        for s in sides():
            bugeye((s*.026, -.150, .018), .014, 'gloss#120e0c', n=0)
            # comb antennae
            q = spline([(s*.014, -.155, .038), (s*.060, -.235, .070), (s*.125, -.285, .080), (s*.175, -.295, .076)], 7)
            tube(q, [.0040-.0025*t for t in np.linspace(0, 1, len(q))], 'gloss#b8893a', 6, 0)
            for i in range(1, len(q)):
                d = q[i]-q[i-1]
                d /= np.linalg.norm(d)
                o = np.cross(d, (0, 0, 1))
                L = .050*math.sin(math.pi*(.12+.80*i/len(q)))**.8
                for e in sides():
                    for h in (0, .5):
                        p = q[i-1]+(q[i]-q[i-1])*h
                        tube([p, p+o*e*L*.6+d*L*.3, p+o*e*L+d*L*.75], [.0015, .0012, .0004], 'gloss#d8ac58', 4, 0)
            for y, a, l in ((-.10, -48, .13), (-.06, -12, .13), (-.01, 26, .13)):
                r = math.radians(a)
                d = np.array([s*math.cos(r), math.sin(r), 0])
                p = np.array([s*.02, y, -.02])
                tube([p, p+d*l*.5+[0, 0, -.03], p+d*l*.75+[0, 0, -.12]], [.009, .008, .004], 'fur'+pk, 7, 2)
            with node('wing_l' if s > 0 else 'wing_r', s*.03, 0, .025, (0, -s*8, 0)):
                FW = [(0, -.070), (.10, -.175), (.23, -.250), (.37, -.285), (.475, -.290), (.490, -.262), (.455, -.180), (.420, -.095), (.375, -.010), (.300, .040), (.150, .045), (0, .0)]
                HW = [(0, -.02), (.12, -.015), (.245, .005), (.305, .075), (.290, .165), (.235, .245), (.190, .330), (.185, .440), (.225, .560), (.265, .650), (.255, .720), (.205, .715), (.160, .620), (.120, .480), (.085, .330), (.045, .190), (.015, .080), (0, .015)]
                def tone(lead):
                    def f(u, v, k):
                        q = np.array(blend('#d2f0d0', g_, min(1, v*1.4)))
                        if lead and (u < .335 and v > .93 or u < .012):
                            return np.array(lin(pk))
                        if v > .965:
                            return np.array(lin('#e8dca0'))
                        if k:
                            return np.array(lin('#d8dca8'))
                        return q*(.94+.06*math.sin(v*40))
                    return f
                vs = (0, .1, .2, .3, .4, .5, .6, .7, .8, .88, .93, .965, .985, 1)
                scalewing(FW, s, [.42, .49, .56, .62, .68, .75, .83], tone(True), None, .006, vs, .030, 'cloth~.3', ripple=.004)
                tube([(s*x*1.0, y, z_) for (x, y), z_ in zip(spline(FW[:5], 4), np.linspace(.004, .024, 40))], [.0085*(1-.6*t) for t in np.linspace(0, 1, len(spline(FW[:5], 4)))], 'fur'+pk, 8, 0)
                with at(0, 0, -.008):
                    # long twisted tail
                    P = spline(HW, 5)
                    ys = np.array([-.015, .0, .02, .05, .09, .13, .17, .21, .25, .29, .33, .38, .43, .48, .53, .58, .63, .67, .70, .717])
                    j = int(np.argmax(P[:, 1]))
                    R1, R2 = P[:j+1], P[j:][::-1]
                    xo = lambda y: float(np.interp(y, *[a[np.argsort(R1[:, 1])] for a in (R1[:, 1], R1[:, 0])]))
                    xi = lambda y: float(np.interp(y, *[a[np.argsort(R2[:, 1])] for a in (R2[:, 1], R2[:, 0])]))
                    U = np.array([0, .03, .07, .2, .235, .27, .4, .45, .49, .53, .65, .69, .73, .85, .93, .97, 1])
                    for e in (0, 1):
                        def f(u, v):
                            y = float(np.interp(v, np.linspace(0, 1, len(ys)), ys))
                            a, b = xi(max(y, .0)), xo(y)
                            tw = max(0, y-.33)/.4
                            x = a+(b-a)*u
                            return s*x, y, -.02*y*4*y+.035*math.sin(tw*5)*tw+(u-.5)*.050*math.sin(tw*4.2)+.012*math.sin(math.pi*u)*(1-tw)-e*.0035*math.sin(math.pi*u)
                        def tn(u, v):
                            y = float(np.interp(v, np.linspace(0, 1, len(ys)), ys))
                            if u < .03 or u > .96:
                                return np.array(lin('#e8dca0'))
                            q = np.array(blend(g_, '#c8ecc4', max(0, 1-abs(y-.1)*3)))
                            if y < .36 and min(abs(u-w) for w in (.235, .49, .69)) < .012:
                                q = np.array(lin('#d8dca8'))
                            if y > .5:
                                q = q*(1-(y-.5)*1.1)+np.array(lin('#d890a8'))*(y-.5)*1.1
                            return q
                        toned(f, 0, 0, 'cloth~.3', tn, us=U, vs=np.linspace(0, 1, len(ys)*2-1), flip=(s < 0) != (e == 1))
                # eyespots
                for x, y, zz in ((.270, -.145, .0325), (.165, .110, .0125)):
                    for k, (r, col) in enumerate(((.027, pk), (.0215, '#f0d878'), (.0135, '#e8f4e0'), (.0085, '#2a1a22'))):
                        for fl in (1, -1):
                            zq = zz+(.0012+.0011*k) if fl > 0 else zz-.0068-.0011*k-.002
                            V = [(s*x, y, zq)]+[(s*x+r*1.25*math.cos(a), y+r*math.sin(a), zq) for a in np.arange(18)*TAU/18]
                            emit(V, [(0, 1+i, 1+(i+1) % 18)[::fl] for i in range(18)], 'gloss'+col)


# ---- landforms
LAND = WILD+' god-game'
GRASS = '#4a7a2c', '#9cc45a'


def wn(x, y, f, seed=0):
    return float(waves(np.array([[x, y, 0.]]), f, seed)[0])


@asset('nature', 'cliff-face-granite', LAND, 'rock terrain mountain')
def _():
    rich(1.9)
    g = np.random.default_rng(41)
    tones = ('#6a6a6e', '#8a888a', '#a39e98', '#7a7672')
    Q = [slab((0, .55, 1.0), (2.75, .55, 1.0), .15)]
    for i, (x, y, w, h) in enumerate(((-2.35, .25, .50, 2.5), (-1.55, .10, .52, 3.2), (-.75, .28, .48, 3.85), (.0, .05, .50, 3.35), (.75, .22, .46, 3.95), (1.5, .02, .52, 3.0), (2.3, .28, .50, 2.35), (-1.1, -.30, .55, 1.55), (.45, -.38, .60, 1.25), (1.9, -.32, .50, 1.05), (-2.2, -.25, .48, .95))):
        Q.append(slab((x, y+.25, h/2), (w, .55, h/2), .10, rot=(g.uniform(-4, 4), g.uniform(-5, 5), g.uniform(-14, 14))))
    sculpt(Q, .10, .062, 'stone', [slab((0, 0, -1.02), (9, 9, 1), .001)], both(crag(.62, .20, 3, (1, 1, 1.9)), crag(.24, .07, 5, (1, 1, 1.4))), tol=.012, soft=34, shade=rocktone(tones, 2, .8, '#4c4438', 0, .7, .35))
    # turf apron and talus fallen to the foot
    def apron(u, v):
        a = u*TAU
        x, y = 3.25*v*(1+.05*math.sin(a*5))*math.cos(a), -.35+1.75*v*(1+.06*math.sin(a*7+1))*math.sin(a)
        return x, y, max(0, .06*(1-v**4)*(1+.6*wn(x, y, 2, 4)))
    ground(apron, 64, 12, lambda P, u, v: np.array(blend('#5a4c3a', '#5f8436', np.clip(.5+.8*wn(P[0], P[1], 2.2, 6), 0, 1))), 'soil', True)
    for i in range(16):
        k = g.uniform(.25, .75)*(1 if i % 3 else .6)
        rock(k, k*.85, k*.65, (-2.6+i*.35+g.uniform(-.15, .15), -1.0-g.uniform(0, .45), .012+.003*i), 'stone'+tones[i % 4], (0, 0, g.uniform(0, 90)), seed=i+3, cuts=16, sub=2)
    for x, y, z, r in ((-1.1, -.42, 1.9, .42), (.45, -.55, 1.6, .50), (1.9, -.45, 1.35, .40), (-2.2, -.4, 1.25, .36), (1.5, .1, 3.3, .40), (-1.55, .2, 3.5, .40), (.0, .15, 3.7, .36), (-.75, .4, 4.2, .34)):
        moss(r, (x, y, z), (1.25, .85, .22), ('#3f5a26', '#8aa84a'))
    for x, y, z in ((-1.1, -.55, 1.55), (.35, -.62, 1.25), (1.95, -.55, 1.03), (-2.2, -.50, .95), (-.6, -.60, 1.35)):
        for k in range(2):
            tuft(16, .30, .018, .10, at_=(x+g.uniform(-.25, .25), y+g.uniform(0, .15), z-.03), tint=GRASS)
    for i in range(9):
        tuft(20, .30, .020, .12, at_=(-2.5+i*.62, -1.15-g.uniform(0, .4), -.01), tint=GRASS)
    # a wind-bent pine hanging on to a ledge
    with at(.95, -.45, 1.22):
        P = spline([(0, .10, -.10), (.02, -.05, .20), (.12, -.16, .50), (.10, -.14, .85), (.20, -.20, 1.12)], 5)
        tube(P, [.065*(1-.8*t)+.008 for t in np.linspace(0, 1, len(P))], 'bark', 9, 0)
        T_ = []
        for i, (t, a, l) in enumerate(((.42, 200, .42), (.52, -20, .50), (.62, 160, .38), (.70, 20, .44), (.80, 250, .30), (.86, 90, .28), (.98, 0, .14))):
            p = P[int(t*(len(P)-1))]
            d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a))*.7, .22])
            tube([p, p+d*l*.6+[0, 0, .02], p+d*l], [.018, .012, .004], 'bark', 6, 2)
            T_ += [(p+d*l*q, d) for q in (.55, .95)]
        foliage(T_, .19, 60, .11, .02, 'needles', tint=('#1f4a2c', '#6a9a4a'))


@asset('nature', 'rock-arch-desert', LAND, 'sandstone terrain canyon')
def _():
    g = np.random.default_rng(42)
    q = [(-2.35, 0, -.1), (-2.30, .02, 1.0), (-1.85, .08, 2.15), (-.75, .10, 2.95), (.60, .05, 3.02), (1.60, 0, 2.35), (1.98, 0, 1.2), (2.10, 0, -.1)]
    sp = spline(q, 3)
    r = np.interp(np.linspace(0, 1, len(sp)), [0, .15, .34, .52, .70, .86, 1], [.98, .74, .60, .42, .50, .60, .86])
    Q = [cone(sp[i], sp[i+1], r[i], r[i+1]) for i in range(len(sp)-1)]
    Q += [ell((-2.65, .15, .10), (1.05, .95, .62)), ell((2.45, .05, .08), (.95, .90, .52)), ell((-2.75, .2, .9), (.55, .55, .55)), ell((-.3, .1, 3.25), (.75, .40, .22))]
    B = beds(.20, .085, 7, (.05, .02))
    pal = [lin(c) for c in ('#c8703e', '#e09a66', '#b05a34', '#d88a54', '#efc090', '#a04c2c')]
    def tone(P):
        L = B.layer(P)
        c = np.array(pal)[(L*7+L//3) % 6]
        fade = np.clip(1-(P[:, 2]-.05)/.5+.3*waves(P, 3, 2), 0, 1)[:, None]*.7
        c = c*(1+.13*waves(P, 8, 3)-.22*np.clip(waves(P*[1, 1, .1], 6, 9), 0, 1))[:, None]
        return c*(1-fade)+np.array(lin('#dca468'))*fade
    sculpt(Q, .22, .066, 'stone', [slab((0, 0, -1.01), (9, 9, 1), .001)], both(B, crag(.55, .10, 6, (1, 1, .8), .5)), tol=.012, soft=38, shade=tone)
    # wind-rippled sand
    def sand(u, v):
        a, R = u*TAU, v
        x, y = 3.55*R*math.cos(a), 1.95*R*math.sin(a)
        h = .16*(1-R**2.5)*(1+.4*wn(x, y, 1.4, 3))+.016*math.sin(x*9+2.4*math.sin(y*2)+y*3)*(1-R**6)
        return x, y, max(0, h)
    ground(sand, 72, 22, lambda P, u, v: np.array(blend('#c88a50', '#f0c88c', .5+.5*math.sin(P[0]*9+2.4*math.sin(P[1]*2)+P[1]*3+.6))), 'sand', True)
    for i in range(17):
        a = i*2.4
        k = g.uniform(.15, .55)
        x, y = 2.6*math.cos(a)*g.uniform(.4, 1.1), -1.05+.55*math.sin(a)
        rock(k, k*.8, k*.55, (x, y, .05), 'stone'+('#c8703e', '#d88a54', '#b05a34')[i % 3], (0, 0, i*37), seed=i, cuts=16, sub=2)
    # cactus, thorn bush and dry grass
    with at(1.15, -1.0, .10):
        for P, r in (([(0, 0, 0), (0, 0, .5), (.01, 0, .92)], .085), ([(.07, 0, .38), (.22, 0, .42), (.25, 0, .70)], .055), ([(-.07, 0, .50), (-.19, 0, .54), (-.21, 0, .76)], .048)):
            P = spline(P, 6)
            n = 9
            sweep(P, lambda t, a, r=r: r*(.86+.14*abs(math.cos(a*n/2)))*(1 if t < .86 else max(.12, (1-((t-.86)/.14)**2))**.5), 'leaf', lambda t, a: np.array(blend('#3a6a36', '#8ab05a', abs(math.cos(a*n/2))**2)), n=n*4)
            for i in range(26):
                p = P[int((i+.5)/26*(len(P)-1))]
                a = TAU*(i*4 % n)/n
                fuzz_ = p+np.array([math.cos(a), math.sin(a), 0])*r
                for e in sides():
                    rod(fuzz_, fuzz_+np.array([math.cos(a+e*.5), math.sin(a+e*.5), .3])*.030, .0025, 'bone', .0005, 3)
        ball(.024, (.01, 0, .93), 'gloss#d83a6a', seg=10, rows=7)
        ball(.018, (.25, 0, .71), 'gloss#d83a6a', seg=10, rows=7)
    for x, y in ((-.9, -1.25), (-2.9, -.95), (2.75, -.95), (.1, -1.4), (-1.7, 1.1), (1.0, 1.2)):
        tuft(24, .30, .012, .06, 'straw', (x, y, .05), tint=('#a07a3a', '#e8cc84'))


@asset('nature', 'river-rocks-stream', LAND+' fishing', 'water creek terrain')
def _():
    rich(1.0)
    g = np.random.default_rng(43)
    mid = lambda y: .22*math.sin(y*1.7)
    bed = lambda x, y: .02+.42*min(1, max(0, (abs(x-mid(y))-.45)/.75))**1.4+.035*wn(x, y, 3, 2)
    def bank(u, v):
        x, y = (u-.5)*3.4, (v-.5)*2.8
        return x, y, bed(x, y)
    def tone(P, u, v):
        d = abs(P[0]-mid(P[1]))
        q = np.array(blend('#7a6a52', '#5a4632', min(1, d/.9)))
        k = np.clip((P[2]-.25)/.10+.5*wn(P[0], P[1], 5, 4), 0, 1)
        return q*(1-k)+np.array(blend('#4a6a2c', '#7a9a44', .5+.5*wn(P[0], P[1], 7, 5)))*k
    toned(bank, 44, 34, 'soil', lambda u, v: tone(np.array(bank(u, v)), u, v))
    # cut sides showing soil and stones
    for y, fl in ((-1.4, False), (1.4, True)):
        toned(lambda u, v: ((u-.5)*3.4, y, -.14+(bed((u-.5)*3.4, y)+.14)*v), 44, 3, 'soil', lambda u, v: np.array(blend('#3a2c20', '#6a5038', v)), flip=fl)
    for x, fl in ((-1.7, True), (1.7, False)):
        toned(lambda u, v: (x, (u-.5)*2.8, -.14+(bed(x, (u-.5)*2.8)+.14)*v), 34, 3, 'soil', lambda u, v: np.array(blend('#3a2c20', '#6a5038', v)), flip=fl)
    box(3.38, 2.78, .02, (0, 0, -.137), 'soil#3a2c20', b=0)
    # boulders breaking the flow
    big = ((-.28, -.55, .52), (.52, -.15, .46), (.02, .40, .58), (-.52, .85, .40), (.62, .95, .38), (.20, -1.12, .36), (-.75, -.05, .34))
    top = .205
    def water(u, v):
        y = (v-.5)*2.79
        w = .80+.05*math.sin(y*5)
        x = mid(y)+(u-.5)*2*w
        z = top+.010*math.sin(x*14+y*7)+.008*math.sin(y*23-x*9)+.018*(y/1.4)
        for a, b, r in big:
            d = math.hypot(x-a, y-b)
            z += .022*math.exp(-((d-r*.56)/.06)**2)-(.020*math.exp(-((x-a)/.10)**2-((y-b+r*.7)/.16)**2))
        return x, y, z
    def wt(u, v):
        x, y, z = water(u, v)
        q = np.array(blend('#1f5a5e', '#5fb0b4', min(1, abs(2*u-1)**1.6+.25+.25*wn(x*1.6, y*.7, 5, 9))))
        f = 0.
        for a, b, r in big:
            d = math.hypot(x-a, y-b)
            f = max(f, math.exp(-((d-r*.54)/.045)**2), .8*math.exp(-((x-a)/(r*.32))**2-((y-b+r*.85)/(r*.5))**2)*(.45+.75*wn(x*3, y*.8, 9, 6)))
        f = .85*f
        return q*(1-f)+np.array(lin('#f2fafa'))*f
    toned(water, 60, 100, 'liquid~.5', wt)
    for v_, fl in ((0, False), (1, True)):
        toned(lambda u, v: (lambda p: (p[0], p[1], p[2]*v+(1-v)*min(p[2], bed(p[0], p[1]))))(water(u, v_)), 60, 4, 'liquid~.5', lambda u, v: np.array(blend('#123c40', '#4a9aa0', v)), flip=fl)
    for i, (x, y, r) in enumerate(big):
        c = ('#7f7d78', '#94908a', '#6c6f73')[i % 3]
        sculpt([ell((0, 0, 0), (r*.60, r*.50, r*.42)), ell((r*.12, r*.08, r*.04), (r*.46, r*.42, r*.38))], r*.3, r*.075, 'stone', disp=lambda P: r*.05*waves(P.reshape(-1, 3), 3.4/r, i).reshape(P.shape[:-1]), at_=(x, y, .19), rot=(0, 0, 40*i), shade=lambda P: np.array(lin(c))*(np.where(P[:, 2] < .045, .50, 1.)*(1+.18*waves(P, 9, i)))[:, None])
        if i in (0, 2, 3, 6):
            moss(r*.42, (x, y, .19+r*.42), (1.15, .9, .2), ('#3a5a24', '#8ab04a'))
    # cobbles and pebbles
    for i in range(70):
        y = g.uniform(-1.32, 1.32)
        s = g.choice((-1, 1))
        x = mid(y)+s*g.uniform(.72, 1.12)
        k = g.uniform(.035, .13)
        ball(k, (x, y, bed(x, y)+k*.15), 'stone'+('#8d8a83', '#6f7276', '#a39a8a', '#7a6a5a', '#b0aaa0')[i % 5], s=(1, g.uniform(.65, .95), g.uniform(.45, .7)), rot=(0, 0, g.uniform(0, 180)), seg=12, rows=7)
    # reeds, ferns, bulrushes, grass and a fallen log
    for i in range(20):
        s = -1 if i % 2 else 1
        y = g.uniform(-1.25, 1.25)
        x = s*g.uniform(1.25, 1.6)
        tuft(18, g.uniform(.18, .32), .016, .09, at_=(x, y, bed(x, y)-.02), tint=GRASS)
    for x, y in ((-1.12, -.75), (1.16, .55), (1.05, -.95)):
        z = bed(x, y)
        tuft(14, .62, .020, .06, at_=(x, y, z-.03), tint=('#3a6a34', '#a8c468'), lean=.25)
        for k in range(3):
            a = k*2.1
            p = np.array((x+.04*math.cos(a), y+.04*math.sin(a), z))
            e = p+[.05*math.cos(a), .05*math.sin(a), .62+.07*k]
            rod(p, e, .006, 'leaf#7a8f3a', seg=6)
            lathe([(0, 0), (.016, .008), (.018, .06), (.014, .10), (0, .105)], e-[0, 0, .09], 'fur~.2#5a3418', 10)
    for x, y, a in ((-1.4, .55, 0), (1.45, -.35, 40), (-1.45, -1.1, 80)):
        for k in range(6):
            b = math.radians(a+k*60)
            d = np.array([math.cos(b), math.sin(b), 0])
            p = np.array((x, y, bed(x, y)))
            plume([p, p+d*.12+[0, 0, .16], p+d*.30+[0, 0, .20], p+d*.44+[0, 0, .12]], .085, 11, tint=('#2f6428', '#8cba4c'), r=(.006, .002))
    P = spline([(-1.45, .20, .42), (-.95, .28, .36), (-.45, .42, .30), (-.10, .62, .24)], 5)
    sweep(P, lambda t, a: .095*(1-.35*t)*(1+.08*math.sin(a*5+t*6)), 'bark', None, n=16)
    cyl(.078, .012, tuple(P[0]-[.004, 0, 0]), 'pine', rot=(0, -83, 0), seg=16)
    moss(.20, (-1.0, .28, .46), (1.5, .6, .22), ('#3a5a24', '#8ab04a'))


def torrent(f, w0, w1, n=13, nv=30, seed=0, m='liquid~.5'):
    """Falling water along the path f(v): a rippled ribbon with white threads."""
    def s_(u, v):
        p = np.asarray(f(v), float)
        w = w0+(w1-w0)*v
        return p[0]+(u-.5)*w+.02*math.sin(v*13+seed), p[1]-.10*math.cos((u-.5)*math.pi)*w-.025*math.sin(u*21+seed+3*math.sin(v*5)), p[2]
    def t_(u, v):
        k = np.clip(.42+.55*math.sin(u*31+seed+2.2*math.sin(v*4+u*5))*math.cos(u*13+v*3)+.55*v**3+.5*max(0, 1-v*9), 0, 1)
        return np.array(blend('#4a9ab4', '#f4fcff', k))
    toned(s_, n*3, nv, m, t_)


def foam(P, g, k=.09, m='wax#f4fbff'):
    """Froth heaped where water lands."""
    for p in P:
        r = k*g.uniform(.6, 1.4)
        ball(r, p, m, s=(1, 1, .5), seg=8, rows=5)


@asset('nature', 'waterfall-cliff', LAND, 'water rock terrain')
def _():
    rich(1.9)
    g = np.random.default_rng(44)
    tones = ('#5c625f', '#7c807a', '#949488', '#666a62')
    Q = [slab((0, 1.05, 1.5), (2.55, .55, 1.5), .2)]
    for x, y, w, h in ((-2.2, .55, .55, 3.0), (-1.4, .30, .55, 4.0), (-.78, .62, .35, 3.75), (.0, .92, .70, 3.12), (.86, .60, .38, 3.95), (1.5, .28, .55, 3.75), (2.25, .55, .50, 2.7), (-1.7, -.10, .55, 1.5), (1.75, -.12, .55, 1.25), (-.05, .52, .55, 1.62)):
        Q.append(slab((x, y+.2, h/2), (w, .52, h/2), .12, rot=(g.uniform(-3, 3), g.uniform(-4, 4), g.uniform(-12, 12))))
    sculpt(Q, .10, .068, 'stone', [slab((0, 0, -1.02), (9, 9, 1), .001)], both(crag(.62, .19, 13, (1, 1, 1.7)), crag(.24, .06, 15)), tol=.014, soft=34, shade=rocktone(tones, 5, .8, '#3a4030', 0, .9, .45))
    # two-step fall into the pool, with side threads
    torrent(lambda v: (.0, np.interp(v, (0, .10, .16, 1), (1.05, .42, .24, .10)), np.interp(v, (0, .10, .16, 1), (3.24, 3.22, 3.10, 1.62))), .80, .98, 14, 26, 1)
    torrent(lambda v: (-.02, np.interp(v, (0, .14, .24, 1), (.30, -.14, -.30, -.52)), np.interp(v, (0, .14, .24, 1), (1.72, 1.68, 1.52, .10))), 1.02, 1.30, 15, 24, 4)
    torrent(lambda v: (-.86, np.interp(v, (0, .12, 1), (.20, -.08, -.42)), np.interp(v, (0, .12, 1), (1.62, 1.55, .10))), .16, .24, 4, 18, 7)
    torrent(lambda v: (.92, np.interp(v, (0, .12, 1), (.20, -.12, -.40)), np.interp(v, (0, .12, 1), (1.48, 1.42, .10))), .14, .26, 4, 18, 9)
    # plunge pool
    def pool(u, v):
        a, r = u*TAU, v
        R = 1.95*(1+.06*math.sin(3*a)+.05*math.sin(5*a+1))
        x, y = R*r*math.cos(a), -1.05+R*.78*r*math.sin(a)
        d = math.hypot(x, (y+.55)*1.1)
        return x, y, .13+.020*math.sin(d*17)*math.exp(-d*.9)
    def pt(u, v):
        x, y, z = pool(u, v)
        d = math.hypot(x*.85, (y+.50)*1.2)
        f = np.clip(1.25-d*1.25+.3*math.sin(x*17)*math.sin(y*19), 0, 1)
        f = max(f, .7*max(0, math.sin(d*17))**8*math.exp(-d*.7), max(0, v-.94)*8)
        return np.array(blend('#175a66', '#4fb0b8', v**1.5))*(1-f)+np.array(lin('#eefafc'))*f
    toned(pool, 72, 26, 'liquid~.5', pt, loop=True)
    def shore(u, v):
        a = u*TAU
        R = (1.86+.52*v)*(1+.06*math.sin(3*a)+.05*math.sin(5*a+1))
        return R*math.cos(a), -1.05+R*.78*math.sin(a), max(0, (.05+.18*math.sin(math.pi*min(1, v*1.15))**1.2)*(1 if v < .98 else 0))
    toned(shore, 60, 6, 'soil', lambda u, v: np.array(blend('#5a5040', '#4a6a30', np.clip((v-.35)*2.4+.4*math.sin(u*70), 0, 1))), loop=True)
    foam([(g.normal(0, .36), -.62+g.normal(0, .12), .14) for _ in range(44)]+[(g.normal(0, .34), -.02+g.normal(0, .06), 1.66) for _ in range(18)], g, .06)
    for i in range(26):
        a = math.pi*(.94+1.12*i/25)
        k = g.uniform(.16, .50)
        rock(k, k*.85, k*.62, (2.02*math.cos(a), -1.05+1.62*math.sin(a), .04), 'stone'+tones[i % 4], (0, 0, i*31), seed=i, cuts=15, sub=2 if k > .3 else 1)
    for x, y, k in ((-.75, -1.35, .42), (.72, -1.10, .36), (.15, -1.75, .30)):
        rock(k, k*.8, k*.62, (x, y, .02), 'stone#5c625f', (0, 0, x*90), seed=int(k*100), cuts=15, sub=2)
        moss(k*.42, (x, y, k*.62+.02), (1, .8, .2), ('#3f6426', '#8ab44a'))
    for x, y, z, r in ((-1.4, .35, 4.2, .52), (1.5, .35, 3.95, .52), (-2.2, .6, 3.2, .45), (2.25, .6, 2.9, .45), (-1.7, -.2, 1.7, .48), (1.75, -.2, 1.45, .46), (-.8, .6, 3.95, .32), (.88, .6, 4.15, .32)):
        moss(r, (x, y, z), (1.15, .9, .22), ('#3f6426', '#8ab44a'))
    for x, y, z, n in ((-1.5, -.40, 1.42, 7), (1.62, -.42, 1.18, 7), (-2.05, -1.0, .15, 6), (2.0, -1.05, .15, 6), (-1.15, .02, 3.75, 6), (1.2, .0, 3.55, 6)):
        for k in range(n):
            b = math.radians(200+k*140/n)
            d = np.array([math.cos(b), math.sin(b), 0])
            p = np.array((x, y, z))
            plume([p, p+d*.16+[0, 0, .18], p+d*.38+[0, 0, .15], p+d*.52+[0, 0, -.02]], .10, 10, tint=('#2a6428', '#8cc04c'), r=(.007, .002))
    for i in range(12):
        a = math.pi*(1.02+.96*i/11)
        tuft(16, .30, .018, .09, at_=(2.22*math.cos(a), -1.05+1.78*math.sin(a), .10), tint=GRASS)


@asset('nature', 'crater-meteor', LAND+' space-exploration colony-sim', 'impact terrain space rock')
def _():
    g = np.random.default_rng(45)
    prof = lambda r: float(np.interp(r, [0, .75, 1.05, 1.12, 1.35, 1.42, 1.62, 1.78, 2.05, 2.75], [.04, .10, .30, .34, .62, .68, .98, .90, .55, .02]))
    def land(u, v):
        a, r = u*TAU, .02+2.73*v
        w = math.sin(min(1, r/1.6)*math.pi/2)
        ray = max(0, math.sin(a*9+1.3*math.sin(a*2)))**3
        z = prof(r*(1+.05*math.sin(a*3+1)*w))*(1+(.13*math.sin(a*5)+.07*math.sin(a*11))*w)+(.05*ray*max(0, 2.75-r)*(r > 1.6)*min(1, (r-1.6)*3))+.035*wn(r*math.cos(a), r*math.sin(a), 4, 3)*min(1, (2.75-r)*3)
        z -= .085*(1-abs(wn(r*math.cos(a), r*math.sin(a), 3.2, 21)))**5*min(1, max(0, 2.6-r)*2)*min(1, r)-.028*wn(r*math.cos(a), r*math.sin(a), 11, 22)*min(1, max(0, 2.75-r)*3)
        return r*math.cos(a), r*math.sin(a), max(0, z)
    def tone(P, u, v):
        r, a = .02+2.73*v, u*TAU
        ray = max(0, math.sin(a*9+1.3*math.sin(a*2)))**3
        q = np.array(blend('#241d1a', '#7a6250', np.clip((r-.6)/1.0, 0, 1)))
        q = q*(1-.55*ray*np.clip((r-1.55)*4, 0, 1)*np.clip((2.75-r)*1.5, 0, 1))
        for b in (1.08, 1.38):
            q = q*(1+.5*math.exp(-((r-b)/.03)**2))
        c = (1-abs(wn(P[0], P[1], 3.2, 21)))**5
        q = q*(1-.45*c)+np.array(lin('#b08a62'))*.45*max(0, wn(P[0], P[1], 2.1, 25))*np.clip((r-1.3)*2, 0, 1)
        return q*(1+.20*wn(P[0], P[1], 9, 7))
    ground(land, 150, 62, tone, 'soil', True)
    # molten fissures running up the wall
    for i in range(11):
        a = i*TAU/11+g.uniform(-.2, .2)
        q, n = [], 22
        L = g.uniform(1.0, 1.75)
        for k in range(n):
            r = .45+(L-.45)*k/(n-1)
            b = a+.10*math.sin(k*.78+i)+.06*math.sin(k*1.7)+.03*math.sin(k*3.1+i)
            u = (b/TAU) % 1
            q.append(np.array(land(u, (r-.02)/2.73))+[0, 0, .004])
        tube(q, [(.040*(1-k/n)+.006)*(1+.35*math.sin(k*2.3+i)) for k in range(n)], 'glow#ff5a14*1.6', 6, 0)
    # the meteorite: cratered crust split over a molten heart
    with at(.02, 0, .52, (12, -14, 30), 1.18):
        pits = [np.array(p)/np.linalg.norm(p) for p in g.normal(size=(15, 3))]
        def relief(P):
            Q = P.reshape(-1, 3)
            d = Q/np.maximum(np.linalg.norm(Q, axis=1), 1e-6)[:, None]
            o = .030*waves(Q, 5, 2)
            for k, p in enumerate(pits):
                e = np.arccos(np.clip(d @ p, -1, 1))/(.16+.14*((k*7) % 5)/5)
                o = o+np.where(e < 1, -.055*(1-e*e), .020*np.exp(-((e-1)/.22)**2))
            c = np.abs(waves(Q, 4.2, 11))
            return (o-.13*np.exp(-(c/.055)**2)).reshape(P.shape[:-1])
        def burnt(P):
            c = np.abs(waves(P, 4.2, 11))
            k = np.exp(-(c/.12)**2)[:, None]
            return np.array(lin('#4a4442'))*(1+.3*waves(P, 14, 3))[:, None]*(1-k)+np.array(lin('#7a2a10'))*k
        sculpt([ell((0, 0, .10), (.62, .54, .50)), ell((.18, .10, .16), (.44, .44, .42))], .12, .030, 'stone', disp=relief, shade=burnt, soft=60)
        sculpt([ell((0, 0, .10), (.592, .512, .472)), ell((.18, .10, .16), (.412, .412, .392))], .12, .07, 'glow#ff6a1a*1.7', base='#ffffff')
    for i in range(34):
        a, r = i*2.4, 1.0+1.6*((i*7) % 34)/34
        k = g.uniform(.07, .27)
        x, y, z = land((a/TAU) % 1, (r-.02)/2.73)
        rock(k, k*.85, k*.65, (x, y, z-.02), 'stone'+('#3a3230', '#54463c', '#6a5848')[i % 3], (0, 0, i*40), seed=i, cuts=14, sub=2 if k > .15 else 1)
        if i % 6 == 0:
            ball(k*.30, (x+k*.3, y-k*.35, z+.02), 'glow#ff6a1f*1.5', s=(1, 1, .6), seg=8, rows=5)
    # drifting smoke and sparks
    for i in range(9):
        a = i*2.4
        ball(.016, (.5*math.cos(a), .5*math.sin(a), 1.05+.09*i), 'glow#ffb04a*2', seg=6, rows=4)
    for x, y in ((-.62, .30), (.66, -.22), (.10, -.66)):
        flame(.32, .10, (x, y, .10), 3)


@asset('nature', 'ice-formation-spikes', LAND, 'snow frozen crystal arctic')
def _():
    g = np.random.default_rng(46)
    ices = 'gem#8fd4ee', 'gem#b8e8f8', 'gem#6cbce4', 'gem#d8f4fc'
    def snow(u, v):
        a, r = u*TAU, 1.62*v
        z = .32*(1-v**2.2)*(1+.22*math.sin(a*3+1)+.12*math.sin(a*7))+.03*math.sin(a*11+r*6)*(1-v)
        return r*(1+.06*math.sin(a*5))*math.cos(a), r*(1+.06*math.sin(a*5))*math.sin(a), max(0, z)
    ground(snow, 72, 16, lambda P, u, v: np.array(blend('#dcecfa', '#ffffff', .5+.5*math.sin(u*TAU*3+1+v*4))), 'snow', True)
    # a bed of glacier ice under the cluster
    sculpt([ell((0, 0, .14), (.95, .85, .28)), ell((.55, .30, .14), (.55, .45, .24)), ell((-.6, -.25, .12), (.55, .42, .22))], .12, .060, 'gem', disp=crag(.28, .10, 3), soft=12, shade=lambda P: np.array(lin('#7ac4e4'))*(.75+.6*np.clip(P[:, 2:3]/.45, 0, 1)))
    # great spikes, each bundled from several blades
    for i in range(19):
        a, r = i*2.4, .92*math.sqrt(i/19)
        k = 1-r*.66
        x, y = r*math.cos(a), r*math.sin(a)
        tl = (-30*r*math.sin(a)+g.uniform(-5, 5), 30*r*math.cos(a)+g.uniform(-5, 5), 0)
        H, R = g.uniform(1.55, 2.35)*k, .205*k+.05
        icespike(R, H, (x, y, .08), tl, ices[i % 3], g, 6)
        with at(x, y, .08, tl):
            for j in range(3):
                b = j*2.1+i
                icespike(R*.48, H*g.uniform(.38, .66), (R*.72*math.cos(b), R*.72*math.sin(b), 0), (-7*math.sin(b), 7*math.cos(b), 0), ices[(i+j+1) % 4], g, 5)
            if i % 2 == 0:
                # snow caught on the weather side
                lathe([(R*1.16, H*.12), (R*1.22, H*.17), (R*1.04, H*.22), (R*.9, H*.22)], m='snow', seg=14)
    for i in range(24):
        a = i*TAU/24+g.uniform(-.1, .1)
        r = g.uniform(1.0, 1.35)
        icespike(g.uniform(.035, .075), g.uniform(.18, .48), (r*math.cos(a), r*math.sin(a), .06), (-30*math.sin(a), 30*math.cos(a), 0), ices[i % 4], g, 5)
    for i in range(16):
        a = i*2.4
        r = 1.42*(.72+.28*((i*5) % 8)/8)
        k = g.uniform(.05, .13)
        rock(k*1.5, k*1.2, k, (r*math.cos(a), r*math.sin(a), .03), ices[i % 4], (0, 0, i*50), seed=i, sub=1)
    for i in range(12):
        a = i*TAU/12+.2
        k = g.uniform(.13, .24)
        blob(k, (1.12*math.cos(a), 1.12*math.sin(a), .10), 'snow', (1.35, 1, .55), (0, 0, math.degrees(a)), n=.08, sub=3)


@asset('nature', 'volcano-lava-small', LAND, 'mountain fire terrain diorama')
def _():
    g = np.random.default_rng(47)
    flows = ((-1.75, 1.0), (-.55, .72), (2.45, .86), (.85, .52))
    path = lambda a0, r: a0+.16*math.sin(r*4.5+a0)+.07*math.sin(r*11)
    def near(a, r):
        """Distance to the nearest lava channel."""
        d = 9.
        for a0, l in flows:
            if r < .42+1.95*l+.12:
                q = (a-path(a0, r)+math.pi) % TAU-math.pi
                d = min(d, abs(q)*r)
        return d
    def hgt(a, r):
        if r < .40:
            return 1.52+.05*(r/.4)
        z = 3.45*max(0, 1-(r/2.75)**.60)
        ridge = abs(math.sin(a*5.5+.9*math.sin(a*2)+r*1.3))**.7
        z = z*(1+.10*math.sin(a*3+1))-.20*ridge*min(1, (r-.4)*1.8)*min(1, max(0, 2.75-r)*1.2)
        z += .045*wn(r*math.cos(a), r*math.sin(a), 5, 2)*min(1, (2.75-r)*2)
        z += (.030*wn(r*math.cos(a), r*math.sin(a), 13, 12)-.075*(1-abs(wn(a*3.2, r*.5, 2.6, 14)))**6)*min(1, max(0, 2.72-r)*2)*min(1, r)
        z = min(z, 2.06+.10*math.sin(a*4+.6)+.05*math.sin(a*9))
        d = near(a, r)
        lip = min((abs((a-path(a0, r)+math.pi) % TAU-math.pi) for a0, _ in flows))
        if r < .62:
            z -= .30*math.exp(-(lip/.22)**2)*(1-(r-.40)/.22*.6)
        z += .055*math.exp(-((d-.17)/.05)**2)-.055*math.exp(-(d/.10)**2)
        return max(0, z)
    rs = np.r_[0, .2, .38, .40, .44, .49, .55, np.linspace(.62, 2.75, 60)]
    def land(u, v):
        a = u*TAU
        return v*math.cos(a), v*math.sin(a), hgt(a, v)
    def tone(u, v):
        a = u*TAU
        z = hgt(a, v)
        q = np.array(blend('#5a4a44', '#2c2626', np.clip(z/2.0, 0, 1)))
        q = q*(1+.22*wn(v*math.cos(a), v*math.sin(a), 6, 8))*(1-.35*abs(math.sin(a*5.5+.9*math.sin(a*2)+v*1.3)))
        q = q*(1-.5*(1-abs(wn(a*3.2, v*.5, 2.6, 14)))**6)+np.array(lin('#7a6a60'))*.35*max(0, wn(v*math.cos(a), v*math.sin(a), 13, 12))
        d = near(a, v)
        k = math.exp(-(d/.20)**2)
        if v < .56:
            k = max(k, .8)
        return q*(1-k*.75)+np.array(lin('#8a2a10'))*k*.75
    toned(land, 176, 0, 'stone', tone, loop=True, vs=rs)
    # crater lake with a broken crust
    cyl(.47, .03, (0, 0, 1.68), 'glow#ff7a1a*1.7', seg=36, b=0)
    for i in range(15):
        a, r = i*2.4, .40*math.sqrt((i+.5)/15)
        extr([(k*math.cos(b), k*math.sin(b)) for b, k in ((j*TAU/6+i, g.uniform(.035, .065)) for j in range(6))], .022, (r*math.cos(a), r*math.sin(a), 1.716), 'stone#2a2220', 'xy', b=.004)
    # rivers of lava, brightest in the middle, rafts of crust riding on them
    for a0, l in flows:
        R = np.linspace(.40, .42+1.95*l, 64)
        W = [.10+.03*math.sin(r*7)+.014*math.sin(r*31+a0)+.05*max(0, (r-1.9*l)/.6) for r in R]
        W[-1] = .03
        for k, (w, dz, c) in enumerate(((1.0, .012, 'glow#e83a08*1.5'), (.55, .026, 'glow#ffa02a*1.9'))):
            V = []
            for r, wd in zip(R, W):
                a = path(a0, r)
                p = np.array((r*math.cos(a), r*math.sin(a)))
                s = np.array((-math.sin(a), math.cos(a)))
                z = max(hgt(a, r), 1.70 if r < .47 else 0)
                for e, h in ((-1, -.05), (-.5, .02), (.5, .02), (1, -.05)):
                    V.append((*(p+s*e*wd*w), z+h+dz+.01))
            F = [f for i in range(len(R)-1) for j in range(3) for f in ((i*4+j, (i+1)*4+j, (i+1)*4+j+1), (i*4+j, (i+1)*4+j+1, i*4+j+1))]
            emit(V, F, c, soft=70)
        for i in range(6, 62, 5):
            i += int(g.integers(-2, 3))
            a = path(a0, R[i])
            e = g.uniform(-.55, .55)*W[i]
            rock(g.uniform(.05, .10), g.uniform(.035, .07), .035, (R[i]*math.cos(a)-e*math.sin(a), R[i]*math.sin(a)+e*math.cos(a), hgt(a, R[i])+.035), 'stone#2a2220', (0, 0, math.degrees(a)), seed=i, sub=1)
    # ash column of billowing smoke
    Q = []
    for i in range(20):
        t = i/19
        a = i*2.4
        r = .10+.42*t**.9
        Q.append(ell((.10*math.sin(t*5)+.20*t+r*.62*math.cos(a), r*.62*math.sin(a), 1.92+1.75*t), (.17+.20*t,)*3))
    Q.append(cone((0, 0, 1.75), (.12, 0, 3.4), .20, .36))
    sculpt(Q, .05, .040, 'wax', disp=lambda P: (.10*np.abs(waves(P.reshape(-1, 3), 3.6, 4))**.8).reshape(P.shape[:-1]), tol=.004, soft=80, shade=lambda P: np.array(lin('#8a8480'))*(.45+.75*np.clip((P[:, 2:3]-1.8)/1.7, 0, 1))+np.array(lin('#ff6a20'))*.55*np.exp(-((P[:, 2:3]-1.75)/.35)**2))
    for i in range(14):
        a = i*2.4
        t = i/14
        p = np.array(((.25+.45*t)*math.cos(a), (.25+.45*t)*math.sin(a), 2.05+.75*math.sin(t*3)))
        rock(.05, .045, .04, tuple(p), 'glow#ff7a1a*1.7', (0, 0, i*40), seed=i, sub=1)
    for i in range(22):
        a = i*2.4
        r = 1.55+1.05*((i*5) % 22)/22
        if near(a % TAU, r) > .25:
            k = g.uniform(.10, .30)
            rock(k, k*.85, k*.7, (r*math.cos(a), r*math.sin(a), hgt(a, r)-.02), 'stone'+('#3a3230', '#4a403c')[i % 2], (0, 0, i*40), seed=i, cuts=14, sub=2)
    # charred trees on the lower slopes
    for i, (a, r) in enumerate(((.1, 2.15), (1.55, 2.2), (3.6, 2.1), (5.0, 2.35), (1.95, 2.45))):
        with at(r*math.cos(a), r*math.sin(a), hgt(a, r)-.03, (0, 0, i*70), .9+.1*(i % 3)):
            tube([(0, 0, 0), (.01, 0, .22), (.04, .01, .46)], [.030, .020, .005], 'bark#2a221e', 7, 3)
            for k in range(5):
                b = k*2.2
                z = .16+.055*k
                tube([(.015, 0, z), (.07*math.cos(b), .07*math.sin(b), z+.06), (.13*math.cos(b), .13*math.sin(b), z+.09)], [.010, .007, .002], 'bark#2a221e', 5, 0)


@asset('nature', 'floating-island-grass', LAND+' 3d-platformer', 'sky terrain fantasy')
def _():
    g = np.random.default_rng(48)
    save(1.1)
    rich(2.5)
    with at(0, 0, 2.45):
        rim = lambda a: 1.62*(1+.07*math.sin(3*a+.5)+.05*math.sin(5*a)+.025*math.sin(11*a))
        # hanging rock with ragged roots of stone
        Q = [ell((0, 0, -.16), (1.42, 1.36, .30)), ell((.05, .05, -.55), (1.12, 1.02, .52)), cone((0, 0, -.8), (.10, .02, -1.95), .72, .10)]
        for i in range(9):
            a = i*TAU/9+.3
            r = g.uniform(.55, 1.05)
            Q.append(cone((r*math.cos(a), r*math.sin(a), -.35), (r*.86*math.cos(a), r*.86*math.sin(a), -g.uniform(.85, 1.55)), .34, .06))
        B = beds(.16, .05, 5, (.06, .03))
        sculpt(Q, .12, .054, 'stone', [slab((0, 0, 1.02), (4, 4, 1), .001)], both(crag(.42, .13, 21, (1, 1, 1.5)), B), tol=.010, soft=34, shade=lambda P: rocktone(('#6a5a4a', '#8a7a66', '#a08e78', '#746454'), 4, 1.)(P)*(.55+.55*np.clip((P[:, 2:3]+1.9)/1.9, 0, 1)))
        # soil lip and turf with an overhanging fringe
        hill = lambda x, y: .10+.10*math.exp(-((x-.5)**2+(y-.45)**2)/.35)+.05*wn(x, y, 2, 3)-.10*math.exp(-((x+.55)**2+(y+.10)**2)/.09)
        def turf(u, v):
            a = u*TAU
            if v <= .86:
                r = rim(a)*v/.86
                e = r/rim(a)
                return r*math.cos(a), r*math.sin(a), hill(r*math.cos(a), r*math.sin(a))*(1-e**8)+.03
            t = (v-.86)/.14
            r = rim(a)*(1+.035*math.sin(t*math.pi)-.10*t)
            return r*math.cos(a), r*math.sin(a), .03-(.17+.09*math.sin(a*17)+.05*math.sin(a*29+1))*t
        toned(turf, 96, 0, 'moss', lambda u, v: np.array(blend('#4f8a30', '#9ccc54', .5+.5*wn(*turf(u, v)[:2], 3.2, 6)))*(1 if v < .87 else 1.15), loop=True, vs=np.r_[np.linspace(0, .86, 17), .89, .92, .96, 1])
        for i in range(70):
            a = i*TAU/70+g.uniform(-.03, .03)
            r = rim(a)
            tuft(7, .16, .018, .04, at_=(r*math.cos(a)*.985, r*math.sin(a)*.985, .02), tint=('#4f8a30', '#a8d45c'), lean=1.3)
        for i in range(34):
            a, r = i*2.4, 1.45*math.sqrt((i+.5)/34)
            x, y = r*math.cos(a), r*math.sin(a)
            if math.hypot(x+.55, y+.10) > .42 and math.hypot(x+.75, y+.75) > .3:
                tuft(12, g.uniform(.12, .22), .015, .07, at_=(x, y, hill(x, y)+.01), tint=('#4f8a30', '#a8d45c'))
        # spring-fed pond spilling over the edge
        toned(lambda u, v: (-.55+.34*v*(1+.08*math.sin(u*TAU*3))*math.cos(u*TAU), -.10+.30*v*(1+.08*math.sin(u*TAU*3))*math.sin(u*TAU), .080+.004*math.sin(v*18)), 32, 5, 'liquid~.4', lambda u, v: np.array(blend('#1f7a94', '#7ad4dc', v**2)), loop=True)
        V = spline([(-.80, -.22, .085), (-1.05, -.42, .072), (-1.22, -.62, .066), (-1.38, -.78, .050), (-1.47, -.87, -.05), (-1.50, -.90, -.5), (-1.51, -.91, -1.35)], 5)
        def rill(u, v):
            i = v*(len(V)-1)
            p = np.array([np.interp(i, range(len(V)), V[:, k]) for k in range(3)])
            s = np.array((.62, -.78, 0))
            return tuple(p+s*(u-.5)*(.13+.10*v)+np.array((-.78, -.62, 0))*.02*math.sin(u*math.pi))
        toned(rill, 10, 34, 'liquid~.4', lambda u, v: np.array(blend('#3fa4bc', '#f4fcff', np.clip(.3+.6*math.sin(u*26+3*math.sin(v*9))+.9*max(0, v-.5), 0, 1))), flip=True)
        for i in range(13):
            a = i*TAU/13
            if not 3.4 < a < 4.1:
                k = g.uniform(.07, .13)
                rock(k*1.3, k, k*.7, (-.55+.38*math.cos(a), -.10+.34*math.sin(a), .07), 'stone#9a948a', (0, 0, i*40), seed=i, sub=1)
        # broad old tree with roots gripping the hill
        x, y = .50, .42
        z = hill(x, y)
        with at(x, y, z):
            P = spline([(0, 0, -.05), (.03, -.01, .30), (-.04, .02, .62), (.02, .0, .92)], 5)
            sweep(P, lambda t, a: (.15-.075*t+.10*max(0, 1-t*5)**2)*(1+.10*math.sin(a*5+t*3)), 'bark', None, n=18)
            for i in range(6):
                b = i*TAU/6+.4
                d = np.array((math.cos(b), math.sin(b), 0))
                tube([d*.10+[0, 0, .10], d*.24+[0, 0, .03], d*.40+[0, 0, -.05]], [.055, .036, .010], 'bark', 7, 2)
            T_ = []
            for i, (b, l, h) in enumerate(((20, .52, .62), (95, .46, .70), (165, .54, .60), (240, .48, .68), (310, .50, .74), (60, .20, .92), (200, .22, .92))):
                d = np.array((math.cos(math.radians(b)), math.sin(math.radians(b)), 0))
                p0 = P[int((h/.92)*(len(P)-1))]
                e = p0+d*l+[0, 0, .36]
                tube([p0, p0+d*l*.5+[0, 0, .12], e], [.050, .036, .014], 'bark', 7, 2)
                T_.append((e+[0, 0, .05], d))
            T_ += [((0, 0, 1.36), None), ((.15, -.18, 1.24), None)]
            foliage(T_, .40, 90, .15, .09, tint=('#2f6a28', '#9ccc50'))
            # a rope swing
            for s in sides():
                rod((-.36+s*.07, -.36, .90), (-.36+s*.07, -.40, .18), .006, 'rope', seg=5)
            box(.20, .08, .018, (-.36, -.40, .17), 'oak', b=.004)
        # stepping stones, mossy rocks, mushrooms and flowers
        for i in range(6):
            x, y = .85-.17*i, -.95+.16*i
            cyl(.085, .035, (x, y, hill(x, y)+.015), 'stone#a8a296', seg=9, b=.01)
        for x, y, k in ((-.75, .78, .46), (-1.05, .50, .30), (1.15, -.30, .34)):
            rock(k, k*.8, k*.72, (x, y, hill(x, y)-.03), 'stone#8a8478', (0, 0, x*60), seed=int(k*90), cuts=16, sub=3)
            moss(k*.36, (x, y, hill(x, y)+k*.72), (1, .8, .25), ('#4a7a28', '#9ac44c'))
        for i in range(28):
            a, r = i*2.4+.7, 1.38*math.sqrt((i+.5)/28)
            x, y = r*math.cos(a), r*math.sin(a)
            if math.hypot(x+.55, y+.10) < .45 or math.hypot(x-.5, y-.42) < .28:
                continue
            z = hill(x, y)+.02
            h = g.uniform(.12, .20)
            rod((x, y, z-.02), (x+.01, y, z+h), .004, 'leaf#6a9a3a', seg=4)
            c = ('#f6d24a', '#ee6a92', '#ffffff', '#8a7af0')[i % 4]
            for k in range(6):
                b = k*TAU/6
                ball(.017, (x+.01+.020*math.cos(b), y+.020*math.sin(b), z+h), 'gloss'+c, s=(1, 1, .35), seg=7, rows=4)
            ball(.012, (x+.01, y, z+h+.005), 'gloss#f0a020', seg=7, rows=5)
        # roots and vines dangling below
        for i in range(13):
            a = i*TAU/13+.2
            r = rim(a)*.94
            L = g.uniform(.35, .95)
            p = np.array((r*math.cos(a), r*math.sin(a), -.04))
            d = np.array((math.cos(a), math.sin(a), 0))
            q = spline([p, p+d*.05-[0, 0, L*.35], p-d*.02-[0, 0, L*.7], p+d*.03-[0, 0, L]], 4)
            tube(q, [.012*(1-t)+.003 for t in np.linspace(0, 1, len(q))], 'bark' if i % 2 else 'leaf#5a7a34', 5, 0)
            if i % 2 == 0:
                for t in range(2, len(q)):
                    for s in sides():
                        with at(*q[t], (0, 0, math.degrees(a)+s*75)):
                            leaf(.085, .05, (0, 0, 0), m='leaf#6aa83c', rot=(0, 40, 0), n=2)
        # chunks of rock drifting beside it
        for i, (a, r, z, k) in enumerate(((.5, 1.75, -.75, .30), (2.2, 1.7, -.95, .24), (3.9, 1.65, -1.25, .20), (5.3, 1.8, -.55, .26), (1.3, 1.45, -1.55, .15))):
            rock(k, k*.85, k*1.2, (r*math.cos(a), r*math.sin(a), z), 'stone#8a7a66', (g.uniform(-25, 25), 0, i*70), seed=i+50, cuts=16, sub=2)


@asset('nature', 'cave-entrance', LAND+' dungeon-crawler', 'rock terrain dark tunnel')
def _():
    rich(3.3)
    g = np.random.default_rng(49)
    tones = ('#6c6a63', '#87847a', '#9c978a', '#736f66')
    Q = [ell((0, .75, .55), (2.35, 1.45, 1.85)), ell((-1.45, .55, .35), (1.10, 1.0, 1.25)), ell((1.55, .60, .30), (1.05, 1.0, 1.05)), ell((.35, .95, 1.75), (1.05, .85, .75)), slab((0, -.42, 1.95), (1.05, .42, .20), .10, rot=(-8, 4, 0)), slab((-1.02, -.55, .85), (.28, .34, .95), .08, rot=(0, 6, 8)), slab((1.05, -.52, .75), (.30, .34, .88), .08, rot=(0, -7, -6))]
    cut = [ell((.0, -.35, .52), (.74, 1.0, 1.08)), ell((.08, .55, .55), (.70, .85, .92)), slab((0, 0, -1.02), (9, 9, 1), .001)]
    def stone_(P):
        q = rocktone(tones, 8, .8, '#4a4434', 0, .6, .35)(P)
        d = np.clip((P[:, 1]+.75)/1.2, 0, 1)*(np.abs(P[:, 0]) < .80)*(P[:, 2] < 1.62)
        return q*(1-.90*d)[:, None]
    sculpt(Q, .12, .066, 'stone', cut, both(crag(.60, .19, 31, (1, 1, 1.2)), crag(.24, .06, 33)), tol=.014, soft=34, shade=stone_)
    # trodden floor leading inside
    def floor(u, v):
        a = u*TAU
        k = v*(1+.05*math.sin(a*5+1)+.03*math.sin(a*9))
        x, y = 2.75*k*math.cos(a), -.30+1.72*k*math.sin(a)
        return x, y, max(0, .02+(.05*abs(wn(x, y, 2.4, 3))+.05*min(1, abs(x)/1.2))*(1-v**5)-.02*v**8)
    def trod(P, u, v):
        x, y = P[0], P[1]
        q = np.array(blend('#6a563c', '#56702f', np.clip(abs(x)*1.1-.55+.5*wn(x, y, 3, 5), 0, 1)))
        return q*(1-.85*np.clip((y+.55)*1.2, 0, 1)*(abs(x) < .9))
    ground(floor, 72, 26, trod, 'soil', True)
    box(1.7, .05, 1.8, (.05, 1.25, .0), 'black', b=0)
    # stalactites and stalagmites guarding the mouth like teeth
    for x, l, r in ((-.52, .42, .075), (-.33, .66, .10), (-.10, .34, .06), (.12, .74, .105), (.33, .40, .07), (.52, .56, .085), (-.42, .28, .05), (.22, .30, .05)):
        zt = 1.66-.75*x*x
        lathe([(0, -l), (r*.18, -l*.92), (r*.36, -l*.62), (r*.62, -l*.30), (r*.95, -l*.08), (r*1.5, .10), (0, .12)], (x, -.52+.10*math.sin(x*20), zt), 'stone#8a8678', 12, flute=(5, .10), sm=2)
    for x, y, h, r in ((-.60, -.55, .42, .11), (.62, -.50, .52, .12), (-.48, -.15, .30, .08), (.46, -.05, .34, .09)):
        lathe([(0, 0), (r*1.5, 0), (r, h*.18), (r*.66, h*.45), (r*.40, h*.75), (r*.15, h*.95), (0, h)], (x, y, .02), 'stone#7a766a', 12, flute=(5, .10), sm=2)
    # something is watching from the dark
    for x, y, z, k in ((-.12, .62, .74, 1.), (.38, .80, .44, .7)):
        for s in sides():
            ball(.034*k, (x+s*.075*k, y, z), 'glow#ffc83a*1.8', s=(1.3, .5, .8), rot=(0, s*18, 0), seg=12, rows=8)
            box(.008*k, .010, .040*k, (x+s*.075*k, y-.018*k, z-.020*k), 'black', b=0)
    for i in range(26):
        s = -1 if i % 2 else 1
        k = g.uniform(.12, .62)*(1 if i % 3 else .6)
        rock(k, k*.85, k*.65, (s*g.uniform(.85, 2.35), -.95-g.uniform(0, .70), .008+.002*i), 'stone'+tones[i % 4], (0, 0, i*37), seed=i+7, cuts=16, sub=2)
    for x, y, z, r in ((0, -.35, 2.4, .62), (-1.3, .1, 1.9, .55), (1.45, .15, 1.7, .52), (.5, .9, 2.8, .60), (-.6, .9, 2.7, .55), (-1.9, .2, 1.2, .40), (2.0, .2, 1.0, .40)):
        moss(r, (x, y, z), (1.25, 1, .22), ('#3f5f26', '#8cac46'))
    # ivy curtain over the lip, ferns, grass and an old lantern post
    for i in range(12):
        x = -.95+1.9*i/11+g.uniform(-.05, .05)
        L = g.uniform(.25, .85)*(.55+.6*abs(x))
        zt = 2.02-.22*x*x
        q = spline([(x, -.55, zt+.10), (x, -.93, zt), (x+.03, -.96, zt-L*.5), (x-.02, -.94, zt-L)], 4)
        tube(q, [.010]*3+[.008]*(len(q)-6)+[.004]*3, 'leaf#4a6430', 5, 0)
        for t in range(3, len(q)):
            for s in sides():
                with at(*q[t], (0, 0, -90+s*65)):
                    leaf(.105, .075, (0, 0, 0), m='leaf'+('#4f8a34', '#6aa040')[t % 2], rot=(g.uniform(-25, 25), g.uniform(30, 75), g.uniform(-25, 25)), n=2, shape=.35)
    for x, y in ((-1.55, -1.25), (1.35, -1.15), (-.98, -.98), (1.95, -1.05)):
        for k in range(7):
            b = math.radians(180+k*30)
            d = np.array([math.cos(b), math.sin(b), 0])
            p = np.array((x, y, .08))
            plume([p, p+d*.14+[0, 0, .22], p+d*.34+[0, 0, .26], p+d*.50+[0, 0, .14]], .10, 11, tint=('#2a6028', '#8cba4c'), r=(.007, .002))
    for i in range(14):
        s = -1 if i % 2 else 1
        tuft(16, .24, .016, .09, at_=(s*g.uniform(.8, 2.2), -1.35-g.uniform(0, .4), .05), tint=GRASS)
    with at(.88, -1.42, .04):
        tube([(0, 0, -.05), (.01, 0, .55), (-.01, 0, 1.02), (-.20, 0, 1.10)], [.040, .034, .030, .022], 'walnut', 8, 3)
        torus(.022, .005, (-.19, 0, 1.055), 'blackiron', axis='y', seg=12, seg2=5)
        with at(-.19, 0, .83):
            lathe([(0, 0), (.060, 0), (.060, .018), (.045, .025)], m='blackiron', seg=8)
            cyl(.040, .13, (0, 0, .022), 'glow#ffb84a*1.5', seg=8, b=0)
            for i in ring(4, .050):
                rod((0, 0, .015), (0, 0, .155), .005, 'blackiron', seg=5)
            lathe([(.070, .150), (.045, .180), (.012, .205), (0, .210)], m='blackiron', seg=8)


@asset('nature', 'stalagmites-cave-glow', LAND+' dungeon-crawler metroidvania', 'underground mushroom crystal')
def _():
    rich(1.0)
    g = np.random.default_rng(50)
    tones = ('#4e4c56', '#68666f', '#7e7a82', '#5a5562')
    spots = [(0, 0, 1.95, .27), (-.42, .30, 1.45, .22), (.46, .24, 1.25, .21), (.18, -.44, .92, .17), (-.34, -.34, .74, .15), (.78, -.18, .70, .14), (-.82, -.02, .86, .16), (.10, .72, 1.10, .19), (-.62, .74, .62, .13), (.74, .66, .74, .14), (-.98, -.52, .34, .09), (.50, -.80, .44, .10)]
    # dripstone, ringed by every pause in its growth, on a melted floor
    Q = [ell((0, .05, .0), (1.38, 1.28, .26)), ell((-.5, .4, .03), (.70, .60, .26)), ell((.45, .35, .03), (.70, .60, .24))]
    sculpt(Q, .1, .050, 'stone', [slab((0, 0, -1.0), (9, 9, 1), .001), ell((.52, -.58, .30), (.42, .32, .15))], both(crag(.35, .035, 3), lambda P: .015*waves(P.reshape(-1, 3), 6, 3).reshape(P.shape[:-1])), tol=.008, soft=50, shade=rocktone(tones, 6, 1.6))
    for i, (x, y, h, r) in enumerate(spots):
        ph = i*1.7
        def R(t, a):
            k = r*((1-t)**.72*.80+.07+.75*max(0, 1-t*6)**2)
            k *= 1+.060*(1-abs(math.sin(t*h*13+.9*math.sin(a*2+ph)+.5*math.sin(a*5-ph))))**2*2+.09*math.sin(a*5+ph+1.4*math.sin(t*6))+.06*math.sin(a*11-t*9+ph)+.10*wn(a*.9+i*3, t*h*3, 2.2, 31)
            return max(.012, k*(1 if t < .97 else ((1-t)/.03)**.5))
        def T(t, a):
            w = .5+.5*math.sin(a*11-t*9+ph)*(.5+.5*math.sin(t*h*13+.9*math.sin(a*2+ph)))
            c = np.array(blend('#5a5664', '#c0b4a8', np.clip(w*.50+.35*t+.25*wn(a*.9+i*3, t*h*3, 5, 33), 0, 1)))
            gl = max(0, 1-t*h/.55)
            return c*(1-.30*gl)+np.array(lin('#2ac0b0'))*.30*gl
        lean = g.uniform(-.05, .05, 2)
        sweep([(x+lean[0]*t*h, y+lean[1]*t*h, .03+h*t) for t in np.linspace(0, 1, int(14+h*28))], R, 'stone~.5', T, n=28)
        ball(.012, (x+lean[0]*h, y+lean[1]*h, .03+h+.10+.05*(i % 3)), 'gem#8ae8f0', s=(.8, .8, 1.3), seg=8, rows=6)
    # luminous pool
    toned(lambda u, v: (.52+.36*v*math.cos(u*TAU), -.58+.27*v*math.sin(u*TAU), .172+.004*math.sin(v*22)), 34, 8, 'gloss', lambda u, v: np.array(blend('#0c6a78', '#7af4ea', v**1.5*.8+.2*max(0, math.sin(v*22)))), loop=True)
    # mushrooms with gills and lit caps
    caps = ('#3fd8c0', '#4ab8f0', '#7af0a8')
    for i in range(19):
        a = i*2.4+.3
        r = .66+.62*((i*7) % 19)/19
        x, y = r*math.cos(a), r*math.sin(a)
        if math.hypot(x-.52, y+.58) < .36 or any(math.hypot(x-p[0], y-p[1]) < p[3]*1.2 for p in spots):
            continue
        k = g.uniform(.6, 1.5)
        t = g.uniform(-.05, .05, 2)
        e = np.array((x+t[0], y+t[1], .10+.23*k))
        tube([(x, y, .06), (x+t[0]*.2, y+t[1]*.2, .10+.12*k), tuple(e)], [.022*k, .015*k, .013*k], 'gloss#cfe8e0', 9, 3)
        with at(*e, (t[1]*-200, t[0]*200, 0), k):
            lathe([(0, .068), (.030, .062), (.062, .040), (.082, .008), (.084, -.004), (.078, -.006)][::-1], m='glow'+caps[i % 3]+'*1.0', seg=22, soft=80)
            lathe([(.078, -.006), (.045, .012), (.010, .018)][::-1], m='gloss#e8fff8', seg=22)
            for j in ring(14, .044):
                box(.056, .003, .012, (0, 0, -.004), 'gloss#a8dcd0', b=0)
            for j in range(5):
                b = j*2.4
                q = .014+.011*j
                ball(.0075, (q*math.cos(b), q*math.sin(b), .066-.0062*j-.12*q*q*8), 'gloss#f4fffc', s=(1, 1, .5), seg=7, rows=4)
    # crystal clusters
    for x, y, n, s, c in ((-.62, -.68, 7, 1.0, ('gem#7a5af0', 'gem#a88aff')), (.98, .22, 6, .85, ('gem#7a5af0', 'gem#a88aff')), (-1.02, .42, 6, .8, ('gem#d05ae8', 'gem#7a5af0'))):
        with at(x, y, .07, s=s):
            for i in range(n):
                a = i*2.4
                t = 0 if i == 0 else 24+4*(i % 3)
                icespike(.062 if i == 0 else .042, .50 if i == 0 else g.uniform(.22, .36), (.03*math.cos(a), .03*math.sin(a), 0), (-t*math.sin(a), t*math.cos(a), 0), c[i % 2], g, 6)
            ball(.06, (0, 0, .03), 'glow#a88aff*1.3', s=(1.5, 1.5, .4), seg=12, rows=6)
    for i in range(20):
        a = i*2.4
        r = 1.20*(.75+.25*((i*3) % 7)/7)
        k = g.uniform(.06, .16)
        rock(k, k*.8, k*.6, (r*math.cos(a), r*math.sin(a), .02), 'stone'+tones[i % 4], (0, 0, i*50), seed=i, sub=1)
