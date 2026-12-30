"""Batch 10: people, enchanted forest, starship, world kitchen, vehicles."""
from families import *  # noqa: F401,F403

A = np.array
CH = 'open-world-rpg life-sim'


# ---- people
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


# ---- enchanted forest
FF = 'open-world-rpg open-world-adventure puzzle-platformer'


@asset('nature', 'fairy-house-mushroom', FF+' life-sim', 'enchanted forest toadstool cottage')
def _():
    lathe([(0, 0), (.62, 0), (.56, .15), (.46, .6), (.42, 1.0), (.46, 1.2), (0, 1.2)], m='plaster#f0e6d0', seg=36, sm=2)
    C = 'gloss#c8281e'
    lathe([(.4, 1.12), (.85, 1.02), (1.06, 1.08), (1.08, 1.18), (.95, 1.45), (.65, 1.72), (.3, 1.86), (0, 1.9)], m=C, seg=48, sm=2); lathe([(.42, 1.14), (.98, 1.07), (1.0, 1.05), (.42, 1.05)], m='plaster#e8d8b8', seg=48)
    for a, e in ((-1.9, 1.35), (-1.2, 1.5), (-.4, 1.3), (.5, 1.45), (1.4, 1.35), (2.4, 1.5), (3.4, 1.3), (-1.55, 1.7), (.0, 1.72), (2.0, 1.74)):
        q = float(np.interp(e, [1.18, 1.45, 1.72, 1.86], [1.07, .955, .655, .3])); n = math.degrees(math.atan2(.5 if e < 1.5 else 1.2, 1)); cyl(rand(.08, .14), .04, (q*math.cos(a), q*math.sin(a), e), 'plaster#fbf6ea', rot=(0, 90-n, math.degrees(a)), c=True, seg=20, b=.015)
    o = np.vstack([[(-.2, 0), (.2, 0)], [(.2*math.cos(t), .42+.2*math.sin(t)) for t in np.linspace(0, math.pi, 11)]])
    with at(0, -.54, .05, (-7, 0, 0)):
        extr(o, .1, m='walnut', b=.01); extr(inset(o, .035), .12, m='wood#6a8a4a', b=.004); ball(.022, (.11, -.07, .3), 'brass', seg=10, rows=7); [box(.006, .008, .5, (x, -.062, .04), 'black', b=0) for x in (-.06, .06)]
    for a in (-45, 48):
        with at(rot=(0, 0, a)):
            cyl(.11, .06, (0, -.475, .72), 'walnut', axis='y', c=True, seg=26); cyl(.088, .065, (0, -.478, .72), 'glow#ffd070*1.2', axis='y', c=True, seg=24); [box(.012, .075, .18, (0, -.476, .72), 'walnut', (0, q, 0), c=True, b=0) for q in (0, 90)]
    tube([(.55, .3, 1.5), (.62, .32, 1.85), (.58, .3, 2.0)], [.075, .07, .08], 'brick#8a6a58', 12); [blob(.06+.03*i, (.58+.04*i, .3, 2.12+.13*i), 'plaster#e8e8ec', n=.3, sub=2) for i in range(3)]
    [cyl(.13, .03, (.12*math.sin(i*1.4), -.85-.28*i, 0), 'stone', seg=12) for i in range(3)]; [tuft(10, .2, .016, .07, at_=(.75*math.cos(a), .75*math.sin(a), 0)) for a in np.linspace(-.6, 3.7, 8)]; [(rod((x, y, 0), (x, y, .14), .022, 'plaster#f0e6d0'), ball(.06, (x, y, .13), C, s=(1, 1, .75), seg=16, rows=8, lo=0)) for x, y in ((-.75, -.4), (-.62, -.55), (.8, -.35))]


@asset('nature', 'tree-swing-lanterns', FF+' visual-novel', 'magical oak rope garden')
def _():
    t = branches(2.6, .2, levels=2, n=6, spread=62, m='bark', gnarl=.08); foliage(t, .5, 60, .16, .1, 'leaf', tint=('#4a8a3a', '#a0cc5a'))
    tube([(0, 0, 1.9), (.5, -.15, 2.12), (1.1, -.3, 2.15), (1.6, -.4, 2.05)], [.12, .09, .07, .03], 'bark', 10); x0 = 1.0
    with node('swing', x0, -.28, 2.12):
        [rope([(s*.24, 0, 0), (s*.24, 0, -1.55)], .012) for s in sides()]; box(.62, .2, .035, (0, 0, -1.58), 'pine', b=.008); [torus(.02, .01, (s*.24, 0, -1.53), 'rope', seg=12, seg2=6) for s in sides()]
        for s in sides():
            for i in range(14):
                z = -.08-.1*i; leaf(.07, .04, (s*.24, 0, z), 'leaf', (0, rand(-40, 30), i*137), t=0); (ball(.02, (s*.24, -.02, z), 'leaf'+pick('#f0a0c0', '#fbf0e0'), seg=7, rows=5) if i % 3 == 0 else None)
    for x, y, z, z1 in ((.55, -.45, 1.45, 2.1), (-.6, -.5, 1.6, 2.3), (-.25, -.8, 1.35, 2.4), (1.5, -.42, 1.4, 2.05)):
        rod((x, y, z+.16), (x, y, z1), .004, 'rope', seg=4); cyl(.05, .12, (x, y, z), 'glow#ffd070*1.6', seg=14); lathe([(0, .06), (.03, .05), (.065, 0), (0, 0)], (x, y, z+.12), 'copper', 14); cyl(.06, .012, (x, y, z-.01), 'copper', seg=14)
    [tuft(12, .22, .016, .1, at_=(rand(-1.0, 1.5), rand(-.9, .8), 0)) for _ in range(9)]; [flower(rand(.14, .24), lambda q=q: petals(6, .045, .03, 20, 'leaf'+q), leaves=1, lsize=.07, at_=(rand(-.9, 1.4), rand(-1, -.4), 0)) for q in ('#f0a0c0', '#fbf0e0', '#a8a0f0', '#f0d060', '#f0a0c0', '#a8a0f0')]


