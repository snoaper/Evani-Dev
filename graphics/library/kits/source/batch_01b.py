"""Batch 1: city and nature."""
from batch_01_kit import *  # noqa: F401,F403
from batch_05kit import text  # noqa: F811
from batch_02_kit import motorcar


# ---- city
@asset('city', 'sedan-family-blue', CITY+' arcade-racer', 'car vehicle')
def _():
    motorcar('#1f4f96', L=4.68, W=1.83, wb=2.78, ax0=-1.44, r=.335, tw=.225, belt=.95, roof=1.45, hood=(.82, .95), deck=(1.01, .99), nose=.70, tail=.85, screen=(-.84, .0), back=(1.02, 1.80),
             doors=4, grille='full', lamps='tall', wheels=dict(style='split', spokes=5, hub=.66), interior='leather#a08a6c', plate='LX 204')


@asset('city', 'taxi-yellow', CITY, 'car cab vehicle')
def _():
    k = motorcar('#efa90f', L=4.72, W=1.84, wb=2.80, ax0=-1.45, r=.335, tw=.225, belt=.96, roof=1.47, hood=(.83, .96), deck=(1.02, 1.0), nose=.71, tail=.86, screen=(-.80, .0), back=(1.06, 1.80),
                 doors=4, grille='wide', lamps='slim', wheels=dict(style='steel', hub=.62, rim='silver#3a3c40'), plate='TX 718')
    # lit roof sign on a rack
    with at(0, .36, 1.525):
        for s in sides():
            rod((s*.36, 0, -.075), (s*.36, 0, .02), .016, 'black')
        loft([[(x*q, y*q2, z) for x, y in rrect(.86, .20, .05, 6)] for z, q, q2 in ((0, 1, 1), (.03, 1, 1), (.034, .97, .92), (.17, .92, .62), (.186, .88, .5))], 'black', soft=30)
        for s in sides():
            with at(0, s*.080, .102, (s*-12, 0, 0)):
                box(.74, .014, .105, (0, 0, 0), 'glow#ffe2a0', c=True, b=.004)
                with at(0, s*.007, 0, (0, 0, 0 if s < 0 else 180)):
                    text('TAXI', .082, (0, 0, -.038), 'black', t=.003)
    # chequer band that follows the doors, name and number on them
    for s in sides():
        ys = np.linspace(-.66, .98, 23)
        for i, (p, q) in enumerate(zip(ys, ys[1:])):
            for j in range(2):
                if (i+j) % 2:
                    r = []
                    for y in (p, (p+q)/2, q):
                        w = k['plan'](y)
                        r.append([(s*(w+.006-(.001 if j else 0)), y, .655+(j+e)*.046) for e in (0, 1)])
                    r = np.array(r)
                    loft(r if s < 0 else r[:, ::-1], 'black', closed=False, caps=False, soft=60)
        with at(s*.934, 0, 0, (0, 0, s*90)):
            text('CITY CAB', .085, (-.02, -.006, .48), 'black', t=.004)



@asset('city', 'city-bus', CITY, 'public transport vehicle')
def _():
    c, w, gl, d = 'carpaint#b92a22', 'paint#eceae4', 'glass#4a5c62', 'gunmetal'
    L, W = 11.0, 2.5
    P = rrect(W, 2.62, .20, 6, y=1.63)

    def body():
        ys = [(-5.5, .90, .955), (-5.47, .945, .975), (-5.40, .98, .99), (-5.2, 1, 1), (5.25, 1, 1), (5.42, .985, .99), (5.48, .95, .975), (5.5, .91, .955)]
        loft([[(x*k, y, 1.63+(z-1.63)*k2) for x, z in P] for y, k, k2 in ys], c, soft=40)
    z = [(slab(rrect(2.16, 1.36, .14, x=0, y=1.90), -6, -5.1, 'xz'), gl, .010),
         (slab(rrect(1.9, .72, .10, x=0, y=2.16), 5.1, 6, 'xz'), gl, .010), (slab(rrect(1.9, .72, .05, x=0, y=1.05), 5.1, 6, 'xz'), None, .008)]
    doors = (-4.72, .35)
    for s in sides():
        e = [-3.92, -2.52, -1.10] if s > 0 else [-4.95, -3.92, -2.52, -1.10, .32]
        for y0 in e+[1.72, 3.12]:
            y1 = {-4.95: -4.02, 3.12: 4.86}.get(y0, y0+1.30)
            if s > 0 and y0 == -1.10:
                y1 = -.42
            if s > 0 and y0 == 1.72:
                y0 = 1.14
                y1 = 3.02
            z.append((slab(rrect(y1-y0, .92, .07, x=(y0+y1)/2, y=2.12), s*1.0, s*1.5), gl, .008))
        for y in (-1.8, .9, 4.4) if s < 0 else (-1.6, 4.4):
            z.append((slab(rrect(.95, .42, .03, x=y, y=.68), s*1.0, s*1.5), None, .006))
        z.append((slab([(-6, 1.40), (6, 1.40), (6, 1.52), (-6, 1.52)], s*1.0, s*1.5), w, 0))
        z.append((slab([(-6, 1.33), (6, 1.33), (6, 1.36), (-6, 1.36)], s*1.0, s*1.5), w, 0))
    cuts = [lambda y=y: cyl(.60, 4, (0, y, .50), axis='x', seg=48) for y in (-3.45, 3.0)]
    cuts += [lambda y=y: slab(rrect(1.24, 2.10, .05, x=y, y=1.48), 1.13, 1.6)(0) for y in doors]
    # hollow cabin behind real panes
    cuts.append(lambda: slab(rrect(2.36, 1.98, .12, 5, y=1.80), -5.36, 5.36, 'xz')(0))
    panels(body, c, z, cuts)
    box(2.37, 10.72, .03, (0, 0, .815), 'rubber#4a4e54', b=0)
    for s in sides():
        for y0, y1 in ((-5.0, -.9), (-.5, 3.4), (3.6, 5.2)):
            box(.10, y1-y0, .03, (s*.62, (y0+y1)/2, 2.745), 'glow#f4f1e2', c=True, b=.004)
        for y in (-3.45, 3.0):
            box(.42, 1.30, .36, (s*.97, y, .83), 'plastic#5a6068', b=.03)
        for i, y in enumerate((-2.55, -1.72, -.89, 1.62, 2.45, 3.28, 4.11) if s > 0 else (-3.38, -2.55, -1.72, -.89, -.06, .77, 1.60, 2.43, 3.26, 4.09)):
            up = .30 if -4.1 < y < -2.8 or 2.3 < y < 3.7 else 0
            box(.80, .38, .09, (s*.73, y, 1.20+up*.5), 'cloth#23407a', b=.035)
            with at(s*.73, y+.20, 1.24+up*.5, (-9, 0, 0)):
                box(.80, .085, .60, (0, 0, 0), 'cloth#23407a', b=.035)
                box(.82, .02, .52, (0, .052, .02), 'plastic#c9ccd0', b=.008)
                rod((-.36, .01, .63), (.36, .01, .63), .014, 'enamel#e8b21e')
            box(.06, .30, .38, (s*.52, y, .83), d, b=.006)
            if i % 2:
                rod((s*.34, y+.22, .83), (s*.34, y+.22, 2.74), .016, 'enamel#e8b21e')
        rod((s*.34, -4.3, 2.52), (s*.34, 4.6, 2.52), .014, 'enamel#e8b21e')
    # driver's place
    with at(-.62, -4.45, .83):
        box(.50, .46, .12, (0, 0, .36), 'black', b=.04)
        box(.48, .12, .72, (0, .25, .44), 'black', b=.04)
        cyl(.10, .36, (0, 0, 0), d)
        with at(0, -.42, .62, (62, 0, 0)):
            torus(.23, .016, (0, 0, 0), 'black', seg=32, seg2=8)
            box(.44, .04, .02, (0, 0, 0), 'black', c=True, b=.004)
        rod((0, -.42, .62), (0, -.62, .25), .025, 'black')
        box(1.02, .03, 1.05, (0, .42, 0), 'plastic#5a6068', b=.01)
    box(2.2, .34, .48, (0, -5.18, .83), 'black', b=.05)
    for y in (-3.45, 3.0):
        for s in sides():
            cyl(.60, .46, (s*.92, y, .50), 'black', axis='x', seg=40)
            a = np.radians(np.linspace(-14, 194, 25))
            tube([(s*1.247, y+.605*math.cos(t), .50+.605*math.sin(t)) for t in a], .022, 'black', 8, 0)
            with node(f"wheel_{'f' if y < 0 else 'r'}{'l' if s > 0 else 'r'}", s*1.09, y, .50):
                lathe([(.29, -.13), (.40, -.145), (.47, -.14), (.495, -.115), (.50, -.05), (.50, .05), (.495, .115), (.47, .14), (.40, .145), (.29, .13), (.29, -.13)], m='tyre', seg=56, axis='x')
                for k in (-.06, 0, .06):
                    torus(.4995, .006, (k, 0, 0), 'black', axis='x', seg=56, seg2=4)
                with at(0, 0, 0, (0, 0, 0 if s > 0 else 180)):
                    lathe([(0, .02), (.15, .02), (.17, .03), (.20, .085), (.262, .09), (.285, .11), (.295, .135), (.305, .135), (.302, .09), (.302, -.1), (0, -.1)], m='steel#c3c8cc', seg=48, axis='x')
                    lathe([(0, .13), (.05, .13), (.085, .11), (.09, .02), (0, .02)], m='steel', seg=32, axis='x')
                    for i in ring(10, .135, axis='x'):
                        cyl(.014, .03, (.02, 0, 0), 'steel', axis='x', seg=6)
                    for i in ring(8, .225, axis='x'):
                        ball(.026, (.088, 0, 0), 'black', s=(.12, 1, 1), seg=14, rows=6)
    # twin folding doors with rubber edges, handles, step light
    for y in doors:
        for k in sides():
            with at(1.205, y+k*.302, 1.48):
                extr(rrect(.585, 2.02, .02, 3), .045, (0, 0, 0), d, 'yz', b=.006, holes=[rrect(.475, 1.24, .05, 4, 0, .30), rrect(.475, .46, .05, 4, 0, -.72)])
                box(.010, .485, 1.25, (.004, 0, .30), gl, c=True, b=0)
                box(.010, .485, .47, (.004, 0, -.72), gl, c=True, b=0)
                box(.052, .018, 2.02, (.002, -k*.294, 0), 'rubber', c=True, b=.005)
                tube([(.024, -k*.20, -.30), (.060, -k*.20, -.26), (.060, -k*.20, .22), (.024, -k*.20, .26)], .012, 'enamel#e8b21e', 10, 4)
        box(.08, 1.18, .03, (1.20, y, .40), 'enamel#e8b21e', c=True, b=.006)
    # front: destination display, wipers, lights, bumper
    box(1.52, .02, .25, (0, -5.502, 2.71), 'black', c=True, b=.008)
    text('42 HARBOUR', .15, (0, -5.516, 2.635), 'glow#ffb23a*1.5', (0, 0, 0), .004)
    for x, a in ((-.62, 0), (.42, 0)):
        tube([(x, -5.50, 1.20), (x+.20, -5.55, 1.45), (x+.52, -5.545, 1.86)], .011, 'black', 8)
        tube([(x+.26, -5.542, 1.60), (x+.52, -5.546, 1.86), (x+.74, -5.542, 2.16)], .010, 'rubber', 6, 2)
    loft([[(x*k, y, z_) for x, z_ in rrect(2.42, .36, .08, 4, y=.52)] for y, k in ((-5.58, .97), (-5.55, 1), (-5.30, 1))], 'black', soft=30)
    box(.52, .012, .12, (0, -5.586, .52), 'paint#ecebe2', c=True, b=.004)
    text('BUS 42', .072, (0, -5.594, .485), 'black', (0, 0, 0), .002)
    for s in sides():
        box(.44, .03, .20, (s*.86, -5.495, .92), 'black', c=True, b=.03)
        for k, r_ in ((.74, .066), (.93, .066)):
            pipe(r_+.012, r_, .03, (s*k, -5.515, .92), 'chrome', axis='y', seg=28)
            ball(r_, (s*k, -5.503, .92), 'glow#f3f7ff', s=(1, .3, 1), seg=24)
        box(.05, .03, .14, (s*1.062, -5.50, .92), 'glow#ffa52e', c=True, b=.008)
        for k, m in ((.74, 'glow#c41616'), (.90, 'glow#ffa52e'), (1.06, 'glow#e8e8e8') ):
            if k < 1.0:
                lathe([(0, 0), (.066, 0), (.066, .012), (.05, .024), (0, .028)], (s*1.09, 5.49, .82+(k-.74)*1.05), m, 24, (-90, 0, 0))
        # rabbit-ear mirrors
        tube([(s*1.10, -5.36, 2.86), (s*1.33, -5.62, 2.88), (s*1.42, -5.76, 2.72), (s*1.42, -5.76, 2.52)], .024, 'black', 10)
        sdf([((s*1.42, -5.77, 2.24), None, (.11, .05, .27))], .05, 26, 'black')
        box(.18, .01, .40, (s*1.42, -5.722, 2.24), 'chrome', c=True, b=.004)
        for i in range(6):
            lathe([(0, 0), (.022, 0), (.022, .008), (.014, .016), (0, .018)], (s*1.250, -5.0+i*2.0, 1.17), 'glow#ff9a2a', 14, (0, s*90, 0))
    text('CITY LINE', .24, (-1.252, 0, 1.02), w, (0, 0, -90), .004)
    text('CITY LINE', .24, (1.252, -2, 1.02), w, (0, 0, 90), .004)
    louvres(1.6, .44, 9, (0, 5.50, 1.05), 'black', (0, 0, 180), .03)
    loft([[(x*k, y, z_) for x, z_ in rrect(2.42, .30, .08, 4, y=.50)] for y, k in ((5.30, 1), (5.55, 1), (5.58, .97))], 'black', soft=30)
    box(.52, .012, .12, (0, 5.586, .50), 'paint#e8c53a', c=True, b=.004)
    # roof: AC pod with fan grilles, hatches, ribs
    loft([[(x*k, 1.7+y*k2, z_) for x, y in rrect(1.7, 2.7, .22, 5)] for z_, k, k2 in ((2.92, 1.04, 1.03), (2.97, 1, 1), (3.10, .97, .98), (3.17, .90, .94), (3.18, .8, .9))], w, soft=35)
    for y in (1.0, 2.4):
        pipe(.36, .32, .03, (0, y, 3.175), d, seg=36)
        cyl(.32, .01, (0, y, 3.178), 'black', seg=36)
        for r_ in (.09, .17, .25):
            torus(r_, .009, (0, y, 3.198), 'steel', seg=32, seg2=6)
        for a in (0, 90):
            with at(0, y, 3.198, (0, 0, a)):
                box(.68, .014, .010, (0, 0, 0), 'steel', c=True, b=.002)
    for y in (-3.4, -.9, 4.0):
        loft([[(x*k, y+q*k, z_) for x, q in rrect(.72, .72, .08, 4)] for z_, k in ((2.92, 1.06), (2.955, 1), (2.985, .94), (2.99, .8))], w, soft=35)


