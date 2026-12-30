"""Batch 10: steampunk and underwater."""
from parts10 import *  # noqa: F401,F403


# ---- steampunk
SP = 'open-world-rpg puzzle-platformer 3d-action-adventure'


@asset('buildings', 'clock-tower-steampunk', SP+' city-builder', 'brass gears victorian landmark')
def _():
    st, bk, cu, br = 'stone#8a8478', 'brick#7a4a38', 'copper', 'brass'
    for i in range(3):
        box(3.5-.3*i, 3.5-.3*i, .18, (0, 0, .18*i), 'stone#7a746c', b=.03)
    box(2.4, 2.4, 7.1, (0, 0, .5), bk, b=.02)
    for s in sides():
        for q in sides():
            for k in range(13):
                box(.46 if k % 2 else .34, .34 if k % 2 else .46, .5, (s*1.1, q*1.1, .54+k*.54), st, b=.025)
            box(.5, .5, 1.5, (s*1.2, q*1.2, .5), st, b=.04, taper=.86)
    for z, w in ((2.9, 2.72), (5.2, 2.72), (7.45, 2.9)):
        box(w, w, .12, (0, 0, z), st, b=.03)
        box(w+.14, w+.14, .09, (0, 0, z+.12), cu, b=.03)
        box(w-.04, w-.04, .08, (0, 0, z+.2), st, b=.02)
    for k in range(4):
        with at(rot=(0, 0, k*90)):
            # lower stage: door at the front, lancets elsewhere
            if k:
                surround(.55, 1.5, .13, .14, st, (0, -1.22, 1.05), 7)
                extr(archway(.55, 1.5), .06, (0, -1.2, 1.05), 'gloss#23323c', b=0)
                for x in (-.13, .13):
                    box(.03, .06, 1.42, (x, -1.23, 1.05), 'blackiron', b=0)
                for z in (1.4, 1.8, 2.15):
                    box(.55, .06, .03, (0, -1.23, z), 'blackiron', b=0)
            # lit double window with a sill on corbels
            surround(.62, 1.35, .12, .14, st, (0, -1.22, 3.42), 7)
            extr(archway(.62, 1.35), .05, (0, -1.2, 3.42), 'glow#ffd890*1.1', b=0)
            box(.05, .08, 1.3, (0, -1.23, 3.42), 'walnut', b=.01)
            for z in (3.8, 4.2):
                box(.62, .07, .04, (0, -1.23, z), 'walnut', b=.008)
            box(1.05, .3, .1, (0, -1.3, 3.3), st, b=.02)
            for s in sides():
                box(.12, .2, .18, (s*.36, -1.27, 3.12), st, b=.02, taper=1.2)
            # exposed movement in a framed recess
            box(1.62, .1, 1.62, (0, -1.21, 5.55), 'walnut', b=.02)
            box(1.42, .12, 1.42, (0, -1.21, 5.65), 'darksteel', b=.02)
            for x, z, r, n, m, y in ((-.28, 6.2, .43, 18, br, 0), (.35, 6.55, .3, 12, cu, .0), (.36, 6.02, .24, 10, 'steel', .0), (-.28, 6.2, .18, 9, 'gold', -.09)):
                with at(x, -1.31+y, z, (0, n*3, 0)):
                    cog(n, r, r*.17, .06, m, 5 if r > .3 else 0)
            for s in sides():
                for z in (5.72, 7.0):
                    bolt((s*.76, -1.26, z-.06), r=.035, m=br)
            # clock stage
            box(2.62, .1, 2.45, (0, -1.3, 7.75), 'walnut', b=.02)
            for s in sides():
                box(.26, .16, 2.45, (s*1.24, -1.33, 7.75), 'mahogany', b=.03)
                box(.34, .22, .16, (s*1.24, -1.34, 7.72), br, b=.03)
                box(.34, .22, .16, (s*1.24, -1.34, 10.06), br, b=.03)
            with at(0, -1.36, 8.97):
                with aim((0, 0, 0), (0, -1, 0)):
                    lathe([(.9, 0), (1.1, 0), (1.12, .05), (1.06, .1), (1.02, .1), (1.0, .16), (.95, .17), (.92, .1), (.9, .1), (.9, 0)], m=br, seg=64)
                    cyl(.92, .05, m='glow#fff0c8*.7', seg=56, b=0)
                    torus(.62, .012, (0, 0, .055), 'black', seg=56, seg2=5)
                    ticks(.9, 60, .1, .012, z=.055, a0=0, a1=360, skip=True)
                    for i in range(12):
                        a = i*TAU/12
                        n = (3, 1, 2, 3, 2, 1, 2, 3, 4, 2, 1, 2)[i]
                        with at(.71*math.sin(a), .71*math.cos(a), .05, (0, 0, -math.degrees(a))):
                            for j in range(n):
                                box(.026, .15, .012, ((j-(n-1)/2)*.05, 0, 0), 'black', b=0)
                    for i in range(16):
                        rivet(polar(1.06, i*TAU/16, .09), (0, 0, 1), .028, 'gold')
                with node(f'hands_{k}', 0, -.09, 0):
                    extr([(-.05, -.2), (.05, -.2), (.02, 0), (.045, .5), (0, .8), (-.045, .5), (-.02, 0)], .02, (0, -.05, 0), 'black', b=.003, rot=(0, 40, 0))
                    extr([(-.06, -.16), (.06, -.16), (.025, 0), (.07, .3), (0, .55), (-.07, .3), (-.025, 0)], .02, (0, -.015, 0), 'black', b=.003, rot=(0, -60, 0))
                    with aim((0, 0, 0), (0, -1, 0)):
                        lathe([(0, 0), (.07, 0), (.07, .07), (.04, .1), (0, .1)], m=br, seg=20)
            # cornice brackets
            for i in range(7):
                extr([(0, 0), (0, .24), (.22, .24), (.2, .16), (.08, .08)], .1, (-1.2+.4*i, -1.35, 10.02), 'mahogany', 'yz', b=.012, rot=(0, 0, 0)) if 0 else \
                    box(.1, .24, .2, (-1.2+.4*i, -1.42, 10.06), 'mahogany', b=.02, taper=(1, 1.3))
            # roof slope with standing seams and a round dormer
            for i in range(-4, 5):
                x = i*.34
                top = max(.24, abs(x)*.0+.24)
                t = min(1, (1.66-abs(x))/(1.66-.24))
                a, b = A((x, -1.66, 10.46)), A((x, -1.66+t*1.42, 10.46+t*2.42))
                if t > .1:
                    beam(a, b, .035, .06, 'metal#3a6a5a', (0, -.86, .5))
            with at(0, -1.02, 11.15):
                cyl(.24, .5, (0, .02, 0), 'metal#3a6a5a', axis='y', c=True, seg=24)
                with aim((0, -.24, 0), (0, -1, 0)):
                    lathe([(.15, 0), (.26, 0), (.27, .04), (.2, .08), (.15, .05)], m=cu, seg=28)
                    cyl(.16, .03, m='glow#ffd890*1', seg=24, b=0)
                    for a in (0, 90):
                        box(.3, .025, .03, (0, 0, .025), 'walnut', (0, 0, a), c=True, b=0)
    # entrance
    surround(.9, 1.95, .2, .2, st, (0, -1.24, .54), 9)
    extr(archway(.9, 1.95), .1, (0, -1.2, .54), 'walnut', b=.01)
    for i in range(5):
        box(.15, .04, 1.45, (-.34+.17*i, -1.26, .56), 'mahogany', b=.012)
    for z in (.85, 1.55):
        for s in sides():
            box(.4, .03, .07, (s*.22, -1.285, z), 'blackiron', b=.008)
            for i in range(3):
                rivet((s*(.1+.12*i), -1.3, z+.035), r=.018, m=br)
    torus(.06, .014, (.12, -1.31, 1.25), br, axis='y', seg=18, seg2=6)
    for i in range(3):
        box(1.5-.12*i, .28, .17, (0, -1.9+.24*i, .02+.17*i), st, b=.025)
    for s in sides():
        tube([(s*.75, -1.25, 2.3), (s*.75, -1.5, 2.42), (s*.75, -1.6, 2.3)], .022, 'blackiron', 7)
        box(.17, .17, .26, (s*.75, -1.6, 2.0), 'glow#ffd070*1.5', b=.01)
        for a in sides():
            for b in sides():
                box(.025, .025, .28, (s*.75+a*.085, -1.6+b*.085, 1.99), br, b=0)
        rhull([(s*.75+a*.13, -1.6+b*.13, 2.27) for a in sides() for b in sides()]+[(s*.75, -1.6, 2.4)], cu, .008)
    # roof
    box(3.1, 3.1, .12, (0, 0, 10.24), 'mahogany', b=.02)
    box(3.35, 3.35, .1, (0, 0, 10.36), cu, b=.03)
    hull([(s*a, q*a, z) for s in sides() for q in sides() for a, z in ((1.66, 10.44), (.24, 12.86))], 'metal#3a6a5a')
    for s in sides():
        for q in sides():
            rod((s*1.66, q*1.66, 10.47), (s*.24, q*.24, 12.88), .045, cu)
            lathe([(0, 0), (.1, 0), (.06, .06), (.09, .14), (.05, .24), (0, .42)], (s*1.6, q*1.6, 10.46), br, 16)
    lathe([(0, 0), (.36, 0), (.36, .08), (.26, .14), (.2, .3), (.28, .36), (.24, .46), (.08, .56), (.05, .9), (.1, .96), (.05, 1.04), (.03, 1.6), (0, 1.62)], (0, 0, 12.8), br, 28)
    with node('weathervane', 0, 0, 14.0):
        rod((-.42, 0, 0), (.4, 0, 0), .016, br)
        extr([(.4, -.08), (.62, 0), (.4, .08), (.44, 0)], .02, m=br, b=.002)
        extr([(-.42, 0), (-.66, .16), (-.56, 0), (-.66, -.16)], .02, m=cu, b=.002)
        cog(12, .13, .03, .03, 'gold', 4)
    # steam pipework up both flanks
    for s in sides():
        x = s*1.62
        tube([(s*1.15, .55, .95), (x-s*.12, .55, .95), (x, .55, 1.07), (x, .55, 6.9)], .12, cu, 14, 0)
        lathe([(.12, 0), (.2, .06), (.24, .22), (.22, .34), (.18, .34), (.2, .22), (.1, .08)], (x, .55, 6.85), br, 22)
        for z in (1.5, 3.1, 4.7, 6.3):
            fitting((x, .55, z), (0, 0, 1), .12)
            box(.32, .08, .07, (x-s*.25, .55, z-.03), 'blackiron', b=.01)
        gauge((x, .42, 2.3), (0, -1, 0), .15, val=.4+.2*s)
        handwheel((x+s*.24, .55, 3.9), (s, 0, 0), .17, stem=.16)


