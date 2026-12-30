"""Batch 2: weapons, spacecraft, road vehicles, trees and produce."""
from families import *  # noqa: F401,F403

# ---- fantasy weapons
for name, words, kw in (
    ('scimitar-desert', 'sword curved', dict(pts=[(.02, 0), (.024, .3), (.03, .55), (.024, .7), (0, .82)], curve=.16, guard='curved', gw=.15, gm='gold', pommel='ball', wrap='leather#5a1f2a', fuller=0)),
    ('claymore-highland', 'sword two-handed great', dict(pts=[(.03, 0), (.028, .7), (.022, 1.05), (0, 1.18)], gw=.34, gl=.34, gm='iron', wrap='leather#2f3b2a', fuller=.6, z=.44, t=.011)),
    ('rapier-duelist', 'sword thrusting fencing', dict(pts=[(.011, 0), (.009, .6), (.006, .95), (0, 1.02)], t=.007, guard='basket', gw=.2, gm='silver', pommel='ball', wrap='leather#222222', fuller=.25)),
    ('dagger-assassin', 'knife stealth', dict(pts=[(.017, 0), (.021, .08), (.012, .2), (0, .27)], guard='curved', gw=.1, gm='blackiron', gl=.11, gr=.012, pommel='ball', m='darksteel', fuller=0, z=.18)),
    ('katana-black', 'sword samurai japanese', dict(pts=[(.014, 0), (.0135, .4), (.013, .68), (0, .74)], t=.008, curve=.045, guard='disc', gw=.078, gm='blackiron', gl=.26, gr=.013, wrap='cloth#20242e', pommel='cap', fuller=0, z=.32)),
    ('cutlass-pirate', 'sword sea', dict(pts=[(.022, 0), (.026, .3), (.028, .5), (0, .68)], curve=.08, guard='knuckle', gw=.13, gm='brass', gl=.12, wrap='leather#3a2a1c', pommel='ball', z=.2)),
):
    asset('fantasy', name, RPG+' action-roguelite', 'weapon melee '+words)(lambda kw=kw: sword(**kw))


@asset('fantasy', 'warhammer-dwarven', RPG, 'weapon melee two-handed')
def _():
    haft(1.0, .019)
    box(.13, .11, .13, (0, 0, .9), 'darksteel', b=.012)
    for s in sides():
        lathe([(0, 0), (.055, 0), (.055, .03), (.075, .05), (.075, .1), (.062, .115), (0, .115)], (s*.055, 0, .965), 'steel', 8, rot=(0, s*90, 0), soft=20)
        box(.08, .008, .05, (s*.0, s*.055, .94), 'gold', b=.002)
    for z in (.86, 1.03):
        cyl(.032, .035, (0, 0, z), 'gold', seg=12)
    ball(.018, (0, -.06, .965), 'glow#ff9a3a', s=(1, .4, 1))


@asset('fantasy', 'mace-flanged', RPG, 'weapon melee blunt')
def _():
    haft(.62, .014, 'iron', (.04, .16))
    cyl(.026, .16, (0, 0, .56), 'darksteel', seg=14)
    for i in ring(7):
        extr([(.015, -.07), (.045, -.05), (.07, .0), (.05, .055), (.015, .075)], .008, (0, 0, .64), 'steel', b=.002)
    lathe([(0, 0), (.02, 0), (.026, .012), (.012, .03), (0, .055)], (0, 0, .72), 'steel', 12)


@asset('fantasy', 'halberd-guard', RPG+' tactics-rpg', 'weapon polearm axe spear')
def _():
    haft(2.0, .017, wrap=(.7, .3))
    cyl(.024, .3, (0, 0, 1.75), 'blackiron', seg=10)
    extr([(.0, -.06), (.07, -.05), (.17, -.14), (.2, 0), (.17, .13), (.07, .05), (0, .06)], .012, (.01, 0, 1.88), 'steel', b=.004)
    extr([(0, -.03), (-.08, -.015), (-.16, -.06), (-.09, .03), (0, .035)], .012, (0, 0, 1.88), 'steel', b=.004)
    blade([(.02, 0), (.016, .2), (0, .32)], .016, 'steel', (0, 0, 2.02))
    for i in ring(10, .02):
        tube([(0, 0, 1.74), (.02, 0, 1.68), (.012, 0, 1.6)], [.006, .007, .002], 'cloth#a82a2a', 5, 2)


@asset('fantasy', 'crossbow-hunter', RPG+' 3d-action-adventure', 'weapon ranged')
def _():
    extr([(-.34, -.02), (.12, -.025), (.2, -.05), (.36, -.09), (.38, .0), (.2, .02), (-.34, .02)], .045, m='walnut', plane='yz', b=.008)
    box(.014, .5, .008, (0, -.09, .02), 'darksteel')
    tube([(-.32, -.2, .0), (-.17, -.29, 0), (0, -.31, 0), (.17, -.29, 0), (.32, -.2, 0)], [.007, .014, .018, .014, .007], 'steel', 8, flat=1.6)
    for s in sides():
        rod((s*.318, -.2, 0), (0, .02, .028), .002, 'rope', seg=5)
    tube([(-.05, -.33, 0), (-.045, -.42, 0), (.045, -.42, 0), (.05, -.33, 0)], .008, 'iron', 7)
    rod((0, .02, .034), (0, -.4, .034), .005, 'birch', seg=7)
    lathe([(0, 0), (.009, 0), (0, .04)], (0, -.4, .034), 'steel', 8, rot=(90, 0, 0))
    cyl(.018, .05, (0, .03, .012), 'brass', axis='x')
    tube([(0, .06, -.03), (0, .12, -.07), (0, .2, -.09)], .005, 'iron', 6)


