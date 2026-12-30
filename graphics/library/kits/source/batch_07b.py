"""Batch 7: race-track parts, siege engines, factory buildings and machines, reptiles and fish, magic relics."""
from batch_07_parts import *  # noqa: F401,F403
from batch_07_parts import S

RT = 'sim-racer arcade-racer kart-racer top-down-racer'


def kerb(pts, w=.5):
    """Red and white kerb stones along a path, ramped and worn on top."""
    P = spline(pts, 6)
    for i, (a, b) in enumerate(zip(P, P[1:])):
        with along(a+[0, 0, .03], b+[0, 0, .03]) as L:
            worn(rbox(L*.985, w, .09, m='paint#d03028' if i % 2 else 'white', c=True, r=.02, n=1, nd=(1, 3, 1)), .3, 5)


# ---- race track
@asset('city', 'race-start-gantry', RT+' rally-and-off-road', 'finish line lights banner')
def _():
    st, gm = 'steel', 'gunmetal'
    for s in sides():
        rbox(1.3, 1.3, .3, (s*5.4, 0, 0), 'concrete', r=.04, n=1); rbox(.86, .86, .03, (s*5.4, 0, .3), gm, r=.01, n=1)
        for x in sides():
            for y in sides():
                rod((s*5.4+x*.3, y*.3, .3), (s*5.4+x*.3, y*.3, 6.25), .045, st, seg=10); bolt(.035, (s*5.4+x*.38, y*.38, .33))
                for z in (2.3, 4.3):
                    cyl(.062, .1, (s*5.4+x*.3, y*.3, z), gm, seg=10)
        for i in range(9):
            z, d = .42+i*.64, (-1)**i
            for y in sides():
                rod((s*5.4-d*.3, y*.3, z), (s*5.4+d*.3, y*.3, z+.62), .02, st, seg=6); rod((s*5.4+y*.3, -d*.3, z), (s*5.4+y*.3, d*.3, z+.62), .02, st, seg=6); rod((s*5.4-.3, y*.3, z), (s*5.4+.3, y*.3, z), .018, st, seg=6); rod((s*5.4+y*.3, -.3, z), (s*5.4+y*.3, .3, z), .018, st, seg=6)
        # sponsor wrap and foam guard round each leg
        for z, h, m in ((.33, 1.15, 'rubber#d03028'), (1.48, .25, 'rubber#f0f0ec')):
            rbox(.84, .84, h, (s*5.4, 0, z), m, r=.1, n=3)
        hose([(s*5.0, .38, 6.0), (s*4.98, .4, 3), (s*5.0, .42, .4), (s*4.7, .7, .04)], .02, 'rubber', ends=None, seg=6)
        # loudspeakers
        with at(s*4.4, -.34, 4.52, (12, 0, s*18)):
            rbox(.42, .32, .34, m='plastic#17181b', r=.03); 
            with wall((0, -.16, .17)):
                [lathe([(.13, 0), (.145, .012), (.13, .02), (.1, .01), (.04, -.02), (.035, .005), (0, .015)], (0, 0, 0), 'rubber', 20)]
    # truss beam
    for y in sides():
        for z in (4.95, 6.2):
            rod((-5.9, y*.33, z), (5.9, y*.33, z), .05, st, seg=10)
        for i in range(16):
            d = (-1)**i; x = -5.7+i*.7125
            rod((x, y*.33, 5.575-d*.6), (x+.71, y*.33, 5.575+d*.6), .022, st, seg=6)
    for i in range(17):
        x = -5.7+i*.7125; [rod((x, -.33, z), (x, .33, z), .02, st, seg=6) for z in (4.95, 6.2)]
    # banner boards front and back
    for f in sides():
        with wall((0, f*.42, 5.58), 'y' if f > 0 else '-y'):
            plate(10.2, 1.34, .06, 'gloss#c8242a', z=-.02, r=.06); extr(rrect(10.3, 1.44, .08, 4), .1, (0, 0, -.03), 'aluminium' if False else 'steel', 'xy', b=.012, holes=[rrect(10.18, 1.32, .06, 4)])
            for s in sides():
                for i in range(11):
                    for j in range(6):
                        if (i+j) % 2 == 0:
                            box(.2, .2, .012, (s*(2.75+i*.2), -.5+j*.2, .038), 'gloss#f4f4f2', b=0)
                        else:
                            box(.2, .2, .012, (s*(2.75+i*.2), -.5+j*.2, .038), 'gloss#121315', b=0)
            [rivet(.02, (x, y, .07), 'z', 'chrome') for x in np.linspace(-5, 5, 11) for y in (-.69, .69)]
        sign('START' if f < 0 else 'FINISH', .74, (0, f*.46, 5.22), 'gloss#fbfbf8', (0, 0, 180 if f > 0 else 0), t=.05, bold=14)
    # five light pods
    for i in range(5):
        x = (i-2)*.66
        rod((x, -.2, 4.95), (x, -.2, 4.78), .025, gm, seg=8); rbox(.46, .26, .98, (x, -.2, 3.82), 'plastic#141518', r=.05); 
        for k in range(2):
            with wall((x, -.33, 4.07+k*.44)):
                lathe([(.165, 0), (.175, .02), (.165, .03), (.145, .015), (0, .035)], m='plastic#2a2c30', seg=24); q = lathe([(0, .03), (.142, .015)][::-1], m='glow#ff2412*1.7', seg=20) if False else ball(.14, (0, 0, .008), 'glow#ff2412*1.6', s=(1, 1, .28), seg=20, rows=9)
                sheet(lambda u, v: (.176*math.cos(.15+u*2.84), .176*math.sin(.15+u*2.84), .01+v*(.09+.12*math.sin(u*math.pi))), 14, 2, 'plastic#141518', .008)
    box(3.3, .06, .06, (0, -.2, 4.8), gm)
    # clock
    with wall((0, -.55, 6.42)):
        plate(1.7, .42, .1, 'plastic#141518', r=.04)
    sign('00:00.0', .24, (0, -.66, 6.3), 'glow#ffc02a*1.5', t=.01, bold=2); [rod((s*.6, -.4, 6.2), (s*.6, -.5, 6.42), .02, gm, seg=6) for s in sides()]
    for i in range(20):
        for j in range(3):
            worn(box(.5, .5, .012, (-4.75+i*.5, -.5+j*.5, 0), 'paint#f2f2ee' if (i+j) % 2 else 'paint#141518', b=0), .4, 3, .25)


