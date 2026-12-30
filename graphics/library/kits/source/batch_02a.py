"""Batch 2: fantasy weapons."""
from batch_02_kit import *  # noqa: F401,F403

SW = RPG+' action-roguelite'


@asset('fantasy', 'scimitar-desert', SW, 'weapon melee sword curved')
def _():
    b = lambda z: .17*(z/.82)**2.1
    z = .2
    forged([(.019, 0), (.02, .18), (.023, .38), (.03, .56), (.029, .65), (.018, .76), (.0005, .84)], .0075, 'sabre', (0, 0, z), bend_=b, upto=.62)
    rbox(.05, .017, .034, (.001, 0, z-.012), 'gold', r=.006)
    for s in sides():  # langets and turned-down quillons
        rextr(spline([(-.009, 0), (-.007, .03), (0, .05), (.007, .03), (.009, 0)], 4), .003, .001, (0, s*.0062, z+.018), 'gold')
        tube([(s*.02, 0, z+.004), (s*.05, 0, z+.006), (s*.078, 0, z+.02), (s*.088, 0, z+.043)], [.0085, .007, .0055, .006], 'gold', 10)
        ball(.0098, (s*.0885, 0, z+.05), 'gold', seg=14)
        torus(.0066, .0016, (s*.079, 0, z+.021), 'gold', (0, s*40, 0), seg=14, seg2=6)
        scroll((s*.013, z+.005), .007, .0011, 'gold', s=s, y=-.0088)
        lathe([(.0062, 0), (.006, .0016), (.0035, .0036), (0, .0042)], (0, s*.0083, z+.004), 'gem#1f7a5a', 12, rot=(-s*90, 0, 0), soft=20)
    wrapgrip(.0135, .125, (0, 0, .062), 'leather#5a1f2a', 'gold', 13)
    # hooked pommel
    tube([(0, 0, .066), (-.002, 0, .046), (-.012, 0, .03), (-.03, 0, .024), (-.044, 0, .032)], [.0135, .0145, .0145, .012, .007], 'gold', 14, 5)
    ball(.0085, (-.046, 0, .034), 'gem#b3202e', seg=14)
    torus(.0145, .0022, (-.004, 0, .042), 'gold', (0, 15, 0), seg=18, seg2=6)
    for i in range(5):  # inlaid dots down the fuller
        q = .07+i*.035
        for s in sides():
            ball(.0018, (b(q)-.0095, s*.0014, z+q), 'gold', s=(1, .5, 1), seg=8, rows=5)


@asset('fantasy', 'claymore-highland', SW, 'weapon melee sword two-handed great')
def _():
    z = .42
    forged([(.027, 0), (.0265, .4), (.0245, .75), (.021, 1.0), (.013, 1.12), (.0005, 1.18)], .0082, 'fuller', (0, 0, z), upto=.56)
    rbox(.05, .0105, .075, (0, 0, z-.005), 'iron', r=.004, taper=(.86, .8))
    m = 'iron#74767b'
    rextr(spline([(-.022, -.018), (0, -.026), (.022, -.018), (.02, .012), (0, .035), (-.02, .012)], 4, True), .021, .006, (0, 0, z-.008), m)
    for s in sides():  # arms slope toward the blade and end in quatrefoils
        a, b = np.array([s*.012, 0, z-.012]), np.array([s*.158, 0, z+.042])
        with at(*a, rot=(0, -s*20, 0)):
            rbox(.158, .015, .018, (s*.078, 0, 0), m, r=.005, c=True, seg=3)
        for i in range(4):
            t = math.radians(45+90*i)
            pipe(.0115, .0055, .009, tuple(b+[.0115*math.cos(t)+s*.012, 0, .0115*math.sin(t)+.004]), m, 16, axis='y', b=.002)
        rivets([(0, s*.0105, z-.004)], .004, (-s*90, 0, 0), 'brass')
    wrapgrip(.0165, .17, (0, 0, .232), 'leather#2f3b2a', 'brass', 13)
    lathe([(.013, 0), (.019, .004), (.02, .01), (.014, .016), (.013, .02)], (0, 0, .214), m, 20)
    wrapgrip(.0155, .155, (0, 0, .058), 'leather#2f3b2a', 'brass', 12)
    # wheel pommel with a raised boss
    lathe([(0, -.0125), (.017, -.0125), (.0195, -.0085), (.027, -.0075), (.029, -.004), (.029, .004), (.027, .0075), (.0195, .0085), (.017, .0125), (0, .0125)], (0, 0, .03), m, 32, axis='y')
    for s in sides():
        rextr(star(4, .012, .005), .002, .0006, (0, s*.0133, .03), 'brass')
    lathe([(.009, 0), (.008, .005), (.004, .008), (0, .0085)][::1], (0, 0, .0), m, 12, rot=(180, 0, 0))


