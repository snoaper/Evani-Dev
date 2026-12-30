"""Batch 4: baked goods, tabletop pieces, defence towers, insects and landforms."""
from families import *  # noqa: F401,F403

BK = FOOD+' tycoon'

# ---- baked goods
@asset('food', 'croissant-butter', BK, 'bakery pastry breakfast')
def _():
    n = 25
    P, R = [], []
    for i in range(n):
        t = -1+2*i/(n-1)
        P.append((.085*math.sin(t*1.75), .075*(1-math.cos(t*1.75))-.02, .032-.008*abs(t)))
        R.append((.034*(1-abs(t)**1.7)+.006)*(1.16-.2*((abs(t)*4.4) % 1)))
    tube(P, R, 'food#c9833a', 14, 0)
    for i in range(3, n-3, 2):
        torus(R[i]*.985, .0022, P[i], 'food#e6b468', rot=(90, 0, math.degrees(1.75*(-1+2*i/(n-1)))+90), seg=18, seg2=5)


@asset('food', 'donut-pink-sprinkles', BK+' match-3', 'bakery dessert sweet')
def _():
    torus(.036, .02, (0, 0, .02), 'food#d8a05a', seg=36, seg2=14)
    lathe([(.014, .026), (.022, .038), (.036, .0425), (.05, .037), (.0575, .024), (.054, .024), (.036, .036), (.02, .03), (.014, .026)], m='gloss#f07fa8', seg=40, flute=(9, .02))
    for i in range(46):
        a, r = rand(0, TAU), rand(.022, .05)
        z = .0425-22*(r-.036)**2
        with at(r*math.cos(a), r*math.sin(a), z, (0, 0, rand(0, 180))):
            rod((-.0028, 0, 0), (.0028, 0, 0), .0009, 'gloss'+pick('#f4e04a', '#4ab0e0', '#ffffff', '#7ad05a', '#e0503a'), seg=5)


@asset('food', 'cupcake-cherry', BK+' match-3', 'bakery dessert frosting')
def _():
    lathe([(0, 0), (.024, 0), (.034, .035), (.033, .036), (0, .034)], m='paper#c04a5a', seg=48, flute=(20, .035))
    lathe([(.032, .033), (.037, .038), (.034, .045), (0, .046)], m='food#c98a4a', seg=30)
    q = [(max(.002, .026*(1-t/5.2))*math.cos(t*TAU/1.35), max(.002, .026*(1-t/5.2))*math.sin(t*TAU/1.35), .049+.0098*t) for t in np.linspace(0, 4.3, 46)]
    tube(q, [.013, .0125, .011, .009, .004], 'gloss#f8e4ea', 10, 0)
    ball(.009, (0, 0, .101), 'gloss#c01a26'); tube([(0, 0, .108), (.004, 0, .12), (.013, 0, .128)], .0008, 'leaf#5a7a2a', 5)
    for i in range(18):
        a, t = rand(0, TAU), rand(0, 1)
        r = .036*(1-t*.8)
        ball(.0014, (r*math.cos(a), r*math.sin(a), .055+t*.034), 'gold', seg=6, rows=4)


@asset('food', 'pie-apple-lattice', BK, 'bakery dessert baked')
def _():
    lathe([(0, 0), (.095, 0), (.125, .038), (.133, .04), (.131, .044), (.12, .042), (.09, .006), (0, .006)], m='steel', seg=44)
    cyl(.114, .026, (0, 0, .012), 'food#c8842f', seg=36)
    for i in range(16):
        ball(.017, (rand(-.075, .075), rand(-.075, .075), .034), 'food#d8a04a', s=(1.2, .9, .5), seg=10, rows=6)
    for k in range(2):
        for i in range(5):
            x = (i-2)*.044
            l = math.sqrt(max(0, .115**2-x*x))
            q = [(x, y, .0445+.0032*(1 if ((j+i+k) % 2) else -1)+.006*(1-(y/.12)**2)) for j, y in enumerate(np.linspace(-l, l, 6))]
            tube(q if k else [(b, a, z) for a, b, z in q], .0085, 'food#dfab5c', 8, 3, flat=1.6)
    t = np.arange(72)*TAU/72
    tube([((.12+.003*math.cos(a*24))*math.cos(a), (.12+.003*math.cos(a*24))*math.sin(a), .045+.002*math.cos(a*24)) for a in t], .0085, 'food#d59a48', 8, 0, True)


@asset('food', 'pretzel-salted', BK, 'bakery snack')
def _():
    q = [(-.03, -.045, .012), (-.012, -.01, .02), (.03, .035, .012), (.062, .03, .012), (.066, -.01, .012), (.035, -.045, .012), (0, -.058, .012), (-.035, -.045, .012), (-.066, -.01, .012), (-.062, .03, .012), (-.03, .035, .012), (.012, -.01, .026), (.03, -.045, .014)]
    tube(q, [.0085, .009, .01, .0115, .012, .0135, .014, .0135, .012, .0115, .01, .009, .0085], 'food#a8601f', 11, 6)
    P = spline(q, 6)
    for i in range(34):
        p = P[int(rand(3, len(P)-3))]
        box(.003, .003, .0025, (p[0]+rand(-.006, .006), p[1]+rand(-.006, .006), p[2]+.0095), 'white', (rand(-20, 20), rand(-20, 20), rand(0, 90)))


@asset('food', 'baguette-basket', BK, 'bakery bread french')
def _():
    lathe([(0, 0), (.13, 0), (.15, .02), (.165, .24), (.155, .24), (.14, .025), (0, .02)], m='straw#a8743a', seg=36, flute=(18, .02))
    for z in (.02, .13, .235):
        torus(.15+.07*z, .009, (0, 0, z), 'straw#8a5a2a', seg=36, seg2=7)
    for i in range(6):
        a = i*TAU/6+.3
        r = .07 if i else 0
        x, y = r*math.cos(a), r*math.sin(a)
        with at(x, y, .04, (rand(-9, 9), rand(-9, 9), i*60)):
            tube([(0, 0, 0), (0, 0, .05), (0, 0, .25), (.005, 0, .46), (.005, 0, .5)], [.01, .03, .033, .028, .008], 'food#cf9446', 14, 3)
            for k in range(6):
                rod((-.012, -.029+.002*abs(k-2), .15+k*.055), (.014, -.027+.002*abs(k-2), .185+k*.055), .006, 'food#f0d49a', seg=6)


@asset('food', 'cinnamon-roll-iced', BK, 'bakery pastry sweet')
def _():
    t = np.linspace(0, 1, 70)
    P = [((.008+.044*q)*math.cos(q*TAU*3.1), (.008+.044*q)*math.sin(q*TAU*3.1), .019) for q in t]
    d = [(np.array(P[min(i+1, 69)])-np.array(P[max(i-1, 0)])) for i in range(70)]
    loft([[p+np.array([-v[1], v[0], 0])/np.linalg.norm(v)*s*.0066+np.array([0, 0, z]) for s, z in ((-1, -.018), (1, -.018), (1.05, .008), (.5, .017), (-.5, .017), (-1.05, .008))] for p, v in zip(np.array(P), d)], 'food#d59a52', soft=80)
    tube([(x, y, .0368) for x, y, z in P], .0028, 'food#6a3818', 5, 0)
    for i in range(3):
        y = -.03+i*.026
        l = math.sqrt(max(1e-4, .05**2-y*y))
        tube([(-l, y, .03), (-l*.4, y+.006, .0385), (l*.3, y+.002, .0385), (l, y+.012, .03)], [.003, .0045, .005, .003], 'gloss#fbf6ec', 7)


@asset('food', 'macarons-stack', BK+' match-3', 'french dessert colourful')
def _():
    for i, (x, y, z, c) in enumerate(((-.026, 0, 0, '#f2a0b4'), (.026, .002, 0, '#a8d8a0'), (0, .044, 0, '#f4d878'), (0, .016, .031, '#b8a0dc'), (.03, -.05, 0, '#8fd0d8'))):
        with at(x, y, z, (0, 0, i*50)):
            for s, zz in ((0, 0), (1, .0185)):
                lathe([(0, 0), (.02, 0), (.024, .005), (.0225, .0085), (0, .0095)] if not s else [(0, 0), (.0225, .001), (.024, .0045), (.018, .0095), (0, .0115)], (0, 0, zz), 'food'+c, 28, sm=0)
                torus(.0232, .0016, (0, 0, .0088 if not s else .0192), 'food'+c, seg=28, seg2=5)
            cyl(.0215, .0095, (0, 0, .0092), 'gloss#fbf4e4', seg=26)


