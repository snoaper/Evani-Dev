"""Batch 4: aircraft, boats and hand tools."""
from batch_04_lib import *  # noqa: F401,F403

# ---- aircraft
AIR = 'flight open-world-adventure driving-and-truck-sim'


@asset('vehicles', 'biplane-red', AIR+' space-dogfighting', 'plane aircraft vintage propeller')
def _():
    r, w, wd = 'paint#b8302a', 'paint#ece6d6', 'walnut'
    save(1.3)
    rich(1.0)
    with at(0, 0, 1.35):
        b = Body([(.44, .45, -2.02, 0), (.49, .52, -1.6, 0), (.49, .58, -.5, .01), (.43, .50, .6, .03), (.24, .32, 1.9, .09), (.05, .17, 2.9, .13)], r, sq=1.35)
        # aluminium cowl, nine-cylinder radial, exhaust collector
        lathe([(.36, -.02), (.47, -.02), (.505, .06), (.50, .28), (.45, .36), (.40, .36), (.43, .26), (.42, .06), (.36, -.02)], (0, -1.98, 0), 'steel', 52, (90, 0, 0), sm=2)
        cyl(.40, .04, (0, -2.02, 0), 'black', axis='y', seg=36)
        for i in ring(9, .245, 10, 'y'):
            for k in range(5):
                lathe([(0, 0), (.066-.003*k, 0), (.066-.003*k, .010), (0, .010)], (-.10+.030*k, -2.16, 0), 'gunmetal', 14, axis='z', rot=(0, 90, 0))
            cyl(.045, .216, (0, -2.16, 0), 'steel', axis='x', seg=10)
            box(.05, .084, .084, (.122, -2.16, 0), 'steel', c=True, b=.012)
            rod((-.13, -2.235, .02), (.09, -2.215, .02), .008, 'chrome', seg=7)
        lathe([(0, 0), (.15, 0), (.13, .10), (.06, .16), (0, .16)], (0, -2.08, 0), 'gunmetal', 32, (90, 0, 0))
        airscrew(1.12, 2, (0, -2.40, 0), 'wood#6a3c22', 'chrome', w=.075, spin=.12, tip='brass')
        for s in sides():
            tube([(s*.36, -1.72, -.40), (s*.44, -1.45, -.48), (s*.42, -.80, -.52), (s*.45, -.55, -.54)], .040, 'rust', 14, 4)
        for y in (-1.62, -1.28):
            b.seam(y, .006)
        for s in sides():
            for i in range(5):
                b_ = b.frame(-1.45, (90-s*90)+s*(-14+i*12), .0)
                with within(b_):
                    box(.14, .028, .014, m='black', c=True, b=.003)
        # fabric over ribs on the rear body
        for a in (18, 46, 134, 162, -20, 200):
            b.line(.65, 2.8, a, .0075, r)
        # wings: fabric ribs, ailerons, roundels
        W = {}
        for z, y0, dih, tag in ((-.42, -.82, .14, 'low'), (1.05, -1.12, .10, 'up')):
            for s in sides():
                g = Wing((y0, y0+1.12), (y0+.02, y0+1.06), 3.55, r, (0, 0, z), s, dih, x0=.30 if tag == 'low' else 0, t=.095, t2=.085, round_=.16)
                W[tag, s] = g
                for u in np.linspace(.07, .90, 10):
                    g.rib(u, .0065, r, .04, .97, 6)
                g.flap(.55, .88, .76, .0075)
                if tag == 'up':
                    g.disc(.74, .42, ((.36, w), (.27, 'paint#24509a'), (.13, 'paint#d8a82a')), .006)
                else:
                    g.disc(.74, .42, ((.36, w), (.27, 'paint#24509a'), (.13, 'paint#d8a82a')), .006, (True,))
        box(.62, .95, .09, (0, -.62, 1.03), r, b=.03)
        P = lambda tag, s, u, v, low: W[tag, s].top(u, v, 0, low)
        for s in sides():
            for ul, uu in ((.33, .37), (.80, .81)):
                for v in (.20, .72):
                    a, c = P('low', s, ul, v, False), P('up', s, uu, v, True)
                    tube([a, (a+c)/2, c], [.022, .030, .022], wd, 10, 2, flat=2.0)
                    for q in (a, c):
                        box(.07, .09, .025, tuple(q), 'steel', c=True, b=.006)
            for v in (.20, .72):
                for d in (-.02, .02):
                    rod(P('low', s, .33, v, False)+[0, d, 0], P('up', s, .81, v, True)+[0, d, 0], .0045, 'steel', seg=5)
                    rod(P('low', s, .80, v, False)+[0, d, 0], P('up', s, .37, v, True)+[0, d, 0], .0045, 'steel', seg=5)
            for y, y2 in ((-.95, -.98), (-.30, -.40)):
                tube([b.at(y, 90-s*42), (s*.36, (y+y2)/2, .80), (s*.30, y2, 1.01)], [.020, .027, .020], wd, 10, 2, flat=1.8)
            # undercarriage with bungee-sprung axle
            hub = np.array([s*.66, -1.18, -1.05])
            tyre(.30, .11, tuple(hub), r, name='wheel_l' if s > 0 else 'wheel_r', holes=0, rim=.74)
            for y in (-1.38, -.70):
                tube([b.at(y, -90+s*38), hub+[-s*.10, .0, .03]], .028, 'gunmetal', 10, 0, flat=1.7)
            for k in range(5):
                torus(.036, .010, tuple(hub+[-s*(.085+.0*k), 0, -.02+.016*k]), 'black', seg=12, seg2=6)
            rod(b.at(-1.38, -90+s*38), (-s*.55, -1.18, -1.02), .005, 'steel', seg=5)
        rod((-.72, -1.18, -1.05), (.72, -1.18, -1.05), .024, 'steel')
        # tail
        for s in sides():
            h = Wing((2.12, 2.92), (2.34, 2.86), 1.18, r, (0, 0, .20), s, 0, t=.07, round_=.5)
            h.flap(.06, .93, .58, .005)
            for u in (.25, .45, .65):
                h.rib(u, .005, r, .05, .95, 6)
            rod((s*.62, 2.62, .21), (0, 2.62, .74), .0045, 'steel', seg=5)
        v = Wing((2.12, 3.02), (2.62, 3.08), .92, w, (0, 0, .20), 0, t=.07, round_=.7)
        v.flap(.05, .92, .52, .005)
        tube([(0, 2.7, -.02), (0, 2.92, -.22), (0, 3.08, -.30)], [.030, .024, .020], wd, 10)
        box(.05, .09, .03, (0, 3.08, -.33), 'iron', b=.006)
        # cockpit: padded rim, seat, windscreen, dials and stick
        q = [(.27*math.cos(t), .26+.42*math.sin(t), .565-.045*math.sin(t)) for t in np.arange(30)*TAU/30]
        sculpt([ell((0, .26, .52), (.25, .40, .07))], .01, .03, 'black', tol=.003)
        tube(q, .030, 'black', 12, 0, True)
        box(.34, .09, .30, (0, .56, .46), 'black', (-12, 0, 0), b=.03)
        sculpt([cone((0, .74, .50), (0, 1.55, .36), .17, .06, '#b8302a')], .02, .035, 'paint', tol=.002)
        for x0, x1 in ((-.24, -.08), (-.08, .08), (.08, .24)):
            def pane(u, k, x0=x0, x1=x1):
                x = x0+(x1-x0)*u
                return x*(1-.12*k), -.20+.9*x*x+.10*k, .55+.25*k
            sheet(pane, 2, 2, 'glass', 0)
            tube([pane(0, 0), pane(0, 1), pane(1, 1), pane(1, 0)], .009, 'steel', 6, 0)
        for x in (-.10, 0, .10):
            cyl(.038, .02, (x, -.075, .545), 'steel', axis='y', seg=18)
            cyl(.031, .022, (x, -.074, .545), 'gloss#101214', axis='y', seg=18)
        # name and number
        for s in sides():
            b.sign(s, 1.25, '27', .24, w, 0, .012, .012)


@asset('vehicles', 'light-aircraft-white', AIR, 'plane propeller small cessna style')
def _():
    w, bl, gl = 'paint#eef0ef', 'paint#2a5fb0', 'gloss#2f4a5a'
    with at(0, 0, 1.25):
        b = Body([(.12, .13, -2.60, -.04), (.40, .36, -2.42, -.04), (.50, .48, -2.05, 0), (.58, .50, -1.2, -.04), (.62, .53, -.4, -.03), (.56, .55, .5, .08), (.33, .38, 1.5, .21), (.14, .18, 3.2, .28), (.04, .10, 3.45, .29)], w, sq=1.5)
        # cabin: raised glasshouse with pillars
        K = [(.50, -1.42, .36), (.50, -.62, .985), (.50, .55, .975), (.40, 1.18, .60)]
        hull([(x*a*.985, y, z) for x in sides() for a, y, z in K]+[(x*.58, y, .35) for x in sides() for y in (-1.05, .8)], gl)
        for s in sides():
            for a, c in (((.505, -1.43, .35), (.51, -.63, .985)), ((.585, -.28, .36), (.505, -.28, .985)), ((.585, .40, .36), (.505, .40, .985)), ((.51, .56, .98), (.41, 1.19, .60))):
                beam((s*a[0], a[1], a[2]), (s*c[0], c[1], c[2]), .05, .07, w, (0, 1, 0))
            beam((s*.505, -.66, .97), (s*.505, .58, .965), .07, .06, w)
            for y in (-.28, .40):
                tube([b.at(y, 90-s*90+s*a) for a in np.linspace(-46, 32, 9)], .0045, 'black', 4, 0)
            tube([b.at(y, 90-s*(90+46)) for y in np.linspace(-.28, .40, 6)], .0045, 'black', 4, 0)
            with within(b.frame(.27, 90-s*90, .0)):
                box(.12, .035, .025, m='chrome', c=True, b=.006)
        beam((0, -1.42, .40), (0, -.63, .99), .035, .05, w)
        box(1.02, 1.25, .05, (0, -.04, .955), w, b=.02)
        # cheat lines
        for a, c, k in ((4, bl, .055), (-5, 'paint#d8a82a', .020)):
            for s in sides():
                b.patch(-2.35, 3.0, 90-s*(90-a)-k*70, 90-s*(90-a)+k*70, c, .010, 40, 2)
        # cowling: seam, intakes, exhaust, landing light, steps
        b.seam(-1.32, .005)
        b.line(-2.4, -1.32, 8, .004)
        b.line(-2.4, -1.32, 172, .004)
        for s in sides():
            with at(s*.215, -2.475, .0, (0, 0, s*18)):
                sculpt([slab((0, 0, 0), (.130, .05, .072), .045)], .01, .016, 'black', tol=.001)
                q = rrect(.27, .155, .07, 6)
                tube([(x, -.045, z) for x, z in q], .012, w, 8, 0, True)
        ball(.055, (0, -2.52, -.22), 'glow#fff4d8*1.1', s=(1.3, .5, 1))
        tube([(.18, -1.9, -.40), (.18, -1.8, -.56), (.18, -1.62, -.60)], .032, 'rust', 14)
        airscrew(.96, 2, (0, -2.66, -.04), 'plastic#1d1f22', 'chrome', w=.06, spin=.17, tip='paint#e8c83a')
        # high wing with flaps, ailerons, struts, lights
        for s in sides():
            g = Wing((-.82, .72), (-.62, .46), 4.95, w, (0, 0, .985), s, .16, x0=0, t=.13, t2=.11, round_=.06)
            g.flap(.08, .46, .72, .005)
            g.flap(.49, .94, .76, .005)
            for u in (.26, .48, .72):
                g.rib(u, .003, 'plastic#9a9fa4', .03, .72, 7)
            g.spar(.30, .003, 'plastic#9a9fa4')
            g.patch(.965, .995, .03, .97, bl, .004, 3, 14, (False, True))
            ball(.045, tuple(g.p(.985, .30)), 'glow'+('#4cff7a' if s > 0 else '#ff4030'), s=(1, 1.7, .8))
            a, c = b.at(-.10, 90-s*142), g.top(.47, .34, 0, True)
            tube([a, (a+c)/2, c], [.055, .062, .050], w, 16, 3, flat=.38)
            with at(*c):
                sculpt([ell((0, 0, -.01), (.05, .13, .05), '#eef0ef')], .01, .02, 'paint', tol=.002)
            for u in (.15, .40, .55, .88):
                box(.022, .16, .05, tuple(g.top(u, .76, .0, True)), w, c=True, b=.008)
            # main gear leg, brake and fairing
            hub = np.array([s*1.12, .16, -1.02])
            tube([b.at(.12, 90-s*150), (s*.85, .14, -.78), hub-[s*.10, 0, 0]], [.060, .045, .034], w, 14, 5, flat=.45)
            tyre(.225, .15, tuple(hub), 'steel', name='wheel_l' if s > 0 else 'wheel_r')
            cyl(.085, .025, tuple(hub-[s*.085, 0, 0]), 'darksteel', axis='x')
        # nose leg with scissor link
        tyre(.20, .13, (0, -2.02, -1.045), 'steel', name='nose_wheel')
        rod((0, -1.98, -.35), (0, -2.0, -.72), .042, w)
        rod((0, -2.0, -.72), (0, -2.02, -.86), .026, 'chrome')
        for s in sides():
            beam((s*.095, -2.02, -1.04), (s*.095, -2.02, -.86), .02, .05, 'steel', (0, 1, 0))
        box(.22, .06, .035, (0, -2.02, -.87), 'steel', b=.008)
        tube([(0, -1.95, -.70), (0, -1.87, -.79), (0, -1.96, -.88)], .012, 'steel', 8, 0)
        # tail
        for s in sides():
            h = Wing((2.72, 3.48), (2.92, 3.44), 1.62, w, (0, 0, .30), s, .02, t=.09, round_=.10)
            h.flap(.06, .93, .62, .0045)
            h.patch(.955, .99, .04, .96, bl, .004, 3, 10, (False, True))
        v = Wing((2.45, 3.40), (3.16, 3.66), 1.28, bl, (0, 0, .36), 0, t=.09, round_=.06)
        v.flap(.03, .90, .66, .0045)
        hull([(x*.02, y, z) for x in sides() for y, z in ((1.55, .56), (2.62, .44), (2.72, .82))], bl)
        ball(.035, tuple(v.p(1.0, .6)+[0, 0, .02]), 'glow#ff4030', seg=14)
        for s in sides():
            b.sign(s, 1.62, 'L4 EX', .17, bl, 27, .008, .006)
        rod((0, .2, 1.05), (.0, .42, 1.42), .006, 'steel', .003, 7)
        tube([(0, 1.0, .80), (0, 1.05, .92), (0, 1.35, .92)], .010, w, 8)


@asset('vehicles', 'airliner-jumbo', AIR+' tycoon', 'plane passenger jet airport')
def _():
    w, c, gl, gy = 'paint#f1f3f4', 'paint#1f6a9a', 'gloss#22303c', 'paint#b9bfc4'
    save(1.4)
    rich(2.5)
    with at(0, 0, 3.4):
        b = Body([(.10, .10, -17.1, -.62), (.72, .62, -16.6, -.52), (1.25, 1.12, -15.8, -.32), (1.72, 1.68, -14.3, -.06), (1.95, 1.95, -12, 0), (1.95, 1.95, -4, 0), (1.95, 1.95, 7, 0), (1.62, 1.66, 11.2, .30), (.95, 1.05, 14.8, .78), (.28, .38, 17.6, 1.16)], w, n=44, sm=7)
        # windows, doors, belly and cheat line
        for s in sides():
            a0 = 90-s*90
            b.patch(-14.6, 13.2, a0-s*13.5, a0-s*9.0, c, .018, 44, 2)
            b.patch(-14.6, 12.6, a0-s*16.2, a0-s*15.0, 'paint#d8a82a', .018, 44, 1)
            for y in np.arange(-12.5, 10.7, .48):
                if min(abs(y-d) for d in (-13.2, -5.3, 2.6, 10.4)) < .62:
                    continue
                with within(b.frame(y, a0+s*9.5, 0)):
                    extr(rrect(.20, .30, .09, 2), .012, m=gl, plane='xy', b=0)
            for y in (-13.2, -5.3, 2.6, 10.4):
                q = [b.at(y+x, a0+s*(5+t*30), .004) for x, t in ((-.42, -1), (.42, -1), (.46, -.9), (.46, .9), (.42, 1), (-.42, 1), (-.46, .9), (-.46, -.9))]
                tube(q, .018, 'plastic#7d848b', 4, 0, True)
                with within(b.frame(y, a0+s*15, 0)):
                    extr(rrect(.16, .22, .06, 3), .016, m=gl, plane='xy', b=0)
        for y in (-14.6, -9.4, -1.2, 6.2, 12.2):
            b.seam(y, .009, 'plastic#8d949b')
        sculpt([ell((0, 1.0, -1.72), (1.72, 5.4, .62), '#dfe3e6')], .1, .20, 'paint', tol=.01)
        # cockpit glazing
        for s in sides():
            for i, (a0, a1, y0, y1) in enumerate(((60, 88, -15.85, -15.22), (33, 57, -15.72, -15.02), (14, 31, -15.45, -14.72))):
                A = [90-s*(90-a) for a in (a0, a1)]
                b.patch(y0, y1, A[0], A[1], gl, .012, 5, 5)
        lathe([(0, 0), (.03, 0), (.02, .5), (0, .55)], (0, -17.05, -.62), 'steel', 10, (90, 0, 0))
        n = 0
        for s in sides():
            g = Wing((-4.4, 4.0), (5.3, 7.0), 15.4, gy, (0, 0, -1.12), s, 1.75, x0=.9, t=.125, t2=.10, round_=.03, ns=9, bend=lambda u: u)
            g.flap(.12, .40, .74, .014)
            g.flap(.44, .70, .74, .014)
            g.flap(.76, .95, .76, .014)
            for u0, u1 in ((.14, .30), (.36, .60), (.66, .94)):
                g.patch(u0, u1, .005, .075, 'steel', .008, 8, 3)
            for u in (.2, .38, .56, .74):
                g.rib(u, .008, 'plastic#8d949b', .10, .72, 5, (False,))
                q = g.top(u, .72, .0, True)
                sculpt([ell(q+[0, .55, -.06], (.13, 1.1, .17), '#b9bfc4')], .02, .10, 'paint', tol=.008)
            # winglet
            t0, t1 = g.p(.985, .06), g.p(.985, .96)
            loft([[t0, (t0+t1)/2+[0, 0, .05], t1, (t0+t1)/2-[0, 0, .05]], [t0+[s*.30, .50, .55], (t0+t1)/2+[s*.32, .42, .55], t1+[s*.30, .36, .55], (t0+t1)/2+[s*.27, .42, .55]], [t0+[s*.45, 1.30, 1.75], t1+[s*.45, .28, 1.75]-(t1-t0)*.25, t1+[s*.45, .62, 1.75], t1+[s*.43, .28, 1.75]-(t1-t0)*.25]], c, sm=4, soft=30)
            ball(.09, tuple(g.p(.98, .2)), 'glow'+('#4cff7a' if s > 0 else '#ff4030'), seg=12)
            # engines: lipped nacelle, fan, spinner, core and pylon
            for u, r_ in ((.32, .92), (.62, .88)):
                q = g.p(u, .0)
                x, y, z = q[0], q[1]+.35, q[2]-1.28*r_
                n += 1
                with at(x, y, z):
                    lathe([(r_*.82, 1.45), (r_*.80, 1.80), (r_*.90, 1.93), (r_*1.02, 1.80)], m='chrome', seg=32, rot=(90, 0, 0), sm=2)
                    lathe([(r_*1.02, 1.80), (r_*1.12, 1.1), (r_*1.12, .2), (r_*.94, -1.0), (r_*.90, -1.0), (r_*.98, .1), (r_*.80, 1.45), (r_*.82, 1.80)][::-1], m=c, seg=36, rot=(90, 0, 0), sm=2)
                    torus(r_*1.122, .010, (0, -.55, 0), 'plastic#164a6c', axis='y', seg=36, seg2=4)
                    cyl(r_*.80, .04, (0, -1.30, 0), 'black', axis='y', seg=32)
                    with node(f'fan_{n}', 0, -1.42, 0):
                        for i in ring(18, 0, 0, 'y'):
                            loft([[(a*wd*math.cos(t)-b_*.012*math.sin(t), a*wd*math.sin(t)+b_*.012*math.cos(t), r_*z_) for a, b_ in ((-1, 0), (0, -1), (1, 0), (0, 1))] for z_, wd, t in ((.2, .06, .5), (.5, .085, .8), (.79, .10, 1.05))], 'darksteel', soft=30)
                        lathe([(0, 0), (r_*.24, 0), (r_*.20, .16), (r_*.10, .34), (0, .42)], (0, .06, 0), 'gunmetal', 26, (90, 0, 0), sm=2)
                        tube([(.0+r_*.14*math.cos(t*2)*(1-t/4), -.10-.07*t, r_*.14*math.sin(t*2)*(1-t/4)) for t in np.linspace(0, 2.6, 14)], .014, 'white', 5, 0)
                    lathe([(r_*.60, 1.0), (r_*.62, -.9), (r_*.48, -1.5), (r_*.44, -1.5), (r_*.40, -1.0), (0, -1.0)][::-1], m='gunmetal', seg=32, rot=(90, 0, 0))
                    lathe([(0, -2.05), (r_*.12, -1.75), (r_*.28, -1.2), (r_*.28, -.9), (0, -.9)], m='darksteel', seg=26, rot=(90, 0, 0))
                P = [(x, y-.9, z+r_*1.10), (x, y+.3, z+r_*1.12), (x, y+1.9, z+r_*.72)]
                T = [g.top(u, v, -.02, True) for v in (.02, .12, .42)]
                loft([[P[0]+np.array([-.02, 0, 0]), P[1]+np.array([-.14, 0, 0]), P[2]+np.array([-.05, 0, 0]), P[2]+np.array([.05, 0, 0]), P[1]+np.array([.14, 0, 0]), P[0]+np.array([.02, 0, 0])],
                      [T[0]+[-.02, 0, 0], T[1]+[-.14, 0, 0], T[2]+[-.05, 0, 0], T[2]+[.05, 0, 0], T[1]+[.14, 0, 0], T[0]+[.02, 0, 0]]], gy, soft=40)
            # main gear bogies
            for y in (.85, 2.35):
                for q in sides():
                    tyre(.60, .40, (s*2.45+q*.40, y, -2.80), gy, holes=6)
            beam((s*2.45, .70, -2.76), (s*2.45, 2.5, -2.76), .16, .18, 'steel')
            for y in (.85, 2.35):
                rod((s*2.05, y, -2.80), (s*2.85, y, -2.80), .07, 'steel')
            rod((s*2.45, 1.6, -2.72), (s*2.45, 1.6, -1.9), .10, 'chrome')
            rod((s*2.45, 1.6, -2.0), (s*2.30, 1.6, -.9), .15, 'steel')
            tube([(s*2.45, 1.45, -2.1), (s*2.45, 1.10, -2.35), (s*2.45, 1.45, -2.62)], .05, 'steel', 8, 0)
            rod((s*2.42, 1.6, -1.9), (s*1.4, 1.6, -1.3), .06, 'steel')
            box(.05, 1.7, .75, (s*2.72, 1.6, -1.75), w, (0, s*12, 0), b=.02)
            h = Wing((13.1, 16.2), (16.0, 17.5), 5.4, w, (0, 0, .95), s, .55, x0=.5, t=.10, round_=.05)
            h.flap(.10, .93, .70, .011)
        v = Wing((10.6, 16.4), (15.9, 18.0), 5.7, c, (0, 0, 1.55), 0, t=.105, round_=.03)
        v.flap(.06, .92, .70, .011)
        for s in (False, True):
            q = v.top(.62, .42, .045, s)
            sg = -1 if s else 1
            with at(*q, rot=(0, 0, sg*90)):
                lathe([(0, -.004), (.95, -.004), (.95, .004), (0, .004)], m='paint#f1f3f4', seg=44, rot=(90, 0, 0))
                extr([(-.72, -.25), (-.05, .12), (.75, .52), (.18, -.10), (.55, -.42), (-.05, -.18)], .02, (0, -.012, 0), 'paint#d8a82a', b=0)
        hull([(x*.13, y, z) for x in sides() for y, z in ((8.6, 1.72), (11.2, 1.4), (11.6, 2.6))], c)
        for q in sides():
            tyre(.45, .28, (q*.27, -13.3, -2.95), gy)
        rod((-.27, -13.3, -2.95), (.27, -13.3, -2.95), .06, 'steel')
        rod((0, -13.3, -2.9), (0, -13.25, -2.2), .08, 'chrome')
        rod((0, -13.25, -2.3), (0, -13.15, -1.5), .12, 'steel')
        rod((0, -13.2, -2.1), (0, -12.2, -1.6), .06, 'steel')
        for q in sides():
            box(.04, 1.3, .6, (q*.42, -13.1, -2.35), w, (0, q*10, 0), b=.015)
            ball(.09, (q*.14, -13.42, -2.35), 'glow#fff4d8*1.2', s=(1, .5, 1), seg=14)
        for y, z in ((-9.8, 1.95), (3.4, 1.95)):
            hull([(x*.03, y+a, z+k) for x in sides() for a, k in ((-.35, -.05), (.35, -.05), (.10, .42), (.35, .42))], w)
        ball(.12, (0, 1.0, 1.96), 'glow#ff4030*1.2', s=(1, 1.4, .8), seg=14)
        for s in sides():
            b.sign(s, -8.8, 'AURORA', .72, c, 38, .02, .012)


