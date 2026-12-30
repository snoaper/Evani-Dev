"""Batch 8: the old west, pirate cove, classroom and laboratory, parties, winter holidays."""
from families import *  # noqa: F401,F403

WE = 'open-world-crime-sandbox open-world-adventure cover-shooter'


# ---- old west
@asset('buildings', 'saloon-western-front', WE+' tycoon', 'wild west frontier bar')
def _():
    w = 'wood#a8784a'
    box(8.4, 8.0, .3, (0, -.6, 0), 'driftwood'); box(7.6, 5.6, 5.6, (0, .6, .3), w, b=.02)
    for i in range(18):
        box(7.64, .03, .26, (0, -2.215, .35+i*.31), w, b=.004)
    box(8.0, .25, 1.6, (0, -2.25, 5.7), 'wood#8a5a34', b=.02); extr([(-1.6, 0), (1.6, 0), (1.2, .5), (0, .8), (-1.2, .5)], .25, (0, -2.25, 7.3), 'wood#8a5a34'); box(8.2, .4, .14, (0, -2.25, 7.26), 'walnut'); text('SALOON', .8, (0, -2.4, 6.05), 'paint#e8c860', t=.06)
    box(8.4, 2.1, .12, (0, -3.35, 3.2), 'driftwood'); [box(.18, .18, 2.9, (x, -4.2, .3), w) for x in (-4, -1.4, 1.4, 4)]; rail([(-4, -4.2, 3.3), (4, -4.2, 3.3)], .04, 17, .8, 'walnut')
    [box(.14, .14, 2.4, (x, -4.2, 3.3), w) for x in (-4, 4)]; box(8.42, 2.12, .1, (0, -3.35, 5.62), 'wood#8a5a34')
    for x in (-2.5, 2.5):
        window(1.3, 1.5, (x, -2.23, 1.0), lit='glow#ffd890*.5', bars=(2, 2)); window(1.0, 1.4, (x, -2.23, 3.75), bars=(1, 1))
    box(1.6, .1, 2.4, (0, -2.22, .32), 'black'); box(1.0, .1, 1.9, (0, -2.22, 3.4), 'walnut')
    for s in sides():
        with node('door_l' if s > 0 else 'door_r', s*.72, -2.32, .9):
            box(.68, .06, 1.1, (-s*.35, 0, 0), 'walnut', b=.01); [box(.52, .07, .05, (-s*.35, 0, .15+i*.13), w, (20, 0, 0), b=.004) for i in range(7)]
    for k, x in enumerate((-3.2, 3.3)):
        lathe([(0, 0), (.28, 0), (.35, .4), (.28, .8), (0, .8)], (x, -3.0, .3), 'oak', 20); [torus(r, .015, (x, -3.0, .3+z), 'iron', seg=20, seg2=5) for r, z in ((.318, .16), (.318, .64))]


@asset('vehicles', 'stagecoach-western', WE, 'carriage wagon horse drawn')
def _():
    r = 'paint#8a2a22'
    for y, q in ((-1.4, .5), (1.2, .65)):
        for s in sides():
            with node(f"wheel_{'f' if y < 0 else 'r'}{'l' if s > 0 else 'r'}", s*.95, y, q):
                cartwheel(q, .09, m='wood#d8a040', spokes=12)
        cyl(.05, 1.9, (0, y, q), 'iron', axis='x')
    [beam((s*.4, -1.5, .75), (s*.4, 1.4, .75), .08, .1, 'wood#d8a040') for s in sides()]
    o = spline([(-1.0, 1.1), (-.8, .85), (.8, .85), (1.0, 1.1), (1.05, 2.2), (-1.05, 2.2)], 4, True)
    extr([(y, z) for y, z in o], 1.45, m=r, plane='yz', b=.03); box(1.6, 2.4, .1, (0, 0, 2.2), 'black', b=.03); rail([(-.7, -1.1, 2.28), (.7, -1.1, 2.28), (.7, 1.1, 2.28), (-.7, 1.1, 2.28), (-.7, -1.1, 2.28)], .015, 14, .22, 'brass')
    for s in sides():
        box(.04, .55, 1.15, (s*.735, 0, .95), 'paint#a83a2e', b=.01); [box(.045, .42, .5, (s*.735, y, 1.55), 'gloss#22303a') for y in (-.62, 0, .62)]; ball(.03, (s*.77, .2, 1.45), 'brass'); lathe([(0, 0), (.06, 0), (.05, .16), (.07, .18), (0, .24)], (s*.82, -.95, 1.6), 'brass', 12)
    box(1.3, .5, .1, (0, -1.35, 1.55), 'leather#4a2a1a', b=.03); box(1.3, .08, .5, (0, -1.12, 1.6), 'leather#4a2a1a', b=.03); beam((0, -1.2, 1.1), (0, -1.75, 1.0), 1.3, .06, 'walnut'); beam((0, -1.6, .6), (0, -3.6, .6), .09, .1, 'wood#d8a040')
    [box(*q, (x, y, 2.27), m) for q, x, y, m in (((.7, .45, .35), -.2, .6, 'leather#5a3a22'), ((.5, .4, .28), .3, .1, 'walnut'), ((.45, .4, .22), -.35, 0, 'cloth#6a7a5a'))]; box(1.2, .7, .5, (0, 1.4, .95), 'leather#4a2a1a', b=.05)


@asset('vehicles', 'covered-wagon-pioneer', WE+' survival-crafting', 'prairie schooner frontier')
def _():
    for y, q in ((-1.1, .5), (1.1, .6)):
        for s in sides():
            with node(f"wheel_{'f' if y < 0 else 'r'}{'l' if s > 0 else 'r'}", s*.85, y, q):
                cartwheel(q, .1, spokes=10)
        cyl(.05, 1.7, (0, y, q), 'iron', axis='x')
    for s in sides():
        hull([(s*x, y, z) for y, a in ((-1.7, 1), (1.7, 1)) for x, z in ((.55, .8), (.6, .8), (.72, 1.45), (.67, 1.45))], 'wood#6a8a94'); [box(.06, .06, .7, (s*.7, y, .78), 'walnut', (0, s*10, 0)) for y in (-1.4, 0, 1.4)]; lathe([(0, 0), (.16, 0), (.2, .25), (.16, .5), (0, .5)], (s*.92, 0, .75), 'oak', 16) if s > 0 else None
    planks(1.15, 3.4, .06, 6, (0, 0, .76), 'oak'); [box(1.3, .06, .6, (0, y, .82), 'wood#6a8a94') for y in (-1.7, 1.7)]
    sheet(lambda u, v: ((.78+.04*math.cos(u*TAU*5))*math.cos(math.pi*v), (-1.75+3.5*u)*(1+.12*math.sin(math.pi*v)), 1.42+(1.25+.035*math.cos(u*TAU*5))*math.sin(math.pi*v)), 40, 16, 'canvas#ece2c8', .02)
    for i in range(6):
        y = -1.72+i*.69
        tube([(.77*math.cos(t), y*(1+.12*math.sin(t)), 1.42+1.24*math.sin(t)) for t in np.linspace(0, math.pi, 13)], .025, 'oak', 6, 0)
    beam((0, -1.7, .7), (0, -3.4, .6), .1, .1, 'oak'); beam((-.45, -2.0, .65), (.45, -2.0, .65), .07, .08, 'oak'); box(1.1, .35, .06, (0, -1.5, 1.35), 'oak')


@asset('city', 'wanted-poster-board', WE, 'bounty notice sheriff')
def _():
    [box(.12, .12, 2.1, (s*.7, 0, 0), 'driftwood') for s in sides()]; [box(1.5, .05, .22, (0, -.02, .85+i*.235), 'wood#8a6a48', b=.008) for i in range(5)]; gable(1.8, .5, .22, (0, 0, 2.08), 'wood#6a4a30', None, .05, .05)
    for k, (x, z, a, h) in enumerate(((-.32, 1.05, -3, 1), (.32, 1.15, 4, 0))):
        with at(x, -.06, z, (0, a, 0)):
            box(.46, .008, .66, m='paper#e4cf9a', b=0); text('WANTED', .07, (0, -.006, .54), 'black', t=.004); box(.26, .006, .26, (0, -.004, .25), 'paper#c8ac74', b=0); ball(.075, (0, -.004, .36), 'black', s=(.85, .08, 1), seg=16, rows=10); box(.21, .006, .07, (0, -.006, .255), 'black', b=.002); box(.22, .007, .015, (0, -.006, .42), 'black', b=0); box(.12, .007, .05, (0, -.006, .425), 'black', b=.002); text('500' if h else '300', .07, (0, -.006, .12), 'paint#8a2a1a', t=.004)
            [ball(.01, (s*.2, -.008, .63), 'iron', seg=7, rows=5) for s in sides()]


@asset('city', 'hitching-post-trough', WE, 'horse water western')
def _():
    [cyl(.08, 1.15, (s*1.0, .3, 0), 'bark#7a5a3c', seg=12) for s in sides()]; rod((-1.25, .3, .95), (1.25, .3, .95), .06, 'bark#7a5a3c')
    [torus(.08, .014, (x, .3, .95), 'rope', axis='x', seg=14, seg2=5) for x in (-.4, -.37, -.34)]; rope([(-.37, .22, .92), (-.35, .15, .6), (-.32, .1, .35)], .014)
    box(1.8, .5, .05, (0, -.45, .1), 'driftwood'); [box(1.8, .05, .4, (0, -.45+s*.24, .1), 'wood#8a6a48', (s*-6, 0, 0)) for s in sides()]; [box(.05, .5, .42, (s*.9, -.45, .1), 'wood#8a6a48') for s in sides()]; box(1.76, .46, .02, (0, -.45, .38), 'liquid#6a98a8', b=0); [box(.1, .6, .1, (s*.65, -.45, 0), 'walnut') for s in sides()]
    lathe([(0, 0), (.05, 0), (.04, .1), (.035, .75), (.055, .8), (.03, .9), (0, .92)], (1.15, -.45, 0), 'paint#3f6a4a', 14); tube([(1.15, -.45, .72), (1.0, -.45, .74), (.92, -.45, .64)], .025, 'paint#3f6a4a', 9); tube([(1.15, -.45, .9), (1.25, -.45, 1.0), (1.45, -.45, .75)], .013, 'paint#3f6a4a', 7)


@asset('tools', 'cowboy-hat-boots', WE+' life-sim', 'clothing western leather')
def _():
    m = 'cloth#8a5a34'
    with at(0, 0, .012):
        sheet(lambda u, v: ((.105+.12*v)*math.cos(u*TAU), (.125+.1*v)*math.sin(u*TAU), .05*v*v*abs(math.cos(u*TAU))**2*1.6), 40, 5, m, .006)
        lathe([(.11, 0), (.105, .06), (.095, .11), (.05, .125), (0, .11)], m=m, seg=30, sm=2); torus(.112, .009, (0, 0, .012), 'leather#2a1a10', seg=34, seg2=6)
    for s in sides():
        with at(.42+s*.085, 0, 0, (0, 0, s*8)):
            b = 'plastic#6a3a20'
            sdf([((0, .05, .12), (0, .05, .3), .05, .062, '#ffffff'), ((0, .05, .09), (0, -.12, .045), .048, .036, '#ffffff'), ((0, -.12, .045), (0, -.19, .035), .035, .015, '#ffffff')], .03, 46, b); box(.075, .28, .012, (0, -.055, .012), 'black', b=.004); box(.07, .07, .04, (0, .065, -.0), 'black', b=.004, taper=1.1); torus(.063, .006, (0, .05, .345), 'leather#c89a5a', seg=24, seg2=6)
            pass
            torus(.022, .004, (0, .13, .07), 'silver', axis='x', seg=14, seg2=5); extr(star(8, .024, .01), .005, (0, .155, .07), 'silver', 'yz', b=0)