@asset('food', 'gingerbread-man', BK+' virtual-pet', 'cookie christmas')
def _():
    p = spline(mirror2([(0, .0), (.012, -.004), (.03, -.002), (.034, .014), (.022, .036), (.024, .05), (.05, .052), (.06, .066), (.046, .08), (.02, .08), (.028, .1), (.022, .122), (0, .13)])[:-1], 3, True)
    with at(0, 0, .0, (-14, 0, 0)):
        extr(p, .012, m='food#b8743a', b=.004)
        q = inset(p, .0055)
        tube([(x, -.0065, z) for x, z in q], .0011, 'gloss#fbf6ec', 5, 0, True)
        for s in sides():
            ball(.003, (s*.0085, -.0065, .11), 'gloss#1c1412', seg=8, rows=6)
        tube([(-.01, -.0065, .1), (0, -.0065, .095), (.01, -.0065, .1)], .0012, 'gloss#fbf6ec', 5)
        for i, c in enumerate(('#d8302a', '#3fa84a', '#d8302a')):
            ball(.0036, (0, -.0065, .042+i*.014), 'gloss'+c, seg=10, rows=6)


@asset('food', 'waffles-syrup-plate', BK, 'breakfast dessert plate')
def _():
    lathe([(0, 0), (.07, 0), (.1, .008), (.128, .018), (.126, .022), (.07, .008), (0, .006)], m='ceramic#e8eef0', seg=44)
    for k in range(3):
        with at(rand(-.006, .006), rand(-.006, .006), .008+k*.018, (0, 0, k*23)):
            cyl(.082, .011, (0, 0, 0), 'food#c88a3c', seg=32)
            for i in range(-3, 4):
                l = math.sqrt(.08**2-(i*.021)**2)
                box(.007, 2*l, .016, (i*.021, 0, .0005), 'food#dfa450', b=.002); box(2*l, .007, .0157, (0, i*.021, .0005), 'food#dfa450', b=.002)
    box(.026, .026, .012, (.004, -.004, .062), 'food#f8e480', (0, 4, 20), b=.003)
    lathe([(0, .062), (.03, .0625), (.036, .06), (.03, .059), (0, .058)], m='liquid#8a4212', seg=26, flute=(5, .22))
    for a in (20, 140, 250):
        r = math.radians(a)
        tube([(.03*math.cos(r), .03*math.sin(r), .061), (.078*math.cos(r), .078*math.sin(r), .061), (.086*math.cos(r), .086*math.sin(r), .045), (.088*math.cos(r), .088*math.sin(r), .022)], [.008, .006, .005, .007], 'liquid#8a4212', 8)
    for x, y in ((-.06, -.065), (-.045, -.085), (-.072, -.045)):
        ball(.011, (x*1.15, y*1.1, .021), 'gloss#c82038', s=(1, 1, 1.1), seg=12, rows=8)
    ball(.009, (.085, -.06, .024), 'gloss#3a4a8a', seg=12, rows=8); ball(.009, (.07, -.078, .022), 'gloss#3a4a8a', seg=12, rows=8)


# ---- tabletop
TT = 'digital-board-game turn-based-wargame party-minigames logic-puzzle'
STA = [(0, 0), (.02, 0), (.0205, .004), (.017, .008), (.0175, .012), (.012, .017)]


@asset('play', 'chess-king-ivory', TT, 'chessman board game')
def _():
    lathe(STA+[(.0085, .045), (.0125, .05), (.0095, .054), (.014, .075), (.0135, .079), (.006, .084), (0, .085)], m='gloss#efe4c8', seg=36)
    box(.005, .004, .019, (0, 0, .083), 'gloss#efe4c8', b=.0008); box(.014, .0032, .005, (0, 0, .091), 'gloss#efe4c8', b=.0008)


@asset('play', 'chess-queen-ebony', TT, 'chessman board game')
def _():
    lathe(STA+[(.008, .042), (.012, .046), (.0085, .05), (.0145, .072), (.012, .073), (.005, .07), (0, .072)], m='gloss#2a201c', seg=36)
    for i in ring(9, .0135):
        ball(.0021, (0, 0, .0725), 'gloss#2a201c', seg=8, rows=6)
    ball(.0045, (0, 0, .076), 'gloss#2a201c', seg=14, rows=10)


@asset('play', 'chess-set-board', TT, 'chessboard complete board game')
def _():
    L, D = 'gloss#efe0bc', 'gloss#4a2f22'
    box(.46, .46, .022, m='mahogany', b=.004)
    for i in range(8):
        for j in range(8):
            box(.05, .05, .003, ((i-3.5)*.05, (j-3.5)*.05, .021), 'wood#e2c898' if (i+j) % 2 else 'wood#5a3625', b=0)
    def pc(k, x, y, m):
        with at(x, y, .024):
            b = [(0, 0), (.015, 0), (.0155, .004), (.01, .01)]
            if k == 'p':
                lathe(b+[(.005, .022), (.008, .024), (0, .026)], m=m, seg=12); ball(.0068, (0, 0, .03), m, seg=10, rows=7)
            elif k == 'r':
                lathe(b+[(.0085, .03), (.012, .033), (.012, .042), (.008, .042), (.008, .039), (0, .039)], m=m, seg=14)
            elif k == 'n':
                lathe(b+[(0, .012)], m=m, seg=14)
                extr(spline([(.009, .01), (.01, .03), (.003, .046), (-.003, .044), (-.013, .033), (-.011, .028), (-.003, .03), (-.008, .012)], 3, True), .01, m=m, plane='yz', b=.002)
            elif k == 'b':
                lathe(b+[(.006, .03), (.009, .032), (.0095, .04), (.004, .05), (.002, .055), (0, .056)], m=m, seg=14)
            else:
                lathe(b+[(.0065, .036), (.0105, .04), (.0075, .043), (.0115, .058), (.004, .062), (0, .062)], m=m, seg=16)
                if k == 'k':
                    box(.0032, .0028, .012, (0, 0, .061), m); box(.009, .0028, .003, (0, 0, .066), m)
                else:
                    ball(.004, (0, 0, .065), m, seg=8, rows=6)
    for i, k in enumerate('rnbqkbnr'):
        for y, m in ((-3.5, L), (3.5, D)):
            with at(rot=(0, 0, 0)):
                pc(k, (i-3.5)*.05, y*.05, m); pc('p', (i-3.5)*.05, (y-math.copysign(1, y))*.05, m)


@asset('play', 'checkers-stack', TT, 'draughts board game')
def _():
    for x, c, n in ((-.028, '#b8242a', 4), (.022, '#1f1e22', 3)):
        for i in range(n):
            with at(x+rand(-.002, .002), rand(-.002, .002), i*.0085):
                lathe([(0, 0), (.0185, 0), (.02, .0015), (.02, .007), (.0185, .0085), (.015, .0085), (.014, .007), (0, .007)], m='gloss'+c, seg=36); torus(.0085, .0011, (0, 0, .0072), 'gloss'+c, seg=26, seg2=5)
    with at(.06, -.022, .0055, (66, 0, 0)):
        lathe([(0, 0), (.0185, 0), (.02, .0015), (.02, .007), (.0185, .0085), (.015, .0085), (.014, .007), (0, .007)], (0, .0, 0), 'gloss#1f1e22', 36)


@asset('play', 'playing-cards-fan', 'card-and-solitaire digital-card-game party-minigames', 'poker deck casino')
def _():
    R = 'gloss#c42430'; K = 'gloss#1c1c20'
    def suit(k, x, z, r, y=-.0009):
        t = np.linspace(0, TAU, 20, endpoint=False)
        h = np.c_[16*np.sin(t)**3, 13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t)][::-1]*r/17
        if k == 0:
            extr(h, .0006, (x, y, z), R, b=0)
        elif k == 1:
            extr([(0, -r), (r*.7, 0), (0, r), (-r*.7, 0)], .0006, (x, y, z), R, b=0)
        else:
            extr(h[::-1]*[1, -1], .0006, (x, y, z+r*.1), K, b=0); extr([(-r*.35, -r), (r*.35, -r), (0, 0)], .0006, (x, y, z), K, b=0)
    for i in range(5):
        with at(0, -.0012*i, .02, (-12, (i-2)*16, 0)):
            extr(rrect(.063, .088, .004, 3, 0, .08), .0007, m='white', b=0)
            k = (2, 0, 1, 2, 0)[i]
            suit(k, 0, .083, .013)
            suit(k, -.025, .113, .0045); suit(k, .025, .047, .0045)
    with at(.0, -.07, 0, (0, 0, 12)):
        box(.063, .088, .016, m='white', b=.002); box(.057, .082, .0006, (0, 0, .016), 'gloss#2a4a9a', b=0)
        for i in range(-3, 4):
            box(.0012, .06, .0004, (i*.0085, 0, .0165), 'white', (0, 0, 30), b=0)
    box(.075, .05, .02, (0, .012, 0), 'walnut')


