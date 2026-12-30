"""Batch 6: tanks, guns and war machines."""
from batch_06_parts import *  # noqa: F401,F403


TK = WAR+' vehicular-combat tower-defense'


def tank(h, L=5.6, W=3.0, turret='round', gun_=3.4, r=.07, y0=0., m2='gunmetal', camo=None, skirts=False):
    [track_(s, L, W, h) for s in sides()]
    extr([(-L/2-.05, .72), (-L/2+.35, .45), (L/2-.3, .45), (L/2, .8), (L/2-.1, 1.2), (-L/2+1.0, 1.25)], W-.98, m=h, plane='yz', b=.03)
    for s in sides():
        box(.52, L*.98, .05, (s*(W/2-.25), 0, 1.06), h, b=.01)
        if skirts:
            for i in range(5):
                box(.06, L*.17, .5, (s*(W/2+.03), -L*.38+i*L*.19, .6), h, b=.015)
        cyl(.09, .1, (s*.75, -L/2+.42, 1.02), 'glow#fff0c0*1.2', axis='y')
    for i in range(5):
        box(W-1.5, .1, .03, (0, L/2-.4-i*.2, 1.22), 'black')
    with node('turret', 0, y0, 1.24):
        if turret == 'round':
            lathe([(0, 0), (.95, 0), (1.0, .12), (.85, .5), (.6, .62), (0, .64)], m=h, seg=30); lathe([(0, 0), (.3, 0), (.28, .2), (0, .22)], (.3, .25, .6), h, 22); gy, gz = -.8, .3
        elif turret == 'wedge':
            hull([(x*a, y, z) for x in sides() for a, y, z in ((.35, -1.5, .3), (1.05, -.6, .02), (1.15, .3, .02), (1.0, 1.4, .1), (.5, -1.2, .52), (.95, -.3, .62), (.9, 1.35, .6), (.3, -1.45, .08))], h, .01); cyl(.3, .1, (.4, .3, .6), h); box(.35, .3, .3, (-.45, -.1, .6), h, b=.03); box(.25, .02, .15, (-.45, -.26, .68), 'gloss#3a2a5a'); box(1.7, .3, .35, (0, 1.6, .15), m2); gy, gz = -1.35, .28
        else:
            hull([(x*a, y, z) for x in sides() for a, y, z in ((.7, -.95, .0), (.85, .8, 0), (.6, -.8, .55), (.7, .75, .6))], h, .01); cyl(.27, .25, (-.3, .3, .58), h); gy, gz = -.8, .3
        with node('gun', 0, gy, gz):
            box(.5, .4, .36, (0, .05, -.18), h, b=.05); rod((0, 0, 0), (0, -gun_, 0), r, h, r*.8, 18); cyl(r*1.6, .4, (0, -gun_-.1, 0), h, axis='y'); cyl(r*.6, .42, (0, -gun_-.1, 0), 'black', axis='y'); cyl(r*1.35, .5, (0, -gun_*.5, 0), h, axis='y')
        rod((.6, .6, .5), (.62, .7, 1.9), .012, 'black', .004)
        with node('machine_gun', -.35, .1, .72):
            rod((0, 0, 0), (0, 0, .16), .03, m2); box(.07, .4, .1, (0, -.05, .16), m2); rod((0, -.25, .22), (0, -.75, .22), .018, m2)


def track_(s, L, W, h):
    x = s*(W/2-.25)
    n = 6
    with node('track_l' if s > 0 else 'track_r', x, 0, 0):
        R = .38
        a, b = -L/2+R+.05, L/2-R-.05
        out = [(y, 0) for y in np.linspace(a+.35, b-.35, 26)]+[(b+R*math.sin(t), .55-R*.0-R*math.cos(t)) for t in np.linspace(.5, math.pi, 8)]+[(y, .55+R) for y in np.linspace(b-.1, a+.1, 22)]+[(a-R*math.sin(t), .55-R*math.cos(t)) for t in np.linspace(math.pi, .5, 8)]
        out = np.array(out)
        extr(out[::-1]+[0, .02], .44, m='rubber#2a2a2c', plane='yz', b=.0, holes=[inset(out[::-1]+[0, .02], .055)])
        c = np.r_[out, out[:1]]
        for p, q in zip(c, c[1:]):
            d = q-p
            l = math.hypot(*d)
            box(.48, l*.6, .035, (0, (p[0]+q[0])/2, (p[1]+q[1])/2+.02), 'darksteel', (math.degrees(math.atan2(d[1], d[0])), 0, 0), c=True, b=.006)
        for i in range(n):
            y = a+.35+(b-a-.7)*i/(n-1)
            cyl(.29, .3, (0, y, .36), h, axis='x', seg=24, b=.02); cyl(.1, .34, (0, y, .36), 'darksteel', axis='x', seg=14)
        for y in (a, b):
            cyl(.27, .3, (0, y, .57), h, axis='x', seg=20, b=.02); cyl(.08, .34, (0, y, .57), 'darksteel', axis='x', seg=14)


