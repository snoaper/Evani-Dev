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
            extr(archway(.62, 1.35), .05, (0, -1.206, 3.42), 'glow#ffd890*1.1', b=0)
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
                box(.34, .22, .16, (s*1.24, -1.34, 10.05), br, b=.03)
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
                                mark(.026, .15, (j-(n-1)/2)*.05, 0, .008)
                    for i in range(16):
                        rivet(polar(1.06, i*TAU/16, .09), (0, 0, 1), .028, 'gold')
                with node(f'hands_{k}', 0, -.09, 0):
                    extr([(-.05, -.2), (.05, -.2), (.02, 0), (.045, .5), (0, .8), (-.045, .5), (-.02, 0)], .02, (0, -.05, 0), 'black', b=.003, rot=(0, 40, 0))
                    extr([(-.06, -.16), (.06, -.16), (.025, 0), (.07, .3), (0, .55), (-.07, .3), (-.025, 0)], .02, (0, -.015, 0), 'black', b=.003, rot=(0, -60, 0))
                    with aim((0, 0, 0), (0, -1, 0)):
                        lathe([(0, 0), (.07, 0), (.07, .07), (.04, .1), (0, .1)], m=br, seg=20)
            # cornice brackets
            for i in range(7):
                box(.1, .24, .2, (-1.2+.4*i, -1.42, 10.045), 'mahogany', b=.02, taper=(1, 1.3))
            # roof slope with standing seams and a round dormer
            for i in range(-4, 5):
                x = i*.34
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
    [rivet(polar(.215, k*TAU/10, 1.88)+[0, .12, 0], (0, 0, 1), .013, b) for k in range(10)]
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
    k, lb = 'felt#2c2226', 'hide#6a3f22'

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
    oval(brim, k, seg=64, curl=.03)
    rim = lathe([(.1745+.0042*math.cos(t), .0128+.0042*math.sin(t)) for t in np.linspace(-1.5, 4.8, 9)], m='weave#4a3a3e', seg=64, soft=80)
    r = np.hypot(rim.local[:, 0], rim.local[:, 1])
    f = np.clip((r-.1)/.075, 0, 1.2)
    c_, s_ = np.abs(rim.local[:, 0])/r, np.abs(rim.local[:, 1])/r
    rim.V[:, 2] += .03*f**2*c_**2-.012*f**2*s_**2
    rim.V[:, 0] *= .92
    rim.V[:, 1] *= 1.08
    oval([(.1025, .016), (.106, .016), (.1055, .035), (.1042, .056), (.1, .056)], lb)
    el = lambda a, q, z: A((q*.92*math.sin(a), -q*1.08*math.cos(a), z))
    for z in (.0195, .0525):
        stitches([el(a, .1062, z) for a in np.linspace(0, TAU, 60)[:-1]], 44, .0045, .0005, closed=True)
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
        a = -a
        p = el(a, .1055, z)
        with aim(p, A((math.sin(a), -math.cos(a), .06))):
            with at(rot=(90, 0, 0)):
                cog(n, q, q*.2, .0035, m, 4 if q > .015 else 0)
    # feathers with split barbs, tucked behind the badge
    for i, (c, L, t) in enumerate((('#a02a28', .2, 68), ('#1f5f60', .17, 57), ('#c89a4a', .13, 47))):
        p = el(-1.9, .108, .05)
        with at(*p, rot=(0, -t, 150-i*16)):
            plume(path([(0, 0, 0), (L*.4, 0, .004), (L*.8, .01, -.01), (L, .016, -.035)], 14), .024, 58, 'leaf', (c, c), .0032, 1.1, .08, (.0012, .0004), 'bone', .35)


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
                with aim(p, u):
                    lathe([(0, -.024), (r*.7, -.024), (r, -.018), (r, .018), (r*.7, .024), (0, .024)], m=g, seg=18)
                    for q in sides():
                        extr(circ(r*.4, 6), .006, (0, 0, q*.025-.003), st, 'xy', b=0)


@asset('vehicles', 'monowheel-steam', SP+' physics-driving arcade-racer', 'steampunk one wheel bike')
def _():
    b, c, lt = 'brass', 'copper', 'hide#5e3420'
    Z = .95
    with node('wheel', 0, 0, Z):
        tyre(.95, .15, .84, kind='mud', seg=72, lugs=56)
        lathe([(.845, -.055), (.86, -.05), (.86, .05), (.845, .055), (.8, .045), (.79, .02), (.77, .02), (.77, -.02), (.79, -.02), (.8, -.045), (.845, -.055)], m=b, seg=72, axis='x')
        for i in ring(40, .772, axis='x'):
            box(.034, .024, .016, (0, 0, -.006), 'steel', c=True, b=.003)
        for i in range(20):
            a = i*TAU/20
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


