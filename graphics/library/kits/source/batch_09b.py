"""Batch 9: ancient Egypt and Greece, garden, music, film and heist, bridges and ports."""
from families import *  # noqa: F401,F403

AN = 'open-world-rpg puzzle-platformer grand-strategy'


# ---- Egypt and Greece
@asset('fantasy', 'anubis-statue-seated', AN+' dungeon-crawler', 'egypt jackal god tomb')
def _():
    b, g = 'stone#24262c', 'gold'
    box(.8, 1.3, .16, m='sandstone', b=.015); box(.66, 1.1, .12, (0, .03, .16), 'sandstone', b=.01); box(.56, .56, .5, (0, .2, .28), b, b=.02); box(.56, .12, 1.1, (0, .48, .28), b, b=.02); [box(.58, .57, .04, (0, .2, z), g, b=.004) for z in (.3, .72)]
    P = [((0, .3, .85), (0, .3, 1.3), .14, .19, '#ffffff'), ((0, .28, 1.4), (0, .26, 1.6), .08, .075, '#ffffff'), ((0, .22, 1.68), None, (.095, .12, .1), 0, '#ffffff'), ((0, .12, 1.67), (0, -.1, 1.62), .06, .032, '#ffffff')]
    for s in sides():
        P += [((s*.12, .22, .86), (s*.13, -.22, .86), .1, .085, '#ffffff'), ((s*.13, -.22, .84), (s*.13, -.2, .36), .08, .055, '#ffffff'), ((s*.13, -.2, .33), (s*.13, -.36, .315), .055, .04, '#ffffff'), ((s*.2, .3, 1.34), (s*.27, .22, 1.06), .07, .055, '#ffffff'), ((s*.27, .22, 1.06), (s*.16, -.1, .98), .05, .04, '#ffffff'), ((s*.055, .27, 1.74), (s*.09, .3, 2.05), .042, .008, '#ffffff')]
    V = sdf(P, .018, 84, b)
    for s in sides():
        ball(.016, (s*.06, front(V, s*.06, 1.71)+.002, 1.71), g, s=(1.2, .6, .7), seg=10, rows=7); torus(.062, .012, (s*.245, .235, 1.15), g, rot=(24, s*14, 0), seg=18, seg2=6)
    lathe([(.1, .1), (.21, 0), (.2, -.03), (.09, .08)], (0, .29, 1.38), g, 26); box(.22, .3, .035, (0, .0, .93), 'gold', b=.01); torus(.19, .02, (0, .3, .98), g, seg=26, seg2=7)


@asset('fantasy', 'canopic-jar-set', AN, 'egypt tomb burial urn')
def _():
    box(1.0, .3, .06, m='sandstone', b=.01)
    for i, x in enumerate((-.36, -.12, .12, .36)):
        with at(x, 0, .06):
            lathe([(0, 0), (.06, 0), (.075, .05), (.09, .2), (.085, .25), (.06, .27), (0, .27)], m='marble#e8d8b8', seg=28, sm=2); box(.07, .01, .13, (0, -.084, .07), 'gold', b=.002); [box(.012, .006, .02, (-.02+.02*(k % 3), -.0905, .085+.032*(k//3)), 'paint#2a4a8a', (0, 0, 0), b=0) for k in range(9)]; torus(.0885, .006, (0, 0, .225), 'paint#2a6a9a', seg=28, seg2=6)
            c = 'marble#e8d8b8'
            W = '#ffffff'
            q = [[((0, 0, .32), None, (.05, .055, .06), 0, W)], [((0, .01, .33), None, (.045, .05, .045), 0, W), ((0, -.03, .33), (0, -.09, .315), .027, .015, W)]+[((s*.025, .02, .365), (s*.035, .025, .42), .014, .004, W) for s in sides()], [((0, 0, .325), None, (.045, .05, .05), 0, W), ((0, -.045, .325), (0, -.075, .3), .016, .004, W)], [((0, 0, .325), None, (.05, .045, .05), 0, W), ((0, -.03, .31), (0, -.065, .305), .03, .024, W)]+[((s*.042, .01, .355), None, (.017, .01, .018), 0, W) for s in sides()]][i]
            V = sdf(q+[((0, 0, .27), (0, 0, .29), .05, .045, W)], .01, 36, c); eyes(.02, front(V, .02, .34)+.002, .34, .0065, 'black', shine=False)
            if i == 0:
                sheet(lambda u, v: ((.062+.018*(1-v))*math.sin((u-.5)*4.6), .012-(-.0)+(.058+.014*(1-v))*-math.cos((u-.5)*4.6)*-1, .275+v*.095), 18, 4, 'paint#2a4a8a', .006)


@asset('vehicles', 'chariot-egyptian-war', AN+' real-time-tactics', 'ancient horse cart battle')
def _():
    w, g = 'walnut', 'gold'
    for s in sides():
        with node('wheel_'+'lr'[s > 0], s*.72, .2, .48):
            torus(.44, .035, m=w, axis='x', seg=40, seg2=9); torus(.475, .012, m='bronze', axis='x', seg=40, seg2=6); cyl(.06, .2, m=g, axis='x', c=True, seg=18); [rod((0, 0, 0), (0, .43*math.cos(a), .43*math.sin(a)), .02, w, .016) for a in np.arange(6)*TAU/6]
    rod((-.8, .2, .48), (.8, .2, .48), .03, w); tube([(0, .4, .5), (0, -.5, .5), (0, -1.2, .8), (0, -2.4, 1.05)], .035, w, 10, 5); rod((-.6, -2.35, 1.07), (.6, -2.35, 1.07), .028, w); [tube([(s*.3-.13, -2.35, 1.07), (s*.3-.14, -2.3, .9), (s*.3, -2.28, 1.2), (s*.3+.14, -2.3, .9), (s*.3+.13, -2.35, 1.07)], .018, g, 7) for s in sides()]
    box(1.1, .8, .05, (0, .1, .55), w, b=.01)
    sheet(lambda u, v: (.53*math.cos(math.pi*u), .45-.9*math.sin(math.pi*u)**.8, .58+v*(.32+.4*math.sin(math.pi*u))), 30, 6, 'leather#a8502a', .025)
    tube([(.53*math.cos(math.pi*u), .45-.9*math.sin(math.pi*u)**.8, .58+(.32+.4*math.sin(math.pi*u))) for u in np.linspace(0, 1, 17)], .022, g, 8, 2); extr(circ(.17, 26), .03, (0, -.475, .92), g); extr(star(8, .13, .05), .045, (0, -.475, .92), 'gloss#2a4a9a')
    with at(.5, .02, .75, (14, 0, 0)):
        cyl(.06, .5, m='leather#6a3a20', r2=.075); [rod((rand(-.03, .03), rand(-.03, .03), .1), (rand(-.05, .05), rand(-.05, .05), .72), .006, 'pine') for _ in range(5)]
    rod((-.52, .05, .6), (-.6, .3, 2.1), .014, 'pine'); None


@asset('fantasy', 'scarab-amulet-gold', AN+' escape-room-and-hidden-object', 'egypt beetle treasure')
def _():
    g, b = 'gold', 'gloss#1a5ab0'
    sdf([((0, .02, .035), None, (.075, .1, .04), 0, '#ffffff'), ((0, -.09, .03), None, (.05, .035, .028), 0, '#ffffff')], .012, 56, b); box(.003, .15, .012, (0, .05, .068), g, (-6, 0, 0), b=0); tube([(.07*math.sin(t), -.045-.012*math.cos(t), .03+.043*math.cos(t)) for t in np.linspace(-1.5, 1.5, 13)], .004, g, 6, 2)
    for s in sides():
        [tube([(s*.05, y, .02), (s*(.11+.0), y+d, .035), (s*.13, y+d*2.2, .003)], [.008, .007, .004], g, 7) for y, d in ((-.07, -.03), (.0, .005), (.06, .035))]
        for i in range(7):
            a = math.radians(-32+i*13)
            leaf(.17+.012*(3-abs(i-3)), .035, (s*.07, .0+.01*i, .02+.0009*i), 'gloss'+('#c8302a', '#1a5ab0', '#2a9a8a')[i % 3], (0, -4, math.degrees(a) if s > 0 else 180-math.degrees(a)), droop=.05, t=.004, fold=0)
        [ball(.008, (s*.022, -.115, .038), g, seg=10, rows=7)]
    cyl(.035, .012, (0, -.165, .025), 'gem#e05a20', seg=26); torus(.037, .005, (0, -.165, .031), g, seg=26, seg2=6)


@asset('fantasy', 'pharaoh-burial-mask', AN+' escape-room-and-hidden-object', 'egypt gold treasure tomb')
def _():
    g, b = 'gold', 'gloss#1a3a8a'
    box(.4, .3, .08, m='marble#3a3a40', b=.012); cyl(.05, .12, (0, 0, .08), 'black')
    V = sdf([((0, .0, .52), None, (.105, .1, .145), 0, '#f0b840'), ((0, -.09, .52), (0, -.112, .485), .012, .018, '#f0b840'), ((0, -.088, .435), None, (.034, .02, .012), 0, '#f0b840'), ((0, -.07, .39), None, (.03, .035, .025), 0, '#f0b840'), ((0, .02, .4), (0, .02, .2), .06, .1, '#f0b840')], .014, 66, g)
    def hood(u, v):
        t = (u-.5)*4.3
        r = .118+.075*max(0, min(1, (v-.25)/.4))**1.0-(.1*(1-v/.25)**2.2 if v < .25 else 0)
        rib = .003*math.cos(v*TAU*13)
        return ((r+rib)*math.sin(t)*1.08, .025+(min(r, .15)+rib)*math.cos(t), .72-v*.5)
    sheet(hood, 44, 60, g, .012)
    for i in range(13):
        v = .16+i*.063
        tube([tuple(np.array(hood(u, v))*[1.018, 1.018, 1]+[0, 0, 0]) for u in np.linspace(.02, .98, 23)], .0065, b, 6, 0)
    for s in sides():
        y = front(V, s*.042, .53)
        ball(.021, (s*.042, y+.006, .53), 'white', s=(1.2, .5, .6), seg=16, rows=10); ball(.0105, (s*.042, y-.004, .53), 'black', s=(1, .4, 1), seg=12, rows=8); tube([(s*.014, front(V, s*.016, .553)-.001, .551), (s*.045, front(V, s*.045, .563), .563), (s*.085, front(V, s*.085, .548)-.002, .548)], .005, b, 6); tube([(s*.066, y+.004, .528), (s*.095, y+.03, .527)], .0045, b, 6, 0)
    tube([(0, -.07, .375), (0, -.095, .3), (0, -.115, .23)], [.015, .017, .021], b, 12, 4); lathe([(0, 0), (.16, 0), (.15, .03), (.1, .06), (0, .06)], (0, .02, .19), g, 32); [torus(.155-.02*i, .008, (0, .02, .206+.014*i), ('gloss#c8302a', b, 'gloss#2a9a8a')[i], seg=34, seg2=6) for i in range(3)]
    tube([(.0, -.09, .655), (0, -.125, .69), (0, -.1, .735), (0, -.135, .755)], [.012, .016, .014, .007], g, 9)


@asset('fantasy', 'amphora-greek-painted', AN, 'ancient pottery vase')
def _():
    k = 'gloss#1c1a1c'
    o = [(0, 0), (.09, 0), (.1, .02), (.06, .05), (.1, .15), (.18, .34), (.2, .48), (.17, .62), (.08, .7), (.06, .78), (.065, .86), (.1, .88), (.1, .91), (.08, .91), (.05, .8), (0, .8)]
    lathe(o, m='terracotta', seg=48, sm=2); f = lambda z: float(np.interp(z, [p[1] for p in o[2:11]], [p[0] for p in o[2:11]]))
    for z0, z1 in ((.0, .06), (.27, .29), (.575, .6), (.7, .88)):
        n = max(2, int((z1-z0)/.012))
        lathe([(f(z)+.0035 if z > .02 else .102, z) for z in np.linspace(z0, z1, n)], m=k, seg=48)
    for i in range(20):
        a = i*TAU/20
        [extr(np.array(p)*1.0, .008, ((f(.64)-.0)*math.cos(a), (f(.64)-.0)*math.sin(a), .612), k, b=0, rot=(-0, 0, math.degrees(a)+90)) for p in ([(-.018, 0), (.018, 0), (0, .045)],)]
        r = .203
        extr([(-.025, 0), (.02, 0), (.02, .035), (-.008, .035), (-.008, .015), (.006, .015), (.006, .024), (.012, .024), (.012, .007), (-.017, .007), (-.017, .042), (-.025, .042)], .008, ((f(.52)+.006)*math.cos(a), (f(.52)+.006)*math.sin(a), .52), k, b=0, rot=(0, 0, math.degrees(a)+90))
    for x0 in (0, 1, 2, 3):
        a = x0*TAU/4-math.pi/2+.0
        with at(.2*math.cos(a), .2*math.sin(a), .3, (0, 0, math.degrees(a)+90)):
            ball(.018, (0, -.0, .175), k, s=(1, .4, 1), seg=12, rows=8); extr([(-.03, .06), (.03, .06), (.022, .155), (-.03, .155)], .012, (0, .0, 0), k, b=.002); [rod((q*.015, .0, .07), (q*.045, .006, .0), .011, k, .007) for q in sides()]; rod((.02, -.002, .145), (.07, .002, .12), .007, k); rod((.07, -.0, .01), (.07, .004, .2), .004, k); extr(circ(.032, 18), .014, (-.035, -.002, .11), k, b=.002)
    [tube([(s*.06, 0, .84), (s*.15, 0, .83), (s*.19, 0, .74), (s*.16, 0, .6)], .015, k, 9) for s in sides()]


@asset('play', 'lyre-golden-harp', AN+' tap-rhythm', 'greek music strings')
def _():
    g = 'gold'
    lathe([(0, 0), (.16, 0), (.15, .03), (.05, .05), (.04, .09), (0, .09)], m='marble', seg=30); loft([[(x*w, y*d, z) for x, y in rrect(2, 2, .8, 4)] for z, w, d in ((.08, .05, .03), (.12, .12, .045), (.2, .15, .05), (.27, .12, .04), (.3, .07, .025))], g, sm=2); cyl(.045, .01, (0, -.05, .2), 'black', axis='y', seg=24)
    for s in sides():
        tube([(s*.09, 0, .26), (s*.19, 0, .36), (s*.21, 0, .52), (s*.14, 0, .68), (s*.17, 0, .8), (s*.23, 0, .82), (s*.24, 0, .77)], [.028, .026, .023, .02, .018, .014, .008], g, 12, 6); [ball(.022, (s*.245, 0, .765), g, seg=12, rows=8)]
    rod((-.19, 0, .7), (.19, 0, .7), .015, g); [ball(.024, (s*.195, 0, .7), g, seg=12, rows=8) for s in sides()]; box(.13, .02, .02, (0, -.055, .15), 'ebony'); [(rod((-.055+i*.0183, -.066, .165), (-.08+i*.0267, -.015, .7), .0017, 'chrome', seg=5), cyl(.007, .035, (-.08+i*.0267, 0, .7), 'brass', axis='y', c=True, seg=10)) for i in range(7)]


@asset('characters', 'hoplite-spear-warrior', AN+' real-time-tactics', 'greek soldier ancient')
def _():
    c, r, l = person(1.8, sk='#c89470', top='#a82a24', low='#c89470', shoe='#6a4428', hair='#2a1c14', hs='short', sleeve='#c89470', beard=('#2a1c14', .7), arms=(((-.23, .0, .62), (-.27, -.13, .66)), ((.2, -.08, .66), (.17, -.25, .64))))
    b = 'bronze'
    loft([[(x*w, y*d+.01, z) for x, y in rrect(2, 2, .8, 4)] for z, w, d in ((.98, .165, .125), (1.1, .16, .125), (1.28, .2, .145), (1.42, .185, .125), (1.47, .1, .08))], b, sm=2); [ball(.075, (s*.075, -.095, 1.33), b, s=(1.1, .5, .8), seg=16, rows=10) for s in sides()]; [box(.018, .008, .05, (0, -.128, 1.05+i*.05), 'gold', b=.002) for i in range(3)]
    [beam((.165*math.cos(a), .125*math.sin(a)+.01, .99), (.2*math.cos(a), .165*math.sin(a)+.01, .78), .05, .01, 'leather#7a4a2a', (math.cos(a), math.sin(a), 0)) for a in np.arange(16)*TAU/16]
    lathe([(.112, -.07), (.118, .02), (.112, .08), (.08, .13), (0, .15)], tuple(np.array(c)+[0, .008, .015]), b, 28); [extr([(-.03, -.13), (.012, -.12), (.03, .02), (-.03, .03)], .03, tuple(np.array(c)+[s*.075, -.08, .01]), b, rot=(0, 0, s*48), b=.004) for s in sides()]; box(.018, .03, .09, tuple(np.array(c)+[0, -.123, -.03]), b, b=.004)
    extr([(math.cos(t)*q, math.sin(t)*q*1.05) for q, T in ((.23, np.linspace(-.35, 2.6, 16)), (.13, np.linspace(2.6, -.35, 16))) for t in T], .035, tuple(np.array(c)+[0, .02, .02]), 'cloth#b8241c', 'yz', b=.008)
    [loft([[(s*.09+x*w, y*w-.01, z) for x, y in circ(1, 12)] for z, w in ((.1, .055), (.3, .068), (.46, .06), (.5, .066))], b) for s in sides()]
    with at(*(np.array(l)+[.0, -.05, .06]), rot=(0, 0, 14)):
        lathe([(0, .09), (.15, .075), (.3, .02), (.33, 0), (.36, .0), (.36, -.012), (.3, 0), (0, .06)], m=b, seg=40, rot=(90, 0, 0)); [extr(p, .03, (0, -.075, 0), 'paint#a82a24', b=.002) for p in ([(-.13, -.13), (-.075, -.13), (0, .07), (.075, -.13), (.13, -.13), (.03, .16), (-.03, .16)],)]
    x, y, _z = r
    rod((x, y, .02), (x, y, 2.25), .014, 'pine'); loft([[(x+a, y+b_, z) for a, b_ in ((-w, 0), (0, .009), (w, 0), (0, -.009))] for z, w in ((2.22, .012), (2.3, .035), (2.5, .001))], 'steel', soft=10); cyl(.018, .08, (x, y, 2.17), b)


@asset('fantasy', 'trojan-horse-siege', AN+' real-time-tactics', 'greek wooden giant wheels')
def _():
    w = 'wood#a87a48'
    box(2.4, 4.6, .25, (0, 0, .55), 'oak'); [(cyl(.5, .18, (s*1.32, y, .5), 'oak', axis='x', c=True, seg=26), cyl(.12, .24, (s*1.32, y, .5), 'iron', axis='x', c=True)) for s in sides() for y in (-1.6, 1.6)]
    for s in sides():
        for y in (-1.15, 1.2):
            beam((s*.55, y, .8), (s*.6, y*.95, 2.7), .5, .45, w, (0, 1, 0)); box(.62, .7, .2, (s*.55, y, .78), 'oak')
    for i in range(12):
        a = i*TAU/12
        extr([(-1.7, -.25), (1.75, -.25), (1.75, .25), (-1.7, .25)], .12, (.88*math.cos(a), 0, 3.3+.88*math.sin(a)), w, 'yz', b=.02, rot=(0, -math.degrees(a), 0))
    [cyl(.84, .1, (0, y, 3.3), w, axis='y', c=True, seg=24) for y in (-1.6, 1.6)]; [torus(.95, .05, (0, y, 3.3), 'iron', axis='y', seg=24, seg2=6) for y in (-1.2, 0, 1.2)]
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.42, -1.0, 3.9), (.42, -1.7, 3.2), (.28, -1.7, 5.4), (.28, -2.35, 5.1))], w); hull([(x*a, y, z) for x in sides() for a, y, z in ((.32, -1.55, 5.6), (.32, -1.75, 5.0), (.2, -3.0, 4.85), (.2, -2.95, 4.45), (.28, -2.1, 5.55))], w)
    [extr([(-.12, 0), (.12, 0), (0, .45)], .1, (s*.2, -1.65, 5.5), w) for s in sides()]; [cyl(.08, .1, (s*.275, -2.2, 5.25), 'black', axis='x', c=True) for s in sides()]; [box(.12, .3, .34, (0, -1.72+.13*i, 5.5-.24*i), 'oak', (38, 0, 0)) for i in range(8)]; tube([(0, 1.7, 3.7), (0, 2.3, 3.5), (0, 2.45, 2.6), (0, 2.35, 1.8)], [.12, .18, .16, .05], 'rope', 10)
    box(.05, .9, .75, (.885, 0, 2.95), 'oak'); [box(.04, .92, .06, (.915, 0, z), 'iron') for z in (3.05, 3.5)]


