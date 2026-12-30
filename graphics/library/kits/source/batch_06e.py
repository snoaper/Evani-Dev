"""Batch 6: strange plants."""
from batch_06_parts import *  # noqa: F401,F403


AL = 'space-exploration survival-crafting open-world-adventure metroidvania'
TE = '#2fc8b8'


@asset('nature', 'alien-tree-spiral', AL, 'plant flora extraterrestrial')
def _():
    q = [(.35*math.cos(t)*(1-t/16), .35*math.sin(t)*(1-t/16), 3.2*t/13) for t in np.linspace(0, 13, 60)]
    tube(q, list(np.linspace(.2, .06, 60)), 'bark#5a4a78', 12, 0); lathe([(0, 0), (.6, 0), (.35, .1), (.2, .3), (0, .3)], (.3, 0, 0), 'bark#5a4a78', 16, sm=2, flute=(6, .12))
    for i in range(9):
        p = np.array(q[12+i*5])
        a = i*2.4
        d = np.array([math.cos(a), math.sin(a), .35])
        e = p+d*(.75-.05*i)
        tube([p, p+d*.35+[0, 0, .1], e], [.05, .035, .02], 'bark#5a4a78', 7); ball(.2-.012*i, tuple(e), 'gem#ff7ac8', s=(1, 1, .8), seg=18, rows=12); torus(.17-.01*i, .018, tuple(e), 'glow#ffd0f0*1.2', seg=24, seg2=6)
    ball(.28, (0, 0, 3.35), 'gem#ff7ac8', seg=22, rows=14); torus(.27, .025, (0, 0, 3.35), 'glow#ffd0f0*1.2', seg=30, seg2=6)


@asset('nature', 'giant-mushroom-glowing', AL, 'fungus plant fantasy cave')
def _():
    tube([(0, 0, 0), (.05, 0, .8), (-.05, 0, 1.6), (0, 0, 2.1)], [.32, .2, .17, .24], 'plaster#d8d0c0', 18, 4); lathe([(0, .55), (.5, .48), (.95, .22), (1.15, -.1), (1.1, -.16), (.7, -.02), (.2, .06), (0, .06)], (0, 0, 2.1), 'gloss#4a3fc0', 36, sm=2)
    for i in ring(30, .0):
        beam((.25, 0, 2.13), (1.06, 0, 1.97), .012, .07, 'glow#6ff0e0*.7')
    for i in range(16):
        a, r = i*2.4, .25+.75*math.sqrt(i/16)*.95
        z = np.interp(r, [0, .5, .95, 1.15], [.55, .48, .22, -.1])
        ball(.07+.03*(i % 3), (r*math.cos(a), r*math.sin(a), 2.1+z-.01), 'glow#6ff0e0*1.1', s=(1, 1, .4), rot=(-40*r*math.sin(a), 40*r*math.cos(a), 0), seg=12, rows=6)
    for x, y, h in ((.6, -.3, .55), (-.55, -.35, .75), (-.4, .5, .45)):
        tube([(x, y, 0), (x*1.05, y, h*.6), (x*1.1, y, h)], [.06, .045, .05], 'plaster#d8d0c0', 10); lathe([(0, .2), (.15, .14), (.24, 0), (.1, .02), (0, .02)], (x*1.1, y, h-.03), 'gloss#4a3fc0', 20, sm=2)


@asset('nature', 'pitcher-plant-alien', AL, 'plant flora carnivorous')
def _():
    for i in range(8):
        leaf(.7, .16, (0, 0, .02), 'leaf#3a7a6a', (0, -30, i*45+10), droop=.7, t=.006)
    for k, (a, h, s) in enumerate(((-80, .9, 1), (40, .65, .8), (160, .75, .85))):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        p = d*.35+[0, 0, .05]
        tube([(0, 0, .05), tuple(d*.15+[0, 0, .1]), tuple(p+[0, 0, .1])], .03, 'leaf#3a7a6a', 8)
        with at(*p, (0, 0, a+90), s):
            lathe([(0, 0), (.08, .03), (.15, .2), (.14, .45), (.12, .6), (.18, .72), (.2, .74), (.15, .7), (.1, .6), (.11, .3), (0, .25)], m='gloss#c84a8a', seg=26, sm=2, flute=(8, .02)); torus(.18, .028, (0, 0, .73), 'gloss#f0d04a', seg=30, seg2=9); cyl(.115, .02, (0, 0, .5), 'glow#a8ff5a*.9', seg=22)
            sheet(lambda u, v: ((u-.5)*.34*math.sin(math.pi*(v*.8+.2)), .17-.3*v, .75+.26*math.sin(v*2.2)), 8, 8, 'leaf#8a3a7a', .012)
            for q in range(5):
                ball(.012, (.05*(q-2), -.198, .69-.02*abs(q-2)), 'glow#a8ff5a*1.2', seg=8, rows=5)