# ---- spacecraft
W, R_ = 'paint#dfe3e8', 'paint#c8452e'


@asset('scifi', 'cargo-freighter', 'space-trading-sim space-exploration 4x-strategy', 'spaceship transport hauler')
def _():
    ship([(.9, .7, -9, .2), (1.6, 1.2, -8, .3), (1.7, 1.3, -6, .3), (1.2, .9, -5.4, .1)], 'enamel#c7a24a', sq=2.5)
    box(2.4, .3, .5, (0, -8.8, .55), 'gloss#1d3346', b=.1)
    box(.8, 11, .8, (0, 0, -.4), 'gunmetal')
    for i in range(4):
        for s in sides():
            for k in range(2):
                box(1.5, 2.4, 1.5, (s*1.2, -3.8+i*2.6, -1.55+k*1.6), ('enamel#3f6b86', 'enamel#a8452f', 'enamel#6a7a4a')[(i+k+(s > 0)) % 3], b=.04)
                for j in range(5):
                    box(.06, .08, 1.3, (s*1.96, -4.7+i*2.6+j*.45, -1.45+k*1.6), 'gunmetal')
    box(4.2, 2.2, 2.4, (0, 6.6, -1.2), 'enamel#c7a24a', b=.25)
    for x in (-1.3, 0, 1.3):
        engine(.55, 2.4, (x, 8.2, 0))
    tube([(0, 6.6, 1.2), (0, 6.8, 2.6)], .06, 'steel')
    lathe([(0, 0), (.5, .15), (.55, .2), (.5, .2), (0, .05)], (0, 6.8, 2.6), W, 20, rot=(40, 0, 0))


@asset('scifi', 'orbital-shuttle', 'space-exploration flight colony-sim', 'spaceship spaceplane')
def _():
    ship([(.05, .05, -6.2, -.3), (.8, .65, -5.2, -.15), (1.15, 1.05, -3.5, 0), (1.2, 1.15, 0, 0), (1.2, 1.15, 4, 0), (1.0, 1.0, 5, 0)], 'white', 20)
    box(1.95, 9.5, .3, (0, .2, -1.2), 'black', b=.12)
    wing((-1.5, 4.6), (3.2, 4.8), 2.8, .3, (0, 0, -.85), 'white', x0=.9)
    wing((-1.4, 4.7), (3.3, 4.85), 2.75, .12, (0, 0, -1.02), 'black', x0=.9)
    extr([(2.6, 0), (4.8, 0), (5.9, 2.8), (4.9, 2.8)], .18, (0, 0, .95), 'white', 'yz', b=.05)
    for s in sides():
        ship([(.1, .1, 2.6, 0), (.42, .42, 3.4, 0), (.45, .45, 5.2, 0)], 'white', 14).V[:] += [s*.85, 0, .75]
        box(.42, .06, .3, (s*.3, -4.62, .5), 'gloss#15212c', (-38, 0, s*22))
        extr([(-2.2, .85), (2.4, .85), (2.4, .9), (-2.2, .9)], .02, (s*.72, 0, .06), 'black', 'yz', b=0)
    for x, z in ((0, .45), (-.5, -.35), (.5, -.35)):
        lathe([(.18, 0), (.42, .8), (.38, .8), (.14, 0)], (x, 4.9, z), 'gunmetal', 18, rot=(-90, 0, 0))


@asset('scifi', 'flying-saucer', 'classic-arcade-shooter shoot-em-up 3d-platformer', 'ufo alien spaceship')
def _():
    lathe([(0, 0), (1.2, 0), (1.5, .15), (3.4, .62), (3.5, .75), (3.4, .86), (1.9, 1.2), (1.4, 1.28), (0, 1.28)], m='silver', seg=48)
    ball(1.35, (0, 0, 1.2), 'glass#9affc8', s=(1, 1, .85), lo=0, seg=32)
    for i in ring(16, 2.9):
        ball(.13, (0, 0, .98), ('glow#ff5a4a', 'glow#ffd84a', 'glow#4affd0')[i % 3], s=(1, 1, .6), seg=10, rows=6)
    torus(1.35, .09, (0, 0, .06), 'glow#6affb0', seg=40, seg2=8)
    lathe([(0, 0), (.3, 0), (.35, .5), (0, .5)], (0, 0, 1.25), 'gunmetal', 14)
    ball(.28, (0, 0, 2.0), 'skin#7ac86a', s=(1, .9, 1.15), seg=18)
    eyes(.1, -.22, 2.02, .07, 'gloss#101014')
    for i in ring(3, 1.7, 30):
        rod((0, 0, .2), (.5, 0, -.7), .07, 'steel')
        cyl(.24, .08, (.5, 0, -.76), 'steel', seg=16)


@asset('scifi', 'interceptor-twin-boom', 'space-dogfighting rail-shooter arena-fps', 'spaceship fighter')
def _():
    d = 'paint#39424e'
    ship([(.04, .04, -2.6, 0), (.35, .28, -1.6, .02), (.48, .42, -.4, .05), (.4, .34, 1.0, .02), (.25, .25, 1.5, 0)], d)
    ball(.32, (0, -.7, .33), 'gloss#e0862a', s=(.75, 1.9, .7), seg=18)
    wing((-.4, .9), (-.1, .8), 1.5, .16, (0, 0, 0), d, x0=.3)
    for s in sides():
        ship([(.02, .02, -2.4, 0), (.2, .2, -1.6, 0), (.26, .26, .4, 0), (.24, .24, 2.0, 0)], 'paint#d8a02e', 12).V[:] += [s*1.75, 0, 0]
        engine(.23, 1.0, (s*1.75, 2.1, 0), glow='glow#ff8a3a')
        extr([(.9, 0), (2.1, 0), (2.4, .85), (1.7, .85)], .07, (s*1.75, 0, .15), d, 'yz', b=.02)
        extr([(.9, 0), (2.1, 0), (2.3, -.55), (1.7, -.55)], .07, (s*1.75, 0, -.15), d, 'yz', b=.02)
        cyl(.045, 1.4, (s*.75, -.9, -.05), 'gunmetal', axis='y')


