"""Batch 6: bedroom and bathroom."""
from batch_06_parts import *  # noqa: F401,F403


BB = HOME+' colony-sim'


@asset('home', 'bathtub-clawfoot', BB, 'bathroom furniture')
def _():
    def f(o):
        return lambda u, v: ((.38-o)*(.72+.28*v)*np.sign(math.cos(u*TAU))*abs(math.cos(u*TAU))**.85, (.82-o)*(.8+.2*v)*np.sign(math.sin(u*TAU))*abs(math.sin(u*TAU))**.85, .16+o*.6+(.46-o*.6)*v**1.3)
    sheet(f(0), 40, 8, 'gloss#f4f4f0', 0); sheet(lambda u, v: f(.04)(1-u, v), 40, 8, 'gloss#fbfbf8', 0)
    for o, z in ((0, .162), (.04, .19)):
        extr([(f(o)(u, 0)[0], f(o)(u, 0)[1]) for u in np.arange(40)/40], .01, (0, 0, z-.006), 'gloss#f8f8f4', 'xy', b=0)
    tube([(f(.02)(u, 1)[0]*1.02, f(.02)(u, 1)[1]*1.02, .625) for u in np.arange(40)/40], .032, 'gloss#fbfbf8', 10, 0, True)
    extr([(f(.05)(u, .72)[0], f(.05)(u, .72)[1]) for u in np.arange(40)/40], .01, (0, 0, .46), 'liquid#8fd0e0', 'xy', b=0)
    for x in sides():
        for y in sides():
            tube([(x*.24, y*.52, .2), (x*.33, y*.6, .13), (x*.3, y*.6, .04)], [.03, .034, .022], 'gold', 9); ball(.035, (x*.3, y*.61, .025), 'gold', s=(1, 1.2, .7))
    tube([(0, .85, 0), (0, .85, .72), (0, .8, .82), (0, .7, .78)], .016, 'gold', 9); [cyl(.022, .03, (s*.07, .85, .74), 'white', axis='x') for s in sides()]
    for i in range(16):
        ball(rand(.03, .06), (rand(-.2, .2), rand(-.55, .3), .475), 'snow', s=(1, 1, .7), seg=10, rows=7)
    ball(.045, (.1, .4, .5), 'gloss#f4c430', s=(.8, 1.1, .8)); ball(.028, (.1, .37, .55), 'gloss#f4c430'); lathe([(.012, 0), (0, .03)], (.1, .345, .548), 'gloss#e8702a', 8, (90, 0, 0))


@asset('home', 'toilet-ceramic', BB, 'bathroom wc')
def _():
    w = 'gloss#f6f6f2'
    loft([[(x*a, y*b+c, z) for x, y in circ(1, 28)] for z, a, b, c in ((0, .12, .2, .02), (.1, .11, .18, .02), (.24, .15, .21, -.02), (.38, .19, .25, -.05), (.4, .19, .25, -.05))], w, sm=3)
    with at(0, -.05, .405):
        extr(np.c_[circ(1, 30)*[.195, .255]], .02, m='gloss#ffffff', plane='xy', b=.006, holes=[circ(1, 26)*[.12, .17]]); extr(circ(1, 26)*[.125, .175], .004, (0, 0, -.004), 'liquid#a8d8e4', 'xy', b=0)
    with node('lid', 0, .19, .43, (-82, 0, 0)):
        extr(circ(1, 30)*[.195, .24]+[0, -.24], .022, m='gloss#ffffff', plane='xy', b=.008)
    box(.4, .18, .36, (0, .33, .42), w, b=.03); box(.43, .21, .035, (0, .33, .78), w, b=.012); cyl(.03, .012, (0, .33, .815), 'chrome'); box(.2, .2, .42, (0, .28, 0), w, b=.03)


