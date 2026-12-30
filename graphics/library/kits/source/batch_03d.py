"""Batch 3: kitchen appliances and musical instruments."""
from batch_03_parts import *  # noqa: F401,F403

KIT = FOOD+' life-sim'


# ---- appliances
def shell(w, d, h, at_=(0, 0, 0), m='gloss', r=.03, R=.08, top=None, n=5):
    """Pressed metal or enamel body with generous corners."""
    return rbox(w, d, h, at_, m, r, R, n, top=top)


def pull(x, y, z, L, m='chrome', r=.011, out=.045, up=True):
    """Bowed bar handle standing off a door that faces -Y."""
    q = [(0, 0), (.06, out*.8), (.5, out), (.94, out*.8), (1, 0)]
    P = [(x, y-o, z+L*t) if up else (x+L*(t-.5), y-o, z) for t, o in q]
    tube(P, [r*.8, r, r*1.15, r, r*.8], m, 12, 6)
    for t in (0, 1):
        p = (x, y+.002, z+L*t) if up else (x+L*(t-.5), y+.002, z)
        lathe([(r*2, 0), (r*2, .003), (r*1.4, .008), (0, .008)], p, m, 18, (90, 0, 0))


def knob(at_, r=.018, h=.02, m='black', rot=(90, 0, 0), mark='white'):
    """Ribbed control knob whose axis points to -Y."""
    with at(*at_, rot=rot):
        lathe([(r*1.25, 0), (r*1.25, h*.12), (r*1.05, h*.2), (0, h*.2)], m='chrome', seg=22)
        lathe([(r, h*.15), (r, h*.8), (r*.88, h), (0, h)], m=m, seg=36, flute=(12, .035))
        box(r*.12, r*.8, h*.08, (0, r*.5, h), mark, b=0)


@asset('home', 'fridge-retro-mint', KIT, 'kitchen appliance refrigerator')
def _():
    c = 'gloss#8fcdb8'
    for x in sides():
        for y in sides():
            lathe([(0, 0), (.035, 0), (.035, .008), (.018, .02), (.022, .07), (0, .07)], (x*.27, y*.22, 0), 'chrome', 18)
    shell(.7, .56, 1.62, (0, .05, .06), c, .05, .11, .13)
    box(.6, .02, .05, (0, -.23, .065), 'black', b=.006)
    for i in range(12):
        box(.012, .012, .036, (-.25+i*.0455, -.24, .072), 'chrome', b=.002)
    def front(w, z0, z1, top):
        """Crowned door: a plate that bulges at its middle."""
        o = rrect(w, z1-z0, .07 if top else .05, 6, 0, (z1-z0)/2)
        R = [np.c_[inset(o, i)[:, 0], np.full(len(o), y), inset(o, i)[:, 1]] for i, y in ((0, .0), (0, -.045), (.006, -.062), (.022, -.074), (.07, -.084), (.16, -.091))]
        loft(R, c, soft=50)
        tube(np.c_[inset(o, .012)[:, 0], np.full(len(o), .003), inset(o, .012)[:, 1]], .009, 'rubber#d8dcd6', 7, 0, True)
    with node('door', -.35, -.235, .125):
        with at(.35, 0, 0):
            front(.7, 0, 1.06, False)
            pull(.27, -.074, .5, .34, r=.012)
            for s in sides():
                box(.42, .006, .008, (-.03, -.0895, .12+s*.012), 'chrome', b=.002)
    with node('freezer_door', -.35, -.235, 1.2):
        with at(.35, 0, 0):
            front(.7, 0, .46, True)
            pull(.27, -.074, .1, .2, r=.012)
            # chrome script badge with wings
            with at(-.08, -.09, .27):
                text('ARCTIC', .042, (0, 0, 0), 'chrome', t=.008)
                tube([(-.15, 0, -.014), (0, -.003, -.02), (.15, 0, -.014)], [.002, .004, .002], 'chrome', 8)
                for s in sides():
                    tube([(s*.15, 0, .02), (s*.2, 0, .02)], [.004, .001], 'chrome', 8, 0)
    for z in (.2, 1.13, 1.6):
        cyl(.015, .07, (-.35, -.262, z), 'chrome', seg=16)
        dot(.016, (-.35, -.262, z+.072), 'chrome')
    with at(.08, -.329, .95):  # magnets, a note and a drawing
        box(.13, .002, .17, (0, 0, -.1), 'paper', (0, 3, 0), b=0)
        for k in range(5):
            box(.09-.02*(k % 2), .003, .004, (-.005, 0, .03-k*.022), 'plastic#3a5a9a', (0, 3, 0), b=0)
        dot(.013, (0, -.004, .062), 'gloss#d83a3a', (1, .5, 1), 2)
    with at(-.17, -.329, .8):
        box(.15, .002, .12, (0, 0, 0), 'white', (0, -5, 0), b=0)
        extr(circ(.018, 16, -.04, .09), .003, (0, 0, 0), 'paint#f0b030', b=0)
        extr([(-.03, .02), (.03, .02), (.03, .06), (0, .09), (-.03, .06)], .003, (.02, -.0005, 0), 'paint#d8503a', b=0)
        extr([(-.07, .005), (.07, .002), (.07, .02), (-.07, .022)], .0035, m='paint#5aa04a', b=0)
        dot(.011, (0, -.004, .115), 'gloss#3a7ad0', (1, .5, 1), 2)