@asset('vehicles', 'hot-air-balloon', AIR+' walking-sim endless-runner', 'aircraft balloon travel')
def _():
    rich(1.0)
    C = ('#d8402f', '#f0b030', '#e8e0cc', '#2f7f9a')
    pr = spline([(.78, 4.0), (1.15, 4.55), (2.1, 5.9), (3.3, 7.5), (4.0, 9.6), (3.75, 11.4), (2.6, 13.0), (1.2, 13.75), (.0, 13.95)], 5)
    s_ = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pr, axis=0), axis=1))]
    s_ /= s_[-1]
    P = lambda v: [np.interp(v, s_, pr[:, i]) for i in (0, 1)]
    n = 24
    # billowing gores: panels puff out between the load tapes and pull at every seam
    def gore(a0, a1, v0, v1):
        def f(u, v):
            q = v0+(v1-v0)*v
            r, z = P(q)
            r *= 1+.034*math.sin(math.pi*u)*min(1, q*6)*(1+.12*math.sin(q*TAU*9)*(1-abs(2*u-1)))
            a = a0+(a1-a0)*u
            return r*math.cos(a), r*math.sin(a), z
        return f
    for g in range(n):
        a0, a1 = g*TAU/n, (g+1)*TAU/n
        c = C[g % 4]
        sheet(gore(a0, a1, .045, .36), 5, 8, 'canvas'+c, 0)
        sheet(gore(a0, a1, .36, .47), 5, 3, 'canvas'+C[(g+2) % 4], 0)
        sheet(gore(a0, a1, .47, .95), 5, 12, 'canvas'+c, 0)
        sheet(gore(a0, a1, .95, 1.), 3, 2, 'canvas#d8402f', 0)
        tube([(P(v)[0]*1.001*math.cos(a0), P(v)[0]*1.001*math.sin(a0), P(v)[1]) for v in np.linspace(.03, .985, 20)], .022, 'canvas#3a2f28', 4, 0)
        sheet(gore(a0, a1, .0, .045), 3, 2, 'canvas#2a2624', 0)
    for v in (.045, .36, .47, .95):
        r, z = P(v)
        q = [(r*(1.002+.034*abs(math.sin(a*n/2))*min(1, v*6))*math.cos(a), r*(1.002+.034*abs(math.sin(a*n/2))*min(1, v*6))*math.sin(a), z) for a in np.arange(72)*TAU/72]
        tube(q, .018, 'canvas#3a2f28', 4, 0, True)
    torus(.785, .035, (0, 0, 4.0), 'steel', seg=40, seg2=8)
    # suspension: cables from tape to load frame, frame to basket
    for i in range(12):
        a = (i+.5)*TAU/12
        k = np.array([math.cos(a), math.sin(a)])
        f = k*.46/max(abs(k))*.82
        rod((.785*k[0], .785*k[1], 4.0), (f[0], f[1], 2.42), .0075, 'steel', seg=5)
        ball(.022, (.785*k[0], .785*k[1], 4.0), 'steel', seg=8, rows=6)
    for x in sides():
        for y in sides():
            tube([(x*.56, y*.56, 1.18), (x*.50, y*.50, 1.8), (x*.38, y*.38, 2.40)], .026, 'leather#6b4226', 12, 3)
            for z in (1.35, 1.75, 2.15):
                t = (z-1.18)/1.22
                torus(.029, .008, (x*(.56-.18*t), y*(.56-.18*t), z), 'brass', seg=10, seg2=4)
    tube([(-.40, -.40, 2.40), (.40, -.40, 2.40), (.40, .40, 2.40), (-.40, .40, 2.40)], .028, 'steel', 12, 0, True)
    for s in sides():
        rod((s*.16, -.40, 2.40), (s*.16, .40, 2.40), .018, 'steel')
        # twin burners with coils and hoses
        lathe([(0, 0), (.075, 0), (.10, .03), (.10, .07), (.085, .09), (.085, .12), (0, .12)], (s*.16, 0, 2.38), 'steel', 28)
        tube([(s*.16+.105*math.cos(t), .105*math.sin(t), 2.50+.012*t) for t in np.linspace(0, 25, 64)], .014, 'copper', 5, 0)
        torus(.105, .012, (s*.16, 0, 2.82), 'steel', seg=28, seg2=7)
        hose((s*.16, 0, 2.38), (s*.44, .42, 1.02), .013, 'leather#1c1a1a', mid=(s*.42, .36, 1.9))
        # gas bottles strapped in the corners
        with at(s*.43, .43, .10):
            lathe([(0, 0), (.115, .01), (.125, .05), (.125, .62), (.10, .70), (.05, .73), (.05, .76), (.075, .77), (.075, .84), (0, .84)], m='steel', seg=22)
            for z in (.18, .52):
                torus(.128, .010, (0, 0, z), 'leather#3a2618', seg=28, seg2=6)
            cyl(.03, .04, (0, 0, .84), 'brass', seg=14)
    flame(1.25, .20, (.0, 0, 2.62), 7)
    # basket: woven wicker over stakes, leather rim, skids
    for f in range(4):
        with at(rot=(0, 0, 90*f)):
            nx, nz = 19, 15
            for j in range(nz):
                z = .09+1.06*j/(nz-1)
                bow = .025*math.sin(math.pi*j/(nz-1))
                tube([((2*i/(nx-1)-1)*.60, -(.60+bow+.015*(1 if (i+j) % 2 else -1)), z) for i in range(nx)], .027, 'straw#a8743a', 4, 0, flat=1.3)
            for i in range(0, nx, 2):
                x = (2*i/(nx-1)-1)*.60
                rod((x, -.612, .06), (x, -.612, 1.17), .014, 'straw#a8743a', seg=5)
            for x in (-.22, .22):
                box(.16, .03, .11, (x, -.632, .42), 'straw#6a4424', b=.008)
            tube([(-.40, -.655, .98), (-.3, -.675, .90), (.3, -.675, .90), (.40, -.655, .98)], .014, 'rope', 7, 4)
    for x in sides():
        for y in sides():
            tube([(x*.60, y*.60, .02), (x*.615, y*.615, .6), (x*.60, y*.60, 1.18)], .048, 'leather#5a3622', 12, 3)
    q = rrect(1.24, 1.24, .10, 4)
    tube(np.c_[q, np.full(len(q), 1.19)], .058, 'leather#6b4226', 14, 0, True)
    box(1.16, 1.16, .05, (0, 0, .05), 'leather#6b4226', b=.01)
    for x in (-.40, 0, .40):
        box(.09, 1.26, .06, (x, 0, 0), 'leather#5a3622', b=.012)
    # sandbags and mooring rope
    for f in range(4):
        with at(rot=(0, 0, 90*f)):
            for x in sides():
                with at(x*.36, -.70, .62):
                    sculpt([ell((0, 0, 0), (.095, .065, .14)), cone((0, 0, .12), (0, 0, .18), .026, .045)], .03, .030, 'canvas', disp=lambda P: .004*np.sin(np.arctan2(P[..., 1], P[..., 0])*7)*(P[..., 2] > .04), tol=.002, base='#b89a6a')
                    torus(.030, .008, (0, 0, .145), 'rope', seg=14, seg2=6)
                    rod((0, .02, .16), (0, .05, .52), .008, 'rope', seg=6)
    for i in range(2):
        torus(.12-.024*i, .015, (0, -.668-.006*i, .30), 'rope', axis='y', seg=26, seg2=7)


@asset('vehicles', 'helicopter-rescue', AIR+' military-fps', 'aircraft chopper')
def _():
    r, w, gl, d = 'paint#d0302a', 'paint#f0efe8', 'gloss#1c303e', 'gunmetal'
    with at(0, 0, 1.35):
        b = Body([(.08, .08, -2.68, -.36), (.45, .36, -2.48, -.33), (.78, .66, -1.95, -.18), (.94, .92, -1.1, .02), (.97, .98, -.1, .06), (.90, .90, .75, .12), (.56, .58, 1.7, .36), (.27, .30, 2.7, .54), (.17, .20, 4.2, .68), (.12, .16, 5.3, .78)], r, sq=1.3)
        # glazing: bubble nose, side windows, door
        for s in sides():
            q = lambda a: 90-s*(90-a)
            b.patch(-2.36, -1.22, q(36), q(86), gl, .010, 12, 10)
            b.patch(-2.42, -1.95, q(-34), q(16), gl, .010, 7, 7)
            b.patch(-1.62, -1.08, q(-6), q(30), gl, .010, 6, 7)
            b.patch(-.62, .30, q(2), q(36), gl, .022, 8, 8)
            # sliding door outline, rail and handle
            tube([b.at(y, q(a), .003) for y, a in ((-.82, 42), (.50, 42), (.50, -42), (-.82, -42))]+[b.at(-.82, q(42), .003)], .008, 'black', 5, 0)
            b.line(-.8, 1.35, q(-8), .017, 'steel')
            with within(b.frame(-.70, q(-3), 0)):
                box(.14, .04, .04, m='chrome', c=True, b=.01)
            # stripes and cross
            b.patch(-2.0, 4.9, q(-22), q(-15), w, .007, 44, 2)
            b.patch(-1.9, 4.9, q(-27), q(-24.5), 'paint#e8b02a', .007, 44, 1)
            with within(b.frame(.95, q(14), .010)):
                cyl(.215, .010, m=w, seg=32)
                for k in (0, 90):
                    box(.30, .10, .012, (0, 0, .006), r, (0, 0, k), b=.001)
            b.sign(s, 2.9, 'RESCUE', .20, w, 0, .010, .010)
            vent(.34, .20, 6, (s*.62, .80, 1.02), rot=(0, 0, s*90), d=.03)
            # exhaust stacks
            with at(s*.42, 1.25, 1.02, (-62, 0, s*22)):
                pipe(.135, .105, .42, m='rust', seg=28)
                cyl(.10, .02, (0, 0, .1), 'black', seg=20)
            # skids with cross tubes, steps
            tube([(s*1.02, -2.18, -1.00), (s*1.02, -2.02, -1.16), (s*1.02, -1.6, -1.23), (s*1.02, 1.45, -1.23)], .048, d, 14, 5)
            for y in (-1.15, .68):
                tube([(0, y, -.86), (s*.55, y, -.88), (s*.90, y, -1.02), (s*1.02, y, -1.21)], .042, d, 12, 5)
                box(.13, .16, .06, (s*1.02, y, -1.25), d, b=.012)
            box(.16, .85, .035, (s*1.02, -.18, -1.02), 'plastic#24272c', b=.008)
            for y in (-.50, .14):
                rod((s*1.02, y, -1.02), (s*1.02, y, -1.2), .018, d)
        beam((0, -2.40, .02), (0, -1.24, .985), .055, .05, r)
        for s in sides():
            rod((s*.05, -2.10, .30), (s*.34, -1.62, .66), .009, 'black', seg=6)
        # searchlight, tow hook, nose camera
        with at(0, -1.70, -.90):
            cyl(.05, .10, (0, 0, 0), d)
            ball(.13, (0, 0, -.06), d, seg=28)
            ball(.10, (0, -.055, -.075), 'glow#fff4d8*1.3', seg=24)
        ball(.10, (0, -2.52, -.62), 'gloss#101418', seg=26)
        torus(.10, .018, (0, -2.52, -.60), d, seg=26, seg2=7)
        # rescue hoist over the left door
        with at(1.02, -.35, .82):
            beam((-.20, 0, .02), (.36, 0, .05), .07, .08, w)
            cyl(.085, .20, (.20, 0, .02), d, axis='y', seg=24)
            rod((.30, 0, 0), (.30, 0, -.62), .007, 'steel', seg=6)
            torus(.045, .011, (.30, 0, -.67), 'steel', axis='y', seg=20, seg2=7)
        # engine housing and mast
        sculpt([slab((0, .10, 1.02), (.46, 1.02, .22), .16, '#d0302a'), ell((0, 1.15, .92), (.36, .5, .18), '#d0302a')], .14, .045, 'paint', tol=.003)
        for s in sides():
            sculpt([ell((s*.28, -.90, 1.06), (.13, .06, .11))], .01, .022, 'black', tol=.002)
            torus(.12, .020, (s*.28, -.915, 1.06), r, axis='y', seg=28, seg2=8)
        lathe([(.24, 0), (.20, .12), (.10, .20), (.075, .22), (.075, .60), (0, .60)], (0, 0, 1.20), 'steel', 28)
        torus(.20, .022, (0, 0, 1.50), d, seg=32, seg2=8)
        with node('main_rotor', 0, 0, 1.80):
            lathe([(0, -.07), (.17, -.07), (.22, -.03), (.22, .04), (.13, .09), (.10, .16), (0, .17)], m=d, seg=30)
            for i in ring(4):
                box(.42, .12, .07, (.36, 0, -.015), 'steel', b=.018)
                joint(.055, .13, (.24, 0, .02), d, axis='z', n=0)
                rod((.16, .13, -.27), (.34, .12, .0), .014, 'chrome')
                f = foil(.12, 6)
                loft([[(x, (q-.35)*.30, h*.30+.03-.055*((x-.5)/4)**2-(q-.35)*.02) for q, h in f] for x in (.50, .75, 2.2, 3.4, 4.2)], 'plastic#2a2d30', soft=40)
                loft([[(x, (q-.35)*k+dy, h*k+.03-.055*((x-.5)/4)**2-(q-.35)*.02) for q, h in f] for x, k, dy in ((4.2, .30, 0), (4.45, .30, .01), (4.55, .22, .05))], 'paint#f0c030', soft=40)
        # tail: fin, stabilisers, caged rotor
        v = Wing((4.72, 5.45), (5.42, 5.86), 1.22, r, (0, 0, .82), 0, t=.12, round_=.08)
        v.patch(.70, .82, .05, .95, w, .006, 4, 8)
        sheet(lambda a, q: v.top(.70+.12*a, .05+.9*q, .006, True), 4, 8, w, 0)
        hull([(x*.045, y, z) for x in sides() for y, z in ((4.8, .66), (5.4, .66), (5.5, .10), (5.72, .10))], r)
        for s in sides():
            h = Wing((4.05, 4.52), (4.18, 4.50), .95, w, (0, 0, .66), s, 0, t=.12, x0=.1)
            extr([(4.06, .42), (4.62, .42), (4.72, .98), (4.36, .98)], .035, (s*1.06, 0, 0), r, 'yz', b=.010)
        ball(.05, (0, 5.80, 2.08), 'glow#ff4030*1.3', seg=16)
        joint(.09, .22, (.14, 5.42, 1.52), d, n=0)
        with node('tail_rotor', .27, 5.42, 1.52):
            cyl(.055, .10, m='steel', axis='x', seg=20)
            for i in ring(4, 0, 0, 'x'):
                f = foil(.12, 5)
                loft([[(h*.13+(q-.4)*.05, (q-.4)*.13, z) for q, h in f] for z in (.05, .45, .60)], 'plastic#2a2d30')
                loft([[(h*.13+(q-.4)*.05, (q-.4)*.13, z) for q, h in f] for z in (.60, .72)], 'paint#d0302a')
        for y, z in ((1.7, .96), (.9, -.82)):
            hull([(x*.02, y+a, z+k*(1 if z > 0 else -1)) for x in sides() for a, k in ((-.12, 0), (.14, 0), (.06, .22), (.14, .22))], w)


@asset('vehicles', 'glider-sailplane', AIR, 'plane aircraft soaring')
def _():
    w, r, gl = 'gloss#f2f3f2', 'gloss#d0302a', 'gloss#2a4656'
    with at(0, 0, .75):
        b = Body([(.02, .02, -3.30, -.10), (.14, .16, -3.08, -.07), (.26, .30, -2.55, -.02), (.33, .42, -1.65, .04), (.32, .43, -.75, .07), (.21, .28, .15, .12), (.115, .15, 1.2, .15), (.075, .10, 3.7, .19)], w, sm=8, n=40)
        # flush canopy in a slim frame, with the panel and seats showing as tone
        def can(u, v):
            t = (2*v-1)
            y = -2.92+2.0*u
            k = math.sin(math.pi*min(1, max(0, u*.93+.035)))**.62
            p = b.at(y, 90-62*k*t, .012+.085*k*(1-t*t))
            return p
        sheet(can, 28, 14, gl, 0)
        E = [can(u, 0) for u in np.linspace(0, 1, 26)]+[can(u, 1) for u in np.linspace(1, 0, 26)]
        tube(E, .010, 'plastic#d8dad8', 7, 0, True)
        tube([can(.52, v) for v in np.linspace(0, 1, 14)], .010, 'plastic#d8dad8', 7, 0)
        b.patch(-3.24, -2.98, 0, 359.9, r, .004, 5, 32)
        for s in sides():
            b.patch(-2.7, 3.2, 90-s*98, 90-s*94, r, .003, 40, 1)
            b.patch(-2.7, 3.2, 90-s*103, 90-s*101, 'gloss#24509a', .003, 40, 1)
            b.sign(s, 1.75, 'LX7', .13, 'gloss#24509a', 8, .004, .006)
            # long wing with airbrake, ailerons and winglet
            g = Wing((-1.02, -.10), (-.66, -.34), 7.4, w, (0, 0, .34), s, .50, x0=.08, t=.125, t2=.11, round_=.02, ns=9, bend=lambda u: u**1.25)
            g.flap(.05, .52, .80, .0035)
            g.flap(.54, .97, .78, .0035)
            for v in (.50, .56):
                tube([g.top(u, v, .001) for u in np.linspace(.22, .36, 6)], .0035, 'black', 4, 0)
            box(1.02, .035, .035, tuple(g.top(.29, .53, .02)), 'steel', c=True, b=.004)
            g.patch(.90, .985, .03, .96, r, .003, 6, 10, (False, True))
            t0, t1 = g.p(.995, .04), g.p(.995, .96)
            m_ = (t0+t1)/2
            loft([[t0, m_+[0, 0, .012], t1, m_-[0, 0, .012]], [t0+[s*.10, .05, .08], m_+[s*.09, .05, .10], t1+[s*.10, .05, .08], m_+[s*.115, .05, .075]], [t0+[s*.17, .20, .42], m_+[s*.165, .15, .42], t1+[s*.17, .10, .42], m_+[s*.18, .15, .42]]], w, sm=4, soft=40)
        # tail: swept fin with a T tailplane
        v = Wing((3.02, 3.86), (3.42, 3.92), 1.10, w, (0, 0, .20), 0, t=.10, round_=.03)
        v.flap(.02, .96, .64, .0035)
        v.patch(.62, .95, .03, .97, r, .003, 5, 8)
        sheet(lambda a, q: v.top(.62+.33*a, .03+.94*q, .003, True), 5, 8, r, 0)
        for s in sides():
            h = Wing((3.40, 3.92), (3.56, 3.90), 1.42, w, (0, 0, 1.32), s, .03, t=.10, round_=.12)
            h.flap(.04, .93, .66, .003)
        sculpt([ell((0, 3.62, 1.32), (.055, .34, .055), '#f2f3f2')], .02, .018, 'gloss', tol=.001)
        # retractable wheel with doors, tail wheel, hooks
        tyre(.185, .11, (0, -.78, -.46), 'steel', name='wheel')
        for s in sides():
            sheet(lambda u, q: (s*(.075+.05*q), -1.02+.50*u, -.34-.20*q+.02*math.sin(math.pi*u)), 6, 3, w, .008)
            beam((s*.075, -.78, -.46), (s*.09, -.70, -.22), .015, .05, 'steel', (0, 1, 0))
        tyre(.065, .045, (0, 3.45, .03), 'steel', holes=0)
        hull([(x*.018, y, z) for x in sides() for y, z in ((3.25, .11), (3.6, .12), (3.45, .03))], w)
        for y in (-3.1,):
            rod((0, -3.29, -.10), (0, -3.42, -.10), .006, 'steel', .003, 7)
        rod((0, 2.98, .30), (0, 2.70, .52), .005, 'steel', .003, 7)


@asset('vehicles', 'airship-steampunk', AIR+' open-world-rpg', 'zeppelin dirigible fantasy')
def _():
    cv, br, wd = 'canvas#b89a6a', 'brass', 'mahogany'
    save(1.4)
    rich(1.9)
    with at(0, 0, 7):
        prof = spline([(0.02, -9), (1.25, -8.2), (2.45, -6), (3.02, -3), (3.12, 0), (2.92, 3), (2.15, 6), (1.05, 8.2), (.45, 9)], 6)
        R = lambda y: float(np.interp(y, prof[:, 1], prof[:, 0]))
        n = 16
        Y = np.linspace(-8.7, 8.7, 34)
        # quilted envelope: cloth swells between ribs and girders
        def env(a0, a1, y0, y1):
            def f(u, v):
                y = y0+(y1-y0)*v
                r = R(y)*(1+.030*math.sin(math.pi*u)**.8*(.45+.55*math.sin(math.pi*v)**.6))
                a = a0+(a1-a0)*u
                return r*math.cos(a), y, r*math.sin(a)
            return f
        H = np.array([-8.6, -6.6, -4.4, -2.2, 0, 2.2, 4.4, 6.6, 8.6])
        g_ = np.random.default_rng(7)
        for i in range(n):
            for j in range(8):
                c = ('#b89a6a', '#b0905f', '#bfa273')[int(g_.integers(3))]
                sheet(env((i+1)*TAU/n, i*TAU/n, H[j], H[j+1]), 4, 4, 'canvas'+c, 0)
        for i in range(n):
            a = i*TAU/n
            tube([(R(y)*1.004*math.cos(a), y, R(y)*1.004*math.sin(a)) for y in np.linspace(-8.6, 8.6, 20)], .032, 'walnut', 5, 0)
        for j, y in enumerate(H):
            torus(R(y)*1.006, .062 if j not in (0, 8) else .09, (0, y, 0), br, axis='y', seg=34, seg2=4)
            if 0 < j < 8:
                for i in range(n):
                    a = i*TAU/n
                    with within(frame((R(y)*1.02*math.cos(a), y, R(y)*1.02*math.sin(a)), (0, 1, 0), (math.cos(a), 0, math.sin(a)))):
                        lathe([(.095, 0), (.08, .035), (0, .05)], m='bronze', seg=6)
        # brass nose cone with a mooring ring, tail boss
        lathe([(1.05, 0), (1.0, .12), (.72, .42), (.35, .72), (.16, .85), (.16, 1.0), (0, 1.0)], (0, -8.45, 0), br, 40, (90, 0, 0), sm=2)
        torus(.17, .045, (0, -9.55, 0), 'iron', axis='x', seg=22, seg2=8)
        lathe([(.62, 0), (.55, .25), (.25, .55), (0, .62)], (0, 8.5, 0), br, 32, (-90, 0, 0))
        # tail fins: ribbed cloth in brass frames, with rudders
        for i in range(4):
            with at(0, 0, 0, (0, 45+90*i, 0)):
                P = [(4.7, R(4.7)*.98), (6.5, 3.95), (8.6, 4.05), (8.9, R(8.5)*.9)]
                extr(P, .06, m='canvas#8a3a2a', plane='yz', b=.01)
                tube([(0, *P[0]), (0, *P[1]), (0, *P[2]), (0, *P[3])], .065, br, 10, 0)
                for k in (.25, .5, .75):
                    a, c = np.array(P[0])+(np.array(P[3])-P[0])*k, np.array(P[1])+(np.array(P[2])-P[1])*k
                    beam((0, *a), (0, *c), .10, .05, 'walnut', (1, 0, 0))
                extr([(8.70, 1.5), (8.66, 3.95), (9.6, 3.6), (9.7, 1.9)], .05, m='canvas#a84a34', plane='yz', b=.01)
                for z in (1.9, 3.5):
                    cyl(.06, .22, (0, 8.70, z), br, seg=12)
    # hull gondola
    wf, top = hullboat(6.6, 2.0, 1.15, wd, deck=.55, sheer=.5, z=1.2, wall=.05, gunwale=br, n=26)
    q = lambda y: wf((y+3.3)/6.6)
    for s in sides():
        for z in (1.62, 1.95):
            tube([(s*q(y)*np.interp(z, [1.2, 1.6, 2.3], [.75, .93, 1.0])*1.01, y, z+.45*(y/3.3)**2) for y in np.linspace(-3.0, 3.2, 20)], .026, br, 6, 0)
        for y in np.linspace(-2.4, 2.8, 8):
            ball(.035, (s*q(y)*.985, y, 1.80+.45*(y/3.3)**2), br, seg=8, rows=5)
        # railing
        for y in np.linspace(-2.5, 3.0, 9):
            z = 2.36+.42*(y/3.3)**2
            lathe([(.022, 0), (.034, .05), (.018, .10), (.030, .20), (.018, .28), (.022, .34)], (s*q(y)*.97, y, z), br, 8)
        tube([(s*q(y)*.97, y, 2.70+.42*(y/3.3)**2) for y in np.linspace(-2.5, 3.0, 16)], .030, 'walnut', 9, 0)
        # suspension ropes with turnbuckles
        for y in (-2.3, -1.1, .1, 1.3, 2.5):
            a, c = np.array([s*q(y)*.98, y, 2.36+.42*(y/3.3)**2]), np.array([s*1.75, y*1.45, 7-math.sqrt(max(.1, R(y*1.45)**2-1.75**2))+.05])
            rod(a, c, .024, 'rope', seg=7)
            m_ = a+(c-a)*.2
            with within(frame(m_, np.cross(c-a, (0, 1, 0)), c-a)):
                cyl(.045, .16, m=br, seg=10)
    # figurehead, ram and anchor
    tube([(0, -3.15, 2.5), (0, -3.6, 2.75), (0, -4.3, 2.95)], [.10, .085, .045], 'walnut', 12, 4)
    lathe([(0, 0), (.11, 0), (.09, .1), (.04, .30), (0, .36)], (0, -4.22, 2.93), br, 20, (76, 0, 0))
    with at(.82, -2.2, 1.45, (0, 12, 0)):
        rod((0, 0, 0), (0, 0, .62), .032, 'blackiron')
        tube([(0, -.24, .14), (0, -.14, -.02), (0, 0, -.05), (0, .14, -.02), (0, .24, .14)], .032, 'blackiron', 9)
        rod((-.15, 0, .55), (.15, 0, .55), .022, 'blackiron')
        torus(.055, .014, (0, 0, .68), 'blackiron', axis='y', seg=16, seg2=6)
    # stern cabin with arched windows, copper roof and stovepipe
    with at(0, 1.75, 1.85):
        box(1.42, 1.85, 1.12, m='walnut', b=.03)
        for x in sides():
            for y in sides():
                box(.12, .12, 1.18, (x*.70, y*.91, -.02), wd, b=.02)
        for i in range(11):
            y0 = -.80+.16*i
            for s in sides():
                box(.022, .125, .30, (s*.712, y0, .02), wd, b=.006)
        carve(lambda: extr(np.vstack([[(-.92, 0), (.92, 0)], arc(.92, 12, 168, 18)*[1, .52]]), 2.3, (0, 0, 1.10), 'copper', 'xz', b=.02), lambda: box(4, 4, .02, (0, 0, 1.08), b=0))
        for y in np.linspace(-1.0, 1.0, 6):
            tube([(.935*math.cos(a), y, 1.10+.935*.52*math.sin(a)) for a in np.radians(np.linspace(8, 172, 14))], .022, 'bronze', 6, 0)
        for s in sides():
            for y in (-.45, .45):
                with at(s*.715, y, .62, (0, 0, s*90)):
                    P = np.vstack([[(-.17, -.24), (.17, -.24)], arc(.17, 0, 180, 9, 0, .06)])
                    extr(P, .03, m='glow#ffcf7a*.9', b=0)
                    tube([(x, -.015, z) for x, z in P], .024, br, 7, 0, True)
                    box(.016, .03, .46, (0, -.012, -.24), br, b=.003)
                    box(.33, .03, .016, (0, -.012, .02), br, b=.003)
        door(.52, .92, (0, -.925, .03), m=wd, frame='walnut', panels=2, t=.06)
        cyl(.075, .75, (.42, .55, 1.40), 'blackiron')
        lathe([(0, .10), (.14, 0), (.13, 0), (0, .07)], (.42, .55, 2.16), 'blackiron', 16)
        with at(0, -.98, 1.18):
            lathe([(0, 0), (.06, 0), (.075, .03), (.075, .14), (.05, .18), (0, .20)], (0, 0, -.16), 'glow#ffcf7a*1.1', 12)
            torus(.075, .012, (0, 0, -.13), br, seg=16, seg2=6)
    # boiler amidships feeding the engines
    with at(0, .28, 1.98):
        lathe([(0, -.44), (.20, -.42), (.27, -.34), (.27, .34), (.20, .42), (0, .44)], m='copper', seg=34, axis='x')
        for x in (-.26, 0, .26):
            torus(.274, .016, (x, 0, 0), br, axis='x', seg=34, seg2=7)
        cyl(.07, .03, (0, -.27, .04), br, axis='y', seg=22)
        cyl(.055, .035, (0, -.272, .04), 'gloss#f4eed8', axis='y', seg=22)
        for s in sides():
            box(.08, .5, .22, (s*.28, 0, -.36), 'blackiron', b=.015)
    for s in sides():
        tube([(s*.40, .28, 2.02), (s*.78, .40, 2.28), (s*1.10, .9, 2.42), (s*1.42, 1.35, 2.25)], .045, 'copper', 12, 5)
        with at(s*1.50, 1.75, 2.12):
            lathe([(0, -.52), (.16, -.50), (.26, -.40), (.29, -.15), (.29, .25), (.22, .42), (.10, .50), (0, .50)], m=br, seg=34, rot=(-90, 0, 0), sm=2)
            for y in (-.28, 0, .26):
                torus(.292, .018, (0, y, 0), 'bronze', axis='y', seg=28, seg2=5)
            for i in ring(6, .245, 0, 'y'):
                tube([(0, -.30, 0), (.10, -.20, 0), (.10, .12, 0), (.03, .20, 0)], .022, 'copper', 6, 3)
            beam((-s*.25, 0, .05), (-s*.72, 0, .08), .13, .13, 'blackiron')
            beam((-s*.20, .1, -.12), (-s*.70, .1, -.42), .06, .06, 'blackiron')
            with at(0, .72, 0, (0, 0, 180)):
                airscrew(.80, 4, (0, 0, 0), 'copper', br, 'propeller_l' if s > 0 else 'propeller_r', w=.13, spin=.14, tip=br)
    # helm
    with at(0, -.95, 1.92):
        lathe([(0, 0), (.13, 0), (.10, .06), (.06, .15), (.055, .55), (.08, .60), (0, .62)], m='walnut', seg=18)
        with node('helm', 0, -.09, .56):
            torus(.24, .022, axis='y', m=wd, seg=34, seg2=8)
            cyl(.055, .06, m=br, axis='y', seg=18)
            for i in ring(8, 0, 0, 'y'):
                lathe([(.012, .04), (.020, .14), (.012, .22), (.016, .27), (.020, .32), (0, .35)], m=wd, seg=9)
    for x, y in ((-.55, -1.5), (.45, -1.75)):
        box(.38, .34, .30, (x, y, 1.86), 'oak', (0, 0, x*30), b=.02)
    lathe([(0, 0), (.15, 0), (.19, .19), (.15, .38), (0, .38)], (-.50, -2.05, 1.88), 'oak', 20, sm=2)


