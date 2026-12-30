"""Batch 6: drinks, toys, tanks and heavy vehicles, ancient temples and landmarks, dinosaurs."""
from families import *  # noqa: F401,F403

DR = 'cooking-and-time-management life-sim tycoon'


def tumbler(r0, r1, h, m='glass', t=.0025, z=0.):
    lathe([(0, z), (r0, z), (r1, h), (r1-t, h), (r0-t, z+.008), (0, z+.008)], m=m, seg=30)


def straw(x, y, h, c, bend=True, z0=.01):
    q = [(x, y, z0), (x*1.5, y*1.3, h)] + ([(x*1.6+.02, y*1.3, h+.02)] if bend else [])
    tube(q, .0032, 'gloss'+c, 8, 0)
    for i in range(6):
        t = (i+.5)/6
        torus(.0033, .0008, (x*(1+.5*t), y*(1+.3*t), z0+(h-z0)*t), 'white', seg=10, seg2=5)


# ---- drinks
@asset('food', 'milkshake-strawberry', DR, 'drink dessert diner')
def _():
    lathe([(0, 0), (.036, 0), (.034, .006), (.012, .014), (.014, .025), (.03, .05), (.042, .16), (.04, .16), (.026, .05), (0, .035)], m='glass', seg=30); lathe([(0, .038), (.025, .052), (.0385, .15), (0, .152)], m='liquid#f4a0b8', seg=28)
    for i, (r, z) in enumerate(((.036, .155), (.028, .17), (.018, .184), (.008, .196))):
        torus(r*.6, r*.52, (0, 0, z), 'snow', seg=22, seg2=9)
    ball(.012, (0, 0, .212), 'gloss#c81e2e'); tube([(0, 0, .222), (.004, 0, .235), (.012, 0, .245)], .0009, 'leaf', 5); straw(.012, .012, .24, '#e8405a')
    for i in range(18):
        a = i*2.4
        rod((.024*math.cos(a), .024*math.sin(a), .176), (.024*math.cos(a)+.004, .024*math.sin(a), .18), .001, 'gloss'+pick('#e84a4a', '#4a9ae8', '#f0c83a', '#5ac05a'), seg=5)


@asset('food', 'cocktail-tropical', DR+' life-sim', 'drink juice umbrella bar')
def _():
    lathe([(0, 0), (.034, 0), (.032, .004), (.005, .01), (.0045, .06), (.02, .075), (.04, .11), (.036, .15), (.041, .172), (.039, .172), (.034, .15), (.038, .11), (.018, .078), (0, .072)], m='glass', seg=32); lathe([(0, .073), (.0175, .078), (.0365, .11), (.0335, .14), (0, .14)], m='liquid#f0902a', seg=28); lathe([(0, .1405), (.0335, .1405), (.034, .155), (0, .156)], m='liquid#e8402a', seg=28)
    with at(-.04, 0, .172, (0, 0, 20)):
        cyl(.022, .006, m='skin#f0a030', axis='y', seg=24); cyl(.0185, .0066, m='gem#f8c860', axis='y', seg=24)
    with at(.02, -.005, .15, (0, 22, 0)):
        rod((0, 0, 0), (0, 0, .09), .001, 'pine')
        lathe([(0, .09), (.034, .072), (.034, .071), (0, .088)], m='cloth#e84a8a', seg=16, flute=(8, .03)); straw(-.012, .0, .08, '#4ac0a0', False, -.05)
    ball(.009, (.03, -.02, .166), 'gloss#c81e2e')


@asset('food', 'hot-chocolate-marshmallow', DR, 'drink cocoa winter mug')
def _():
    cup(.042, .09, .004, (0, 0, 0), 'ceramic#b83a34'); tube([(.041, 0, .07), (.068, 0, .068), (.072, 0, .04), (.04, 0, .022)], .0055, 'ceramic#b83a34', 9, 4); cyl(.0385, .004, (0, 0, .076), 'liquid#5a3018')
    for i in range(6):
        a, r = i*2.4, .008+.004*i
        cyl(.0085, .013, (r*math.cos(a), r*math.sin(a), .077+.003*(i % 2)), pick('snow', 'cloth#f8c8d4'), b=.003, rot=(rand(-30, 30), rand(-30, 30), 0))
    rod((-.02, .015, .06), (-.045, .035, .135), .004, 'skin#a0592a')
    for s in range(4):
        extr(star(6, .009, .004), .001, (.042*math.cos(-2.2+s*.45), .0425*math.sin(-2.2+s*.45), .045), 'white', rot=(0, 0, -36+s*26))


@asset('food', 'teapot-herbal-glass', DR, 'drink tea ceremony')
def _():
    lathe([(0, 0), (.05, 0), (.075, .03), (.078, .06), (.055, .1), (.035, .108), (.033, .108), (.053, .098), (.075, .06), (.072, .032), (.048, .003), (0, .003)], m='glass', seg=36); lathe([(0, .005), (.047, .005), (.07, .032), (.073, .06), (.066, .074), (0, .074)], m='liquid#d8952a', seg=32)
    tube([(.07, 0, .04), (.1, 0, .06), (.115, 0, .1)], [.012, .009, .006], 'glass', 12); tube([(-.045, 0, .1), (-.1, 0, .095), (-.105, 0, .05), (-.072, 0, .035)], .006, 'glass', 9); lathe([(0, .0), (.036, 0), (.03, .012), (.01, .018), (.008, .026), (.012, .034), (0, .038)], (0, 0, .108), 'wood#c8a060', 26)
    lathe([(0, 0), (.018, 0), (.018, .06), (.016, .06), (.016, .002), (0, .002)], (0, 0, .045), 'chrome', 18)
    for i in range(9):
        leaf(.018, .009, (rand(-.03, .03), rand(-.03, .03), rand(.02, .06)), 'leaf#5a7a2a', (rand(0, 60), rand(0, 60), i*40), t=.0005)
    with at(.12, -.1, 0):
        cup(.03, .035, .0025, (0, 0, .004), 'glass'); cyl(.026, .02, (0, 0, .008), 'liquid#d8952a'); lathe([(0, 0), (.04, 0), (.055, .008), (.054, .01), (.038, .003), (0, .003)], m='wood#c8a060', seg=26)


@asset('food', 'smoothie-green-jar', DR+'', 'drink healthy kiwi')
def _():
    lathe([(0, 0), (.036, 0), (.04, .006), (.04, .09), (.032, .102), (.032, .115), (.03, .115), (.03, .1), (.0375, .088), (.0375, .008), (0, .004)], m='glass', seg=32); lathe([(0, .006), (.036, .009), (.036, .086), (.029, .1), (0, .101)], m='liquid#7ab83a', seg=30); tube([(.039, 0, .08), (.066, 0, .076), (.066, 0, .035), (.039, 0, .025)], .005, 'glass', 9); torus(.032, .0018, (0, 0, .108), 'glass', seg=30, seg2=6)
    straw(-.01, .008, .16, '#f0c030', False, .02)
    with at(.024, -.012, .117, (0, 0, -30)):
        cyl(.017, .005, m='skin#7a5a34', axis='y', seg=22); cyl(.0155, .0056, m='gem#8ac83a', axis='y', seg=22); cyl(.005, .006, m='white', axis='y', seg=12)
    for i in range(3):
        leaf(.024, .014, (-.006, -.004, .102), 'leaf#3f9a3a', (0, -50, i*70+100), t=.0006)


@asset('food', 'soda-can-cola', DR+' escape-room-and-hidden-object', 'drink fizzy aluminium')
def _():
    (lathe([(.033, .0121), (.033, .106)], m='gloss#c8242a', seg=36), lathe([(0, .004), (.02, .003), (.024, 0), (.0265, .001), (.033, .012)], m='chrome', seg=36), lathe([(.033, .106), (.027, .118), (.027, .121), (.0255, .121), (.025, .117), (0, .117)], m='chrome', seg=36))
    sheet(lambda u, v: (.0333*math.cos(-math.pi/2+(u-.5)*3.0), .0333*math.sin(-math.pi/2+(u-.5)*3.0), .045+.012*math.sin(u*TAU)+.022*v), 26, 2, 'white', .0004)
    extr(np.c_[circ(1, 20)*[.008, .013]], .0012, (0, -.003, .1172), 'chrome', 'xy', b=.0003, holes=[circ(.004, 12)+[0, .006]]); extr(np.c_[circ(1, 18)*[.007, .009]], .0004, (0, .013, .1172), 'black', 'xy', b=0)
    for i in range(24):
        a, z = rand(0, TAU), rand(.02, .1)
        ball(.0014, (.0331*math.cos(a), .0331*math.sin(a), z), 'glass', s=(1, 1, 1.3), seg=6, rows=4)


@asset('food', 'juice-carton-orange', DR+'', 'drink breakfast box')
def _():
    box(.075, .075, .17, m='white', b=.002); box(.0756, .0756, .085, (0, 0, .03), 'paint#f0922a', b=.002)
    extr([(-.037, 0), (.037, 0), (.003, .038), (-.003, .038)], .074, (0, 0, .17), 'white', 'yz', b=.001); box(.075, .005, .02, (0, 0, .205), 'white', b=.001); cyl(.012, .014, (0, -.021, .186), 'plastic#f0922a', rot=(48, 0, 0), seg=20)
    with at(0, -.0382, .1):
        cyl(.024, .0012, m='gloss#f07a1a', axis='y', seg=28); cyl(.02, .0022, m='white', axis='y', seg=28)
        for i in ring(8, .0105, 0, 'y'):
            ball(.0045, m='gloss#f8a83a', s=(1.6, .4, .9), seg=10, rows=6)
    text('JUICE', .016, (0, -.0385, .05), 'white', t=.0012)
    pass
    with at(.085, -.02, 0):
        lathe([(0, 0), (.024, 0), (.03, .09), (.028, .09), (.022, .006), (0, .006)], m='glass', seg=26); lathe([(0, .007), (.0215, .007), (.027, .072), (0, .072)], m='liquid#f8a020', seg=24)


@asset('food', 'coconut-drink-beach', DR+' survival-crafting', 'drink tropical fruit')
def _():
    lathe([(0, 0), (.04, .004), (.068, .035), (.072, .065), (.06, .1), (.045, .112), (.042, .108), (.055, .09), (.055, .06), (0, .05)], m='bark#5a3a22', seg=32); lathe([(.0445, .1115), (.042, .1125), (.053, .09), (.05, .085), (0, .085)], m='white', seg=30); cyl(.051, .004, (0, 0, .083), 'liquid#e8f0f0')
    straw(.015, .01, .16, '#e85a3a', True, .07)
    with at(-.036, -.022, .11, (20, -25, 0)):
        for i in ring(5, .006):
            leaf(.03, .02, (0, 0, 0), 'leaf#f08ab8', (0, -25, 0), t=.0008)
        ball(.005, (0, 0, .004), 'gloss#f8d84a', seg=10, rows=7)
    for i in range(50):
        a, z = i*2.4, .012+.085*(i/50)
        r = np.interp(z, [.004, .035, .065, .1], [.04, .068, .072, .06])
        rod((r*math.cos(a), r*math.sin(a), z), (r*1.04*math.cos(a+.18), r*1.04*math.sin(a+.18), z+.005), .0007, 'fur#8a6a44', seg=4)
    lathe([(.05, 0), (.055, .008), (.045, .012), (.04, .006)], m='rope', seg=26)