@asset('city', 'race-track-corner', RT, 'road modular tile kerb asphalt')
def _():
    thrift(1.4); H = math.pi/2
    A = lambda r, a, b, n=22: [(r*math.cos(t), r*math.sin(t)) for t in np.linspace(a, b, n)]
    extr(rrect(12, 12, .02, 1), .12, (0, 0, -.16), 'soil', 'xy', b=.01); p = sheet(lambda u, v: ((u-.5)*11.99, (v-.5)*11.99, .004*math.sin(u*40)*math.sin(v*37)), 40, 40, 'moss~1.6#ffffff', .05); p.tint = mix('#4f7a2c', '#8fb54c', .5+.55*waves(p.local, .9, 6)+.2*waves(p.local, 4, 7))
    with at(-6, -6, 0):
        # tarmac with a rubbered-in racing line and tyre marks
        def road(u, v):
            a, r = .004+v*(H-.008), 3.5+6*u; return r*math.cos(a), r*math.sin(a), .045+.02*u+.004*math.sin(r*3+a*5)
        p = sheet(road, 26, 44, 'concrete#ffffff', .05); q = p.local; r, a = np.hypot(q[:, 0], q[:, 1]), np.arctan2(q[:, 1], q[:, 0])
        line = 8.6-4.1*np.sin(np.clip(a, 0, H)*2)**1.3; k = np.exp(-((r-line)/.75)**2); m = np.exp(-((r-line+.62-.4*a)/.1)**2)+np.exp(-((r-line-.62-.4*a)/.1)**2)
        p.tint = mix('#62666b', '#24262a', .75*k+.35*m+.25*waves(q, 1.1, 4))
        for r0 in (3.75, 9.25):
            worn(sheet(lambda u, v: (road((r0-.07+.14*u-3.5)/6, v)[0], road((r0-.07+.14*u-3.5)/6, v)[1], road((r0-3.5)/6, v)[2]+.012), 1, 40, 'paint#f2f2ee', .01), .45, 2)
        # serrated kerbs
        for r0, up in ((3.2, -1), (9.8, 1)):
            n = int(r0*2.6)
            for i in range(n):
                a0, a1 = H*(i+.02)/n, H*(i+.98)/n
                f = lambda u, v: ((r0+.3*(2*u-1))*math.cos(a0+(a1-a0)*v), (r0+.3*(2*u-1))*math.sin(a0+(a1-a0)*v), .055+.075*(u if up > 0 else 1-u)+.018*abs(math.sin(v*math.pi*3)))
                worn(sheet(f, 3, 12, 'paint#cf2a22' if i % 2 else 'paint#f2f2ee', .1), .35, 4)
        # gravel trap
        p = sheet(lambda u, v: ((10.12+1.0*u*(.5+.5*math.sin(math.pi*v))**.5)*math.cos(.12+v*(H-.24)), (10.12+1.0*u*(.5+.5*math.sin(math.pi*v))**.5)*math.sin(.12+v*(H-.24)), .03+.05*math.sin(math.pi*u)+.012*math.sin(v*90)*math.sin(u*3)), 6, 60, 'sand#cbb48c', .05)
        for i in range(70):
            a, r = rand(.2, H-.2), rand(10.2, 10.85); rock(.05, .05, .035, (r*math.cos(a), r*math.sin(a), .06), 'stone#b8a888', sub=0)
        # tyre wall strapped with a belt
        for i in range(24):
            a = .1+i*.0597; x, y = 11.45*math.cos(a), 11.45*math.sin(a)
            for k in range(3):
                tyre(.31, .2, .17, 'rubber' if (i//2) % 2 or k != 1 else 'rubber#e8e8e4', seg=14, lite=True, at_=(x+rand(-.012, .012), y+rand(-.012, .012), .1+k*.205), rot=(0, 0, rand(0, 90)))
        for z in (.2, .5):
            tube([(11.12*math.cos(a), 11.12*math.sin(a), z) for a in np.linspace(.09, H-.09, 40)], .05, 'rubber#c8242a', 6, 0, flat=.3) if False else sheet(lambda u, v: (11.115*math.cos(.08+v*(H-.16)), 11.115*math.sin(.08+v*(H-.16)), z-.08+.16*u), 1, 40, 'rubber#c8242a', .02)
        # braking boards
        for i, s in enumerate(('150', '100', '50')):
            a = .2+.52*i; x, y = 2.5*math.cos(a), 2.5*math.sin(a)
            with at(x, y, .0, (0, 0, 0)):
                for q in sides():
                    rod((q*.2, 0, 0), (q*.2, 0, .95), .02, 'steel', seg=8)
                with wall((0, -.03, .78)):
                    plate(.62, .42, .03, 'gloss#f6f6f2', r=.03, screws=.015); extr(rrect(.6, .4, .03, 3), .006, (0, 0, .029), 'gloss#cf2a22', 'xy', b=0, holes=[rrect(.55, .35, .025, 3)])
                sign(s, .2, (0, -.062, .68), 'gloss#141518', t=.008, bold=12)
        # marshal post flag and grass
        for i in range(64):
            a = rand(0, H); r = pick(rand(.3, 2.4), rand(.3, 2.4), rand(11.9, 14)); x, y = r*math.cos(a), r*math.sin(a)
            if x < 11.8 and y < 11.8:
                blades(9, .24, .15, (x, y, 0), 'leaf#8fbe54')


@asset('city', 'tyre-barrier-stack', RT, 'race track safety wall')
def _():
    for i in range(6):
        for j in range(2):
            for k in range(3):
                red = (i % 2 == 0); m = ('rubber#c8242a' if red else 'rubber#ecece8') if k == 1 else 'rubber'
                x, y, z = (i-2.5)*.64+rand(-.012, .012), (j-.5)*.63+rand(-.012, .012), .105+k*.207
                worn(tyre(.318, .205, .175, m, seg=26, at_=(x, y, z), rot=(rand(-1, 1), rand(-1, 1), rand(0, 90))), .4, 7)
                j == 0 and k != 1 and [box(.05, .006, .012, (x-.1+q*.1, y-.3185+.05*abs(q-1)**2*.4, z), 'rubber#4a4a4a', b=0) for q in ()]
    # conveyor belt face, steel straps with ratchets
    o = [(-1.93, -.655), (1.93, -.655), (1.93, .655), (-1.93, .655)]; P = rrect(3.9, 1.33, .32, 8)
    for z in (.13, .5):
        tube([(x, y, z) for x, y in P], .035, 'steel', 6, 0, True, flat=.14)
        for x in (-1.0, 1.1):
            with wall((x, -.67, z)):
                plate(.13, .085, .03, 'gunmetal', r=.01, screws=.008); cyl(.016, .1, (0, 0, .035), 'steel', axis='x', seg=10); box(.09, .02, .012, (.075, 0, .03), 'steel', (0, 18, 0))
    with at(0, -.672, .2):
        rbox(2.6, .03, .24, m='rubber#1b1c1e', r=.012, n=1); [bolt(.012, (x, -.015, z), '-y') for x in np.linspace(-1.22, 1.22, 7) for z in (.03, .21)]
    for i in range(7):
        with at(-.96+i*.32, -.69, .32):
            extr([(-.13, -.08), (-.05, -.08), (.05, 0), (-.05, .08), (-.13, .08), (-.03, 0)], .008, m='gloss#f2c81e', b=0)
    for i in range(9):
        blades(6, .06, .09, (rand(-1.9, 1.9), pick(-.72, .7), 0))
    scatter(14, 1.0, .03, 'stone#9a9488', at_=(0, -.62, 0), ry=.25, sub=1)


@asset('vehicles', 'race-car-formula', RT, 'single seater open wheel')
def _():
    c, w, cf = 'gloss#d01c24', 'gloss#f4f4f2', 'carbon'
    P = lambda y, z, a, u, d: (y, z, a, u, d)
    p = body([(-2.62, .29, .03, .03, .02), (-2.55, .3, .085, .05, .045), (-2.2, .34, .13, .075, .08), (-1.6, .4, .18, .12, .13), (-1.0, .45, .25, .17, .22), (-.45, .47, .31, .2, .29), (.1, .48, .34, .22, .3), (.7, .48, .3, .24, .3), (1.3, .46, .22, .22, .26), (1.85, .42, .13, .14, .17), (2.3, .4, .07, .08, .09)], 64, 40, 'gloss#ffffff', 2.8)
    # livery: white nose flash and side stripe
    q = p.local; p.tint = np.tile(lin('#d01c24'), (len(q), 1))
    def lay(h, k):
        p.tint[k] = lin(h)
    lay('#16181c', q[:, 2] < .27+.02*np.clip(q[:, 1], -2, 1)); lay('#16181c', q[:, 1] < -2.56)
    from scipy.interpolate import PchipInterpolator
    K = np.array([(-2.62, .32, .03), (-2.55, .35, .085), (-2.2, .415, .13), (-1.6, .52, .18), (-1.0, .62, .25), (-.45, .67, .31), (.1, .7, .34)]); hz, hw, hu = PchipInterpolator(K[:, 0], K[:, 1]), PchipInterpolator(K[:, 0], K[:, 2]), PchipInterpolator(K[:, 0], [.03, .05, .075, .12, .17, .2, .22])
    for w0, w1, cc, up in ((.3, .4, w, .005), (.42, .5, 'gloss#16181c', .005), (-.5, -.42, 'gloss#16181c', .005), (-.4, -.3, w, .005)) if False else ((-.36, .36, w, .005), (-.47, -.41, w, .005), (.41, .47, w, .005)):
        sheet(lambda u, v: (lambda y, k: (float(hw(y))*k, y, float(hz(y)-hu(y)+hu(y)*(1-abs(k)**2.8)**(1/2.8))+up))(-2.5+1.72*v, (w0+(w1-w0)*u)*(1-.45*v*(abs(w0) < .4))), 8 if abs(w0) < .4 else 1, 26, cc, .004)
    # engine cover, airbox and fin
    outward(body([(.22, .78, .1, .24, .1), (.3, .78, .135, .27, .2), (.55, .76, .15, .28, .24), (1.0, .7, .13, .2, .24), (1.5, .6, .09, .12, .2), (2.05, .5, .045, .05, .1)], 26, 26, c, 2.4)); 
    lathe([(.105, 0), (.095, .02), (.07, -.04), (0, -.05)], (0, .21, .9), 'black', 22, FACE['-y'])
    extr(spline([(.85, .86), (1.3, .99), (1.95, .98), (2.0, .74), (1.95, .55), (1.2, .7)], 5, True), .014, (0, 0, 0), c, 'yz', b=.004)
    # cockpit rim, seat, wheel, driver
    rm = [(x, y, .665+.05*step(np.array([y]), -.2, .3)[0]) for x, y in circ(.235, 28, 0, -.08, .37)]; tube(rm, .035, 'rubber', 9, 0, True); extr(circ(.235, 24, 0, -.08, .37), .04, (0, 0, .62), 'black', 'xy', b=0)
    with at(0, -.27, .72, (68, 0, 0)):
        extr(rrect(.27, .15, .045, 5), .025, m=cf, plane='xy', b=.006); [tube([(s*.135, -.06, .012), (s*.15, 0, .012), (s*.135, .07, .012)], .018, 'rubber', 8, 4) for s in sides()]; box(.09, .045, .006, (0, .02, .025), 'glow#6ac0ff*.9', b=0); [cyl(.008, .01, (x, y, .023), 'gloss'+k, seg=8) for x, y, k in ((-.08, .035, '#f2c81e'), (.08, .035, '#3ab050'), (-.08, -.03, '#d02020'), (.08, -.03, '#2f7fd8'))]
    p = body([(-.02, .72, .16, .1, .2), (.1, .74, .2, .1, .2), (.22, .74, .15, .07, .2)], 8, 18, w, 2.4)
    [tube([(s*.17, .06, .74), (s*.2, -.1, .69), (s*.14, -.25, .74)], [.055, .05, .035], w, 10, 5) for s in sides()]; [ball(.038, (s*.14, -.255, .745), 'cloth#1a1c20', seg=10, rows=7) for s in sides()]
    h = ball(.145, (0, .02, .89), 'gloss#ffffff', s=(.9, 1.08, 1), seg=34, rows=24); q = h.local; h.tint = np.where((np.abs(q[:, 0]) < .035)[:, None], lin('#d01c24'), np.where((np.abs(q[:, 2]+.05) < .012)[:, None], lin('#f2c81e'), lin('#f4f4f2')))
    sheet(lambda u, v: (.139*math.sin((u-.5)*2.7)*math.cos((v-.4)*.62), .02-.166*math.cos((u-.5)*2.7)*math.cos((v-.4)*.62), .895+.09*(v-.4)), 18, 5, 'gloss#14181f', .006)
    # halo
    tube([(-.28, .36, .8), (-.29, .1, .97), (-.2, -.24, 1.0), (0, -.4, .985), (.2, -.24, 1.0), (.29, .1, .97), (.28, .36, .8)], .027, cf, 12, 6); tube([(0, -.4, .98), (0, -.46, .82), (0, -.52, .66)], [.024, .018, .022], cf, 10, 4, flat=.7)
    # sidepods with undercut and radiator mouths
    for s in sides():
        outward(body([(-.32, .47, .13, .1, .1, .5), (-.2, .46, .2, .13, .15, .53), (.2, .44, .23, .15, .2, .54), (.8, .38, .22, .1, .16, .48), (1.35, .3, .16, .05, .1, .36), (1.8, .26, .07, .03, .06, .24)], 26, 24, c, 3.2)) if s > 0 else body([(-.32, .47, .13, .1, .1, -.5), (-.2, .46, .2, .13, .15, -.53), (.2, .44, .23, .15, .2, -.54), (.8, .38, .22, .1, .16, -.48), (1.35, .3, .16, .05, .1, -.36), (1.8, .26, .07, .03, .06, -.24)], 26, 24, c, 3.2)
        with wall((s*.52, -.335, .47)):
            plate(.27, .17, .02, 'black', r=.06); [box(.24, .006, .012, (0, -.055+i*.027, .016), cf, b=0) for i in range(5)]
        for i in range(5):
            with at(s*.52, .35+i*.11, .575-.02*i, (-8, 0, s*12)):
                rbox(.2, .05, .014, m=cf, r=.006, n=1)
        sign('7', .17, (s*.772, .3, .36), w, (0, 0, s*90), t=.006, bold=12)
        # mirror
        tube([(s*.29, -.42, .66), (s*.42, -.46, .74), (s*.52, -.47, .75)], .011, cf, 8, 4, flat=1.8); rbox(.16, .06, .07, (s*.54, -.48, .72), c, r=.022); box(.13, .004, .045, (s*.54, -.449, .733), 'chrome', b=0)
        # barge boards and floor strakes
        [sheet(lambda u, v, i=i: (s*(.36+.05*i+.05*u), -.72+.05*i+.3*u, .12+(.3-.05*i)*v), 5, 3, cf, .008) for i in range(3)]
        for y, r, wd, x, nm in ((-1.65, .335, .33, .78, 'f'), (1.6, .345, .4, .76, 'r')):
            with node(f"wheel_{nm}{'l' if s > 0 else 'r'}", s*x, y, r):
                with at(rot=FACE['x' if s > 0 else '-x']):
                    tyre(r, wd, r*.64, seg=52); rim(r*.63, wd*.86, 7, 'gunmetal', 'gloss#d01c24', 'chrome'); [torus(r*k, .006, (0, 0, wd*.503), 'gloss#f2c81e', seg=48, seg2=4) for k in (.79, .85)]
                    cyl(r*.42, .03, (0, 0, -wd*.12), 'steel', seg=28); cyl(r*.5, .1, (0, 0, -wd*.52), cf, seg=24)
            q = -1 if y < 0 else 1
            for z, z2 in ((.24, .3), (.46, .52)):
                for d in (-.3, .28):
                    tube([(s*(x-wd*.45), y+.02*d, z), (s*.13, y+d, z2)], .014, cf, 8, 0, flat=2.2)
            rod((s*(x-wd*.45), y-.1, .33), (s*.13, y-.16, .4), .01, 'steel', seg=8); rod((s*(x-wd*.45), y+.04, .2), (s*.12, y+.02, .52), .012, cf, seg=8)
    # floor, plank, diffuser
    fl = [(.18, -.9), (.45, -.5), (.72, -.15), (.76, .9), (.52, 1.25), (.5, 2.1)]; extr(np.array(fl+[(-x, y) for x, y in fl[::-1]]), .022, (0, 0, .09), cf, 'xy', b=.005); rbox(.24, 2.8, .03, (0, .4, .06), 'walnut', r=.006, n=1)
    [extr([(1.7, .1), (2.3, .1), (2.35, .33), (2.2, .32)], .01, (x, 0, 0), cf, 'yz', b=0) for x in (-.4, -.24, -.08, .08, .24, .4)]; sheet(lambda u, v: ((u-.5)*.94, 1.75+.6*v, .11+.24*v*v), 2, 6, cf, .012)
    # front wing: three cambered elements between curled endplates
    for i, (y, z, ch, a, m) in enumerate(((-2.68, .1, .26, 5, cf), (-2.5, .14, .17, 17, c), (-2.38, .185, .13, 28, w))):
        def wing(u, v, i=i, y=y, z=z, ch=ch, a=a):
            x = (u-.5)*1.74; k = abs(x)/.87; g = 1-.25*k*(i > 0); t = math.radians(a+6*k); d = (v-.35)*ch*g
            return x, y+d*math.cos(t)+.1*k*k, z+d*math.sin(t)-.02*math.sin(math.pi*v)+.03*k**3*(i == 0)+(.04*(1-k)**4 if i == 0 else 0)
        sheet(wing, 26, 7, m, .012)
    for s in sides():
        sheet(lambda u, v: (s*(.875+.03*math.sin(u*2.5)*(1-v)), -2.82+.52*u, .06+(.13+.12*u)*v), 8, 3, c, .012); tube([(s*.09, -2.45, .3), (s*.1, -2.5, .17)], .018, cf, 8, 0, flat=2.4); [sheet(lambda u, v, k=k: (s*(.62+.09*k+.02*v), -2.62+.2*u, .13+.09*v*(1-.5*u)), 4, 2, cf, .007) for k in range(2)]
    # rear wing and pylon
    for y, z, ch, a, m in ((2.12, .92, .3, 9, w), (2.36, 1.02, .16, 34, c), (2.2, .52, .16, 16, cf)):
        def wing(u, v):
            t = math.radians(a); d = (v-.4)*ch; return (u-.5)*.98, y+d*math.cos(t), z+d*math.sin(t)-.025*math.sin(math.pi*v)-.02*math.cos((u-.5)*3)
        sheet(wing, 12, 7, m, .014)
    for s in sides():
        extr(spline([(1.92, .8), (2.0, 1.08), (2.45, 1.12), (2.5, .85), (2.36, .5), (2.05, .45)], 4, True), .016, (s*.5, 0, 0), c, 'yz', b=.004); [box(.018, .16, .008, (s*.5, 2.3, .62+i*.05), 'black', b=0) for i in range(3)]
    tube([(0, 1.95, .45), (0, 2.08, .7), (0, 2.12, .93)], .022, cf, 9, 4, flat=2); rbox(.09, .04, .13, (0, 2.37, .4), 'glow#ff2412*1.4', r=.012, n=1); lathe([(.045, 0), (.05, .16), (.04, .16), (.035, .02), (0, .02)], (0, 2.2, .46), 'steel', 20, FACE['y'])
    rod((0, -.95, .6), (.0, -.95, .86), .004, 'black', seg=5); rbox(.035, .1, .045, (0, .4, 1.05), 'plastic#f2c81e', r=.012); sign('7', .24, (0, -1.72, .512), w if False else 'gloss#16181c', (-78, 0, 0), t=.006, bold=12)


@asset('vehicles', 'kart-go-racing', RT, 'go-kart small')
def _():
    c, st = 'gloss#2272d0', 'steel'
    for r_, pts in ((.021, [(-.32, -.72, .12), (.32, -.72, .12), (.42, -.2, .12), (.36, .3, .12), (.36, .72, .12), (-.36, .72, .12), (-.36, .3, .12), (-.42, -.2, .12)]),):
        tube(pts, r_, 'gloss#1a1c20', 10, 4, True)
    [rod((-.4, y, .12), (.4, y, .12), .018, 'gloss#1a1c20', seg=9) for y in (-.35, .15)]; rbox(.6, 1.0, .012, (0, -.22, .083), 'carbon', r=.005, n=1); [bolt(.012, (x*.26, y, .095), 'z') for x in sides() for y in (-.62, -.22, .18)]
    # nose, front panel and pods in moulded plastic
    p = body([(-1.12, .17, .3, .05, .06), (-1.06, .17, .43, .07, .09), (-.94, .17, .43, .08, .08), (-.84, .16, .36, .05, .04)], 14, 34, 'gloss#ffffff', 3.4); p.tint = np.tile(lin('#2272d0'), (len(p.V), 1))
    sheet(lambda u, v: ((u-.5)*(.3+.06*(1-v)), -.6-.05*v+.05*(2*u-1)**2, .2+.36*v), 8, 8, 'gloss#f4f4f2', .012); sign('3', .19, (0, -.672, .31), 'gloss#16181c', (-8, 0, 0), t=.006, bold=14)
    extr(rrect(.2, .11, .02, 4), .012, (0, -1.112, .172), 'gloss#f4f4f2', b=.003); sign('3', .08, (0, -1.126, .132), 'gloss#16181c', t=.005, bold=14)
    for s in sides():
        p = body([(-.44, .16, .035, .05, .05, s*.53), (-.38, .165, .09, .09, .07, s*.53), (0, .165, .1, .085, .075, s*.53), (.32, .165, .09, .1, .07, s*.53), (.37, .165, .035, .06, .05, s*.53)], 18, 22, 'gloss#ffffff', 3.2); p.tint = np.tile(lin('#2272d0'), (len(p.V), 1)); sign('3', .11, (s*.632, -.05, .115), 'gloss#f4f4f2', (0, 0, s*90), t=.012, bold=14); box(.012, .3, .012, (s*.626, .17, .163), 'gloss#f2c81e', b=.004)
        [rod((s*.38, y, .12), (s*.5, y, .14), .012, st, seg=8) for y in (-.25, .2)]
        for y, r, wd, nm in ((-.68, .13, .14, 'f'), (.55, .145, .2, 'r')):
            with node(f"wheel_{nm}{'l' if s > 0 else 'r'}", s*.54, y, r):
                with at(rot=FACE['x' if s > 0 else '-x']):
                    tyre(r, wd, r*.52, seg=38, groove=0); rim(r*.52, wd*.86, 5, 'gold', 'steel', 'gold'); torus(r*.73, .0035, (0, 0, wd*.507), 'gloss#f2c81e', seg=32, seg2=4)
        # steering knuckle and tie rods
        cyl(.018, .1, (s*.4, -.68, .09), 'gunmetal', seg=12); rod((s*.4, -.68, .13), (s*.47, -.68, .13), .013, st, seg=10); rod((s*.39, -.6, .14), (s*.03, -.54, .15), .007, st, seg=8); [ball(.012, k, 'chrome', seg=9, rows=6) for k in ((s*.39, -.6, .14), (s*.03, -.54, .15))]
        # pedal
        with at(s*.2, -.72, .11, (18, 0, 0)):
            tube([(0, 0, 0), (0, 0, .14), (0, -.01, .17)], .008, 'chrome', 8, 3); rbox(.07, .012, .08, (0, .004, .1), 'gloss#d02a24' if s > 0 else st, r=.004, n=1)
    rod((-.46, .55, .145), (.46, .55, .145), .018, 'chrome', seg=14); [lathe([(.018, -.03), (.045, -.03), (.045, .03), (.018, .03)], (x, .55, .145), 'gunmetal', 16, (0, 90, 0)) for x in (-.3, .3)]; cyl(.085, .008, (-.2, .55, .145), st, axis='x', seg=28); rbox(.05, .07, .05, (-.2, .47, .16), 'gloss#d02a24', r=.01)
    # bucket seat: padded shell
    def seat(u, v):
        a = (u-.5)*2; t = v*2.05; y, z = (-.16+.3*min(t, 1)-.02*math.sin(t*2), .135+.0*t) if t < 1 else (.14+.13*(t-1)**1.0+.03*math.sin((t-1)*2), .135+.46*(t-1))
        wd = .19+.02*math.sin(t*1.6)-.05*max(0, t-1.5); e = abs(a)**3; return a*wd, y-(.11*e if t > 1 else .0)*min(1, (t-1)*2+.0001 if t > 1 else 0), z+.13*e*(1.15-min(t, 1.15))+.05*e*(t < 1.15)
    sheet(seat, 16, 22, 'gloss#1a1c21', .016); 
    for s in sides():
        rod((s*.19, .2, .32), (s*.33, .3, .13), .011, st, seg=8)
    for a, b in ((-.1, .0), (.1, .0)):
        with at(a, .135, .3, (-14, 0, 0)):
            rbox(.12, .025, .2, m='leather#2a2d33', r=.012, puff=.006, nd=4)
    # wheel, column
    with at(0, -.3, .5, (52, 0, 0)):
        extr(spline([(-.13, .02), (-.1, .085), (0, .1), (.1, .085), (.13, .02), (.115, -.06), (.05, -.08), (-.05, -.08), (-.115, -.06)], 1, True), .001, m='black', plane='xy', b=0) if False else None
        tube([(.13*math.cos(t), .115*math.sin(t)*(.72 if math.sin(t) < 0 else 1), 0) for t in np.linspace(0, TAU, 36, endpoint=False)], .0145, 'leather#1c1d20', 9, 0, True); [beam((0, -.0, 0), (.12*math.cos(a), .085*math.sin(a), 0), .028, .006, 'steel', (0, 0, 1)) for a in (.35, 2.79, 4.71)]; lathe([(.03, -.008), (.03, .012), (.02, .02), (0, .02)], m=c, seg=18); rbox(.08, .035, .02, (0, .055, .005), 'plastic#16181c', r=.006); box(.06, .022, .002, (0, .055, .025), 'glow#8ad0a0*.8', b=0)
    rod((0, -.3, .5), (0, -.56, .14), .011, 'chrome', seg=10); [rod((s*.03, -.42, .33), (s*.16, -.6, .12), .01, 'gloss#1a1c20', seg=8) for s in sides()]
    # engine: finned barrel, head, exhaust, carburettor, chain guard
    with at(.27, .38, .135):
        rbox(.17, .19, .11, m='gunmetal', r=.022); [rbox(.18-.02*(i == 7), .17-.02*(i == 7), .009, (0, -.01, .12+i*.0165), 'steel', r=.004, n=1) for i in range(8)]; rbox(.09, .09, .13, (0, -.01, .115), 'gunmetal', r=.01, n=1); rbox(.12, .12, .03, (0, -.01, .252), c, r=.01); cyl(.012, .04, (0, -.01, .28), 'white', seg=10); hose([(0, -.01, .315), (.02, .08, .33), (.03, .13, .2), (.02, .1, .06)], .006, 'rubber#c8242a', ends=None, seg=7)
        tube([(.02, .08, .16), (.05, .15, .2), (.08, .27, .19), (.05, .37, .17), (-.1, .4, .17), (-.25, .4, .17)], [.02, .022, .032, .045, .046, .026], 'chrome', 14, 5); lathe([(.014, 0), (.02, .05), (.014, .05)], (-.27, .4, .17), 'steel', 12, (0, -90, 0)); lathe([(0, 0), (.035, 0), (.045, .03), (.045, .1), (.03, .12), (0, .12)], (0, -.1, .15), 'rubber', 18, FACE['-y'], flute=(18, .05)); cyl(.055, .02, (-.09, .0, .055), st, axis='x', seg=20)
    with at(-.24, .3, .13):
        rbox(.15, .24, .2, m='plastic#eceadf', r=.03); cyl(.024, .025, (.0, 0, .2), 'plastic#d02a24', seg=14)
    # bumpers
    tube([(-.5, .62, .13), (-.52, .76, .15), (-.44, .8, .15), (.44, .8, .15), (.52, .76, .15), (.5, .62, .13)], .03, c, 12, 5); [rod((s*.33, .7, .12), (s*.33, .8, .15), .015, st, seg=8) for s in sides()]; tube([(-.34, -.8, .1), (-.3, -.96, .1), (.3, -.96, .1), (.34, -.8, .1)], .012, 'chrome', 8, 4)


@asset('city', 'grandstand-race-seats', RT+' football-soccer team-sports-sim', 'stadium audience tribune')
def _():
    thrift(1.5)
    for i in range(7):
        p = rbox(9, .85, .4*(i+1), (0, -2.6+i*.85, 0), 'concrete', r=.02, n=1); worn(p, .3, .9, .9)
        box(9, .07, .012, (0, -2.985+i*.85, .4*(i+1)-.002), 'paint#f0c020', b=0) if i else None
        for j in range(17):
            if abs(j-8) < 1:
                continue
            with at(-4.1+j*.512, -2.5+i*.85, .4*(i+1)):
                c = 'plastic'+('#cc2a24' if (i*3+j) % 7 else '#f0f0ec'); up = (i*5+j*3) % 11 == 0
                sheet(lambda u, v: ((u-.5)*.43, -.19+.36*v if not up else .13-.03*v, .33+.03*(2*u-1)**2-.025*math.sin(v*3) if not up else .3+.36*v), 3, 3, c, .022)
                sheet(lambda u, v: ((u-.5)*(.43-.05*v), .2+.07*v-.05*(2*u-1)**2, .36+.38*v), 4, 3, c, .02)
                tube([(0, .12, 0), (0, .1, .3)], .025, 'gunmetal', 6, 0); box(.3, .06, .03, (0, .1, .3), 'gunmetal', b=0)
    # stair treads in the aisle
    for i in range(7):
        rbox(.92, .4, .2, (0, -2.83+i*.85-.4, .4*i), 'concrete', r=.015, n=1) if i else rbox(.92, .4, .2, (0, -3.22, 0), 'concrete', r=.015, n=1); 
        for s in sides():
            rod((s*.5, -2.6+i*.85, .4*(i+1)), (s*.5, -2.6+i*.85, .4*(i+1)+.9), .018, 'steel', seg=7)
    [tube([(s*.5, -2.6, 1.3), (s*.5, 2.5, 3.7)], .022, 'steel', 8, 0) for s in sides()]
    # steel roof frames: tapered cantilevers and purlins
    for x in (-4.3, -1.45, 1.45, 4.3):
        for d in (-.09, .09):
            extr([(3.2, 0), (3.46, 0), (3.5, 5.4), (3.1, 5.4)], .03, (x+d, 0, 0), 'steel', 'yz', b=.004)
        rbox(.15, .34, .03, (x, 3.33, 0), 'gunmetal', r=.01, n=1); extr([(3.6, 5.3), (3.1, 5.1), (-3.2, 5.98), (-3.2, 6.12), (3.6, 5.62)], .07, (x, 0, 0), 'steel', 'yz', b=.008, holes=[circ(.09, 12, 2.6-1.0*i, 5.44+.088*i, .09) for i in range(4)])
        rod((x, 3.35, 3.6), (x, 1.2, 5.45), .045, 'steel', seg=9)
    for i in range(6):
        y = 3.2-i*1.24; beam((-4.8, y, 5.66+.093*(3.6-y)), (4.8, y, 5.66+.093*(3.6-y)), .07, .1, 'steel')
    V = lambda u, v: ((u-.5)*9.6, 3.7-7.1*v, 5.74+.66*v+.035*(1 if int(u*96) % 2 else -1)); worn(sheet(V, 96, 5, 'paint#e4e8ea', .02), .3, .8)
    with wall((0, -3.45, 6.36)):
        plate(9.7, .5, .06, 'gloss#cc2a24', r=.03)
    sign('GRAND STAND', .3, (0, -3.52, 6.21), 'gloss#f6f6f2', t=.02, bold=12); [lathe([(.09, 0), (.14, .16), (.13, .16), (.08, .02), (0, .02)], (x, -3.2, 5.95), 'gunmetal', 14, (115, 0, 0)) for x in (-3.5, -1.2, 1.2, 3.5)]; [ball(.1, (x, -3.27, 5.9), 'glow#fff4d8*1.4', s=(1, .5, 1), seg=10, rows=6) for x in (-3.5, -1.2, 1.2, 3.5)]
    # front barrier with glass panels
    for i in range(10):
        x = -4.4+i*.978
        if abs(x) > .4:
            rod((x, -3.0, .4), (x, -3.0, 1.35), .025, 'steel', seg=8)
    for s in sides():
        tube([(s*4.4, -3.0, 1.35), (s*.5, -3.0, 1.35)], .03, 'steel', 9, 0); [box(.9, .015, .78, (s*(.98+k*.978), -3.0, .5), 'glass', b=0) for k in range(4)]
        ladder((s*4.62, 3.1, 2.0), (s*4.62, 3.1, 2.1), .1, 1, .01) if False else None
        tube([(s*4.47, -2.95, .4), (s*4.47, -2.95, 1.35), (s*4.47, 3.2, 4.2), (s*4.47, 3.2, 2.8)], .025, 'steel', 8, 0); [rod((s*4.47, -2.95+k*1.02, .4+.45*k), (s*4.47, -2.95+k*1.02, 1.35+.473*k), .016, 'steel', seg=6) for k in range(1, 6)]
    for i in range(5):
        x = -3.6+i*1.8; c = ('#cc2a24', '#f0c020', '#2f7fd8', '#f0f0ec', '#3fa050')[i]
        rod((x, -3.45, 6.55), (x, -3.45, 7.55), .018, 'steel', seg=8); ball(.03, (x, -3.45, 7.56), 'gold', seg=8, rows=6); sheet(lambda u, v: (x+.62*u, -3.45+.07*u*math.sin(u*8+i), 7.12+.38*v-.05*u*u), 10, 3, 'cloth'+c, .01)


@asset('city', 'pit-stop-garage', RT, 'race mechanic workshop')
def _():
    thrift(1.5); red = 'gloss#c8242a'
    worn(rbox(6, 5, .12, m='concrete#8a8d92', r=.02, n=1), .3, 1.2, edge=.6); wl = 'paint#e6e8ea'
    rbox(6, .15, 3.2, (0, 2.42, .1), wl, r=.01, n=1); [rbox(.15, 5, 3.2, (s*2.92, 0, .1), wl, r=.01, n=1) for s in sides()]; [rbox(.03, 4.6, .5, (s*2.84, 0, .12), red, r=.008, n=1) for s in sides()]; rbox(5.6, .03, .5, (0, 2.34, .12), red, r=.008, n=1)
    rbox(6.2, 5.4, .22, (0, -.1, 3.3), 'gunmetal', r=.03, n=1); [rbox(.12, 5.2, .1, (x, -.1, 3.5), 'steel', r=.01, n=1) for x in (-2, -.7, .7, 2)]
    rbox(1.3, .9, .45, (1.6, 1.0, 3.55), 'steel', r=.03); 
    with wall((1.6, .55, 3.77)):
        vent(1.0, .32, 6)
    # header sign and roller door drum
    with wall((0, -2.6, 3.05)):
        plate(6.1, .8, .14, red, r=.04, b=.02); extr(rrect(6.0, .7, .03, 3), .012, (0, 0, .138), 'gloss#f4f4f2', 'xy', b=0, holes=[rrect(5.94, .64, .025, 3)])
        for s in sides():
            for i in range(8):
                for j in range(4):
                    box(.13, .13, .01, (s*(1.75+i*.13), -.195+j*.13, .143), 'gloss#f4f4f2' if (i+j) % 2 else 'gloss#141518', b=0)
    sign('PIT 1', .42, (0, -2.75, 2.85), 'gloss#f6f6f2', t=.03, bold=14)
    for i in range(5):
        rbox(5.5, .03, .085, (0, -2.45, 2.62-i*.09+.0), 'steel', r=.01, n=1)
    for s in sides():
        rbox(.1, .12, 2.6, (s*2.8, -2.47, .12), 'gunmetal', r=.01, n=1)
        for k in range(6):
            box(.17, .02, .17, (s*2.92, -2.505, .14+k*.34), 'paint#f0c020', b=0); box(.17, .02, .17, (s*2.92, -2.505, .31+k*.34), 'black', b=0)
        # wall lamps
        with at(s*2.92, -2.55, 2.45):
            lathe([(.06, 0), (.1, -.14), (.09, -.14), (.05, -.01), (0, -.01)], m='gunmetal', seg=14); ball(.05, (0, 0, -.1), 'glow#fff2d0*1.5', seg=9, rows=6)
    # tool chests
    for i in range(3):
        x = -1.6+i*1.05
        rbox(1.0, .5, .92, (x, 2.02, .14), red, r=.02)
        for k in range(6):
            h = .11 if k < 4 else .17; z = .92-.13*k-(.065*(k == 5)) if k < 4 else (.29 if k == 4 else .17); z = .93-.125*k if k < 5 else .18; h = .11 if k < 5 else .22
            with wall((x, 1.77, z+h/2-(.0))):
                plate(.92, h, .02, 'gloss#a81c22', r=.01); rbox(.7, .02, .03, (0, h*.28, .017), 'chrome', r=.006, n=1)
        [lathe([(.05, -.02), (.05, .02), (0, .02), (0, -.02)][::-1], (x+q*.4, 1.86, .09), 'rubber', 12, (0, 90, 0)) for q in sides()]
    rbox(3.25, .56, .05, (-.55, 2.02, 1.06), 'steel', r=.012, n=1)
    # peg board with hand tools
    with wall((-1.15, 2.33, 1.72)):
        plate(2.3, .95, .02, 'plastic#3a4048', r=.02)
        for i in range(8):
            x, L = -1.0+i*.13, .2+.035*i
            extr(rrect(.022, L, .008, 3, x, .3-L/2), .012, (0, 0, .03), 'chrome', 'xy', b=.003); [torus(.022, .009, (x, y, .036), 'chrome', seg=12, seg2=6) for y in (.32, .29-L)]
        for i in range(4):
            x = .2+i*.12; cyl(.016, .13, (x, .2, .045), 'plastic'+('#d02a24', '#f0c020', '#2f7fd8', '#d02a24')[i], axis='y', seg=9) ; rod((x, .2, .045), (x, -.05, .045), .006, 'chrome', seg=6)
        with at(.85, .1, .05):
            rod((0, .22, 0), (0, -.25, 0), .016, 'oak', seg=8); rbox(.2, .08, .06, (0, .22, 0), 'steel', c=True, r=.012)
        with at(-.4, -.33, .05):
            rod((-.4, 0, 0), (.5, 0, 0), .014, 'chrome', seg=8); cyl(.024, .16, (.42, 0, 0), 'plastic#d02a24', axis='x', seg=10); cyl(.03, .05, (-.42, 0, 0), 'gunmetal', axis='z', seg=10)
    # telemetry screens on the bench
    for i, x in enumerate((.35, .92)):
        with at(x, 1.98, 1.11, (0, 0, 12-24*i)):
            rbox(.22, .16, .015, m='gunmetal', r=.006, n=1); rod((0, .03, 0), (0, .05, .2), .015, 'gunmetal', seg=8); rbox(.52, .03, .32, (0, .03, .12), 'plastic#141518', r=.01); box(.48, .004, .28, (0, .013, .14), 'glow#123048*1.2', b=0)
            for k in range(3):
                t = np.linspace(0, 1, 18); tube(np.c_[-.22+.44*t, t*0+.009, .2+.075*k+.025*np.sin(t*(14+5*k)+k)*np.sin(t*5+i)], .003, 'glow'+('#ff5a4a', '#5affa0', '#ffd84a')[k], 4, 0)
    # tyre rack
    for x in (1.9, 2.55):
        pass
    for i in range(3):
        for k in range(3):
            with at(2.35, 1.7-i*.76, .27+k*.25):
                tyre(.33, .24, .2, seg=26); 
                if k == 2:
                    rim(.2, .2, 6, 'gunmetal', red); torus(.26, .006, (0, 0, .123), 'gloss'+('#d02a24', '#f0c020', '#f4f4f2')[i], seg=26, seg2=4)
    # drum, trolley jack, wheel guns, hoses
    with at(-2.4, .9, .12):
        lathe([(0, 0), (.3, 0), (.3, .03), (.285, .04), (.285, .3), (.3, .32), (.285, .34), (.285, .62), (.3, .64), (.285, .66), (.285, .9), (.3, .92), (.3, .95), (.28, .95), (.28, .925), (0, .925)], m='paint#2468b8', seg=28); cyl(.04, .03, (.14, 0, .925), 'steel', seg=10)
    with at(-1.7, -.9, .13, (0, 0, 24)):
        [extr([(-.45, .02), (.4, .02), (.45, .1), (.2, .16), (-.4, .1)], .025, (s*.13, 0, 0), red, 'yz', b=.006) for s in sides()]; rbox(.24, .3, .1, (0, .25, .05), red, r=.02); cyl(.07, .04, (0, -.38, .12), 'gunmetal', seg=16); tube([(0, .4, .12), (0, .6, .45), (0, .9, 1.0)], .018, 'chrome', 8, 0); rod((-.12, .9, 1.0), (.12, .9, 1.0), .02, 'rubber', seg=8); [cyl(.05, .04, (s*.17, y, .05), 'steel', axis='x', seg=12) for s in sides() for y in (-.38, .33)]
    for s in sides():
        with at(s*1.2, -1.5, 0):
            tube([(s*1.55, 1.1, 2.4), (s*1.5, 0, 2.2), (s*1.4, -.2, 1.0), (s*1.0, -.1, .16), (s*.4, .2, .15), (s*.1, -.1, .15)], .018, 'rubber'+('#d02a24', '#2f7fd8')[s > 0], 7, 6); rbox(.09, .22, .1, (s*.06, -.2, .13), 'gunmetal', r=.02); rbox(.06, .07, .16, (s*.06+.1, -.14, .13), 'plastic#141518', (0, 90, 0), r=.015); cyl(.035, .08, (s*.06, -.34, .18), 'chrome', axis='y', seg=12)
    for y in (-1.5, -.2, 1.1):
        rbox(1.9, .22, .05, (0, y, 3.24), 'gunmetal', r=.01, n=1); box(1.8, .15, .02, (0, y, 3.23), 'glow#f4f8ff*1.5', b=0)
    for a, b in (((-1.5, -2.2), (1.5, -2.2)), ((-1.5, -2.2), (-1.5, 1.2)), ((1.5, -2.2), (1.5, 1.2))):
        worn(beam((*a, .122), (*b, .122), .09, .008, 'paint#f0c020'), .4, 2)


@asset('city', 'podium-winners', RT+' team-sports-sim party-minigames', 'trophy ceremony stage')
def _():
    for x, h, c, n in ((0, .9, 'gold', '1'), (-1.15, .62, 'silver', '2'), (1.15, .42, 'bronze', '3')):
        rbox(1.12, 1.02, h-.05, (x, 0, 0), 'gloss#f2f2f0', r=.025); rbox(1.16, 1.06, .06, (x, 0, h-.055), c, r=.018); rbox(1.0, .9, .012, (x, 0, h), 'cloth#a81e28', r=.005, n=1); rbox(1.17, 1.07, .05, (x, 0, .0), 'gunmetal', r=.012, n=1)
        s = min(.36, h*.58); z = (h-.05)*.52
        with wall((x, -.51, z)):
            lathe([(s*.78, 0), (s*.78, .02), (s*.74, .03), (s*.7, .018), (0, .018)], m=c, seg=40)
        sign(n, s*.92, (x, -.53, z-s*.46), 'gloss#1d2c50', t=.025, bold=16)
    # curved backdrop on a truss
    f = lambda u, v: ((u-.5)*4.1, .95-.18*(2*u-1)**2*0+.0, .06+2.2*v)
    p = rbox(4.1, .06, 2.2, (0, .92, .05), 'gloss#ffffff', r=.02, nd=(26, 1, 14)); q = p.local; d = np.hypot(q[:, 0], (q[:, 2]-.9)); p.tint = mix('#2a5cb4', '#0f2450', d/2.2+.18*(np.sin(np.arctan2(q[:, 0], q[:, 2]-.6)*14) > 0))
    [rbox(.09, .12, 2.32, (s*2.09, .92, 0), 'steel', r=.02) for s in sides()]; rbox(4.27, .12, .09, (0, .92, 2.26), 'steel', r=.02); [beam((s*1.6, 1.0, 1.8), (s*1.6, 1.75, .04), .05, .05, 'steel') for s in sides()]; [rbox(.5, .9, .04, (s*1.6, 1.35, 0), 'gunmetal', r=.01, n=1) for s in sides()]
    sign('WINNERS', .36, (0, .885, 1.72), 'gold', t=.05, bold=14); [extr(star(5, .1, .042), .03, (x, .875, 1.9), 'gold', b=.006) for x in (-1.72, 1.72)]
    for s in sides():       # laurel branches
        for i in range(11):
            t = i/10; a = -1.35+2.0*t; x, z = s*(.62*math.cos(a)+.12), 1.2+.5*math.sin(a)*.9
            [leaf(.17, .07, (x, .87, z), 'gold', (90, -(math.degrees(a)+90+q*32) if s > 0 else (math.degrees(a)+90+q*32)-180, 0), t=.006, droop=.1, n=5) for q in sides()]
    for i in range(9):
        x = -1.8+i*.45; lathe([(.05, 0), (.075, .1), (.065, .1), (.045, .015), (0, .015)], (x, .8, 2.27), 'gunmetal', 14, (105, 0, 0)); ball(.055, (x, .72, 2.25), 'glow#fff2cc*1.5', s=(1, .5, 1), seg=10, rows=6)
    # trophy
    with at(0, .05, .915):
        lathe([(0, 0), (.11, 0), (.11, .05), (.1, .06), (.1, .12), (0, .12)], m='gloss#15171b', seg=32); box(.09, .008, .035, (0, -.101, .07), 'gold')
        lathe([(0, .12), (.075, .12), (.08, .135), (.03, .165), (.022, .2), (.038, .225), (.022, .25), (.035, .27), (.1, .33), (.135, .44), (.15, .56), (.16, .565), (.155, .575), (.145, .565), (.128, .44), (.09, .34), (0, .3)], m='gold', seg=48, sm=2, flute=(16, .018)); torus(.137, .006, (0, 0, .45), 'gold', seg=40, seg2=6)
        for s in sides():
            tube([(s*.13, 0, .52), (s*.2, 0, .56), (s*.24, 0, .48), (s*.19, 0, .38), (s*.1, 0, .345)], [.012, .013, .014, .012, .009], 'gold', 10, 6); ball(.016, (s*.215, 0, .555), 'gold', seg=10, rows=7)
        extr(star(5, .045, .019), .012, (0, -.142, .47), 'gold', b=.003)
    for x, z, m in ((-1.15, .635, 'silver'), (1.15, .435, 'bronze')):      # medals on cushions
        with at(x, -.05, z, (0, 0, x*8)):
            rbox(.36, .3, .07, m='cloth#28386a', r=.034, puff=.025, nd=8); lathe([(0, 0), (.06, 0), (.065, .005), (.06, .011), (.05, .008), (0, .01)], (0, -.03, .096), m, 28); extr(star(5, .03, .013), .004, (0, -.03, .105), m, 'xy', b=.001); [tube([(s*.01, .03, .098), (s*.05, .1, .1), (s*.1, .15, .08), (s*.13, .18, .02)], .014, 'cloth#c8242a', 6, 4, flat=.18) for s in sides()]
    # champagne
    with at(.33, -.3, .912):
        lathe([(0, 0), (.042, 0), (.045, .01), (.045, .16), (.035, .21), (.016, .26), (.015, .31), (0, .31)], m='gem#1f5a30', seg=24, sm=1); lathe([(.024, .235), (.0175, .262), (.0175, .315), (.012, .33), (0, .333)], m='gold', seg=20); lathe([(.0462, .06), (.0462, .13)], m='gold', seg=24)
    for i in range(70):
        x, y = rand(-1.9, 1.9), rand(-1.1, .75); z = .92 if abs(x) < .52 and abs(y) < .45 else (.64 if -1.6 < x < -.63 and abs(y) < .45 else (.44 if .63 < x < 1.6 and abs(y) < .45 else .008))
        if abs(y) > .46 and abs(y) < .6:
            continue
        a, k = rand(0, TAU), rand(-.9, .9); sheet(lambda u, v: (x+(u-.5)*.06*math.cos(a)-(v-.5)*.028*math.sin(a), y+(u-.5)*.06*math.sin(a)+(v-.5)*.028*math.cos(a), z+.012*abs(k)+.012*k*(u-.5)*2*(u-.5)), 3, 1, 'leaf'+('#e84a4a', '#f0c83a', '#4a9ae8', '#5ac05a')[i % 4], 0)


@asset('city', 'boost-pad-arrow', RT+' anti-gravity-racer car-soccer', 'speed track power-up')
def _():
    thrift(.8); extr(rrect(2.0, 2.6, .22, 8), .075, m='gunmetal', plane='xy', b=.028); extr(rrect(1.84, 2.44, .17, 8), .02, (0, 0, .072), 'steel', 'xy', b=.008, holes=[rrect(1.6, 2.24, .13, 8)]); extr(rrect(1.62, 2.26, .13, 6), .018, (0, 0, .062), 'gloss#0e141c', 'xy', b=0)
    # hex grid under the arrows
    for i in range(7):
        for j in range(11):
            x, y = -.63+i*.21, -1.0+j*.2+(.1 if i % 2 else 0)
            if abs(y) < 1.02:
                extr(circ(.105, 6, x, y), .006, (0, 0, .079), 'gunmetal', 'xy', b=.002)
    for i in range(3):
        y = .78-i*.72; m = ('glow#ff6a10*1.7', 'glow#ff9a20*1.6', 'glow#ffd24a*1.4')[i]
        ch = lambda e: [(-.68-e, y+.2-e*.6), (0, y-.42-e*1.4), (.68+e, y+.2-e*.6), (.68+e, y+.45+e), (0, y-.15+e*1.1), (-.68-e, y+.45+e)]
        extr(ch(.03), .03, (0, 0, .08), 'gunmetal', 'xy', b=.008); extr(ch(-.012), .02, (0, 0, .1), m, 'xy', b=.006)
        for s in sides():
            tube([(s*.05, y-.42+.12, .121), (s*.62, y+.2, .121)], .006, 'glow#fff6d8*1.8', 5, 0)
    for s in sides():
        rbox(.13, 2.2, .11, (s*.91, 0, .05), 'gunmetal', r=.03); rbox(.05, 2.05, .02, (s*.91, 0, .15), 'glow#ff8a1a*1.7', r=.009)
        for k in range(7):
            rbox(.15, .05, .125, (s*.91, -.96+k*.32, .05), 'steel', r=.015, n=1)
        for q in sides():
            with at(s*.86, q*1.16, .07):
                lathe([(.075, 0), (.075, .025), (.065, .035), (.045, .035), (.04, .02), (0, .02)], m='steel', seg=22); bolt(.026, (0, 0, .018), 'z')
        tube([(s*1.0, -.7, .04), (s*1.05, -.4, .035), (s*1.05, .4, .035), (s*1.0, .7, .04)], .022, 'rubber', 9, 5)
        with wall((s*.45, -1.3, .04)):
            vent(.5, .04, 3)
    with wall((0, -1.3, .035)):
        plate(.26, .04, .012, 'gloss#f0c020', r=.006)
    [rbox(.22, .035, .03, (x, 1.29, .025), 'glow#ff5a10*1.6', r=.01, n=1) for x in (-.6, -.3, 0, .3, .6)]


@asset('city', 'track-loop-ramp', RT+' skate-and-extreme-sports speed-platformer physics-driving', 'stunt jump toy loop')
def _():
    R, w = 2.4, 1.3; c, bl = 'gloss#ef7a1a', 'gloss#2464c8'
    P = [(-1.0, 5.0-t*5.0, .1) for t in np.linspace(0, 1, 10)][:-1]+[(-1.0+2.0*t/TAU, -R*math.sin(t), .1+R*(1-math.cos(t))) for t in np.linspace(0, TAU, 64)]+[(1.0, -t*5.0, .1) for t in np.linspace(.12, 1, 9)]
    P = np.array(P); n = len(P); T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; X = np.tile([1., 0, 0], (n, 1)); N = np.cross(X, T); N /= np.linalg.norm(N, axis=1)[:, None]; N = np.where((np.arange(n) < 9)[:, None], np.array([0, 0, 1.])*np.sign(1), N)
    N[:9] = -N[12] if False else N[:9]
    # keep the normal on the driving side: up on the flat, inwards on the loop
    C = np.array([0, 0, .1+R]); inn = C-P*[0, 1, 1]; inn[:9] = [0, 0, 1]; inn[-9:] = [0, 0, 1]; N = np.where((np.einsum('ij,ij->i', N, inn) < 0)[:, None], -N, N)
    prof = [(-.62, .0), (-.5, .012), (0, .016), (.5, .012), (.62, 0), (.66, .11), (.7, .13), (.74, .11), (.74, -.07), (.6, -.09), (0, -.07), (-.6, -.09), (-.74, -.07), (-.74, .11), (-.7, .13), (-.66, .11)]
    p = outward(loft([np.array([q+X[0]*a+N[i]*b for a, b in prof]) for i, q in enumerate(P)], 'gloss#ffffff', soft=45)); k = np.tile(np.arange(len(prof)), n); k = np.r_[k, np.zeros(len(p.V)-len(k), int)]
    p.tint = np.where(np.isin(k, (5, 6, 7, 8, 13, 14, 15, 12))[:, None], lin('#2464c8'), lin('#ef7a1a'))
    for o in (-.32, .32):
        tube(P+X*o+N*.017, .03, 'gloss#f6f2e4', 6, 0, flat=.25) if False else sheet(lambda u, v: tuple((lambda i: P[i]+X[0]*(o+(u-.5)*.07)+N[i]*.017)(int(round(v*(n-1))))), 1, n-1, 'gloss#f8f4e6', .008)
    # arrows on the entry and exit, section joints round the loop
    for x, y in ((-1.0, 4.2), (-1.0, 3.2), (-1.0, 2.2), (1.0, -2.2), (1.0, -3.2), (1.0, -4.2)):
        extr([(x-.18, y+.12), (x, y-.14), (x+.18, y+.12), (x+.18, y+.28), (x, y+.02), (x-.18, y+.28)], .01, (0, 0, .114), 'gloss#f2d02a', 'xy', b=0)
    for i in range(12, n-8, 7):
        with along(P[i]-X[0]*.8, P[i]+X[0]*.8, N[i]) as L:
            rbox(1.62, .14, .05, (0, 0, -.115), bl, c=True, r=.018); [rbox(.06, .14, .22, (s*.78, 0, 0), bl, c=True, r=.018) for s in sides()]; [bolt(.028, (s*.812, 0, .03), 'x' if s > 0 else '-x', 'chrome') for s in sides()]
    # A-frame supports with cross bracing and weighted feet
    for s in sides():
        rbox(.55, 5.6, .09, (s*2.25, 0, 0), 'gunmetal', r=.03); [bolt(.04, (s*2.25+x*.18, y, .09), 'z') for x in sides() for y in (-2.6, 0, 2.6)]
        top = (s*.98, 0, 4.72)
        for y in (-2.25, 2.25):
            tube([(s*2.25, y, .08), (s*1.9, y*.72, 2.4), top], .07, 'gloss#f2f2ee', 12, 4); rbox(.26, .26, .06, (s*2.25, y, .09), bl, r=.015)
        for t, z in ((.8, 1.6), (.5, 3.3)):
            rod((s*(2.25-.24*z/2), -2.25*t, z), (s*(2.25-.24*z/2), 2.25*t, z), .04, 'steel', seg=9)
        ball(.12, top, bl, seg=16, rows=11); rod(top, (s*.62*0+ (0), 0, 4.98), .06, bl, seg=10)
    rbox(1.62, .3, .1, (0, 0, 4.93), bl, r=.03)
    # flags and star on top
    with at(0, 0, 5.0):
        extr(star(5, .42, .18), .1, (0, -.05, .5), 'gold', b=.025); rod((0, 0, 0), (0, 0, .4), .035, 'steel', seg=9)
    for x, y0, y1 in ((-1, 5.0, 5.55), (1, -5.0, -5.55)):
        for j in range(9):
            for q in range(3):
                box(.16, .16, .02, (x-.64+j*.16, y0+(.1+q*.16)*np.sign(y0), .0), 'gloss#f4f4f2' if (j+q) % 2 else 'gloss#141518', b=0)
        [(rod((x+s*.85, y0, 0), (x+s*.85, y0, 1.0), .025, 'steel', seg=8), ball(.04, (x+s*.85, y0, 1.02), 'gold', seg=10, rows=7), sheet(lambda u, v: (x+s*.85, y0+.5*u, .68+.3*v*(1-u)+.15*u+.02*math.sin(u*9)), 8, 2, 'cloth#c8242a', .012)) for s in sides()]


# ---- siege engines
SG = 'grand-strategy base-building-rts real-time-tactics turn-based-wargame'


def frame_wheels(x, ys, r=.4):
    for i, y in enumerate(ys):
        for s in sides():
            with node(f"wheel_{'l' if s > 0 else 'r'}{i+1}", s*x, y, r):
                cartw(r, .15, 8)
        timber((-x, y, r), (x, y, r), .055, 'walnut', seg=10, rings=3)


@asset('military', 'trebuchet-siege', SG, 'medieval catapult weapon castle')
def _():
    thrift(1.4); o = 'oak'
    for s in sides():
        log((s*.8, -2.1, .15), (s*.8, 2.7, .15), .24, .28, o)
        for y in (-1.1, 1.3):
            log((s*.8, y, .25), (s*.66, y*.1, 3.72), .19, .21, o, (0, 1, 0))
        log((s*.74, -.72, 1.6), (s*.74, .86, 1.6), .1, .16, o); log((s*.7, -.36, 2.8), (s*.7, .42, 2.8), .1, .14, o); log((s*1.62, 0, .1), (s*.74, 0, 2.5), .14, .14, o, (0, 1, 0))
        with at(s*.64, 0, 3.6, FACE['x']):
            lathe([(.19, -.09), (.2, -.07), (.2, .07), (.19, .09), (.1, .09), (.1, .13), (0, .13)], m='blackiron', seg=26); [bolt(.02, (.15*math.cos(a), .15*math.sin(a), .09), 'z') for a in np.arange(6)*TAU/6]
        lash((s*.8, -1.13, .3), (s*.8, -1.05, .62), .19, .018); lash((s*.72, .5, 1.6), (s*.72, .82, 1.6), .13, .016)
        [bolt(.03, (s*.93, y, .17), 'x' if s > 0 else '-x', 'blackiron') for y in (-1.8, -1.1, 0, 1.3, 2.4)]
        [timber((s*1.0, y, .0), (s*1.02, y, .5), .035, 'pine', tip=.05, seg=7, rings=2) for y in (-2.0, 2.55)]
    for y in (-1.8, 0, 1.4, 2.45):
        L = 1.7 if y == 0 else 1.0
        log((-L, y, .13), (L, y, .13), .2, .2, o)
    deck(1.35, 2.1, .05, 8, (0, .8, .235), 'driftwood', nails=.012); cyl(.075, 1.46, (0, 0, 3.6), 'blackiron', axis='x', seg=18)
    with node('arm', 0, 0, 3.6, (-52, 0, 0)):
        a, b = (0, -1.55, 0), (0, 4.25, 0)
        p = rbox(.24, 5.8, .28, (0, 1.35, 0), 'walnut', c=True, r=.03, n=2, nd=(2, 16, 2), grain='y'); swell(p, lambda V: V[:, 1]*0); k = 1-.3*np.clip((p.local[:, 1]+1)/3.9, 0, 1); move(p, np.c_[p.local[:, 0]*(k-1), k*0, p.local[:, 2]*(k-1)]); rough(p, .008, 5); worn(p, .35, 2.4)
        for y in (-1.3, -.45, .5, 1.5):
            k = 1-.3*max(0, (y+1-1.35)/3.9); w, h = .25*k+.012, .29*k+.012
            extr(rrect(w, h, .02, 2), .08, (0, y+.04, 0), 'blackiron', b=.004, holes=[rrect(w-.02, h-.02, .014, 2)]); rivets((-.07, y, h/2), (.07, y, h/2), 2, .014, 'z', 'blackiron')
        lash((0, 2.2, 0), (0, 2.9, 0), .135, .017); lash((0, 3.5, 0), (0, 3.95, 0), .125, .017)
        tube([(0, 4.2, 0), (0, 4.4, .03), (0, 4.52, .12)], [.035, .028, .016], 'blackiron', 9, 4)
    a = math.radians(-52); c = np.array([0, -1.4*math.cos(a), 3.6-1.4*math.sin(a)]); tip = np.array([0, 4.42*math.cos(a), 3.6+4.42*math.sin(a)])
    with node('counterweight', *c):
        cyl(.05, .62, m='blackiron', axis='x', seg=14)
        for s in sides():
            beam((s*.24, 0, .06), (s*.44, 0, -.72), .09, .03, 'blackiron', (0, 1, 0)); bolt(.05, (s*.26, 0, 0), 'x' if s > 0 else '-x')
        rbox(.98, .88, .06, (0, 0, -1.44), 'walnut', r=.01, n=1)
        for k in range(4):
            [board(1.04, .06, .19, (0, s*.46, -1.42+k*.2), 'walnut') for s in sides()]; [board(.06, .86, .19, (s*.49, 0, -1.42+k*.2), 'walnut') for s in sides()]
        for s in sides():
            for x in (-.42, .42):
                box(.08, .02, .84, (x, s*.498, -1.43), 'blackiron', b=.004); rivets((x, s*.508, -1.35), (x, s*.508, -.68), 4, .016, 'y' if s > 0 else '-y', 'blackiron')
            beam((s*.44, -.45, -.7), (s*.44, .45, -.7), .04, .05, 'blackiron')
        for i in range(12):
            rock(.34, .3, .26, (rand(-.3, .3), rand(-.26, .26), -.68+rand(-.06, .06)), 'stone', (0, 0, rand(0, 360)), sub=2)
    # sling, pouch and shot in the trough
    p = ball(.2, (0, -.35, .47), 'stone', seg=22, rows=15); rough(p, .012, 9)
    sheet(lambda u, v: ((u-.5)*.52, -.35+(v-.5)*.62*(1-.5*abs(2*u-1)**2), .27+.4*(2*u-1)**2*.62), 10, 6, 'leather', .018)
    for s in sides():
        cord([tuple(tip), (s*.12, 1.5, .4), (s*.24, .2, .42), (s*.25, -.3, .52)], .02)
    # windlass
    for s in sides():
        board(.13, .34, .62, (s*.72, 2.3, .22), o)
        with at(s*.98, 2.3, .55, (0, 90, 0)):
            lathe([(0, -.05), (.07, -.05), (.07, .05), (0, .05)], m='blackiron', seg=14); [rod((0, 0, 0), (.42*math.cos(t), .42*math.sin(t), 0), .026, 'oak', seg=8) for t in np.arange(4)*TAU/4+.4*s]
    timber((-.98, 2.3, .55), (.98, 2.3, .55), .11, 'walnut'); lash((-.4, 2.3, .55), (.3, 2.3, .55), .13, .02); cord([(.2, 2.18, .6), (.05, 1.75, 1.1), (0, 2.05, 1.3)], .02)
    for x, y in ((1.25, -1.6), (1.5, -1.35), (1.55, -1.75), (1.4, -1.55)):
        p = ball(.18, (x, y, .17 if y != -1.55 else .43), 'stone', seg=16, rows=11); rough(p, .012, 9)


@asset('military', 'catapult-mangonel', SG, 'medieval siege weapon castle')
def _():
    o = 'oak'
    frame_wheels(.98, (-1.1, 1.1), .42)
    for s in sides():
        log((s*.65, -1.65, .57), (s*.65, 1.65, .57), .2, .26, o); log((s*.65, -.55, .68), (s*.65, -.55, 2.08), .2, .2, o, (0, 1, 0)); log((s*.65, .85, .7), (s*.65, -.45, 1.78), .13, .15, o, (1, 0, 0))
        with at(s*.76, -.1, .6, FACE['x' if s > 0 else '-x']):
            lathe([(.24, 0), (.24, .05), (.22, .07), (.13, .07), (.13, .12), (.07, .12), (.07, .05)], m='blackiron', seg=30, flute=(24, .03)); rbox(.32, .045, .05, (0, 0, .1), 'blackiron', r=.01, n=1)
        for z in (.72, 1.7):
            box(.215, .07, .02, (s*.65, -.66, z), 'blackiron', b=.004) if False else rbox(.23, .23, .06, (s*.65, -.55, z), 'blackiron', r=.012, n=1)
        [bolt(.026, (s*.755, y, .58), 'x' if s > 0 else '-x', 'blackiron') for y in (-1.5, .85, 1.5)]
    for y in (-1.5, .6, 1.5):
        log((-.78, y, .56), (.78, y, .56), .18, .18, o)
    log((-.82, -.55, 2.0), (.82, -.55, 2.0), .24, .24, o); 
    rbox(.66, .13, .28, (0, -.385, 1.88), m='leather', r=.05, puff=.02, nd=6); [tube([(x, -.68, 1.87), (x, -.68, 2.13), (x, -.41, 2.14), (x, -.31, 2.0), (x, -.41, 1.86), (x, -.6, 1.87)], .014, 'rope', 7, 3, True) for x in (-.24, 0, .24)]
    # torsion skein: twisted hanks
    for k in range(9):
        t = np.linspace(-.62, .62, 26); a = k*TAU/9+t*5; q = .05+.075*np.abs(t/.62)**.7; tube(np.c_[t, -.1+q*np.cos(a), .6+q*np.sin(a)], .032, 'rope', 7, 0)
    with node('arm', 0, -.1, .6, (28, 0, 0)):
        p = rbox(.17, 2.45, .19, (0, 1.12, 0), 'walnut', c=True, r=.025, n=2, nd=(2, 9, 2), grain='y'); rough(p, .006, 6); worn(p, .35, 3); lash((0, .5, 0), (0, .85, 0), .118, .014); lash((0, 1.75, 0), (0, 2.02, 0), .118, .014)
        p = lathe([(0, -.02), (.12, -.01), (.26, .07), (.33, .2), (.315, .215), (.29, .2), (.22, .1), (.1, .035), (0, .03)], (0, 2.5, .02), 'walnut', 34); rough(p, .005, 9); [torus(.325, .014, (0, 2.5, .2), 'blackiron', seg=32, seg2=6)]; [tube([(q*.05, 2.22+.02, .11), (q*.05, 2.3, .0), (q*.05, 2.5, -.015)], .014, 'blackiron', 6, 3) for q in sides()]
        p = ball(.21, (0, 2.5, .26), 'stone', seg=22, rows=15); rough(p, .012, 9)
    # windlass with ratchet and spokes
    timber((-.78, 1.35, .9), (.78, 1.35, .9), .085, 'walnut', seg=14); lash((-.28, 1.35, .9), (.28, 1.35, .9), .102, .017)
    for s in sides():
        board(.12, .24, .46, (s*.65, 1.35, .68), o)
        with at(s*.8, 1.35, .9, (0, 90, 0)):
            t = np.arange(24)*TAU/24; extr(np.c_[(.13+.03*(np.arange(24) % 2))*np.cos(t), (.13+.03*(np.arange(24) % 2))*np.sin(t)], .035, (0, 0, -.02), 'blackiron', 'xy', b=.004); [timber((0, 0, .03), (.4*math.cos(a), .4*math.sin(a), .03), .022, o, seg=8, rings=2) for a in (.6, 2.17, 3.74, 5.31)]
    cord([(0, 1.44, .94), (.0, 1.55, 1.2), (0, 1.52, 1.42)], .017)
    [rock(.3, .28, .26, (x, y, .13), 'stone', (0, 0, x*200), sub=2) for x, y in ((1.35, .3), (1.5, .0), (1.6, .32))]


@asset('military', 'battering-ram-covered', SG, 'medieval siege weapon castle gate')
def _():
    thrift(1.5); o = 'oak'
    frame_wheels(1.02, (-1.4, 0, 1.4), .38)
    for s in sides():
        log((s*.75, -2.05, .52), (s*.75, 2.05, .52), .17, .22, o); [log((s*.75, y, .6), (s*.75, y, 1.92), .15, .15, o, (0, 1, 0)) for y in (-1.8, 0, 1.8)]; log((s*.75, -2.1, 1.97), (s*.75, 2.1, 1.97), .15, .17, o)
        for y in (-1.8, 1.8):
            log((s*.75, y*.95, 1.5), (s*.75, y*.68, 1.9), .09, .09, o); rbox(.19, .19, .06, (s*.75, y, .72), 'blackiron', r=.01, n=1)
        for i in range(10):     # roof boards
            y = -2.07+i*.46; j = rand(-.03, .04)
            log((s*1.16, y, 1.73+j), (0.02*s, y, 2.68+j*.3), .43, .055, 'wood#7a5a3a', (s*.6, 0, .8), wear=.12)
        # wet hides nailed over the boards, edges scalloped
        for i in range(5):
            y0 = -1.86+i*.93
            def hide(u, v, s=s, i=i):
                y = y0+(u-.5)*(.98+.06*math.sin(v*9+i)); t = .02+v*(.86+.07*math.sin(u*7+i*2)); x, z = .06+1.1*t, 2.735-.915*t
                return s*x, y, z+.012*math.sin(u*13+i)*math.sin(v*8)+.02
            p = sheet(hide, 10, 9, 'leather#ffffff', .022); hue(p, lambda V, c=('#6e4630', '#8a5c3c', '#5c3a28', '#7c6048', '#6a4a36')[(i*2+(s > 0)) % 5]: lin(c)*(1-.35*np.clip(waves(V, 5, i), -.3, 1))[:, None])
            for u in (.06, .35, .65, .94):
                q = hide(u, .93); rivet(.022, (q[0], q[1], q[2]+.012), 'z', 'blackiron')
    timber((0, -2.2, 2.74), (0, 2.2, 2.74), .075, 'walnut'); [lash((0, y-.1, 2.74), (0, y+.1, 2.74), .09, .016) for y in (-1.4, 0, 1.4)]
    [log((-.75, y, 1.97), (.75, y, 1.97), .15, .15, o) for y in (-1.8, 0, 1.8)]; [log((-.75, y, .52), (.75, y, .52), .13, .13, o) for y in (-1.95, 1.95)]
    with node('ram', 0, 0, 1.15):
        timber((0, 2.2, 0), (0, -2.15, 0), .215, 'bark#6a4a34', seg=20, rings=14)
        for y in (-1.95, -1.0, -.2, 1.0, 1.9):
            lathe([(.2, -.05), (.232, -.05), (.232, .05), (.2, .05)], (0, y, 0), 'blackiron', 24, FACE['y']); [rivet(.016, (.232*math.cos(a), y, .232*math.sin(a)), 'z', 'blackiron') for a in (.8, 1.57, 2.34)]
        w = '#4a4b50'       # cast ram's head
        H = [((0, -2.1, 0), (0, -2.42, .02), .25, .21, w), ((0, -2.42, .02), (0, -2.74, -.09), .19, .125, w), ((0, -2.72, -.12), (0, -2.8, -.13), .105, .08, w)]
        for s in sides():
            H += [((s*.1, -2.42, .13), (s*.13, -2.6, .05), .05, .04, w), ((s*.2, -2.28, .06), (s*.36, -2.24, .0), .05, .02, w)]
        sdf(H, .045, 44, 'iron', cuts=[((s*.055, -2.875, -.1), None, (.03, .05, .02), 0, w) for s in sides()]+[((0, -2.86, -.175), None, (.09, .09, .012), 0, w)])
        for s in sides():
            ball(.034, (s*.155, -2.5, .09), 'gold', seg=12, rows=8); t = np.linspace(0, 1, 40); a = -.6+t*5.6; q = .2*(1-.55*t); P = np.c_[s*(.17+.17*t), -2.3+q*np.cos(a)*1.0, .08+q*np.sin(a)]; tube(P, [.078*(1-.8*u)*(1+.09*math.sin(k*1.9)) for k, u in enumerate(t)], 'blackiron', 12, 0)
    for y in (-1.0, 1.0):
        for s in sides():
            link((s*.5, y, 1.92), (s*.2, y, 1.28), .1, .016); lathe([(.04, 0), (.05, .03), (.03, .06), (0, .06)], (s*.5, y, 1.96), 'blackiron', 10, FACE['-z'])


@asset('military', 'siege-tower-wheeled', SG, 'medieval castle assault')
def _():
    thrift(2); o, b = 'oak', 'wood#7a5a3a'; H = 6.2
    frame_wheels(1.36, (-1.0, 1.0), .5)
    for x in sides():
        log((x*1.12, -1.35, .68), (x*1.12, 1.35, .68), .22, .24, o)
        for y in sides():
            log((x*1.1, y*1.1, .6), (x*.95, y*.95, H+.1), .2, .2, o, (0, 1, 0))
    for y in sides():
        log((-1.15, y*1.14, .68), (1.15, y*1.14, .68), .2, .2, o)
    for k in range(4):
        z = .72+k*1.8; w = 1.14-.045*k
        deck(2*w, 2*w, .07, 6, (0, 0, z), 'driftwood', along_='y')
        if k:
            for s in sides():
                log((-w-.1, s*w, z-.02), (w+.1, s*w, z-.02), .15, .15, o); log((s*w, -w-.1, z-.02), (s*w, w+.1, z-.02), .15, .15, o)
        if k == 3:
            continue
        for s in sides():
            for i in range(7):
                h = 1.72+rand(-.05, .05); c = -w+.16+i*(2*w-.3)/6
                board(.065, .29, h, (s*(w+.05-.012*(i % 2)), c, z+.08), b, tone=.45)
                if k < 2:
                    slot = i in (2, 4)
                    if slot:
                        board(.29, .065, .68, (c, -w-.05, z+.08), b, tone=.45); board(.29, .065, .5, (c, -w-.05, z+1.3), b, tone=.45) if s > 0 else None
                    elif s > 0:
                        board(.29, .065, h, (c, -w-.05+.012*(i % 2), z+.08), b, tone=.45)
            for q in (.45, 1.5):       # battens with iron straps
                log((s*(w+.11), -w, z+q), (s*(w+.11), w, z+q), .07, .13, o); [rivet(.022, (s*(w+.145), y, z+q), 'x' if s > 0 else '-x', 'blackiron') for y in np.linspace(-w+.16, w-.16, 7)]
        # raw hides against fire arrows
        for s in sides():
            y0 = (-.45, .4, -.2)[k]*s; m = 'leather'+('#7a5236', '#8a6444', '#64422e')[(k+(s > 0)) % 3]
            sheet(lambda u, v: (s*(w+.165+.02*math.sin(u*8+k)*v), y0+(u-.5)*(.95-.1*math.sin(v*5+k)), z+1.62-1.3*v*(1+.07*math.sin(u*11+k))), 9, 7, m, .02)
        ladder((0, w-.18, z+.05), (0, w-.62, z+1.95), .5, 6, .03, o)
    for x in sides():
        for z0, z1 in ((.9, 2.4), (2.7, 4.2)):
            log((x*1.02, 1.06, z0), (-x*.98, 1.02, z1), .08, .12, o, (0, 1, 0))
    with node('bridge', 0, -1.08, 4.38, (58, 0, 0)):
        for i in range(6):
            board(.285, .07, 1.95*(1-rand(0, .04)), (-.73+i*.292, 0, 0), b, tone=.45)
        for z in (.25, 1.0, 1.7):
            box(1.8, .03, .1, (0, -.05, z), 'blackiron', b=.005); rivets((-.73, -.066, z+.05), (.73, -.066, z+.05), 6, .022, '-y', 'blackiron')
        [lathe([(0, -.11), (.055, -.11), (.055, .11), (0, .11)], (x, 0, .0), 'blackiron', 12, (0, 90, 0)) for x in (-.65, .65)]; [tube([(x, -.02, 1.9), (x, -.02, 2.08), (x, -.16, 2.12), (x, -.22, 1.98)], [.035, .032, .025, .01], 'blackiron', 8, 4) for x in (-.6, 0, .6)]
    for s in sides():
        link((s*.82, -1.02, 5.95), (s*.82, -2.45, 5.3), .16, .02, sag=.12)
        for i in range(5):
            h = .75 if i % 2 == 0 else .42
            board(.08, .4, h, (s*1.02, -.84+i*.42, H-.12), b, tone=.45); board(.4, .08, h, (-.84+i*.42, s*1.02, H-.12), b, tone=.45) if s > 0 or abs(i-2) > 1 else None
        with wall((s*.0, 1, 1)):
            pass
    rod((0, .9, H), (0, .9, H+1.7), .032, o); ball(.055, (0, .9, H+1.72), 'gold', seg=12, rows=8); sheet(lambda u, v: (.03+1.05*u, .9+.1*math.sin(u*7)*u, H+.95+.62*v+(.0 if u < .8 else (u-.8)*(1.3 if v > .5 else -1.3)*-1*(1-abs(2*v-1))*0)-.08*u+.02*math.sin(u*9+v)), 14, 5, 'cloth#a82a2a', .015); sheet(lambda u, v: (.42+.26*u, .895+.1*math.sin((.42+.26*u)*7/1.05)*.52-.012, H+1.1+.27*v), 3, 3, 'cloth#e8c050', .04)


@asset('military', 'ballista-field', SG, 'medieval siege crossbow bolt')
def _():
    o = 'oak'
    frame_wheels(.78, (.35,), .5)
    log((0, -.45, .56), (0, 1.95, .1), .2, .22, o); log((-.55, .35, .6), (.55, .35, .6), .2, .22, o); log((0, .2, .66), (0, .2, 1.0), .24, .24, o, (0, 1, 0)); rbox(.27, .27, .07, (0, .2, .7), 'blackiron', r=.012, n=1); [log((s*.4, .35, .66), (s*.06, .24, .98), .08, .08, o) for s in sides()]; tube([(0, 1.85, .2), (0, 2.05, .2), (0, 2.12, .08), (0, 1.98, .0)], .025, 'blackiron', 9, 4)
    with node('bow', 0, .2, 1.1, (-10, 0, 0)):
        log((0, -1.05, 0), (0, 1.38, 0), .2, .16, 'walnut'); [rbox(.045, 2.3, .05, (s*.06, .12, .07), 'walnut', r=.01, n=1) for s in sides()]; [rbox(.22, .06, .18, (0, y, -.09), 'blackiron', r=.012, n=1) for y in (-.3, .5, 1.05)]
        # frame: two beams, four uprights, iron plates
        for z in (-.27, .27):
            log((-.52, -.75, z), (.52, -.75, z), .18, .09, o); [rbox(.26, .22, .03, (s*.34, -.75, z+(.045 if z > 0 else -.075)), 'blackiron', r=.01, n=1) for s in sides()]
        for s in sides():
            for x in (.17, .5):
                log((s*x, -.75, -.25), (s*x, -.75, .25), .07, .16, o, (0, 1, 0))
            for k in range(6):
                t = np.linspace(-.3, .3, 14); a = k*TAU/6+t*6; q = .035+.04*np.abs(t/.3); tube(np.c_[s*.34+q*np.cos(a), -.75+q*np.sin(a), t], .023, 'rope', 6, 0)
            for z in (-1, 1):
                with at(s*.34, -.75, z*.335, FACE['z' if z > 0 else '-z']):
                    lathe([(.1, 0), (.1, .03), (.085, .045), (.05, .045), (.05, .02)], m='brass', seg=22); rbox(.17, .03, .035, (0, 0, .035), 'blackiron', r=.008, n=1)
            tube([(s*.3, -.75, .06), (s*.8, -.73, .06), (s*1.12, -.6, .06), (s*1.3, -.45, .06)], [.055, .06, .045, .026], 'walnut', 12, 5); lash((s*.5, -.752, .06), (s*.7, -.742, .06), .066, .01); lash((s*1.17, -.565, .06), (s*1.23, -.515, .06), .042, .009); cord([(s*1.28, -.47, .06), (0, .7, .12)], .012, sm=1)
        # bolt with three vanes
        timber((0, .7, .125), (0, -1.32, .125), .026, 'pine', seg=12, rings=5); lathe([(.03, 0), (.036, .1), (.02, .13), (.055, .17), (0, .42)], (0, -1.26, .125), 'steel', 4, FACE['-y'], soft=15); lash((0, .3, .125), (0, .34, .125), .03, .004); lash((0, .62, .125), (0, .66, .125), .03, .004)
        for a in (0, 120, 240):
            with at(0, .48, .125, (0, a, 0)):
                extr([(-.13, 0), (.14, 0), (.15, .08), (.08, .1), (-.07, .06)], .004, (0, 0, .022), 'cloth#a82a2a', 'yz', b=0)
        with at(0, .74, .125):
            rbox(.14, .1, .1, m='blackiron', c=True, r=.02); tube([(0, .04, .02), (0, .14, .06), (0, .16, .16)], [.018, .015, .012], 'blackiron', 8, 4)
        timber((-.3, 1.22, .02), (.3, 1.22, .02), .06, 'walnut', seg=12, rings=3); lash((-.07, 1.22, .02), (.07, 1.22, .02), .072, .011); cord([(0, 1.15, .05), (0, .8, .1)], .011, sm=2)
        for s in sides():
            with at(s*.32, 1.22, .02, (0, 90, 0)):
                t = np.arange(20)*TAU/20; extr(np.c_[(.085+.018*(np.arange(20) % 2))*np.cos(t), (.085+.018*(np.arange(20) % 2))*np.sin(t)], .025, (0, 0, -.012), 'blackiron', 'xy', b=.003); [rod((0, 0, .03*s), (.25*math.cos(a), .25*math.sin(a), .03*s), .015, o, seg=8) for a in (.4, 1.97, 3.54, 5.11)]
    # spare bolts lashed in a bundle
    for i in range(5):
        x, z = 1.05+(i % 3)*.075+(.037 if i > 2 else 0), .035+.065*(i//3)
        timber((x, .95, z), (x, -.6, z), .022, 'pine', seg=8, rings=3); lathe([(.028, 0), (.018, .05), (.042, .08), (0, .24)], (x, -.58, z), 'steel', 4, FACE['-y'], soft=15); [box(.003, .2, .05, (x, .8, z+.02), 'cloth#a82a2a', rot=(0, a, 0), b=0) for a in (0, 120, 240)]


@asset('military', 'cannonball-pyramid', SG+' naval-combat', 'ammunition stack pirate')
def _():
    r = .11
    deck(1.02, 1.02, .05, 5, (0, 0, .03), 'oak', nails=.009)
    for s in sides():
        board(1.1, .07, .14, (0, s*.52, 0), 'walnut'); board(.07, .98, .14, (s*.52, 0, 0), 'walnut')
        for q in sides():
            with at(s*.52, q*.52, 0):
                rbox(.085, .085, .09, (0, 0, .025), 'blackiron', r=.008, n=1); [rivet(.009, (s*.043, y, .07), 'x' if s > 0 else '-x', 'blackiron') for y in (-.02, .02)]; [rivet(.009, (x, q*.043, .07), 'y' if q > 0 else '-y', 'blackiron') for x in (-.02, .02)]
        with at(s*.6, 0, .07):
            tube([(-s*.045, -.15, 0), (0, -.15, .0), (0, -.13, -.03), (0, .13, -.03), (0, .15, 0), (-s*.045, .15, 0)], .013, 'rope', 8, 3)
    for k in range(4):
        for i in range(4-k):
            for j in range(4-k):
                if k == 3 and i == 0:
                    pass
                x, y, z = (i-(3-k)/2)*2*r, (j-(3-k)/2)*2*r, .08+r+k*r*1.414
                p = ball(r*.998, (x, y, z), 'iron#6a6e74', seg=26, rows=18, rot=(rand(0, 360), rand(0, 360), 0)); rough(p, .0014, 30, seed=i*7+j*3+k); worn(p, .45, 14, seed=i*5+j+k*11)
    # a loose shot, rammer and powder horn beside the stack
    p = ball(r, (.82, -.32, r), 'iron#6a6e74', seg=26, rows=18); rough(p, .0014, 30); worn(p, .45, 14)
    timber((.68, .62, .03), (.72, -.9, .03) if False else (-.75, -.72, .035), .02, 'oak', seg=10, rings=6) if False else None
    with at(-.78, 0, .035, (0, 0, 3)):
        timber((0, .75, 0), (0, -.62, 0), .018, 'oak', seg=10, rings=6); lathe([(0, 0), (.045, 0), (.05, .02), (.05, .15), (.04, .17), (0, .17)], (0, -.6, .015), 'walnut', 18, FACE['-y']); p = lathe([(0, 0), (.045, 0), (.06, .03), (.06, .15), (.045, .18), (0, .18)], (0, .72, .02), 'fur#c8b898', 20, FACE['y'])


@asset('military', 'palisade-wall-gate', SG+' survival-crafting tower-defense', 'wooden fort defence stakes')
def _():
    thrift(1.8)
    for i in range(23):
        x = -3.3+i*.3
        if abs(x) < 1.2:
            continue
        h = 2.75+rand(-.16, .16); timber((x, rand(-.02, .02), -.02), (x+rand(-.02, .02), rand(-.02, .02), h), .152, 'bark#8a6a48', tip=.42, seg=13, rings=7)
    for s in sides():
        for z in (.8, 1.95):
            timber((s*3.45, .2, z), (s*1.2, .2, z), .075, 'walnut', seg=10, rings=5); [lash((s*x, .2, z-.0), (s*(x+.1), .2, z), .092, .017) for x in (1.75, 2.35, 2.95)]
        timber((s*1.32, 0, -.03), (s*1.32, 0, 3.75), .215, 'bark#7a5638', tip=.5, seg=18, rings=10); [lathe([(.2, -.05), (.235, -.05), (.235, .05), (.2, .05)], (s*1.32, 0, z), 'blackiron', 22) for z in (.5, 2.1)]
        # wall walk behind
        deck(2.1, .62, .05, 4, (s*2.3, .55, 1.62), 'driftwood', nails=.014); [log((s*x, .8, 0), (s*x, .8, 1.6), .1, .1, 'oak', (0, 1, 0)) for x in (1.4, 3.2)]; [log((s*x, .8, 1.0), (s*x, .3, 1.55), .07, .08, 'oak', (1, 0, 0)) for x in (1.4, 3.2)]
        with node('gate_l' if s > 0 else 'gate_r', s*1.1, 0, .1):
            for i in range(4):
                board(.25, .09, 2.45+rand(-.06, .06), (-s*(.13+i*.262), 0, 0), 'wood#8a6844', tone=.4)
            for z in (.35, 1.95):
                extr([(0, -.05), (.0, .05), (.72, .035), (.8, .075), (.94, 0), (.8, -.075), (.72, -.035)] if s < 0 else [(0, .05), (0, -.05), (-.72, -.035), (-.8, -.075), (-.94, 0), (-.8, .075), (-.72, .035)], .022, (0, -.056, z), 'blackiron', b=.005); rivets((-s*.1, -.067, z), (-s*.68, -.067, z), 5, .02, '-y', 'blackiron'); cyl(.035, .2, (s*.01, -.05, z-.1), 'blackiron', seg=12)
            log((-s*.05, .07, .35), (-s*1.0, .07, 1.95), .06, .14, 'oak', (0, 1, 0)); torus(.085, .014, (-s*.88, -.085, 1.15), 'blackiron', axis='y', seg=22, seg2=7); lathe([(.05, 0), (.045, .02), (.02, .04), (0, .04)], (-s*.88, -.05, 1.235), 'blackiron', 14, FACE['-y'])
        # torch
        with at(s*1.32, -.24, 2.45, (14, 0, 0)):
            rod((0, 0, -.35), (0, 0, .12), .025, 'walnut', seg=9); lathe([(.03, .05), (.07, .1), (.085, .24), (.075, .24), (.05, .1), (0, .08)], m='blackiron', seg=14); lathe([(0, .12), (.06, .2), (.055, .32), (.02, .47), (0, .55)], m='glow#ff9a2a*1.7', seg=12, sm=2); lathe([(0, .14), (.03, .22), (.025, .32), (0, .42)], (0, -.045, 0), 'glow#ffe08a*1.8', 9, sm=2)
    timber((-1.75, 0, 3.12), (1.75, 0, 3.12), .15, 'walnut', seg=16, rings=9); [lash((s*1.32-.12, 0, 3.12), (s*1.32+.12, 0, 3.12), .27, .026) for s in sides()]
    for x in (-3.15, -2.55, -1.95, 1.95, 2.55, 3.15):
        timber((x, .1, -.02), (x*1.02, -1.15, 1.05), .07, 'bark#8a6a48', tip=.3, seg=9, rings=4)
    timber((-3.4, -.62, .55), (-1.75, -.62, .55), .06, 'bark#7a5638', seg=9, rings=4); timber((1.75, -.62, .55), (3.4, -.62, .55), .06, 'bark#7a5638', seg=9, rings=4)
    # horned skull trophy over the gate
    with at(0, -.2, 3.2):
        w = '#ffffff'; sdf([((0, 0, .06), None, (.15, .13, .13), 0, w), ((0, -.04, 0), (0, -.13, -.26), .1, .055, w)]+[((s*.12, -.03, .06), (s*.2, 0, .1), .05, .035, w) for s in sides()], .05, 32, 'bone', cuts=[((s*.085, -.12, .03), None, (.045, .07, .04), 0, w) for s in sides()]+[((s*.025, -.2, -.24), None, (.014, .04, .035), 0, w) for s in sides()]); [tube([(s*.17, 0, .1), (s*.36, -.03, .1), (s*.5, -.08, .24), (s*.5, -.12, .42)], [.045, .042, .03, .008], 'bone#a89470', 11, 6) for s in sides()]
    for i in range(16):
        x = pick(-1, 1)*rand(1.3, 3.4); blades(7, .12, .24, (x, rand(-.35, -.16), 0), 'leaf#7c9a4a')
    scatter(16, 1.7, .11, 'stone#8a8478', at_=(0, -.45, 0), ry=.25, sub=1)


@asset('military', 'weapon-rack-stocked', SG+' '+RPG, 'armoury swords spears shield')
def _():
    thrift(1.2); o = 'walnut'
    for s in sides():
        board(.1, .11, 1.5, (s*.92, 0, .04), o); board(.13, .72, .09, (s*.92, 0, 0), o); log((s*.92, -.28, .09), (s*.92, -.03, .42), .06, .06, o, (1, 0, 0)); log((s*.92, .28, .09), (s*.92, .03, .42), .06, .06, o, (1, 0, 0)); lathe([(.06, 0), (.07, .02), (.05, .04), (.065, .08), (.04, .125), (0, .14)], (s*.92, 0, 1.54), o, 16)
    # rails with notched rests
    for z in (.35, 1.2):
        board(1.88, .1, .11, (0, 0, z), o); [bolt(.018, (s*.975, 0, z+.05), 'x' if s > 0 else '-x', 'blackiron') for s in sides()]
    for x in np.arange(-.82, .6, .2):
        for z in (1.255,):
            [tube([(x+q*.045, -.04, z), (x+q*.045, -.14, z-.005), (x+q*.045, -.19, z+.03)], [.013, .012, .009], 'blackiron', 7, 3) for q in sides()]
    board(1.9, .32, .05, (0, -.1, .09), o); board(1.9, .04, .1, (0, -.26, .09), o)
    L = lambda n, a, b, h: loft([[(-w, 0, z), (0, -t, z), (w, 0, z), (0, t, z)] for w, t, z in zip(a, b, h)], n, soft=12)
    for i in range(4):
        x = -.72+i*.2
        with at(x, -.13, .145, (-5, 0, 0)):
            if i < 2:
                timber((0, 0, 0), (0, 0, 1.78), .0165, 'oak', seg=10, rings=6); lathe([(.019, 0), (.022, .02), (.02, .14), (.026, .15), (.0, .16)], (0, 0, 1.68), 'steel', 14); L('steel', (.012, .05, .042, .001), (.006, .009, .007, .001), (1.82, 1.9, 2.02, 2.2)); lathe([(0, -.04), (.012, -.02), (.019, .03), (0, .03)], m='steel', seg=10); lash((0, 0, .85), (0, 0, 1.0), .019, .004, 'leather')
                [tube([(q*.01, -.018, 1.66), (q*.03, -.03, 1.58), (q*.025, -.035, 1.48)], [.008, .014, .006], 'cloth#a82a2a', 7, 3, flat=.4) for q in sides()]
            else:
                timber((0, 0, 0), (0, 0, 1.42), .018, 'oak', seg=10, rings=6); lash((0, 0, .1), (0, 0, .32), .021, .005, 'leather'); rbox(.055, .045, .17, (0, 0, 1.17), 'steel', r=.008, n=1)
                f = (1, -1) if i == 3 else (1,)
                for q in f:
                    e = spline([(.02, .06), (.11, .075), (.2, .15), (.25, .03), (.24, -.14), (.17, -.1), (.1, -.05), (.02, -.05)], 5, True); e = e*[q, 1] if q > 0 else (e*[q, 1])[::-1]
                    extr(e, .02, (0, 0, 1.255), 'steel', b=.008); [torus(.014, .003, (q*.1, -.011, 1.265), 'brass', axis='y', seg=14, seg2=5)]
                if i == 2:
                    lathe([(.022, 0), (.018, .04), (0, .14)], (-.03, 0, 1.255), 'steel', 8, (0, -90, 0))
    for i in range(3):
        with at(.2+i*.2, -.12, .16, (-5, 0, 0)):
            w = (.034, .028, .038)[i]; m = ('brass', 'steel', 'gold')[i]
            L('steel', (.001, w*.75, w, w*1.05), (.001, .006, .007, .0075), (0, .1, .25, .86)); [box(.006, .004, .5, (0, q*.0072, .32), 'gunmetal', b=0) for q in sides()]
            tube([(-.12, 0, .9 if i else .85), (-.06, 0, .872), (0, 0, .868), (.06, 0, .872), (.12, 0, .9 if i else .85)], [.016, .013, .017, .013, .016], m, 10, 4); lash((0, 0, .885), (0, 0, 1.02), .0145, .0042, 'leather#5a3a24'); lathe([(0, -.025), (.02, -.02), (.029, 0), (.02, .02), (0, .026)], (0, 0, 1.045), m, 18); ball(.011, (0, -.027, 1.045), 'gem#b01828', s=(1, .5, 1), seg=10, rows=7) if i != 1 else None
    with at(.76, -.25, .45, (-12, 0, 0)):          # round shield: planks, rim, boss
        f = lathe([(.3, 0), (.24, .028), (.12, .05), (0, .056), (0, .04), (.12, .034), (.3, -.014)][::-1], m='paint#ffffff', rot=(90, 0, 0), seg=40); outward(f); dense(f, .035); q = f.local; a = np.arctan2(q[:, 1], q[:, 0]); f.tint = np.where((np.sin(a*4) > 0)[:, None], lin('#a82a2a'), lin('#ddd2b4')); worn(f, .4, 14)
        torus(.3, .015, (0, 0, 0), 'blackiron', axis='y', seg=40, seg2=8); [rivet(.012, (.296*math.cos(a), -.012, .296*math.sin(a)), '-y', 'brass') for a in np.arange(12)*TAU/12]; lathe([(.105, 0), (.1, .012), (.078, .016), (.07, .045), (.04, .075), (0, .083)], (0, -.047, 0), 'brass', 26, FACE['-y']); [rivet(.009, (.09*math.cos(a), -.061, .09*math.sin(a)), '-y', 'blackiron') for a in np.arange(8)*TAU/8]


@asset('military', 'ammunition-wagon', SG+' open-world-rpg', 'supply cart war')
def _():
    thrift(1.7); b = 'wood#8a6844'
    frame_wheels(.88, (-.9, .9), .45)
    deck(1.4, 2.6, .06, 7, (0, 0, .76), 'oak', along_='y'); [log((-.68, y, .7), (.68, y, .7), .12, .12, 'walnut') for y in (-.9, 0, .9)]; [log((s*.45, -1.3, .62), (s*.45, 1.3, .62), .1, .12, 'walnut') for s in sides()]
    for s in sides():
        for k in range(3):
            board(.045, 2.62, .175, (s*.7, 0, .83+k*.19), b, tone=.4)
        for y in (-1.15, 0, 1.15):
            board(.075, .09, .74, (s*.755, y, .7), 'walnut'); [rivet(.018, (s*.793, y, .92+k*.19), 'x' if s > 0 else '-x', 'blackiron') for k in range(3)]
        for k in range(3):
            board(1.36, .045, .175, (0, s*1.29, .83+k*.19), b, tone=.4) if s > 0 or k < 2 else None
        with at(s*.8, .55, 1.05):
            tyre(.01, .01, .005, lite=True) if False else None
            lathe([(0, 0), (.09, 0), (.1, .02), (.1, .18), (.09, .2), (.075, .2), (.08, .02), (0, .02)], (s*.07, 0, -.3), 'steel', 16); tube([(s*.07, -.095, -.1), (s*.07, -.06, .06), (s*.07, .06, .06), (s*.07, .095, -.1)], .006, 'blackiron', 6, 4) if s > 0 else None
    # drawbar with chains
    log((0, -1.25, .62), (0, -2.85, .5), .11, .13, 'walnut'); log((-.55, -2.7, .56), (.55, -2.7, .56), .08, .09, 'walnut'); [link((s*.48, -2.7, .52), (s*.12, -1.45, .56), .09, .011, sag=.16) for s in sides()]; lathe([(.07, -.04), (.075, 0), (.07, .04)], (0, -2.72, .51), 'blackiron', 14, FACE['y'])
    # powder kegs
    for i in range(3):
        x, y = ((-.42, -.9), (.05, -.98), (.46, -.82))[i]
        with at(x, y, .82, (0, 0, i*40)):
            p = lathe([(0, .02), (.185, .02), (.19, 0), (.2, 0), (.235, .16), (.245, .3), (.235, .44), (.2, .6), (.19, .6), (.185, .575), (0, .575)], m='oak', seg=22); a = np.arctan2(p.local[:, 1], p.local[:, 0]); hue(p, lambda V: .68+.32*((np.floor(a*18/TAU)*7) % 5)/5); [lathe([(q-.006, z-.022), (q+.008, z-.022), (q+.008, z+.022), (q-.006, z+.022)], m='blackiron', seg=22) for q, z in ((.215, .07), (.238, .2), (.238, .4), (.215, .53))]; cyl(.03, .02, (0, .06, .575), 'pine', seg=9)
    # shot held by chocks
    for i in range(3):
        for j in range(3):
            p = ball(.13, (-.3+i*.27, -.22+j*.27, .95), 'iron#6a6e74', seg=18, rows=12); worn(p, .4, 12)
    for i in range(2):
        for j in range(2):
            p = ball(.13, (-.165+i*.27, -.085+j*.27, 1.135), 'iron#6a6e74', seg=18, rows=12); worn(p, .4, 12)
    # arrow chest, sack and coil
    [board(.95, .035, .4, (0, .78+q*.3, .83), 'pine') for q in (0, 1)]; [board(.035, .3, .4, (s*.46, .93, .83), 'pine') for s in sides()]
    for i in range(18):
        x, y = -.4+(i % 9)*.1, .86+.13*(i//9)
        a = np.array([x, y, .88]); d = np.array([rand(-.06, .06), rand(-.06, .06), .86]); e = a+d; rod(tuple(a), tuple(e), .009, 'oak', seg=6)
        for q in (0, 90):
            with at(*(a+d*.9), rot=(0, 0, q+i*17)):
                extr([(-.026, -.06), (0, -.075), (.026, -.06), (.026, .05), (0, .065), (-.026, .05)], .002, m='cloth'+('#ece4cc', '#a82a2a')[i % 3 == 0], b=0)
    p = ball(.21, (.42, .42, 1.0), 'burlap#b89a6a' if False else 'cloth#b89a6a', s=(1, .9, 1.0), seg=22, rows=15); rough(p, .018, 7); lathe([(.05, 0), (.035, .04), (.075, .1), (.05, .1), (0, .06)], (.42, .42, 1.18), 'cloth#b89a6a', 14, flute=(7, .1)); torus(.04, .01, (.42, .42, 1.22), 'rope', seg=14, seg2=5)
    coil(.17, .02, 4.5, (-.46, .42, .85), 'rope', seg=7, step_=16)


@asset('military', 'war-banner-standard', SG+' '+RPG, 'flag heraldry army')
def _():
    ashlar(.62, .62, .14, (0, 0, 0), 'stone', chip=.3); ashlar(.44, .44, .12, (0, 0, .13), 'stone', chip=.3); lathe([(.12, 0), (.12, .03), (.07, .06), (.055, .16), (.045, .18), (0, .18)], (0, 0, .24), 'blackiron', 24)
    timber((0, 0, .3), (0, 0, 3.42), .034, 'walnut', seg=16, rings=10); [lathe([(.033, -.03), (.043, -.02), (.043, .02), (.033, .03)], (0, 0, z), 'gold', 20) for z in (.9, 1.6, 2.9)]; lash((0, 0, .95), (0, 0, 1.25), .038, .009, 'leather#5a3420')
    rod((-.62, 0, 3.05), (.62, 0, 3.05), .024, 'walnut', seg=14); lash((-.06, 0, 3.05), (.06, 0, 3.05), .034, .009)
    for s in sides():
        with at(s*.62, 0, 3.05, FACE['x' if s > 0 else '-x']):
            lathe([(.03, 0), (.036, .01), (.024, .03), (.04, .06), (.02, .1), (0, .14)], m='gold', seg=18)
    # spear finial with crescent wings
    lathe([(.036, 0), (.046, .02), (.03, .05), (.052, .09), (.03, .13), (.02, .16), (0, .16)], (0, 0, 3.38), 'gold', 22); loft([[(-w, 0, z), (0, -t, z), (w, 0, z), (0, t, z)] for w, t, z in ((.015, .01, 3.5), (.07, .016, 3.62), (.055, .012, 3.72), (.001, .001, 3.94))], 'gold', soft=12); [tube([(s*.01, 0, 3.5), (s*.1, 0, 3.52), (s*.15, 0, 3.62), (s*.12, 0, 3.72)], [.016, .017, .013, .004], 'gold', 9, 5, flat=.6) for s in sides()]
    W = lambda x, z: -.06+.05*math.sin(x*8.2+(3.0-z)*2.1)*min(1, (3.02-z)*.8)+.02*math.sin(x*3+z*5)*min(1, (3.02-z))
    edge = lambda x: 1.27-.27*(1-abs(((x/1.1+.5)*2) % 1*2-1)) if False else 1.42-.3*(1-abs(((x/1.1+.5)*3) % 1*2-1))
    def cloth(u, v, o=0., c='x'):
        x = (u-.5)*1.1; z = 3.0-(3.0-edge(x))*v; return x, W(x, z)+o, z
    p = sheet(cloth, 42, 30, 'cloth#ffffff', .012); q = p.local; X, Z = q[:, 0], q[:, 2]
    p.tint = np.where((np.abs(X) > .5)[:, None] | (Z > 2.93)[:, None], lin('#d8a838'), lin('#8a1a26'))
    # trim follows the tails
    P = [(x, W(x, edge(x))-.006, edge(x)) for x in np.linspace(-.55, .55, 43)]; tube(P, .016, 'cloth#d8a838', 7, 0); [tube([(s*.55, W(s*.55, z), z) for z in np.linspace(3.0, edge(s*.55), 16)], .013, 'cloth#d8a838', 7, 0) for s in sides()]
    for x in np.linspace(-.5, .5, 9):
        tube([(x, .0, 3.0), (x, -.035, 3.03), (x, -.028, 3.075), (x, .028, 3.075), (x, .03, 3.02), (x, -.05, 2.96)], .016, 'cloth#8a1a26', 7, 3, flat=.6)
    # rampant beast stitched on in gold: drawn flat and draped over the folds
    def drape(o, m='cloth#e6b844', t=.012, holes=()):
        p = extr(np.asarray(o, float), t, m=m, b=0, holes=[np.asarray(h, float) for h in holes]); dense(p, .035); l = p.local; k = np.array([W(a, c) for a, c in zip(l[:, 0], l[:, 2])]); move(p, np.c_[k*0, k-.012, k*0]); return p
    drape([(-.045, 2.42), (-.045, 1.72), (0, 1.6), (.045, 1.72), (.045, 2.42)]); drape([(-.24, 2.47), (-.2, 2.4), (.2, 2.4), (.24, 2.47), (.21, 2.5), (.17, 2.48), (-.17, 2.48), (-.21, 2.5)]); drape([(-.028, 2.47), (.028, 2.47), (.022, 2.64), (-.022, 2.64)]); drape(circ(.052, 18, 0, 2.68)); drape(circ(.022, 12, 0, 2.68), 'cloth#8a1a26', .018)
    drape([(-.006, 2.38), (-.006, 1.74), (.006, 1.74), (.006, 2.38)], 'cloth#8a1a26', .018)
    for s in sides():
        for i in range(8):          # laurel either side of the sword
            a = -1.45+i*.36; x, z = s*(.34*math.cos(a)+.02), 2.05+.36*math.sin(a); d = a+math.pi/2; u = np.array([s*math.cos(d), math.sin(d)])
            for q in (.55, -.55):
                k = np.array([s*math.cos(d+q), math.sin(d+q)]); n = np.array([-k[1], k[0]]); o = np.array([x, z]); L = np.array([o, o+k*.045+n*.021, o+k*.085+n*.014, o+k*.12, o+k*.085-n*.014, o+k*.045-n*.021]); drape(L if area2(L) > 0 else L[::-1])
        drape(tuple(map(tuple, star(5, .05, .021)+np.array([s*.36, 2.78]))))
    for s in sides():
        cord([(s*.6, 0, 3.02), (s*.63, -.03, 2.75), (s*.6, -.01, 2.5)], .011); lathe([(0, .03), (.02, .025), (.024, 0), (.016, -.015), (.03, -.14), (0, -.14)][::-1], (s*.6, -.01, 2.48), 'cloth#e6b844', 24, flute=(10, .12))


# ---- industry
ID = 'factory-automation tycoon city-builder job-simulator'


@asset('buildings', 'warehouse-corrugated', ID, 'storage depot factory')
def _():
    thrift(1.6); w = 'paint#5a7a8a'
    worn(rbox(9.2, 7.2, .2, m='concrete', r=.03, n=1, nd=(8, 6, 1)), .35, .8)
    # profiled sheet walls: one folded skin per side
    def skin(x0, y0, x1, y1, z0, z1, n, m=w, top=None):
        a, b = np.array([x0, y0]), np.array([x1, y1]); L = np.linalg.norm(b-a); d = (b-a)/L; o = np.array([d[1], -d[0]]); P = []
        for i in range(n):
            for u, h in ((0, 0), (.42, 0), (.54, .05), (.88, .05)):
                P.append((a+d*L*(i+u)/n+o*h, L*(i+u)/n))
        P.append((b, L)); V = []; k = len(P)
        for t in (0, .33, .66, 1):
            V += [(p[0], p[1], z0+((top(p[0], p[1]) if top else z1)-z0)*t) for p, _ in P]
        F = [(j*k+i, j*k+i+1, (j+1)*k+i+1) for j in range(3) for i in range(k-1)]+[(j*k+i, (j+1)*k+i+1, (j+1)*k+i) for j in range(3) for i in range(k-1)]
        p = emit(V, F, m, soft=20); worn(p, .3, 1.1, foot=.5); return p
    box(8.3, 6.3, 3.6, (0, 0, .2), 'gunmetal', b=0); g = lambda x, y: 3.8+1.2*(1-abs(y)/3.2)
    skin(-4.2, -3.2, 4.2, -3.2, .5, 3.85, 28); skin(4.2, 3.2, -4.2, 3.2, .5, 3.85, 28); skin(4.2, -3.2, 4.2, 3.2, .5, 0, 21, top=g); skin(-4.2, 3.2, -4.2, -3.2, .5, 0, 21, top=g)
    rbox(8.5, 6.5, .34, (0, 0, .18), 'concrete', r=.02, n=1)
    for x in (-4.24, 4.24):
        for y in (-3.24, 3.24):
            rbox(.16, .16, 3.65, (x, y, .2), 'paint#e4e8ea', r=.02, n=1)
    # standing seam roof
    for s in sides():
        n = 24
        def rf(u, v, s=s):
            k = u*n; h = .05 if (k % 1) > .5 else 0; return (s*(u-.5)*9.0, s*(3.55*(1-v)), 5.08-(1-v)*1.33+h)
        V = []; U = np.sort(np.r_[np.arange(n+1)/n, (np.arange(n)+.5)/n, (np.arange(n)+.56)/n, (np.arange(n)+.95)/n]); worn(sheet(lambda a, b: rf(U[int(round(a*(len(U)-1)))], b), len(U)-1, 4, 'paint#c4cacd', .05), .32, .9)
        rbox(9.05, .16, .16, (0, s*3.6, 3.62), 'paint#e4e8ea', r=.03, n=1)
        for x in (-4.05, 4.05):
            tube([(x, s*3.6, 3.65), (x, s*3.6, 3.4), (x, s*3.36, 3.15), (x, s*3.36, .3), (x, s*3.55, .2)], .055, 'paint#e4e8ea', 9, 3)
        for x in (-2.8, 0, 2.8):         # rooflights
            with at(x, s*1.8, 4.47, (-s*20.6, 0, 0)):
                rbox(.9, 1.6, .06, m='glass', r=.015, n=1); extr(rrect(1.0, 1.7, .02, 2), .07, m='paint#e4e8ea', plane='xy', b=0, holes=[rrect(.88, 1.58, .015, 2)])
    rbox(9.1, .4, .07, (0, 0, 5.08), 'paint#e4e8ea', r=.03, n=1)
    for x in (-1.5, 1.5):
        lathe([(.3, 0), (.3, .22), (.42, .26), (.42, .3), (.36, .42), (.2, .52), (0, .54)], (x, 0, 5.1), 'steel', 24); [box(.02, .1, .2, (x+.36*math.cos(a), .36*math.sin(a), 5.18), 'steel', (0, 0, math.degrees(a)), b=0) for a in np.arange(12)*TAU/12]
    # roller doors, dock and lights
    for i, x in enumerate((-2.55, .15)):
        rbox(2.35, .16, 2.85, (x, -3.27, .2), 'gunmetal', r=.02, n=1); q = .75 if i else 0
        for k in range(16):
            if .24+k*.162 > q+.1:
                rbox(2.0, .05, .15, (x, -3.36, .25+k*.162), 'paint#d8a030', r=.02, n=1)
        q and box(2.0, .02, q, (x, -3.345, .2), 'black', b=0); rbox(2.45, .3, .3, (x, -3.35, 2.85), 'gunmetal', r=.05, n=2); sign(str(i+1), .5, (x, -3.4, 1.6), 'paint#f4f4f0', t=.012, bold=14)
        for s in sides():
            cyl(.07, .95, (x+s*1.25, -3.75, .1), 'paint#f0c020', seg=14, b=.02); [lathe([(.073, z), (.073, z+.14)], (x+s*1.25, -3.75, .1), 'black', 14) for z in (.25, .55)]
        with at(x, -3.42, 3.28):
            tube([(0, .1, .12), (0, -.12, .2), (0, -.22, .06)], .018, 'gunmetal', 7, 4); lathe([(.05, 0), (.17, -.1), (.155, -.1), (.04, -.01)], (0, -.22, .07), 'gunmetal', 16); ball(.055, (0, -.22, -.0), 'glow#fff0c8*1.5', seg=9, rows=6)
    rbox(1.12, .1, 2.25, (2.95, -3.26, .2), 'paint#e4e8ea', r=.02, n=1); rbox(.92, .06, 2.08, (2.95, -3.32, .22), 'paint#3c5260', r=.012, n=1); rbox(.34, .02, .5, (2.95, -3.355, 1.55), 'glass', r=.01, n=1); pull(.18, .014, (3.28, -3.35, 1.1), '-y', turn=90); rbox(1.4, .5, .06, (2.95, -3.5, 2.55), 'gunmetal', r=.02, n=1); rbox(1.3, .5, .1, (2.95, -3.75, .1), 'concrete', r=.02, n=1)
    [rod((-1.2+q*.75, -3.55, 3.7), (-1.2+q*.75, -3.55, 4.4), .03, 'gunmetal', seg=7) for q in (-2, 0, 2)]
    with wall((-1.2, -3.58, 4.22)):
        plate(3.6, .72, .06, 'paint#24343e', r=.04)
    sign('DEPOT 7', .44, (-1.2, -3.65, 4.0), 'paint#f4f4f0', t=.02, bold=14)
    for s in sides():       # side windows
        for y in (-1.6, 0, 1.6):
            with wall((s*4.25, y, 2.6), 'x' if s > 0 else '-x'):
                extr(rrect(1.0, .7, .02, 2), .07, m='paint#e4e8ea', plane='xy', b=.01, holes=[rrect(.86, .56, .015, 2)]); box(.86, .56, .02, (0, 0, .02), 'glass#6a8898', c=True, b=0); box(.03, .56, .04, (0, 0, .03), 'paint#e4e8ea', c=True, b=0)
    # goods outside
    with at(2.75, -4.55, 0, (0, 0, -6)):
        [board(1.2, .13, .025, (0, -.42+i*.17, .11), 'pine') for i in range(6)]; [board(.1, 1.0, .1, (x, 0, .01), 'pine') for x in (-.5, 0, .5)]
        for i, (x, y, z) in enumerate(((-.28, -.2, .135), (.28, -.2, .135), (-.28, .25, .135), (.28, .25, .135), (-.2, .0, .565))):
            rbox(.52, .43, .42, (x, y, z), 'paper~.35#b08a5c', (0, 0, rand(-4, 4)), r=.012, n=1); box(.06, .436, .424, (x, y, z+.002), 'paper~.35#dcbc84', b=0)


@asset('buildings', 'oil-pumpjack', ID, 'nodding donkey well petroleum')
def _():
    thrift(1.5); m, r, y = 'paint#c23a26', 'paint#24282c', 'paint#e8b020'
    worn(rbox(1.7, 6.6, .22, (0, .6, 0), 'concrete', r=.03, n=1, nd=(2, 7, 1)), .35, 1); [rbox(.16, 5.9, .16, (s*.6, .75, .2), r, r=.015, n=1) for s in sides()]; [rbox(1.3, .16, .1, (0, q, .22), r, r=.012, n=1) for q in (-1.1, .8, 1.7, 3.2)]
    # samson post: I-section legs with braces, ladder, bearing
    for s in sides():
        for q in (-.75, .85):
            beam((s*.6, q, .32), (s*.14, q*.06, 3.4), .15, .035, m, (0, 1, 0)); beam((s*.6, q, .32), (s*.14, q*.06, 3.4), .03, .14, m, (0, 1, 0)); rbox(.28, .28, .03, (s*.6, q, .34), m, r=.008, n=1); [bolt(.024, (s*.6+a*.1, q+b*.1, .37), 'z') for a in sides() for b in sides()]
        for z, k in ((1.2, .7), (2.2, .4)):
            beam((s*(.6-.46*(z-.32)/3.08), -.72*k*1.0, z), (s*(.6-.46*(z-.32)/3.08), .8*k, z), .06, .09, m)
    for z, k in ((1.2, .47), (2.2, .32)):
        [beam((-k, q, z), (k, q, z), .06, .08, m) for q in (-.5*(k/.47), .57*(k/.47))]
    ladder((0, -.95, .3), (0, -.18, 3.3), .32, 11, .018, 'steel'); rbox(.5, .5, .12, (0, 0, 3.34), m, r=.02)
    with node('beam', 0, 0, 3.55, (6, 0, 0)):
        for z in (-.2, .17):
            rbox(.24, 5.5, .04, (0, .1, z), m, r=.01, n=1)
        box(.05, 5.5, .36, (0, .1, -.18), m, b=0); [box(.22, .025, .35, (0, q, -.175), m, b=0) for q in (-2.2, -1.3, -.4, .4, 1.4, 2.4)]
        cyl(.13, .5, (0, 0, -.12), 'steel', axis='x', seg=22); [lathe([(.2, 0), (.2, .08), (.15, .12), (0, .12)], (s*.2, 0, -.12), r, 22, FACE['x' if s > 0 else '-x']) for s in sides()]
        # horse head
        h = spline([(-2.42, -.95), (-2.75, -1.0), (-3.02, -.55), (-3.12, 0), (-3.05, .55), (-2.78, 1.12), (-2.6, 1.2), (-2.42, .75)], 5, True)[::-1]
        extr(h, .26, (0, 0, 0), m, 'yz', b=.012); hm = h.mean(0); [extr(hm+(h-hm)*.97, .02, (x, 0, 0), y, 'yz', b=.004, holes=[hm+(h-hm)*.8]) for x in (-.134, .134)]; q = np.array([(z*0, a, b) for a, b, z in [(-3.12+.4*(t/1.1)**2*1.0, t, 0) for t in np.linspace(-.95, 1.05, 14)]]); sheet(lambda u, v: ((u-.5)*.34, -3.14+.33*(abs((v-.5)*2.0+.03)/1.05)**2, (v-.5)*2.0+.05), 1, 14, m, .03)
        extr(spline([(2.3, -.2), (3.0, -.45), (3.0, .3), (2.3, .3)], 1, True), .5, (-.25, 0, 0), r, 'yz', b=.03) if False else rbox(.42, .3, .5, (0, 2.72, -.28), r, r=.03)
    for s in sides():       # bridle, carrier bar
        rod((s*.1, -3.17, 3.9), (s*.08, -3.17, 1.72), .013, 'steel', seg=8)
    rbox(.34, .13, .09, (0, -3.17, 1.65), 'steel', r=.015, n=1); cyl(.028, 1.4, (0, -3.17, .42), 'chrome', seg=14)
    # wellhead
    for z, k, h in ((0, .2, .08), (.08, .13, .16), (.24, .22, .06), (.31, .22, .06), (.37, .12, .16), (.53, .19, .06), (.59, .1, .16)):
        cyl(k, h, (0, -3.17, z), 'gunmetal' if k > .15 else y, seg=22, b=.008)
    [bolt(.018, (.18*math.cos(a), -3.17+.18*math.sin(a), .37), 'z') for a in np.arange(8)*TAU/8]; tube([(0, -3.17, .16), (.5, -3.17, .16), (.7, -2.8, .14), (.7, -1.0, .12), (.72, 3.4, .12)], .055, y, 12, 5); [lathe([(.1, -.03), (.1, .03)], (.36, -3.17, .16), 'gunmetal', 16, (0, 90, 0)) for _ in (0,)]
    with at(.48, -3.17, .2):
        rod((0, 0, 0), (0, 0, .2), .016, 'steel', seg=8); torus(.09, .013, (0, 0, .2), 'gloss#c8242a', seg=22, seg2=7); [rod((0, 0, .2), (.09*math.cos(a), .09*math.sin(a), .2), .008, 'gloss#c8242a', seg=5) for a in (0, 2.1, 4.2)]
    # gearbox, cranks with counterweights
    rbox(.74, 1.1, .95, (0, 2.55, .3), r, r=.06); rbox(.8, 1.2, .08, (0, 2.55, .72), r, r=.02, n=1); [bolt(.02, (s*.385, q, .8), 'z') for s in sides() for q in np.linspace(2.02, 3.08, 6)]; lathe([(.05, 0), (.05, .06), (.035, .08), (0, .08)], (0, 2.8, 1.25), 'steel', 12)
    with node('crank', 0, 2.55, 1.0, (40, 0, 0)):
        cyl(.1, 1.36, m='steel', axis='x', seg=20)
        for s in sides():
            extr(spline([(-.17, -.32), (.17, -.32), (.2, .2), (.15, 1.05), (-.15, 1.05), (-.2, .2)], 3, True), .1, (s*.5, 0, 0), m, 'yz', b=.012); extr(np.vstack([[( .55*math.cos(a), .72+.45*math.sin(a)) for a in np.linspace(.05, math.pi-.05, 14)], [(-.52, .5), (.52, .5)]]), .17, (s*.64, 0, 0), r, 'yz', b=.03); [bolt(.035, (s*.728, q, .85), 'x' if s > 0 else '-x') for q in (-.22, .22)]; cyl(.055, .36, (s*.4, 0, -.22), 'steel', axis='x', seg=14); lathe([(.16, 0), (.16, .05), (.1, .08), (0, .08)], (s*.56, 0, 0), 'steel', 20, FACE['x' if s > 0 else '-x'])
    for s in sides():
        rod((s*.32, 2.69, .83), (s*.26, 2.78, 3.66), .045, m, seg=12); [ball(.075, k, 'gunmetal', seg=12, rows=8) for k in ((s*.32, 2.69, .83), (s*.26, 2.78, 3.66))]
    cyl(.045, .68, (0, 2.78, 3.66), 'steel', axis='x', seg=14)
    # motor and belt guard
    rbox(.64, .56, .3, (0, 3.62, .28), r, r=.02, n=1); lathe([(0, 0), (.2, 0), (.24, .05), (.24, .62), (.2, .67), (0, .67)], (-.3, 3.62, .82), 'paint#33688c', 28, (0, 90, 0)); [box(.5, .015, .03, (0, 3.62+.24*math.cos(a), .82+.24*math.sin(a)), 'paint#33688c', (math.degrees(a)-90, 0, 0), c=True, b=0) for a in np.linspace(-.3, math.pi+.3, 11)]; rbox(.16, .2, .14, (.05, 3.62, 1.02), 'paint#33688c', r=.02, n=1)
    extr(np.vstack([[(3.62+.26*math.cos(a), .82+.26*math.sin(a)) for a in np.linspace(-1.75, 1.4, 12)], [(2.55+.42*math.cos(a), 1.0+.42*math.sin(a)) for a in np.linspace(1.4, 4.53, 14)]]), .13, (-.5, 0, 0), y, 'yz', b=.02)
    rail([(-.78, -.95, .22), (-.78, 3.8, .22), (.78, 3.8, .22)], .02, 8, .85)
    for i in range(10):
        blades(9, .16, .2, (pick(-1, 1)*rand(.95, 1.15), rand(-2.4, 3.8), 0), 'leaf#a89a52')


@asset('buildings', 'cooling-tower-plant', ID, 'nuclear power station')
def _():
    thrift(2.4); red = 'paint#c8302a'
    K = [(2.95, .62), (2.72, 1.2), (2.42, 2.1), (2.15, 3.2), (2.0, 4.4), (1.95, 5.2), (2.0, 6.0), (2.12, 6.8)]
    pr = [(r, z) for r, z in K]+[(2.18, 6.8), (2.18, 6.9), (2.0, 6.9), (1.85, 5.6), (1.85, 4.6), (2.0, 3.4), (2.4, 1.8), (2.8, .62)]
    p = lathe(pr+[pr[0]], m='concrete#ffffff', seg=96, flute=(48, .0035)); dense(p, .8); q = p.local; Z = q[:, 2]; a = np.arctan2(q[:, 1], q[:, 0])
    band = ((Z > 6.05) & (Z < 6.45)) | ((Z > 5.25) & (Z < 5.6)); C = mix('#cfcec8', '#8c8a82', .35*np.clip(waves(q, .8, 3), 0, 1)+.5*np.clip(np.sin(a*23)*np.sin(a*7+1), 0, 1)*step(Z, 2.0, 6.8)*.8+.35*(1-step(Z, .6, 1.5))); p.tint = C
    [lathe([(np.interp(z0+k*h/4, [z for _, z in K], [r for r, _ in K])+.012, z0+k*h/4) for k in range(5)], m=red, seg=64) for z0, h in ((6.0, .42), (5.15, .3))]
    for i in range(24):
        a, b = i*TAU/24, (i+.5)*TAU/24
        for q in (b, b-TAU/24):
            rod((3.22*math.cos(a), 3.22*math.sin(a), .1), (2.86*math.cos(q), 2.86*math.sin(q), .72), .055, 'concrete', seg=8)
        rbox(.24, .24, .1, (3.22*math.cos(a), 3.22*math.sin(a), .1), 'concrete', (0, 0, math.degrees(a)), r=.02, n=1)
    lathe([(0, 0), (3.6, 0), (3.6, .22), (3.5, .24), (3.42, .24), (3.42, .12), (0, .12)], m='concrete', seg=64); lathe([(0, .17), (3.42, .17)][::-1], m='gloss#2c5a66', seg=48); lathe([(0, .55), (2.75, .55), (2.75, .4), (0, .4)][::-1], m='gunmetal', seg=32)
    # access ladder, ring platform, lights
    A = -1.25; c, s = math.cos(A), math.sin(A); P = [((np.interp(z, [z for _, z in K], [r for r, _ in K])+.1), z) for z in np.linspace(.7, 6.85, 16)]
    for o in (-.13, .13):
        tube([(r*c-o*s, r*s+o*c, z) for r, z in P], .02, 'steel', 6, 0)
    for z in np.arange(.8, 6.8, .24):
        r = np.interp(z, [z for _, z in K], [r for r, _ in K])+.1; rod((r*c+.13*s, r*s-.13*c, z), (r*c-.13*s, r*s+.13*c, z), .013, 'steel', seg=5)
    lathe([(2.0, 4.86), (2.3, 4.86), (2.3, 4.92), (1.96, 4.92)], m='steel', seg=48); [torus(2.28, .018, (0, 0, z), 'steel', seg=48, seg2=5) for z in (5.1, 5.3)]; [rod((2.28*math.cos(t), 2.28*math.sin(t), 4.9), (2.28*math.cos(t), 2.28*math.sin(t), 5.3), .014, 'steel', seg=5) for t in np.arange(28)*TAU/28]
    [(cyl(.05, .1, (2.12*math.cos(t), 2.12*math.sin(t), 6.88), 'gunmetal', seg=10), ball(.07, (2.12*math.cos(t), 2.12*math.sin(t), 7.02), 'glow#ff2a1a*1.6', seg=10, rows=7)) for t in np.arange(6)*TAU/6+.3]
    # steam: one billowing plume
    S_ = [((0, 0, 7.0), None, (1.7, 1.65, .45), 0)]
    for i in range(34):
        t = (i+.5)/34; a = i*2.4; k = .95-.62*t; w = (1.0-.45*t)*rand(.55, 1)
        S_.append(((1.75*t**1.6+w*math.cos(a), .25*t+w*.85*math.sin(a), 7.15+2.55*t), None, tuple(np.array([.62, .6, .55])*k*rand(.8, 1.2)), 0))
    sdf(S_, .045, 44, 'wax#ffffff'); p = S.parts[-1]; rough(p, .05, 3.2); N = facing(p); z = p.local[:, 2]
    p.tint = np.clip(mix('#9fabb8', '#f4f7fa', .5+.42*N[:, 2]-.25*N[:, 0]+.14*waves(p.local, 1.6, 4))*(.86+.14*step(z, 7.0, 8.2))[:, None], 0, 1)
    # control block, pipes, transformer yard
    with at(3.75, -2.6, 0):
        rbox(2.5, 1.9, .14, m='concrete', r=.02, n=1); worn(rbox(2.3, 1.7, 1.4, (0, 0, .12), 'paint#d4d8da', r=.02, n=1), .25, 1, foot=.3); rbox(2.45, 1.85, .12, (0, 0, 1.5), 'gunmetal', r=.03, n=1); rbox(.7, .5, .3, (-.5, .2, 1.6), 'steel', r=.03); [cyl(.16, .05, (-.65+k*.3, .2, 1.9), 'gunmetal', seg=16) for k in range(2)]
        for i in range(4):
            with wall((-.75+i*.42, -.85, .95)):
                extr(rrect(.34, .44, .02, 2), .04, m='gunmetal', plane='xy', b=.006, holes=[rrect(.28, .38, .015, 2)]); box(.28, .38, .012, (0, 0, .01), 'glow#ffdf9a*.7', c=True, b=0)
        with wall((.92, -.85, .56)):
            plate(.36, .84, .04, 'paint#33688c', r=.015); cyl(.018, .03, (.12, 0, .04), 'chrome', axis='z', seg=8)
    for k in range(2):
        tube([(3.2+k*.5, -1.7, .45), (3.15+k*.4, -1.0, .45), (2.6+k*.35, -.75+k*.28, .45), (2.0, -.55+k*.25, .5)], .16, 'steel', 16, 5); [lathe([(.2, -.03), (.21, -.02), (.21, .02), (.2, .03)], (3.2+k*.5, -1.6, .45), 'gunmetal', 18, FACE['y'])]


@asset('buildings', 'storage-tank-farm', ID, 'oil silo fuel refinery')
def _():
    thrift(1.9); worn(rbox(9.2, 6.2, .12, m='concrete', r=.03, n=1, nd=(9, 6, 1)), .4, .8); [rbox(9.2 if a else .14, .14 if a else 6.2, .3, (0, s*3.03, .05) if a else (s*4.53, 0, .05), 'concrete', r=.02, n=1) for s in sides() for a in (0, 1)]
    for k, (x, y, r, h, c) in enumerate(((-2.4, .8, 1.7, 2.6, 'paint#eceeed'), (1.4, 1.1, 1.4, 3.2, 'paint#c4ccc8'), (3.4, -.9, .8, 2.2, 'paint#d8a030'))):
        with at(x, y, .12):
            lathe([(0, 0), (r+.1, 0), (r+.1, .08), (0, .08)], m='concrete', seg=40); n = 4
            pr = [(r, .06)]
            for i in range(1, n):
                z = .06+(h-.06)*i/n; pr += [(r, z-.012), (r+.012, z-.006), (r+.012, z+.006), (r, z+.012)]
            p = lathe(pr+[(r, h), (r+.05, h), (r+.05, h+.05), (r-.02, h+.06), (r*.62, h+.24), (r*.25, h+.34), (0, h+.35)], m=c, seg=48); dense(p, .55); q = p.local; a = np.arctan2(q[:, 1], q[:, 0]); hue(p, lambda V: (1-.3*np.clip(np.sin(a*19)*np.sin(a*5+k), 0, 1)*step(V[:, 2], .2, h))*(1-.35*np.exp(-(V[:, 2]/.35)))*(1-.12*np.clip(waves(V, 1.4, k), 0, 1)))
            [rod((r*.99*math.cos(a), r*.99*math.sin(a), h+.06), (.2*math.cos(a), .2*math.sin(a), h+.35), .02, c, seg=5) for a in np.arange(10)*TAU/10]; lathe([(.14, 0), (.14, .14), (.2, .17), (.12, .24), (0, .25)], (0, 0, h+.33), 'steel', 16)
            if k < 2:       # spiral stair with treads and two rails
                T = np.linspace(-2.4, .5, int(h*8)); Z = lambda t: h*(t+2.4)/2.9
                for t in T:
                    box(.42, .22, .03, ((r+.25)*math.cos(t), (r+.25)*math.sin(t), Z(t)), 'steel', (0, 0, math.degrees(t)), b=0)
                for q in (.05, .46):
                    tube([((r+q)*math.cos(t), (r+q)*math.sin(t), Z(t)-.02) for t in np.linspace(-2.45, .52, 22)], .03, 'gunmetal', 5, 0, flat=2.2)
                [tube([((r+.46)*math.cos(t), (r+.46)*math.sin(t), Z(t)+q) for t in np.linspace(-2.4, .5, 22)], .017, 'paint#e8b020', 6, 0) for q in (.4, .75)]; [rod(((r+.46)*math.cos(t), (r+.46)*math.sin(t), Z(t)), ((r+.46)*math.cos(t), (r+.46)*math.sin(t), Z(t)+.75), .014, 'paint#e8b020', seg=5) for t in T[::3]]
                R = r-.03; A = np.linspace(.4, TAU-.0, 25); [tube([(R*math.cos(t), R*math.sin(t), h+q) for t in np.linspace(0, TAU, 32, endpoint=False)], .015, 'paint#e8b020', 5, 0, True) for q in (.4, .7)]; [rod((R*math.cos(t), R*math.sin(t), h+.05), (R*math.cos(t), R*math.sin(t), h+.7), .013, 'paint#e8b020', seg=5) for t in np.arange(16)*TAU/16]
            else:
                ladder((0, -r-.12, .05), (0, -r-.12, h+.1), .32, 11, .018, 'steel'); [torus(.3, .012, (0, -r-.3, z), 'steel', seg=18, seg2=4) for z in np.arange(1.0, h+.1, .4)]
            t = -1.9 if k != 1 else -2.2; [cyl(.26, .09, (r*math.cos(t)*.98, r*math.sin(t)*.98, .5), 'gunmetal', (0, 0, math.degrees(t)), axis='x', seg=20)] if False else None
            with at(rot=(0, 0, (-62, -100, 180)[k])):
                lathe([(.3, 0), (.3, .06), (.24, .08), (0, .09)], (r-.01, 0, .55), 'gunmetal', 20, FACE['x']); [bolt(.022, (r+.05, .27*math.cos(a), .55+.27*math.sin(a)), 'x') for a in np.arange(8)*TAU/8]
        k < 2 and sign(('T-01', 'T-02')[k], .42, (0, 0, 0), 'paint#24343e', t=.01) if False else None
    for y, z, c in ((-1.6, .42, 'paint#d8a030'), (-1.98, .42, 'steel'), (-1.6, .8, 'paint#3f8a5a')):
        tube([(-4.2, y, z), (4.2, y, z)], .1, c, 14, 0)
        for x in (-2.8, -.5, 2.6):
            for d in (-.025, .025):
                lathe([(.165, -.02), (.165, .02)], (x+d*1.1, y, z), 'gunmetal', 18, (0, 90, 0)); lathe([(.1, .02), (.165, .02)][::-1], (x+d*1.1, y, z), 'gunmetal', 18, (0, 90, 0)); lathe([(.1, -.02), (.165, -.02)], (x+d*1.1, y, z), 'gunmetal', 18, (0, 90, 0))
    for x in (-3.5, -1.5, 1.0, 3.8):
        for y in (-2.25, -1.38):
            rbox(.08, .08, .95, (x, y, .1), 'gunmetal', r=.01, n=1)
        [rbox(.08, .95, .06, (x, -1.82, z), 'gunmetal', r=.01, n=1) for z in (.25, .635)]
    tube([(-2.4, -.85, .42), (-2.4, -1.55, .42)], .1, 'steel', 14, 0); tube([(1.4, -.25, .45), (1.4, -1.0, .45), (1.4, -1.35, .5), (1.4, -1.55, .72)], .1, 'paint#3f8a5a', 14, 4); tube([(3.4, -1.65, .42), (3.4, -1.95, .42)], .1, 'paint#d8a030', 14, 0)
    for x, y, z in ((0, -1.6, .8), (-2.4, -1.2, .42), (1.9, -1.98, .42), (1.4, -.75, .45)):       # gate valves
        with at(x, y, z):
            ball(.15, m='gunmetal', seg=16, rows=11); lathe([(.11, .08), (.11, .16), (.06, .18), (.05, .3), (0, .3)], m='gunmetal', seg=16); rod((0, 0, .28), (0, 0, .42), .018, 'steel', seg=8); torus(.15, .018, (0, 0, .38), 'gloss#c8242a', seg=24, seg2=7); [rod((0, 0, .38), (.15*math.cos(a), .15*math.sin(a), .38), .011, 'gloss#c8242a', seg=5) for a in np.arange(4)*TAU/4]
    # pump set
    with at(-.6, -2.45, .12):
        rbox(1.0, .42, .1, m='concrete', r=.015, n=1); lathe([(0, 0), (.13, 0), (.15, .03), (.15, .42), (.13, .45), (0, .45)], (0, 0, .28), 'paint#33688c', 20, (0, 90, 0)); [box(.36, .012, .025, (.23, .15*math.cos(a), .28+.15*math.sin(a)), 'paint#33688c', (math.degrees(a)-90, 0, 0), c=True, b=0) for a in np.linspace(0, math.pi, 8)]; lathe([(0, -.08), (.17, -.08), (.19, -.04), (.19, .04), (.17, .08), (0, .08)], (-.3, 0, .28), 'paint#c8302a', 22, (0, 90, 0)); tube([(-.3, 0, .4), (-.3, 0, .62), (-.3, .2, .7), (-.3, .45, .7)], .06, 'steel', 12, 4)
    with wall((-2.4, -2.96, .62)):
        plate(1.3, .6, .03, 'paint#f0c020', r=.04, screws=.02); extr([(-.42+.2*math.cos(a), -.02+.2*math.sin(a)) for a in (math.pi/2, math.pi*7/6, math.pi*11/6)], .01, (0, 0, .029), 'black', 'xy', b=0)
    sign('DANGER', .15, (-2.2, -3.0, .6), 'black', t=.006, bold=10); sign('NO SMOKING', .085, (-2.18, -3.0, .46), 'black', t=.006, bold=8); [rod((-2.4+s*.5, -2.93, .1), (-2.4+s*.5, -2.93, .7), .025, 'steel', seg=7) for s in sides()]
    rail([(-4.45, 2.95, .3), (4.45, 2.95, .3), (4.45, -2.95, .3), (1.4, -2.95, .3)], .02, 14, .75)


@asset('buildings', 'wind-turbine-modern', ID, 'renewable energy power')
def _():
    lathe([(0, 0), (.95, 0), (.95, .1), (.7, .16), (.62, .26), (0, .26)], m='concrete', seg=44); [bolt(.022, (.42*math.cos(a), .42*math.sin(a), .26), 'z') for a in np.arange(18)*TAU/18]
    W = 'paint#eef0f1'; R = lambda z: .33-.155*(z-.25)/8.1
    pr = [(.47, .25), (.47, .3), (.345, .31)]
    for z in (2.2, 4.3, 6.4):
        pr += [(R(z-.02), z-.02), (R(z)+.012, z-.015), (R(z)+.012, z+.015), (R(z), z+.02)]
    p = lathe(pr+[(R(8.32), 8.32), (.215, 8.33), (.215, 8.4), (0, 8.4)], m=W, seg=44); dense(p, .7); hue(p, lambda V: 1-.25*np.exp(-(V[:, 2]-.25)/.5)-.12*np.clip(np.sin(np.arctan2(V[:, 1], V[:, 0])*9)*step(V[:, 2], 5, 8.4), 0, 1)); lathe([(R(.9)+.004, .9), (R(1.25)+.004, 1.25)], m='paint#c8302a', seg=44)
    with wall((0, -.325, .72)):       # door and steps
        extr(rrect(.27, .62, .08, 6), .05, m='gunmetal', plane='xy', b=.01, holes=[rrect(.23, .58, .07, 6)]); extr(rrect(.23, .58, .07, 6), .03, m='paint#8a9298', plane='xy', b=.004); cyl(.01, .05, (.08, -.02, .03), 'chrome', axis='z', seg=8)
    for i in range(3):
        rbox(.34, .12, .035, (0, -.46-.11*(2-i)*1.0+.0, .28+.045*i), 'steel', r=.006, n=1)
    [tube([(s*.18, -.7, .2), (s*.18, -.7, .55), (s*.18, -.42, .72), (s*.18, -.38, .4)], .01, 'steel', 7, 0) for s in sides()]
    # nacelle
    body([(-.62, 8.66, .2, .2, .2), (-.5, 8.66, .25, .25, .24), (0, 8.68, .29, .3, .28), (.6, 8.69, .28, .28, .27), (1.15, 8.72, .21, .2, .17), (1.3, 8.74, .13, .12, .1)], 26, 34, W, 4.2)
    for s in sides():
        with wall((s*.285, .55, 8.72), 'x' if s > 0 else '-x'):
            vent(.42, .16, 5, 'gunmetal', d=.02)
        with wall((s*.285, -.02, 8.5), 'x' if s > 0 else '-x'):
            plate(.6, .035, .015, 'paint#33688c', r=.008)
    rbox(.3, .34, .03, (0, .45, 8.955), 'gunmetal', r=.01, n=1); rod((-.08, .95, 8.85), (-.08, .95, 9.2), .008, 'steel', seg=6); rod((.1, .95, 8.85), (.1, .95, 9.12), .008, 'steel', seg=6); [ball(.022, (-.08+.05*math.cos(a), .95+.05*math.sin(a), 9.2), 'steel', seg=7, rows=5) for a in (0, 2.1, 4.2)]; extr([(-.02, 0), (.09, .03), (.09, -.03)], .004, (.1, .95, 9.12), 'steel', b=0); cyl(.04, .04, (0, .7, 8.95), 'gunmetal', seg=12); ball(.045, (0, .7, 9.02), 'glow#ff2a1a*1.7', seg=12, rows=8)
    cyl(.17, .1, (0, -.63, 8.66), 'gunmetal', axis='y', seg=28)
    with node('rotor', 0, -.72, 8.66):
        lathe([(.2, -.04), (.245, 0), (.245, .1), (.215, .24), (.13, .37), (0, .43)], m=W, rot=(90, 0, 0), seg=36, sm=2)
        for i in ring(3, 0, 90, 'y'):
            cyl(.1, .1, (.2, -.09, 0), 'gunmetal', axis='x', seg=22)
            K = np.array([(.2, .17, 1.35, .5), (.45, .2, 1.3, .45), (.8, .34, .95, .22), (1.15, .42, .72, .19), (1.8, .37, .48, .17), (2.8, .27, .26, .16), (3.8, .185, .12, .15), (4.5, .115, .04, .14), (4.68, .06, .02, .14), (4.72, .02, .02, .14)]); X = np.sort(np.r_[np.interp(np.linspace(0, 1, 34)**.9, np.linspace(0, 1, 10), K[:, 0]), 3.546, 3.554, 3.996, 4.004, 4.396, 4.404]); Q = np.stack([np.interp(X, K[:, 0], K[:, j]) for j in range(4)], 1)
            sec = []
            for x, c, t, th in Q:
                a = np.linspace(0, TAU, 20, endpoint=False); u = .5+.5*np.cos(a); th2 = 5*th*(.2969*np.sqrt(u)-.126*u-.3516*u*u+.2843*u**3-.1015*u**4)*1.0; h = np.where(a < math.pi, th2, -th2*.7)+.03*np.sin(u*math.pi)*(th < .4)
                if th > .4:
                    h = .5*np.sin(a)
                P, H = (u-.3 if th < .4 else u-.5)*c, h*c; sec.append(np.c_[np.full(20, x), -.09+P*math.cos(t)*-1*0-(H*math.cos(math.pi/2-t)*0+P*math.sin(t)-H*math.cos(t))*1.0-.02*(x/4.7)**2*6, P*math.cos(t)+H*math.sin(t)])
            p = outward(loft(sec, W, soft=60)); x = p.local[:, 0]; hue(p, lambda V: np.where((((V[:, 0] > 3.55) & (V[:, 0] < 4.0)) | (V[:, 0] > 4.4))[:, None], np.array([[.75, .06, .04]]), 1.))
    for i in range(16):
        a = rand(0, TAU); blades(10, .16, .2, (1.05*math.cos(a), 1.05*math.sin(a), 0))


@asset('buildings', 'water-tower-steel', ID+' '+CITY, 'tank town rooftop')
def _():
    thrift(1.5); m = 'paint#7fa2b0'
    for i in ring(6, 0, 0):
        beam((1.75, 0, .15), (1.3, 0, 5.35), .16, .03, 'steel', (0, 1, 0)); beam((1.75, 0, .15), (1.3, 0, 5.35), .03, .15, 'steel', (0, 1, 0)); rbox(.5, .5, .16, (1.76, 0, 0), 'concrete', r=.02, n=1); rbox(.3, .3, .025, (1.75, 0, .16), 'steel', r=.005, n=1); [bolt(.02, (1.75+a*.11, b*.11, .18), 'z') for a in sides() for b in sides()]
    for z, z1 in ((.3, 1.85), (1.95, 3.5), (3.6, 5.0)):
        r0, r1 = 1.75-.45*(z-.15)/5.2, 1.75-.45*(z1-.15)/5.2
        P = [(r0*math.cos(i*TAU/6), r0*math.sin(i*TAU/6), z) for i in range(6)]; Q = [(r1*math.cos(i*TAU/6), r1*math.sin(i*TAU/6), z1) for i in range(6)]
        for i in range(6):
            j = (i+1) % 6; rod(P[i], Q[j], .016, 'steel', seg=6); rod(P[j], Q[i], .016, 'steel', seg=6); beam(Q[i], Q[j], .06, .08, 'steel'); c = (np.array(P[i])+Q[j]+P[j]+Q[i])/4; ball(.04, tuple(c), 'gunmetal', seg=8, rows=5)
    # riveted tank with cone roof
    pr = [(0, 4.55), (.5, 4.62), (1.0, 4.82), (1.4, 5.1), (1.65, 5.42), (1.75, 5.75)]
    for z in (6.4, 7.05):
        pr += [(1.75, z-.03), (1.768, z-.025), (1.768, z+.025), (1.75, z+.03)]
    p = lathe(pr+[(1.75, 7.65), (1.86, 7.62), (1.88, 7.66), (1.2, 8.2), (.4, 8.72), (0, 8.8)], m=m, seg=56); dense(p, .4); q = p.local; a = np.arctan2(q[:, 1], q[:, 0]); hue(p, lambda V: 1-.38*np.clip(np.sin(a*21)*np.sin(a*8+2), 0, 1)*step(-V[:, 2], -7.6, -5.2)-.15*np.clip(waves(V, 1.4, 2), 0, 1)); hue(p, lambda V: np.where((np.clip(np.sin(a*31+1)*np.sin(a*5), 0, 1)*step(-V[:, 2], -7, -5) > .72)[:, None], np.array([[.75, .42, .3]]), 1.))
    for z in (6.4, 7.05):
        [rivet(.016, (1.768*math.cos(a), 1.768*math.sin(a), z), 'z', m) for a in ()]
    for i in ring(12, 1.752, 7):
        box(.012, .06, 1.9, (0, 0, 5.75), m, b=0)
    for i in ring(12, 0, 0):
        rod((1.84, 0, 7.67), (.12, 0, 8.79), .018, m, seg=5)
    lathe([(.14, 0), (.14, .14), (.24, .18), (.1, .32), (0, .33)], (0, 0, 8.76), 'gunmetal', 16); rod((0, 0, 9.05), (0, 0, 9.5), .012, 'steel', seg=6); ball(.05, (0, 0, 9.5), 'glow#ff2a1a*1.6', seg=10, rows=7)
    # balcony with grating
    extr(circ(2.14, 48), .05, (0, 0, 5.42), 'steel', 'xy', b=0, holes=[circ(1.64, 48)]); [torus(2.12, .022, (0, 0, z), 'steel', seg=48, seg2=6) for z in (5.9, 6.3)]; [rod((2.12*math.cos(a), 2.12*math.sin(a), 5.45), (2.12*math.cos(a), 2.12*math.sin(a), 6.3), .017, 'steel', seg=6) for a in np.arange(24)*TAU/24]; [beam((1.45*math.cos(a), 1.45*math.sin(a), 5.12), (2.1*math.cos(a), 2.1*math.sin(a), 5.41), .04, .05, 'steel') for a in np.arange(12)*TAU/12]
    lathe([(.17, 0), (.17, 4.65)], m=m, seg=24); [lathe([(.23, z-.03), (.23, z+.03), (.17, z+.03)], m='gunmetal', seg=24) for z in (.4, 2.4, 4.0)]; rbox(.8, .8, .12, m='concrete', r=.02, n=1)
    ladder((0, -2.18, .05), (0, -2.18, 6.3), .36, 24, .022, 'steel'); [tube([(-.18, -2.18, z), (-.3, -2.45, z), (0, -2.66, z), (.3, -2.45, z), (.18, -2.18, z)], .012, 'steel', 5, 4) for z in np.arange(2.2, 6.3, .55)]; [rod((x, y, 2.2), (x, y, 6.05), .01, 'steel', seg=5) for x, y in ((-.28, -2.46), (0, -2.65), (.28, -2.46))]; [rod((s*.18, -2.18, z), (s*.3, -1.5+.05*z, z), .014, 'steel', seg=5) for s in sides() for z in (1.85, 3.5)]
    # painted lettering wraps round the tank
    n0 = len(S.parts); sign('WATER', .62, (0, 0, 6.42), 'paint#f6f6f2', t=.02, bold=14)
    for p in S.parts[n0:]:
        dense(p, .12); l = p.V; d = l[:, 1]; a = l[:, 0]/1.77; r = 1.77-d; move(p, np.c_[r*np.sin(a), -r*np.cos(a), l[:, 2]]-l)
    scatter(16, 2.3, .1, 'stone#8a8478', sub=1, r0=1.0); [blades(10, .2, .24, (rand(-2, 2), rand(-2, 2), 0)) for i in range(10)]


@asset('tools', 'conveyor-belt-section', ID, 'factory automation machine')
def _():
    y, g = 'paint#dca028', 'gunmetal'
    for s in sides():       # C-channel side frames
        extr([(0, 0), (.055, 0), (.055, .012), (.012, .012), (.012, .158), (.055, .158), (.055, .17), (0, .17)] if s > 0 else [(0, 0), (0, .17), (-.055, .17), (-.055, .158), (-.012, .158), (-.012, .012), (-.055, .012), (-.055, 0)], 2.4, (s*.372, 0, .58), y, 'xz', b=0)
        for i in range(9):
            bolt(.015, (s*.386, -1.0+i*.25, .665), 'x' if s > 0 else '-x')
        for q in (-.9, .9):
            rbox(.06, .1, .58, (s*.4, q, .03), g, r=.01, n=1); rbox(.14, .16, .015, (s*.41, q, 0), 'steel', r=.005, n=1); [bolt(.012, (s*.41+a*.045, q+b*.055, .015), 'z') for a, b in ((-1, -1), (1, 1))]; beam((s*.4, q*.93, .3), (s*.4, q*.62, .6), .03, .04, g)
            [bolt(.012, (s*.43, q, z), 'x' if s > 0 else '-x') for z in (.5, .56)]
        # guide rail on brackets
        tube([(s*.36, -1.2, .86), (s*.36, 1.2, .86)], .013, 'chrome', 10, 0); [tube([(s*.43, q, .7), (s*.43, q, .86), (s*.37, q, .86)], .009, g, 7, 2) for q in (-1.0, -.35, .35, 1.0)]
    [rbox(.76, .05, .06, (0, q, .2), g, r=.008, n=1) for q in (-.9, .9)]
    # belt: ribbed loop with drums at both ends
    a = lambda t: [(1.12+.078*math.sin(x), .65+.078*math.cos(x)) for x in t]
    o = [(q, .728) for q in np.linspace(-1.12, 1.12, 48)]+a(np.linspace(.2, math.pi-.2, 9))+[(q, .572) for q in np.linspace(1.12, -1.12, 16)]+[(-q, z) for q, z in a(np.linspace(math.pi-.2, .2, 9))]
    i_ = np.array([(q*(1.12/1.12 if abs(q) <= 1.12 else 1), z) for q, z in o]); inn = np.array([(q if abs(q) <= 1.12 else np.sign(q)*(1.12+(abs(q)-1.12)*.86), .65+(z-.65)*.88) for q, z in o])
    extr(np.array(o)[::-1], .69, (0, 0, 0), 'rubber', 'yz', b=0, holes=[inn]); [box(.67, .014, .008, (0, -1.08+k*.09, .727), 'rubber#3a3c40', b=0) for k in range(25)]
    [cyl(.066, .72, (0, q, .65), 'steel', axis='x', seg=26) for q in (-1.12, 1.12)]; [cyl(.03, .73, (0, -.9+k*.3, .682), 'chrome', axis='x', seg=14) for k in range(7)]; [cyl(.015, .86, (0, q, .65), 'steel', axis='x', seg=12) for q in (-1.12, 1.12)]; [rbox(.05, .1, .1, (s*.41, q, .6), g, r=.015, n=1) for s in sides() for q in (-1.12, 1.12)]
    # parcels
    for i, (q, rz) in enumerate(((-.68, -9), (.68, 11))):
        with at(0, q, .736, (0, 0, rz)):
            p = rbox(.37, .33, .27, m='paper~.35#b08a5c', r=.008, n=1, nd=4); rough(p, .0015, 9); box(.055, .336, .273, (0, 0, .002), 'paper~.35#dcc090', b=0); box(.13, .003, .085, (-.1, -.166, .12), 'leaf#f4f2ec', b=0); [box(.004+.004*(k % 3), .002, .035, (-.15+k*.0115, -.168, .13), 'black', b=0) for k in range(9)]; extr([(0, .0), (.022, .03), (.01, .03), (.01, .06), (-.01, .06), (-.01, .03), (-.022, .03)], .002, (.13, -.1655, .16), 'black', b=0)
    with at(0, 0, .736, (0, 0, 3)):
        extr(rrect(.44, .32, .03, 4), .22, m='plastic#2f7fc8', plane='xy', b=.006, holes=[rrect(.41, .29, .02, 4)]); box(.42, .3, .02, (0, 0, .002), 'plastic#2f7fc8', b=0); extr(rrect(.47, .35, .035, 4), .02, (0, 0, .2), 'plastic#2f7fc8', 'xy', b=.004, holes=[rrect(.41, .29, .02, 4)]); [box(.012, .335, .19, (x, 0, .01), 'plastic#2f7fc8', b=0) for x in (-.14, 0, .14)]
        for k in range(9):
            with at(-.13+(k % 3)*.13, -.08+(k//3)*.08, .06+rand(0, .05), (rand(-40, 40), rand(-40, 40), rand(0, 90))):
                extr(gear(12, .055, .012), .022, m='steel' if k % 2 else 'brass', plane='xy', b=.002, holes=[circ(.018, 10)]) if k < 5 else rbox(.09, .06, .05, m='steel', r=.01)
    # gear motor, chain box and controls
    with at(.5, .72, .5):
        rbox(.13, .2, .2, (.0, 0, .02), g, r=.025); lathe([(0, 0), (.075, 0), (.085, .02), (.085, .24), (.07, .27), (0, .27)], (.03, .0, .02), 'paint#33688c', 22, FACE['-z']); [box(.006, .02, .2, (.03+.088*math.cos(t), .088*math.sin(t), -.21), 'paint#33688c', (0, 0, math.degrees(t)+90), b=0) for t in np.arange(16)*TAU/16]; rbox(.07, .09, .07, (.12, 0, -.13), 'paint#33688c', r=.012, n=1)
    hose([(.62, .72, .4), (.66, .5, .35), (.56, .2, .4), (.47, -.1, .48)], .011, 'rubber', ribs=26, seg=8)
    with wall((.47, -.35, .56), 'x'):
        rbox(.26, .2, .09, (0, 0, 0), 'paint#e8eaea', r=.015); 
        for x, m in ((-.08, 'gloss#2fae4a'), (0, 'gloss#e8eaea')):
            lathe([(.024, 0), (.024, .008), (.018, .01), (.018, .02), (0, .022)], (x, -.03, .088), m, 16)
        lathe([(.03, 0), (.03, .006), (.014, .008), (.014, .025), (.027, .03), (.025, .042), (0, .046)], (.08, -.03, .088), 'gloss#d02a24', 18); [ball(.009, (x, .055, .09), m, seg=8, rows=5) for x, m in ((-.08, 'glow#4ae06a*1.6'), (0, 'glow#ffb02a*1.4'))]
    with wall((0, -1.205, .665)):
        pass


@asset('tools', 'robot-arm-industrial', ID+' mech-combat', 'welding factory machine')
def _():
    o, d, st = 'paint#ec7a1a', 'gunmetal', 'steel'
    rbox(1.05, 1.05, .05, m=st, r=.03, n=1); [bolt(.03, (x*.44, y*.44, .05), 'z') for x in sides() for y in sides()]
    lathe([(0, .05), (.4, .05), (.42, .07), (.42, .1), (.36, .14), (.33, .28), (.35, .31), (.35, .35), (0, .35)], m=o, seg=44, sm=1); [bolt(.018, (.39*math.cos(a), .39*math.sin(a), .1), 'z') for a in np.arange(12)*TAU/12]; hose([(.3, .24, .2), (.46, .36, .22), (.55, .5, .08), (.5, .75, .03)], .032, 'rubber', ribs=26)
    def motor(at_, face, r=.1, L=.22):
        with at(*at_, rot=FACE[face]):
            lathe([(r*1.25, 0), (r*1.25, .03), (r, .035), (r, L*.55), (r*.92, L*.58), (r*.92, L*.94), (r*.8, L), (0, L)], m=d, seg=28); [box(r*.12, r*.05, L*.42, (r*.99*math.cos(a), r*.99*math.sin(a), .04), d, (0, 0, math.degrees(a)), b=0) for a in np.arange(14)*TAU/14]; rbox(r*.8, r*.7, L*.35, (0, r*.95, L*.55), d, r=.012, n=1); cyl(r*.16, .05, (0, r*1.5, L*.72), 'black', axis='y', seg=10)
    def joint(r, w, at_=(0, 0, 0), m=o):
        with at(*at_, rot=(0, 90, 0)):
            lathe([(0, -w/2), (r*.8, -w/2), (r*.86, -w/2+.015), (r*.98, -w/2+.02), (r, -w/2+.045), (r, w/2-.045), (r*.98, w/2-.02), (r*.86, w/2-.015), (r*.8, w/2), (0, w/2)], m=m, seg=40)
            for s in sides():
                with at(0, 0, s*w/2, FACE['z' if s > 0 else '-z']):
                    lathe([(r*.62, 0), (r*.6, .012), (r*.2, .016), (0, .016)], m=st, seg=30); [bolt(r*.07, (r*.45*math.cos(a), r*.45*math.sin(a), .012), 'z', d) for a in np.arange(8)*TAU/8]
    with node('base', 0, 0, .35):
        lathe([(.34, 0), (.34, .05), (.3, .07), (0, .07)], m=d, seg=40)
        sdf([((0, .03, .1), None, (.27, .3, .1), 0, '#ec7a1a'), ((-.2, -.02, .12), (-.22, -.05, .35), .1, .15, '#ec7a1a'), ((.2, -.02, .12), (.22, -.05, .35), .1, .15, '#ec7a1a'), ((0, .2, .12), (0, .16, .3), .16, .1, '#ec7a1a')], .06, 40, 'gloss#ffffff'); [joint(.2, .14, (s*.24, -.05, .36)) for s in sides()]; motor((.31, -.05, .36), 'x', .1, .26); motor((0, .24, .1), 'z', .085, .28)
        with node('upper_arm', 0, -.05, .36, (12, 0, 0)):
            joint(.2, .3, m=d)
            for s in sides():       # twin box-section arm
                body_ = spline([(-.18, -.02), (0, -.19), (.18, -.02), (.165, .4), (.135, 1.08), (0, 1.27), (-.135, 1.08), (-.165, .4)], 5, True); extr(body_, .085, (s*.095, 0, 0), o, 'yz', b=.016, holes=[spline([(-.06, .32), (.06, .32), (.05, .85), (-.05, .85)], 4, True)])
            [rod((-.1, y, z), (.1, y, z), .035, d, seg=12) for y, z in ((0, .2), (0, .95))]; joint(.165, .34, (0, 0, 1.1), d); motor((-.17, 0, 1.1), '-x', .085, .22)
            hose([(.16, .16, .12), (.24, .2, .5), (.24, .14, .9), (.2, .02, 1.28)], .026, 'rubber', ribs=40); [rbox(.05, .07, .03, (.2, .17, z), d, r=.008, n=1) for z in (.4, .75)]
            with node('forearm', 0, 0, 1.1, (-100, 0, 0)):
                sdf([((0, 0, -.12), (0, 0, .2), .17, .15, '#ec7a1a'), ((0, .06, -.2), None, (.15, .12, .1), 0, '#ec7a1a')], .05, 34, 'gloss#ffffff'); lathe([(.15, .2), (.155, .22), (.155, .26), (.13, .29), (.098, .92), (.115, .94), (.115, .99), (0, .99)], m=o, seg=34); [torus(.135, .007, (0, 0, z), d, seg=30, seg2=5) for z in (.275,)]; motor((0, .08, -.24), '-z', .07, .17)
                [rbox(.05, .16, .2, (s*.095, 0, .92), o, r=.02) for s in sides()]; joint(.09, .27, (0, 0, 1.05), d); hose([(.12, .12, .1), (.17, .16, .45), (.14, .15, .8), (.1, .12, 1.0)], .02, 'rubber', ribs=34)
                with node('tool', 0, 0, 1.05, (-65, 0, 0)):
                    lathe([(.07, .02), (.075, .12), (.06, .14), (.085, .15), (.085, .18), (0, .18)], m=o, seg=26); lathe([(.09, .18), (.09, .21), (.06, .22), (0, .22)], m=st, seg=26); [bolt(.008, (.075*math.cos(a), .075*math.sin(a), .21), 'z', d) for a in np.arange(6)*TAU/6]; rbox(.34, .12, .09, (0, 0, .22), d, r=.018); rbox(.3, .012, .03, (0, -.063, .25), 'paint#f0c020', r=.005, n=1); [rod((-.15, y, .325), (.15, y, .325), .01, 'chrome', seg=9) for y in (-.035, .035)]
                    for s in sides():
                        extr(np.array([(s*(.12), .3), (s*.165, .3), (s*.165, .44), (s*.075, .56), (s*.03, .56), (s*.03, .5), (s*.115, .42)])[::s], .08, (0, .04, 0), st, b=.008); box(.008, .07, .055, (s*.028, 0, .503), 'rubber', b=0); tube([(s*.1, .06, .28), (s*.06, .11, .2), (s*.03, .1, .08)], .007, 'rubber#2f7fd8', 6, 4)
    # safety marking and cabinet cable
    with wall((0, -.355, .2)):
        plate(.2, .09, .02, 'paint#f0c020', r=.01); extr([(-.06, -.03), (-.02, -.03), (-.04, .015)], .004, (0, 0, .019), 'black', 'xy', b=0)


@asset('tools', 'generator-diesel-portable', ID+' survival-crafting', 'power engine machine')
def _():
    r, k = 'paint#c8281e', 'gloss#17181b'
    for s in sides():
        tube([(s*.31, -.44, .08), (s*.31, .3, .08), (s*.31, .46, .14), (s*.31, .46, .6), (s*.31, .4, .66), (s*.31, -.4, .66), (s*.31, -.46, .6), (s*.31, -.46, .14)], .0175, k, 12, 4, True)
        with at(s*.37, .3, .095, FACE['x' if s > 0 else '-x']):
            tyre(.095, .06, .05, seg=30, tread=22); lathe([(.052, -.02), (.052, .02), (.03, .012), (.022, .03), (0, .032)], m='paint#dcdcd8', seg=20)
        rbox(.05, .05, .08, (s*.24, -.34, 0), 'rubber', r=.012, n=1); rod((s*.24, -.34, .07), (s*.31, -.34, .08), .012, k, seg=8)
        tube([(s*.31, -.46, .36), (s*.31, -.56, .4), (s*.31, -.62, .5)], .014, k, 9, 4) if False else None
    [rod((-.31, y, .66), (.31, y, .66), .0165, k, seg=12) for y in (-.38, .38)]; [rod((-.31, y, .08), (.31, y, .08), .0165, k, seg=12) for y in (-.3, .1, .28)]; rod((-.39, .3, .095), (.39, .3, .095), .01, 'steel', seg=10); rbox(.5, .5, .015, (0, -.02, .1), k, r=.005, n=1); [cyl(.022, .035, (x*.18, y, .112), 'rubber', seg=12) for x in sides() for y in (-.2, .18)]
    # fuel tank with pressed seam, cap and gauge
    rbox(.5, .72, .1, (0, 0, .47), r, r=.045, n=4); rbox(.5, .72, .12, (0, 0, .53), r, r=.055, n=4, taper=.94); rbox(.535, .755, .012, (0, 0, .535), r, r=.005, n=1); lathe([(.05, 0), (.05, .012), (.042, .014), (.042, .03), (.036, .036), (0, .036)], (.1, .08, .648), 'black', 28, flute=(14, .04)); lathe([(.028, 0), (.03, .008), (.024, .01), (0, .008)], (-.1, .08, .65), 'chrome', 20); box(.03, .004, .001, (-.1, .08, .6585), 'gloss#c8281e', (0, 0, 35), b=0)
    # engine: crankcase, finned head, recoil starter, exhaust
    rbox(.3, .24, .2, (-.01, .16, .13), d := 'gunmetal', r=.03); [rbox(.2-.012*abs(i-3), .25, .011, (.02, .16, .3+i*.021), 'steel', r=.004, n=1) for i in range(7)]; rbox(.13, .16, .15, (.02, .16, .3), d, r=.01, n=1); rbox(.14, .2, .05, (-.17, .16, .26), 'black', r=.02); hose([(.1, .16, .4), (.2, .1, .38), (.22, .1, .28), (.15, .1, .2)], .007, 'rubber', ends=None, seg=7)
    with at(0, .285, .25, FACE['y']):
        lathe([(0, .0), (.125, 0), (.13, .01), (.13, .05), (.115, .07), (.05, .078), (.045, .085), (0, .085)], m=r, seg=36); [box(.012, .05, .006, (.088*math.cos(a), .088*math.sin(a), .072), 'black', (0, 0, math.degrees(a)-90), c=True, b=0) for a in np.arange(14)*TAU/14]; rbox(.07, .02, .02, (0, -.1, .085), 'black', r=.008)
    lathe([(0, 0), (.05, 0), (.062, .015), (.062, .23), (.05, .245), (0, .245)], (.2, .03, .36), 'steel', 24, FACE['y']); [box(.004, .16, .008, (.262, .15, .33+i*.02), 'black', b=0) for i in range(4)]; tube([(.2, .27, .36), (.2, .32, .36), (.22, .36, .37)], .016, 'chrome', 12, 4); tube([(.09, .16, .34), (.14, .14, .36), (.18, .12, .36)], .018, 'steel', 10, 3)
    # alternator
    lathe([(0, 0), (.09, 0), (.13, .02), (.135, .05), (.135, .23), (.12, .26), (0, .26)], (0, .04, .25), d, 32, FACE['-y']); [box(.008, .17, .012, (.137*math.cos(a), -.1, .25+.137*math.sin(a)), d, (0, -math.degrees(a), 0), c=True, b=0) for a in np.arange(20)*TAU/20]
    # control panel
    rbox(.44, .07, .3, (0, -.385, .13), 'plastic#23262b', r=.015)
    with wall((0, -.42, .28)):
        plate(.41, .27, .006, 'gloss#e6e8e8', r=.012, screws=.005)
        for i in range(3):
            with at(-.13+i*.13, -.06, .006):
                lathe([(.042, 0), (.044, .008), (.036, .012), (.033, .004), (0, .004)], m='black' if i < 2 else 'gloss#2468b8', seg=26); [box(.006, .014, .004, (x, y, .004), 'brass', (0, 0, q), b=0) for x, y, q in ((-.012, .006, 0), (.012, .006, 0), (0, -.014, 90))]
        lathe([(.034, 0), (.036, .008), (.031, .012), (.029, .008), (0, .008)], (-.14, .06, .006), 'chrome', 26); cyl(.028, .002, (-.14, .06, .014), 'white', seg=22); [box(.002, .006, .001, (-.14+.022*math.cos(a), .06+.022*math.sin(a), .0165), 'black', (0, 0, math.degrees(a)-90), b=0) for a in np.linspace(-.3, math.pi+.3, 9)]; beam((-.14, .054, .0175), (-.128, .078, .0175), .002, .001, 'gloss#d02a24'); rbox(.045, .035, .014, (-.03, .06, .004), 'gloss#d02a24', r=.004); box(.03, .003, .001, (-.03, .066, .018), 'white', b=0); [lathe([(.011, 0), (.011, .006), (.007, .012), (0, .013)], (x, .06, .006), m, 12) for x, m in ((.04, 'glow#4ae06a*1.6'), (.075, 'glow#ffb02a*1.3'))]; lathe([(.02, 0), (.02, .005), (.015, .006), (.013, .02), (0, .02)], (.135, .06, .006), 'black', 18); box(.004, .02, .002, (.135, .065, .026), 'white', b=0)
    sign('5.5 kW', .06, (0, -.372, .5), 'gloss#f4f4f2', t=.004, bold=10) if False else [sign('5500', .075, (s*.2535, .0, .535), 'gloss#f4f4f2', (0, 0, s*90), t=.004, bold=12) for s in sides()]
    tube([(-.31, -.44, .36), (-.31, -.6, .4), (-.31, -.66, .52), (.31, -.66, .52), (.31, -.6, .4), (.31, -.44, .36)], .0135, k, 10, 4); lash((-.14, -.66, .52), (.14, -.66, .52), .018, .006, 'rubber')


@asset('tools', 'pallet-jack-loaded', ID, 'warehouse pump truck boxes')
def _():
    y = 'paint#dca028'
    for s in sides():
        extr([(-.075, 0), (.075, 0), (.075, .05), (-.075, .05)], 1.15, (0, 0, 0), y, 'xz', b=.004) if False else None
        rbox(.16, 1.16, .05, (s*.18, .1, .09), y, r=.012, n=2, nd=(1, 6, 1)); body([(.6, .115, .08, .025, .022, s*.18), (.68, .11, .076, .022, .02, s*.18), (.74, .1, .05, .012, .012, s*.18)], 6, 16, y, 5); rbox(.084, .16, .06, (s*.18, .5, .045), 'gunmetal', r=.01, n=1); [lathe([(0, -.045), (.036, -.045), (.04, -.04), (.04, .04), (.036, .045), (0, .045)], (s*.18, q, .04), 'plastic#d8d0b8', 20, (0, 90, 0)) for q in (.46, .56)]; rod((s*.18, .5, .07), (s*.18, -.45, .11), .012, 'steel', seg=8)
        lathe([(0, -.03), (.09, -.03), (.095, -.022), (.095, .022), (.09, .03), (0, .03)], (s*.065, -.71, .095), 'plastic#2a2c30', 28, (0, 90, 0)); lathe([(.05, 0), (.045, .006), (.02, .004), (0, .01)], (s*.095, -.71, .095), 'steel', 18, FACE['x' if s > 0 else '-x'])
    rbox(.52, .1, .34, (0, -.52, .09), y, r=.02); extr([(-.25, .42), (.25, .42), (.14, .56), (-.14, .56)], .05, (0, -.5, 0), y, b=.01); rbox(.2, .16, .1, (0, -.64, .16), y, r=.025); cyl(.055, .22, (0, -.7, .2), 'gunmetal', seg=24, b=.008); cyl(.028, .16, (0, -.7, .4), 'chrome', seg=18); rbox(.11, .13, .05, (0, -.67, .54), 'gunmetal', r=.015); rod((-.12, -.71, .095), (.12, -.71, .095), .014, 'steel', seg=10); sign('2500 kg', .05, (0, -.573, .33), 'black', t=.003, bold=9)
    with node('handle', 0, -.74, .35, (18, 0, 0)):
        cyl(.03, .16, (0, 0, -.02), 'gunmetal', axis='x', seg=18); rod((0, 0, 0), (0, 0, .72), .021, y, seg=16); tube([(0, 0, .7), (-.09, 0, .74), (-.15, 0, .82), (-.15, 0, .92), (-.09, 0, .97), (.09, 0, .97), (.15, 0, .92), (.15, 0, .82), (.09, 0, .74)], .017, 'rubber', 11, 4, True); lash((-.06, 0, .97), (.06, 0, .97), .0195, .005, 'rubber'); tube([(0, -.012, .76), (.01, -.03, .84), (0, -.02, .93)], [.007, .008, .01], 'gloss#d02a24', 9, 4); coil(.028, .005, 9, (0, 0, .03), 'steel')
    # pallet
    for i in range(7):
        w = .1 if i not in (0, 3, 6) else .135
        board(.98, w, .022, (0, -.38+i*.16, .264), 'pine', tone=.3); [rivet(.005, (x*.42, -.38+i*.16+q*.025, .285), 'z', 'steel') for x in (-1, 0, 1) for q in sides()]
    for x in (-.43, 0, .43):
        [rbox(.1, .13, .09, (x, q, .172), 'pine', r=.006, n=1) for q in (-.36, .1, .56)]; board(.1, 1.08, .02, (x, .1, .15), 'pine')
    # cartons, strapped and labelled
    for k in range(2):
        for i in range(2):
            for j in range(2):
                with at((i-.5)*.462, .1+(j-.5)*.485, .288+k*.335, (0, 0, rand(-2.2, 2.2))):
                    c = 'paper~.35#b48c5c' if (i+j+k) % 2 else 'paper~.35#a88052'; p = rbox(.45, .47, .33, m=c, r=.007, n=1, nd=4); rough(p, .001, 5); box(.06, .477, .333, (0, 0, .003), 'paper~.35#dcc090', b=0)
                    if j == 0:
                        box(.13, .003, .09, (-.13, -.236, .19), 'leaf#f4f2ec', b=0); [box(.003+.003*(q % 3), .002, .035, (-.18+q*.0118, -.238, .2), 'black', b=0) for q in range(9)]; [extr([(x, .05), (x+.022, .08), (x+.009, .08), (x+.009, .115), (x-.009, .115), (x-.009, .08), (x-.022, .08)], .002, (0, -.2355, 0), 'black', b=0) for x in (.12, .18)]
                    if i == 1:
                        sign('FRAGILE', .035, (.2285, .02, .21), 'gloss#c8242a', (0, 0, 90), t=.002, bold=10)
    for y0 in (-.13, .33):
        P = [(-.468, y0, .27), (-.468, y0, .957), (.468, y0, .957), (.468, y0, .27)]; tube(P, .014, 'plastic#2f7fc8', 5, 0, flat=.12)


# ---- reptiles, amphibians and fish
RP = 'open-world-adventure survival-crafting tycoon virtual-pet'


@asset('creatures', 'crocodile-green', RP+' fishing', 'reptile alligator swamp')
def _():
    thrift(1.15); 
    P = [((0, .7, .3), (0, -.6, .32), .27, .27), ((0, .6, .2), (0, -.6, .2), .24, .24), ((0, -.6, .34), (0, -1.0, .37), .22, .18), ((0, -.98, .4), (0, -1.22, .4), .18, .13), ((0, .7, .3), (0, 1.7, .2), .23, .11), ((0, 1.7, .2), (.25, 2.55, .1), .11, .025)]
    # flat snout: boss at the nostrils, wavy lip line
    P += [((0, -1.2, .385), (0, -1.55, .345), .115, .085), ((0, -1.55, .345), (0, -1.86, .335), .085, .08), ((0, -1.86, .36), None, (.095, .085, .06))]
    for s in sides():
        P += [((s*.075, -1.2, .35), (s*.05, -1.85, .315), .075, .055), ((s*.075, -1.0, .23), (s*.03, -1.8, .165), .075, .042), ((s*.13, -.85, .3), None, (.09, .16, .12)), ((s*.095, -1.06, .53), None, (.062, .085, .055)), ((s*.04, -1.87, .41), None, (.026, .034, .022))]
        for y, d in ((-.5, -.13), (.6, .1)):
            P += [((s*.2, y, .28), (s*.47, y+d*.4+.03, .27), .115, .08), ((s*.47, y+d*.4+.03, .27), (s*.52, y+d, .06), .072, .05), ((s*.52, y+d, .05), (s*.575, y+d-.1, .035), .052, .04)]
            P += [((s*.55, y+d-.05, .035), (s*(.55+.12*math.sin(a)), y+d-.05-.13*math.cos(a), .022), .03, .017) for a in (-.75, -.25, .25, .8)]
    P += [((0, -1.0, .24), (0, -1.75, .17), .07, .04)]
    def col(V, N):
        k = waves(V, 3.2, 3); C = mix('#6a7a3e', '#39482a', .5+.55*k); C = lay(C, '#2c3820', np.clip(np.sin(V[:, 1]*9+k*1.2)*1.6-.6, 0, 1)*step(N[:, 2], -.2, .4)*.8); C = lay(C, '#cfc592', step(-N[:, 2]+.35*(V[:, 2] < .22), .15, .6)); inside = (V[:, 1] < -1.12) & (np.abs(V[:, 2]-(.265+.02*np.sin(V[:, 1]*14))) < .025) & (np.abs(V[:, 0]) < .1); return lay(C, '#c98a7a', inside*1.)
    V = beast(P, .022, 104, col, 'scale~.75#ffffff', bump=.0035, freq=26)
    for s in sides():
        eyeball(.042, (s*(flank(V, -1.075, .56)-.006), -1.075, .56), (s*1, -.45, .2), '#e0b428', 'slit', lid='#4c5a30')
        [ball(.011, (s*.04, -1.895, .425), 'black', s=(1, 1.4, .5), seg=8, rows=5)]
        for i in range(12):         # interlocking teeth
            t = i/11; y = -1.24-.6*t; x = s*(flank(V, y, .3-.012*t)-.004); h = .058+.03*(i % 3 == 0); rod((x, y, .31-.012*t), (x*1.02, y-.004, .31-.012*t-h), .0125, 'bone#f4eed8', .0015, 6)
            y -= .025; rod((x*.93, y, .235-.055*t), (x*1.0, y, .235-.055*t+h*.85), .011, 'bone#f4eed8', .0015, 6)
        for y, d in ((-.5, -.13), (.6, .1)):
            [claw((s*(.55+.12*math.sin(a)), y+d-.05-.13*math.cos(a), .024), .055, .013, math.atan2(-math.cos(a), s*math.sin(a))) for a in (-.75, -.25, .25)]
    for i in range(20):             # keeled armour in rows down the back and tail
        y = -.62+i*.155; z = np.interp(y, [-.6, .7, 1.2, 1.7, 2.4], [.585, .568, .47, .315, .16]); w = np.interp(y, [-.6, .4, 1.2, 2.4], [.19, .2, .12, .03]); cx = .3*max(0, (y-1.7)/.85)
        for x in ((-1, -.34, .34, 1) if y < .95 else (-.45, .45) if y < 1.7 else (0,)):
            h = .05+.03*(y > .9)+.05*(y > 1.7); scute(.135, .105 if y < .95 else .07, h, (cx+x*w*.92, y, z-.012-.055*abs(x)**2*(y < .95)-.01), 'scale~.75#46562e', (0, x*24*(y < .95), 0))


@asset('creatures', 'cobra-king-raised', RP+' '+RPG, 'snake reptile venom')
def _():
    thrift(.9); q = spline([((.56-.028*t)*math.cos(t), (.52-.026*t)*math.sin(t), .065+.052*t/6+.025*max(0, t-6.4)) for t in np.linspace(0, 10.6, 20)]+[(-.12, .17, .36), (0, .13, .62), (0, .03, .95), (0, -.07, 1.17)], 8); from scipy.ndimage import gaussian_filter1d; q = gaussian_filter1d(np.array(q), 7, axis=0, mode='nearest'); n = len(q); T = np.linspace(0, 1, n)
    p = tube(q, list(np.interp(T, [0, .04, .2, .7, .9, 1], [.004, .018, .058, .086, .064, .055])), 'scale~.45#ffffff', 20, 0, soft=80); u = onpath(p, q); N = facing(p); V = p.local
    C = mix('#4c4a28', '#77713c', .5+.5*waves(V, 5, 2)); C = lay(C, '#d9cb8e', (np.sin(u*150+np.abs(waves(V, 2, 3))*.6) > .72)*.85); out = np.hypot(V[:, 0], V[:, 1]); raised = step(V[:, 2], .42, .55); C = lay(C, '#dccf9a', np.where(raised > .5, step(-N[:, 1], .35, .7), step(-N[:, 2], .35, .7))); p.tint = C
    # spread hood with a spectacle mark behind and belly bands in front
    rows = [(.52, .062, .112, .0), (.62, .1, .095, .25), (.74, .165, .068, .7), (.86, .212, .038, 1), (.97, .222, .005, 1.05), (1.07, .175, -.03, .8), (1.14, .1, -.062, .35), (1.19, .06, -.085, 0)]
    a = np.arange(36)*TAU/36; R = np.array(rows); R = np.stack([np.interp(np.linspace(0, 7, 60), range(8), R[:, i]) for i in range(4)], 1)
    R = gaussian_filter1d(R, 2.6, axis=0, mode='nearest'); p = outward(loft([np.c_[w*np.cos(a), y+(.052-.028*k)*np.sin(a)-.062*np.abs(np.cos(a))**2*k, np.full(36, z)] for z, w, y, k in R], 'scale~.45#ffffff', soft=75)); V = p.local; N = facing(p); w = np.interp(V[:, 2], R[:, 0], R[:, 1])
    C = mix('#5a562e', '#837c44', .5+.5*waves(V, 7, 2)); fr = N[:, 1] < .05; C = np.where(fr[:, None], lin('#e3d6a4'), C); cen = np.abs(V[:, 0]) < w*.42; C = lay(C, '#8a7a44', (fr & cen & (np.sin(V[:, 2]*170) > .3))*.9); C = lay(C, '#2e2a18', (fr & (np.abs(V[:, 2]-.79) < .022))*.9+(fr & (np.abs(V[:, 2]-.9) < .02))*.0)
    for s in sides():
        d = np.hypot(V[:, 0]-s*.095, V[:, 2]-.96); C = lay(C, '#efe4b8', (~fr & (d < .052))*1.); C = lay(C, '#1c1a10', (~fr & (d < .03))*1.)
    C = lay(C, '#efe4b8', (~fr & (np.abs(V[:, 2]-.885+.35*np.abs(V[:, 0])) < .012) & (np.abs(V[:, 0]) < .1))*1.); p.tint = C
    c, b = '#6a6536', '#dccf9a'
    P = [((0, -.07, 1.19), (0, -.17, 1.235), .066, .066, c), ((0, -.17, 1.238), (0, -.3, 1.222), .064, .038, c), ((0, -.15, 1.2), (0, -.285, 1.192), .055, .03, b), ((0, -.315, 1.215), None, (.036, .026, .021), 0, c)]
    for s in sides():
        P += [((s*.045, -.12, 1.205), None, (.036, .06, .034), 0, c), ((s*.04, -.215, 1.268), (s*.036, -.27, 1.25), .017, .012, c)]
    H = sdf(P, .018, 58, 'scale~.45#ffffff', cuts=[((0, -.33, 1.197), None, (.06, .13, .0045), 0, '#4a1a1a')]); worn(S.parts[-1], .3, 14)
    for s in sides():
        eyeball(.0155, (s*(flank(H, -.243, 1.247)-.002), -.243, 1.247), (s*1, -.55, .1), '#e0641a', 'round', lid='#4a4626', ps=.34); ball(.004, (s*.017, -.336, 1.222), 'black', seg=7, rows=5); rod((s*.018, -.312, 1.2), (s*.0175, -.315, 1.176), .0032, 'bone#f6f0dc', .0004, 6)
    tube([(0, -.31, 1.195), (0, -.36, 1.193), (0, -.405, 1.2)], .0045, 'gloss#a81e30', 7, 4); [tube([(0, -.4, 1.2), (s*.01, -.43, 1.207), (s*.026, -.462, 1.2)], [.0042, .003, .0008], 'gloss#a81e30', 6, 4) for s in sides()]


@asset('creatures', 'tortoise-giant', RP, 'turtle shell reptile slow')
def _():
    c = '#7d785c'
    P = [((0, .3, .3), (0, -.3, .3), .33, .33), ((0, -.42, .36), (0, -.8, .56), .13, .078), ((0, -.86, .6), (0, -.95, .59), .09, .078), ((0, -.95, .575), (0, -1.06, .55), .072, .04), ((0, .55, .27), (0, .78, .15), .06, .014)]
    for s in sides():
        P += [((s*.3, -.4, .34), (s*.46, -.5, .2), .15, .13), ((s*.46, -.5, .2), (s*.45, -.56, .05), .125, .12), ((s*.3, .4, .34), (s*.45, .5, .18), .15, .135), ((s*.45, .5, .18), (s*.44, .5, .05), .13, .125), ((s*.055, -.93, .645), None, (.04, .05, .03))]
    def col(V, N):
        k = waves(V, 6, 2); wr = np.abs(np.sin(V[:, 1]*44+V[:, 2]*30+2*waves(V, 4, 5))); C = mix('#8c866a', '#5f5b45', .5+.5*k); C = lay(C, '#4a4636', (wr < .22)*step(-V[:, 1], .5, .56)*(V[:, 1] > -.84)*.7); C = lay(C, '#b0a678', step(-V[:, 1], .85, 1.0)*.6); return lay(C, '#3a3628', (np.abs(V[:, 2]-(.545+.03*np.clip(-V[:, 1]-.95, 0, 1))) < .0065)*(V[:, 1] < -.92)*.9)
    H = beast(P, .034, 80, col, 'leather~.8#ffffff', bump=.007, freq=14); S.parts[-1].tint *= 1
    for s in sides():
        eyeball(.026, (s*(flank(H, -.965, .615)-.002), -.965, .615), (s*1, -.5, .1), '#3a2414', 'round', lid='#8a8468', ps=.5); ball(.008, (s*.02, front(H, s*.02, .57)-.001, .57), 'black', seg=8, rows=5)
        for y, yy in ((-.56, -1), (.5, 1)):
            for i in range(4):
                a = -math.pi/2+(i-1.5)*.5; p = ball(.03, (s*.45+.115*math.cos(a), y+.115*math.sin(a), .022), 'bone#6e6248', s=(.8, 1.1, .85), seg=12, rows=8, rot=(0, 0, math.degrees(a)+90))
            for i in range(9):    # horny scales on the forelegs
                y < 0 and (lambda zz, xx: ball(.027, (xx, front(H, xx, zz)+.004, zz), 'leather~.8#8a8264', s=(1, .5, .9), seg=9, rows=6))(.1+.048*(i//3), s*(.45+.052*((i % 3)-1+.5*(i//3 % 2))))
    # carapace: domed scutes with growth rings and deep seams, flared rim
    cen = [(0, y, 'v') for y in (-.47, -.24, 0, .24, .46)]+[(s*.36, y, 'c') for s in (-1, 1) for y in (-.34, -.11, .13, .36)]; mg = [(1.02*math.cos(t), 1.02*math.sin(t)*1.08) for t in (np.arange(22)+.5)*TAU/22]
    nr, na = 40, 100; A = np.linspace(0, TAU, na, endpoint=False); prof = np.array([(0, .57), (.18, .555), (.34, .5), (.48, .4), (.57, .27), (.62, .14), (.66, .06), (.71, .025), (.72, 0), (.66, -.02)]); u = np.linspace(0, 1, nr)
    rr, zz = np.interp(u, np.linspace(0, 1, 10), gaussian_filter1d_(prof[:, 0])), np.interp(u, np.linspace(0, 1, 10), gaussian_filter1d_(prof[:, 1])); rr[0] = .002
    X = rr[:, None]*np.cos(A)*.93; Y = rr[:, None]*np.sin(A)*1.08; Z = np.repeat(zz[:, None], na, 1); Q = np.stack([X, Y, Z], -1).reshape(-1, 3); inner = np.array([(x*1.0, y*1.12) for x, y, _ in cen]); e = Q[:, :2]/[.93, 1.08]; rad = np.hypot(*e.T); ring_ = rad > .56
    D = np.linalg.norm(Q[:, None, :2]*[1, .92]-inner[None]*[1.05, .92], axis=2); D.sort(1); seam = D[:, 1]-D[:, 0]; ang = (np.arctan2(e[:, 1], e[:, 0])*22/TAU) % 1; seam = np.where(ring_, np.minimum(np.minimum(ang, 1-ang)*.18, (rad-.56)*1.4), np.minimum(seam, (.56-rad)*1.4)); core = np.where(ring_, .07-np.minimum(seam, .07), D[:, 0])
    n = np.c_[Q[:, :2]*1.2, np.maximum(Q[:, 2], .05)*1.3]; n /= np.linalg.norm(n, axis=1)[:, None]; hgt = np.where(ring_, .012, .035)*step(seam, 0, .05)+.03*np.clip(1-core/.17, 0, 1)+.0045*np.sin(core*170); Q2 = Q+n*hgt[:, None]; Q2[:, 2] += .27
    F = [(i*na+j, (i+1)*na+j, (i+1)*na+(j+1) % na) for i in range(nr-1) for j in range(na)]+[(i*na+j, (i+1)*na+(j+1) % na, i*na+(j+1) % na) for i in range(nr-1) for j in range(na)]
    p = emit(Q2, F, 'bone#ffffff', soft=70); p.tint = lay(lay(mix('#8c6c34', '#b99a55', np.clip(1-core/.13, 0, 1)+.15*np.sin(core*170)), '#3a2c18', 1-step(seam, .002, .03)), '#5a4220', .4*np.clip(waves(Q, 5, 3), 0, 1))
    lathe([(0, .2), (.5, .2), (.63, .245), (.6, .262), (0, .262)], m='bone#b8a468', seg=36, rot=(0, 0, 0)) if False else ball(1, (0, 0, .27), 'bone#b8a468', s=(.6, .7, .1), seg=36, rows=12)


@asset('creatures', 'chameleon-on-branch', RP, 'lizard reptile rainbow jungle')
def _():
    thrift(1.1); timber_ = [(0, 1.0, .27), (.02, .55, .33), (0, .1, .355), (-.01, -.35, .34), (.05, -.7, .37), (.1, -1.0, .43)]
    p = tube(timber_, [.052, .058, .062, .056, .05, .03], 'bark#7a5c40', 16, 7); rough(p, .006, 14); tube([(.03, -.62, .36), (.14, -.74, .47), (.17, -.86, .6)], [.03, .021, .01], 'bark#7a5c40', 10, 5); tube([(0, .7, .32), (-.12, .82, .4), (-.2, .86, .52)], [.03, .02, .008], 'bark#7a5c40', 10, 5)
    for (x, y, z), n in (((.17, -.86, .6), 4), ((-.2, .86, .52), 4), ((.1, -1.0, .43), 5), ((0, 1.0, .27), 2)):
        [leaf(rand(.15, .22), rand(.07, .1), (x, y, z), 'leaf#4c9a38', (0, rand(-35, 5), i*360/n+rand(-20, 20)), droop=.35, t=.002, n=8) for i in range(n)]
    P = [((0, .24, .6), (0, -.16, .655), .105, .135), ((0, .2, .66), (0, -.1, .72), .07, .09), ((0, .1, .55), None, (.1, .19, .1)), ((0, -.2, .7), (0, -.36, .745), .1, .088), ((0, -.4, .745), (0, -.575, .7), .082, .032), ((0, -.4, .7), (0, -.55, .668), .06, .028), ((0, -.37, .815), (0, -.225, .885), .055, .022), ((0, -.33, .8), (0, -.2, .83), .06, .03)]
    for s in sides():
        for y in (-.15, .19):
            P += [((s*.07, y, .6), (s*.17, y+.05, .54), .038, .028), ((s*.17, y+.05, .54), (s*.075, y-.02, .425), .027, .022), ((s*.075, y-.02, .425), (s*.05, y-.055, .335), .025, .017), ((s*.075, y-.02, .425), (s*.045, y+.03, .335), .025, .017)]
        P += [((s*.075, -.44, .785), None, (.045, .046, .046)), ((s*.05, -.52, .75), (s*.06, -.33, .845), .012, .016)]
    def col(V, N):
        k = waves(V, 7, 3); C = mix('#2f9a4a', '#7ccc4a', .5+.6*k); band = np.sin(V[:, 1]*27+V[:, 2]*5+k); C = lay(C, '#1f7a8a', step(band, .25, .8)*(V[:, 1] > -.3)*.9); C = lay(C, '#f0d048', step(-band, .7, .95)*(V[:, 1] > -.3)*.9); C = lay(C, '#e88a2a', step(V[:, 2], .83, .9)*.9); C = lay(C, '#d86a3a', ((np.abs(V[:, 1]+.44) < .05) & (np.abs(V[:, 2]-.785) < .05) & (np.abs(V[:, 0]) > .085))*.6); C = lay(C, '#c8e08a', step(-N[:, 2], .3, .8)*.6); return lay(C, '#1a5030', ((np.abs(V[:, 2]-(.705-.15*(V[:, 1]+.5)*-1*.2)) < .004) & (V[:, 1] < -.4) & (np.abs(N[:, 0]) > .4))*.8)
    H = beast(P, .02, 104, col, 'scale~.3#ffffff', bump=.0022, freq=60)
    for s in sides():       # turret eyes
        with at(s*(flank(H, -.45, .787)-.012), -.45, .787, (0, 0, 0)):
            p = lathe([(.045, -.012), (.043, .004), (.034, .016), (.018, .024), (.011, .0255), (0, .024)], m='scale~.3#e0c050', seg=24, rot=(90, 0, 72*s if s > 0 else -72), sm=2); rough(p, .001, 120)
            with at(rot=(90, 0, 72*s)):
                ball(.0105, (0, 0, .0205), 'gloss#0a0a0c', seg=12, rows=8); ball(.0025, (.003, .004, .0295), 'glow#ffffff', seg=6, rows=4)
    t = np.linspace(0, 12.5, 90); q = np.array([(0, .27, .625), (0, .36, .61)]+[(.012*math.sin(a*.5), .5+(.165-.0112*a)*math.sin(a), .425+(.175-.0115*a)*math.cos(a)) for a in t]); p = tube(q, list(np.interp(np.linspace(0, 1, len(q)), [0, .1, .5, 1], [.075, .055, .028, .01])), 'scale~.3#ffffff', 14, 0, soft=80); u = onpath(p, q); p.tint = lay(lay(mix('#4cb04a', '#2c8a62', u), '#1f7a8a', step(np.sin(u*75), .3, .8)*.9), '#f0d048', step(-np.sin(u*75), .75, .95)*.8); rough(p, .0012, 60)
    [rod((0, -.24+i*.028, .795-.0055*i-.0011*(i-5)**2*.2), (0, -.226+i*.028, .822-.0055*i-.0003*i), .0085, 'scale~.3#e8d468', .001, 6) for i in range(18)]; [rod((0, -.3-.018*i, .66-.002*i), (0, -.302-.018*i, .635-.002*i), .006, 'scale~.3#e8d468', .001, 5) for i in range(9)]


@asset('creatures', 'iguana-spiny', RP, 'lizard reptile desert')
def _():
    thrift(1.1)
    P = [((0, .3, .21), (0, -.28, .25), .115, .135), ((0, .22, .16), (0, -.24, .18), .1, .115), ((0, -.33, .29), (0, -.53, .37), .092, .078), ((0, -.56, .395), (0, -.67, .38), .08, .062), ((0, -.67, .372), (0, -.765, .352), .058, .036), ((0, -.58, .34), (0, -.74, .325), .05, .03), ((0, -.56, .28), None, (.014, .075, .075)), ((0, .33, .2), (.08, .85, .09), .1, .05), ((.08, .85, .09), (.02, 1.35, .045), .05, .026), ((.02, 1.35, .045), (-.17, 1.85, .03), .026, .006)]
    for s in sides():
        P += [((s*.055, -.55, .345), None, (.035, .05, .04)), ((s*.05, -.68, .422), (s*.052, -.58, .438), .014, .018)]
        for y, d in ((-.25, -.1), (.28, .12)):
            P += [((s*.09, y, .21), (s*.26, y+d*.6+.04, .22), .055, .038), ((s*.26, y+d*.6+.04, .22), (s*.29, y+d*.3, .05), .034, .023), ((s*.29, y+d*.3, .045), (s*.31, y+d*.3-.05, .03), .024, .018)]
            P += [((s*.305, y+d*.3-.04, .028), (s*(.305+.085*math.sin(a)), y+d*.3-.04-.085*math.cos(a)*k, .02), .012, .0065) for a, k in ((-.7, .8), (-.25, 1.1), (.2, 1.2), (.65, 1.05), (1.35, .7))]
    def col(V, N):
        k = waves(V, 6, 3); C = mix('#86a552', '#566f34', .5+.6*k); C = lay(C, '#3a4a28', step(np.sin(V[:, 1]*21+k*.7), .5, .85)*(np.where(V[:, 1] > .32, 1., .55))*step(N[:, 2]+np.abs(N[:, 0]), .1, .5)); C = lay(C, '#d9d3a0', step(-N[:, 2], .25, .75)); C = lay(C, '#c8743a', ((np.abs(V[:, 0]) < .022) & (V[:, 1] < -.48) & (V[:, 2] < .325))*.75); C = lay(C, '#b8c890', step(-V[:, 1], .55, .7)*.55); return lay(C, '#2c3820', ((np.abs(V[:, 2]-(.348+.02*(V[:, 1]+.7))) < .0045) & (V[:, 1] < -.57) & (np.abs(N[:, 0])+np.abs(N[:, 1]) > .5))*.9)
    H = beast(P, .013, 112, col, 'scale~.3#ffffff', bump=.0025, freq=55)
    for s in sides():
        eyeball(.019, (s*(flank(H, -.632, .412)-.003), -.632, .412), (s*1, -.35, .15), '#e0962a', 'round', lid='#5c7238', ps=.36); lathe([(0, 0), (.026, 0), (.024, .005), (0, .009)], (s*(flank(H, -.545, .335)-.003), -.545, .335), 'scale~.3#c8d8a0', 18, FACE['x' if s > 0 else '-x']); ball(.005, (s*.022, front(H, s*.022, .37)-.001, .37), 'black', seg=7, rows=5)
        for i in range(7):
            ball(.011-.0008*i, (s*(flank(H, -.575-.022*i, .333)-.002), -.575-.022*i, .333), 'scale~.3#a8bc78', s=(.6, 1, 1), seg=8, rows=6)
        for y, d in ((-.25, -.1), (.28, .12)):
            [claw((s*(.305+.085*math.sin(a)), y+d*.3-.04-.085*math.cos(a)*k, .021), .03, .006, math.atan2(-math.cos(a), s*math.sin(a))) for a, k in ((-.7, .8), (-.25, 1.1), (.2, 1.2), (.65, 1.05), (1.35, .7))]
    for i in range(44):         # crest of curved spines
        y = -.6+i*.036; z = np.interp(y, [-.6, -.45, -.25, 0, .3, .6, .95], [.455, .425, .383, .372, .312, .2, .125]); h = np.interp(y, [-.6, -.42, -.15, .3, .95], [.035, .115, .13, .08, .02])*(1-.18*(i % 2)); x = np.interp(y, [.33, .85, 1], [0, .08, .065]); p = tube([(x, y-.006, z-.012), (x, y+.012, z+h*.55), (x, y+.05*h/.1, z+h)], [.0115, .008, .0008], 'scale~.3#ffffff', 6, 2); p.tint = mix('#7c8c48', '#e0954a', (p.local[:, 2]-z)/h)
    ground(.62, .016, 'sand', 1.7, f=3); S.parts[-1].V[:, 1] += .15; scatter(14, .55, .07, 'stone#a88c68', at_=(0, .1, 0), ry=1.6, r0=.4, sub=1); blades(16, .06, .16, (.38, -.35, .01), 'leaf#a8a860'); blades(12, .05, .13, (-.4, .5, .01), 'leaf#a8a860')


@asset('creatures', 'frog-tree-red-eyed', RP, 'amphibian jungle')
def _():
    def lf(u, v):
        w = .37*math.sin(math.pi*(u**.8*.96+.03))**.8; a = (2*v-1); y = .5-1.12*u; return a*w, y, .085+.03+(.03*(math.cos(a*1.5)-1)-.055*a*a)*w/.37+.0045*math.cos(a*3)*0-.07*max(0, u-.6)+.007*abs(math.sin((u*9+abs(a)*2.2)*math.pi))
    p = sheet(lf, 60, 20, 'leaf#ffffff', .004); V = p.local; q = np.abs(V[:, 0]); p.tint = lay(mix('#2c7230', '#4c9a40', .5+.5*waves(V, 7, 2)), '#a8d080', (np.abs(np.sin(((.5-V[:, 1])/1.12*9+q/.37*2.2)*math.pi)) < .2)*.45); tube([(0, .72, .02), (0, .5, .09), (0, .1, .121), (0, -.3, .113), (0, -.58, .06)], [.013, .012, .009, .006, .002], 'leaf#9cc878', 8, 5)
    P = [((0, .14, .2), (0, -.06, .262), .085, .115), ((0, .06, .175), (0, -.1, .2), .085, .095), ((0, -.12, .3), (0, -.23, .292), .1, .075), ((0, -.14, .262), (0, -.24, .258), .09, .062)]
    for s in sides():
        P += [((s*.083, -.155, .368), None, (.05, .052, .05)), ((s*.07, .15, .2), (s*.215, -.0, .235), .056, .042), ((s*.215, -.0, .235), (s*.195, .175, .145), .04, .024), ((s*.195, .175, .145), (s*.265, .035, .118), .022, .016), ((s*.085, -.09, .2), (s*.18, -.13, .185), .034, .024), ((s*.18, -.13, .185), (s*.155, -.225, .122), .023, .016)]
        for x, y, a0 in ((.265, .035, -80), (.155, -.225, -75)):
            P += [((s*x, y, .118), (s*(x+L*math.cos(math.radians(a0+q))), y+L*math.sin(math.radians(a0+q)), .112), .011, .0065) for q, L in ((-52, .055), (-14, .075), (24, .078), (62, .06))]
    def col(V, N):
        x, y, z = np.abs(V[:, 0]), V[:, 1], V[:, 2]; C = mix('#4cb832', '#86dc4a', .5+.5*waves(V, 9, 3)); C = lay(C, '#f6f0dc', step(-N[:, 2]-.1*(z > .24), .1, .5)*(x < .13)); fl = (x > .055) & (np.abs(z-.2+.05*(y+.0)) < .045) & (np.abs(y-.02) < .12) & (N[:, 2] < .45) & (x < .135); C = lay(C, '#2f6fc0', fl*1.); C = lay(C, '#f4d850', (fl & (np.sin(y*105) > .55))*1.); far = step(x, .2, .22)*(z < .2)+((y > .1) & (x > .17) & (z < .19))*1.; C = lay(C, '#3a7ac8', ((x > .13) & (z > .125) & (z < .185))*.7); return lay(C, '#f08428', ((z < .127) & (x > .1))*1.)
    V = beast(P, .017, 96, col, 'gloss#ffffff')
    for s in sides():
        eyeball(.043, (s*.103, -.18, .378), (s*1, -.62, .12), '#e02414', 'slit', lid='gloss#58c03a', lm='gloss#58c03a', seg=28)
        for x, y, a0 in ((.265, .035, -80), (.155, -.225, -75)):
            [ball(.0145, (s*(x+L*math.cos(math.radians(a0+q))), y+L*math.sin(math.radians(a0+q)), .113), 'gloss#f08428', s=(1, 1, .55), seg=16, rows=10) for q, L in ((-52, .055), (-14, .075), (24, .078), (62, .06))]
        ball(.0045, (s*.022, -.3, .318), 'gloss#1c4a18', seg=8, rows=5)
    a = np.linspace(-1.25, 1.25, 22); tube([(x, front(V, x, z)-.0005, z) for x, z in [(.085*math.sin(t*.8), .272+.01*t*t) for t in a]], .0022, 'gloss#2a6a20', 6, 0)
    [ball(rand(.004, .009), lf(rand(.15, .85), pick(rand(.12, .3), rand(.7, .88)))+np.array([0, 0, .004]) if False else tuple(np.array(lf(u, v))+[0, 0, .004]), 'glass#e8fff8', s=(1, 1, .6), seg=10, rows=6) for u, v in ((.2, .25), (.3, .78), (.55, .15), (.7, .3), (.78, .7), (.62, .85), (.4, .2))]


@asset('creatures', 'anglerfish-deep-sea', RP+' fishing', 'monster ocean dark lure')
def _():
    P = [((0, .25, .6), (0, -.12, .62), .24, .37), ((0, -.24, .37), None, (.33, .3, .16)), ((0, .3, .6), (0, .8, .6), .21, .06), ((0, -.33, .83), None, (.25, .18, .14))]+[((s*.17, -.32, .9), None, (.075, .075, .07)) for s in sides()]+[((s*.3, .05, .5), None, (.07, .1, .1)) for s in sides()]
    def col(V, N):
        r_ = np.sqrt((V[:, 0]/.28)**2+((V[:, 1]+.47)/.42)**2+((V[:, 2]-.6)/.185)**2); C = mix('#4c4152', '#221c2a', .5+.65*waves(V, 5, 3)); C = lay(C, '#6e5a5e', np.clip(waves(V, 16, 5)-.25, 0, 1)*.8); C = lay(C, '#8a7a78', step(-N[:, 2], .4, .9)*.35); return lay(C, '#7a2028', (r_ < 1.04)*1.)
    V_ = beast(P, .07, 74, col, 'skin#ffffff', cuts=[((0, -.47, .6), None, (.28, .42, .185))], bump=.009, freq=13)
    p = ball(.13, (0, -.28, .47), 'gloss#8a2a36', s=(1.1, 1.5, .32), seg=20, rows=12)
    for up, n, z0 in ((1, 15, .755), (0, 16, .445)):    # translucent fangs in two uneven rows
        for i in range(n):
            a = -1.35+2.7*i/(n-1); h = (.19 if i % 3 == 1 else .115)*(1-.25*abs(a)/1.35)*(1 if up else 1.15); x, y = .262*math.sin(a), -.13-.31*math.cos(a)*1.08; z = z0-(.03*math.cos(a*1.2) if not up else -.02*math.cos(a)); d = -1 if up else 1
            tube([(x, y, z), (x*.985, y-.012, z+d*h*.55), (x*.9, y+.014, z+d*h)], [.0155, .0105, .001], 'gem#dfe8dc', 7, 3)
    for s in sides():
        eyeball(.062, (s*.185, front(V_, s*.185, .9)+.012, .9), (s*.55, -1, .2), '#a8e8d8', 'round', sclera='#3a5a5c', lid='#3a3240', lm='skin', ps=.5)
    q = [(0, -.2, .95), (0, -.22, 1.16), (0, -.38, 1.33), (0, -.62, 1.36), (0, -.82, 1.25), (0, -.87, 1.13)]; tube(q, [.034, .022, .016, .013, .012, .012], 'skin#4c4152', 11, 6); p = ball(.066, (0, -.875, 1.065), 'glow#7affda*2', s=(1, 1, 1.15), seg=20, rows=14); [tube([(0, -.875, 1.12), (.05*math.cos(a), -.875+.05*math.sin(a), 1.13), (.085*math.cos(a), -.875+.085*math.sin(a), 1.06), (.075*math.cos(a), -.875+.075*math.sin(a), .97+.03*math.sin(a*3))], [.011, .008, .005, .001], 'skin#6a5a70', 6, 4) for a in np.arange(5)*TAU/5]
    F = dict(c0='#54465c', c1='#241d2c', rib=.012, notch=.12)
    finray([(0, .78, .54), (0, .8, .6), (0, .78, .66)], [(0, 1.1, .3), (0, 1.22, .6), (0, 1.1, .9)], n=18, wave=.05, t=.007, **F); finray([(0, .3, .9), (0, .5, .8), (0, .7, .68)], [(0, .5, 1.12), (0, .72, 1.02), (0, .88, .8)], n=14, wave=.08, t=.006, **F); finray([(0, .3, .32), (0, .5, .4), (0, .7, .52)], [(0, .5, .12), (0, .7, .2), (0, .85, .4)], n=12, wave=.08, t=.006, **F)
    for s in sides():
        finray([(s*.27, .12, .42), (s*.29, .15, .5), (s*.27, .18, .58)], [(s*.44, .38, .28), (s*.56, .46, .5), (s*.44, .42, .74)], n=14, wave=.04, t=.006, **F)
    for i in range(5):
        tube([(0, .02+i*.07, .975-.022*i), (0, .07+i*.075, 1.07-.03*i), (0, .14+i*.08, 1.15-.045*i)], [.013, .008, .001], 'skin#4c4152', 7, 3)
    for i in range(30):
        a, y = i*2.4, rand(-.05, .55); r = np.interp(y, [-.15, .1, .25, .75], [.365, .335, .27, .09]); tube([(r*.9*math.cos(a)*.92, y, .6+r*math.sin(a)*.92), (r*math.cos(a)*1.02, y+.015, .6+r*math.sin(a)*1.02), (r*math.cos(a)*1.12, y+.05, .6+r*math.sin(a)*1.12)], [.014, .009, .001], 'skin#5e5268', 6, 2)
    [ball(.009, (s*(.332-.015*abs(i-3)), -.02+.05*i, .47+.012*i), 'glow#5ad8ff*1.6', seg=8, rows=5) for s in sides() for i in range(7)]


@asset('creatures', 'goldfish-in-bowl', RP+' life-sim', 'pet aquarium glass')
def _():
    lathe([(0, 0), (.085, 0), (.11, .008), (.14, .05), (.1555, .115), (.146, .17), (.122, .212), (.106, .229), (.112, .242), (.111, .247), (.106, .246), (.1, .23), (.116, .21), (.14, .169), (.1495, .115), (.134, .052), (.105, .014), (.08, .007), (0, .007)], m='glass', seg=56, sm=1); lathe([(0, .19), (.128, .19), (.131, .1925), (.128, .191)][::-1], m='glass#bfe8f4', seg=44); torus(.129, .0016, (0, 0, .191), 'glass', seg=44, seg2=5)
    p = lathe([(0, .02), (.06, .024), (.1, .021), (.117, .024), (.112, .018), (.09, .0085), (0, .0085)][::-1], m='sand#e8d4a8', seg=36); outward(p); rough(p, .0018, 60)
    for i in range(120):
        a = i*2.4; r = .114*math.sqrt((i+.5)/120); ball(rand(.0055, .0085), (r*math.cos(a), r*math.sin(a), .0235+rand(0, .003)), 'gloss'+('#f07aa8', '#6ab8ee', '#f6f0dc', '#8adca8', '#f4c84a')[i % 5], s=(1, .85, .7), seg=7, rows=5, rot=(0, 0, i*31))
    with at(-.005, -.012, .112, (4, 0, 28)):        # fantail goldfish
        p = body([(-.056, .001, .005, .005, .005), (-.05, .002, .012, .011, .011), (-.03, .004, .023, .022, .023), (-.008, .003, .0265, .028, .028), (.016, .002, .02, .02, .02), (.034, .003, .009, .011, .01), (.042, .004, .004, .01, .009)], 34, 28, 'scale~.07#ffffff', 2.1); q = p.local; N = facing(p); C = mix('#f8a83a', '#e8481a', .35+1.1*np.clip(N[:, 2], -.3, 1)); C = lay(C, '#fff0d0', step(-N[:, 2], .45, .9)*.8); p.tint = lay(C, '#a83010', ((np.abs(q[:, 1]+.027+.25*q[:, 2]**2*40) < .0014))*.6)
        K = dict(c0='#f0601a', c1='#ffd8a0', notch=.1, rib=.012)
        finray([(0, -.022, .024), (0, -.004, .031), (0, .02, .021)], [(0, -.006, .055), (0, .014, .056), (0, .034, .036)], n=14, wave=.05, **K)
        for s in sides():
            finray([(0, .038, .012), (0, .042, .004), (0, .038, -.004)], [(s*.012, .082, .046), (s*.034, .105, .008), (s*.026, .085, -.034)], n=18, nv=6, wave=.09, **K); finray([(s*.022, -.022, -.004), (s*.0225, -.02, .0), (s*.022, -.018, .004)], [(s*.04, -.004, -.021), (s*.05, .0, -.006), (s*.042, -.002, .006)], n=10, wave=.05, **K); finray([(s*.007, -.002, -.024), (s*.008, .006, -.023)], [(s*.016, .016, -.046), (s*.014, .024, -.036)], n=8, **K); finray([(s*.004, .024, -.013), (s*.004, .032, -.008)], [(s*.012, .046, -.034), (s*.01, .054, -.02)], n=7, **K)
            eyeball(.0058, (s*.0185, -.039, .008), (s*1, -.35, .1), '#f0d060', 'round', sclera='#f8ecc0', ps=.62, lid='gloss#e8581a', lm='gloss#e8581a'); tube([(s*.0215, -.03, .017), (s*.0262, -.024, .003), (s*.021, -.027, -.014)], .0007, 'gloss#b83a10', 5, 4)
        torus(.0042, .0015, (0, -.0555, .0), 'gloss#f08a4a', axis='y', seg=14, seg2=6)
    for i in range(6):          # water weed: stems with paired leaflets
        x, y, h = -.052+.017*i, .055+.012*(i % 2), .1+.012*((i*5) % 4); w = .008*math.sin(i*2); tube([(x, y, .02), (x+w, y, .02+h*.5), (x-w*.5, y-.004, .02+h)], [.0014, .0012, .0006], 'leaf#3f8a3a', 5, 5)
        for k in range(9):
            t = .12+.88*k/8; [leaf(.015*(1.15-.5*t), .0042, (x+w*math.sin(math.pi*t), y, .02+h*t), 'leaf#58b04a', (0, -28, k*77+q), t=0, n=4) for q in (0, 180)]
    with at(.06, .045, .021, (0, 0, -25)):      # sunken castle
        st = 'stone#c4ae88'; ashlar(.046, .034, .034, m=st, chip=.1, cuts=3); [rbox(.0085, .0075, .008, (x*.0175, y*.0125, .034), st, r=.001, n=1) for x in (-1, 0, 1) for y in sides()]; extr(np.vstack([[(-.008, 0), (.008, 0)], arc(.008, 0, 180, 8)+np.array([0, .012])]), .002, (0, -.0172, 0), 'black', b=0)
        for s in sides():
            cyl(.0095, .05, (s*.025, -.012, 0), st, seg=16); [rbox(.005, .004, .006, (s*.025+.0085*math.cos(a), -.012+.0085*math.sin(a), .05), st, (0, 0, math.degrees(a)+90), r=.0008, n=1) for a in np.arange(6)*TAU/6]; box(.0035, .002, .009, (s*.025, -.0214, .03), 'black', b=0)
    [ball(r, (.032+x, -.05+y, z), 'glass#f0ffff', seg=9, rows=6) for x, y, z, r in ((0, 0, .125, .0022), (.003, .002, .14, .003), (-.002, .001, .157, .0025), (.001, -.001, .175, .0036))]


@asset('creatures', 'swordfish-blue', RP+' fishing', 'marlin ocean game')
def _():
    with at(0, 0, .8):
        K = [(-1.12, .02, .03, .03, .028), (-1.02, .02, .065, .062, .06), (-.85, .02, .115, .13, .12), (-.6, .01, .16, .215, .2), (-.3, 0, .175, .26, .25), (.0, 0, .16, .235, .24), (.35, 0, .115, .17, .17), (.7, 0, .062, .09, .09), (.95, 0, .04, .05, .05), (1.08, 0, .022, .07, .07)]
        p = body(K, 72, 48, 'gloss#ffffff', 2.15); q = p.local; N = facing(p); lat = q[:, 2]+.02*np.sin(q[:, 1]*9); C = mix('#c8d4dc', '#eef2f2', .5-.5*N[:, 2]); C = lay(C, '#3a7ab8', step(lat, -.02, .07)); C = lay(C, '#14305c', step(lat, .06, .17)); C = lay(C, '#7ac0e8', (step(np.sin(q[:, 1]*26), .55, .95)*(np.abs(lat-.02) < .1)*(q[:, 1] > -.6))*.45)
        k = np.abs(q[:, 1]+.66+.9*(q[:, 2]+.02)**2); p.tint = lay(C, '#24303c', ((k < .012) & (np.abs(q[:, 2]) < .17))*.75)
        # flat bill, mouth
        p = body([(-1.98, .055, .006, .003, .003), (-1.6, .045, .024, .012, .011), (-1.3, .036, .038, .024, .02), (-1.1, .03, .05, .042, .03), (-1.0, .025, .05, .05, .03)], 26, 18, 'gloss#ffffff', 2.2); p.tint = mix('#4a5a70', '#1c3a64', step(p.local[:, 1], -1.9, -1.1)); body([(-1.24, -.02, .012, .007, .007), (-1.12, -.024, .038, .016, .018), (-1.0, -.022, .05, .02, .03)], 9, 16, 'gloss#b8c6d0', 2.2); 
        for s in sides():
            eyeball(.038, (s*.073, -.93, .045), (s*1, -.25, .1), '#7ab0d0', 'round', sclera='#d8e4e8', ps=.55, lid='gloss#5a88b0', lm='gloss#5a88b0'); tube([(s*.042, -1.17, -.006), (s*.068, -1.02, -.012), (s*.088, -.9, -.03)], .0045, 'gloss#1c2a3c', 6, 5)
            finray([(s*.14, -.56, -.06), (s*.145, -.5, -.07), (s*.14, -.44, -.08)], [(s*.42, -.2, -.3), (s*.4, -.12, -.3), (s*.32, -.16, -.26)], c0='#274a78', c1='#0f2444', n=12, nv=5, t=.008, notch=.02, rib=.006); ball(.08, (s*.02, .93, 0), 'gloss#22466e', s=(.55, 1.6, .16), seg=16, rows=8)
        F = dict(c0='#2a568c', c1='#0e2140', notch=.03, rib=.008)
        finray([(0, -.52, .2), (0, -.3, .25), (0, 0, .22), (0, .3, .165)], [(0, -.3, .72), (0, -.18, .56), (0, .08, .34), (0, .36, .24)], n=26, nv=6, wave=.02, t=.009, **F); finray([(0, .32, -.155), (0, .42, -.14), (0, .54, -.115)], [(0, .5, -.42), (0, .56, -.3), (0, .62, -.17)], n=12, t=.008, **F); finray([(0, .68, .08), (0, .8, .06)], [(0, .82, .15), (0, .87, .1)], n=6, t=.007, **F); finray([(0, .68, -.08), (0, .8, -.06)], [(0, .82, -.15), (0, .87, -.1)], n=6, t=.007, **F)
        for s in sides():
            finray([(0, 1.02, s*.0), (0, 1.04, s*.035), (0, 1.0, s*.06)] if s > 0 else [(0, 1.0, -.06), (0, 1.04, -.035), (0, 1.02, 0)], [(0, 1.17, s*.12), (0, 1.36, s*.42), (0, 1.42, s*.66)] if s > 0 else [(0, 1.42, -.66), (0, 1.36, -.42), (0, 1.17, -.12)], n=16, nv=6, t=.01, **F)


@asset('creatures', 'koi-pair-pond', RP+' life-sim fishing', 'japanese fish water garden')
def _():
    thrift(1.5); o = spline([(1.12*math.cos(a)*(1+.1*math.sin(a*3)), .86*math.sin(a), 0) for a in np.arange(10)*TAU/10], 6, True)[:, :2]
    p = extr(o*1.06, .07, m='stone#4c5850', plane='xy', b=.01); extr(o*.985, .004, (0, 0, .067), 'gloss#173c40', 'xy', b=0)
    for i in range(44):
        a, r = i*2.4, .93*math.sqrt((i+.5)/44); rock(.09, .075, .035, (1.0*r*math.cos(a), .78*r*math.sin(a), .068), 'stone'+('#8c9088', '#6c7470', '#a89c88')[i % 3], (0, 0, i*40), sub=1)
    extr(o*.99, .003, (0, 0, .157), 'glass#8fd0cc', 'xy', b=0)
    n = 22
    for i in range(n):
        a = i*TAU/n; r = 1+.1*math.sin(a*3); p = rock(rand(.3, .42), rand(.24, .32), rand(.2, .28), (1.2*r*math.cos(a), .97*r**.4*math.sin(a), .045), 'stone'+('#94958c', '#7e8078', '#a49c8c')[i % 3], (0, 0, math.degrees(a)+90+rand(-20, 20)), sub=3); q = S.parts[-1]; N = facing(q); hue(q, lambda V: lay(np.ones((len(V), 3)), '#7c9a50', step(N[:, 2], .45, .85)*np.clip(waves(V, 7, i)*1.6+.2, 0, 1)*.8))
    [rock(.14, .12, .1, (1.42*math.cos(a), 1.16*math.sin(a), .0), 'stone#8c8d84', (0, 0, a*99), sub=1) for a in (.3, 1.5, 2.2, 3.5, 4.4, 5.6)]
    def koi(x, y, a, c, pats, bend):
        with at(x, y, .132, (0, 0, a)):
            K = [(-.31, .0, .014, .012, .012), (-.285, .0, .03, .024, .022), (-.22, .0, .05, .042, .036), (-.12, 0, .061, .05, .044), (0, 0, .058, .046, .042), (.12, 0, .04, .034, .032), (.23, 0, .019, .022, .02), (.29, 0, .01, .022, .02)]; bx = lambda y: bend*max(0, y+.05)**2
            p = body([(*k, bx(k[0])) for k in K], 40, 26, 'scale~.16#ffffff', 2.2); q = p.local; C = np.tile(lin(c), (len(q), 1))
            for h, (u, v, r), sd in pats:
                d = np.hypot((q[:, 0]-bx(0)*0-u)*1.1, q[:, 1]-v)+.02*waves(q, 22, sd); C = lay(C, h, (d < r)*(q[:, 2] > -.012)*1.)
            p.tint = C; f = dict(c0=c, c1='#fff8ee', notch=.06, rib=.01)
            tail = np.array([bx(.29), .285, 0]); d = 2*bend*.34; finray([tuple(tail+[0, 0, -.018]), tuple(tail+[0, .01, 0]), tuple(tail+[0, 0, .018])], [tuple(tail+[d*.16+.045, .15, -.03]), tuple(tail+[d*.1, .1, .012]), tuple(tail+[d*.16-.045, .155, .035])], n=14, nv=5, wave=.06, **f)
            finray([(0, -.07, .046), (0, 0, .045), (bx(.1), .1, .034)], [(.004, -.02, .085), (.01, .05, .078), (bx(.15)+.008, .14, .045)], n=16, wave=.05, **f)
            for s in sides():
                finray([(s*.046, -.2, -.012), (s*.052, -.185, -.014), (s*.055, -.165, -.014)], [(s*.13, -.15, -.02), (s*.15, -.09, -.022), (s*.1, -.07, -.022)], n=11, wave=.05, **f); finray([(s*.035, .03, -.028), (s*.034, .06, -.026)], [(s*.075, .085, -.032), (s*.055, .11, -.03)], n=7, **f); eyeball(.0095, (s*.036, -.255, .012), (s*1, -.4, .25), '#d8b040', 'round', ps=.6, seg=12); tube([(s*.014, -.31, -.004), (s*.026, -.33, -.01), (s*.034, -.335, -.004)], [.003, .0022, .0006], 'gloss'+c, 5, 3)
    koi(-.28, .14, 40, '#f8f4ea', [('#e4461c', (0, -.25, .035), 3), ('#e4461c', (.01, -.11, .06), 5), ('#e4461c', (-.005, .06, .05), 8), ('#1c1e24', (.03, -.03, .02), 9), ('#e4461c', (0, .2, .03), 2)], 2.0); koi(.36, -.14, 215, '#f09a28', [('#22252c', (.02, -.14, .035), 3), ('#22252c', (-.025, .0, .04), 5), ('#22252c', (.01, .14, .03), 7), ('#f8f0e0', (0, -.27, .03), 6)], -2.0)
    for x, y, r, a in ((.58, .42, .17, 20), (.8, .2, .12, 150), (-.7, -.36, .16, 260), (-.42, -.52, .11, 40), (-.75, .32, .1, 100)):
        def pad(u, v):
            t = math.radians(a)+.2+u*(TAU-.4); k = r*(v*.985+.015); return x+k*math.cos(t), y+k*math.sin(t), .163+.012*v**5+.002*abs(math.sin(u*14*math.pi))*v
        p = sheet(pad, 56, 5, 'leaf#ffffff', .002); n_ = len(p.V)//2; u = np.tile(np.tile(np.arange(57)/56, 6), 2)[:len(p.V)]; d = np.hypot(p.local[:, 0]-x, p.local[:, 1]-y)/r; p.tint = lay(mix('#6aa84a', '#3a7c3a', d), '#a4cc7c', (np.abs(np.sin(u*14*math.pi)) < .12)*.6); p.tint = lay(p.tint, '#8a5a3a', step(d, .93, 1.)*.6)
    for x, y, k in ((.58, .42, 1), (-.7, -.36, .75)):          # water lilies
        with at(x, y, .168, s=k):
            for ly, (n, tl, L) in enumerate(((9, 14, .1), (8, 38, .088), (6, 60, .07))):
                for i in range(n):
                    def pet(u, v, L=L):
                        w = .036*math.sin(math.pi*min(1, u*.88+.1))**.8*(v-.5); return .008+L*u, w, abs(v-.5)**2*.03*math.sin(u*3)+.012*u*u
                    p = sheet(pet, 6, 4, 'leaf#ffffff', 0, (0, 0, .004*ly), (0, -tl, i*360/n+ly*19)); p.tint = mix('#f080ae', '#fff0f4', (p.local[:, 0]-.008)/L*.0+1-np.clip((p.local[:, 0])/L, 0, 1))
            ball(.012, (0, 0, .018), 'gloss#f0c030', s=(1, 1, .8), seg=12, rows=8); [tube([(.006*math.cos(a), .006*math.sin(a), .02), (.016*math.cos(a), .016*math.sin(a), .042)], [.0014, .0022], 'gloss#f4d050', 5, 0) for a in np.arange(12)*TAU/12]
    for a in (2.6, 5.3):
        blades(22, .12, .42, (1.33*math.cos(a), 1.05*math.sin(a), .04), 'leaf#6a9a48', w=.02)
    torus(.13, .0022, (-.05, .32, .1605), 'glass#ffffff', seg=30, seg2=4); torus(.2, .002, (-.05, .32, .1605), 'glass#ffffff', seg=34, seg2=4)


# ---- magic relics
MG = RPG+' turn-based-jrpg digital-card-game'


@asset('fantasy', 'staff-fire-phoenix', MG, 'wizard magic weapon')
def _():
    thrift(1.2); q = spline([(0, 0, 0), (.015, 0, .5), (-.01, 0, 1.0), (0, 0, 1.4)], 8); p = tube(q, list(np.linspace(.0165, .023, len(q))+.0016*np.sin(np.arange(len(q))*1.9)), 'wood~.6#5a2818', 14, 0); rough(p, .0016, 40)
    t = np.linspace(0, 1, 60); X = lambda z: np.array([np.interp(z, q[:, 2], q[:, i]) for i in (0, 1)])
    for o in (0, math.pi):       # ember vein and gold wire winding up
        P = [(X(z)[0]+(.0205+.005*z)*math.cos(z*17+o), X(z)[1]+(.0205+.005*z)*math.sin(z*17+o), z) for z in np.linspace(.12, 1.28, 90)]; tube(P, .0032, 'glow#ff7a1a*1.7' if o == 0 else 'gold', 6, 0)
    lathe([(0, -.05), (.006, -.045), (.02, -.01), (.027, .0), (.027, .02), (.022, .03), (.024, .075), (.021, .08), (0, .08)], m='gold', seg=20)
    for z in (.62, .9, 1.3):
        x, y = X(z); lathe([(.021, -.02), (.029, -.016), (.026, -.008), (.03, 0), (.026, .008), (.029, .016), (.021, .02)], (x, y, z), 'gold', 24)
    lash((X(.64)[0], 0, .64), (X(.88)[0], 0, .88), .0235, .004, 'leather#8a2a1a')
    # phoenix: body, crested head, layered wings cupping the flame, tail down the shaft
    P = [((0, .0, 1.36), (0, -.012, 1.44), .034, .036), ((0, -.012, 1.44), (0, -.048, 1.5), .034, .021), ((0, -.052, 1.51), (0, -.066, 1.516), .023, .02)]; beast(P, .012, 46, lambda V, N: np.ones((len(V), 3)), 'gold', bump=.0012, freq=120); S.parts[-1].tint = None
    lathe([(.0115, 0), (.008, .012), (.0025, .026), (0, .03)], (0, -.08, 1.515), 'gloss#f0a020', 12, (112, 0, 0)); [eyeball(.0052, (s*.0185, -.066, 1.522), (s*1, -.5, .1), '#ff5a1a', 'round', seg=12) for s in sides()]; [leaf(.05-.008*abs(i), .012, (0, -.05, 1.53), 'gloss#e8481a' if i % 2 else 'gold', (0, -62-6*abs(i), 90+i*22), droop=-.35, t=.0016, n=5) for i in (-2, -1, 0, 1, 2)]
    for s in sides():
        for ly, (n, L, w, c, y0) in enumerate(((8, .34, .05, 'gloss#c8301a', .014), (7, .24, .042, 'gloss#f07a1a', .004), (6, .15, .034, 'gold', -.006))):
            for i in range(n):
                u = i/(n-1); el = 82-u*74; ln = L*(1-.42*u**1.5); a = math.radians(el); o = (s*(.028+.03*u), y0, 1.4+.045*(1-u)-.02*u)
                def fe(a_, b_, ln=ln, a=a):      # feather with a raised quill, tip curling out
                    k = ln*a_; e = a-.9*a_*a_*(1-u)*.5+.35*a_*a_*u; w_ = w*math.sin(math.pi*min(1, a_*.8+.17))**.6*(b_-.5)*(1-.12*(int(a_*14) % 2)); cx, cz = math.cos(e), math.sin(e); return s*(k*cx-w_*cz*1.0), -.05*math.sin(a_*2.4)*1.0-.012*abs(b_-.5)*2, k*cz+w_*cx
                sheet(fe, 9, 4, c, .0016, o)
        volute(.03, .006, (s*.045, .012, 1.345), (0, 0 if s > 0 else 180, 0), 'gold', 1.3, .8)
    for i in range(5):
        a = -1.1+i*.55; tube([(0, .02, 1.38), (.035*math.sin(a), .05, 1.24), (.05*math.sin(a*1.4), .045, 1.1), (.075*math.sin(a*1.5), .055, .96+.05*abs(i-2))], [.008, .013, .011, .003], 'gloss'+('#e8481a', '#f0901a')[i % 2], 8, 6, flat=.35); ball(.0085, (.075*math.sin(a*1.5), .055, .965+.05*abs(i-2)), 'gem#ff8a1a', s=(1, .5, 1.5), seg=10, rows=7)
    # heart of fire
    ball(.05, (0, .012, 1.575), 'glow#ff7a1a*1.6', seg=22, rows=14); [lathe([(0, 0), (r*.8, r*.35), (r, r*1.1), (r*.62, r*2.2), (r*.2, r*3.3), (0, r*4)], (x, y, z), 'glow'+c, 14, (b, a, 0), sm=2) for x, y, z, r, a, b, c in ((0, .012, 1.56, .04, 0, 0, '#ffae2a*1.7'), (-.03, .015, 1.565, .025, -20, 0, '#ff6a1a*1.6'), (.032, .012, 1.56, .023, 22, 0, '#ff6a1a*1.6'), (0, -.012, 1.57, .024, 0, 12, '#ffe68a*1.8'))]
    [ball(r, (x, y, z), 'glow#ffc04a*1.8', seg=7, rows=5) for x, y, z, r in ((.05, .0, 1.72, .005), (-.045, .02, 1.75, .004), (.02, -.02, 1.8, .0035), (-.015, .01, 1.83, .003))]


@asset('fantasy', 'staff-nature-druid', MG, 'wizard magic weapon wood')
def _():
    thrift(1.3); bk = 'bark~.5#7a583a'; q = spline([(0, 0, 0), (.02, .01, .4), (-.02, 0, .85), (.015, 0, 1.3)], 8); X = lambda z: np.array([np.interp(z, q[:, 2], q[:, i]) for i in (0, 1)])
    for k in range(3):          # three roots grown together
        z = np.linspace(-.02, 1.32, 70); a = z*7+k*TAU/3; r = .0095+.003*z; tube(np.c_[[X(w)[0] for w in z]+r*np.cos(a), [X(w)[1] for w in z]+r*np.sin(a), z], list((.0125+.0035*z)*(1+.12*np.sin(z*31+k*2))), bk, 9, 0)
    [tube([(0, 0, .03), (.03*math.cos(a), .03*math.sin(a), .0), (.05*math.cos(a), .05*math.sin(a), -.035)], [.012, .008, .002], bk, 7, 3) for a in (.4, 2.5, 4.6)]
    for i in range(5):          # living cage round the seed
        a = i*TAU/5; c = lambda r, d, z: (.015+r*math.cos(a+d), r*math.sin(a+d), z); tube([c(.012, 0, 1.28), c(.06, .1, 1.36), c(.098, .45, 1.47), c(.085, .95, 1.6), c(.035, 1.5, 1.7), c(.05, 2.1, 1.77), c(.085, 2.4, 1.78+.03*(i % 2))], [.017, .0155, .013, .0115, .0095, .006, .0015], bk, 9, 6); tube([c(.094, .4, 1.45), c(.125, .3, 1.5), c(.14, .2, 1.57)], [.007, .004, .001], bk, 6, 4)
        for r, d, z, L in ((.14, .2, 1.57, .06), (.085, 2.4, 1.78, .055), (.1, .7, 1.53, .05), (.06, 1.3, 1.66, .045)):
            x, y, z = c(r, d, z); [leaf(L, L*.55, (x, y, z), 'leaf'+('#4f9c36', '#6cb844')[(i+j) % 2], (0, -20-18*j, math.degrees(a+d)+j*110), droop=.35, t=0, n=6) for j in range(3)]
    lathe([(0, -.075), (.03, -.06), (.05, -.02), (.052, .015), (.038, .05), (.014, .078), (0, .086)], (.015, 0, 1.51), 'glow#6aff5a*1.3', 22, sm=2); lathe([(0, -.04), (.02, -.03), (.03, 0), (.02, .03), (0, .045)], (.015, 0, 1.51), 'glow#e0ffc0*1.8', 14, sm=1) if False else None
    [tube([(.015+.054*math.cos(a), .054*math.sin(a), 1.49), (.015+.053*math.cos(a+.3), .053*math.sin(a+.3), 1.525), (.015+.034*math.cos(a+.8), .034*math.sin(a+.8), 1.565)], .0022, 'glow#e4ffc4*1.9', 5, 4) for a in np.arange(6)*TAU/6]
    z = np.linspace(.3, 1.24, 80); vine = np.c_[[X(w)[0] for w in z]+.034*np.cos(z*19), [X(w)[1] for w in z]+.034*np.sin(z*19), z]; tube(vine, .0042, 'leaf#4a7a30', 6, 0)
    for i in range(26):
        w = .32+i*.0355; a = w*19; o = (X(w)[0]+.036*math.cos(a), .036*math.sin(a), w); leaf(rand(.05, .075), rand(.034, .045), o, 'leaf'+('#5aa83a', '#3f8a30', '#76c04a')[i % 3], (0, rand(-45, 0), math.degrees(a)+rand(-30, 30)), droop=.4, t=0, n=6)
    for i in range(6):          # blossoms
        a, w = i*1.9, (.5, .72, .98, 1.18, 1.4, 1.62)[i]; r = .042 if i < 4 else .1
        with at(.0+(X(w)[0] if i < 4 else .015)+r*math.cos(a), r*math.sin(a), w, (0, 62, math.degrees(a))):
            for k in range(5):
                p = leaf(.026, .021, (.003, 0, 0) if False else (0, 0, 0), 'leaf#ffffff', (0, -24, k*72), droop=.3, t=0, n=5); L = p.local; p.tint = mix('#f07ab0', '#fff0f6', np.linalg.norm(L-L.mean(0)*0, axis=1)/.026)
            ball(.0055, (0, 0, .002), 'gloss#f0d040', s=(1, 1, .8), seg=9, rows=6); [rod((0, 0, 0), (.007*math.cos(b), .007*math.sin(b), .012), .0008, 'gloss#fff0a0', seg=4) for b in np.arange(5)*TAU/5]
    for z, a in ((.22, .6), (.24, 1.2), (.205, 1.0)):       # shelf fungus and moss
        x, y = X(z); lathe([(0, 0), (.024, .002), (.028, .007), (.018, .014), (0, .016)], (x+.018*math.cos(a), .018*math.sin(a), z), 'gloss#c86a34', 16)
    [ball(r, (x, y, z), 'glow#b8ff8a*1.8', seg=7, rows=5) for x, y, z, r in ((.1, -.05, 1.66, .005), (-.09, .04, 1.42, .004), (.05, .09, 1.72, .0045), (-.05, -.08, 1.6, .0035))]


@asset('fantasy', 'spellbook-ancient-floating', MG, 'magic grimoire tome open')
def _():
    thrift(1.2); lt = 'leather~.4#5a1c36'
    with node('book', 0, 0, .5, (28, 0, 0)):
        for s in sides():
            with at(rot=(0, s*-9, 0)):
                rbox(.25, .345, .014, (s*.132, 0, -.024), lt, r=.005, n=2)
                extr(rrect(.215, .305, .012, 4, s*.135, 0), .003, (0, 0, -.026), 'gold', 'xy', b=.001, holes=[rrect(.203, .293, .01, 4, s*.135, 0)]); gem(.022, (s*.135, 0, -.026), 'gem#b04af0', (180, 0, 0), setting='gold')
                for y in sides():       # corner guards and clasp
                    c = np.array([(0, 0), (-.055, 0), (-.045, -.016), (-.026, -.02), (-.02, -.026), (-.016, -.045), (0, -.055)])*[s, y]+[s*.26, y*.176]; extr(c, .021, (0, 0, -.0275), 'gold', 'xy', b=.002); ball(.0055, (s*.246, y*.162, -.0065), 'gold', s=(1, 1, .6), seg=10, rows=6)
            # page block: many fanned leaves with a deckled fore edge
            def pg(h, w, lift):
                return lambda u, v: (s*w*(u+.0), (v-.5)*(.318-.006*h), -.012+h*.026+(.026+.012*h)*math.sin(min(1, u*1.35)*math.pi*.72)+lift*u*u+.0006*math.sin(v*40+h*9)*u)
            for h in np.linspace(0, .9, 7):
                sheet(pg(h, .232-.004*(h*7 % 2), 0), 12, 2, 'paper~.3#dcc48e' if int(h*7) % 2 else 'paper~.3#efe0b8', .0042)
            p = sheet(pg(1, .228, 0), 18, 8, 'paper~.3#ffffff', .0015); q = p.local; e = np.maximum(np.abs(q[:, 0]-s*.114)/.114, np.abs(q[:, 1])/.16); p.tint = mix('#f4e6c0', '#c49a5c', step(e, .74, 1.02)+.3*np.clip(waves(q, 28, 4), 0, 1))
        top = lambda s, x, y: -.012+.026+.038*math.sin(min(1, x/.228*1.35)*math.pi*.72)+.0018
        rs = np.random.default_rng(4)
        for i in range(11):         # script: broken ink strokes that follow the page
            y = .118-i*.0225; x = .035
            while x < .195 and not (i > 6 and x > .1):
                w = .008+.016*rs.random(); P = [(-k, y+.0022*math.sin(k*900+i), top(-1, k, y)) for k in np.linspace(x, min(x+w, .2), 5)]; tube(P, .0013, 'black', 4, 0, flat=.5); x += w+.006
        for x0, m in ((.165, 'gloss#a82a2a'),):
            with at(-x0, -.075, top(-1, x0, 0)+.0005):
                torus(.026, .0016, m=m, seg=26, seg2=5); torus(.017, .0012, m=m, seg=22, seg2=5); [rod((0, 0, 0), (.026*math.cos(a), .026*math.sin(a), 0), .0011, m, seg=4) for a in np.arange(6)*TAU/6]
        z = .066; o = .122
        with at(o, .01, z-.006, (0, 4, 0)):     # glowing seal on the right page
            [torus(r, .0024, m='glow#c86aff*1.9', seg=44, seg2=5) for r in (.078, .066)]; [tube([(.066*math.cos(a+k), .066*math.sin(a+k), 0) for k in np.arange(3)*TAU/3], .0021, 'glow#e0a0ff*1.9', 5, 0, True) for a in (math.pi/2, -math.pi/2)]; torus(.024, .002, m='glow#e0a0ff*1.9', seg=24, seg2=5); ball(.009, (0, 0, .001), 'glow#ffe0ff*2', s=(1, 1, .6), seg=12, rows=7); [ball(.004, (.072*math.cos(a), .072*math.sin(a), .001), 'glow#ffe0ff*2', seg=7, rows=5) for a in np.arange(12)*TAU/12]
        lathe([(.0, -.176), (.017, -.176), (.017, .176), (0, .176)], (0, 0, -.022), lt, 16, FACE['-y']); [lathe([(.0168, y-.006), (.0205, y-.004), (.0205, y+.004), (.0168, y+.006)], (0, 0, -.022), 'gold', 18, FACE['-y']) for y in (-.13, -.045, .045, .13)]
        def rib(u, v):
            t = v; return (u-.5)*.014+.01*math.sin(t*4), -.13-.17*t, .032-.09*t*t+.004*math.sin(t*9)
        sheet(rib, 2, 16, 'cloth~.1#d8a838', .0015)
    runes = ([[(-1, 0), (0, 2), (1, 0)], [(-.6, .8), (.6, .8)]], [[(-1, 0), (-1, 2), (1, 1), (-1, .9)]], [[(0, 0), (0, 2)], [(-1, 1.5), (0, 2), (1, 1.5)], [(-1, .5), (1, .5)]], [[(-1, 2), (1, 0)], [(1, 2), (-1, 0)], [(-1, 1), (1, 1)]], [[(-1, 0), (0, 1), (-1, 2)], [(1, 0), (0, 1), (1, 2)]])
    for i in range(9):          # rising runes and motes
        a = i*2.4; r = .22+.035*(i % 3)
        with at(r*math.cos(a), r*math.sin(a)*.6-.02, .66+.036*i, (0, 0, 12*math.sin(i*3)), .85+.3*(i % 2)):
            [tube([(x*.013, 0, z*.018) for x, z in l], .0026, 'glow#c86aff*1.9', 5, 0) for l in runes[i % 5]]
    [ball(rand(.0025, .0055), (rand(-.24, .24), rand(-.15, .15), rand(.62, .98)), 'glow#e8b0ff*2', seg=6, rows=4) for i in range(16)]
    # plinth with a crystal feeding the spell
    ashlar(.42, .42, .05, (0, 0, 0), 'stone#5a5468', chip=.35); lathe([(.17, .048), (.17, .07), (.13, .085), (.075, .1), (.055, .15), (.07, .19), (.1, .205), (.1, .225), (.07, .23), (0, .22)], m='stone#6a6478', seg=8, soft=20); [rivet(.012, (.15*math.cos(a), .15*math.sin(a), .068), 'z', 'gold') for a in np.arange(8)*TAU/8+.39]
    [hull(np.vstack([np.c_[r*np.cos(np.arange(6)*TAU/6), r*np.sin(np.arange(6)*TAU/6), np.full(6, .0)], np.c_[r*1.1*np.cos(np.arange(6)*TAU/6), r*1.1*np.sin(np.arange(6)*TAU/6), np.full(6, h*.7)], [[0, 0, h]]]) @ rotm((b, c, 0)).T+[x, y, .215], 'glow#a04af0*1.1') for x, y, r, h, b, c in ((0, 0, .024, .15, 0, 0), (.03, .01, .016, .09, -10, 22), (-.028, .012, .015, .08, -8, -24), (.004, -.03, .014, .075, 24, 3))]


@asset('fantasy', 'amulet-eye-ruby', MG, 'necklace jewel relic')
def _():
    with at(0, 0, 0):
        eye = lambda k, h: spline([(-.092*k, 0), (-.05*k, .036*h), (0, .05*h), (.05*k, .036*h), (.092*k, 0), (.05*k, -.036*h), (0, -.05*h), (-.05*k, -.036*h)][::-1], 5, True)+[0, .1]
        o = eye(1, 1); extr(o, .01, (0, .0, 0), 'gold', b=.003); extr(o, .017, (0, 0, 0), 'gold', b=.003, holes=[eye(.86, .83)]); tube(np.c_[eye(.93, .915)[:, 0], np.full(len(o), -.0085), eye(.93, .915)[:, 1]], .0022, 'gold', 7, 0, True)
        p = extr(eye(.85, .82), .004, (0, -.0055, 0), 'enamel#ffffff', b=0); dense(p, .009); p.tint = mix('#f4ead0', '#c86a4a', np.abs(p.local[:, 0])/.078*1.1-.25)
        [ball(.0017, (x, -.0085, z), 'gold', seg=6, rows=4) for x, z in eye(1.06, 1.1)[::2] if False]
        # ruby iris: faceted dome in a beaded collar
        lathe([(.0345, 0), (.0345, .005), (.031, .009), (.0285, .0055), (.0285, 0)], (0, -.006, .1), 'gold', 40, FACE['-y']); [ball(.0021, (.0325*math.cos(a), -.0145, .1+.0325*math.sin(a)), 'gold', seg=7, rows=5) for a in np.arange(28)*TAU/28]
        gem(.0285, (0, -.012, .1), 'gem#d0142a', (90, 0, 0), n=12); ball(.0085, (0, -.0235, .1), 'gloss#0a0406', s=(.5, .28, 1.75), seg=16, rows=10); ball(.0026, (.009, -.0242, .109), 'glow#ffffff', s=(1, .4, 1), seg=8, rows=5)
        for s in sides():       # corner rubies, scrollwork and lashes
            gem(.0062, (s*.058, -.0085, .1), 'gem#d0142a', (90, 0, 0), setting='gold'); volute(.0125, .0026, (s*.098, 0, .1), (0, 0 if s > 0 else 180, 0), 'gold', 1.5, .4)
            for i in range(5):
                u = (i+.5)/5; x = s*(.012+.062*u); z = .1+.051*(1-(abs(x)/.094)**1.9)
                acanthus(.026-.008*u, .013, (x, .002, z-.001), (90, -(62-34*u) if s > 0 else -(118+34*u), 0) if False else (90, 0, 0), 'gold', curl=.3, lobes=3, t=.0016, n=8) if False else tube([(x, 0, z-.002), (x*1.1, -.001, z+.012-.003*u), (x*1.24, 0, z+.02-.006*u)], [.0034, .0026, .0005], 'gold', 8, 4)
        for i in range(3):          # drops
            x, z0 = (i-1)*.034, .053-.0*(i == 1)+.007*(i != 1); torus(.0042, .0012, (x, 0, z0-.004), 'gold', axis='y', seg=14, seg2=6); torus(.0036, .0011, (x, 0, z0-.0105), 'gold', axis='x', seg=14, seg2=6); lathe([(0, 0), (.0062, -.001), (.0072, -.006), (.0045, -.009)][::-1], (x, 0, z0-.0135), 'gold', 14); k = 1.25 if i == 1 else 1; lathe([(0, -.03*k), (.0045, -.026*k), (.0068, -.019*k), (.005, -.009), (0, -.004)], (x, 0, z0-.014), 'gem#d0142a', 9, soft=20)
        # bail and curb chain
        torus(.0095, .0032, (0, 0, .1565), 'gold', axis='x', seg=22, seg2=8); lathe([(.0045, -.004), (.0052, 0), (.0045, .004)], (0, 0, .1475), 'gold', 14)
        L = spline([(.0, 0, .166), (-.045, .0, .25), (-.085, .008, .37), (-.078, .014, .48), (-.03, .017, .545), (.0, .018, .552), (.03, .017, .545), (.078, .014, .48), (.085, .008, .37), (.045, 0, .25)], 10, True); L = np.vstack([L, L[:1]]); d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(L, axis=0), axis=1))]; n = 84; t = np.linspace(0, d[-1], n, endpoint=False); P = np.stack([np.interp(t, d, L[:, i]) for i in range(3)], 1)
        k = np.linspace(0, TAU, 12, endpoint=False)
        for i in range(n):
            with along(P[i], P[(i+1) % n], (0, 1, 0)) as l:
                c = np.c_[np.cos(k)*l*.82, np.sin(k)*.0042, k*0]; b = math.radians(38 if i % 2 else -38); tube(np.c_[c[:, 0], c[:, 1]*math.cos(b), c[:, 1]*math.sin(b)], .00135, 'gold', 6, 0, True, soft=80)
        with at(0, .018, .552):
            lathe([(0, -.009), (.0035, -.009), (.0046, -.006), (.0046, .006), (.0035, .009), (0, .009)], m='gold', seg=14, rot=(0, 90, 0))


@asset('fantasy', 'portal-stone-swirling', MG+' metroidvania', 'gate teleport magic arch')
def _():
    thrift(1.7); st = 'stone#74747e'
    for k, (r, z, h) in enumerate(((1.95, 0, .16), (1.62, .15, .15))):       # stepped dais of cut blocks
        n = 16-4*k
        for i in range(n):
            a0, a1 = i*TAU/n+.008, (i+1)*TAU/n-.008; o = [(r*math.cos(t), r*math.sin(t)) for t in np.linspace(a0, a1, 4)]+[(.7*math.cos(t), .7*math.sin(t)) for t in (a1, a0)]; p = extr(o, h*rand(.94, 1.03), (0, 0, z), st, 'xy', b=.018); worn(p, .4, 1.6, edge=.35)
    lathe([(0, 0), (.75, 0), (.75, .005), (0, .005)], (0, 0, .312), 'stone#55555e', 32); [torus(r, .012, (0, 0, .32), 'glow#a05aff*1.6', seg=40, seg2=5) for r in (.62, .5)]
    n = 13
    for i in range(n):          # voussoirs with carved runes
        a = math.radians(-42+264*i/(n-1))
        with at(1.36*math.cos(a), 0, 1.75+1.36*math.sin(a), (0, -math.degrees(a), 0)):
            k = rand(.95, 1.08); p = ashlar(.5*k, .62*rand(.95, 1.05), .6, (0, 0, 0), st, c=True, chip=.3, cuts=6, rgh=.016)
            for f in sides():
                extr(rrect(.27, .4, .04, 3), .02, (-.0, f*.312, 0), 'stone#5a5a64', b=.005)
                l = [[(-1, -1), (0, 1), (1, -1)], [(-.5, 0), (.5, 0)]] if i % 4 == 0 else [[(-1, -1), (-1, 1), (1, .3), (-1, -.1)]] if i % 4 == 1 else [[(0, -1), (0, 1)], [(-1, .3), (0, 1), (1, .3)]] if i % 4 == 2 else [[(-1, -1), (1, 1)], [(-1, 1), (1, -1)]]
                [tube([(x*.075, f*.326, z*.125) for x, z in q], .015, 'glow#b878ff*1.8', 5, 0) for q in l]
    for s in sides():           # springers and rubble at the foot
        ashlar(.62, .74, .52, (s*1.02, 0, .3), st, chip=.3); gem(.1, (s*1.02, -.37, .57), 'gem#8a3af0', (90, 0, 0), setting='gold')
        tube([(s*1.15, -.35, .3), (s*1.3, -.36, .8), (s*1.5, -.34, 1.4), (s*1.62, -.3, 2.0), (s*1.55, -.32, 2.6)], [.026, .022, .018, .013, .005], 'bark#5a4a3a', 7, 6)
        for i in range(16):
            t = i/15; x, z = np.interp(t, [0, .3, .6, 1], [1.17, 1.38, 1.6, 1.55]), .35+2.25*t; leaf(rand(.13, .2), rand(.09, .13), (s*x, -.36, z), 'leaf'+('#4f8a3c', '#6aa84a')[i % 2], (rand(20, 80), rand(-60, 60), rand(0, 360)), droop=.3, t=0, n=4)
    # vortex: a funnel skin with arms lighter towards the middle
    def fn(u, v):
        a = u*TAU; r = 1.13*(1-v)**1.0+.02; return r*math.cos(a), .05+.42*v**1.6+.03*math.sin(a*5+v*14)*(1-v)*min(1, (1-v)*0+v*6), 1.75+r*math.sin(a)
    p = sheet(fn, 72, 14, 'glow#7a34e0*1.0', 0); q = p.local; r = np.hypot(q[:, 0], q[:, 2]-1.75); 
    for k in range(6):
        t = np.linspace(0, 1, 44); a = k*TAU/6+t*5.6; r = 1.1*(1-t)**.85+.03; tube(np.c_[r*np.cos(a), .0+.4*t**1.6-.02, 1.75+r*np.sin(a)], list(.008+.05*np.sin(math.pi*np.clip(t*1.02, 0, 1))**1.1*(1-.45*t)), 'glow'+('#b47aff*1.5', '#e6c4ff*1.7', '#8a4af0*1.4')[k % 3], 7, 0, flat=.5)
    ball(.12, (0, .36, 1.75), 'glow#fff0ff*2', s=(1, .5, 1), seg=18, rows=11); [ball(rand(.014, .032), (rand(-.9, .9), rand(-.5, -.1), rand(.9, 2.6)), 'glow#dcb0ff*1.9', seg=7, rows=5) for i in range(16)]
    for i in range(12):
        a = i*TAU/12+rand(-.2, .2); rock(rand(.12, .26), rand(.1, .2), rand(.09, .17), (1.85*math.cos(a), 1.8*math.sin(a), .1), st, (0, 0, i*50), sub=2)
    [blades(10, .16, .22, (2.0*math.cos(a), 2.0*math.sin(a), 0), 'leaf#6a9a48') for a in (.5, 1.9, 2.8, 3.9, 5.0, 5.7)]


@asset('fantasy', 'holy-grail-chalice', MG, 'cup gold relic treasure')
def _():
    g = 'gold'
    p = lathe([(0, .004), (.052, .004), (.0585, .004), (.0595, .0065), (.0585, .009), (.0545, .0095), (.053, .0125), (.049, .015), (.036, .0215), (.022, .032), (.0135, .046), (.011, .058), (.0105, .062)], m=g, seg=72, sm=2, flute=(8, .035)); lathe([(0, 0), (.057, 0), (.0595, .002), (.0595, .005), (0, .005)], m=g, seg=64); [ball(.0019, (.0567*math.cos(a), .0567*math.sin(a), .0105), g, seg=6, rows=4) for a in np.arange(48)*TAU/48]
    # knop with emeralds between lobes
    lathe([(.0105, .06), (.0145, .062), (.0145, .0645), (.011, .066), (.0185, .0705), (.0215, .0755), (.0185, .0805), (.011, .085), (.0145, .0865), (.0145, .089), (.0105, .091)], m=g, seg=48, sm=1, flute=(8, .07)); [gem(.0048, (.0212*math.cos(a), .0212*math.sin(a), .0755), 'gem#1fae5a', (0, 90, math.degrees(a)), setting=g, claws=4) for a in np.arange(8)*TAU/8]
    # bowl inside a calyx of leaves
    lathe([(.0105, .09), (.0125, .1), (.022, .108), (.036, .118), (.046, .134), (.0515, .154), (.0535, .175), (.0548, .19), (.0555, .1925), (.0545, .1945), (.0528, .1935), (.0515, .176), (.0495, .155), (.044, .137), (.034, .1225), (.02, .1135), (0, .111)], m=g, seg=72, sm=1)
    prof = lambda t: (np.interp(t, [0, .25, .55, .8, 1], [.0125, .026, .0415, .0492, .0535]), np.interp(t, [0, .25, .55, .8, 1], [.099, .109, .1245, .141, .1545]))
    for i in range(12):
        a0 = i*TAU/12; L = .74 if i % 2 else 1.0
        def cal(u, v):
            r, z = prof(u*L); w = .0098*math.sin(math.pi*min(1, u*.82+.16))**.7*(1+.12*math.cos(u*22))*(2*v-1); r += .0016+.0011*math.cos((2*v-1)*1.5)+.006*max(0, u-.82)**1.5*12*.35; a = a0+w/r; return r*math.cos(a), r*math.sin(a), z
        sheet(cal, 12, 6, g, .0012)
    for z, r in ((.1615, .0527), (.1835, .0547)):
        torus(r, .0011, (0, 0, z), g, seg=60, seg2=6)
    for i, a in enumerate(np.arange(8)*TAU/8):          # jewelled band with pearls between
        gem(.0066, (.0538*math.cos(a), .0538*math.sin(a), .1725), 'gem'+('#c8142a', '#2458d0')[i % 2], (0, 90, math.degrees(a)), setting=g); b = a+TAU/16; ball(.0026, (.0545*math.cos(b), .0545*math.sin(b), .1725), 'enamel#f6eee0', seg=10, rows=7); [ball(.0013, (.0542*math.cos(b), .0542*math.sin(b), .1725+q*.0052), g, seg=6, rows=4) for q in sides()]
    for i, a in enumerate(np.arange(8)*TAU/8+TAU/16):       # foot gems
        gem(.0045, (.0425*math.cos(a), .0425*math.sin(a), .0195), 'gem'+('#2458d0', '#c8142a')[i % 2], (0, 32, math.degrees(a)), setting=g)
    p = lathe([(0, .1712), (.02, .1712), (.04, .1715), (.0502, .1732), (.0512, .1722)], m='liquid#7a0c1e', seg=48); outward(p); p.F = p.F if p.V[p.F][0, :, 2].size else p.F


@asset('fantasy', 'magic-mirror-ornate', MG+' point-and-click-adventure', 'fairy tale enchanted')
def _():
    thrift(1.8); g = 'gold'; o = np.c_[circ(1, 72)]; E = lambda k, j=None: o*[.42*k, .62*(j or k)]+[0, 1.05]
    # frame: moulded cross-section swept round the oval
    a = np.arange(96)*TAU/96; sec = [(.79, .02), (.81, -.018), (.835, -.03), (.86, -.022), (.885, -.034), (.93, -.05), (.985, -.036), (1.0, -.014), (1.03, -.012), (1.05, .0), (1.05, .035), (.79, .035)]
    outward(loft([np.array([(.42*(k+(0 if k < 1 else (k-1)*.3))*math.cos(t), y, 1.05+.62*(k-(1-k)*-.32*0)*math.sin(t)) for k, y in sec]) for t in np.r_[a, a[:1]]], g, caps=False, soft=40)); [ball(.0068, (.42*.822*math.cos(t), -.026, 1.05+.62*.822*math.sin(t)), g, seg=7, rows=5) for t in np.arange(64)*TAU/64]
    extr(E(1.0), .02, (0, .03, 0), 'walnut', b=.004)
    # glass with a swirling face
    p = extr(E(.8), .012, (0, .004, 0), 'glow#2c7a70*.55', b=0)
    fz = lambda x, z: -.006
    for k in range(5):
        t = np.linspace(0, 1, 30); b = k*TAU/5+t*3.6; r = (.95-.62*t); tube(np.c_[.42*.78*r*np.cos(b), t*0-.004, 1.05+.62*.78*r*np.sin(b)], list(.002+.013*np.sin(math.pi*t)), 'glow#5ad8b8*.8', 6, 0, flat=.3)
    F = 'glow#a8f4dc*1.0'; w = '#ffffff'        # mask: brow, nose, cheeks, lips in low relief
    with at(0, -.0, 1.08, s=(1, .32, 1)):
        sdf([((0, .02, .02), None, (.135, .1, .19), 0), ((0, -.09, .06), (0, -.125, -.03), .018, .03, 0)]+[((s*.03, -.085, .085), (s*.105, -.05, .09), .022, .012, 0) for s in sides()]+[((s*.08, -.055, -.04), None, (.045, .04, .04), 0) for s in sides()]+[((s*.0, -.095, -.095), (s*.045, -.07, -.09), .017, .008, 0) for s in sides()]+[((0, -.06, -.16), None, (.045, .035, .03), 0)], .025, 60, 'wax#7fe8c4', cuts=[((s*.055, -.1, .045), None, (.036, .06, .017), 0) for s in sides()]+[((0, -.12, -.105), None, (.04, .05, .008), 0)])
        [ball(.013, (s*.055, -.062, .045), 'glow#f4fff8*2', s=(1.4, .6, .8), seg=10, rows=7) for s in sides()]
    # carved leaves round the rim
    for i in range(28):
        t = i*TAU/28; c, s = math.cos(t), math.sin(t)
        with at(.42*c*1.0, -.03, 1.05+.62*s, (0, -math.degrees(math.atan2(s/.62, c/.42)), 0)):
            with at(rot=(90, 0, 0)):
                acanthus(.1 if i % 2 else .07, .062, (0, 0, 0), (0, 0, 28 if i % 2 else -28), g, curl=.7, lobes=3, n=9)
            i % 2 == 0 and ball(.013, (.012, -.028, 0), 'gem#8a3ae0' if i % 4 == 0 else 'enamel#f4ecdc', s=(1, .8, 1), seg=12, rows=8)
    # crest with a crown jewel
    with at(0, -.03, 1.735):
        gem(.052, (0, -.02, .03), 'gem#8a2af0', (90, 0, 0), s=(1, 1.25, 1), n=10, setting=g, claws=6)
        for s in sides():
            volute(.05, .013, (s*.115, 0, .02), (0, 0 if s > 0 else 180, 0), g, 1.6, 1.6); volute(.03, .009, (s*.2, .005, -.055), (0, 0 if s > 0 else 180, 0), g, 1.5, 1.2)
        with at(0, 0, .07, (90, 0, 0)):
            for q in (-52, -26, 0, 26, 52):
                acanthus(.15-.0009*abs(q), .058, (0, 0, 0), (0, 0, 90+q), g, curl=.6, lobes=3, n=9)
    # stand: turned pillars, clawed scroll feet
    for s in sides():
        tube([(s*.36, 0, .74), (s*.33, .0, .56), (s*.3, 0, .36), (s*.33, -.02, .2), (s*.42, -.05, .08), (s*.5, -.08, .035), (s*.545, -.09, .06)], [.024, .03, .036, .034, .03, .026, .014], g, 14, 6); tube([(s*.3, 0, .34), (s*.27, .16, .24), (s*.24, .3, .07), (s*.235, .36, .03)], [.03, .028, .024, .02], g, 12, 5); [ball(.034, (x, y, .03), g, seg=14, rows=9) for x, y in ((s*.49, -.08), (s*.235, .36))]; acanthus(.17, .09, (s*.3, -.035, .4), (90, -100, 0) if False else (0, 78, 90 if False else -90), g, curl=.6, lobes=3, n=9)
        lathe([(.02, -.05), (.036, -.04), (.028, -.02), (.044, 0), (.028, .02), (.036, .04), (.02, .05)], (s*.345, 0, .66), g, 18)
    lathe([(.014, -.29), (.02, -.24), (.016, -.2), (.03, -.1), (.02, -.06), (.042, 0), (.02, .06), (.03, .1), (.016, .2), (.02, .24), (.014, .29)], (0, 0, .33), g, 20, (0, 90, 0), sm=1); gem(.026, (0, -.042, .33), 'gem#8a2af0', (90, 0, 0), setting=g)


@asset('fantasy', 'hourglass-time-relic', MG, 'time magic sand')
def _():
    for z, f in ((0, 1), (.4, -1)):
        with at(0, 0, z, (0, 0, 0) if f > 0 else (180, 0, 0)):
            lathe([(0, 0), (.128, 0), (.136, .003), (.138, .01), (.132, .015), (.134, .02), (.124, .026), (.118, .034), (.108, .037), (0, .037)], m='bronze', seg=52, sm=1); torus(.133, .003, (0, 0, .0175), 'gold', seg=52, seg2=7)
            for i in range(12):         # hour marks
                with at(rot=(0, 0, i*30)):
                    gem(.0066, (.121, 0, .031), 'gem#2a9ad8', (0, 22, 0), setting='gold') if i % 3 == 0 else rbox(.012, .0035, .004, (.12, 0, .0285), 'gold', (0, 22, 0), r=.001, n=1)
            lathe([(.099, .036), (.099, .044), (.0945, .047), (.0915, .044)], m='gold', seg=44)
            [ball(.013, (.1*math.cos(a), .1*math.sin(a), -.006), 'gold', s=(1, 1, .8), seg=12, rows=8) for a in np.arange(3)*TAU/3+.5] if f > 0 else lathe([(0, 0), (.05, 0), (.045, -.008), (.02, -.012), (.012, -.022), (.018, -.032), (0, -.042)][::-1], m='gold', seg=24)
    pr = [(.09, .037), (.0945, .06), (.0935, .09), (.08, .125), (.052, .158), (.022, .182), (.0105, .194), (.009, .2), (.0105, .206), (.022, .218), (.052, .242), (.08, .275), (.0935, .31), (.0945, .34), (.09, .363)]; lathe(pr, m='glass', seg=48, sm=2); lathe([(.0125, .192), (.0155, .196), (.0155, .204), (.0125, .208)], m='gold', seg=24)
    sa = 'glow#46c8f4*.85'; p = lathe([(0, .038), (.088, .038), (.092, .06), (.0905, .076), (.07, .083), (.04, .1), (.015, .121), (0, .128)], m=sa, seg=40); lathe([(0, .203), (.0085, .203), (.02, .2185), (.05, .243), (.074, .269), (.079, .2755), (.05, .268), (.02, .256), (0, .252)], m=sa, seg=40); tube([(0, 0, .12), (0, 0, .206)], .0028, 'glow#c8f6ff*1.7', 7, 0)
    [ball(rand(.0014, .003), (rand(-.05, .05), rand(-.05, .05), rand(.09, .17)), 'glow#d8faff*1.8', seg=6, rows=4) for i in range(14)]
    for i in ring(3, .116, 30):         # twisted columns with sapphire knops
        for k in range(2):
            z = np.linspace(.036, .364, 44); a = z*48+k*math.pi; r = .0045+.0015*np.abs(z-.2)/.16; tube(np.c_[r*np.cos(a), r*np.sin(a), z], .0055, 'gold', 7, 0)
        for z in (.045, .355):
            lathe([(.006, -.01), (.0135, -.008), (.0115, 0), (.0135, .008), (.006, .01)], (0, 0, z), 'gold', 16)
        lathe([(.006, -.02), (.013, -.017), (.016, -.012), (.016, .012), (.013, .017), (.006, .02)], (0, 0, .2), 'gold', 18); gem(.0085, (.0155, 0, .2), 'gem#1a7ad0', (0, 90, 0), setting='gold')
    # armillary rings with graduations and star pointers
    for R, rot, m in ((.186, (27, 0, 15), 'gold'), (.205, (-31, 0, 75), 'bronze')):
        with at(0, 0, .2, rot):
            lathe([(R-.002, -.0065), (R+.002, -.0065), (R+.0025, 0), (R+.002, .0065), (R-.002, .0065), (R-.002, -.0065)], m=m, seg=76); [box(.0012, .0022, .008 if i % 5 else .0125, ((R+.0026)*math.cos(i*TAU/60), (R+.0026)*math.sin(i*TAU/60), 0), 'black' if m == 'gold' else 'gold', (0, 0, math.degrees(i*TAU/60)), c=True, b=0) for i in range(60)]
            for b in (.4, .4+math.pi):
                gem(.0105, (R*math.cos(b), R*math.sin(b), 0), 'glow#7ae0ff*1.4', (0, 90, math.degrees(b)), setting='gold'); [rod((R*math.cos(b), R*math.sin(b), 0), (R*math.cos(b)-.0*q, R*math.sin(b), q*.026), .003, 'gold', .0006, 6) for q in sides()]


@asset('fantasy', 'wand-star-fairy', MG+' match-3', 'magic princess sparkle')
def _():
    t = np.linspace(0, 1, 90); lathe([(0, -.002), (.0075, 0), (.0085, .01), (.0065, .03), (.006, .24), (.0075, .262), (.005, .28), (0, .28)], m='gloss#fdf4fa', seg=20)
    for o, m in ((0, 'gloss#f08ac4'), (math.pi, 'gold')):
        r = .0072; tube(np.c_[r*np.cos(t*42+o), r*np.sin(t*42+o), .02+t*.235], .0019, m, 6, 0)
    for z, k in ((.004, 1.2), (.072, 1), (.255, 1.1)):
        lathe([(.006*k, -.006), (.0105*k, -.0045), (.0088*k, 0), (.0105*k, .0045), (.006*k, .006)], (0, 0, z), 'gold', 22)
    gem(.0125, (0, 0, -.013), 'gem#f04aa8', (180, 0, 0), n=8, setting='gold', claws=4)
    lathe([(0, .262), (.008, .266), (.012, .278), (.007, .288), (.0105, .2945), (0, .3)], m='gold', seg=20)
    with node('star', 0, 0, .37):
        s0 = star(5, .082, .04)
        P = lambda k, y: [(x*k, y, z*k) for x, z in s0]
        loft([P(.02, -.019), P(.52, -.0145), P(1, -.004), P(1, .004), P(.52, .0145), P(.02, .019)], 'glow#ffd84a*.8', soft=5)
        q = np.array([(x, 0, z) for x, z in s0])*1.02; tube(q, .0042, 'gold', 8, 0, True); [ball(.0066, tuple(q[i]), 'gold', seg=12, rows=8) for i in range(0, 10, 2)]; [gem(.0125, (0, f*.0165, 0), 'gem#f04aa8', (90 if f < 0 else -90, 0, 0), setting='gold') for f in sides()]
        lathe([(.101, -.0035), (.106, -.0035), (.1075, 0), (.106, .0035), (.101, .0035), (.0995, 0), (.101, -.0035)], m='gold', seg=64, rot=(90, 0, 0))
        for i in range(10):
            a = math.pi/2+(i+.0)*TAU/10; x, z = .1035*math.cos(a), .1035*math.sin(a)
            ball(.0066, (x, 0, z), 'gem#f04aa8', seg=14, rows=9) if i % 2 else ball(.0045, (x, 0, z), 'enamel#fbf4ee', seg=12, rows=8)
        for s in sides():       # gauzy wings with gold veins
            for k, (L, h, el) in enumerate(((.12, .062, 34), (.085, .045, -22))):
                e = math.radians(el)
                def wg(u, v):
                    w = h*math.sin(math.pi*(u*.9+.06))**.75*(v-.5); r = .098+L*u; return s*(r*math.cos(e*.55)*1.0-w*math.sin(e)), .004+.02*math.sin(u*2)+.003*math.cos(v*9), .098*math.sin(e*.55)*.6+L*u*math.sin(e)+w*math.cos(e)
                p = sheet(wg, 14, 8, 'leaf#ffffff', 0); p.tint = np.tile(np.linspace(0, 1, 15), 9)[:, None]*(lin('#d8b4ff')-lin('#ffd6ee'))+lin('#ffd6ee'); [tube([wg(u, v) for u in np.linspace(0, .94, 10)], [.0014]*9+[.0006], 'gold', 5, 0) for v in (.15, .5, .85)]; tube([wg(u, 0) for u in np.linspace(0, 1, 14)]+[wg(u, 1) for u in np.linspace(1, 0, 14)], .0013, 'gold', 5, 0)
    # satin bow with long tails
    for s in sides():
        def lp(u, v):
            a = u*TAU; return s*(.003+.037*math.sin(a/2)**1.3), -.012-.004*math.sin(a/2)+(v-.5)*.014*math.sin(a/2)**.5, .279+.013*math.sin(a)*math.sin(a/2)**.6+.004*math.sin(a/2)
        sheet(lp, 24, 4, 'gloss#f07ab8', .0012)
        for i, c in enumerate(('#f07ab8', '#b88af0')):
            sheet(lambda u, v: (s*(.003+(.034+.02*i)*u+.007*math.sin(u*7+i))+(v-.5)*.013*.8, -.014-.004*i-.006*math.sin(u*9+i), .275-(.105+.035*i)*u+(v-.5)*.004), 18, 3, 'gloss'+c, .001)
    ball(.0068, (0, -.0145, .279), 'gloss#f07ab8', s=(1, .8, 1.15), seg=14, rows=9)
    for i in range(9):
        a = i*2.4; k = 1 if i % 3 else 1.5; extr(star(4, .011*k, .0032*k), .003, (.155*math.cos(a), -.02+.03*math.sin(a*1.7), .37+.135*math.sin(a)), 'glow#fff0a8*1.6', b=0)


@asset('fantasy', 'skull-necromancer-orb', MG+' survival-horror', 'dark magic artefact')
def _():
    thrift(1.2); d = 'darksteel'; bn = 'bone#cfc4a4'
    lathe([(0, 0), (.165, 0), (.17, .006), (.165, .018), (.15, .024), (.145, .034), (.11, .045), (.08, .062), (.068, .085), (.072, .1), (.105, .112), (.11, .122), (.1, .128), (0, .125)], m=d, seg=8, soft=20)
    for i in range(8):
        a = (i+.5)*TAU/8; [tube([(x*.012*-math.sin(a)+.132*math.cos(a), x*.012*math.cos(a)+.132*math.sin(a), .0395+z*.0) for x, z in l], .0022, 'glow#5aff6a*1.6', 5, 0) for l in ([(-1, 0), (1, 0)],)]; ball(.0085, (.157*math.cos(a+TAU/16), .157*math.sin(a+TAU/16), .024), 'bone#cfc4a4', seg=9, rows=6)
    for i in range(5):          # grave candles on the plinth
        a = -math.pi/2+(i-2)*1.15+.58
        candle((.035, .055, .042, .06, .03)[i], .011, (.137*math.cos(a), .137*math.sin(a), .03), 'wax#cfc8a8', lit=True)
    skull(.086, (0, .012, .245), bn, 'glow#6aff5a*2')
    for k in range(3):          # cracks across the brow
        t = np.linspace(0, 1, 7); P = np.c_[.02+.03*t*(k-1)+.004*np.sin(t*19+k), t*0, .3+.035*t]; 
    for i in ring(4, .0, 45):   # skeletal talons clutching the skull
        J = [(.088, 0, .108), (.15, 0, .145), (.172, 0, .23), (.152, 0, .325), (.098, 0, .395), (.062, 0, .418)]
        for a, b, r in zip(J, J[1:], (.0125, .0115, .0105, .009, .0065)):
            tube([a, tuple((np.array(a)*.5+np.array(b)*.5)), b], [r*1.15, r*.72, r*1.05] if r > .007 else [r*1.1, r*.8, r*.12], d, 9, 3); ball(r*1.3, a, d, seg=10, rows=7)
        ball(.0085, (.181, 0, .23), 'gem#2ad84a', s=(.6, 1, 1.3), seg=10, rows=7)
    ball(.058, (0, .008, .452), 'gem#2ac848', seg=32, rows=20)
    for k in range(4):          # souls coiling on the orb
        t = np.linspace(0, 1, 26); a = k*TAU/4+t*4.4; e = -1.1+2.2*t; tube(np.c_[.0595*np.cos(e)*np.cos(a), .008+.0595*np.cos(e)*np.sin(a), .452+.0595*np.sin(e)], list(.0004+.0022*np.sin(math.pi*t)), 'glow#c8ffb0*1.9', 6, 0, flat=.6)
    for i in range(4):          # rising wisps
        t = np.linspace(0, 1, 30); a = i*TAU/4+t*4.6; r = .175+.03*np.sin(t*5); tube(np.c_[r*(1-.35*t)*np.cos(a), r*(1-.35*t)*np.sin(a), .12+.42*t], list(np.interp(t, [0, .15, .5, 1], [.0006, .004, .0034, .0004])), 'glow#5aff6a*1.2', 7, 0)
