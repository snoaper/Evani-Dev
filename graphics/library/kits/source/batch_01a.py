"""Batch 1: fantasy and science fiction."""
from shapes import *  # noqa: F401,F403


# ---- fantasy
@asset('fantasy', 'knight-longsword', RPG, 'weapon melee blade')
def _():
    blade([(.026, 0), (.024, .5), (.021, .8), (.012, .9), (0, .95)], .009, at_=(0, 0, .26))
    box(.012, .0105, .5, (0, 0, .27), 'darksteel', b=.002)
    box(.2, .022, .022, (0, 0, .24), 'brass', b=.006)
    for s in sides():
        ball(.017, (s*.105, 0, .251), 'brass', seg=12, rows=8)
    grip(.0145, .17, (0, 0, .07))
    lathe([(0, 0), (.014, 0), (.028, .014), (.03, .03), (.02, .048), (.012, .06), (0, .06)], (0, 0, .012), 'brass', 16)
    ball(.011, (0, -.027, .042), 'gem', s=(1, .6, 1))


@asset('fantasy', 'battle-axe-double', RPG, 'weapon melee two-handed')
def _():
    tube([(0, 0, 0), (0, 0, .5), (0, 0, 1.1)], [.017, .015, .018], 'walnut', 10)
    grip(.02, .22, (0, 0, .12), 'leather#3e2a1c', 11)
    cyl(.022, .05, (0, 0, 0), 'iron')
    for s in sides():
        o = np.array([(0, -.06), (.08, -.05), (.15, -.15), (.2, -.07), (.215, 0), (.2, .07), (.15, .15), (.08, .05), (0, .06)])
        extr(o*[s, 1], .014, (s*.012, 0, .93), 'steel', b=.005)
        extr(o*[s*.62, .5], .024, (s*.02, 0, .93), 'blackiron', b=.004)
    cyl(.031, .14, (0, 0, .86), 'blackiron', seg=12)
    blade([(.02, 0), (.014, .08), (0, .14)], .02, 'steel', (0, 0, 1.09))


@asset('fantasy', 'round-shield-viking', RPG, 'armour defence')
def _():
    with at(0, 0, .42, (90, 0, 0)):
        for i in range(7):
            x0, x1 = -.418+i*.1194, -.418+(i+1)*.1194-.004
            xs = np.linspace(x0, x1, 5)
            h = np.sqrt(np.maximum(.42**2-xs**2, .0004))
            extr(np.vstack([np.c_[xs, -h], np.c_[xs, h][::-1]]), .016, (0, 0, 0), 'wood#8f2f28' if i % 2 else 'wood#d2b27c', 'xy', grain='y')
        torus(.42, .014, (0, 0, .008), 'iron', seg=40, seg2=8)
        ball(.1, (0, 0, .01), 'steel', s=(1, 1, .8), lo=0, seg=24)
        pipe(.125, .095, .012, (0, 0, .014), 'iron')
        for i in ring(8, .112):
            ball(.008, (0, 0, .026), 'brass', seg=8, rows=5)
        for i in ring(14, .42):
            box(.05, .03, .012, (-.02, 0, .013), 'iron')
        box(.7, .05, .02, (0, 0, -.02), 'oak')
        tube([(0, -.06, -.02), (0, -.03, -.06), (0, .03, -.06), (0, .06, -.02)], .012, 'leather')


@asset('fantasy', 'recurve-bow', RPG+' 3d-action-adventure', 'weapon ranged archery')
def _():
    p = [(.12, 0, .02), (.05, 0, .1), (0, 0, .3), (.03, 0, .55), (.05, 0, .7), (.03, 0, .85), (0, 0, 1.1), (.05, 0, 1.3), (.12, 0, 1.38)]
    tube(p, [.006, .009, .014, .017, .02, .017, .014, .009, .006], 'walnut', 8, 6, flat=1.5)
    grip(.024, .16, (.047, 0, .62), 'leather#7a2f22', 8)
    rod((.115, 0, .03), (.115, 0, 1.37), .0018, 'paper', seg=6)
    for z in (.08, 1.32):
        torus(.011, .004, (.07, 0, z), 'gold', (0, 30 if z < 1 else -30, 0), 12, 6)
    for z in (.36, .42, .98, 1.04):
        cyl(.0185, .012, (.005, 0, z), 'gold', seg=12)


