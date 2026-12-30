"""Batch 10: wasteland and household and shop."""
from parts10 import *  # noqa: F401,F403


# ---- wasteland
PA = 'extraction-shooter survival-crafting open-world-rpg'


@asset('buildings', 'scrap-barricade-gate', PA+' tower-defense', 'post apocalypse wall junk')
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
                tyre(.33, .2, .19, seg=40, lugs=20)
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
    fire(.82, .235, (0, 0, .64), 13, 3)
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


@asset('buildings', 'ruined-building-corner', PA+' tactical-fps', 'post apocalypse rubble destroyed')
def _():
    c, b = 'concrete#a29e94', 'brick#8a5a4a'
    paint(sheet(lambda u, v: (-2.25+4.5*u, -2.25+4.5*v, .1+.02*math.sin(u*13)*math.sin(v*11)), 20, 20, 'concrete', 0), lambda p: ramp(.5+.5*waves(p, 2.2, 3), '#6f6c64', '#9a968c'))
    box(4.5, 4.5, .1, m='concrete#7d7a72', b=.02)
    wins = ((1.05, 1.0), (-.45, 1.0), (1.05, 3.55))

    def wall(sd, mir):
        """Brick outline with a stepped, broken top; x runs from the free end to the corner."""
        H = lambda t: np.interp(t, [0, .12, .3, .45, .6, .72, .86, 1], [1.0, 1.9, 2.3, 3.1, 3.4, 4.6, 5.2, 5.9])
        top = [(x-2.05, z) for x, z in ragged(4.05, H, .22, sd, .7)]
        o = A([(-2.05, 0), (2.0, 0)]+top[::-1])
        hs = [archway(.82, 1.4, 10)+[x, z] if i != 1 or not mir else rrect(.82, 1.4, .001, 1, x, z+.7) for i, (x, z) in enumerate(wins)]
        extr(o, .3, (0, 0, 0), b, b=0, holes=hs)
        # surviving plaster inside, cracked back from the edges
        g = np.random.default_rng(sd)
        pl = [(-1.3, .25), (1.8, .25), (1.8, 2.7), (.9, 2.62), (.55, 2.3), (.1, 2.75), (-.2, 2.45), (-.95, 1.9), (-1.05, 1.1), (-1.5, .7)]
        extr(spline(pl, 2, True)+g.normal(0, .02, (20, 2)), .035, (0, -.16, 0), 'plaster#9fae9c' if mir else 'plaster#b8a98a', b=0, holes=[rrect(1.0, 1.55, .02, 2, x, z+.7) for x, z in wins[:2]])
        extr(spline([(.75, 3.2), (1.8, 3.2), (1.8, 5.0), (1.5, 4.8), (1.3, 5.05), (.6, 4.2)], 2, True)+g.normal(0, .02, (12, 2)), .035, (0, -.16, 0), 'plaster#a88f78', b=0)
        for i, (x, z) in enumerate(wins):
            box(1.08, .46, .09, (x, 0, z-.09), c, b=.015)
            if i < 2:
                surround(.82, 1.4, .13, .36, 'stone#8f897c', (x, 0, z), 7, 10)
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
            f = .2838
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
        tube([(s*.2, -.42, .15), (s*.215, .0, .145), (s*.22, .38, .16), (s*.225, .455, .24), (s*.262, .475, .6), (s*.272, .52, .96), (s*.272, .56, .985)], .0125, 'chrome', 12, 5)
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