@asset('fantasy', 'rapier-duelist', SW, 'weapon melee sword thrusting fencing')
def _():
    z, g = .235, 'silver'
    forged([(.0095, 0), (.0085, .35), (.0068, .7), (.005, .95), (.0004, 1.03)], .0066, 'fuller', (0, 0, z), upto=.3, n=7)
    rbox(.015, .0085, .05, (0, 0, z-.01), 'steel', r=.002)
    rbox(.034, .02, .017, (0, 0, z-.027), g, r=.005, seg=3)
    # long straight quillons, one turned up and one down
    for s in sides():
        tube([(s*.012, 0, z-.018), (s*.05, 0, z-.018), (s*.088, 0, z-.016), (s*.103, 0, z-.018+s*.014)], [.0052, .0036, .0042, .0052], g, 10)
        ball(.0078, (s*.1055, 0, z-.018+s*.018), g, s=(1, 1, 1.2), seg=14)
        torus(.0046, .0013, (s*.078, 0, z-.016), g, axis='x', seg=12, seg2=5)
    # swept rings and knuckle bow
    w = .0033
    k = np.linspace(0, TAU, 25)[:-1]
    tube(np.c_[.034*np.cos(k), .036*np.sin(k), z+.012+.012*np.cos(k*2)], w, g, 8, 0, True)
    tube(np.c_[.05*np.cos(k), .053*np.sin(k), z-.012+.006*np.sin(k)], w, g, 8, 0, True)
    for s in sides():
        for r in sides():
            tube([(s*.012, 0, z-.02), (s*.03, r*.024, z-.02), (s*.036, r*.037, z-.012), (s*.026, r*.026, z+.008)], w*.9, g, 7)
        tube([(s*.01, 0, z-.014), (s*.026, 0, z+.004), (s*.022, 0, z+.026), (s*.007, 0, z+.034)], w, g, 7)
    tube([(.03, 0, z-.018), (.056, 0, z-.045), (.057, 0, z-.1), (.042, 0, z-.155), (.012, 0, z-.182)], [w, w*1.1, w*1.5, w*1.1, w], g, 9)
    tube([(.038, -.036, z-.012), (.06, -.022, z-.05), (.055, 0, z-.11)], w*.85, g, 7)
    ball(.0065, (.0572, 0, z-.075), g, s=(1, 1, 1.4), seg=12)
    wrapgrip(.0105, .118, (0, 0, .087), 'leather#1f1d1f', 'silver', 20, .16)
    lathe([(0, 0), (.004, 0), (.0055, .004), (.004, .008), (.0125, .017), (.0165, .031), (.0125, .046), (.007, .052), (.0085, .057), (.007, .062), (0, .062)], (0, 0, .025), g, 24, sm=3, flute=(12, .025))


