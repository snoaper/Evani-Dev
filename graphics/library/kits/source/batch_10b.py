"""Batch 10: wasteland and household and shop."""
from parts10 import *  # noqa: F401,F403


# ---- wasteland
PA = 'extraction-shooter survival-crafting open-world-rpg'


@asset('buildings', 'scrap-barricade-gate', PA+' tower-defense', 'post apocalypse wall junk', 29000)
def _():
    for s in sides():
        # steel posts and patched iron
        for x, h in ((.74, 3.05), (1.75, 2.75), (2.95, 2.6)):
            for q in sides():
                box(.12, .018, h, (s*x, .12+q*.055, 0), 'rust', b=.003)
            box(.016, .1, h, (s*x, .12, 0), 'rust', b=0)
            box(.24, .3, .02, (s*x, .12, 0), 'rust', b=.004)
            for a in sides():
                for b in sides():
                    bolt((s*x+a*.09, .12+b*.11, .02), (0, 0, 1), .016, 'iron')
        cs = ('#5f7478', '#8a5a34', '#4f6a72', '#7a7a70') if s > 0 else ('#7c5a3e', '#5c7076', '#6e7a5a', '#8a4a32')
        for i in range(4):
            corrugated(.72, (2.25, 2.5, 2.1, 2.35)[i]+.1*s, (s*(1.0+i*.56), .03-.03*(i % 2), .02), cs[i], 8, (.45, .8, .5, .65)[i], (rand(-2, 2), rand(-3, 3), 0), seed=i+5*(s > 0), torn=.09, d=.022)
        for z0, z1 in ((.62, .5), (1.72, 1.9)):
            beam((s*.68, -.07, z0), (s*3.05, -.08, z1), .035, .17, 'driftwood', (0, 0, 1))
            for x in (.8, 1.55, 2.3, 2.95):
                z = z0+(z1-z0)*(x-.68)/2.37
                for d in (-.04, .04):
                    bolt((s*x, -.1, z+d), r=.014, m='iron')
        for x in (1.2, 2.45):       # raking shores behind
            beam((s*x, .14, 1.9), (s*x, 1.35, .05), .11, .11, 'driftwood', (1, 0, 0))
            box(.3, .22, .07, (s*x, 1.35, 0), 'driftwood', b=.01)
        # tyres, sandbags
        for k, (x, y, z, tilt) in enumerate(((1.45, -.42, .1, 0), (2.1, -.46, .1, 0), (1.62, -.44, .31, 4))):
            with at(s*x, y, z, (tilt, 90, 0)):
                tyre(.33, .2, .19, kind='road', seg=40, lugs=9)
        for x, z, a in ((2.72, 0, 4), (3.05, .0, -6), (2.88, .14, 2)):
            bag(.46, .27, .15, (s*x, -.36, z), rot=(0, 0, a))
        # spikes and razor wire
        for i in range(6):
            x = s*(.95+i*.38)
            tube([(x, -.02, 2.0), (x+s*.03, -.3, 2.42), (x+s*.05, -.46, 2.75)], [.024, .02, .001], 'rust#6a5a50', 8, 3)
            torus(.03, .008, (x, -.03, 2.0), 'iron', seg=12, seg2=6)
        t = np.linspace(0, 1, 110)
        P = np.c_[s*(.7+2.35*t), .06+.15*np.cos(t*TAU*9), 2.82-.15*t+.15*np.sin(t*TAU*9)]
        tube(P, .006, 'steel#7d7a76', 5, 0)
        for i in range(2, 108, 3):
            d = unit(P[i]-[P[i, 0], .06, 2.82-.15*t[i]])
            mm = unit(P[i+1]-P[i])
            tube([P[i]-mm*.028+d*.012, P[i], P[i]+mm*.028+d*.012], [.0015, .007, .0015], 'steel#7d7a76', 4, 0)
    # old signs and a car door
    with at(1.85, -.13, 1.15, (0, 7, 0)):
        extr(circ(.27, 8, start=22.5), .012, (0, 0, 0), 'enamel#a82a22', b=.002)
        weather(S.parts[-1], '#a82a22', .42, .06, seed=9)
        text('STOP', .13, (0, -.012, -.065), 'white', t=.006)
        for z in (-.2, .2):
            bolt((0, -.006, z), r=.012, m='iron')
    with at(-1.9, -.12, 1.05, (0, -5, 0)):
        o = spline([(-.42, -.3), (.36, -.3), (.42, -.1), (.42, .1), (-.42, .1)], 3, True)
        weather(extr(o, .06, m='enamel', b=.02), '#3f6a80', .5, .09, seed=4)
        tube([(-.4, 0, .1), (-.26, 0, .42), (.38, 0, .42), (.4, 0, .1)], .022, 'rust', 9, 0)
        box(.15, .03, .03, (.26, -.04, .0), 'chrome', b=.008)
        box(.7, .012, .035, (0, -.034, -.14), 'black', b=.004)
    # gate leaf
    with node('gate', -.62, 0, .1, (0, 0, -24)):
        for x in (.03, 1.2):
            pipe(.032, .024, 2.12, (x, 0, 0), 'rust', 16)
        for z in (.03, 1.02, 2.09):
            rod((.03, 0, z), (1.2, 0, z), .028, 'rust', seg=14)
        for i in range(-9, 13):       # diamond mesh
            for q in sides():
                a, b = A((.06+i*.105, .012*q, .06)), A((.06+i*.105+q*2.0, .012*q, 2.06))
                lo_, hi_ = sorted(((.06-a[0])/(b[0]-a[0]), (1.17-a[0])/(b[0]-a[0])))
                u0, u1 = max(0, lo_), min(1, hi_)
                if u1-u0 > .02:
                    rod(a+(b-a)*u0, a+(b-a)*u1, .0045, 'rust#6d5a4c', seg=4)
        with at(.62, -.045, 1.45, (0, 4, 0)):
            weather(box(.86, .014, .5, m='enamel', c=True, b=.003), '#c9a227', .4, .07, seed=3)
            text('KEEP', .14, (0, -.012, .035), 'black', t=.006)
            text('OUT', .14, (0, -.012, -.185), 'black', t=.006)
            for x in sides():
                for z in sides():
                    bolt((x*.39, -.007, z*.21), r=.011, m='iron')
        for z in (.35, 1.75):
            for q in sides():
                cyl(.03, .09, (-.02, 0, z+q*.055), 'iron', c=True, seg=14)
        box(.09, .1, .16, (1.2, -.03, .95), 'iron', b=.01)
        torus(.045, .011, (1.2, -.09, .93), 'steel', axis='y', seg=18, seg2=7)
        box(.09, .035, .08, (1.2, -.09, .84), 'brass', b=.01)
        chain((1.2, -.08, 1.05), (.75, -.05, .95), .06, .008, 'iron', .12)
    # head beam with skull, lanterns and rags
    beam((-.95, .06, 2.92), (.95, .06, 3.0), .14, .24, 'driftwood', (0, 0, 1))
    for x in (-.74, .74):
        for d in (-.05, .05):
            bolt((x+d, -.015, 2.96), r=.018, m='iron')
        twist([(x-.09, -.02, 2.83), (x, -.05, 2.98), (x+.09, -.02, 3.1), (x, .14, 3.12), (x-.09, .15, 2.95)], .013)
    skull((0, -.05, 3.27), 1.6)
    for s in sides():
        tube([(s*.09, .02, 3.33), (s*.24, .0, 3.36), (s*.36, -.04, 3.48), (s*.34, -.08, 3.6)], [.034, .03, .02, .001], 'bone#c4b698', 12, 5)
        rod((s*.45, -.01, 2.86), (s*.45, -.09, 2.86), .008, 'iron')
        with at(s*.45, -.1, 2.6):
            cyl(.06, .02, m='iron', seg=16); cyl(.048, .13, (0, 0, .02), 'glow#ffb050*1.4', seg=14)
            lathe([(.066, 0), (.05, .03), (.015, .05), (0, .05)], (0, 0, .15), 'iron', 16)
            for k in range(4):
                rod(polar(.054, k*TAU/4, .01), polar(.054, k*TAU/4, .16), .004, 'iron', seg=5)
            torus(.03, .004, (0, 0, .22), 'iron', axis='y', seg=14, seg2=5)
    rubble(14, 6.2, 1.2, .05, .16, ('stone#6d6a64', 'concrete#8a8880', 'rust'), (0, -.3, 0))


@asset('tools', 'gas-mask-respirator', PA+' military-fps', 'post apocalypse filter wearable')
def _():
    k, gm = 'rubber#33372f', 'gunmetal'
    V = sdf([((0, .02, .205), None, (.092, .1, .125)), ((0, -.045, .125), None, (.07, .062, .07)), ((0, -.085, .12), (0, -.112, .108), .045, .037), ((0, -.02, .085), None, (.055, .06, .04)),
             ((0, -.09, .19), (0, -.075, .27), .012, .02)]
            + [((s*.044, -.064, .212), (s*.046, -.082, .212), .042, .04) for s in sides()]
            + [((s*.045, -.075, .1), (s*.068, -.1, .082), .036, .034) for s in sides()], .014, 62, k,
            cuts=[((0, .1, .16), None, (.075, .11, .15))])
    # sealing lip round the open back
    tube([(.088*math.cos(a), .045+.012*math.cos(a)**2, .185+.128*math.sin(a)) for a in np.linspace(0, TAU, 29)[:-1]], .0075, 'rubber#4a4f44', 10, 2, True)
    for s in sides():
        with aim((s*.0465, -.108, .213), (s*.3, -1, .05)):
            lathe([(.03, -.02), (.0425, -.018), (.0435, -.004), (.041, .001), (.041, .006), (.0375, .009), (.034, .009), (.032, .004), (.03, -.006)], m=gm, seg=44)
            lathe([(.0335, .002), (.024, .006), (.012, .0082), (0, .0088)], m='gem#b8862c', seg=36, soft=80)
            for i in range(6):
                screw(polar(.0378, i*TAU/6+.3, .0085), (0, 0, 1), .0024, 'steel')
        with aim((s*.073, -.108, .078), (s*.72, -.78, -.22)):
            lathe([(.03, -.012), (.0325, -.006), (.0325, .004), (0, .004)], m=gm, seg=36)
            lathe([(0, .004), (.0385, .004), (.041, .008), (.041, .014), (.039, .016), (.039, .019), (.041, .021), (.041, .027), (.039, .029), (.039, .032), (.041, .034), (.041, .044), (.038, .048), (.033, .0485), (.032, .046), (0, .046)], m='enamel#5b6a48', seg=52)
            for r, n in ((.008, 5), (.017, 10), (.026, 15)):
                for i in range(n):
                    cyl(.0022, .0008, tuple(polar(r, i*TAU/n, .0458)), 'black', seg=6, b=0)
            for i in range(20):
                box(.0025, .0025, .008, tuple(polar(.0408, i*TAU/20, .035)), 'enamel#5b6a48', (0, 0, math.degrees(i*TAU/20)), b=0)
        # harness: buckles and double straps to a back pad
        for z, dz in ((.262, .012), (.17, .0)):
            x0 = .1 if z < .2 else .084
            with aim((s*(x0-.004), .0, z), (s, -.1, 0)):
                extr(rrect(.02, .028, .004, 3), .0035, m='steel', plane='xy', b=.0008, holes=[rrect(.011, .008, .002, 2, y=.007), rrect(.011, .008, .002, 2, y=-.007)])
                box(.018, .02, .004, (.012*-s, 0, .003), k, b=.001)
            tube([(s*x0, .002, z), (s*(x0+.006), .045, z+dz), (s*(x0-.018), .1, z+dz*1.5), (s*.03, .142, z+.012)], .003, 'rubber#1f211d', 8, 6, flat=3.)
    tube([(0, -.03, .327), (0, .02, .345), (0, .085, .318), (0, .137, .25)], .003, 'rubber#1f211d', 8, 6, flat=3.)
    with at(0, .143, .218, (90, 0, 0)):
        extr(spline([(-.034, -.045), (.034, -.045), (.04, 0), (.03, .045), (-.03, .045), (-.04, 0)], 4, True), .006, m='leather#4a3626', plane='xy', b=.002)
    # voice diaphragm and outlet valve
    with aim((0, -.142, .113), (0, -1, -.12)):
        lathe([(.02, -.02), (.03, -.012), (.031, .0), (.029, .004), (.026, .004), (.025, .001), (0, .001)], m=gm, seg=40)
        for i in range(-3, 4):
            box(.0026, 2*math.sqrt(.0225**2-(i*.0062)**2), .002, (i*.0062, 0, .001), 'steel', b=0)
        torus(.0235, .0014, (0, 0, .0025), 'steel', seg=32, seg2=5)
    with aim((0, -.095, .072), (0, -.6, -.8)):
        lathe([(.02, -.01), (.021, .004), (.018, .008), (0, .009)], m='rubber', seg=26)
    for s in sides():
        tube([(s*.012, -.095, .165), (s*.02, -.098, .15), (s*.034, -.09, .142)], .004, k, 8, 4)
    for i in range(3):
        tube([(-.034+.008*i, -.0755+.001*i, .272+.011*i), (0, -.0835+.004*i, .279+.011*i), (.034-.008*i, -.0755+.001*i, .272+.011*i)], .0022, k, 6, 4)


