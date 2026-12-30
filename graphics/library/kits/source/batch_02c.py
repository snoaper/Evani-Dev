"""Batch 2: road vehicles."""
from batch_02_kit import *  # noqa: F401,F403

CARS = CITY+' arcade-racer'


@asset('city', 'hatchback-lime', CARS, 'car vehicle compact')
def _():
    motorcar('#8fb63a', L=3.85, W=1.72, wb=2.45, ax0=-1.2, r=.31, tw=.2, belt=.95, roof=1.47, hood=(.8, .95), deck=(.97, .95), nose=.68, tail=.86, screen=(-.95, -.12), back=(1.45, 1.78),
             doors=4, cargo=True, exhaust=1, wheels=dict(style='split', hub=.66), lamps='tall', front_round=.42, plate='LM 274')


@asset('city', 'sports-car-red', CARS, 'car vehicle supercar coupe race')
def _():
    c = 'carpaint#b81a18'
    motorcar(c, L=4.45, W=1.94, wb=2.62, ax0=-1.27, r=.345, tw=.29, clear=.115, belt=.85, roof=1.17, hood=(.66, .84), deck=(.93, .92), nose=.53, tail=.74, screen=(-.72, .26), back=(.72, 1.62),
                 doors=2, trim='black', grille='split', wheels=dict(style='split', hub=.74, rim='silver#3c3f44', caliper='paint#d8a020'), exhaust=4, plate='RS 001', flare=.06, front_round=.55, tumble=.24,
                 extra_cut=lambda: [extr(roundpoly([(.62, .36), (.98, .44), (.98, .72), (.78, .74)], .05), .22, (s*.96, 0, 0), 'black', 'yz', b=0) for s in sides()])
    for s in sides():
        for i in range(4):  # side intake vanes
            box(.02, .28, .008, (s*.875, .85, .45+i*.065), 'black', (0, s*12, 0), b=0)
        # swan-neck wing
        rextr([(1.85, .9), (1.97, .9), (2.12, 1.17), (2.05, 1.19)], .02, .006, (s*.5, 0, 0), 'carbon', 'yz')
        rextr(roundpoly([(1.9, 1.1), (2.24, 1.13), (2.25, 1.27), (1.98, 1.23)], .04), .014, .004, (s*.86, 0, 0), 'carbon', 'yz')
    q = [(1.93, 1.185), (1.95, 1.2), (2.05, 1.212), (2.2, 1.235), (2.2, 1.228), (2.05, 1.19)]
    loft([[(x, y, z) for y, z in q] for x in np.linspace(-.85, .85, 5)], 'carbon', soft=60)
    for i in range(5):  # rear diffuser fins
        rextr([(1.86, .1), (2.24, .17), (2.24, .3), (1.95, .26)], .014, .004, ((i-2)*.21, 0, 0), 'carbon', 'yz')
    for i in range(6):  # engine cover louvres
        box(.62-.03*i, .05, .012, (0, .98+i*.12, 1.115-.026*i), 'black', (-22, 0, 0), b=.003)


@asset('city', 'muscle-car-orange', CARS, 'car vehicle american coupe v8')
def _():
    k = motorcar('#d8611a', L=4.85, W=1.9, wb=2.78, ax0=-1.45, r=.345, tw=.25, clear=.18, belt=.92, roof=1.31, hood=(.84, .93), deck=(.96, .94), nose=.77, tail=.84, screen=(-.38, .3), back=(1.08, 1.78),
                 doors=2, trim='chrome', grille='quad', lamps='round', wheels=dict(style='star', hub=.62, rim='chrome', wall='white'), plate='VB 427', front_round=.16, tail_round=.14, flare=.045, crease=.05, tumble=.2)
    for s in sides():  # stripes laid on the body
        for a, b in ((-2.2, -.42), (1.86, 2.33)):
            loft([[(s*.33+x, y, k['skin'](s*.33+x, y)+.003) for x in np.linspace(-.13, .13, 5)] for y in np.linspace(a, b, 16)][::1], 'carpaint#17171a', closed=False, caps=False, soft=60)
        loft([[(s*.33+x, y, k['roofz'](s*.33+x)+.003) for x in np.linspace(-.13, .13, 6)] for y in np.linspace(.42, .98, 5)], 'carpaint#17171a', closed=False, caps=False, soft=60)
        rbox(.02, 1.7, .035, (s*.948, .1, .3), 'chrome', r=.008)
    # shaker scoop with open mouth
    carve(lambda: rbox(.46, .62, .13, (0, -.95, .885), 'carpaint#17171a', r=.05, seg=4, taper=(.86, .8)), lambda: rbox(.34, .3, .06, (0, -1.24, .94), 'black', r=.02))
    rextr(roundpoly([(2.0, .955), (2.34, .955), (2.37, 1.035), (2.32, 1.035)], .02), 1.5, .008, (0, 0, 0), 'carpaint#17171a', 'yz')
    for z, y, w in ((.52, -2.45, 1.72), (.5, 2.44, 1.76)):
        rbox(w, .09, .12, (0, y, z-.1), 'chrome', r=.04, seg=4)


