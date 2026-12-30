"""Batch 8: farmyard, Japanese garden and town, mythical creatures, planets and aliens, street food."""
from families import *  # noqa: F401,F403

FM = 'farming-sim life-sim tycoon'


# ---- farm
@asset('nature', 'hay-bale-round', FM, 'straw field countryside')
def _():
    lathe([(0, -.6), (.6, -.6), (.66, -.55), (.68, 0), (.66, .55), (.6, .6), (0, .6)], (0, 0, .67), 'straw', 36, (0, 90, 0)); [torus(.683, .008, (x, 0, .67), 'rope', axis='x', seg=36, seg2=4) for x in (-.4, -.13, .13, .4)]
    for s in sides():
        tube([(s*(.605+.0*t), .67*.85*t/24*math.cos(t), .67+.67*.85*t/24*math.sin(t)) for t in np.linspace(1, 24, 90)], .018, 'straw#d8b860', 5, 0)
    for i in range(50):
        a = rand(0, TAU); r = rand(.3, 1.0); x, y = r*math.cos(a), r*math.sin(a)*1.0; b = rand(0, TAU)
        rod((x, y, .006), (x+.12*math.cos(b), y+.12*math.sin(b), rand(.008, .05)), .004, 'straw', .002, 4)


@asset('buildings', 'chicken-coop-red', FM, 'hen house farm')
def _():
    r = 'wood#a83a2a'
    [box(.09, .09, .5, (x*.7, y*.5, 0), 'walnut') for x in sides() for y in sides()]; box(1.6, 1.2, .06, (0, 0, .48), 'driftwood'); box(1.5, 1.1, 1.0, (0, 0, .54), r)
    [box(.05, .02, 1.0, (-.7+i*.2, -.555, .54), 'wood#8a2e22', b=0) for i in range(8)]; gable(1.5, 1.1, .5, (0, 0, 1.54), 'slate', r, .15, .05)
    [box(.06, .06, 1.0, (x*.75, y*.55, .54), 'white') for x in sides() for y in sides()]; box(.36, .04, .46, (-.35, -.56, .56), 'black'); [box(.05, .05, .5, (-.35+s*.2, -.57, .54), 'white') for s in sides()]; box(.45, .05, .05, (-.35, -.57, 1.02), 'white'); window(.36, .34, (.35, -.56, .9))
    beam((-.35, -.6, .5), (-.35, -1.5, .03), .34, .03, 'driftwood'); [box(.34, .03, .025, (-.35, -.7-.1*i, .47-.052*i), 'driftwood') for i in range(8)]
    box(.6, .4, .35, (1.05, 0, .6), r); beam((.74, 0, 1.12), (1.42, 0, .93), .5, .04, 'slate', (0, 0, 1))
    for x, y in ((.4, -1.1), (.75, -.9)):
        with at(x, y, 0, (0, 0, 40*x)):
            sdf([((0, .05, .17), (0, -.04, .17), .075, .085, '#f4ece0'), ((0, -.07, .2), (0, -.1, .3), .05, .035, '#f4ece0'), ((0, .09, .2), (0, .16, .3), .05, .02, '#f4ece0')], .03, 34, 'fur#ffffff'); rod((0, -.13, .3), (0, -.165, .29), .014, 'gloss#f0a030', .002, 7); [ball(.012, (0, -.1+.02*k, .34), 'gloss#d8202a', seg=8, rows=5) for k in range(3)]; eyes(.024, -.12, .31, .006); [rod((s*.03, 0, .1), (s*.03, -.0, 0), .007, 'gloss#f0a030', seg=6) for s in sides()]


@asset('city', 'farm-fence-gate', FM+' open-world-adventure', 'wooden field countryside')
def _():
    for x in (-2.6, -1.4, 1.4, 2.6):
        box(.14, .14, 1.3, (x, 0, 0), 'driftwood', b=.02)
    for s in sides():
        for z in (.3, .65, 1.0):
            box(1.7, .05, .13, (s*2.15, -.09, z), 'driftwood', (0, rand(-1, 1), 0))
    with node('gate', -1.32, 0, .15):
        [box(2.55, .05, .1, (1.3, 0, .05+i*.21), 'wood#a88860') for i in range(5)]; [box(.1, .07, 1.05, (x, 0, 0), 'wood#a88860') for x in (.08, 1.3, 2.52)]; beam((.1, -.04, .08), (2.5, -.04, .92), .04, .1, 'wood#a88860', (0, -1, 0)); [box(.3, .02, .05, (.12, -.06, z), 'iron') for z in (.12, .9)]; torus(.05, .01, (2.6, -.02, .75), 'iron', axis='y', seg=16, seg2=6)
    [tuft(12, .35, .03, .12, at_=(x, .05, 0)) for x in (-2.6, -1.4, 1.42, 2.5, 2.0, -2.1)]


@asset('buildings', 'silo-grain-metal', FM, 'farm storage tower')
def _():
    cyl(1.75, .2, m='concrete', seg=36)
    lathe([(1.5, 0)]+[p for i in range(24) for p in ((1.5, i*.22+.05), (1.535, i*.22+.11), (1.5, i*.22+.17))]+[(1.5, 5.3)], (0, 0, .2), 'steel#c8d0d4', 40); lathe([(1.58, 0), (1.5, .1), (.5, .95), (.4, 1.0), (.4, 1.15), (0, 1.25)], (0, 0, 5.45), 'steel#b0babf', 36)
    [beam((1.5*math.cos(a), 1.5*math.sin(a), 5.6), (.45*math.cos(a), .45*math.sin(a), 6.47), .05, .04, 'steel') for a in np.arange(12)*TAU/12]; box(.8, .1, 1.7, (0, -1.52, .25), 'steel'); box(.68, .06, 1.55, (0, -1.57, .3), 'paint#c8402a')
    [rod((1.62, s*.2, .2), (1.62, s*.2, 5.7), .025, 'steel') for s in sides()]; [rod((1.62, -.2, .4+i*.3), (1.62, .2, .4+i*.3), .016, 'steel', seg=5) for i in range(18)]; [torus(.36, .014, (1.85, 0, 1.9+i*.6), 'steel', seg=20, seg2=5) for i in range(7)]
    tube([(-1.9, 0, .5), (-1.9, 0, 6.4), (-1.6, 0, 6.8), (-.3, 0, 6.75)], .13, 'steel', 12, 3); box(.6, .6, .7, (-1.95, 0, .0), 'paint#c8402a')


@asset('nature', 'crop-rows-cabbage', FM, 'vegetable field garden')
def _():
    for r in range(3):
        loft([[(x, y, z) for x, z in ((-.24, 0), (-.17, .13), (0, .17), (.17, .13), (.24, 0))] for y in np.linspace(-1.1, 1.1, 12)], 'soil#5a4030', (r*.6-.6, 0, 0))
        for i in range(4):
            with at(r*.6-.6, -.82+i*.55, .15, (0, 0, rand(0, 360))):
                ball(.1, (0, 0, .09), 'leaf#a8d080', seg=14, rows=9)
                for k in range(11):
                    leaf(.24+.0*k, .21, (.02*math.cos(k*2.4), .02*math.sin(k*2.4), .02), 'leaf', (0, -72+k*6, k*137.5), droop=.5-.02*k, fold=-.3, t=0, tint=('#5a9a4a', '#c0e090') if k > 5 else ('#7ab860', '#d0eca0'))


@asset('tools', 'milk-churn-pails', FM, 'dairy farm bucket cans')
def _():
    lathe([(0, 0), (.15, 0), (.165, .02), (.165, .4), (.1, .52), (.095, .58), (.13, .62), (.13, .635), (0, .635)], m='steel#c0c8cc', seg=32); lathe([(0, 0), (.12, 0), (.11, .05), (.03, .06), (.03, .09), (0, .1)], (0, 0, .63), 'steel#a8b0b4', 26); [tube([(s*.15, 0, .42), (s*.21, 0, .45), (s*.2, 0, .55), (s*.1, 0, .54)], .011, 'steel', 7) for s in sides()]; [torus(.167, .006, (0, 0, z), 'steel', seg=32, seg2=5) for z in (.06, .38)]
    with at(.36, -.1, 0):
        lathe([(0, 0), (.1, 0), (.14, .22), (.146, .225), (.134, .222), (.096, .01), (0, .01)], m='steel#c0c8cc', seg=30); cyl(.129, .004, (0, 0, .18), 'liquid#fbfaf4', seg=28); tube([(-.14, 0, .2), (-.12, .06, .32), (0, .1, .37), (.12, .06, .32), (.14, 0, .2)], .005, 'steel', 6)
    with at(-.02, -.38, 0):
        cyl(.13, .03, (0, 0, .25), 'oak', seg=26); [rod((.09*math.cos(a), .09*math.sin(a), .25), (.13*math.cos(a), .13*math.sin(a), 0), .014, 'oak') for a in (.5, 2.6, 4.7)]


@asset('tools', 'pitchfork-rake-set', FM+' survival-horror', 'garden farm tools')
def _():
    box(1.2, .05, 1.0, (0, .1, 0), 'driftwood'); [box(1.24, .07, .08, (0, .08, z), 'walnut') for z in (.15, .8)]
    with at(-.35, -.02, 0, (-5, -4, 0)):
        rod((0, 0, .32), (0, 0, 1.65), .016, 'oak'); tube([(-.1, 0, .0), (-.1, 0, .24), (0, 0, .32), (.1, 0, .24), (.1, 0, 0)], .007, 'iron', 7, 4); [rod((x, 0, .27), (x, 0, .0), .007, 'iron', .002) for x in (-.033, .033)]
    with at(0, -.02, 0, (-5, 2, 0)):
        rod((0, 0, .05), (0, 0, 1.6), .016, 'oak'); box(.42, .03, .04, (0, 0, .03), 'iron'); [rod((-.19+i*.038, 0, .04), (-.19+i*.038, -.07, .0), .006, 'iron', .003, 6) for i in range(11)]
    with at(.35, -.02, 0, (-5, 4, 0)):
        rod((0, 0, .3), (0, 0, 1.2), .017, 'oak'); extr(spline([(-.11, .3), (-.11, .1), (0, 0), (.11, .1), (.11, .3), (0, .32)], 4, True), .01, m='steel'); tube([(-.06, 0, 1.3), (-.05, 0, 1.2), (.05, 0, 1.2), (.06, 0, 1.3), (-.06, 0, 1.3)], .012, 'oak', 7, 0)


@asset('nature', 'pig-trough-mud', FM, 'farm pen animal mud')
def _():
    o = spline([(1.3*math.cos(a)*(1+.18*math.sin(a*3)), .95*math.sin(a), 0) for a in np.arange(9)*TAU/9], 5, True)[:, :2]
    extr(o, .05, m='soil#5a4030', plane='xy', b=.02); extr(o*.75, .02, (0, 0, .038), 'gloss#4a3424', 'xy', b=0)
    [box(1.1, .04, .28, (0, .45+s*.18, .05), 'wood#8a6a48', (s*-22, 0, 0)) for s in sides()]; [box(.05, .52, .3, (s*.55, .45, .04), 'wood#8a6a48') for s in sides()]; blob(.2, (0, .45, .17), 'food#c8a868', (2.3, .7, .35), n=.12, sub=3); [ball(.05, (x, .45, .24), 'gloss'+c, seg=10, rows=7) for x, c in ((-.3, '#e0702a'), (.1, '#d8302a'), (.33, '#8ab04a'))]
    with at(-.2, -.35, .02, (0, 0, 70)):
        sdf([((0, .22, .17), (0, -.18, .18), .15, .16, '#f0a8a8'), ((0, -.22, .22), (0, -.38, .22), .12, .09, '#f0a8a8'), ((0, -.38, .2), (0, -.46, .2), .055, .05, '#e88a90')]+[((s*.1, y, .1), (s*.12, y-.06, .04), .05, .04, '#f0a8a8') for s in sides() for y in (-.12, .2)], .05, 48, 'skin#ffffff'); eyes(.065, -.38, .28, .013); [leaf(.1, .08, (s*.07, -.27, .31), 'skin#e88a90', (0, 10, -60 if s > 0 else -120), droop=.8, t=.008) for s in sides()]; tube([(0, .36, .2), (.03, .4, .22), (0, .42, .25), (-.02, .4, .22), (.01, .44, .2)], .01, 'skin#e88a90', 6); [blob(.05, (x, y, z), 'soil#5a4030', (1, 1, .4), sub=1) for x, y, z in ((.1, .1, .29), (-.08, -.05, .31), (.13, -.2, .14))]
    pass