@asset('fantasy', 'wizard-staff-crystal', RPG+' mmorpg-lite', 'magic weapon caster')
def _():
    w = 'wood#5b4028'
    tube([(0, 0, 0), (.01, 0, .5), (-.012, .008, .9), (0, 0, 1.45)], [.016, .02, .018, .026], w, 9, 8)
    for i in ring(4, .018):
        tube([(0, 0, 1.42), (.07, .02, 1.5), (.075, .03, 1.62), (.015, .02, 1.73)], [.013, .011, .008, .002], w, 7)
    crystal(.042, .2, (0, 0, 1.47), 'glow#4fd2ff')
    crystal(.02, .1, (.03, 0, 1.45), 'gem#2f8fe0', (0, 28, 0))
    for z in (.62, .68, 1.38):
        torus(.024, .005, (0, 0, z), 'gold', seg=16, seg2=6)
    tube([(.02, -.022, 1.36), (.05, -.05, 1.25), (.045, -.05, 1.12)], .004, 'cloth#6a3aa0', 5)
    leaf(.12, .05, (.045, -.05, 1.14), 'cloth#6a3aa0', (0, 85, 20), t=.002)


@asset('fantasy', 'treasure-chest-ironbound', RPG+' action-roguelite', 'loot container opens')
def _():
    planks(.86, .5, .03, 5, (0, 0, .03), 'oak')
    for s in sides():
        for i in range(3):
            box(.86, .03, .135, (0, s*.235, .04+i*.14), 'oak', grain='x')
            box(.03, .44, .135, (s*.415, 0, .04+i*.14), 'oak', grain='y')
        for x in (-.3, 0, .3):
            box(.055, .014, .455, (x, s*.256, .015), 'blackiron')
            studs([(x, s*.262, z) for z in (.09, .23, .38)], .011, 'iron')
        for y in sides():
            box(.05, .05, .46, (s*.42, y*.24, 0), 'blackiron')
        torus(.055, .009, (s*.45, 0, .25), 'iron', axis='x', seg=18, seg2=6)
        box(.02, .05, .05, (s*.436, 0, .3), 'iron')
    with node('lid', 0, .25, .465):
        with at(0, -.25, 0):
            a = np.radians(np.linspace(0, 180, 8))
            for i in range(7):
                q = [(.25*math.cos(t), .2*math.sin(t)) for t in (a[i], a[i+1])]
                q += [(.215*math.cos(t), .17*math.sin(t)) for t in (a[i+1], a[i])]
                extr(q, .86, (0, 0, 0), 'oak', 'yz', b=.003)
            for x in sides():
                extr([(.21*math.cos(t), .165*math.sin(t)) for t in a], .03, (x*.4, 0, 0), 'oak', 'yz')
            for x in (-.3, 0, .3):
                o = [(.258*math.cos(t), .21*math.sin(t)) for t in a]
                extr(o+[(.24*math.cos(t), .19*math.sin(t)) for t in a[::-1]], .055, (x, 0, 0), 'blackiron', 'yz', b=.002)
                studs([(x, .258*math.cos(t), .21*math.sin(t)) for t in a[1:-1]], .009, 'iron')
            box(.1, .02, .12, (0, -.266, -.07), 'brass')
            cyl(.014, .008, (0, -.279, -.01), 'black', axis='y', seg=12)