@asset('city', 'police-cruiser', CARS, 'car vehicle cop patrol')
def _():
    k = motorcar('#17191d', L=4.85, W=1.86, wb=2.85, ax0=-1.5, r=.335, tw=.235, clear=.17, belt=.95, roof=1.45, hood=(.82, .95), deck=(1.0, .99), nose=.7, tail=.84, screen=(-.78, .02), back=(1.12, 1.78),
                 doors=4, grille='full', lamps='tall', wheels=dict(style='steel', hub=.62, rim='silver#2b2d31'), plate='PD 114')
    for s in sides():  # white doors, a hair proud of the panel
        for a, b in ((-.64, .53), (.57, 1.02)):
            ys = np.linspace(a, b, 8)
            r = []
            for y in ys:
                w = k['plan'](y)
                h = .927-.17
                r.append([(s*(w+.0035-d), y, z) for d, z in ((.022, .275), (.028, .32), (.006, .17+h*.38), (0, .17+h*.56), (.004, .17+h*.74), (.025, .17+h*.81), (.047, .17+h*.915))])
            r = np.array(r)
            loft(r if s < 0 else r[:, ::-1], 'carpaint#ece9e2', closed=False, caps=False, soft=60)
        with at(s*.93, .0, 0, (0, 0, s*90)):
            text('POLICE', .13, (0, .0-.0125, .53), 'gloss#1c3f8f', t=.004)
            extr(star(5, .085, .04), .006, (.76, -.004, .6), 'gold', b=.0015)
    rbox(1.16, .3, .035, (0, .42, 1.51), 'black', r=.012)
    for s in sides():
        for i in range(3):
            c = ('gloss#1d44c8', 'glow#3f6fff') if s < 0 else ('gloss#b81616', 'glow#ff3a2f')
            rbox(.165, .27, .085, (s*(.13+i*.18), .42, 1.54), c[i % 2], r=.025, seg=3)
        rod((s*.35, .42, 1.46), (s*.35, .42, 1.53), .03, 'black')
        # push bar
        tube([(s*.33, -2.4, .3), (s*.33, -2.53, .34), (s*.33, -2.54, .72), (s*.31, -2.46, .8)], .026, 'silver#4a4d52', 10, 5)
        with at(s*.86, -.72, 1.04, (0, 0, -s*12)):  # spot lamp
            lathe([(0, .0), (.05, .02), (.07, .09), (.066, .095), (0, .085)], m='chrome', seg=22, rot=(90, 0, 0))
            cyl(.06, .006, (0, -.09, 0), 'glow#eef4ff', axis='y')
    for z in (.42, .56, .7):
        rod((-.33, -2.535, z), (.33, -2.535, z), .02, 'silver#4a4d52')
    for x, h in ((-.5, .5), (.42, .32)):
        tube([(x, 1.95, 1.0), (x, 1.97, 1.0+h)], [.006, .002], 'black', 6, 0)
        cyl(.018, .03, (x, 1.95, 1.0), 'black')


@asset('city', 'suv-forest-green', CARS, 'car vehicle offroad family')
def _():
    k = motorcar('#2f4a38', L=4.65, W=1.95, wb=2.78, ax0=-1.42, r=.395, tw=.27, clear=.32, belt=1.16, roof=1.76, hood=(1.04, 1.14), deck=(1.16, 1.14), nose=.93, tail=1.1, screen=(-.98, -.38), back=(1.98, 2.16),
                 doors=4, cargo=True, trim='cladding', grille='full', lamps='round', arch=1.17, stance=.03, wheels=dict(style='star', hub=.56, tread=18), front_round=.2, tumble=.12, plate='GT 440', bpillar=.28, exhaust=1)
    for s in sides():
        tube([(s*.66, -.3, 1.79), (s*.66, -.2, 1.87), (s*.66, 1.75, 1.87), (s*.66, 1.85, 1.79)], .02, 'black', 10, 4)
        for y in (.4, 1.1):
            rod((s*.66, y, 1.77), (s*.66, y, 1.87), .018, 'black')
        beam((s*.97, -.9, .36), (s*.97, .95, .36), .12, .035, 'black')
    for y in (-.05, .5, 1.05, 1.6):
        rbox(1.34, .05, .028, (0, y, 1.878), 'black', r=.012)
    # luggage: hard case and rolled mat
    rbox(.62, .8, .2, (-.26, .85, 1.905), 'plastic#5d5238', r=.04)
    for x in (-.42, -.1):
        rbox(.04, .83, .212, (x, .85, 1.902), 'plastic#2a1d14', r=.01)
    lathe([(0, 0), (.11, 0), (.115, .02), (.115, .68), (.11, .7), (0, .7)], (.34, 1.2, 2.02), 'plastic#a8703a', 22, rot=(90, 0, 0))
    with at(.12, 2.4, 1.0):  # spare on the tailgate
        with at(rot=(0, 0, 90)):
            road(.37, .24, 1, style='star', hub=.56, disc=False)
        rod((0, -.1, 0), (0, .1, 0), .06, 'black')
    tube([(-.62, -2.3, .56), (-.6, -2.42, .56), (-.5, -2.45, .95), (.5, -2.45, .95), (.6, -2.42, .56), (.62, -2.3, .56)], .03, 'black', 10, 4)
    for s in sides():
        lathe([(0, 0), (.06, .01), (.085, .07), (0, .07)], (s*.27, -2.47, 1.03), 'black', 20, rot=(90, 0, 0))
        cyl(.075, .008, (s*.27, -2.543, 1.03), 'glow#fff4d8', axis='y')


