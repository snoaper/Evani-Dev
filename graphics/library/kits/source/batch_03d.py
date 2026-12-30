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
        lathe([(r*1.25, 0), (r*1.25, h*.12), (r*1.05, h*.2), (0, h*.2)], m='chrome', seg=16)
        lathe([(r, h*.15), (r, h*.8), (r*.88, h), (0, h)], m=m, seg=24, flute=(12, .035))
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
        h, r = z1-z0, .07 if top else .05
        o = rrect(w, h, r, 6, 0, h/2)
        R = [np.c_[q[:, 0], np.full(len(q), y), q[:, 1]] for i, y in ((0, .0), (0, -.045), (.006, -.062), (.022, -.074), (.07, -.084), (.16, -.091)) for q in [rrect(w-2*i, h-2*i, max(r-i*.35, .03), 6, 0, h/2)]]
        loft(R, c, soft=50)
        refine(S.parts[-1], .06)
        tube(np.c_[inset(o, .012)[:, 0], np.full(len(o), .003), inset(o, .012)[:, 1]], .009, 'rubber#d8dcd6', 7, 0, True)
    with node('door', -.35, -.235, .125):
        with at(.35, 0, 0):
            front(.7, 0, 1.06, False)
            pull(.27, -.074, .5, .34, r=.012)
            for s in sides():
                box(.42, .008, .008, (-.03, -.0865, .13+s*.012), 'chrome', b=.002)
    with node('freezer_door', -.35, -.235, 1.2):
        with at(.35, 0, 0):
            front(.7, 0, .46, True)
            pull(.27, -.074, .1, .2, r=.012)
            # chrome script badge with wings
            with at(-.06, -.094, .24):
                text('ARCTIC', .042, (0, 0, 0), 'chrome', t=.008)
                tube([(-.15, 0, -.014), (0, -.003, -.02), (.15, 0, -.014)], [.002, .004, .002], 'chrome', 8)
                for s in sides():
                    tube([(s*.15, 0, .02), (s*.2, 0, .02)], [.004, .001], 'chrome', 8, 0)
    for z in (.2, 1.13, 1.6):
        cyl(.015, .07, (-.35, -.262, z), 'chrome', seg=16)
        dot(.016, (-.35, -.262, z+.072), 'chrome')
    with at(.08, -.331, .95):  # magnets, a note and a drawing
        box(.13, .002, .17, (0, 0, -.1), 'paper~.15', (0, 3, 0), b=0)
        for k in range(5):
            box(.09-.02*(k % 2), .003, .004, (-.005, 0, .03-k*.022), 'plastic#3a5a9a', (0, 3, 0), b=0)
        dot(.013, (0, -.004, .062), 'gloss#d83a3a', (1, .5, 1), 2)
    with at(-.17, -.331, .8):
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
    R = []
    for z, w, d, r in ((.018, .272, .158, .045), (.022, .28, .166, .05), (.06, .285, .171, .054), (.1, .286, .172, .055), (.155, .28, .162, .055), (.178, .27, .148, .053), (.19, .252, .128, .048), (.195, .225, .1, .04)):
        R.append(np.c_[rrect(w, d, r, 8), np.full(32, z)])
    loft(R, 'chrome', soft=70, caps=False)
    slot = lambda y: rrect(.2, .029, .004, 4, 0, y*.034)
    extr(rrect(.225, .1, .04, 8), .002, (0, 0, .193), 'chrome', 'xy', holes=[slot(y) for y in sides()], b=0)
    for y in sides():  # black slot liners, facing inward
        loft([np.c_[slot(y), np.full(16, z)] for z in (.05, .194)], 'black', caps=False)
        p = S.parts.pop()
        emit(p.local, p.F[:, ::-1], 'black')
    for y in sides():
        box(.198, .0285, .004, (0, y*.034, .052), 'black', b=0)
        extr(rrect(.212, .04, .012, 4), .004, (0, y*.034, .1935), 'black', 'xy', holes=[rrect(.198, .027, .003, 4)], b=.001)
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
    rbox(.294, .178, .024, (0, 0, .004), 'gloss#1d1f22', .006, .05, 4)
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
    loft(R, 'glass#f0c0cc', soft=60, caps=True)
    tube([(.066, 0, .325), (.1, 0, .33), (.125, 0, .305), (.122, 0, .235), (.098, 0, .195), (.06, 0, .205)], .0085, 'glass', 12, flat=1.35)
    lathe(spline([(0, .166), (.046, .166), (.055, .2), (.065, .27), (.0675, .292)], 3).tolist()+[(.062, .289), (.035, .284), (0, .281)], m='gloss#d8386a', seg=30)
    for i in range(18):
        q = rand(0, TAU)
        k = rand(.02, .062)
        dot(rand(.003, .007), (k*math.cos(q), k*math.sin(q), .288), 'gloss#f098b4', (1, 1, .6))
    for i in ring(4, 0, 30):  # blades
        tube([(0, 0, .176), (.018, 0, .178), (.032, 0, .19 if i % 2 else .168)], [.004, .004, .0008], 'steel', 8, 3, flat=.3)
    for k in range(6):
        z = .19+k*.022
        box(.018 if k % 2 else .011, .0008, .0016, (0, -r(z)-.0008, z), 'white', (0, 0, 0), b=0)
    lathe(rounded([(0, .34), (.069, .34), (.071, .352), (.082, .354), (.083, .366), (.076, .372), (.036, .374), (0, .374)], .003, 2), m='gloss#1d1f22', seg=32)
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
    rbox(.58, .196, .32, (0, .114, .08), c, .012, .03)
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
    lathe(rounded([(0, .152), (.007, .152), (.006, .158), (.013, .166), (.015, .174), (.01, .181), (0, .183)], .003, 3), m='gloss#1d1f22', seg=22)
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
    tube([(0, -.044, .2335), (0, -.022, .243), (0, 0, .246), (0, .022, .243), (0, .044, .2335)], [.0095, .013, .0135, .013, .0095], 'gloss#1d1f22', 18, 5)
    for i in range(5):
        y = -.024+.012*i
        torus(.0136, .0008, (0, y, .2435-.0045*(y/.024)**2+.0022), 'gloss#1d1f22', axis='y', seg=20, seg2=5)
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
    lathe([(0, .79), (.006, .79), (.0075, .826), (0, .826)], (x, y, 0), 'steel', 14)
    for i in range(8):
        with at(x, y, 0, (0, 0, i*45)):
            tube([(.003, 0, .82), (.018, 0, .77), (.03, 0, .7), (.016, 0, .655), (0, 0, .648)], .0022, 'steel', 6, 5)
    x = .33
    hook(x, y)
    tube([(x, y, .945), (x, y, .76)], [.0045, .0055], 'steel', 9, 0)
    extr(rounded([(-.012, .1), (.012, .1), (.034, .07), (.036, 0), (-.036, 0), (-.034, .07)], .008, 3, True), .0025, (x, y, .665), 'steel', holes=[rrect(.007, .05, .003, 3, k*.018, .04) for k in (-1, 0, 1)], b=.0006)


# ---- instruments
MUS = 'tap-rhythm note-highway-rhythm rhythm-action'


def half(pts, n=7):
    """Right half of a body outline, mirrored to a whole one."""
    o = spline(pts, n)
    return np.vstack([o, (o*[-1, 1])[::-1][1:-1]])


def plate(o, y, m, bulge, c, steps=(1, .985, .94, .85, .7, .5, .25), back=False):
    """Arched top of an instrument: outline o in XZ shrinks toward c while it rises to -Y by bulge."""
    o = np.asarray(o)
    R = []
    for s in steps:
        q = c+(o-c)*s
        d = bulge*(1-s**6)**.8*(-1 if back else 1)
        R.append(np.c_[q[:, 0], np.full(len(q), y-d), q[:, 1]])
    return loft(R, m, soft=70)


def tuner(at_, s, m='chrome', knob_='ceramic#efe6d2', r=.0032):
    """Machine head whose button points along s times X."""
    with at(*at_):
        cyl(r, .016, (0, 0, 0), m, axis='y', c=True, seg=14)
        torus(r*1.7, .001, (0, -.0045, 0), m, axis='y', seg=16, seg2=6)
        rod((0, .006, 0), (s*.024, .006, 0), .0018, m, seg=9)
        box(.012, .006, .011, (s*.008, .007, 0), m, c=True, b=.0015)
        with at(s*.03, .006, 0):
            loft([np.c_[np.full(14, s*x), .0032*k*np.cos(np.arange(14)*TAU/14), .0085*k*np.sin(np.arange(14)*TAU/14)] for x, k in ((-.007, .4), (-.005, .75), (0, 1), (.005, .9), (.007, .5))][::s], knob_, soft=70)