@asset('characters', 'wasteland-survivor-hooded', PA+' survival-horror', 'post apocalypse scavenger human')
def _():
    c, r, l = person(1.78, sk='#c89a78', top='#6a5a48', low='#4a4a44', shoe='#3a2c22', hair='#3a2c22', hs='short', sleeve='#7a6a54', belt='leather#4a3220', arms=(((-.22, 0, .62), (-.25, -.16, .6)), ((.22, .0, .6), (.24, -.1, .5))))
    z = c[2]
    sheet(lambda u, v: ((.135+.02*math.sin(v*3))*math.sin((u-.5)*4.5), .03+.14*math.cos((u-.5)*4.5)*(1 if v < .9 else .95)-.0, z+.15*math.cos(v*1.9)-.09*v), 24, 9, 'cloth#6a5a40', .012); ball(.128, (0, .035, z+.055), 'cloth#6a5a40', s=(1.02, 1, .92), seg=24, rows=14)
    lathe([(.09, .04), (.14, .0), (.2, -.07), (.24, -.13), (.22, -.13), (.13, -.02), (.08, .02)], (0, 0, 1.5), 'cloth#8a4a30', 28, flute=(9, .05)); box(.13, .05, .08, (0, c[1]-.1, z-.095), 'rubber#3a3e38', b=.02); [cyl(.03, .03, (s*.05, c[1]-.125, z-.06), 'gunmetal', rot=(90, 0, s*30), c=True, seg=16) for s in sides()]; box(.17, .03, .05, (0, c[1]-.1, z+.0), 'gem#c8902a', b=.012)
    box(.34, .2, .42, (0, .22, 1.02), 'cloth#5a5a40', b=.05); cyl(.08, .42, (0, .22, 1.5), 'cloth#7a3a28', axis='x', c=True, seg=20); tube([(-.15, -.12, 1.42), (0, -.17, 1.2), (.17, -.13, 1.0)], .016, 'leather#4a3220', 8, flat=2); [box(.07, .035, .08, (x, -.15, .92), 'leather#6a4a30', b=.01) for x in (-.12, .12)]; [box(.1, .03, .13, (s*.1, -.07, .45), 'rust', b=.01) for s in sides()]
    x, y, zz = r
    rod((x, y+.05, zz-.0), (x+.0, y-.75, zz+.35), .018, 'steel'); [torus(.02, .006, (x, y-.05-.03*i, zz+.045+.0135*i), 'rope', axis='y', seg=14, seg2=5) for i in range(5)]; [rod((x, y-.62, zz+.29), (x+q*.09, y-.68, zz+.32), .007, 'rust', .001) for q in sides()]; extr(gear(10, .09, .02), .02, (x, y-.75, zz+.35), 'rust', 'yz', b=0)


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
                text('GAS', .15, (0, -.014, -.075), 'gloss#a8342a', t=.014)
                extr(star(5, .032, .013), .006, (0, -.011, .15), 'gloss#a8342a', b=0)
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


# ---- household and shop
HS = 'life-sim job-simulator tycoon'


@asset('home', 'ironing-board-shirt', HS, 'laundry iron clothes')
def _():
    o = np.array(spline([(.62, .16), (-.35, .17), (-.6, .09), (-.68, 0), (-.6, -.09), (-.35, -.17), (.62, -.16)], 5, True)); extr(o, .03, (0, 0, .86), 'cloth#6a9ac0', 'xy', b=.012); extr(inset(o, .02), .015, (0, 0, .838), 'steel', 'xy', b=0)
    [[rod((q*.42, s*.05*q, .84), (-q*.45, s*.05*q+.0, .03), .012, 'white') for s in (1,)] for q in sides()]; [rod((q*.45, -.18, .03), (q*.45, .18, .03), .014, 'white') for q in sides()]; [cyl(.018, .03, (q*.45, s*.18, .03), 'black', axis='y', c=True) for q in sides() for s in sides()]
    sheet(lambda u, v: (-.3+.5*v, (u-.5)*.62, .897+.0*u-(0 if abs(u-.5) < .27 else ((abs(u-.5)-.27)*1.9)**1.0*.55)+.003*math.sin(v*30)), 22, 12, 'cloth#f4f4f8', .006); [extr([(0, 0), (.06, .05), (.0, .1)], .008, (.2, s*.0, .902), 'cloth#e8e8f0', 'xy', b=0, rot=(0, 0, 90*s-90)) for s in sides()]; [ball(.005, (-.25+i*.08, 0, .904), 'gloss#c8ccd4', s=(1, 1, .4), seg=8, rows=5) for i in range(5)]
    with at(.45, 0, .895, (0, 0, 80)):
        S_ = np.array(spline([(0, -.13), (.05, -.04), (.055, .1), (-.055, .1), (-.05, -.04)], 4, True)); extr(S_, .012, (0, 0, .006), 'chrome', 'xy', b=.002); loft([[(p[0]*k, p[1]*k+.01*(1-k), z) for p in S_] for z, k in ((.012, .97), (.045, .85), (.065, .55))], 'plastic#d8506a'); tube([(0, -.06, .06), (0, -.05, .1), (0, .02, .115), (0, .08, .1), (0, .085, .055)], .013, 'plastic#f4f0f0', 10, 4); tube([(0, .09, .09), (.05, .16, .12), (.12, .2, .02), (.2, .12, .01)], .004, 'black', 6)