@asset('tools', 'lasso-rope-coiled', WE, 'cowboy lariat')
def _():
    for i in range(6):
        torus(.17+.012*math.sin(i*2), .009, (.008*math.cos(i*2.4), .008*math.sin(i*2.4), .012+i*.015), 'rope', rot=(rand(-3, 3), rand(-3, 3), 0), seg=40, seg2=7)
    rope([(.17, 0, .09), (.25, -.08, .03), (.34, -.05, .012), (.42, .05, .012), (.36, .14, .012), (.27, .1, .012), (.26, .02, .02)], .009); [torus(.022, .009, (.25+i*.014, -.06+i*.008, .035), 'rope', axis='x', seg=12, seg2=6) for i in range(3)]


@asset('tools', 'dynamite-bundle-detonator', WE+' boomer-shooter puzzle-platformer', 'explosive tnt plunger')
def _():
    for i, (x, z) in enumerate(((0, .03), (-.05, .03), (.05, .03), (-.025, .074), (.025, .074))):
        cyl(.024, .2, (x, 0, z), 'paper#c83028', axis='y', seg=16); [cyl(.0243, .012, (x, s*.09, z), 'paper#a02018', axis='y', seg=16) for s in sides()]; tube([(x, -.1, z), (x*.8, -.14, z+.03), (0, -.17, .12)], .003, 'rope', 5)
    [box(.155, .025, .004, (0, y, z), 'black', b=0) for y in (-.045, .045) for z in (.0035, .0975)]
    [tube([(.078, y, .02), (.076, y, .05), (.05, y, .1)], .003, 'black', 5, 0) for y in (-.045, .045)]
    with at(.35, .05, 0):
        box(.2, .16, .2, m='wood#8a6a48', b=.008); [box(.21, .02, .206, (0, y*.06, -.002), 'iron') for y in sides()]; text('TNT', .06, (0, -.082, .06), 'paint#c83028', t=.006); rod((0, 0, .2), (0, 0, .38), .009, 'steel'); rod((-.08, 0, .38), (.08, 0, .38), .013, 'oak'); [ball(.012, (s*.05, 0, .203), 'brass', seg=9, rows=6) for s in sides()]
    tube([(.3, .05, .205), (.22, -.05, .1), (.18, -.16, .01), (.08, -.2, .01), (0, -.17, .12)], .004, 'paint#c83028', 6)


@asset('buildings', 'mine-entrance-timber', WE+' survival-horror', 'tunnel gold rush cave')
def _():
    n = 9
    for i in range(26):
        a = math.pi*i/25
        for k in range(2):
            R = 2.7+k*.7
            rock(rand(1.0, 1.5), 2.2-.5*k, rand(.9, 1.3), (R*math.cos(a), .9+.7*k, R*math.sin(a)*1.05-.1), pick('stone#7a6a58', 'stone#8a7864'), sub=1)
    box(3.4, .1, 3.2, (0, 1.4, 0), 'black', b=0)
    for y in (-.6, .5):
        [box(.28, .28, 2.4, (s*1.2, y, 0), 'walnut') for s in sides()]; beam((-1.55, y, 2.52), (1.55, y, 2.52), .3, .3, 'walnut'); [beam((s*1.2, y, 1.9), (s*.75, y, 2.4), .14, .14, 'walnut') for s in sides()]
    [box(.3, 1.6, .06, (-1.2+i*.4, 0, 2.68), 'driftwood') for i in range(7)]; box(1.5, .06, .4, (0, -.79, 2.36), 'driftwood', (0, -3, 0)); text('GOLD MINE', .2, (0, -.83, 2.46), 'black', t=.01, rot=(0, -3, 0))
    [box(.07, 3.6, .08, (s*.4, -.7, .04), 'rust') for s in sides()]; [box(1.2, .18, .07, (0, -2.4+i*.5, 0), 'walnut') for i in range(8)]
    lathe([(0, 0), (.06, 0), (.07, .05), (.05, .15), (.07, .17), (0, .22)], (-.95, -.7, 1.75), 'glow#ffc060*1.2', 12); torus(.05, .008, (-.95, -.7, 1.99), 'iron', axis='y')


@asset('buildings', 'water-tank-railroad', WE, 'western tower wooden')
def _():
    for x in sides():
        for y in sides():
            beam((x*1.0, y*1.0, 0), (x*.8, y*.8, 3.2), .18, .18, 'walnut', (0, 1, 0))
        beam((x*.98, -.9, .4), (x*.85, .8, 2.8), .08, .1, 'oak'); beam((-.9, x*.98, .4), (.8, x*.85, 2.8), .08, .1, 'oak')
    planks(2.6, 2.6, .12, 8, (0, 0, 3.2), 'driftwood')
    for i in range(28):
        a = i*TAU/28
        with at(1.2*math.cos(a), 1.2*math.sin(a), 3.32, (0, 0, math.degrees(a))):
            box(.07, .268, 2.0, m='wood#8a6a48', b=.006)
    cyl(1.17, 1.85, (0, 0, 3.32), 'black', seg=28); [torus(1.245, .02, (0, 0, 3.6+i*.5), 'iron', seg=40, seg2=5) for i in range(4)]; lathe([(1.4, 0), (.7, .45), (0, .8)], (0, 0, 5.3), 'wood#6a4a30', 14); tube([(0, -1.2, 3.6), (0, -1.6, 3.6), (0, -2.3, 2.9), (0, -2.4, 2.5)], .11, 'iron', 12); chain((0, -1.3, 5.0), (0, -2.2, 3.1), .1, .012)
    [rod((1.33+.0, s*.18, 0), (1.33, s*.18, 5.2), .03, 'oak') for s in sides()]; [rod((1.33, -.18, .3+i*.32), (1.33, .18, .3+i*.32), .02, 'oak', seg=6) for i in range(15)]


# ---- pirate cove
PI = 'open-world-adventure naval-combat action-roguelite'


@asset('fantasy', 'ship-wheel-helm', PI, 'pirate steering')
def _():
    box(.5, .4, .08, m='walnut'); lathe([(.13, 0), (.09, .1), (.1, .6), (.14, .9), (0, .92)], (0, 0, .08), 'mahogany', 8); cyl(.05, .4, (0, -.12, 1.05), 'brass', axis='y'); box(.22, .22, .3, (0, 0, .92), 'mahogany', b=.03)
    with node('wheel', 0, -.3, 1.07):
        pipe(.44, .36, .06, m='mahogany', axis='y', seg=44, b=.012); [torus(r, .008, (0, -.032, 0), 'brass', axis='y', seg=44, seg2=5) for r in (.37, .43)]; cyl(.1, .1, m='mahogany', axis='y', seg=26); cyl(.06, .13, m='brass', axis='y')
        for i in ring(8, 0, 0, 'y'):
            lathe([(0, .08), (.018, .08), (.024, .16), (.014, .24), (.024, .32), (.016, .37), (.016, .45), (.026, .52), (.02, .62), (0, .64)], m='mahogany', seg=10)


@asset('fantasy', 'treasure-map-compass', PI, 'pirate navigation x marks')
def _():
    f = lambda u, v: ((u-.5)*.6, (v-.5)*.42, .004+.05*max(0, abs(2*u-1)-.8)**1*5*.25+.004*math.sin(u*11)*math.sin(v*9))
    sheet(f, 30, 14, 'paper#d8b878', .003); [cyl(.02, .43, (s*.3, 0, .022), 'paper#c8a464', axis='y', seg=14) for s in sides()]
    z = .0105
    extr(spline([(-.2, -.08), (-.12, -.14), (.05, -.13), (.17, -.07), (.2, .03), (.1, .13), (-.05, .12), (-.17, .08)], 5, True), .002, (0, 0, z-.002), 'paper#a8b070', 'xy', b=0)
    for i in range(11):
        t = i/10
        x, y = -.15+.27*t, -.06+.1*math.sin(t*5)*t+.03*t
        box(.014, .006, .002, (x, y, z+.0005), 'paint#a82a1a', (0, 0, 40*math.cos(t*5)), b=0)
    for a in (45, -45):
        box(.05, .01, .0025, (.145, .055, z+.0005+.0004*(a > 0)), 'paint#a82a1a', (0, 0, a), b=0)
    [extr([(-.018, 0), (.018, 0), (0, .035)], .002, (-.05+i*.03, .055+.01*(i % 2), z+.0003*i), 'paper#6a5a3a', 'xy', b=0) for i in range(3)]
    with at(-.2, .1, .012):
        cyl(.045, .018, m='brass', seg=32); cyl(.039, .002, (0, 0, .018), 'white', seg=30); torus(.043, .004, (0, 0, .019), 'brass', seg=32, seg2=6); [extr([(-.006, 0), (.006, 0), (0, .033)], .0015, (0, 0, .021), m, 'xy', b=0, rot=(0, 0, a)) for m, a in (('gloss#d02a2a', 30), ('black', 210))]; cyl(.004, .006, (0, 0, .02), 'brass')
        with at(0, .045, .009, (70, 0, 0)):
            cyl(.045, .01, (0, .045, 0), 'brass', seg=32)
    [coin_(x, y, a) for x, y, a in ((.24, -.16, 0), (.27, -.13, 30), (.21, -.17, 0))]


def coin_(x, y, a):
    cyl(.018, .004, (x, y, .012+a*.0002), 'gold', seg=18, rot=(a*.4, 0, 0))


@asset('characters', 'pirate-captain', PI+' '+RPG, 'human hat hook parrot')
def _():
    c, r, l = person(1.8, top='#7a1f24', low='#2f2a2a', hair='#1c1410', beard=('#1c1410', 1.6), sleeve='#7a1f24', belt='leather#c8a040', arms=(((-.2, .0, .64), (-.24, -.14, .57)), ((.19, .01, .62), (.22, -.12, .56))), eye='gloss#2a4a5a')
    lathe([(.17, .0), (.2, -.2), (.26, -.62), (.25, -.62), (.18, -.2), (.15, 0)], (0, .02, 1.02), 'cloth#7a1f24', 30, flute=(9, .04))
    with at(*(np.array(c)+[0, 0, .07]), rot=(-6, 0, 0)):
        lathe([(0, .13), (.08, .12), (.115, .06), (.12, 0)], m='cloth#1c1a1e', seg=26)
        sheet(lambda u, v: ((.115+.11*v)*math.sin(u*TAU), -(.125+.1*v)*math.cos(u*TAU), .13*v*(.55+.45*math.cos(3*u*TAU+math.pi*0)*1)+.01), 42, 4, 'cloth#1c1a1e', .012)
        ball(.028, (0, -.2, .09), 'bone', s=(1, .5, 1), seg=12, rows=8); [rod((-.05, -.2, .06+.03*(s > 0)), (.05, -.2, .09-.03*(s > 0)), .006, 'bone', seg=6) for s in sides()]; plume([(.1, .1, .1), (.18, .22, .2), (.2, .38, .18)], .1, 14, 'leaf#e8e0d0', ('#ffffff', '#e8e0d0'), .02)
    box(.035, .02, .03, (-.037, c[1]-.105, c[2]+.005), 'black', b=.004); torus(.112, .004, tuple(c+[0, 0, .02]), 'black', rot=(0, 10, 0), seg=26, seg2=5)
    cyl(.035, .06, tuple(l+[0, .0, .01]), 'leather', axis='y'); tube([tuple(l+[0, -.03, .0]), tuple(l+[0, -.1, .0]), tuple(l+[0, -.14, .05]), tuple(l+[0, -.1, .1]), tuple(l+[0, -.06, .07])], [.009, .009, .008, .006, .001], 'steel', 8)
    with at(*r, rot=(62, 0, 0)):
        loft([[(x*.004, y*w-.05*math.sin(z*2.2), z) for x, y in ((0, -1), (1, 0), (0, 1), (-1, 0))] for z, w in ((.06, .018), (.4, .024), (.62, .02), (.74, .002))], 'steel', soft=20); cyl(.014, .13, (0, 0, -.07), 'leather'); tube([(0, -.03, .06), (0, -.07, .0), (0, -.02, -.07)], .008, 'gold', 7)
    with at(.23, .02, 1.46):
        sdf([((0, .02, .02), (0, -.01, .12), .035, .038, '#d8322a'), ((0, -.02, .15), None, (.03, .032, .03), 0, '#d8322a'), ((0, .05, .0), (0, .12, -.12), .02, .008, '#3a6ad0')]+[((s*.032, .02, .08), (s*.03, .08, -.02), .02, .01, '#f0c030') for s in sides()], .012, 40, 'fur#ffffff'); tube([(0, -.045, .16), (0, -.07, .155), (0, -.065, .13)], [.014, .011, .002], 'gloss#f0e0c0', 8); eyes(.024, -.03, .16, .006)