def frets(n, scale, z0, w0, w1, L, y, m='steel'):
    """Frets at true spacing up a neck that starts at the nut z0 and widens downward."""
    for i in range(1, n+1):
        d = scale*(1-2**(-i/12))
        if d < L:
            w = w0+(w1-w0)*d/L
            tube([(-w/2, y, z0-d), (0, y-.0006, z0-d), (w/2, y, z0-d)], .0011, m, 6, 0)


@asset('play', 'acoustic-guitar', MUS, 'music instrument string')
def _():
    o = half([(0, 0), (.14, .015), (.195, .12), (.17, .235), (.125, .305), (.137, .39), (.115, .46), (0, .483)], 7)
    with at(0, 0, .012, (0, 0, 0)):
        slab(o, .092, .002, m='wood~.22#7a3b26', n=1)
        for y in (-.047, .046):  # cream binding and rosette
            tube(np.c_[o[:, 0], np.full(len(o), y), o[:, 1]], .0026, 'ceramic#efe2c4', 6, 0, True)
        slab(inset(o, .0025), .003, .001, (0, -.0478, 0), 'wood~.3#ffffff', holes=[circ(.05, 36, 0, .3)], n=1)
        top = S.parts[-1]  # sunburst: dark rim melting into honey
        refine(top, .03)
        paint(top, lambda V: mix('#4a1a0c', '#eeb468', step(np.min(np.hypot(V[:, None, 0]-o[None, :, 0], V[:, None, 2]-o[None, :, 1]), axis=1), .004, .062)))
        cyl(.052, .002, (0, -.0455, .3), 'black', axis='y', seg=30, b=0)
        for r, m in ((.0545, 'ebony'), (.0585, 'ceramic#efe2c4'), (.0625, 'walnut'), (.0665, 'ceramic#efe2c4')):
            torus(r, .0019, (0, -.0488, .3), m, axis='y', seg=44, seg2=5)
        slab(spline([(.045, .27), (.075, .3), (.1, .27), (.105, .21), (.07, .185), (.055, .22)], 5, True), .002, .0008, (0, -.0497, 0), 'gloss#5a2414', n=1)
        # neck, heel and fingerboard
        R = []
        for z, w, d in ((.41, .062, .074), (.44, .06, .07), (.475, .058, .044), (.5, .0565, .024), (.6, .054, .021), (.8, .049, .019), (.88, .0475, .019)):
            a = np.linspace(0, math.pi, 13)
            R.append(np.c_[-w/2*np.cos(a), -.049+d*np.sin(a)**.8, np.full(13, z)])
        loft(R, 'wood~.4#6a3218', soft=60)
        extr([(-.029, .35), (.029, .35), (.0238, .882), (-.0238, .882)], .006, (0, -.0525, 0), 'ebony', b=.0012)
        frets(19, .648, .88, .0476, .057, .53, -.0558)
        for k in (3, 5, 7, 9, 12, 15):
            z = .88-.648*(1-2**(-(k-.5)/12))
            for x in ((0,) if k != 12 else (-.012, .012)):
                cyl(.003, .001, (x, -.0561, z), 'gloss#f4f0e4', axis='y', seg=14, b=0)
        box(.048, .009, .005, (0, -.0555, .882), 'bone', c=True, b=.001)
        with at(0, -.049, .885, (-9, 0, 0)):
            slab(rounded([(-.024, 0), (.024, 0), (.034, .035), (.033, .165), (.012, .178), (0, .172), (-.012, .178), (-.033, .165), (-.034, .035)], .008, 3, True), .016, .003, (0, .006, 0), 'wood~.4#6a3218', n=2)
            slab(rounded([(-.0225, .002), (.0225, .002), (.0325, .036), (.0315, .163), (.012, .1755), (0, .17), (-.012, .1755), (-.0315, .163), (-.0325, .036)], .008, 3, True), .002, .0006, (0, -.0022, 0), 'ebony', n=1)
            text('LARK', .013, (0, -.0036, .012), 'gold', t=.0008, w=.0016)
            P = []
            for i in range(6):
                s = -1 if i < 3 else 1
                j = i if i < 3 else 5-i
                z = .045+j*.045
                tuner((s*.022, -.001, z), s)
                P.append((s*.022, -.0075, z))
        # bridge, saddle and pins
        slab(rounded([(-.075, .128), (.075, .128), (.075, .146), (.045, .16), (-.045, .16), (-.075, .146)], .008, 3, True), .009, .003, (0, -.0525, 0), 'ebony', n=2)
        box(.066, .008, .003, (0, -.0595, .148), 'bone', (0, 1.5, 0), c=True, b=.0008)
        c, q = math.cos(math.radians(-9)), math.sin(math.radians(-9))
        for i in range(6):
            x = (i-2.5)*.0095
            dot(.0032, (x, -.0575, .137), 'bone', (1, .7, 1))
            r = (.0009, .0008, .0007, .0005, .0004, .0004)[i]
            px, py, pz = P[i]
            tube([(x, -.0572, .138), (x*1.0, -.0637, .148), (x*.78, -.0605, .882), (px*.93, -.049+py*c-pz*q, .885+py*q+pz*c)], r, 'brass#c89a5a' if i < 4 else 'steel', 6, 0)
        lathe(rounded([(0, 0), (.007, 0), (.005, .006), (.008, .012), (0, .013)], .001, 1), (0, 0, .0), 'chrome', 16, (180, 0, 0))


