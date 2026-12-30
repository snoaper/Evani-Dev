"""Batch 3: alchemy, dungeon pieces, science-fiction consoles, street furniture and sea life."""
from families import *  # noqa: F401,F403

ALC = RPG+' merge-puzzle'
DUN = RPG+' classic-roguelike action-roguelite'

# ---- alchemy
@asset('fantasy', 'mana-potion-tall', ALC, 'bottle flask alchemy blue')
def _():
    bottle([(.03, 0), (.034, .01), (.03, .1), (.034, .15), (.014, .175), (.013, .21), (.017, .215)], 'liquid#2f5fe0', .66, 'glass')
    torus(.031, .003, (0, 0, .1), 'silver', seg=24, seg2=6)
    extr(star(4, .012, .005), .003, (0, -.034, .1), 'silver')


@asset('fantasy', 'poison-vial-skull', ALC, 'bottle flask alchemy green toxic')
def _():
    bottle([(.022, 0), (.036, .02), (.04, .045), (.03, .075), (.012, .09), (.011, .115), (.015, .12)], 'liquid#59b82c', .6)
    ball(.012, (0, -.039, .05), 'bone', s=(1, .6, 1), seg=12, rows=9)
    box(.013, .009, .008, (0, -.041, .035), 'bone', b=.002)
    for s in sides():
        ball(.0032, (s*.0045, -.0455, .05), 'black', seg=6, rows=5)
    rope([(.0125*math.cos(a), .0125*math.sin(a), .1+.001*a) for a in np.linspace(0, 12, 20)], .0016)


@asset('fantasy', 'stamina-flask-leather', ALC, 'bottle waterskin alchemy')
def _():
    sdf([((0, 0, .06), (0, 0, .13), .058, .035, '#7a4a2a'), ((.03, 0, .05), None, (.04, .035, .045), 0, '#7a4a2a'), ((0, 0, .13), (0, 0, .185), .02, .015, '#7a4a2a')], .02, 34, 'cloth')
    cyl(.017, .02, (0, 0, .18), 'brass', seg=16)
    cyl(.012, .022, (0, 0, .195), 'wood#b98a58', r2=.015, seg=12)
    torus(.022, .004, (0, 0, .16), 'rope', seg=20, seg2=6)
    tube([(-.018, 0, .17), (-.09, 0, .2), (-.12, .01, .1), (-.07, .015, .03)], .004, 'leather#3f2817', 6)
    for i in range(6):
        rod((-.012, -.062+abs(i-2.5)*.002, .04+i*.012), (.012, -.062+abs(i-2.5)*.002, .044+i*.012), .0016, 'rope', seg=5)


@asset('fantasy', 'elixir-golden-heart', ALC, 'bottle potion alchemy love')
def _():
    t = np.linspace(0, TAU, 40, endpoint=False)
    h = np.c_[.0036*16*np.sin(t)**3, .0036*(13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t))+.075][::-1]
    extr(h, .046, m='glass', b=.014)
    extr(h*[.84, .82]+[0, .012], .034, m='liquid#f0b429', b=.01)
    pipe(.011, .008, .04, (0, 0, .088), 'glass', 16)
    cyl(.008, .025, (0, 0, .115), 'wood#b98a58', r2=.01, seg=12)
    torus(.012, .0025, (0, 0, .125), 'gold', seg=18, seg2=6)
    for s in sides():
        tube([(s*.012, 0, .12), (s*.04, 0, .135), (s*.05, 0, .11)], [.003, .0025, .001], 'gold', 6)


@asset('fantasy', 'alchemy-table', ALC+' cooking-and-time-management', 'laboratory workbench furniture')
def _():
    planks(1.5, .7, .05, 4, (0, 0, .82), 'walnut')
    legs(1.4, .62, .82, .09, 'walnut')
    box(1.3, .5, .03, (0, 0, .25), 'walnut')
    rod((-.45, .1, .87), (-.45, .1, 1.35), .008, 'iron')
    cyl(.09, .015, (-.45, .1, .87), 'iron')
    torus(.05, .005, (-.45, 0, 1.12), 'iron', seg=20, seg2=6)
    bottle([(.03, 0), (.07, .03), (.075, .07), (.05, .11), (.018, .14), (.016, .2), (.02, .205)], 'liquid#a03fd0', .45, None, at_=(-.45, 0, 1.07))
    flame(.09, .025, (-.45, 0, .93), 4)
    cyl(.035, .06, (-.45, 0, .87), 'brass')
    tube([(-.45, 0, 1.27), (-.3, 0, 1.36), (-.12, 0, 1.2), (-.06, 0, 1.08)], .008, 'glass', 8)
    bottle([(.03, 0), (.045, .02), (.045, .12), (.02, .16), (.018, .19), (.022, .195)], 'liquid#3fc0a0', .4, None, at_=(-.05, 0, .87))
    cup(.06, .06, .012, (.25, -.12, .87), 'stone#77787c', r2=.075)
    rod((.24, -.12, .89), (.33, -.06, 1.02), .012, 'stone#77787c', .018)
    for i, c in enumerate(('#d8453a', '#e0a02a', '#4a9a5a')):
        bottle([(.022, 0), (.026, .01), (.026, .06), (.012, .085), (.015, .1)], 'liquid'+c, .6, at_=(.42+i*.085, .16, .87))
    with at(.5, -.12, .87, (0, 0, -12)):
        box(.3, .22, .02, m='leather#5a2f26')
        for s in sides():
            box(.135, .2, .025, (s*.069, 0, .018), 'paper', (0, s*-4, 0))
    for i in range(3):
        cyl(.05, .16, (-.4+i*.35, 0, .28), pick('ceramic#8a6a4a', 'ceramic#5a6f7a'), seg=16)


@asset('fantasy', 'cauldron-witch-bubbling', ALC, 'pot brew halloween magic')
def _():
    lathe([(0, .1), (.18, .12), (.32, .25), (.36, .42), (.3, .6), (.27, .66), (.33, .7), (.33, .73), (.28, .73), (.25, .66), (.29, .5), (0, .45)], m='blackiron', seg=32, sm=0)
    cyl(.272, .02, (0, 0, .62), 'glow#5fd83a*.8', seg=32)
    for i in range(12):
        a, r = i*2.4, .21*math.sqrt(i/12)
        ball(rand(.02, .055), (r*math.cos(a), r*math.sin(a), .645), 'glow#8af05a*.7', seg=12, rows=8)
    for i in ring(3, .24, 30):
        tube([(0, 0, .2), (.05, 0, .1), (.04, 0, 0)], [.035, .03, .024], 'blackiron', 8)
    for s in sides():
        torus(.06, .012, (s*.355, 0, .52), 'blackiron', axis='y', seg=18, seg2=7)
    for i in ring(5, .16, 10):
        cyl(.03, .3, (0, 0, .035), 'bark', axis='x', seg=8)
    rod((.02, 0, .6), (.2, .1, 1.05), .014, 'walnut')


@asset('fantasy', 'mortar-and-pestle', ALC, 'alchemy herb tool')
def _():
    lathe([(0, 0), (.05, 0), (.055, .012), (.035, .03), (.055, .06), (.068, .1), (.07, .115), (.06, .115), (.045, .06), (0, .045)], m='granite', seg=28)
    tube([(.0, 0, .06), (.03, .01, .12), (.07, .025, .19)], [.02, .011, .016], 'granite', 12)
    for i in range(7):
        leaf(.045, .018, (rand(-.03, .03), rand(-.03, .03), .062), 'leaf#5f9a45', (0, -20, rand(0, 360)), t=.0008)


