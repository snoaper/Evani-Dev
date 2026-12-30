"""Batch 10: world kitchen and vehicles."""
from parts10 import *  # noqa: F401,F403


# ---- world kitchen
FO = 'cooking-and-time-management life-sim tycoon'


def plate(r, m='ceramic', h=.022):
    lathe([(0, 0), (r*.6, 0), (r*.66, h*.35), (r, h), (r*.99, h*1.12), (r*.64, h*.5), (0, h*.4)], m=m, seg=42)


@asset('food', 'club-sandwich-stack', FO, 'lunch bread bacon tomato')
def _():
    plate(.14); T = [(-.06, -.045), (.06, -.045), (.0, .06)]
    for x, a in ((-.045, 25), (.05, -160)):
        with at(x, 0, .012, (0, 0, a)):
            z = 0
            for m, t, k in (('food#c88a4a', .013, 1), ('food#6ab03a', .004, 1.12), ('food#d83a2a', .006, .95), ('food#f0c850', .004, 1.05), ('food#c88a4a', .013, 1), ('food#e8b090', .008, 1.03), ('food#a83a24', .004, 1.08), ('food#7ac04a', .004, 1.1), ('food#c88a4a', .013, 1)):
                P = A(T)*k; extr(P, t, (0, 0, z+t/2), m, 'xy', b=min(.002, t*.3)); z += t
                if m == 'food#c88a4a': None
            rod((0, 0, z-.03), (0, 0, z+.045), .0015, 'pine'); ball(.009, (0, 0, z+.012), 'gloss#7a8a2a', s=(1, 1, 1.2), seg=14, rows=9); ball(.004, (0, 0, z+.045), 'gloss#d8302a', seg=8, rows=6)
    [rod((.02+rand(-.02, .06), -.085+rand(-.01, .01), .017+.006*(i % 3)), (.02+rand(-.02, .06), -.085+rand(-.04, .02), .02+.006*(i % 3)), .0045, 'food#f0c050', seg=6) for i in range(12)]


@asset('food', 'fish-and-chips-newspaper', FO, 'british seaside fried lunch')
def _():
    sheet(lambda u, v: ((u-.5)*.34, (v-.5)*.25, .004+.05*(abs(u-.5)*2)**4+.035*(abs(v-.5)*2)**4+.004*math.sin(u*17+v*9)), 30, 22, 'paper#ece6d6', .002)
    for k in range(9): [box(.05, .0025, .0006, (-.07+.07*j, -.1+.025*k, .0065), 'black', b=0) for j in range(3) if k in (0, 8)]
    V = sdf([((-.08, .02, .035), (.0, .035, .045), .03, .035, '#ffffff'), ((.0, .035, .045), (.09, .045, .035), .035, .018, '#ffffff')], .012, 50, 'food#d8983a'); [ball(rand(.004, .008), (x, .035+rand(-.025, .025), .07+rand(-.008, .004)-abs(x)*.12), 'food#e8b050', seg=7, rows=5) for x in np.linspace(-.08, .07, 16)]
    for i in range(34):
        with at(rand(-.1, .1), rand(-.085, -.02), .014+.007*(i % 4), (rand(-10, 10), rand(-15, 15), rand(0, 180))):
            box(rand(.04, .065), .01, .01, m='food#f0c860', b=.0018, c=True)
    lathe([(0, 0), (.022, 0), (.028, .022), (.026, .022), (.02, .003), (0, .003)], (.13, -.02, .01), 'ceramic', 22); cyl(.025, .003, (.13, -.02, .026), 'food#f4f0d8', seg=20); [ball(.0055, (.115+rand(-.02, .02), .06+rand(-.02, .02), .016), 'food#6ab03a', seg=8, rows=6) for _ in range(16)]
    with at(-.12, -.07, .025, (70, 0, 20)):
        extr([(.025*math.cos(t), .025*math.sin(t)) for t in np.linspace(0, math.pi, 13)], .012, m='gloss#f4d83a', b=.002); extr([(.021*math.cos(t), .021*math.sin(t)+.001) for t in np.linspace(0, math.pi, 13)], .0125, m='food#fbf0a0', b=0)


@asset('food', 'paella-pan-seafood', FO, 'spanish rice prawn mussels')
def _():
    lathe([(0, 0), (.17, 0), (.2, .035), (.203, .036), (.172, -.0), (0, -.003)], (0, 0, .004), 'gunmetal', 48); [tube([(s*.195, -.03, .036), (s*.235, -.025, .05), (s*.235, .025, .05), (s*.195, .03, .036)], .005, 'gloss#c8302a', 8) for s in sides()]; cyl(.186, .02, (0, 0, .008), 'food#f0b830', seg=44)
    for i in range(150):
        q = .18*math.sqrt((i+.5)/150); a = i*2.4; ball(.0052, (q*math.cos(a), q*math.sin(a), .0285), 'food'+pick('#f4c440', '#e8a828', '#f8d060'), s=(1.6, .8, .7), rot=(0, 0, rand(0, 180)), seg=6, rows=3)
    for i in range(6):
        a = i*TAU/6
        with at(.115*math.cos(a), .115*math.sin(a), .035, (0, 0, math.degrees(a)+80)):
            tube([(.038*math.cos(t), .03*math.sin(t), .004) for t in np.linspace(-.5, 3.3, 9)], [.012, .0135, .014, .0135, .012, .0105, .009, .007, .004], 'gloss#f07a4a', 9, 3); [leaf(.022, .012, (.038*math.cos(3.3), .03*math.sin(3.3), .004), 'gloss#e85a30', (0, -10, 180+q*30), t=.001) for q in (-1, 0, 1)]
        b = a+TAU/12
        with at(.13*math.cos(b), .13*math.sin(b), .035, (0, 0, math.degrees(b)+20)):
            for s in sides():
                sheet(lambda u, v, s=s: (.028*math.cos(u*TAU)*v, .015*math.sin(u*TAU)*v*1.0+s*.004, s*0+.004+.0+.012*(1-v*v)*-1+.014+.35*s*.0+(.015*math.sin(u*TAU)*v)*s*.6), 16, 4, 'gloss#1c2030', .0015)
            ball(.011, (0, 0, .012), 'food#f0a040', s=(1.5, .8, .7), seg=10, rows=7)
    [box(.05, .008, .004, (.05*math.cos(a), .05*math.sin(a), .032), 'gloss#d8302a', (0, 0, math.degrees(a)+90), b=.001) for a in np.arange(5)*TAU/5]; [ball(.006, (rand(-.15, .15)*.8, rand(-.15, .15)*.8, .033), 'food#5aa83a', seg=8, rows=6) for _ in range(24)]
    [hull([(.0, 0, .035)]+[(.03*math.cos(t)*.9+.0, .03*math.sin(t), .035) for t in (a, a+.5, a+1.0)]+[(.022*math.cos(a+.5), .022*math.sin(a+.5), .055)], 'gloss#f4d83a', .001) for a in (.3, 3.4)]


