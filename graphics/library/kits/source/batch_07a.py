"""Batch 7: horror props, sci-fi base modules, office, frozen and desert nature, desserts."""
from families import *  # noqa: F401,F403

HR = 'survival-horror psychological-horror escape-room-and-hidden-object point-and-click-adventure'


# ---- horror
@asset('fantasy', 'coffin-open-vampire', HR, 'casket halloween gothic')
def _():
    o = np.array([(-.24, -.95), (.24, -.95), (.4, .45), (.25, .95), (-.25, .95), (-.4, .45)])
    extr(o, .06, m='ebony', plane='xy', b=.01); extr(o*.97, .42, (0, 0, .055), 'ebony', 'xy', b=.008, holes=[inset(o*.97, .04)]); extr(inset(o, .075), .1, (0, 0, .055), 'cloth#8a1626', 'xy', b=.03)
    for i in range(6):
        for s in sides():
            y = -.75+i*.26
            w = np.interp(y, [-.95, .45, .95], [.24, .4, .25])*.97-.055
            blob(.075, (s*w, y, .36), 'cloth#8a1626', (.35, 1.5, 1.2), n=.08, sub=2)
    box(.34, .24, .08, (0, .66, .15), 'cloth#c8a8a8', b=.035)
    with node('lid', .42, 0, .48, (0, 62, 0)):
        extr(o, .05, (-.36, 0, 0), 'ebony', 'xy', b=.01); extr(inset(o, .06), .03, (-.36, 0, -.028), 'cloth#8a1626', 'xy', b=.01); box(.06, 1.0, .02, (-.36, 0, .05), 'gold'); box(.34, .06, .021, (-.36, .28, .05), 'gold')
    for s in sides():
        for y in (-.4, .3):
            w = np.interp(y, [-.95, .45], [.24, .4])
            torus(.05, .009, (s*(w+.0), y, .27), 'gold', axis='x', seg=18, seg2=6)


@asset('fantasy', 'gravestone-cracked', HR+' action-roguelite', 'tomb graveyard cemetery')
def _():
    blob(.6, (0, -.45, -.02), 'soil', (.75, 1.35, .22), n=.12); box(.8, .32, .14, m='stone#7a7c78', b=.03)
    with at(0, 0, .12, (-4, 3, 0)):
        o = np.vstack([[(-.3, 0), (.3, 0)], [(.3*math.cos(t), .6+.3*math.sin(t)) for t in np.linspace(0, math.pi, 14)]])
        extr(o, .14, m='stone#8a8c86', b=.02); extr(inset(o, .045), .148, m='stone#7c7e79', b=.004); text('RIP', .16, (0, -.076, .52), 'stone#3c3e3c', t=.012)
        tube([(.3, -.076, .42), (.18, -.077, .4), (.1, -.077, .3), (.0, -.077, .27), (-.04, -.077, .16)], .006, 'black', 5, 0)
        for i in range(3):
            box(.3-.06*i, .012, .012, (0, -.074, .42-.05*i-.28), 'stone#3c3e3c', b=0)
    [tuft(10, .22, .02, .08, at_=(x, y, 0)) for x, y in ((-.4, -.1), (.42, -.2), (-.3, .2), (.38, .15), (-.45, -.8))]
    for i, c in enumerate(('#c8a0b0', '#e0d8c0', '#a84050')):
        rod((-.05+i*.05, -.25, .12), (.02+i*.06, -.6, .17), .005, 'leaf#5a6a3a'); ball(.03, (.02+i*.06, -.6, .17), 'leaf'+c, seg=9, rows=6)


@asset('fantasy', 'lantern-skull-hanging', HR+' '+RPG, 'light candle halloween')
def _():
    torus(.03, .006, (0, 0, .62), 'blackiron', axis='y'); chain((0, 0, .59), (0, 0, .4), .035, .005)
    sdf([((0, 0, .27), None, (.1, .115, .1), 0, '#ffffff'), ((0, -.05, .19), None, (.065, .065, .055), 0, '#ffffff')], .03, 48, 'bone', cuts=[((s*.04, -.1, .255), None, (.026, .05, .024), 0, '#fff') for s in sides()]+[((0, -.115, .215), None, (.013, .03, .017), 0, '#fff')])
    for s in sides():
        ball(.022, (s*.04, -.075, .255), 'glow#ff8a2a*2', seg=12, rows=8)
    teethx = np.linspace(-.04, .04, 7)
    for x in teethx:
        box(.0095, .014, .02, (x, -.108+abs(x)*.35, .128), 'bone', b=.002)
    lathe([(.0, .405), (.02, .4), (.075, .365), (.09, .35), (.0, .35)], m='blackiron', seg=20); torus(.1, .007, (0, 0, .3), 'blackiron', seg=30, seg2=6)
    for i in ring(4, .1, 0):
        rod((0, 0, .02), (0, 0, .3), .005, 'blackiron'); ball(.011, (0, 0, .02), 'blackiron')
    torus(.1, .007, (0, 0, .06), 'blackiron', seg=30, seg2=6)


@asset('home', 'electric-chair-old', HR, 'prison asylum execution')
def _():
    w = 'wood#5a4230'
    legs(.6, .6, .48, .09, w); box(.7, .7, .07, (0, 0, .46), w); [box(.09, .09, .95, (s*.3, .3, .5), w) for s in sides()]
    for i in range(3):
        box(.55, .04, .16, (0, .29, .65+i*.24), w)
    for s in sides():
        box(.1, .62, .05, (s*.33, -.02, .74), w); box(.07, .07, .23, (s*.33, -.28, .52), w); box(.13, .05, .02, (s*.33, -.15, .785), 'leather'); torus(.045, .012, (s*.33, -.15, .78), 'leather', axis='y', seg=18, seg2=6); torus(.055, .013, (s*.2, -.34, .16), 'leather', seg=18, seg2=6)
    box(.5, .02, .07, (0, .26, .86), 'leather'); lathe([(0, .1), (.06, .09), (.1, .05), (.11, 0), (.1, 0), (.05, .07), (0, .08)], (0, .16, 1.32), 'iron', 22); cyl(.015, .06, (0, .16, 1.41), 'copper')
    tube([(0, .16, 1.46), (.05, .25, 1.6), (.3, .4, 1.4), (.45, .4, .6), (.5, .35, .1), (.7, .2, .02)], .012, 'rubber', 8); box(.2, .2, .55, (.8, .12, 0), 'metal#4a5048', b=.01); cyl(.05, .02, (.8, .01, .42), 'white', axis='y')
    with node('lever', .8, .0, .2, (30, 0, 0)):
        rod((0, 0, 0), (0, 0, .16), .01, 'steel'); ball(.022, (0, 0, .17), 'gloss#c02a20')


@asset('fantasy', 'gallows-wooden', HR+' open-world-rpg', 'execution western medieval')
def _():
    planks(2.6, 2.2, .07, 10, (0, 0, 1.2), 'driftwood', along='y')
    for x in sides():
        for y in sides():
            box(.14, .14, 1.17, (x*1.15, y*.95, 0), 'walnut'); beam((x*1.15, y*.95, .5), (x*.5, y*.95, 1.15), .09, .09, 'walnut')
    box(.18, .18, 3.0, (1.0, .7, 1.2), 'walnut'); beam((1.1, .7, 4.1), (-.7, .7, 4.1), .16, .16, 'walnut'); beam((1.0, .7, 3.3), (.25, .7, 4.05), .1, .1, 'walnut')
    rope([(-.4, .7, 4.0), (-.4, .7, 3.3)], .02)
    for i in range(6):
        torus(.028, .014, (-.4, .7, 3.12+i*.026), 'rope', seg=14, seg2=6)
    torus(.14, .018, (-.4, .7, 2.98), 'rope', axis='y', seg=26, seg2=8)
    for i in range(6):
        box(.8, .26, .05, (-.4, -1.2-.22*(5-i), .15+i*.2), 'driftwood')
    for s in sides():
        beam((-.4+s*.4, -2.4, .05), (-.4+s*.4, -1.05, 1.22), .07, .18, 'walnut', (1, 0, 0))


@asset('home', 'painting-haunted-portrait', HR, 'frame picture antique')
def _():
    for s in sides():
        beam((s*.42, -.0, .0), (s*.42, 0, 1.2), .1, .06, 'gold'); beam((-.47, 0, .6+s*.55), (.47, 0, .6+s*.55), .1, .062, 'gold')
        for z in (.05, 1.15):
            lathe([(0, .03), (.05, .02), (.075, 0)], (s*.42, -.03, z), 'gold', 16, (90, 0, 0), flute=(8, .1))
    box(.8, .02, 1.06, (0, .005, .07), 'cloth#2a2420')
    ball(.19, (0, -.0, .72), 'skin#a8b098', s=(.75, .16, 1), seg=22, rows=14); ball(.21, (0, .0, .78), 'fur#17140f', s=(.85, .1, 1.05), seg=20, rows=12)
    loft([[(x*k, -.008+y*.02, z) for x, y in circ(1, 18)] for z, k in ((.1, .33), (.4, .3), (.5, .2), (.58, .06))], 'cloth#3a1a24')
    for s in sides():
        ball(.028, (s*.06, -.03, .74), 'black', s=(1.1, .3, .8), seg=12, rows=8); ball(.009, (s*.06, -.038, .74), 'glow#ff3020*2.5', seg=8, rows=6)
    tube([(-.05, -.03, .62), (0, -.03, .605), (.05, -.03, .62)], .005, 'gloss#5a1016', 6); ball(.02, (0, -.022, .5), 'gem#c02030', s=(1, .5, 1.3))