@asset('fantasy', 'crystal-ball-fortune', RPG+' interactive-fiction', 'magic divination seer')
def _():
    lathe([(0, 0), (.08, 0), (.085, .012), (.06, .03), (.055, .045), (.065, .06), (.05, .062), (0, .05)], m='gold', seg=32)
    for i in ring(4, .062, 45):
        tube([(.02, 0, 0), (.028, 0, .015), (.005, 0, .035), (-.01, 0, .065)], [.008, .009, .006, .003], 'gold', 7)
    ball(.085, (0, 0, .135), 'glass#c9b8f0', seg=32, rows=20)
    for i in range(5):
        a = i*1.26
        tube([(.02*math.cos(a+t), .02*math.sin(a+t*1.4), .09+.09*t/3) for t in np.linspace(0, 3, 7)], [.002, .009, .002], 'glow#a070ff*.7', 6, 2)


@asset('fantasy', 'rune-stones-set', RPG+' match-3', 'magic glyph tablets')
def _():
    G = ([(-.3, -.5), (-.3, .5), (.35, .2), (-.3, 0)], [(0, -.5), (0, .5)], [(-.35, .5), (.35, -.5)], [(-.3, -.5), (0, .5), (.3, -.5)], [(-.3, .5), (.3, 0), (-.3, -.5)], [(-.3, -.5), (-.3, .5), (.3, -.5), (.3, .5)])
    for i, g in enumerate(G):
        with at((i % 3-1)*.09, (i//3-.5)*.1, 0, (0, 0, rand(-15, 15))):
            extr(spline([(-.03, -.036), (.028, -.04), (.034, .02), (.012, .042), (-.028, .036)], 4, True), .018, m='granite', plane='xy', b=.005)
            c = ('#58d0ff', '#ff8a3a', '#7af06a', '#c07aff', '#ffd84a', '#ff5a7a')[i]
            tube([(x*.04, y*.044, .0185) for x, y in g], .0024, f'glow{c}*1.2', 6, 0)


@asset('fantasy', 'ingredient-shelf-apothecary', ALC, 'jars herbs shop furniture')
def _():
    for s in sides():
        box(.04, .26, 1.5, (s*.5, 0, 0), 'walnut')
    for i in range(4):
        box(.97, .25, .03, (0, 0, .1+i*.42), 'walnut')
        for k in range(6 if i < 3 else 4):
            x = -.4+k*.16
            q = int(S.rng.integers(4))
            z = .13+i*.42
            if q == 0:
                bottle([(.04, 0), (.046, .01), (.046, .12), (.025, .15), (.03, .17)], 'liquid'+pick('#c0452f', '#3f8fd0', '#6fb03a', '#b04fc0'), .6, seg=16, at_=(x, 0, z))
            elif q == 1:
                lathe([(0, 0), (.045, 0), (.055, .06), (.04, .15), (.045, .16), (0, .165)], (x, 0, z), 'ceramic'+pick('#c9b48a', '#7f9aa5', '#a8654a'), 16)
                cyl(.012, .02, (x, 0, z+.16), 'walnut', seg=8)
            elif q == 2:
                for j in range(3):
                    box(.03, .16, rand(.18, .24), (x-.04+j*.036, 0, z), pick('leather#6b2f2a', 'leather#2f4a3a', 'leather#4a3a6b'))
            else:
                box(.12, .16, .1, (x, 0, z), 'oak')
                ball(.055, (x, 0, z+.095), pick('leaf#6a9a4a', 'food#c88a3a', 'leaf#a86ab0'), s=(1, 1.2, .5), seg=12, rows=7)
    box(.96, .015, 1.48, (0, .125, .01), 'pine')
    box(1.1, .3, .05, (0, 0, 1.5), 'walnut')


# ---- dungeon pieces, on a 2 m grid
def ashlar(w, h, t=.4, m='stone', rows=5, skip=None, z=0.):
    """Coursed stone wall face made of separate blocks round a solid core."""
    rh = h/rows
    for r in range(rows):
        x = -w/2
        k = 0
        while x < w/2-.02:
            l = w/4*(1 if (r % 2 == 0 or k) else .5)
            l = min(l, w/2-x)
            if not (skip and skip(x+l/2, z+rh*(r+.5))):
                box(l-.004, t-.07, rh+.004, (x+l/2, 0, z+rh*r-.002), 'stone#5f5d58', b=0)
                box(l-.02+.03*(x < -w/2+.01 or x+l > w/2-.01), t+rand(-.015, .02), rh-.02, (x+l/2, 0, z+rh*r+.01), m, b=.025)
            x += l
            k += 1


@asset('fantasy', 'dungeon-wall-straight', DUN, 'modular tile stone 2m')
def _():
    ashlar(2, 2.5)
    box(2, .5, .12, m='stone#6f6c66')
    box(2, .5, .12, (0, 0, 2.5), 'stone#6f6c66')


@asset('fantasy', 'dungeon-wall-torch', DUN, 'modular tile stone light 2m')
def _():
    ashlar(2, 2.5)
    box(2, .5, .12, m='stone#6f6c66')
    box(2, .5, .12, (0, 0, 2.5), 'stone#6f6c66')
    with at(0, -.22, 1.5):
        box(.14, .04, .26, (0, 0, -.1), 'blackiron')
        rod((0, 0, 0), (0, -.17, .02), .014, 'blackiron')
        torus(.045, .01, (0, -.17, .04), 'blackiron', seg=16, seg2=6)
        rod((0, -.17, -.16), (0, -.17, .16), .022, 'walnut', .034)
        cyl(.045, .07, (0, -.17, .14), 'cloth#4a3624', seg=12)
        flame(.24, .06, (0, -.17, .19))


@asset('fantasy', 'dungeon-corner-pillar', DUN, 'modular column stone')
def _():
    box(.7, .7, .22, m='stone#6f6c66', b=.03)
    box(.6, .6, .12, (0, 0, .22), 'stone', b=.03)
    for i in range(4):
        cyl(.23, .475, (0, 0, .34+i*.48), 'stone', seg=8, b=.02)
    box(.52, .52, .1, (0, 0, 2.26), 'stone', b=.02)
    box(.64, .64, .14, (0, 0, 2.36), 'stone#6f6c66', b=.03)


@asset('fantasy', 'dungeon-floor-flagstones', DUN, 'modular tile ground 2m')
def _():
    box(2, 2, .1, m='soil#3f3a34', b=0)
    for x, y, w, d in ((-.5, -.5, 1, 1), (.25, -.75, .5, .5), (.75, -.75, .5, .5), (.5, -.25, 1, .5), (-.75, .25, .5, .5), (-.25, .25, .5, .5), (.35, .5, .7, 1), (-.5, .75, 1, .5), (.85, .25, .3, .5), (.85, .75, .3, .5)):
        box(w-.03, d-.03, .1+rand(0, .02), (x, y, .04), 'stone'+pick('#8d8a83', '#7f7c76', '#98948b'), (rand(-.6, .6), rand(-.6, .6), 0), b=.02)


@asset('fantasy', 'dungeon-door-ironbound', DUN+' escape-room-and-hidden-object', 'modular gate wood 2m')
def _():
    ashlar(2, 2.5, skip=lambda x, z: abs(x) < .55)
    extr(np.vstack([[(.51, 2.0), (.51, 2.49), (-.51, 2.49), (-.51, 2.0)], arc(.55, 154, 26, 12, 0, 1.76)]), .36, m='stone')
    for s in sides():
        for k in range(4):
            box(.24+.05*(k % 2), .5, .43, (s*(.625+.025*(k % 2)), 0, k*.44), 'stone#a39e92', b=.025)
    for i in range(7):
        a = 180*(i+.5)/7
        with at(0, 0, 1.76, (0, 90-a, 0)):
            box(.27, .5, .22, (0, 0, .52), 'stone#a39e92', b=.02, taper=1.2)
    with node('door', -.52, 0, .02):
        extr(np.vstack([[(0, 0), (1.04, 0)], arc(.52, 0, 180, 14, .52, 1.74)]), .1, m='walnut', b=.005)
        for i in range(1, 5):
            for s in sides():
                box(.012, .004, 1.74, (i*.208, s*.051, .02), 'black', b=0)
        for z in (.35, 1.45):
            box(.98, .13, .09, (.52, 0, z), 'blackiron', b=.01)
            studs([(.12+i*.2, -.066, z+.045) for i in range(5)], .018, rot=(90, 0, 0))
        torus(.07, .012, (.86, -.08, .95), 'iron', axis='y', seg=20, seg2=7)
        ball(.025, (.86, -.07, 1.02), 'iron')


@asset('fantasy', 'dungeon-portcullis-gate', DUN+' base-building-rts', 'modular iron bars 2m')
def _():
    for s in sides():
        for k in range(5):
            box(.27, .5-.04*(k % 2), .41, (s*.86, 0, k*.416), 'stone' if k % 2 else 'stone#a39e92', b=.03)
    box(2, .5, .45, (0, 0, 2.08), 'stone#a39e92', b=.03)
    with node('portcullis', 0, 0, .25):
        for i in range(7):
            x = -.66+i*.22
            box(.045, .045, 1.95, (x, 0, 0), 'blackiron')
            lathe([(0, -.13), (.032, 0), (0, .001)], (x, 0, 0), 'blackiron', 4)
        for i in range(5):
            box(1.42, .06, .045, (0, 0, .12+i*.4), 'iron')


@asset('fantasy', 'dungeon-stairs-stone', DUN, 'modular steps 2m')
def _():
    for i in range(8):
        for k in range(3):
            box(.62, .255, .16*(i+1)-.005*k, ((k-1)*.63, -.875+i*.25, 0), 'stone'+pick('#8d8a83', '#837f78'), b=.018)
    for s in sides():
        beam((s*1.08, -1.0, .2), (s*1.08, 1.0, 1.48), .22, .34, 'stone#6f6c66')
        box(.3, .3, .62, (s*1.08, -1.06, 0), 'stone#a39e92', b=.03)


@asset('fantasy', 'sarcophagus-carved', DUN+' survival-horror', 'tomb coffin crypt')
def _():
    box(1.1, 2.3, .16, m='stone#6f6c66', b=.03)
    box(.92, 2.1, .66, (0, 0, .16), 'stone', b=.02)
    for s in sides():
        for i in range(4):
            box(.05, .36, .42, (s*.46, -.76+i*.505, .28), 'stone#a39e92', b=.02)
    with node('lid', 0, 0, .83, (0, 0, 4)):
        box(1.02, 2.2, .14, m='stone#a39e92', b=.035)
        sdf([((0, .78, .22), None, (.13, .16, .14), 0, '#a39e92'), ((0, .45, .17), (0, -.1, .17), .2, .16, '#a39e92'), ((0, -.1, .15), (0, -.85, .14), .17, .1, '#a39e92'),
             ((-.24, .4, .16), (-.05, .12, .31), .07, .05, '#a39e92'), ((.24, .4, .16), (.05, .08, .31), .07, .05, '#a39e92')], .05, 44, 'stone')
        extr([(-.03, .2), (.03, .2), (.02, -.75), (0, -.82), (-.02, -.75)], .05, (0, 0, .33), 'stone#8d8a83', 'xy')
        box(.24, .05, .05, (0, .14, .33), 'stone#8d8a83')


@asset('fantasy', 'spike-trap-floor', DUN+' puzzle-platformer', 'modular hazard tile 2m')
def _():
    carve(lambda: box(2, 2, .12, m='stone', b=.02), *[lambda x=x, y=y: cyl(.09, .4, (x, y, -.1), 'black', seg=12) for x in (-.6, -.2, .2, .6) for y in (-.6, -.2, .2, .6)])
    box(1.7, 1.7, .03, (0, 0, .004), 'black')
    with node('spikes', 0, 0, 0):
        for x in (-.6, -.2, .2, .6):
            for y in (-.6, -.2, .2, .6):
                lathe([(.05, .04), (.05, .15), (.035, .3), (0, .55)], (x, y, 0), 'steel', 8)


@asset('fantasy', 'skull-pile-bones', DUN+' survival-horror', 'remains decor')
def _():
    def skull(x, y, z, r, rot):
        with at(x, y, z, rot, r):
            sdf([((0, .1, .15), None, (.8, .95, .8), 0, '#ded3b8'), ((0, -.35, -.4), None, (.48, .42, .42), 0, '#ded3b8')], .25, 30, 'bone', cuts=[((s*.33, -.8, .02), None, (.25, .3, .25)) for s in sides()]+[((0, -.85, -.28), None, (.1, .3, .13))])
            for i in range(5):
                box(.13, .1, .2, ((i-2)*.15, -.72+abs(i-2)*.05, -.85), 'bone#efe8d4', b=.03)
    for x, y, z, r, q in ((0, -.12, .1, .1, (0, 0, 8)), (-.24, .02, .1, .095, (0, 12, -28)), (.23, .04, .1, .1, (0, -8, 30)), (0, .16, .1, .1, (0, 0, 160)), (.04, .0, .25, .1, (-6, 6, -14)), (-.2, -.27, .08, .085, (18, 0, -40))):
        skull(x, y, z, r, q)
    for i in range(12):
        a = rand(0, 360)
        with at(rand(-.35, .35), rand(-.3, .3), rand(.02, .06), (0, rand(-12, 12), a)):
            rod((-.13, 0, 0), (.13, 0, 0), .012, 'bone', seg=7)
            for s in sides():
                for t in sides():
                    ball(.018, (s*.135, t*.012, 0), 'bone', seg=8, rows=6)


# ---- science-fiction equipment
def panel(w, d, h, m='paint#d5dade', at_=(0, 0, 0), b=.02, dark='plastic#2a2e34'):
    x, y, z = at_
    box(w, d, h, at_, m, b=b)
    box(w*1.01, d*.9, h*.08, (x, y, z+h*.46), dark)


@asset('scifi', 'server-rack-glowing', SCI+' stealth-action', 'computer data tech')
def _():
    box(.7, .9, .08, m='black')
    for x in sides():
        box(.05, .88, 2.0, (x*.33, 0, .06), 'gunmetal')
    box(.66, .86, .06, (0, 0, 2.02), 'gunmetal')
    box(.6, .02, 1.96, (0, .42, .08), 'gunmetal')
    for i in range(11):
        z = .12+i*.172
        box(.6, .8, .155, (0, 0, z), 'plastic#23262b', b=.006)
        for k in range(5):
            box(.05, .01, .1, (-.24+k*.065, -.402, z+.028), 'gunmetal', b=.003)
        for k in range(4):
            box(.018, .008, .018, (.12+k*.04, -.402, z+.09), 'glow'+pick('#3fd0ff', '#4cff8a', '#ffb03a')+'*1.4')
        box(.14, .008, .02, (.17, -.402, z+.04), 'glow#3fd0ff')


@asset('scifi', 'holo-table-tactical', SCI+' real-time-tactics', 'hologram map console tech')
def _():
    lathe([(0, 0), (.55, 0), (.6, .06), (.35, .2), (.32, .6), (.7, .8), (.8, .86), (.8, .92), (.68, .93), (.66, .88), (0, .88)], m='paint#4a525c', seg=8, soft=30)
    cyl(.64, .012, (0, 0, .882), 'screen#1f6fa0', seg=8)
    for i in ring(8, .74, 22.5):
        box(.05, .3, .02, (0, 0, .915), 'glow#3fd0ff*1.3')
    for i in range(9):
        for j in range(9):
            x, y = (i-4)*.105, (j-4)*.105
            if math.hypot(x, y) < .5:
                h = .05+.2*max(0, math.sin(i*1.1)*math.cos(j*.9)+.35)
                box(.09, .09, h, (x, y, .97), 'glow#2fa8e8*.6', b=0)
    for r in (.52, .57):
        torus(r, .004, (0, 0, .97), 'glow#7fe0ff', seg=40, seg2=5)
    lathe([(0, 0), (.03, .07), (0, .14)], (.2, -.18, 1.24), 'glow#ff5a3a*1.3', 4)


@asset('scifi', 'airlock-door', SCI, 'space station bulkhead')
def _():
    o = rrect(2.6, 2.7, .5, 5, 0, 1.35)
    h = rrect(1.6, 2.15, .3, 5, 0, 1.2)
    extr(o, .4, m='paint#8a929b', holes=[rrect(1.7, 2.25, .33, 5, 0, 1.2)], b=.03)
    extr(rrect(1.9, 2.4, .36, 5, 0, 1.21), .48, m='gunmetal', holes=[h], b=.02)
    for s in sides():
        with node('door_left' if s < 0 else 'door_right', s*.4, 0, .13):
            box(.8, .16, 2.14, m='paint#c9cfd4', b=.02)
            box(.5, .19, .5, (s*.06, 0, 1.25), 'gloss#1f3540', b=.04)
            for k in range(4):
                box(.12, .18, .14, (-s*.33, 0, .15+k*.17), 'paint#e0a020' if k % 2 else 'black', b=.004)
            box(.6, .18, .05, (0, 0, .95), 'gunmetal')
        box(.06, .43, 1.3, (s*1.12, 0, .8), 'glow#ffb040*1.2')
    box(.7, .5, .1, (0, 0, 2.5), 'glow#ff4030*1.2')
    box(2.3, .5, .1, m='gunmetal')


@asset('scifi', 'holographic-terminal', SCI+' immersive-sim', 'computer kiosk tech')
def _():
    box(.5, .4, .06, m='gunmetal', b=.02)
    extr([(-.12, 0), (.14, 0), (.1, .6), (-.02, .98), (-.1, .98)], .34, m='paint#d5dade', plane='yz', b=.02)
    with at(0, -.1, .98, (-28, 0, 0)):
        box(.5, .32, .04, m='plastic#2a2e34', b=.012)
        for r in range(4):
            for c in range(9):
                box(.036, .036, .008, (-.18+c*.045, -.09+r*.045, .038), 'glow#58c8ff*.7' if (r*c) % 5 else 'glow#ffa53a', b=.003)
    for i, (w, z) in enumerate(((.62, 1.12),)):
        box(w, .006, .42, (0, .06, z), 'screen#1b6fb0*.8', b=0)
        for k in range(6):
            box(.05, .008, rand(.06, .28), (-.24+k*.07, .055, z+.05), 'glow#8ff0ff', b=0)
        torus(.07, .006, (.2, .053, z+.26), 'glow#8ff0ff', axis='y', seg=24, seg2=4)
    for s in sides():
        rod((s*.3, .06, 1.02), (s*.32, .06, 1.58), .008, 'steel')


@asset('scifi', 'repair-arm-robotic', SCI+' factory-automation', 'industrial machine')
def _():
    cyl(.42, .12, m='gunmetal', seg=28)
    y = 'paint#e8a020'
    with node('base', 0, 0, .12):
        cyl(.3, .22, m=y, seg=24)
        for s in sides():
            extr([(-.2, 0), (.2, 0), (.12, .42), (-.12, .42)], .07, (s*.16, 0, .2), y, 'yz', b=.015)
    with node('lower_arm', 0, 0, .55, (22, 0, 0)):
        cyl(.13, .42, m='gunmetal', axis='x', seg=22)
        box(.2, .24, 1.0, m=y, b=.04, taper=(1, .8))
        box(.21, .1, .6, (0, 0, .2), 'black')
        cyl(.1, .3, (0, 0, 1.02), 'gunmetal', axis='x', seg=22)
    with node('upper_arm', 0, -.385, 1.495, (108, 0, 0)):
        box(.18, .2, .85, (0, 0, .02), y, b=.04, taper=(.8, .7))
        tube([(.12, .05, .0), (.16, .1, .4), (.1, .02, .8)], .02, 'rubber', 7)
        cyl(.075, .1, (0, 0, .86), 'gunmetal', seg=18)
    with node('claw', 0, -1.3, 1.2, (168, 0, 0)):
        cyl(.06, .12, m='steel', seg=16)
        for i in ring(3, .04):
            tube([(0, 0, .1), (.08, 0, .16), (.07, 0, .25), (.02, 0, .31)], [.018, .018, .014, .006], 'steel', 7)


@asset('scifi', 'teleporter-pad', SCI+' first-person-puzzle', 'portal machine tech')
def _():
    lathe([(0, 0), (1.1, 0), (1.15, .06), (1.1, .16), (.95, .2), (.92, .16), (0, .16)], m='paint#5a626c', seg=36)
    for r, c in ((.8, '#38c8ff'), (.52, '#7a6aff'), (.22, '#38c8ff')):
        torus(r, .03, (0, 0, .165), f'glow{c}*1.5', seg=48, seg2=6)
    for i in ring(12, .66):
        box(.16, .04, .012, (0, 0, .16), 'steel')
    for i in ring(3, 1.02, 90):
        extr([(-.14, .1), (.1, .1), (.12, .9), (-.05, 1.9), (-.32, 2.25), (-.34, 2.1), (-.14, 1.75), (-.06, .9)], .18, m='paint#d5dade', b=.03)
        box(.03, .06, .9, (-.09, 0, .5), 'glow#38c8ff*1.4')
        ball(.08, (-.35, 0, 2.17), 'glow#9fe8ff*1.5', seg=14, rows=10)


@asset('scifi', 'oxygen-tank-station', SCI+' survival-crafting', 'life support cylinder')
def _():
    box(.95, .5, .1, m='gunmetal')
    for i, c in enumerate(('#d9dee2', '#3f8fc8', '#d9dee2')):
        x = (i-1)*.29
        lathe([(0, .1), (.11, .1), (.125, .14), (.125, 1.0), (.09, 1.1), (.04, 1.14), (.04, 1.2), (0, 1.2)], (x, 0, 0), 'paint'+c, 22)
        cyl(.05, .06, (x, 0, 1.17), 'brass', axis='x', seg=12)
        torus(.045, .01, (x, 0, 1.26), 'enamel#c8302a', seg=16, seg2=6)
        rod((x, 0, 1.18), (x, 0, 1.27), .012, 'brass')
    for z in (.4, .85):
        box(.92, .06, .06, (0, -.13, z), 'gunmetal')
    tube([(-.29, -.05, 1.18), (-.2, -.2, 1.3), (.15, -.2, 1.3), (.29, -.05, 1.18)], .012, 'rubber', 7)
    box(.3, .05, .22, (0, -.18, .55), 'plastic#2a2e34')
    cyl(.07, .02, (0, -.21, .66), 'white', axis='y')
    box(.005, .006, .05, (0, -.223, .66), 'glow#ff4030', (0, 40, 0), b=0)


@asset('scifi', 'jetpack-twin', SCI+' run-and-gun 3d-platformer', 'flight gear backpack')
def _():
    extr(rrect(.26, .46, .06, 5, 0, .42), .14, m='paint#d5dade', b=.03)
    box(.16, .03, .2, (0, .075, .34), 'glow#38c8ff*.6', b=.01)
    for s in sides():
        lathe([(0, .16), (.06, .17), (.085, .24), (.085, .56), (.06, .66), (0, .7)], (s*.2, .02, 0), 'paint#d8552a', 22)
        torus(.087, .008, (s*.2, .02, .3), 'steel', seg=22, seg2=6)
        torus(.087, .008, (s*.2, .02, .5), 'steel', seg=22, seg2=6)
        lathe([(.03, .18), (.05, .12), (.075, .03), (.065, .03), (.04, .12), (.03, .18)], (s*.2, .02, 0), 'gunmetal', 20)
        cyl(.05, .01, (s*.2, .02, .06), 'glow#5fd0ff*1.6')
        box(.04, .01, .46, (s*.08, -.12, .2), 'leather#2a2a2e', b=.003)
        tube([(s*.08, -.05, .62), (s*.09, -.15, .67), (s*.08, -.17, .52), (s*.08, -.12, .4)], .012, 'black', 8, flat=.5)
        beam((s*.13, 0, .45), (s*.32, .02, .4), .05, .02, 'steel')


@asset('scifi', 'medical-scanner-bed', SCI+' life-sim', 'hospital medbay')
def _():
    box(.6, 1.2, .5, m='paint#d5dade', b=.05)
    box(.8, 2.2, .1, (0, 0, .55), 'paint#aab4bc', b=.04)
    box(.7, 2.05, .1, (0, 0, .64), 'leather#3f7f9a', b=.04)
    box(.5, .3, .08, (0, .82, .73), 'white', b=.035)
    with node('scanner', 0, -.2, .55):
        q = [(.62*math.cos(a), 0, .15+.62*math.sin(a)) for a in np.linspace(-.35, math.pi+.35, 24)]
        tube(q, .1, 'paint#e6eaec', 14, 0)
        tube([(x*.86, 0, .15+(z-.15)*.86) for x, y, z in q], .02, 'glow#4fe0c0*1.3', 6, 0)
    rod((.5, .9, .5), (.5, .9, 1.3), .02, 'steel')
    box(.42, .04, .3, (.45, .87, 1.2), 'plastic#2a2e34', (0, 0, -20))
    box(.38, .01, .26, (.443, .848, 1.22), 'screen#2fc09a', (0, 0, -20))


@asset('scifi', 'alien-artifact-obelisk', SCI+' walking-sim metroidvania', 'mystery monolith ruin')
def _():
    lathe([(0, 0), (.95, 0), (.85, .16), (.6, .2), (0, .2)], m='stone#3a3f4a', seg=6, soft=10)
    with at(0, 0, .2):
        hull([(x*.34, y*.34, 0) for x in sides() for y in sides()]+[(x*.24, y*.24, 2.3) for x in sides() for y in sides()]+[(0, 0, 2.75)], 'stone#2b2f3a')
        for f in range(4):
            with at(rot=(0, 0, f*90)):
                for k in range(5):
                    z = .35+k*.4
                    y = -.34+.1*z/2.3-.004
                    p = [[(-.14, 0), (.14, 0), (.14, .16)], [(-.12, .16), (0, 0), (.12, .16)], [(0, 0), (0, .2)], [(-.13, .1), (.13, .1), (0, .22)], [(-.1, 0), (-.1, .18), (.1, .18), (.1, .05)]][(k+f) % 5]
                    tube([(x, y+.043*q, z+q) for x, q in p], .012, 'glow#3affc8*1.3', 5, 0)
    for i in ring(3, .75, 20):
        with at(0, 0, .9+i*.35, (12, 20, 0)):
            hull([(x*.09, y*.06, z*.2) for x, y, z in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))], 'gem#2ad0a8')


