"""Batch 3: kitchen appliances, musical instruments, armour, shops and birds."""
from families import *  # noqa: F401,F403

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


# ---- armour
ARM = RPG+' soulslike turn-based-jrpg'


def stand(h=1.0, r=.03):
    cyl(.16, .03, m='walnut', seg=24)
    cyl(r, h, (0, 0, .03), 'walnut', seg=12)


@asset('fantasy', 'great-helm-crusader', ARM, 'armour helmet knight head')
def _():
    lathe([(.11, 0), (.125, .01), (.12, .12), (.122, .2), (.105, .29), (.05, .31), (0, .312)], m='steel', seg=32, soft=35)
    lathe([(.1, .004), (.11, 0)], m='black', seg=32)
    for s in sides():
        with at(rot=(0, 0, s*24)):
            box(.075, .02, .012, (0, -.115, .185), 'black', b=.002)
    box(.018, .02, .25, (0, -.121, .02), 'brass', b=.004)
    for i in range(9):
        with at(rot=(0, 0, -64+i*16)):
            box(.05, .012, .018, (0, -.121, .205), 'brass', b=.003) if abs(i-4) > .5 else None
    for s in sides():
        for i in range(3):
            for j in range(4):
                with at(rot=(0, 0, s*(22+i*10))):
                    cyl(.0045, .006, (0, -.1225, .05+j*.026), 'black', axis='y', seg=8)
    for i in ring(16, .124):
        ball(.004, (0, 0, .025), 'brass', seg=6, rows=5)


@asset('fantasy', 'viking-helmet-horned', ARM, 'armour helmet norse head')
def _():
    ball(.125, (0, 0, .06), 'iron', s=(1, 1.12, 1.1), seg=30, rows=14, lo=0)
    with at(0, 0, .06, s=(1, 1.12, 1)):
        torus(.126, .011, m='bronze', seg=32, seg2=8)
    for a in (0, 90):
        q = [(.129*math.cos(t), 0, .06+.14*math.sin(t)) for t in np.linspace(0, math.pi, 16)]
        with at(rot=(0, 0, a), s=(1.12, 1, 1) if a else 1):
            tube(q, .008, 'bronze', 8, 0, flat=1.5)
    extr([(-.013, .07), (.013, .07), (.018, -.02), (0, -.035), (-.018, -.02)], .008, (0, -.143, 0), 'bronze')
    for s in sides():
        cyl(.034, .025, (s*.125, 0, .1), 'bronze', axis='x', seg=18)
        tube([(s*.13, 0, .1), (s*.2, 0, .115), (s*.245, 0, .18), (s*.235, 0, .27)], [.029, .026, .017, .002], 'bone', 14)
    for i in ring(12, .135):
        ball(.006, (0, 0, .062), 'iron', seg=8, rows=5)


@asset('fantasy', 'breastplate-steel', ARM, 'armour chest knight')
def _():
    stand(.8)
    def f(u, v):
        a = (u-.5)*math.pi*1.02
        z = .55+.5*v
        r = np.interp(v, [0, .2, .55, .85, 1], [.17, .155, .2, .185, .13])
        k = 1+.12*math.exp(-(a/.16)**2)*math.sin(math.pi*min(1, v*.9+.1))
        return r*1.08*math.sin(a), -r*.78*math.cos(a)*k, z+.03*abs(math.sin(a))*(v-.3)
    sheet(f, 28, 16, 'steel', .008)
    sheet(lambda u, v: (-f(u, v)[0], -f(u, v)[1]*.8, f(u, v)[2]), 24, 12, 'steel', .008)
    for s in sides():
        for i in range(3):
            ball(.088-.006*i, (s*(.2+.022*i), 0, 1.0-.035*i), 'steel', s=(1, 1.05, .8), rot=(0, s*24, 0), seg=20, rows=12, lo=5)
        tube([(s*.09, -.13, 1.02), (s*.1, 0, 1.08), (s*.09, .11, 1.02)], .016, 'leather', 8, flat=.4)
        tube([f(.5+s*t, .96) for t in np.linspace(.02, .48, 8)], .007, 'brass', 6, 0)
    for i in range(5):
        with at(0, 0, .55-.045*i):
            q = [(.19*(1+.045*i)*math.sin(a), -.145*(1+.05*i)*math.cos(a), 0) for a in np.linspace(-1.55, 1.55, 16)]
            sheet(lambda u, v: (np.interp(u, np.linspace(0, 1, 16), [p[0] for p in q])*(1+.05*(1-v)), np.interp(u, np.linspace(0, 1, 16), [p[1] for p in q])*(1+.05*(1-v)), v*.055-.02), 16, 1, 'steel', .006)
    ball(.055, (0, 0, .87), 'walnut', s=(1, 1, .6))