@asset('scifi', 'battle-cruiser', '4x-strategy space-exploration competitive-rts', 'spaceship capital warship')
def _():
    g = 'enamel#7d8792'
    extr([(-.6, -16), (.6, -16), (3.4, 6), (3.4, 11), (-3.4, 11), (-3.4, 6)], 1.8, (0, 0, -.9), g, 'xy', b=.5)
    extr([(-.4, -11), (.4, -11), (2.2, 5), (2.2, 9), (-2.2, 9), (-2.2, 5)], .9, (0, 0, .85), 'enamel#959ea8', 'xy', b=.25)
    box(2.4, 3.4, 1.2, (0, 5.6, 1.7), g, b=.2)
    box(3.0, 1.2, .8, (0, 5.2, 2.9), g, b=.2)
    box(2.8, .1, .22, (0, 4.58, 3.25), 'glow#8fd8ff')
    for y in (-7, -3, 1):
        cyl(.7, .35, (0, y, 1.7), 'gunmetal')
        box(.9, .9, .4, (0, y, 2.0), g, b=.1)
        for s in sides():
            cyl(.09, 1.7, (s*.22, y-1.0, 2.2), 'darksteel', axis='y')
    for s in sides():
        for i in range(12):
            box(.08, .5, .12, (s*(1.6+i*.166), -8+i*1.2, .15), 'glow#ffe2a0', (0, 0, -s*7.2))
        box(.9, 5, 1.2, (s*3.6, 7.6, -.6), 'gunmetal', b=.2)
    for x in (-2.4, -.8, .8, 2.4):
        engine(.62, 2.0, (x, 11.3, 0), glow='glow#ff7a3a')
    rod((0, 6.5, 3.6), (0, 6.8, 5.6), .06, 'steel')


@asset('scifi', 'escape-pod', SCI+' survival-crafting', 'spaceship capsule crash')
def _():
    lathe([(0, 0), (1.0, .05), (1.25, .3), (1.2, 1.2), (.9, 2.0), (.45, 2.4), (0, 2.45)], m='paint#e4e2da', seg=32, sm=3)
    lathe([(0, 0), (.95, 0), (1.27, .26), (1.27, .4), (0, .4)], (0, 0, -.02), 'carbon', 32)
    torus(1.2, .06, (0, 0, 1.2), R_, seg=36, seg2=8)
    with at(0, -1.12, 1.15, (-9, 0, 0)):
        torus(.36, .07, m='gunmetal', axis='y', seg=28)
        ball(.35, m='gloss#1c3a50', s=(1, .3, 1))
        for i in ring(8, .36, axis='y'):
            cyl(.03, .16, m='steel', axis='y', seg=6)
    for i in ring(4, 1.1, 45):
        box(.3, .22, .3, (0, 0, 1.45), 'gunmetal')
        for s in sides():
            lathe([(.03, 0), (.07, .12), (.055, .12), (0, .02)], (.15, s*.05, 1.6), 'darksteel', 12, rot=(0, 60, 0))
    for i in ring(4, .9):
        rod((0, 0, .3), (.75, 0, -.35), .05, 'steel')
        cyl(.22, .06, (.75, 0, -.4), 'steel', seg=14)
    cyl(.22, .25, (0, 0, 2.4), R_)
    ball(.08, (0, 0, 2.7), 'glow#ff4a3a')


@asset('scifi', 'communications-satellite', 'space-exploration space-trading-sim', 'orbit antenna solar')
def _():
    box(1.0, 1.0, 1.5, (0, 0, 0), 'gold', b=.03)
    for z in (-.01, .75, 1.46):
        box(1.04, 1.04, .06, (0, 0, z), 'steel')
    for s in sides():
        rod((s*.5, 0, .78), (s*1.0, 0, .78), .04)
        for i in range(3):
            x = s*(1.65+i*1.32)
            box(1.24, 1.5, .04, (x, 0, .76), 'gloss#152a5c')
            for k in range(5):
                box(1.22, .012, .05, (x, -.6+k*.3, .755), 'steel', b=0)
            for k in range(4):
                box(.012, 1.5, .05, (x-.45+k*.3, 0, .755), 'steel', b=0)
            box(1.3, .04, .06, (x, .77, .75), 'steel')
    with at(0, 0, 1.5):
        lathe([(0, 0), (.3, .06), (.7, .3), (.8, .4), (.77, .4), (.3, .1), (0, .04)], m=W, seg=36, sm=2)
        for i in ring(3, .6):
            rod((0, 0, .26), (-.6, 0, .85), .015)
        cyl(.07, .12, (0, 0, .8), 'gunmetal')
    for x, y in ((.3, -.3), (-.3, .2)):
        lathe([(0, 0), (.06, 0), (.16, -.3), (.13, -.3), (0, -.1)][::-1], (x, y, 0), 'gunmetal', 16)


