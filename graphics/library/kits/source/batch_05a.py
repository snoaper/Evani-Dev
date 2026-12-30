"""Batch 5: hexagonal terrain tiles, monsters, construction machines, electronics and flowers."""
from families import *  # noqa: F401,F403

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


@asset('creatures', 'orc-warrior', MON, 'monster enemy humanoid')
def _():
    g = '#6a8a4a'
    c, r, l = person(1.95, g, g, '#4a3626', '#2a2018', '#1f1a16', 1.35, (((-.27, -.02, .64), (-.29, -.14, .53)), ((.27, .0, .63), (.29, -.1, .5))), m='skin', stance=.25, head=1.1, belt='leather#3a2a1e', lean=-.04)
    for s in sides():
        tube([tuple(c+[s*.04, -.105, -.07]), tuple(c+[s*.052, -.14, -.04]), tuple(c+[s*.048, -.14, .015])], [.014, .011, .002], 'bone', 8)
        leaf(.13, .07, tuple(c+[s*.1, 0, .01]), 'skin'+g, (0, -18, 0 if s > 0 else 180), t=.01, droop=0)
        ball(.13, (s*.29, -.03, 1.56), 'iron', s=(1, 1, .75), seg=20, rows=10, lo=0)
        for k in range(3):
            lathe([(.022, 0), (0, .09)], (s*(.25+.06*k), -.03, 1.66-.02*k*k), 'bone', 7, (0, s*(k*22-4), 0))
    beam((-.2, -.2, 1.52), (.17, -.215, 1.08), .07, .02, 'leather#3a2a1e', (0, 1, 0))
    sheet(lambda u, v: ((u-.5)*.36, -.2+.02*math.sin(u*9), .62+.45*v), 8, 4, 'fur#5a4030', .014)
    with at(*r, rot=(-68, 0, 0)):
        tube([(0, 0, -.3), (0, 0, .75)], .02, 'walnut', 9, 0)
        for s in sides():
            extr(spline([(s*.02, .5), (s*.17, .42), (s*.22, .56), (s*.17, .72), (s*.02, .66)][::s], 3, True), .025, m='iron', b=.01, plane='xz')


@asset('creatures', 'zombie-shambling', MON+' survival-horror military-fps', 'monster undead enemy')
def _():
    g = '#8a9a78'
    c, r, l = person(1.72, g, '#5a5f4a', '#3f3a34', '#2a241f', '#2f2a22', .95, (((-.17, -.13, .74), (-.15, -.3, .75)), ((.18, -.12, .7), (.17, -.27, .63))), stance=.18, lean=-.09, eye='gloss#c8c86a', sleeve=g, belt=None, m='plaster')
    for i in range(9):
        a = i*.7
        with at(.0, 0, 0):
            extr([(-.045, 0), (.045, 0), (.01, -.12)], .008, (.17*math.sin(a), -.15*math.cos(a), .98), 'plaster#5a5f4a', rot=(0, 0, math.degrees(a)))
    ball(.05, (-.07, -.19, 1.2), 'skin#7a2a24', s=(1.2, .5, .9)); ball(.03, tuple(c+[.06, -.075, .06]), 'skin#7a2a24', s=(1, .6, 1.3))
    for i in range(3):
        rod((-.11, -.212, 1.17+i*.028), (-.03, -.215, 1.18+i*.028), .006, 'bone', seg=6)
    for h in (r, l):
        for i in range(4):
            tube([tuple(h+[(i-1.5)*.02, -.02, 0]), tuple(h+[(i-1.5)*.024, -.075, .012]), tuple(h+[(i-1.5)*.024, -.1, -.02])], [.01, .008, .004], 'skin'+g, 6)


@asset('creatures', 'werewolf-howling', MON+' survival-horror', 'monster wolf enemy beast')
def _():
    f = '#4f4a4c'
    P = [((0, .05, 1.0), (0, -.06, 1.5), .19, .28, f), ((0, .05, .95), None, (.2, .17, .15), 0, f), ((0, -.08, 1.65), (0, -.1, 1.85), .15, .11, f), ((0, -.1, 1.9), None, (.12, .14, .13), 0, f), ((0, -.17, 1.94), (0, -.3, 2.12), .075, .045, f)]
    for s in sides():
        P += [((s*.13, .05, .92), (s*.2, -.13, .6), .13, .09, f), ((s*.2, -.13, .6), (s*.2, .13, .3), .075, .05, f), ((s*.2, .13, .3), (s*.2, .02, .06), .05, .05, f), ((s*.2, .02, .06), (s*.2, -.14, .05), .06, .045, f),
              ((s*.27, -.05, 1.55), (s*.5, .05, 1.25), .12, .085, f), ((s*.5, .05, 1.25), (s*.56, -.2, 1.1), .08, .06, f)]
    P += [((0, .2, .95), (0, .5, .8), .05, .08, f), ((0, .5, .8), (0, .68, .55), .08, .02, f)]
    V = sdf(P, .03, 72, 'fur')
    for s in sides():
        loft([np.c_[circ(.045*q, 8, ry=.02*q), np.full(8, z)] for z, q in ((-.02, 1), (.06, .9), (.13, .5), (.18, .05))], 'fur'+f, (s*.075, -.03, 1.99), (-25, s*14, 0))
        ball(.022, (s*flank(V, -.2, 2.02), -.2, 2.02), 'glow#ffc83a*1.3', seg=10, rows=7)
        for i in range(4):
            tube([(s*.56+(i-1.5)*.035, -.23, 1.07), (s*.56+(i-1.5)*.045, -.33, 1.03), (s*.56+(i-1.5)*.045, -.37, .93)], [.02, .014, .002], 'gloss#1a1614', 7)
            if i < 3:
                rod((s*.2+(i-1)*.035, -.17, .045), (s*.2+(i-1)*.04, -.24, .012), .014, 'gloss#1a1614', .002, 6)
        for k in range(2):
            lathe([(.008, 0), (0, .035)], (s*.028, -.25-.035*k, 2.1+.04*k), 'bone', 6)
    ball(.025, (0, -.335, 2.165), 'gloss#1a1614', seg=10, rows=7)
    for i in range(26):
        a = i*2.4
        z = 1.35+.45*(i/26)
        d = np.array([math.sin(a), .6+.6*math.cos(a), -.5])
        p = np.array([.22*math.sin(a)*(1.9-z)*1.6, .02+.14*math.cos(a), z])
        tube([p, p+d*.07, p+d*.13+[0, 0, -.04]], [.035, .03, .003], 'fur#5f595a', 5, 2)