@asset('home', 'mop-bucket-wringer', HS, 'cleaning janitor wet floor')
def _():
    y = 'plastic#e8b820'
    loft([[(x*w, q*d, z) for x, q in rrect(2, 2, .35, 4)] for z, w, d in ((.09, .15, .2), (.1, .16, .21), (.38, .2, .27), (.4, .21, .28), (.4, .19, .26), (.12, .15, .2))], y); box(.36, .48, .01, (0, 0, .3), 'liquid#7ab8c8', b=0); [(torus(.03, .014, (s*.13, q*.18, .044), 'rubber', axis='x', seg=16, seg2=7), rod((s*.13, q*.18, .05), (s*.13, q*.18, .1), .01, 'steel')) for s in sides() for q in sides()]
    box(.3, .16, .2, (0, .17, .38), 'plastic#d0a010', b=.02); [box(.26, .012, .012, (0, .08, .41+i*.03), 'black', b=0) for i in range(5)]; tube([(.17, .17, .5), (.2, .17, .75), (.2, .1, .85)], .014, 'steel', 8); cyl(.02, .1, (.2, .08, .87), 'rubber', rot=(50, 0, 0))
    rod((-.05, -.1, .38), (-.2, .2, 1.55), .014, 'wood#c8a060'); box(.14, .04, .05, (-.04, -.11, .37), 'plastic#2a6ab0', (14, -7, 0), b=.01); [tube([(-.09+i*.012, -.11+.02*(i % 3-1), .37), (-.1+i*.015, -.12+.05*(i % 3-1), .33), (-.11+i*.017, -.12+.06*(i % 3-1), .27)], .011, 'cloth#e8e4d8', 5, 2) for i in range(11)]
    for s in sides():
        beam((.52, s*.13, 0), (.52, s*.02, .6), .28, .015, y, (0, 1, 0))
    with at(.52, -.085, .28, (10.4, 0, 0)):
        extr([(-.1, 0), (.1, 0), (0, .17)], .012, (0, -.012, 0), 'black', b=0); box(.012, .01, .07, (0, -.022, .05), y, b=0); box(.012, .01, .012, (0, -.022, .025), y, b=0)


@asset('home', 'broom-dustpan-set', HS, 'cleaning sweep')
def _():
    with at(-.12, 0, 0, (-6, 4, 0)):
        rod((0, 0, .16), (0, 0, 1.35), .012, 'wood#c89a5a'); ball(.014, (0, 0, 1.35), 'plastic#c8302a', seg=10, rows=7); hull([(s*a, q*b, z) for s in sides() for q in sides() for a, b, z in ((.03, .02, .22), (.14, .028, .15), (.14, .028, .13))], 'plastic#c8302a', .006); [rod((x, y, .135), (x*1.2, y*1.35, .005), .0055, 'straw', .0035, 5) for x in np.linspace(-.13, .13, 24) for y in (-.018, 0, .018)]
    with at(.2, -.05, 0, (0, 0, -15)):
        c = 'plastic#2a7ab0'
        hull([(s*a, y, z) for s in sides() for a, y, z in ((.13, -.15, 0), (.13, -.15, .004), (.11, .1, .02), (.11, .1, .026))], c); [hull([(s*a, y, z) for a, y, z in ((.13, -.15, 0), (.124, -.15, .006), (.11, .1, .02), (.104, .1, .02), (.11, .1, .08), (.104, .1, .08))], c) for s in sides()]; box(.22, .008, .07, (0, .1, .015), c, b=.003); tube([(0, .1, .06), (0, .18, .09), (0, .28, .1)], .014, c, 10); [torus(.012, .003, (0, .27, .099), 'black', axis='y', seg=12, seg2=5)]; [ball(rand(.004, .012), (rand(-.09, .09), rand(-.1, .06), .02), pick('soil', 'paper#e8e0d0', 'leaf#a87a3a'), s=(1, 1, .5), seg=7, rows=4) for _ in range(16)]


