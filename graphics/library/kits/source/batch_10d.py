"""Batch 10: enchanted forest and starship."""
from parts10 import *  # noqa: F401,F403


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