@asset('play', 'poker-chips-stacks', 'card-and-solitaire party-minigames tycoon', 'casino gambling')
def _():
    for x, y, c, n in ((-.045, 0, '#c42a30', 7), (0, .012, '#2a4f9a', 10), (.045, .002, '#1c1c20', 5), (-.02, -.042, '#2f8a4a', 4)):
        for i in range(n):
            with at(x+rand(-.0015, .0015), y+rand(-.0015, .0015), i*.0034, (0, 0, rand(0, 60))):
                cyl(.0195, .0032, m='plastic'+c, seg=30, b=.0004)
                for j in ring(6, .0178):
                    box(.0042, .007, .00335, (0, 0, -.00007), 'white', b=0)
        with at(x, y, n*.0034):
            torus(.0125, .0004, m='white', seg=28, seg2=4)
    with at(.03, -.05, .002, (4, 0, 20)):
        cyl(.0195, .0032, m='gloss#e0b83a', seg=30); torus(.0125, .0004, (0, 0, .0033), 'white', seg=28, seg2=4)


@asset('play', 'domino-row-falling', TT+' physics-puzzle', 'dominoes tiles')
def _():
    for i in range(8):
        a = [68, 56, 42, 27, 11, 0, 0, 0][i]
        with at(-.075+i*.0225, 0, 0, (0, a, 0)):
            with at(-.0035 if a else 0, 0, 0, (0, 0, 90)):
                box(.024, .0075, .048, (0, 0, 0), 'gloss#f2ead6', b=.0015); box(.02, .0079, .001, (0, 0, .0235), 'black', b=0)
                for z, n in ((.012, (i*2+1) % 6+1), (.036, (i*3) % 6+1)):
                    P = {1: [(0, 0)], 2: [(-1, 1), (1, -1)], 3: [(-1, 1), (0, 0), (1, -1)], 4: [(x, y) for x in (-1, 1) for y in (-1, 1)], 5: [(x, y) for x in (-1, 1) for y in (-1, 1)]+[(0, 0)], 6: [(x, y) for x in (-1, 1) for y in (-1, 0, 1)]}[n]
                    for x, y in P:
                        for s in sides():
                            cyl(.0018, .0006, (x*.0062, s*.0038, z+y*.0062), 'black', axis='y', seg=10)


@asset('play', 'meeple-family', TT, 'board game pawn wooden')
def _():
    p = spline(mirror2([(0, 0), (.0035, .006), (.013, .0), (.014, .002), (.0085, .016), (.017, .017), (.017, .021), (.0085, .027), (.0085, .032), (.0055, .038), (0, .039)])[:-1], 2, True)
    for i, (x, y, c, k) in enumerate(((-.05, 0, '#c8302a', 1.15), (-.015, .008, '#2a5fa8', 1.15), (.018, -.006, '#e0b02a', .9), (.045, .006, '#3f9a4a', .75), (.0, -.035, '#e8e2d4', .9))):
        with at(x, y, 0, (0, 0, i*17-30), k):
            extr(p, .013, m='gloss'+c, b=.0025)


@asset('play', 'hourglass-sand-timer', TT+' escape-room-and-hidden-object', 'clock time sandglass')
def _():
    for z in (0, .15):
        cyl(.045, .012, (0, 0, z), 'mahogany', seg=32)
    for i in ring(3, .038, 30):
        lathe([(0, .012), (.004, .012), (.003, .03), (.005, .081), (.003, .132), (.004, .15), (0, .15)], m='brass', seg=12, sm=2)
    lathe([(.022, .012), (.029, .02), (.03, .04), (.018, .07), (.0035, .081), (.018, .092), (.03, .122), (.029, .142), (.022, .15)], m='glass', seg=32, sm=3)
    lathe([(0, .013), (.026, .014), (.027, .026), (.012, .042), (0, .046)], m='sand', seg=26)
    lathe([(0, .084), (.004, .084), (.017, .096), (.0235, .108), (0, .103)], m='sand', seg=26); rod((0, 0, .04), (0, 0, .085), .0011, 'sand', seg=6)


@asset('play', 'roulette-wheel-casino', 'party-minigames tycoon open-world-crime-sandbox', 'gambling game')
def _():
    lathe([(0, 0), (.36, 0), (.4, .03), (.41, .1), (.38, .115), (.3, .07), (.28, .05), (0, .04)], m='gloss#5a2f1c', seg=56)
    with node('wheel', 0, 0, .055):
        for i in range(37):
            a = 360*i/37
            c = 'gloss#1f8a4a' if i == 0 else ('gloss#b8202a' if i % 2 else 'gloss#17171b')
            with at(rot=(0, 0, a)):
                w = math.pi/37
                extr([(.175*math.cos(-w), .175*math.sin(-w)), (.27*math.cos(-w), .27*math.sin(-w)), (.27*math.cos(w), .27*math.sin(w)), (.175*math.cos(w), .175*math.sin(w))], .008, m=c, plane='xy', b=0)
                box(.05, .0025, .012, (.2, .0172, .006), 'gold', b=0)
        torus(.225, .003, (0, 0, .009), 'gold', seg=56, seg2=6)
        lathe([(0, 0), (.175, .0), (.16, .02), (.04, .045), (.03, .1), (0, .105)], m='gloss#7a3f24', seg=44)
        for i in ring(4):
            rod((.02, 0, .085), (.09, 0, .085), .006, 'gold'); ball(.012, (.092, 0, .085), 'gold', seg=12, rows=8)
        ball(.02, (0, 0, .115), 'gold')
    for i in ring(8, .345, 10):
        ball(.012, (0, 0, .092), 'gold', s=(1.6, .7, .5), seg=10, rows=6)
    ball(.01, (.19, -.06, .073), 'white')


# ---- defence towers
TD = 'tower-defense base-building-rts auto-battler'


def tower_base(m='stone', r=.95, h=1.6, top=True):
    cyl(r*1.25, .16, m='stone#6f6c66', seg=8, b=.03)
    for i in range(4):
        cyl(r*(1.08-.045*i), h/4-.02, (0, 0, .16+i*h/4), m, seg=8, b=.025)
    if top:
        cyl(r*1.2, .2, (0, 0, .16+h), 'stone#6f6c66', seg=8, b=.03)
        for i in ring(8, r*1.03, 22.5):
            box(.2, .36, .26, (0, 0, .36+h), m, b=.025)
    return .36+h


@asset('military', 'tower-archer-outpost', TD, 'defence fortification bow')
def _():
    z = tower_base('stone#a39e8e')
    for i in ring(4, .8, 45):
        rod((0, 0, z), (0, 0, z+1.35), .06, 'walnut')
    lathe([(1.2, 0), (0, 1.0), (0, .92), (1.1, -.02), (1.2, 0)], (0, 0, z+1.3), 'tile#7a3a2a', 8, soft=10)
    rod((0, 0, z+2.2), (0, 0, z+2.9), .025, 'walnut'); sheet(lambda u, v: (.02+.6*u, .05*math.sin(u*6), z+2.55+.3*v*(1-u*.6)), 8, 2, 'cloth#2f7a4a', .01)
    with node('bow', 0, -.25, z+.55):
        box(.09, .9, .08, (0, 0, -.04), 'walnut'); tube([(-.6, .05, .04), (-.35, -.3, .04), (0, -.42, .04), (.35, -.3, .04), (.6, .05, .04)], [.02, .035, .045, .035, .02], 'mahogany', 8)
        tube([(-.6, .05, .04), (0, .32, .06), (.6, .05, .04)], .008, 'rope', 5, 0); rod((0, .32, .07), (0, -.75, .07), .014, 'pine'); lathe([(.035, 0), (0, .12)], (0, -.75, .07), 'steel', 4, (90, 0, 0))