@asset('nature', 'crystal-flower-cluster', AL+' match-3', 'plant flora gem')
def _():
    rock(.7, .6, .2, m='stone#3f3a52', sub=2)
    for k, (x, y, h, c) in enumerate(((0, 0, .75, '#7a5af0'), (.2, -.1, .5, '#f05a9a'), (-.2, .05, .55, '#4ac0f0'), (.02, .2, .4, '#f0a83a'))):
        tube([(x, y, .12), (x*1.3, y*1.3, h*.6), (x*1.5, y*1.5, h)], .014, 'leaf#5a8a8a', 7)
        with at(x*1.5, y*1.5, h):
            for i in ring(6, .02):
                crystal(.032, .2, (0, 0, 0), 'gem'+c, (0, 52, 0), n=5, tip=.5)
            crystal(.03, .16, (0, 0, 0), 'glow#fff4d0*1.1', n=5)
        for s in sides():
            leaf(.14, .04, (x*1.2, y*1.2, h*.4), 'leaf#5a8a8a', (0, -35, s*70+k*40), t=.003)


@asset('nature', 'tentacle-weed-purple', AL+' survival-horror', 'plant flora creepy')
def _():
    lathe([(0, 0), (.5, 0), (.35, .15), (.15, .25), (0, .25)], m='skin#4a2a5a', seg=24, sm=2, flute=(6, .1))
    for i in range(11):
        a = i*2.4
        d = np.array([math.cos(a), math.sin(a), 0])
        n = np.array([-d[1], d[0], 0])*(1 if i % 2 else -1)
        h = rand(.7, 1.5)
        q = spline([d*.1+[0, 0, .15], d*.25+[0, 0, h*.4], d*.2+n*.12+[0, 0, h*.75], d*.4+n*.05+[0, 0, h], d*.52-n*.06+[0, 0, h*.88]], 4)
        r = np.linspace(.06, .008, len(q))
        tube(q, list(r), 'skin#8a4aa8', 9, 0)
        for j in range(3, len(q)-2, 2):
            ball(r[j]*.45, tuple(q[j]+d*r[j]*.85), 'glow#d8a0ff*.9', s=(.7, .7, 1), seg=7, rows=5)


@asset('nature', 'pod-plant-hatching', AL+' survival-horror tower-defense', 'egg alien flora')
def _():
    lathe([(0, 0), (.6, 0), (.45, .08), (0, .12)], m='soil#4a4038', seg=20, flute=(5, .08))
    for i in range(7):
        a = i*.9
        tube([(0, 0, .1), (.35*math.cos(a), .35*math.sin(a), .16), (.75*math.cos(a+.2), .7*math.sin(a+.2), .02)], [.06, .05, .015], 'bark#4a5a3a', 7)
    lathe([(0, .05), (.2, .1), (.33, .4), (.3, .75), (.2, .95), (.12, .96), (.2, .7), (.18, .4), (0, .3)], m='skin#6a8a4a', seg=32, sm=2, flute=(8, .04)); cyl(.17, .02, (0, 0, .7), 'glow#c8ff4a*1.2', seg=20)
    for i in ring(4, .13, 45):
        loft([[(.02*k+x, y*.1*k, z) for x, y in circ(1, 6)*[.02, 1]]+[] for x, z, k in ((0, .9, 1.0), (.1, 1.05, .95), (.22, 1.12, .6), (.32, 1.08, .1))], 'skin#6a8a4a', sm=3)
    for i in range(12):
        a, z = i*2.4, .2+.6*(i/12)
        r = np.interp(z, [.1, .4, .75, .95], [.22, .34, .31, .21])
        ball(.03, (r*math.cos(a), r*math.sin(a), z), 'glow#c8ff4a*.9', s=(1, 1, .7), seg=9, rows=6)


@asset('nature', 'fern-giant-prehistoric', AL+' walking-sim', 'plant jungle jurassic')
def _():
    tube([(0, 0, 0), (.02, 0, .4), (0, 0, .8)], [.16, .12, .14], 'bark#5a4430', 12)
    for i in range(24):
        a, z = i*2.4, .1+.65*i/24
        with at(0, 0, z, (0, 0, math.degrees(a))):
            box(.05, .06, .05, (.12, 0, 0), 'bark#4a3626', (0, -30, 0))
    for i in range(13):
        a = i*2.4
        d = np.array([math.cos(a), math.sin(a), 0])
        k = 1-.3*(i/13)
        plume([d*.05+[0, 0, .78], d*.45*k+[0, 0, 1.2+.02*i], d*1.0*k+[0, 0, 1.2+.03*i], d*1.45*k+[0, 0, .85+.04*i]], .27, 22, 'leaf', ('#2f6a2f', '#8ac04f'), .024, .3, .3, (.02, .004), 'leaf#5a7a3a')
    for i in range(3):
        a = i*2.1
        tube([(.04*math.cos(a), .04*math.sin(a), .8), (.06*math.cos(a), .06*math.sin(a), 1.15), (.12*math.cos(a), .12*math.sin(a), 1.25), (.13*math.cos(a), .13*math.sin(a), 1.17), (.09*math.cos(a), .09*math.sin(a), 1.17)], [.02, .018, .022, .018, .01], 'leaf#8aa84a', 7)