@asset('play', 'electric-guitar-red', MUS, 'music instrument string rock')
def _():
    o = spline([(0, 0), (.1, -.012), (.158, .04), (.165, .12), (.125, .2), (.122, .28), (.137, .37), (.113, .435), (.08, .4), (.055, .335), (.03, .312), (-.03, .312), (-.06, .345), (-.09, .43), (-.135, .488), (-.152, .43), (-.13, .31), (-.122, .22), (-.163, .13), (-.158, .035), (-.1, -.01)], 5, True)
    with at(0, 0, .015):
        slab(o, .045, .007, m='gloss#c4222a', n=4)
        g = spline([(-.035, .045), (.02, .035), (.06, .06), (.108, .055), (.112, .1), (.085, .165), (.088, .25), (.098, .335), (.075, .33), (.05, .285), (.028, .268), (-.028, .268), (-.055, .295), (-.085, .345), (-.095, .31), (-.075, .24), (-.06, .16), (-.055, .09)], 4, True)
        slab(g, .003, .0012, (0, -.0238, 0), 'white', n=1)
        slab(inset(g, -.0012), .0014, .0003, (0, -.0228, 0), 'black', n=1)
        for x, z in ((-.03, .052), (.1, .062), (.082, .2), (.088, .32), (-.082, .33), (-.055, .13)):
            bolt((x, -.0255, z), .0022, 'chrome', kind='pan')
        # neck
        R = []
        for z, w, d in ((.27, .056, .02), (.32, .055, .02), (.34, .0545, .017), (.6, .049, .016), (.89, .043, .015)):
            a = np.linspace(0, math.pi, 11)
            R.append(np.c_[-w/2*np.cos(a), -.03+d*np.sin(a)**.8, np.full(11, z)])
        loft(R, 'wood~.3#dcb476', soft=60)
        extr([(-.028, .262), (.028, .262), (.0214, .892), (-.0214, .892)], .005, (0, -.0325, 0), 'ebony', b=.001)
        frets(21, .648, .89, .043, .056, .63, -.0352)
        for k in (3, 5, 7, 9, 12, 15, 17, 19):
            z = .89-.648*(1-2**(-(k-.5)/12))
            for x in ((0,) if k != 12 else (-.011, .011)):
                cyl(.003, .001, (x, -.0355, z), 'gloss#f4f0e4', axis='y', seg=14, b=0)
        box(.043, .008, .004, (0, -.0345, .892), 'bone', c=True, b=.001)
        h = spline([(-.022, .892), (.022, .892), (.027, .925), (.033, .97), (.04, 1.03), (.053, 1.075), (.035, 1.1), (.005, 1.092), (-.012, 1.07), (-.022, 1.01), (-.03, .955), (-.024, .92)], 5, True)
        slab(h, .014, .003, (0, -.0235, 0), 'wood~.3#dcb476', n=2)
        text('VOLT', .014, (.008, -.0312, 1.045), 'black', (0, -78, 0), t=.0008, w=.002)
        # pickups
        for k, z in enumerate((.115, .18, .245)):
            with at(0, -.0255, z, (0, 0 if k else -8, 0)):
                slab(rrect(.078, .018, .009, 6), .008, .002, (0, -.003, 0), 'black', n=2)
                for i in range(6):
                    cyl(.0024, .002, ((i-2.5)*.0102, -.0068, 0), 'chrome', axis='y', seg=12, b=.0004)
        # bridge with six saddles, knobs, switch, jack, whammy bar
        slab(rrect(.082, .04, .004, 3, 0, .055), .004, .0012, (0, -.0265, 0), 'chrome', n=1)
        for i in range(6):
            x = (i-2.5)*.0104
            box(.009, .006, .022, (x, -.031, .058), 'steel', c=True, b=.0012)
            rod((x, -.031, .042), (x, -.031, .034), .0012, 'steel', seg=6)
            tube([(x, -.0345, .062), (x*.72, -.0392, .894), ((.004+.0065*i)-.012, -.0345, .926+i*.0262)], (.0009, .0008, .0007, .0005, .0004, .0004)[i], 'steel', 6, 0)
            tuner((-.008+.0065*i, -.028, .926+i*.0262), -1, knob_='chrome')
        for i, (x, z) in enumerate(((.078, .128), (.086, .088), (.074, .062))):
            with at(x, -.0255, z, (90, 0, 0)):
                lathe(rounded([(.0125, 0), (.0115, .004), (.0095, .008), (.0088, .013), (0, .0135)], .001, 1), m='white', seg=30, flute=(15, .04))
                box(.001, .007, .0006, (0, .005, .0132), 'black', b=0)
        box(.004, .002, .024, (.093, -.0262, .175), 'black', (0, -22, 0), c=True, b=0)
        rod((.093, -.026, .172), (.0915, -.036, .168), .0014, 'chrome', seg=8)
        dot(.0035, (.0915, -.037, .168), 'white', (1, 1.3, 1))
        tube([(.043, -.03, .07), (.05, -.046, .078), (.06, -.052, .12), (.056, -.055, .21)], .0026, 'chrome', 9)
        dot(.0055, (.056, -.055, .214), 'white', (1, 1, 1.6), 2)
        for x, z in ((-.143, .47), (0, -.005)):
            lathe(rounded([(0, 0), (.0055, 0), (.004, .005), (.0075, .01), (0, .012)], .001, 1), (x, 0, z), 'chrome', 14, (0, -10, 0) if z else (180, 0, 0))


@asset('play', 'violin-with-bow', MUS+' visual-novel', 'music instrument string orchestra')
def _():
    c = 'wood~.3#9a4418'
    o = rounded(np.vstack([h := np.array([(0, 0), (.045, .002), (.08, .018), (.1, .055), (.103, .09), (.09, .122), (.082, .133), (.07, .128), (.056, .16), (.056, .19), (.066, .222), (.078, .217), (.083, .232), (.084, .27), (.076, .31), (.05, .342), (.022, .354), (0, .355)]), (h*[-1, 1])[::-1][1:-1]]), .02, 4, True)
    slab(inset(o, .004), .03, .001, m=c, n=1)
    for s in (-1, 1):
        plate(o, s*.0165, c, .013, np.array([0, .18]), back=s > 0)
        q = inset(o, .0055)
        tube(np.c_[q[:, 0], np.full(len(q), s*.0212), q[:, 1]], .0008, 'black', 5, 0, True)
        tube(np.c_[o[:, 0], np.full(len(o), s*.0163), o[:, 1]], .0022, c, 7, 0, True)
    for s in sides():  # f-holes
        P = [(s*.0315, .15), (s*.037, .154), (s*.039, .163), (s*.034, .175), (s*.031, .19), (s*.027, .205), (s*.022, .215), (s*.023, .224), (s*.028, .226)]
        tube([(x, -.0282, z) for x, z in P], [.0012, .0015, .0018, .002, .0021, .002, .0018, .0015, .0012], 'black', 7, 3, flat=.6)
        for x, z in (P[0], P[-1]):
            dot(.0036, (x, -.0284, z), 'black', (1, .35, 1))
    # neck, fingerboard, pegbox and scroll
    R = []
    for z, w, d in ((.338, .034, .034), (.355, .032, .03), (.375, .029, .017), (.42, .027, .0145), (.485, .0245, .0145)):
        a = np.linspace(0, math.pi, 11)
        R.append(np.c_[-w/2*np.cos(a), -.0275+d*np.sin(a)**.8, np.full(11, z)])
    loft(R, c, soft=60)
    R = []
    for z, w in ((.215, .042), (.3, .036), (.49, .0245)):
        a = np.linspace(-1, 1, 9)
        y = -.041+.0085*(z-.215)/.275
        R.append(np.vstack([np.c_[a*w/2, y-.003*(1-a*a), np.full(9, z)], np.c_[a[::-1]*w/2, np.full(9, y+.0048), np.full(9, z)]]))
    loft(R, 'ebony', soft=40)
    box(.0245, .0065, .004, (0, -.0325, .492), 'ebony', c=True, b=.001)
    for s in sides():
        extr(rounded([(-.031, .49), (-.014, .49), (.002, .545), (0, .562), (-.016, .562), (-.019, .54)], .004, 2, True), .0045, (s*.009, 0, 0), c, 'yz', b=.0012)
    box(.02, .005, .068, (0, -.006, .5), c, (-14, 0, 0), b=.001)
    t = np.linspace(0, 1, 34)
    a, r = 3.3-t*TAU*1.55, .0165*(1-t)**.8+.0022
    P = np.c_[np.zeros(34), -.0105+r*np.cos(a), .572+r*np.sin(a)]
    tube(P, np.interp(t, [0, .1, 1], [.0062, .0058, .0034]), c, 10, 0)
    for s in sides():
        tube(P+[s*.0048, 0, 0], np.interp(t, [0, 1], [.0042, .0026]), c, 9, 0)
        tube(P[14:]+[s*.0085, 0, 0], np.interp(t[14:], [0, 1], [.0034, .0022]), c, 8, 0)
    pegs = []
    for i in range(4):
        z = .503+i*.0135
        y = -.018+.011*(z-.5)/.05
        s = 1 if i % 2 else -1
        pegs.append((s*.003, y, z))
        rod((-s*.014, y, z), (s*.02, y, z), .0022, 'ebony', .003, 10)
        with at(s*.0275, y, z, (i*50, 0, 0)):
            ball(.0095, (0, 0, 0), 'ebony', (1, .38, .85), seg=18, rows=10)
        dot(.0018, (s*.037, y, z), 'ceramic', sub=1)
    # tailpiece, bridge, chinrest
    R = []
    for z, w, y in ((.008, .012, -.028), (.02, .018, -.0365), (.07, .03, -.0465), (.108, .042, -.0505), (.116, .042, -.0505)):
        a = np.linspace(-1, 1, 9)
        R.append(np.vstack([np.c_[a*w/2, y-.004*(1-a*a), np.full(9, z)], np.c_[a[::-1]*w/2, np.full(9, y+.004), np.full(9, z)]]))
    loft(R, 'ebony', soft=45)
    dot(.0045, (0, -.006, -.003), 'ebony')
    tube([(-.004, -.031, .012), (-.004, -.02, -.003), (0, -.012, -.005), (.004, -.02, -.003), (.004, -.031, .012)], .0009, 'black', 6)
    br = rounded([(-.0205, 0), (-.012, 0), (-.009, .007), (-.003, .009), (0, .005), (.003, .009), (.009, .007), (.012, 0), (.0205, 0), (.019, .007), (.0165, .015), (.0195, .02), (.0185, .029), (.009, .0335), (0, .035), (-.009, .0335), (-.0185, .029), (-.0195, .02), (-.0165, .015), (-.019, .007)], .002, 2, True)
    with at(0, -.0295, .168, (90, 0, 0)):
        extr(br, .0035, m='wood~.4#d8a868', holes=[circ(.0028, 12, -.008, .02), circ(.0028, 12, .008, .02), circ(.0035, 12, 0, .0215)], b=.0007)
    with at(-.055, -.0345, .034, (0, 0, 0)):
        ball(.034, (0, 0, 0), 'ebony', s=(1, .3, .82), seg=26, rows=10)
        ball(.026, (.0, -.0075, .002), 'black', s=(1, .22, .8), seg=22, rows=8)
        for q in (0, .012):
            rod((.03+q, 0, -.03), (.03+q, .05, -.034), .0016, 'chrome', seg=8)
    for i in range(4):
        x = i-1.5
        p = pegs[i]
        tube([(x*.0075, -.0535, .108), (x*.0088, -.0648+.0012*x*x, .168), (x*.0052, -.0378, .492), p], (.0007, .0006, .0005, .0004)[i], 'steel', 6, 0)
        lathe(rounded([(0, 0), (.002, 0), (.002, .006), (0, .006)], .0004, 1), (x*.0075, -.056, .1), 'chrome', 10, (90, 0, 0))
    # bow standing beside it
    with at(.175, -.01, 0, (0, 3.5, 0)):
        tube([(0, 0, .0), (.0035, 0, .2), (.006, 0, .4), (.003, 0, .62), (0, 0, .742)], [.0042, .0041, .0038, .0033, .0028], 'wood~.4#6a2c14', 12, 6)
        slab(rounded([(-.022, .03), (-.003, .03), (-.003, .08), (-.021, .075)], .005, 3, True), .011, .002, m='ebony', n=2)
        dot(.0035, (-.0125, -.0062, .052), 'gloss#e8f0ee', (1, .3, 1), 2)
        box(.012, .012, .006, (-.013, 0, .079), 'silver', c=True, b=.001)
        lathe(rounded([(0, -.012), (.0043, -.012), (.0047, -.006), (.0043, 0), (0, 0)], .001, 1), m='silver', seg=14)
        coil(.0046, .0008, 22, .05, (.0012, 0, .085), 'silver', 12, 5)
        slab(rounded([(.003, .74), (-.018, .728), (-.019, .735), (-.012, .752), (.002, .76)], .003, 2, True), .008, .002, m='wood~.4#6a2c14', n=2)
        slab([(-.0172, .078), (-.0157, .078), (-.0147, .733), (-.0162, .733)], .0095, .0004, m='hair#efe8d4', n=1)