@asset('scifi', 'space-station-ring', 'space-exploration colony-sim space-trading-sim', 'orbital habitat')
def _():
    with at(0, 0, 0, (78, 0, 0)):
        torus(8, .85, m=W, seg=64, seg2=12)
        torus(8, .5, (0, 0, .5), 'gunmetal', seg=64, seg2=8)
        for i in ring(32, 8.0):
            box(.12, .55, .3, (.8, 0, -.15), 'glow#ffe2a0')
        for i in ring(4):
            rod((1, 0, 0), (7.4, 0, 0), .32, W, seg=12)
        cyl(1.4, 6, (0, 0, -3), W, seg=24)
        for z in (-3.05, -1.4, 1.2, 2.82):
            cyl(1.55, .25, (0, 0, z), 'gunmetal', seg=24)
        cyl(.9, 1.2, (0, 0, 3), 'gunmetal', seg=18)
        cyl(.6, 1.0, (0, 0, -4), 'gunmetal', seg=18)
        for s in sides():
            rod((0, 0, 5.2), (s*4.5, 0, 5.2), .1)
            box(3.4, 1.6, .06, (s*3.2, 0, 5.2), 'gloss#152a5c')
        rod((0, 0, 4), (0, 0, 5.4), .12)


@asset('scifi', 'moon-lander', 'space-exploration walking-sim', 'lunar module apollo')
def _():
    lathe([(0, 0), (2.0, 0), (2.0, 1.3), (0, 1.3)], (0, 0, 1.2), 'gold', 8, soft=10)
    lathe([(0, 0), (1.3, 0), (1.55, .5), (1.5, 1.5), (.9, 2.0), (0, 2.05)], (0, 0, 2.55), 'metal#a9adb2', 10, soft=15)
    lathe([(.25, 0), (.62, -.8), (.56, -.8), (.2, 0)][::-1], (0, 0, 1.2), 'gunmetal', 20)
    for i in ring(4, 0, 45):
        rod((1.8, 0, 2.3), (3.4, 0, .15), .09, 'gold')
        for s in sides():
            rod((1.7, s*.5, 1.3), (3.0, 0, .65), .05, 'gold')
        lathe([(0, .08), (.3, .05), (.45, .12), (.47, .1), (.3, 0), (0, 0)][::-1], (3.4, 0, 0), 'steel', 18)
        for s in sides():
            lathe([(.04, 0), (.1, .18), (.08, .18), (0, .02)], (1.45, s*.12, 3.6), 'darksteel', 10, rot=(s*70, 0, 0))
    for s in sides():
        extr([(0, 0), (.4, .1), (.1, .45)], .06, (s*.6-.2, -1.42, 3.4), 'gloss#15202a')
    box(.8, .1, .9, (0, -1.45, 2.65), 'darksteel')
    for i in range(6):
        rod((-.22, -2.05-i*.2, 2.3-i*.4), (.22, -2.05-i*.2, 2.3-i*.4), .025)
    for s in sides():
        rod((s*.22, -1.9, 2.55), (s*.22, -3.1, .2), .03)
    lathe([(0, 0), (.4, .12), (.42, .15), (0, .04)], (.7, 0, 4.8), W, 18, rot=(-30, 20, 0))
    rod((.7, 0, 4.4), (.7, 0, 4.8), .03)


@asset('scifi', 'asteroid-mining-ship', 'space-trading-sim space-exploration idle-and-incremental', 'spaceship drill industrial')
def _():
    y = 'enamel#d8962a'
    box(2.2, 3.4, 1.6, (0, .4, 0), y, b=.25)
    box(1.3, 1.4, 1.1, (0, -1.7, .5), y, b=.2)
    box(1.1, .1, .6, (0, -2.4, .8), 'gloss#1d3346', b=.04)
    for s in sides():
        beam((s*1.1, -.6, .6), (s*1.7, -2.4, .2), .22, .3, 'gunmetal')
        beam((s*1.7, -2.4, .2), (s*1.1, -3.6, -.1), .2, .26, 'gunmetal')
        cyl(.6, 2.2, (s*1.6, 1.0, .5), 'gunmetal', axis='y', seg=18)
        engine(.42, 1.6, (s*1.6, 2.5, .5), glow='glow#6ad0ff')
        box(.12, .5, .3, (s*1.12, .3, .7), 'black')
    with node('drill', 0, -2.4, .1, (90, 0, 0)):
        cyl(.42, .5, m='gunmetal')
        lathe([(0, 0), (.4, 0), (.3, .5), (.16, 1.1), (0, 1.5)], (0, 0, .5), 'steel', 16)
        for k in range(2):
            tube([((.42-.4*t)*math.cos(t*14+k*math.pi), (.42-.4*t)*math.sin(t*14+k*math.pi), .5+1.4*t) for t in np.linspace(0, .95, 26)], [.05, .02], 'darksteel', 5, 0)
    for i in range(3):
        rock(.6, .6, .5, (-.5+i*.5, .9+.3*(i % 2), 1.5), 'stone#7a6a5c', sub=2)
    box(1.9, 2.0, .3, (0, 1.1, 1.5), 'gunmetal')