@asset('creatures', 'mummy-wrapped', MON+' survival-horror', 'monster undead egypt enemy')
def _():
    c, r, l = person(1.75, '#c8b48a', '#cdbb94', '#c4b088', '#c0aa80', None, .92, (((-.17, -.12, .73), (-.14, -.29, .76)), ((.18, -.1, .68), (.17, -.26, .66))), belt=None, nose=False, eye='glow#7aff5a*1.4', m='canvas', lean=-.03)
    for i in range(9):
        z = .95+i*.065
        rr = np.interp(z, [.95, 1.2, 1.42, 1.5], [.148, .152, .165, .1])
        torus(rr, .012, (0, -.012, z), 'canvas#b8a478', rot=(rand(-14, 14), rand(-14, 14), 0), seg=26, seg2=5)
    for s in sides():
        for i in range(6):
            z = .16+i*.13
            torus(np.interp(z, [.1, .5, .9], [.052, .064, .086]), .009, (s*np.interp(z, [.1, .5, .9], [.14, .12, .077]), .0, z), 'canvas#b8a478', rot=(rand(-16, 16), rand(-16, 16), 0), seg=18, seg2=5)
    for z, a in ((-.055, 12), (-.02, -9), (.055, 10), (.09, -8)):
        torus(.103-.3*max(0, z-.02), .011, tuple(c+[0, .006, z]), 'canvas#b8a478', rot=(a*.5, a, 0), seg=24, seg2=5)
    for p, d in ((r, -1), (l, 1)):
        sheet(lambda u, v: (p[0]+d*.02+.025*(v-.5), p[1]+.05+.03*math.sin(u*5), p[2]-.02-.34*u), 8, 1, 'canvas#cdbb94', .004)


@asset('creatures', 'vampire-lord', MON+' cinematic-choice-adventure', 'monster undead gothic enemy')
def _():
    c, r, l = person(1.86, '#dcd4d2', '#8a1f2a', '#17171c', '#101014', '#141216', .95, belt='gold', hs='short', sleeve='#17171c', arms=(((-.2, -.02, .65), (-.19, -.16, .7)), ((.19, .0, .63), (.2, -.07, .48))), eye='glow#e02a2a')
    def cape(sg):
        return lambda u, v: (sg*(.05+.33*u+.16*u*(1-v))*(.72+.28*(1-v)), .12+.1*(1-v)-.2*u**3+.014*math.cos(u*24)*(1-v), .06+1.46*v)
    for s in sides():
        sheet(cape(s), 26, 10, 'cloth#17171c', .008); sheet(lambda u, v: np.add(cape(s)(u, v), (0, -.012, 0)), 26, 10, 'cloth#8a1f2a', .004)
        sheet(lambda u, v: (s*(.05+.12*u), .1-.15*u, 1.46+(.2-.06*u)*v), 6, 3, 'cloth#8a1f2a', .01)
        lathe([(.006, 0), (0, .022)], tuple(c+[s*.018, -.102, -.055]), 'white', 6, (180, 0, 0))
        for i in range(6):
            ball(.008, (s*.03, -.152-.008*(i < 4), 1.08+i*.055), 'gold', seg=8, rows=5) if i < 5 else None
    extr([(-.03, 0), (.03, 0), (.045, -.07), (0, -.12), (-.045, -.07)], .02, (0, -.14, 1.5), 'white'); ball(.014, (0, -.158, 1.46), 'gem#c0243a')
    with at(*(r+[0, -.03, .02])):
        lathe([(0, 0), (.028, .002), (.005, .01), (.005, .08), (.03, .1), (.036, .14), (.028, .17), (.026, .17), (.03, .14), (0, .1)], m='glass', seg=20); lathe([(0, .103), (.029, .108), (.032, .14), (0, .14)], m='liquid#8a1020', seg=18)