@asset('food', 'dumplings-bamboo-steamer', FO, 'chinese dim sum bao')
def _():
    b = 'wood#d8b070'
    def tier(z):
        lathe([(.118, 0), (.125, 0), (.125, .05), (.118, .05), (.118, 0)], (0, 0, z), b, 44); [torus(.126, .003, (0, 0, z+q), 'rope', seg=44, seg2=5) for q in (.01, .042)]; [box(.236*math.sqrt(max(.01, 1-(x/.118)**2)), .009, .003, (0, x, z+.012), b, b=0) for x in np.linspace(-.105, .105, 14)]
    tier(0); tier(.052); cyl(.113, .002, (0, 0, .068), 'leaf#8ab85a', seg=30)
    for x, y in [(0, 0)]+[(.07*math.cos(a), .07*math.sin(a)) for a in np.arange(6)*TAU/6]:
        lathe([(0, 0), (.022, 0), (.029, .01), (.027, .022), (.013, .033), (.005, .037), (.006, .041), (0, .039)], (x, y, .07), 'food#f8f0e0', 44, sm=2, flute=(11, .045))
    with at(.2, .03, 0, (0, -58, 12)):
        lathe([(0, .02), (.06, .018), (.118, .008), (.125, 0), (.125, -.022), (.118, -.022), (.118, 0), (0, .01)], (0, 0, .125), b, 44); torus(.126, .003, (0, 0, .115), 'rope', seg=44, seg2=5); tube([(-.02, 0, .143), (-.015, 0, .16), (.015, 0, .16), (.02, 0, .143)], .004, 'rope', 7)
    with at(-.17, -.08, 0):
        lathe([(0, 0), (.02, 0), (.034, .016), (.032, .017), (.019, .003), (0, .003)], m='ceramic#2a5a8a', seg=26); cyl(.0285, .002, (0, 0, .011), 'liquid#3a1a10', seg=22)
    [rod((-.17+.012*i, .1, .004), (-.1+.012*i, -.12, .004), .0028, 'gloss#a82a24', .002) for i in range(2)]


@asset('food', 'curry-rice-naan-plate', FO, 'indian thali spicy dinner')
def _():
    plate(.17, 'brass', .02)
    for x, y, r, c, bits in ((-.085, .06, .05, 'liquid#d8701a', '#c85a2a'), (.05, .1, .042, 'liquid#4a8a2a', '#f8f4e0'), (.115, .0, .036, 'liquid#e8b830', '#d89a30')):
        with at(x, y, .008):
            lathe([(0, 0), (r*.65, 0), (r, r*.75), (r*.95, r*.76), (r*.6, .004), (0, .004)], m='brass', seg=30); cyl(r*.9, .003, (0, 0, r*.58), c, seg=26); [box(.013, .012, .01, (r*.6*math.sqrt(i/7)*math.cos(i*2.4), r*.6*math.sqrt(i/7)*math.sin(i*2.4), r*.58), 'food'+bits, (rand(-20, 20), rand(-20, 20), rand(0, 90)), b=.002) for i in range(7)]; [leaf(.014, .009, (rand(-.012, .012), rand(-.012, .012), r*.58+.012), 'leaf#4a9a3a', (0, -20, k*120), t=0) for k in range(3)]
    for i in range(190):
        q = .052*math.sqrt((i % 95+.5)/95); a = i*2.4; h = .032*(1-(q/.056)**2) if i > 60 else .004+rand(0, .01); ball(.0036, (-.03+q*math.cos(a), -.055+q*math.sin(a), .012+h), 'food#fbf6ea' if i % 9 else 'food#f0c040', s=(2.0, .8, .8), rot=(rand(-30, 30), rand(-30, 30), rand(0, 180)), seg=6, rows=4)
    ball(.05, (-.03, -.055, .008), 'food#f4eede', s=(1, 1, .6), seg=22, rows=9, lo=0)
    with at(.085, -.09, .025, (0, -8, -30)):
        for k in range(2):
            o = A(spline([(-.09, 0), (-.05, .04), (.03, .045), (.08, .015), (.08, -.015), (.03, -.045), (-.05, -.035)], 5, True)); extr(o*(1-.05*k), .009, (.01*k, .008*k, .011*k), 'food#e8c080', 'xy', b=.004, rot=(0, 0, k*14)); [blob(rand(.006, .012), (rand(-.06, .06), rand(-.028, .028), .011*k+.005), 'food#b8743a', (1.3, 1, .3), n=.3, sub=1) for _ in range(8)]
    extr([(.018*math.cos(t), .018*math.sin(t)) for t in np.linspace(0, TAU, 19)[:-1]], .006, (-.12, -.06, .02), 'gloss#c8e05a', 'xy', b=.001); [tube([(.03+.0, -.02-.012*i, .02), (.05, -.022-.012*i, .024), (.065, -.018-.012*i, .02)], [.004, .004, .001], 'gloss#d8302a' if i else 'gloss#4a9a2a', 7) for i in range(2)]


@asset('food', 'greek-salad-bowl', FO, 'healthy feta olives cucumber')
def _():
    lathe([(0, 0), (.07, 0), (.12, .04), (.145, .085), (.14, .086), (.114, .044), (.066, .006), (0, .006)], m='ceramic#3a6ab0', seg=46, sm=1); cyl(.12, .03, (0, 0, .03), 'food#5a9a3a', seg=34)
    [leaf(rand(.05, .08), .05, (.09*math.sqrt(i/36)*math.cos(i*2.4), .09*math.sqrt(i/36)*math.sin(i*2.4), .06), 'leaf', (rand(-30, 30), -rand(5, 40), rand(0, 360)), t=.0008, droop=.3, tint=('#5aa03a', '#b8dc6a')) for i in range(36)]
    for i in range(9):
        a = i*2.4; q = .03+.075*math.sqrt(i/9)
        with at(q*math.cos(a), q*math.sin(a), .085, (rand(-35, 35), rand(-35, 35), rand(0, 90))):
            k = i % 3
            if k == 0: cyl(.024, .007, m='gloss#3a7a34', c=True, seg=22); cyl(.021, .0078, m='food#dcecb0', c=True, seg=22)
            elif k == 1: hull([(0, 0, -.012), (0, 0, .012), (.03, -.012, 0), (.03, .012, 0), (.036, 0, 0)], 'gloss#d8302a', .002)
            else: torus(.022, .003, m='gloss#a84a8a', seg=22, seg2=6)
    [box(.02, .02, .015, (rand(-.06, .06), rand(-.06, .06), .092), 'plaster#fbf8f0', (rand(-20, 20), rand(-20, 20), rand(0, 90)), b=.003) for _ in range(9)]; [ball(.011, (.085*math.cos(a), .085*math.sin(a), .092), 'gloss#3a1c34', s=(1, 1, 1.2), seg=14, rows=9) for a in np.arange(7)*TAU/7+.3]
    [rod((.1, s*.012+.02, .075), (.21, s*.045+.05, .12), .0045, 'pine') for s in sides()]