@asset('nature', 'scarecrow-sinister', HR+' farming-sim', 'field halloween pumpkin')
def _():
    rod((0, 0, 0), (0, 0, 1.75), .04, 'driftwood'); rod((-.75, 0, 1.35), (.75, 0, 1.35), .032, 'driftwood')
    sdf([((0, -.03, 1.3), (0, -.03, .85), .16, .19, '#ffffff'), ((-.12, -.02, 1.36), (-.6, -.01, 1.33), .08, .07, '#ffffff'), ((.12, -.02, 1.36), (.6, -.01, 1.33), .08, .07, '#ffffff')], .05, 48, 'cloth#5a4632')
    for s in sides():
        for i in range(14):
            a = i*2.4
            rod((s*.6, 0, 1.33), (s*(.78+rand(0, .08)), .07*math.cos(a), 1.33+.09*math.sin(a)-.04), .006, 'straw', .002, 4)
    for i in range(26):
        a = i*TAU/26
        x, y = .16*math.cos(a), .16*math.sin(a)-.03
        beam((x, y, .85), (x*1.35, y*1.35, .5+rand(-.12, .1)), .05, .008, 'cloth#4a3a2a', (x, y, 0))
    with at(0, -.02, 1.72):
        lathe([(0, -.15), (.1, -.14), (.17, -.05), (.17, .05), (.1, .13), (0, .11)], m='gloss#d8701a', seg=40, sm=2, flute=(10, .05)); rod((0, 0, .1), (.02, 0, .2), .02, 'leaf#5a6a2a')
        for s in sides():
            extr([(-.045, -.015), (.045, -.03), (s*.03, .05)] if s > 0 else [(-.045, -.03), (.045, -.015), (-.03, .05)], .03, (s*.065, -.153, .02), 'glow#ffb02a*1.8', b=.002, rot=(0, 0, s*22))
        o = [(-.1, .0), (-.06, -.03), (-.03, -.01), (0, -.045), (.03, -.01), (.06, -.03), (.1, 0), (.05, -.075), (0, -.09), (-.05, -.075)]
        extr(o[::1], .05, (0, -.147, -.035), 'glow#ffb02a*1.8', b=0)
        lathe([(.0, .16), (.09, .14), (.11, .02), (.24, .0), (.24, -.012), (0, -.01)], (0, .01, .1), 'cloth#2f2620', 26)
    for s in sides():
        box(.1, .02, .1, (s*.07, -.215+.0*s, .98+.06*s), pick('cloth#8a4a3a', 'cloth#4a5a6a'), (0, s*12, 0), b=.004)


@asset('nature', 'spider-web-corner', HR+' '+RPG, 'cobweb halloween dungeon')
def _():
    hub = np.array([.75, -.1, .85])
    E = [np.array(p) for p in ((0, 0, 1.9), (0, 0, 1.1), (0, 0, .3), (.45, -.02, 0), (1.1, -.03, 0), (1.75, 0, .0), (1.5, -.05, .75), (1.05, -.05, 1.55), (.5, -.02, 1.9))]
    for p in E:
        tube([tuple(p), tuple((p+hub)/2+[0, .0, -.02]), tuple(hub)], .006, 'cloth#e8eaec', 5, 3)
    for j in range(1, 9):
        t = j/9.
        for a, b in zip(E, E[1:]+E[:1]):
            p, q = hub+(a-hub)*t, hub+(b-hub)*t
            m = (p+q)/2*.93+hub*.07+np.array([0, 0, -.015])
            tube([tuple(p), tuple(m), tuple(q)], .0035, 'cloth#dfe2e6', 4, 3)
    with at(.95, -.13, .95, (90, 0, 25)):
        ball(.075, (0, .09, 0), 'fur#1d1a1c', s=(.9, 1.15, .85)); ball(.045, m='fur#1d1a1c'); extr([(-.02, .03), (.02, .03), (0, 0), (.02, -.03), (-.02, -.03), (0, 0)][::-1], .004, (0, .1, .065), 'gloss#d01820', 'xy', b=0)
        for s in sides():
            for i in range(4):
                a = math.radians(55-i*37)
                d = np.array([s*math.cos(a), -math.sin(a), 0])
                tube([(0, 0, 0), tuple(d*.1+[0, 0, .07]), tuple(d*.2+[0, 0, -.03])], [.009, .007, .003], 'fur#1d1a1c', 6)


@asset('home', 'wheelchair-rusty', HR, 'hospital asylum abandoned')
def _():
    st, cl = 'rust#8a6a58', 'leather#3a2a22'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.3, .12, .3):
            torus(.29, .016, m='rubber', axis='x', seg=40, seg2=8); torus(.31 - .035, .008, (s*.035, 0, 0), 'steel', axis='x', seg=40, seg2=6); cyl(.025, .06, m='steel', axis='x')
            for i in ring(14, 0, 0, 'x'):
                rod((0, .02, 0), (0, .28, 0), .0025, 'steel', seg=5)
        torus(.075, .018, (s*.24, -.36, .093), 'rubber', axis='x', seg=22, seg2=7); cyl(.06, .015, (s*.24, -.36, .093), st, axis='x'); rod((s*.24, -.36, .17), (s*.24, -.3, .45), .012, st)
        tube([(s*.24, .22, .15), (s*.24, .22, .9), (s*.24, .33, .93)], .012, st, 8, 3); rod((s*.24, -.3, .45), (s*.24, .22, .45), .012, st); tube([(s*.24, .22, .68), (s*.24, -.2, .68), (s*.24, -.28, .6), (s*.24, -.3, .45), (s*.24, -.42, .16)], .012, st, 8, 3); box(.05, .3, .03, (s*.24, .0, .685), cl, b=.01); box(.17, .16, .012, (s*.13, -.48, .13), st, (12, 0, 0)); rod((s*.24, .35, .93), (s*.24, .42, .93), .017, 'rubber')
    sheet(lambda u, v: ((u-.5)*.46, -.28+.48*v, .455-.03*math.sin(u*math.pi)), 8, 4, cl, .014); sheet(lambda u, v: ((u-.5)*.46, .225+.03*math.sin(u*math.pi), .5+.36*v), 8, 4, cl, .014); rod((-.24, .1, .25), (.24, .1, .25), .01, st)


@asset('fantasy', 'ouija-spirit-board', HR, 'seance table occult')
def _():
    cyl(.42, .03, (0, 0, .5), 'mahogany', seg=40, b=.008); lathe([(0, 0), (.2, 0), (.18, .03), (.05, .08), (.045, .4), (.12, .5), (0, .5)], m='mahogany', seg=22)
    box(.5, .34, .012, (0, -.03, .53), 'wood#b88a52', (0, 0, 6), b=.003)
    with at(0, -.03, .5428, (0, 0, 6)):
        L = 'ABCDEFGHIJKLM', 'NOPQRSTUVWXYZ'
        for r, w in enumerate(L):
            for i, ch in enumerate(w):
                a = math.radians(152-i*10.3)
                R = .27-.055*r
                with at(R*math.cos(a), R*math.sin(a)*.62-.06, 0, (-90, 0, math.degrees(a)-90)):
                    text(ch, .022, m='black', t=.0016)
        for x, w in ((-.17, 'YES'), (.17, 'NO')):
            with at(x, .11, 0, (-90, 0, 0)):
                text(w, .02, m='black', t=.0016)
        with at(0, -.14, 0, (-90, 0, 0)):
            text('GOODBYE', .02, m='black', t=.0016)
    with node('planchette', .05, -.05, .557, (0, 0, 40)):
        extr(spline([(0, .08), (-.045, .0), (-.03, -.045), (.03, -.045), (.045, 0)], 5, True), .008, m='ebony', plane='xy', holes=[circ(.015, 14)]); cyl(.015, .004, (0, 0, .002), 'glass')
        for x, y in ((0, .05), (-.028, -.03), (.028, -.03)):
            ball(.006, (x, y, -.004), 'brass', seg=9, rows=6)
    for i, (x, y, h) in enumerate(((-.3, .15, .12), (.31, .12, .08), (-.28, -.2, .06), (.3, -.18, .1))):
        lathe([(0, 0), (.028, 0), (.026, .01), (.02, .014), (.02, h), (.012, h-.006), (0, h-.006)], (x, y, .53), 'wax#e8dcc0', 16); flame(.045, .011, (x, y, .53+h-.004))


# ---- sci-fi base
SB = 'space-exploration colony-sim base-building-rts factory-automation'
WP, OR = 'paint#dfe3e6', 'paint#e0802a'


@asset('scifi', 'habitat-dome-module', SB, 'colony mars building house')
def _():
    lathe([(0, 0), (3.1, 0), (3.1, .35), (2.95, .45), (0, .45)], m='gunmetal', seg=40)
    lathe([(2.9, .4)]+[(2.9*math.cos(t), .55+2.5*math.sin(t)) for t in np.linspace(0, 1.35, 12)]+[(0, 3.06)], m=WP, seg=40)
    for i in ring(8, 0, 22.5):
        tube([(2.93*math.cos(t), 0, .55+2.53*math.sin(t)) for t in np.linspace(0, 1.35, 10)], .06, 'gunmetal', 7, 0)
    for k in range(8):
        if k == 6:
            continue
        with at(rot=(0, 0, k*45)):
            sheet(lambda u, v: (2.93*math.cos(.42+.28*v)*math.cos((u-.5)*.42), 2.93*math.cos(.42+.28*v)*math.sin((u-.5)*.42), .55+2.53*math.sin(.42+.28*v)), 6, 3, 'glow#ffe2a8*.7', .04)
    box(1.5, 1.6, 1.9, (0, -2.9, .1), WP, b=.12); box(1.1, .08, 1.5, (0, -3.72, .2), 'gunmetal', b=.04)
    for s in sides():
        with node('door_l' if s > 0 else 'door_r', s*.25, -3.77, .25):
            box(.48, .05, 1.4, m=OR, b=.02); box(.2, .02, .3, (0, -.03, .9), 'gloss#1a2a34')
    box(.7, .06, .08, (0, -3.73, 1.82), 'glow#7fe0ff*1.4'); cyl(.35, .3, (0, 0, 3.0), 'gunmetal'); ball(.1, (0, 0, 3.4), 'glow#ff4030*1.6'); box(1.4, .9, .1, (0, -4.1, 0), 'gunmetal')


@asset('scifi', 'solar-panel-array', SB+' city-builder', 'power energy colony')
def _():
    lathe([(0, 0), (.4, 0), (.35, .1), (.12, .2), (.1, 1.4), (0, 1.4)], m='gunmetal', seg=22)
    with node('panel', 0, 0, 1.45, (38, 0, 0)):
        cyl(.08, 3.4, m='steel', axis='x')
        for s in sides():
            for k in range(2):
                with at(s*(.55+k*1.0), 0, .1):
                    box(.94, 1.9, .05, m='chrome', b=.008); [box(.27, .28, .012, ((i-1)*.295, (j-2.5)*.305, .047), 'gloss#1a3a8a', b=.002) for i in range(3) for j in range(6)]
            beam((s*.3, 0, .06), (s*1.95, 0, .06), .1, .06, 'steel')
    box(.4, .3, .5, (.6, .3, 0), WP, b=.03); box(.2, .02, .12, (.6, .14, .3), 'glow#5aff8a*1.2'); tube([(.4, .3, .1), (.25, .25, .04), (.1, .1, .12)], .025, 'rubber')