@asset('food', 'coffee-iced-takeaway', DR, 'drink cup cafe to go')
def _():
    lathe([(0, 0), (.028, 0), (.04, .12), (.0385, .12), (.0265, .004), (0, .004)], m='glass', seg=32); lathe([(0, .005), (.0262, .005), (.0325, .06), (0, .06)], m='liquid#5a3018', seg=28); lathe([(0, .0602), (.0326, .0602), (.0365, .1), (0, .1)], m='liquid#c89a6a', seg=28)
    for i in range(7):
        a = i*2.4
        box(.016, .016, .016, (.016*math.cos(a), .016*math.sin(a), .087+.004*(i % 3)), 'gem#d8f0fa', (rand(0, 80), rand(0, 80), 0), b=.003)
    torus(.04, .0025, (0, 0, .12), 'glass', seg=34, seg2=7); lathe([(.039, .122), (.036, .14), (.022, .152), (.007, .155), (.007, .153), (.021, .15), (.034, .139), (.037, .122)], m='glass', seg=32); straw(.0, .0, .2, '#3a7a4a', False, .02)
    lathe([(.0312, .035), (.0365, .082), (.0375, .082), (.0322, .035)], m='paper#b08a5c', seg=32); extr(circ(.012, 22), .0012, (0, -.0358, .058), 'paint#3a7a4a', rot=(6.5, 0, 0))


@asset('food', 'champagne-bucket-ice', DR, 'drink party celebration bottle')
def _():
    lathe([(0, 0), (.07, 0), (.075, .01), (.095, .18), (.102, .185), (.1, .19), (.091, .186), (.071, .014), (0, .01)], m='chrome', seg=40)
    for s in sides():
        torus(.022, .004, (s*.105, 0, .14), 'chrome', axis='y', seg=22, seg2=7)
    for i in range(22):
        a, k = i*2.4, math.sqrt(i/22)
        box(.028, .028, .028, (.074*k*math.cos(a), .074*k*math.sin(a), .16+.02*(i % 3)*.5), 'gem#d8f0fa', (rand(0, 80), rand(0, 80), 0), b=.005)
    with at(.01, .01, .05, (0, 14, 20)):
        lathe([(0, 0), (.042, .002), (.043, .13), (.036, .17), (.017, .22), (.0145, .25), (0, .25)], m='gem#1f4a2a', seg=30); lathe([(.0172, .215), (.0185, .22), (.016, .25), (.018, .275), (.012, .29), (0, .291)], m='gold', seg=26); cyl(.0436, .05, (0, 0, .085), 'paper#f4ecd4', seg=30)
    for s in sides():
        with at(.16, s*.045-.06, 0):
            lathe([(0, 0), (.03, 0), (.028, .003), (.004, .008), (.0035, .08), (.018, .11), (.022, .16), (.019, .2), (.018, .2), (.0205, .16), (.0165, .112), (0, .088)], m='glass', seg=26); lathe([(0, .09), (.016, .112), (.02, .155), (0, .156)], m='liquid#f0d070', seg=22)
            for i in range(8):
                ball(.0012, (rand(-.01, .01), rand(-.01, .01), .11+i*.005), 'white', seg=5, rows=4)


# ---- toys
TY = 'physics-sandbox party-minigames escape-room-and-hidden-object'


@asset('play', 'toy-robot-tin', TY, 'tin toy retro')
def _():
    b, r = 'enamel#7aa8b8', 'gloss#d8402a'
    b = 'gloss#6aa0b4'
    box(.09, .06, .1, (0, 0, .07), b, b=.008); box(.07, .055, .055, (0, 0, .182), b, b=.008); cyl(.015, .014, (0, 0, .169), 'chrome')
    for s in sides():
        cyl(.011, .008, (s*.017, -.029, .212), 'glow#ffd84a*1.1', axis='y', seg=18); torus(.012, .0025, (s*.017, -.03, .212), 'chrome', axis='y', seg=20, seg2=6); cyl(.008, .012, (s*.04, 0, .21), r, axis='x')
        box(.032, .045, .055, (s*.024, 0, .016), 'chrome', b=.004); box(.038, .07, .02, (s*.024, -.008, 0), r, b=.006)
        with node('arm_l' if s > 0 else 'arm_r', s*.054, 0, .15):
            cyl(.014, .016, m='chrome', axis='x'); rod((s*.008, 0, 0), (s*.02, -.045, -.04), .008, 'chrome'); torus(.013, .005, (s*.022, -.056, -.05), r, axis='x', seg=16, seg2=7, arc_=260)
    box(.06, .004, .05, (0, -.031, .1), 'white', b=.001); [cyl(.006, .006, ((i-1)*.018, -.034, .135), 'gloss'+c, axis='y') for i, c in enumerate(('#e84a3a', '#f0c83a', '#4ab05a'))]; cyl(.017, .003, (0, -.034, .115), 'black', axis='y'); rod((0, -.036, .113), (.01, -.036, .122), .0012, r)
    rod((0, 0, .237), (0, 0, .262), .002, 'chrome'); ball(.006, (0, 0, .265), r)
    with node('key', 0, .032, .12):
        rod((0, 0, 0), (0, .025, 0), .004, 'brass'); [torus(.011, .0035, (0, .034, s*.012), 'brass', axis='x', seg=18, seg2=6) for s in sides()]


@asset('play', 'building-blocks-alphabet', TY, 'wooden toy cubes nursery')
def _():
    C = ('#d8402a', '#3f7fc0', '#e8b030', '#4a9a4a')
    for i, (x, y, z, a, t) in enumerate(((-.062, 0, 0, 8, 'A'), (.0, .01, 0, -5, 'B'), (.063, -.005, 0, 12, 'C'), (-.03, .005, .056, -8, 'D'), (.034, 0, .056, 14, 'E'), (.004, 0, .112, 4, 'F'))):
        with at(x, y, z, (0, 0, a)):
            box(.054, .054, .054, m='pine', b=.004)
            for k in range(4):
                with at(rot=(0, 0, k*90)):
                    extr(np.array(rrect(.047, .047, .004, 3)), .002, (0, -.027, .0275), 'paint'+C[(i+k) % 4], b=.0004, holes=[np.array(rrect(.039, .039, .002, 3))]); text(t if k % 2 == 0 else str(i+1), .026, (0, -.0272, .0275), 'paint'+C[(i+k) % 4], t=.0025)


@asset('play', 'rocking-horse-wooden', TY+' survival-horror', 'nursery toy antique')
def _():
    m, c = 'wood#c89a62', 'gloss#c8402a'
    for s in sides():
        extr(np.vstack([[(y, .3-math.sqrt(1.0-y*y)+.72) for y in np.linspace(-.55, .55, 22)], [(y, .36-math.sqrt(1.0-y*y)+.72) for y in np.linspace(.55, -.55, 22)]])-[0, .02], .035, (s*.15, 0, 0), c, 'yz')
        for y in (-.24, .26):
            tube([(s*.08, y*.8, .42), (s*.13, y*1.1, .25), (s*.15, y*1.15, .09)], [.045, .028, .03], m, 10)
    sdf([((0, -.22, .46), (0, .24, .47), .12, .125, '#c89a62'), ((0, -.24, .5), (0, -.36, .72), .085, .06, '#c89a62'), ((0, -.36, .74), (0, -.5, .66), .06, .036, '#c89a62')]+[((s*.03, -.34, .78), (s*.035, -.335, .83), .016, .006, '#c89a62') for s in sides()], .03, 40, 'wood#ffffff')
    for i in range(9):
        t = i/8
        ball(.035, (0, -.2-.13*t+.03, .56+.26*t), 'rope#f0e0b8', s=(.5, 1, 1.1), seg=10, rows=7)
    tube([(0, .33, .52), (0, .43, .5), (0, .46, .38), (0, .43, .3)], [.02, .04, .035, .008], 'rope#f0e0b8', 9)
    extr(spline([(-.1, .0), (.0, -.02), (.12, .03), (.12, .055), (0, .015), (-.09, .045)], 3, True), .2, (0, .02, .59), c, 'yz', b=.02); rod((-.15, -.27, .66), (.15, -.27, .66), .015, m); eyes(.056, -.42, .755, .012, 'black') ; torus(.05, .007, (0, -.44, .7), c, (65, 0, 0), seg=22, seg2=6)


@asset('play', 'dolls-house-pink', TY, 'toy miniature home')
def _():
    w, p = 'white', 'paint#f0a8bc'
    box(.8, .4, .03, m='pine'); box(.76, .02, .62, (0, .18, .03), p); [box(.02, .36, .62, (x, 0, .03), p) for x in (-.37, .37)]; box(.02, .34, .6, (.02, 0, .035), w); box(.72, .34, .02, (0, 0, .33), 'pine'); box(.76, .38, .02, (0, 0, .65), 'pine')
    gable(.8, .4, .3, (0, 0, .67), 'paint#c85a7a', p, .03, .02)
    window(.12, .14, (0, -.2, .7), frame='white', t=.02, lit='glow#ffe0a0*.6')
    with at(-.18, .06, .35):
        box(.13, .2, .05, m=w); box(.12, .19, .025, (0, 0, .045), 'cloth#a8c8e8', b=.01); box(.13, .015, .12, (0, .1, 0), w); box(.07, .04, .02, (0, .065, .068), 'white', b=.008)
    with at(.2, .08, .35):
        cyl(.04, .07, m='white'); box(.13, .06, .05, (.0, .06, 0), 'gloss#f4f4f0', b=.012)
    with at(-.2, .02, .04):
        cyl(.07, .01, (0, 0, .08), 'oak'); cyl(.01, .08, m='oak'); [cyl(.022, .045, (x, 0, 0), 'paint#e86a8a') for x in (-.1, .1)]
    with at(.2, .1, .04):
        box(.2, .07, .05, m='cloth#7ac0b8', b=.015); box(.2, .025, .11, (0, .04, 0), 'cloth#7ac0b8', b=.012)
    for x, z in ((-.18, .5), (.2, .5), (-.18, .18), (.2, .2)):
        box(.1, .006, .09, (x, .168, z), 'glow#cfe8ff*.5'); [box(.11, .01, .01, (x, .166, z+q), w) for q in (-.005, .09)]
    cyl(.03, .12, (.28, .08, .8), 'brick')


@asset('play', 'spinning-top-striped', TY+' one-tap-casual', 'tin toy')
def _():
    with node('top', 0, 0, .005, (12, 0, 0)):
        lathe([(0, 0), (.008, .008), (.012, .03), (.06, .06)], m='chrome', seg=26)
        for i, (a, b, c) in enumerate((((.06, .06), (.09, .085), '#d8402a'), ((.09, .085), (.092, .1), '#f0c030'), ((.092, .1), (.075, .12), '#3f7fc0'), ((.075, .12), (.045, .135), '#f4f0e4'), ((.045, .135), (.012, .142), '#4a9a4a'))):
            lathe([a, ((a[0]+b[0])/2*1.01, (a[1]+b[1])/2), b], m='gloss'+c, seg=40)
        cyl(.008, .09, (0, 0, .14), 'chrome'); lathe([(0, 0), (.014, 0), (.02, .012), (.016, .03), (0, .034)], (0, 0, .225), 'gloss#d8402a', 20)
        for i in ring(10, .0835):
            ball(.006, (0, 0, .111), 'gold', s=(.6, 1, 1), seg=8, rows=6)