@asset('nature', 'coral-reef-colourful', AL+' fishing', 'underwater sea plant')
def _():
    rock(1.5, 1.1, .3, m='stone#7a7468', cuts=20)
    for x, y, c, h, n in ((-.45, .1, '#e8504a', .75, 9), (.42, .15, '#f0a03a', .6, 8)):
        with at(x, y, .2):
            branches(h, .05, 1, n, m='skin'+c, spread=36, up=.7, gnarl=.05, start=.25, ratio=.65)
    sheet(lambda u, v: ((u-.5)*.75*(.25+.75*v)+.0, .28+.05*math.sin(u*9), .25+.65*v*(1-.4*(2*u-1)**2)), 18, 8, 'skin#a84ac0', .02)
    for i in range(9):
        a = i*2.4
        x, y, h = .1+.12*math.cos(a), -.22+.1*math.sin(a), rand(.15, .38)
        lathe([(0, 0), (.035, 0), (.045, h), (.032, h+.01), (.025, h*.6), (0, h*.6)], (x, y, .2), 'skin#4ac0b0', 11)
    blob(.2, (-.15, -.28, .3), 'skin#e8c84a', (1.2, 1, .75), n=.03, freq=2)
    for i in range(26):
        a, e = i*2.4, 1.2*i/26
        ball(.018, (-.15+.23*math.cos(a)*math.cos(e), -.28+.19*math.sin(a)*math.cos(e), .3+.15*math.sin(e)), 'skin#c89a2a', seg=6, rows=4)
    for i in range(12):
        x, y = .5+rand(-.1, .1), -.2+rand(-.1, .1)
        tube([(x, y, .15), (x+.03*math.sin(i), y, .35), (x+.06*math.sin(i*2), y, .5)], [.014, .012, .008], 'skin#f08ab0', 6); ball(.014, (x+.06*math.sin(i*2), y, .5), 'skin#fbd0e0', seg=7, rows=5)


@asset('nature', 'vine-wall-overgrown', AL+' dungeon-crawler', 'ivy ruin plant jungle')
def _():
    for r in range(6):
        for c in range(4):
            if r > 3 and c > 3-(r-3):
                continue
            box(.6 if c+(r % 2) else .3, .4+rand(-.03, .03), .33, (-1.05+c*.62+(.15 if r % 2 else 0), 0, r*.345), 'stone#8a8578', b=.03)
    for i in range(9):
        x = -1.15+i*.26
        h = 2.0 if x < .2 else 1.5
        q = [(x+.12*math.sin(z*3+i), -.23-.02*math.sin(z*5), z) for z in np.linspace(.0, h*rand(.7, 1), 9)]
        tube(q, [.022, .012, .005], 'bark#4a4a2a', 6, 2)
        for p in spline(q, 4):
            for s in sides():
                if rand() < .75:
                    leaf(rand(.1, .16), .09, (p[0], p[1]-.01, p[2]), 'leaf'+pick('#3f7a34', '#5a9a42', '#2f6a30'), (rand(-30, 30), 40, -90+s*rand(20, 60)), droop=.3, t=0)
    for i in range(6):
        ball(.045, (rand(-1, .4), -.27, rand(.3, 1.7)), 'leaf#e84a8a', s=(1, .7, 1), seg=8, rows=6)
    for i in range(8):
        tuft(14, .3, .02, .07, at_=(-1.2+i*.32, -.35, 0))


@asset('nature', 'thorn-bramble-barrier', AL+' tower-defense dungeon-crawler', 'hazard plant spikes')
def _():
    for i in range(9):
        t = i/8
        q = [(-1.2+rand(0, .5), rand(-.3, .3), 0)]
        for k in range(4):
            q.append((-1.0+k*.55+rand(-.2, .2), rand(-.35, .35), rand(.2, 1.1)))
        q.append((1.2-rand(0, .4), rand(-.3, .3), 0))
        r = rand(.03, .055)
        P = spline(q, 7)
        tube(P, r, 'bark#4a3040', 8, 0)
        for j in range(2, len(P)-2, 2):
            d = S.rng.normal(size=3); d /= np.linalg.norm(d)
            rod(tuple(P[j]), tuple(P[j]+d*r*3.6), r*.55, 'bone#c8a890', .001, 5)
    for i in range(6):
        ball(.05, (rand(-.9, .9), rand(-.3, .3), rand(.3, .9)), 'gloss#7a1f3a', seg=10, rows=7)
