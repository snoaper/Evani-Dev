"""Batch 3: armour and clothing."""
from batch_03_parts import *  # noqa: F401,F403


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