@asset('play', 'yo-yo-and-marbles', TY+' physics-puzzle', 'toy glass balls')
def _():
    with at(-.03, 0, .03, (0, 0, 25)):
        for s in sides():
            lathe([(0, .004), (.012, .004), (.028, .006), (.03, .01), (.024, .018), (0, .02)], (0, 0, 0), 'gloss#d8302a', 34, (0, s*90, 0)); lathe([(0, .0195), (.012, .02), (0, .0212)], (0, 0, 0), 'gold', 20, (0, s*90, 0))
        cyl(.01, .01, m='white', axis='x')
    tube([(-.02, 0, .04), (.0, -.03, .058), (.02, -.06, .003), (.0, -.09, .002), (-.04, -.08, .002), (-.05, -.06, .002)], .0011, 'white', 6); torus(.009, .0011, (-.058, -.056, .002), 'white', seg=16, seg2=5)
    for i, (x, y, r, c, d) in enumerate(((.03, .0, .012, '#4aa8e0', '#f4f4f0'), (.055, -.02, .012, '#5ac06a', '#f0d03a'), (.05, .03, .015, '#e8703a', '#f8e8c0'), (.08, .01, .012, '#a05ad0', '#f0a0d0'), (.03, -.035, .009, '#e0c030', '#d0402a'))):
        ball(r, (x, y, r), 'gem'+c, seg=20, rows=14)
        for k in range(3):
            a = k*TAU/3
            tube([(x+r*1.005*math.cos(a+t)*math.sin(t+.3), y+r*1.005*math.sin(a+t)*math.sin(t+.3), r+r*1.005*math.cos(t+.3)) for t in np.linspace(0, 2.5, 9)], [.0004]+[.0016]*7+[.0004], 'gloss'+d, 6, 0)


@asset('play', 'toy-train-wooden', TY, 'nursery railway')
def _():
    for k, (y, c) in enumerate(((-.12, '#d8402a'), (.02, '#3f7fc0'), (.15, '#4a9a4a'))):
        with node(f'car_{k+1}', 0, y, 0):
            box(.06, .11, .016, (0, 0, .02), 'pine', b=.004)
            for s in sides():
                for q in sides():
                    cyl(.017, .01, (s*.034, q*.034, .017), 'paint#e8b030' if k else 'paint#3a3f48', axis='x', seg=22, b=.002); cyl(.004, .012, (s*.034, q*.034, .017), 'pine', axis='x', seg=10)
            if k == 0:
                cyl(.022, .068, (0, -.02, .06), 'paint'+c, axis='y', b=.003); box(.052, .038, .058, (0, .034, .036), 'paint'+c, b=.003); box(.062, .05, .01, (0, .034, .094), 'paint#3a3f48', b=.003); lathe([(0, 0), (.008, 0), (.008, .018), (.014, .032), (0, .032)], (0, -.036, .078), 'paint#e8b030', 18); cyl(.012, .006, (0, -.056, .06), 'paint#e8b030', axis='y')
            elif k == 1:
                [cyl(.018, .036, (0, q*.027, .036), 'pine') for q in sides()]; [cyl(.0185, .01, (0, q*.027, .05), 'paint'+c) for q in sides()]
            else:
                box(.052, .1, .03, (0, 0, .036), 'paint'+c, b=.003); [extr([(-.018, 0), (.018, 0), (0, .03)], .03, (0, q*.027, .066), 'pine') for q in sides()]
            if k:
                rod((0, -.05, .028), (0, -.075, .028), .003, 'steel')


@asset('play', 'slide-playground-tower', TY+' life-sim', 'park climbing frame children')
def _():
    r, b, y = 'gloss#d8402a', 'gloss#3f7fc0', 'gloss#f0c030'
    for x in sides():
        for q in sides():
            cyl(.06, 2.9, (x*.65, q*.65, 0), b); ball(.08, (x*.65, q*.65, 2.92), y)
    box(1.3, 1.3, .08, (0, 0, 1.4), 'rubber#3a3f48'); hip(1.6, 1.6, .7, (0, 0, 2.75), 'gloss#d8402a')
    for s in sides():
        for i in range(6):
            rod((s*.65, -.5+i*.2, 1.48), (s*.65, -.5+i*.2, 2.2), .02, y, seg=8)
        rod((s*.65, -.65, 2.2), (s*.65, .65, 2.2), .03, y); rod((s*.65, -.65, 1.58), (s*.65, .65, 1.58), .03, y)
    P = spline([(0, -.65, 1.5), (0, -1.0, 1.4), (0, -2.3, .5), (0, -2.75, .28), (0, -3.1, .26)], 5)
    n = len(P)
    sheet(lambda u, v: tuple(np.array(P[min(n-1, int(round(v*(n-1))))])+[(u-.5)*.62, 0, .16*(2*u-1)**4]), 14, n-1, r, .03)
    [tube([(x*.31, p[1]+.012, p[2]+.17) for p in P], .034, y, 8, 0) for x in sides()]; [rod((x*.25, -2.75, 0), (x*.25, -2.75, .28), .03, b) for x in sides()]
    for s in sides():
        beam((s*.3, 1.35, 0), (s*.3, .65, 1.48), .05, .09, y, (1, 0, 0))
    for i in range(6):
        t = (i+.5)/6
        box(.6, .16, .04, (0, 1.35-.7*t, 1.48*t), 'rubber#3a3f48')
    tube([(.65, 0, 2.6), (1.0, 0, 2.55), (1.05, 0, 2.3), (1.05, 0, 0)], .03, y, 9)


@asset('play', 'swing-set-double', TY+' walking-sim', 'park playground children')
def _():
    for x in sides():
        for q in sides():
            rod((x*1.7, q*.8, 0), (x*1.5, 0, 2.3), .05, 'gloss#3f9a5a')
        rod((x*1.63, .5, .85), (x*1.63, -.5, .85), .035, 'gloss#3f9a5a')
    cyl(.06, 3.3, (0, 0, 2.3), 'gloss#f0c030', axis='x')
    for k, x in enumerate((-.65, .65)):
        with node(f'swing_{k+1}', x, 0, 2.24, (14 if k else -9, 0, 0)):
            for s in sides():
                torus(.05, .015, (s*.24, 0, .06), 'steel', axis='x', seg=20, seg2=6); chain((s*.24, 0, 0), (s*.24, 0, -1.72), .07, .008)
            sheet(lambda u, v: ((u-.5)*.5, (v-.5)*.2, -1.72-.05*(1-(2*u-1)**2)), 10, 2, 'rubber#d8402a', .03)
    for s in sides():
        for q in sides():
            cyl(.12, .06, (s*1.7, q*.8, 0), 'concrete')


@asset('play', 'seesaw-playground', TY, 'park children teeter')
def _():
    extr([(-.3, 0), (.3, 0), (.08, .5), (-.08, .5)], .3, m='gloss#3f7fc0', plane='yz', b=.02); cyl(.05, .4, (0, 0, .5), 'steel', axis='x')
    with node('plank', 0, 0, .54, (12, 0, 0)):
        box(.24, 3.0, .06, (0, 0, .03), 'gloss#f0c030', b=.02)
        for s in sides():
            box(.34, .36, .05, (0, s*1.28, .09), 'gloss#d8402a', b=.02); tube([(-.18, s*.98, .3), (-.1, s*.98, .34), (.1, s*.98, .34), (.18, s*.98, .3)], .018, 'rubber', 9); rod((0, s*.98, .08), (0, s*.98, .34), .02, 'steel')
    for s in sides():
        torus(.14, .06, (0, s*1.4, .02), 'rubber', axis='x', seg=22, seg2=9, arc_=360)


# ---- tanks and heavy vehicles
TK = WAR+' vehicular-combat tower-defense'


def tank(h, L=5.6, W=3.0, turret='round', gun_=3.4, r=.07, y0=0., m2='gunmetal', camo=None, skirts=False):
    [track_(s, L, W, h) for s in sides()]
    extr([(-L/2-.05, .72), (-L/2+.35, .45), (L/2-.3, .45), (L/2, .8), (L/2-.1, 1.2), (-L/2+1.0, 1.25)], W-.98, m=h, plane='yz', b=.03)
    for s in sides():
        box(.52, L*.98, .05, (s*(W/2-.25), 0, 1.06), h, b=.01)
        if skirts:
            for i in range(5):
                box(.06, L*.17, .5, (s*(W/2+.03), -L*.38+i*L*.19, .6), h, b=.015)
        cyl(.09, .1, (s*.75, -L/2+.42, 1.02), 'glow#fff0c0*1.2', axis='y')
    for i in range(5):
        box(W-1.5, .1, .03, (0, L/2-.4-i*.2, 1.22), 'black')
    with node('turret', 0, y0, 1.24):
        if turret == 'round':
            lathe([(0, 0), (.95, 0), (1.0, .12), (.85, .5), (.6, .62), (0, .64)], m=h, seg=30); lathe([(0, 0), (.3, 0), (.28, .2), (0, .22)], (.3, .25, .6), h, 22); gy, gz = -.8, .3
        elif turret == 'wedge':
            hull([(x*a, y, z) for x in sides() for a, y, z in ((.35, -1.5, .3), (1.05, -.6, .02), (1.15, .3, .02), (1.0, 1.4, .1), (.5, -1.2, .52), (.95, -.3, .62), (.9, 1.35, .6), (.3, -1.45, .08))], h, .01); cyl(.3, .1, (.4, .3, .6), h); box(.35, .3, .3, (-.45, -.1, .6), h, b=.03); box(.25, .02, .15, (-.45, -.26, .68), 'gloss#3a2a5a'); box(1.7, .3, .35, (0, 1.6, .15), m2); gy, gz = -1.35, .28
        else:
            hull([(x*a, y, z) for x in sides() for a, y, z in ((.7, -.95, .0), (.85, .8, 0), (.6, -.8, .55), (.7, .75, .6))], h, .01); cyl(.27, .25, (-.3, .3, .58), h); gy, gz = -.8, .3
        with node('gun', 0, gy, gz):
            box(.5, .4, .36, (0, .05, -.18), h, b=.05); rod((0, 0, 0), (0, -gun_, 0), r, h, r*.8, 18); cyl(r*1.6, .4, (0, -gun_-.1, 0), h, axis='y'); cyl(r*.6, .42, (0, -gun_-.1, 0), 'black', axis='y'); cyl(r*1.35, .5, (0, -gun_*.5, 0), h, axis='y')
        rod((.6, .6, .5), (.62, .7, 1.9), .012, 'black', .004)
        with node('machine_gun', -.35, .1, .72):
            rod((0, 0, 0), (0, 0, .16), .03, m2); box(.07, .4, .1, (0, -.05, .16), m2); rod((0, -.25, .22), (0, -.75, .22), .018, m2)


def track_(s, L, W, h):
    x = s*(W/2-.25)
    n = 6
    with node('track_l' if s > 0 else 'track_r', x, 0, 0):
        R = .38
        a, b = -L/2+R+.05, L/2-R-.05
        out = [(y, 0) for y in np.linspace(a+.35, b-.35, 26)]+[(b+R*math.sin(t), .55-R*.0-R*math.cos(t)) for t in np.linspace(.5, math.pi, 8)]+[(y, .55+R) for y in np.linspace(b-.1, a+.1, 22)]+[(a-R*math.sin(t), .55-R*math.cos(t)) for t in np.linspace(math.pi, .5, 8)]
        out = np.array(out)
        extr(out[::-1]+[0, .02], .44, m='rubber#2a2a2c', plane='yz', b=.0, holes=[inset(out[::-1]+[0, .02], .055)])
        c = np.r_[out, out[:1]]
        for p, q in zip(c, c[1:]):
            d = q-p
            l = math.hypot(*d)
            box(.48, l*.6, .035, (0, (p[0]+q[0])/2, (p[1]+q[1])/2+.02), 'darksteel', (math.degrees(math.atan2(d[1], d[0])), 0, 0), c=True, b=.006)
        for i in range(n):
            y = a+.35+(b-a-.7)*i/(n-1)
            cyl(.29, .3, (0, y, .36), h, axis='x', seg=24, b=.02); cyl(.1, .34, (0, y, .36), 'darksteel', axis='x', seg=14)
        for y in (a, b):
            cyl(.27, .3, (0, y, .57), h, axis='x', seg=20, b=.02); cyl(.08, .34, (0, y, .57), 'darksteel', axis='x', seg=14)