@asset('buildings', 'beehive-wooden-box', FM, 'honey apiary bees')
def _():
    [box(.05, .05, .25, (x*.2, y*.2, 0), 'walnut') for x in sides() for y in sides()]; box(.56, .62, .05, (0, -.03, .25), 'white')
    for i, c in enumerate(('#f0ece0', '#a8c8d8', '#f0d890')):
        box(.5, .5, .23, (0, 0, .3+i*.235), 'paint'+c, b=.006); [box(.12, .02, .03, (0, s*.255, .42+i*.235), 'walnut') for s in sides()]
    box(.56, .56, .06, (0, 0, 1.0), 'steel#c0c8cc', b=.008); box(.3, .02, .03, (0, -.252, .31), 'black'); rock(.2, .15, .1, (.05, .05, 1.06), 'stone', sub=1)
    for i in range(12):
        a, r = i*2.4, rand(.3, .55)
        with at(r*math.cos(a), -.3+r*math.sin(a)*.6-.15, rand(.35, 1.2), (0, 0, rand(0, 360))):
            ball(.013, m='gloss#f0b020', s=(.8, 1.3, .8), seg=9, rows=6); [torus(.0108, .002, (0, y, 0), 'black', axis='y', seg=10, seg2=4) for y in (-.004, .006)]; [leaf(.022, .012, (0, 0, .009), 'gem#e0f0f8', (0, -25, q), t=.0004) for q in (20, 160)]
    [tuft(10, .22, .02, .1, at_=(x, y, 0)) for x, y in ((-.35, .1), (.36, -.1), (.3, .25))]


@asset('vehicles', 'hay-wagon-trailer', FM, 'farm tractor cart straw')
def _():
    for y in (-1.3, 1.3):
        for s in sides():
            wheel(.38, .2, (s*.95, y, .38), rim='paint#d8a030', spokes=0, side=s, lugs=0)
        cyl(.05, 1.8, (0, y, .38), 'iron', axis='x')
    box(2.1, 4.2, .12, (0, 0, .75), 'driftwood'); [box(.12, 4.2, .14, (s*.6, 0, .6), 'paint#b8402a') for s in sides()]; beam((0, -2.0, .55), (0, -3.2, .4), .1, .1, 'paint#b8402a')
    for y in (-2.05, 2.05):
        [box(.08, .08, 1.3, (x, y, .85), 'paint#b8402a') for x in (-.95, 0, .95)]; [box(2.0, .05, .1, (0, y, z), 'paint#b8402a') for z in (1.2, 1.6, 2.0)]
    for k in range(3):
        for i in range(2):
            for j in range(3 if k < 2 else 2):
                with at((i-.5)*.98, (j-(1 if k < 2 else .5))*1.22, .875+k*.47, (0, 0, rand(-2, 2))):
                    box(.94, 1.18, .46, m='straw', b=.03); [box(.95, .012, .465, (0, y, -.002), 'rope', b=0) for y in (-.3, .3)]


# ---- Japan
JP = 'open-world-adventure life-sim character-action'


@asset('buildings', 'torii-gate-red', JP, 'japanese shrine shinto')
def _():
    r = 'paint#c8351f'
    for s in sides():
        rod((s*1.75, 0, 0), (s*1.55, 0, 3.9), .2, r, .17, 20); cyl(.27, .3, (s*1.75, 0, 0), 'black'); cyl(.22, .12, (s*1.555, 0, 3.8), 'black')
    box(4.0, .2, .3, (0, 0, 3.0), r); box(.3, .16, .62, (0, 0, 3.3), r)
    f = lambda z, h, L, d, m, c: loft([[(x, y, z+c*(abs(x)/2.6)**2.5+zz) for y, zz in ((-d/2, 0), (d/2, 0), (d*.55, h), (-d*.55, h))] for x in np.linspace(-L, L, 13)], m, soft=20)
    f(3.92, .25, 2.4, .36, r, .3); f(4.16, .16, 2.65, .52, 'black', .33); box(.5, .08, .6, (0, -.12, 3.25), 'black'); box(.4, .04, .5, (0, -.16, 3.3), 'gold')
    tube([(-1.5, -.24, 2.85), (-.8, -.26, 2.6), (0, -.26, 2.52), (.8, -.26, 2.6), (1.5, -.24, 2.85)], [.05, .08, .1, .08, .05], 'rope', 10); [extr([(-.06, 0), (.06, 0), (.06, -.14), (.0, -.14), (.0, -.28), (.12, -.28), (.12, -.44), (.02, -.44), (.02, -.3), (-.06, -.3)][::-1], .01, (x, -.3, 2.55+.12*abs(x)), 'white', b=0) for x in (-.8, 0, .8)]
    box(5.0, 1.6, .1, (0, 0, -.08), 'stone')


@asset('buildings', 'pagoda-five-storey', JP+' city-builder', 'japanese temple tower')
def _():
    r, w = 'paint#a8321f', 'plaster#efe6d4'
    box(5.4, 5.4, .5, m='stone', b=.05); [box(1.4, .4, .17*(i+1), (0, -3.1+i*.0+.3*i-.3, 0), 'stone') for i in range(3)]
    z = .5
    for k in range(5):
        W = 3.4-.42*k
        h = 1.25-.08*k
        box(W, W, h, (0, 0, z), w); [box(.18, .18, h, (x*W/2, y*W/2, z), r) for x in sides() for y in sides()]
        for q in range(4):
            with at(rot=(0, 0, q*90)):
                [box(.13, .1, h, (s*W*.18, -W/2, z), r, b=0) for s in sides()]; box(W, .12, .14, (0, -W/2, z+h-.16), r, b=0); box(W*.3, .08, h*.72, (0, -W/2, z), 'walnut'); [window(W*.17, h*.42, (s*W*.33, -W/2, z+h*.28), frame=r, bars=(0, 0), sill=False) for s in sides() if q % 2 == 0]
                if k:
                    rail([(-W*.6, -W*.6, z), (W*.6, -W*.6, z)], .025, 4, .32, r)
        z += h
        R = W/2+1.0
        rings = []
        for a, t in ((R, 0), (R*.98, .08), (R*.72, .22), (W/2*.8, .55)):
            ring_ = []
            for q in range(4):
                for u in np.linspace(-1, 1, 7)[:-1]:
                    p = np.array((u, -1.)); c, s = math.cos(q*math.pi/2), math.sin(q*math.pi/2)
                    up = .28*abs(u)**3*(a/R)**3
                    ring_.append(((p[0]*c-p[1]*s)*a, (p[0]*s+p[1]*c)*a, z-.12+t+up))
            rings.append(ring_)
        loft(rings, 'slate', soft=30)
        z += .3
    cyl(.08, 2.0, (0, 0, z), 'bronze'); [torus(.24-.018*i, .03, (0, 0, z+.4+i*.17), 'bronze', seg=20, seg2=6) for i in range(8)]; ball(.12, (0, 0, z+2.05), 'gold')


@asset('nature', 'zen-garden-raked', JP+' walking-sim', 'japanese sand stones')
def _():
    box(2.4, 1.7, .06, m='walnut'); [box(2.5, .08, .14, (0, s*.85, 0), 'walnut') for s in sides()]; [box(.08, 1.7, .14, (s*1.21, 0, 0), 'walnut') for s in sides()]
    C = [(-.5, .15, .3), (.62, -.2, .22)]
    def f(u, v):
        x, y = (u-.5)*2.32, (v-.5)*1.6
        z = None
        for cx, cy, r in C:
            d = math.hypot(x-cx, y-cy)
            if d < r+.26:
                z = .1+.012*math.cos((d-r)*72)
        return x, y, z if z is not None else .1+.012*math.cos(y*72)
    sheet(f, 58, 80, 'sand#e4dcc8', 0)
    for x, y, r, s in ((-.5, .15, .24, 1), (.62, -.2, .17, 1), (-.3, .28, .12, .6)):
        rock(r*1.9, r*1.6, r*2.2*s, (x, y, .08), 'stone#6a6e6a'); [blob(.06, (x+r*.8*math.cos(a), y+r*.7*math.sin(a), .11), 'leaf#5a8a3a', (1.4, 1.2, .5), n=.2, sub=1) for a in (0, 1.3, 2.2, 3.9, 5)]
    with at(.95, .55, .12, (0, 0, 60)):
        rod((0, 0, .02), (-.7, 0, .03), .012, 'pine'); box(.04, .24, .025, (.0, 0, .0), 'pine'); [rod((.0, -.1+i*.04, .02), (.03, -.1+i*.04, -.015), .006, 'pine', seg=5) for i in range(6)]


@asset('city', 'stone-lantern-garden', JP, 'japanese toro light')
def _():
    m = 'stone#8a8c84'
    extr(circ(.36, 6), .16, m=m, plane='xy', b=.03); lathe([(.24, 0), (.2, .06), (.12, .14), (.11, .7), (.14, .78), (.12, .82)], (0, 0, .16), m, 20); lathe([(.12, 0), (.34, .12), (.34, .2), (0, .2)], (0, 0, .94), m, 6, soft=20)
    for i in ring(6, .22, 30):
        box(.07, .09, .3, (0, 0, 1.13), m, (0, 0, 0))
    cyl(.14, .24, (0, 0, 1.14), 'glow#ffd080*1.3', seg=6); loft([[(r*(1+.0)*math.cos(a), r*math.sin(a), z+(.07 if (i % 2 == 0) else 0)*(r/.5)**3) for i, a in enumerate(np.arange(12)*TAU/12)] for r, z in ((.5, 1.42), (.51, 1.48), (.3, 1.6), (.1, 1.72))], m, soft=25); lathe([(0, 0), (.1, 0), (.12, .06), (.09, .12), (.0, .26)], (0, 0, 1.7), m, 16); [blob(.09, (.33*math.cos(a), .33*math.sin(a), .03), 'leaf#5a8a3a', (1.3, 1.1, .5), n=.2, sub=2) for a in (0, .9, 2.3, 4.0, 5.1)]; blob(.1, (.25, .1, 1.58), 'leaf#5a8a3a', (1.5, 1.2, .3), n=.2, sub=2)


@asset('buildings', 'bridge-arched-red', JP, 'japanese garden pond')
def _():
    r = 'paint#c8351f'
    z = lambda y: 1.0*math.cos(y/2.6*math.pi/2)
    Y = np.linspace(-2.6, 2.6, 25)
    for a, b in zip(Y, Y[1:]):
        beam((0, a, z(a)+.03), (0, b, z(b)+.03), 1.5, .07, 'wood#8a5a3a')
    for s in sides():
        [beam((s*.7, a, z(a)-.12), (s*.7, b, z(b)-.12), .12, .2, r) for a, b in zip(Y[::2], Y[2::2])]
        for y in Y[::4]:
            cyl(.065, .85, (s*.72, y, z(y)), r); lathe([(.08, 0), (.08, .06), (.05, .1), (.07, .15), (0, .24)], (s*.72, y, z(y)+.83), 'gold', 14)
        for h in (.45, .75):
            [rod((s*.72, a, z(a)+h), (s*.72, b, z(b)+h), .035, r, seg=8) for a, b in zip(Y[::2], Y[2::2])]
    extr(np.c_[circ(1, 36)*[2.4, 1.7]], .05, (0, 0, -.06), 'liquid#3f8a98', 'xy', b=0); [box(1.9, .9, .12, (0, s*2.9, -.08), 'stone') for s in sides()]


@asset('characters', 'samurai-armour-warrior', JP+' soulslike', 'japanese human katana')
def _():
    r, k = 'gloss#8a1f24', 'gloss#22242a'
    c, h, l = person(1.76, top='#2a2c34', low='#2a2c34', shoe='#3a2a20', hair=None, sleeve='#3a3c46', belt='cloth#d8b050', arms=(((-.19, -.02, .62), (-.13, -.2, .6)), ((.2, .0, .62), (.17, -.12, .5))))
    for i in range(5):
        lathe([(.172-.004*i, 0), (.182-.004*i, .0), (.176-.004*i, .075), (.166, .07)], (0, .0, 1.04+i*.064), r if i % 2 else k, 26)
    for s in sides():
        for i in range(4):
            box(.13, .19, .055, (s*(.23+.012*i), 0, 1.36-i*.052), r if i % 2 else k, (0, s*(24+4*i), 0), b=.01); box(.15, .03, .06, (s*.085, -.165-.006*i, .92-i*.058), r if i % 2 else k, (-8, 0, s*-14), b=.01)
        for i in range(4):
            box(.03, .15, .06, (s*(.185+.007*i), 0, .92-i*.058), r if i % 2 else k, (0, s*-8, 0), b=.01)
        lathe([(.062, 0), (.058, .26)], (s*.115, .0, .16), k, 14); box(.05, .02, .2, (s*.115, -.062, .18), r, b=.006)
    with at(*(c+[0, 0, .055])):
        lathe([(0, .13), (.06, .118), (.108, .06), (.122, 0), (.112, 0)], m=k, seg=28, flute=(12, .03)); [lathe([(.125+.022*i, -.0-.035*i), (.15+.022*i, -.04-.035*i), (.146+.022*i, -.045-.035*i), (.12+.022*i, -.005-.035*i)], m=r if i % 2 else k, seg=28) for i in range(3)]; ball(.02, (0, 0, .135), 'gold')
        [tube([(s*.02, -.12, .04), (s*.08, -.14, .12), (s*.11, -.13, .24)], [.018, .016, .003], 'gold', 8, flat=.4) for s in sides()]; cyl(.02, .01, (0, -.125, .05), 'gold', axis='y')
    sheet(lambda u, v: (.1*math.sin((u-.5)*2.6), c[1]-.108*math.cos((u-.5)*2.6)-.012, c[2]-.02-.075*v), 14, 4, 'gloss#8a1f24', .01); [rod((x, c[1]-.125, c[2]-.055), (x, c[1]-.127, c[2]-.07), .004, 'white', seg=5) for x in (-.03, -.015, 0, .015, .03)]
    with at(*h, rot=(-62, 0, 8)):
        cyl(.013, .24, (0, 0, -.1), 'cloth#22242a'); cyl(.04, .008, (0, 0, .14), 'gold', seg=22); loft([[(x*.004, y*w-.09*(z-.15)**2, z) for x, y in ((0, -1), (1, .4), (0, 1), (-1, .4))] for z, w in ((.148, .015), (.5, .015), (.86, .013), (.93, .001))], 'steel', soft=20)
    rod((.2, .35, .82), (.17, -.12, 1.02), .017, 'gloss#22242a')