@asset('play', 'drum-kit-five-piece', MUS, 'music instrument percussion band')
def _():
    c = 'gloss#1f4f9a'
    ch = 'chrome'
    def drum(r, h, x, y, z, rot=(0, 0, 0), lugs=6, logo=False, m=c):
        with at(x, y, z, rot):
            t = h/2
            lathe([(r, -t+.004), (r, t-.004)], m=m, seg=24)
            for s in sides():
                lathe([(0, s*(t+.001)), (r*.97, s*(t+.001)), (r*1.0, s*(t-.006))][::s], m='plastic#f1efe8', seg=24, soft=70)
                lathe([(r, 0), (r, .008), (r*1.03, .008), (r*1.05, -.024), (r, -.024)] if s > 0 else [(r, .024), (r*1.05, .024), (r*1.03, -.008), (r, -.008), (r, 0)], (0, 0, s*t), ch, 24)
            for i in ring(lugs, r*1.0):
                with at(0, 0, 0, (0, 0, 90)):
                    L = min(h*.34, .09)
                    box(.018, .02, L, (0, -.006, -L/2), ch, b=.004)
                    for s in sides():
                        rod((0, -r*.036-.004, s*L*.45), (0, -r*.036-.004, s*(t-.018)), .0028, ch, seg=8)
                        box(.01, .01, .009, (0, -r*.036-.004, s*(t-.02)), ch, c=True, b=.002)
            for s in sides():
                torus(r*1.001, .002, (0, 0, s*h*.2), ch, seg=20, seg2=4)
    drum(.28, .4, 0, 0, .295, (90, 0, 0), 8)
    with at(0, -.2035, .295):
        text('THUNDER', .055, (0, 0, .02), 'black', t=.0014, w=.0085)
        extr([(-.02, .0), (.03, .0), (.005, -.045), (.035, -.045), (-.035, -.13), (-.012, -.065), (-.04, -.065)], .0014, (0, 0, -.01), 'paint#e8b820', b=0)
        torus(.235, .0025, m='paint#1f4f9a', axis='y', seg=44, seg2=5)
    drum(.15, .19, -.18, .01, .76, (18, -9, 0))
    drum(.16, .21, .18, .01, .76, (18, 9, 0))
    drum(.21, .36, .56, .28, .37, lugs=6)
    drum(.17, .13, -.42, .34, .63, (4, 0, 0), 8, m='steel')
    for s in sides():  # bass spurs and tom arms
        tube([(s*.25, -.12, .22), (s*.34, -.17, .03)], [.009, .007], ch, 10, 0)
        lathe([(0, 0), (.012, .006), (.012, .03), (0, .03)], (s*.342, -.171, .0), 'rubber', 14)
        rbox(.03, .05, .06, (s*.262, -.12, .2), ch, .006, .01, n=2)
        tube([(s*.025, .03, .7), (s*.06, .03, .77), (s*.1, .02, .765)], .0085, ch, 12, 5)
    lathe(rounded([(0, .565), (.04, .565), (.04, .575), (.018, .585), (.018, .7), (.024, .705), (.024, .73), (0, .73)], .003, 2), (0, .03, 0), ch, 24)
    for i in range(3):  # floor tom legs
        a = i*TAU/3+.4
        x, y = .56+.222*math.cos(a), .28+.222*math.sin(a)
        tube([(x, y, .5), (x, y, .1), (x+.02*math.cos(a), y+.02*math.sin(a), .03)], .0068, ch, 11, 3)
        lathe([(0, 0), (.012, .003), (.013, .025), (.008, .034), (0, .034)], (x+.021*math.cos(a), y+.021*math.sin(a), 0), 'rubber', 14)
        rbox(.026, .026, .04, (x, y, .37), ch, .005, .008, n=1)
    def tripod(x, y, z0, z1, R, n0=.4):
        rod((x, y, z0-.08), (x, y, z1), .0095, ch, seg=14)
        rod((x, y, z0-.05), (x, y, z0+(z1-z0)*.45), .0125, ch, seg=14)
        lathe(rounded([(0, 0), (.02, 0), (.02, .03), (0, .03)], .003, 2), (x, y, z0+(z1-z0)*.45), ch, 16)
        lathe(rounded([(0, 0), (.02, 0), (.02, .03), (0, .03)], .003, 2), (x, y, z0), ch, 16)
        for i in range(3):
            a = i*TAU/3+n0
            u, v = math.cos(a), math.sin(a)
            tube([(x+.015*u, y+.015*v, z0+.01), (x+R*.55*u, y+R*.55*v, z0*.45), (x+R*u, y+R*v, .012)], .0068, ch, 9, 2, flat=1.5)
            rod((x+.012*u, y+.012*v, z0-.07), (x+R*.55*u, y+R*.55*v, z0*.45), .0042, ch, seg=8)
            dot(.014, (x+R*u, y+R*v, .012), 'rubber', (1, 1, .85))
    tripod(-.42, .34, .2, .5, .23, .9)
    for i in range(3):  # snare basket
        a = i*TAU/3+.2
        tube([(-.42, .34, .5), (-.42+.12*math.cos(a), .34+.12*math.sin(a), .54), (-.42+.182*math.cos(a), .34+.182*math.sin(a), .57)], .006, ch, 9, 4)
        rod((-.42+.182*math.cos(a), .34+.182*math.sin(a), .555), (-.42+.182*math.cos(a), .34+.182*math.sin(a), .6), .01, 'rubber', seg=12)
    def cymbal(x, y, z, r, rot=(0, 0, 0), flip=1):
        with at(x, y, z, rot):
            p = [(.006, .024), (.018, .022), (.03, .015), (.036, .007), (.042, .004)]
            for i in range(15):
                q = .042+(r-.042)*(i+1)/15
                p.append((q, .004-.02*((q-.042)/(r-.042))**1.6+(.0011 if i % 2 else 0)))
            p += [(r, -.0172), (.042, .002), (.03, .013), (.006, .022)]
            lathe([(a, b*flip) for a, b in p][::flip], m='gold#cf9f3e', seg=26, soft=22)
            if flip > 0:
                lathe(rounded([(0, .022), (.012, .022), (.012, .032), (.005, .035), (.005, .05), (.012, .052), (.008, .062), (0, .062)], .002, 1), m='black', seg=14)
    for x, y, z, r, rot in ((-.68, -.02, 1.08, .2, (14, -8, 0)), (.64, -.04, 1.16, .25, (14, 10, 0))):
        tripod(x, y, .33, z-.02, .24, 1.6 if x > 0 else .5)
        cymbal(x, y, z, r, rot)
    tripod(-.76, .46, .3, .9, .22, 2.4)
    cymbal(-.76, .46, .835, .17, flip=-1)
    with node('hihat_top', -.76, .46, .855):
        cymbal(0, 0, 0, .17)
    # kick pedal, hi-hat pedal, throne and sticks
    for x, y in ((0, .27), (-.76, .33)):
        slab(rrect(.085, .25, .015, 3, 0, 0), .008, .002, (x, y+.1, .035), ch, 'xy', rot=(12, 0, 0), n=1)
        for k in range(5):
            box(.06, .006, .004, (x, y+.02+k*.038, .041+k*.0082), 'black', (12, 0, 0), b=.001)
        box(.09, .03, .02, (x, y+.225, 0), 'black', b=.004)
    tube([(0, .25, .05), (0, .26, .18), (0, .235, .28)], .005, ch, 9)
    ball(.028, (0, .225, .29), 'hair#efe8d8', s=(1, .8, 1.1), seg=18, rows=10)
    with at(.02, .82, 0):
        tripod(0, 0, .2, .45, .24, .5)
        turn([(0, .45), (.16, .45), (.17, .465), (.17, .5), (.155, .525), (0, .532)], .015, m='leather#22201f', seg=36, n=4)
        torus(.17, .004, (0, 0, .468), ch, seg=36, seg2=6)
    for s, a in ((-1, 14), (1, -20)):
        with at(-.42+s*.03, .34, .705+.006*s, (0, 0, a)):
            tube([(-.03, -.2, 0), (-.02, .1, .002), (-.015, .17, .0)], [.0068, .0068, .0032], 'wood~.4#dcb478', 10, 0)
            dot(.0058, (-.0148, .175, 0), 'wood~.4#dcb478', (.9, 1.6, .9))