@asset('city', 'limousine-black', CARS, 'car vehicle luxury long')
def _():
    motorcar('#121215', L=7.7, W=1.9, wb=5.5, ax0=-2.88, r=.35, tw=.23, clear=.17, belt=.98, roof=1.49, hood=(.87, .98), deck=(1.0, .98), nose=.8, tail=.87, screen=(-2.12, -1.42), back=(2.5, 3.1),
             doors=2, bpillar=-.55, trim='chrome', grille='tall', lamps='tall', wheels=dict(style='fine', spokes=16, hub=.66, rim='chrome', wall='white'), plate='LUX 01', interior='plastic#c8b48f', tail_round=.25)
    for s in sides():
        rbox(.014, 4.2, .022, (s*.939, .15, .56), 'chrome', r=.005)
        for y in (.55, 1.5):  # window divisions
            beam((s*.835, y, 1.0), (s*.70, y, 1.46), .06, .05, 'carpaint#121215', (0, 1, 0))
        rod((s*.62, -3.5, .88), (s*.62, -3.52, 1.18), .006, 'chrome')
        sheet(lambda u, v, s=s: (s*.62+.02*math.sin(u*7), -3.51+.2*u, 1.04+.12*v+.015*math.sin(u*6)), 10, 3, 'plastic#a8202a', .002)
    tube([(0, -3.62, .9), (0, -3.64, .94), (0, -3.6, .985)], [.012, .008, .003], 'chrome', 10)


@asset('city', 'pickup-truck-blue', CITY+' farming-sim', 'car vehicle utility')
def _():
    c = 'carpaint#23456b'
    motorcar(c, L=5.35, W=1.96, wb=3.3, ax0=-1.72, r=.395, tw=.27, clear=.33, belt=1.13, roof=1.72, hood=(1.04, 1.12), deck=(1.13, 1.11), nose=.93, tail=1.05, screen=(-1.1, -.52), back=(.5, .66),
             doors=2, bpillar=.42, bed=(.92, 2.56, .68), trim='chrome', grille='full', lamps='tall', arch=1.16, stance=.03, wheels=dict(style='star', hub=.56, tread=18), front_round=.18, tumble=.13, tail_round=.1, exhaust=1, plate='FRM 21')
    for i in range(11):  # ribbed liner
        box(.05, 1.58, .014, (-.75+i*.15, 1.74, .68), 'black', b=.004)
    for s in sides():
        rbox(.1, 1.72, .03, (s*.87, 1.74, 1.13), 'black', r=.012)
        rbox(.24, .6, .22, (s*.74, 1.6, .68), 'plastic#17181a', r=.05)
        tube([(s*.83, .98, 1.14), (s*.74, .93, 1.7), (s*.66, .93, 1.77), (0, .93, 1.78)], .032, 'chrome', 12, 4)
        rbox(.03, .16, .045, (s*.2, 2.655, 1.0), 'black', r=.01)
    with at(0, 2.655, .84):
        text('RANGER 4', .1, (0, .012, 0), 'chrome', (0, 0, 180), t=.008)
    rbox(1.8, .16, .13, (0, 2.72, .42), 'chrome', r=.03)
    # cargo: straw bale, crate and jerry can
    rbox(.8, .45, .38, (-.3, 2.15, .7), 'cloth~2#cfae62', r=.04, rot=(0, 0, 4), n=3)
    for y in (2.02, 2.28):
        torus(.3, .005, (-.3, y, .89), 'cloth#8a6d3c', axis='y', seg=4, seg2=5)
    rbox(.17, .34, .44, (.45, 1.25, .69), 'carpaint#7a2420', r=.03)
    tube([(.45, 1.15, 1.12), (.45, 1.17, 1.17), (.45, 1.31, 1.17), (.45, 1.33, 1.12)], .012, 'carpaint#7a2420', 8)