@asset('nature', 'pirate-skull-island', PI, 'rock cave tropical landmark')
def _():
    sdf([((0, 0, 2.6), None, (2.0, 1.9, 1.9), 0, '#ffffff'), ((0, -.9, 1.1), None, (1.2, 1.1, .95), 0, '#ffffff'), ((0, .3, .2), None, (3.2, 2.8, .7), 0, '#ffffff')], .4, 60, 'stone#8a8070', cuts=[((s*.75, -1.9, 2.35), None, (.52, .9, .5), 0, '#ffffff') for s in sides()]+[((0, -2.0, 1.55), None, (.22, .7, .32), 0, '#ffffff'), ((0, -2.1, .55), None, (.62, 1.0, .42), 0, '#ffffff')])
    [box(.18, .2, .32, (x, -1.82+abs(x)*.35, .84), 'stone#a89c88', b=.03) for x in (-.5, -.25, 0, .25, .5)]
    extr(circ(4.4, 40, ry=3.9), .1, (0, -.1, -.35), 'liquid#3f9ab8', 'xy', b=0); lathe([(0, 0), (3.9, 0), (3.5, .3), (0, .5)], (0, 0, -.32), 'sand', 34); [flame(.4, .13, (s*.75, -1.4, 2.0)) for s in sides()]
    for x, y, h, l in ((2.6, -.6, 2.6, .5), (-2.6, .3, 2.1, -.4)):
        q = spline([(x, y, .0), (x+l*.4, y, h*.5), (x+l*1.3, y-.1, h)], 5); tube(q, list(np.linspace(.12, .07, len(q))), 'bark#8a6a48', 9, 0)
        t = np.array(q[-1])
        for i in range(8):
            d = np.array([math.cos(i*.785), math.sin(i*.785), 0])
            plume([t, t+d*.45+[0, 0, .28], t+d*.9+[0, 0, .1], t+d*1.1+[0, 0, -.35]], .32, 10, r=(.016, .004))
    [tuft(12, .3, .03, .15, at_=(.9*math.cos(i*1.3), .3+.8*math.sin(i*1.3), 4.25)) for i in range(5)]


@asset('fantasy', 'rum-bottles-crate', PI, 'pirate tavern drink')
def _():
    for s in sides():
        [box(.5, .02, .07, (0, s*.17, .02+i*.09), 'driftwood', b=.004) for i in range(2)]; [box(.02, .34, .07, (s*.25, 0, .02+i*.09), 'driftwood', b=.004) for i in range(2)]; [box(.04, .04, .22, (s*.225, t*.145, 0), 'driftwood') for t in sides()]
    box(.48, .33, .015, (0, 0, .015), 'driftwood')
    for i in range(3):
        for j in range(2):
            x, y = (i-1)*.14, (j-.5)*.14
            if (i, j) == (2, 0):
                continue
            lathe([(0, 0), (.05, 0), (.052, .15), (.04, .19), (.018, .22), (.016, .29), (.021, .295), (.021, .31), (0, .31)], (x, y, .03), 'gem#5a3a1a' if (i+j) % 2 else 'gem#2a5a34', 22); cyl(.013, .03, (x, y, .335), 'pine'); cyl(.0528, .07, (x, y, .08), 'paper#e0cc9a', seg=22)
    with at(.12, -.32, .053, (0, 0, 70)):
        lathe([(0, 0), (.05, 0), (.052, .15), (.04, .19), (.018, .22), (.016, .29), (.021, .295), (.021, .31), (0, .31)], m='gem#5a3a1a', seg=22, rot=(90, 0, 0))
    with at(.38, .05, 0):
        lathe([(0, 0), (.045, 0), (.05, .1), (.045, .1), (.042, .01), (0, .01)], m='oak', seg=20); [torus(.049, .004, (0, 0, z), 'brass', seg=22, seg2=5) for z in (.02, .08)]; tube([(.047, 0, .08), (.085, 0, .07), (.085, 0, .03), (.047, 0, .02)], .008, 'oak', 8, 3)


@asset('fantasy', 'telescope-spyglass-brass', PI, 'pirate navigation')
def _():
    with at(0, 0, .035, (0, 0, 20)):
        for a, b, r, m in ((-.22, -.02, .034, 'leather#5a2a1a'), (-.03, .12, .027, 'brass'), (.11, .24, .021, 'brass')):
            cyl(r, b-a, (0, (a+b)/2, 0), m, axis='y', seg=26)
        [torus(r, .004, (0, y, 0), 'brass', axis='y', seg=28, seg2=7) for y, r in ((-.22, .034), (-.02, .034), (.12, .027), (.24, .021), (-.12, .034))]; lathe([(.021, 0), (.028, .01), (.028, .03), (.012, .035), (0, .03)], (0, .24, 0), 'brass', 24, (-90, 0, 0)); cyl(.032, .003, (0, -.222, 0), 'glass', axis='y', seg=24)
    pass


@asset('fantasy', 'pirate-flag-skull', PI, 'jolly roger banner')
def _():
    lathe([(0, 0), (.3, 0), (.22, .1), (.06, .14), (0, .14)], m='stone', seg=20); rod((0, 0, .1), (0, 0, 3.0), .035, 'walnut', .025); ball(.06, (0, 0, 3.02), 'gold')
    W = lambda u, v: (.03+1.5*u, .09*math.sin(u*7.5+v)*u, 1.9+1.0*v-.12*u)
    sheet(W, 26, 8, 'cloth#17171a', .012)
    for s in sides():
        def P(x, z): u, v = (x-.03)/1.5, z; p = W(u, v); return (p[0], p[1]+s*.012, p[2])
        def disc(cx, cz, rx, rz, m, o=0):
            pts = [P(cx, cz)]+[P(cx+rx*math.cos(t), cz+rz*math.sin(t)) for t in np.linspace(0, TAU, 20, endpoint=False)]
            pts = [(p[0], p[1]+s*o, p[2]) for p in pts]
            F = [[0, 1+i, 1+(i+1) % 20][::-s] for i in range(20)]
            emit(np.array(pts), F, m)
        disc(.78, .6, .22, .22, 'cloth#f0ece0'); disc(.78, .38, .13, .13, 'cloth#f0ece0', .001); [disc(.78+q*.085, .6, .055, .065, 'cloth#17171a', .003) for q in sides()]; disc(.78, .47, .025, .035, 'cloth#17171a', .003)
        for q in sides():
            tube([P(.78+q*t, .22+.0*t+(t+.3)*.0+(.12 if t > 0 else -.0)*0+(t*.22)) for t in np.linspace(-.36, .36, 7)], .022, 'cloth#f0ece0', 6, 0, flat=.4)


@asset('buildings', 'shipwreck-beached', PI+' survival-crafting', 'pirate ruin wooden hull')
def _():
    lathe([(0, 0), (5.2, 0), (4.4, .25), (2.5, .45), (0, .5)], (0, 0, -.2), 'sand', 34)
    with at(0, 0, .1, (4, 16, 12)):
        t = np.linspace(-3.4, 2.8, 12)
        W = lambda y: 1.45*max(.03, 1-(abs(y+.0)/3.7)**2.4)
        for y in t:
            w = W(y)
            [tube([(0, y, 0), (s*w*.7, y, .25), (s*w, y, 1.0), (s*w*1.02, y, 1.9+.1*abs(y) if s < 0 or abs(y) > 1.8 else 1.1+rand(0, .5))], [.09, .08, .07, .05], 'wood#7a6248', 7, 4) for s in sides()]
        beam((0, -3.8, .05), (0, 3.2, .0), .2, .22, 'walnut'); tube([(0, -3.4, 0), (0, -4.0, .7), (0, -4.3, 2.4)], .12, 'walnut', 9)
        for s in sides():
            for k in range(7):
                z = .3+k*.25
                a, b = (0, 11) if (s < 0 or k < 3) else ((0, 3) if k % 2 else (7, 11))
                for i in range(a, b):
                    if rand() < .14:
                        continue
                    y0, y1 = t[i], t[i+1]
                    f = lambda y: s*W(y)*np.interp(z, [.0, .25, 1.0, 1.9], [.0, .72, 1.03, 1.05])
                    hull([(f(y)+s*q, y, z+dz) for y in (y0, y1) for q in (0, .045) for dz in (-.118, .118)], 'wood#7a6248')
        with at(0, -.4, .4, (10, -14, 0)):
            rod((0, 0, 0), (0, 0, 4.4), .16, 'pine', .1); rod((-1.4, 0, 3.4), (1.2, 0, 3.5), .07, 'pine'); sheet(lambda u, v: (-1.3+2.2*u, .15*math.sin(u*5+v*2)*v, 3.38-1.7*v*(.55+.45*abs(math.sin(u*9)))), 24, 8, 'canvas#c8bca0', .012)
            [rope([(0, 0, 4.2), (s*1.2, .6, 1.8), (s*1.4, 1.2, .5)], .02) for s in sides()]
    lathe([(0, 0), (.3, 0), (.37, .4), (.3, .8), (0, .8)], (2.6, -2.0, .35), 'oak', 18, (80, 0, 30)); box(.6, .5, .45, (-2.8, -2.2, .1), 'driftwood', (0, 8, 25)); [tuft(10, .4, .03, .15, at_=(3.6*math.cos(a), 3.6*math.sin(a), .1)) for a in (1, 2.2, 3.9)]


@asset('military', 'naval-cannon-carriage', PI+' '+WAR, 'pirate ship gun')
def _():
    for s in sides():
        extr([(-.75, .16), (.7, .16), (.7, .38), (.4, .38), (.4, .5), (.1, .5), (.1, .62), (-.75, .7)], .12, (s*.28, 0, 0), 'paint#7a2a22', 'yz', b=.015)
        for i, y in enumerate((-.5, .5)):
            with node(f"wheel_{'l' if s > 0 else 'r'}{i+1}", s*.42, y, .16):
                cyl(.16, .1, m='oak', axis='x', seg=22, b=.015); cyl(.05, .16, m='iron', axis='x')
        torus(.07, .015, (s*.36, .2, .4), 'iron', axis='x', seg=16, seg2=6)
    [box(.5, .14, .1, (0, y, .2), 'paint#7a2a22') for y in (-.5, .5)]
    with node('barrel', 0, -.3, .74, (-4, 0, 0)):
        lathe([(0, -.98), (.06, -.96), (.085, -.9), (.05, -.84), (.2, -.8), (.21, -.7), (.18, -.66), (.17, -.1), (.19, -.08), (.19, 0), (.16, .02), (.125, .9), (.17, .98), (.16, 1.05), (.09, 1.05), (.085, .6), (0, .58)], (0, 0, 0), 'blackiron', 32, (90, 0, 0)); cyl(.06, .66, m='blackiron', axis='x'); [torus(r, .015, (0, y, 0), 'blackiron', axis='y', seg=30, seg2=6) for y, r in ((.35, .178), (-.45, .145))]
    [ball(.09, (x, .15*k, .09), 'blackiron', seg=16, rows=11) for k, x in ((0, .75), (1.2, .78), (.6, .9))]; tube([(.36, .2, .4), (.6, .5, .1), (.3, .85, .02), (-.3, .85, .02), (-.6, .5, .1), (-.36, .2, .4)], .02, 'rope', 7)