@asset('scifi', 'gear-cluster-brass', SP+' factory-automation', 'steampunk cogs mechanism')
def _():
    box(1.72, .52, .05, m='mahogany', b=.012)
    box(1.62, .44, .07, (0, 0, .05), 'walnut', b=.02)
    for s in sides():
        for q in sides():
            ball(.035, (s*.78, q*.2, .0), 'brass', seg=16, rows=8)
            screw((s*.75, q*.17, .118), (0, 0, 1), .014)
    extr(rrect(1.5, 1.32, .06, 5, y=.78), .05, (0, .16, 0), 'darksteel', b=.008)
    fr = rrect(1.54, 1.36, .08, 5, y=.78)
    extr(fr, .07, (0, .155, 0), 'brass', b=.01, holes=[rrect(1.4, 1.22, .04, 5, y=.78)])
    for x in (-.72, -.36, 0, .36, .72):
        for z in (.135, 1.425):
            rivet((x, .118, z), r=.014, m='gold')
    for z in (.45, .78, 1.1):
        for s in sides():
            rivet((s*.735, .118, z), r=.014, m='gold')
    # damascened back plate
    for i in range(5):
        for j in range(4):
            torus(.11, .002, (-.56+.28*i, .134, .33+.29*j), 'steel', axis='y', seg=28, seg2=4)
    for x, z, r, n, m, y, a, k in ((-.3, .62, .36, 20, 'brass', 0, 0, 6), (.21, .84, .235, 13, 'copper', .008, 8, 5), (.44, .46, .2, 11, 'steel', 0, 0, 4),
                                   (-.42, 1.1, .17, 10, 'copper', -.012, 12, 3), (.21, .84, .11, 8, 'gold', -.1, 0, 0), (.5, 1.17, .1, 9, 'brass', .0, 5, 0)):
        cyl(r*.2, .16, (x, .1, z), 'darksteel', axis='y', c=True, seg=18)
        with node('gear_%d' % n, x, y, z):
            with at(rot=(0, a, 0)):
                cog(n, r+.022, .044 if r > .12 else .03, .07, m, k)
        with aim((x, y-.07, z), (0, -1, 0)):
            lathe([(0, 0), (r*.1+.01, 0), (r*.09+.008, .02), (.008, .034), (0, .034)], m='chrome', seg=18)
    # bridge plate holding the two upper arbors
    extr(spline([(.05, 1.0), (.2, 1.02), (.4, 1.24), (.58, 1.3), (.62, 1.2), (.5, 1.08), (.33, .82), (.21, .74), (.1, .82)], 5, True), .02, (0, -.17, 0), 'gold', b=.005)
    for x, z in ((.21, .84), (.5, 1.17)):
        with aim((x, -.18, z), (0, -1, 0)):
            lathe([(0, 0), (.03, 0), (.026, .012), (.012, .012), (.01, .006), (0, .006)], m='gem#c02040', seg=20)
    for x, z in ((.13, .96), (.36, 1.02), (.6, 1.26)):
        screw((x, -.18, z), r=.012, m='steel')
        cyl(.012, .3, (x, -.02, z), 'brass', axis='y', c=True, seg=10)
    # steam line and gauge
    tube([(.68, .06, .12), (.68, .06, .98), (.68, .02, 1.06), (.68, -.04, 1.1)], .03, 'copper', 14, 4)
    fitting((.68, .06, .3), (0, 0, 1), .03)
    fitting((.68, .06, .8), (0, 0, 1), .03)
    cyl(.045, .05, (.68, .06, .12), 'brass', seg=18)
    gauge((.68, -.03, 1.12), (0, -1, 0), .1, val=.55)
    coil((-.62, .06, .2), (-.62, .06, .42), .03, .006, 7, 'steel')
    for z in (.18, .42):
        cyl(.04, .015, (-.62, .06, z), 'brass', seg=16)
    rod((-.62, .06, .13), (-.62, .06, .52), .012, 'steel')


@asset('scifi', 'boiler-steam-pressure', SP+' factory-automation tycoon', 'steampunk furnace engine')
def _():
    c, b = 'copper', 'brass'
    lathe([(0, 0), (.72, 0), (.72, .05), (.68, .08), (0, .08)], m='blackiron', seg=48)
    for a in np.arange(4)*TAU/4+TAU/8:
        tube([polar(.5, a, .5), polar(.56, a, .3), polar(.6, a, .14), polar(.63, a, .08)], [.05, .042, .045, .07], 'blackiron', 10, 4)
        bolt(polar(.68, a+.12, .06), (0, 0, 1), .018)
        bolt(polar(.68, a-.12, .06), (0, 0, 1), .018)
    lathe([(0, .3), (.5, .3), (.6, .33), (.62, .38), (.62, 1.5), (.6, 1.62), (.53, 1.74), (.42, 1.83), (.3, 1.89), (.2, 1.91), (0, 1.92)], m=c, seg=64)
    for z in (.42, .95, 1.48):
        lathe([(.615, -.05), (.645, -.05), (.65, -.035), (.638, -.02), (.638, .02), (.65, .035), (.645, .05), (.615, .05)], (0, 0, z), b, 64)
        rivet_ring(30, .638, z, .015, 'gold')
    for a in (.6, 2.2, 3.7, 5.4):     # lapped seams
        for z0, z1 in ((.49, .89), (1.02, 1.42)):
            p, q = polar(.618, a+(z0 > 1)*.5, z0), polar(.618, a+(z0 > 1)*.5, z1)
            beam(p, q, .08, .014, c, unit(p*[1, 1, 0]))
            for t in np.linspace(.06, .94, 7):
                for d in (-.045, .045):
                    aa = a+(z0 > 1)*.5+d
                    rivet(polar(.627, aa, z0+(z1-z0)*t), polar(1, aa), .009, b)
    # firebox: framed door, hinges, latch, grate glow
    box(.62, .22, .52, (0, -.55, .36), 'blackiron', b=.03)
    extr(rrect(.56, .46, .05, 4, y=.62), .04, (0, -.675, 0), 'iron', b=.008, holes=[archway(.36, .32)+[0, .46]])
    extr(archway(.37, .33), .02, (0, -.655, .455), 'glow#ff6a18*1.8', b=0)
    for i in range(6):
        rod((-.14+.056*i, -.67, .46), (-.14+.056*i, -.67, .77-.02*abs(i-2.5)), .009, 'blackiron')
    for i in range(3):
        blob(.05, (-.1+.1*i, -.655, .48), 'glow#ff9a3a*2', (1, .4, .7), sub=2)
    for x in (-.25, .25):
        for z in (.43, .62, .81):
            bolt((x, -.695, z), r=.013, m=b)
    for z in (.52, .72):
        cyl(.016, .07, (-.31, -.69, z), b, c=True, seg=12)
        box(.1, .012, .03, (-.24, -.7, z-.015), b, b=.003)
    tube([(.2, -.7, .58), (.2, -.74, .6), (.2, -.74, .68), (.2, -.7, .7)], .01, b, 8)
    box(.5, .2, .03, (0, -.74, .33), 'iron', b=.006)
    for i in range(5):
        rock(.05, .045, .04, (-.16+.075*i, -.76+.02*(i % 2), .36), 'black', sub=1)
    # instruments
    for x, z, r, v in ((-.22, 1.22, .135, .45), (.14, 1.24, .1, .7)):
        y = -math.sqrt(.62**2-x*x)
        cyl(.03, .1, (x, y-.02, z), b, axis='y', c=True, seg=14)
        gauge((x, y-.055, z), (0, -1, 0), r, val=v)
    # sight glass
    a = -.75
    p = polar(.7, a, 0)
    for z in (.62, .86):
        rod(polar(.6, a, z), p+[0, 0, z], .016, b)
        extr(circ(.03, 6), .05, tuple(p+[0, 0, z-.025]), b, 'xy', b=.004)
    cyl(.016, .2, tuple(p+[0, 0, .64]), 'glass', seg=14)
    cyl(.012, .12, tuple(p+[0, 0, .64]), 'liquid#3a7bd0', seg=12)
    # chimney
    lathe([(.24, 0), (.24, .04), (.19, .06), (.17, .1), (.165, .62), (.19, .64), (.19, .68), (.165, .7), (.17, .74), (.27, .84), (.28, .9), (.24, .92), (.22, .88), (.12, .72), (0, .72)], (0, .12, 1.84), 'blackiron', 36)
    rivet_ring(10, .215, 0, .014, b) if 0 else [rivet(polar(.215, k*TAU/10, 1.88)+[0, .12, 0], (0, 0, 1), .013, b) for k in range(10)]
    # safety valve
    lathe([(0, 0), (.06, 0), (.06, .03), (.035, .05), (.035, .12), (.055, .14), (.05, .2), (0, .21)], (-.28, -.14, 1.82), b, 20)
    coil((-.28, -.14, 2.03), (-.28, -.14, 2.13), .025, .005, 5)
    beam((-.28, -.14, 2.14), (.0, -.3, 2.16), .025, .012, b)
    ball(.035, (.0, -.3, 2.13), 'blackiron', seg=16, rows=10)
    # outlet pipe with valve wheel, feed pipe with pump
    tube([(.58, 0, 1.3), (.9, 0, 1.3), (.95, 0, 1.25), (.95, 0, .12), (.95, 0, 0)], .062, c, 16, 0)
    for z in (.3, 1.05):
        fitting((.95, 0, z), (0, 0, 1), .062)
    fitting((.74, 0, 1.3), (1, 0, 0), .062)
    lathe([(0, 0), (.13, 0), (.13, .03), (0, .03)], (.95, 0, 0), 'blackiron', 24)
    ball(.11, (.95, 0, .7), b, s=(1, 1, .95), seg=24, rows=14)
    handwheel((.95, -.26, .7), (0, -1, 0), .15, stem=.14)
    tube([(-.58, .1, .6), (-.8, .1, .6), (-.87, .1, .67), (-.87, .1, 1.88), (-.8, .1, 1.95), (-.36, .1, 1.95), (-.3, .1, 1.86)], .045, b, 14, 0)
    for z in (.85, 1.6):
        fitting((-.87, .1, z), (0, 0, 1), .045, c)
    clamp((-.87, .1, 1.25), (0, 0, 1), .05, 'blackiron')
    with at(-.87, .1, 1.1):
        extr(gear(16, .1, .018), .03, (0, -.08, 0), 'gold', b=.003, holes=[circ(.03, 12)])
    extr(rrect(.3, .1, .02, 3, y=1.0), .012, (.3, -.555, -.02), b, rot=(0, 0, 30), b=.003)