@asset('buildings', 'column-ionic-ruins', AN+' open-world-adventure', 'greek marble broken temple')
def _():
    m = 'marble#ece6d8'
    box(3.4, 1.4, .16, m=m, b=.02); box(3.2, 1.2, .16, (0, 0, .16), m, b=.02)
    for x, h, full in ((-1.1, 2.4, 1), (.15, 1.35, 0), (1.15, .7, 0)):
        box(.66, .66, .1, (x, 0, .32), m, b=.01); lathe([(0, 0), (.32, 0), (.33, .04), (.29, .07), (.3, .1), (.27, .13), (0, .13)], (x, 0, .42), m, 32); lathe([(0, 0), (.245, 0), (.215, h), (0, h)], (x, 0, .55), m, 80, flute=(20, .035))
        if full:
            box(.5, .46, .1, (x, 0, .55+h+.06), m, b=.03); [[torus(.045+.04*k, .02, (x+s*.27, q*.25, .55+h+.02), m, axis='y', seg=22, seg2=7) for k in range(3)] for s in sides() for q in sides()]; [cyl(.12, .5, (x+s*.27, 0, .55+h+.02), m, axis='y', c=True, seg=20) for s in sides()]; box(.7, .6, .08, (x, 0, .55+h+.15), m, b=.015); box(1.1, .55, .4, (x+.15, 0, .55+h+.23), m, (0, 0, 2), b=.03)
        else:
            rock(.44, .44, .22, (x, 0, .55+h-.06), 'stone#e4dece', sub=2)
    with at(.7, -1.15, .2, (0, 0, 18)):
        lathe([(0, -.45), (.21, -.45), (.2, .45), (0, .45)], m=m, seg=80, axis='z', rot=(0, 90, 0), flute=(20, .035))
    [rock(rand(.15, .35), rand(.15, .3), rand(.1, .2), (rand(-1.6, 1.6), rand(-1.4, -.8), 0), 'stone#e4dece', sub=2) for _ in range(6)]; [tuft(9, .2, .012, .06, at_=(x, y, 0)) for x, y in ((-1.5, -.85), (1.6, -.9), (.1, -.9), (1.75, .3))]


# ---- garden
GD = 'farming-sim life-sim virtual-pet'


@asset('buildings', 'greenhouse-glass-garden', GD, 'plants conservatory growing')
def _():
    w, W, D = 'white', 2.4, 3.2
    [box(.2, D, .4, (s*W/2, 0, 0), 'brick') for s in sides()]; box(W, .2, .4, (0, D/2, 0), 'brick'); [box(.7, .2, .4, (s*.85, -D/2, 0), 'brick') for s in sides()]; box(W, D, .06, m='concrete')
    for s in sides():
        [beam((s*W/2, -D/2+i*D/5, .4), (s*W/2, -D/2+i*D/5, 1.8), .06, .06, w) for i in range(6)]; [beam((s*W/2, -D/2+i*D/5, 1.8), (0, -D/2+i*D/5, 2.7), .05, .05, w, (0, 1, 0)) for i in range(6)]; box(.07, D+.08, .07, (s*W/2, 0, 1.78), w); box(.012, D, 1.36, (s*W/2, 0, .42), 'glass', b=0); beam((s*W/2, 0, 1.815), (0, 0, 2.705), D-.02, .012, 'glass', (0, 0, 1))
    box(.08, D+.2, .08, (0, 0, 2.69), w)
    for q in sides():
        extr([(-W/2, 1.8), (W/2, 1.8), (0, 2.68)], .012, (0, q*D/2, 0), 'glass', b=0); [box(.05, .05, (2.65-abs(x)*.75), (x, q*D/2, 0), w) for x in (-.5, .5)]
    box(W, .012, 1.4, (0, D/2, .4), 'glass', b=0); [box(.68, .012, 1.4, (s*.85, -D/2, .4), 'glass', b=0) for s in sides()]; box(1.05, .05, .06, (0, -D/2, 2.0), w)
    with node('door', -.48, -D/2, .06, (0, 0, -55)):
        [box(.06, .05, 1.9, (x, 0, 0), w) for x in (.03, .93)]; [box(.9, .05, .06, (.48, 0, z), w) for z in (0, .8, 1.86)]; box(.85, .012, 1.8, (.48, 0, .05), 'glass', b=0); ball(.03, (.88, -.05, .95), 'brass', seg=10, rows=7)
    for s in sides():
        box(.55, D-.4, .05, (s*.8, .1, .7), 'pine'); [box(.05, .05, .68, (s*.8+q*.22, y, .03), 'pine') for q in sides() for y in (-1.2, 1.4)]
        for i in range(6):
            with at(s*.8+rand(-.06, .06), -1.2+i*.5, .75):
                cup(.1, .17, .012, m='terracotta'); cyl(.088, .01, (0, 0, .15), 'soil'); [leaf(rand(.18, .3), .08, (0, 0, .16), 'leaf', (0, -rand(35, 75), j*72+rand(-10, 10)), t=.002) for j in range(6)]; [ball(.026, (rand(-.08, .08), rand(-.08, .08), rand(.26, .4)), 'gloss'+pick('#d8302a', '#f0a030', '#e05a9a'), seg=9, rows=6) for _ in range(3)]


@asset('tools', 'lawn-mower-petrol', GD+' job-simulator', 'garden grass cutting')
def _():
    r = 'paint#c8302a'
    loft([[(x*w, y*d, z) for x, y in rrect(2, 2, .5, 4)] for z, w, d in ((.07, .27, .34), (.16, .27, .34), (.21, .22, .28), (.23, .15, .2))], r); cyl(.12, .12, (0, 0, .22), 'gunmetal', seg=26); cyl(.1, .06, (0, 0, .34), 'black', seg=26); [box(.26, .006, .1, (0, -.06+i*.024, .235), 'steel', b=0) for i in range(6)]; box(.12, .1, .09, (.13, .02, .26), r, b=.02); cyl(.022, .02, (.13, .02, .35), 'black'); cyl(.03, .1, (-.12, -.08, .3), 'chrome', axis='y')
    for s in sides():
        for y, q in ((-.27, .09), (.27, .11)):
            wheel(q, .05, (s*.3, y, q), rim='white', spokes=0, side=s)
        tube([(s*.22, .28, .2), (s*.22, .62, .62), (s*.22, .95, 1.0)], .013, 'steel', 9, 0)
    rod((-.22, .95, 1.0), (.22, .95, 1.0), .017, 'rubber'); rod((-.19, .91, 1.02), (.19, .91, 1.02), .006, 'chrome')
    loft([[(x*w, y0+y*d, z) for x, y in rrect(2, 2, .4, 3)] for z, w, d, y0 in ((.12, .16, .14, .5), (.3, .2, .2, .52), (.46, .2, .14, .48))], 'cloth#2a2e2a'); tube([(.22, .9, .98), (.24, .5, .6), (.1, .1, .4)], .005, 'black', 6)