@asset('military', 'tower-cannon-bastion', TD+' artillery', 'defence fortification gun')
def _():
    z = tower_base('stone#8a8d92', 1.05, 1.2)
    with node('cannon', 0, 0, z+.1):
        cyl(.5, .1, (0, 0, -.1), 'walnut')
        for s in sides():
            extr([(-.4, 0), (.5, 0), (.42, .4), (-.1, .5)], .1, (s*.26, 0, 0), 'walnut', 'yz')
        lathe([(0, -.62), (.1, -.6), (.16, -.5), (.24, -.45), (.23, .1), (.19, .7), (.24, .72), (.24, .85), (.14, .85), (.13, .5), (0, .5)], (0, 0, .45), 'blackiron', 28, (82, 0, 0)); cyl(.05, .66, (0, 0, .45), 'iron', axis='x')
    for x, y, zz in ((.62, .5, 0), (.4, .68, 0), (.52, .6, .17)):
        ball(.11, (x, y, z+.11+zz), 'blackiron', seg=14, rows=10)
    lathe([(0, 0), (.14, 0), (.18, .2), (.14, .4), (0, .4)], (-.55, .55, z), 'oak', 14, sm=2)


@asset('military', 'tower-mage-crystal', TD+' deckbuilder-roguelike', 'defence magic arcane')
def _():
    z = tower_base('stone#6a6488', .8, 2.0, False)
    lathe([(0, 0), (.85, 0), (1.05, .16), (.95, .22), (0, .22)], (0, 0, z-.2), 'stone#4a4668', 8)
    for i in ring(4, .82, 45):
        extr([(-.1, 0), (.16, 0), (.2, .7), (-.1, 1.35), (-.24, 1.5), (.0, .8)], .16, (0, 0, z), 'stone#4a4668', b=.02); cyl(.05, .02, (.18, 0, z+.4), 'glow#b07aff*1.5', axis='x', seg=12)
    with node('crystal', 0, 0, z+1.05):
        hull([(x*.34, y*.34, 0) for x, y in ((1, 0), (.5, .86), (-.5, .86), (-1, 0), (-.5, -.86), (.5, -.86))]+[(0, 0, .85), (0, 0, -.65)], 'gem#9a5aff')
        for i in ring(3, .62, 15):
            crystal(.07, .28, (0, 0, -.1), 'gem#c89aff', (0, 18, 0))
    for k in range(3):
        for i in ring(4, 0, 22.5+45*(k % 2)):
            box(.03, .16, .26, (.86*(1.04-.045*(k+1))*.93, 0, .55+k*.5), 'glow#b07aff*1.2')


@asset('military', 'tower-frost-spire', TD, 'defence magic ice')
def _():
    cyl(1.15, .16, m='stone#6f7a88', seg=8, b=.03)
    lathe([(0, 0), (.85, 0), (.6, .9), (.5, 1.6), (.7, 1.8), (.7, 1.95), (0, 1.95)], (0, 0, .16), 'stone#8fa0b0', 8, soft=10)
    for i in range(16):
        a = i*2.4
        crystal(rand(.1, .16), rand(.5, 1.0), (.72*math.cos(a), .72*math.sin(a), .1), pick('gem#8fd8f4', 'gem#b8ecfa'), (-24*math.sin(a), 24*math.cos(a), 0))
    with at(0, 0, 2.0):
        crystal(.3, 1.6, (0, 0, 0), 'gem#6fc8f0')
        for i in ring(6, .25):
            crystal(.14, rand(.6, .95), (0, 0, 0), 'gem#a8e4f8', (0, 26, 0))
    for i in range(9):
        a = i*.7
        ball(.2, (1.02*math.cos(a), 1.02*math.sin(a), .16), 'snow', s=(1.3, 1, .35), seg=12, rows=6)


@asset('military', 'tower-flame-brazier', TD, 'defence fire')
def _():
    z = tower_base('stone#7a5a4c', .8, 1.5, False)
    for i in ring(8, .9, 22.5):
        extr([(-.05, 0), (.08, 0), (.24, .5), (.1, .95), (.12, .5)], .12, (0, 0, z-.3), 'blackiron')
    lathe([(0, 0), (.4, .0), (.8, .35), (.88, .55), (.8, .55), (.7, .4), (0, .2)], (0, 0, z-.1), 'blackiron', 24)
    cyl(.72, .05, (0, 0, z+.3), 'glow#ff6a1f*1.3', seg=24)
    for i in range(10):
        rock(.24, .2, .16, (rand(-.45, .45), rand(-.45, .45), z+.32), 'stone#2a2422', (0, 0, i*40), sub=1)
    flame(1.7, .5, (0, 0, z+.3), 8)
    for i in ring(4, .78, 0):
        ball(.13, (0, 0, 1.0), 'gold', s=(.6, 1, 1.1)); box(.1, .3, .04, (.04, 0, .8), 'gold')


@asset('military', 'tower-tesla-coil', TD+' factory-automation', 'defence electric lightning')
def _():
    cyl(1.1, .2, m='gunmetal', seg=8, b=.03); box(1.1, 1.1, .5, (0, 0, .2), 'paint#c08a2a', b=.06)
    for i in ring(4, .55, 0):
        for k in range(4):
            box(.03, .7, .05, (0, 0, .28+k*.1), 'black')
    cyl(.26, 2.0, (0, 0, .7), 'ceramic#e0d8c8', seg=24)
    tube([(.3*math.cos(t), .3*math.sin(t), .8+1.7*t/88) for t in np.linspace(0, 88, 200)], .035, 'copper', 6, 0)
    lathe([(0, 0), (.4, 0), (.42, .06), (0, .1)], (0, 0, 2.65), 'gunmetal', 24); torus(.5, .17, (0, 0, 2.95), 'chrome', seg=36, seg2=14); ball(.3, (0, 0, 3.0), 'chrome', s=(1, 1, .8))
    for i in range(5):
        a = i*1.3
        d = np.array([math.cos(a), math.sin(a), 0])
        q = [d*.62+[0, 0, 3.0]]
        for k in range(5):
            q.append(q[-1]+d*.17+S.rng.normal(0, .1, 3))
        tube(q, [.022, .014, .004], 'glow#8fd8ff*1.8', 5, 0)
    for s in sides():
        tube([(s*.5, .3, .5), (s*.8, .5, .6), (s*.95, .6, .2)], .05, 'rubber', 8)


@asset('military', 'tower-ballista-siege', TD+' grand-strategy', 'defence wooden bolt')
def _():
    for x in sides():
        for y in sides():
            beam((x*.95, y*.95, 0), (x*.7, y*.7, 2.2), .18, .18, 'walnut')
    for f in range(4):
        with at(rot=(0, 0, f*90)):
            beam((-.88, -.9, .3), (.72, -.75, 1.9), .1, .06, 'oak'); beam((.88, -.92, .3), (-.72, -.77, 1.9), .1, .06, 'oak'); box(1.75, .1, .14, (0, -.8, 1.05), 'walnut')
    planks(1.9, 1.9, .12, 8, (0, 0, 2.2), 'oak')
    with node('ballista', 0, 0, 2.32):
        cyl(.35, .3, m='walnut'); box(.26, 2.0, .16, (0, 0, .4), 'oak'); box(1.0, .2, .4, (0, -.6, .32), 'walnut')
        for s in sides():
            cyl(.1, .5, (s*.38, -.6, .27), 'rope'); beam((s*.38, -.6, .52), (s*1.15, -.2, .52), .1, .08, 'mahogany'); rod((s*1.13, -.2, .52), (0, .65, .6), .015, 'rope', seg=5)
        rod((0, .65, .62), (0, -1.2, .62), .035, 'pine'); lathe([(.09, 0), (0, .3)], (0, -1.15, .62), 'steel', 4, (90, 0, 0))
        for k in ring(3, 0, 90, 'y'):
            box(.16, .3, .012, (.1, .5, .615), 'paper#c8302a', b=0)
        cartwheel(.22, .05, (.22, .8, .45)); cartwheel(.22, .05, (-.22, .8, .45))