@asset('fantasy', 'dagger-assassin', SW, 'weapon melee knife stealth')
def _():
    z = .165
    forged([(.012, 0), (.0105, .018), (.015, .05), (.0195, .09), (.0145, .17), (.0085, .235), (.0003, .29)], .0072, 'fuller', (0, 0, z), 'silver#4a4f57', 'silver#c4cad1', upto=.42)
    m = 'blackiron'
    rbox(.032, .017, .018, (0, 0, z-.013), m, r=.004, seg=3)
    for s in sides():  # claw quillons
        tube([(s*.012, 0, z-.004), (s*.03, 0, z-.007), (s*.048, 0, z+.004), (s*.055, 0, z+.026), (s*.051, 0, z+.041)], [.0068, .0062, .0052, .0036, .0004], m, 10, flat=.8)
        tube([(s*.03, 0, z-.007), (s*.038, 0, z-.016), (s*.037, 0, z-.027)], [.004, .0028, .0003], m, 8)
        lathe([(.0052, 0), (.005, .0016), (.0028, .0034), (0, .0038)], (0, s*.008, z-.004), 'gem#7a1424', 8, rot=(-s*90, 0, 0), soft=10)
        torus(.0056, .0011, (0, s*.0088, z-.004), 'silver', axis='y', seg=16, seg2=5)
    wrapgrip(.0108, .1, (0, 0, z-.114), 'leather#241c1e', 'silver', 12, .18)
    lathe([(0, 0), (.0055, .001), (.0085, .008), (.013, .016), (.0135, .021), (.0105, .026), (.0088, .03), (0, .03)], (0, 0, z-.142), m, 6, soft=22)
    tube([(0, 0, z-.14), (0, 0, z-.15), (0, 0, z-.163)], [.0055, .0035, .0004], m, 8, 3)
    torus(.0112, .0016, (0, 0, z-.115), 'silver', seg=18, seg2=6)


@asset('fantasy', 'katana-black', SW, 'weapon melee sword samurai japanese')
def _():
    z = .3
    b = lambda q: .055*((q+.3)/1.04)**2-.0046
    forged([(.0155, 0), (.0148, .25), (.0138, .5), (.0128, .66), (.0108, .708), (.0005, .745)], .0072, 'katana', (0, 0, z), 'shine~.18#a4acb4', 'shine~.34#e9edf0', b, waves=.13, n=16, tip=.25)
    rbox(.032, .0098, .026, (0, 0, z-.001), 'gold', r=.002)  # habaki
    for s in sides():
        rbox(.034, .021, .0012, (0, 0, z-.0062+s*.0036), 'copper', r=.0005, c=True)
    # pierced iron guard with a rolled rim
    k = circ(.039, 40, ry=.037)
    pet = [np.vstack([arc(.03, a+14, a+76, 7), arc(.019, a+70, a+20, 5)]) for a in (0, 90, 180, 270)]
    extr(k, .0045, (0, 0, z-.0085), 'blackiron', 'xy', b=.001, holes=pet)
    tube(np.c_[k*.99, np.full(40, z-.0062)], .0032, 'blackiron', 8, 0, True)
    for i in ring(4, .0245, 45):
        ball(.0028, (0, 0, z-.0045), 'gold', s=(1.6, 1, .6), seg=10, rows=6)
    h, x0 = .262, -.0025
    with at(x0, 0, z-.0095-h):
        f = lambda t: 1-.09*math.sin(math.pi*t)
        with at(s=(1, .72, 1)):
            lathe([(0, 0)]+[(.0158*f(t), h*t) for t in np.linspace(0, 1, 10)]+[(0, h)], m='scale#e8e0cc', seg=20)
        n = 15
        for s in sides():  # crossing silk wrap leaving diamonds of ray skin
            for k in range(2):
                q = []
                for i in range(n*8+1):
                    t = i/(n*8)
                    a = s*t*n/2*TAU+k*math.pi
                    R = f(t)*(1+.05*math.sin(a*2+s))
                    q.append((.0166*R*math.cos(a), .0122*R*math.sin(a), h*(.035+.93*t)))
                tube(q, .0042, 'cloth#20242e', 5, 0, flat=.34)
        for s in sides():
            tube([(-.002, s*.0118, h*.62), (.001, s*.013, h*.66), (-.001, s*.0118, h*.71)], [.001, .0026, .001], 'gold', 8)
        for q, l in ((-.001, .013), (h-.011, .012)):
            with at(0, 0, q, s=(1, .75, 1)):
                lathe([(0, 0), (.0155, 0), (.0172, .002), (.0172, l-.002), (.0165, l), (0, l)], m='blackiron', seg=24)
        with at(0, 0, -.012, s=(1, .75, 1)):
            lathe([(0, 0), (.011, .0008), (.0158, .005), (.0172, .012), (0, .012)], m='blackiron', seg=24)
        torus(.0036, .0011, (0, -.0125, .004), 'gold', axis='y', seg=14, seg2=5)