@asset('characters', 'diver-brass-suit', SP+' survival-horror', 'steampunk underwater vintage', 42000)
def _():
    from batch_04_lib import figure
    cv = '#a8884e'
    AR = (((-.33, .0, 1.14), (-.36, -.12, .92)), ((.33, -.02, 1.15), (.35, -.23, 1.02)))
    L = [((s*.14, -.03, .51), (s*.175, .02, .13)) for s in sides()]
    f = figure(1.78, 1.14, top=cv, low=cv, shoe='#3a2a1c', m='canvas', lm='canvas', arms=AR, feet=L, grips=(None, (0, -1., 0)), curl=(.45, .85), glove='#7a4a28', belt=None, pads=.018, chest=.0, headed=False, laces=False, shaft=.0, hem=.0)
    h, l = f['h'], f['l']/f['h']
    B, C = 'brass', 'copper'
    with at(s=h):
        # corselet: breastplate, bolted collar, front hooks
        lathe([(.102, 1.6), (.112, 1.575), (.128, 1.56), (.13, 1.545), (.118, 1.535)], (0, .01, 0), B, 60)
        g_ = lambda u, v: (lambda a, w, d, z: (w*math.sin(a), .01-d*math.cos(a), z))(u*TAU, float(np.interp(v, [0, .2, .55, 1], [.12, .17, .245, .262])), float(np.interp(v, [0, .2, .55, 1], [.12, .145, .165, .17])), float(np.interp(v, [0, .2, .55, 1], [1.545, 1.505, 1.44, 1.35]))-.045*v*math.cos(2*u*TAU)*-1*.6)
        sheet(g_, 64, 14, C, .008, soft=75)
        for v, r in ((1, .012), (.86, .006)):
            tube([tuple(A(g_(u, v))*[1.01, 1.01, 1]) for u in np.linspace(0, 1, 61)[:-1]], r, B, 9, 0, True)
        for i in range(16):
            p, n = A(g_((i+.5)/16, .93)), unit(A(g_((i+.5)/16, .93))*[1, 1, 0])
            bolt(tuple(p+n*.008), tuple(n+[0, 0, .45]), .012, B)
        extr(rrect(.1, .055, .01, 3), .008, (0, -.178, 1.375), B, b=.002, rot=(-14, 0, 0)); text('NO 12', .024, (0, -.186, 1.366), 'black', t=.002, rot=(-14, 0, 0))
        # helmet: spun copper bonnet with four lights, grilles, valves
        z = 1.72
        q = ball(.172, (0, .01, z), C, s=(1, 1.03, 1.05), seg=60, rows=40)
        for z_, r in ((1.573, .137), (1.592, .133)):
            torus(r, .011, (0, .01, z_), B, seg=56, seg2=9)
        for i in range(12):
            bolt((.146*math.cos(i*TAU/12), .01+.146*math.sin(i*TAU/12), 1.58), (math.cos(i*TAU/12), math.sin(i*TAU/12), .4), .01, B, washer=False)
        def port(yaw, pitch, R, wing=True):
            d = A((math.sin(math.radians(yaw))*math.cos(math.radians(pitch)), -math.cos(math.radians(yaw))*math.cos(math.radians(pitch)), math.sin(math.radians(pitch))))
            with aim(tuple(A((0, .01, z))+d*.158), tuple(d)):
                lathe([(R*.8, -.02), (R*1.22, -.02), (R*1.25, .004), (R*1.12, .012), (R*1.1, .034), (R*.96, .042), (R*.84, .036), (R*.8, .02), (R*.8, -.02)], m=B, seg=48)
                lathe([(0, .018), (R*.6, .016), (R*.82, .01), (R*.82, .004), (0, .004)], m='gem#1f5a62', seg=40)
                for i in range(10):
                    lathe([(0, 0), (.006, 0), (.0045, .004), (0, .005)], (*polar(R*1.17, i*TAU/10+.2)[:2], .008), B, 10)
                n = 3 if R > .055 else 2
                for i in range(n):
                    x = (i-(n-1)/2)*R*.5
                    y = math.sqrt(max(0, (R*.95)**2-x*x))
                    for a, b in (((x, -y), (x, y)), ((-y, x), (y, x))):
                        tube([(a[0], a[1], .036), (a[0]*.5, a[1]*.5, .05) if a[0] == b[0] else (a[0]*.5, a[1]*.5, .05), ((a[0]+b[0])/2, (a[1]+b[1])/2, .054), ((b[0]+x*(a[0] == b[0]))/2 if a[0] == b[0] else b[0]*.5, b[1]*.5 if a[0] == b[0] else b[1], .05), (b[0], b[1], .036)], .004, B, 7, 3)
        port(0, 0, .072); port(82, 4, .056); port(-82, 4, .056); port(0, 60, .046)
        for s in sides():
            with aim((s*.118, .11, z+.03), (s*.75, .7, .1)):
                lathe([(0, 0), (.026, 0), (.028, .012), (.02, .02), (.018, .05), (.026, .054), (.026, .066), (0, .07)], m=B, seg=26); extr(circ(.021, 6), .014, (0, 0, .034), 'steel', 'xy', b=.002)
        handwheel((.125, -.095, z-.075), (.75, -.6, -.1), .022, B, 4, .02)
        P = path([(-.17, .16, z+.035), (-.25, .24, z+.05), (-.32, .33, z-.12), (-.28, .36, 1.2), (-.12, .3, 1.02)], 60)
        hose([tuple(p) for p in P[::6]], .02, 60); tube([(.17, .16, z+.035), (.24, .23, z+.03), (.26, .28, 1.4), (.14, .27, 1.3)], .011, 'rope#8a6a3c', 8, 6)
        # air bottles in a cradle
        for s in sides():
            with at(s*.085, .235, .92):
                lathe([(0, -.03), (.03, -.028), (.07, -.005), (.078, .03), (.078, .37), (.068, .41), (.034, .435), (.022, .44), (.022, .47), (0, .47)], m=B, seg=40, sm=1, soft=60)
                for z_ in (.06, .32):
                    torus(.079, .007, (0, 0, z_), 'leather#3a2416', seg=36, seg2=6)
                for z_ in (.12, .19, .26):
                    torus(.0782, .0022, (0, 0, z_), C, seg=36, seg2=5)
        rod((-.085, .235, 1.385), (.085, .235, 1.385), .009, C); gauge((0, .3, 1.33), (0, 1, .1), .032, B, .6)
        # harness, lead weights, crotch strap, knife
        for s in sides():
            tube([(s*.17, -.16, 1.36), (s*.13, -.165, 1.2), (s*.1, -.15, 1.04)], .02, 'leather#4a2c18', 8, 5, flat=.3); tube([(s*.17, .16, 1.36), (s*.12, .15, 1.2), (s*.12, .14, 1.02)], .02, 'leather#4a2c18', 8, 5, flat=.3)
            rbox(.04, .014, .032, (s*.122, -.176, 1.16), B, r=.005)
        wrap([(1.045, .186, .15, .008), (.975, .19, .154, .008)], 'leather#4a2c18', 0, 360, 54, 4, .01, mat_edge='leather#2c1a0e')
        for i, a in enumerate((-62, -34, 34, 62)):
            t = math.radians(a)
            with at(.2*math.sin(t), .008-.164*math.cos(t), .955, (0, 0, a)):
                rbox(.075, .045, .11, (0, -.012, 0), 'metal#5a5e64', r=.012); text('8', .04, (0, -.0365, .035), 'metal#8a8e94', t=.004)
        extr(rrect(.07, .065, .01, 3), .012, (0, -.16, 1.01), B, b=.003, holes=[rrect(.045, .04, .005, 2)]); rod((0, -.164, .985), (0, -.164, 1.03), .004, B)
        # rubber cuffs with clamps, padded knees, lead boots
        for e, w_ in AR:
            d = A(w_)-A(e)
            sleeve(e, w_, [(.72, .058), (.76, .063), (.94, .058), (.99, .062), (1.02, .055)], 'rubber#2a2420', 30)
            for t in (.79, .92):
                with aim(tuple(A(e)+d*t), tuple(d)):
                    torus(.0625, .005, m=B, seg=30, seg2=6); rbox(.02, .012, .014, (.0, -.066, -.007), B, r=.003)
        for k_, a_ in L:
            for i in range(3):
                with aim(tuple(A(k_)+[0, 0, .03-.035*i]), tuple(A(a_)-A(k_))):
                    torus(.077-.002*i, .012, m='canvas#8a6c3a', seg=32, seg2=8)
            with at(a_[0], a_[1]-.045, 0, (0, 0, math.copysign(9, a_[0]))):
                sole = A([(-.052, .1), (-.06, .02), (-.062, -.08), (-.05, -.135), (0, -.155), (.05, -.135), (.062, -.08), (.06, .02), (.052, .1), (0, .115)]); sole = A(spline(list(map(tuple, sole)), 3, True))
                extr(sole, .034, (0, 0, .017), 'metal#5a5e64', 'xy', b=.006); extr(sole*.97, .012, (0, 0, .039), 'leather#2c1a0e', 'xy', b=.003)
                loft([np.c_[sole*[q, qy]+[0, dy], np.full(len(sole), z_)] for z_, q, qy, dy in ((.045, .94, .94, 0), (.075, .95, .93, .004), (.105, .84, .72, .026), (.14, .74, .5, .045), (.2, .76, .44, .046), (.21, .74, .43, .046))], 'leather#5a3a20', sm=1, soft=65)
                loft([np.c_[sole[(sole[:, 1] < -.04)]*[q, q], np.full((sole[:, 1] < -.04).sum(), z_)] for z_, q in ((.045, 1.0), (.075, 1.0), (.1, .86))], B, soft=50)
                for z_ in (.12, .17):
                    rbox(.1, .11, .018, (0, .042, z_), 'leather#2c1a0e', r=.006); rbox(.026, .012, .024, (0, -.016, z_-.003), B, r=.004)
        with at(-.2, .02, .8, (0, 0, -80)):
            loft([[(x*.018, y*.009, z_) for x, y in rrect(2, 2, .6, 3)] for z_ in (0, .02, .17)], 'leather#3a2416'); lathe([(0, .17), (.02, .172), (.02, .18), (.01, .184), (.012, .23), (.016, .275), (0, .28)], m=B, seg=18)
        # caged lantern
        with at(l[0], l[1], l[2]-.02):
            torus(.042, .006, (0, 0, -.026), B, axis='x', seg=26, seg2=7)
            with at(0, 0, -.31):
                lathe([(0, 0), (.062, 0), (.068, .008), (.064, .022), (.05, .03), (0, .03)], m=B, seg=40); lathe([(.05, .16), (.068, .166), (.064, .184), (.036, .208), (.022, .216), (.02, .238), (0, .242)], m=B, seg=40)
                lathe([(.044, .03), (.053, .06), (.053, .13), (.045, .16)], m='glass#ffe8b0', seg=34); lathe([(0, .03), (.012, .032), (.018, .06), (.022, .09), (.014, .12), (0, .13)], m='glow#ffcf6a*2', seg=20, sm=1)
                for i in range(6):
                    a = i*TAU/6
                    tube([(.054*math.cos(a), .054*math.sin(a), .024), (.064*math.cos(a), .064*math.sin(a), .095), (.054*math.cos(a), .054*math.sin(a), .168)], .0032, B, 7, 4)
                torus(.0635, .003, (0, 0, .095), B, seg=36, seg2=5)


@asset('tools', 'pressure-gauge-valve-panel', SP+' factory-automation escape-room-and-hidden-object', 'steampunk pipes puzzle wall')
def _():
    b, c = 'brass', 'copper'
    for i in range(5):
        box(1.36, .05, .194, (0, .02, .02+.198*i), 'walnut', b=.008, grain='x')
    for s in sides():
        box(.075, .085, 1.03, (s*.68, .005, .004), b, b=.012)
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
    extr(rrect(.3, .075, .012, 3), .008, (.13, -.022, .407), b, b=.002)
    text('DANGER', .032, (.13, -.029, .391), 'black', t=.003)