@asset('nature', 'message-in-bottle', PI+' point-and-click-adventure', 'beach sand letter')
def _():
    lathe([(0, 0), (.24, 0), (.2, .02), (0, .035)], m='sand', seg=26)
    with at(0, .02, .055, (4, 0, 35)):
        lathe([(0, 0), (.036, 0), (.038, .02), (.038, .13), (.03, .16), (.013, .185), (.012, .225), (.0155, .228), (.0155, .24), (.012, .24)], (0, .11, 0), 'glass', 28, (90, 0, 0)); cyl(.0115, .035, (0, -.135, 0), 'pine', axis='y'); cyl(.013, .1, (0, .04, -.008), 'paper#e4cf9a', axis='y', seg=16); torus(.0135, .003, (0, .04, -.008), 'cloth#c83028', axis='y', seg=16, seg2=6)
    extr(star(5, .045, .02), .012, (.12, -.1, .014), 'skin#e8783a', 'xy', b=.004); lathe([(0, 0), (.02, .004), (.026, .012), (0, .022)], (-.13, -.08, .015), 'ceramic#f0d8c8', 22, flute=(11, .08))


# ---- school and laboratory
SC = 'life-sim escape-room-and-hidden-object visual-novel'
LB = 'first-person-puzzle escape-room-and-hidden-object survival-horror'


@asset('home', 'school-desk-chair', SC, 'classroom furniture student')
def _():
    w, st = 'wood#c8a070', 'paint#5a6a74'
    for s in sides():
        tube([(s*.27, .18, 0), (s*.27, .18, .68)], .014, st, 8, 0); tube([(s*.27, -.18, 0), (s*.27, -.18, .68)], .014, st, 8, 0); rod((s*.27, -.18, .12), (s*.27, .18, .12), .012, st)
        tube([(s*.17, -.42, 0), (s*.17, -.42, .4), (s*.17, -.8, .42), (s*.17, -.88, .8)], .012, st, 8, 3); rod((s*.17, -.78, 0), (s*.17, -.76, .42), .012, st)
    box(.64, .44, .025, (0, 0, .7), w, b=.008); box(.56, .36, .015, (0, 0, .56), st); box(.38, .38, .02, (0, -.61, .42), w, b=.008); box(.38, .02, .16, (0, -.865, .64), w, (6, 0, 0), b=.008)
    box(.2, .27, .02, (-.05, 0, .726), 'paper#3f7fc0', (0, 0, 8), b=.002); box(.195, .265, .014, (-.05, 0, .729), 'white', (0, 0, 8), b=0); rod((.15, -.1, .73), (.18, .07, .73), .004, 'gloss#f0b820', seg=6); [box(.2, .15, .025, (.02, .02, .578+i*.026), 'paper'+c, (0, 0, i*6)) for i, c in enumerate(('#c84a3a', '#4a9a5a'))]


@asset('home', 'blackboard-classroom', SC, 'school chalk teacher')
def _():
    for s in sides():
        box(.07, .07, 1.95, (s*1.1, 0, .06), 'oak'); box(.09, .6, .07, (s*1.1, 0, 0), 'oak')
    box(2.1, .04, 1.1, (0, 0, .8), 'stone#2f4a3c', b=0); [box(2.24, .06, .07, (0, 0, z), 'oak') for z in (.74, 1.89)]; box(1.9, .1, .025, (0, -.06, .77), 'oak')
    Y = -.022
    text('A B C', .2, (-.55, Y, 1.55), 'white', t=.004); text('1 2 3', .18, (-.55, Y, 1.15), 'paint#f4e08a', t=.004)
    torus(.16, .006, (.5, Y, 1.5), 'white', axis='y', seg=28, seg2=4); tube([(.3, Y, 1.0), (.7, Y, 1.0), (.3, Y, 1.28), (.3, Y, 1.0)], .006, 'paint#8ac8f0', 4, 0); [rod((.5, Y, 1.5), (.5+.16*math.cos(a), Y, 1.5+.16*math.sin(a)), .005, 'white', seg=4) for a in (1.57, 3.6, 5.7)]
    [cyl(.008, .06, (-.3+i*.1, -.07, .803), m, axis='x', seg=8) for i, m in enumerate(('white', 'paint#f4e08a', 'paint#f0a0b0'))]; box(.14, .05, .035, (.4, -.065, .795), 'cloth#6a5a4a')


@asset('home', 'globe-desk-world', SC+' grand-strategy', 'earth geography map')
def _():
    lathe([(0, 0), (.1, 0), (.095, .015), (.03, .03), (.018, .06), (0, .06)], m='mahogany', seg=30); tube([(0+.165*math.sin(t), 0, .235-.165*math.cos(t)) for t in np.linspace(-.35, math.pi-.35, 20)], .006, 'brass', 8, 0, flat=1.5)
    with node('globe', 0, 0, .235, (0, 20, 0)):
        rod((0, 0, -.165), (0, 0, .165), .004, 'brass'); R = .15
        ball(R, m='gloss#2f78b0', seg=36, rows=22)
        for k, (lon, lat, w, h, seed) in enumerate(((-100, 45, 34, 20, 1), (-60, -15, 17, 26, 2), (20, 5, 20, 32, 3), (15, 50, 20, 11, 4), (85, 50, 48, 22, 5), (80, 20, 11, 13, 6), (135, -25, 19, 13, 7), (-42, 72, 13, 9, 8))):
            n = 22
            pts = []
            for q, fr in enumerate((0, .2, .4, .6, .8, .93, 1.0)):
                for i in range(n):
                    t = i*TAU/n
                    j = 1+.16*math.sin(3*t+seed)+.13*math.sin(5*t+seed*2)
                    lo, la = math.radians(lon-130+w*fr*j*math.cos(t)), math.radians(max(-85, min(85, lat+h*fr*j*math.sin(t))))
                    r = R*(1.014 if q < 6 else 1.0)
                    pts.append((r*math.cos(la)*math.cos(lo), r*math.cos(la)*math.sin(lo), r*math.sin(la)))
            F = [[q*n+i, q*n+n+i, q*n+n+(i+1) % n, q*n+(i+1) % n] for q in range(6) for i in range(n)]
            T = [t for a, b, c, d in F for t in ([a, b, c], [a, c, d])]
            T = [t for t in T if len({tuple(np.round(pts[v], 6)) for v in t}) == 3]
            emit(np.array(pts), T, 'gloss'+('#5a9a4a', '#6aa850', '#c8a850', '#7aa85a')[k % 4])
        [ball(R*1.006, m='white', seg=24, rows=5, lo=a, hi=b) for a, b in ((74, 90), (-90, -74))]


@asset('home', 'school-backpack-books', SC, 'bag student')
def _():
    b = 'cloth#3a6ab0'
    loft([[(x*w, y*d, z) for x, y in rrect(2, 2, .8, 4)] for z, w, d in ((0, .15, .08), (.03, .17, .1), (.3, .17, .1), (.4, .15, .085), (.44, .1, .05))], b, sm=2); box(.27, .06, .2, (0, -.105, .04), 'cloth#2f5490', b=.025); tube([(-.13, -.135, .2), (.13, -.135, .2)], .004, 'steel', 6, 0); tube([(-.168, 0, .22), (-.13, -.02, .4), (0, -.02, .447), (.13, -.02, .4), (.168, 0, .22)], .005, 'steel', 6, 3); tube([(-.03, .03, .43), (-.025, .03, .48), (.025, .03, .48), (.03, .03, .43)], .008, b, 8, 3)
    [tube([(s*.06, .09, .4), (s*.09, .15, .3), (s*.09, .15, .15), (s*.08, .09, .05)], .018, 'cloth#2f5490', 8, 4, flat=.4) for s in sides()]; ball(.02, (.1, -.14, .2), 'gloss#f0c030')
    for i, (c, a) in enumerate((('#c84a3a', 5), ('#e8b030', -8), ('#4a9a5a', 12))):
        with at(.34, -.02, i*.036, (0, 0, a)):
            box(.17, .24, .035, m='paper'+c, b=.003); box(.165, .235, .027, (.005, 0, .004), 'white', b=0)
    ball(.035, (.34, 0, .142), 'gloss#c8202a', s=(1, 1, .92)); rod((.34, 0, .17), (.345, 0, .19), .002, 'bark')


@asset('home', 'microscope-lab', LB, 'science optical')
def _():
    w, d = 'white', 'black'
    extr(rrect(.16, .2, .03, 4), .03, m=w, plane='xy', b=.008); extr(spline([(.06, .03), (.09, .03), (.095, .2), (.05, .33), (.0, .36), (-.01, .325), (.04, .28), (.06, .18)], 4, True), .045, m=w, plane='yz', b=.008); box(.12, .12, .012, (0, -.01, .14), d); box(.03, .05, .03, (0, .055, .12), d); cyl(.02, .03, (0, -.01, .1), d); cyl(.025, .02, (0, -.01, .03), 'glow#f8f4d8*1.4')
    [cyl(.022, .02, (s*.036, .08, .15), d, axis='x', seg=24) for s in sides()]; [cyl(.013, .03, (s*.04, .08, .15), 'steel', axis='x') for s in sides()]
    lathe([(0, 0), (.026, .005), (.03, .02), (.02, .03), (0, .03)], (0, -.01, .285), 'steel', 22)
    [rod((.0+.014*math.cos(a), -.01+.014*math.sin(a), .29), (.03*math.cos(a), -.01+.03*math.sin(a), .225 if k else .19), .009, 'chrome', .006) for k, a in enumerate((-1.57, .5, 2.6))]
    rod((0, -.01, .31), (0, -.1, .46), .017, d); rod((0, -.1, .46), (0, -.118, .49), .021, 'steel'); box(.075, .022, .0015, (0, -.02, .152), 'glass', b=0); ball(.006, (0, -.02, .1535), 'gem#d03a6a', s=(1, 1, .2), seg=10, rows=6)


@asset('home', 'chemistry-set-bubbling', LB+' puzzle-platformer', 'science flask beaker burner')
def _():
    box(.62, .28, .02, m='wood#6a4a34'); rod((-.2, .09, .02), (-.2, .09, .46), .006, 'steel'); rod((-.2, .09, .3), (-.2, .0, .3), .005, 'steel'); torus(.03, .004, (-.2, -.03, .3), 'steel', seg=20, seg2=5)
    lathe([(0, 0), (.04, .008), (.055, .045), (.045, .08), (.014, .11), (.013, .16), (.017, .162)], (-.2, -.03, .19), 'glass', 28); lathe([(0, .004), (.036, .01), (.0525, .045), (.05, .058), (0, .058)], (-.2, -.03, .19), 'liquid#4ae06a', 26); lathe([(0, 0), (.035, 0), (.03, .012), (.01, .018), (.01, .09), (0, .09)], (-.2, -.03, .02), 'steel', 20); flame(.07, .012, (-.2, -.03, .11))
    [ball(.005+.002*(i % 3), (-.2+.025*math.cos(i*2.4), -.03+.025*math.sin(i*2.4), .25), 'glass', seg=7, rows=5) for i in range(6)]
    tube([(-.2, -.03, .35), (-.2, -.03, .4), (-.12, -.03, .42), (-.03, -.03, .36), (0, -.03, .22), (0, -.03, .16)], .005, 'glass', 8)
    lathe([(0, 0), (.055, 0), (.055, .01), (.015, .1), (.015, .13), (.019, .132)], (0, -.03, .02), 'glass', 28); lathe([(0, .003), (.052, .003), (.052, .01), (.038, .045), (0, .045)], (0, -.03, .02), 'liquid#b05ae0', 26)
    lathe([(0, 0), (.036, 0), (.036, .095), (.039, .098)], (.12, -.04, .02), 'glass', 26); lathe([(0, .003), (.0345, .003), (.0345, .06), (0, .06)], (.12, -.04, .02), 'liquid#f0903a', 24)
    box(.16, .05, .012, (.2, .08, .09), 'pine'); box(.16, .05, .012, (.2, .08, .025), 'pine'); [box(.012, .05, .08, (.2+s*.075, .08, .02), 'pine') for s in sides()]
    for i, c in enumerate(('#e04a4a', '#4a9ae0', '#f0d03a', '#4ae06a')):
        lathe([(0, .0), (.007, .003), (.01, .012), (.01, .11), (.012, .112)], (.15+i*.034, .08, .037), 'glass', 14); lathe([(0, .001), (.0065, .004), (.009, .012), (.009, .05+.012*i), (0, .05+.012*i)], (.15+i*.034, .08, .037), 'liquid'+c, 12)


