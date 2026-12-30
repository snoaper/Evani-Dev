"""Batch 10: pickups and people."""
from parts10 import *  # noqa: F401,F403


# ---- pickups
PU = '3d-platformer endless-runner party-minigames'


@asset('play', 'magnet-horseshoe-pickup', PU+' idle-and-incremental', 'power up attract coins')
def _():
    lathe([(0, 0), (.22, 0), (.2, .03), (0, .04)], m='gloss#3a4a8a', seg=30)
    with node('magnet', 0, 0, .42):
        P = [(math.cos(t)*.17, math.sin(t)*.17-.02) for t in np.linspace(math.pi, TAU, 21)]; Q = [(math.cos(t)*.085, math.sin(t)*.085-.02) for t in np.linspace(TAU, math.pi, 17)]
        extr([(-.17, .13)]+P+[(.17, .13), (.085, .13)]+Q+[(-.085, .13)], .1, m='gloss#d8242a', b=.012); [box(.085, .1, .08, (s*.1275, 0, .13), 'chrome', b=.01) for s in sides()]
        [tube([(s*.1275+.03*k, 0, .24+.03*abs(k)), (s*.1275+.055*k, 0, .29+.03*abs(k)), (s*.1275+.035*k, 0, .33+.03*abs(k)), (s*.1275+.06*k, 0, .38+.03*abs(k))], .007, 'glow#5ad0ff*1.9', 6, 0) for s in sides() for k in (-1, 0, 1)]


@asset('play', 'bomb-round-fuse', PU+' action-roguelite', 'explosive cartoon weapon')
def _():
    ball(.2, (0, 0, .2), 'gloss#1c1e28', seg=44, rows=28); cyl(.065, .06, (0, 0, .38), 'gunmetal', seg=26, r2=.06); rope([(0, 0, .43), (.01, 0, .5), (.05, .01, .55), (.1, .0, .54), (.13, -.01, .58)], .012); flame(.12, .028, (.13, -.01, .575)); [rod((.13, -.01, .6), (.13+.09*math.cos(a), -.01+.05*math.sin(a*2), .6+.09*math.sin(a)), .005, 'glow#ffd040*2', .001, 5) for a in np.arange(9)*TAU/9]; [ball(.03, (s*.065, -.183, .245), 'white', s=(1, .4, 1.3), seg=16, rows=10) for s in sides()]; [ball(.014, (s*.06, -.196, .24), 'black', s=(1, .4, 1.3), seg=12, rows=8) for s in sides()]; [box(.07, .02, .018, (s*.068, -.185, .29), 'black', (0, s*22, 0), c=True, b=.005) for s in sides()]


@asset('play', 'shield-bubble-pickup', PU+' twin-stick-shooter', 'power up protection sphere')
def _():
    lathe([(0, 0), (.24, 0), (.22, .03), (.12, .06), (0, .06)], m='gunmetal', seg=34); torus(.17, .012, (0, 0, .05), 'glow#3ac8ff*2', seg=34, seg2=6)
    with node('shield', 0, 0, .45):
        o = np.array(spline([(0, .16), (.07, .14), (.13, .145), (.13, .02), (.08, -.1), (0, -.17), (-.08, -.1), (-.13, .02), (-.13, .145), (-.07, .14)], 3, True)); extr(o, .04, m='chrome', b=.012); extr(inset(o, .02), .052, m='gloss#2a7ad8', b=.006); extr([(-.022, -.08), (.022, -.08), (.022, -.0), (.075, 0), (.075, .044), (.022, .044), (.022, .1), (-.022, .1), (-.022, .044), (-.075, .044), (-.075, 0), (-.022, 0)], .064, m='gloss#f4f8ff', b=.003)
        ball(.29, m='glass', seg=40, rows=26); [torus(.292, .0035, rot=r, m='glow#5ad8ff*1.6', seg=46, seg2=5) for r in ((20, 0, 0), (80, 30, 0), (100, -35, 0))]


@asset('play', 'clock-bonus-time', PU+' match-3', 'power up alarm timer')
def _():
    r = 'gloss#e8452a'
    with at(0, 0, .3):
        cyl(.2, .12, m=r, axis='y', c=True, seg=46, b=.02); cyl(.165, .125, m='gloss#fbf8ee', axis='y', c=True, seg=44); [box(.012 if i % 3 else .02, .006, .025 if i % 3 else .035, (.138*math.sin(i*TAU/12), -.064, .138*math.cos(i*TAU/12)), 'black', (0, i*30, 0), c=True, b=0) for i in range(12)]
        with node('hands', 0, -.07, 0):
            box(.018, .008, .11, (.0, 0, .045), 'black', c=True, b=.002); box(.02, .008, .08, (.03, 0, .0), 'black', (0, 90, 0), c=True, b=.002) ; cyl(.016, .016, m=r, axis='y', c=True)
        for s in sides():
            with at(s*.13, 0, .19, (0, s*36, 0)):
                lathe([(0, .055), (.03, .052), (.065, .02), (.07, 0), (0, 0)], m='gold', seg=26); ball(.012, (0, 0, .058), 'gold', seg=10, rows=7)
            rod((s*.12, 0, -.16), (s*.17, 0, -.285), .02, 'gold', .014); ball(.02, (s*.17, 0, -.28), 'gold', seg=12, rows=8)
        rod((0, 0, .2), (0, 0, .27), .008, 'gold'); cyl(.022, .04, (0, 0, .27), 'gold', axis='x', c=True); tube([(-.06, 0, .27), (-.05, 0, .33), (0, 0, .36), (.05, 0, .33), (.06, 0, .27)], .01, 'gold', 8)
        [extr([(-.016, 0), (.016, 0), (.016, .03), (.046, .03), (.046, .06), (.016, .06), (.016, .09), (-.016, .09), (-.016, .06), (-.046, .06), (-.046, .03), (-.016, .03)], .03, (.26, 0, .12), 'glow#7aff5a*1.4', b=.003)]