@asset('creatures', 'cyclops-giant', MON, 'monster giant enemy humanoid')
def _():
    k = '#c08a68'
    P = [((0, 0, 1.5), (0, -.05, 2.3), .5, .55, k), ((0, -.18, 1.45), None, (.55, .5, .45), 0, k), ((0, 0, 1.15), None, (.45, .36, .3), 0, '#6a4a30'), ((0, -.12, 2.85), (0, -.12, 3.2), .32, .32, k), ((0, -.35, 2.8), None, (.24, .16, .14), 0, k)]
    for s in sides():
        P += [((s*.25, 0, 1.1), (s*.34, -.02, .6), .25, .19, k), ((s*.34, -.02, .6), (s*.36, .02, .16), .18, .15, k), ((s*.36, .04, .12), (s*.4, -.28, .09), .14, .12, k)]
    P += [((-.55, -.05, 2.4), (-.95, .05, 1.8), .24, .18, k), ((-.95, .05, 1.8), (-.95, -.35, 1.35), .17, .13, k), ((.55, -.05, 2.4), (.95, 0, 1.85), .24, .18, k), ((.95, 0, 1.85), (1.02, -.3, 1.3), .17, .13, k), ((-.95, -.42, 1.26), None, (.13, .16, .15), 0, k), ((1.02, -.36, 1.2), None, (.13, .15, .16), 0, k)]
    sdf(P, .08, 70, 'skin')
    ball(.17, (0, -.36, 3.1), 'gloss#f4f0e0', seg=24, rows=16); ball(.09, (0, -.475, 3.1), 'gloss#4a8a3a', seg=18, rows=12); ball(.05, (0, -.53, 3.1), 'gloss#101010', seg=12, rows=8)
    tube([(-.22, -.38, 3.3), (0, -.48, 3.34), (.22, -.38, 3.3)], .045, 'skin#a87452', 8); ball(.075, (0, -.5, 2.93), 'skin'+k, s=(1.1, .8, .8))
    rod((-.13, -.5, 2.77), (.13, -.5, 2.77), .02, 'skin#6a3a2a')
    for s in sides():
        lathe([(.028, 0), (0, .1)], (s*.09, -.5, 2.76), 'bone', 7); ball(.11, (s*.35, -.1, 3.05), 'skin'+k, s=(.5, .8, 1.2))
    lathe([(.07, 0), (.06, .12), (0, .3)], (0, -.22, 3.46), 'bone', 10)
    sheet(lambda u, v: (.47*math.sin((u-.5)*TAU), -.04-.42*math.cos((u-.5)*TAU), .8+.45*v+.06*math.sin(u*40)*(1-v)), 40, 3, 'fur#5a4030', .03)
    tube([(-.95, -.5, .3), (-.95, -.44, 1.25), (-.95, -.38, 2.0), (-.95, -.33, 2.5)], [.07, .09, .17, .15], 'bark', 11)
    for i in range(7):
        a = i*2.4
        lathe([(.03, 0), (0, .13)], (-.95+.16*math.cos(a), -.37+.16*math.sin(a), 1.95+i*.07), 'iron', 6, (90, 0, math.degrees(a)+90))


@asset('creatures', 'ghost-floating', MON+' virtual-pet maze-chase', 'monster spirit halloween')
def _():
    lathe([(0, .16), (.2, .1), (.27, .0), (.29, .05), (.27, .35), (.25, .55), (.17, .72), (0, .78)], (0, 0, .2), 'gloss#e4f0f4', 40, sm=3, flute=(7, .06))
    for s in sides():
        ball(.045, (s*.08, -.215, .76), 'gloss#1a2430', s=(.85, .5, 1.35), seg=16, rows=11); ball(.012, (s*.08+.015, -.243, .785), 'white', seg=8, rows=5)
        tube([(s*.22, -.05, .58), (s*.33, -.14, .62), (s*.36, -.18, .72)], [.06, .05, .03], 'gloss#e4f0f4', 12); ball(.035, (s*.36, -.182, .725), 'gloss#e4f0f4', seg=12, rows=8)
        ball(.026, (s*.14, -.205, .68), 'gloss#f4b8c0', s=(1, .4, .7), seg=10, rows=6)
    ball(.035, (0, -.245, .655), 'gloss#1a2430', s=(.9, .4, 1.2), seg=14, rows=9)