@asset('military', 'tower-poison-totem', TD+' survivors-like', 'defence jungle voodoo')
def _():
    lathe([(0, 0), (1.0, 0), (.95, .15), (.7, .25), (0, .25)], m='soil', seg=20)
    for k, (c, z) in enumerate((('wood#7a4f2f', .2), ('wood#8f6a3a', 1.1), ('wood#6a4528', 2.0))):
        cyl(.52-.04*k, .88, (0, 0, z), c, seg=14, b=.05)
        for s in sides():
            ball(.13, (s*.2, -.46+.04*k, z+.58), 'paint#e8e0c0', s=(1, .5, 1.2), seg=14, rows=9); ball(.07, (s*.2, -.525+.04*k, z+.57), 'glow#8aff3a*1.4', s=(1, .5, 1), seg=10, rows=7)
            beam((s*.06, -.5+.04*k, z+.72), (s*.38, -.42+.04*k, z+.84), .09, .07, 'paint#c8442a', (0, 1, 0))
        box(.46, .16, .2, (0, -.45+.04*k, z+.16), 'black', b=.04)
        for i in range(5):
            lathe([(.045, 0), (0, .12)], (-.17+i*.085, -.5+.04*k, z+.36), 'bone', 6, (180, 0, 0))
    for s in sides():
        beam((s*.4, 0, 2.3), (s*1.15, 0, 2.75), .3, .06, 'wood#8f6a3a', (0, 1, 0))
        for i in range(4):
            leaf(.5, .13, (s*(.55+i*.18), 0, 2.5+i*.1), 'leaf'+pick('#5fa03a', '#8ac04a'), (0, 40, 0 if s > 0 else 180), t=.006)
    lathe([(0, 0), (.4, 0), (.55, .25), (.48, .27), (0, .15)], (0, 0, 2.88), 'stone#4a4a40', 18); cyl(.46, .03, (0, 0, 3.07), 'glow#7ae02a*1.1', seg=20)
    for i in range(6):
        ball(rand(.05, .13), (rand(-.28, .28), rand(-.28, .28), 3.1+rand(0, .2)), 'gem#9af04a', seg=12, rows=8)


@asset('military', 'tower-gatling-modern', TD+' cover-shooter', 'defence machine gun steel')
def _():
    extr(circ(1.1, 6), .25, m='concrete', plane='xy', b=.03)
    for i in ring(3, .75, 30):
        beam((0, 0, .2), (-.45, 0, 2.0), .16, .16, 'gunmetal', (0, 1, 0)); beam((.02, 0, .5), (-.75, 0, 1.0), .08, .08, 'darksteel', (0, 1, 0))
    cyl(.5, .2, (0, 0, 1.95), 'gunmetal')
    with node('turret', 0, 0, 2.2):
        box(.95, 1.1, .6, (0, .1, 0), 'paint#5a6a4a', b=.08); box(.7, .3, .4, (0, -.5, .1), 'paint#5a6a4a', b=.06)
        for s in sides():
            for i in ring(6, .09, 0, 'y'):
                cyl(.028, 1.0, (s*.3, -1.05, .3), 'darksteel', axis='y', seg=8)
            for y in (-.75, -1.45):
                cyl(.14, .06, (s*.3, y, .3), 'gunmetal', axis='y')
            box(.3, .5, .45, (s*.63, .15, .02), 'gunmetal', b=.04)
        cyl(.13, .2, (0, -.15, .6), 'gunmetal'); ball(.12, (0, -.15, .85), 'glow#ff4030*1.2')


@asset('military', 'tower-watch-beacon', TD+' stealth-action rally-and-off-road', 'defence signal lookout')
def _():
    lathe([(0, 0), (1.05, 0), (1.0, .2), (.72, .6), (.6, 3.4), (.95, 3.75), (.95, 3.95), (0, 3.95)], m='brick#9a7a62', seg=16)
    for i in ring(12, .87):
        box(.16, .26, .3, (0, 0, 3.95), 'stone', b=.02)
    for z, a in ((1.3, 0), (2.3, 60), (1.8, 200), (2.9, 270)):
        with at(rot=(0, 0, a)):
            box(.18, .1, .5, (0, -.64+.028*z, z), 'black', b=.01)
    for i in ring(4, .6, 45):
        rod((0, 0, 3.95), (0, 0, 5.1), .05, 'walnut')
    hip(1.7, 1.7, .9, (0, 0, 5.1), 'tile#3f5a7a', .1); lathe([(0, 0), (.3, 0), (.42, .25), (.36, .25), (0, .12)], (0, 0, 4.0), 'blackiron', 16); flame(.75, .22, (0, 0, 4.15), 5)
    door(.7, 1.4, (0, -1.0, 0), t=.4, panels=1)


# ---- insects
IN = 'open-world-adventure monster-collector walking-sim'


def insect(parts, legs=None, m='gloss', lm=None, lr=.02, k=.02, res=44):
    sdf(parts, k, res, m)
    for x, y, z, a, l, h in legs or ():
        for s in sides():
            r = math.radians(a)
            d = np.array([s*math.cos(r), math.sin(r), 0])
            p = np.array([s*x, y, z])
            tube([p, p+d*l*.45+[0, 0, h], p+d*l*.85+[0, 0, -z*.6], p+d*l+[0, 0, -z+lr*.5]], [lr, lr*.9, lr*.6, lr*.4], lm, 7, 2)


@asset('creatures', 'ladybird-red', IN+' virtual-pet', 'insect bug beetle garden')
def _():
    insect([((0, -.32, .2), None, (.16, .13, .12), 0, '#1a1a1e'), ((0, -.02, .16), None, (.3, .36, .1), 0, '#1a1a1e')], [(.18, y, .14, a, .3, .06) for y, a in ((-.18, -35), (0, 5), (.16, 40))], lm='gloss#1a1a1e')
    for s in sides():
        ball(.34, (s*.006, .02, .15), 'gloss#d02a22', s=(1, 1.12, .82), seg=28, rows=16, lo=0)
        for a, e in ((30, 62), (75, 48), (110, 25), (140, 58), (35, 25)):
            t, p = math.radians(a-90), math.radians(e)
            n = np.array([s*math.cos(p)*abs(math.cos(t)), 1.12*math.cos(p)*math.sin(t), .82*math.sin(p)])
            ball(.052, tuple(n*.335+[0, .02, .15]), 'gloss#1a1a1e', s=(1, 1, .5), rot=(0, s*(90-e), 0), seg=12, rows=7)
        ball(.035, (s*.1, -.42, .24), 'white', seg=10, rows=7); ball(.018, (s*.105, -.45, .245), 'black', seg=8, rows=6)
        tube([(s*.05, -.42, .28), (s*.1, -.52, .37), (s*.16, -.56, .36)], [.01, .008, .015], 'gloss#1a1a1e', 6)
    box(.012, .7, .012, (0, .03, .425), 'gloss#1a1a1e')


@asset('creatures', 'honey-bee', IN+' farming-sim', 'insect bug flying')
def _():
    insect([((0, -.3, .4), None, (.13, .11, .13), 0, '#2a1c14'), ((0, -.08, .42), None, (.16, .17, .16), 0, '#c8902a')], [(.08, y, .32, a, .24, .02) for y, a in ((-.16, -40), (-.06, 0), (.04, 40))], 'fur', 'gloss#1f1612', .014)
    for i in range(6):
        y = .1+i*.07
        r = (.13, .165, .175, .16, .125, .07)[i]
        ball(r, (0, y, .4-.012*i), 'fur#e8aa2a' if i % 2 == 0 else 'fur#241812', s=(1, .42, .95), seg=20, rows=12)
    lathe([(.02, 0), (0, .09)], (0, .5, .33), 'gloss#1f1612', 8, (-100, 0, 0))
    for s in sides():
        ball(.07, (s*.095, -.34, .43), 'gloss#15100d', s=(.7, .9, 1.2), seg=12, rows=9); tube([(s*.04, -.38, .48), (s*.07, -.46, .56), (s*.09, -.55, .53)], .01, 'gloss#1f1612', 6)
        for l, w, a, y in ((.5, .2, 22, -.08), (.34, .15, 46, .03)):
            leaf(l, w, (s*.07, y, .56), 'glass#dcecf4', (0, -24, a if s > 0 else 180-a), t=.004, droop=.1, fold=.05, shape=.65)