@asset('nature', 'magic-beanstalk-giant', FF+' endless-runner', 'fairytale vine cloud climb')
def _():
    G = 'leaf#4a8a34'
    for ph, r in ((0, .13), (2.1, .1), (4.2, .085)):
        tube([((.17-.05*t)*math.cos(ph+t*13), (.17-.05*t)*math.sin(ph+t*13), 5.2*t) for t in np.linspace(0, 1, 46)], list(np.linspace(r, r*.5, 46)), G, 9, 1)
    for i in range(26):
        t = .06+.9*i/26; a = i*137; z = 5.2*t; p = (.2*math.cos(math.radians(a)), .2*math.sin(math.radians(a)), z); L = (1.0-.5*t)*rand(.8, 1.1)
        leaf(L, L*.62, p, 'leaf', (0, -28+rand(-10, 10), a), droop=.55, t=.012, fold=.15, tint=('#3f7a2e', '#8ac050'))
        if i % 4 == 1: tube([p, tuple(A(p)+A((math.cos(math.radians(a+60)), math.sin(math.radians(a+60)), .2))*.3), tuple(A(p)+A((math.cos(math.radians(a+75)), math.sin(math.radians(a+75)), .5))*.42), tuple(A(p)+A((math.cos(math.radians(a+60)), math.sin(math.radians(a+60)), .8))*.33), tuple(A(p)+A((math.cos(math.radians(a+60)), math.sin(math.radians(a+60)), .55))*.3)], [.03, .024, .018, .012, .006], G, 7)
        if i % 5 == 2:
            q = A(p)+[.12*math.cos(math.radians(a+90)), .12*math.sin(math.radians(a+90)), 0]; tube([tuple(q), tuple(q+[0, 0, -.12]), tuple(q+[0, 0, -.26]), tuple(q+[.02, 0, -.42])], [.02, .06, .055, .008], 'gloss#8ac84a', 10, 4)
    for x, y, r in ((0, 0, .75), (.65, .15, .5), (-.62, -.1, .55), (.2, -.5, .5), (-.2, .5, .48), (.95, -.1, .3), (-1.0, .1, .3)):
        ball(r, (x, y, 5.15), 'plaster#f8faff', s=(1, 1, .5), seg=24, rows=12)
    lathe([(0, 0), (.7, 0), (.5, .1), (.2, .22), (0, .22)], m='soil', seg=26); [rock(.2, .18, .13, (.55*math.cos(a), .55*math.sin(a), .01), 'stone', sub=2) for a in (.4, 1.9, 3.3, 4.8)]


@asset('nature', 'firefly-jar-glowing', FF+' visual-novel life-sim', 'magic lantern night')
def _():
    lathe([(0, 0), (.048, 0), (.055, .006), (.056, .1), (.045, .118), (.043, .13), (.04, .13), (.042, .117), (.052, .1), (.051, .01), (0, .006)], m='glass', seg=34); cyl(.0465, .018, (0, 0, .124), 'brass', seg=30, b=.003); [cyl(.003, .002, (.024*math.cos(a), .024*math.sin(a), .1415), 'black', seg=8) for a in np.arange(6)*TAU/6]; torus(.0455, .003, (0, 0, .118), 'rope', seg=28, seg2=6); tube([(-.045, 0, .12), (-.055, 0, .16), (0, 0, .21), (.055, 0, .16), (.045, 0, .12)], .0025, 'steel', 6)
    lathe([(0, .007), (.049, .007), (.045, .016), (0, .02)], m='leaf#5a7a34', seg=22); [tuft(5, .05, .004, .012, at_=(x, y, .015)) for x, y in ((-.02, .01), (.018, .02), (.005, -.022))]; tube([(-.03, .0, .015), (.0, .01, .05), (.025, .0, .085)], [.003, .0025, .0015], 'bark', 6)
    for i in range(11):
        a = i*2.4; p = (.035*math.sqrt((i+1)/12)*math.cos(a), .035*math.sqrt((i+1)/12)*math.sin(a), .035+.007*i)
        with at(*p, (rand(-40, 40), rand(-40, 40), rand(0, 360))):
            ball(.0032, (0, .004, 0), 'glow#e0ff5a*2.6', s=(1, 1.5, 1), seg=8, rows=6); ball(.0024, (0, -.002, 0), 'black', s=(1, 1.4, 1), seg=7, rows=5); [leaf(.009, .005, (0, -.001, .002), 'gem#e8f0ff', (0, -20, 60 if s > 0 else 120), t=0) for s in sides()]


@asset('fantasy', 'forest-shrine-mossy', FF+' dungeon-crawler', 'ancient altar spirit stone')
def _():
    m = 'stone#8a8c80'
    [box(2.2-.4*i, 1.8-.35*i, .18, (0, .1*i, .18*i), m, (0, 0, i*.8), b=.02) for i in range(3)]
    for s in sides():
        box(.28, .28, 1.5, (s*.5, .25, .54), m, (0, s*1.0, 0), b=.02); box(.36, .36, .12, (s*.5, .25, .54), m, b=.02)
        with at(s*.85, -.65, .18):
            box(.2, .2, .1, m=m, b=.015); cyl(.045, .3, (0, 0, .1), m, seg=12); box(.24, .24, .06, (0, 0, .4), m, b=.01); [box(.03, .03, .16, (x, y, .46), m) for x in (-.08, .08) for y in (-.08, .08)]; box(.1, .1, .12, (0, 0, .47), 'glow#8affd0*1.5'); hull([(x, y, z) for x in (-.17, .17) for y in (-.17, .17) for z in (.62,)]+[(0, 0, .78)], m, .01)
    box(1.7, .5, .2, (0, .25, 2.02), m, b=.03); hull([(x, y, z) for x, z in ((-1.0, 2.22), (1.0, 2.22), (-.75, 2.4), (.75, 2.4)) for y in (-.12, .62)], m, .02)
    with node('spirit', 0, .15, 1.15):
        ball(.17, m='glow#5affc8*1.4', seg=26, rows=16); [torus(.25+.05*i, .01, m='glow#b0ffe8*1.5', rot=(30+50*i, 25*i, 0), seg=36, seg2=5) for i in range(2)]
    [box(.05, .012, .12, (-.32+.16*i, -.745, .2), 'glow#5affc8*1.3', (0, 0, 0), b=0) for i in range(5)]; rope([(-.42, .08, 1.75), (-.2, .05, 1.66), (0, .04, 1.63), (.2, .05, 1.66), (.42, .08, 1.75)], .035); [extr([(-.03, 0), (.03, 0), (.01, -.08), (.05, -.08), (.0, -.2), (-.01, -.1), (-.04, -.1)][::-1], .004, (x, .03, 1.62+abs(x)*.2), 'paper#fbf8f0', b=0) for x in (-.25, 0, .25)]
    [ball(rand(.08, .17), p, 'leaf#5a7a34', s=(1, 1, .28), seg=14, rows=7) for p in ((-.6, .3, 2.4), (.4, .1, 2.4), (.8, .5, 2.28), (-.9, -.4, .18), (.5, -.62, .36), (-.3, -.5, .37), (1.0, .4, .18))]; [tuft(10, .25, .016, .08, at_=(x, y, 0)) for x, y in ((-1.2, -.5), (1.25, .2), (-1.15, .6), (1.1, -.85), (-.3, -1.0))]; [plume([(s*.5, .1, 2.0), (s*.55, -.05, 1.7), (s*.52, -.08, 1.35)], .08, 16) for s in sides()]