@asset('home', 'edison-bulb-lamp', SP+' life-sim', 'steampunk pipe light desk')
def _():
    k, b = 'iron#4a4a4e', 'brass'
    lathe([(0, 0), (.092, 0), (.096, .004), (.096, .012), (.09, .018), (.08, .021), (.0, .022)], m='walnut', seg=56)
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
                        mark(.00036, .0036, xc)
                    else:
                        for s in sides():
                            d = .0007 if q == 'X' else .00042
                            mark(.0003, .0037, xc+(0 if q == 'X' else s*.0004), 0, .00004*(s > 0), a=s*(22 if q == 'X' else -13))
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
                    extr(star(4, r, r*.24, 90), .0007+.0003*(q > 0), m=m, plane='xy', b=.0002)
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
    y_, st = 'enamel#d99a1c', 'steel'
    ball(.9, (0, 0, 1.25), y_, seg=56, rows=34)
    with at(0, 0, 1.25):
        for e in (-.6, .6):
            R, z = .9*math.cos(e), .9*math.sin(e)
            lathe([(R*.99, z-.045), (R+.035, z-.045), (R+.045, z-.03), (R+.045, z+.03), (R+.035, z+.045), (R*.99, z+.045)], m=st, seg=64)
            rivet_ring(28, R+.045, z, .016, st)
        lathe([(.89, -.075), (.985, -.075), (.99, -.065), (.99, -.008), (.98, 0), (.99, .008), (.99, .065), (.985, .075), (.89, .075)], m='metal#5a5f66', seg=64)
        for i in range(26):
            for s in sides():
                bolt(polar(.945, i*TAU/26, s*.076), (0, 0, s), .02, st, washer=False)
        for a in np.arange(5)*TAU/5+.63:
            tube([(.905*math.cos(e)*math.cos(a), .905*math.cos(e)*math.sin(a), .905*math.sin(e)) for e in np.linspace(.66, 1.2, 6)], .018, y_, 8, 3)
    for a, r in ((0, .4), (72, .23), (-72, .23), (180, .23)):
        with at(0, 0, 1.25, (0, 0, a)):
            k = math.sqrt(.9**2-r*r)
            with aim((0, -k, 0), (0, -1, 0)):
                lathe([(r*.7, -.12), (r*1.16, -.08), (r*1.16, .02), (r*1.12, .035), (r*1.1, .07), (r*1.05, .085), (r*.88, .085), (r*.84, .06), (r*.82, -.08), (r*.7, -.12)], m='bronze', seg=52)
                cyl(r*.84, .02, (0, 0, -.1), 'gloss#0e2a36', seg=36, b=0)
                lathe([(r*.86, 0), (r*.6, r*.13), (r*.3, r*.2), (0, r*.22)], (0, 0, .04), 'glass#a8e4f4', 36, soft=80)
                for i in range(12):
                    bolt(polar(r*.97, i*TAU/12, .082), (0, 0, 1), r*.055, 'brass')
                for s in sides():
                    bolt((s*r*1.0, r*.95, .03), (0, 0, 1), r*.05, st)
                if r > .3:       # hinged storm guard bars and a seated silhouette of instruments
                    for x in (-.45, 0, .45):
                        tube([(x*r, -r*math.sqrt(1-x*x)*1.02, .08), (x*r, -r*.5, .2), (x*r, r*.5, .2), (x*r, r*math.sqrt(1-x*x)*1.02, .08)], .014, st, 9, 4)
                    for x, c in ((-.14, '#ffb040'), (0, '#5affa0'), (.14, '#ff5a3a')):
                        ball(.022, (x, -.12, -.07), 'glow'+c+'*1.5', seg=10, rows=6)
                    box(.36, .06, .03, (0, -.2, -.09), 'gunmetal')
    # top hatch
    with at(0, 0, 2.12):
        lathe([(.36, -.1), (.38, 0), (.38, .05), (.34, .07), (.34, .1), (.36, .11), (.36, .15), (.3, .19), (.12, .235), (0, .24)], m=st, seg=44)
        for i in range(8):
            a = i*TAU/8+.2
            with at(*polar(.37, a, .1), rot=(0, 0, math.degrees(a))):
                box(.09, .06, .06, (0, 0, -.03), 'metal#5a5f66', b=.01)
                cyl(.014, .1, (.02, 0, 0), 'brass', seg=10)
                extr(circ(.024, 6), .025, (.02, 0, .08), 'brass', 'xy', b=.003)
        handwheel((0, 0, .36), (0, 0, 1), .15, stem=.1)
    # lifting yoke, shackle and wire rope
    for s in sides():
        with at(s*.56, .0, 1.94, (0, s*28, 0)):
            box(.05, .16, .16, (0, 0, -.02), st, b=.015)
            cyl(.03, .1, (0, 0, .09), 'metal#5a5f66', axis='x', c=True, seg=14)
        twist([(s*.6, 0, 2.02), (s*.42, 0, 2.42), (s*.05, 0, 2.88)], .02, 'iron#7a7d82', turns=5)
        twist([(0, s*.62, 2.0), (0, s*.42, 2.42), (0, s*.05, 2.88)], .02, 'iron#7a7d82', turns=5)
        box(.12, .05, .14, (0, s*.6, 1.93), st, b=.012)
    torus(.085, .024, (0, 0, 2.95), st, axis='y', seg=30, seg2=10)
    ball(.05, (0, 0, 2.87), 'metal#5a5f66', seg=16, rows=10)
    # lamps in cages
    for s in sides():
        p = A((s*.7, -.66, 1.95))
        tube([(s*.5, -.46, 1.85), (s*.6, -.55, 1.93), tuple(p+[0, .08, 0])], .026, st, 10, 4)
        lamp(p, (s*.12, -1, -.18), .125, 'gunmetal', 'glow#fff4d0*1.7', depth=1.1)
        with aim(p+A((s*.12, -1, -.18))*.05, (s*.12, -1, -.18)):
            for a in range(3):
                q = a*TAU/6
                tube([polar(.13, q, -.03), polar(.11, q, .05), polar(.05, q, .09), polar(-.05, q, .09), polar(-.11, q, .05), polar(-.13, q, -.03)], .006, st, 6, 3)
    # gas bottles strapped to the flanks
    for s in sides():
        for d in (.1, .36):
            x = s*(1.05-.07*(d > .2))
            lathe([(0, 0), (.06, .005), (.1, .04), (.105, .09), (.105, .62), (.08, .72), (.035, .76), (.035, .8), (0, .8)], (x, d, .82), 'enamel#7d8a92', 26)
            lathe([(0, 0), (.028, 0), (.028, .05), (.018, .06), (0, .06)], (x, d, 1.62), 'brass', 14)
            for z in (.98, 1.34):
                lathe([(.104, 0), (.114, 0), (.114, .05), (.104, .05)], (x, d, z), 'iron', 26)
        for z in (1.0, 1.36):
            beam((s*.82, .23, z), (s*.98, .23, z+.006), .3, .04, st, (0, 0, 1))
        tube([(s*1.05, .1, 1.67), (s*1.0, .1, 1.78), (s*.75, .1, 1.8)], .014, 'copper', 9, 4)
    # landing frame
    for a in np.arange(4)*TAU/4+TAU/8:
        tube([polar(.62, a, .66), polar(.84, a, .5), polar(.98, a, .14)], [.05, .05, .055], st, 14, 4)
        rod(polar(.42, a, .5), polar(.95, a, .2), .022, st)
        with at(*polar(1.0, a, 0)):
            lathe([(0, 0), (.13, 0), (.13, .03), (.07, .06), (.055, .14), (0, .14)], m='metal#5a5f66', seg=26)
    torus(.97, .032, (0, 0, .2), st, seg=64, seg2=10)
    torus(.6, .024, (0, 0, .42), st, seg=48, seg2=8)
    for i in range(6):
        a = i*TAU/6
        rhull([polar(r, a+d, z) for r in (.28, .5) for d in (-.32, .32) for z in (.2, .34)], 'iron', .02)
    # grab arm
    tube([(.36, -.72, .82), (.44, -.95, .7), (.36, -1.16, .78)], .03, st, 12, 4)
    ball(.045, (.44, -.95, .7), 'brass', seg=16, rows=10)
    for a in (0, 120, 240):
        with aim((.36, -1.16, .78), (-.3, -1, .3), a):
            tube([(0, 0, 0), (.05, 0, .05), (.055, 0, .11), (.012, 0, .16)], [.016, .015, .012, .005], 'gunmetal', 8, 4)


@asset('nature', 'giant-clam-pearl', UW+' puzzle-platformer', 'underwater shell treasure')
def _():
    W, L, H, N = .66, .72, .3, 5

    def shell(s):
        def f(u, v):
            a = (u-.5)*2.75
            e = v**.8
            fold = math.cos(a*11.4)
            r = e*(1+.07*fold*v*v)
            x, y = W*(r*math.sin(a)*(1+.06*e)+.34*(1-min(r, 1))*(2*u-1)), -L*r*math.cos(a)*.98
            bowl = H*math.sin(math.pi*min(1, e*.985+.003))**.62*(1-.22*abs(math.sin(a))**3)
            scute = .012*max(0, math.sin(v*30))**4*v*(.4+.6*max(0, fold*s))
            return x, y, s*(bowl+scute)+.06*fold*v**2.2
        return f

    def tone(inner):
        def c(p):
            r = np.hypot(p[:, 0]/W, p[:, 1]/L)
            k = .5+.35*np.sin(r*34)+.15*np.sin(p[:, 0]*40)
            o = ramp(k*.6+.3*r, '#7a6a5a', '#c9b49a', '#ece0cc')
            return o
        return c

    def lining(p):
        r = np.hypot(p[:, 0]/W, p[:, 1]/L)
        return ramp(r+.08*np.sin(p[:, 0]*9+p[:, 1]*12), '#f6e8ec', '#f8f0ea', '#d8c4dc')
    for s in sides():
        ctx = node('lid', 0, .36, .36, (-37, 0, 0)) if s > 0 else at(0, .36, .36, (4, 0, 0))
        with ctx:
            f = shell(s)
            paint(sheet(f, 96, 26, 'ceramic', .0, soft=70) if s > 0 else sheet(lambda u, v: f(1-u, v), 96, 26, 'ceramic', 0, soft=70), tone(0))
            g = lambda u, v, f=f, s=s: tuple(A(f(u, v))-A((0, 0, s*.028*(1-v**6))))
            paint(sheet(lambda u, v: g(1-u, v), 96, 20, 'gloss', 0, soft=70) if s > 0 else sheet(g, 96, 20, 'gloss', 0, soft=70), lining)
            tube([f(u, 1) for u in np.linspace(0, 1, 90)], .008, 'ceramic#e8dccb', 6, 0)
            # mantle: a fleshy double ruffle just inside the margin
            for j, (v0, w, c) in enumerate(((.86, .16, ('#1d6a78', '#36c0b8', '#b88ae8')), (.76, .13, ('#3a2f7a', '#7a5ad8', '#48d0c8')))):
                def mant(u, v, v0=v0, w=w, j=j):
                    q = A(f(.04+.92*u, v0))
                    d = unit(q*[1, 1, 0])
                    lift = -s*(.05+.02*v)-s*.012*j
                    return q+d*(v-1.05)*w+[0, 0, lift+.016*v*math.sin(u*95+j)]
                p = sheet(mant, 150, 5, 'gloss', .012, soft=80)
                V = p.local
                k = .5+.5*np.sin(V[:, 0]*31+j)*np.cos(V[:, 1]*27)
                spot = (np.sin(V[:, 0]*105)*np.sin(V[:, 1]*97+V[:, 0]*30) > .62)
                col = ramp(k, *c)
                col[spot] = lin('#e8fff0')
                p.tint, p.mat = col, 'gloss#ffffff'
    tube([(-.2, .375, .33), (-.08, .385, .355), (.08, .385, .355), (.2, .375, .33)], [.015, .03, .03, .015], 'leather#4a3426', 14, 5)   # hinge ligament
    # gill bed and the pearl
    q = blob(.36, (0, .02, .2), 'gloss', (1.0, .8, .3), n=.08, freq=3, sub=4, seed=4)
    paint(q, lambda p: ramp(.5+.5*np.sin(np.arctan2(p[:, 1]-.3, p[:, 0])*22)*.6, '#c46a88', '#f2b4c0'))
    ball(.125, (0, -.1, .385), 'ceramic#fbf4ee', seg=48, rows=30)
    torus(.1, .035, (0, -.1, .3), 'gloss#e694a8', seg=34, seg2=12)
    # reef base
    seabed(1.5, 1.2, .24, 'stone#76807c', 4, 5)
    barnacles([((.6*math.cos(a), .48*math.sin(a), .09+.02*math.sin(a*5)), (math.cos(a)*.4, math.sin(a)*.4, 1)) for a in np.linspace(3.4, 6.1, 11)], .028)
    blades([((x+rand(-.05, .05), y+rand(-.05, .05), .03), (rand(-.25, .25), rand(-.2, .2), 1), (0, -1, .1), rand(.3, .55), .05, .02, .16) for x, y in ((-.62, .25), (.62, .3), (.66, -.22)) for _ in range(9)], cols=('#2f5a34', '#5a9a5a', '#b0c86a'), nu=9)
    for x, y in ((-.66, -.18), (.5, -.46)):
        for i in range(9):
            a = i*2.4
            q = A((x+.035*math.sqrt(i)*.6*math.cos(a), y+.035*math.sqrt(i)*.6*math.sin(a), .07))
            tube([q, q+[.015*math.cos(a), .015*math.sin(a), rand(.05, .09)]], [.012, .015], 'plaster#d86a4a', 9, 0)
            ball(.0165, q+[.016*math.cos(a), .016*math.sin(a), .08], 'plaster#f0a078', seg=10, rows=6)