@asset('play', 'trumpet-brass', MUS, 'music instrument horn jazz')
def _():
    m = 'gold#d8a83a'
    with at(0, 0, .15):
        # bell: outer flare, rolled rim, dark throat
        p = [(.0058, 0), (.0062, .08), (.0075, .15), (.0105, .2), (.016, .24), (.026, .275), (.041, .298), (.0575, .3105)]
        o = spline(p, 5).tolist()
        o += [(.0605, .3115), (.0625, .313), (.0615, .315), (.0585, .3145)]
        inn = [(a*.93, b+.0025) for a, b in spline(p, 5)[::-1] if b > .1]
        lathe(o+inn, (0, .02, 0), m, 52, (90, 0, 0), soft=70)
        cyl(.0075, .003, (0, -.09, 0), 'black', axis='y', seg=16, b=0)
        # main loop, lead pipe and tuning slide
        tube([(0, .021, 0), (0, .15, 0), (0, .178, -.012), (0, .19, -.036), (0, .178, -.06), (0, .15, -.072), (0, .04, -.072), (0, .01, -.072)], .006, m, 16, 5)
        tube([(.022, .29, 0), (.022, .1, 0), (.022, -.12, 0)], .0056, m, 16, 0)
        tube([(.022, -.1, 0), (.022, -.142, 0), (.022, -.168, -.012), (.022, -.18, -.036), (.022, -.168, -.06), (.022, -.142, -.072), (.022, -.1, -.072)], .0068, m, 16, 5)
        tube([(.022, -.1, -.072), (.022, .0, -.072), (.016, .012, -.072)], .0056, m, 16, 3)
        for y, z in ((-.1, 0), (-.1, -.072), (.1, 0), (.255, 0)):
            lathe(rounded([(.0055, 0), (.008, 0), (.0085, .004), (.0085, .012), (.008, .016), (.0055, .016)], .001, 1), (.022, y+.008, z), 'silver', 20, (90, 0, 0))
        for y in (-.13, .13):  # braces
            lathe([(.0045, 0), (.0022, .002), (.0018, .011), (.0022, .02), (.0045, .022)], (0, y, 0), m, 12, (0, 90, 0))
        for y in (-.155, .16):
            x = .022 if y < 0 else 0
            lathe([(.0045, .004), (.002, .012), (.0018, .036), (.002, .06), (.0045, .068)], (x, y, -.072), m, 12)
        lathe(rounded([(0, 0), (.0042, 0), (.005, .03), (.0065, .042), (.0105, .055), (.0125, .064), (.0135, .068), (.0125, .0705), (.0095, .07), (.006, .06), (.002, .055), (0, .055)], .0012, 2), (.022, .29, 0), 'silver', 28, (-90, 0, 0))
        torus(.0055, .0015, (.022, .305, 0), 'silver', axis='y', seg=18, seg2=6)
        # valves
        for i in range(3):
            y = .035-i*.029
            x = .011
            lathe(rounded([(0, -.098), (.004, -.098), (.0045, -.094), (.009, -.09), (.012, -.088), (.012, -.078), (.0108, -.077), (.0108, .012), (.0122, .013), (.0122, .024), (.01, .027), (.004, .029), (0, .029)], .0009, 1), (x, y, 0), m, 28)
            for z in (-.083, .0185):
                torus(.0121, .0008, (x, y, z), m, seg=26, seg2=5)
            up = (.046, .046, .036)[i]
            rod((x, y, .025), (x, y, up), .0028, 'silver', seg=12)
            lathe(rounded([(0, 0), (.0085, 0), (.0095, .002), (.0085, .0045), (0, .0042)], .0008, 2), (x, y, up), 'silver', 22)
            cyl(.0068, .001, (x, y, up+.0039), 'gloss#f2ede0', seg=18, b=0)
            if i < 2:
                for z in (-.018, -.05):
                    rod((x, y-.0095, z), (x, y-.0195, z), .0058, m, seg=14)
        tube([(.02, .035, -.02), (.05, .035, -.02), (.062, .035, -.03), (.05, .035, -.044), (.02, .035, -.044)], .0052, m, 12, 4)  # valve slides
        tube([(.011, .02, -.03), (-.018, .012, -.03), (-.022, .01, -.042), (-.018, .012, -.054), (.011, .02, -.054)], .0052, m, 12, 4)
        tube([(.011, -.03, -.022), (.011, -.085, -.022), (.011, -.1, -.034), (.011, -.085, -.048), (.011, -.03, -.048)], .0052, m, 12, 4)
        torus(.0115, .0022, (.011, -.062, -.005), m, axis='x', seg=22, seg2=7)
        torus(.0105, .0022, (.05, .035, -.004), m, axis='y', seg=22, seg2=7, arc_=360)
        tube([(.0, .062, .006), (-.002, .078, .012), (-.004, .09, .024), (-.002, .084, .036)], [.0035, .003, .003, .0025], m, 9, 4, flat=.6)
        rod((.022, -.176, -.036), (.022, -.19, -.045), .003, m, seg=10)
        box(.005, .02, .003, (.022, -.176, -.052), 'silver', (25, 0, 0), c=True, b=.001)
    # stand: folding feet, post and a padded cone in the bell
    lathe(rounded([(0, .012), (.017, .012), (.017, .034), (.009, .042), (.009, .06), (0, .06)], .002, 2), (0, -.03, 0), 'black', 18)
    for i in range(3):
        a = i*TAU/3+math.pi/2+math.pi
        tube([(.01*math.cos(a), -.03+.01*math.sin(a), .024), (.09*math.cos(a), -.03+.09*math.sin(a), .017), (.13*math.cos(a), -.03+.13*math.sin(a), .006)], .0055, 'black', 10, 4, flat=1.4)
        dot(.0085, (.13*math.cos(a), -.03+.13*math.sin(a), .0075), 'rubber')
    rod((0, -.03, .05), (0, -.03, .128), .006, 'steel', seg=12)
    tube([(0, .05, .147), (0, .02, .137), (0, -.03, .131), (0, -.08, .135), (0, -.1, .143)], .0055, 'rubber', 10, 4)