@asset('vehicles', 'jet-fighter-grey', AIR+' space-dogfighting shoot-em-up', 'plane aircraft military')
def _():
    rich(1.0)
    g, g2, d, ln = 'paint#8b949c', 'paint#6d767f', 'gunmetal', 'plastic#4a5056'
    with at(0, 0, 1.6):
        b = Body([(.015, .015, -7.9, -.16), (.16, .15, -7.0, -.12), (.36, .34, -5.8, -.02), (.52, .50, -4.4, .06), (.66, .60, -3.2, .10), (.86, .60, -1.2, .08), (1.04, .56, 1.2, .04), (1.06, .52, 3.6, .02), (.98, .47, 5.3, .02)], g, sq=1.35, sm=6)
        b.patch(-7.86, -6.55, 0, 359.9, g2, .004, 10, 30)
        rod((0, -7.85, -.16), (0, -8.55, -.17), .016, 'steel', .008, 9)
        # canopy: gold glass, bow frame, seat and headrest inside
        def can(u, v):
            t, y = 2*v-1, -5.55+3.0*u
            k = math.sin(math.pi*min(1, u*.90+.055))**.75
            z0 = b.at(y, 62)[2]
            wd = .43*k**.8
            return wd*math.sin(t*1.45)/math.sin(1.45), y, z0-.06+(.60*k)*math.cos(t*1.45)**.85+.0
        sheet(can, 30, 16, 'gloss#b8821e', 0)
        for u in (.40,):
            tube([can(u, v) for v in np.linspace(0, 1, 16)], .028, g2, 8, 0)
        tube([can(u, 0) for u in np.linspace(.0, 1, 24)]+[can(u, 1) for u in np.linspace(1, 0, 24)], .026, g2, 7, 0, True)
        sculpt([cone((0, -2.85, .52), (0, .8, .50), .36, .16, '#8b949c')], .05, .06, 'paint', tol=.004)
        # panel lines
        for y in (-6.5, -5.75, -2.4, -.6, 1.3, 3.2):
            b.seam(y, .0055, ln)
        for a in (36, 144, -36, 216):
            b.line(-5.7, 5.2, a, .0045, ln, 24)
        for s in sides():
            q = lambda a: 90-s*(90-a)
            # intakes with splitter plates and dark ducts
            duct = lambda y, x0, x1, z0, z1, r, k=0.: [(s*((x0+x1)/2+x_), y-k*z_, (z0+z1)/2+z_) for x_, z_ in rrect(x1-x0, z1-z0, r, 6)]
            loft([duct(y, *q_) for y, *q_ in ((-3.30, .735, 1.165, -.605, .245, .13, .42), (-3.34, .715, 1.185, -.625, .265, .14, .42), (-3.24, .700, 1.195, -.640, .275, .15, .42), (-2.6, .66, 1.20, -.64, .25, .17, .2), (-1.6, .60, 1.19, -.61, .225, .19), (-.6, .55, 1.16, -.58, .20, .20), (1.6, .40, 1.02, -.50, .12, .20))], g, soft=40)
            loft([duct(y, *q_) for y, *q_ in ((-3.345, .740, 1.160, -.600, .240, .125, .42), (-3.2, .745, 1.155, -.595, .235, .12, .42))], 'black')
            extr([(-3.75, -.55), (-3.2, -.62), (-3.0, .28), (-3.45, .24)], .025, (s*.70, 0, 0), g2, 'yz', b=.006)
            # leading-edge extension, wing, flaps
            hull([(s*x, y, z) for x, y in ((.60, -4.6), (.80, -3.0), (1.25, -1.1), (.75, 1.0)) for z in (.10, .16)], g)
            w = Wing((-1.9, 3.7), (2.05, 3.35), 3.75, g, (0, 0, .06), s, -.05, x0=.75, t=.055, t2=.045, round_=.02)
            w.flap(.05, .52, .80, .0065, ln)
            w.flap(.56, .96, .78, .0065, ln)
            w.spar(.12, .005, ln, .08, .95)
            for u in (.28, .54, .78):
                w.rib(u, .0045, ln, .12, .80, 5)
            w.patch(.0+.05, .97, .0+.004, .05, g2, .004, 10, 2)
            w.disc(.62, .45, ((.34, 'paint#5d666f'), (.27, g), (.12, 'paint#5d666f')), .0045)
            # wingtip missile on a rail
            def missile(x, y, z, L=2.6, r=.065, c='paint#e2e4e2'):
                with at(x, y, z):
                    lathe([(0, -L/2), (r*.85, -L/2), (r, -L/2+.05), (r, L/2-r*5), (r*.8, L/2-r*2.4), (r*.45, L/2-r*.7), (0, L/2)], m=c, seg=18, rot=(90, 0, 0))
                    for yy, k, l in ((L/2-.42, .15, .26), (-L/2+.18, .20, .30)):
                        for i in range(4):
                            with at(0, -yy, 0, (0, 45+90*i, 0)):
                                extr([(-l*.5, r*.9), (l*.5, r*.9), (l*.5, r+k), (l*.18, r+k)], .010, m=g2, plane='yz', b=0)
                    for yy in (.30, .36):
                        torus(r*1.01, .008, (0, -L/2+yy+.55, 0), 'paint#d8a82a', axis='y', seg=18, seg2=5)
            tp = w.p(1., .45)
            box(.09, 2.0, .10, (tp[0]+s*.02, tp[1], tp[2]-.05), g2, b=.02)
            missile(tp[0]+s*.12, tp[1]-.15, tp[2]-.01)
            for u, L in ((.34, 2.9), (.66, 2.7)):
                q_ = w.p(u, .30)
                loft([[(q_[0]+x*k, y, z) for x, y in ((-.045, y0+.25), (0, y0), (.045, y0+.25), (.03, y1), (-.03, y1))] for z, y0, y1, k in ((.05, q_[1]-.35, q_[1]+1.3, 1), (-.26, q_[1]-.15, q_[1]+1.05, 1))], g2, soft=40)
                missile(q_[0], q_[1]+.35, -.36, L, .085 if u < .5 else .075, 'paint#c9cdca')
            # tail surfaces
            h = Wing((3.9, 6.15), (5.75, 6.75), 2.0, g, (0, 0, .0), s, -.06, x0=.95, t=.05, round_=.03)
            h.rib(.5, .0045, ln, .05, .95, 5)
            h.patch(.05, .96, .004, .05, g2, .004, 8, 2)
            v = Wing((2.7, 5.1), (4.75, 5.85), 2.25, g, (s*.82, 0, .28), 0, t=.055, round_=.03, cant=s*18)
            v.flap(.08, .80, .74, .006, ln)
            for low in (False, True):
                sheet(lambda a, c_: v.top(.80+.17*a, .03+.94*c_, .004, low), 4, 8, 'paint#a83228', 0)
            ball(.035, tuple(v.p(.98, .85)), 'glow#ff4030*1.2', seg=12)
            # engines: petals, flame holder, glow
            with at(s*.50, 5.25, .02):
                lathe([(.47, -.35), (.49, .10), (.47, .35), (.44, .40), (.44, .15), (.40, -.3)], m=d, seg=36, rot=(-90, 0, 0))
                for i in ring(16, 0, 0, 'y'):
                    loft([[(a*w_, y, z+h_) for a, h_ in ((-1, 0), (1, 0), (1, .022), (-1, .022))] for w_, y, z in ((.088, .36, .445), (.080, .72, .395), (.068, 1.02, .325))], 'darksteel', soft=30)
                torus(.452, .022, (0, .38, 0), 'steel', axis='y', seg=36, seg2=7)
                cyl(.36, .02, (0, .42, 0), 'glow#ff8a30*1.3', axis='y', seg=32)
                for q_ in (.12, .24):
                    torus(q_, .014, (0, .44, 0), 'darksteel', axis='y', seg=28, seg2=6)
                for i in ring(6, 0, 0, 'y'):
                    box(.018, .02, .25, (0, .445, .11), 'darksteel', b=0)
            # main gear
            tyre(.32, .20, (s*1.12, 1.75, -1.28), 'steel', name='wheel_l' if s > 0 else 'wheel_r')
            rod((s*1.0, 1.75, -1.26), (s*.95, 1.7, -.75), .055, 'chrome')
            rod((s*.95, 1.7, -.85), (s*.82, 1.6, -.35), .080, 'paint#e8eaea')
            rod((s*1.13, 1.75, -1.28), (s*.97, 1.75, -1.28), .045, 'steel')
            rod((s*.95, 1.65, -.9), (s*.75, .75, -.38), .040, 'paint#e8eaea')
            extr([(1.2, -.42), (2.3, -.42), (2.15, -.98), (1.4, -.98)], .025, (s*1.24, 0, 0), g, 'yz', rot=(0, -s*10, 0), b=.006)
            b.sign(s, -5.15, '204', .20, 'paint#4a525a', -8, .008, .008)
        box(.10, 1.1, .16, (0, 3.6, .50), g2, b=.03)
        tyre(.25, .16, (0, -4.55, -1.35), 'steel', name='nose_wheel')
        rod((0, -4.5, -1.1), (0, -4.45, -.80), .042, 'chrome')
        rod((0, -4.45, -.88), (0, -4.35, -.35), .062, 'paint#e8eaea')
        for s in sides():
            beam((s*.105, -4.55, -1.35), (s*.105, -4.52, -1.10), .022, .05, 'steel', (0, 1, 0))
            extr([(-4.9, -.42), (-3.9, -.42), (-4.0, -.80), (-4.75, -.80)], .02, (s*.20, 0, 0), g, 'yz', b=.005)
        box(.24, .07, .05, (0, -4.52, -1.12), 'steel', b=.01)
        ball(.055, (0, -4.62, -.72), 'glow#fff4d8*1.2', s=(1, .6, 1), seg=16)
        # gun port and refuelling door
        b.patch(-4.95, -4.4, 150, 162, 'black', .006, 5, 3)


@asset('vehicles', 'hang-glider-orange', AIR+' skate-and-extreme-sports', 'aircraft sport wing')
def _():
    with at(0, 0, 1.9):
        def f(sg, off=0.):
            def g(u, v):
                bil = (.20*max(0, math.sin(math.pi*v))**.8)*(1-u*.72)*(1+.10*math.cos(u*TAU*4.0))
                return sg*u*4.5, -1.4+u*1.95+v*(2.25-1.88*u), .55-.24*u+bil+.06*u*u+off
            return g
        band = ((0, .14, '#e8e4d8'), (.14, .42, '#e87a24'), (.42, .60, '#e8e4d8'), (.60, .80, '#d8402a'), (.80, 1., '#2f3f6a'))
        for s in sides():
            for a, c, col in band:
                # cloth in panels, each side of the sail its own layer
                sheet(lambda u, v: f(s)(a+(c-a)*u, v), 6, 10, 'canvas'+col, .012)
            for k in (.14, .42, .60, .80):
                tube([f(s, .012)(k, v) for v in np.linspace(0, 1, 12)], .007, 'cloth#2a2a30', 5, 0)
            tube([f(s)(u, 0) for u in np.linspace(0, 1, 18)], [.036, .032, .026], 'steel', 14, 0)
            sheet(lambda u, v: np.add(f(s)(u, .10*v), (0, -.02, .020*(1-v)+.012)), 18, 3, 'canvas#2f3f6a', .006)
            for k in np.linspace(.08, .94, 9):
                tube([f(s, .010)(k, v) for v in np.linspace(.02, 1.03, 10)], .008, 'plastic#d8dad8', 6, 0)
                e = f(s)(k, 1.02)
                ball(.016, e, 'black', seg=8, rows=5)
            # crossbar, control frame, side wires
            tube([(0, -.22, .46), (s*1.3, -.08, .42), f(s, -.02)(.56, .06)], .026, 'steel', 12, 2)
            tube([(s*.02, -.20, .42), (s*.38, -.26, -.38), (s*.78, -.34, -1.17)], .024, 'steel', 12, 2, flat=.6)
            for t in ((.56, .05), ):
                rod((s*.78, -.34, -1.18), f(s, -.02)(*t), .0045, 'steel', seg=5)
                rod((0, -.2, 1.22), f(s, .02)(*t), .0035, 'steel', seg=5)
            for y, z in ((-1.42, .54), (1.0, .50)):
                rod((s*.78, -.34, -1.18), (0, y, z), .0045, 'steel', seg=5)
            for k in (.3, .5, .7):
                rod((0, -.2, 1.22), f(s, .012)(k, 1.), .003, 'steel', seg=4)
            for z in (-.55, -.95):
                t = (z-.42)/(-1.59)
                torus(.027, .010, (s*(.02+.76*t), -.2-.14*t, z), 'rubber', seg=14, seg2=6)
            tyre(.075, .04, (s*.82, -.34, -1.19), 'black', holes=0)
        tube([(0, -1.50, .55), (0, -.2, .56), (0, 1.12, .50)], .034, 'steel', 14, 3)
        ball(.045, (0, -1.50, .55), 'black', seg=18)
        rod((0, -.2, .55), (0, -.2, 1.22), .020, 'steel')
        ball(.026, (0, -.2, 1.22), 'black', seg=14)
        for y in (-1.45, 1.0):
            rod((0, -.2, 1.22), (0, y, .57), .0035, 'steel', seg=5)
        tube([(-.80, -.34, -1.18), (-.4, -.36, -1.18), (.4, -.36, -1.18), (.80, -.34, -1.18)], .022, 'rubber', 12, 2)
        # cocoon harness: quilted pod with straps, zip and carabiner
        q = lambda P: .010*np.sin(P[..., 1]*26)*np.clip(1-np.abs(P[..., 0])/.3, 0, 1)
        sculpt([cone((0, -.45, -.86), (0, .30, -.90), .20, .19, '#2f3f6a'), cone((0, .30, -.90), (0, 1.12, -.86), .19, .10, '#2f3f6a'), paint(slab((0, .3, -1.02), (.3, 1.2, .045), .01, '#e87a24', .02))], .05, .026, 'cloth', [ell((0, -.45, -.70), (.15, .30, .10), k=.03)], q, tol=.002)
        for s in sides():
            for y in (-.42, .15, .75):
                tube([(0, .02, .40), (s*.03, y*.45, -.15), (s*.165, y, -.80)], .011, 'cloth#e8e4d8', 7, 4, flat=.4)
        tube([(.10, -.5, -.72), (.12, .2, -.73), (.07, 1.05, -.77)], .007, 'steel', 6, 4)
        torus(.036, .009, (0, .02, .44), 'steel', axis='x', seg=22, seg2=7)
        box(.16, .20, .14, (.0, .62, -.66), 'cloth#e87a24', b=.04)


@asset('vehicles', 'cargo-plane-propeller', AIR+' battle-royale military-fps', 'transport aircraft military')
def _():
    g, g2, gl, ln = 'paint#7a8468', 'paint#5f6950', 'gloss#1c2a34', 'plastic#4c5342'
    save(1.4)
    rich(2.5)
    with at(0, 0, 2.7):
        b = Body([(.10, .10, -10.3, -.78), (.80, .72, -9.85, -.68), (1.45, 1.36, -8.95, -.32), (1.88, 1.86, -7.6, -.04), (2.02, 2.04, -6, 0), (2.02, 2.06, 3.2, 0), (1.72, 1.66, 6.2, .42), (1.05, 1.0, 9.6, 1.12), (.35, .46, 12.4, 1.74)], g, n=44, sq=1.3, sm=7)
        # camouflage patches that follow the skin
        for i, (y0, y1, a0, a1) in enumerate(((-7.6, -4.4, 40, 115), (-2.8, .6, 75, 170), (2.4, 5.6, 25, 105), (5.8, 8.6, 95, 165), (-5.2, -2.6, 150, 205), (.8, 3.4, -25, 35))):
            def f(u, v, i=i, y0=y0, y1=y1, a0=a0, a1=a1):
                t, r = u*TAU, v
                k = 1+.18*math.sin(3*t+i)+.10*math.sin(5*t+2*i)
                return b.at((y0+y1)/2+(y1-y0)/2*r*k*math.cos(t), (a0+a1)/2+(a1-a0)/2*r*k*math.sin(t), .012)
            sheet(f, 26, 4, g2, 0)
        for y in (-8.4, -5.4, -2.2, 1.0, 4.2, 7.4):
            b.seam(y, .011, ln)
        for s in sides():
            q = lambda a: 90-s*(90-a)
            # cockpit glazing in panes
            for a0, a1, y0, y1 in ((58, 88, -9.10, -8.32), (30, 55, -8.98, -8.12), (8, 27, -8.80, -7.95), (-14, 4, -8.95, -8.45)):
                b.patch(y0, y1, q(a0), q(a1), gl, .014, 5, 5)
            for k in range(8):
                with within(b.frame(-5.4+k*1.15, q(18), 0)):
                    cyl(.20, .035, m='steel', seg=12)
                    cyl(.155, .045, m=gl, seg=12)
            for y, l in ((-6.7, .45), (3.6, .5)):
                tube([b.at(y+x*l, q(-4+t*34), .004) for x, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))], .016, 'black', 4, 0, True)
            with within(b.frame(5.4, q(8), .02)):
                cyl(.46, .02, m='paint#c9c4b0', seg=36)
                extr(star(5, .40, .16), .03, m='paint#3a4a6a', plane='xy', b=0)
            b.sign(s, -7.0, 'C4 117', .36, 'paint#c9c4b0', -22, .014, .012)
        # wing box, wings, flaps, engines
        sculpt([slab((0, -.2, 2.0), (1.35, 2.3, .34), .3, '#7a8468')], .1, .12, 'paint', tol=.008)
        n = 0
        for s in sides():
            w = Wing((-2.3, 1.9), (-1.25, .95), 14.2, g, (0, 0, 2.05), s, .35, x0=.4, t=.15, t2=.12, round_=.05, ns=9)
            w.flap(.08, .58, .72, .012, ln)
            w.flap(.62, .95, .74, .012, ln)
            for u in (.12, .30, .46, .62, .80):
                w.rib(u, .008, ln, .06, .72, 5, (False,))
            for u0, u1, v0, v1 in ((.18, .32, .08, .62), (.55, .74, .25, .95)):
                w.patch(u0, u1, v0, v1, g2, .010, 6, 6)
            w.patch(.03, .96, .003, .05, 'rubber', .008, 14, 2)
            w.disc(.86, .45, ((.62, 'paint#c9c4b0'), (.50, 'paint#3a4a6a'), (.20, 'paint#c9c4b0')), .012)
            ball(.10, tuple(w.p(.985, .4)), 'glow'+('#4cff7a' if s > 0 else '#ff4030'), seg=12)
            for u in (.295, .575):
                q_ = w.p(u, .10)
                x, z = q_[0], q_[2]-.12
                sculpt([cone((x, -4.0, z), (x, -2.2, z-.02), .48, .60, '#7a8468'), cone((x, -2.2, z-.02), (x, .9, z+.10), .60, .16, '#7a8468'), ell((x, -3.1, z-.46), (.34, 1.05, .30), '#7a8468')], .25, .085, 'paint', tol=.006)
                torus(.42, .045, (x, -4.42, z), 'steel', axis='y', seg=26, seg2=6)
                cyl(.40, .05, (x, -4.40, z), 'black', axis='y', seg=30)
                sculpt([ell((x, -4.02, z-.50), (.24, .10, .17))], .02, .05, 'black', tol=.004)
                for k in sides():
                    tube([(x+k*.45, -2.4, z+.18), (x+k*.58, -1.9, z+.22), (x+k*.60, -1.35, z+.30)], .11, 'rust', 10, 3)
                torus(.60, .010, (x, -2.6, z-.02), ln, axis='y', seg=36, seg2=5)
                n += 1
                airscrew(1.95, 4, (x, -4.62, z), 'plastic#1f2124', 'steel', f'propeller_{n}', w=.062, spin=.17, tip='paint#e0b82a')
            # sponson with paired main wheels
            sculpt([ell((s*2.05, .10, -1.72), (.62, 2.75, .62), '#7a8468')], .1, .12, 'paint', [slab((s*2.15, .15, -2.35), (.32, 1.60, .34), .05, k=.05)], tol=.008)
            for y in (-.75, .95):
                tyre(.62, .42, (s*2.15, y+.05, -2.08), g2, holes=6)
                rod((s*2.15, y+.05, -2.08), (s*2.10, y+.05, -1.35), .09, 'chrome')
            h = Wing((9.5, 12.3), (10.8, 12.2), 5.2, g, (0, 0, 2.05), s, .10, x0=.1, t=.11, round_=.08)
            h.flap(.06, .94, .66, .010, ln)
        v = Wing((7.9, 12.1), (10.7, 12.9), 4.9, g, (0, 0, 1.75), 0, t=.115, round_=.08)
        v.flap(.06, .92, .70, .010, ln)
        hull([(x*.06, y, z) for x in sides() for y, z in ((4.9, 2.0), (8.3, 1.7), (8.6, 2.7))], g)
        for low in (False, True):
            sheet(lambda a, c: v.top(.62+.10*a, .10+.55*c, .012, low), 4, 5, 'paint#c9c4b0', 0)
            sheet(lambda a, c: v.top(.645+.05*a, .10+.55*c, .022, low), 4, 5, 'paint#a83228', 0)
        # loading ramp seams under the tail
        for y in (4.4, 6.6, 8.2):
            b.seam(y, .014, 'black', 205, 335, 18)
        for a in (212, 328):
            b.line(4.4, 8.2, a, .014, 'black')
        for y in np.linspace(4.7, 7.9, 8):
            b.seam(y, .010, ln, 222, 318, 10)
        # nose gear, radome line, aerials
        for q_ in sides():
            tyre(.45, .28, (q_*.26, -7.7, -2.24), g2)
        rod((-.26, -7.7, -2.24), (.26, -7.7, -2.24), .06, 'steel')
        rod((0, -7.7, -2.2), (0, -7.6, -1.5), .09, 'chrome')
        tube([(0, -7.55, -1.75), (0, -7.25, -1.95), (0, -7.65, -2.15)], .04, 'steel', 8, 0)
        for q_ in sides():
            box(.04, 1.4, .55, (q_*.52, -7.6, -2.18), g, (0, q_*10, 0), b=.012)
            ball(.12, (q_*.30, -9.62, -1.12), 'glow#fff4d8*1.1', s=(1, .5, 1), seg=16)
        b.seam(-9.55, .012, 'black')
        b.patch(-10.28, -9.58, 0, 359.9, 'plastic#2c3028', .030, 12, 44)
        rod((0, -5.6, 2.02), (0, 10.6, 5.9), .010, 'steel', seg=5)
        for y in (-5.6, -1.9):
            hull([(x*.03, y+a, 2.0+k) for x in sides() for a, k in ((-.3, 0), (.3, 0), (.1, .42), (.3, .42))], g2)


# ---- boats
SEA = 'fishing naval-combat open-world-adventure'