@asset('fantasy', 'health-potion-round', RPG+' action-roguelite', 'consumable flask red')
def _():
    lathe([(0, 0), (.035, 0), (.058, .02), (.066, .05), (.055, .085), (.025, .108), (.018, .12), (.018, .145), (.024, .15), (.02, .155), (.014, .15)],
          m='glass#f2c9c9', seg=28, sm=4)
    lathe([(0, .004), (.032, .004), (.054, .022), (.0615, .05), (.054, .078), (0, .078)], m='liquid#d3202c', seg=24)
    cyl(.0145, .035, (0, 0, .137), 'wood#c49a68', r2=.017, seg=14)
    torus(.0205, .004, (0, 0, .122), 'rope', seg=18, seg2=6)
    extr([(-.018, -.014), (.018, -.014), (.018, .01), (0, .02), (-.018, .01)], .002, (.022, -.052, .1), 'paper', rot=(-30, 8, 10))
    for x, z, r in ((-.02, .05, .005), (.01, .035, .004), (.02, .06, .006)):
        ball(r, (x, -.045, z), 'glow#ff8d86', seg=8, rows=6)


@asset('fantasy', 'spellbook-lectern', RPG+' escape-room-and-hidden-object', 'open book magic tome stand')
def _():
    lathe([(0, 0), (.22, 0), (.22, .03), (.17, .05), (.09, .09), (.05, .14), (.045, .5), (.06, .56), (.045, .62), (.05, .85), (.09, .95), (0, .95)],
          m='walnut', seg=20)
    for i in ring(3, .2, 30):
        ball(.04, (0, 0, .02), 'walnut', seg=12, rows=8)
    with at(0, 0, 1.0, (35, 0, 0)):
        box(.62, .44, .025, (0, 0, 0), 'walnut')
        box(.62, .025, .04, (0, -.21, .02), 'walnut')
        box(.54, .36, .012, (0, .01, .025), 'leather#5a1f3c')

        def page(x):
            return .045+.035*math.sin(x/.245*2.6)*(1-.4*x/.245)
        for s in sides():
            sheet(lambda u, v: (s*(.005+.245*u), -.16+.34*v, page(.245*u)), 10, 1, 'paper', .022)
            for i in range(8):
                w = rand(.12, .19)
                y = .14-i*.036
                sheet(lambda u, v: (s*(.12-w/2+w*u), y+.007*v, page(.115-w/2+w*u)+.0118), 6, 1, 'cloth#3a2a22', 0)
        box(.015, .42, .003, (.01, -.05, .058), 'cloth#c02a3a')


@asset('fantasy', 'stone-rune-altar', RPG+' god-game', 'shrine ritual')
def _():
    for w, d, z in ((1.9, 1.2, 0), (1.6, .95, .14)):
        box(w, d, .14, (0, 0, z), 'stone', b=.025)
    for x in sides():
        box(.34, .62, .52, (x*.46, 0, .28), 'granite', b=.03, taper=.88)
        for z in (.36, .5, .64):
            box(.12, .01, .025, (x*.46, -.3+(z-.28)*.07, z), 'glow#38e0c0', b=.003)
            box(.025, .012, .1, (x*.46+rand(-.05, .05), -.296+(z-.28)*.07, z-.03), 'glow#38e0c0', b=.003)
    box(1.5, .82, .13, (0, 0, .8), 'stone#9c988e', b=.03)
    torus(.23, .012, (0, 0, .932), 'glow#38e0c0', seg=36, seg2=6)
    for i in ring(6, .23):
        box(.09, .014, .006, (-.06, 0, .93), 'glow#38e0c0', b=.002)
    cup(.13, .09, .02, (0, 0, .93), 'bronze', r2=.17)
    for x, y in ((-.62, .25), (-.55, -.24), (.63, -.2)):
        h = rand(.08, .16)
        cyl(.03, h, (x, y, .93), 'wax', seg=12, r2=.026)
        flame(.05, .012, (x, y, .93+h), 1)