@asset('home', 'microwave-oven', KIT, 'kitchen appliance')
def _():
    shell(.5, .35, .275, (0, .005, .014), 'steel', .01, .018, n=3)
    for x in sides():
        for y in sides():
            cyl(.016, .016, (x*.21, y*.13, 0), 'rubber', seg=14)
        for r in range(4):
            for k in range(9):
                box(.002, .016, .004, (x*.2505, -.08+k*.022, .19+r*.013), 'black', b=0)
    box(.5, .01, .275, (0, -.171, .014), 'plastic#17191c', b=.004)
    with node('door', -.245, -.18, .018):
        slab(rrect(.366, .266, .012, 4, .183, .133), .028, .006, (0, -.012, 0), 'gloss#17191c', n=2)
        extr(rrect(.29, .19, .014, 4, .165, .135), .003, (0, -.0262, 0), 'steel', holes=[rrect(.278, .178, .012, 4, .165, .135)], b=.001)
        box(.276, .002, .176, (.165, -.026, .047), 'gloss#26343a', b=0)
        for r in range(9):  # screen mesh
            for k in range(17):
                dot(.0042, (.043+k*.0152, -.0268, .06+r*.0188), 'black', (1, .15, 1), 0)
        box(.2, .003, .003, (.165, -.027, .1), 'glow#ffb860*.5', b=0)
        ball(.1, (.165, -.0225, .1), 'glow#c88a4a*.25', s=(1, .04, .18), seg=20, rows=8)
        pull(.337, -.026, .035, .19, 'chrome', .008, .03)
    X = .186
    box(.112, .014, .256, (X, -.182, .024), 'gloss#17191c', b=.004)
    box(.092, .003, .034, (X, -.1895, .234), 'screen#0f3a2c*.9', b=0)
    text('1245', .022, (X, -.192, .24), 'glow#6affb8*1.3', t=.001)
    for z in (.246, .255):
        dot(.0016, (X-.0005, -.1925, z), 'glow#6affb8*1.3')
    for i in range(12):
        x, z = X-.03+(i % 3)*.03, .118+(3-i//3)*.0215
        slab(rrect(.025, .0165, .003, 2), .004, .0012, (x, -.1905, z+.008), 'plastic#d8dcdf' if i < 9 or i == 10 else 'plastic#8a9298', n=1)
        text('123456789C0S'[i], .009, (x, -.1928, z+.0035), 'black', t=.0008, w=.0016)
    knob((X, -.189, .088), .018, .016, 'steel', mark='black')
    slab(rrect(.092, .026, .004, 2), .008, .002, (X, -.191, .046), 'chrome', n=2)
    text('OPEN', .009, (X, -.1955, .042), 'black', t=.0008, w=.0015)
    tube([(.2, .18, .07), (.2, .21, .05), (.16, .22, .01), (.02, .215, .005), (-.12, .23, .005)], .004, 'rubber', 7)


@asset('home', 'toaster-two-slice', KIT, 'kitchen appliance bread')
def _():
    def shellbody():
        R = []
        for z, w, d, r in ((.018, .272, .158, .045), (.022, .28, .166, .05), (.1, .286, .172, .055), (.155, .28, .162, .055), (.178, .27, .148, .053), (.19, .252, .128, .048), (.195, .225, .1, .04)):
            R.append(np.c_[rrect(w, d, r, 8), np.full(32, z)])
        loft(R, 'chrome', soft=70)
    carve(shellbody, *[lambda y=y: box(.2, .029, .2, (0, y*.034, .05), 'black', b=0) for y in sides()], m='chrome')
    for y in sides():
        box(.198, .0285, .004, (0, y*.034, .052), 'black', b=0)
        extr(rrect(.212, .04, .012, 4), .004, (0, y*.034, .1935), 'black', 'xy', holes=[rrect(.2, .029, .004, 4)], b=.001)
        for s in sides():
            for k in range(7):  # guide wires and glowing elements
                rod((-.09+k*.03, y*.034+s*.0118, .06), (-.09+k*.03, y*.034+s*.0118, .188), .0009, 'steel', seg=5)
            for k in range(3):
                box(.19, .001, .0016, (0, y*.034+s*.0135, .09+k*.03), 'glow#ff6a2a*1.1', b=0)
        # bread: domed crust round a pitted crumb
        o = rounded([(-.056, 0), (.056, 0), (.056, .07), (.066, .085), (.06, .112), (.03, .122), (-.03, .122), (-.06, .112), (-.066, .085), (-.056, .07)], .018, 3, True)
        with at(0, y*.034, .095, (0, y*2, 0)):
            slab(o, .017, .004, m='food#b8733a', n=2)
            for s in sides():
                slab(inset(o, .006), .0025, .001, (0, s*.0083, 0), 'food#e2b673', n=1)
                for _ in range(16):
                    dot(rand(.0014, .0032), (rand(-.044, .044), s*.0092, rand(.012, .105)), 'food#c08a4c', (1, .25, 1), 0)
    rbox(.29, .172, .024, (0, 0, .004), 'black', .008, .055, 4)
    for x in sides():
        for y in sides():
            cyl(.012, .006, (x*.11, y*.055, 0), 'rubber', seg=12)
    box(.002, .012, .1, (.1432, .02, .06), 'black', b=0)
    with node('lever', .145, .02, .135):
        rbox(.022, .042, .014, (.011, 0, 0), 'black', .005, .007)
        box(.008, .036, .003, (.0195, 0, .012), 'chrome', b=.001)
    knob((.141, -.03, .07), .018, .016, 'black', (0, 90, 0))
    for k in range(3):
        slab(rrect(.011, .011, .003), .006, .002, (.143, .06, .062+k*.018), 'steel', 'yz', n=1)
    dot(.0028, (.1455, .06, .118), 'glow#ff4030*1.4')
    tube([(-.13, .04, .012), (-.18, .06, .004), (-.2, .0, .004), (-.17, -.06, .004)], .0035, 'rubber', 7)
    for i in range(12):
        dot(rand(.0014, .003), (rand(-.17, .17), -.1-rand(0, .03), .001), 'food#c08a4c', sub=0)


@asset('home', 'blender-smoothie', KIT, 'kitchen appliance drink')
def _():
    c = 'gloss#c8322a'
    lathe(rounded([(0, .004), (.088, .004), (.093, .012), (.09, .035), (.076, .1), (.066, .124), (.058, .13), (0, .13)], .008, 3), m=c, seg=32)
    lathe([(.094, .006), (.097, .01), (.0965, .018), (.092, .022)], m='chrome', seg=32)
    for i in ring(4, .07, 45):
        cyl(.012, .006, m='rubber', seg=12)
    lathe(rounded([(.06, .126), (.063, .13), (.063, .146), (.058, .15), (0, .15)], .002, 1), m='chrome', seg=30)
    with at(0, -.085, .062, (-12, 0, 0)):
        knob((0, 0, 0), .021, .018, 'chrome', mark='black')
        for k in range(7):
            a = math.radians(210-k*40)
            dot(.0018, (.032*math.cos(a), -.001+.004*abs(math.cos(a)), .032*math.sin(a)), 'white')
    for s in sides():
        slab(rrect(.016, .01, .003), .006, .002, (s*.042, -.079, .036), 'chrome', rot=(-12, 0, s*28), n=1)
    # ribbed jar with a pouring lip, handle and graduations
    r = lambda z: float(np.interp(z, [.15, .2, .345], [.05, .06, .076]))
    a = np.arange(48)*TAU/48
    R = []
    for z, k in ((.152, 1), (.17, 1), (.2, 1), (.26, 1), (.32, 1), (.345, 1.01), (.35, 1.03), (.35, .97), (.33, .945), (.26, .94), (.2, .935), (.172, .92)):
        q = r(z)*k*(1-.035*np.maximum(0, np.cos(4*a+math.pi/4*4))**4*(z < .33))
        q = q+.016*np.exp(-((np.angle(np.exp(1j*(a+math.pi/2))))/.16)**2)*step(np.array([z]), .3, .35)
        R.append(np.c_[q*np.cos(a), q*np.sin(a), np.full(48, z)])
    loft(R, 'glass', soft=60, caps=True)
    tube([(.066, 0, .325), (.1, 0, .33), (.125, 0, .305), (.122, 0, .235), (.098, 0, .195), (.06, 0, .205)], .0085, 'glass', 12, flat=1.35)
    lathe(spline([(0, .166), (.046, .166), (.055, .2), (.065, .27), (.0675, .292)], 3).tolist()+[(.062, .289), (.035, .284), (0, .281)], m='liquid#e0567c', seg=30)
    for i in range(18):
        q = rand(0, TAU)
        k = rand(.02, .062)
        dot(rand(.003, .007), (k*math.cos(q), k*math.sin(q), .288), 'liquid#f4a8bc', (1, 1, .6))
    for i in ring(4, 0, 30):  # blades
        tube([(0, 0, .176), (.018, 0, .178), (.032, 0, .19 if i % 2 else .168)], [.004, .004, .0008], 'steel', 8, 3, flat=.3)
    for k in range(6):
        z = .19+k*.022
        box(.018 if k % 2 else .011, .0008, .0016, (0, -r(z)-.0008, z), 'white', (0, 0, 0), b=0)
    lathe(rounded([(0, .34), (.069, .34), (.071, .352), (.082, .354), (.083, .366), (.076, .372), (.036, .374), (0, .374)], .003, 2), m='black', seg=32)
    lathe(rounded([(0, .37), (.03, .37), (.031, .384), (.036, .387), (.036, .394), (.03, .398), (0, .398)], .002, 2), m='glass#d8d8d8', seg=24)
    for i, (x, y) in enumerate(((-.15, -.06), (-.12, -.11), (.13, -.12))):  # strawberries
        with at(x, y, .018, (82, 0, i*70)):
            p = lathe(spline([(0, -.024), (.008, -.02), (.0165, -.002), (.0155, .01), (.006, .016), (0, .016)], 4), m='gloss#d02a2a', seg=22)
            for k in range(26):
                t, a_ = -.018+.029*k/26, k*2.4
                q = float(np.interp(t, [-.024, -.02, -.002, .01, .016], [0, .008, .0165, .0155, .006]))
                dot(.0011, (q*math.cos(a_), q*math.sin(a_), t), 'food#f0d070', sub=0)
            for k in range(6):
                leaf(.014, .006, (0, 0, .0155), 'leaf#4f8a3a', (0, 14, k*60), t=.0005, n=4)
            rod((0, 0, .015), (.002, 0, .025), .0013, 'leaf#6a9a4a', seg=6)


@asset('home', 'stand-mixer-cream', KIT, 'kitchen appliance baking')
def _():
    c = 'gloss#efe3c8'
    o = rounded([(-.075, -.19), (.075, -.19), (.09, -.1), (.075, .06), (.095, .17), (-.095, .17), (-.075, .06), (-.09, -.1)], .05, 6, True)
    slab(o, .03, .012, (0, 0, .004), c, 'xy', n=4)
    for x in sides():
        for y in (-.14, .13):
            cyl(.014, .008, (x*.055, y, 0), 'rubber', seg=12)
    R = []  # pedestal swept from the base up into the neck
    for t in np.linspace(0, 1, 12):
        z = .028+.215*t
        y = .115-.02*math.sin(t*math.pi)+.012*t
        w = np.interp(t, [0, .15, .5, .85, 1], [.078, .056, .046, .05, .056])
        d = np.interp(t, [0, .15, .5, .85, 1], [.062, .046, .04, .052, .062])
        a = np.arange(28)*TAU/28
        e = .75
        R.append(np.c_[w*np.sign(np.cos(a))*np.abs(np.cos(a))**e, y+d*np.sign(np.sin(a))*np.abs(np.sin(a))**e, np.full(28, z)])
    loft(R, c, soft=70)
    turn([(0, 0), (.02, 0), (.022, .03), (.018, .05), (0, .052)], .004, (0, .03, .036), 'chrome', 18)
    lathe([(.052, .033), (.056, .036), (.056, .041), (0, .042)], (0, -.07, 0), 'steel', 28)
    with node('head', 0, .12, .24):
        q = body([(0, .02, .02, .02, .052), (.02, .043, .043, .04, .052), (.08, .058, .058, .05, .052), (.3, .064, .067, .056, .052), (.6, .063, .066, .058, .05), (.85, .056, .054, .054, .044), (.96, .036, .034, .036, .042), (1, .012, .012, .012, .042)], .37, 34, 36, 'gloss', lambda V: np.tile(lin('#efe3c8'), (len(V), 1)), at_=(0, -.09, 0))
        for t, r in ((.115, .0052), (.63, .003)):
            P = [q(t, a)+[0, -.09, 0] for a in np.arange(0, 360, 10)]
            tube(P, r, 'chrome', 9, 0, True)
        for s in sides():  # trim band and badge
            P = [q(t, -8)+[0, -.09, 0] for t in np.linspace(.14, .62, 14)]
            tube([(s*p[0]*1.002, p[1], p[2]) for p in P], .0036, 'chrome', 8, 0, flat=.5)
        with at(.0638, -.08, .052, (0, 0, 90)):
            text('BAKERY', .016, (0, -.0005, 0), 'chrome', t=.003)
        turn([(0, 0), (.021, 0), (.021, .006), (.017, .012), (.017, .02), (0, .022)], .002, (0, -.268, .052), 'chrome', 24, rot=(90, 0, 0))
        knob((0, -.288, .052), .011, .012, 'black')
        for k, s in enumerate(sides()):
            with at(s*.064, .0, .035, (0, 0, s*90)):
                knob((0, 0, 0), .012, .014, 'black' if k else 'chrome')
        lathe(rounded([(.034, .008), (.036, -.004), (.032, -.014), (.028, -.018), (0, -.018)], .002, 2), (0, -.19, 0), 'chrome', 28)
        cyl(.009, .03, (0, -.19, -.042), 'steel', seg=14)
        rod((-.014, -.19, -.034), (.014, -.19, -.034), .0025, 'steel', seg=8)
        with at(0, -.19, 0):  # balloon whisk
            lathe(rounded([(0, -.05), (.011, -.05), (.013, -.038), (.008, -.03), (0, -.03)], .002, 1), m='steel', seg=16)
            for i in ring(6):
                tube([(.004, 0, -.045), (.022, 0, -.07), (.036, 0, -.105), (.022, 0, -.138), (0, 0, -.146)], .0014, 'steel', 6, 5)
    # bowl: rolled rim, foot and riveted handle
    B = (0, -.07, .042)
    lathe(spline([(.045, .0), (.052, .008), (.082, .035), (.098, .075), (.102, .125)], 5).tolist()+[(.106, .128), (.106, .132), (.1, .133), (.0985, .125), (.094, .075), (.078, .038), (.048, .012), (0, .01)], B, 'steel', 36)
    for z in (.1, .104):
        torus(.1015, .0008, (0, -.07, .042+z), 'steel', seg=36, seg2=5)
    tube([(.099, -.07, .15), (.135, -.07, .152), (.142, -.07, .125), (.128, -.07, .098), (.09, -.07, .092)], .005, 'steel', 10, flat=1.6)
    def batter(u, v):
        a, r = u*TAU, .095*v
        return r*math.cos(a), -.07+r*math.sin(a), .117+.008*math.sin(a*2+r*150)*(1-v**6)+.006*math.exp(-((r-.04)/.012)**2)
    sheet(batter, 44, 16, 'food#f6eacb', .001)


@asset('home', 'coffee-machine-espresso', KIT+' tycoon', 'kitchen appliance cafe')
def _():
    c = 'gloss#b0302a'
    for x in sides():
        for y in sides():
            lathe(rounded([(0, 0), (.024, 0), (.024, .008), (.014, .014), (.014, .035), (0, .035)], .002, 1), (x*.25, y*.17, 0), 'chrome', 16)
    rbox(.6, .45, .055, (0, 0, .03), 'steel', .01, .02)
    rbox(.58, .2, .32, (0, .115, .08), c, .012, .03)
    box(.52, .01, .24, (0, .012, .1), 'steel', b=.004)
    for s in sides():  # curved side cheeks
        o = rounded([(-.225, .33), (-.235, .46), (-.2, .5), (.21, .5), (.225, .46), (.225, .04), (.05, .04), (.03, .3)], .035, 4, True)
        slab(o, .018, .006, (s*.303, 0, 0), c, 'yz', n=2)
        tube(np.c_[np.full(len(o), s*.313), inset(o, .012)[:, 0], inset(o, .012)[:, 1]], .0022, 'chrome', 6, 0, True)
    rbox(.59, .43, .115, (0, 0, .365), 'steel', .014, .03)
    # drip tray
    extr(rrect(.54, .23, .01, 3, 0, -.105), .016, (0, 0, .076), 'black', 'xy', b=.003)
    for i in range(24):
        box(.0035, .215, .006, (-.253+i*.022, -.105, .09), 'steel', b=.001)
    for y in (-.21, 0):
        box(.53, .006, .007, (0, y, .0895), 'steel', b=.002)
    text('MILANO', .034, (0, -.226, .042), 'gold', t=.004)
    for x in (-.14, .14):  # group heads with portafilters
        lathe(rounded([(0, 0), (.036, 0), (.045, .012), (.045, .03), (.034, .042), (.034, .07), (0, .07)], .004, 2), (x, -.1, .3), 'chrome', 28)
        lathe(rounded([(.026, -.03), (.038, -.022), (.041, .0), (.041, .012), (0, .012)], .003, 2), (x, -.1, .292), 'steel', 26)
        tube([(x, -.135, .297), (x, -.17, .296), (x, -.19, .293)], [.007, .006, .006], 'chrome', 10, 3)
        lathe(spline([(.007, 0), (.01, .02), (.0125, .05), (.0115, .08), (.014, .1), (.008, .11), (0, .112)], 3), (x, -.185, .294), 'walnut', 18, (96, 0, 0))
        for s in sides():
            tube([(x, -.1, .268), (x+s*.008, -.1, .262), (x+s*.014, -.1, .245)], .005, 'chrome', 9, 3)
            tube([(x+s*.014, -.1, .246), (x+s*.014, -.1, .15)], [.0016, .0011], 'liquid#3f2415', 6, 0)
        lathe(rounded([(0, .003), (.02, .003), (.052, .007), (.055, .01), (.052, .0105), (.02, .007), (0, .007)], .002, 1), (x, -.1, .094), 'ceramic', 28)
        lathe(rounded([(0, .004), (.017, .004), (.019, .008), (.033, .03), (.0355, .052), (.0335, .052), (.03, .03), (.016, .011), (0, .011)], .003, 2), (x, -.1, .097), 'ceramic', 28)
        tube([(x+.033, -.1, .14), (x+.05, -.1, .142), (x+.05, -.1, .122), (x+.03, -.1, .117)], .0036, 'ceramic', 9, 5)
        cyl(.0325, .002, (x, -.1, .138), 'liquid#5a3418', seg=24, b=0)
        torus(.026, .003, (x, -.1, .1395), 'food#c08a50', seg=22, seg2=6)
    for s in sides():  # steam wands with ball joints
        knob((s*.255, -.218, .425), .02, .024, 'black')
        dot(.012, (s*.26, -.19, .36), 'chrome', sub=2)
        tube([(s*.26, -.19, .36), (s*.275, -.235, .35), (s*.275, -.245, .28), (s*.262, -.235, .17)], .0055, 'chrome', 10, 6)
        lathe([(.0065, 0), (.0065, .014), (.004, .018), (0, .018)], (s*.2605, -.234, .174), 'steel', 12, (174, 0, 0))
        coil(.0085, .0024, 6, .04, (s*.275, -.245, .25), 'rubber', 12, 6)
    for x, t in ((-.07, 0), (.07, 60)):  # gauges
        turn([(0, 0), (.033, 0), (.035, .012), (.03, .015), (0, .012)], .002, (x, -.214, .42), 'chrome', 26, rot=(90, 0, 0))
        cyl(.029, .002, (x, -.2275, .42), 'white', axis='y', seg=24, b=0)
        for k in range(9):
            a = math.radians(210-30*k)
            box(.0012, .001, .005, (x+.0245*math.cos(a), -.2288, .42+.0245*math.sin(a)), 'black', (0, 90-math.degrees(a), 0), c=True, b=0)
        box(.0016, .0012, .024, (x, -.2292, .42), 'glow#d83020', (0, -40+t, 0), c=True, b=0)
    for k in range(4):
        slab(rrect(.018, .014, .003), .005, .0015, (-.17+k*.022, -.2165, .43), 'steel', n=1)
        dot(.002, (-.17+k*.022, -.2175, .445), 'glow#ffb040*1.3' if k < 3 else 'glow#4cff8a*1.3')
    # cup rail and stacked cups on the warmer
    P = np.c_[rrect(.55, .38, .03, 4), np.full(16, .525)]
    tube(P, .0045, 'chrome', 9, 0, True)
    for x in sides():
        for y in sides():
            for t in (.1, .26):
                rod((x*t, y*.19, .478), (x*t, y*.19, .525), .0035, 'chrome', seg=8)
    for i in range(6):
        for j in range(2):
            for k in range(2 if (i+j) % 3 else 1):
                lathe(rounded([(.034, 0), (.036, .001), (.03, .025), (.018, .045), (.0165, .049), (0, .049)], .003, 1), (-.2+i*.08, -.05+j*.085, .4795+k*.017), 'ceramic', 20)


@asset('home', 'washing-machine-front', KIT+' job-simulator', 'laundry appliance')
def _():
    w = 'paint#e9ecee'
    for x in sides():
        for y in sides():
            cyl(.025, .025, (x*.24, y*.2, 0), 'rubber', seg=14)
    rbox(.6, .53, .83, (0, .01, .02), w, .012, .025, 4)
    box(.61, .56, .022, (0, 0, .842), 'white', b=.009)
    slab(rrect(.592, .11, .02, 4, 0, .785), .02, .006, (0, -.258, 0), 'paint#cdd3d8', n=2)
    extr(rrect(.55, .09, .012, 3, 0, .08), .012, (0, -.258, 0), w, b=.004)
    box(.004, .015, .03, (.2, -.262, .065), 'black', b=0)
    slab(rrect(.19, .075, .01, 3, -.18, .785), .012, .004, (0, -.267, 0), w, n=2)
    slab(rrect(.09, .02, .008, 3, -.18, .765), .01, .003, (0, -.272, 0), 'plastic#9aa4ab', n=1)
    knob((.005, -.268, .785), .029, .028, 'chrome', mark='black')
    for k in range(12):
        a = k*TAU/12
        dot(.0022, (.005+.041*math.cos(a), -.2685, .785+.041*math.sin(a)), 'glow#58c8ff*1.2' if k == 2 else 'black')
    slab(rrect(.13, .05, .006, 3, .155, .79), .006, .002, (0, -.268, 0), 'black', n=1)
    text('42', .026, (.125, -.272, .778), 'glow#8adcff*1.3', t=.0012)
    text('MIN', .011, (.172, -.272, .778), 'glow#8adcff*1.3', t=.0012, w=.002)
    for k in range(4):
        cyl(.0085, .006, (.105+k*.032, -.269, .749), 'steel', axis='y', seg=14)
    # drum behind the glass, with clothes and water
    lathe(rounded([(.15, 0), (.215, 0), (.217, .006), (.2, .02), (.152, .02), (.15, 0)], .004, 2), (0, -.256, .4), 'plastic#9aa4ab', 36, (90, 0, 0))
    with node('door', -.21, -.274, .4):
        with at(.21, 0, 0):
            lathe(rounded([(.143, 0), (.196, 0), (.203, .008), (.2, .026), (.188, .036), (.16, .032), (.147, .018), (.143, 0)], .005, 3), m='chrome', seg=40, rot=(90, 0, 0))
            lathe(rounded([(.141, .002), (.152, .002), (.152, .022), (.141, .016), (.141, .002)], .002, 1), m='rubber', seg=36, rot=(90, 0, 0))
            cyl(.142, .004, (0, -.002, 0), 'gloss#1c262c', axis='y', seg=36)
            for i, m in enumerate(('cloth#c8453a', 'cloth#e8e4da', 'cloth#3a6ab0', 'cloth#e0b040', 'cloth#5a9a6a')):  # tumbled laundry
                a = 3.5+i*.62
                blob(.05, (.082*math.cos(a), -.006, .082*math.sin(a)), m, (1.1, .16, .85), (0, i*50, 0), n=.28, freq=2.6, sub=3)
            for i in range(26):
                a, r = rand(3.3, 6.1), rand(.04, .13)
                dot(rand(.003, .008), (r*math.cos(a), -.014, r*math.sin(a)*.98), 'glass')
            ball(.142, (0, -.004, 0), 'glass', s=(1, .24, 1), seg=32, rows=14)
            with at(.172, -.034, 0):
                rbox(.03, .018, .1, (0, 0, -.05), 'plastic#9aa4ab', .005, .008)
                box(.012, .004, .06, (0, -.01, -.03), 'black', b=.001)
        for z in sides():
            rbox(.03, .02, .05, (.0, -.006, z*.05-.025), 'chrome', .004, .006)
    text('AQUA', .02, (-.18, -.274, .8), 'enamel#2f6f9a', t=.0015)
    box(.25, .003, .004, (0, -.2675, .705), 'chrome', b=0)


@asset('home', 'kitchen-sink-cabinet', KIT, 'cupboard faucet furniture')
def _():
    c = 'paint#5f7f86'
    box(1.16, .54, .1, (0, .03, 0), 'black', b=.004)
    box(1.2, .58, .72, (0, .01, .1), c, b=.005)
    for x in (-.592, 0, .592):
        box(.016, .02, .72, (x, -.288, .1), c, b=.003)
    for s in sides():  # shaker side panels
        for a in ((.05, .72, -.255, .1), (.05, .72, .275, .1)):
            box(.012, a[0], a[1], (s*.604, a[2], a[3]), c, b=.003)
        for z in (.1, .77):
            box(.012, .5, .05, (s*.604, .01, z), c, b=.003)
    def shaker(w, h, z0, hx, m='paint#6f929a'):
        """Framed door, x from 0 to w."""
        box(abs(w), .012, h, (w/2, -.006, z0), m, b=.002)
        f = .062
        for x in (f/2, abs(w)-f/2):
            box(f, .012, h, (math.copysign(x, w), -.018, z0), m, b=.0035)
        for z in (z0, z0+h-f):
            box(abs(w)-2*f+.002, .012, f, (w/2, -.018, z), m, b=.0035)
        pull(hx, -.024, z0+h*.72, .13, 'brass', .006, .032)
    with node('door_left', -.582, -.3, .115):
        shaker(.572, .535, 0, .54)
    with node('door_right', .582, -.3, .115):
        shaker(-.572, .535, 0, -.54)
    for s in sides():
        for z in (.18, .57):
            cyl(.007, .05, (s*.589, -.302, z), 'brass', seg=12)
        box(.572, .02, .135, (s*.296, -.31, .668), 'paint#6f929a', b=.004)
        pull(s*.296, -.32, .735, .13, 'brass', .006, .03, up=False)
    # worktop with a true undermount bowl
    extr(rrect(1.28, .67, .012, 3), .045, (0, 0, .82), 'marble', 'xy', holes=[rrect(.62, .4, .05, 5, 0, -.04)], b=.012)
    box(1.28, .022, .11, (0, .322, .865), 'marble', b=.005)
    R = [np.c_[rrect(w, d, r, 6)+[0, -.04], np.full(24, z)] for w, d, r, z in ((.66, .44, .06, .822), (.624, .404, .052, .82), (.616, .396, .05, .8), (.6, .38, .05, .69), (.57, .35, .06, .668), (.2, .14, .05, .66), (.04, .04, .018, .656))]
    loft(R[1:], 'steel', caps=False, soft=50)
    emit(S.parts[-1].local, S.parts.pop().F[:, ::-1], 'steel', soft=50)
    lathe(rounded([(0, 0), (.036, 0), (.042, .003), (.036, .006), (.026, .003), (0, .002)], .001, 1), (0, -.04, .659), 'chrome', 24)
    for k in range(6):
        a = k*TAU/6
        cyl(.004, .002, (.015*math.cos(a), -.04+.015*math.sin(a), .6615), 'black', seg=8, b=0)
    # gooseneck tap and cross-head levers
    lathe(rounded([(0, 0), (.03, 0), (.03, .008), (.018, .018), (.016, .05), (.019, .055), (.013, .065), (0, .065)], .003, 2), (0, .225, .865), 'chrome', 24)
    tube([(0, .225, .92), (0, .225, 1.1), (0, .205, 1.18), (0, .135, 1.215), (0, .065, 1.18), (0, .045, 1.12)], .0115, 'chrome', 14, 7)
    lathe(rounded([(.012, 0), (.0145, .004), (.0145, .022), (0, .024)], .002, 1), (0, .044, 1.1), 'chrome', 18)
    tube([(0, .044, 1.1), (0, .044, .9)], [.006, .0045], 'liquid#cfeaf2', 10, 0)
    for i in range(12):
        a, r = rand(0, TAU), rand(.02, .06)
        dot(rand(.003, .006), (r*math.cos(a), -.0+r*math.sin(a), .67+rand(0, .03)), 'liquid#d8f2f8')
    for s in sides():
        lathe(rounded([(0, 0), (.024, 0), (.024, .008), (.013, .016), (.012, .04), (.016, .046), (0, .05)], .002, 2), (s*.12, .235, .865), 'chrome', 22)
        for a in (0, 90):
            with at(s*.12, .235, .917, (0, 0, a+20)):
                tube([(-.032, 0, 0), (-.012, 0, .001), (.012, 0, .001), (.032, 0, 0)], [.0055, .0035, .0035, .0055], 'chrome', 10, 3)
        dot(.006, (s*.12, .235, .921), ('ceramic#c83a3a', 'ceramic#3a6ac8')[s > 0], (1, 1, .6), 2)
    # everyday things: soap, sponge, plates, cloth and a herb pot
    lathe(rounded([(0, 0), (.032, 0), (.033, .01), (.033, .1), (.014, .122), (.014, .135), (0, .135)], .008, 2), (.26, .24, .865), 'glass#c8e0b0', 22)
    lathe([(0, .004), (.029, .004), (.029, .08), (0, .08)], (.26, .24, .865), 'liquid#8fc04a', 20)
    tube([(.26, .24, .995), (.26, .24, 1.03), (.26, .205, 1.035), (.26, .19, 1.028)], [.006, .005, .005, .003], 'chrome', 9, 4)
    rbox(.09, .06, .028, (.38, .2, .865), 'food#f0d040', .006, .01, rot=(0, 0, 14))
    box(.09, .06, .007, (.38, .2, .893), 'cloth#3f9a5a', (0, 0, 14), b=.002)
    for i in range(4):
        lathe(rounded([(0, 0), (.05, 0), (.095, .014), (.097, .017), (.05, .006), (0, .006)], .003, 1), (-.45, -.06, .866+i*.0085), 'ceramic', 28)
    lathe(spline([(0, 0), (.032, 0), (.044, .06), (.048, .066), (.044, .069), (.036, .06), (0, .058)], 3), (-.48, .22, .865), 'terracotta', 22)
    foliage([((-.48, .22, .98), 0)], .055, 90, .035, .02)
    def cl(u, v):
        x = .36+(u-.5)*.18+.008*math.sin(v*9)
        if v < .35:
            return x, -.18-.16*v/.35, .869+.002*math.sin(u*20)
        q = (v-.35)/.65
        return x+.01*q*math.sin(u*9), -.347-.012*math.sin(u*14+1)*q-.004, .862-.2*q
    sheet(cl, 26, 22, 'cloth#e8e2d2', .003)


@asset('home', 'kettle-whistling', KIT, 'kitchen appliance tea')
def _():
    c = 'gloss#2f7f8a'
    lathe(spline([(.0, .003), (.082, .003), (.099, .008), (.107, .026), (.105, .05), (.092, .083), (.07, .112), (.052, .126), (.047, .131)], 5).tolist()+[(.047, .135), (0, .135)], m=c, seg=44)
    lathe(rounded([(.097, .0), (.103, .002), (.1045, .011), (.1, .014)], .001, 1), m='steel', seg=40)
    lathe(rounded([(.047, .13), (.0515, .132), (.0515, .137), (.047, .139), (0, .139)], .001, 1), m='chrome', seg=34)
    lathe(spline([(.046, .138), (.043, .143), (.03, .15), (.012, .1535), (0, .154)], 4), m=c, seg=34)
    lathe(rounded([(0, .152), (.007, .152), (.006, .158), (.013, .166), (.015, .174), (.01, .181), (0, .183)], .003, 3), m='black', seg=22)
    # spout with a hinged whistle
    tube([(0, -.075, .068), (0, -.108, .082), (0, -.131, .105), (0, -.143, .128)], [.03, .021, .0155, .0135], c, 20, 6)
    with at(0, -.1445, .1305, (26, 0, 0)):
        lathe(rounded([(.013, -.006), (.0155, -.004), (.0155, .004), (.013, .006)], .001, 1), m='chrome', seg=20)
        lathe(rounded([(0, .004), (.0145, .004), (.0145, .014), (.009, .02), (0, .021)], .002, 2), m='chrome', seg=20)
        cyl(.0035, .003, (0, 0, .02), 'black', seg=10)
        rod((0, .014, .008), (0, .03, .018), .0025, 'chrome', seg=8)
        slab(rrect(.016, .022, .005), .004, .0015, (0, .034, .012), 'black', 'xy', n=1)
    # stirrup handle and its brackets
    for s in sides():
        with at(0, s*.066, .114, (s*-32, 0, 0)):
            slab(rrect(.022, .028, .008), .006, .002, m='chrome', plane='xy', n=1)
            for q in sides():
                dot(.0025, (0, q*.009, .0065), 'steel')
    tube([(0, -.066, .117), (0, -.079, .16), (0, -.07, .21), (0, -.036, .238)], .0048, 'chrome', 11, 7)
    tube([(0, .066, .117), (0, .079, .16), (0, .07, .21), (0, .036, .238)], .0048, 'chrome', 11, 7)
    tube([(0, -.044, .2335), (0, -.022, .243), (0, 0, .246), (0, .022, .243), (0, .044, .2335)], [.0095, .013, .0135, .013, .0095], 'black', 18, 5)
    for i in range(5):
        y = -.024+.012*i
        torus(.0136, .0008, (0, y, .2435-.0045*(y/.024)**2+.0022), 'black', axis='y', seg=20, seg2=5)
    for i in range(5):  # a breath of steam
        a = i*1.3
        tube([(.004*math.cos(a), -.155, .152), (.012*math.sin(a+1), -.17, .185), (.01*math.cos(a+2), -.178, .215), (.018*math.sin(a), -.19, .25)], [.002, .006, .008, .001], 'glass#ffffff', 8, 5)


@asset('home', 'pots-pans-hanging-rack', KIT, 'kitchen cookware copper')
def _():
    b = 'blackiron'
    P = np.c_[rrect(1.24, .34, .06, 6), np.full(24, 1.0)]
    for z in (0, .035):
        tube(P+[0, 0, z], .0075, b, 9, 0, True)
    for i in range(18):
        s = i/18
        q = P[int(s*24)]
        rod(tuple(q), tuple(q+[0, 0, .035]), .005, b, seg=7)
    for k in range(7):
        rod((-.48+k*.16, -.17, 1.0), (-.48+k*.16, .17, 1.0), .0055, b, seg=8)
    for s in sides():
        a = np.linspace(0, 6.5, 24)
        for y in sides():
            tube([(s*(.665+.0*t)-s*(.03-.0036*t)*math.cos(t), y*.09+(.03-.0036*t)*math.sin(t), 1.017) for t in a], .0042, b, 7, 2)
        for y in sides():
            chain((s*.5, y*.17, 1.03), (s*.5, 0, 1.34), .042, .0045, b)
        torus(.022, .005, (s*.5, 0, 1.36), b, axis='y', seg=20, seg2=8)
        turn([(0, 1.395), (.04, 1.395), (.04, 1.4), (.028, 1.412), (0, 1.412)], .002, (s*.5, 0, 0), b, 22)
        rod((s*.5, 0, 1.378), (s*.5, 0, 1.4), .005, b, seg=8)
    def pan(x, y, r, h, c, l, hm, lid=False):
        tube([(x, y-.004, 1.012), (x, y+.013, 1.004), (x, y+.012, .97), (x, y-.012, .952), (x, y-.004, .94), (x, y+.008, .946)], .0038, 'steel', 9, 5)
        torus(.013, .0038, (x, y, .933), hm, axis='y', seg=20, seg2=8)
        w = np.array([(x, y, .922), (x, y+.004, .922-l*.35), (x, y+.004, .922-l*.75), (x, y+.012, .922-l)])
        tube(w, [.0075, .0105, .0085, .011], hm, 12, 5, flat=.5)
        cz = .922-l-r
        with at(x, y+h*.5, cz, (90, 0, 0)):
            lathe(rounded([(0, 0), (r*.88, 0), (r*.95, h*.18), (r, h*.95), (r*1.035, h), (r*1.03, h*1.02), (r*.985, h*.97), (r*.93, h*.2), (r*.86, .005), (0, .005)], h*.12, 3), m=c, seg=36)
            for k in (.35, .6):
                torus(r*k, .0008, (0, 0, .0055), c, seg=30, seg2=5)
            for q in (-1, 0, 1):
                dot(.0042, (q*.012, r*1.0-.0, h*.55+abs(q)*.0), hm)
    pan(-.44, -.17, .13, .035, b, .19, b)
    pan(-.24, .17, .085, .085, 'copper', .15, 'brass')
    pan(-.02, -.17, .11, .1, 'copper', .16, 'brass')
    pan(.21, .17, .135, .04, 'steel', .2, 'steel')
    pan(.42, -.17, .072, .065, 'copper', .14, 'brass')
    # ladle, whisk and slotted turner between the pans
    def hook(x, y):
        tube([(x, y-.004, 1.012), (x, y+.013, 1.004), (x, y+.012, .97), (x, y-.01, .955), (x, y-.002, .945)], .0032, 'steel', 8, 4)
    x, y = -.32, .0
    hook(x, y)
    tube([(x, y, .95), (x, y+.002, .8), (x, y, .68), (x, y-.004, .655)], [.004, .0055, .0045, .004], 'steel', 9, 4)
    lathe(rounded([(0, -.034), (.022, -.028), (.036, -.008), (.04, .006), (.0385, .006), (.034, -.007), (.021, -.025), (0, -.031)], .004, 2), (x, y-.035, .65), 'steel', 24)
    x = .1
    hook(x, y)
    rod((x, y, .945), (x, y, .82), .0065, 'walnut', .0085, 14)
    for i in ring(5):
        with at(x, y, 0):
            tube([(.003, 0, .82), (.018, 0, .77), (.03, 0, .7), (.016, 0, .655), (0, 0, .648)], .0012, 'steel', 6, 5)
    x = .33
    hook(x, y)
    tube([(x, y, .945), (x, y, .76)], [.0045, .0055], 'steel', 9, 0)
    extr(rounded([(-.012, .1), (.012, .1), (.034, .07), (.036, 0), (-.036, 0), (-.034, .07)], .008, 3, True), .0025, (x, y, .665), 'steel', holes=[rrect(.007, .05, .003, 3, k*.018, .04) for k in (-1, 0, 1)], b=.0006)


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