@asset('play', 'map-pin-marker', PU+' open-world-adventure city-builder', 'location waypoint ui')
def _():
    r = 'gloss#e0342a'
    torus(.16, .016, (0, 0, .016), 'glow#ff7a5a*1.3', seg=36, seg2=7); torus(.25, .01, (0, 0, .012), 'glow#ff7a5a*1', seg=40, seg2=6)
    with node('pin', 0, 0, .04):
        lathe([(0, 0), (.012, .015), (.06, .16), (.13, .29), (.165, .4), (.16, .48), (.11, .56), (.05, .59), (0, .595)], m=r, seg=44, sm=2); [cyl(.085, .05, (0, s*.155, .41), 'gloss#fbf8f4', axis='y', c=True, seg=34, b=.01) for s in sides()]


@asset('play', 'arrow-pointer-3d', PU, 'direction waypoint guide ui')
def _():
    lathe([(0, 0), (.2, 0), (.18, .03), (0, .035)], m='gloss#2a3a5a', seg=32); torus(.17, .01, (0, 0, .034), 'glow#5affb0*1.7', seg=32, seg2=6)
    with node('arrow', 0, 0, .5):
        extr([(0, -.3), (.22, -.04), (.09, -.04), (.09, .26), (-.09, .26), (-.09, -.04), (-.22, -.04)], .12, m='gloss#2ac870', b=.02); extr([(0, -.24), (.16, -.065), (.06, -.065), (.06, .23), (-.06, .23), (-.06, -.065), (-.16, -.065)], .132, m='gloss#8af0b0', b=.004)


@asset('scifi', 'battery-energy-pickup', PU+' arena-fps', 'power up charge cell')
def _():
    with node('battery', 0, 0, .05):
        cyl(.1, .36, m='gloss#22262e', seg=36, b=.012); [cyl(.106, .05, (0, 0, z), 'chrome', seg=36, b=.008) for z in (-.003, .315)]; cyl(.045, .04, (0, 0, .36), 'chrome', seg=24); [cyl(.103, .045, (0, 0, .07+i*.06), 'glow'+c+'*1.5', seg=36) for i, c in enumerate(('#ff5a3a', '#ffc83a', '#a0f03a', '#3af08a'))]; [box(.03, .015, .26, (.103*math.cos(a), .103*math.sin(a), .05), 'gunmetal', (0, 0, math.degrees(a)+90), b=.004) for a in np.arange(4)*TAU/4]
        extr([(.012, .11), (-.05, -.01), (-.008, -.01), (-.02, -.11), (.05, .02), (.006, .02)], .02, (0, -.116, .18), 'gloss#fbf4d0', b=.003)
    lathe([(0, 0), (.16, 0), (.15, .03), (.12, .04), (0, .04)], m='gunmetal', seg=32); torus(.135, .008, (0, 0, .036), 'glow#3af08a*1.8', seg=32, seg2=6)


@asset('play', 'easter-eggs-painted', PU+' life-sim', 'spring basket holiday')
def _():
    lathe([(0, .015), (.17, .015), (.2, .06), (.23, .15), (.24, .15), (.21, .05), (.18, 0), (0, 0)], m='straw', seg=40); [torus(.19+.0125*i, .012, (0, 0, .03+i*.03), 'straw', seg=40, seg2=6) for i in range(5)]; tube([(-.23, 0, .14), (-.21, 0, .32), (0, 0, .43), (.21, 0, .32), (.23, 0, .14)], .013, 'straw', 9, 5)
    [leaf(rand(.08, .14), .012, (.17*math.sqrt(i/60)*math.cos(i*2.4), .17*math.sqrt(i/60)*math.sin(i*2.4), .09), 'leaf#6ab04a', (0, -rand(15, 80), rand(0, 360)), t=0, droop=.4) for i in range(60)]
    def egg(p, r, c, d, k):
        with at(*p, r):
            f = lambda z: .052*math.sqrt(max(0, 1-(z/.066)**2))*(1-.16*z/.066)
            lathe([(f(z), z) for z in np.linspace(-.066, .066, 15)], m='gloss'+c, seg=28)
            if k == 0: [lathe([(f(z0-.004)-.002, z0-.0045), (f(z0-.004)+.0012, z0-.004), (f(z0+.004)+.0012, z0+.004), (f(z0+.004)-.002, z0+.0045)], m='gloss'+d, seg=28) for z0 in (-.03, 0, .03)]
            elif k == 1: [ball(.0085, (f(z)*math.cos(a+z*30), f(z)*math.sin(a+z*30), z), 'gloss'+d, seg=8, rows=5) for z in (-.036, -.012, .014, .038) for a in np.arange(8)*TAU/8]
            else: tube([((f(z)+.0005)*math.cos(t), (f(z)+.0005)*math.sin(t), z) for t in np.linspace(0, TAU, 25) for z in (.012*math.cos(t*6),)], .0035, 'gloss'+d, 6, 2); [lathe([(f(z0-.003)-.002, z0-.0035), (f(z0-.003)+.0012, z0-.003), (f(z0+.003)+.0012, z0+.003), (f(z0+.003)-.002, z0+.0035)], m='gloss'+d, seg=28) for z0 in (-.032, .032)]
    egg((-.09, -.05, .15), (20, 30, 0), '#f07aa0', '#fbf4e0', 0); egg((.05, -.09, .155), (30, -20, 0), '#5ab8e8', '#f8e060', 1); egg((.09, .05, .15), (-20, -20, 30), '#f8d050', '#e85a7a', 2); egg((-.04, .08, .155), (-30, 10, 0), '#8ad070', '#fbf4e0', 1); egg((.0, .0, .19), (10, 5, 0), '#a880e0', '#f8e060', 2); egg((.3, -.12, .054), (0, 78, 25), '#f08a4a', '#fbf4e0', 0)