@asset('city', 'street-lamp-modern', CITY, 'light road furniture')
def _():
    g = 'paint#2b3035'
    lathe([(0, 0), (.21, 0), (.215, .004), (.215, .022), (.208, .028), (.12, .034), (.108, .05), (.104, .30), (.100, .95), (.094, .985), (.078, 1.01), (.076, 1.03), (0, 1.03)], m=g, seg=40)
    for i in ring(4, .165, 45):
        bolt((0, 0, .028), .017, m='steel')
        cyl(.008, .035, (0, 0, .045), 'steel', seg=10)
    # access door
    with at(0, -.1005, .52):
        box(.095, .014, .36, (0, 0, 0), g, c=True, b=.006)
        for z in (-.145, .145):
            screw((0, -.007, z), .009, (90, 0, 0))
        text('L 0417', .020, (0, -.0085, .045), 'paint#e8e8e4', (0, 0, 0), .001)
        extr([(0, .03), (-.018, -.005), (-.002, -.003), (-.004, -.034), (.016, .006), (.002, .004)], .002, (0, -.0085, -.03), 'paint#f0b41e', 'xz', b=0)
    p = [(0, 0, 1.0), (0, 0, 3.6), (0, 0, 5.1), (0, -.09, 5.62), (0, -.42, 5.98), (0, -.95, 6.12), (0, -1.42, 6.15)]
    tube(p, [.074, .062, .054, .050, .047, .044, .042], g, 28, 8)
    torus(.074, .010, (0, 0, 3.0), g, seg=32, seg2=8)
    lathe([(.060, 0), (.066, .01), (.066, .05), (.060, .06), (.03, .06), (.03, 0), (.060, 0)], (0, -.02, 5.28), 'steel', 32, (9, 0, 0))
    # flat LED head: tapered shell, cooling fins, lens tray, photocell
    with at(0, -1.72, 6.155, (3, 0, 0)):
        R = []
        for y, w, t, z in ((.40, .055, .050, 0), (.33, .075, .060, 0), (.24, .135, .055, .004), (.05, .165, .050, .004), (-.25, .158, .040, .0), (-.36, .135, .030, -.003), (-.40, .10, .016, -.006)):
            R.append([(x, y, z+q) for x, q in rrect(2*w, 2*t*.75, t*.6, 5)])
        loft(R, g, soft=50)
        for i in range(11):
            box(.0065, .30, .030, (-.10+i*.02, .03, .026), g, b=.002)
        box(.255, .50, .016, (0, -.075, -.044), 'steel', c=True, b=.005)
        box(.225, .465, .006, (0, -.075, -.054), 'glow#fff1cf*1.2', c=True, b=.002)
        for i in range(4):
            for j in range(8):
                ball(.0165, (-.081+i*.054, -.268+j*.055, -.057), 'glow#ffffff*1.7', s=(1, 1, .5), seg=12, rows=6)
        lathe([(0, 0), (.036, 0), (.038, .008), (.036, .045), (.024, .058), (0, .062)], (0, .27, .040), 'glass#8a98a0', 24)
        lathe([(0, 0), (.040, 0), (.040, .012), (0, .012)], (0, .27, .036), 'black', 24)
        for s in sides():
            bolt((s*.082, .30, 0), .010, (0, s*90, 0))
    # banner arms
    for z in (3.55, 4.45):
        rod((0, 0, z), (.62, 0, z), .010, 'steel', seg=14)
        ball(.016, (.625, 0, z), 'steel', seg=16)
        lathe([(.060, -.025), (.071, -.025), (.071, .025), (.060, .025), (.060, -.025)], (0, 0, z), 'steel', 28)
    sheet(lambda u, v: (.10+.48*u, .018*math.sin(u*5+v*2)*math.sin(v*math.pi), 3.565+.87*v), 14, 18, 'cloth#1f6f8a', .005)
    for s in sides():
        text('CITY', .13, (.34, s*.024, 4.08), 'cloth#f0ead8', (0, 0, 0 if s < 0 else 180), .003)
        with at(.34, s*.024, 3.83):
            torus(.085, .010, (0, 0, 0), 'cloth#e9b23c', axis='y', seg=28, seg2=6)
            ball(.045, (0, 0, 0), 'cloth#e9b23c', s=(1, .15, 1), seg=20, rows=8)


@asset('city', 'traffic-light-post', CITY, 'signal road furniture')
def _():
    g, y_ = 'paint#2b3035', 'paint#efb01c'
    lathe([(0, 0), (.185, 0), (.19, .005), (.19, .024), (.183, .03), (.10, .038), (.088, .06), (.080, .34), (.066, .38), (.060, .40), (0, .40)], m=g, seg=36)
    for i in ring(4, .148, 45):
        bolt((0, 0, .030), .015)
    lathe([(0, .38), (.0565, .38), (.0555, 3.50), (.060, 3.50), (.060, 3.53), (.045, 3.555), (0, 3.565)], m=g, seg=32)

    def head(x, z, n, lit, r, cols, back=True):
        """Stack of lamp modules, each with a door, lens, reflector ring and hood."""
        h = r*2.9
        with at(x, -.10, z):
            if back:
                pl = rrect(r*4.6, h*n+r*1.6, r*.7, 5, y=h*n/2)
                extr(pl, .012, (0, .030, 0), 'black', 'xz', b=.003)
                tube([(a, .022, b) for a, b in inset(pl, .016)], .0055, 'paint#f2f2ee', 6, 0, True)
            for i in range(n):
                with at(0, 0, h*(i+.5)):
                    loft([[(a*k, y, b*k) for a, b in rrect(r*2.7, h*.985, r*.42, 5)] for y, k in ((.055, .86), (.045, .94), (.0, 1), (-.090, 1), (-.100, .97), (-.104, .92))], 'black', soft=35)
                    torus(r*1.09, r*.085, (0, -.104, 0), 'black', axis='y', seg=36, seg2=8)
                    on = i == lit
                    ball(r, (0, -.098, 0), ('glow' if on else 'gloss')+cols[i]+('*1.3' if on else ''), s=(1, .30, 1), seg=32, rows=20)
                    for a in range(-2, 3):
                        q = r*math.sqrt(1-(a*.36)**2)*.94
                        for e in (0, 1):
                            pts = [((a*.36*r, t*q) if e == 0 else (t*q, a*.36*r)) for t in np.linspace(-1, 1, 9)]
                            tube([(p, -.098-.302*math.sqrt(max(0, r*r-p*p-v*v)), v) for p, v in pts], r*.012, ('glow' if on else 'gloss')+cols[i], 5, 0)
                    A = np.radians(np.linspace(-28, 208, 27))
                    rows = []
                    for y, k in ((-.100, 1.13), (-.22*r/.1, 1.10)):
                        rows.append((y, k))
                    sheet(lambda u, v, r=r: (r*1.14*math.cos(math.radians(-28+236*u)), -.100-(r*1.9*v*(.42+.58*max(0, math.sin(math.radians(-28+236*u)))**.6)), r*1.14*math.sin(math.radians(-28+236*u))+(-.10*r*v)), 28, 4, 'black', .004)
                    for s in sides():
                        cyl(r*.10, h*.2, (s*r*1.40, -.075, -h*.1), 'darksteel', seg=10)
    cols = ('#2fd86a', '#e8a01c', '#ff3626')
    head(0, 2.42, 3, 2, .105, ('#0f4a26', '#6e4708', '#ff3626'))
    # brackets
    for z in (2.52, 3.26):
        lathe([(.056, -.03), (.068, -.03), (.068, .03), (.056, .03), (.056, -.03)], (0, 0, z), 'steel', 28)
        box(.07, .05, .045, (0, -.066, z), 'steel', c=True, b=.006)
    # side pedestrian signal with standing and walking figures
    with at(-.02, 0, 0, (0, 0, -90)):
        for i, (m, z) in enumerate((('glow#38e878*1.4', 1.98), ('gloss#5a1410', 2.20))):
            loft([[(a*k, y, z+b*k) for a, b in rrect(.215, .215, .03, 4)] for y, k in ((-.065, .92), (-.075, 1), (-.165, 1), (-.172, .95))], 'black', soft=35)
            box(.170, .008, .170, (0, -.173, z), 'gloss#0a0d0f', c=True, b=.002)
            f = [[(0, .058, .013)], ]
            ball(.0135, (0, -.178, z+.057), m, s=(1, .25, 1), seg=16, rows=8)
            if i:
                for a, b, r_ in (((0, .036), (0, -.005), .017), ((-.021, .034), (-.023, -.010), .006), ((.021, .034), (.023, -.010), .006), ((-.008, -.005), (-.009, -.066), .0075), ((.008, -.005), (.009, -.066), .0075)):
                    rod((a[0], -.177, z+a[1]), (b[0], -.177, z+b[1]), r_*.8, m, seg=8)
            else:
                for q in (((0, .036), (0, -.006)), ((0, .030), (-.022, .010), (-.030, -.008)), ((0, .030), (.020, .012), (.034, .004)), ((0, -.006), (-.014, -.034), (-.034, -.062)), ((0, -.006), (.018, -.032), (.020, -.066))):
                    tube([(a, -.177, z+b) for a, b in q], .0085 if len(q) > 2 else .013, m, 8, 3)
            sheet(lambda u, v, z=z: (-.100+.2*u, -.172-.10*v, z+.105-.018*v), 4, 2, 'black', .004)
        for z in (1.92, 2.27):
            box(.05, .05, .04, (0, -.058, z), 'steel', c=True, b=.005)
    # push button unit
    with at(0, -.062, 1.05):
        loft([[(a*k, y, b*k) for a, b in rrect(.135, .27, .03, 5)] for y, k in ((.02, .9), (.01, 1), (-.060, 1), (-.072, .94), (-.074, .85))], y_, soft=35)
        box(.095, .006, .085, (0, -.074, .068), 'black', c=True, b=.002)
        text('WAIT', .026, (0, -.0785, .058), 'glow#ff8a2a', (0, 0, 0), .001)
        lathe([(0, 0), (.036, 0), (.038, .006), (.034, .014), (.027, .016), (.026, .010), (0, .010)], (0, -.073, -.045), 'steel', 32, (90, 0, 0))
        lathe([(0, .009), (.0235, .009), (.0235, .020), (.016, .026), (0, .028)], (0, -.073, -.045), 'steel', 28, (90, 0, 0))
        for x in sides():
            for z in (-.112, .112):
                screw((x*.048, -.0735, z), .006, (90, 0, 0))
    lathe([(.056, -.02), (.063, -.02), (.063, .02), (.056, .02), (.056, -.02)], (0, 0, .96), 'steel', 28)
    # camera on top
    with at(0, 0, 3.56, (0, 0, 14)):
        cyl(.015, .09, (0, 0, 0), 'steel', seg=16)
        with at(0, -.02, .12, (12, 0, 0)):
            loft([[(a, y, b) for a, b in rrect(.075, .075, .02, 4)] for y in (.09, -.10)], 'paint#e4e6e8', soft=35)
            pipe(.027, .022, .02, (0, -.10, 0), 'black', axis='y', seg=24)
            ball(.0215, (0, -.098, 0), 'gloss#10202c', s=(1, .5, 1), seg=20)
            sheet(lambda u, v: (.047*math.cos(math.pi*u), .10-.25*v, .047*math.sin(math.pi*u)**.6+.004), 12, 2, 'paint#e4e6e8', .003)