@asset('food', 'bento-onigiri-tea', JP+' cooking-and-time-management', 'japanese rice ball matcha')
def _():
    box(.34, .24, .016, m='gloss#22201e', b=.004); [box(.342, .012, .02, (0, s*.115, .008), 'gloss#8a1f24', b=.003) for s in sides()]
    extr(rrect(.18, .13, .02, 4), .012, (-.06, 0, .016), 'ceramic#4a6a7a', 'xy', b=.004)
    for i in range(3):
        with at(-.115+i*.052, .0, .028, (0, 0, 78)):
            extr(spline([(-.036, .008), (0, 0), (.036, .008), (.022, .042), (0, .066), (-.022, .042)], 4, True), .034, m='food#f8f6ee', b=.01); box(.03, .0355, .034, (0, 0, -.001), 'gloss#1f2a20', b=.002)
    for i in range(3):
        cyl(.012, .012, (.005+.0*i, .03-.028*i, .028), 'gloss#f0d040', seg=16)
    with at(.11, .03, .016):
        lathe([(0, 0), (.022, 0), (.024, .004), (.036, .03), (.037, .05), (.034, .05), (.033, .03), (0, .012)], m='ceramic#5a6a4a', seg=28); cyl(.0335, .003, (0, 0, .04), 'liquid#8ab04a', seg=26)
    [rod((.05+i*.012, -.1, .023), (.16+i*.0, -.06+i*.008, .022), .003, 'gloss#8a1f24', .002, 7) for i in range(2)]; leaf(.05, .03, (.13, -.09, .017), 'leaf#d8602a', (0, -6, 30), t=.0008)


@asset('home', 'kotatsu-table-tatami', JP, 'japanese room cushion')
def _():
    for i in range(2):
        for j in range(2):
            with at((i-.5)*1.2, (j-.5)*1.2, 0):
                box(1.176, 1.18, .05, m='straw#b8b878', b=.004); [box(.05, 1.184, .053, (s*.5665, 0, 0), 'cloth#3a5a3a', b=0) for s in sides()]
    sheet(lambda u, v: ((.45+.3*v)*np.sign(math.cos(u*TAU))*abs(math.cos(u*TAU))**.35, (.45+.3*v)*np.sign(math.sin(u*TAU))*abs(math.sin(u*TAU))**.35, .4-.34*v**.7+.015*math.sin(u*TAU*9)*v), 72, 8, 'cloth#a83a3a', .03); box(.92, .92, .035, (0, 0, .4), 'walnut', b=.01)
    for a in range(4):
        with at(rot=(0, 0, a*90)):
            box(.5, .5, .09, (0, -.98, .05), 'cloth#3a5a8a', b=.04)
    lathe([(0, 0), (.08, 0), (.14, .06), (.135, .06), (.075, .008), (0, .008)], (0, .08, .435), 'oak', 26); [ball(.036, (.06*math.cos(i*1.4)*(i < 4), .08+.06*math.sin(i*1.4)*(i < 4), .475+.035*(i > 3)), 'gloss#f08a1a', s=(1, 1, .85), seg=12, rows=8) for i in range(5)]
    [(cup(.03, .05, .003, (x, y, .435), 'ceramic#6a8a8a'), cyl(.026, .003, (x, y, .47), 'liquid#8ab04a')) for x, y in ((.27, -.2), (-.27, -.15))]


@asset('city', 'koi-streamer-kites', JP, 'japanese carp flag festival')
def _():
    cyl(.05, 4.2, m='white'); ball(.1, (0, 0, 4.25), 'gold'); cyl(.2, .1, m='stone')
    for k, (z, L, c, d) in enumerate(((3.7, 1.9, '#2a2c34', '#e8e4dc'), (3.0, 1.6, '#c8302a', '#f4e4dc'), (2.4, 1.3, '#2f6fb8', '#e4ecf4'))):
        n = 14
        R = []
        for i in range(12):
            t = i/11
            w = L*(.13*(1-.55*t))*(1+.1*math.sin(t*9))
            cy, cz = .12*math.sin(t*7+k)*t*L*.5, z-.12*t*L*.6+.05*math.sin(t*6+k)
            R.append([(.1+L*t, cy+w*math.cos(a)*.8, cz+w*math.sin(a)) for a in np.arange(n)*TAU/n])
        loft(R, 'cloth'+c, caps=False, soft=60); loft([[(p[0], cy_+(p[1]-cy_)*.96, cz_+(p[2]-cz_)*.96) for p in r] for r in R[::-1] for cy_, cz_ in (np.mean(np.array(r)[:, 1:], 0),)], 'cloth'+d, caps=False, soft=60)
        e = np.array(R[-1]).mean(0); [extr([(0, -.03), (L*.2, s*L*.16-.03), (L*.14, 0), (0, .04)][::s], .015, tuple(e), 'cloth'+c, b=0) for s in sides()]
        c0 = np.array(R[1]).mean(0)
        for s in sides():
            w = L*.13
            ball(.05*L, (c0[0]+.02, c0[1]+s*w*.72, c0[2]+w*.35), 'white', s=(1, .3, 1), seg=14, rows=9); ball(.027*L, (c0[0]+.02, c0[1]+s*w*.83, c0[2]+w*.35), 'black', s=(1, .3, 1), seg=12, rows=8)
        torus(L*.13, .01, (.1, .0, z), 'gold', axis='x', seg=22, seg2=5); rod((0, 0, z), (.1, 0, z+L*.13), .006, 'rope'); rod((0, 0, z), (.1, 0, z-L*.13), .006, 'rope')


@asset('play', 'taiko-drum-festival', JP+' tap-rhythm rhythm-action', 'japanese music')
def _():
    for s in sides():
        beam((s*.35, -.35, 0), (s*.35, .35, .5), .07, .09, 'gloss#8a1f24', (1, 0, 0)); beam((s*.35, .35, 0), (s*.35, -.35, .5), .07, .09, 'gloss#8a1f24', (1, 0, 0))
    [rod((-.35, y, .12), (.35, y, .12), .03, 'gloss#8a1f24') for y in (-.27, .27)]
    with at(0, 0, .82):
        lathe([(.38, -.42), (.44, -.3), (.47, 0), (.44, .3), (.38, .42)], m='wood#7a3a20', rot=(90, 0, 0), seg=36, sm=2)
        for s in sides():
            cyl(.385, .02, (0, s*.42, 0), 'paper#f0e4c8', axis='y', seg=36); [ball(.014, (.4*math.cos(a), s*.375, .4*math.sin(a)), 'blackiron', seg=8, rows=5) for a in np.arange(26)*TAU/26]; torus(.05, .012, (s*.485, 0, .06), 'iron', axis='x', seg=18, seg2=6)
        for i in range(3):
            q = i*TAU/3
            extr(circ(.075, 18), .006, (.09*math.cos(q), -.431, .09*math.sin(q)), 'gloss#8a1f24')
    [rod((.1+i*.06, -.6, .02), (.0+i*.06, -.2, .02), .017, 'pine') for i in range(2)]


# ---- mythical creatures
MY = RPG+' turn-based-jrpg soulslike'


@asset('creatures', 'dragon-red-adult', MY, 'fantasy wyrm fire wings boss')
def _():
    c, b = '#a8281e', '#d8a868'
    P = [((0, .5, 1.15), (0, -.5, 1.3), .42, .4, c), ((0, .4, .95), (0, -.5, 1.05), .34, .34, b), ((0, -.6, 1.45), (0, -1.1, 2.05), .27, .18, c), ((0, -1.1, 2.05), (0, -1.35, 2.5), .18, .16, c), ((0, -1.4, 2.6), (0, -1.6, 2.58), .17, .14, c), ((0, -1.6, 2.58), (0, -2.05, 2.48), .13, .08, c), ((0, -1.55, 2.4), (0, -1.95, 2.33), .08, .05, b),
         ((0, .8, 1.1), (0, 1.7, .6), .3, .17, c), ((0, 1.7, .6), (.5, 2.7, .3), .17, .07, c), ((.5, 2.7, .3), (1.1, 3.0, .5), .07, .02, c)]
    for s in sides():
        P += [((s*.3, .5, 1.0), (s*.5, .25, .6), .24, .15, c), ((s*.5, .25, .6), (s*.52, .55, .22), .13, .09, c), ((s*.52, .55, .2), (s*.54, .3, .08), .1, .08, c), ((s*.3, -.5, 1.1), (s*.42, -.4, .6), .17, .11, c), ((s*.42, -.4, .6), (s*.42, -.6, .15), .1, .07, c), ((s*.42, -.6, .1), (s*.44, -.78, .06), .08, .06, c), ((s*.09, -1.5, 2.74), (s*.1, -1.62, 2.7), .05, .04, c)]
    sdf(P, .09, 84, 'scale#ffffff'); eyes(.125, -1.62, 2.66, .032, 'glow#ffd030*1.4')
    for s in sides():
        tube([(s*.09, -1.42, 2.74), (s*.2, -1.2, 2.95), (s*.22, -.95, 3.2)], [.055, .04, .006], 'bone#4a3a30', 9); teeth_ = [rod((s*(.1-.025*i/6), -1.68-.06*i, 2.42), (s*(.1-.025*i/6), -1.69-.06*i, 2.35), .014, 'bone#f4eed8', .001, 5) for i in range(7)]
        for x, y in ((.54, .3), (.44, -.78)):
            [rod((s*x+(i-1)*.055, y-.05, .06), (s*x+(i-1)*.075, y-.17, .015), .025, 'bone#3a3028', .003, 7) for i in range(3)]
        with node('wing_l' if s > 0 else 'wing_r', s*.3, -.25, 1.55):
            e, w = np.array((s*.8, .1, .95)), np.array((s*1.4, -.15, 1.35))
            T = [np.array(p)*[s, 1, 1] for p in ((3.3, .3, 1.55), (3.0, 1.0, .7), (2.3, 1.5, .2), (1.35, 1.6, -.1), (.1, 1.0, -.25))]
            tube([(0, 0, 0), tuple(e*.6+[0, .1, 0]), tuple(e), tuple(w)], [.12, .09, .07, .06], 'scale'+c, 9, 4); rod(tuple(w), tuple(w+[0, -.2, .15]), .03, 'bone#3a3028', .003, 7)
            for p in T[:4]:
                tube([tuple(w), tuple((w+p)/2+[0, 0, .16]), tuple(p)], [.045, .035, .01], 'scale'+c, 7, 5)
            for p, q in zip(T, T[1:]):
                f = lambda u, v, p=p, q=q: tuple((w*(1-v)+(p*(1-u)+q*u)*v)+np.array([0, 0, .16*4*v*(1-v)])-(p*(1-u)+q*u-w)*(.16*4*u*(1-u)*v**3)) if q is not T[4] else tuple(((w*(1-u)+np.array([0, .1, 0])*u)*(1-v)+(p*(1-u)+q*u)*v)+np.array([0, 0, .16*4*v*(1-v)*(1-u)])-(p-w)*(.1*4*u*(1-u)*v**3))
                sheet(f, 8, 8, 'skin#d87038', .012)
    for i in range(30):
        t = i/29
        y = -1.3+3.4*t
        z = np.interp(y, [-1.35, -1.1, -.6, -.45, .5, .8, 1.7, 2.1], [2.62, 2.2, 1.72, 1.69, 1.56, 1.38, .76, .6])
        rod((max(0, y-1.7)*.5, y, z-.03), (max(0, y-1.7)*.5, y+.09, z+.15-.05*t), .045, 'bone#4a3a30', .003, 6)
    extr([(-.16, 0), (0, -.1), (.16, 0), (0, .32)], .04, (1.15, 3.03, .52), 'bone#4a3a30', rot=(0, 60, 30))