@asset('play', 'garden-gnome-fishing', GD, 'ornament statue lawn')
def _():
    rock(.34, .3, .12, (0, 0, 0), 'stone#8a8a80', sub=2)
    V = sdf([((0, .02, .2), None, (.085, .08, .085), 0, '#2a5ab0'), ((0, .01, .33), None, (.055, .055, .055), 0, '#f0b890'), ((0, -.045, .325), None, (.015, .016, .014), 0, '#e89078'), ((0, -.04, .27), (0, -.06, .18), .042, .008, '#f8f8f4'), ((-.08, 0, .25), (-.09, -.08, .2), .028, .024, '#2a5ab0'), ((.08, 0, .25), (.09, -.08, .2), .028, .024, '#2a5ab0'), ((-.09, -.09, .195), None, (.02, .02, .02), 0, '#f0b890'), ((.09, -.09, .195), None, (.02, .02, .02), 0, '#f0b890')]+[((s*.045, -.03, .14), (s*.05, -.13, .13), .035, .03, '#6a5a3a') for s in sides()]+[((s*.05, -.135, .12), (s*.055, -.155, .08), .03, .028, '#5a2f1a') for s in sides()], .009, 72, 'gloss#ffffff')
    tube([(0, .01, .345), (0, .015, .41), (0, .03, .47), (0, .055, .52)], [.064, .046, .025, .004], 'gloss#c8241c', 20, 4); torus(.06, .01, (0, .01, .352), 'gloss#c8241c', seg=26, seg2=7); eyes(.02, front(V, .02, .34)+.001, .34, .006); torus(.083, .01, (0, .02, .19), 'gloss#3a2418', seg=26, seg2=6); box(.03, .01, .024, (0, -.068, .178), 'gold', b=.003)
    tube([(.09, -.08, .19), (.095, -.2, .3), (.09, -.34, .4)], [.006, .005, .002], 'wood#c8a050', 7); rod((.09, -.34, .4), (.09, -.345, .1), .0012, 'white', seg=4)
    with at(*(.09, -.345, .06), (-80, 0, 0), .09):
        fish(1, [(.02, .03, 0, 0), (.12, .2, .3, 0), (.09, .15, .65, 0), (.02, .05, 1, 0)], m='gloss#f08030', fin='gloss#f0b040', eye=.05)


@asset('nature', 'bird-bath-stone', GD, 'garden fountain sparrow')
def _():
    m = 'stone#a8a498'
    box(.4, .4, .06, m=m, b=.012); lathe([(0, 0), (.17, 0), (.15, .05), (.08, .1), (.065, .2), (.085, .32), (.065, .45), (.06, .55), (.11, .62), (.28, .68), (.34, .76), (.33, .78), (.31, .765), (.2, .72), (0, .71)], (0, 0, .06), m, 40, sm=1); cyl(.3, .006, (0, 0, .808), 'liquid#5ab0c8', seg=36); [torus(r, .003, (.08, -.05, .814), 'liquid#8ad0e0', seg=26, seg2=4) for r in (.05, .09)]
    for x, y, a, c in ((-.29, -.13, 40, '#8a5a3a'), (.22, .24, 200, '#4a7ab0')):
        with at(x, y, .845, (0, 0, a)):
            V = sdf([((0, .02, .04), None, (.03, .045, .032), 0, c), ((0, -.025, .075), None, (.022, .022, .021), 0, c), ((0, -.005, .035), None, (.022, .025, .025), 0, '#f0e4d0')], .006, 46, 'fur#ffffff'); beam((0, .055, .05), (0, .12, .062), .02, .005, 'leaf'+c, (0, 0, 1)); rod((0, front(V, 0, .075)+.004, .075), (0, front(V, 0, .075)-.014, .073), .005, 'gloss#e8a030', .0005); eyes(.013, front(V, .013, .08)+.0005, .08, .0035); [rod((s*.01, 0, .012), (s*.011, -.004, -.004), .002, 'skin#c89060', seg=5) for s in sides()]; [leaf(.07, .03, (s*.026, .0, .05), 'leaf'+c, (0, 0, 90), droop=.1, t=.004) for s in sides()]
    [tuft(8, .12, .01, .05, at_=(.24*math.cos(a), .24*math.sin(a), 0)) for a in (.6, 2.4, 3.9, 5.4)]


@asset('nature', 'wheelbarrow-flowers-planted', GD, 'garden cart blossom')
def _():
    w = 'wood#7a9a8a'
    with node('wheel', 0, -.62, .2):
        torus(.17, .025, m='walnut', axis='x', seg=28, seg2=8); [rod((0, .16*math.cos(a), .16*math.sin(a)), (0, -.16*math.cos(a), -.16*math.sin(a)), .014, 'walnut') for a in (0, 1.05, 2.1)]; cyl(.035, .1, m='iron', axis='x', c=True)
    for s in sides():
        beam((s*.07, -.64, .2), (s*.3, .85, .52), .045, .045, 'walnut'); beam((s*.22, .3, .4), (s*.26, .36, 0), .045, .045, 'walnut', (1, 0, 0)); hull([(s*a, y, z) for a, y, z in ((.2, -.42, .36), (.24, .36, .42), (.3, -.52, .66), (.36, .42, .66), (.17, -.42, .36), (.21, .36, .42), (.27, -.52, .66), (.33, .42, .66))], w)
    hull([(s*a, y, z) for s in sides() for a, y, z in ((.19, -.42, .36), (.29, -.52, .66), (.19, -.39, .36), (.29, -.49, .66))], w); hull([(s*a, y, z) for s in sides() for a, y, z in ((.23, .33, .42), (.34, .4, .66), (.23, .36, .42), (.34, .43, .66))], w); hull([(s*a, y, z) for s in sides() for a, y, z in ((.2, -.42, .36), (.24, .36, .42), (.2, -.42, .39), (.24, .36, .45))], w); hull([(s*a, y, z) for s in sides() for a, y, z in ((.2, -.4, .5), (.24, .32, .5), (.27, -.47, .62), (.31, .37, .62))], 'soil', .02)
    for i in range(26):
        x, y = rand(-.25, .25), rand(-.42, .32)
        h = rand(.12, .28)
        rod((x, y, .6), (x*1.25, y*1.15, .6+h), .005, 'leaf#4a8a3a', seg=5); c = pick('#e8402a', '#f0c020', '#e87ab0', '#8a5ad0', '#f8f4e8')
        [leaf(.055, .035, (x*1.25, y*1.15, .6+h), 'leaf'+c, (0, -22, j*60), t=0, fold=.05) for j in range(6)]; ball(.014, (x*1.25, y*1.15, .605+h), 'leaf#e8a820', seg=8, rows=5); [leaf(.14, .04, (x, y, .61), 'leaf', (0, -rand(20, 60), rand(0, 360)), t=0) for _ in range(3)]


@asset('nature', 'rose-arch-trellis', GD+' visual-novel', 'garden wedding climbing flowers')
def _():
    w = 'white'
    arch = lambda r, y: [(-r, y, 0), (-r, y, 1.6)]+[(-r*math.cos(t), y, 1.7+r*math.sin(t)) for t in np.linspace(.15, math.pi-.15, 11)]+[(r, y, 1.6), (r, y, 0)]
    [tube(arch(.75, y), .025, w, 9, 2) for y in (-.3, .3)]; [rod((s*.75, -.3, z), (s*.75, .3, z), .012, w) for s in sides() for z in np.arange(.2, 1.7, .25)]; [rod((-.75*math.cos(t), -.3, 1.7+.75*math.sin(t)), (-.75*math.cos(t), .3, 1.7+.75*math.sin(t)), .012, w) for t in np.linspace(.2, 2.94, 9)]
    for y, ph in ((-.3, 0), (.3, 2)):
        q = arch(.75, y); n = 24
        tube([(p[0]+.05*math.sin(i*1.7+ph), p[1]+.05*math.cos(i*1.7+ph), p[2]) for i, p in enumerate(q)], .012, 'bark#5a6a3a', 6, 2)
        S_ = spline(q, 8)
        for i in range(330):
            p = np.array(S_[int(rand(0, len(S_)-1))])+[rand(-.09, .09), rand(-.1, .1), rand(-.07, .07)]
            leaf(rand(.1, .16), .08, tuple(p), 'leaf', (rand(-40, 40), rand(-60, 40), rand(0, 360)), t=0, fold=.1)
        for i in range(17):
            p = np.array(S_[int(rand(0, len(S_)-1))])+[rand(-.08, .08), -.09 if y < 0 else .09, rand(-.06, .06)]; c = pick('#e0305a', '#f08ab0', '#f8dce4')
            [ball(.022+.014*k, tuple(p+[0, 0, 0]), 'leaf'+c, s=(1, .75, .8), seg=8, rows=5) if k == 0 else [leaf(.042+.008*k, .045, tuple(p), 'leaf'+c, (0, -58+k*18, j*72+k*36), t=0, droop=-.2) for j in range(5)] for k in range(3)]


@asset('tools', 'garden-hose-reel', GD, 'watering sprinkler tap')
def _():
    g = 'plastic#3a8a4a'
    [beam((s*.24, q*.2, 0), (s*.24, 0, .34), .03, .04, g, (1, 0, 0)) for s in sides() for q in sides()]; [rod((-.24, y, .02), (.24, y, .02), .015, g) for y in (-.19, .19)]; [cyl(.21, .02, (s*.17, 0, .34), g, axis='x', c=True, seg=32) for s in sides()]; cyl(.06, .4, (0, 0, .34), g, axis='x', c=True)
    [torus(.09+.022*k, .012, (-.145+.026*i+.013*(k % 2), 0, .34), 'rubber#e0b820' if (i+k) % 9 else 'rubber#d0a010', axis='x', seg=28, seg2=6) for k in range(4) for i in range(12)]; rod((.24, 0, .34), (.3, 0, .34), .012, 'chrome'); box(.02, .03, .14, (.3, 0, .32), g); cyl(.014, .07, (.31, 0, .45), 'black', axis='x')
    tube([(.1, -.17, .34), (.12, -.24, .1), (.1, -.35, .015), (-.1, -.42, .015), (-.32, -.35, .015), (-.38, -.5, .02)], .012, 'rubber#e0b820', 8, 5)
    with at(-.385, -.52, .02, (0, 0, -8)):
        cyl(.018, .06, (0, -.0, 0), 'gloss#e07a20', axis='y', c=True); rod((0, -.03, 0), (0, -.14, .03), .013, g, .02); cyl(.028, .02, (0, -.15, .033), 'black', axis='y'); box(.014, .05, .05, (0, -.07, -.02), 'gloss#e07a20', b=.005)


@asset('home', 'picnic-table-parasol', GD, 'garden outdoor umbrella seat')
def _():
    w = 'pine'
    planks(1.7, .75, .04, 5, (0, 0, .72), w); [planks(1.7, .28, .04, 2, (0, s*.68, .43), w) for s in sides()]
    for x in (-.6, .6):
        [beam((x, s*.62, 0), (x, s*.22, .72), .1, .05, w, (1, 0, 0)) for s in sides()]; box(.05, 1.6, .1, (x+.055, 0, .33), w); box(.05, .72, .09, (x+.055, 0, .63), w)
    rod((0, 0, .02), (0, 0, 2.35), .022, 'white'); cyl(.2, .06, m='concrete')
    for i in range(8):
        a = i*TAU/8
        sheet(lambda u, v, a=a: (1.25*v*math.cos(a+u*TAU/8)*(1-.06*math.sin(u*math.pi)*v), 1.25*v*math.sin(a+u*TAU/8)*(1-.06*math.sin(u*math.pi)*v), 2.4-.42*v**1.5-.04*math.sin(u*math.pi)*v), 6, 6, 'cloth#d8402a' if i % 2 else 'cloth#f8f2e4', .008); rod((0, 0, 2.33), (1.23*math.cos(a), 1.23*math.sin(a), 1.95), .007, 'steel', seg=5)
    ball(.035, (0, 0, 2.42), 'white', seg=12, rows=8)
    with at(.4, -.12, .76):
        lathe([(0, 0), (.05, 0), (.06, .14), (.05, .2), (.056, .22), (.05, .22), (.045, .19), (.054, .14), (0, .008)], m='glass', seg=24); cyl(.052, .12, (0, 0, .01), 'liquid#f0c030', r2=.055); tube([(.054, 0, .18), (.1, 0, .17), (.1, 0, .09), (.058, 0, .07)], .007, 'glass', 7)
    with at(-.4, .1, .76):
        lathe([(0, 0), (.08, 0), (.13, .02), (.13, .025), (.08, .008), (0, .008)], m='ceramic', seg=28); hull([(0, -.08, .01), (.07, .06, .01), (-.07, .06, .01), (0, -.08, .06), (.07, .06, .06), (-.07, .06, .06)], 'food#e8c890', .008)


@asset('nature', 'topiary-spiral-hedge', GD+' open-world-adventure', 'garden bush formal pot')
def _():
    box(.52, .52, .42, m='stone#b8b0a0', b=.02, taper=1.12); box(.64, .64, .06, (0, 0, .42), 'stone#b8b0a0', b=.015); box(.5, .5, .02, (0, 0, .475), 'soil'); cyl(.03, 1.9, (0, 0, .48), 'bark')
    P = [((.0+(.3-.27*t)*math.cos(t*TAU*3.2)*1.0, (.3-.27*t)*math.sin(t*TAU*3.2), .72+1.5*t), .15-.1*t) for t in np.linspace(0, 1, 34)]
    tube([p for p, _ in P], [q*.85 for _, q in P], 'leaf#3a6a2a', 10, 1); ball(.13, (0, 0, 2.36), 'leaf#3a6a2a', seg=14, rows=9)
    for (p, q) in P:
        for _ in range(26):
            d = np.random.default_rng(int(rand(0, 1e9))).normal(size=3); d /= np.linalg.norm(d); leaf(.07, .045, tuple(np.array(p)+d*q*.82), 'leaf', (rand(-30, 30), -math.degrees(math.asin(d[2])), math.degrees(math.atan2(d[1], d[0]))), t=0, fold=.05, tint=('#2f5a24', '#5a8a3a'))
    for i in range(70):
        d = np.random.default_rng(i).normal(size=3); d /= np.linalg.norm(d); leaf(.07, .045, tuple(np.array((0, 0, 2.36))+d*.115), 'leaf', (0, -math.degrees(math.asin(d[2])), math.degrees(math.atan2(d[1], d[0]))), t=0, tint=('#2f5a24', '#5a8a3a'))