@asset('creatures', 'mimic-chest', MON, 'monster treasure trap enemy')
def _():
    box(.8, .5, .36, (0, 0, .02), 'oak')
    for x in (-.34, 0, .34):
        box(.07, .53, .37, (x, 0, .015), 'iron')
    box(.7, .4, .02, (0, 0, .375), 'skin#8a2a3a')
    with node('lid', 0, .25, .38, (-42, 0, 0)):
        extr(np.vstack([[(-.5, 0), (0, 0)], arc(.25, 0, 180, 12, -.25, .02)]), .8, m='oak', plane='yz')
        for x in (-.34, 0, .34):
            extr(np.vstack([[(-.51, -.005), (.01, -.005)], arc(.265, 0, 180, 12, -.25, .02)]), .07, (x, 0, 0), 'iron', 'yz')
        box(.7, .4, .02, (0, -.25, -.012), 'skin#8a2a3a')
        for i in range(8):
            lathe([(.035, 0), (0, .1+.03*(i % 2))], (-.31+i*.0885, -.46, -.005), 'bone', 8, (180, 0, 0))
    for i in range(8):
        lathe([(.035, 0), (0, .1+.03*((i+1) % 2))], (-.31+i*.0885, -.21, .385), 'bone', 8)
    tube([(0, .1, .4), (.0, -.12, .47), (.06, -.33, .43), (.12, -.42, .22), (.1, -.47, .08)], [.09, .095, .09, .07, .025], 'skin#d84a6a', 14, flat=.4)
    for s in sides():
        ball(.065, (s*.16, .06, .55), 'gloss#f0e06a', seg=18, rows=12); ball(.03, (s*.16, .003, .555), 'black', s=(.5, .5, 1.3), seg=10, rows=8)
        tube([(s*.16, .1, .4), (s*.16, .09, .5)], .03, 'skin#8a2a3a', 8, 0)
        for y in sides():
            tube([(s*.36, y*.18, .1), (s*.5, y*.24, .14), (s*.5, y*.26, 0)], [.035, .03, .012], 'skin#8a2a3a', 8)


@asset('creatures', 'treant-guardian', MON+' tactics-rpg', 'monster tree forest ent')
def _():
    P = [((0, 0, .9), (0, 0, 2.0), .42, .36, '#6b5440'), ((0, -.05, 2.1), (0, -.05, 2.6), .36, .3, '#6b5440')]
    for s in sides():
        P += [((s*.22, 0, .85), (s*.36, -.03, .1), .24, .22, '#6b5440'), ((s*.4, 0, 2.1), (s*.95, -.05, 1.75), .18, .14, '#6b5440'), ((s*.95, -.05, 1.75), (s*1.05, -.35, 1.15), .13, .12, '#6b5440')]
        for i in range(4):
            a = math.radians(-90+(i-1.5)*50)
            P.append(((s*.36, -.03, .1), (s*.36+.45*math.cos(a), -.03+.42*math.sin(a), .03), .1, .03, '#6b5440'))
            P.append(((s*1.05, -.38, 1.1), (s*(1.0+.06*(i-1.5)), -.5, .8-.04*(i % 2)), .06, .02, '#6b5440'))
    sdf(P, .06, 74, 'bark')
    for s in sides():
        ball(.075, (s*.13, -.33, 2.45), 'glow#a8ff5a*1.3', s=(1.2, .6, .8), seg=14, rows=9); tube([(s*.04, -.38, 2.52), (s*.15, -.39, 2.58), (s*.28, -.28, 2.6)], [.05, .05, .02], 'bark', 7)
    ball(.08, (0, -.38, 2.33), 'bark', s=(.8, 1.4, .9)); ball(.1, (0, -.33, 2.13), 'black', s=(1.4, .4, .5))
    tips = []
    for i in range(9):
        a = i*.7
        e = (.55*math.cos(a), .5*math.sin(a)+.05, 3.05+.3*(i % 2))
        tube([(.15*math.cos(a), .15*math.sin(a), 2.7), (.4*math.cos(a), .35*math.sin(a), 2.9), e], [.08, .05, .015], 'bark', 7); tips.append((e, 0))
    foliage(tips+[((0, .1, 3.35), 0)], .4, 110, .2, .11)
    for x, y, z in ((-.4, -.15, 2.35), (.42, .1, 2.3), (.2, .35, 1.9)):
        blob(.17, (x, y, z), 'leaf', (1, .8, .5), n=.2, sub=2, tint=('#3f5f26', '#86a443'))


@asset('creatures', 'eyeball-monster-tentacle', MON+' monster-collector', 'monster floating eye enemy')
def _():
    with at(0, 0, .75):
        ball(.36, m='skin#7a4a8a', seg=36, rows=22); ball(.3, (0, -.1, .02), 'gloss#f0e8e0', s=(1, 1, .92), seg=32, rows=20); ball(.16, (0, -.29, .02), 'gem#e8a020', seg=24, rows=14); ball(.09, (0, -.4, .02), 'gloss#100c10', s=(.45, .6, 1.3), seg=16, rows=11)
        for s in sides():
            q = [(.33*math.cos(a), -.21-.05*math.sin(a), .02+s*.27*math.sin(a)) for a in np.linspace(.05, math.pi-.05, 12)]
            tube(q, .055, 'skin#6a3f7a', 10, 0)
        for i in range(7):
            a = math.radians(20+i*23.3)
            d = np.array([math.cos(a), .25, math.sin(a)])
            p = d*.32+[0, .06, 0]
            e = p+d*.26+[0, -.05, .03*(i % 2)]
            tube([p, p+d*.14+[0, .05, 0], e], [.035, .024, .02], 'skin#7a4a8a', 9); ball(.05, tuple(e), 'gloss#f0e8e0', seg=14, rows=10); ball(.024, tuple(e+[0, -.036, 0]), 'gloss#8a1f2a', seg=10, rows=7)
        for i in range(9):
            a = math.radians(200+i*17.5)
            x, y = .24*math.cos(i*2.4), .2*math.sin(i*2.4)
            tube([(x, y, -.24), (x*1.3, y*1.3, -.42), (x*1.1+.05*math.sin(i), y*1.4, -.58), (x*1.5, y*1.1, -.72)], [.05, .038, .025, .005], 'skin#6a3f7a', 9)