@asset('creatures', 'griffin-golden', MY, 'fantasy eagle lion wings')
def _():
    c, w = '#c8924a', '#f0e4cc'
    P = [((0, .5, .95), (0, -.35, 1.0), .24, .29, c), ((0, -.35, 1.1), (0, -.62, 1.5), .26, .19, w), ((0, -.65, 1.6), (0, -.75, 1.62), .17, .15, w), ((0, .62, 1.0), (.1, 1.0, .75), .07, .045, c), ((.1, 1.0, .75), (.2, 1.3, .95), .045, .035, c)]
    for s in sides():
        P += [((s*.15, .5, .88), (s*.2, .38, .5), .17, .085, c), ((s*.2, .38, .5), (s*.19, .56, .22), .075, .055, c), ((s*.19, .56, .2), (s*.19, .42, .06), .058, .055, c), ((s*.16, -.4, .9), (s*.18, -.42, .45), .11, .065, w), ((s*.18, -.42, .45), (s*.18, -.45, .1), .045, .035, '#e0a030')]
    V = sdf(P, .06, 74, 'fur#ffffff'); tube([(0, -.86, 1.64), (0, -1.0, 1.62), (0, -1.05, 1.5)], [.075, .055, .005], 'gloss#e8a020', 10); eyes(flank(V, -.83, 1.68), -.83, 1.68, .025, 'gem#f0a020'); blob(.09, (.21, 1.33, .98), 'fur#6a4020', (1, 1, 1.4), n=.2, sub=2)
    for s in sides():
        leaf(.16, .07, (s*.09, -.6, 1.72), 'leaf'+w, (0, -65, 90), t=.012); [tube([(s*.18, -.45, .1), (s*(.18+.05*(i-1)), -.56, .06), (s*(.18+.07*(i-1)), -.64, .01)], [.03, .022, .003], 'gloss#e0a030', 7) for i in range(3)]
        for i in range(26):
            a, z = i*2.4, 1.02+.5*i/26
            R = np.interp(z, [1.0, 1.3, 1.52], [.29, .25, .19])
            d = np.array([math.cos(a), math.sin(a)])
            leaf(.15, .07, (d[0]*R*.9, -.36-.55*(z-1.05)+d[1]*R*.9, z+.06), 'leaf'+w, (0, 66, math.degrees(a)), droop=.1, t=0) if s > 0 else None
        with node('wing_l' if s > 0 else 'wing_r', s*.2, -.15, 1.2):
            q = spline([(0, 0, 0), (s*.35, .05, .5), (s*.8, .15, .75), (s*1.15, .3, .7)], 5)
            tube(q, list(np.linspace(.085, .03, len(q))), 'fur'+c, 9, 0)
            for row, (L, W_, m) in enumerate(((.95, .15, '#8a5a2a'), (.6, .13, c), (.35, .11, w))):
                for i in range(13):
                    t = i/12
                    p = np.array(q[int(round(t*(len(q)-1)))])
                    leaf(L*(.55+.5*t), W_, tuple(p+[0, -.02*row-.01, .023*row]), 'leaf'+m, (0, 72-66*t, 90-s*(8+72*t)), droop=.15, fold=.1, t=.004)


@asset('creatures', 'phoenix-rising-fire', MY, 'fantasy bird flame rebirth')
def _():
    c = '#e8581a'
    sdf([((0, .1, 1.1), (0, -.1, 1.35), .13, .15, c), ((0, -.12, 1.45), (0, -.2, 1.68), .09, .07, '#f0801a'), ((0, -.22, 1.74), None, (.075, .09, .075), 0, '#f8b030')], .05, 50, 'fur#ffffff'); tube([(0, -.29, 1.75), (0, -.37, 1.74), (0, -.4, 1.69)], [.03, .022, .002], 'gold', 8); eyes(.055, -.265, 1.77, .013)
    [leaf(.22-.02*abs(i), .03, (0, -.2, 1.8), 'glow#ffc030*1.1', (0, -80+abs(i)*4, 90+i*24), t=.004) for i in range(-3, 4)]
    for s in sides():
        with node('wing_l' if s > 0 else 'wing_r', s*.1, -.02, 1.36):
            q = spline([(0, 0, 0), (s*.3, .02, .35), (s*.7, .08, .5), (s*1.05, .1, .85)], 5); tube(q, list(np.linspace(.055, .015, len(q))), 'fur'+c, 8, 0)
            for row, (L, W_, m) in enumerate(((.85, .12, 'gloss#c8281a'), (.55, .1, 'gloss#f0801a'), (.3, .08, 'glow#ffc030*.9'))):
                for i in range(12):
                    t = i/11
                    leaf(L*(.6+.45*t), W_, tuple(np.array(q[int(round(t*(len(q)-1)))])+[0, -.012*row-.006, 0]), m, (0, 80-95*t, 90-s*(5+78*t)), droop=.2, fold=.1, t=.004)
        [tube([(s*.05, .08, 1.02), (s*.06, .02, .88), (s*.05, -.02, .8)], [.03, .015, .014], 'gold', 7)]
    for i in range(7):
        a = (i-3)*.16
        L = 1.2-.09*abs(i-3)
        tube([(0, .15, 1.08), (.7*a, .32, .8), (2.0*a, .36, .5), (3.2*a, .3, 1.12-L*.9)], [.02, .05, .06, .004], ('gloss#c8281a', 'gloss#f0801a', 'glow#ffc030*1')[i % 3], 7, 5, flat=.25)
        ball(.035, (2.0*a, .325, .5), 'gem#ffd040', s=(.8, .4, 1.4), seg=10, rows=7)
    for i in range(11):
        a = i*2.4
        r = .35*math.sqrt(i/11)
        flame(rand(.25, .5), rand(.07, .11), (r*math.cos(a), r*math.sin(a), .02), n=3)
    lathe([(0, 0), (.5, 0), (.35, .06), (0, .09)], m='soil#2a2422', seg=20)


@asset('creatures', 'centaur-archer', MY, 'fantasy horse human bow')
def _():
    c, sk = '#7a4a2a', '#d8a078'
    P = [((0, .75, 1.0), (0, -.15, 1.0), .25, .25, c), ((0, -.25, 1.05), (0, -.32, 1.4), .22, .16, c), ((0, -.32, 1.42), (0, -.32, 1.72), .15, .2, sk), ((0, -.31, 1.85), (0, -.32, 1.95), .1, .06, sk), ((0, -.33, 2.08), None, (.1, .115, .125), 0, sk)]
    for s in sides():
        P += [((s*.14, .75, .95), (s*.17, .68, .5), .16, .075, c), ((s*.17, .68, .5), (s*.17, .8, .12), .06, .045, c), ((s*.14, -.2, .9), (s*.15, -.25, .5), .12, .065, c), ((s*.15, -.25, .5), (s*.15, -.22, .12), .055, .042, c)]
        P += [((s*.15, .8 if y else -.22, .1), (s*.15, .76 if y else -.27, .03), .05, .06, '#2a1c14') for y in (0, 1)]
    P += [((-.21, -.33, 1.78), (-.42, -.5, 1.72), .068, .052, sk), ((-.42, -.5, 1.72), (-.3, -.62, 1.76), .05, .038, sk), ((.21, -.35, 1.78), (.36, -.65, 1.78), .068, .052, sk), ((.36, -.65, 1.78), (.4, -.95, 1.78), .05, .038, sk)]
    sdf(P, .05, 84, 'skin#ffffff'); eyes(.04, -.437, 2.1, .014, 'black', 'white'); rod((-.03, -.445, 2.02), (.03, -.445, 2.02), .006, 'skin#8a3f36'); ball(.02, (0, -.45, 2.065), 'skin'+sk)
    ball(.118, (0, -.305, 2.13), 'fur#3a2214', s=(.98, 1.02, .95), rot=(-22, 0, 0), lo=0); tube([(0, -.22, 2.1), (0, -.14, 1.9), (0, -.1, 1.65)], [.1, .08, .02], 'fur#3a2214', 10); tube([(0, .97, 1.08), (0, 1.15, 1.0), (0, 1.2, .7), (0, 1.17, .4)], [.04, .08, .09, .01], 'fur#3a2214', 10); [ball(.03, (s*.1, -.32, 2.07), 'skin'+sk, s=(.4, .8, 1.3), seg=9, rows=6) for s in sides()]
    beam((-.17, -.42, 1.45), (.17, -.5, 1.8), .05, .012, 'leather#5a3420', (0, -1, 0)); torus(.17, .02, (0, -.31, 1.42), 'leather#5a3420', seg=26, seg2=7)
    with at(.4, -.99, 1.79):
        tube([(0, .28, .62), (0, .1, .42), (0, -.04, .15), (0, 0, 0), (0, -.04, -.15), (0, .1, -.42), (0, .28, -.62)], [.008, .014, .017, .02, .017, .014, .008], 'walnut', 9, 4)
    H = (-.29, -.63, 1.77)
    [rod((.4, -.71, 1.79+s*.62), H, .003, 'white', seg=5) for s in sides()]; d = np.array((.4, -.99, 1.8))-np.array(H); rod(H, tuple(np.array(H)+d*1.12), .006, 'pine'); rod(tuple(np.array(H)+d*1.12), tuple(np.array(H)+d*1.22), .016, 'steel', .001, 8)
    rod((-.1, -.05, 1.35), (.12, -.1, 1.8), .055, 'leather#5a3420'); [rod((.1+.02*math.cos(i*1.3), -.1+.02*math.sin(i*1.3), 1.78), (.15+.02*math.cos(i*1.3), -.11+.02*math.sin(i*1.3), 1.93), .006, 'pine') for i in range(5)]


@asset('creatures', 'minotaur-axe', MY, 'fantasy bull labyrinth boss')
def _():
    c = '#5a3a28'
    P = [((0, .0, 1.0), (0, -.02, 1.5), .23, .33, c), ((0, -.02, 1.62), (0, -.1, 1.8), .24, .17, c), ((0, -.14, 1.92), (0, -.24, 1.9), .17, .15, c), ((0, -.25, 1.86), (0, -.45, 1.76), .13, .1, '#7a5a44'), ((0, 0, .92), None, (.24, .19, .15), 0, '#4a2a1a')]
    A = {-1: ((-.6, -.05, 1.25), (-.52, -.42, 1.2)), 1: ((.6, -.05, 1.25), (.55, -.4, 1.08))}
    for s in sides():
        e, h = A[s]
        P += [((s*.33, 0, 1.62), e, .16, .11, c), (e, h, .105, .075, c), (h, (h[0], h[1]-.05, h[2]), .075, .07, '#7a5a44'), ((s*.14, 0, .9), (s*.22, -.12, .55), .16, .11, c), ((s*.22, -.12, .55), (s*.22, .1, .25), .1, .07, c), ((s*.22, .1, .24), (s*.23, -.0, .08), .07, .08, '#2a1c14')]
    V = sdf(P, .06, 80, 'fur#ffffff'); eyes(.09, front(V, .09, 1.96), 1.96, .026, 'glow#ff5a20*1.4'); torus(.045, .01, (0, -.545, 1.7), 'gold', axis='y', seg=20, seg2=6); [ball(.018, (s*.04, front(V, .04, 1.77), 1.77), 'black', seg=8, rows=5) for s in sides()]
    for s in sides():
        tube([(s*.13, -.13, 2.02), (s*.32, -.12, 2.08), (s*.42, -.2, 2.24), (s*.36, -.28, 2.38)], [.06, .05, .035, .004], 'bone#d8c8a0', 11); leaf(.18, .1, (s*.15, -.1, 1.95), 'fur'+c, (0, 15, 0 if s > 0 else 180), t=.02); torus(.085, .018, tuple(np.array(A[s][1])+[s*0, .08, .012]), 'gold', rot=(80, 0, 0), seg=20, seg2=6)
    lathe([(.24, 0), (.27, -.38), (.26, -.38), (.22, 0)], (0, 0, 1.0), 'cloth#8a2a22', 26, flute=(9, .05)); torus(.24, .03, (0, 0, 1.0), 'leather#3a2418', seg=28, seg2=7); box(.1, .03, .1, (0, -.25, .95), 'gold', b=.012); beam((-.28, -.25, 1.2), (.22, -.3, 1.6), .07, .015, 'leather#3a2418', (0, -1, 0))
    with at(-.52, -.46, 1.2, (0, 12, 0)):
        rod((0, 0, -.75), (0, 0, .75), .028, 'walnut'); [extr(np.array(spline([(0, .04), (.12, .07), (.33, .25), (.38, 0), (.33, -.25), (.12, -.07), (0, -.04)], 4, True))[::s]*[s, 1], .035, (0, 0, .5), 'steel', b=.014) for s in sides()]; rod((0, 0, .73), (0, 0, .92), .03, 'steel', .002, 8); [torus(.033, .008, (0, 0, z), 'brass', seg=16, seg2=5) for z in (-.7, .3, .68)]