@asset('nature', 'giant-lily-frog-throne', FF+' 3d-platformer', 'pond magic flower water')
def _():
    lathe([(0, 0), (1.35, 0), (1.35, .05), (0, .05)], m='gem#2a7a8a', seg=50)
    for x, y, r, a in ((0, 0, .72, -90), (-.85, .55, .4, 40), (.82, .6, .36, 160), (.75, -.72, .32, 60)):
        with at(x, y, .06, (0, 0, a)):
            sheet(lambda u, v: (r*v*math.cos(.2+u*(TAU-.4)), r*v*math.sin(.2+u*(TAU-.4)), .05*max(0, v-.86)/.14+.004*math.cos(u*60)*v), 36, 5, 'leaf#4a9a4a', .015)
    with at(0, .28, .1):
        for n, L, t, z, c in ((9, .5, 28, .0, '#f08ab8'), (8, .44, 50, .03, '#f8b0d0'), (7, .34, 68, .05, '#fbd8e8')):
            petals(n, L, .24, t, 'leaf'+c, r=.07, z=z, start=n*13, droop=-.35, t=.008, fold=.15)
        ball(.13, (0, 0, .07), 'leaf#f0c040', s=(1, 1, .7), seg=18, rows=9); [rod((.09*math.cos(a), .09*math.sin(a), .1), (.13*math.cos(a), .13*math.sin(a), .2), .008, 'leaf#f0c040') for a in np.arange(12)*TAU/12]
    with at(0, .14, .2):
        W = '#ffffff'; g, b = '#6ab84a', '#e8f0c0'
        V = sdf([((0, .05, .15), None, (.13, .12, .13), 0, g), ((0, -.02, .12), None, (.09, .09, .09), 0, b), ((0, -.02, .3), None, (.12, .1, .08), 0, g)]+[((s*.065, -.03, .37), None, (.042, .04, .042), 0, g) for s in sides()]+[((s*.11, .05, .06), (s*.17, -.06, .1), .06, .045, g) for s in sides()]+[((s*.16, -.06, .08), (s*.17, -.16, .0), .035, .03, g) for s in sides()]+[((s*.1, -.03, .2), (s*.12, -.12, .06), .032, .026, g) for s in sides()], .018, 58, 'skin'+W)
        for s in sides():
            y = front(V, s*.066, .385); ball(.03, (s*.066, y+.013, .387), 'gem#f0c030', seg=16, rows=10); ball(.014, (s*.066, y-.015, .387), 'black', s=(1.4, .5, .8), seg=10, rows=7)
        tube([(x, front(V, x, .285-.012*math.cos(x*15))-.001, .285-.012*math.cos(x*15)) for x in np.linspace(-.075, .075, 9)], .004, 'gloss#3a6a2a', 5, 2)
        with at(0, .01, .39):
            lathe([(.05, 0), (.056, 0), (.058, .02), (.05, .02), (.05, 0)], m='gold', seg=24); [extr([(-.016, 0), (.016, 0), (0, .05)], .006, (.054*math.cos(a), .054*math.sin(a), .015), 'gold', b=0, rot=(0, 0, math.degrees(a)+90)) for a in np.arange(7)*TAU/7]
    [tube([(x, y, 0), (x+.02, y, .6), (x+.05, y, h)], [.012, .01, .006], 'leaf#6a8a3a', 6) for x, y, h in ((-1.1, .1, 1.1), (-1.0, .2, .9), (1.15, -.1, 1.0))]; [cyl(.03, .16, (x, y, h), 'cloth#6a4226', c=True, seg=12) for x, y, h in ((-1.05, .1, 1.1), (-.95, .2, .9), (1.2, -.1, 1.0))]


@asset('nature', 'crystal-geode-split', 'survival-crafting colony-sim puzzle-platformer', 'amethyst mineral cave gem')
def _():
    def dome(u, v):
        a = u*TAU; e = v*math.pi/2; q = .5*(1+.06*math.sin(a*3)+.05*math.sin(a*5+1))
        return (q*math.cos(a)*math.cos(e), q*.9*math.sin(a)*math.cos(e), -.42*math.sin(e))
    with at(0, 0, .46, (46, 8, 0)):
        sheet(dome, 44, 12, 'stone#6a6460', .05)
        for i, (k, c) in enumerate(((.93, 'gloss#e8e0f0'), (.85, 'gloss#b0a0c8'), (.77, 'gloss#7a4ab0'))):
            tube([(dome(u, 0)[0]*k, dome(u, 0)[1]*k, .012-.02*i) for u in np.linspace(0, 1, 45)[:-1]], .026, c, 8, 0, True)
        for i in range(74):
            u, v = (i*.618) % 1, .12+.85*(i/74)**.7
            p = A(dome(u, v))*.84; d = -p/np.linalg.norm(p); d = d+A((0, 0, .5)); d /= np.linalg.norm(d); L = rand(.1, .2)*(1.2 if v > .6 else .8); r = L*.24
            w = np.cross(d, (0, 0, 1.)); w = w/max(np.linalg.norm(w), 1e-6) if np.linalg.norm(w) > 1e-3 else A((1., 0, 0)); q = np.cross(d, w); h = np.arange(6)*TAU/6
            hull(np.vstack([[p+(w*math.cos(t)+q*math.sin(t))*r for t in h], [p+d*L*.7+(w*math.cos(t)+q*math.sin(t))*r for t in h], [p+d*L]]), 'gem'+pick('#8a3ad8', '#a85af0', '#6a2ab0', '#c890f8'))
    rock(.5, .4, .28, (.75, -.3, 0), 'stone#6a6460', sub=3); [rock(.13, .11, .09, (x, y, 0), 'stone#6a6460', sub=2) for x, y in ((-.55, -.4), (.35, -.55), (-.6, .3))]