asset('military', 'tank-medium-olive', TK, 'armour vehicle ww2 battle')(lambda: tank('paint#5a6440'))
asset('military', 'tank-modern-desert', TK, 'armour main battle vehicle')(lambda: tank('paint#b8a070', 6.6, 3.5, 'wedge', 4.2, .085, .2, skirts=True))
asset('military', 'tank-heavy-winter', TK, 'armour vehicle ww2 snow')(lambda: tank('paint#d4d8d8', 6.2, 3.3, 'box', 3.8, .09, -.2))
asset('military', 'tank-light-scout', TK, 'armour vehicle recon')(lambda: tank('paint#6a7068', 4.4, 2.5, 'box', 1.8, .05, 0))


@asset('military', 'half-track-truck', TK, 'armour transport vehicle ww2')
def _():
    h = 'paint#5a6440'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.85, -2.1, .42):
            (cyl(.42, .26, m='rubber', axis='x', seg=28, b=.05), cyl(.24, .28, m=h, axis='x', seg=22, b=.02), cyl(.08, .32, m='darksteel', axis='x'))
        tr = [(y, .06) for y in np.linspace(-.1, 1.9, 16)]+[(1.9+.32*math.sin(t), .38-.32*math.cos(t)) for t in np.linspace(.4, 2.9, 7)]+[(y, .72) for y in np.linspace(1.8, .1, 13)]+[(-.1-.32*math.sin(t), .38-.32*math.cos(t)) for t in np.linspace(2.9, .4, 7)]
        tr = np.array(tr); extr(tr[::-1], .3, (s*.85, 0, 0), 'rubber#2a2a2c', 'yz', b=0, holes=[inset(tr[::-1], .05)])
        for p, q in zip(tr, np.roll(tr, -1, 0)):
            d = q-p
            box(.33, .07, .03, (s*.85, *(p+q)/2), 'darksteel', (math.degrees(math.atan2(d[1], d[0])), 0, 0), c=True, b=.005)
        for i in range(5):
            cyl(.17 if 0 < i < 4 else .25, .22, (s*.85, -.1+i*.5, .3 if 0 < i < 4 else .38), h, axis='x', seg=20)
        extr([(-1.0, 0), (2.3, 0), (2.3, .95), (-.2, .95), (-1.0, .55)], .05, (s*.98, 0, .85), h, 'yz'); tube([(s*.85, -2.65, .55), (s*.85, -2.5, .85), (s*.85, -2.1, .95), (s*.85, -1.6, .85), (s*.85, -1.3, .55)], .15, h, 8, 3, flat=.3)
    box(1.1, 4.8, .2, (0, -.1, .55), 'gunmetal'); extr([(-2.7, .75), (-1.0, .75), (-1.0, 1.55), (-2.6, 1.35)], 1.15, m=h, plane='yz', b=.04); box(1.96, 3.3, .06, (0, .65, .84), h); box(1.96, .05, .95, (0, 2.28, .85), h); extr([(-.95, 1.4), (.95, 1.4), (.85, 1.95), (-.85, 1.95)], .05, (0, -.95, 0), h); [box(.6, .06, .2, (s*.42, -.96, 1.58), 'gloss#22303a') for s in sides()]
    for i in range(7):
        box(.9, .03, .05, (0, -2.68, .82+i*.075), 'gunmetal')
    for s in sides():
        cyl(.1, .1, (s*.7, -2.68, 1.15), 'glow#fff0c0*1.1', axis='y'); box(.35, 2.6, .06, (s*.72, .9, 1.25), 'oak'); box(.06, 2.6, .35, (s*.9, .9, 1.25), 'oak')
    with node('machine_gun', 0, -.5, 1.9):
        rod((0, 0, -1.0), (0, 0, .05), .04, 'gunmetal'); box(.1, .6, .14, (0, 0, .05), 'gunmetal'); rod((0, -.3, .12), (0, -1.0, .12), .03, 'gunmetal'); box(.14, .2, .16, (.12, 0, .02), h)
    pass