# ---- street furniture
ST = CITY+' life-sim'


@asset('city', 'bus-stop-shelter', ST, 'street transit')
def _():
    box(4, 1.6, .12, m='concrete')
    for x in (-1.8, 0, 1.8):
        box(.09, .09, 2.35, (x, .62, .12), 'gunmetal')
        box(.09, 1.4, .09, (x, 0, 2.42), 'gunmetal')
    box(4, 1.6, .08, (0, -.05, 2.5), 'paint#2f6f8f', b=.03)
    for x in (-.9, .9):
        box(1.66, .03, 1.7, (x, .62, .5), 'glass')
    box(.03, 1.0, 1.7, (-1.8, .02, .5), 'glass')
    with at(1.8, -.02, .35):
        box(.12, 1.1, 1.9, m='gunmetal')
        for s in sides():
            box(.01, .95, 1.7, (s*.062, 0, .1), 'glow#f2e3b0*.4' if s > 0 else 'glow#7fc0e8*.4')
    for i in range(4):
        box(2.0, .08, .035, (-.5, .22+i*.1, .52), 'oak')
    for x in (-1.3, .3):
        box(.06, .36, .4, (x, .37, .12), 'gunmetal')
    rod((-2.2, -.6, 0), (-2.2, -.6, 2.8), .035, 'steel')
    cyl(.24, .03, (-2.2, -.6, 2.75), 'paint#2f6f8f', axis='y', seg=28)
    box(.26, .035, .16, (-2.2, -.6, 2.67), 'white')