@asset('scifi', 'hydroponics-farm-rack', SB+' farming-sim', 'plants greenhouse colony food')
def _():
    for x in sides():
        for y in sides():
            box(.06, .06, 2.1, (x*.95, y*.28, 0), WP)
    for k in range(3):
        z = .3+k*.62
        box(1.86, .56, .16, (0, 0, z), WP, b=.02); box(1.76, .46, .02, (0, 0, z+.15), 'soil'); box(1.7, .1, .03, (0, 0, z+.57), 'glow#d86aff*1.6')
        for i in range(6):
            for j in sides():
                x, y = -.72+i*.29, j*.11
                if k == 0:
                    [leaf(.15, .09, (x, y, z+.16), 'leaf#7ac04a', (0, -45, a*60+i*20), t=0) for a in range(6)]
                elif k == 1:
                    rod((x, y, z+.15), (x, y, z+.36), .006, 'leaf'); [leaf(.09, .05, (x, y, z+.22+.03*a), 'leaf#4a8f3a', (0, -15, a*140), t=0) for a in range(4)]; [ball(.022, (x+.035*math.cos(a*2.1), y+.035*math.sin(a*2.1), z+.24+.03*a), 'gloss#e0302a', seg=9, rows=6) for a in range(3)]
                else:
                    tuft(9, .28, .02, .05, at_=(x, y, z+.16), tint=('#5aa04a', '#c0e08a'))
    box(1.96, .62, .08, (0, 0, 2.1), WP, b=.02); tube([(1.02, 0, .1), (1.06, 0, .7), (1.06, 0, 1.7), (1.0, 0, 2.05)], .03, 'gloss#3fa0d8', 9); cyl(.16, .5, (1.18, .1, 0), 'gloss#3fa0d8', b=.03); box(1.9, .6, .12, m='gunmetal', b=.02)


@asset('scifi', 'oxygen-generator-unit', SB, 'life support machine colony')
def _():
    box(2.4, 1.4, .2, m='gunmetal', b=.03); box(1.0, 1.1, 1.5, (-.6, 0, .2), WP, b=.08); box(.6, .04, .4, (-.6, -.56, 1.1), 'gloss#12202a', b=.01)
    for i in range(5):
        box(.05, .02, .08+.05*((i*3) % 5), (-.8+i*.1, -.585, 1.16), 'glow#5affc8*1.5', b=0)
    for k in range(2):
        with at(.35+k*.55, .1, .2):
            cyl(.24, 1.5, m='gloss#3f8fd0', b=.1, seg=26); [torus(.245, .02, (0, 0, z), 'gunmetal', seg=28, seg2=6) for z in (.3, 1.15)]; cyl(.06, .12, (0, 0, 1.5), 'steel'); text('O2', .2, (0, -.245, .62), 'white')
    tube([(.35, .1, 1.8), (.35, .1, 2.0), (-.2, .1, 2.0), (-.6, .1, 1.98), (-.6, .1, 1.68)], .05, 'steel', 10); tube([(.9, .1, 1.8), (.9, .1, 1.92), (.5, .1, 2.0), (.35, .1, 2.0)], .05, 'steel', 10)
    with node('fan', -.6, -.57, .62):
        torus(.26, .03, m='gunmetal', axis='y', seg=30, seg2=7); cyl(.24, .01, (0, .02, 0), 'black', axis='y')
        for i in ring(5, .13, 0, 'y'):
            box(.2, .02, .09, m='steel', rot=(28, 0, 0), c=True, b=.005)
        cyl(.05, .05, m=OR, axis='y')
    torus(.09, .015, (.35, -.2, .42), 'gloss#d8302a', axis='y'); rod((.35, -.2, .42), (.35, 0, .42), .02, 'steel')


@asset('scifi', 'comms-tower-dish', SB, 'antenna radar satellite colony')
def _():
    T = lambda z: .9-.55*z/5
    for x in sides():
        for y in sides():
            rod((x*.9, y*.9, 0), (x*.35, y*.35, 5), .05, 'steel'); cyl(.18, .12, (x*.9, y*.9, 0), 'concrete')
    for i in range(5):
        a, b = T(i), T(i+1)
        for k in range(4):
            with at(rot=(0, 0, k*90)):
                rod((-a, -a, i), (b, -b, i+1), .022, 'steel', seg=6); rod((a, -a, i), (-b, -b, i+1), .022, 'steel', seg=6); rod((-b, -b, i+1), (b, -b, i+1), .025, 'steel', seg=6)
    box(1.0, 1.0, .1, (0, 0, 5), 'gunmetal')
    with node('dish', 0, 0, 5.45, (-25, 0, 0)):
        lathe([(0, .0), (.5, .08), (1.0, .32), (1.2, .5), (1.18, .52), (.98, .36), (.5, .13), (0, .06)], (0, -.25, 0), WP, 36, (90, 0, 0)); [rod((.85*math.cos(a), -.5, .85*math.sin(a)), (0, -1.15, 0), .02, 'steel', seg=6) for a in (.5, 2.6, 4.7)]; cyl(.07, .16, (0, -1.15, 0), OR, axis='y'); box(.3, .4, .3, (0, .0, -.15), 'gunmetal', b=.03)
    rod((.3, .3, 5), (.3, .3, 7.4), .03, 'white', .012); ball(.06, (.3, .3, 7.42), 'glow#ff4030*1.8'); box(.5, .15, .7, (-.7, 0, 3.4), WP, (0, -8, 90)) ; box(.8, .5, 1.0, (0, .0, 0), WP, b=.04); box(.3, .02, .2, (0, -.26, .6), 'glow#7fe0ff*1.2')


@asset('scifi', 'cargo-container-space', SB+' '+SCI, 'crate storage shipping')
def _():
    c = OR
    box(2.4, 1.6, 1.5, (0, 0, .12), c, b=.14)
    for x in sides():
        for y in sides():
            box(.3, .3, 1.74, (x*1.1, y*.7, 0), 'gunmetal', b=.06)
        [box(.14, .04, 1.3, (x*.35, y*.81, .22), 'gunmetal', b=.012) for y in sides()]
        box(.04, .6, .6, (x*1.2, 0, .55), 'gunmetal', b=.012); box(.05, .35, .1, (x*1.22, 0, .85), 'steel')
    box(.5, .03, .3, (0, -.81, .75), 'gloss#12202a'); box(.34, .034, .05, (0, -.815, .95), 'glow#5aff8a*1.4', b=0); text('C7', .22, (0, -.812, .32), 'white'); box(1.9, 1.1, .08, (0, 0, 1.6), 'gunmetal', b=.03); [box(.6, .8, .04, (s*.45, 0, 1.67), c, b=.012) for s in sides()]


@asset('scifi', 'landing-pad-round', SB+' '+SCI, 'spaceport helipad platform')
def _():
    extr(circ(4, 8, start=math.radians(22.5)), .3, m='gunmetal', plane='xy', b=.06); extr(circ(3.7, 8, start=math.radians(22.5)), .06, (0, 0, .29), 'concrete#8a9096', 'xy', b=.02); torus(2.6, .03, (0, 0, .345), 'paint#f0c020', seg=60, seg2=6)
    extr(circ(2.2, 40), .02, (0, 0, .345), 'paint#d8dcde', 'xy', b=0, holes=[circ(1.95, 40)])
    for s in sides():
        box(.28, 1.8, .015, (s*.55, 0, .35), 'paint#d8dcde', b=0)
    box(.83, .28, .015, (0, 0, .35), 'paint#d8dcde', b=0)
    for i in ring(8, 3.45, 22.5):
        cyl(.14, .1, (0, 0, .33), 'black'); lathe([(0, .1), (.08, .06), (.1, 0)], (0, 0, .43), 'glow#5fd8ff*1.6', 14)
    for i in ring(4, 3.9, 0):
        box(.7, .5, .5, (0, 0, -.1), OR, b=.05)
    box(1.4, 1.6, .06, (0, -4.3, .1), 'gunmetal', (14, 0, 0)); box(.7, .5, 1.1, (3.1, 2.6, .3), WP, (0, 0, 45), b=.05); box(.4, .02, .3, (2.92, 2.42, 1.0), 'glow#7fe0ff*1.3', (0, 0, -45))


@asset('scifi', 'mining-drill-rig', SB, 'extractor resource colony machine')
def _():
    for i in ring(4, 1.3, 45):
        box(.5, .5, .15, m='gunmetal', b=.03); beam((0, 0, .1), (-.75, 0, 2.3), .16, .16, OR)
    box(1.5, 1.5, .4, (0, 0, 2.1), WP, b=.06); box(1.1, 1.1, .7, (0, 0, 2.5), 'gunmetal', b=.06); cyl(.3, 1.2, (0, 0, 3.2), 'steel'); torus(.32, .04, (0, 0, 4.3), OR, seg=26, seg2=7)
    with node('drill', 0, 0, 1.2):
        cyl(.18, 1.0, m='steel'); lathe([(0, 0), (.42, 0), (.45, -.1), (.05, -1.0), (0, -1.05)], m='darksteel', seg=24)
        q = [(np.interp(t, [0, 1], [.47, .07])*math.cos(t*22), np.interp(t, [0, 1], [.47, .07])*math.sin(t*22), -.08-.9*t) for t in np.linspace(0, 1, 70)]
        tube(q, .035, 'steel', 6, 0); torus(.3, .06, (0, 0, .3), 'gunmetal', seg=24, seg2=8)
    for s in sides():
        rod((s*.55, 0, 2.2), (s*.28, 0, 1.5), .06, 'chrome'); box(.05, .6, .3, (s*.76, 0, 2.15), 'glow#ffb02a*1.2', b=.01)
    for i in range(12):
        a, r = i*2.4, rand(.45, .95)
        rock(rand(.2, .45), rand(.2, .4), rand(.15, .3), (r*math.cos(a), r*math.sin(a), .05), 'stone#8a5a42', sub=1)
    tube([(.5, .5, 2.9), (1.1, 1.1, 2.6), (1.6, 1.6, 1.2), (2.0, 2.0, .1)], .09, 'rubber', 10)