@asset('creatures', 'mermaid-on-rock', MY+' open-world-adventure', 'fantasy sea ocean')
def _():
    rock(1.1, .9, .6, m='stone#6a7078', cuts=20); [blob(.09, (.45*math.cos(a), .4*math.sin(a), .15), 'leaf#3f7a5a', (1.2, 1, .4), n=.2, sub=1) for a in (0, 1, 2.4, 3.6, 5)]
    sk, t = '#e8b490', '#2a9a8a'
    sdf([((0, .0, .72), (0, .02, .95), .115, .085, sk), ((0, .02, .95), (0, .02, 1.12), .09, .115, sk), ((0, .02, 1.2), (0, .01, 1.28), .06, .042, sk), ((0, 0, 1.38), None, (.078, .088, .1), 0, sk), ((-.12, .02, 1.16), (-.24, .12, .92), .042, .033, sk), ((-.24, .12, .92), (-.26, .1, .66), .032, .026, sk), ((.12, .02, 1.16), (.27, -.05, 1.0), .042, .033, sk), ((.27, -.05, 1.0), (.2, -.12, 1.22), .031, .025, sk)], .035, 70, 'skin#ffffff')
    q = spline([(0, .02, .74), (.0, -.2, .62), (.08, -.48, .5), (.14, -.62, .25), (.3, -.75, .08), (.5, -.8, .15)], 6)
    tube(q, list(np.interp(np.linspace(0, 1, len(q)), [0, .15, .4, .8, 1], [.12, .15, .125, .06, .035])), 'scale'+t, 16, 0); torus(.118, .016, (0, .01, .76), 'gloss#3ac0a8', rot=(20, 0, 0), seg=24, seg2=6)
    e = q[-1]
    [leaf(.38, .22, tuple(e), 'leaf#3ac0a8', (0, -28, a), droop=.3, n=7, t=.008) for a in (-38, 25)]
    eyes(.031, -.082, 1.395, .011, 'gem#2a8ab0', 'white'); ball(.013, (0, -.092, 1.365), 'skin'+sk); rod((-.018, -.083, 1.335), (.018, -.083, 1.335), .006, 'skin#d05a5a')
    h = 'fur#c83a20'
    ball(.093, (0, .022, 1.42), h, s=(.96, 1.0, 1.0), rot=(-24, 0, 0), lo=0); [tube([(s*.05, .05, 1.44), (s*.1, .08, 1.25), (s*(.1+.03*i), .1-.02*i, 1.05), (s*(.09+.04*i), .08-.05*i, .82)], [.04, .05, .042, .006], h, 9, 5) for s in sides() for i in range(2)]; tube([(0, .06, 1.42), (0, .13, 1.2), (0, .13, .85)], [.07, .075, .01], h, 10)
    [ball(.045, (s*.048, -.075, 1.1), 'gloss#b05ad0', s=(1, .75, 1), seg=14, rows=9) for s in sides()]; extr(star(5, .032, .014), .012, (.06, -.05, 1.485), 'gloss#f0c040')


@asset('creatures', 'kraken-tentacles-ship', MY+' naval-combat', 'sea monster boss octopus')
def _():
    extr(circ(3.2, 40), .1, (0, 0, -.1), 'liquid#2f6a88', 'xy', b=0); [torus(r, .04, (0, 0, 0), 'snow', seg=44, seg2=6) for r in (1.35,)]
    c = '#8a2a4a'
    sdf([((0, .1, .3), None, (.85, .8, .55), 0, c), ((0, .3, .8), None, (.72, .75, .85), 0, c)], .3, 50, 'skin#ffffff'); [ball(.16, (s*.5, -.42, .5), 'gem#f0c020', s=(.8, .6, 1), seg=18, rows=12) for s in sides()]; [ball(.075, (s*.54, -.52, .5), 'black', s=(1.2, .5, .5), seg=12, rows=8) for s in sides()]
    for i in range(8):
        a = i*TAU/8+.4
        d = np.array([math.cos(a), math.sin(a), 0]); n = np.array([-d[1], d[0], 0])*(1 if i % 2 else -1)
        h = rand(1.3, 2.4)
        q = np.array(spline([d*.6+[0, 0, .05], d*1.4+[0, 0, .25], d*2.0+n*.1+[0, 0, h*.55], d*1.9+n*.35+[0, 0, h], d*1.55+n*.55+[0, 0, h*1.1], d*1.4+n*.35+[0, 0, h*.92]], 6))
        r = np.linspace(.27, .03, len(q)); tube(q, list(r), 'skin'+c, 11, 0)
        T = np.gradient(q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]
        for j in range(5, len(q)-3, 2):
            u = -d+T[j]*(d@T[j]); u /= np.linalg.norm(u); w = np.cross(T[j], u)
            [ball(r[j]*.27, tuple(q[j]+(u*.86+w*s*.45)*r[j]), 'skin#e8a0a8', s=(1, 1, 1), seg=7, rows=5) for s in sides()]


@asset('creatures', 'pegasus-white', MY+' open-world-adventure', 'fantasy winged horse')
def _():
    w = '#f4f2ee'
    P = [((0, .5, 1.15), (0, -.4, 1.15), .25, .27, w), ((0, -.5, 1.3), (0, -.85, 1.75), .2, .12, w), ((0, -.88, 1.8), (0, -1.0, 1.75), .125, .11, w), ((0, -1.0, 1.75), (0, -1.28, 1.52), .1, .07, w)]
    for s in sides():
        P += [((s*.15, .55, 1.05), (s*.17, .5, .62), .17, .085, w), ((s*.17, .5, .62), (s*.17, .64, .14), .065, .045, w), ((s*.15, -.42, 1.0), (s*.16, -.48 if s > 0 else -.75, .62 if s > 0 else .75), .125, .07, w), ((s*.16, -.48 if s > 0 else -.75, .62 if s > 0 else .75), (s*.16, -.46 if s > 0 else -.62, .14 if s > 0 else .38), .06, .043, w)]
        P += [((s*.17, .64, .12), (s*.17, .6, .035), .05, .062, '#c8b088'), ((s*.16, -.46 if s > 0 else -.6, .12 if s > 0 else .36), (s*.16, -.5 if s > 0 else -.6, .035 if s > 0 else .28), .05, .06, '#c8b088')]
    V = sdf(P, .055, 80, 'fur#ffffff'); eyes(flank(V, -1.02, 1.82), -1.02, 1.82, .02); [leaf(.13, .06, (s*.07, -.86, 1.88), 'leaf'+w, (0, -75, 90), t=.014) for s in sides()]; [ball(.012, (s*.045, -1.34, 1.52), 'skin#a89a98', seg=8, rows=5) for s in sides()]
    for i in range(9):
        t = i/8
        p = np.array([0, -.92+.5*t, 1.92-.42*t]); tube([tuple(p), tuple(p+[.05, .1, 0]), tuple(p+[.13, .16, -.2]), tuple(p+[.15, .13, -.36])], [.035, .045, .035, .004], 'fur#e4d8b8', 7, 4)
    [tube([(.02*i, .72, 1.25), (.03*i, .95, 1.2), (.05*i, 1.05, .8), (.06*i, 1.0, .42)], [.035, .055, .05, .005], 'fur#e4d8b8', 8) for i in (-1, 0, 1)]
    for s in sides():
        with node('wing_l' if s > 0 else 'wing_r', s*.2, -.2, 1.35):
            q = spline([(0, 0, 0), (s*.35, .1, .55), (s*.85, .25, .85), (s*1.35, .45, .9)], 5); tube(q, list(np.linspace(.08, .025, len(q))), 'fur'+w, 9, 0)
            for row, (L, W_, m) in enumerate(((1.05, .15, '#e8e8f0'), (.65, .13, '#f4f4f8'), (.36, .11, '#fcfcfc'))):
                for i in range(14):
                    t = i/13
                    leaf(L*(.55+.5*t), W_, tuple(np.array(q[int(round(t*(len(q)-1)))])+[0, -.027*row-.008, .031*row]), 'leaf'+m, (0, 70-62*t, 90-s*(8+70*t)), droop=.15, fold=.1, t=.004)


@asset('creatures', 'gargoyle-perched', MY+' stealth-action', 'stone gothic statue wings')
def _():
    m = 'stone#7a7c82'
    box(.8, .8, .18, m='stone#8a8a88', b=.03); box(.62, .62, .5, (0, 0, .18), 'stone#8a8a88', b=.03); box(.8, .8, .14, (0, 0, .68), 'stone#8a8a88', b=.03)
    c = '#ffffff'
    P = [((0, .12, 1.0), (0, -.06, 1.3), .17, .17, c), ((0, -.1, 1.38), (0, -.2, 1.48), .11, .1, c), ((0, -.22, 1.5), None, (.12, .13, .115), 0, c), ((0, -.32, 1.45), None, (.07, .07, .05), 0, c), ((0, .2, .9), (.25, .3, .86), .05, .03, c), ((.25, .3, .86), (.36, .05, .86), .03, .02, c)]
    for s in sides():
        P += [((s*.13, .1, .97), (s*.26, -.13, 1.1), .11, .075, c), ((s*.26, -.13, 1.1), (s*.2, -.02, .87), .065, .05, c), ((s*.2, -.02, .86), (s*.21, -.17, .85), .045, .05, c), ((s*.17, -.06, 1.3), (s*.25, -.2, 1.12), .07, .05, c), ((s*.25, -.2, 1.12), (s*.1, -.28, .88), .045, .04, c), ((s*.05, -.3, 1.56), (s*.09, -.28, 1.57), .03, .03, c)]
    sdf(P, .045, 58, m); [ball(.018, (s*.05, -.335, 1.525), 'glow#ff6a2a*1.5', seg=9, rows=6) for s in sides()]
    for s in sides():
        tube([(s*.06, -.18, 1.59), (s*.12, -.12, 1.7), (s*.1, -.2, 1.8)], [.035, .025, .004], m, 8); extr([(0, 0), (.16, .06), (.05, .07)][::1] if s > 0 else [(0, 0), (-.05, .07), (-.16, .06)], .02, (s*.1, -.17, 1.5), m); [rod((s*.035*k, -.375, 1.43), (s*.035*k, -.38, 1.47), .008, m, .001, 5) for k in (1,)]; [rod((s*.21+(i-1)*.035, -.2, .85), (s*.21+(i-1)*.045, -.27, .83), .014, m, .002, 6) for i in range(3)]
        w = np.array((s*.45, .3, 1.95)); B = np.array((s*.12, .12, 1.25)); T = [np.array(p)*[s, 1, 1] for p in ((.95, .45, 1.55), (.85, .4, 1.15), (.6, .35, .95), (.25, .25, .98))]
        tube([tuple(B), tuple((B+w)/2+[s*.05, .06, 0]), tuple(w)], [.045, .035, .028], m, 7); rod(tuple(w), tuple(w+[0, -.04, .1]), .018, m, .002, 6)
        [tube([tuple(w), tuple((w+p)/2+[s*.03, .05, .03]), tuple(p)], [.022, .018, .006], m, 6, 4) for p in T[:3]]
        for p, q in zip(T, T[1:]):
            L = q is T[3]
            sheet(lambda u, v, p=p, q=q, L=L: tuple(((w*(1-u)+B*u) if L else w)*(1-v)+(p*(1-u)+q*u)*v+np.array([s*.03, .05, .03])*4*v*(1-v)*(1-u*L)-((p+q)/2-w)*.16*4*u*(1-u)*v**3), 6, 6, m, .012)


@asset('creatures', 'yeti-snow-beast', MY+' survival-crafting', 'abominable snowman mountain')
def _():
    c, f = '#e8eef4', '#7a94b0'
    P = [((0, 0, .9), (0, -.05, 1.45), .4, .46, c), ((0, -.2, 1.95), None, (.25, .25, .27), 0, c), ((0, -.4, 1.9), None, (.19, .12, .2), 0, f)]
    for s in sides():
        P += [((s*.42, 0, 1.5), (s*.72, -.1, 1.0), .2, .16, c), ((s*.72, -.1, 1.0), (s*.68, -.32, .55), .15, .13, c), ((s*.68, -.34, .5), (s*.66, -.4, .4), .11, .1, f), ((s*.2, 0, .75), (s*.26, -.02, .3), .23, .18, c), ((s*.26, -.02, .14), (s*.28, -.22, .1), .14, .11, f)]
    sdf(P, .09, 78, 'fur#ffffff'); eyes(.08, -.525, 1.97, .025, 'gem#3ab0f0', 'white'); [rod((s*.13, -.5, 2.05), (s*.03, -.53, 2.01), .024, 'fur#e8eef4') for s in sides()]; ball(.045, (0, -.55, 1.9), 'skin#4a5a70', s=(1.3, .6, .8)); tube([(-.1, -.51, 1.8), (0, -.54, 1.78), (.1, -.51, 1.8)], .02, 'skin#3a4a5a', 7); [rod((s*.055, -.54, 1.785), (s*.055, -.555, 1.86), .017, 'bone#f8f4e8', .001, 7) for s in sides()]
    for s in sides():
        tube([(s*.17, -.18, 2.13), (s*.32, -.18, 2.22), (s*.36, -.25, 2.38)], [.05, .035, .004], 'bone#5a5a64', 9); [rod((s*.66+(i-1)*.06, -.43, .37), (s*.66+(i-1)*.07, -.48, .24), .022, 'bone#3a3f4a', .003, 7) for i in range(3)]; [rod((s*.28+(i-1)*.075, -.32, .08), (s*.28+(i-1)*.08, -.42, .03), .025, 'bone#3a3f4a', .003, 7) for i in range(3)]
    for i in range(110):
        a, z = i*2.4, .75+.95*(i/110)
        R = np.interp(z, [.7, .9, 1.45, 1.7], [.36, .41, .47, .36])
        d = np.array([math.cos(a), math.sin(a), 0])
        rod(tuple(d*R*.93+[0, -.03, z]), tuple(d*(R+.055)+[0, -.03, z-.16]), .035, 'fur#f4f8fc', .002, 5)


