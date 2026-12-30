"""Batch 5: containers and loot, military vehicles and positions, meals, fairground rides and medieval buildings."""
from families import *  # noqa: F401,F403

LOOT = RPG+' action-roguelite idle-and-incremental'

# ---- containers and loot
@asset('fantasy', 'barrel-oak-banded', LOOT+' physics-sandbox', 'container cask wood')
def _():
    lathe([(0, .02), (.24, .02), (.25, 0), (.27, 0), (.31, .2), (.325, .42), (.31, .64), (.27, .84), (.25, .84), (.24, .81), (0, .81)], m='oak', seg=22, soft=25)
    for z, r in ((.06, .285), (.24, .319), (.6, .319), (.78, .285)):
        lathe([(r-.012, -.03), (r+.006, -.028), (r+.006, .028), (r-.012, .03), (r-.012, -.03)], (0, 0, z), 'iron', 22, soft=25)
    cyl(.03, .02, (0, -.325, .42), 'walnut', axis='y')


@asset('fantasy', 'crate-wooden-nailed', LOOT+' physics-sandbox', 'container box wood')
def _():
    box(.66, .66, .66, (0, 0, .02), 'wood#6f4a2a', b=0)
    for f in range(4):
        with at(0, 0, .35, (0, 0, f*90)):
            for i in range(4):
                box(.6, .03, .135, (0, -.335, -.29+i*.145), 'pine', grain='x')
            for s in sides():
                box(.09, .05, .7, (s*.305, -.335, -.35), 'pine')
            for z in (-.35, .26):
                box(.52, .048, .09, (0, -.335, z), 'pine', grain='x')
            beam((-.25, -.352, -.25), (.25, -.352, .25), .08, .02, 'pine', (0, -1, 0))
            studs([(sx*.305, -.361, z) for sx in (-1, 1) for z in (-.3, .3)], .009, 'iron', (90, 0, 0))
    for i in range(5):
        box(.7, .132, .03, (0, -.28+i*.14, .67), 'pine', grain='x')


@asset('fantasy', 'coin-pile-gold', LOOT+' merge-puzzle one-tap-casual', 'treasure money currency')
def _():
    lathe([(0, 0), (.3, 0), (.2, .07), (.08, .13), (0, .14)], m='gold', seg=26, sm=2)
    for i in range(150):
        a, r = i*2.39996, .33*math.sqrt(i/150)
        z = np.interp(r, [0, .08, .2, .3, .34], [.14, .13, .07, .012, .002])
        with at(r*math.cos(a), r*math.sin(a), z, (rand(-24, 24), rand(-24, 24), 0)):
            cyl(.023, .0045, m='gold', seg=12, b=.001)
    for x, y, h in ((-.27, -.16, 7), (.27, -.12, 5)):
        for i in range(h):
            cyl(.024, .0048, (x+rand(-.002, .002), y, i*.0052), 'gold', seg=18, b=.001)
    for x, y, z, c in ((.06, -.12, .125, 'gem#c0243a'), (-.1, .03, .14, 'gem#2a58c8'), (.12, .08, .12, 'gem#1f9a5a')):
        hull([(p*.026, q*.026, .0) for p, q in circ(1, 8)]+[(p*.016, q*.016, .013) for p, q in circ(1, 8)]+[(0, 0, -.03)], c, (x, y, z), (rand(-30, 30), rand(-30, 30), 0))


@asset('fantasy', 'coin-bag-leather', LOOT+' merge-puzzle', 'treasure money pouch')
def _():
    lathe([(0, 0), (.08, .0), (.115, .05), (.1, .12), (.045, .165), (.04, .18), (.07, .215), (.066, .216), (.034, .18), (0, .17)], m='cloth#8a5a34', seg=36, sm=2, flute=(11, .03)); torus(.043, .008, (0, 0, .172), 'rope#d8b04a', seg=24, seg2=7)
    tube([(.04, -.02, .172), (.08, -.05, .15), (.09, -.055, .1)], .005, 'rope#d8b04a', 6); cyl(.03, .008, (0, -.105, .075), 'gold', axis='y', seg=24, rot=(-8, 0, 0))
    for i, (x, y) in enumerate(((.13, -.07), (.16, -.02), (-.12, -.09), (.11, -.11))):
        with at(x, y, .001+.002*i, (rand(-5, 5), 0, 0)):
            cyl(.022, .0045, m='gold', seg=20, b=.001)


@asset('fantasy', 'gem-collection-cut', LOOT+' match-3 merge-puzzle', 'jewel ruby emerald sapphire diamond')
def _():
    def gemc(n, r, c, x, y, tab=.58, cr=.32, pav=.75, a=0):
        with at(x, y, r*pav*.93, (18, 0, a)):
            g, t = circ(r, n), circ(r*tab, n, start=180/n)
            hull(np.vstack([np.c_[g, np.zeros(n)], np.c_[t, np.full(n, r*cr)], np.c_[g*.55, np.full(n, -r*pav*.5)], [[0, 0, -r*pav]]]), 'gem'+c)
    gemc(8, .04, '#c0203a', -.09, 0); gemc(6, .042, '#1f9a5a', 0, .03, .62); gemc(12, .042, '#dff0f8', .095, .005); gemc(5, .035, '#7a3fd0', -.045, -.075); gemc(4, .038, '#2a58d0', .045, -.07, .66, a=20); gemc(10, .028, '#f0a82a', .12, -.075)


@asset('fantasy', 'key-ring-ornate', LOOT+' escape-room-and-hidden-object', 'keys unlock door')
def _():
    torus(.05, .004, (0, .03, .012), 'iron', seg=36, seg2=8)
    for a, m, k in ((-28, 'gold', 0), (0, 'iron', 1), (27, 'copper', 2)):
        with at(0, .03, .012-.0007*k, (0, 0, a)):
            with at(0, -.05, 0):
                if k == 0:
                    for i in ring(3, .011, 90):
                        torus(.009, .0028, (0, 0, 0), m, seg=18, seg2=7)
                else:
                    torus(.014, .0032, (0, -.004, 0), m, seg=24 if k == 1 else 4, seg2=7)
                cyl(.006, .006, (0, -.021, 0), m, axis='y', seg=14); rod((0, -.018, 0), (0, -.1, 0), .0034, m)
                for y, w in ((-.096, .018), (-.086, .012), (-.078, .017))[:2+(k != 1)]:
                    box(w, .006, .0045, (w/2, y, -.0022), m, b=.0008)


@asset('fantasy', 'scroll-magic-sealed', LOOT+' deckbuilder-roguelike', 'parchment spell paper')
def _():
    for s in sides():
        P = [((.008+.0017*t)*math.cos(t*s), (.008+.0017*t)*math.sin(t*s)) for t in np.linspace(0, 11, 34)]
        with at(s*.085, 0, .028):
            sheet(lambda u, v: (np.interp(u, np.linspace(0, 1, 34), [p[0] for p in P]), (v-.5)*.2, np.interp(u, np.linspace(0, 1, 34), [p[1] for p in P])), 33, 4, 'paper', .0014)
            for q in sides():
                cyl(.007, .03, (0, q*.11, 0), 'mahogany', axis='y', seg=14); ball(.012, (0, q*.13, 0), 'gold', seg=14, rows=9)
    sheet(lambda u, v: ((u-.5)*.17, (v-.5)*.2, .003+.004*(2*u-1)**4), 12, 6, 'paper', .0014)
    for i in range(6):
        box(.1, .003, .0006, (-.01+.005*(i % 2), .075-i*.018, .0044), 'leather#4a3426', b=0)
    torus(.022, .0016, (0, -.055, .0048), 'glow#5fb0ff*1.3', seg=28, seg2=5); extr(star(6, .02, .009), .0008, (0, -.055, .0044), 'glow#5fb0ff*1.3', 'xy', b=0)
    cyl(.013, .004, (.055, -.07, .0045), 'wax#a3262a', seg=16)


@asset('fantasy', 'chest-royal-open', LOOT, 'treasure container gold')
def _():
    for s in sides():
        box(.8, .03, .34, (0, s*.235, .03), 'mahogany'); box(.03, .5, .34, (s*.385, 0, .03), 'mahogany')
    box(.78, .48, .03, (0, 0, .03), 'mahogany')
    for x in (-.39, .39):
        for y in (-.245, .245):
            box(.07, .07, .37, (x, y, .02), 'gold', b=.012); ball(.035, (x, y, .02), 'gold', seg=12, rows=8)
    box(.74, .012, .05, (0, -.253, .32), 'gold'); box(.74, .012, .05, (0, -.253, .03), 'gold'); box(.13, .02, .13, (0, -.258, .2), 'gold', b=.008); cyl(.015, .01, (0, -.27, .27), 'black', axis='y')
    with node('lid', 0, .25, .37, (-68, 0, 0)):
        e = np.vstack([arc(.25, 0, 180, 14, -.25, 0), arc(.225, 180, 0, 14, -.25, 0)])
        extr(e, .8, m='mahogany', plane='yz')
        for x in (-.365, 0, .365):
            extr(np.vstack([arc(.262, 0, 180, 14, -.25, 0), arc(.219, 180, 0, 14, -.25, 0)])[:, :]+[0, -.002], .06, (x, 0, 0), 'gold', 'yz')
    for i in range(90):
        a, r = i*2.4, math.sqrt(i/90)
        with at(.34*r*math.cos(a), .2*r*math.sin(a), .36-.1*r*r, (rand(-30, 30), rand(-30, 30), 0)):
            cyl(.024, .005, m='gold', seg=11, b=.001)
    ball(.3, (0, 0, .2), 'gold', s=(1.15, .7, .48), seg=24, rows=12); tube([(.1, -.1, .36), (.2, -.2, .37), (.25, -.27, .33), (.26, -.28, .22)], .009, 'gloss#f4efe4', 8)
    for x, y, c in ((-.1, -.08, '#c0243a'), (.05, .06, '#2a58c8'), (-.22, .02, '#1f9a5a')):
        crystal(.028, .05, (x, y, .34), 'gem'+c, (20, 10, 0), n=8, base=.5)


@asset('fantasy', 'urn-clay-painted', LOOT+' physics-sandbox', 'pot vase ancient')
def _():
    pr = [(0, 0), (.09, 0), (.1, .015), (.075, .04), (.15, .16), (.185, .3), (.15, .43), (.075, .5), (.07, .55), (.105, .59), (.1, .6), (.06, .555), (0, .5)]
    lathe(pr, m='terracotta', seg=36, sm=2)
    for z0, z1, c in ((.27, .33, '#2a2422'), (.18, .195, '#2a2422'), (.4, .415, '#2a2422')):
        f = lambda z: np.interp(z, [.16, .23, .3, .365, .43], [.153, .1785, .187, .177, .152])+.0015
        lathe([(f(z0), z0), (f((z0+z1)/2), (z0+z1)/2), (f(z1), z1)], m='plaster'+c, seg=36)
    for i in ring(12, .19):
        with at(rot=(0, 0, 90)):
            extr([(-.03, -.018), (.0, .02), (.03, -.018)], .003, (0, 0, .3), 'plaster#e0b070', b=0)
    for s in sides():
        tube([(s*.075, 0, .53), (s*.16, 0, .55), (s*.2, 0, .47), (s*.165, 0, .39)], .013, 'terracotta', 9)