@asset('scifi', 'force-field-gate', SB+' '+SCI, 'energy barrier door shield')
def _():
    for s in sides():
        extr([(-.45, 0), (.45, 0), (.3, .5), (.22, 2.8), (-.12, 3.1), (-.3, 2.9)][::1], .7, (s*1.6, 0, 0), 'gunmetal', b=.05, rot=(0, 0, 0 if s > 0 else 180)); box(.12, .3, 2.2, (s*1.32, 0, .5), 'glow#4fb8ff*1.6', b=.03); box(.2, .74, .3, (s*1.68, 0, 1.2), OR, b=.03)
        for z in (.4, 2.7):
            torus(.13, .03, (s*1.3, 0, z), 'chrome', axis='x', seg=22, seg2=7)
    box(2.6, .3, .08, m='gunmetal')
    sheet(lambda u, v: ((u-.5)*2.55, .02*math.sin(u*20), .1+2.7*v), 26, 1, 'gem#7fd0ff', .012)
    for j in range(7):
        for i in range(8):
            x, z = -1.1+i*.31+(j % 2)*.155, .35+j*.36
            if abs(x) < 1.18:
                extr(circ(.15, 6), .02, (x, 0, z), 'glow#9fe4ff*.9', b=0, holes=[circ(.13, 6)], rot=(0, 30, 0))


@asset('scifi', 'power-generator-fusion', SB, 'reactor energy colony')
def _():
    extr(circ(1.6, 6), .25, m='gunmetal', plane='xy', b=.05); cyl(1.0, .3, (0, 0, .24), WP, b=.05, seg=36)
    torus(.95, .26, (0, 0, 1.1), WP, seg=44, seg2=16)
    for i in ring(8, .95):
        torus(.29, .05, (0, 0, 1.1), OR, axis='y', seg=22, seg2=8)
    ball(.42, (0, 0, 1.1), 'glow#9fe0ff*1.9', seg=26, rows=16)
    for i in ring(3, 0, 30, 'z'):
        torus(.54, .025, (0, 0, 1.1), 'chrome', rot=(60, 0, 0), seg=36, seg2=7)
    lathe([(.5, 0), (.4, .25), (.2, .4), (0, .42)], (0, 0, .5), 'gunmetal', 28); lathe([(0, 0), (.2, .02), (.4, .15), (.5, .4), (.5, .5), (0, .5)], (0, 0, 1.55), 'gunmetal', 28); cyl(.52, .2, (0, 0, 2.0), WP, b=.04, seg=30)
    for i in ring(3, 1.3, 90):
        beam((0, 0, .2), (-.1, 0, .95), .2, .2, 'gunmetal'); box(.3, .4, .45, (.1, 0, .2), WP, b=.04); box(.02, .2, .1, (.26, 0, .45), 'glow#5aff8a*1.4', b=0)
    for i in ring(3, .5, 30):
        tube([(0, 0, 2.1), (.45, 0, 2.2), (.85, 0, 1.8), (.95, 0, .3)], .06, 'rubber', 9)


# ---- office
OF = 'job-simulator life-sim tycoon escape-room-and-hidden-object'


@asset('home', 'office-chair-swivel', OF, 'desk seat furniture')
def _():
    for i in ring(5, 0, 90):
        beam((.03, 0, .12), (.31, 0, .075), .05, .035, 'black'); torus(.022, .013, (.31, 0, .034), 'black', axis='y', seg=16, seg2=7); rod((.31, 0, .035), (.31, 0, .08), .01, 'steel')
    cyl(.028, .28, (0, 0, .1), 'chrome'); cyl(.045, .16, (0, 0, .12), 'black')
    with node('seat', 0, 0, .42):
        box(.3, .25, .04, m='black'); box(.5, .48, .09, (0, 0, .04), 'cloth#2f3a48', b=.04); tube([(0, .2, .03), (0, .3, .08), (0, .3, .35)], .025, 'black', 9, flat=1.6)
        sheet(lambda u, v: ((u-.5)*(.46-.08*v), .25+.045*math.sin(v*3)-.05*(2*u-1)**2*1.0+.06*v, .2+.6*v), 14, 12, 'cloth#2f3a48', .05)
        for s in sides():
            tube([(s*.2, 0, .03), (s*.3, 0, .05), (s*.31, .02, .24)], .016, 'black', 8); box(.07, .27, .03, (s*.31, -.02, .24), 'rubber', b=.013)


@asset('home', 'filing-cabinet-steel', OF, 'drawer storage documents')
def _():
    m = 'paint#7a8680'
    box(.46, .6, 1.3, m=m, b=.008)
    for i in range(4):
        with node(f'drawer_{i+1}', 0, -.3-(.3 if i == 2 else 0), .03+i*.315):
            box(.42, .02, .295, m=m, b=.006); box(.12, .025, .02, (0, -.02, .19), 'chrome', b=.006); box(.08, .006, .035, (0, -.012, .235), 'white', b=.001); cyl(.009, .008, (.17, -.012, .25), 'chrome', axis='y')
            if i == 2:
                for s in sides():
                    box(.008, .3, .2, (s*.195, .155, .02), m)
                box(.38, .3, .01, (0, .155, .02), m)
                for k in range(9):
                    box(.36, .004, .22+.01*(k % 3), (0, .03+k*.03, .03), 'paper'+pick('#d8b870', '#c8a860', '#e0c888')); box(.07, .005, .02, (-.12+.06*(k % 5), .03+k*.03, .255), 'paper#f4f0e4')


@asset('home', 'photocopier-machine', OF, 'printer office copy')
def _():
    w, d = 'plastic#e4e4e0', 'plastic#4a5058'
    box(.62, .62, .85, m=w, b=.02)
    for i in range(3):
        box(.54, .02, .17, (0, -.31, .07+i*.2), 'plastic#d4d4d0', b=.008); box(.16, .02, .025, (0, -.325, .19+i*.2), d)
    box(.5, .02, .12, (0, -.302, .69), 'black'); box(.36, .26, .01, (0, -.36, .7), 'paper'); box(.66, .64, .12, (0, 0, .85), d, b=.02); box(.5, .4, .008, (-.02, .05, .966), 'gloss#1c2a30')
    with node('lid', 0, .3, .98, (-34, 0, 0)):
        box(.6, .56, .06, (0, -.28, 0), w, b=.02); box(.5, .46, .006, (0, -.28, -.005), 'white')
    with at(.12, -.33, .93, (-28, 0, 0)):
        box(.36, .14, .03, m=d, b=.008); box(.13, .09, .006, (-.08, 0, .028), 'glow#8fc8f0*.9', b=.001); [box(.018, .018, .006, (.04+i*.028, -.03+j*.028, .028), w, b=.002) for i in range(4) for j in range(3)]; cyl(.014, .008, (.155, .04, .028), 'glow#4ae06a')


@asset('home', 'water-cooler-office', OF, 'dispenser bottle')
def _():
    w = 'plastic#e8eaea'
    box(.32, .32, 1.0, m=w, b=.025); box(.24, .02, .22, (0, -.155, .62), 'plastic#5a626a', b=.01); box(.2, .09, .02, (0, -.19, .62), 'chrome')
    for s, c in zip(sides(), ('#d8402a', '#3f8fd0')):
        rod((s*.05, -.16, .8), (s*.05, -.2, .8), .014, w); box(.028, .05, .015, (s*.05, -.205, .81), 'gloss'+c, b=.005)
    lathe([(0, 0), (.05, 0), (.05, .05), (.13, .1), (.135, .15), (.128, .2), (.135, .25), (.135, .38), (.12, .41), (0, .41)], (0, 0, .99), 'gem#a8d8f0', 32); torus(.07, .015, (0, 0, 1.0), w)
    for i in range(6):
        ball(rand(.008, .016), (rand(-.08, .08), rand(-.08, .08), rand(1.2, 1.38)), 'white', seg=8, rows=6)
    cyl(.036, .3, (.2, -.05, .55), 'white', r2=.04); box(.05, .1, .04, (.17, -.05, .6), w)


@asset('home', 'whiteboard-wheeled', OF, 'presentation meeting classroom')
def _():
    for s in sides():
        rod((s*.95, 0, .1), (s*.95, 0, 1.95), .02, 'chrome'); beam((s*.95, -.28, .09), (s*.95, .28, .09), .04, .04, 'chrome'); [torus(.03, .014, (s*.95, y*.26, .042), 'black', axis='x', seg=16, seg2=7) for y in sides()]
    box(1.8, .03, 1.1, (0, 0, .8), 'gloss#f8f8f8'); [beam((-.92, 0, z), (.92, 0, z), .035, .045, 'chrome') for z in (.79, 1.91)]; box(.8, .08, .015, (0, -.05, .77), 'chrome')
    Y = -.018
    tube([(-.75, Y, 1.0), (-.75, Y, 1.75)], .006, 'gloss#22262c', 6, 0); tube([(-.76, Y, 1.0), (-.05, Y, 1.0)], .006, 'gloss#22262c', 6, 0); tube([(-.74, Y, 1.05), (-.55, Y, 1.2), (-.4, Y, 1.15), (-.25, Y, 1.45), (-.1, Y, 1.65)], .008, 'gloss#d0302a', 6, 3)
    for i, h in enumerate((.15, .28, .22, .4)):
        box(.09, .006, h, (.15+i*.13, Y, 1.0), 'gloss'+('#3f8fd0', '#4ab05a', '#f0b030', '#d0402a')[i], b=.001)
    text('PLAN', .1, (.35, Y, 1.62), 'gloss#22262c', t=.005)
    for i, c in enumerate(('#d0302a', '#2a5ac0', '#2a8a4a')):
        cyl(.009, .12, (-.25+i*.15, -.06, .795), 'gloss'+c, axis='x')
    box(.12, .05, .03, (.25, -.055, .785), 'cloth#3a3f48')