# ---- planets, aliens
SP = 'space-exploration space-trading-sim space-dogfighting'


@asset('scifi', 'planet-ringed-gas-giant', SP, 'saturn solar system')
def _():
    with at(0, 0, 1.0, (18, 14, 0)):
        B = ('#d8b888', '#c89a68', '#e8d0a0', '#b8845a', '#e0c090', '#c8a878', '#d8b888', '#a87850', '#e8d8b0', '#c89a68')
        for i in range(10):
            a, b = -90+18*i, -72+18*i
            ball(.62, m='gloss'+B[i], seg=48, rows=6, lo=a, hi=b)
        for r0, r1, c in ((.8, .95, '#c8b090'), (.97, 1.12, '#e8d8b8'), (1.16, 1.28, '#a89070'), (1.3, 1.34, '#d8c8a8')):
            lathe([(r0, -.004), (r1, -.004), (r1, .004), (r0, .004), (r0, -.004)], m='paint'+c, seg=72)


@asset('scifi', 'planet-earthlike-clouds', SP+' god-game grand-strategy', 'world ocean continents')
def _():
    R = .6
    n, m = 96, 48
    f = None
    V = []
    for j in range(m+1):
        e = -math.pi/2+math.pi*j/m
        for i in range(n):
            a = i*TAU/n
            V.append((math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e)))
    V = np.array(V)
    h = waves(V, 1.7, 11, 9)
    h = (h-np.quantile(h, .62))/np.ptp(h)
    q = lambda j, i: j*n+i % n
    P = V*(R*(1+.05*np.clip(h, 0, .3)))[:, None]
    F = {'ocean': [], 'land': [], 'hill': [], 'ice': []}
    for j in range(m):
        for i in range(n):
            k = [q(j, i), q(j, i+1), q(j+1, i+1), q(j+1, i)]
            t = [[k[0], k[1], k[2]], [k[0], k[2], k[3]]]
            if j == 0:
                t = [t[1]]
            if j == m-1:
                t = [t[0]]
            for w in t:
                g = h[w].mean()
                lat = abs(V[w][:, 2].mean())
                F['ice' if lat > .93 else 'ocean' if g < 0 else 'hill' if g > .16 else 'land'].append(w)
    for k, c in (('ocean', 'gloss#1f5a9a'), ('land', 'leaf#5a8f45'), ('hill', 'stone#a08a5a'), ('ice', 'snow')):
        if F[k]:
            w = np.array(F[k]); u, inv = np.unique(w, return_inverse=True)
            emit(P[u]+[0, 0, .7], inv.reshape(-1, 3).tolist(), c, soft=70)
    for k in range(16):
        a, e = k*2.4, rand(-.9, .9)
        d = np.array([math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e)])
        u = np.array([-math.sin(a), math.cos(a), 0])
        w = np.cross(d, u)
        L = rand(.12, .3)
        c = [(d+u*t*L+w*.05*math.sin(t*4+k)) for t in np.linspace(-1, 1, 7)]
        tube([tuple(p/np.linalg.norm(p)*R*1.045+[0, 0, .7]) for p in c], [.004, .03, .045, .04, .05, .03, .004], 'snow', 8, 3, flat=1)


@asset('scifi', 'moon-cratered', SP, 'planet lunar satellite')
def _():
    n, m = 110, 56
    V = np.array([(math.cos(e)*math.cos(a), math.cos(e)*math.sin(a), math.sin(e)) for e in np.linspace(-math.pi/2, math.pi/2, m+1) for a in np.arange(n)*TAU/n])
    r = np.ones(len(V))
    for k in range(60):
        z = S.rng.uniform(-1, 1)
        a = S.rng.uniform(0, TAU)
        c = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z])
        s = S.rng.uniform(.06, .26) if k > 5 else S.rng.uniform(.25, .4)
        d = np.arccos(np.clip(V@c, -1, 1))/s
        r += s*.42*np.where(d < 1, (d*d-1)*.9+.25, .25*np.exp(-((d-1)/.28)**2))*(d < 2.2)
    F = [t for j in range(m) for i in range(n) for t in ([] if j == 0 else [[j*n+i, j*n+(i+1) % n, (j+1)*n+(i+1) % n]])+([] if j == m-1 else [[j*n+i, (j+1)*n+(i+1) % n, (j+1)*n+i]])]
    emit(V*r[:, None]*.6+[0, 0, .68], F, 'plaster#a8a6a0', soft=60)


@asset('scifi', 'sun-star-flaring', SP+' god-game', 'solar system star')
def _():
    ball(.55, (0, 0, .9), 'glow#ffb020*1.8', seg=44, rows=28)
    for i in range(26):
        z = 1-2*(i+.5)/26
        a = i*2.4
        d = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z]); u = np.cross(d, (0, .3, 1)); u /= np.linalg.norm(u)
        if i % 3:
            c = np.array([0, 0, .9])
            blob(rand(.07, .14), tuple(c+d*.52), 'glow'+pick('#ff7a10*1.6', '#ffe060*1.9'), n=.25, sub=2)
        else:
            c = np.array([0, 0, .9]); L = rand(.12, .28); w = rand(.12, .24)
            tube([tuple(c+(d-u*w)/np.linalg.norm(d-u*w)*.53), tuple(c+d*(.55+L)-u*w*.4), tuple(c+d*(.55+L)+u*w*.4), tuple(c+(d+u*w)/np.linalg.norm(d+u*w)*.53)], [.03, .02, .02, .03], 'glow#ff7a10*1.7', 8, 5)


@asset('characters', 'alien-grey-visitor', SP+' stealth-action', 'extraterrestrial creature')
def _():
    c = '#9aa8a0'
    P = [((0, 0, .62), (0, 0, .9), .09, .1, c), ((0, 0, .95), (0, 0, 1.05), .045, .035, c), ((0, .02, 1.27), None, (.17, .19, .16), 0, c), ((0, -.05, 1.13), None, (.08, .09, .08), 0, c)]
    for s in sides():
        P += [((s*.1, 0, .9), (s*.19, .02, .66), .036, .026, c), ((s*.19, .02, .66), (s*.21, -.12, .46), .025, .02, c), ((s*.05, 0, .58), (s*.075, -.02, .32), .055, .036, c), ((s*.075, -.02, .32), (s*.08, .02, .06), .034, .025, c), ((s*.08, .02, .04), (s*.09, -.08, .025), .03, .024, c)]
        P += [((s*.21, -.12, .46), (s*(.21+.03*(i-1)), -.17, .34), .012, .009, c) for i in range(3)]
    sdf(P, .035, 80, 'skin#ffffff'); [ball(.075, (s*.078, -.13, 1.235), 'gloss#0c0e12', s=(.72, .4, 1.05), rot=(0, s*-28, s*20), seg=20, rows=13) for s in sides()]; rod((-.025, -.142, 1.1), (.025, -.142, 1.1), .004, 'skin#5a6a60'); [ball(.005, (s*.012, -.148, 1.145), 'skin#5a6a60', seg=6, rows=4) for s in sides()]
    torus(.098, .014, (0, 0, .68), 'chrome', seg=26, seg2=6); cyl(.02, .015, (0, -.108, .68), 'glow#5affb0*1.6', axis='y')


@asset('creatures', 'alien-blob-three-eyed', SP+' monster-collector 3d-platformer', 'cute monster green')
def _():
    c = '#7ad04a'
    sdf([((0, 0, .3), None, (.36, .32, .3), 0, c), ((0, 0, .55), None, (.26, .24, .25), 0, c)]+[((s*.3, -.02, .42), (s*.48, -.1, .55), .06, .05, c) for s in sides()]+[((s*.18, -.05, .1), (s*.2, -.14, .05), .11, .08, c) for s in sides()], .1, 60, 'gloss#ffffff')
    for x, h in ((-.17, .98), (0, 1.12), (.17, .98)):
        tube([(x*.6, 0, .72), (x*.9, -.02, .86), (x, -.02, h-.06)], .024, 'gloss'+c, 9); ball(.085, (x, -.03, h), 'gloss#f8f8f0', seg=20, rows=13); ball(.045, (x, -.092, h+.005), 'gem#a03ad0', s=(1, .5, 1), seg=16, rows=10); ball(.025, (x, -.113, h+.007), 'black', s=(1, .4, 1), seg=12, rows=8)
    tube([(-.13, -.265, .5), (-.06, -.3, .44), (.06, -.3, .44), (.13, -.265, .5)], .022, 'gloss#3a1a3a', 9, 4); [extr([(-.02, 0), (.02, 0), (0, -.045)][::-1], .012, (s*.06, -.322, .462), 'white') for s in sides()]; [ball(.03+.01*(i % 3), (.33*math.cos(a), .3*math.sin(a), z), 'gloss#4a9a2a', s=(.8, .8, 1), seg=10, rows=7) for i, (a, z) in enumerate(((.6, .3), (1.4, .4), (2.3, .25), (2.9, .4), (1.9, .55), (0.2, .2)))]


@asset('scifi', 'astronaut-flag-moon', SP, 'lunar landing planted')
def _():
    def f(u, v):
        x, y = (u-.5)*3, (v-.5)*2.6
        z = .05*math.sin(x*2.1)*math.cos(y*1.7)+.03*math.sin(x*5+y*3)
        for cx, cy, r in ((-.8, .5, .45), (.9, -.6, .35), (.5, .8, .25)):
            d = math.hypot(x-cx, y-cy)/r
            z += .14*r*2*(((d*d-1)*.7+.3) if d < 1 else .3*math.exp(-((d-1)/.3)**2))
        k = max(abs(2*u-1), abs(2*v-1))
        return x, y, .15+z*(1-k**6)
    sheet(f, 60, 52, 'stone#a8a6a0', .15)
    rod((0, 0, .1), (0, 0, 1.75), .014, 'chrome'); rod((0, 0, 1.72), (.85, 0, 1.72), .01, 'chrome'); sheet(lambda u, v: (.02+.82*u, .03*math.sin(u*9)*(v), 1.71-.5*v), 20, 6, 'cloth#2a5ac0', .008); extr(star(5, .13, .055), .024, (.42, .0, 1.46), 'cloth#f4f4f0')
    for i in range(7):
        with at(-.5+.17*i, -.9+.13*i+.07*(i % 2), .16, (0, 0, 40)):
            extr(rrect(.13, .055, .026, 4), .012, m='stone#7a7872', plane='xy', b=.003)
    with at(-.75, -.45, .12, (0, 0, 30)):
        box(.4, .4, .3, (0, 0, .15), 'gold', b=.03); [rod((x*.18, y*.18, .2), (x*.3, y*.3, .0), .015, 'chrome') for x in sides() for y in sides()]; [box(.42, .3, .015, (s*.46, 0, .34), 'gloss#1a3a8a') for s in sides()]; lathe([(0, 0), (.06, .01), (.14, .06), (.135, .065), (.05, .018), (0, .01)], (0, 0, .52), 'white', 22, (-20, 0, 0)); rod((0, 0, .44), (0, 0, .56), .012, 'chrome')


@asset('scifi', 'alien-hive-egg-chamber', SP+' survival-horror real-time-tactics', 'nest organic creature')
def _():
    lathe([(0, 0), (1.7, 0), (1.5, .14), (.8, .2), (0, .14)], m='skin#3a2a3a', seg=30, flute=(11, .08))
    for i in range(9):
        a = i*TAU/9
        d = np.array([math.cos(a), math.sin(a), 0]); tube([d*1.45+[0, 0, .05], d*1.6+[0, 0, .8], d*1.15+[0, 0, 1.65], d*.45+[0, 0, 2.0]], [.17, .12, .09, .04], 'skin#4a3444', 9, 5); [torus(.13-.012*k, .02, tuple(d*(1.58-.07*k*k*.4)+[0, 0, .3+.3*k]), 'skin#5a4050', seg=12, seg2=5) for k in range(3)]
    blob(.32, (0, 0, 2.0), 'skin#4a3444', (1.3, 1.3, .6), n=.15, sub=3)
    for i in range(6):
        a, r = i*2.4, .28+.13*i
        x, y, h = r*math.cos(a), r*math.sin(a), rand(.45, .65)
        with at(x, y, .13, (rand(-6, 6), rand(-6, 6), 0)):
            lathe([(0, 0), (h*.24, .02), (h*.4, h*.4), (h*.3, h*.8), (h*.1, h), (0, h*.97)], m='skin#a8a060', seg=22, sm=2, flute=(8, .04)); ball(h*.27, (0, 0, h*.45), 'glow#c8ff5a*.8', s=(1.42, 1.42, 1.1), seg=16, rows=9, lo=-20, hi=20); [leaf(h*.35, h*.2, (0, 0, h*.93), 'skin#8a6a50', (0, -35, k*90+20), droop=.5, t=.012) for k in range(4)]
    for i in range(12):
        a = i*2.4
        tube([(1.2*math.cos(a)*.9, 1.2*math.sin(a)*.9, 1.55), (1.2*math.cos(a)*.88, 1.2*math.sin(a)*.88, 1.3+.1*(i % 3))], [.022, .004], 'gloss#8a9a6a', 6, 0)