@asset('creatures', 'butterfly-monarch', IN, 'insect bug flying garden')
def _():
    with at(0, 0, .28):
        tube([(0, -.16, .02), (0, -.05, .03), (0, .06, .01), (0, .22, -.03)], [.03, .034, .024, .012], 'fur#1f1a18', 10, 4); ball(.034, (0, -.18, .03), 'fur#1f1a18')
        for s in sides():
            tube([(s*.015, -.2, .05), (s*.06, -.31, .11), (s*.09, -.37, .11)], [.004, .003, .008], 'black', 5)
            with node('wing_l' if s > 0 else 'wing_r', s*.015, 0, .03, (0, -s*28, 0)):
                for P, o in (([(0, -.06), (.2, -.3), (.42, -.36), (.45, -.25), (.32, -.05), (.05, .02)], .0), ([(0, .0), (.2, -.03), (.36, .08), (.33, .24), (.18, .3), (.05, .14)], .004)):
                    q = spline(P, 4, True)*[s, 1]
                    q = q if area2(q) > 0 else q[::-1]
                    extr(q, .006, (0, 0, -o), 'cloth#1c1715', 'xy', b=0)
                    c = q.mean(0)
                    for i in range(5):
                        a = np.array(P[0], float)*[s, 1]
                        e = [spline(P, 4, True)[int((.16+.165*i)*len(q))+k*2-1]*[s, 1] for k in range(2)]
                        t = np.array([a+(e[0]-a)*.25, a+(e[0]-a)*.82, a+(e[1]-a)*.82])
                        t = t if area2(t) > 0 else t[::-1]
                        extr(t, .009, (0, 0, -o-.0015), 'cloth#e8812a', 'xy', b=0)
                    for i in range(2, len(q), 2):
                        p = c+(q[i]-c)*.93
                        cyl(.007, .012, (p[0], p[1], -o-.003), 'white', seg=8)


@asset('creatures', 'ant-soldier', IN+' colony-sim', 'insect bug')
def _():
    c = '#7a2f1c'
    insect([((0, -.42, .3), None, (.15, .15, .12), 0, c), ((0, -.2, .28), (0, -.02, .26), .07, .06, c), ((0, .08, .25), None, (.04, .04, .05), 0, c), ((0, .32, .27), None, (.16, .24, .15), 0, '#5a2014')], [(.05, y, .26, a, .42, .12) for y, a in ((-.2, -38), (-.1, 0), (0, 36))], lm='gloss'+c, lr=.018, k=.015, res=56)
    for s in sides():
        ball(.03, (s*.11, -.47, .36), 'gloss#120c0a', seg=10, rows=7); tube([(s*.05, -.54, .35), (s*.13, -.66, .48), (s*.17, -.84, .42)], [.011, .01, .008], 'gloss'+c, 6, 0)
        tube([(s*.06, -.55, .26), (s*.12, -.66, .25), (s*.03, -.74, .25)], [.024, .02, .003], 'gloss#3a150c', 7)


@asset('creatures', 'stag-beetle', IN+' auto-battler', 'insect bug horned')
def _():
    c = 'gloss#2f1f2a'
    insect([((0, -.4, .2), None, (.17, .12, .09), 0, '#241820'), ((0, -.2, .21), None, (.23, .14, .12), 0, '#2f1f2a'), ((0, .16, .16), None, (.22, .34, .09), 0, '#241820')], [(.16, y, .16, a, .34, .08) for y, a in ((-.2, -35), (.02, 8), (.2, 42))], lm=c, lr=.022)
    for s in sides():
        ball(.24, (s*.01, .17, .17), c, s=(1.02, 1.5, .62), seg=26, rows=14, lo=0)
        tube([(s*.09, -.48, .2), (s*.22, -.64, .22), (s*.2, -.84, .25), (s*.05, -.95, .26)], [.04, .038, .028, .005], c, 9); tube([(s*.2, -.72, .23), (s*.11, -.74, .24)], [.022, .003], c, 7, 0)
        ball(.024, (s*.15, -.45, .24), 'gloss#0d0a0c', seg=10, rows=7)
    box(.008, .62, .01, (0, .2, .316), 'black')


@asset('creatures', 'dragonfly-blue', IN, 'insect bug flying pond')
def _():
    c = 'gloss#2a7ab8'
    with at(0, 0, .3):
        ball(.07, (0, -.2, .02), 'gloss#1f4a5a', s=(1.2, .8, .9)); ball(.08, (0, -.04, .02), c, s=(.85, 1.5, 1))
        P = [(0, .06+.075*i, .02+.002*i) for i in range(11)]
        tube(P, [.032, .026, .024, .024, .025, .026, .026, .025, .025, .022, .012], c, 10, 0)
        for i in range(1, 10):
            torus(.0255, .003, P[i], 'black', axis='y', seg=14, seg2=5)
        for s in sides():
            ball(.05, (s*.055, -.225, .035), 'gem#2fc0a0', seg=14, rows=10)
            for y, a, l in ((-.08, -8, .62), (.02, 12, .56)):
                leaf(l, .13, (s*.035, y, .09), 'glass#cfe6f0', (0, -5, a if s > 0 else 180-a), t=.003, droop=.03, fold=.03, shape=.7)
                r = math.radians(a)
                ball(.016, (s*(.035+l*.86*math.cos(r)), y+l*.86*math.sin(r)-.03, .125), 'black', s=(1.6, .6, .4), seg=8, rows=5)
            for y in (-.13, -.08, -.03):
                tube([(s*.03, y, -.02), (s*.09, y-.05, -.09), (s*.07, y-.06, -.2)], [.008, .006, .003], 'black', 5, 0)


@asset('creatures', 'snail-garden', IN+' virtual-pet', 'mollusc shell slow')
def _():
    sdf([((0, -.4, .09), (0, .35, .05), .085, .04, '#c8a878'), ((0, -.4, .09), (0, -.5, .2), .075, .06, '#c8a878')], .03, 38, 'skin')
    P, R = [], []
    for t in np.linspace(0, 1, 70):
        a, r = t*TAU*2.6, .23*(1-t)**1.15+.012
        P.append((.0+.09*t, .02+r*math.cos(a-1.9), .31+r*math.sin(a-1.9))); R.append(.13*(1-t)**1.1+.012)
    for s in sides():
        tube([(x*s, y, z) for x, y, z in P], R, 'gloss#a8683a', 14, 0)
        tube([(x*s+s*r*.8, y, z) for (x, y, z), r in zip(P, R)], [r*.28 for r in R], 'gloss#6a3a1e', 7, 0)
    for s in sides():
        tube([(s*.035, -.52, .24), (s*.06, -.56, .34), (s*.075, -.58, .41)], [.016, .011, .01], 'skin#c8a878', 8); ball(.02, (s*.075, -.58, .42), 'gloss#1c1410', seg=10, rows=8)
        tube([(s*.03, -.56, .17), (s*.045, -.61, .16)], [.012, .006], 'skin#c8a878', 7, 0)


@asset('creatures', 'caterpillar-striped', IN+' virtual-pet', 'insect bug larva')
def _():
    n = 11
    for i in range(n):
        y = -.42+i*.085
        z = .1+.1*max(0, math.sin((i-1.5)/7*math.pi))**2
        r = .088 if 0 < i < n-1 else .08
        ball(r, (0, y, z), 'fur#8ac83a' if i % 2 else 'fur#f0d43a', s=(1, .72, 1), seg=18, rows=12)
        if i > 0 and i not in (4, 5, 6):
            for s in sides():
                rod((s*.05, y, z-.05), (s*.065, y, z-.1), .016, 'gloss#2a2420', .009, 7)
        if i > 0:
            for s in sides():
                ball(.016, (s*.075, y, z+.045), 'gloss#e0502a', seg=8, rows=6)
                rod((s*.03, y, z+r*.9), (s*.05, y, z+r*1.35), .003, 'fur#2a2420', .001, 4)
    ball(.1, (0, -.49, .125), 'fur#d0402a', seg=22, rows=14)
    for s in sides():
        ball(.03, (s*.045, -.57, .155), 'white', seg=12, rows=8); ball(.017, (s*.048, -.592, .158), 'black', seg=10, rows=7); tube([(s*.03, -.5, .21), (s*.05, -.52, .29), (s*.08, -.55, .32)], [.007, .005, .012], 'gloss#2a2420', 6)