@asset('home', 'cubicle-desk-workstation', OF, 'computer partition office')
def _():
    p, f = 'cloth#7a8a98', 'chrome'
    box(1.8, .06, 1.3, (0, .75, 0), p, b=.01); box(.06, 1.5, 1.3, (-.93, 0, 0), p, b=.01); box(1.88, .08, .04, (0, .75, 1.3), f); box(.08, 1.54, .04, (-.93, 0, 1.3), f)
    box(1.76, .65, .035, (0, .4, .72), 'wood#c8a878', b=.008); box(.55, .8, .035, (-.62, -.32, .72), 'wood#c8a878', b=.008); box(.4, .5, .68, (.65, .42, 0), 'paint#9aa0a4', b=.008); [box(.36, .012, .19, (.65, .165, .05+i*.21), 'paint#aab0b4') for i in range(3)]; [box(.12, .014, .015, (.65, .155, .17+i*.21), 'chrome') for i in range(3)]; cyl(.025, .72, (-.6, -.65, 0), f)
    box(.6, .03, .36, (-.05, .55, .9), 'black', b=.008); box(.56, .006, .32, (-.05, .533, .92), 'glow#a8d0f0*.7', b=0); rod((-.05, .57, .76), (-.05, .57, .95), .02, 'black'); box(.22, .16, .012, (-.05, .57, .755), 'black'); box(.42, .14, .02, (-.05, .25, .755), 'plastic#d4d4d0', b=.005); [box(.026, .024, .008, (-.23+i*.03, .21+j*.03, .772), 'white', b=.002) for i in range(13) for j in range(4)]; ball(.03, (.25, .25, .76), 'plastic#d4d4d0', s=(.8, 1.2, .5))
    for i in range(7):
        box(.1, .003, .09, (-.7+rand(0, 1.3), .717, .95+rand(0, .22)), 'paper'+pick('#f4e060', '#f0a0b8', '#a0e0a8', '#ffffff'), (0, rand(-8, 8), 0), b=0)
    for i in range(4):
        box(.21, .29, .012, (-.66, -.3, .757+i*.0125), 'paper', (0, 0, rand(-10, 10)), b=0)
    cup(.035, .09, .004, (.4, .5, .755), 'ceramic#3f7fc0')


@asset('home', 'briefcase-leather-open', OF+' stealth-action', 'money documents spy')
def _():
    l = 'plastic#4a2c1c'
    box(.46, .33, .008, (0, 0, 0), l); [box(.46, .012, .08, (0, s*.16, 0), l, b=.004) for s in sides()]; [box(.012, .33, .08, (s*.224, 0, 0), l, b=.004) for s in sides()]
    box(.43, .3, .004, (0, 0, .008), 'cloth#b89a68')
    with node('lid', 0, .165, .082, (-108, 0, 0)):
        box(.46, .33, .008, (0, -.165, .05), l); [box(.46, .012, .055, (0, -.165+s*.159, 0), l, b=.004) for s in sides()]; [box(.012, .33, .055, (s*.224, -.165, 0), l, b=.004) for s in sides()]; box(.43, .3, .004, (0, -.165, .046), 'cloth#b89a68'); box(.38, .12, .006, (0, -.23, .04), 'cloth#a08050')
    for i in range(4):
        for j in range(2):
            for k in range(3):
                box(.092, .13, .014, (-.155+i*.103, -.07+j*.14, .013+k*.0145), 'paper#7ab07a', (0, 0, rand(-2, 2)), b=.001)
            box(.024, .134, .0445, (-.155+i*.103, -.07+j*.14, .0125), 'paper#f4ecd0', b=.001)
    tube([(-.06, -.166, .05), (-.055, -.205, .05), (.055, -.205, .05), (.06, -.166, .05)], .009, l, 9, 3); [box(.035, .012, .03, (s*.15, -.168, .05), 'gold', b=.003) for s in sides()]


@asset('home', 'desk-stationery-set', OF, 'pencils stapler scissors tape')
def _():
    box(.4, .28, .006, m='rubber#2f5a4a'); pipe(.04, .036, .1, (-.12, .06, .006), 'chrome', 26); cyl(.036, .003, (-.12, .06, .006), 'black')
    for i, c in enumerate(('#f0b820', '#d8402a', '#3f7fc0', '#4a9a4a', '#22262c')):
        a = i*1.25
        p, q = np.array([-.12+.018*math.cos(a), .06+.018*math.sin(a), .012]), np.array([-.12+.034*math.cos(a), .06+.034*math.sin(a), .19])
        rod(tuple(p), tuple(q), .0042, 'gloss'+c, seg=6); d = (q-p)/np.linalg.norm(q-p); rod(tuple(q), tuple(q+d*.014), .0042, 'pine', .0008, 6)
    with at(.08, .05, .006, (0, 0, 20)):
        box(.035, .15, .012, m='black', b=.004); box(.03, .15, .018, (0, 0, .022), 'gloss#d8402a', (-7, 0, 0), b=.007); box(.026, .02, .03, (0, .065, .006), 'black')
    with at(-.05, -.07, .012, (0, 0, 60)):
        for s in sides():
            extr([(-.006, 0), (.006, 0), (.001, .1), (-.004, .1)], .0025, (s*.002, 0, s*.0014), 'steel', 'xy', b=0, rot=(0, 0, s*9)); torus(.017, .005, (s*.018, -.03, 0), 'gloss#3f7fc0', seg=20, seg2=7); rod((s*.008, -.015, 0), (0, .005, 0), .005, 'gloss#3f7fc0')
    with at(.12, -.07, .034):
        cyl(.025, .02, m='gem#e8d8a0', axis='x', seg=26); cyl(.014, .022, m='plastic#d4d4d0', axis='x'); box(.035, .1, .025, (0, -.01, -.028), 'black', b=.006)
    for i in range(8):
        with at(.0+rand(-.03, .04), .09+rand(-.02, .02), .0075, (0, 0, rand(0, 360))):
            tube([(0, 0, 0), (.014, 0, 0), (.014, .005, 0), (-.002, .005, 0), (-.002, -.002, 0), (.011, -.002, 0)], .0006, 'chrome', 4, 0)
    box(.05, .05, .02, (.15, .09, .006), 'paper#f4e060', (0, 0, 12), b=.001)


@asset('home', 'safe-vault-combination', OF+' stealth-action', 'money bank heist')
def _():
    m = 'metal#3a4448'
    box(.7, .1, .9, (0, .25, .05), m); [box(.08, .5, .9, (s*.31, 0, .05), m, b=.01) for s in sides()]; [box(.7, .5, .08, (0, 0, z), m, b=.01) for z in (.05, .87)]; [cyl(.04, .05, (x*.28, y*.2, 0), 'black') for x in sides() for y in sides()]
    box(.55, .36, .015, (0, 0, .5), 'steel')
    with node('door', -.35, -.26, .06, (0, 0, -72)):
        box(.69, .09, .88, (.35, -.03, 0), m, b=.015); box(.5, .05, .7, (.35, .04, .09), 'steel', b=.01); box(.58, .012, .76, (.35, -.08, .06), 'metal#485458', b=.004); cyl(.07, .035, (.35, -.1, .56), 'chrome', axis='y', seg=36); cyl(.045, .05, (.35, -.115, .56), 'black', axis='y', seg=28)
        for a in (90, 210, 330):
            q = math.radians(a)
            rod((.35, -.12, .33), (.35+.11*math.cos(q), -.12, .33+.11*math.sin(q)), .01, 'chrome'); ball(.017, (.35+.11*math.cos(q), -.12, .33+.11*math.sin(q)), 'chrome')
        cyl(.025, .08, (.35, -.1, .33), 'chrome', axis='y'); [cyl(.02, .12, (.62, .04, z), 'chrome', axis='x') for z in (.2, .44, .68)]
    for i in range(4):
        for j in range(3):
            box(.14, .065, .035, (-.17+j*.15-(.0), .02, .515+i*.036), 'gold', b=.005, taper=.85) if i < 3-j % 2 else None
    for j in range(3):
        for k in range(4):
            box(.11, .05, .012, (-.16+j*.16, 0, .13+k*.0125), 'paper#7ab07a', (0, 0, rand(-4, 4)), b=.001)


@asset('home', 'plant-office-ficus', OF+' walking-sim', 'potted tree indoor')
def _():
    lathe([(0, 0), (.15, 0), (.2, .35), (.19, .36), (.18, .3), (0, .3)], m='gloss#f0f0ec', seg=30); cyl(.18, .02, (0, 0, .29), 'soil')
    T = branches(1.3, .025, 2, 9, m='bark#8a7a5a', at_=(0, 0, .3), spread=42, start=.45)
    foliage(T, .26, 12, .13, .06, 'leaf', tint=('#2f6a34', '#6aa84a'))


# ---- frozen and dry places
FZ, DS = WILD+' metroidvania', WILD+' rally-and-off-road'


@asset('nature', 'iceberg-floating', FZ, 'arctic ice ocean')
def _():
    hull([(3.2*math.cos(a)*k, 2.4*math.sin(a)*k, z) for a in np.arange(9)*TAU/9 for k, z in ((.8, -.8), (1.0, 0))]+[(-.8, .2, 3.0), (-1.1, -.3, 2.7), (.3, .4, 2.0), (1.3, -.2, 1.2), (2.2, .4, .7)], 'gem#b8e4f4')
    for x, y, z, w, d, h in ((-.9, 0, 2.55, 1.1, .9, .7), (.5, .1, 1.45, 1.6, 1.3, .6), (1.9, .2, .6, 1.4, 1.3, .4)):
        blob(1, (x, y, z), 'snow', (w*.55, d*.6, h*.5), n=.1, sub=3)
    rock(1.2, .9, .6, (2.8, -1.8, -.105), 'gem#c8ecf8', sub=1); rock(.8, .7, .5, (-2.9, -1.9, -.1), 'gem#c8ecf8', sub=1)
    extr(circ(4.4, 36, ry=3.4), .05, (0, 0, -.12), 'liquid#3f8fb8', 'xy', b=0)


