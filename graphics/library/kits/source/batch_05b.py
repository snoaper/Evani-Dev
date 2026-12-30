"""Batch 5: containers and loot, military vehicles and positions, meals, fairground rides and medieval buildings."""
from batch_05kit import *  # noqa: F401,F403

LOOT = RPG+' action-roguelite idle-and-incremental'

# ---- containers and loot
AU, INK_ = 'gold#e0a83a', 'gloss#0c0a08'


def slab(w, h, r, t, at_=(0, 0, 0), m='oak', b=None, n=6):
    """Flat plate with rounded corners."""
    extr(rrect(w, h, r, n), t, at_, m, 'xy', b=b)


def coin(x, y, z, rx=0., ry=0., r=.023, m=AU, full=False):
    """Struck coin: raised rim and a crown, or a plain disc where it is half buried."""
    with at(x, y, z, (rx, ry, rand(0, 360))):
        if not full:
            return lathe([(r*.93, -r*.1), (r, -r*.06), (r, r*.06), (r*.93, r*.1), (r*.8, r*.045), (0, r*.045)], m=m, seg=15, soft=35)
        for s in sides():
            with at(rot=(0, 0 if s > 0 else 180, 0)):
                lathe([(r, 0), (r, r*.07), (r*.94, r*.1), (r*.84, r*.1), (r*.8, r*.055), (0, r*.055)], m=m, seg=20, soft=35)
                extr([(-.42*r, -.28*r), (.42*r, -.28*r), (.5*r, .3*r), (.22*r, .02*r), (0, .42*r), (-.22*r, .02*r), (-.5*r, .3*r)], r*.05, (0, 0, r*.05), m, 'xy', b=0); strew(bud_(3, .5, .5), [((.9*r*math.cos(a), .9*r*math.sin(a), r*.098), None, r*.07, '#e0a83a') for a in np.arange(14)*TAU/14], 'gold')


def coins(P, r=.023, m='gold', seg=9):
    """Heaps of coins as one mesh: P holds (point, normal, brightness)."""
    a = np.arange(seg)*TAU/seg
    V = [(k*math.cos(q), k*math.sin(q), z) for k, z in ((1, -.09), (1, .09), (.8, .05)) for q in a]+[(0, 0, .05)]
    F = [f for i in range(2) for j in range(seg) for f in ((i*seg+j, i*seg+(j+1) % seg, (i+1)*seg+(j+1) % seg), (i*seg+j, (i+1)*seg+(j+1) % seg, (i+1)*seg+j))]
    F += [(2*seg+j, 2*seg+(j+1) % seg, 3*seg) for j in range(seg)]
    strew((V, F), [(p, facing(n, rand(0, 6)), r, lin('#e6ae40')*b) for p, n, b in P], m, soft=35)


def cutgem(r, m, at_=(0, 0, 0), rot=(0, 0, 0), n=8, tab=.56, crown=.34, pav=.8, squash=1.):
    """Brilliant cut: table, star, kite and girdle facets above, two rows of pavilion facets below."""
    t = lambda k, c, z, o=0.: [(k*r*math.cos((i+o)*TAU/c), k*r*squash*math.sin((i+o)*TAU/c), z*r) for i in range(c)]  # noqa: E731
    P = np.array(t(tab, n, crown)+t(.8, n, crown*.62, .5)+t(1, 2*n, .035, .25)+t(1, 2*n, -.035, .25)+t(.52, n, -pav*.5, .5)+[(0, 0, -pav*r)])
    facets(P, m, at_, rot)


def facets(P, m, at_=(0, 0, 0), rot=(0, 0, 0)):
    """Convex stone whose facets each catch the light a little differently."""
    import manifold3d as mf
    g = mf.Manifold.hull_points(np.asarray(P, float)*100).to_mesh64()
    V, F = np.asarray(g.vert_properties)[:, :3]/100, np.asarray(g.tri_verts).astype(int)
    T = V[F]
    N = np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0])
    N = np.round(N/np.linalg.norm(N, axis=1)[:, None], 2)
    k = np.abs(np.sin(N @ np.array([12.9, 47.2, 23.7])))
    kind, _, h = m.partition('#')
    c = lin('#'+h)
    col = np.where((k > .82)[:, None], c*.72+.28, c*(.35+1.0*k)[:, None])
    emit(T.reshape(-1, 3), np.arange(len(F)*3).reshape(-1, 3), kind+'#ffffff', at_, rot, soft=2, tint=np.clip(np.repeat(col, 3, 0), 0, 1))


@asset('fantasy', 'barrel-oak-banded', LOOT+' physics-sandbox', 'container cask wood')
def _():
    R = lambda z: .258+.062*(1-((z-.42)/.42)**2)  # noqa: E731
    n = 20
    for i in range(n):   # separate staves
        a0, a1 = (i+.02+rand(0, .02))*TAU/n, (i+.98-rand(0, .02))*TAU/n
        c = lin(pick('#9c6d3e', '#8a5f35', '#a87848', '#94683a', '#7f5730')); d = rand(-.0025, .0025); zs = np.linspace(rand(0, .005), .84-rand(0, .006), 11)
        rg = []
        for z in zs:
            r = R(z)+d; q = .026
            rg.append([(k*math.cos(a), k*math.sin(a), z) for a, k in ((a0, r-q), (a0, r-.004), (a0+(a1-a0)*.1, r+.0005), ((a0+a1)/2, r+.0022), (a1-(a1-a0)*.1, r+.0005), (a1, r-.004), (a1, r-q))])
        loft(rg, 'wood#ffffff', soft=35, tint=np.tile(c, (len(zs)*7, 1)), grain='z')
    for s, z in ((1, .8), (-1, .04)):   # heads
        cyl(.236, .012, (0, 0, z-.012), 'wood#4a321e', seg=30, b=0)
        for i in range(5):
            y = (-2+i)*.092; w = .044; e = lambda v: math.sqrt(max(.0, .236**2-v*v))  # noqa: E731
            extr([(-e(y-w), y-w), (e(y-w), y-w), (e(y), y), (e(y+w), y+w), (-e(y+w), y+w), (-e(y), y)], .012, (0, 0, z if s > 0 else z-.024), 'wood'+pick('#94683a', '#a87848', '#8a5f35'), 'xy', b=.002, grain='x')
    with at(.05, .02, .812):
        lathe([(.026, 0), (.026, .004), (.02, .008), (0, .008)], m='forged', seg=20); lathe([(.016, .004), (.014, .024), (.012, .027), (0, .027)], m='wood#c79a63', seg=16)
    for z, h in ((.055, .05), (.205, .042), (.335, .034), (.505, .034), (.635, .042), (.785, .05)):   # hoops with lapped, riveted ends
        a, b = R(z-h/2)+.0025, R(z+h/2)+.0025; o = rand(0, 360)
        lathe([(a, z-h/2), (a+.005, z-h/2+.001), (b+.005, z+h/2-.001), (b, z+h/2)], m='iron#4c4a49', seg=44, soft=35)
        with at(rot=(0, 0, -20+z*30)):
            q = (a+b)/2+.006; loft([[(k*math.sin(t), -k*math.cos(t), zz) for zz, k in ((z-h/2, q-.003), (z-h/2, q+.0035), (z+h/2, q+.0035), (z+h/2, q-.003))] for t in np.linspace(-.12, .12, 6)], 'iron#4c4a49', soft=35); nails([(q*math.sin(t), -q*math.cos(t)-.003, z) for t in (-.07, .07)], .007)
    with at(0, 0, .16, (0, 0, 24)):   # tap and drip stain
        r = R(.16); lathe([(.02, 0), (.017, .012), (.013, .016), (.013, .07), (.016, .074), (.016, .09), (.011, .094), (0, .094)], (0, -r+.002, 0), 'wood#6a4426', 18, (90, 0, 0)); tube([(0, -r-.066, 0), (0, -r-.072, -.03)], .0085, 'wood#6a4426', 12, 0); box(.012, .012, .05, (0, -r-.045, .012), 'wood#8a5a34', b=.003); box(.05, .013, .013, (0, -r-.045, .058), 'wood#8a5a34', b=.004)


@asset('fantasy', 'crate-wooden-nailed', LOOT+' physics-sandbox', 'container box wood')
def _():
    c = ('#c79a63', '#b98a54', '#d0a670', '#a87a48', '#bf935c')
    box(.63, .63, .62, (0, 0, .035), 'wood#5a3d24', b=0)
    for f in range(4):
        with at(0, 0, .35, (0, 0, f*90)):
            for i in range(5):   # boards with uneven gaps, one cracked, one short
                h = .121; z = -.305+i*.122; L = .625-(.07 if (f, i) == (1, 2) else 0)
                box(L, .02, h-.006-rand(0, .004), (-(.625-L)/2, -.323+rand(-.002, .002), z), 'wood'+pick(*c), (rand(-.6, .6), rand(-.4, .4), 0), b=.003, grain='x')
            for s in sides():
                box(.095, .028, .7, (s*.3025, -.345, -.35), 'wood'+pick(*c), b=.005, grain='z')
            for z in (-.35, .255):
                box(.507, .028, .095, (0, -.345, z), 'wood'+pick(*c), b=.005, grain='x')
            L = math.hypot(.505, .5); a = math.degrees(math.atan2(.5, .505))*(1 if f % 2 else -1)
            with at(0, -.3445, .0, (0, -a, 0)):
                extr([(-L/2, 0), (-L/2+.0545, -.05), (L/2-.047, -.05), (L/2, 0), (L/2-.0545, .05), (-L/2+.047, .05)], .025, m='wood'+pick(*c), b=.004, grain='x')
            nails([(sx*(.3025+dx), -.359, z+dz) for sx in sides() for z in (-.302, .302) for dx, dz in ((-.026, -.026), (.026, .026), (.026, -.026), (-.026, .026))], .0068); nails([(s*.3025+rand(-.02, .02), -.359, -.17+i*.12) for s in sides() for i in range(4)], .006)
    for i in range(5):
        box(.705, .134, .022, (0, -.282+i*.141, .665+rand(0, .003)), 'wood'+pick(*c), (rand(-.5, .5), rand(-.4, .4), rand(-.3, .3)), b=.004, grain='x')
    for s in sides():
        box(.085, .69, .02, (s*.27, 0, .688), 'wood'+pick(*c), b=.004, grain='y'); nails([(s*.27+q*.02, -.282+i*.141+q*.02, .708) for i in range(5) for q in sides()], .0065, n=(0, 0, 1))
        rope([(s*.352, -.1, .47), (s*.375, -.095, .45), (s*.385, -.05, .39), (s*.387, 0, .375), (s*.385, .05, .39), (s*.375, .095, .45), (s*.352, .1, .47)], .011); [torus(.013, .006, (s*.362, y, .463), 'forged', axis='x', seg=16, seg2=7) for y in (-.1, .1)]


@asset('fantasy', 'coin-pile-gold', LOOT+' merge-puzzle one-tap-casual', 'treasure money currency')
def _():
    H = lambda r: np.interp(r, [0, .06, .13, .21, .28, .34, .4], [.165, .15, .105, .055, .022, .006, .0])  # noqa: E731
    lathe([(0, -.0), (.33, 0), (.28, .012), (.21, .045), (.13, .094), (.06, .138), (0, .15)], m='gold#8a5f1c', seg=30, sm=2)
    P = []
    for i in range(380):
        a, r = i*2.39996, .36*math.sqrt((i+.5)/380); z = float(H(r)); s = (float(H(r+.01))-float(H(r-.01)))/.02
        n = np.array([-s*math.cos(a)*.8+S.rng.normal(0, .26), -s*math.sin(a)*.8+S.rng.normal(0, .26), 1.]); P.append(((r*math.cos(a)+rand(-.008, .008), r*math.sin(a)+rand(-.008, .008), z+rand(-.003, .007)), n, rand(.82, 1.12)))
    coins(P)
    for i in range(20):
        a, r = i*2.39996+.7, .05+.3*math.sqrt(i/20); s = -(float(H(r+.01))-float(H(r-.01)))/.02; t = math.degrees(math.atan(s))
        with at(r*math.cos(a), r*math.sin(a), float(H(r))+.011, (0, 0, math.degrees(a))):
            coin(0, 0, 0, rand(-9, 9), t+rand(-9, 9), full=True)
    for x, y, h in ((-.3, -.17, 9), (.3, -.15, 6), (.345, -.105, 3)):
        for i in range(h):
            coin(x+rand(-.0025, .0025), y+rand(-.0025, .0025), .0024+i*.0049, r=.024, full=i == h-1)
    coin(-.19, -.31, .0025, full=True); coin(.1, -.35, .0025, full=True); coin(-.05, -.335, .024, 82, 10, full=True)
    for x, y, r, c, n, rx, ry in ((.075, -.135, .03, '#d01c3c', 8, 24, 10), (-.1, -.09, .026, '#2458d8', 6, 28, -20), (.12, .02, .024, '#18a45c', 8, -10, 26), (-.02, -.215, .021, '#8a3ae0', 5, 34, 0), (-.2, -.06, .019, '#e8f4fa', 8, 12, -30)):
        cutgem(r, 'gem'+c, (x, y, float(H(math.hypot(x, y)))+.017), (rx, ry, rand(0, 90)), n)
    # a crown sunk into the heap, a goblet and a string of pearls
    with at(-.045, .055, .15, (17, -14, 20)):
        n = 40; e = lambda a, z, r: ((r+z*.12)*math.cos(a), (r+z*.12)*math.sin(a), z)  # noqa: E731
        top = [.036+.034*max(0, 1-abs(((i % 8)-4)/2.2)) for i in range(n)]
        loft([[e(i*TAU/n, z if z < .03 else top[i], r) for i in range(n)] for z, r in ((0, .066), (.03, .066), (.1, .066), (.1, .062), (.03, .062), (0, .062), (0, .066))], AU, soft=40, caps=False)
        [torus(.0665+z*.12, .0032, (0, 0, z), AU, seg=44, seg2=7) for z in (.002, .024)]
        for i in range(5):
            a = (i*8+4)*TAU/n; ball(.0068, e(a, .076, .066), 'gloss#f6f0e4', seg=12, rows=8); cutgem(.0085, 'gem'+('#d01c3c' if i % 2 else '#2458d8'), e(a, .0135, .067), (0, 90, math.degrees(a)), 8)
        lathe([(.06, .004), (.055, .035), (.035, .058), (0, .064)], m='cloth#7a1428', seg=26, sm=2, flute=(8, .06))
    with at(.185, .09, .075, (22, 34, 0)):
        lathe([(0, 0), (.036, 0), (.037, .004), (.02, .01), (.008, .02), (.007, .04), (.013, .046), (.007, .052), (.009, .062), (.03, .074), (.037, .095), (.0375, .125), (.0355, .126), (.0345, .096), (.026, .078), (0, .074)], m=AU, seg=36); [cutgem(.007, 'gem#18a45c', (.0375*math.cos(a), .0375*math.sin(a), .1), (0, 90, math.degrees(a)), 6) for a in np.arange(6)*TAU/6]
    Q = spline([(.02, -.08, .16), (.03, -.13, .137), (.0, -.18, .108), (.04, -.23, .078), (.02, -.285, .04), (.07, -.32, .022), (.13, -.3, .026)], 12); d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    [ball(.0068, tuple(np.array([np.interp(t, d, Q[:, k]) for k in range(3)])), 'gloss#f4ede0', seg=10, rows=7) for t in np.arange(0, d[-1], .0138)]


@asset('fantasy', 'coin-bag-leather', LOOT+' merge-puzzle', 'treasure money pouch')
def _():
    L = 'leather~.6#8a5a34'
    n, prof = 66, [(0, .002), (.06, 0), (.098, .012), (.116, .042), (.114, .078), (.092, .118), (.062, .146), (.0415, .163), (.037, .174), (.041, .187), (.06, .206), (.074, .221), (.0765, .226), (.073, .2265), (.056, .206), (.035, .186), (.03, .176)]
    q = spline(prof, 4)
    V = []
    for r, z in q:
        f = min(1, max(0, (z-.055)/.09))
        V.append([(r*(1+f*.115*math.sin(i*TAU*13/n+.6*math.sin(z*30))+(1-f)*.02*math.sin(i*TAU*3/n+z*30))*math.cos(i*TAU/n), r*(1+f*.115*math.sin(i*TAU*13/n+.6*math.sin(z*30))+(1-f)*.02*math.sin(i*TAU*3/n+z*30))*math.sin(i*TAU/n)*(1+.05*(1-f)), z+(.004*math.sin(i*TAU*5/n+1) if z > .2 else 0)) for i in range(n)])
    loft(V, L, soft=75)
    rope([(.0435*math.cos(a), .0435*math.sin(a), .1735+.002*math.sin(a*2)) for a in np.arange(18)*TAU/18], .0046, 'rope#d8b04a', closed=True); rope([(.0425*math.cos(a), .0425*math.sin(a), .1665+.002*math.cos(a*2)) for a in np.arange(18)*TAU/18], .0046, 'rope#d8b04a', closed=True)
    for s, P in ((1, [(.012, -.045, .17), (.03, -.068, .158), (.036, -.108, .118), (.045, -.124, .07)]), (-1, [(-.004, -.046, .17), (-.012, -.07, .154), (-.02, -.107, .118), (-.022, -.125, .082)])):
        rope(P, .0036, 'rope#d8b04a'); e = np.array(P[-1]); ball(.0072, tuple(e), AU, seg=12, rows=8); [tube([e, e+[rand(-.006, .006), -.002, -.014], e+[rand(-.009, .009), -.003, -.027]], .0013, 'rope#d8b04a', 4, 2) for _ in range(9)]
    ball(.0095, (.004, -.0475, .17), 'rope#d8b04a', s=(1.3, .8, 1), seg=12, rows=8)
    # stitched patch, tooled coin badge and seams
    with at(0, -.1235, .066, (-9, 0, 0)):
        lathe([(.03, -.004), (.03, .002), (.028, .0032), (.0245, .0032), (.0235, .002), (0, .002)], m=AU, seg=36, rot=(90, 0, 0)); extr([(-.013, -.009), (.013, -.009), (.0155, .01), (.007, .001), (0, .0135), (-.007, .001), (-.0155, .01)], .002, (0, -.0028, 0), AU, b=.0004)
    for a in (55, 172, 290):   # sewn seams follow the gathers
        t = math.radians(a)
        for z in np.arange(.02, .14, .0085):
            r = np.interp(z, [p[1] for p in prof[1:9]], [p[0] for p in prof[1:9]])+.0015; rod((r*math.cos(t-.02), r*math.sin(t-.02), z), (r*math.cos(t+.02), r*math.sin(t+.02), z+.004), .0011, 'rope#e0cfa0', seg=4)
    P = [((.07*math.sqrt(i/46)*math.cos(i*2.4)*.75, .07*math.sqrt(i/46)*math.sin(i*2.4)*.75, .212-.0*i), (S.rng.normal(0, .3), S.rng.normal(0, .3), 1), rand(.85, 1.1)) for i in range(26)]
    coins(P, .019, seg=13)
    for x, y, rx, h in ((.135, -.075, 4, 0), (.168, -.02, 0, 0), (.15, -.05, 9, 1), (-.13, -.1, 0, 0), (.1, -.135, 0, 0), (.16, -.035, -5, 1.6), (-.15, .02, 0, 0), (.13, -.03, 0, 0), (-.118, -.115, 8, 1)):
        coin(x, y, .0025+h*.0045, rx, r=.0215, full=True)
    with at(-.155, -.052, .0):
        coin(0, 0, .0215, 86, 0, r=.0215, full=True)


@asset('fantasy', 'gem-collection-cut', LOOT+' match-3 merge-puzzle', 'jewel ruby emerald sapphire diamond')
def _():
    # velvet cushion in a gilt tray
    slab(.36, .27, .03, .014, m='wood#4a2a1a', b=.004); X = rrect(.336, .246, .024, 8)
    extr(rrect(.35, .26, .028, 8), .02, (0, 0, .012), AU, 'xy', b=.003, holes=[X])
    f = lambda x, y: .02+.012*(1-(x/.168)**4)*(1-(y/.123)**4)+.0035*math.cos(x*TAU/.11)*math.cos(y*TAU/.11)  # noqa: E731
    sheet(lambda u, v: ((2*u-1)*.166, (2*v-1)*.121, f((2*u-1)*.166, (2*v-1)*.121)), 26, 20, 'cloth~.4#3a1450', 0.); [ball(.0036, (x, y, f(x, y)+.0005), AU, s=(1, 1, .6), seg=10, rows=6) for x in (-.11, 0, .11) for y in (-.055, .055)]
    def seat_(x, y, r, c, n, sq=1., a=0, tilt=16, pav=.72):
        cutgem(r, 'gem'+c, (x, y, f(x, y)+r*.44), (tilt, 0, a), n, pav=pav, squash=sq)
    seat_(-.108, .046, .032, '#d8143c', 8); seat_(.002, .056, .034, '#e6f6fc', 8, tilt=14); seat_(.112, .05, .031, '#1c4fe0', 8, .78, 20)
    seat_(.108, -.056, .029, '#f4a81c', 8, 1, 10); seat_(-.01, -.012, .021, '#e85a9a', 5, 1, 40); seat_(.055, -.004, .0165, '#28c8d8', 6, 1, 0); seat_(-.058, -.0, .0165, '#ff7a28', 6, .75, 30)
    # emerald step cut, pear drop and marquise need their own outlines
    with at(-.102, -.056, f(-.102, -.056)+.012, (16, 0, -14)):
        o = lambda w, h, c, z: [(x, y, z) for x, y in ((w-c, h), (-w+c, h), (-w, h-c), (-w, -h+c), (-w+c, -h), (w-c, -h), (w, -h+c), (w, h-c))]  # noqa: E731
        facets(o(.021, .013, .006, .0105)+o(.0265, .0185, .0075, .007)+o(.031, .023, .0085, .001)+o(.031, .023, .0085, -.001)+o(.022, .0145, .006, -.0095)+o(.011, .0045, .003, -.0165), 'gem#0f9a54')
    with at(.012, -.078, f(.012, -.078)+.011, (15, 0, 70)):
        o = lambda k, z, m=12, h=0.: [(k*.026*(math.cos(t)+.55*max(0, math.cos(t))**3), k*.02*math.sin(t), z) for t in (np.arange(m)+h)*TAU/m]  # noqa: E731
        facets(o(.55, .009, 8)+o(.82, .0062, 8, .5)+o(1, .0008, 16)+o(1, -.0008, 16)+o(.5, -.009, 8, .5)+[(.004, 0, -.017)], 'gem#8a34e0')
    [cutgem(r, 'gem'+c, (x, y, f(x, y)+r*.42), (rand(-20, 20), rand(-20, 20), rand(0, 90)), 6) for x, y, r, c in ((-.045, -.04, .0085, '#e6f6fc'), (.055, -.035, .009, '#d8143c'), (.062, .032, .008, '#0f9a54'), (-.055, .036, .0085, '#f4a81c'), (-.148, 0, .008, '#28c8d8'), (.15, 0, .0085, '#8a34e0'), (.06, -.09, .008, '#1c4fe0'), (-.05, -.09, .008, '#e85a9a'))]


@asset('fantasy', 'key-ring-ornate', LOOT+' escape-room-and-hidden-object', 'keys unlock door')
def _():
    torus(.05, .0042, (0, .035, .014), 'iron#4a4a4e', seg=56, seg2=12); ball(.0085, (.0, .085, .014), 'iron#4a4a4e', s=(1.5, 1, 1), seg=16, rows=10); [torus(.0046, .0012, (s*.0125, .0835, .014), 'iron#4a4a4e', (0, 90, s*14), seg=16, seg2=6) for s in sides()]
    def shank(L, m, r=.0036):
        lathe([(.0045, 0), (.0068, .002), (.0068, .004), (.0045, .006), (.0056, .0085), (.0056, .0105), (r, .0125), (r, L*.6), (r*1.25, L*.6+.0015), (r*1.25, L*.6+.004), (r, L*.6+.0055), (r, L-.003), (r*.7, L), (0, L)], m=m, seg=22, rot=(90, 0, 0))
    def bit(y, m, q, d=.0048):
        extr(q, d, (0, y, -d/2), m, 'xy', b=.0006)
    for a, k in ((-46, 0), (-16, 1), (13, 2), (43, 3)):
        m = (AU, 'iron#5a5b60', 'copper#b86a40', 'silver')[k]
        with at(0, .035, .0135-.0009*k, (0, 0, a)):
            with at(0, -.0505, 0, (0, (-5, 4, -3, 6)[k], 0)):
                if k == 0:   # trefoil bow with a ruby
                    for i in ring(3, .0128, 90):
                        torus(.0098, .003, m=m, seg=26, seg2=9); torus(.0048, .0012, m=m, seg=18, seg2=6)
                    lathe([(.008, -.003), (.008, .002), (.0066, .0036), (0, .0036)], (0, .0, 0), m, 22); cutgem(.0055, 'gem#d01c3c', (0, 0, .0042), n=8)
                    with at(0, -.018, 0):
                        shank(.082, m); bit(-.0785, m, [(0, 0), (.02, 0), (.02, .0045), (.0145, .0045), (.0145, .008), (.02, .008), (.02, .0155), (.013, .0155), (.013, .0118), (.007, .0118), (.007, .0155), (0, .0155)])
                elif k == 1:   # gothic quatrefoil in iron
                    pipe(.0195, .016, .005, (0, 0, -.0025), m, 34); [torus(.0062, .0019, (.0082*math.cos(t), .0082*math.sin(t), 0), m, seg=20, seg2=7) for t in np.arange(4)*TAU/4]
                    with at(0, -.018, 0):
                        shank(.102, m, .004); bit(-.0985, m, [(0, 0), (.022, 0), (.022, .006), (.012, .006), (.012, .009), (.022, .009), (.022, .021), (.016, .021), (.016, .015), (.01, .015), (.01, .021), (0, .021)], .0056)
                elif k == 2:   # heart
                    h = [(0, -.02), (.0195, -.001), (.0205, .009), (.0125, .0165), (.004, .0145), (0, .009), (-.004, .0145), (-.0125, .0165), (-.0205, .009), (-.0195, -.001)]; tube([(x, y, 0) for x, y in h], .003, m, 9, 4, True); [tube([(0, -.012, 0), (s*.006, -.002, 0), (s*.011, .006, 0), (s*.006, .009, 0), (s*.005, .004, 0)], [.0018, .0013], m, 7, 5) for s in sides()]
                    with at(0, -.0215, 0):
                        shank(.07, m, .0032); bit(-.067, m, [(0, 0), (.0165, 0), (.0165, .0038), (.009, .0038), (.009, .0065), (.0165, .0065), (.0165, .0125), (0, .0125)])
                else:   # skull key
                    sculpt([((0, .002, 0), None, (.0145, .0145, .009), 0), ((0, -.0115, 0), None, (.0085, .0085, .0065), 0)], .003, 60, m, cuts=[((s*.0058, -.001, .008), None, (.0044, .0048, .005), .001) for s in sides()]+[((0, -.0085, .0085), None, (.0016, .003, .004), .0006)]+[((q*.0032, -.0185, .006), None, (.0006, .0042, .004), .0003) for q in (-1, 0, 1)], tris=1300)
                    [torus(.0062, .0022, (0, .0205, 0), m, seg=20, seg2=8)]
                    with at(0, -.0185, 0):
                        shank(.088, m); bit(-.085, m, [(0, 0), (.0185, 0), (.0185, .017), (.0135, .017), (.0135, .0125), (.0092, .0125), (.0092, .0045), (.0045, .0045), (.0045, .017), (0, .017)])
    # stamped tag on a thong
    with at(-.0325, .0592, .0135, (0, 0, 52)):
        slab(.03, .046, .006, .003, (0, .028, 0), 'leather~.4#6a3a22', b=.0008); torus(.0042, .0012, (0, .009, .003), 'brass', seg=18, seg2=6); extr(star(5, .0085, .004), .001, (0, .031, .003), AU, 'xy', b=.0002); [box(.0008, .0026, .0004, (s*.0122, .013+.0046*i, .003), 'rope#e0cfa0', b=0) for s in sides() for i in range(8)]


@asset('fantasy', 'scroll-magic-sealed', LOOT+' deckbuilder-roguelike', 'parchment spell paper')
def _():
    PA, GL = 'paper#ecdcb4', 'glow#5fb0ff*1.5'
    n, W = 96, .2
    # one continuous sheet, rolled at both ends with frayed edges
    def path(t):   # -1..1 along the sheet
        s = 1 if t > 0 else -1; a = abs(t)
        if a < .42:
            return s*a/.42*.082, .0035+.004*(a/.42)**6
        q = (a-.42)/.58*15.5; r = .0255-.00105*q
        return s*(.082+r*math.sin(q)), .0075+.0255-r*math.cos(q)
    tr = np.r_[np.linspace(-1, -.42, 44)[:-1], np.linspace(-.42, .42, 13), np.linspace(.42, 1, 44)[1:]]
    m = 13; V, C = [], []
    for v in np.linspace(-1, 1, m):
        for i, t in enumerate(tr):
            x, z = path(t); e = max(0, abs(v)-.9)*10; y = v*W/2+e*.0022*math.sin(i*2.7+v)*(1+math.sin(i*.9)); V.append((x, y, z+.0006*math.sin(i*.7+v*4)*(abs(t) < .4)))
            k = .5+.5*math.sin(t*23+v*7)*math.sin(v*9-t*5); C.append(lin('#f8ecca')*(1-.12*k)*(1-.42*e)*(1 if abs(v) < .97 else .8))
    k = len(tr); F = [f for j in range(m-1) for i in range(k-1) for f in ((j*k+i, j*k+i+1, (j+1)*k+i+1), (j*k+i, (j+1)*k+i+1, (j+1)*k+i))]
    V = np.array(V); C = np.array(C); q = k*m
    G = V.reshape(m, k, 3); dv, du = np.gradient(G, axis=(0, 1)); N = np.cross(du, dv).reshape(-1, 3); N /= np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]
    emit(np.vstack([V, V-N*.0006]), F+[(a+q, c+q, b+q) for a, b, c in F], 'leaf#ffffff', soft=80, tint=np.vstack([C, C*.85]))
    for s in sides():   # turned rods
        with at(s*.082, 0, .033):
            cyl(.0082, .24, m='mahogany', axis='y', seg=18)
            for e in sides():
                lathe([(.0105, 0), (.013, .003), (.013, .007), (.0085, .011), (.0075, .015), (.0125, .021), (.0145, .029), (.011, .037), (.0045, .041), (.006, .045), (.0035, .05), (0, .051)], (0, e*.108, 0), 'mahogany', 24, (-90*e, 0, 0), sm=2); [torus(r, .0014, (0, e*y, 0), AU, axis='y', seg=24, seg2=6) for r, y in ((.0132, .113), (.0083, .121), (.0146, .1365))]
    z = .0042
    # magic circle: rings, hexagram, runes
    for r, w in ((.047, .0011), (.042, .0006), (.0245, .0007)):
        torus(r, w, (0, .0, z), GL, seg=60, seg2=4)
    for a in (90, 270):
        p = circ(.0415, 3, start=a); [rod((*p[i], z), (*p[(i+1) % 3], z), .0007, GL, seg=4) for i in range(3)]
    extr(star(6, .0125, .0052), .0007, (0, 0, z-.0002), GL, 'xy', b=0); torus(.0155, .0006, (0, 0, z), GL, seg=36, seg2=4)
    for i in range(12):
        a = i*TAU/12+.26
        with at(.0333*math.cos(a), .0333*math.sin(a), z, (0, 0, math.degrees(a)-90), .001):
            g = [[(0, -3, 3, 3), (3, 3, 0, 0)], [(-2, -3, -2, 3), (-2, 3, 2, 1), (2, 1, -2, -1)], [(-2, -3, -2, 3), (2, -3, 2, 3), (-2, 1, 2, -1)], [(0, -3, 0, 3), (0, 3, 2, 1), (0, 3, -2, 1)], [(-2, 3, 2, -3), (2, 3, -2, -3)], [(-2, -3, 0, 3), (0, 3, 2, -3), (-1, -.5, 1, -.5)]][i % 6]
            [rod((a_, b_, 0), (c_, d_, 0), .42, GL, seg=4) for a_, b_, c_, d_ in g]
    # ink: script above and below, a drawn border and corner flourishes
    ink = 'gloss#2f2018'
    for y0 in (.078, .0705, .063, -.0605, -.068):
        x = -.066
        while x < .062:
            w = rand(.004, .011); p = [(x+w*t, y0+.0013*math.sin(t*w*2600+x*900), z-.0003) for t in np.linspace(0, 1, max(4, int(w*1100)))]; tube(p, .00036, ink, 3, 0); x += w+.0028
    for s in sides():
        rod((s*.0735, -.088, z), (s*.0735, .088, z), .0004, 'gloss#a3262a', seg=4); rod((-.0735, s*.088, z), (.0735, s*.088, z), .0004, 'gloss#a3262a', seg=4)
        [tube([(s*.07, e*.084, z), (s*.06, e*.0855, z), (s*.056, e*.081, z), (s*.0605, e*.079, z), (s*.0625, e*.082, z)], .0005, 'gloss#a3262a', 4, 4) for e in sides()]
    # wax seal on ribbon
    [sheet(lambda u, v: (.045+s*.004+(u-.5)*.009+s*.006*v, -.077-.045*v, .0052+.0022*math.sin(v*7+s)*(1-v*.4)-.001*v), 2, 10, 'cloth~.4#8a1a2a', .0007) for s in sides()]
    lathe([(0, 0), (.0135, 0), (.0152, .0018), (.0145, .004), (.0118, .0046), (.011, .0036), (0, .0036)], (.045, -.074, .0048), 'wax#a81e26', 34, sm=1, flute=(7, .05)); extr(star(4, .0085, .003), .0011, (.045, -.074, .0082), 'wax#c0303a', 'xy', b=.0003)


@asset('fantasy', 'chest-royal-open', LOOT, 'treasure container gold')
def _():
    W, G = 'wood#6a2f20', 'gold#d89c34'
    for f, (w, d) in enumerate(((.78, .255), (.5, .385), (.78, .255), (.5, .385))):   # planked sides in gilt frames
        with at(rot=(0, 0, 90*f)):
            for i in range(4):
                box(w-.02, .026, .0745, (0, -d+.02, .035+i*.0765), 'wood'+pick('#6a2f20', '#743626', '#5f2a1c'), b=.003, grain='x')
            for z in (.028, .312):
                box(w-.05, .012, .036, (0, -d+.001, z), G, b=.003)
            k = round((w-.14)/.066); strew(ico(1), [((-(w-.14)/2+(w-.14)*i/(k-1), -d-.006, z+.018), None, .0066, '#f0bc50') for i in range(k) for z in (.028, .312)], 'gold', soft=60)
            if f != 0:   # scrolled arabesque on each panel
                [tube([(s*.012, -d+.004, .19), (s*.06, -d+.004, .235), (s*.115, -d+.004, .215), (s*.115, -d+.004, .165), (s*.075, -d+.004, .16), (s*.078, -d+.004, .192)], [.0052, .0045, .0035], G, 7, 5) for s in sides()]; cutgem(.017, 'gem#1f58d8', (0, -d+.002, .19), (90, 0, 0), 8)
    box(.75, .47, .02, (0, 0, .03), 'wood#4a2016', b=0)
    for x in sides():
        for y in sides():
            with at(x*.388, y*.248, 0):
                box(.056, .056, .325, (0, 0, .035), G, b=.008); box(.066, .066, .022, (0, 0, .03), G, b=.005); box(.066, .066, .02, (0, 0, .342), G, b=.005)
                sculpt([((0, 0, .02), None, (.03, .03, .022), 0), ((x*.012, y*.016, .012), None, (.018, .022, .013), 0)]+[((x*.012+q*.011, y*.034, .008), None, (.0068, .01, .008), 0) for q in (-1, 0, 1)], .004, 44, G, tris=500)
    for s in sides():   # drop handles at the ends
        tube([(s*.392, -.06, .225), (s*.418, -.062, .2), (s*.425, 0, .176), (s*.418, .062, .2), (s*.392, .06, .225)], [.0075, .009, .0075], G, 10, 6); [ball(.014, (s*.391, y*.06, .228), G, seg=14, rows=9) for y in sides()]
    # lock plate, with its hasp hanging free
    extr(spline([(-.055, .0), (-.06, -.07), (-.03, -.1), (0, -.125), (.03, -.1), (.06, -.07), (.055, 0)], 4), .012, (0, -.262, .345), G, b=.003); torus(.0165, .0035, (0, -.27, .293), G, axis='y', seg=26, seg2=8); cyl(.009, .006, (0, -.2675, .297), INK_, axis='y', seg=18); box(.007, .006, .022, (0, -.2675, .272), INK_, b=0); [cutgem(.0085, 'gem#d01c3c', (s*.038, -.268, .318), (90, 0, 0), 8) for s in sides()]
    with node('lid', 0, .25, .372, (-68, 0, 0)):
        for i in range(9):   # coopered lid boards
            a0, a1 = i*20+.6, i*20+19.4; q = np.vstack([arc(.246, a0, a1, 3, -.25, 0), arc(.222, a1, a0, 3, -.25, 0)]); extr(q, .74, m='wood'+pick('#6a2f20', '#743626', '#5f2a1c'), plane='yz', b=.002, grain='y')
        for x in (-.375, 0, .375):
            extr(np.vstack([arc(.257, 0, 180, 20, -.25, 0), arc(.218, 180, 0, 20, -.25, 0)]), .056, (x, 0, 0), G, 'yz', b=.004); strew(ico(1), [((x, -.25+.258*math.cos(a), .258*math.sin(a)), None, .0066, '#f0bc50') for a in np.linspace(.12, math.pi-.12, 11)], 'gold', soft=60)
        for s in sides():
            extr(np.vstack([arc(.221, 0, 180, 20, -.25, 0)]), .02, (s*.365, 0, 0), 'wood#5f2a1c', 'yz', b=0); box(.72, .02, .03, (0, -.25+s*.236, .0), G, b=.004)
        sheet(lambda u, v: ((u-.5)*.69, -.25+.2165*math.cos(math.pi*(.03+.94*v)), .2165*math.sin(math.pi*(.03+.94*v))-.0035*abs(math.sin(u*math.pi*8))), 32, 14, 'cloth#5a1230', .002)
        extr([(-.02, .0), (.02, 0), (.026, .05), (.014, .085), (-.014, .085), (-.026, .05)][::-1], .008, (0, -.512, -.075), G, b=.002)
    for x in (-.24, .24):
        cyl(.012, .1, (x, .264, .366), G, axis='x', seg=16); box(.05, .008, .1, (x, .258, .265), G, b=.002)
    H = lambda x, y: .2+.165*(1-(x/.37)**2)*(1-(y/.225)**2)**.8+.012*math.sin(x*17+1)*math.cos(y*21)  # noqa: E731
    sheet(lambda u, v: ((2*u-1)*.36, (2*v-1)*.215, H((2*u-1)*.355, (2*v-1)*.212)-.012), 16, 10, 'gold#8a5f1c', 0.)
    P = []
    for i in range(250):
        x, y = rand(-.345, .345), rand(-.2, .2); e = .01
        P.append(((x, y, H(x, y)-.004+rand(-.002, .006)), (-(H(x+e, y)-H(x-e, y))/(2*e)*.8+S.rng.normal(0, .25), -(H(x, y+e)-H(x, y-e))/(2*e)*.8+S.rng.normal(0, .25), 1), rand(.82, 1.12)))
    coins(P, .0235)
    [coin(x, y, H(x, y)+.007, rand(-18, 28), rand(-20, 20), full=True) for x, y in ((-.2, -.14), (-.08, -.16), (.04, -.17), (.19, -.13), (.28, -.08), (-.29, -.06), (.12, -.02), (-.16, .02), (.0, -.1))]; [coin(x, y, .0025, full=True) for x, y in ((-.2, -.36), (.12, -.33), (.17, -.35), (-.31, -.32))]
    for x, y, r, c, n, a in ((-.13, -.075, .03, '#d01c3c', 8, 20), (.075, -.09, .026, '#2458d8', 6, 30), (-.25, .03, .024, '#18a45c', 8, 0), (.23, -.03, .022, '#8a3ae0', 5, 10), (-.02, -.02, .021, '#e8f4fa', 8, 0)):
        cutgem(r, 'gem'+c, (x, y, H(x, y)+.017), (24, a-15, a), n)
    with at(.15, .06, H(.15, .06)+.0, (-14, 24, 0)):
        lathe([(0, 0), (.04, 0), (.041, .004), (.022, .011), (.009, .022), (.008, .045), (.0145, .052), (.008, .059), (.01, .07), (.034, .084), (.042, .108), (.0425, .142), (.0405, .143), (.0395, .11), (.03, .089), (0, .084)], m=G, seg=36); [cutgem(.008, 'gem#d01c3c', (.0425*math.cos(a), .0425*math.sin(a), .115), (0, 90, math.degrees(a)), 6) for a in np.arange(6)*TAU/6]
    Q = spline([(.0, -.12, H(0, -.12)+.012), (.07, -.17, H(.07, -.17)+.012), (.16, -.215, .362), (.2, -.262, .366), (.225, -.283, .33), (.25, -.28, .26), (.21, -.279, .21), (.17, -.281, .25), (.165, -.28, .33), (.15, -.262, .366), (.1, -.2, .36)], 12); d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    [ball(.0085, tuple(np.array([np.interp(t, d, Q[:, k]) for k in range(3)])), 'gloss#f4ede0', seg=10, rows=7) for t in np.arange(0, d[-1], .0172)]


@asset('fantasy', 'urn-clay-painted', LOOT+' physics-sandbox', 'pot vase ancient')
def _():
    pr = [(0, .004), (.07, .004), (.082, 0), (.094, 0), (.098, .008), (.092, .02), (.072, .034), (.076, .05), (.108, .1), (.15, .175), (.178, .25), (.186, .31), (.176, .375), (.146, .43), (.106, .468), (.082, .49), (.074, .52), (.0735, .55), (.082, .572), (.102, .586), (.108, .594), (.106, .604), (.098, .606), (.086, .596), (.066, .57), (.06, .54), (0, .5)]
    P = spline(pr, 4); N, C = 64, []
    dk, cl = lin('#241c1a'), lin('#b9643f')
    def paint_(r, z, i):   # black-figure bands, meander, rays and a running wave
        t = i/N; c = cl*(1+.1*math.sin(t*40+z*30)*math.sin(z*50-t*17))
        if z < .034 or .487 < z < .5 or z > .584 or .404 < z < .412 or .218 < z < .226:
            return dk
        if .052 < z < .16 and abs((t*16) % 1-.5) < .5*(1-(z-.052)/.108)*.8:
            return dk
        return c
    V = [[(r*math.cos(i*TAU/N), r*math.sin(i*TAU/N), z) for i in range(N)] for r, z in P]
    loft(V, 'wax#ffffff', soft=60, tint=np.array([paint_(r, z, i) for r, z in P for i in range(N)]))
    body_ = P[(P[:, 1] > .05) & (P[:, 1] < .5)][:]; rr = lambda z: float(np.interp(z, body_[:, 1], body_[:, 0]))+.0022  # noqa: E731

    def wrap_(poly, a0, col='#241c1a', nz=1):   # flat figure (x, z) bent round the belly
        import mapbox_earcut as ec
        p = np.asarray(poly, float); f = np.asarray(ec.triangulate_float64(p, np.array([len(p)], dtype=np.uint32))).reshape(-1, 3)
        W = np.array([(rr(z)*math.sin(a0+x/.185), -rr(z)*math.cos(a0+x/.185), z) for x, z in p])
        if area2(p) < 0:
            f = f[:, ::-1]
        a, b, c = W[f].transpose(1, 0, 2); g = np.einsum('ij,ij->i', np.cross(b-a, c-a), a*[1, 1, 0]) < 0; f[g] = f[g][:, ::-1]
        emit(W, f, 'wax'+col, soft=80)
    for i in range(20):   # Greek key
        o = i*TAU/20; w = .0052
        for x0, z0, x1, z1 in ((-.029, .382, .029, .3872), (-.029, .382, -.0238, .4), (-.029, .3948, .018, .4), (.0128, .388, .018, .4), (-.012, .388, .018, .3915)):
            wrap_([(x0, z0), ((x0+x1)/2, z0), (x1, z0), (x1, z1), ((x0+x1)/2, z1), (x0, z1)], o)
        wrap_([(-.022+.004*q, .43+.012*abs(math.sin(q*.8))) for q in range(12)]+[(.022, .426), (0, .4245), (-.022, .426)], o)
    for i in range(6):   # horses running round the belly
        o = i*TAU/6
        h = [(-.066, .318), (-.074, .306), (-.082, .286), (-.076, .284), (-.066, .302), (-.058, .306), (-.06, .29), (-.074, .27), (-.068, .254), (-.062, .24), (-.056, .24), (-.06, .256), (-.063, .27), (-.044, .29), (-.02, .291), (.006, .288), (.024, .292), (.042, .283), (.058, .288), (.07, .272), (.075, .275), (.064, .297), (.045, .294), (.036, .302), (.044, .32), (.056, .338), (.07, .333), (.077, .339), (.071, .35), (.058, .3595), (.053, .368), (.048, .361), (.036, .352), (.022, .334), (.006, .326), (-.02, .325), (-.046, .328)]
        wrap_(np.array(h)*[1, 1], o); wrap_([(.028, .292), (.04, .27), (.058, .262), (.066, .246), (.071, .248), (.064, .268), (.046, .277), (.038, .294)], o); wrap_([(-.05, .3), (-.052, .28), (-.036, .262), (-.044, .243), (-.038, .242), (-.029, .262), (-.04, .283), (-.034, .297)], o); wrap_(circ(.0022, 8, .057, .349), o, '#e0b070')
        [wrap_([(.043-.013*q, .352-.009*q), (.034-.013*q, .3635-.009*q), (.038-.013*q, .349-.009*q)], o) for q in range(3)]
    for s in sides():   # strap handles with ribs and a rolled foot
        Q = spline([(s*.079, 0, .555), (s*.115, 0, .578), (s*.158, 0, .572), (s*.186, 0, .53), (s*.189, 0, .47), (s*.172, 0, .415), (s*.158, 0, .4)], 6); T = np.gradient(Q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; R = []
        for p, t in zip(Q, T):
            u = np.array([0, 1., 0]); v = np.cross(t, u); R.append([p+u*x+v*y for x, y in ((-.017, -.003), (-.0165, .005), (-.0095, .0068), (-.0055, .0035), (0, .0072), (.0055, .0035), (.0095, .0068), (.0165, .005), (.017, -.003), (0, -.0055))])
        loft(R, 'wax#a85a38', soft=50); blob(.016, (s*.158, 0, .396), 'wax#a85a38', (.7, 1.3, 1.1), n=.05, sub=2)
    # chipped lip and hairline cracks
    for a, z in ((1.1, .25), (4.2, .33)):
        x = a; p = []
        for k in range(9):
            p.append((rr(z)*math.sin(x), -rr(z)*math.cos(x), z)); x += rand(-.04, .07); z += rand(.006, .015)
        tube(p, [.0004, .0011, .0004], 'plaster#4a2a1c', 4, 0)


@asset('fantasy', 'sack-grain-tied', LOOT+' farming-sim city-builder', 'bag burlap food container')
def _():
    C = 'canvas#b89a62'
    def sack(prof, n, folds_, base, at_, lump=.02, lean=(0, 0), closed=True, seed=3):
        q = spline(prof, 4); V = []
        for r, z in q:
            f = np.interp(z, *folds_)
            row = []
            for i in range(n):
                a = i*TAU/n; b = 1-.075*max(0, math.cos(2*a))*(1-f)
                k = b*(1+f*math.sin(a*base+2*math.sin(a*3)+z*5)*.5+lump*(math.sin(a*3+z*14+seed)+.7*math.sin(a*5-z*19)))
                row.append((r*k*math.cos(a)+lean[0]*z*z, r*k*math.sin(a)+lean[1]*z*z, z+.004*math.sin(a*4+seed)*(z > .02)))
            V.append(row)
        loft(V, C, at_, soft=75, caps=closed)
    sack([(0, .003), (.17, 0), (.222, .02), (.25, .08), (.256, .17), (.248, .28), (.232, .37), (.2, .45), (.145, .52), (.09, .572), (.07, .602), (.076, .63), (.11, .668), (.136, .7), (.14, .708), (.134, .709), (.1, .672), (.066, .63), (.055, .605)], 72, ([0, .3, .45, .56, .6, .7], [0, .02, .08, .22, .26, .2]), 13, (0, 0, 0), .022, (.05, -.04))
    c = lambda z: (.05*z*z, -.04*z*z)  # noqa: E731
    for k, z in enumerate((.592, .604, .616)):
        x, y = c(z); rope([(x+.0745*math.cos(a), y+.0745*math.sin(a), z+.004*math.sin(a+k)) for a in np.arange(20)*TAU/20], .0085, closed=True)
    x, y = c(.6)
    ball(.02, (x+.01, y-.084, .604), 'rope', s=(1.25, .8, 1), seg=14, rows=9)
    for s, L in ((1, .15), (-1, .11)):
        P = [(x+.01, y-.088, .604), (x+s*.04, y-.115, .585), (x+s*.055+.01, y-.15, .53), (x+s*.05+.01, y-.183, .604-L)]; rope(P, .0075); e = np.array(P[-1]); [tube([e, e+[rand(-.012, .012), rand(-.01, .004), -.018], e+[rand(-.016, .016), rand(-.012, .004), -.036]], .0014, 'rope', 4, 2) for _ in range(9)]
    # stencilled wheat mark and a sewn patch, both draped on the cloth
    zr = lambda z: np.interp(z, [.02, .08, .17, .28, .37, .45], [.222, .25, .256, .248, .232, .2])*1.03  # noqa: E731
    def drape(x_, z_, off=.004):
        a = x_/.25; r = zr(z_)+off; return np.array([r*math.sin(a)+.05*z_*z_, -r*math.cos(a)-.04*z_*z_, z_])
    st = 'canvas#5a2f1c'
    tube([drape(0, z_, .001) for z_ in np.linspace(.13, .34, 9)], .0045, st, 5, 0, flat=.6)
    for i in range(6):
        for s in sides():
            z_ = .2+i*.022; a, b = drape(s*.006, z_, .001), drape(s*.034, z_+.03, .001); m_ = drape(s*.026, z_+.008, .001); hull([a, b, m_, drape(s*.014, z_+.022, .001), *[p*[1.012, 1.012, 1] for p in (a, b, m_)]], st)
    for s in sides():
        tube([drape(s*(.075-.0*q), .23+.09*math.sin(q), .001)+0 for q in np.linspace(-1.4, 1.4, 9)], .0035, st, 5, 0, flat=.6)
    with at(0, 0, 0, (0, 0, 62)):
        sheet(lambda u, v: tuple(drape(-.045+.09*u, .1+.1*v, .0065)), 6, 6, 'canvas#8a6a3a', .003)
        for i in range(9):
            for e in sides():
                rod(tuple(drape(-.045+.09*i/8, .15+e*.045, .009)), tuple(drape(-.045+.09*i/8, .15+e*.056, .004)), .0018, 'rope#e8d8b0', seg=4); rod(tuple(drape(e*.04, .105+.09*i/8, .009)), tuple(drape(e*.051, .105+.09*i/8, .004)), .0018, 'rope#e8d8b0', seg=4)
    # open sack with a rolled collar, full of wheat
    o = (.4, -.13, 0)
    sack([(0, .003), (.13, 0), (.175, .018), (.2, .07), (.203, .14), (.194, .2), (.188, .235), (.2, .252), (.214, .266), (.216, .282), (.203, .296), (.186, .296), (.174, .282), (.17, .25), (.16, .22)], 60, ([0, .2, .3], [0, .035, .05]), 9, o, .022, seed=7)
    with at(*o):
        lathe([(.182, .245), (.14, .275), (.07, .303), (0, .312)], m='food#c89a40', seg=30, sm=2)
        g = ([(0, 0, -1), (0, 0, 1), (.42, 0, 0), (-.2, .36, 0), (-.2, -.36, 0)], [(0, 3, 2), (0, 4, 3), (0, 2, 4), (1, 2, 3), (1, 3, 4), (1, 4, 2)])
        it = []
        for i in range(620):
            a, r = i*2.39996, .172*math.sqrt((i+.5)/620); z = float(np.interp(r, [0, .07, .14, .182], [.312, .303, .275, .245])); it.append(((r*math.cos(a), r*math.sin(a), z+.003), facing((S.rng.normal(), S.rng.normal(), .25)), .0085, pick('#e8c462', '#d8a83c', '#f0d488', '#c8943a')))
        for i in range(60):
            a, r = rand(-2.6, -.6), rand(.2, .33); it.append(((r*math.cos(a), r*math.sin(a), .004), facing((S.rng.normal(), S.rng.normal(), .1)), .0085, pick('#e8c462', '#d8a83c', '#f0d488')))
        strew(g, it, 'food', soft=40)
        with at(.04, -.02, .315, (-32, 26, 20)):   # scoop
            n = 16; loft([[(r*math.cos(a), y, r*math.sin(a)) for a in np.linspace(-math.pi*q, 0+math.pi*(q-1), n)]+[(k*math.cos(a), y, k*math.sin(a)) for a in np.linspace(math.pi*(q-1), -math.pi*q, n)] for y, r, k, q in ((-.075, .046, .042, .98), (-.02, .046, .042, 1), (.05, .044, .04, 1))], 'wood#a8743e', soft=50); extr(circ(.044, 24), .01, (0, .052, 0), 'wood#a8743e', b=.002); lathe([(.011, 0), (.009, .02), (.012, .06), (.014, .085), (.009, .098), (0, .1)], (0, .055, 0), 'wood#a8743e', 16, (-90, 0, 0), sm=2)


# ---- military vehicles and positions
MV = WAR+' vehicular-combat turn-based-wargame'
OD = 'drab#5d6844'
DK = 'drab#49523a'
GM = 'gunmetal'


def jerrycan(at_, rot=(0, 0, 0), m=DK):
    with at(*at_, rot=rot):
        extr(rrect(.34, .44, .05, 4), .16, (0, 0, .22), m, b=.02)
        for q in sides():
            beam((-.1, q*.082, .1), (.1, q*.082, .34), .025, .01, m, (0, 1, 0)); beam((.1, q*.082, .1), (-.1, q*.082, .34), .025, .01, m, (0, 1, 0))
        for x in (-.04, .0, .04):
            tube([(-.08, x, .43), (-.07, x, .48), (.06, x, .48), (.07, x, .43)], .01, m, 7, 3)
        cyl(.028, .05, (.12, 0, .43), GM, seg=12)


def stowage(L, r, at_, rot=(0, 0, 0), m='wrap#7a7248', straps=2):
    """Rolled canvas with buckled straps, along X."""
    with at(*at_, rot=rot):
        lathe([(0, -L/2), (r*.4, -L/2+.012), (r*.55, -L/2), (r*.8, -L/2+.012), (r, -L/2+.03), (r*1.02, 0), (r, L/2-.03), (r*.8, L/2-.012), (r*.55, L/2), (r*.4, L/2-.012), (0, L/2)], m=m, seg=20, axis='x', flute=(5, .03))
        for i in range(straps):
            x = -L/2+L*(i+.5)/straps
            pipe(r*1.09, r*.98, .035, (x, 0, 0), 'wrap#4a3524', 20, axis='x'); box(.045, .014, .05, (x, -r*1.09, -.025), GM, b=.003)


def shovel(at_, rot=(0, 0, 0)):
    with at(*at_, rot=rot):
        rod((-.35, 0, 0), (.3, 0, 0), 0.018, 'drab#8a6238', seg=9); box(.03, .02, .12, (-.37, 0, -.06), GM, b=.006)
        extr(spline([(.28, .03), (.32, .1), (.52, .1), (.62, 0), (.52, -.1), (.32, -.1), (.28, -.03)], 3, True), .012, m=GM, b=.003)


def star_(r, at_, rot=(0, 0, 0), ring_=True, m='drab#e4e2d8'):
    with at(*at_, rot=rot):
        extr(star(5, r*.9, r*.35), .006, m=m, b=0)
        if ring_:
            pipe(r*1.12, r, .006, m=m, seg=36, axis='y', b=0)


def crew_tub(P, m, t=.03, over=0):
    pass


@asset('military', 'halftrack-transport', MV, 'armoured truck vehicle')
def _():
    thrift(3.5)
    for s in sides():
        x = s*.95
        with at(x, 1.2, 0):
            e = spline([(-1.25, .5), (-1.12, .2), (-.85, .05), (.85, .05), (1.12, .16), (1.28, .42), (1.12, .68), (.0, .72), (-1.0, .74)], 5, True)
            extr(np.array(e), .36, m='rubber', plane='yz', b=.02, holes=[inset(np.array(e) if area2(np.array(e)) > 0 else np.array(e)[::-1], .06)])
            q = np.vstack([e, e[:1]]); l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
            out = []
            for i in range(44):
                a, b = (np.array([np.interp((l[-1]*i/44+k) % l[-1], l, q[:, j]) for j in (0, 1)]) for k in (0, .03))
                d = unit(b-a); t = np.array([0, d[0], d[1]]); n = np.array([0, d[1], -d[0]])
                n = n if n[1:] @ (a-[0, .4]) > 0 else -n
                out.append((np.array([0, *a])+n*.012, np.c_[np.cross(t, n), t, n], (.37, .062, .05), rand(.8, 1)))
            slabs(out, 'rubber', bev=.01)
            for y, r in ((-.98, .27), (1.02, .24)):
                pipe(r, r*.72, .1, (0, y, .42), GM, 28, axis='x'); cyl(r*.4, .4, (0, y, .42), 'darksteel', axis='x', seg=18)
                for i in ring(8, 0, axis='x'):
                    with at(0, 0, 0):
                        pass
                extr(gear(12, r*1.04, r*.14), .06, (0, y, .42), 'darksteel', 'yz') if y < 0 else None
                cyl(r*.75, .05, (0, y, .42), OD, axis='x', seg=26)
            for i in range(4):
                for z in (.2,):
                    for q_ in sides():
                        cyl(.135, .09, (q_*.09, -.55+i*.37, z), 'rubber', axis='x', seg=16, b=0); cyl(.09, .1, (q_*.092, -.55+i*.37, z), OD, axis='x', seg=12)
            box(.1, 1.3, .1, (0, 0, .3), OD, b=.02); box(.1, .5, .22, (0, 0, .36), OD, b=.02); cyl(.07, .36, (0, .0, .62), 'darksteel', axis='x', seg=16)
        with node('wheel_l' if s > 0 else 'wheel_r', s*.95, -2.1, .48):
            tyre(.48, .27, rim=OD, side=s, hub=.56, tread='block', n=24, nuts=8)
        P = spline([(-2.86, .98), (-2.6, 1.07), (-2.0, 1.1), (-1.6, .98), (-1.3, .74)], 5)
        extr(np.vstack([P, P[::-1]-[0, .035]]), .44, (s*.95, 0, 0), OD, 'yz', b=.006); extr([(-2.8, .95), (-1.35, .76), (-1.3, .9), (-2.0, 1.06)], .03, (s*.74, 0, 0), OD, 'yz')
        lamp((s*.92, -2.72, 1.2), .1, m=OD, guard=True); cyl(.03, .1, (s*.92, -2.66, 1.04), GM, seg=10); box(.3, .85, .04, (s*1.12, -.8, .62), GM, b=.01)
    box(.9, 5.6, .24, (0, .0, .6), GM, b=.02)
    # armoured bonnet with a shuttered radiator, side louvres, winch and bumper
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.6, -2.82, .82), (.6, -2.82, 1.3), (.5, -2.78, 1.42), (.72, -1.1, 1.66), (.78, -1.1, 1.5), (.78, -1.1, .82))], OD)
    for i in range(8):
        box(1.06, .05, .02, (0, -2.845, .9+i*.058), DK, (-38, 0, 0), b=.004)
    for s in sides():
        with at(s*.69, -1.95, 1.0, (0, 0, s*95.5)):
            for i in range(5):
                box(.6, .035, .02, (0, -.012, i*.075), DK, (-32, 0, 0), b=.004)
        box(.02, 1.5, .02, (s*.02, -1.95, 1.545), GM, (8, 0, 0), b=0)
        beam((s*.42, -2.75, .72), (s*.42, -3.05, .72), .1, .14, GM)
    cyl(.13, .6, (0, -3.0, .72), 'steel', axis='x', seg=20); [cyl(.2, .03, (q*.31, -3.0, .72), GM, axis='x', seg=22) for q in sides()]; box(2.0, .09, .2, (0, -3.18, .62), OD, b=.02); torus(.05, .014, (0, -3.24, .68), 'darksteel', axis='y', seg=16, seg2=7)
    # cab: flat armour, slots, half doors
    box(1.96, .05, .8, (0, -1.1, .82), OD, b=.008)
    for s in sides():
        beam((s*.93, -1.08, 1.6), (s*.9, -.82, 2.08), .1, .05, OD, (0, -1, .5)); extr([(-1.1, .82), (-1.1, 1.6), (-.82, 2.1), (-.1, 2.1), (-.1, .82)], .045, (s*.98, 0, 0), OD, 'yz', b=.008)
        box(.02, .72, .62, (s*1.008, -.5, .92), DK, b=.006); box(.03, .1, .03, (s*1.03, -.25, 1.42), GM, b=.006); box(.02, .28, .1, (s*1.008, -.45, 1.8), 'trim', b=.004); bolts([(s*1.004, y, z) for y in (-1.02, -.16) for z in (.9, 1.2, 1.5)], .014, OD, (s, 0, 0), False)
        with at(s*.44, -.945, 1.82, (-28, 0, 0)):
            box(.74, .03, .4, (0, 0, -.2), OD, b=.006); box(.42, .012, .07, (0, -.02, -.02), 'trim', b=0); box(.5, .03, .05, (0, -.03, .07), OD, b=.006)
        seat((s*.42, -.5, 1.18), .42, 'wrap#6a5838', h=.45); box(.8, .7, .04, (s*.42, -.5, .84), GM)
        mirror((s*.98, -1.0, 1.75), (s*1.2, -1.15, 1.9), .12, .18, OD)
    steering((.42, -.82, 1.45), .18, -50, .3)
    # troop body
    for s in sides():
        box(.05, 2.85, 1.0, (s*1.14, 1.35, .98), OD, b=.01); box(.09, 2.88, .06, (s*1.14, 1.35, 1.96), OD, b=.014)
        for i in range(5):
            box(.04, .06, .94, (s*1.18, .05+i*.65, 1.0), OD, b=.008); bolts([(s*1.2, .05+i*.65, z) for z in (1.1, 1.45, 1.8)], .013, OD, (s, 0, 0), False)
        for i in range(5):
            box(.36, .52, .06, (s*.88, .2+i*.55, 1.3), 'wrap#7b6644', b=.02); box(.05, .5, .34, (s*1.08, .2+i*.55, 1.44), 'wrap#7b6644', b=.02)
        box(.4, 2.7, .3, (s*.88, 1.3, .98), DK, b=.01); star_(.26, (s*1.203, 1.05, 1.45), (0, 0, s*90)); shovel((s*1.21, 2.1, 1.16), (0, 0, s*90))
        stowage(1.0, .12, (s*1.24, .5, 2.02), (0, 0, 90)) if s > 0 else jerrycan((s*1.27, -.0, .98), (0, 0, s*90))
        for i in range(2):
            jerrycan((s*.62, 2.86, 1.05), (0, 0, 180)) if i == 0 else None
    box(2.3, .05, .98, (0, 2.77, .98), OD, b=.01); box(.72, .03, .86, (0, 2.81, 1.02), DK, b=.008); [cyl(.02, .12, (-.38, 2.83, z), GM, seg=8) for z in (1.15, 1.7)]; box(2.2, 2.8, .05, (0, 1.35, .92), GM, b=0); box(1.6, .3, .06, (0, 2.95, .55), GM, b=.01)
    for s in sides():
        box(.14, .04, .1, (s*.98, 2.81, 1.0), 'glow#c8281f', b=.01)
    with node('gun', 0, -.1, 2.15):
        torus(.42, .03, m=GM, seg=32, seg2=8); [rod((q*.4, 0, -.06), (q*.4, -.35, -.02), .022, GM) for q in sides()]; cyl(.05, .16, m='darksteel', seg=16); box(.09, .16, .08, (0, 0, .12), 'darksteel')
        box(.085, .62, .13, (0, .0, .19), GM, b=.01); box(.06, .3, .03, (0, -.06, .32), GM); pipe(.036, .018, .5, (0, -.55, .26), 'darksteel', 18, axis='y'); [pipe(.041, .036, .012, (0, -.36-i*.06, .26), 'darksteel', 18, axis='y') for i in range(7)]; cyl(.017, .62, (0, -1.0, .26), 'darksteel', axis='y', seg=14); lathe([(.017, 0), (.026, .05), (.026, .07)], (0, -1.28, .26), 'darksteel', 14, (90, 0, 0))
        for s in sides():
            rod((s*.03, .32, .2), (s*.05, .42, .19), .01, GM); cyl(.016, .12, (s*.05, .42, .16), 'drab#5a3a25', seg=10)
        box(.12, .24, .18, (.13, -.02, .12), DK, b=.01); tube([(.12, -.02, .3), (.1, -.02, .33), (.04, -.02, .29)], .02, 'brass', 7, 4, flat=2.4)
    soiled(1.05, '#85704f')


@asset('military', 'jeep-open-top', MV+' open-world-adventure rally-and-off-road', 'car scout vehicle')
def _():
    thrift(3.5)
    n = 0
    for y in (-1.05, 1.0):
        cyl(.05, 1.2, (0, y, .37), 'darksteel', axis='x', seg=14); ball(.13, (.12, y, .37), GM, s=(1, .9, 1), seg=20, rows=12)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*.66, y, .37):
                tyre(.37, .19, rim=OD, side=s, hub=.58, tread='block', n=24, nuts=5)
            for i in range(4):
                box(.055, .62-.12*i, .012, (s*.44, y, .3+.014*i), 'darksteel', b=0)
            rod((s*.42, y+.06, .32), (s*.4, y+.12, .62), .022, GM)
    for s in sides():
        box(.07, 3.1, .1, (s*.36, .0, .42), GM, b=.01)
        # tub side with the low door cut, front wing
        extr([(-.52, .5), (-.5, .98), (-.34, .98), (-.22, .72), (-.1, .64), (.36, .64), (.48, .74), (.58, .97), (1.55, .97), (1.55, .52), (1.42, .52), (1.36, .7), (1.2, .82), (.8, .82), (.63, .7), (.57, .5)], .035, (s*.73, 0, 0), OD, 'yz', b=.008)
        tube([(s*.73, -.33, .98), (s*.73, -.2, .72), (s*.73, -.08, .65), (s*.73, .34, .65), (s*.73, .47, .75), (s*.73, .58, .97), (s*.73, 1.55, .97)], .016, OD, 8, 3)
        q = spline([(.52, .5), (.6, .74), (.8, .86), (1.2, .86), (1.4, .72), (1.48, .5)], 4)
        extr(np.vstack([q, q[::-1]-[0, .03]]), .3, (s*.6, 0, 0), OD, 'yz', b=.004)
        P = [(-1.72, .82), (-1.5, .86), (-.75, .86), (-.56, .72), (-.5, .5)]
        q = spline(P, 4); extr(np.vstack([q, q[::-1]-[0, .03]]), .32, (s*.65, 0, 0), OD, 'yz', b=.006); extr([(-1.68, .55), (-1.68, .84), (-.6, .84), (-.55, .55), (-.72, .55), (-.8, .7), (-1.3, .7), (-1.4, .55)], .02, (s*.5, 0, 0), OD, 'yz')
        lamp((s*.4, -1.735, .73), .085, m=OD, guard=False); lamp((s*.63, -1.72, .9), .035, m=OD); box(.05, .5, .03, (s*.755, .12, .52), GM)
        with at(s*.33, .1, .62):
            box(.42, .42, .16, (0, .02, -.06), OD, b=.015); box(.42, .44, .1, (0, 0, .1), 'strap#6a6240', b=.035); [box(.02, .42, .012, (x, 0, .198), 'strap#55502f', b=0) for x in (-.1, 0, .1)]
            with at(0, .22, .14, (-10, 0, 0)):
                tube([(-.2, .03, 0), (-.2, .03, .46), (.2, .03, .46), (.2, .03, 0)], .016, OD, 8, 0); box(.4, .07, .42, (0, 0, .03), 'strap#6a6240', b=.03)
        star_(.17, (s*.752, 1.02, .72), (0, 0, s*90), False) if s < 0 else shovel((s*.77, .12, .57), (0, 0, s*90))
        box(.09, .04, .07, (s*.6, 1.57, .62), 'glow#c8281f', b=.008); torus(.04, .011, (s*.66, 1.58, .78), GM, axis='y', seg=16, seg2=7)
        tube([(s*.6, 1.58, .97), (s*.6, 1.6, 1.0)], .01, GM, 6, 0)
    # bonnet, slatted grille, bumper
    loft([[(x, y, z) for x, z in ((-w, .56), (w, .56), (w, z1-.03), (w*.86, z1), (-w*.86, z1), (-w, z1-.03))] for y, w, z1 in ((-1.68, .46, .92), (-1.2, .49, .955), (-.56, .52, .99))], OD, soft=30); box(1.44, .045, .42, (0, -1.7, .5), OD, b=.012)
    for i in range(9):
        extr(rrect(.032, .28, .015, 3), .02, (-.24+i*.06, -1.717, .73), 'trim', b=0)
    for s in sides():
        box(.05, .1, .07, (s*.5, -1.0, .9), 'strap#2a1f16', b=.01); [box(.012, .24, .02, (s*.515, -1.3+i*.0, .72+i*.05), 'trim', b=0) for i in range(3)]
    star_(.2, (0, -1.12, .967), (-86, 0, 0)); box(1.5, .09, .15, (0, -1.86, .42), OD, b=.02); [beam((s*.36, -1.55, .47), (s*.36, -1.84, .47), .06, .08, GM) for s in sides()]; [torus(.045, .013, (s*.45, -1.92, .52), 'darksteel', axis='y', seg=16, seg2=7) for s in sides()]
    box(1.42, 2.1, .03, (0, .5, .5), OD, b=0); box(1.44, .035, .47, (0, 1.545, .5), OD, b=.01); box(1.3, .04, .36, (0, -.5, .6), OD, b=.01); box(.12, 1.5, .1, (0, .1, .52), GM, b=.03)
    box(1.06, .42, .1, (0, 1.06, .72), 'strap#6a6240', b=.035); box(1.06, .07, .38, (0, 1.32, .76), 'strap#6a6240', (-8, 0, 0), b=.03)
    # dash with dials, controls, windscreen
    box(1.36, .05, .2, (0, -.42, .8), OD, b=.015); [cyl(.03+.012*(i == 2), .012, (-.12+i*.08, -.39, .9), 'trim', axis='y', seg=20) or cyl(.022+.012*(i == 2), .014, (-.12+i*.08, -.389, .9), 'white', axis='y', seg=18) for i in range(4)]
    steering((.33, -.2, 1.02), .185, -48, .36); [rod((.03+i*.07, -.05, .6), (.02+i*.07, .0, .85), .008, GM) or ball(.018, (.02+i*.07, .0, .86), 'trim', seg=10, rows=7) for i in range(3)]; [box(.05, .02, .07, (.24+i*.1, -.44, .62), 'rubber', (-20, 0, 0)) for i in range(3)]
    with node('windscreen', 0, -.5, .96):
        for z in (0, .47):
            box(1.38, .035, .04, (0, 0, z), OD, b=.01)
        for x in (-.67, 0, .67):
            box(.04, .035, .47, (x, 0, .02), OD, b=.01)
        for s in sides():
            box(.61, .008, .43, (s*.335, 0, .04), 'glass', b=0); tube([(s*.33, -.022, .45), (s*.2, -.026, .2)], .006, 'trim', 6, 0); beam((s*.19, -.028, .34), (s*.2, -.028, .08), .01, .014, 'rubber', (0, 1, 0)); cyl(.018, .06, (s*.67, 0, .0), GM, axis='x', seg=12)
    with node('spare_wheel', -.24, 1.72, .87, (0, 0, 90)):
        tyre(.36, .19, rim=OD, side=1, hub=.58, tread='block', n=24, nuts=5)
    box(.3, .08, .3, (-.24, 1.6, .74), GM); jerrycan((.42, 1.66, .66), (0, 0, 180)); box(.4, .2, .03, (.42, 1.66, .64), OD); [cyl(.03, .1, (.42+q*.15, 1.75, .8), 'strap#2a1f16', axis='x', seg=8) for q in ()]
    rod((.68, 1.5, .97), (.72, 1.56, 2.3), .006, 'trim', r2=.002, seg=6); cyl(.03, .1, (.68, 1.5, .95), 'trim', seg=12); stowage(1.0, .085, (0, 1.42, 1.18))
    soiled(.85, '#85704f')


@asset('military', 'armoured-car-8x8', MV, 'apc fighting vehicle wheeled')
def _():
    thrift(5)
    g, d = 'drab#79806c', 'drab#5f6655'
    n = 0
    for y in (-2.3, -.95, .7, 2.05):
        cyl(.08, 2.0, (0, y, .55), 'darksteel', axis='x', seg=14)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*1.15, y, .55):
                tyre(.55, .37, rim=g, side=s, hub=.54, tread='block', n=17, nuts=6, dish=.04)
            q = arc(.66, 8, 172, 14)
            extr(np.vstack([q, q[::-1]*.95]), .26, (s*1.24, y, .55), d, 'yz', b=.006)
    # faceted hull: belly, sponsons, glacis
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.72, -2.95, .52), (.88, -3.3, .95), (.88, 3.05, 1.0), (.72, 2.95, .5))], d)
    hull([(x*a, y, z) for x in sides() for a, y, z in ((1.02, -3.52, 1.12), (.85, -3.45, .98), (1.34, -2.45, 1.18), (1.34, 3.18, 1.18), (1.05, -2.2, 1.84), (1.06, 3.1, 1.84), (1.2, 3.12, 1.0))], g)
    for s in sides():
        with at(s*.45, -2.86, 1.485, (-61.5, 0, 0)):
            box(.52, .05, .3, (0, 0, -.15), d, b=.012); box(.4, .02, .1, (0, -.03, -.03), 'gloss#1a2c38', b=.006); box(.5, .05, .04, (0, -.03, .1), d, b=.01)
        lamp((s*.82, -3.44, 1.24), .085, m=d, guard=True); lamp((s*.62, -3.47, 1.22), .05, m=d); torus(.07, .02, (s*.5, -3.42, .95), 'darksteel', axis='y', seg=18, seg2=8)
        slope = math.degrees(math.atan2(.285, .66))
        with at(s*1.203, 0, 1.5, (0, 0, s*90)):
            with at(rot=(-slope, 0, 0)):
                for i, x in enumerate((-1.2, -.35, .5, 1.35, 2.2)):
                    box(.78, .05, .5, (s*x+0, -.035, -.27), d, b=.012); bolts([(s*x+a*.32, -.065, z) for a in sides() for z in (-.2, .15)], .02, 'darksteel')
        beam((s*1.33, -2.4, 1.1), (s*1.33, 3.1, 1.1), .06, .1, d); [box(.2, .32, .03, (s*1.4, y, .62), GM, b=.006) for y in (-.12,)]; [rod((s*1.4, y, .63), (s*1.36, y, 1.05), .014, GM) for y in (-.26, .02)]
        jerrycan((s*1.2, 2.86, 1.85), (0, 0, s*90), d); stowage(1.3, .13, (s*.86, 1.9, 1.98), (0, 0, 90)); box(.14, .04, .1, (s*1.05, 3.2, 1.25), 'glow#c8281f', b=.01)
    box(1.5, .06, .92, (0, 3.17, .9), d, b=.02); box(.66, .05, .78, (0, 3.21, .96), g, b=.015); [cyl(.035, .16, (-.36, 3.24, z), GM, seg=12) for z in (1.1, 1.5)]; box(.05, .05, .2, (.24, 3.25, 1.25), GM, b=.01); shovel((0, 3.24, 1.78), (0, 0, 180))
    for x, y in ((-.55, -1.85), (.55, -1.85)):
        cyl(.28, .06, (x, y, 1.83), d, seg=30); cyl(.23, .03, (x, y, 1.885), g, seg=30); torus(.05, .01, (x, y+.1, 1.92), GM, axis='x', seg=16, seg2=6, arc_=180, rot=(0, 0, 0)); [box(.12, .07, .09, (x+q*.14, y-.26, 1.84), 'gloss#1a2c38', b=.01) for q in sides()]
    grille(.9, .7, (.4, 2.75, 1.862), (-90, 0, 0), 9, GM, d); exhaust((-1.0, 2.55, 1.8), .06, .4)
    with node('turret', 0, .1, 1.85):
        cyl(.82, .06, m='darksteel', seg=40)
        hull([(x*a, y, z) for x in sides() for a, y, z in ((.42, -1.02, .1), (.78, -.35, .06), (.82, .85, .06), (.38, -.78, .5), (.6, -.2, .6), (.62, .72, .6), (.7, 1.0, .14))], g)
        box(.5, .32, .36, (0, -.9, .12), d, b=.05); box(.36, .12, .26, (0, -1.08, .17), GM, b=.04)
        pipe(.075, .03, .7, (0, -1.45, .3), GM, 20, axis='y'); cyl(.052, 1.75, (0, -2.6, .3), GM, axis='y', seg=20); cyl(.072, .32, (0, -2.35, .3), GM, axis='y', seg=20); pipe(.085, .035, .34, (0, -3.55, .3), GM, 20, axis='y')
        for i in range(3):
            for s in sides():
                box(.02, .06, .05, (s*.08, -3.65+i*.09, .275), 'trim', b=0)
        cyl(.022, .55, (.2, -1.3, .26), 'darksteel', axis='y', seg=12); box(.24, .3, .24, (-.42, -.5, .5), d, b=.03); box(.16, .02, .13, (-.42, -.655, .56), 'gloss#6a2a3a', b=.01)
        cyl(.3, .07, (.26, .25, .58), d, seg=30); cyl(.25, .03, (.26, .25, .645), g, seg=30); [box(.1, .05, .06, (0, -.0, 0), 'gloss#1a2c38', b=.008) for i in ()]
        for i in ring(6, .0):
            with at(.26, .25, 0, (0, 0, i*60)):
                pass
        for i in range(6):
            a = i*TAU/6+.5
            with at(.26+.3*math.cos(a), .25+.3*math.sin(a), .6, (0, 0, math.degrees(a)+90)):
                box(.13, .06, .08, m='gloss#1a2c38', b=.012)
        box(.06, .4, .09, (.26, -.12, .82), GM, b=.01); cyl(.014, .5, (.26, -.5, .87), 'darksteel', axis='y', seg=10); rod((.26, -.06, .66), (.26, -.06, .84), .025, GM); box(.1, .12, .1, (.36, -.1, .78), d, b=.01)
        for s in sides():
            for i in range(4):
                with at(s*(.72-.03*i), -.36+i*.13, .36, (38, s*28, 0)):
                    pipe(.045, .036, .22, (0, 0, 0), GM, 16); cyl(.036, .03, (0, 0, .13), 'trim', seg=14)
            text('407', .22, (s*.762, .42, .2), 'drab#e4e2d8', (-20, 0, s*90), t=.012)
        rails([(-.6, 1.0, .12), (-.6, 1.32, .12), (.6, 1.32, .12), (.6, 1.0, .12)], .014, GM, h=.34); box(1.2, .34, .02, (0, 1.16, .1), GM, b=0); stowage(.95, .13, (0, 1.16, .27)); [rod((q*.5, .85, .6), (q*.56, .95, 2.1+.3*q), .008, 'trim', r2=.002, seg=6) or cyl(.03, .14, (q*.5, .85, .56), 'trim', seg=12) for q in sides()]
    soiled(1.2, '#85704f')


@asset('military', 'howitzer-field', MV+' artillery', 'cannon artillery gun')
def _():
    thrift(2.5)
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.85, 0, .55):
            tyre(.55, .22, rim=OD, side=s, hub=.62, tread='block', n=28, nuts=8, holes=8)
        A, B = np.array((s*.32, .2, .52)), np.array((s*1.0, 3.05, .16))
        d = unit(B-A)
        beam(tuple(A), tuple(B), .13, .19, OD); beam(tuple(A+d*.1+[0, 0, .1]), tuple(B-d*.1+[0, 0, .1]), .16, .02, DK)
        for t in (.35, .6, .82):
            q = A+(B-A)*t
            box(.17, .05, .22, (q[0], q[1], q[2]-.11), DK, (0, 0, -s*13), b=.01)
        with at(s*1.02, 3.1, 0, (0, 0, -s*13)):
            extr([(-.3, .0), (.3, .0), (.26, .42), (-.26, .42)], .035, m=GM, b=.008); box(.08, .2, .1, (0, -.12, .16), OD); [box(.03, .16, .3, (q*.14, -.08, .04), GM, b=.008) for q in sides()]; torus(.07, .018, (0, -.3, .28), 'darksteel', axis='x', seg=18, seg2=8); rod((0, -.45, .2), (0, -.5, .62), .018, 'board#8a6238')
        shovel(tuple(A+(B-A)*.45+[s*.11, 0, .05]), (0, 0, 90-s*13)) if s < 0 else rod(tuple(A+(B-A)*.3+[.1, 0, .05]), tuple(A+(B-A)*.85+[.1, 0, .05]), .022, 'board#8a6238')
        # shield: angled plates, sight port, rivets, folded top
        with at(s*.5, -.36, .5, (10, 0, 0)):
            extr([(-.38*s, 0), (.36*s, -.05), (.4*s, .55), (.3*s, .9), (-.26*s, .95), (-.26*s, .32), (-.38*s, .28)][::s], .018, m=OD, b=.004); extr([(-.26*s, .96), (.3*s, .91), (.24*s, 1.12), (-.22*s, 1.16)][::s], .018, (0, .04, 0), OD, b=.004, rot=(-8, 0, 0))
            box(.03, .04, .85, (s*.14, .025, .04), DK); bolts([(s*x, -.01, z) for x, z in ((.3, .1), (.33, .45), (.26, .8), (-.2, .88), (-.2, .5), (.05, .06), (.05, .88))], .014, OD, washer=False)
            box(.16, .012, .1, (s*.0, -.012, .62), 'trim', b=.003) if s < 0 else None
        ram((s*.27, .28, .62), (s*.21, -.35, 1.06), .035)
    cyl(.085, 1.5, (0, 0, .55), GM, axis='x', seg=24); box(.55, .72, .22, (0, .1, .46), OD, b=.03); cyl(.24, .16, (0, .08, .66), 'darksteel', seg=28)
    for s in sides():
        extr([(-.2, .0), (.24, .0), (.12, .36), (-.08, .36)], .05, (s*.2, .08, .74), OD, 'yz', b=.01); cyl(.075, .08, (s*.22, .1, 1.04), 'darksteel', axis='x', seg=20)
    with node('barrel', 0, 0, 1.0, (-24, 0, 0)):
        extr([(-1.35, -.2), (-1.35, -.12), (.72, -.1), (.72, -.26), (.3, -.34), (-.5, -.32)], .24, m=OD, plane='yz', b=.012); [box(.05, 2.05, .04, (s*.1, -.32, -.12), 'steel', b=.004) for s in sides()]
        lathe([(0, 0), (.1, 0), (.135, .06), (.135, .62), (.115, .7), (.11, 1.3), (.098, 1.38), (.088, 3.25), (.095, 3.28), (.095, 3.3), (0, 3.3)], (0, .72, .02), OD, 28, (90, 0, 0))
        # muzzle brake, breech, recoil cylinders
        lathe([(.09, 0), (.14, .04), (.145, .12), (.105, .16), (.105, .2), (.145, .24), (.145, .34), (.12, .38), (.055, .38), (.05, .3)], (0, -2.55, .02), GM, 28, (90, 0, 0)); [box(.02, .06, .12, (s*.142, -2.78, -.04), 'trim', b=0) for s in sides()]
        box(.32, .34, .36, (0, .82, -.16), GM, b=.03); box(.2, .1, .22, (0, 1.0, -.09), 'steel', b=.015); rod((.16, .86, .08), (.3, .9, .16), .02, 'steel'); ball(.032, (.3, .9, .16), 'trim', seg=12, rows=8); [box(.02, .7, .22, (s*.2, .95, -.1), OD, b=.006) for s in sides()]
        for x, z in ((-.09, .2), (.09, .2), (0, -.24)):
            cyl(.05, 1.75, (x, -.38, z), OD if z > 0 else GM, axis='y', seg=20); cyl(.03, .12, (x, -1.3, z), 'steel', axis='y', seg=14); cyl(.058, .06, (x, -1.22, z), 'darksteel', axis='y', seg=20)
        for y in (-1.1, -.3, .42):
            box(.32, .07, .42, (0, y, -.18), DK, b=.03)
    for x, y, r, a in ((-.42, .38, .15, 'x'), (.42, .4, .13, 'x')):
        torus(r, .014, (x, y, .92), 'steel', axis=a, seg=26, seg2=8); cyl(.03, .05, (x, y, .92), 'darksteel', axis=a, seg=14); [rod((x, y, .92), (x, y+r*math.cos(t), .92+r*math.sin(t)), .008, 'steel', seg=6) for t in (0, 2.1, 4.2)]; rod((x, y, .92), (x*.6, y, .92), .02, 'darksteel'); rod((x+math.copysign(.0, x), y+r, .92), (x+math.copysign(.07, x), y+r, .92), .013, 'board#5a3a25')
    box(.07, .1, .16, (-.36, .12, 1.25), 'trim', b=.012); cyl(.022, .1, (-.36, .2, 1.36), 'trim', axis='y', seg=14); rod((-.36, .1, 1.05), (-.36, .1, 1.27), .015, GM)
    # ammunition: shells on a crate and one lid ajar
    box(.9, .45, .03, (1.75, 1.2, .0), 'board#8a6a44'); [box(.9, .03, .24, (1.75, 1.2+q*.21, .02), 'board#8a6a44', b=.005) or box(.03, .4, .24, (1.75+q*.435, 1.2, .02), 'board#8a6a44', b=.005) for q in sides()]
    for i in range(5):
        with at(1.43+i*.16, 1.2, .1):
            lathe([(0, 0), (.066, 0), (.066, .018), (.056, .026), (.056, .3), (.06, .305), (.06, .315), (.056, .32), (.05, .42), (.03, .52), (.018, .56), (.012, .6), (0, .605)], m='drab#6a6a3a', seg=22); pipe(.0585, .055, .03, (0, 0, .33), 'paint#d8b030', 22); lathe([(.021, 0), (.012, .05), (0, .055)], (0, 0, .555), 'brass', 16)
    for i in range(3):
        with at(1.4+.18*i, .55+.1*(i % 2), .062, (0, 90, 25*i-20)):
            lathe([(.05, .35), (.056, .35), (.058, 0), (.064, -.01), (.064, -.022), (0, -.022)][::-1], m='brass', seg=22)
    soiled(.8, '#85704f')


@asset('military', 'pillbox-bunker-concrete', WAR+' tower-defense base-building-rts', 'fortification building')
def _():
    thrift(1.5, 34000)
    c = 'concrete#96948a'
    slot = lambda x0, y0, a: (lambda: hull([(p[0]*q, p[1], p[2]) for q in sides() for p in ((.55, -1.6, 1.16), (.55, -1.6, 1.46), (.95, -2.75, 1.05), (.95, -2.75, 1.58))], 'trim', rot=(0, 0, a)))  # noqa: E731
    carve(lambda: extr(circ(2.62, 8, start=22.5), 2.02, m=c, plane='xy', b=.05), slot(0, 0, 0), slot(0, 0, 90), slot(0, 0, -90), lambda: box(1.1, 1.6, 1.72, (0, 2.3, 0), 'trim'), lambda: cyl(1.75, 1.65, (0, 0, .15), 'trim', seg=24))
    # board marks of the shuttering, chips and spalls showing bar
    for k in range(8):
        with at(rot=(0, 0, k*45)):
            for i in range(6):
                z = .2+i*.3
                if k % 2:
                    box(1.96, .012, .02, (0, -2.422, z), 'concrete#7f7d74', b=0)
                else:
                    for s in sides():
                        box(.36 if 1.0 < z+.02 < 1.6 or k == 4 else .95, .012, .02, (s*(.8 if 1.0 < z+.02 < 1.6 or k == 4 else .49), -2.422, z), 'concrete#7f7d74', b=0)
    for a, z, r in ((45, .7, .2), (-45, 1.5, .16), (135, 1.0, .22), (-45, .5, .12)):
        with at(rot=(0, 0, a)):
            blob(r, (.3, -2.405, z), 'grit#6a675e', (1.4, .17, 1), n=.3, freq=4, sub=3); [rod((.3-r*.9, -2.43, z+(i-.5)*r*.7), (.3+r*.8, -2.44, z+(i-.5)*r*.6), .012, 'rust', seg=6) for i in range(2)]
    extr(circ(2.95, 8, start=22.5), .3, (0, 0, 1.98), c, 'xy', b=.06); extr(circ(2.6, 8, start=22.5), .2, (0, 0, 2.26), c, 'xy', b=.09); extr(circ(1.5, 8, start=22.5), .2, (0, 0, 2.44), c, 'xy', b=.07)
    terrain(lambda X, Y: (np.maximum(.0, .09*(1-(np.hypot(X, Y)/2.35)**4))+.03*smooth(np.c_[X, Y, X*0], 2.5, 3), mix('#5a5238', '#74824a', .5+.5*smooth(np.c_[X, Y, X*0], 3, 8))), 2.45, 16, (0, 0, 2.43), 'leaf', False, .05)
    grass(620, 2.25, .24, .03, (0, 0, 2.47), ('#4a5a2c', '#a2a45a'), lambda x, y: math.hypot(x, y) > 1.05, dry=.25)
    cyl(.34, .1, (0, 0, 2.62), GM, seg=30); cyl(.3, .05, (0, 0, 2.71), 'metal#5a5d62', seg=30); torus(.08, .018, (0, .0, 2.77), 'darksteel', axis='x', seg=16, seg2=7, arc_=180); [cyl(.07, .45, (q*.8, .7, 2.5), 'metal#5a5d62', seg=18) or lathe([(.14, 0), (.14, .03), (.0, .1)], (q*.8, .7, 2.95), 'metal#5a5d62', 18) for q in sides()]
    # machine guns in the slots
    for a in (0, 90, -90):
        with at(rot=(0, 0, a)):
            box(.12, .8, .18, (0, -1.75, 1.2), GM, b=.015); pipe(.045, .02, .62, (0, -2.35, 1.3), 'darksteel', 18, axis='y'); [pipe(.052, .045, .015, (0, -2.1-i*.09, 1.3), 'darksteel', 18, axis='y') for i in range(6)]; cyl(.02, .45, (0, -2.8, 1.3), 'darksteel', axis='y', seg=12); lathe([(.02, 0), (.034, .06), (.034, .09)], (0, -2.98, 1.3), 'darksteel', 14, (90, 0, 0))
    # rear steel door in its porch
    box(1.0, .08, 1.7, (0, 2.0, 0), 'metal#4a4f45', b=.012); [box(1.0, .05, .08, (0, 2.06, z), GM, b=.01) for z in (.25, 1.35)]; torus(.13, .02, (.18, 2.12, .9), 'steel', axis='y', seg=26, seg2=8); [rod((.18, 2.12, .9), (.18+.13*math.cos(t), 2.12, .9+.13*math.sin(t)), .012, 'steel', seg=6) for t in (0, 2.1, 4.2)]; [cyl(.03, .2, (-.5, 2.07, z), 'darksteel', seg=12) for z in (.25, 1.35)]
    # sandbags: two staggered courses, each sagging over the next
    def bag(x, y, z, a):
        V, F = ico(2)
        q = np.sign(V)*np.abs(V)**.72*[.36, .2, .115]
        q[:, 2] += -.018*np.cos(q[:, 0]*9)+.008*waves(V, 4, S.count)
        q[:, 1] *= 1-.35*np.clip(np.abs(q[:, 0])/.36-.75, 0, 1)*2
        emit(q, F, 'wrap'+pick('#a8946a', '#9c8760', '#b39e74'), (x, y, z), (rand(-4, 4), rand(-4, 4), a), soft=70)
    for row, (z, off, cnt) in enumerate(((.1, 0, 25), (.29, .5, 24), (.47, 0, 12))):
        for i in range(cnt):
            a = math.radians(-218+(i+off)*10.4+(66 if row == 2 else 0))
            if row < 2 and i in (3, 4, 20) and z > .2:
                continue
            r = 3.12+(.02 if row % 2 else -.02)
            bag(r*math.cos(a), r*math.sin(a), z, math.degrees(a)+90+rand(-6, 6))
    for i in range(12):
        a = i*2.4
        rock(rand(.1, .24), rand(.1, .2), rand(.06, .14), (rand(2.6, 3.5)*math.cos(a), rand(2.7, 3.5)*math.sin(a), 0), 'grit#8d8a80', sub=2)


@asset('military', 'barbed-wire-hedgehog', WAR+' tower-defense base-building-rts', 'fortification obstacle')
def _():
    thrift(1.2, 34000)
    # rolled angle iron: an L section swept along its length
    def angle(L):
        t = .016
        q = [(0, 0), (.13, 0), (.13, t), (t+.012, t), (t, t+.012), (t, .13), (0, .13)]
        with at(0, 0, -L/2):
            p = extr(np.array(q)-.045, L, m='rust', plane='xy', b=.004)
            for z in (.18, .3, L-.3, L-.18):
                cyl(.014, .008, (.05, -.045, z), 'trim', axis='y', seg=12)
            bolts([(.03, -.046, L/2+q_*.07) for q_ in sides()], .02, 'iron', (0, -1, 0))
    for x in (-1.3, 1.3):
        with at(x, 0, .56, (0, 0, 25+x*9)):
            for k in range(3):
                with at(rot=(0, 0, k*120)):
                    with at(rot=(54.7, 0, 0)):
                        angle(1.5)
            extr([(-.13, -.13), (.13, -.13), (.13, .13), (-.13, .13)], .014, m='rust', b=.003, rot=(35, 0, 20)); box(.16, .16, .16, (0, 0, -.08), 'rust', (45, 35, 0), b=.02)
    w = 'metal#7c7672'
    for k, (y, r, p, turns) in enumerate(((0, .43, 0, 9), (.05, .37, 1.5, 8))):
        N = 190
        P = np.array([(-1.95+3.9*t+.05*math.sin(t*31+k), y+(r+.03*math.sin(t*19))*math.cos(t*TAU*turns+p), .47+(r+.025*math.sin(t*23))*math.sin(t*TAU*turns+p)) for t in np.linspace(0, 1, N)])
        P[:, 2] = np.maximum(P[:, 2], .012)
        D = np.gradient(P, axis=0); D /= np.linalg.norm(D, axis=1)[:, None]
        U = np.cross(D, (1, .2, 0)); U /= np.linalg.norm(U, axis=1)[:, None]; W = np.cross(D, U)
        # two strands twisted round each other
        Q = spline(P, 2)
        for s in sides():
            a = np.arange(N)*1.5+(0 if s > 0 else math.pi)
            tube(P+.0055*(np.cos(a)[:, None]*U+np.sin(a)[:, None]*W), .0052, w, 4, 0)
        for i in range(2, N-2, 4):
            a, d, u = P[i], D[i], U[i]
            v = unit(np.cross(d, u))
            f = rand(0, TAU)
            for s in sides():
                e = unit(u*math.cos(f+s*.7)+v*math.sin(f+s*.7))
                rod(tuple(a-e*.04+d*s*.006), tuple(a+e*.045+d*s*.02), .0048, w, .0008, 4)
            tube([tuple(a+d*(j-3)*.0045+.0115*(math.cos(j*1.6)*u+math.sin(j*1.6)*v)) for j in range(7)], .0045, w, 4, 0)
    for x in (-.55, .5):
        tube([(x, .05, 0), (x+.01, .05, .5), (x, .05, .98)], .018, 'rust', 8, 2)
        for z in (.35, .62, .92):
            torus(.036, .009, (x+.03, .05, z), 'rust', seg=14, seg2=6, axis='x', rot=(0, 0, 30))
    for i in range(9):
        x = rand(-1.7, 1.7)
        rock(rand(.08, .2), rand(.08, .16), rand(.04, .1), (x, rand(-.4, .4), 0), 'grit#7d766a', sub=2); tuft(7, .16, .012, .05, at_=(x+.15, rand(-.4, .4), 0), tint=('#5a5f34', '#a8a060'))
    lathe([(0, 0), (.07, 0), (.07, .16), (.066, .17), (.06, .165), (.06, .02), (0, .02)], (.2, -.45, .07), 'metal#9a8f84', 18, (90, 0, 35))


@asset('military', 'missile-launcher-truck', MV+' artillery base-building-rts', 'rocket vehicle lorry')
def _():
    thrift(6)
    n = 0
    for s in sides():
        box(.13, 7.1, .27, (s*.42, .1, .82), GM, b=.015)
    for y in (-2.6, .9, 2.2):
        cyl(.09, 1.9, (0, y, .55), 'darksteel', axis='x', seg=16); ball(.22, (0, y, .55), GM, seg=18, rows=11)
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*1.02, y, .55):
                tyre(.55, .36, rim=OD, side=s, hub=.56, tread='block', n=20, nuts=8)
            q = spline([(-.68, .1), (-.55, .5), (-.2, .68), (.2, .68), (.55, .5), (.68, .1)], 3)
            extr(np.vstack([q, q[::-1]*.955]), .42, (s*1.03, y, .55), DK, 'yz', b=.006)
    # armoured cab
    with at(0, -2.75, .95):
        hc = lambda: hull([(x*a, y, z) for x in sides() for a, y, z in ((1.14, -.88, .0), (1.16, -.92, .5), (1.16, .82, .0), (1.16, .82, .5), (1.04, -.66, 1.42), (1.02, -.4, 1.5), (1.04, .8, 1.5))], OD)  # noqa: E731
        carve(hc, lambda: extr([(-.95, .6), (-.05, .6), (-.05, 1.28), (-.86, 1.28)], .5, (0, -.85, 0), 'trim'), lambda: extr([(.95, .6), (.05, .6), (.05, 1.28), (.86, 1.28)][::-1], .5, (0, -.85, 0), 'trim'),
              lambda: extr([(-.58, .62), (.28, .62), (.28, 1.25), (-.42, 1.25)], 4, m='trim', plane='yz'), lambda: box(1.96, 1.42, 1.2, (0, .06, .16), 'trim', b=.03))
        hull([(x*a, y+e, z) for x in sides() for e in (0, .012) for a, y, z in ((.98, -.865, .58), (.88, -.715, 1.3))], 'glass#8fb0b8')
        for s in sides():
            hull([(s*(a+e), y, z) for e in (0, .012) for a, y, z in ((1.12, -.6, .6), (1.12, .3, .6), (1.05, .3, 1.27), (1.05, -.44, 1.27))], 'glass#8fb0b8'); box(.012, .014, 1.2, (s*1.165, .4, .05), 'trim', (0, 0, 0), b=0); box(.03, .14, .035, (s*1.185, .22, .46), GM, b=.006)
            lamp((s*.86, -.93, .2), .11, m=DK, guard=True); mirror((s*1.08, -.62, 1.25), (s*1.34, -.82, 1.2), .17, .36, DK); seat((s*.5, .2, .4), .44, 'rubber#4a4a34', h=.55); box(.28, .36, .04, (s*1.08, -.1, -.2), GM); beam((s*.45-.18, -.9, .66), (s*.45+.2, -.8, 1.08), .012, .02, 'trim', (0, 1, 0))
        steering((.5, -.42, .95), .19, -40, .3); grille(1.2, .34, (0, -.935, .08), n=6, m=DK, frame=OD); box(2.2, .16, .26, (0, -.98, -.24), GM, b=.04); hazard(.6, .1, (-.7, -1.065, -.16), n=5, a='drab#e4e2d8')
        torus(.42, .03, (.35, .25, 1.53), GM, seg=26, seg2=7); [torus(.06, .016, (q*.4, -1.09, -.1), 'darksteel', axis='y', seg=16, seg2=7) for q in sides()]; star_(.24, (0, -.2, 1.512), (-90, 0, 0)); beacon((-.6, .4, 1.5), .055)
    for s in sides():
        cyl(.27, 1.0, (s*.88, -.7, .82), DK, axis='y', seg=26); [pipe(.285, .268, .05, (s*.88, y, .82), GM, 26, axis='y') for y in (-1.0, -.4)]; box(.42, .95, .34, (s*1.0, 3.2, .72), DK, b=.02); box(.14, .04, .1, (s*.95, 3.7, .85), 'glow#c8281f', b=.01)
    box(2.3, 4.75, .1, (0, 1.2, 1.15), DK, b=.015); [box(2.2, .06, .012, (0, -.95+i*.36, 1.25), GM, b=0) for i in range(13)]; jerrycan((.95, -.98, 1.25), (0, 0, 0)); jerrycan((.55, -.98, 1.25), (0, 0, 0)); [box(.5, .5, .36, (-.75, -.8, 1.25), DK, b=.02)]
    # turntable, elevating arms and tubes
    cyl(.78, .12, (0, 1.6, 1.25), GM, seg=36); cyl(.68, .22, (0, 1.6, 1.36), 'darksteel', seg=36); box(1.5, 1.9, .14, (0, 1.85, 1.56), OD, b=.02)
    for s in sides():
        extr([(2.35, 1.6), (3.0, 1.6), (2.92, 1.86), (2.68, 1.86)], .08, (s*.72, 0, 0), OD, 'yz', b=.01); ram((s*.62, 1.25, 1.75), (s*.62, 1.05, 2.72), .075)
    with node('launcher', 0, 2.8, 1.75, (-32, 0, 0)):
        for s in sides():
            box(.12, 3.5, .16, (s*.62, -1.62, -.14), OD, b=.015); cyl(.09, .2, (s*.72, 0, -.02), 'darksteel', axis='x', seg=18)
        for y in (-.35, -1.6, -2.95):
            for z in (-.1, 1.34):
                box(2.06, .1, .07, (0, y, z), DK, b=.012)
            for x in (-1.0, 1.0):
                box(.07, .1, 1.48, (x, y, -.1), DK, b=.012)
        for i in range(4):
            for j in range(3):
                x, z = -.72+i*.48, .16+j*.46
                pipe(.212, .19, 3.6, (x, -1.62, z), OD, 18, axis='y', b=0); [pipe(.224, .2, .05, (x, y, z), DK, 18, axis='y', b=0) for y in (.13, -3.38)]
                lathe([(.0, -.3), (.165, -.3), (.165, 0), (.15, .12), (.1, .28), (.05, .38), (.022, .42), (.02, .47), (0, .475)], (x, -3.24, z), 'drab#b8452e', 18, (90, 0, 0)); pipe(.168, .16, .03, (x, -3.2, z), 'drab#e4e2d8', 18, axis='y', b=0); cyl(.15, .04, (x, .1, z), 'trim', axis='y', seg=18); lathe([(.12, 0), (.08, .06), (.05, .06)], (x, .12, z), GM, 16, (-90, 0, 0))
        box(.3, .5, .28, (1.2, -.9, .3), DK, b=.02); hoses([(1.1, -.7, .3), (1.05, -.3, .0), (.9, .1, -.1)], 2, .05)
    soiled(1.1, '#85704f')


@asset('military', 'landmine-antitank', WAR+' survival-crafting', 'explosive trap weapon')
def _():
    c = 'drab#5d6844'
    lathe([(0, 0), (.15, 0), (.158, .004), (.165, .012), (.17, .02), (.1715, .027), (.169, .032), (.1715, .037), (.1715, .05), (.166, .062), (.152, .07), (.112, .074), (.108, .071), (.106, .066), (0, .066)], m=c, seg=60)
    # ribbed pressure plate over a rubber boot
    lathe([(0, .06), (.103, .062), (.099, .07), (.102, .074), (.097, .078), (.0, .078)], m='rubber', seg=48); lathe([(0, .074), (.092, .076), (.092, .087), (.088, .091), (.05, .092), (.046, .088), (.036, .088), (.034, .094), (0, .094)], m='metal#4a4f45', seg=48)
    for i in ring(12, .069):
        box(.034, .008, .005, (0, 0, .0905), 'metal#4a4f45', b=.0015)
    for i in ring(16, .162):
        box(.012, .011, .034, (0, 0, .018), c, b=.003)
    for i in ring(6, .13, 15):
        cyl(.007, .004, (0, 0, .0715), 'darksteel', seg=14); box(.011, .0018, .0012, (0, 0, .0752), 'trim', b=0)
    lathe([(.026, .09), (.026, .099), (.023, .102), (.016, .102), (.015, .1), (0, .1)], m='enamel#c23a26', seg=32, flute=(14, .02)); box(.028, .005, .004, (0, 0, .1), 'darksteel', b=.001)
    cyl(.009, .03, (.0, .172, .038), 'darksteel', axis='y', seg=14); torus(.012, .0022, (.0, .196, .038), 'steel', axis='x', seg=22, seg2=7)
    tube([(.166, -.036, .042), (.178, -.034, .044), (.212, -.022, .047), (.217, 0, .048), (.212, .022, .047), (.178, .034, .044), (.166, .036, .042)], .0045, 'steel', 10, 5); [box(.012, .016, .022, (.17, q*.036, .032), 'darksteel', b=.003) for q in sides()]
    for t, h, y, m_ in (('AT 15', .009, -.126, 'drab#e2c24a'), ('MINE', .013, -.145, 'drab#e2c24a')):
        k = len(t)
        for i, ch in enumerate(t):
            a = (i-(k-1)/2)*(h*1.15)/abs(y)
            if ch != ' ':
                with at(rot=(0, 0, math.degrees(a))):
                    text(ch, h, (0, y, .0703+(.152+y)*.1), m_, (-84.3, 0, 0), t=.0012)
    for i, (x, y) in enumerate(((.235, .13), (-.22, -.11), (-.2, .16), (.12, -.215))):
        rock(.04+.02*(i % 2), .035, .022, (x, y, 0), 'grit#7d766a', sub=3); tuft(9, .055, .005, .018, at_=(x+.03, y+.02, 0), tint=('#5a5f34', '#a8a060'))
    rod((-.1, -.24, .004), (.02, -.262, .004), .0026, 'steel', seg=9); torus(.012, .0016, (-.112, -.238, .0045), 'steel', seg=22, seg2=7)


@asset('military', 'dog-tags-medal-set', WAR+' visual-novel', 'soldier collectible award')
def _():
    thrift(2.5, 36000)
    def tag(z, a, x, lines):
        with at(x, 0, z, (0, 0, a)):
            o = rrect(.028, .05, .0139, 9)
            extr(o, .0013, m='steel', plane='xy', b=.0003, holes=[circ(.0021, 16, 0, .0205)])
            # rolled rim
            p = inset(o, .0007); tube(np.c_[p, np.full(len(p), .00125)], .00075, 'steel', 7, 0, True)
            p = circ(.0025, 16, 0, .0205); tube(np.c_[p, np.full(len(p), .0012)], .00045, 'steel', 6, 0, True)
            for i, t in enumerate(lines):
                text(t, .0026, (0, .0105-i*.0062, .00118), 'steel#a8adb3', (-90, 0, 0), t=.0007, w=.00055)
    tag(.0008, 14, -.032, ('HAYES', 'J W', '48 201 7', 'O POS', 'NONE')); tag(.0026, -10, -.004, ('HAYES', 'J W', '48 201 7', 'O POS', 'NONE'))
    # ball chain with its links, and the short one
    P = spline([(-.03, .0205, .0032), (-.052, .038, .0016), (-.066, .066, .0014), (-.05, .1, .0014), (-.008, .11, .0014), (.032, .094, .0014), (.038, .06, .0014), (.02, .036, .0018), (-.002, .022, .0042)], 14)
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    k = int(l[-1]/.0036)
    C = [np.array([np.interp(l[-1]*i/k, l, P[:, j]) for j in range(3)]) for i in range(k+1)]
    for i, p in enumerate(C):
        ball(.00125, tuple(p), 'steel', seg=9, rows=6)
    tube(P, .0004, 'steel', 5, 0); p, q = C[k//2], C[k//2+2]; rod(tuple(p), tuple(q), .0017, 'steel', seg=12)
    # medal: ribbon with woven stripes, suspension, star with faceted rays, wreath and enamel
    with at(.082, 0, 0):
        W = .034
        cs = ('#23407e', '#efe9da', '#b3222a', '#b3222a', '#efe9da', '#23407e')
        for i, c in enumerate(cs):
            u0, u1 = i/len(cs), (i+1)/len(cs)
            sheet(lambda u, v: (((u0+(u1-u0)*u)-.5)*W*(1-.0*v), .054-.05*v, .0034+.0011*math.sin(v*7)*(1-v*.3)), 3, 18, 'weave'+c, .0009)
        extr([(-W/2, .004), (W/2, .004), (0, -.012)], .0011, (0, 0, .0022), 'weave#8a1c24', 'xy', b=.0003)
        for y, h in ((.0565, .0062),):
            box(W+.004, h, .0034, (0, y, .0016), 'gold', b=.0009); [ball(.0011, (-.016+j*.0064, y, .0052), 'gold', seg=10, rows=6) for j in range(6)]; box(.03, .0016, .0016, (0, y+.004, .0006), 'steel')
        torus(.0042, .0009, (0, -.0125, .0026), 'gold', seg=26, seg2=9); torus(.0026, .0007, (0, -.0172, .0026), 'gold', seg=20, seg2=8, axis='x')
        with at(0, -.045, .0004):
            n = 5
            for i in range(n):
                a = math.radians(90+i*72)
                t, l_, r_ = [np.array([math.cos(a+d)*R, math.sin(a+d)*R, 0]) for d, R in ((0, .0265), (math.pi/5, .0112), (-math.pi/5, .0112))]
                up = np.array([0, 0, .0052])
                hull([t+[0, 0, .001], l_+[0, 0, .001], r_+[0, 0, .001], t, l_, r_, up, np.zeros(3)], 'gold'); ball(.0017, tuple(t*1.02+[0, 0, .001]), 'gold', seg=12, rows=8)
                am = a+math.pi/5
                for j in range(3):
                    hull([(math.cos(am+q*.1)*.009, math.sin(am+q*.1)*.009, z) for q in (-1, 1) for z in (.0004, .0026)]+[(math.cos(am+(j-1)*.16)*(.0205-.0025*abs(j-1)), math.sin(am+(j-1)*.16)*(.0205-.0025*abs(j-1)), .0009)], 'gold')
            for s in sides():
                for j in range(9):
                    a = math.radians(-90+s*(14+j*17))
                    with at(.0136*math.cos(a), .0136*math.sin(a), .0036, (0, -14, math.degrees(a)+s*52)):
                        ball(.0026, s=(1.35, .55, .4), m='gloss#2f7a44', seg=12, rows=7)
            cyl(.0104, .0052, m='gold', seg=44, b=.0006); cyl(.0089, .002, (0, 0, .0038), 'gloss#b3222a', seg=40, b=.0004); torus(.0089, .0005, (0, 0, .0057), 'gold', seg=40, seg2=8)
            for i in range(5):
                a = [math.radians(90+i*72+d) for d in (0, 36, -36)]
                hull([(math.cos(a[0])*.0066, math.sin(a[0])*.0066, .0058), (math.cos(a[1])*.0027, math.sin(a[1])*.0027, .0058), (math.cos(a[2])*.0027, math.sin(a[2])*.0027, .0058), (0, 0, .0076), (0, 0, .0056)], 'gold')


@asset('military', 'field-tent-command', WAR+' base-building-rts', 'camp barracks shelter')
def _():
    thrift(1.6, 34000)
    c, dk = 'canvas#6c7150', 'canvas#565b3e'
    L, W, H, E = 5.0, 3.6, 2.5, 1.25

    def roof(s, o=0.):
        def f(u, v):
            x = (u-.5)*(L+.3)
            bay = abs(math.sin(math.pi*u*4))
            sag = .1*math.sin(math.pi*v)*bay+.035*bay*(1-abs(2*v-1))
            return x, s*((W/2+.22)*v), H+.02+o-(H-E+.13)*v-sag+.012*math.sin(u*70+v*5)*v*(1-v)*2
        return f
    for s in sides():
        sheet(roof(s), 64, 14, c, .022, soft=75)
        # seams along each pole line, a scalloped valance, laced wall
        for i in range(5):
            u = .03+.94*i/4
            tube([np.add(roof(s, .016)(u, v), (0, 0, 0)) for v in np.linspace(0, 1, 9)], .014, dk, 6, 0, flat=.5)
        sheet(lambda u, v: ((u-.5)*(L+.3), s*(W/2+.23+.012*math.sin(u*60)*v), E-.105-(.17+.045*abs(math.sin(u*math.pi*14)))*v), 100, 2, dk, .008)
        sheet(lambda u, v: ((u-.5)*L, s*(W/2+(.03*math.sin(u*47)+.016*math.sin(u*113))*(.25+.75*v)+.03*v), E*(1-v)+.0), 90, 7, c, .014)
        for i in range(3):
            with at(-1.6+i*1.6, s*(W/2+.055), .5, (0, 0, 0 if s < 0 else 180)):
                box(.62, .02, .44, m=dk, b=.004); [box(.02, .012, .4, (-.2+j*.133, -.012, .02), 'trim', b=0) for j in range(4)]; tube([(-.34, -.03, .47), (.34, -.03, .47)], .035, c, 10, 0)
        for i in range(5):
            x = -L/2+L*i/4
            a, b = np.array((x, s*(W/2+.23), E-.1)), np.array((x+(i-2)*.12, s*(W/2+1.15), .06))
            rod(tuple(a), tuple(b), .009, 'rope', seg=6); q = a+(b-a)*.62; box(.03, .11, .02, tuple(q), 'board#8a6238', (s*52, 0, 0)); torus(.018, .005, tuple(a), 'steel', axis='y', seg=12, seg2=5)
            with at(b[0], b[1]+s*.02, 0, (s*-24, 0, 0)):
                lathe([(.0, -.1), (.022, -.02), (.026, .15), (.03, .17), (0, .18)], m='board#6b4a2c', seg=10); torus(.027, .008, (0, 0, .09), 'rope', seg=12, seg2=6)
        # end poles and guys
        lathe([(.045, 0), (.04, H), (.012, H+.03), (.01, H+.16), (0, H+.18)], (s*L/2, 0, 0), 'board#6b4a2c', 14); rod((s*L/2, 0, H+.05), (s*(L/2+1.5), 0, .06), .009, 'rope', seg=6); lathe([(0, -.1), (.024, -.02), (.028, .17), (0, .19)], (s*(L/2+1.5), 0, 0), 'board#6b4a2c', 10, (0, s*-24, 0))
        for q in sides():
            rod((q*L/2, s*W/2*.97, 0), (q*L/2, s*W/2*.97, E), .028, 'board#6b4a2c', seg=9)
        # front flaps rolled and tied back
        sheet(lambda u, v: (-L/2+.02+.05*math.sin(u*17)*v, s*(W/2*(1-u*(.78-.32*v**2))+.0), (E+(H-E-.03)*u*(1-.0)) * (1-v)), 26, 16, c, .012)
        tube([(-L/2-.02, s*.42, 2.0), (-L/2-.06, s*.62, 1.35), (-L/2-.05, s*.98, .5), (-L/2-.03, s*1.0, .02)], [.04, .075, .07, .055], c, 12, 6); torus(.085, .012, (-L/2-.055, s*.66, 1.28), 'rope', seg=18, seg2=6, rot=(s*18, 0, 0)); torus(.08, .012, (-L/2-.05, s*.9, .75), 'rope', seg=18, seg2=6, rot=(s*18, 0, 0))
    rod((-L/2-.1, 0, H-.02), (L/2+.1, 0, H-.02), .035, 'board#6b4a2c', seg=12); extr([(-W/2, 0), (W/2, 0), (W/2, E), (0, H-.05), (-W/2, E)], .015, (L/2-.02, 0, 0), c, 'yz', b=0); tube([(L/2+.0, 0, H-.1), (L/2+.0, 0, 0)], .02, dk, 6, 0)
    box(L-.1, W-.12, .02, (0, 0, 0), 'canvas#5a5a44', b=0)
    # map table, lamp, radio, crates and stools
    planks(1.5, .8, .035, 5, (-.7, 0, .74), 'board#a8824e')
    for a in sides():
        for b in sides():
            beam((-.7+a*.62, b*.33, 0), (-.7+a*.62, -b*.33, .73), .05, .035, 'board#7a5836', (1, 0, 0))
    sheet(lambda u, v: (-.7+(u-.5)*1.0, (v-.5)*.62, .782+.02*max(0, u-.9)*10*math.sin(v*3)+.004*math.sin(u*9+v*5)), 20, 10, 'paper#d8cca0', .003)
    for i in range(5):
        tube([(-1.1+.19*i, -.24+.1*(i % 3), .789), (-1.0+.19*i, -.05, .789), (-1.05+.2*i, .2-.05*i, .789)], .003, ('gloss#b03020', 'gloss#2a5a9a')[i % 2], 5, 4); lathe([(0, 0), (.004, .02), (.012, .024), (0, .034)], (-1.05+.18*i, .1-.07*(i % 3), .787), ('gloss#b03020', 'gloss#2a5a9a')[i % 2], 10)
    with at(-.7, 0, 1.62):
        rod((0, 0, .1), (0, 0, .85), .006, 'trim', seg=6); lathe([(.02, .1), (.05, .07), (.15, 0), (.145, -.002), (.05, .06), (0, .07)], m='drab#3f4a34', seg=24); ball(.035, (0, 0, .01), 'glow#ffe0a0*1.6', seg=14, rows=9)
    with at(-.15, .22, .785):
        box(.3, .18, .2, m='drab#4a5238', b=.012); [cyl(.02, .02, (-.08+i*.08, -.095, .06), 'trim', axis='y', seg=14) for i in range(3)]; box(.12, .01, .05, (0, -.092, .11), 'glow#d8b060*.6', b=0); rod((.12, .05, .2), (.13, .05, .72), .004, 'trim', seg=5)
    for x, y, a in ((-1.9, .1, 0), (.5, -.5, 30), (-.7, -.95, 10)):
        with at(x, y, 0, (0, 0, a)):
            for q in sides():
                beam((q*.17, -.16, 0), (q*.17, .16, .42), .03, .025, 'board#7a5836', (1, 0, 0)); beam((q*.17, .16, 0), (q*.17, -.16, .42), .03, .025, 'board#7a5836', (1, 0, 0))
            sheet(lambda u, v: ((u-.5)*.4, (v-.5)*.34, .43-.035*math.sin(math.pi*v)), 4, 8, dk, .012)
    for x, y, z, s_ in ((1.6, .9, .025, .55), (1.65, .92, .435, .5), (1.7, -.8, .025, .6)):
        with at(x, y, z, (0, 0, x*31)):
            box(s_*1.5, s_, .4, m='drab#5a6340', b=.012); [box(.05, s_*1.02, .41, (q*s_*.5, 0, -.004), 'drab#49523a', b=.006) for q in sides()]; box(.09, .02, .06, (0, -s_*.505, .28), 'steel', b=.004); text('MAPS', .08, (0, -s_*.505, .12), 'drab#e4e2d8', t=.004)


# ---- meals
ML = FOOD+' tycoon'


def plate(r=.13, c='#efeae0', rim=None, m='ceramic'):
    """Glazed dinner plate with a turned foot, a well and an optional painted band."""
    lathe([(0, .003), (r*.5, .003), (r*.52, 0), (r*.57, 0), (r*.6, .004), (r*.8, r*.075), (r*.985, r*.15), (r, r*.165), (r*.985, r*.175), (r*.8, r*.107), (r*.67, r*.066), (r*.6, r*.055), (0, r*.05)], m=m+c, seg=64)
    if rim:
        lathe([(r*.955, r*.1675), (r*.985, r*.1765), (r*.997, r*.17)], m='gloss'+rim, seg=64); lathe([(r*.83, r*.1175), (r*.85, r*.1235)], m='gloss'+rim, seg=64)
    return r*.052


def crust(a, b, c, freq=30., seed=1):
    """Tint for baked and seared food: pale a, toasted b, burnt c by height of a wandering noise."""
    A, B, D = lin(a), lin(b), lin(c)

    def f(V, C=None):
        n = np.clip(.5+.55*smooth(V, freq, seed)+.25*smooth(V, freq*3, seed+5), 0, 1)[:, None]
        return np.where(n < .6, A+(B-A)*(n/.6), B+(D-B)*((n-.6)/.4))
    return f


def ribbon(P, w, t, m, up=(0, 0, 1), tint=None):
    """Flat strip along P."""
    P = np.asarray(P, float); T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; R = []
    for p, q in zip(P, T):
        s = unit(np.cross(q, up)); u = np.cross(s, q); R.append([p-s*w/2-u*t/2, p+s*w/2-u*t/2, p+s*w/2+u*t/2, p-s*w/2+u*t/2])
    return loft(R, m, soft=60, tint=tint)


def cutlery(kind, x, y, z=0., a=0., m='silver~.4#cfd3d7', L=.19):
    """Fork, knife or spoon lying along +Y."""
    with at(x, y, z, (0, 0, a)):
        S_ = [(-L*.5, .0065, .0014), (-L*.47, .0078, .0016), (-L*.3, .0058, .0024), (-L*.05, .003, .0038), (L*.12, .0028, .0052)]
        h = lambda y_, w, z_, t=.0011: [(px, y_, z_+pz) for px, pz in ((-w, 0), (-w*.7, -t), (w*.7, -t), (w, 0), (w*.7, t), (-w*.7, t))]  # noqa: E731
        if kind == 'fork':
            loft([h(*q) for q in S_]+[h(L*.2, .0055, .0042), h(L*.25, .0112, .0018), h(L*.31, .0125, .0014), h(L*.335, .0125, .0017)], m, soft=50); [loft([[(px, y_, z_+pz) for px, pz in ((-w+c, -.0009), (w+c, -.0009), (w+c, .0009), (-w+c, .0009))] for y_, w, z_ in ((L*.325, .0021, .0016), (L*.42, .0017, .0034), (L*.49, .0014, .0062), (L*.5, .0005, .0068))], m, soft=40) for c in (-.0102, -.0034, .0034, .0102)]
        elif kind == 'knife':
            loft([h(*q) for q in S_[:3]]+[h(-L*.02, .0062, .0024, .0022), h(L*.03, .0066, .0024, .0014)], m, soft=50); extr([(-.0062, L*.02), (.0062, L*.02), (.0076, L*.12), (.0078, L*.35), (.005, L*.46), (-.002, L*.5), (-.0062, L*.49)], .0016, (0, 0, .0016), m, 'xy', b=.0005); [box(.0012, .0008, .0006, (-.0066, L*(.12+.012*k), .0021), m, b=0) for k in range(22)]
        else:
            loft([h(*q) for q in S_], m, soft=50); sheet(lambda u, v: ((2*u-1)*.0195*math.sqrt(max(.0, 1-(2*v-1)**2))*(1-.12*(2*v-1)), L*.1+.062*v, .0014+.0068*max((2*u-1)**2*(1-(2*v-1)**2), 0)+.0068*(2*v-1)**2), 10, 12, m, .0011)


def area_in(poly, x, y):
    """Whether (x, y) lies inside an outline."""
    P = np.asarray(poly, float)
    Q = np.roll(P, -1, 0)
    c = (P[:, 1] > y) != (Q[:, 1] > y)
    return bool((x < (Q[c, 0]-P[c, 0])*(y-P[c, 1])/(Q[c, 1]-P[c, 1])+P[c, 0]).sum() % 2)


def crumbs(R, n, m, at_=(0, 0, 0), s=(.001, .0025), cols=('#c89048', '#a86a2c', '#e0b070')):
    strew(ico(0), [((R*math.sqrt(rand())*math.cos(a), R*math.sqrt(rand())*math.sin(a), rand(0, .0007)), None, rand(*s), pick(*cols)) for a in (rand(0, TAU) for _ in range(n))], m, at_=at_)


@asset('food', 'hot-dog-mustard', ML, 'fast food sausage bun')
def _():
    # paper tray with checked liner
    loft([[(x*w, y*d, z) for x, y in rrect(2, 2, .18, 4)] for z, w, d in ((0, .092, .034), (.004, .096, .037), (.026, .108, .05), (.0265, .1065, .0485), (.0055, .0945, .0355), (.005, .05, .015))], 'gloss#c8302a', soft=30)
    n = 40; F_ = lambda u, v: ((2*u-1)*.112, (2*v-1)*.06, .0065+.034*abs(2*v-1)**2.2+.0022*math.sin(u*31+v*9)*abs(2*v-1)+.004*max(0, abs(2*u-1)-.8)*5)  # noqa: E731
    g = np.array([F_(i/n, j/20) for j in range(21) for i in range(n+1)]); fc = [[], []]
    for j in range(20):
        for i in range(n):
            a = j*(n+1)+i; fc[(i//2+j//2) % 2] += [(a, a+1, a+n+2), (a, a+n+2, a+n+1)]
    for q, c in zip(fc, ('#f4efe4', '#d8453a')):
        q = np.array(q); emit(np.vstack([g, g-[0, 0, .0007]]), np.vstack([q, q[:, ::-1]+len(g)]), 'leaf'+c, soft=70)
    toast = crust('#e8b468', '#d0883a', '#a85c22', 26, 3)
    def bun(V, C):
        c = toast(V); k = np.clip((V[:, 2]-.022)/.022, 0, 1)[:, None]; e = np.clip(1-np.abs(V[:, 1])/.0125, 0, 1)[:, None]; return (c*(.62+.38*k)+lin('#f0cf8c')*(.38*(1-k)))*(1-e)+lin('#f8e8c0')*e
    sculpt([((-.066, s*.019, .031), (.066, s*.019, .031), .0205, .0205) for s in sides()]+[((-.066, 0, .024), (.066, 0, .024), .017, .017)], .006, 130, 'food~.35#ffffff', cuts=[((-.12, 0, .052), (.12, 0, .052), .0165, .0165, .002)], tint=bun, tris=5200, bump=lambda V: .0004*smooth(V, 90, 4))
    P = spline([(-.099, .001, .045), (-.05, .0, .042), (0, -.0005, .0415), (.05, 0, .042), (.099, .001, .046)], 9); k = len(P)
    r = [.0132*math.sqrt(max(.0, 1-max(0, abs(2*i/(k-1)-1)-.9)**2*96)) for i in range(k)]; q = 20
    R, C = [], []
    for i in range(k):
        for j in range(q):
            a = j*TAU/q; R.append((P[i][0], P[i][1]+max(r[i], .002)*math.cos(a), P[i][2]+max(r[i], .002)*math.sin(a)))
            g_ = .5+.5*math.sin(P[i][0]*190+1.4*math.cos(a)); C.append(mix('#b0452a', '#7a2414', np.array([.25+.45*(g_ > .78)+.3*max(0, -math.sin(a))]))[0])
    loft(np.array(R).reshape(k, q, 3), 'gloss#ffffff', soft=80, tint=np.array(C))
    for x in np.linspace(-.07, .07, 6):   # grill cuts
        tube([(x-.004+.008*t, .0128*math.sin(1.25*(2*t-1)), .0422+.0133*math.cos(1.25*(2*t-1))) for t in np.linspace(0, 1, 7)], [.0003, .0011, .0003], 'gloss#4a140c', 5, 0)
    tube([(-.078+.156*t, .0072*math.sin(t*TAU*6.5), .0565-.002*abs(math.sin(t*TAU*6.5))) for t in np.linspace(0, 1, 110)], [.001]+[.0027+.0004*math.sin(i*1.7) for i in range(20)]+[.0014], 'gloss#f2b81a', 9, 0)
    it = [((rand(-.07, .07), s*rand(.0125, .0165), .0455+rand(-.001, .003)), facing((rand(-1, 1), rand(-1, 1), 1)), rand(.0032, .0046), pick('#8ab83a', '#6a9a2a', '#a8cc58')) for i in range(44) for s in ((1, -1)[i % 2],)]
    strew(([(-1, -.6, -.4), (1, -.6, -.4), (1, .6, -.4), (-1, .6, -.4), (-.9, -.5, .4), (.9, -.5, .4), (.9, .5, .4), (-.9, .5, .4)], [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4), (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7)]), it, 'gloss')
    strew(([(-1, -.5, -.3), (1, -.5, -.3), (1, .5, -.3), (-1, .5, -.3), (0, 0, .6)], [(0, 2, 1), (0, 3, 2), (0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)]), [((rand(-.065, .065), rand(-.009, .009), .0555), facing((rand(-1, 1), rand(-1, 1), 1.5)), rand(.0022, .0032), pick('#f4ecdc', '#e8dcc0')) for _ in range(34)], 'gloss')


@asset('food', 'french-fries-box', ML, 'fast food chips snack')
def _():
    n = 10
    def wall_(z, w, d):   # flat-fronted scoop carton: bowed front and back meeting at creased sides
        return [(w*x, -d*(1-x*x)**.8, z) for x in np.linspace(-1, 1, n)]+[(w*x, d*(1-x*x)**.8, z) for x in np.linspace(1, -1, n)]
    P = [(0, .029, .015), (.045, .037, .019), (.082, .0455, .0225)]
    def lip(z, w, d, o):
        r = []
        for x, y, zz in wall_(z, w+o, d+o):
            f = x/(w+o); r.append((x, y, zz+(.034*(1-f*f)**.8 if y > 0 else -.02*(1-f*f)**.9)))
        return r
    loft([wall_(*P[0]), wall_(*P[1]), lip(*P[2], 0), lip(*P[2], -.0011), [(x*.97, y*.94, z) for x, y, z in wall_(.045, .0365, .0185)], [(x*.96, y*.92, z+.003) for x, y, z in wall_(*P[0])]], 'gloss#d02a24', soft=35)
    for i in range(5):   # printed stripes and a badge following the bowed front
        x0 = -.72+i*.36
        pts = lambda z, w, d, x: (w*x, -d*(1-x*x)**.8-.0004, z)  # noqa: E731
        q = [[pts(z, w, d, x0+.07*s) for s in (-1, 1)]+[(a, b-.0004, c) for a, b, c in [pts(z, w, d, x0+.07*s) for s in (1, -1)]] for z, w, d in ((.002, .0293, .0152), (.02, .0325, .0168), (.03, .0343, .0176))]; loft(q, 'gloss#f4c42a', soft=20)
    with at(0, -.0203, .0475, (4, 0, 0)):
        cyl(.0145, .0012, m='gloss#f4c42a', axis='y', seg=36, b=.0003); torus(.0125, .0005, (0, -.0008, 0), 'gloss#d02a24', axis='y', seg=36, seg2=4); extr(star(5, .0095, .0042), .0008, (0, -.0008, 0), 'gloss#d02a24', b=.0002)
    V, F, C = [], [], []
    def fry(p, d, L, w, bend, up):
        b = len(V); A = facing(d, rand(0, 6)); d = unit(np.asarray(d, float)); o = A[:, 0]; k = pick('#eebc4a', '#f4cc64', '#e4a83a', '#f0c458'); m = 6
        for i in range(m):
            t = i/(m-1); c = np.asarray(p)+d*L*t+o*bend*L*(t*t-t)*4; e = w*(1-.13*(t in (0, 1)))*rand(.94, 1.05); q = lin(k)*(1-.22*max(0, abs(2*t-1)-.75)*4)
            for x, y in ((1, .8), (.8, 1), (-.8, 1), (-1, .8), (-1, -.8), (-.8, -1), (.8, -1), (1, -.8)):
                V.append(c+(A[:, 0]*x+A[:, 1]*y)*e); C.append(q*rand(.93, 1.05))
        for i in range(m-1):
            for j in range(8):
                a, c = b+i*8+j, b+i*8+(j+1) % 8; F.extend([(a, c, c+8), (a, c+8, a+8)])
        F.extend([(b, b+j+1, b+j) for j in range(1, 7)]); e = b+(m-1)*8; F.extend([(e, e+j, e+j+1) for j in range(1, 7)])
    for i in range(46):
        x, y = -.036+.0103*(i % 8)+rand(-.003, .003), -.012+.0068*((i//8) % 5)+rand(-.002, .002)
        h = .052*(1-(x/.05)**2*.55)+(.022 if y > .002 else 0)
        fry((x*.8, y*.75, .052), (x*5.2+rand(-.12, .12), y*7+rand(-.14, .1), 1), max(.03, h+rand(-.008, .017)), .0036, rand(-.07, .07), 1)
    for x, y, a, z in ((.075, -.035, 25, .0036), (.062, -.055, -30, .0036), (-.075, -.03, 70, .0036), (.07, -.042, 95, .0105)):
        r = math.radians(a); fry((x-.03*math.cos(r), y-.03*math.sin(r), z), (math.cos(r), math.sin(r), 0), .062, .0036, .03, 0)
    emit(V, F, 'food~.4#ffffff', soft=45, tint=np.array(C))
    strew(ico(0), [(np.asarray(V[int(rand(0, len(V)))])+[0, 0, .0004], None, .0007, '#ffffff') for _ in range(110)], 'gloss')
    lathe([(0, .001), (.017, .001), (.0185, 0), (.0215, .012), (.0225, .0135), (.021, .0135), (.0175, .003), (0, .003)], (-.066, -.066, 0), 'gloss#f4f0e6', 34, flute=(24, .035)); lathe([(0, .0125), (.006, .0135), (.011, .0108), (.0165, .0104), (.02, .011)][::-1], (-.066, -.066, 0), 'gloss#b81a14', 34, sm=3)


@asset('food', 'ramen-bowl-egg', ML, 'noodles soup japanese')
def _():
    lathe([(0, .004), (.038, .004), (.04, 0), (.047, 0), (.0475, .011), (.056, .016), (.082, .034), (.1, .06), (.1065, .08), (.1055, .082), (.103, .08), (.0965, .061), (.079, .038), (.05, .022), (0, .02)], m='gloss#1f2228', seg=72); torus(.1055, .0014, (0, 0, .081), 'gloss#c8302a', seg=72, seg2=6)
    for i in range(20):   # painted waves round the bowl
        a = i*TAU/20
        for k, r in enumerate((.0085, .0055, .0025)):
            tube([((np.interp(z, [.034, .06, .08], [.082, .1, .1065])+.0004)*math.cos(a+x/.1), (np.interp(z, [.034, .06, .08], [.082, .1, .1065])+.0004)*math.sin(a+x/.1), z) for x, z in ((r*1.7*math.cos(t), .052+r*1.7*math.sin(t)) for t in np.linspace(.1, math.pi-.1, 8))], .0006, 'gloss#e8e2d4', 4, 0)
    z = .0655
    lathe([(0, z), (.06, z), (.098, z), (.0992, z+.0012)][::-1], m='gloss#c87a2c', seg=56)
    it = []
    for i in range(70):   # beads of fat
        a, r = i*2.4, .096*math.sqrt(rand(.1, .98)); it.append(((r*math.cos(a), r*math.sin(a), z+.0001), None, rand(.0012, .0042), pick('#e8a840', '#f0bc58', '#dc9030')))
    strew(([(math.cos(q), math.sin(q), 0) for q in np.arange(10)*TAU/10]+[(0, 0, .12)], [(j, (j+1) % 10, 10) for j in range(10)]), it, 'gloss')
    for i in range(38):   # noodles folded over one another
        a, r = i*2.4, .038*math.sqrt(i/38); x, y = -.012+r*math.cos(a), -.018+r*math.sin(a); d = rand(-.5, .5)+(.6 if i % 3 else 2.2); w = rand(.02, .036); ph = rand(0, 6); c, s = math.cos(d), math.sin(d)
        P = []
        for t in np.linspace(-1, 1, 17):
            u, v = w*1.5*t, .009*math.sin(t*4.4+ph); P.append((x+u*c-v*s, y+u*s+v*c, z-.003+.013*(1-t*t)*(1-r/.06)+.0045*math.sin(t*5+ph*2)*(1-t*t)+.004))
        tube(P, .00235, 'gloss'+pick('#f2d68a', '#ecca78', '#f6de9c'), 7, 0)
    for x, y, a, c in ((.045, .034, 25, 14), (.066, -.004, -38, 18)):   # marinated egg halves
        with at(x, y, z+.006, (c, -10, a)):
            ball(.0225, (0, 0, 0), 'gloss#d8a878', s=(1, 1.25, .78), seg=34, rows=12, hi=0)
            e = [(.0222*math.cos(t), .0278*math.sin(t)) for t in np.arange(36)*TAU/36]; o = [(.0118*math.cos(t), .0125*math.sin(t)-.002) for t in np.arange(26)*TAU/26]
            extr(e, .0016, (0, 0, -.0008), 'gloss#fbf5e8', 'xy', b=.0006, holes=[o]); ball(.0121, (0, -.002, .0), 'gloss#ec7e12', s=(1, 1.05, .2), seg=26, rows=9, lo=0); ball(.007, (.001, -.003, .0012), 'gloss#f89a1c', s=(1, 1, .24), seg=20, rows=7, lo=0)
    # rolled pork with a seared rim and fat swirl
    for i in range(3):
        with at(-.052+.019*i, .044-.004*i, z+.004+.004*i, (12, -16, i*21)):
            sculpt([((0, 0, 0), None, (.0265, .0245, .0035), 0)], .002, 70, 'food~.3#ffffff', bump=lambda V: .0011*np.sin(np.arctan2(V[..., 1], V[..., 0])*5+i*2)-.0004*smooth(V, 160, 3), tris=900, tint=lambda V, C: (lambda r, a: np.where((r > .0215)[:, None], lin('#6a2c14'), np.where((np.abs(((r*320+a/TAU*1.0) % 2.3)-1.1) < .3)[:, None], lin('#f4dcc0'), lin('#c07a58'))))(np.hypot(V[:, 0], V[:, 1]), np.arctan2(V[:, 1], V[:, 0]))*(1+.12*smooth(V, 130, 2))[:, None])
    with at(.008, .0785, z+.028, (-13, 0, 4)):   # toasted seaweed
        sheet(lambda u, v: ((u-.5)*.052, .003*math.sin(u*9)*v, (v-.38)*.082), 10, 8, 'leaf#1f3524', .0007)
    # fish cake with its pink swirl
    with at(-.071, -.004, z+.0055, (10, 12, 15)):
        extr([(.0165*(1+.075*math.cos(12*t))*math.cos(t), .0165*(1+.075*math.cos(12*t))*math.sin(t)) for t in np.arange(72)*TAU/72], .0045, m='gloss#fbf6f2', plane='xy', b=.0007); tube([((.0012+.0016*t)*math.cos(t), (.0012+.0016*t)*math.sin(t), .0046) for t in np.linspace(.3, 6.6, 36)], .0011, 'gloss#ee6a92', 5, 0)
    [tube([(.03+.0052*k, -.05-.002*(k % 2), z+.002), (.034+.0045*k, -.062, z+.0055), (.036+.004*k, -.082, z+.0015)], [.0027, .0024], 'food~.3#c89a5a', 7, 4, flat=1.5) for k in range(5)]
    strew(([(math.cos(q)*k, math.sin(q)*k, h) for k, h in ((1, -.45), (1, .45), (.55, .45), (.55, -.45)) for q in np.arange(10)*TAU/10], [f for i in range(4) for j in range(10) for f in ((i*10+j, i*10+(j+1) % 10, ((i+1) % 4)*10+(j+1) % 10), (i*10+j, ((i+1) % 4)*10+(j+1) % 10, ((i+1) % 4)*10+j))]), [((-.03+rand(-.026, .026), -.058+rand(-.018, .02), z+rand(.003, .0075)), facing((rand(-.7, .7), rand(-.7, .7), 1)), rand(.0032, .0046), pick('#6ab43a', '#8ccc50', '#4f9a2c', '#b4dc7c')) for _ in range(34)], 'gloss')
    strew(ico(0), [((rand(-.05, .05), rand(-.06, .05), z+rand(.009, .014)), None, .0011, pick('#f0e4c0', '#2a241c', '#f0e4c0')) for _ in range(46)], 'gloss')
    for s in sides():   # chopsticks across the rim, and a spoon beside
        rod((-.128, -.05+s*.007, .0865), (.142, -.077+s*.004, .0835), .0024, 'gloss#7a1f1a', .0039, 12); rod((.108, -.0736+s*.0043, .0839), (.1425, -.077+s*.004, .0835), .00385, 'gloss#1f1a18', .0041, 12); torus(.0036, .0005, (.106, -.0734+s*.0043, .0839), 'gold', (0, 90, -6), seg=14, seg2=5)


@asset('food', 'spaghetti-meatballs', ML, 'pasta italian dinner')
def _():
    z = plate(.145, '#f2ece0', '#2f5a8a')
    for i in range(60):   # strands wound into a nest
        a, k = i*2.4, i/60
        R = .082*math.sqrt(k)*rand(.75, 1.05)+.014; h = .005+.044*(1-k)**1.2+rand(0, .005); x, y = .018*math.cos(a*3), .018*math.sin(a*2); ph = rand(0, 6); s = 1 if i % 4 else -1; e = rand(3.4, 5.4)
        P = [((x+R*(1+.12*math.sin(t*2.3+ph))*math.cos(a+s*t)), y+R*(1+.12*math.sin(t*2.3+ph))*math.sin(a+s*t)*.95, z+max(.002, h+.0055*math.sin(t*2.7+ph))) for t in np.linspace(0, e, 21)]
        tube(P, .0022, 'gloss'+pick('#f0cd78', '#e8c068', '#f4d88c'), 6, 0)
    V, C = [], []
    n = 48   # sauce ladled over the top, running down between strands
    f = lambda r, t: z+.058-.6*r*r/.07-.01*(r/.05)**4  # noqa: E731
    P = []
    for k in np.linspace(0, 1, 9):
        for j in range(n):
            t = j*TAU/n; R = .047+.009*math.sin(t*3+1)+.0075*math.sin(t*5+.5)+.004*math.sin(t*9); r = R*k; P.append((r*math.cos(t), r*math.sin(t), f(r, t)+.0025*math.sin(r*230+t*3)*(k < .95)+.0042*(1-k**6))); C.append(mix('#a81c10', '#d8401c', np.array([.5+.5*math.sin(r*300+t*5)]))[0])
    F = [q for i in range(8) for j in range(n) for q in ((i*n+j, (i+1)*n+j, (i+1)*n+(j+1) % n), (i*n+j, (i+1)*n+(j+1) % n, i*n+(j+1) % n))]
    emit(P, F, 'gloss#ffffff', soft=80, tint=np.array(C))
    strew(ico(0), [((r*math.cos(a), r*math.sin(a), f(r, a)+.0045), None, rand(.0014, .003), pick('#d84a22', '#b8241a', '#e8703a', '#5a8a2c')) for a, r in ((rand(0, TAU), rand(.0, .044)) for _ in range(70))], 'gloss', soft=70)
    br = crust('#8a4a28', '#6a3218', '#3a180c', 90, 4)
    for x, y, h in ((.0, .013, .071), (.034, -.012, .06), (-.034, -.006, .061), (.004, -.041, .056), (.03, .036, .055)):
        c = np.array([x, y, z+h]); V, F = ico(3); V = V*(1+.075*smooth(V, 3.4, int(x*900)+40)+.045*smooth(V, 9, 5))[:, None]*.0185; emit(V+c, F, 'food~.25#ffffff', soft=70, tint=br(V))
        q = [(r*(1+.3*math.sin(t*3+x*90))*math.cos(t), r*(1+.3*math.sin(t*3+x*90))*math.sin(t), .0185*1.06*math.sqrt(max(.05, 1-(r*(1+.3*math.sin(t*3+x*90))/.0185)**2))) for r in (0, .0055, .0095, .0122) for t in np.arange(18)*TAU/18]; emit(np.array(q)+c, [g for i in range(3) for j in range(18) for g in ((i*18+j, (i+1)*18+j, (i+1)*18+(j+1) % 18), (i*18+j, (i+1)*18+(j+1) % 18, i*18+(j+1) % 18))], 'gloss#b8281a', soft=80)
    for i in range(4):   # basil
        blade_leaf(.03-.003*i, .021-.002*i, (.004, .012, z+.0905), (0, -16-7*i, 35+i*97), '#2f7a2a', '#6ab04a', .7, .35, .5, .0, 8, .05, veins=4)
    strew(([(-1, -.35, 0), (1, -.35, 0), (1, .35, 0), (-1, .35, 0), (0, 0, .35)], [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (0, 2, 1), (0, 3, 2)]), [((r*math.cos(a), r*math.sin(a), f(r, a)+.0065 if r < .05 else z+.012), facing((rand(-1, 1), rand(-1, 1), 1), rand(0, 6)), rand(.002, .004), pick('#f8ecc0', '#f4e2a4')) for a, r in ((rand(0, TAU), .075*math.sqrt(rand())) for _ in range(110))], 'leaf')
    strew(ico(0), [((r*math.cos(a), r*math.sin(a), z+.0165*(r > .1)*((r-.1)/.03)+.0012), None, rand(.0007, .0014), pick('#3f7a2c', '#2a2018', '#5a9a3c')) for a, r in ((rand(0, TAU), rand(.092, .128)) for _ in range(44))], 'leaf')
    cutlery('fork', -.182, -.005); cutlery('knife', .178, -.005); cutlery('spoon', .206, -.005)


@asset('food', 'steak-dinner-plate', ML, 'meat grill dinner')
def _():
    z = plate(.145, '#2c2f35', None, 'gloss')
    sear, W = crust('#8a4524', '#6a2e16', '#2f130a', 55, 6), (-.022, -.022)
    out = spline([(-.072, -.012), (-.05, -.042), (-.005, -.05), (.04, -.043), (.062, -.018), (.05, .014), (.012, .026), (-.02, .036), (-.055, .028), (-.074, .01)], 5, True); n = len(out); R, C = [], []
    for k, (h, s) in enumerate(((0, .93), (.004, .99), (.013, 1.01), (.021, .985), (.0255, .93), (.0268, .8), (.0272, .55), (.027, .25))):
        for i, (x, y) in enumerate(out):
            p = np.array([W[0]+x*s+.0, W[1]+y*s, z+h+(.0011*math.sin(x*190+y*110) if k > 3 else 0)]); R.append(p); fat = x < -.045+.012*math.sin(i*1.3) and k < 5
            C.append(lin('#e0b070')*(1-.25*math.sin(i*2.1)**2) if fat else sear(p[None])[0]*(1 if k > 2 else .85))
    loft(np.array(R).reshape(8, n, 3), 'gloss#ffffff', soft=60, tint=np.array(C))
    ins = lambda x, y: area_in(out, x-W[0], y-W[1])  # noqa: E731
    for a, m0 in ((38, 9), (-52, 9)):   # crossed grill marks, clipped to the steak
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a))]); o = np.array([-d[1], d[0]])
        for i in range(-m0, m0+1):
            L = [t for t in np.linspace(-.1, .1, 81) if ins(*(np.array(W)+o*i*.0145+d*t))]
            L = [t for t in L if ins(*(np.array(W)+o*i*.0145+d*(t+.006))) and ins(*(np.array(W)+o*i*.0145+d*(t-.006)))]
            if len(L) > 6:
                tube([(*(np.array(W)+o*i*.0145+d*t), z+.0272+.0011*math.sin((o*i*.0145+d*t)[0]*190+(o*i*.0145+d*t)[1]*110)) for t in np.linspace(L[0], L[-1], 8)], [.0004, .0019, .0019, .0004], 'gloss#1c0a05', 5, 0, flat=.5)
    # sliced end showing a pink middle
    for i in range(3):
        with at(.054+.0135*i, -.028+.0015*i, z+.0005, (0, 34+7*i, -6-4*i)):
            e = [(y, h) for y, h in spline([(-.024, .001), (.0, -.0005), (.024, .001), (.0265, .012), (.023, .0235), (0, .0255), (-.023, .0235), (-.0265, .012)], 4, True)]
            for k, c, t in ((1, '#5a2612', .006), (.86, '#a8543a', .0064), (.7, '#cc5a4c', .0068), (.45, '#d8443e', .0072)):
                extr([(y*k, .012+(h-.012)*k) for y, h in e], t, m='gloss'+c, plane='yz', b=.0006 if k == 1 else 0)
    with at(-.024, -.018, z+.0285, (3, 4, 24)):   # melting herb butter
        box(.021, .021, .009, m='gloss#f6de7c', b=.0028); lathe([(.021, 0), (.0185, .0012), (0, .0016)], m='gloss#f0cc50', seg=34, flute=(5, .13)); strew(ico(0), [((rand(-.009, .009), rand(-.009, .009), .009), None, rand(.0006, .0012), '#4f8a34') for _ in range(16)], 'leaf')
    [tube([(-.02+.004*k, -.034, z+.0285), (-.012+.006*k, -.052, z+.0285), (-.01+.008*k, -.0725, z+.026)], [.0024, .002, .0024], 'gloss#e8b83a', 7, 4, flat=1.5) for k in range(2)]
    for i in range(3):   # rosemary
        a = .3+i*.5; P = spline([(-.05, .0, z+.0285), (-.035+.01*i, .012+.004*i, z+.034), (-.012+.012*i, .02+.004*i, z+.033)], 6) if i < 2 else None
        if P is not None:
            tube(P, .0008, 'leaf#6a5a34', 5, 0); strew(([(0, -.1, 0), (0, .1, 0), (1, 0, .12), (.5, 0, .15)], [(0, 2, 3), (2, 1, 3), (0, 3, 1), (0, 1, 2)]), [(P[j], np.c_[unit((math.cos(q), math.sin(q), .5)), unit((-math.sin(q), math.cos(q), 0)), np.cross(unit((math.cos(q), math.sin(q), .5)), unit((-math.sin(q), math.cos(q), 0)))], .009, pick('#4f7a4a', '#6a9460')) for j in range(1, len(P)) for q in (j*1.9, j*1.9+2.1, j*1.9+4.2)])
    for i in range(9):   # asparagus
        y0 = i % 5; x, y, h, a = .052+.009*y0, .012+.004*y0, z+.005+.0088*(i//5), 62+rand(-4, 4)
        with at(x-.02, y+.018, h, (0, 0, a)):
            tube([(-.045, 0, 0), (0, 0, .0005), (.034, 0, .001)], [.0042, .0044, .0037], 'gloss'+pick('#5f9a3c', '#6fae48', '#548a34'), 10, 3); lathe([(.0037, 0), (.0056, .006), (.0052, .014), (.002, .022), (0, .0235)], (.034, 0, .001), 'gloss#5a8a48', 12, (0, 90, 0), sm=2)
            strew(([(0, -.45, 0), (0, .45, 0), (1, 0, .25), (.35, 0, .35)], [(0, 2, 3), (2, 1, 3), (0, 3, 1), (0, 1, 2)]), [((.034+.0055*k, .0046*math.cos(q), .001+.0046*math.sin(q)), np.c_[(1., 0, 0), (0, -math.sin(q), math.cos(q)), (0, math.cos(q), math.sin(q))], .0066, pick('#6a7a5a', '#7a8a4a', '#8a6a7a')) for k in range(3) for q in np.arange(5)*TAU/5+k*.6]+[((u, .004*math.cos(q), .0005+.004*math.sin(q)), np.c_[(1., 0, 0), (0, -math.sin(q), math.cos(q)), (0, math.cos(q), math.sin(q))], .006, '#7a9a4a') for u, q in ((-.03, 1), (-.012, 2.4), (.008, .8), (.022, 2.1))])
    gd = crust('#f0c868', '#dc9a34', '#9a5a1a', 60, 8)
    for i, (x, y) in enumerate(((-.072, .055), (-.045, .07), (-.018, .062), (-.052, .048), (-.092, .036), (-.036, .058))):   # roast potatoes
        V, F = ico(3); V = V*(1+.09*smooth(V, 2.2, i+3))[:, None]*np.array([.0175, .014, .0125]); V = np.minimum(V, [.0125, 1, 1]) if i % 2 else V; emit(V, F, 'food~.25#ffffff', (x, y, z+.013+(.017 if i == 5 else 0)), (rand(-25, 25), rand(-25, 25), rand(0, 180)), soft=35, tint=gd(V+i))
    with at(.082, .046, z+.0035):   # sauce boat for one
        lathe([(0, .001), (.015, .001), (.0165, 0), (.022, .012), (.024, .024), (.0232, .025), (.022, .0235), (.02, .012), (0, .005)], m='gloss#e8e2d4', seg=40); lathe([(.0216, .0205), (.02, .0198), (0, .02)], m='gloss#4a1c0c', seg=36); strew(ico(0), [((r*math.cos(a), r*math.sin(a), .0201), None, .0011, pick('#1f120c', '#2a1810')) for a, r in ((i*2.4, .019*math.sqrt(i/22)) for i in range(22))], 'gloss')
    strew(ico(0), [((r*math.cos(a), r*math.sin(a), z+(.018*(r-.09)/.04 if r > .09 else .0008)), None, rand(.0006, .0012), pick('#f4f0e4', '#1c120c', '#5a9a3c')) for a, r in ((rand(0, TAU), rand(.05, .125)) for _ in range(70))], 'gloss')
    cutlery('fork', -.18, -.005, m='steel#c4c8cc')
    with at(.18, -.005, 0):   # wooden-handled steak knife
        loft([[(x, y, .0048+q) for x, q in ((-w, -.0042), (w, -.0042), (w, .0042), (-w, .0042))] for y, w in ((-.105, .0085), (-.09, .0095), (-.05, .0075), (-.012, .0085))], 'walnut', soft=30); [cyl(.0021, .0088, (0, y, .0004), 'brass', seg=10) for y in (-.085, -.055, -.025)]; box(.017, .006, .0095, (0, -.009, 0), 'steel#c4c8cc', b=.001); extr([(-.0075, -.008), (.0055, -.008), (.0085, .04), (.006, .08), (-.0055, .108), (-.0075, .07)], .0016, (0, 0, .004), 'steel#c4c8cc', 'xy', b=.0005)


@asset('food', 'taco-trio', ML, 'mexican fast food')
def _():
    extr(rrect(.26, .15, .02, 6), .011, m='wood#8a5a34', plane='xy', b=.0025, grain='x'); [lathe([(.012, 0), (.012, .0006), (0, .0006)], (s*.112, 0, .011), 'wood#5a3820', 18) for s in sides()]
    for k in range(4):   # wire rack
        x = (k-1.5)*.0665; tube([(x, -.045, .0115), (x, -.045, .038), (x, -.04, .042), (x, .04, .042), (x, .045, .038), (x, .045, .0115)], .0015, 'chrome', 8, 4)
    [rod((-.0998, y, .0125), (.0998, y, .0125), .0015, 'chrome', seg=8) for y in (-.045, .045)]
    corn = crust('#f2c860', '#e0a23a', '#b06a1e', 42, 2); R = .062
    for k in range(3):
        with at((k-1)*.0665, 0, .0145, (rand(-2, 2), 0, rand(-2, 2))):
            nu, nv = 30, 17; V, C = [], []
            def shell(u, v, o=0.):   # folded tortilla: v runs over the fold, u along it
                y = -R*math.cos(math.pi*(.03+.94*u)); H = math.sqrt(max(R*R-y*y, 0)); t = 2*v-1; h = H*abs(t); w = .0045+.0105*min(1, abs(t)*3)**.6+.007*abs(t)**2+o; return ((1 if t > 0 else -1 if t < 0 else 0)*w*(1 if abs(t) > .1 else abs(t)*10), y, .001+h*1.02+(.0 if abs(t) > .1 else 0)+.0012*math.sin(u*17+v*5)*abs(t))
            g = np.array([[shell(i/nu, j/nv) for i in range(nu+1)] for j in range(nv+1)]); dv, du = np.gradient(g, axis=(0, 1)); N = np.cross(du, dv); N /= np.maximum(np.linalg.norm(N, axis=2), 1e-9)[..., None]
            q = (nu+1)*(nv+1); A, B = (g+N*.0008).reshape(-1, 3), (g-N*.0008).reshape(-1, 3); w = nu+1; F = []
            for j in range(nv):
                for i in range(nu):
                    a, b, c, d = j*w+i, j*w+i+1, (j+1)*w+i+1, (j+1)*w+i; F += [(a, b, c), (a, c, d), (a+q, c+q, b+q), (a+q, d+q, c+q)]
            E_ = [(i, i+1) for i in range(nu)]+[(j*w+nu, (j+1)*w+nu) for j in range(nv)]+[(nv*w+i+1, nv*w+i) for i in range(nu)]+[((j+1)*w, j*w) for j in range(nv)]; F += [f for a, b in E_ for f in ((b, a, a+q), (b, a+q, b+q))]
            V = np.vstack([A, B]); c = corn(V+k*.3); bl = np.clip(smooth(V+k, 95, 9)*2.6-1.25, 0, 1)[:, None]; emit(V, F, 'food~.3#ffffff', soft=70, tint=c*(1-bl)+lin('#6a3412')*bl)
            top = lambda y: math.sqrt(max(R*R-y*y, 0))  # noqa: E731
            mt = crust('#7a3f22', '#5a2812', '#2f1408', 120, 3)
            for i in range(26):   # filling, layer by layer
                y = rand(-.047, .047); V, F = ico(1); V = V*(1+.2*smooth(V, 3, i))[:, None]*rand(.0048, .0075); emit(V, F, 'food~.25#ffffff', (rand(-.009, .009), y, max(.012, top(y)-rand(.013, .024))), soft=65, tint=mt(V+i))
            for i in range(17):
                y = -.05+.1*i/16; r = pick('#8cc84a', '#6ab03a', '#b0dc70'); ribbon([(rand(-.011, .011), y+rand(-.01, .01), top(y)-.013), (rand(-.01, .01), y+rand(-.008, .008), top(y)-.002), (rand(-.014, .014), y+rand(-.014, .014), top(y)+rand(.001, .006)), (rand(-.018, .018), y+rand(-.016, .016), top(y)+rand(-.004, .003))], rand(.004, .0075), .0006, 'leaf'+r, (rand(-1, 1), .4, 1))
            for i in range(9):
                y = -.043+.086*i/8+rand(-.004, .004)
                with at(rand(-.009, .009), y, top(y)-.001, (rand(-40, 40), rand(-40, 40), rand(0, 90))):
                    box(.0078, .0078, .0068, m='gloss'+pick('#d8301f', '#e84a30'), b=.0016)
                    [ball(.0009, (rand(-.003, .003), rand(-.003, .003), .0069), 'gloss#f4d890', seg=5, rows=3) for _ in range(2)]
            ch = [((rand(-.012, .012), y, top(y)+rand(.001, .006)), facing((rand(-1, 1), rand(-1, 1), .4)), rand(.8, 1.2), pick('#f8c434', '#f4b020', '#fad86a')) for y in (rand(-.046, .046) for _ in range(44))]; strew(([(-.0009, -.0009, 0), (.0009, -.0009, 0), (.0009, .0009, 0), (-.0009, .0009, 0), (-.0009, -.0009, .014), (.0009, -.0009, .014), (.0009, .0009, .014), (-.0009, .0009, .014)], [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4), (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7)]), ch, 'gloss')
            tube([(.006*math.sin(i*1.9), y, top(y)+.0055) for i, y in enumerate(np.linspace(-.036, .036, 12))], [.0012, .0023, .0021, .0012], 'gloss#fbf8f0', 8, 4)
            strew(([(math.cos(q)*(1 if j % 2 else .5), math.sin(q)*(1 if j % 2 else .5), 0) for j, q in enumerate(np.arange(10)*TAU/10)]+[(0, 0, .2)], [(j, (j+1) % 10, 10) for j in range(10)]), [((rand(-.01, .01), y, top(y)+rand(.004, .008)), facing((rand(-.6, .6), rand(-.6, .6), 1)), rand(.003, .0045), pick('#3f8a2c', '#5aa83c')) for y in (rand(-.042, .042) for _ in range(12))])
    for x, y, a in ((.113, -.058, 20), (-.112, -.052, 140)):   # lime wedges
        with at(x, y, .0125, (0, 0, a)):
            n = 16; loft([[(r*math.cos(t)*math.cos(p)*1.0, .022*math.sin(p)*1.0, r*math.sin(t)) for t, r in [(0, .0), *[(q, .0165*math.cos(p)**.6) for q in np.linspace(.15, 1.35, 8)]]] for p in np.linspace(-1.5, 1.5, n)], 'gloss#5fae34', soft=50)
            for t, s in ((.15, -1), (1.35, 1)):
                f = lambda p, k: np.array([.0165*k*math.cos(p)**1.6*math.cos(t), .022*math.sin(p)*k, .0165*k*math.cos(p)**1.6*math.sin(t)])+np.array([-math.sin(t), 0, math.cos(t)])*s*.0003  # noqa: E731
                for k, c, o in ((.93, '#eef4c8', 0), (.84, '#b8dc60', .00025)):
                    p_ = [f(q, k)+np.array([-math.sin(t), 0, math.cos(t)])*s*o for q in np.linspace(-1.45, 1.45, 14)]; m_ = len(p_); emit(p_+[f(0, .02)+np.array([-math.sin(t), 0, math.cos(t)])*s*o], [((i, i+1, m_) if s > 0 else (i+1, i, m_)) for i in range(m_-1)], 'gloss'+c, soft=60)
    with at(.0, .1, 0):
        lathe([(0, .002), (.02, .002), (.022, 0), (.03, .012), (.034, .026), (.0325, .027), (.031, .025), (.027, .012), (0, .006)], m='gloss#2f6a7a', seg=40); lathe([(.0305, .0225), (.02, .0245), (0, .026)], m='gloss#c0281a', seg=32); [box(rand(.003, .005), rand(.003, .005), .003, (r*math.cos(a), r*math.sin(a), .0238), 'gloss'+pick('#e04a30', '#d83020', '#f0e8d8', '#4f9a34'), (rand(-30, 30), rand(-30, 30), rand(0, 90)), b=0) for a, r in ((i*2.4, .027*math.sqrt(i/34)) for i in range(34))]


@asset('food', 'roast-chicken-platter', ML, 'turkey dinner feast')
def _():
    n = 72; ov = lambda k, h: [(.225*k*math.cos(t)*(1+.008*math.cos(12*t)*(k > .9)), .165*k*math.sin(t)*(1+.008*math.cos(12*t)*(k > .9)), h) for t in np.arange(n)*TAU/n]  # noqa: E731
    loft([ov(.6, .001), ov(.64, 0), ov(.7, .004), ov(.97, .02), ov(1, .0235), ov(.985, .025), ov(.72, .0095), ov(.6, .0075), ov(.1, .007)], 'silver', soft=45)
    strew(ico(1), [((.219*math.cos(t), .1605*math.sin(t), .0253), None, .003, '#e4e7ea') for t in np.arange(54)*TAU/54], 'silver', soft=70)
    P = [((0, .035, .072), None, (.07, .095, .056), 0), ((0, -.045, .083), None, (.063, .075, .052), 0), ((0, -.1, .07), None, (.03, .028, .024), 0)]
    P += [((s*.026, -.035, .106), None, (.033, .06, .025), 0) for s in sides()]
    for s in sides():
        P += [((s*.062, .045, .062), (s*.06, .108, .084), .036, .021), ((s*.06, .108, .084), (s*.03, .152, .083), .0175, .0095), ((s*.074, -.055, .078), (s*.099, -.012, .058), .019, .0135), ((s*.099, -.012, .058), (s*.088, .035, .05), .0125, .009), ((s*.088, .035, .05), (s*.075, .058, .046), .008, .0045)]
    ro = crust('#d89038', '#b8641e', '#6a2c0c', 17, 4)
    def skin_(V, C):
        k = np.clip((V[:, 2]-.05)/.07, 0, 1)[:, None]; c = ro(V)*(.78+.3*k); g = np.clip(smooth(V, 120, 7)*1.6-.7, 0, 1)[:, None]*.35; return c*(1-g)+lin('#4a1c08')*g
    with at(0, 0, -.0125, (0, 0, 205)):
        sculpt(P, .0095, 170, 'gloss#ffffff', tint=skin_, tris=15000, bump=lambda V: .0009*smooth(V, 55, 3)+.00035*smooth(V, 170, 5)+.0022*np.exp(-(V[..., 0]/.004)**2)*(V[..., 2] > .09)*(V[..., 1] < .03), cuts=[((0, .135, .072), None, (.022, .04, .017), .006)])
        for s in sides():   # leg bones, frills and tied string
            with at(s*.03, .152, .083, (-90, 0, s*21)):
                lathe([(.0062, -.012), (.005, .006), (.0052, .018)], m='bone', seg=14); [ball(.0068, (q*.0045, 0, .021), 'bone', s=(1, 1, .9), seg=14, rows=9) for q in sides()]; lathe([(.0112, -.012), (.0118, -.006), (.0105, .004)], m='gloss#fbf8f0', seg=22); [sheet(lambda u, v: (.0108*math.cos((i+u*.7)*TAU/14)*(1+.55*math.sin(math.pi*v)), .0108*math.sin((i+u*.7)*TAU/14)*(1+.55*math.sin(math.pi*v)), .003+.014*v), 1, 5, 'leaf#fbf8f0', .0004) for i in range(14)]
        rope([(.04*math.cos(t), .135+.0185*math.sin(t), .0835+.003*math.cos(2*t)) for t in np.arange(16)*TAU/16], .0014, 'rope#e8dcc0', closed=True)
        [blade_leaf(.055, .012, (.004*q, .13, .078), (0, -24-10*abs(q), 90+22*q), '#4f7a4a', '#7a9a68', .4, .2, .5, 0, 6, .04) for q in (-1.5, -.5, .5, 1.5)]
    # bed of roast vegetables, lemon, herbs and cress
    gd = crust('#f0c868', '#dc9a34', '#9a5a1a', 60, 8); it = []
    for i in range(24):
        a = i*TAU/24+rand(-.04, .04); e = rand(.74, .84); x, y = .225*e*math.cos(a), .165*e*math.sin(a)
        if .9 < math.cos(a-math.radians(295)):
            continue
        k = i % 6
        if k in (0, 3):
            V, F = ico(3); V = V*(1+.08*smooth(V, 2.2, i))[:, None]*np.array([.021, .017, .0155]); emit(V, F, 'food~.25#ffffff', (x, y, .025), (rand(-25, 25), rand(-25, 25), rand(0, 180)), soft=40, tint=gd(V+i))
        elif k == 1:
            with at(x, y, .021, (0, 0, math.degrees(a)+70)):
                lathe([(.0105, 0), (.0115, .006), (.0085, .04), (.003, .062), (0, .064)], (-.03, 0, 0), 'gloss#e0701c', 16, (0, 90, 0), sm=2); [torus(r, .0005, (q, 0, 0), 'gloss#b8500e', axis='x', seg=14, seg2=4) for q, r in ((-.016, .0113), (-.004, .0104), (.008, .0088), (.018, .0068))]; tuft(6, .016, .002, .003, at_=(-.031, 0, .001), tint=('#4a7a2a', '#8ab84a'), seg=2)
        elif k == 2:
            ball(.0145, (x, y, .0245), 'gloss#d02a1c', s=(1, 1, .92), seg=20, rows=13); [leaf(.0095, .0035, (x, y, .0375), 'leaf#4f8a34', (0, 12, q*72), droop=.5, n=3) for q in range(5)]
        elif k == 4:   # lemon slices
            with at(x, y, .02, (24, 0, math.degrees(a)+90)):
                cyl(.0185, .0042, m='gloss#f4cc2a', seg=30, b=.0008); cyl(.0165, .0046, (0, 0, -.0002), 'gloss#fbf4d0', seg=28, b=0); [extr([(.0014, 0), *[(.0148*math.cos(t), .0148*math.sin(t)) for t in np.linspace(-.27, .27, 5)]], .005, (0, 0, -.0004), 'gloss#f6dc5a', 'xy', b=0, rot=(0, 0, q*40)) for q in range(9)]
        else:   # half onion
            with at(x, y, .017, (-18, 0, math.degrees(a)-90)):
                ball(.0165, (0, 0, .001), 'gloss#c8843a', seg=22, rows=10, hi=0) ; [cyl(r, .0012+.0004*q, m='gloss'+c, seg=24, b=0) for q, (r, c) in enumerate(((.0163, '#e0b060'), (.0135, '#f4e4b8'), (.0108, '#e0b060'), (.008, '#f8ecc8'), (.0052, '#dca850')))]
    for i in range(46):
        a = i*2.39996; e = rand(.62, .88); foliage_ = (.225*e*math.cos(a), .165*e*math.sin(a), rand(.012, .02)); blade_leaf(rand(.024, .04), rand(.014, .022), foliage_, (rand(-20, 20), rand(-45, -8), rand(0, 360)), '#2f6a26', '#7ab04a', .5, .25, .55, .16, 7, .12, veins=3)
    [ball(rand(.003, .006), (.225*e*math.cos(a), .165*e*math.sin(a), .0125), 'gloss#a8541c', s=(1, 1, .3), seg=10, rows=5) for a, e in ((rand(0, TAU), rand(.5, .68)) for _ in range(12))]
    strew(ico(0), [(tuple(np.array([x, y, 0])+[0, 0, .134-(x*x)*9-(y+.03)**2*5.5]), None, rand(.0007, .0013), pick('#3f6a24', '#1f140c', '#f4ead0')) for x, y in ((rand(-.04, .04), rand(-.085, .03)) for _ in range(40))], 'leaf')


@asset('food', 'cheese-board-wine', ML+' visual-novel', 'appetiser grapes picnic')
def _():
    with at(-.02, 0, 0):   # olive-wood paddle board
        out = np.vstack([spline([(-.17, -.1), (.1, -.105), (.165, -.085), (.175, 0), (.165, .085), (.1, .105), (-.17, .1), (-.195, .05), (-.205, .022), (-.25, .017), (-.275, .02), (-.29, 0), (-.275, -.02), (-.25, -.017), (-.205, -.022), (-.195, -.05)], 4, True)]); extr(out, .016, m='wood#a8743e', plane='xy', b=.003, grain='x', holes=[circ(.007, 18, -.268, 0)]); rope([(-.268, .004, .012), (-.285, .012, .018), (-.31, .03, .006), (-.325, .0, .003), (-.3, -.012, .004), (-.268, -.003, .006)], .0022, 'rope#c8b48a')
    z = .016
    with at(-.15, .012, z, (0, 0, 8)):   # holed hard cheese
        H = [((.052, .018, .043), .0115), ((.075, .028, .046), .008), ((.035, .005, .045), .006), ((.082, .01, .044), .006), ((.048, -.0165, .026), .0095), ((.078, -.028, .018), .008), ((.066, -.0235, .036), .0055), ((.022, -.0085, .015), .0055), ((.093, -.01, .025), .009), ((.09, .024, .02), .0075)]
        import manifold3d as mf
        P = [(0, 0)]+[(.1*math.cos(t), .1*math.sin(t)) for t in np.radians(np.linspace(-20, 28, 12))]; M = mf.Manifold.hull_points(np.array([(x, y, h) for x, y in P for h in (0, .045)]))
        for c, r in H:
            V, F = ico(3); M = M-mf.Manifold(mf.Mesh64((V*r+c).astype(float), F.astype(np.uint64)))
        g = M.to_mesh64(); V = np.asarray(g.vert_properties)[:, :3]; d = np.min([np.abs(np.linalg.norm(V-c, axis=1)-r) for c, r in H], axis=0); emit(V, np.asarray(g.tri_verts).astype(int), 'gloss#ffffff', soft=32, tint=np.where((d < 1e-4)[:, None], lin('#e0a832'), lin('#f6cc58')))
        extr(np.vstack([[(.1*math.cos(t), .1*math.sin(t)) for t in np.radians(np.linspace(-20, 28, 12))], [(.1028*math.cos(t), .1028*math.sin(t)) for t in np.radians(np.linspace(28, -20, 12))]]), .0455, m='gloss#c8702a', plane='xy', b=.0006)
    with at(.025, .055, z):   # white-rind wheel with a wedge taken out
        A = np.radians(np.linspace(-38, 262, 34)); bl = blotch(70, .13, 4, '#c8b890')
        def ring_(r, h): return [(r*math.cos(t), r*math.sin(t), h) for t in A]
        for lv, m, c in (([(.044, 0), (.047, .004), (.047, .024), (.044, .028), (0.0005, .0285)], 'food~.25', '#f6f0e2'),):
            R = np.array([ring_(r, h) for r, h in lv]); V = R.reshape(-1, 3); k = len(A); F = [f for i in range(len(lv)-1) for j in range(k-1) for f in ((i*k+j, i*k+j+1, (i+1)*k+j+1), (i*k+j, (i+1)*k+j+1, (i+1)*k+j))]; emit(V, F, m+'#ffffff', soft=50, tint=bl(V, np.tile(lin(c), (len(V), 1))))
        for t, s in ((A[0], 1), (A[-1], -1)):
            q = [(0, .0), (.044, 0), (.047, .004), (.047, .024), (.044, .028), (0, .0285)]; n_ = np.array([math.sin(t), -math.cos(t), 0])*s; V = np.array([(r*math.cos(t), r*math.sin(t), h) for r, h in q]); o = [(0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5)]; a, b, c = V[o[0][0]], V[o[1][1]], V[o[1][2]]
            o = o if np.dot(np.cross(b-a, c-a), n_) > 0 else [f[::-1] for f in o]; emit(V, o, 'gloss#f8e8b0', soft=20); V2 = np.array([(r*math.cos(t), r*math.sin(t), h) for r, h in ((0, .002), (.043, .002), (.0452, .005), (.0452, .023), (.043, .026), (0, .0263))])+n_*.0004; emit(V2, o, 'gloss#f6dc90', soft=20)
        with at(.02, -.052, 0, (0, 0, -70)):
            extr([(0, 0), *[(.045*math.cos(t), .045*math.sin(t)) for t in np.linspace(-.42, .42, 7)]], .0275, m='gloss#f6dc90', plane='xy', b=.0008); extr([(0, 0), *[(.0465*math.cos(t), .0465*math.sin(t)) for t in np.linspace(-.44, .44, 7)]], .0014, (0, 0, .0272), 'food~.25#f6f0e2', 'xy', b=.0005)
    with at(-.095, -.055, z, (0, 0, -8)):   # blue cheese
        q = [(-.032, -.018), (.03, -.02), (.026, .018), (-.018, .02)]; V = [(x, y, h) for h in (0, .03) for x, y in q]; hull(V, 'food~.2#f2ecd4'); mold = [((rand(-.024, .024), -.0205+rand(-.0002, .0002)+.0, rand(.004, .027)), facing((0, -1, 0)), rand(.0012, .0034), pick('#4a6a7a', '#5a7a8a', '#3a5a6a')) for _ in range(22)]+[((rand(-.02, .022), rand(-.014, .014), .0302), None, rand(.0012, .0036), pick('#4a6a7a', '#5a7a8a')) for _ in range(20)]; strew(([(math.cos(a)*(1+.4*math.sin(a*3)), math.sin(a)*(1+.3*math.cos(a*2)), 0) for a in np.arange(9)*TAU/9]+[(0, 0, .15)], [(j, (j+1) % 9, 9) for j in range(9)]), mold, 'leaf')
    ck = crust('#eccb8a', '#d8a452', '#a86a28', 70, 3)
    for i in range(6):   # crackers, fanned
        with at(-.03+.0125*i, -.066+.002*i, z+.0035+.0042*min(i, 4), (0, -13 if i else 0, 10*i)):
            V = [(r*math.cos(t)*(1+.03*math.cos(16*t)*(r > .02)), r*math.sin(t)*(1+.03*math.cos(16*t)*(r > .02)), h) for r, h in ((.0245, 0), (.0252, .0014), (.0240, .0029), (.013, .0031)) for t in np.arange(48)*TAU/48]; loft(np.array(V).reshape(4, 48, 3), 'wax#ffffff', soft=60, tint=ck(np.array(V)+i)); [cyl(.0009, .0003, (.011*math.cos(t)*k, .011*math.sin(t)*k, .0033), 'food~.25#8a5220', seg=6) for k in (1, 1.75) for t in np.arange(6 if k == 1 else 10)*TAU/(6 if k == 1 else 10)]
    B, G = spline([(.148, .02, z+.045), (.125, -.005, z+.04), (.105, -.04, z+.026), (.09, -.07, z+.014)], 8), []
    tube([(.165, .035, z+.05), *B[::4]], [.0022, .0012], 'wood#7a5a34', 7, 3)
    for i in range(46):   # grapes on a branching stem
        t = i/46; p = B[int(t*(len(B)-1))]; a = i*2.4; r = .021*(1-.6*t)+.003; q = p+np.array([r*math.cos(a), r*math.sin(a)*.8, r*.55*math.sin(a*1.7)]); q[2] = max(q[2], z+.0088); c = pick('#5a1f4a', '#6a2a58', '#48183c', '#742f5a'); ball(.0088*rand(.92, 1.08), tuple(q), 'gloss'+c, s=(1, 1, 1.1), seg=13, rows=9); G.append((p, q))
    [rod(tuple(p), tuple(q), .0006, 'leaf#7a8a3a', seg=4) for p, q in G[::3]]; blade_leaf(.05, .045, (.16, .03, z+.05), (0, -14, 60), '#3f7a2c', '#8ab44a', .7, .2, .4, .2, 9, .1); tube([(.158, .03, z+.05), (.17, .012, z+.056), (.178, .02, z+.048), (.17, .026, z+.046), (.178, .012, z+.04)], [.0009, .0004], 'leaf#8a9a4a', 5, 5)
    for x, y, a in ((-.045, .012, 20), (-.062, -.008, 100), (-.03, -.018, -40)):   # walnuts and figs
        with at(x, y, z+.0075, (12, 0, a)):
            V, F = ico(3); V = V*(1+.1*np.sin(V[:, 0]*13+4*smooth(V, 2, 3))*np.abs(V[:, 1])**.5)[:, None]*[.0125, .0105, .0085]; V[:, 1] += .0012*np.sign(V[:, 1]); emit(V, F, 'food~.25#b88a54', soft=70)
    for x, y in ((.09, .082), (.115, .06)):
        with at(x, y, z+.0115, (-34, 14, 0)):
            ball(.0165, (0, 0, 0), 'gloss#4a2a4a', seg=26, rows=10, hi=0); cyl(.0162, .001, m='gloss#e8d0a0', seg=28, b=0); lathe([(.0132, .001), (.0128, .0018), (0, .0012)], m='gloss#c83a4a', seg=26); strew(ico(0), [((.012*math.sqrt(k/40)*math.cos(k*2.4), .012*math.sqrt(k/40)*math.sin(k*2.4), .0019), None, .0008, '#f0d8a0') for k in range(40)], 'gloss')
    with at(-.12, .083, z+.0045, (0, 0, 20)):   # cheese knife
        loft([[(x, r*math.cos(t)*.7, r*math.sin(t)*.55) for t in np.arange(10)*TAU/10] for x, r in ((-.055, .004), (-.05, .008), (-.02, .0065), (.0, .0075), (.004, .005))], 'walnut', soft=60); extr([(.0, -.004), (.045, -.0055), (.06, -.0045), (.071, .004), (.064, .0035), (.058, .001), (.052, .0065), (0, .0045)], .0014, (0, 0, -.0007), 'steel#c4c8cc', 'xy', b=.0004)
    # bottle with label, foil and punt; two glasses of red
    with at(.235, .075, 0):
        lathe([(0, .008), (.02, .004), (.034, 0), (.037, .004), (.0375, .02), (.0375, .175), (.0355, .19), (.027, .207), (.017, .222), (.0145, .24), (.014, .285), (.0158, .286), (.0158, .292), (.0145, .294), (0, .294)], m='gloss#182a1c', seg=48); lathe([(.0154, .228), (.015, .285), (.0166, .286), (.0166, .2925), (.0152, .295), (0, .2955)], m='gloss#7a1a24', seg=36); torus(.0157, .0004, (0, 0, .232), 'gold', seg=34, seg2=4)
        A = np.radians(np.linspace(190, 350, 26)); lb = lambda r, h0, h1, c, m='leaf': emit([(r*math.cos(t), r*math.sin(t), h) for h in (h0, h1) for t in A], [f for j in range(25) for f in ((j, j+1, 27+j), (j, 27+j, 26+j))], m+c, soft=60)  # noqa: E731
        lb(.03775, .06, .145, '#f0e8d2'); lb(.0379, .064, .0655, '#b8903a', 'gold'); lb(.0379, .1395, .141, '#b8903a', 'gold'); lb(.0379, .118, .121, '#7a1a24')
        text('RESERVE', .0075, (0, -.0374, .108), 'gloss#3a1a18', t=.0014, w=.0011); text('2019', .009, (0, -.0374, .075), 'gloss#7a1a24', t=.0014, w=.0012); extr([(-.009, .1), (.009, .1), (.009, .0985), (-.009, .0985)], .0012, (0, -.0376, 0), 'gold', b=0); extr(star(8, .0062, .0035), .001, (0, -.0376, .13), 'gold', b=0)
    for x, y, f in ((.215, -.055, .55), (.29, -.01, .42)):
        with at(x, y, 0):
            lathe([(0, .0005), (.033, .0005), (.0335, .0015), (.02, .0032), (.006, .007), (.0036, .016), (.0032, .07), (.0045, .083), (.012, .091), (.026, .103), (.0375, .122), (.0405, .142), (.038, .168), (.034, .188), (.0333, .188), (.0372, .168), (.0397, .142), (.0367, .1225), (.0255, .1045), (.011, .093), (0, .091)], m='glass', seg=44); h = .093+.095*f; p = [(.0, .0922), (.0105, .0938), (.0248, .1052), (.036, .1228), (.0389, .142), (.0365, .168)]; q = [w for w in p if w[1] < h]+[(float(np.interp(h, [w[1] for w in p], [w[0] for w in p])), h)]; lathe(q+[(0, h)], m='liquid#a8182e', seg=40)


@asset('food', 'bento-box-lunch', ML, 'japanese rice lunch')
def _():
    K, L = 'gloss#1a181a', 'gloss#a82a24'
    X, Y = .125, .082
    extr(rrect(2*X, 2*Y, .014, 7), .006, m=K, plane='xy', b=.002); extr(rrect(2*X, 2*Y, .014, 7), .034, (0, 0, .003), K, 'xy', b=.0015, holes=[rrect(2*X-.009, 2*Y-.009, .0105, 7)]); extr(rrect(2*X-.0095, 2*Y-.0095, .0104, 7), .0015, (0, 0, .006), L, 'xy', b=0)
    pipe_ = rrect(2*X+.0006, 2*Y+.0006, .0143, 7); [tube([(x, y, h) for x, y in pipe_], .0007, 'gold', 5, 0, True) for h in (.0335,)]
    box(.0035, 2*Y-.01, .026, (.008, 0, .006), L, b=.001); box(X-.014, .0035, .026, (.0655, .004, .006), L, b=.001); box(.0035, Y-.011, .024, (.066, -.0385, .006), L, b=.001)
    # rice: a mound of separate grains, with a pickled plum and sesame
    H = lambda x, y: .027+.0085*(1-((x+.058)/.056)**4)*(1-(y/.076)**4)+.0012*math.sin(x*160)*math.sin(y*130)  # noqa: E731
    sheet(lambda u, v: (-.1195+.1245*u, -.0765+.153*v, H(-.114+.112*u, -.076+.152*v)-.0004), 12, 14, 'gloss#e8e4da', 0.)
    g = ([(0, 0, -1), (0, 0, 1), (.42, 0, 0), (-.2, .36, 0), (-.2, -.36, 0)], [(0, 3, 2), (0, 4, 3), (0, 2, 4), (1, 2, 3), (1, 3, 4), (1, 4, 2)])
    strew(g, [((x, y, H(x, y)+rand(-.0005, .0012)), facing((S.rng.normal(), S.rng.normal(), .35)), .0043, pick('#fbf9f2', '#f2eee2', '#ffffff')) for x, y in ((rand(-.1185, .0045), rand(-.0755, .0755)) for _ in range(1500))], 'gloss', soft=70)
    V, F = ico(3); emit(V*(1+.06*smooth(V, 3, 2)-.07*np.abs(np.sin(V[:, 0]*6+V[:, 1]*3)))[:, None]*[.0125, .012, .0095], F, 'gloss#b81f34', (-.058, 0, .0405), soft=70)
    strew(g, [((x, y, H(x, y)+.0022), facing((S.rng.normal(), S.rng.normal(), .1)), .0019, '#1c1814') for x, y in ((-.058+S.rng.normal(0, .025), S.rng.normal(0, .03)) for _ in range(75)) if abs(x+.058) < .056 and abs(y) < .07 and math.hypot(x+.058, y) > .014], 'gloss')
    # glazed salmon on a leaf
    [blade_leaf(.05, .036, (.02+.02*i, .02, .009), (0, -22, 60+14*i), '#3f7a34', '#7ab04a', .4, .2, .5, .14, 9, .04) for i in range(4)]
    for k, (y, r) in enumerate(((.034, 6), (.055, -4))):
        with at(.0655, y, .0125+.004*k, (10, 0, r)):
            n = 14; q = [(-.0115, .001), (-.004, 0), (.007, .001), (.0115, .006), (.01, .012), (.002, .0145), (-.008, .012), (-.0125, .006)]; R = [[(x, a*w, b*w+.0012*math.sin(x*70)) for a, b in q] for x, w in zip(np.linspace(-.044, .044, n), [.78, .95]+[1]*10+[.95, .8])]; C = np.array([mix('#f08a5a', '#8a2f10', np.array([np.clip((b-.004)*70+.35*math.sin(x*180+a*200), 0, 1)]))[0] for x in np.linspace(-.044, .044, n) for a, b in q]); loft(R, 'gloss#ffffff', soft=65, tint=C)
            [tube([(x, -.0095, .0128), (x+.002, 0, .0158), (x+.004, .0085, .0135)], [.0003, .0007, .0003], 'gloss#fbd0b0', 4, 3) for x in np.linspace(-.036, .034, 8)]; strew(g, [((rand(-.038, .038), rand(-.007, .007), .0155), facing((S.rng.normal(), S.rng.normal(), .1)), .0019, '#f4e8c8') for _ in range(18)], 'gloss')
    # rolled omelette showing its spiral
    for i in range(3):
        with at(.029, -.018-.0215*i, .0245, (0, -16, 0)):
            e = rrect(.032, .0265, .0085, 5); extr(e, .0185, (0, 0, 0), 'gloss#f4c03a', 'xz', b=.0025); tube([((.0008+.00165*t)*1.15*math.cos(t), -.0094, (.0008+.00165*t)*math.sin(t)) for t in np.linspace(.4, 6.9, 34)], .0006, 'gloss#c07a18', 4, 0)
    # octopus sausages, broccoli, tomatoes, edamame
    for x, y, a in ((.079, -.02, 10), (.103, -.024, 60)):
        with at(x, y, .0215, (0, 0, a)):
            lathe([(.0085, -.002), (.0088, .006), (.0075, .0135), (.0035, .0175), (0, .018)], m='gloss#d8482a', seg=22, sm=2); [tube([(.006*math.cos(t), .006*math.sin(t), 0), (.0085*math.cos(t), .0085*math.sin(t), -.006), (.0135*math.cos(t), .0135*math.sin(t), -.0085)], [.0032, .0028, .0016], 'gloss#d8482a', 7, 4) for t in np.arange(6)*TAU/6]; [ball(.0013, (s*.0033, -.008, .0095), 'gloss#1a1412', seg=7, rows=5) for s in sides()]
    for x, y, r in ((.082, -.055, .0135), (.104, -.058, .0115)):
        tube([(x, y, .01), (x, y, .023)], [.0055, .0075], 'gloss#9ac468', 10, 2); fl = []
        for i in range(12):
            a, q = i*2.4, math.sqrt(i/12); c = np.array([x+r*.8*q*math.cos(a), y+r*.8*q*math.sin(a), .0285+r*.55*(1-q*q)]); fl += [(c+(lambda o: o*r*.42)(unit(S.rng.normal(0, 1, 3)+[0, 0, .6])), None, r*rand(.13, .2), pick('#3f7f2c', '#4f9434', '#357026', '#62a83e')) for _ in range(17)]; ball(r*.4, tuple(c), 'gloss#3a7428', seg=9, rows=6)
        strew(ico(0), fl, 'leaf', soft=80)
    for x, y in ((.058, -.066), (.0585, -.05)):
        with at(.1135, -.0405 if y < -.06 else -.0085, .0185):
            ball(.0082, m='gloss#d82a1c', seg=20, rows=13); [leaf(.0065, .0022, (0, 0, .008), 'leaf#4f8a34', (0, 14, q*72), droop=.6, n=3) for q in range(5)]
    with at(0, -.1045, .0):   # chopsticks on a rest, napkin beneath
        loft([[(x, y*1.0, h) for y, h in ((-.006, 0), (.006, 0), (.005, .005+q), (0, .0042+q), (-.005, .005+q))] for x, q in ((-.099, .001), (-.094, 0), (-.085, -.0008), (-.076, 0), (-.071, .001))], 'gloss#3a6a8a', soft=40)
        for s in sides():
            rod((-.125, s*.0035, .0082), (.115, s*.0055, .0045), .0017, 'gloss#1a181a', .0035, 12); rod((.075, s*.0051, .0051), (.1158, s*.0055, .0045), .0037, L, .0041, 12); torus(.0033, .0005, (.074, s*.0051, .0051), 'gold', axis='x', seg=14, seg2=5)
    sheet(lambda u, v: (-.15+.3*u, -.125+.232*v, .0003+.0011*math.sin(u*19+v*5)*math.sin(v*17)*(abs(2*u-1) > .84 or v < .18)-.0004), 26, 18, 'cloth~.6#2f4a78', .0008, (0, 0, -.0012))


@asset('food', 'pancakes-berry-stack', ML, 'breakfast dessert syrup')
def _():
    z = plate(.135, '#dfe9ec', '#6a9ab0'); T = []
    n = 52; h = .0128
    top = crust('#d89440', '#b8691e', '#8a4310', 34, 5); P0 = lin('#f6dc9c')
    for i in range(5):
        r0 = rand(.068, .074); dx, dy = (rand(-.005, .005), rand(-.005, .005)) if i < 4 else (0, 0); ph = rand(0, 6); R = lambda t: r0*(1+.014*math.sin(3*t+ph)+.009*math.sin(5*t+2*ph))  # noqa: E731
        lv = [(.0, .0008), (.8, 0), (.93, .0012), (.99, .0042), (1, .0066), (.985, .0092), (.94, .0118), (.86, .0129), (.5, .0132), (0, .0133)]; V, C = [], []
        for k, q in lv:
            for j in range(n):
                t = j*TAU/n; p = np.array([dx+k*R(t)*math.cos(t), dy+k*R(t)*math.sin(t), z+i*h+q+.0008*math.sin(2*t+ph)]); V.append(p); e = np.clip((abs(k)-.955)/.035, 0, 1)*(.002 < q < .011); c = top((p+i*.4)[None])[0]*(1 if q > .01 else .9); g = np.clip(1-abs(k-.93)/.03, 0, 1)*.25; C.append((c*(1-g)+lin('#e8b868')*g)*(1-e)+P0*e)
        loft(np.array(V).reshape(len(lv), n, 3), 'food~.25#ffffff', soft=70, tint=np.array(C)); T.append((r0, dx, dy))
    t0 = z+5*h+.0012
    # syrup pooled on top, running over the edge and round the plate
    m = 84; drip = [(10, .038), (62, .055), (108, .03), (165, .06), (214, .034), (262, .058), (318, .046)]
    def edge(t):
        d = min(((abs((math.degrees(t)-a+180) % 360-180)), L) for a, L in drip); return math.exp(-(d[0]/7.5)**2)
    R0 = lambda t: .043+.006*math.sin(3*t+1)+.004*math.sin(7*t)+edge(t)*.027  # noqa: E731
    V = [(k*R0(t)*math.cos(t), k*R0(t)*math.sin(t), t0+q) for k, q in ((1, -.0014), (1.004, .0005), (.965, .0017), (.86, .0021), (.4, .0022)) for t in np.arange(m)*TAU/m]; loft(np.array(V).reshape(5, m, 3), 'gloss#8a3c0c', soft=80)
    for a, L in drip:
        t = math.radians(a); d = np.array([math.cos(t), math.sin(t), 0]); q = [(.05, .0008), (.064, .0009), (.0712, -.0022), (.0755, -.0085)]; Zs = np.arange(.017, L+.001, .0095); q += [(.0752+.0022*math.cos((x+.0013)*TAU/h), -x) for x in Zs]; P = [d*r+[0, 0, t0+y] for r, y in q]; k = len(P); tube(P, [.0045]*2+[.0042]*(k-4)+[.0045, .0056], 'gloss#8a3c0c', 11, 4)
    for a, r, s in ((165, .084, 1.25), (62, .085, 1), (262, .086, 1.15), (290, .092, .6), (185, .095, .5)):
        lathe([(.0165*s, 0), (.0168*s, .0012), (.0145*s, .0024), (0, .0028)], (r*math.cos(math.radians(a)), r*math.sin(math.radians(a)), z+.0002), 'gloss#8a3c0c', 34, flute=(3, .12))
    with at(-.006, .006, t0+.0018, (0, 0, 24)):   # butter, softening at its foot
        box(.027, .025, .0105, (0, 0, .0), 'gloss#f8e288', (3, -2, 0), b=.0032); lathe([(.0215, 0), (.0205, .0013), (.012, .0022), (0, .0022)], m='gloss#f4d468', seg=34, flute=(4, .1))
    def blueberry(p, r, rot):
        with at(*p, rot=rot):
            V, F = ico(2); c = mix('#26305e', '#7484b8', np.clip(.35+.5*smooth(V, 2, int(p[0]*999)+200), 0, 1)); emit(V*r*[1, 1, .9], F, 'leaf#ffffff', soft=80, tint=c); lathe([(.0042*r/.0085, .0066*r/.0085), (.0044*r/.0085, .0085*r/.0085), (.0034*r/.0085, .0086*r/.0085), (.0028*r/.0085, .007*r/.0085), (0, .0068*r/.0085)], m='leaf#1c2342', seg=20, flute=(5, .16))
    def raspberry(p, r, rot):
        with at(*p, rot=rot):
            it = []
            for i in range(32):
                u = 1-1.55*(i+.5)/32; a = i*2.39996; q = math.sqrt(max(0, 1-u*u)); it.append(((q*math.cos(a)*r*.86, q*math.sin(a)*r*.86, u*r*1.12), None, r*.3, pick('#d01f3c', '#b8142f', '#e23a54')))
            strew(ico(1), it, 'gloss', soft=80); ball(r*.82, (0, 0, 0), 'gloss#8a0f22', s=(1, 1, 1.15), seg=12, rows=8)
    def strawberry(p, r, rot):
        with at(*p, rot=rot):
            pr = [(0, 0), (.35, .12), (.72, .55), (.96, 1.05), (.98, 1.4), (.72, 1.72), (.2, 1.78), (0, 1.76)]; lathe([(x*r, y*r) for x, y in pr], m='gloss#d0201c', seg=26, sm=3); q = spline(pr, 3); strew(ico(0), [((w[0]*r*1.0*math.cos(a), w[0]*r*math.sin(a), w[1]*r), None, r*.055, '#f4d070') for k, w in enumerate(q[2:16:2]) for a in np.arange(8)*TAU/8+k*.4], 'gloss'); [blade_leaf(r*1.05, r*.42, (0, 0, 1.76*r), (0, 14, i*51), '#3f7a2c', '#8abc58', .5, .3, .4, 0, 5) for i in range(7)]; rod((0, 0, 1.75*r), (.1*r, 0, 2.25*r), r*.07, 'leaf#7aa04a', seg=6)
    y = t0+.0022
    for p, r, q in (((.026, -.014, y+.0072), .0086, (18, 10, 0)), ((-.032, -.012, y+.0072), .0084, (-14, 20, 0)), ((.03, .02, y+.0072), .0082, (0, -30, 0)), ((.008, -.036, y+.0068), .0085, (30, 0, 40)), ((-.016, .036, y+.007), .008, (-30, 0, 0))):
        blueberry(p, r, q)
    for p, r, q in (((.009, -.022, y+.0095), .0098, (24, -8, 0)), ((-.018, -.03, y+.0092), .0094, (50, 20, 10)), ((.018, .034, y+.0092), .0095, (-30, 30, 0)), ((-.036, .014, y+.0088), .009, (10, -60, 0))):
        raspberry(p, r, q)
    strawberry((-.012, -.009, y+.0165), .0098, (-24, 58, 200)); strawberry((.096, -.028, z+.0125), .0125, (0, 78, 160)); blueberry((.088, .012, z+.0092), .0085, (20, 40, 0)); blueberry((.099, .02, z+.0105), .008, (-40, 0, 0)); raspberry((.082, -.052, z+.0105), .0095, (60, 0, 0)); blueberry((-.092, -.04, z+.0095), .0084, (-20, -40, 0))
    [blade_leaf(.024-.002*i, .0145, (.004, .008, y+.0145), (0, -34, 20+i*92), '#2f8a3c', '#7ac468', .5, .3, .5, .12, 8, .06, veins=4) for i in range(4)]
    strew(ico(0), [((r*math.cos(a), r*math.sin(a), t0+rand(.0018, .003) if r < .066 else z+.0012+max(0, (r-.09)*.42)), None, rand(.0004, .001), '#ffffff') for a, r in ((rand(0, TAU), .12*math.sqrt(rand())) for _ in range(190)) if not .066 < r < .08], 'leaf')
    cutlery('fork', -.172, -.005); cutlery('knife', .17, -.005)


# ---- fairground
FR = 'tycoon party-minigames open-world-crime-sandbox'
LC = ('#e8402a', '#f0b82a', '#2f8fd0', '#3fa85a', '#e86aa0', '#8a5ad0')
CR, RD, NV, YL = 'body#f1ead8', 'body#c8302a', 'body#27408a', 'body#eeb52c'
CT, YT, RT = 'trim#f1ead8', 'trim#f2b92c', 'trim#c8302a'
BULB = 'glow#ffdf94*1.5'


def bulbs(pts, r=.035, m=BULB, base=None, n=(0, -1, 0)):
    for p in pts:
        ball(r, tuple(p), m, seg=6, rows=4)
        if base:
            q = np.asarray(p, float)-unit(n)*r*.7
            rod(tuple(q-unit(n)*r*.5), tuple(q), r*.8, base, seg=8)


def scallops(n, w, h, at_=(0, 0, 0), rot=(0, 0, 0), ms=(RD, CR), t=.02, trim='gold'):
    """Row of hanging tongues in alternating colours with a gilt bead, facing -Y."""
    with at(*at_, rot=rot):
        for i in range(n):
            x, k = -w/2+w*(i+.5)/n, w/n*.5
            P = np.vstack([[(x-k, 0)], arc(k, 180, 360, 8, x, -h+k), [(x+k, 0)]])
            extr(P, t, (0, .002*(i % 2), 0), ms[i % len(ms)], b=t*.2)
            if trim:
                ball(t*1.1, (x, 0, -h-t*.4), trim, seg=8, rows=6)


def stripedcone(r, h, at_=(0, 0, 0), n=16, ms=('canvas#c8302a', 'canvas#f3ead6'), r2=0., sag=.12, power=1., nv=8, nu=4, t=.02, seam=None):
    """Tent roof of sewn gores that dip between their seams."""
    with at(*at_):
        for k in range(n):
            a0, a1 = k*TAU/n, (k+1)*TAU/n

            def f(u, v, o=0., a0=a0, a1=a1):
                R = r+(r2-r)*v
                a = a0+(a1-a0)*u
                d = sag*math.sin(math.pi*u)*(1-v)*r*.35+(sag*.55*math.sin(math.pi*v)*h)
                return R*math.cos(a), R*math.sin(a), h*v**power-d+o
            sheet(f, nu, nv, ms[k % len(ms)], t, soft=70)
            if seam:
                tube([f(0, v, t) for v in np.linspace(0, 1, nv+1)], t*.8, seam, 5, 0)


@asset('buildings', 'ferris-wheel', FR, 'fairground amusement ride')
def _():
    thrift(2.5, 38000)
    R, H, n = 7, 8.7, 12
    # legs: laced A-frames on a girder base
    for s in sides():
        for q in sides():
            a, b = np.array([s*1.75, q*3.9, .45]), np.array([s*1.08, q*.18, H])
            for o in (-.17, .17):
                rod(tuple(a+[0, o, 0]), tuple(b+[0, o*.7, 0]), .085, CR, seg=10)
            P = [a+(b-a)*i/11+[0, .165*(1 if i % 2 else -1), 0] for i in range(12)]
            for p, r_ in zip(P, P[1:]):
                rod(tuple(p), tuple(r_), .035, CR, seg=6)
            box(.75, .75, .12, (a[0], a[1], .33), 'gunmetal', b=.02); bolts([(a[0]+i*.27, a[1]+j*.27, .45) for i in sides() for j in sides()], .05, 'darksteel', (0, 0, 1))
        beam((s*1.5, -1.95, 4.3), (s*1.5, 1.95, 4.3), .12, .14, CR); box(.36, 9.4, .33, (s*1.75, 0, 0), RD, b=.03); cyl(.42, .5, (s*1.2, 0, H), RD, axis='x', seg=28); cyl(.26, .1, (s*1.5, 0, H), 'gold', axis='x', seg=24)
        extr(star(5, .24, .1), .04, (s*1.56, 0, H), CR, 'yz', b=.008)
    for y in (-4.3, 0, 4.3):
        box(3.5, .3, .26, (0, y, 0), RD, b=.03)
    with node('wheel', 0, 0, H):
        cyl(.3, 2.0, m='darksteel', axis='x', seg=22)
        for s in sides():
            cyl(.62, .12, (s*.78, 0, 0), RD, axis='x', seg=32); torus(.52, .035, (s*.86, 0, 0), 'gold', axis='x', seg=30, seg2=7)
            pts = lambda r, k, o=0: [(s*.78, r*math.sin(TAU*(i+o)/k), r*math.cos(TAU*(i+o)/k)) for i in range(k)]  # noqa: E731
            for r, w in ((R, .075), (R*.88, .05), (R*.5, .05)):
                tube(pts(r, 48), w, RD if r == R else CR, 7, 0, True)
            A, B = pts(R, 48), pts(R*.88, 48)
            for i in range(48):
                rod(A[i], B[i] if i % 2 else B[i-1], .025, CR, seg=5)
            for i in range(n):
                a = TAU*i/n
                d, e = np.array([0, math.sin(a), math.cos(a)]), np.array([0, math.cos(a), -math.sin(a)])
                o = np.array([s*.78, 0, 0])
                for q in sides():
                    rod(tuple(o+d*.55+e*q*.1), tuple(o+d*R*.88+e*q*.2), .04, CR, seg=7)
                for k in range(1, 6):
                    p = d*(.55+k*.97)
                    rod(tuple(o+p+e*(.1+.018*k)), tuple(o+p-e*(.1+.018*k)), .022, CR, seg=5)
                bulbs([o+d*(1.1+k*.85)+[s*.07, 0, 0] for k in range(6)], .06, 'glow'+LC[i % 6]+'*1.2')
            bulbs([np.array(p)+[s*.09, 0, 0] for p in pts(R, 48, .5)], .062)
        for i in range(n):
            a = TAU*i/n
            rod((-.86, R*math.sin(a), R*math.cos(a)), (.86, R*math.sin(a), R*math.cos(a)), .06, 'darksteel', seg=9)
    for i in range(n):
        a = TAU*i/n
        with node(f'cabin_{i+1}', 0, -R*math.sin(a), H+R*math.cos(a)):
            c = 'body'+LC[i % 6]
            # tub with a rolled rim and gilt band, bench, posts and a fluted canopy
            loft([[(x*k, y*k, z) for x, y in rrect(1.3, 1.24, .3, 3)] for z, k in ((-1.86, .6), (-1.82, .74), (-1.6, .93), (-1.15, 1.0), (-1.12, 1.04), (-1.08, 1.04), (-1.08, .96), (-1.5, .88), (-1.72, .7))], c, soft=45)
            tube([(x*1.0, y*1.0, -1.32) for x, y in rrect(1.31, 1.25, .3, 3)], .028, 'gold', 6, 0, True)
            for s in sides():
                box(.95, .26, .1, (0, s*.38, -1.5), 'trim#5a2a22', b=.02); rod((s*.6, 0, -1.12), (s*.6, 0, -.04), .032, 'gold', seg=8)
            torus(.07, .022, (0, 0, 0), 'darksteel', axis='x', seg=14, seg2=6); rod((-.62, 0, -.03), (.62, 0, -.03), .04, 'darksteel', seg=8)
            m = 16
            loft([[(r*(1+.05*math.cos(j*math.pi))*math.cos(j*TAU/m), r*(1+.05*math.cos(j*math.pi))*math.sin(j*TAU/m), z) for j in range(m)] for r, z in ((.82, -.4), (.86, -.34), (.6, -.14), (.22, -.03), (.1, .1), (.04, .14))], c, soft=40); torus(.84, .024, (0, 0, -.39), 'gold', seg=24, seg2=6)
    # boarding deck, steps, railings, control box and sign
    planks(5.2, 3.0, .07, 10, (0, -5.7, .5), 'wood#8a6a4a')
    for x in (-2.4, 0, 2.4):
        [box(.14, .14, .5, (x, y, 0), 'wood#5a4030', b=.01) for y in (-6.9, -4.5)]
    box(5.2, .06, .3, (0, -7.18, .18), RD, b=.01)
    for i in range(3):
        box(1.8, .32, .06, (0, -7.3-i*.3, .38-i*.15), 'wood#8a6a4a', b=.01); [box(.06, .3, .4-i*.14, (s*.85, -7.3-i*.3, 0), RD) for s in sides()]
    for s in sides():
        rails([(s*1.0, -7.1, .56), (s*2.5, -7.1, .56), (s*2.5, -4.4, .56)], .028, 'gold', h=.95)
    box(.5, .4, 1.05, (2.0, -4.7, .57), NV, b=.03); box(.44, .3, .05, (2.0, -4.76, 1.62), 'darksteel', (22, 0, 0)); [ball(.035, (1.86+i*.14, -4.82, 1.69), 'glow'+LC[i]+'*1.2', seg=8, rows=6) for i in range(3)]
    for s in sides():
        box(.16, .16, 3.0, (s*2.3, -6.95, .57), RD, b=.015); ball(.16, (s*2.3, -6.95, 3.7), 'gold', seg=16, rows=10)
    P = np.vstack([[(-2.5, 0), (2.5, 0), (2.5, .5)], spline([(2.5, .5), (1.5, .62), (0, 1.0), (-1.5, .62), (-2.5, .5)], 4)[1:]]); extr(P, .14, (0, -6.95, 2.85), NV, b=.02); extr(P*.96+[0, .02], .04, (0, -7.03, 2.85), CR, b=.005); extr(P*.92+[0, .035], .04, (0, -7.045, 2.85), NV, b=.005)
    text('BIG WHEEL', .36, (0, -7.075, 2.99), YT, t=.03); bulbs([(x*1.0, -7.06, 2.85+np.interp(abs(x), [0, 1.5, 2.45], [.93, .57, .46])) for x in np.linspace(-2.4, 2.4, 19)], .04)


def horse(c, mane, sad, i):
    """Carousel jumper facing -Y, its pole through the origin."""
    P = [((0, .3, 1.0), None, (.165, .26, .19), 0), ((0, -.2, 1.02), None, (.15, .24, .18), 0), ((0, -.33, 1.12), (0, -.56, 1.42), .125, .075), ((0, -.58, 1.46), None, (.068, .1, .078), 0), ((0, -.62, 1.44), (0, -.83, 1.3), .058, .04), ((0, -.84, 1.285), None, (.043, .045, .04), 0)]
    for s in sides():
        up = .1 if s > 0 else 0
        P += [((s*.09, -.32, .98), (s*.1, -.58, .8+up), .075, .046), ((s*.1, -.58, .8+up), (s*.1, -.5, .57+up), .042, .03), ((s*.1, -.5, .57+up), (s*.1, -.56, .5+up), .032, .036),
              ((s*.09, .4, 1.0), (s*.1, .5, .74), .115, .055), ((s*.1, .5, .74), (s*.1, .7, .56), .048, .032), ((s*.1, .7, .56), (s*.1, .74, .47), .032, .037), ((s*.035, -.53, 1.52), (s*.045, -.54, 1.62), .022, .006)]
    sculpt(P, .028, 74, 'gloss'+c, tris=1250)
    for s in sides():
        ball(.014, (s*.056, -.64, 1.47), 'gloss#120c08', seg=6, rows=4)
        for y, z in ((-.565, .5+(.1 if s > 0 else 0)), (.745, .46)):
            cyl(.04, .035, (s*.1, y, z-.035), 'gold', seg=7, r2=.034, b=0)
        tube([(s*.062, -.7, 1.44), (s*.075, -.45, 1.33), (s*.09, -.2, 1.24)], .009, 'gold', 4, 2); ball(.02, (s*.06, -.72, 1.4), 'gold', seg=6, rows=4)
        # skirted saddle cloth, stirrup, breast strap roses
        sheet(lambda u, v: (s*(.03+.15*math.sin(v*1.5)), .02-.17+.34*u, 1.215-.3*v**1.5-.025*abs(math.sin(u*math.pi*3))*v), 9, 4, 'gloss'+sad, .012); rod((s*.17, -.02, 1.08), (s*.19, -.03, .86), .008, 'strap#4a2a1a', seg=5); torus(.035, .007, (s*.19, -.03, .83), 'gold', axis='y', seg=8, seg2=4); ball(.032, (s*.14, -.3, 1.02), 'gloss#e8506a', seg=7, rows=4)
    loft([[(x*w, y*.17+o, z) for x, y in circ(1, 10)] for z, w, o in ((1.17, .11, .0), (1.215, .13, .0), (1.235, .1, .0))], 'strap#6a2a1c'); torus(.09, .025, (0, .13, 1.24), 'strap#6a2a1c', axis='y', seg=9, seg2=5, arc_=180); torus(.06, .02, (0, -.14, 1.24), 'strap#6a2a1c', axis='y', seg=9, seg2=5, arc_=180)
    tube([(0, -.34, 1.17), (.1, -.36, 1.08), (.135, -.36, 1.0)], .016, 'gloss'+sad, 5, 2); tube([(0, -.34, 1.17), (-.1, -.36, 1.08), (-.135, -.36, 1.0)], .016, 'gloss'+sad, 5, 2)
    for j in range(7):
        t = j/6
        y, z = -.6+.36*t, 1.56-.37*t
        tube([(0, y, z), (.05, y+.05, z+.01), (.1, y+.08, z-.06), (.105, y+.13, z-.13-.02*(j % 2))], [.026, .034, .028, .004], 'gloss'+mane, 5, 2)
    for j in range(5):
        tube([(0, .52, 1.13), ((j-2)*.03, .66, 1.16), ((j-2)*.045, .78, .98), ((j-2)*.03, .74+.03*(j % 2), .7)], [.03, .04, .034, .004], 'gloss'+mane, 5, 2)


@asset('buildings', 'carousel-horses', FR, 'fairground merry go round ride')
def _():
    thrift(3.2, 26000)
    lathe([(0, 0), (3.35, 0), (3.4, .05), (3.4, .22), (3.3, .28), (3.3, .36), (0, .36)], m=RD, seg=40); torus(3.36, .03, (0, 0, .25), 'gold', seg=40, seg2=5); box(1.4, .5, .18, (0, -3.55, 0), 'wood#8a5a38', b=.02)
    for i in ring(32, 3.4):
        extr(circ(.07, 4, start=0, ry=.07), .02, (.0, 0, .14), 'gold', 'yz', b=.005)
    with node('platform', 0, 0, .37):
        for i in range(16):
            a = math.radians(i*22.5)
            P = np.vstack([arc(3.25, i*22.5+.3, i*22.5+22.2, 4), arc(.7, i*22.5+21.5, i*22.5+1, 2)]); extr(P, .05, (0, 0, 0), 'wood#a8743e' if i % 2 else 'wood#c0905a', 'xy', b=.006)
        # mirrored centre drum with painted panels
        lathe([(0, .05), (.95, .05), (.95, .2), (.86, .28), (.86, .36), (0, .36)], m=NV, seg=24)
        for i in range(8):
            with at(rot=(0, 0, i*45)):
                a, b = .8*math.tan(math.pi/8), .8
                box(2*a, .08, 2.05, (0, -b, .36), CR if i % 2 else RD, b=.01); extr(np.vstack([[(-.22, .1), (.22, .1)], arc(.22, 0, 180, 10, 0, 1.45)]), .03, (0, -b-.045, .36), 'gold', b=.006); extr(np.vstack([[(-.185, .135), (.185, .135)], arc(.185, 0, 180, 10, 0, 1.45)]), .02, (0, -b-.058, .36), 'chrome' if i % 2 else 'gloss#7ab8d8', b=.003)
                cyl(.045, 2.05, (a, -b, .36), 'gold', seg=10); bulbs([(0, -b-.07, 2.24)], .04)
        lathe([(.86, 2.4), (1.05, 2.52), (1.1, 2.62), (0, 2.62)], m=RD, seg=24); torus(1.06, .03, (0, 0, 2.55), 'gold', seg=32, seg2=6)
        # canopy: sweeps, gores, rounding boards with cresting
        for i in ring(16, 0):
            beam((.9, 0, 2.72), (3.2, 0, 2.98), .07, .09, CR); bulbs([(1.3+.45*k, 0, 2.68+.05*k) for k in range(4)], .03)
        stripedcone(3.32, 1.35, (0, 0, 3.12), 16, r2=.32, sag=.1, power=1.15, nv=7, nu=4, t=.02, seam='gold')
        for i in range(16):
            with at(rot=(0, 0, i*22.5+11.25)):
                w = 3.3*math.tan(math.pi/16)
                P = np.vstack([[(-w, 0), (-w*.5, -.1), (0, -.15), (w*.5, -.1), (w, 0), (w, .3)], spline([(w, .3), (w*.6, .33), (0, .5), (-w*.6, .33), (-w, .3)], 3)[1:]])[::1]
                extr(P, .06, (0, -3.3, 2.95), (RD, NV)[i % 2], b=0); extr(P*[.84, .78]+[0, .03], .02, (0, -3.336, 2.95), CR, b=0); extr(circ(.13, 14, 0, .15, ry=.12), .03, (0, -3.345, 2.95), ('gloss#7ab8d8', 'gloss#e8a0b0')[i % 2], b=0); torus(.135, .014, (0, -3.355, 3.1), 'gold', axis='y', seg=14, seg2=4)
                bulbs([(x*w, -3.345, 2.95+z) for x, z in ((-.8, .28), (-.42, .35), (0, .43), (.42, .35), (.8, .28))], .034); ball(.05, (w, -3.31, 3.3), 'gold', s=(1, 1, 1.6), seg=9, rows=7); ball(.035, (0, -3.3, 2.77), 'gold', seg=8, rows=6)
        lathe([(.34, 0), (.42, .06), (.3, .16), (.16, .24), (.24, .4), (.26, .52), (.14, .64), (.05, .78), (.08, .86), (.02, 1.0), (0, 1.02)], (0, 0, 4.4), 'gold', 22, sm=2)
        coats = (('#f1ebdf', '#c89a4a', '#c8302a'), ('#c58a4c', '#f1e6cc', '#27408a'), ('#5a3322', '#1c1410', '#3f9a5a'), ('#c4c8ce', '#5a5f68', '#8a4ab0'))
        for i in range(8):
            with at(rot=(0, 0, i*45+22.5)):
                with at(2.35, 0, (0, .3, .14, .36)[i % 4]):
                    horse(*coats[i % 4], i)
                h0 = (0, .3, .14, .36)[i % 4]
                lathe([(.028, .05), (.028, 2.95)], (2.35, 0, 0), 'gold', 10); tube([(2.35+.031*math.cos(t*38), .031*math.sin(t*38), .3+2.5*t) for t in np.linspace(0, 1, 26)], .009, 'gold', 3, 0); ball(.05, (2.35, 0, 1.27+h0), 'gold', seg=10, rows=7)


@asset('buildings', 'circus-tent-big-top', FR, 'fairground show marquee')
def _():
    thrift(2, 36000)
    n, ms = 24, ('canvas#c8302a', 'canvas#f3ead6')
    # roof gores sagging from two rings, wall in soft folds, valance
    stripedcone(7.1, 5.0, (0, 0, 3.4), n, ms, r2=.5, sag=.085, power=1.55, nv=16, nu=5, t=.03, seam='canvas#e8b83a')
    for k in range(n):
        a0, a1 = k*TAU/n, (k+1)*TAU/n
        if k in (17, 18):
            continue

        def w_(u, v, a0=a0, a1=a1):
            a = a0+(a1-a0)*u
            r = 6.75+(.05+.09*v)*math.sin(u*TAU*2)+.12*v
            return r*math.cos(a), r*math.sin(a), 3.45*(1-v)
        sheet(w_, 14, 5, ms[k % 2], .03, soft=75)
    for k in range(n):
        a = (k+.5)*TAU/n
        with at(rot=(0, 0, math.degrees(a)+90)):
            w = 7.1*math.tan(math.pi/n)
            scallops(3, w*2, .5, (0, -7.08, 3.42), ms=('canvas#e8b83a', RD.replace('body', 'canvas')), t=.03)
        a = k*TAU/n
        if k % 2 == 0 and k not in (18,):
            p, q = np.array([7.1*math.cos(a), 7.1*math.sin(a), 3.4]), np.array([9.0*math.cos(a), 9.0*math.sin(a), .1])
            rod(tuple(p), tuple(q), .022, 'canvas#cbb98a', seg=5); lathe([(0, -.1), (.04, 0), (.05, .32), (.07, .36), (0, .4)], tuple(q-[0, 0, .12]), 'wood#7a5636', 8, (math.sin(a)*-22, math.cos(a)*22, 0)); cyl(.07, 3.5, (7.0*math.cos(a), 7.0*math.sin(a), 0), CR, seg=10); ball(.12, (7.1*math.cos(a), 7.1*math.sin(a), 3.66), 'gold', seg=10, rows=7)
    lathe([(.62, 0), (.66, .1), (.5, .2), (.34, .34), (0, .36)], (0, 0, 8.32), 'canvas#e8b83a', 24); cyl(.11, 3.0, (0, 0, 8.3), CR, seg=14); ball(.2, (0, 0, 11.4), 'gold', seg=18, rows=11)
    sheet(lambda u, v: (.1+2.1*u, .2*math.sin(u*6.5)*(.3+u), 10.75+(.42-.42*u)*(2*v-1)+.05*math.sin(u*6)), 18, 5, 'canvas#2f6fb0', .02)
    for k in range(4):
        a = k*TAU/4+math.pi/4
        b = np.array([4.4*math.cos(a), 4.4*math.sin(a), 0])
        P = [(.0, 0, 9.9), *[(7.1*t*math.cos(a), 7.1*t*math.sin(a), 9.9-6.3*t-.55*math.sin(math.pi*t)) for t in (.2, .4, .6, .8)], (7.1*math.cos(a), 7.1*math.sin(a), 3.7)]
        tube(P, .012, 'trim', 4, 3)
        for i, p in enumerate(spline(P, 3)[1:-1]):
            with at(*p, rot=(0, 0, math.degrees(a))):
                extr([(-.13, 0), (.13, 0), (0, -.3)], .012, m='canvas'+LC[i % 6], b=0)
    # entrance: curtained portal, painted front, bulbs, barriers and drums
    with at(0, -7.35, 0):
        box(3.2, .1, 3.0, (0, .75, 0), 'canvas#2a1418', b=0)
        for s in sides():
            box(.5, .55, 3.58, (s*1.75, 0, .02), NV, b=.03); [box(.6, .65, .16, (s*1.75, 0, z), 'gold', b=.03) for z in (0, 3.5)]; extr(rrect(.3, 2.6, .1, 3, 0, 1.85), .04, (s*1.75, -.29, 0), RD, b=.01); bulbs([(s*1.75+q*.19, -.29, .75+i*.27) for q in sides() for i in range(9)], .034); ball(.27, (s*1.75, 0, 3.95), 'gold', seg=22, rows=13); cyl(.12, .1, (s*1.75, 0, 3.63), 'gold', seg=14)
            sheet(lambda u, v: (s*(1.5-(1.45*(1-.82*math.sin(min(1, v*1.45)*math.pi/2)**1.4)+.12)*u), -.02+.07*math.sin(u*26)+.1*v*(1-v), 3.05*(1-v)), 32, 10, 'canvas#a8202a', .03, soft=75); torus(.17, .035, (s*1.33, .02, .98), 'gold', seg=18, seg2=6)
        P = np.vstack([[(-2.35, 0), (2.35, 0), (2.35, .75)], spline([(2.35, .75), (1.7, .85), (1.15, 1.25), (0, 1.65), (-1.15, 1.25), (-1.7, .85), (-2.35, .75)], 5)[1:]])
        extr(P, .22, (0, -.08, 3.0), 'gold', b=.03); extr(P*[.965, .94]+[0, .035], .06, (0, -.19, 3.0), RD, b=.01); text('CIRCUS', .62, (0, -.225, 3.22), CT, t=.05, w=.1); extr(star(5, .24, .1), .05, (0, -.23, 4.25), 'gold', b=.012)
        bulbs([(x, -.23, 3.02+z) for x, z in [*zip(np.linspace(-2.2, 2.2, 17), [.06]*17)]], .04); bulbs([(x, -.23, 3.0+np.interp(abs(x), [0, .6, 1.15, 1.7, 2.3], [1.56, 1.44, 1.17, .79, .69])) for x in np.linspace(-2.2, 2.2, 19)], .04)
        scallops(9, 2.9, .34, (0, -.1, 3.02), ms=('canvas#e8b83a', 'canvas#c8302a'))
        for s in sides():
            for i in range(3):
                p = (s*1.35, -.75-i*.95)
                lathe([(.17, 0), (.18, .03), (.04, .08), (.03, .14), (.03, .85), (.05, .88), (.06, .95), (0, 1.0)], (*p, 0), 'gold', 14)
                if i:
                    tube([(p[0], p[1]+.95, .84), (p[0], p[1]+.48, .56), (p[0], p[1], .84)], .032, 'canvas#a8202a', 7, 5)
        with at(2.9, -.8, 0):
            for z, r, c in ((0, .5, RD), (.55, .36, NV)):
                lathe([(0, 0), (r, 0), (r*.8, .52), (0, .52)], (0, 0, z), c, 28); torus(r*.99, .03, (0, 0, z+.03), 'gold', seg=28, seg2=6); torus(r*.81, .03, (0, 0, z+.51), 'gold', seg=28, seg2=6)
                for i in ring(5, r*.905, 20):
                    extr(star(5, r*.25, r*.1), .03, (0, 0, .25+z), CR, 'yz', b=.005, rot=(0, -12, 0))
            ball(.24, (0, 0, 1.31), 'gloss#f0c030', seg=20, rows=13); torus(.24, .02, (0, 0, 1.31), RD, seg=24, seg2=6)


@asset('buildings', 'roller-coaster-loop', FR, 'fairground amusement ride track')
def _():
    thrift(2.4, 38000)
    P = [(-9, 0, 1.0), (-6.5, 0, 1.0), (-3, .1, 1.0)]+[(3.3*math.sin(t)*(1-.12*(1-math.cos(t))), .1+1.6*t/TAU, 5.0-4.0*math.cos(t)) for t in np.linspace(.0, TAU, 20)][1:-1]+[(3, 1.75, 1.0), (6.5, 1.8, 1.0), (9, 1.8, 1.0)]
    Q = spline(P, 6)
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    Q = np.c_[tuple(np.interp(np.linspace(0, l[-1], 150), l, Q[:, j]) for j in range(3))]
    T = np.gradient(Q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]
    B = np.tile([0, 1., 0], (len(Q), 1)); B -= T*(B*T).sum(1)[:, None]; B /= np.linalg.norm(B, axis=1)[:, None]
    N = np.cross(T, B); N *= -1 if N[0][2] > 0 else 1
    rl = 'body#d8362a'
    # two running rails, a pair of spine tubes, ties and lattice
    for s in sides():
        tube(Q+B*s*.5, .062, 'body#f2efe6', 9, 0); tube(Q+N*.42+B*s*.2, .075, rl, 9, 0)
    for i in range(0, len(Q)-1, 2):
        p, b, m, j = Q[i], B[i], N[i], min(i+2, len(Q)-1)
        for s in sides():
            rod(tuple(p+b*s*.5), tuple(p+m*.42+b*s*.2), .032, rl, seg=6); rod(tuple(p+m*.42+b*s*.2), tuple(Q[j]+B[j]*s*.5), .022, rl, seg=5)
            box(.14, .05, .12, tuple(p+b*s*.44), 'darksteel') if i % 8 == 0 else None
        rod(tuple(p-b*.5+m*.02), tuple(p+b*.5+m*.02), .036, rl, seg=6)
    for i in range(3, len(Q)-3, 5):
        bulbs([Q[i]+B[i]*s*.62 for s in sides()], .05)
    # supports: footed columns, two raked pylons with bracing for the loop
    def foot(x, y, r=.13):
        box(r*5, r*5, .16, (x, y, 0), 'concrete#9a978e', b=.02); cyl(r*1.9, .05, (x, y, .16), 'gunmetal', seg=16, b=0); bolts([(x+a*r*1.4, y+b*r*1.4, .21) for a in sides() for b in sides()], .03, 'darksteel', (0, 0, 1), False)
    for x in (-8.6, -6.4, -4.3, 4.3, 6.4, 8.6):
        y = 0 if x < 0 else 1.77
        foot(x, y); cyl(.12, .42, (x, y, .16), CR, seg=14); beam((x, y-.32, .56), (x, y+.32, .56), .16, .1, CR)
    for s in sides():
        k = min(range(len(Q)), key=lambda i: abs(Q[i][2]-5.3)+(0 if (Q[i][0] > 0) == (s > 0) else 9))
        top = Q[k]+N[k]*.42
        for dy in (-1.1, 1.1):
            foot(s*5.0, top[1]+dy, .15); rod((s*5.0, top[1]+dy, .2), tuple(top+[0, dy*.13, 0]), .12, CR, seg=12); rod((s*5.0, top[1]+dy, .2), (s*1.35, .9+dy*.2, 8.95), .1, CR, seg=12)
        for z in (1.6, 3.2):
            f = (z-.2)/(top[2]-.2); w = 1.1*(1-f)+.14*f; x = s*5+(top[0]-s*5)*f; rod((x, top[1]-w, z), (x, top[1]+w, z), .05, CR, seg=8)
        rod((s*5, top[1]-1.1, .2), (s*4.65, top[1]+.75, 1.9), .04, CR, seg=7)
    rod((-1.35, .9, 8.95), (1.35, .9, 8.95), .11, CR, seg=12)
    # sign at the top of the loop
    # the train
    for k in range(3):
        i = 7+k*7
        p, t = Q[i], T[i]
        with node(f'car_{k+1}', *p, (0, -math.degrees(math.asin(t[2])), 0)):
            c = 'gloss'+('#d8362a', '#2f7fd0', '#2f7fd0')[k]
            loft([[(x, y*w, z0+z*h) for y, z in ((-.46, .1), (-.46, .62), (-.38, .95), (-.3, 1), (.3, 1), (.38, .95), (.46, .62), (.46, .1), (.36, 0), (-.36, 0))] for x, w, z0, h in ((-.78, .88, .12, .62), (-.7, 1, .1, .72), (-.1, 1.02, .1, .56), (.45, 1, .1, .6), (.78, .8 if k == 2 else .95, .12, .5), (.98 if k == 2 else .84, .5 if k == 2 else .9, .16, .3 if k == 2 else .46))], c, sm=0, soft=40)
            for s in sides():
                extr([(-.72, .34), (.3, .3), (.75, .4), (.3, .37), (-.72, .46)], .02, (0, s*.475, 0), 'gold', b=.004)
                seat((-.12, s*.21, .56), .36, 'rubber#2a2b30', (0, 0, 90), .6)
                tube([(.28, s*.09, .66), (.12, s*.09, .92), (.12, s*.33, .92), (.28, s*.33, .66)], .022, YL, 8, 3)
                for x in (-.5, .5):
                    cyl(.095, .07, (x, s*.5, .1), 'trim', axis='y', seg=14); cyl(.05, .09, (x, s*.5, .1), 'steel', axis='y', seg=12); cyl(.055, .06, (x, s*.6, -.02), 'trim', seg=10); cyl(.055, .06, (x, s*.5, -.13), 'trim', axis='y', seg=10); box(.12, .1, .2, (x, s*.58, -.08), 'gunmetal')
            box(1.3, .62, .1, (0, 0, .02), 'gunmetal', b=.01)
            if k < 2:
                rod((.8, 0, .1), (1.28, 0, .1), .03, 'darksteel', seg=8)
            else:
                for s in sides():
                    ball(.07, (.82, s*.28, .4), 'glow#fff2d0*1.2', seg=12, rows=8)
                extr(star(5, .11, .045), .02, (.985, 0, .32), 'gold', 'yz', b=.004)
    # start platform with rails
    with at(-6.9, -1.35, 0):
        planks(4.0, 1.5, .07, 6, (0, 0, .95), 'wood#8a6a4a'); [box(.14, .14, .95, (x, y, 0), CR, b=.012) for x in (-1.85, 0, 1.85) for y in (-.62, .62)]; [beam((x-1.85, -.62, .1), (x, -.62, .9), .06, .06, CR, (0, 1, 0)) for x in (0, 1.85)]; rails([(-1.95, .68, 1.02), (-1.95, -.7, 1.02), (.9, -.7, 1.02)], .026, rl, h=.95)
        for i in range(5):
            box(.9, .27, .05, (1.45, -.88-i*.24, .8-i*.18), 'wood#8a6a4a', b=.008); [box(.05, .26, .1, (1.45+q*.45, -.88-i*.24, .74-i*.18), CR) for q in sides()]


@asset('buildings', 'bumper-car', FR+' vehicular-combat car-soccer', 'fairground dodgem ride')
def _():
    c, st = 'carpaint#1f62c8', 'chrome'
    n = 40
    E = lambda k, e=2.6: [(.62*k*np.sign(math.cos(a))*abs(math.cos(a))**(2/e), .96*k*np.sign(math.sin(a))*abs(math.sin(a))**(2/e)) for a in np.arange(n)*TAU/n]  # noqa: E731

    def shell(k, z, lift=0., nose=0.):
        return [(x, y, z+lift*max(0, -y)**2+nose*max(0, y)) for x, y in E(k)]
    # body: lower pan, waist, bonnet rising to the cowl, cockpit well
    loft([shell(.86, .1), shell(.98, .16), shell(1.0, .3), shell(.97, .42), shell(.9, .53, .03), shell(.8, .6, .05), shell(.72, .625, .04)], c, soft=75, caps=False); loft([shell(.86, .1), shell(.5, .098)], 'trim', caps=True)
    extr(np.array(E(.725)), .03, (0, 0, .598), c, 'xy', b=.004, holes=[np.array([(x*.9, y*.62+.17) for x, y in E(.72)])])
    loft([[(x*.92*k, y*.64*k+.17, z) for x, y in E(.72)][::-1] for z, k in ((.63, 1.0), (.3, .94))], 'trim#26272b', soft=50, caps=False); extr(np.array([(x*.87, y*.6+.17) for x, y in E(.72)]), .03, (0, 0, .28), 'rubber', 'xy', b=0)
    tube([(x*.905, y*.63+.17, .636) for x, y in E(.72)], .022, 'rubber#7a1c1c', 10, 0, True)
    # rubber bumper with ribs and a chrome band
    tube([(x, y, .24) for x, y in E(1.07)], .085, 'rubber', 14, 0, True)
    for q in (-.05, 0, .05):
        tube([(x, y, .24+q) for x, y in E(1.075+.082*math.cos(q*9))], .011, 'rubber#2a2a2c', 6, 0, True)
    tube([(x, y, .36) for x, y in E(1.012)], .016, st, 8, 0, True)
    # seat, roll bar, wheel, pedals
    for s in sides():
        with at(s*.2, .3, .36):
            box(.38, .42, .14, (0, 0, 0), 'leather~.6#eadfc4', b=.05)
            for i in range(4):
                box(.075, .4, .035, (-.12+i*.08, 0, .125), 'leather~.6#eadfc4', b=.016)
            with at(0, .21, .08, (-14, 0, 0)):
                box(.38, .1, .46, m='leather~.6#eadfc4', b=.045); [box(.075, .035, .38, (-.12+i*.08, -.06, .03), 'leather~.6#eadfc4', b=.016) for i in range(4)]
    tube([(-.3, .56, .5), (-.3, .62, .84), (-.18, .64, .95), (.18, .64, .95), (.3, .62, .84), (.3, .56, .5)], .024, st, 10, 5)
    steering((0, -.17, .84), .15, -42, .42); lathe([(.07, 0), (.05, .05), (.03, .07), (0, .07)], (0, -.36, .6), st, 18); [box(.07, .03, .1, (s*.12, -.24, .34), st, (-30, 0, 0), b=.008) for s in sides()]
    # headlamps, badge, side flashes, number roundel, tail lamps
    for s in sides():
        with at(s*.3, -.74, .56, (0, 0, s*10)):
            lathe([(0, .16), (.045, .14), (.08, .06), (.092, 0), (.088, -.016), (.076, -.012), (.074, .01)], (0, 0, 0), st, 26, (-90, 0, 0)); lathe([(0, -.028), (.045, -.02), (.076, .0), (0, .0)], (0, 0, 0), 'glow#fff4d6*1.1', 24, (-90, 0, 0))
        def flash(u, v):
            y = -.74+1.42*u
            z = .47-.07*u+(v-.5)*.12*math.sin(math.pi*u**.75)**.8
            K = np.interp(z, [.3, .42, .53, .6], [1, .97, .9, .8])
            return s*(.62*K*max(0, 1-(abs(y)/(.96*K))**2.6)**(1/2.6)+.004), y, z
        sheet(flash, 26, 3, YL, .006)
        extr(circ(.13, 24), .014, (s*.612, .28, .44), CR, 'yz', b=.003); text('7', .15, (s*.622, .28, .365), 'trim', (0, 0, s*90), t=.008)
        ball(.04, (s*.32, .885, .46), 'glow#ff3020*1.2', s=(1, .6, 1), seg=12, rows=8); pipe(.05, .038, .03, (s*.32, .885, .46), st, 16, axis='y')
    extr(star(5, .13, .055), .02, (0, -.52, .652), YL, 'xy', b=.006); extr(circ(.17, 28), .012, (0, -.52, .643), CR, 'xy', b=.003)
    for i in range(5):
        extr(rrect(.018, .1, .008, 2, -.08+i*.04, .5), .012, (0, -.905, 0), st, b=.002)
    # collector pole with its spring shoe and a pennant
    cyl(.05, .06, (0, .72, .58), st, seg=16); tube([(0, .72, .62), (0, .73, 1.6), (0, .8, 2.45)], .017, 'steel', 9, 6)
    tube([(.03*math.cos(t*50), .728+.03*math.sin(t*50), .66+.2*t) for t in np.linspace(0, 1, 70)], .006, 'steel', 5, 0); extr(spline([(-.2, .03), (-.1, 0), (.1, 0), (.2, .03), (.1, .02), (-.1, .02)], 3, True), .09, (0, .82, 2.46), 'copper', 'yz', b=.004); sheet(lambda u, v: (.02+.3*u, .735+.03*math.sin(u*7), 1.62+(.1-.1*u)*(2*v-1)), 10, 3, 'trim#d8362a', .005)


@asset('buildings', 'ticket-booth-striped', FR, 'fairground kiosk')
def _():
    thrift(1.5, 34000)
    box(2.0, 2.0, .1, m='wood#5a4030', b=.02); box(1.86, 1.86, .08, (0, 0, .1), 'wood#7a5a3a', b=.015)
    for k in range(4):
        with at(rot=(0, 0, k*90)):
            for i in range(9):
                box(.176, .05, .98, (-.704+i*.176, -.8, .18), RD if i % 2 else CR, b=.008, tint=np.ones(3)*rand(.93, 1))
            box(1.66, .09, .12, (0, -.8, .18), NV, b=.012); box(1.66, .08, .07, (0, -.8, 1.1), NV, b=.012); box(1.66, .012, .02, (0, -.848, .26), 'gold', b=0)
            box(1.72, .1, .12, (0, -.8, 2.25), NV, b=.015)
            if k == 2:
                for i in range(9):
                    box(.176, .04, 1.08, (-.704+i*.176, -.78, 1.17), RD if i % 2 else CR, b=.006)
                continue
            # serving windows with brass grille and roller blind
            for s in sides():
                box(.07, .07, 1.08, (s*.72, -.8, 1.17), CR, b=.01)
            box(1.38, .012, .78, (0, -.79, 1.47), 'glass', b=0); box(1.4, .05, .04, (0, -.8, 1.44), CR, b=.006); box(1.4, .06, .16, (0, -.81, 2.09), 'canvas#e8b83a', b=.03)
            if k == 0:
                for i in range(11):
                    rod((-.3+i*.06, -.81, 1.19), (-.3+i*.06, -.81, 1.44), .007, 'gold', seg=6)
    for x in sides():
        for y in sides():
            box(.13, .13, 2.2, (x*.83, y*.83, .1), NV, b=.018); [box(.17, .17, .05, (x*.83, y*.83, z), 'gold', b=.012) for z in (.16, 1.14, 2.27)]; extr(rrect(.05, .7, .02, 2, 0, .65), .008, (x*.83, y*.83-.068, 0), 'gold', b=.002)
    box(1.75, .42, .06, (0, -.94, 1.17), 'wood#8a5a38', b=.018); [extr([(-.3, 0), (-.3, -.03), (-.05, -.24), (0, -.26), (0, 0)], .05, (s*.62, -.83, 1.17), 'gold', 'yz', b=.008) for s in sides()]
    # counter: ticket roll dispenser, till, bell, change dish; clerk's stool and lamp within
    with at(.38, -.62, 1.17):
        box(.36, .3, .13, m='trim#7a2a22', b=.02); hull([(x*.18, y, z) for x in sides() for y, z in ((-.12, .13), (.14, .13), (.1, .36), (-.02, .36))], 'trim#7a2a22'); [cyl(.016, .014, (-.105+i*.07, -.1+j*.04, .145+j*.055), CR, seg=9, rot=(58, 0, 0)) for i in range(4) for j in range(3)]; box(.2, .02, .09, (0, .03, .37), 'glow#ffe2a0*.8', b=.004); rod((.18, .05, .1), (.26, .03, .24), .01, 'gold'); ball(.02, (.26, .03, .25), 'trim', seg=9, rows=6)
    with at(-.38, -.95, 1.23):
        for z, c in ((0, '#f0c030'), (.062, '#e87aa0')):
            lathe([(.02, 0), (.09, 0), (.09, .055), (.02, .055)], (0, 0, z), 'trim'+c, 24); [torus(r, .002, (0, 0, z+.056), 'trim'+c, seg=22, seg2=4) for r in (.04, .06, .08)]
        sheet(lambda u, v: (-.075+.05*v, -.02-.22*u, .058*(1-u)**2+.006+.01*math.sin(u*8)), 14, 1, 'trim#f0c030', .002)
    lathe([(0, .055), (.02, .054), (.055, .02), (.06, 0), (.065, 0), (.065, -.012), (0, -.012)], (0, -1.02, 1.245), 'gold', 22); ball(.008, (0, -1.02, 1.304), 'gold', seg=8, rows=5); lathe([(0, .004), (.07, .006), (.09, .022), (.095, .02), (.075, 0), (0, 0)], (.36, -1.02, 1.231), 'gold', 22); [cyl(.02, .004, (.34+.03*i, -1.02+.02*(i % 2), 1.238+.003*i), 'steel', seg=14) for i in range(3)]
    cyl(.2, .05, (0, .1, .85), 'trim#7a2a22', seg=20); cyl(.03, .7, (0, .1, .18), 'steel', seg=12); lathe([(.02, .12), (.16, .0), (.15, -.005), (0, .09)], (0, 0, 2.05), 'gold', 20); ball(.045, (0, 0, 2.05), 'glow#ffe2a0*1.6', seg=12, rows=8)
    # canopy
    stripedcone(1.5, 1.0, (0, 0, 2.46), 16, r2=.05, sag=.1, power=1.15, nv=8, nu=4, t=.014, seam='canvas#e8b83a'); torus(1.48, .022, (0, 0, 2.45), 'gold', seg=48, seg2=7)
    for i in range(16):
        with at(rot=(0, 0, i*22.5+11.25)):
            scallops(1, 2*1.49*math.tan(math.pi/16), .27, (0, -1.47, 2.45), ms=('canvas#f3ead6' if i % 2 else 'canvas#c8302a',), t=.014)
    lathe([(.07, 0), (.1, .04), (.06, .1), (.1, .2), (.05, .3), (.015, .42), (0, .44)], (0, 0, 3.4), 'gold', 18, sm=2)
    P = np.vstack([[(-.85, 0), (.85, 0), (.85, .3)], spline([(.85, .3), (.5, .34), (0, .52), (-.5, .34), (-.85, .3)], 4)[1:]])
    with at(0, -1.52, 2.2):
        extr(P, .06, m='gold', b=.012); extr(P*[.965, .92]+[0, .018], .03, (0, -.025, 0), NV, b=.004); text('TICKETS', .2, (0, -.044, .09), CT, t=.018, w=.034); bulbs([(x, -.045, np.interp(abs(x), [0, .5, .82], [.485, .31, .27])) for x in np.linspace(-.8, .8, 13)]+[(x, -.045, .025) for x in np.linspace(-.8, .8, 13)], .016); [rod((s*.7, .03, .2), (s*.7, .7, .1), .014, 'gold') for s in sides()]
    with at(1.28, -1.1, 0, (0, 0, -14)):
        [beam((q*.24, .16, 0), (q*.24, 0, 1.0), .035, .035, 'wood#7a5a3a', (0, 1, 0)) or beam((q*.24, -.16, 0), (q*.24, 0, 1.0), .035, .035, 'wood#7a5a3a', (0, 1, 0)) for q in sides()]; beam((0, -.15, .12), (0, -.012, .98), .46, .02, 'trim#22302a', (0, -1, .2))
        for i, t in enumerate(('RIDES', 'ADULT 3', 'CHILD 1')):
            text(t, .07 if i else .085, (0, -.055-.011*(2-i)*2.5, .74-i*.16), 'white' if i else YL, (-9, 0, 0), t=.004)


@asset('buildings', 'high-striker-hammer', FR, 'fairground strength game bell')
def _():
    thrift(1.4, 32000)
    box(1.3, 1.5, .1, (0, -.2, 0), 'wood#5a4030', b=.02); box(1.16, 1.36, .12, (0, -.2, .1), NV, b=.025)
    [bulbs([(s*.54, -.8+i*.2, .235) for i in range(7)], .022) for s in sides()]
    # strike pad on its lever
    cyl(.21, .05, (0, -.52, .22), 'gold', seg=30); cyl(.18, .09, (0, -.52, .27), 'rubber', seg=30, b=.02); [torus(r, .008, (0, -.52, .36), 'rubber#3a3a3c', seg=26, seg2=6) for r in (.06, .11, .155)]; box(.09, .5, .05, (0, -.2, .23), 'steel', b=.01)
    # tower: tapering cabinet with a slotted scale
    loft([[(x*w, y, z) for x, y in ((-1, .1), (1, .1), (1, .32), (-1, .32))] for z, w in ((.22, .34), (.6, .3), (4.1, .25))], RD, soft=5)
    loft([[(x*w, y, z) for x, y in ((-1, .078), (1, .078), (1, .12), (-1, .12))] for z, w in ((.42, .275), (4.05, .215))], CR, soft=5)
    for s in sides():
        tube([(s*.345, .09, .24), (s*.305, .09, .6), (s*.252, .09, 4.1)], .02, 'gold', 8, 4); bulbs([(s*(.3-.0126*i), .07, .75+i*.27) for i in range(13)], .024)
    box(.075, .02, 3.55, (0, .072, .5), 'trim', b=0); [box(.012, .025, 3.55, (q*.044, .07, .5), 'steel', b=.003) for q in sides()]
    L = ('WEAK', 'TRY', 'FAIR', 'GOOD', 'STRONG', 'MIGHTY', 'HERO')
    for i, t in enumerate(L):
        z, c = .72+i*.45, LC[(3, 3, 1, 1, 0, 4, 5)[i]]
        for s in sides():
            box(.13, .01, .36, (s*.13, .073, z), 'trim'+c, b=.003); box(.1, .012, .012, (s*.13, .068, z+.36), 'trim', b=0); [box(.05, .012, .008, (s*.165, .068, z+.09*j), 'trim', b=0) for j in range(1, 4)]
        text(t, .036, (-.128, .067, z+.21), CT, t=.006, w=.0075); text(str(i*100+100), .045, (.128, .067, z+.2), CT, t=.006, w=.009)
    with node('puck', 0, .055, 1.7):
        box(.112, .05, .15, m='gold', b=.014); hull([(-.03, -.02, .15), (.03, -.02, .15), (-.03, .02, .15), (.03, .02, .15), (0, 0, .2)], 'gold')
    # sunburst, bell and lettering
    with at(0, .18, 4.55):
        for i in range(24):
            a = i*15
            extr([(math.cos(math.radians(a+q))*r, math.sin(math.radians(a+q))*r) for q, r in ((-5.5, .5), (0, .82 if i % 2 else .7), (5.5, .5))], .04, m='gold' if i % 2 else YL, b=.008)
        extr(circ(.56, 40), .14, m=RD, b=.025); torus(.52, .024, (0, -.075, 0), 'gold', axis='y', seg=44, seg2=8); extr(circ(.35, 32), .03, (0, -.075, 0), NV, b=.006); bulbs([(.435*math.cos(a), -.085, .435*math.sin(a)) for a in np.arange(18)*TAU/18], .026)
        lathe([(0, .17), (.03, .165), (.07, .14), (.095, .06), (.115, 0), (.155, -.05), (.15, -.06), (.1, -.02), (0, .1)], (0, -.19, -.0), 'gold', 32, sm=2); ball(.028, (0, -.19, -.05), 'darksteel', seg=14, rows=9); tube([(0, -.09, .22), (0, -.19, .23), (0, -.19, .16)], .014, 'darksteel', 8, 3)
    extr(rrect(.95, .19, .04, 3, 0, .16), .02, (0, -.885, 0), RD, b=.004); text('TEST YOUR STRENGTH', .062, (0, -.898, .13), CT, t=.006, w=.011)
    for s in sides():
        beam((s*.5, .42, .2), (s*.26, .3, 2.4), .06, .06, NV, (0, 1, 0))
    # mallet leaning on the stand, a prize bear on the step
    with at(.72, -.62, .02, (-7, -14, 0)):
        lathe([(.018, .1), (.021, .5), (.019, .95), (.024, 1.12), (.022, 1.16), (0, 1.165)], m='wood#a87a48', seg=14); lathe([(0, -.19), (.09, -.19), (.105, -.17), (.112, -.1), (.115, 0), (.112, .1), (.105, .17), (.09, .19), (0, .19)], (0, 0, .13), 'wood#7a5230', 26, axis='x'); [pipe(.12, .108, .03, (s*.13, 0, .13), 'steel', 26, axis='x') for s in sides()]; [torus(.0225, .004, (0, 0, .78+i*.022), 'trim#7a2a22', seg=14, seg2=5) for i in range(9)]
    c1, c2 = '#b8783e', '#e8c890'
    B = [((0, 0, .12), None, (.1, .085, .12), 0, c1), ((0, -.045, .115), None, (.066, .055, .08), 0, c2), ((0, -.01, .3), None, (.088, .08, .08), 0, c1), ((0, -.078, .28), None, (.042, .035, .034), 0, c2)]+[q for s in sides() for q in (((s*.072, .01, .37), None, (.032, .018, .032), 0, c1), ((s*.09, -.02, .19), (s*.135, -.08, .13), .034, .032, c1), ((s*.06, -.04, .04), (s*.085, -.16, .04), .042, .04, c1), ((s*.087, -.198, .045), None, (.03, .012, .034), 0, c2))]
    with at(-.36, -.62, .22, (0, 0, -18)):
        sculpt(B, .012, 90, 'pelt#ffffff', tris=2600); [ball(.0095, (s*.032, -.083, .325), 'gloss#120c08', seg=9, rows=7) for s in sides()]; ball(.014, (0, -.112, .295), 'gloss#120c08', s=(1.2, .8, .8), seg=10, rows=7); [extr([(0, 0), (s*.055, .026), (s*.055, -.026)][::s], .012, (0, -.075, .215), 'trim#c8302a', b=.003) for s in sides()]; ball(.012, (0, -.08, .215), 'trim#c8302a', seg=8, rows=6)


@asset('buildings', 'popcorn-cart', FR+' cooking-and-time-management', 'fairground food stall snack')
def _():
    thrift(1.8, 36000)
    r = 'carpaint#b3201f'
    # cabinet with framed panels
    box(.98, .66, .08, (0, 0, .4), 'gold', b=.012); box(.94, .62, .56, (0, 0, .46), r, b=.02); box(1.02, .7, .05, (0, 0, 1.0), 'gold', b=.012)
    for k in range(4):
        w, d = (.94, .31) if k % 2 == 0 else (.62, .47)
        with at(rot=(0, 0, k*90)):
            P = rrect(w-.12, .42, .06, 5, 0, .74); tube([(x, -d-.004, z) for x, z in P], .009, 'gold', 7, 0, True); [ball(.013, (x*(w/2-.03), -d, z), 'gold', seg=9, rows=6) for x in sides() for z in (.5, .98)]
    text('POPCORN', .14, (0, -.322, .7), YT, t=.012, w=.026); [extr(star(5, .035, .015), .01, (x, -.318, .6), 'gold', b=.002) for x in (-.3, -.15, 0, .15, .3)]
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.56, .08, .4):
            pipe(.4, .372, .035, m='rubber', seg=44, axis='x'); pipe(.374, .345, .045, m=r, seg=44, axis='x'); lathe([(0, -.06), (.03, -.06), (.055, -.03), (.055, .03), (.03, .06), (.02, .08), (0, .085)][::1], m='gold', seg=20, axis='x' if s > 0 else 'x')
            for i in ring(12, 0, 0, 'x'):
                lathe([(.011, .04), (.008, .1), (.011, .2), (.007, .3), (.011, .35)], m=r, seg=8)
            torus(.15, .006, m='gold', axis='x', seg=30, seg2=6)
        rod((s*.3, -.2, .02), (s*.3, -.2, .42), .024, 'gold', seg=12); lathe([(.045, 0), (.045, .015), (.024, .04)], (s*.3, -.2, 0), 'gold', 14)
        tube([(s*.4, .3, .95), (s*.4, .55, .97), (s*.4, .78, 1.03), (s*.4, .86, 1.12)], .018, 'gold', 9, 5)
    cyl(.022, 1.2, (0, .08, .4), 'steel', axis='x', seg=12); rod((-.42, .86, 1.12), (.42, .86, 1.12), .024, 'wood#7a4a2a', seg=12); [ball(.03, (s*.43, .86, 1.12), 'gold', seg=12, rows=8) for s in sides()]
    # glass case
    for x in sides():
        for y in sides():
            lathe([(.024, 0), (.018, .03), (.018, .36), (.026, .39), (.018, .42), (.018, .78), (.026, .82), (0, .82)], (x*.44, y*.28, 1.05), 'gold', 12)
        box(.006, .53, .78, (x*.44, 0, 1.06), 'glass', b=0)
    for y in sides():
        box(.85, .006, .78, (0, y*.28, 1.06), 'glass', b=0)
    box(.86, .54, .02, (0, 0, 1.05), 'steel', b=0); torus(.022, .005, (0, .3, 1.42), 'gold', axis='y', seg=14, seg2=5)
    # heap of popcorn: each piece a burst of small lobes
    c = [((.38*math.cos(a)*r_, .22*math.sin(a)*r_), r_) for a, r_ in ((i*2.39996, math.sqrt((i+.5)/170)) for i in range(170))]
    ball(1, (0, 0, 1.07), 'wax#f0e2b4', s=(.36, .212, .24), seg=18, rows=9, lo=0)
    VV, FF, CC = [], [], []
    b0, f0 = ico(0)
    for (x, y), q in c:
        z = 1.08+.28*(1-q**1.7)+rand(-.01, .02)
        R = rotm((rand(0, 360), rand(0, 360), 0))
        for j in range(3):
            o = R @ np.array([math.cos(j*2.1)*.017, math.sin(j*2.1)*.017, .008*(j % 2)])
            k = sum(map(len, VV)); VV.append(b0*rand(.019, .027)*[1, 1, .9]+o+[x*.98, y*1.05, z]); FF.append(f0+k); t = lin('#fff6dc') if rand() > .22 else lin('#f0cc70'); CC.append(np.tile(t, (len(b0), 1)))
    emit(np.vstack(VV), np.vstack(FF), 'food#ffffff', soft=70, tint=np.vstack(CC))
    # hanging kettle, scoop, paper boxes, lamp
    with at(.12, .02, 1.56):
        lathe([(0, 0), (.09, .0), (.12, .03), (.12, .15), (.127, .16), (.115, .165), (0, .165)], m='steel', seg=28); lathe([(.115, .166), (.09, .185), (.02, .195), (0, .21)], m='steel', seg=26); ball(.012, (0, 0, .215), 'trim', seg=10, rows=7); [rod((s*.125, 0, .1), (s*.125, 0, .28), .007, 'gold') for s in sides()]; rod((-.3, 0, .28), (.2, 0, .28), .01, 'gold'); tube([(-.12, 0, .1), (-.2, -.02, .12), (-.22, -.06, .16)], .008, 'trim', 7, 3)
        for i in range(9):
            blob(.02, (.09+.03*(i % 3), -.1-.015*i, .13-.045*i), 'food#fff2d0', n=.3, freq=4, sub=1)
    ball(.035, (-.2, 0, 1.76), 'glow#ffe2a0*1.6', seg=12, rows=8)
    box(.92, .2, .03, (0, -.44, 1.0), 'wood#7a4a2a', b=.008); [extr([(0, 0), (-.14, 0), (-.14, -.015), (0, -.12)], .025, (s*.36, -.345, .996), 'gold', 'yz', b=.004) for s in sides()]
    for i, x in enumerate((-.34, -.2, .22, .36)):
        with at(x, -.44, 1.03, (0, 0, (8, -12, 5, -6)[i])):
            for j in range(4):
                with at(rot=(0, 0, j*90)):
                    for q in range(5):
                        a0, a1 = -.5+q/5+.012*(q % 2), -.5+(q+1)/5-.012*(q % 2)
                        extr([(a0*.075, 0), (a1*.075, 0), (a1*.1, .14+(.012 if q % 2 else 0)), (a0*.1, .14+(.012 if q % 2 else 0))], .003, (0, -.0375, 0), CR if q % 2 else RD, b=0, rot=(5.1, 0, 0))
            for j in range(9):
                blob(.021, ((j % 3-1)*.026, (j//3-1)*.026, .145+rand(0, .02)), 'food#fff2d0', n=.25, freq=4, sub=0)
    # striped barrel awning with lights
    for s in sides():
        for i in range(12):
            x0 = -.6+i*.1
            sheet(lambda u, v: (x0+.1*u, s*(.02+.44*math.sin(v*math.pi/2)), 2.02+.24*math.cos(v*math.pi/2)-.02*math.sin(math.pi*u)), 2, 7, 'canvas#c8302a' if i % 2 else 'canvas#f3ead6', .01, soft=75)
        scallops(12, 1.2, .1, (0, s*.462, 2.02), (0, 0, 0 if s < 0 else 180), ms=('canvas#f3ead6', 'canvas#c8302a'), t=.008); extr(np.vstack([arc(.46, 0, 180, 14, 0, 0)*[1, .53]]), .02, (s*.595, 0, 2.02), r, 'yz', b=.004); tube([(s*.605, .46*math.cos(a), 2.02+.245*math.sin(a)) for a in np.linspace(0, math.pi, 14)], .01, 'gold', 6, 0)
        bulbs([(-.55+i*.1, s*.475, 2.03) for i in range(12)], .013)
    box(1.0, .64, .04, (0, 0, 1.86), 'gold', b=.01); box(1.18, .86, .14, (0, 0, 1.89), r, b=.015); lathe([(.02, 0), (.05, .02), (.02, .06), (.04, .1), (0, .17)], (0, 0, 2.27), 'gold', 14)


@asset('buildings', 'shooting-gallery-ducks', FR+' rail-shooter', 'fairground game stall')
def _():
    thrift(2, 36000)
    # stall: boarded counter, side walls, painted sky
    for i in range(16):
        box(.206, .06, .98, (-1.545+i*.206, -1.24, .06), RD if i % 2 else CR, b=.008)
    box(3.4, .62, .06, (0, -1.02, 1.05), 'wood#7a4a2a', b=.02); box(3.34, .08, .1, (0, -1.25, .0), NV, b=.012); box(3.34, .02, .05, (0, -1.285, 1.0), 'gold', b=.006); box(3.4, 2.5, .05, m='wood#6a4a34', b=0)
    for s in sides():
        for i in range(8):
            box(.05, .3, 2.95-.0*i, (s*1.66, -1.05+i*.3, .03), NV, b=.008, tint=np.ones(3)*rand(.88, 1))
        box(.16, .16, 3.0, (s*1.66, -1.24, .03), NV, b=.015); [box(.2, .2, .06, (s*1.66, -1.24, z), 'gold', b=.014) for z in (.06, 1.08, 2.7)]; tube([(s*1.66+.09*math.cos(t*30), -1.24+.09*math.sin(t*30)*0-.085, 1.15+1.5*t) for t in np.linspace(0, 1, 40)], .012, 'gold', 5, 0)
    box(3.28, .06, 2.95, (0, 1.2, .03), 'trim#7ec0e4', b=0); cyl(.3, .03, (1.0, 1.15, 2.35), 'trim#f6d048', axis='y', seg=28)
    for i in range(12):
        a = i*30; extr([(math.cos(math.radians(a+q))*r+1.0, math.sin(math.radians(a+q))*r+2.35) for q, r in ((-7, .34), (0, .47), (7, .34))], .02, (0, 1.155, 0), 'trim#f6d048', b=0)
    for x, z, k in ((-1.05, 2.4, 1), (-.1, 2.12, .7)):
        [extr(circ(r*k, 18, x+dx*k, z+dz*k), .02, (0, 1.15-.004*j, 0), 'white', b=0) for j, (dx, dz, r) in enumerate(((0, 0, .17), (.2, -.03, .13), (-.2, -.04, .12), (.05, -.06, .14)))]
    extr(np.vstack([[(1.62, .9)], [(x, 1.68+.14*math.sin(x*2.3+1)) for x in np.linspace(1.62, -1.62, 24)], [(-1.62, .9)]]), .03, (0, 1.1, 0), 'trim#5a9a48', b=0)
    # three rows of cut-out waves with ducks on rails
    for k in range(3):
        y, z = .25+k*.3, 1.0+k*.36
        P = []
        for i in range(9):
            x0 = -1.62+i*.36
            P += [(x0, z), (x0+.12, z+.03), (x0+.22, z+.1), (x0+.3, z+.15), (x0+.27, z+.08), (x0+.32, z+.02)]
        P = np.array(P+[(1.62, z), (1.62, .1), (-1.62, .1)])[::-1]
        c = ('#1f5a9a', '#2f7ab8', '#58a4d8')[k]
        extr(P, .035, (0, y, 0), 'body'+c, b=.006); tube([(x, y-.022, q-.05) for x, q in P[2:][::-1][::1] if q > .5], .008, CR, 4, 0); rod((-1.62, y+.1, z-.02), (1.62, y+.1, z-.02), .015, 'steel', seg=8)
        for i in range(4):
            fl = -1 if k % 2 else 1
            with node(f'duck_{k*4+i+1}', -1.2+i*.74+.18*(k % 2), y+.1, z+.08):
                d = 'gloss#f2c62c'
                D = [((0, 0, .1), None, (.16, .05, .1), 0), ((fl*.12, 0, .14), (fl*.2, 0, .2), .045, .012), ((fl*-.1, 0, .16), (fl*-.13, 0, .26), .05, .04), ((fl*-.14, 0, .29), None, (.075, .046, .07), 0)]
                sculpt(D, .02, 60, d, tris=700)
                hull([(fl*-.2, 0, .3), (fl*-.2, .02, .28), (fl*-.2, -.02, .28), (fl*-.2, 0, .265), (fl*-.28, .018, .272), (fl*-.28, -.018, .272), (fl*-.285, 0, .264)], 'gloss#e8702a')
                for q in sides():
                    ball(.013, (fl*-.165, q*.04, .315), 'gloss#120c08', seg=8, rows=6); ball(.09, (fl*.02, q*.038, .12), 'gloss#dba61c', s=(1, .32, .55), seg=12, rows=7)
                cyl(.055, .012, (fl*.0, -.066, .115), RD, axis='y', seg=18); cyl(.038, .016, (0, -.066, .115), CR, axis='y', seg=16); cyl(.02, .02, (0, -.066, .115), RD, axis='y', seg=12); rod((0, 0, .02), (0, 0, -.1), .012, 'steel', seg=7)
    # canopy, sign, prizes
    for i in range(14):
        x0 = -1.75+i*.25
        sheet(lambda u, v: (x0+.25*u, -1.75+3.05*v, 2.85+.36*math.sin(v*math.pi*.5)-.03*math.sin(math.pi*u)-.05*math.sin(math.pi*v)), 3, 9, 'canvas#c8302a' if i % 2 else 'canvas#f3ead6', .014, soft=70)
    scallops(14, 3.5, .22, (0, -1.755, 2.85), ms=('canvas#f3ead6', 'canvas#c8302a'), t=.014); rod((-1.75, -1.74, 2.85), (1.75, -1.74, 2.85), .022, 'gold', seg=8); [rod((s*1.66, -1.24, 2.45), (s*1.66, -1.72, 2.83), .02, 'gold', seg=8) for s in sides()]
    P = np.vstack([[(-1.3, 0), (1.3, 0), (1.3, .34)], spline([(1.3, .34), (.7, .4), (0, .62), (-.7, .4), (-1.3, .34)], 4)[1:]])
    with at(0, -1.7, 3.02):
        extr(P, .08, m='gold', b=.014); extr(P*[.97, .92]+[0, .02], .03, (0, -.035, 0), NV, b=.004); text('SHOOT THE DUCKS', .19, (0, -.055, .12), YT, t=.016, w=.03); bulbs([(x, -.055, np.interp(abs(x), [0, .7, 1.26], [.585, .37, .31])) for x in np.linspace(-1.24, 1.24, 17)]+[(x, -.055, .03) for x in np.linspace(-1.24, 1.24, 17)], .02)
    bulbs([(-1.5+i*.25, -1.2, 2.72) for i in range(13)], .03); rod((-1.6, -1.2, 2.76), (1.6, -1.2, 2.76), .008, 'trim', seg=5)
    # rifles on the counter with cork guns' tethers, tins, bell
    for x, a in ((-.95, 8), (.05, -6), (1.0, 4)):
        with at(x, -.98, 1.15, (0, 0, a)):
            loft([[(w*u, y, z+h*v) for u, v in circ(1, 10)] for y, w, h, z in ((.42, .02, .055, -.03), (.4, .024, .06, -.03), (.22, .02, .03, -.005), (.12, .021, .026, .0), (-.02, .023, .03, .0), (-.24, .018, .02, .005), (-.26, .01, .012, .005))], 'wood#6a3a20'); rod((0, .08, .025), (0, -.5, .025), .0135, 'darksteel', seg=12); cyl(.02, .05, (0, -.5, .025), 'gold', axis='y', seg=12); torus(.026, .005, (0, .06, -.035), 'gold', axis='x', seg=14, seg2=5); tube([(0, .12, .03), (.03, .13, .04), (.05, .15, .04)], .006, 'steel', 6, 0); box(.03, .16, .04, (0, .05, .01), 'darksteel', b=.006)
    for i, (x, z) in enumerate(((.42, 0), (.54, 0), (.48, .11))):
        cyl(.05, .105, (x, -.86, 1.11+z), 'body'+LC[i], seg=18); [torus(.05, .004, (x, -.86, 1.11+z+q), 'steel', seg=18, seg2=5) for q in (.004, .101)]


@asset('buildings', 'balloon-stall-cart', FR+' virtual-pet', 'fairground vendor balloons')
def _():
    thrift(1.5, 36000)
    t_ = 'carpaint#2a96a0'
    loft([[(x*k, y*k, z) for x, y in rrect(.92, .56, .08, 4)] for z, k in ((.34, .86), (.4, .95), (.78, 1.0), (.82, 1.02))], t_); box(1.02, .66, .045, (0, 0, .82), 'wood#7a4a2a', b=.015)
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.54, 0, .33):
            pipe(.33, .305, .03, m='rubber', seg=40, axis='x'); pipe(.307, .275, .042, m=CR, seg=40, axis='x'); lathe([(0, -.05), (.025, -.05), (.05, -.02), (.05, .02), (.025, .05), (0, .06)], m='gold', seg=18, axis='x')
            for i in ring(10, 0, 0, 'x'):
                lathe([(.012, .035), (.008, .1), (.013, .17), (.008, .24), (.012, .28)], m=CR, seg=8)
        tube([(s*.34, .25, .8), (s*.34, .5, .82), (s*.34, .74, .93), (s*.34, .8, 1.0)], .015, 'gold', 9, 5); rod((s*.3, -.2, .0), (s*.3, -.2, .36), .02, 'gold', seg=11); lathe([(.036, 0), (.036, .012), (.02, .03)], (s*.3, -.2, 0), 'gold', 12)
    rod((-.36, .8, 1.0), (.36, .8, 1.0), .02, 'wood#7a4a2a', seg=11); cyl(.018, 1.12, (0, 0, .33), 'steel', axis='x', seg=10)
    tube([(x, y, .43) for x, y in rrect(.9, .54, .08, 4)], .009, 'gold', 6, 0, True); tube([(x, y, .76) for x, y in rrect(.935, .575, .08, 4)], .009, 'gold', 6, 0, True)
    extr(rrect(.66, .23, .05, 4, 0, .6), .012, (0, -.279, 0), CR, b=.003); text('BALLOONS', .095, (0, -.288, .555), RT, t=.008, w=.017)
    # striped parasol on a turned pole, scalloped edge
    lathe([(.05, 0), (.05, .03), (.02, .06), (.017, .4), (.025, .43), (.017, .46), (.017, 1.32)], (-.28, .1, .865), 'gold', 14)
    with at(-.28, .1, 2.1, (4, -6, 0)):
        stripedcone(.62, .24, (0, 0, 0), 12, ('canvas#f3ead6', 'canvas#2a96a0'), r2=.02, sag=.09, power=.75, nv=6, nu=3, t=.006, seam='canvas#e8b83a'); lathe([(.02, 0), (.03, .02), (.012, .05), (0, .09)], (0, 0, .235), 'gold', 12)
        for i in range(12):
            with at(rot=(0, 0, i*30+15)):
                scallops(1, 2*.615*math.tan(math.pi/12), .09, (0, -.6, 0), ms=('canvas#f3ead6' if i % 2 == 0 else 'canvas#2a96a0',), t=.006)
            rod((0, 0, -.02), (.6*math.cos(math.radians(i*30)), .6*math.sin(math.radians(i*30)), .0), .004, 'steel', seg=4)
    # helium cylinder and goods
    with at(.3, .12, .865):
        lathe([(0, 0), (.095, 0), (.1, .02), (.1, .42), (.08, .49), (.035, .53), (.03, .56), (0, .56)], m='body#c8302a', seg=24); box(.035, .06, .05, (0, 0, .56), 'gold', b=.008); torus(.035, .008, (0, 0, .62), 'trim', seg=16, seg2=6); rod((0, 0, .6), (0, 0, .62), .01, 'steel'); tube([(0, -.03, .585), (0, -.08, .585), (0, -.1, .56)], .009, 'gold', 7, 3); cyl(.028, .014, (.045, 0, .585), 'white', axis='x', seg=14)
    for i, x in enumerate((-.4, -.28, -.16)):
        with at(x, -.2, .865):
            lathe([(0, 0), (.04, 0), (.046, .09), (.04, .09), (.036, .01), (0, .01)], m='body'+LC[(i*2+1) % 6], seg=16)
            for j in range(5):
                a = j*1.257
                tube([(0, 0, .03), (.014*math.cos(a), .014*math.sin(a), .12), (.034*math.cos(a), .034*math.sin(a), .2+.02*(j % 2))], .0035, CR, 5, 2); ball(.014, (.034*math.cos(a), .034*math.sin(a), .21+.02*(j % 2)), 'gloss'+LC[(i+j) % 6], seg=9, rows=6)
    # balloons with knots, highlights and curling strings tied to the rail; a poodle twist on the counter
    tie = np.array([.12, -.12, .93]); torus(.02, .005, tuple(tie), 'gold', axis='x', seg=14, seg2=6); cyl(.012, .06, (.12, -.12, .865), 'gold', seg=10)
    for i in range(18):
        a, k = i*2.39996, math.sqrt((i+.5)/18)
        x, y, z = .18+.62*k*math.cos(a), -.05+.6*k*math.sin(a), 2.62-.62*k*k+.12*(i % 3)
        c = 'gloss'+(*LC, '#f4f0e6', '#28b8b0')[i % 8]
        d = np.array([x-tie[0], y-tie[1], z-tie[2]]); d = unit(d*[1, 1, 1.25])
        with at(x, y, z, (math.degrees(-math.asin(d[1])), math.degrees(math.atan2(d[0], d[2])), 0)):
            if i % 6 == 4:
                P = np.array([(.0, -.17), (.09, -.07), (.165, .05), (.155, .13), (.09, .165), (.03, .14), (0, .1)]); P = spline(np.vstack([P, (P*[-1, 1])[1:-1][::-1]]), 4, True)
                m = len(P); ctr = np.array([0, .02])
                loft([[(ctr[0]+(q-ctr[0])*w, t, ctr[1]+(r_-ctr[1])*w) for q, r_ in P] for t, w in ((-.075, .3), (-.068, .55), (-.04, .87), (0, 1), (.04, .87), (.068, .55), (.075, .3))], c, soft=80); zk = -.17
            else:
                lathe([(0, -.205), (.02, -.2), (.055, -.16), (.115, -.07), (.145, .02), (.142, .08), (.11, .145), (.06, .18), (0, .192)], m=c, seg=22, sm=3); zk = -.205
            lathe([(.004, .0), (.012, -.008), (.02, -.026), (.016, -.027), (0, -.012)], (0, 0, zk+.002), c, 10); torus(.007, .004, (0, 0, zk-.002), c, seg=10, seg2=5)
            b = S.stack[-1] @ [0, 0, zk-.01, 1]
        b = (np.linalg.inv(S.stack[-1]) @ b)[:3]
        w = np.array([rand(-.03, .03), rand(-.03, .03), 0])
        tube([b, b+(tie-b)*.3+w, b+(tie-b)*.65-w, tie], .0028, CR, 4, 5)
    with at(-.02, -.2, .865, (0, 0, 70)):
        c = 'gloss#e86aa0'
        for A, B in (((-.05, 0, .1), (.07, 0, .1)), ((-.06, 0, .11), (-.08, 0, .2)), ((-.08, 0, .215), (-.15, 0, .2)), *[((q*.055+.01, s*.012, .085), (q*.06+.01, s*.022, .012)) for q in sides() for s in sides()], ((.075, 0, .115), (.1, 0, .18)), *[((-.075, s*.012, .225), (-.06, s*.03, .285)) for s in sides()]):
            tube([A, B], .0165 if A[2] != .215 else .015, c, 12, 0); ball(.0165, A, c, seg=10, rows=7); ball(.0165, B, c, seg=10, rows=7)


# ---- medieval town
MD = 'open-world-rpg city-builder colony-sim base-building-rts'
IR = 'forged'
WN = 'walnut'


def horseshoe(at_, rot=(0, 0, 0), r=.09):
    with at(*at_, rot=rot):
        extr(np.vstack([arc(r, -60, 240, 10), arc(r*.66, 240, -60, 10, 0, .004)]), .016, m=IR, b=.004)


def firewood(at_, rot=(0, 0, 0), n=(5, 3), r=.085, L=.5):
    """Split logs stacked with their ends towards -Y."""
    with at(*at_, rot=rot):
        for j in range(n[1]):
            for i in range(n[0]-(j % 2)):
                q = r*rand(.85, 1.1)
                with at((i+.5*(j % 2)-(n[0]-1)/2)*r*1.95, rand(-.03, .03), r+j*r*1.72):
                    cyl(q, L, m='wood#6b5138', axis='y', seg=9, b=0); cyl(q*.88, L+.012, m='wood#c79a63', axis='y', seg=9, b=0)


@asset('buildings', 'blacksmith-forge', MD, 'medieval smithy workshop')
def _():
    thrift(2.2)
    box(6.2, 5.2, .14, m='stone#7d776b', b=.03); cobbles(6.2, 5.2, (0, 0, .12), 'stone#8a8478', .42, .07, inside=lambda x, y: x > .1 or y < -2.1)
    # stone house on the left, open forge under the same roof on the right
    walls(2.8, 4.4, 2.6, (-1.4, .1, .18), 'stone#97907f', .29, .5, (((-.72, .32, 0, 2.08), (.68, 1.32, 1.0, 1.85)), (), (), ()), 'stone#6f695d', 'stone#aaa28f', skip=(2,))
    box(2.84, .06, 2.6, (-1.4, 2.32, .18), 'stone#8a8373')
    plankdoor(.86, 1.95, (-1.6, -2.14, .18)); leaded(.58, .72, (-.4, -2.14, 1.25), n=3)
    gable2(5.9, 4.6, 1.9, (0, .1, 2.86), 'clay#6e4a3e', None, .32, .05, tw=.36, th=.4, rafters=9)
    for x, w in ((-2.8, 1), (2.75, 0)):
        with at(x, .1, 2.84, (0, 0, 90 if x > 0 else -90)):
            if w:
                for i in range(13):
                    y = -2.1+i*.35
                    extr([(y-.165, 0), (y+.165, 0), (y+.165, max(.02, (2.3-abs(y+.165))*.8)), (y-.165, max(.02, (2.3-abs(y-.165))*.8))], .06, (0, -.02, 0), 'wood#7a5230', b=.008, tint=np.ones(3)*rand(.8, 1))
            else:
                beam((-2.2, 0, 0), (2.2, 0, 0), .16, .18, WN); beam((0, 0, .05), (0, 0, 1.75), .14, .14, WN, (0, 1, 0)); [beam((s*1.0, 0, .05), (s*.12, 0, .95), .1, .1, WN, (0, 1, 0)) for s in sides()]
    for y in (-2.05, 2.25):
        lathe([(.2, 0), (.2, .2), (.15, .26), (0, .26)], (2.68, y, .16), 'stone#aaa28f', 8); box(.2, .2, 2.45, (2.68, y, .4), WN, b=.025); beam((-2.95, y, 2.8), (2.95, y, 2.8), .17, .19, WN); [beam((2.68-q, y, 2.18), (2.68-q-.55, y, 2.76), .1, .12, WN, (0, 1, 0)) for q in (0,)]
    # hearth, hood, chimney, fire
    with at(.95, 1.55, .18):
        walls(1.5, 1.2, .82, m='stone#8f8878', course=.2, block=.36, core='stone#5f594e'); box(1.62, 1.32, .09, (0, 0, .8), 'stone#6f695d', b=.02); [box(.2, .95, 1.0, (s*.64, .14, .88), 'stone#8f8878', b=.03) for s in sides()]
        loft([[(x*w, y*d+o, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w, d, o in ((1.82, .84, .64, 0), (1.95, .84, .64, 0), (2.7, .42, .4, .1))], 'stone#7d776b', soft=5); [box(1.7, .06, .1, (0, -.66, 1.8), IR, b=.01)]
        walls(.74, .7, 3.0, (0, .1, 2.7), 'stone#8f8878', .22, .32, core='stone#5f594e'); box(.96, .92, .12, (0, .1, 5.7), 'stone#6f695d', b=.03); [cyl(.13, .3, (s*.17, .1, 5.82), 'clay#9a5438', seg=12, r2=.11) for s in sides()]
        blob(.42, (0, -.05, .87), 'stone#1c1a19', (1.1, .8, .25), n=.2, freq=6, sub=2)
        for i in range(26):
            a, r = i*2.4, .4*math.sqrt(i/26)
            rock(.1, .09, .08, (r*math.cos(a)*1.1, -.05+r*math.sin(a)*.85, .95-.06*r/.4), 'glow#ff5a14*1.7' if i % 3 else 'stone#1c1a19', (0, 0, i*40), sub=1)
        flame(.34, .1, (0, -.05, .98), 4)
        rod((.1, -.1, 1.02), (.55, -.95, 1.0), .017, 'forged#a4a9af'); rod((.1, -.1, 1.02), (.0, .04, 1.02), .019, 'glow#ff9a40*2')
        # bellows at the side
        with at(-1.05, .05, .75, (0, -8, 0)):
            for z, a in ((0, 0), (.3, -9)):
                with at(0, 0, z, (0, a, 0)):
                    extr(spline([(-.42, 0), (-.3, .24), (.1, .16), (.42, .04), (.42, -.04), (.1, -.16), (-.3, -.24)], 4, True), .035, m='wood#7a5230', plane='xy', b=.008)
            loft([[(x*(1-.12*(i % 2)), y*(1-.12*(i % 2)), .03+i*.052-.0*x) for x, y in spline([(-.38, 0), (-.28, .21), (.1, .13), (.36, .03), (.36, -.03), (.1, -.13), (-.28, -.21)], 3, True)] for i in range(6)], 'clay#5a3a26', caps=False); lathe([(.05, 0), (.03, .1), (.022, .3), (0, .3)], (.4, 0, .02), IR, 10, (0, 90, 0)); rod((-.4, 0, .36), (-.75, 0, .42), .02, WN)
    # anvil on its stump, hammer, quench cask, tools
    with at(1.65, -.55, .18, (0, 0, 14)):
        cyl(.3, .52, m='wood#6b5138', seg=16, r2=.27); cyl(.255, .015, (0, 0, .515), 'wood#b58a5a', seg=16); pipe(.3, .27, .05, (0, 0, .38), IR, 18, b=0)
        loft([[(x*a, y*b, z) for x, y in rrect(1, 1, .16, 2)] for z, a, b in ((.53, .42, .28), (.57, .42, .28), (.62, .3, .2), (.68, .22, .15), (.74, .28, .16), (.77, .46, .17), (.87, .48, .175))], 'forged#8a8f96'); lathe([(.075, 0), (.066, .1), (.04, .24), (.0, .3)], (-.22, 0, .825), 'forged#8a8f96', 14, (0, -90, 0)); box(.16, .13, .05, (.31, 0, .82), 'forged#8a8f96', b=.008)
        rod((.05, -.1, .9), (-.3, .13, .94), .016, 'wood#a87a48'); box(.07, .16, .07, (.06, -.1, .875), 'forged#a4a9af', (0, 0, 30), b=.01); box(.3, .035, .014, (.0, .05, .872), 'glow#ff7a2a*1.4', (0, 0, -20), b=.003)
    cask(.3, .62, (2.2, .95, .18), lid=False, fill='liquid#2f4a58'); cask(.27, .6, (2.3, 1.75, .18)); [rod((2.2+.1*q, .9, .65), (2.32+.12*q, .75-.1*q, 1.25), .012, 'forged#a4a9af') for q in (-1, 0, 1)]
    beam((.06, -1.7, 1.75), (.06, .3, 1.75), .05, .12, WN)
    for i in range(8):
        y = -1.55+i*.25
        nails([(.1, y, 1.8)], .016, IR, (1, 0, 0))
        if i % 3 == 0:
            horseshoe((.12, y, 1.66), (0, 0, 90))
        elif i % 3 == 1:
            rod((.12, y, 1.78), (.12, y, 1.4), .012, 'wood#a87a48'); box(.05, .13, .055, (.12, y, 1.36), IR, b=.008)
        else:
            [tube([(.12, y+q*.012, 1.78), (.12, y+q*.02, 1.5), (.12, y-q*.012, 1.42), (.12, y-q*.035, 1.32), (.12, y, 1.25)], .008, IR, 5, 3) for q in sides()]
    # hanging sign, coal, blades for sale
    tube([(-2.35, -2.15, 2.5), (-2.35, -2.95, 2.5)], .025, IR, 7, 0); tube([(-2.35, -2.15, 2.15), (-2.35, -2.5, 2.22), (-2.35, -2.75, 2.48)], .016, IR, 6, 5)
    with at(-2.35, -2.62, 1.8, (0, 0, 90)):
        extr(rrect(.56, .44, .08, 3, 0, .24), .05, m='wood#7a5230', b=.01); [horseshoe((0, s*.032, .26), (0, 0, 0 if s < 0 else 180), .12) for s in sides()]; [rod((s*.2, 0, .46), (s*.2, 0, .7), .01, IR) for s in sides()]
    for i in range(16):
        a = i*2.4
        rock(rand(.1, .2), rand(.1, .17), rand(.08, .14), (1.0+.3*math.sqrt(i/16)*math.cos(a), -1.95+.24*math.sqrt(i/16)*math.sin(a), .18+.12*(1-i/16)), 'stone#26241f', sub=1)
    firewood((-1.4, 2.6, .0), (0, 0, 180), (12, 5), .095, .42); lantern((.06, -2.05, 2.3))


@asset('buildings', 'tavern-timbered-inn', MD+' dungeon-crawler', 'medieval pub inn')
def _():
    thrift(2.8, 26000)
    box(8.6, 6.6, .32, m='stone#7d776b', b=.03); W1 = tuple((x-.45, x+.45, .72, 1.95) for x in (-2.9, -1.75, 1.75, 2.9))
    walls(8, 6, 2.6, (0, 0, .3), 'stone#a0988a', .5, .95, (((-.78, .78, 0, 2.6), *W1), ((-.5, .5, .7, 1.9),), (), ((-.5, .5, .7, 1.9),)), 'stone#746d61', 'stone#b3ab9b')
    with at(0, -3.0, .3):
        plankdoor(1.2, 1.75, (0, -.03, .05), arch=.45, n=6); archstones(.86, 9, (0, -.05, 1.8), 'stone#b3ab9b', .3, .16); [box(.3, .16, .42, (s*1.0, -.05, .02+i*.45), 'stone#b3ab9b', b=.02) for s in sides() for i in range(4)]; box(1.9, .55, .14, (0, -.35, -.16), 'stone#8f8878', b=.03); box(2.4, .9, .14, (0, -.5, -.3), 'stone#8f8878', b=.03)
    for x in (-2.9, -1.75, 1.75, 2.9):
        leaded(.78, 1.0, (x, -3.0, 1.18), n=3)
    # jettied floor on carved brackets
    for i in range(9):
        x = -4.0+i
        for s in sides():
            beam((x, s*2.7, 2.98), (x, s*3.42, 2.98), .15, .17, WN); extr([(0, 0), (.34, .32), (.34, .4), (0, .4)] if s > 0 else [(0, 0), (0, .4), (-.34, .4), (-.34, .32)], .12, (x, s*3.02, 2.5), WN, 'yz', b=.01)
    box(8.4, 6.5, .1, (0, 0, 3.0), WN)
    U = (-3.35, -1.68, 0, 1.68, 3.35)
    tframe(8.5, 2.45, (0, -3.3, 3.08), nx=10, holes=[(x-.42, x+.42, .7, 1.95) for x in U]); tframe(8.5, 2.45, (0, 3.3, 3.08), (0, 0, 180), nx=6, brace=False)
    for s in sides():
        tframe(6.6, 2.45, (s*4.2, 0, 3.08), (0, 0, s*90), nx=6, holes=[(-.5, .5, .7, 1.95)]); leaded(.72, 1.0, (s*4.2, 0, 3.95), (0, 0, s*90), n=3)
        leaded(.8, 1.0, (s*4.0, 0, 1.12), (0, 0, s*90), n=3)
        # gable: boards framed by a king post and struts
        with at(s*4.22, 0, 5.53, (0, 0, s*90)):
            extr([(-3.25, 0), (3.25, 0), (0, 3.1)], .1, (0, .06, 0), 'plaster#e6dcc4', b=0); box(.17, .1, 3.0, (0, -.0, .02), WN); box(4.2, .1, .15, (0, -.0, .98), WN)
            for q in sides():
                beam((q*1.5, 0, .05), (q*.1, 0, 1.0), .13, .1, WN, (0, 1, 0)); beam((q*1.1, 0, 1.1), (q*.1, 0, 2.1), .12, .1, WN, (0, 1, 0)); beam((q*2.2, 0, .1), (q*1.5, 0, 1.0), .12, .1, WN, (0, 1, 0))
    for i, x in enumerate(U):
        leaded(.68, 1.0, (x, -3.3, 3.95), n=3, box_=('#d8362a', '#f0c040', '#e86a9a') if i in (0, 2, 4) else None)
    gable2(8.5, 6.6, 3.2, (0, 0, 5.52), 'clay#8a4a36', None, .45, .055, tw=.62, th=.64, rafters=5)
    # dormers
    for x in (-2.2, 2.2):
        with at(x, -2.45, 6.35):
            box(1.15, 1.9, 1.15, (0, .75, -.25), 'plaster#e6dcc4', b=0); [box(.13, .1, 1.1, (s*.52, -.22, -.2), WN) for s in sides()]; leaded(.66, .72, (0, -.2, .05), n=3); gable2(1.9, 1.3, .7, (0, .55, .86), 'clay#8a4a36', 'plaster#e6dcc4', .16, .04, (0, 0, 90), .3, .32)
    with at(2.9, 1.6, 6.2):
        walls(1.0, .85, 3.6, m='stone#a0988a', course=.33, block=.5, core='stone#746d61'); box(1.25, 1.1, .14, (0, 0, 3.6), 'stone#746d61', b=.03); [cyl(.15, .36, (s*.23, 0, 3.74), 'clay#9a5438', r2=.12, seg=14) for s in sides()]
    # sign with a foaming mug, lanterns, casks, bench and table
    tube([(-1.28, -3.35, 3.0), (-1.28, -4.45, 3.0)], .032, IR, 8, 0); tube([(-1.28, -3.4, 2.6), (-1.28, -3.75, 2.68), (-1.28, -3.95, 2.97)], .02, IR, 6, 5); torus(.09, .014, (-1.28, -4.45, 2.93), IR, axis='x', seg=14, seg2=6)
    with at(-1.28, -4.02, 1.98, (0, 0, 90)):
        extr(np.vstack([[(-.4, .1), (-.3, 0), (.3, 0), (.4, .1), (.4, .68)], arc(.4, 0, 180, 9, 0, .68)[1:-1], [(-.4, .68)]])[:, :], .07, m='wood#6a4326', b=.014)
        for s in sides():
            with at(0, s*.045, .2, (0, 0, 0 if s < 0 else 180)):
                extr([(-.16, 0), (.12, 0), (.13, .36), (-.17, .36)], .035, m='gold', b=.008); torus(.11, .022, (.17, 0, .18), 'gold', axis='y', seg=16, seg2=6); [ball(.07, (-.14+i*.085, -.005, .38+.02*(i % 2)), 'white', seg=10, rows=6) for i in range(4)]
        [rod((s*.28, 0, .92), (s*.28, 0, 1.02), .012, IR) for s in sides()]
    for s in sides():
        lantern((s*1.28, -3.3, 2.05)) if s > 0 else None
    for x, y, r in ((-3.55, -3.75, .33), (-2.85, -3.95, .3), (3.75, -3.6, .33)):
        cask(r, r*2.5, (x, y, 0))
    cask(.3, .8, (-3.2, -4.45, .3), rot=(90, 0, 20))
    with at(2.35, -4.05, 0):
        for y in (0, .62):
            planks(1.7, .32 if y == 0 else .6, .05, 2 if y == 0 else 4, (0, -y+.3, .45 if y == 0 else .74), 'wood#8a6238'); [beam((s*.62, -y+.3-.1, 0), (s*.62, -y+.3+.1, .45 if y == 0 else .74), .07, .07, WN) for s in sides()]
        for x in (-.4, .1, .5):
            lathe([(0, 0), (.05, 0), (.055, .13), (.045, .13), (.04, .02), (0, .02)], (x, -.3+x*.2, .79), 'wood#b58a5a', 12); torus(.035, .009, (x+.06, -.3+x*.2, .86), 'wood#b58a5a', axis='y', seg=10, seg2=5)


@asset('buildings', 'chapel-stone-small', MD+' walking-sim', 'medieval church')
def _():
    thrift(3)
    w, q_, c = 'stone#b0a897', 'stone#cbc3b2', 'stone#7f786b'
    G = ('glow#5a8ae0*.75', 'glow#d8443a*.75', 'glow#e8b83a*.8', 'glow#3fa86a*.7')

    def lancet(at_, rot, s=1.):
        with at(*at_, rot=rot, s=s):
            R = lambda r, z0, z1: np.vstack([[(r, z0)], arc(2*r, 0, 60, 5, -r, z1), arc(2*r, 120, 180, 5, r, z1)[1:], [(-r, z0)]])  # noqa: E731
            extr(R(.42, -.12, 1.15)[::-1], .2, (0, 0, 0), q_, b=.02, holes=[R(.27, .05, 1.2)[::-1]]); extr(R(.28, .04, 1.2)[::-1], .02, (0, -.01, 0), 'trim#2a2a2c', b=0)
            for i in range(4):
                for j in range(2):
                    x, z = (j-.5)*.245, .12+i*.27
                    extr([(x-.1, z), (x, z-.06), (x+.1, z), (x+.1, z+.17), (x, z+.23), (x-.1, z+.17)], .02, (0, -.022, 0), G[(i+j) % 4], b=0)
            extr(circ(.1, 10, 0, 1.33), .02, (0, -.022, 0), G[1], b=0); box(1.0, .3, .1, (0, -.04, -.2), q_, b=.03)
    box(5.6, 9.6, .3, m=c, b=.04); box(5.3, 9.3, .14, (0, 0, .28), c, b=.04)
    Y = [-2.75+i*2.1 for i in range(4)]
    walls(5, 9, 3.5, (0, 0, .4), w, .44, .85, ((), tuple((y-.42, y+.42, .85, 2.55) for y in Y), ((-.45, .45, .95, 2.6),), tuple((-y-.42, -y+.42, .85, 2.55) for y in Y)), c, skip=(0,))
    gable2(9, 5, 3.3, (0, 0, 3.92), 'stone#5c6470', None, .28, .035, (0, 0, 90), .44, .5, frame=WN)
    with at(0, 4.5, 3.9, (0, 0, 180)):
        extr([(-2.48, 0), (2.48, 0), (0, 3.18)], .3, (0, .17, 0), c, b=0); masonry(5, 3.2, w, .44, .85, top=lambda x: (2.5-abs(x))*1.28, bev=.02); torus(.4, .09, (0, -.08, 1.2), q_, axis='y', seg=20, seg2=7); cyl(.36, .04, (0, -.06, 1.2), G[0], axis='y', seg=16)
    lancet((0, 4.503, 1.5), (0, 0, 180), 1.1)
    for s in sides():
        for y in Y:
            lancet((s*2.503, y, 1.45), (0, 0, s*90))
        for i in range(5):
            y = -3.8+i*2.1
            for z, dx, h_ in ((.3, .62, 1.5), (1.8, .42, 1.25)):
                box(dx, .5 if z < 1 else .47, h_, (s*(2.5+dx/2), y, z), w, b=.03); hull([(s*(2.5+a), y+b*.29, z+h_+e) for b in sides() for a, e in ((-.02, 0), (dx+.05, -.05), (dx+.05, .02), (-.02, .3))], q_)
    # tower
    with at(0, -4.9, 0):
        box(2.9, 2.9, .5, m=c, b=.05)
        walls(2.4, 2.4, 6.3, (0, 0, .45), w, .42, .75, (((-.85, .85, 0, 2.95), (-.55, .55, 3.05, 4.15), (-.4, .4, 4.75, 6.1)), ((-.4, .4, 4.75, 6.1),), (), ((-.4, .4, 4.75, 6.1),)), c, 'stone#c0b8a7')
        for z in (4.55, 6.72):
            box(2.85, 2.85, .16, (0, 0, z), q_, b=.04)
        merlons(2.72, 2.72, 6.88, 4, .34, w)
        spire(2.3, 3.9, (0, 0, 6.9), 'stone#5c6470', .34, .4, .035)
        rod((0, 0, 10.7), (0, 0, 11.9), .035, 'gold'); box(.6, .06, .07, (0, 0, 11.5), 'gold', b=.01); ball(.1, (0, 0, 10.85), 'gold', seg=14, rows=9)
        for f in range(4):
            with at(rot=(0, 0, 90*f)):
                with at(0, -1.2, 5.25):
                    extr(np.vstack([[(-.38, 0), (.38, 0)], arc(.38, 0, 180, 8, 0, .85)]), .06, (0, -.02, 0), 'black', b=0); archstones(.38, 7, (0, -.05, .85), q_, .16, .14); [box(.14, .14, .85, (s*.45, -.05, 0), q_, b=.015) for s in sides()]
                    for i in range(5):
                        box(.74-.0*i, .12, .03, (0, -.07, .06+i*.2), WN, (38, 0, 0), b=.005)
        with at(0, -1.2, .5):
            plankdoor(1.1, 1.65, (0, -.02, 0), arch=.55, n=6, frame=None)
            for r, y, e in ((.62, -.05, .16), (.8, -.16, .18), (1.0, -.27, .2)):
                archstones(r-.06, 9, (0, y, 1.6), q_, e, .16); [cyl(.08, 1.45, (s*(r+.03), y, .1), q_, seg=12) or box(.2, .2, .1, (s*(r+.03), y, 0), q_, b=.02) or box(.22, .22, .1, (s*(r+.03), y, 1.53), q_, b=.03) for s in sides()]
            for i in range(2):
                box(2.5+.5*i, .5+.4*i, .17, (0, -.45-.15*i, -.17-.16*i), c, b=.03)
            torus(.42, .09, (0, -.06, 3.2), q_, axis='y', seg=22, seg2=8); cyl(.4, .03, (0, -.03, 3.2), 'trim#2a2a2c', axis='y', seg=20)
            for i in range(8):
                a = i*TAU/8
                with at(.24*math.cos(a), -.055, 3.2+.24*math.sin(a), (0, -math.degrees(a), 0)):
                    extr(circ(.075, 8, ry=.06), .02, m=G[i % 4], b=0)
            cyl(.1, .03, (0, -.055, 3.2), G[2], axis='y', seg=12)
    # graves and grass at the wall's foot
    for x, y, a, k in ((3.7, -2.4, 8, 0), (3.9, -.6, -5, 1), (3.75, 1.4, 4, 0)):
        with at(x, y, 0, (-4, 0, a-90)):
            extr(np.vstack([[(-.27, -.05), (.27, -.05)], arc(.27, 0, 180, 8, 0, .55)]), .13, m='stone#8f897c', b=.025); box(.32, .03, .05, (0, -.065, .5), c, b=.005); box(.05, .03, .26, (0, -.065, .38), c, b=.005)
    for i in range(16):
        q = -1 if i < 6 else 1
        tuft(16, .3, .03, .12, at_=(q*rand(2.95, 3.3), -4+rand(0, .5)+(i % 6)*1.6, 0)) if q < 0 else tuft(16, .3, .03, .12, at_=(rand(3.3, 4.1), -3+(i-6)*.5, 0))


@asset('buildings', 'market-hall-wooden', MD, 'medieval trade covered market')
def _():
    thrift(2.2)
    box(8.2, 5.2, .14, m='stone#7d776b', b=.03); cobbles(8.2, 5.2, (0, 0, .12), 'stone#9a9384', .44, .09)
    T = 'wood#6a4630'
    for i in range(4):
        for s in sides():
            x = -3.6+i*2.4
            loft([[(a*k, b*k, z) for a, b in circ(.2, 8, start=22.5)] for z, k in ((0, 1.6), (.22, 1.6), (.3, 1.15), (.36, 1.15))], 'stone#aaa28f', (x, s*2.1, .16)); box(.27, .27, 2.7, (x, s*2.1, .5), T, b=.03); box(.4, .4, .12, (x, s*2.1, 2.55), T, b=.03)
            for q in sides():
                if abs(x+q*.7) < 3.7:
                    p = spline([(x+q*.12, 2.35), (x+q*.32, 2.85), (x+q*.8, 3.14)], 5); d = np.array([.07*q, -.09])
                    P = np.vstack([p-d, (p+d)[::-1]]); extr(P if area2(P) > 0 else P[::-1], .13, (0, s*2.1, 0), T, b=.012)
            p = spline([(s*1.98, 2.35), (s*1.75, 2.85), (s*1.25, 3.14)], 5); d = np.array([-.07*s, -.09]); P = np.vstack([p-d, (p+d)[::-1]]); extr(P if area2(P) > 0 else P[::-1], .13, (x, 0, 0), T, 'yz', b=.012)
            nails([(x+a*.07, s*2.1+(-.14), z) for a in sides() for z in (2.35, 2.8)], .022, IR)
        beam((x, -2.35, 3.24), (x, 2.35, 3.24), .2, .24, T); beam((x, 0, 3.3), (x, 0, 5.1), .16, .16, T, (0, 1, 0)); [beam((x, s*1.3, 3.35), (x, s*.08, 4.35), .12, .12, T, (1, 0, 0)) for s in sides()]
    for s in sides():
        beam((-3.95, s*2.1, 3.2), (3.95, s*2.1, 3.2), .24, .26, T)
        with at(s*4.02, 0, 3.35, (0, 0, s*90)):
            for i in range(14):
                y = -2.25+i*.346
                extr([(y-.165, .02), (y+.165, .02), (y+.165, max(.06, (2.45-abs(y+.165))*.82)), (y-.165, max(.06, (2.45-abs(y-.165))*.82))], .05, (0, 0, 0), 'wood#8a6238', b=.007, tint=np.ones(3)*rand(.75, 1))
            box(4.9, .12, .16, (0, -.03, -.08), T); cyl(.3, .06, (0, -.03, .95), 'white', axis='y', seg=20); torus(.3, .03, (0, -.05, .95), T, axis='y', seg=20, seg2=6)
    gable2(8.1, 4.7, 2.15, (0, 0, 3.36), 'clay#94523a', None, .5, .05, tw=.46, th=.5, rafters=11, frame=T)
    with at(0, 0, 5.35):
        box(1.0, 1.0, .5, m='wood#8a6238', b=.02); [box(.13, .13, 1.0, (a*.42, b*.42, .45), T, b=.015) for a in sides() for b in sides()]; box(1.15, 1.15, .1, (0, 0, 1.4), T, b=.02); spire(1.45, 1.1, (0, 0, 1.5), 'clay#94523a', .26, .3, .03, cap=0); lathe([(0, .0), (.16, .0), (.2, .12), (.15, .22), (.1, .34), (0, .38)][::1], (0, 0, .8), 'gold', 16); rod((0, 0, 1.15), (0, 0, 1.4), .02, IR); rod((0, 0, 2.6), (0, 0, 3.1), .02, IR); extr([(-.3, 0), (.1, -.08), (.1, -.02), (.32, -.02), (.32, .02), (.1, .02), (.1, .08)], .012, (0, 0, 2.95), 'gold', b=0)
    # stalls: heaped apples, cabbages, bread; sacks and baskets
    for k, (x, y, c) in enumerate(((-2.4, -.3, 'clay#a83a30'), (0, .3, 'clay#d8a040'), (2.4, -.2, 'clay#4a7a3a'))):
        planks(1.7, .95, .05, 4, (x, y, 1.0), 'wood#a8824e')
        [beam((x+a*.68, y+b*.38, .2), (x+a*.68, y-b*.38, .98), .07, .06, 'wood#8a6238', (1, 0, 0)) for a in sides() for b in sides()]; beam((x-.68, y, .6), (x+.68, y, .6), .06, .06, 'wood#8a6238')
        sheet(lambda u, v: (x+(u-.5)*1.72, y-.49-.03*math.sin(u*28)*v-.01, 1.045-.42*v), 32, 3, c, .012)
        for j in range(2):
            with at(x-.42+j*.84, y, 1.05, (9, 0, 0)):
                box(.74, .76, .03, m='wood#b8925a', b=0); [box(.74, .025, .12, (0, s*.37, 0), 'wood#b8925a', b=.004) or box(.025, .72, .12, (s*.36, 0, 0), 'wood#b8925a', b=.004) for s in sides()]
                for i in range(20):
                    px, py = -.28+(i % 5)*.14, -.27+(i//5)*.18
                    if k == 0:
                        ball(.072, (px, py, .09+rand(0, .02)), 'food'+(pick('#b8281e', '#c83a22') if j else pick('#8aa82e', '#a8b83a')), s=(1, 1, .88), seg=9, rows=6)
                    elif k == 1 and i < 12:
                        ball(.1, (-.25+(i % 4)*.165, -.24+(i//4)*.24, .1), 'food'+pick('#b8783a', '#c8894a'), s=(.75, 1.2, .62) if j else (1, 1, .7), seg=10, rows=7)
                    elif k == 2 and i < 9:
                        if j:
                            [blob(.11, (-.24+(i % 3)*.24, -.24+(i//3)*.24, .11), 'leaf#7aa84a', (1, 1, .9), n=.16, freq=4, sub=2)]
                        else:
                            lathe([(0, -.2), (.03, -.1), (.038, .06), (.02, .1), (0, .1)], (-.27+i*.068, 0, .07), 'gloss#d8702a', 8, (88, 0, 0)); tuft(3, .12, .02, .02, at_=(-.27+i*.068, .12, .08))
    for x, y, r in ((-1.2, .9, .24), (-1.0, 1.35, .2), (1.3, -1.2, .22)):
        lathe([(0, 0), (r*.95, 0), (r*1.08, r*.6), (r*.96, r*1.6), (r*1.02, r*1.85), (r*.9, r*1.95), (r*.82, r*1.7), (0, r*1.75)], (x, y, .2), 'clay#b89a68', 18, sm=2, flute=(7, .05)); blob(r*.8, (x, y, .2+r*1.7), 'food#d8b060', (1, 1, .35), n=.1, freq=6, sub=2)
    cask(.28, .7, (3.2, .9, .2)); cask(.28, .7, (3.3, .25, .2)); lantern((0, 0, 2.7)); rod((0, 0, 2.97), (0, 0, 3.3), .01, IR)


@asset('buildings', 'gatehouse-town', MD+' tower-defense', 'medieval castle gate wall')
def _():
    thrift(2.2)
    w, q_, c = 'stone#9d978a', 'stone#b8b0a0', 'stone#6d675b'
    for s in sides():
        with at(s*3.0, 0, 0):
            drum(1.68, .6, m=c, course=.6, block=.7, depth=.12, r2=1.6); drum(1.5, 6.5, (0, 0, .6), w, .54, .86, holes=[(0, 7, 1.9, 2.8), (0, 7, 4.2, 5.1)], r2=1.46)
            for z in (2.35, 4.65):
                box(.2, .06, .95, (0, -1.5, z+.0), 'black', b=0); [box(.245, .165, .36, (a*.243, -1.525, z+.05+j*.4), q_, b=.02) for a in sides() for j in range(2)]; box(.7, .16, .16, (0, -1.52, z+.95), q_, b=.02); box(.7, .16, .14, (0, -1.52, z-.14), q_, b=.02)
            for i in ring(14, 1.62):
                extr([(-.25, .0), (.14, .32), (.14, .5), (-.25, .5)], .24, (0, 0, 6.75), q_, 'xz', b=.03)
            pipe(1.82, 1.2, .26, (0, 0, 7.25), w, 26)
            for i in ring(9, 1.68):
                box(.3, .66, .62, (0, 0, 7.5), w, b=.03); box(.38, .74, .1, (0, 0, 8.1), q_, b=.025)
            cyl(1.32, .9, (0, 0, 7.3), c, seg=22); conetiles(1.62, 2.7, (0, 0, 8.05), 'clay#4c5c74', .42, .48, .05); lathe([(.1, 0), (.12, .08), (.05, .16), (.07, .24), (0, .32)], (0, 0, 10.65), 'gold', 12); rod((0, 0, 10.9), (0, 0, 12.1), .03, WN)
            sheet(lambda u, v: (.04+1.05*u, .09*math.sin(u*7+s), 11.55+(.24-.24*(u if u > .6 else 0)*1.0)*(2*v-1)+.03*math.sin(u*5)), 12, 3, 'trim#b8302a', .012)
    arch_ = lambda r, z: np.vstack([[(-r, -.5), (r, -.5)], arc(r, 0, 180, 14, 0, z)])  # noqa: E731
    carve(lambda: box(4.2, 2.3, 6.0, m=c, b=0), lambda: extr(arch_(1.262, 2.3), 4, m=c))
    for s, r in ((-1, (0, 0, 0)), (1, (0, 0, 180))):
        with at(0, s*1.15, 0, r):
            masonry(3.6, 6.0, w, .4, .7, holes=[(-1.62, 1.62, 0, 2.35), *[(-math.sqrt(max(0, 1.62**2-(z-.1)**2)), math.sqrt(max(0, 1.62**2-(z-.1)**2)), 2.3+z, 2.7+z) for z in (0, .4, .8, 1.2)], (-.5, .5, 4.3, 5.5)]); archstones(1.25, 13, (0, -.06, 2.3), q_, .38, .22); [box(.38 if i % 2 else .3, .22, .38, (a*(1.25+(.19 if i % 2 else .15)), -.06, .012+i*.385), q_, b=.025) for a in sides() for i in range(6)]
            box(3.9, .3, .2, (0, -.1, 5.9), q_, b=.03)
            for i in range(5):
                box(.42, .36, .62, (-1.48+i*.74, .05, 6.1), w, b=.03); box(.5, .44, .1, (-1.48+i*.74, .05, 6.7), q_, b=.025)
    box(3.7, 2.3, .12, (0, 0, 6.0), c); cobbles(2.4, 3.4, (0, -.2, 0), 'stone#8a8478', .34, .07)
    # shield over the arch, portcullis, open doors, torches
    with at(0, -1.24, 4.25):
        P = np.vstack([[(-.48, 1.15), (-.48, .55)], spline([(-.48, .55), (-.34, .2), (0, 0), (.34, .2), (.48, .55)], 4)[1:], [(.48, 1.15)]]); extr(P, .12, m='gold', b=.025); extr(inset(P if area2(P) > 0 else P[::-1], .055), .05, (0, -.055, 0), 'paint#b8302a', b=.008); extr(star(4, .26, .09), .05, (0, -.09, .66), 'gold', b=.01)
    with node('portcullis', 0, -.62, 1.35):
        for i in range(8):
            x = -1.12+i*.32
            box(.075, .075, 2.4, (x, 0, .16), IR, b=.008); hull([(x+a*.0375, b*.0375, .16) for a in sides() for b in sides()]+[(x, 0, 0)], IR)
        for i in range(6):
            box(2.42, .05, .07, (0, -.05, .3+i*.4), IR, b=.006)
        nails([(-1.12+i*.32, -.075, .335+j*.4) for i in range(8) for j in range(6)], .022, IR)
    for s in sides():
        with at(s*1.2, .35, .08, (0, 0, s*78)):
            for i in range(4):
                box(.29, .08, 2.6-.0*i, (-s*(.15+i*.295), 0, 0), 'wood#6a4326', b=.008)
            [box(1.15, .03, .1, (-s*.6, q*.055, z), IR, b=.005) for z in (.4, 1.4, 2.3) for q in sides()]
        with at(s*1.72, -1.35, 2.35):
            tube([(0, .15, -.1), (0, -.05, -.12), (0, -.12, .05)], .02, IR, 6, 3); lathe([(.04, 0), (.09, .16), (.075, .16), (.0, .04)], (0, -.12, .02), IR, 10); flame(.34, .08, (0, -.12, .14), 4)


@asset('buildings', 'thatched-hut-round', MD+' survival-crafting', 'village primitive house')
def _():
    thrift(1.4, 34000)
    t_ = 'straw#c0a060'
    lathe([(0, 0), (2.25, 0), (2.25, .1), (0, .1)], m='stone#7d776b', seg=26)
    for k in range(2):
        n = 22
        for i in ring(n, 2.0+.1*(1-k), 8*k):
            rock(rand(.24, .36), rand(.5, .62), rand(.24, .3), (0, 0, .06+k*.21), 'stone'+pick('#8d8778', '#9a9484', '#7f7a6c'), sub=2, cuts=8)
    # daub over wattle: uneven clay, bare hazel weave where it has fallen away
    def daub(u, v):
        a = u*TAU-math.pi/2
        r = 1.86+.035*math.sin(a*5+v*3)+.02*math.sin(a*11-v*7)+.012*math.sin(a*23+v*13)
        return r*math.cos(a), r*math.sin(a), .4+1.8*v
    sheet(daub, 90, 9, 'plaster#c8a880', .06, soft=70)
    for i in ring(12, 1.93, 14):
        tube([(0, 0, .3), (rand(-.03, .03), rand(-.05, .05), 1.2), (0, 0, 2.3)], [.075, .065, .06], 'wood#6b5138', 8, 5)
    for a0, z0, w, h in ((40, .9, 22, .6), (-32, 1.35, 16, .42), (200, .8, 26, .6)):
        for j in range(int(h/.075)):
            A = np.radians(np.linspace(a0-w/2-90+45, a0+w/2-90+45, 12)+rand(-2, 2))
            tube([((1.935+.03*(1 if (k+j) % 2 else -1))*math.cos(a), (1.935+.03*(1 if (k+j) % 2 else -1))*math.sin(a), z0+j*.075) for k, a in enumerate(A)], .024, 'wood#8a6a48', 5, 0)
        for k in range(4):
            a = math.radians(a0-90+45-w/2+w*(k+.5)/4); rod((1.935*math.cos(a), 1.935*math.sin(a), z0-.05), (1.935*math.cos(a), 1.935*math.sin(a), z0+h+.05), .028, 'wood#7a5a3a', seg=6)
    # thatch: overlapping bundles, a shaggy eave, sewn ridge
    lathe([(0, 0), (2.62, 0), (2.7, .1), (.1, 2.95), (0, 2.95)], (0, 0, 1.92), 'straw#6a5228', 36)
    A = np.linspace(0, TAU, 73)[:-1]
    thatch(np.c_[2.86*np.cos(A), 2.86*np.sin(A), 1.88+0*A], np.c_[.1*np.cos(A), .1*np.sin(A), 5.0+0*A], 7, 98, t=.14, rag=.13, closed=True)
    for z, r in ((3.42, 1.62), (4.2, .9)):
        torus(r, .03, (0, 0, z), 'wood#8a6a48', seg=40, seg2=6)
        for i in ring(18, r+.01, 5):
            rod((0, 0, z-.14), (-.14, 0, z+.12), .016, 'wood#7a5a3a', seg=5)
    lathe([(.36, 0), (.38, .1), (.2, .34), (.17, .44), (.24, .62), (.1, .66), (0, .6)], (0, 0, 4.62), t_, 22, flute=(11, .06), sm=2); torus(.19, .035, (0, 0, 5.04), 'wood#7a5a3a', seg=18, seg2=6)
    with at(0, -1.93, .1):
        [tube([(s*.56, 0, 0), (s*.54, -.03, 1.0), (s*.56, 0, 1.95)], .085, 'wood#6b5138', 9, 4) for s in sides()]; tube([(-.72, -.02, 1.93), (.0, -.05, 1.98), (.72, -.02, 1.93)], .08, 'wood#6b5138', 9, 4); box(.98, .1, 1.85, (0, .08, .02), 'black', b=0)
        sheet(lambda u, v: (-.48+.62*u*(1-.35*v*v), -.02+.045*math.sin(u*24)*(.3+v), 1.88-1.8*v), 34, 8, 'plaster#a0623c', .02); rock(1.1, .5, .16, (0, -.25, -.05), 'stone#9a9484', sub=2)
    # pots, drying herbs, a stool and firewood
    for x, y, k in ((1.35, -2.15, 1), (1.72, -1.85, .7), (-1.75, -1.85, .85)):
        lathe([(0, 0), (.15*k, 0), (.25*k, .2*k), (.2*k, .4*k), (.13*k, .46*k), (.17*k, .52*k), (.14*k, .52*k), (.1*k, .45*k), (0, .42*k)], (x, y, 0), 'plaster#b0623e', 20, sm=2); torus(.225*k, .01, (x, y, .3*k), 'plaster#e0c8a0', seg=20, seg2=5)
    firewood((-1.15, -2.3, 0), (0, 0, 20), (4, 3), .075, .42)
    for i in range(5):
        a = math.radians(-62+i*7); foliage([(np.array([2.3*math.cos(a), 2.3*math.sin(a), 1.72]), 0)], .1, 26, .11, .03, tint=('#5a7a34', '#a8a050'))


@asset('buildings', 'watermill-stone', MD+' farming-sim factory-automation', 'medieval mill river')
def _():
    thrift(2.4)
    w, c = 'stone#a0988a', 'stone#746d61'
    box(5.4, 4.4, .45, m=c, b=.03)
    walls(5, 4, 2.75, (0, 0, .45), w, .34, .62, (((-1.85, -.55, 0, 2.3), (.45, 1.35, .85, 2.0)), ((-.4, .4, .95, 1.6),), (), ()), c, 'stone#b3ab9b')
    plankdoor(1.0, 1.75, (-1.2, -2.02, .47), arch=.28); archstones(.66, 7, (-1.2, -2.05, 2.15), 'stone#b3ab9b', .26, .16, 12, 168); box(1.5, .5, .21, (-1.2, -2.35, .247), 'stone#8f8878', b=.03); box(1.8, .8, .2, (-1.2, -2.5, .05), 'stone#8f8878', b=.03); leaded(.76, .95, (.9, -2.02, 1.38), n=3)
    H = [(-.42, .42, .5, 1.6)]
    tframe(5.3, 2.05, (0, -2.12, 3.24), nx=6, holes=[(-1.7, -.9, .4, 1.6), (.9, 1.7, .4, 1.6)]); tframe(5.3, 2.05, (0, 2.12, 3.24), (0, 0, 180), nx=5); [tframe(4.24, 2.05, (s*2.6, 0, 3.24), (0, 0, s*90), nx=4, holes=H) for s in sides()]; box(5.3, 4.3, .06, (0, 0, 3.2), WN)
    [leaded(.62, .82, (x, -2.12, 3.8), n=3, shutters='wood#5a7a6a') for x in (-1.3, 1.3)]; [leaded(.62, .82, (s*2.6, 0, 3.85), (0, 0, s*90), n=3) for s in sides()]
    gable2(5.3, 4.25, 2.5, (0, 0, 5.28), 'clay#7a5044', None, .4, .05, tw=.36, th=.4, rafters=8)
    for s in sides():
        with at(s*2.62, 0, 5.29, (0, 0, s*90)):
            for i in range(12):
                y = -1.95+i*.354
                extr([(y-.17, 0), (y+.17, 0), (y+.17, max(.05, (2.12-abs(y+.17))*1.16)), (y-.17, max(.05, (2.12-abs(y-.17))*1.16))], .05, (0, 0, 0), 'wood#8a6238', b=.007, tint=np.ones(3)*rand(.75, 1))
    # hoist beam with sack
    beam((-2.4, 0, 7.25), (-3.6, 0, 7.25), .14, .16, WN); torus(.1, .025, (-3.4, 0, 7.08), IR, axis='y', seg=14, seg2=6); rod((-3.4, .08, 7.05), (-3.4, 0, 4.6), .015, 'plaster#b8a070'); lathe([(0, 0), (.24, .03), (.28, .3), (.22, .62), (.08, .72), (.14, .82), (0, .84)], (-3.4, 0, 3.8), 'plaster#c8b080', 16, sm=2)
    # wheel: twin rims of felloes, spokes, raked buckets, iron-bound axle in a bearing block
    with node('water_wheel', 3.35, 0, 1.75):
        for s in sides():
            for i in range(12):
                a = i*30
                P = np.vstack([arc(1.92, a+.6, a+29.4, 4), arc(1.64, a+29.4, a+.6, 4)]); extr(P, .09, (s*.42, 0, 0), 'wood#6a4a30', 'yz', b=.012, tint=np.ones(3)*rand(.8, 1)); bolts([(s*.47, 1.78*math.cos(math.radians(a+q)), 1.78*math.sin(math.radians(a+q))) for q in (4, 26)], .025, IR, (s, 0, 0), False)
            for i in range(8):
                a = i*TAU/8+.2
                beam((s*.42, .2*math.cos(a), .2*math.sin(a)), (s*.42, 1.7*math.cos(a), 1.7*math.sin(a)), .1, .075, WN, (1, 0, 0))
            cyl(.3, .17, (s*.42, 0, 0), WN, axis='x', seg=14); pipe(.32, .28, .05, (s*.53, 0, 0), IR, 18, axis='x')
        for i in range(20):
            a = i*18
            with at(rot=(a, 0, 0)):
                box(.8, .045, .4, (0, 0, 1.5), 'wood#8a6238', (30, 0, 0), b=.008, tint=np.ones(3)*rand(.75, 1)); box(.77, .3, .04, (0, .06, 1.62), 'wood#7a5636', b=.008)
        cyl(.15, 1.95, (-.1, 0, 0), WN, axis='x', seg=14); [pipe(.17, .14, .06, (x, 0, 0), IR, 16, axis='x') for x in (-.75, .75)]
    box(.4, .6, 1.62, (4.29, 0, .01), 'stone#8f8878', b=.03); box(.44, .5, .22, (4.28, 0, 1.6), WN, b=.02)
    # race: stone-lined channel, flowing water, spray
    for s in sides():
        masonry(8.0, .5, w, .25, .6, .3, at_=(3.35+s*.78, 0, 0), rot=(0, 0, -s*90), bev=.04) if s > 0 else masonry(1.8, .5, w, .25, .6, .3, at_=(2.57, -3.1, 0), rot=(0, 0, 90), bev=.04)
    box(.24, 7.96, .47, (4.38, 0, 0), c, b=0); box(.24, 1.76, .47, (2.32, -3.1, 0), c, b=0); box(1.7, 7.9, .08, (3.35, 0, 0), c, b=0); sheet(lambda u, v: (2.6+1.5*u, -4+8*v, .3+.035*math.sin(v*31+u*4)+.02*math.sin(v*70-u*9)+.05*math.exp(-((v-.5)/.1)**2)), 12, 60, 'liquid#3a7488', .03)
    for i in range(20):
        blob(rand(.03, .06), (3.35+rand(-.5, .5), rand(-.6, 1.2), .35), 'gloss#e4f0f2', (1.3, 1, .4), n=.2, sub=1)
    for i in range(18):
        s = -1 if i % 3 == 0 else 1
        y = -3.9+i*.46
        if s < 0 and abs(y) < 2.4:
            continue
        rock(rand(.3, .55), rand(.3, .5), rand(.22, .42), (3.35+s*rand(1.2, 1.35), y, .012), pick('stone#8f8878', 'stone#7f796c'), sub=2)
    tuft(26, .5, .03, .2, at_=(4.75, -2.6, 0)); tuft(26, .55, .03, .2, at_=(4.7, 2.3, 0)); tuft(20, .45, .03, .16, at_=(2.35, -3.6, 0))
    with at(-.1, -2.75, 0):
        with at(.3, 0, .09, (0, 0, 20)):
            lathe([(.1, 0), (.56, 0), (.58, .03), (.58, .15), (.55, .18), (.1, .18), (.1, 0)], m='stone#aaa28f', seg=28); [box(.4, .03, .02, (.33*math.cos(a), .33*math.sin(a), .175), c, (0, 0, math.degrees(a)+15), b=.004) for a in np.arange(8)*TAU/8]
        for i in range(3):
            lathe([(0, 0), (.2, .02), (.24, .22), (.19, .46), (.07, .54), (.12, .62), (0, .63)], (1.35+.42*i, .15-.1*(i % 2), .02), 'plaster#c8b080', 14, (0, 0, i*50), sm=2)


@asset('buildings', 'siege-workshop-yard', MD+' grand-strategy', 'medieval military workshop')
def _():
    thrift(2)
    bed(4.25, .1, ('#5d4a34', '#8a7250'), amp=.03, freq=1.4, clods=150, size=.12)
    T = 'wood#8a6238'
    with at(-1.75, .95, .06):
        W, D, H = 3.4, 3.0, 2.4
        box(W-.1, D-.1, H, m='wood#4a3020', b=0)
        for f in range(4):
            l, o = (W, D/2) if f % 2 == 0 else (D, W/2)
            with at(rot=(0, 0, f*90)):
                n = round(l/.26)
                for i in range(n):
                    x = -l/2+l*(i+.5)/n
                    if f == 0 and abs(x) < .72:
                        continue
                    box(l/n-.012, .05, H+rand(-.03, .02), (x, -o, 0), 'wood#7a5636', (0, 0, rand(-1.5, 1.5)), b=.008, tint=np.ones(3)*rand(.68, 1), grain='z')
                [box(l+.1, .07, .14, (0, -o-.045, z), WN, b=.01) if f else [box(.95, .07, .14, (s*1.21, -o-.045, z), WN, b=.01) for s in sides()] for z in (.35, 2.0)]
        [box(.2, .2, H+.05, (a*W/2, b*D/2, -.02), WN, b=.02) for a in sides() for b in sides()]
        plankdoor(1.2, 2.0, (0, -1.5, .008), n=5)
        for s in sides():
            hull([(a*(W/2+.3), s*b, z) for a in sides() for b, z in ((D/2+.38, H-.36), (D/2+.3, H-.26), (0, H+1.4), (0, H+1.25))], 'straw#7a5f30')
            thatch([(-W/2-.36, s*(D/2+.46), H-.32), (W/2+.36, s*(D/2+.46), H-.32)], [(-W/2-.36, 0, H+1.5), (W/2+.36, 0, H+1.5)], 5, 90, t=.13)
        beam((-W/2-.33, 0, H+1.52), (W/2+.33, 0, H+1.52), .3, .16, 'straw#a08448'); [beam((-W/2-.3+i*.46, -.2, H+1.4), (-W/2-.05+i*.46, .2, H+1.6), .03, .03, 'wood#6b5138', (0, 0, 1)) for i in range(9)]
        for s in sides():
            extr([(-1.5, 0), (1.5, 0), (0, 1.36)], .06, (s*(W/2-.02), 0, H-.02), 'wood#6a4a30', 'yz', b=0); [beam((s*(W/2+.32), b*(D/2+.42), H-.32), (s*(W/2+.32), 0, H+1.5), .06, .15, WN, (0, 1, 0)) for b in sides()]
    # mangonel on the assembly ground
    with at(1.75, .05, .08):
        for s in sides():
            box(.17, 3.3, .22, (s*.6, 0, .28), T, b=.02); box(.15, .17, 1.35, (s*.6, -.1, .5), T, b=.018)
            for y in (-1.05, .85):
                beam((s*.6, y, .45), (s*.6, -.1, 1.7), .12, .12, T, (1, 0, 0))
            for y in (-1.2, 1.2):
                with at(s*.86, y, .33):
                    lathe([(.0, -.05), (.3, -.05), (.33, -.03), (.33, .03), (.3, .05), (0, .05)], m='wood#7a5636', seg=20, axis='x'); pipe(.345, .32, .07, m=IR, seg=20, axis='x', b=0); cyl(.07, .18, m=IR, axis='x', seg=12); [box(.12, .5, .05, (s*0, 0, z), 'wood#6a4630', b=.006) for z in (-.16, .11)]
            for z in (.42, 1.25):
                pipe(.0+.14, .1, .04, (s*.7, -.1, 1.62), IR, 16, axis='x') if z > 1 else None
            bolts([(s*.695, y, .39) for y in (-1.4, -.6, .5, 1.4)], .03, IR, (s, 0, 0))
        for y in (-1.45, .1, 1.45):
            box(1.35, .16, .16, (0, y, .3), T, b=.016)
        box(1.4, .2, .2, (0, -.18, 1.78), T, b=.02); lathe([(.12, -.22), (.17, -.1), (.17, .1), (.12, .22)], (0, -.32, 1.88), 'trim#7a4a30', 14, axis='x')
        for i in range(9):
            torus(.13, .018, (-.36+i*.09, -.1, .62), 'plaster#c0a878', axis='x', seg=12, seg2=5)
        with node('arm', 0, -.1, .62, (38, 0, 0)):
            beam((0, 0, -.15), (0, 0, 2.2), .13, .14, WN, (0, 1, 0)); [pipe(.09, .06, .05, (0, 0, z), IR, 12, b=0) for z in (.5, 1.1, 1.7)]
            with at(0, .02, 2.3, (90, 0, 0)):
                lathe([(0, 0), (.16, .02), (.24, .11), (.27, .2), (.24, .2), (.2, .11), (.14, .05), (0, .04)], (0, 0, -.06), 'wood#6a4630', 20); rock(.34, .34, .32, (0, 0, -.0), 'stone#8f8878', sub=2)
        cyl(.08, 1.5, (0, 1.2, .55), T, axis='x', seg=12); [cyl(.02, .5, (s*.66, 1.2, .3), IR, seg=7) for s in sides()]; tube([(0, 1.2, .63), (0, .9, .9), (0, .8, 1.35)], .018, 'plaster#c0a878', 6, 4)
    # timber stack, shot, bench with tools, grindstone
    for i, (x, z) in enumerate(((0, 0), (.24, 0), (.48, 0), (.12, .2), (.36, .2), (.24, .4))):
        with at(-1.9, -2.2+x, .2+z):
            cyl(.115, 2.6, (0, 0, 0), 'wood#6b5138', axis='x', seg=11, b=0); cyl(.1, 2.64, (0, 0, 0), 'wood#c79a63', axis='x', seg=11, b=0)
    [beam((-1.9+s*1.0, -2.45, .1), (-1.9+s*1.0, -1.45, .1), .1, .1, WN) for s in sides()]
    for i, (x, y, z) in enumerate([(a*.32+b*.16, b*.28, 0) for b in range(3) for a in range(3-b)]+[(a*.32+.16, .1+b*.28, .25) for b in range(2) for a in range(2-b)]):
        rock(.34, .34, .33, (.35+x, 2.0+y, .08+z), pick('stone#8f8878', 'stone#9d978a'), sub=2)
    with at(.15, -2.6, .08, (0, 0, -8)):
        planks(1.4, .55, .06, 3, (0, 0, .72), T); [beam((a*.55, b*.2, 0), (a*.55, b*.12, .72), .09, .07, WN) for a in sides() for b in sides()]
        rod((-.4, .05, .81), (-.05, .12, .81), .018, 'wood#c79a63'); extr([(-.06, 0), (.02, .02), (.02, .1), (-.06, .14)], .03, (-.42, .05, .75), IR, b=.006, rot=(0, 0, 0)); extr([(0, 0), (.45, .02), (.45, .05), (0, .13)], .006, (.1, -.1, .787), 'forged#8a8d92', 'xy', b=0); box(.12, .03, .1, (.06, -.1, .78), WN, b=.01)
    with at(3.3, -1.7, .08, (0, 0, 30)):
        with node('grindstone', 0, 0, .62):
            lathe([(0, -.05), (.3, -.05), (.31, -.03), (.31, .03), (.3, .05), (0, .05)], m='stone#a8a294', seg=26, axis='x'); rod((-.3, 0, 0), (.3, 0, 0), .02, IR); tube([(.3, 0, 0), (.3, 0, -.14), (.4, 0, -.14)], .014, IR, 6, 0)
    [beam((3.3+s*.17, -2.0, .05), (3.3+s*.17, -1.7, .72), .06, .06, T, (1, 0, 0)) or beam((3.3+s*.17, -1.4, .05), (3.3+s*.17, -1.7, .72), .06, .06, T, (1, 0, 0)) for s in sides()]; box(.44, .5, .05, (3.3, -1.7, .28), T)
    rod((3.6, 1.6, 0), (3.6, 1.6, 3.6), .045, WN); sheet(lambda u, v: (3.6-.04-.85*u, 1.6+.07*math.sin(u*6), 3.45-1.2*v-.25*abs(u-.5)*2*(v > .9)*-1), 10, 10, 'trim#a8342a', .012); cask(.27, .66, (-3.45, -1.9, .06)); lantern((-.55, -.72, 2.0))


@asset('buildings', 'granary-raised', MD+' farming-sim', 'medieval food storage barn')
def _():
    thrift(1.5, 32000)
    L_ = 'wood#94704a'
    for x in (-1.55, 0, 1.55):
        for y in (-1.25, 1.25):
            rock(.62, .62, .22, (x, y, -.04), 'stone#7f796c', sub=2); lathe([(0, .05), (.23, .05), (.2, .3), (.15, .72), (0, .72)], (x, y, 0), 'stone#9d978a', 12, soft=25); lathe([(0, .7), (.36, .7), (.43, .76), (.42, .82), (.28, .93), (.1, .97), (0, .97)], (x, y, 0), 'stone#aaa28f', 18, soft=40)
    for y in (-1.25, 1.25):
        beam((-2.3, y, 1.06), (2.3, y, 1.06), .22, .2, WN)
    for i in range(9):
        beam((-2.0+i*.5, -1.75, 1.22), (-2.0+i*.5, 1.75, 1.22), .13, .14, WN)
    planks(4.4, 3.6, .06, 12, (0, 0, 1.3), 'wood#7a5636')
    # hewn logs notched at the corners
    n, h = 9, .245
    box(3.65, 2.85, n*h, (0, 0, 1.36), 'wood#3a2618', b=0)
    for i in range(n):
        for s in sides():
            for ax in (0, 1):
                L = 4.45 if ax == 0 else 3.65
                z = 1.36+h*(i+.5)+(0 if ax else -h*.0)+(.5*h if ax else 0)
                if ax and i == n-1:
                    continue
                spans = [(-L/2, -.62), (.62, L/2)] if ax == 0 and s < 0 and 0 < i < 8 else [(-L/2, L/2)]
                for a, b in spans:
                    l = b-a
                    P = rrect(.17*rand(.94, 1.04), h*1.04, .06, 3)
                    if ax == 0:
                        extr(P, l+rand(-.06, .06), ((a+b)/2, s*1.5, z), L_, 'yz', b=.02, tint=np.ones(3)*rand(.7, 1), grain='x')
                    else:
                        extr(P, l+rand(-.06, .06), (s*1.9, 0, z), L_, 'xz', b=.02, tint=np.ones(3)*rand(.7, 1), grain='y')
    with at(0, -1.52, 1.6):
        [box(.16, .24, 1.75, (s*.62, 0, 0), WN, b=.016) for s in sides()]; plankdoor(1.08, 1.68, (0, -.04, .02), frame=None, n=5)
    # thatched roof with rolled eaves and sewn ridge
    T, z0, H = 'straw#c0a060', 3.5, 2.1
    for s in sides():
        hull([(a*2.38, s*b, z) for a in sides() for b, z in ((2.1, z0-.5), (2.0, z0-.38), (0, H+z0-.12), (0, H+z0-.3))], 'straw#7a5f30')
        thatch([(-2.45, s*2.22, z0-.5), (2.45, s*2.22, z0-.5)], [(-2.45, 0, z0+H+.04), (2.45, 0, z0+H+.04)], 6, 110, t=.15, rag=.12)
        for t in (.35, .75):
            y, z = 2.15*(1-t), z0-.42+(H+.42)*t+.17
            rod((-2.45, s*y, z), (2.45, s*y, z), .026, 'wood#7a5a3a', seg=6)
        extr([(-1.85, 0), (1.85, 0), (0, 1.86)], .08, (s*1.9, 0, z0-.12), 'wood#7a5636', 'yz', b=0); [beam((s*1.95, q*1.8, z0-.12), (s*1.95, 0, z0+1.72), .06, .14, WN, (0, 1, 0)) for q in sides()]
    extr(spline([(-.42, -.3), (-.2, .06), (0, .16), (.2, .06), (.42, -.3), (.3, -.36), (0, -.02), (-.3, -.36)], 3, True), 5.0, (0, 0, z0+H+.0), T, 'yz', b=.03)
    for i in range(11):
        for s in sides():
            rod((-2.3+i*.46, s*.42, z0+H-.22), (-2.3+i*.46+.23*s, 0, z0+H+.19), .02, 'wood#7a5a3a', seg=5)
    # ladder, sacks, spilled grain, ears of wheat, cat-high basket
    for s in sides():
        beam((s*.27, -2.65, 0), (s*.27, -1.78, 1.45), .07, .06, 'wood#8a6238')
    for i in range(6):
        t = (i+.6)/6.3
        rod((-.33, -2.65+.87*t, 1.45*t), (.33, -2.65+.87*t, 1.45*t), .024, 'wood#a87a48', seg=8)
    for x, y, k in ((1.5, -2.05, 1), (1.95, -1.85, .85), (1.62, -2.5, .7)):
        lathe([(0, 0), (.24*k, .02), (.3*k, .25*k), (.24*k, .52*k), (.08*k, .62*k), (.15*k, .72*k), (0, .73*k)], (x, y, 0), 'plaster#c8b080', 18, sm=2, flute=(5, .05)); torus(.09*k, .016, (x, y, .62*k), 'wood#7a5a3a', seg=12, seg2=5)
    with at(-1.5, -2.1, 0):
        for i in range(34):
            a, r = rand(0, TAU), .1*math.sqrt(rand())
            e = np.array([math.cos(a), math.sin(a)]); tube([(e[0]*r, e[1]*r, 0), (e[0]*r*.7, e[1]*r*.7, .4), (e[0]*(r*2+.05), e[1]*(r*2+.05), .82)], .008, 'straw#c8a850', 4, 2); ball(.022, (e[0]*(r*2+.055), e[1]*(r*2+.055), .88), 'straw#d8b04a', s=(1, 1, 3), seg=6, rows=5)
        torus(.1, .02, (0, 0, .42), 'wood#7a5a3a', seg=14, seg2=5)


@asset('buildings', 'well-roofed-stone', MD+' life-sim', 'village water well')
def _():
    thrift(1.3)
    cobbles(3.2, 3.2, (0, 0, 0), 'stone#8a8478', .3, .07, inside=lambda x, y: .85 < math.hypot(x, y) < 1.55)
    for k in range(5):
        n = 13
        for i in range(n):
            a = TAU*(i+.5*(k % 2))/n
            p, q = math.degrees(a)+1.0, math.degrees(a)+360/n-1.0
            r1 = .97+rand(-.02, .03)
            extr(np.vstack([arc(r1, p, q, 4), arc(.7, q, p, 4)]), .185, (0, 0, k*.19), 'stone'+('#8d8778', '#9a9484', '#7f7a6c', '#a49d8c')[int(rand(0, 4))], 'xy', b=.022)
    for i in range(9):
        p, q = i*40+.8, i*40+39.2
        extr(np.vstack([arc(1.05, p, q, 6), arc(.64, q, p, 6)]), .1, (0, 0, .95), 'stone#aaa28f', 'xy', b=.025, tint=np.ones(3)*rand(.85, 1))
    cyl(.7, .03, (0, 0, .4), 'liquid#2a5468', seg=28)
    for i in range(7):
        a = i*2.1+.4
        blob(rand(.1, .18), (.96*math.cos(a), .96*math.sin(a), rand(.02, .5)), 'leaf#6a7f3a', (1, 1, .7), n=.3, freq=6, sub=2); tuft(12, .22, .014, .06, at_=(1.15*math.cos(a), 1.15*math.sin(a), 0))
    for s in sides():
        box(.15, .15, 1.75, (s*.86, 0, 1.03), WN, b=.018); [beam((s*.86, q*.42, 1.06), (s*.86, q*.04, 1.6), .08, .09, WN, (1, 0, 0)) for q in sides()]; beam((s*.86, -.72, 2.72), (s*.86, .72, 2.72), .12, .13, WN); [beam((s*.86, q*.05, 2.2), (s*.86, q*.5, 2.68), .08, .08, WN, (1, 0, 0)) for q in sides()]
        box(.2, .13, .16, (s*.86, 0, 1.76), 'wood#6a4630', b=.012); beam((s*.86, 0, 2.7), (s*.86, 0, 3.4), .1, .1, WN, (0, 1, 0)); nails([(s*.86, -.08, z) for z in (1.2, 1.5, 2.3)], .02, IR)
    with node('winch', 0, 0, 1.84):
        cyl(.1, 1.45, m='wood#8a6238', axis='x', seg=18); [pipe(.11, .09, .04, (s*.62, 0, 0), IR, 18, axis='x') for s in sides()]; tube([(.72, 0, 0), (1.08, 0, 0), (1.08, 0, .27), (1.08, 0, .27), (1.32, 0, .27)], .02, IR, 8, 0); lathe([(.026, 0), (.034, .05), (.03, .17), (0, .18)], (1.13, 0, .27), 'wood#a87a48', 12, (0, 90, 0))
        tube([(-.3+.6*t, .117*math.cos(t*TAU*14), .117*math.sin(t*TAU*14)) for t in np.linspace(0, 1, 170)], .016, 'rope', 6, 0)
    rope([(.02, -.117, 1.84), (.02, -.117, 1.42)], .016)
    with at(.02, -.117, 1.02):
        lathe([(0, .02), (.13, .02), (.135, 0), (.145, 0), (.19, .3), (.175, .3), (.15, .06), (0, .06)], m='wood#8a6238', seg=24, flute=(12, .012)); [pipe(.142+.047*t+.009, .13+.047*t, .028, (0, 0, .3*t), IR, 22, b=0) for t in (.12, .78)]; cyl(.17, .02, (0, 0, .2), 'liquid#2a5468', seg=18, b=0); tube([(-.185, 0, .26), (-.12, 0, .38), (0, 0, .43), (.12, 0, .38), (.185, 0, .26)], .01, IR, 7, 4); torus(.03, .009, (0, 0, .45), 'rope', axis='y', seg=12, seg2=5)
    gable2(2.0, 1.55, .82, (0, 0, 2.72), 'clay#8a4a36', None, .2, .03, tw=.19, th=.23, rafters=5)
    for s in sides():
        for i in range(8):
            y = -.7+i*.2
            extr([(y-.095, 0), (y+.095, 0), (y+.095, max(.02, (.78-abs(y+.095))*1.04)), (y-.095, max(.02, (.78-abs(y-.095))*1.04))], .03, (s*.95, 0, 2.74), 'wood#8a6238', 'yz', b=.005, tint=np.ones(3)*rand(.75, 1))
    with at(.95, -1.05, .06, (0, 0, 25)):
        lathe([(0, .02), (.12, .02), (.13, 0), (.17, .26), (.155, .26), (.135, .05), (0, .05)], m='wood#a87a48', seg=22, flute=(11, .012)); [pipe(.135+.04*t+.008, .12+.04*t, .025, (0, 0, .26*t), IR, 20, b=0) for t in (.15, .8)]; tube([(-.16, 0, .22), (-.11, -.09, .19), (0, -.18, .12), (.11, -.09, .19), (.16, 0, .22)], .008, IR, 6, 4)