# ---- road vehicles
SPORT = ((-.5, .84), (.3, 1.19), (.75, 1.2), (1.6, .9))
for name, c, words, kw in (
    ('hatchback-lime', '#8fb63a', 'compact', dict(L=3.8, W=1.7, wb=2.4, cab=((-.75, .92), (-.1, 1.46), (1.35, 1.44), (1.72, .95)), hood=.88, boot=.93)),
    ('sports-car-red', '#c4201f', 'supercar coupe race', dict(L=4.4, W=1.9, cab=SPORT, hood=.83, boot=.92, nose=.64, r=.34, clear=.14, rim='gunmetal', hub=.72)),
    ('muscle-car-orange', '#d8661f', 'american coupe v8', dict(L=4.8, W=1.88, wb=2.8, cab=((-.2, .9), (.35, 1.3), (1.0, 1.3), (1.85, .92)), hood=.88, boot=.92, nose=.7, r=.35, hub=.6)),
    ('police-cruiser', '#17191d', 'cop patrol', dict(L=4.8, wb=2.85)), ('suv-forest-green', '#35523e', 'offroad family', dict(L=4.6, W=1.9, cab=((-.95, 1.15), (-.45, 1.74), (1.75, 1.72), (2.05, 1.15)), hood=1.08, boot=1.12, nose=.86, r=.38, clear=.32)),
    ('limousine-black', '#141417', 'luxury long', dict(L=7.6, W=1.85, wb=5.5, cab=((-2.2, .95), (-1.6, 1.46), (2.5, 1.46), (3.1, .98)), hood=.9)),
):
    def build(name=name, c=c, kw=kw):
        car(c, **kw)
        if name == 'police-cruiser':
            box(1.2, .28, .1, (0, .3, 1.44), 'black', b=.02)
            for s in sides():
                box(.5, .24, .12, (s*.32, .3, 1.5), 'glow#2f6aff' if s < 0 else 'glow#ff2f2f', b=.03)
                box(.02, 1.9, .3, (s*.888, .1, .4), 'white', b=.008)
            for x in (-.35, .35):
                box(.06, .06, .5, (x, -2.44, .3), 'gunmetal')
            box(.9, .06, .06, (0, -2.44, .72), 'gunmetal')
        elif name == 'sports-car-red':
            for x in (-.6, .6):
                box(.06, .2, .2, (x, 2.0, .88), 'black')
            box(1.7, .3, .05, (0, 2.05, 1.08), 'black')
            for s in sides():
                box(.03, .5, .16, (s*.945, .85, .45), 'black')
        elif name == 'muscle-car-orange':
            for s in sides():
                beam((s*.28, -2.05, .845), (s*.28, -.3, .93), .3, .02, 'black')
            box(.22, .5, .1, (0, -1.1, .87), 'black', b=.03)
        elif name == 'suv-forest-green':
            for s in sides():
                rod((s*.62, -.3, 1.84), (s*.62, 1.6, 1.82), .025, 'black')
                for y in (-.3, 1.6):
                    rod((s*.62, y, 1.7), (s*.62, y, 1.84), .02, 'black')
            with at(0, 2.42, .95):
                cyl(.36, .2, m='tyre', axis='y', seg=28)
                cyl(.2, .22, m='steel', axis='y', seg=20)
        elif name == 'limousine-black':
            for s in sides():
                for y in (-1.0, 1.7):
                    box(.03, .08, .5, (s*.77, y, .95), 'black')
                box(.02, 6.4, .03, (s*.92, .1, .62), 'chrome')
    asset('city', name, CITY+' arcade-racer', 'car vehicle '+words)(build)


def truck(c, bed, L=6.2, W=2.0, H=2.2, cabl=1.7, r=.42, dual=True):
    """Cab-over lorry. bed(y0, y1, z) builds whatever sits behind the cab."""
    f = -L/2
    c = 'paint'+c
    box(W*.42, L-.5, .22, (0, .1, r+.1), 'gunmetal')
    carve(lambda: extr([(f, r), (f, r+.75), (f+.12, r+.95), (f+.42, H), (f+cabl, H), (f+cabl, r)], W, m=c, plane='yz', b=.07),
          lambda: cyl(r*1.2, W*2, (0, f+.95, r), axis='x', seg=28))
    beam((0, f+.115, r+1.0), (0, f+.37, H-.1), W*.86, .05, 'gloss#1c2730')
    for s in sides():
        extr([(f+.5, r+.95), (f+.68, H-.12), (f+cabl-.18, H-.12), (f+cabl-.18, r+.95)], .03, (s*W/2, 0, 0), 'gloss#1c2730', 'yz', b=.01)
        box(.34, .06, .17, (s*W*.36, f, r+.4), 'glow#f4f7ff', b=.03)
        tube([(s*W/2, f+.45, H-.3), (s*(W/2+.2), f+.3, H-.3), (s*(W/2+.2), f+.3, H-.7)], .015, 'black', sm=0)
        box(.12, .05, .36, (s*(W/2+.2), f+.28, H-.75), 'black', b=.02)
        box(.014, .16, .03, (s*W/2, f+cabl-.3, r+.75), 'chrome')
        with node(f"wheel_f{'l' if s > 0 else 'r'}", s*(W/2-.15), f+.95, r):
            wheel(r, .26, side=s, spokes=0, hub=.55)
        with node(f"wheel_r{'l' if s > 0 else 'r'}", s*(W/2-.2), L/2-1.2, r):
            wheel(r, .42 if dual else .28, side=s, spokes=0, hub=.55)
        box(.2, .05, .1, (s*W*.4, L/2-.02, r+.12), 'glow#d01f1f')
    box(W*.96, .14, .24, (0, f-.01, r-.12), 'black', b=.04)
    box(W*.5, .04, .22, (0, f, r+.36), 'black')
    box(W*.7, .1, .1, (0, L/2-.05, r), 'black')
    bed(f+cabl+.08, L/2, r+.32)