@asset('creatures', 'scorpion-desert', IN+' survival-crafting', 'arachnid sand venom')
def _():
    c = '#b8863a'
    insect([((0, -.24, .16), None, (.13, .13, .07), 0, c), ((0, .02, .16), None, (.15, .22, .08), 0, c)], [(.11, y, .15, a, .4, .12) for y, a in ((-.2, -30), (-.1, -8), (.02, 16), (.12, 40))], lm='gloss'+c, lr=.018)
    for i in range(5):
        torus(.146-.012*abs(i-2), .007, (0, -.1+i*.07, .155), 'gloss#8a5f24', axis='y', seg=20, seg2=5, arc_=360)
    P = spline([(0, .2, .17), (0, .42, .22), (0, .56, .42), (0, .5, .66), (0, .28, .78), (0, .1, .74)], 1)
    for i, (y, z) in enumerate(((.26, .175), (.37, .2), (.47, .27), (.53, .37), (.53, .48), (.48, .58), (.39, .65))):
        ball(.062-.002*i, (0, y, z), 'gloss'+c, seg=16, rows=11)
    ball(.055, (0, .28, .68), 'gloss#8a5f24'); tube([(0, .26, .7), (0, .17, .72), (0, .12, .64)], [.03, .018, .002], 'gloss#4a2f14', 8)
    for s in sides():
        tube([(s*.09, -.32, .15), (s*.26, -.42, .2), (s*.26, -.58, .18)], [.028, .034, .028], 'gloss'+c, 9); ball(.075, (s*.25, -.66, .18), 'gloss'+c, s=(.8, 1.25, .7), seg=16, rows=10)
        for q in sides():
            tube([(s*.25+q*.035, -.72, .18), (s*.24+q*.055, -.82, .18), (s*.24+q*.008, -.92, .18)], [.028, .02, .003], 'gloss'+c, 8)
        ball(.014, (s*.03, -.34, .215), 'gloss#0d0a08', seg=8, rows=6)


@asset('creatures', 'moth-luna', IN, 'insect bug flying night')
def _():
    with at(0, 0, .3):
        ball(.05, (0, 0, .02), 'fur#f4f0e4', s=(1, 2.2, .95)); ball(.036, (0, -.13, .025), 'fur#f4f0e4')
        for s in sides():
            plume([(s*.02, -.16, .04), (s*.07, -.24, .07), (s*.13, -.29, .08)], .04, 9, 'fur', ('#c8a04a', '#e0c06a'), .006, .2, .1, (.004, .002), 'fur#c8a04a')
            with node('wing_l' if s > 0 else 'wing_r', s*.03, 0, .035, (0, -s*8, 0)):
                for P, o in (([(0, -.09), (.22, -.24), (.46, -.25), (.42, -.1), (.3, .04), (.03, .04)], 0), ([(0, .0), (.22, .0), (.26, .13), (.16, .3), (.14, .5), (.2, .66), (.12, .66), (.07, .46), (.03, .2)], .005)):
                    q = spline(P, 4, True)*[s, 1]
                    extr(q if s > 0 else q[::-1], .006, (0, 0, -o), 'cloth#a8d8a8', 'xy', b=0)
                tube([(0, -.092, .004), (s*.22, -.243, .004), (s*.46, -.252, .004)], [.012, .009, .004], 'cloth#8a4a6a', 6)
                for x, y in ((.27, -.13), (.17, .1)):
                    cyl(.022, .008, (s*x, y, -.001 if y < 0 else -.006), 'cloth#e8c84a', seg=16); cyl(.011, .0115, (s*x, y, -.0027 if y < 0 else -.0077), 'cloth#5a2a3a', seg=12)


# ---- landforms
LAND = WILD+' god-game'


@asset('nature', 'cliff-face-granite', LAND, 'rock terrain mountain')
def _():
    for i in range(8):
        x = -2.4+i*.67
        rock(rand(.9, 1.3), rand(1.0, 1.6), rand(2.4, 3.9), (x, rand(-.1, .35), 0), 'granite', (0, 0, rand(-20, 20)), cuts=18)
    for i in range(8):
        rock(rand(.4, .9), rand(.4, .8), rand(.25, .7), (-2.6+i*.72+rand(-.2, .2), -.75-rand(0, .4), 0), 'granite', cuts=16, sub=2)
    for i in range(7):
        tuft(26, .24, .02, .1, at_=(-2.1+i*.7, -.75+rand(-.2, .1), .05))


@asset('nature', 'rock-arch-desert', LAND, 'sandstone terrain canyon')
def _():
    def f(z):
        return 'stone'+('#c87a4a', '#b8683c', '#d8946a')[z % 3]
    q = [(-2.3, 0, 0), (-2.2, 0, 1.2), (-1.7, .1, 2.3), (-.6, .1, 3.0), (.7, 0, 3.0), (1.7, 0, 2.2), (2.0, 0, 1.1), (2.1, 0, 0)]
    P = []
    sp = spline(q, 3)
    r = np.interp(np.linspace(0, 1, len(sp)), [0, .2, .5, .8, 1], [.95, .62, .42, .6, .85])
    for i in range(len(sp)-1):
        P.append((tuple(sp[i]), tuple(sp[i+1]), r[i], r[i+1], ('#c87a4a', '#b8683c', '#d8946a')[int(sp[i][2]*2.4) % 3]))
    sdf(P+[((-2.6, .1, .2), None, (1.0, .9, .5), 0, '#b8683c'), ((2.4, 0, .15), None, (.9, .85, .45), 0, '#b8683c')], .18, 46, 'stone', cuts=[((0, 0, -2), None, (9, 9, 2.02))])
    for i in range(7):
        rock(rand(.3, .6), rand(.3, .5), rand(.2, .4), (-1.8+i*.6, -.9+rand(-.2, .2), 0), f(i))


@asset('nature', 'river-rocks-stream', LAND+' fishing', 'water creek terrain')
def _():
    sheet(lambda u, v: ((u-.5)*3.2, (v-.5)*2.6, .05+.16*abs(2*u-1)**2+.02*math.sin(u*14+v*9)), 22, 14, 'soil#6a5a44', .08)
    sheet(lambda u, v: ((u-.5)*1.9+.2*math.sin(v*5), (v-.5)*2.58, .15+.01*math.sin(u*9+v*20)), 16, 24, 'liquid#5fa8c0', .02)
    for i in range(22):
        x, y = rand(-1.4, 1.4), rand(-1.1, 1.1)
        k = rand(.14, .42)
        blob(k*.55, (x, y, .12), 'stone'+pick('#8d8a83', '#6f7276', '#a39a8a'), (1.2, 1, .6), (0, 0, rand(0, 90)), n=.08, sub=2)
    for i in range(12):
        s = -1 if i % 2 else 1
        tuft(22, .3, .018, .08, at_=(s*rand(1.15, 1.5), rand(-1.2, 1.2), .12))


@asset('nature', 'waterfall-cliff', LAND, 'water rock terrain')
def _():
    for i in range(7):
        x = (i-3)*.75
        rock(1.25, 1.4, 3.2 if 1 < i < 5 else rand(3.4, 4.3), (x, .5+(.25 if 1 < i < 5 else rand(-.2, .1)), 0), 'stone#6f7370', (0, 0, rand(-15, 15)), cuts=18)
    for k, (x, w) in enumerate(((-.35, .55), (.2, .7), (.65, .4))):
        sheet(lambda u, v: (x+(u-.5)*w*(1+.2*v)+.03*math.sin(v*11+k), .35-.75*min(1, v*7)**.6-.12*v-.04*math.sin(u*9+k*2)-.03*k, 3.15*(1-max(0, v-.08)/.92)+.05), 10, 18, 'liquid#9fd4e4', .03)
    lathe([(0, .02), (2.1, .02), (2.2, .12), (1.9, .16), (0, .16)], (0, -1.0, 0), 'liquid#4f9ab8', 30, flute=(5, .05))
    for i in range(15):
        a = math.pi*(1.0+i/14)
        rock(rand(.3, .55), rand(.3, .5), rand(.22, .4), (2.15*math.cos(a), -1.0+1.9*math.sin(a), 0), 'stone#6f7370', (0, 0, i*31), sub=2)
    for i in range(18):
        ball(rand(.08, .2), (rand(-.7, .9), rand(-.75, -.45), rand(.14, .28)), 'snow', s=(1, 1, .6), seg=8, rows=5)
    for i in range(5):
        blob(.35, (rand(-2.4, 2.4), .1, rand(3.0, 3.6)), 'leaf', (1, 1, .22), n=.18, freq=4, sub=2, tint=('#3f5f26', '#86a443'))