@asset('fantasy', 'goblin-raider', RPG+' tower-defense', 'enemy creature character')
def _():
    g, d = '#6f9a3d', '#4d702b'
    sdf([((0, 0, .5), None, (.15, .12, .16), 0, g), ((0, -.02, .36), None, (.14, .12, .1), 0, g), ((0, -.05, .82), None, (.17, .15, .14), 0, g),
         ((0, -.2, .79), (0, -.27, .75), .035, .02, d), ((0, -.1, .72), None, (.11, .09, .06), 0, g)]
        + [q for s in sides() for q in (
            ((s*.13, -.02, .84), (s*.36, .04, .93), .05, .012, d), ((s*.15, 0, .6), (s*.26, -.05, .42), .045, .035, g),
            ((s*.26, -.05, .42), (s*.27, -.2, .36), .035, .04, g), ((s*.09, 0, .33), (s*.11, -.03, .18), .06, .04, g),
            ((s*.11, -.03, .18), (s*.11, 0, .05), .04, .035, g), ((s*.11, 0, .035), (s*.12, -.12, .03), .04, .035, d))], .028, 62)
    eyes(.07, -.19, .86, .024, 'gloss#1a1208', 'gloss#ffd84a')
    for x in (-.045, .04):
        lathe([(.009, 0), (.007, .02), (0, .04)], (x, -.185, .705), 'bone', 8)
    lathe([(.165, 0), (.2, .02), (.2, .17), (.165, .19)], (0, 0, .28), 'leather', 27, flute=(9, .04))
    torus(.158, .017, (0, 0, .46), 'leather#3a2416', seg=20, seg2=6)
    box(.05, .02, .05, (0, -.165, .44), 'brass')
    with at(.27, -.21, .37, (75, 0, 0)):
        cyl(.014, .16, (0, 0, -.08), 'walnut')
        extr([(-.02, 0), (.025, 0), (.04, .15), (.02, .3), (-.012, .22), (-.005, .12)], .009, (0, 0, .08), 'iron')


# ---- sci-fi
@asset('scifi', 'plasma-rifle', SCI+' cover-shooter', 'weapon energy gun')
def _():
    with at(0, 0, .25):
        extr([(-.24, 0), (-.2, -.045), (.1, -.05), (.36, -.02), (.32, .05), (.05, .07), (-.2, .05)], .055, (0, 0, 0), 'paint#e3e6ea', 'yz', b=.012)
        box(.062, .3, .035, (0, .06, .0), 'black')
        cyl(.018, .3, (0, -.33, .012), 'gunmetal', axis='y')
        for i in range(5):
            torus(.026, .006, (0, -.27-i*.035, .012), 'glow#39e6ff', axis='y', seg=18, seg2=6)
        for s in sides():
            box(.012, .3, .03, (s*.036, -.33, -.004), 'gunmetal')
        pipe(.03, .017, .05, (0, -.49, .012), 'black', axis='y')
        box(.034, .06, .13, (0, .12, -.16), 'black', (-15, 0, 0), taper=1.1)
        torus(.035, .005, (0, .04, -.07), 'black', axis='x', seg=16, seg2=6)
        box(.04, .09, .12, (0, -.08, -.15), 'gunmetal', (8, 0, 0))
        box(.044, .05, .02, (0, -.075, -.12), 'glow#39e6ff')
        box(.045, .16, .11, (0, .38, -.07), 'black', b=.015)
        with at(0, -.02, .095):
            cyl(.02, .13, (0, 0, .02), 'black', axis='y')
            cyl(.0165, .134, (0, 0, .02), 'gloss#ff8a3a', axis='y')
            box(.014, .06, .03, (0, 0, -.03), 'black')