@asset('city', 'pickup-truck-blue', CITY+' farming-sim', 'vehicle utility')
def _():
    car('#2a4d73', L=5.2, W=1.92, wb=3.2, cab=((-.95, 1.08), (-.4, 1.68), (.65, 1.68), (.78, 1.06)), hood=1.02, boot=1.02, nose=.82, r=.39, clear=.34)
    box(1.6, 1.62, .06, (0, 1.68, 1.0), 'black')
    for s in sides():
        box(.12, 1.7, .1, (s*.84, 1.68, 1.0), 'paint#2a4d73')
    for y in (.92, 2.46):
        box(1.78, .1, .1, (0, y, 1.01), 'paint#2a4d73')
    tube([(-.75, .98, 1.0), (-.68, .95, 1.75), (.68, .95, 1.75), (.75, .98, 1.0)], .035, 'black', 10, 3)


@asset('city', 'delivery-van-white', CITY+' job-simulator', 'vehicle courier')
def _():
    def bed(a, b, z):
        box(2.05, b-a, 1.95, (0, (a+b)/2, z), 'white', b=.05)
        for s in sides():
            box(.02, b-a-.5, .5, (s*1.03, (a+b)/2, z+.7), 'paint#e07a24', b=.008)
            box(.94, .04, 1.7, (s*.49, b, z+.12), 'paint#d8d5cc')
            rod((s*.12, b+.04, z+.2), (s*.12, b+.04, z+1.7), .015)
    truck('#ece9e2', bed, L=5.4, r=.36, dual=False)


@asset('city', 'ambulance', CITY, 'vehicle emergency medical')
def _():
    def bed(a, b, z):
        box(2.15, b-a, 1.9, (0, (a+b)/2, z), 'white', b=.06)
        for s in sides():
            box(.02, b-a, .2, (s*1.08, (a+b)/2, z+.45), 'paint#d8352b', b=.008)
            box(.02, .22, .7, (s*1.08, (a+b)/2, z+.95), 'paint#d8352b', b=.008)
            box(.022, .7, .22, (s*1.08, (a+b)/2, z+1.19), 'paint#d8352b', b=.008)
            box(.3, .3, .14, (s*.85, a+.25, z+1.88), 'glow#ff3b2e' if s > 0 else 'glow#3b7aff', b=.03)
            box(.95, .04, 1.6, (s*.5, b, z+.15), 'paint#e4e1d8')
        box(1.2, .25, .13, (0, a-.8, 2.2), 'glow#ff3b2e', b=.03)
    truck('#ece9e2', bed, L=5.8, r=.38)


@asset('city', 'fire-engine', CITY, 'vehicle emergency truck ladder')
def _():
    c = 'paint#c4201f'

    def bed(a, b, z):
        box(2.3, b-a, 1.75, (0, (a+b)/2, z), c, b=.05)
        for s in sides():
            for i in range(3):
                y = a+.75+i*1.35
                box(.03, 1.2, 1.0, (s*1.15, y, z+.55), 'steel')
                for k in range(7):
                    box(.045, 1.16, .025, (s*1.15, y, z+.62+k*.13), 'darksteel', b=0)
            box(.02, b-a, .16, (s*1.155, (a+b)/2, z+.3), 'white', b=.008)
        with at(0, a-.3, z+1.95, (4, 0, 0)):
            for s in sides():
                box(.07, 5.4, .12, (s*.32, 2.6, 0), 'steel')
            for i in range(16):
                rod((-.32, .1+i*.34, .06), (.32, .1+i*.34, .06), .02)
        box(1.7, .3, .16, (0, a-1.2, 2.55), 'glow#3b7aff', b=.04)
        cyl(.2, .16, (0, b, z+.7), 'steel', axis='y')
    truck('#c4201f', bed, L=7.6, W=2.3, H=2.55, cabl=2.2, r=.5)


# ---- trees
def tree(h, r, leafm, size, count, L=.36, w=.24, lv=2, n=7, spread=60, tint=('#3f7a2e', '#8cc152'), bark='bark', flat=.75, **kw):
    t = branches(h, r, lv, n, spread=spread, m=bark, **kw)
    if count:
        foliage(t, size, count, L, w, leafm, flat=flat, tint=tint)
    return t


NAT = WILD+' farming-sim'
for name, words, kw in (
    ('birch-tree', 'forest white bark', dict(h=6.2, r=.16, size=.8, count=34, L=.26, w=.2, spread=42, tint=('#6a9a35', '#c4d864'), bark='bark#d8d2c4', start=.45)),
    ('maple-tree-autumn', 'fall orange leaves', dict(h=5.0, r=.26, size=1.0, count=52, L=.34, w=.32, tint=('#a8321c', '#f0a02e'))),
    ('cherry-blossom-tree', 'sakura spring pink', dict(h=4.2, r=.24, size=.95, count=62, L=.2, w=.18, spread=72, tint=('#e08aa8', '#fbdce4'), bark='bark#4f3c36', gnarl=.12)),
    ('dead-tree-gnarled', 'horror spooky bare', dict(h=5.0, r=.3, size=1, count=0, spread=66, gnarl=.17, bark='bark#5a5048', n=8)),
    ('olive-tree-ancient', 'mediterranean', dict(h=3.2, r=.42, size=.75, count=52, L=.18, w=.06, spread=60, gnarl=.16, tint=('#5a6e42', '#aab98a'), bark='bark#7d7263')),
):
    asset('nature', name, NAT, 'tree '+words)(lambda kw=kw: tree(leafm='leaf', **kw) and None)