asset('military', 'tank-medium-olive', TK, 'armour vehicle ww2 battle')(lambda: tank('paint#5a6440'))
asset('military', 'tank-modern-desert', TK, 'armour main battle vehicle')(lambda: tank('paint#b8a070', 6.6, 3.5, 'wedge', 4.2, .085, .2, skirts=True))
asset('military', 'tank-heavy-winter', TK, 'armour vehicle ww2 snow')(lambda: tank('paint#d4d8d8', 6.2, 3.3, 'box', 3.8, .09, -.2))
asset('military', 'tank-light-scout', TK, 'armour vehicle recon')(lambda: tank('paint#6a7068', 4.4, 2.5, 'box', 1.8, .05, 0))


@asset('military', 'half-track-truck', TK, 'armour transport vehicle ww2')
def _():
    h = 'paint#5a6440'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.85, -2.1, .42):
            (cyl(.42, .26, m='rubber', axis='x', seg=28, b=.05), cyl(.24, .28, m=h, axis='x', seg=22, b=.02), cyl(.08, .32, m='darksteel', axis='x'))
        tr = [(y, .06) for y in np.linspace(-.1, 1.9, 16)]+[(1.9+.32*math.sin(t), .38-.32*math.cos(t)) for t in np.linspace(.4, 2.9, 7)]+[(y, .72) for y in np.linspace(1.8, .1, 13)]+[(-.1-.32*math.sin(t), .38-.32*math.cos(t)) for t in np.linspace(2.9, .4, 7)]
        tr = np.array(tr); extr(tr[::-1], .3, (s*.85, 0, 0), 'rubber#2a2a2c', 'yz', b=0, holes=[inset(tr[::-1], .05)])
        for p, q in zip(tr, np.roll(tr, -1, 0)):
            d = q-p
            box(.33, .07, .03, (s*.85, *(p+q)/2), 'darksteel', (math.degrees(math.atan2(d[1], d[0])), 0, 0), c=True, b=.005)
        for i in range(5):
            cyl(.17 if 0 < i < 4 else .25, .22, (s*.85, -.1+i*.5, .3 if 0 < i < 4 else .38), h, axis='x', seg=20)
        extr([(-1.0, 0), (2.3, 0), (2.3, .95), (-.2, .95), (-1.0, .55)], .05, (s*.98, 0, .85), h, 'yz'); tube([(s*.85, -2.65, .55), (s*.85, -2.5, .85), (s*.85, -2.1, .95), (s*.85, -1.6, .85), (s*.85, -1.3, .55)], .15, h, 8, 3, flat=.3)
    box(1.1, 4.8, .2, (0, -.1, .55), 'gunmetal'); extr([(-2.7, .75), (-1.0, .75), (-1.0, 1.55), (-2.6, 1.35)], 1.15, m=h, plane='yz', b=.04); box(1.96, 3.3, .06, (0, .65, .84), h); box(1.96, .05, .95, (0, 2.28, .85), h); extr([(-.95, 1.4), (.95, 1.4), (.85, 1.95), (-.85, 1.95)], .05, (0, -.95, 0), h); [box(.6, .06, .2, (s*.42, -.96, 1.58), 'gloss#22303a') for s in sides()]
    for i in range(7):
        box(.9, .03, .05, (0, -2.68, .82+i*.075), 'gunmetal')
    for s in sides():
        cyl(.1, .1, (s*.7, -2.68, 1.15), 'glow#fff0c0*1.1', axis='y'); box(.35, 2.6, .06, (s*.72, .9, 1.25), 'oak'); box(.06, 2.6, .35, (s*.9, .9, 1.25), 'oak')
    with node('machine_gun', 0, -.5, 1.9):
        rod((0, 0, -1.0), (0, 0, .05), .04, 'gunmetal'); box(.1, .6, .14, (0, 0, .05), 'gunmetal'); rod((0, -.3, .12), (0, -1.0, .12), .03, 'gunmetal'); box(.14, .2, .16, (.12, 0, .02), h)
    pass


@asset('military', 'howitzer-field-gun', TK, 'artillery cannon towed')
def _():
    h = 'paint#5a6440'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.85, 0, .55):
            cyl(.55, .2, m='rubber', axis='x', seg=32, b=.04); cyl(.36, .22, m=h, axis='x', seg=26, b=.02); cyl(.1, .3, m='darksteel', axis='x')
            for i in ring(6, .24, 0, 'x'):
                cyl(.045, .23, m='black', axis='x', seg=12)
        beam((s*.2, .1, .55), (s*1.0, 3.2, .1), .14, .18, h); box(.4, .1, .4, (s*1.0, 3.25, -.1), 'gunmetal'); extr([(.25, .35), (.72, .35), (.72, 1.35), (.45, 1.6), (.25, 1.6)] if s > 0 else [(-.25, 1.6), (-.45, 1.6), (-.72, 1.35), (-.72, .35), (-.25, .35)], .04, (0, -.35, 0), h)
    cyl(.07, 1.7, (0, 0, .55), 'gunmetal', axis='x')
    with node('barrel', 0, 0, .95, (-14, 0, 0)):
        box(.3, 1.7, .18, (0, .1, -.22), h); rod((0, .7, .08), (0, -2.6, .08), .12, h, .085, 22); cyl(.13, .35, (0, -2.6, .08), 'gunmetal', axis='y'); cyl(.06, .37, (0, -2.6, .08), 'black', axis='y'); box(.34, .4, .36, (0, .75, -.1), 'gunmetal', b=.03); rod((0, .2, .27), (0, -1.3, .25), .05, 'gunmetal')
    torus(.14, .015, (-.36, .3, .9), 'gunmetal', axis='x', seg=22, seg2=6)
    for i in range(3):
        lathe([(0, 0), (.06, 0), (.06, .35), (0, .36)], (1.5+i*.16, .8, 0), 'brass', 16); lathe([(.055, .35), (.05, .45), (0, .62)], (1.5+i*.16, .8, 0), h, 16)


@asset('military', 'anti-air-gun-quad', TK, 'flak artillery turret defence')
def _():
    g, h = 'gunmetal', 'paint#6a7058'
    for i in ring(4, 0, 45):
        beam((.3, 0, .18), (1.4, 0, .1), .16, .14, h); cyl(.2, .06, (1.4, 0, 0), g)
    cyl(.55, .3, (0, 0, .08), h, b=.03)
    with node('mount', 0, 0, .38):
        cyl(.5, .1, m=g)
        for s in sides():
            extr([(-.35, 0), (.3, 0), (.18, .95), (-.12, .95)], .06, (s*.35, 0, .1), h, 'yz'); box(.4, .04, .7, (s*.62, -.35, .5), h, (0, 0, s*-18))
        box(.4, .35, .06, (0, .65, .3), 'cloth#4a4a3a'); box(.4, .05, .4, (0, .82, .35), 'cloth#4a4a3a'); beam((0, .1, .1), (0, .7, .3), .1, .08, g)
        with node('guns', 0, 0, .95, (-32, 0, 0)):
            cyl(.08, .8, m=g, axis='x')
            for x in sides():
                for z in sides():
                    box(.13, .7, .16, (x*.19, .05, z*.13-.08), g, b=.02); rod((x*.19, -.3, z*.13), (x*.19, -1.7, z*.13), .032, g); lathe([(.03, 0), (.055, .16), (.045, .16), (.02, 0)], (x*.19, -1.68, z*.13), g, 16, (90, 0, 0))
                box(.12, .24, .3, (x*.33, .1, -.05), h)
            torus(.12, .01, (0, -.35, .33), g, axis='y', seg=26, seg2=5); rod((0, -.35, .21), (0, -.35, .45), .005, g); rod((-.12, -.35, .33), (.12, -.35, .33), .005, g)


@asset('military', 'bomber-propeller-plane', TK+' flight', 'aircraft ww2 aeroplane')
def _():
    c = 'paint#5f6b4c'
    lathe([(0, 0), (.6, .25), (1.0, 1.0), (1.1, 3), (1.05, 6), (.75, 10), (.35, 13.4), (0, 13.6)], (0, -5.2, 2.6), c, 30, (-90, 0, 0)); lathe([(0, 0), (.62, .26), (.86, .62), (0, .62)], (0, -5.25, 2.6), 'gloss#8ab4c8', 22, (-90, 0, 0))
    extr(spline([(-1.4, 0), (-1.0, .28), (.4, .35), (1.4, .06), (1.4, 0)], 4), .9, (0, -2.4, 3.55), 'gloss#22384a', 'yz', b=.12)
    for s in sides():
        loft([[(s*x, y0+(p*w), 2.5+dz+q*w*.9) for p, q in ((-.5, 0), (-.35, .06), (0, .075), (.35, .03), (.5, 0), (.35, -.03), (0, -.04), (-.35, -.035))][::s] for x, y0, w, dz in ((0, -.5, 3.4, 0), (4, -.4, 2.8, .2), (8.4, -.1, 1.7, .5), (9.2, .1, .8, .55))], c, soft=45)
        for k, x in enumerate((2.6, 5.4)):
            z = 2.65+x*.045
            lathe([(0, 0), (.4, .05), (.52, .3), (.55, 1.2), (.4, 2.2), (0, 2.8)], (s*x, -2.9, z), c, 24, (-90, 0, 0)); cyl(.42, .02, (s*x, -2.86, z), 'black', axis='y', seg=22)
            with node(f"propeller_{'l' if s > 0 else 'r'}{k+1}", s*x, -3.05, z):
                lathe([(0, 0), (.1, .06), (.15, .25), (0, .26)], (0, -.12, 0), 'steel', 16, (-90, 0, 0))
                for i in ring(3, 0, 20, 'y'):
                    box(1.35, .05, .2, (.72, 0, 0), 'black', (18, 0, 0), c=True, b=.02)
        loft([[(s*x, 7.6+(p*w), 2.9+q*w*.8) for p, q in ((-.5, 0), (0, .06), (.5, 0), (0, -.06))][::s] for x, w in ((0, 1.7), (3.0, 1.0))], c, soft=45)
        extr(star(5, .5, .2), .05, (s*6.6, -.3, 2.985), 'white', 'xy', rot=(0, s*-3.2, 0))
        cyl(.45, .25, (s*2.6, -1.4, .45), 'rubber', axis='x', seg=26); rod((s*2.45, -1.4, .45), (s*2.45, -1.2, 2.3), .07, 'steel')
        for i in range(4):
            cyl(.18, .02, (s*1.06, 1.2+i*.9, 2.95), 'gloss#22384a', axis='x', seg=18)
    extr([(6.6, 3.0), (8.4, 3.0), (8.6, 5.3), (7.9, 5.5), (7.2, 4.1)], .16, m=c, plane='yz', b=.04); lathe([(0, 0), (.5, 0), (.45, .3), (.2, .5), (0, .52)], (0, 1.2, 3.6), 'gloss#8ab4c8', 22); [rod((x*.1, 1.0, 3.95), (x*.1, 0, 4.2), .03, 'black') for x in sides()]; cyl(.2, .14, (0, 7.0, .95), 'rubber', axis='x') ; rod((0, 7.0, .95), (0, 6.7, 2.4), .05, 'steel')