@asset('fantasy', 'cutlass-pirate', SW, 'weapon melee sword sea')
def _():
    z = .185
    b = lambda q: .085*(q/.7)**2
    forged([(.02, 0), (.0215, .2), (.0255, .42), (.0255, .54), (.017, .63), (.0004, .7)], .0072, 'sabre', (0, 0, z), 'shine~.32#a2a9b0', bend_=b, upto=.55)
    m = 'brass'
    # shell guard: a dished sheet that sweeps round to the pommel
    def shell(u, v):
        a = (v-.5)*math.pi*1.25*(1-.62*u**1.4)
        r = .056*(1-.45*u)+.006*math.cos(a*8)*(1-u)*.35
        p = np.array([(.012, z-.004), (.05, z-.02), (.064, z-.07), (.045, z-.128), (.006, z-.146)])
        p = spline(p, 8)
        q = [np.interp(u, np.linspace(0, 1, len(p)), p[:, i]) for i in (0, 1)]
        return q[0]*math.cos(a)+.002, r*math.sin(a), q[1]+.012*(1-u)*(1-math.cos(a))
    sheet(shell, 20, 22, m, .0022)
    q = np.array([shell(u, 0) for u in np.linspace(0, 1, 14)])
    tube(q, .0024, m, 6, 0)
    tube(np.array([shell(u, 1) for u in np.linspace(0, 1, 14)]), .0024, m, 6, 0)
    rbox(.05, .02, .012, (0, 0, z-.012), m, r=.004)
    tube([(-.015, 0, z-.006), (-.045, 0, z-.007), (-.058, 0, z-.02), (-.054, 0, z-.031)], [.0062, .005, .0052, .006], m, 10)
    ball(.0078, (-.052, 0, z-.036), m, seg=14)
    wrapgrip(.0138, .115, (0, 0, z-.128), 'leather#3a2a1c', 'brass', 11)
    lathe([(0, 0), (.006, 0), (.009, .004), (.017, .011), (.0185, .02), (.0145, .029), (.012, .033), (0, .033)], (0, 0, z-.161), m, 24, sm=2)


def runes(z, w, y, m='gold', rot=(0, 0, 0)):
    """A row of simple angular marks."""
    G = ('0042 4204', '2024 2442 2240', '0004 0422 2200', '1014 1432 3230', '2024 0222', '0033 3003')
    with at(0, 0, z, rot):
        for i in range(5):
            for st in G[i % len(G)].split():
                p = [(int(st[k])-2, int(st[k+1])) for k in (0, 2)]
                k = w*.036
                beam(((i-2)*w*.2+p[0][0]*k, y, p[0][1]*k), ((i-2)*w*.2+p[1][0]*k, y, p[1][1]*k), k*.8, k*.7, m, (0, -1, 0))