@asset('play', 'djembe-drum', MUS, 'music instrument percussion african')
def _():
    p = spline([(.108, .0), (.118, .004), (.12, .012), (.112, .05), (.094, .12), (.08, .2), (.078, .25), (.09, .31), (.124, .39), (.155, .46), (.168, .53), (.165, .592)], 6)
    lathe(p.tolist()+[(a-.013, b) for a, b in p[::-4]]+[(.108, 0)], m='wood~.4#6d3a1c', seg=24, soft=60)
    R = lambda z: float(np.interp(z, p[:, 1], p[:, 0]))
    # goatskin: worn centre, tucked under the rings
    q = lathe(rounded([(.17, .545), (.1725, .575), (.1665, .597), (.15, .601), (.12, .602), (.08, .6025), (.04, .603), (0, .603)], .003, 2), m='skin~2#e8d2a8', seg=28, soft=70)
    paint(q, lambda V: mix(mix('#c89a62', '#ecdcb8', step(np.hypot(V[:, 0], V[:, 1]), .02, .11)), '#a87a48', (np.hypot(V[:, 0], V[:, 1]) > .158)*.5+.25*(waves(V+3, 22, 5) > .5)))
    for z, r in ((.572, .1755), (.548, .1755), (.33, .101)):
        torus(r, .0052, (0, 0, z), 'blackiron', seg=24, seg2=8)
        for k in range(24):  # cloth wound round the rings
            a = k*TAU/24
            torus(.0068, .0022, (r*math.cos(a), r*math.sin(a), z), 'cloth#2f6f5a' if k % 2 else 'cloth#c8452a', rot=(90, 0, math.degrees(a)), seg=9, seg2=5)
    n = 24
    for k in range(n):  # verticals: rope running over the shell from crown ring to the lower ring
        a, b = k*TAU/n, (k+.5)*TAU/n
        for u, v in ((a, b), (b, a+TAU/n)):
            P = []
            for t in np.linspace(0, 1, 7):
                z = .553-.218*t if u is a or u == a else .335+.218*t
                g = u+(v-u)*t
                r = R(z)+.0058
                P.append((r*math.cos(g), r*math.sin(g), z))
            tube(P, .0027, 'rope#e4dcc8', 6, 0)
    for i in range(3):  # knotted rows
        z = .37+i*.022
        P = [((R(z)+.0085)*math.cos(t), (R(z)+.0085)*math.sin(t), z+.006*math.sin(t*n)) for t in np.linspace(0, TAU, n*4, endpoint=False)]
        tube(P, .003, 'rope#e4dcc8', 6, 0, True)
    tube([(.17, -.02, .56), (.2, -.03, .5), (.19, -.05, .42), (.155, -.06, .36), (.16, -.06, .31), (.17, -.065, .27)], .0032, 'rope#e4dcc8', 7, 6)
    # carving on the foot: diamonds, bands and studs
    for z in (.03, .065, .165, .185):
        torus(R(z)+.0005, .0028, (0, 0, z), 'wood~.4#4a2410', seg=24, seg2=6)
    for k in range(12):
        a = math.degrees(k*TAU/12)
        z = .115
        with at(rot=(0, 0, a)):
            with at(0, -R(z)-.0005, z, (-13, 0, 0)):
                slab([(0, -.034), (.019, 0), (0, .034), (-.019, 0)], .005, .0018, m='paint#e0b050' if k % 2 else 'paint#c8502a', n=2)
                slab([(0, -.018), (.01, 0), (0, .018), (-.01, 0)], .0085, .0018, m='wood~.4#4a2410', n=2)
        with at(rot=(0, 0, a+15)):
            dot(.006, (0, -R(.048)-.001, .048), 'brass', (1, .6, 1))
            dot(.006, (0, -R(.21)-.001, .21), 'brass', (1, .6, 1))


@asset('play', 'dj-turntable-mixer', MUS+' party-minigames', 'music deck club')
def _():
    k = 'plastic#25272b'
    for s in sides():
        with at(s*.415, 0, 0):
            for x in sides():
                for y in sides():
                    lathe(rounded([(0, 0), (.022, 0), (.026, .01), (.022, .022), (0, .022)], .003, 2), (x*.16, y*.145, 0), 'rubber', 20)
            rbox(.42, .37, .05, (0, 0, .02), k, .006, .014)
            rbox(.418, .368, .018, (0, 0, .068), 'steel#c3c8cc', .004, .013)
            with at(0, 0, .086):
                lathe(rounded([(.0, .0), (.158, 0), (.158, .004), (0, .004)], .001, 1), (-.035, 0, 0), 'black', 44)
                with node('record_left' if s < 0 else 'record_right', -.035, 0, .003):
                    lathe(rounded([(0, 0), (.152, 0), (.156, .003), (.156, .013), (.152, .016), (0, .016)], .001, 1), m='steel', seg=40)
                    for r in range(2):  # strobe dots
                        for i in range(48):
                            a = i*TAU/48
                            box(.0014, .005, .0036, (.1562*math.cos(a), .1562*math.sin(a), .0055+r*.0055), 'white', (0, 0, math.degrees(a)), c=True, b=0)
                    p = [(.0036, .0185), (.05, .0185)]
                    for i in range(11):
                        r = .053+i*.0083
                        p += [(r, .0193), (r+.0074, .0186)]
                    lathe(p+[(.1475, .019), (.1495, .0185), (.15, .0175), (.149, .0165)], m='gloss#121214', seg=40, soft=20)
                    c = 'paint#e0592a' if s < 0 else 'paint#2fa0a8'
                    cyl(.049, .001, (0, 0, .0184), c, seg=36, b=0)
                    for r in (.045, .02):
                        torus(r, .0006, (0, 0, .0194), 'white', seg=32, seg2=4)
                    with at(0, .025, .0195, (-90, 0, 0)):
                        text('BASS' if s < 0 else 'FUNK', .01, m='white', t=.0006)
                    box(.05, .003, .0006, (0, -.024, .0196), 'white', b=0)
                    lathe([(0, .012), (.0033, .012), (.0033, .029), (.002, .032), (0, .0325)], m='chrome', seg=14)
                # tonearm: S pipe, gimbal, counterweight, headshell
                with at(.152, .105, 0):
                    lathe(rounded([(0, 0), (.036, 0), (.036, .008), (.033, .011), (.02, .012), (.02, .024), (0, .024)], .002, 2), m=k, seg=34)
                    torus(.034, .0012, (0, 0, .011), 'chrome', seg=34, seg2=6)
                    torus(.016, .003, (0, 0, .036), 'chrome', axis='y', seg=22, seg2=8)
                    lathe(rounded([(0, 0), (.016, 0), (.017, .004), (.017, .022), (.015, .026), (0, .026)], .002, 2), (0, .028, .038), 'steel', 28, (-90, 0, 0), flute=(14, .03))
                    rod((0, -.01, .038), (0, .04, .038), .0045, 'chrome', seg=12)
                    tube([(0, 0, .038), (0, -.08, .036), (-.004, -.13, .034), (-.03, -.17, .031), (-.046, -.19, .029)], .0045, 'chrome', 13, 6)
                    with at(-.055, -.205, .0265, (0, 0, -32)):
                        slab(rounded([(-.008, -.022), (.008, -.022), (.0095, .012), (-.0095, .012)], .003, 2, True), .004, .001, (0, 0, 0), 'chrome', 'xy', n=1)
                        box(.013, .022, .007, (0, -.006, -.0055), 'black', b=.0015)
                        tube([(.008, -.016, .002), (.016, -.02, .003), (.022, -.018, .008)], .0012, 'chrome', 7, 3)
                box(.012, .125, .002, (.177, -.095, 0), 'black', b=0)  # pitch slider and controls
                for i in range(11):
                    box(.004, .0008, .0004, (.1665, -.15+i*.011, .0), 'black', b=0)
                rbox(.024, .012, .01, (.177, -.085, .0015), 'black', .002, .003)
                box(.022, .0012, .0006, (.177, -.085, .0115), 'white', b=0)
                slab(rrect(.042, .03, .004, 3), .006, .0015, (-.18, -.16, 0), k, 'xy', n=1)
                text('PLAY', .006, (-.18, -.165, .0062), 'white', (-90, 0, 0), t=.0005, w=.001)
                for i in range(2):
                    slab(rrect(.02, .012, .002, 2), .004, .001, (-.14+i*.026, -.17, 0), k, 'xy', n=1)
                    dot(.0018, (-.14+i*.026, -.158, .001), 'glow#ff4030*1.4' if i else 'glow#4cff8a*1.4', sub=1)
                knob((-.182, .165, 0), .011, .014, 'chrome', (0, 0, 0))
    # mixer
    rbox(.31, .37, .07, (0, 0, .01), k, .006, .012)
    slab(rrect(.3, .36, .01, 3), .004, .0015, (0, 0, .0795), 'steel#3a3e44', 'xy', n=1)
    with at(0, 0, .0835):
        for i in range(4):
            x = -.105+i*.07
            for j in range(4):
                knob((x-.008, .155-j*.036, 0), .0085, .013, ('paint#e0592a', 'black', 'black', 'paint#2fa0a8')[j], (0, 0, 0))
                for q in range(7):
                    a = math.radians(210-q*40)
                    box(.0008, .003, .0004, (x-.008+.0145*math.cos(a), .155-j*.036+.0145*math.sin(a), 0), 'white', (0, 0, math.degrees(a)+90), c=True, b=0)
            box(.004, .085, .0006, (x-.008, -.045, 0), 'black', b=0)
            for q in range(9):
                box(.012 if q % 4 == 0 else .007, .0008, .0004, (x-.008, -.082+q*.0093, 0), 'white', b=0)
            z = -.075+(.03, .055, .02, .045)[i]
            rbox(.018, .013, .011, (x-.008, z, .001), 'steel', .002, .003)
            box(.016, .0014, .0006, (x-.008, z, .012), 'black', b=0)
            for q in range(10):
                box(.007, .0042, .0016, (x+.016, -.08+q*.0062, 0), 'glow'+('#4cff7a*1.3' if q < 6 else '#ffb03a*1.3' if q < 8 else '#ff4030*1.3') if q < (7, 9, 5, 8)[i] else 'black', b=0)
            slab(rrect(.018, .008, .002, 2), .004, .001, (x-.008, -.105, 0), 'glow#58c8ff*.9' if i in (0, 3) else 'plastic#d8dcdf', 'xy', n=1)
        box(.16, .0045, .0008, (0, -.145, 0), 'black', b=0)
        for q in range(11):
            box(.0008, .012, .0004, (-.075+q*.015, -.145, 0), 'white', b=0)
        rbox(.014, .024, .012, (.022, -.145, .001), 'white', .002, .003)
        text('MIX', .012, (.125, -.155, .0), 'white', (-90, 0, 0), t=.0005, w=.0018)
    # cables
    for s in sides():
        tube([(s*.3, .185, .05), (s*.3, .23, .03), (s*.24, .25, .006), (s*.14, .23, .006), (s*.1, .185, .045)], .0035, 'rubber', 8, 6)