# ---- construction machines
CON = 'job-simulator driving-and-truck-sim city-builder tycoon'
Y_ = 'paint#e8a81c'


@asset('vehicles', 'excavator-tracked', CON, 'construction digger machine')
def _():
    for s in sides():
        track(3.4, .5, .75, (s*1.0, 0, 0))
    box(1.6, 1.5, .4, (0, 0, .35), 'gunmetal'); cyl(.6, .2, (0, 0, .72), 'darksteel')
    with node('upper', 0, 0, .92):
        box(2.3, 2.9, .35, (0, .5, 0), Y_, b=.06); box(2.2, 1.0, .95, (0, 1.45, .3), Y_, b=.12); box(1.0, 1.3, .8, (.6, .55, .3), Y_, b=.06)
        cabin(1.0, 1.5, 1.65, (-.65, -.25, .33), Y_)
        for i in range(5):
            box(.02, .7, .05, (1.105, 1.45, .5+i*.12), 'black')
        cyl(.06, .5, (.7, 1.0, 1.1), 'black')
    with node('boom', .35, -.7, 1.45):
        extr(spline([(.25, -.15), (-.9, 1.2), (-2.2, 1.75), (-3.0, 1.4), (-3.05, 1.15), (-2.1, 1.35), (-.9, .75), (.1, -.25)], 3, True), .32, m=Y_, plane='yz', b=.03)
        for s in sides():
            rod((s*.26, -.34, -.235), (s*.26, -1.15, .8), .07, 'chrome'); rod((s*.26, -.25, -.35), (s*.26, -.7, .22), .1, 'gunmetal')
        rod((0, -1.5, 1.7625), (0, -3.0, 1.95), .06, 'chrome'); rod((0, -1.4, 1.75), (0, -2.2, 1.85), .09, 'gunmetal')
    with node('stick', .35, -3.7, 2.72):
        extr([(-.18, .55), (.12, .5), (.2, -.1), (-.0, -2.0), (-.2, -2.0), (-.3, 0)], .28, m=Y_, plane='yz', b=.03); cyl(.12, .4, m='gunmetal', axis='x')
    with node('bucket', .35, -3.8, .72):
        extr(spline([(-.2, .05), (.05, .1), (.3, -.1), (.35, -.45), (.05, -.65), (-.45, -.6)], 3), .85, m='gunmetal', plane='yz')
        for i in range(5):
            box(.09, .28, .06, (-.36+i*.18, -.52, -.63), 'steel', (12, 0, 0), taper=.6)


@asset('vehicles', 'bulldozer-yellow', CON, 'construction dozer machine')
def _():
    for s in sides():
        track(3.2, .55, 1.0, (s*1.0, .2, 0), slope=.3)
    box(1.4, 3.0, .7, (0, .1, .45), Y_, b=.06); box(1.2, 1.5, .8, (0, -.8, 1.1), Y_, b=.08); box(1.0, .05, .6, (0, -1.56, 1.2), 'black')
    for i in range(5):
        box(.98, .07, .04, (0, -1.57, 1.27+i*.11), 'gunmetal')
    cabin(1.35, 1.35, 1.55, (0, .7, 1.12), Y_); cyl(.07, .8, (.35, -.6, 1.88), 'black')
    with node('blade', 0, -1.4, .5):
        sheet(lambda u, v: ((u-.5)*3.2, -.75-.22*math.sin(math.pi*(1-v)*.9+.2)+.25*0, -.42+1.2*v), 4, 10, Y_, .07); box(3.2, .12, .12, (0, -.86, -.47), 'steel')
        for s in sides():
            beam((s*1.38, 1.4, -.08), (s*1.38, -.75, -.08), .14, .22, Y_); rod((s*.5, .1, .85), (s*.5, -.85, .35), .06, 'chrome'); box(.05, .4, 1.15, (s*1.6, -.8, -.42), Y_)
    with node('ripper', 0, 1.7, .7):
        box(1.2, .3, .3, (0, .2, -.1), 'gunmetal')
        for x in (-.4, 0, .4):
            tube([(x, .35, .1), (x, .6, -.15), (x, .5, -.55)], [.07, .06, .02], 'darksteel', 7)