@asset('play', 'wheel-of-fortune-prize', 'party-minigames idle-and-incremental one-tap-casual', 'spin lucky casino carnival')
def _():
    box(1.1, .6, .1, m='walnut', b=.02); [beam((s*.42, .1, .1), (s*.08, .1, 1.35), .09, .07, 'walnut', (0, 1, 0)) for s in sides()]
    C = ('#e0342a', '#f0a020', '#f8e040', '#4ab050', '#3a9ae0', '#8a5ad0')
    with node('wheel', 0, -.02, 1.35):
        for i in range(12):
            a, b = i*TAU/12, (i+1)*TAU/12
            extr([(0, 0)]+[(.72*math.sin(t), .72*math.cos(t)) for t in np.linspace(a, b, 5)], .06, m='gloss'+C[i % 6], b=0); q = (a+b)/2
            text(('10', '50', '5', '99', '20', 'WIN')[i % 6], .1, (.56*math.sin(q)-.05*math.sin(q), -.035, .56*math.cos(q)-.05*math.cos(q)), 'white', rot=(0, math.degrees(q), 0), t=.012); cyl(.016, .07, (.72*math.sin(a), -.05, .72*math.cos(a)), 'gold', axis='y', c=True, seg=10); ball(.018, (.76*math.sin(q), -.045, .76*math.cos(q)), 'glow#fff0b0*1.7', seg=8, rows=6)
        torus(.76, .04, m='gold', axis='y', seg=56, seg2=9); cyl(.12, .12, m='gold', axis='y', c=True, seg=28); extr(star(5, .08, .035), .14, m='gloss#e0342a', b=.004)
    extr([(-.06, .1), (.06, .1), (0, -.12)], .05, (0, -.09, 2.14), 'gloss#e0342a', b=.008); beam((0, .1, 1.3), (0, .1, 2.22), .1, .05, 'walnut', (0, 1, 0)); beam((0, .1, 2.18), (0, -.1, 2.18), .09, .05, 'walnut')


@asset('play', 'gem-pile-loot', PU+' match-3 dungeon-crawler', 'jewels treasure diamonds emerald')
def _():
    cyl(.3, .012, m='cloth#5a1a3a', seg=36, r2=.29); G = ('#e03a4a', '#3ac070', '#3a7ae8', '#f0b030', '#b04ae0', '#e8f4ff')
    def gem(p, r, s, c, n=8):
        with at(*p, r, s):
            e = np.arange(n)*TAU/n
            hull(np.vstack([np.c_[np.cos(e)*.62, np.sin(e)*.62, np.full(n, .36)], np.c_[np.cos(e+.2), np.sin(e+.2), np.full(n, .1)], np.c_[np.cos(e+.2), np.sin(e+.2), np.full(n, .02)], [[0, 0, -.8]]]), 'gem'+c)
    k = 0
    for z, q, n in ((.045, .19, 12), (.05, .09, 6), (.1, .13, 8), (.15, .06, 4), (.2, 0, 1)):
        for i in range(n):
            a = i*TAU/n+z*30; gem((q*math.cos(a), q*math.sin(a), z), (rand(-60, 60), rand(-60, 60), rand(0, 360)), rand(.04, .056), G[k % 6], 6 if k % 3 else 8); k += 1
    [cyl(.025, .005, (.25*math.cos(a), .25*math.sin(a), .014), 'gold', rot=(rand(-6, 6), rand(-6, 6), 0), seg=20) for a in np.arange(9)*TAU/9]; torus(.05, .006, (.2, -.16, .02), 'gold', rot=(12, 0, 0), seg=28, seg2=7); gem((.2, -.212, .035), (80, 0, 0), .016, '#e8f4ff')
# ---- people
CH = 'open-world-rpg life-sim'