@asset('home', 'shower-cabin-glass', BB, 'bathroom')
def _():
    box(.95, .95, .1, m='gloss#f4f4f0', b=.02); box(.8, .8, .01, (0, 0, .095), 'gloss#dfe4e4'); cyl(.05, .008, (0, 0, .104), 'chrome'); box(.95, .04, 2.1, (0, .455, .098), 'marble'); box(.04, .95, 2.1, (-.455, 0, .098), 'marble')
    with node('door', .455, .43, .12):
        box(.02, .86, 1.95, (0, -.43, 0), 'glass'); box(.05, .03, .3, (.0, -.78, .9), 'chrome')
    box(.9, .02, 1.95, (0, -.455, .12), 'glass')
    for x, y in ((.455, -.455), (-.455, -.455), (.455, .455)):
        box(.056, .056, 2.0, (x, y, .096), 'chrome')
    for a, b in (((-.45, -.455, 2.1), (.455, -.455, 2.1)), ((.455, -.455, 2.1), (.455, .45, 2.1))):
        beam(a, b, .045, .045, 'chrome')
    tube([(0, .42, .9), (0, .42, 2.0), (0, .3, 2.08), (0, .2, 2.05)], .012, 'chrome', 9); lathe([(.015, .03), (.1, .008), (.1, 0), (0, 0)], (0, .2, 2.01), 'chrome', 26); box(.24, .05, .05, (0, .41, 1.0), 'chrome', b=.015)
    for s in sides():
        cyl(.025, .04, (s*.14, .41, 1.025), 'chrome', axis='x')
    box(.3, .1, .015, (-.2, .39, 1.3), 'chrome')
    for i, c in enumerate(('#e86aa0', '#4aa8d0')):
        cyl(.025, .13, (-.27+i*.09, .39, 1.315), 'gloss'+c); cyl(.012, .025, (-.27+i*.09, .39, 1.445), 'white')


@asset('home', 'washbasin-mirror', BB, 'bathroom sink vanity')
def _():
    box(.7, .45, .7, (0, 0, .05), 'oak', b=.008); box(.66, .4, .05, m='black'); box(.76, .5, .04, (0, 0, .75), 'marble', b=.006)
    for s in sides():
        box(.33, .015, .62, (s*.172, -.23, .09), 'wood#a87a48', b=.004); ball(.012, (s*.03, -.245, .45), 'brass')
    lathe([(0, 0), (.08, 0), (.17, .07), (.19, .12), (.182, .122), (.15, .07), (.05, .018), (0, .015)], (0, -.02, .79), 'gloss#fbfbf8', 36); tube([(0, .19, .79), (0, .19, 1.0), (0, .13, 1.05), (0, .05, 1.0)], .012, 'chrome', 9); box(.012, .05, .012, (0, .2, 1.03), 'chrome')
    with at(0, .21, 1.6):
        torus(.3, .02, m='brass', axis='y', seg=44, seg2=8); cyl(.295, .012, m='chrome', axis='y', seg=44)
    cup(.03, .09, .004, (.26, .08, .79), 'ceramic#7aa8a8')
    for i, c in enumerate(('#e84a4a', '#4a8ae8')):
        rod((.255+i*.01, .08, .8), (.235+i*.05, .07, .95), .004, 'gloss'+c); box(.012, .01, .03, (.235+i*.05, .066, .94), 'white')
    lathe([(0, 0), (.03, 0), (.03, .09), (.01, .11), (.01, .13), (0, .13)], (-.26, .08, .79), 'gloss#e8c4a8', 18); tube([(-.26, .08, .92), (-.26, .08, .94), (-.26, .04, .94)], .005, 'gold', 6, 0)


@asset('home', 'wardrobe-antique', BB+' survival-horror', 'bedroom furniture closet')
def _():
    m = 'mahogany'
    box(1.3, .6, .12, (0, 0, .08), m); box(1.24, .55, 1.7, (0, 0, .2), m, b=.008); box(1.36, .64, .08, (0, 0, 1.9), m, b=.02); extr(spline([(-.62, 0), (-.35, .06), (0, .2), (.35, .06), (.62, 0)], 4), .05, (0, -.28, 1.97), m)
    for x in sides():
        for y in sides():
            ball(.05, (x*.58, y*.24, .05), m)
        with node('door_l' if x < 0 else 'door_r', x*.61, -.28, .22):
            box(.6, .03, 1.64, (-x*.305, 0, 0), 'wood#8a4630', b=.004)
            for z, h in ((.1, .62), (.84, .7)):
                box(.42, .014, h, (-x*.305, -.018, z), m, b=.006); extr(inset(np.array(rrect(.4, h-.02, .05, 3)), .035), .012, (-x*.305, -.024, z+h/2), 'wood#8a4630', b=.004)
            torus(.02, .004, (-x*.56, -.03, .78), 'brass', axis='y', seg=16, seg2=6)