@asset('vehicles', 'dump-truck-mining', CON+' factory-automation', 'construction hauler lorry')
def _():
    ax = (-2.1, 1.9)
    box(1.6, 6.2, .5, (0, 0, 1.0), 'gunmetal')
    n = 0
    for y in ax:
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*(1.65 if y < 0 else 1.5), y, 1.05):
                wheel(1.05, .75 if y < 0 else 1.1, rim=Y_, spokes=0, side=s, hub=.5, lugs=18)
    box(3.0, 1.6, 1.0, (0, -2.6, 1.5), Y_, b=.08); box(2.0, .1, .8, (0, -3.42, 1.55), 'black'); box(3.6, 1.9, .14, (0, -2.6, 2.5), Y_)
    for i in range(6):
        box(1.9, .12, .05, (0, -3.43, 1.65+i*.12), 'gunmetal')
    cabin(1.5, 1.4, 1.5, (-.9, -2.3, 2.62), Y_)
    for s in sides():
        cyl(.18, .1, (s*1.2, -3.42, 1.9), 'glow#fff4d0', axis='y'); rod((s*1.7, -3.45, 2.6), (s*1.7, -3.45, 3.4), .03, 'steel')
    rod((-1.7, -3.45, 3.4), (1.7, -3.45, 3.4), .03, 'steel')
    for i in range(6):
        box(.6, .22, .04, (1.45, -3.62, .5+i*.36), 'steel')
    for s in sides():
        rod((1.45+s*.3, -3.62, .4), (1.45+s*.3, -3.5, 2.6), .03, 'steel')
    with node('bed', 0, 2.9, 1.65):
        pass
        beam((0, .5, .3), (0, -4.4, -.05), 3.3, .14, Y_); beam((0, -4.35, 0), (0, -4.85, 1.8), 3.3, .14, Y_); beam((0, -4.8, 1.75), (0, -6.3, 1.95), 3.3, .12, Y_)
        for s in sides():
            extr([(.5, .3), (.3, 1.7), (-4.85, 1.85), (-4.4, -.05)], .14, (s*1.65, 0, 0), Y_, 'yz', b=.02)
            for i in range(5):
                box(.12, .16, 1.4, (s*1.75, -.4-i*.85, .2), Y_)
    for i in range(16):
        rock(rand(.7, 1.1), rand(.7, 1.1), rand(.5, .9), (rand(-1.0, 1.0), rand(-1.1, 2.6), rand(2.2, 2.9)), 'stone#7a6a58', sub=1)


@asset('vehicles', 'cement-mixer-truck', CON, 'construction concrete lorry')
def _():
    box(1.0, 7.0, .35, (0, 0, .75), 'gunmetal')
    n = 0
    for y in (-2.6, 1.3, 2.5):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*1.02, y, .5):
                wheel(.5, .3 if y < 0 else .5, rim='steel', spokes=0, side=s, hub=.58)
    c = 'paint#e8e4da'
    box(2.3, 1.7, .98, (0, -2.75, .77), 'paint#d8532a', b=.1); hull([(x*a, y, z) for x in sides() for a, y, z in ((1.1, -3.55, 1.7), (1.1, -1.95, 1.7), (1.0, -3.3, 2.75), (1.0, -1.95, 2.8))], 'paint#d8532a')
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.98, -3.56, 1.82), (.9, -3.35, 2.6), (.95, -3.3, 1.8), (.88, -3.2, 2.55))], 'gloss#22384a')
    for s in sides():
        box(.04, .9, .7, (s*1.075, -2.85, 1.85), 'gloss#22384a'); box(.3, .06, .2, (s*.8, -3.61, 1.0), 'glow#fff4d0'); box(.1, .15, .5, (s*1.3, -3.5, 1.9), 'black')
    box(1.5, .06, .4, (0, -3.61, 1.2), 'black')
    with node('drum', 0, .8, 2.2, (12, 0, 0)):
        lathe([(0, -2.3), (.6, -2.25), (1.15, -1.0), (1.2, .2), (.75, 1.9), (.5, 2.3), (.4, 2.3), (.6, 1.8), (0, 1.0)], m=c, seg=36, rot=(-90, 0, 0), sm=0)
        for k in range(2):
            P = []
            for t in np.linspace(-2.0, 2.0, 40):
                r = np.interp(t, [-2.25, -1.0, .2, 1.9], [.6, 1.15, 1.2, .75])*1.005
                a = t*1.7+k*math.pi
                P.append((r*math.cos(a), t, r*math.sin(a)))
            tube(P, .09, 'paint#d8532a', 6, 0, flat=.6)
    for s in sides():
        beam((s*.5, 2.5, 1.0), (s*.45, 2.9, 2.5), .12, .12, 'gunmetal'); beam((s*.5, -1.4, 1.0), (s*.4, -1.5, 1.75), .14, .14, 'gunmetal')
    extr([(-.35, 0), (.35, 0), (.5, .4), (-.5, .4)], .9, (0, 3.3, 2.75), c, 'xz'); beam((0, 3.4, 2.5), (0, 4.2, 1.2), .45, .06, c)