@asset('home', 'skeleton-anatomy-model', LB+' '+SC, 'science bones classroom')
def _():
    B = 'bone'
    for i in ring(4, 0, 45):
        rod((0, 0, .04), (.26, 0, .04), .014, 'black'); ball(.025, (.26, 0, .025), 'rubber', seg=10, rows=7)
    rod((0, .06, .04), (0, .06, .9), .012, 'steel')
    P = [(0, .03, .92), (0, .02, 1.05), (0, .04, 1.2), (0, .05, 1.34), (0, .02, 1.46), (0, 0, 1.52)]
    q = spline(P, 4)
    [ball(.024-.0004*i, tuple(p), B, s=(1, .8, .62), seg=7, rows=5) for i, p in enumerate(q)]
    for i in range(9):
        z = 1.4-i*.036
        R = .085+.05*math.sin(min(1, i/6)*math.pi*.5)
        for s in sides():
            tube([(0, .045, z), (s*R*.9, .05, z-.01), (s*R, -.02, z-.035), (s*(.03+.03*max(0, i-5)*.5), -.095, z-.05)], .007, B, 5, 4)
    box(.03, .012, .17, (0, -.1, 1.17), B, b=.005)
    sdf([((s*.02, .02, .95), (s*.1, .01, .99), .03, .035, '#ffffff') for s in sides()]+[((s*.1, .01, .97), (s*.05, -.03, .87), .025, .02, '#ffffff') for s in sides()], .02, 36, 'bone#ffffff')
    for s in sides():
        rod((s*.02, -.07, 1.42), (s*.17, 0, 1.44), .009, B); extr(spline([(0, 0), (.07, .1), (-.02, .11)], 4, True), .01, (s*.1, .075, 1.3), B)
        for a, b, r in (((s*.18, 0, 1.42), (s*.21, 0, 1.13), .013), ((s*.2, .01, 1.11), (s*.215, -.03, .87), .008), ((s*.225, 0, 1.11), (s*.235, -.03, .87), .008), ((s*.1, 0, .9), (s*.085, 0, .5), .017), ((s*.08, 0, .47), (s*.08, .01, .1), .014), ((s*.105, .01, .45), (s*.1, .015, .1), .007)):
            rod(a, b, r, B, r*.9); [ball(r*1.65, p, B, seg=8, rows=5) for p in (a, b)]
        [rod((s*(.225+.0*i)+(i-1.5)*.012, -.035, .84), (s*.235+(i-1.5)*.02, -.05, .72), .005, B, .003, 6) for i in range(4)]; ball(.02, (s*.083, -.02, .49), B, seg=10, rows=7)
        sdf([((s*.085, .04, .07), (s*.095, -.12, .055), .025, .018, '#ffffff')], .01, 18, 'bone#ffffff')
    sdf([((0, .01, 1.64), None, (.07, .085, .075), 0, '#ffffff'), ((0, -.035, 1.575), None, (.045, .045, .04), 0, '#ffffff')], .02, 46, B, cuts=[((s*.029, -.07, 1.63), None, (.018, .035, .017), 0, '#ffffff') for s in sides()]+[((0, -.08, 1.6), None, (.009, .02, .012), 0, '#ffffff')]); tube([(-.045, -.0, 1.56), (-.035, -.06, 1.525), (0, -.078, 1.52), (.035, -.06, 1.525), (.045, 0, 1.56)], .011, B, 7); [box(.0065, .009, .013, (x, -.077+abs(x)*.5, 1.533), 'white', b=.001) for x in np.linspace(-.024, .024, 7)]


@asset('scifi', 'specimen-tank-alien', LB+' metroidvania', 'laboratory tube creature')
def _():
    cyl(.55, .35, m='gunmetal', b=.04, seg=36); torus(.5, .04, (0, 0, .36), 'steel', seg=40, seg2=8); cyl(.47, 1.7, (0, 0, .36), 'glass', seg=40); cyl(.55, .3, (0, 0, 2.05), 'gunmetal', b=.04, seg=36); torus(.5, .04, (0, 0, 2.05), 'steel', seg=40, seg2=8); cyl(.42, .02, (0, 0, .365), 'glow#5affb0*1.4', seg=36); cyl(.42, .02, (0, 0, 2.03), 'glow#5affb0*1.1', seg=36)
    c = '#8ab898'
    sdf([((0, 0, 1.45), None, (.15, .17, .17), 0, c), ((0, -.05, 1.32), None, (.08, .09, .08), 0, c), ((0, 0, 1.25), (0, .03, .95), .07, .1, c)]+[p for s in sides() for p in (((s*.08, 0, 1.15), (s*.17, -.06, .98), .035, .025, c), ((s*.17, -.06, .98), (s*.08, -.14, .92), .025, .02, c), ((s*.06, .02, .92), (s*.1, -.12, .8), .05, .035, c), ((s*.1, -.12, .8), (s*.06, .0, .66), .032, .02, c))], .035, 60, 'skin#ffffff')
    [ball(.05, (s*.068, -.135, 1.41), 'gloss#101418', s=(.75, .4, 1), rot=(0, s*-25, 0), seg=16, rows=10) for s in sides()]; tube([(0, .1, 1.3), (.1, .2, 1.5), (.12, .2, 1.8), (.05, .1, 2.05)], .015, 'rubber', 7)
    [ball(rand(.01, .022), (.32*math.cos(i*2.4), .32*math.sin(i*2.4), .5+i*.09), 'glass', seg=8, rows=6) for i in range(15)]
    box(.34, .1, .22, (0, -.54, .08), 'black', b=.01); box(.28, .02, .14, (0, -.595, .12), 'glow#5affb0*.9'); [tube([(s*.45, .3, .2), (s*.7, .35, .05), (s*.9, .3, .03)], .035, 'rubber', 8) for s in sides()]


@asset('home', 'telescope-tripod-star', SC+' space-exploration', 'astronomy science')
def _():
    for i in ring(3, 0, 90):
        beam((.05, 0, .92), (.42, 0, 0), .03, .045, 'oak', (0, 1, 0)); rod((.0, 0, .45), (.22, 0, .47), .006, 'steel')
    cyl(.06, .08, (0, 0, .9), 'brass'); box(.05, .06, .12, (0, 0, .96), 'brass')
    with node('tube', 0, 0, 1.14, (-32, 0, 0)):
        cyl(.055, .9, (0, -.1, 0), 'white', axis='y', seg=30); cyl(.066, .14, (0, -.55, 0), 'brass', axis='y', seg=30); cyl(.058, .015, (0, -.622, 0), 'gloss#1a2a4a', axis='y', seg=28); cyl(.03, .16, (0, .42, 0), 'brass', axis='y'); cyl(.02, .06, (0, .5, 0), 'black', axis='y'); [torus(.057, .006, (0, y, 0), 'brass', axis='y', seg=28, seg2=6) for y in (-.2, .1, .34)]; cyl(.014, .22, (.0, .15, .085), 'black', axis='y'); [box(.01, .02, .03, (0, y, .05), 'brass') for y in (.08, .22)]; cyl(.022, .08, (0, .36, -.0), 'brass', axis='x')


@asset('home', 'atom-model-display', LB+' '+SC, 'science physics desk')
def _():
    lathe([(0, 0), (.08, 0), (.075, .015), (.02, .025), (.008, .05), (.008, .1), (0, .1)], m='black', seg=28)
    with node('atom', 0, 0, .23):
        for i in range(12):
            z = 1-2*(i+.5)/12
            a = i*2.4
            ball(.019, (.026*math.sqrt(1-z*z)*math.cos(a), .026*math.sqrt(1-z*z)*math.sin(a), .026*z), 'gloss#d8302a' if i % 2 else 'gloss#e8e4dc', seg=14, rows=9)
        for i, c in enumerate(('#3f8fd0', '#4ab05a', '#f0b030')):
            with at(rot=(68, 0, i*60)):
                torus(.125, .0025, m='chrome', seg=48, seg2=6); [ball(.011, (s*.125*math.cos(.8+i), s*.125*math.sin(.8+i), 0), 'gloss'+c, seg=14, rows=9) for s in sides()]
    rod((0, 0, .1), (0, 0, .2), .004, 'chrome')


# ---- parties
PY = 'party-minigames life-sim one-tap-casual'


@asset('play', 'balloon-bunch-party', PY, 'birthday celebration')
def _():
    C = ('#e8304a', '#3f8fe0', '#f0c020', '#4ac060', '#f070b0', '#8a5ae0', '#f08a2a')
    for i, c in enumerate(C):
        a, r = i*TAU/6, (.0 if i == 6 else .26)
        x, y, z = r*math.cos(a), r*math.sin(a), 1.65+(.22 if i == 6 else .09*(i % 2))
        with at(x, y, z, (-r*60*math.sin(a), r*60*math.cos(a), 0)):
            lathe([(0, -.2), (.016, -.2), (.01, -.185), (.07, -.13), (.14, 0), (.13, .09), (.075, .15), (0, .17)], m='gloss'+c, seg=26, sm=2); lathe([(.008, 0), (.02, -.02), (0, -.022)], (0, 0, -.19), 'gloss'+c, 10)
        tube([(x*.92, y*.92, z-.205), (x*.5, y*.5, 1.0), (0, 0, .25)], .002, 'white', 4, 4)
    box(.12, .12, .1, (0, 0, .0), 'gloss#f0c020', b=.01); box(.03, .124, .102, (0, 0, 0), 'gloss#e8304a', b=0); tube([(0, 0, .1), (0, 0, .25)], .004, 'white', 5, 0); [torus(.03, .008, (s*.03, 0, .13), 'gloss#e8304a', rot=(80, 0, s*25), seg=16, seg2=6) for s in sides()]


@asset('play', 'pinata-donkey', PY, 'fiesta candy party')
def _():
    C = ('#e8304a', '#f0c020', '#3f9ae0', '#4ac060', '#f070b0', '#f08a2a')
    rope([(0, .0, 1.6), (0, 0, 1.12)], .008)
    def fringe(p, q, r0, r1, n, k0=0):
        p, q = np.array(p), np.array(q)
        d = (q-p)/np.linalg.norm(q-p)
        u = np.cross(d, (1, 0, 0)) if abs(d[0]) < .9 else np.cross(d, (0, 1, 0)); u /= np.linalg.norm(u); w = np.cross(d, u)
        for i in range(n):
            t0, t1 = i/n, (i+1.35)/n
            c = lambda t, r: [tuple(p+(q-p)*t+(u*math.cos(a)+w*math.sin(a))*r) for a in np.arange(16)*TAU/16]
            R = r0+(r1-r0)*(i+.5)/n
            loft([c(t0, R*.9), c(min(t1, 1.06), R*1.1)], 'cloth'+C[(i+k0) % 6], soft=30)
    fringe((0, .3, .78), (0, -.3, .82), .16, .16, 8); fringe((0, -.26, .86), (0, -.42, 1.12), .1, .085, 4, 2); fringe((0, -.38, 1.14), (0, -.66, 1.02), .1, .06, 5, 4)
    for x in sides():
        [fringe((x*.09, y, .7), (x*.1, y, .34), .06, .05, 6, 1) for y in (-.2, .22)]; tube([(x*.05, -.38, 1.2), (x*.08, -.36, 1.34), (x*.09, -.38, 1.42)], [.03, .034, .006], 'cloth#f070b0', 8, flat=.5); ball(.022, (x*.082, -.5, 1.13), 'white', seg=12, rows=8); ball(.012, (x*.1, -.508, 1.13), 'black', seg=9, rows=6)
    tube([(0, .32, .82), (0, .45, .78), (0, .5, .6)], [.03, .025, .05], 'cloth#e8304a', 9); [box(.02, .035, .09, (0, -.3-.035*i, 1.02+.055*i), 'cloth'+C[i % 6]) for i in range(5)]
    for i in range(12):
        a = i*2.4
        ball(.018, (.28*math.sqrt(i/12)*math.cos(a), .28*math.sqrt(i/12)*math.sin(a), .018), 'gloss'+C[i % 6], s=(1.4, 1, 1), rot=(0, 0, i*50), seg=9, rows=6)