@asset('military', 'howitzer-field-gun', TK, 'artillery cannon towed')
def _():
    h = 'paint#5a6440'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.85, 0, .55):
            cyl(.55, .2, m='rubber', axis='x', seg=32, b=.04); cyl(.36, .22, m=h, axis='x', seg=26, b=.02); cyl(.1, .3, m='darksteel', axis='x')
            for i in ring(6, .24, 0, 'x'):
                cyl(.045, .23, m='black', axis='x', seg=12)
        beam((s*.2, .1, .55), (s*1.0, 3.2, .1), .14, .18, h); box(.4, .1, .4, (s*1.0, 3.25, -.1), 'gunmetal'); extr([(.25, .35), (.72, .35), (.72, 1.35), (.45, 1.6), (.25, 1.6)] if s > 0 else [(-.25, 1.6), (-.45, 1.6), (-.72, 1.35), (-.72, .35), (-.25, .35)], .04, (0, -.35, 0), h)
    cyl(.07, 1.7, (0, 0, .55), 'gunmetal', axis='x')
    with node('barrel', 0, 0, .95, (-14, 0, 0)):
        box(.3, 1.7, .18, (0, .1, -.22), h); rod((0, .7, .08), (0, -2.6, .08), .12, h, .085, 22); cyl(.13, .35, (0, -2.6, .08), 'gunmetal', axis='y'); cyl(.06, .37, (0, -2.6, .08), 'black', axis='y'); box(.34, .4, .36, (0, .75, -.1), 'gunmetal', b=.03); rod((0, .2, .27), (0, -1.3, .25), .05, 'gunmetal')
    torus(.14, .015, (-.36, .3, .9), 'gunmetal', axis='x', seg=22, seg2=6)
    for i in range(3):
        lathe([(0, 0), (.06, 0), (.06, .35), (0, .36)], (1.5+i*.16, .8, 0), 'brass', 16); lathe([(.055, .35), (.05, .45), (0, .62)], (1.5+i*.16, .8, 0), h, 16)


@asset('military', 'anti-air-gun-quad', TK, 'flak artillery turret defence')
def _():
    g, h = 'gunmetal', 'paint#6a7058'
    for i in ring(4, 0, 45):
        beam((.3, 0, .18), (1.4, 0, .1), .16, .14, h); cyl(.2, .06, (1.4, 0, 0), g)
    cyl(.55, .3, (0, 0, .08), h, b=.03)
    with node('mount', 0, 0, .38):
        cyl(.5, .1, m=g)
        for s in sides():
            extr([(-.35, 0), (.3, 0), (.18, .95), (-.12, .95)], .06, (s*.35, 0, .1), h, 'yz'); box(.4, .04, .7, (s*.62, -.35, .5), h, (0, 0, s*-18))
        box(.4, .35, .06, (0, .65, .3), 'cloth#4a4a3a'); box(.4, .05, .4, (0, .82, .35), 'cloth#4a4a3a'); beam((0, .1, .1), (0, .7, .3), .1, .08, g)
        with node('guns', 0, 0, .95, (-32, 0, 0)):
            cyl(.08, .8, m=g, axis='x')
            for x in sides():
                for z in sides():
                    box(.13, .7, .16, (x*.19, .05, z*.13-.08), g, b=.02); rod((x*.19, -.3, z*.13), (x*.19, -1.7, z*.13), .032, g); lathe([(.03, 0), (.055, .16), (.045, .16), (.02, 0)], (x*.19, -1.68, z*.13), g, 16, (90, 0, 0))
                box(.12, .24, .3, (x*.33, .1, -.05), h)
            torus(.12, .01, (0, -.35, .33), g, axis='y', seg=26, seg2=5); rod((0, -.35, .21), (0, -.35, .45), .005, g); rod((-.12, -.35, .33), (.12, -.35, .33), .005, g)