@asset('play', 'microphone-stand', MUS, 'music stage singer')
def _():
    lathe(rounded([(0, .004), (.13, .004), (.14, .009), (.138, .02), (.06, .03), (.028, .036), (.022, .05), (0, .05)], .004, 3), m='blackiron', seg=44)
    torus(.134, .005, (0, 0, .006), 'rubber', seg=44, seg2=7)
    cyl(.0125, .86, (0, 0, .04), 'black', seg=20)
    lathe(rounded([(0, .86), (.0165, .86), (.019, .87), (.019, .92), (.0165, .93), (.0135, .945), (0, .945)], .002, 2), m='black', seg=30, flute=(15, .06))
    torus(.0155, .0012, (0, 0, .857), 'chrome', seg=24, seg2=6)
    cyl(.0085, .53, (0, 0, .93), 'chrome', seg=18)
    lathe(rounded([(0, 1.445), (.012, 1.445), (.012, 1.462), (.0085, 1.468), (0, 1.468)], .001, 1), m='brass', seg=18)
    # pivoting clip
    for s in sides():
        slab(rrect(.018, .034, .008, 4, 0, .008), .004, .001, (s*.0075, 0, 1.475), 'black', 'yz', n=1)
    rod((-.013, 0, 1.488), (.013, 0, 1.488), .0035, 'steel', seg=12)
    knob((.013, 0, 1.488), .008, .009, 'black', (0, 90, 0))
    with at(0, -.006, 1.505, (56, 0, 0)):
        a = np.linspace(math.radians(-60), math.radians(240), 20)
        q = np.vstack([np.c_[.0205*np.cos(a), .0205*np.sin(a)], np.c_[.0165*np.cos(a), .0165*np.sin(a)][::-1]])
        extr(q, .055, (0, 0, -.035), 'black', 'xy', b=.0008)
        lathe(rounded([(0, -.12), (.0105, -.12), (.0115, -.112), (.0125, -.05), (.0155, .01), (.0195, .045), (.0205, .058), (0, .058)], .001, 1), m='metal#2c2f34', seg=32)
        lathe(rounded([(.009, -.125), (.0108, -.123), (.0108, -.115), (.009, -.113)], .001, 1), m='chrome', seg=24)
        slab(rrect(.007, .016, .002, 2, 0, .0), .003, .0008, (0, -.0165, .02), 'chrome', n=1)
        box(.004, .0025, .005, (0, -.0188, .023), 'black', c=True, b=.0006)
        torus(.0232, .0035, (0, 0, .085), 'chrome', seg=34, seg2=9)
        lathe(rounded([(.02, .056), (.0225, .058), (.0228, .064), (.021, .066)], .001, 1), m='chrome', seg=30)
        ball(.0235, (0, 0, .087), 'black', s=(1, 1, 1.05), seg=26, rows=14)
        for i in range(20):  # woven wire grille
            for d in (1, -1):
                t = np.linspace(-1.05, 1.42, 13)
                b = i*TAU/20+d*t*.75
                P = np.c_[.0248*np.cos(t)*np.cos(b), .0248*np.cos(t)*np.sin(b), .087+.026*np.sin(t)]
                tube(P, .00095, 'steel', 5, 0)
    # cable from the mic, clipped to the pole, looping on the floor
    r = np.linspace(0, 5.5*math.pi, 40)
    q = [(0, .093, 1.438), (.0, .125, 1.405), (.012, .13, 1.32), (.022, .06, 1.15), (.0165, .01, 1.0), (.018, -.004, .7), (.0175, .006, .4), (.02, .0, .16), (.06, -.01, .06), (.13, -.03, .022), (.17, -.04, .006)]
    q += [(.24-.075*math.cos(t)*(1+.03*t/6), -.03-.075*math.sin(t), .0055+.0025*(t/3)) for t in r[3:]]
    tube(q, .0036, 'rubber', 8, 3)
    for z in (1.0, .7, .4):
        torus(.0165, .0028, (.004, 0, z), 'plastic#c8302a', seg=20, seg2=6, )
    with at(q[-1][0], q[-1][1], q[-1][2], (90, 0, 12)):
        lathe(rounded([(0, 0), (.004, 0), (.006, .015), (.0095, .02), (.0095, .05), (0, .05)], .001, 1), m='chrome', seg=22)