@asset('fantasy', 'top-hat-goggles', SP, 'steampunk costume wearable')
def _():
    k, lb = 'cloth#2c2226', 'leather#6a3f22'

    def oval(p, m, sx=.92, sy=1.08, seg=72, soft=60, curl=0):
        q = lathe(p, m=m, seg=seg, soft=soft)
        r = np.hypot(q.local[:, 0], q.local[:, 1])
        q.V[:, 0] *= sx
        q.V[:, 1] *= sy
        if curl:
            f = np.clip((r-.1)/.075, 0, 1.2)
            q.V[:, 2] += curl*f**2*(np.abs(q.V[:, 0])/np.maximum(r, 1e-6))**2-.012*f**2*(np.abs(q.V[:, 1])/np.maximum(r, 1e-6))**2
        return q
    # crown with a slight waist, flat top with a welt, brim rolled up at the sides
    prof = spline([(.1035, .014), (.1, .05), (.0985, .1), (.1015, .16), (.109, .21), (.1165, .238)], 5)
    oval([*prof, (.1185, .243), (.1175, .2485), (.112, .2505), (.06, .2475), (0, .2465)], k)
    brim = [(.095, .012), (.12, .0135), (.15, .0145), (.172, .016), (.176, .013), (.172, .0095), (.15, .008), (.12, .007), (.095, .006), (.0935, .06), (0, .075)]
    oval(brim, k, seg=88, curl=.03)
    rim = lathe([(.1745+.0042*math.cos(t), .0128+.0042*math.sin(t)) for t in np.linspace(-1.5, 4.8, 9)], m='cloth#4a3a3e', seg=88, soft=80)
    r = np.hypot(rim.local[:, 0], rim.local[:, 1])
    f = np.clip((r-.1)/.075, 0, 1.2)
    c_, s_ = np.abs(rim.local[:, 0])/r, np.abs(rim.local[:, 1])/r
    rim.V[:, 2] += .03*f**2*c_**2-.012*f**2*s_**2
    rim.V[:, 0] *= .92
    rim.V[:, 1] *= 1.08
    oval([(.1025, .016), (.106, .016), (.1055, .035), (.1042, .056), (.1, .056)], lb)
    el = lambda a, q, z: A((q*.92*math.sin(a), -q*1.08*math.cos(a), z))
    for z in (.0195, .0525):
        stitches([el(a, .1062, z) for a in np.linspace(0, TAU, 60)[:-1]], 76, .0038, .0005, closed=True)
    # strap buckle at the back
    p = el(math.pi, .1065, .036)
    extr(rrect(.032, .034, .005, 3), .004, tuple(p+[0, .001, 0]), 'brass', holes=[rrect(.02, .022, .003, 3)], b=.001)
    # goggles
    for s in sides():
        a = s*.42
        with aim(el(a, .107, .068), unit(A((math.sin(a), -math.cos(a), .16)))):
            lathe([(0, -.004), (.034, -.004), (.036, .0), (.036, .004), (.032, .007), (.032, .014), (.0365, .016), (.0375, .021), (.0355, .026), (.0305, .027), (.029, .022), (0, .02)], m='brass', seg=44)
            knurl(.0378, .006, (0, 0, .0185), 'copper', 36, depth=.03)
            lathe([(.0295, .02), (.022, .0245), (.011, .027), (0, .0278)], m='gem#1f8f86', seg=32, soft=80)
            for i in range(8):
                screw(polar(.0335, i*TAU/8, .0262), (0, 0, 1), .0021, 'gold')
            for i in range(10):
                box(.004, .0012, .006, tuple(polar(.0322, i*TAU/10, .0075)), 'black', (0, 0, math.degrees(i*TAU/10)+90), b=0)
        b = s*.92
        tube([el(s*x, q, z) for x, q, z in ((.74, .1085, .066), (.95, .1075, .063), (1.5, .106, .058), (2.4, .1055, .05), (3.14, .106, .046))], .0032, lb, 8, 5, flat=2.6)
        extr(rrect(.012, .022, .003, 3), .003, tuple(el(b, .1105, .064)), 'brass', rot=(0, 0, math.degrees(b)), b=.0008)
    tube([el(a, .1125+.004*math.cos(a*5), .071) for a in np.linspace(-.12, .12, 7)], .0036, 'brass', 10, 2)
    # clockwork badge
    for a, z, q, n, m in ((1.62, .062, .024, 14, 'gold'), (1.95, .083, .0165, 10, 'copper'), (1.4, .096, .0125, 9, 'brass')):
        p = el(a, .1055, z)
        with aim(p, A((math.sin(a), -math.cos(a), .06))):
            with at(rot=(90, 0, 0)):
                cog(n, q, q*.2, .0035, m, 4 if q > .015 else 0)
    # feathers with split barbs, tucked behind the badge
    for i, (c, L, t) in enumerate((('#a02a28', .2, 68), ('#1f5f60', .17, 57), ('#c89a4a', .13, 47))):
        p = el(1.9, .108, .05)
        with at(*p, rot=(0, -t, 30+i*16)):
            plume([(0, 0, 0), (L*.4, 0, .004), (L*.8, .01, -.01), (L, .016, -.035)], .024, 58, 'leaf', (c, c), .0032, 1.1, .08, (.0012, .0004), 'bone', .35)