@asset('home', 'clothes-rack-garments', HS, 'shop boutique fashion wardrobe')
def _():
    [rod((s*.75, 0, .08), (s*.75, 0, 1.6), .018, 'chrome') for s in sides()]; rod((-.8, 0, 1.6), (.8, 0, 1.6), .018, 'chrome'); rod((-.75, 0, .2), (.75, 0, .2), .014, 'chrome'); [(rod((s*.75, -.25, .08), (s*.75, .25, .08), .018, 'chrome'), [ball(.035, (s*.75, q*.24, .035), 'black', seg=12, rows=8) for q in sides()]) for s in sides()]
    C = ('#c8405a', '#2a4a7a', '#e8c040', '#4a8a6a', '#e8e4dc', '#7a4a8a', '#d87030')
    for i in range(7):
        x = -.6+i*.19; c = C[i]; L = (.75, .95, .6, 1.05, .7, .85, .65)[i]
        with at(x, 0, 0, (0, 0, rand(-7, 7))):
            tube([(0, 0, 1.52), (0, .01, 1.56), (0, .02, 1.62), (0, -.0, 1.635), (0, -.02, 1.615)], .004, 'chrome', 6); tube([(0, -.2, 1.44), (0, -.08, 1.5), (0, 0, 1.53), (0, .08, 1.5), (0, .2, 1.44)], .009, 'pine', 7)
            loft([[(a*t, b*w+.0, z) for a, b in rrect(2, 2, .8, 4)] for z, w, t in ((1.52, .05, .02), (1.48, .13, .032), (1.43, .205, .036), (1.2, .18, .04), (1.44-L*.6, .19, .045), (1.44-L, .24, .055))], 'cloth'+c, sm=1); [tube([(0, s*.19, 1.42), (0, s*.25, 1.25), (.0, s*.26, .98)], [.035, .04, .034], 'cloth'+c, 9, 3, flat=1.6) for s in sides() if i % 3 != 1]


@asset('home', 'cash-register-antique', HS, 'shop till brass money vintage')
def _():
    b, w = 'brass', 'walnut'
    box(.46, .42, .12, m=w, b=.012)
    with node('drawer', 0, -.1, .02):
        box(.42, .3, .085, (0, 0, 0), w, b=.004); cyl(.012, .06, (0, -.155, .04), b, axis='x', c=True); [box(.075, .18, .006, (-.16+i*.08, -.03, .083), 'black', b=0) for i in range(5)]; [cyl(.013, .006, (-.16+i*.08+rand(-.012, .012), -.03+rand(-.05, .05), .088), pick('gold', 'copper', 'steel'), seg=14) for i in range(5) for _ in range(2)]
    hull([(s*.2, y, z) for s in sides() for y, z in ((-.16, .12), (.18, .12), (-.14, .2), (0, .38), (.05, .42), (.18, .42))], b, .01); hull([(s*.13, y, z) for s in sides() for y, z in ((.04, .41), (.16, .41), (.05, .53), (.15, .53))], b, .012); box(.2, .01, .06, (0, .036, .45), 'black', b=0); [text(t, .035, (-.06+i*.06, .03, .462), 'white', t=.003) for i, t in enumerate('425')]
    for j in range(4):
        for i in range(6):
            p = np.array((-.14+i*.056, -.14+j*.036, .2+j*.0465)); d = np.array((0, -.045, .035)); rod(tuple(p), tuple(p+d), .004, 'steel'); cyl(.015, .008, tuple(p+d), 'gloss#f4ecd8' if (i+j) % 4 else 'gloss#c8302a', rot=(52, 0, 0), c=True, seg=16)
    rod((.2, .05, .25), (.26, .05, .25), .012, 'steel'); rod((.26, .05, .25), (.26, -.08, .33), .008, 'steel'); cyl(.014, .05, (.275, -.08, .33), w, axis='x', c=True); [tube([(s*.17, -.165, .15), (s*.1, -.168, .19), (0, -.166, .155), (-s*.02, -.167, .175)], .005, 'gold', 6) for s in sides()]