@asset('fantasy', 'warhammer-dwarven', RPG, 'weapon melee two-handed')
def _():
    shaft(.98, .019, 'walnut')
    d, g = 'silver#6a7078', 'gold#c99a3c'
    wrapgrip(.0205, .26, (0, 0, .07), 'leather#3e2a1c', 'brass', 17, .08, .86)
    lathe([(0, 0), (.012, .001), (.025, .01), (.027, .024), (.023, .04), (.0245, .047), (.021, .056), (0, .056)], (0, 0, -.004), d, 8, soft=22)
    c = .945
    # block head with bevelled cheeks, a waist, and stepped octagonal faces
    rbox(.135, .108, .128, (0, 0, c), d, r=.012, seg=3, c=True)
    for s in sides():
        with at(s*.066, 0, c, (0, s*90, 0)):
            lathe([(0, 0), (.05, 0), (.052, .004), (.044, .016), (.044, .026), (.068, .042), (.073, .048), (.073, .088), (.068, .094), (.056, .097), (.054, .094), (0, .094)], m='silver#8d949b', seg=8, soft=20)
            lathe([(.0445, .017), (.049, .017), (.049, .025), (.0445, .025)], m=g, seg=8, soft=20)
            for i in ring(8, .0665):  # studs near the rim
                rivets([(0, 0, .0935)], .0032)
        y = s*.054
        extr([(-.05, -.046), (.05, -.046), (.056, -.04), (.056, .04), (.05, .046), (-.05, .046), (-.056, .04), (-.056, -.04)], .005, (0, y, c), g, b=.0015,
             holes=[[(-.044, -.036), (.044, -.036), (.048, -.032), (.048, .032), (.044, .036), (-.044, .036), (-.048, .032), (-.048, -.032)]])
        with at(0, 0, 0, (0, 0, 0 if s < 0 else 180)):
            lathe([(.0205, 0), (.0205, .003), (.016, .0055), (.0145, .003), (0, .003)], (0, -.0535, c), g, 6, rot=(90, 0, 0), soft=15)
            ball(.0132, (0, -.055, c), 'glow#ff8a2a', s=(1, .45, 1), seg=12)
            for k in sides():
                for j in sides():
                    beam((k*.02, -.0545, c+j*.009), (k*.043, -.0545, c+j*.028), .0045, .0035, g, (0, -1, 0))
            runes(c-.0335, .075, -.0542, 'glow#ff8a2a')
    for q, h in ((c-.094, .032), (c+.062, .024)):
        lathe([(.02, 0), (.03, .002), (.032, .007), (.027, .012), (.027, h-.008), (.035, h-.002), (.035, h+.002), (.02, h+.002)], (0, 0, q), g, 20)
    lathe([(.022, 0), (.026, .008), (.014, .02), (0, .034)], (0, 0, c+.086), d, 8, soft=20)
    for s in sides():  # langets down the shaft
        rextr(spline([(-.009, .16), (-.008, .02), (0, 0), (.008, .02), (.009, .16)], 4), .004, .0012, (0, s*.0165, c-.26), d)
        rivets([(0, s*.0185, c-.24+i*.045) for i in range(3)], .003, (-s*90, 0, 0), 'brass')


@asset('fantasy', 'mace-flanged', RPG, 'weapon melee blunt')
def _():
    d, st = 'silver#5d636b', 'shine~.25#a6adb5'
    lathe([(0, .03), (.0125, .03), (.012, .3), (.0128, .54), (0, .54)], m=d, seg=16)
    wrapgrip(.0145, .15, (0, 0, .045), 'leather#4a2f20', 'steel', 13, .1, .95)
    lathe([(0, 0), (.009, .001), (.016, .008), (.021, .018), (.017, .029), (.013, .034), (0, .034)], (0, 0, 0), d, 20, sm=2)
    for z in (.225, .37):
        lathe([(.012, 0), (.0165, .002), (.0185, .007), (.0165, .012), (.012, .014)], (0, 0, z), 'brass', 20)
    for i in range(9):  # twisted shaft section
        helix(.0122, .125, .6, .0018, (0, 0, .242), d, start=i*TAU/9, n=16, seg=5)
    lathe([(.0128, 0), (.021, .004), (.024, .012), (.0215, .024), (.0225, .11), (.0215, .165), (.025, .172), (.022, .182), (.012, .19), (0, .19)], (0, 0, .5), d, 24)
    out = spline([(.016, -.074), (.03, -.07), (.052, -.052), (.056, -.026), (.074, .002), (.056, .022), (.05, .046), (.03, .066), (.016, .072)], 3)
    for i in ring(7):
        rextr(np.vstack([out, [(.016, .0)]]), .0085, .0035, (0, 0, .594), st, seg=2)
        rextr(spline([(.03, -.035), (.044, -.02), (.05, 0), (.04, .024), (.03, .03)], 3, True), .0098, .001, (0, 0, .594), d, seg=1)
        rivets([(.0232, 0, .511)], .0024, (0, 90, 0), 'brass')
    lathe([(.014, 0), (.022, .003), (.0235, .01), (.017, .016), (.013, .026), (.011, .04), (0, .062)], (0, 0, .684), st, 16, sm=2)