@asset('food', 'pineapple-tropical', FO+' farming-sim', 'fruit whole spiky')
def _():
    f = lambda z: .055*math.sqrt(max(.0, 1-((z-.075)/.092)**2))
    lathe([(f(z), z) for z in np.linspace(.0, .155, 14)]+[(0, .158)], m='gloss#c8842a', seg=30)
    for j in range(9):
        z = .01+j*.0172; n = 12
        for i in range(n):
            a = (i+(j % 2)/2)*TAU/n; q = f(z); s_ = max(.4, q/.055); slope = math.degrees(math.atan2((f(z+.004)-f(z-.004)), .008))
            with at(q*math.cos(a), q*math.sin(a), z, (0, slope, math.degrees(a))):
                hull([(0, .0145*s_, 0), (0, -.0145*s_, 0), (0, 0, .0125), (0, 0, -.0125), (.0055, .006*s_, 0), (.0055, -.006*s_, 0), (.0055, 0, .005), (.0055, 0, -.005)], 'gloss'+('#d89a34', '#c8842a', '#b87a2a')[(i+j) % 3]); rod((.004, 0, 0), (.0085, 0, .006), .0016, 'leaf#7a8a3a', .0003, 5)
    for k, (n, L, t, z) in enumerate(((9, .075, 24, .15), (9, .1, 45, .155), (8, .115, 62, .16), (6, .115, 78, .165))):
        petals(n, L, .022, t, 'leaf', r=.012, z=z, start=k*21, droop=.35, t=.002, fold=.3)


@asset('food', 'avocado-lemon-halves', FO, 'fruit healthy cut fresh')
def _():
    box(.34, .22, .016, m='walnut', b=.005)
    o = A(spline([(0, -.045), (.035, -.03), (.036, .005), (.02, .04), (0, .056), (-.02, .04), (-.036, .005), (-.035, -.03)], 5, True))
    with at(-.09, 0, .016, (0, 0, 24)):
        loft([[(p[0]*k, p[1]*k, z) for p in o] for z, k in ((.0, .5), (.006, .82), (.018, .98), (.027, 1.0))], 'gloss#3a5224'); extr(inset(o, .002), .004, (0, 0, .0265), 'food#a8c048', 'xy', b=.001); extr(inset(o, .008), .0045, (0, 0, .0268), 'food#e8e080', 'xy', b=.001); ball(.018, (0, -.012, .028), 'gloss#7a4420', seg=24, rows=14)
    with at(-.03, .055, .044, (58, 0, -50)):
        loft([[(p[0]*k, p[1]*k, z) for p in o] for z, k in ((-.027, .5), (-.021, .82), (-.009, .98), (.0, 1.0))], 'gloss#3a5224'); extr(inset(o, .002), .004, m='food#a8c048', plane='xy', b=.001); extr(inset(o, .008), .0045, (0, 0, .0004), 'food#e8e080', 'xy', b=.001); ball(.0185, (0, -.012, .0015), 'food#b8b050', s=(1, 1, .1), seg=22, rows=6)
    for x, y, r in ((.07, -.04, (0, 0, 0)), (.12, .035, (0, -50, 20))):
        with at(x, y, .046 if r[1] == 0 else .05, r):
            lathe([(0, -.03), (.006, -.029), (.022, -.018), (.0275, 0), (0, 0)], m='gloss#f4d030', seg=30, sm=1); cyl(.0268, .0014, m='food#fbf6dc', seg=30)
            for i in range(9):
                a = i*TAU/9; extr([(.004*math.cos(a), .004*math.sin(a))]+[(.0235*math.cos(t), .0235*math.sin(t)) for t in np.linspace(a-.28, a+.28, 5)], .0012, (0, 0, .0017), 'gem#f4e04a', 'xy', b=0)
    with at(.02, -.07, .03, (0, 0, 12)):
        lathe([(0, -.045), (.008, -.042), (.024, -.02), (.026, .005), (.018, .028), (.007, .038), (0, .043)], m='gloss#f4d030', seg=26, rot=(0, 90, 0), sm=2)
    with at(-.0, -.115, .018, (0, 0, 5)):
        pass