@asset('military', 'fighter-biplane-red', TK+' flight', 'aircraft ww1 aeroplane')
def _():
    r = 'paint#b8302a'
    loft([[(x*a, y, 1.5+dz+z*b) for x, z in rrect(2, 2, .7, 4)] for y, a, b, dz in ((-1.7, .32, .36, 0), (-1.5, .42, .45, 0), (0, .42, .5, 0), (1.5, .3, .38, .05), (3.6, .06, .22, .12))], r, soft=60)
    lathe([(.1, 0), (.42, .02), (.45, .15), (.45, .4), (0, .4)], (0, -2.05, 1.5), 'steel', 26, (-90, 0, 0))
    for i in range(9):
        a = i*TAU/9
        cyl(.045, .24, (.27*math.cos(a), -2.08, 1.5+.27*math.sin(a)), 'gunmetal', axis='y', seg=10)
    with node('propeller', 0, -2.25, 1.5):
        ball(.09, m='steel')
        for s in sides():
            box(1.15, .04, .15, (s*.6, 0, 0), 'walnut', (s*22, 0, 0), c=True, b=.015)
    for z, w, y in ((1.2, 3.5, -.6), (2.55, 3.9, -.85)):
        loft([[(x, y+p*k, z+q*k+abs(x)*.03) for p, q in ((-.5, 0), (-.3, .055), (.1, .06), (.5, 0), (.1, -.01), (-.3, -.02))] for x, k in ((-w, .9), (-w+.25, 1.25), (0, 1.3), (w-.25, 1.25), (w, .9))], r, soft=45)
        for s in sides():
            if z > 2:
                cyl(.42, .015, (s*2.9, y, z+.17), 'white', rot=(0, s*-1.7, 0)); cyl(.2, .025, (s*2.9, y, z+.17), 'black', rot=(0, s*-1.7, 0))
    for s in sides():
        for x in (.45, 2.5):
            for y in (-1.0, -.35):
                rod((s*x, y+.05, 1.3), (s*(x if x > 1 else .5), y-.15, 2.6), .025, 'oak')
        rod((s*.5, -.7, 1.25), (s*2.5, -.95, 2.6), .006, 'steel', seg=5); rod((s*.5, -.95, 2.55), (s*2.5, -.7, 1.3), .006, 'steel', seg=5)
        cyl(.33, .1, (s*.75, -1.1, .33), 'rubber', axis='x', seg=28); cyl(.24, .11, (s*.75, -1.1, .33), r, axis='x', seg=24); rod((s*.72, -1.1, .33), (s*.32, -1.3, 1.15), .03, 'steel'); rod((s*.72, -1.1, .33), (s*.32, -.6, 1.15), .03, 'steel')
        rod((s*.12, -1.75, 2.02), (s*.12, -.7, 2.02), .03, 'black')
        extr(np.array([(.05, 2.9), (.95, 3.1), (1.0, 3.5), (.05, 3.75)])[::1]*[s, 1] if s > 0 else (np.array([(.05, 2.9), (.95, 3.1), (1.0, 3.5), (.05, 3.75)])*[-1, 1])[::-1], .05, (0, 0, 1.72), r, 'xy', b=.02)
    rod((-.75, -1.1, .33), (.75, -1.1, .33), .03, 'steel'); extr(spline([(2.95, 1.75), (3.4, 2.4), (3.8, 2.4), (3.95, 1.9), (3.7, 1.5)], 4, True), .05, m='white', plane='yz', b=.02); torus(.27, .05, (0, .15, 2.0), 'leather', seg=24, seg2=8, rot=(0, 0, 0)); cyl(.27, .02, (0, .15, 1.985), 'black'); sheet(lambda u, v: ((u-.5)*.4, -.18-.04*(1-(2*u-1)**2)+.05*v, 2.0+.2*v), 8, 1, 'glass', .01); rod((0, 3.4, 1.5), (0, 3.7, 1.15), .02, 'oak')


@asset('military', 'missile-truck-heavy', TK, 'vehicle rocket artillery mobile')
def _():
    h = 'paint#55604a'
    for i, y in enumerate((-2.9, -1.6, 1.4, 2.6)):
        for s in sides():
            with node(f"wheel_{'l' if s > 0 else 'r'}{i+1}", s*1.05, y, .55):
                cyl(.55, .4, m='rubber', axis='x', seg=30, b=.06); cyl(.3, .42, m=h, axis='x', seg=22, b=.03); cyl(.1, .46, m='darksteel', axis='x')
    box(1.3, 7.2, .35, (0, 0, .8), 'gunmetal'); hull([(x*a, y, z) for x in sides() for a, y, z in ((1.2, -3.9, 1.05), (1.2, -3.8, 1.7), (1.05, -3.35, 2.55), (1.05, -1.95, 2.6), (1.2, -1.9, 1.05))], h, .03); box(2.5, 5.2, .15, (0, .95, 1.15), h)
    for s in sides():
        box(.9, .05, .6, (s*.5, -3.63, 1.85), 'gloss#22303a', (-28, 0, 0)); box(.04, .8, .5, (s*1.11, -2.7, 1.85), 'gloss#22303a', (0, s*-7, 0)); box(.35, .08, .2, (s*.8, -3.92, 1.2), 'glow#fff0c0*1.1'); box(.35, 1.4, .5, (s*1.0, -.1, .7), h, b=.04)
    box(2.4, .2, .25, (0, -3.95, .85), 'gunmetal')
    with node('launcher', 0, 2.6, 1.4, (-28, 0, 0)):
        box(1.6, 4.2, .15, (0, -1.7, 0), 'gunmetal')
        for i in range(2):
            for j in range(2):
                with at((i-.5)*.95, -1.7, .55+j*.85):
                    box(.88, 4.4, .78, (0, 0, -.38), h, b=.05); box(.7, .04, .6, (0, -2.2, -.29), 'paint#c8a030', b=.02)
                    for y in (-1.4, 0, 1.4):
                        box(.92, .12, .82, (0, y, -.4), h, b=.02)
    rod((0, .6, 1.2), (0, .1, 2.4), .12, 'steel')


# ---- ancient places
AN = 'open-world-adventure metroidvania city-builder grand-strategy'


@asset('buildings', 'temple-greek-columns', AN, 'ancient ruin marble acropolis')
def _():
    m = 'marble'
    for i in range(3):
        box(9.6-i*.6, 14.6-i*.6, .3, (0, 0, i*.3), m, b=.02)
    P = [(x, y) for y in (-6.0, 6.0) for x in np.linspace(-3.5, 3.5, 6)]+[(x, y) for x in (-3.5, 3.5) for y in np.linspace(-6, 6, 9)[1:-1]]
    for x, y in P:
        lathe([(.42, 0), (.42, .08), (.36, .12), (.35, 1.5), (.29, 4.1), (.29, 4.15), (.42, 4.35), (.42, 4.38)], (x, y, .9), m, 20, flute=(20, .035)); box(.95, .95, .16, (x, y, 5.27), m)
    box(4.6, 9.2, 4.5, (0, 0, .9), 'stone#d8d2c4'); box(1.6, .1, 3.2, (0, -4.6, .9), 'walnut'); box(2.0, .08, 3.4, (0, -4.6, .9), m)
    box(8.0, 13.0, .55, (0, 0, 5.43), m); box(8.4, 13.4, .2, (0, 0, 6.35), m)
    for y in (-6.35, 6.35):
        for i in range(15):
            box(.28, .24, .36, (-3.65+i*.521, y, 5.985), m, b=.01)
    box(7.7, 12.7, .37, (0, 0, 5.98), 'paint#3f6a98'); gable(13.4, 8.4, 1.7, (0, 0, 6.55), 'terracotta', m, .15, .14, (0, 0, 90))
    for y in sides():
        ball(.35, (0, y*6.8, 8.45), 'gold', s=(1, .5, 1.2))


@asset('buildings', 'pyramid-egypt-great', AN, 'ancient desert tomb')
def _():
    n = 18
    for i in range(n):
        w = 12*(1-i/n)
        box(w, w, 12*.64/n, (0, 0, i*12*.64/n), 'sandstone', b=.03)
    hull([(0, 0, 7.7), (.62, .62, 7.05), (-.62, .62, 7.05), (.62, -.62, 7.05), (-.62, -.62, 7.05)], 'gold')
    box(1.8, 1.4, 1.5, (0, -5.9, 0), 'sandstone'); box(1.9, .3, .3, (0, -6.6, 1.5), 'sandstone'); extr([(-.4, 0), (.4, 0), (.32, 1.2), (-.32, 1.2)], .1, (0, -6.6, 0), 'black')
    for s in sides():
        extr([(-.28, 0), (.28, 0), (.18, 2.6), (0, 2.95), (-.18, 2.6)], .4, (s*1.6, -7.2, 0), 'sandstone'); box(.7, .6, .2, (s*1.6, -7.2, 0), 'sandstone')
        for i in range(4):
            box(.18, .42, .12, (s*1.6, -7.2, .6+i*.4), 'paint#3f7a98', b=.01)
    for i in range(14):
        a = rand(0, TAU)
        rock(rand(.3, .7), rand(.3, .6), rand(.2, .4), (7*math.cos(a), 7*math.sin(a), .05), 'sandstone', sub=1)


@asset('buildings', 'sphinx-desert-statue', AN, 'ancient egypt monument lion')
def _():
    m = 'stone#c8a877'
    box(3.6, 9.0, .4, m=m)
    sdf([((0, 2.6, 1.3), (0, -1.2, 1.5), 1.1, .95, '#ffffff'), ((0, -1.6, 1.6), (0, -1.9, 2.6), .8, .55, '#ffffff'), ((0, -2.0, 3.3), None, (.55, .55, .7), 0, '#ffffff')]+[p for s in sides() for p in (((s*.85, 2.4, .9), (s*.95, 1.3, .7), .7, .4, '#ffffff'), ((s*.95, 1.4, .6), (s*1.0, .1, .55), .3, .25, '#ffffff'), ((s*.65, -1.4, .75), (s*.65, -3.9, .65), .38, .3, '#ffffff'))]+[((1.0, 3.0, .8), (1.35, 1.6, .55), .14, .16, '#ffffff')], .22, 56, m)
    extr(spline([(-.55, .78), (0, .95), (.55, .78), (.95, -.5), (.75, -.9), (.5, -.7), (.45, .1), (-.45, .1), (-.5, -.7), (-.75, -.9), (-.95, -.5)], 3, True), .75, (0, -1.8, 3.25), 'paint#3f7a98', b=.1)
    for i in range(6):
        for s in sides():
            box(.36, .79, .06, (s*(.7+.02*i), -1.8, 2.55+i*.17), 'gold', (0, s*(8), 0), b=.01)
    box(1.1, .5, .16, (0, -2.05, 3.85), 'gold', b=.04); eyes(.2, -2.48, 3.42, .09, 'stone#3a3026', 'stone#e8dcc0'); extr([(-.09, 0), (.09, 0), (.04, .35), (-.04, .35)], .15, (0, -2.52, 3.12), m); box(.32, .06, .06, (0, -2.5, 2.96), m, b=.02); box(.16, .16, .45, (0, -2.45, 2.4), 'paint#3f7a98', b=.03)
    for s in sides():
        for i in range(4):
            box(.12, .25, .22, (s*(.65)+(i-1.5)*.15, -4.18, .4), m, b=.05)