# ---- lorries
def lorry(c, L=6.2, W=2.1, H=2.3, cabl=1.75, r=.42, z0=.42, dual=True, plate='TK 402', tall=False, bonnet=.0):
    """Cab-over chassis with a furnished cab. Returns (cargo start y, end y, frame top z)."""
    f, b = -L/2, L/2
    c = 'carpaint'+c
    hw = W/2
    a0, a1 = f+.98, b-1.25
    for s in sides():  # frame rails, cross members, tank, battery box
        box(.09, L-.35, .2, (s*.38, .1, r+.12), 'silver#4a4d52')
        for y in np.arange(f+cabl+.4, a1-r*1.4, .5):
            screw((s*.426, y, r+.22), .012, (0, s*90, 0), hexa=True)
        sheet(lambda u, v, s=s: (s*(hw-.4+.36*v), a1+r*1.17*math.cos(math.pi*(1-u)), r+r*1.17*math.sin(math.pi*(1-u))), 20, 1, 'black', .012)
        rextr(rrect(.4, .5, .02), .01, .003, (s*(hw-.2), a1+r*1.2, r-.02), 'rubber', 'xz')
    for y in np.linspace(f+.5, b-.4, 6):
        box(.7, .07, .12, (0, y, r+.14), 'silver#4a4d52')
    ym = (f+cabl+a1-r*1.2)/2
    lathe([(0, 0), (.21, 0), (.23, .02), (.23, .68), (.21, .7), (0, .7)], (hw-.27, ym+.35, r+.02), 'chrome', 26, rot=(90, 0, 0))
    for y in (-.2, .2):
        pipe(.238, .228, .04, (hw-.27, ym+y, r+.02), 'silver#4a4d52', 26, axis='y')
    rbox(.4, .6, .36, (-hw+.27, ym, r-.17), 'black', r=.03)
    rod((0, f+.9, r), (0, a1, r), .045, 'silver#a9adb2')
    ball(.17, (0, a1, r), 'silver#4a4d52', seg=18)
    for y in (a0, a1):
        rod((-hw+.3, y, r), (hw-.3, y, r), .06, 'silver#4a4d52')
    # cab shell
    sill, belt = z0, r+.86
    prof = roundpoly([(f, sill), (f-.02, sill+.4), (f+.01, belt+.02), (f+.3, H-.1), (f+.46, H), (f+cabl-.05, H), (f+cabl, H-.06), (f+cabl, sill)], .07, 5)
    doorp = roundpoly([(f+.36, sill+.1), (f+.42, sill+.11), (a0-r*.45, r*2.26), (a0+r*.6, r*2.3), (f+cabl-.17, r*2.3), (f+cabl-.17, H-.14), (f+.52, H-.14), (f+.36, belt+.1)], .06)
    win = roundpoly([(f+.44, belt+.05), (f+cabl-.24, belt+.05), (f+cabl-.24, H-.2), (f+.60, H-.2)], .06)
    quarter = [(f+.02, belt+.06), (f+.32, H-.17)]

    def shell():
        # sections across the width give a crowned front and round sides
        out = []
        for x in np.r_[-hw, -hw+.015, -hw+.05, -hw+.11, np.linspace(-hw+.24, hw-.24, 7), hw-.11, hw-.05, hw-.015, hw]:
            t = abs(x)/hw
            d = .11*(1-math.sqrt(max(0, 1-max(0, (t-.86)/.14)**2)))
            cr = .07*t**2.5
            out.append([(x, y+(d+cr if y < f+.5 else -d*.4 if y > f+cabl-.2 else 0), z-(d*.8 if z > H-.12 else 0)) for y, z in prof])
        return loft(out, c, soft=40)
    o, n = outline(doorp, .008)

    def cuts():
        for s in sides():
            extr(o, .1, (s*(hw+.02), 0, 0), 'black', 'yz', b=0, holes=[n])
            cyl(r*1.2, .5, (s*(hw-.14), a0, r), axis='x', seg=36, b=0)
        extr(win, W*2, m='black', plane='yz', b=0)
        extr(roundpoly([(-hw+.15, belt+.08), (hw-.15, belt+.08), (hw-.2, H-.17), (-hw+.2, H-.17)], .07), .9, (0, f, 0), 'black', 'xz', b=0)
        rbox(W-.16, cabl-.32, H-belt+.42, (0, f+.2+(cabl-.32)/2, belt-.5), 'black', r=.05)
        extr(roundpoly([(-hw+.42, r+.24), (hw-.42, r+.24), (hw-.42, r+.62), (-hw+.42, r+.62)], .04), .2, (0, f, 0), 'black', 'xz', b=0)
        for s in sides():
            extr(rrect(.32, .2, .04, 4, s*(hw-.24), r+.4), .24, (0, f+.03, 0), 'black', 'xz', b=0)
    carve(shell, cuts, m=c)
    # glazing
    P = np.array([(f+.055, belt+.03), (f+.33, H-.13)])
    loft([[(x, P[0, 0]+.05*abs(x/hw)**2, P[0, 1]) for x in np.linspace(-hw+.12, hw-.12, 8)], [(x, P[1, 0]+.05*abs(x/hw)**2, P[1, 1]) for x in np.linspace(-hw+.17, hw-.17, 8)]], 'glass#7f98a0', closed=False, caps=False, soft=60)
    for s in sides():
        extr(inset(win, -.02), .008, (s*(hw-.045), 0, 0), 'glass#7f98a0', 'yz', b=0)
        tube(np.c_[np.full(len(win), s*(hw-.002)), win], .012, 'rubber', 6, 0, True)
        # seats
        x = s*W*.24
        rbox(.52, .5, .18, (x, f+1.0, belt-.45), 'plastic#3a4048', r=.05, puff=(0, 0, .02), n=2)
        rbox(.5, .14, .72, (x, f+1.28, belt-.3), 'plastic#3a4048', r=.055, rot=(-10, 0, 0), puff=(0, .02, 0), n=2)
    rbox(W-.3, .36, .3, (0, f+.34, belt-.3), 'plastic#25282c', r=.07)
    with at(-W*.24, f+.6, belt+.02, (38, 0, 0)):
        torus(.22, .016, m='black', seg=28, seg2=8)
        cyl(.06, .03, (0, 0, -.015), 'black')
        for q in (90, 210, 330):
            with at(rot=(0, 0, q)):
                box(.17, .03, .012, (.12, 0, 0), 'black', c=True)
    rod((-W*.24, f+.6, belt), (-W*.24, f+.45, belt-.25), .03, 'black')
    # face: grille bars, badge, headlamps, wipers, bumper with fog lamps and step
    extr(rrect(W-.84, .4, .04, 3, 0, r+.43), .01, (0, f+.095, 0), 'black', 'xz', b=0)
    for i in range(6):
        rbox(W-.88, .05, .026, (0, f+.05, r+.265+i*.06), 'silver#3d4045', r=.008)
    lathe([(0, 0), (.06, 0), (.06, .01), (.045, .018), (0, .02)], (0, f+.03, r+.43), 'chrome', 24, rot=(90, 0, 0))
    for s in sides():
        x = s*(hw-.24)
        extr(rrect(.315, .195, .04, 4, x, r+.4), .01, (0, f+.14, 0), 'black', 'xz', b=0)
        for q in (-.07, .07):
            lathe([(0, 0), (.045, .01), (.062, .05), (.066, .05)][::1], (x+q, f+.13, r+.415), 'chrome', 20, rot=(90, 0, 0))
            ball(.034, (x+q, f+.115, r+.415), 'glow#f4f7ff', seg=14, rows=8)
        rbox(.28, .02, .022, (x, f+.1, r+.33), 'glow#ffb45a', r=.006)
        extr(rrect(.31, .19, .04, 4, x, r+.4), .006, (0, f+.052, 0), 'glass#e6f1f6', 'xz', b=0)
        tube([(s*.1, f+.035, belt+.05), (s*.14, f+.06, belt+.1), (s*.62, f+.15, belt+.3)], [.012, .009, .005], 'black', 7, 2)
        # mirrors on tubular arms
        tube([(s*(hw-.02), f+.42, H-.24), (s*(hw+.17), f+.26, H-.24), (s*(hw+.19), f+.25, H-.34), (s*(hw+.19), f+.25, belt+.14), (s*(hw+.15), f+.28, belt+.05), (s*(hw-.01), f+.4, belt+.02)], .013, 'black', 8, 3)
        rbox(.21, .1, .42, (s*(hw+.2), f+.26, belt+.2), 'black', r=.035, seg=3)
        rbox(.17, .006, .36, (s*(hw+.2), f+.312, belt+.23), 'chrome', r=.002)
        rbox(.02, .16, .05, (s*(hw+.003), f+cabl-.32, belt-.14), 'black', r=.005)
        rbox(.022, .14, .022, (s*(hw+.02), f+cabl-.32, belt-.125), 'chrome', r=.008)
        tube([(s*(hw+.01), f+cabl-.07, sill+.55), (s*(hw+.055), f+cabl-.07, sill+.6), (s*(hw+.055), f+cabl-.07, belt+.3), (s*(hw+.01), f+cabl-.07, belt+.35)], .013, 'chrome', 8, 2)
        for k in range(2):  # steps
            rbox(.2, .34, .03, (s*(hw-.1+.012*k), f+.42, sill-.14+k*.2), 'silver#a9adb2' if k else 'black', r=.008)
        sheet(lambda u, v, s=s: (s*(hw-.36+.34*v), a0+r*1.19*math.cos(math.pi*(1.1-1.2*u)), r+r*1.19*math.sin(math.pi*(1.1-1.2*u))), 22, 1, 'plastic#131416', 0)
        tube([(s*(hw-.0), a0+r*1.21*math.cos(t), r+r*1.21*math.sin(t)) for t in np.linspace(.02, math.pi-.02, 24)], .022, 'black', 8, 0)
    rextr([(-hw+.02, .1), (-hw+.14, 0), (hw-.14, 0), (hw-.02, .1), (hw-.0, .3), (-hw+.0, .3)], .28, .05, (0, f-.13, r-.24), 'black', 'xy')
    for s in sides():
        rbox(.2, .02, .09, (s*(hw-.4), f-.13, r-.13), 'glow#fff0c8', r=.02)
    with at(0, f-.138, r-.1):
        rbox(.5, .014, .115, m='white', r=.004, c=True)
        text(plate, .06, (0, -.008, -.03), 'black', t=.002, w=.009)
    # wheels
    kw = dict(style='steel', hub=.58, rim='silver#c9ccd0', lugs=8, disc=False)
    for s in sides():
        t = 'l' if s > 0 else 'r'
        with node('wheel_f'+t, s*(hw-.17), a0, r):
            road(r, .27, s, **kw)
        with node('wheel_r'+t, s*(hw-.24), a1, r):
            for q in ((-.15, .15) if dual else (.08,)):
                with at(s*q):
                    if q > 0:
                        road(r, .26, s, **kw)
                    else:  # the hidden inner twin
                        pipe(r*.985, r*.58, .25, (0, 0, 0), 'tread', 24, axis='x')
        for i, m in enumerate(('gloss#8c1010', 'glow#ff2a1f', 'gloss#e8902a', 'gloss#e8e8e8')):
            rbox(.085, .035, .11, (s*(hw-.12-i*.09), b-.02, r+.16), m, r=.01)
    box(W*.92, .09, .14, (0, b-.05, r-.02), 'silver#4a4d52')
    for i in range(8):
        box(W*.92/8-.002, .012, .1, (-W*.46+W*.92*(i+.5)/8, b+.0, r), 'gloss#d02a1f' if i % 2 else 'gloss#f0ece0', b=0)
    return f+cabl+.1, b, r+.33