@asset('city', 'mailbox-street-blue', ST, 'post letter')
def _():
    for x in sides():
        for y in sides():
            box(.06, .06, .16, (x*.22, y*.2, 0), 'blackiron')
    extr(np.vstack([[(-.27, .14), (.27, .14)], arc(.27, 0, 180, 16, 0, .92)]), .58, m='paint#2a4f9a', plane='yz', b=.012)
    with node('flap', 0, -.262, .98):
        box(.42, .03, .16, m='paint#24458a')
        box(.3, .04, .025, (0, -.02, .02), 'steel')
    box(.36, .012, .3, (0, -.272, .42), 'white')
    for i in range(3):
        box(.24, .016, .02, (0, -.273, .5+i*.06), 'enamel#c8302a')
    ball(.02, (.15, -.275, .3), 'steel', seg=8, rows=6)


@asset('city', 'trash-can-park', ST, 'bin litter waste')
def _():
    cyl(.26, .06, m='concrete', seg=28)
    cyl(.21, .72, (0, 0, .06), 'black', seg=24)
    for i in ring(20, .245):
        box(.022, .05, .72, (0, 0, .06), 'wood#7a5a3a')
    for z in (.16, .66):
        torus(.255, .014, (0, 0, z), 'blackiron', seg=32, seg2=6)
    lathe([(.17, 0), (.27, 0), (.28, .03), (.17, .05), (.17, 0)], (0, 0, .78), 'blackiron', 28)
    for i in ring(4, .23, 45):
        rod((0, 0, .8), (0, 0, 1.0), .012, 'blackiron')
    lathe([(0, 0), (.29, 0), (.25, .06), (.1, .1), (0, .105)], (0, 0, 1.0), 'blackiron', 28)