@asset('home', 'supermarket-shelf-stocked', HS, 'grocery store aisle products')
def _():
    w = 'metal#e4e6e4'
    box(1.5, .05, 1.8, (0, .22, 0), w); [box(.04, .48, 1.8, (s*.75, 0, 0), w) for s in sides()]; Z = (.1, .52, .94, 1.36)
    [(box(1.46, .44, .03, (0, 0, z), w), box(1.46, .012, .05, (0, -.23, z-.01), 'plastic#d8302a'), [box(.07, .004, .03, (-.55+i*.27, -.238, z), 'white', b=0) for i in range(5)]) for z in Z]; box(1.54, .5, .16, (0, 0, 1.8), 'plastic#d8302a', b=.02); text('SALE', .1, (0, -.255, 1.83), 'white', t=.01)
    for i in range(9):
        for k in range(2):
            x, z = -.66+i*.165, Z[0]+.03+k*.155
            c = ('#e8a020', '#3a8a4a', '#c8302a')[i//3]; cyl(.062, .15, (x, -.1, z), 'chrome', seg=20); cyl(.0635, .11, (x, -.1, z+.02), 'paper'+c, seg=20); box(.05, .002, .04, (x, -.164, z+.05), 'white', b=0)
    for i in range(8):
        c = ('#e8c030', '#d8502a', '#3a6ab0', '#8a4a9a')[i//2]; box(.15, .1, .3+.02*(i % 2), (-.62+i*.178, -.1, Z[1]+.03), 'paper'+c, (0, 0, rand(-3, 3)), b=.004); extr(circ(.045, 16), .003, (-.62+i*.178, -.155, Z[1]+.2), 'white', b=0)
    for i in range(12):
        c = ('#d8302a', '#5a9a3a', '#e8902a')[i//4]; lathe([(0, 0), (.042, 0), (.045, .15), (.02, .23), (.02, .27), (0, .27)], (-.65+i*.118, -.1, Z[2]+.03), 'gem'+c, 14); cyl(.022, .025, (-.65+i*.118, -.1, Z[2]+.295), 'white', seg=12)
    for i in range(6):
        c = ('#f0d8a0', '#e8a0b0', '#a0d0e8')[i//2]; blob(.1, (-.6+i*.24, -.08, Z[3]+.13), 'plastic'+c, (1, .75, 1.15), n=.12, sub=2); box(.09, .005, .07, (-.6+i*.24, -.163, Z[3]+.09), 'white', b=0)


@asset('home', 'mannequin-evening-dress', HS+' visual-novel', 'fashion shop tailor gown')
def _():
    lathe([(0, 0), (.2, 0), (.19, .025), (.03, .05), (0, .05)], m='walnut', seg=32); cyl(.016, .9, (0, 0, .04), 'brass')
    V = sdf([((0, 0, 1.02), None, (.17, .115, .13), 0, '#ffffff'), ((0, 0, 1.16), (0, 0, 1.3), .1, .125, '#ffffff'), ((0, .01, 1.42), None, (.17, .09, .06), 0, '#ffffff'), ((-.07, -.08, 1.31), None, (.06, .05, .06), 0, '#ffffff'), ((.07, -.08, 1.31), None, (.06, .05, .06), 0, '#ffffff'), ((0, .015, 1.45), (0, .01, 1.58), .055, .05, '#ffffff')], .025, 56, 'cloth#e8dcc4'); lathe([(0, .05), (.02, .045), (.012, .02), (.05, 0), (0, 0)], (0, .01, 1.62), 'walnut', 22)
    c = 'cloth#7a1a3a'
    sheet(lambda u, v: ((lambda a, r, k: (r*1.02*math.sin(a)*(1+k*math.cos(a*11)), .005-r*.78*math.cos(a)*(1+k*math.cos(a*11)), 1.18-1.1*v))((u-.5)*TAU*.9999, float(np.interp(v, [0, .13, .3, .7, 1], [.122, .195, .21, .27, .39])), .07*v)), 90, 14, c, .008)
    sheet(lambda u, v: ((lambda a, r: (r*1.0*math.sin(a), -.0-r*.88*math.cos(a), 1.17+.2*v+.035*v*math.cos(a*2-math.pi)))((u-.5)*TAU*.9999, float(np.interp(v, [0, .4, 1], [.126, .175, .176])))), 48, 8, c, .008); torus(.128, .012, (0, 0, 1.175), 'gold', seg=36, seg2=6, rot=(0, 0, 0)); [tube([(s*.09, -.12, 1.38), (s*.105, -.05, 1.48), (s*.1, .07, 1.46), (s*.09, .115, 1.36)], .007, c, 7, flat=2) for s in sides()]; [ball(.0085, (.066*math.sin(a), -.066*math.cos(a)+.012, 1.5-.018*math.cos(a)), 'gloss#f8f4ec', seg=8, rows=6) for a in np.arange(20)*TAU/20]
    cyl(.03, .016, (.09, -.115, 1.18), 'gem#e04a7a', axis='y', c=True, seg=16)


@asset('home', 'sewing-machine-vintage', HS, 'tailor fabric thread antique')
def _():
    k, g = 'gloss#16181c', 'gold'
    box(.46, .24, .05, m='walnut', b=.012); box(.4, .18, .025, (0, 0, .05), k, b=.008); tube([(.13, 0, .07), (.13, 0, .2), (.12, 0, .28), (.02, 0, .3), (-.1, 0, .29), (-.15, 0, .27)], [.04, .035, .038, .032, .03, .033], k, 18, 5, flat=.85); box(.055, .06, .12, (-.15, 0, .19), k, b=.012); rod((-.15, -.012, .19), (-.15, -.012, .08), .003, 'chrome'); rod((-.15, .008, .19), (-.15, .008, .09), .005, 'chrome'); box(.03, .035, .006, (-.15, -.005, .083), 'chrome', b=.002); box(.09, .09, .004, (-.15, 0, .0745), 'chrome', b=0)
    with node('handwheel', .185, 0, .25):
        torus(.06, .012, m='chrome', axis='x', seg=34, seg2=8); [rod((0, 0, 0), (0, .06*math.cos(a), .06*math.sin(a)), .006, 'chrome') for a in np.arange(5)*TAU/5]; cyl(.018, .05, m=g, axis='x', c=True); cyl(.009, .04, (.03, .045, .03), 'walnut', axis='x', c=True)
    cyl(.004, .08, (.02, 0, .33), 'chrome'); cyl(.017, .05, (.02, 0, .335), 'cloth#c8302a', seg=20); [cyl(.02, .005, (.02, 0, z), 'pine', seg=20) for z in (.332, .384)]; tube([(.02, -.018, .37), (-.08, -.02, .335), (-.15, -.035, .28), (-.15, -.014, .1)], .0012, 'cloth#c8302a', 4, 0)
    [tube([(x, -.0335 if x < .06 else -.04, z) for x, z in q], .0025, g, 6) for q in ([(.08, .3), (.03, .285), (-.02, .305), (-.07, .285)], [(.13, .12), (.145, .16), (.115, .2), (.135, .24)])]; sheet(lambda u, v: (-.32+.3*u, -.16+.3*v, .083-.03*max(0, .45-u)*3+.004*math.sin(v*20+u*9)), 18, 16, 'cloth#5a8ab0', .004); [cyl(.012, .022, (.12+.035*i, -.085, .075), 'cloth'+c, seg=14) for i, c in enumerate(('#e8c040', '#4a9a5a'))]


@asset('city', 'recycling-bins-row', HS+' city-builder', 'waste sorting eco street')
def _():
    for i, (c, k) in enumerate((('#2a6ab0', 'paper#f0ece0'), ('#e0b020', 'plastic#e85a4a'), ('#3a8a4a', 'gem#5ab07a'))):
        with at(-.75+i*.75, 0, 0):
            m = 'plastic'+c
            hull([(s*a, q*b+.0, z) for s in sides() for q in sides() for a, b, z in ((.22, .24, .08), (.28, .32, .95))], m, .03); box(.6, .7, .05, (0, 0, .95), m, b=.015); box(.58, .08, .06, (0, .35, .93), m, b=.02); [(torus(.08, .03, (s*.24, .28, .11), 'rubber', axis='x', seg=22, seg2=8), cyl(.05, .04, (s*.24, .28, .11), m, axis='x', c=True)) for s in sides()]; [box(.03, .02, .6, (s*.13, -.3+.0, .25), m, (-6, 0, 0), b=.005) for s in sides()]
            with node('lid_%d' % i, 0, .33, 1.0, ((-58, 0, 0) if i == 1 else (0, 0, 0))):
                hull([(s*a, y, z) for s in sides() for a, y, z in ((.3, 0, 0), (.3, -.69, 0), (.27, -.05, .07), (.27, -.62, .05))], m, .01)
            with at(0, -.275, .6, (-6.5, 0, 0)):
                for q in range(3):
                    with at(0, -.018, 0, (0, q*120, 0)):
                        extr([(-.045, .06), (.03, .06), (.03, .045), (.065, .072), (.03, .1), (.03, .085), (-.045, .085)], .008, m='white', b=0)
            if i == 1:
                [blob(.09, (rand(-.15, .15), rand(-.18, .18), 1.0), pick('plastic#e85a4a', 'plastic#5ab0d8', 'plastic#f0f0ec'), n=.4, sub=2) for _ in range(8)]
    [box(.2, .28, .02, (-.72+.02*k, -.62, .02*k), 'paper#c8a070', (0, 0, 8*k), b=0) for k in range(4)]; lathe([(0, 0), (.04, 0), (.04, .16), (.016, .22), (.016, .28), (0, .28)], (.95, -.55, .04), 'gem#5ab07a', 16, (90, 0, 30))


@asset('home', 'barber-chair-red', HS, 'salon haircut retro')
def _():
    r, k = 'leather#b02a2a', 'chrome'
    lathe([(0, 0), (.32, 0), (.32, .03), (.12, .07), (.09, .1), (.08, .4), (0, .4)], m=k, seg=40); cyl(.12, .04, (0, 0, .38), k); box(.58, .56, .06, (0, 0, .42), k, b=.02); box(.5, .52, .13, (0, -.02, .48), r, b=.05); box(.5, .13, .62, (0, .27, .55), r, (-12, 0, 0), b=.05); [box(.48, .02, .012, (0, .19-.0*i+.027*i, .7+i*.13), 'leather#8a1e1e', (-12, 0, 0), b=.004) for i in range(4)]; [rod((s*.06, .4, 1.12), (s*.06, .42, 1.28), .012, k) for s in sides()]; box(.28, .11, .16, (0, .41, 1.24), r, (-12, 0, 0), b=.05)
    for s in sides():
        tube([(s*.3, -.2, .48), (s*.32, -.24, .72), (s*.32, .15, .74), (s*.3, .22, .5)], .022, k, 10, 3); box(.09, .4, .05, (s*.32, -.04, .75), r, b=.022); beam((s*.2, -.28, .42), (s*.2, -.52, .16), .03, .03, k)
    box(.48, .16, .03, (0, -.56, .14), k, (18, 0, 0), b=.008); [box(.42, .01, .008, (0, -.6+i*.03, .162+.01*i), 'black', (18, 0, 0), b=0) for i in range(4)]; rod((.12, .1, .3), (.42, .2, .42), .014, k); ball(.024, (.43, .205, .425), 'black', seg=12, rows=8)