@asset('creatures', 'clockwork-spider-brass', SP+' tower-defense', 'steampunk mechanical enemy')
def _():
    b, c, g, st = 'brass', 'copper', 'gold', 'steel'
    # abdomen: riveted gores under a cut-away with the movement showing
    with at(0, .21, .35, (12, 0, 0)):
        lathe([(0, -.25), (.05, -.243), (.11, -.215), (.17, -.14), (.2, -.03), (.195, .07), (.165, .15), (.12, .21), (.06, .245), (0, .252)], m=b, seg=48, rot=(-90, 0, 0), soft=60)
        for i in range(10):
            a = i*TAU/10+.31
            q = [(r*1.012*math.cos(a), z, r*1.012*math.sin(a)) for r, z in ((.06, -.24), (.125, -.2), (.185, -.09), (.2, 0), (.185, .1), (.12, .21), (.06, .245))]
            tube(q, .0055, c, 6, 4)
        for y, r in ((-.15, .164), (.0, .2005), (.14, .172)):
            lathe([(r, -.012), (r+.012, -.012), (r+.014, 0), (r+.012, .012), (r, .012)], (0, y, 0), c, 48, rot=(-90, 0, 0))
            for i in range(20):
                a = i*TAU/20
                rivet((( r+.012)*math.cos(a), y, (r+.012)*math.sin(a)), (math.cos(a), 0, math.sin(a)), .0055, g)
        with aim((0, -.02, .185), (0, 0, 1)):
            lathe([(.0, 0), (.1, 0), (.1, .022), (.085, .03), (.078, .022), (0, .018)], m=b, seg=36)
            with at(0, 0, .034, (90, 0, 0)):
                cog(16, .066, .012, .01, g, 5)
            with at(.05, .03, .03, (90, 0, 0)):
                cog(9, .03, .007, .009, st, 0)
            for i in range(8):
                screw(polar(.091, i*TAU/8, .027), (0, 0, 1), .0055, st)
    # exhausts and spinnerets
    for s in sides():
        tube([(s*.09, .36, .43), (s*.11, .44, .47), (s*.12, .48, .55)], [.016, .015, .018], c, 12, 4)
        torus(.018, .004, (s*.12, .481, .552), b, rot=(-20, 0, 0), seg=16, seg2=6)
        lathe([(.018, 0), (.014, .03), (.003, .06), (0, .06)], (s*.03, .44, .28), st, 12, rot=(-100, 0, 0))
    with node('key', 0, .47, .36):
        cyl(.013, .1, (0, .02, 0), st, axis='y', c=True, seg=14)
        extr(circ(.022, 6), .014, (0, -.02, 0), b, b=.002)
        for s in sides():
            torus(.034, .0095, (s*.037, .085, 0), st, seg=26, seg2=8)
        ball(.014, (0, .075, 0), st, seg=12, rows=8)
    # thorax and head
    with at(0, -.07, .33):
        lathe([(0, -.1), (.07, -.095), (.112, -.05), (.122, .02), (.1, .085), (.05, .12), (0, .125)], m=c, seg=36, rot=(-90, 0, 0), soft=60)
        extr(spline([(0, -.09), (.07, -.05), (.085, .04), (.03, .1), (-.03, .1), (-.085, .04), (-.07, -.05)], 4, True), .012, (0, 0, .092), b, 'xy', b=.004)
        for i in range(6):
            screw(polar(.055, i*TAU/6+.5, .104), (0, 0, 1), .006, st)
    with at(0, -.2, .345):
        ball(.078, (0, 0, 0), b, s=(1.1, .95, .85), seg=30, rows=18)
        torus(.08, .006, (0, .01, 0), c, axis='y', seg=30, seg2=6)
        for s in sides():
            for x, z, r in ((.034, .012, .026), (.068, .03, .017), (.03, .054, .012), (.012, .068, .008)):
                n = unit(A((s*x, -.062, z)))
                p = n*A((.086, .074, .066))
                with aim(p, n):
                    lathe([(0, 0), (r*1.15, 0), (r*1.2, r*.35), (r*1.0, r*.55), (r*.86, r*.4), (0, r*.3)], m=g, seg=22)
                    ball(r*.84, (0, 0, r*.3), 'glow#ff3a18*1.6', s=(1, 1, .7), seg=16, rows=10, lo=0)
            # chelicerae and fangs
            tube([(s*.03, -.055, -.03), (s*.042, -.09, -.05), (s*.038, -.095, -.085)], [.02, .021, .015], c, 12, 4)
            ball(.017, (s*.038, -.095, -.087), g, seg=14, rows=9)
            tube([(s*.038, -.096, -.09), (s*.03, -.106, -.125), (s*.012, -.095, -.15)], [.011, .008, .0008], st, 10, 4)
            q = [(s*.065, -.04, -.03), (s*.09, -.11, .0), (s*.085, -.16, -.05), (s*.08, -.165, -.1)]
            tube(q, [.01, .009, .008, .004], b, 8, 0)
            for p in q[1:3]:
                ball(.0125, p, g, seg=10, rows=7)
    for s in sides():
        for i in range(4):
            a = math.radians(-50+i*34)
            d = A((s*math.cos(a), math.sin(a), 0))
            u = A((-d[1], d[0], 0))
            p0 = A((0, -.05, .32))+d*.105
            p1, p2, p3, p4 = p0+d*.05+[0, 0, .01], p0+d*.24+[0, 0, .24], p0+d*.45+[0, 0, .03], p0+d*.55-[0, 0, .31]
            rod(p0-d*.02, p1, .024, c)
            for q in sides():     # twin femur rails with a piston between
                beam(p1+u*q*.014, p2+u*q*.014, .006, .026, b, unit(np.cross(u, p2-p1)))
            m = p1+(p2-p1)*.52
            rod(p1+(p2-p1)*.1, m, .0095, c)
            rod(m, p2-(p2-p1)*.05, .0055, 'chrome')
            tube([p2, (p2+p3)/2+[0, 0, .012], p3], [.015, .018, .012], c, 10, 4)
            coil(p2+(p3-p2)*.3+[0, 0, .006], p2+(p3-p2)*.62+[0, 0, .006], .02, .003, 6, g)
            tube([p3, p3+(p4-p3)*.5+d*.02, p4], [.0125, .009, .0012], st, 9, 4)
            for p, r in ((p1, .026), (p2, .025), (p3, .019)):
                cyl(r, .042, m=b, rot=(0, 0, 0)) if 0 else None
                with aim(p, u):
                    lathe([(0, -.024), (r*.7, -.024), (r, -.018), (r, .018), (r*.7, .024), (0, .024)], m=g, seg=18)
                    for q in sides():
                        extr(circ(r*.4, 6), .006, (0, 0, q*.025-.003), st, 'xy', b=0)


@asset('vehicles', 'monowheel-steam', SP+' physics-driving arcade-racer', 'steampunk one wheel bike')
def _():
    b, c, lt = 'brass', 'copper', 'leather#5e3420'
    Z = .95
    with node('wheel', 0, 0, Z):
        tyre(.95, .15, .84, kind='mud', seg=72, lugs=44)
        lathe([(.845, -.055), (.86, -.05), (.86, .05), (.845, .055), (.8, .045), (.79, .02), (.77, .02), (.77, -.02), (.79, -.02), (.8, -.045), (.845, -.055)], m=b, seg=72, axis='x')
        for i in ring(60, .772, axis='x'):
            box(.034, .024, .016, (0, 0, -.006), 'steel', c=True, b=.003)
        for i in range(30):
            a = i*TAU/30
            for s in sides():
                rivet((s*.05, .825*math.cos(a), .825*math.sin(a)), (s, 0, 0), .009, 'gold')
    # inner frame: twin hoops with cross ties and guide rollers
    for s in sides():
        torus(.665, .017, (s*.075, 0, Z), c, axis='x', seg=64, seg2=9)
    for a in np.arange(14)*TAU/14:
        q = (0, .665*math.cos(a), Z+.665*math.sin(a))
        rod((-.075, q[1], q[2]), (.075, q[1], q[2]), .009, b)
    for a in (-1.95, -1.2, .35, 2.8, 1.57):
        q = A((0, .708*math.cos(a), Z+.708*math.sin(a)))
        with at(*q):
            lathe([(0, -.03), (.052, -.03), (.056, -.022), (.042, -.014), (.042, .014), (.056, .022), (.052, .03), (0, .03)], m='steel', seg=26, axis='x')
            rod((-.095, 0, 0), (.095, 0, 0), .012, b)
        for s in sides():
            beam((s*.088, .62*math.cos(a), Z+.62*math.sin(a)), (s*.088, .735*math.cos(a), Z+.735*math.sin(a)), .05, .01, b, (1, 0, 0))
            bolt((s*.094, q[1], q[2]), (s, 0, 0), .014, 'steel')
    # deck and saddle
    for s in sides():
        tube([(s*.075, .6, .66), (s*.13, .42, .56), (s*.14, 0, .5), (s*.13, -.32, .46), (s*.075, -.58, .62)], .021, c, 12, 5)
    for y in (-.25, 0, .3):
        rod((-.14, y, .49+.12*max(0, y)), (.14, y, .49+.12*max(0, y)), .014, b)
    sh = lambda u, v: ((u-.5)*(.17+.14*v)*(1-.25*v**6), -.17+.4*v, .69+.05*v**3-.06*(abs(u-.5)*2)**2.4-.03*math.sin(math.pi*v)+.02*(1-v))
    sheet(sh, 20, 20, lt, .03)
    stitches([sh(.09, v) for v in np.linspace(.05, .95, 12)], 26, .009, .0012, lift=(0, 0, .016))
    stitches([sh(.91, v) for v in np.linspace(.05, .95, 12)], 26, .009, .0012, lift=(0, 0, .016))
    with at(0, .27, .82, (76, 0, 0)):
        cushion(.27, .26, .07, m=lt, tufts=(3, 3))
    for s in sides():
        coil((s*.075, .17, .53), (s*.075, .17, .69), .024, .005, 6)
        rod((s*.1, .24, .72), (s*.1, .3, .55), .009, b)
    rod((0, -.08, .5), (0, -.08, .67), .016, 'steel')
    # engine: boiler, cylinder, flywheel with belt
    with at(0, .34, .4):
        lathe([(0, -.2), (.07, -.195), (.12, -.17), (.135, -.13), (.135, .13), (.12, .17), (.07, .195), (0, .2)], m=c, seg=40, axis='x')
        for x in (-.12, 0, .12):
            lathe([(.13, -.012), (.146, -.012), (.146, .012), (.13, .012)], (x, 0, 0), b, 40, axis='x')
            for i in range(16):
                a = i*TAU/16
                rivet((x, .146*math.cos(a), .146*math.sin(a)), (0, math.cos(a), math.sin(a)), .006, 'gold')
        gauge((-.2, 0, .0), (-1, 0, 0), .07, val=.6)
    for s in sides():
        tube([(s*.13, .43, .44), (s*.2, .53, .5), (s*.22, .6, .7), (s*.215, .62, 1.0)], [.022, .022, .026, .026], b, 14, 5)
        lathe([(.026, 0), (.045, .05), (.05, .1), (.042, .1), (.02, .03)], (s*.215, .62, .99), c, 20)
        for q in ((s*.2, .53, .5), (s*.22, .61, .85)):
            fitting(q, (0, .2 if q[2] < .6 else 0, 1), .026, 'gold', nut=False)
        # finned cylinder driving a crank
        for i in range(7):
            cyl(.05, .007, (s*.19, .12-.018*i, .42), 'iron', axis='y', c=True, seg=20)
        cyl(.036, .15, (s*.19, .07, .42), 'darksteel', axis='y', c=True, seg=16)
        rod((s*.19, .0, .42), (s*.19, -.2, .42), .01, 'chrome')
    with at(.19, -.24, .42):
        with at(rot=(0, 0, 90)):
            cog(24, .09, .012, .025, b, 5)
    # steering column, bars, controls, lamp
    tube([(0, -.42, .48), (0, -.4, .75), (0, -.33, 1.02)], .018, b, 12, 4)
    tube([(-.27, -.2, 1.05), (-.22, -.3, 1.07), (-.08, -.34, 1.04), (.08, -.34, 1.04), (.22, -.3, 1.07), (.27, -.2, 1.05)], .0125, b, 10, 5)
    for s in sides():
        with aim((s*.278, -.175, 1.047), (s*.25, .95, -.1)):
            grip(.017, .11, m=lt, turns=9, at_=(0, 0, -.03))
        tube([(s*.235, -.29, 1.075), (s*.25, -.27, 1.045), (s*.265, -.17, 1.02)], .004, 'chrome', 6)
        tube([(s*.23, -.29, 1.07), (s*.16, -.42, .95), (s*.05, -.42, .7), (s*.1, -.1, .5)], .005, 'black', 6, 5)
        extr(rrect(.1, .13, .02, 3), .012, (s*.19, -.27, .43), 'blackiron', 'xy', b=.003)
        for i in range(4):
            box(.09, .008, .006, (s*.19, -.31+.028*i, .442), 'rubber', b=0)
        rod((s*.13, -.27, .455), (s*.15, -.27, .435), .012, b)
    gauge((0, -.36, 1.06), (0, .5, 1), .042, val=.4, screws=4)
    lamp((0, -.53, .84), (0, -1, -.05), .075, b)
    beam((0, -.4, .78), (0, -.5, .84), .03, .02, b)
    tube([(.13, .1, .44), (.2, .2, .36), (.32, .34, .12), (.33, .35, .015)], [.012, .012, .011, .014], 'steel', 9, 4)
    cyl(.035, .012, (.33, .35, 0), 'steel', seg=18)