@asset('characters', 'paladin-holy-knight', CH+' loot-action-rpg', 'human armour hammer hero')
def _():
    c, r, l = person(1.85, top='#c8ccd4', low='#8a90a0', shoe='#8a90a0', hair='#c8a050', hs='short', sleeve='#aab0bc', belt='leather#5a3a20', beard=('#c8a050', .6), arms=(((-.25, 0, .63), (-.26, -.15, .62)), ((.25, 0, .63), (.24, -.17, .56))))
    m, g = 'chrome', 'gold'
    loft([[(x*w, y*d+.01, z) for x, y in rrect(2, 2, .8, 4)] for z, w, d in ((1.0, .17, .14), (1.12, .17, .14), (1.32, .22, .165), (1.47, .2, .14), (1.53, .1, .09))], m, sm=2)
    for s in sides():
        ball(.13, (s*.26, 0, 1.47), m, s=(1.05, 1, .8), rot=(0, s*24, 0), seg=24, rows=13); torus(.125, .012, (s*.275, 0, 1.44), g, rot=(0, s*24, 0), seg=26, seg2=6); loft([[(s*.1+x*w, y*w-.01, z) for x, y in circ(1, 16)] for z, w in ((.1, .06), (.3, .078), (.48, .072), (.53, .08), (.58, .07))], m); ball(.055, (s*.1, -.05, .53), g, seg=14, rows=9)
    sheet(lambda u, v: ((u-.5)*(.2+.04*v), -.165-.03*v+.01*math.cos(u*9), 1.02-.5*v), 10, 8, 'cloth#2a4a9a', .01); extr([(-.02, 0), (.02, 0), (.02, .1), (.06, .1), (.06, .14), (.02, .14), (.02, .2), (-.02, .2), (-.02, .14), (-.06, .14), (-.06, .1), (-.02, .1)], .03, (0, -.165, 1.2), g, b=.004)
    sheet(lambda u, v: ((u-.5)*(.42+.35*v), .16+.14*v+.03*math.cos(u*16)*v, 1.52-1.35*v), 26, 10, 'cloth#2a4a9a', .012)
    x, y, z = r
    rod((x, y, z-.75), (x, y, z+.75), .02, 'walnut'); [torus(.022, .008, (x, y, z+q), g, seg=14, seg2=6) for q in (-.7, .5)]; box(.34, .17, .18, (x, y, z+.66), m, b=.02); [box(.03, .19, .2, (x+s*.12, y, z+.65), g, b=.006) for s in sides()]; ball(.04, (x, y-.09, z+.75), 'gem#4ab0ff', s=(1, .5, 1), seg=16, rows=10)


@asset('characters', 'bard-lute-player', CH+' rhythm-action', 'human musician feather hat')
def _():
    c, r, l = person(1.72, top='#8a2a4a', low='#3a5a4a', shoe='#5a3a20', hair='#6a3a1c', hs='long', sleeve='#e8dcc0', belt='leather#c89a4a', arms=(((-.21, .0, .63), (-.03, -.18, .62)), ((.22, -.02, .63), (.28, -.17, .72))))
    r_, k = .115, 'cloth#3a5a4a'
    with at(0, .02, c[2]+.05, (-10, 6, 0)):
        lathe([(0, .12), (.07, .115), (.105, .03), (.11, .0), (.19, .012), (.2, .005), (.19, 0), (0, 0)], m=k, seg=34); torus(.107, .012, (0, 0, .02), 'leather#c89a4a', seg=30, seg2=6); leaf(.32, .06, (.1, .03, .04), 'leaf#f0e8d8', (0, -50, 60), droop=.5, t=.002)
    o = A(l)-A(r); d = o/np.linalg.norm(o)
    p = A(r)+[0, -.02, -.02]; a = math.degrees(math.atan2(d[2], d[0]))
    with at(*p, rot=(0, -a, 0)):
        loft([[(x, y*w*.55-.0, z*w) if y > 0 else (x, y*w*.06, z*w) for z, y in circ(1, 22)] for x, w in ((-.2, .02), (-.18, .08), (-.1, .14), (0, .135), (.1, .08), (.17, .03))], 'wood#c08a48', sm=2); cyl(.038, .006, (-.05, -.012, 0), 'black', axis='y', c=True, seg=22); box(.34, .02, .035, (.31, -.004, -.017), 'ebony', b=.004); box(.1, .02, .05, (.5, .025, -.025), 'walnut', (0, 0, 40), b=.004); [rod((-.15, -.018, (i-2)*.008), (.47, -.018, (i-2)*.006), .0011, 'white', seg=4) for i in range(5)]; box(.012, .012, .07, (-.15, -.012, -.035), 'ebony', b=.002)
    lathe([(.1, .02), (.16, -.03), (.17, -.05), (.1, -.02)], (0, 0, 1.44), 'cloth#e8dcc0', 34, flute=(12, .1)); sheet(lambda u, v: ((u-.5)*(.34+.2*v), .14+.1*v+.025*math.cos(u*13)*v, 1.4-.75*v), 20, 8, 'cloth#c89a3a', .01)