@asset('city', 'fire-hydrant-red', CITY, 'street furniture water')
def _():
    c, w, st = 'enamel~.6#b3241b', 'enamel~.6#dcd8cc', 'iron#6b665f'

    def bolt(p, r=.011, rot=(0, 0, 0)):
        with at(*p, rot=rot):
            cyl(r*1.45, r*.25, (0, 0, 0), st, seg=16)
            cyl(r, r*.85, (0, 0, r*.25), st, seg=6, b=r*.12)
            cyl(r*.55, r*1.5, (0, 0, r*.25), 'rust', seg=12, b=r*.15)
    # base flange, barrel with cast seams, bonnet flange
    lathe([(0, 0), (.168, 0), (.172, .004), (.172, .026), (.166, .032), (.134, .036), (.122, .05), (.117, .075), (.1165, .11), (0, .11)], m=c, seg=36)
    lathe([(0, .10), (.1165, .10), (.1175, .115), (.1215, .122), (.1215, .134), (.1165, .141), (.1125, .16), (.1115, .395), (.1155, .405), (.134, .412), (.137, .416), (.137, .434), (.133, .438), (0, .438)], m=c, seg=36)
    for i in ring(8, .150, 22.5):
        bolt((0, 0, .032), .0115)
    for i in ring(8, .1245, 22.5):
        bolt((0, 0, .468), .0085)
        cyl(.007, .03, (0, 0, .392), st, seg=6)
    lathe([(0, .441), (.133, .441), (.137, .445), (.137, .463), (.133, .467), (.114, .472), (.1115, .50), (.106, .53), (.094, .562), (.074, .592), (.05, .613), (.044, .617), (.046, .624), (.046, .636), (.042, .641), (0, .641)], m=c, seg=36)
    for i in ring(8):
        tube([(.1115*math.cos(0), 0, .478), (.108, 0, .53), (.095, 0, .566), (.075, 0, .597), (.052, 0, .616)], [.006, .0075, .0075, .007, .004], c, 8, 4)
    # operating nut
    lathe([(0, .641), (.036, .641), (.038, .645), (.036, .652), (.026, .656), (0, .656)], m=st, seg=28)
    cyl(.0215, .045, (0, 0, .654), st, seg=5, b=.004)
    # raised cast lettering plate and seam
    for s in sides():
        box(.006, .004, .26, (s*.113, .0, .15), c, (0, 0, 0), b=.0015)
    with at(0, 0, 0):
        extr(soften([(-.05, -.032), (.05, -.032), (.05, .032), (-.05, .032)], .008), .008, (0, .1115, .29), c, 'xz', b=.002)
        text('1927', .032, (0, .1165, .276), w, (0, 0, 180), .003)

    def outlet(r, L, cap, lugs):
        """Nozzle along -Y from the barrel surface, with a lugged cap and its chain."""
        with at(0, 0, 0, (90, 0, 0)):
            lathe([(0, .07), (r*1.42, .07), (r*1.36, .112), (r*1.16, .120), (r*1.12, .128), (r*1.12, L), (r*1.3, L+.002), (r*1.34, L+.006), (r*1.34, L+.016), (r*1.3, L+.02), (0, L+.02)], m=c, seg=32)
            lathe([(0, L+.021), (r*1.22, L+.021), (r*1.26, L+.025), (r*1.26, L+cap*.72), (r*1.18, L+cap*.9), (r*.7, L+cap), (r*.55, L+cap*1.05), (0, L+cap*1.05)], m=w, seg=32)
            for i in ring(lugs, r*1.27, 20):
                box(r*.22, r*.34, cap*.52, (0, 0, L+.026), w, b=.003, taper=(.8, .8))
            cyl(r*.36, cap*.55, (0, 0, L+cap), st, seg=5, b=.003)
            for i in ring(6, r*1.23, 10):
                cyl(.0042, .010, (0, 0, L+.016), st, seg=6)
    for z, rot, r, L, cap, n in ((.30, 0, .056, .165, .05, 4), (.325, 90, .040, .15, .042, 3), (.325, -90, .040, .15, .042, 3)):
        with at(0, 0, z, (0, 0, rot)):
            outlet(r, L, cap, n)
            ball(.009, (.074, -.0835, -.055), st, seg=12)
            chain((r*1.24, -L-.030, -r*.35), (.075, -.09, -.06), .017, .0021, st, sag=.03)


@asset('city', 'park-bench-slatted', CITY+' life-sim', 'seat furniture')
def _():
    m = 'blackiron'
    # scrolled cast ends with feet, arm rest and back upright
    for x in (-.80, 0, .80):
        e = abs(x) > .1
        extr(soften([(-.33, 0), (-.25, 0), (-.235, .03), (-.225, .20), (-.20, .33), (-.13, .385), (.10, .372), (.17, .30), (.235, .10), (.255, .03), (.27, 0), (.35, 0), (.33, .045), (.29, .13), (.245, .27), (.205, .385), (.235, .52), (.30, .72), (.375, .915), (.34, .925), (.25, .74), (.165, .50), (.145, .425), (-.24, .425), (-.275, .40), (-.285, .33), (-.30, .10)], .016), .030, (x, 0, 0), m, 'yz', b=.005)
        for y in (-.29, .31):
            lathe([(0, 0), (.040, 0), (.043, .004), (.043, .012), (.030, .018), (0, .018)], (x, y, 0), m, 24)
            bolt((x, y-.0, .016), .008, washer=False) if 0 else None
        tube([(x, -.21, .23), (x, -.12, .285), (x, .0, .235), (x, .05, .16), (x, .0, .115), (x, -.045, .15), (x, -.02, .19)], .0105, m, 10, 6)
        tube([(x, .20, .22), (x, .13, .28), (x, .06, .27)], .0095, m, 10, 5)
        if e:
            tube([(x, -.255, .42), (x, -.285, .50), (x, -.285, .585), (x, -.245, .635), (x, -.12, .650), (x, .06, .640), (x, .235, .625)], [.014, .013, .013, .017, .021, .019, .012], m, 14, 6)
            q = [(x, -.245+.050*(1-t*.75)*math.sin(t*7.6), .588+.050*(1-t*.75)*math.cos(t*7.6)) for t in np.linspace(0, 1, 20)]
            tube(q, np.linspace(.013, .007, 20), m, 10, 0)
            tube([(x, .19, .60), (x, .10, .60), (x, .05, .53), (x, .10, .485), (x, .14, .52)], .0085, m, 10, 6)
    rod((-.80, -.01, .175), (.80, -.01, .175), .009, m, seg=14)

    def slat(y, z, w, t, a, k):
        with at(0, y, z, (a, 0, 0)):
            L = 1.86+rand(-.004, .004)
            tinted(lambda: loft([[(x, u*q+rand(-.0006, .0006), v*q) for u, v in rrect(w, t, .007, 3)] for x, q in ((-L/2, .86), (-L/2+.006, 1), (-L/4, 1), (0, 1), (L/4, 1), (L/2-.006, 1), (L/2, .86))], 'oak', soft=40, grain='x'), .8, 1.12)
            for x in (-.80, 0, .80):
                lathe([(0, 0), (.0085, 0), (.0095, .002), (.006, .0045), (0, .005)], (x, 0, t/2-.001), 'steel', 14)
    for i, (y, z, a) in enumerate(((-.275, .422, 24), (-.205, .441, 3), (-.128, .441, 0), (-.051, .441, 0), (.026, .441, 0), (.103, .441, 0))):
        slat(y, z, .068, .030, a, i)
    for i in range(5):
        t = i/4
        slat(.172+.150*t+.014*t*t, .515+.355*t, .070, .026, 90-(18+6*t) if 0 else 70-3*t, i+6)
    with at(0, .238, .735, (-20, 0, 0)):
        box(.17, .005, .050, (0, -.021, 0), 'brass', c=True, b=.002)
        text('REST A WHILE', .013, (0, -.0245, -.005), 'black', (0, 0, 0), .0008)
        for s in sides():
            screw((s*.076, -.0235, 0), .0045, (90, 0, 0), 'brass')


@asset('city', 'newspaper-kiosk', CITY+' tycoon', 'shop stall building')
def _():
    g, tr, gd = 'enamel#1f4a38', 'enamel#173729', 'brass'
    lathe([(0, 0), (1.62, 0), (1.64, .02), (1.64, .10), (1.60, .13), (0, .13)], m='concrete', seg=8, rot=(0, 0, 22.5), soft=20) if 0 else None
    box(2.75, 1.98, .06, (0, 0, 0), 'concrete', b=.012)
    box(2.58, 1.80, .09, (0, 0, .05), tr, b=.015)
    # panelled base
    box(2.36, 1.56, .92, (0, 0, .13), g, b=.01)
    for a, w, n, o in ((0, 2.36, 4, .78), (180, 2.36, 4, .78), (90, 1.56, 3, 1.18), (-90, 1.56, 3, 1.18)):
        with at(0, 0, 0, (0, 0, a)):
            for i in range(n):
                x, pw = -w/2+w*(i+.5)/n, w/n-.13
                pl = [(x-pw/2, .28), (x+pw/2, .28), (x+pw/2, .90), (x-pw/2, .90)]
                tube([(p[0], -o-.002, p[1]) for p in pl], .016, g, 8, 0, True)
                box(pw-.11, .022, .50, (x, -o, .59), g, c=True, b=.010)
            box(w+.06, .035, .10, (0, -o-.012, .15), tr, b=.008)
    # corner posts with turned collars
    for x in sides():
        for y in sides():
            with at(x*1.16, y*.76, 0):
                box(.12, .12, 2.42, (0, 0, .13), tr, b=.015)
                for z in (1.02, 2.30):
                    box(.155, .155, .045, (0, 0, z), gd, b=.008)
                box(.034, .034, 1.12, (0, y*.056, 1.12), g, b=.006)
    # back and side walls, interior shelves
    box(2.24, .04, 1.30, (0, .75, 1.05), g, b=.006)
    for x in sides():
        with at(x*1.17, 0, 0):
            box(.035, 1.42, .16, (0, 0, 2.17), g, b=.005)
            box(.035, 1.42, .08, (0, 0, 1.05), g, b=.005)
            box(.010, 1.40, 1.05, (0, 0, 1.12), 'glass#9fb4b4', b=0)
            for y in (-.36, 0, .36):
                box(.032, .032, 1.06, (0, y, 1.12), tr, b=.004)
            box(.030, 1.42, .028, (0, 0, 1.80), tr, b=.004)
    for r in range(3):
        z = 1.20+r*.33
        box(2.16, .30, .024, (0, .58, z), 'walnut', b=.004)
        x = -1.02
        while x < .98:
            w = rand(.105, .15)
            col = pick('#b8433a', '#35639f', '#d8a43a', '#6a4a92', '#3f8f66', '#d8d2c2', '#c96f9a', '#2b2f38')
            with at(x+w/2, .50+.02*rand(-1, 1), z+.024, (-9, 0, 0)):
                box(w, .010, .205, (0, 0, 0), 'paper'+col, b=.001)
                box(w*.86, .002, .040, (0, -.0062, .150), 'paper#f1ecdf', b=0)
                box(w*.6, .002, .075, (rand(-.01, .01), -.0062, .045), 'paper'+pick('#efc98a', '#8fb7c9', '#e7e0cc', '#20242c'), b=0)
            x += w+rand(.006, .016)
    # counter and stacked papers with headlines and photos
    box(2.62, .52, .045, (0, -.94, 1.05), 'walnut', b=.012)
    for i in range(5):
        with at(-1.05+i*.525, -.80, .85):
            extr(soften([(-.0, .20), (-.24, .20), (-.24, .165), (-.05, .02), (0, -.02)], .02), .035, (0, 0, 0), g, 'yz', b=.005)
    for i in range(7):
        n = int(rand(3, 9))
        with at(-1.10+i*.365, -1.0, 1.095):
            for k in range(n):
                with at(rand(-.006, .006), rand(-.006, .006), k*.0125, (0, 0, rand(-2.5, 2.5))):
                    loft([[(-.13, y, z_) for y, z_ in ((-.165, 0), (.165, 0), (.165, .011), (-.150, .0115), (-.167, .0085))], [(.13, y, z_) for y, z_ in ((-.165, 0), (.165, 0), (.165, .011), (-.150, .0115), (-.167, .0085))]], 'paper'+pick('#e9e4d6', '#dfe0da', '#ecdcc8'), soft=30)
                    if k == n-1:
                        text(('DAILY', 'NEWS', 'POST', 'TIMES', 'HERALD', 'SPORT', 'ECHO')[i], .042, (0, .100, .0125), 'black' if i != 5 else 'paper#b02a22', (-90, 0, 0), .0012)
                        box(.105, .10, .001, (-.058, .025, .0118), 'paper'+pick('#5f6f7c', '#8a7360', '#6a7f62'), b=0)
                        for q in range(7):
                            box(.10, .005, .0008, (.060, .070-q*.016, .0118), 'paper#77746c', b=0)
                        for q in range(6):
                            for s in sides():
                                box(.10, .005, .0008, (s*.060, -.048-q*.016, .0118), 'paper#77746c', b=0)
    # front rack of magazines
    for r in range(2):
        z = .24+r*.40
        for zz in (z, z+.13):
            rod((-1.12, -.925 if zz > z else -.90, zz), (1.12, -.925 if zz > z else -.90, zz), .007, gd, seg=10)
        for i in range(7):
            w = .27
            with at(-.99+i*.33, -.865, z, (-6, 0, 0)):
                box(w, .010, .345, (0, 0, 0), 'paper'+pick('#c4473c', '#3f74b0', '#dcb040', '#ece6d8', '#4f9a70', '#7d5ba0', '#e08a5a'), b=.001)
                text(('STAR', 'HOME', 'AUTO', 'STYLE', 'FOOD', 'WILD', 'GAME')[(i*3+r*2) % 7], .055, (0, -.0055, .275), 'paper#fbf8ef' if i % 2 else 'paper#191b20', (0, 0, 0), .0012)
                extr(circ(rand(.055, .08), 20), .0012, (rand(-.03, .03), -.0058, .155), 'paper'+pick('#f0d9b8', '#223040', '#e9efe9', '#c9a06a'), 'xz', b=0)
                for q in range(3):
                    box(rand(.10, .2), .0012, .009, (0, -.0056, .030+q*.018), 'paper#f6f2e6' if i % 2 else 'paper#30343c', b=0)
    # entablature, sign, scalloped striped awning
    box(2.62, 1.82, .09, (0, 0, 2.40), tr, b=.012)
    box(2.50, 1.70, .26, (0, 0, 2.48), g, b=.01)
    box(2.72, 1.92, .055, (0, 0, 2.74), tr, b=.015)
    box(2.80, 2.00, .030, (0, 0, 2.79), gd, b=.010)
    for i in range(30):
        box(.042, .05, .042, (-1.26+i*.0869, -.885, 2.70), tr, b=.004)
    text('NEWS & BOOKS' if 0 else 'NEWSSTAND', .150, (0, -.854, 2.525), 'gold', (0, 0, 0), .012)

    def awn(u, v):
        t = u*18 % 1
        return -1.30+2.6*u, -.90-.62*v, 2.40-.42*v-.05*math.sin(v*math.pi)*.6+.006*abs(math.sin(u*18*math.pi))
    for i in range(18):
        m = 'cloth#a8332a' if i % 2 else 'cloth#efe6d2'
        sheet(lambda u, v, i=i: awn((i+u)/18, v), 3, 8, m, .006)
        sheet(lambda u, v, i=i: (lambda p: (p[0], p[1]-.004, p[2]-(.045+.055*math.sin(u*math.pi)**.6)*v))(awn((i+u)/18, 1)), 8, 2, m, .006)
    for x in sides():
        rod((x*1.29, -.90, 2.12), (x*1.29, -1.50, 1.985), .011, gd, seg=12)
    # octagonal lead roof with ribs, dormer finial and lamps
    A = [i*45+22.5 for i in range(8)]
    pr = [(1.40, 0), (1.36, .03), (1.10, .10), (.82, .24), (.60, .42), (.46, .56), (.42, .60)]
    loft([[(r*math.cos(math.radians(a))*1.0, r*math.sin(math.radians(a))*.72, 2.81+z) for a in A] for r, z in pr], 'copper#5f9583', soft=25)
    for a in A:
        tube([(r*math.cos(math.radians(a)), r*math.sin(math.radians(a))*.72, 2.815+z) for r, z in pr], .017, 'copper#4f8473', 8, 3)
    lathe([(0, 0), (.44, 0), (.46, .02), (.46, .05), (.38, .07), (.36, .19), (.40, .21), (.40, .24), (.30, .30), (.14, .37), (.06, .42), (.04, .48), (.065, .52), (.065, .55), (.03, .59), (.018, .70), (0, .78)], (0, 0, 3.41), 'copper#5f9583', 32) if 0 else lathe([(0, 0), (.42, 0), (.44, .02), (.44, .045), (.30, .08), (.16, .14), (.07, .21), (.045, .27), (.075, .31), (.075, .34), (.03, .39), (.016, .50), (0, .56)], (0, 0, 3.40), gd, 32)
    for x in sides():
        with at(x*1.16, -.98, 2.26):
            tube([(0, .20, .06), (0, .08, .12), (0, 0, .07)], .010, gd, 10)
            lathe([(0, .07), (.03, .065), (.055, .03), (.058, .02), (0, .02)], m=gd, seg=20)
            ball(.050, (0, 0, -.018), 'glow#ffe3a6*1.2', seg=20)