@asset('city', 'dumpster-green', ST+' stealth-action', 'bin garbage alley')
def _():
    g = 'paint#2f6a45'
    extr([(-.6, .18), (.6, .18), (.68, 1.2), (-.68, .98)], 1.9, m=g, plane='yz', b=.02)
    for i in range(5):
        box(.07, 1.24, .74, (-.76+i*.38, 0, .22), g)
    for s in sides():
        box(.12, .5, .12, (s*1.0, -.1, .72), g)
        with node('lid_left' if s < 0 else 'lid_right', s*.48, .7, 1.2, (9.2, 0, 0)):
            box(.94, 1.4, .05, (0, -.7, .01), 'plastic#26282b', b=.015)
            for k in range(3):
                box(.06, 1.2, .03, (-.28+k*.28, -.7, .055), 'plastic#26282b')
        for y in sides():
            cyl(.09, .06, (s*.75, y*.45, .09), 'tyre', axis='x')
            box(.03, .08, .16, (s*.79, y*.45, .08), 'iron')


@asset('city', 'phone-booth-red', ST+' point-and-click-adventure', 'telephone kiosk british')
def _():
    r = 'enamel#b82420'
    box(1.0, 1.0, .12, m='concrete')
    for x in sides():
        for y in sides():
            box(.12, .12, 2.1, (x*.4, y*.4, .12), r)
    for f in range(4):
        with at(rot=(0, 0, f*90)):
            box(.7, .05, .3, (0, -.42, .12), r)
            if f == 2:
                box(.7, .05, 1.8, (0, -.42, .4), r)
                continue
            box(.7, .015, 1.8, (0, -.41, .4), 'glass')
            for k in range(1, 3):
                box(.03, .04, 1.8, (-.35+k*.2333, -.42, .4), r)
            for k in range(8):
                box(.7, .036, .03, (0, -.42, .4+k*.25), r)
    box(1.0, 1.0, .3, (0, 0, 2.2), r, b=.02)
    for f in range(4):
        with at(rot=(0, 0, f*90)):
            box(.66, .02, .16, (0, -.505, 2.27), 'glow#fff3d0*.7')
    lathe([(0, 0), (.66, 0), (.6, .06), (.35, .15), (0, .19)], (0, 0, 2.49), r, 4, (0, 0, 45), sm=0, soft=20)
    box(.26, .14, .4, (0, .3, 1.2), 'black')
    tube([(-.1, .2, 1.3), (-.12, .16, 1.42), (-.1, .2, 1.54)], [.03, .016, .03], 'black', 8)