@asset('vehicles', 'space-mining-pod', SP+' colony-sim', 'spaceship small craft arms')
def _():
    y_ = 'paint#e0a020'
    sdf([((0, .1, .9), None, (.62, .7, .58), 0, '#ffffff')], .05, 34, y_); ball(.5, (0, -.32, .95), 'gloss#1a2c3a', s=(1, .75, .85), seg=30, rows=18); torus(.49, .05, (0, -.33, .95), 'gunmetal', rot=(90, 0, 0), seg=36, seg2=8); [cyl(.09, .08, (s*.42, -.52, 1.3), 'glow#fff8e0*1.6', axis='y') for s in sides()]
    for s in sides():
        cyl(.2, .8, (s*.68, .25, .7), 'gunmetal', axis='y', seg=24, b=.03); lathe([(.12, 0), (.2, .16), (.18, .16), (.08, 0)], (s*.68, .64, .7), 'steel', 22, (-90, 0, 0)); cyl(.12, .03, (s*.68, .68, .7), 'glow#5ab8ff*1.8', axis='y'); box(.06, .5, .2, (s*.88, .25, .6), y_)
        with node('arm_l' if s > 0 else 'arm_r', s*.45, -.4, .5):
            rod((0, 0, 0), (s*.15, -.4, -.12), .05, 'steel'); ball(.07, (s*.15, -.4, -.12), 'gunmetal'); rod((s*.15, -.4, -.12), (s*.02, -.8, -.05), .04, 'steel')
            if s > 0:
                lathe([(.08, 0), (.09, .04), (0, .3)], (s*.02, -.8, -.05), 'darksteel', 14, (90, 0, 0), flute=(5, .2))
            else:
                [tube([(s*.02, -.8, -.05), (s*.02+q*.09, -.9, -.05), (s*.02+q*.03, -1.02, -.05)], [.025, .025, .008], 'darksteel', 7) for q in sides()]
        tube([(s*.4, -.3, .3), (s*.45, -.35, .1), (s*.45, .5, .1), (s*.4, .45, .3)], .035, 'steel', 8, 3)
    rod((0, .3, 1.45), (.05, .4, 1.9), .012, 'steel'); ball(.03, (.05, .4, 1.92), 'glow#ff4030*1.6'); [box(.3, .04, .04, (0, .72, .8+i*.1), 'black') for i in range(4)]


@asset('scifi', 'wormhole-gate-ring', SP, 'warp jump portal stargate station')
def _():
    n = 12
    for i in range(n):
        a = i*TAU/n
        with at(1.5*math.cos(a), 0, 1.75+1.5*math.sin(a), (0, -math.degrees(a), 0)):
            box(.34, .5, .74, m='gunmetal', c=True, b=.05); box(.2, .56, .3, (.04, 0, 0), 'paint#c8d0d8', c=True, b=.03); box(.06, .3, .5, (-.17, 0, 0), 'glow#5ac8ff*1.7', c=True, b=.01)
            if i % 3 == 0:
                extr([(-.2, -.2), (.2, -.12), (.2, .12), (-.2, .2)], .4, (.3, 0, 0), 'paint#e0802a', b=.03); ball(.05, (.52, 0, 0), 'glow#ff5a2a*1.6', seg=10, rows=7)
    lathe([(1.3, 0), (.9, .06), (.5, .22), (.2, .55), (.04, .95)], (0, -.0, 1.75), 'glow#3a7af0*.9', 44, (-90, 0, 0), sm=2) ; [tube([(np.interp(t, [0, 1], [1.28, .12])*math.cos(t*5+k*1.26), .05+.85*t**3-.03, 1.75+np.interp(t, [0, 1], [1.28, .12])*math.sin(t*5+k*1.26)) for t in np.linspace(0, 1, 22)], list(np.linspace(.045, .012, 22)), 'glow#c8f0ff*1.8', 6, 0) for k in range(5)]
    box(1.8, 1.1, .2, m='gunmetal', b=.04); [beam((s*.7, 0, .1), (s*1.05, 0, .75), .4, .2, 'gunmetal', (0, 1, 0)) for s in sides()]


# ---- street food and market
MK = 'cooking-and-time-management tycoon life-sim'


@asset('city', 'food-truck-taco', MK+' open-world-crime-sandbox', 'street vendor van')
def _():
    c, w = 'paint#f0a028', 'white'
    box(2.1, 4.2, 2.2, (0, .5, .5), c, b=.08); box(2.12, 4.22, .5, (0, .5, .9), w); extr([(-1.6, .5), (-2.75, .5), (-2.8, 1.05), (-2.5, 1.25), (-2.05, 2.15), (-1.6, 2.2)][::-1], 1.95, m=c, plane='yz', b=.05); box(1.75, .05, .75, (0, -2.31, 1.32), 'gloss#22384a', (-26, 0, 0)); box(1.7, .08, .3, (0, -2.81, .72), 'gunmetal'); [cyl(.12, .06, (s*.75, -2.8, .98), 'glow#fff4d0*1.3', axis='y') for s in sides()]; box(2.0, .15, .2, (0, -2.82, .42), 'chrome')
    for y in (-1.9, 1.7):
        for s in sides():
            wheel(.4, .24, (s*.93, y, .4), rim='chrome', spokes=0, side=s)
    [box(.03, .7, .55, (s*.98, -2.0, 1.35), 'gloss#22384a') for s in sides()]
    X = -1.06
    box(.03, 2.3, 1.0, (X, .6, 1.4), 'black', b=0); box(.45, 2.4, .06, (X-.2, .6, 1.35), 'chrome'); [rod((X, .6+s*1.1, 1.1), (X-.38, .6+s*1.1, 1.34), .015, 'chrome') for s in sides()]; beam((X, .6, 2.42), (X-.85, .6, 2.75), 2.4, .05, c, (0, 0, 1)); [rod((X, .6+s*1.12, 1.9), (X-.8, .6+s*1.12, 2.7), .015, 'chrome') for s in sides()]
    with at(X-.03, .6, 1.02, (0, 0, -90)):
        text('TACOS', .28, m='paint#c8302a', t=.02)
    [cyl(.03, .14, (X-.25, .0+i*.09, 1.41), 'gloss'+q) for i, q in enumerate(('#c8302a', '#f0d040', '#4a9a3a'))]; box(.25, .5, .02, (X-.2, 1.0, 1.41), 'oak'); [extr(circ(.07, 14)[:8], .035, (X-.2, .85+i*.11, 1.45), 'food#e8b850', 'xz', b=.004, rot=(0, 0, 0)) for i in range(4)]
    with at(0, .9, 2.7):
        extr(np.vstack([[(-.55, 0), (.55, 0)], [(.55*math.cos(t), .5*math.sin(t)) for t in np.linspace(.1, math.pi-.1, 14)]]), .22, m='food#e8b850', b=.03); [blob(.1, (.42*math.cos(t), 0, .42*math.sin(t)+.07), 'gloss'+q, sub=2) for t, q in ((.3, '#4a9a3a'), (.8, '#c8302a'), (1.3, '#6a3a20'), (1.8, '#4a9a3a'), (2.3, '#c8302a'), (2.85, '#6a3a20'))]
    box(.7, .7, .2, (0, 1.9, 2.7), 'steel')


@asset('city', 'noodle-stall-lantern', MK, 'ramen asian street food cart')
def _():
    w = 'wood#7a4a2a'
    box(2.0, .8, .9, (0, 0, .12), w, b=.01); [box(.36, .02, .75, (-.8+i*.4, -.41, .2), 'wood#8a5a34', b=.008) for i in range(5)]; box(2.2, 1.1, .06, (0, -.1, 1.02), 'oak'); [box(.08, .08, 1.35, (x*.95, y*.35, 1.05), w) for x in sides() for y in sides()]
    gable(2.4, 1.3, .4, (0, 0, 2.4), 'paint#a8321f', None, .15, .06)
    for i in range(5):
        sheet(lambda u, v: (-.96+i*.39+.36*u, -.7+.03*math.sin(u*5+i)*v, 2.38-.42*v), 6, 4, 'cloth'+('#a8321f' if i % 2 == 0 else '#f0e8d8'), .01)
    for s in sides():
        rod((s*1.15, -.72, 2.42), (s*1.15, -.72, 2.3), .006, 'rope'); lathe([(0, -.42), (.08, -.42), (.08, -.39), (.15, -.32), (.17, -.2), (.15, -.09), (.08, -.02), (.08, 0), (0, 0)], (s*1.15, -.72, 2.3), 'glow#ff5a30*.9', 24, flute=None); [torus(.165-.035*abs(k), .005, (s*1.15, -.72, 2.1+k*.07), 'blackiron', seg=22, seg2=4) for k in (-1, 0, 1)]
    cyl(.2, .3, (-.55, .1, 1.08), 'steel', seg=26); cyl(.185, .01, (-.55, .1, 1.36), 'liquid#c88a3a'); cyl(.16, .24, (-.08, .12, 1.08), 'steel', seg=26)
    for i, x in enumerate((.35, .72)):
        with at(x, -.35, 1.08):
            lathe([(0, 0), (.05, 0), (.13, .08), (.125, .08), (.045, .008), (0, .008)], m='ceramic#a8321f', seg=26); cyl(.115, .004, (0, 0, .066), 'liquid#d8a050'); [torus(.03+.015*k, .006, (.03*math.cos(k*2), .03*math.sin(k*2), .073), 'food#f0d890', seg=18, seg2=5) for k in range(4)]; cyl(.03, .012, (.05, .04, .073), 'food#f8f0e0'); cyl(.013, .014, (.05, .04, .073), 'gloss#f0a020'); [rod((-.02+q*.015, -.05, .09), (.1+q*.01, .14, .13), .004, 'gloss#5a2a1a', seg=6) for q in range(2)]
    [(cyl(.16, .04, (x, -1.0, .55), 'cloth#a8321f', b=.015), legs_(x, -1.0)) for x in (-.6, .1, .75)]
    [cyl(.2, .06, (x, .0, .0), 'blackiron') for x in (-.85, .85)]


def legs_(x, y):
    for a in (.8, 2.4, 3.9, 5.5):
        rod((x+.1*math.cos(a), y+.1*math.sin(a), .55), (x+.16*math.cos(a), y+.16*math.sin(a), 0), .014, 'wood#5a3420')


@asset('city', 'fish-market-stall', MK+' fishing', 'seafood ice vendor')
def _():
    box(2.2, 1.0, .75, m='paint#3f7a98', b=.01); beam((0, -.6, .74), (0, .5, 1.1), 2.2, .06, 'steel'); beam((0, -.55, .8), (0, .46, 1.13), 2.1, .08, 'snow'); [box(.06, .06, 2.3, (s*1.08, y, 0), 'white') for s in sides() for y in (-.55, .55)]
    for i in range(8):
        sheet(lambda u, v: (-1.2+.3*i+.3*u, -.95+1.6*v, 2.15+.3*v), 1, 4, 'cloth'+('#3f7a98' if i % 2 == 0 else '#f4f4f0'), .015); extr(np.vstack([[(0, 0), (.3, 0)][::1], [(.15+.15*math.cos(t), -.12*math.sin(t)) for t in np.linspace(.1, math.pi-.1, 6)]])[::-1], .012, (-1.2+.3*i, -.95, 2.15), 'cloth'+('#3f7a98' if i % 2 == 0 else '#f4f4f0'), b=0)
    for i in range(9):
        r, k = divmod(i, 5)
        with at(-.85+k*.42+.1*r, -.3+r*.42, .95+r*.135, (18, 0, 90)):
            c = ('#a8b8c8', '#e88a6a', '#7a9ab0')[i % 3]
            with at():
                loft([[(x*w, y, z*h+.02) for x, z in circ(1, 12)] for y, w, h in ((-.17, .008, .012), (-.12, .035, .035), (-.04, .05, .045), (.06, .035, .03), (.13, .012, .012))], 'gloss'+c, sm=2); extr([(.12, -.005), (.2, -.06), (.17, 0), (.2, .06), (.12, .005)], .008, (0, 0, .02), 'gloss'+c, 'xy', b=0, rot=(0, 0, 90)); ball(.008, (.03, -.12, .035), 'black', seg=7, rows=5)
    for x in (.55, .8):
        with at(x, .2, 1.1, (18, 0, 0)):
            ball(.06, m='gloss#d8402a', s=(1.3, .9, .5)); [tube([(s*.06, y, 0), (s*.12, y*1.3, .03), (s*.15, y*1.6, -.01)], .009, 'gloss#d8402a', 6, 3) for s in sides() for y in (-.03, 0, .03)]; [ball(.025, (s*.07, -.08, .01), 'gloss#d8402a', s=(.8, 1.4, .7), seg=9, rows=6) for s in sides()]
    box(.5, .02, .22, (-.7, -.62, .45), 'black'); text('FISH', .13, (-.7, -.635, .49), 'white', t=.006); [box(.45, .35, .25, (1.45, -.2, z), 'plastic#3f8fd0', b=.015) for z in (0, .26)]; box(.4, .3, .04, (1.45, -.2, .49), 'snow')