@asset('city', 'bicycle-commuter', CITY+' life-sim', 'bike transport')
def _():
    c, st, k = 'carpaint#1d6b62', 'steel', 'black'
    R = .343
    for y, n in ((-.53, 'front'), (.50, 'rear')):
        with node(f'wheel_{n}', 0, y, R):
            torus(.326, .0175, m='tyre', axis='x', seg=64, seg2=10)
            for s in sides():
                torus(.326, .0014, (s*.0172, 0, 0), 'paint#d9c9a4', axis='x', seg=48, seg2=3)
            lathe([(.300, -.011), (.307, -.0125), (.313, -.012), (.313, .012), (.307, .0125), (.300, .011), (.296, .006), (.296, -.006), (.300, -.011)], m='chrome', seg=64, axis='x')
            lathe([(0, -.050), (.006, -.050), (.006, -.036), (.024, -.033), (.024, -.029), (.012, -.026), (.012, .026), (.024, .029), (.024, .033), (.006, .036), (.006, .050), (0, .050)], m=st, seg=24, axis='x')
            for i in range(32):
                a = math.radians(i*11.25)
                b = a+math.radians(42 if i % 4 < 2 else -42)
                s = 1 if i % 2 else -1
                rod((s*.031, .022*math.cos(b), .022*math.sin(b)), (0, .299*math.cos(a), .299*math.sin(a)), .0010, st, seg=5)
            for a in (40, 220):
                with at(0, .20*math.cos(math.radians(a)), .20*math.sin(math.radians(a)), (a, 0, 0)):
                    box(.010, .055, .022, (0, 0, 0), 'gloss#e8a02a', c=True, b=.003)
            tube([(0, .28, .02), (0, .262, .021)], .0028, 'brass', 8, 0)
    bb, sc, hd0, hd1 = np.array((0, .07, .290)), np.array((0, .222, .800)), np.array((0, -.372, .700)), np.array((0, -.335, .845))
    for a, b, r in ((bb, sc, .0145), (bb, hd0+(0, .005, .015), .0165), (sc-(0, .015, .05), hd1-(0, -.004, .03), .0142), (hd0, hd1, .0185)):
        rod(a, b, r, c, seg=22)
    # lugs, bottom bracket, headset
    cyl(.022, .072, bb, c, axis='x', seg=28)
    for p, q, r in ((sc, bb, .0172), (hd1, hd0, .0215), (hd0, hd1, .0215)):
        d = (q-p)/np.linalg.norm(q-p)
        rod(p-d*.004, p+d*.030, r, c, seg=22)
        rod(p-d*.012, p-d*.004, r*1.08, 'chrome', seg=22)
    for s in sides():
        ax = np.array((s*.056, .50, R))
        tube([bb+(s*.026, .010, 0), (s*.042, .22, .306), (s*.054, .38, .330), ax], [.0095, .009, .0075, .0065], c, 12, 4)
        tube([sc+(s*.014, .004, -.030), (s*.036, .33, .575), ax+(0, -.006, .012)], [.007, .007, .006], c, 12, 4)
        extr(soften([(-.026, -.012), (.020, -.014), (.024, .010), (-.010, .024)], .005), .005, (s*.056, .50, R), 'chrome', 'yz', b=.001)
        lathe([(0, 0), (.0095, 0), (.0095, .005), (.006, .008), (.006, .012), (0, .012)], (s*.058, .50, R), st, 6, (0, s*90, 0))
        # curved fork
        tube([(s*.020, -.380, .672), (s*.046, -.392, .620), (s*.052, -.430, .490), (s*.052, -.490, .375), (s*.052, -.53, R)], [.0135, .0125, .0105, .0080, .0065], c, 12, 6)
        lathe([(0, 0), (.0095, 0), (.0095, .005), (.006, .008), (0, .012)], (s*.053, -.53, R), st, 6, (0, s*90, 0))
    box(.058, .030, .034, (0, -.379, .672), c, c=True, b=.012)
    # stem, swept bar, cork grips, levers, bell
    rod((0, -.333, .855), (0, -.312, .935), .0115, 'chrome', seg=20)
    tube([(0, -.312, .925), (0, -.320, .952), (0, -.358, .962)], [.0125, .0130, .0125], 'chrome', 16)
    cyl(.0165, .040, (0, -.362, .962), 'chrome', axis='x', seg=24)
    for s in sides():
        tube([(0, -.362, .962), (s*.085, -.366, .966), (s*.175, -.345, .992), (s*.245, -.265, 1.004), (s*.275, -.175, .998), (s*.285, -.085, .990)], .0108, 'chrome', 16, 6)
        g = spline([(s*.2735, -.182, .9985), (s*.2805, -.130, .994), (s*.2855, -.075, .989)], 8)
        tube(g, [.0165+.0012*math.sin(i*2.2) for i in range(len(g))], 'leather#7a4a28', 16, 0)
        ball(.0172, g[-1], 'chrome', seg=18)
        box(.020, .034, .020, (s*.262, -.232, .990), st, c=True, b=.005)
        tube([(s*.262, -.245, .980), (s*.286, -.215, .962), (s*.296, -.130, .952), (s*.298, -.075, .957)], [.006, .0055, .0050, .006], 'chrome', 10, 5, flat=1.6)
        tube([(s*.262, -.248, .992), (s*.20, -.44, 1.01), (s*.06, -.47, .93), (s*.012, -.405, .80)] if s < 0 else [(s*.262, -.248, .992), (s*.19, -.45, 1.0), (s*.03, -.44, .90), (.022, -.36, .80), (.018, -.10, .775), (.018, .15, .760)], .0024, k, 8, 8)
    lathe([(0, -.002), (.023, 0), (.0225, .008), (.016, .019), (.004, .023), (0, .023)], (.145, -.352, .998), 'chrome', 24, (0, 10, 0))
    # sprung leather saddle on post
    rod(sc+(0, -.004, -.01), (0, .245, .885), .0112, 'chrome', seg=18)
    cyl(.016, .045, (0, .247, .890), st, axis='x', seg=20)

    def top(u, v):
        y = .115+.275*u
        w = float(np.interp(u, [0, .08, .3, .55, .8, .94, 1], [.010, .020, .027, .045, .078, .074, .052]))
        a = (v-.5)*math.pi*.92
        return w*math.sin(a)*1.06, y, .955+.012*u*u-.010*math.sin(u*math.pi)-(1-math.cos(a))*(.020+.022*u)
    sheet(top, 24, 14, 'leather#8a5228', .0045)
    for i in range(6):
        with at(*top(.965, .16+i*.136)):
            ball(.0042, (0, 0, .003), 'brass', seg=10, rows=6)
    for s in sides():
        tube([(s*.006, .135, .925), (s*.016, .20, .905), (s*.018, .28, .905), (s*.040, .345, .905)], .0032, 'chrome', 8)
        t = np.linspace(0, 1, 60)
        tube(np.c_[s*.046+.014*np.cos(t*28), .350+.014*np.sin(t*28), .905+.034*t], .0028, 'chrome', 6, 0)
    # drivetrain: chainring, cranks, pedals, linked chain, guard
    with at(.040, *bb[1:]):
        extr(gear(40, .086, .0055), .0035, (0, 0, 0), st, 'yz', b=.0005, holes=[circ(.066, 32)])
        for i in ring(5, 0, axis='x'):
            loft([[(x, y, z) for x, y in ((-.0018, -w), (.0018, -w), (.0018, w), (-.0018, w))] for z, w in ((.012, .010), (.040, .006), (.068, .009))], st, soft=25)
    for s, a in ((1, 25), (-1, 205)):
        with at(s*.052, *bb[1:], rot=(a, 0, 0)):
            tube([(0, 0, 0), (s*.004, 0, -.08), (s*.006, 0, -.170)], [.0125, .0085, .0095], 'chrome', 12, 4, flat=1.5)
            cyl(.0125, .016, (0, 0, 0), 'chrome', axis='x', seg=20)
            with at(s*.050, 0, -.170, (-a, 0, 0)):
                cyl(.0055, .098, (0, 0, 0), st, axis='x', seg=14)
                for q in sides():
                    box(.088, .020, .022, (0, q*.030, 0), 'rubber', c=True, b=.004)
                    box(.006, .080, .016, (q*.044, 0, 0), st, c=True, b=.002)
                    box(.030, .004, .010, (0, q*.042, 0), 'gloss#e8a02a', c=True, b=.001)
    extr(gear(18, .036, .0045), .004, (.040, .50, R), st, 'yz', b=.0005)
    a0, a1, r0, r1 = bb[1:], np.array((.50, R)), .083, .034
    d = a1-a0
    th = math.atan2(d[1], d[0])
    e = math.asin((r0-r1)/np.linalg.norm(d))
    P = np.vstack([[a0+r0*np.array((math.cos(t), math.sin(t))) for t in np.linspace(th+math.pi/2-e, th+3*math.pi/2+e, 24)], [a1+r1*np.array((math.cos(t), math.sin(t))) for t in np.linspace(th-math.pi/2+e, th+math.pi/2-e, 12)]])
    P = np.vstack([P, P[:1]])
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = 84
    for i in range(n):
        q = [np.array([np.interp((i+v)/n*l[-1], l, P[:, j]) for j in (0, 1)]) for v in (.08, .92)]
        g = math.degrees(math.atan2(*(q[1]-q[0])[::-1]))
        with at(.040, *((q[0]+q[1])/2), rot=(g, 0, 0)):
            box(.0085 if i % 2 else .0060, l[-1]/n*1.12, .0078 if i % 2 else .0066, (0, 0, 0), 'darksteel' if i % 2 else st, c=True, b=0)
    # full mudguards with stays, front and rear lights, rack
    for y, a, b in ((-.53, 28, 172), (.50, -6, 158)):
        s_ = -1 if y < 0 else 1

        def guard(u, v, y=y, a=a, b=b, s_=s_):
            t = math.radians(a+(b-a)*u)
            q = (v-.5)*2
            r = .366-.010*q*q
            return .026*q, y-s_*r*math.cos(t) if 0 else y+r*math.cos(t)*(1 if s_ > 0 else -1)*-1*-1, R+r*math.sin(t)
        sheet(guard, 34, 6, c, .0016)
        t = math.radians(14 if y > 0 else 28)
        for s in sides():
            rod((s*.056, y, R), (s*.024, y+.362*math.cos(t)*(1 if y > 0 else -1), R+.362*math.sin(t)), .0024, st, seg=8)
    with at(0, -.418, .800):
        lathe([(0, .055), (.016, .050), (.030, .030), (.036, .006), (.038, 0), (.036, -.003), (0, -.003)], m='chrome', seg=30, rot=(90, 0, 0)) if 0 else lathe([(0, .050), (.018, .045), (.032, .024), (.037, -.004), (.037, -.012), (.033, -.012), (0, -.010)], m='chrome', seg=30, axis='y')
        ball(.033, (0, -.010, 0), 'glow#fff2cf', s=(1, .3, 1), seg=24)
        tube([(0, .02, -.030), (0, .045, -.040)], .006, st, 8, 0)
    for s in sides():
        tube([(s*.030, .27, .735), (s*.062, .34, .742), (s*.066, .52, .742), (s*.050, .68, .742), (0, .70, .742)], .0052, k, 10, 6)
        rod((s*.064, .54, .740), (s*.057, .50, R+.014), .0045, k, seg=10)
        rod((s*.058, .64, .740), (s*.057, .50, R+.014), .0040, k, seg=10)
    for y in (.36, .46, .56, .66):
        rod((-.062, y, .742), (.062, y, .742), .0045, k, seg=10)
    rod((0, .33, .742), (0, .70, .742), .0045, k, seg=10)
    box(.060, .016, .030, (0, .712, .728), 'glow#d8201c', c=True, b=.006)
    # wicker basket up front
    def bas(u, v):
        t = u*TAU
        q = rrect(.30+.05*v, .21+.04*v, .05, 6)
        return None
    for j in range(9):
        v = j/8
        q = rrect(.27+.06*v, .19+.05*v, .05, 5, x=0, y=-.545)
        tube([(x, y, .800+.17*v+.0022*math.sin(i*math.pi+j*math.pi)) for i, (x, y) in enumerate(q)], .0052 if j < 8 else .0085, 'rope#a87a48', 6, 0, True)
    q0, q1 = rrect(.27, .19, .05, 5, x=0, y=-.545), rrect(.33, .24, .05, 5, x=0, y=-.545)
    for a, b in zip(q0, q1):
        rod((*a, .798), (*b, .970), .0040, 'rope#8a6238', seg=6)
    box(.25, .17, .008, (0, -.545, .796), 'rope#a87a48', b=.003)
    for s in sides():
        tube([(s*.10, -.43, .955), (s*.10, -.385, .985), (s*.10, -.352, .975)], .006, 'leather#7a4a28', 8, 4, flat=2)
    tube([(0, -.545, .796), (0, -.46, .77), (0, -.395, .73)], .0055, k, 8, 4)
    # kickstand
    tube([(-.034, .13, .285), (-.075, .185, .13), (-.115, .215, .008)], .0068, 'chrome', 10, 3)