@asset('characters', 'barbarian-fur-axe', CH+' loot-action-rpg action-roguelite', 'human warrior strong tribal')
def _():
    c, r, l = person(1.9, sk='#c88a62', top='#c88a62', low='#6a4a30', shoe='#5a4030', hair='#7a2a14', hs='long', w=1.18, beard=('#7a2a14', 1.4), sleeve='#c88a62', belt='leather#4a2f1c', stance=.14, arms=(((-.29, 0, .63), (-.31, -.15, .6)), ((.29, .01, .62), (.33, -.08, .5))))
    for i in range(34):
        a = i*2.4; q = rand(.13, .25); leaf(.2, .075, (q*math.cos(a), .04+q*.75*math.sin(a), 1.67-.25*q-rand(0, .04)), 'fur'+pick('#6a5240', '#8a6e54', '#4a382c'), (0, 38+rand(-12, 12), math.degrees(a)), droop=.25, t=.006)
    [leaf(.3, .12, (.15*math.cos(a), .115*math.sin(a), .98), 'fur'+('#6a5240', '#8a6e54')[i % 2], (0, 82, math.degrees(a)), droop=0, t=.01) for i, a in enumerate(np.arange(12)*TAU/12)]
    beam((.2, -.17, 1.52), (-.14, -.19, 1.05), .05, .015, 'leather#4a2f1c', (0, 1, 0)); torus(.035, .008, (.03, -.2, 1.28), 'iron', axis='y', seg=16, seg2=6); [(torus(.062, .02, tuple(A(h)+[0, .05, .05]), 'leather#4a2f1c', axis='z', seg=18, seg2=7)) for h in (r, l)]; [tube([(s*.11, -.0+.06*math.cos(t), .12+.03*t), (s*.11+.07*math.sin(t+1), .06*math.cos(t+1), .15+.03*t)], .008, 'leather#3a2416', 5, 0) for s in sides() for t in range(9)]; [tube([(s*.045, c[1]-.113, c[2]+.03), (s*.06, c[1]-.108, c[2]-.05)], .008, 'paint#2a5a9a', 6, 0) for s in sides()]
    x, y, z = r
    with at(x, y, z, (12, 0, 0)):
        rod((0, 0, -.5), (0, 0, .8), .022, 'walnut'); [extr([(0, -.09), (.1, -.05), (.2, -.17), (.25, 0), (.2, .17), (.1, .05), (0, .09)], .025, (0, 0, .66), 'steel', b=.007, rot=(0, a, 0)) for a in (0, 180)] ; cyl(.035, .2, (0, 0, .56), 'iron'); rope([(.024*math.cos(t), .024*math.sin(t), -.1+.012*t) for t in np.linspace(0, 18, 50)], .006)


@asset('characters', 'queen-royal-gown', CH+' visual-novel grand-strategy', 'human crown throne regal')
def _():
    c, r, l = person(1.72, sk='#8a5a3c', top='#5a1a6a', low='#5a1a6a', shoe='#d8b040', hair='#1c1410', hs='bun', sleeve='#5a1a6a', robe='#5a1a6a', belt='gold', arms=(((-.2, .0, .64), (-.24, -.14, .66)), ((.2, .0, .62), (.08, -.17, .6))))
    g = 'gold'
    lathe([(.135, 0), (.16, -.2), (.24, -.5), (.36, -.85), (.42, -1.0), (.4, -1.0), (.2, -.45), (.12, 0)], (0, .0, 1.02), 'cloth#6a2080', 90, flute=(16, .035)); torus(.415, .014, (0, 0, .03), g, seg=60, seg2=6); sheet(lambda u, v: ((u-.5)*(.13+.16*v), -.15-.215*v**1.1-.02*math.cos(u*3), .98-.92*v), 8, 12, 'cloth#e8d8b0', .01)
    [ball(.012, (0, -.2-.215*v**1.1, .98-.92*v), g, seg=8, rows=6) for v in np.linspace(.08, .92, 9)]
    with at(0, .015, c[2]+.085):
        lathe([(.088, 0), (.098, 0), (.1, .03), (.09, .03), (.088, 0)], m=g, seg=36)
        for i in range(8):
            a = i*TAU/8-math.pi/2
            extr([(-.032, 0), (.032, 0), (.018, .045), (0, .085 if i % 2 else .11), (-.018, .045)], .008, (.095*math.cos(a), .095*math.sin(a), .025), g, b=.001, rot=(0, 0, math.degrees(a)+90)); ball(.011, (.099*math.cos(a), .099*math.sin(a), .14 if i % 2 == 0 else .113), 'gem#e03a5a' if i % 2 == 0 else 'gloss#f8f4ec', seg=10, rows=7)
    lathe([(.09, .0), (.15, .1), (.2, .13), (.2, .12), (.15, .085), (.1, -.02)], (0, .03, 1.44), 'cloth#f4ecdc', 40, flute=(18, .05)); [ball(.009, (.075*math.sin(a), -.075*math.cos(a)-.02, 1.42-.045*math.cos(a)), 'gloss#f8f4ec', seg=8, rows=6) for a in np.linspace(-1.4, 1.4, 13)]; ball(.018, (0, -.14, 1.36), 'gem#e03a5a', s=(1, .5, 1.3), seg=14, rows=9)
    x, y, z = r
    rod((x, y, z-.35), (x, y, z+.4), .011, g); ball(.035, (x, y, z+.43), 'gem#e03a5a', seg=18, rows=12); [torus(.036, .005, (x, y, z+.43), g, axis=q, seg=20, seg2=5) for q in 'xy']; ball(.014, (x, y, z+.48), g, seg=10, rows=7)