@asset('buildings', 'aztec-step-temple', AN, 'ancient maya jungle pyramid')
def _():
    for i in range(5):
        w = 9-i*1.5
        extr([(-w/2, 0), (w/2, 0), (w/2-.22, 1.0), (-w/2+.22, 1.0)], w-.4, (0, 0, i*1.0), 'stone#8f8a74', b=.04); box(w-.2, w-.2, .14, (0, 0, i*1.0+.9), 'stone#a8a288')
    for i in range(20):
        box(1.7, .3, .25*(i+1)+.02, (0, -5.6+i*.18*1.02, 0), 'stone#a39c84', b=.01)
    for s in sides():
        beam((s*1.0, -5.75, .1), (s*1.0, -2.0, 5.15), .3, .35, 'stone#8f8a74', (1, 0, 0)); ball(.32, (s*1.0, -5.9, .3), 'stone#8f8a74', s=(1, 1.4, 1)); lathe([(0, 0), (.28, 0), (.35, .3), (.28, .3), (0, .1)], (s*1.35, -1.35, 5.04), 'stone#8f8a74', 18); flame(.45, .16, (s*1.35, -1.35, 5.25))
    box(2.2, 1.8, 1.3, (0, .1, 5.03), 'stone#a39c84'); box(.7, .1, .95, (0, -.8, 5.03), 'black'); box(2.5, 2.1, .25, (0, .1, 6.33), 'paint#a8402a'); extr([(-1.0, 0), (1.0, 0), (.7, .8), (-.7, .8)], .4, (0, .2, 6.58), 'stone#a39c84')
    for i in range(5):
        box(.18, .06, .3, (-.6+i*.3, -.03, 6.75), 'paint#3f9a8a')
    for i in range(14):
        a = rand(0, TAU)
        k = int(rand(0, 4))
        w = (9-k*1.5)/2-.45
        x, y = max(-w, min(w, 9*math.cos(a))), max(-w, min(w, 9*math.sin(a)))
        if abs(x) > 1.4 or y > 0:
            tuft(14, .4, .04, .15, at_=(x, y, k+1.03))
    pass


@asset('buildings', 'colosseum-arena-roman', AN, 'ancient amphitheatre ruin')
def _():
    m = 'stone#d8c8a4'
    n = 24
    el = lambda a, k: (8*k*math.cos(a), 6.4*k*math.sin(a))
    extr([el(a, .55) for a in np.arange(48)*TAU/48], .06, m='sand', plane='xy', b=0)
    for j in range(7):
        k0, z = .57+j*.055, .5+j*.42
        P = [el(a, k0+.055) for a in np.arange(56)*TAU/56]
        extr(P, z, m=m, plane='xy', b=0, holes=[[el(a, k0) for a in np.arange(56)*TAU/56]])
    for i in range(n):
        a = (i+.5)*TAU/n
        t = math.degrees(math.atan2(6.4*math.cos(a), -8*math.sin(a)))
        x, y = el(a, 1.0)
        L = math.hypot(8*math.sin(a), 6.4*math.cos(a))*TAU/n
        fl = 3 if i < 15 else 2
        for f in range(fl):
            with at(x, y, f*1.35, (0, 0, t+180)):
                o = np.array([(-L/2-.02, 0), (L/2+.02, 0), (L/2+.02, 1.35), (-L/2-.02, 1.35)])
                w = L*.3
                hole = np.vstack([[(-w, .1), (w, .1)], [(w*math.cos(q), .7+w*math.sin(q)) for q in np.linspace(0, math.pi, 7)]])
                extr(o, .3, m=m, b=0, holes=[hole]); cyl(.09, 1.15, (-L/2, -.17, .1), m, seg=8); box(L+.06, .44, .1, (0, 0, 1.27), m, b=.01)
    for i in range(9):
        a = TAU*(15+i*1.2)/n
        x, y = el(a, 1.08)
        rock(rand(.3, .7), rand(.3, .6), rand(.25, .5), (x, y, .1), m, sub=1)


@asset('buildings', 'stone-circle-henge', AN+' walking-sim', 'ancient megalith druid monument')
def _():
    lathe([(0, 0), (5.2, 0), (4.8, .12), (0, .16)], m='grass', seg=40)
    n = 12
    for i in range(n):
        a = i*TAU/n
        if i in (4, 9):
            rock(.9, 2.2, .5, (3.7*math.cos(a), 3.7*math.sin(a), .3), 'stone#8a8a84', rot=(0, 0, rand(0, 180)))
            continue
        with at(3.7*math.cos(a), 3.7*math.sin(a), .05, (rand(-3, 3), rand(-3, 3), math.degrees(a)+90)):
            box(.85+rand(-.1, .1), .5, 2.4, m='stone#8a8a84', b=.09, taper=.88)
    for i in (0, 1, 2, 5, 6, 10):
        a = (i+.5)*TAU/n
        with at(3.6*math.cos(a), 3.6*math.sin(a), 2.42, (rand(-1, 1), rand(-1, 1), math.degrees(a)+90)):
            box(2.35, .56, .42, m='stone#94948c', b=.09)
    for a in (60, 120, 270):
        with at(1.7*math.cos(math.radians(a)), 1.7*math.sin(math.radians(a)), .1, (0, 0, a+90)):
            [box(.7, .5, 2.9, (s*.6, 0, 0), 'stone#7f807a', b=.09, taper=.9) for s in sides()]; box(2.0, .6, .5, (0, 0, 2.88), 'stone#8a8a84', b=.1)
    box(1.5, .7, .35, (0, 0, .13), 'stone#94948c', b=.08)
    for i in range(24):
        a, r = rand(0, TAU), rand(.8, 4.8)
        tuft(12, .3, .025, .12, at_=(r*math.cos(a), r*math.sin(a), .1))


@asset('buildings', 'obelisk-rune-ancient', AN+' '+RPG, 'magic monument portal pillar')
def _():
    for i in range(3):
        box(2.4-i*.5, 2.4-i*.5, .28, (0, 0, i*.28), 'stone#4a4e58', b=.03)
    loft([[(x*w, y*w, z) for x, y in ((1, 1), (-1, 1), (-1, -1), (1, -1))] for w, z in ((.45, .84), (.32, 4.4), (.02, 4.95))], 'stone#3a3e48', soft=10)
    for k in range(4):
        with at(rot=(0, 0, k*90)):
            for i in range(6):
                z = 1.25+i*.52
                y = -(.45-.13*(z-.84)/3.56)-.004
                S1 = [[(-.12, 0), (0, .3), (.12, 0)], [(0, 0), (0, .3), (.12, .18)], [(-.12, .3), (.12, 0)], [(-.12, 0), (-.12, .3), (.12, 0), (.12, .3)], [(0, 0), (0, .3)], [(-.12, .15), (0, .3), (.12, .15), (0, 0), (-.12, .15)]][(i+k*2) % 6]
                tube([(x, y+.036*(v)*.0, z+v) for x, v in S1], .016, 'glow#6fd0ff*1.5', 6, 0)
    ball(.2, (0, 0, 5.35), 'gem#8fe0ff', s=(.7, .7, 1.4), seg=6, rows=4); torus(.4, .02, (0, 0, 5.35), 'gold', rot=(20, 10, 0), seg=36, seg2=6)
    for s in range(4):
        with at(rot=(0, 0, s*90+45)):
            lathe([(0, 0), (.13, 0), (.16, .4), (.13, .42), (0, .3)], (1.35, 0, .28), 'stone#4a4e58', 14); ball(.08, (1.35, 0, .72), 'glow#6fd0ff*1.4', seg=14, rows=9)


@asset('buildings', 'easter-island-head', AN, 'moai statue ancient monolith')
def _():
    lathe([(0, 0), (1.3, 0), (1.0, .15), (0, .22)], m='grass', seg=28)
    m = 'stone#6f6a62'
    c = '#ffffff'
    sdf([((0, .05, .2), (0, .05, .9), .62, .46, c), ((0, 0, 2.0), None, (.5, .42, .9), 0, c), ((-.36, -.33, 2.42), (.36, -.33, 2.42), .13, .13, c), ((0, -.4, 2.35), (0, -.55, 1.75), .09, .16, c), ((-.16, -.42, 1.45), (.16, -.42, 1.45), .07, .07, c), ((-.16, -.43, 1.3), (.16, -.43, 1.3), .06, .06, c), ((0, -.35, 1.1), None, (.3, .14, .12), 0, c)]+[((s*.5, .02, 2.45), (s*.52, .02, 1.55), .07, .09, c) for s in sides()], .06, 54, m, cuts=[((s*.22, -.47, 2.22), None, (.13, .1, .09), 0, c) for s in sides()])
    cyl(.42, .4, (0, .02, 2.78), 'stone#8a4a34', b=.05)
    for i in range(16):
        a = i*2.4
        tuft(12, .25, .025, .1, at_=(.85*math.cos(a), .85*math.sin(a), .1))


@asset('buildings', 'triumphal-arch', AN+' open-world-crime-sandbox', 'roman gate monument')
def _():
    m = 'stone#d6ccb4'
    o = np.array([(-3.6, 0), (3.6, 0), (3.6, 5.2), (-3.6, 5.2)])
    def ho(cx, w, h): return np.vstack([[(cx-w, .02), (cx+w, .02)], [(cx+w*math.cos(t), h+w*math.sin(t)) for t in np.linspace(0, math.pi, 13)]])
    extr([(-3.6, 0), (3.6, 0), (3.6, 5.2), (-3.6, 5.2)], 2.0, m=m, b=0, holes=[ho(0, 1.05, 2.9), ho(-2.35, .55, 1.8), ho(2.35, .55, 1.8)])
    box(7.6, 2.4, .3, (0, 0, 5.2), m); box(7.0, 1.9, 1.4, (0, 0, 5.5), m); box(7.4, 2.2, .22, (0, 0, 6.9), m)
    for k in sides():
        with at(rot=(0, 0, 0 if k > 0 else 180)):
            for x in (-3.3, -1.42, 1.42, 3.3):
                box(.5, .4, .7, (x, -1.2, 0), m); lathe([(.2, 0), (.2, .08), (.15, .12), (.13, 3.7), (.2, 4.0), (.22, 4.05)], (x, -1.2, .7), m, 16, flute=(12, .04)); box(.5, .4, .18, (x, -1.2, 4.75), m); box(.5, .45, .3, (x, -1.2, 4.92), m)
            text('VICTORIA', .5, (0, -.96, 6.2), 'bronze', t=.05)
            for x in (-2.35, 2.35):
                torus(.45, .07, (x, -1.0, 3.6), m, axis='y', seg=26, seg2=8); extr(star(8, .32, .14), .08, (x, -1.0, 3.6), m)
    for s in sides():
        ball(.25, (s*3.2, 0, 7.4), 'bronze'); lathe([(0, 0), (.25, 0), (.12, .2), (0, .22)], (s*3.2, 0, 7.12), 'bronze', 18)