@asset('vehicles', 'tower-crane', CON+' colony-sim', 'construction lifting machine')
def _():
    y = 'paint#e8b020'
    box(4, 4, .5, m='concrete')
    def lattice(a, b, w, n, m=y, r=.05, up=(0, 1, 0)):
        a, b = np.asarray(a, float), np.asarray(b, float)
        d = (b-a)/np.linalg.norm(b-a)
        u = np.cross(d, up); u /= np.linalg.norm(u); v = np.cross(d, u)
        C = [(u*i+v*j)*w/2 for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        for c in C:
            beam(tuple(a+c), tuple(b+c), r*2, r*2, m, tuple(v))
        for k in range(n):
            p, q = a+(b-a)*k/n, a+(b-a)*(k+1)/n
            for i in range(4):
                s, t = (C[i], C[(i+1) % 4]) if k % 2 else (C[(i+1) % 4], C[i])
                rod(tuple(p+s), tuple(q+t), r*.6, m, seg=5)
    lattice((0, 0, .5), (0, 0, 20), 1.4, 13)
    with node('slew', 0, 0, 20):
        cyl(1.0, .5, m='gunmetal'); lattice((0, 0, .5), (0, 0, 4.0), 1.0, 3)
        lattice((0, -1, 1.1), (0, -18, 1.1), .9, 14, up=(0, 0, 1)); lattice((0, 1, 1.1), (0, 7, 1.1), .9, 5, up=(0, 0, 1))
        cabin(1.2, 1.4, 1.6, (1.3, -.8, -.4), y)
        for k in range(3):
            box(1.3, .7, 1.7, (0, 5+k*.75, -.9), 'concrete')
        for q in ((0, -12, 1.5), (0, -6, 1.5), (0, 6.5, 1.5)):
            rod((0, 0, 4.1), q, .04, 'steel', seg=5)
    with node('hook', 0, -13, 20.6):
        box(.94, .7, .25, (0, 0, -.1), 'gunmetal')
        for s in sides():
            rod((s*.2, 0, 0), (s*.2, 0, -8), .025, 'steel', seg=5)
        box(.6, .2, .5, (0, 0, -8.5), y); torus(.22, .06, (0, 0, -8.75), 'darksteel', axis='y', arc_=270, rot=(0, 0, 0))


@asset('vehicles', 'forklift-warehouse', CON+' factory-automation', 'warehouse lift truck')
def _():
    o = 'paint#e87a20'
    box(1.1, 1.7, .55, (0, .25, .25), o, b=.08); box(1.1, .7, .75, (0, .85, .5), o, b=.12); box(.5, .5, .15, (0, .1, .8), 'black', b=.04); box(.5, .12, .45, (0, .4, .85), 'black', b=.04)
    n = 0
    for y, r, x in ((-.5, .32, .52), (.75, .26, .5)):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*x, y, r):
                wheel(r, .2, rim='steel', spokes=0, side=s)
    for s in sides():
        beam((s*.48, -.45, .8), (s*.44, -.15, 2.05), .06, .06, 'black'); beam((s*.48, .85, 1.2), (s*.44, .7, 2.05), .06, .06, 'black'); beam((s*.44, -.2, 2.05), (s*.44, .75, 2.05), .06, .06, 'black')
        beam((s*.35, -.82, .1), (s*.35, -.82, 2.2), .1, .12, 'gunmetal', (0, 1, 0))
    for i in range(5):
        box(.88, .05, .03, (0, -.1+i*.2, 2.05), 'black')
    rod((0, -.45, .8), (0, -.2, 1.05), .03, 'black'); torus(.17, .018, (0, -.19, 1.07), 'black', rot=(-50, 0, 0), seg=22, seg2=6)
    box(.8, .1, .08, (0, -.82, 2.14), 'gunmetal'); box(.8, .1, .08, (0, -.82, .3), 'gunmetal'); cyl(.06, 1.7, (0, -.8, .35), 'chrome')
    with node('forks', 0, -.9, .12):
        box(.85, .06, .12, (0, 0, .1), 'darksteel'); box(.85, .06, .12, (0, 0, .5), 'darksteel')
        for s in sides():
            box(.12, .06, .65, (s*.26, -.03, 0), 'darksteel'); box(.12, 1.1, .045, (s*.26, -.57, 0), 'darksteel', taper=.95)
    cyl(.07, .12, (0, .6, 2.08), 'glow#ffa020*1.3')


@asset('vehicles', 'road-roller', CON, 'construction steamroller compactor')
def _():
    with node('drum', 0, -1.45, .72):
        cyl(.72, 1.9, m='steel', axis='x', seg=40, b=.03); cyl(.25, 2.05, m='gunmetal', axis='x')
    for s in sides():
        beam((s*1.08, -1.45, .72), (s*1.08, -.35, .95), .1, .22, Y_)
        with node('wheel_l' if s > 0 else 'wheel_r', s*.72, 1.3, .7):
            wheel(.7, .5, rim=Y_, spokes=0, side=s, hub=.55, lugs=14)
    box(2.26, .25, .3, (0, -.42, .82), Y_); box(.9, .9, .5, (0, -.1, .65), 'gunmetal'); box(1.0, 1.9, .95, (0, 1.05, .75), Y_, b=.12); box(1.5, 1.2, .15, (0, .25, 1.05), Y_)
    box(.55, .5, .12, (0, .45, 1.4), 'black', b=.04); box(.55, .12, .5, (0, .7, 1.45), 'black', b=.04); rod((0, -.25, 1.2), (0, -.05, 1.75), .035, 'black'); torus(.2, .02, (0, -.04, 1.77), 'black', rot=(-55, 0, 0), seg=22, seg2=6)
    for x in sides():
        for y in (-.25, .85):
            rod((x*.68, y, 1.15), (x*.66, y, 2.7), .035, 'black')
    box(1.6, 1.5, .1, (0, .3, 2.68), Y_, b=.03); cyl(.07, .13, (.5, .3, 2.78), 'glow#ffa020*1.3')