def boxbody(a, b, z, W, H, m, trim='silver#b9bdc2', n=6, band=None, doors=True, shutter=False):
    """Panelled load box with corner rails, rivets, rear doors with lock rods, and lamps."""
    ym, l = (a+b)/2, b-a
    rbox(W-.03, l-.03, H+.045, (0, ym, z), m, r=.02, n=3)
    for s in sides():
        for y in (a+.03, b-.03):
            rbox(.07, .07, H+.02, (s*(W/2-.03), y, z-.01), trim, r=.02)
        for q in (z-.02, z+H-.05):
            rbox(.06, l, .08, (s*(W/2-.025), ym, q), trim, r=.02)
        for q in (z-.02, z+H-.05):
            rbox(W-.04, .06, .08, (0, a+.025 if s < 0 else b-.025, q), trim, r=.02)
        for i in range(1, n):
            y = a+l*i/n
            box(.012, .05, H-.12, (s*(W/2-.01), y, z+.06), m, b=.004)
        for i in range(4):
            rbox(.02, .07, .03, (s*(W/2+.004), a+l*(i+.5)/4, z+.01), 'gloss#e8902a', r=.006)
    if doors:
        for s in sides():
            box(W/2-.07, .03, H-.14, (s*(W/4-.018), b-.012, z+.06), m, b=.008)
            for x in (.12, W/2-.22):
                rod((s*x, b+.03, z+.05), (s*x, b+.03, z+H-.07), .015, 'chrome')
                for q in (.12, H*.5, H-.16):
                    rbox(.07, .035, .05, (s*x, b+.02, z+q), 'silver#a9adb2', r=.008)
                rbox(.2, .02, .035, (s*(x+.07), b+.05, z+H*.42), 'silver#a9adb2', r=.008)
            for q in (.2, H*.5, H-.25):
                rbox(.1, .03, .06, (s*(W/2-.05), b+.012, z+q), 'silver#a9adb2', r=.008)
            rbox(.12, .025, .06, (s*(W/2-.12), b+.0, z+H-.045), 'gloss#c01818', r=.008)