@asset('home', 'barbecue-kettle-grill', GD+' cooking-and-time-management', 'bbq charcoal sausages')
def _():
    k = 'gloss#1e2024'
    [rod((.2*math.cos(a), .2*math.sin(a), .55), (.33*math.cos(a), .33*math.sin(a), .04), .014, 'steel') for a in (-1.57, .52, 2.62)]; [cyl(.07, .03, (s*.29, .165, .07), 'rubber', axis='x', c=True, seg=20) for s in sides()]; lathe([(0, .0), (.12, .01), (.24, .08), (.29, .2), (.295, .23), (.285, .23), (.235, .09), (0, .02)], (0, 0, .5), k, 40, sm=1); cyl(.25, .02, (0, 0, .62), 'black', seg=30); [rock(.06, .06, .05, (.19*math.sqrt(i/16)*math.cos(i*2.4), .19*math.sqrt(i/16)*math.sin(i*2.4), .635), 'black' if i % 3 else 'glow#ff5a1a*1.3', sub=1) for i in range(17)]
    [rod((-math.sqrt(.283**2-y*y), y, .725), (math.sqrt(.283**2-y*y), y, .725), .004, 'chrome', seg=6) for y in np.linspace(-.26, .26, 15)]; torus(.284, .005, (0, 0, .725), 'chrome', seg=40, seg2=6)
    [(tube([(-.17, -.12+i*.055, .748), (-.09, -.115+i*.055, .752), (0, -.12+i*.055, .748)], .0175, 'food#a84a24', 10, 4), [ball(.0175, (x, -.12+i*.055, .748), 'food#a84a24', seg=10, rows=7) for x in (-.17, 0)]) for i in range(4)]; [cyl(.052, .02, (.12, -.1+i*.12, .73), 'food#6a3418', b=.007, seg=20) for i in range(2)]; [box(.045, .045, .03, (-.12+i*.055, .14, .735), 'gloss'+c, b=.006) for i, c in enumerate(('#d8302a', '#5a9a3a', '#f0b030', '#d8302a'))]; rod((-.18, .14, .75), (.15, .14, .75), .003, 'steel')
    with node('lid', 0, .29, .74, (-75, 0, 0)):
        lathe([(.295, 0), (.29, .03), (.22, .14), (.1, .19), (0, .2), (0, .19), (.09, .18), (.21, .13), (.28, .03), (.285, 0)], (0, -.29, 0), k, 40); [rod((s*.05, -.29, .19), (s*.05, -.29, .24), .006, 'steel') for s in sides()]; cyl(.014, .13, (0, -.29, .24), 'walnut', axis='x', c=True)
    [tube([(s*.29, -.06, .7), (s*.36, -.05, .7), (s*.36, .05, .7), (s*.29, .06, .7)], .009, 'walnut', 8) for s in sides()]


# ---- music
MU = 'note-highway-rhythm tap-rhythm life-sim'


@asset('play', 'saxophone-brass', MU, 'jazz instrument wind')
def _():
    g = 'brass'
    tube([(.0, 0, .78), (-.005, 0, .5), (-.01, 0, .22), (.02, 0, .09), (.09, 0, .05), (.16, 0, .1), (.19, 0, .22), (.215, 0, .36)], [.016, .024, .034, .04, .043, .046, .055, .075], g, 20, 5); lathe([(.074, 0), (.1, .05), (.115, .06), (.112, .055), (.09, .04), (.065, -.02)], (.214, 0, .355), g, 30, (0, 7, 0)); tube([(0, 0, .77), (.0, 0, .84), (-.04, 0, .885), (-.12, 0, .87)], [.015, .014, .013, .01], g, 14, 5); rod((-.1, 0, .876), (-.18, 0, .853), .013, 'black', .009); torus(.0135, .003, (-.13, 0, .867), 'gold', axis='x', seg=14, seg2=5)
    for i, z in enumerate((.7, .63, .56, .48, .4, .32)):
        r = .018+.003*i
        x = -.003
        cyl(r, .008, (x, -(.021+.014*(.78-z)/.56)-.012, z), 'gold', axis='y', c=True, seg=20); cyl(r*.5, .016, (x, -(.021+.014*(.78-z)/.56)-.014, z), 'gloss#f4f0e4', axis='y', c=True, seg=14); rod((x-.03, -.022, z), (x, -.034, z), .003, 'gold', seg=6)
    rod((-.034, -.022, .25), (-.026, -.018, .74), .0035, 'gold'); rod((.03, -.02, .3), (.02, -.012, .7), .0035, 'gold'); [cyl(.033, .01, (.2+.012*i, -.056-.007*i, .2+.09*i), 'gold', axis='y', c=True, seg=22) for i in range(2)]; [rod((.03, 0, .3+.0*i), (.165, 0, .3), .006, 'gold') for i in range(1)]; torus(.012, .003, (-.035, .0, .5), 'gold', axis='y', seg=12, seg2=5)


@asset('play', 'banjo-bluegrass', MU, 'country strings folk')
def _():
    lathe([(0, 0), (.13, 0), (.145, .02), (.145, .07), (.13, .075), (0, .075)], (0, .04, .17), 'walnut', 40, (90, 0, 0)); cyl(.133, .006, (0, -.039, .17), 'paper#f4ecd8', axis='y', c=True, seg=40); torus(.139, .008, (0, -.036, .17), 'chrome', axis='y', seg=44, seg2=8); [(rod((.15*math.cos(a), .03, .17+.15*math.sin(a)), (.146*math.cos(a), -.038, .17+.146*math.sin(a)), .003, 'chrome', seg=6), ball(.006, (.15*math.cos(a), .03, .17+.15*math.sin(a)), 'chrome', seg=8, rows=6)) for a in np.arange(16)*TAU/16]
    hull([(s*w, y, z) for s in sides() for w, y, z in ((.021, -.05, .29), (.017, -.05, .8), (.021, -.03, .29), (.017, -.03, .8))], 'mahogany', .004); [box(.04, .003, .003, (0, -.0515, .8-.5*(1-2**(-i/9))), 'chrome', b=0) for i in range(1, 15)]; [cyl(.005, .003, (0, -.051, z), 'gloss#f4f0e4', axis='y', c=True, seg=12) for z in (.72, .64, .57, .48)]
    extr([(-.018, .8), (.018, .8), (.036, .84), (.03, .92), (.036, .96), (0, .98), (-.036, .96), (-.03, .92), (-.036, .84)], .016, (0, -.034, 0), 'mahogany', b=.003); [(rod((s*.03, -.034, z), (s*.05, -.034, z), .003, 'chrome'), ball(.009, (s*.054, -.034, z), 'gloss#f4f0e4', s=(1, .6, 1), seg=10, rows=7)) for s in sides() for z in (.86, .93)]; rod((-.02, -.04, .6), (-.036, -.04, .605), .0035, 'chrome')
    box(.07, .02, .008, (0, -.051, .12), 'pine', b=.002); [rod((-.018+i*.009, -.063, .13), (-.012+i*.006, -.055, .81), .0008, 'chrome', seg=4) for i in range(5)]; [rod((-.018+i*.009, -.063, .13), (-.012+i*.006, -.045, .035), .0008, 'chrome', seg=4) for i in range(5)]


@asset('play', 'harp-concert-gold', MU, 'orchestra strings classical')
def _():
    g = 'gold'
    box(.42, .3, .08, (.1, 0, 0), 'mahogany', b=.02); lathe([(0, 0), (.045, 0), (.035, .04), (.03, .1), (.026, 1.35), (.035, 1.42), (.06, 1.46), (.05, 1.5), (0, 1.52)], (-.42+.0, 0, .1), g, 24, flute=(10, .06)); box(.7, .22, .08, (-.12, 0, .04), 'mahogany', b=.02)
    tube([(-.42, 0, 1.55), (-.3, 0, 1.62), (-.1, 0, 1.5), (.1, 0, 1.36), (.3, 0, 1.4), (.4, 0, 1.32)], [.035, .04, .035, .035, .045, .04], g, 12, 6); hull([(x+a*.0, s*w, z) for s in sides() for x, w, z, a in ((-.05, .13, .1, 0), (.12, .13, .08, 0), (.36, .045, 1.36, 0), (.42, .045, 1.33, 0))], 'mahogany', .015)
    n = 26
    top = spline([(-.3, 0, 1.6), (-.1, 0, 1.48), (.1, 0, 1.34), (.3, 0, 1.38)], 12); bot = [np.array((-.05, 0, .11))+(np.array((.36, 0, 1.36))-np.array((-.05, 0, .11)))*t for t in np.linspace(.06, .93, n)]
    for i in range(n):
        p = np.array(top[int(i/(n-1)*(len(top)-1))]); rod(tuple(p+[0, -.0, 0]), tuple(bot[i]), .0014, 'gloss#c8302a' if i % 7 == 0 else 'gloss#f4f0e4', seg=4); cyl(.006, .1, tuple(p), 'brass', axis='y', c=True, seg=8)
    [ball(.03, (-.42, 0, 1.64), g, seg=14, rows=9)]; [torus(.025+.018*k, .009, (.41, 0, 1.36), g, axis='y', seg=20, seg2=6) for k in range(2)]


@asset('play', 'accordion-red-folk', MU, 'squeezebox music')
def _():
    r = 'gloss#b81e28'
    for s in sides():
        with at(s*.2, 0, .02, (0, s*10, 0)):
            box(.12, .2, .36, m=r, b=.02); None
            box(.09, .004, .26, (0, -.101, .05), 'chrome', b=.001); [box(.07, .004, .008, (0, -.104, .07+i*.028), 'black', b=0) for i in range(8)]
    n = 13
    for i in range(n):
        t = (i-(n-1)/2)/((n-1)/2)
        with at(t*.125, 0, .035+.018*(1-t*t)-.012, (0, t*8, 0)):
            box(.011, .19, .34, m='cloth#f0e8d8' if i % 2 else 'cloth#8a1a20', b=.004)
    with at(.27, 0, .02, (0, 10, 0)):
        box(.05, .06, .36, (.012, -.06, 0), 'black', b=.004)
        [box(.055, .012, .0225, (.02, -.095, .012+i*.0242), 'gloss#f8f6f0', b=.002) for i in range(14)]; [box(.0365, .02, .013, (.0115, -.1035, .029+i*.0242), 'gloss#141416', b=.002) for i in range(13) if i % 7 not in (2, 6)]
    with at(-.262, 0, .02, (0, -10, 0)):
        [cyl(.007, .012, (0, -.06+j*.03, .06+i*.03+.01*(j % 2)), 'gloss#f8f6f0', axis='x', c=True, seg=10) for i in range(9) for j in range(4)]; tube([(0, .08, .05), (-.05, .09, .18), (0, .08, .32)], .012, 'leather#3a2418', 8, flat=.4)
    [tube([(s*.2, .1, .33), (s*.17, .22, .25), (s*.2, .1, .06)], .012, 'leather#3a2418', 8, flat=.4) for s in sides()]


@asset('play', 'cello-with-stand', MU, 'orchestra string classical')
def _():
    w = 'gloss#a8501e'
    h = [(.0, .18), (.1, .19), (.19, .25), (.21, .36), (.17, .46), (.125, .52), (.12, .6), (.15, .67), (.165, .76), (.13, .87), (.05, .92), (0, .92)]
    o = np.array(spline(h+[(-x, z) for x, z in h[-2:0:-1]], 4, True)); extr(o, .13, m='wood#8a3e18', b=.0); [extr(o*[1.03, 1.012]+[0, -.006], .012, (0, s*.066, 0), 'wood#b05a24', b=.004) for s in sides()]
    hull([(s*a, y, z) for s in sides() for a, y, z in ((.024, -.09, .7), (.017, -.09, 1.3), (.024, -.07, .7), (.017, -.075, 1.3))], 'ebony', .004); rod((0, -.05, .9), (0, -.065, 1.31), .024, 'wood#8a3e18', .018); tube([(0, -.065, 1.3), (0, -.05, 1.4), (0, -.01, 1.46), (0, .02, 1.43), (0, .0, 1.4)], [.022, .022, .02, .015, .012], 'wood#8a3e18', 12, 5); [(rod((s*.015, -.05, z), (s*.06, -.05, z), .005, 'ebony'), cyl(.012, .012, (s*.065, -.05, z), 'ebony', axis='x', c=True)) for s in sides() for z in (1.34, 1.4)]
    box(.1, .012, .075, (0, -.1, .47), 'pine', b=.004); hull([(s*a, y, z) for s in sides() for a, y, z in ((.028, -.115, .42), (.016, -.085, .22), (.028, -.105, .42), (.016, -.075, .22))], 'ebony', .003); [rod((-.018+i*.012, -.14, .545), (-.01+i*.0067, -.095, 1.3), .0013, 'chrome', seg=4) for i in range(4)]; [rod((-.018+i*.012, -.14, .545), (-.018+i*.012, -.114, .42), .0013, 'chrome', seg=4) for i in range(4)]; box(.06, .05, .01, (0, -.115, .54), 'pine', b=.002)
    [tube([(s*.075, -.075, .57), (s*.092, -.075, .54), (s*.085, -.075, .48), (s*.1, -.075, .43), (s*.115, -.075, .45)], .005, 'black', 6) for s in sides()]; rod((0, 0, .18), (0, 0, .05), .006, 'chrome'); [rod((0, 0, .1), (.28*math.cos(a), .28*math.sin(a), 0), .012, 'black') for a in (-1.57, .52, 2.62)]; [tube([(0, .08, .1), (s*.12, .08, .2), (s*.17, -.0, .28), (s*.17, -.09, .29)], .01, 'black', 7) for s in sides()]
    rod((.3, -.05, .02), (.24, -.05, .78), .005, 'wood#8a3e18'); rod((.316, -.05, .04), (.256, -.05, .77), .003, 'white'); box(.03, .02, .04, (.303, -.05, .03), 'ebony', (0, -5, 0))


