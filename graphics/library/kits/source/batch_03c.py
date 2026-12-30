"""Batch 3: sea life."""
from batch_03_parts import *  # noqa: F401,F403


# ---- sea life
SEA = 'fishing survival-crafting virtual-pet'


@asset('creatures', 'great-white-shark', SEA+' open-world-adventure', 'sea ocean predator fish')
def _():
    with at(0, 0, 1.0):
        fish(4.2, [(.03, .03, 0, .05), (.24, .22, .08, .02), (.42, .42, .25, 0), (.44, .48, .4, 0), (.3, .34, .62, .02), (.12, .14, .85, .05), (.05, .08, 1, .06)], 'scale', 'leather#66727c', eye=.035, dorsal=(.36, .5, .55), tail=.85, sweep=.35, pec=.6, anal=.16, tint=('#eef0ee', '#5f6c78'))
        sheet(lambda u, v: ((u-.5)*.46, -1.72+.7*(2*u-1)**2*.5+v*.1, -.1-.12*(1-(2*u-1)**2)), 12, 1, 'black', .02)
        for i in range(11):
            u = (i+.5)/11
            ball(.022, ((u-.5)*.45, -1.735+.35*(2*u-1)**2, -.115-.12*(1-(2*u-1)**2)), 'bone#f6f2e6', s=(.8, .5, 1.6), seg=6, rows=5)
        for s in sides():
            for k in range(5):
                box(.012, .016, .3, (s*(.395+.012*k), -1.1+k*.075, -.14), 'black', (0, s*12, 0), b=0)


@asset('creatures', 'dolphin-bottlenose', SEA+' open-world-adventure', 'sea ocean mammal')
def _():
    with at(0, 0, .6, (-14, 0, 0)):
        fish(2.3, [(.03, .03, 0, -.06), (.05, .045, .09, -.05), (.15, .16, .17, .02), (.22, .24, .36, 0), (.17, .19, .6, .01), (.06, .09, .88, .05), (.03, .05, 1, .06)], 'gloss#ffffff', 'gloss#5f7c96', eye=.018, dorsal=(.42, .56, .26), tail=0, pec=.3, anal=0, tint=('#e6edf2', '#5f7c96'))
        for s in sides():
            extr([(0, 0), (s*.1, .02), (s*.42, .24), (s*.4, .3), (s*.14, .2), (0, .2)][::s], .03, (0, 1.06, .045), 'gloss#5f7c96', 'xy', b=.012)


@asset('creatures', 'octopus-orange', SEA, 'sea ocean tentacles')
def _():
    c = '#d8643a'
    P = [((0, .1, .42), None, (.19, .24, .22), 0, c), ((0, -.02, .22), None, (.15, .15, .12), 0, c)]
    for i in range(8):
        a = math.radians(22.5+i*45)
        d = np.array([math.cos(a), math.sin(a), 0])
        n = np.array([-d[1], d[0], 0])*(1 if i % 2 else -1)
        q = spline([d*.08+[0, 0, .16], d*.26+[0, 0, .07], d*.46+n*.08+[0, 0, .035], d*.6+n*.02+[0, 0, .03], d*.68-n*.12+[0, 0, .05]], 3)
        r = np.linspace(.07, .012, len(q))
        P += [(tuple(q[j]), tuple(q[j+1]), r[j], r[j+1], c) for j in range(len(q)-1)]
        for j in range(3, len(q)-2, 2):
            ball(r[j]*.42, tuple(q[j]-[0, 0, r[j]*.7]+n*r[j]*.5), 'skin#f0b8a0', s=(1, 1, .5), seg=8, rows=5)
    sdf(P, .035, 78, 'skin')
    for s in sides():
        ball(.042, (s*.1, -.12, .3), 'gloss#f4e6c0', seg=14, rows=10)
        box(.045, .02, .012, (s*.117, -.152, .296), 'black', (0, 0, s*30))


