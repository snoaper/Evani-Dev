"""Batch 3: kitchen appliances and musical instruments."""
from batch_03_parts import *  # noqa: F401,F403


KIT = FOOD+' life-sim'

# ---- appliances
@asset('home', 'fridge-retro-mint', KIT, 'kitchen appliance refrigerator')
def _():
    c = 'gloss#8fcdb8'
    for x in sides():
        for y in sides():
            cyl(.025, .06, (x*.27, y*.25, 0), 'chrome')
    box(.7, .62, 1.6, (0, .03, .06), c, b=.09)
    with node('door', -.35, -.29, .1):
        box(.7, .1, 1.08, (.35, -.02, 0), c, b=.045)
        box(.03, .05, .3, (.6, -.09, .55), 'chrome', b=.012)
    with node('freezer_door', -.35, -.29, 1.2):
        box(.7, .1, .42, (.35, -.02, 0), c, b=.045)
        box(.03, .05, .18, (.6, -.09, .1), 'chrome', b=.012)
        box(.2, .02, .035, (.25, -.075, .26), 'chrome')


@asset('home', 'microwave-oven', KIT, 'kitchen appliance')
def _():
    box(.5, .36, .28, (0, 0, .012), 'paint#d9dcdf', b=.012)
    for x in sides():
        box(.04, .3, .015, (x*.2, 0, 0), 'black')
    with node('door', -.245, -.18, .02):
        box(.36, .025, .264, (.18, -.0125, 0), 'gloss#1b1d20', b=.006)
        box(.27, .004, .17, (.165, -.0255, .047), 'gloss#3a4a50', b=0)
        box(.018, .03, .2, (.335, -.035, .032), 'chrome', b=.006)
    box(.115, .012, .25, (.185, -.181, .027), 'gloss#1b1d20')
    box(.09, .004, .035, (.185, -.188, .225), 'screen#4fe0a0')
    for i in range(12):
        box(.022, .004, .018, (.156+(i % 3)*.029, -.188, .1+(i//3)*.027), 'white', b=.003)
    box(.09, .006, .035, (.185, -.189, .042), 'chrome')


@asset('home', 'toaster-two-slice', KIT, 'kitchen appliance bread')
def _():
    carve(lambda: box(.28, .17, .18, (0, 0, .012), 'chrome', b=.035), *[lambda y=y: box(.2, .03, .2, (0, y*.034, .06), 'black', b=0) for y in sides()])
    box(.29, .15, .03, (0, 0, 0), 'black', b=.01)
    for y in sides():
        box(.13, .016, .13, (0, y*.034, .09), 'food#c98f4c', b=.007)
        box(.112, .0175, .112, (0, y*.034, .098), 'food#e6bf82', b=.002)
    box(.012, .05, .02, (.147, 0, .13), 'black')
    cyl(.018, .016, (.143, 0, .06), 'black', axis='x', seg=18)


@asset('home', 'blender-smoothie', KIT, 'kitchen appliance drink')
def _():
    lathe([(0, 0), (.09, 0), (.095, .015), (.075, .11), (.06, .13), (0, .13)], m='gloss#c8322a', seg=28)
    cyl(.02, .015, (0, -.083, .055), 'chrome', axis='y')
    lathe([(0, .145), (.05, .145), (.055, .16), (.078, .34), (.074, .34), (.05, .165), (0, .16)], m='glass', seg=24)
    lathe([(0, .165), (.048, .165), (.065, .29), (0, .29)], m='liquid#e86a8a', seg=24)
    cyl(.056, .02, (0, 0, .13), 'black', seg=24)
    cyl(.08, .022, (0, 0, .34), 'black', seg=24)
    cyl(.03, .02, (0, 0, .36), 'black')
    tube([(.07, 0, .32), (.125, 0, .31), (.12, 0, .2), (.06, 0, .19)], .009, 'glass', 8)


@asset('home', 'stand-mixer-cream', KIT, 'kitchen appliance baking')
def _():
    c = 'gloss#efe3c8'
    box(.2, .34, .035, (0, 0, 0), c, b=.016)
    extr(spline([(.07, .03), (.16, .03), (.155, .15), (.12, .24), (.06, .24), (.075, .14)], 4, True), .11, m=c, plane='yz', b=.03)
    with node('head', 0, .12, .24):
        sdf([((0, .03, .045), (0, -.2, .05), .062, .055, '#efe3c8')], .01, 34, 'gloss')
        torus(.058, .004, (0, -.17, .049), 'chrome', axis='y', seg=28, seg2=6)
        cyl(.016, .02, (0, -.262, .05), 'chrome', axis='y')
        cyl(.03, .035, (0, -.17, -.03), 'chrome')
        with at(0, -.17, 0):
            for i in ring(4):
                tube([(0, 0, -.03), (.035, 0, -.08), (0, 0, -.13)], .002, 'steel', 5, 4)
    lathe([(0, 0), (.045, 0), (.05, .01), (.09, .05), (.1, .12), (.095, .12), (.085, .055), (0, .02)], (0, -.05, .035), 'steel', 32)
    cyl(.09, .004, (0, -.05, .1), 'food#f4e6c4', seg=28)
    cyl(.012, .02, (.06, .1, .17), 'black', axis='x')


@asset('home', 'coffee-machine-espresso', KIT+' tycoon', 'kitchen appliance cafe')
def _():
    box(.6, .45, .05, (0, 0, .03), 'steel')
    for x in sides():
        for y in sides():
            cyl(.02, .03, (x*.26, y*.18, 0), 'black')
    box(.6, .22, .34, (0, .11, .08), 'gloss#b0302a', b=.02)
    box(.62, .46, .12, (0, 0, .36), 'steel', b=.03)
    box(.52, .22, .008, (0, -.1, .078), 'black')
    for i in range(14):
        box(.004, .21, .006, (-.24+i*.037, -.1, .085), 'steel', b=0)
    for x in (-.14, .14):
        cyl(.04, .06, (x, -.1, .31), 'chrome', seg=20)
        cyl(.036, .025, (x, -.1, .285), 'steel', seg=20)
        rod((x, -.13, .297), (x, -.27, .29), .013, 'walnut')
        cyl(.008, .025, (x, -.1, .262), 'steel')
        cup(.03, .05, .004, (x, -.1, .09), 'ceramic', r2=.036)
        cyl(.03, .003, (x, -.1, .125), 'liquid#3f2415')
    for x in sides():
        tube([(x*.27, -.17, .4), (x*.28, -.24, .38), (x*.27, -.23, .18)], .006, 'chrome', 7)
        ball(.018, (x*.27, -.23, .42), 'black')
    cyl(.035, .014, (0, -.232, .42), 'white', axis='y')
    for i in range(6):
        cup(.028, .045, .004, (-.2+i*.08, .06, .48), 'ceramic', r2=.034, seg=16)
    for s in sides():
        box(.58, .008, .03, (0, s*.17+.03, .482), 'chrome')


@asset('home', 'washing-machine-front', KIT+' job-simulator', 'laundry appliance')
def _():
    box(.6, .55, .84, (0, 0, .02), 'paint#e9ecee', b=.015)
    box(.56, .5, .02, m='black')
    box(.58, .02, .11, (0, -.272, .74), 'paint#cdd3d8')
    cyl(.028, .03, (.06, -.29, .795), 'chrome', axis='y')
    box(.12, .01, .05, (.2, -.284, .77), 'screen#58c8ff')
    box(.18, .014, .08, (-.18, -.284, .755), 'paint#e9ecee')
    with node('door', -.2, -.285, .42):
        lathe([(.15, 0), (.2, 0), (.205, .02), (.19, .035), (.155, .03), (.15, 0)], (.2, 0, 0), 'chrome', 36, (90, 0, 0))
        ball(.155, (.2, .03, 0), 'gloss#3a4c56', s=(1, .45, 1), seg=28, rows=14)
        box(.03, .025, .09, (.385, -.03, -.045), 'black')


@asset('home', 'kitchen-sink-cabinet', KIT, 'cupboard faucet furniture')
def _():
    box(1.18, .56, .1, (0, .02, 0), 'black')
    box(1.2, .6, .72, (0, 0, .1), 'paint#5f7f86', b=.006)
    with node('door_left', -.59, -.3, .13):
        box(.58, .025, .66, (.295, -.012, 0), 'paint#6f929a'); box(.44, .01, .52, (.295, -.028, .07), 'paint#5f7f86'); box(.012, .025, .12, (.53, -.037, .44), 'brass')
    with node('door_right', .59, -.3, .13):
        box(.58, .025, .66, (-.295, -.012, 0), 'paint#6f929a'); box(.44, .01, .52, (-.295, -.028, .07), 'paint#5f7f86'); box(.012, .025, .12, (-.53, -.037, .44), 'brass')
    carve(lambda: box(1.26, .66, .05, (0, 0, .82), 'marble', b=.008), lambda: box(.62, .42, .2, (0, -.03, .75), 'marble', b=.04))
    for a in ((.62, .012, .18, 0, -.24, .67), (.62, .012, .18, 0, .18, .67), (.012, .42, .18, -.31, -.03, .67), (.012, .42, .18, .31, -.03, .67), (.62, .42, .012, 0, -.03, .665)):
        box(*a[:3], a[3:], 'steel', b=0)
    cyl(.03, .02, (0, .25, .87), 'chrome')
    tube([(0, .25, .88), (0, .25, 1.12), (0, .17, 1.2), (0, .08, 1.12), (0, .08, 1.08)], .012, 'chrome', 10)
    for s in sides():
        cyl(.018, .04, (s*.1, .25, .87), 'chrome')
        box(.06, .012, .01, (s*.12, .25, .91), 'chrome')


@asset('home', 'kettle-whistling', KIT, 'kitchen appliance tea')
def _():
    lathe([(0, 0), (.095, 0), (.105, .015), (.1, .06), (.07, .12), (.045, .135), (0, .137)], m='gloss#2f7f8a', seg=32, sm=2)
    lathe([(0, 0), (.044, 0), (.035, .012), (0, .018)], (0, 0, .135), 'chrome', 24)
    ball(.013, (0, 0, .16), 'black')
    tube([(0, -.08, .07), (0, -.12, .09), (0, -.15, .13)], [.026, .018, .013], 'gloss#2f7f8a', 12)
    cyl(.015, .015, (0, -.152, .137), 'chrome', axis='z', rot=(30, 0, 0))
    tube([(0, -.065, .12), (0, -.07, .2), (0, 0, .24), (0, .07, .2), (0, .065, .12)], .006, 'chrome', 8)
    tube([(0, -.045, .225), (0, 0, .24), (0, .045, .225)], .013, 'black', 10)


@asset('home', 'pots-pans-hanging-rack', KIT, 'kitchen cookware copper')
def _():
    for s in sides():
        rod((-.6, s*.15, 1.0), (.6, s*.15, 1.0), .01, 'blackiron')
        rod((s*.6, -.15, 1.0), (s*.6, .15, 1.0), .01, 'blackiron')
        chain((s*.5, 0, 1.0), (s*.5, 0, 1.35), .04, .005, 'blackiron')
        rod((s*.5, -.15, 1.0), (s*.5, .15, 1.0), .008, 'blackiron')
    for i, (r, h, c) in enumerate(((.13, .035, 'blackiron'), (.09, .09, 'copper'), (.11, .1, 'copper'), (.14, .04, 'steel'), (.075, .07, 'copper'))):
        x = -.46+i*.23
        y = .15 if i % 2 else -.15
        l = .2+r*.4
        tube([(x, y, 1.02), (x, y+.015, 1.0), (x, y, .97), (x, y-.012, .95), (x, y, .94)], .004, 'blackiron', 6)
        torus(.014, .004, (x, y, .93), 'steel', axis='y', seg=14, seg2=6)
        beam((x, y, .925), (x, y, .925-l), .024, .008, 'steel' if c != 'blackiron' else c, (0, 1, 0))
        lathe([(0, 0), (r*.9, 0), (r, h), (r*.965, h), (r*.86, .006), (0, .006)], (x, y+h*.5, .925-l-r*.95), c, 28, (90, 0, 0))


# ---- instruments
MUS = 'tap-rhythm note-highway-rhythm rhythm-action'


@asset('play', 'acoustic-guitar', MUS, 'music instrument string')
def _():
    o = spline([(0, 0), (.14, .02), (.195, .12), (.17, .24), (.125, .3), (.14, .39), (.12, .46), (0, .485)], 5)
    o = np.vstack([o, (o*[-1, 1])[::-1][1:-1]])
    with at(0, 0, .02):
        extr(o, .095, m='mahogany', b=.004)
        extr(inset(o, .004), .099, m='pine', b=.001)
        extr(circ(.05, 28, 0, .3), .104, m='black', b=0)
        torus(.054, .004, (0, -.0505, .3), 'ebony', axis='y', seg=36, seg2=6)
        box(.055, .02, .52, (0, -.055, .37), 'ebony', b=.004)
        box(.05, .025, .4, (0, -.036, .48), 'mahogany', b=.008)
        for i in range(16):
            box(.054, .003, .002, (0, -.066, .87-.03*i-.0*i), 'steel', b=0)
        extr([(-.028, .88), (.028, .88), (.038, 1.05), (.0, 1.04), (-.038, 1.05)], .018, (0, -.045, 0), 'mahogany')
        box(.13, .014, .025, (0, -.055, .14), 'ebony')
        for i in range(6):
            x = (i-2.5)*.0088
            rod((x*1.15, -.066, .15), (x, -.0695, .89), .0008, 'steel', seg=4)
            s = -1 if i < 3 else 1
            cyl(.006, .02, (s*.045, -.045, .92+(i % 3)*.045), 'chrome', axis='x', seg=8)
            ball(.009, (s*.06, -.045, .92+(i % 3)*.045), 'white', s=(.6, .8, 1), seg=10, rows=7)


@asset('play', 'electric-guitar-red', MUS, 'music instrument string rock')
def _():
    o = spline([(0, 0), (.13, -.01), (.17, .1), (.12, .2), (.135, .33), (.1, .42), (.06, .34), (.03, .31), (-.03, .31), (-.07, .36), (-.12, .47), (-.15, .4), (-.12, .22), (-.17, .11), (-.13, 0)], 5, True)
    with at(0, 0, .02):
        extr(o, .045, m='gloss#c4222a', b=.012)
        extr(spline([(.02, .05), (.11, .06), (.12, .13), (.08, .19), (.1, .3), (.06, .27), (-.06, .3), (-.05, .1)], 4, True), .006, (0, -.024, 0), 'white', b=.001)
        box(.045, .018, .66, (0, -.03, .26), 'birch', b=.006)
        box(.044, .006, .62, (0, -.041, .28), 'ebony', b=.002)
        for i in range(20):
            box(.044, .002, .002, (0, -.0445, .89-.62*(1-.944**(i+1))*1.38), 'steel', b=0)
        extr(spline([(-.022, .9), (.022, .9), (.03, .98), (.045, 1.07), (.0, 1.1), (-.03, 1.03)], 4, True), .016, (0, -.026, 0), 'birch')
        for z in (.12, .19, .25):
            box(.07, .014, .018, (0, -.03, z), 'black')
        box(.075, .016, .03, (0, -.032, .055), 'chrome')
        for i in range(6):
            x = (i-2.5)*.0075
            rod((x*1.2, -.044, .07), (x, -.0465, .92), .0007, 'steel', seg=4)
            cyl(.004, .02, (.03+.006*i*.3, -.034, .93+i*.026), 'chrome', axis='y', seg=8)
            ball(.008, (.05+.003*i, -.026, .93+i*.026), 'chrome', seg=8, rows=6)
        for i in range(3):
            cyl(.012, .015, (.075+.012*i, -.033, .15-.04*i), 'white', axis='y', seg=14)
        tube([(.045, -.04, .08), (.06, -.07, .12), (.05, -.075, .2)], .003, 'chrome', 6)


@asset('play', 'violin-with-bow', MUS+' visual-novel', 'music instrument string orchestra')
def _():
    o = spline([(0, 0), (.07, .008), (.103, .07), (.09, .12), (.055, .16), (.06, .2), (.082, .27), (.065, .34), (0, .355)], 5)
    o = np.vstack([o, (o*[-1, 1])[::-1][1:-1]])
    extr(o, .032, m='wood#a4511f', b=.002)
    for s in sides():
        extr(inset(o, -.003), .004, (0, s*.017, 0), 'wood#b8622a', b=.0015)
        tube([(s*.036, -.0205, .13), (s*.03, -.0205, .16), (s*.034, -.0205, .19), (s*.027, -.0205, .215)], .002, 'black', 5)
    box(.028, .02, .15, (0, -.02, .34), 'wood#a4511f')
    box(.03, .007, .27, (0, -.034, .22), 'ebony', b=.002)
    extr([(-.02, 0), (.02, 0), (.017, .026), (0, .032), (-.017, .026)], .004, (0, -.032, .165), 'pine', rot=(90, 0, 0), plane='xz')
    extr([(-.01, .01), (.01, .01), (.022, .11), (-.022, .11)], .006, (0, -.032, 0), 'ebony')
    torus(.013, .006, (0, -.012, .565), 'wood#a4511f', axis='x', seg=16, seg2=8)
    box(.02, .02, .07, (0, -.012, .49), 'wood#a4511f')
    ball(.03, (-.05, -.028, .02), 'ebony', s=(1, .5, .9))
    for i in range(4):
        x = (i-1.5)*.006
        tube([(x*1.4, -.034, .11), (x*1.3, -.064, .165), (x, -.0395, .49)], .0005, 'silver', 4, 0)
        rod((-.03, -.012, .5+i*.013), (.03, -.012, .5+i*.013), .003, 'ebony', seg=7) if i % 2 else rod((-.03, -.012, .5+i*.013), (.03, -.012, .5+i*.013), .0031, 'ebony', seg=7)
    with at(.17, 0, 0, (0, 4, 0)):
        tube([(0, 0, 0), (.006, 0, .37), (0, 0, .74)], [.004, .0035, .003], 'mahogany', 7)
        rod((-.017, 0, .04), (-.014, 0, .735), .002, 'white', seg=5)
        box(.022, .01, .04, (-.008, 0, .03), 'ebony')
        box(.018, .008, .012, (-.007, 0, .733), 'ebony')


@asset('play', 'drum-kit-five-piece', MUS, 'music instrument percussion band')
def _():
    c = 'gloss#1f4f9a'
    def drum(r, h, x, y, z, rot=(0, 0, 0)):
        with at(x, y, z, rot):
            cyl(r, h, (0, 0, -h/2), c, seg=30, b=.004)
            for s in sides():
                cyl(r*.97, .008, (0, 0, s*h/2-.004), 'white', seg=30)
                torus(r*1.02, .009, (0, 0, s*h/2-s*.012), 'chrome', seg=30, seg2=6)
            for i in ring(6, r*1.03):
                box(.012, .014, h*.5, (0, 0, -h*.25), 'chrome')
    drum(.28, .4, 0, 0, .29, (90, 0, 0))
    drum(.15, .2, -.18, 0, .74, (16, -10, 0))
    drum(.16, .22, .18, 0, .74, (16, 10, 0))
    drum(.21, .38, .55, .28, .35)
    drum(.17, .14, -.42, .32, .6)
    for i in ring(3, 0, 0):
        rod((.21, 0, .3), (.23, 0, 0), .008, 'chrome')
    for i in range(3):
        a = i*TAU/3
        rod((.55+.215*math.cos(a), .28+.215*math.sin(a), .35), (.55+.23*math.cos(a), .28+.23*math.sin(a), 0), .007, 'chrome')
        rod((-.42, .32, .3), (-.42+.2*math.cos(a), .32+.2*math.sin(a), 0), .007, 'chrome')
        rod((-.42, .32, .45), (-.42+.15*math.cos(a), .32+.15*math.sin(a), .53), .006, 'chrome')
    rod((-.42, .32, .28), (-.42, .32, .48), .01, 'chrome')
    rod((0, .0, .55), (0, 0, .72), .014, 'chrome')
    for x, y, z, r in ((-.7, .1, 1.0, .2), (.62, -.08, 1.12, .24), (-.72, .5, .82, .17), (-.72, .5, .85, .17)):
        lathe([(0, .02), (.03, .018), (.045, .006), (r, -.012), (r, -.015), (.04, .002), (0, .014)], (x, y, z), 'brass', 32, (6, 0, 0) if r != .17 else (0, 0, 0 if z < .84 else 0))
        rod((x, y, .1), (x, y, z+.05), .008, 'chrome')
        for i in range(3):
            a = i*TAU/3+.5
            rod((x, y, .3), (x+.2*math.cos(a), y+.2*math.sin(a), 0), .007, 'chrome')


@asset('play', 'trumpet-brass', MUS, 'music instrument horn jazz')
def _():
    with at(0, 0, .12):
        m = 'gold'
        lathe([(.0057, 0), (.007, .1), (.012, .2), (.026, .27), (.06, .31), (.062, .312), (.058, .311), (.02, .262), (.005, .1), (.0057, 0)], (0, .02, 0), m, 28, (90, 0, 0), sm=2)
        tube([(0, .02, 0), (0, .16, 0), (0, .19, -.035), (0, .16, -.07), (0, -.1, -.07), (0, -.13, -.035), (0, -.1, 0)][:5], .006, m, 10)
        tube([(.014, .3, 0), (.014, -.08, 0), (.014, -.115, -.035), (.014, -.08, -.07), (.014, .06, -.07)], .0058, m, 10)
        lathe([(.004, 0), (.005, .05), (.013, .075), (.0125, .078), (0, .068)], (.014, .295, 0), 'silver', 18, (-90, 0, 0))
        for i in range(3):
            y = .02-i*.026
            cyl(.0105, .1, (.007, y+.01, -.085), m, seg=16)
            rod((.007, y+.01, .015), (.007, y+.01, .04), .003, 'silver')
            cyl(.009, .005, (.007, y+.01, .04), 'white', seg=14)
        torus(.012, .003, (.02, -.06, .012), m, axis='x', seg=16, seg2=6)
    for s in sides():
        rod((0, -.05, .045), (s*.08, -.05+s*.03, 0), .004, 'black')
    rod((0, -.05, .045), (0, .1, 0), .004, 'black')
    rod((0, -.05, .04), (0, -.05, .06), .005, 'black')


@asset('play', 'djembe-drum', MUS, 'music instrument percussion african')
def _():
    lathe([(0, .02), (.1, 0), (.12, 0), (.085, .16), (.075, .24), (.1, .34), (.16, .45), (.17, .55), (.165, .6), (0, .6)], m='mahogany', seg=32, sm=3)
    lathe([(0, .604), (.166, .602), (.174, .58), (.172, .55)], m='skin#e8d2a8', seg=32)
    for z in (.565, .535):
        torus(.175, .005, (0, 0, z), 'blackiron', seg=32, seg2=6)
    torus(.103, .005, (0, 0, .335), 'blackiron', seg=28, seg2=6)
    P = [((.177 if k % 2 else .106)*math.cos(k*TAU/36), (.177 if k % 2 else .106)*math.sin(k*TAU/36), .535 if k % 2 else .34) for k in range(36)]
    tube(P, .0028, 'rope#e4dcc8', 5, 0, True)
    for k in range(14):
        a = k*TAU/14
        extr([(-.012, 0), (.012, 0), (0, .035)], .006, (.093*math.cos(a), .093*math.sin(a), .09), 'paint#e0b050', rot=(0, 0, math.degrees(a)+90))


@asset('play', 'dj-turntable-mixer', MUS+' party-minigames', 'music deck club')
def _():
    box(1.25, .4, .07, (0, 0, .01), 'plastic#25272b', b=.01)
    for s in sides():
        with at(s*.42, 0, .08):
            box(.37, .36, .008, m='paint#b8bec4')
            with node('record_left' if s < 0 else 'record_right', -.03, 0, .008):
                cyl(.15, .012, m='steel', seg=40)
                cyl(.148, .003, (0, 0, .012), 'gloss#121214', seg=40)
                for r in (.07, .09, .11, .13):
                    torus(r, .0008, (0, 0, .0152), 'gloss#2a2a2e', seg=36, seg2=4)
                cyl(.045, .0012, (0, 0, .015), 'paint#e0592a' if s < 0 else 'paint#2fa0a8', seg=28)
                cyl(.003, .015, (0, 0, .015), 'steel', seg=8)
            cyl(.022, .035, (.15, .13, .008), 'steel')
            tube([(.15, .13, .04), (.155, 0, .04), (.13, -.09, .035), (.09, -.11, .03)], .004, 'chrome', 7)
            box(.018, .03, .01, (.085, -.112, .022), 'black')
            box(.012, .1, .004, (.155, -.11, .008), 'black')
            box(.018, .012, .01, (.155, -.1, .01), 'white')
    for i in range(4):
        for j in range(3):
            cyl(.011, .014, (-.105+i*.07, .14-j*.045, .08), 'white' if j else 'paint#e0592a', seg=12)
        box(.006, .09, .002, (-.105+i*.07, -.05, .08), 'black', b=0)
        box(.022, .012, .014, (-.105+i*.07, -.07+.02*i, .081), 'white')
        for k in range(5):
            box(.01, .006, .003, (-.105+i*.07+.018, -.08+k*.012, .08), 'glow'+('#4cff7a' if k < 3 else '#ffb03a' if k < 4 else '#ff4030'), b=0)
    box(.14, .006, .002, (0, -.13, .08), 'black', b=0)
    box(.012, .022, .014, (.02, -.13, .081), 'white')


@asset('play', 'microphone-stand', MUS, 'music stage singer')
def _():
    cyl(.14, .025, m='blackiron', seg=28)
    cyl(.012, 1.0, (0, 0, .02), 'black', seg=12)
    cyl(.018, .06, (0, 0, .85), 'chrome', seg=12)
    cyl(.009, .5, (0, 0, .98), 'chrome', seg=12)
    with at(0, -.01, 1.48, (50, 0, 0)):
        lathe([(0, -.1), (.011, -.1), (.013, -.02), (.02, .06), (.021, .075), (0, .075)], m='gunmetal', seg=18)
        ball(.027, (0, 0, .095), 'steel', seg=18, rows=12)
        torus(.0275, .003, (0, 0, .093), 'chrome', seg=20, seg2=6)
        box(.03, .03, .05, (0, 0, -.04), 'black')
    tube([(0, .07, 1.41), (.04, .1, 1.2), (-.03, .03, .8), (.03, -.02, .4), (.05, .05, .05), (.2, .12, .008), (.3, 0, .008)], .004, 'rubber', 6)


@asset('play', 'xylophone-rainbow', MUS+' party-minigames', 'music instrument toy')
def _():
    C = ('#d8322a', '#ea6a24', '#f0a820', '#e8d832', '#6fbf3a', '#2fa88a', '#2f86d0', '#5a52c0')
    for s in sides():
        beam((-.24, s*.075, .02), (.24, s*.045, .02), .025, .03, 'pine')
    for i, c in enumerate(C):
        x = -.21+i*.06
        l = .2-.011*i
        box(.045, l, .012, (x, 0, .037), 'gloss'+c, b=.003)
        for s in sides():
            ball(.005, (x, s*l*.36, .049), 'steel', seg=8, rows=5)
    for s in sides():
        rod((s*.1-.12, -.18-s*.02, .014), (s*.1+.1, -.15+s*.03, .014), .004, 'pine')
        ball(.014, (s*.1+.1, -.15+s*.03, .014), 'gloss#d8322a' if s < 0 else 'gloss#2f86d0')


@asset('play', 'jukebox-diner', MUS+' life-sim', 'music retro neon')
def _():
    w = np.vstack([[(-.42, 0), (.42, 0), (.42, .95)], arc(.42, 0, 180, 18, 0, 1.0), [(-.42, .95)]])
    extr(w, .5, (0, 0, .06), m='mahogany', b=.02)
    box(.88, .54, .08, m='black')
    for r, c in ((.375, '#ff8a2a'), (.33, '#ffe04a'), (.285, '#ff3a6a')):
        P = [(-r, -.262, .28)]+[(r*math.cos(a), -.262, 1.06+r*math.sin(a)) for a in np.linspace(math.pi, 0, 18)]+[(r, -.262, .28)]
        tube(P, .018, f'glow{c}*1.3', 8, 0)
    extr(np.vstack([[(-.25, 0), (.25, 0)], arc(.25, 0, 180, 14, 0, .12)]), .03, (0, -.25, .94), 'gloss#22303a')
    for i in range(6):
        with at(-.15+i*.06, -.268, 1.06):
            cyl(.055, .003, m='gloss#121214', axis='x', seg=24)
    box(.5, .06, .16, (0, -.265, .74), 'chrome', b=.02)
    for i in range(10):
        box(.036, .02, .04, (-.2+i*.0445, -.3, .8), 'white' if i % 3 else 'paint#c8302a', b=.005)
    for i in range(7):
        box(.03, .02, .38, (-.195+i*.065, -.255, .28), 'chrome')
    box(.46, .012, .37, (0, -.252, .285), 'cloth#7a2f24', b=0)