@asset('city', 'office-tower-glass', TOWN+' tycoon', 'building skyscraper')
def _():
    g, mu, wh = 'gloss#1d4257', 'paint#c6ccd1', 'paint#dfe3e5'
    box(27, 27, .30, (0, 0, 0), 'concrete', b=.05)
    box(25.4, 25.4, .16, (0, 0, .28), 'granite', b=.03)

    def floor(poly, z, h, k, lit=.12, step=1.55):
        """One storey: glass panes set back between a slab edge and slim mullions, a few of them lit."""
        P = np.asarray(poly)
        extr(P, .42, (0, 0, z+h-.42), wh, 'xy', b=.05)
        extr(inset(P, .18), .16, (0, 0, z+h-.58), 'black', 'xy', b=0)
        q = inset(P, .22)
        for a, b in zip(q, np.roll(q, -1, 0)):
            L = float(np.linalg.norm(b-a))
            n = max(1, round(L/step))
            d = (b-a)/L
            r = math.degrees(math.atan2(d[1], d[0]))
            for i in range(n):
                c = a+(b-a)*(i+.5)/n
                on = rand() < lit
                with at(c[0], c[1], z, (0, 0, r)):
                    m = 'glow'+pick('#ffdf9e*.8', '#ffd28a*.65', '#fff0cf*.7') if on else g
                    tinted(lambda: box(L/n-.05, .10, h-.58, (0, .05, 0), m, b=0), 1 if on else .7, 1 if on else 1.25)
                    if n > 1:
                        box(.075, .24, h-.42, (-L/n/2, -.06, 0), mu, b=0)
                    if (i+k) % 5 == 0:
                        box(L/n-.12, .02, rand(.3, 1.5), (0, -.012, 0), 'paint#d8d3c6', b=0) if (i+k) % 3 == 0 else None
    W0 = np.array([(-10.4, -10.4), (10.4, -10.4), (10.4, 10.4), (-10.4, 10.4)])
    # double-height lobby
    box(18.6, 18.6, 5.6, (0, 0, .44), 'glow#5a4a34*.5' if 0 else g, b=0)
    for i in ring(4):
        for k in range(6):
            with at(9.95, -8.6+k*3.44, .44):
                loft([[(x*q, y*q, z) for x, y in rrect(.72, .72, .12, 3)] for z, q in ((0, 1.25), (.18, 1.25), (.25, 1), (5.0, 1), (5.5, 1.35), (5.6, 1.35))], 'stone#b9b6b0', soft=35)
        for k in range(13):
            box(.10, .10, 5.6, (9.33, -9+k*1.5, .44), mu, b=.01)
        for z in (2.9, 4.4):
            box(.08, 18.6, .10, (9.33, 0, z), mu, b=.01)
    extr(W0, .62, (0, 0, 6.0), wh, 'xy', b=.08)
    extr(W0*1.03, .16, (0, 0, 6.62), mu, 'xy', b=.04)
    z = 6.78
    def cham(w, c):
        return np.array([(-w+c, -w), (w-c, -w), (w, -w+c), (w, w-c), (w-c, w), (-w+c, w), (-w, w-c), (-w, -w+c)])
    k = 0
    for w, c, n in ((9.4, 1.7, 9), (8.2, 2.0, 7), (6.7, 2.3, 4)):
        for f in range(n):
            floor(cham(w, c), z, 3.6, k, .13, 2.05)
            z += 3.6
            k += 1
        extr(cham(w+.05, c), .75, (0, 0, z), wh, 'xy', b=.06)
        extr(inset(cham(w+.05, c), .32), .06, (0, 0, z+.715), 'stone#8f8c88', 'xy', b=0)
        z += .74
        if n > 4:   # roof terrace: rail and planters
            wt = {9: 8.2, 7: 6.7}[n]
            r = inset(cham(w, c), .30)
            tube([(x, y, z+.55) for x, y in r], .05, 'steel', 8, 0, True)
            for i in range(8):
                a, b = r[i], r[(i+1) % 8]
                m = max(1, int(np.linalg.norm(b-a)/2))
                for j in range(m):
                    p = a+(b-a)*j/m
                    rod((*p, z-.05), (*p, z+.55), .035, 'steel', seg=6)
    # crown fins, plant room, chillers, mast, window-cleaning cradle
    for i in range(8):
        P = cham(6.2, 2.1)
        a, b = P[i], P[(i+1) % 8]
        m = 6 if i % 2 == 0 else 3
        for j in range(m):
            p = a+(b-a)*(j+.5)/m
            with at(*p, z, (0, 0, math.degrees(math.atan2(p[1], p[0])))):
                box(.55, .14, 4.2, (0, 0, 0), wh, b=.03)
        p, q = (a, b)
        beam((*a, z+4.1), (*b, z+4.1), .5, .22, wh)
    box(6.2, 5.2, 3.0, (-.8, .6, z-.05), mu, b=.06)
    louvres(4.8, 2.0, 12, (-.8, -2.02, z+1.5), 'gunmetal', d=.12)
    for i in range(3):
        with at(3.9, -2.6+i*2.5, z):
            box(1.7, 2.0, 1.3, (0, 0, 0), 'enamel#b9bfc2', b=.05)
            pipe(.62, .52, .22, (0, 0, 1.3), 'gunmetal', 24)
            cyl(.52, .05, (0, 0, 1.3), 'black', seg=24)
            for a in (0, 60, 120):
                box(1.1, .07, .04, (0, 0, 1.42), 'steel', (0, 0, a), b=0)
    for r_, h, o in ((.22, 4, 0), (.13, 4, 4), (.06, 4, 8)):
        cyl(r_, h, (-.8, .6, z+2.9+o), 'steel', seg=16)
    for h in (5, 8, 11):
        torus(.32, .05, (-.8, .6, z+h), 'enamel#c8372d', seg=20, seg2=6)
    ball(.20, (-.8, .6, z+14.95), 'glow#ff3b30*1.5', seg=14, rows=8)
    # entrance canopy, revolving door, steps, trees in planters
    extr(soften([(-4.2, 0), (4.2, 0), (3.6, -3.4), (-3.6, -3.4)], .3), .26, (0, -9.2, 4.0), wh, 'xy', b=.06)
    extr(soften([(-3.9, 0), (3.9, 0), (3.3, -3.1), (-3.3, -3.1)], .3), .04, (0, -9.25, 3.95), 'glow#ffe9c0', 'xy', b=0)
    for x in (-2.6, 0, 2.6):
        rod((x, -12.2, 4.25), (x, -10.3, 5.9), .05, 'steel', seg=8)
    with at(0, -9.6, .44):
        pipe(1.35, 1.30, 3.1, (0, 0, 0), 'glass#9fc0cc', 40, b=0)
        cyl(1.45, .30, (0, 0, 3.05), mu, seg=40)
        for a in (20, 110):
            box(2.5, .06, 3.0, (0, 0, 0), 'steel', (0, 0, a), b=0) if 0 else None
        for i in ring(4, 0, 20):
            box(1.25, .05, 2.95, (.63, 0, .02), 'glass#9fc0cc', b=0)
            box(.07, .07, 3.0, (1.25, 0, .02), 'steel', b=.01)
    for s in sides():
        box(2.6, .1, 2.7, (s*3.1, -9.32, .44), 'glow#ffdca0*.7', b=0)
        for q in (-1.3, 0, 1.3):
            box(.09, .16, 2.8, (s*3.1+q, -9.34, .44), 'steel', b=.01)
    text('MERIDIAN', .95, (0, -10.50, 5.0+.92), 'steel' if 0 else 'gunmetal', (0, 0, 0), .12) if 0 else text('MERIDIAN', .85, (0, -12.66, 4.24), 'glow#fff4dc', (0, 0, 0), .10)
    for x in (-10.6, 10.6):
        for y in (-11.2, -3.6, 3.6, 11.2):
            with at(x, y, .42):
                box(1.7, 1.7, .55, (0, 0, 0), 'stone#8f8c88', b=.05)
                box(1.45, 1.45, .06, (0, 0, .52), 'soil', b=0)
                rod((0, 0, .5), (.05, 0, 2.0), .08, 'wood#4a3626', seg=8)
                foliage([((0, 0, 2.6), 0), ((.35, .2, 2.9), 0), ((-.3, -.2, 2.95), 0)], .85, 40, .30, .18, tint=('#35662a', '#8db552'))