@asset('city', 'parking-meter', ST, 'street coin')
def _():
    cyl(.09, .03, m='iron')
    cyl(.03, 1.1, m='steel', seg=16)
    extr(np.vstack([[(-.08, 0), (.08, 0), (.1, .22)], arc(.1, 0, 180, 14, 0, .24)]), .1, (0, 0, 1.08), 'enamel#50606c', b=.02)
    extr(np.vstack([[(-.06, .02), (.06, .02)], arc(.07, 0, 180, 14, 0, .03)]), .11, (0, 0, 1.28), 'gloss#dfe8e4', b=.004)
    box(.05, .006, .012, (-.012, -.058, 1.33), 'glow#c8302a', (0, -40, 0), b=0)
    box(.006, .01, .03, (.03, -.052, 1.2), 'black')
    cyl(.018, .03, (-.03, -.05, 1.2), 'steel', axis='y')
    box(.09, .01, .07, (0, -.052, 1.105), 'white')


@asset('city', 'traffic-barrier-cones', ST+' driving-and-truck-sim', 'roadwork safety')
def _():
    for x in sides():
        with at(x*.6, 0, 0):
            for y in sides():
                beam((0, y*.28, 0), (0, y*.02, 1.0), .05, .03, 'steel')
            ball(.06, (0, 0, 1.08), 'glow#ffb020*1.2', seg=14, rows=10)
            cyl(.045, .04, (0, 0, 1.0), 'black')
    for z in (.48, .78):
        for i in range(8):
            extr([(-.7+i*.175, 0), (-.525+i*.175, 0), (-.485+i*.175, .2), (-.66+i*.175, .2)], .03, (0, -.05 if z > .6 else -.12, z), 'paint#e2622a' if i % 2 else 'white', b=.002)
    for x, y in ((-1.1, -.3), (1.1, -.25), (.4, -.65)):
        with at(x, y, 0):
            box(.36, .36, .03, m='black')
            lathe([(.13, .03), (.028, .62), (.02, .64), (0, .64)], m='plastic#e8602a', seg=20)
            for z0, z1 in ((.24, .34), (.42, .5)):
                lathe([(.131-.1735*(z0-.03)+.002, z0), (.131-.1735*(z1-.03)+.002, z1), (.09-.1735*(z1-.03), z1), (.09-.1735*(z0-.03), z0), (.131-.1735*(z0-.03)+.002, z0)], m='white', seg=20)


@asset('city', 'street-sign-directions', ST+' walking-sim', 'signpost road')
def _():
    cyl(.14, .05, m='iron')
    cyl(.04, 2.9, m='gunmetal', seg=16)
    ball(.06, (0, 0, 2.94), 'gold', seg=14, rows=10)
    for z, a, c, l in ((2.6, 10, '#2a6a4a', .95), (2.36, 160, '#2a5a8a', .85), (2.12, -60, '#2a6a4a', .8), (1.88, 80, '#8a4a2a', .9)):
        with at(0, 0, z, (0, 0, a)):
            extr([(.0, 0), (l, 0), (l+.1, .09), (l, .18), (0, .18)], .03, m='enamel'+c, b=.004)
            for s in sides():
                for k in range(2):
                    box(l*(.6-.2*k), .004, .03, (l*.45, s*.0155, .1-k*.055), 'white', b=0)
            cyl(.052, .16, (0, 0, .01), 'steel', seg=16)


@asset('city', 'fountain-plaza', ST+' walking-sim', 'water stone square')
def _():
    lathe([(0, 0), (2.0, 0), (2.05, .1), (1.9, .16), (1.9, .5), (2.0, .55), (2.0, .62), (1.72, .62), (1.72, .2), (0, .2)], m='stone#b3aea2', seg=8, soft=20)
    cyl(1.74, .02, (0, 0, .46), 'liquid#5fb0c8', seg=8)
    lathe([(0, .2), (.3, .2), (.32, .3), (.16, .45), (.14, .9), (.3, 1.05), (.85, 1.2), (.9, 1.28), (.82, 1.28), (.3, 1.15), (0, 1.15)], m='stone#b3aea2', seg=32)
    cyl(.8, .015, (0, 0, 1.23), 'liquid#5fb0c8', seg=32)
    lathe([(0, 1.15), (.12, 1.2), (.08, 1.4), (.08, 1.6), (.15, 1.68), (.42, 1.78), (.45, 1.84), (.38, 1.84), (0, 1.74)], m='stone#b3aea2', seg=28)
    lathe([(0, 1.74), (.09, 1.8), (.12, 1.92), (.05, 2.05), (0, 2.12)], m='stone#b3aea2', seg=16, sm=3)
    for i in ring(10):
        tube([(.8, 0, 1.27), (.98, 0, 1.2), (1.08, 0, .85), (1.12, 0, .47)], [.025, .018, .02, .03], 'liquid#a8dcea', 6)
    for i in ring(8, 0, 20):
        tube([(.38, 0, 1.83), (.5, 0, 1.77), (.56, 0, 1.5), (.58, 0, 1.24)], [.018, .012, .014, .02], 'liquid#a8dcea', 6)