@asset('nature', 'igloo-snow-block', FZ+' colony-sim', 'arctic shelter house ice')
def _():
    lathe([(0, 0), (2.3, 0), (2.0, .08), (0, .1)], m='snow', seg=30)
    R = 1.5
    for j in range(6):
        e = j*.245
        e2 = e+.225
        n = max(6, int(17*math.cos(e+.1)))
        for i in range(n):
            a = (i+(j % 2)*.5)*TAU/n
            if j < 3 and abs(((a+math.pi/2+math.pi) % TAU)-math.pi) < .4:
                continue
            da = TAU/n*.48
            hull([(r*math.cos(q)*math.cos(f), r*math.sin(q)*math.cos(f), .06+r*math.sin(f)*1.05) for r in (R-.2, R) for q in (a-da, a+da) for f in (e, e2)], 'snow')
    ball(.38, (0, 0, .06+1.48), 'snow', s=(1, 1, .3)); ball(1.33, (0, 0, .06), 'gem#8fc0dc', s=(1, 1, 1.05), seg=26, rows=10, lo=0)
    for j in range(3):
        y = -1.45-j*.32
        for i in range(7):
            a0, a1 = math.pi*i/7+.02, math.pi*(i+1)/7-.02
            hull([(r*math.cos(q), y+s*.15, .08+r*math.sin(q)*1.15) for r in (.5, .72) for q in (a0, a1) for s in sides()], 'snow')
    extr(np.vstack([[(-.48, .0), (.48, 0)], [(.48*math.cos(t), .55*math.sin(t)) for t in np.linspace(0.05, math.pi-.05, 10)]]), .05, (0, -1.4, .09), 'black')


@asset('nature', 'snowman-classic', FZ+' party-minigames', 'winter carrot scarf')
def _():
    for r, z in ((.42, .36), (.3, .92), (.21, 1.34)):
        blob(r, (0, 0, z), 'snow', n=.03, sub=3)
    rod((0, -.18, 1.35), (.02, -.42, 1.33), .03, 'gloss#f0801f', .004, 12); eyes(.075, -.195, 1.42, .022, 'black')
    for i in range(5):
        a = -.55+i*.275
        ball(.013, (.1*math.sin(a), -.205+.01*abs(a), 1.27-.03*math.cos(a)), 'black', seg=8, rows=6)
    for i in range(3):
        ball(.022, (0, -.31+.02*abs(i-1)-.0, .82+i*.11), 'black', seg=10, rows=7)
    torus(.19, .045, (0, 0, 1.16), 'cloth#c8302a', seg=28, seg2=9); sheet(lambda u, v: (.1+(u-.5)*.1, -.22-.1*v*(1-v)-.05, 1.14-.34*v), 2, 6, 'cloth#c8302a', .02)
    for s in sides():
        tube([(s*.24, 0, .98), (s*.5, -.05, 1.12), (s*.72, -.05, 1.3)], [.018, .014, .008], 'bark', 7); rod((s*.6, -.05, 1.2), (s*.74, -.05, 1.16), .008, 'bark', .004, 6)
    lathe([(0, 0), (.24, 0), (.24, .02), (.15, .03), (.155, .2), (0, .21)], (0, .02, 1.5), 'cloth#22252c', 28, (4, 0, 0)); lathe([(.153, .04), (.158, .04), (.157, .08), (.152, .08)], (0, .02, 1.5), 'cloth#c8302a', 28, (4, 0, 0)); lathe([(0, 0), (.6, 0), (.45, .07), (0, .09)], m='snow', seg=26)


@asset('nature', 'pine-tree-snowy', FZ, 'winter fir evergreen')
def _():
    rod((0, 0, 0), (0, 0, 4.2), .15, 'bark', .03)
    for j in range(7):
        t = j/6
        z, R = .75+3.2*t, 1.35*(1-t)+.22
        n = 13-j
        for i in range(n):
            a = i*TAU/n+j*.3
            d = np.array([math.cos(a), math.sin(a), 0])
            q = [d*.05+[0, 0, z+.35], d*R*.6+[0, 0, z+.18], d*R+[0, 0, z-.08]]
            sheet(lambda u, v: tuple(np.array(q[0])*(1-u)**2+2*np.array(q[1])*u*(1-u)+np.array(q[2])*u*u+np.array([-d[1], d[0], 0])*(v-.5)*(.18+.5*u*(1.15-u))*R*1.2+np.array([0, 0, -.12*abs(2*v-1)*R*.6])), 4, 2, 'leaf#2f5a3a', 0)
            p = np.array(q[0])*.2+np.array(q[1])*.55+np.array(q[2])*.25
            blob(.2*R+.05, tuple(p+[0, 0, .045]), 'snow', (1.1, .8, .32), rot=(0, 18, math.degrees(a)), n=.1, sub=1)
    ball(.12, (0, 0, 4.2), 'snow', s=(1, 1, 1.4)); lathe([(0, 0), (.9, 0), (.6, .1), (0, .16)], m='snow', seg=22)


@asset('nature', 'frozen-pond-reeds', FZ, 'winter ice lake')
def _():
    o = spline([(1.8*math.cos(a)*(1+.15*math.sin(a*3)), 1.4*math.sin(a)*(1+.12*math.cos(a*2+1)), 0) for a in np.arange(9)*TAU/9], 5, True)[:, :2]
    extr(o*1.28, .12, m='snow', plane='xy', b=.05); extr(o, .02, (0, 0, .105), 'gem#a8d8ec', 'xy', b=.004)
    for k in range(5):
        a = k*1.3
        p = np.array([.25, .1])
        q = [(*p, .127)]
        for i in range(5):
            p = p+np.array([math.cos(a), math.sin(a)])*.24
            a += rand(-.6, .6)
            q.append((*p, .127))
        tube(q, .008, 'white', 4, 0)
    for i in range(26):
        a = 2.2+rand(-.6, .6)
        x, y, h = 1.75*math.cos(a)+rand(-.25, .25), 1.45*math.sin(a)+rand(-.2, .2), rand(.5, 1.0)
        rod((x, y, .1), (x+rand(-.08, .08), y, h), .009, 'straw#a89058', .005, 5); lathe([(0, 0), (.02, .02), (.02, .13), (0, .15)], (x+.0, y, h-.05), 'fur#6a4a2a', 7) if i % 2 else None
    for i in range(13):
        a = i*TAU/13
        if i % 3:
            blob(.24, (2.05*math.cos(a), 1.62*math.sin(a), .12), pick('snow', 'stone#8a9098'), (1.2, 1, .6), n=.12, sub=2)


@asset('nature', 'cactus-barrel-cluster', DS, 'desert plant succulent')
def _():
    lathe([(0, 0), (.75, 0), (.6, .06), (0, .1)], m='sand', seg=24)
    for x, y, r in ((0, .05, .28), (.38, -.12, .19), (-.34, -.14, .16), (.1, -.38, .12)):
        with at(x, y, .05):
            n = 14
            lathe([(0, 0), (r*.75, .02), (r, r*.7), (r*.85, r*1.35), (r*.4, r*1.7), (0, r*1.65)], m='leaf#5a8a4a', seg=n*4, sm=2, flute=(n, .1))
            for i in range(n):
                a = i*TAU/n
                for t in range(5):
                    e = .15+t*.3
                    p = np.array([r*1.0*math.cos(a)*math.cos(e*.8), r*1.0*math.sin(a)*math.cos(e*.8), r*.75+r*.95*math.sin(e*.8)])
                    d = np.array([math.cos(a), math.sin(a), .5])
                    [rod(tuple(p), tuple(p+(d+[w*-math.sin(a), w*math.cos(a), 0])*.055), .003, 'bone#f0d8a0', .001, 4) for w in (-.7, .7)]
            for i in ring(7, r*.12):
                leaf(r*.28, r*.16, (0, 0, r*1.66), 'leaf#f0b030' if x else 'leaf#e8508a', (0, -55, 0), t=.002)


@asset('nature', 'prickly-pear-cactus', DS, 'desert plant opuntia fruit')
def _():
    def pad(p, a, tilt, s, dep):
        with at(*p, rot=(0, 0, a)):
            with at(rot=(0, tilt, 0)):
                ball(s, (0, 0, s*.95), 'leaf#6a9a55', s=(.72, .17, 1), seg=20, rows=14)
                for i in range(16):
                    b, r = i*2.4, s*math.sqrt(i/16)*.85
                    x, z = .7*r*math.cos(b), s*.95+r*math.sin(b)
                    yy = s*.17*math.sqrt(max(0, 1-(r/s)**2))
                    [rod((x, q*yy, z), (x+.01, q*(yy+.028), z+.008), .002, 'bone#f0e0b0', .001, 4) for q in sides()]
                if dep == 0 or rand() < .5:
                    for k in range(3):
                        b = (k-1)*.45
                        ball(.026, (.72*s*math.sin(b), 0, s*.95+s*math.cos(b)+.015), 'gloss#c8305a', s=(.8, .8, 1.3), seg=10, rows=7)
        return
    A = [((0, 0, 0), 20, 0, .24)]
    for p, a, t, s in A:
        pad(p, a, t, s, 1)
    for p, a, t, s, d in (((.1, .04, .38), 20, 38, .19, 1), ((-.1, -.04, .38), 20, -34, .2, 1), ((0, 0, .42), 100, 6, .18, 1), ((.3, .1, .62), 10, 20, .15, 0), ((-.3, -.1, .64), 40, -16, .16, 0), ((.02, .0, .72), 30, -10, .15, 0), ((-.16, -.05, .7), 80, 10, .13, 0), ((.25, .1, .56), 60, 70, .13, 0)):
        pad(p, a, t, s, d)
    lathe([(0, 0), (.4, 0), (.3, .05), (0, .08)], m='sand', seg=20)


@asset('nature', 'cattle-skull-desert', DS+' survival-horror', 'bone western cow')
def _():
    lathe([(0, 0), (.6, 0), (.45, .05), (0, .07)], m='sand', seg=22)
    c = '#ffffff'
    with at(0, 0, .12, (-22, 0, 14)):
        sdf([((0, .12, .1), None, (.12, .1, .08), 0, c), ((0, .05, .1), (0, -.28, .03), .085, .05, c), ((-.1, .15, .13), (.1, .15, .13), .045, .045, c), ((0, -.28, .02), None, (.055, .06, .035), 0, c)], .03, 54, 'bone', cuts=[((s*.105, .06, .115), None, (.036, .04, .035), 0, c) for s in sides()]+[((s*.025, -.31, .035), None, (.014, .05, .016), 0, c) for s in sides()])
        for s in sides():
            tube([(s*.12, .15, .14), (s*.26, .14, .15), (s*.36, .08, .22), (s*.38, .02, .34)], [.034, .028, .018, .003], 'bone#8a7a60', 12)
            for i in range(4):
                box(.012, .022, .02, (s*.045, -.12-i*.028, -.005+.004*i), 'bone', b=.003)
    for i in range(5):
        rock(rand(.05, .12), rand(.05, .1), .06, (rand(-.45, .45), rand(-.4, .3), .03), 'stone#a8835a', sub=1)
    tuft(12, .22, .012, .05, 'straw', at_=(-.35, .2, .04), tint=('#a89050', '#d8c890'))