@asset('fantasy', 'kite-shield-heraldic', ARM, 'armour shield knight')
def _():
    p = mirror2(spline([(0, 0), (.13, .25), (.24, .55), (.27, .8), (.19, .97), (0, 1.02)], 5))
    def f(o, y):
        extr(o, .02, (0, y, 0), 'paint#2a4a9a', b=.003)
    with at(0, 0, 0, (-8, 0, 0)):
        extr(p, .02, m='steel', b=.003)
        extr(inset(p, .022), .022, (0, -.004, 0), 'paint#2a4a9a', b=.002)
        extr([(-.045, .13), (.045, .13), (.045, .995), (-.045, .995)], .006, (0, -.0165, 0), 'paint#e8c84a', b=.001)
        extr([(-.237, .63), (.237, .63), (.246, .72), (-.246, .72)], .0075, (0, -.0165, 0), 'paint#e8c84a', b=.001)
        ball(.06, (0, -.012, .675), 'steel', s=(1, .6, 1), seg=24, rows=12)
        for i in range(0, len(p), 5):
            q = p[i]*.985+[0, .008]
            ball(.007, (q[0]*.975, -.011, q[1]), 'steel', seg=8, rows=5)
        for z in (.45, .75):
            tube([(-.1, .012, z), (0, .06, z), (.1, .012, z)], .012, 'leather', 7, flat=.35)


@asset('fantasy', 'gauntlets-plate', ARM, 'armour hands knight')
def _():
    for s in sides():
        with at(s*.1, 0, 0, (0, 0, s*8)):
            lathe([(.05, .12), (.075, 0), (.071, 0), (.046, .12), (.05, .12)], m='steel', seg=24)
            torus(.074, .004, (0, 0, .004), 'brass', seg=24, seg2=6)
            for i in range(3):
                torus(.05, .007, (0, 0, .125+i*.012), 'steel', seg=20, seg2=7)
            box(.09, .05, .085, (0, 0, .155), 'steel', b=.018)
            for i in range(4):
                x = (i-1.5)*.0225
                for j in range(3):
                    r = .0125-.0012*j
                    with at(x, -.004-.006*j*j, .245+j*.024-(.006 if i in (0, 3) else 0), (10*j+6, 0, 0)):
                        cyl(r, .027, m='steel', r2=r*.88, seg=10, b=.003)
                ball(.013, (x, -.02, .238), 'brass', seg=10, rows=7)
            tube([(-s*.045, -.01, .17), (-s*.068, -.03, .205), (-s*.065, -.04, .245)], [.016, .014, .009], 'steel', 10)


@asset('fantasy', 'boots-winged', ARM+' 3d-platformer', 'armour feet speed magic')
def _():
    for s in sides():
        with at(s*.09, 0, 0, (0, 0, s*7)):
            sdf([((0, .03, .3), (0, .035, .1), .052, .042, '#7a4a28'), ((0, .03, .07), (0, -.12, .045), .044, .034, '#7a4a28'), ((0, .035, .05), None, (.04, .05, .045), 0, '#7a4a28')], .02, 40, 'cloth')
            extr(spline([(-.04, .05), (-.036, -.06), (-.04, -.12), (0, -.165), (.04, -.12), (.036, -.06), (.04, .05), (0, .085)], 4, True), .016, m='ebony', plane='xy')
            torus(.056, .012, (0, .03, .34), 'leather#c9a46a', seg=22, seg2=8)
            for z in (.13, .22):
                torus(.05, .006, (0, .033, z), 'gold', seg=20, seg2=6)
            for i in range(5):
                leaf(.17-.022*i, .035, (s*.05, .03, .19-.02*i), 'paint#f4f1e8', (0, -48+13*i, 90-s*28), t=.003, droop=.15)