# ---- nature
@asset('nature', 'oak-tree-broad', WILD+' farming-sim', 'tree foliage')
def _():
    # flared, twisting trunk with root buttresses and long limbs
    rows = []
    for z in np.r_[-.02, .05, .15, .3, .5, .8, 1.2, 1.6, 2.0]:
        a = np.arange(40)*TAU/40
        fl = math.exp(-max(z, 0)*3.2)
        r = .27+.34*fl*(.45+.55*np.abs(np.cos(a*2.5+.6))**1.6)+.018*np.sin(a*7+z*2.5)+.012*np.sin(a*13-z*4)-.025*z
        rows.append(np.c_[r*np.cos(a+z*.18)+.05*math.sin(z*1.3), r*np.sin(a+z*.18), np.full(40, z)])
    loft(rows, 'bark', soft=70)
    T = []
    with at(.03, 0, 1.75):
        for i, (yaw, el, L) in enumerate(((10, 22, 2.5), (82, 34, 2.2), (150, 18, 2.6), (222, 30, 2.3), (292, 22, 2.5), (40, 66, 2.5), (200, 72, 2.4))):
            y, e = math.radians(yaw), math.radians(el)
            d = np.array([math.cos(y)*math.cos(e), math.sin(y)*math.cos(e), math.sin(e)])
            k = np.array([-d[1], d[0], 0])*rand(-.25, .25)
            p = [np.zeros(3)-[0, 0, .15], d*L*.3+k*.3+[0, 0, .1], d*L*.62-k*.4+[0, 0, .15], d*L+[0, 0, .45]]
            tube(p, [.16, .125, .085, .04], 'bark', 14, 5)
            for j, t in enumerate((.45, .68, .86)):
                q = spline(p, 8)
                b = q[int(t*(len(q)-1))]
                v = d*.6+np.array([-d[1], d[0], 0])*(1 if (i+j) % 2 else -1)*.8+[0, 0, .55]
                v = v/np.linalg.norm(v)*rand(.7, 1.05)
                tube([b, b+v*.5+[0, 0, .06], b+v], [.055, .036, .015], 'bark', 8, 3)
                T.append((b+v, 0))
            T.append((p[-1], 0))
        T += [((0, 0, 2.6), 0), ((.5, -.5, 2.4), 0), ((-.6, .3, 2.35), 0)]
        foliage(T, .92, 110, .125, .08, flat=.72, tint=('#38692a', '#93bd55'))
    for a in range(0, 360, 60):
        tuft(7, .22, .02, .12, at_=(.62*math.cos(a), .62*math.sin(a), 0))


@asset('nature', 'pine-tree-tall', WILD+' battle-royale', 'tree conifer evergreen')
def _():
    tube([(0, 0, -.02), (.0, 0, .35), (.05, 0, 4), (0, .03, 9.3)], [.34, .24, .15, .02], 'bark#6f5442', 18, 6)
    for i in ring(6, .20):
        tube([(.02, 0, .30), (.14, 0, .06), (.30, 0, -.02)], [.08, .07, .02], 'bark#6f5442', 8, 4)
    lo, hi = lin('#2c5138'), lin('#7aa566')
    C, U, N, L, K = [], [], [], [], []
    for i in range(96):
        f = i/95
        R = 2.15*(1-f)**.82+.16
        z, a = 1.35+7.75*f**.95, math.radians(i*137.5+rand(-12, 12))
        d = np.array([math.cos(a), math.sin(a), 0])
        s = np.array([-d[1], d[0], 0])
        dr = .34*(1-f)+.02

        def q(t, R=R, d=d, z=z, dr=dr):
            return d*R*t+np.array([0, 0, z-dr*R*t+.42*R*dr*t*t*2-.05*R*t])
        rod(q(0), q(.8), .035*(1-f)+.008, 'bark#5b4436', r2=.006, seg=6)
        m = max(2, round(R*2.6))
        for j in range(m):
            t = (j+.35)/m
            for e in ((-1, 1) if j < m-1 else (-1, 0, 1)):
                l = (.95-.30*t)*min(1, R*.62+.12)
                C.append(q(t*.86))
                U.append(d*(.75+.5*t)+s*e*.85+[0, 0, -dr*.8+.14])
                N.append([d[0]*.12, d[1]*.12, 1])
                L.append(l*rand(.85, 1.15))
                K.append((lo+(hi-lo)*min(1, .10+.75*t+rand(-.12, .12)))*(.55+.45*t))
    C, L = np.array(C), np.array(L)
    out = C-np.c_[np.zeros((len(C), 2)), C[:, 2]-.5]
    from shapes import cards
    cards(C, U, N, L, L*.92, 'needles#ffffff', np.clip(np.array(K), 0, 1), .22, smooth=out/np.linalg.norm(out, axis=1)[:, None]*.8+[0, 0, .6])
    cards([(0, .02, 8.9)]*3, [(0, 0, 1)]*3, [(1, 0, 0), (-.5, .87, 0), (-.5, -.87, 0)], .75, .42, 'needles#ffffff', np.tile(hi*.85, (3, 1)), .02)
    for x, y in ((.4, .25), (-.35, .3), (.1, -.5)):
        tuft(10, .25, .02, .12, at_=(x, y, 0))


@asset('nature', 'palm-tree-coastal', WILD+' 3d-platformer', 'tree tropical beach')
def _():
    P = [(0, 0, -.03), (.10, 0, .5), (.40, 0, 1.7), (.80, 0, 3.3), (1.0, 0, 5.0)]
    q = spline(P, 11)
    n = len(q)
    rad = np.interp(np.arange(n)/(n-1), [0, .05, .12, .3, .8, 1], [.33, .25, .19, .155, .135, .15])
    # ringed trunk with split leaf-scar collars
    R = []
    d = np.gradient(q, axis=0)
    a = np.arange(30)*TAU/30
    for j in range((n-1)*2):
        t = j/2
        c = np.array([np.interp(t, np.arange(n), q[:, k]) for k in range(3)])
        e = d[int(t)]/np.linalg.norm(d[int(t)])
        u = np.cross(e, (0, 1, 0))
        u /= np.linalg.norm(u)
        v = np.cross(e, u)
        r = np.interp(t, np.arange(n), rad)*(1.075 if j % 2 else .955)*(1+.03*np.sin(a*5+j*2.1)+.02*np.sin(a*9-j))
        R.append(c+np.outer(r*np.cos(a), u)+np.outer(r*np.sin(a), v)+np.outer(.015*np.sin(a*4+j), e))
    loft(R, 'bark#a48d6c', soft=30)
    for i in ring(11, .20):
        tube([(-.02, 0, .10), (.05, 0, .03), (rand(.10, .20), 0, -.01)], [.022, .018, .006], 'bark#7d684e', 6, 3)
    with at(1.0, 0, 5.0, (0, 6, 0)):
        lathe([(.12, -.28), (.17, -.10), (.19, .10), (.12, .30), (.03, .45), (0, .46)], m='bark#8c7a4c', seg=20)
        for i in ring(9, .13, 11):
            tube([(0, 0, -.25), (.07, 0, .05), (.17, 0, .22)], [.05, .042, .02], 'bark#8f7f55', 8, 3, flat=1.8)
        for i in range(23):
            e = math.radians(74-i*5.4)
            L = 2.75*(.72+.28*min(1, i/7))*rand(.93, 1.06)
            dead = i > 20
            with at(0, 0, .12-.012*i, (0, 0, i*137.5+rand(-6, 6))):
                T = np.linspace(0, 1, 13)
                p = [(L*t*math.cos(e*(.55 if e > 0 else .8)), .10*L*t*t*math.sin(i*1.7), L*(t*math.sin(e)*.95-(.78+.12*math.cos(e))*t**2.1)) for t in T]
                plume(p, .66, 44, tint=('#8a7a45', '#b9a468') if dead else ('#3b6f2f', '#9fbb55'), w=.052, sweep=.62, droop=.34, r=(.036, .005), stem='leaf#a9a45c' if not dead else 'bark#9a875c', ends=.30)
        for i in ring(7, .19):
            r = .115*rand(.9, 1.1)
            with at(0, 0, -.20-.06*(i % 2), (rand(-20, 20), 24, 0)):
                sdf([((0, 0, 0), None, (r, r, r*1.18)), ((r*.35, 0, -.02), None, (r*.75, r*.8, r)), ((-r*.3, r*.3, -.02), None, (r*.75, r*.75, r))], .04, 20, 'wood#7a5a34' if i % 3 else 'leaf#7f9a45')
            tube([(0, 0, -.08), (-.03, 0, .04), (-.11, 0, .12)], .012, 'bark#8f7f55', 6)
    for x, y in ((.32, .2), (-.3, .1), (.05, -.36)):
        tuft(16, .32, .016, .12, at_=(x, y, 0), tint=('#6a7c3a', '#c2bf74'))


@asset('nature', 'mossy-boulder', WILD, 'rock stone')
def _():
    def big(sx, sy, sz, p, seed, sub, amp=.055):
        """Faceted rock with bedding cracks and weathered pits."""
        k = len(S.parts)
        rock(sx, sy, sz, p, 'stone', seed=seed, sub=sub, cuts=24, soft=48)
        r = S.parts[k]
        q = (r.V-r.V.mean(0))/max(sx, sy)
        n = waves(q, 5, seed)*.5+waves(q, 11, seed+1)*.3+waves(q, 25, seed+2)*.18
        c = np.abs(waves(q*[1, 1, 1.5], 3.2, seed+3))
        o = q/np.maximum(np.linalg.norm(q, axis=1), 1e-9)[:, None]
        r.V = r.V+o*(amp*max(sx, sy)*(n-.75*np.exp(-(c/.055)**2)))[:, None]
        r.local = r.V.copy()
        g = np.clip(.98+.16*n-.42*np.exp(-(c/.06)**2), .45, 1.15)
        r.tint = np.c_[g, g*.985, g*.955]
        if '#' not in r.mat:
            r.mat = 'stone'
    big(1.95, 1.55, 1.25, (0, 0, -.05), 5, 5)
    big(.78, .66, .50, (1.08, -.42, -.03), 8, 4)
    big(.44, .54, .32, (-.98, -.66, -.02), 11, 4)
    for i, (x, y, r) in enumerate(((1.42, .28, .10), (-.62, -.98, .08), (.52, -1.0, .11), (1.62, -.62, .07), (-1.22, .12, .10))):
        rock(r*2, r*1.7, r*1.3, (x, y, -.01), 'stone', (0, 0, i*50), sub=2)
    for x, y, z, r, s in ((-.18, .12, 1.12, .62, (1, .85, .3)), (.52, .22, .95, .34, (1.1, .8, .3)), (-.70, -.10, .75, .30, (.8, 1.2, .3)), (1.05, -.38, .45, .27, (1, .8, .3)), (-.96, -.62, .28, .17, (1, .8, .3))):
        moss(r, (x, y, z), s)
    # ferns in the shelter of the rock, grasses and small mushrooms
    for fx, fy, k, n in ((-.98, .40, 1.0, 9), (.55, -.92, .85, 8), (1.55, .05, .6, 6)):
        with at(fx, fy, 0, s=k):
            for i in ring(n, .01, rand(0, 40)):
                e = rand(.5, 1.0)
                plume([(.46*t*e+.02, 0, .52*(t-.62*t*t)*(1.5-e*.5)) for t in np.linspace(0, 1, 9)], .15, 17, tint=('#3a6a2c', '#8fb74c'), w=.013, sweep=.4, droop=.12, r=(.005, .0012), stem='leaf#6f8a3e', ends=.32)
    for x, y in ((-1.08, -.25), (.30, -.95), (1.30, .22), (.75, -.78), (-.35, -.96)):
        tuft(26, .30, .013, .10, at_=(x, y, 0))
    for x, y, h in ((-.52, -.93, .085), (-.46, -.90, .06), (-.57, -.88, .05)):
        with at(x, y, 0, (rand(-8, 8), 0, 0)):
            lathe([(0, 0), (.011, 0), (.008, h*.5), (.007, h), (0, h)], m='food#e8dcc2', seg=12)
            lathe([(.006, h*.9), (.030, h*.88), (.032, h*.93), (.024, h*1.12), (.010, h*1.25), (0, h*1.27)], m='food#b87a42', seg=20)