@asset('nature', 'kelp-forest-tall', UW, 'underwater seaweed ocean')
def _():
    seabed(1.5, 1.25, .34, 'stone#66706c', 2, 5)
    rock(.55, .5, .46, (.5, .32, 0), 'stone#5c6662', sub=3)
    leaves = []
    for i in range(7):
        x, y = .5*math.cos(i*2.4)*math.sqrt(i/6), .4*math.sin(i*2.4)*math.sqrt(i/6)
        H, ph = rand(2.2, 3.5), rand(0, 6)
        f = lambda t: A((x+(.05+.2*t)*math.sin(t*4+ph)*t, y+(.04+.14*t)*math.cos(t*3.4+ph)*t, .2+H*t))
        P = [f(t) for t in np.linspace(0, 1, 30)]
        sweep(P, lambda t, a: .021*(1-.65*t)*(1+.08*np.sin(t*90)), 'gloss', 9, lambda t, a: ramp(t, '#4a4a1e', '#8a8432', '#b0a040'))
        for k in range(7):     # holdfast roots
            a = k*TAU/7+i
            tube([P[0]+[0, 0, .05], P[0]+polar(.07, a, .0), P[0]+polar(.13, a+.3, -.07)], [.016, .013, .004], 'gloss#6a5a28', 7, 4)
        n = int(H*7)
        for k in range(n):
            t = .1+.88*k/n
            p, d = f(t), unit(f(min(1, t+.02))-f(t-.02))
            a = k*2.4+rand(-.3, .3)
            o = A((math.cos(a), math.sin(a), 0))
            q = p+o*.035
            rod(p, q+[0, 0, .012], .006, 'gloss#8a8432', seg=6)
            lathe([(0, -.03), (.012, -.026), (.022, -.004), (.02, .014), (.008, .034), (0, .038)], tuple(q+[0, 0, .03]), 'gloss#a89a3c', 10)
            leaves.append((q+[0, 0, .05], o+[0, 0, rand(.25, .9)], (0, 0, 1) if rand() < .5 else (-o[1], o[0], .3), rand(.34, .56)*(1.1-.4*t), rand(.075, .105), rand(.15, .45), .13))
        for k in range(5):
            leaves.append((f(1), unit(f(1)-f(.96))+[rand(-.5, .5), rand(-.5, .5), .3], (0, -1, .2), rand(.25, .4), .06, .15, .13))
    blades(leaves, cols=('#4d5a1e', '#7f8a2c', '#c2ac48'), nu=9)
    blades([((rand(-.6, .6), rand(-.5, .5), .12), (rand(-.5, .5), rand(-.5, .5), 1), (0, -1, 0), rand(.12, .28), .025, .1, .1) for _ in range(40)], cols=('#6a2a3a', '#b04a5a'), nu=5)
    barnacles([((rand(-.55, .55), rand(-.5, -.3), .13), (0, -.5, 1)) for _ in range(9)], .024)
    for p, a in (((.55, -.38, 1.25), 40), ((-.5, -.42, 1.9), -30), ((.62, -.1, 1.5), 60), ((-.62, .1, .95), -70)):
        reef_fish(p, a, .24, ('#e88a20', '#ffb040'), '#ffb040', '#ffb040', (), '#f0a030', .36)


@asset('nature', 'sea-anemone-cluster', UW, 'underwater reef clown fish')
def _():
    seabed(1.0, .84, .3, 'stone#74787c', 6, 5)
    for x, y, r, c, sd in ((-.22, .04, .21, ('#7a2a68', '#d066ac', '#ffd8f0'), 1), (.25, .13, .18, ('#2a5a4a', '#5ab08a', '#e0ffb8'), 2), (.09, -.25, .14, ('#9a4a1c', '#f09848', '#fff0b8'), 3)):
        with at(x, y, .16):
            lathe([(0, -.05), (r*.78, -.05), (r*.72, 0), (r*.66, .06), (r*.74, .11), (r*1.0, .155), (r*1.03, .17), (r*.95, .182), (r*.6, .175), (r*.2, .16), (0, .155)], m='skin'+c[1], seg=40, flute=(20, .022))
            g = np.random.default_rng(sd)
            n = int(900*r*r)+34
            V, F, C = [], [], []
            for i in range(n):       # every tentacle goes into one mesh
                q = math.sqrt((i+.8)/n)
                a = i*2.39996
                w = g.uniform(-.25, .25)
                o = A((math.cos(a), math.sin(a), 0))
                e = A((math.cos(a+w), math.sin(a+w), 0))
                h = g.uniform(.13, .19)*(1.15-.35*q)*(r/.16)**.5
                P = path([o*r*q*.93+[0, 0, .15], o*r*q*.98+e*h*.25*q+[0, 0, .15+h*.5], o*r*q+e*h*(.15+.75*q)+[g.uniform(-.02, .02), g.uniform(-.02, .02), .15+h*(1-.35*q)]], 8, 5)
                R = A([.0115, .011, .0102, .0094, .0088, .0098, .0118, .003])*(r/.16)**.4
                T = np.gradient(P, axis=0)
                T /= np.linalg.norm(T, axis=1)[:, None]
                U = np.cross(T, (1, 0, 0))
                U /= np.maximum(np.linalg.norm(U, axis=1), 1e-6)[:, None]
                W, k0 = np.cross(T, U), len(V)*8*7
                b = np.arange(7)*TAU/7
                V.append((P[:, None]+R[:, None, None]*(np.cos(b)[None, :, None]*U[:, None]+np.sin(b)[None, :, None]*W[:, None])).reshape(-1, 3))
                C.append(np.repeat(ramp([0, .15, .3, .42, .5, .85, 1, 1], *c), 7, 0))
                ii, jj = np.meshgrid(np.arange(7), np.arange(7), indexing='ij')
                p, q_, r_, s_ = k0+ii*7+jj, k0+ii*7+(jj+1) % 7, k0+(ii+1)*7+(jj+1) % 7, k0+(ii+1)*7+jj
                F.append(np.stack([np.stack([p, q_, r_], -1), np.stack([p, r_, s_], -1)], 2).reshape(-1, 3))
            emit(np.vstack(V), np.vstack(F), 'skin', soft=80, tint=np.vstack(C))
    for p, a, L in (((-.08, -.2, .54), 60, .2), ((.36, -.1, .5), -25, .16), ((-.4, -.12, .47), -60, .14)):
        reef_fish(p, a, L)
    barnacles([((.48*math.cos(a), .38*math.sin(a), .11), (math.cos(a), math.sin(a), 1)) for a in np.linspace(3.2, 6.2, 9)], .022)
    for x, y, c in ((-.42, -.24, '#d84a6a'), (.42, -.22, '#e8b840')):
        for i in range(16):       # brain and finger corals
            a = i*2.4
            q = .055*math.sqrt(i/16)
            tube([(x+q*math.cos(a), y+q*math.sin(a), .06), (x+q*1.7*math.cos(a), y+q*1.7*math.sin(a), .13+rand(0, .05)-q*.3)], [.012, .009], 'plaster'+c, 8, 0)
    with at(.02, -.5, .035, (8, 0, 20)):
        starfish(.075, '#d8602a')