@asset('fantasy', 'halberd-guard', RPG+' tactics-rpg', 'weapon polearm axe spear')
def _():
    st, d = 'silver#a9afb6', 'silver#5d636b'
    shaft(1.9, .017, 'oak', seg=14)
    wrapgrip(.0185, .3, (0, 0, .72), 'leather#3e2a1c', 'brass', 18, .06, .86)
    lathe([(0, 0), (.004, .002), (.012, .05), (.0195, .06), (.02, .13), (.018, .135)], (0, 0, -.03), d, 14)
    c = 1.84
    # crescent axe with a ground edge and pierced trefoil
    ax = np.vstack([[(.012, -.05)], spline([(.05, -.052), (.1, -.085), (.158, -.15)], 5), spline([(.176, -.13), (.205, -.05), (.207, .04), (.182, .118)], 6),
                    spline([(.162, .134), (.112, .078), (.06, .048), (.012, .05)], 5)])
    hol = [circ(.0095, 14, .093+.0145*math.cos(a), .001+.0145*math.sin(a)) for a in (0, 2.094, 4.189)]
    extr(ax, .009, (0, 0, c), st, b=.0015, holes=hol)
    e0 = spline([(.158, -.15), (.192, -.05), (.193, .04), (.162, .134)], 8)
    e1 = spline([(.17, -.152), (.216, -.052), (.218, .044), (.176, .137)], 8)
    for s in sides():
        g = [[(a[0], s*.0045, c+a[1]), (b[0], 0, c+b[1])] for a, b in zip(e0, e1)]
        g = g if s > 0 else [q[::-1] for q in g]
        loft(g, 'silver#dfe3e7', closed=False, caps=False)
    # back spike, faceted and hooked
    q = spline([(-.012, 0), (-.06, .006), (-.11, 0), (-.165, -.045)], 5)
    w = np.linspace(.034, .0006, len(q))
    loft([[(x, -.008*k/.034, c+y), (x, 0, c+y-k), (x, .008*k/.034, c+y), (x, 0, c+y+k)] for (x, y), k in zip(q, w)], st, soft=15)
    rbox(.046, .036, .115, (0, 0, c), d, r=.006, seg=3, c=True)
    for s in sides():
        rivets([(k*.014, s*.018, c+j*.042) for k in sides() for j in sides()], .0042, (-s*90, 0, 0), 'brass')
        rextr([(-.008, .34), (-.008, .012), (0, 0), (.008, .012), (.008, .34)], .004, .001, (0, s*.016, c-.4), d)
        rivets([(0, s*.018, c-.38+i*.09) for i in range(4)], .0033, (-s*90, 0, 0), 'brass')
    lathe([(.02, 0), (.0215, .01), (.014, .034), (.0175, .046), (.012, .06), (.01, .07)], (0, 0, c+.055), d, 16)
    forged([(.0125, 0), (.019, .035), (.0165, .12), (.01, .23), (.0004, .31)], .016, 'diamond', (0, 0, c+.115), st, tip=.2)
    # tassel
    torus(.02, .0055, (0, 0, c-.075), 'cloth#d8b04a', seg=18, seg2=8)
    for i in ring(26, .019):
        l = rand(.12, .17)
        tube([(0, 0, c-.075), (.013, 0, c-.1), (.012+rand(-.004, .004), rand(-.004, .004), c-.075-l*.7), (.009, rand(-.006, .006), c-.075-l)], [.0042, .005, .0042, .0015], 'cloth#a82a2a', 5, 2)