@asset('city', 'spice-market-baskets', MK+' open-world-rpg', 'bazaar colourful sacks')
def _():
    C = ('#c8402a', '#e8a020', '#c86a1a', '#7a8a3a', '#8a3a1a', '#f0d050')
    sheet(lambda u, v: ((u-.5)*2.0, (v-.5)*1.5, .008+.004*math.sin(u*20)), 20, 2, 'cloth#7a2a3a', .01); [box(2.02, .05, .02, (0, s*.7, .002), 'cloth#e0b050', b=0) for s in sides()]
    for i, c in enumerate(C):
        x, y = -.65+(i % 3)*.65, -.32+(i//3)*.62
        lathe([(0, 0), (.2, 0), (.27, .15), (.28, .28), (.3, .31), (.27, .33), (.25, .28), (0, .26)], (x, y, .012), 'canvas#c8b088', 26, sm=2, flute=(9, .025)); lathe([(0, .26), (.02, .25), (.15, .1), (.245, 0), (0, 0)], (x, y, .285), 'sand'+c, 26, sm=1)
        with at(x+.12, y-.1, .42, (0, 30, i*50)):
            lathe([(0, 0), (.025, .004), (.035, .02), (.032, .02), (0, .008)], m='brass', seg=14); rod((.03, 0, .015), (.13, 0, .03), .005, 'brass')
        box(.12, .008, .08, (x, y-.292, .1), 'paper#f0e4c8', (0, 0, 0), b=0)


@asset('city', 'pretzel-crepe-kiosk', MK, 'snack stand round')
def _():
    extr(circ(1.1, 8, start=math.radians(22.5)), .95, m='paint#e88aa0', plane='xy', b=.01)
    for i in ring(8, 0, 0):
        box(.03, .62, .7, (1.02, 0, .13), 'white', b=.006)
    extr(circ(1.25, 8, start=math.radians(22.5)), .06, (0, 0, .95), 'oak', 'xy', b=.012); [rod((1.0*math.cos(a), 1.0*math.sin(a), 1.0), (1.0*math.cos(a), 1.0*math.sin(a), 2.2), .035, 'white') for a in np.radians(np.arange(8)*45+22.5)]
    for i in range(16):
        a0, a1 = math.radians(i*22.5), math.radians(i*22.5+22.5)
        V = np.array([(1.45*math.cos(a0), 1.45*math.sin(a0), 2.15), (1.45*math.cos(a1), 1.45*math.sin(a1), 2.15), (0, 0, 2.85)]); hull(np.vstack([V, V*[1, 1, 1]-[0, 0, .04]]), 'cloth'+('#e84a6a' if i % 2 else '#f8f4ec'))
    ball(.1, (0, 0, 2.88), 'gold'); torus(.34, .06, (0, -.0, 3.25), 'food#a8602a', axis='y', seg=26, seg2=9); tube([(-.2, -.02, 3.0), (.05, -.06, 3.2), (.24, -.02, 3.45)], .055, 'food#a8602a', 9); tube([(.2, -.02, 3.0), (-.05, -.06, 3.2), (-.24, -.02, 3.45)], .055, 'food#a8602a', 9)
    cyl(.2, .06, (-.5, -.9, 1.01), 'black', seg=26); cyl(.18, .012, (-.5, -.9, 1.07), 'food#f0d090', seg=26); rod((.35, -.95, 1.01), (.35, -.95, 1.5), .012, 'chrome'); [torus(.06, .016, (.35, -1.0+.05*0, 1.12+i*.1), 'food#a8602a', rot=(75, 0, 15*i), seg=16, seg2=7) for i in range(4)]; [cyl(.03, .15, (.75+.08*i, -.65+.07*i, 1.01), 'gloss'+c) for i, c in enumerate(('#6a3a20', '#e84a6a'))]
    text('CREPES', .16, (0, -1.045, .4), 'paint#c8304a', t=.02)


@asset('city', 'ice-cream-van-pastel', MK+' open-world-crime-sandbox', 'vehicle vendor summer')
def _():
    p, w = 'paint#f8b8cc', 'paint#fbf6ec'
    box(1.9, 2.9, 1.75, (0, .55, .4), w, b=.12); box(1.92, 2.92, .5, (0, .55, .45), p, b=.1); extr(spline([(-.8, .45), (-2.0, .45), (-2.05, .9), (-1.75, 1.1), (-1.25, 1.95), (-.8, 2.05)][::-1], 3, True), 1.8, m=p, plane='yz', b=.08); box(1.55, .04, .72, (0, -1.6, 1.13), 'gloss#22384a', (-29, 0, 0)); [cyl(.13, .05, (s*.65, -2.05, .78), 'glow#fff4d0*1.3', axis='y') for s in sides()]; box(1.8, .14, .16, (0, -2.05, .4), 'chrome', b=.04)
    for y in (-1.35, 1.3):
        for s in sides():
            wheel(.33, .2, (s*.85, y, .33), rim='chrome', spokes=0, side=s)
    [box(.03, .5, .5, (s*.91, -1.1, 1.15), 'gloss#22384a') for s in sides()]
    X = -.96
    box(.03, 1.6, .75, (X, .6, 1.2), 'black', b=0); box(.3, 1.7, .05, (X-.12, .6, 1.15), 'chrome'); [sheet(lambda u, v: (X-.5*u, -.25+.17*i+.17*v, 2.02-.22*u), 3, 1, 'cloth'+('#f08aa8' if i % 2 == 0 else '#fbf6ec'), .012) for i in range(10)]
    with at(X-.0, .6, .72, (0, 0, -90)):
        text('ICE CREAM', .17, m='paint#e84a7a', t=.02)
    with at(0, .3, 2.12):
        lathe([(.0, 0), (.06, 0), (.24, .62), (.26, .64), (0, .64)], m='food#d8a050', seg=24, flute=(12, .02)); blob(.26, (0, 0, .75), 'gloss#f8b0c8', n=.06, sub=3); blob(.2, (0, 0, 1.02), 'gloss#fbf4e0', n=.06, sub=3); ball(.07, (0, 0, 1.24), 'gloss#d8202a'); cyl(.2, .06, m='chrome')
    [ball(.05, (X-.01, -.3+i*.4, .52), 'gloss'+c, s=(.3, 1, 1), seg=12, rows=8) for i, c in enumerate(('#8ad0f0', '#f0d050', '#a8e0a0', '#f08aa8'))]


@asset('food', 'kebab-skewers-grill', MK, 'barbecue bbq charcoal meat')
def _():
    m = 'blackiron'
    box(.8, .4, .02, (0, 0, .6), m); [box(.8, .02, .18, (0, s*.2, .6), m) for s in sides()]; [box(.02, .4, .18, (s*.4, 0, .6), m) for s in sides()]; [rod((x*.36, y*.17, .6), (x*.42, y*.22, 0), .014, m) for x in sides() for y in sides()]; box(.7, .3, .02, (0, 0, .22), 'steel')
    for i in range(46):
        a = i*2.4; k = math.sqrt(i/46)
        rock(.07, .06, .05, (.36*k*math.cos(a), .16*k*math.sin(a), .62), 'black' if i % 3 else 'glow#ff5a1a*1.4', sub=1)
    for i in range(5):
        with at(-.3+i*.15, 0, .8):
            rod((0, -.36, 0), (0, .28, 0), .004, 'chrome'); [((blob(.03, (0, -.15+k*.05, 0), 'food#8a4a24', (1, .75, .9), n=.15, sub=2)) if k % 2 == 0 else box(.05, .014, .05, (0, -.15+k*.05, 0), 'gloss'+('#d8302a', '#4a9a3a', '#f0b828')[(i+k//2) % 3], c=True, b=.005)) for k in range(7)]
    cyl(.03, .14, (.28, .02, .24), 'gloss#c8302a'); lathe([(0, 0), (.05, 0), (.08, .05), (.075, .05), (0, .01)], (-.2, 0, .24), 'steel', 20); None


@asset('food', 'corn-roasted-cob-stand', MK, 'elote grilled street snack')
def _():
    box(.4, .2, .02, m='oak'); [box(.02, .2, .1, (s*.19, 0, .02), 'oak') for s in sides()]; box(.4, .2, .015, (0, 0, .115), 'oak')
    for i in range(3):
        with at(-.12+i*.12, 0, .13):
            rod((0, 0, -.03), (0, 0, .06), .006, 'pine'); lathe([(0, .045), (.018, .05), (.024, .08), (.023, .16), (.014, .21), (0, .22)], m='food#f0c030', seg=18)
            for j in range(13):
                z = .058+j*.0117
                r = np.interp(z, [.05, .08, .16, .21], [.018, .0235, .0225, .013])
                [ball(.0052, (r*math.cos(a+j*.2), r*math.sin(a+j*.2), z), 'gloss'+('#f4c838' if (int(a*7)+j*3+i) % 5 else '#8a4a1a'), s=(1, 1, .95), seg=6, rows=4) for a in np.arange(13)*TAU/13]
            if i == 1:
                [blob(.012, (.017*math.cos(q*2.4), .017*math.sin(q*2.4), .19-.012*q), 'gloss#fbf6ea', (1, 1, .8), sub=1) for q in range(5)]
            [leaf(.1, .035, (0, 0, .045), 'leaf#a8c060', (0, -20-10*(k % 2), k*72), droop=.7, t=.001) for k in range(5)]


@asset('food', 'churros-chocolate-dip', MK, 'spanish fried dessert')
def _():
    lathe([(0, 0), (.035, 0), (.05, .14), (.048, .14), (.033, .004), (0, .004)], m='paper#c8302a', seg=26)
    for i in range(7):
        a = i*2.4; r = .024*math.sqrt(i/7)
        p, q = np.array((r*.6*math.cos(a), r*.6*math.sin(a), .03)), np.array((r*2.2*math.cos(a), r*2.2*math.sin(a), .2+.02*(i % 3)))
        d = q-p; n = np.cross(d, (0, 1, .2)); n /= np.linalg.norm(n); m = np.cross(d/np.linalg.norm(d), n)
        loft([[tuple(p+d*t+(n*math.cos(b)+m*math.sin(b))*(.0095 if k % 2 else .0066)*(1 if 0 < t < 1 else .7)) for k, b in enumerate(np.arange(12)*TAU/12)] for t in (0, .03, .5, .97, 1)], 'food#c8803a', soft=20)
        [box(.0018, .0018, .0018, tuple(p+d*rand(.6, .98)+(n*math.cos(b)+m*math.sin(b))*.0095), 'white', b=0) for b in np.linspace(0, 6, 9)]
    with at(.11, -.02, 0):
        cup(.034, .04, .003, (0, 0, 0), 'ceramic#f4f0e8'); cyl(.0305, .004, (0, 0, .031), 'gloss#3a1a0c', seg=26)
        rod((.01, 0, .02), (-.03, .03, .12), .009, 'food#c8803a')


@asset('food', 'cotton-candy-pink', MK+' party-minigames', 'candyfloss fair sweet')
def _():
    for k, (x, c) in enumerate(((0, '#f8b0d0'), (.24, '#a8d0f8'))):
        lathe([(0, 0), (.005, 0), (.02, .19), (0, .19)], (x, 0, 0), 'paper#f4f0e4', 18); blob(.095, (x, 0, .27), 'snow'+c, (1, 1, 1.2), n=.16, freq=3, sub=4); [blob(.045, (x+.07*math.cos(i*2.1), .07*math.sin(i*2.1), .21+.035*(i % 4)), 'snow'+c, n=.2, freq=3, sub=2) for i in range(7)]
        tube([(x+(.1+.0*t)*math.cos(t*3)*math.sin(.5+t*.42), .1*math.sin(t*3)*math.sin(.5+t*.42), .27-.12*math.cos(.5+t*.42)) for t in np.linspace(0, 5, 40)], .006, 'snow'+c, 6, 0)