@asset('buildings', 'windmill-greek-island', AN+' '+TOWN, 'white mill mediterranean')
def _():
    lathe([(0, 0), (2.9, 0), (2.6, .5), (0, .55)], m='stone#b8b0a0', seg=18, flute=(5, .05)); lathe([(1.75, .4), (1.55, 4.0), (1.62, 4.05), (1.62, 4.15), (0, 4.15)], m='plaster#f8f6f0', seg=32); lathe([(1.85, 0), (1.2, 1.0), (0, 1.9)], (0, 0, 4.1), 'straw', 28)
    with at(0, -1.7, .5):
        door(.85, 1.8, m='enamel#2f6fb0', frame='enamel#2f6fb0'); window(.5, .6, (0, .07, 2.4), frame='enamel#2f6fb0')
    with node('sails', 0, -1.95, 4.4):
        rod((0, 1.2, 0), (0, -.35, 0), .1, 'oak')
        for i in ring(10, 0, 0, 'y'):
            rod((0, 0, 0), (2.7, 0, 0), .035, 'oak', seg=7); sheet(lambda u, v: (1.1+1.5*u, -.06-.1*math.sin(u*math.pi), .03+(.15+.6*u)*v), 6, 3, 'cloth#f4efe0', .015)
        tube([(2.68*math.cos(i*TAU/10), 0, 2.68*math.sin(i*TAU/10)) for i in range(10)], .012, 'rope', 5, 0, True)
    for i in range(5):
        ball(.22, (1.9+rand(-.15, .15), -1.1+i*.3, .62), 'leaf#e0407a', s=(1, 1, .8), seg=10, rows=7)


# ---- dinosaurs
DI = 'open-world-adventure survival-crafting tycoon'


def dino(c, b, neck, head, body, tail, legsq, arms=None, k=.06, res=60, extra=(), dark=None, stripes=None, e=None):
    """Dinosaur facing -Y from capsule lists; `legsq` are (x, y, hip, knee-y, knee-z, r)."""
    P = [(a, d, ra, rb, h) for a, d, ra, rb, h in body+neck+head+tail]
    for x, y, hip, ky, kz, r, fy in legsq:
        for s in sides():
            P += [((s*x, y, hip), (s*x*1.1, ky, kz), r, r*.6, c), ((s*x*1.1, ky, kz), (s*x*1.05, fy, r*.4), r*.55, r*.36, c), ((s*x*1.05, fy, r*.3), (s*x*1.08, fy-r*.9, r*.22), r*.36, r*.26, c)]
    P += list(extra)
    sdf(P, k, res, 'skin#ffffff')
    for x, y, hip, ky, kz, r, fy in legsq:
        for s in sides():
            for i in (-1, 0, 1):
                rod((s*x*1.08+i*r*.24, fy-r*1.05, r*.18), (s*x*1.08+i*r*.32, fy-r*1.4, r*.04), r*.1, 'bone#3a342c', .002, 7)


def teeth(a, b, n, h, s=1, m='bone#f4eed8'):
    for i in range(n):
        t = (i+.5)/n
        p = np.array(a)*(1-t)+np.array(b)*t
        rod(tuple(p), tuple(p+[0, 0, h*s*(.7+.3*(i % 2))]), abs(h)*.22, m, .001, 6)


@asset('creatures', 'dinosaur-tyrannosaurus', DI, 't-rex jurassic predator')
def _():
    c, b = '#7a5f3e', '#c8b088'
    dino(c, b, [((0, -.75, 2.75), (0, -1.3, 3.3), .42, .32, c)], [((0, -1.35, 3.45), (0, -1.75, 3.42), .34, .28, c), ((0, -1.8, 3.42), (0, -2.45, 3.3), .25, .17, c), ((0, -1.5, 3.14), (0, -2.35, 3.0), .15, .1, b)], [((0, .35, 2.35), (0, -.6, 2.6), .62, .52, c), ((0, .1, 2.05), (0, -.6, 2.3), .45, .42, b)], [((0, .6, 2.35), (0, 1.9, 2.4), .48, .27, c), ((0, 1.9, 2.4), (0, 3.6, 2.6), .27, .04, c)], [(.42, .3, 2.1, -.15, 1.15, .36, .15)], k=.055, res=70,
         extra=[((s*.36, -.75, 2.35), (s*.4, -1.05, 2.15), .1, .07, c) for s in sides()]+[((s*.4, -1.05, 2.15), (s*.36, -1.2, 2.3), .06, .04, c) for s in sides()]+[((s*.18, -1.65, 3.68), (s*.17, -1.9, 3.62), .07, .06, c) for s in sides()])
    eyes(.285, -1.78, 3.57, .055, 'gem#e8a020')
    for s in sides():
        teeth((s*.22, -1.85, 3.25), (s*.13, -2.52, 3.2), 8, .15, -1); teeth((s*.12, -1.75, 3.17), (s*.06, -2.38, 3.07), 7, .08)
        rod((s*.36, -1.2, 2.32), (s*.34, -1.3, 2.26), .02, 'bone#3a342c', .003)
    for i in range(12):
        y = -1.0+i*.32
        z = np.interp(y, [-1.0, -.6, .35, 1.9, 3.6], [3.4, 3.1, 2.95, 2.66, 2.65])
        ball(.07-.003*i, (0, y, z), 'skin#5a4028', s=(.7, 1.3, .8), seg=8, rows=6)


@asset('creatures', 'dinosaur-triceratops', DI, 'horned jurassic herbivore')
def _():
    c, b = '#6f7a5a', '#b8b490'
    dino(c, b, [((0, -1.0, 1.35), (0, -1.45, 1.35), .5, .42, c)], [((0, -1.5, 1.35), (0, -2.1, 1.05), .4, .24, c), ((0, -2.1, 1.05), (0, -2.35, .88), .2, .1, '#5a5a44')], [((0, .7, 1.35), (0, -.7, 1.35), .72, .62, c), ((0, .6, 1.05), (0, -.6, 1.05), .6, .55, b)], [((0, 1.1, 1.3), (0, 2.4, .7), .42, .06, c)], [(.48, .85, 1.0, .75, .5, .3, .9), (.46, -.75, .95, -.7, .5, .25, -.75)], k=.1, res=62)
    with at(0, -1.4, 1.75, (-28, 0, 0)):
        o = spline([(-.95, .1), (-.8, .75), (-.35, 1.05), (0, 1.1), (.35, 1.05), (.8, .75), (.95, .1), (.4, -.35), (-.4, -.35)][::-1], 3, True)
        extr(o, .12, m='skin'+c, b=.04); extr(inset(o, .22), .16, m='skin#a05a3a', b=.03)
        for i in range(11):
            t = math.pi*i/10
            rod((.92*math.cos(t), 0, .1+.98*math.sin(t)), (1.06*math.cos(t), 0, .1+1.13*math.sin(t)), .07, 'bone', .01, 8)
    for s in sides():
        tube([(s*.24, -1.75, 1.6), (s*.32, -2.15, 1.95), (s*.33, -2.6, 2.2)], [.1, .07, .008], 'bone', 12)
    tube([(0, -2.15, 1.22), (0, -2.3, 1.45), (0, -2.42, 1.55)], [.08, .05, .008], 'bone', 10); eyes(.355, -1.88, 1.35, .045, 'gem#e8a020')


@asset('creatures', 'dinosaur-stegosaurus', DI, 'plated jurassic herbivore')
def _():
    c, b = '#5f7a4a', '#c0b880'
    dino(c, b, [((0, -1.1, 1.25), (0, -1.75, .95), .34, .18, c)], [((0, -1.8, .95), (0, -2.2, .85), .17, .09, c)], [((0, .75, 1.6), (0, -.6, 1.45), .68, .55, c), ((0, .7, 1.25), (0, -.6, 1.15), .55, .45, b)], [((0, 1.15, 1.5), (0, 2.8, 1.0), .42, .06, c)], [(.42, .8, 1.3, .6, .65, .28, .85), (.38, -.75, 1.0, -.65, .5, .2, -.8)], k=.1, res=62)
    for i in range(15):
        y = -1.55+i*.27
        z = np.interp(y, [-1.55, -.6, .75, 2.0, 2.8], [1.2, 1.95, 2.24, 1.65, 1.1])
        h = .2+.55*math.exp(-((y-.4)/.9)**2)
        s = 1 if i % 2 else -1
        extr(spline([(0, -.08), (.32*h*1.2, .3*h), (.02, h*1.15), (-.32*h*1.2, .3*h)], 3, True), .05, (s*.09, y, z-.02), 'skin#c8683a', 'yz', b=.02, rot=(0, s*14, 0))
    for s in sides():
        for y, z in ((2.45, 1.12), (2.7, 1.05)):
            rod((s*.05, y, z), (s*.42, y+.18, z+.22), .045, 'bone', .004, 8)
    eyes(.145, -1.98, 1.0, .028, 'gem#e8c040')


@asset('creatures', 'dinosaur-brachiosaurus', DI, 'long neck sauropod jurassic')
def _():
    c, b = '#6a7f8a', '#b8bcb0'
    dino(c, b, [((0, -1.0, 2.9), (0, -1.9, 4.2), .55, .32, c), ((0, -1.9, 4.2), (0, -2.35, 5.9), .32, .2, c)], [((0, -2.4, 6.0), (0, -2.85, 5.9), .23, .15, c), ((0, -2.45, 6.18), None, (.12, .16, .12), 0, c)], [((0, .9, 2.5), (0, -.8, 2.8), .95, .85, c), ((0, .7, 2.1), (0, -.7, 2.35), .8, .72, b)], [((0, 1.5, 2.4), (0, 3.0, 1.7), .55, .25, c), ((0, 3.0, 1.7), (0, 4.6, 1.2), .25, .04, c)], [(.6, 1.0, 1.9, .95, 1.0, .34, 1.05), (.58, -.85, 2.1, -.85, 1.05, .32, -.85)], k=.14, res=66)
    eyes(.235, -2.62, 6.05, .035, 'black')
    for s in sides():
        ball(.02, (s*.06, -2.97, 5.98), 'black', seg=8, rows=5)


@asset('creatures', 'dinosaur-velociraptor', DI+' boomer-shooter', 'raptor pack predator feathers')
def _():
    c, b = '#4f7a6a', '#d8c898'
    dino(c, b, [((0, -.3, .95), (0, -.55, 1.3), .13, .09, c)], [((0, -.58, 1.38), (0, -.7, 1.38), .1, .08, c), ((0, -.7, 1.38), (0, -.95, 1.33), .07, .04, c), ((0, -.65, 1.3), (0, -.9, 1.27), .04, .025, b)], [((0, .15, .85), (0, -.25, .92), .2, .16, c), ((0, .05, .77), (0, -.22, .83), .15, .13, b)], [((0, .25, .87), (0, .9, .95), .15, .07, c), ((0, .9, .95), (0, 1.6, 1.05), .07, .012, c)], [(.14, .12, .78, -.12, .5, .11, .08)], k=.035, res=66,
         extra=[p for s in sides() for p in (((s*.13, -.28, .83), (s*.17, -.2, .68), .045, .035, c), ((s*.17, -.2, .68), (s*.15, -.42, .66), .03, .02, c))])
    eyes(.073, -.72, 1.42, .02, 'gem#f0c020')
    for s in sides():
        teeth((s*.05, -.74, 1.3), (s*.025, -.96, 1.295), 7, .025, -1)
        for i in range(3):
            tube([(s*.15+(i-1)*.012, -.43, .66), (s*.15+(i-1)*.02, -.49, .655), (s*.15+(i-1)*.022, -.51, .625)], [.008, .007, .001], 'bone#2a241c', 6)
        tube([(s*.13, .02, .06), (s*.125, -.02, .12), (s*.125, -.07, .1)], [.014, .012, .001], 'bone#2a241c', 7)
        for i in range(5):
            leaf(.16, .035, (s*.175, -.22-.04*i, .68), 'leaf#c8683a', (0, 25, s*(35+i*8)+(0 if s > 0 else 180)), t=.002)
    for i in range(7):
        leaf(.17-.012*i, .035, (0, -.56+.045*i, 1.46-.05*i), 'leaf#c8683a', (0, -48, 90), t=.003)