@asset('vehicles', 'scrap-buggy-armoured', PA+' vehicular-combat rally-and-off-road', 'post apocalypse car spikes')
def _():
    r, st, gm = 'rust#6d5548', 'steel#8d8f92', 'gunmetal'
    for s in sides():
        for y, R, w in ((-1.45, .42, .3), (1.25, .5, .38)):
            n = 'wheel_'+('f' if y < 0 else 'b')+('l' if s > 0 else 'r')
            with node(n, s*.99, y, R):
                tyre(R, w, R*.55, kind='mud', seg=40, lugs=17)
                alloy(R*.54, w*.85, s, 'iron#5a5450', 6, False, 6, r, disc=False)
                if y > 0:
                    for i in range(6):
                        with aim((s*w*.4, R*.4*math.cos(i*TAU/6), R*.4*math.sin(i*TAU/6)), (s, 0, 0)):
                            tube([(0, 0, 0), (0, 0, .16)], [.022, .001], st, 8, 0)
            # arms, dampers
            rod((s*.4, y-.2, .5), (s*.86, y, R), .028, st)
            rod((s*.4, y+.2, .5), (s*.86, y, R), .028, st)
            coil((s*.46, y+.05, 1.02), (s*.76, y+.02, R+.1), .062, .013, 6, 'gloss#b83020')
            rod((s*.46, y+.05, 1.06), (s*.78, y+.02, R+.04), .024, 'chrome')
    # ladder chassis and floor
    for s in sides():
        tube([(s*.42, -1.95, .55), (s*.45, -1, .48), (s*.5, 0, .44), (s*.45, .9, .5), (s*.42, 1.75, .62)], .05, r, 12, 4)
    for y in (-1.8, -1.0, 0, .8, 1.65):
        rod((-.46, y, .5), (.46, y, .5), .035, r)
    box(1.1, 1.9, .03, (0, -.2, .5), gm, b=.004)
    # patched bodywork: separate plates with rivets
    pl = [('#8a4428', [(-.62, -.8, 1.02), (.62, -.8, 1.02), (.5, -1.95, .84), (-.5, -1.95, .84)], .5), ('#54636a', [(-.52, -1.97, .84), (.52, -1.97, .84), (.6, -2.02, .5), (-.6, -2.02, .5)], .55)]
    for s in sides():
        pl += [('#8a4428' if s > 0 else '#6b7558', [(s*.52, -1.95, .84), (s*.64, -.8, 1.02), (s*.66, -.8, .5), (s*.62, -1.95, .5)], .5),
               ('#54636a' if s > 0 else '#8a4428', [(s*.67, -.76, 1.0), (s*.7, .55, .98), (s*.7, .55, .44), (s*.67, -.76, .44)], .6)]
    for i, (c, q, amt) in enumerate(pl):
        q = A(q)
        nrm = unit(np.cross(q[1]-q[0], q[3]-q[0]))
        if nrm @ (q.mean(0)-A((0, -.6, .7))) < 0:
            nrm = -nrm
        weather(hull(np.vstack([q, q+nrm*.014]), 'enamel'), c, amt, .12, seed=i+3)
        for a, b in zip(q, np.roll(q, -1, 0)):
            u, w = unit(q.mean(0)-a), unit(q.mean(0)-b)
            rivet_line(a+u*.055+nrm*.013, b+w*.055+nrm*.013, 5, nrm, .013, st)
    for i in range(7):       # bonnet louvres
        for s in sides():
            with at(s*.26, -1.72+.1*i, .885+.0156*i*1.0, (9, 0, 0)):
                box(.26, .035, .022, m='black', b=.006)
    extr([(0, 0), (.16, 0), (.1, .13), (.04, .15)], .3, (0, -1.35, .92), gm, 'yz', b=.015)
    box(.24, .02, .08, (0, -1.345, .955), 'black', b=0)
    # hand-painted fangs
    for i in range(7):
        x = -.42+.14*i
        extr([(-.055, 0), (.055, 0), (0, -.12)], .006, (x, -2.035+.0, .8), 'white', rot=(-6, 0, 0), b=0)
        if i < 6:
            extr([(-.045, 0), (.045, 0), (0, .1)], .006, (x+.07, -2.055, .55), 'white', rot=(-6, 0, 0), b=0)
    # cage
    for s in sides():
        tube([(s*.6, -.78, 1.0), (s*.56, -.42, 1.72), (s*.55, -.3, 1.79), (s*.55, .42, 1.82), (s*.57, .56, 1.76), (s*.58, 1.0, 1.05), (s*.45, 1.6, .66)], .034, r, 12, 5)
        rod((s*.56, -.36, 1.77), (s*.66, .5, 1.0), .022, r)
        tube([(s*.36, 1.35, .8), (s*.52, 1.6, .85), (s*.6, 1.85, .95), (s*.6, 1.95, 1.35)], .05, 'chrome', 14, 5)
        torus(.052, .009, (s*.6, 1.95, 1.35), st, seg=20, seg2=6)
        for i in range(3):
            clamp((s*(.4+.07*i), 1.43+.1*i, .82+.015*i), (.7, .9, .1), .052, st)
        for i in range(5):       # side spikes on a rail
            tube([(s*.7, -.62+.27*i, .74), (s*.98, -.68+.27*i, .82)], [.035, .001], st, 9, 0)
            torus(.04, .01, (s*.72, -.625+.27*i, .745), 'iron', axis='x', seg=14, seg2=6)
        lamp((s*.4, -2.1, .69), (0, -1, 0), .1, gm)
        for a in (-.05, .05):
            rod((s*.4+a, -2.13, .59), (s*.4+a, -2.13, .79), .006, 'iron', seg=6)
        rod((s*.4, -2.02, .69), (s*.4, -2.06, .69), .03, gm)
    for y, z in ((-.36, 1.76), (.44, 1.82), (.06, 1.81)):
        rod((-.55, y, z), (.55, y, z), .03, r)
    for x in np.linspace(-.44, .44, 7):
        rod((x, -.36, 1.77), (x, .44, 1.83), .01, 'iron', seg=6)
        rod((x*1.1, -.77, 1.03), (x, -.38, 1.74), .01, 'iron', seg=6)
    for q in (.33, .66):
        rod((-.58, -.77+.4*q, 1.03+.72*q), (.58, -.77+.4*q, 1.03+.72*q), .01, 'iron', seg=6)
    # ram bar with blades
    tube([(-.85, -2.02, .55), (-.7, -2.22, .5), (.7, -2.22, .5), (.85, -2.02, .55)], .055, r, 12, 0)
    for i in range(7):
        x = -.72+.24*i
        extr([(-.07, 0), (.07, 0), (0, .4)], .02, (x, -2.25, .5), st, 'xy', rot=(0, 0, 180), b=.006)
    # V8
    box(.42, .74, .36, (0, 1.18, .62), 'iron#4d4f52', b=.03)
    for s in sides():
        with at(s*.17, 1.18, .96, (0, s*38, 0)):
            rbox(.18, .7, .12, m=st, r=.03)
            for i in range(6):
                box(.12, .02, .02, (0, -.25+.1*i, .115), st, b=.005)
            for i in range(4):
                tube([(s*.09, -.24+.16*i, .03), (s*.2, -.24+.16*i, .0), (s*.23, -.2+.16*i, -.12)], .027, 'rust', 10, 4)
                tube([(s*.05, -.2+.14*i, .13), (s*.02, -.2+.13*i, .19), (-s*.06, -.05+.03*i, .2)], .007, 'gloss#c83020', 6, 4)
    lathe([(0, 0), (.12, 0), (.12, .05), (.2, .07), (.21, .09), (.21, .16), (.2, .18), (.03, .2), (.02, .22), (0, .22)], (0, 1.12, 1.03), 'chrome', 36)
    with at(0, 1.62, .78):
        cyl(.3, .02, m=gm, axis='y', c=True, seg=30)
        for i in range(6):
            with at(rot=(0, 60*i, 0)):
                box(.09, .012, .24, (0, .03, .04), 'black', (0, 0, 24), b=.003)
    # cockpit
    cushion(.46, .46, .13, (0, .1, .62), 'leather#4a3226', tufts=(3, 3))
    with at(0, .36, .95, (78, 0, 0)):
        cushion(.46, .6, .13, m='leather#4a3226', tufts=(3, 4))
    torus(.16, .015, (0, -.33, 1.08), 'black', rot=(58, 0, 0), seg=36, seg2=9)
    for a in (90, 210, 330):
        b = math.radians(a)
        rod((0, -.33, 1.08), A((0, -.33, 1.08))+rotm((58, 0, 0)) @ polar(.155, b), .008, st)
    rod((0, -.33, 1.08), (0, -.75, .85), .018, st)
    gauge((-.2, -.72, 1.09), (0, 1, .35), .055, 'chrome'); gauge((.2, -.72, 1.09), (0, 1, .35), .055, 'chrome')
    rod((.28, -.05, .55), (.3, -.1, .85), .012, st); skull((.3, -.105, .9), .36)
    # roof gun
    with node('turret', 0, .06, 1.84):
        cyl(.13, .05, m=gm, seg=26)
        box(.05, .2, .16, (.09, 0, .05), gm, b=.01); box(.05, .2, .16, (-.09, 0, .05), gm, b=.01)
        box(.13, .5, .15, (0, .05, .13), gm, b=.012)
        for s in sides():
            with at(s*.036, 0, .22):
                pipe(.02, .012, .85, (0, -.6, 0), 'darksteel', 14, axis='y')
                for i in range(9):
                    torus(.024, .005, (0, -.3-.045*i, 0), 'darksteel', axis='y', seg=14, seg2=5)
                lathe([(.02, 0), (.032, .03), (.032, .09), (.02, .1)], (0, -1.02, 0), 'darksteel', 14, rot=(90, 0, 0))
        box(.18, .16, .2, (.17, .1, .08), 'enamel#5b6a48', b=.01)
        for i in range(6):
            cyl(.009, .07, (.1-.02*i, .08, .3-.004*i*i), 'brass', axis='y', c=True, seg=8)
        for s in sides():
            rod((s*.05, .3, .2), (s*.07, .42, .19), .012, 'black')
    tube([(.52, .5, 1.75), (.53, .55, 2.4), (.56, .62, 2.95)], [.009, .006, .004], st, 6, 4)
    sheet(lambda u, v: (.56+.5*u, .61+.06*math.sin(u*7)*u, 2.9-.32*v*(1-.35*u)-.05*u+.02*math.sin(u*23)*(v > .5)), 20, 8, 'cloth#8e2a20', .006)
    # stowage: jerrycan, spare, rope
    with at(-.36, 1.62, .98):
        rbox(.16, .32, .4, m='enamel#8a3a24', r=.03)
        for s in sides():
            for q in sides():
                beam((s*.082, -.11, .2+q*.13), (s*.082, .11, .2-q*.13), .03, .012, 'enamel#8a3a24', (s, 0, 0))
        cyl(.03, .05, (0, -.09, .39), 'iron', seg=14)


@asset('city', 'burning-barrel-fire', PA+' open-world-crime-sandbox', 'street oil drum flame warmth')
def _():
    def prof(r):
        return [(0, .02), (r-.015, .02), (r-.01, 0), (r, 0), (r+.002, .02), (r-.004, .03), (r-.004, .27), (r+.012, .285), (r+.012, .3), (r-.004, .315), (r-.004, .57), (r+.012, .585), (r+.012, .6), (r-.004, .615), (r-.004, .86), (r+.004, .872), (r+.004, .885), (r-.006, .89), (r-.012, .88), (r-.014, .55), (0, .53)]
    weather(lathe(prof(.29), m='enamel', seg=72), '#4a6068', .78, .06, seed=6, f=4)
    # punched air holes with torn lips and embers behind
    for k in range(3):
        for i in range(9):
            a = i*TAU/9+k*.35
            z = .1+.075*k
            with aim(polar(.2865, a, z), (math.cos(a), math.sin(a), 0), 20*i):
                extr(star(5, .024, .013, 10*i), .004, m='glow#ff5a14*1.7', plane='xy', b=0)
                for j in range(5):
                    b = j*TAU/5+.3
                    with at(*polar(.021, b), rot=(0, 0, math.degrees(b))):
                        hull([(0, -.009, 0), (0, .009, 0), (.002, 0, -.004), (.012, 0, .014)], 'rust#4a2a1c')
    cyl(.27, .02, (0, 0, .62), 'glow#ff4a0c*1.1', seg=26, b=0)
    for i in range(26):
        a, q = i*2.4, .24*math.sqrt(i/26)
        rock(.075, .06, .05, (q*math.cos(a), q*math.sin(a), .625), 'stone#1a1614' if i % 3 else 'glow#ff7a20*1.5', sub=1)
    for i in range(7):
        a = i*TAU/7
        log(polar(.2, a, .62), polar(-.14, a+rand(-.5, .5), 1.02+rand(-.08, .1)), .028, charred=True)
    flame(.95, .24, (0, 0, .62), 6); flame(.6, .16, (.05, .03, .63), 5); fire(.42, .2, (0, 0, .64), 7, 3)
    # what people left round it
    for i, (x, y, a) in enumerate(((.62, .12, 18), (.64, .3, 8), (.6, .2, 60))):
        with at(x, y, .001+.066*(i == 2), (0, 0, a)):
            box(.21, .1, .065, m='brick#8a5a48', b=.006)
    for i in range(4):
        log((.46, -.34+i*.1, .045+.075*(i == 3)), (.92, -.38+i*.1-.15*(i == 3), .045+.075*(i == 3)), .042)
    for x, y, a, c in ((-.42, -.3, 0, '#8a2f28'), (-.5, -.12, 70, '#5a6a72')):
        with at(x, y, .034 if a else 0, (90 if a else 0, 0, a)):
            lathe([(0, 0), (.028, 0), (.033, .006), (.033, .1), (.028, .108), (.03, .11), (.0, .108)], m='steel', seg=26)
            weather(lathe([(.0333, .012), (.034, .012), (.034, .096), (.0333, .096)], m='enamel', seg=26), c, .35, m='paper')
    rubble(16, 1.4, 1.2, .015, .05, ('stone#5d5a55', 'brick#8a5a48'), (.1, 0, 0))


@asset('buildings', 'ruined-building-corner', PA+' tactical-fps', 'post apocalypse rubble destroyed', 31500)
def _():
    c, b = 'concrete#a29e94', 'brick#8a5a4a'
    paint(sheet(lambda u, v: (-2.25+4.5*u, -2.25+4.5*v, .121+.02*math.sin(u*13)*math.sin(v*11)), 20, 20, 'concrete', 0), lambda p: ramp(.5+.5*waves(p, 2.2, 3), '#6f6c64', '#9a968c'))
    box(4.5, 4.5, .1, m='concrete#7d7a72', b=.02)
    wins = ((1.05, 1.0), (-.45, 1.0), (1.05, 3.55))

    def wall(sd, mir):
        """Brick outline with a stepped, broken top; x runs from the free end to the corner."""
        H = lambda t: np.interp(t, [0, .12, .3, .45, .6, .72, .86, 1], [1.0, 1.9, 2.65, 3.0, 5.1, 5.3, 5.5, 5.9])
        top = [(x-2.05, z) for x, z in ragged(4.05, H, .22, sd, .7)]
        o = A([(-2.05, 0), (2.0, 0)]+top[::-1])
        hs = [archway(.86, 1.43, 10)+[x, z] if i != 1 or not mir else rrect(.86, 1.43, .001, 1, x, z+.7) for i, (x, z) in enumerate(wins)]
        extr(o, .3, (0, 0, 0), b, b=0, holes=hs)
        # surviving plaster inside, cracked back from the edges
        g = np.random.default_rng(sd)
        pl = [(-1.3, .25), (1.8, .25), (1.8, 2.78), (.9, 2.74), (.45, 2.74), (.13, 2.45), (.1, 1.5), (.06, .92), (-1.0, .9), (-1.3, .65)]
        extr(spline(pl, 2, True)+g.normal(0, .02, (20, 2)), .035, (0, -.16, 0), 'plaster#9fae9c' if mir else 'plaster#b8a98a', b=0, holes=[rrect(1.0, 1.55, .02, 2, x, z+.7) for x, z in wins[:1]])
        extr(spline([(1.2, 3.1), (1.8, 3.1), (1.8, 4.7), (1.62, 4.55), (1.5, 4.2), (1.3, 3.9)], 2, True)+g.normal(0, .015, (12, 2)), .035, (0, -.16, 0), 'plaster#a88f78', b=0)
        for i, (x, z) in enumerate(wins):
            box(1.08, .46, .09, (x, 0, z-.094), c, b=.015)
            if i < 2:
                surround(.82, 1.4, .13, .37, 'stone#8f897c', (x, .019, z+.007), 7, 10)
            # splintered sashes and glass teeth
            if i != 2:
                for s in sides():
                    box(.045, .06, 1.0, (x+s*.385, .02, z), 'driftwood', b=.006)
                box(.8, .06, .045, (x, .02, z), 'driftwood', b=.006)
                beam((x-.02, .02, z), (x+.06, .02, z+.62), .04, .04, 'driftwood', (0, 1, 0))
                beam((x-.38, .02, z+.66), (x+.06, .02, z+.6), .04, .04, 'driftwood', (0, 1, 0))
                for k in range(6):
                    u = x-.33+.13*k
                    hull([(u, .02, z+.03), (u+.12, .02, z+.03), (u+rand(.0, .1), .02, z+rand(.12, .4)), (u+.05, .024, z+.05)], 'glass#c8dcd8')
        # loose bricks along the break
        for x, z in top[::3]:
            if x < 1.8:
                box(.21, .1, .07, (x+rand(-.05, .05), rand(-.08, .08), z), pick('brick#9a6450', 'brick#7a4c3e'), (0, rand(-4, 4), rand(-30, 30)), b=.006)
    with at(0, 1.95, .1):
        wall(3, False)
    with at(1.95, 0, .1, (0, 0, -90)):
        with at(s=(-1, 1, 1)):
            wall(8, True)
    # upper floor slab torn open to its reinforcement
    fl = A([(1.8, 1.8), (-.5, 1.8), (-.35, 1.45), (.0, 1.3), (-.05, .95), (.3, .8), (.55, .45), (.5, .1), (.9, -.1), (1.05, -.5), (1.45, -.7), (1.8, -1.1)])
    extr(fl[::-1], .2, (0, 0, 2.82), c, 'xy', b=.02)
    extr(fl[::-1]*.97+[.05, .05], .03, (0, 0, 3.02), 'driftwood', 'xy', b=0)
    e = path(np.c_[fl[2:-1], 0*fl[2:-1, 0]], 17, 0)
    for i, p in enumerate(e):
        o = unit(A((p[0]-1.7, p[1]-1.7, 0)))
        tube([p-o*.1+[0, 0, 2.9], p+o*.18+[0, 0, 2.9+rand(-.02, .04)], p+o*rand(.3, .55)+[rand(-.08, .08), rand(-.08, .08), 2.9-rand(.05, .4)]], .013, 'rust', 6, 4)
    for x in (.2, 1.0):
        beam((x, 1.8, 2.72), (x, .95-.5*x, 2.72), .12, .18, 'rust', (0, 0, 1))
    # what fell
    heap = lambda x, y: .75*math.exp(-((x-1.0)**2+(y-1.0)**2)/.9)+.25*math.exp(-((x+.5)**2+(y-.9)**2)/.5)
    for i in range(70):
        k = .55*(.11/.55)**(i/69)
        x, y = 1.45-abs(S.rng.normal(0, 1.1)), 1.45-abs(S.rng.normal(0, 1.1))
        if min(x, y) < -2:
            continue
        z = .1+heap(x, y)*rand(.5, 1)-k*.15
        if i % 3 == 0:
            box(.21, .1, .07, (x, y, z), pick('brick#9a6450', 'brick#7a4c3e'), (rand(-40, 40), rand(-40, 40), rand(0, 360)), b=.006)
        else:
            rock(k*rand(.9, 1.4), k, k*rand(.4, .7), (x, y, z), pick(c, 'concrete#8a8880', 'concrete#b0aca0'), (rand(-20, 20), rand(-20, 20), rand(0, 360)), sub=1 if k < .3 else 2, cuts=10)
    blob(1.0, (.95, .95, .12), 'soil#7a6a58', (1.25, 1.25, .62), n=.16, freq=3, sub=3)
    beam((-1.45, -.7, .16), (1.1, 1.0, 1.75), .16, .18, 'driftwood')
    beam((-.9, 1.3, .2), (.9, .2, .85), .12, .14, 'driftwood')
    # radiator, pipe, hanging lamp, creeper
    with at(-.45, 1.62, .3):
        for i in range(9):
            rbox(.055, .1, .5, (-.27+.0675*i, 0, 0), 'enamel#c8c0ac', r=.022)
        for z in (.05, .43):
            rod((-.3, 0, z), (.3, 0, z), .018, 'enamel#c8c0ac')
    tube([(1.6, 1.68, .1), (1.6, 1.68, 2.8)], .04, 'rust', 10, 0)
    tube([(1.0, .6, 2.82), (1.02, .6, 2.5), (.98, .62, 2.2)], .006, 'black', 5, 4)
    lathe([(.03, .1), (.05, .07), (.17, 0), (.16, 0), (.04, .07), (0, .08)], (.98, .62, 2.1), 'enamel#3f5a4c', 26)
    vines = []
    for x0, y0, dx, dy in ((-2.0, 1.78, 1, 0), (1.78, -2.0, 0, 1)):
        for k in range(3):
            P = path([(x0+dx*.2*k, y0+dy*.2*k, .1), (x0+dx*(.35+.3*k), y0+dy*(.35+.3*k), .8), (x0+dx*(.45+.5*k), y0+dy*(.45+.5*k), 1.5+.35*k)], 22)
            tube(P, .012, 'bark', 5, 0)
            for p in P[2:]:
                for _ in range(3):
                    vines.append((p, (rand(-1, 1)-dy*.6, rand(-1, 1)-dx*.6, rand(-.3, 1)), (-dy, -dx, .4), rand(.09, .16), .09, .3, .05))
    blades(vines, cols=('#2f4a20', '#7a9a44'), nu=3)
    for x, y in ((-1.9, 1.5), (-1.8, -1.6), (1.6, -1.9), (-.6, -1.8), (.4, -1.2), (-1.3, .2)):
        tuft(16, .34, .02, .12, at_=(x, y, .1))