@asset('nature', 'red-toadstool-cluster', WILD+' 3d-platformer', 'mushroom fungus fairy')
def _():
    # leaf litter, moss bed and grass
    lathe([(0, 0), (.30, 0), (.29, .006), (.20, .014), (0, .018)], m='soil#4a3626', seg=40)
    moss(.16, (.06, .02, .02), (1.2, 1, .25))
    moss(.10, (-.17, -.02, .015), (1.0, .8, .25))
    c = 'food#efe6cf'
    for j, (x, y, h, r, le, yw) in enumerate(((0, 0, .27, .135, 4, 0), (.165, -.06, .165, .085, -13, 20), (-.135, -.085, .125, .066, 14, 40), (.055, -.17, .070, .036, 6, 0), (-.03, .15, .10, .050, -9, 90))):
        with at(x, y, 0, (0, le, yw)):
            # swollen, scaly foot, silky stem
            a = np.arange(36)*TAU/36
            rows = []
            for t in np.linspace(0, 1, 15):
                b = r*(.185+.22*math.exp(-t*7)+.02*(1-t))*(1+.035*math.sin(t*46)*(t < .32))
                rows.append(np.c_[b*(1+.025*np.sin(a*9+t*3))*np.cos(a)+.05*r*math.sin(t*3), b*(1+.025*np.sin(a*9+t*3))*np.sin(a), np.full(36, h*.95*t)])
            loft(rows, c, soft=70)
            # pleated, ragged skirt
            sheet(lambda u, v: ((r*.20+r*.27*v**.8)*math.cos(u*TAU), (r*.20+r*.27*v**.8)*math.sin(u*TAU), h*.74-r*(.30*v**1.6+.030*v*math.sin(u*TAU*(17 if r > .1 else 11))+.03*v*math.sin(u*TAU*3+j))), 51 if r > .1 else 34, 3, c, r*.012)
            # cap: domed top with rolled rim, slightly uneven
            prof = spline([(r*1.0, h*.90), (r*1.015, h*.90+r*.05), (r*.97, h*.90+r*.20), (r*.80, h*.90+r*.44), (r*.50, h*.90+r*.64), (r*.20, h*.90+r*.715), (0.001, h*.90+r*.725)], 5)
            q = np.vstack([[(r*.955, h*.90+r*.030), (r*.975, h*.90-r*.012)], prof])
            a = np.arange(44)*TAU/44
            wob = 1+.018*np.sin(a*3+j)+.010*np.sin(a*7)
            loft([np.c_[p*wob*np.cos(a), p*wob*np.sin(a), z+r*.012*np.sin(a*4+j)*min(1, p/r)] for p, z in q], 'gloss#b81d14', soft=70)
            # gills as thin blades, long and short
            n = 48 if r > .1 else 28
            for i in ring(n):
                l = 1 if i % 2 == 0 else .55
                r1 = r*(.95-.74*l)
                extr([(r1, h*.90+r*.03), (r*.945, h*.90+r*.02), (r*.93, h*.90-r*.012), (r*.72, h*.90-r*.055*l-r*.02), (r1+r*.03, h*.90-r*.03)], r*.010, (0, 0, 0), 'food#f3ecd9', 'xz', b=0)
            lathe([(0, h*.90+r*.018), (r*.94, h*.90+r*.010), (0, h*.90+r*.06)], m='food#d8c9a8', seg=40)
            # raised warts, bigger toward the crown, irregular
            for i in range(34 if r > .06 else 16):
                an, t = i*2.39996, math.sqrt((i+.5)/(35 if r > .06 else 17))*.97
                rr = r*t
                z = np.interp(rr, prof[::-1, 0], prof[::-1, 1])
                k = r*rand(.045, .10)*(1.15-.55*t)
                blob(k, (rr*math.cos(an), rr*math.sin(an), z), 'food#f6efdc', (1, rand(.75, 1.1), .42), (0, 78*t**2.6, math.degrees(an)), n=.20, freq=2.4, sub=1, soft=80)
    for i in range(16):
        an, d = i*2.4, rand(.14, .27)
        leaf(rand(.05, .075), rand(.028, .038), (d*math.cos(an), d*math.sin(an), .022), 'leaf'+pick('#9a5a2a', '#b5813a', '#7a4a26', '#c49a48'), (rand(-15, 15), rand(-14, 4), rand(0, 360)), droop=.25, n=6, t=.0008)
    for x, y in ((.24, .08), (-.24, .05), (.10, .22), (-.20, -.16), (.22, -.17)):
        tuft(18, .13, .0055, .035, at_=(x, y, .008))


@asset('nature', 'fallen-log-hollow', WILD, 'wood forest dead tree')
def _():
    # weathered trunk: outer bark shell, pale end grain ring, rotten hollow
    a = np.arange(52)*TAU/52
    def ringat(x, r, seed, rag=0):
        rr = r*(1+.05*np.sin(a*3+x*1.3)+.035*np.sin(a*7-x*2.2+seed)+.02*np.sin(a*13+x*5))
        return np.c_[np.full(52, x)+rag*(np.sin(a*5+seed)*.6+np.sin(a*11+seed)*.4), rr*np.cos(a), .335+.93*rr*np.sin(a)]
    xs = np.linspace(-1.25, 1.25, 23)
    out = [ringat(x, .315+.035*math.cos(x*2.2)+(.05*max(0, x-.9)), 0, .035 if i in (0, 22) else 0) for i, x in enumerate(xs)]
    inn = [ringat(x, .215+.02*math.sin(x*3), 2, .02 if i in (0, 22) else 0) for i, x in enumerate(xs[::-1])]
    loft(out, 'bark', soft=65, caps=False)
    loft(inn, 'wood#54402c', soft=65, caps=False)
    for o, i in ((out[0], inn[-1]), (out[-1], inn[0])):
        s = 1 if o is out[-1] else -1
        m1 = o*.72+i*.28+[s*.012, 0, 0]
        R = [o, o*.93+i*.07+[s*.006, 0, 0], m1, o*.35+i*.65+[-s*.02, 0, 0], i]
        loft(R if s < 0 else R, 'wood#b48a58', soft=40, caps=False)
        for k in (.2, .38, .56, .74):
            tube((o*(1-k)+i*k+[s*.006, 0, 0])[::2], .0035, 'wood#7d5a38', 5, 0, True)
    # snapped branches with splintered ends
    for x, an, l, r in ((-.45, 38, .42, .075), (.55, -38, .30, .06), (.05, 78, .20, .05)):
        with at(x, 0, .335, (an, 14, 0)):
            tube([(0, 0, .22), (.01, 0, .30+l*.4), (.06, 0, .30+l)], [r*1.5, r*1.02, r*.8], 'bark', 14, 5)
            with at(.06, 0, 0):
                for i in ring(9, r*.42):
                    rod((0, 0, .27+l), (rand(-.01, .01), 0, .31+l+rand(.0, .05)), r*.20, 'wood#b48a58', r2=.002, seg=5)
    # bracket fungus in tiers, following the bark
    for x, z, k in ((-.72, .40, 1.0), (-.62, .30, 1.25), (-.50, .42, .85), (-.44, .27, .9), (.22, .36, 1.1), (.34, .25, .8), (.80, .38, .75)):
        y = -math.sqrt(max(.01, .315**2-((z-.335)/.93)**2))
        with at(x, y+.03, z, (0, 0, rand(-8, 8))):
            for u, m, th in ((1, 'food#b06a32', 0), (.80, 'food#cf9550', .006), (.58, 'food#e3c288', .012)):
                R = []
                for f, zz in ((.0, 0), (.8, -.006), (1, .004), (.97, .012), (.6, .022), (0, .028)):
                    t = np.linspace(math.pi, TAU, 21)
                    w = 1+.05*np.sin(t*9)
                    R.append(np.vstack([np.c_[f*u*k*.085*w*np.cos(t), f*u*k*.075*w*np.sin(t), np.full(21, zz+th-.012*np.sin(-t)*0)], [(f*u*k*.06, .02, zz+th), (-f*u*k*.06, .02, zz+th)]]))
                loft([r+[0, 0, 0] for r in R[1:]], m, soft=50)
    moss(.46, (.28, .02, .66), (1.5, .62, .3))
    moss(.30, (-.88, .03, .66), (1.1, .8, .3))
    moss(.16, (1.08, -.05, .66), (.9, 1, .3))
    # ferns, grass, fallen leaves
    for x, y, k in ((-1.02, -.42, .8), (.92, -.46, 1.0), (.1, .48, .9)):
        with at(x, y, 0, s=k):
            for i in ring(9, .01, rand(0, 40)):
                e = rand(.5, 1.0)
                plume([(.38*t*e+.02, 0, .46*(t-.6*t*t)*(1.5-e*.5)) for t in np.linspace(0, 1, 9)], .13, 16, tint=('#3a6a2c', '#8fb74c'), w=.012, sweep=.4, droop=.12, r=(.0045, .001), stem='leaf#6f8a3e', ends=.32)
    for x, y in ((-.7, -.38), (-.15, -.36), (.45, -.37), (1.25, -.2), (-1.3, .2)):
        tuft(22, .24, .011, .09, at_=(x, y, 0))
    for i in range(12):
        leaf(.09, .05, (rand(-1.2, 1.2), pick(-1, 1)*rand(.38, .55), .012), 'leaf'+pick('#9a5a2a', '#b5813a', '#7a4a26'), (rand(-12, 12), -8, rand(0, 360)), droop=.3, n=5)


@asset('nature', 'wildflower-patch', WILD+' farming-sim', 'flowers meadow plants')
def _():
    tuft(420, .22, .0085, .46, seg=4, tint=('#3a6428', '#93b752'))
    tuft(60, .34, .0055, .42, seg=4, tint=('#55702f', '#c0bd78'))

    def stalk(x, y, h, m='leaf#5c8a3c', r=.0024, lv=3, lw=.018, ll=.075):
        lx, ly = rand(-.045, .045), rand(-.045, .045)
        q = [(x, y, 0), (x+lx*.25, y+ly*.25, h*.5), (x+lx, y+ly, h)]
        tube(q, [r*1.25, r, r*.8], m, 6, 5)
        p = spline(q, 6)
        for i in range(lv):
            leaf(ll*rand(.8, 1.15), lw, p[2+i*3], m, (0, -38+i*8, rand(0, 360)), droop=.7, n=5, tint=('#4a7a30', '#8fb554', 'x'))
        return p[-1], math.degrees(math.atan2(-ly, h*.5)), math.degrees(math.atan2(lx, h*.5))
    spots = [(.40*math.sqrt((i+.5)/26)*math.cos(i*2.4), .40*math.sqrt((i+.5)/26)*math.sin(i*2.4)) for i in range(26)]
    for i, (x, y) in enumerate(spots):
        k = (i*5) % 13 % 4
        if k == 0:     # ox-eye daisy
            p, rx, ry = stalk(x, y, rand(.30, .42))
            with at(*p, rot=(rx+rand(-14, 14), ry+rand(-14, 14), 0)):
                lathe([(0, -.006), (.006, -.005), (.010, 0), (.004, .002), (0, .002)], m='leaf#6b8f45', seg=12)
                for j in ring(19, .0085):
                    leaf(.030*rand(.92, 1.06), .0085, (0, 0, 0), 'leaf#f4f1ea', (0, rand(-14, 4), 0), droop=.25, fold=.12, n=4, shape=.68)
                lathe([(0, .001), (.0105, .001), (.0110, .004), (.0085, .0075), (.004, .0080), (0, .0070)], m='food#e2a71e', seg=20)
        elif k == 1:   # poppy
            p, rx, ry = stalk(x, y, rand(.32, .46), r=.0019, lv=2, ll=.09, lw=.024)
            with at(*p, rot=(rx+rand(-12, 12), ry+rand(-12, 12), 0)):
                for j in range(4):
                    a0 = j*90
                    rr = .040 if j % 2 else .043
                    sheet(lambda u, v: ((rr*v**.75)*math.cos(math.radians(a0+(u-.5)*118*v**.25)), (rr*v**.75)*math.sin(math.radians(a0+(u-.5)*118*v**.25)), .002+.020*v*v+.0032*math.sin(u*19+j)*v*v+(.002 if j % 2 else 0)), 10, 5, 'leaf#ffffff', 0, tint=None) if 0 else sheet(lambda u, v: ((.004+rr*v**.75)*math.cos(math.radians(a0+(u-.5)*118)), (.004+rr*v**.75)*math.sin(math.radians(a0+(u-.5)*118)), .002+.020*v*v+.0032*math.sin(u*19+j)*v*v+(.002 if j % 2 else 0)), 10, 5, 'leaf#d2281c', 0)
                ball(.0062, (0, 0, .006), 'leaf#5d6f3a', s=(1, 1, 1.1), seg=14, rows=8)
                for j in ring(18, .0085):
                    rod((0, 0, .003), (.004, 0, .011), .0004, 'black', seg=4)
                    ball(.0011, (.004, 0, .0115), 'black', seg=6, rows=4)
        elif k == 2:   # cornflower
            p, rx, ry = stalk(x, y, rand(.26, .40), r=.0018, lv=3, ll=.08, lw=.008)
            with at(*p, rot=(rx+rand(-12, 12), ry+rand(-12, 12), 0)):
                lathe([(0, -.012), (.005, -.010), (.0068, -.004), (.0050, .002), (0, .003)], m='leaf#5e7a4a', seg=14)
                for j in ring(11, .003):
                    for e in (-16, 0, 16):
                        leaf(.026, .0070, (0, 0, 0), 'leaf#4a62d0', (0, -30, e), droop=.55, fold=.3, n=3, shape=.75)
                for j in ring(9, .001):
                    leaf(.013, .003, (0, 0, 0), 'leaf#7a4ab8', (0, -66, 0), droop=.2, n=2)
        else:          # buttercups, branched
            p, rx, ry = stalk(x, y, rand(.20, .32), r=.0017, lv=2, ll=.06)
            for e in (0, 1, 2):
                o = np.array(p)+(0, 0, 0) if e == 0 else np.array(p)+(rand(-.04, .04), rand(-.04, .04), rand(-.05, -.01))
                if e:
                    tube([np.array(p)-[0, 0, .08], (np.array(p)+o)/2-[0, 0, .035], o], .0012, 'leaf#5c8a3c', 5, 3)
                with at(*o, rot=(rand(-20, 20), rand(-20, 20), 0)):
                    for j in ring(5, .001):
                        leaf(.016, .0135, (0, 0, 0), 'gloss#f0c419', (0, -34, 0), droop=.1, fold=-.35, n=4, shape=.66, t=.0004)
                    for j in ring(8, .0025):
                        rod((0, 0, .001), (.002, 0, .006), .0005, 'leaf#d9a61a', seg=4)