@asset('city', 'delivery-van-white', CITY+' job-simulator', 'vehicle courier')
def _():
    W = 2.1
    a, b, z = lorry('#e9e6de', L=5.7, W=2.02, H=2.2, r=.37, z0=.36, dual=False, plate='DLV 24')
    H = 1.95
    boxbody(a, b, z, W, H, 'carpaint#e9e6de')
    for s in sides():  # livery: an orange swoosh and a parcel
        with at(s*(W/2-.004), (a+b)/2, z, (0, 0, s*90)):
            extr(spline([(-1.7, .25), (-.6, .5), (.6, .62), (1.75, 1.1), (1.75, .75), (.6, .36), (-.6, .3)], 6, True), .006, m='paint#e07a24', b=0)
            extr(spline([(-1.7, .16), (-.5, .24), (.6, .28), (1.75, .62), (1.75, .5), (.6, .2), (-.5, .19)], 6, True), .006, m='paint#2a4a6b', b=0)
            text('SWIFT', .34, (-.55, -.004, 1.2), 'paint#2a4a6b', t=.006)
            box(.34, .008, .34, (.95, -.004, 1.28), 'paint#b98a55', b=0)
            box(.06, .012, .346, (.95, -.006, 1.277), 'paint#e8d8b0', b=0)
    rextr(roundpoly([(a-.95, 2.17), (a-.1, 2.17), (a-.05, 2.75), (a-.35, 2.7)], .1), 1.6, .1, (0, 0, 0), 'carpaint#e9e6de', 'yz')