@asset('nature', 'willow-tree-weeping', NAT, 'tree lake')
def _():
    t = branches(4.6, .34, 2, 8, spread=58, up=1.2)
    for i, (p, d) in enumerate(t):
        for k in range(2):
            a = rand(0, TAU)
            r, l = rand(.3, .9), min(rand(1.5, 2.8), p[2]-.4)
            q = [p+np.array([math.cos(a)*r*f, math.sin(a)*r*f, .15*math.sin(f*3)-l*f**2]) for f in np.linspace(0, 1, 6)]
            plume(q, .26, 11, tint=('#5a8a35', '#b8d070'), w=.03, sweep=.9, droop=.5, r=(.012, .003), ends=.6)


@asset('nature', 'cypress-tree-italian', NAT, 'tree tall narrow')
def _():
    tube([(0, 0, 0), (0, 0, 6)], [.14, .03], 'bark', 9, 3)
    tips = [(np.array([.38*math.sin(math.pi*min(1, .25+f))*math.cos(i*2.4)*.6, .38*math.sin(math.pi*min(1, .25+f))*math.sin(i*2.4)*.6, .7+6*f]), None) for i, f in enumerate(np.linspace(0, .97, 44))]
    for i, tip in enumerate(tips):
        foliage([tip], .5*math.sin(math.pi*min(1, .2+.8*i/44))**.8+.08, 52, .24, .07, tint=('#234226', '#57804a'), flat=1.3, droop=.1)


@asset('nature', 'baobab-tree', NAT, 'tree savanna africa')
def _():
    lathe([(0, 0), (1.5, 0), (1.25, .5), (1.2, 2.2), (1.0, 3.6), (.6, 4.3), (0, 4.5)], m='bark#8f7a66', seg=42, sm=4, flute=(7, .05))
    tips = []
    for i in range(8):
        with at(rot=(0, 0, i*45)):
            q = [(.4, 0, 3.7), (1.2, 0, 4.7), (2.0, rand(-.4, .4), 5.1), (2.7, rand(-.6, .6), 5.7)]
            tube(q, [.36, .22, .12, .04], 'bark#8f7a66', 8)
            for j in (2, 3):
                p = rotm((0, 0, i*45)) @ np.array(q[j])
                tips.append((p+[0, 0, .15], None))
    foliage(tips, .8, 48, .3, .16, flat=.4, tint=('#4f7a34', '#a4b85a'))


@asset('nature', 'bonsai-pine', HOME+' walking-sim', 'tree japanese pot')
def _():
    box(.36, .24, .07, (0, 0, .015), 'ceramic#3f5a6b', b=.015, taper=1.1)
    for x in sides():
        box(.05, .2, .02, (x*.12, 0, 0), 'ceramic#3f5a6b')
    box(.35, .22, .012, (0, 0, .08), 'soil')
    moss(.14, (.0, 0, .09), (1.1, .7, .14))
    tube([(-.02, 0, .08), (.05, 0, .16), (-.05, .01, .25), (.04, 0, .34), (.02, 0, .42)], [.03, .024, .018, .013, .006], 'bark', 9)
    for p, r in (((.13, -.01, .24), .08), ((-.15, .02, .29), .09), ((.12, .02, .36), .075), ((.01, 0, .45), .085)):
        tube([(p[0]*.25, 0, p[2]-.03), (p[0]*.7, p[1], p[2]-.01), p], [.009, .005], 'bark', 6)
        foliage([(np.array(p)+[0, 0, .015], None)], r, 260, .03, .007, flat=.38, tint=('#2f5a35', '#7fa85a'), droop=0)
    rock(.05, .04, .035, (.12, -.06, .09), 'slate', sub=2)


@asset('nature', 'bamboo-grove', NAT+' stealth-action', 'plant asia')
def _():
    for i in range(12):
        a, r, h = i*2.4, .16*math.sqrt(i)+.04, rand(3.2, 4.8)
        x, y, R = r*math.cos(a), r*math.sin(a), rand(.028, .042)
        with at(x, y, 0, (rand(-4, 4), rand(-4, 4), 0)):
            p = []
            n = 11
            for k in range(n):
                f = 1-.55*k/n
                p += [(R*f*1.12, h*k/n), (R*f, h*(k+.05)/n), (R*f*.98, h*(k+.94)/n)]
            lathe([(0, 0)]+p+[(0, h)], m='leaf#8aa84a', seg=9)
            foliage([(np.array([.12*math.cos(k*2.1), .12*math.sin(k*2.1), h*(.5+.07*k)]), None) for k in range(8)], .28, 9, .26, .035, tint=('#4f7f34', '#a6c763'), droop=.6)


# ---- produce
G = 'gloss'
for name, words, fn in (
    ('orange-citrus', 'fruit', lambda: fruit([(0, .002), (.012, 0), (.036, .02), (.04, .04), (.034, .062), (.01, .077), (0, .075)], 'food#f08a1e', stem=(.002, .004, 0), leaves=1)),
    ('pear-green', 'fruit', lambda: fruit([(0, .004), (.012, 0), (.034, .02), (.036, .04), (.026, .066), (.016, .09), (.008, .1), (0, .098)], G+'#a9c04a', stem=(.0015, .022, .006), leaves=1, tint=('#c8b84a', '#8db43e'))),
    ('tomato-vine', 'vegetable', lambda: (fruit([(0, .004), (.014, 0), (.036, .016), (.041, .034), (.03, .056), (.01, .058), (0, .054)], G+'#d2301f', flute=(5, .03), seg=30, stem=(.002, .012, .003)),
                                          [leaf(.03, .009, (0, 0, .057), 'leaf#4f8a34', (0, 5, 0), t=.0006, droop=.5) for i in ring(6)])),
    ('eggplant-purple', 'vegetable aubergine', lambda: (fruit([(0, 0), (.02, .004), (.04, .035), (.038, .075), (.024, .12), (.017, .145), (0, .15)], G+'#3c1a48', stem=(.005, .03, .008)),
                                                        [leaf(.04, .022, (0, 0, .15), 'leaf#5f8a3e', (0, 40, 0), t=.001, droop=.4) for i in ring(5)])),
    ('pumpkin-orange', 'vegetable halloween autumn', lambda: fruit([(0, .02), (.05, 0), (.13, .04), (.155, .1), (.13, .17), (.05, .2), (0, .18)], G+'#e07a1a', seg=60, flute=(10, .06), stem=(.018, .06, .025))),
):
    asset('food', name, FOOD+' virtual-pet', words)(lambda fn=fn: fn() and None)