@asset('scifi', 'supply-crate-armoured', SCI, 'container loot')
def _():
    box(1.1, .72, .6, (0, 0, .06), 'enamel#5b6b78', b=.05)
    for x in sides():
        for y in sides():
            box(.16, .16, .2, (x*.5, y*.31, 0), 'gunmetal', b=.02)
            box(.16, .16, .16, (x*.5, y*.31, .55), 'gunmetal', b=.02)
        box(.03, .4, .3, (x*.555, 0, .2), 'gunmetal')
        tube([(x*.57, -.1, .36), (x*.61, -.09, .36), (x*.61, .09, .36), (x*.57, .1, .36)], .012, 'black', sm=0)
    box(.86, .03, .1, (0, -.355, .44), 'paint#f0a020')
    box(.6, .03, .22, (0, -.355, .16), 'gunmetal')
    for i in range(4):
        box(.1, .02, .16, (-.21+i*.14, -.372, .19), 'enamel#5b6b78')
    box(.2, .025, .08, (.22, -.372, .45), 'black')
    for i in range(3):
        box(.036, .01, .036, (.165+i*.055, -.386, .472), ('glow#35ff7a', 'glow#35ff7a', 'glow#ff4a3a')[i])
    for x in (-.28, 0, .28):
        box(.14, .66, .025, (x, 0, .655), 'gunmetal')


@asset('scifi', 'command-console', SCI+' social-deduction', 'terminal computer bridge')
def _():
    extr([(-.4, 0), (.3, 0), (.34, .7), (.1, .78), (-.36, .62)], 1.5, (0, 0, 0), 'paint#d5dae0', 'yz', b=.03)
    box(1.3, .4, .06, (0, -.46, .02), 'gunmetal')
    with at(0, -.14, .7, (19, 0, 0)):
        box(1.36, .42, .025, (0, .02, .0), 'black')
        for i in range(3):
            box(.36, .2, .012, (-.44+i*.44, .1, .02), 'screen#37b8ff' if i != 1 else 'screen#5affb0')
        for r in range(2):
            for c in range(14):
                box(.05, .045, .016, (-.59+c*.09, -.06-r*.065, .02), pick('plastic#5a6068', 'plastic#5a6068', 'glow#ffb23a', 'glow#ff5545', 'glow#46e0ff'), b=.005)
    box(.14, .08, .34, (0, .24, .7), 'gunmetal')
    with at(0, -.7, .92):
        for r, w, z, h, m, t in ((1.0, 38, 0, .5, 'black', .045), (.968, 35, .035, .43, 'screen#1f7fd0', .01)):
            sheet(lambda u, v: (r*math.sin(math.radians(-w+2*w*u)), r*math.cos(math.radians(-w+2*w*u)), z+h*v), 12, 1, m, t)
        for i in range(5):
            sheet(lambda u, v: (.96*math.sin(math.radians(-28+i*13+9*u)), .96*math.cos(math.radians(-28+i*13+9*u)), .1+(.12+.05*(i % 3))*v), 2, 1, 'glow#8fe6ff', .002)
    for s in sides():
        box(.05, .56, .1, (s*.735, -.02, .1), 'glow#37b8ff', b=.01)


@asset('scifi', 'cryo-pod', SCI+' survival-horror', 'sleep chamber capsule')
def _():
    lathe([(0, 0), (.62, 0), (.64, .05), (.6, .2), (.5, .26), (0, .26)], m='gunmetal', seg=32)
    lathe([(0, 2.1), (.5, 2.1), (.58, 2.16), (.52, 2.34), (.3, 2.42), (0, 2.42)], m='paint#dfe5ea', seg=32)

    def band(r, r2, a0, a1, n=18):
        return np.vstack([arc(r, a0, a1, n), arc(r2, a1, a0, n)])
    extr(band(.5, .42, -20, 200), 1.86, (0, .05, .25), 'paint#dfe5ea', 'xy', b=.02)
    with node('door', -.47, -.13, .28):
        with at(.47, .18, 0):
            extr(band(.5, .47, 203, 337, 14), 1.79, (0, 0, .005), 'glass#8fe6ff', 'xy', b=0)
            for z in (0, 1.74):
                extr(band(.515, .46, 202, 338, 14), .07, (0, 0, z), 'gunmetal', 'xy')
    box(.44, .1, 1.5, (0, .36, .42), 'cloth#3b4a58', b=.04)
    ball(.12, (0, .28, 1.75), 'cloth#526577', s=(1.3, .5, .8))
    for s in sides():
        tube([(s*.5, .25, .2), (s*.62, .32, .5), (s*.6, .34, 1.6), (s*.45, .3, 2.2)], .035, 'rubber')
        box(.03, .05, 1.7, (s*.485, -.08, .33), 'glow#5fdcff')
    box(.3, .05, .12, (0, -.6, .1), 'black', (-15, 0, 0))
    box(.24, .01, .07, (0, -.633, .125), 'screen#5affb0', (-15, 0, 0))