@asset('play', 'maracas-tambourine', MU, 'percussion shaker latin')
def _():
    for s, c in ((-1, '#d8402a'), (1, '#e8a020')):
        with at(s*.1-.03, -.1, .045, (0, 0, s*22)):
            ball(.045, (0, .1, 0), 'gloss'+c, s=(1, 1.25, 1), seg=28, rows=18); rod((0, .05, 0), (0, -.13, -.028), .011, 'pine', .013); [torus(.0445-.0045*k, .003, (0, .1+s_*(.018+.012*k), 0), 'gloss'+('#f8f0e0', '#2a7a5a')[k % 2], axis='y', seg=30, seg2=5) for k in range(2) for s_ in sides()]; [ball(.005, (.0445*math.cos(a), .1, .0445*math.sin(a)), 'gloss#f8f0e0', seg=8, rows=5) for a in np.arange(12)*TAU/12]
    with at(.07, .15, .03, (0, 0, 0)):
        lathe([(.12, 0), (.13, 0), (.13, .05), (.12, .05), (.12, 0)], (0, 0, -.03), 'wood#c89a5a', 44); cyl(.121, .003, (0, 0, .018), 'paper#f4ecd8', seg=40)
        for i in range(8):
            a = i*TAU/8+.2
            box(.018, .05, .026, (.125*math.cos(a), .125*math.sin(a), -.018), 'black', (0, 0, math.degrees(a)), b=0); [cyl(.021, .002, (.129*math.cos(a), .129*math.sin(a), -.008+k*.007), 'brass', seg=18) for k in range(2)]


@asset('play', 'tuba-brass-band', MU, 'orchestra horn low')
def _():
    g = 'brass'
    lathe([(.19, .2), (.2, .2), (.15, .1), (.09, 0), (.06, -.15), (.05, -.3), (.045, -.3), (.055, -.15), (.085, 0), (.14, .1)], (.02, .02, .72), g, 44, sm=1)
    tube([(.02, .02, .44), (.03, .02, .25), (.0, .02, .1), (-.12, .02, .05), (-.24, .02, .12), (-.27, .02, .35), (-.24, .02, .56), (-.15, .02, .62), (-.08, .02, .54), (-.08, .02, .3)], [.05, .048, .046, .043, .04, .036, .032, .029, .026, .023], g, 18, 5); torus(.2, .006, (.02, .02, .92), g, seg=44, seg2=8)
    [(cyl(.017, .17, (-.12+i*.045, -.05, .243), 'chrome', seg=18), cyl(.02, .015, (-.12+i*.045, -.05, .24), g, seg=18), cyl(.02, .015, (-.12+i*.045, -.05, .4), g, seg=18), rod((-.12+i*.045, -.05, .41), (-.12+i*.045, -.05, .45), .004, 'chrome'), cyl(.013, .006, (-.12+i*.045, -.05, .45), 'gloss#f4f0e4', seg=14)) for i in range(4)]
    [tube([(-.12+i*.045, -.06, .27), (-.12+i*.045, -.12, .26), (-.12+i*.045, -.12, .2-.02*i), (-.12+i*.045, -.06, .2-.02*i), (-.12+i*.045, -.04, .24)], .009, g, 9, 4) for i in range(4)]; tube([(-.12, -.05, .32), (-.2, -.05, .38), (-.16, -.1, .52), (-.05, -.2, .6), (0, -.26, .62)], [.011, .011, .01, .008, .007], g, 10, 5); lathe([(.006, 0), (.017, .03), (.019, .032), (.015, .03), (0, .012)], (0, -.262, .62), 'chrome', 18, (75, 0, 0)); lathe([(0, 0), (.15, 0), (.14, .02), (0, .03)], (-.1, 0, 0), 'black', 28)
    [rod((x, .02, z), (x2, .02, z), .006, g) for x, x2, z in ((-.24, .0, .3), (-.24, .0, .46))]


@asset('play', 'synthesizer-stand-retro', MU, 'keyboard electronic piano')
def _():
    [[beam((s*.34, q*.2, .03), (-s*.34, q*.2, .78), .04, .025, 'black', (0, 1, 0)) for s in sides()] for q in sides()]; [rod((s*.34, -.24, .03), (s*.34, .24, .03), .018, 'black') for s in sides()]; [rod((s*.34, -.22, .78), (s*.34, .22, .78), .014, 'black') for s in sides()]
    with at(0, 0, .8):
        box(1.0, .36, .07, m='plastic#2a2c32', b=.01); [box(.03, .38, .1, (s*.51, 0, -.005), 'walnut', b=.006) for s in sides()]
        n = 29
        w = .92/n
        [box(w*.93, .15, .022, (-.46+w*(i+.5), -.115, .062), 'gloss#f8f6f0', b=.003) for i in range(n)]; [box(w*.55, .087, .022, (-.46+w*(i+1), -.0855, .075), 'gloss#141416', b=.003) for i in range(n-1) if i % 7 not in (2, 6)]
        with at(0, .1, .07, (8, 0, 0)):
            box(.98, .18, .02, m='plastic#3a3d46', b=.004); [cyl(.011, .016, (-.44+i*.045, .05-.045*j, .02), 'gloss'+('#f0a030' if (i+j) % 4 == 0 else '#d8dce0'), seg=14, r2=.009) for i in range(8) for j in range(3)]; box(.2, .08, .006, (.02, .02, .02), 'glow#2a8ae0*1', b=0); text('SAW', .035, (.02, .02, .0275), 'glow#ffffff*1.5', rot=(-90, 0, 0), t=.003); [(box(.006, .1, .003, (.18+i*.03, .01, .02), 'black', b=0), box(.018, .02, .014, (.18+i*.03, -.02+.07*rand(0, 1), .02), 'gloss'+('#e83a5a', '#3ad0c0')[i % 2], b=.003)) for i in range(9)]


@asset('home', 'gramophone-horn-brass', MU, 'vintage record player antique')
def _():
    w = 'mahogany'
    box(.36, .36, .03, m=w, b=.008); box(.32, .32, .13, (0, 0, .03), w, b=.006); box(.36, .36, .025, (0, 0, .16), w, b=.008); [box(.2, .01, .06, (0, s*.162, .065), 'gold', b=.003) for s in sides()]; cyl(.135, .01, (0, -.01, .19), 'steel', seg=36); cyl(.13, .005, (0, -.01, .2), 'gloss#141416', seg=40); [torus(r, .0012, (0, -.01, .205), 'black', seg=36, seg2=4) for r in (.07, .09, .11)]; cyl(.045, .003, (0, -.01, .2045), 'paint#c8302a', seg=26); cyl(.004, .02, (0, -.01, .2), 'chrome')
    tube([(.1, .16, .2), (.12, .2, .3), (.1, .12, .36), (.09, .02, .28), (.07, -.05, .225)], .009, 'chrome', 9); cyl(.022, .015, (.068, -.055, .222), 'chrome', rot=(70, 0, 20))
    tube([(.1, .18, .24), (.1, .2, .38), (.06, .14, .5), (0, .02, .56)], [.012, .02, .03, .045], 'brass', 16, 5)
    lathe([(.044, 0), (.06, .06), (.1, .13), (.18, .19), (.235, .2), (.236, .204), (.18, .196), (.096, .136), (.055, .06), (.04, 0)], (0, .02, .56), 'brass', 80, (48, 0, -8), flute=(10, .05)); rod((.16, 0, .1), (.21, 0, .1), .006, 'chrome'); rod((.21, 0, .1), (.21, -.0, .04), .006, 'chrome'); cyl(.01, .04, (.21, 0, .035), w, axis='x')


@asset('city', 'stage-truss-lights', MU, 'concert spotlight rig festival')
def _():
    def truss(a, b, n, w=.12):
        a, b = np.array(a, float), np.array(b, float); d = b-a; up = np.array((0, 1, 0.)); sd = np.cross(d/np.linalg.norm(d), up)
        c = [up*w*i+sd*w*j for i, j in ((1, 1), (1, -1), (-1, -1), (-1, 1))]
        [rod(tuple(a+q), tuple(b+q), .02, 'steel', seg=7) for q in c]
        for k in range(n):
            for i in range(4):
                p, q = (c[i], c[(i+1) % 4]) if k % 2 else (c[(i+1) % 4], c[i])
                rod(tuple(a+d*k/n+p), tuple(a+d*(k+1)/n+q), .011, 'steel', seg=5)
    box(5.0, 2.4, .4, (0, .1, 0), 'black', b=.02); box(4.9, 2.3, .03, (0, .1, .4), 'walnut')
    for s in sides():
        box(.7, .7, .05, (s*2.2, .8, .43), 'gunmetal'); truss((s*2.2, .8, .46), (s*2.2, .8, 3.3), 9)
        with at(s*1.75, -.55, .43):
            box(.6, .5, .9, m='black', b=.02); [(cyl(.186, .02, (0, -.25, z), 'gunmetal', axis='y', c=True, seg=26), lathe([(.18, 0), (.08, .06), (0, .05)], (0, -.262, z), 'rubber', 24, (-90, 0, 0)), torus(.19, .012, (0, -.262, z), 'chrome', axis='y', seg=28, seg2=6)) for z in (.24, .67)]
    truss((-2.45, .8, 3.45), (2.45, .8, 3.45), 15)
    for i in range(7):
        x = -1.8+i*.6
        with at(x, .62, 3.2, ((-28, 0, (3-i)*6))):
            cyl(.12, .3, (0, 0, -.32), 'black', r2=.09, seg=20); cyl(.105, .01, (0, 0, -.325), 'glow'+('#ff3a5a', '#3a8aff', '#ffe04a', '#ff3ac8', '#3affa0', '#ff8a2a', '#8a5aff')[i]+'*2', seg=20); tube([(-.12, 0, -.15), (-.14, 0, .02), (.14, 0, .02), (.12, 0, -.15)], .01, 'steel', 6, 0)
    rod((0, -.7, .43), (0, -.7, 1.65), .012, 'steel'); cyl(.14, .025, (0, -.7, .43), 'black'); ball(.04, (0, -.73, 1.7), 'gunmetal', seg=14, rows=9); box(3.6, .03, 1.6, (0, .95, 1.2), 'glow#3a1a8a*.8', b=0); [extr(star(5, .3, .13), .03, (x, .92, 2.0), 'glow'+c+'*1.7', b=0) for x, c in ((-1, '#ff3ac8'), (0, '#ffe04a'), (1, '#3ad8ff'))]


# ---- film and heist
HE = '3d-action-adventure stealth-action open-world-crime-sandbox'


@asset('tools', 'film-camera-vintage', 'tycoon life-sim', 'cinema movie studio reel')
def _():
    [beam((0, 0, 1.12), (.55*math.cos(a), .55*math.sin(a), .02), .05, .035, 'walnut') for a in (-1.57, .52, 2.62)]; [cyl(.02, .04, (.55*math.cos(a), .55*math.sin(a), 0), 'brass') for a in (-1.57, .52, 2.62)]; cyl(.09, .08, (0, 0, 1.1), 'gunmetal'); box(.14, .22, .03, (0, 0, 1.18), 'gunmetal')
    box(.18, .42, .3, (0, .03, 1.21), 'black', b=.015); [cyl(.15, .07, (0, y, 1.64), 'black', axis='x', c=True, seg=34) for y in (-.12, .2)]; [torus(.15, .008, (s*.036, y, 1.64), 'steel', axis='x', seg=34, seg2=6) for y in (-.12, .2) for s in sides()]; [cyl(.03, .02, (s*.036, y, 1.64), 'chrome', axis='x', c=True) for y in (-.12, .2) for s in sides()]; [cyl(.03, .078, (0, y+.09*math.cos(a), 1.64+.09*math.sin(a)), 'gunmetal', axis='x', c=True, seg=14) for y in (-.12, .2) for a in np.arange(5)*TAU/5]; box(.06, .2, .12, (0, .04, 1.48), 'black')
    lathe([(0, 0), (.06, 0), (.065, .08), (.055, .1), (.055, .14), (.07, .16), (.07, .2), (.062, .2), (.055, .15), (0, .13)], (0, -.18, 1.36), 'chrome', 30, (90, 0, 0)); cyl(.05, .005, (0, -.325, 1.36), 'gem#4a3ab0', axis='y'); [beam((0, -.38, 1.36+q*.08), (0, -.48, 1.36+q*.13), .2, .008, 'black') for q in sides()]
    rod((.09, .1, 1.35), (.15, .1, 1.35), .008, 'chrome'); rod((.15, .1, 1.35), (.15, .17, 1.31), .008, 'chrome'); cyl(.013, .05, (.15, .17, 1.31), 'walnut', axis='x'); cyl(.028, .1, (-.06, .27, 1.42), 'black', axis='y'); rod((0, .05, 1.15), (.0, .5, .95), .012, 'gunmetal'); cyl(.02, .1, (0, .5, .95), 'walnut', axis='y', c=True); [cyl(.02, .006, (.092, -.05, 1.3+i*.06), 'white', axis='x', c=True) for i in range(3)]