@asset('fantasy', 'sack-grain-tied', LOOT+' farming-sim city-builder', 'bag burlap food container')
def _():
    lathe([(0, 0), (.2, 0), (.25, .06), (.24, .3), (.2, .48), (.08, .58), (.07, .61), (.13, .68), (.125, .682), (.05, .61), (0, .6)], m='canvas#b89a62', seg=30, sm=2, flute=(7, .035)); torus(.077, .014, (0, 0, .605), 'rope', seg=22, seg2=8)
    with at(.36, -.12, 0):
        lathe([(0, 0), (.16, 0), (.2, .05), (.19, .22), (.2, .27), (.225, .29), (.2, .3), (.17, .27), (0, .25)], m='canvas#b89a62', seg=28, sm=2, flute=(6, .03)); ball(.17, (0, 0, .235), 'straw#e0b84a', s=(1, 1, .32), seg=22, rows=10)
        for i in range(30):
            a, r = i*2.4, .15*math.sqrt(i/30)
            ball(.011, (r*math.cos(a), r*math.sin(a), .29-1.0*r*r), 'food#e8c462', s=(1, 1.7, .8), rot=(0, 0, i*47), seg=6, rows=4)


# ---- military vehicles and positions
MV = WAR+' vehicular-combat turn-based-wargame'
OD = 'paint#5d6844'


@asset('military', 'halftrack-transport', MV, 'armoured truck vehicle')
def _():
    for s in sides():
        track(2.6, .4, .75, (s*.95, 1.2, 0), wheels=4, shoes=26)
        with node('wheel_l' if s > 0 else 'wheel_r', s*.95, -2.1, .48):
            wheel(.48, .28, rim=OD, spokes=0, side=s, lugs=16)
        extr([(-2.75, .85), (-1.45, .85), (-1.3, .75), (-1.25, .95), (-2.0, 1.08), (-2.8, 1.0)], .4, (s*.92, 0, 0), OD, 'yz')
    box(1.4, 5.4, .3, (0, .1, .6), 'gunmetal'); hull([(x*a, y, z) for x in sides() for a, y, z in ((.62, -2.85, .8), (.62, -2.85, 1.45), (.75, -1.1, 1.65), (.75, -1.1, .8))], OD)
    for i in range(7):
        box(.06, .04, .5, (-.42+i*.14, -2.87, .88), 'gunmetal')
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.95, -1.15, .85), (.95, -1.15, 1.6), (.9, -.75, 2.05), (1.0, -.1, 2.05), (1.0, -.1, .85))], OD)
    for s in sides():
        box(.5, .02, .16, (s*.42, -.98, 1.72), 'black', (-42, 0, 0)); box(.08, 2.8, 1.05, (s*1.12, 1.35, .95), OD); beam((s*.8, -2.88, 1.1), (s*.8, -2.8, 1.1), .2, .2, 'glow#fff4d0')
        for i in range(4):
            box(.05, .08, .95, (s*1.18, .3+i*.7, .98), OD)
        rod((s*1.0, .3, 2.0), (s*1.0, 2.5, 2.0), .02, 'gunmetal')
    box(2.3, .08, 1.05, (0, 2.75, .95), OD); box(2.2, 2.8, .08, (0, 1.35, .9), 'wood#6b5a3a')
    for s in sides():
        box(.4, 2.5, .1, (s*.85, 1.35, 1.25), 'canvas#7a7248')
    with node('gun', 0, -.1, 2.15):
        cyl(.25, .1, m='gunmetal'); box(.12, .6, .15, (0, -.1, .15), 'gunmetal'); cyl(.025, .9, (0, -.8, .24), 'darksteel', axis='y'); box(.1, .2, .16, (.12, -.05, .12), OD)
    extr(star(5, .3, .12), .01, (0, -.55, 2.06), 'white', 'xy')


@asset('military', 'jeep-open-top', MV+' open-world-adventure rally-and-off-road', 'car scout vehicle')
def _():
    n = 0
    for y in (-1.05, 1.0):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*.66, y, .37):
                wheel(.37, .2, rim=OD, spokes=0, side=s, lugs=16)
            box(.3, .95, .05, (s*.68, y, .78), OD)
    box(1.05, 3.2, .2, (0, 0, .4), 'gunmetal'); box(1.0, 1.15, .4, (0, -1.1, .55), OD, b=.05); box(1.45, .06, .45, (0, -1.7, .5), OD)
    for i in range(7):
        box(.05, .03, .3, (-.24+i*.08, -1.735, .58), 'black')
    for s in sides():
        cyl(.1, .06, (s*.45, -1.74, .75), 'glow#fff4d0', axis='y'); extr([(-.55, .5), (-.5, .95), (-.3, .95), (-.15, .62), (.45, .62), (.55, .95), (1.55, .95), (1.55, .5)], .05, (s*.72, 0, 0), OD, 'yz')
        box(.45, .48, .1, (s*.35, .15, .68), 'canvas#6a6a44', b=.03); box(.45, .1, .5, (s*.35, .42, .72), 'canvas#6a6a44', (-10, 0, 0), b=.03)
    box(1.4, .05, .5, (0, 1.55, .5), OD); box(1.42, 2.1, .06, (0, .5, .5), OD); box(1.1, .45, .1, (0, 1.1, .68), 'canvas#6a6a44', b=.03); box(1.1, .1, .4, (0, 1.36, .72), 'canvas#6a6a44', b=.03)
    with node('windscreen', 0, -.5, .95):
        for z in (0, .5):
            box(1.36, .04, .05, (0, 0, z), OD)
        for x in (-.66, 0, .66):
            box(.05, .04, .5, (x, 0, 0), OD)
        box(1.3, .01, .46, (0, 0, .04), 'glass')
    torus(.17, .015, (.34, -.2, .98), 'black', rot=(60, 0, 0), seg=24, seg2=6); rod((.34, -.2, .98), (.34, -.5, .8), .02, 'black')
    with node('spare_wheel', -.2, 1.72, .85, (0, 0, 90)):
        wheel(.36, .2, rim=OD, spokes=0, side=1)
    box(.22, .12, .4, (.45, 1.65, .6), OD, b=.02)


@asset('military', 'armoured-car-8x8', MV, 'apc fighting vehicle wheeled')
def _():
    g = 'paint#7d8272'
    n = 0
    for y in (-2.3, -.95, .7, 2.05):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*1.15, y, .55):
                wheel(.55, .38, rim=g, spokes=0, side=s, lugs=16, hub=.5)
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.8, -3.0, .55), (1.1, -3.5, 1.1), (1.0, -2.2, 1.85), (1.05, 3.1, 1.85), (1.35, 3.2, 1.15), (1.35, -2.4, 1.15), (.9, 3.0, .5))], g)
    for s in sides():
        box(.4, .04, .14, (s*.45, -2.85, 1.5), 'gloss#22384a', (-62, 0, 0)); box(.2, .1, .14, (s*.8, -3.35, 1.15), 'glow#fff4d0'); box(.06, 1.4, .4, (s*1.2, 1.4, 1.3), g, (0, s*-22, 0))
    box(1.5, .06, .95, (0, 3.18, .85), g)
    with node('turret', 0, .1, 1.85):
        hull([(x*a, y, z) for x in sides() for a, y, z in ((.6, -.8, 0), (.75, .9, 0), (.45, -.65, .5), (.6, .75, .55))], g)
        cyl(.07, 2.6, (0, -2.0, .27), 'gunmetal', axis='y'); cyl(.1, .3, (0, -3.2, .27), 'gunmetal', axis='y'); box(.3, .4, .3, (0, -.75, .12), g); cyl(.2, .1, (.25, .3, .52), 'gunmetal'); box(.2, .2, .22, (-.3, -.1, .5), 'gunmetal')
        for s in sides():
            for i in range(3):
                cyl(.045, .2, (s*.68, -.35+i*.12, .4), 'gunmetal', rot=(35, s*20, 0))


@asset('military', 'howitzer-field', MV+' artillery', 'cannon artillery gun')
def _():
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.85, 0, .55):
            wheel(.55, .22, rim=OD, spokes=6, side=s)
        beam((s*.3, .2, .5), (s*.95, 3.0, .12), .16, .18, OD); box(.45, .1, .4, (s*.97, 3.05, 0), OD, (0, 0, s*-14)); rod((s*.5, .9, .6), (s*.9, .9, .8), .03, 'steel')
        box(.75, .03, .95, (s*.52, -.35, .45), OD, (12, 0, 0))
    cyl(.07, 1.6, (0, 0, .55), 'gunmetal', axis='x'); box(.5, .7, .4, (0, .1, .5), OD)
    with node('barrel', 0, 0, 1.0, (-24, 0, 0)):
        box(.3, 1.8, .16, (0, -.1, -.2), OD); cyl(.13, .8, (0, .3, .02), OD, axis='y'); cyl(.095, 2.6, (0, -1.3, .02), OD, axis='y'); pipe(.14, .06, .35, (0, -2.7, .02), 'gunmetal', axis='y'); box(.34, .35, .36, (0, .75, -.16), 'gunmetal')
        for z in (-.27, .17):
            cyl(.06, 1.4, (0, -.4, z), 'steel', axis='y')
    torus(.14, .015, (-.42, .35, .9), 'steel', axis='x', seg=22, seg2=6); rod((-.42, .35, .9), (-.25, .35, .9), .02, 'steel')
    for i in range(3):
        lathe([(0, 0), (.055, 0), (.055, .35), (.04, .45), (0, .56)], (.55+i*.14, 1.2, 0), 'brass' if i else 'paint#8a7a3a', 16)