@asset('fantasy', 'crossbow-hunter', RPG+' 3d-action-adventure', 'weapon ranged')
def _():
    w, st, d = 'walnut', 'silver#8d949b', 'silver#4c5259'
    tiller = np.vstack([[(-.36, -.026)], [(-.05, -.03), (.09, -.032)], spline([(.13, -.036), (.17, -.066), (.2, -.074), (.215, -.05)], 4),
                        spline([(.26, -.062), (.34, -.1), (.375, -.112), (.392, -.09), (.394, -.03), (.385, .004), (.34, .012), (.27, .004), (.2, .014)], 4), [(.06, .018), (-.36, .018)]])
    rextr(tiller, .044, .012, m=w, plane='yz', seg=4)
    rbox(.047, .012, .105, (0, .392, -.106), 'leather#2a1d16', r=.004)
    for s in sides():  # carved cheek panels, brass rail and lock plate
        rextr(spline([(.24, -.035), (.33, -.075), (.365, -.07), (.366, -.02), (.3, -.008)], 4, True), .004, .0015, (s*.0215, 0, 0), 'wood#7a4f30', 'yz')
        rextr(spline([(-.02, -.018), (.06, -.022), (.1, -.012), (.08, .008), (-.02, .008)], 3, True), .003, .001, (s*.0225, 0, 0), 'brass', 'yz')
        for y in (-.012, .083):
            screw((s*.0238, y, -.005), .0045, (0, s*90, 0))
        rod((s*.0128, -.35, .0205), (s*.0128, .0, .0205), .0022, 'brass', seg=6)
    # steel prod, recurved, with nocks and lashings
    P = np.array([(-.33, -.2, .008), (-.305, -.228, .006), (-.2, -.288, .003), (-.08, -.312, .001), (0, -.316, 0), (.08, -.312, .001), (.2, -.288, .003), (.305, -.228, .006), (.33, -.2, .008)])
    tube(P, [.0045, .0065, .0085, .0105, .0115, .0105, .0085, .0065, .0045], st, 12, 4, flat=2.1)
    for s in sides():
        torus(.0062, .0028, (s*.323, -.207, .0075), d, (0, 0, s*-45), axis='y', seg=14, seg2=6)
        for k in range(4):
            with at(s*(.017+k*.0075), -.316+.0005*k, 0):
                torus(.0205, .0034, m='rope', axis='x', seg=16, seg2=6)
        n0, n1 = np.array([s*.322, -.205, .0085]), np.array([s*.004, .018, .027])
        for k in range(2):  # twisted string
            t = np.linspace(0, 1, 26)[:, None]
            a = t*46+k*math.pi
            tube(n0+(n1-n0)*t+.0013*np.c_[np.cos(a)*.5, np.cos(a), np.sin(a)], .0015, 'rope#d8cba8', 5, 0)
    rbox(.058, .05, .046, (0, -.325, -.003), d, r=.006, c=True)
    # stirrup
    tube([(-.028, -.34, 0), (-.052, -.37, 0), (-.056, -.42, 0), (-.04, -.45, 0), (.04, -.45, 0), (.056, -.42, 0), (.052, -.37, 0), (.028, -.34, 0)], .0058, d, 9, 5)
    # nut, trigger, guard
    cyl(.0165, .02, (0, .022, .014), 'bone', axis='x', seg=22)
    with node('trigger', 0, .075, -.028):
        tube([(0, 0, .006), (0, .008, -.018), (0, .003, -.034), (0, -.006, -.044)], [.0045, .004, .0035, .003], d, 8, flat=.7)
    tube([(0, .02, -.03), (0, .035, -.066), (0, .1, -.079), (0, .15, -.07), (0, .165, -.045)], .0036, d, 8, flat=1.8)
    # bolt with a socketed broadhead
    rod((0, .012, .0255), (0, -.42, .0255), .0045, 'birch', seg=10)
    lathe([(.0055, 0), (.006, .03), (.0035, .045)], (0, -.4, .0255), d, 10, rot=(90, 0, 0))
    for s in sides():
        extr([(0, .062), (s*.013, .008), (s*.011, 0), (s*.003, .018)], .0018, (0, -.435, .0255), st, 'xy', b=.0006, rot=(0, 0, 180))
        for k in (0, 1):
            leaf(.075, .02, (s*.004, -.075, .0275), 'cloth#c9b088' if k else 'cloth#a53b2c', (0 if k else 90, 0, 90 - s*3), n=5, t=.0008, droop=0, fold=0) if k == 0 and s > 0 or k else None