@asset('characters', 'dwarf-miner-pickaxe', CH+' dungeon-crawler colony-sim', 'fantasy beard helmet')
def _():
    c, r, l = person(1.2, top='#8a5a2a', low='#4a4038', shoe='#3a2a1e', hair='#c8702a', hs='short', w=1.45, belly=.06, beard=('#c8702a', 2.3), sleeve='#c8b890', belt='leather#3a2416', stance=.13, head=1.35, arms=(((-.28, 0, .6), (-.31, -.18, .58)), ((.28, 0, .6), (.3, -.17, .5))))
    with at(0, .01, c[2]+.03):
        lathe([(0, .125), (.06, .115), (.115, .06), (.128, 0), (.145, -.005), (.14, -.015), (0, -.015)], m='brass', seg=34); cyl(.034, .04, (0, -.135, .055), 'iron', axis='y', c=True, seg=22); cyl(.029, .008, (0, -.157, .055), 'glow#fff0a0*2', axis='y', c=True, seg=20); torus(.124, .008, (0, 0, .02), 'copper', seg=34, seg2=6)
    x, y, z = r
    with at(x, y, z, (24, 0, 0)):
        rod((0, 0, -.35), (0, 0, .45), .018, 'oak'); tube([(0, -.3, .33), (0, -.16, .42), (0, 0, .45), (0, .16, .42), (0, .3, .33)], [.004, .022, .03, .022, .004], 'steel', 8, 4); box(.05, .06, .08, (0, 0, .41), 'iron', b=.01)
    x, y, z = l
    torus(.03, .005, (x, y, z-.03), 'iron', axis='x', seg=14, seg2=5); cyl(.045, .11, (x, y, z-.2), 'glow#ffc860*1.4', seg=16); [cyl(.052, .016, (x, y, z-.2+q), 'iron', seg=16) for q in (-.012, .11)]
    cyl(.17, .3, (0, .26, .5), 'canvas#7a6a4a', seg=20); [ball(.05, (-.09+.06*i, .26+.05*(-1)**i, .8), 'gem'+q, seg=6, rows=4) for i, q in enumerate(('#3ac0e0', '#e04a7a', '#7ae04a', '#f0b030'))]


@asset('characters', 'firefighter-hose-helmet', 'job-simulator city-builder life-sim', 'human rescue uniform')
def _():
    k, y_ = '#c8a04a', 'glow#e8f05a*.5'
    c, r, l = person(1.8, top=k, low=k, shoe='#1c1c20', hair='#2a1c14', hs='short', sleeve=k, belt='leather#1c1c20', stance=.12, w=1.08, arms=(((-.24, 0, .62), (-.12, -.22, .58)), ((.24, 0, .62), (.1, -.27, .6))))
    for z, a, b in ((1.12, .172, .15), (1.3, .19, .165)):
        tube([(a*math.cos(t), b*math.sin(t), z) for t in np.linspace(0, TAU, 25)][:-1], .013, y_, 7, 2, True)
    [torus(.075, .012, (s*.112, 0, z), y_, seg=22, seg2=6) for s in sides() for z in (.3, .55)]
    with at(0, .015, c[2]+.062):
        R = 'gloss#c8241c'; ball(.125, m=R, s=(1.05, 1.17, 1.02), seg=30, rows=14, lo=-4); sheet(lambda u, v: ((.12+.05*v)*math.sin(u*TAU), (.135+(.05+.055*max(0, math.cos(u*TAU)))*v)*math.cos(u*TAU), .0-.02*v), 40, 3, R, .008); tube([(0, -.13, .04), (0, -.06, .118), (0, .06, .118), (0, .14, .03)], .011, R, 8); extr([(-.035, 0), (.035, 0), (.04, .07), (0, .1), (-.04, .07)], .012, (0, -.142, .015), 'gold', rot=(-14, 0, 0), b=.003)
    [cyl(.07, .42, (s*.0+s*.085, .22, 1.02), 'gloss#e8c020', seg=22) for s in sides()]; [ball(.07, (s*.085, .22, 1.44), 'gloss#e8c020', seg=20, rows=12) for s in sides()]; [tube([(s*.1, .15, 1.45), (s*.13, -.0, 1.53), (s*.13, -.15, 1.38), (s*.15, -.05, 1.1), (s*.12, .15, 1.05)], .016, 'leather#1c1c20', 7, flat=2) for s in sides()]
    h = (A(r)+A(l))/2
    rod(tuple(h+[0, .1, -.0]), tuple(h+[0, -.32, .02]), .024, 'brass', .017); cyl(.034, .05, tuple(h+[0, -.33, .02]), 'chrome', axis='y', c=True); torus(.032, .008, tuple(h+[0, .06, 0]), 'chrome', axis='y', seg=18, seg2=6); tube([tuple(h+[0, .1, 0]), (-.3, .1, .85), (-.42, .3, .3), (-.3, .45, .04), (.1, .5, .04), (.42, .3, .04), (.3, .02+.6, .04), (-.2, .68, .04)], .026, 'cloth#d8c8a0', 9, 5)