@asset('military', 'pillbox-bunker-concrete', WAR+' tower-defense base-building-rts', 'fortification building')
def _():
    c = 'concrete#96948a'
    carve(lambda: extr(circ(2.6, 8, start=22.5), 2.0, m=c, plane='xy', b=.06), *[lambda a=a: box(1.5, 1.6, .32, (0, -2.4, 1.15), 'black', (0, 0, 0)) if a == 0 else box(1.6, 1.5, .32, (a*2.4, 0, 1.15), 'black') for a in (0, -1, 1)])
    extr(circ(2.85, 8, start=22.5), .4, (0, 0, 2.0), c, 'xy', b=.08); extr(circ(1.6, 8, start=22.5), .25, (0, 0, 2.4), c, 'xy', b=.06)
    extr(circ(1.95, 8, start=22.5), 1.7, (0, 0, .2), 'black', 'xy', b=0)
    cyl(.05, 1.0, (0, -2.4, 1.3), 'gunmetal', axis='y'); box(1.1, .1, 1.7, (0, 2.4, 0), 'gunmetal'); torus(.12, .02, (.2, 2.47, .9), 'steel', axis='y')
    for i in range(22):
        a = math.radians(-160+i*14.5)
        if abs(math.sin(a)+1) < .03:
            continue
        ball(.32, (3.0*math.cos(a), 3.0*math.sin(a), .12), 'canvas#a8946a', s=(1.1, .7, .42), rot=(0, 0, math.degrees(a)+90), seg=12, rows=7)
    for i in range(12):
        tuft(12, .4, .03, .15, at_=(2.0*math.cos(i*2.4), 2.0*math.sin(i*2.4), 2.38), tint=('#5a6a3a', '#a8a860'))


@asset('military', 'barbed-wire-hedgehog', WAR+' tower-defense base-building-rts', 'fortification obstacle')
def _():
    for x in (-1.3, 1.3):
        with at(x, 0, .55, (0, 0, 25)):
            for q in ((54, 0, 0), (54, 0, 120), (54, 0, 240)):
                with at(rot=(0, 0, q[2])):
                    with at(rot=(q[0], 0, 0)):
                        box(.12, .02, 1.4, (0, 0, -.7), 'rust'); box(.02, .12, 1.4, (0, 0, -.7), 'rust')
    for k, (y, r, p) in enumerate(((0, .42, 0), (.0, .36, 1.5))):
        P = [(-1.9+3.8*t, y+r*math.cos(t*TAU*8+p), .5+r*math.sin(t*TAU*8+p)) for t in np.linspace(0, 1, 150)]
        tube(P, .009, 'steel#8a8d90', 5, 0)
        for i in range(2, 148, 3):
            a = np.array(P[i])
            d = S.rng.normal(size=3); d /= np.linalg.norm(d)
            rod(tuple(a-d*.04), tuple(a+d*.04), .005, 'steel#8a8d90', .001, 4)


@asset('military', 'missile-launcher-truck', MV+' artillery base-building-rts', 'rocket vehicle lorry')
def _():
    n = 0
    for y in (-2.6, .9, 2.2):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*1.02, y, .55):
                wheel(.55, .36, rim=OD, spokes=0, side=s, lugs=16)
    box(1.1, 7.0, .35, (0, .1, .8), 'gunmetal'); box(2.3, 1.7, .6, (0, -2.75, .85), OD, b=.06); hull([(x*a, y, z) for x in sides() for a, y, z in ((1.12, -3.55, 1.4), (1.12, -1.9, 1.4), (1.05, -3.35, 2.4), (1.05, -1.9, 2.45))], OD)
    for s in sides():
        box(.85, .03, .6, (s*.5, -3.46, 1.65), 'gloss#22384a', (-11, 0, 0)); box(.03, .75, .5, (s*1.09, -2.75, 1.65), 'gloss#22384a'); cyl(.12, .06, (s*.85, -3.6, 1.1), 'glow#fff4d0', axis='y')
        box(.3, .3, .5, (s*1.0, 3.2, .4), 'gunmetal')
    box(2.3, 4.6, .12, (0, 1.2, 1.15), OD); cyl(.7, .25, (0, 1.6, 1.27), 'gunmetal')
    with node('launcher', 0, 2.8, 1.75, (-32, 0, 0)):
        box(2.0, 3.4, .1, (0, -1.6, -.1), OD)
        for i in range(4):
            for j in range(3):
                pipe(.21, .18, 3.6, (-.72+i*.48, -1.6, .15+j*.46), OD, 18, axis='y'); lathe([(0, 0), (.16, 0), (.12, .25), (0, .42)], (-.72+i*.48, -3.3, .15+j*.46), 'paint#c8402a', 14, (90, 0, 0)); cyl(.17, .1, (-.72+i*.48, 0, .15+j*.46), 'black', axis='y')
        for y in (-.4, -2.8):
            box(2.05, .1, 1.45, (0, y, -.13), 'gunmetal')
    for s in sides():
        rod((s*.6, 1.0, 1.4), (s*.6, .9, 2.8), .07, 'chrome')


@asset('military', 'landmine-antitank', WAR+' survival-crafting', 'explosive trap weapon')
def _():
    lathe([(0, 0), (.16, 0), (.17, .015), (.17, .055), (.155, .075), (.1, .08), (.095, .072), (0, .072)], m=OD, seg=40); lathe([(0, .072), (.085, .072), (.08, .09), (.05, .098), (0, .098)], m='gunmetal', seg=30); cyl(.02, .015, (0, 0, .096), 'paint#c8302a')
    for i in ring(8, .128):
        box(.035, .02, .008, (0, 0, .074), OD)
    tube([(.165, -.03, .04), (.21, -.02, .05), (.21, .02, .05), (.165, .03, .04)], .005, 'steel', 7); text('MINE', .02, (0, -.112, .0805), 'paint#e8c040', (-90, 0, 0), t=.002)


@asset('military', 'dog-tags-medal-set', WAR+' visual-novel', 'soldier collectible award')
def _():
    for x, a in ((-.03, 14), (.0, -12)):
        with at(x, 0, .001+.002*(x == 0), (0, 0, a)):
            extr(rrect(.028, .05, .0139, 6), .0016, m='steel', plane='xy', b=.0004, holes=[circ(.002, 10, 0, .02)])
            for i in range(4):
                box(.016, .0018, .0005, (0, .008-i*.007, .0015), 'darksteel', b=0)
    P = spline([(-.03, .02, .003), (-.05, .06, .002), (0, .09, .002), (.04, .06, .002), (.0, .02, .005)], 9)
    for p in P:
        ball(.0014, tuple(p), 'steel', seg=6, rows=5)
    with at(.075, 0, 0):
        for i, c in enumerate(('#2a4a8a', '#f0ece0', '#b8242a', '#f0ece0', '#2a4a8a')):
            box(.0065, .045, .002, ((i-2)*.0065, .032, .001), 'cloth'+c, b=0)
        box(.036, .005, .004, (0, .056, 0), 'gold'); box(.036, .005, .004, (0, .008, 0), 'gold'); torus(.004, .001, (0, .003, .002), 'gold', seg=16, seg2=6)
        extr(star(5, .024, .011), .004, (0, -.024, 0), 'gold', 'xy', b=.0012); cyl(.0085, .0052, (0, -.024, 0), 'gloss#b8242a', seg=24); extr(star(5, .005, .002), .0014, (0, -.024, .005), 'gold', 'xy', b=0)


@asset('military', 'field-tent-command', WAR+' base-building-rts', 'camp barracks shelter')
def _():
    c = 'canvas#6f7450'
    L, W, H, E = 5.0, 3.6, 2.5, 1.2
    for s in sides():
        sheet(lambda u, v: ((u-.5)*L, s*(W/2+.1)*v, H-(H-E)*v-.07*math.sin(math.pi*v)*(1+.3*math.cos(u*TAU*3))), 24, 8, c, .025); sheet(lambda u, v: ((u-.5)*L, s*(W/2+.04*math.sin(u*40)*v), E*(1-v)), 40, 3, c, .02)
        for i in range(5):
            x = -L/2+L*i/4
            rod((x, s*(W/2+.1), E), (x, s*(W/2+1.0), .02), .01, 'rope', seg=5); rod((x, s*(W/2+1.0), 0), (x, s*(W/2+.95), .16), .02, 'walnut', seg=6)
        rod((s*L/2, 0, 0), (s*L/2, 0, H+.15), .04, 'walnut')
    rod((-L/2, 0, H), (L/2, 0, H), .035, 'walnut'); extr([(-W/2, 0), (W/2, 0), (W/2, E), (0, H-.03), (-W/2, E)], .02, (L/2-.03, 0, 0), c, 'yz')
    for s in sides():
        extr([(s*W/2, 0), (s*W/2, E), (0, H-.03), (s*.2, 1.5), (s*.75, 0)][::s], .02, (-L/2+.03, 0, 0), c, 'yz')
    planks(1.4, .7, .05, 4, (-.6, 0, .72), 'pine'); [rod((-.6+a*.6, b*.28, 0), (-.6+a*.6, b*.28, .72), .025, 'pine') for a in sides() for b in sides()]
    box(.9, .55, .008, (-.6, 0, .77), 'paper#d8cca0', (0, 0, 6))


# ---- meals
ML = FOOD+' tycoon'


def plate(r=.13, m='ceramic', rim=None):
    lathe([(0, 0), (r*.55, 0), (r*.75, r*.06), (r, r*.15), (r*.985, r*.18), (r*.7, r*.1), (r*.55, r*.06), (0, r*.055)], m=m, seg=44)
    if rim:
        torus(r*.965, r*.012, (0, 0, r*.165), rim, seg=44, seg2=5)
    return r*.055


@asset('food', 'hot-dog-mustard', ML, 'fast food sausage bun')
def _():
    for s in sides():
        tube([(-.075, s*.017, .021), (-.05, s*.019, .022), (.05, s*.019, .022), (.075, s*.017, .021)], [.012, .021, .021, .012], 'food#d8a050', 16, 5)
    tube([(-.092, 0, .036), (-.08, 0, .035), (0, 0, .032), (.08, 0, .035), (.092, 0, .036)], [.006, .0125, .013, .0125, .006], 'gloss#a83c22', 14, 4)
    tube([(-.075+.15*t, .006*math.sin(t*TAU*5), .046) for t in np.linspace(0, 1, 60)], .0024, 'gloss#f0c020', 6, 0)
    for i in range(14):
        ball(.0045, (-.07+i*.0105, (-1 if i % 2 else 1)*.014, .04), 'leaf#7ab04a', s=(1.3, .7, .6), rot=(0, 0, i*50), seg=7, rows=4)