@asset('vehicles', 'rowing-boat', SEA+' survival-crafting', 'boat dinghy oars')
def _():
    a, b = 'wood#8a5a34', 'wood#a8743f'
    h = Hull(3.2, 1.28, .46, bow=.45, stern=.72, sheer=.20, aft=.10, rake=.16, rise=.45, lift=.12)
    h.strakes(a, 7, .013, 26, tones=('wood#8a5a34', 'wood#946238', 'wood#835430'))
    h.skin(b, [(t, -.018) for t in np.linspace(0, 1, 9)], 22, True)
    h.transom(a, .004)
    h.transom(b, -.030, inside=True, wall=.01)
    q = [h.p(1, 1, t, 0) for t in np.linspace(0, .5, 5)]
    tube([h.p(1, 1, .0)-[0, .015, 0], [0, h.p(1, 1, 0)[1]-.015, h.top(1)+.07], h.p(-1, 1, 0)-[0, .015, 0]], .026, 'walnut', 9, 4)
    h.rail(.026, 'walnut', flat=1.5)
    h.rail(.012, 'walnut', t=.17, o=.012)
    h.spine(.022, 'walnut', o=.012)
    h.ribs(9, .012, 'walnut', .018, .16, .94)
    # clench nails along the laps
    for s in sides():
        for t in (2/7, 4/7):
            for q_ in np.linspace(.14, .96, 15):
                p = h.p(s, q_, t-.035, .012)
                ball(.0055, p, 'copper', seg=6, rows=4)
    # bottom boards, thwarts with knees, stern sheet
    h.deck(lambda q: h.bot(q)+.075, 'pine', 6, .20, .93, .05, 12, gap=.07)
    for y, w_ in ((-.72, .22), (.10, .24), (.86, .24)):
        q_ = h.q(y)
        w = h.half(q_, .355, -.03)
        box(2*w, w_, .032, (0, y, .335), 'pine', b=.008)
        for s in sides():
            extr([(0, 0), (-.13, 0), (-.05, .05), (0, .15)], .024, (s*(w-.005), y, .366), 'walnut', 'xz', rot=(0, 0, 0 if s > 0 else 180), b=.005)
        rod((0, y, h.bot(q_)+.09), (0, y, .34), .018, 'walnut')
    # rowlocks and oars
    for s in sides():
        p = h.p(s, h.q(-.22), 0)
        box(.05, .20, .022, tuple(p+[0, 0, .012]), 'walnut', b=.005)
        cyl(.012, .05, tuple(p+[0, 0, .03]), 'brass')
        tube([p+[0, .032*math.cos(t), .115+.036*math.sin(t)] for t in np.radians(np.linspace(-215, 35, 12))], .0075, 'brass', 8, 0)
        with node('oar_l' if s > 0 else 'oar_r', *(p+[0, 0, .112]), (0, s*12, s*-14)):
            with at(rot=(0, 0, 0 if s > 0 else 180)):
                tube([(-.72, 0, 0), (-.70, 0, 0), (-.56, 0, 0), (-.54, 0, 0), (-.2, 0, 0), (1.1, 0, 0), (1.22, 0, 0)], [.012, .017, .017, .024, .025, .019, .018], 'pine', 14, 0)
                tube([(-.09, 0, 0), (.09, 0, 0)], .028, 'leather#5a3420', 14, 0)
                torus(.032, .007, (-.09, 0, 0), 'leather#5a3420', axis='x', seg=18, seg2=6)
                loft([[(x, yy*w, -.012*(1-yy*yy)*k+dz) for yy, dz in ((-1, 0), (-.5, .008), (0, .016), (.5, .008), (1, 0), (.5, -.006), (0, -.010), (-.5, -.006))] for x, w, k in ((1.18, .020, 0), (1.30, .045, .6), (1.48, .078, 1), (1.72, .082, 1), (1.78, .074, .8))], 'pine', soft=60, sm=2)
                loft([[(x, yy*w, dz) for yy, dz in ((-1, .001), (0, .013), (1, .001), (0, -.010))] for x, w in ((1.765, .085), (1.80, .070))], 'paint#c8402a', soft=50)
    # mooring gear and bailer
    torus(.03, .006, tuple(h.p(1, 0, .22)*[0, 1, 1]-[0, .035, 0]), 'iron', axis='y', seg=18, seg2=6)
    for i in range(4):
        torus(.105-.012*(i % 2), .012, (.02, -1.03, .335+.018*i), 'rope', seg=26, seg2=6)
    box(.34, .30, .03, (0, -1.06, .295), 'pine', b=.006)
    tube([(.1, -1.02, .37), (.05, -1.25, .52), (0, -1.55, .60), (0, -1.75, .50)], .012, 'rope', 7, 4)
    with at(.18, .48, .125):
        lathe([(0, 0), (.075, 0), (.095, .15), (.099, .15), (.099, .157), (.088, .157), (.070, .01), (0, .01)], m='steel', seg=26)
        tube([(-.095, 0, .14), (-.07, .03, .20), (0, .06, .215), (.07, .03, .20), (.095, 0, .14)], .0035, 'steel', 6, 3)


@asset('vehicles', 'sailboat-day', SEA, 'boat yacht sail')
def _():
    w, d, bl = 'gloss#f2f3f2', 'gloss#e2e0d6', 'gloss#24507a'
    h = Hull(6, 2.05, .82, bow=.55, stern=.74, sheer=.24, aft=.04, rake=.45, rise=.62, lift=.45, keel=.72, fine=.7)
    h.skin(w, [(t, 0) for t in np.linspace(0, .50, 7)], 30)
    h.skin(bl, [(t, 0) for t in np.linspace(.50, .58, 2)], 30)
    h.skin('paint#a83a2c', [(t, 0) for t in np.linspace(.58, 1, 6)], 30)
    h.skin(bl, [(.07, .004), (.10, .004)], 30)
    h.skin(d, [(t, -.05) for t in np.linspace(0, .75, 6)], 24, True)
    h.transom(w, .002)
    h.rail(.026, 'mahogany', flat=1.4)
    # teak deck, cockpit well, cabin
    h.deck(lambda q: h.top(q)-.035, 'pine', 14, .02, .56, .03, 18, gap=.03)
    for s in sides():
        n = 12
        V = np.array([(s*x, y, h.top(h.q(y))-.03) for y in np.linspace(.30, 2.94, n) for x in (.50, max(.51, h.wf(h.q(y))-.03))])
        F = [f for i in range(n-1) for f in ((2*i, 2*i+1, 2*i+3), (2*i, 2*i+3, 2*i+2))]
        emit(V, F if s > 0 else np.array(F)[:, ::-1], 'pine', grain='y')
        box(.03, 2.6, .30, (s*.515, 1.62, .55), 'mahogany', b=.008)
        box(.30, 2.3, .05, (s*.36, 1.65, .60), 'cloth#2f5f8a', b=.018)
    box(1.0, 2.6, .03, (0, 1.65, .38), 'pine')
    sculpt([slab((0, -.55, .86), (.62, 1.02, .24), .16, '#f2f3f2'), slab((0, -1.35, .80), (.44, .55, .15), .13, '#f2f3f2')], .12, .042, 'gloss', tol=.002)
    for s in sides():
        for y in (-1.05, -.62, -.19):
            with at(s*.621, y, .97, (0, 0, s*90)):
                extr(rrect(.30, .12, .05, 5), .014, m='gloss#1c2a34', b=0)
                tube([(x, -.007, z) for x, z in rrect(.30, .12, .05, 5)], .009, 'chrome', 6, 0, True)
        tube([(s*.42, -1.5, .99), (s*.52, -1.2, 1.125), (s*.52, .2, 1.13), (s*.50, .42, 1.09)], .014, 'mahogany', 8, 3)
    box(.62, .06, .42, (0, .46, .66), 'mahogany', b=.01)
    extr(rrect(.50, .55, .06, 4), .05, (0, -.02, 1.10), 'mahogany', 'xy', b=.010)
    extr(rrect(.42, .42, .08, 5), .035, (0, -1.25, .955), 'gloss#1c2a34', 'xy', b=.008)
    # mast, boom, standing rigging
    M = np.array([0, -.72, 1.08])
    tube([M, M+[0, 0, 4], M+[0, .02, 7.0]], [.055, .050, .032], 'steel', 14, 0, flat=1.35)
    box(.16, .20, .05, tuple(M-[0, 0, .01]), 'steel', b=.01)
    for s in sides():
        z = M+[0, .01, 4.1]
        tube([z, z+[s*.62, .10, .05]], [.022, .012], 'steel', 8, 0, flat=.5)
        foot = h.p(s, h.q(-.55), 0)-[s*.05, 0, 0]
        for a, c in ((foot, z+[s*.62, .10, .05]), (z+[s*.62, .10, .05], M+[0, .02, 6.9]), (foot+[0, .22, 0], M+[0, .01, 4.0])):
            rod(a, c, .0055, 'steel', seg=5)
        rod(foot, foot+(z+[s*.62, .1, .05]-foot)*.045, .012, 'steel', seg=8)
        lathe([(0, 0), (.055, 0), (.06, .02), (.045, .05), (.045, .09), (.055, .10), (0, .11)], (s*.62, .75, h.top(.6)-.02), 'chrome', 20)
    bow, aft = h.p(1, 0, 0)*[0, 1, 1], np.array([0, 2.92, h.top(1)])
    rod(bow+[0, .06, .02], M+[0, 0, 6.6], .0055, 'steel', seg=5)
    rod(aft, M+[0, .03, 7.0], .0055, 'steel', seg=5)
    with node('boom', *(M+[0, .06, .62])):
        tube([(0, 0, 0), (0, 2.75, .04)], .042, 'steel', 12, 0, flat=.75)
        tube([(.0, 1.7, -.03), (0, 1.75, -.55), (0, 1.72, -1.0)], .008, 'rope', 6, 0)
        tube([(.03, 1.75, -.03), (.03, 1.85, -.55), (.02, 1.78, -1.0)], .008, 'rope', 6, 0)
        box(.05, .07, .10, (0, 1.75, -1.02), 'black', c=True, b=.012)
    main = lambda u, v: (.30*math.sin(math.pi*u**.8)*(1-v)**.6*(.45+.55*math.sin(math.pi*min(1, v+.22))), -.64+2.72*u*(1-v)**.88, 1.80+5.95*v+.12*u*(1-v))
    sailcloth(main, 'canvas#f4f1e8', 12, 16, 9, .009, 'rope#e8e0d0', .007, False, 0, 'canvas#c9c2b0')
    for v, a in ((.22, .55), (.44, .5), (.66, .42), (.84, .3)):
        for off in (.009, -.009):
            tube([on(main, u, v, off) for u in np.linspace(a, .985, 5)], .010, 'canvas#dcd6c6', 4, 0, flat=.5)
    jib = lambda u, v: (.34*math.sin(math.pi*u)*(1-v)*.9+.02, bow[1]+.12+(M[1]-bow[1]-.16)*v*.92+(1.95*u)*(1-v), bow[2]+.16+5.75*v+.10*u*(1-v))
    sailcloth(jib, 'canvas#d8402f', 10, 14, 7, .009, 'rope#e8e0d0', .007, False, 0, 'canvas#a83024')
    for s, off in ((1, .010), (-1, -.010)):
        for (u0, v0, w_, h_) in ((.42, .62, .15, .020), (.42, .55, .15, .020)):
            printed(main, [(u0+a*w_, v0+b_*h_+a*.012*s*0) for a, b_ in ((-1, -1), (1, -1), (1, 1), (-1, 1))], 'canvas#24507a', off)
    # pulpit, stanchions, rudder, tiller, keel, fenders
    for s in sides():
        tube([bow+[s*.02, .02, .52], h.p(s, .06, 0)+[-s*.02, 0, .50], h.p(s, .16, 0)+[-s*.05, 0, .50], h.p(s, .17, 0)+[-s*.05, 0, 0]], .014, 'chrome', 8, 4)
        tube([(s*.25, 2.93, 1.34), h.p(s, .985, 0)+[-s*.05, 0, .50], h.p(s, .88, 0)+[-s*.05, 0, .50], h.p(s, .87, 0)+[-s*.05, 0, 0]], .014, 'chrome', 8, 4)
        rod((s*.25, 2.93, 1.34), (s*.25, 2.93, .86), .012, 'chrome')
        P = [h.p(s, q, 0)+[-s*.05, 0, 0] for q in (.17, .34, .52, .70, .87)]
        for p in P[1:-1]:
            rod(p, p+[0, 0, .50], .011, 'chrome')
        for z in (.26, .49):
            tube([p+[0, 0, z] for p in P], .0045, 'steel', 5, 0)
        for q in (.42, .64):
            p = h.p(s, q, .16, .09)
            lathe([(0, -.24), (.05, -.21), (.075, -.12), (.075, .12), (.05, .21), (.02, .24), (0, .25)], tuple(p-[0, 0, .05]), 'gloss#f0f0ec' if q < .5 else 'gloss#24507a', 16)
            rod(p+[0, 0, .18], h.p(s, q, 0)+[-s*.05, 0, .26], .007, 'rope', seg=5)
    rod(bow+[0, .02, .50], bow+[0, .06, .02], .012, 'chrome')
    loft([[(x*t, 2.98+c_*k+dy, z) for x, k in foil_(.16)] for z, c_, t, dy in ((.80, .30, .30, .0), (.20, .34, .34, .0), (-.55, .26, .26, .06))], 'mahogany', soft=50)
    tube([(0, 3.02, .80), (0, 2.95, .98), (0, 2.5, 1.02), (0, 2.0, 1.04)], [.030, .028, .022, .026], 'mahogany', 10)
    loft([[(x*t*1.0, -.35+c_*k+dy, z) for x, k in foil_(.12)] for z, c_, t, dy in ((.22, 1.25, 1.25, 0), (-.72, .85, .85, .30))], 'paint#a83a2c', soft=50)
    sculpt([ell((0, .38, -.74), (.13, .62, .11))], .02, .045, 'paint#8a8f94', tol=.002)
    # burgee and stern ensign
    flutter = lambda u, v: (.05*math.sin(u*7+v), 3.0+.55*u, 1.55+.34*v-.04*u)
    rod((0, 2.95, .84), (0, 3.02, 1.95), .010, 'mahogany')
    sheet(flutter, 12, 4, 'cloth#24507a', .006)
    printed(flutter, [(.30+.10*math.cos(t), .5+.17*math.sin(t)) for t in np.arange(12)*TAU/12], 'cloth#f0ede2', .008)
    printed(flutter, [(.30+.10*math.cos(t), .5+.17*math.sin(t)) for t in np.arange(12)*TAU/12], 'cloth#f0ede2', -.008)


@asset('vehicles', 'pirate-galleon', SEA+' 3d-action-adventure', 'ship sailing pirates')
def _():
    a, dk, tr, rp = 'wood#6b4226', 'walnut', 'paint#c8a04a', 'rope'
    save(1.5)
    rich(1.0)
    h = Hull(20, 5.6, 3.7, bow=.40, stern=.72, sheer=1.5, aft=1.0, rake=1.0, rise=.30, lift=.35, keel=.55)
    h.strakes(a, 8, .035, 20, 0, .62, ('wood#6b4226', 'wood#734829', 'wood#643d22'))
    h.skin('wood#4a2e1c', [(t, .0) for t in np.linspace(.62, 1, 5)], 26)
    h.skin('wood#7a5230', [(t, -.14) for t in np.linspace(0, .5, 4)], 22, True)
    h.transom(a, 0)
    h.spine(.13, dk, o=.05)
    for t, r in ((0, .11), (.115, .085), (.30, .085)):
        h.rail(r, tr if t else dk, 20, t, .05, n=6)
    zd = lambda q: h.top(q)-.75
    h.deck(zd, 'oak', 13, .05, .74, .16, 14, tones=('oak', 'wood#9a7448'), gap=.035)
    # raised stern: three storeys of narrowing cabin, following the hull
    def storey(y0, y1, z0, z1, k0, k1, m, over=.0):
        n = 7
        for s in sides():
            Y = np.linspace(y0, y1, n)
            W = [h.wf(h.q(min(y, 10))) for y in Y]
            V = [(s*w*k, y, z+.55*((y-6)/4)**2*(y > 6)) for y, w in zip(Y, W) for z, k in ((z0, k0), (z1, k1))]
            F = [f for i in range(n-1) for f in ((2*i, 2*i+2, 2*i+3), (2*i, 2*i+3, 2*i+1))]
            emit(np.array(V), F if s > 0 else np.array(F)[:, ::-1], m, grain='y')
            tube([(s*w*k1*1.01, y, z1+.55*((y-6)/4)**2*(y > 6)) for y, w in zip(Y, W)], .09, tr, 7, 0)
        w0, w1 = h.wf(h.q(min(y0, 10)))*1., h.wf(1.)*1.
        for y, w, f in ((y0, w0, -1), (y1, w1, 1)):
            e = .55*((y-6)/4)**2*(y > 6)
            V = np.array([(-w*k0, y, z0+e), (w*k0, y, z0+e), (w*k1, y, z1+e), (-w*k1, y, z1+e)])
            emit(V, [(0, 1, 2), (0, 2, 3)] if f < 0 else [(0, 2, 1), (0, 3, 2)], m, grain='x')
        Y = np.linspace(y0-.12, y1, 6)
        emit(np.array([(c*h.wf(h.q(min(y, 10)))*k1*.99, y, z1-.03+.55*((y-6)/4)**2*(y > 6)) for y in Y for c in (-1, 1)]), [f for i in range(5) for f in ((2*i, 2*i+1, 2*i+3), (2*i, 2*i+3, 2*i+2))], 'oak', grain='y')
    storey(4.9, 10.02, 2.9, 5.6, .98, .90, 'wood#7a4a2a')
    storey(7.4, 10.01, 5.5, 6.75, .86, .78, 'wood#7a4a2a')
    # stern gallery: arched lit windows between gilded pilasters
    for z, w, hh, n in ((2.95, .52, .95, 5), (4.55, .46, .82, 5), (6.35, .40, .62, 4)):
        for i in range(n):
            x = (i-(n-1)/2)*(w+.18)
            y = 10.03+(.55*(1.)**2)*0
            with at(x, y, z, (0, 0, 180)):
                P = np.vstack([[(-w/2, 0), (w/2, 0)], arc(w/2, 0, 180, 8, 0, hh-w/2)])
                extr(P, .05, m='glow#ffcf7a*.9', b=0)
                tube([(x_, -.03, z_) for x_, z_ in P], .040, tr, 6, 0, True)
                box(.030, .05, hh-.04, (0, -.015, 0), tr, b=0)
                box(w, .05, .030, (0, -.015, hh*.45), tr, b=0)
        for i in range(n+1):
            x = (i-n/2)*(w+.18)
            lathe([(.07, 0), (.10, .05), (.05, .12), (.065, hh*.5), (.05, hh*.9), (.10, hh), (.11, hh+.08), (0, hh+.08)], (x, 10.06, z-.06), tr, 7)
        box((n*(w+.18))+.25, .28, .10, (0, 10.08, z-.17), tr, b=.03)
    for s in sides():
        with at(s*1.55, 9.75, 7.3):
            rod((0, 0, 0), (0, .18, .35), .035, 'blackiron')
            lathe([(0, 0), (.14, .04), (.20, .32), (.17, .50), (.05, .62), (0, .72)], (0, .18, .35), 'glow#ffcf7a*1.1', 8)
            for i in ring(6, .185, 30):
                rod((-.05, 0, .39), (.012, 0, .67), .016, 'gold', seg=5)
            lathe([(.22, 0), (.10, .12), (.03, .22), (0, .26)], (0, .18, .83), 'gold', 10)
    # broadside: ports with raised lids and gun muzzles
    for s in sides():
        for i in range(7):
            y = -4.9+i*1.5
            q = h.q(y)
            p = h.p(s, q, .21, .05)
            with at(p[0], y, p[2]):
                box(.09, .66, .62, (0, 0, 0), 'black', c=True, b=0)
                for f in range(4):
                    with at(rot=(f*90, 0, 0)):
                        box(.12, .74, .07, (s*.012, 0, .32), tr, b=.01)
                box(.07, .66, .60, (s*.30, 0, .52), 'paint#9a2c22', (0, -s*62, 0), c=True, b=.015)
            cannon(1.35, (p[0]-s*.10, y, p[2]-.02), (0, 0, s*90), carriage=None, seg=10)
        for y in np.linspace(5.6, 9.2, 5):
            q = h.q(y)
            lathe([(.05, 0), (.075, .10), (.04, .22), (.06, .42), (.045, .6), (0, .62)], (s*h.wf(q)*.89, y, 5.6+.55*((y-6)/4)**2*(y > 6)), 'gold', 8)
        tube([(s*h.wf(h.q(y))*.89, y, 6.2+.55*((y-6)/4)**2*(y > 6)) for y in np.linspace(5.1, 9.6, 7)], .06, dk, 7, 0)
    # deck furniture
    for y, w_ in ((-2.4, 1.6), (2.4, 1.8)):
        z = zd(h.q(y))
        box(w_, 1.5, .22, (0, y, z), dk, b=.03)
        for k in range(6):
            box(w_-.24, .09, .05, (0, y-.52+.21*k, z+.20), 'oak', b=.01)
    with at(0, 6.2, 5.68):
        lathe([(0, 0), (.22, 0), (.10, .1), (.10, .7), (0, .75)], m=dk, seg=12)
        with node('wheel', 0, -.16, .85):
            torus(.42, .045, axis='y', m='mahogany', seg=28, seg2=7)
            cyl(.10, .12, m='gold', axis='y', seg=14)
            for i in ring(8, 0, 0, 'y'):
                rod((0, 0, .05), (0, 0, .62), .026, 'mahogany', .018, 7)
    # masts, tops, yards, sails and rigging
    def mast(y, H, w, tag, black):
        z0 = 2.6
        top = z0+H*.60
        tube([(0, y, z0), (0, y, top)], [.27, .20], dk, 14, 0)
        tube([(0, y+.05, top-.7), (0, y+.05, z0+H)], [.16, .08], dk, 10, 0)
        for z in np.linspace(z0+1.4, top-1.1, 5):
            torus(.255-.05*(z-z0)/H, .035, (0, y, z), rp, seg=12, seg2=4)
        with at(0, y, top-.35):
            lathe([(.20, 0), (.62, .16), (.70, .20), (.70, .26), (.20, .26)], m=dk, seg=22)
            torus(.68, .045, (0, 0, .82), dk, seg=16, seg2=4)
            for i in ring(7, .66):
                rod((0, 0, .24), (.02, 0, .82), .028, dk, seg=6)
        for k, (zt, wt, wb, zb) in enumerate(((.565, .90, 1.0, .20), (.945, .62, .86, .625))):
            zy, zl = z0+H*zt, z0+H*zb
            tube([(-w*wt/2-.35, y-.32, zy), (0, y-.32, zy), (w*wt/2+.35, y-.32, zy)], [.05, .11, .05], dk, 10, 4)
            torus(.24, .05, (0, y-.10, zy), rp, seg=16, seg2=5)
            col = 'canvas#2a2a2e' if black else 'canvas#d8cba8'
            f = lambda u, v, w=w, wt=wt, wb=wb, zy=zy, zl=zl: ((u-.5)*w*(wb+(wt-wb)*v)+0., y-.38-1.15*max(0, math.sin(math.pi*u))**.7*max(0, math.sin(math.pi*(.10+.88*(1-v)**.8)))**.9, zl+(zy-.10-zl)*v+.35*math.sin(math.pi*u)*(1-v)**2)
            sailcloth(f, col, 10, 8, 4, .035, rp, .025, True, .82 if not k else 0, 'canvas#1c1c20' if black else 'canvas#b9a980')
            for u in np.linspace(.05, .95, 6):
                p = f(u, .995)
                torus(.12, .022, (p[0], y-.33, zy-.01), rp, axis='x', seg=8, seg2=3)
            for s in sides():
                rod(f((1+s)/2, 0), h.p(s, h.q(y+1.0), 0)+[-s*.1, 0, .1] if not k else (s*w*.45, y-.32, z0+H*.565), .022, rp, seg=4)
            if black and not k:
                skull = [(.5+.115*math.cos(t)*(1 if math.sin(t) > -.3 else .72), .56+.155*math.sin(t)) for t in np.arange(20)*TAU/20]
                for p_, m_, o_ in ((skull, 'canvas#e8e0cc', .05), ([(.5+a*.052, .425+b*.045) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], 'canvas#e8e0cc', .055)):
                    printed(f, p_, m_, o_)
                for s in sides():
                    printed(f, [(.5+s*.045+.030*math.cos(t), .555+.042*math.sin(t)) for t in np.arange(10)*TAU/10], 'canvas#17171a', .075)
                    printed(f, [(.5+s*.028+a*.005, .425+b*.03) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], 'canvas#17171a', .080)
                    d = np.array([s*.215, .145])
                    e = np.array([-s*.012, .020])
                    printed(f, [(.5, .33)+d*k_+e*j for k_, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))], 'canvas#e8e0cc', .045 if s > 0 else .040)
                printed(f, [(.5, .52), (.488, .478), (.512, .478)], 'canvas#17171a', .080)
        for s in sides():
            shrouds([h.p(s, h.q(y+k_), 0)+[s*.10, 0, .05] for k_ in (-.6, .15, .9)], (s*.12, y, top-.2), .026, 5)
            for k_ in (-.6, .15, .9):
                ball(.09, h.p(s, h.q(y+k_), 0)+[s*.10, 0, .12], dk, seg=6, rows=3)
        return top
    mast(-5.2, 11.4, 6.0, 'fore', False)
    mast(.2, 14.0, 7.4, 'main', True)
    mast(5.6, 11.2, 5.0, 'mizzen', False)
    for (y0, z0), (y1, z1) in (((-5.2, 13.6), (-14.0, 7.4)), ((.2, 16.2), (-5.2, 9.2)), ((5.6, 13.4), (.2, 10.8)), ((5.6, 13.4), (9.8, 7.6))):
        rod((0, y0, z0), (0, y1, z1), .028, rp, seg=5)
    flag = lambda u, v: (.16*math.sin(u*8+v)*u**.5, .28+2.1*u, 15.1+1.15*v-.15*u)
    sheet(flag, 16, 5, 'cloth#17171a', .02)
    for off in (.022, -.022):
        printed(flag, [(.42+.09*math.cos(t), .60+.20*math.sin(t)) for t in np.arange(14)*TAU/14], 'cloth#e8e0cc', off)
        for s in sides():
            printed(flag, [(.42+s*.036+.022*math.cos(t), .60+.055*math.sin(t)) for t in np.arange(8)*TAU/8], 'cloth#17171a', off*1.6)
            printed(flag, [(.42+a*.17-s*b*.012, .26+s*a*.13+b*.035) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], 'cloth#e8e0cc', off*(1 if s > 0 else 1.2))
    # bowsprit, jib and gilded figurehead
    bw = h.p(1, 0, 0)*[0, 1, 1]
    tube([bw+[0, 1.8, -.25], bw+[0, -1.4, .75], bw+[0, -3.6, 1.65]], [.24, .19, .09], dk, 12, 2)
    jib = lambda u, v: (.55*math.sin(math.pi*u)*(1-v)+.05, -13.6+6.3*v+3.6*u*(1-v), 7.2-.4*u*(1-v)+5.3*v)
    sailcloth(jib, 'canvas#d8cba8', 9, 11, 5, .035, rp, .022, False, 0, 'canvas#b9a980')
    with at(*(bw+[0, -.35, -.62]), (28, 0, 0)):
        sculpt([ell((0, 0, 0), (.22, .24, .42)), ell((0, -.06, .48), (.17, .18, .22)), cone((-.16, -.05, .18), (-.34, -.10, -.35), .09, .06), cone((.16, -.05, .18), (.34, -.10, -.35), .09, .06), cone((0, .05, -.3), (0, .35, -1.0), .22, .10), ell((0, .06, .60), (.21, .20, .16))], .10, .05, 'gold', tol=.006)
        for s in sides():
            tube([(s*.10, 0, .74), (s*.22, .05, .92), (s*.16, .06, 1.05)], [.05, .04, .01], 'gold', 7)
    for s in sides():
        p = h.p(s, .10, .10, .22)
        rod(p+[0, 0, .3], p-[0, 0, 1.2], .07, 'blackiron')
        tube([p+[0, -.55, -.85], p+[0, -.32, -1.22], p+[0, 0, -1.32], p+[0, .32, -1.22], p+[0, .55, -.85]], [.03, .07, .08, .07, .03], 'blackiron', 8)
        beam(p+[0, -.45, .25], p+[0, .45, .25], .12, .12, dk)