def starfish(R, c, m='plaster', arms=5):
    """Knobbly sea star lying on z = 0."""
    P = [((0, 0, R*.1), None, (R*.3, R*.3, R*.17))]
    P += [(tuple(polar(R*.15, i*TAU/arms, R*.09)), tuple(polar(R*.93, i*TAU/arms+.06, R*.05)), R*.16, R*.055) for i in range(arms)]
    sdf(P, R*.06, 34, m+c)
    paint(S.parts[-1], lambda p: ramp(p[:, 2]/(R*.27)+.15*np.sin(np.hypot(p[:, 0], p[:, 1])/R*30), c, '#ffd0a0'))
    S.parts[-1].mat = m+'#ffffff'
    for i in range(arms):
        for k in range(6):
            q = R*(.15+.14*k)
            for d in ((0,) if k % 2 else (-1, 1)):
                ball(R*.022, tuple(polar(q, i*TAU/arms+d*.05*R/q*1.6, R*(.255-.028*k))), m+'#ffe4c4', seg=6, rows=4)


@asset('nature', 'hydrothermal-vent-smoker', UW+' space-exploration', 'deep sea volcanic underwater')
def _():
    seabed(2.1, 1.8, .55, 'stone#38332f', 9, 6)

    def stack(x, y, h, r, sd, lean=0.):
        g = np.random.default_rng(sd)
        P = path([(x, y, -.05), (x+lean*.3+g.uniform(-.05, .05), y, h*.35), (x+lean*.7+g.uniform(-.06, .06), y+g.uniform(-.05, .05), h*.7), (x+lean, y, h)], 40)
        ph = g.uniform(0, 6, 6)

        def lump(t, a):
            return .10*np.sin(a*3+t*9+ph[0])+.09*np.sin(a*5-t*17+ph[1])+.07*np.sin(a*8+t*31+ph[2])+.09*np.abs(np.sin(t*h*13+ph[3]+.5*np.sin(a*2)))+.04*np.sin(a*13+t*60)

        def rad(t, a):
            return r*(1.25-.62*t**.7+lump(t, a)*(1.1-.3*t))*np.where(t > .97, .86, 1)

        def col(t, a):
            c = ramp(.5+2.0*lump(t, a), '#2a2522', '#5a4636', '#a8713a', '#d8b06a')
            return c*(1-.45*np.clip((t-.8)/.2, 0, 1))[..., None]
        sweep(P, rad, 'stone', 26, col)
        top = P[-1]
        lathe([(r*.52, -.05), (r*.62, -.02), (r*.6, .05), (r*.46, .06), (r*.36, -.03), (0, -.05)], tuple(top), 'stone#241f1d', 20, flute=(7, .06))
        cyl(r*.4, .02, tuple(top+[0, 0, -.02]), 'glow#ff5a14*1.6', seg=18)
        for k in range(7):      # flanges
            t = g.uniform(.15, .8)
            a = g.uniform(0, TAU)
            q = P[int(t*39)]
            blob(r*.42, tuple(q+polar(r*(1.05-.5*t), a)), 'stone'+('#6a5038', '#8a6238', '#3c332d')[k % 3], (1.1, 1.1, .45), n=.3, freq=3, sub=2)
        return top
    tops = [stack(*q) for q in ((0, .1, 1.75, .27, 1), (-.52, -.1, 1.1, .2, 2, -.08), (.5, -.05, .85, .19, 3, .06), (.18, -.52, .5, .15, 4))]
    for t, L, r in ((tops[0], .95, .1), (tops[1], .6, .075), (tops[2], .5, .07)):
        smoke([t, t+[.06*L, 0, .35*L], t+[.02, .05, .7*L], t+[.18*L, .04, L]], [r*(.7+.13*i) for i in range(9)], 'plaster#4a474c', n=3)
    # giant tube worms
    for cx, cy, n in ((-.18, -.62, 13), (.66, -.45, 9), (-.8, -.38, 8), (.75, .4, 6)):
        for i in range(n):
            a = i*2.4
            q = .16*math.sqrt(i/n)
            x, y, h = cx+q*math.cos(a), cy+q*math.sin(a), rand(.22, .46)
            e = A((x+q*.5*math.cos(a), y+q*.5*math.sin(a), h))
            tube([(x, y, .02), (x+rand(-.02, .02), y, h*.55), tuple(e)], [.017, .016, .019], 'bone#e6dfcd', 9, 4)
            d = unit(e-A((x, y, 0)))
            with aim(e-d*.005, d):
                lathe([(.019, -.004), (.022, 0), (.018, .006), (.01, .004), (0, .004)], m='bone', seg=12)
                blades([((0, 0, 0), (math.cos(k*.9)*.3, math.sin(k*.9)*.3, 1), (-math.sin(k*.9), math.cos(k*.9), 0), .075, .022, 0, .05) for k in range(7)], 'gloss', ('#8a1018', '#e02a28', '#ff7a5a'), 4)
    # white vent crabs
    for x, y, a in ((.36, -.82, 30), (-.5, -.72, -25)):
        with at(x, y, .1, (0, 0, a)):
            ball(.04, (0, 0, .02), 'ceramic#f0e8dc', s=(1.2, 1, .5), seg=20, rows=12)
            for s in sides():
                for k in range(4):
                    tube([(s*.035, -.015+.014*k, .02), (s*.075, -.03+.024*k, .045), (s*.1, -.035+.03*k, -.005)], [.006, .005, .001], 'ceramic#f0e8dc', 6, 3)
                tube([(s*.03, -.03, .02), (s*.055, -.065, .03), (s*.03, -.09, .025)], [.007, .009, .003], 'ceramic#f0e8dc', 7, 4)


@asset('fantasy', 'trident-coral-golden', UW+' open-world-rpg', 'underwater sea king weapon')
def _():
    g = 'gold'
    seabed(.58, .52, .26, 'stone#5f757c', 3, 4)
    # shaft: spiral reeding, collars and a wrapped grip
    lathe([(0, .08), (.0195, .08), (.0195, .1), (.0195, 1.64), (0, 1.64)], m=g, seg=30)
    for k in range(3):
        t = np.linspace(0, 1, 90)
        a = t*TAU*5+k*TAU/3
        tube(np.c_[.0195*np.cos(a), .0195*np.sin(a), .22+t*.5], .0045, g, 6, 0)
        tube(np.c_[.0195*np.cos(-a), .0195*np.sin(-a), 1.16+t*.42], .0045, g, 6, 0)
    grip(.0235, .32, (0, 0, .78), 'hide#1d5f63', 22)
    for z in (.2, .75, 1.12, 1.6):
        lathe([(.018, -.026), (.028, -.022), (.026, -.014), (.034, -.006), (.036, 0), (.034, .006), (.026, .014), (.028, .022), (.018, .026)], (0, 0, z), g, 30)
        for i in range(8):
            ball(.0055, polar(.0345, i*TAU/8, z), 'gem#19b0a8', seg=8, rows=6)
    # head: scallop boss, dolphins curling into the outer tines
    lathe([(0, 0), (.022, 0), (.034, .02), (.048, .05), (.05, .075), (.036, .1), (.024, .13), (0, .14)], (0, 0, 1.63), g, 36, flute=(12, .06))
    for y in sides():
        with at(0, y*.036, 1.665, (0, 0, 0 if y < 0 else 180)):
            sheet(lambda u, v: ((.062*v)*math.sin((u-.5)*2.7), -.016*math.sin(v*2.4)-.004*v*math.cos((u-.5)*2.7*9), .085*v*math.cos((u-.5)*2.3)), 44, 8, g, .004)
            ball(.0165, (0, -.02, .02), 'gem#0fa39c', s=(1, .7, 1), seg=20, rows=14)
            torus(.0175, .003, (0, -.018, .02), g, axis='y', seg=24, seg2=7)
    for x in sides():
        P = path([(0, 0, 1.74), (x*.06, 0, 1.735), (x*.125, 0, 1.76), (x*.155, 0, 1.83), (x*.145, 0, 1.92), (x*.135, 0, 2.02)], 30)
        sweep(P, lambda t, a: np.interp(t, [0, .3, .6, 1], [.02, .025, .018, .012])*(1+.05*np.sin(t*80)), g, 14)
        ball(.007, (x*.12, -.021, 1.772), 'gem#e03a3a', seg=10, rows=7)
        for s in sides():     # fin crest
            blades([((x*(.09+.02*k), s*.008, 1.725+.006*k), (x*.4, s*.5, -1+.4*k), (0, 1, 0), .05, .022, 0, 0) for k in range(3)], g, ('#ffffff', '#ffffff'), 4)
            S.parts[-1].tint, S.parts[-1].mat = None, g
        tube([(x*.1, 0, 1.755), (x*.075, 0, 1.82), (x*.1, 0, 1.86), (x*.12, 0, 1.835), (x*.105, 0, 1.815)], [.009, .008, .006, .005, .006], g, 9, 5)
    for x, z0, z1 in ((-.135, 2.0, 2.21), (.135, 2.0, 2.21), (0, 1.75, 2.36)):
        if not x:
            sweep(path([(0, 0, 1.74), (0, 0, 1.95), (0, 0, 2.17)], 24), lambda t, a: .0165*(1-.2*t)*(1+.16*np.cos(a*4)), g, 24)
            lathe([(.014, -.014), (.026, -.006), (.026, .006), (.014, .014)], (0, 0, 2.1), g, 24)
        blade([(.011, 0), (.012, (z1-z0)*.0+.02), (.03, .055), (.024, .1), (.0125, .15), (.001, .195)] if x == 0 else [(.01, 0), (.011, .02), (.026, .05), (.02, .1), (.011, .15), (.001, .2)], .018, g, (x, 0, z1-.195))
        for s in sides():       # barbs
            tube([(x+s*.022, 0, z1-.14), (x+s*.036, 0, z1-.158), (x+s*.034, 0, z1-.185)], [.007, .006, .0006], g, 8, 4)
    # coral growing over the foot
    def coral(p, d, L, r, lv, c):
        p, d = A(p, float), unit(d)
        q = p+d*L
        tube([p, p+d*L*.5+[rand(-.01, .01), rand(-.01, .01), 0], q], [r, r*.85, r*.75], c, 10, 3)
        if lv == 0:
            ball(r*.95, q, c, seg=10, rows=7)
            return
        for s in sides():
            u = unit(np.cross(d, (rand(-1, 1), rand(-1, 1), .2)))
            coral(q, d+u*s*rand(.45, .8)+[0, 0, .15], L*rand(.62, .85), r*.76, lv-1, c)
    for x, y, c in ((.13, .05, '#e0455e'), (-.14, .03, '#f0734a'), (.03, -.15, '#e0455e'), (-.05, .15, '#f0a04a')):
        coral((x, y, .1), (x*2, y*2, 1), .1, .0165, 3, 'plaster'+c)
    with at(.17, -.14, .1, (-28, 14, 15)):
        starfish(.065, '#e0702a')
    blades([((rand(-.2, .2), rand(-.18, .18), .08), (rand(-.6, .6), rand(-.6, .6), 1), (0, -1, 0), rand(.08, .17), .018, .1, .15) for _ in range(34)], cols=('#1f5a48', '#58b088'), nu=5)
    barnacles([((rand(-.22, .22), rand(-.22, -.12), .09), (0, -.6, 1)) for _ in range(8)], .013)