@asset('creatures', 'dinosaur-pterodactyl', DI, 'flying pterosaur jurassic wings')
def _():
    c = '#8a6a4a'
    sdf([((0, .3, 1.5), (0, -.3, 1.6), .15, .19, c), ((0, -.4, 1.65), (0, -.75, 1.85), .1, .07, c), ((0, -.8, 1.9), (0, -1.0, 1.88), .1, .07, c), ((0, -.95, 1.87), (0, -1.75, 1.72), .065, .015, '#c8a868'), ((0, -.9, 1.8), (0, -1.55, 1.66), .035, .012, '#c8a868'), ((0, -.75, 1.98), (0, -.2, 2.3), .06, .015, '#c8502a')]+[((s*.08, .35, 1.45), (s*.16, .75, 1.3), .06, .03, c) for s in sides()], .05, 60, 'skin#ffffff')
    eyes(.085, -.93, 1.94, .024, 'gem#f0c020')
    for s in sides():
        with node('wing_l' if s > 0 else 'wing_r', s*.12, -.25, 1.65):
            Q = spline([(0, 0, 0), (s*.6, -.25, .22), (s*1.1, -.5, .2), (s*2.0, -.1, .3), (s*2.9, .65, .12)], 5)
            tube(Q, list(np.linspace(.07, .012, len(Q))), 'skin'+c, 9, 0)
            n = len(Q)
            sheet(lambda u, v: tuple(np.array(Q[min(n-1, int(round(u*(n-1))))])*(1-v)+np.array([s*(.05+2.85*u**1.15), .65+.05*math.sin(u*9)-.0*u+(.0), -.05+.17*u])*v+np.array([0, 0, -.12*math.sin(v*math.pi)*math.sin(u*math.pi)])), n-1, 7, 'skin#b88858', .012)
            for i in range(3):
                rod((s*1.1, -.5, .2), (s*(1.06+i*.05), -.66, .14), .018, 'bone#2a241c', .002, 7)
        for i in range(3):
            rod((s*.16, .75, 1.3), (s*(.13+i*.03), .88, 1.24), .012, 'bone#2a241c', .002, 6)


@asset('creatures', 'dinosaur-ankylosaurus', DI, 'armoured club tail jurassic')
def _():
    c, b = '#7a6f58', '#b8ac88'
    dino(c, b, [((0, -1.0, .8), (0, -1.3, .75), .36, .3, c)], [((0, -1.35, .75), (0, -1.75, .62), .28, .17, c)], [((0, .7, .85), (0, -.6, .85), .62, .55, c), ((.3, .6, .8), (.3, -.5, .8), .5, .45, c), ((-.3, .6, .8), (-.3, -.5, .8), .5, .45, c), ((0, .5, .6), (0, -.5, .6), .5, .45, b)], [((0, 1.1, .75), (0, 2.4, .6), .34, .1, c), ((0, 2.6, .6), None, (.32, .26, .18), 0, '#5a5040')], [(.6, .7, .7, .65, .35, .2, .72), (.58, -.65, .65, -.6, .32, .18, -.65)], k=.1, res=62)
    for i in range(8):
        y = -.95+i*.26
        for x in (-.55, -.28, 0, .28, .55):
            z = .85+.6*math.sqrt(max(.05, 1-(x/.95)**2-((y-.05)/1.6)**2))
            lathe([(0, .12), (.05, .08), (.11, 0), (.1, -.05)], (x, y, z-.02), 'bone#a89878', 9, (0, math.degrees(x*.8), 0))
        for s in sides():
            rod((s*.75, y, .75), (s*1.0, y+.08, .72), .08, 'bone', .008, 9)
    for s in sides():
        rod((s*.22, -1.35, .95), (s*.42, -1.2, 1.1), .06, 'bone', .006, 8)
    eyes(.245, -1.6, .78, .032, 'gem#e8a020')


@asset('creatures', 'dinosaur-spinosaurus', DI+' fishing', 'sail back crocodile predator')
def _():
    c, b = '#4f6a6f', '#c8b898'
    dino(c, b, [((0, -.95, 1.9), (0, -1.55, 2.35), .34, .22, c)], [((0, -1.6, 2.45), (0, -1.85, 2.45), .23, .16, c), ((0, -1.85, 2.45), (0, -2.75, 2.27), .15, .08, c), ((0, -1.75, 2.28), (0, -2.65, 2.13), .08, .05, b)], [((0, .4, 1.7), (0, -.8, 1.8), .55, .45, c), ((0, .3, 1.45), (0, -.7, 1.55), .42, .36, b)], [((0, .7, 1.7), (0, 2.0, 1.55), .42, .24, c), ((0, 2.0, 1.55), (0, 3.6, 1.35), .24, .04, c)], [(.36, .45, 1.45, .1, .8, .27, .35)], k=.045, res=68,
         extra=[p for s in sides() for p in (((s*.33, -.8, 1.6), (s*.42, -.85, 1.2), .13, .09, c), ((s*.42, -.85, 1.2), (s*.38, -1.15, .95), .08, .06, c))])
    ys = np.linspace(-.9, 1.7, 14)
    top = [(y, 2.0+1.25*math.sin(math.pi*(y+1.0)/2.8)**.8) for y in ys]
    sheet(lambda u, v: (0, -.9+2.6*u, 1.95*(1-v)+v*np.interp(-.9+2.6*u, ys, [t[1] for t in top])), 26, 6, 'skin#c8582a', .05)
    for y, z in top[1:-1]:
        rod((0, y, 1.9), (0, y, z+.02), .045, 'skin'+c, .025, 8)
    eyes(.155, -1.87, 2.55, .035, 'gem#f0c020')
    for s in sides():
        teeth((s*.125, -1.95, 2.34), (s*.065, -2.78, 2.22), 10, .1, -1)
        for i in range(3):
            tube([(s*.38+(i-1)*.04, -1.18, .93), (s*.38+(i-1)*.06, -1.32, .86), (s*.38+(i-1)*.06, -1.35, .74)], [.025, .022, .002], 'bone#2a241c', 7)


@asset('creatures', 'dinosaur-egg-nest', DI+' idle-and-incremental', 'hatching baby jurassic')
def _():
    for i in range(130):
        a, r, z = i*2.4, .42+.07*math.sin(i*1.7), .03+.16*(i % 9)/9
        r -= 0
        b = a+rand(.5, .9)
        rod((r*math.cos(a), r*math.sin(a), z), (r*math.cos(b), r*math.sin(b), z+rand(-.03, .05)), .012, 'bark#8a6a44', .007, 5)
    lathe([(0, 0), (.44, 0), (.4, .06), (0, .05)], m='straw', seg=22)
    for i, (x, y, a) in enumerate(((-.16, .05, 20), (.17, .1, -25), (.04, .2, 10))):
        with at(x, y, .18, (0, a, 0)):
            lathe([(0, -.14), (.07, -.12), (.115, -.03), (.1, .07), (.05, .145), (0, .16)], m='ceramic#e0d4b0', seg=26)
            for k in range(14):
                t = rand(-.1, .1)
                w = np.interp(t, [-.12, -.03, .07, .145], [.07, .115, .1, .05])
                g = k*2.4
                ball(.016, (w*math.cos(g), w*math.sin(g), t), 'ceramic#8a9a5a', s=(1, 1, .8), seg=8, rows=5)
    with at(.02, -.15, .06):
        lathe([(0, 0), (.07, .02), (.115, .1), (.112, .12), (.1, .1), (0, .03)], m='ceramic#e0d4b0', seg=26)
        for i in ring(9, .108):
            extr([(-.045, 0), (.045, 0), (0, .05)], .012, (0, 0, .115), 'ceramic#e0d4b0', 'yz', b=.002)
        c = '#6aa85a'
        sdf([((0, 0, .08), (0, -.01, .16), .07, .055, c), ((0, -.01, .2), (0, -.025, .235), .05, .06, c), ((0, -.05, .23), (0, -.11, .22), .045, .028, c), ((0, -.04, .205), (0, -.1, .195), .03, .018, '#d8d49a')]+[((s*.06, -.05, .13), (s*.07, -.1, .135), .016, .012, c) for s in sides()], .02, 44, 'skin#ffffff')
        eyes(.042, -.075, .262, .019, 'black', 'white')
        lathe([(0, .055), (.035, .04), (.05, .0), (.046, .0), (.03, .035), (0, .05)], (.0, .0, .285), 'ceramic#e0d4b0', 18, (0, 10, 0))


@asset('creatures', 'dinosaur-skeleton-museum', DI+' escape-room-and-hidden-object', 'fossil bones exhibit t-rex')
def _():
    B = 'bone#d8c8a0'
    box(1.5, 4.8, .15, m='walnut', b=.02); None; box(1.4, 4.7, .02, (0, 0, .145), 'sand', b=0)
    sp = spline([(0, -1.2, 2.2), (0, -.8, 1.95), (0, -.3, 1.85), (0, .4, 1.75), (0, 1.2, 1.7), (0, 2.3, 1.85)], 7)
    n = len(sp)
    for i in range(n):
        r = .075*(1-.75*max(0, i/n-.45)/.55)
        ball(r, tuple(sp[i]), B, s=(1, .75, 1), seg=10, rows=7); rod(tuple(sp[i]), tuple(sp[i]+[0, .03, r*2.6]), r*.35, B, r*.15, 6)
    for i in range(9):
        p = sp[8+i]
        R = .3-.018*abs(i-4)
        for s in sides():
            tube([tuple(p), tuple(p+[s*R*.9, .0, -.12]), tuple(p+[s*R, -.02, -.4]), tuple(p+[s*R*.35, -.08, -.66])], [.022, .022, .018, .012], B, 6, 4)
    for s in sides():
        q = [(s*.2, .45, 1.65), (s*.28, .1, 1.05), (s*.28, .4, .5), (s*.28, .25, .22)]
        for a, b, r in zip(q, q[1:], (.055, .045, .035)):
            rod(a, b, r, B, r*.8); ball(r*1.5, a, B, seg=10, rows=6); ball(r*1.4, b, B, seg=10, rows=6)
        for i in (-1, 0, 1):
            tube([(s*.28, .25, .22), (s*.28+i*.08, .08, .2), (s*.28+i*.11, -.02, .17)], [.028, .022, .008], B, 7)
        rod((s*.16, .5, 1.75), (s*.18, .25, 1.35), .05, B, .03); tube([(s*.25, -.6, 1.5), (s*.27, -.55, 1.3), (s*.25, -.72, 1.22)], [.025, .02, .012], B, 7)
    with at(0, -1.25, 2.3):
        sdf([((0, 0, .02), (0, -.3, .04), .16, .14, '#ffffff'), ((0, -.3, .03), (0, -.75, -.02), .13, .08, '#ffffff')], .04, 40, B, cuts=[((s*.14, -.2, .06), None, (.09, .08, .075), 0, '#fff') for s in sides()]+[((s*.12, -.42, .03), None, (.07, .07, .05), 0, '#fff') for s in sides()]); sdf([((s*.12, 0, -.12), (s*.05, -.68, -.24), .045, .035, '#ffffff') for s in sides()]+[((-.05, -.68, -.24), (.05, -.68, -.24), .035, .035, '#ffffff')], .02, 32, B)
        for s in sides():
            teeth((s*.1, -.32, -.07), (s*.05, -.78, -.09), 8, .08, -1, B); teeth((s*.1, -.3, -.15), (s*.05, -.7, -.21), 7, .06, 1, B)
    for y, z in ((-.5, 1.8), (1.1, 1.65)):
        cyl(.018, z-.15, (0, y, .15), 'darksteel')
    box(.5, .05, .2, (0, -2.4, .1), 'brass', (-25, 0, 0), b=.01)