@asset('play', 'xylophone-rainbow', MUS+' party-minigames', 'music instrument toy')
def _():
    C = ('#d8322a', '#ea6a24', '#f0a820', '#e8d832', '#6fbf3a', '#2fa88a', '#2f86d0', '#5a52c0')
    for s in sides():  # rails, end caps and felt
        slab([(-.245, s*.078-.013), (.245, s*.05-.013), (.245, s*.05+.013), (-.245, s*.078+.013)], .024, .005, (0, 0, .012), 'wood~.4#e0a55e', 'xy', n=3)
        slab([(-.232, s*.0775-.005), (.232, s*.0505-.005), (.232, s*.0505+.005), (-.232, s*.0775+.005)], .005, .0015, (0, 0, .0355), 'cloth~.3#8a2430', 'xy', n=1)
    for x, w in ((-.24, .215), (.24, .16)):
        slab(rrect(.028, w, .012, 5), .034, .006, (x, 0, .01), 'wood~.4#e0a55e', 'xy', n=3)
        for s in sides():
            lathe(rounded([(0, 0), (.011, 0), (.012, .005), (.009, .012), (0, .012)], .002, 2), (x, s*(w/2-.02), 0), 'rubber', 18)
            bolt((x, s*(w/2-.02), .0435), .0045, 'brass', (0, 0, 0), 'pan')
    for i, c in enumerate(C):
        x = -.196+i*.056
        l = .2-.011*i
        w = .045
        R = []  # bar with a crowned top and an arched underside
        for y in np.linspace(-l/2, l/2, 15):
            u = abs(y)/(l/2)
            e = .0035*max(0, (u-.94)/.06)**2
            a = .0045*math.cos(min(1, u/.55)*math.pi/2)
            q = rounded([(-w/2+e, .0405+a+e*.6), (w/2-e, .0405+a+e*.6), (w/2-e, .0535-e), (w/4, .0548-e), (0, .0552-e), (-w/4, .0548-e), (-w/2+e, .0535-e)], [.002, .002, .003, 0, 0, 0, .003], 2, True)
            R.append(np.c_[x+q[:, 0], np.full(len(q), y), q[:, 1]])
        loft(R[::-1], 'gloss'+c, soft=50)
        for s in sides():
            yy = s*(.0775-.027*(x+.232)/.464)
            lathe(rounded([(0, 0), (.0062, 0), (.0062, .0015), (.005, .004), (0, .005)], .0008, 2), (x, yy, .0545), 'chrome', 18)
            box(.0075, .0011, .0008, (x, yy, .0592), 'black', (0, 0, i*37), b=0)
        with at(x, 0, .0551, (-90, 0, 0)):
            text('CDEFGABC'[i], .016, (0, 0, -.008), 'white', t=.0008, w=.0028)
    for s in sides():  # mallets, one lying across the bars
        with at(*((-.02, -.155, .0135) if s < 0 else (.03, .012, .0695)), rot=(0, 0 if s < 0 else 0, 8 if s < 0 else -62)):
            tube([(-.13, 0, 0), (-.05, 0, 0), (.1, 0, 0)], [.0045, .0038, .0034], 'wood~.4#e2bd84', 12, 3)
            dot(.0052, (-.131, 0, 0), 'wood~.4#e2bd84')
            ball(.0135, (.105, 0, 0), 'gloss#d8322a' if s < 0 else 'gloss#2f86d0', seg=24, rows=14)
            torus(.0138, .001, (.105, 0, 0), 'white', axis='x', seg=24, seg2=5)
    # pull string
    tube([(-.254, 0, .028), (-.285, .01, .02), (-.3, -.02, .006), (-.285, -.06, .005), (-.31, -.1, .005)], .0022, 'rope#e8dcc0', 7)
    ball(.012, (-.313, -.108, .0115), 'gloss#f0a820', seg=18, rows=10)


@asset('play', 'jukebox-diner', MUS+' life-sim', 'music retro neon')
def _():
    def arch(r, z0, zc=1.06, n=22):
        return np.vstack([[(-r, z0), (r, z0)], arc(r, 0, 180, n, 0, zc)])
    slab(arch(.42, .09), .48, .03, (0, .01, 0), 'wood~.4#6a2e16', n=4)
    rbox(.88, .54, .1, (0, 0, 0), 'black', .012, .03)
    for z in (.03, .06):
        box(.884, .544, .01, (0, 0, z), 'chrome', b=.003)
    # stepped front with neon and bubble tubes
    slab(arch(.4, .11), .03, .008, (0, -.24, 0), 'chrome', n=3)
    for r, c, w in ((.366, '#ff6a1a', .021), (.318, '#ffd83a', .019), (.273, '#ff2f6a', .017)):
        P = [(-r, -.262, .16)]+[(r*math.cos(a), -.262, 1.06+r*math.sin(a)) for a in np.linspace(math.pi, 0, 26)]+[(r, -.262, .16)]
        tube(P, w, f'glow{c}*1.25', 12, 0)
        for s in sides():
            for z in (.17, .56, 1.05):
                torus(w+.002, .005, (s*r, -.262, z), 'chrome', seg=18, seg2=6)
        for a in (45, 90, 135):
            t = math.radians(a)
            torus(w+.002, .005, (r*math.cos(t), -.262, 1.06+r*math.sin(t)), 'chrome', rot=(0, -a, 0), seg=18, seg2=6)
    for s in sides():  # rising bubbles
        for i in range(16):
            dot(rand(.003, .006), (s*(.366+rand(-.008, .008)), -.281, rand(.2, 1.0)), 'glow#fff2c8*1.5', sub=1)
    # window on the record carousel
    slab(arch(.25, .93, 1.06, 18), .012, .003, (0, -.25, 0), 'black', n=1)
    slab(arch(.252, .925, 1.06, 18), .03, .006, (0, -.262, 0), 'chrome', holes=[arch(.232, .945, 1.06, 18)], n=2)
    ball(.2, (0, -.256, 1.07), 'glow#ffb060*.35', s=(1, .045, .9), seg=30, rows=10)
    rod((-.19, -.285, 1.075), (.19, -.285, 1.075), .008, 'chrome', seg=12)
    for i in range(13):
        x = -.16+i*.0267
        with at(x, -.272, 1.09, (0, 0, 14 if i != 6 else 0)):
            lathe(rounded([(0, 0), (.068, 0), (.0685, .001), (.068, .002), (0, .002)], .0004, 1), m='gloss#141416', seg=30, rot=(0, 90, 0))
            for q in (-.0006, .0022):
                cyl(.024, .0004, (q, 0, 0), ('paint#e0592a', 'paint#2fa0a8', 'paint#e8c84a', 'paint#c83a6a')[i % 4], axis='x', seg=20, b=0)
    with at(.0, -.292, 1.175):
        slab(rrect(.21, .05, .012, 5), .006, .002, (0, .004, 0), 'gloss#b0203a', n=2)
        text('HITS', .032, (0, -.0005, -.016), 'glow#ffe8a0*1.3', t=.003)
    # title strips and buttons on a sloped panel
    with at(0, -.262, .8, (-28, 0, 0)):
        rbox(.5, .05, .22, (0, 0, -.1), 'chrome', .01, .016)
        slab(rrect(.47, .115, .006, 3, 0, .045), .004, .001, (0, -.026, 0), 'glow#fff0c8*.35', n=1)
        for i in range(5):
            for j in range(4):
                x, z = -.186+i*.093, .004+j*.0265
                box(.086, .0025, .0225, (x, -.0285, z), 'paper~.15', b=0)
                box(.086, .003, .003, (x, -.0288, z+.0098), 'paint#c8302a' if (i+j) % 2 else 'paint#2a6ab0', b=0)
                for q in (.004, .016):
                    box(rand(.04, .068), .003, .0016, (x, -.0288, z+q), 'black', b=0)
        for i in range(12):
            slab(rrect(.028, .024, .005, 3), .014, .003, (-.2+i*.0364, -.03, -.05), 'white' if i % 4 else 'gloss#c8302a', n=2)
            text('ABCD12345678'[i], .011, (-.2+i*.0364, -.0375, -.0555), 'black' if i % 4 else 'white', t=.0008, w=.002)
        box(.44, .006, .004, (0, -.026, -.08), 'gloss#c8302a', b=0)
    # speaker grille
    g = np.vstack([[(-.225, .15), (.225, .15), (.225, .46)], arc(.225, 0, 180, 14, 0, .46)[1:-1]*[1, 1], [(-.225, .46)]])
    g[2:, 1] = .46+(g[2:, 1]-.46)*.55
    slab(g, .008, .002, (0, -.254, 0), 'cloth~.6#7a2f24', n=1)
    slab(inset(g, -.018), .026, .007, (0, -.26, 0), 'chrome', holes=[g], n=2)
    for i in range(-3, 4):
        x = i*.058
        top = .46+.55*math.sqrt(max(0, .225**2-x*x))
        rbox(.016, .022, top-.15, (x, -.266, .15), 'chrome', .004, .006, n=1)
    for k in range(3):
        r = .05+.045*k
        torus(r, .006, (0, -.281, .36), 'gold', axis='y', seg=36, seg2=7)
    extr(star(5, .042, .018), .012, (0, -.281, .36), 'gloss#c8302a', b=.003)
    # coin slot, side trims and back vents
    for s in sides():
        for z in (.35, .6, .85):
            slab(rrect(.34, .035, .016, 5, .0, z), .012, .004, (s*.42, 0, 0), 'chrome', 'yz', n=2)
        slab(rrect(.3, .56, .03, 5, 0, .62), .008, .003, (s*.42, 0, 0), 'wood~.4#8a4422', 'yz', n=2)
    vent(.4, .3, 8, (0, .255, .5), rot=(0, 0, 180))
    bolt((0, -.262, 1.455), .02, 'chrome', kind='pan')