@asset('vehicles', 'underwater-scooter-diver', UW, 'sea propulsion electric')
def _():
    y, k = 'paint#e8a614', 'plastic#1d1f22'
    with at(0, 0, .24):
        hullp = [(0, -.388), (.09, -.388), (.115, -.362), (.142, -.29), (.15, -.2), (.15, .06), (.14, .15), (.115, .23), (.08, .28), (.05, .3), (0, .3)]
        lathe(hullp, m=y, seg=60, rot=(-90, 0, 0), soft=60)
        for q, w in ((-.215, .02), (.075, .02)):       # split bands with latches
            lathe([(.149, -w), (.157, -w*.9), (.159, 0), (.157, w*.9), (.149, w)], (0, q, 0), k, 60, rot=(-90, 0, 0))
            for a in (.0, math.pi):
                with at(.159*math.cos(a), q, .159*math.sin(a), (0, -math.degrees(a), 0)):
                    box(.014, .05, .03, (0, 0, 0), 'steel', c=True, b=.004)
                    cyl(.006, .036, (.004, .018, 0), 'chrome', c=True, seg=10)
        # nose lamp ring of LEDs
        with aim((0, -.388, 0), (0, -1, 0)):
            lathe([(.088, -.02), (.094, .0), (.09, .022), (.08, .03), (.072, .022), (.07, .008), (0, .008)], m=k, seg=44)
            cyl(.07, .003, (0, 0, .008), 'chrome', seg=36, b=0)
            for i in range(7):
                q = (0, 0, .011) if i == 6 else tuple(polar(.044, i*TAU/6, .011))
                lathe([(.018, .008), (.016, .008), (.007, 0), (0, 0)][::-1], q, 'chrome', 18)
                ball(.0085, q, 'glow#e6faff*1.8', seg=12, rows=8)
            lathe([(.079, 0), (.05, .008), (0, .012)], (0, 0, .024), 'glass#d8f6ff', 36, soft=80)
        # duct with stator vanes and guard
        lathe([(.205, .0), (.218, .012), (.222, .06), (.214, .13), (.206, .15), (.198, .148), (.19, .1), (.188, .04), (.196, .006), (.205, 0)], (0, .2, 0), k, 72, rot=(-90, 0, 0), soft=60)
        lathe([(.2205, .05), (.2245, .052), (.2245, .066), (.2205, .068)], (0, .2, 0), y, 72, rot=(-90, 0, 0))
        for i in range(5):
            a = i*TAU/5+.31
            loft([[(r*math.cos(a)-tq*th*math.sin(a), .2+yy, r*math.sin(a)+tq*th*math.cos(a)) for yy, tq in ((.0, 0), (.02, 1), (.07, .5), (.1, 0), (.07, -.5), (.02, -1))] for r, th in ((.09, .009), (.2, .006))], k, soft=40)
        for i in range(12):
            a = i*TAU/12
            tube([(.2*math.cos(a), .348, .2*math.sin(a)), (.12*math.cos(a), .372, .12*math.sin(a)), (.035*math.cos(a), .378, .035*math.sin(a))], .0028, 'steel', 6, 3)
        for r, yy in ((.035, .378), (.12, .372)):
            torus(r, .0032, (0, yy, 0), 'steel', axis='y', seg=36, seg2=6)
        with node('propeller', 0, .305, 0):
            lathe([(0, -.028), (.03, -.024), (.036, 0), (.03, .025), (.014, .042), (0, .046)], m='steel', seg=26, rot=(-90, 0, 0))
            for i in range(3):
                a0 = i*TAU/3
                def bl(u, v, a0=a0):
                    r = .03+.145*v
                    c = .055*math.sin(math.pi*(.22+.68*v))**.8
                    pitch = 1.0-.55*v
                    w = (u-.5)*2*c
                    a = a0+w*math.cos(pitch)/r+.35*v*v
                    return r*math.cos(a), w*math.sin(pitch), r*math.sin(a)
                sheet(bl, 10, 9, 'bronze', .004, soft=70)
        # grips with trigger guards, control pod, dive planes, keel
        for s in sides():
            tube([(s*.135, -.06, .075), (s*.2, -.05, .115), (s*.25, -.02, .125), (s*.262, .05, .12), (s*.262, .12, .11), (s*.24, .16, .085), (s*.17, .15, .07), (s*.12, .13, .065)], [.017, .015, .015, .015, .015, .015, .015, .017], k, 14, 5)
            for i in range(8):
                torus(.0168, .0028, (s*.262, .035+.011*i, .1215-.0012*i), 'rubber', axis='y', seg=18, seg2=6)
            with node('trigger_'+'lr'[s > 0], s*.236, .03, .118):
                tube([(0, .0, 0), (-s*.012, .02, .002), (-s*.01, .045, -.002)], [.007, .006, .004], 'gloss#d8302a', 8, 4)
            def fin(u, v, s=s):
                c = .15*(1-.45*v)
                return s*(.13+.13*v), -.06+.1*v+c*(u-.35), -.07-.08*v+.006*math.sin(u*math.pi)
            sheet(fin, 10, 6, y, .012, soft=60)
            rhull([(s*x, yy, z) for x, yy, z in ((.04, -.2, -.14), (.07, -.2, -.12), (.04, .12, -.14), (.07, .12, -.12), (.1, -.16, -.24), (.075, -.16, -.24), (.1, .08, -.24), (.075, .08, -.24))], k, .008)
        rhull([(x*q, yy, z) for x in sides() for q, yy, z in ((.052, -.13, .13), (.052, .06, .13), (.04, -.11, .178), (.04, .045, .168))], k, .01)
        with aim((0, -.03, .1755), (0, -.05, 1)):
            extr(rrect(.062, .058, .006, 4), .004, m='gloss#0d1a20', plane='xy', b=.001)
            text('88', .02, (-.006, -.018, .005), 'glow#4affc0*1.4', (-90, 0, 0), t=.001, w=.003)
            for i in range(4):
                mark(.004, .005+.004*i, .017+.0055*i, -.016+.002*i, .0048, 'glow#4affc0*1.4')
            for i, c in enumerate(('#d8302a', '#3aa04a')):
                cyl(.007, .005, (-.018+.036*i, .043, 0), 'rubber'+c, seg=16)
        tube([(-.03, -.3, .147), (-.02, -.34, .165), (.02, -.34, .165), (.03, -.3, .147)], .005, 'steel', 8, 5)
        for s in sides():
            with aim((s*.1505, -.07, .0), (s, 0, 0)):
                for i in range(4):
                    extr([(-.05+.03*i, -.022), (-.036+.03*i, -.022), (-.02+.03*i, .022), (-.034+.03*i, .022)], .0015, m='gloss#17181a', plane='xy', b=0)