@asset('characters', 'doctor-white-coat', 'life-sim job-simulator tycoon', 'human hospital medic')
def _():
    c, r, l = person(1.72, sk='#b07a50', top='#6ab0c0', low='#3a4a5a', shoe='#e8e8e8', hair='#1c1614', hs='pony', sleeve='#f4f6f8', belt='cloth#f4f6f8', arms=(((-.2, .01, .63), (-.1, -.19, .62)), ((.2, .01, .62), (.21, -.04, .47))))
    w = 'cloth#f4f6f8'
    def coat(u, v):
        a = .34+(TAU-.68)*u; q = float(np.interp(v, [0, .25, .5, 1], [.125, .165, .165, .235])); return (q*math.sin(a), .01-q*.8*math.cos(a), 1.42-.86*v)
    sheet(coat, 40, 12, w, .012); [hull([(s*x, y, z) for x, y, z in ((.035, -.115, 1.46), (.1, -.13, 1.39), (.055, -.155, 1.22), (.045, -.145, 1.22), (.05, -.11, 1.46))], w) for s in sides()]; [box(.075, .012, .08, (s*.105, -.155, .93), w, (0, 0, s*28), b=.003) for s in sides()]; box(.05, .01, .035, (.095, -.143, 1.27), 'plastic#3a7ac0', (0, 0, 22), b=.002)
    tube([(-.07, .03, 1.46), (-.085, -.1, 1.42), (-.06, -.165, 1.28), (0, -.175, 1.2)], .008, 'rubber#2a2e36', 7); tube([(.07, .03, 1.46), (.085, -.1, 1.42), (.06, -.17, 1.25), (.05, -.175, 1.12)], .008, 'rubber#2a2e36', 7); cyl(.02, .01, (.05, -.182, 1.11), 'chrome', axis='y', c=True, seg=18)
    with at(*(A(r)+[.02, -.03, .02]), rot=(28, 0, 12)):
        box(.2, .012, .28, (0, 0, -.06), 'wood#a87848', b=.003); box(.18, .006, .24, (0, -.008, -.05), 'white', b=0); box(.07, .02, .025, (0, -.008, .19), 'chrome', b=.004); [box(.13, .002, .006, (0, -.0125, .13-.03*i), 'black', b=0) for i in range(5)]


@asset('characters', 'construction-worker-hardhat', 'job-simulator tycoon city-builder', 'human builder vest')
def _():
    c, r, l = person(1.78, sk='#d8a078', top='#3a5a8a', low='#3a4458', shoe='#a8702a', hair='#4a2f1c', hs='short', beard=('#4a2f1c', .5), belt='leather#8a5a2a', w=1.05, arms=(((-.23, 0, .62), (-.2, -.16, .66)), ((.23, .0, .6), (.25, -.05, .46))))
    def vest(u, v):
        a = .16+(TAU-.32)*u; q = float(np.interp(v, [0, .2, 1], [.165, .212, .19])); return (q*1.02*math.sin(a), .01-q*.88*math.cos(a), 1.44-.42*v)
    sheet(vest, 40, 8, 'cloth#f07a1a', .012); [tube([tuple(A(vest(u, v))*[1.05, 1.05, 1]) for u in np.linspace(.01, .99, 25)], .016, 'glow#e8f05a*.5', 6, 0, flat=.4) for v in (.5, .85)]
    with at(0, .015, c[2]+.06):
        y = 'gloss#f0c020'; ball(.128, m=y, s=(1, 1.1, .95), seg=32, rows=15, lo=-2); sheet(lambda u, v: ((.115+.03*v)*math.sin(u*TAU), (.13+(.02+.06*max(0, -math.cos(u*TAU)))*v)*math.cos(u*TAU), .0-.01*v), 40, 3, y, .008); [tube([(x, -.12, .05), (x, -.06, .112), (x, .06, .112), (x, .12, .05)], .008, y, 7) for x in (-.03, 0, .03)]
    x, y, z = r
    with at(x, y, z, (30, 0, 0)):
        rod((0, 0, -.12), (0, 0, .22), .014, 'wood#c89a5a'); box(.05, .14, .05, (0, 0, .2), 'steel', b=.008); tube([(0, .06, .225), (0, .12, .22), (0, .16, .19)], [.02, .014, .004], 'steel', 7)
    x, y, z = l
    box(.2, .42, .16, (x+.01, y, z-.22), 'gloss#c8302a', b=.01); tube([(x, y-.09, z-.06), (x, y-.08, z-.005), (x, y+.08, z-.005), (x, y+.09, z-.06)], .012, 'black', 8); [box(.21, .03, .044, (x+.01, y+q, z-.1), 'chrome', b=.004) for q in (-.13, .13)]; [box(.07, .04, .1, (q, -.165, .88), 'leather#8a5a2a', b=.012) for q in (-.13, .13)]