@asset('fantasy', 'crown-royal-jewelled', ARM+' grand-strategy 4x-strategy', 'king queen gold')
def _():
    lathe([(.085, 0), (.095, 0), (.096, .035), (.087, .035), (.085, 0)], m='gold', seg=40)
    torus(.0955, .004, (0, 0, .004), 'gold', seg=40, seg2=6)
    torus(.0965, .004, (0, 0, .032), 'gold', seg=40, seg2=6)
    for i in ring(8, .0935):
        with at(rot=(0, 0, 90)):
            if i % 2:
                extr([(-.02, 0), (.02, 0), (.006, .03), (.018, .045), (0, .062), (-.018, .045), (-.006, .03)], .005, (0, 0, .03), 'gold')
                ball(.006, (0, 0, .095), 'gem#f0f4ff')
            else:
                extr([(-.022, 0), (.022, 0), (0, .04)], .005, (0, 0, .03), 'gold')
                ball(.006, (0, 0, .073), 'gloss#f4efe4')
            ball(.009, (0, -.004, .018), pick('gem#c0243a', 'gem#2a58c8', 'gem#1f9a5a'), s=(1, .6, 1.2), seg=10, rows=7)
    ball(.082, (0, 0, .02), 'cloth#6a1f3a', s=(1, 1, .95), seg=24, rows=12, lo=5)
    for a in (0, 90):
        tube([(.092*math.cos(t), 0, .035+.085*math.sin(t)) for t in np.linspace(.2, math.pi-.2, 14)], .005, 'gold', 7, 0, rot=(0, 0, a+45/2))
    ball(.012, (0, 0, .13), 'gold')
    box(.006, .005, .03, (0, 0, .138), 'gold')
    box(.02, .005, .006, (0, 0, .152), 'gold')


@asset('fantasy', 'wizard-hat-starry', ARM+' virtual-pet', 'clothing magic head')
def _():
    lathe([(.0, .012), (.1, .012), (.22, .0), (.225, .004), (.11, .022), (.1, .05), (.075, .16), (.045, .27), (.02, .345)], m='cloth#33358a', seg=36, sm=2)
    tube([(0, 0, .3), (.01, 0, .36), (.045, 0, .4), (.09, 0, .39)], [.036, .024, .014, .003], 'cloth#33358a', 14)
    lathe([(.099, .02), (.109, .02), (.1, .058), (.094, .058)], m='leather#7a4a28', seg=32)
    box(.045, .008, .04, (0, -.107, .02), 'gold', (-8, 0, 0))
    for i in range(14):
        a, z = i*2.4, .08+.2*(i % 7)/7
        r = np.interp(z, [.05, .16, .27], [.1, .075, .045])*1.02
        with at(r*math.cos(a), r*math.sin(a), z, (0, 0, math.degrees(a)+90)):
            extr(star(5, .014, .006), .003, m='gold', rot=(-13, 0, 0), b=0)


@asset('fantasy', 'rogue-hood-cloak', ARM+' stealth-action', 'clothing assassin cape')
def _():
    stand(1.35)
    box(.36, .05, .04, (0, 0, 1.32), 'walnut')
    def f(u, v):
        a = (u-.5)*TAU*.93
        r = np.interp(v, [0, .35, .8, .93, 1], [.36, .3, .24, .13, .1])*(1+.09*(1-v)*math.cos(a*9))
        return r*math.sin(a)*1.05, r*math.cos(a)*.7, .1+1.32*v
    sheet(f, 72, 14, 'cloth#2f3f3a', .006)
    def g(u, v):
        a = (u-.5)*TAU*.74
        b = v*math.pi*.5
        r = .155*math.cos(b)**.6+.004
        return r*math.sin(a), r*math.cos(a)*1.1-.03*math.sin(b), 1.38+.27*math.sin(b)
    sheet(g, 30, 12, 'cloth#2f3f3a', .008)
    ball(.09, (0, .02, 1.5), 'walnut', s=(.85, .95, 1.2))
    cyl(.022, .012, (0, -.105, 1.37), 'silver', axis='y')
    ball(.012, (0, -.112, 1.37), 'gem#1f9a5a')