@asset('tools', 'clapperboard-megaphone', 'tycoon life-sim', 'film movie director set')
def _():
    with at(-.08, .02, .12, (-14, 0, 0)):
        box(.3, .015, .22, (0, 0, -.115), 'gloss#1c1e22', b=.003); [box(.28, .003, .002, (0, -.0085, z), 'white', b=0) for z in (-.0, -.05, .05)]; [box(.002, .003, .05, (x, -.0085, .0), 'white', b=0) for x in (-.05, .06)]; text('SCENE 7', .024, (-.05, -.009, .065), 'white', t=.002); text('TAKE 3', .022, (-.02, -.009, -.035), 'white', t=.002); box(.3, .018, .03, (0, 0, .105), 'white', b=.002); [extr([(-.02, 0), (.01, 0), (.03, .0316), (0, .0316)], .02, (-.125+i*.055, 0, .1042), 'black', b=0) for i in range(5)]
        with node('arm', -.145, 0, .138, (0, -18, 0)):
            box(.3, .018, .03, (.145, 0, 0), 'white', b=.002); [extr([(0, 0), (.03, 0), (.01, .0316), (-.02, .0316)], .02, (.02+i*.055, 0, -.0008), 'black', b=0) for i in range(5)]
        cyl(.007, .025, (-.14, 0, .125), 'chrome', axis='y', c=True)
    beam((-.08, .02, .1), (-.08, .12, 0), .03, .008, 'black')
    with at(.24, -.02, .085, (0, 0, 24)):
        lathe([(.085, -.14), (.08, -.14), (.028, .08), (.028, .12), (.033, .12), (.035, .08)], m='gloss#d8302a', seg=36, rot=(-90, 0, 0)); torus(.0835, .006, (0, -.14, 0), 'chrome', axis='y', seg=36, seg2=6); cyl(.027, .004, (0, .09, 0), 'black', axis='y', c=True); cyl(.03, .004, (0, -.0, 0), 'black', axis='y', c=True); tube([(0, .04, -.03), (0, .04, -.075), (0, .01, -.08), (0, -.03, -.045)], .009, 'black', 8)


@asset('home', 'director-chair-folding', 'tycoon life-sim', 'film movie seat canvas')
def _():
    w = 'wood#b08048'
    for y in (-.2, .2):
        [beam((s*.27, y, .03), (-s*.27, y, .52), .035, .022, w, (0, 1, 0)) for s in sides()]
    for s in sides():
        rod((s*.27, -.25, .02), (s*.27, .25, .02), .018, w); beam((s*.27, -.24, .53), (s*.27, .24, .53), .03, .035, w); [box(.03, .035, .5 if y > 0 else .24, (s*.29, y, .5), w) for y in (-.2, .2)]; box(.055, .5, .025, (s*.29, -.02, .73), w, b=.008)
    sheet(lambda u, v: ((u-.5)*.56, (v-.5)*.44, .56-.045*math.sin(u*math.pi)), 14, 3, 'cloth#1f2430', .01); sheet(lambda u, v: ((u-.5)*.62, .2+.03*math.sin(u*math.pi)+.0, .82+v*.18), 14, 3, 'cloth#1f2430', .01); [cyl(.027, .19, (s*.29, .2, .815), 'cloth#1f2430') for s in sides()]; text('DIRECTOR', .05, (0, .252, .885), 'white', rot=(0, 0, 180), t=.004)
    [box(.62, .03, .02, (0, -.24, .16), w)]


@asset('home', 'film-projector-reels', 'tycoon life-sim', 'cinema movie vintage home')
def _():
    g = 'metal#5a6a60'
    box(.2, .42, .05, m=g, b=.012); box(.13, .24, .26, (0, .02, .05), g, b=.02); [box(.004, .15, .008, (s*.066, .03, .1+i*.022), 'black', b=0) for i in range(5) for s in sides()]; lathe([(0, 0), (.03, 0), (.03, .06), (.036, .065), (.036, .12), (.03, .12), (.028, .08), (0, .07)], (.0, -.1, .2), 'chrome', 26, (90, 0, 0)); cyl(.027, .003, (0, -.2, .2), 'glow#fff4c8*1.8', axis='y')
    beam((.03, -.02, .28), (.03, -.18, .44), .03, .015, g, (1, 0, 0)); beam((.03, .06, .28), (.03, .2, .44), .03, .015, g, (1, 0, 0))
    for y, z, r in ((-.18, .46, .13), (.21, .46, .15)):
        with node('reel_'+'ab'[y > 0], .055, y, z):
            for s in sides():
                extr(circ(r, 34), .003, (s*.012, 0, 0), 'steel', 'yz', b=0, holes=[circ(r*.24, 14, r*.58*math.cos(a), r*.58*math.sin(a)) for a in np.arange(5)*TAU/5])
            cyl(r*.75 if y > 0 else r*.45, .02, m='gloss#2a1a14', axis='x', c=True, seg=32); cyl(.018, .045, m='chrome', axis='x', c=True)
    tube([(.055, -.13, .37), (.05, -.12, .27), (.045, -.1, .2), (.05, -.05, .12), (.05, .1, .1), (.055, .2, .3)], .004, 'gloss#2a1a14', 5, flat=3); cyl(.02, .02, (.075, .08, .12), 'black', axis='x'); [cyl(.012, .012, (.068, -.05+i*.04, .27), 'gloss'+c, axis='x') for i, c in enumerate(('#d8302a', '#f0b030', '#3a9a4a'))]


@asset('food', 'popcorn-bucket-tickets', 'tycoon life-sim', 'cinema movie snack')
def _():
    n = 16
    for i in range(n):
        a, b = i*TAU/n, (i+1)*TAU/n
        hull([(r*math.cos(t), r*math.sin(t), z) for t in (a, b) for r, z in ((.065, 0), (.062, 0), (.095, .2), (.092, .2))], 'paper#d8241c' if i % 2 else 'paper#f8f4ea')
    cyl(.0615, .004, (0, 0, .002), 'white'); cyl(.088, .012, (0, 0, .17), 'food#e8c878', seg=24)
    for i in range(95):
        q = math.sqrt((i % 60)/60)*.083 if i < 90 else rand(.13, .2); a = i*2.4; z = .185+.035*(1-(q/.083)**2)+(.018 if i >= 60 else 0) if i < 90 else .01
        blob(rand(.011, .015), (q*math.cos(a), q*math.sin(a), z), pick('food#fbf2d8', 'food#f8e4a8', 'food#fdf8ea'), n=.5, freq=3, sub=1)
    [box(.05, .11, .002, (.17+.02*i, -.08+.01*i, .001+.004*i), 'paper#f0b030', (0, 0, 20+i*22), b=0) for i in range(2)]; [box(.03, .002, .003, (.19-.014+.0*i, -.075+.02*i, .0065), 'paper#a82a1c', (0, 0, 42), b=0) for i in range(3)]


@asset('scifi', 'security-camera-pole', HE, 'cctv surveillance')
def _():
    cyl(.12, .03, m='concrete'); rod((0, 0, 0), (0, 0, 2.6), .035, 'steel'); box(.14, .1, .2, (0, -.06, 1.5), 'plastic#dfe3e6', b=.012); cyl(.045, .12, (0, 0, 2.55), 'steel')
    for s in sides():
        rod((0, 0, 2.5), (s*.2, 0, 2.56), .02, 'steel')
        with node('camera_'+'lr'[s > 0], s*.24, 0, 2.56, (18, 0, s*32)):
            box(.11, .34, .11, (0, -.04, -.055), 'plastic#eef0f2', b=.015); box(.14, .4, .015, (0, -.07, .06), 'plastic#eef0f2', b=.005); cyl(.045, .03, (0, -.215, 0), 'black', axis='y', seg=26); cyl(.028, .01, (0, -.247, 0), 'gem#3a2a8a', axis='y', seg=20); [ball(.005, (.037*math.cos(a), -.246, .037*math.sin(a)), 'glow#ff3020*1.6', seg=6, rows=4) for a in np.arange(8)*TAU/8]; tube([(0, .13, 0), (0, .2, -.03), (-s*.12, .1, -.1), (-s*.2, 0, -.06)], .008, 'black', 6)
    with at(0, 0, 2.67):
        lathe([(0, .06), (.09, .05), (.1, 0), (0, 0)], m='plastic#eef0f2', seg=30); ball(.075, (0, 0, 0), 'gloss#20242c', s=(1, 1, .8), seg=26, rows=14)
    box(.24, .01, .18, (0, -.045, 1.85), 'paint#f0c820', b=.003); extr(circ(.03, 18), .006, (0, -.052, 1.95), 'black', b=0); box(.1, .006, .03, (0, -.052, 1.885), 'black', b=0)