@asset('food', 'french-fries-box', ML, 'fast food chips snack')
def _():
    loft([[(x*w, y*d, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w, d in ((0, .032, .016), (.085, .045, .024))], 'gloss#d02a24', soft=5)
    extr(spline([(-.045, .08), (-.03, .105), (0, .115), (.03, .105), (.045, .08)], 3), .001, (0, .0235, 0), 'gloss#d02a24', b=0) ; extr(star(5, .016, .007), .001, (0, -.0215, .045), 'gloss#f0c020', rot=(-5, 0, 0), b=0)
    for i in range(30):
        x, y = -.036+.0103*(i % 8), -.012+.008*(i//8)
        with at(x, y, .06, (rand(-10, 10), x*260+rand(-6, 6), rand(0, 45))):
            box(.0068, .0068, rand(.055, .085), m='food'+pick('#e8b84a', '#f0c860', '#dca838'), b=.001)


@asset('food', 'ramen-bowl-egg', ML, 'noodles soup japanese')
def _():
    lathe([(0, 0), (.045, 0), (.047, .012), (.08, .035), (.105, .075), (.102, .077), (.075, .042), (0, .03)], m='gloss#a82a24', seg=44); torus(.1035, .0018, (0, 0, .076), 'gloss#1c1a1c', seg=44, seg2=6); cyl(.095, .004, (0, 0, .058), 'liquid#c8843a', seg=40)
    for i in range(15):
        a, r = i*2.4, rand(.01, .05)
        x, y = r*math.cos(a), r*math.sin(a)
        tube([(x+.028*math.cos(t+i), y+.022*math.sin(t*1.3+i), .062+.004*math.sin(t*2+i)) for t in np.linspace(0, 5.5, 9)], .0024, 'food#f0d488', 6, 3)
    for x, y, a in ((.035, .045, 20), (.062, .015, -30)):
        with at(x, y, .068, (0, 0, a)):
            ball(.022, (0, 0, 0), 'gloss#f8f2e4', s=(1, 1.3, .6), seg=20, rows=10, hi=0); extr(circ(.022, 22, ry=.0286), .001, m='gloss#f8f2e4', plane='xy', b=0); ball(.011, (0, 0, 0), 'gloss#f09a20', s=(1, 1, .5), seg=14, rows=7)
    for i in range(3):
        with at(-.05+.012*i, .03-.022*i, .067+.003*i, (8, -10, i*25)):
            cyl(.024, .005, m='food#b87850', seg=20); torus(.017, .0035, (0, 0, .004), 'food#e8c8a8', seg=20, seg2=5)
    box(.045, .001, .07, (.0, .08, .055), 'leaf#1f3a28', (-14, 0, 0), b=0)
    for i in range(16):
        torus(.0045, .0014, (rand(-.03, .03), rand(-.07, -.03), .067), 'leaf#7ac04a', seg=10, seg2=5)
    for s in sides():
        rod((-.11, -.02+s*.006, .086), (.13, -.05+s*.004, .083), .0022, 'gloss#1c1a1c', .0035, 7)


@asset('food', 'spaghetti-meatballs', ML, 'pasta italian dinner')
def _():
    z = plate(.14, 'ceramic#f0ece2', 'gloss#2f5a8a')
    for i in range(46):
        a, k = i*2.4, i/46
        R = .075*math.sqrt(k)+.012
        h = .012+.04*(1-k)
        x, y = .02*math.cos(a*3), .02*math.sin(a*2)
        tube([(x+R*math.cos(a+t), y+R*math.sin(a+t)*.95, z+h+.005*math.sin(t*3+i)) for t in np.linspace(0, 4.4, 9)], .0026, 'food#f0d080', 5, 2)
    lathe([(0, .062), (.03, .06), (.05, .048), (.045, .044), (0, .045)], (0, 0, z), 'liquid#b8281a', 26, flute=(5, .15), sm=2)
    for x, y, h in ((0, .01, .068), (.032, -.016, .06), (-.03, -.012, .061), (.005, -.042, .052)):
        blob(.019, (x, y, z+h), 'food#6a3a22', n=.1, freq=4, sub=2)
    for i in range(3):
        leaf(.026, .015, (.004, .012, z+.085), 'leaf#3f8a34', (0, -12, i*120), t=.0005)
    for s, x in ((-1, -.17), (1, .17)):
        box(.012, .1, .003, (x, -.06, 0), 'steel', b=.001)
        if s < 0:
            for k in range(4):
                box(.003, .045, .003, (x-.0075+k*.005, .035, 0), 'steel', b=.0008)
            box(.02, .025, .003, (x, 0, 0), 'steel', b=.001)
        else:
            box(.017, .09, .002, (x, .035, .0005), 'steel', b=.0008)


@asset('food', 'steak-dinner-plate', ML, 'meat grill dinner')
def _():
    z = plate(.14, 'gloss#2a2d33')
    extr(spline([(-.075, -.02), (-.03, -.045), (.03, -.04), (.055, -.005), (.03, .03), (-.02, .035), (-.065, .02)], 5, True), .024, (-.015, -.02, z), 'food#7a3a22', 'xy', b=.007)
    for i in range(6):
        y = -.05+i*.014
        beam((-.07+abs(i-2)*.006, y-.01, z+.0245), (.03-abs(i-3)*.004, y+.018, z+.0245), .004, .0016, 'food#2a1510')
    box(.018, .018, .009, (-.01, -.012, z+.024), 'food#f8e480', (4, 3, 15), b=.002)
    for i in range(6):
        with at(.055+.006*(i % 2), -.05+i*.004, z+.006*(i//2)+.004, (0, 0, 60+i*4)):
            rod((-.04, 0, 0), (.045, 0, 0), .004, 'leaf#4f8a34'); lathe([(.0045, 0), (.007, .008), (0, .022)], (.045, 0, 0), 'leaf#5f9a4a', 8, (0, 90, 0))
    for x, y in ((-.05, .065), (-.02, .075), (.012, .07), (.04, .055)):
        blob(.018, (x, y, z+.015), 'food#e0b050', (1.2, 1, .85), (0, 0, rand(0, 90)), n=.07, sub=2)
    cup(.02, .022, .002, (.085, .045, z+.004), 'ceramic', r2=.025); cyl(.022, .002, (.085, .045, z+.02), 'liquid#4a2010', seg=22)


@asset('food', 'taco-trio', ML, 'mexican fast food')
def _():
    box(.24, .13, .008, m='wood#7a4a2a', b=.002)
    for k in range(3):
        with at((k-1)*.07, 0, .009, (0, 0, 0)):
            sheet(lambda u, v: ((.011+.012*abs(math.cos(math.pi*v))**1)*(1 if v > .5 else -1)*min(1, abs(2*v-1)*3), -.06*math.cos(math.pi*u), .003+.062*math.sin(math.pi*u)*abs(2*v-1)), 16, 14, 'food#e8b84a', .002)
            for i in range(16):
                y = -.045+.09*(i/15)
                h = .058*math.sqrt(max(.05, 1-(y/.062)**2))
                q = i % 4
                if q == 0:
                    ball(.009, (rand(-.008, .008), y, h-.006), 'food#6a3a20', seg=8, rows=5)
                elif q == 1:
                    leaf(.026, .016, (rand(-.005, .005), y, h-.004), 'leaf#7ab84a', (0, -35, rand(0, 360)), t=.0006)
                elif q == 2:
                    box(.009, .009, .009, (rand(-.008, .008), y, h-.002), 'gloss#d8362a', (20, 30, 10), b=.002)
                else:
                    rod((-.01, y, h+.003), (.01, y+.006, h+.005), .0016, 'food#f4c83a', seg=5)
    ball(.016, (.1, -.045, .012), 'leaf#7ac040', s=(1, .6, .6), rot=(0, 0, 40))


@asset('food', 'roast-chicken-platter', ML, 'turkey dinner feast')
def _():
    lathe([(0, 0), (.14, 0), (.19, .015), (.21, .03), (.205, .033), (.14, .01), (0, .01)], m='silver', seg=44)
    c = '#c07a30'
    P = [((0, .03, .075), None, (.075, .105, .062), 0, c), ((0, -.05, .08), None, (.062, .07, .052), 0, c)]
    for s in sides():
        P += [((s*.06, .05, .065), (s*.055, .125, .085), .036, .017, c), ((s*.055, .125, .085), (s*.045, .165, .09), .014, .011, c), ((s*.075, -.04, .075), (s*.095, .02, .055), .021, .015, c)]
    sdf(P, .012, 58, 'gloss')
    for s in sides():
        for q in sides():
            ball(.0115, (s*.045+q*.007, .172, .091), 'bone', seg=10, rows=7)
        cyl(.014, .014, (s*.048, .152, .083), 'white', rot=(-80, 0, 0))
    for i in range(18):
        a = i*TAU/18
        x, y = .16*math.cos(a), .16*math.sin(a)
        if i % 3 == 0:
            blob(.018, (x, y, .025), 'food#e0b050', n=.06, sub=2)
        elif i % 3 == 1:
            leaf(.06, .04, (x*.9, y*.9, .016), 'leaf#4f9a3a', (0, -25, math.degrees(a)), t=.001)
        else:
            ball(.013, (x, y, .025), 'gloss#c8302a', seg=12, rows=8)


@asset('food', 'cheese-board-wine', ML+' visual-novel', 'appetiser grapes picnic')
def _():
    extr(rrect(.34, .2, .03, 4), .015, m='walnut', plane='xy', b=.003)
    extr(np.vstack([[(0, 0)], arc(.095, -20, 25, 8)]), .045, (-.15, .03, .015), 'food#f0c040', 'xy', b=.002)
    for x, y, z, r in ((-.075, .034, .05, .008), (-.1, .03, .035, .006), (-.09, .01, .028, .006)):
        ball(r, (x, y-.0, z+.01), 'food#d8a42a', seg=10, rows=7)
    lathe([(0, 0), (.042, 0), (.045, .006), (.045, .022), (.042, .028), (0, .028)], (.03, .045, .015), 'food#f4ecd8', 32)
    for i in range(4):
        box(.05, .035, .004, (-.09+i*.012, -.06, .016+i*.004), 'food#f4d868', (0, 10, 12), b=0)
    for i in range(20):
        a, k = i*2.4, i/20
        ball(.0095, (.11+.028*(1-k)*math.cos(a), -.045+.022*(1-k)*math.sin(a), .024+.03*k), 'gloss#5a2a6a', seg=10, rows=7)
    bottle([(.03, 0), (.036, .006), (.036, .16), (.032, .18), (.014, .215), (.0135, .27), (.016, .275)], 'liquid#5a1020', .6, at_=(.22, .06, 0), glass='gloss#1f3a28', seg=26); lathe([(.0365, .05), (.0365, .13)], (.22, .06, 0), 'paper', 26)
    lathe([(0, 0), (.034, .001), (.004, .008), (.004, .07), (.03, .095), (.038, .125), (.03, .16), (.0285, .16), (.0355, .125), (.028, .098), (0, .078)], (.23, -.05, 0), 'glass', 28); lathe([(0, .08), (.028, .1), (.034, .118), (0, .118)], (.23, -.05, 0), 'liquid#6a1024', 26)


@asset('food', 'bento-box-lunch', ML, 'japanese rice lunch')
def _():
    box(.232, .152, .008, (0, 0, .001), 'gloss#1c1a1c', b=0)
    for s in sides():
        box(.24, .005, .045, (0, s*.0775, 0), 'gloss#a82a24', b=.001); box(.005, .16, .045, (s*.1175, 0, 0), 'gloss#a82a24', b=.001)
    box(.004, .15, .04, (.01, 0, 0), 'gloss#a82a24', b=.001); box(.105, .004, .04, (.064, .005, 0), 'gloss#a82a24', b=.001)
    blob(.062, (-.052, 0, .012), 'food#f6f3ea', (.95, 1.15, .45), n=.05, freq=5); ball(.009, (-.052, 0, .042), 'gloss#c82a3a', seg=14, rows=9)
    for i in range(22):
        ball(.0014, (-.052+rand(-.03, .03), rand(-.045, .045), .0395-abs(rand(0, .003))), 'black', seg=5, rows=3)
    for i in range(4):
        with at(.03+i*.022, -.036, .024, (0, 0, 0)):
            cyl(.0165, .02, (0, 0, -.004), 'leaf#1f3a28', seg=22); cyl(.0148, .021, (0, 0, -.0035), 'food#f6f3ea', seg=22); cyl(.006, .022, (0, 0, -.003), 'gloss#f08030' if i % 2 else 'leaf#7ac04a', seg=14)
        with at(.03+i*.022, .03, .02):
            box(.018, .03, .016, (0, 0, -.006), 'food#f0c84a', b=.004)
    for i in range(3):
        ball(.013, (.032+i*.03, .061, .024), 'leaf#4f8a34' if i != 1 else 'gloss#d8322a', seg=12, rows=8)
    for s in sides():
        rod((-.12, -.1+s*.004, .004), (.12, -.1+s*.003, .004), .003, 'gloss#1c1a1c', .002, 7)


@asset('food', 'pancakes-berry-stack', ML, 'breakfast dessert syrup')
def _():
    z = plate(.13, 'ceramic#dce8ec')
    for i in range(5):
        with at(rand(-.005, .005), rand(-.005, .005), z+i*.0135, (rand(-2, 2), rand(-2, 2), 0)):
            lathe([(0, 0), (.066, .0), (.072, .006), (.066, .0125), (0, .013)], m='food#d8a45a', seg=34, sm=0); cyl(.064, .001, (0, 0, .0125), 'food#a8682a', seg=34)
    t = z+5*.0135
    box(.026, .026, .011, (0, 0, t), 'food#f8e480', (0, 0, 25), b=.003); lathe([(0, .002), (.03, .003), (.045, .001), (.04, -.001)], (0, 0, t), 'liquid#8a4212', 28, flute=(4, .2))
    for a in (10, 100, 215, 300):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        tube([tuple(d*.035+[0, 0, t+.001]), tuple(d*.068+[0, 0, t]), tuple(d*.0755+[0, 0, t-.02]), tuple(d*.0765+[0, 0, t-.045])], [.007, .006, .0045, .006], 'liquid#8a4212', 8)
    for i in range(11):
        a, r = i*2.4, .02+.014*(i % 3)
        ball(.0075, (r*math.cos(a), r*math.sin(a), t+.01), 'gloss#34408a' if i % 2 else 'gloss#c8203a', seg=11, rows=8)
    leaf(.02, .012, (0, 0, t+.016), 'leaf#5fa84a', (0, -25, 40), t=.0005); leaf(.02, .012, (0, 0, t+.016), 'leaf#5fa84a', (0, -25, 170), t=.0005)


# ---- fairground
FR = 'tycoon party-minigames open-world-crime-sandbox'
LC = ('#e8402a', '#f0b82a', '#2f8fd0', '#3fa85a', '#e86aa0', '#8a5ad0')


@asset('buildings', 'ferris-wheel', FR, 'fairground amusement ride')
def _():
    R = 7
    for s in sides():
        for q in sides():
            beam((s*1.5, q*3.6, 0), (s*1.0, 0, 8.6), .28, .28, 'white', (1, 0, 0))
        box(.5, 8, .3, (s*1.5, 0, 0), 'gunmetal')
    with node('wheel', 0, 0, 8.6):
        cyl(.45, 2.4, m='paint#e8402a', axis='x')
        for s in sides():
            torus(R, .1, (s*.75, 0, 0), 'paint#e8402a', axis='x', seg=48, seg2=7); torus(R*.62, .06, (s*.75, 0, 0), 'white', axis='x', seg=40, seg2=6)
            for i in ring(12, 0, 0, 'x'):
                rod((s*.75, 0, .3), (s*.75, 0, R), .06, 'white', seg=6)
                for k in range(3):
                    ball(.09, (s*.85, 0, 2.5+k*1.7), 'glow#ffe08a*1.4', seg=8, rows=5)
        for i in ring(12, 0, 0, 'x'):
            rod((-.75, 0, R), (.75, 0, R), .06, 'gunmetal', seg=7)
    for i in range(12):
        a = TAU*i/12
        with node(f'cabin_{i+1}', 0, -R*math.sin(a), 8.6+R*math.cos(a)):
            c = 'paint'+LC[i % 6]
            box(1.2, 1.3, .55, (0, 0, -1.6), c, b=.1); lathe([(0, .35), (.8, .0), (.78, -.05), (0, .0)][::-1], (0, 0, -.45), c, 8)
            for x in sides():
                rod((x*.5, 0, -1.1), (x*.5, 0, 0), .04, 'white', seg=6)
    box(4.5, 3, .5, (0, -5.6, 0), 'wood#8a6a4a')


@asset('buildings', 'carousel-horses', FR, 'fairground merry go round ride')
def _():
    cyl(3.2, .35, m='paint#a82a3a', seg=40); cyl(3.1, .06, (0, 0, .35), 'pine', seg=40)
    with node('platform', 0, 0, .41):
        lathe([(0, 0), (.6, 0), (.55, .3), (.5, 2.6), (.7, 2.9), (0, 2.9)], m='white', seg=16)
        for i in ring(8, .54):
            box(.03, .25, 1.6, (0, 0, .7), 'gold', b=.01)
        for k in range(16):
            a0, a1 = k*TAU/16, (k+1)*TAU/16
            sheet(lambda u, v: ((3.3-3.3*v)*math.cos(a0+(a1-a0)*u), (3.3-3.3*v)*math.sin(a0+(a1-a0)*u), 2.95+1.3*v**1.25), 2, 6, 'canvas'+('#c8302a' if k % 2 else '#f4ecd8'), .03)
            with at(rot=(0, 0, math.degrees((a0+a1)/2))):
                extr([(-.62, 0), (.62, 0), (.62, -.18), (0, -.42), (-.62, -.18)], .05, (3.26, 0, 2.98), 'paint#e8b83a', 'yz'); ball(.07, (3.32, 0, 2.6), 'glow#ffe08a*1.4', seg=10, rows=7)
        lathe([(0, 0), (.15, 0), (.1, .15), (.2, .3), (0, .55)], (0, 0, 4.2), 'gold', 14)
        for i in range(8):
            a = i*45
            h = .25*(i % 2)
            with at(rot=(0, 0, a)):
                with at(2.3, 0, h):
                    cyl(.03, 2.9-h, (0, 0, .0), 'gold', seg=10)
                    with at(rot=(0, 0, 180)):
                        w = ('#f4f0e6', '#d8a868', '#7a4a30', '#c8ccd0')[i % 4]
                        P = [((0, .3, .95), (0, -.28, .98), .17, .16, w), ((0, -.35, 1.05), (0, -.55, 1.35), .13, .08, w), ((0, -.55, 1.38), (0, -.8, 1.24), .09, .055, w)]
                        for s in sides():
                            P += [((s*.08, -.32, .9), (s*.09, -.55, .68), .06, .045, w), ((s*.09, -.55, .68), (s*.09, -.42, .5), .042, .035, w), ((s*.08, .35, .9), (s*.09, .5, .65), .075, .045, w), ((s*.09, .5, .65), (s*.09, .68, .5), .042, .035, w)]
                        sdf(P, .03, 30, 'gloss')
                        box(.36, .3, .06, (0, 0, 1.12), 'gloss'+LC[i % 6], b=.025); tube([(0, -.5, 1.48), (0, -.38, 1.3), (0, -.24, 1.14)], [.05, .06, .03], 'fur#5a3a2a', 7); tube([(0, .46, 1.0), (0, .66, .92), (0, .7, .6)], [.05, .06, .01], 'fur#5a3a2a', 7)


@asset('buildings', 'circus-tent-big-top', FR, 'fairground show marquee')
def _():
    n = 24
    for k in range(n):
        c = 'canvas#c8302a' if k % 2 else 'canvas#f4ecd8'
        a0, a1 = k*TAU/n, (k+1)*TAU/n
        def f(u, r, z):
            a = a0+(a1-a0)*u
            return r*math.cos(a), r*math.sin(a), z
        sheet(lambda u, v: f(u, 7-6.7*v, 3.4+5.0*v**1.7+.0), 2, 8, c, .05); sheet(lambda u, v: f(u, 6.8, 3.4*(1-v)), 2, 1, c, .05)
        am = (a0+a1)/2
        with at(rot=(0, 0, math.degrees(am))):
            extr([(-.9, 0), (.9, 0), (.55, -.45), (0, -.62), (-.55, -.45)], .06, (7.0, 0, 3.45), 'canvas#e8b83a', 'yz')
        if k % 2:
            rod((7*math.cos(a0), 7*math.sin(a0), 3.5), (8.6*math.cos(a0), 8.6*math.sin(a0), 0), .03, 'rope', seg=5)
    cyl(.12, 9.5, (0, 0, 0), 'white'); ball(.2, (0, 0, 9.6), 'gold'); sheet(lambda u, v: (1.6*u, .12*math.sin(u*7), 8.9+.6*v*(1-u)), 10, 2, 'cloth#2f6fb0', .02)
    with at(0, -7.2, 0):
        for s in sides():
            box(.35, .5, 3.4, (s*1.6, 0, 0), 'paint#2f4f9a'); ball(.24, (s*1.6, 0, 3.6), 'glow#ffe08a*1.3')
        box(3.6, .55, .9, (0, 0, 3.0), 'paint#2f4f9a'); text('CIRCUS', .5, (0, -.3, 3.2), 'gold'); box(2.8, .3, 2.9, (0, .3, 0), 'black')


@asset('buildings', 'roller-coaster-loop', FR, 'fairground amusement ride track')
def _():
    P = [(-9, 0, .8), (-6.5, 0, .8), (-3, .1, .9)]+[(3.2*math.sin(t), .2+1.2*t/TAU, 4.2-3.3*math.cos(t)) for t in np.linspace(.0, TAU, 18)][1:-1]+[(3, 1.4, .9), (6.5, 1.5, .8), (9, 1.5, .8)]
    Q = spline(P, 4)
    T = np.gradient(Q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]
    B = np.tile([0, 1., 0], (len(Q), 1)); B -= T*(B*T).sum(1)[:, None]; B /= np.linalg.norm(B, axis=1)[:, None]
    N = np.cross(T, B)
    N *= -1 if N[0][2] > 0 else 1
    for s in sides():
        tube(Q+B*s*.5, .08, 'paint#e8402a', 7, 0)
    tube(Q+N*.45, .16, 'paint#e8402a', 9, 0)
    for i in range(0, len(Q), 2):
        beam(tuple(Q[i]-B[i]*.5), tuple(Q[i]+B[i]*.5), .1, .06, 'gunmetal', tuple(N[i])); rod(tuple(Q[i]), tuple(Q[i]+N[i]*.45), .05, 'gunmetal', seg=5)
    for x in (-8.5, -5.5, 5.5, 8.5):
        cyl(.14, .5, (x, 0 if x < 0 else 1.5, 0), 'white')
    for s in sides():
        beam((s*4.6, 1.0, 0), (s*3.5, .9, 4.4), .25, .25, 'white', (0, 1, 0))
        beam((s*4.6, 1.0, 0), (s*1.3, .8, 7.7), .2, .2, 'white', (0, 1, 0))
    for k in range(3):
        i = 4+k*4
        with node(f'car_{k+1}', *(Q[i])):
            box(1.35, .95, .5, (0, 0, .08), 'gloss'+('#2f8fd0', '#f0b82a', '#f0b82a')[k], b=.12); box(.15, .8, .7, (-.45, 0, .3), 'black', b=.05); rod((.3, -.4, .75), (.3, .4, .75), .03, 'steel')


@asset('buildings', 'bumper-car', FR+' vehicular-combat car-soccer', 'fairground dodgem ride')
def _():
    c = 'gloss#2f6fd0'
    loft([[(1.0*math.cos(a)*(.95 if abs(math.sin(a)) > .7 else 1)*k*.68, 1.0*math.sin(a)*k*.95, z) for a in np.arange(28)*TAU/28] for z, k in ((.12, .9), (.25, 1), (.5, .98), (.62, .85))], c, soft=60)
    tube([(.7*math.cos(a), .97*math.sin(a), .22) for a in np.arange(28)*TAU/28], .09, 'rubber', 10, 0, True)
    box(.85, .75, .1, (0, .12, .6), 'black', b=.03); box(.8, .5, .15, (0, .25, .62), 'leather#e8e0cc', b=.05); box(.8, .16, .5, (0, .5, .6), 'leather#e8e0cc', (-12, 0, 0), b=.06)
    rod((0, -.35, .55), (0, -.15, .85), .025, 'steel'); torus(.15, .018, (0, -.15, .86), 'black', rot=(55, 0, 0), seg=22, seg2=6)
    for s in sides():
        cyl(.09, .06, (s*.33, -.88, .5), 'glow#fff4d0*1.2', axis='y'); extr([(-.8, 0), (-.2, .1), (.6, 0), (-.2, -.06)], .02, (s*.695, 0, .43), 'gloss#f0c030', 'yz')
    extr(star(5, .15, .06), .02, (0, -.62, .61), 'gloss#f0c030', 'xy'); rod((0, .72, .5), (0, .8, 2.6), .025, 'steel'); box(.1, .35, .02, (0, .8, 2.6), 'copper')


@asset('buildings', 'ticket-booth-striped', FR, 'fairground kiosk')
def _():
    for k in range(4):
        with at(rot=(0, 0, k*90)):
            for i in range(6):
                box(.27, .06, 1.05, (-.675+i*.27, -.8, .1), 'paint#c8302a' if i % 2 else 'white', b=.004)
    box(1.7, 1.7, .1, m='walnut'); box(1.8, 1.8, .07, (0, 0, 1.15), 'walnut')
    for x in sides():
        for y in sides():
            box(.09, .09, 1.1, (x*.8, y*.8, 1.2), 'white')
    box(1.5, .02, 1.05, (0, .8, 1.22), 'paint#c8302a'); box(1.75, .1, .4, (0, -.86, 2.2), 'paint#2f4f9a'); text('TICKETS', .22, (0, -.92, 2.29), 'gold')
    for k in range(8):
        a0, a1 = math.radians(k*45), math.radians(k*45+45)
        sheet(lambda u, v: (1.3*(1-v)*math.cos(a0+(a1-a0)*u), 1.3*(1-v)*math.sin(a0+(a1-a0)*u), 2.55+.85*v), 2, 4, 'canvas#c8302a' if k % 2 else 'canvas#f4ecd8', .03)
    ball(.09, (0, 0, 3.45), 'gold'); box(.3, .2, .12, (.4, -.6, 1.22), 'gunmetal')
    for i in range(3):
        box(.1, .05, .002, (-.4+i*.02, -.75, 1.222+i*.002), 'paper#f0c860', (0, 0, i*14), b=0)


@asset('buildings', 'high-striker-hammer', FR, 'fairground strength game bell')
def _():
    box(1.0, 1.2, .2, (0, -.2, 0), 'paint#2f4f9a', b=.03); cyl(.2, .1, (0, -.45, .2), 'rubber'); box(.45, .14, 3.8, (0, .2, .2), 'white'); box(.12, .02, 3.6, (0, .12, .3), 'black')
    for i in range(9):
        box(.13, .012, .28, (-.15, .125, .4+i*.4), 'paint'+LC[i % 6], b=0); box(.13, .012, .28, (.15, .125, .4+i*.4), 'paint'+LC[i % 6], b=0)
    with node('puck', 0, .1, 1.7):
        box(.16, .08, .14, m='gloss#e8402a', b=.02)
    extr(circ(.42, 24), .1, (0, .2, 4.3), 'paint#e8402a'); extr(star(8, .52, .4), .06, (0, .21, 4.3), 'gold'); lathe([(0, .12), (.06, .11), (.1, .02), (.16, -.02), (.15, -.03), (0, .0)], (0, .08, 4.28), 'gold', 24)
    for i in range(12):
        a = i*30
        ball(.035, (.36*math.cos(math.radians(a)), .13, 4.3+.36*math.sin(math.radians(a))), 'glow#fff0a0*1.5', seg=8, rows=6)
    with at(.75, -.5, 0, (0, -12, 0)):
        rod((0, 0, .15), (0, 0, 1.15), .022, 'oak'); cyl(.11, .34, (0, 0, .12), 'walnut', axis='x')
        for s in sides():
            torus(.11, .012, (s*.14, 0, .12), 'iron', axis='x', seg=22, seg2=6)


@asset('buildings', 'popcorn-cart', FR+' cooking-and-time-management', 'fairground food stall snack')
def _():
    r = 'paint#c42a2a'
    box(.9, .6, .7, (0, 0, .45), r, b=.02); box(.92, .02, .08, (0, -.305, 1.0), 'gold')
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.5, .1, .38):
            torus(.36, .022, m='gold', axis='x', seg=36, seg2=7); cyl(.05, .08, m='gold', axis='x')
            for i in ring(10, 0, 0, 'x'):
                rod((0, 0, .04), (0, 0, .35), .008, r, seg=5)
        rod((s*.3, -.22, 0), (s*.3, -.22, .46), .025, 'gold')
        for y in sides():
            box(.035, .035, .75, (s*.42, y*.27, 1.15), 'gold')
        beam((s*.35, .3, 1.0), (s*.35, .8, 1.1), .04, .04, 'walnut')
    rod((-.4, .8, 1.1), (.4, .8, 1.1), .02, 'walnut'); box(.8, .5, .7, (0, 0, 1.16), 'glass'); lathe([(0, 0), (.32, 0), (.26, .16), (.1, .26), (0, .27)], (0, 0, 1.17), 'food#f8ecc0', 26, flute=(7, .04))
    for i in range(80):
        a, k = i*2.4, math.sqrt(i/80)
        blob(.028, (.32*k*math.cos(a), .21*k*math.sin(a), 1.2+.25*(1-k*k)), 'food#fbf4dc' if i % 4 else 'food#f0d070', n=.25, freq=3, sub=1)
    cyl(.1, .1, (0, 0, 1.7), 'steel'); hip(1.0, .7, .35, (0, 0, 1.9), r, .06)
    for i in range(10):
        extr([(-.05, 0), (.05, 0), (0, -.1)], .01, (-.47+i*.105, -.415, 1.9), 'canvas#f4ecd8' if i % 2 else 'canvas#e8b83a')
    text('POPCORN', .13, (0, -.312, .75), 'white')


@asset('buildings', 'shooting-gallery-ducks', FR+' rail-shooter', 'fairground game stall')
def _():
    box(3.2, .5, 1.0, (0, -1.0, 0), 'paint#c8302a'); box(3.4, .7, .06, (0, -1.0, 1.0), 'walnut')
    for i in range(6):
        box(.26, .012, .9, (-1.35+i*.54, -1.256, .05), 'paint#f0c030', b=0)
    for s in sides():
        box(.12, 2.4, 2.9, (s*1.6, 0, 0), 'paint#2f4f9a')
    box(3.2, .08, 2.9, (0, 1.15, 0), 'paint#7ac0e8')
    for k in range(3):
        y, z = .35+k*.27, .85+k*.42
        P = [(-1.54, 0)]+[(x, z+.09*math.sin(x*9+k*2)) for x in np.linspace(-1.54, 1.54, 40)]+[(1.54, 0)]
        extr(P[::-1], .04, (0, y, 0), 'paint'+('#1f5a9a', '#2f7ab8', '#4a9ad0')[k], b=0)
        for i in range(4):
            with node(f'duck_{k*4+i+1}', -1.15+i*.72+.2*(k % 2), y+.045, z+.08):
                d = 'gloss#f0c82a'
                ball(.14, (0, 0, .06), d, s=(1.15, .3, .75), seg=18, rows=10); ball(.075, (-.12, 0, .2), d, s=(1, .5, 1), seg=14, rows=9); lathe([(.03, 0), (0, .07)], (-.18, 0, .19), 'gloss#e8702a', 8, (0, -90, 0)); ball(.012, (-.14, -.04, .22), 'black', seg=6, rows=5); torus(.05, .012, (0, -.045, .06), 'gloss#c8302a', axis='y', seg=18, seg2=5)
    for i in range(12):
        beam((-1.65+i*.3, -1.6, 2.65), (-1.65+i*.3, 1.2, 3.15), .3, .03, 'canvas#c8302a' if i % 2 else 'canvas#f4ecd8')
    for x in (-.8, .5):
        with at(x, -1.0, 1.1, (0, 0, 90)):
            gun(rec=(.16, .05, .034), barrel=(.3, .01), stock='wood', mag=None, guard=.12, fm='walnut', gripped=False)


@asset('buildings', 'balloon-stall-cart', FR+' virtual-pet', 'fairground vendor balloons')
def _():
    box(.8, .5, .5, (0, 0, .35), 'paint#3fa8b0', b=.03); box(.9, .6, .05, (0, 0, .85), 'walnut')
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.46, 0, .28):
            cartwheel(.28, .04, m='white', spokes=8, tyre='gunmetal')
        beam((s*.3, .25, .8), (s*.3, .75, .95), .035, .035, 'walnut')
    rod((-.32, .75, .95), (.32, .75, .95), .016, 'walnut'); rod((0, 0, .9), (0, 0, 1.3), .02, 'steel')
    for i in range(16):
        a, k = i*2.4, math.sqrt((i+.5)/16)
        x, y, z = .55*k*math.cos(a), .55*k*math.sin(a), 2.6-.5*k*k+.12*(i % 2)
        with at(x, y, z, (-18*y, 18*x, 0)):
            lathe([(0, -.2), (.03, -.18), (.13, -.03), (.145, .06), (.1, .16), (0, .195)], m='gloss'+LC[i % 6], seg=20, sm=3); lathe([(0, .0), (.018, 0), (.004, .02)], (0, 0, -.215), 'gloss'+LC[i % 6], 8)
        tube([(x, y, z-.2), (x*.4, y*.4, 1.75), (0, 0, 1.28)], .003, 'white', 4, 3)


# ---- medieval town
MD = 'open-world-rpg city-builder colony-sim base-building-rts'


@asset('buildings', 'blacksmith-forge', MD, 'medieval smithy workshop')
def _():
    box(6, 5, .2, m='stone'); box(2.8, 4.4, 2.6, (-1.4, .2, .2), 'stone#8f8a7e', b=.03); gable(6.0, 4.8, 1.9, (0, .1, 2.9), 'tile#5a4a42', None, .3, .12); extr([(-2.4, 0), (2.4, 0), (0, 1.85)], 2.8, (-1.4, .1, 2.8), 'wood#7a5230', 'yz')
    for y in (-2.0, 2.2):
        box(.2, .2, 2.7, (2.7, y, .2), 'walnut'); beam((2.7, y*.98, 2.2), (2.1, y*.98, 2.85), .1, .12, 'walnut', (0, 1, 0))
    beam((-2.9, -2.0, 2.85), (2.9, -2.0, 2.85), .16, .18, 'walnut'); beam((-2.9, 2.25, 2.85), (2.9, 2.25, 2.85), .16, .18, 'walnut')
    box(1.4, 1.2, .9, (.9, 1.4, .2), 'brick'); box(1.0, .8, .06, (.9, 1.35, 1.08), 'glow#ff6a1a*1.4')
    loft([[(x*w, y*d, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w, d in ((1.9, .8, .65), (2.6, .35, .35), (5.6, .3, .3))], 'brick', (.9, 1.5, 0), soft=5)
    for x in sides():
        box(.18, .3, 1.0, (.9+x*.6, 1.8, 1.0), 'brick')
    cyl(.28, .5, (1.6, -.3, .2), 'bark'); extr([(-.35, .28), (-.1, .22), (-.12, .12), (-.2, 0), (.2, 0), (.12, .12), (.1, .2), (.24, .22), (.24, .3), (-.35, .3)], .16, (1.6, -.3, .7), 'iron')
    lathe([(0, 0), (.3, 0), (.34, .5), (.3, .5), (.27, .05), (0, .05)], (2.2, .8, .2), 'oak', 18); cyl(.29, .02, (2.2, .8, .58), 'liquid', seg=18)
    door(1.0, 2.0, (-1.6, -2.0, .2)); window(.7, .7, (-2.4, -2.0, 1.2), lit='glow#ffb050*.7', frame='walnut')
    beam((-.4, -2.05, 2.5), (-.4, -2.8, 2.5), .06, .06, 'blackiron'); extr([(-.25, 0), (.0, -.06), (.28, 0), (.28, .1), (-.25, .1)], .05, (-.4, -2.6, 2.05), 'blackiron', 'yz')
    for s in sides():
        rod((-.4, -2.6+s*.15, 2.14), (-.4, -2.6+s*.15, 2.5), .008, 'blackiron', seg=5)


@asset('buildings', 'tavern-timbered-inn', MD+' dungeon-crawler', 'medieval pub inn')
def _():
    box(8.4, 6.4, .4, m='stone'); box(8, 6, 2.6, (0, 0, .4), 'stone#a39a88', b=.03)
    with at(0, 0, 0):
        timber(8.5, 6.5, 2.5, 3.0, nx=5, ny=4)
    gable(8.5, 6.5, 3.2, (0, 0, 5.5), 'tile#7a4634', 'plaster', .5, .14); door(1.3, 2.2, (0, -3.0, .4), panels=3)
    for x in (-2.8, -1.6, 1.6, 2.8):
        window(.8, 1.0, (x, -3.0, 1.3), frame='walnut', lit='glow#ffb050*.7')
    for x in (-3.4, -1.7, 0, 1.7, 3.4):
        window(.7, 1.0, (x, -3.31, 3.8), frame='walnut', lit='glow#ffb050*.7', t=.066)
    box(1.1, 1.1, 5.5, (3.0, 1.5, 4.0), 'stone#8f8a7e', b=.03); cyl(.2, .4, (3.0, 1.5, 9.5), 'terracotta')
    beam((-1.1, -3.05, 3.1), (-1.1, -4.1, 3.1), .08, .08, 'blackiron')
    with at(-1.1, -3.75, 2.2):
        box(.08, .75, .75, m='walnut', b=.03)
        for s in sides():
            cyl(.17, .02, (s*.05, -.05, .35), 'gold', axis='x', seg=20); box(.02, .28, .36, (s*.05, -.03, .18), 'gold', b=.01)
            rod((0, s*.3, .72), (0, s*.3, .9), .01, 'blackiron')
    for x in (-3.4, 3.2):
        with at(x, -3.7, 0):
            lathe([(0, 0), (.24, 0), (.31, .35), (.24, .7), (0, .7)], m='oak', seg=18, sm=2); torus(.29, .015, (0, 0, .18), 'iron', seg=22, seg2=5); torus(.29, .015, (0, 0, .52), 'iron', seg=22, seg2=5)
    box(1.5, .4, .06, (1.9, -3.8, .5), 'oak'); box(.1, .35, .5, (1.3, -3.8, 0), 'oak'); box(.1, .35, .5, (2.5, -3.8, 0), 'oak')


@asset('buildings', 'chapel-stone-small', MD+' walking-sim', 'medieval church')
def _():
    w = 'stone#b5ad9c'
    box(5.4, 9.4, .3, m='stone'); box(5, 9, 3.6, (0, 0, .3), w, b=.03)
    gable(9, 5, 3.0, (0, 0, 3.9), 'slate', w, .25, .14, (0, 0, 90))
    for s in sides():
        for i in range(4):
            y = -3.2+i*2.1
            box(.5, .5, 3.2, (s*2.6, y-1.02, .3), 'stone#a0988a', taper=(.6, 1), b=.03)
            with at(s*2.5, y, 1.4, (0, 0, s*90)):
                extr(np.vstack([[(-.35, 0), (.35, 0)], arc(.35, 0, 180, 10, 0, 1.1)]), .16, m='stone#c8c0b0'); extr(np.vstack([[(-.27, .08), (.27, .08)], arc(.27, 0, 180, 10, 0, 1.1)]), .2, m='glow#7a9ae0*.5')
    box(2.4, 2.4, 6.6, (0, -4.8, .3), w, b=.03); loft([[(x*k, y*k, z) for x, y in circ(1.4, 8, start=22.5)] for z, k in ((6.9, .82), (10.6, .02))], 'slate', (0, -4.8, 0), soft=5)
    with at(0, -4.8, 0):
        merlons(2.6, 2.6, 6.88, 5, .3, w)
    box(.09, .09, 1.0, (0, -4.8, 10.5), 'gold'); box(.55, .09, .09, (0, -4.8, 11.1), 'gold')
    with at(0, -6.0, .3):
        extr(np.vstack([[(-.75, 0), (.75, 0)], arc(.75, 0, 180, 14, 0, 1.6)]), .2, m='stone#c8c0b0'); extr(np.vstack([[(-.55, .02), (.55, .02)], arc(.55, 0, 180, 14, 0, 1.6)]), .26, m='walnut'); torus(.6, .1, (0, 0, 3.6), 'stone#c8c0b0', axis='y'); cyl(.55, .1, (0, 0, 3.6), 'glow#e07ab0*.5', axis='y', seg=24)
    for f in range(4):
        with at(0, -4.8, 5.0, (0, 0, 90*f)):
            extr(np.vstack([[(-.35, 0), (.35, 0)], arc(.35, 0, 180, 10, 0, .9)]), .1, (0, -1.2, 0), 'black')


@asset('buildings', 'market-hall-wooden', MD, 'medieval trade covered market')
def _():
    box(8, 5, .25, m='stone#a39a88')
    for i in range(4):
        for s in sides():
            x = -3.6+i*2.4
            box(.28, .28, 2.9, (x, s*2.1, .25), 'walnut'); box(.45, .45, .2, (x, s*2.1, .25), 'stone')
            for q in sides():
                if abs(x+q*.7) < 3.7:
                    beam((x, s*2.1, 2.4), (x+q*.75, s*2.1, 3.1), .12, .14, 'walnut', (0, 1, 0))
    for s in sides():
        beam((-3.9, s*2.1, 3.2), (3.9, s*2.1, 3.2), .24, .26, 'walnut'); beam((s*3.6, -2.2, 3.2), (s*3.6, 2.2, 3.2), .22, .24, 'walnut')
    gable(8, 4.8, 2.1, (0, 0, 3.3), 'tile#8a5238', 'oak', .45, .13); box(.9, .9, 1.0, (0, 0, 5.2), 'oak'); hip(.9, .9, .9, (0, 0, 6.2), 'tile#8a5238', .15)
    for x, y, c in ((-2.4, 0, '#c8302a'), (0, .3, '#e8a02a'), (2.4, 0, '#5a9a3a')):
        planks(1.6, .9, .06, 4, (x, y, 1.0), 'pine')
        for a in sides():
            box(.1, .8, .76, (x+a*.65, y, .25), 'pine')
        for i in range(12):
            ball(.11, (x-.55+(i % 6)*.22, y-.2+(i//6)*.3, 1.16), 'gloss'+c, seg=10, rows=7)


@asset('buildings', 'gatehouse-town', MD+' tower-defense', 'medieval castle gate wall')
def _():
    w = 'stone#9d978a'
    for s in sides():
        cyl(1.5, 7.2, (s*3.0, 0, 0), w, seg=18, b=.05); cyl(1.7, .4, (s*3.0, 0, 7.2), 'stone#7f7a70', seg=18)
        with at(s*3.0, 0, 0):
            for i in ring(9, 1.5):
                box(.35, .55, .55, (0, 0, 7.6), w, b=.03)
            lathe([(1.45, 0), (0, 2.6)], (0, 0, 7.7), 'tile#4a5a70', 18); rod((0, 0, 10.2), (0, 0, 11.4), .04, 'walnut'); sheet(lambda u, v: (.9*u, .06*math.sin(u*7), 10.85+.45*v), 8, 2, 'cloth#b8302a', .015)
            for z in (2.4, 4.8):
                box(.18, .3, .9, (0, -1.45, z), 'black')
    carve(lambda: box(4, 2.4, 6.0, m=w, b=.04), lambda: extr(np.vstack([[(-1.2, -.5), (1.2, -.5)], arc(1.2, 0, 180, 16, 0, 2.3)]), 4, m='stone#7f7a70'))
    for i in range(11):
        a = 180*(i+.5)/11
        with at(0, -1.22, 2.3, (0, 90-a, 0)):
            box(.36, .16, .42, (0, 0, 1.18), 'stone#b8b0a0', b=.02)
    with node('portcullis', 0, -.6, 1.3):
        for i in range(8):
            box(.08, .08, 2.6, (-1.05+i*.3, 0, 0), 'blackiron')
        for i in range(6):
            box(2.3, .1, .07, (0, 0, .15+i*.42), 'blackiron')
    for i in range(5):
        for s in sides():
            box(.45, .35, .5, (-1.6+i*.8, s*1.05, 6.0), w, b=.03)
    extr(np.vstack([[(-.45, 1.0), (-.45, .4)], [(0, 0)], [(.45, .4), (.45, 1.0)]]), .08, (0, -1.24, 4.1), 'paint#b8302a'); extr(star(4, .28, .09), .1, (0, -1.25, 4.65), 'gold')


@asset('buildings', 'thatched-hut-round', MD+' survival-crafting', 'village primitive house')
def _():
    lathe([(0, 0), (2.0, 0), (2.05, .3), (0, .3)], m='stone', seg=22); cyl(1.85, 2.0, (0, 0, .3), 'plaster#c8a880', seg=26)
    for i in ring(13, 1.87, 14):
        rod((0, 0, .3), (0, 0, 2.3), .06, 'bark', seg=7)
    for k, (r, z, r2, h) in enumerate(((2.7, 1.9, 1.7, 1.15), (1.95, 2.75, .95, 1.1), (1.15, 3.6, 0, 1.2))):
        lathe([(r*.86, -.12), (r, 0), (r*.985, .1), (r2, h), (0, h)], (0, 0, z), 'straw#b8954f', 32, flute=(32, .015))
    tube([(0, 0, 4.7), (0, 0, 5.0), (.05, 0, 5.2)], [.2, .1, .02], 'straw#8a6a34', 9); torus(.2, .04, (0, 0, 4.72), 'rope')
    box(.95, .3, 1.75, (0, -1.8, .3), 'walnut'); sheet(lambda u, v: ((u-.5)*.85, -1.97+.03*math.sin(u*16), .32+1.6*v), 20, 2, 'cloth#a85a34', .02)
    for s in sides():
        lathe([(0, 0), (.16, 0), (.24, .2), (.15, .42), (.17, .48), (0, .46)], (s*1.3, -2.1, 0), 'terracotta', 18, sm=2)


@asset('buildings', 'watermill-stone', MD+' farming-sim factory-automation', 'medieval mill river')
def _():
    box(5.4, 4.4, .5, m='stone'); box(5, 4, 2.8, (0, 0, .5), 'stone#a39a88', b=.03)
    timber(5.2, 4.2, 2.0, 3.3, nx=4, ny=3)
    gable(5.2, 4.2, 2.4, (0, 0, 5.3), 'tile#6a4a3a', 'plaster', .4, .13); door(1.0, 2.0, (-1.2, -2.0, .5)); window(.8, .9, (.9, -2.0, 1.5), frame='walnut', lit='glow#ffb050*.5'); window(.8, .9, (0, -2.12, 3.9), frame='walnut')
    with node('water_wheel', 3.2, 0, 1.7):
        for s in sides():
            pipe(1.9, 1.65, .08, (s*.38, 0, 0), 'walnut', 32, axis='x')
            for i in ring(8, 0, 0, 'x'):
                box(.08, .12, 1.7, (s*.38, 0, 0), 'walnut')
        for i in ring(16, 0, 0, 'x'):
            box(.78, .05, .45, (0, 0, 1.5), 'oak', (24, 0, 0))
        cyl(.16, 1.6, m='walnut', axis='x')
    box(1.6, 8.0, .12, (3.3, 0, -.05), 'soil'); sheet(lambda u, v: (2.7+1.2*u, -4+8*v, .16+.02*math.sin(v*20+u*5)), 6, 24, 'liquid#5fa8c0', .04)
    for i in range(16):
        s = -1 if i % 2 else 1
        rock(rand(.3, .5), rand(.3, .5), rand(.25, .4), (3.3+s*.8, -3.8+i*.5, 0), 'stone', sub=2) if not (s < 0 and abs(-3.8+i*.5) < 2.3) else None


@asset('buildings', 'siege-workshop-yard', MD+' grand-strategy', 'medieval military workshop')
def _():
    box(7, 5, .12, m='soil'); box(3.4, 3.0, 2.4, (-1.6, .8, .1), 'wood#7a5230'); gable(3.4, 3.0, 1.4, (-1.6, .8, 2.5), 'straw#a88a4a', 'wood#7a5230', .35, .16); door(1.2, 1.9, (-1.6, -.7, .1), panels=1)
    with at(1.9, 0, .12):
        for s in sides():
            beam((s*.55, -1.5, .3), (s*.55, 1.5, .3), .14, .18, 'oak'); beam((s*.55, .4, .3), (s*.35, -.1, 1.7), .12, .12, 'oak', (0, 1, 0)); beam((s*.55, -.7, .3), (s*.35, -.1, 1.7), .12, .12, 'oak', (0, 1, 0))
            for y in (-1.1, 1.1):
                with at(s*.75, y, .3):
                    cartwheel(.3, .07)
        for y in (-1.4, 0, 1.4):
            box(1.1, .14, .14, (0, y, .24), 'oak')
        rod((-.4, -.1, 1.7), (.4, -.1, 1.7), .06, 'iron')
        with node('arm', 1.9, -.1, 1.82, (-28, 0, 0)):
            beam((0, -.7, 0), (0, 1.9, 0), .12, .14, 'walnut'); box(.5, .5, .5, (0, -.85, -.6), 'stone'); ball(.16, (0, 1.95, .12), 'stone')
    for i in range(6):
        with at(-3.0+i*.05, -1.8, .22+.2*(i//3), (0, 0, 0)):
            cyl(.1, 2.2, (.4+.0, -.3+(i % 3)*.21, 0), 'bark', axis='x', seg=10)
    for i in range(7):
        ball(.17, (.3+(i % 3)*.3+.15*(i//3 % 2), 1.6+.28*((i//3) % 2), .27+(.26 if i > 5 else 0)), 'stone', seg=12, rows=8)


@asset('buildings', 'granary-raised', MD+' farming-sim', 'medieval food storage barn')
def _():
    for x in (-1.5, 0, 1.5):
        for y in (-1.2, 1.2):
            lathe([(0, 0), (.28, 0), (.2, .75), (.38, .8), (.36, .95), (0, .95)], (x, y, 0), 'stone', 12)
    box(4.2, 3.4, .2, (0, 0, .95), 'walnut')
    for f in range(4):
        with at(0, 0, 1.15, (0, 0, f*90)):
            w, d = (3.9, 3.1) if f % 2 == 0 else (3.1, 3.9)
            for i in range(9):
                box(w, .1, .235, (0, -d/2, i*.245), 'wood#8a6238', grain='x')
    box(3.8, 3.0, 2.2, (0, 0, 1.15), 'wood#5a3c22')
    for x in sides():
        for y in sides():
            box(.2, .2, 2.25, (x*1.95, y*1.55, 1.15), 'walnut')
    gable(3.9, 3.1, 1.9, (0, 0, 3.35), 'straw#b8954f', 'wood#8a6238', .5, .22); box(1.1, .14, 1.6, (0, -1.6, 1.2), 'walnut')
    for z in (1.5, 2.4):
        box(1.0, .06, .08, (0, -1.68, z), 'iron')
    for s in sides():
        beam((s*.28, -2.6, 0), (s*.28, -1.75, 1.15), .07, .07, 'oak')
    for i in range(5):
        beam((-.3, -2.5+i*.17, .15+i*.22), (.3, -2.5+i*.17, .15+i*.22), .06, .05, 'oak')
    lathe([(0, 0), (.25, 0), (.3, .1), (.26, .5), (.1, .62), (.14, .72), (0, .72)], (1.5, -2.1, 0), 'canvas#b89a62', 20, sm=2)


@asset('buildings', 'well-roofed-stone', MD+' life-sim', 'village water well')
def _():
    for k in range(4):
        for i in ring(12, .78, 15*(k % 2)):
            box(.26, .4, .21, (0, 0, k*.215), 'stone'+pick('#8d8a83', '#9a958a', '#7f7c75'), b=.025)
    cyl(.68, .02, (0, 0, .35), 'liquid#2f5a7a', seg=24); pipe(.95, .63, .1, (0, 0, .86), 'stone#a39e92')
    for s in sides():
        box(.12, .12, 1.6, (s*.85, 0, .9), 'walnut')
    with node('winch', 0, 0, 1.75):
        cyl(.09, 1.6, m='oak', axis='x'); tube([(.87, 0, 0), (1.0, 0, 0), (1.0, 0, .25), (1.18, 0, .25)], .02, 'blackiron', 7, 0)
        for i in range(8):
            torus(.1, .014, (-.12+i*.03, 0, 0), 'rope', axis='x', seg=16, seg2=5)
    rod((0, -.09, 1.75), (0, -.09, 1.3), .012, 'rope'); lathe([(0, 0), (.13, 0), (.17, .26), (.15, .26), (.12, .03), (0, .03)], (0, -.09, 1.0), 'oak', 16); tube([(-.16, -.09, 1.25), (0, -.09, 1.36), (.16, -.09, 1.25)], .008, 'iron', 6)
    gable(1.9, 1.6, .7, (0, 0, 2.45), 'tile#7a4634', 'walnut', .15, .08)