@asset('home', 'bunk-bed-kids', BB, 'bedroom furniture children')
def _():
    for x in sides():
        for y in sides():
            box(.08, .08, 1.7, (x*.48, y*.98, 0), 'pine')
        for z in (.3, 1.15):
            box(.03, 1.9, .14, (x*.48, 0, z), 'pine')
    for k, (z, c) in enumerate(((.32, '#3f7fc0'), (1.17, '#e0703a'))):
        box(.92, 1.9, .04, (0, 0, z), 'pine'); box(.9, 1.86, .15, (0, 0, z+.04), 'white', b=.04); box(.94, 1.3, .08, (0, -.27, z+.15), 'cloth'+c, b=.035); box(.55, .34, .1, (0, .72, z+.18), 'cloth#f4f1ea', b=.045)
        extr(star(5, .13, .055), .012, (0, -.3, z+.226), 'cloth#f4e06a', 'xy')
    for s in sides():
        for z in (.55, 1.4, 1.58):
            box(.9, .03, .07, (0, s*.98, z), 'pine')
    box(.03, 1.3, .07, (.48, .25, 1.52), 'pine')
    for s in sides():
        beam((.54, -.6+s*.18, 0), (.54, -.6+s*.18, 1.6), .035, .06, 'pine', (1, 0, 0))
    for i in range(5):
        box(.05, .36, .05, (.545, -.6, .22+i*.27), 'pine')


@asset('home', 'dressing-table-mirror', BB+' visual-novel', 'bedroom furniture vanity')
def _():
    w = 'white'
    box(1.1, .45, .04, (0, 0, .72), w, b=.01); box(1.04, .4, .14, (0, 0, .58), w)
    for x in sides():
        for y in sides():
            lathe([(0, 0), (.015, 0), (.02, .1), (.03, .5), (.025, .54), (0, .58)], (x*.48, y*.16, 0), w, 14)
    for i in range(3):
        box(.3, .015, .1, ((i-1)*.34, -.205, .6), 'paint#f4f0ea', b=.004); ball(.012, ((i-1)*.34, -.22, .65), 'gold')
    for k, (x, a, W, H) in enumerate(((0, 0, .5, .72), (-.4, 28, .26, .6), (.4, -28, .26, .6))):
        with at(x, .17-.06*(k > 0), .77, (0, 0, a)):
            o = np.vstack([[(-W/2, 0), (W/2, 0)], [(W/2*math.cos(t), H-.12+.12*math.sin(t)) for t in np.linspace(0, math.pi, 14)]])
            extr(o, .03, m='gold', b=.006); extr(inset(o, .028), .034, m='chrome', b=0)
    with at(0, -.48, 0):
        cyl(.17, .08, (0, 0, .38), 'cloth#d88aa0', b=.03); legs(.28, .28, .38, .03, w)
    lathe([(0, 0), (.02, 0), (.028, .03), (.01, .05), (.012, .07), (0, .08)], (-.38, -.08, .76), 'gem#e8a0c0', 16); lathe([(0, 0), (.028, 0), (.028, .035), (0, .04)], (-.29, -.1, .76), 'gold', 18); [box(.02, .02, .06, (.36+i*.03, -.08, .76), 'gloss'+c, b=.006) for i, c in enumerate(('#c42a4a', '#e86a8a'))]


