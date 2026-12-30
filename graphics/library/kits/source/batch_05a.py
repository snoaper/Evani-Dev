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
@asset('nature', 'hex-tile-grassland', HX, 'tile terrain hexagon meadow')
def _():
    z = hextile()
    for i in range(16):
        x, y = inhex(.85)
        tuft(9, .12, .016, .03, at_=(x, y, z))
    for i in range(9):
        x, y = inhex(.8)
        ball(.022, (x, y, z+.05), 'leaf'+pick('#f4e06a', '#ffffff', '#e88aa0'), s=(1, 1, .6), seg=7, rows=4)
    rock(.18, .15, .1, (.4, -.3, z), sub=2)


@asset('nature', 'hex-tile-forest', HX, 'tile terrain hexagon trees woods')
def _():
    z = hextile('leaf#4f8a3a')
    for x, y, h in ((-.5, .1, .85), (-.15, .45, 1.0), (.3, .2, .9), (.55, -.2, .7), (.05, -.15, .8), (-.35, -.4, .65), (.25, -.55, .72), (.6, .3, .6), (-.7, -.1, .5)):
        conifer(x, y, z, h*rand(.9, 1.1), pick('#2f5f35', '#38703c', '#27532f'))


@asset('nature', 'hex-tile-mountain', HX, 'tile terrain hexagon peak snow')
def _():
    z = hextile('stone#7f8078', 'stone#5f5c56')
    for x, y, r, h in ((0, .12, .58, 1.25), (-.45, -.2, .38, .72), (.42, -.18, .4, .8)):
        n = 9
        k = [rand(.8, 1.15) for _ in range(n)]
        A = [np.array([math.cos(i*TAU/n)*r*k[i], math.sin(i*TAU/n)*r*k[i], 0]) for i in range(n)]
        top = np.array([0, 0, h])
        ts = [rand(.5, .68) for _ in range(n)]
        B = [a+(top-a)*t for a, t in zip(A, ts)]
        with at(x, y, z-.01):
            emit(np.array(A+B), [f for i in range(n) for f in ((i, (i+1) % n, n+(i+1) % n), (i, n+(i+1) % n, n+i))], 'stone#77766f', soft=5)
            emit(np.array(B+[top]), [(i, (i+1) % n, n) for i in range(n)], 'snow', soft=5)
    for i in range(5):
        x, y = inhex(.82)
        rock(.16, .14, .1, (x, y if y < -.3 else -abs(y)*.6-.3, z), sub=1)


@asset('nature', 'hex-tile-water', HX, 'tile terrain hexagon ocean sea')
def _():
    hextile('sand#c8b080', 'soil#7a6a50', .14)
    extr(circ(.985, 6), .07, (0, 0, .13), 'liquid#3f8fc0', 'xy', b=.01)
    for i in range(6):
        x, y = inhex(.62)
        tube([(x-.16, y, .2), (x-.06, y+.025, .206), (x+.04, y, .2), (x+.14, y+.025, .204)], [.003, .01, .01, .003], 'snow', 6, 3, flat=.6)
    for i in range(3):
        rock(.16, .14, .16, (.45+.1*i, .3-.13*i, .13), 'stone', sub=2)


@asset('nature', 'hex-tile-desert', HX, 'tile terrain hexagon dunes sand cactus')
def _():
    z = hextile('sand#dcb878', 'sandstone')
    for x, y, a, l in ((-.3, .3, 15, .5), (.2, -.05, 25, .55), (-.35, -.35, 10, .42)):
        with at(x, y, z-.01, (0, 0, a)):
            loft([[(u*l, -.2*k, 0), (u*l, .02*k, .15*k), (u*l, .1*k, 0)] for u, k in ((-1, .06), (-.5, .75), (0, 1.1), (.5, .75), (1, .06))], 'sand#dcb878', sm=3)
    for x, y, h in ((.52, .3, .42), (.4, -.5, .3)):
        tube([(x, y, z), (x, y, z+h)], .05, 'leaf#5f8f4a', 10, 0); ball(.05, (x, y, z+h), 'leaf#5f8f4a', seg=10, rows=6)
        for s in sides():
            tube([(x, y, z+h*(.4+.1*s)), (x+s*.1, y, z+h*(.42+.1*s)), (x+s*.11, y, z+h*(.8+.1*s))], .03, 'leaf#5f8f4a', 8); ball(.03, (x+s*.11, y, z+h*(.8+.1*s)), 'leaf#5f8f4a', seg=8, rows=5)


@asset('nature', 'hex-tile-farmland', HX+' farming-sim', 'tile terrain hexagon crops field')
def _():
    z = hextile('soil#6a4a30')
    for i in range(9):
        y = -.68+i*.17
        w = (1-abs(y)*.577)*.93
        box(2*w-.02, .07, .035, (0, y, z), 'soil#5a3e28', b=.015)
        n = int(w*16)
        for j in range(n):
            x = -w+.06+(2*w-.12)*j/(n-1)
            if i < 5:
                tuft(4, .2, .012, .012, 'straw#e0b84a', (x, y, z+.03), .25, ('#c89a3a', '#f0d070'), 2)
            elif j % 2:
                ball(.05, (x, y, z+.05), 'leaf#6fa84a', s=(1, 1, .75), seg=9, rows=5)


@asset('nature', 'hex-tile-village', HX+' city-builder', 'tile terrain hexagon houses town')
def _():
    z = hextile()
    extr([(-.12, -.84), (.12, -.84), (.1, .84), (-.1, .84)], .012, (0, 0, z-.004), 'soil#a08a68', 'xy', b=0)
    for x, y, a, c, w in ((-.48, .28, 90, '#a5513a', .4), (.48, .35, -90, '#4f6a7a', .36), (-.45, -.35, 90, '#8a5a3a', .34), (.5, -.25, -90, '#a5513a', .42)):
        with at(x, y, z, (0, 0, a)):
            box(w, .3, .22, m='plaster', b=.004); gable(w, .3, .18, (0, 0, .22), 'tile'+c, 'plaster', .04, .025)
            box(.07, .01, .13, (0, -.152, 0), 'walnut')
            for s in sides():
                box(.06, .01, .06, (s*w*.32, -.151, .1), 'glow#ffcf7a*.7')
            box(.05, .05, .18, (w*.25, .06, .3), 'brick')
    cyl(.08, .07, (0, .05, z), 'stone'); cyl(.06, .01, (0, .05, z+.065), 'liquid')
    for s in sides():
        rod((s*.065, .05, z+.06), (s*.065, .05, z+.18), .008, 'walnut', seg=5)
    gable(.16, .12, .06, (0, .05, z+.18), 'tile#8a5a3a', None, .01, .012)
    for x, y in ((.05, .6), (-.2, -.65), (.75, .05)):
        conifer(x+.1, y, z, .38)


@asset('nature', 'hex-tile-castle', HX+' grand-strategy', 'tile terrain hexagon fortress keep')
def _():
    z = hextile()
    lathe([(0, 0), (.8, 0), (.62, .14), (0, .16)], (0, 0, z-.01), 'leaf#5f9a3a', 24, flute=(5, .05))
    z += .14
    for i in ring(6, .5, 30):
        cyl(.1, .42, (0, 0, -.05+z), 'stone', seg=12); lathe([(.135, 0), (0, .2)], (0, 0, z+.37), 'tile#3f5a8a', 12)
    a = circ(.5, 6, start=30)
    for i in range(6):
        p, q = a[i], a[(i+1) % 6]
        beam((*p, z+.1), (*q, z+.1), .06, .28, 'stone#9a978e')
        for k in range(1, 5):
            c = p+(q-p)*k/5
            box(.05, .05, .05, (c[0], c[1], z+.235), 'stone#9a978e')
    box(.34, .34, .62, (0, .05, z), 'stone'); merlons(.4, .4, z+.62, 4, .055)
    pass
    box(.12, .02, .2, (0, -.435, z), 'walnut')
    rod((0, .05, z+.6), (0, .05, z+1.0), .01, 'walnut'); sheet(lambda u, v: (.2*u, .05+.015*math.sin(u*6), z+.86+.12*v), 6, 1, 'cloth#c8302a', .006)


@asset('nature', 'hex-tile-swamp', HX, 'tile terrain hexagon marsh bog')
def _():
    z = hextile('leaf#5a6a3a', 'soil#4a3f2c')
    for x, y, r in ((-.3, .25, .36), (.35, -.15, .4), (-.3, -.45, .25)):
        cyl(r, .015, (x, y, z-.006), 'liquid#4f5a30', seg=22)
        for i in range(3):
            cyl(.055, .008, (x+rand(-.2, .2)*r*2, y+rand(-.2, .2)*r*2, z+.007), 'leaf#7a9a4a', seg=12)
    for x, y, h in ((.05, .42, .75), (.68, .22, .55), (-.68, -.12, .5)):
        with at(x, y, z-.02):
            branches(h, .05, 1, 5, m='bark#5a5044', spread=62, up=.4)
    for i in range(12):
        x, y = inhex(.84)
        tuft(7, .24, .013, .03, at_=(x, y, z), tint=('#4a5a2a', '#9aa05a')); rod((x, y, z), (x, y, z+.22), .004, 'leaf#6a7a3a', seg=4); cyl(.011, .07, (x, y, z+.2), 'soil#5a3a22', seg=7)