@asset('food', 'strawberry-basket-punnet', FO+' farming-sim', 'fruit berries summer red')
def _():
    w = 'wood#d8b880'
    [box(.2, .003, .022, (0, s*(.068+.002*i), .008+.026*i), w, b=0) for s in sides() for i in range(3)]; [box(.003, .14, .022, (s*(.098+.002*i), 0, .008+.026*i), w, b=0) for s in sides() for i in range(3)]; box(.2, .14, .004, m=w); [box(.012, .004, .085, (x, s*.074, 0), w, b=0) for x in (-.07, 0, .07) for s in sides()]; [box(.004, .012, .085, (s*.104, y, 0), w, b=0) for y in (-.035, .035) for s in sides()]
    def berry(p, r, s=1.):
        with at(*p, r, s):
            f = lambda z: float(np.interp(z, [0, .006, .02, .032, .038], [.002, .009, .0165, .0165, .008]))
            lathe([(0, 0), (.004, .001), (.01, .007), (.0165, .02), (.0172, .029), (.012, .037), (0, .038)], m='gloss#d8202a', seg=12, sm=1); [ball(.0013, (f(z)*1.03*math.cos(a+z*90), f(z)*1.03*math.sin(a+z*90), z), 'gloss#f0c850', seg=4, rows=2) for z in (.012, .021, .03) for a in np.arange(6)*TAU/6]; petals(6, .014, .007, 8, 'leaf#4a9a34', r=.001, z=.0385, droop=.5, t=0); rod((0, 0, .038), (.002, 0, .048), .0011, 'leaf#6ab04a')
    for i in range(19):
        a = i*2.4; q = math.sqrt((i % 12)/12); berry((.075*q*math.cos(a), .045*q*math.sin(a), .035+.022*(i//12)+rand(0, .008)), (rand(60, 120), rand(-40, 40), rand(0, 360)), rand(.95, 1.2))
    berry((.15, -.06, .018), (96, 0, 40), 1.15); berry((.12, -.1, .018), (96, 0, -70), 1.0)


@asset('food', 'afternoon-tea-stand', FO+' visual-novel', 'british cakes scones teapot')
def _():
    for z, r in ((.03, .14), (.16, .11), (.28, .08)):
        with at(0, 0, z):
            plate(r, 'ceramic#f8f4f0', .014); torus(r*.99, .002, (0, 0, .015), 'gold', seg=42, seg2=5)
    rod((0, 0, .02), (0, 0, .36), .004, 'gold'); torus(.022, .003, (0, 0, .382), 'gold', axis='y', seg=22, seg2=6); lathe([(0, 0), (.05, 0), (.03, .01), (.008, .03), (0, .03)], m='gold', seg=28)
    for i in range(6):
        a = i*TAU/6
        with at(.09*math.cos(a), .09*math.sin(a), .037, (0, 0, math.degrees(a))):
            box(.05, .028, .009, m='food#f4e4c0', b=.001); box(.052, .029, .004, (0, 0, .009), 'food#7ac04a' if i % 2 else 'food#f09a80', b=.001); box(.05, .028, .009, (0, 0, .013), 'food#f4e4c0', b=.001)
    for i in range(4):
        a = i*TAU/4+.4; p = (.065*math.cos(a), .065*math.sin(a), .167); lathe([(0, 0), (.022, 0), (.025, .012), (.022, .022), (0, .026)], p, 'food#d8984a', 20); ball(.012, tuple(A(p)+[0, 0, .026]), 'food#fbf6ea', s=(1, 1, .6), seg=12, rows=7); ball(.006, tuple(A(p)+[0, 0, .034]), 'gloss#c8202a', seg=9, rows=6)
    for i, c in enumerate(('#f0a0b8', '#a8d8a0', '#f8e0a0', '#c8a0d8')):
        a = i*TAU/4; p = A((.045*math.cos(a), .045*math.sin(a), .286)); lathe([(0, 0), (.011, 0), (.015, .014), (0, .014)], tuple(p), 'food#e8c080', 26, flute=(9, .06)); [ball(.0145-.0035*k, tuple(p+[0, 0, .017+.006*k]), 'food'+c, s=(1, 1, .6), seg=14, rows=7) for k in range(3)]
    with at(.23, -.05, 0, (0, 0, -30)):
        lathe([(0, 0), (.03, 0), (.055, .025), (.06, .05), (.045, .08), (.025, .088), (0, .088)], m='ceramic#f8f4f0', seg=34, sm=2); lathe([(.026, 0), (.024, .007), (.01, .014), (.005, .016), (.009, .024), (0, .028)], (0, 0, .087), 'ceramic#e8a0b0', 26); tube([(-.05, 0, .035), (-.08, 0, .05), (-.09, 0, .078), (-.104, 0, .086)], [.013, .01, .007, .006], 'ceramic#f8f4f0', 11, 5); tube([(.05, 0, .068), (.088, 0, .07), (.088, 0, .035), (.056, 0, .03)], .005, 'ceramic#f8f4f0', 9, 5); torus(.0585, .0016, (0, 0, .055), 'gold', seg=34, seg2=5); [ball(.007, (.058*math.sin(a), -.058*math.cos(a), .042), 'gloss#f0a0b8', s=(1, 1, 1), seg=8, rows=6) for a in (-.4, 0, .4)]
    with at(-.21, -.09, 0):
        plate(.052, 'ceramic#f8f4f0', .008); cup(.03, .034, .002, (0, 0, .005), 'ceramic#f8f4f0'); cyl(.027, .002, (0, 0, .03), 'liquid#8a4a1a', seg=22); torus(.013, .0025, (.038, 0, .022), 'ceramic#f8f4f0', axis='y', seg=18, seg2=6); torus(.052, .0014, (0, 0, .0085), 'gold', seg=32, seg2=5)


# ---- vehicles
VE = 'driving-and-truck-sim open-world-adventure arcade-racer'


@asset('vehicles', 'quad-bike-atv', VE+' rally-and-off-road', 'off road four wheeler')
def _():
    c = 'plastic#d8302a'
    for y in (-.62, .62):
        for s in sides():
            with node('wheel_'+'fb'[y > 0]+'lr'[s > 0], s*.44, y, .28):
                wheel(.28, .24, rim='steel', spokes=5, side=s, lugs=14)
            rod((s*.12, y*.8, .42), (s*.34, y, .3), .025, 'gunmetal'); rod((s*.14, y*.85, .7), (s*.32, y, .34), .028, 'paint#f0c020'); [torus(.036, .007, tuple(A((s*.14, y*.85, .7))*(1-t)+A((s*.32, y, .34))*t), 'steel', rot=(0, s*26, 0), seg=14, seg2=5) for t in (.25, .4, .55)]
            hull([(s*a, y+q, z) for a, q, z in ((.2, -.36, .62), (.2, .36, .62), (.58, -.3, .6), (.58, .3, .6), (.2, -.25, .72), (.2, .25, .72), (.52, -.2, .69), (.52, .2, .69))], c, .02)
    box(.34, 1.1, .24, (0, 0, .34), 'gunmetal', b=.04); hull([(s*a, y, z) for s in sides() for a, y, z in ((.17, -.7, .6), (.2, -.2, .58), (.12, -.72, .82), (.17, -.25, .9))], c, .02); box(.34, .8, .12, (0, .3, .74), 'leather#1c1e22', (3, 0, 0), b=.05); [rod((0, -.4, .8), (0, -.32, 1.05), .025, 'steel')]; rod((-.38, -.28, 1.06), (.38, -.28, 1.06), .015, 'steel'); [cyl(.02, .12, (s*.33, -.28, 1.06), 'rubber', axis='x', c=True) for s in sides()]
    [cyl(.055, .04, (s*.12, -.76, .72), 'glow#fff8dc*1.5', axis='y', c=True, seg=20) for s in sides()]; box(.24, .03, .05, (0, 1.0, .68), 'gloss#c8202a')
    for y0 in (-.6, .72):
        [rod((x, y0-.2, .8), (x, y0+.2, .8), .01, 'black') for x in np.linspace(-.3, .3, 6)]; [rod((-.32, y0+q*.2, .8), (.32, y0+q*.2, .8), .013, 'black') for q in sides()]; [rod((s*.28, y0+q*.15, .66), (s*.28, y0+q*.15, .8), .01, 'black') for s in sides() for q in sides()]
    tube([(-.3, -.98, .4), (-.3, -1.02, .6), (.3, -1.02, .6), (.3, -.98, .4)], .02, 'black', 8, 0); [box(.14, .4, .03, (s*.3, .0, .3), 'black', b=.008) for s in sides()]; cyl(.045, .4, (.2, .8, .52), 'chrome', axis='y')


@asset('vehicles', 'snowmobile-racing', VE+' skate-and-extreme-sports', 'winter sled snow')
def _():
    c, k = 'gloss#2a5ad8', 'plastic#1c1e24'
    loft([[(x*w, y, z0+z*h) for x, z in rrect(2, 2, .7, 4)] for y, w, h, z0 in ((-1.15, .1, .05, .42), (-1.0, .28, .13, .45), (-.6, .36, .2, .5), (-.2, .3, .22, .55), (.1, .18, .14, .56))], c, soft=60); hull([(s*a, y, z) for s in sides() for a, y, z in ((.26, -.7, .68), (.2, -.3, .74), (.15, -.25, 1.05))], 'gem#8ac0e0'); box(.3, 1.2, .16, (0, .62, .52), k, b=.05); box(.32, 1.1, .09, (0, .6, .66), 'leather#22242c', b=.04); hull([(s*a, y, z) for s in sides() for a, y, z in ((.2, .9, .5), (.24, 1.35, .42), (.2, .9, .56), (.24, 1.35, .47))], c, .01)
    track(1.7, .36, .34, (0, .55, .0), 'rubber', wheels=4, shoes=30)
    for s in sides():
        extr([(-1.55, .16), (-1.45, .05), (-1.2, .0), (-.3, .0), (-.3, .035), (-1.2, .035), (-1.4, .08), (-1.52, .18)], .13, (s*.42, 0, .005), c, 'yz', b=.005); rod((s*.42, -.85, .04), (s*.3, -.75, .48), .025, 'steel'); rod((s*.42, -.8, .06), (s*.2, -.65, .36), .018, 'gunmetal'); rod((s*.41, -.86, .1), (s*.32, -.78, .42), .034, 'gloss#e0a020'); rod((0, -.22, .8), (s*.34, -.12, .9), .014, 'black'); rod((s*.22, -.155, .865), (s*.36, -.115, .905), .021, 'rubber'); box(.13, .95, .03, (s*.26, .4, .24), 'steel', b=.008); box(.12, .02, .05, (s*.15, -1.07, .5), 'glow#e8f8ff*2', (0, 0, s*18), b=.008); extr([(-.9, .42), (-.4, .4), (-.2, .56), (-.75, .52)], .01, (s*.35, 0, 0), 'white', 'yz', b=0)
    rod((0, -.35, .72), (0, -.22, .82), .025, 'black'); box(.2, .02, .04, (0, 1.36, .45), 'glow#ff2a2a*1.6')


@asset('vehicles', 'jet-ski-watercraft', VE, 'water scooter beach summer')
def _():
    c = 'gloss#e8d020'
    loft([[(x*w, y, z0+(z*h if z < 0 else z*h*.6)) for x, z in rrect(2, 2, .6, 5)] for y, w, h, z0 in ((-1.45, .04, .04, .52), (-1.2, .22, .2, .42), (-.7, .42, .3, .34), (.2, .5, .3, .32), (1.1, .48, .28, .32), (1.35, .44, .22, .33))], 'white', soft=60); loft([[(x*w, y, z0+z*h) for x, z in rrect(2, 2, .7, 4)] for y, w, h, z0 in ((-1.42, .05, .03, .56), (-1.1, .22, .1, .58), (-.6, .34, .19, .64), (-.2, .26, .2, .68), (.1, .15, .13, .66))], c, soft=60); box(.3, 1.15, .22, (0, .55, .5), c, b=.06); box(.34, 1.1, .12, (0, .55, .7), 'leather#22242c', (2, 0, 0), b=.05)
    hull([(s*a, y, z) for s in sides() for a, y, z in ((.16, -.6, .84), (.13, -.35, .88), (.1, -.32, 1.0))], 'gem#5a9ac0'); rod((0, -.3, .82), (0, -.2, .96), .035, 'black'); [(rod((0, -.2, .96), (s*.33, -.1, 1.0), .016, 'black'), rod((s*.2, -.14, .985), (s*.35, -.095, 1.0), .023, 'rubber'), box(.12, 1.2, .02, (s*.34, .45, .5), 'rubber#3a3e46', b=.005), beam((s*.47, -.55, .4), (s*.515, .95, .38), .02, .06, 'gloss#e0342a', (0, 0, 1))) for s in sides()]; cyl(.09, .14, (0, 1.4, .22), 'gunmetal', axis='y', c=True); sheet(lambda u, v: ((u-.5)*2.4, -1.9+v*4.2, .1+.035*math.sin(u*13+v*6)+.03*math.sin(v*21-u*5)), 26, 40, 'gem#2a90b8', .02); [ball(rand(.04, .1), (rand(-.4, .4), 1.6+rand(0, .5), .15), 'plaster#f4fbff', s=(1, 1, .6), seg=10, rows=6) for _ in range(14)]


@asset('vehicles', 'roadster-vintage-green', VE, 'classic 1930s convertible car')
def _():
    c, k = 'gloss#1f4a34', 'chrome'
    for y in (-1.35, 1.2):
        for s in sides():
            with node('wheel_'+'fb'[y > 0]+'lr'[s > 0], s*.72, y, .36):
                torus(.3, .06, m='rubber', axis='x', seg=40, seg2=10); torus(.235, .018, m=k, axis='x', seg=36, seg2=7); [rod((s*.03, 0, 0), (0, .235*math.cos(a), .235*math.sin(a)), .005, k, seg=5) for a in np.arange(20)*TAU/20]; cyl(.045, .1, m=k, axis='x', c=True, seg=16)
            q = [(y+.44*math.cos(t), .36+.44*math.sin(t)) for t in np.linspace(math.pi+.1, .15, 12)]; q = q+[(y+.75, .33)] if y < 0 else q; P = [A((s*.72, a, b)) for a, b in q]; [beam(tuple(a), tuple(b), .28, .03, c, (0, 1, 1) if abs(b[1]-a[1]) < .02 else (0, -(b[2]-a[2]), b[1]-a[1])) for a, b in zip(P, P[1:])]
    [box(.24, 1.5, .04, (s*.72, .05, .3), 'black', b=.01) for s in sides()]; box(.7, 3.4, .14, (0, -.05, .34), 'gunmetal')
    loft([[(x*w, y, .72+z*h) for x, z in rrect(2, 2, .5, 4)] for y, w, h in ((-1.6, .22, .24), (-1.55, .24, .26), (-.5, .36, .29))], c, soft=50); [box(.012, .85, .02, (s*.33-s*.0, -1.0, .82), k, (0, 0, s*-6.5)) for s in sides()]; [box(.012, .04, .2, (s*(.275+.012*i), -1.3+.11*i, .62), 'black', (0, 0, s*-6), b=0) for s in sides() for i in range(6)]
    extr(A(rrect(.46, .5, .12, 4)), .04, (0, -1.62, .72), k, b=.01); [box(.012, .02, .42, (-.18+i*.045, -1.645, .51), 'black', b=0) for i in range(9)]
    for s in sides():
        lathe([(0, .16), (.06, .13), (.1, .04), (.105, 0), (0, 0)], (s*.36, -1.62, .8), k, 26, (-90, 0, 0)); cyl(.095, .015, (s*.36, -1.625, .8), 'glow#fff4c8*1.4', axis='y', c=True, seg=24); hull([(s*a, y, z) for a in (.3, .42) for y, z in ((-.5, .45), (.8, .45), (.95, .8), (.75, .98), (.1, .84), (-.5, .98))], c, .02); rod((s*.36, -.5, .98), (s*.33, -.42, 1.3), .014, k)
    hull([(s*a, y, z) for s in sides() for a, y, z in ((.42, .75, .45), (.42, .8, .97), (.36, 1.2, .9), (.26, 1.75, .62), (.26, 1.75, .45))], c, .02); box(.74, .06, .5, (0, -.5, .48), 'walnut'); extr(A(rrect(.68, .3, .04, 3, y=.15)), .012, (0, -.46, 1.0), 'glass', rot=(-14, 0, 0), b=0); beam((-.33, -.42, 1.3), (.33, -.42, 1.3), .02, .02, k); box(.62, .4, .12, (0, .35, .52), 'leather#8a4a24', b=.05); box(.62, .12, .4, (0, .6, .56), 'leather#8a4a24', (-12, 0, 0), b=.05); torus(.15, .012, (-.17, -.2, .92), 'walnut', rot=(62, 0, 0), seg=30, seg2=7); rod((-.17, -.2, .92), (-.17, -.48, .78), .012, k); [rod((-.17+.15*math.cos(a), -.2+.15*math.sin(a)*.47, .92+.15*math.sin(a)*.88), (-.17, -.2, .92), .006, k) for a in (0, 2.1, 4.2)]
    with at(0, 1.84, .66):
        torus(.27, .055, m='rubber', axis='y', seg=34, seg2=9); cyl(.2, .05, m=k, axis='y', c=True, seg=30)
    [beam((-.75, y, .32), (.75, y, .32), .04, .07, k, (0, 0, 1)) for y in (-1.9, 1.98)]; [rod((s*.3, y*.86, .32), (s*.3, y, .32), .015, k) for s in sides() for y in (-1.9, 1.98)]


@asset('city', 'garbage-truck-green', 'city-builder driving-and-truck-sim job-simulator', 'waste refuse lorry')
def _():
    g, d = 'paint#3a8a4a', 'gunmetal'
    box(1.0, 6.0, .3, (0, 0, .69), d); [(wheel(.5, .34, (s*.98, y, .5), rim='steel', spokes=0, side=s)) for s in sides() for y in (-2.1, 1.1, 2.15)]
    hull([(s*a, y, z) for s in sides() for a, y, z in ((1.15, -3.1, .65), (1.15, -1.75, .65), (1.15, -3.1, 1.7), (1.05, -2.85, 2.7), (1.1, -1.75, 2.75))], 'white', .05); box(1.95, .05, .85, (0, -2.965, 1.75), 'gloss#1a2a36', (-14, 0, 0), b=.01); [box(.03, .7, .7, (s*1.1, -2.35, 1.75), 'gloss#1a2a36', (0, s*-3, 0), b=.01) for s in sides()]; box(2.3, .12, .5, (0, -3.12, .5), d, b=.03); [cyl(.11, .05, (s*.85, -3.19, .8), 'glow#fff8dc*1.5', axis='y', c=True, seg=20) for s in sides()]; box(1.0, .04, .4, (0, -3.12, 1.1), 'black', b=.01); [box(.9, .02, .03, (0, -3.145, 1.16+.08*i), 'chrome') for i in range(4)]; [(rod((s*1.1, -3.0, 2.2), (s*1.35, -3.15, 2.2), .02, 'black'), box(.05, .15, .4, (s*1.37, -3.15, 1.9), 'black', b=.02)) for s in sides()]
    box(2.35, 3.6, 2.2, (0, .15, .95), g, b=.06); [box(.05, .1, 2.2, (s*1.18, -1.4+i*.62, .95), 'paint#2e7040', b=.015) for s in sides() for i in range(6)]; [box(.03, 1.6, .6, (s*1.2, .2, 1.75), 'white', b=.005) for s in sides()]
    for s in sides():
        with at(s*1.225, .2, 2.05, (0, 0, s*90)):
            for q in range(3):
                with at(rot=(0, q*120, 0)):
                    extr([(-.09, .12), (.06, .12), (.06, .09), (.13, .145), (.06, .2), (.06, .17), (-.09, .17)], .015, m=g, b=0)
    hull([(s*a, y, z) for s in sides() for a, y, z in ((1.12, 1.95, .75), (1.12, 1.95, 3.0), (1.12, 2.6, 3.05), (1.12, 3.2, 1.8), (1.12, 3.1, .75))], g, .04); box(1.9, .1, .9, (0, 3.13, .95), 'black', (-6, 0, 0), b=.02); [rod((s*1.0, 2.0, 2.9), (s*1.0, 3.05, 2.0), .06, 'chrome') for s in sides()]; [box(.3, .04, .12, (s*.9, 3.16, .78), 'gloss#c8202a') for s in sides()]; box(.6, .2, .12, (0, -2.4, 2.75), 'glow#ffa02a*1.5', b=.03); [box(.5, .4, .06, (s*.9, 3.25, .5), 'steel', b=.01) for s in sides()]
    [box(.2, .02, .1, (-.9+i*.36, 3.215, 1.72), 'paint#f0c020' if i % 2 else 'black', b=0) for i in range(6)]


@asset('vehicles', 'motor-scooter-mint', VE+' life-sim', 'italian moped retro city')
def _():
    c, k = 'gloss#8ad0b8', 'chrome'
    for y, n in ((-.62, 'wheel_front'), (.55, 'wheel_back')):
        with node(n, 0, y, .22):
            torus(.17, .05, m='rubber', axis='x', seg=32, seg2=10); cyl(.13, .06, m=k, axis='x', c=True, seg=28); cyl(.04, .09, m=c, axis='x', c=True, seg=16)
    sheet(lambda u, v: ((.075+.01*math.sin(v*3))*math.sin((u-.5)*2.6), -.62-.245*math.cos(-.7+v*2.4)*(.9+.1*math.cos((u-.5)*2.6)), .24+.245*math.sin(-.7+v*2.4)*(.85+.15*math.cos((u-.5)*2.6))+.02), 12, 16, c, .012)
    sheet(lambda u, v: ((u-.5)*(.36+.16*math.sin(v*math.pi)), -.36-.13*v-.05*math.cos((u-.5)*3.0), .26+.58*v), 14, 10, c, .018); box(.34, .5, .05, (0, -.14, .23), c, b=.02); [box(.03, .4, .012, (-.1+.066*i, -.14, .278), 'black', b=.004) for i in range(4)]
    for s in sides():
        ball(.24, (s*.1, .45, .43), c, s=(.55, 1.35, .8), seg=26, rows=15); box(.012, .3, .014, (s*.235, .42, .43), k, b=.003); rod((0, -.5, .92), (s*.3, -.42, .96), .016, k); rod((s*.18, -.45, .945), (s*.32, -.415, .962), .023, 'rubber'); rod((s*.12, -.47, .94), (s*.24, -.52, 1.16), .005, k); cyl(.05, .012, (s*.24, -.52, 1.2), k, axis='y', c=True, seg=20); rod((s*.05, -.62, .22), (s*.03, -.5, .5), .018, k)
    hull([(s*a, y, z) for s in sides() for a, y, z in ((.12, .1, .3), (.15, .15, .62), (.13, .75, .62), (.1, .8, .45), (.12, .6, .3))], c, .03); box(.26, .62, .1, (0, .42, .66), 'leather#8a4a2a', b=.045); rod((0, -.6, .3), (0, -.47, .92), .03, c); loft([[(x*w, y, .95+z*h) for x, z in circ(1, 18)] for y, w, h in ((-.62, .07, .065), (-.58, .085, .08), (-.48, .07, .06), (-.42, .03, .03))], c); cyl(.062, .012, (0, -.626, .95), 'glow#fff8dc*1.6', axis='y', c=True, seg=22); torus(.066, .008, (0, -.625, .95), k, axis='y', seg=24, seg2=6); box(.09, .03, .06, (0, .82, .52), 'gloss#d8202a', b=.012); box(.16, .01, .1, (0, .84, .36), 'white', b=.002)
    [rod((s*.09, .78, .68), (s*.09, 1.0, .7), .009, k) for s in sides()]; box(.24, .2, .012, (0, .92, .7), k, b=.004); box(.26, .24, .2, (0, .92, .715), 'leather#8a4a2a', b=.025); [box(.265, .02, .205, (0, .92+q*.06, .713), 'leather#5a2f1a', b=.004) for q in sides()]; cyl(.03, .3, (.13, .6, .2), k, axis='y', c=True); tube([(-.05, .1, .24), (-.12, .08, .12), (-.16, .06, .01)], .012, k, 7)


@asset('vehicles', 'tuk-tuk-auto-rickshaw', VE+' job-simulator', 'asian taxi three wheeler street')
def _():
    y, g = 'paint#f0c020', 'paint#2a7a4a'
    with node('wheel_front', 0, -1.15, .24): wheel(.24, .13, rim='steel', spokes=0)
    [(wheel(.25, .14, (s*.55, .75, .25), rim='steel', spokes=0, side=s)) for s in sides()]
    box(1.2, 1.7, .1, (0, .25, .32), g, b=.02); hull([(s*a, b, z) for s in sides() for a, b, z in ((.2, -1.45, .5), (.52, -.7, .35), (.28, -1.4, .95), (.55, -.75, 1.0), (.18, -1.3, .4))], g, .04); box(.44, .3, .06, (0, -1.15, .47), g, b=.02); box(.9, .5, .06, (0, -.6, .34), 'black')
    for s in sides():
        hull([(s*a, b, z) for a in (.56, .63) for b, z in ((.0, .35), (1.15, .35), (1.15, 1.0), (.3, 1.0), (.0, .62))], g, .02); rod((s*.5, -.8, .98), (s*.5, -.62, 1.78), .022, 'black'); rod((s*.58, .1, .6), (s*.56, .1, 1.78), .02, 'black'); rod((s*.58, 1.12, 1.0), (s*.56, 1.08, 1.78), .02, 'black'); cyl(.075, .05, (s*.3, -1.4, .82), 'glow#fff8dc*1.5', axis='y', c=True, seg=20); box(.04, .1, .13, (s*.68, -.8, 1.15), 'black', b=.015); rod((s*.52, -.78, 1.1), (s*.68, -.8, 1.2), .01, 'black'); box(.03, 1.0, .06, (s*.64, .62, .72), y, b=.005); [box(.1, .03, .1, (s*.5, 1.17, .6), 'gloss#d8202a')]
    sheet(lambda u, v: ((u-.5)*1.3, -.8+v*2.05, 1.78+.16*math.sin(u*math.pi)**.6-.05*(abs(v-.5)*2)**4), 18, 10, 'canvas#f0c020', .03); box(1.1, .04, .7, (0, 1.12, 1.0), 'canvas#f0c020', b=.005); extr(A(rrect(.98, .62, .05, 3, y=.31)), .012, (0, -.78, 1.02), 'glass', rot=(-13, 0, 0), b=0)
    box(.45, .4, .12, (0, -.35, .62), 'leather#8a2a2a', b=.04); box(.45, .35, .28, (0, -.35, .35), g, b=.02); box(1.05, .45, .13, (0, .75, .62), 'leather#8a2a2a', b=.05); box(1.05, .4, .25, (0, .8, .4), g); box(1.05, .1, .4, (0, 1.02, .7), 'leather#8a2a2a', b=.04); rod((0, -1.05, .9), (0, -.85, 1.05), .02, 'black'); rod((-.28, -.82, 1.06), (.28, -.82, 1.06), .014, 'black'); text('TAXI', .12, (0, -.83, 1.75), 'black', rot=(-8, 0, 0), t=.01); [ball(.018, (-.55+.11*i, -.83, 1.72-.03*math.sin(i*.31)), 'glow'+('#ff5a3a', '#5aff8a', '#5ab8ff')[i % 3]+'*1.6', seg=8, rows=6) for i in range(11)]


@asset('vehicles', 'monster-truck-crusher', 'physics-driving vehicular-combat arcade-racer', 'big wheels stunt flames')
def _():
    c = 'gloss#6a2ac8'
    for y in (-1.45, 1.45):
        for s in sides():
            with node('wheel_'+'fb'[y > 0]+'lr'[s > 0], s*1.2, y, .85): wheel(.85, .7, rim='chrome', spokes=6, side=s, hub=.5, lugs=20)
            [rod((s*.45, y+q*.3, 1.65), (s*.8, y+q*.1, .85), .05, 'gloss#f0c020') for q in sides()]; [torus(.075, .016, tuple(A((s*.45, y+q*.3, 1.65))*(1-t)+A((s*.8, y+q*.1, .85))*t), 'gloss#d8302a', rot=(0, s*24, 0), seg=16, seg2=6) for q in sides() for t in (.2, .32, .44, .56)]
        rod((-.95, y, .85), (.95, y, .85), .11, 'steel'); ball(.2, (0, y, .85), 'steel', seg=20, rows=12)
    [box(.12, 3.6, .14, (s*.4, 0, 1.45), 'black') for s in sides()]; [rod((s*.35, .3, 1.4), (s*.35, y, .9), .04, 'gloss#f0c020') for s in sides() for y in (-1.4, 1.4)]
    hull([(s*a, y, z) for s in sides() for a, y, z in ((.85, -2.2, 1.65), (.9, -.7, 1.6), (.85, -2.15, 2.1), (.92, -.75, 2.3), (.92, .75, 2.3), (.9, .8, 1.6))], c, .06); hull([(s*a, y, z) for s in sides() for a, y, z in ((.85, -.7, 2.28), (.68, -.15, 2.95), (.68, .65, 2.95), (.82, .8, 2.28))], 'gloss#14181e', .02); beam((0, -.2, 2.97), (0, .7, 2.97), 1.42, .08, c); [box(.1, 1.6, .6, (s*.88, 1.5, 1.65), c, b=.03) for s in sides()]; box(1.85, .1, .65, (0, 2.28, 1.65), c, b=.03); box(1.7, 1.5, .08, (0, 1.5, 1.62), 'black')
    for s in sides():
        for i in range(5):
            tube([(s*.935, -2.0+.05*i, 1.75+.09*i), (s*.955, -1.4+.06*i, 1.85+.07*i), (s*.955, -.8+.1*i, 1.8+.1*i), (s*.955, -.2+.12*i, 1.92+.07*i)], [.05, .05, .035, .002], 'gloss'+('#f0a020', '#f0d040')[i % 2], 7, 4, flat=.5)
        cyl(.12, .06, (s*.6, -2.19, 1.95), 'glow#fff8dc*1.6', axis='y', c=True, seg=22); tube([(s*.95, .4, 1.55), (s*1.0, .9, 1.7), (s*.98, 1.0, 3.0)], .06, 'chrome', 10); [cyl(.08, .06, (s*(.2+.3*i), -.05, 3.1), 'glow#fff8dc*1.8', axis='y', c=True, seg=18) for i in range(2)]
    [rod((-.65, .75+q, 3.05-q*.3), (.65, .75+q, 3.05-q*.3), .04, 'chrome') for q in (0,)]; [rod((s*.65, .75, 3.05), (s*.75, 1.9, 2.3), .04, 'chrome') for s in sides()]; box(1.0, .06, .3, (0, -2.18, 1.72), 'black', b=.01); [box(.06, .04, .28, (-.4+.1*i, -2.215, 1.73), 'chrome') for i in range(9)]; box(.6, .7, .3, (0, -1.4, 2.2), 'chrome', b=.05); [cyl(.09, .14, (s*.15, -1.4+q*.17, 2.48), 'gunmetal', seg=16, r2=.11) for s in sides() for q in sides()]


@asset('vehicles', 'cable-car-gondola', 'tycoon city-builder walking-sim', 'ski lift mountain resort')
def _():
    r = 'gloss#d8302a'
    with node('cabin', 0, 0, 2.6):
        with at(0, 0, -2.6):
            loft([[(x*w, y*d, z) for x, y in rrect(2, 2, .5, 5)] for z, w, d in ((.05, .7, .8), (.15, .85, .95), (.85, .95, 1.05))], r, soft=50); [box(.07, .07, .95, (s*.82, q*.92, .82), r, (q*3, s*-3, 0)) for s in sides() for q in sides()]; loft([[(x*w, y*d, z) for x, y in rrect(2, 2, .5, 5)] for z, w, d in ((1.72, .9, 1.0), (1.85, .85, .95), (1.95, .5, .6))], r, soft=50)
            [extr(A(rrect(1.5, .86, .1, 3, y=1.28)), .015, (0, q*.955, 0), 'glass', b=0) for q in sides()]; [extr(A(rrect(1.7, .86, .1, 3, y=1.28)), .015, (s*.855, 0, 0), 'glass', 'yz', b=0) for s in sides()]; box(.03, .04, .9, (.87, 0, .83), r); box(1.2, 1.4, .04, (0, 0, .2), 'black'); [box(.3, 1.4, .08, (s*.5, 0, .55), 'leather#3a3e46', b=.03) for s in sides()]; box(1.96, 1.2, .06, (0, 0, .5), 'white', b=.01); [cyl(.02, .5, (.985, q, .6), 'steel', c=True) for q in (-.1, .1)]; text('5', .26, (0, -1.05, .28), 'white', rot=(-4, 0, 0), t=.03)
        [tube([(.0, q*.45, -.75), (.0, q*.35, -.4), (0, 0, -.2)], .045, 'steel', 9, 0) for q in sides()]; tube([(0, 0, -.25), (0, 0, .3), (.18, 0, .6), (.18, 0, .95), (0, 0, 1.12)], .055, 'steel', 10)
        box(.16, .9, .14, (0, 0, 1.1), 'gunmetal', b=.03); [cyl(.11, .07, (0, y, 1.3), 'black', axis='x', c=True, seg=22) for y in (-.34, -.12, .12, .34)]; rod((0, -3.0, 1.42), (0, 3.0, 1.42), .03, 'steel')


@asset('vehicles', 'hovercraft-orange-rescue', VE+' naval-combat', 'amphibious boat fan')
def _():
    o, k = 'paint#e8661a', 'rubber'
    P = A(rrect(2.4, 4.6, .9, 6)); loft([[(p[0]*q, p[1]*q, z) for p in P] for z, q in ((.03, .88), (.12, 1.0), (.35, 1.08), (.55, 1.03), (.62, .95))], k, soft=80); extr(P*.97, .14, (0, 0, .68), o, 'xy', b=.03); extr(P*.88, .03, (0, 0, .76), 'metal#8a9096', 'xy', b=0)
    for i in range(44):
        a = i*TAU/44; p = P[int(i/44*len(P))]*1.05; q = P[int(i/44*len(P))]; n = q/np.linalg.norm(q); rod(tuple(q*.93)+(.05,), tuple(q*1.07)+(.42,), .035, k, .05, 7)
    hull([(s*a, y, z) for s in sides() for a, y, z in ((.7, -1.5, .75), (.8, .5, .75), (.72, -1.2, 1.2), (.78, .45, 1.25))], o, .04); hull([(s*a, y, z) for s in sides() for a, y, z in ((.7, -1.15, 1.2), (.74, .4, 1.22), (.55, -.75, 1.75), (.6, .35, 1.8))], 'gloss#1c2e3a', .02); beam((0, -.78, 1.8), (0, .4, 1.83), 1.24, .06, 'white'); [beam((s*.71, -1.15, 1.2), (s*.56, -.76, 1.78), .05, .05, o) for s in sides()]; [box(.05, .05, .6, (s*.68, -.2, 1.2), o, (0, s*-13, 0)) for s in sides()]
    for s in sides():
        with at(s*.55, 1.55, 1.45):
            lathe([(.5, -.2), (.56, -.22), (.58, 0), (.54, .22), (.5, .22), (.52, 0), (.5, -.2)], m='white', seg=40, rot=(-90, 0, 0)); [rod((0, -.12, 0), (.5*math.cos(a), -.12, .5*math.sin(a)), .015, 'steel') for a in np.arange(3)*TAU/3+.5]; beam((0, 0, -.52), (0, 0, -.72), .3, .1, o, (0, 1, 0))
            with node('fan_'+'lr'[s > 0], 0, .02, 0):
                cyl(.08, .2, m='gunmetal', axis='y', c=True, seg=18); [hull([(q*.02, 0, .06), (q*.05, .03*q, .3), (q*.06, .02*q, .47)] and [(x*c_-z*s_, y, x*s_+z*c_) for x, y, z in ((-.03, -.03, .07), (.03, .03, .07), (-.07, -.03, .46), (.05, .02, .46), (-.05, -.045, .3), (.06, .035, .3))], 'black', .003) for a in np.arange(5)*TAU/5 for c_, s_, q in ((math.cos(a), math.sin(a), 1),)]
            [box(.02, .3, .9, (x, .38, -.45), o, b=.004) for x in (-.2, .2)]
    rail([(s*1.0, y, .75) for s, y in ((-1, 1.0), (-1, -1.6), (-.6, -2.05), (.6, -2.05), (1, -1.6), (1, 1.0))], .025, 10, .5, 'white'); [box(.02, 1.0, .2, (s*.8, -.5, .92), 'white', (0, s*-4, 0), b=0) for s in sides()]; cyl(.05, .1, (0, 0, 1.85), 'glow#3a8aff*2'); rod((.4, .2, 1.8), (.4, .3, 2.7), .012, 'steel'); [torus(.2, .05, (s*.79, .1, 1.0), 'gloss#f4f4f0', axis='x', seg=26, seg2=8) for s in sides()]