@asset('vehicles', 'fishing-trawler', SEA+' job-simulator', 'boat harbour ship')
def _():
    w, bl, rd, yl, gl = 'paint#e6e6de', 'paint#2a5a8a', 'paint#a83a2c', 'paint#e0a020', 'gloss#1f3442'
    save(1.3)
    rich(1.0)
    h = Hull(10, 3.5, 1.95, bow=.42, stern=.86, sheer=.95, aft=.10, rake=.75, rise=.22, lift=.3, keel=.5)
    h.skin(bl, [(t, 0) for t in np.linspace(0, .42, 5)], 28)
    h.skin(w, [(.42, .002), (.46, .002)], 28)
    h.skin(rd, [(t, 0) for t in np.linspace(.46, 1, 6)], 28)
    h.skin('paint#d8dcd8', [(t, -.08) for t in np.linspace(0, .5, 4)], 24, True)
    h.transom(bl, .0)
    h.transom('paint#d8dcd8', -.10, inside=True, wall=.02)
    h.rail(.065, w, flat=1.3)
    h.rail(.05, 'rubber', t=.20, o=.03)
    h.spine(.06, rd, o=.02)
    zd = lambda q: h.top(q)-.62 if q < .5 else 1.36
    h.deck(zd, 'wood#8a6a4a', 13, .05, .98, .09, 14, gap=.03)
    # wheelhouse with raked front, framed windows and a visor roof
    F_ = [(-2.55, 1.30), (-2.55, 2.55), (-2.85, 3.42), (-.25, 3.42), (-.25, 1.30)]
    extr(F_, 2.16, m=w, plane='yz', b=.05)
    box(2.54, 3.05, .11, (0, -1.60, 3.40), rd, b=.035)
    for i in range(3):
        with at(-.68+i*.68, -2.71, 2.98, (19, 0, 0)):
            extr(rrect(.54, .60, .07, 4), .05, m=gl, b=0)
            tube([(x, -.02, z) for x, z in rrect(.54, .60, .07, 4)], .028, 'black', 6, 0, True)
            if i != 1:
                rod((.05, -.045, .27), (-.14, -.045, -.16), .008, 'black', seg=5)
    for s in sides():
        for y in (-2.12, -1.38):
            with at(s*1.08, y, 2.95, (0, 0, s*90)):
                extr(rrect(.56, .60, .08, 4), .04, m=gl, b=0)
                tube([(x, -.02, z) for x, z in rrect(.56, .60, .08, 4)], .026, 'black', 6, 0, True)
        lifebuoy(.25, at_=(s*1.13, -.62, 2.25), rot=(0, 0, s*90))
        for y in np.linspace(-1.3, 3.9, 5):
            q = h.q(y)
            fender(h.p(s, q, .16, .10), .27)
            rod(h.p(s, q, .16, .10)+[0, 0, .22], h.p(s, q, 0, .02), .014, 'rope', seg=5)
        h.names(s, .14, .16, 'FV 73', .30, w, .012, .012)
    door(.62, 1.55, (0, -.24, 1.38), (0, 0, 180), 'paint#2a5a8a', 'white', t=.05)
    # roof gear: radar, funnel, horn, lamp mast
    cyl(.05, .55, (.0, -1.9, 3.5), 'steel')
    with node('radar', 0, -1.9, 4.08):
        box(1.15, .13, .11, m='white', c=True, b=.04)
    lathe([(.20, 0), (.20, .85), (.17, .90), (.15, .85), (.15, .2), (0, .2)], (.68, -.65, 3.5), 'paint#2f3438', 22)
    torus(.205, .035, (.68, -.65, 4.1), yl, seg=22, seg2=6)
    for s in sides():
        lathe([(0, 0), (.03, 0), (.03, .2), (.09, .34), (.08, .34), (0, .24)], (s*.3, -2.7, 3.62), 'chrome', 16, (90, 0, 0))
        ball(.07, (s*1.15, -2.7, 3.58), 'glow'+('#4cff7a' if s > 0 else '#ff4030'), seg=12)
    # mast, derrick booms, gallows
    tube([(0, .45, 1.36), (0, .45, 5.9)], [.10, .06], yl, 14, 0)
    ball(.08, (0, .45, 5.95), 'glow#fff4d8*1.2', seg=12)
    for z in np.linspace(1.8, 3.6, 7):
        rod((-.13, .56, z), (.13, .56, z), .014, 'steel', seg=5)
    for s in sides():
        c = np.array([s*.85, 4.0, 5.0])
        tube([(s*.06, .52, 2.4), (s*.45, 2.2, 3.75), c], [.065, .075, .045], yl, 12, 2)
        rod((0, .45, 5.75), c, .014, 'steel', seg=5)
        rod(c, c-[0, 0, 1.0], .012, 'steel', seg=5)
        lathe([(0, -.03), (.10, -.03), (.08, 0), (.10, .03), (0, .03)], tuple(c-[0, 0, .10]), 'gunmetal', 16, axis='x')
        tube([(s*1.30, 4.55, 1.4), (s*1.30, 4.55, 3.15), (s*1.12, 4.55, 3.42), (0, 4.55, 3.42)], .075, yl, 12, 4)
        rod((s*1.30, 4.55, 2.6), (s*1.30, 3.6, 1.45), .05, yl)
        with at(s*1.60, 4.60, 1.95, (0, s*8, 0)):
            extr(rrect(.95, .85, .16, 4), .07, (0, 0, 0), 'wood#7a5a38', 'yz', b=.015)
            for z in (-.28, .28):
                box(.09, .9, .07, (0, 0, z), 'iron', c=True, b=.01)
            rod((s*-.05, 0, .1), (-s*.28, -.05, .75), .014, 'steel', seg=5)
    # hanging net with floats, and the net drum
    net = lambda u, v: ((u-.5)*(2.0-.55*v)+.10*math.sin(v*9+u*3), 4.55+.30*math.sin(u*9+v*4)*(.3+v), 3.32-1.75*v-.12*math.sin(math.pi*u))
    for k in np.linspace(0, 1, 15):
        tube([net(k, v) for v in np.linspace(0, 1, 11)], .013, 'rope#3f8a7a', 4, 0)
    for k in np.linspace(.04, 1, 12):
        tube([net(u, k) for u in np.linspace(0, 1, 15)], .013, 'rope#3f8a7a', 4, 0)
    for u in np.linspace(.04, .96, 7):
        ball(.10, net(u, 1.), 'gloss#e8842a', s=(1.3, .9, .9), seg=12)
    with at(0, 2.05, 1.92):
        lathe([(0, -.62), (.42, -.62), (.42, -.56), (.15, -.55), (.15, .55), (.42, .56), (.42, .62), (0, .62)], m='gunmetal', seg=28, axis='x')
        for i in range(9):
            torus(.27+.03*((i*7) % 3), .075, (-.44+.11*i, 0, 0), 'rope#3f8a7a', axis='x', seg=18, seg2=6)
        for s in sides():
            extr([(-.32, -.56), (.32, -.56), (.10, .10), (-.10, .10)], .07, (s*.72, 0, 0), yl, 'yz', b=.015)
    for i in range(3):
        c = ('paint#e8842a', 'paint#3f8ab0', 'paint#e8842a')[i]
        with at(-.92+i*.90, 3.25, 1.37, (0, 0, (-6, 4, 11)[i])):
            carve(lambda: box(.72, .50, .32, m=c, b=.02), lambda: box(.64, .42, .4, (0, 0, .04), c))
            for k in range(8):
                x, y = -.24+.16*(k % 4), -.10+.19*(k//4)
                sculpt([ell((x, y, .27), (.14, .042, .055)), cone((x+.11, y, .27), (x+.20, y, .285), .012, .045)], .03, .024, 'gloss', tol=.004, base=('#a9b8bf', '#8fa3ad', '#c0a08a')[k % 3], rot=(0, 0, 0)) if k % 4 != 3 else None
    for s in sides():
        P = [h.p(s, q, 0, -.05)+[0, 0, .03] for q in (.02, .08, .16, .24)]
        handrail(P, .62, .024, 'steel')
    box(.62, .34, .34, (0, -4.0, h.top(.1)-.58), 'gunmetal', b=.04)
    cyl(.15, .72, (0, -4.0, h.top(.1)-.22), 'steel', axis='x')


@asset('vehicles', 'speedboat-racing', SEA+' arcade-racer vehicular-combat', 'boat motorboat')
def _():
    r, w, bk = 'gloss#e8602a', 'gloss#f4f1ea', 'gloss#1d1f24'
    # deep-V hull with chines, spray rails and a dropped cockpit
    St = [(.015, -3.20, .80, .86, .78), (.34, -2.85, .62, .90, .52), (.66, -2.25, .50, .93, .27), (.92, -1.35, .40, .93, .10), (1.06, -.2, .35, .90, .03), (1.10, 1.1, .33, .86, 0), (1.06, 2.45, .33, .82, 0)]
    St = spline([(a, b, c, d, e) for a, b, c, d, e in St], 4)
    def sec(q):
        x, y, zc, zg, zk = q
        return [(0, y, zk), (x*.80, y, zc-.035), (x*.90, y, zc-.02), (x*.93, y, zc+.03), (x*1.0, y, zg-.05), (x*.99, y, zg)]
    for s in sides():
        for a, b, m in ((0, 3, w), (3, 5, r)):
            G = np.array([[(s*p[0], p[1], p[2]) for p in sec(q)[a:b+1]] for q in St])
            k = b-a+1
            F = [f for i in range(len(St)-1) for j in range(k-1) for f in ((i*k+j, (i+1)*k+j, (i+1)*k+j+1), (i*k+j, (i+1)*k+j+1, i*k+j+1))]
            emit(G.reshape(-1, 3), F if s > 0 else np.array(F)[:, ::-1], m, soft=28)
        # foredeck crown and side decks
        def deck(u, v):
            q = St[int(round(v*(len(St)-1)))]
            x, y, zg = q[0]*.99, q[1], q[3]
            inner = 0 if y < -.42 else .66
            X = inner+(x-inner)*u if x > inner else x
            return s*X, y, zg+.10*(1-(X/max(x, .02))**2)*min(1, x*1.4)*(1 if y < -.42 else .5)
        sheet((lambda u, v: deck(u, v)) if s > 0 else (lambda u, v: deck(1-u, v)), 6, len(St)-1, r, 0)
        tube([(s*q[0]*.985, q[1], q[3]+.004) for q in St[::2]], .020, 'chrome', 7, 0)
        # speed stripe
        tube([(s*(q[0]*.965+.006), q[1], (q[2]+q[3])/2+.05) for q in St[3::2]], .030, w, 5, 0, flat=.35)
        tube([(s*(q[0]*.955+.006), q[1], (q[2]+q[3])/2-.03) for q in St[5::2]], .014, 'gloss#1f6a9a', 5, 0, flat=.5)
    q = St[-1]
    P = [(-x, y, z) for x, y, z in sec(q)][::-1]+sec(q)[1:]
    V = np.array(P+[(0, q[1], .5)])
    emit(V, [(i, (i+1) % len(P), len(P)) for i in range(len(P))][::1], r, soft=20)
    # cockpit tub with ribbed sole, wrap seats and stitched pads
    box(1.36, 2.85, .03, (0, 1.02, .36), 'plastic#2a2c30')
    for s in sides():
        box(.03, 2.85, .56, (s*.665, 1.02, .37), 'plastic#d8d4ca', b=.008)
        tube([(s*.66, -.36, .955), (s*.67, 1, .93), (s*.67, 2.42, .87)], .032, 'leather#1d1d20', 9, 3)
    box(1.36, .03, .60, (0, -.41, .36), 'plastic#d8d4ca')
    box(1.36, .03, .52, (0, 2.42, .36), 'plastic#d8d4ca')
    for i in range(7):
        box(.08, 2.0, .008, (-.48+.16*i, .9, .39), 'wood#8a5a30', b=0)
    for x in (-.34, .34):
        with at(x, .62, .40):
            box(.30, .34, .16, m='black', b=.03)
            sculpt([slab((0, 0, .22), (.25, .26, .075), .06), slab((0, .27, .46), (.24, .075, .28), .07, rot=(-10, 0, 0)), slab((-.23, .02, .30), (.045, .24, .10), .045), slab((.23, .02, .30), (.045, .24, .10), .045), slab((-.21, .22, .48), (.05, .11, .20), .05), slab((.21, .22, .48), (.05, .11, .20), .05), slab((0, .33, .80), (.12, .055, .09), .05)], .05, .025, 'leather', tol=.0018, base='#f0ece4',
                   disp=lambda P: -.008*np.exp(-(np.abs(np.mod(P[..., 2]*1.0+P[..., 1], .13)-.065)/.010)**2)*(np.abs(P[..., 0]) < .17))
            for s in sides():
                box(.055, .03, .34, (s*.085, .185, .36), 'cloth#c8302a', (-10, 0, 0), b=.008)
    sculpt([slab((0, 2.0, .60), (.62, .26, .20), .10, '#f0ece4')], .04, .035, 'leather', tol=.002, disp=lambda P: -.010*np.exp(-(np.abs(np.mod(P[..., 0]+.1, .2)-.1)/.012)**2))
    # dash, wheel, throttle, gauges
    hull([(x*.64, y, z) for x in sides() for y, z in ((-.40, .60), (-.40, .96), (-.22, 1.02), (-.08, .92), (-.08, .72))], 'plastic#2a2c30')
    for i, x in enumerate((-.50, -.34, -.18, .16, .32)):
        with at(x, -.09, .955 if i % 2 else .955, (-55, 0, 0)):
            cyl(.055, .02, m='chrome', axis='y', seg=20)
            cyl(.046, .024, m='gloss#101316', axis='y', seg=20)
            box(.005, .026, .036, (0, 0, .0), 'glow#ff6a3a', (0, 40*i-60, 0), b=0)
    with node('steering_wheel', -.34, .06, 1.0, (-24, 0, 0)):
        torus(.15, .017, axis='y', m='leather#1d1d20', seg=30, seg2=8)
        cyl(.036, .04, m='chrome', axis='y', seg=18)
        for i in ring(3, 0, 180, 'y'):
            box(.028, .010, .14, (0, 0, .015), 'steel', b=.003)
    rod((-.34, .05, .995), (-.34, -.12, .92), .018, 'black')
    box(.09, .16, .07, (.56, .12, .93), 'black', b=.02)
    rod((.56, .12, .98), (.56, .04, 1.12), .012, 'chrome')
    ball(.026, (.56, .04, 1.13), 'gloss#c8302a', seg=14)
    # wraparound screen in a chrome frame
    def ws(u, v):
        a = (u-.5)*2
        return a*(.80-.10*v)*(1-.08*a*a), -.56+.72*abs(a)**2.6+.26*v, .97+.36*v*(1-.35*abs(a)**3)
    sheet(ws, 20, 5, 'glass', 0)
    tube([ws(u, 1) for u in np.linspace(0, 1, 22)], .013, 'chrome', 7, 0)
    tube([ws(u, 0) for u in np.linspace(0, 1, 22)], .015, 'black', 7, 0)
    for u in (0, .33, .67, 1):
        tube([ws(u, v) for v in np.linspace(0, 1, 5)], .010, 'chrome', 6, 0)
    # twin engines, bow rail, cleats, race number
    for s in sides():
        outboard(.92, 'gloss#1d1f24', 'gloss#e8602a', 'engine_l' if s > 0 else 'engine_r', (s*.40, 2.56, .80))
        tube([(s*.30, -2.72, 1.0), (s*.42, -2.30, 1.10), (s*.62, -1.6, 1.10), (s*.74, -1.2, 1.0)], .012, 'chrome', 8, 4)
        for y in (-1.9, 2.1):
            x = np.interp(y, St[:, 1], St[:, 0])*.90
            rod((s*x, y-.09, 1.0 if y < 0 else .90), (s*x, y+.09, 1.0 if y < 0 else .90), .010, 'chrome')
            for k in (-.03, .03):
                rod((s*x, y+k, .86), (s*x, y+k, 1.0 if y < 0 else .90), .009, 'chrome', seg=6)
    def crown(x, y, off):
        x0, zg = np.interp(y, St[:, 1], St[:, 0])*.99, np.interp(y, St[:, 1], St[:, 3])
        return x, y, zg+.10*(1-(x/x0)**2)*min(1, x0*1.4)+off
    P = [crown(0, -1.35, .008)]+[crown(r_*math.cos(a), -1.35+r_*math.sin(a), .008) for r_ in (.12, .24, .36) for a in np.arange(32)*TAU/32]
    F = [f for j in range(32) for f in [(0, 1+j, 1+(j+1) % 32)]+[t for k in (0, 32) for t in ((1+k+j, 33+k+j, 33+k+(j+1) % 32), (1+k+j, 33+k+(j+1) % 32, 1+k+(j+1) % 32))]]
    emit(np.array(P), F, w)
    n = 6
    for a, b in ((((-.16, .10), (.13, .10)), ((-.16, .20), (.17, .20))), (((-.10, -.22), (.01, -.22)), ((.04, .10), (.17, .12)))):
        G = np.array([[crown(*((1-v)*((1-u)*np.array(a[0])+u*np.array(a[1]))+v*((1-u)*np.array(b[0])+u*np.array(b[1]))+[0, -1.35]), .016) for u in np.linspace(0, 1, 5)] for v in np.linspace(0, 1, n)])
        emit(G.reshape(-1, 3), [f for i in range(n-1) for j in range(4) for f in ((i*5+j, i*5+j+1, (i+1)*5+j+1), (i*5+j, (i+1)*5+j+1, (i+1)*5+j))], bk)
    box(.9, .30, .035, (0, 2.34, .845), 'pine', b=.01)


@asset('vehicles', 'canoe-birchbark', SEA+' survival-crafting walking-sim', 'boat paddle river')
def _():
    h = Hull(4.5, .86, .36, bow=.40, sheer=.26, aft=.26, rake=.06, rise=.22, keel=.48, fine=.80, double=True)
    # bark in overlapping sheets with pitched seams
    T = [(t, 0) for t in np.linspace(0, 1, 11)]
    for i, (a, b, c) in enumerate(((0, .27, '#d2bd92'), (.26, .51, '#dcc9a2'), (.50, .76, '#cdb688'), (.75, 1, '#d8c49a'))):
        h.skin('paper'+c, [(t, .003*(i % 2)) for t, _ in T], 11, q0=a, q1=b, tint=None)
    for q in (.265, .505, .755):
        P = [h.p(-1, q, t, .006) for t in np.linspace(0, 1, 9)]+[h.p(1, q, t, .006) for t in np.linspace(1, 0, 9)[1:]]
        tube(P, .011, 'gloss#2a1c14', 5, 0, flat=.5)
    for s in sides():
        for q in (.265, .505, .755):
            for t in np.linspace(.06, .9, 9):
                p, n = h.p(s, q-.006, t, .010), h.p(s, q+.006, t+.02, .010)
                rod(p, n, .0035, 'rope', seg=4)
        
    # horizontal bark markings
    rng = np.random.default_rng(4)
    for _ in range(46):
        s, q, t = (1 if rng.random() < .5 else -1), rng.uniform(.06, .94), rng.uniform(.08, .75)
        d = rng.uniform(.004, .014)
        tube([h.p(s, q-d, t, .0045), h.p(s, q, t+.004, .005), h.p(s, q+d, t, .0045)], .0042, 'gloss#5a4232', 4, 0, flat=.5)
    h.skin('wood#a8783f', [(t, -.014) for t in np.linspace(0, 1, 9)], 24, True)
    # cedar ribs, gunwales lashed with root, thwarts
    h.ribs(21, .012, 'pine', .014, .07, .93, .03, 1, 7)
    h.rail(.016, 'walnut', 28, o=.008, dz=.004)
    h.rail(.014, 'walnut', 28, o=-.020, dz=.004)
    for s in sides():
        for q in np.linspace(.07, .93, 30):
            p = h.p(s, q, 0, -.006)
            torus(.024, .0045, p+[0, 0, .002], 'rope', axis='y', seg=9, seg2=4)
    for q in (.26, .40, .60, .74):
        a, b = h.p(-1, q, .06, -.015), h.p(1, q, .06, -.015)
        tube([a, (a*3+b)/4, (a+b)/2, (a+3*b)/4, b], [.022, .016, .024, .016, .022], 'walnut', 10, 3, flat=.7)
        for p in (a, b):
            for k in (-.012, 0, .012):
                torus(.024, .004, p*[.94, 1, 1]+[0, 0, 0]+[k, 0, 0], 'rope', axis='x', seg=10, seg2=4)
    for e in (0, 1):
        P = [h.p(1, e, t, .010)*[0, 1, 1] for t in np.linspace(0, 1, 8)]
        tube(P, .014, 'walnut', 7, 0)
        for k in np.linspace(.1, .9, 8):
            p = h.p(1, e, k, .006)*[0, 1, 1]
            torus(.018, .004, p, 'rope', axis='z' if k > .5 else 'z', seg=9, seg2=4)
        # painted sun on the prow
        for s in sides():
            q = .15 if e == 0 else .85
            with within(h.frame(s, q, .30, .006)):
                cyl(.060, .004, m='paint#a83a2c', seg=20)
                for i in ring(8, .085):
                    box(.030, .010, .004, m='paint#a83a2c', b=0)
    # paddles, pack roll and blanket
    for x, y, r_ in ((.12, .25, 5), (-.15, -.35, -172)):
        with at(x, y, .385, (0, 3, r_)):
            tube([(0, -.82, 0), (0, -.1, 0), (0, .46, 0)], .014, 'pine', 10, 0)
            rod((-.055, -.82, 0), (.055, -.82, 0), .015, 'pine')
            loft([[(a*w, yy, z*t_) for a, z in ((-1, 0), (-.5, .7), (0, 1), (.5, .7), (1, 0), (.5, -.7), (0, -1), (-.5, -.7))] for yy, w, t_ in ((.42, .016, .014), (.55, .055, .012), (.72, .082, .009), (.90, .080, .007), (.99, .045, .005), (1.01, .012, .004))], 'pine', soft=60, sm=2)
            loft([[(a*w, yy, z*t_) for a, z in ((-1, 0), (0, 1), (1, 0), (0, -1))] for yy, w, t_ in ((.80, .0880, .013), (.88, .0865, .0125))], 'paint#a83a2c', soft=60)
    with at(0, 1.02, .16):
        lathe([(0, -.26), (.11, -.255), (.125, -.235), (.125, .235), (.11, .255), (0, .26)], m='cloth#8a3a2c', seg=26, axis='x')
        tube([(.262, .012*t*math.cos(t*1.0)*1.0, .012*t*math.sin(t)) for t in np.linspace(0, 9, 40)], .005, 'cloth#5a2018', 4, 0)
        for x in (-.14, .14):
            torus(.127, .010, (x, 0, 0), 'leather#4a2e1c', axis='x', seg=26, seg2=6)
        for x in (-.05, .05):
            torus(.1255, .008, (x, 0, 0), 'cloth#e8d8b0', axis='x', seg=26, seg2=5)
    with at(.02, -1.05, .10):
        lathe([(0, 0), (.15, 0), (.165, .04), (.16, .16), (.13, .20), (.12, .20), (.12, .15), (0, .15)], m='straw#a8743a', seg=26, sm=2)
        for z in (.03, .08, .13):
            torus(.166, .008, (0, 0, z), 'straw#8a5a2a', seg=26, seg2=5)


@asset('vehicles', 'tugboat-harbour', SEA+' tycoon', 'boat ship tug')
def _():
    rd, w, gn, bk, gl, yl = 'paint#b8302a', 'paint#ece8dc', 'paint#2f6a5a', 'black', 'gloss#1f3442', 'paint#e0a020'
    save(1.3)
    rich(2.5)
    h = Hull(8.5, 3.7, 2.0, bow=.36, stern=.80, sheer=.75, aft=.18, rake=.35, rise=.12, lift=.35, keel=.42, fine=.5)
    h.skin(rd, [(t, 0) for t in np.linspace(0, .46, 5)], 28)
    h.skin(w, [(.46, .002), (.50, .002)], 28)
    h.skin('paint#24282c', [(t, 0) for t in np.linspace(.50, 1, 6)], 28)
    h.skin(w, [(t, -.10) for t in np.linspace(0, .5, 4)], 24, True)
    h.transom(rd, 0)
    h.transom(w, -.12, inside=True, wall=.02)
    h.rail(.08, bk, flat=1.3)
    h.rail(.075, 'rubber', t=.13, o=.05)
    h.spine(.07, 'paint#24282c', o=.02)
    zd = lambda q: h.top(q)-.62
    h.deck(zd, 'wood#8a6a4a', 13, .04, .98, .11, 14, gap=.03)
    # deckhouse and wheelhouse, corners rounded, with trim
    def house(W, L, H, x, y, z, m, roof, over=.16):
        extr(rrect(W, L, .28, 5), H, (x, y, z), m, 'xy', b=.03)
        extr(rrect(W+2*over, L+2*over, .34, 5), .11, (x, y, z+H), roof, 'xy', b=.035)
        q = rrect(W+.03, L+.03, .29, 5)
        tube(np.c_[q[:, 0]+x, q[:, 1]+y, np.full(len(q), z+.10)], .035, roof, 6, 0, True)
    house(2.35, 3.7, 1.35, 0, -.15, 1.35, w, gn)
    house(1.95, 2.0, 1.45, 0, -.75, 2.80, w, gn, .22)
    for f in range(4):
        with at(0, -.75, 0, (0, 0, f*90)):
            hw = 1.0 if f % 2 == 0 else .975
            for x in ((-.42, .42) if f != 2 else (-.45,)):
                with at(x, -hw, 3.62):
                    extr(rrect(.62, .66, .09, 4), .05, m=gl, b=0)
                    tube([(a, -.025, z) for a, z in rrect(.62, .66, .09, 4)], .030, 'brass', 6, 0, True)
    door(.60, 1.30, (.42, .25, 2.86), (0, 0, 180), 'mahogany', 'brass', t=.05)
    door(.62, 1.20, (0, 1.71, 1.38), (0, 0, 180), 'mahogany', 'brass', t=.05)
    for s in sides():
        for y in (-1.35, -.35, .65):
            with at(s*1.175, y, 2.15):
                cyl(.19, .04, m=gl, axis='x', seg=20)
                torus(.20, .034, (s*.02, 0, 0), 'brass', axis='x', seg=22, seg2=7)
                for i in ring(6, 0, 0, 'x'):
                    ball(.014, (s*.045, 0, .20), 'brass', seg=6, rows=4)
        for q in np.linspace(.31, .93, 6):
            p = h.p(s, q, .20, .12)
            fender(p, .30)
            for k in (-.14, .14):
                rod(p+[0, k, .20], h.p(s, q, 0, .02)+[0, k*.7, .03], .013, 'steel', seg=5)
        lifebuoy(.25, a='paint#d8402f', at_=(s*1.02, -.02, 3.55), rot=(0, 0, s*90))
        ball(.08, (s*1.18, -1.55, 4.30), 'glow'+('#4cff7a' if s > 0 else '#ff4030'), seg=12)
        h.names(s, .16, .23, 'TITAN', .30, w, .012, .014)
        P = [(s*1.18, y, 2.80) for y in (-1.8, .55, 1.6)]
        handrail([(s*1.24, y, 2.80) for y in (.55, 1.05, 1.62)]+[(s*.55, 1.72, 2.80)], .55, .022, 'steel')
    # raked funnel with band and stays
    with at(0, 1.05, 2.80, (-7, 0, 0)):
        lathe([(.46, 0), (.44, .10), (.40, .14), (.385, 1.65), (.41, 1.70), (.41, 1.76), (.35, 1.76), (.35, 1.3), (0, 1.3)], m=yl, seg=32)
        lathe([(.396, 1.02), (.402, 1.03), (.399, 1.40), (.392, 1.41)], m=bk, seg=32)
        for a in (30, 150, 270):
            c, k = math.cos(math.radians(a)), math.sin(math.radians(a))
            rod((.40*c, .40*k, 1.5), (.95*c, .60*k, .05), .010, 'steel', seg=5)
        pipe(.05, .035, 1.95, (0, .46, 0), 'brass', 14)
        lathe([(0, 0), (.07, .02), (.09, .1), (.05, .2), (0, .22)], (0, .46, 1.95), 'brass', 14)
    # bow pudding, towing gear, capstan
    P = [h.p(-1, q, .06, .16) for q in (.16, .10, .05, .015)]+[h.p(1, q, .06, .16) for q in (.015, .05, .10, .16)]
    P[3:5] = [h.p(1, 0, .06, .22)*[0, 1, 1]-[0, .10, 0]]
    tube(P, [.11, .17, .21, .24, .21, .17, .11], 'rope#6a4f30', 14, 4)
    for i in range(1, 6):
        with within(frame(P[i], (0, 0, 1), np.array(P[i+1])-P[i-1])):
            torus((.17, .21, .245, .21, .17)[i-1], .022, (0, 0, 0), 'rope', seg=18, seg2=5)
    z = zd(.8)
    for x in (-.28, .28):
        lathe([(0, 0), (.13, 0), (.11, .05), (.10, .5), (.15, .56), (.15, .62), (0, .65)], (x, 2.6, z), 'blackiron', 20)
    box(.95, .34, .09, (0, 2.6, z), 'blackiron', b=.02)
    for i in range(5):
        torus(.40-.03*(i % 2), .045, (.0, 3.35, z+.05+.075*i), 'rope', seg=26, seg2=6)
    tube([(.38, 3.3, z+.3), (.45, 2.9, z+.35), (.28, 2.62, z+.40)], .045, 'rope', 7, 4)
    lathe([(0, 0), (.30, 0), (.30, .06), (.16, .12), (.14, .42), (.24, .50), (.24, .58), (0, .62)], (0, -3.25, zd(.12)), gn, 24)
    # searchlight, mast, horn
    rod((0, -.75, 4.35), (0, -.75, 6.1), .040, w)
    rod((-.45, -.75, 5.45), (.45, -.75, 5.45), .022, w)
    ball(.08, (0, -.75, 6.12), 'glow#fff4d8*1.2', seg=12)
    with at(.0, -1.55, 4.38):
        cyl(.03, .18, m='steel')
        lathe([(0, .13), (.10, .12), (.15, .02), (.16, -.10), (.145, -.10), (0, -.07)], (0, 0, .30), gn, 22, (-90, 0, 0))
        cyl(.14, .02, (0, -.085, .30), 'glow#fff4d8*1.2', axis='y', seg=20)
    for s in sides():
        lathe([(0, 0), (.035, 0), (.03, .22), (.10, .38), (.09, .38), (0, .25)], (s*.45, -1.25, 4.50), 'brass', 16, (90, 0, 0))
        rod((s*.45, -1.25, 4.38), (s*.45, -1.25, 4.50), .02, 'brass')


@asset('vehicles', 'submarine-yellow', SEA+' survival-crafting 3d-action-adventure', 'underwater vessel')
def _():
    y_, rd, d = 'paint#f0b820', 'paint#d8402f', 'gunmetal'
    save(1.2)
    rich(2.3)
    with at(0, 0, 1.5):
        b = Body([(.62, .62, -3.05, .03), (.94, .94, -2.75, 0), (1.14, 1.14, -2.0, 0), (1.22, 1.22, -.9, 0), (1.21, 1.21, .7, 0), (.98, .98, 1.9, .02), (.58, .58, 2.9, .04), (.26, .26, 3.7, .05)], y_, n=44, sm=6)
        # riveted hull bands
        for y in (-2.35, -1.45, .10, 1.10, 2.10):
            r = float(np.interp(y, b.y, b.R[:, 0]))
            lathe([(r-.01, -.075), (r+.018, -.07), (r+.018, .07), (r-.01, .075)], (0, y, float(np.interp(y, b.y, b.R[:, 3]))), y_, 40, (-90, 0, 0), soft=30)
            for i in range(26):
                a = i*360/26
                for k in (-.042, .042):
                    if (i % 2) == (k > 0):
                        ball(.019, b.at(y+k, a, .018), 'brass', seg=6, rows=4)
        # observation dome
        ball(.66, (0, -2.98, .03), 'glass#8fd0e0', s=(1, 1.05, 1), seg=32, rows=16)
        for a in range(0, 180, 45):
            with at(0, -2.98, .03, (0, a, 0)):
                tube([(.675*math.cos(t), -.71*math.sin(t), 0) for t in np.linspace(.0, math.pi, 18)], .024, 'brass', 7, 0)
        torus(.41, .024, (0, -3.53, .03), 'brass', axis='y', seg=30, seg2=7)
        lathe([(.64, -.10), (.80, -.09), (.82, 0), (.80, .09), (.70, .13)], (0, -2.98, .03), 'brass', 44, (-90, 0, 0), sm=2)
        for i in ring(16, 0, 0, 'y'):
            cyl(.030, .03, (0, -3.075, .775), 'bronze', axis='y', seg=6)
        # cabin behind the glass: seat, dash, glow
        ball(.60, (0, -2.72, .02), 'plastic#2a3036', s=(1, .25, 1), seg=24)
        box(.40, .12, .46, (0, -2.92, -.30), 'leather#7a3a24', (-8, 0, 0), b=.05)
        box(.44, .34, .12, (0, -3.08, -.36), 'leather#7a3a24', b=.04)
        for i in range(5):
            ball(.022, (-.24+.12*i, -2.90, .30), 'glow'+('#ffb040', '#4cff9a', '#ff5a3a')[i % 3], seg=8)
        # conning tower, hatch, rail, periscopes
        sculpt([slab((0, -.15, 1.38), (.40, .92, .46), .28), slab((0, .75, 1.22), (.20, .55, .26), .16)], .16, .055, 'paint#f0b820', tol=.004)
        torus(.40, .020, (0, -.40, 1.845), 'brass', seg=32, seg2=7)
        lathe([(0, .02), (.34, .02), (.36, .05), (.34, .09), (.20, .13), (0, .14)], (0, -.40, 1.82), d, 30)
        torus(.13, .018, (0, -.40, 2.02), 'brass', seg=22, seg2=7)
        for a in (0, 90):
            with at(0, -.40, 2.02, (0, 0, a)):
                rod((-.13, 0, 0), (.13, 0, 0), .012, 'brass')
        rod((0, -.40, 1.94), (0, -.40, 2.03), .03, 'brass')
        for s in sides():
            for y in (-.55, .12):
                with at(s*.395, y, 1.45):
                    cyl(.13, .05, m='gloss#22485a', axis='x', seg=22)
                    torus(.135, .028, (s*.025, 0, 0), 'brass', axis='x', seg=24, seg2=7)
        tube([(0, .32, 1.7), (0, .32, 2.75), (0, .26, 2.88), (0, .08, 2.90)], .065, 'brass', 14, 5)
        cyl(.085, .10, (0, .06, 2.90), 'bronze', axis='y', seg=18)
        cyl(.062, .02, (0, .005, 2.90), 'gloss#22485a', axis='y', seg=16)
        torus(.075, .018, (0, .32, 2.2), 'bronze', seg=18, seg2=6)
        rod((.14, .52, 1.7), (.14, .52, 2.65), .016, 'steel', .008, 8)
        # big portholes with bolts and warm light
        for s in sides():
            for y in (-1.90, -.68, .60):
                w = float(np.interp(y, b.y, b.R[:, 0]))
                with within(b.frame(y, 90-s*(90-6))):
                    lathe([(0, .02), (.24, .02), (.25, .055), (.30, .075), (.345, .055), (.355, -.05)], m='brass', seg=30, sm=2)
                    ball(.235, (0, 0, .015), 'glow#ffd890*.55', s=(1, 1, .30), seg=22, rows=8)
                    for i in ring(8, .30):
                        ball(.022, (0, 0, .075), 'bronze', seg=7, rows=5)
            # diving planes with ribs, ballast skids, headlamps
            g = Wing((2.25, 3.35), (2.75, 3.40), 1.05, rd, (0, 0, .05), s, 0, x0=.35, t=.14, round_=.35)
            g.rib(.35, .012, 'brass', .04, .96, 6)
            g.rib(.70, .012, 'brass', .04, .96, 6)
            g2 = Wing((-1.70, -1.02), (-1.50, -1.05), .62, rd, (0, 0, -.42), s, -.06, x0=1.0, t=.16, round_=.4)
            g2.rib(.45, .011, 'brass', .04, .96, 6)
            tube([(s*.72, -2.55, -1.10), (s*.72, -2.3, -1.32), (s*.72, 0, -1.36), (s*.72, 1.75, -1.32)], .085, d, 12, 5)
            for y in (-1.6, -.2, 1.15):
                beam((s*.72, y, -1.32), (s*.60, y, -.85), .10, .14, d, (0, 1, 0))
            with at(s*.80, -2.55, .92):
                lathe([(0, .20), (.09, .18), (.15, .08), (.17, -.12), (.155, -.12), (0, -.06)], m='brass', seg=24, rot=(-90, 0, 0))
                cyl(.148, .02, (0, -.10, 0), 'glow#fff0c0*1.3', axis='y', seg=22)
                beam((0, .05, -.08), (-s*.16, .10, -.30), .06, .06, d)
        # folding claw arm under the nose
        with node('arm', .52, -2.55, -.72):
            joint(.10, .18, m=d, n=5)
            beam((0, 0, 0), (.05, -.55, -.22), .09, .11, y_)
            joint(.075, .15, (.05, -.55, -.22), d, n=5)
            beam((.05, -.55, -.22), (-.08, -.98, .02), .07, .09, y_)
            ball(.07, (-.08, -.98, .02), d, seg=14)
            for q in sides():
                tube([(-.08+q*.04, -1.02, .02), (-.08+q*.13, -1.14, .03), (-.08+q*.11, -1.27, .04), (-.08+q*.025, -1.34, .05)], [.026, .030, .024, .008], 'steel', 8)
        # rudders, shroud and turning screw
        for sg in sides():
            v = Wing((2.45, 3.35), (2.85, 3.42), 1.05, rd, (0, 0, .28 if sg > 0 else -.18), 0, t=.13, round_=.35) if sg > 0 else None
        extr([(2.45, -.35), (3.35, -.22), (3.35, -1.15), (3.0, -1.20)], .10, (0, 0, 0), rd, 'yz', b=.03)
        with at(0, 3.98, .05):
            lathe([(.60, -.24), (.66, -.22), (.68, 0), (.64, .22), (.60, .24), (.59, 0), (.60, -.24)], m='brass', seg=40, rot=(-90, 0, 0), sm=2)
            for i in ring(3, 0, 30, 'y'):
                beam((0, -.12, .20), (0, -.12, .61), .05, .10, d, (0, 1, 0))
            with node('propeller', 0, .04, 0):
                lathe([(0, -.18), (.13, -.16), (.13, .06), (.08, .18), (0, .22)], m='bronze', seg=22, rot=(-90, 0, 0), sm=2)
                for i in ring(4, 0, 0, 'y'):
                    sheet(lambda u, v: ((u-.5)*.34*math.sin(math.pi*min(1, .22+.68*v))**.8, .10*(u-.5)*2*(1-.35*v), .10+.45*v), 6, 7, 'brass', .020)
        cyl(.20, .30, (0, 3.75, .05), y_, axis='y', seg=26)
        b.sign(1, -.05, 'DEEP 9', .24, 'paint#2a3a5a', -22, .012, .008)
        b.sign(-1, -.05, 'DEEP 9', .24, 'paint#2a3a5a', -22, .012, .008)


@asset('vehicles', 'inflatable-dinghy', SEA+' military-fps battle-royale', 'boat raft zodiac')
def _():
    rb, lt, bk = 'rubber#5a6168', 'rubber#3a4046', 'black'
    p = spline([(-.76, 1.70, .32), (-.79, .5, .32), (-.76, -.80, .35), (-.52, -1.52, .47), (0, -1.88, .60), (.52, -1.52, .47), (.76, -.80, .35), (.79, .5, .32), (.76, 1.70, .32)], 6)
    tube(p, .24, rb, 24, 0)
    n = len(p)
    def at_t(t):
        i = min(int(t*(n-1)), n-2)
        d = p[i+1]-p[i]
        return p[i]+d*(t*(n-1)-i), d/np.linalg.norm(d)
    # chamber seams, rubbing strake, wear patches
    for t in (.06, .22, .36, .50, .64, .78, .94):
        c, d = at_t(t)
        with within(frame(c, (0, 0, 1), d)):
            lathe([(.238, -.06), (.246, -.055), (.246, .055), (.238, .06)], m=lt, seg=26, soft=30)
    S_ = []
    for t in np.linspace(.012, .988, 44):
        c, d = at_t(t)
        S_.append(c-np.array([d[1], -d[0], 0])/np.linalg.norm(d[:2])*.243+[0, 0, -.02])
    tube(S_, .030, bk, 7, 0, flat=.7)
    for s in sides():
        lathe([(.24, 0), (.243, .04), (.19, .20), (.10, .34), (.05, .38), (0, .385)], (s*.76, 1.70, .32), rb, 24, (-90, 0, 0), sm=2)
        torus(.241, .012, (s*.76, 1.72, .32), bk, axis='y', seg=26, seg2=6)
        # grab line through rubber patches
        L = []
        for i, y in enumerate(np.linspace(1.35, -.85, 8)):
            c = np.array([s*(.978+np.interp(y, [-.85, .3, 1.35], [-.005, .03, .02])), y, .478])
            L += [c, c+[s*.045, -.16, -.075]] if i < 7 else [c]
            with within(frame(c-[s*.006, 0, .012], (0, 1, 0), (s*.9, 0, .62))):
                cyl(.062, .014, m=lt, seg=16)
                torus(.020, .006, (0, 0, .016), 'steel', seg=12, seg2=5)
        tube(L, .011, 'rope', 6, 3)
        for y in (.95, -.25):
            tube([(s*.72, y-.12, .555), (s*.72, y-.08, .61), (s*.72, y+.08, .61), (s*.72, y+.12, .555)], .016, bk, 8, 3, flat=1.5)
        with at(s*.74, 1.30, .555):
            lathe([(0, 0), (.034, 0), (.034, .012), (.022, .02), (.022, .03), (0, .032)], m=bk, seg=16)
        # oar strapped along the tube
        with at(s*.60, .15, .565):
            tube([(0, -.75, 0), (0, .55, 0)], .015, 'steel', 9, 0)
            extr([(-.018, .50), (.018, .50), (.075, .66), (.075, .92), (-.075, .92), (-.075, .66)], .016, m='plastic#e8a020', plane='xy', b=.005)
            for y in (-.4, .3):
                box(.10, .035, .042, (0, y, -.02), bk, b=.008)
    # floor boards, thwart, transom, engine and tank
    extr([(-.57, -.75), (-.28, -1.35), (.28, -1.35), (.57, -.75), (.57, 1.58), (-.57, 1.58)], .035, (0, 0, .20), 'wood#9a7448', 'xy', b=.006)
    for y in (-.62, .10, .82):
        box(1.16, .05, .022, (0, y, .232), 'steel', b=.004)
    hull([(0+x*.45, y, z) for x in sides() for y, z in ((-1.2, .10), (1.6, .06))]+[(0, -1.6, .22), (0, 1.6, .0), (-.6, 0, .2), (.6, 0, .2), (0, 0, -.01)], lt)
    box(1.12, .26, .035, (0, .28, .44), 'wood#8a6238', b=.010)
    for s in sides():
        box(.05, .30, .05, (s*.55, .28, .42), 'steel', b=.008)
    extr([(-.55, .16), (.55, .16), (.55, .50), (.30, .50), (.24, .62), (-.24, .62), (-.30, .50), (-.55, .50)], .05, (0, 1.60, 0), 'wood#8a6238', b=.010)
    for s in sides():
        box(.05, .22, .20, (s*.50, 1.52, .222), 'steel', b=.008)
    outboard(.78, 'gloss#1d1f24', 'gloss#c8302a', 'motor', (0, 1.70, .56))
    tube([(0, 1.62, .78), (0, 1.35, .82), (0, 1.12, .86)], [.018, .016, .022], bk, 9)
    with at(-.30, 1.18, .235):
        box(.32, .24, .20, m='paint#c8302a', b=.04)
        cyl(.03, .03, (.07, 0, .20), bk)
        tube([(-.10, 0, .20), (-.10, 0, .25), (.02, 0, .25), (.02, 0, .20)], .010, 'paint#c8302a', 7, 3)
    hose((-.24, 1.18, .46), (-.05, 1.72, .72), .010, 'rubber', mid=(-.15, 1.45, .40))
    with at(.30, -.78, .237, (0, 0, 20)):
        sculpt([slab((0, 0, .12), (.20, .15, .12), .07)], .03, .026, 'cloth', tol=.002, base='#6a6a42', disp=lambda P: .006*np.sin(P[..., 0]*40+P[..., 2]*22))
        for x in (-.09, .09):
            tube([(x, -.158, .01), (x, -.160, .20), (x, 0, .252), (x, .160, .20), (x, .158, .01)], .012, 'leather#3a2a1c', 6, 3, flat=1.6)
    for i in range(4):
        torus(.13-.02*(i % 2), .014, (-.22, -.72, .25+.022*i), 'rope', seg=24, seg2=6)
    tube([(-.15, -.80, .30), (-.05, -1.2, .45), (0, -1.55, .72), (0, -1.86, .86)], .012, 'rope', 7, 4)
    torus(.040, .009, (0, -1.93, .82), 'steel', axis='x', seg=18, seg2=6)


@asset('vehicles', 'viking-longship', SEA+' 4x-strategy grand-strategy', 'ship norse dragon sail')
def _():
    a, dk = 'wood#7a4f2c', 'walnut'
    save(1.4)
    rich(1.0)
    h = Hull(15, 3.1, 1.25, bow=.5, sheer=1.75, aft=1.75, rake=.7, rise=.42, keel=.62, fine=.82, double=True)
    h.strakes(a, 9, .026, 28, tones=('wood#7a4f2c', 'wood#85582f', 'wood#6f4626', 'wood#7f5330'))
    h.skin('wood#8a5f38', [(t, -.06) for t in np.linspace(0, 1, 7)], 28, True)
    h.rail(.055, dk, 30, flat=1.3)
    h.spine(.075, dk, o=.03)
    h.ribs(13, .035, dk, .06, .12, .88, .02, 1, 7)
    h.deck(lambda q: .62+.5*abs(2*q-1)**4, 'pine', 9, .14, .86, .10, 14, gap=.04)
    for s in sides():
        for t in (3/9, 6/9):
            for q in np.linspace(.08, .92, 16):
                ball(.020, h.p(s, q, t-.03, .024), 'iron', seg=5, rows=3)
    for y in np.linspace(-4.4, 4.6, 8):
        w = h.half(h.q(y), 1.0, -.08)
        box(2*w, .28, .06, (0, y, .96), 'pine', b=.012)
    # shields: planked faces, painted quarters, iron rim and boss
    C = ('#b8382a', '#d8a83a', '#2f5a7a', '#e2dac4')
    for s in sides():
        for i in range(12):
            y = -4.75+i*.86
            q = h.q(y)
            p = h.p(s, q, .16, .10)
            with within(frame(p, (0, 1, 0), (s, 0, .16))):
                c0, c1 = 'paint'+C[i % 4], 'paint'+C[(i+3) % 4]
                for k in range(4):
                    P = [(0, 0, .035)]+[(.37*math.cos(t), .37*math.sin(t), .012) for t in np.linspace(k*math.pi/2, (k+1)*math.pi/2, 6)]
                    emit(np.array(P), [(0, j, j+1) for j in range(1, 6)], c0 if k % 2 else c1)
                cyl(.37, .012, (0, 0, .0), 'oak', seg=12)
                torus(.37, .022, (0, 0, .010), 'iron', seg=18, seg2=4)
                lathe([(.13, .024), (.115, .034), (.085, .04), (.075, .08), (.04, .115), (0, .125)], m='iron', seg=10)
            if i % 2 == 0 and 0 < i < 11 or i == 1:
                with node(f'oar_{"l" if s > 0 else "r"}{i}', s*(h.wf(q)-.02), y+.43, h.top(q)-.02):
                    e = np.array([s*2.55, .20, -h.top(q)+.10])
                    tube([-.32*e, e*.02, e*.80], [.030, .034, .026], 'pine', 8, 0)
                    d = e/np.linalg.norm(e)
                    with within(frame(e*.79, (0, 1, 0), d)):
                        loft([[(x*w_, z_*.018, z) for x, z_ in ((-1, 0), (0, 1), (1, 0), (0, -1))] for z, w_ in ((0, .030), (.18, .085), (.62, .095), (.68, .07))], 'pine', soft=50)
    # mast, yard and wind-filled striped sail with a raven
    M = .15
    tube([(0, M, .5), (0, M, 4.5), (0, M, 8.4)], [.15, .13, .075], dk, 12, 0)
    box(.55, .9, .28, (0, M, .62), dk, b=.05)
    tube([(-3.05, M-.20, 7.45), (0, M-.20, 7.50), (3.05, M-.20, 7.45)], [.05, .10, .05], dk, 9, 3)
    lathe([(0, 0), (.09, .02), (.11, .10), (.05, .2), (0, .24)], (0, M, 8.38), 'gold', 14)
    sail_ = lambda u, v: ((u-.5)*(5.5+.35*(1-v)), M-.26-1.25*max(0, math.sin(math.pi*u))**.7*max(0, math.sin(math.pi*(.06+.86*(1-v)**.85)))**.9, 2.75+4.65*v+.45*math.sin(math.pi*u)*(1-v)**2)
    for i in range(8):
        f = lambda u, v, i=i: sail_((i+u)/8, v)
        sheet(f, 3, 13, 'canvas#b8382a' if i % 2 else 'canvas#eae0c8', .02)
    tube([sail_(*q) for q in [(u, 0) for u in np.linspace(0, 1, 13)]+[(1, v) for v in np.linspace(.1, 1, 9)]+[(u, 1) for u in np.linspace(.92, 0, 12)]+[(0, v) for v in np.linspace(.9, .1, 8)]], .032, 'rope', 6, 0, True)
    for k in (.25, .5, .75):
        tube([on(sail_, u, k, -.02) for u in np.linspace(0, 1, 17)], .013, 'canvas#8a6a4a', 4, 0)
    R_ = [(.0, .30), (.05, .20), (.14, .16), (.30, .20), (.42, .30), (.36, .14), (.40, .06), (.30, .02), (.33, -.06), (.20, -.07), (.10, -.10), (.08, -.24), (.13, -.34), (0, -.28)]
    R_ = R_+[(-x, y) for x, y in R_[::-1][1:-1]]
    printed(sail_, [(.5+.62*x, .54+.72*z) for x, z in R_], 'canvas#1c1c20', .045)
    for u in np.linspace(.03, .97, 12):
        p = sail_(u, .995)
        torus(.10, .018, (p[0], M-.21, 7.46), 'rope', axis='x', seg=9, seg2=4)
    for s in sides():
        for y in (-2.0, 1.4, 3.0):
            rod(h.p(s, h.q(y), 0), (0, M, 7.9), .017, 'rope', seg=5)
        rod(sail_((1+s)/2, 0), h.p(s, h.q(2.4), 0), .017, 'rope', seg=5)
    for y in (-6.6, 6.8):
        rod((0, y, 2.5), (0, M, 8.2), .018, 'rope', seg=5)
    # carved dragon prow with scales and mane, curled tail at the stern
    b0 = h.p(1, 0, 0)*[0, 1, 1]
    N = spline([b0+[0, .10, -.25], b0+[0, -.22, .45], b0+[0, .05, 1.15], b0+[0, -.12, 1.70]], 6)
    k = len(N)
    tube(N, np.interp(np.linspace(0, 1, k), [0, .4, 1], [.13, .17, .13]), dk, 14, 0)
    for j in range(2, k-1):
        for s in sides():
            for e in (-.5, .5):
                d = N[j+1]-N[j] if j < k-1 else N[j]-N[j-1]
                n_ = np.array([s*math.cos(e), -math.sin(e)*d[2]/np.linalg.norm(d), math.sin(e)*d[1]/np.linalg.norm(d)])
                r_ = np.interp(j/(k-1), [0, .4, 1], [.13, .17, .13])
                ball(.052, N[j]+n_*r_*.96, 'wood#6a4426' if (j % 2) else 'gold', s=(.9, .9, 1.2), seg=6, rows=4)
    H = N[-1]
    with at(*H):
        sculpt([ell((0, -.05, .06), (.17, .24, .18)), cone((0, -.15, .06), (0, -.62, .02), .13, .085), ell((0, -.62, .06), (.10, .10, .07)), cone((0, -.12, -.07), (0, -.50, -.17), .08, .045), ell((.10, -.18, .19), (.05, .10, .05)), ell((-.10, -.18, .19), (.05, .10, .05))], .06, .030, 'wood', [slab((0, -.45, -.055), (.2, .25, .022), .01, k=.03)], tol=.0025, base='#5a3a22')
        for s in sides():
            ball(.040, (s*.125, -.23, .125), 'glow#ffb030*.9', seg=12)
            tube([(s*.09, .05, .17), (s*.19, .30, .32), (s*.15, .52, .52), (s*.22, .62, .72)], [.055, .045, .030, .006], dk, 8, 4)
            for y in np.linspace(-.62, -.34, 5):
                lathe([(.016, 0), (0, -.055)][::-1], (s*.072, y, -.015), 'gloss#d8ccb0', 6)
                lathe([(.014, 0), (0, .045)], (s*.050, y+.04, -.105), 'gloss#d8ccb0', 6)
            ball(.022, (s*.055, -.70, .085), 'black', seg=8)
        tube([(0, -.36, -.08), (0, -.62, -.10), (0, -.80, -.02), (0, -.92, -.06)], [.030, .028, .020, .006], 'cloth#a8302a', 7, 3, flat=2)
        for i in range(5):
            tube([(0, .06+.05*i, .18-.13*i), (0, .22+.05*i, .24-.12*i), (0, .34+.04*i, .20-.14*i)], [.050, .036, .005], 'gold', 7, 3, flat=.5)
    c0 = h.p(1, 1, 0)*[0, 1, 1]
    tube([c0+[0, -.10, -.25], c0+[0, .25, .5], c0+[0, .12, 1.25], c0+[0, -.35, 1.45], c0+[0, -.55, 1.12], c0+[0, -.32, .95], c0+[0, -.20, 1.12]], [.13, .14, .12, .10, .075, .05, .03], dk, 12, 5)
    # steering oar and stores
    with at(1.0, 5.55, 1.5, (18, 0, 0)):
        rod((0, 0, .9), (0, 0, -1.0), .045, 'pine')
        extr([(-.14, -.9), (.16, -.9), (.20, -1.9), (-.12, -2.0)], .05, m='pine', plane='yz', b=.015)
        rod((0, 0, .75), (-.7, 0, .80), .030, 'pine')
    for x, y, r_ in ((-.35, 2.5, 0), (.30, 2.75, 25)):
        with at(x, y, .68, (0, 0, r_)):
            lathe([(0, 0), (.20, 0), (.25, .24), (.20, .50), (0, .50)], m='oak', seg=18, sm=2)
            for z in (.10, .40):
                torus(.232, .014, (0, 0, z), 'iron', seg=18, seg2=5)
    box(.62, .40, .30, (.2, -2.6, .68), dk, (0, 0, 8), b=.03)
    for x in (-.2, .2):
        box(.05, .42, .32, (.2+x, -2.6, .675), 'iron', (0, 0, 8), b=.006)


# ---- hand tools
TL = 'survival-crafting job-simulator farming-sim 2d-sandbox'


def handle(P, R, m='wood~.5#a8743f', n=20, flat=1.35, sm=5):
    """Turned handle through points with a radius at each."""
    tube(P, R, m, n, sm, flat=flat)


@asset('tools', 'claw-hammer', TL, 'tool carpenter')
def _():
    st = 'silver#a9afb6'
    # hickory shaft with a swell at the end, moulded grip with finger grooves
    handle([(0, 0, .10), (0, 0, .15), (0, 0, .22), (0, 0, .295)], [.0125, .0125, .0118, .0125], 'wood~.5#b07a42', 22, 1.12)
    ridge = lambda P: .0011*np.sin(P[..., 2]*2*math.pi/.0215)*np.clip(-P[..., 1]/.010, 0, 1)*(P[..., 2] > .022)-.0009*np.exp(-(np.abs(np.mod(P[..., 2], .0100)-.0050)/.0011)**2)*np.clip((np.abs(P[..., 0])-.008)/.003, 0, 1)*(P[..., 2] > .03)*(P[..., 2] < .115)
    sculpt([cone((0, .001, .010), (0, 0, .055), .0165, .0150, '#c8402a'), cone((0, 0, .055), (0, 0, .128), .0150, .0156, '#c8402a'), cone((0, .001, .004), (0, .001, .012), .0170, .0180, '#26282b')], .010, .00115, 'rubber~.25', [cone((-.05, .001, .012), (.05, .001, .012), .0045, .0045, k=.002)], ridge, tol=.00006, blur=.0008, soft=70)
    # forged head: octagonal cheek, waisted neck, crowned face, split claw
    oct_ = lambda y, w, h, z, c: [(w, y, z-h+c), (w, y, z+h-c), (w-c, y, z+h), (-w+c, y, z+h), (-w, y, z+h-c), (-w, y, z-h+c), (-w+c, y, z-h), (w-c, y, z-h)]
    loft([oct_(.024, .0125, .0150, .297, .004), oct_(.012, .0150, .0175, .297, .004), oct_(-.012, .0150, .0175, .297, .004), oct_(-.022, .0110, .0115, .299, .004)], st, soft=28)
    lathe([(.0110, 0), (.0100, .008), (.0112, .015), (.0145, .021), (.0158, .024), (.0158, .036), (.0145, .0385), (.0080, .0398), (0, .0402)], (0, -.021, .299), st, 40, (90, 0, 0), sm=2)
    for k in np.linspace(-.010, .010, 6):
        for a in (0, 90):
            with at(0, -.0612, .299, (0, a, 0)):
                w = math.sqrt(.0125**2-k*k)
                rod((-w, 0, k), (w, 0, k), .00045, 'silver#5d636b', seg=4)
    for s in sides():
        Q = spline([(.022, .0065, .0062, .0145, .2980), (.040, .0072, .0056, .0110, .3000), (.062, .0092, .0052, .0065, .2965), (.082, .0118, .0046, .0036, .2850), (.099, .0140, .0036, .0012, .2690)], 5)
        loft([[(s*(x+a*w), y+b*h*np.interp(y, [.03, .1], [0, .7]), z+b*h) for a, b in ((-1, -.9), (1, -.9), (1.05, .2), (.8, 1), (-.6, 1), (-1, .5))] for y, x, w, h, z in Q], st, soft=35)
    box(.0145, .0018, .016, (0, .0, .3010), 'silver#b9bec4', b=.0004)
    box(.0022, .020, .0030, (0, 0, .3125), 'wood~.5#c79a63', b=.0004)
    for s in sides():
        with at(s*.0152, 0, .297, (0, 0, s*90)):
            tube([(x, 0, z) for x, z in rrect(.017, .015, .003, 3)], .00055, 'silver#5d636b', 5, 0, True)
            text('16', .008, (0, .0002, -.0038), 'silver#5d636b', t=.0006)


@asset('tools', 'pickaxe-miner', TL, 'tool mining stone')
def _():
    handle([(0, 0, 0), (0, 0, .05), (0, 0, .16), (0, 0, .45), (0, 0, .72), (0, 0, .80), (0, 0, .865)], [.0215, .0235, .0190, .0180, .0195, .0225, .0245], 'wood~.5#a8743f', 22, 1.22)
    # leather wrap, laid as one spiral strap with a tied end
    for i in range(9):
        z = .085+.0195*i
        with at(0, 0, z, (0, 7, 0), (1, 1.2, 1)):
            lathe([(.0170, -.0100), (.0216-.0002*i, -.0092), (.0223-.0002*i, 0), (.0212-.0002*i, .0092), (.0170, .0100)], m='leather#4a2e1c', seg=22, soft=60)
    with at(0, -.010, 0):
        tube([(.010, -.016, .25), (.018, -.022, .235), (.016, -.024, .20), (.021, -.021, .17)], .0022, 'leather#6b4226', 6, 4, flat=1.8)
    # forged double head: a pick point one side, a flat chisel the other
    ir, ed_ = 'iron#6f7276', 'silver#c4c9ce'
    H = spline([(-.335, .0030, .0030, .735), (-.290, .0080, .0085, .765), (-.190, .0125, .0140, .806), (-.090, .0150, .0180, .828), (-.040, .0185, .0215, .835), (0, .0210, .0230, .836), (.040, .0185, .0215, .835), (.090, .0150, .0170, .828), (.190, .0180, .0115, .806), (.275, .0245, .0070, .772), (.318, .0290, .0030, .745)], 5)
    n = len(H)
    def sec(q, k=1.):
        x, w, h, z = q
        return [(x, a*w*k, z+b*h*k) for a, b in ((1, -.55), (1, .55), (.6, 1), (-.6, 1), (-1, .55), (-1, -.55), (-.6, -1), (.6, -1))]
    loft([sec(q) for q in H[4:-4]], ir, soft=32)
    loft([sec(q) for q in H[:5]], ed_, soft=32)
    loft([sec(q) for q in H[-5:]], ed_, soft=32)
    # eye: collar, langets, rivets and wedge
    with at(0, 0, .836):
        sculpt([slab((0, 0, 0), (.029, .036, .030), .011)], .01, .0045, 'iron#6f7276', [slab((0, 0, 0), (.0215, .0290, .06), .010, k=.004)], tol=.00025)
        for s in sides():
            extr([(-.010, -.012), (.010, -.012), (.007, -.115), (0, -.125), (-.007, -.115)], .0045, (0, s*.0272, 0), ir, b=.001)
            for z in (-.050, -.092):
                ball(.0050, (0, s*.0295, z), 'silver#b9bec4', s=(1, .6, 1), seg=12, rows=7)
        box(.0035, .040, .010, (0, 0, .026), 'wood~.5#c79a63', b=.0006)
        cyl(.0055, .003, (.007, .012, .029), ir, seg=12)
    # chips and scuffs from use
    rng = np.random.default_rng(3)
    for _ in range(9):
        z, a = rng.uniform(.33, .70), rng.uniform(0, TAU)
        r = float(np.interp(z, [.16, .45, .72], [.0175, .0165, .018]))
        ball(.0045, (r*math.cos(a)*.93, r*1.45*math.sin(a)*.93, z), 'wood~.5#8a5a30', s=(.5, .5, rng.uniform(2, 4)), rot=(0, 0, math.degrees(a)), seg=8, rows=6)


@asset('tools', 'shovel-garden', TL, 'tool digging spade')
def _():
    st, wd = 'silver#9aa1a8', 'wood~.5#b07a42'
    handle([(0, 0, .30), (0, 0, .55), (0, 0, .92), (0, 0, .985)], [.0165, .0160, .0165, .0190], wd, 20, 1.1)
    # steamed Y grip, cross bar and rivets
    for s in sides():
        tube([(s*.004, 0, .955), (s*.014, 0, 1.01), (s*.050, 0, 1.065), (s*.056, 0, 1.125)], [.0135, .0130, .0115, .0125], wd, 14, 5)
        cyl(.0145, .004, (s*.0685, 0, 1.125), 'silver#b9bec4', axis='x', seg=16)
    lathe([(0, -.066), (.0115, -.066), (.0145, -.045), (.0175, 0), (.0145, .045), (.0115, .066), (0, .066)], (0, 0, 1.125), wd, 22, axis='x', sm=3)
    for z in (.965, .985):
        lathe([(.0205, -.0035), (.0222, 0), (.0205, .0035)], (0, 0, z), 'silver#b9bec4', 26, sm=2)
    # pressed blade: dished, ribbed, treads rolled over, worn bright at the edge
    def half(z):
        return .099*(1-(1-min(1, (z+.002)/.165))**2.3)**.5*(1-.04*max(0, z-.12)/.16)
    def bl(u, v, o=0.):
        z = .292*v
        a = 2*u-1
        x = a*half(z)
        y = -.026*(1-a*a)*(.35+.65*v)+.016*abs(a)**3*v-.012*(1-v)**2
        y += -.0065*math.exp(-(a/.13)**2)*max(0, (v-.25)/.75)
        return x, y+o, z
    sheet(lambda u, v: bl(u, .135+.865*v), 26, 18, st, .0032)
    sheet(lambda u, v: bl(u, .135*v*v), 26, 14, 'silver#d0d5da', .0032)
    for s in sides():
        tube([bl(.5+s*k, 1.) for k in (.10, .25, .40, .49)], .0052, st, 10, 3, flat=1.5)
    # socket forged round the shaft, open seam at the back, two rivets
    lathe([(.0215, .20), (.0215, .0), (.0195, -.006), (.0150, -.006)][::-1], (0, -.004, .235), st, 28, soft=40)
    sculpt([cone((0, -.012, .16), (0, -.006, .25), .010, .0215), cone((0, -.006, .25), (0, -.004, .30), .0215, .0215)], .01, .005, st, tol=.0003)
    box(.0025, .004, .17, (0, .0170, .262), 'black', b=0)
    for z in (.345, .405):
        ball(.0060, (0, -.0250, z), 'silver#b9bec4', s=(1, .5, 1), seg=14, rows=8)
    # clods of earth on the blade
    rng = np.random.default_rng(5)
    sculpt([ell(np.add(bl(rng.uniform(.2, .8), rng.uniform(.03, .42)), (0, -.004, 0)), (rng.uniform(.010, .026), .006, rng.uniform(.010, .022))) for _ in range(9)], .012, .0045, 'soil', disp=lambda P: .0022*np.sin(P[..., 0]*420)*np.sin(P[..., 2]*390+1), tol=.0004)


@asset('tools', 'hand-saw', TL, 'tool carpenter wood')
def _():
    # taper-ground blade with raker-set teeth: alternate teeth lean left and right
    n = 62
    x0, x1 = -.010, .520
    top = lambda x: .128-(.128-.066)*(x-x0)/(x1-x0)
    for f in sides():
        X = np.linspace(x0, x1, 18)
        V = np.array([(x, f*.0007, z) for x in X for z in (.0265, top(x))])
        F = [t for i in range(17) for t in ((2*i, 2*i+2, 2*i+3), (2*i, 2*i+3, 2*i+1))]
        emit(V, F if f < 0 else np.array(F)[:, ::-1], 'silver#b9bec4', grain='x', soft=20)
    V, F = [], []
    p = (x1-x0)/n
    for i in range(n):
        a, k = x0+p*i, len(V)
        lean = .0011*(1 if i % 2 else -1)
        V += [(a, -.0007, .0265), (a+p, -.0007, .0265), (a+p, .0007, .0265), (a, .0007, .0265), (a+p*.82, lean, .0200)]
        F += [(k, k+4, k+1), (k+1, k+4, k+2), (k+2, k+4, k+3), (k+3, k+4, k)]
    emit(np.array(V), np.array(F)[:, ::-1], 'silver#d8dce0', soft=10)
    rod((x0, 0, top(x0)), (x1, 0, top(x1)), .0008, 'silver#b9bec4', seg=6)
    beam((x1, 0, .0265), (x1, 0, .066), .0014, .0014, 'silver#b9bec4', (1, 0, 0))
    # etched maker's mark
    for f in sides():
        with at(.225, f*.0008, .070, (0, 0, 0 if f < 0 else 180)):
            tube([(x, 0, z) for x, z in np.array(circ(.019, 28))*[1.7, 1]], .0004, 'gunmetal', 4, 0, True)
            text('OAKLEAF' if False else 'IVY', .012, (0, 0, -.005), 'gunmetal', t=.0004)
            for q in sides():
                tube([(q*.036, 0, 0), (q*.052, 0, .006), (q*.068, 0, -.002), (q*.080, 0, .002)], .0004, 'gunmetal', 4, 4)
    # carved closed handle: horns, wheat-carved cheek, brass medallion and bolts
    o = spline([(-.146, .018), (-.118, .010), (-.070, .014), (-.026, .018), (.014, .026), (.034, .052), (.030, .072), (.044, .094), (.038, .122), (.004, .138), (-.034, .146), (-.052, .158), (-.082, .156), (-.108, .160), (-.146, .166), (-.150, .146), (-.136, .120), (-.140, .078), (-.156, .046)], 5, True)
    h_ = spline([(-.106, .050), (-.070, .042), (-.044, .052), (-.040, .084), (-.048, .112), (-.076, .124), (-.104, .122), (-.110, .090)], 5, True)
    extr(o, .023, m='wood~.5#8a4a2c', holes=[h_], b=.0062)
    for f in sides():
        for i in range(4):
            tube([(.010+.006*i, f*.0117, .040+.012*i), (-.004+.005*i, f*.0121, .050+.013*i), (-.014+.004*i, f*.0117, .064+.013*i)], [.0004, .0013, .0004], 'wood~.5#4a2416', 5, 4)
        for x, z in ((-.018, .040), (.022, .060), (.020, .112)):
            lathe([(0, .0128), (.0046, .0128), (.0058, .0118), (.0058, .0100)][::-1], (x, 0, z), 'brass', 18, (90 if f < 0 else -90, 0, 0))
            with at(x, f*.01285, z, (0, 35, 0)):
                box(.0085, .0004, .0011, m='gunmetal', c=True, b=0)
        lathe([(0, .0132), (.0062, .0134), (.0086, .0142), (.0104, .0132), (.0110, .0100)][::-1], (.002, 0, .088), 'brass', 26, (90 if f < 0 else -90, 0, 0))
        extr(star(5, .0050, .0022), .0008, (.002, f*.0136, .088), 'bronze', b=0)


@asset('tools', 'wrench-adjustable', TL+' factory-automation', 'tool spanner mechanic')
def _():
    c, dk = 'silver#c2c8ce', 'silver#5d636b'
    # I-section handle with a recessed panel and hanging hole
    H = spline([(0, .0125), (.012, .0155), (.030, .0140), (.080, .0112), (.150, .0125), (.188, .0165)], 5)
    P = [(w, z) for z, w in H]+[(-w, z) for z, w in H[::-1]]
    carve(lambda: extr(P, .0100, m=c, holes=[circ(.0070, 22, 0, .017)], b=.0022),
          *[lambda f=f: extr(rrect(.0125, .118, .0060, 6, 0, .108), .0030, (0, f*.0050, 0), c, b=0) for f in sides()])
    for f in sides():
        extr(rrect(.0122, .1175, .0058, 6, 0, .108), .0004, (0, f*.00362, 0), 'paint#2a2e34', b=0)
        with at(0, f*.0040, .108, (0, 90 if f < 0 else -90, 0 if f < 0 else 180)):
            text('250 MM', .0072, (0, 0, -.0032), 'chrome', t=.0008)
    # head with fixed jaw, slot for the slide, and scale marks
    hd = spline([(-.0165, .182), (.0170, .182), (.0290, .200), (.0365, .222), (.0360, .240), (.0290, .2475)], 4)
    hd = np.vstack([hd, [(.0080, .2475), (-.0045, .2475), (-.0060, .252), (-.0060, .288), (-.0105, .2935)], spline([(-.0190, .2915), (-.0265, .278), (-.0312, .256), (-.0305, .230), (-.0245, .204)], 4)])
    carve(lambda: extr(hd, .0145, m=c, b=.0028), lambda: box(.0260, .030, .0135, (.0135, 0, .2195), c, c=True, b=.001), lambda: box(.052, .0052, .0085, (.020, 0, .2385), c, c=True))
    for i in range(9):
        for f in sides():
            box(.0004, .0004, .0050 if i % 4 == 0 else .0030, (-.0275+.0022*i, f*.00735, .2400), dk, b=0)
    # sliding jaw with a toothed rack, and the knurled worm
    with node('jaw', .0060, 0, .2475):
        extr(np.vstack([[(.0030, .0010), (.0300, .0010), (.0325, .0080)], spline([(.0310, .0220), (.0250, .0360), (.0150, .0430), (.0040, .0440)], 4), [(.0030, .0400)]]), .0140, m=c, b=.0024)
        box(.0330, .0046, .0130, (.0165, 0, -.0110), 'silver#b9bec4', b=.0008)
        for i in range(8):
            box(.0018, .0060, .0024, (.0030+.0040*i, 0, -.0125), 'silver#b9bec4', b=.0003)
    with node('screw', .0135, 0, .2195):
        cyl(.0052, .0205, m='silver#b9bec4', axis='x', seg=24)
        for i in range(6):
            lathe([(.0052, -.0014), (.0068, -.0006), (.0068, .0006), (.0052, .0014)], (-.0080+.0032*i, 0, 0), 'silver#b9bec4', 26, axis='x', soft=25)
        for i in ring(20, .0066, 0, 'x'):
            box(.019, .0006, .0007, m=dk, c=True, b=0)
    rod((-.004, 0, .2195), (.031, 0, .2195), .0020, dk)
    for f in sides():
        cyl(.0022, .0004, (.0285, f*.0074, .2195), dk, axis='y', seg=12)


@asset('tools', 'power-drill-cordless', TL, 'tool electric builder')
def _():
    c, k = 'plastic~.3#e0a81e', 'plastic~.3#24272b'
    Y = '#e0a81e'
    # moulded body: motor housing, handle and foot in one skin with rubber overmould
    pr = [cone((0, -.060, .222), (0, .050, .222), .0330, .0345, Y), ell((0, .066, .222), (.0335, .032, .0335), Y),
          cone((0, .020, .195), (0, .032, .075), .0205, .0190, Y), slab((0, .024, .066), (.030, .044, .012), .010, Y), slab((0, -.012, .190), (.017, .020, .020), .010, Y),
          paint(slab((0, .058, .130), (.03, .022, .080), .01, '#24272b', .004)), paint(slab((0, .090, .222), (.05, .022, .05), .01, '#24272b', .004))]
    ribs = lambda P: .0010*np.sin(P[..., 2]*2*math.pi/.0072)*np.clip((P[..., 1]-.036)/.006, 0, 1)*(P[..., 2] > .080)*(P[..., 2] < .175)
    sculpt(pr, .012, .0025, 'plastic~.3', disp=ribs, tol=.00005, blur=.0008)
    for s in sides():
        with at(s*.0325, -.002, .226, (0, 0, s*90)):
            extr(rrect(.072, .027, .009, 6), .0052, (0, 0, 0), k, b=.0010)
        for i in range(5):
            box(.0030, .0030, .020, (s*.0325, .036+.0075*i, .212), 'black', (0, 0, 0), b=.0004)
        with at(s*.0355, -.002, .226, (0, 0, s*90)):
            lettering('12V', .013, 'glow#f2efe6*.55', (0, -.0002, -.005))
        for y, z in ((-.045, .243), (-.045, .200), (.022, .150), (.030, .100), (.052, .243)):
            x = .0345 if z > .19 else .0205
            cyl(.0032, .002, (s*(x-.0035 if z > .19 else x-.0012), y, z), 'black', axis='x', seg=12)
            cyl(.0018, .003, (s*(x-.0035 if z > .19 else x-.0012), y, z), 'steel', axis='x', seg=6)
    rod((0, -.055, .2555), (0, .050, .2560), .0006, 'black', seg=5)
    # torque collar with numbers, gear ring, chuck with grip flutes and three jaws
    with at(0, -.092, .222, (90, 0, 0)):
        lathe([(.0310, -.004), (.0330, -.002), (.0330, .003), (.0310, .004)], m='black', seg=40)
        lathe([(.0300, .004), (.0318, .006), (.0318, .024), (.0300, .027), (0, .027)], m=k, seg=40, flute=(20, .035))
        for i in ring(10, .0319):
            box(.0006, .0016, .0055, (0, 0, .009), 'plastic#f2efe6', b=0)
        lathe([(.0240, .027), (.0255, .029), (.0255, .046), (.0235, .049), (.0215, .050), (.0215, .062), (.0130, .074), (.0100, .075), (.0075, .072), (0, .072)], m=k, seg=36, flute=(12, .03))
        lathe([(.0238, .0485), (.0244, .0500), (.0238, .0515)], m='steel', seg=36)
        for i in ring(3, .0052, 20):
            box(.0050, .0034, .013, (0, 0, .070), 'steel', b=.0005)
        with node('bit', 0, 0, .072):
            cyl(.0032, .032, m='steel', seg=18)
            m_ = 34
            for q in (0, math.pi):
                loft([[(.0032*math.cos(q+z_*13+a)*r_, .0032*math.sin(q+z_*13+a)*r_, .030+.055*z_) for a, r_ in ((-.75, .30), (-.6, 1), (0, 1.02), (.6, 1), (.75, .30))] for z_ in np.linspace(0, 1, m_)], 'steel', soft=40)
            lathe([(0, .0925), (.0030, .0845)][::-1], m='steel', seg=14)
    # trigger, direction switch, speed selector, work light
    sculpt([slab((0, -.0085, .160), (.0080, .0075, .0170), .006)], .004, .0026, 'plastic#c8302a', [cone((-.02, -.026, .160), (.02, -.026, .160), .013, .013, k=.004)], tol=.0002)
    box(.052, .009, .008, (0, .008, .183), 'black', b=.003)
    box(.020, .026, .006, (0, .010, .2545), 'black', b=.002)
    box(.012, .010, .007, (0, .006, .2560), 'plastic#c8302a', b=.002)
    ball(.0052, (0, -.034, .181), 'glow#eaf4ff*1.4', s=(1, .7, .8), seg=16)
    # battery pack with latch, gauge and rails
    with at(0, .024, 0):
        sculpt([slab((0, 0, .030), (.0385, .064, .0225), .009, '#24272b'), slab((0, .004, .053), (.031, .052, .006), .004, '#24272b')], .006, .0036, 'plastic~.3', tol=.00015)
        for s in sides():
            box(.0030, .096, .0100, (s*.0385, 0, .026), c, b=.0012)
            box(.0040, .022, .012, (s*.0388, -.032, .0385), 'plastic#c8302a', b=.0015)
            for i in range(3):
                box(.0010, .014, .0012, (s*.0410, -.032, .0405+.003*i), 'black', b=0)
        extr(rrect(.040, .013, .003, 3), .0012, (0, -.0642, .034), 'black', b=0)
        for i in range(4):
            box(.0058, .0010, .0052, (-.0132+.0088*i, -.0650, .0314), 'glow#4cff7a' if i < 3 else 'plastic#3a4a3a', b=0)
        text('5 AH', .0090, (0, -.0642, .0135), 'plastic#f2efe6', t=.0010)


@asset('tools', 'toolbox-red-open', TL, 'tool chest mechanic')
def _():
    r, st, ch, bk = 'paint#c4302a', 'silver#b9bec4', 'chrome', 'black'
    W, D, H = .46, .20, .155
    # folded steel body with rolled rim, pressed panel and feet
    for s in sides():
        box(W, .0030, H, (0, s*D/2, .006), r, b=.0010)
        box(.0030, D, H, (s*W/2, 0, .006), r, b=.0010)
        tube([(-W/2, s*D/2, .006+H), (W/2, s*D/2, .006+H)], .0032, r, 9, 0)
        tube([(s*W/2, -D/2, .006+H), (s*W/2, D/2, .006+H)], .0032, r, 9, 0)
        for y in sides():
            rod((s*W/2, y*D/2, .008), (s*W/2, y*D/2, .006+H), .0030, r, seg=9)
            cyl(.010, .008, (s*(W/2-.03), y*(D/2-.025), 0), 'rubber', seg=14)
        tube([(x, s*(D/2+.0012), z+.080) for x, z in rrect(.36, .085, .012, 4)], .0022, r, 7, 0, True)
        # side carry handles
        with at(s*W/2, 0, .105, (0, 0, s*90)):
            box(.105, .0025, .030, m='silver#b9bec4', c=True, b=.0008)
            tube([(-.040, -.004, .004), (-.040, -.020, -.004), (.040, -.020, -.004), (.040, -.004, .004)], .0034, ch, 9, 3)
    box(W, D, .003, (0, 0, .006), r)
    with at(0, -D/2-.0022, .078):
        extr(rrect(.115, .030, .006, 4), .0014, m='silver#b9bec4', b=.0004)
        text('WORKSHOP' if False else 'FIXIT', .017, (0, -.0008, -.0068), 'paint#c4302a', t=.0010)
    # lid propped open on stays: domed, ribbed inside, latches and top handle
    with node('lid', 0, D/2+.002, H+.010, (-66, 0, 0)):
        pr = [(-D-.004, 0), (-D-.004, .022), (-D+.035, .056), (-.035, .056), (0, .022), (0, 0)]
        wall_ = [(y*.985-.0015 if y else -.0030, z-.0030 if z else -.001) for y, z in pr]
        extr(pr+[(-.0030, 0), (-.0030, .0205), (-.0362, .0530), (-D+.0362, .0530), (-D-.0010, .0205), (-D-.0010, 0)], W, m=r, plane='yz', b=.0004)
        for s in sides():
            extr(pr, .0030, (s*(W/2-.0015), 0, 0), r, 'yz', b=.0008)
            rod((s*W/2, -D-.004, 0), (s*W/2, 0, 0), .0030, r, seg=9)
            with at(s*.135, -D-.0052, .006):
                box(.034, .0025, .032, (0, 0, 0), st, b=.0008)
                box(.026, .0050, .030, (0, -.002, -.022), ch, b=.0012)
                rod((-.015, -.003, .004), (.015, -.003, .004), .0024, st)
                for x in sides():
                    ball(.0024, (x*.011, -.0018, .025), st, seg=8, rows=5)
        rod((-W/2, -D-.004, 0), (W/2, -D-.004, 0), .0030, r, seg=9)
        for x in (-.055, .055):
            box(.024, .020, .010, (x, -D/2, .0555), st, b=.002)
        tube([(-.055, -D/2, .062), (-.055, -D/2, .088), (-.040, -D/2, .096), (.040, -D/2, .096), (.055, -D/2, .088), (.055, -D/2, .062)], .0040, ch, 10, 3)
        lathe([(0, -.036), (.0085, -.036), (.0095, -.030), (.0095, .030), (.0085, .036), (0, .036)], (0, -D/2, .096), bk, 20, axis='x', flute=(10, .05))
    for x in (-.15, 0, .15):
        lathe([(.0045, -.022), (.0045, .022)], (x, D/2+.004, H+.010), st, 12, axis='x')
        box(.044, .0022, .030, (x, D/2+.0030, H-.020), st, b=.0006)
    for s in sides():
        rod((s*(W/2-.012), .030, .125), (s*(W/2-.012), .150, .235), .0024, st)
    # cantilever tray with dividers
    with at(0, .012, .120):
        for s in sides():
            box(.425, .0022, .034, (0, s*.075, 0), bk, b=.0006)
            box(.0022, .150, .034, (s*.2115, 0, 0), bk, b=.0006)
        box(.425, .150, .0024, m='plastic#33373c')
        box(.0022, .150, .028, (.040, 0, 0), bk, b=.0005)
        box(.250, .0022, .028, (-.086, .020, 0), bk, b=.0005)
    z = .1235
    # screwdriver, combination spanner, pliers, sockets, tape and pencil
    with at(-.100, -.028, z+.0125, (0, 0, 4)):
        lathe([(0, -.098), (.0085, -.097), (.0115, -.090), (.0118, -.045), (.0095, -.030), (.0105, -.018), (.0080, -.010), (.0050, -.006), (0, -.006)], m='gloss#e0a81e', seg=24, axis='x', flute=(6, .10))
        lathe([(.0119, -.080), (.0121, -.078), (.0121, -.070), (.0119, -.068)], m=bk, seg=24, axis='x')
        rod((-.008, 0, 0), (.108, 0, 0), .0032, ch, seg=12)
        loft([[(x, a*w, b_*h) for a, b_ in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for x, w, h in ((.106, .0030, .0030), (.116, .0046, .0014), (.124, .0044, .0006))], ch)
    with at(-.085, .046, z+.0040, (0, 0, -3)):
        extr([(-.062, -.0052), (.058, -.0042), (.058, .0042), (-.062, .0052)], .0046, m=ch, plane='xy', b=.0012)
        extr(circ(.0125, 28, -.070, 0), .0076, m=ch, plane='xy', holes=[circ(.0078, 12, -.070, 0)], b=.0014)
        extr(np.vstack([arc(.0140, 38, 322, 24, .072, 0), [(.0790, -.0068), (.0690, -.0060), (.0660, 0), (.0690, .0060), (.0790, .0068)]]), .0070, m=ch, plane='xy', b=.0012)
    with at(.112, -.020, z+.0075, (0, 0, 24)):
        for s in sides():
            tube([(-.082, s*.0205, 0), (-.050, s*.0185, 0), (-.018, s*.0095, 0), (-.004, s*.0045, 0)], [.0058, .0066, .0056, .0050], 'gloss#2f6fb0', 14, 5)
            extr([(-.006, s*.0004), (-.004, s*.0105), (.010, s*.0100), (.046, s*.0036), (.046, s*.0006)], .0085, m='silver#5d636b', plane='xy', b=.0010)
            for i in range(7):
                box(.0010, .0030, .0088, (.024+.003*i, s*.0022, -.0044), st, b=0)
        cyl(.0062, .0110, (0, 0, -.0055), st, seg=18)
    for i, (rr, h_) in enumerate(((.0115, .024), (.0100, .024), (.0088, .023), (.0076, .022), (.0066, .022))):
        with at(.066+i*.0275, .062, z):
            lathe([(rr*.60, .001), (rr*.96, .0008), (rr, .002), (rr, h_*.45), (rr*.93, h_*.50), (rr*.93, h_-.001), (rr*.87, h_), (rr*.62, h_), (rr*.60, h_*.55), (0, h_*.55)], m=ch, seg=26)
    with at(.168, .018, z, (0, 0, -18)):
        sculpt([slab((0, 0, .0165), (.026, .0125, .0165), .008)], .004, .0030, 'gloss#e0a81e', tol=.0002) if False else extr(rrect(.050, .046, .014, 5, 0, .024), .026, (0, 0, 0), 'gloss#e0a81e', b=.004)
        for s in sides():
            cyl(.0150, .0015, (0, s*.0135, .025), bk, axis='y', seg=26)
        box(.030, .014, .0006, (.036, 0, .006), 'paint#f0d040', b=0)
        box(.0010, .016, .008, (.0510, 0, .001), st, b=0)
    with at(-.150, .088, z+.0035, (0, 0, 1)):
        cyl(.0034, .110, (.03, 0, 0), 'paint#c8302a', axis='x', seg=6)
        lathe([(.0034, 0), (.0008, .013), (0, .0150)], (.085, 0, 0), 'wood~.5#c79a63', 12, (0, 90, 0))


@asset('tools', 'watering-can-green', TL, 'garden plants')
def _():
    c = 'paint#3f8a5a'
    lathe([(0, .004), (.104, .004), (.110, 0), (.116, .003), (.1165, .009), (.114, .013), (.1125, .060), (.1115, .062), (.1115, .066), (.1125, .068), (.1080, .186), (.1100, .190), (.1110, .195), (.1085, .199), (.1050, .197), (.1045, .188), (.1085, .070), (.1090, .014), (0, .012)], m=c, seg=52, soft=45)
    cyl(.1055, .002, (0, 0, .146), 'liquid#7ab8d0', seg=44)
    # half cover over the filler, soldered seam
    P = [(.106*math.cos(a), .106*math.sin(a)) for a in np.linspace(math.pi, TAU, 22)]
    extr(P+[(.050, -.012), (0, .004), (-.050, -.012)], .0024, (0, 0, .197), c, 'xy', b=.0006)
    tube([(.105, -.004, .1995), (.050, -.012, .1995), (0, .004, .1995), (-.050, -.012, .1995), (-.105, -.004, .1995)], .0024, c, 8, 3)
    rod((0, .1130, .012), (0, .1090, .188), .0020, c, seg=8)
    # tapering spout with a collar and brace, brass rose with a pattern of holes
    A = [(0, -.092, .038), (0, -.150, .062), (0, -.235, .150), (0, -.318, .262)]
    tube(A, [.0300, .0240, .0165, .0125], c, 26, 6)
    with within(frame((0, -.112, .046), (1, 0, 0), (0, -.92, .38))):
        lathe([(.0335, -.006), (.0350, -.002), (.0320, .004), (.0275, .006)], m=c, seg=34, sm=2)
    d = np.array(A[3])-A[2]
    with within(frame((0, -.314, .257), (1, 0, 0), (0, -.72, .69))):
        lathe([(.0135, -.004), (.0150, 0), (.0150, .010), (.0170, .014), (.0420, .042), (.0450, .044), (.0450, .049), (.0425, .0505), (.0220, .0545), (0, .0560)], m='brass', seg=44, soft=40)
        k = 0
        for rr, n in ((0, 1), (.0085, 6), (.0170, 12), (.0255, 18), (.0340, 24)):
            for i in range(n):
                a = TAU*i/n+rr*30
                z = float(np.interp(rr, [0, .022, .0425], [.0560, .0545, .0505]))
                cyl(.0013, .0006, (rr*math.cos(a), rr*math.sin(a), z-.0001), 'black', seg=6)
    tube([(0, -.108, .186), (0, -.170, .200), (0, -.246, .176)], .0046, c, 12, 4)
    # carrying hoop and rear handle, rolled strap with rivet plates
    tube([(0, -.075, .200), (0, -.066, .262), (0, .000, .300), (0, .066, .262), (0, .075, .200)] if False else [(-.098, .012, .190), (-.088, .010, .262), (0, .006, .312), (.088, .010, .262), (.098, .012, .190)], .0056, c, 14, 7, flat=1.5)
    lathe([(0, -.038), (.0085, -.038), (.0105, -.030), (.0112, 0), (.0105, .030), (.0085, .038), (0, .038)], (0, .006, .3115), 'wood~.5#a8743f', 24, axis='x', sm=2)
    tube([(0, .106, .178), (0, .158, .180), (0, .186, .130), (0, .160, .066), (0, .110, .044)], [.0062, .0068, .0072, .0066, .0060], c, 14, 7, flat=1.7)
    for s in sides():
        with at(s*.1085, .012, .180, (0, 0, s*90)):
            box(.030, .0022, .026, m=c, c=True, b=.0010)
            for x in sides():
                ball(.0026, (x*.0095, -.0014, 0), 'brass', s=(1, .6, 1), seg=10, rows=6)
    for zz, y in ((.178, .1095), (.044, .1135)):
        with at(0, y, zz):
            box(.034, .0022, .024, m=c, c=True, b=.0010)
            for x in sides():
                ball(.0026, (x*.0120, .0014, 0), 'brass', s=(1, .6, 1), seg=10, rows=6)
    # painted daisy
    for s in sides():
        with at(s*.1104, -.012, .112, (0, 0, s*84)):
            for i in ring(9, .0150, 0, 'y'):
                ball(.0088, (0, 0, 0), 'paint#f2efe4', s=(.42, .08, 1), seg=10, rows=8)
            ball(.0070, (0, -.0008, 0), 'paint#e0a81e', s=(1, .22, 1), seg=14, rows=7)


@asset('tools', 'fishing-rod-reel', TL+' fishing', 'angling')
def _():
    ck, bl, ch = 'wood~.5#c79a63', 'gloss#22344f', 'chrome'
    with at(0, 0, .11, (-62, 0, 0)):
        # split cork grip, reel seat, tapered blank with wrapped guides
        lathe([(0, -.115), (.0125, -.114), (.0150, -.105), (.0150, -.092), (.0128, -.088)], m='black', seg=26, sm=2)
        for i in range(9):
            z = -.088+.0155*i
            lathe([(.0118, z), (.0131, z+.0012), (.0133, z+.0077), (.0131, z+.0143), (.0118, z+.0155)], m=('wood~.5#c79a63', 'wood~.5#bf9059', 'wood~.5#d0a56e')[i % 3], seg=26, soft=50)
        lathe([(.0125, .051), (.0142, .053), (.0142, .058), (.0105, .062), (.0105, .150), (.0145, .154), (.0145, .176), (.0110, .182), (0, .182)], m='gunmetal', seg=28, soft=30)
        for i in range(12):
            torus(.0107, .0008, (0, 0, .118+.0026*i), 'steel', seg=22, seg2=5)
        for i in range(6):
            z = .182+.0125*i
            r0, r1 = .0132-.0008*i, .0132-.0008*(i+1)
            lathe([(r0*.93, z), (r0, z+.001), (r1+.0004, z+.0115), (r1*.93, z+.0125)], m=('wood~.5#c79a63', 'wood~.5#bf9059')[i % 2], seg=26, soft=50)
        lathe([(.0072, .257), (.0088, .259), (.0080, .266), (.0062, .270)], m='gold', seg=24)
        bend = lambda z: -.062*max(0, (z-.35)/1.55)**2.4
        Z = np.r_[.255, np.linspace(.35, 1.90, 14)]
        tube([(0, bend(z), z) for z in Z], np.interp(Z, [.25, 1.0, 1.9], [.0062, .0040, .0014]), bl, 16, 0)
        lathe([(.0052, 1.02), (.0056, 1.022), (.0056, 1.055), (.0046, 1.058)], (0, bend(1.04), 0), 'gunmetal', 18)
        G = []
        for z, r in ((.46, .0165), (.72, .0125), (1.00, .0095), (1.27, .0072), (1.52, .0056), (1.74, .0044), (1.90, .0036)):
            rb = float(np.interp(z, [.25, 1.0, 1.9], [.0062, .0040, .0014]))
            y = bend(z)
            c0 = y-rb-r-.004
            G.append((0, c0, z))
            torus(r, .0011, (0, c0, z), ch, seg=26, seg2=6)
            torus(r*.93, .0008, (0, c0, z), 'gloss#2a6a8a', seg=26, seg2=5)
            for s in sides():
                tube([(s*r*.8, c0+r*.55, z), (s*rb*.7, y-rb*.7, z-.012)], .0009, ch, 6, 0)
            if z < 1.89:
                tube([(0, c0+r, z), (0, y-rb, z+.014)], .0009, ch, 6, 0)
                for q in (-.012, .014):
                    lathe([(rb*.8, -.009), (rb*1.34, -.006), (rb*1.34, .006), (rb*.8, .009)], (0, y, z+q), 'gloss#a8302a', 16)
                    for e in (-.0068, .0068):
                        torus(rb*1.32, .0005, (0, y, z+q+e), 'gold', seg=16, seg2=4)
        # spinning reel: foot, gear body, bail, spool and crank
        with at(0, -.012, .105):
            box(.013, .004, .070, (0, -.001, -.035), 'gunmetal', b=.0015)
            sculpt([cone((0, -.004, 0), (0, -.040, -.004), .0050, .0058, '#2a2d32'), slab((0, -.056, -.006), (.0165, .0170, .0220), .012, '#2a2d32'), cone((0, -.060, .008), (0, -.060, .026), .0150, .0125, '#2a2d32'), cone((0, -.052, -.020), (0, -.046, -.034), .010, .006, '#c8a04a')], .010, .0028, 'gloss', tol=.0002, blur=.002)
            lathe([(.0135, .024), (.0245, .028), (.0262, .032), (.0262, .036), (.0240, .038), (0, .038)], (0, -.060, 0), 'gunmetal', 36)
            with node('spool', 0, -.060, .038):
                lathe([(0, 0), (.0225, 0), (.0235, .0015), (.0225, .003), (.0180, .004)], m='gold', seg=36)
                lathe([(.0205, .004), (.0212, .006), (.0212, .021), (.0205, .023)], m='gloss#d8e4c8', seg=36)
                for i in range(8):
                    torus(.0212, .0009, (0, 0, .0060+.0021*i), 'gloss#e8f0d8', seg=30, seg2=4)
                lathe([(.0180, .0235), (.0232, .025), (.0238, .027), (.0225, .029), (.0130, .030), (.0125, .034), (.0100, .036), (0, .036)], m='gold', seg=36)
                for i in ring(8, .0105):
                    box(.0020, .0032, .005, (0, 0, .032), 'black', b=.0005)
            for s in sides():
                beam((s*.0245, -.060, .034), (s*.0290, -.060, .062), .0040, .0090, 'gunmetal', (0, 1, 0))
                joint(.0055, .005, (s*.0300, -.060, .062), 'gunmetal', n=0)
            tube([(-.0300, -.060, .062), (-.0285, -.082, .070), (0, -.0975, .074), (.0285, -.082, .070), (.0300, -.060, .062)], .0012, ch, 9, 6)
            with node('crank', .0165, -.056, -.006):
                lathe([(0, 0), (.0080, 0), (.0075, .006), (.0045, .008), (.0040, .018), (0, .018)], m=ch, seg=22, rot=(0, 90, 0))
                tube([(.016, 0, 0), (.022, 0, -.006), (.022, 0, -.044), (.026, 0, -.050)], [.0040, .0032, .0026, .0030], ch, 10, 4, flat=1.6)
                lathe([(0, 0), (.0050, .001), (.0080, .010), (.0075, .018), (.0045, .024), (0, .025)], (.026, 0, -.050), 'wood~.5#7a4a2a', 22, (0, 90, 0), sm=2)
        # line through every guide
        tube([(0, -.0935, .182)]+G, .00045, 'gloss#e8f0d8', 4, 0)
        tip = S.stack[-1] @ np.array([0, G[-1][1], 1.90, 1.])
    t = (np.linalg.inv(S.stack[-1]) @ tip)[:3]
    e = np.array([t[0], t[1]+.012, .44])
    tube([t, (t+e)/2+[0, .003, 0], e+[0, 0, .055]], .00045, 'gloss#e8f0d8', 4, 4)
    # float, shot, hook and worm
    with at(*e):
        P = [(0, -.022), (.0022, -.021), (.0060, -.010), (.0125, .004), (.0130, .012), (.0085, .024), (.0024, .032), (.0020, .055), (0, .056)]
        prof = spline(P, 4)
        for z0, z1, m_ in ((-.03, .006, 'gloss#f4f1ea'), (.006, .0105, 'black'), (.0105, .034, 'gloss#d8302a'), (.034, .06, 'gloss#e8a020')):
            zz = np.unique(np.r_[max(z0, -.022), prof[(prof[:, 1] > z0) & (prof[:, 1] < z1), 1], min(z1, .056)])
            lathe([(max(0, float(np.interp(z, prof[:, 1], prof[:, 0]))), z) for z in zz], m=m_, seg=26)
        rod((0, 0, -.022), (0, .001, -.120), .00045, 'gloss#e8f0d8', seg=4)
        for z in (-.050, -.062, -.074):
            ball(.0028, (0, 0, z), 'gunmetal', seg=12, rows=8)
        with at(0, .001, -.120):
            torus(.0018, .0006, axis='x', m='steel', seg=14, seg2=5)
            tube([(0, 0, -.002), (0, 0, -.018), (0, .003, -.026), (0, .009, -.028), (0, .0135, -.023), (0, .0135, -.017)], [.0008, .0008, .0008, .0008, .0007, .0001], 'steel', 8, 6)
            tube([(0, .0005, -.010), (.002, -.001, -.018), (-.001, .003, -.0275), (.001, .012, -.026), (-.004, .017, -.030), (.002, .021, -.038), (-.003, .020, -.046)], [.0010, .0019, .0021, .0021, .0020, .0018, .0006], 'gloss#b0605a', 9, 6)


@asset('tools', 'axe-woodcutter-stump', TL, 'tool chopping lumber')
def _():
    rng = np.random.default_rng(11)
    # stump: flaring roots, furrowed bark, sawn top with rings and a radial check
    n, m_ = 64, 16
    ph = rng.uniform(0, TAU, 6)
    def rad(a, z):
        root = sum(max(0, math.cos(a-p))**14 for p in (0.3, 1.6, 2.7, 3.9, 5.2))
        return .245+.016*math.sin(2*a+ph[0])+.010*math.sin(3*a+ph[1])+(.040+.120*root)*max(0, 1-z/.20)**2.2+.012*max(0, (z-.30)/.09)*0
    def bark(u, v):
        a, z = u*TAU, .385*v
        g = abs(math.sin(a*13+1.5*math.sin(z*14+ph[2])+math.sin(a*3)))**.6*.016+.006*math.sin(a*29+z*30)
        r = rad(a, z)+g-.010
        return r*math.cos(a), r*math.sin(a), z+.004*math.sin(a*5)*v
    sheet(bark, n*2, m_, 'bark#6a5038', 0)
    rim = [bark(i/(2*n), 1) for i in range(2*n)]
    # wood face in rings, painted by growth bands
    K = np.r_[0, np.linspace(.12, .93, 8), 1]
    for i in range(len(K)-1):
        k0, k1 = K[i], K[i+1]
        V = [(x*k*.985, y*k*.985, .386+.003*math.sin(j*.9)*k-(.010 if k == 1 else 0)) for k in (k0, k1) for j, (x, y, z) in enumerate(rim[::2])]
        F = [f for j in range(n) for f in ((j, n+j, n+(j+1) % n), (j, n+(j+1) % n, (j+1) % n))]
        emit(np.array(V), [f for f in F if k0 > 0 or f != 0], 'wood~.5#d8b07a' if i < len(K)-2 else 'wood~.5#9a6a3c', soft=60)
        if 0 < i < len(K)-1:
            tube([(x*k0*.985, y*k0*.985, .3868+.003*math.sin(j*.9)*k0) for j, (x, y, z) in enumerate(rim[::2])], .0016, 'wood~.5#8a5a30', 4, 0, True)
    for a, l in ((.8, .21), (2.9, .15), (4.6, .19)):
        q = [(l*t*math.cos(a+.12*math.sin(t*9)), l*t*math.sin(a+.12*math.sin(t*9)), .3885) for t in np.linspace(.08, 1, 7)]
        tube(q, [.0008, .0030, .0036, .0030, .0036, .0030, .0010], 'wood~.5#4a2e1a', 5, 0, flat=1.0)
    # moss, bracket fungus, ivy-free roots
    grow = []
    for i in range(26):
        a = 1.7+.115*i+rng.uniform(-.1, .1)
        z = rng.uniform(.0, .26)*(1-.6*abs(i-13)/13)
        r = rad(a, z)-.004
        k = rng.uniform(.6, 1.15)
        grow.append(ell((r*math.cos(a), r*math.sin(a), z), (.058*k, .058*k, .040*k)))
    sculpt(grow, .035, .0075, 'moss', [slab((0, 0, -1.0), (9, 9, 1), .001)], disp=lambda P: (.006*waves(P.reshape(-1, 3), 38, 3)+.004*waves(P.reshape(-1, 3), 90, 5)).reshape(P.shape[:-1]), tol=.0012,
           shade=lambda P: np.array([blend('#4a6426', '#9ab04a', float(np.clip(.4+.5*q, 0, 1))) for q in waves(P, 30, 8)]))
    for a, z, s_ in ((5.75, .20, .060), (5.95, .255, .045), (5.60, .285, .036)):
        r = rad(a, z)-.004
        with at(r*math.cos(a), r*math.sin(a), z, (0, 0, math.degrees(a)-90)):
            P = [(0, 0), (s_*.75, -.006), (s_, .004), (s_*.92, .012), (s_*.5, .020), (0, .024)]
            for i, (p0, p1) in enumerate(zip(P[:-1], P[1:])):
                A_ = np.linspace(0, math.pi, 13)
                G = np.array([[(p[0]*math.cos(t), p[0]*math.sin(t)*.85, p[1]) for t in A_] for p in (p0, p1)]).reshape(-1, 3)
                emit(G, [f for j in range(12) for f in ((j, j+1, 14+j), (j, 14+j, 13+j))], ('gloss#efe2c4', 'gloss#f2e8d2', 'gloss#c8823c', 'gloss#a85f2c', 'gloss#7a4422')[i], soft=60)
    # axe bitten into the top
    with at(.035, -.01, .375, (0, 32, 0)):
        st, ed_ = 'iron#5a5e64', 'silver#c8cdd2'
        top_, y_ = .118, 0
        # head cross-sections run from poll to bit, edge down in the wood
        sec = lambda z, w, h: [(a*h, b*w, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        HZ = spline([(.128, .0185, .032), (.100, .0190, .031), (.070, .0165, .033), (.035, .0110, .044), (.005, .0062, .058), (-.022, .0036, .070)], 5)
        loft([[(a*h, b*w, z) for a, b in ((-1, -.8), (-.8, -1), (.8, -1), (1, -.8), (1, .8), (.8, 1), (-.8, 1), (-1, .8))] for z, w, h in HZ[::-1]], st, soft=30)
        loft([[(a*h, b*w, z) for a, b in ((-1, -.8), (-.8, -1), (.8, -1), (1, -.8), (1, .8), (.8, 1), (-.8, 1), (-1, .8))] for z, w, h in ((-.060, .0004, .080), (-.040, .0022, .076), (-.022, .0037, .0702))], ed_, soft=20)
        # curved hickory handle through the eye with a fawn's-foot end
        handle([(-.048, 0, .098), (.03, 0, .100), (.14, 0, .108), (.30, 0, .096), (.46, 0, .088), (.58, 0, .104), (.625, 0, .092)], [.0135, .0135, .0118, .0112, .0125, .0145, .0170], 'wood~.5#b88448', 20, 1.0)
        box(.004, .022, .020, (-.0475, 0, .088), 'wood~.5#c79a63', b=.001)
        for i in range(6):
            with at(.435+.0135*i, 0, .0885+.0011*i, (0, 90, 0)):
                lathe([(.0095, -.0066), (.0146, -.0055), (.0150, 0), (.0146, .0055), (.0095, .0066)], m='leather#4a2e1c', seg=20)
    # split logs and chips
    def log(R, L, a0, a1):
        A_ = np.linspace(a0, a1, 12)
        G = np.array([[(x, (R+.004*math.sin(t*9+x*20))*math.cos(t), (R+.004*math.sin(t*9+x*20))*math.sin(t)) for t in A_] for x in np.linspace(-L/2, L/2, 5)])
        emit(G.reshape(-1, 3), [f for i in range(4) for j in range(11) for f in ((i*12+j, (i+1)*12+j, (i+1)*12+j+1), (i*12+j, (i+1)*12+j+1, i*12+j+1))][::1], 'bark#6a5038')
        P = np.vstack([[(0, 0)], [(R*.955*math.cos(t), R*.955*math.sin(t)) for t in A_]])
        extr(P, L-.002, m='wood~.5#d8b07a', plane='yz', b=.002)
        for s in sides():
            for q in (.45, .7):
                tube([(s*L/2, R*q*math.cos(t), R*q*math.sin(t)) for t in A_], .0010, 'wood~.5#8a5a30', 4, 0)
    for x, y, z, r_, a0, a1 in ((-.50, -.20, .004, 24, .10, 1.95), (-.44, .02, .004, -14, .05, 1.75), (.40, -.32, .004, 62, .2, 2.1)):
        with at(x, y, z, (0, 0, r_)):
            with at(rot=(-math.degrees(a0), 0, 0)):
                log(.135, .40, a0, a1)
    for i in range(22):
        a, r = rng.uniform(0, TAU), rng.uniform(.36, .58)
        with at(r*math.cos(a), r*math.sin(a), .006, (rng.uniform(-14, 14), rng.uniform(-14, 14), rng.uniform(0, 360))):
            w, l = rng.uniform(.010, .022), rng.uniform(.022, .05)
            hull([(-l, -w*.6, 0), (l*.8, -w, 0), (l, w*.5, .002), (-l*.7, w, 0), (-l*.5, 0, .007), (l*.6, .1*w, .006)], 'wood~.5#e0bd8a' if i % 3 else 'wood~.5#c79a63')