@asset('city', 'ambulance', CITY, 'vehicle emergency medical')
def _():
    W = 2.2
    a, b, z = lorry('#e9e6de', L=6.0, W=2.05, H=2.25, r=.39, z0=.38, dual=False, plate='EMS 11')
    H = 1.95
    boxbody(a, b, z, W, H, 'carpaint#e9e6de', 'carpaint#e9e6de', n=1)
    for s in sides():
        with at(s*(W/2-.006), (a+b)/2, z, (0, 0, s*90)):
            l = b-a-.16
            box(l, .012, .22, (0, 0, .4), 'gloss#c8241c', b=0)
            box(l, .014, .05, (0, 0, .67), 'gloss#e8a02a', b=0)
            for r_ in (0, 60, 120):  # six-armed star
                box(.13, .016, .56, (-1.1, 0, 1.24), 'gloss#1f4fa8', (0, r_, 0), c=True, b=0)
            text('AMBULANCE', .17, (.55, -.006, .9), 'gloss#c8241c', t=.006)
            rbox(1.0, .03, .5, (.55, 0, 1.24), 'black', r=.012)
            rbox(.92, .036, .42, (.55, 0, 1.28), 'gloss#bfcbd0', r=.01)
        for y in (a+.35, b-.35):
            rbox(.05, .3, .14, (s*(W/2+.005), y, z+H-.22), 'glow#ff3b2e' if y < 0 else 'glow#fff3d8', r=.02)
        rbox(.26, .3, .12, (s*.85, b-.25, z+H-.01), 'glow#3b7aff' if s < 0 else 'glow#ff3b2e', r=.03)
        rbox(.34, .03, .3, (s*.5, b+.02, z+1.2), 'gloss#2c3a42', r=.03)
    rbox(1.62, .34, .05, (0, a-.95, 2.24), 'black', r=.015)
    for i in range(8):
        rbox(.18, .3, .1, (-.7+i*.2, a-.95, 2.28), ('glow#ff3b2e', 'gloss#a81818')[i % 2] if i < 4 else ('glow#3b7aff', 'gloss#1d3f9a')[i % 2], r=.025)
    rextr(roundpoly([(a-.5, 2.22), (a+.02, 2.22), (a+.02, 2.68), (a-.2, 2.66)], .08), 1.8, .08, (0, 0, 0), 'carpaint#e9e6de', 'yz')
    rbox(1.7, .32, .06, (0, b+.12, z-.1), 'silver#a9adb2', r=.015)
    rbox(.7, .5, .18, (0, 1.2, z+H), 'white', r=.05)