@asset('play', 'gift-boxes-stacked', PY+' idle-and-incremental', 'present birthday christmas')
def _():
    for x, y, z, w, h, a, c, r in ((-.02, 0, 0, .42, .3, 8, '#d8303a', '#f0d060'), (.0, .01, .32, .32, .22, -14, '#3f8fd0', '#f4f4f0'), (.0, 0, .56, .2, .16, 20, '#4ab060', '#e8304a'), (.4, -.12, 0, .24, .24, 35, '#8a5ad8', '#f0a0d0')):
        with at(x, y, z, (0, 0, a)):
            box(w, w, h*.82, m='gloss'+c, b=.004); box(w*1.06, w*1.06, h*.2, (0, 0, h*.8), 'gloss'+c, b=.005)
            [box(w*1.075 if k else w*.14, w*.14 if k else w*1.075, h*1.012+.002*k, m='cloth'+r, b=.002) for k in range(2)]
            for i in range(4):
                b = i*math.pi/2+.78
                torus(w*.13, w*.04, (w*.12*math.cos(b), w*.12*math.sin(b), h*1.03+w*.06), 'cloth'+r, rot=(62, 0, math.degrees(b)+0), seg=18, seg2=6)
            ball(w*.05, (0, 0, h*1.03+w*.05), 'cloth'+r, seg=10, rows=7)


@asset('play', 'party-table-snacks', PY+' cooking-and-time-management', 'birthday food drink')
def _():
    legs(1.6, .7, .72, .05, 'white'); box(1.7, .8, .03, (0, 0, .72), 'white'); sheet(lambda u, v: (.88*np.sign(math.cos(u*TAU))*abs(math.cos(u*TAU))**.25*(1+.02*v), .43*np.sign(math.sin(u*TAU))*abs(math.sin(u*TAU))**.25*(1+.03*v), .757-.26*v-.02*math.cos(u*TAU*12)*v), 96, 4, 'cloth#f0a8c0', .006); extr(rrect(1.75, .85, .05, 3), .008, (0, 0, .752), 'cloth#f0a8c0', 'xy')
    z = .76
    cyl(.15, .1, (0, .05, z+.02), 'food#f8e8d8', b=.012, seg=30); cyl(.17, .02, (0, .05, z), 'silver', seg=30); torus(.145, .014, (0, .05, z+.12), 'food#e86a8a', seg=30, seg2=7)
    for i in range(6):
        a = i*TAU/6
        x, y = .1*math.cos(a), .05+.1*math.sin(a); cyl(.005, .06, (x, y, z+.12), 'gloss'+('#3f9ae0', '#f0c020')[i % 2], seg=8); ball(.008, (x, y, z+.19), 'glow#ffc040*2', s=(.7, .7, 1.5), seg=8, rows=6)
    for x, c in ((-.5, '#e8c060'), (.52, '#e8a040')):
        lathe([(0, 0), (.06, 0), (.12, .06), (.115, .06), (.055, .008), (0, .008)], (x, .12, z), 'gloss#3f8fd0', 24); [box(.05, .04, .006, (x+.06*math.cos(i*2.4)*math.sqrt(i/20), .12+.06*math.sin(i*2.4)*math.sqrt(i/20), z+.045+.02*(1-i/20)), 'food'+c, (rand(-50, 50), rand(-50, 50), 0), b=.001) for i in range(20)]
    for i in range(6):
        x, y, c = -.68+i*.27, -.22, ('#e8304a', '#f0c020', '#4ac060')[i % 3]
        lathe([(0, 0), (.025, 0), (.034, .08), (.031, .08), (.023, .005), (0, .005)], (x, y, z), 'gloss'+c, 18); cyl(.029, .003, (x, y, z+.065), 'liquid#f0902a', seg=16); rod((x, y, z+.02), (x+.025, y, z+.14), .003, 'white', seg=6)


@asset('play', 'disco-ball-stand', PY+' tap-rhythm rhythm-action', 'dance party mirror light')
def _():
    lathe([(0, 0), (.3, 0), (.28, .04), (.04, .07), (0, .07)], m='black', seg=30); tube([(0, .0, .05), (0, 0, 1.9), (0, -.0, 2.05), (0, -.25, 2.1), (0, -.4, 2.1)], .02, 'black', 9, 3); rod((0, -.4, 2.1), (0, -.4, 1.85), .005, 'steel'); cyl(.05, .04, (0, -.4, 1.83), 'steel')
    with node('ball', 0, -.4, 1.6):
        R = .23
        ball(R*.97, m='gunmetal', seg=24, rows=16)
        for j in range(13):
            e = math.radians(-84+j*14)
            n = max(4, int(TAU*R*math.cos(e)/.056))
            for i in range(n):
                a = i*TAU/n+j*.2
                with at(R*math.cos(e)*math.cos(a), R*math.cos(e)*math.sin(a), R*math.sin(e), (0, -math.degrees(e), math.degrees(a))):
                    box(.008, .05, .05, m='chrome', c=True, b=0)
    for k, (x, c) in enumerate(((-.5, '#ff3a8a'), (.5, '#3a9aff'))):
        with at(x, 0, .0):
            box(.2, .16, .04, m='black')
            with at(0, 0, .16, (35, 0, -x*50)):
                cyl(.08, .16, m='black', axis='y', seg=22); cyl(.07, .01, (0, -.082, 0), 'glow'+c+'*2', axis='y', seg=20)