@asset('nature', 'hex-tile-snow', HX, 'tile terrain hexagon tundra ice winter')
def _():
    z = hextile('snow', 'stone#8a97a5', .24, .1)
    for x, y, h in ((-.45, .25, .7), (.1, .5, .8), (.5, .1, .6), (-.6, -.25, .5)):
        conifer(x, y, z, h, '#3f6a5a')
        for i in range(3):
            lathe([(0, h*.12), (h*(.215-.045*i), h*.045), (h*.02, h*.365), (0, h*.39)], (x, y, z+h*(.2+.22*i)+.018), 'snow', 9, flute=(5, .06))
    extr(spline([(-.2, -.5), (.15, -.62), (.5, -.45), (.45, -.2), (.1, -.12), (-.15, -.25)], 4, True), .02, (0, 0, z-.012), 'gloss#a8d4e8', 'xy', b=.004)
    for x, y in ((.2, .1), (-.2, -.05), (.72, -.1)):
        blob(.1, (x, y, z+.01), 'snow', (1.4, 1, .5), n=.05, sub=2)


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
    head(tuple(c), g, 1.24, brow=1.55, jaw=1.45, cheek=1.2, nose=1.35, ears='point', age=1.2, glow=None, eye=('gloss#e8d28a', 'gloss#8a2a10'), tint=tn, lid=dk, mouth='#3f4a2a', extra=tusk, wide=1.06)
    for s in sides():
        tube([tuple(c+np.array([s*.03, -.094, -.073])*1.24), tuple(c+np.array([s*.037, -.116, -.055])*1.24), tuple(c+np.array([s*.035, -.113, -.017])*1.24)], [.0125, .0105, .001], 'ivory', 9)
        J['a'] = J['arms'][0 if s < 0 else 1][3]
    # topknot and braids
    ball(.082, tuple(c+[0, .035, .1]), 'strap#1a1512', s=(.62, 1.15, .72), seg=18, rows=12, lo=5)
    tube([tuple(c+[0, .05, .15]), tuple(c+[0, .1, .22]), tuple(c+[0, .19, .16]), tuple(c+[0, .22, .0])], [.03, .036, .032, .006], 'strap#1a1512', 9)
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
    head(tuple(c), g, .98, brow=1.1, jaw=.86, cheek=.8, nose=.7, eye=('gloss#d8d2a8', 'gloss#8f9a80'), ears='round', age=2.4, sunk=.004, tint=tn, lid='#5a4a4a', mouth='#6a5548', gape=.011, bump=lambda p: .0022*smooth(p, 60, 5))
    for i in range(7):
        x = (i-3)*.0062
        lathe([(.003, 0), (.0024, .004), (.0008, .0072)], tuple(c+[x, -.0935+abs(x)*.25, -.0585]), 'ivory#b8a878', 6, (180, 0, 0))
        if i not in (2, 5):
            lathe([(.003, 0), (.0024, .004), (.0008, .006)], tuple(c+[x, -.0895+abs(x)*.25, -.0765]), 'ivory#b8a878', 6)
    with at(*(c+[.043, -.052, .09])):
        sculpt([((0, 0, 0), None, (.026, .026, .018), 0, '#6a1c18'), ((.008, -.006, .006), None, (.013, .014, .01), 0, '#a89a7a')], .004, 36, 'gloss', bump=lambda p: .0024*smooth(p, 160, 3), rot=(35, 25, 0))
    for i in range(110):
        a, e = i*2.39996, .2+1.2*(i/110)
        d = np.array([math.cos(a)*math.cos(e), math.sin(a)*math.cos(e)*1.2, math.sin(e)])
        if d[1] < -.55 or (d[0] > .2 and d[1] < 0):
            continue
        o = c+[0, .018, .04]+d*[.07, .088, .077]
        tube([tuple(o), tuple(o+d*.018+[0, .006, -.006]), tuple(o+d*.022+[0, .012, -.05*rand(.4, 1.3)])], [.0055, .0045, .0006], 'strap#2c241c', 4, 2)
    boot(J['legs'][0][0], -1, 'strap#3a3028', 1., .17); boot(J['legs'][1][0], 1, 'strap#3a3028', 1., .17)