@asset('nature', 'oasis-palm-pool', DS+' city-builder', 'desert water palm')
def _():
    o = spline([(2.0*math.cos(a)*(1+.12*math.sin(a*3)), 1.4*math.sin(a), 0) for a in np.arange(9)*TAU/9], 5, True)[:, :2]
    lathe([(0, 0), (3.6, 0), (3.2, .18), (2.6, .25), (0, .22)], m='sand', seg=36); extr(o, .03, (0, -.2, .235), 'liquid#3fb0c0', 'xy', b=0)
    for i in range(20):
        a = i*TAU/20
        if i % 4:
            rock(rand(.2, .4), rand(.2, .35), rand(.12, .22), (2.12*math.cos(a), 1.5*math.sin(a)-.2, .22), 'stone#c0a078', sub=1)
        else:
            tuft(18, .55, .03, .2, at_=(2.15*math.cos(a), 1.55*math.sin(a)-.2, .2))
    for x, y, h, l in ((-2.2, .9, 3.6, .5), (2.0, 1.2, 3.0, -.4), (-1.4, 1.6, 2.4, .1)):
        q = spline([(x, y, .15), (x+l*.4, y, h*.5), (x+l*1.4, y-.1, h)], 6)
        tube(q, list(np.linspace(.15, .09, len(q))), 'bark#8a6a48', 10, 0)
        for p in q[1:-1:1]:
            torus(.135, .018, tuple(p), 'bark#6a4c34', seg=12, seg2=5)
        t = np.array(q[-1])
        for i in range(10):
            a = i*TAU/10
            d = np.array([math.cos(a), math.sin(a), 0])
            plume([t, t+d*.6+[0, 0, .4], t+d*1.2+[0, 0, .15], t+d*1.5+[0, 0, -.5]], .42, 13, r=(.02, .005))
        [ball(.09, tuple(t+[.12*math.cos(i*2.1), .12*math.sin(i*2.1), -.12]), 'bark#6a4020', seg=10, rows=7) for i in range(3)]


@asset('nature', 'tumbleweed-dry', DS, 'western desert rolling')
def _():
    with node('ball', 0, 0, .32):
        for i in range(60):
            z = 1-2*(i+.5)/60
            a = i*2.4
            d = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z])
            u = np.cross(d, (0, 0, 1)); u /= np.linalg.norm(u)+1e-9
            e = np.cross(d, u)
            t = rand(0, TAU)
            w = u*math.cos(t)+e*math.sin(t)
            tube([tuple(d*.08), tuple(d*.22+w*.08), tuple((d*.8+w*.6)*.3), tuple((d*.3+w)*.29)], [.007, .005, .004, .002], 'straw'+pick('#a08048', '#8a6a3a', '#b89a60'), 5, 3)
            p = (d*.8+w*.6)*.3
            for k in range(2):
                rod(tuple(p), tuple(p+(S.rng.normal(size=3))*.04), .0025, 'straw#a89058', .001, 4)


# ---- desserts
DE = FOOD+' tycoon life-sim'


@asset('food', 'ice-cream-sundae', DE, 'dessert cherry chocolate')
def _():
    lathe([(0, 0), (.04, 0), (.036, .006), (.008, .014), (.007, .035), (.03, .05), (.055, .1), (.062, .14), (.059, .14), (.052, .1), (.027, .055), (0, .05)], m='glass', seg=32); lathe([(0, .055), (.026, .058), (.05, .1), (.055, .125), (0, .125)], m='liquid#e86a8a', seg=26)
    for x, y, z, c in ((-.026, -.012, .15, '#f4e8c8'), (.026, -.012, .15, '#6a3a22'), (0, .025, .155, '#f4a8b8'), (0, -.002, .185, '#f4e8c8')):
        blob(.032, (x, y, z), 'food'+c, n=.08, freq=3, sub=3)
    lathe([(0, .012), (.02, .01), (.032, -.004), (.026, -.014), (0, -.005)], (0, -.002, .208), 'gloss#3a1c10', 22, flute=(5, .2), sm=2); ball(.011, (0, -.002, .228), 'gloss#c8142a'); tube([(0, 0, .236), (.004, 0, .25), (.014, 0, .258)], .0009, 'leaf', 5)
    with at(.03, .02, .17, (18, 28, 0)):
        cyl(.007, .1, m='food#d8a050'); [torus(.0072, .001, (0, 0, .01+i*.012), 'food#8a4a20', seg=12, seg2=4) for i in range(8)]
    extr([(-.022, 0), (.022, 0), (0, .06)], .003, (-.035, .03, .165), 'food#d8a050', rot=(10, -25, 30))
    for i in range(24):
        a, e = i*2.4, rand(.1, 1.1)
        rod((.033*math.cos(a)*math.cos(e), .033*math.sin(a)*math.cos(e), .187+.03*math.sin(e)), (.034*math.cos(a+.15)*math.cos(e), .034*math.sin(a+.15)*math.cos(e), .189+.03*math.sin(e)), .0012, 'gloss'+pick('#e84a4a', '#4a9ae8', '#f0c83a', '#5ac05a'), seg=5)


@asset('food', 'cheesecake-slice-berry', DE, 'dessert cake plate')
def _():
    lathe([(0, 0), (.05, 0), (.09, .012), (.088, .015), (.048, .004), (0, .004)], m='ceramic#f4f4f0', seg=36)
    with at(0, .045, .005):
        w = [(0, 0)]+[(.105*math.sin(t), -.105*math.cos(t)) for t in np.linspace(-.36, .36, 9)]
        extr(w, .01, m='food#b87a3a', plane='xy', b=.001); extr(np.array(w)*.985, .034, (0, 0, .0095), 'food#f8ecc4', 'xy', b=.002); extr(np.array(w)*.98, .004, (0, 0, .043), 'gloss#c02a48', 'xy', b=.0015)
        for i, (x, y) in enumerate(((0, -.05), (-.02, -.08), (.02, -.082), (.0, -.09))):
            ball(.008, (x, y, .052), 'gloss#2f3a6a' if i % 2 else 'gloss#c8243a', seg=12, rows=8)
        leaf(.025, .013, (.006, -.055, .054), 'leaf#4a9a3a', (0, -40, 30), t=.0005)
        for k, x in enumerate((-.02, .028)):
            tube([(x, -.103+.0*k, .045), (x, -.106, .035), (x, -.106, .022)], [.004, .0035, .0045], 'gloss#c02a48', 7)
    with at(.065, -.02, .016, (0, 0, 10)):
        rod((0, .05, .002), (0, -.02, 0), .0025, 'chrome', .002); box(.012, .02, .0015, (0, -.03, -.001), 'chrome', b=.0005); [rod(((i-1.5)*.0035, -.04, 0), ((i-1.5)*.0035, -.062, .001), .001, 'chrome', seg=5) for i in range(4)]


@asset('food', 'chocolate-box-assorted', DE+' match-3', 'candy gift valentine')
def _():
    box(.3, .2, .03, m='gloss#8a1a30', b=.004); box(.28, .18, .006, (0, 0, .026), 'paper#e8c878', b=0)
    for i in range(5):
        for j in range(3):
            x, y, k = -.108+i*.054, -.054+j*.054, (i*2+j*3) % 6
            c = 'gloss'+('#4a2412', '#7a4424', '#f0e4c8')[(i+j) % 3]
            d = 'gloss'+('#f0e4c8', '#3a1a0c', '#4a2412')[(i+j) % 3]
            lathe([(.016, 0), (.021, .009), (.0205, .009), (.015, .001), (0, .001)], (x, y, .032), 'paper#5a3a24', 20, flute=(20, .06))
            with at(x, y, .034):
                if k == 0:
                    ball(.016, (0, 0, .011), c, s=(1, 1, .85)); [torus(.012-.004*q, .0014, (0, 0, .02+.003*q), d, seg=18, seg2=5) for q in range(2)]
                elif k == 1:
                    box(.026, .026, .017, m=c, b=.004); [rod((-.012+q*.008, -.012, .0175), (-.008+q*.008, .012, .0175), .0013, d, seg=5) for q in range(4)]
                elif k == 2:
                    lathe([(0, 0), (.016, 0), (.016, .008), (.008, .02), (0, .024)], m=c, seg=18, flute=(6, .12), sm=2)
                elif k == 3:
                    t = np.linspace(0, TAU, 26, endpoint=False); extr(np.c_[16*np.sin(t)**3, 13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t)][::-1]*.00092, .014, m='gloss#c02a40', plane='xy', b=.004)
                elif k == 4:
                    cyl(.016, .014, m=c, b=.004); blob(.007, (0, 0, .017), 'food#c89058', n=.15, sub=2)
                else:
                    ball(.015, (0, 0, .011), 'food#4a2a18', seg=16, rows=10); [ball(.0015, (.0145*math.cos(q*2.4)*math.cos(q*.07), .0145*math.sin(q*2.4)*math.cos(q*.07), .011+.0145*math.sin(q*.07)), 'food#e0b070', seg=5, rows=4) for q in range(18)]
    with at(0, .17, .012, (62, 0, 0)):
        box(.31, .21, .02, m='gloss#8a1a30', b=.004); box(.03, .214, .0225, (.07, 0, -.0005), 'cloth#e8b83a', b=.001); box(.314, .03, .0235, (0, .03, -.001), 'cloth#e8b83a', b=.001)
        for s in sides():
            torus(.02, .007, (.07+s*.022, .03, .028), 'cloth#e8b83a', rot=(70, 0, s*20), seg=18, seg2=6)