@asset('buildings', 'treehouse-rope-ladder', FF+' life-sim', 'kids forest cabin tree')
def _():
    t = branches(4.6, .34, levels=2, n=6, spread=58, m='bark', gnarl=.05, start=.62); foliage(t, .8, 60, .24, .15, 'leaf', tint=('#3f7a2e', '#8cc152'))
    planks(3.0, 2.8, .1, 9, (0, -.1, 2.1), 'oak'); [beam((s*1.3, q*1.1-.1, 2.1), (s*.2, q*.2, 1.2), .12, .12, 'walnut', (0, 1, 0)) for s in sides() for q in sides()]; [box(.14, 2.9, .14, (s*.9, -.1, 1.96), 'walnut') for s in sides()]
    with at(.25, .35, 2.2):
        for s in sides():
            box(.08, 1.6, 1.3, (s*.95, 0, 0), 'pine')
        box(1.9, .08, 1.3, (0, .78, 0), 'pine'); [box(.62, .08, 1.3, (s*.64, -.78, 0), 'pine') for s in sides()]; box(.68, .08, .3, (0, -.78, 1.0), 'pine'); gable(1.98, 1.6, .7, (0, 0, 1.3), 'slate', 'pine', .18, .07); window(.36, .45, (-.62, -.82, .5), frame='white', lit='glow#ffd890*1.1'); window(.5, .5, (-.99, 0, .5), (0, 0, -90), frame='white', lit='glow#ffd890*1.1'); box(.6, .03, .95, (0, -.74, 0), 'wood#4a6a8a', b=.01); ball(.03, (.2, -.78, .45), 'brass', seg=10, rows=7)
    for pts in ([(-1.42, 1.2, 2.2), (-1.42, -1.4, 2.2), (-1.05, -1.4, 2.2)], [(-.35, -1.4, 2.2), (1.42, -1.4, 2.2), (1.42, -.6, 2.2)]):
        rail(pts, .035, 5, .6, 'walnut'); tube([A(p)+[0, 0, .3] for p in pts], .022, 'walnut', 7, 0)
    for s in sides():
        rope([(-.7+s*.2, -1.52, 2.25), (-.7+s*.2, -1.55, 1.2), (-.7+s*.21, -1.55, .05)], .02)
    [rod((-.93, -1.545, .25+.27*i), (-.47, -1.545, .25+.27*i), .025, 'pine') for i in range(8)]; [tuft(12, .3, .02, .12, at_=(rand(-1.4, 1.4), rand(-1.2, 1.2), 0)) for _ in range(8)]


@asset('nature', 'moonflower-glowing-night', FF+' farming-sim', 'magic plant bioluminescent')
def _():
    rock(.9, .75, .2, (0, 0, -.04), 'stone#4a5058', sub=3)
    for x, y, h, b, c in ((0, .05, .95, .12, '#7ac8ff'), (-.22, -.05, .65, -.16, '#b08aff'), (.24, -.08, .55, .15, '#7affd8'), (.08, .22, .75, -.08, '#7ac8ff')):
        def head(c=c):
            with at(rot=(-38, 0, rand(-25, 25))):
                petals(6, .2, .1, 32, 'leaf'+c, r=.018, droop=.4, t=.003, fold=.1); petals(5, .13, .06, 58, 'glow#f0faff*1.1', r=.012, start=30, droop=.2, t=.002); [(rod((0, 0, 0), (.05*math.cos(a), .05*math.sin(a), .13), .003, 'glow#fff8c0*1.6'), ball(.009, (.05*math.cos(a), .05*math.sin(a), .13), 'glow#fff8c0*2.2', seg=8, rows=6)) for a in np.arange(5)*TAU/5]
        flower(h, head, stem=.013, leaves=4, at_=(x, y, .12), bend=b, lm='leaf#2a5a5a', lsize=.24)
    for x, y, h in ((-.1, -.24, .2), (.14, -.26, .14), (-.34, .12, .24)):
        tube([(x, y, .08), (x+.02, y, .08+h*.5), (x, y, .08+h)], .014, 'leaf#d8e8f0', 7); lathe([(0, .05), (.035, .035), (.055, 0), (.03, .005), (0, .01)], (x, y, .07+h), 'glow#5ab8ff*1.1', 16)
    [ball(rand(.006, .013), (rand(-.5, .5), rand(-.4, .4), rand(.3, 1.3)), 'glow#c8f0ff*2.2', seg=6, rows=4) for _ in range(20)]; [tuft(9, .2, .014, .07, at_=(x, y, .06), tint=('#1f4a4a', '#4a9a8a')) for x, y in ((-.35, -.1), (.36, .1), (.02, -.3), (.28, .22), (-.1, .3))]


@asset('fantasy', 'wishing-fountain-moon', FF+' visual-novel', 'magic water statue crescent')
def _():
    m = 'marble#dce0ec'
    lathe([(0, 0), (1.25, 0), (1.25, .12), (1.12, .16), (1.12, .42), (1.22, .48), (1.22, .55), (1.0, .55), (1.0, .2), (0, .2)], m=m, seg=56); cyl(1.0, .02, (0, 0, .44), 'gem#4ab0e0', seg=50); lathe([(0, 0), (.24, 0), (.14, .12), (.11, .5), (.2, .62), (.55, .74), (.62, .86), (.57, .86), (.45, .78), (0, .74)], (0, 0, .3), m, 44, sm=1); cyl(.55, .015, (0, 0, 1.12), 'gem#4ab0e0', seg=40)
    q = [(.42*math.cos(t), .42*math.sin(t)) for t in np.linspace(-2.2, 2.2, 28)]+[(.14+.34*math.cos(t)*1.0-.03, .355*math.sin(t)) for t in np.linspace(1.85, -1.85, 24)]
    o = A(q)*[-1, 1]; tube([(.38*math.cos(t), 0, 1.7+.38*math.sin(t)) for t in np.linspace(.75, TAU-.75, 25)], [.004+.11*math.sin(p*math.pi)**.8 for p in np.linspace(0, 1, 25)], 'gloss#f0e8c0', 16, 2, flat=.7); lathe([(0, 0), (.1, 0), (.07, .1), (0, .12)], (-.05, 0, 1.12), m, 22); extr(star(5, .11, .045), .04, (.18, 0, 1.72), 'glow#fff0a0*1.6', b=.006)
    [tube([(.55*math.cos(a), .55*math.sin(a), 1.14), (.7*math.cos(a), .7*math.sin(a), 1.12), (.78*math.cos(a), .78*math.sin(a), .85), (.8*math.cos(a), .8*math.sin(a), .46)], [.022, .02, .018, .028], 'gem#a8e0ff', 8) for a in np.arange(8)*TAU/8]; [cyl(.03, .006, (rand(.3, .85)*math.cos(i*2.4), rand(.3, .85)*math.sin(i*2.4), .462), 'gold' if i % 3 else 'copper', rot=(rand(-8, 8), rand(-8, 8), 0), seg=16) for i in range(16)]; [extr(star(5, .06, .025), .02, (1.13*math.cos(a), 1.13*math.sin(a), .3), 'gold', b=.003, rot=(0, 0, math.degrees(a)+90)) for a in np.arange(12)*TAU/12]