@asset('tools', 'pressure-gauge-valve-panel', SP+' factory-automation escape-room-and-hidden-object', 'steampunk pipes puzzle wall')
def _():
    b, c = 'brass', 'copper'
    for i in range(5):
        box(1.36, .05, .194, (0, .02, .02+.198*i), 'walnut', b=.008, grain='x')
    for s in sides():
        box(.075, .085, 1.04, (s*.68, .005, 0), b, b=.012)
        for z in np.linspace(.06, .98, 8):
            rivet((s*.68, -.037, z), r=.013, m='gold')
    for z in (0, .985):
        box(1.43, .09, .055, (0, .005, z), 'blackiron', b=.01)
        for x in np.linspace(-.58, .58, 7):
            bolt((x, -.04, z+.027), r=.011)
    y = -.115
    tube([(-.55, y, .0), (-.55, y, .5), (-.5, y, .55), (.45, y, .55), (.5, y, .6), (.5, y, 1.04)], .034, c, 16, 0)
    tube([(-.2, y, .55), (-.2, y, 1.04)], .03, c, 16, 0)
    tube([(.1, y-.002, 0), (.1, y-.002, .25), (.15, y-.002, .3), (.45, y-.002, .3), (.5, y-.002, .35), (.5, y-.002, .55)], .034, b, 16, 0)
    for p, d in (((-.55, y, .08), (0, 0, 1)), ((-.38, y, .55), (1, 0, 0)), ((-.02, y, .55), (1, 0, 0)), ((.34, y, .55), (1, 0, 0)), ((.1, y, .1), (0, 0, 1)), ((.24, y, .3), (1, 0, 0)), ((.5, y, .97), (0, 0, 1)), ((-.2, y, .95), (0, 0, 1))):
        fitting(p, d, .034, 'gold' if d[0] else b)
    for p in ((-.2, y, .55), (.5, y, .55)):
        ball(.05, p, b, seg=22, rows=14)
    for x, z in ((-.55, .23), (.1, .19), (.5, .8)):
        clamp((x, y, z), (0, 0, 1), .036, 'blackiron')
        box(.04, .09, .03, (x, -.05, z-.015), 'blackiron', b=.004)
    for x, z, r, v in ((-.2, .76, .125, .35), (.14, .8, .15, .62), (-.52, .82, .1, .2)):
        rod((x, y if x == -.2 else -.02, z), (x, -.17, z), .02, b)
        if x != -.2:
            rod((x, y+.03, z), (x, y+.03, .55), .014, c)
        gauge((x, -.155, z), (0, -1, 0), r, val=v)
    for i, (x, z, r) in enumerate(((-.55, .35, .1), (.32, .3, .11))):
        with aim((x, y, z), (0, -1, 0)):
            lathe([(0, 0), (.052, 0), (.052, .03), (.036, .045), (.03, .075), (0, .075)], m=b, seg=26)
            for k in range(6):
                bolt(polar(.043, k*TAU/6, .032), (0, 0, 1), .005, washer=False)
        with node('valve_%d' % i, x, -.235, z):
            handwheel((0, 0, 0), (0, -1, 0), r, stem=.03)
    # knife switch
    box(.2, .03, .3, (-.18, -.02, .1), 'black', b=.008)
    for z in (.15, .34):
        for s in sides():
            box(.012, .05, .035, (-.18+s*.045, -.055, z), c, b=.003)
        screw((-.24, -.036, z+.02), r=.009)
        screw((-.12, -.036, z+.02), r=.009)
    with node('lever', -.18, -.06, .17):
        for s in sides():
            beam((s*.045, 0, 0), (s*.045, -.15, .13), .009, .024, c, (0, .6, .8))
        beam((-.05, -.15, .13), (.05, -.15, .13), .02, .02, 'black')
        tube([(0, -.15, .13), (0, -.2, .175), (0, -.235, .2)], [.011, .017, .013], 'gloss#1a1a1e', 14, 4)
    # indicator lamps in caged holders
    for x, q in ((.42, '#5aff8a'), (.52, '#ffb02a'), (.62, '#ff4a2a')):
        with aim((x, -.02, .12), (0, -1, 0)):
            lathe([(0, 0), (.034, 0), (.034, .012), (.027, .018), (.027, .026), (0, .026)], m=b, seg=24)
            ball(.021, (0, 0, .026), 'glow'+q+'*1.5', s=(1, 1, 1.3), seg=18, rows=10, lo=0)
            for k in range(3):
                tube([polar(.027, k*TAU/6, .02), polar(.025, k*TAU/6, .046), (0, 0, .062), polar(.025, k*TAU/6+math.pi, .046), polar(.027, k*TAU/6+math.pi, .02)], .0022, b, 5, 4)
        extr(rrect(.07, .024, .004, 2), .006, (x, -.02, .06), b, b=.001)
        screw((x-.027, -.024, .06), r=.003, m='steel')
        screw((x+.027, -.024, .06), r=.003, m='steel')
    extr(rrect(.3, .075, .012, 3), .008, (.14, -.022, .44), b, b=.002)
    text('DANGER', .032, (.14, -.029, .424), 'black', t=.003)


@asset('home', 'edison-bulb-lamp', SP+' life-sim', 'steampunk pipe light desk')
def _():
    k, b = 'iron#4a4a4e', 'brass'
    lathe([(0, 0), (.092, 0), (.096, .004), (.096, .012), (.09, .018), (.08, .021), (.0, .022)], m='walnut', seg=56)
    lathe([(.082, 0), (.084, -.003), (.03, -.004), (0, -.004)], m='rubber', seg=30) if 0 else None
    lathe([(0, 0), (.034, 0), (.034, .005), (.02, .008), (.018, .02), (0, .02)], (0, 0, .021), k, 32)
    for i in range(4):
        screw(polar(.027, i*TAU/4+.4, .026), (0, 0, 1), .0036, 'steel')
    R = .0105
    lathe([(0, 0), (R, 0), (R, .26), (0, .26)], (0, 0, .03), k, 24)

    def elbow(p, d0, d1, r=R):
        """Cast elbow with beaded ends between two pipe directions."""
        p, d0, d1 = A(p), A(d0), A(d1)
        tube([p+d0*r*2.1, p+d0*r*.9, p+(d0+d1)*r*.3, p+d1*r*.9, p+d1*r*2.1], r*1.32, k, 18, 6)
        for d in (d0, d1):
            with aim(p+d*r*2.1, d):
                lathe([(r, -r*.35), (r*1.6, -r*.35), (r*1.7, 0), (r*1.6, r*.35), (r, r*.35)], m=k, seg=24)
    elbow((0, 0, .3), (0, 0, -1.), (1., 0, 0))
    cyl(R, .09, (.06, 0, .3), k, axis='x', c=True, seg=24)
    elbow((.12, 0, .3), (-1., 0, 0), (0, 0, -1.))
    # tee with tap
    ball(R*1.7, (0, 0, .13), k, seg=26, rows=16)
    for z in (.108, .152):
        lathe([(R, -.004), (R*1.6, -.004), (R*1.7, 0), (R*1.6, .004), (R, .004)], (0, 0, z), k, 24)
    lathe([(.0, 0), (.011, 0), (.011, .012), (.008, .016), (.008, .022), (0, .022)], (0, -.012, .13), b, 20, rot=(90, 0, 0))
    with node('switch', 0, -.044, .13):
        handwheel((0, 0, 0), (0, -1, 0), .026, stem=.006)
    for z in (.055, .225):
        fitting((0, 0, z), (0, 0, 1), R, b)
    fitting((.06, 0, .3), (1, 0, 0), R, b)
    # socket, cage collar, bulb with filament on a glass stem
    with at(.12, 0, .3):
        lathe([(0, -.022), (.012, -.022), (.014, -.026), (.019, -.03), (.021, -.036), (.021, -.052), (.0185, -.056), (.0, -.056)][::-1], m=b, seg=36)
        knurl(.0212, .008, (0, 0, -.044), b, 30, depth=.03)
        for i in range(3):
            lathe([(.0125, -.0015), (.0145, 0), (.0125, .0015)], (0, 0, -.0585-.0032*i), 'chrome', 22)
        lathe([(0, -.168), (.004, -.1675), (.01, -.163), (.022, -.15), (.0305, -.132), (.032, -.115), (.028, -.096), (.0195, -.078), (.0145, -.068), (.013, -.06)], m='glass#ffe9c0', seg=44, soft=80)
        lathe([(0, -.172), (.0018, -.17), (.0035, -.166), (0, -.164)], m='glass#ffe9c0', seg=12)
        lathe([(0, -.112), (.0035, -.11), (.0028, -.09), (.0045, -.07), (.0075, -.062), (0, -.062)], m='glass', seg=14)
        for s in sides():
            tube([(s*.003, 0, -.064), (s*.004, 0, -.1), (s*.011, 0, -.106)], .0005, 'steel', 5)
        q = [(.0125*math.cos(i*TAU/12+.1), .0125*math.sin(i*TAU/12+.1), -.09 if i % 2 else -.142) for i in range(12)]
        tube(q, .0008, 'glow#ffb040*2.2', 6, 0)
        for i in range(6):
            p = q[2*i+1]
            rod((0, 0, -.1), p, .0003, 'steel', seg=4)
    # braided flex to a plug
    twist([(0, .03, .012), (0, .09, .004), (.05, .14, .004), (-.03, .18, .004), (-.1, .16, .004)], .0032, 'cloth#6a3a1c', strands=2)
    cyl(.004, .03, (0, .07, .01), b, axis='y', c=True, seg=12) if 0 else None
    with aim((-.115, .156, .008), (-1, -.2, 0)):
        lathe([(0, -.014), (.004, -.012), (.0075, 0), (.0095, .01), (.0095, .016), (0, .016)], m='black', seg=22)
        for s in sides():
            rod((s*.0045, 0, .015), (s*.0045, 0, .03), .0012, b)