@asset('fantasy', 'quiver-arrows-full', ARM+' stealth-action', 'archer ammunition bow')
def _():
    with at(0, 0, 0, (0, 10, 0)):
        lathe([(0, 0), (.05, 0), (.055, .02), (.068, .5), (.074, .52), (.066, .52), (.05, .03), (0, .03)], m='cloth#6a4326', seg=22)
        for z in (.03, .27, .49):
            torus(.0545+.0275*z, .007, (0, 0, z), 'leather#3a2415', seg=22, seg2=6)
        tube([(.06, 0, .47), (.17, 0, .36), (.16, 0, .16), (.056, 0, .07)], .013, 'leather#3a2415', 8, flat=.3)
        for i in range(11):
            a, r = i*2.4, .045*math.sqrt((i+.5)/11)
            x, y = r*math.cos(a), r*math.sin(a)
            z = rand(.68, .76)
            rod((x*.7, y*.7, .3), (x*1.25, y*1.25, z), .0035, 'birch', seg=6)
            c = pick('paper#c8302a', 'paper#e8e2d0', 'paper#3a5a9a')
            for k in range(3):
                with at(x*1.2, y*1.2, z-.1, (0, 0, k*120+i*20)):
                    extr([(.003, 0), (.02, .02), (.02, .08), (.003, .09)], .0012, m=c, b=0)