@asset('city', 'vending-machine-drinks', ST+' tycoon', 'soda machine shop')
def _():
    c = 'paint#c42a30'
    box(.95, .75, 1.85, (0, 0, .06), c, b=.03)
    box(.9, .7, .06, m='black')
    box(.62, .04, 1.25, (-.12, -.37, .52), 'black')
    for r in range(4):
        z = .58+r*.3
        box(.58, .02, .015, (-.12, -.392, z-.01), 'steel')
        for k in range(6):
            q = pick('paint#2f7fd0', 'paint#e8b020', 'paint#3f9a4a', 'paint#e8e4da', 'paint#e0602a')
            cyl(.033, .13, (-.35+k*.092, -.39, z+.005), q, seg=12)
            cyl(.028, .008, (-.35+k*.092, -.39, z+.135), 'steel', seg=12)
    box(.6, .01, 1.22, (-.12, -.432, .54), 'glass', b=0)
    box(.18, .03, .4, (.34, -.38, 1.0), 'plastic#2a2e34')
    box(.13, .01, .07, (.34, -.397, 1.29), 'screen#3fd8a0')
    for i in range(9):
        box(.03, .012, .03, (.3+(i % 3)*.04, -.397, 1.06+(i//3)*.05), 'white', b=.004)
    box(.55, .03, .18, (-.12, -.375, .2), 'black')
    box(.9, .04, .2, (0, -.38, 1.67), 'glow#f4f0e0*.6')


# ---- sea life
SEA = 'fishing survival-crafting virtual-pet'


@asset('creatures', 'great-white-shark', SEA+' open-world-adventure', 'sea ocean predator fish')
def _():
    with at(0, 0, 1.0):
        fish(4.2, [(.03, .03, 0, .05), (.24, .22, .08, .02), (.42, .42, .25, 0), (.44, .48, .4, 0), (.3, .34, .62, .02), (.12, .14, .85, .05), (.05, .08, 1, .06)], 'scale', 'leather#66727c', eye=.035, dorsal=(.36, .5, .55), tail=.85, sweep=.35, pec=.6, anal=.16, tint=('#eef0ee', '#5f6c78'))
        sheet(lambda u, v: ((u-.5)*.46, -1.72+.7*(2*u-1)**2*.5+v*.1, -.1-.12*(1-(2*u-1)**2)), 12, 1, 'black', .02)
        for i in range(11):
            u = (i+.5)/11
            ball(.022, ((u-.5)*.45, -1.735+.35*(2*u-1)**2, -.115-.12*(1-(2*u-1)**2)), 'bone#f6f2e6', s=(.8, .5, 1.6), seg=6, rows=5)
        for s in sides():
            for k in range(5):
                box(.012, .016, .3, (s*(.395+.012*k), -1.1+k*.075, -.14), 'black', (0, s*12, 0), b=0)


@asset('creatures', 'dolphin-bottlenose', SEA+' open-world-adventure', 'sea ocean mammal')
def _():
    with at(0, 0, .6, (-14, 0, 0)):
        fish(2.3, [(.03, .03, 0, -.06), (.05, .045, .09, -.05), (.15, .16, .17, .02), (.22, .24, .36, 0), (.17, .19, .6, .01), (.06, .09, .88, .05), (.03, .05, 1, .06)], 'gloss#ffffff', 'gloss#5f7c96', eye=.018, dorsal=(.42, .56, .26), tail=0, pec=.3, anal=0, tint=('#e6edf2', '#5f7c96'))
        for s in sides():
            extr([(0, 0), (s*.1, .02), (s*.42, .24), (s*.4, .3), (s*.14, .2), (0, .2)][::s], .03, (0, 1.06, .045), 'gloss#5f7c96', 'xy', b=.012)


@asset('creatures', 'octopus-orange', SEA, 'sea ocean tentacles')
def _():
    c = '#d8643a'
    P = [((0, .1, .42), None, (.19, .24, .22), 0, c), ((0, -.02, .22), None, (.15, .15, .12), 0, c)]
    for i in range(8):
        a = math.radians(22.5+i*45)
        d = np.array([math.cos(a), math.sin(a), 0])
        n = np.array([-d[1], d[0], 0])*(1 if i % 2 else -1)
        q = spline([d*.08+[0, 0, .16], d*.26+[0, 0, .07], d*.46+n*.08+[0, 0, .035], d*.6+n*.02+[0, 0, .03], d*.68-n*.12+[0, 0, .05]], 3)
        r = np.linspace(.07, .012, len(q))
        P += [(tuple(q[j]), tuple(q[j+1]), r[j], r[j+1], c) for j in range(len(q)-1)]
        for j in range(3, len(q)-2, 2):
            ball(r[j]*.42, tuple(q[j]-[0, 0, r[j]*.7]+n*r[j]*.5), 'skin#f0b8a0', s=(1, 1, .5), seg=8, rows=5)
    sdf(P, .035, 78, 'skin')
    for s in sides():
        ball(.042, (s*.1, -.12, .3), 'gloss#f4e6c0', seg=14, rows=10)
        box(.045, .02, .012, (s*.117, -.152, .296), 'black', (0, 0, s*30))


@asset('creatures', 'crab-red', SEA, 'sea beach claws')
def _():
    c = 'gloss#c8402a'
    ball(.15, (0, 0, .13), c, s=(1.15, .8, .5), seg=24, rows=14)
    ball(.12, (0, 0, .1), 'gloss#e8a878', s=(1.2, .85, .5), seg=20, rows=10)
    for i in range(7):
        ball(.012, (rand(-.1, .1), rand(-.06, .06), .198), c, seg=8, rows=5)
    for s in sides():
        rod((s*.05, -.1, .17), (s*.055, -.125, .23), .008, c)
        ball(.018, (s*.055, -.127, .24), 'gloss#15100d')
        for i in range(4):
            y = -.05+i*.045
            tube([(s*.14, y, .12), (s*.25, y*1.8, .17), (s*.33, y*2.6, 0)], [.016, .014, .004], c, 7, 0)
        tube([(s*.13, -.07, .12), (s*.22, -.12, .14), (s*.2, -.2, .14)], [.018, .022, .02], c, 8)
        ball(.048, (s*.19, -.245, .145), c, s=(.85, 1.25, .75), rot=(0, 0, s*12), seg=16, rows=10)
        for q in (-1, 1):
            tube([(s*.18+q*.02, -.28, .145), (s*.17+q*.038, -.33, .148), (s*.165+q*.006, -.38, .145)], [.018, .014, .003], c, 8)


@asset('creatures', 'jellyfish-glowing', SEA+' walking-sim', 'sea ocean deep')
def _():
    lathe([(.0, .02), (.12, .03), (.2, .0), (.22, .03), (.21, .1), (.15, .19), (.07, .235), (0, .245)], (0, 0, .75), 'gem#c07ae8', 32, sm=3, flute=(12, .03))
    lathe([(0, 0), (.09, .01), (.07, .1), (0, .13)], (0, 0, .78), 'glow#ffb0f0*.7', 18, sm=2)
    for i in ring(16, .2):
        q = [(rand(-.03, .02), rand(-.03, .03), .76-k*.14) for k in range(int(rand(4, 6)))]
        tube(q, [.006, .004, .002], 'gem#d8a0f0', 5, 3)
    for i in ring(4, .05, 20):
        sheet(lambda u, v: (.03*math.sin(u*9+i)+v*.045*(1-u*.6), .03*math.sin(u*7+i*2+v*3), .8-u*.6), 16, 2, 'gem#f0c0f4', .004)


@asset('creatures', 'seahorse-yellow', SEA, 'sea ocean')
def _():
    p = spline([(0, .02, .3), (0, .03, .27), (0, .0, .22), (0, -.005, .17), (0, .03, .11), (0, .05, .06), (0, .02, .025), (0, -.015, .04), (0, -.005, .065), (0, .015, .055)], 5)
    n = len(p)
    r = np.interp(np.linspace(0, 1, n), [0, .1, .3, .42, .6, .8, 1], [.016, .015, .034, .032, .016, .009, .003])
    r = r*(1+.07*np.cos(np.arange(n)*math.pi))
    tube(p, list(r), 'scale#e8b52a', 10, 0)
    ball(.026, (0, .0, .315), 'scale#e8b52a', s=(.8, 1.1, .95))
    rod((0, -.015, .31), (0, -.068, .295), .011, 'scale#e8b52a', .008)
    cyl(.011, .008, (0, -.07, .294), 'scale#e8b52a', axis='y', seg=12)
    for i in range(5):
        lathe([(.007, 0), (0, .022)], (0, .005+i*.006, .335-i*.004), 'scale#d8902a', 6, (-15-i*18, 0, 0))
    for s in sides():
        ball(.006, (s*.02, -.012, .32), 'gloss#15100d')
        leaf(.022, .016, (s*.018, .012, .3), 'gem#f4d878', (0, -10, 20 if s > 0 else 160), t=.001)
    with at(0, .035, .2):
        for i in range(5):
            leaf(.045, .016, (0, 0, -.02+i*.011), 'gem#f4d878', (0, -30+i*15, 90), t=.001)


@asset('creatures', 'manta-ray', SEA+' walking-sim', 'sea ocean')
def _():
    def f(sg):
        def g(u, v):
            x = (2*u-1)
            a = abs(x)
            y0, y1 = -.5+.55*a**1.3, .55-.42*a**.7
            y = y0+(y1-y0)*v
            t = .15*(1-a)**1.3*math.sin(math.pi*min(1, v*.9+.05))**.7
            return x*1.5, y, .5+.28*a**2+sg*t
        return g
    sheet(f(1), 28, 10, 'skin#33404c', 0)
    sheet(lambda u, v: f(-1)(1-u, v), 28, 10, 'skin#e8ebea', 0)
    tube([(0, .5, .5), (0, .9, .5), (0, 1.5, .56)], [.03, .015, .004], 'skin#33404c', 7)
    for s in sides():
        tube([(s*.16, -.44, .5), (s*.2, -.6, .49), (s*.13, -.7, .46)], [.05, .045, .015], 'skin#33404c', 8, flat=.5)
        ball(.03, (s*.27, -.36, .55), 'gloss#101010')
        for k in range(4):
            box(.1, .012, .006, (s*(.22-.01*k), -.18+k*.07, .39+.01*k), 'black', (0, s*8, s*-14), b=0)


@asset('creatures', 'pufferfish-spiky', SEA, 'sea ocean fish round')
def _():
    lo, hi = lin('#f4ecd0'), lin('#d8a83a')
    t = np.linspace(-90, 90, 15)
    ball(.14, (0, 0, .17), 'gloss#e0b048', seg=26, rows=16, lo=-5)
    ball(.139, (0, 0, .17), 'gloss#f4ecd0', seg=26, rows=16, hi=0)
    for i in range(70):
        z = 1-2*(i+.5)/70
        a = i*2.39996
        n = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z])
        if n[1] < -.86 or n[1] > .93:
            continue
        rod(tuple(n*.136+[0, 0, .17]), tuple(n*.172+[0, 0, .17]), .006, 'bone', .0006, 5)
    for s in sides():
        ball(.034, (s*.075, -.1, .215), 'gloss#f8f8f0')
        ball(.02, (s*.085, -.127, .22), 'gloss#101010')
        leaf(.08, .06, (s*.13, 0, .16), 'gem#e8c05a', (0, -10, 25 if s > 0 else 155), t=.002)
    torus(.018, .008, (0, -.138, .16), 'skin#d88a6a', axis='y', seg=16, seg2=7)
    extr([(.13, .16), (.13, .18), (.2, .225), (.21, .17), (.2, .115)], .006, m='gem#e8c05a', plane='yz', b=0)


@asset('creatures', 'starfish-coral-rock', SEA, 'sea reef decor')
def _():
    rock(.55, .45, .2, m='stone#7f7a70', cuts=20)
    with at(-.03, -.08, .185, (12, 0, 14)):
        P = [((0, 0, 0), (math.cos(a)*.14, math.sin(a)*.14, -.005), .042, .012, '#e2703a') for a in np.radians(90+72*np.arange(5))]
        sdf(P, .018, 48, 'skin')
        for a in np.radians(90+72*np.arange(5)):
            for k in range(4):
                ball(.006, (math.cos(a)*(.025+k*.028), math.sin(a)*(.025+k*.028), .036-k*.006), 'skin#f8c8a0', seg=6, rows=4)
    for x, y, c, h in ((.18, .06, '#d84a6a', .26), (-.2, .1, '#e8a03a', .2)):
        for i in range(7):
            a = i*2.4
            q = [(x, y, .1), (x+.03*math.cos(a), y+.03*math.sin(a), .1+h*.5), (x+.09*math.cos(a), y+.07*math.sin(a), .1+h*rand(.8, 1.1))]
            tube(q, [.018, .015, .013], 'skin'+c, 7)
            ball(.014, q[2], 'skin'+c, seg=8, rows=6)
    for i in range(5):
        cyl(.016+.004*(i % 3), .06+.02*(i % 2), (.03+i*.03, .15-.01*i, .1), 'skin#8f6ac0', r2=.022, seg=10)


@asset('creatures', 'whale-humpback', SEA+' open-world-adventure walking-sim', 'sea ocean giant mammal')
def _():
    with at(0, 0, 2.2):
        fish(12, [(.25, .2, 0, .15), (.95, .7, .08, .1), (1.35, 1.2, .25, -.05), (1.4, 1.35, .4, -.1), (.95, .95, .62, .1), (.35, .4, .88, .35), (.18, .22, 1, .4)], 'skin#ffffff', 'skin#39434e', n=20, eye=.09, dorsal=(.6, .68, .35), tail=0, pec=0, anal=0, tint=('#dfe3e2', '#39434e'))
        for s in sides():
            extr([(0, -.4), (s*.7, -.1), (s*2.2, .9), (s*2.1, 1.3), (s*.9, .95), (0, .7)][::s], .14, (0, 5.6, .35), 'skin#39434e', 'xy', b=.06)
            extr([(0, 0), (s*1.0, .4), (s*3.0, 1.9), (s*2.9, 2.2), (s*1.2, 1.5), (0, 1.1)][::s], .18, (s*1.1, -3.0, -.7), 'skin#39434e', 'xy', b=.07, rot=(0, s*22, 0))
        for k in range(9):
            x = (k-4)*.24
            tube([(x*(.55+.45*math.sin(math.pi*(t*.8+.15))), -5.6+t*5.4, -.1-math.sqrt(max(.02, 1-(x/1.42)**2))*np.interp(t, [0, .3, .6, 1], [.5, 1.02, 1.28, 1.33])) for t in np.linspace(.02, 1, 10)], .035, 'skin#aeb6b8', 5, 0)