@asset('creatures', 'crab-red', SEA, 'sea beach claws')
def _():
    c = 'gloss#c8402a'
    ball(.15, (0, 0, .13), c, s=(1.15, .8, .5), seg=24, rows=14)
    ball(.12, (0, 0, .1), 'gloss#e8a878', s=(1.2, .85, .5), seg=20, rows=10)
    for i in range(7):
        ball(.012, (rand(-.1, .1), rand(-.06, .06), .198), c, seg=8, rows=5)
    for s in sides():
        rod((s*.05, -.1, .17), (s*.055, -.125, .23), .008, c)
        ball(.018, (s*.055, -.127, .24), 'gloss#15100d')
        for i in range(4):
            y = -.05+i*.045
            tube([(s*.14, y, .12), (s*.25, y*1.8, .17), (s*.33, y*2.6, 0)], [.016, .014, .004], c, 7, 0)
        tube([(s*.13, -.07, .12), (s*.22, -.12, .14), (s*.2, -.2, .14)], [.018, .022, .02], c, 8)
        ball(.048, (s*.19, -.245, .145), c, s=(.85, 1.25, .75), rot=(0, 0, s*12), seg=16, rows=10)
        for q in (-1, 1):
            tube([(s*.18+q*.02, -.28, .145), (s*.17+q*.038, -.33, .148), (s*.165+q*.006, -.38, .145)], [.018, .014, .003], c, 8)


@asset('creatures', 'jellyfish-glowing', SEA+' walking-sim', 'sea ocean deep')
def _():
    lathe([(.0, .02), (.12, .03), (.2, .0), (.22, .03), (.21, .1), (.15, .19), (.07, .235), (0, .245)], (0, 0, .75), 'gem#c07ae8', 32, sm=3, flute=(12, .03))
    lathe([(0, 0), (.09, .01), (.07, .1), (0, .13)], (0, 0, .78), 'glow#ffb0f0*.7', 18, sm=2)
    for i in ring(16, .2):
        q = [(rand(-.03, .02), rand(-.03, .03), .76-k*.14) for k in range(int(rand(4, 6)))]
        tube(q, [.006, .004, .002], 'gem#d8a0f0', 5, 3)
    for i in ring(4, .05, 20):
        sheet(lambda u, v: (.03*math.sin(u*9+i)+v*.045*(1-u*.6), .03*math.sin(u*7+i*2+v*3), .8-u*.6), 16, 2, 'gem#f0c0f4', .004)


@asset('creatures', 'seahorse-yellow', SEA, 'sea ocean')
def _():
    p = spline([(0, .02, .3), (0, .03, .27), (0, .0, .22), (0, -.005, .17), (0, .03, .11), (0, .05, .06), (0, .02, .025), (0, -.015, .04), (0, -.005, .065), (0, .015, .055)], 5)
    n = len(p)
    r = np.interp(np.linspace(0, 1, n), [0, .1, .3, .42, .6, .8, 1], [.016, .015, .034, .032, .016, .009, .003])
    r = r*(1+.07*np.cos(np.arange(n)*math.pi))
    tube(p, list(r), 'scale#e8b52a', 10, 0)
    ball(.026, (0, .0, .315), 'scale#e8b52a', s=(.8, 1.1, .95))
    rod((0, -.015, .31), (0, -.068, .295), .011, 'scale#e8b52a', .008)
    cyl(.011, .008, (0, -.07, .294), 'scale#e8b52a', axis='y', seg=12)
    for i in range(5):
        lathe([(.007, 0), (0, .022)], (0, .005+i*.006, .335-i*.004), 'scale#d8902a', 6, (-15-i*18, 0, 0))
    for s in sides():
        ball(.006, (s*.02, -.012, .32), 'gloss#15100d')
        leaf(.022, .016, (s*.018, .012, .3), 'gem#f4d878', (0, -10, 20 if s > 0 else 160), t=.001)
    with at(0, .035, .2):
        for i in range(5):
            leaf(.045, .016, (0, 0, -.02+i*.011), 'gem#f4d878', (0, -30+i*15, 90), t=.001)


@asset('creatures', 'manta-ray', SEA+' walking-sim', 'sea ocean')
def _():
    def f(sg):
        def g(u, v):
            x = (2*u-1)
            a = abs(x)
            y0, y1 = -.5+.55*a**1.3, .55-.42*a**.7
            y = y0+(y1-y0)*v
            t = .15*(1-a)**1.3*math.sin(math.pi*min(1, v*.9+.05))**.7
            return x*1.5, y, .5+.28*a**2+sg*t
        return g
    sheet(f(1), 28, 10, 'skin#33404c', 0)
    sheet(lambda u, v: f(-1)(1-u, v), 28, 10, 'skin#e8ebea', 0)
    tube([(0, .5, .5), (0, .9, .5), (0, 1.5, .56)], [.03, .015, .004], 'skin#33404c', 7)
    for s in sides():
        tube([(s*.16, -.44, .5), (s*.2, -.6, .49), (s*.13, -.7, .46)], [.05, .045, .015], 'skin#33404c', 8, flat=.5)
        ball(.03, (s*.27, -.36, .55), 'gloss#101010')
        for k in range(4):
            box(.1, .012, .006, (s*(.22-.01*k), -.18+k*.07, .39+.01*k), 'black', (0, s*8, s*-14), b=0)