@asset('scifi', 'hover-drone-scout', SCI+' rail-shooter', 'robot flying camera')
def _():
    ball(.17, (0, 0, 0), 'paint#e6e9ec', s=(1, 1.1, .8), seg=28, rows=18)
    torus(.172, .016, (0, 0, 0), 'gunmetal', seg=32, seg2=8)
    cyl(.085, .05, (0, -.165, .01), 'black', axis='y')
    ball(.066, (0, -.18, .01), 'glow#ff4a30', s=(1, .5, 1))
    torus(.075, .008, (0, -.19, .01), 'steel', axis='y', seg=24, seg2=6)
    for s in sides():
        box(.16, .05, .03, (s*.23, .03, .0), 'gunmetal', (0, -s*12, 0))
        with at(s*.38, .03, .04, (0, -s*12, 0)):
            pipe(.12, .1, .06, (0, 0, -.03), 'paint#e6e9ec', 28)
            for i in ring(5):
                box(.1, .028, .006, (.05, 0, 0), 'black', (25, 0, 0))
            cyl(.022, .05, (0, 0, -.025), 'gunmetal')
            torus(.11, .005, (0, 0, -.034), 'glow#4ad8ff', seg=28, seg2=6)
    rod((.05, .08, .1), (.07, .12, .26), .004, 'black')
    ball(.009, (.07, .12, .26), 'glow#ff4a30', seg=8, rows=6)
    box(.09, .16, .05, (0, 0, -.18), 'gunmetal')
    for s in sides():
        cyl(.012, .13, (s*.03, -.09, -.155), 'black', axis='y')


@asset('scifi', 'starfighter-delta', 'space-dogfighting shoot-em-up space-exploration', 'spaceship vehicle')
def _():
    c = 'paint#d9dee4'
    R = [(.03, .03, -3.4, 0), (.28, .2, -2.5, .02), (.45, .38, -1.2, .06), (.62, .5, .2, .08), (.6, .45, 1.6, .05), (.42, .34, 2.2, .04)]
    q = circ(1, 16)
    loft([np.c_[q[:, 0]*w, np.full(16, y), q[:, 1]*h+z+1.0] for w, h, y, z in R], c, sm=4)
    ball(.36, (0, -.75, 1.3), 'gloss#1d3c58', s=(.8, 2.2, .75), seg=20, rows=14)
    box(.05, 1.5, .05, (0, -.75, 1.545), 'gunmetal')
    for s in sides():
        extr([(s*.45, -.9), (s*2.6, 1.5), (s*2.7, 2.1), (s*.5, 1.9)], .11, (0, 0, .95), c, 'xy', b=.05)
        extr([(s*.9, 1.0), (s*2.2, 1.62), (s*2.2, 1.85), (s*.9, 1.75)], .02, (0, 0, 1.055), 'paint#d0392b', 'xy')
        extr([(1.1, 0), (2.1, 0), (2.4, .9), (2.0, .9)], .07, (s*.95, 0, 1.04), 'paint#d0392b', 'yz', b=.03)
        cyl(.3, 1.6, (s*.62, 1.5, 1.05), 'gunmetal', axis='y', seg=24)
        pipe(.33, .25, .35, (s*.62, 2.4, 1.05), 'darksteel', axis='y')
        cyl(.24, .2, (s*.62, 2.36, 1.05), 'glow#4fc3ff', axis='y')
        cyl(.07, 1.8, (s*2.65, .9, 1.0), 'gunmetal', axis='y')
        cyl(.035, 1.0, (s*2.65, -.4, 1.0), 'darksteel', axis='y')
        box(.3, .7, .3, (s*.62, .5, .92), 'black', b=.08)
    for x, y in ((0, -1.8), (.7, 1.2), (-.7, 1.2)):
        rod((x, y, .8), (x, y, .12), .04, 'steel')
        box(.2, .34, .06, (x, y, .06), 'gunmetal')