@asset('home', 'cot-baby-mobile', BB, 'bedroom nursery crib furniture')
def _():
    w = 'white'
    for x in sides():
        for y in sides():
            box(.05, .05, .95, (x*.33, y*.62, 0), w); ball(.035, (x*.33, y*.62, .97), 'pine')
        for z in (.3, .86):
            box(.04, 1.22, .05, (x*.33, 0, z), w)
        for i in range(11):
            rod((x*.33, -.5+i*.1, .32), (x*.33, -.5+i*.1, .88), .01, w, seg=7)
        for z in (.3, .86):
            box(.64, .04, .05, (0, x*.62, z), w)
        for i in range(5):
            rod((-.2+i*.1, x*.62, .32), (-.2+i*.1, x*.62, .88), .01, w, seg=7)
    box(.62, 1.2, .03, (0, 0, .3), 'pine'); box(.6, 1.18, .1, (0, 0, .33), 'cloth#f4f1ea', b=.03); box(.62, .7, .05, (0, -.2, .42), 'cloth#a8d0e0', b=.022); box(.36, .24, .06, (0, .42, .42), 'cloth#f8e8b0', b=.028)
    tube([(0, .64, .85), (0, .66, 1.45), (0, .45, 1.65), (0, .1, 1.62)], .012, w, 8); cyl(.05, .02, (0, .1, 1.55), 'pine')
    for i, c in enumerate(('#f0c040', '#e87a8a', '#7ac0d8', '#a8d07a')):
        a = i*TAU/4+.4
        x, y = .17*math.cos(a), .1+.17*math.sin(a)
        rod((0, .1, 1.56), (x, y, 1.55), .005, 'pine'); rod((x, y, 1.55), (x, y, 1.36), .002, 'rope', seg=4); extr(star(5, .05, .025), .02, (x, y, 1.33), 'cloth'+c, rot=(0, 0, i*30))


@asset('home', 'vacuum-cleaner-upright', BB+' job-simulator', 'cleaning appliance')
def _():
    box(.32, .3, .09, (0, -.05, .02), 'gloss#c8322a', b=.035); box(.3, .02, .03, (0, -.205, .03), 'black')
    for s in sides():
        cyl(.05, .03, (s*.15, .08, .05), 'black', axis='x')
    with at(0, .06, .08, (-14, 0, 0)):
        cyl(.065, .3, (0, 0, .05), 'glass'); cyl(.05, .18, (0, 0, .06), 'cloth#8a8278'); lathe([(.07, 0), (.075, .08), (.05, .14), (.03, .16), (0, .16)], (0, 0, .35), 'gloss#c8322a', 26); torus(.067, .008, (0, 0, .05), 'gloss#c8322a', seg=26, seg2=7); rod((0, .02, .48), (0, .02, 1.05), .015, 'chrome'); tube([(0, .02, 1.03), (0, .03, 1.15), (0, -.03, 1.22), (0, -.07, 1.15), (0, -.02, 1.08)], .015, 'black', 9); tube([(.06, .03, .1), (.12, .08, .4), (.05, .08, .7), (0, .03, .82)], .016, 'rubber#5a5f66', 9)


@asset('home', 'laundry-basket-iron', BB+' job-simulator', 'ironing board washing')
def _():
    with at(0, 0, .82):
        extr(spline([(-.17, .6), (.17, .6), (.19, .2), (.18, -.2), (.1, -.5), (0, -.64), (-.1, -.5), (-.18, -.2), (-.19, .2)], 4, True), .035, m='cloth#7aa8c8', plane='xy', b=.012)
    for a, b in (((-.14, .42, 0), (-.1, -.3, .82)), ((.14, .42, 0), (.1, -.3, .82)), ((0, -.42, 0), (0, .4, .82))):
        rod(a, b, .012, 'steel')
    rod((-.2, .42, .012), (.2, .42, .012), .012, 'steel'); rod((-.16, -.42, .012), (.16, -.42, .012), .012, 'steel')
    with at(0, .28, .857, (0, 0, 15)):
        extr(spline([(-.055, .11), (.055, .11), (.06, .02), (0, -.13), (-.06, .02)], 4, True), .015, m='chrome', plane='xy'); extr(spline([(-.05, .105), (.05, .105), (.052, .02), (0, -.1), (-.052, .02)], 4, True), .035, (0, 0, .015), 'gloss#3f8ac0', 'xy', b=.012); tube([(0, .09, .05), (0, .08, .1), (0, -.03, .1), (0, -.06, .05)], .012, 'gloss#3f8ac0', 9)
    with at(.55, .05, 0):
        lathe([(0, 0), (.18, 0), (.25, .32), (.24, .32), (.17, .015), (0, .015)], m='plastic#e8e4da', seg=30); torus(.25, .015, (0, 0, .32), 'plastic#e8e4da', seg=30, seg2=7)
        for i in range(9):
            blob(.11, (.12*math.cos(i*2.4), .12*math.sin(i*2.4), .3+.02*(i % 3)), 'cloth'+pick('#e86a6a', '#6a9ae0', '#f4f0e4', '#e8c04a', '#7ab88a'), (1.2, 1, .7), n=.2, sub=2)