@asset('scifi', 'laser-grid-doorway', HE, 'trap security beams')
def _():
    for s in sides():
        box(.22, .3, 2.39, (s*.9, 0, .02), 'metal#4a525c', b=.02); box(.04, .16, 2.1, (s*.78, 0, .15), 'black')
        [(cyl(.03, .04, (s*.755, 0, .3+i*.22), 'chrome', axis='x', c=True, seg=16), ball(.014, (s*.732, 0, .3+i*.22), 'glow#ff6a4a*2', seg=8, rows=6)) for i in range(9)]
    box(2.02, .3, .22, (0, 0, 2.4), 'metal#4a525c', b=.02); box(2.06, .34, .05, m='gunmetal')
    for i in range(9):
        j = (i*4) % 9 if i % 2 else i
        rod((-.73, 0, .3+i*.22), (.73, 0, .3+j*.22), .007, 'glow#ff2a1a*2', seg=6)
    box(.18, .04, .28, (.9, -.16, 1.15), 'black', b=.008); box(.13, .01, .08, (.9, -.182, 1.32), 'glow#ff3020*1.4', b=0); [box(.03, .012, .025, (.86+.04*(k % 3), -.182, 1.18+.033*(k//3)), 'steel', b=.003) for k in range(9)]; [box(.26, .02, .12, (0+q*.35, -.155, 2.45), 'paint#f0c820' if q else 'glow#ff3020*1.3', b=0) for q in (-1, 0, 1)]


@asset('city', 'vault-door-bank-round', HE, 'safe steel treasure robbery')
def _():
    W = 3.2
    extr([(-W/2, 0), (W/2, 0), (W/2, W), (-W/2, W)], .5, (0, .3, 0), 'concrete', b=0, holes=[circ(1.2, 48, 0, 1.55)]); lathe([(1.2, .28), (1.34, .28), (1.34, -.28), (1.12, -.28), (1.12, -.1), (1.2, -.1)], (0, .28, 1.55), 'steel', 60, (90, 0, 0)); [cyl(.045, .05, (1.27*math.cos(a), -.02, 1.55+1.27*math.sin(a)), 'chrome', axis='y', c=True, seg=10) for a in np.arange(24)*TAU/24]
    with node('door', -1.4, -.1, 1.55, (0, 0, -62)):
        with at(1.4, 0, 0):
            lathe([(0, .16), (1.0, .16), (1.18, .1), (1.18, -.02), (1.08, -.05), (1.08, -.2), (.98, -.24), (0, -.24)], m='steel', seg=60, rot=(90, 0, 0)); [cyl(.05, .14, (1.08*math.cos(a), .12, 1.08*math.sin(a)), 'chrome', rot=(0, 90-math.degrees(a), 0), seg=14) for a in np.arange(16)*TAU/16]
            torus(.78, .03, (0, -.165, 0), 'brass', axis='y', seg=50, seg2=8); cyl(.42, .06, (0, -.17, 0), 'gunmetal', axis='y', c=True, seg=40); [rod((.4*math.cos(a), -.19, .4*math.sin(a)), (.76*math.cos(a), -.18, .76*math.sin(a)), .035, 'chrome') for a in np.arange(8)*TAU/8]
            with node('wheel', 0, -.3, 0):
                torus(.3, .025, m='chrome', axis='y', seg=36, seg2=9); [rod((0, 0, 0), (.3*math.cos(a), 0, .3*math.sin(a)), .02, 'chrome') for a in np.arange(5)*TAU/5]; cyl(.07, .1, m='brass', axis='y', c=True, seg=24); rod((0, .12, 0), (0, 0, 0), .035, 'steel')
            cyl(.1, .05, (.0, -.2, -.6), 'black', axis='y', c=True, seg=30); cyl(.035, .1, (0, -.22, -.6), 'chrome', axis='y', c=True, seg=20)
            [cyl(.03, .03, (.95*math.cos(a), -.165, .95*math.sin(a)), 'chrome', axis='y', c=True, seg=10) for a in np.arange(20)*TAU/20]
        [cyl(.09, .4, (.02, .02, z), 'gunmetal', c=True) for z in (-.6, .6)]; [box(.5, .1, .3, (.3, -.02, z), 'gunmetal', c=True, b=.02) for z in (-.6, .6)]


@asset('play', 'cash-gold-bars-duffel', HE+' tycoon', 'money loot robbery bag')
def _():
    k = 'cloth#22252c'
    loft([[(x, y*w, .005+(z+1)*h) for y, z in rrect(2, 2, .8, 4)] for x, w, h in ((-.36, .1, .1), (-.34, .16, .135), (0, .175, .14), (.34, .16, .135), (.36, .1, .1))], k, sm=2); extr(spline([(-.26, 0), (-.15, .06), (.15, .06), (.26, 0), (.15, -.06), (-.15, -.06)], 4, True), .02, (0, 0, .278), 'black', 'xy', b=.004); [tube([(-.14, s*.16, .1), (-.13, s*.13, .3), (0, s*.1, .4), (.13, s*.13, .3), (.14, s*.16, .1)], .013, 'cloth#3a3f4a', 8, flat=2) for s in sides()]
    def wad(p, r):
        with at(*p, r):
            box(.13, .06, .028, m='paper#7aa878', b=.002); box(.035, .062, .0295, (0, 0, -.0005), 'paper#f4ecd8', b=.001); extr(circ(.014, 16), .001, (.042, 0, .0282), 'paper#4a7a4a', 'xy', b=0)
    [wad((rand(-.15, .15), rand(-.025, .025), .295+.024*(i//2)), (rand(-14, 14), rand(-14, 14), rand(-70, 70))) for i in range(7)]; [wad((-.3+.02*rand(0, 1), -.32, i*.029), (0, 0, rand(-8, 8))) for i in range(4)]; [wad((-.13, -.36, i*.029), (0, 0, 20+rand(-6, 6))) for i in range(2)]
    bar = lambda x, y, z, a: box(.13, .056, .034, (x, y, z), 'gold', (0, 0, a), b=.004, taper=.8)
    [bar(.14+.0*i, -.4+i*.065, 0, 0) for i in range(3)]; [bar(.29, -.4+i*.065, 0, 0) for i in range(3)]; [bar(.215, -.4+.03+i*.065, .0345, 0) for i in range(2)]; bar(.215, -.33, .069, 0)


@asset('characters', 'spy-agent-tuxedo', HE, 'human secret suit')
def _():
    c, r, l = person(1.82, sk='#d8a888', top='#1a1c22', low='#1a1c22', shoe='#0e0e12', hair='#3a2418', hs='short', arms=(((-.21, .02, .66), (-.13, -.17, .74)), ((.21, .03, .6), (.21, -.02, .47))))
    sheet(lambda u, v: ((u-.5)*(.1-.075*v), -.128-.035*math.sin(min(v*1.6, 1)*1.57)-.006*math.cos((u-.5)*3), 1.47-.27*v), 6, 9, 'cloth#f6f6f2', .008)
    [hull([(s*x, y, z) for x, y, z in ((.05, -.12, 1.49), (.095, -.142, 1.4), (.022, -.178, 1.2), (.012, -.17, 1.2), (.045, -.15, 1.42), (.06, -.13, 1.47))], 'gloss#101218') for s in sides()]; [extr([(0, .004), (.045, .022), (.045, -.022), (0, -.004)], .014, (0, -.142, 1.475), 'gloss#101218', b=.002, rot=(0, a, 0)) for a in (0, 180)]; ball(.01, (0, -.146, 1.475), 'gloss#101218', seg=10, rows=7); [ball(.005, (0, -.178, z), 'black', seg=7, rows=5) for z in (1.38, 1.32, 1.27)]; box(.05, .008, .02, (.1, -.135, 1.36), 'white', (0, 0, 14), b=.002)
    for s in sides():
        box(.055, .012, .03, (s*.033, c[1]-.108, c[2]-.002), 'gloss#101218', b=.006); rod((s*.058, c[1]-.105, c[2]+.018), (s*.092, c[1]+.0, c[2]+.018), .003, 'black')
    box(.02, .01, .006, (0, c[1]-.112, c[2]+.018), 'black', b=.001)
    with at(*(np.array(l)+[0, 0, -.03])):
        box(.1, .36, .26, (0, 0, -.3), 'leather#2a1a14', b=.015); tube([(0, -.06, -.045), (0, -.05, 0), (0, .05, 0), (0, .06, -.045)], .009, 'black', 8); [box(.105, .03, .03, (0, y, -.09), 'gold', b=.003) for y in (-.12, .12)]
    x, y, z = r
    cyl(.02, .004, (x, y-.03, z+.02), 'chrome', axis='y', c=True)


# ---- bridges, airport, harbour
TR = 'city-builder tycoon driving-and-truck-sim'


@asset('buildings', 'bridge-suspension-red', TR, 'river road crossing span')
def _():
    r = 'paint#b8442a'
    box(24, 2.4, .3, (0, 0, 3.0), 'gunmetal'); box(24, 2.0, .04, (0, 0, 3.3), 'concrete#4a4c50'); [box(.7, .07, .01, (-11.4+i*1.5, 0, 3.34), 'white', b=0) for i in range(16)]
    for s in sides():
        for x in (-6, 6):
            box(.5, .4, 9, (x, s*1.35, 0), r, b=.04); box(.9, .9, 1.0, (x, s*1.35, 0), 'concrete'); box(.36, .5, .2, (x, s*1.35, 9), 'gunmetal')
        [rod((-12, s*1.12, 3.3+z), (12, s*1.12, 3.3+z), .025, r) for z in (.25, .5)]; [box(.05, .05, .5, (-11.8+i*1.18, s*1.12, 3.3), r) for i in range(21)]
        z = lambda x: 4.0+5.1*(x/6)**2 if abs(x) <= 6 else 9.1-5.6*(abs(x)-6)/6
        tube([(x, s*1.35, z(x)) for x in np.linspace(-12, 12, 41)], .07, r, 9, 0); [rod((x, s*1.35, 3.1), (x, s*1.35, z(x)), .018, 'steel', seg=5) for x in np.arange(-11, 11.1, 1) if abs(abs(x)-6) > .3]
        for i in range(24):
            beam((-12+i, s*1.15, 2.5 if i % 2 else 3.0), (-11+i, s*1.15, 3.0 if i % 2 else 2.5), .05, .05, r)
        beam((-12, s*1.15, 2.5), (12, s*1.15, 2.5), .08, .08, r)
    for x in (-6, 6):
        [box(.4, 2.7, .4, (x, 0, h), r) for h in (5.4, 8.3)]; beam((x, -1.3, 5.8), (x, 1.3, 8.3), .15, .15, r, (1, 0, 0)); beam((x, 1.3, 5.8), (x, -1.3, 8.3), .15, .15, r, (1, 0, 0))
    [box(1.2, 3.6, 3.4, (s*12, 0, 0), 'concrete', b=.05) for s in sides()]


@asset('buildings', 'bridge-stone-arches', TR+' open-world-rpg', 'medieval river crossing')
def _():
    st = 'brick#9a9488'
    def deck(x):
        return 2.2+.9*(1-(x/5)**2)
    X = np.linspace(-5, 5, 21)
    q = []
    for cx, r in ((-2.55, 1.05), (0, 1.3), (2.55, 1.05)):
        q += [(cx-r, 0)]+[(cx-r*math.cos(t), .35+r*1.15*math.sin(t)) for t in np.linspace(0, math.pi, 17)]+[(cx+r, 0)]
    out = [(-5, 0)]+q+[(5, 0)]+[(x, deck(x)) for x in X[::-1]]
    extr(np.array(out), 2.2, m=st, b=0)
    for cx, r in ((-2.55, 1.05), (0, 1.3), (2.55, 1.05)):
        for s in sides():
            for t in np.linspace(0, math.pi, 13):
                box(.3, .1, .2, (cx-(r+.12)*math.cos(t), s*1.1, .35+(r+.12)*1.13*math.sin(t)), 'stone#b8b0a0', (0, math.degrees(t), 0), c=True, b=.02)
    for i in range(20):
        a, b = X[i], X[i+1]
        beam((a, 0, deck(a)+.03), (b, 0, deck(b)+.03), 2.0, .08, 'stone#8a857a', (0, 0, 1))
        [beam((a, s*1.02, deck(a)+.3), (b, s*1.02, deck(b)+.3), .24, .56, st, (0, 0, 1)) for s in sides()]; [beam((a, s*1.02, deck(a)+.62), (b, s*1.02, deck(b)+.62), .34, .1, 'stone#b8b0a0', (0, 0, 1)) for s in sides()]
    for x in (-1.4, 1.4):
        [hull([(x+a, s*y, z) for a, y in ((-.28, 1.05), (.28, 1.05), (0, 1.75)) for z in (0, 1.5)]+[(x, s*1.1, 2.1)], 'stone#a8a294', .02) for s in sides()]
    [rock(.5, .4, .3, (x, y, 0), 'stone#7a766c', sub=2) for x, y in ((-4.6, -1.4), (4.5, -1.5), (-1.4, -2.1), (4.7, 1.4))]; [tuft(10, .3, .02, .1, at_=(x, y, 0)) for x, y in ((-4.9, -1.5), (4.1, -1.4), (-4.4, 1.4))]


@asset('nature', 'bridge-rope-planks', 'open-world-adventure survival-crafting 3d-platformer', 'jungle canyon hanging')
def _():
    z = lambda x: 1.0-.55*(1-(x/3)**2)
    for i in range(27):
        x = -2.95+i*.227
        if i not in (9, 17):
            box(.17, 1.0+rand(-.08, .08), .04, (x, rand(-.02, .02), z(x)), 'wood'+pick('#8a6a48', '#7a5c3e', '#9a7850'), (rand(-3, 3), math.degrees(math.atan(-.55*2*x/9))*-1*-1, rand(-4, 4)), b=.008)
    for s in sides():
        tube([(x, s*.42, z(x)-.02) for x in np.linspace(-3, 3, 13)], .022, 'rope', 7, 2); tube([(x, s*.55, z(x)+.8-.0*x) for x in np.linspace(-3, 3, 13)], .028, 'rope', 8, 2); [rod((x, s*.42, z(x)), (x+.12*(-1)**i, s*.55, z(x)+.8), .009, 'rope', seg=5) for i, x in enumerate(np.linspace(-2.8, 2.8, 22))]
        for q in sides():
            rod((q*3.05, s*.6, 0), (q*3.02, s*.56, 2.05), .09, 'bark#6a5038', .075); [torus(.09, .022, (q*3.03, s*.57, h), 'rope', seg=16, seg2=6) for h in (1.72, 1.77, 1.82, .95, 1.0)]
    for q in sides():
        rock(1.1, 1.8, 1.1, (q*3.55, 0, 0), 'stone#8a7a64', sub=3); [tuft(11, .25, .02, .1, at_=(q*3.5+rand(-.3, .3), rand(-.6, .6), .98)) for _ in range(3)]


@asset('buildings', 'airport-control-tower', TR+' flight', 'aviation runway atc')
def _():
    w = 'concrete#dcdcd6'
    box(5, 4, 2.2, (0, .4, 0), w, b=.05); [box(.9, .05, .9, (-1.9+i*1.0, -1.62, .7), 'gloss#2a4a62', b=.01) for i in range(5) if i != 2]; box(.95, .06, 1.8, (.1, -1.62, 0), 'gloss#2a4a62'); box(5.3, 4.3, .15, (0, .4, 2.2), 'steel')
    lathe([(0, 0), (1.05, 0), (.8, 1.5), (.72, 6.5), (1.0, 7.6), (1.75, 8.4), (1.75, 8.6), (0, 8.6)], (0, .4, 2.3), w, 16, sm=0); [box(.3, .06, .6, (0, -.42, 3.6+i*1.4), 'gloss#2a4a62', b=0) for i in range(4)]
    lathe([(0, 0), (1.45, 0), (1.85, 1.3), (0, 1.3)], (0, .4, 10.9), 'gloss#3a7a9a', 12, sm=0); [rod((1.47*math.cos(a), .4+1.47*math.sin(a), 10.9), (1.87*math.cos(a), .4+1.87*math.sin(a), 12.2), .045, 'white') for a in np.arange(12)*TAU/12]; lathe([(0, 0), (2.05, 0), (2.1, .12), (1.9, .25), (0, .3)], (0, .4, 12.2), 'white', 12, sm=0); rail([(1.72*math.cos(a), .4+1.72*math.sin(a), 10.9) for a in np.linspace(0, TAU, 13)], .02, 12, .45)
    rod((0, .4, 12.5), (0, .4, 14.6), .04, 'paint#d8302a'); ball(.1, (0, .4, 14.6), 'glow#ff3020*2'); [rod((x, .8, 12.45), (x, .8, 13.5), .018, 'steel') for x in (-.8, .8)]
    with node('radar', -.9, .0, 12.5, (0, 0, 30)):
        cyl(.06, .4, m='steel'); sheet(lambda u, v: ((u-.5)*1.3, .18*((u-.5)*2)**2-.05, .3+v*.5), 10, 3, 'paint#e07a2a', .03)


@asset('city', 'baggage-carousel-airport', TR, 'luggage suitcase terminal')
def _():
    o = lambda a, b: [(a*math.cos(t)+(1.2 if math.cos(t) > 0 else -1.2), b*math.sin(t)) for t in np.linspace(-math.pi/2+.001, 1.5*math.pi-.001, 34)]
    extr(o(1.15, 1.15), .38, (0, 0, .19), 'steel', 'xy', b=.02); extr(o(1.1, 1.1), .06, (0, 0, .4), 'rubber', 'xy', b=.01); extr(o(.5, .5), .35, (0, 0, .5), 'steel', 'xy', b=.03)
    for i in range(30):
        t = i/30*(4.8+TAU*.8)
        L = 2.4; A = math.pi*.8
        if t < L: p, a = (-1.2+t, -.8), 0
        elif t < L+A: u = (t-L)/.8-math.pi/2; p, a = (1.2+.8*math.cos(u), .8*math.sin(u)), math.degrees(u)+90
        elif t < 2*L+A: p, a = (1.2-(t-L-A), .8), 0
        else: u = (t-2*L-A)/.8+math.pi/2; p, a = (-1.2+.8*math.cos(u), .8*math.sin(u)), math.degrees(u)+90
        box(.012, .58, .012, (p[0], p[1], .425), 'steel', (0, 0, a+12), b=0)
    def case(x, y, a, c, h=.55, soft=False):
        with at(x, y, .44, (0, 0, a)):
            box(.42, h, .24, m=('cloth' if soft else 'plastic')+c, b=.04); [box(.425, .025, .245, (0, -h*.28+i*h*.28, -.002), 'black' if soft else 'plastic'+c, b=.004) for i in range(3)]; tube([(-.08, -h/2, .12), (-.07, -h/2-.05, .12), (.07, -h/2-.05, .12), (.08, -h/2, .12)], .01, 'black', 7); [cyl(.03, .03, (s*.17, h/2+.01, z), 'rubber', axis='x', c=True) for s in sides() for z in (.05, .19)]
    case(-1.1, -.8, 80, '#d8402a'); case(.2, -.82, 95, '#2a5a9a', .62); case(1.95, .1, 10, '#3a8a5a', .5, True); case(.6, .8, 88, '#e0a820'); case(-1.7, .5, 120, '#5a3a7a', .5, True)
    box(1.5, .3, .5, (0, 0, 1.5), 'black', b=.02); [rod((s*.5, 0, .6), (s*.5, 0, 1.55), .04, 'steel') for s in sides()]; text('GATE 5', .2, (0, -.155, 1.63), 'glow#ffd040*1.7', t=.02)


@asset('city', 'harbour-container-crane', TR, 'port gantry shipping dock')
def _():
    b = 'paint#2a62a8'
    for x in (-2.2, 2.2):
        for y in (-2.0, 2.0):
            box(.45, .45, 9, (x, y, .5), b, b=.03); box(1.3, .5, .45, (x, y, .1), 'gunmetal'); [cyl(.2, .2, (x+q, y, .2), 'steel', axis='y', c=True) for q in (-.4, .4)]
        beam((x, -2, 3.2), (x, 2, 3.2), .35, .35, b); beam((x, -2, 3.4), (x, 2, 9), .2, .2, b, (1, 0, 0)); beam((x, 2, 9.4), (x, -.8, 14), .3, .3, b, (1, 0, 0)); beam((x*.4, -2, 9.4), (x*.4, -.8, 14), .3, .3, b, (1, 0, 0))
    for y in (-2, 2):
        beam((-2.2, y, 9.3), (2.2, y, 9.3), .4, .4, b); beam((-2.2, y, 5.6), (2.2, y, 5.6), .25, .25, b)
    for x in (-.7, .7):
        beam((x, -11, 9.8), (x, 5.5, 9.8), .3, .5, b); [beam((x, -10.95+i*1.5, 9.8), (x, -10.95+(i+1)*1.5, 9.8), .32, .06, 'white', (0, 0, 1)) for i in range(0, 11, 4)]; [rod((x*1.2, -.8, 14), (x, y, 10.0), .05, 'steel') for y in (-10.5, -6, 5)]
    [beam((-.7, y, 9.8), (.7, y, 9.8), .15, .2, b) for y in np.arange(-11, 5.6, 1.65)]; beam((-2.3, -.8, 14), (2.3, -.8, 14), .35, .35, b); box(1.8, 2.2, 1.4, (0, 4, 10.05), 'white', b=.04)
    with node('trolley', 0, -7, 9.4):
        box(1.8, 1.2, .3, m='gunmetal'); box(.8, .8, .8, (1.1, .9, -.8), 'white', b=.03); box(.82, .7, .4, (1.1, .84, -.5), 'gloss#2a4a62'); [rod((x, y, 0), (x*.9, y, -4.4), .025, 'black', seg=5) for x in (-.7, .7) for y in (-.4, .4)]; box(2.4, 1.0, .2, (0, 0, -4.6), 'paint#f0c020')
        box(3.0, 1.25, 1.3, (0, 0, -5.95), 'paint#c8502a', b=.02); [box(.07, 1.3, 1.2, (-1.35+i*.27, 0, -5.9), 'paint#a83e1e', b=.01) for i in range(11)]
    box(5.8, 5.2, .1, m='concrete'); box(3.0, 1.25, 1.3, (0, 0, .1), 'paint#3a8a5a', b=.02); [box(.07, 1.3, 1.2, (-1.35+i*.27, 0, .15), 'paint#2e7048', b=.01) for i in range(11)]


@asset('nature', 'buoy-navigation-sea', TR+' naval-combat fishing', 'harbour marker light')
def _():
    r = 'paint#d8302a'
    sheet(lambda u, v: ((u-.5)*3, (v-.5)*3, .06+.05*math.sin(u*9+v*4)+.04*math.sin(v*13-u*6)), 26, 26, 'gem#2a7a9a', .02); lathe([(0, -.0), (.5, .0), (.72, .15), (.75, .4), (.7, .5), (.3, .55), (0, .55)], m=r, seg=36); torus(.745, .05, (0, 0, .33), 'rubber', seg=36, seg2=8)
    for i in range(4):
        a = i*TAU/4+.785
        rod((.5*math.cos(a), .5*math.sin(a), .52), (.2*math.cos(a), .2*math.sin(a), 1.9), .03, r); b = a+TAU/4
        rod((.4*math.cos(a), .4*math.sin(a), .98), (.4*math.cos(b), .4*math.sin(b), .98), .02, r); rod((.3*math.cos(a), .3*math.sin(a), 1.45), (.3*math.cos(b), .3*math.sin(b), 1.45), .02, r); sheet(lambda u, v, a=a: tuple((np.array((math.cos(a), math.sin(a)))*(1-u)+np.array((math.cos(a+TAU/4), math.sin(a+TAU/4)))*u)*(.4-.1*v)*.97)+(1.02+v*.4,), 2, 2, 'white', .012)
    cyl(.28, .05, (0, 0, 1.88), r, seg=26); cyl(.1, .22, (0, 0, 1.93), 'glow#5aff8a*1.8', seg=20); [rod((.12*math.cos(a), .12*math.sin(a), 1.93), (.12*math.cos(a), .12*math.sin(a), 2.17), .01, 'steel') for a in np.arange(6)*TAU/6]; lathe([(0, .08), (.14, .0), (0, 0)], (0, 0, 2.16), r, 22); [torus(.1, .025, (.6, 0, .6), 'steel', axis='y', seg=18, seg2=7)]
    with at(-.18, -.1, 1.96, (0, 0, -40)):
        V = sdf([((0, .02, .1), (0, -.04, .13), .05, .045, '#f4f4f2'), ((0, -.07, .2), None, (.034, .04, .034), 0, '#f4f4f2'), ((0, .07, .1), (0, .15, .1), .03, .01, '#8a929a')], .012, 46, 'fur#ffffff'); rod((0, front(V, 0, .2)+.005, .2), (0, front(V, 0, .2)-.045, .19), .01, 'gloss#f0b030', .003); eyes(.02, front(V, .02, .21), .21, .005); [leaf(.17, .06, (s*.045, -.04, .13), 'leaf#8a929a', (0, 0, 90), droop=.08, t=.006) for s in sides()]; [rod((s*.018, 0, .06), (s*.018, 0, -.03), .005, 'gloss#f0a030', seg=6) for s in sides()]


@asset('nature', 'pier-wooden-dock', TR+' fishing open-world-adventure', 'lake jetty boat')
def _():
    for i in range(24):
        box(1.6+rand(-.05, .05), .155, .045, (rand(-.02, .02), -2.2+i*.17, .7), 'wood'+pick('#9a8468', '#8a7458', '#a89074'), (0, 0, rand(-1, 1)), b=.006)
    for s in sides():
        beam((s*.6, -2.3, .65), (s*.6, 1.85, .65), .1, .12, 'driftwood')
        for y in (-2.15, -.8, .55, 1.7):
            h = 1.35 if y in (-2.15, .55) else .75
            cyl(.085, h, (s*.85, y, 0), 'bark#6a5844', seg=14); [torus(.088, .016, (s*.85, y, h-.12-i*.03), 'rope', seg=16, seg2=6) for i in range(3)] if h > 1 else None
        rope([(s*.85, -2.15, 1.2), (s*.85, -1.5, .98), (s*.85, -.8, .92), (s*.85, 0, 1.0), (s*.85, .55, 1.2)], .02)
    sheet(lambda u, v: ((u-.5)*4.4, -2.9+v*4.3, .22+.035*math.sin(u*12+v*5)+.03*math.sin(v*17-u*7)), 34, 34, 'gem#2a7a9a', .02); hull([(x, y, z) for x in (-2.2, 2.2) for y, z in ((1.0, 0), (2.5, 0), (1.9, .55), (2.5, .62))], 'sand', .05); box(4.5, 5.5, .03, (0, -.2, 0), 'sand')
    [rod((x, -2.36, .05), (x, -2.36, 1.1), .022, 'steel') for x in (-.2, .2)]; [rod((-.2, -2.36, z), (.2, -2.36, z), .016, 'steel') for z in (.3, .52, .74)]
    with at(-.5, .9, .745):
        cup(.14, .24, .012, m='steel'); tube([(-.14, 0, .23), (-.1, 0, .36), (.1, 0, .36), (.14, 0, .23)], .006, 'steel', 6)
    box(.36, .3, .26, (.5, 1.35, .745), 'pine', (0, 0, 14)); torus(.2, .055, (-.45, -1.6, .8), 'gloss#e8502a', seg=32, seg2=12); [torus(.056, .01, (-.45+.2*math.cos(a), -1.6+.2*math.sin(a), .8), 'white', rot=(90, 0, math.degrees(a)), seg=16, seg2=6) for a in np.arange(4)*TAU/4+.4]
    [tuft(7, .55, .02, .1, at_=(x, y, .15)) for x, y in ((-1.7, .7), (1.75, .8), (1.5, 1.1), (-1.5, 1.2))]


@asset('vehicles', 'airport-boarding-stairs', TR+' flight', 'truck aircraft passenger steps')
def _():
    w = 'paint#f0f0ea'
    box(1.9, 5.0, .3, (0, 0, .4), 'gunmetal'); [wheel(.4, .28, (s*.85, y, .4), rim='white', spokes=0, side=s) for s in sides() for y in (-1.6, 1.5)]
    hull([(s*a, y, z) for s in sides() for a, y, z in ((.95, -2.7, .5), (.95, -1.5, .5), (.95, -2.75, 1.1), (.85, -2.45, 1.75), (.85, -1.5, 1.8), (.95, -1.5, 1.1))], 'paint#2a6ab0', .05); box(1.6, .05, .5, (0, -2.6, 1.15), 'gloss#1a2a38', (-26, 0, 0), b=.01); [box(.03, .7, .45, (s*.93, -1.95, 1.15), 'gloss#1a2a38', b=.01) for s in sides()]; [cyl(.1, .04, (s*.65, -2.76, .8), 'glow#fff8dc*1.4', axis='y') for s in sides()]; box(1.95, .15, .2, (0, -2.78, .45), 'black', b=.03)
    n = 15
    a, b = np.array((0, 2.6, .55)), np.array((0, -2.2, 3.7))
    for i in range(n):
        p = a+(b-a)*i/n
        box(1.3, .34, .04, (0, p[1]-.16, p[2]+.2), 'steel'); box(1.28, .02, .2, (0, p[1]-.004, p[2]), 'gunmetal', b=0)
    for s in sides():
        beam((s*.68, 2.6, .5), (s*.68, -2.2, 3.65), .08, .25, w, (0, 0, 1)); beam((s*.68, 2.6, 1.5), (s*.68, -2.2, 4.65), .06, .06, 'paint#f0c020', (0, 0, 1)); beam((s*.68, 2.6, 1.05), (s*.68, -2.2, 4.2), .02, .55, 'gem#a8d0e0', (0, 0, 1)); [rod((s*.68, *(a+(b-a)*t)[1:]), (s*.68, (a+(b-a)*t)[1], (a+(b-a)*t)[2]+.98), .02, 'paint#f0c020') for t in np.linspace(0, 1, 7)]; [rod((s*.68, y, 3.8), (s*.68, y, 4.7), .02, 'paint#f0c020') for y in (-2.9, -3.3)]; rod((s*.68, -2.2, 4.68), (s*.68, -3.3, 4.68), .03, 'paint#f0c020')
        beam((s*.6, -.9, .7), (s*.6, -.9, 2.8), .12, .12, 'chrome'); beam((s*.6, 1.2, .7), (s*.6, .0, 2.2), .1, .1, 'gunmetal', (1, 0, 0))
    box(1.4, 1.2, .12, (0, -2.75, 3.68), w)


@asset('vehicles', 'jet-engine-turbofan', TR+' flight', 'aircraft turbine cutaway stand')
def _():
    for y in (-.6, .7):
        [beam((s*.6, y, 0), (s*.3, y, .55), .09, .09, 'paint#f0c020', (0, 1, 0)) for s in sides()]; beam((-.62, y, .05), (.62, y, .05), .1, .1, 'paint#f0c020')
    [beam((s*.6, -.7, .05), (s*.6, .8, .05), .1, .1, 'paint#f0c020') for s in sides()]
    with at(0, 0, 1.15, (90, 0, 0)):
        lathe([(.62, 1.1), (.72, 1.12), (.8, 1.0), (.82, .5), (.78, -.1), (.7, -.35), (.66, -.35), (.68, .0), (.68, .7), (.62, 1.0), (.62, 1.1)], m='white', seg=56); lathe([(.605, 1.08), (.67, 1.17), (.735, 1.13), (.74, 1.04), (.735, 1.04), (.66, 1.1), (.61, 1.02)], m='chrome', seg=56)
        lathe([(0, .05), (.4, .05), (.46, -.1), (.44, -.5), (.34, -.85), (.32, -.85), (.4, -.45), (0, -.4)], m='steel', seg=44); lathe([(0, -.35), (.24, -.45), (.2, -.8), (.02, -1.25), (0, -1.25)], m='metal#8a6a4a', seg=36)
        [torus(r, .014, (0, 0, z), 'copper', seg=44, seg2=6) for r, z in ((.465, -.15), (.455, -.3), (.44, -.48))]
        with node('fan', 0, 0, .72):
            lathe([(0, .3), (.05, .27), (.14, .1), (.17, -.05), (0, -.05)], m='gunmetal', seg=30); tube([(.04*t*math.cos(t*2.2), .04*t*math.sin(t*2.2), .285-.05*t-.0*t*t) for t in np.linspace(.6, 3.0, 16)], .009, 'white', 6, 0)
            for i in range(22):
                a = i*TAU/22
                loft([[(r*math.cos(a)-q*w*math.sin(a)*math.cos(tw), r*math.sin(a)+q*w*math.cos(a)*math.cos(tw), q*w*math.sin(tw)+e) for q, e in ((-1, 0), (0, .008), (1, 0), (0, -.008))] for r, w, tw in ((.15, .05, 1.1), (.38, .075, .75), (.6, .085, .45))], 'chrome', soft=30)
    box(.5, .9, .12, (0, .1, 1.92), 'steel', b=.02); box(.2, 1.4, .25, (0, .2, 2.02), 'white', b=.03)