@asset('scifi', 'radiation-barrels-leaking', PA+' survival-horror', 'toxic waste hazard')
def _():
    G = 'glow#7aff1e*.9'

    def drum(p, r, c, sd, lid=True):
        with at(*p, r):
            q = lathe([(0, .025), (.262, .025), (.266, .004), (.274, 0), (.282, .004), (.284, .02), (.28, .03), (.28, .27), (.293, .283), (.293, .297), (.28, .31), (.28, .555), (.293, .568), (.293, .582), (.28, .595), (.28, .84), (.284, .85), (.284, .866), (.276, .873), (.268, .868), (.265, .85), (0, .85)], m='enamel', seg=68)
            weather(q, c, .42, .06, seed=sd, f=5)
            for a, k in ((.6, .035), (2.9, .022)):
                with at(*polar(.19, a, .85)):
                    lathe([(0, 0), (k*1.2, 0), (k*1.2, .006), (k, .01), (k, .02), (0, .02)], m='steel', seg=22)
                    box(k*1.5, k*.3, .008, (0, 0, .018), 'steel', b=.002)
            # hazard label: trefoil, bands and small print
            for th, z0, z1, m in ((.95, .335, .53, 'paper#e8c020'),):
                sheet(lambda u, v: (.2822*math.sin((u-.5)*th), -.2822*math.cos((u-.5)*th), z0+(z1-z0)*v), 24, 3, m, .0012)
            f = .2846
            for a0 in (90, 210, 330):
                for k in range(6):
                    b0, b1 = math.radians(a0-30+10*k), math.radians(a0-20+10*k)
                    P = [(.02*math.cos(b0), .02*math.sin(b0)), (.074*math.cos(b0), .074*math.sin(b0)), (.074*math.cos(b1), .074*math.sin(b1)), (.02*math.cos(b1), .02*math.sin(b1))]
                    V = [(f*math.sin(x/f), -f*math.cos(x/f), .433+y) for x, y in P]
                    emit(V, [(0, 1, 2), (0, 2, 3)], 'black')
            e = circ(.0125, 12)
            emit([(f*math.sin(x/f), -f*math.cos(x/f), .433+y) for x, y in e], [(0, i, i+1) for i in range(1, 11)], 'black')
            for z in (.345, .52):
                sheet(lambda u, v: (f*math.sin((u-.5)*.9), -f*math.cos((u-.5)*.9), z+.006*v-.003), 20, 1, 'black', 0)
    drum((-.32, .12, 0), (0, 0, -8), '#d6a216', 1)
    drum((.34, .2, 0), (0, 0, 14), '#d6a216', 2)
    drum((.05, -.47, .2845), (0, 90, -28), '#c08a14', 3)
    # split seam pouring sludge, with strings and a spreading pool
    for x0, w, L in ((-.05, .05, .62), (.07, .032, .4), (-.13, .024, .3)):
        a = x0/.28
        P = path([(-.32+.23*math.sin(a-.14), .12-.23*math.cos(a-.14), .862), (-.32+.286*math.sin(a-.14), .12-.286*math.cos(a-.14), .855), (-.32+.291*math.sin(a-.12), .12-.291*math.cos(a-.12), .855-L*.5), (-.32+.291*math.sin(a-.14), .12-.291*math.cos(a-.14), .855-L)], 26)
        sweep(P, lambda t, q, w=w: w*.5*np.interp(t, [0, .1, .5, .85, .95, 1], [.9, 1, .55, .5, .8, .1])*(1+.12*np.sin(t*21)), G, 10, up=(1, .2, 0), flat=.45)
    tube([(.42, -.72, .3), (.45, -.76, .2), (.455, -.775, .02)], [.024, .016, .04], G, 12, 5)
    with aim((.385, -.655, .31), (.86, -.5, 0)):
        extr(star(7, .05, .026), .004, m='black', plane='xy', b=0)
    pool = A(spline([(.3, -1.0), (.62, -1.08), (.92, -.9), (.95, -.62), (.72, -.42), (.58, -.56), (.42, -.62), (.26, -.78)], 7, True))
    R = [np.c_[pool.mean(0)+(pool-pool.mean(0))*k, np.full(len(pool), z)] for k, z in ((1, 0), (1.0, .006), (.97, .013), (.9, .0165), (.0, .017))]
    loft(R, G, soft=80)
    for i in range(14):
        a, q = i*2.4, .24*math.sqrt(i/14)
        r = rand(.012, .038)
        ball(r, (.63+q*math.cos(a), -.76+q*.85*math.sin(a), .014), G if i % 3 else 'glow#c0ff6a*1.2', s=(1, 1, .75), seg=14, rows=8, lo=0)
    lathe([(0, 0), (.12, 0), (.11, .01), (0, .013)], (-.38, -.24, 0), G, 26, flute=(5, .12))
    # corroded grit
    rubble(18, 1.6, 1.4, .012, .05, ('stone#5d5a55', 'rust'), (.05, -.2, 0))


@asset('tools', 'water-purifier-makeshift', PA, 'post apocalypse filter still')
def _():
    for i in range(4):
        box(1.3+rand(-.04, .04), .142, .035, (rand(-.02, .02), -.225+.15*i, .705), 'driftwood', (0, 0, rand(-.6, .6)), b=.006, grain='x')
        if i < 3:
            box(1.12, .138, .025, (0, -.15+.15*i, .22), 'driftwood', b=.005, grain='x')
    for s in sides():
        for q in sides():
            rod((s*.56, q*.23, 0), (s*.55, q*.21, .7), .022, 'rust', seg=14)
            cyl(.03, .03, (s*.56, q*.23, 0), 'rubber', seg=14)
            bolt((s*.55, q*.21, .742), (0, 0, 1), .012, 'iron')
            twist([(s*.53, q*.19, .26), (s*.585, q*.19, .24), (s*.585, q*.25, .25), (s*.53, q*.25, .235), (s*.53, q*.19, .25)], .009)
        beam((s*.555, -.2, .22), (s*.555, .2, .22), .03, .04, 'rust')
        beam((s*.55, -.2, .05), (s*.55, .2, .2), .02, .03, 'rust')
    # raw water carboy: ribbed blue bottle, inverted labels, murky fill
    with at(-.4, .0, .741):
        rib = [(0, .004), (.12, 0), (.142, .012)]
        for z in (.06, .13, .2, .27, .34):
            rib += [(.146, z-.02), (.146, z+.014), (.138, z+.022), (.138, z+.03)]
        rib += [(.146, .39), (.13, .44), (.08, .485), (.042, .505), (.04, .55), (.036, .55), (.034, .51), (0, .5)]
        lathe(rib, m='glass#7ab8e0', seg=44)
        lathe([(0, .008), (.13, .008), (.134, .03), (.134, .29), (0, .292)], m='liquid#6e5f34', seg=40)
        for i in range(9):
            blob(.012, (*polar(rand(.02, .11), rand(0, 6))[:2], .018), 'soil', n=.3, sub=1)
        lathe([(0, 0), (.046, 0), (.048, .005), (.048, .03), (.044, .034), (0, .034)], (0, 0, .535), 'plastic#2a5f9a', 28)
        sheet(lambda u, v: (.1475*math.sin((u-.5)*.95), -.1475*math.cos((u-.5)*.95), .15+.13*v), 16, 2, 'paper#c8482e', .001)
        text('RAW', .042, (0, -.151, .195), 'white', t=.003)
    # three-stage filter: upturned bottles in an iron stand
    with at(.03, 0, .741):
        for a in (.5, 2.6, 4.7):
            tube([polar(.15, a, 0), polar(.14, a, .3), polar(.122, a, .56)], .009, 'rust', 8, 3)
        for z, r in ((.3, .13), (.56, .122)):
            torus(r, .007, (0, 0, z), 'rust', seg=36, seg2=7)
        lathe([(.018, .15), (.02, .2), (.05, .235), (.105, .29), (.112, .32), (.112, .7), (.108, .705), (.105, .7), (.106, .32), (.046, .24), (.014, .2), (.013, .15)], m='glass#d8e8e8', seg=40)
        z = .26
        for m, h, r0, r1 in (('stone#8a8478', .055, .07, .102), ('sand#c8a868', .085, .103, .1035), ('black', .075, .1035, .1035), ('sand#e0cc9a', .06, .1035, .1035), ('cloth#d8d0bc', .02, .1035, .1035)):
            lathe([(0, z), (r0, z), (r1, z+h*.6), (r1, z+h), (0, z+h+.004)], m=m, seg=34)
            z += h
        cyl(.1035, .08, (0, 0, z+.004), 'liquid#8a7a48', seg=32)
        for i in range(12):
            a, q = i*2.4, .085*math.sqrt(i/12)
            blob(.018, (q*math.cos(a), q*math.sin(a), .265), 'stone#77726a', n=.3, sub=1)
        lathe([(.02, 0), (.024, .004), (.024, .02), (.018, .024), (.018, .04), (0, .04)], (0, 0, .125), 'brass', 18)
    # clean flask on a burner tripod
    with at(.43, 0, .741):
        lathe([(0, .002), (.105, 0), (.12, .012), (.122, .03), (.05, .2), (.034, .225), (.032, .28), (.038, .288), (.036, .292), (.028, .288), (.028, .225), (.112, .03), (0, .01)], m='glass', seg=44)
        lathe([(0, .012), (.106, .012), (.112, .03), (.084, .1), (0, .1)], m='liquid#4aa8d8', seg=40)
        cyl(.03, .035, (0, 0, .27), 'rubber#6a3424', seg=18)
    # pipework
    tube([(-.4, 0, 1.29), (-.4, 0, 1.5), (-.34, 0, 1.56), (-.05, 0, 1.56), (.03, 0, 1.5), (.03, 0, 1.4)], .0115, 'copper', 14, 0)
    for p, d in (((-.4, 0, 1.36), (0, 0, 1)), ((-.2, 0, 1.56), (1, 0, 0)), ((.03, 0, 1.45), (0, 0, 1))):
        fitting(p, d, .0115)
    handwheel((-.2, -.05, 1.56), (0, -1, 0), .04, stem=.035)
    t = np.linspace(0, 1, 70)
    tube(np.c_[.03+.2*t+.0*t, .035*np.sin(t*TAU*5), .85+.035*np.cos(t*TAU*5)-.0*t], .008, 'copper', 8, 0)
    tube([(.03, 0, .87), (.03, .02, .85), (.03, 0, .885)], .008, 'copper', 8, 3)
    tube([(.23, 0, .885), (.3, 0, .95), (.36, 0, 1.1), (.43, 0, 1.12), (.43, 0, 1.03)], .008, 'rubber', 9, 5)
    # jars and cans below, hand pump on the side
    for x, c, sd in ((-.36, '#3a6a86', 3), (-.02, '#7c5a3c', 4), (.34, '#7a3a2a', 5)):
        with at(x, .02, .246):
            weather(lathe([(0, .008), (.12, .008), (.125, 0), (.13, .004), (.13, .1), (.135, .108), (.13, .116), (.13, .2), (.135, .208), (.13, .216), (.13, .3), (.126, .305), (.118, .3), (0, .296)], m='enamel', seg=40), c, .55, .05, seed=sd, f=7)
            tube([(-.13, 0, .27), (-.1, -.06, .19), (0, -.145, .14), (.1, -.06, .19), (.13, 0, .27)], .003, 'steel', 6, 5)
    with at(.0, -.302, .7):
        extr(rrect(.24, .085, .01, 3), .012, m='pine', b=.002, rot=(0, 2, 0))
        text('H2O', .055, (0, -.008, -.027), 'paint#2a5f9a', t=.003)
    for i in range(3):
        rod((.55, -.1+.06*i, .55), (.6, -.1+.06*i, .52), .003, 'steel', seg=5)
        cup(.03, .06, .003, (.61, -.1+.06*i, .44), 'enamel#c8ccc4', r2=.034, seg=18)


@asset('city', 'shopping-cart-scavenger', PA+' walking-sim', 'post apocalypse trolley junk')
def _():
    st = 'steel'
    # basket: tapered wire box
    def P(x, y, z):
        """x and y in -1..1 and z in 0..1 to a point on the basket."""
        return A((x*(.205+.065*z), .03+y*(.4+.05*z)-.02*z, .43+.46*z+.05*(1-y)*.5*(1-z)))
    for i in range(13):
        y = -1+i/6
        rod(P(-1, y, 0), P(-1, y, 1), .0032, st, seg=5); rod(P(1, y, 0), P(1, y, 1), .0032, st, seg=5)
        rod(P(-1, y, 0), P(1, y, 0), .0032, st, seg=5)
    for i in range(9):
        x = -1+i/4
        rod(P(x, -1, 0), P(x, -1, 1), .0032, st, seg=5); rod(P(x, 1, 0), P(x, 1, 1), .0032, st, seg=5)
        rod(P(x, -1, 0), P(x, 1, 0), .0032, st, seg=5)
    for z, r in ((0, .006), (.17, .0032), (.34, .0032), (.51, .0032), (.68, .0032), (.84, .0032), (1, .0075)):
        tube([P(-1, -1, z), P(1, -1, z), P(1, 1, z), P(-1, 1, z), P(-1, -1, z)], r, 'chrome' if r > .005 else st, 7, 0)
    for s in sides():
        tube([(s*.2, -.42, .15), (s*.215, .0, .145), (s*.22, .38, .16), (s*.225, .455, .24), (s*.262, .475, .6), (s*.272, .52, .96), (s*.272, .56, .985)], .0131, 'chrome', 12, 5)
        rod((s*.2, -.38, .15), (s*.2, -.35, .47), .0105, 'chrome', seg=12)
        rod((s*.22, .2, .15), (s*.24, .42, .45), .009, 'chrome', seg=10)
        for y, yaw in ((-.4, 25), (.36, -12)):
            with node('caster_'+('f' if y < 0 else 'b')+('l' if s > 0 else 'r'), s*.205, y, .14, (0, 0, yaw)):
                cyl(.022, .022, (0, 0, -.012), st, seg=18)
                for q in sides():
                    extr([(-.02, 0), (.02, 0), (.038, -.075), (.02, -.085), (.0, -.07)], .004, (q*.02, 0, -.01), st, 'yz', b=.001)
                with at(0, .02, -.082):
                    lathe([(0, -.012), (.035, -.012), (.052, -.013), (.058, -.007), (.058, .007), (.052, .013), (.035, .012), (0, .012)], m='rubber#2a2a2c', axis='x', seg=34)
                    cyl(.03, .028, m='plastic#8a8c90', axis='x', c=True, seg=22)
                    bolt((q*.024, 0, 0), (q, 0, 0), .007, st)
    tube([(-.272, .56, .985), (.272, .56, .985)], .0125, 'chrome', 12, 0)
    cyl(.018, .4, (0, .56, .985), 'plastic#b83428', axis='x', c=True, seg=22)
    box(.1, .006, .035, (0, .541, .967), 'plastic#e8e4da', b=.001)
    for s in sides():
        tube([(s*.22, -.42, .15), (0, -.45, .15)], .01, 'chrome', 10, 0)
    for i in range(5):
        rod((-.2, -.3+.15*i, .152), (.21, -.3+.15*i, .152), .005, st, seg=6)
    # load: rucksack, bedroll, crate, bottles, radio, guitar neck of a road sign
    with at(.0, -.16, .47):
        blob(.2, (0, 0, .13), 'canvas#5a6a4a', (.98, .85, .8), n=.06, freq=2.5, sub=4)
        sheet(lambda u, v: ((u-.5)*.36, -.18*math.sin(v*2.0)+.02, .3-.05*(2*v-1)**2-.16*v*v), 14, 10, 'canvas#4e5c40', .01)
        for s in sides():
            rbox(.11, .07, .13, (s*.1, -.155, .02), 'canvas#526145', r=.02)
            tube([(s*.09, .02, .305), (s*.09, -.12, .26), (s*.09, -.18, .12)], .004, 'leather#4a3220', 7, 5, flat=2.6)
            extr(rrect(.024, .02, .003, 2), .004, (s*.09, -.187, .13), 'brass', b=.0008, holes=[rrect(.014, .01, .002, 2)])
    with at(.0, -.19, .92):
        t = np.linspace(0, 1, 90)
        a = t*TAU*3.6
        q = np.c_[(.018+.067*t)*np.cos(a), (.018+.067*t)*np.sin(a)]
        loft([np.c_[np.full(90, x), q] for x in np.linspace(-.22, .22, 7)], 'cloth#9a4a30', closed=False, soft=70)
        cyl(.078, .425, m='cloth#7a3826', axis='x', c=True, seg=30)
        for x in (-.12, .12):
            torus(.0885, .006, (x, 0, 0), 'leather#4a3220', axis='x', seg=34, seg2=7)
            extr(rrect(.02, .026, .003, 2), .005, (x, -.093, .01), 'brass', b=.001)
    with at(-.06, .24, .5, (0, 0, -9)):
        box(.26, .24, .3, m='paper#a8794c', b=.004)
        box(.05, .243, .303, (0, 0, -.0005), 'paper#c8a878', b=.002)
        for s in sides():
            box(.13, .1, .004, (s*.19, 0, .3), 'paper#a8794c', (0, s*32, 0), b=0)
        for k, (x, y) in enumerate(((-.06, -.04), (.05, .05), (-.05, .06), (.06, -.05))):
            lathe([(0, 0), (.034, 0), (.034, .1), (.031, .105), (0, .103)], (x, y, .24), ('enamel#a83a2a', 'steel', 'enamel#c8a030', 'steel')[k], 22)
    with at(.14, .2, .66):
        lathe([(0, 0), (.05, 0), (.055, .01), (.055, .06), (.05, .07), (.055, .08), (.055, .17), (.03, .22), (.018, .235), (.018, .26), (0, .26)], m='glass#6aa8d0', seg=30)
        cyl(.051, .12, (0, 0, .008), 'liquid#7ab0c0', seg=26); cyl(.022, .02, (0, 0, .25), 'plastic#b83428', seg=18)
    rod((.17, .36, .5), (.24, .39, 1.42), .014, 'driftwood')
    sheet(lambda u, v: (.235+.3*u, .39+.025*math.sin(u*8)*u, 1.38-.2*v*(1-.1*u)+.012*math.sin(u*31)*(v > .6)), 26, 8, 'cloth#b8902c', .004)
    with at(-.3, -.03, .66, (0, 8, 0)):
        tyre(.17, .075, .1, seg=36, lugs=16)
        tube([(.0, -.1, .14), (.04, -.08, .22), (.05, -.02, .24)], .005, 'rope', 6, 4)
    chain((.27, -.3, .88), (.27, .25, .88), .035, .004, 'iron', .12)
    with at(.29, -.02, .7, (0, 0, 90)):
        rbox(.17, .05, .11, m='plastic#3a4048', r=.01)
        for i in range(6):
            box(.06, .004, .004, (-.04, -.026, .025+.012*i), 'black', b=0)
        cyl(.014, .01, (.05, -.028, .035), 'chrome', axis='y', c=True, seg=16)
        box(.055, .003, .022, (.045, -.026, .065), 'glow#ffb050*.8', b=0)
        rod((.07, 0, .11), (.12, 0, .3), .002, 'chrome', seg=5)