@asset('play', 'fireworks-rocket-set', PY, 'new year celebration')
def _():
    box(.6, .16, .05, m='pine'); [box(.04, .14, .3, (s*.28, 0, .05), 'pine') for s in sides()]; box(.6, .03, .04, (0, .06, .3), 'pine')
    for i, (c, d, h) in enumerate((('#d8303a', '#f0d040', .5), ('#3f6ad0', '#f4f4f0', .62), ('#4ab060', '#f070b0', .5), ('#f08a2a', '#8a5ad8', .58))):
        with at(-.195+i*.13, 0, .06, (-6, 0, 0)):
            rod((0, .035, 0), (0, .035, h), .006, 'pine'); cyl(.032, .22, (0, 0, h-.18), 'paper'+c, seg=22); [cyl(.0328, .02, (0, 0, h-.16+k*.06), 'paper'+d, seg=22) for k in range(3)]; lathe([(.045, 0), (0, .09)], (0, 0, h+.04), 'paper'+d, 22); cyl(.022, .02, (0, 0, h-.2), 'black'); tube([(0, 0, h-.2), (.01, -.02, h-.25), (0, -.03, h-.28)], .002, 'rope', 5)
    [cyl(.015, .13, (.4+.035*(i % 3), -.02+.03*(i // 3), .015), 'paper#c8202a', axis='y', seg=12) for i in range(3)]


@asset('play', 'karaoke-machine-party', PY+' tap-rhythm', 'singing microphone screen')
def _():
    box(.5, .4, .95, m='black', b=.03); [cyl(.15, .02, (0, -.2, .25+i*.36), 'gunmetal', axis='y', seg=30) for i in range(2)]; [lathe([(0, .02), (.03, .015), (.05, .03), (.12, .0), (.13, -.01)], (0, -.205, .25+i*.36), 'rubber', 28, (90, 0, 0)) for i in range(2)]; [torus(.15, .012, (0, -.212, .25+i*.36), f"glow{('#ff3a9a', '#3ad0ff')[i]}*1.5", axis='y', seg=32, seg2=6) for i in range(2)]
    box(.5, .3, .08, (0, .02, .95), 'gunmetal', (12, 0, 0), b=.02); [cyl(.02, .02, (-.17+i*.085, -.04, 1.03), 'chrome', rot=(12, 0, 0)) for i in range(5)]
    with at(0, .12, 1.08, (-8, 0, 0)):
        box(.56, .04, .36, m='black', b=.012); box(.52, .006, .32, (0, -.02, .02), 'glow#3a2a8a*1.0', b=0); text('SING!', .08, (0, -.024, .2), 'glow#ffffff*1.4', t=.004); [box(.3-.08*i, .005, .02, (0, -.024, .13-.045*i), 'glow#ff9ad0*1.3', b=0) for i in range(2)]
    for s in sides():
        tube([(s*.25, -.1, .9), (s*.32, -.12, .92), (s*.34, -.12, 1.0)], .01, 'chrome'); rod((s*.34, -.12, .85), (s*.34, -.12, 1.03), .013, 'black', .017); ball(.03, (s*.34, -.12, 1.05), 'chrome', seg=16, rows=10)


@asset('play', 'photo-booth-curtain', PY+' life-sim', 'pictures arcade fun')
def _():
    r = 'gloss#d8344a'
    box(1.7, .9, .1, m='gunmetal'); box(.75, .86, 1.85, (-.45, 0, .1), r, b=.03); box(.05, .86, 1.85, (.82, 0, .1), r); box(1.7, .05, 1.85, (0, .42, .1), r); box(1.72, .92, .14, (0, 0, 1.95), r, b=.03); box(1.6, .1, .32, (0, -.38, 2.09), 'white', b=.02); text('PHOTO', .2, (0, -.44, 2.14), 'gloss#d8344a', t=.015)
    sheet(lambda u, v: (-.05+.55*u, -.4+.03*math.sin(u*TAU*5), 1.9-1.45*v), 50, 1, 'cloth#2a2a5a', .012); rod((-.07, -.4, 1.9), (.82, -.4, 1.9), .012, 'chrome'); cyl(.17, .05, (.45, .0, .5), 'black', seg=24); cyl(.03, .4, (.45, 0, .1), 'chrome')
    box(.5, .02, .7, (-.45, -.435, 1.0), 'white', b=.004)
    for i in range(4):
        with at(-.45, -.448, 1.04+i*.16):
            box(.18, .004, .14, m='paper'+('#a8d0f0', '#f0d0a0', '#c8f0b0', '#f0b0c8')[i], b=0); ball(.035, (0, -.002, .07), 'skin#e0a880', s=(.9, .1, 1), seg=12, rows=8); ball(.05, (0, -.001, .01), 'cloth#4a5a8a', s=(1.1, .08, .7), seg=12, rows=8)
    box(.2, .03, .06, (-.45, -.44, .7), 'black'); box(.06, .01, .13, (-.45, -.46, .6), 'white', (-12, 0, 0), b=0); [ball(.025, (-.72+i*.18, -.44, 2.38+.0*i), 'glow#fff0b0*1.5', seg=10, rows=7) for i in range(9)]


@asset('play', 'bouncy-castle-inflatable', PY+' physics-sandbox', 'kids jump fair')
def _():
    r, y, b = 'gloss#e8384a', 'gloss#f0c828', 'gloss#3f8fe0'
    [cyl(.2, 3.6, (-1.8+i*.4, 0, .2), b if i % 2 else y, axis='y', seg=18, b=.08) for i in range(10)]; box(3.98, 3.56, .2, m=b, b=.08)
    for x in sides():
        [cyl(.2, 3.3, (x*1.9, 0, .55+i*.36), r if i % 2 else y, axis='y', seg=16, b=.08) for i in range(4)]
    [cyl(.2, 3.8, (0, 1.75, .55+i*.36), r if i % 2 else y, axis='x', seg=16, b=.08) for i in range(4)]
    for x in sides():
        for q in sides():
            cyl(.36, 2.5, (x*1.9, q*1.7, 0), r, b=.12, seg=24); torus(.33, .1, (x*1.9, q*1.7, 2.45), y, seg=24, seg2=9); lathe([(.4, 0), (.42, .05), (.12, .75), (0, .85)], (x*1.9, q*1.7, 2.5), b, 24)
            rod((x*1.9, q*1.7, 3.3), (x*1.9, q*1.7, 3.6), .012, 'steel'); extr([(0, 0), (.3, .1), (0, .2)], .015, (x*1.9, q*1.7, 3.38), r)
    box(1.6, .8, .25, (0, -2.15, 0), y, b=.11); tube([(-1.55, -1.7, 1.9), (-.8, -1.7, 2.3), (0, -1.7, 2.42), (.8, -1.7, 2.3), (1.55, -1.7, 1.9)], .19, y, 14, 4); box(.4, .5, .4, (2.6, 1.2, 0), 'plastic#5a6068'); tube([(2.4, 1.2, .2), (2.2, 1.2, .2), (1.95, 1.2, .15)], .12, 'cloth#8a9098', 10)


@asset('play', 'mask-carnival-venetian', PY+' visual-novel', 'masquerade costume')
def _():
    with at(0, 0, .28):
        def f(u, v):
            a = (u-.5)*2.5
            x = .115*math.sin(a)*1.05
            z = (v-.5)*(.1+.035*math.sin(abs(a)*1.6))+.025*abs(math.sin(a))
            return x, -.09*math.cos(a)-.02*math.exp(-(a/.18)**2)*(1-v)+.0, z
        nu, nv = 36, 14
        V, keep = [], []
        for j in range(nv+1):
            for i in range(nu+1):
                V.append(f(i/nu, j/nv))
        V = np.array(V)
        for i in range(nu):
            for j in range(nv):
                q = [j*(nu+1)+i, j*(nu+1)+i+1, (j+1)*(nu+1)+i+1, (j+1)*(nu+1)+i]
                c = V[q].mean(0)
                if min(math.hypot((c[0]-s*.047)/.026, (c[2]-.005)/.014) for s in sides()) < 1:
                    continue
                keep += [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
        emit(V, keep, 'gloss#7a1f6a'); emit(V+[0, .004, 0], [k[::-1] for k in keep], 'gold')
        for s in sides():
            tube([(s*.047+.029*math.cos(t), -.0905*math.cos((s*.047+.029*math.cos(t))/.115)-.004, .005+.017*math.sin(t)) for t in np.linspace(0, TAU, 20, endpoint=False)], .0035, 'gold', 6, 0, True)
        tube([f(u, 1) for u in np.linspace(0, 1, 26)], .004, 'gold', 6, 0); tube([f(u, 0) for u in np.linspace(0, 1, 26)], .004, 'gold', 6, 0); ball(.014, (0, -.098, .055), 'gem#2ac0a0', s=(.9, .5, 1.2))
        for i in range(7):
            a = -.6+i*.2
            plume([(.02*math.sin(a), -.085, .05), (.1*math.sin(a), -.07, .14), (.2*math.sin(a), -.04, .2+.06*math.cos(a*2))], .045, 14, 'leaf', ('#2ac0a0', '#7a3ad0') if i % 2 else ('#f0c040', '#e84a8a'), .009, r=(.0025, .001))
    rod((.12, -.02, .28), (.15, -.02, 0), .005, 'gold')


# ---- winter holidays
XM = 'life-sim merge-puzzle match-3 endless-runner'


@asset('nature', 'christmas-tree-decorated', XM, 'holiday festive ornaments')
def _():
    rod((0, 0, 0), (0, 0, 2.1), .06, 'bark', .015); lathe([(0, 0), (.16, 0), (.2, .24), (0, .24)], m='gloss#c8202a', seg=26); torus(.2, .015, (0, 0, .23), 'gold', seg=28, seg2=6)
    R = lambda z: .82*(1-(z-.35)/1.85)+.02
    for j in range(16):
        z = .4+j*.106
        r = R(z)
        n = max(6, int(24*r+6))
        for i in range(n):
            a = i*TAU/n+j*.37
            leaf(r*1.0, .17, (0, 0, z+.13), 'leaf', (0, 12, math.degrees(a)), droop=.25, n=3, t=0, tint=('#1f5a34', '#3f8a4a'))
    C = ('#d8202a', '#f0c030', '#3f7fd8', '#e8e8f0')
    for i in range(44):
        t = (i+.5)/44
        z = .42+1.55*t
        a = i*2.4
        r = R(z)*.93
        ball(.034 if i % 3 else .026, (r*math.cos(a), r*math.sin(a), z-.02), ('gloss' if i % 2 else 'glow')+C[i % 4]+('' if i % 2 else '*1.2'), seg=12, rows=8)
    tube([(R(z)*.97*math.cos(q), R(z)*.97*math.sin(q), z) for q, z in ((k*.3, .42+k*.0142) for k in range(105))], .011, 'gold', 5, 0)
    with at(0, 0, 2.2):
        loft([[(x*k, y, z*k) for x, z in star(5, .13, .055)] for y, k in ((-.035, .05), (0, 1), (.035, .05))], 'glow#ffe060*1.4', soft=5)


@asset('creatures', 'reindeer-red-nose', XM, 'christmas holiday deer')
def _():
    quadruped(1.0, .95, .19, neck=(.2, .34), head=(.1, .26), leg=.045, coat='#8a5a3a', belly='#d8b890', sock='#5a3a26', tail=('thin', .12), ears=('point', .1), nose='#e81a1a', hoof='#2a1c14')
    P = None
    for s in sides():
        q = spline([(s*.045, -.56, 1.27), (s*.16, -.48, 1.46), (s*.26, -.52, 1.64), (s*.24, -.62, 1.8)], 4)
        tube(q, list(np.linspace(.018, .007, len(q))), 'bone#a8865a', 8, 0)
        for k, d in ((3, (.02, -.12, .1)), (6, (.12, 0, .1)), (9, (.1, .05, .1))):
            p = np.array(q[min(k, len(q)-1)])
            tube([tuple(p), tuple(p+np.array([s*d[0]*.6, d[1]*.6, d[2]*.4])), tuple(p+np.array([s*d[0], d[1], d[2]]))], [.012, .01, .004], 'bone#a8865a', 7)
    ball(.036, (0, -.885, 1.135), 'gloss#e81a1a', seg=14, rows=10)
    torus(.13, .022, (0, -.5, 1.05), 'cloth#c8202a', rot=(48, 0, 0), seg=26, seg2=8); ball(.03, (0, -.62, .95), 'gold')


@asset('vehicles', 'santa-sleigh-gifts', XM, 'christmas holiday')
def _():
    r = 'gloss#b81f2a'
    for s in sides():
        tube([(s*.5, 1.1, .1), (s*.5, -.6, .06), (s*.5, -1.3, .1), (s*.5, -1.7, .4), (s*.5, -1.55, .72), (s*.5, -1.35, .6)], .035, 'gold', 9, 5); [rod((s*.5, y, .08), (s*.45, y, .42), .025, 'gold') for y in (-.7, .1, .8)]
        o = spline([(-1.0, .42), (.9, .42), (1.2, .8), (1.3, 1.5), (1.05, 1.5), (.75, 1.05), (.1, .85), (-.6, .9), (-1.1, 1.15), (-1.4, 1.0), (-1.25, .6)], 4, True)
        extr(o, .06, (s*.52, 0, 0), r, 'yz', b=.02); tube([(s*.56, y, z) for y, z in o], .016, 'gold', 6, 0, True); extr(star(5, .12, .05), .02, (s*.56, .5, .72), 'gold', 'yz')
    box(1.02, 2.1, .06, (0, -.05, .42), r); box(1.0, .08, .55, (0, -1.15, .45), r, (18, 0, 0)); box(1.0, .1, .95, (0, 1.05, .5), r, (-10, 0, 0)); box(.98, .45, .12, (0, -.25, .72), 'cloth#f0e8dc', b=.04); box(.98, .1, .42, (0, .02, .75), 'cloth#f0e8dc', b=.04); box(.98, .3, .26, (0, -.2, .46), 'walnut')
    blob(.42, (0, .55, .95), 'cloth#7a4a2a', (1.0, .85, 1.05), n=.1, sub=3)
    for i, (x, y, z, c, d) in enumerate(((-.22, .45, 1.28, '#3f8fd0', '#f0f0ec'), (.2, .5, 1.3, '#4ab060', '#e8304a'), (0, .7, 1.36, '#f0c030', '#c8202a'))):
        with at(x, y, z, (10*i-10, 12-10*i, i*35)):
            box(.24, .24, .2, m='gloss'+c, b=.005); [box(.246 if k else .05, .05 if k else .246, .206+.001*k, (0, 0, -.002-.001*k), 'cloth'+d, b=0) for k in range(2)]


@asset('play', 'stocking-fireplace-mantel', XM, 'christmas holiday cosy')
def _():
    b = 'brick#9a5040'
    [box(.35, .5, 1.1, (s*.65, 0, 0), b) for s in sides()]; box(1.65, .5, .3, (0, 0, 1.05), b); box(.95, .05, 1.05, (0, .22, 0), 'stone#2a2624'); box(1.95, .62, .08, (0, -.03, 1.35), 'walnut', b=.015); box(1.8, .9, .06, (0, -.15, -.02), 'stone#5a5650'); box(1.5, .4, 1.0, (0, .05, 1.43), b)
    [rod((-.25+i*.05, .02-.05*i, .12+.05*(i % 2)), (.25-i*.03, -.02+.05*i, .12+.06*i), .045, 'bark') for i in range(3)]; [flame(h, .07, (x, .0, .16)) for x, h in ((-.13, .32), (.02, .45), (.15, .3))]; [rod((-.38, y, .1), (.38, y, .1), .012, 'blackiron') for y in (-.12, .1)]; [rod((s*.3, -.15, 0), (s*.3, -.15, .3), .015, 'blackiron') for s in sides()]
    for i, c in enumerate(('#c8202a', '#2a7a3a', '#c8202a')):
        with at(-.55+i*.55, -.36, 1.3):
            sdf([((0, 0, 0), (0, 0, -.2), .05, .05, '#ffffff'), ((0, 0, -.22), (.07, 0, -.27), .05, .042, '#ffffff')], .02, 32, 'cloth'+c); cyl(.062, .05, (0, 0, -.02), 'fur#f8f4ec', b=.015); [rod((x, 0, .0), (x*1.2, .0, .09), .008, 'gloss'+d) for x, d in ((-.02, '#f0c030'), (.02, '#f4f4f0'))]
    for i in range(46):
        t = i/45
        x = -.95+1.9*t
        z = 1.43-.1*abs(math.sin(t*math.pi*3))
        [leaf(.09, .03, (x, -.33, z), 'leaf#2f6a3a', (a*60, rand(-40, 40), rand(0, 360)), t=0) for a in range(4)]
        if i % 4 == 0:
            ball(.018, (x, -.37, z), 'glow'+('#ffd060', '#ff5a4a', '#5ac0ff')[i//4 % 3]+'*1.4', seg=8, rows=6)
    [(cyl(.025, h, (x, -.1, 1.43), 'wax#f0e4cc', seg=14), flame(.05, .01, (x, -.1, 1.43+h))) for x, h in ((-.85, .16), (.85, .2), (-.78, .1))]
    torus(.2, .05, (0, -.17, 1.95), 'leaf#2f6a3a', axis='y', seg=26, seg2=8); [ball(.02, (.2*math.cos(a), -.22, 1.95+.2*math.sin(a)), 'gloss#c8202a', seg=9, rows=6) for a in np.arange(9)*TAU/9]; [torus(.045, .014, (s*.05, -.22, 1.75), 'cloth#c8202a', rot=(90, 0, s*15), seg=16, seg2=6) for s in sides()]


@asset('play', 'snow-globe-village', XM+' god-game', 'christmas ornament winter')
def _():
    lathe([(0, 0), (.09, 0), (.095, .015), (.085, .03), (.08, .055), (.075, .06), (0, .06)], m='mahogany', seg=40); torus(.079, .004, (0, 0, .058), 'gold', seg=40, seg2=6); ball(.095, (0, 0, .135), 'glass', seg=36, rows=22, lo=-52); lathe([(0, .012), (.05, .006), (.072, 0), (0, 0)], (0, 0, .062), 'snow', 28)
    with at(-.012, .005, .072):
        box(.036, .03, .024, m='wood#a8683a', b=.001); gable(.036, .03, .018, (0, 0, .024), 'snow', 'wood#a8683a', .005, .004); box(.007, .002, .012, (0, -.016, 0), 'walnut', b=0); [box(.006, .002, .006, (s*.011, -.016, .009), 'glow#ffd070*1.6', b=0) for s in sides()]; box(.006, .006, .016, (.01, .004, .036), 'brick')
    for x, y, h in ((.032, .012, .045), (-.045, .01, .035), (.02, -.03, .028), (.005, .038, .05)):
        cyl(.002, .01, (x, y, .068), 'bark', seg=6); [lathe([(h*(.33-.08*k), 0), (0, h*.42)], (x, y, .074+h*.24*k), 'leaf#2f6a44' if k % 2 == 0 else 'snow', 10) for k in range(3)]
    [ball(.0014, (.075*math.sqrt(1-z*z*.8)*math.cos(a)*q, .075*math.sqrt(1-z*z*.8)*math.sin(a)*q, .14+.07*z), 'snow', seg=5, rows=4) for a, z, q in ((i*2.4, -1+1.9*i/45+.0, rand(.4, 1)) for i in range(45))]


@asset('characters', 'elf-toymaker', XM+' '+RPG, 'christmas holiday helper')
def _():
    c, r, l = person(1.15, top='#2a8a3a', low='#c8202a', shoe='#2a8a3a', hair='#c87a30', head=1.35, eye='gloss#2a6a3a', sk='#f0c0a0', belt='plastic#1c1a1a', arms=(((-.2, -.02, .63), (-.15, -.17, .58)), ((.2, -.02, .63), (.15, -.17, .58))))
    q = .105*1.15/1.75*1.35
    tube([tuple(c+[0, .01, q*.55]), tuple(c+[0, .03, q*1.7]), tuple(c+[.08, .05, q*2.3]), tuple(c+[.17, .05, q*1.9])], [q*1.14, q*.75, q*.35, q*.1], 'cloth#2a8a3a', 18, 5); ball(.024, tuple(c+[.18, .05, q*1.8]), 'gold'); torus(q*1.1, q*.2, tuple(c+[0, .01, q*.6]), 'fur#f8f4ec', rot=(-8, 0, 0), seg=26, seg2=8)
    [leaf(.11, .06, tuple(c+[s*q*.85, 0, q*.05]), 'skin#f0c0a0', (90, -25, 0 if s > 0 else 180), droop=.1, t=.006) for s in sides()]
    lathe([(.07, .03), (.15, -.015), (.15, -.03), (.06, .01)], (0, 0, .93), 'cloth#c8202a', 20, flute=(10, .16)); [ball(.012, (0, -.098, .72+i*.06), 'gold', seg=9, rows=6) for i in range(3)]
    p = (np.array(r)+np.array(l))/2
    with at(p[0], p[1]-.05, p[2]-.02):
        box(.15, .13, .13, m='gloss#e8b030', b=.004); [box(.154 if k else .03, .03 if k else .134, .135+.002*k, (0, 0, -.002-.001*k), 'cloth#c8202a', b=0) for k in range(2)]; [torus(.024, .007, (s*.024, 0, .145), 'cloth#c8202a', rot=(78, 0, s*20), seg=16, seg2=6) for s in sides()]


@asset('play', 'sled-wooden-toboggan', XM+' skate-and-extreme-sports', 'winter snow')
def _():
    for s in sides():
        tube([(s*.2, .55, .03), (s*.2, -.4, .03), (s*.2, -.6, .1), (s*.2, -.62, .24), (s*.2, -.5, .27)], .016, 'gloss#c8202a', 9, 5, flat=1.5); [rod((s*.2, y, .03), (s*.17, y, .2), .014, 'gloss#c8202a') for y in (-.3, .1, .45)]
    [box(.44, .05, .025, (0, y, .19), 'oak') for y in (-.3, .1, .45)]; [box(.085, 1.1, .018, (-.18+i*.09, .04, .215), 'wood#c89a62', b=.005) for i in range(5)]; rod((-.24, -.5, .27), (.24, -.5, .27), .016, 'oak'); rope([(-.2, -.52, .27), (-.12, -.85, .1), (0, -.95, .05), (.12, -.85, .1), (.2, -.52, .27)], .008)
    box(.42, .34, .04, (0, .3, .234), 'cloth#c8202a', b=.015); [box(.424, .04, .041, (0, .3+q*.09, .2345), 'cloth#f0e8dc', b=0) for q in (-1, 1)]


@asset('play', 'ice-skates-pair', XM+' skate-and-extreme-sports', 'winter sport rink')
def _():
    for s in sides():
        with at(s*.1, s*.03, .0, (0, 0, s*10)):
            sdf([((0, .06, .14), (0, .065, .27), .045, .052, '#ffffff'), ((0, .05, .115), (0, -.09, .09), .045, .036, '#ffffff'), ((0, -.09, .09), (0, -.13, .088), .036, .03, '#ffffff')], .025, 46, 'gloss#f8f8f4'); extr(spline([(-.165, .06), (-.13, .05), (.1, .05), (.11, .07), (-.13, .068)], 3, True), .062, m='walnut', plane='yz', b=.004); box(.045, .05, .03, (0, .075, .045), 'walnut')
            extr(spline([(-.19, .03), (-.17, .0), (.14, .0), (.15, .02), (-.16, .022), (-.18, .045)], 3, True), .004, m='chrome', plane='yz', b=0); [box(.008, .022, .035, (0, y, .018), 'chrome') for y in (-.09, .08)]
            [rod((-.02, -.055+.012*i, .137+.03*i), (.02, -.055+.012*(i+.5), .137+.03*(i+.5)), .003, 'cloth#c8202a', seg=5) for i in range(5)]; [rod((.02, -.055+.012*i, .137+.03*i), (-.02, -.055+.012*(i+.5), .137+.03*(i+.5)), .003, 'cloth#c8202a', seg=5) for i in range(5)]; [torus(.016, .003, (q*.016, .008, .285), 'cloth#c8202a', rot=(80, 0, q*20), seg=12, seg2=5) for q in sides()]; torus(.053, .01, (0, .065, .305), 'fur#f0ece4', seg=22, seg2=7)


@asset('play', 'nutcracker-soldier', XM, 'christmas toy wooden')
def _():
    r, b, g = 'gloss#c8202a', 'gloss#1f3f8a', 'gold'
    box(.18, .14, .03, m='gloss#2a6a3a', b=.006)
    for s in sides():
        cyl(.03, .16, (s*.036, 0, .04), 'gloss#f4f4f0'); cyl(.034, .07, (s*.036, 0, .035), 'black'); ball(.034, (s*.036, -.02, .045), 'black', s=(1, 1.5, .6))
        cyl(.024, .15, (s*.092, 0, .27), r); ball(.02, (s*.092, 0, .255), 'skin#f0c8a0'); cyl(.027, .025, (s*.092, 0, .275), 'gloss#f4f4f0'); lathe([(0, .02), (.035, .012), (.04, 0), (0, 0)], (s*.09, 0, .42), g, 18); [rod((s*.09+.036*math.cos(a), .036*math.sin(a), .42), (s*.09+.038*math.cos(a), .038*math.sin(a), .397), .004, g, seg=5) for a in np.arange(10)*TAU/10]
    lathe([(0, 0), (.06, 0), (.055, .05), (.07, .22), (.05, .25), (0, .25)], (0, 0, .19), r, 26); torus(.058, .009, (0, 0, .235), 'gloss#f4f4f0', seg=26, seg2=6); box(.03, .012, .025, (0, -.062, .222), g); [ball(.007, (s*.022, -.066+.004*abs(i-1), .285+i*.04), g, seg=9, rows=6) for s in sides() for i in range(3)]
    cyl(.048, .11, (0, 0, .43), 'skin#f0c8a0', seg=26, b=.012); box(.04, .02, .045, (0, -.045, .43), 'skin#f0c8a0'); box(.036, .006, .016, (0, -.056, .458), 'white', b=0); [rod((-.018+i*.009, -.0595, .458), (-.018+i*.009, -.0595, .474), .0008, 'black', seg=4) for i in range(5)]; ball(.012, (0, -.053, .497), 'skin#e8a888'); [ball(.008, (s*.02, -.046, .512), 'black', s=(1, .5, 1.2), seg=9, rows=6) for s in sides()]; [tube([(0, -.055, .483), (s*.025, -.055, .48), (s*.042, -.045, .49)], [.007, .007, .002], 'fur#f4f0e8', 7) for s in sides()]; blob(.03, (0, -.04, .425), 'fur#f4f0e8', (1.1, .6, 1.2), n=.15, sub=2); ball(.052, (0, .012, .49), 'fur#f4f0e8', s=(1.02, .85, 1.0), seg=16, rows=10)
    cyl(.052, .11, (0, 0, .54), b, r2=.06, seg=26); torus(.053, .006, (0, 0, .545), g, seg=26, seg2=6); extr(star(8, .024, .011), .008, (0, -.058, .595), g); plume([(0, -.03, .65), (0, -.03, .71), (0, -.0, .76)], .035, 10, 'leaf#c8202a', ('#c8202a', '#e85a5a'), .012, r=(.004, .002))
    rod((-.115, -.03, .2), (-.115, -.03, .5), .006, 'steel'); rod((-.115, -.03, .5), (-.115, -.03, .56), .008, 'steel', .001)


@asset('food', 'gingerbread-house', XM+' cooking-and-time-management', 'christmas candy sweet')
def _():
    g = 'food#b8743a'
    box(.42, .38, .015, m='snow', b=.004); box(.24, .2, .13, (0, 0, .015), g, b=.003); gable(.24, .2, .12, (0, 0, .145), 'food#a8642e', g, .025, .012)
    ic = 'gloss#fbfbf8'
    for s in sides():
        for i in range(12):
            ball(.008, (-.137+i*.0249, s*.127, .117), ic, seg=8, rows=5)
        tube([(s*.145, -.125, .118), (s*.145, 0, .278), (s*.145, .125, .118)], .007, ic, 7, 0); [tube([(s*.121, q*.1, .015), (s*.121, q*.1, .145)], .005, ic, 6, 0) for q in sides()]
        for i in range(5):
            for j in range(3):
                t = .2+.27*j
                lathe([(0, .008), (.008, .006), (.011, 0)], (-.11+i*.055+.012*(j % 2), -s*.125*(1-t), .13+.155*t), 'gloss'+('#e8304a', '#4ac060', '#f0c020', '#3f9ae0')[(i+j) % 4], 12, (s*52, 0, 0))
    extr(np.vstack([[(-.026, 0), (.026, 0)], [(.026*math.cos(t), .055+.026*math.sin(t)) for t in np.linspace(0, math.pi, 10)]]), .008, (0, -.102, .015), 'food#7a4420'); tube([(-.03, -.107, .015), (-.03, -.107, .07), (0, -.107, .1), (.03, -.107, .07), (.03, -.107, .015)], .004, ic, 6, 3); ball(.005, (.014, -.108, .045), 'gloss#f0c020')
    for s in sides():
        box(.045, .006, .045, (s*.075, -.101, .06), 'glow#ffd880*.7', b=0); [rod((s*.075-.024, -.105, z), (s*.075+.024, -.105, z), .003, ic, seg=6) for z in (.06, .0825, .105)]; [rod((s*.075+x, -.105, .06), (s*.075+x, -.105, .105), .003, ic, seg=6) for x in (-.024, 0, .024)]
        with at(s*.16, -.14, .015):
            rod((0, 0, 0), (0, 0, .06), .005, ic); ball(.022, (0, 0, .075), 'gloss'+('#e8304a' if s > 0 else '#4ac060'), s=(1, .4, 1))
    box(.035, .035, .08, (.06, .04, .22), g); blob(.024, (.06, .04, .3), 'gloss#fbfbf8', (1, 1, .5), n=.1, sub=2); None