@asset('scifi', 'planet-rover', 'space-exploration colony-sim physics-driving', 'vehicle exploration wheels')
def _():
    box(1.1, 1.9, .22, (0, 0, .55), 'paint#eceef0', b=.06)
    box(.9, 1.2, .2, (0, .2, .77), 'gold', b=.04)
    box(1.5, .95, .03, (0, .45, 1.08), 'gloss#16264a', (-6, 0, 0))
    for i in range(5):
        box(.012, .95, .012, (-.5+i*.25, .45, 1.108), 'steel', (-6, 0, 0), b=0)
    for s in sides():
        beam((s*.56, -.1, .66), (s*.72, -.78, .5), .06, .08, 'steel')
        beam((s*.56, -.1, .66), (s*.72, .4, .5), .06, .08, 'steel')
        beam((s*.72, .0, .32), (s*.72, .8, .34), .05, .07, 'steel')
        rod((s*.72, .4, .5), (s*.72, .4, .32), .035, 'steel')
        for i, y in enumerate((-.78, .0, .8)):
            with node(f"wheel_{'l' if s > 0 else 'r'}{i}", s*.86, y, .28):
                wheel(.28, .22, rim='gunmetal', tyre='darksteel', spokes=6, hub=.7, lugs=14, side=s)
        rod((s*.72, -.78, .5), (s*.72, -.78, .28), .03, 'steel')
    tube([(.3, -.75, .75), (.3, -.75, 1.45), (.3, -.8, 1.55)], .035, 'steel')
    box(.36, .16, .16, (.3, -.82, 1.5), 'paint#eceef0')
    for x in (.2, .4):
        cyl(.05, .06, (x, -.91, 1.58), 'gloss#101820', axis='y')
    with at(-.35, .75, 1.0, (-35, 0, 20)):
        lathe([(0, 0), (.1, .01), (.28, .1), (.3, .12), (.27, .12), (.1, .03), (0, .025)], m='paint#eceef0', seg=24)
        rod((0, 0, 0), (0, 0, .2), .01)
    beam((-.35, -.95, .65), (-.45, -1.4, .85), .05, .05, 'steel')
    beam((-.45, -1.4, .85), (-.4, -1.65, .45), .05, .05, 'steel')
    cyl(.08, .16, (-.4, -1.65, .32), 'gunmetal')


@asset('scifi', 'energy-core-reactor', SCI+' factory-automation', 'power generator')
def _():
    lathe([(0, 0), (1.0, 0), (1.05, .06), (1.0, .22), (.72, .3), (.6, .44), (0, .44)], m='gunmetal', seg=40)
    lathe([(0, 2.5), (.6, 2.5), (.72, 2.64), (.95, 2.72), (.95, 2.88), (.6, 3.0), (0, 3.0)], m='gunmetal', seg=40)
    cyl(.42, 2.06, (0, 0, .44), 'glass#a5efff', seg=32, b=0)
    tube([(0, 0, .44), (.04, .02, 1.0), (-.04, 0, 1.6), (0, 0, 2.5)], [.12, .16, .14, .12], 'glow#4fe0ff', 12)
    for z in (.95, 1.47, 1.99):
        torus(.46, .05, (0, 0, z), 'copper', seg=36, seg2=8)
    for i in ring(4, .82, 45):
        box(.2, .24, 2.36, (0, 0, .22), 'paint#d7a32a', b=.03)
        box(.02, .1, 1.6, (-.105, 0, .6), 'glow#4fe0ff')
    for i in ring(8, .97):
        box(.1, .22, .12, (0, 0, .05), 'black')
    for i in ring(3):
        tube([(.6, 0, 2.85), (.5, 0, 3.3), (.15, 0, 3.4), (0, 0, 3.0)], .05, 'rubber')