@asset('characters', 'wasteland-survivor-hooded', PA+' survival-horror', 'post apocalypse scavenger human', 42000)
def _():
    from batch_04_lib import figure
    AR = (((-.285, -.005, 1.14), (-.265, -.215, 1.08)), ((.275, -.07, 1.17), (.12, -.3, 1.2)))
    L = [((-.12, -.03, .51), (-.15, .03, .095)), ((.135, -.075, .515), (.17, -.04, .095))]
    f = figure(1.78, 1.02, '#b8855f', top='#6a5a44', low='#47463e', shoe='#33261c', arms=AR, feet=L, grips=((.45, -.9, .32), (.45, -.9, .32)), curl=(.86, .86), glove='#3a2e24', m='canvas', lm='canvas', hem=.16, belt=None, shaft=.2, cuffs='#4a3a2a',
               hair='#3a2c22', hs='short', eye='#4a5a4a', old=1.4, stubble='#8a644a', brow='#3a2c22')
    h = f['h']
    c, r, l = f['head']/h, f['r']/h, f['l']/h
    g = np.random.default_rng(7)
    hc = 'cloth#5a4e38'
    with at(s=h):
        # hood up, with a frayed poncho over one shoulder
        def hood(u, v):
            a = (u-.5)*math.radians(284)
            R = .108+.016*math.sin(math.pi*v)
            sc = 1-max(0, v-.5)**2*2.6
            return R*sc*math.sin(a)*(1+.05*math.cos(a)), c[1]-.1+.25*v-.03*(1-v)*max(0, math.cos(a))+.004*math.sin(a*8+v*7), c[2]+.026+R*1.13*sc*math.cos(a)+.024*v*(1-v)-.012*v
        sheet(hood, 46, 16, hc, .009, soft=75); tube([hood(u, 0) for u in np.linspace(0, 1, 42)], .0075, hc, 8, 0); stitches([tuple(A(hood(u, .07))*[1.05, 1, 1]+[0, 0, .004]) for u in np.linspace(.08, .92, 16)], 34, .008, .0012)
        ball(.095, (0, c[1]+.085, c[2]+.025), 'cloth#2f2a20', s=(1, .72, 1.1), seg=22, rows=14)
        for k, (z0, r0) in enumerate(((1.545, .085), (1.5, .108), (1.462, .135))):       # wound scarf
            a = np.arange(48)*TAU/48
            sweep(np.c_[r0*np.sin(a), .006-r0*.9*np.cos(a), z0+.012*np.sin(a*2+k*2)], lambda t, q, k=k: (.03+.003*k)*(1+.12*np.sin(t*TAU*9+q*2+k)), 'cloth#8a4a2c', 14, soft=80, caps=False)
        sheet(lambda u, v: (.05+.09*(u-.5)+.012*math.sin(v*6), -.155-.018*math.sin(v*5+u*3), 1.44-.33*v+.02*math.sin(u*9)*(v > .9)), 8, 14, 'cloth#8a4a2c', .008)
        for i in range(9):
            tube([(.012+.0095*i, -.15, 1.115), (.012+.0095*i+g.uniform(-.004, .004), -.152, 1.085)], .0022, 'cloth#8a4a2c', 5, 0)
        rag = g.uniform(0, 1, 91)
        def poncho(u, v):
            a = math.radians(20+300*u)
            w = float(np.interp(v, [0, .3, 1], [.11, .215, .26])); d = float(np.interp(v, [0, .3, 1], [.1, .135, .185]))
            z = float(np.interp(v, [0, .3, 1], [1.49, 1.42, 1.16]))-(.05*rag[int(u*90)]+.06*math.sin(a))*(v > .75)*(v-.75)*4
            q = .009*v*math.sin(a*11)
            return (w+q)*math.sin(a), .01-(d+q)*math.cos(a), z
        sheet(poncho, 90, 14, 'cloth#6f6446', .007, soft=75)
        with at(*tuple(A(poncho(.12, .62))+[0, -.008, 0]), rot=(8, 0, 56)):
            extr(rrect(.07, .06, .008, 2), .004, m='cloth#8a5a3a', b=.001); stitches([(-.034, -.003, -.028), (.034, -.003, -.028), (.034, -.003, .028), (-.034, -.003, .028)], 16, .008, .0012, closed=True)
        # goggles and respirator
        with at(0, c[1], c[2]):
            for s in sides():
                with aim((s*.036, -.098, .012), (s*.2, -1, .02)):
                    lathe([(.022, -.012), (.031, -.01), (.033, .006), (.029, .014), (.024, .012), (.022, 0)], m='brass', seg=30); lathe([(0, .009), (.018, .008), (.0245, .004), (0, .003)], m='gem#c8801c', seg=26)
                    for i in range(6):
                        ball(.0026, (*polar(.0305, i*TAU/6)[:2], .011), 'steel', seg=6, rows=4)
                tube([(s*.066, -.085, .014), (s*.088, -.03, .018), (s*.092, .05, .02)], .012, 'leather#3a2618', 8, 4, flat=.4)
                with aim((s*.05, -.1, -.072), (s*.75, -.62, -.3)):
                    lathe([(0, 0), (.026, 0), (.028, .006), (.028, .034), (.025, .04), (0, .041)], m='metal#5a6054', seg=30)
                    for i in range(3):
                        torus(.016-.005*i, .0018, (0, 0, .0415), 'black', seg=22, seg2=5)
            tube([(-.012, -.11, .012), (0, -.113, .016), (.012, -.11, .012)], .005, 'brass', 8, 3)
            loft([[(x*w, y+zz*.12, z_+zz*q) for x, zz in rrect(2, 2, .6, 5)] for y, w, z_, q in ((-.07, .062, -.062, .042), (-.1, .055, -.062, .04), (-.122, .036, -.064, .03), (-.132, .02, -.066, .018))], 'rubber#2f3430', sm=1, soft=65)
            with aim((0, -.13, -.066), (0, -1, -.15)):
                lathe([(0, 0), (.017, 0), (.018, .008), (.014, .014), (0, .013)], m='metal#8a8f86', seg=26)
        # patched armour from a road sign and a tyre, straps
        with at(-.255, .0, 1.425, (0, -34, 0)):
            for i in range(3):
                sheet(lambda u, v: ((.095-.004*i)*math.sin((v-.1)*1.7), (.1)*math.sin((u-.5)*2.4), (.09)*math.cos((v-.1)*1.7)*math.cos((u-.5)*2.1)-.02-.03*i), 18, 6, 'rubber#26282a', .012) if i else 0
            q = sheet(lambda u, v: (-.115*math.sin(v*1.9-.35), .115*math.sin((u-.5)*2.3), -.06+.115*math.cos(v*1.9-.35)*math.cos((u-.5)*1.9)), 18, 12, 'enamel', .005, soft=60); weather(q, '#c8a020', .75); 
            for u in (-.07, .07):
                bolt((-.03, u, .035), (-.2, 0, 1), .009, 'steel')
        # pack: roll, rucksack, pots, antenna
        with at(0, .2, .98):
            q = rbox(.33, .19, .42, m='canvas#545238', r=.05, sub=2)
            for s in sides():
                rbox(.09, .13, .2, (s*.2, .0, .03), 'canvas#615c40', r=.028); rbox(.03, .02, .4, (s*.09, .1, .01), 'leather#4a3220', r=.006); rbox(.036, .012, .026, (s*.09, .113, .24), 'brass', r=.004)
            rbox(.31, .06, .17, (0, .1, .05), 'canvas#615c40', r=.022); rbox(.335, .2, .1, (0, .004, .34), 'canvas#4a4832', r=.04)
        with at(0, .2, 1.48):
            P = np.linspace(-.23, .23, 24)
            sweep(np.c_[P, 0*P, 0*P], lambda t, a: .068*(1+.03*np.sin(a*5+t*9)), 'cloth#6a3a2a', 24, up=(0, 0, 1))
            for s in sides():
                torus(.071, .008, (s*.13, 0, 0), 'leather#3a2618', axis='x', seg=30, seg2=6)
                tt = np.linspace(0, 5.5*TAU, 90); tube(np.c_[np.full(90, s*.232), .066*tt/tt[-1]*np.cos(tt), .066*tt/tt[-1]*np.sin(tt)], .0035, 'cloth#8a5038', 5, 0)
        with at(-.27, .24, 1.0):
            lathe([(0, 0), (.045, 0), (.05, .006), (.052, .075), (.055, .078), (.049, .078), (.046, .01), (0, .008)], m='metal#6a6c6a', seg=30, rot=(0, 76, 0)); 
        tube([(.13, .28, 1.3), (.135, .29, 1.7), (.15, .31, 2.0)], [.004, .003, .0015], 'steel', 6, 3)
        # belt kit
        wrap([(1.0, .172, .13, .006), (.955, .176, .134, .006)], 'leather#4a3220', 0, 360, 46, 3, .009, mat_edge='leather#2f1e12', edge=.003); extr(rrect(.06, .052, .008, 3), .008, (0, -.142, .978), 'steel', b=.002, holes=[rrect(.036, .03, .004, 2)])
        for x, y_, yaw in ((-.105, -.118, -32), (.11, -.115, 34), (.17, -.03, 80)):
            pouch(.075, .042, .09, (x, y_-.012, .87), yaw, 'leather#6a4a30')
        with at(-.185, .02, .84, (0, 0, -92)):
            lathe([(0, 0), (.04, 0), (.046, .01), (.046, .1), (.036, .125), (.016, .132), (.016, .15), (0, .152)], m='metal#6f7a5c', seg=30)
        tube([(-.16, -.09, 1.42), (-.06, -.165, 1.28), (.08, -.17, 1.1), (.15, -.12, .99)], .018, 'leather#4a3220', 8, 6, flat=.3)
        for i in range(6):
            p = path([(-.16, -.09, 1.42), (-.06, -.165, 1.28), (.08, -.17, 1.1), (.15, -.12, .99)], 12)[3+i]
            with at(p[0], p[1]-.012, p[2]-.015, (0, 38, 0)):
                lathe([(0, 0), (.0085, 0), (.0085, .034), (0, .034)], m='gloss#a82a1c', seg=12); lathe([(0, -.008), (.009, -.008), (.009, 0), (0, 0)], m='brass', seg=12)
        # wrapped shins and rusty plates
        for k_, a_ in L:
            q = rhull([(k_[0]+x, k_[1]-.075+.02*abs(x)*20*.5, k_[2]+z_) for x in (-.05, .05) for z_ in (-.07, .06)]+[(k_[0]+x, k_[1]-.06+.012*abs(x)*20, k_[2]+z_) for x in (-.045, .045) for z_ in (-.06, .05)], 'enamel', .006); weather(S.parts[-1], '#7a7f78', .85)
            for z_ in (-.045, .035):
                with aim((k_[0], k_[1], k_[2]+z_), (0, 0, 1)):
                    torus(.071, .008, m='leather#3a2618', seg=30, seg2=6)
        # pipe spear with a saw-blade head
        d = unit(l-r)
        with aim(tuple(r-d*.42), tuple(d)):
            L_ = float(np.linalg.norm(l-r))
            q = lathe([(0, 0), (.016, 0), (.0165, .01), (.0165, 1.2), (0, 1.2)], m='enamel', seg=18); weather(q, '#6a7276', .8, .06)
            for z_, n_ in ((.3, 13), (.42+L_-.09, 13)):
                for i in range(n_):
                    torus(.0175, .0045, (0, 0, z_+.0145*i), 'cloth#8a7a5a', seg=16, seg2=5, rot=(5, 0, 0))
            for z_ in (.06, 1.02):
                lathe([(.0165, 0), (.024, .002), (.024, .03), (.0165, .032)], (0, 0, z_), 'rust', 18)
            with at(0, 0, 1.25, (0, 0, 30)):
                n = 14
                o = [tuple(polar(.12 if k % 2 == 0 else .098, (k//2+(.0 if k % 2 == 0 else .82))*TAU/n)[:2]) for k in range(2*n)]
                extr(o, .006, m='rust#8a6048', b=.0015, holes=[circ(.014, 18)])
                for s in sides():
                    lathe([(0, 0), (.032, 0), (.032, .005), (.02, .01), (0, .01)], (0, s*.003, 0), 'steel', 26, rot=(-90*s, 0, 0)); extr(circ(.013, 6), .008, (0, s*.016, 0), 'steel', b=.0015)
            for s in sides():
                box(.03, .006, .14, (0, s*.0085, 1.13), 'steel', (0, 0, 0), b=.002)
                sweep(path([(s*.014, 0, 1.0), (s*.05, 0, 1.04), (s*.085, 0, 1.12)], 9), lambda t, a: .008*(1-t)+.0008, 'rust', 8)
            for i in range(3):
                tube([(.018, 0, 1.0), (.04+.01*i, -.02, .96), (.05+.012*i, -.03, .88-.02*i)], .003, 'cloth#8a2c1c', 5, 3, flat=.4)


@asset('city', 'gas-pump-abandoned', PA+' driving-and-truck-sim', 'petrol station rusty retro')
def _():
    c = '#a8402e'
    box(1.2, .86, .14, m='concrete', b=.03)
    for i in range(8):
        extr([(-.05, 0), (.05, 0), (.1, .06), (0, .06)], .002, (-.5+.14*i, -.432, .04), 'paint#c8a020' if i % 2 else 'black', b=0)
    weather(rbox(.6, .42, 1.36, (0, 0, .14), 'enamel', r=.05, sub=2), c, .4, .07, seed=8, f=3)
    # recessed door panels with latches, chrome belts
    for y, a in ((-.211, 0), (.211, 180)):
        with at(0, y, 0, (0, 0, a)):
            weather(extr(rrect(.5, .3, .03, 5, y=.36), .012, m='enamel', b=.004), '#b8ac90', .55, .05, seed=5, f=6)
            for i in range(6):
                box(.3, .008, .012, (0, -.008, .27+.03*i), 'black', b=.003)
            cyl(.014, .02, (.2, -.01, .36), 'chrome', axis='y', c=True, seg=16)
            for s in sides():
                for z in (.24, .48):
                    screw((s*.225, -.007, z), r=.008, m='steel')
    for z in (.545, .59, 1.44):
        extr(rrect(.614, .434, .055, 5), .022, (0, 0, z), 'chrome', 'xy', b=.006)
    weather(extr(rrect(.65, .47, .06, 5), .07, (0, 0, .14), 'enamel', 'xy', b=.012), '#4a4a48', .7, .06, seed=2)
    # meter face: bezel, drums and glass
    extr(rrect(.48, .42, .04, 6, y=1.02), .03, (0, -.212, 0), 'chrome', b=.008, holes=[rrect(.42, .36, .025, 6, y=1.02)])
    extr(rrect(.43, .37, .025, 6, y=1.02), .008, (0, -.205, 0), 'gloss#e4dcc4', b=0)
    for i, (t, l) in enumerate((('0013', 'SALE'), ('0472', 'GAL'), ('199', 'PRICE'))):
        z = 1.115-.115*i
        box(.24, .006, .072, (.06, -.211, z-.012), 'black', b=.002)
        for k, q in enumerate(t):
            x = .06+(k-(len(t)-1)/2)*.054
            box(.046, .008, .06, (x, -.214, z-.006), 'gloss#f0ead8', b=.003)
            text(q, .04, (x, -.219, z+.004), 'black', t=.002)
        text(l, .021, (-.135, -.211, z+.013), 'black', t=.002)
    extr(rrect(.425, .365, .025, 6, y=1.02), .003, (0, -.2275, 0), 'glass', b=0)
    # crown: neck, globe with cast lettering, crack
    lathe([(.11, 0), (.115, .02), (.085, .04), (.075, .09), (.09, .11), (0, .11)], (0, 0, 1.49), 'chrome', 30)
    with at(0, 0, 1.87):
        lathe([(0, -.075), (.22, -.072), (.275, -.058), (.29, -.03), (.29, .03), (.275, .058), (.22, .072), (0, .075)], m='gloss#ece2c8', axis='y', seg=64)
        for s in sides():
            with at(0, s*.067, 0, (0, 0, 0 if s < 0 else 180)):
                torus(.262, .012, (0, 0, 0), 'chrome', axis='y', seg=56, seg2=8)
                extr(circ(.235, 48), .008, (0, 0, 0), 'gloss#a8342a', b=.002, holes=[circ(.21, 48)])
                text('GAS', .15, (0, -.0168, -.075), 'gloss#a8342a', t=.014)
                extr(star(5, .032, .013), .006, (0, -.0125, .15), 'gloss#a8342a', b=0)
        torus(.292, .013, m='steel', axis='y', seg=56, seg2=7)
        tube([(.2, -.077, .1), (.14, -.079, .06), (.15, -.079, .0), (.09, -.08, -.03)], .0022, 'black', 4, 0)
    # hose, hook and nozzle
    hose([(.3, .02, 1.3), (.4, 0, 1.33), (.5, -.03, 1.2), (.53, -.05, .8), (.5, -.08, .42), (.42, -.1, .4), (.37, -.1, .55), (.355, -.09, .8)], .017, 70, depth=.07)
    lathe([(0, 0), (.034, 0), (.034, .012), (.022, .018), (.022, .04), (0, .04)], (.295, .02, 1.3), 'chrome', 20, rot=(0, 90, 0))
    box(.04, .12, .2, (.31, -.09, .86), 'iron', b=.012)
    with node('nozzle', .355, -.09, .9):
        rbox(.045, .075, .16, (0, 0, -.06), 'steel', r=.014)
        tube([(0, 0, .08), (0, -.03, .13), (0, -.12, .16), (0, -.2, .12)], [.02, .018, .013, .0125], 'chrome', 14, 5)
        tube([(0, -.035, .09), (0, -.085, .06), (0, -.085, -.02), (0, -.035, -.05)], .006, 'steel', 8, 5)
        tube([(0, -.037, .06), (0, -.06, .03), (0, -.055, -.02)], .006, 'gloss#a8342a', 8, 4)
    # price flag, bollards, weeds, oil
    for s in sides():
        with at(s*.74, -.25, 0):
            weather(lathe([(0, 0), (.055, 0), (.055, .56), (.045, .59), (0, .6)], m='enamel', seg=30), '#c8a020', .5, .06, seed=int(5+s), f=6)
            lathe([(.0565, .3), (.0575, .3), (.0575, .4), (.0565, .4)], m='black', seg=30)
            cyl(.09, .03, m='concrete', seg=22)
    lathe([(0, 0), (.24, 0), (.22, .003), (0, .004)], (.2, -.68, 0), 'gloss#14120f', 30, flute=(5, .14))
    for x, y in ((-.6, -.44), (.6, .4), (-.45, .46), (.25, -.47), (-.63, .1)):
        tuft(16, .26, .016, .09, at_=(x, y, 0), tint=('#5a5a26', '#b8a860'))


# ---- household
HS = 'life-sim job-simulator tycoon'


@asset('home', 'ironing-board-shirt', HS, 'laundry iron clothes')
def _():
    o = spline([(.64, .165), (.1, .185), (-.35, .17), (-.6, .095), (-.69, 0), (-.6, -.095), (-.35, -.17), (.1, -.185), (.64, -.165), (.66, 0)], 6, True)
    R = [np.c_[inset(o, d), np.full(len(o), z)] for d, z in ((.02, .848), (.002, .852), (0, .866), (.004, .882), (.018, .891), (.05, .8935))]
    p = loft(R, 'weave#5a8ab4', soft=70)
    # striped cotton cover with a piped hem
    for y in np.linspace(-.13, .13, 6):
        x0 = -.64+abs(y)*1.6
        mark(.6-x0, .006, (x0+.6)/2, y, .8945, 'weave#e8eef2')
    tube(np.c_[inset(o, -.001), np.full(len(o), .853)], .004, 'cloth#e8eef2', 6, 0, True)
    extr(inset(o, .02), .008, (0, 0, .842), 'steel', 'xy', b=0)
    for i in range(9):
        cyl(.016, .002, (-.4+.11*i, .06*(-1)**i, .8395), 'black', seg=12, b=0)
    # crossed tube legs with a pivot, a height rack and rubber feet
    for q, w in ((1, .1), (-1, .125)):
        for s in sides():
            tube([(q*.40, s*w, .835), (-q*.44, s*(w+.03), .035)], .0115, 'enamel#eceeec', 12, 0)
        tube([(-q*.44, -.21, .02), (-q*.44, .21, .02)], .0125, 'enamel#eceeec', 12, 0)
        for s in sides():
            lathe([(0, 0), (.016, 0), (.018, .006), (.018, .034), (.014, .04), (0, .04)], (-q*.44, s*.19, .02), 'rubber', 18, rot=(-90*s, 0, 0))
        rod((q*.4, -w, .835), (q*.4, w, .835), .009, 'steel')
    rod((-.02, -.14, .434), (-.02, .14, .434), .008, 'steel')
    for s in sides():
        bolt((-.02, s*.142, .434), (0, s, 0), .011, 'chrome')
        box(.3, .012, .02, (.34, s*.112, .822), 'steel', b=.002)
        for i in range(6):
            box(.008, .014, .012, (.22+.045*i, s*.112, .81), 'steel', b=0)
    rod((.12, .12, .826), (.12, -.17, .826), .005, 'steel'); ball(.012, (.12, -.175, .826), 'plastic#2a4a6a', s=(1, 1.6, 1), seg=14, rows=8)
    # shirt laid over the board, collar toward the point
    def cloth_(u, v, z0=.9):
        y = (u-.5)*.66
        x = -.37+.56*v
        e = max(0, abs(y)-.19)
        k = min(1, e/.03)
        f = .010*math.sin(v*19+2*math.sin(v*5))*k*min(1, e/.12)
        return x+.01*math.sin(u*9), np.sign(y)*(min(abs(y), .19)+.012*k+f), z0-.97*max(0, e-.008)+.0022*math.sin(v*30+u*9)*(1-k)
    sheet(cloth_, 64, 30, 'cloth#f2f4f8', .004, soft=80)
    box(.55, .032, .003, (-.09, 0, .9022), 'cloth#f8fafc', b=.001)
    for s in sides():
        tube([(-.36, s*.0165, .9058), (.185, s*.0165, .9058)], .0007, 'cloth#b8c4d4', 4, 0)
        # collar wings, pocket and folded sleeve
        extr([(-.37, 0), (-.28, s*.02), (-.305, s*.088), (-.385, s*.07)], .005, (0, 0, .905), 'cloth#f8fafc', 'xy', b=.0015)
        sweep(path([(-.30, s*.2, .888), (-.25, s*.255, .74), (-.21, s*.262, .56), (-.2, s*.262, .47)], 18), lambda t, a: (.058-.018*t)*(1+.16*np.sin(a*3+t*17)+.1*np.sin(t*31+a)), 'cloth#eceff5', 20, flat=.34, up=(1, 0, 0))
        lathe([(.034, 0), (.041, 0), (.041, .045), (.034, .045)], (-.2, s*.262, .43), 'cloth#f8fafc', 20)
    extr(rrect(.075, .07, .01, 3, -.18, .1), .003, (0, 0, .904), 'cloth#f8fafc', 'xy', b=.001)
    for i in range(6):
        lathe([(0, 0), (.0055, 0), (.006, .001), (.006, .002), (.004, .0022), (.003, .0016), (0, .0016)], (-.32+i*.09, 0, .9055), 'gloss#d4dae4', 14)
    # iron: soleplate with vents, body, dial, water window, handle and flex
    with at(.43, .02, .896, (0, 0, 68)):
        S_ = spline([(0, -.135), (.03, -.08), (.053, .0), (.056, .1), (0, .108), (-.056, .1), (-.053, 0), (-.03, -.08)], 5, True)
        extr(S_, .007, (0, 0, .0035), 'chrome', 'xy', b=.0015)
        L_ = lambda k, z, dy=0.: np.c_[S_[:, 0]*k, S_[:, 1]*(k*.97+.03)+dy, np.full(len(S_), z)]
        loft([L_(.98, .0075), L_(.98, .014), L_(.92, .02), L_(.9, .034)], 'plastic#3a3e48', soft=60)
        loft([L_(.9, .034), L_(.86, .046, .004), L_(.72, .062, .012), L_(.5, .073, .02), L_(.2, .078, .02)], 'plastic#c83a5a', soft=70)
        tube([(0, -.05, .066), (0, -.052, .1), (0, -.03, .126), (0, .03, .133), (0, .08, .12), (0, .095, .085), (0, .088, .045)], [.014, .0145, .0155, .017, .0155, .015, .017], 'plastic#ece8ea', 14, 5, flat=.85)
        tube([(0, -.028, .1435), (0, .03, .1505), (0, .07, .141)], [.007, .009, .007], 'rubber#5a5e68', 10, 5)
        lathe([(0, 0), (.021, 0), (.022, .004), (.019, .01), (0, .0105)], (0, .025, .074), 'plastic#ece8ea', 40, flute=(20, .05))
        mark(.002, .012, 0, .013, .0852, 'paint#c8302a')
        for x in (-.006, .006):
            cyl(.0055, .01, (x*1.3, -.052, .136), 'plastic#c83a5a', seg=14)
        lathe([(0, 0), (.006, .001), (.005, .006), (.0025, .012), (0, .012)], (0, -.098, .05), 'steel', 14, rot=(60, 0, 0))
        hose([(0, .098, .1), (0, .125, .105), (.004, .15, .1)], .0065, 7)
        tube([(.004, .15, .1), (.02, .2, .06), (.05, .21, .01), (.1, .17, .004), (.12, .08, .004), (.09, .0, .004)], .0035, 'cloth#3a3e48', 8, 6)
    # folded pile waiting below on a wire shelf
    for i in range(5):
        rod((-.16, -.12+.06*i, .235), (.16, -.12+.06*i, .235), .003, 'steel', seg=6)
    for s in sides():
        rod((s*.16, -.13, .235), (s*.16, .13, .235), .004, 'steel', seg=8)
        rod((s*.16, 0, .235), (s*.23, 0, .235), .004, 'steel', seg=8)
    for i, c in enumerate(('#c85a4a', '#e8c878', '#4a7a8a')):
        with at(.0, 0, .239+.036*i, (0, 0, rand(-5, 5))):
            for j in range(2):
                rbox(.25, .2, .018, (0, 0, .0175*j), 'cloth'+c, r=.008)


@asset('home', 'mop-bucket-wringer', HS, 'cleaning janitor wet floor')
def _():
    y = 'plastic#e8b41c'
    sq = lambda w, d, z, r=.32: [(x*w, q*d, z) for x, q in rrect(2, 2, r, 6)]
    loft([sq(.145, .2, .095), sq(.155, .21, .09), sq(.162, .216, .1), sq(.195, .262, .36), sq(.198, .266, .372), sq(.216, .285, .375), sq(.22, .29, .385), sq(.216, .286, .395), sq(.19, .257, .392), sq(.184, .25, .36), sq(.15, .2, .11)], y, soft=45)
    paint(sheet(lambda u, v: (-.176+.352*u, -.24+.48*v, .322+.0025*math.sin(u*17+v*9)*math.cos(v*21)), 18, 24, 'liquid', 0), lambda p: ramp(.5+.5*waves(p, 9, 2), '#5a8f9c', '#a8d4d8'))
    for i in range(34):       # suds
        a, q = i*2.4, .15*math.sqrt(i/34)
        ball(rand(.008, .024), (-.03+q*math.cos(a), -.1+q*math.sin(a), .32), 'gloss#f0f8fa', s=(1, 1, .6), seg=10, rows=6)
    for z in (.17, .24, .31):
        k = (z-.1)/.26
        loft([sq(.1625+.033*k+d, .2165+.0455*k+d, z+e) for d, e in ((-.004, -.006), (.004, -.003), (.004, .003), (-.004, .006))], y, soft=40)
    # caution panel on the front
    with at(0, -.2455, .245, (10, 0, 0)):
        extr(rrect(.2, .085, .01, 4), .002, m='paper#f4f0e0', b=0)
        text('WET', .045, (-.035, -.002, -.021), 'black', t=.0015)
        extr([(.045, -.028), (.09, -.028), (.0675, .018)], .0015, (0, -.0015, .004), 'paint#c8302a', b=0)
    for s in sides():
        for q in sides():
            with node('caster_'+('f' if q < 0 else 'b')+('l' if s > 0 else 'r'), s*.125, q*.175, .09, (0, 0, 20*s*q)):
                lathe([(0, 0), (.024, 0), (.024, -.006), (.01, -.012), (0, -.012)], m='steel', seg=20)
                for x in sides():
                    extr([(-.014, -.01), (.014, -.01), (.026, -.052), (.012, -.058), (-.004, -.045)], .003, (x*.0145, 0, 0), 'steel', 'yz', b=.0008)
                lathe([(0, -.009), (.018, -.009), (.019, -.012), (.03, -.012), (.034, -.008), (.034, .008), (.03, .012), (.019, .012), (.018, .009), (0, .009)], (0, .017, -.055), 'rubber#3a3c40', 30, axis='x')
                bolt((.017, .017, -.055), (1, 0, 0), .006, 'chrome')
        tube([(s*.2, -.09, .37), (s*.212, 0, .385), (s*.2, .09, .37)], .004, 'steel', 7, 5)
        lathe([(0, 0), (.014, 0), (.014, .008), (0, .01)], (s*.2, .0, .345), 'steel', 18, rot=(0, 90*s, 0))
    # down-press wringer: perforated basket, plate, rack and lever
    w = 'plastic#c4950e'
    loft([sq(.12, .07, .33, .2), sq(.15, .085, .44, .2), sq(.152, .087, .52, .2), sq(.162, .097, .524, .2), sq(.162, .097, .536, .2), sq(.142, .077, .53, .2), sq(.138, .073, .45, .2), sq(.11, .06, .34, .2)], w, at_=(0, .16, 0), soft=45)
    for r_ in range(3):
        for i in range(8):
            z = .41+.034*r_
            with at(-.105+.03*i, .16-.0835-.0045*min(1, (z-.33)/.11)-.002, z, (90, 0, 0)):
                emit([(.0085*math.cos(a), .0085*math.sin(a), 0) for a in np.arange(10)*TAU/10], [(0, i_, i_+1) for i_ in range(1, 9)], 'black')
    box(.25, .13, .02, (0, .16, .5), 'plastic#3a3e44', b=.006)
    for s in sides():
        extr([(-.03, 0), (.03, 0), (.022, .15), (0, .175), (-.022, .15)], .012, (s*.157, .16, .5), w, 'yz', b=.003)
        bolt((s*.166, .16, .64), (s, 0, 0), .014, 'chrome')
        box(.012, .02, .15, (s*.09, .16, .515), 'steel', b=.002)
        for i in range(7):
            box(.013, .008, .008, (s*.09, .148, .53+.018*i), 'steel', b=0)
    rod((-.16, .16, .64), (.16, .16, .64), .009, 'steel')
    for s in sides():
        with at(s*.09, .16, .64):
            lathe([(0, -.008), (.024, -.008), (.026, 0), (.024, .008), (0, .008)], m='steel', axis='x', seg=36, flute=(12, .16))
    tube([(.18, .16, .64), (.188, .13, .72), (.188, .05, .88), (.188, .02, .95)], .0125, 'chrome', 14, 5)
    lathe([(0, 0), (.018, .002), (.019, .02), (.017, .05), (.019, .09), (.016, .11), (0, .113)], (.188, .045, .892), 'rubber#c83a2a', 24, rot=(22, 0, 0), flute=(12, .04))
    # mop: ferrule, clamp and a wet head of twisted yarn
    a, b = A((-.05, -.11, .43)), A((-.27, .14, 1.52))
    rod(a, b, .0125, 'wood#c8a468', seg=16)
    d = unit(b-a)
    with aim(b, d):
        lathe([(0, -.03), (.0145, -.03), (.0145, .004), (.009, .012), (0, .013)], m='plastic#2a62a8', seg=20)
        torus(.009, .002, (0, 0, .02), 'steel', axis='y', seg=16, seg2=5)
    with aim(a, d):
        lathe([(0, -.03), (.024, -.03), (.026, -.01), (.018, .03), (.0155, .09), (.013, .095)], m='plastic#2a62a8', seg=26)
        rbox(.16, .036, .035, (0, 0, -.06), 'plastic#2a62a8', r=.01)
    for i in range(38):
        x = -.075+.15*(i % 19)/18
        e = -1 if i < 19 else 1
        p0 = a-d*.05+A((x, e*.008, 0))
        q = path([p0, p0+[x*.25, e*.035-.01, -.02], p0+[x*.5+rand(-.01, .01), e*rand(.05, .075), -.06], p0+[x*.6+rand(-.02, .02), e*rand(.05, .08), -.12]], 9)
        tube(q, [.0065, .0075, .007, .006], 'rope#e4dcc8' if i % 3 else 'rope#cfc4a8', 7, 0)
    # folding floor sign
    with at(.56, .02, 0, (0, 0, -14)):
        for s in sides():
            with at(0, s*.012, .6, (s*13, 0, 0)):
                o = A([(-.15, -.6), (-.11, -.6), (-.095, -.56), (.095, -.56), (.11, -.6), (.15, -.6), (.095, -.01), (.07, 0), (-.07, 0), (-.095, -.01)])
                extr(o, .012, m=y, b=.003, holes=[rrect(.08, .022, .01, 4, 0, -.035)])
                tube([(x, 0, z) for x, z in inset(o, .0)[[0, 9, 8, 7, 6, 5]]], .007, y, 8, 0)
                with at(0, s*.0068, 0, (0, 0, 0 if s < 0 else 180)):
                    extr([(-.092, -.30), (.092, -.30), (0, -.115)], .002, m='black', b=0)
                    extr([(-.068, -.288), (.068, -.288), (0, -.148)], .002, (0, -.0012, 0), y, b=0)
                    # slipping figure
                    ball(.0125, (.018, -.002, -.196), 'black', s=(1, .15, 1), seg=16, rows=6)
                    for q, r in (([(.008, -.215), (-.008, -.25), (-.012, -.258)], .0085), ([(-.01, -.255), (.022, -.262), (.034, -.281)], .006), ([(-.01, -.255), (-.034, -.262), (-.052, -.25)], .006), ([(.006, -.218), (.03, -.232), (.042, -.222)], .0045), ([(.004, -.218), (-.022, -.212), (-.034, -.196)], .0045)):
                        tube([(x, -.002, z) for x, z in q], r, 'black', 7, 3, flat=.25)
                    text('CAUTION', .036, (0, -.001, -.365), 'black', t=.002)
                    text('WET', .05, (0, -.001, -.44), 'black', t=.002)
                    text('FLOOR', .05, (0, -.001, -.51), 'black', t=.002)
        rod((-.08, 0, .598), (.08, 0, .598), .006, 'steel')
    for x, y_, r in ((.3, -.3, .09), (-.02, -.4, .06), (.17, -.42, .035)):
        lathe([(0, 0), (r, 0), (r*.95, .002), (r*.6, .0032), (0, .0034)], (x, y_, 0), 'liquid#b8d8e4', 30, flute=(5, .12))


@asset('home', 'broom-dustpan-set', HS, 'cleaning sweep')
def _():
    c = 'plastic#c8362c'
    with at(-.12, 0, 0, (-6, 4, 0)):
        lathe([(0, .2), (.0125, .2), (.0125, 1.24), (.0135, 1.245), (.015, 1.26), (.015, 1.34), (.011, 1.362), (0, 1.366)], m='wood#c89a5a', seg=22)
        lathe([(.0132, 1.1), (.0165, 1.1), (.0165, 1.23), (.0132, 1.235)], m='rubber#2f3236', seg=48, flute=(16, .05))
        torus(.011, .0022, (0, 0, 1.375), 'steel', axis='y', seg=20, seg2=6)
        loft([[(x*w, y*d, z) for x, y in rrect(2, 2, .5, 5)] for z, w, d in ((.15, .15, .03), (.158, .152, .033), (.185, .146, .031), (.205, .1, .027), (.225, .045, .023), (.27, .021, .02), (.31, .0165, .0165))], c, sm=2)
        screw((0, -.0212, .262), r=.005, m='steel')
        text('SWIFT', .022, (0, -.0335, .1625), 'white', t=.0015)
        # bristles in tufts, flagged at the tips, worn to one side
        for i, x in enumerate(np.linspace(-.138, .138, 23)):
            for j, y in enumerate((-.019, -.006, .007, .02)):
                for k in range(2):
                    x0 = x+(k-.5)*.0045
                    xe = x0*1.16+.012+rand(-.004, .004)
                    tube([(x0, y, .156), (x0*1.05, y*1.2, .08), (xe, y*1.7+rand(-.005, .005), rand(.001, .009))], [.0026, .0027, .0011], 'plastic#e8c878' if (i+j) % 3 else 'plastic#d4ac54', 5, 0)
    with at(.21, -.05, 0, (0, 0, -15)):
        c = 'plastic#2a72ac'

        def pan(u, v, o=0.):
            x = (u-.5)*2
            w = .137-.022*v
            k = abs(x)
            up = max(0, (k-.86)/.14)
            z = .003+.024*v+(.066*(v**.8)*up**.6 if up else 0)+.0025*math.cos(x*22)*(k < .84)*min(1, v*8)*(v < .93)
            back = max(0, (v-.93)/.07)
            return x*w*(1-.02*up), -.155+.26*min(v, .955), max(z, back*(.027+.056*min(1, back)))+o
        sheet(pan, 56, 28, c, .0035, soft=45)
        tube([(-.115, .1, .083), (0, .102, .087), (.115, .1, .083)], .005, c, 9, 4)
        for s in sides():
            tube([(s*.137, -.152, .008), (s*.128, -.06, .043), (s*.118, .06, .072), (s*.114, .1, .083)], .0042, c, 8, 4)
        box(.274, .012, .003, (0, -.1605, 0), 'rubber#1f2226', b=.001)
        sweep(path([(0, .095, .05), (0, .13, .075), (0, .2, .094), (0, .285, .104)], 18), lambda t, a: np.interp(t, [0, .3, .7, 1], [.022, .015, .0155, .012]), c, 18, up=(0, 0, 1), flat=1.25)
        for i in range(5):
            torus(.0162, .0022, (0, .185+.016*i, .0905+.0021*i), 'rubber#1f2226', axis='y', seg=22, seg2=5)
        torus(.014, .003, (0, .3, .106), c, axis='z', seg=20, seg2=7)
        # sweepings
        for i in range(34):
            x, y = rand(-.085, .085), rand(-.13, .05)
            z = .012+.024*(y+.155)/.26
            t = i % 5
            if t == 0:
                leaf(rand(.022, .035), .014, (x, y, z), pick('leaf#a8742e', 'leaf#8a5a24', 'leaf#b89a3c'), (rand(-15, 15), rand(-20, 20), rand(0, 360)))
            elif t < 3:
                blob(rand(.003, .008), (x, y, z), pick('soil', 'soil#7a6a5a', 'fur#9a948c'), n=.4, sub=1)
            else:
                box(rand(.006, .016), rand(.005, .012), .0012, (x, y, z), pick('paper#e8e0d0', 'paper#d88a7a', 'paper#a8c4d8'), (rand(-30, 30), rand(-30, 30), rand(0, 360)), b=0)
        blob(.035, (.03, -.02, .022), 'fur#a8a29a', (1.2, 1, .4), n=.45, freq=5, sub=2)
        blob(.026, (-.05, -.07, .017), 'fur#a8a29a', (1.3, 1, .4), n=.45, freq=5, sub=2)
    # hand brush lying in front
    with at(.0, -.27, .035, (0, 0, 14)):
        c = 'plastic#2a72ac'
        loft([[(x, y*w, .014+z*h) for y, z in rrect(2, 2, .6, 4)] for x, w, h in ((-.105, .012, .008), (-.1, .022, .011), (-.02, .023, .012), (.0, .016, .011), (.03, .011, .01), (.1, .014, .011), (.13, .012, .008))], c, sm=2)
        for i in range(18):
            for j in range(4):
                tube([(-.096+.0052*i, -.014+.0093*j, .006), (-.098+.0053*i+rand(-.002, .002), -.018+.012*j, -.033)], [.0024, .0015], 'plastic#2f3236' if j % 2 else 'plastic#4a4e54', 5, 0)


@asset('home', 'clothes-rack-garments', HS, 'shop boutique fashion wardrobe')
def _():
    k = 'chrome'
    for s in sides():
        pipe(.0165, .013, 1.5, (s*.76, 0, .09), k, 20)
        tube([(s*.76, -.27, .075), (s*.76, 0, .1), (s*.76, .27, .075)], .0165, k, 14, 4)
        lathe([(.017, 0), (.026, .002), (.026, .03), (.017, .034)], (s*.76, 0, .1), k, 24)
        lathe([(0, -.025), (.024, -.02), (.028, 0), (.024, .02), (0, .025)], (s*.76, 0, 1.6), k, 26)
        handwheel((s*.785, 0, 1.0), (s, 0, 0), .017, 'black', 3, hub='black')
        lathe([(.0168, -.03), (.022, -.028), (.022, .028), (.0168, .03)], (s*.76, 0, 1.0), k, 24)
        lathe([(0, 0), (.019, .002), (.021, .012), (.017, .03), (0, .032)], (s*.87, 0, 1.6), 'black', 22, rot=(0, 90*s, 0))
        for q in sides():
            with at(s*.76, q*.26, .075, (0, 0, 35*s*q)):
                cyl(.008, .03, (0, 0, -.025), 'steel', seg=12)
                box(.012, .04, .012, (0, .012, -.03), 'black', b=.003)
                for x in sides():
                    lathe([(0, -.007), (.025, -.007), (.028, -.004), (.028, .004), (.025, .007), (0, .007)], (x*.0125, .02, -.047), 'plastic#2a2c30', 28, axis='x')
                    cyl(.014, .003, (x*.02, .02, -.047), 'steel', axis='x', c=True, seg=16)
    tube([(-.87, 0, 1.6), (.87, 0, 1.6)], .0165, k, 20, 0)
    rod((-.76, 0, .22), (.76, 0, .22), .0125, k, seg=16)
    for y in np.linspace(-.13, .13, 5):
        rod((-.72, y, .235), (.72, y, .235), .004, k, seg=8)
    for x in (-.72, 0, .72):
        rod((x, -.135, .23), (x, .135, .23), .006, k, seg=8)
    G = (('jacket', '#2c4468', .74), ('shirt', '#e9ebf0', .72), ('dress', '#b8324e', 1.04), ('coat', '#b4875a', 1.06), ('shirt', '#7fa6c4', .74), ('knit', '#d2a13a', .6), ('dress', '#3f7a64', .98), ('jacket', '#4a4448', .72), ('shirt', '#d98a96', .7))
    for i, (kd, c, L) in enumerate(G):
        with at(-.62+.155*i, 0, 1.5, (0, 0, 90+rand(-8, 8))):
            hanger(.38, 'wood#c79a63' if i % 2 else 'wood#7a5232')
            with at(0, 0, .0):
                if kd == 'dress':
                    garment(c, L, .36, .05, 0, seed=i, flare=1.45, collar=False)
                    tube([(math.cos(a)*.155, math.sin(a)*.036, -.36) for a in np.arange(26)*TAU/26], .007, 'leather#2a1c1a' if i > 4 else 'cloth#e8c8a0', 7, 0, True)
                    tube([(math.cos(a)*.07, math.sin(a)*.017, -.004+.004*math.sin(a)) for a in np.arange(20)*TAU/20], .0035, 'cloth'+c, 6, 0, True)
                elif kd == 'knit':
                    garment(c, L, .42, .062, .5, 'fur~.3', seed=i, collar=False)
                    for z, w_ in ((-.02, .066), (-L+.012, .196)):
                        tube([(math.cos(a)*w_, math.sin(a)*(.019 if z > -.1 else .038), z) for a in np.arange(40)*TAU/40], .011, 'fur~.3'+c, 8, 0, True)
                else:
                    garment(c, L, .43, .064 if kd != 'shirt' else .048, .52, 'cloth', seed=i, buttons='gloss#f4f4f0' if kd == 'shirt' else 'gloss#2a1f1a')
                    if kd != 'shirt':
                        for s in sides():
                            sheet(lambda u, v, s=s: (s*(.01+(.028+.05*math.sin(min(1, v*1.1)*2.6))*u), -.034-.006*u*(1-u)*4-.004*v, .004-.31*v+.02*u), 6, 12, 'cloth'+c, .004)
                            box(.1, .006, .028, (s*.1, -.0375, -L*.66), 'cloth'+c, b=.002)
                    else:
                        extr([(-.03, 0), (.03, 0), (.03, -.055), (0, -.07), (-.03, -.055)], .003, (.075, -.031, -.17), 'cloth'+c, b=.001)
            # swing ticket
            tube([(-.03, -.03, -.02), (-.05, -.05, -.05), (-.05, -.052, -.08)], .0008, 'cloth#e8e4dc', 4, 3)
            extr(rrect(.028, .045, .004, 2), .001, (-.05, -.052, -.1), 'paper#f4ecd8', b=0)
    # shoes and a hat box on the lower shelf
    for x, c in ((-.5, '#7a2a24'), (-.28, '#2a2a30')):
        for s in sides():
            with at(x+s*.045, -.02, .241, (0, 0, s*4)):
                o = spline([(0, -.125), (.03, -.105), (.036, -.05), (.026, .02), (.028, .085), (0, .108), (-.028, .085), (-.024, .02), (-.036, -.05), (-.03, -.105)], 4, True)
                extr(o, .008, (0, 0, .004), 'black', 'xy', b=.002)
                loft([np.c_[o*k, z+np.interp(o[:, 1], [-.12, -.02, .1], h)] for k, z, h in ((.97, .008, (0, 0, 0)), (1.0, .02, (0, 0, .002)), (.95, .035, (0, .006, .02)), (.8, .046, (-.004, .014, .034)))], 'leather'+c, caps=False, soft=70)
                sheet(lambda u, v: ((u-.5)*.05*math.sin(math.pi*min(1, v+.18))**.5, -.118+.11*v, .03+.026*v**.8-.02*(2*u-1)**2), 10, 8, 'leather'+c, .003)
                extr(o*.9, .003, (0, 0, .014), 'leather#c8a47a', 'xy', b=0)
    with at(.38, 0, .241):
        lathe([(0, 0), (.13, 0), (.13, .12), (0, .12)], m='paper#e8d8c8', seg=44)
        lathe([(.131, .085), (.136, .085), (.136, .13), (.13, .134), (0, .135)], m='paper#a83a4e', seg=44)
        for a in (0, 90):
            box(.272, .018, .002, (0, 0, .1355), 'cloth#e8c878', (0, 0, a), b=0)
        for s in sides():
            tube([(0, 0, .14), (s*.035, .01, .165), (s*.055, 0, .15), (s*.03, -.008, .14), (0, 0, .14)], .005, 'cloth#e8c878', 7, 5, flat=2.2)


@asset('home', 'cash-register-antique', HS, 'shop till brass money vintage')
def _():
    b, w = 'brass', 'walnut'
    # plinth with a moulded edge
    for z, h, sx, sy, r in ((0, .022, .52, .48, .008), (.022, .016, .495, .455, .007), (.038, .1, .47, .43, .004), (.138, .014, .495, .455, .006)):
        box(sx, sy, h, (0, 0, z), w, b=r)
    for s in sides():
        for q in sides():
            lathe([(0, -.02), (.018, -.02), (.024, -.012), (.02, 0), (0, 0)], (s*.22, q*.2, 0), b, 22)
    with node('drawer', 0, -.13, .046):
        box(.42, .34, .008, (0, 0, 0), w, b=0)
        for s in sides():
            box(.01, .34, .072, (s*.205, 0, 0), w, b=.002)
        box(.44, .018, .088, (0, -.176, -.003), w, b=.006)
        extr(rrect(.4, .056, .008, 4), .004, (0, -.186, .041), b, b=.0015, holes=[rrect(.37, .034, .006, 4)])
        lathe([(0, 0), (.011, 0), (.009, .008), (.014, .018), (.012, .024), (0, .026)], (0, -.186, .041), b, 22, rot=(90, 0, 0))
        for i in range(6):
            box(.005, .16, .05, (-.2+.08*i, -.08, .008), w, b=0)
        box(.41, .005, .05, (0, 0, .008), w, b=0)
        cs = ('copper', 'silver', 'gold', 'steel', 'bronze')
        for i in range(5):
            for k in range(9):
                cyl(.0125, .0026, (-.16+.08*i+rand(-.02, .02), -.08+rand(-.055, .055), .012+.0028*(k//2)), cs[i], seg=18, rot=(rand(-14, 14), rand(-14, 14), 0))
        for i in range(4):
            for k in range(3):
                box(.075, .125, .0015, (-.15+.1*i, .08, .012+.004*k), pick('paper#9ab08a', 'paper#a8b890', 'paper#c8b48a'), (0, 0, rand(-4, 4)), b=0)
    # cast body: S-curved front, chased panels
    pr = A(spline([(-.18, 0), (-.186, .02), (-.175, .05), (-.15, .075), (-.1, .12), (-.035, .2), (.01, .262), (.035, .3)], 5))
    o = np.vstack([pr, [(.05, .33), (.19, .33), (.2, .3), (.2, 0)]])
    extr(o, .4, (0, 0, .152), b, 'yz', b=.006, soft=40)
    for s in sides():
        with at(s*.2, 0, .152):
            extr(np.vstack([inset(o, .0)]), .012, (s*.006, 0, 0), b, 'yz', b=.004, soft=40, holes=[inset(o, .028)[::1]])
            # scrollwork on the cheeks
            for y0, z0, r0, d in ((.09, .1, .06, 1), (.13, .23, .045, -1), (-.06, .06, .035, -1)):
                t = np.linspace(0, 2.4*TAU/1.6, 34)
                r = r0*np.exp(-.24*t)
                tube(np.c_[np.full(34, s*.003), y0+d*r*np.cos(t), z0+r*np.sin(t)], np.linspace(.0052, .0025, 34), 'gold', 8, 0)
                for k in range(5):
                    a = k*.42-.3
                    ball(.006, (s*.003, y0+d*r0*1.16*math.cos(a), z0+r0*1.16*math.sin(a)), 'gold', s=(.6, 1, 1), seg=10, rows=6)
    # front scroll frieze
    for s in sides():
        for x, d in ((.13, 1), (.055, -1)):
            t = np.linspace(0, 8, 28)
            r = .026*np.exp(-.2*t)
            with at(s*x, -.183, .186, (-8, 0, 0)):
                tube(np.c_[s*r*np.cos(t), 0*t, d*r*np.sin(t)*.8], np.linspace(.004, .002, 28), 'gold', 8, 0)
    # keys on stepped rows
    for j in range(4):
        for i in range(7):
            p = A((-.147+i*.049, -.115+j*.036, .262+j*.043))
            d = unit((0, -.72, .7))
            q = p+d*.05
            rod(p-d*.02, q, .0035, 'chrome', seg=8)
            with aim(q, d):
                red = i == 6
                lathe([(0, 0), (.0165, 0), (.0178, .002), (.0178, .005), (.016, .0068), (.0148, .006)], m='chrome', seg=30)
                lathe([(0, .006), (.0148, .0055), (.0145, .0066), (0, .0072)], m='gloss#b02a22' if red else 'gloss#f4ecd6', seg=26)
                if not red:
                    with at(0, -.0058, .0073, (-90, 0, 0)):
                        text(str((i+1)*(1, 5, 10, 1)[j] % 100), .0115, (0, 0, 0), 'black', t=.0006)
    # flag window hood with a crest
    with at(0, .115, .48):
        for z, hh, sx, sy, r in ((0, .012, .37, .13, .005), (.012, .095, .33, .1, .008), (.107, .012, .37, .13, .005)):
            box(sx, sy, hh, (0, 0, z), b, b=r)
        for s in sides():
            with at(0, s*.052, .06, (0, 0, 0 if s < 0 else 180)):
                extr(rrect(.28, .076, .01, 4), .01, m='gold', b=.003, holes=[rrect(.252, .052, .006, 4)])
                extr(rrect(.254, .054, .006, 3), .002, (0, .001, 0), 'black', b=0)
                for i, q in enumerate(('4', '2', '5')):
                    box(.05, .003, .046, (-.066+i*.066, -.0015, -.023), 'gloss#f0e8d0', b=0)
                    text(q, .034, (-.066+i*.066, -.0035, -.017), 'black', t=.0015)
        c_ = spline([(-.15, 0), (-.135, .025), (-.09, .022), (-.06, .05), (0, .078), (.06, .05), (.09, .022), (.135, .025), (.15, 0)], 5)
        extr(np.vstack([c_, [(.15, -.002), (-.15, -.002)]]), .016, (0, 0, .119), b, b=.004, soft=40)
        ball(.013, (0, 0, .206), 'gold', seg=22, rows=14)
        for s in sides():
            t = np.linspace(0, 8, 30)
            r = .02*np.exp(-.2*t)
            for y in sides():
                tube(np.c_[s*(.052-r*np.cos(t)), 0*t+y*.0085, .143+r*np.sin(t)], np.linspace(.0036, .002, 30), 'gold', 7, 0)
            ball(.011, (s*.135, 0, .148), 'gold', seg=18, rows=12)
    # crank
    with node('crank', .214, .09, .3):
        lathe([(0, 0), (.026, 0), (.026, .01), (.016, .018), (.016, .034), (0, .036)], m=b, rot=(0, 90, 0), seg=28)
        sweep(path([(.028, 0, 0), (.03, -.04, .03), (.034, -.1, .062)], 18), lambda t, a: .0085-.002*t, 'chrome', 14, flat=.6)
        rod((.034, -.1, .062), (.05, -.1, .062), .006, 'chrome')
        lathe([(0, 0), (.009, 0), (.0135, .02), (.0125, .05), (.007, .06), (0, .062)], (.048, -.1, .062), w, 22, rot=(0, 90, 0))
    # receipt and marble shelf
    box(.36, .04, .008, (0, -.2, .1525), 'marble#e8e4dc', b=.002)


@asset('home', 'supermarket-shelf-stocked', HS, 'grocery store aisle products')
def _():
    w, rd = 'metal#dfe2e0', 'plastic#cf2f28'
    box(1.5, .5, .1, m='metal#6a6e72', b=.006)
    # perforated back panel, slotted uprights, brackets
    box(1.48, .02, 1.82, (0, .23, .1), w, b=0)
    for s in sides():
        box(.045, .06, 1.9, (s*.75, .21, 0), w, b=.004)
        for i in range(36):
            box(.006, .004, .022, (s*.75, .1795, .12+.048*i), 'black', b=0)
        extr([(-.23, 0), (.23, 0), (.23, 1.86), (.06, 1.86), (-.23, 1.45)], .018, (s*.775, 0, .02), w, 'yz', b=.004)
        extr([(-.18, .2), (.17, .2), (.17, 1.74), (.075, 1.74), (-.18, 1.38)], .004, (s*.7855, 0, .02), 'plastic#2f6db0', 'yz', b=0)
    Z = (.12, .55, .97, 1.37)
    for j, z in enumerate(Z):
        box(1.46, .44, .022, (0, 0, z), w, b=.003)
        extr([(-.012, -.028), (.0, -.03), (.004, .02), (-.006, .028), (-.012, .024)], 1.45, (0, -.222, z+.008), rd, 'yz', b=0)
        for i in range(6):
            x = -.6+i*.24+.03*(j % 2)
            box(.085, .003, .036, (x, -.2365, z-.013), 'paper#fbf8ec' if (i+j) % 4 else 'paper#ffdc3a', b=0)
            text(str((i*37+j*13) % 9+1)+str((i*3+j) % 10)+'9', .02, (x-.006, -.2385, z-.004), 'black', t=.0008)
        for s in sides():
            extr([(.2, 0), (-.18, 0), (-.18, -.02), (.2, -.09)], .004, (s*.7, 0, z), w, 'yz', b=0) if j else None
    # lit header
    box(1.56, .5, .19, (0, -.0, 1.86), rd, b=.02)
    extr(rrect(1.46, .135, .02, 4), .006, (0, -.2515, 1.955), 'paper#fff6e0', b=.002)
    text('FRESH SAVINGS', .075, (0, -.2555, 1.918), rd, t=.006)
    for i in range(9):
        cyl(.014, .004, (-.68+.17*i, -.2505, 1.873), 'glow#ffe8a0*1.2', axis='y', c=True, seg=12, b=0)
    # tins, front faced and stacked, two deep
    for i in range(11):
        c, c2 = (('#d89a1e', '#7a3a12'), ('#3a7f44', '#e8e0b0'), ('#c4302a', '#f4ead0'), ('#2f5f9c', '#f0d050'))[i//3]
        for k in range(2):
            for y in (-.13, .02) if k == 0 else (-.13,):
                with at(-.66+i*.132, y, Z[0]+.022+k*.142, (0, 0, rand(-9, 9))):
                    if y < 0:
                        lathe([(0, .003), (.053, .003), (.055, 0), (.057, .002), (.057, .006), (.053, .01), (.053, .13), (.057, .134), (.057, .138), (.055, .14), (.053, .137), (0, .137)], m='steel', seg=26)
                        lathe([(.053, .012), (.0555, .012), (.0555, .128), (.053, .128)], m='paper'+c, seg=26)
                        lathe([(.055, .092), (.0565, .092), (.0565, .112), (.055, .112)], m='paper'+c2, seg=26)
                        sheet(lambda u, v: (.0572*math.sin((u-.5)*.95), -.0572*math.cos((u-.5)*.95), .032+.045*math.sqrt(max(0, 1-(2*u-1)**2))*(v-.5)+.024), 12, 2, 'paper'+c2, 0)
                    else:
                        cyl(.055, .137, m='paper'+c, seg=16)
    # cartons, cereal and pasta
    for i in range(9):
        c, c2, t = (('#e8bc24', '#c8302a', 'OATS'), ('#d8502a', '#fff0c8', 'CRISP'), ('#3a68b0', '#ffd84a', 'MILKY'))[i//3]
        h = (.3, .27, .31)[i//3]
        with at(-.63+i*.158, -.09, Z[1]+.022, (0, 0, rand(-4, 4))):
            for y in (0, .1):
                box(.142, .075, h, (0, y, 0), 'paper'+c, b=.002)
            extr(circ(.046, 28, y=h*.42, ry=.04), .0015, (0, -.0385, 0), 'paper'+c2, b=0)
            text(t, .028, (0, -.039, h*.76), 'paper'+c2, t=.0015)
            for k in range(7):
                a = k*2.4
                torus(.0085, .0035, (.022*math.sqrt(k/2)*math.cos(a), -.041, h*.42+.018*math.sqrt(k/2)*math.sin(a)), 'plaster#c88a3a', axis='y', seg=10, seg2=5)
            box(.11, .001, .014, (0, -.0385, .02), 'paper#fbf8ec', b=0)
    # bottles
    for i in range(12):
        c, lb = (('#d23a2c', '#fff0d0'), ('#4c9a3c', '#f4f8d8'), ('#e88a20', '#fff8e0'), ('#7a3a8a', '#f4e0f8'))[i//3]
        for y in (-.12, .0):
            with at(-.65+i*.118, y, Z[2]+.022):
                lathe([(0, .003), (.04, .001), (.045, .008), (.045, .04), (.042, .05), (.042, .12), (.045, .13), (.043, .16), (.022, .215), (.0165, .235), (.0165, .262), (0, .262)], m='gem'+c, seg=24 if y < 0 else 14)
                lathe([(.042, .05), (.0438, .05), (.0438, .12), (.042, .12)], m='paper'+lb, seg=24 if y < 0 else 14)
                lathe([(0, .252), (.019, .252), (.0195, .256), (.0195, .274), (.017, .278), (0, .278)], m='plastic#f4f4f0', seg=36 if y < 0 else 12, flute=(18, .04))
                if y < 0:
                    sheet(lambda u, v: (.0445*math.sin((u-.5)*.8), -.0445*math.cos((u-.5)*.8), .068+.034*v), 8, 1, 'paper'+c, 0)
    # crisp bags: pillow with crimped ends
    for i in range(7):
        c, c2 = (('#e8c23a', '#c8302a'), ('#d8607a', '#fff4e0'), ('#4aa0c8', '#fff4a0'))[i % 3]
        for y in (-.1, .04):
            with at(-.6+i*.2, y, Z[3]+.022, (-6, 0, rand(-6, 6))):
                for s in sides():
                    def f(u, v, s=s):
                        x, z = 2*u-1, 2*v-1
                        k = max(0, 1-x**4)*max(0, 1-abs(z)**5)
                        return x*.082*(1-.07*(1-z*z)), s*.042*k**.6*(1+.06*math.sin(x*11+z*6))+.0015*math.sin(u*70)*(abs(z) > .88), .13+z*.13
                    sheet((lambda u, v, f=f: f(1-u, v)) if s > 0 else f, 26 if y < 0 else 10, 22 if y < 0 else 8, 'plastic'+c, 0, soft=80)
                if y < 0:
                    for q, r, dy in ((c2, .044, 0), (c, .036, -.004)):
                        ball(r, (0, -.036+dy, .14), 'plastic'+q, s=(1.15, .2, .8), seg=26, rows=10)
                    text('CHIPS', .02, (0, -.0475, .131), 'plastic'+c2, t=.0015)
    # a basket on the floor
    with at(.98, -.12, 0, (0, 0, 24)):
        q = lambda k, z: [(x*.2*k, y*.135*k, z) for x, y in rrect(2, 2, .25, 4)]
        loft([q(.82, .0), q(.86, .02), q(1, .2), q(1.05, .2), q(1.05, .215), q(.97, .212), q(.84, .03)], rd, soft=40)
        for s in sides():
            for i in range(9):
                box(.012, .004, .12, (-.128+.032*i, s*(.1265), .055), 'black', (s*-6.5, 0, 0), b=0)
            tube([(-.19, s*.02, .21), (-.12, s*.03, .33), (.12, s*.03, .33), (.19, s*.02, .21)], .006, 'steel', 9, 5)
        for i in range(5):
            ball(.036, (-.1+.05*i, .03*(-1)**i, .17+.01*(i % 2)), pick('skin#c8302a', 'skin#5a9a34', 'skin#e8902a'), s=(1, 1, .92), seg=18, rows=12)
        sweep(path([(-.05, -.05, .15), (.03, -.03, .24), (.12, .01, .33)], 18), lambda t, a: .024*np.interp(t, [0, .1, .9, 1], [.5, 1, .9, .4]), 'plaster#c8904a', 14)


@asset('home', 'mannequin-evening-dress', HS+' visual-novel', 'fashion shop tailor gown')
def _():
    lathe([(0, 0), (.2, 0), (.205, .008), (.2, .018), (.185, .022), (.18, .032), (.07, .045), (.034, .07), (.03, .1), (.038, .112), (.03, .124), (.018, .14), (.0165, .95), (0, .95)], m='walnut', seg=48)
    lathe([(.0168, .5), (.026, .505), (.026, .55), (.0168, .555)], m='brass', seg=26)
    handwheel((.028, 0, .527), (1, 0, 0), .017, 'brass', 3)
    form = 'cloth~.5#e6dac0'
    prims = [((0, .01, 1.02), None, (.17, .118, .12)), ((0, .0, 1.18), None, (.118, .09, .12)), ((0, .005, 1.31), None, (.132, .09, .10)), ((0, .015, 1.425), None, (.166, .074, .046)), ((0, .015, 1.44), (0, .008, 1.6), .062, .048)]
    prims += [((s*.06, -.062, 1.32), None, (.046, .03, .046)) for s in sides()]+[((s*.165, .015, 1.41), None, (.034, .05, .055)) for s in sides()]
    sdf(prims, .035, 58, form, cuts=[((0, 0, 1.68), None, (.2, .2, .075))]+[((s*.235, .015, 1.4), None, (.045, .1, .1)) for s in sides()])
    lathe([(.052, 0), (.055, .006), (.05, .014), (.02, .02), (.012, .035), (.022, .05), (.02, .068), (.008, .08), (0, .082)], (0, .009, 1.6), 'walnut', 30)
    for s in sides():
        with aim((s*.188, .015, 1.405), (s, 0, 0)):
            lathe([(0, 0), (.046, 0), (.047, .004), (.04, .008), (0, .01)], m='walnut', seg=28)
            ball(.008, (0, 0, .01), 'brass', seg=14, rows=8)
    c = 'silk#8c1a40'
    # skirt: hip-hugging, flaring into a rippled hem with a trailing back
    def skirt(u, v, k0=1., top=1.17, bot=.012, amp=1.):
        a = (u-.5)*TAU
        z = top+(bot-top)*v
        r = np.interp(v, [0, .06, .14, .3, .5, .7, .85, 1], [.128, .148, .182, .186, .192, .225, .28, .35])*k0
        f = max(0, v-.2)**1.3*.075*amp
        n = 13
        w = f*(math.cos(a*n+1.6*math.sin(a*2))+.35*math.cos(a*2*n+.7))
        back = .5-.5*math.cos(a)
        tail = back*max(0, v-.55)**1.6*.62
        R_ = r+w
        return R_*math.sin(a), .008-R_*.82*math.cos(a)+tail*1.0, z
    p = sheet(skirt, 208, 34, c, .004, soft=85)
    # overskirt swept to one hip
    def over(u, v):
        a = (u-.5)*TAU*.96+.55
        e = 1.12-.62*(.35+.65*u)*v
        x, y, _ = skirt((a/TAU+.5) % 1, (1.17-e)/1.158, 1.05)
        pl = .009*math.sin(v*24+u*6)*math.sin(math.pi*min(1, v*1.1))
        return x*(1+pl*3)+0, y*(1+pl*3), e+.02*math.sin(u*19)*v
    sheet(over, 110, 30, 'silk#a82450', .003, soft=80)
    # bodice with a sweetheart neckline and boning
    def bod(u, v, o=.0):
        a = (u-.5)*TAU
        fr = max(0, math.cos(a))
        sw = .035*fr*(1-math.exp(-(a/.16)**2))+.004*fr-.02*(1-fr)
        z = 1.15+(.215+sw)*v
        w = np.interp(z, [1.1, 1.18, 1.25, 1.32, 1.37, 1.42], [.142, .136, .152, .166, .172, .176])
        d = np.interp(z, [1.1, 1.18, 1.25, 1.32, 1.37, 1.42], [.116, .114, .134, .142, .13, .1])
        b_ = sum(.026*math.exp(-((w*math.sin(a)-s*.066)/.05)**2-((z-1.325)/.055)**2) for s in sides())*(math.cos(a) > 0)
        x, y = w*math.sin(a), .008-d*math.cos(a)
        return x*(1.035+o), y*1.04-b_*1.12-.004*math.cos(a), z
    sheet(bod, 96, 20, c, .004, soft=80)
    for a in np.linspace(-1.35, 1.35, 9):
        P = [A(bod(a/TAU+.5, v))*[1.012, 1.0, 1]+[0, -.0035, 0] for v in np.linspace(.03, .97, 10)]
        tube(P, .0022, 'cloth#5a0f28', 6, 0)
    E = A([bod(u, 1) for u in np.linspace(0, 1, 70)[:-1]])
    tube(E, .0045, 'cloth#a83058', 8, 0, True)
    # lace and beading along the neckline, a jewelled sash
    for i in range(0, 69, 1):
        q = E[i]+[0, -.0035 if E[i][1] < .0 else .0035, -.007-.004*(i % 2)]
        ball(.003, q, 'gloss#f4ecdc' if i % 3 else 'gold', seg=8, rows=5)
    for z, r, m in ((1.152, .0, 'gold'), (1.196, 0, 'gold')):
        k = np.interp(z, [1.1, 1.18, 1.25], [.150, .143, .157])
        tube([(k*math.sin(a), .008-k*.80*math.cos(a), z) for a in np.arange(60)*TAU/60], .0032, m, 7, 0, True)
    sheet(lambda u, v: (.1475*math.sin(u*TAU)*(1+.012*math.sin(v*18)), .008-.1475*.795*math.cos(u*TAU)*(1+.012*math.sin(v*18)), 1.153+.042*v), 60, 8, 'silk#c03a66', .003)
    with at(.095, -.082, 1.175, (0, 0, 38)):
        for i in range(17):       # silk rose
            a, r = i*2.4, .006+.0026*i
            with at(r*.55*math.cos(a), -.018+.0008*i, r*.55*math.sin(a), (0, -math.degrees(a)+90, 0)):
                sheet(lambda u, v, r=r: ((u-.5)*r*1.9, -.004*v+.008*(2*u-1)**2+.004*v*v, r*1.05*v*math.sin(math.pi*(.12+.76*u))**.5), 8, 5, 'silk#d85a82', .001)
        for s in sides():
            sheet(lambda u, v, s=s: (s*(.01+.05*v)+(u-.5)*.032, -.004+.008*math.sin(v*7+u*2), -.02-.26*v), 6, 16, 'silk#c03a66', .0025)
    for s in sides():
        tube([(s*.088, -.098, 1.375), (s*.108, -.075, 1.43), (s*.112, -.0, 1.482), (s*.105, .07, 1.445), (s*.09, .098, 1.35)], .0055, c, 8, 6, flat=2.4)
    # pearls, pendant
    for i in range(38):
        a = i*TAU/38
        fr = .5+.5*math.cos(a)
        ball(.0062, ((.066+.02*fr)*math.sin(a), .012-(.062+.026*fr)*math.cos(a), 1.505-.052*fr), 'ceramic#f8f2ea', seg=12, rows=8)
    with at(0, -.0815, 1.438):
        lathe([(0, 0), (.01, .001), (.011, .004), (0, .004)], m='gold', seg=20, rot=(90, 0, 0)); ball(.0075, (0, -.005, 0), 'gem#d83a6a', s=(1, .6, 1.2), seg=12, rows=7)


@asset('home', 'sewing-machine-vintage', HS, 'tailor fabric thread antique')
def _():
    k, g = 'gloss#121418', 'gold'
    for z, h, sx, sy, r in ((0, .012, .52, .28, .005), (.012, .038, .49, .25, .006), (.05, .01, .505, .265, .004)):
        box(sx, sy, h, (0, 0, z), 'walnut', b=r)
    extr(rrect(.43, .19, .03, 6), .022, (0, 0, .071), k, 'xy', b=.006)
    extr(rrect(.41, .17, .025, 6), .001, (0, 0, .0825), g, 'xy', b=0, holes=[rrect(.404, .164, .024, 6)])
    # cast arm: pillar swelling into the horizontal arm and head
    P = path([(.135, 0, .075), (.135, 0, .13), (.133, 0, .2), (.118, 0, .262), (.07, 0, .296), (0, 0, .303), (-.08, 0, .298), (-.145, 0, .288)], 40)
    sweep(P, lambda t, a: np.interp(t, [0, .06, .16, .32, .46, .6, .8, 1], [.062, .047, .037, .038, .046, .035, .032, .034])*(1+.03*np.cos(4*a)), k, 32, up=(0, 1, 0), flat=.86)
    loft([[(-.15+x*w, y*d, z) for x, y in rrect(2, 2, .5, 5)] for z, w, d in ((.178, .022, .024), (.186, .027, .03), (.25, .03, .034), (.3, .031, .035), (.318, .026, .03), (.324, .012, .014))], k, sm=1)
    with aim((-.18, 0, .25), (-1, 0, 0)):          # chased face plate
        extr(rrect(.05, .095, .012, 4), .005, (0, 0, .001), 'chrome', 'xy', b=.001)
        for r in (.008, .013, .018):
            torus(r, .001, (0, 0, .004), 'steel', seg=26, seg2=5)
        for y in (-.036, .036):
            screw((0, y, .0035), (0, 0, 1), .0035, 'steel')
    # needle bar, presser foot, feed plate
    rod((-.158, -.004, .185), (-.158, -.004, .125), .0045, 'chrome', seg=14)
    lathe([(0, 0), (.0075, 0), (.008, .004), (.008, .016), (.005, .02), (0, .02)], (-.158, -.004, .112), 'steel', 16)
    screw((-.158, -.012, .121), r=.004, m='steel')
    rod((-.158, -.004, .113), (-.158, -.004, .082), .0013, 'chrome', .0005, 6)
    rod((-.142, .004, .185), (-.142, .004, .098), .004, 'chrome', seg=12)
    extr([(-.004, 0), (.006, 0), (.006, .016), (-.004, .016)], .012, (-.145, 0, .09), 'chrome', b=.001)
    for s in sides():
        extr(spline([(-.004, -.022), (.004, -.026), (.0045, .012), (-.0035, .012)], 3, True), .0025, (-.158+s*.007, -.002, .0895), 'chrome', 'xy', b=.0005)
    tube([(-.142, .036, .22), (-.142, .05, .215), (-.142, .056, .19)], .004, 'chrome', 9, 4)
    extr(rrect(.075, .1, .006, 3), .002, (-.155, 0, .0835), 'chrome', 'xy', b=.0005, holes=[rrect(.003, .008, .001, 2, -.003, -.004)])
    for i in range(5):
        box(.012, .0015, .0015, (-.158, .008+.004*i, .0845), 'steel', b=0)
    lathe([(0, 0), (.012, 0), (.0125, .003), (.007, .007), (.007, .014), (.0135, .016), (.0135, .02), (0, .021)], (-.128, -.031, .262), 'chrome', 26, rot=(90, 0, 0))
    coil((-.128, -.045, .262), (-.128, -.058, .262), .006, .0011, 3, 'steel')
    # balance wheel
    with node('handwheel', .186, 0, .262):
        a = np.arange(56)*TAU/56
        tube(np.c_[0*a, .058*np.cos(a), .058*np.sin(a)], .0085, 'chrome', 14, 0, True)
        for i in range(5):
            b = i*TAU/5
            q = A((0, math.cos(b), math.sin(b)))
            tube([q*.012, q*.03+A((.004, 0, 0)), q*.054], [.0065, .0045, .006], k, 10, 4)
        knurl(.017, .02, (.006, 0, 0), 'chrome', 20, 'x')
        rod((0, .04, .04), (.03, .04, .04), .003, 'steel')
        lathe([(0, 0), (.006, 0), (.0095, .012), (.0085, .028), (.004, .034), (0, .035)], (.012, .04, .04), 'walnut', 18, rot=(0, 90, 0))
    # spool, thread path, bobbin winder
    cyl(.0025, .075, (.03, 0, .33), 'chrome', seg=10)

    def spool(p, c, s=1.):
        with at(*p, s=s):
            lathe([(0, 0), (.018, 0), (.0185, .002), (.018, .005), (.009, .009), (.009, .041), (.018, .045), (.0185, .048), (.018, .05), (0, .05)], m='pine', seg=28)
            t = np.arange(17)
            pr = [(.009, .009)]+[(.0152+.0006*(i % 2), .0095+.0019*i) for i in t]+[(.009, .0415)]
            lathe(pr, m='cloth'+c, seg=26, soft=30)
    spool((.03, 0, .336), '#c02c2c')
    tube([(.03, -.0155, .368), (-.04, -.012, .345), (-.1, -.018, .335), (-.128, -.05, .3), (-.128, -.05, .27), (-.14, -.04, .3), (-.158, -.036, .27), (-.158, -.015, .15), (-.158, -.0055, .1)], .0008, 'cloth#d83a3a', 5, 3)
    tube([(-.09, 0, .331), (-.09, 0, .342), (-.096, 0, .346)], .002, 'chrome', 7, 3)
    # gilt decals in relief, front and back
    for s in sides():
        for x0, d in ((.03, 1), (-.045, -1)):
            t = np.linspace(0, 9, 34)
            r = .017*np.exp(-.17*t)
            tube(np.c_[x0+d*r*np.cos(t), np.full(34, s*.0302), .3+r*.75*np.sin(t)], np.linspace(.0016, .0008, 34), g, 6, 0)
        for z in (.12, .15, .18, .21):
            q = .0355 if z > .13 else .037
            tube([(.135+.016*math.sin(t_), s*(q-.0012*abs(math.sin(t_))), z+.011*math.cos(t_)*.8) for t_ in np.linspace(-2.4, 2.4, 14)], .0011, g, 6, 0)
            ball(.0028, (.135, s*(q+.0002), z), g, seg=10, rows=6)
    with at(-.008, -.0318, .291):
        text('REGINA', .017, (0, 0, 0), g, t=.0012)
    # fabric with a running seam and folds off the bed
    def fab(u, v):
        x, y = -.33+.27*u, -.17+.35*v
        e = max(0, -.215-x)
        return x+e*.35, y+.004*math.sin(u*14), .0868-(.95*e if e < .087 else .083)+.0025*math.sin(v*17+u*7)*(u < .55)+.004*max(0, math.sin(v*9+1))*(e > .01)+(.012*math.sin(v*13) if e > .03 else 0)*0
    q = sheet(fab, 44, 40, 'cloth~.5#4f86ae', .0022, soft=70)
    paint(q, lambda p: np.where(((np.floor((p[:, 1]+1)/.026)+np.floor((p[:, 0]+1)/.026)) % 2 == 0)[:, None], lin('#4a7fa8'), lin('#6ba0c4')))
    ticks_ = [(A(fab(.62, v)), A(fab(.62, v+.012))) for v in np.linspace(.53, .97, 16)]
    for a_, b_ in ticks_:
        rod(a_+[0, 0, .002], b_+[0, 0, .002], .0009, 'cloth#d83a3a', seg=5)
    # tools on the table
    spool((.05, -.105, .06), '#e0b83a', .8); spool((.09, -.108, .06), '#3f8a56', .8)
    with at(.185, -.108, .063, (0, 0, 24)):       # pincushion
        lathe([(0, 0), (.014, 0), (.021, .008), (.02, .018), (.012, .025), (0, .023)], m='cloth#c8303a', seg=36, flute=(6, .07))
        for i in range(8):
            a = i*2.4
            q_ = A((.012*math.cos(a), .012*math.sin(a), .022))
            e_ = q_+A((.006*math.cos(a), .006*math.sin(a), .014))
            rod(q_, e_, .0005, 'steel', seg=4); ball(.0018, e_, pick('gloss#f4f4f0', 'gloss#e8c030', 'gloss#3a7ac8'), seg=8, rows=5)
    for s in sides():        # shears
        with at(.0, -.118, .0635, (0, 0, 82+s*9)):
            extr([(-.004*s, 0), (.004*s, 0), (.0015*s, .062), (-.004*s, .05)][::s], .0016, (0, 0, .0016*s), 'chrome', 'xy', b=.0004)
            torus(.0105, .0026, (-s*.007, -.026, 0), k, seg=22, seg2=7)
            tube([(0, 0, 0), (-s*.002, -.016, 0)], .0026, k, 8, 0)


@asset('city', 'recycling-bins-row', HS+' city-builder', 'waste sorting eco street')
def _():
    for i, (c, lb) in enumerate((('#2a66a8', 'PAPER'), ('#d8a41c', 'PLASTIC'), ('#35834a', 'GLASS'))):
        with at(-.75+i*.75, 0, 0, (0, 0, (2, -3, 1.5)[i])):
            m = 'plastic'+c
            sq = lambda w, d, z, y=0., r=.2: [(x*w, q*d+y, z) for x, q in rrect(2, 2, r, 5)]
            loft([sq(.205, .23, .075), sq(.215, .24, .08), sq(.222, .247, .1), sq(.272, .315, .9), sq(.29, .335, .905), sq(.295, .34, .92), sq(.295, .34, .95), sq(.288, .333, .962), sq(.262, .305, .96), sq(.215, .24, .14)], m, soft=45)
            # moulded ribs and comb lift front
            for x in (-.17, .17):
                with at(x, -.283, .5, (4.86, 0, 0)):
                    box(.05, .02, .74, (0, .0, -.39), m, b=.008)
            for x in np.linspace(-.22, .22, 9):
                box(.012, .022, .05, (x, -.345, .905), m, b=.003)
            tube([(-.26, .4, .96), (.26, .4, .96)], .015, m, 14, 0)
            for x in (-.24, 0, .24):
                extr([(0, -.05), (.075, .0), (.075, .03), (0, .03)], .03, (x, .33, .945), m, 'yz', b=.005)
            for s in sides():
                with at(s*.245, .255, .105):
                    lathe([(.07, -.02), (.076, -.026), (.098, -.024), (.105, -.012), (.105, .012), (.098, .024), (.076, .026), (.07, .02)], m='rubber#26282b', axis='x', seg=40)
                    lathe([(0, -.014), (.02, -.018), (.03, -.008), (.066, -.008), (.072, -.02), (.072, .02), (.066, .008), (.03, .008), (.02, .018), (0, .014)], m='plastic#54585c', axis='x', seg=32)
                    for a in range(6):
                        with at(rot=(60*a, 0, 0)):
                            box(.022, .008, .042, (0, 0, .027), 'plastic#54585c', b=.002)
            rod((-.245, .255, .105), (.245, .255, .105), .012, 'steel')
            # hinged lid
            with node('lid_%d' % i, 0, .345, .972, ((-64, 0, 0) if i == 1 else (0, 0, 0))):
                L = lambda w, d, z, r=.2: [(x*w, -.345+q*d, z) for x, q in rrect(2, 2, r, 5)]
                loft([L(.302, .35, -.022), L(.306, .354, -.02), L(.306, .354, .004), L(.298, .346, .016), L(.27, .31, .04), L(.2, .235, .056), L(.08, .1, .06)], m, soft=55)
                for x in sides():
                    lathe([(.0, 0), (.02, 0), (.02, .06), (0, .06)], (x*.16-.03, .05, -.012), m, 20, rot=(0, 90, 0))
                    beam((x*.16, .045, -.01), (x*.16, -.05, .012), .05, .018, m)
                tube([(-.08, -.697, .0), (-.07, -.72, .002), (.07, -.72, .002), (.08, -.697, 0)], .009, m, 10, 4)
            # label with arrows and lettering
            with at(0, -.2885, .56, (4.86, 0, 0)):
                extr(rrect(.23, .31, .02, 5), .003, m='paper#f6f4ea', b=0)
                for q in range(3):
                    with at(0, -.002, .045, (0, q*120, 0)):
                        o = [(-.052, .044), (.012, .044), (.012, .03), (.05, .056), (.012, .082), (.012, .068), (-.03, .068)]
                        extr(o, .003, m=m, b=0)
                text(lb, .036 if len(lb) < 7 else .03, (0, -.0018, -.125), m, t=.002)
            if i == 1:       # bottles heaped in the open bin
                for k in range(11):
                    q = A((rand(-.17, .17), rand(-.2, .2), .9+.05*(k % 3)))
                    with at(*q, (rand(-70, 70), rand(-70, 70), rand(0, 360))):
                        cc = pick('gem#7ac0e0', 'gem#5ab07a', 'glass#d8ecf0', 'plastic#e85a4a')
                        lathe([(0, -.1), (.034, -.1), (.038, -.09), (.038, -.04), (.034, -.03), (.034, .0), (.038, .01), (.036, .05), (.016, .085), (.014, .1), (0, .1)], m=cc, seg=20)
                        lathe([(0, .096), (.0165, .096), (.0165, .116), (0, .117)], m='plastic#f4f4f0', seg=26, flute=(13, .05))
                        lathe([(.034, -.032), (.0365, -.032), (.0365, .002), (.034, .002)], m='paper'+pick('#c83a2a', '#2a6ab0', '#e8c030'), seg=18)
            if i == 0:       # newspapers sticking from under the lid
                for k in range(4):
                    sheet(lambda u, v, k=k: (-.12+.05*k+.2*u, -.36-.07*v, .967+.0025*k-.02*v*v), 6, 6, 'paper#e8e2d0', .0015)
    # flattened boxes, a tied stack of papers and strays
    with at(-1.02, -.62, 0, (0, 0, 14)):
        for k in range(7):
            box(.3+rand(-.01, .01), .22+rand(-.01, .01), .013, (rand(-.006, .006), rand(-.006, .006), .0135*k), 'paper#ddd6c4' if k % 2 else 'paper#cfc8b6', (0, 0, rand(-3, 3)), b=.003)
        for a in (0, 90):
            q = (.156, .118)[a//90]
            with at(rot=(0, 0, a)):
                tube([(-q, 0, .0), (-q, 0, .097), (q, 0, .097), (q, 0, 0)], .003, 'rope', 6, 0)
        for k in range(5):
            box(.2, .004, .0005, (0, .06-.022*k, .0948), 'black', b=0) if k else box(.24, .016, .0005, (0, .085, .0948), 'black', b=0)
    for k in range(4):
        with at(-.42+.012*k, -.6-.01*k, .008*k, (0, 0, 5*k-8)):
            box(.36, .26, .007, m='paper#b98c56', b=0)
    for x, y, a, cc in ((.98, -.5, 25, 'gem#4a9a62'), (.8, -.62, 160, 'gem#8a5a24')):
        with at(x, y, .036, (90, 0, a)):
            lathe([(0, .006), (.03, .0), (.036, .006), (.036, .15), (.03, .175), (.0135, .21), (.013, .255), (.016, .258), (.016, .268), (.012, .27), (.0, .262)], m=cc, seg=26)
            lathe([(.0355, .04), (.0375, .04), (.0375, .12), (.0355, .12)], m='paper#ece4c8', seg=26)


@asset('home', 'barber-chair-red', HS, 'salon haircut retro')
def _():
    r, k = 'leather~.6#a82424', 'chrome'
    lathe([(0, 0), (.31, 0), (.32, .008), (.32, .02), (.305, .034), (.25, .042), (.17, .058), (.125, .085), (.11, .12), (.112, .13), (.1, .136), (.1, .29), (.085, .295), (.085, .4), (0, .4)], m=k, seg=60, soft=40)
    lathe([(.318, .002), (.332, .004), (.332, .014), (.318, .018)], m='rubber', seg=60)
    lathe([(0, 0), (.14, 0), (.15, .012), (.15, .03), (.12, .04), (0, .04)], (0, 0, .385), k, 44)
    rbox(.6, .56, .055, (0, 0, .425), k, r=.02)
    # enamel skirt panels
    for s in sides():
        extr(rrect(.5, .035, .012, 4), .004, (s*.301, 0, .4525), 'gloss#f2ece0', 'yz', b=.001)
    # upholstery: buttoned seat, back and headrest with piping
    cushion(.53, .52, .15, (0, -.02, .555), r, tufts=(3, 3))
    with at(0, .285, .92, (78, 0, 0)):
        cushion(.53, .66, .15, m=r, tufts=(3, 4))
        rbox(.55, .66, .035, (0, 0, -.098), k, r=.014)
    for s in sides():
        rod((s*.07, .385, 1.2), (s*.07, .43, 1.4), .011, k, seg=16)
        lathe([(.0115, 0), (.018, .002), (.018, .03), (.0115, .032)], (s*.07, .389, 1.215), k, 20, rot=(-12.5, 0, 0))
    with at(0, .385, 1.41, (78, 0, 0)):
        cushion(.3, .19, .11, m=r, tufts=(2, 1))
    # arms: chrome loop, porcelain sleeve and padded rest
    for s in sides():
        tube([(s*.3, -.2, .455), (s*.335, -.235, .56), (s*.34, -.235, .7), (s*.34, -.19, .75), (s*.34, .12, .765), (s*.335, .2, .72), (s*.325, .25, .6), (s*.3, .23, .455)], .02, k, 16, 6)
        with at(s*.34, -.03, .785, (2.5, 0, 90)):
            cushion(.4, .1, .06, m=r, tufts=(1, 1), seam=True)
        lathe([(.0205, 0), (.03, .004), (.032, .05), (.03, .096), (.0205, .1)], (s*.337, -.236, .575), 'gloss#f2ece0', 28)
        extr(rrect(.36, .2, .06, 6), .006, (s*.318, .01, .6), k, 'yz', b=.002, holes=[rrect(.32, .16, .045, 6)])
        for i in range(5):
            rod((s*.318, -.11+.06*i, .51), (s*.318, -.11+.06*i, .69), .005, k, seg=10)
        ball(.024, (s*.34, -.222, .757), k, seg=22, rows=14)
        # footrest arms
        sweep(path([(s*.2, -.24, .44), (s*.205, -.36, .4), (s*.205, -.47, .26), (s*.2, -.55, .16)], 18), lambda t, a: .02-.004*t, k, 16, up=(1, 0, 0), flat=.65)
    rod((-.21, -.36, .4), (.21, -.36, .4), .012, k)
    with at(0, -.41, .33, (52, 0, 0)):
        cushion(.36, .17, .06, m=r, tufts=(3, 1))
    with at(0, -.585, .145, (20, 0, 0)):
        extr(rrect(.5, .2, .05, 6), .016, m=k, plane='xy', b=.004)
        extr(rrect(.45, .15, .035, 6), .003, (0, 0, .009), 'black', 'xy', b=0)
        for i in range(7):
            box(.42 if 0 < i < 6 else .37, .007, .005, (0, -.063+.021*i, .0105), k, b=.0015)
    # pump lever, recline handle, towel and maker's plate
    tube([(.1, .08, .2), (.25, .16, .23), (.42, .2, .36), (.47, .21, .43)], .0125, k, 14, 6)
    lathe([(0, 0), (.014, 0), (.02, .02), (.019, .06), (.012, .078), (0, .08)], (.462, .208, .42), 'gloss#1a1a1c', 24, rot=(0, 22, 0))
    tube([(-.31, .1, .47), (-.36, .1, .47), (-.4, .04, .5)], .009, k, 10, 5); ball(.018, (-.405, .032, .504), 'gloss#1a1a1c', seg=18, rows=12)
    extr(rrect(.2, .05, .02, 5), .004, (0, -.2825, .4525), 'brass', b=.001)
    text('BELMORE', .024, (0, -.285, .4405), 'black', t=.0012)
    def towel(u, v):
        s = -.24+.48*v
        z = .826 if abs(s) < .05 else .826-(abs(s)-.05)*.97
        return -.34+(np.sign(s)*min(abs(s), .05)*1.12)+np.sign(s)*.006*math.sin(u*15+1)*min(1, abs(s)*9), -.12+.2*u, z-.006*(abs(s)/.05)**2*(abs(s) < .05)
    p = sheet(towel, 30, 34, 'fur~.4#f2f0ea', .008, soft=70)
    paint(p, lambda q: np.where((np.abs(q[:, 2]-.67) < .008)[:, None] | (np.abs(q[:, 2]-.695) < .005)[:, None], lin('#3a6aa8'), lin('#f2f0ea')))