@asset('nature', 'campfire-lit', WILD+' colony-sim', 'fire camp light')
def _():
    from shapes import cards
    for i in ring(11, .47):
        k = rand(.9, 1.25)
        tinted(lambda: rock(.21*k, .25*k, .17*k, (rand(-.02, .02), 0, -.015), 'stone', (0, 0, rand(-25, 25)), sub=3, cuts=16), .62, 1.0)
    for i in ring(7, .60, 20):
        rock(.09, .08, .06, (rand(-.03, .05), 0, -.01), 'stone', (0, 0, rand(0, 90)), sub=2)
    sheet(lambda u, v: (.40*v*math.cos(u*TAU), .40*v*math.sin(u*TAU), .050-.045*v*v+.008*math.sin(u*TAU*7+v*9)*v), 44, 7, 'soil#2b2624', 0)
    # charred logs in a tepee, split faces showing pale wood at the butt
    for i in ring(6, 0, 12):
        r = rand(.036, .048)
        p = np.array([(.36, .015, .045), (.20, 0, .20), (.035, rand(-.02, .02), .40)])
        a = np.arange(16)*TAU/16
        d = (p[2]-p[0])/np.linalg.norm(p[2]-p[0])
        u = np.cross(d, (0, 1., 0))
        v = np.cross(d, u)
        R = [p[0]*(1-t)+p[2]*t+[0, 0, -.02*math.sin(t*3.1)]+np.outer(r*(1-.25*t)*k*(1+.08*np.sin(a*3+i)+.05*np.sin(a*7+t*6))*np.cos(a), u)+np.outer(r*(1-.25*t)*k*(1+.08*np.sin(a*3+i))*np.sin(a), v) for t, k in ((0, 1), (.12, 1.02), (.3, 1), (.5, .97), (.7, .92), (.88, .8), (1, .5))]
        n = len(S.parts)
        loft(R, 'bark', soft=60)
        q = S.parts[n]
        t = np.repeat([0, .12, .3, .5, .7, .88, 1], 16)
        t = np.r_[t, 0, 1]
        if len(q.V) == len(t):
            q.tint = np.repeat(np.interp(t, [0, .3, .6, 1], [1, .75, .22, .10])[:, None], 3, 1)
        with at(*(p[0]-d*.002), rot=(0, math.degrees(math.atan2(d[0], d[2])), 0)):
            cyl(r*.86, .004, (0, 0, -.002), 'wood#b98a55', seg=18, c=True)
            for k in (.3, .55, .78):
                torus(r*k, .0010, (0, 0, -.004), 'wood#7a5632', seg=18, seg2=4)
    for an, z in ((25, .055), (95, .075), (160, .06)):
        c, s = math.cos(math.radians(an)), math.sin(math.radians(an))
        tube([(-.25*c, -.25*s, z), (.02, .01, z+.02), (.25*c, .25*s, z)], [.032, .036, .030], 'bark#2e2723', 12, 5)
    # ember bed: glowing coals among black ones, glowing cracks
    for i in range(46):
        a, d = i*2.4, .27*math.sqrt((i+.5)/46)
        g = rand() < .55-.6*d
        rock(rand(.028, .05), rand(.028, .045), .028, (d*math.cos(a), d*math.sin(a), .040-.06*d*d), 'glow'+pick('#ff5a1c*1.3', '#ff8a2a*1.4', '#ff3a10') if g else 'soil#1e1b1a', (0, 0, rand(0, 180)), sub=1)
    flame(.78, .21, (0, 0, .07), 6)
    for i in ring(5, .16, 25):
        flame(rand(.22, .36), .07, (0, 0, .06), 2)
    for i in range(16):
        a, z = i*2.4, rand(.45, 1.02)
        ball(rand(.0025, .0050), (rand(.02, .13)*math.cos(a), rand(.02, .13)*math.sin(a), z), 'glow#ffa23a*1.6', seg=6, rows=4)


@asset('nature', 'cactus-saguaro', WILD+' open-world-rpg', 'desert plant')
def _():
    def limb(p, r, seed=0, k=15):
        """Pleated limb with rounded tip, areoles and radiating spines along each rib."""
        q = spline(p, 6)
        d = np.gradient(q, axis=0)
        e = d[-1]/np.linalg.norm(d[-1])
        tip = [(q[-1]+e*r*h, f) for h, f in ((.35, .97), (.68, .84), (.92, .62), (1.06, .34), (1.10, .10))]
        cen = [(c, 1.) for c in q]+tip
        R, a = [], np.arange(k*4)*TAU/(k*4)
        pv = None
        for j, (c, f) in enumerate(cen):
            t = d[min(j, len(q)-1)]
            t = t/np.linalg.norm(t)
            u = np.cross(t, (0, 1., 0)) if pv is None else pv-t*(pv@t)
            u /= np.linalg.norm(u)
            pv = u
            v = np.cross(t, u)
            w = np.abs(np.cos(a*k/2))
            rr = r*f*(.86+.16*w**1.4)*(1+.02*math.sin(j*1.3+seed))
            R.append(c+np.outer(rr*np.cos(a), u)+np.outer(rr*np.sin(a), v))
        n = len(S.parts)
        loft(R, 'leaf', soft=80)
        pt = S.parts[n]
        w = np.tile(np.abs(np.cos(a*k/2)), len(R))
        w = np.r_[w, .5, .5]
        if len(pt.V) == len(w):
            z = np.clip((pt.V[:, 2]-.0)/.9, 0, 1)
            col = lin('#2f5a35')+(lin('#86ad6a')-lin('#2f5a35'))*w[:, None]**1.5
            pt.tint = col*z[:, None]**.35+lin('#8f8058')*(1-z[:, None]**.35)
            pt.mat = 'leaf#ffffff'
        V, F = [], []
        for j in range(1, len(R)-2):
            for i in range(k):
                o = R[j][i*4]
                c = cen[j][0]
                h = (o-c)/np.linalg.norm(o-c)
                s = np.cross(h, d[min(j, len(q)-1)])
                s /= np.linalg.norm(s)
                t = np.cross(s, h)
                for m in range(6):
                    an = m*TAU/6+j
                    b = o+(h*.55+(s*math.cos(an)+t*math.sin(an))*.8)*rand(.045, .085)
                    g = s*math.sin(an)-t*math.cos(an)
                    n0 = len(V)
                    V += [o-g*.0036, o+g*.0036, b]
                    F.append((n0, n0+1, n0+2))
        emit(V, F, 'leaf#e2d5ae', soft=5)
    limb([(0, 0, -.02), (.01, 0, .8), (0, .01, 1.9), (.01, 0, 2.95)], .215)
    limb([(.08, 0, 1.08), (.36, .0, 1.06), (.60, .0, 1.22), (.67, 0, 1.58), (.68, .01, 2.22)], .145, 2, 13)
    limb([(-.08, .02, 1.42), (-.34, .03, 1.42), (-.53, .04, 1.58), (-.58, .04, 1.86), (-.57, .04, 2.18)], .125, 4, 12)
    limb([(.0, .08, 1.80), (.02, .30, 1.82), (.03, .42, 1.98), (.03, .43, 2.25)], .10, 6, 11)
    # waxy white blossoms with yellow hearts, and red fruit
    for x, y, z, r, n in ((.01, 0, 3.12, .16, 6), (.68, .01, 2.33, .10, 4), (-.57, .04, 2.27, .085, 3)):
        for i in range(n):
            a = i*TAU/n+z
            with at(x+r*.72*math.cos(a), y+r*.72*math.sin(a), z-.02, (0, 34, math.degrees(a))):
                if i % 3 == 2:
                    lathe([(0, 0), (.020, .004), (.027, .030), (.020, .060), (.010, .068), (0, .066)], m='gloss#a32338', seg=16)
                    continue
                lathe([(0, -.01), (.016, 0), (.020, .035), (.028, .055), (.020, .054), (0, .040)], m='leaf#6f8f52', seg=16)
                for ly, (m_, l, t_) in enumerate((('leaf#f6f3ea', .062, -28), ('leaf#fbf9f2', .054, -48))):
                    for j in ring(10, .018, ly*18):
                        leaf(l, .026, (0, 0, .048), m_, (0, t_, 0), droop=.35, n=4, shape=.62)
                for j in ring(16, .012):
                    rod((0, 0, .045), (.004, 0, .078), .0012, 'food#e9c53c', seg=4)
    # woodpecker holes, stones, dry grass
    for z, a in ((2.25, -70), (1.95, 160)):
        with at(0, 0, z, (0, 0, a)):
            torus(.036, .011, (.196, 0, 0), 'bark#7d7048', axis='x', seg=22, seg2=8)
            cyl(.034, .012, (.193, 0, 0), 'black', axis='x', seg=20)
    lathe([(0, -.0), (.62, 0), (.55, .015), (.28, .04), (0, .05)], m='sand#c9a877', seg=36)
    for i in range(9):
        a = i*2.4
        rock(rand(.09, .22), rand(.08, .16), rand(.06, .12), (rand(.32, .56)*math.cos(a), rand(.32, .56)*math.sin(a), .004), 'sandstone', (0, 0, i*40), sub=2)
    for x, y in ((-.36, -.22), (.42, .12), (.05, .42)):
        tuft(26, .24, .008, .06, at_=(x, y, .01), tint=('#8f8148', '#d9c98a'))


@asset('nature', 'stone-cairn-trail', WILD, 'marker rock landmark')
def _():
    def flat(w, d, h, p, m, seed, yaw):
        k = len(S.parts)
        rock(w, d, h, p, m, (rand(-4, 4), rand(-4, 4), yaw), seed=seed, sub=4 if w > .5 else 3, cuts=18, soft=42)
        r = S.parts[k]
        q = (r.V-r.V.mean(0))/w
        n = waves(q, 6, seed)*.5+waves(q, 14, seed+1)*.35
        c = np.exp(-(np.abs(waves(q*[1, 1, 3], 2.8, seed+3))/.05)**2)
        o = q/np.maximum(np.linalg.norm(q, axis=1), 1e-9)[:, None]
        r.V = r.V+o*(.020*w*(n-c))[:, None]
        g = np.clip(.98+.15*n-.35*c, .5, 1.15)
        r.tint = np.c_[g, g*.985, g*.96]
    z = 0
    for i, (w, h, m) in enumerate(((.66, .19, 'stone#7f7d78'), (.56, .15, 'stone#958b7a'), (.46, .16, 'stone#6d7075'), (.37, .11, 'stone#a1917a'), (.29, .13, 'stone#84817b'), (.21, .085, 'stone#70747a'), (.14, .08, 'stone#a39a88'), (.08, .055, 'stone#8a8781'))):
        flat(w, w*rand(.76, .95), h*1.12, (rand(-.025, .025), rand(-.025, .025), z), m, 20+i, rand(0, 180))
        z += h*.93
    for i in range(16):   # chocks between the courses and scatter at the foot
        a = i*2.4
        d = rand(.36, .58)
        rock(rand(.06, .17), rand(.06, .13), rand(.04, .09), (d*math.cos(a), d*math.sin(a), -.006), pick('stone', 'granite', 'stone#a1917a'), (0, 0, i*40), sub=2)
    moss(.17, (-.12, -.16, .20), (1.2, .8, .3))
    moss(.12, (.13, .10, .36), (1, 1, .3))
    moss(.08, (-.05, -.06, .66), (1.2, 1, .3))
    # painted trail blaze and weathered marker
    with at(.40, .12, -.04, (4, 5, 18)):
        loft([[(x*k, y*k, q) for x, y in rrect(.075, .075, .008, 2)] for q, k in ((0, 1), (.98, 1), (1.02, .55), (1.03, .1))], 'driftwood', soft=30, grain='z')
        with at(0, -.040, .80, (0, -6, 0)):
            extr(soften([(-.24, -.055), (.16, -.055), (.24, 0), (.16, .055), (-.24, .055), (-.21, 0)], .006), .022, (0, 0, 0), 'pine', 'xz', b=.003)
            text('SUMMIT', .050, (-.02, -.0125, -.025), 'paint#3a2c20', (0, 0, 0), .002)
            for x in (-.022, .022):
                rivet((x, -.012, .036), .006, (90, 0, 0))
        for q in (.60, .63):
            box(.080, .080, .018, (0, 0, q), 'paint#c8372d' if q < .62 else 'paint#ece8dc', b=.002)
    for x, y in ((.33, -.27), (-.38, .10), (-.22, -.38), (.12, .42), (.50, .22)):
        tuft(28, .20, .009, .07, at_=(x, y, 0))
    for x, y in ((.28, -.36), (-.42, -.12)):
        for i in range(5):
            a = i*1.3
            tube([(x, y, 0), (x+.03*math.cos(a), y+.03*math.sin(a), .10), (x+.06*math.cos(a), y+.06*math.sin(a), rand(.13, .18))], .0016, 'leaf#5c8a3c', 5)
            with at(x+.06*math.cos(a), y+.06*math.sin(a), .155):
                for j in ring(5, .001):
                    leaf(.013, .010, (0, 0, 0), 'leaf#8a6ad0', (0, -20, 0), n=3)