@asset('scifi', 'laser-turret-sentry', 'tower-defense base-building-rts extraction-shooter', 'defence gun')
def _():
    lathe([(0, 0), (.5, 0), (.52, .05), (.4, .16), (.24, .22), (.2, .5), (0, .5)], m='gunmetal', seg=28)
    for i in ring(4, .45, 45):
        box(.3, .18, .07, (.05, 0, 0), 'paint#d8dde2')
    with node('head', 0, 0, .5):
        cyl(.24, .08, m='darksteel', seg=28)
        extr([(-.3, .0), (.32, .0), (.38, .2), (.2, .36), (-.2, .34), (-.36, .16)], .36, (0, 0, .08), 'paint#d8dde2', 'yz', b=.04)
        cyl(.045, .05, (0, -.3, .4), 'glow#ff3b30', axis='y')
        for s in sides():
            box(.05, .34, .2, (s*.2, .04, .12), 'paint#c4412e', b=.015)
        rod((.12, .2, .4), (.14, .24, .75), .008, 'black')
    with node('barrels', 0, -.2, .76):
        for s in sides():
            cyl(.055, .7, (s*.11, -.3, 0), 'gunmetal', axis='y')
            for i in range(4):
                torus(.06, .01, (s*.11, -.25-i*.08, 0), 'glow#ff3b30', axis='y', seg=18, seg2=6)
            pipe(.075, .04, .1, (s*.11, -.66, 0), 'darksteel', axis='y')
        box(.34, .2, .14, (0, 0, -.07), 'black', b=.03)


@asset('scifi', 'service-robot-tracked', 'space-trading-sim job-simulator 3d-platformer', 'character android helper')
def _():
    for s in sides():
        extr(rrect(.7, .26, .13, 6), .14, (s*.24, 0, .14), 'rubber', 'yz', b=.02)
        for y in (-.2, 0, .2):
            cyl(.075, .16, (s*.243, y, .14), 'steel', axis='x', seg=16)
        for i in range(8):
            for z in (.0, .255):
                box(.15, .03, .025, (s*.24, -.24+i*.07, z), 'rubber')
    box(.36, .46, .2, (0, 0, .13), 'gunmetal', b=.03)
    y = 'paint#f0b429'
    with node('torso', 0, 0, .32):
        cyl(.07, .1, m='black')
        lathe([(0, 0), (.16, 0), (.23, .06), (.25, .28), (.2, .42), (.08, .46), (0, .46)], (0, 0, .08), y, 28)
        box(.22, .06, .15, (0, -.225, .24), 'black')
        box(.18, .01, .1, (0, -.257, .265), 'screen#59ffb0')
    with node('head', 0, 0, .87):
        cyl(.05, .07, m='black')
        box(.36, .28, .24, (0, 0, .06), y, b=.06)
        box(.29, .02, .13, (0, -.14, .11), 'black')
        for s in sides():
            cyl(.036, .02, (s*.075, -.152, .175), 'glow#7fe9ff', axis='y')
            cyl(.04, .04, (s*.19, 0, .18), 'gunmetal', axis='x')
        rod((0, .05, .3), (0, .06, .42), .008)
        ball(.022, (0, .06, .43), 'glow#ff5a48', seg=12, rows=8)
    for s in sides():
        with node(f"arm_{'l' if s > 0 else 'r'}", s*.26, 0, .74):
            ball(.07, (0, 0, 0), 'gunmetal', seg=16)
            tube([(s*.03, 0, -.02), (s*.12, -.02, -.18), (s*.1, -.2, -.26)], .032, 'rubber')
            ball(.045, (s*.1, -.22, -.265), 'gunmetal', seg=14)
            for k in sides():
                tube([(s*.1, -.24, -.265+k*.02), (s*.1, -.3, -.265+k*.06), (s*.1, -.36, -.265+k*.02)], .014, 'steel', sm=0)