@asset('military', 'bomber-propeller-plane', TK+' flight', 'aircraft ww2 aeroplane')
def _():
    c = 'paint#5f6b4c'
    lathe([(0, 0), (.6, .25), (1.0, 1.0), (1.1, 3), (1.05, 6), (.75, 10), (.35, 13.4), (0, 13.6)], (0, -5.2, 2.6), c, 30, (-90, 0, 0)); lathe([(0, 0), (.62, .26), (.86, .62), (0, .62)], (0, -5.25, 2.6), 'gloss#8ab4c8', 22, (-90, 0, 0))
    extr(spline([(-1.4, 0), (-1.0, .28), (.4, .35), (1.4, .06), (1.4, 0)], 4), .9, (0, -2.4, 3.55), 'gloss#22384a', 'yz', b=.12)
    for s in sides():
        loft([[(s*x, y0+(p*w), 2.5+dz+q*w*.9) for p, q in ((-.5, 0), (-.35, .06), (0, .075), (.35, .03), (.5, 0), (.35, -.03), (0, -.04), (-.35, -.035))][::s] for x, y0, w, dz in ((0, -.5, 3.4, 0), (4, -.4, 2.8, .2), (8.4, -.1, 1.7, .5), (9.2, .1, .8, .55))], c, soft=45)
        for k, x in enumerate((2.6, 5.4)):
            z = 2.65+x*.045
            lathe([(0, 0), (.4, .05), (.52, .3), (.55, 1.2), (.4, 2.2), (0, 2.8)], (s*x, -2.9, z), c, 24, (-90, 0, 0)); cyl(.42, .02, (s*x, -2.86, z), 'black', axis='y', seg=22)
            with node(f"propeller_{'l' if s > 0 else 'r'}{k+1}", s*x, -3.05, z):
                lathe([(0, 0), (.1, .06), (.15, .25), (0, .26)], (0, -.12, 0), 'steel', 16, (-90, 0, 0))
                for i in ring(3, 0, 20, 'y'):
                    box(1.35, .05, .2, (.72, 0, 0), 'black', (18, 0, 0), c=True, b=.02)
        loft([[(s*x, 7.6+(p*w), 2.9+q*w*.8) for p, q in ((-.5, 0), (0, .06), (.5, 0), (0, -.06))][::s] for x, w in ((0, 1.7), (3.0, 1.0))], c, soft=45)
        extr(star(5, .5, .2), .05, (s*6.6, -.3, 2.985), 'white', 'xy', rot=(0, s*-3.2, 0))
        cyl(.45, .25, (s*2.6, -1.4, .45), 'rubber', axis='x', seg=26); rod((s*2.45, -1.4, .45), (s*2.45, -1.2, 2.3), .07, 'steel')
        for i in range(4):
            cyl(.18, .02, (s*1.06, 1.2+i*.9, 2.95), 'gloss#22384a', axis='x', seg=18)
    extr([(6.6, 3.0), (8.4, 3.0), (8.6, 5.3), (7.9, 5.5), (7.2, 4.1)], .16, m=c, plane='yz', b=.04); lathe([(0, 0), (.5, 0), (.45, .3), (.2, .5), (0, .52)], (0, 1.2, 3.6), 'gloss#8ab4c8', 22); [rod((x*.1, 1.0, 3.95), (x*.1, 0, 4.2), .03, 'black') for x in sides()]; cyl(.2, .14, (0, 7.0, .95), 'rubber', axis='x') ; rod((0, 7.0, .95), (0, 6.7, 2.4), .05, 'steel')