@asset('city', 'fire-engine', CITY, 'vehicle emergency truck ladder')
def _():
    c, W = 'carpaint#b81a18', 2.4
    a, b, z = lorry('#b81a18', L=7.9, W=2.35, H=2.62, cabl=2.35, r=.5, z0=.46, plate='FD 07')
    H = 1.75
    rbox(W, b-a, H, (0, (a+b)/2, z), c, r=.05)
    for s in sides():
        x = s*(W/2+.002)
        for y, w, h, q in ((a+.62, 1.08, 1.4, .2), (a+1.83, 1.08, 1.4, .2), (b-1.17, 1.3, .88, .72), (b-.27, .36, 1.4, .2)):  # roller lockers
            rbox(.03, w, h, (x, y, z+q), 'chrome', r=.01)
            for k in range(int(h/.11)-1):
                extr([(0, 0), (.02, .012), (.026, .05), (.02, .085), (0, .096)], w-.09, (x+s*.004, y, z+q+.05+k*.11), 'silver#b5b9be', 'xz', b=0, rot=(0, 0, 0 if s > 0 else 180), soft=45)
            rbox(.04, w*.5, .03, (x+s*.03, y, z+q+.1), 'black', r=.01)
        box(.012, b-a-.1, .114, (x, (a+b)/2, z+.053), 'gloss#f0e23a', b=0)
        for i in range(int((b-a)/.24)):
            box(.026, .1, .122, (x, a+.15+i*.24, z+.05), 'gloss#c01818', (0, 0, 0), b=0)
        rbox(.34, b-a-2.4, .06, (s*(W/2-.06), a+1.15, z-.38), 'silver#a9adb2', r=.015)
        for y in (a+.1, b-.1):
            rbox(.06, .26, .1, (x, y, z+H-.13), 'glow#3b7aff', r=.02)
    for s in sides():
        lathe([(0, 0), (.09, 0), (.1, .015), (.08, .06), (.08, .1), (0, .1)], (s*.55, b, z+.35), 'silver#c99a4a', 20, rot=(-90, 0, 0))
        tube([(s*.95, b+.04, z+.1), (s*.95, b+.07, z+.2), (s*.95, b+.07, z+1.5), (s*.95, b+.04, z+1.6)], .018, 'chrome', 10, 2)
    rbox(1.0, .03, .95, (0, b+.005, z+.62), 'silver#b5b9be', r=.012)
    for i in range(3):
        cyl(.07, .02, (-.26+i*.26, b+.03, z+1.32), 'chrome', axis='y', seg=22)
        cyl(.058, .024, (-.26+i*.26, b+.032, z+1.32), 'white', axis='y', seg=22)
        beam((-.26+i*.26, b+.046, z+1.32), (-.24+i*.26, b+.046, z+1.355), .006, .003, 'black', (0, 1, 0))
        torus(.05, .009, (-.26+i*.26, b+.05, z+1.05), 'gloss#c01818', axis='y', seg=18, seg2=6)
    # turntable ladder, two nested sections
    zt = z+H
    box(W-.3, b-a-.1, .03, (0, (a+b)/2, zt), 'silver#a9adb2')
    lathe([(0, 0), (.62, 0), (.62, .1), (.5, .16), (.42, .3), (0, .3)], (0, b-.9, zt), 'silver#4a4d52', 32)
    with node('ladder', 0, b-.9, zt+.42, (2.6, 0, 0)):
        Lh = b-.9-(a-1.35)
        for k, (w, h0, l0, l1) in enumerate(((.42, 0, .5, -Lh), (.32, .09, .1, -Lh-.35))):
            for s in sides():
                rbox(.05, l0-l1, .07, (s*w, (l0+l1)/2, h0), 'silver#a9adb2', r=.012)
                rbox(.035, l0-l1-.3, .035, (s*w, (l0+l1)/2, h0+.3), 'silver#a9adb2', r=.01)
                n = int((l0-l1)/.6)
                for i in range(n):
                    y = l1+.2+(l0-l1-.4)*i/(n-1)
                    y2_ = l1+.2+(l0-l1-.4)*min(i+.5, n-1)/(n-1)
                    rod((s*w, y, h0+.06), (s*w, y2_, h0+.31), .011, 'silver#a9adb2', seg=6)
                    rod((s*w, y2_, h0+.31), (s*w, y2_+.25 if i < n-1 else y2_, h0+.06), .011, 'silver#a9adb2', seg=6)
            for i in range(int((l0-l1)/.32)):
                rod((-w, l1+.12+i*.32, h0+.035), (w, l1+.12+i*.32, h0+.035), .015, 'silver#a9adb2', seg=8)
        rbox(.5, .7, .3, (0, .15, -.24), 'silver#4a4d52', r=.04)
    for s in sides():
        rod((s*.3, a-1.2, 2.6), (s*.3, a-1.2, zt+.36), .03, 'silver#a9adb2')
    rod((-.42, a-1.2, zt+.36), (.42, a-1.2, zt+.36), .03, 'silver#a9adb2')
    for s in sides():  # beacons and horn
        rbox(.62, .32, .05, (s*.72, a-1.75, 2.6), 'black', r=.015)
        for i in range(3):
            rbox(.18, .28, .11, (s*(.52+i*.2), a-1.75, 2.64), 'glow#3b7aff' if i % 2 == 0 else 'gloss#1d3f9a', r=.025)
    lathe([(0, 0), (.03, .0), (.035, .2), (.09, .34), (.085, .34), (0, .22)], (.0, a-1.6, 2.68), 'chrome', 20, rot=(90, 0, 0))