@asset('tools', 'pocket-watch-open', SP+' escape-room-and-hidden-object visual-novel', 'gold time antique chain')
def _():
    g = 'gold'
    with at(0, 0, .0085):
        lathe([(0, -.0085), (.012, -.0083), (.021, -.0072), (.0262, -.0045), (.0275, -.0025), (.0275, .0015), (.0283, .0022), (.0283, .0036), (.0272, .0048), (.026, .0058), (.0245, .0058), (.0238, .0042), (0, .0042)], m=g, seg=72)
        for i in range(90):     # coin edge
            a = i*TAU/90
            box(.0006, .0011, .0034, tuple(polar(.0276, a, -.0022)), g, (0, 0, math.degrees(a)+90), b=0)
        cyl(.0237, .0006, (0, 0, .004), 'gloss#f8f2e0', seg=60, b=0)
        ticks(.0228, 60, .0014, .00018, z=.0047, a0=0, a1=360, skip=True)
        torus(.0229, .00012, (0, 0, .0047), 'black', seg=60, seg2=4)
        torus(.021, .0001, (0, 0, .0047), 'black', seg=60, seg2=4)
        R = ('III', 'IIII', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', 'XI', 'XII', 'I', 'II')
        for i, t in enumerate(R):
            a = i*TAU/12
            with at(.018*math.cos(a), -.018*math.sin(a), .0047, (0, 0, -90-i*30+0)):
                k = .0009
                x = -sum({'I': 1, 'V': 2.2, 'X': 2.2}[q] for q in t)*k/2
                for q in t:
                    w = {'I': 1, 'V': 2.2, 'X': 2.2}[q]*k
                    xc = x+w/2
                    if q == 'I':
                        box(.00036, .0036, .00012, (xc, 0, 0), 'black', b=0)
                    else:
                        for s in sides():
                            d = .0007 if q == 'X' else .00042
                            box(.0003, .0037, .00012, (xc+(0 if q == 'X' else s*.0004), 0, 0), 'black', (0, 0, s*(22 if q == 'X' else -13)), b=0)
                    x += w
        with at(0, -.0105, .0046):
            lathe([(0, 0), (.0058, 0), (.006, .0002), (.0056, .0003), (.0054, .0001), (0, .0001)], m='gloss#ece4cc', seg=36)
            ticks(.0052, 12, .0009, .00014, z=.0002, a0=0, a1=360, major=3, skip=True)
            with node('second_hand', 0, -.0, .0005):
                box(.00016, .0052, .00012, (0, .0012, 0), 'black', (0, 0, 40), b=0)
        for nm, L, w, a, z in (('hour_hand', .0115, .0011, 50, .0052), ('minute_hand', .0185, .0009, -58, .0056)):
            with node(nm, 0, 0, z):
                with at(rot=(0, 0, a)):
                    extr([(-w*.3, -.003), (w*.3, -.003), (w*.25, L*.5), (w, L*.62), (w*.25, L*.74), (0, L), (-w*.25, L*.74), (-w, L*.62), (-w*.25, L*.5)], .00016, m='gloss#1a2a4a', plane='xy', b=0)
        cyl(.0009, .0014, (0, 0, .0048), g, seg=14, b=.0002)
        lathe([(.0246, 0), (.02, .0016), (.01, .0028), (0, .0031)], (0, 0, .0052), 'glass', 48, soft=80)
        # pendant, crown, bow
        lathe([(.0052, 0), (.0042, .0012), (.0036, .004), (.0042, .0052), (0, .0052)], (0, .0268, 0), g, 24, rot=(-90, 0, 0))
        knurl(.0043, .0048, (0, .0352, 0), g, 18, 'y', .07)
        lathe([(0, 0), (.003, 0), (.0022, .0012), (0, .0014)], (0, .0376, 0), g, 18, rot=(-90, 0, 0))
        tube([(.0044, .0305, 0), (.0078, .034, 0), (.0088, .041, 0), (.005, .0475, 0), (0, .049, 0), (-.005, .0475, 0), (-.0088, .041, 0), (-.0078, .034, 0), (-.0044, .0305, 0)], .0011, g, 10, 5)
        cyl(.0014, .009, (-.0284, 0, .0036), g, axis='y', c=True, seg=14)
        with node('lid', -.0284, 0, .0036, (0, -108, 0)):
            X = .0284
            lathe([(0, .0052), (.012, .0049), (.021, .0036), (.0268, .0008), (.0282, -.0002), (.0278, -.0012), (.0262, -.0006), (.02, .002), (.012, .0032), (0, .0036)], (X, 0, 0), g, 72)
            torus(.0205, .0005, (X, 0, .0041), g, seg=60, seg2=6)
            for i in range(24):    # engine-turned rays and a compass star
                a = i*TAU/24
                rod(A((X, 0, .0053))+polar(.009, a), A((X, 0, .0044))+polar(.0195, a), .00022, g, seg=4)
            for q, r, m in ((0, .0085, 'copper'), (45, .006, g)):
                with at(X, 0, .0051, (0, 0, q)):
                    hull([(r, 0, 0), (-r, 0, 0), (0, r, 0), (0, -r, 0), (r*.16, r*.16, 0), (-r*.16, r*.16, 0), (r*.16, -r*.16, 0), (-r*.16, -r*.16, 0), (0, 0, .0009)], m) if 0 else \
                        extr(star(4, r, r*.24, 90), .0007, m=m, plane='xy', b=.0002)
            # portrait inside
            lathe([(.0165, 0), (.0178, 0), (.0178, -.0008), (.0165, -.0008), (.0165, 0)][::-1], (X, 0, .0026), 'copper', 48)
    # trace chain that settles on the table, ending in a T bar
    P = path([(0, .0572, .0075), (.006, .068, .0022), (.02, .078, .0018), (.045, .075, .0018), (.06, .06, .0018), (.055, .042, .0018), (.07, .026, .0018)], 34)
    for i, (p, q) in enumerate(zip(P, P[1:])):
        d = unit(q-p)
        u = unit(np.cross((0, 0, 1), d))
        w = u if i % 2 else A((0, 0, 1.))
        w = unit(w-d*(w @ d))
        k = np.arange(12)*TAU/12
        m = (p+q)/2
        L = np.linalg.norm(q-p)
        tube(m+np.cos(k)[:, None]*d*L*.78+np.sin(k)[:, None]*w*L*.42, .00058, g, 6, 0, True)
    e = P[-1]
    lathe([(0, -.012), (.0013, -.0115), (.0008, -.009), (.0011, 0), (.0008, .009), (.0013, .0115), (0, .012)], tuple(e+[.001, -.001, .0002]), g, 14, rot=(90, 0, 60))


# ---- underwater
UW = 'open-world-adventure survival-crafting fishing'


@asset('vehicles', 'bathysphere-diving-bell', UW, 'underwater submarine deep sea')
def _():
    y_ = 'paint#e0a820'
    ball(.9, (0, 0, 1.25), y_, seg=48, rows=30); [torus(.9*math.cos(e), .03, (0, 0, 1.25+.9*math.sin(e)), 'steel', seg=48, seg2=7) for e in (-.55, .55)]
    for a, r in ((0, .42), (72, .24), (-72, .24)):
        with at(0, 0, 1.25, (0, 0, a)):
            k = -math.sqrt(.9**2-r*r)
            cyl(r, .12, (0, k, 0), 'steel', axis='y', c=True, seg=36); ball(r*.86, (0, k-.03, 0), 'gem#6ac0d8', s=(1, .35, 1), seg=30, rows=16); [cyl(.022, .03, (r*.93*math.cos(q), k-.06, r*.93*math.sin(q)), 'brass', axis='y', c=True, seg=8) for q in np.arange(12)*TAU/12]
    cyl(.32, .14, (0, 0, 2.1), 'steel', seg=32); torus(.13, .02, (0, 0, 2.3), 'gloss#c8302a', seg=24, seg2=7); [rod((0, 0, 2.3), (.13*math.cos(a), .13*math.sin(a), 2.3), .014, 'gloss#c8302a') for a in (0, 2.1, 4.2)]; rod((0, 0, 2.2), (0, 0, 2.32), .025, 'steel'); [tube([(s*.5, .3, 1.85), (s*.45, .2, 2.4), (0, 0, 2.75)], .02, 'steel', 6, 0) for s in sides()]; torus(.09, .025, (0, 0, 2.83), 'steel', axis='y', seg=20, seg2=8)
    [rod((.6*math.cos(a), .6*math.sin(a), .75), (.95*math.cos(a), .95*math.sin(a), .08), .05, 'steel') for a in np.arange(4)*TAU/4+.785]; torus(.95, .06, (0, 0, .08), 'steel', seg=40, seg2=9); [(cyl(.12, .16, (s*.62, -.72, 1.88), 'gunmetal', axis='y', c=True, seg=22), cyl(.1, .02, (s*.62, -.81, 1.88), 'glow#fff8dc*2', axis='y', c=True, seg=22), rod((s*.5, -.5, 1.8), (s*.62, -.7, 1.88), .025, 'steel')) for s in sides()]; [cyl(.12, .7, (s*.98, .1, .9), 'steel', seg=20) for s in sides()]


@asset('nature', 'giant-clam-pearl', UW+' puzzle-platformer', 'underwater shell treasure')
def _():
    n = 11
    def shell(u, v):
        a = (u-.5)*2.7
        r = v*(1+.07*math.cos((u-.5)*TAU*n/2*1.0))
        rib = math.cos((u-.5)*TAU*n/2)
        return (.62*r*math.sin(a), .34-.78*r*math.cos(a)+.0, .27*math.sin(min(1, v)*math.pi*.62)+.035*rib*v+.0)
    with at(0, 0, .3, (180, 0, 0)):
        with at(0, 0, 0):
            sheet(lambda u, v: (shell(u, v)[0], -shell(u, v)[1], shell(u, v)[2]), 66, 14, 'ceramic#b8a0c8', .03)
    with node('lid', 0, .34, .34, (-38, 0, 0)):
        with at(0, -.34, 0):
            sheet(shell, 66, 14, 'ceramic#b8a0c8', .03)
    tube([(.52*math.sin(a), .3-.62*math.cos(a), .27+.03*math.sin(a*13)) for a in np.linspace(-1.3, 1.3, 40)], .055, 'skin#e07ab0', 10, 2); ball(.42, (0, .02, .2), 'skin#e8a0b8', s=(1, .9, .22), seg=30, rows=12); ball(.13, (0, -.1, .38), 'gloss#fbf6f0', seg=32, rows=20)
    rock(1.3, 1.0, .16, (0, 0, -.03), 'stone#7a8a8a', sub=2); [tube([(x, y, .02), (x+.04, y, .2), (x-.03, y-.02, .38), (x+.03, y, .52)], [.02, .03, .025, .003], 'leaf#4a8a5a', 6, flat=.3) for x, y in ((-.62, .2), (-.55, .33), (.62, .25), (.55, -.3))]


@asset('nature', 'kelp-forest-tall', UW, 'underwater seaweed ocean')
def _():
    rock(1.5, 1.2, .3, (0, 0, -.05), 'stone#6a7470', sub=3); rock(.6, .5, .4, (.5, .3, 0), 'stone#6a7470', sub=2)
    for i in range(7):
        x, y = .5*math.cos(i*2.4)*math.sqrt(i/6), .4*math.sin(i*2.4)*math.sqrt(i/6)
        H = rand(2.0, 3.4)
        p = [(x+.13*math.sin(t*5+i)*t, y+.1*math.cos(t*4+i*2)*t, .15+H*t) for t in np.linspace(0, 1, 12)]
        tube(p, .018, 'leaf#5a6a2a', 7, 2)
        for k in range(int(H*8)):
            t = .08+.92*k/(H*8); q = np.array([np.interp(t, np.linspace(0, 1, 12), [w[j] for w in p]) for j in range(3)]); a = k*137
            ball(.026, tuple(q+[.03*math.cos(math.radians(a)), .03*math.sin(math.radians(a)), 0]), 'gloss#a89a3a', s=(1, 1, 1.4), seg=8, rows=6); leaf(rand(.32, .5), .09, tuple(q+[.03*math.cos(math.radians(a)), .03*math.sin(math.radians(a)), .02]), 'leaf', (0, -rand(15, 50), a), droop=.35, t=.0, fold=.08, tint=('#5a7a2a', '#a8a03a'))
    [fish_at(*q) for q in ((.55, -.35, 1.2, 40), (-.5, -.4, 1.9, -30), (-.35, .5, .9, 100))]


def fish_at(x, y, z, a, c='#f0a030', L=.22):
    with at(*(x, y, z), (0, 0, a), L):
        fish(1, [(.02, .03, 0, 0), (.09, .2, .3, 0), (.07, .16, .6, 0), (.02, .05, 1, 0)], m='scale'+c, fin='leaf#e06a20', eye=.05)


@asset('nature', 'sea-anemone-cluster', UW, 'underwater reef clown fish')
def _():
    rock(1.1, .9, .28, (0, 0, -.04), 'stone#7a7a80', sub=3)
    for x, y, r, c, t2 in ((-.2, .05, .17, '#c85a9a', '#f8c0e0'), (.24, .1, .14, '#5a9a7a', '#c8f0b0'), (.06, -.26, .12, '#d8803a', '#f8e0a0')):
        with at(x, y, .16):
            lathe([(0, 0), (r*.8, 0), (r*.75, .1), (r, .17), (r*.8, .19), (0, .17)], m='skin'+c, seg=24)
            for i in range(34):
                q = math.sqrt((i+.5)/34)*r*.95; a = i*2.4; w = rand(-.3, .3); d = np.array((math.cos(a+w), math.sin(a+w)))*q
                h = rand(.16, .24); tube([(d[0], d[1], .16), (d[0]*1.25, d[1]*1.25, .16+h*.55), (d[0]*1.7, d[1]*1.7, .16+h)], [.013, .012, .01], 'skin'+c, 6, 2); ball(.0155, (d[0]*1.7, d[1]*1.7, .16+h), 'skin'+t2, seg=8, rows=6)
    fish_at(-.05, -.18, .55, 60, '#f07820', .16); fish_at(.35, -.1, .5, -20, '#f07820', .13)


@asset('nature', 'hydrothermal-vent-smoker', UW+' space-exploration', 'deep sea volcanic underwater')
def _():
    rock(2.0, 1.7, .5, (0, 0, -.08), 'stone#3a3634', sub=3)
    for x, y, h, r in ((0, .1, 1.9, .28), (-.5, -.1, 1.15, .2), (.48, -.05, .85, .18), (.2, -.5, .5, .14)):
        for i in range(int(h/.2)):
            z = .2+i*.2*(h/(int(h/.2)*.2)); q = r*(1.15-.5*(z/h))*rand(.9, 1.12)
            rock(q*2.1, q*2.1, .34, (x+rand(-.03, .03), y+rand(-.03, .03), z-.1), 'stone'+pick('#4a4440', '#6a5644', '#7a5a3a'), sub=1)
        cyl(r*.45, .06, (x, y, h+.12), 'glow#ff6a1a*1.5', seg=12); [blob(r*(.38+.13*k), (x+.05*k*math.sin(k+x), y+.04*k, h+.28+k*.2), 'plaster#4a4a50', n=.35, sub=2) for k in range(4)]
    for i in range(20):
        a = rand(0, 6.28); q = rand(.55, .9); x, y = q*math.cos(a), q*.85*math.sin(a); h = rand(.25, .5)
        tube([(x, y, .05), (x*1.05, y*1.05, h*.6), (x*1.08, y*1.08, h)], .018, 'bone', 7); lathe([(0, 0), (.016, .005), (.024, .05), (0, .07)], (x*1.08, y*1.08, h-.01), 'gloss#d8302a', 9)


@asset('fantasy', 'trident-coral-golden', UW+' open-world-rpg', 'underwater sea king weapon')
def _():
    g = 'gold'
    rock(.55, .5, .25, (0, 0, -.02), 'stone#6a8088', sub=3); rod((0, 0, .1), (0, 0, 1.7), .022, g, .019); [torus(.022, .008, (0, 0, z), 'gloss#2a9a9a', seg=18, seg2=6) for z in (.6, .7, 1.1, 1.2, 1.6)]; None
    lathe([(0, 0), (.03, 0), (.05, .05), (.03, .1), (0, .1)], (0, 0, 1.68), g, 22); ball(.032, (0, -.035, 1.73), 'gem#2ac0c0', seg=18, rows=12)
    for x in (-1, 0, 1):
        if x:
            tube([(0, 0, 1.76), (x*.1, 0, 1.77), (x*.16, 0, 1.86), (x*.15, 0, 2.02)], [.018, .018, .017, .014], g, 10, 5)
        z0 = 2.0 if x else 1.75; z1 = 2.2 if x else 2.34
        if not x: rod((0, 0, 1.76), (0, 0, 2.14), .017, g)
        extr([(-.0, 0), (.012, 0), (.012, .04), (.038, .02), (0, .17), (-.038, .02), (-.012, .04), (-.012, 0)], .014, (x*.15, 0, z1-.17), g, b=.003)
    [tube([(x, y, .12), (x*1.4, y*1.4, .3), (x*1.5+.05, y*1.6, .45)], [.02, .017, .012], 'plaster#e85a6a', 8) for x, y in ((.12, .06), (-.13, .04), (.02, -.14))]; [tube([(x*1.4, y*1.4, .3), (x*1.8, y*1.4, .42)], [.015, .01], 'plaster#e85a6a', 8) for x, y in ((.12, .06), (-.13, .04), (.02, -.14))]; extr(star(5, .07, .03), .02, (.16, -.13, .2), 'gloss#f0a040', rot=(-40, 0, 20))


@asset('vehicles', 'underwater-scooter-diver', UW, 'sea propulsion electric')
def _():
    y = 'plastic#e8b020'
    with at(0, 0, .22):
        lathe([(0, -.42), (.06, -.41), (.13, -.34), (.15, -.2), (.15, .1), (.11, .24), (.05, .28), (0, .28)], m=y, seg=34, rot=(-90, 0, 0), sm=1); [torus(.152, .008, (0, q, 0), 'black', axis='y', seg=34, seg2=6) for q in (-.2, .08)]; cyl(.075, .02, (0, -.395, 0), 'glow#e8faff*1.7', axis='y', c=True, seg=24)
        lathe([(.2, 0), (.215, .01), (.21, .14), (.19, .14), (.185, .01), (.2, 0)], (0, .22, 0), 'black', 38, (-90, 0, 0)); [beam((.1*math.cos(a), .2, .1*math.sin(a)), (.19*math.cos(a), .28, .19*math.sin(a)), .03, .012, 'black') for a in np.arange(4)*TAU/4+.785]
        with node('propeller', 0, .29, 0):
            cyl(.03, .06, m='chrome', axis='y', c=True); [box(.13, .008, .05, (.08*math.cos(a), 0, .08*math.sin(a)), 'chrome', (0 if a == 0 else 0, -math.degrees(a), 0), c=True, b=.003) for a in np.arange(3)*TAU/3]
        for s in sides():
            tube([(s*.13, -.02, .06), (s*.24, -.0, .1), (s*.27, .1, .08), (s*.25, .14, .02), (s*.15, .08, .0)], .015, 'black', 9); box(.03, .02, .02, (s*.27, .06, .115), 'gloss#d8302a', b=.004); beam((s*.13, -.1, -.05), (s*.22, .0, -.21), .1, .012, y, (0, 1, 0))
        box(.09, .06, .02, (0, .02, .145), 'black', b=.005); box(.07, .04, .004, (0, .02, .164), 'glow#4affa0*1.2', b=0)


@asset('creatures', 'lobster-red-ocean', UW, 'sea crustacean claws')
def _():
    r = 'gloss#c82a1c'
    loft([np.c_[x*w, np.full(len(x), y), .1+z*h] for x, z in [np.array(circ(1, 18)).T] for y, w, h in ((-.27, .02, .02), (-.22, .05, .045), (-.1, .08, .07), (.02, .085, .07), (.06, .07, .06))], r)
    for i in range(6):
        y = .07+i*.055; w = .075-.007*i
        loft([np.c_[x*w*q, np.full(len(x), y+d), .1-.006*i+z*w*.72*q] for x, z in [np.array(circ(1, 16)).T] for d, q in ((0, .86), (.02, 1), (.058, .95), (.062, .8))], r); [tube([(s*w*.85, y+.03, .085-.006*i), (s*(w+.02), y+.045, .06-.004*i)], [.01, .002], r, 6) for s in sides()]
    [leaf(.13, .08, (0, .4, .065), r, (0, -4, 90+q*32), droop=.05, t=.01, fold=.03) for q in (-2, -1, 0, 1, 2)]
    for s in sides():
        tube([(s*.05, -.17, .09), (s*.15, -.22, .1), (s*.17, -.32, .1), (s*.15, -.38, .1)], [.017, .02, .02, .024], r, 10, 5); big = 1.0 if s > 0 else .82
        with at(*(s*.15, -.38, .1), (0, 0, s*-8), big):
            sdf([((0, -.03, 0), (0, -.13, 0), .035, .06, '#ffffff'), ((s*.03, -.16, 0), (s*.02, -.28, .0), .035, .008, '#ffffff'), ((-s*.04, -.15, 0), (-s*.035, -.25, .0), .022, .007, '#ffffff')], .01, 44, r)
        [tube([(s*.06, -.12+i*.045, .08), (s*.17, -.14+i*.07, .13), (s*.24, -.14+i*.09, .01)], [.011, .01, .003], r, 7) for i in range(4)]; tube([(s*.02, -.25, .11), (s*.1, -.45, .22), (s*.3, -.5, .3), (s*.45, -.3, .3)], [.007, .005, .003, .001], r, 6); rod((s*.025, -.23, .13), (s*.04, -.265, .155), .006, r); ball(.012, (s*.042, -.27, .16), 'black', seg=10, rows=7)


@asset('nature', 'nautilus-shell-spiral', UW, 'sea fossil spiral beach')
def _():
    n = 60
    P, R = [], []
    for i in range(n):
        t = i/(n-1)*TAU*2.4
        q = .012*math.exp(.17*t)
        P.append((-q*1.35*math.cos(t), 0, q*1.35*math.sin(t))); R.append(q*.78)
    lo = min(p[2]-r for p, r in zip(P, R))
    V = [(p[0], p[1], p[2]-lo) for p in P]
    tube(V, R, 'gloss#f0e4d0', 22, 0, flat=1) ; d = np.array(V[-1])-V[-2]; d /= np.linalg.norm(d)
    for i in range(22, n-6, 2):
        a, b = np.array(V[i]), np.array(V[i+1]); u = (b-a)/np.linalg.norm(b-a); c0 = np.array((0, 0, -lo)); o = a-c0; o /= np.linalg.norm(o)
        for s in sides():
            tube([a+(o*math.cos(q)+np.array((0, s, 0))*math.sin(q))*R[i]*1.012+u*.012*math.sin(q*2) for q in np.linspace(.0, 1.9, 7)], [R[i]*k for k in (.1, .11, .1, .09, .07, .05, .01)], 'gloss#a8502a', 6, 2, flat=.5)
    e = np.array(V[-1]); ball(R[-1]*.9, tuple(e+d*.003), 'gloss#e8c8b0', s=(1, 1, 1), seg=24, rows=14); [tube([tuple(e+d*.02+np.array((0, math.cos(a), 0))*.02), tuple(e+d*.07+np.array((0, math.cos(a), 0))*.035+[0, 0, .01*math.sin(a)]), tuple(e+d*.11+np.array((0, math.cos(a), 0))*.03+[0, 0, -.02+.02*math.sin(a)])], [.008, .007, .001], 'skin#e8a080', 7) for a in np.arange(9)*TAU/9]
    [(ball(.011, tuple(e+[0, s*R[-1]*.86, .035]), 'white', seg=12, rows=8), ball(.006, tuple(e+[0, s*(R[-1]*.86+.008), .035]), 'black', seg=8, rows=6)) for s in sides()]


@asset('nature', 'conch-shell-beach-set', UW+' life-sim', 'seashell sand starfish summer')
def _():
    sheet(lambda u, v: ((u-.5)*.6, (v-.5)*.45, .012+.006*math.sin(u*14)*math.sin(v*11)), 24, 18, 'sand', .02); n = 44
    with at(-.08, .02, .06, (0, 78, 25)):
        P, R = [], []
        for i in range(n):
            t = i/(n-1); a = t*TAU*4.5; q = .003+.036*t**1.7
            P.append((q*math.cos(a), q*math.sin(a), .13-.2*t**1.15)); R.append(.004+.034*t**1.6)
        tube(P, R, 'gloss#f0c8a8', 14, 0); [rod(tuple(np.array(P[i])*[1, 1, 1]), tuple(np.array(P[i])+np.array((math.cos(i/(n-1)*TAU*4.5), math.sin(i/(n-1)*TAU*4.5), .15))*R[i]*1.75), R[i]*.42, 'gloss#e8a888', .001, 7) for i in range(18, n, 2)]
        t = np.array(P[-1]); loft([[(t[0]+(.026+.0*z)*math.cos(q)*w, t[1]+.02*math.sin(q)*w, z) for q in np.arange(16)*TAU/16] for z, w in ((-.06, 1.3), (-.09, 1.5), (-.13, .9), (-.16, .2))], 'gloss#f08a90')
    with at(.13, -.08, .018, (0, 0, 20)):
        sheet(lambda u, v: (.075*v*math.sin((u-.5)*2.4)*(1+.03*math.cos(u*TAU*9)), .075*v*math.cos((u-.5)*2.4)-.03, .024*math.sin(v*2.6)+.0035*v*math.cos(u*TAU*9)), 54, 9, 'gloss#e8907a', .004); [box(.035, .014, .008, (0, -.032, 0), 'gloss#e8907a', b=.003)]
    extr(star(5, .06, .024), .018, (.17, .1, .024), 'plaster#e8803a', 'xy', b=.007); [ball(rand(.008, .016), (rand(-.25, .25), rand(-.18, .18), .018), 'gloss'+pick('#8a8a90', '#d8d0c8', '#a87a6a'), s=(1, .8, .5), seg=10, rows=6) for _ in range(12)]
    lathe([(0, .055), (.006, .045), (.004, .042), (.011, .03), (.009, .027), (.017, .012), (.013, .004), (0, 0)], (.0, -.14, .03), 'gloss#c8905a', 18, (80, 0, 40))