@asset('creatures', 'lobster-red-ocean', UW, 'sea crustacean claws')
def _():
    m, hi, lo, tip = 'gloss', '#7a120c', '#d8341c', '#f49a5a'

    def shade(z0, z1, k=9):
        def c(p):
            t = (p[:, 2]-z0)/(z1-z0)
            n = .12*np.sin(p[:, 0]*210)*np.sin(p[:, 1]*190+p[:, 0]*60)+.1*np.sin(p[:, 1]*70+p[:, 0]*90)
            return ramp(1-t+n, hi, lo, lo, tip)
        return c
    red = lambda p, z0=.02, z1=.18: paint(p, shade(z0, z1))
    # carapace with a cervical groove, rostrum and side spines
    st = [(-.215, .012, .1, .118), (-.19, .034, .078, .136), (-.15, .058, .058, .156), (-.1, .073, .048, .168), (-.06, .079, .046, .171), (-.045, .077, .046, .166), (-.03, .081, .046, .171), (.02, .083, .046, .168), (.06, .076, .05, .156)]
    red(bodyshell(st, m, 4, 30, 2.3, .12, 0))
    red(tube([(0, -.19, .13), (0, -.24, .14), (0, -.3, .152)], [.013, .009, .0006], m, 10, 4))
    for s in sides():
        for i, (y, z) in enumerate(((-.235, .142), (-.262, .147), (-.2, .138))):
            red(rod((s*.004, y, z), (s*.017, y-.016, z+.007), .0035, m, .0004, 6))
        for i in range(5):
            red(rod((s*(.05+.006*i), -.17+.028*i, .125+.003*i), (s*(.063+.006*i), -.182+.028*i, .133+.003*i), .0045, m, .0005, 7))
    # abdomen: six overlapping plates with side flaps
    y, z, w = .055, .105, .073
    for i in range(6):
        a = math.radians(4+5*i)
        with at(0, y, z, (-a*57.3*.55, 0, 0)):
            L = .052-.002*i
            R = [section(w*q, -w*.62*q, w*.72*q, d, 26, 2.2) for d, q in ((-.012, .86), (0, .985), (.008, 1.0), (L*.55, .985), (L*.86, .97), (L*.93, 1.0), (L, .97), (L+.002, .86))]
            red(loft(R, m, soft=45), -w*.6, w*.75)
            for s in sides():
                red(sheet(lambda u, v, s=s: (s*(w*.93+.012*math.sin(v*3)), L*(.12+.76*u)*(1-.2*v)+L*.25*v*v, -w*.15-v*w*.95*(1-(2*u-1)**2*.55)), 5, 4, m, .004), -w, w*.4)
                tube([(s*w*.5, L*.5, -w*.55), (s*w*.62, L*.7, -w*.95)], [.006, .002], 'gloss#d8745a', 7, 0)
        y += L*math.cos(a)*.93
        z -= L*math.sin(a)*.62
        w *= .915
    # tail fan
    for i, (q, L, wd) in enumerate(((0, .1, .042), (24, .108, .05), (-24, .108, .05), (47, .1, .046), (-47, .1, .046))):
        with at(0, y-.005, z-.004-.003*(i > 2), (-8, 0, q)):
            p = sheet(lambda u, v: ((u-.5)*2*wd*(math.sin(math.pi*(.12+.62*v))**.6)*.62, L*v*(1-.22*(2*u-1)**2*v), .008*math.cos((u-.5)*3)*(1-.4*v)+.0015*math.cos(u*40)*v), 14, 9, m, .005)
            red(p, -.03, .02)
            blades([((wd*.62*(k/7-1)*.92, L*(.97-.2*(k/7-1)**2), .004), ((k/7-1)*.25, 1, -.1), (0, 0, 1), .013, .007, 0, 0) for k in range(15)], 'leaf', ('#c04a28', '#f0b080'), 2)
    # claws: a heavy crusher and a slim cutter, each with a hinged finger
    for s in sides():
        big = 1.0 if s > 0 else .84
        q = [(s*.05, -.15, .085), (s*.1, -.19, .09), (s*.145, -.25, .105), (s*.155, -.33, .1)]
        for (a, b), r0, r1 in zip(zip(q, q[1:]), (.014, .019, .024), (.018, .025, .02)):
            red(tube([a, tuple((A(a)+A(b))/2+[0, 0, .004]), b], [r0*.8, r1*1.05, r1*.8], m, 14, 4))
            ball(r0*.95, a, 'gloss#e88a60', seg=12, rows=8)
        for a, b in (((s*.15, -.24, .125), (s*.158, -.25, .143)), ((s*.168, -.29, .118), (s*.186, -.297, .126)), ((s*.135, -.29, .12), (s*.122, -.305, .13))):
            red(rod(a, b, .005, m, .0005, 7))
        with at(s*.155, -.33, .1, (0, s*10, s*-7), big):
            fat = 1.15 if s > 0 else .86
            sdf([((0, -.01, 0), (0, -.055, 0), .02, .036), ((s*.006, -.095, 0), None, (.056*fat, .07, .034*fat)), ((s*.03, -.13, 0), (s*.044, -.2, 0), .03*fat, .019), ((s*.044, -.2, 0), (s*.018, -.258, .004), .019, .004)], .012, 46, m)
            red(S.parts[-1], -.04, .045)
            with node('claw_'+'lr'[s > 0], -s*.032, -.135, 0):
                sdf([((0, .008, 0), (-s*.012, -.05, 0), .02*fat, .017), ((-s*.012, -.05, 0), (s*.018, -.115, .003), .017, .0035)], .008, 34, m)
                red(S.parts[-1], -.03, .035)
            for i in range(6):
                ball(.0062*fat*(1.2-.1*i), (s*(.012+.0035*i), -.148-.014*i, 0), 'gloss#f8e0c8', seg=8, rows=6)
            for i in range(5):
                red(rod((s*(.052*fat+.002*i), -.07-.022*i, .008), (s*(.066*fat+.002*i), -.078-.022*i, .012), .005, m, .0005, 7), -.03, .03)
    # walking legs, feelers, eyes on stalks
    for s in sides():
        for i in range(4):
            y0 = -.105+.042*i
            f = -.05+.055*i
            q = [(s*.055, y0, .068), (s*.105, y0+f*.4, .1), (s*.165, y0+f*1.1, .108), (s*.215, y0+f*1.6, .052), (s*.24, y0+f*1.8, .002)]
            for j, (a, b) in enumerate(zip(q, q[1:])):
                r = (.0105, .0085, .007, .0055)[j]
                red(tube([a, tuple((A(a)+A(b))/2+[0, 0, .003]), b], [r*.8, r, r*(.75 if j < 3 else .1)], m, 9, 3), 0, .13)
                if j:
                    ball(r*.95, a, 'gloss#e88a60', seg=9, rows=6)
        P = path([(s*.02, -.215, .112), (s*.045, -.27, .14), (s*.13, -.34, .24), (s*.28, -.33, .31), (s*.44, -.2, .3), (s*.56, 0, .22)], 46)
        for a, b in zip(P[:9:3], P[3:12:3]):
            red(tube([a, b], [.0085, .0075], m, 10, 0), .08, .2)
        tube(P[8:], [.0042*(1-.85*t)*(1 if i % 2 else .82) for i, t in enumerate(np.linspace(0, 1, 38))], 'gloss#c83a20', 7, 0)
        for d in (0, .03):
            tube([(s*.012, -.22, .118), (s*(.03+d), -.3, .16), (s*(.05+d*2), -.38, .17-d)], [.0035, .0022, .0004], 'gloss#d8543a', 6, 5)
        tube([(s*.026, -.195, .128), (s*.036, -.21, .14)], [.0075, .0085], 'gloss#d8745a', 10, 0)
        ball(.0125, (s*.039, -.215, .144), 'gloss#0c0c10', seg=18, rows=12)
        for k in range(3):
            tube([(s*(.01+.008*k), -.2, .085), (s*(.012+.01*k), -.235, .075), (s*(.006+.008*k), -.25, .06)], [.005, .004, .001], 'gloss#d8543a', 7, 4)