@asset('creatures', 'werewolf-howling', MON+' survival-horror', 'monster wolf enemy beast')
def _():
    thrift(2)
    f, dk, lt = '#55504f', '#2c292a', '#8a7f74'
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
        sculpt(P, .026, 170, 'pelt', bump=fr, tint=tn)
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
    # mane and tufts of guard hair
    for i in range(150):
        t = i/150
        a = i*2.39996
        z = 1.1+.62*t
        r = np.interp(z, [1.1, 1.3, 1.45, 1.6, 1.72], [.13, .19, .2, .125, .1])
        d = np.array([math.sin(a), math.cos(a)*.8+.25, 0])
        if d[1] < -.42 and z < 1.45:
            continue
        p = np.array([r*math.sin(a)*1.02, r*.72*math.cos(a)-.01, z])*h
        l = rand(.08, .15)
        tube([tuple(p-d*.02), tuple(p+d*.035+[0, 0, -l*.35]), tuple(p+d*.045+[0, 0, -l])], [.017, .014, .001], 'pelt'+pick(f, dk, '#6b6360'), 5, 3, flat=.5)
    for i, s in enumerate(sides()):
        p, d, e, a = hands[i]
        hand(p, d, (-s*.3, -.9, .2), s, dk, 1.45, .5, 'pelt', 'gloss#17130f', spread=.24, clawl=.05)
        for j in range(16):
            q = e+(p-e)*(j/16)*.85
            t = np.array([s*math.cos(j*2.4)*.6, .8, math.sin(j*2.4)*.4])
            tube([tuple(q), tuple(q+t*.05), tuple(q+t*.06+d*.075)], [.022, .015, .001], 'pelt'+pick(f, dk), 5, 3, flat=.5)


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
    out, inn = 'weave#141217', 'weave#8f1424'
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
            pipe(.0445, .036, .055, (0, 0, .012), 'weave'+out[5:], seg=22); torus(.0445, .0032, (0, 0, .064), 'gold', seg=24, seg2=6); torus(.044, .0035, (0, 0, .014), 'gold', seg=24, seg2=6)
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
    head(tuple(c), sk, .99, brow=1.15, jaw=.88, cheek=1.15, nose=1.02, eye=('gloss#efe6e0', 'glow#e01a20*1.1'), ears='point', age=1.0, lid='#8a6a70', mouth='#a86a6a', gape=.0025, tint=lambda V, C: C*(1-.28*np.exp(-(((np.abs(V[:, 0])-.032)/.02)**2+((V[:, 2]-.004)/.016)**2))*(V[:, 1] < -.05))[:, None])
    for s in sides():
        lathe([(.0032, 0), (.002, .006), (0, .013)], tuple(c+[s*.0115, -.094, -.056]), 'white', 8, (180, 0, 0))
        tube([tuple(c+[s*.012, -.0915, .035]), tuple(c+[s*.032, -.092, .044]), tuple(c+[s*.056, -.074, .046])], [.0028, .0045, .0012], 'weave#141014', 7, 4)
    hr = '#17131a'
    sculpt([((0, .03, .06), None, (.081, .098, .083), 0), ((0, .06, -.0), None, (.072, .062, .09), 0), *[((s*.069, -.02, .03), None, (.013, .026, .03), 0) for s in sides()]], .012, 110, 'weave'+hr, at_=tuple(c), cuts=[((0, -.15, .0), None, (.066, .1, .082), .004), *[((s*.05, -.105, .075), None, (.034, .05, .045), .004) for s in sides()]],
           bump=lambda p: .0022*np.sin(p[..., 0]*320+5*np.sin(p[..., 1]*20)), clip=[((0, -.03, -.045), (0, -.8, -.5))])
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
        P = [((0, .02, .04), None, (.084, .095, .085), 0, k), ((0, -.025, -.025), None, (.07, .064, .085), 0, k), ((0, -.04, -.085), None, (.064, .05, .036), 0, k), ((0, -.088, -.105), None, (.03, .018, .02), 0, k), ((-.05, -.08, .058), (.05, -.08, .058), .015, .015, dk), ((-.03, -.088, .068), (.03, -.088, .068), .013, .013, dk),
             ((0, -.095, -.018), (0, -.112, -.033), .012, .02, k), ((0, -.084, -.062), None, (.034, .018, .018), 0, k), ((-.03, -.094, -.0605), (.03, -.094, -.0605), .0055, .0055, '#8a4a40'), ((-.026, -.093, -.081), (.026, -.093, -.081), .0075, .0075, '#8a4a40')]
        for s in sides():
            P += [((s*.05, -.062, -.022), None, (.026, .022, .02), 0, k), ((s*.018, -.1, -.034), None, (.011, .012, .009), 0, k), ((s*.058, -.015, -.075), None, (.02, .03, .028), 0, k)]
        sculpt(P, .01, 110, 'skin', cuts=[((0, -.112, .018), None, (.036, .036, .027), .006), ((-.031, -.102, -.07), (.031, -.102, -.07), .0035, .0035, .002)]+[((s*.0095, -.123, -.043), None, (.0052, .006, .005), .002) for s in sides()]+[((-.045, -.09, .092+.012*i), (.045, -.09, .092+.012*i), .0012, .0012, .005) for i in range(2)], tint=tn)
        ball(.0295, (0, -.069, .017), 'gloss#f1ead8', seg=30, rows=20); ball(.0155, (0, -.0875, .017), 'gloss#c8862a', s=(1, .75, 1), seg=26, rows=14); ball(.0078, (0, -.0958, .017), 'gloss#0e0a08', s=(1, .5, 1), seg=18, rows=10)
        for i in range(12):
            a = i*2.4
            u = np.array([math.cos(a), 0, math.sin(a)])
            n = lambda f: tuple(np.array([0, -.069, .017])+.0299*unit(np.array([u[0]*f, -1, u[2]*f])))  # noqa: E731
            tube([n(1.25), n(.95+.1*(i % 2)), n(.72)], [.0007, .0005, .0002], 'gloss#b04038', 5, 3)
        for z, m_, hh in ((1, k, .021), (-1, k, .015)):
            tube([(.034*math.cos(t), -.084-.014*math.sin(t), .016+z*hh*math.sin(t)) for t in np.linspace(0, math.pi, 13)], [.004, .0075, .0085, .0075, .004], 'skin'+dk, 10, 0)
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
                with at(rot=(0, 90, 0)):
                    lathe([(.028, 0), (.02, .03), (0, .11)] if z < -1.2 else [(.016, 0), (.012, .01), (0, .014)], (-z*0, 0, 0), 'iron', 8, (0, 0, 0)) if False else None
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
            lathe([(0, 0), (r*.7, .004), (r, .022), (r*.93, .034), (r*.5, .046), (0, .05)], m='food#c8803a', seg=22, s=None) if False else lathe([(0, 0), (r*.7, .004), (r, .022), (r*.93, .034), (r*.5, .046), (0, .05)], m='food#c8803a', seg=22)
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
            ball(.0495, tuple(tip+[0, .006, .003]), 'gloss'+c, seg=22, rows=13, lo=15, rot=(12, 0, 0)); ball(.0485, tuple(tip+[0, .006, -.002]), 'gloss'+dk, seg=22, rows=13, hi=-28, rot=(-14, 0, 0))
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
        box(.05, .02, .09, (w*.4, -t*.6, h*.46), 'black', b=.005)
        for i in range(louvres):
            box(w*.62, .02, .022, (-w*.04, -t*.55, h*(.2+.6*i/max(1, louvres-1))), 'black', (-28, 0, 0), b=.002)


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
            extr(np.c_[q[:, 0], q[:, 1]], 1.0, m=Y_, plane='xy', b=.07); extr(np.c_[q[:, 0], q[:, 1]]*1.012, .12, (0, 0, .1), 'black', 'xy', b=.02)
            for s in sides():
                torus(.06, .016, (s*.7, .45, 1.0), 'darksteel', axis='y', seg=20, seg2=8)
            grille(.7, .42, (0, 1.01, .36), (0, 0, 180), 7)
        # engine house, side doors, walkway, tanks
        box(2.3, .95, .92, (0, .98, .2), Y_, b=.05); box(1.9, .8, .07, (0, .98, 1.12), Y_, b=.025)
        for i in range(5):
            box(1.5, .05, .03, (0, .72+i*.13, 1.185), 'black', b=.008)
        for s in sides():
            hatch(.82, .72, (s*1.155, .98, .28), (0, 0, s*90), Y_, 6)
        box(.95, 1.35, .62, (.68, -.2, .2), Y_, b=.045); hatch(.78, .42, (.68, -.885, .28), m=Y_); box(.8, 1.1, .02, (.68, -.2, .82), 'darksteel', b=0)
        for i in range(9):
            box(.7, .03, .012, (.68, -.65+i*.11, .84), 'steel', b=0)
        cyl(.07, .05, (.9, .2, .82), 'black', seg=18); rails([(1.13, -.8, .82), (1.13, .4, .82)], .019, Y_, h=.62); rails([(.28, .55, 1.12), (1.1, .55, 1.12), (1.1, 1.4, 1.12)], .016, Y_, h=.42, mid=False)
        exhaust((.62, 1.22, 1.15), .045, .5)
        cab(1.02, 1.55, 1.75, (-.7, -.26, .22), Y_, roof='body#d89214', sill=.33); mirror((-1.2, -.98, 1.0), (-1.42, -1.12, 1.62)); beacon((-.7, .22, 2.02), .06)
        ladder((-1.24, -.5, -.42), (-1.24, -.5, .16), .42, 3, GM, .018, (0, 1, 0))
        for s in sides():
            box(.05, .62, .5, (.1+s*.23, -.85, .16), Y_, b=.012); lamp((.68+s*.22, -.91, .73), .055, square=True)
        text('X340', .17, (1.178, .98, .02), 'black', (0, 0, 90), t=.012)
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
        hoses([(.0, -.1, .15), (0, -.8, 1.08), (0, -1.5, 1.72), (0, -2.1, 1.8), (0, -2.75, 1.6)], 4, .045); text('TITAN', .17, (.186, -1.75, 1.42), 'black', (0, -14, 90), t=.01)
    with node('stick', .1, -3.72, 2.74):
        P = [(-.02, .62), (.13, .56), (.21, .1), (.14, -.35), (-.0, -2.05), (-.16, -2.05), (-.26, -.1), (-.2, .3)]
        extr(spline(P, 3, True), .28, m=Y_, plane='yz', b=.018)
        for s in sides():
            extr(inset(spline(P, 3, True), .05), .012, (s*.145, 0, 0), 'body#d89214', 'yz', b=.003)
            for z in (-.0, -1.95):
                cyl(.1, .04, (s*.16, 0 if z == 0 else -.08, z), 'darksteel', axis='x', seg=20); bolts([(s*.18, (0 if z == 0 else -.08), z)], .03, n=(s, 0, 0))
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
        hatch(.68, .5, (s*.565, -1.08, 1.08), (0, 0, s*90), Y_, 6); hatch(.62, .5, (s*.565, -.36, 1.08), (0, 0, s*90), Y_, 4); lamp((s*.44, -1.58, 2.02), .085, guard=True); rod((s*.44, -1.55, 1.9), (s*.44, -1.53, 2.0), .02, 'black')
    text('DOZER', .12, (.572, -.72, .93), 'black', (0, 0, 90), t=.01)
    exhaust((.3, -.75, 1.84), .055, .75); cyl(.085, .18, (-.28, -.9, 1.84), 'black', seg=20); lathe([(.05, 0), (.12, .04), (.12, .1), (0, .14)], (-.28, -.9, 2.0), 'black', 22)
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
                tyre(1.05, .74 if y < 0 else 1.08, rim=Y_, side=s, hub=.5, tread='lug', n=20, nuts=14)
            if y < 0:
                ram((s*1.0, y+.35, 1.2), (s*1.0, y+.3, 2.2), .11)
    # nose: bonnet, radiator, bumper, decks and stairs
    box(2.5, 1.5, 1.05, (0, -2.65, 1.42), Y_, b=.07); grille(1.7, 1.0, (0, -3.43, 1.46), n=10, m='darksteel', frame='black', t=.05); box(3.5, .34, .42, (0, -3.42, .92), GM, b=.05); hazard(3.3, .12, (0, -3.6, 1.06), n=22)
    box(4.1, 1.95, .12, (0, -2.58, 2.5), Y_, b=.03); box(4.0, 1.85, .012, (0, -2.58, 2.62), 'darksteel', b=0)
    for i in range(12):
        box(3.86, .03, .012, (0, -3.42+i*.153, 2.631), GM, b=0)
    for s in sides():
        box(.08, 1.5, .5, (s*1.95, -2.5, 2.05), Y_, b=.02); beam((s*1.24, -3.0, 1.7), (s*1.9, -3.1, 2.48), .1, .1, GM)
        for x in (1.02, 1.32):
            lamp((s*x, -3.62, 1.68), .105); lamp((s*x, -3.62, 1.36), .105)
        text('770', .3, (s*1.265, -2.62, 1.75), 'black', (0, 0, s*90), t=.012)
    rails([(.2, -3.48, 2.62), (1.98, -3.48, 2.62), (1.98, -1.7, 2.62)], .026, h=.95); rails([(-1.98, -1.7, 2.62), (-1.98, -3.48, 2.62), (.2, -3.48, 2.62)], .026, h=.95)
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
            pipe(.38, .355, .07, (s*.98, y, 1.1), 'black', 28, axis='y')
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
            beam((-1.6, .1-i*.75, .16-i*.053), (1.6, .1-i*.75, .16-i*.053), .16, .16, GM)
        for i in range(4):
            beam((-1.2+i*.8, -4.95, 1.86), (-1.2+i*.8, -6.3, 2.05), .12, .07, Y_)
        hazard(3.5, .13, (0, -6.41, 1.92), n=20)
    for i in range(30):
        a, k = i*2.4, math.sqrt(i/30)
        x, y = 1.25*k*math.cos(a), .75+2.0*k*math.sin(a)
        d = rand(.5, 1.0)*(1.1-.4*k)
        rock(d*1.1, d, d*.8, (x, y, 3.0-.65*k*k+.12*(y > 1)), pick('stone#7a6a58', 'stone#6d5f50', 'stone#86755f'), (rand(-20, 20), rand(-20, 20), rand(0, 90)), sub=2)
    V = blob(1.0, (0, .8, 2.45), 'soil#6b5a48', (1.52, 2.35, .8), n=.06, freq=5, sub=4)