@asset('characters', 'fairy-winged-forest', CH+' visual-novel puzzle-platformer', 'fantasy pixie magic sprite')
def _():
    c, r, l = person(1.0, sk='#e8b898', top='#6ab04a', low='#e8b898', shoe='#6ab04a', hair='#e8703a', hs='bun', w=.85, head=1.35, sleeve='#e8b898', belt='gold', arms=(((-.2, .0, .66), (-.27, -.12, .74)), ((.19, .0, .62), (.26, -.04, .55))))
    for i in range(18):
        a = i*TAU/18; leaf(.24, .11, (.06*math.cos(a), .05*math.sin(a), .6-.02*(i % 2)), 'leaf'+('#5aa040', '#8ac85a')[i % 2], (0, 62-8*(i % 2), math.degrees(a)), droop=-.1, t=.003)
    for s in sides():
        for L, w, a, z in ((.52, .24, 40, .84), (.36, .2, -22, .78)):
            with at(s*.02, .075, z, (0, 0, -12*s)):
                leaf(L, w, (0, 0, 0), 'gem#a8e8f8', (90, -a if s > 0 else -(180-a), 0), droop=.05, t=.002, fold=.02); tube([(0, .004, 0), (s*L*.5*math.cos(math.radians(a)), .006, L*.5*math.sin(math.radians(a))), (s*L*.95*math.cos(math.radians(a)), .0, L*.95*math.sin(math.radians(a)))], [.005, .003, .001], 'glow#e0fbff*1.2', 5)
        lathe([(0, .07), (.012, .02), (.018, 0), (0, -.01)], (s*(c[0]+.098), c[1]+.01, c[2]-.005), 'skin#e8b898', 10, (0, s*62, 0))
    [ball(.014, (.075*math.cos(a), c[1]+.01+.075*math.sin(a), c[2]+.075), ('leaf#f8a0c0', 'leaf#fbf4e0')[i % 2], seg=8, rows=5) for i, a in enumerate(np.arange(12)*TAU/12)]
    x, y, z = r
    rod((x, y, z-.03), (x-.03, y-.08, z+.2), .005, 'wood#c89a5a'); extr(star(5, .035, .015), .012, (x-.031, y-.083, z+.215), 'glow#ffe86a*2', b=.002); [ball(rand(.004, .009), (x-.03+rand(-.12, .12), y-.08+rand(-.1, .1), z+.22+rand(-.12, .14)), 'glow#fff0a0*2', seg=6, rows=4) for _ in range(14)]


@asset('characters', 'necromancer-hooded', CH+' dungeon-crawler action-roguelite', 'evil mage undead boss')
def _():
    c, r, l = person(1.85, sk='#a8b0a0', top='#2a2432', low='#2a2432', hair='#1c1820', hs='short', robe='#2a2432', sleeve='#2a2432', eye='glow#7aff5a*2', belt='bone', arms=(((-.24, .0, .63), (-.32, -.17, .64)), ((.23, .0, .64), (.3, -.24, .7))))
    k = 'cloth#241e2c'
    lathe([(.15, 0), (.17, -.25), (.24, -.7), (.33, -1.05), (.31, -1.05), (.2, -.6), (.12, 0)], (0, .0, 1.08), k, 80, flute=(13, .05)); z = c[2]
    sheet(lambda u, v: ((.132+.03*v)*math.sin((u-.5)*4.4)*(1-.95*(1-min(1, v*2.2))**2), .03+(.145+.02*v)*math.cos((u-.5)*4.4)*(1-.6*(1-min(1, v*2.2))**2)-.02*(1-v), z+.2-.36*v), 28, 14, k, .012)
    for s in sides():
        lathe([(.06, 0), (.12, .05), (.13, .08), (.1, .07), (.05, .03)], (s*.23, 0, 1.44), 'bone', 18, (0, s*30, 0)); [rod((s*.25+s*.03*i, -.05+.05*i, 1.5), (s*.32+s*.05*i, -.07+.07*i, 1.66), .014, 'bone', .001) for i in range(3)]
        h = (r, l)[s > 0]; e = A(h); lathe([(.05, 0), (.07, -.1), (.11, -.26), (.1, -.26), (.05, -.05)], tuple(e+[0, .06, .06]), k, 24, (-60, s*-20, 0), flute=(6, .08))
    [ball(.022, (0, -.155, 1.35-.0*i), 'bone', seg=12, rows=8) for i in range(1)]; [torus(.03+.008*i, .008, (0, -.145, 1.3-.055*i), 'bone', axis='y', seg=14, seg2=5, arc_=360) for i in range(3)]
    x, y, zz = r
    tube([(x, y, .02), (x+.015, y, .7), (x-.01, y, 1.3), (x, y, 1.85)], [.02, .018, .02, .024], 'bark#3a2e2c', 9); sdf([((0, 0, .1), None, (.07, .08, .075), 0, '#ffffff'), ((0, -.045, .03), None, (.045, .045, .03), 0, '#ffffff')], .015, 34, 'bone', at_=(x, y, 1.86), cuts=[((s*.028, -.085, .1), None, (.02, .03, .022), 0, '#ffffff') for s in sides()]); [ball(.012, (x+s*.028, y-.062, 1.96), 'glow#7aff5a*2.2', seg=8, rows=6) for s in sides()]; [tube([(x+s*.03, y, 1.84), (x+s*.12, y, 1.9), (x+s*.13, y, 2.04), (x+s*.09, y-.0, 2.12)], [.018, .016, .011, .002], 'bark#3a2e2c', 8) for s in sides()]
    x, y, zz = l
    [lathe([(0, 0), (.03*q, .02*q), (.024*q, .07*q), (0, .17*q)], (x+dx, y-.03+dy, zz+.05), 'glow#6aff4a*1.8', 9) for dx, dy, q in ((0, 0, 1.3), (.035, .01, .8), (-.03, .015, .9))]