@asset('food', 'banana-bunch', FOOD+' maze-chase', 'fruit')
def _():
    for i in range(5):
        with at(0, 0, .12, (0, 0, -40+i*20)):
            q = [(.0, 0, 0), (.035, 0, -.02), (.075, 0, -.06), (.085, 0, -.11), (.065, 0, -.155), (.058, 0, -.17)]
            tube(q, [.006, .012, .0185, .019, .013, .005], G+'#f2cc36', 6, 4, soft=35)
            ball(.0055, (.057, 0, -.171), 'black', seg=6, rows=4)
    cyl(.013, .03, (0, 0, .112), 'bark#6b5a2a', r2=.009, seg=8)


@asset('food', 'grapes-purple', FOOD, 'fruit wine')
def _():
    for i in range(46):
        f = i/45
        z, R = .02+.15*f, .012+.05*math.sin(math.pi*min(1, f*.62+.05))**1.1
        a = i*2.4
        ball(rand(.0115, .0135), (R*math.cos(a)*rand(.8, 1), R*math.sin(a)*rand(.8, 1), z), G+pick('#4a1f5e', '#5c2a70', '#3c1850'), seg=10, rows=7)
    tube([(0, 0, .16), (.004, 0, .195), (.02, 0, .215)], [.003, .004], 'bark', 6)
    leaf(.09, .085, (.005, 0, .19), 'leaf#5d8f3c', (0, 10, 160), t=.001, n=6)


@asset('food', 'watermelon-sliced', FOOD, 'fruit summer')
def _():
    with at(0, .05, .1, (0, 90, 0)):
        lathe([(0, -.14), (.05, -.13), (.09, -.07), (.1, 0), (.09, .07), (.05, .13), (0, .14)], m=G+'#3f7f35', seg=32, sm=4)
        for i in ring(9):
            tube([(1.005*r, .006*math.sin(k*3), z) for k, (r, z) in enumerate(((.05, -.13), (.09, -.07), (.1, 0), (.09, .07), (.05, .13)))], [.003, .008, .009, .008, .003], G+'#1f4a22', 5, 4, flat=.3)
    for x, a in ((-.06, 12), (.07, -10)):
        with at(x, -.13, 0, (0, 0, a)):
            for r, t, c, d in ((.1, .024, G+'#3f7f35', 4), (.095, .0246, 'food#e8efc8', 2), (.088, .0252, 'food#e2433c', 0)):
                extr(arc(r, d, 180-d, 20)*[1, -1]+[0, .1], t, m=c, b=.001)
            for i in range(9):
                t = math.radians(200+i*17.5)
                for s in sides():
                    ball(.0032, (.066*math.cos(t), s*.0126, .1+.066*math.sin(t)), 'black', s=(.7, .4, 1.2), seg=6, rows=4)


@asset('food', 'carrot-bunch', FOOD+' endless-runner', 'vegetable farm')
def _():
    for i, (x, a) in enumerate(((-.03, 6), (0, 0), (.032, -7))):
        with at(x, .01*(i % 2), .02, (0, 90, 90+a)):
            lathe([(0, -.19), (.004, -.17), (.012, -.08), (.018, -.015), (.012, 0), (0, .002)], m='food#ea7a1e', seg=14, sm=3, flute=(3, .03))
            for k in range(5):
                torus(.0165-.0022*k, .0008, (0, 0, -.025-k*.027), 'food#c8611a', seg=14, seg2=4)
            for j in range(4):
                b = j*1.7
                plume([(0, 0, 0), (.012*math.cos(b), .012*math.sin(b), .05), (.04*math.cos(b), .04*math.sin(b), .13)], .03, 12, tint=('#3f7a2e', '#8cc152'), w=.003, r=(.0025, .001))


@asset('food', 'corn-cob', FOOD, 'vegetable maize farm')
def _():
    with at(0, 0, .035, (0, 90, 20)):
        lathe([(0, -.1), (.02, -.095), (.024, -.05), (.021, .04), (.01, .09), (0, .1)], m='food#e8c23a', seg=20)
        for k in range(26):
            z = -.088+k*.0068
            r = np.interp(z, [-.095, -.05, .04, .09], [.02, .024, .021, .01])
            for i in range(12):
                a = i*TAU/12+(k % 2)*.0
                ball(.0043, (r*math.cos(a), r*math.sin(a), z), G+pick('#f4cf45', '#f0c535'), s=(1, 1.25, .8), rot=(0, 0, math.degrees(a)), seg=6, rows=4)
        for i in range(4):
            with at(rot=(0, 0, i*42-60)):
                sheet(lambda u, v: ((.02+.03*math.sin(u*2.4)*1.0+.03*u*u)*math.cos((v-.5)*1.1*(1-u*.9)), (.03)*math.sin((v-.5)*1.4*(1-u*.85)), -.105+.2*u), 8, 4, 'leaf#8fb352', .0008)
        cyl(.009, .03, (0, 0, -.125), 'leaf#8fb352')