@asset('nature', 'crater-meteor', LAND+' space-exploration colony-sim', 'impact terrain space rock')
def _():
    sheet(lambda u, v: ((lambda r, a: (r*math.cos(a), r*math.sin(a), .02+np.interp(r, [0, .8, 1.35, 1.6, 1.9, 2.6], [.02, .08, .5, .95, .72, .03])*(1+.13*math.sin(a*5)+.07*math.sin(a*11))))(.03+2.57*v, u*TAU)), 56, 18, 'soil#6a5648', 0)
    with at(.0, 0, .02):
        blob(.55, (0, 0, .35), 'stone#3a3432', (1.1, 1, .85), n=.2, freq=2.4)
        for i in range(12):
            a, e = i*2.4, -.2+1.3*(i/12)
            ball(rand(.05, .1), (.56*math.cos(a)*math.cos(e), .52*math.sin(a)*math.cos(e), .36+.46*math.sin(e)), 'glow#ff6a1f*1.4', seg=10, rows=7)
    for i in range(16):
        a, r = i*2.4, rand(1.0, 2.4)
        rock(rand(.1, .28), rand(.1, .25), rand(.08, .2), (r*math.cos(a), r*math.sin(a), np.interp(r, [0, .8, 1.35, 1.6, 1.9, 2.6], [.02, .08, .5, .92, .7, .02])), 'stone#4a423c', sub=1)


@asset('nature', 'ice-formation-spikes', LAND, 'snow frozen crystal arctic')
def _():
    lathe([(0, 0), (1.4, 0), (1.3, .1), (.9, .24), (0, .34)], m='snow', seg=26, flute=(5, .08), sm=2)
    for i in range(15):
        a, r = i*2.4, .85*math.sqrt(i/15)
        k = 1-r*.7
        crystal(.22*k+.05, rand(1.3, 2.1)*k, (r*math.cos(a), r*math.sin(a), .1), pick('gem#a8dcf0', 'gem#c4ecf8', 'gem#8accec'), (-28*r*math.sin(a), 28*r*math.cos(a), i*31), n=5)
    for i in range(8):
        a = i*.8+.3
        ball(rand(.12, .22), (1.05*math.cos(a), 1.05*math.sin(a), .1), 'snow', s=(1.2, 1, .7), seg=14, rows=8)


@asset('nature', 'volcano-lava-small', LAND, 'mountain fire terrain diorama')
def _():
    sheet(lambda u, v: ((lambda r, a: (r*math.cos(a), r*math.sin(a), max(0, 2.6*(1-(r/2.6)**.62)*1.35 if r > .42 else 1.45+(r/.42)*.02)*(1+.05*math.sin(a*7+r*3))+.03*math.sin(a*13)))(.02+2.55*v, u*TAU)), 60, 26, 'stone#4a3f3c', 0)
    cyl(.42, .05, (0, 0, 1.42), 'glow#ff6a1a*1.6', seg=24)
    for a0, l in ((-1.75, 1.0), (-.6, .7), (2.4, .85), (.9, .5)):
        q = []
        for t in np.linspace(.36, .42+1.95*l, 14):
            a = a0+.14*math.sin(t*5)
            q.append((t*math.cos(a), t*math.sin(a), max(0, 2.6*(1-(t/2.6)**.62)*1.35 if t > .42 else 1.5)*(1+.05*math.sin(a*7+t*3))+.0))
        tube(q, [.09, .13, .12, .1, .05], 'glow#ff5a14*1.4', 8, 0, flat=.5)
    for i in range(7):
        blob(.2+.06*i, (.05*math.sin(i*2), .04*math.cos(i), 1.75+i*.27), 'plaster#6a625f', n=.22, freq=3, sub=2)
    for i in range(8):
        rock(.3, .26, .2, (2.3*math.cos(i*.8), 2.3*math.sin(i*.8), 0), 'stone#3a3230', sub=1)


@asset('nature', 'floating-island-grass', LAND+' 3d-platformer', 'sky terrain fantasy')
def _():
    with at(0, 0, 2.2):
        lathe([(0, -2.0), (.25, -1.7), (.5, -1.2), (1.0, -.75), (1.35, -.3), (1.5, 0), (0, .02)], m='stone#7a6a58', seg=22, flute=(5, .09), sm=2)
        for i in range(11):
            a, r = i*2.4, rand(.4, 1.2)
            rock(.5, .5, rand(.5, 1.0), (r*math.cos(a), r*math.sin(a), -.35-1.1*(1-r/1.3)-.5), 'stone#7a6a58', sub=2)
        lathe([(0, -.1), (1.5, -.12), (1.6, .02), (1.5, .14), (0, .2)], m='leaf#6fae3f', seg=30, flute=(7, .035))
        for i in ring(20, 1.5):
            blob(.17, (0, 0, -.04), 'leaf', (1, 1, 1.3), n=.2, sub=1, tint=('#4f8a2f', '#8ac04f'))
        for i in range(14):
            a, r = i*2.4, 1.3*math.sqrt(rand(.05, 1))
            tuft(16, .2, .02, .06, at_=(r*math.cos(a), r*math.sin(a), .16))
        t = branches(.9, .1, 1, 5, at_=(.4, .3, .15)); foliage([(np.add(p, (.4, .3, .15)), d) for p, d in t], .36, 60, .16, .09)
        rock(.4, .35, .3, (-.6, -.3, .14))
        for i in range(5):
            x, y = rand(-1, .2), rand(-1.0, -.4)
            ball(.035, (x, y, .3), 'leaf'+pick('#f0d04a', '#e86a8a', '#ffffff'), seg=8, rows=5); rod((x, y, .15), (x, y, .3), .006, 'leaf', seg=5)


@asset('nature', 'cave-entrance', LAND+' dungeon-crawler', 'rock terrain dark tunnel')
def _():
    carve(lambda: blob(2.0, (0, .8, .7), 'stone#77756e', (1.25, .85, 1.05), n=.16, freq=1.6), lambda: ball(1.0, (0, -.5, .55), 'stone#3a3836', s=(.85, 1.9, 1.35), seg=22, rows=14), lambda: box(9, 9, 4, (0, 0, -4), 'stone#77756e', b=0))
    for i in range(6):
        a = math.pi*(.12+.76*i/5)
        rock(.6, .7, .6, (1.15*math.cos(a), -.72, .35+1.32*math.sin(a)-.25), 'stone#8a877e', (0, 0, i*40), sub=2)
    for x, l in ((-.45, .5), (-.1, .32), (.3, .55), (.55, .3)):
        lathe([(.09, 0), (.04, -l*.6), (0, -l)], (x, -.45, 1.75-abs(x)*.5), 'stone#8a877e', 7)
    for i in range(9):
        s = -1 if i % 2 else 1
        rock(rand(.3, .7), rand(.3, .6), rand(.2, .5), (s*rand(1.0, 2.3), -1.05-rand(0, .5), 0), 'stone#77756e', sub=2)
    for i in range(8):
        moss(rand(.25, .45), (rand(-1.6, 1.6), .5+rand(-.4, .5), 2.55-abs(rand(0, .3))), (1.3, 1, .3))


@asset('nature', 'stalagmites-cave-glow', LAND+' dungeon-crawler metroidvania', 'underground mushroom crystal')
def _():
    lathe([(0, 0), (1.2, 0), (1.1, .1), (.6, .18), (0, .2)], m='stone#5a5860', seg=22, flute=(4, .08))
    for i in range(12):
        a, r = i*2.4, .95*math.sqrt(i/12)
        h = rand(.7, 1.7)*(1-r*.6)
        lathe([(0, 0), (.2, 0), (.14, h*.2), (.1, h*.5), (.05, h*.8), (0, h)], (r*math.cos(a), r*math.sin(a), .06), 'stone#6a6872', 12, sm=2, flute=(5, .08))
    for i in range(7):
        a = i*.95+.3
        x, y = .95*math.cos(a), .95*math.sin(a)
        rod((x, y, .1), (x, y, .3), .022, 'leaf#b8e0d8'); lathe([(0, .08), (.05, .06), (.09, 0), (0, .015)][::-1], (x, y, .28), 'glow#3fd8c0*.9', 14)
    for i in range(3):
        crystal(.07, rand(.3, .5), (-.5+i*.1, -.7+i*.04, .1), 'gem#7a5af0', (0, (i-1)*24, 0))