@asset('vehicles', 'cement-mixer-truck', CON, 'construction concrete lorry')
def _():
    thrift(3.5)
    r = 'body#d4502a'
    for s in sides():
        box(.14, 7.3, .28, (s*.42, .1, .78), GM, b=.015)
    for y in (-3.2, -2.0, -.4, .6, 1.9, 3.2):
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
                extr(np.vstack([q, q[::-1]*.955]), .5 if y > 0 else .34, (s*(1.0 if y > 0 else 1.05), y, .52), 'black', 'yz', b=.006)
    # cab-over with real glazing
    with at(0, -2.78, .8):
        hullc = lambda: loft([[(x*1.17, y, z) for x, y in ((-1, -.86), (1, -.86), (1, .84), (-1, .84))] for z in (.0, 1.0)]+[[(x*w, y0 if y < 0 else .84, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w, y0 in ((1.05, 1.17, -.86), (1.86, 1.08, -.66), (2.02, 1.0, -.52))], r, soft=30)  # noqa: E731
        carve(hullc, lambda: box(2.04, 1.5, 1.72, (0, .0, .12), 'black', b=.03), lambda: extr([(-1.02, 1.08), (1.02, 1.08), (.94, 1.78), (-.94, 1.78)], .7, (0, -.75, 0), 'black'),
              lambda: extr([(-.66, 1.06), (.42, 1.06), (.42, 1.76), (-.5, 1.76)], 4, m='black', plane='yz'), lambda: box(4, .72, .55, (0, .16, -.35), 'black'))
        hull([(x*a, y, z) for x in sides() for a, y, z in ((1.03, -.85, 1.06), (.95, -.665, 1.8), (1.03, -.835, 1.06), (.95, -.65, 1.8))], 'glass#8fb4c0')
        for s in sides():
            hull([(s*(a+e), y, z) for e in (0, .012) for a, y, z in ((1.15, -.66, 1.06), (1.15, .42, 1.06), (1.085, .42, 1.77), (1.085, -.5, 1.77))], 'glass#8fb4c0'); beam((s*1.16, -.3, 1.06), (s*1.1, -.26, 1.77), .03, .04, 'black', (0, 1, 0))
            for y in (-.7, .46):
                box(.012, .014, .98, (s*1.172, y, .06), 'black', b=0)
            box(.03, .16, .035, (s*1.185, .3, .82), 'black', b=.008); box(.3, .36, .04, (s*1.02, -.05, -.2), GM); box(.3, .3, .04, (s*1.02, -.05, -.45), GM)
            tube([(s*1.18, .54, .4), (s*1.24, .56, .6), (s*1.24, .56, 1.5), (s*1.16, .56, 1.65)], .014, 'chrome', 8)
            mirror((s*1.12, -.62, 1.75), (s*1.36, -.85, 1.68), .2, .46); lamp((s*.88, -.86, .2), .12, square=True); box(.12, .04, .1, (s*1.1, -.86, .36), 'glow#ff9a1a', b=.01)
            seat((s*.5, .2, .55), .46, h=.62); beam((s*.3-.25, -.9, 1.1), (s*.3+.2, -.8, 1.52), .012, .02, 'black', (0, 1, 0))
        box(2.0, .3, .4, (0, -.62, .64), 'black', b=.05); steering((.5, -.4, 1.12), .2, -40, .3)
        grille(1.35, .42, (0, -.875, .46), n=6, m='black', frame='chrome'); box(2.38, .24, .3, (0, -.84, -.12), GM, b=.05); box(.5, .02, .11, (0, -.965, .0), 'white', b=.004); text('MIXCO', .13, (0, -.885, .9), 'white', t=.02)
        extr([(-.35, 0), (.55, 0), (.55, .22), (.1, .2)], 1.6, (0, .1, 1.99), r, 'yz', b=.03)
        for i in range(3):
            ball(.035, (-.5+i*.5, -.5, 2.03), 'glow#ffb040', s=(1.3, 1, .7), seg=12, rows=7)
        beacon((.7, .5, 2.02), .07)
    exhaust((-.95, -1.72, .9), .07, 2.1, 'chrome'); cyl(.3, 1.3, (.86, -.7, .75), 'steel', axis='y', seg=30); cyl(.3, 1.3, (-.86, -.7, .75), 'metal#8a8d92', axis='y', seg=30)
    for x in (.86, -.86):
        for y in (-1.1, -.3):
            pipe(.315, .298, .06, (x, y, .75), 'black', 30, axis='y')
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
    loft([[(x*w, y*d, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w, d in ((3.55, .52, .42), (3.1, .4, .32), (2.86, .2, .2))], c, (0, 3.4, 0), soft=10, caps=True); box(1.12, .92, .05, (0, 3.4, 3.53), 'black', b=.01)
    P = [(-.24, .13), (-.2, -.02), (0, -.1), (.2, -.02), (.24, .13)]
    Q = np.array(P)
    with at(0, 3.62, 2.55, (-48, 0, 0)):
        loft([np.vstack([np.c_[Q[:, 0], np.full(5, y), Q[:, 1]], np.c_[Q[::-1, 0]*.88, np.full(5, y), Q[::-1, 1]+.03]]) for y in (0, .55, 1.1, 1.65)], 'steel', soft=40)
        for y in (.1, .8, 1.55):
            box(.53, .04, .03, (0, y, -.12), GM)
    ladder((.7, 3.72, .9), (.62, 3.55, 3.2), .36, 8, 'steel', .017); box(.5, .4, .03, (.95, 3.35, 2.6), 'steel'); box(2.3, .08, .16, (0, 3.75, .62), GM); hazard(2.2, .1, (0, 3.795, .65), (0, 0, 180), 14)
    for s in sides():
        box(.3, .05, .13, (s*.85, 3.8, .84), 'black', b=.01); box(.12, .03, .1, (s*.92, 3.825, .855), 'glow#d01f1f', b=.01); box(.1, .03, .1, (s*.78, 3.825, .855), 'glow#ff9a1a', b=.01)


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
            box(1.3, .52, 1.9, (0, 5.1+k*.58, -1.0), 'concrete#a8a59c', b=.04); hazard(1.0, .14, (0, 4.835+k*.58, -.85), n=6) if k == 0 else None
            for s in sides():
                rod((s*.4, 5.1+k*.58, .85), (s*.4, 5.1+k*.58, 1.1), .05, 'darksteel', seg=8)
        # winch
        cyl(.32, .8, (0, 3.2, 2.0), 'steel', axis='x', seg=26); [cyl(.42, .05, (q*.42, 3.2, 2.0), GM, axis='x', seg=28) for q in sides()]; box(.4, .6, .5, (.0, 4.0, 1.58), y, b=.03)
        for q in ((0, -13.0, 2.05), (0, -6.4, 2.05), (0, 6.9, 1.55)):
            for s in sides():
                rod((s*.2, 0, 4.75), (s*(.2 if q[1] < 0 else .45), q[1], q[2]), .035, 'steel', seg=6)
        rod((0, 2.95, 2.25), (0, .1, 4.95), .018, 'steel', seg=5); rod((0, -.1, 4.95), (0, -12.9, 1.05), .018, 'steel', seg=5)
        for i, (px, py, pz) in enumerate(((0, -18.3, 2.2), (0, 0, 4.9), (0, 7.4, 2.7))):
            ball(.12, (px, py, pz), 'glow#ff3020*1.4', seg=14, rows=9); rod((px, py, pz-.5), (px, py, pz), .03, 'black', seg=6)
        box(2.6, .05, .75, (0, -3.2, 1.35), 'white', (0, 0, 90)); text('LIFTEX', .42, (.04, -3.2, 1.5), 'paint#c8302a', (0, 0, 90)); text('LIFTEX', .42, (-.04, -3.2, 1.5), 'paint#c8302a', (0, 0, -90))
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
    thrift(3.5)
    o = 'body#e87418'
    low = lambda: extr(spline([(-.62, .2), (-.66, .5), (-.5, .62), (-.2, .56), (.2, .56), (.32, .8), (1.0, .82), (1.2, .62), (1.24, .3), (1.05, .18)], 4, True), 1.08, m=o, plane='yz', b=.045)  # noqa: E731
    carve(low, *[lambda y=y, r=r: cyl(r, 3, (0, y, r*.86), 'black', axis='x', seg=32) for y, r in ((-.5, .39), (.75, .33))])
    q = np.vstack([[(-.53, 0), (.53, 0)], arc(.72, 42, 138, 14, 0, -.18)])
    with at(0, .8, .5):
        extr(q, .72, m=o, plane='xy', b=.06); extr(q*1.01, .09, (0, 0, .12), 'black', 'xy', b=.01)
        grille(.5, .3, (0, .54, .3), (0, 0, 180), 6); lamp((.36, .47, .58), .055, (0, 1, 0), lit='glow#e02a20', square=True); lamp((-.36, .47, .58), .055, (0, 1, 0), lit='glow#e02a20', square=True)
    cyl(.15, .56, (0, .92, 1.42), 'body#9aa4a8', axis='x', seg=28); [pipe(.16, .148, .05, (s*.16, .92, 1.42), 'black', 28, axis='x') for s in sides()]; cyl(.05, .06, (.31, .92, 1.42), 'brass', axis='x', seg=14); box(.6, .34, .08, (0, .92, 1.2), 'black')
    n = 0
    for y, r, x in ((-.5, .33, .53), (.75, .27, .5)):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*x, y, r):
                tyre(r, .21, rim='steel', side=s, tread='block', n=22, nuts=6, hub=.58)
    box(.8, .5, .02, (0, -.35, .6), 'rubber', b=.004); box(.72, .3, .31, (0, -.53, .59), 'black', b=.06); seat((0, .28, .88), .48, h=.5)
    steering((0, -.2, 1.12), .165, -55, .4); [rod((.2+i*.05, -.42, .88), (.21+i*.05, -.38, 1.06), .008, 'steel') or ball(.018, (.21+i*.05, -.38, 1.07), ('black', 'gloss#c8302a', 'black')[i], seg=12, rows=8) for i in range(3)]
    for s in sides():
        tube([(s*.5, -.5, .62), (s*.49, -.46, 1.2), (s*.46, -.2, 2.02), (s*.45, .1, 2.09), (s*.45, .72, 2.09), (s*.47, .84, 1.95), (s*.5, 1.0, 1.15)], .034, 'black', 12, 6); lamp((s*.4, -.36, 1.98), .06, (0, -1, -.2)); box(.18, .32, .03, (s*.55, -.02, .34), 'darksteel')
        mirror((s*.46, -.3, 1.85), (s*.62, -.38, 1.95), .12, .17); box(.04, .22, .22, (s*.515, .5, .62), 'black', b=.01)
        # mast: outer and inner channels with rollers, chain and lift ram
        for x, w_, yy, h_ in ((.36, .075, -.84, 2.2), (.27, .06, -.86, 2.12)):
            box(.018, .13, h_, (s*x, yy, .08), GM, b=.004)
            for q in sides():
                box(w_, .016, h_, (s*(x-w_/2+.008), yy+q*.058, .08), GM, b=.003)
        chain((s*.1, -.87, .55), (s*.1, -.87, 2.1), .1, .011, 'darksteel'); cyl(.036, 1.35, (s*.18, -.78, .15), GM, seg=18); cyl(.022, .7, (s*.18, -.78, 1.5), 'chrome', seg=14); cyl(.055, .04, (s*.1, -.85, 2.12), 'steel', axis='x', seg=20)
        rod((s*.33, -.75, .85), (s*.33, -.42, .62), .03, 'chrome')
        text('25', .16, (s*.546, .1, .64), 'black', (0, 0, s*90), t=.006)
    for i in range(7):
        rod((-.44, .02+i*.115, 2.09), (.44, .02+i*.115, 2.09), .016, 'black', seg=8)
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
                cyl(.075, .015, (s*.935, 0, 0), 'black', axis='x', seg=20)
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
    grille(.8, .5, (0, 2.115, .84), (0, 0, 180), 8, 'black')
    for s in sides():
        hatch(.8, .5, (s*.512, 1.05, .9), (0, 0, s*90), Y_, 6); lamp((s*.4, 2.08, 1.3), .055, (0, 1, 0), lit='glow#e02a20', square=True)
    exhaust((.32, 1.3, 1.52), .045, .55)
    box(1.55, 1.25, .1, (0, .2, 1.1), Y_, b=.025); box(1.4, 1.0, .014, (0, .1, 1.2), 'rubber', b=0); seat((0, .5, 1.42), .5, h=.5); box(.7, .22, .62, (0, -.32, 1.18), 'black', b=.05); steering((0, -.08, 1.86), .19, -50, .3)
    for i in range(3):
        cyl(.045, .02, (-.2+i*.2, -.2, 1.72), 'white', axis='y', seg=18, rot=(-20, 0, 0))
    for x in sides():
        tube([(x*.7, -.36, 1.15), (x*.69, -.33, 2.4), (x*.68, -.22, 2.68)], .032, 'black', 12, 5); tube([(x*.7, .78, 1.15), (x*.69, .76, 2.4), (x*.68, .66, 2.68)], .032, 'black', 12, 5); rails([(x*.76, -.3, 1.18), (x*.76, .72, 1.18)], .017, Y_, h=.55); lamp((x*.55, -.42, 2.6), .07); mirror((x*.7, -.33, 2.2), (x*.92, -.42, 2.35), .14, .24)
        ladder((x*.84, -.05, .42), (x*.84, -.05, 1.12), .36, 3, GM, .017, (0, 1, 0))
    extr(rrect(1.75, 1.6, .16, 5), .06, (0, .22, 2.7), Y_, 'xy', b=.025); extr(rrect(1.5, 1.35, .12, 5), .035, (0, .22, 2.755), 'body#d89214', 'xy', b=.012); beacon((.55, .65, 2.77), .065)
    hazard(.9, .1, (0, 2.12, .76), (0, 0, 180), 6); text('R12', .22, (0, -.56, .86), 'black')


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
            extr(np.vstack([q, q[::-1]*.955]), .5, (s*1.05, y, .76), 'black' if y < 0 else Y_, 'yz', b=.008)
    extr([(-1.9, .55), (-1.95, .95), (-1.45, 1.55), (-.75, 1.62), (-.45, 1.2), (-.45, .6)], .95, m=Y_, plane='yz', b=.04); cyl(.17, .95, (0, -.2, .55), 'darksteel', seg=22); box(.5, .5, .12, (0, -.2, .62), GM); box(.5, .5, .12, (0, -.2, 1.2), GM); [ram((s*.35, -.55, .8), (s*.35, .25, .8), .055) for s in sides()]
    box(1.1, 2.3, .5, (0, 1.2, .62), GM, b=.04)
    extr(spline([(.86, 1.1), (.86, 1.95), (1.0, 2.08), (1.9, 1.98), (2.42, 1.72), (2.52, 1.3), (2.5, .95), (2.3, .82), (1.0, .85)], 4, True), 1.4, m=Y_, plane='yz', b=.07); box(1.5, .3, .5, (0, 2.42, .62), GM, b=.06); grille(1.05, .62, (0, 2.53, .98), (0, 0, 180), 9)
    for s in sides():
        hatch(.95, .55, (s*.702, 1.55, 1.2), (0, 0, s*90), Y_, 7); lamp((s*.52, 2.5, 1.72), .055, (0, 1, .1), lit='glow#e02a20', square=True); rails([(s*.62, .95, 2.02), (s*.62, 2.1, 1.88)], .018, Y_, h=.42, mid=False)
        ladder((s*.92, .2, .35), (s*.86, .2, 1.35), .4, 4, GM, .018, (0, 1, 0)); mirror((s*.7, -.35, 2.3), (s*.95, -.5, 2.55)); lamp((s*.62, -1.55, 1.75), .085, guard=True); rod((s*.6, -1.45, 1.5), (s*.62, -1.52, 1.68), .022, 'black')
        P = spline([(-.55, 1.72), (-.75, 1.45), (-1.7, 1.42), (-2.3, 1.05), (-2.72, .62), (-2.82, .76), (-2.4, 1.3), (-1.75, 1.7), (-.7, 1.78)], 4, True)
        extr(P, .13, (s*.55, 0, 0), Y_, 'yz', b=.018); ram((s*.55, -.75, 1.0), (s*.55, -1.75, 1.42), .072); cyl(.1, .24, (s*.55, -.62, 1.62), 'darksteel', axis='x', seg=22)
        text('L90', .2, (s*.712, 2.15, 1.55), 'black', (0, 0, s*90), t=.008)
    cyl(.09, 1.0, (0, -1.72, 1.52), GM, axis='x', seg=20); extr([(-1.78, .92), (-1.62, .95), (-1.6, 2.02), (-1.75, 2.05), (-1.88, 1.5)], .11, m=Y_, plane='yz', b=.015); ram((0, -.6, 1.75), (0, -1.68, 1.96), .075); beam((0, -1.72, .98), (0, -2.62, 1.02), .1, .13, GM); hoses([(.12, -.5, 1.5), (.14, -1.0, 1.7), (.1, -1.6, 1.6)], 3, .04)
    exhaust((.42, 1.2, 2.03), .05, .6); cyl(.09, .14, (-.38, 1.35, 2.03), 'black', seg=20); lathe([(.05, 0), (.13, .04), (.13, .1), (0, .14)], (-.38, 1.35, 2.15), 'black', 22)
    cab(1.42, 1.35, 1.78, (0, .24, 1.32), Y_, 'body#d89214', sill=.28); beacon((.4, .6, 3.13), .065)
    with node('bucket', 0, -2.65, .7):
        out = spline([(-.08, .56), (.04, .42), (.1, .05), (-.05, -.38), (-.38, -.6), (-1.05, -.66)], 5)
        inn = spline([(-1.05, -.63), (-.38, -.555), (-.1, -.35), (.045, .05), (-.01, .39), (-.12, .52)], 5)
        extr(np.vstack([out, inn]), 2.72, m=Y_, plane='yz', b=.004)
        for s in sides():
            extr(np.vstack([out, [(-.78, -.28), (-.42, .25)]]), .045, (s*1.36, 0, 0), Y_, 'yz', b=.008); extr([(-1.06, -.67), (-.8, -.26), (-.4, .3), (-.34, .26), (-.74, -.32), (-.96, -.68)], .065, (s*1.37, 0, 0), 'steel#a0a5ab', 'yz', b=.008); box(.07, .3, .5, (s*.55, .16, -.18), GM, b=.015); cyl(.07, .3, (s*.55, .08, -.02), 'darksteel', axis='x', seg=18)
        box(.07, .3, .5, (0, .14, .1), GM, b=.015); cyl(.06, .3, (0, .04, .32), 'darksteel', axis='x', seg=18)
        box(2.7, .2, .04, (0, -1.0, -.665), 'steel#a0a5ab', b=.008); box(2.6, .06, .05, (0, .12, .1), Y_, b=.01); box(2.6, .05, .05, (0, -.06, .53), Y_, b=.01)
        for i in range(8):
            with at(-1.22+i*.349, -1.08, -.645, (6, 0, 0)):
                box(.12, .16, .07, (0, .03, -.035), 'darksteel', b=.012); hull([(x*.05, 0, z) for x in sides() for z in (-.028, .032)]+[(x*.026, -.2, z) for x in sides() for z in (-.018, -.006)], 'steel#b0b5ba', (0, -.04, 0))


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
        box(.62, .3, .5, (0, 1.38, .18), GM, b=.05); box(.3, .06, .34, (-.5, -.64, .3), 'black', b=.02); [cyl(.02, .02, (-.6+i*.07, -.675, .48+.08*(j)), ('gloss#c8302a', 'gloss#3fa84a', 'gloss#e8b020')[(i+j) % 3], axis='y', seg=14) for i in range(4) for j in range(2)]; beacon((.5, 1.0, .76), .055)
    # telescopic boom, jib and levelling rams
    A0, A1 = np.array((0, 1.02, 1.72)), np.array((0, -1.25, 4.25))
    B1 = np.array((0, -2.45, 5.6))
    beam(tuple(A0), tuple(A1), .3, .36, w, (0, 1, 1)); beam(tuple(A1-unit(A1-A0)*.5), tuple(B1), .22, .27, 'body#c4c9ce', (0, 1, 1)); d = unit(A1-A0)
    beam(tuple(A1-d*.12), tuple(A1+d*.02), .34, .4, 'black', (0, 1, 1)); beam(tuple(A0+d*1.1), tuple(A0+d*2.4), .306, .12, b, (0, 1, 1)); cyl(.17, .56, tuple(A0), 'darksteel', axis='x', seg=26)
    ram((0, .1, 1.3), (0, -.22, 2.78), .085, .55); hoses([tuple(A0+d*.3+[.2, 0, 0]), tuple(A0+d*1.6+[.22, 0, .05]), tuple(A1+[.2, 0, .1]), tuple((A1+B1)/2+[.17, 0, -.1]), tuple(B1+[.12, 0, 0])], 2, .04, .015)
    for i in range(7):
        q = A0+d*(.5+i*.42)
        box(.04, .1, .12, (.175, q[1], q[2]-.06), 'black', (-48, 0, 0), b=.01)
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
            box(.6, .2, .2, m='black', b=.025); box(.52, .02, .12, (0, .1, .04), GM, b=.004)
            for i in range(5):
                rod((-.22+i*.11, .04, .19), (-.22+i*.11, .05, .27), .009, 'steel'); ball(.02, (-.22+i*.11, .05, .28), ('gloss#c8302a', 'black', 'black', 'black', 'gloss#3fa84a')[i], seg=12, rows=8)
        box(.3, .04, .22, (-.4, -1.08, .45), 'white', b=.006); text('230KG', .055, (-.4, -1.102, .53), 'black')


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
    loft(R, g, soft=38, sm=3); box(.62, .22, .56, (0, -1.9, .72), GM, b=.05); grille(.46, .5, (0, -2.045, .86), n=9, m='black', frame=dk)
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
    box(.5, .06, .08, (0, -2.06, .9), GM); exhaust((.3, -1.05, 1.6), .045, .95, 'chrome'); lathe([(.05, 0), (.05, .16), (.085, .18), (.085, .28), (0, .31)], (-.26, -1.05, 1.6), 'black', 22)
    cab(1.18, 1.22, 1.68, (0, .6, 1.06), g, ye, sill=.24, rake=.12); beacon((-.42, .95, 2.78), .055); rod((0, 1.35, .72), (0, 1.72, .72), .035, 'steel'); pipe(.11, .09, .12, (0, 1.52, .72), 'black', 20, axis='y'); box(.16, .4, .05, (0, 1.75, .42), GM); cyl(.03, .16, (0, 1.88, .4), 'steel', seg=12)


# ---- electronics
EL = HOME+' job-simulator tycoon'


@asset('home', 'laptop-open', EL+' stealth-action', 'computer electronics')
def _():
    m = 'paint#b8bdc4'
    box(.33, .23, .012, m=m, b=.004); box(.29, .1, .001, (0, .035, .0118), 'black', b=0); box(.1, .065, .0006, (0, -.068, .0119), 'paint#a8adb4', b=0)
    for r in range(5):
        for k in range(13):
            box(.0185, .0155, .002, (-.1335+k*.02225, .073-r*.0192, .0125), 'plastic#26282c', b=.001)
    with node('screen', 0, .112, .012, (-18, 0, 0)):
        box(.33, .007, .215, (0, .002, 0), m, b=.003); box(.315, .002, .195, (0, -.002, .01), 'black', b=0); box(.3, .0012, .178, (0, -.0034, .02), 'screen#2f6fb8*.7', b=0)
        box(.16, .001, .1, (-.045, -.0042, .07), 'white', b=0); box(.158, .0016, .011, (-.045, -.0047, .1575), 'paint#e0622a', b=0)
        for i in range(5):
            box((.12, .1, .13, .08, .11)[i], .001, .005, (-.055, -.0048, .145-i*.014), 'paint#8a9098', b=0)


@asset('home', 'desktop-computer-setup', EL, 'pc monitor keyboard electronics')
def _():
    box(.62, .02, .36, (-.1, .1, .14), 'black', b=.006); box(.59, .004, .33, (-.1, .089, .155), 'screen#1c3a5a*.8', b=0)
    for i, (x, z, w, h, c) in enumerate(((-.27, .2, .18, .2, '#3f8ad0'), (-.02, .33, .24, .12, '#f0a030'), (-.02, .2, .24, .1, '#4cc08a'))):
        box(w, .002, h, (x, .0865, z), 'glow'+c+'*.7', b=0)
    box(.05, .03, .16, (-.1, .115, .01), 'gunmetal'); box(.24, .16, .012, (-.1, .1, 0), 'gunmetal', b=.004)
    box(.42, .13, .018, (-.1, -.16, 0), 'plastic#2f3238', b=.005)
    for r in range(4):
        for k in range(14):
            box(.024, .023, .009, (-.29+k*.0288, -.118-r*.028, .015), 'plastic#4a4e56', b=.002)
    ball(.034, (.2, -.16, .004), 'plastic#2f3238', s=(.85, 1.5, .75), seg=18, rows=10, lo=0); cyl(.006, .008, (.2, -.185, .026), 'steel', axis='x', seg=10)
    box(.2, .44, .43, (.42, .1, 0), 'black', b=.008); box(.004, .4, .37, (.318, .1, .03), 'glass', b=0)
    for i in range(3):
        torus(.055, .007, (.42, -.124, .085+i*.13), 'glow'+('#3fd0ff', '#a05aff', '#ff4a8a')[i]+'*1.3', axis='y', seg=26, seg2=6)


@asset('home', 'smartphone-modern', EL, 'mobile phone electronics')
def _():
    with at(0, 0, .035, (-62, 0, 0)):
        extr(rrect(.074, .154, .011, 5), .0082, m='gunmetal', b=.002); extr(rrect(.0695, .1495, .009, 5), .0005, (0, -.0042, 0), 'black', b=0); extr(rrect(.066, .145, .008, 5), .0004, (0, -.0045, 0), 'screen#3a5ac0*.7', b=0)
        for r in range(5):
            for k in range(4):
                extr(rrect(.0115, .0115, .003, 3, -.024+k*.016, .05-r*.0195), .0005, (0, -.0048, 0), 'gloss'+pick('#e84a3a', '#3fb86a', '#f0b030', '#4a9af0', '#f4f4f4', '#a05ae0'), b=0)
        extr(rrect(.058, .016, .006, 3, 0, -.059), .0004, (0, -.0048, 0), 'gloss#c8d4e8', b=0)
        box(.028, .003, .028, (-.017, .005, .042), 'black', b=.002)
        for q in ((-.023, .064), (-.011, .064), (-.017, .051)):
            cyl(.0048, .002, (q[0], .007, q[1]), 'gloss#1a2430', axis='y', seg=16)
    extr([(-.02, 0), (.06, 0), (.06, .057), (-.02, .0145)], .05, (0, 0, 0), 'walnut', 'yz')


@asset('home', 'game-console-controller', EL+' party-minigames', 'gamepad electronics joypad')
def _():
    sdf([((-.05, 0, .025), (.05, 0, .025), .026, .026, '#2a2d34'), ((-.055, .0, .024), (-.075, -.06, .018), .026, .016, '#2a2d34'), ((.055, 0, .024), (.075, -.06, .018), .026, .016, '#2a2d34'), ((0, .008, .024), None, (.05, .028, .022), 0, '#2a2d34')], .012, 52, 'plastic')
    for x, y in ((-.028, -.02), (.028, -.02)):
        cyl(.0125, .006, (x, y, .043), 'black', seg=22); cyl(.004, .01, (x, y, .046), 'black'); lathe([(0, 0), (.0085, 0), (.0095, .003), (.0085, .0045), (0, .003)], (x, y, .055), 'rubber', 20)
    box(.024, .008, .006, (-.056, .008, .048), 'black', b=.0015); box(.008, .024, .0062, (-.056, .008, .048), 'black', b=.0015)
    for a, c in ((0, '#d8322a'), (90, '#e8b82a'), (180, '#2f7fd0'), (270, '#3fa84a')):
        r = math.radians(a)
        cyl(.0052, .006, (.056+.0125*math.cos(r), .008+.0125*math.sin(r), .048), 'gloss'+c, seg=16)
    for s in sides():
        box(.034, .012, .012, (s*.052, .024, .033), 'black', (0, 0, -s*12), b=.004); cyl(.0032, .003, (s*.017, .012, .046), 'black', seg=12)
    cyl(.008, .003, (0, .018, .0445), 'glow#4fd0ff*1.2', seg=18)


@asset('home', 'headphones-over-ear', EL+' tap-rhythm', 'music audio electronics')
def _():
    q = [(.083*math.cos(a), 0, .1+.1*math.sin(a)) for a in np.linspace(-.1, math.pi+.1, 22)]
    tube(q, .008, 'black', 10, 0, flat=1.9); tube([(x*.93, y, .1+(z-.1)*.93) for x, y, z in q[4:-4]], .008, 'cloth#7a4a2a', 10, 0, flat=2.1)
    for s in sides():
        with at(s*.083, 0, .055, (0, s*4, 0)):
            tube([(0, -.03, .0), (s*.012, -.02, .036), (s*.012, .02, .036), (0, .03, 0)], .004, 'steel', 7); lathe([(0, 0), (.036, 0), (.04, .008), (.034, .02), (.015, .026), (0, .027)], m='black', seg=32, rot=(0, s*90, 0))
            cyl(.02, .003, (s*.026, 0, 0), 'steel', axis='x', seg=26); torus(.03, .012, (-s*.007, 0, 0), 'cloth#7a4a2a', axis='x', seg=30, seg2=10)


@asset('home', 'camera-dslr', EL+' point-and-click-adventure walking-sim', 'photo electronics lens')
def _():
    extr(spline([(-.068, 0), (.068, 0), (.07, .05), (.062, .078), (.03, .082), (.02, .102), (-.02, .102), (-.03, .082), (-.062, .08), (-.07, .05)], 2, True), .05, m='plastic#26282c', b=.006); box(.032, .03, .075, (-.055, -.026, .002), 'rubber', b=.01)
    for y, r, l, m in ((-.03, .033, .015, 'black'), (-.055, .036, .045, 'plastic#26282c'), (-.085, .034, .02, 'rubber'), (-.103, .036, .018, 'plastic#26282c')):
        cyl(r, l, (.012, y, .042), m, axis='y', seg=34)
    torus(.034, .002, (.012, -.079, .042), 'paint#c8302a', axis='y', seg=34, seg2=5); torus(.032, .004, (.012, -.112, .042), 'black', axis='y', seg=34, seg2=6); ball(.03, (.012, -.101, .042), 'gloss#2a2a5a', s=(1, .35, 1), seg=26, rows=12)
    cyl(.011, .008, (-.05, -.0, .08), 'black', seg=20); cyl(.006, .005, (-.052, -.032, .077), 'chrome', seg=14); cyl(.013, .008, (.046, .0, .08), 'gunmetal', seg=24); box(.022, .02, .004, (0, .008, .102), 'steel')
    box(.07, .003, .048, (-.005, .026, .016), 'screen#2f4a5a*.6', b=0); box(.028, .012, .02, (0, .028, .078), 'rubber', b=.004)
    tube([(-.069, 0, .062), (-.11, .03, .03), (-.09, .09, .006), (0, .11, .006), (.09, .09, .006), (.11, .03, .03), (.069, 0, .062)], .007, 'cloth#2a2a2e', 7, flat=.25)


@asset('home', 'television-flat-screen', EL, 'tv electronics living room')
def _():
    box(1.35, .05, .78, (0, 0, .1), 'black', b=.01); box(1.31, .004, .735, (0, -.026, .124), 'screen#16324a*.9', b=0)
    q = ((0, '#2a5a8a', .735),)
    extr([(-.655, 0), (.655, 0), (.655, .16), (.3, .24), (.05, .13), (-.25, .28), (-.655, .15)], .002, (0, -.0295, .124), 'screen#2f7a4a', b=0); cyl(.07, .002, (.36, -.0295, .72), 'glow#ffd84a', axis='y', seg=26)
    for s in sides():
        beam((s*.42, 0, .11), (s*.48, -.13, .0), .03, .015, 'gunmetal'); beam((s*.42, 0, .11), (s*.48, .13, .0), .03, .015, 'gunmetal')
    box(1.0, .07, .06, (0, -.19, 0), 'cloth#26262a', b=.02); box(.03, .003, .004, (.6, -.0265, .108), 'glow#ff3a2a', b=0)


@asset('home', 'desk-lamp-articulated', EL, 'light electronics study')
def _():
    c = 'gloss#c8372a'
    lathe([(0, 0), (.085, 0), (.09, .008), (.08, .02), (.02, .03), (0, .03)], m=c, seg=34)
    with node('arm', 0, 0, .035, (20, 0, 0)):
        for s in sides():
            rod((s*.012, 0, 0), (s*.012, 0, .26), .005, 'chrome')
        cyl(.012, .04, m='black', axis='x'); cyl(.012, .04, (0, 0, .26), 'black', axis='x')
        tube([(math.cos(t)*.007, .012+math.sin(t)*.007, .03+.09*t/44) for t in np.linspace(0, 44, 90)], .0014, 'steel', 4, 0)
    with node('arm_upper', 0, -.089, .279, (-52+100, 0, 0)):
        for s in sides():
            rod((s*.012, 0, 0), (s*.012, 0, .24), .005, 'chrome')
    with node('head', 0, -.267, .44, (30, 0, 0)):
        lathe([(.02, .05), (.03, .03), (.075, -.05), (.078, -.056), (.072, -.053), (.02, .025), (0, .04)], m=c, seg=32); cyl(.02, .03, (0, 0, .04), 'black'); ball(.028, (0, 0, -.018), 'glow#fff0c0*1.5', s=(1, 1, 1.2), seg=18, rows=12)


@asset('home', 'speaker-tower-pair', EL+' tap-rhythm', 'audio music hifi electronics')
def _():
    for s in sides():
        with at(s*.28, 0, 0, (0, 0, -s*8)):
            box(.22, .28, .95, (0, 0, .02), 'walnut', b=.008); box(.24, .3, .025, m='black'); box(.2, .008, .91, (0, -.141, .04), 'black', b=.003)
            for z, r in ((.2, .08), (.42, .08), (.65, .055)):
                torus(r, .01, (0, -.147, z), 'gunmetal', axis='y', seg=34, seg2=8); lathe([(r*.95, .004), (r*.3, .03), (0, .03)], (0, -.176+.03, z), 'rubber#2a2a2e', 30, (-90, 0, 0)); ball(r*.33, (0, -.14, z), 'gold' if r > .06 else 'steel', s=(1, .5, 1), seg=18, rows=10)
            cyl(.03, .012, (0, -.146, .8), 'gunmetal', axis='y', seg=24); ball(.015, (0, -.15, .8), 'silver', s=(1, .5, 1), seg=14, rows=8)


@asset('home', 'boombox-retro', EL+' tap-rhythm', 'radio cassette music electronics')
def _():
    box(.62, .15, .3, (0, 0, .01), 'plastic#c8ccd0', b=.012); box(.6, .01, .28, (0, -.075, .02), 'plastic#26282c', b=.004)
    for s in sides():
        torus(.098, .009, (s*.19, -.081, .135), 'chrome', axis='y', seg=36, seg2=8); cyl(.094, .006, (s*.19, -.081, .135), 'rubber', axis='y', seg=36); ball(.035, (s*.19, -.082, .135), 'chrome', s=(1, .45, 1), seg=22, rows=12)
        for r in (.055, .075):
            torus(r, .002, (s*.19, -.085, .135), 'gunmetal', axis='y', seg=32, seg2=4)
        box(.02, .04, .1, (s*.27, 0, .3), 'chrome', b=.005)
    box(.15, .012, .1, (0, -.079, .07), 'gloss#3a4048', b=.004)
    for s in sides():
        cyl(.016, .004, (s*.03, -.087, .12), 'white', axis='y', seg=18)
    box(.16, .008, .045, (0, -.079, .225), 'gloss#e8d8a0', b=.002); box(.002, .003, .04, (.02, -.085, .2275), 'gloss#c8302a', b=0)
    for i in range(6):
        box(.02, .03, .012, (-.06+i*.024, -.045, .31), 'chrome' if i else 'paint#c8302a', b=.003)
    for i in range(4):
        cyl(.012, .012, (-.045+i*.03, -.083, .19), 'chrome', axis='y', seg=16)
    rod((-.27, 0, .395), (.27, 0, .395), .014, 'chrome'); rod((.25, .05, .31), (.33, .05, .68), .003, 'chrome', seg=6); ball(.005, (.33, .05, .68), 'chrome', seg=8, rows=6)


# ---- flowers
FL = WILD+' farming-sim life-sim'


@asset('nature', 'rose-red-single', FL, 'flower garden bloom')
def _():
    def h():
        for k, (n, L, w, t, c) in enumerate(((5, .055, .06, 28, '#b01828'), (5, .05, .055, 50, '#c01c2c'), (4, .044, .05, 66, '#c8202f'), (3, .038, .042, 80, '#a81424'))):
            petals(n, L, w, t, 'leaf'+c, .006-.001*k, .004*k, k*37, droop=-.5 if k else .1, t=.001, fold=.35, shape=.62)
        petals(5, .035, .012, -18, 'leaf#4f8f3a', .004, -.002, 15, t=.001); ball(.01, (0, 0, -.002), 'leaf#4f8f3a', seg=10, rows=7)
    flower(.42, h, .0045, 4, lsize=.11, lm='leaf#3f7a34')
    for i in range(6):
        lathe([(.003, 0), (0, .011)], (.004*math.cos(i*2.4)+.002, .004*math.sin(i*2.4), .06+i*.05), 'leaf#7a4a3a', 5, (70, 0, i*137+90))


@asset('nature', 'sunflower-tall', FL, 'flower garden bloom yellow')
def _():
    def h():
        with at(0, 0, .01, (72, 0, 0)):
            petals(18, .15, .05, 8, 'leaf#f0b41c', .085, 0, 0, t=.001); petals(18, .13, .046, 18, 'leaf#f4c62a', .08, .008, 10, t=.001); lathe([(0, -.03), (.06, -.025), (.095, 0), (.09, .02), (.04, .026), (0, .02)], m='soil#4a2c18', seg=28, sm=2)
            for i in range(90):
                a, r = i*2.39996, .088*math.sqrt(i/90)
                ball(.0055, (r*math.cos(a), r*math.sin(a), .026-.8*r*r), 'soil#6a4222' if r < .055 else 'soil#8a5a2a', seg=6, rows=4)
    flower(1.5, h, .016, 6, bend=.0, lsize=.36)


@asset('nature', 'tulips-cluster', FL, 'flower garden bloom spring')
def _():
    for i, c in enumerate(('#d8302a', '#f0b82a', '#e86a9a', '#8a4ac0', '#f4f0e8', '#e8702a', '#d8302a')):
        a, r = i*2.4, .05+.025*i
        def h():
            petals(3, .075, .06, 74, 'leaf'+c, .012, 0, 0, droop=-.3, t=.0012, fold=.45, shape=.5); petals(3, .072, .058, 78, 'leaf'+c, .009, 0, 60, droop=-.3, t=.0012, fold=.45, shape=.5); ball(.017, (0, 0, .006), 'leaf'+c, seg=12, rows=8)
        flower(rand(.28, .38), h, .006, 0, (r*math.cos(a), r*math.sin(a), 0), rand(-.03, .03))
        for k in range(2):
            leaf(rand(.2, .28), .045, (r*math.cos(a), r*math.sin(a), 0), 'leaf#5f9a5a', (0, -72, a*57+k*170), droop=.35, t=.001)


@asset('nature', 'daisy-patch', FL, 'flower meadow bloom white')
def _():
    for i in range(12):
        a, r = i*2.4, .055*math.sqrt(i)
        flower(rand(.16, .27), lambda: (petals(14, .036, .012, 10, 'leaf#f8f6ee', .008, 0, t=.0006, droop=.25), ball(.0125, (0, 0, .003), 'leaf#f0b82a', s=(1, 1, .6), seg=12, rows=7)), .0028, 1, (r*math.cos(a), r*math.sin(a), 0), rand(-.04, .04), lsize=.07)
    tuft(60, .16, .01, .17)


@asset('nature', 'lavender-bush', FL, 'flower herb garden purple')
def _():
    tuft(120, .28, .008, .06, lean=.6, tint=('#6a8a6a', '#a8bc9a'))
    for i in range(34):
        a, k = i*2.4, math.sqrt(i/34)
        d = np.array([math.cos(a), math.sin(a), 0])*k
        b, e = d*.05, d*.24+[0, 0, .5-.1*k]
        rod(tuple(b), tuple(e), .0025, 'leaf#8aa07a', seg=4)
        u = (e-b)/np.linalg.norm(e-b)
        for j in range(5):
            ball(.0125-.0014*j, tuple(e+u*j*.015), 'leaf'+pick('#8a6ac8', '#7a58b8', '#a488d8'), s=(1, 1, .8), seg=7, rows=5)


@asset('nature', 'orchid-potted', FL+' virtual-pet', 'flower houseplant pink')
def _():
    lathe([(0, 0), (.045, 0), (.06, .09), (.064, .1), (.056, .1), (.05, .02), (0, .02)], m='ceramic#e8ecec', seg=32); cyl(.055, .008, (0, 0, .085), 'soil', seg=24)
    for i in range(5):
        leaf(rand(.15, .2), .055, (0, 0, .09), 'leaf#3f7a3a', (0, -26, i*72+10), droop=.7, t=.003)
    P = spline([(0, 0, .09), (.02, 0, .28), (.05, 0, .42), (.15, 0, .5), (.27, 0, .47)], 6)
    tube(P, .003, 'leaf#5f8a3a', 7, 0); rod((.012, .006, .08), (.045, .006, .42), .002, 'pine', seg=6)
    for i in range(6):
        p = P[int(9+i*2.8)]
        with at(p[0], -.012, p[2]-.018, (68, 0, (i % 2)*24-12), 1-.07*i):
            petals(3, .042, .026, 6, 'leaf#f4c4dc', .003, 0, 90, t=.0008); petals(2, .046, .05, 9, 'leaf#e890bc', .003, .002, 0, t=.0008); ball(.008, (0, -.004, .006), 'leaf#b02a6a', s=(1, 1.5, 1), seg=10, rows=7); ball(.004, (0, .003, .009), 'leaf#f0c42a', seg=8, rows=5)


@asset('nature', 'water-lily-pond', FL+' fishing', 'flower lotus pad water')
def _():
    lathe([(0, 0), (.62, 0), (.6, .02), (0, .022)], m='liquid#3f7a8a', seg=36, flute=(3, .05))
    for x, y, r, a in ((0, .05, .2, 20), (-.32, -.1, .15, 200), (.32, -.16, .17, 100), (.24, .3, .13, 300), (-.22, .33, .14, 60), (0, -.36, .12, 150)):
        extr(np.vstack([[(0, 0)], arc(r, 14, 346, 26)]), .006, (x, y, .022), 'leaf#4f8f4a', 'xy', rot=(0, 0, a), b=.002)
    for x, y, k, c in ((.02, .06, 1, '#f0a8c4'), (-.32, -.08, .7, '#f8f0f2')):
        with at(x, y, .032, s=k):
            petals(9, .12, .045, 22, 'leaf'+c, .015, 0, 0, t=.0015, droop=-.15); petals(8, .1, .042, 42, 'leaf'+c, .012, .006, 20, t=.0015, droop=-.15); petals(6, .08, .036, 62, 'leaf#f8d8e4', .008, .01, 0, t=.0015, droop=-.15); ball(.02, (0, 0, .025), 'leaf#f0b82a', seg=14, rows=9)


@asset('nature', 'poppy-field-patch', FL, 'flower meadow bloom red')
def _():
    for i in range(11):
        a, r = i*2.4, .07*math.sqrt(i)
        flower(rand(.3, .48), lambda: (petals(4, .055, .075, 34, 'leaf#d8281c', .004, 0, 0, droop=-.2, t=.0008, fold=.3), ball(.011, (0, 0, .012), 'soil#1f1a18', seg=10, rows=7), petals(4, .024, .022, 36, 'soil#1f1a18', .004, .003, 0, droop=-.2)), .003, 2, (r*math.cos(a), r*math.sin(a), 0), rand(-.06, .06), lsize=.1)
    tuft(70, .26, .01, .22, tint=('#5a7a3a', '#b8b860'))


@asset('nature', 'hydrangea-bush-blue', FL, 'flower shrub garden')
def _():
    for i in range(34):
        a, k = i*2.4, math.sqrt(i/34)
        leaf(.17, .1, (.24*k*math.cos(a), .24*k*math.sin(a), .1+.24*(1-k*k)+rand(0, .06)), 'leaf#3f7a3a', (0, -20, a*57), t=.002)
    for x, y, z, r in ((0, 0, .47, .12), (.22, .05, .38, .1), (-.2, .1, .4, .11), (.08, -.22, .36, .11), (-.16, -.16, .34, .095), (.05, .24, .36, .1)):
        rod((x*.4, y*.4, .02), (x, y, z), .008, 'leaf#5a7a3a', seg=6); ball(r*.82, (x, y, z), 'leaf#5a78c0', seg=14, rows=9)
        for i in range(46):
            q = 1-2*(i+.5)/54
            a = i*2.39996
            n = np.array([math.sqrt(1-q*q)*math.cos(a), math.sqrt(1-q*q)*math.sin(a), q])
            ball(.024, tuple(np.array([x, y, z])+n*r*.92), 'leaf'+pick('#6f94e0', '#8aa8ec', '#a89ae8'), s=(1, 1, .55), rot=(0, math.degrees(math.acos(q)), math.degrees(a)), seg=5, rows=3)


@asset('nature', 'venus-flytrap-giant', FL+' monster-collector survivors-like', 'carnivorous plant enemy')
def _():
    lathe([(0, 0), (.3, 0), (.24, .06), (0, .1)], m='soil', seg=20)
    for i in range(7):
        leaf(.5, .13, (0, 0, .07), 'leaf#4f8a3a', (0, -24, i*51), droop=.6, t=.006)
    for k, (a, h, r, op) in enumerate(((-90, .75, .2, 38), (30, .52, .14, 24), (160, .58, .15, 30))):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        tube([(0, 0, .06), tuple(d*.05+[0, 0, h*.55]), tuple(d*.2+[0, 0, h])], [.035, .026, .024], 'leaf#6aa04a', 10)
        with at(*(d*.2+[0, 0, h]), rot=(0, 0, a)):
            for s in sides():
                with at(rot=(0, -s*op/2-10, 0)):
                    ball(r, (r*.92, 0, 0), 'leaf#7ab84a', s=(1, .85, .42), seg=26, rows=12, lo=0 if s > 0 else -90, hi=90 if s > 0 else 0); extr(circ(r*.93, 26, r*.92, 0, r*.79), .012, (0, 0, -.006), 'skin#c83a4a', 'xy', b=0)
                    for i in range(11):
                        t = math.radians(-100+20*i)
                        p = np.array([r*.92+r*.95*math.cos(t), r*.81*math.sin(t), 0])
                        rod(tuple(p), tuple(p+[r*.12*math.cos(t), r*.12*math.sin(t), -s*r*.34]), r*.035, 'leaf#e8ecb0', .001, 6)