@asset('vehicles', 'wheel-loader', CON, 'construction front loader machine')
def _():
    n = 0
    for y in (-1.35, 1.35):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*1.05, y, .75):
                wheel(.75, .55, rim=Y_, spokes=0, side=s, hub=.5, lugs=16)
    box(1.3, 1.5, .7, (0, -1.15, .7), Y_, b=.06); cyl(.3, .8, (0, -.2, .7), 'gunmetal'); box(1.4, 2.2, .6, (0, 1.2, .75), Y_, b=.06); box(1.35, 1.5, .8, (0, 1.6, 1.3), Y_, b=.14)
    cabin(1.35, 1.25, 1.7, (0, .25, 1.35), Y_); cyl(.06, .6, (.4, 1.3, 2.1), 'black')
    for i in range(6):
        box(1.1, .03, .05, (0, 2.355, 1.4+i*.1), 'black')
    for s in sides():
        tube([(s*.5, -.65, 1.5), (s*.52, -1.8, 1.45), (s*.52, -2.6, .75)], .1, Y_, 8, 3); rod((s*.35, -.8, 1.0), (s*.42, -1.9, 1.25), .06, 'chrome')
    with node('bucket', 0, -2.65, .7):
        tube([(-1.3, .02, 0), (1.3, .02, 0)], .09, 'gunmetal', 9, 0)
        P = [(.0, .45), (.08, 0), (-.1, -.42), (-.95, -.6), (-.95, -.55), (-.2, -.34), (.0, 0), (-.08, .42)]
        extr(P, 2.7, m=Y_, plane='yz', b=0)
        for s in sides():
            extr([(0, .43), (.05, 0), (-.12, -.4), (-.95, -.57), (-.55, .1)], .06, (s*1.33, 0, 0), Y_, 'yz')
        for i in range(8):
            box(.12, .22, .05, (-1.15+i*.33, -1.02, -.6), 'steel', taper=.7)


@asset('vehicles', 'cherry-picker-lift', CON, 'boom lift platform truck')
def _():
    b = 'paint#2f7ab0'
    box(1.7, 2.6, .5, (0, 0, .5), b, b=.08)
    n = 0
    for y in (-.95, .95):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*.88, y, .42):
                wheel(.42, .32, rim='white', spokes=0, side=s, lugs=12)
    with node('turntable', 0, .2, 1.0):
        cyl(.55, .15, m='gunmetal'); box(1.1, 1.7, .7, (0, .35, .15), b, b=.1)
    beam((0, .9, 1.7), (0, -1.2, 4.2), .3, .34, 'white', (1, 0, 0)); beam((0, -1.0, 4.0), (0, -2.8, 6.1), .2, .24, 'paint#c8ccd0', (1, 0, 0)); rod((0, .1, 1.4), (0, -.2, 2.85), .08, 'chrome')
    cyl(.2, .5, (0, .9, 1.7), 'gunmetal', axis='x')
    with node('basket', 0, -2.9, 6.0):
        box(1.8, .9, .07, (0, -.55, -.1), 'gunmetal')
        for z in (.45, 1.0):
            tube([(-.88, -.12, z), (-.88, -.98, z), (.88, -.98, z), (.88, -.12, z)], .025, 'paint#e8a81c', 7, 0, True)
        for x in (-.88, 0, .88):
            for y in (-.98, -.12):
                rod((x, y, -.05), (x, y, 1.0), .025, 'paint#e8a81c', seg=7)
        box(.4, .2, .25, (.4, -.2, .8), 'black')


@asset('vehicles', 'farm-tractor-green', 'farming-sim driving-and-truck-sim job-simulator', 'agriculture machine')
def _():
    g = 'paint#2f7a3a'
    n = 0
    for y, r, w, x in ((-1.25, .5, .3, .75), (1.0, .9, .5, .9)):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*x, y, r):
                wheel(r, w, rim='paint#e8c030', spokes=0, side=s, hub=.55, lugs=16)
    box(.45, 2.6, .4, (0, -.3, .55), 'gunmetal'); box(.75, 1.7, .7, (0, -.95, .85), g, b=.1); box(.6, .05, .5, (0, -1.81, .95), 'black')
    for i in range(5):
        box(.56, .03, .03, (0, -1.835, 1.0+i*.09), 'steel')
    for s in sides():
        cyl(.09, .05, (s*.2, -1.82, 1.36), 'glow#fff4d0', axis='y', seg=14)
        sheet(lambda u, v: (s*.9+(v-.5)*.55, 1.0+1.02*math.cos(math.pi*(1.08-u*.95)), .9+1.02*math.sin(math.pi*(1.08-u*.95))), 14, 2, g, .05)
        rod((s*.75, -1.25, .5), (0, -1.25, .62), .06, 'gunmetal')
    cyl(.05, .7, (.18, -.75, 1.55), 'black'); cyl(.07, .3, (.18, -.75, 1.75), 'gunmetal')
    cabin(1.2, 1.15, 1.6, (0, .65, 1.1), g, roof='paint#e8e4da'); rod((0, 0, .85), (0, 1.75, .85), .06, 'gunmetal'); box(.5, .15, .35, (0, 1.6, .5), 'gunmetal')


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