@asset('nature', 'nautilus-shell-spiral', UW, 'sea fossil spiral beach')
def _():
    n, turns = 150, 2.55
    t = np.linspace(0, turns*TAU, n)
    b = .172
    q = .0118*np.exp(b*t)
    P = np.c_[-q*1.32*np.cos(t), 0*t, q*1.32*np.sin(t)]
    R = q*.8
    lo = (P[:, 2]-R).min()
    P[:, 2] -= lo

    def col(k, a):
        th = k*turns*TAU
        out = np.cos(a)       # +1 on one flank of the frame; mapped below to the outer rim
        base = ramp(.5+.18*np.sin(th*18)+.3*out, '#e8d4b8', '#f7ecdc', '#fffaf2')
        w = th*9+.9*np.abs(np.sin(a))+.35*np.sin(a*3+th)
        stripe = np.clip((np.sin(w)-.05-.5*(1-np.abs(np.sin(a))**.5)*0)*6, 0, 1)
        fade = np.clip((turns*TAU*.96-th)/1.4, 0, 1)*np.clip((th-3)/2, 0, 1)
        rim = np.clip(.55+.75*side(a), 0, 1)
        return base*(1-(stripe*fade*rim)[..., None])+ramp(.5+.5*np.sin(a*5+th*7)*.5, '#7a2e14', '#b8542a')*(stripe*fade*rim)[..., None]
    # in the XZ-plane spiral the sweep frame is U = +-Y, so the outward side is where sin(a) = +1 or -1
    T0 = P[1]-P[0]
    U0 = unit(np.cross(T0, (0, 1, 0)))
    sgn = 1.
    side = lambda a: np.cos(a)*sgn
    c0 = A((0, 0, -lo))
    sgn = 1. if U0 @ unit(P[0]-c0) > 0 else -1.
    sweep(P, lambda k, a: np.interp(k, np.linspace(0, 1, n), R)*(1+.006*np.sin(k*turns*TAU*26))*np.where(np.abs(np.sin(a)) > 0, 1, 1), 'gloss', 48, col, up=(0, 1, 0), flat=.86, caps=False)
    e, d = P[-1], unit(P[-1]-P[-2])
    r = R[-1]
    # aperture: thick lip, nacre lining, then the animal
    u = unit(np.cross(d, (0, 1, 0)))
    w = np.cross(d, u)
    a = np.arange(64)*TAU/64
    rim = e+r*.985*(np.cos(a)[:, None]*u+.86*np.sin(a)[:, None]*w)
    tube(rim, r*.035, 'gloss#f0dcc0', 10, 0, True)
    loft([e-d*k*r+r*q_*(np.cos(a)[:, None]*u+.86*np.sin(a)[:, None]*w) for k, q_ in ((0, .97), (.25, .93), (.6, .8))][::-1], 'gloss#e8cfc0', caps=False)
    with aim(e, d):
        blob(r*.8, (0, 0, -r*.12), 'skin#e0a88e', (1, .84, .62), n=.05, freq=2, sub=4)
        # leathery hood over the head
        s_ = 1 if (A((0, 0, 1)) @ u) > 0 else -1
        hood = blob(r*.62, (0, 0, r*.22), 'skin', (.98, .92, .6), n=.05, freq=3, sub=4)
        paint(hood, lambda p: ramp(.5+.9*waves(p/r, 6, 3), '#8a3a20', '#d88a5a', '#f4dcc4'))
        for sd in sides():
            q = A((r*.06, sd*r*.66, r*.26))
            ball(r*.2, q, 'skin#f0d8c0', s=(1, .55, 1), seg=26, rows=16)
            ball(r*.13, q+[0, sd*r*.045, r*.01], 'gloss#6a3a24', s=(1, .6, 1), seg=22, rows=14)
            ball(r*.055, q+[0, sd*r*.105, r*.012], 'gloss#0c0a0a', s=(1, .5, 1), seg=14, rows=9)
        for k in range(34):
            b_ = k*2.4
            z = .62*math.sqrt((k+1)/34)
            o = polar(r*z, b_)*[1, .8, 1]
            g_ = rand(.42, .72)*r
            c1 = o+polar(r*.12, b_)+[0, 0, r*.52]
            tube([o+[0, 0, r*.22], c1, c1+polar(g_*.5, b_+rand(-.6, .6))+[0, 0, g_*.55], c1+polar(g_*.9, b_+rand(-.9, .9))+[0, 0, g_*.7]], [r*.045, r*.042, r*.03, r*.008], 'skin#efc8ae', 8, 4)
    # sandy plinth
    q = lathe([(0, 0), (r*2.1, 0), (r*2.0, .012), (r*1.4, .022), (0, .026)], (0, 0, -.012), 'sand', 48)
    for i in range(16):
        z = rand(.0, TAU)
        ball(rand(.006, .013), (r*1.6*math.cos(z)*rand(.8, 1.1), r*1.6*math.sin(z)*rand(.8, 1.1), .008), 'gloss'+pick('#8a8a90', '#d8d0c8', '#a87a6a'), s=(1, .8, .5), seg=10, rows=6)


@asset('nature', 'conch-shell-beach-set', UW+' life-sim', 'seashell sand starfish summer')
def _():
    g = np.random.default_rng(5)
    ed = lambda a: 1+.07*math.sin(3*a+1)+.05*math.sin(5*a)+.03*math.sin(9*a+2)

    def dune(u, v):
        a, r = u*TAU, v**.8
        x, y = .33*r*ed(a)*math.cos(a), .25*r*ed(a)*math.sin(a)
        z = .03*(1-r**5)*(1+.18*math.sin(x*46+4*math.sin(y*14)))+.012*math.sin(x*7+1)*(1-r)
        return x, y, max(z, 0)
    paint(sheet(dune, 110, 30, 'sand', 0, soft=70), lambda p: ramp(p[:, 2]/.045+.12*np.sin(p[:, 0]*300)*np.sin(p[:, 1]*310), '#dcc08c', '#ecd5a2', '#f8e8c4'))
    lathe([(0, 0), (.27, 0), (0, .001)], (0, 0, 0), 'sand', 40)
    # queen conch
    n, turns = 130, 5.2
    with at(-.085, .025, .075, (0, 74, 24)):
        t = np.linspace(0, 1, n)
        a = t*turns*TAU
        q = .002+.036*t**1.9
        P = np.c_[q*np.cos(a), q*np.sin(a), .135-.185*t**1.25]
        R = .0035+.037*t**1.75

        def col(k, b):
            z = .5+.5*np.sin(k*turns*TAU*2.2+b*2)
            return ramp(np.clip(.25+.4*z+.35*np.sin(b*9+k*40)*.3+.2*k, 0, 1), '#c8804a', '#f0c89a', '#fff0dc')

        def rad(k, b):
            s = np.maximum(0, np.cos(k*turns*TAU*8/6.2832*1.0*TAU/8*1.0*8))
            return np.interp(k, t, R)*(1+.02*np.sin(b*16))
        sweep(P, rad, 'gloss', 30, col, up=(0, 0, 1))
        for i in range(30, n-8, 4):       # shoulder knobs
            o = A((math.cos(a[i]), math.sin(a[i]), .32))
            tube([P[i]+o*R[i]*.7, P[i]+o*R[i]*1.12, P[i]+o*R[i]*1.45], [R[i]*.36, R[i]*.24, R[i]*.05], 'gloss#eec092', 10, 3)
        # flared lip and siphon
        e = P[-1]
        u0 = a[-1]

        def lip(u, v):
            z = .055-.17*u
            fl = math.sin(math.pi*min(1, .12+.8*u))**.6
            r = .035+.07*v*fl
            w = u0+.1+1.15*v+.1*math.sin(u*8)*v
            return r*math.cos(w), r*math.sin(w), e[2]+z-.02*v*(1-u)+.004*math.sin(u*30)*v
        p = sheet(lip, 40, 14, 'gloss', .005, soft=80)
        paint(p, lambda x: ramp(.5+.5*np.sin(x[:, 2]*160)*.25+(np.hypot(x[:, 0], x[:, 1])-.06)*9, '#f0607a', '#ff9a98', '#ffd8c4'))
        sweep(path([(e[0]*.6, e[1]*.6, e[2]+.01), (e[0]*.35, e[1]*.35, e[2]-.05), (0, .004, e[2]-.105)], 14), [.036, .026, .006], 'gloss', 20, lambda k, b: ramp(k+.15*np.sin(b*12), '#f0c89a', '#ffe8d0'))
    # scallop
    with at(.13, -.095, .036, (6, -4, 22)):
        f = lambda u, v: (.075*v*math.sin((u-.5)*2.5)*(1+.025*math.cos(u*TAU*11)), .078*v*math.cos((u-.5)*2.5)-.03, .026*math.sin(v*2.7)+.0032*v*math.cos(u*TAU*11))
        paint(sheet(f, 110, 16, 'gloss', .003, soft=70), lambda p: ramp(.5+.42*np.sin(np.hypot(p[:, 0], p[:, 1]+.03)*330), '#d8604a', '#f0a080', '#ffe4d0'))
        for s in sides():
            sheet(lambda u, v: (s*(.002+.024*u), -.034+.016*v*(1-.35*u)+.004*math.sin(u*9), .005+.002*math.sin(v*14)), 8, 6, 'gloss#e88a6c', .003)
    with at(.185, .09, .032, (4, 3, 18)):
        starfish(.066, '#d8602a')
    # auger, sand dollar, sea glass, driftwood, pebbles
    with at(-.02, -.165, .031, (0, 86, 200)):
        t = np.linspace(0, 1, 110)
        a = t*TAU*9
        q = .0004+.0085*t
        sweep(np.c_[q*np.cos(a), q*np.sin(a), .075*(1-t)], lambda k, b: .0008+.0088*k, 'gloss', 12, lambda k, b: ramp(.5+.5*np.sin(k*TAU*27+b), '#9a5a2a', '#f0d8b0'), up=(0, 0, 1))
    with at(.05, .16, .034, (5, 8, 0)):
        lathe([(0, 0), (.032, 0), (.034, .002), (.03, .005), (.012, .0085), (0, .009)], m='bone#efe6d2', seg=40)
        for i in range(5):
            b = i*TAU/5
            with at(*polar(.013, b, .0082), rot=(0, 8, math.degrees(b))):
                extr(circ(.009, 14, ry=.0035), .0006, m='bone#b8a888', plane='xy', b=0)
    for p, r, c in (((.24, -.02), .012, '#4ab8a0'), ((-.2, -.12), .01, '#6a9ae0'), ((-.02, .1), .009, '#9ad06a')):
        blob(r, (*p, .03), 'gem'+c, (1.3, .9, .5), n=.12, sub=3)
    sweep(path([(-.27, -.02, .03), (-.21, -.07, .042), (-.13, -.1, .036), (-.09, -.14, .032)], 26), lambda k, b: .0095*np.interp(k, [0, .1, .6, 1], [.3, 1, .8, .25])*(1+.14*np.sin(b*3+k*8)), 'bark#a89a86', 12)
    for i in range(34):
        z, q = g.uniform(0, TAU), math.sqrt(g.uniform(.1, .9))
        x, y = .29*q*math.cos(z), .22*q*math.sin(z)
        ball(g.uniform(.004, .01), (x, y, .031*(1-q**5)), 'gloss'+('#7f858c', '#d8d0c8', '#a87a6a', '#5c5a58')[i % 4], s=(1.2, .85, .55), rot=(0, 0, 40*i), seg=10, rows=6)