@asset('food', 'jelly-dessert-wobbly', DE+' physics-puzzle', 'jello pudding gelatin')
def _():
    lathe([(0, 0), (.07, 0), (.11, .012), (.108, .015), (.068, .004), (0, .004)], m='ceramic#f4f4f0', seg=40)
    lathe([(0, .004), (.075, .004), (.078, .012), (.066, .035), (.062, .04), (.052, .062), (.048, .066), (.036, .08), (.012, .084), (0, .078)], m='gem#e8304a', seg=60, sm=1, flute=(12, .055))
    for i, (r, z) in enumerate(((.02, .083), (.014, .092), (.007, .1))):
        torus(r*.55, r*.5, (0, 0, z), 'snow', seg=18, seg2=8)
    ball(.008, (0, 0, .11), 'gloss#c8142a')
    for i in ring(6, .088):
        blob(.009, (0, 0, .018), 'snow', n=.1, sub=2)


@asset('food', 'candy-jar-sweets', DE+' match-3', 'sweetshop lollipop')
def _():
    lathe([(0, 0), (.06, 0), (.075, .01), (.08, .06), (.075, .12), (.055, .14), (.055, .15), (.052, .15), (.052, .138), (.071, .118), (.076, .06), (.071, .013), (0, .005)], m='glass', seg=36)
    C = ('#e8304a', '#f0a020', '#4ac05a', '#3f9ae0', '#b05ad8', '#f470b0')
    for i in range(70):
        a, z = i*2.4, .016+.095*(i/70)
        r = .062*math.sqrt((i*7 % 20)/20)
        c = 'gloss'+C[i % 6]
        ball(.0115, (r*math.cos(a), r*math.sin(a), z), c, s=(1, 1, .75), rot=(rand(0, 90), 0, rand(0, 90)), seg=10, rows=7)
    lathe([(0, 0), (.06, 0), (.06, .012), (.03, .022), (.012, .026), (.016, .038), (0, .045)], (0, 0, .15), 'gloss#e8304a', 30)
    for k, (x, y, r) in enumerate(((.11, -.03, .026), (.135, .03, .022))):
        rod((x, y, .012), (x+.01, y+.1, .004), .002, 'white')
        with at(x, y, .013, (4, 0, 0)):
            cyl(r, .009, m='gloss'+C[k*3], c=True, seg=28, b=.003)
            tube([(r*.92*t*math.cos(t*13), r*.92*t*math.sin(t*13), .0049) for t in np.linspace(.05, 1, 40)], .0018, 'white', 5, 0)
    for i in range(3):
        with at(-.1+i*.02, -.07-i*.012, .009, (0, 0, 20+i*50)):
            ball(.009, m='gloss'+C[i*2], s=(1.3, 1, 1)); [rod((s*.01, 0, 0), (s*.024, 0, 0), .002, 'gloss'+C[i*2], .008, 8) for s in sides()]


@asset('food', 'eclair-chocolate-pair', DE, 'pastry cream french')
def _():
    box(.2, .13, .004, m='paper#f4ecdc')
    for k in range(2):
        with at(0, -.03+k*.06, .004, (0, 0, k*4-2)):
            sdf([((-.055, 0, .016), (.055, 0, .016), .018, .018, '#c88a48')], .01, 36, 'food'); sdf([((-.053, 0, .027), (.053, 0, .027), .0145, .0145, '#ffffff')], .01, 36, 'gloss#3a1a0c')
            tube([(-.055+i*.0092, (.006 if i % 2 else -.006), .0425) for i in range(13)], .0016, 'gloss#f4e8c8' if k else 'gloss#c88a3a', 6, 3)
            for s in sides():
                ball(.012, (s*.073, 0, .017), 'snow', s=(.5, 1, .8))


@asset('food', 'tiramisu-glass-layered', DE, 'dessert coffee italian')
def _():
    lathe([(0, 0), (.038, 0), (.043, .09), (.041, .09), (.036, .005), (0, .005)], m='glass', seg=34)
    z = .006
    for i in range(3):
        cyl(.0365+.001*i, .012, (0, 0, z), 'food#a8703a', b=.002, seg=28); z += .0122
        cyl(.0368+.001*i, .012, (0, 0, z), 'food#f8eed4', b=.002, seg=28); z += .0122
    lathe([(0, .008), (.02, .008), (.039, 0), (0, 0)], (0, 0, z), 'food#5a3018', 30)
    for i in range(3):
        blob(.004, (.015*math.cos(i*2.1), .015*math.sin(i*2.1), z+.009), 'gloss#2a140a', (1, 1.5, .8), sub=2)
    leaf(.024, .012, (0, 0, z+.009), 'leaf#4a9a3a', (0, -45, 20), t=.0005); leaf(.02, .011, (0, 0, z+.009), 'leaf#5aa84a', (0, -40, 170), t=.0005)
    with at(.07, 0, .003, (0, 0, 15)):
        rod((0, .07, 0), (0, -.03, .002), .002, 'chrome'); ball(.013, (0, -.045, .003), 'chrome', s=(.75, 1.2, .25))


@asset('food', 'cookies-milk-plate', DE, 'chocolate chip snack')
def _():
    lathe([(0, 0), (.06, 0), (.1, .014), (.098, .017), (.058, .005), (0, .005)], m='ceramic#6a9ac0', seg=36)
    for i, (x, y, z, r) in enumerate(((-.03, .02, .006, 0), (.035, .015, .007, 0), (0, -.035, .007, 0), (.005, .0, .021, 8), (-.01, .012, .035, -6))):
        with at(x, y, z, (r, r*.5, i*70)):
            blob(.036, (0, 0, .006), 'food#c8904a', (1, 1, .2), n=.08, freq=2.5, sub=3)
            for k in range(9):
                a, q = k*2.4, .029*math.sqrt(k/9)
                ball(.0042, (q*math.cos(a), q*math.sin(a), .0125), 'gloss#3a1c10', s=(1, 1, .7), seg=8, rows=5)
    with at(.14, .02, 0):
        lathe([(0, 0), (.028, 0), (.034, .11), (.032, .11), (.026, .005), (0, .005)], m='glass', seg=30); lathe([(0, .006), (.0258, .006), (.031, .092), (0, .092)], m='liquid#fbfaf4', seg=28)
    for i in range(12):
        blob(.0022, (rand(-.09, .09), -.1+rand(-.02, .02), .001), 'food#c8904a', sub=1)


@asset('food', 'candy-cane-gumdrops', DE+' match-3 endless-runner', 'christmas sweets peppermint')
def _():
    for k, (x, a) in enumerate(((-.03, 14), (.03, -14))):
        with at(x, k*.02, .01, (0, a, 0)):
            q = spline([(0, 0, 0), (0, 0, .13), (.005, 0, .165), (.03, 0, .185), (.055, 0, .165), (.058, 0, .14)], 6)
            tube(q, .0095, 'gloss#f8f8f4', 12, 0)
            T = np.gradient(q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]
            n = np.array([0, 1., 0])
            P, d = [], np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
            for t in np.linspace(.004, d[-1]-.004, 90):
                c = np.array([np.interp(t, d, q[:, i]) for i in range(3)]); tt = np.array([np.interp(t, d, T[:, i]) for i in range(3)]); tt /= np.linalg.norm(tt)
                P.append(c+(n*math.cos(t*190)+np.cross(tt, n)*math.sin(t*190))*.0085)
            tube(P, .0026, 'gloss#d0202a', 6, 0)
    for i, c in enumerate(('#e8304a', '#4ac05a', '#f0a020', '#b05ad8', '#3f9ae0')):
        a = -2.6+i*.5
        lathe([(0, 0), (.015, 0), (.0155, .006), (.009, .02), (0, .024)], (.095*math.cos(a), .06*math.sin(a)-.02, 0), 'gem'+c, 18)
    torus(.012, .005, (0, -.012, .112), 'cloth#2a8a3a', rot=(90, 0, 0), seg=16, seg2=6); [torus(.017, .006, (s*.02, -.014, .118), 'cloth#2a8a3a', rot=(80, 0, s*25), seg=16, seg2=6) for s in sides()]


@asset('food', 'wedding-cake-flowers', DE+' party-minigames', 'celebration tiered')
def _():
    lathe([(0, 0), (.1, 0), (.04, .03), (.04, .08), (.2, .1), (.2, .11), (0, .11)], m='silver', seg=40)
    z = .11
    for k, (r, h) in enumerate(((.17, .13), (.125, .12), (.08, .11))):
        cyl(r, h, (0, 0, z), 'food#fbf8f0', b=.01, seg=48)
        n = int(r*150)
        for i in ring(n, r+.002):
            ball(.0065, (0, 0, z+.006), 'snow', seg=8, rows=6)
        m = 8-k
        for i in range(m):
            a0, a1 = i*TAU/m, (i+1)*TAU/m
            tube([((r+.003)*math.cos(a0+(a1-a0)*t), (r+.003)*math.sin(a0+(a1-a0)*t), z+h*.82-.03*math.sin(t*math.pi)) for t in np.linspace(0, 1, 7)], .0028, 'gold', 6, 0); ball(.006, (r*1.02*math.cos(a0), r*1.02*math.sin(a0), z+h*.83), 'gold', seg=8, rows=6)
        z += h
    def rose(p, s, c, rot=(0, 0, 0)):
        with at(*p, rot=rot):
            for i in range(9):
                a, q = i*2.4, s*(.12+.075*i)
                leaf(s*.9, s*.95, (q*.35*math.cos(a), q*.35*math.sin(a), 0), 'leaf'+c, (0, -80+i*6, math.degrees(a)), droop=.3, t=.0006)
    for i, (r, zz, a) in enumerate(((.15, .24, -70), (.155, .245, -48), (.148, .24, -92), (.105, .36, -120), (.1, .362, -142), (.11, .36, -100))):
        q = math.radians(a)
        rose((r*math.cos(q), r*math.sin(q), zz), .026, ('#f4b8c4', '#f8e0d8', '#e88a9a')[i % 3], (0, 25, a)); leaf(.03, .016, (r*math.cos(q), r*math.sin(q), zz), 'leaf#6a9a5a', (0, -20, a+60), t=.0005)
    for s, c, d in ((-1, '#22252c', 0), (1, '#fbf8f0', 1)):
        with at(s*.014, 0, z):
            lathe([(0, 0), (.02 if d else .009, 0), (.008, .035), (.009, .05), (0, .055)], m='gloss'+c, seg=16); ball(.008, (0, 0, .062), 'skin#e0b090'); ball(.0085, (0, .002, .065), 'gloss#3a2418' if d else 'gloss#1a1410')
    torus(.045, .003, (0, 0, z+.045), 'gold', axis='y', seg=32, seg2=6)