# ---- shops
SH = 'tycoon city-builder life-sim open-world-crime-sandbox'
for name, words, kw in (
    ('cafe-corner-coffee', 'coffee restaurant', dict(wall='brick#8a5a44', sign='enamel#3a2a20', awn=('cloth#3f6f5a', 'cloth#efe6d2'), front='enamel#2f4a40')),
    ('bookshop-old-town', 'books store', dict(wall='brick#9a6a50', floors=2, sign='enamel#5a2430', awn=None, front='mahogany', w=5.5)),
    ('flower-shop-pastel', 'florist plants store', dict(wall='plaster#f3d9dc', sign='enamel#7aa88a', awn=('cloth#f0a8b8', 'cloth#fdf6ee'), front='white')),
    ('toy-store-bright', 'toys store', dict(wall='plaster#f0c84a', floors=2, sign='enamel#d83a3a', awn=('cloth#2f7fd0', 'cloth#f6e04a'), front='enamel#2f9a9a')),
    ('barber-shop-pole', 'hair salon', dict(wall='brick#b0a59a', sign='enamel#24365a', awn=('cloth#c42a30', 'cloth#f4f1ea'), front='enamel#24365a', w=4.6)),
    ('pharmacy-green-cross', 'chemist medical store', dict(wall='plaster#e8efe9', sign='enamel#1f8a5a', awn=None, front='white', floors=2)),
    ('butcher-shop', 'meat store', dict(wall='marble#e8e4da', sign='enamel#8a2424', awn=('cloth#8a2424', 'cloth#f4efe6'), front='enamel#e8e4da')),
    ('ice-cream-parlour', 'gelato dessert store', dict(wall='plaster#a8ddd6', sign='enamel#ee7fa0', awn=('cloth#ee9ab4', 'cloth#fbf4e8'), front='white', w=5)),
    ('arcade-neon', 'games amusement', dict(wall='plaster#2f2848', sign='plastic#181522', awn=None, front='black', trim='plastic#3f3860', w=7, floors=2, up=3)),
    ('grocery-minimart', 'supermarket convenience store', dict(wall='concrete#d2d0c6', sign='enamel#e07a24', awn=('cloth#3f9a4a', 'cloth#f4f1e4'), front='steel', w=8, d=6, stripes=12))):
    def mk(name=name, kw=kw):
        t = shop(**kw)
        w, d = kw.get('w', 6), kw.get('d', 5)
        y = -d/2-.16
        word = dict(zip(('cafe', 'book', 'flow', 'toy-', 'barb', 'phar', 'butc', 'ice-', 'arca', 'groc'), ('CAFE', 'BOOKS', 'FLOWERS', 'TOYS', 'BARBER', 'PHARMACY', 'BUTCHER', 'GELATO', 'ARCADE', 'GROCERY')))[name[:4]]
        if name != 'arcade-neon':
            text(word, .3, (0, y+.02, 3.05), 'gold' if word in ('BOOKS', 'CAFE', 'BARBER') else 'white')
        if name == 'cafe-corner-coffee':
            for x in (-1.9, -.3):
                cyl(.03, .7, (x, y-1.6, 0), 'blackiron'); cyl(.22, .03, (x, y-1.6, 0), 'blackiron'); cyl(.36, .03, (x, y-1.6, .7), 'marble', seg=24)
                for s in sides():
                    with at(x+s*.62, y-1.6, 0):
                        cyl(.18, .04, (0, 0, .43), 'oak', seg=18)
                        for i in ring(4, .13, 45):
                            rod((0, 0, .43), (.05, 0, 0), .012, 'blackiron')
            with at(0, 0, t):
                lathe([(0, 0), (.45, 0), (.62, .9), (.58, .9), (.42, .06), (0, .06)], (0, -d/2+.9, .2), 'ceramic', 28)
                cyl(.55, .03, (0, -d/2+.9, .95), 'liquid#5a3520', seg=28)
                torus(.25, .07, (.68, -d/2+.9, .65), 'ceramic', axis='y', seg=20)
        elif name == 'bookshop-old-town':
            for i in range(14):
                box(.1, .3, rand(.3, .45), (-w*.42+i*.2, y+.0, .82), 'leather'+pick('#8a2f2a', '#2f5a4a', '#c8a04a', '#2f4a7a'))
            with at(w*.42, y-.35, 2.4):
                box(.05, .5, .05, (0, .2, .5), 'blackiron'); box(.06, .62, .42, m='mahogany'); box(.07, .5, .3, (0, 0, .06), 'paper')
        elif name == 'flower-shop-pastel':
            for i in range(6):
                x = -w*.42+i*.62
                cup(.17, .3, .02, (x, y-.75, 0), 'steel', r2=.2)
                foliage([((x, y-.75, .48), 0)], .2, 34, .13, .06)
                for k in range(9):
                    ball(.05, (x+rand(-.18, .18), y-.75+rand(-.18, .1), rand(.48, .7)), 'leaf'+('#e84a6a', '#f4d03a', '#f8f4ee', '#b06ad0', '#f08a3a', '#e84a6a')[i], s=(1, 1, .7), seg=8, rows=5)
        elif name == 'toy-store-bright':
            with at(0, 0, t):
                for x, z, c in ((-.6, .2, '#d83a3a'), (.1, .2, '#2f7fd0'), (-.25, .8, '#3fa84a')):
                    box(.6, .6, .6, (x, -1.6, z), 'gloss'+c, b=.05)
                ball(.45, (1.1, -1.6, .65), 'gloss#f0a820', seg=24)
                torus(.45, .03, (1.1, -1.6, .65), 'white', seg=28)
        elif name == 'barber-shop-pole':
            with at(-w*.46, y-.15, 1.2):
                cyl(.1, .08, m='chrome'); cyl(.1, .08, (0, 0, .98), 'chrome'); ball(.09, (0, 0, 1.12), 'gloss#f4f1ea')
                cyl(.075, .9, (0, 0, .08), 'gloss#f4f1ea')
                for k, c in enumerate(('#c42a30', '#24509a')):
                    tube([(.07*math.cos(a+k*math.pi), .07*math.sin(a+k*math.pi), .1+.86*a/12) for a in np.linspace(0, 12, 40)], .018, 'gloss'+c, 6, 0)
        elif name == 'pharmacy-green-cross':
            for q in ((.22, .7), (.7, .22)):
                box(q[0], .14, q[1], (w*.36, y-.0, 4.6-q[1]/2), 'glow#2fe07a*1.2' if q[0] < .5 else 'glow#2fe07b*1.2', b=.01) if q[0] < .5 else [box(.24, .14, .22, (w*.36+s*.23, y, 4.49), 'glow#2fe07a*1.2', b=.01) for s in sides()]
        elif name == 'butcher-shop':
            with at(0, 0, t):
                sdf([((-.6, 0, .8), (.45, 0, .85), .42, .36, '#e89a94'), ((.6, 0, 1.0), None, (.3, .26, .28), 0, '#e89a94'), ((.8, 0, .93), (.98, 0, .92), .13, .12, '#d87f7a')]+[((x, y_*.2, .5), (x, y_*.2, .1), .11, .08, '#e89a94') for x in (-.7, .35) for y_ in sides()], .06, 44, 'gloss', at_=(0, -1.8, .15))
        elif name == 'ice-cream-parlour':
            with at(0, -1.7, t):
                lathe([(0, 0), (.08, 0), (.5, 1.2), (0, 1.2)], (0, 0, .15), 'food#d8a45a', 24)
                blob(.55, (0, 0, 1.55), 'gloss#f6a8bc', (1, 1, .9), n=.06, freq=3)
                blob(.42, (0, 0, 2.15), 'gloss#fbf1d8', (1, 1, .9), n=.06, freq=3)
                ball(.12, (0, 0, 2.58), 'gloss#c8222a')
        elif name == 'arcade-neon':
            text(word, .32, (0, y+.02, 3.04), 'glow#ff4ac0*1.4')
            for z, c in ((3.75, '#3fe0ff'), (6.3, '#ff4ac0')):
                tube([(-w/2-.1, d/2, z), (-w/2-.1, y+.1, z), (w/2+.1, y+.1, z), (w/2+.1, d/2, z)], .04, f'glow{c}*1.4', 7, 0)
            with at(0, y+.02, 7.1):
                box(1.6, .2, .9, m='gloss#2fe08a', b=.05)
                for q in ((-.45, .5), (.45, .5)):
                    box(.22, .24, .22, (q[0], 0, q[1]), 'black')
                for k in range(4):
                    box(.22, .2, .3, (-.6+k*.4, 0, -.28), 'gloss#2fe08a')
                for s in sides():
                    box(.2, .2, .3, (s*.45, 0, .88), 'gloss#2fe08a')
        elif name == 'grocery-minimart':
            for i in range(5):
                x = -w*.43+i*.95
                box(.85, .55, .5, (x, y-.65, 0), 'pine')
                for k in range(12):
                    ball(.09, (x-.3+(k % 4)*.2, y-.82+(k//4)*.17, .52+rand(0, .05)), 'gloss'+('#d8322a', '#f0942a', '#6fae3a', '#f0d03a', '#8a3a7a')[i], seg=10, rows=7)
            box(1.6, 1.2, .9, (1.6, .8, t), 'gunmetal'); cyl(.4, .1, (1.6, .8, t+.9), 'black')
    asset('buildings', name, SH, 'shop storefront '+words)(mk)


# ---- birds
BD = 'open-world-adventure virtual-pet walking-sim'
for name, words, gen, kw in (
    ('rooster-farmyard', 'chicken farm', BD+' farming-sim', dict(L=.36, H=.3, body=.095, neck=(.05, .16), head=.042, beak=(.045, .014), coat='#b5532a', belly='#8a3a20', cap='#d8a03a', wing='#7a3420', tail=(.2, .1, 1.0), leg=(.1, .009), neck_r=.62, fan=6, spread=5, wing_m='cloth')),
    ('mallard-duck', 'water farm pond', BD+' farming-sim', dict(L=.4, H=.17, body=.09, neck=(.05, .13), head=.045, beak=(.06, .02), coat='#a59c8c', belly='#d8d2c6', cap='#1f6a45', wing='#6a5f52', tail=(.12, .08, .5), leg=(.1, .008), tilt=8, web=True, bm='gloss#d8b02a')),
    ('emperor-penguin', 'antarctic snow ice', BD+' endless-runner', dict(L=.75, H=.46, body=.2, neck=(.05, .22), head=.095, beak=(.12, .02), coat='#23272e', belly='#f6f1e2', cap='#1b1e24', wing='#23272e', tail=(.12, .08, -.1), leg=(.05, .018), lm='skin#3a3436', tilt=84, web=True, eye=.014, bm='gloss#3a3038', neck_r=.75, fan=3, wing_l=.62)),
    ('flamingo-pink', 'tropical lagoon', BD, dict(L=.42, H=.82, body=.12, neck=(.1, .02), head=.02, beak=(.02, .01), coat='#f08a9a', wing='#e8607a', tail=(.14, .1, 0), leg=(.1, .01), lm='skin#e88a8a', tilt=12, web=True, eye=0)),
    ('toucan-tropical', 'jungle rainforest', BD, dict(L=.36, H=.2, body=.08, neck=(.03, .09), head=.05, beak=(.03, .02), coat='#1d1f24', belly='#f4e8b0', wing='#1d1f24', tail=(.18, .06, -.1), leg=(.08, .008), lm='skin#4f7fa8', tilt=40, eye=.01)),
    ('bald-eagle-perched', 'raptor mountain', BD+' flight', dict(L=.6, H=.42, body=.13, neck=(.05, .16), head=.062, beak=(.07, .024), coat='#4a3324', cap='#f4f1ea', wing='#3a271b', tail=(.24, .12, -.1), leg=(.1, .018), tilt=52, hook=True, eye=.011, wing_l=1.05)),
    ('raven-black', 'crow gothic horror', BD+' survival-horror', dict(L=.42, H=.24, body=.085, neck=(.08, .08), head=.055, beak=(.1, .026), coat='#23242e', tail=(.2, .07, -.05), leg=(.1, .008), lm='skin#26262a', bm='gloss#1c1c20', tilt=28, eye=.008)),
    ('parrot-scarlet-macaw', 'jungle pirate tropical', BD, dict(L=.42, H=.34, body=.085, neck=(.03, .1), head=.055, beak=(.055, .024), coat='#d0261f', wing='#2458b8', tail=(.42, .06, -.55), leg=(.06, .01), lm='skin#5a5650', bm='gloss#ece4d0', tilt=62, hook=True, eye=.009, fan=5)),
    ('swan-white', 'lake water', BD, dict(L=.8, H=.2, body=.17, neck=(.1, .05), head=.03, beak=(.02, .01), coat='#f6f5f0', wing='#ffffff', tail=(.2, .14, .5), leg=(0, 0), tilt=6, eye=0)),
    ('peacock-displaying', 'garden royal', BD, dict(L=.5, H=.38, body=.11, neck=(.08, .26), head=.038, beak=(.04, .01), coat='#1f58b0', belly='#17407f', wing='#8a7a5a', tail=(.16, .1, 0), leg=(.1, .01), lm='skin#8a8078', tilt=26, neck_r=.42))):
    def animal(name=name, kw=kw):
        n, e = bird(**kw)
        if name == 'rooster-farmyard':
            for i in range(5):
                ball(.02, (0, n[1]-.03+i*.017, n[2]+.045+.012*math.sin(i*.8)), 'skin#d0201f', s=(.3, .8, 1.2), seg=8, rows=6)
            for s in sides():
                ball(.018, (s*.012, n[1]-.045, n[2]-.05), 'skin#d0201f', s=(.4, .7, 1.4), seg=8, rows=6)
            for i in range(7):
                q = (i-3)*.016
                tube([(q*.4, .13, .3), (q, .24, .46-abs(i-3)*.01), (q*1.6, .34, .42-.02*abs(i-3)), (q*2, .37, .3)], [.012, .02, .016, .003], 'cloth'+pick('#1f4a3f', '#23405a', '#2a2f3a'), 6, flat=.3)
        elif name == 'mallard-duck':
            torus(.036, .007, (0, n[1]+.022, n[2]-.055), 'fur#f4f1ea', rot=(20, 0, 0), seg=18, seg2=7)
        elif name == 'emperor-penguin':
            sdf([((0, -.062, .43), None, (.165, .17, .3), 0, '#f6f1e2')], .01, 30, 'fur')
            for s in sides():
                ball(.034, (s*.068, n[1]+.0, n[2]-.03), 'fur#f0b43a', s=(.5, .9, 1.4), seg=12, rows=8)
        elif name == 'flamingo-pink':
            q = [(0, -.13, .86), (0, -.26, .9), (0, -.27, 1.06), (0, -.15, 1.18), (0, -.17, 1.33), (0, -.27, 1.36)]
            tube(q, [.045, .034, .027, .024, .024, .03], 'fur#f08a9a', 12, 6)
            ball(.043, (0, -.28, 1.355), 'fur#f08a9a', s=(.8, 1.2, .9))
            tube([(0, -.31, 1.35), (0, -.36, 1.335), (0, -.385, 1.28)], [.022, .019, .004], 'gloss#f4e4d8', 9)
            tube([(0, -.366, 1.325), (0, -.386, 1.278)], [.016, .003], 'black', 9, 0)
            for s in sides():
                ball(.007, (s*.033, -.3, 1.365), 'gloss#f0d83a', seg=8, rows=6)
        elif name == 'toucan-tropical':
            b = n+[0, -.04, .0]
            tube([tuple(b), tuple(b+[0, -.07, .012]), tuple(b+[0, -.14, -.004]), tuple(b+[0, -.175, -.05])], [.032, .034, .025, .004], 'gloss#f0962a', 12, flat=1.45)
            tube([tuple(b+[0, -.13, .0]), tuple(b+[0, -.158, -.018]), tuple(b+[0, -.178, -.055])], [.0275, .02, .004], 'black', 12, 3, flat=1.45)
            for s in sides():
                ball(.019, (s*.034, n[1]-.02, n[2]+.012), 'skin#5fb0e0', s=(.5, 1, 1), seg=12, rows=8)
            rod((-.25, 0, .012), (.25, 0, .012), .02, 'bark')
        elif name == 'bald-eagle-perched':
            rod((-.4, 0, -.03), (.4, .02, -.03), .045, 'bark')
        elif name == 'parrot-scarlet-macaw':
            for s in sides():
                ball(.026, (s*.034, n[1]-.02, n[2]+.004), 'fur#f4ece0', s=(.6, 1, 1.1), seg=12, rows=8)
                for i in range(4):
                    leaf(.12, .035, (s*.083, -.0+.01*i, .4-i*.012), 'cloth#f0c42a', (0, 64, 90), t=.002)
            rod((-.2, 0, -.012), (.2, 0, -.012), .02, 'walnut')
        elif name == 'swan-white':
            q = [(0, -.22, .24), (0, -.4, .3), (0, -.42, .5), (0, -.3, .66), (0, -.33, .8), (0, -.43, .82)]
            tube(q, [.085, .055, .038, .032, .032, .036], 'fur#f6f5f0', 14, 6)
            ball(.046, (0, -.45, .815), 'fur#f6f5f0', s=(.85, 1.3, .9))
            rod((0, -.49, .81), (0, -.58, .78), .021, 'gloss#e8842a', .011)
            ball(.014, (0, -.505, .83), 'black')
            for s in sides():
                ball(.007, (s*.034, -.48, .825), 'black', seg=8, rows=6)
        elif name == 'peacock-displaying':
            for r, k in ((.95, 19), (.76, 15), (.57, 12), (.4, 8)):
                for i in range(k):
                    a = math.radians(-82+164*i/(k-1))
                    y = .2+.06*(1-r)
                    p = np.array([math.sin(a)*r, y, .34+math.cos(a)*r])
                    rod((math.sin(a)*.1, y-.02, .38), tuple(p), .004, 'leaf#6a8a3a', seg=4)
                    with at(*p, rot=(0, math.degrees(a), 0)):
                        ball(.062, (0, 0, 0), 'leaf#3f8a4a', s=(.75, .08, 1.15), seg=10, rows=7)
                        ball(.036, (0, -.004, .01), 'gloss#c8963a', s=(.8, .1, 1), seg=10, rows=6)
                        ball(.024, (0, -.006, .012), 'gloss#1f7fb8', s=(.8, .12, 1), seg=10, rows=6)
                        ball(.013, (0, -.0075, .014), 'gloss#1c2f6a', s=(.8, .14, 1), seg=8, rows=5)
            for i in range(5):
                q = (i-2)*.013
                rod((0, n[1], n[2]+.03), (q, n[1]+.01, n[2]+.09), .0015, 'leaf#2f6a9a', seg=4)
                ball(.007, (q, n[1]+.01, n[2]+.092), 'gloss#1f7fb8', seg=6, rows=5)
    asset('creatures', name, gen, 'bird '+words)(animal)