@asset('creatures', 'pufferfish-spiky', SEA, 'sea ocean fish round')
def _():
    lo, hi = lin('#f4ecd0'), lin('#d8a83a')
    t = np.linspace(-90, 90, 15)
    ball(.14, (0, 0, .17), 'gloss#e0b048', seg=26, rows=16, lo=-5)
    ball(.139, (0, 0, .17), 'gloss#f4ecd0', seg=26, rows=16, hi=0)
    for i in range(70):
        z = 1-2*(i+.5)/70
        a = i*2.39996
        n = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z])
        if n[1] < -.86 or n[1] > .93:
            continue
        rod(tuple(n*.136+[0, 0, .17]), tuple(n*.172+[0, 0, .17]), .006, 'bone', .0006, 5)
    for s in sides():
        ball(.034, (s*.075, -.1, .215), 'gloss#f8f8f0')
        ball(.02, (s*.085, -.127, .22), 'gloss#101010')
        leaf(.08, .06, (s*.13, 0, .16), 'gem#e8c05a', (0, -10, 25 if s > 0 else 155), t=.002)
    torus(.018, .008, (0, -.138, .16), 'skin#d88a6a', axis='y', seg=16, seg2=7)
    extr([(.13, .16), (.13, .18), (.2, .225), (.21, .17), (.2, .115)], .006, m='gem#e8c05a', plane='yz', b=0)


@asset('creatures', 'starfish-coral-rock', SEA, 'sea reef decor')
def _():
    rock(.55, .45, .2, m='stone#7f7a70', cuts=20)
    with at(-.03, -.08, .185, (12, 0, 14)):
        P = [((0, 0, 0), (math.cos(a)*.14, math.sin(a)*.14, -.005), .042, .012, '#e2703a') for a in np.radians(90+72*np.arange(5))]
        sdf(P, .018, 48, 'skin')
        for a in np.radians(90+72*np.arange(5)):
            for k in range(4):
                ball(.006, (math.cos(a)*(.025+k*.028), math.sin(a)*(.025+k*.028), .036-k*.006), 'skin#f8c8a0', seg=6, rows=4)
    for x, y, c, h in ((.18, .06, '#d84a6a', .26), (-.2, .1, '#e8a03a', .2)):
        for i in range(7):
            a = i*2.4
            q = [(x, y, .1), (x+.03*math.cos(a), y+.03*math.sin(a), .1+h*.5), (x+.09*math.cos(a), y+.07*math.sin(a), .1+h*rand(.8, 1.1))]
            tube(q, [.018, .015, .013], 'skin'+c, 7)
            ball(.014, q[2], 'skin'+c, seg=8, rows=6)
    for i in range(5):
        cyl(.016+.004*(i % 3), .06+.02*(i % 2), (.03+i*.03, .15-.01*i, .1), 'skin#8f6ac0', r2=.022, seg=10)


@asset('creatures', 'whale-humpback', SEA+' open-world-adventure walking-sim', 'sea ocean giant mammal')
def _():
    with at(0, 0, 2.2):
        fish(12, [(.25, .2, 0, .15), (.95, .7, .08, .1), (1.35, 1.2, .25, -.05), (1.4, 1.35, .4, -.1), (.95, .95, .62, .1), (.35, .4, .88, .35), (.18, .22, 1, .4)], 'skin#ffffff', 'skin#39434e', n=20, eye=.09, dorsal=(.6, .68, .35), tail=0, pec=0, anal=0, tint=('#dfe3e2', '#39434e'))
        for s in sides():
            extr([(0, -.4), (s*.7, -.1), (s*2.2, .9), (s*2.1, 1.3), (s*.9, .95), (0, .7)][::s], .14, (0, 5.6, .35), 'skin#39434e', 'xy', b=.06)
            extr([(0, 0), (s*1.0, .4), (s*3.0, 1.9), (s*2.9, 2.2), (s*1.2, 1.5), (0, 1.1)][::s], .18, (s*1.1, -3.0, -.7), 'skin#39434e', 'xy', b=.07, rot=(0, s*22, 0))
        for k in range(9):
            x = (k-4)*.24
            tube([(x*(.55+.45*math.sin(math.pi*(t*.8+.15))), -5.6+t*5.4, -.1-math.sqrt(max(.02, 1-(x/1.42)**2))*np.interp(t, [0, .3, .6, 1], [.5, 1.02, 1.28, 1.33])) for t in np.linspace(.02, 1, 10)], .035, 'skin#aeb6b8', 5, 0)