@asset('military', 'fighter-biplane-red', TK+' flight', 'aircraft ww1 aeroplane')
def _():
    r = 'paint#b8302a'
    loft([[(x*a, y, 1.5+dz+z*b) for x, z in rrect(2, 2, .7, 4)] for y, a, b, dz in ((-1.7, .32, .36, 0), (-1.5, .42, .45, 0), (0, .42, .5, 0), (1.5, .3, .38, .05), (3.6, .06, .22, .12))], r, soft=60)
    lathe([(.1, 0), (.42, .02), (.45, .15), (.45, .4), (0, .4)], (0, -2.05, 1.5), 'steel', 26, (-90, 0, 0))
    for i in range(9):
        a = i*TAU/9
        cyl(.045, .24, (.27*math.cos(a), -2.08, 1.5+.27*math.sin(a)), 'gunmetal', axis='y', seg=10)
    with node('propeller', 0, -2.25, 1.5):
        ball(.09, m='steel')
        for s in sides():
            box(1.15, .04, .15, (s*.6, 0, 0), 'walnut', (s*22, 0, 0), c=True, b=.015)
    for z, w, y in ((1.2, 3.5, -.6), (2.55, 3.9, -.85)):
        loft([[(x, y+p*k, z+q*k+abs(x)*.03) for p, q in ((-.5, 0), (-.3, .055), (.1, .06), (.5, 0), (.1, -.01), (-.3, -.02))] for x, k in ((-w, .9), (-w+.25, 1.25), (0, 1.3), (w-.25, 1.25), (w, .9))], r, soft=45)
        for s in sides():
            if z > 2:
                cyl(.42, .015, (s*2.9, y, z+.17), 'white', rot=(0, s*-1.7, 0)); cyl(.2, .025, (s*2.9, y, z+.17), 'black', rot=(0, s*-1.7, 0))
    for s in sides():
        for x in (.45, 2.5):
            for y in (-1.0, -.35):
                rod((s*x, y+.05, 1.3), (s*(x if x > 1 else .5), y-.15, 2.6), .025, 'oak')
        rod((s*.5, -.7, 1.25), (s*2.5, -.95, 2.6), .006, 'steel', seg=5); rod((s*.5, -.95, 2.55), (s*2.5, -.7, 1.3), .006, 'steel', seg=5)
        cyl(.33, .1, (s*.75, -1.1, .33), 'rubber', axis='x', seg=28); cyl(.24, .11, (s*.75, -1.1, .33), r, axis='x', seg=24); rod((s*.72, -1.1, .33), (s*.32, -1.3, 1.15), .03, 'steel'); rod((s*.72, -1.1, .33), (s*.32, -.6, 1.15), .03, 'steel')
        rod((s*.12, -1.75, 2.02), (s*.12, -.7, 2.02), .03, 'black')
        extr(np.array([(.05, 2.9), (.95, 3.1), (1.0, 3.5), (.05, 3.75)])[::1]*[s, 1] if s > 0 else (np.array([(.05, 2.9), (.95, 3.1), (1.0, 3.5), (.05, 3.75)])*[-1, 1])[::-1], .05, (0, 0, 1.72), r, 'xy', b=.02)
    rod((-.75, -1.1, .33), (.75, -1.1, .33), .03, 'steel'); extr(spline([(2.95, 1.75), (3.4, 2.4), (3.8, 2.4), (3.95, 1.9), (3.7, 1.5)], 4, True), .05, m='white', plane='yz', b=.02); torus(.27, .05, (0, .15, 2.0), 'leather', seg=24, seg2=8, rot=(0, 0, 0)); cyl(.27, .02, (0, .15, 1.985), 'black'); sheet(lambda u, v: ((u-.5)*.4, -.18-.04*(1-(2*u-1)**2)+.05*v, 2.0+.2*v), 8, 1, 'glass', .01); rod((0, 3.4, 1.5), (0, 3.7, 1.15), .02, 'oak')


@asset('military', 'missile-truck-heavy', TK, 'vehicle rocket artillery mobile')
def _():
    h = 'paint#55604a'
    for i, y in enumerate((-2.9, -1.6, 1.4, 2.6)):
        for s in sides():
            with node(f"wheel_{'l' if s > 0 else 'r'}{i+1}", s*1.05, y, .55):
                cyl(.55, .4, m='rubber', axis='x', seg=30, b=.06); cyl(.3, .42, m=h, axis='x', seg=22, b=.03); cyl(.1, .46, m='darksteel', axis='x')
    box(1.3, 7.2, .35, (0, 0, .8), 'gunmetal'); hull([(x*a, y, z) for x in sides() for a, y, z in ((1.2, -3.9, 1.05), (1.2, -3.8, 1.7), (1.05, -3.35, 2.55), (1.05, -1.95, 2.6), (1.2, -1.9, 1.05))], h, .03); box(2.5, 5.2, .15, (0, .95, 1.15), h)
    for s in sides():
        box(.9, .05, .6, (s*.5, -3.63, 1.85), 'gloss#22303a', (-28, 0, 0)); box(.04, .8, .5, (s*1.11, -2.7, 1.85), 'gloss#22303a', (0, s*-7, 0)); box(.35, .08, .2, (s*.8, -3.92, 1.2), 'glow#fff0c0*1.1'); box(.35, 1.4, .5, (s*1.0, -.1, .7), h, b=.04)
    box(2.4, .2, .25, (0, -3.95, .85), 'gunmetal')
    with node('launcher', 0, 2.6, 1.4, (-28, 0, 0)):
        box(1.6, 4.2, .15, (0, -1.7, 0), 'gunmetal')
        for i in range(2):
            for j in range(2):
                with at((i-.5)*.95, -1.7, .55+j*.85):
                    box(.88, 4.4, .78, (0, 0, -.38), h, b=.05); box(.7, .04, .6, (0, -2.2, -.29), 'paint#c8a030', b=.02)
                    for y in (-1.4, 0, 1.4):
                        box(.92, .12, .82, (0, y, -.4), h, b=.02)
    rod((0, .6, 1.2), (0, .1, 2.4), .12, 'steel')