# ---- starship
SS = 'space-exploration space-dogfighting extraction-shooter'


@asset('scifi', 'captain-chair-bridge', SS, 'starship command seat')
def _():
    d, c = 'gunmetal', 'leather#2a3040'
    cyl(.55, .08, m=d, seg=8); torus(.45, .015, (0, 0, .085), 'glow#3ad8ff*1.8', seg=40, seg2=6); lathe([(.2, 0), (.1, .08), (.1, .3), (.24, .36), (0, .36)], (0, 0, .08), 'steel', 26); box(.7, .66, .1, (0, 0, .44), d, b=.03); box(.58, .56, .12, (0, -.04, .54), c, b=.05); [box(.1, .56, .15, (s*.29, -.04, .54), c, b=.04) for s in sides()]
    with at(0, .26, .58, (-12, 0, 0)):
        hull([(s*a, y, z) for s in sides() for a, y, z in ((.34, .04, 0), (.36, .1, 0), (.38, .04, .6), (.38, .12, .6), (.2, .06, 1.0), (.2, .12, 1.0))], d, .02); box(.46, .1, .62, (0, .0, .04), c, b=.045); [box(.44, .012, .012, (0, -.052, .2+i*.15), 'black', b=.003) for i in range(3)]; box(.3, .09, .2, (0, .01, .72), c, b=.04); [box(.02, .02, .55, (s*.34, .025, .05), 'glow#3ad8ff*1.7', b=0) for s in sides()]
    for s in sides():
        hull([(s*a, y, z) for a in (.36, .505) for y, z in ((.25, .5), (-.35, .62), (-.35, .72), (.25, .8))], d, .02); box(.1, .2, .04, (s*.43, .12, .79), c, (-8, 0, 0), b=.012)
        with at(s*.43, -.26, .74, (12, 0, 0)):
            box(.13, .22, .02, m='black', b=.004); [box(.03, .03, .012, (-.035+.035*(i % 3), -.06+.045*(i//3), .018), 'glow'+('#ffb03a', '#3ad8ff', '#5aff8a')[(i+i//3) % 3]+'*1.5', b=.002) for i in range(9)]
    rod((.43, -.28, .75), (.43, -.3, .92), .014, 'black'); ball(.026, (.43, -.3, .93), 'gloss#c8302a', seg=14, rows=9); box(.5, .2, .04, (0, -.42, .16), 'steel', (14, 0, 0), b=.01)


@asset('scifi', 'corridor-segment-starship', SS+' first-person-puzzle survival-horror', 'spaceship hallway interior modular')
def _():
    w, d = 'metal#c8ccd0', 'gunmetal'
    box(2.4, 3.0, .12, m=d); [box(.95, .68, .03, (s*.5, -1.12+i*.745, .12), 'steel', b=.008) for s in sides() for i in range(4)]; [box(.06, 3.0, .03, (s*1.02, 0, .125), 'glow#3ad8ff*1.6', b=0) for s in sides()]
    P = [(1.2, .1), (1.42, .75), (1.42, 1.75), (1.1, 2.4)]
    for s in sides():
        for a, b in zip(P, P[1:]):
            L = math.hypot(b[0]-a[0], b[1]-a[1])
            [hull([(s*(x+o), y+q, z) for x, z in (a, b) for o in (0, .09) for q in (-.46, .46)], w, .015) for y in (-1, 0, 1)]
        for y in (-1.5, -.5, .5, 1.5):
            [beam((s*(a[0]-.02), y, a[1]), (s*(b[0]-.02), y, b[1]), .12, .16, d, (0, 1, 0)) for a, b in zip(P, P[1:])]
        [box(.03, .6, .28, (s*1.4, y, 1.3), 'black', b=.005) for y in (-1, 1)]; [box(.02, .5, .02, (s*1.38, y, 1.36+.06*i), 'glow'+q+'*1.4', b=0) for y in (-1, 1) for i, q in enumerate(('#5aff8a', '#ffb03a', '#3ad8ff'))]; [tube([(s*1.36, -1.48, z), (s*1.36, 1.48, z)], .03, m, 9, 0) for z, m in ((.92, 'copper'), (1.0, 'paint#c8302a'))]; box(.2, .4, .08, (s*1.3, 0, 1.05), 'white', b=.01) if s > 0 else None
    box(2.3, 3.0, .1, (0, 0, 2.38), d); [box(.5, .8, .04, (0, y, 2.35), 'glow#f0f8ff*1.6', b=.01) for y in (-1, 0, 1)]; [box(2.3, .14, .1, (0, y, 2.31), d) for y in (-1.45, -.5, .5, 1.45)]


@asset('vehicles', 'hover-bike-speeder', SS+' anti-gravity-racer', 'futuristic motorbike flying')
def _():
    c = 'paint#e07a1a'
    loft([[(x*w, y, z0+z*h) for x, z in rrect(2, 2, .7, 4)] for y, w, h, z0 in ((-1.5, .06, .05, .72), (-1.2, .15, .12, .74), (-.6, .2, .18, .78), (0, .17, .13, .72), (.6, .2, .15, .74), (1.1, .16, .13, .82), (1.3, .08, .08, .86))], c, soft=60); box(.2, 1.7, .22, (0, 0, .46), 'gunmetal', b=.04); box(.3, .75, .09, (0, .38, .87), 'leather#22262c', (-4, 0, 0), b=.04); hull([(s*a, y, z) for s in sides() for a, y, z in ((.13, -.85, .94), (.1, -.62, .95), (.09, -.55, 1.16))], 'gem#6ab8d8')
    for s in sides():
        rod((s*.08, -.5, .92), (s*.36, -.36, 1.02), .017, 'steel'); rod((s*.24, -.42, .98), (s*.38, -.35, 1.03), .024, 'rubber'); box(.16, .1, .03, (s*.24, .25, .5), 'steel', b=.008); tube([(s*.1, -1.1, .66), (s*.26, -1.35, .5), (s*.2, -1.75, .42)], [.04, .05, .03], 'gunmetal', 9)
        with at(s*.2, -1.68, .4):
            loft([[(x*w, y, z*h) for x, z in rrect(2, 2, .6, 3)] for y, w, h in ((-.35, .02, .02), (-.2, .09, .035), (.25, .1, .04), (.35, .05, .03))], c); box(.1, .4, .015, (0, 0, -.045), 'glow#3ad8ff*2', b=0)
        with at(s*.34, .95, .6):
            lathe([(0, -.42), (.09, -.42), (.13, -.3), (.14, .25), (.1, .42), (.085, .42), (.1, .3), (0, .25)], m='steel', seg=30, rot=(-90, 0, 0)); cyl(.095, .02, (0, .3, 0), 'glow#ff8a2a*2.2', axis='y', c=True, seg=22); [torus(.142, .012, (0, y, 0), c, axis='y', seg=28, seg2=6) for y in (-.2, .15)]; ball(.07, (0, -.42, 0), 'gunmetal', seg=16, rows=10); beam((-s*.1, 0, .02), (-s*.24, 0, .08), .3, .05, 'gunmetal', (0, 0, 1)); box(.14, .55, .02, (0, -.05, -.15), 'glow#3ad8ff*2', b=0)
    box(.14, .03, .06, (0, -1.5, .72), 'glow#fff8e0*2', b=.01); box(.12, .03, .04, (0, 1.32, .87), 'glow#ff2a2a*2', b=.008)


@asset('scifi', 'cargo-drone-carrier', SS+' factory-automation', 'delivery quadcopter crate flying')
def _():
    b, d = 'plastic#e8eaec', 'gunmetal'
    hull([(s*a, q*b_, z) for s in sides() for q in sides() for a, b_, z in ((.32, .42, 1.0), (.36, .48, 1.08), (.24, .34, 1.22))], b, .03); box(.4, .06, .08, (0, -.46, 1.07), 'black', b=.02); [ball(.028, (x, -.485, 1.11), 'gem#3a4ac0' if x else 'glow#ff4a3a*1.8', seg=14, rows=9) for x in (-.12, 0, .12)]; box(.3, .5, .04, (0, 0, 1.22), 'paint#f07a1a', b=.012)
    for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))):
        p = A((sx*.78, sy*.78, 1.2)); beam((sx*.28, sy*.36, 1.12), tuple(p), .07, .05, d); torus(.4, .022, tuple(p+[0, 0, .05]), b, seg=44, seg2=8); [rod(tuple(p+[0, 0, .03]), tuple(p+[.4*math.cos(a), .4*math.sin(a), .05]), .009, d) for a in np.arange(4)*TAU/4]; cyl(.05, .1, tuple(p), d); ball(.025, tuple(p+[sx*.29, sy*.29, .05]), 'glow'+('#ff3a2a' if sy > 0 else '#5aff8a')+'*2', seg=10, rows=7)
        with node('rotor_%d' % i, *(p+[0, 0, .11])):
            for k in range(3):
                with at(rot=(0, 0, k*120)):
                    box(.33, .05, .008, (.18, 0, 0), 'black', (14, 0, 0), b=.002)
            cyl(.03, .03, (0, 0, -.01), 'chrome')
    for s in sides():
        tube([(s*.3, -.4, 1.0), (s*.42, -.45, .75), (s*.42, -.5, .02)], .018, d, 8, 3); tube([(s*.3, .4, 1.0), (s*.42, .45, .75), (s*.42, .5, .02)], .018, d, 8, 3); rod((s*.42, -.62, .02), (s*.42, .62, .02), .02, 'rubber'); tube([(s*.2, 0, 1.0), (s*.36, 0, .92), (s*.36, 0, .66), (s*.3, 0, .62)], .022, 'steel', 8, 0)
    box(.62, .62, .5, (0, 0, .42), 'paint#3a6a9a', b=.02); [box(.64, .64, .05, (0, 0, z), 'steel', b=.01) for z in (.41, .88)]; [box(.066, .634, .5, (s*.29, 0, .43), 'steel', b=.01) for s in sides()]; text('12', .18, (0, -.315, .58), 'white', t=.012)


@asset('scifi', 'space-probe-deep', SS+' 4x-strategy', 'satellite antenna exploration gold')
def _():
    with at(0, 0, 1.3, (0, 18, 0)):
        extr(circ(.415, 10), .31, (0, 0, .003), 'steel', 'xy', b=.02); extr(circ(.43, 10), .18, m='gold', plane='xy', b=.01); lathe([(0, .012), (.25, .042), (.6, .16), (.95, .4), (.96, .42), (.6, .2), (.25, .065), (0, .035)], (0, 0, .2), 'white', 52); [rod((.55*math.cos(a), .55*math.sin(a), .36), (0, 0, .98), .014, 'steel') for a in (.5, 2.6, 4.7)]; lathe([(0, .1), (.1, .08), (.14, 0), (0, 0)], (0, 0, .95), 'gold', 24, (180, 0, 0)); cyl(.05, .18, (0, 0, .24), 'gunmetal')
        N = 11
        for k in range(N):
            x0, x1 = .4+k*.17, .4+(k+1)*.17; q = [(.05*math.cos(a), .05*math.sin(a)) for a in (0, 2.1, 4.2)]
            for i in range(3):
                rod((x0, *q[i]), (x1, *q[i]), .006, 'steel', seg=5); rod((x0, *q[i]), (x1, *q[(i+1) % 3]), .004, 'steel', seg=4)
        box(.12, .12, .14, (2.32, 0, 0), 'gold', c=True, b=.01); cyl(.04, .1, (2.4, 0, .05), 'black', axis='x')
        beam((-.4, 0, 0), (-1.15, 0, -.05), .07, .05, 'steel'); cyl(.13, .4, (-1.3, 0, -.05), 'gunmetal', c=True, seg=20); [box(.12, .012, .38, (-1.3+.17*math.cos(a), .17*math.sin(a), -.05), 'steel', (0, 0, math.degrees(a)), c=True) for a in np.arange(6)*TAU/6]
        with at(.0, -.42, -.05):
            rod((0, 0, 0), (0, -.5, -.1), .02, 'steel'); box(.3, .2, .16, (0, -.55, -.1), 'gold', c=True, b=.015); [cyl(.05, .08, (x, -.68, -.1), 'black', axis='y', c=True, seg=18) for x in (-.07, .07)]; [cyl(.04, .01, (x, -.722, -.1), 'gem#3a4ac0', axis='y', c=True, seg=16) for x in (-.07, .07)]
        [rod((s*.1, .35, -.1), (s*1.2, 1.4, -.35), .01, 'steel') for s in sides()]; cyl(.03, .08, (.2, .44, .0), 'gunmetal', axis='y')
    lathe([(0, 0), (.42, 0), (.4, .04), (.06, .08), (.04, .1), (.04, 1.15), (0, 1.15)], m='black', seg=32)


@asset('scifi', 'planetarium-orrery-machine', 'puzzle-platformer escape-room-and-hidden-object space-exploration', 'planets solar system model')
def _():
    lathe([(0, 0), (.45, 0), (.42, .06), (.12, .12), (.08, .2), (.08, .7), (.14, .76), (0, .78)], m='walnut', seg=40); [torus(.43, .012, (0, 0, .05), 'brass', seg=40, seg2=6), torus(.13, .015, (0, 0, .74), 'brass', seg=28, seg2=6)]; rod((0, 0, .75), (0, 0, 1.2), .025, 'brass'); ball(.15, (0, 0, 1.3), 'glow#ffc040*1.6', seg=30, rows=18)
    for i, (R, a, r, c) in enumerate(((.27, 40, .035, 'gloss#a89a8a'), (.38, 200, .05, 'gloss#e0b060'), (.52, 320, .055, 'gloss#3a7ac0'), (.66, 110, .045, 'gloss#c85a30'), (.86, 245, .1, 'gloss#d8a878'), (1.08, 20, .085, 'gloss#e8d098'))):
        z = .86+.045*i
        with node('orbit_%d' % (i+1), 0, 0, z):
            with at(rot=(0, 0, a)):
                cyl(.045, .03, m='brass', seg=20); extr(gear(14, .06, .012), .014, (0, 0, .005), 'copper', 'xy', holes=[circ(.03, 12)], b=0); rod((0, 0, .012), (R, 0, .012), .008, 'brass'); rod((R, 0, .012), (R, 0, 1.3-z-r*.8), .007, 'brass'); ball(r, (R, 0, 1.3-z), c, seg=26, rows=16)
                if i == 2: [(rod((R, 0, 1.3-z-.08), (R+.1, 0, 1.3-z-.04), .003, 'brass'), ball(.016, (R+.1, 0, 1.3-z-.03), 'gloss#d8d8d8', seg=12, rows=8)), ball(.0558, (R, 0, 1.3-z), 'gloss#4a9a4a', s=(.7, 1.0, .85), rot=(20, 40, 0), seg=16, rows=10)]
                if i == 4: [torus(r*math.cos(e)+.0005, .006, (R, 0, 1.3-z+r*math.sin(e)), 'gloss#a86a48', seg=28, seg2=5) for e in (-.45, -.1, .3)]
                if i == 5: lathe([(.11, 0), (.165, 0), (.165, .004), (.11, .004), (.11, 0)], (R, 0, 1.3-z), 'gloss#c8a868', 40, (22, 0, 0))
    with node('crank', .1, 0, .6):
        rod((0, 0, 0), (.12, 0, 0), .01, 'brass'); rod((.12, 0, 0), (.12, 0, -.1), .009, 'brass'); cyl(.014, .07, (.12, 0, -.1), 'walnut', axis='x')


@asset('military', 'hover-tank-plasma', SS+' tank-combat arena-fps', 'futuristic armour cannon')
def _():
    c, d = 'metal#5a6a4a', 'gunmetal'
    hull([(s*a, y, z) for s in sides() for a, y, z in ((1.0, -2.2, .7), (1.35, -1.4, .55), (1.35, 1.8, .55), (.9, -2.0, .95), (1.25, -1.0, 1.15), (1.25, 1.7, 1.2), (1.1, 2.0, .7))], c, .03)
    for s in sides():
        hull([(s*a, y, z) for a in (1.3, 1.85) for y, z in ((-1.9, .5), (-1.5, .35), (1.6, .35), (2.0, .55), (1.7, .95), (-1.4, .9))], c, .03); box(.4, 2.9, .05, (s*1.58, .05, .31), 'glow#3ad8ff*1.8', b=0); [box(.03, .7, .3, (s*1.86, y, .5), d, b=.01) for y in (-1.0, 0, 1.0)]; box(.3, .05, .1, (s*.85, -2.1, .76), 'glow#e8faff*1.8', b=.01); [cyl(.2, .2, (s*.55, 2.0, .9), d, axis='y', c=True, seg=22)]; cyl(.16, .03, (s*.55, 2.11, .9), 'glow#ff8a2a*2', axis='y', c=True, seg=20)
    with node('turret', 0, .3, 1.18):
        cyl(.85, .1, m=d, seg=36); hull([(s*a, y, z) for s in sides() for a, y, z in ((.5, -1.0, .1), (.95, -.3, .08), (.9, .9, .08), (.45, -.8, .5), (.65, -.2, .6), (.6, .8, .55))], c, .03); box(.5, .3, .35, (0, -1.0, .12), d, b=.03)
        with node('barrel', 0, -1.1, .3):
            [rod((s*.09, 0, 0), (s*.09, -2.0, 0), .06, d) for s in sides()]; box(.36, .4, .22, (0, -.3, -.11), c, b=.03); box(.05, 1.6, .05, (0, -1.15, -.025), 'glow#3affc0*2', b=0); [box(.34, .1, .2, (0, -.8-.5*i, -.1), 'steel', b=.02) for i in range(3)]; box(.36, .2, .22, (0, -2.05, -.11), d, b=.03)
        cyl(.24, .08, (.25, .35, .57), d, seg=26); box(.3, .25, .15, (-.35, .1, .58), 'black', b=.02); box(.2, .01, .08, (-.35, -.03, .62), 'glow#ff4a3a*1.6', b=0); rod((-.6, .75, .5), (-.65, .9, 1.7), .012, 'steel')
    pass


@asset('scifi', 'suit-locker-rack', SS, 'astronaut equipment storage helmet')
def _():
    d = 'gunmetal'
    box(1.3, .6, .1, m=d); box(1.3, .06, 2.1, (0, .27, .1), 'metal#b8bec6'); [box(.08, .56, 2.1, (s*.62, 0, .1), 'metal#b8bec6', b=.015) for s in sides()]; box(1.34, .62, .14, (0, 0, 2.2), d, b=.02); box(1.1, .03, .05, (0, -.3, 2.25), 'glow#3ad8ff*1.6', b=0); [box(.03, .03, 2.0, (s*.62, -.28, .15), 'glow#3ad8ff*1.2', b=0) for s in sides()]
    W, o = 'cloth#e8eaec', 'cloth#e07a1a'
    sdf([((0, .05, 1.0), (0, .05, 1.35), .17, .2, '#ffffff')]+[q for s in sides() for q in (((s*.17, .05, 1.42), (s*.33, .03, 1.1), .09, .075, '#ffffff'), ((s*.33, .03, 1.1), (s*.34, -.02, .82), .075, .065, '#ffffff'), ((s*.1, .05, .95), (s*.13, .03, .55), .11, .085, '#ffffff'), ((s*.13, .03, .55), (s*.13, .03, .25), .085, .08, '#ffffff'))], .03, 66, W)
    for s in sides():
        [torus(q, .014, p, o, rot=r, seg=22, seg2=6) for q, p, r in ((.092, (s*.13, .03, .45), (0, 0, 0)), (.072, (s*.337, -.0, .95), (8, 0, 0)))]; sdf([((s*.13, .05, .17), (s*.13, -.08, .15), .075, .065, '#ffffff')], .01, 24, 'rubber#4a5058'); torus(.066, .015, (s*.34, -.02, .83), 'chrome', seg=20, seg2=6); ball(.06, (s*.345, -.03, .75), 'rubber#4a5058', s=(.8, 1, 1.2), seg=14, rows=9)
    torus(.13, .025, (0, .05, 1.55), 'chrome', seg=28, seg2=8); ball(.175, (0, .04, 1.72), 'gloss#f0f2f4', seg=32, rows=20); ball(.15, (0, -.02, 1.73), 'gem#d8902a', s=(1, 1, .85), seg=28, rows=16); box(.24, .08, .16, (0, -.15, 1.2), 'plastic#c8ccd2', b=.02); [cyl(.014, .02, (-.07+i*.045, -.2, 1.28), 'gloss'+q, axis='y', c=True, seg=10) for i, q in enumerate(('#d8302a', '#f0b030', '#3aa04a', '#3a7ad0'))]; [tube([(s*.09, -.14, 1.24), (s*.2, -.2, 1.1), (s*.18, .1, 1.05)], .016, 'rubber#4a5058', 7) for s in sides()]; extr([(0, 0), (.08, 0), (.08, .05), (0, .05)], .01, (.08, -.155, 1.42), 'paint#2a5ab0', b=0)


@asset('scifi', 'warp-core-column', SS+' first-person-puzzle', 'starship engine reactor')
def _():
    d = 'gunmetal'
    extr(circ(1.0, 8), .2, (0, 0, .1), d, 'xy', b=.03); lathe([(0, 0), (.6, 0), (.5, .15), (.34, .4), (0, .4)], (0, 0, .2), 'steel', 34); lathe([(0, 0), (.34, 0), (.5, .25), (.62, .4), (0, .4)], (0, 0, 3.0), 'steel', 34); extr(circ(.85, 8), .16, (0, 0, 3.46), d, 'xy', b=.03)
    cyl(.22, 2.6, (0, 0, .5), 'gem#5ab0ff', seg=30); cyl(.12, 2.6, (0, 0, .5), 'glow#8ae0ff*2.2', seg=20)
    for i in range(9):
        z = .75+i*.27; torus(.27, .04, (0, 0, z), 'chrome' if i % 2 else d, seg=34, seg2=9); torus(.315, .012, (0, 0, z), 'glow#3a8aff*2', seg=34, seg2=5) if i % 2 == 0 else None
    for a in np.arange(4)*90+45:
        with at(rot=(0, 0, a)):
            tube([(.8, 0, .2), (.8, 0, .9), (.62, 0, 1.4), (.62, 0, 2.3), (.75, 0, 2.8), (.75, 0, 3.4)], .05, 'copper', 10, 3); [torus(.055, .018, (.62, 0, z), 'steel', seg=16, seg2=6) for z in (1.5, 1.85, 2.2)]; rod((.3, 0, 1.85), (.62, 0, 1.85), .035, 'steel')
    with at(0, -.95, .2):
        hull([(s*a, y, z) for s in sides() for a, y, z in ((.3, -.15, 0), (.3, .12, 0), (.3, .12, .9), (.3, -.05, .78))], d, .02); box(.5, .015, .2, (0, -.0, .85), 'glow#3a9aff*1', (-55, 0, 0), b=0); [box(.05, .02, .03, (-.18+.09*i, -.115, .55), 'glow'+('#ff5a3a', '#ffc83a', '#5aff8a', '#5aff8a', '#3ad8ff')[i]+'*1.5', b=0) for i in range(5)]


@asset('buildings', 'space-elevator-station', 'space-exploration city-builder 4x-strategy', 'futuristic launch cable tower')
def _():
    c, d = 'white', 'gunmetal'
    lathe([(0, 0), (2.6, 0), (2.5, .2), (1.7, .5), (1.1, 1.3), (.7, 2.6), (.55, 4.2), (0, 4.2)], m=c, seg=48, sm=1); torus(2.3, .05, (0, 0, .26), 'glow#3ad8ff*1.6', seg=56, seg2=6)
    for a in np.arange(5)*72:
        with at(rot=(0, 0, a)):
            tube([(3.0, 0, 0), (2.4, 0, .9), (1.4, 0, 2.0), (.75, 0, 3.6)], [.18, .16, .13, .1], c, 12); lathe([(0, 0), (.4, 0), (.42, .25), (.3, .5), (0, .6)], (3.0, 0, 0), c, 22); torus(.42, .03, (3.0, 0, .28), 'glow#ffd890*1.2', seg=26, seg2=5)
    for z, r in ((1.6, .98), (2.7, .73), (3.7, .63)):
        torus(r+.02, .04, (0, 0, z), d, seg=36, seg2=6); [box(.06, .05, .14, ((r-.0)*math.cos(a), (r-.0)*math.sin(a), z-.3), 'glow#8ad8ff*1.1', (0, 0, math.degrees(a)), b=0) for a in np.arange(14)*TAU/14]
    lathe([(.5, 0), (1.3, .2), (1.4, .4), (1.2, .6), (.4, .7), (0, .7)], (0, 0, 4.1), c, 44, sm=1); torus(1.38, .035, (0, 0, 4.48), 'glow#3ad8ff*1.8', seg=44, seg2=6); [rod((.18*math.cos(a), .18*math.sin(a), 4.7), (.18*math.cos(a), .18*math.sin(a), 10), .03, 'steel') for a in np.arange(3)*TAU/3]
    with node('climber', 0, 0, 7.0):
        lathe([(0, -.6), (.3, -.5), (.45, -.1), (.45, .3), (.25, .7), (0, .75)], m=c, seg=28, sm=1); torus(.46, .03, (0, 0, .1), 'glow#ffb03a*1.8', seg=30, seg2=6); [box(.12, .05, .16, (.44*math.cos(a), .44*math.sin(a), .16), 'gloss#1a2a3a', (0, 0, math.degrees(a)+90), b=.01) for a in np.arange(8)*TAU/8]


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
