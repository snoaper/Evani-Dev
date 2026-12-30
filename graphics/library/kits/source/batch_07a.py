"""Batch 7: horror props, sci-fi base modules, office, frozen and desert nature, desserts."""
from batch_07_parts import *  # noqa: F401,F403
from batch_07_parts import S

HR = 'survival-horror psychological-horror escape-room-and-hidden-object point-and-click-adventure'


# ---- horror
@asset('fantasy', 'coffin-open-vampire', HR, 'casket halloween gothic')
def _():
    o = np.array([(-.24, -.95), (.24, -.95), (.4, .45), (.25, .95), (-.25, .95), (-.4, .45)])
    w, g, red = 'wood#3a2519', 'gold', 'cloth#8a1626'
    extr(inset(o, -.03), .035, m=w, plane='xy', b=.01)
    extr(inset(o, -.012), .03, (0, 0, .034), w, 'xy', b=.012)
    extr(o*.98, .4, (0, 0, .06), w, 'xy', b=.004, holes=[inset(o*.98, .035)])
    extr(inset(o, -.012), .03, (0, 0, .445), w, 'xy', b=.012, holes=[inset(o, .04)])
    extr(inset(o, .03), .03, (0, 0, .06), red, 'xy', b=.005)
    I = inset(o*.98, .036)
    for i in range(6):
        a, b = I[i], I[(i+1) % 6]
        L = np.linalg.norm(b-a)
        quilt(lambda u, v: (*(a+(b-a)*u), .085+.355*v), max(1.5, round(L/.19)), 2, .028, red, res=7)
        c, d = o[i]*.98, o[(i+1) % 6]*.98
        n = np.array([(d-c)[1], -(d-c)[0]])/L
        # raised frame round each side panel
        e0, e1 = c+(d-c)*.09, c+(d-c)*.91
        for z in (.13, .39):
            beam((*(e0+n*.004), z), (*(e1+n*.004), z), .016, .022, w)
        for e in (e0, e1):
            beam((*(e+n*.004), .13), (*(e+n*.004), .39), .022, .016, w, (n[0], n[1], 0))
        if L > .8:
            for t in (.27, .73):
                p = c+(d-c)*t
                with at(p[0], p[1], .27, (0, 0, math.degrees(math.atan2(n[1], n[0]))+90)):
                    lathe([(.05, 0), (.046, .008), (.034, .011), (.028, .017), (0, .019)], (0, 0, 0), g, 24, FACE['-y'], flute=(8, .07))
                    torus(.052, .0075, (0, -.024, -.045), g, axis='y', seg=28, seg2=8)
                    ball(.013, (0, -.02, .004), g, seg=12, rows=8)
    # mattress and pillow
    q = inset(o, .085)
    for k in range(9):
        y = -.8+k*.165
        hw = np.interp(y, [-.95, .45, .95], [.24, .4, .25])-.075
        p = rbox(2*hw, .17, .075, (0, y, .085), red, r=.036, n=4, nd=(8, 1, 1))
        rough(p, .006, 14)
    p = rbox(.36, .23, .06, (0, .68, .16), 'cloth#d9c3c0', (6, 0, 0), r=.028, n=4, nd=(10, 7, 2), puff=.03)
    rough(p, .007, 16)
    k = rrect(.37, .24, .02, 3)
    stitch([(x, .68+y, .197+y*.1) for x, y in k], 44, 'gold', .0022, True)
    with node('lid', .42, 0, .48, (0, 62, 0)):
        c = o+[-.36, 0]
        extr(inset(c, -.012), .028, (0, 0, 0), w, 'xy', b=.01)
        extr(inset(c, .035), .022, (0, 0, .027), w, 'xy', b=.01); extr(inset(c, .085), .018, (0, 0, .048), w, 'xy', b=.012)
        quilt(lambda u, v: (-.36+(2*u-1)*np.interp(.88-1.76*v, [-.95, .45, .95], [.24, .4, .25])*.87, .88-1.76*v, -.004), 4, 9, .026, red, res=6)
        with at(-.36, .1, .066):
            extr([(-.028, -.72), (.028, -.72), (.02, .12), (.2, .1), (.2, .16), (.02, .15), (.03, .42), (-.03, .42), (-.02, .15), (-.2, .16), (-.2, .1), (-.02, .12)], .012, m=g, plane='xy', b=.005)
            for x, y, a in ((0, .43, 90), (.205, .13, 0), (-.205, .13, 180), (0, -.73, -90)):
                [ball(.017, (x+.021*math.cos(math.radians(a+d)), y+.021*math.sin(math.radians(a+d)), .008), g, s=(1, 1, .5), seg=12, rows=8) for d in (-85, 0, 85)]
            torus(.055, .008, (0, .13, .008), g, seg=26, seg2=8); gem(.026, (0, .13, .014), 'gem#c0142a', setting=g)
        for y in (-.55, 0, .5):
            cyl(.009, .11, (.012, y, .012), g, axis='y')


@asset('fantasy', 'gravestone-cracked', HR+' action-roguelite', 'tomb graveyard cemetery')
def _():
    g = ground(.62, .16, 'soil', 1.55, f=2.4)
    S.parts[-1].V[:, 1] -= .42
    m = 'stone#8b8d86'
    ashlar(.92, .4, .1, (0, .02, 0), m, chip=.2, cuts=7); ashlar(.76, .28, .1, (0, .02, .095), m, chip=.16, cuts=6)
    with at(0, .02, .185, (-5, 3.5, 0)):
        top = [(.3*math.cos(t), .62+.3*math.sin(t)) for t in np.linspace(0, math.pi, 22)]
        o = np.vstack([[(-.3, 0), (.3, 0)], [(.3, .2), (.3, .4)], top, [(-.3, .4), (-.3, .2)]])
        crack = [(.34, .56), (.2, .50), (.15, .53), (.05, .42), (-.02, .44), (-.09, .33), (-.2, .3), (-.34, .22)]
        def cut():
            up = np.array([(x, z+.007+.004*math.sin(x*70)) for x, z in crack]); dn = np.array([(x, z-.007) for x, z in crack])[::-1]
            extr(np.vstack([up, dn]), .5, m=m, b=0)
        def bite():
            for x, z, r in ((.33, .57, .055), (-.32, .23, .06), (.27, .86, .07), (-.3, .02, .05)):
                blob(r, (x, -.05, z), m, (1, 2.4, .9), n=.25, sub=2)
        def hollow():
            extr(np.vstack([[(-.235, .07), (.235, .07)], [(.235*math.cos(t), .62+.235*math.sin(t)) for t in np.linspace(0, math.pi, 22)]]), .02, (0, -.082, 0), m, b=0)
        def letters():
            sign('RIP', .115, (0, -.074, .6), m, t=.022, b=0)
            sign('1666 - 1692', .038, (0, -.074, .535), m, t=.018, bold=5, b=0)
        p = carve(lambda: extr(o, .15, m=m, b=.014), cut, bite, hollow, letters)
        p.V, p.F = p.V, p.F
        dense(p, .035); rough(p, .0035, 38)
        hue(p, lambda V: 1-.4*np.clip(.5+.55*waves(V, 9, 4), 0, 1)-.25*step(V[:, 1], -.055, -.066)*0)
        # bas-relief skull with wings above the name
        with at(0, -.07, .79):
            sdf([((0, 0, .015), None, (.034, .018, .033), 0, '#ffffff'), ((0, -.002, -.018), None, (.022, .015, .018), 0, '#ffffff')], .01, 34, m, cuts=[((s*.013, -.018, .012), None, (.0085, .012, .008), 0, '#fff') for s in sides()]+[((0, -.02, -.006), None, (.004, .01, .006), 0, '#fff')])
            for s in sides():
                for i in range(5):
                    acanthus(.095-.009*i, .024, (s*.028, .002, .012-.009*i), (90, 0, 0) if s > 0 else (90, 180, 0), m, .15, 1, t=.006, n=6)
        for i in range(9):
            x, z = pick((-.29, .1), (.28, .15), (-.2, .82), (.1, .9), (-.27, .6), (.29, .4))
            blob(rand(.025, .06), (x+rand(-.03, .03), rand(-.06, .06), z+rand(-.04, .04)), 'leaf', (1, 1.1, .8), n=.3, freq=5, sub=2, tint=('#33491f', '#7d9440'))
    for i, (x, y, s) in enumerate(((.42, -.16, .1), (.36, -.24, .06), (-.4, -.2, .075), (.47, -.1, .045), (-.33, -.27, .04))):
        rock(s, s*.8, s*.6, (x, y, .03), m, (0, 0, i*50), sub=2)
    for i in range(26):
        a = rand(0, TAU)
        x, y = .56*math.cos(a), -.3+.68*math.sin(a)
        tuft(14, rand(.1, .24), .011, .05, at_=(x, y, .0), seg=4, tint=('#3a4f22', '#93a552'))
    for i in range(7):
        a = -1.9+i*.28
        x0, y0 = -.05+.02*(i % 3), -.36
        p = [(x0, y0, .175), (x0+.09*math.cos(a), y0+.12*math.sin(a), .2), (x0+.17*math.cos(a), y0+.23*math.sin(a), .185)]
        tube(p, [.004, .0035, .003], 'leaf#566b35', 6, 4)
        [leaf(.05, .018, p[1], 'leaf#5f7a3a', (0, -15, math.degrees(a)+d), t=0) for d in (-50, 45)]
        with at(*p[2], rot=(70*math.sin(a+1.6), 65, math.degrees(a))):
            for r, k in ((0, 4), (1, 5), (2, 6)):
                for j in ring(k, .003+.004*r, r*31):
                    leaf(.03, .026, m='leaf'+('#9c2433', '#c9a6b4', '#ddd3b8')[i % 3], rot=(0, -78+r*17, 0), droop=.5, n=4)
    lathe([(.03, 0), (.034, .02), (.035, .05), (.035, .1), (.03, .1), (0, .02)], (.3, -.27, .05), 'glass', 18); candle(.055, .018, (.3, -.27, .06))


@asset('fantasy', 'lantern-skull-hanging', HR+' '+RPG, 'light candle halloween')
def _():
    k = 'blackiron'
    torus(.032, .0065, (0, 0, .635), k, axis='y', seg=26, seg2=9)
    link((0, 0, .6), (0, 0, .425), .034, .0045, k)
    b = 'bone#e2d6bb'
    skull(.1, (0, 0, .235), b, glow='glow#ff8a2a*2')
    lathe([(0, .43), (.012, .43), (.014, .415), (.03, .405), (.06, .385), (.088, .358), (.112, .35), (.113, .343), (.1, .342), (.08, .352), (0, .37)][::-1], m=k, seg=32)
    for i in ring(8, 0, 22.5):
        tube([(.016, 0, .418), (.06, 0, .39), (.09, 0, .361), (.114, 0, .351), (.127, 0, .362), (.121, 0, .373)], [.003, .0035, .0035, .004, .003, .002], k, 6, 4)
        ball(.0045, (.121, 0, .374), k, seg=8, rows=6)
    for z, r in ((.335, .105), (.06, .105)):
        lathe([(r-.004, -.007), (r+.004, -.007), (r+.004, .007), (r-.004, .007), (r-.004, -.007)], (0, 0, z), k, 40)
        [rivet(.0042, ((r+.0035)*math.cos(a), (r+.0035)*math.sin(a), z), 'z', k) for a in ()]
    for i in ring(4, .105, 45):
        tube([(0, 0, .345), (.012, 0, .28), (.016, 0, .19), (.01, 0, .1), (0, 0, .055), (-.012, 0, .02), (.004, 0, .004), (.02, 0, .008), (.018, 0, .022)], [.005, .0055, .006, .0055, .006, .006, .0055, .005, .003], k, 8, 5)
        for z in (.335, .06):
            with at(.005, 0, z):
                bolt(.0045, (0, 0, 0), 'x', k)
        volute(.022, .0032, (.014, 0, .255), (90, 90, 90), k, 1.2, .6)
    lathe([(0, .04), (.05, .043), (.09, .05), (.104, .058), (.09, .062), (0, .055)], m=k, seg=32)
    for i, (x, y, h) in enumerate(((.0, .045, .05), (-.055, .02, .035), (.055, .022, .028))):
        candle(h, .013, (x, y, .057))


@asset('home', 'electric-chair-old', HR, 'prison asylum execution')
def _():
    w, l, st = 'wood#6a4e38', 'leather#4a2d1c', 'steel'
    for x in sides():
        log((x*.3, -.29, 0), (x*.3, -.29, .74), .095, .095, w, (1, 0, 0)); log((x*.3, .3, 0), (x*.3, .36, 1.5), .095, .1, w, (1, 0, 0))
        log((x*.3, -.27, .12), (x*.3, .3, .12), .05, .08, w); log((x*.3, -.27, .43), (x*.3, .31, .43), .06, .1, w)
        board(.13, .7, .05, (x*.33, -.03, .74), w)
        [bolt(.013, (x*.35, y, z), 'x' if x > 0 else '-x', st) for y, z in ((-.29, .43), (.3, .43), (-.29, .12), (.3, .12), (-.29, .7), (.32, .7))]
    log((-.27, -.29, .12), (.27, -.29, .12), .05, .08, w); log((-.27, -.29, .42), (.27, -.29, .42), .06, .1, w); log((-.27, .3, .42), (.27, .3, .42), .06, .1, w)
    for i in range(5):
        board(.62, .128, .045, (0, -.27+i*.133, .475), w)
    for i in range(4):
        z = .62+i*.23
        board(.56, .035, .17, (0, .287+.05*z-.035, z), w, (-2.9, 0, 0)); [bolt(.011, (s*.24, .262+.05*z-.035, z+.085), '-y', st) for s in sides()]
    log((-.36, .365, 1.53), (.36, .365, 1.53), .1, .07, w)
    def strap(p, W, m=l):
        P = spline(p, 6)
        for a, b in ():
            pass
        n = len(P)
        sheet(lambda u, v: tuple(P[min(n-1, int(round(v*(n-1))))]+np.array(W)*(u-.5)), 2, n-1, m, .007)
    for s in sides():
        for y in (-.2, .02):
            a = np.radians(np.linspace(-15, 195, 13))
            strap([(s*.33+.077*math.cos(t), y, .765+.062*math.sin(t)) for t in a], (0, .042, 0))
            with wall((s*.33, y, .831), 'z'):
                torus(.021, .0035, (0, 0, .003), st, seg=4, seg2=6, rot=(0, 0, 45)); rod((0, -.0, .003), (.02, 0, .006), .0028, st)
        a = np.radians(np.linspace(0, 360, 20))
        strap([(s*.2+.062*math.cos(t), -.35+.055*math.sin(t), .2) for t in a], (0, 0, .045)); box(.03, .012, .05, (s*.2, -.408, .175), st, b=.003); box(.05, .03, .025, (s*.26, -.33, .187), st)
    strap([(-.29, .2, .92), (-.22, .12, .93), (0, .08, .935), (.22, .12, .93), (.29, .2, .92)], (0, 0, .065)); [torus(.036, .0045, (.05, .078, .935), st, seg=4, seg2=6, rot=(90, 45, 0)) for _ in (0,)]
    strap([(-.29, .2, 1.13), (-.2, .15, 1.13), (0, .13, 1.135), (.2, .15, 1.13), (.29, .2, 1.13)], (0, 0, .045))
    # headpiece on its bracket
    tube([(0, .4, 1.55), (0, .42, 1.72), (0, .3, 1.76), (0, .17, 1.68)], .014, 'iron', 9)
    with at(0, .16, 1.42):
        lathe([(.107, 0), (.112, .01), (.108, .05), (.09, .1), (.055, .135), (.02, .147), (0, .148), (0, .138), (.05, .125), (.082, .095), (.1, .05), (.102, 0)][::1], m='iron', seg=30)
        torus(.109, .006, (0, 0, .01), l, seg=30, seg2=8); [tube([(.11*math.cos(a), .11*math.sin(a), .01), (.075*math.cos(a), .075*math.sin(a), .105), (0, 0, .15)], .004, 'copper', 6, 4) for a in (0, 1.57, 3.14, 4.71)]
        lathe([(.03, 0), (.03, .015), (.014, .02), (.014, .05), (.02, .055), (.02, .065), (0, .07)], (0, 0, .145), 'copper', 18)
        for s in sides():
            strap([(s*.1, 0, .02), (s*.1, -.005, -.08), (s*.055, -.01, -.16)], (0, .025, 0))
        coil(.012, .003, 6, (0, 0, .2), 'copper')
    hose([(0, .16, 1.63), (.1, .3, 1.72), (.32, .46, 1.45), (.45, .44, .75), (.5, .4, .15), (.62, .25, .03), (.8, .24, .06)], .015, 'rubber', 54, 'copper')
    # switch box
    with at(.82, .12, 0):
        rbox(.27, .22, .62, m='enamel#4d5a4c', r=.02, n=3); rbox(.3, .25, .03, (0, 0, .62), 'enamel#4d5a4c', r=.01)
        with wall((0, -.11, .31)):
            plate(.22, .5, .012, 'enamel#59685a', screws=.008)
            for x, c in ((-.055, .3), (.055, 1.1)):
                lathe([(.045, 0), (.045, .018), (.038, .02), (.037, .012), (0, .012)], (x, .165, .012), 'brass', 28); cyl(.036, .002, (x, .165, .023), 'white'); rod((x, .165, .028), (x+.028*math.cos(c), .165+.028*math.sin(c), .028), .0018, 'black', seg=5)
                [box(.002, .007, .001, (x+.03*math.cos(a), .165+.03*math.sin(a), .0252), 'black', (0, 0, math.degrees(a)-90), b=0) for a in np.linspace(.2, 2.94, 9)]
            box(.03, .19, .006, (0, -.03, .012), 'black'); sign('DANGER', .025, (0, -.205, .014), 'paint#d8b020', (-90, 0, 0), t=.004)
            [lathe([(.013, 0), (.011, .01), (0, .016)], (x, .09, .012), 'glow#ff3a20*1.6' if x < 0 else 'gem#2a8a3a', 14) for x in (-.03, .03)]
        with node('lever', 0, -.125, .27, (32, 0, 0)):
            for s in sides():
                box(.008, .02, .17, (s*.018, 0, 0), 'copper', b=.002)
            box(.06, .024, .03, (0, 0, .16), 'black', b=.006); lathe([(.009, 0), (.011, .02), (.014, .05), (.011, .075), (0, .08)], (0, 0, .185), 'gloss#a8221a', 16)
        cyl(.012, .06, (0, -.125, .27), 'steel', axis='x')


@asset('fantasy', 'gallows-wooden', HR+' open-world-rpg', 'execution western medieval')
def _():
    w, d = 'wood#6b4d35', 'wood#8d7c68'
    deck(2.7, 2.25, .07, 11, (0, 0, 1.2), d, along_='y', nails=.012, gap=.012)
    for y in (-.98, 0, .98):
        log((-1.3, y, 1.13), (1.3, y, 1.13), .12, .14, w)
    for x in sides():
        for y in sides():
            log((x*1.15, y*.95, -.02), (x*1.15, y*.95, 1.07), .16, .16, w, (1, 0, 0)); log((x*1.15, y*.95, .45), (x*.45, y*.98, 1.08), .1, .1, w)
            log((x*1.15, y*.95, .4), (x*1.15, y*.3, 1.05), .09, .09, w, (1, 0, 0)); ashlar(.34, .34, .1, (x*1.15, y*.95, -.03), 'stone#86837a')
        log((x*1.2, -1.05, 1.0), (x*1.2, 1.05, 1.0), .09, .14, w); [bolt(.022, (x*1.25, y, 1.0), 'x' if x > 0 else '-x', 'blackiron') for y in (-.95, .95)]
    log((1.0, .7, 1.1), (1.0, .7, 4.25), .2, .2, w, (1, 0, 0)); log((1.3, .7, 4.12), (-.8, .7, 4.12), .18, .18, w); log((1.0, .7, 3.2), (.2, .7, 4.05), .12, .12, w); log((1.0, .7, 2.0), (1.0, -.1, 1.25), .11, .11, w, (1, 0, 0)); log((1.0, .7, 2.0), (.2, .7, 1.25), .11, .11, w)
    for z in (1.29, 4.1):
        box(.23, .23, .05, (1.0, .7, z), 'blackiron', b=.006); [bolt(.018, (1.0+x, .583, z+.025), '-y', 'blackiron') for x in (-.07, .07)]
    # rope over the beam, cleat and noose
    lash((-.47, .7, 4.12), (-.33, .7, 4.12), .135, .021)
    cord([(-.4, .7, 4.0), (-.4, .7, 3.6), (-.4, .7, 3.32)], .024)
    coil(.036, .017, 8, (-.4, .7, 3.05), 'rope', step_=14)
    lathe([(0, 0), (.03, 0), (.03, .3), (0, .3)], (-.4, .7, 3.04), 'rope', 10)
    cord([(-.4+.0, .7, 3.06)]+[(-.4+.14*math.sin(a), .7, 2.87-.18*math.cos(a+math.pi)*-1) for a in np.linspace(.3, TAU-.3, 14)]+[(-.4, .7, 3.06)], .02)
    cord([(-.45, .62, 4.13), (.2, .6, 4.1), (.86, .6, 3.9), (.9, .6, 2.9), (.9, .6, 2.45)], .02); box(.06, .1, .26, (.88, .62, 2.3), w); coil(.07, .018, 4, (.88, .57, 2.38), 'rope')
    # trapdoor, set in the deck
    with node('trapdoor', -.4, .4, 1.272):
        for i in range(4):
            board(.17, .72, .03, (-.27+i*.18, .3, .0), 'wood#5d4431')
        [board(.74, .09, .025, (0, y, .029), 'wood#5d4431') for y in (.06, .54)]; torus(.045, .008, (0, .3, .035), 'blackiron', seg=22, seg2=7)
        for x in (-.26, .26):
            box(.05, .26, .012, (x, .02, .053), 'blackiron', b=.003); [rivet(.012, (x, y, .064), 'z', 'blackiron') for y in (-.06, .1)]; cyl(.016, .07, (x, -.06, .04), 'blackiron', axis='x')
    # lever
    box(.1, .3, .12, (.45, -.6, 1.27), w)
    with node('lever', .45, -.6, 1.36, (22, 0, 0)):
        rod((0, 0, 0), (0, 0, .75), .022, 'blackiron'); lathe([(.026, 0), (.032, .06), (.026, .15), (0, .16)], (0, 0, .7), 'leather', 14)
    for s in sides():
        log((-.4+s*.42, -2.5, 0), (-.4+s*.42, -1.08, 1.24), .07, .2, w, (1, 0, 0)); log((-.4+s*.42, -2.4, 0), (-.4+s*.42, -2.4, .95), .08, .08, w, (1, 0, 0)); log((-.4+s*.42, -1.1, 1.2), (-.4+s*.42, -1.1, 2.1), .08, .08, w, (1, 0, 0)); log((-.4+s*.42, -2.5, .9), (-.4+s*.42, -1.05, 2.1), .06, .08, w, (1, 0, 0))
    for i in range(7):
        t = (i+.6)/7.3
        board(.86, .26, .045, (-.4, -2.5+1.42*t, 1.24*t+.04), d)


@asset('home', 'painting-haunted-portrait', HR, 'frame picture antique')
def _():
    g = 'gold'
    W, H = .42, .56
    # moulded frame: profile swept round a mitred rectangle
    prof = [(-.075, .03), (-.075, -.02), (-.05, -.045), (-.03, -.05), (-.02, -.036), (.0, -.03), (.02, -.05), (.045, -.056), (.06, -.04), (.07, -.02), (.07, .03)]
    R = []
    for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1)):
        R.append([(sx*(W+o), y, .63+sz*(H+o)) for o, y in prof])
    for a, b in zip(R, R[1:]):
        loft([a, b], g, soft=40)
    for i in range(4):
        a, b = np.array(R[i]).mean(0), np.array(R[i+1]).mean(0)
        n = int(np.linalg.norm(b-a)/.03)
        for k in range(1, n):
            p = a+(b-a)*k/n
            d = np.array([p[0], 0, p[2]-.63]); d /= np.linalg.norm(d)
            q = p.copy(); q[0] = np.clip(q[0], -W+.06, W-.06) if i % 2 == 0 else math.copysign(W-.062, p[0]); q[2] = .63+(math.copysign(H-.062, p[2]-.63) if i % 2 == 0 else np.clip(p[2]-.63, -H+.06, H-.06))
            ball(.0085, (q[0], -.012, q[2]), g, seg=8, rows=5)
    for sx in sides():
        for sz in sides():
            with at(sx*W, -.052, .63+sz*H, (90, 0, 0)):
                for a in (45, 0, 90, -30, 120):
                    q = a if sx*sz > 0 else -a
                    acanthus(.13 if a in (45,) else .11, .06, (0, 0, .004), (0, -8, (q if sx > 0 else 180+q)), g, .5, 4, t=.007)
                ball(.024, (0, 0, .012), g, s=(1, 1, .7), seg=16, rows=8); torus(.027, .005, (0, 0, .008), g, seg=22, seg2=6)
    for sz in sides():
        with at(0, -.05, .63+sz*(H+.01)):
            [volute(.032, .0085, (s*.05, 0, sz*.018), (0, 0 if s > 0 else 180, 0), g, 1.4, 1.3, flip=sz) for s in sides()]
            acanthus(.1, .08, (0, -.004, 0), (90, -90*sz, 0), g, .4, 4, t=.007)
    # canvas: painted into dense vertex colour, with a shallow relief
    X = 150; Y = 190
    def pic(u, v):
        x, z = (u-.5)*2, (v-.5)*2.6
        return x, z
    def relief(u, v):
        x, z = pic(u, v)
        f = max(0, 1-(x/.42)**2-((z-.42)/.56)**2)**.5
        nose = .35*math.exp(-(x/.05)**2)*step(np.array([z]), .72, .32)[0]*step(np.array([z]), .2, .3)[0]
        b = max(0, 1-(x/.95)**2-((z+1.1)/.95)**2)**.5
        return ((u-.5)*.74, .004-.03*max(f*(1+nose), b*.8), .1+v*1.06)
    p = sheet(relief, X, Y, 'paper#ffffff', 0)
    x, z = p.local[:, 0]/.37, (p.local[:, 2]-.1)/1.06*2.6-1.3
    nz = waves(np.c_[x*3, z*3, x*0], 1.2, 3)
    E = lambda cx, cz, rx, rz, s=.12: 1-step(np.sqrt(((x-cx)/rx)**2+((z-cz)/rz)**2), 1-s, 1+s)
    C = mix('#0d0b0a', '#4a3a26', np.exp(-((x-.1)**2+(z-.5)**2)*1.1)*(.8+.3*nz))
    def lay(h, w):
        nonlocal C
        C = C+(lin(h)-C)*np.clip(w, 0, 1)[:, None]
    lay('#120d0b', E(0, .42, .56, .74, .1)); lay('#120d0b', E(-.36, -.1, .24, .7, .2)); lay('#120d0b', E(.36, -.1, .24, .7, .2))
    lay('#30101a', E(0, -1.3, .92, .96, .06)); lay('#611a2a', E(-.35, -1.0, .3, .6, .7)*.8); lay('#1a080e', E(.4, -1.1, .3, .7, .8)*.8)
    lay('#8f8f78', E(0, -.22, .2, .32, .15)); lay('#4d4c42', E(.1, -.25, .14, .3, .6))
    lay('#b9bba0', E(0, .4, .4, .55, .06)); lay('#6c7060', E(.3, .32, .25, .6, .9)*.9); lay('#d9d8bc', E(-.12, .62, .2, .26, .9)*.7)
    for s in sides():
        lay('#3b2e2f', E(s*.17, .47, .135, .1, .5)); lay('#14100f', E(s*.17, .47, .09, .055, .25)); lay('#e02a14', E(s*.17, .465, .035, .036, .25)); lay('#ffd9a0', E(s*.17-.01, .478, .011, .012, .3)); lay('#241a17', E(s*.18, .62-.0, .13, .022, .5)); lay('#7b7a68', E(s*.25, .2, .09, .2, .8)*.8)
    lay('#5d5b4e', E(.05, .3, .035, .16, .8)); lay('#4a453c', E(0, .2, .06, .025, .5)); lay('#4a1418', E(0, .05, .15, .03, .3)); lay('#120606', E(0, .053, .14, .008, .5)); lay('#5e0c12', E(.11, -.04, .012, .08, .5))
    lay('#e0dcc8', E(0, -.5, .16, .12, .1)*(.6+.4*np.sin(x*70)**2)); lay('#c9a34a', E(0, -.62, .06, .07, .15)); lay('#9c1020', E(0, -.62, .035, .045, .2))
    cr = np.abs(waves(np.c_[x*9, z*9, x*0], 1., 11))
    lay('#1a1512', (cr < .018)*.55); p.tint = np.clip(C*(.93+.09*nz[:, None]), 0, 1)
    box(.86, .02, 1.14, (0, .018, .06), 'wood#4a3524'); link((-.3, .03, 1.15), (0, .035, 1.42), .035, .004, 'brass'); link((.3, .03, 1.15), (0, .035, 1.42), .035, .004, 'brass'); rivet(.016, (0, .03, 1.42), '-y', 'brass')


@asset('nature', 'scarecrow-sinister', HR+' farming-sim', 'field halloween pumpkin')
def _():
    d, sk, st = 'wood#85776a', 'cloth#6b5238', 'straw'
    log((0, 0, -.02), (0, 0, 1.75), .075, .07, d, (1, 0, 0), wear=.14, r=.02); log((-.85, .01, 1.36), (.85, .01, 1.3), .055, .055, d, wear=.16, r=.018); lash((-.05, .01, 1.33), (.06, .01, 1.33), .05, .009)
    scatter(9, .28, .1, 'soil', .02); ground(.32, .07, 'soil')
    # coat: draped, with folds and a torn hem
    def coat(u, v):
        a = u*TAU
        z = 1.42-.82*v
        r = np.interp(v, [0, .08, .3, .55, 1], [.075, .15, .165, .155, .25])
        f = .016*v*math.sin(a*9+2*math.sin(v*5))+.012*math.sin(a*5+v*9)*v+.007*math.sin(v*34+a*2)*(v < .7)
        rag = (.05*math.sin(a*13)+.045*math.sin(a*29+1))*step(np.array([v]), .9, 1)[0]
        return (r+f)*1.12*math.cos(a), (r*.78+f)*math.sin(a)-.02, z+rag
    sheet(coat, 90, 34, sk, .008)
    for s in sides():
        def arm(u, v):
            a = u*TAU
            r = np.interp(v, [0, .3, .8, 1], [.1, .085, .075, .1])*(1+.09*math.sin(v*26+a)+.06*math.sin(v*41-a*2))
            rag = .03*math.sin(a*11)*(v > .95)
            return s*(.07+.55*v+rag), r*math.cos(a)*.9*s, 1.335+r*math.sin(a)-.055*math.sin(v*math.pi)-.02*v
        sheet(arm, 26, 30, sk, .007)
        lash((s*.585, .01, 1.315), (s*.615, .01, 1.315), .078, .006)
        for i in range(34):
            a, q = i*2.4, rand(.02, .075)
            c, e = math.cos(a)*q, math.sin(a)*q
            rod((s*.56, c*.6, 1.315+e*.6), (s*(.72+rand(0, .13)), c*1.7, 1.315+e*1.7-.05*rand(0, 1)), .0045, st, .0012, 4)
        for i in range(4):
            tube([(s*.6, (i-1.5)*.02, 1.31), (s*.74, (i-1.5)*.045, 1.32), (s*.86, (i-1.5)*.05, 1.27), (s*.92, (i-1.5)*.045, 1.2)], [.011, .009, .007, .001], 'bark#5e4c3a', 6, 4)
    for i in range(46):
        a = i*2.4
        x, y = .13*math.cos(a), .1*math.sin(a)-.02
        rod((x, y, .7), (x*1.9, y*1.9, .5+rand(-.1, .08)), .0045, st, .0012, 4)
    lash((-.0, -.02, .955), (0, -.02, .99), .192, .012)
    for x, z, a, c, W in ((-.085, 1.17, 8, '#7d4334', .1), (.09, .84, -12, '#46586a', .12), (-.1, .72, 14, '#7a6a35', .1)):
        y = -.02-math.sqrt(max(0, 1-(x/.2)**2))*np.interp(z, [.6, .95, 1.25], [.2, .148, .148])
        with at(x, y, z, (0, a, math.degrees(math.atan(x*1.1/.2)))):
            sheet(lambda u, v: ((u-.5)*W, -.012-.004*math.sin(u*9)*math.sin(v*8), (v-.5)*W*1.1), 6, 6, 'cloth'+c, .004); q = W*.44
            stitch([(-q, -.016, -q*1.1), (q, -.016, -q*1.1), (q, -.016, q*1.1), (-q, -.016, q*1.1)], 20, 'cloth#d8c79a', .0022, True)
    for z in (1.27, 1.12, 1.03):
        cyl(.015, .008, (.012, -.163-.0*z, z), 'wood#3a2a1c', axis='y', seg=14)
    lash((0, -.02, 1.43), (0, -.02, 1.5), .062, .008)
    # carved pumpkin head, hollow and lit
    with at(0, -.03, 1.655, (6, 0, -6)):
        pk = 'gloss#ffffff'
        pr = spline([(.035, -.135), (.1, -.14), (.17, -.085), (.188, 0), (.168, .08), (.1, .122), (.03, .105)], 5)
        N = 110
        def shell(f):
            V = np.array([[(r*f*(1-.075*abs(math.cos(a*5))**6)*math.cos(a), r*f*(1-.075*abs(math.cos(a*5))**6)*math.sin(a), z*f) for a in np.arange(N)*TAU/N] for r, z in pr])
            return V
        def cuts():
            for s in sides():
                extr([(s*.028, .005), (s*.125, .035), (s*.1, .062), (s*.055, .05)], .4, (0, -.2, 0), pk, b=0)
            extr([(-.012, -.02), (.012, -.02), (0, .012)], .4, (0, -.2, 0), pk, b=0)
            M = [(-.135, -.012), (-.1, -.045), (-.082, -.03), (-.062, -.06), (-.04, -.04), (-.018, -.068), (.008, -.045), (.034, -.068), (.056, -.04), (.078, -.058), (.096, -.03), (.135, -.012), (.1, -.075), (.075, -.07), (.055, -.095), (.03, -.078), (.0, -.103), (-.03, -.08), (-.055, -.096), (-.078, -.07), (-.1, -.078)]
            extr(M, .4, (0, -.2, 0), pk, b=0)
        def body(f):
            return lambda: loft(shell(f), pk, soft=60)
        p = carve(body(1), lambda: (body(.88)(), None)[1], cuts)
        r = np.hypot(p.local[:, 0], p.local[:, 1]+.0)
        L = p.V @ np.linalg.inv(S.stack[-1][:3, :3]).T - np.linalg.inv(S.stack[-1])[:3, :3] @ S.stack[-1][:3, 3]*1
        a = np.arctan2(L[:, 1], L[:, 0])
        q = np.abs(np.cos(a*5))**6
        p.tint = mix('#d9691a', '#9c3d0c', q*.8+.25*np.clip(waves(L, 14, 3), 0, 1))
        ball(.13, (0, .02, -.01), 'glow#ff9a2a*1.7', seg=22, rows=14, s=(1, 1, .8))
        tube([(0, 0, .09), (.005, 0, .13), (.03, .01, .165), (.045, .02, .17)], [.032, .02, .017, .02], 'bark#5e6a35', 9, 4)
        # battered hat
        with at(.005, .02, .098, (-7, 5, 0)):
            h = lathe([(0, 0), (.13, 0), (.25, -.012), (.262, -.004), (.25, .002), (.135, .016), (.125, .07), (.112, .13), (.085, .168), (.045, .16), (0, .172)], m='cloth#352a22', seg=44, sm=3)
            rough(h, .011, 13); lathe([(.137, .012), (.142, .018), (.137, .042), (.13, .046)], m='leather#7a3a24', seg=40); box(.034, .008, .034, (0, -.141, .012), 'brass', b=.004)
    # crow
    with at(.52, .0, 1.37, (0, 0, 28)):
        k = '#191a20'
        V = sdf([((0, .05, .07), (0, -.02, .1), .035, .045, k), ((0, -.04, .135), None, (.03, .035, .03), 0, k), ((0, .06, .065), (0, .19, .02), .026, .012, k)], .02, 44, 'fur#ffffff')
        rod((0, -.065, .137), (0, -.118, .125), .0115, 'gloss#1a1a1c', .001, 8)
        for s in sides():
            eyeball(.0075, (s*.024, -.055, .147), (s, -.5, .1), '#d8401a'); [leaf(.15-.012*i, .04, (s*(.04+.002*i), -.02, .115-.014*i), 'fur'+k, (0, 12+3*i, 90-s*4), droop=.2, t=.003) for i in range(4)]
            rod((s*.015, .015, .05), (s*.018, .005, -.0), .0035, 'gloss#1a1a1c'); [rod((s*.018, .005, 0), (s*.018+.012*(i-1), -.03, -.006), .003, 'gloss#1a1a1c', .001, 5) for i in range(3)]


@asset('nature', 'spider-web-corner', HR+' '+RPG, 'cobweb halloween dungeon')
def _():
    hub = np.array([.75, -.1, .85])
    E = [np.array(p) for p in ((0, 0, 1.9), (0, 0, 1.5), (0, 0, 1.05), (0, 0, .62), (0, 0, .2), (.32, -.01, 0), (.68, -.02, 0), (1.08, -.03, 0), (1.5, -.02, 0), (1.62, -.03, .42), (1.5, -.05, .8), (1.3, -.05, 1.18), (1.05, -.05, 1.55), (.78, -.04, 1.72), (.45, -.02, 1.9))]
    W, D = 'cloth#eceef1', 'glass'
    for p in E:
        L = np.linalg.norm(p-hub)
        tube([tuple(p), tuple(p+(hub-p)*.06), tuple((p+hub)/2+[0, 0, -.012*L]), tuple(hub)], [.009, .0045, .0035, .003], W, 5, 5)
        for k in range(3):
            q = p+np.array([rand(-.05, .05) if p[2] < .01 or p[2] > 1.85 else 0, 0, rand(-.06, .06) if p[0] < .01 or p[0] > 1 else 0])
            rod(tuple(q), tuple(p+(hub-p)*rand(.07, .16)), .002, W, seg=4)
    J = [min(1, .12+.88*(j/15)**1.05) for j in range(1, 15)]
    n = len(E)
    for j, t in enumerate(J):
        for i in range(n):
            if (i*7+j*5) % 43 == 0:
                continue
            a, b = E[i], E[(i+1) % n]
            t1 = min(.97, t+.004*math.sin(i*3+j)); t2 = min(.97, t+.004*math.sin((i+1) % n*3+j))
            p, q = hub+(a-hub)*t1+[0, 0, -.012*4*t1*(1-t1)], hub+(b-hub)*t2+[0, 0, -.012*4*t2*(1-t2)]
            c = np.linalg.norm(q-p)
            m_ = (p+q)/2+(hub-(p+q)/2)*.05-np.array([0, 0, .06*c])
            tube([tuple(p), tuple(m_), tuple(q)], .0021, W, 4, 4)
            if (i+j) % 3 == 0:
                [ball(rand(.004, .0075), tuple(m_+(q-p)*s*.16), 'gem#dfeaf2', seg=7, rows=5) for s in (-1, .2, 1)]
    coil(.012, .003, 5, tuple(hub-[0, 0, .01]), W, (90, 0, 0), .004, .05)
    for k, (x, z) in enumerate(((.28, 1.42), (1.12, .3))):
        with at(x, -.045+.02*k, z, (0, 30+70*k, 0)):
            p = lathe([(0, 0), (.02, .015), (.034, .06), (.03, .1), (.012, .13), (0, .135)], m=W, seg=16, sm=3); rough(p, .004, 60)
            [torus(.03-.0006*abs(i-4)**2, .002, (0, 0, .02+i*.013), W, (12*(-1)**i, 9, 0), seg=16, seg2=5) for i in range(8)]
    # spider
    with at(.96, -.13, .98, (90, 0, 25)):
        f = 'fur#1f1a1c'
        a = blob(.082, (0, .115, .005), f, (.88, 1.12, .86), n=.02, sub=4)
        hue(a, lambda V: 1.0+.7*np.clip(np.sin(V[:, 1]*95), 0, 1)*.6)
        sdf([((0, .02, 0), (0, -.045, .004), .032, .038, '#ffffff'), ((-.012, -.075, -.004), (-.012, -.1, -.03), .012, .008, '#ffffff'), ((.012, -.075, -.004), (.012, -.1, -.03), .012, .008, '#ffffff')], .014, 44, f)
        extr([(-.022, .034), (.022, .034), (.004, .0), (.022, -.034), (-.022, -.034), (-.004, 0)], .006, (0, .12, .068), 'gloss#c8141c', 'xy', b=.002)
        for i in range(90):
            t, z = i*2.4, 1-2*(i+.5)/90
            v = np.array([math.cos(t)*math.sqrt(1-z*z)*.072, math.sin(t)*math.sqrt(1-z*z)*.092, z*.07])
            rod(tuple(v+[0, .115, .005]), tuple(v*1.18+[0, .125, .005]), .0012, f, .0003, 4)
        for s in sides():
            rod((s*.012, -.1, -.03), (s*.006, -.106, -.05), .004, 'gloss#5a1a10', .0005, 7)
            [ball(r, (s*x, y, z), 'gloss#100808', seg=10, rows=7) for x, y, z, r in ((.009, -.078, .021, .0085), (.024, -.066, .022, .006), (.012, -.066, .034, .005), (.03, -.052, .028, .0045))]
            tube([(s*.02, -.07, 0), (s*.04, -.11, .012), (s*.03, -.135, -.02)], [.008, .007, .004], f, 7)
            for i in range(4):
                q = math.radians(58-i*39)
                d = np.array([s*math.cos(q), -math.sin(q)*-1*(-1), 0])
                P = [np.zeros(3)+d*.02, d*.08+[0, 0, .05], d*.13+[0, 0, .082], d*.19+[0, 0, .02], d*.23+[0, 0, -.045], d*.255+[0, 0, -.05]]
                tube([tuple(p) for p in P], [.011, .012, .009, .0075, .005, .002], f, 8, 5)
                for k in range(1, 4):
                    ball((.0125, .0098, .0062)[k-1], tuple(P[k]), f, seg=9, rows=6)
                Q = spline(P, 5)
                for k in range(3, len(Q), 1):
                    v = S.rng.normal(size=3); v /= np.linalg.norm(v)
                    rod(tuple(Q[k]), tuple(Q[k]+v*.017), .0009, f, .0002, 3)


@asset('home', 'wheelchair-rusty', HR, 'hospital asylum abandoned')
def _():
    st, cl = 'rust#8a6a58', 'leather#3d2b21'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.31, .12, .305, (0, s*3, 0)):
            torus(.287, .017, m='rubber', axis='x', seg=64, seg2=10)
            lathe([(.27, -.012), (.276, -.012), (.272, 0), (.276, .012), (.27, .012), (.262, .006), (.262, -.006), (.27, -.012)], m='steel', seg=56, axis='x')
            torus(.268, .0085, (s*.042, 0, 0), 'steel', axis='x', seg=56, seg2=8); [rod((0, .266*math.cos(a), .266*math.sin(a)), (s*.042, .268*math.cos(a), .268*math.sin(a)), .004, 'steel', seg=6) for a in np.arange(6)*TAU/6]
            lathe([(.012, -.04), (.028, -.035), (.028, -.028), (.016, -.02), (.016, .02), (.028, .028), (.028, .035), (.012, .04), (0, .045)], m='steel', seg=20, axis='x'); bolt(.012, (s*.044, 0, 0), 'x' if s > 0 else '-x', 'steel')
            for i in range(28):
                a, k = i*TAU/28, (-1 if i % 2 else 1)
                b = a+(.42 if i % 4 < 2 else -.42)
                rod((k*.03, .026*math.cos(b), .026*math.sin(b)), (0, .264*math.cos(a), .264*math.sin(a)), .0016, 'steel', seg=5)
        with node('caster_l' if s > 0 else 'caster_r', s*.245, -.37, .093):
            torus(.074, .019, m='rubber', axis='x', seg=32, seg2=9); lathe([(0, -.012), (.05, -.012), (.06, -.007), (.06, .007), (.05, .012), (0, .012)], m=st, seg=26, axis='x'); [cyl(.009, .03, (0, .035*math.cos(a), .035*math.sin(a)), 'black', axis='x', seg=10) for a in np.arange(5)*TAU/5]
            for q in sides():
                beam((q*.03, 0, 0), (q*.024, .03, .11), .008, .022, st, (0, 1, 0))
            box(.062, .035, .012, (0, .03, .105), st); bolt(.009, (s*.034, 0, 0), 'x' if s > 0 else '-x', 'steel')
        x = s*.245
        rod((x, -.34, .2), (x, -.32, .5), .014, st); [torus(.016, .005, (x, -.335, z), st, seg=16, seg2=6) for z in (.21, .3)]
        tube([(x, .225, .14), (x, .225, .55), (x, .225, .9), (x, .245, .945), (x, .3, .955), (x, .4, .955)], .0125, st, 12, 5); lathe([(.017, 0), (.019, .01), (.0175, .02), (.019, .03), (.0175, .04), (.019, .05), (.0175, .06), (.019, .07), (.0175, .08), (.019, .09), (.018, .1), (0, .102)], (x, .33, .955), 'rubber', 16, FACE['y'])
        rod((x, -.33, .455), (x, .225, .455), .0125, st); rod((x, -.33, .25), (x, .225, .25), .0125, st)
        tube([(x, .225, .69), (x, -.1, .69), (x, -.2, .68), (x, -.24, .62), (x, -.24, .455)], .011, st, 12, 5)
        p = rbox(.055, .3, .034, (x, .04, .702), cl, r=.014, n=4, nd=(1, 10, 1), puff=.004); rough(p, .004, 24); stitch([(x-.02, -.1, .737), (x-.02, .18, .737)], 14, r=.0012); stitch([(x+.02, -.1, .737), (x+.02, .18, .737)], 14, r=.0012)
        tube([(x, -.33, .455), (x, -.42, .42), (x, -.47, .2), (x, -.49, .14)], .0115, st, 12, 5)
        with node('foot_l' if s > 0 else 'foot_r', s*.235, -.49, .14, (12, 0, 0)):
            cyl(.014, .19, (-s*.09, 0, 0), st, axis='x'); p = rbox(.17, .15, .012, (-s*.09, -.075, -.004), st, r=.005); [box(.14, .008, .004, (-s*.09, -.12+i*.022, .008), 'rubber', b=0) for i in range(5)]
            tube([(-s*.02, .03, 0), (-s*.02, .05, .05), (-s*.09, .06, .06), (-s*.16, .05, .05), (-s*.16, .03, 0)], .008, cl, 8, 4, flat=2.2)
        rod((-.245, s*.05+.05, .25), (0, .05, .34), .008, st); rod((s*.245, .2, .25), (-s*.24, .2, .45), .009, st)
        # brake
        with at(s*.262, -.17, .47):
            box(.012, .07, .022, (0, 0, -.012), 'steel'); rod((0, .02, 0), (s*.015, -.05, .09), .005, 'steel'); ball(.011, (s*.015, -.05, .095), 'black', seg=12, rows=8); rod((0, .02, 0), (s*.03, .06, -.02), .006, 'steel')
        [bolt(.007, (s*.259, y, z), 'x' if s > 0 else '-x', 'steel') for y, z in ((.225, .455), (.225, .25), (.225, .69), (-.24, .455), (.225, .8))]
    wr = lambda u, v: .004*math.sin(u*19+3*v)*math.sin(v*17)
    sheet(lambda u, v: ((u-.5)*.49, -.33+.53*v, .474-.05*math.sin(u*math.pi)**.8+wr(u, v)), 26, 22, cl, .008); sheet(lambda u, v: ((u-.5)*.49, .235+.045*math.sin(u*math.pi)**.8+wr(u, v), .5+.4*v), 26, 18, cl, .008)
    for z in (.515, .885):
        stitch([((u-.5)*.46, .225+.045*math.sin(u*math.pi)**.8-.0, z) for u in np.linspace(0, 1, 12)], 36, r=.0014)
    for y in (-.315, .185):
        stitch([((u-.5)*.46, y, .481-.05*math.sin(u*math.pi)**.8) for u in np.linspace(0, 1, 12)], 36, r=.0014)
    [rivet(.007, (s*.232, y, .482), 'z', 'brass') for s in sides() for y in np.linspace(-.28, .16, 6)]; [rivet(.007, (s*.235, .222, z), '-y', 'brass') for s in sides() for z in np.linspace(.53, .87, 5)]
    # torn patch and restraint straps
    for s in sides():
        tube([(s*.24, .05, .7), (s*.3, .05, .68), (s*.31, .06, .56), (s*.28, .07, .47)], .003, 'leather#6a4a30', 6, 5, flat=6); box(.004, .034, .026, (s*.312, .058, .57), 'steel', b=.001)


@asset('fantasy', 'ouija-spirit-board', HR, 'seance table occult')
def _():
    w = 'mahogany'
    lathe([(0, 0), (.4, 0), (.412, .006), (.418, .016), (.408, .026), (.414, .034), (.405, .04), (0, .04)], (0, 0, .492), w, 72)
    [tube([(.35*math.cos(t), .35*math.sin(t), .4935) for t in np.linspace(0, TAU, 5)], .001, w, 4, 0) for _ in ()]
    lathe([(.36, 0), (.365, .012), (.36, .03), (.34, .036), (.3, .036), (.3, 0)], (0, 0, .458), w, 60)
    lathe([(0, .13), (.03, .13), (.055, .145), (.045, .165), (.03, .18), (.03, .2), (.052, .25), (.06, .29), (.045, .34), (.028, .37), (.04, .385), (.04, .4), (.1, .44), (.13, .47), (0, .47)], m=w, seg=36, sm=3)
    for i in ring(3, 0, 90):
        P = [(.03, 0, .19), (.1, 0, .175), (.18, 0, .1), (.25, 0, .035), (.31, 0, .02)]
        tube(P, [.03, .034, .03, .024, .03], w, 12, 5, flat=.8); ball(.034, (.315, 0, .026), w, s=(1.1, 1, .75), seg=16, rows=10)
        for a in (-26, 0, 26):
            q = math.radians(a); tube([(.315, 0, .035), (.315+.035*math.cos(q), .035*math.sin(q), .028), (.315+.05*math.cos(q), .05*math.sin(q), .006)], [.012, .012, .006], w, 8, 4)
        acanthus(.12, .05, (.05, 0, .213), (0, 25, 0), w, .3, 4)
    with at(0, -.03, .532, (0, 0, 6)):
        extr(rrect(.5, .34, .03, 6), .014, m='wood#c0925a', plane='xy', b=.004); k = 'black'
        for q, r in ((.012, .0011), (.018, .0006)):
            P = [(x, y, .0142) for x, y in rrect(.5-2*q, .34-2*q, .024, 6)]
            tube(P, r, k, 5, 0, True, flat=.6)
        with at(0, 0, .0142):
            for r, s in enumerate(('ABCDEFGHIJKLM', 'NOPQRSTUVWXYZ')):
                for i, ch in enumerate(s):
                    a = math.radians(150-i*10)
                    R = .285-.058*r
                    with at(R*math.cos(a)*.78, R*math.sin(a)*.62-.075, 0, (-90, 0, math.degrees(a)*.7+27-90)):
                        sign(ch, .021, m=k, t=.0012, bold=4, b=0)
            for x, s in ((-.18, 'YES'), (.18, 'NO')):
                with at(x, .118, 0, (-90, 0, 0)):
                    sign(s, .02, m=k, t=.0012, bold=6, b=0)
            with at(0, -.098, 0, (-90, 0, 0)):
                sign('1234567890', .017, m=k, t=.0012, bold=4, b=0)
            with at(0, -.142, 0, (-90, 0, 0)):
                sign('GOODBYE', .018, m=k, t=.0012, bold=6, b=0)
            # sun, moon and corner stars
            extr(circ(.012, 24), .0012, (-.222, .143, 0), k, 'xy', b=0); [rod((-.222+.015*math.cos(a), .143+.015*math.sin(a), .0005), (-.222+.021*math.cos(a), .143+.021*math.sin(a), .0005), .0011, k, .0003, 4) for a in np.arange(12)*TAU/12]
            extr(np.vstack([arc(.015, 60, 300, 18), arc(.0125, 285, 75, 14, .0065, 0)]), .0012, (.222, .143, 0), k, 'xy', b=0)
            [extr(star(5, .01, .004), .0012, (s*.22, -.142, 0), k, 'xy', b=0) for s in sides()]
        for t in (0,):
            tube([(-.249, -.1, .008), (-.249, .1, .008)], .001, 'black', 4, 0)
    with node('planchette', .05, -.05, .5585, (0, 0, 40)):
        H = spline([(0, .085), (-.03, .035), (-.052, -.01), (-.043, -.045), (-.018, -.05), (0, -.042), (.018, -.05), (.043, -.045), (.052, -.01), (.03, .035)], 5, True)
        extr(H, .009, m='wood#3b2217', plane='xy', b=.003, holes=[circ(.017, 28)]); lathe([(.0165, 0), (.0205, 0), (.0205, .003), (.0165, .003), (.0165, 0)], (0, 0, .008), 'brass', 30); ball(.0165, (0, 0, .002), 'glass', s=(1, 1, .45), lo=0, seg=22)
        extr(star(5, .007, .003), .001, (0, -.032, .0088), 'gold', 'xy', b=0); extr(star(5, .006, .0025), .001, (0, .045, .0088), 'gold', 'xy', b=0)
        for x, y in ((0, .06), (-.034, -.03), (.034, -.03)):
            rod((x, y, 0), (x, y, -.006), .0035, 'brass'); ball(.006, (x, y, -.0045), 'brass', seg=12, rows=8)
    for i, (x, y, h) in enumerate(((-.3, .17, .12), (.31, .13, .08), (-.3, -.2, .055), (.31, -.17, .1), (-.24, .22, .06))):
        lathe([(0, 0), (.036, 0), (.04, .004), (.04, .008), (.022, .007), (.02, .012), (0, .012)], (x, y, .532), 'brass', 24); candle(h, .0165, (x, y, .54))


# ---- sci-fi base
SB = 'space-exploration colony-sim base-building-rts factory-automation'
WP, OR = 'paint#dfe3e6', 'paint#e0802a'


@asset('scifi', 'habitat-dome-module', SB, 'colony mars building house')
def _():
    lathe([(0, 0), (3.1, 0), (3.1, .35), (2.95, .45), (0, .45)], m='gunmetal', seg=40)
    lathe([(2.9, .4)]+[(2.9*math.cos(t), .55+2.5*math.sin(t)) for t in np.linspace(0, 1.35, 12)]+[(0, 3.06)], m=WP, seg=40)
    for i in ring(8, 0, 22.5):
        tube([(2.93*math.cos(t), 0, .55+2.53*math.sin(t)) for t in np.linspace(0, 1.35, 10)], .06, 'gunmetal', 7, 0)
    for k in range(8):
        if k == 6:
            continue
        with at(rot=(0, 0, k*45)):
            sheet(lambda u, v: (2.93*math.cos(.42+.28*v)*math.cos((u-.5)*.42), 2.93*math.cos(.42+.28*v)*math.sin((u-.5)*.42), .55+2.53*math.sin(.42+.28*v)), 6, 3, 'glow#ffe2a8*.7', .04)
    box(1.5, 1.6, 1.9, (0, -2.9, .1), WP, b=.12); box(1.1, .08, 1.5, (0, -3.72, .2), 'gunmetal', b=.04)
    for s in sides():
        with node('door_l' if s > 0 else 'door_r', s*.25, -3.77, .25):
            box(.48, .05, 1.4, m=OR, b=.02); box(.2, .02, .3, (0, -.03, .9), 'gloss#1a2a34')
    box(.7, .06, .08, (0, -3.73, 1.82), 'glow#7fe0ff*1.4'); cyl(.35, .3, (0, 0, 3.0), 'gunmetal'); ball(.1, (0, 0, 3.4), 'glow#ff4030*1.6'); box(1.4, .9, .1, (0, -4.1, 0), 'gunmetal')


@asset('scifi', 'solar-panel-array', SB+' city-builder', 'power energy colony')
def _():
    lathe([(0, 0), (.4, 0), (.35, .1), (.12, .2), (.1, 1.4), (0, 1.4)], m='gunmetal', seg=22)
    with node('panel', 0, 0, 1.45, (38, 0, 0)):
        cyl(.08, 3.4, m='steel', axis='x')
        for s in sides():
            for k in range(2):
                with at(s*(.55+k*1.0), 0, .1):
                    box(.94, 1.9, .05, m='chrome', b=.008); [box(.27, .28, .012, ((i-1)*.295, (j-2.5)*.305, .047), 'gloss#1a3a8a', b=.002) for i in range(3) for j in range(6)]
            beam((s*.3, 0, .06), (s*1.95, 0, .06), .1, .06, 'steel')
    box(.4, .3, .5, (.6, .3, 0), WP, b=.03); box(.2, .02, .12, (.6, .14, .3), 'glow#5aff8a*1.2'); tube([(.4, .3, .1), (.25, .25, .04), (.1, .1, .12)], .025, 'rubber')


@asset('scifi', 'hydroponics-farm-rack', SB+' farming-sim', 'plants greenhouse colony food')
def _():
    for x in sides():
        for y in sides():
            box(.06, .06, 2.1, (x*.95, y*.28, 0), WP)
    for k in range(3):
        z = .3+k*.62
        box(1.86, .56, .16, (0, 0, z), WP, b=.02); box(1.76, .46, .02, (0, 0, z+.15), 'soil'); box(1.7, .1, .03, (0, 0, z+.57), 'glow#d86aff*1.6')
        for i in range(6):
            for j in sides():
                x, y = -.72+i*.29, j*.11
                if k == 0:
                    [leaf(.15, .09, (x, y, z+.16), 'leaf#7ac04a', (0, -45, a*60+i*20), t=0) for a in range(6)]
                elif k == 1:
                    rod((x, y, z+.15), (x, y, z+.36), .006, 'leaf'); [leaf(.09, .05, (x, y, z+.22+.03*a), 'leaf#4a8f3a', (0, -15, a*140), t=0) for a in range(4)]; [ball(.022, (x+.035*math.cos(a*2.1), y+.035*math.sin(a*2.1), z+.24+.03*a), 'gloss#e0302a', seg=9, rows=6) for a in range(3)]
                else:
                    tuft(9, .28, .02, .05, at_=(x, y, z+.16), tint=('#5aa04a', '#c0e08a'))
    box(1.96, .62, .08, (0, 0, 2.1), WP, b=.02); tube([(1.02, 0, .1), (1.06, 0, .7), (1.06, 0, 1.7), (1.0, 0, 2.05)], .03, 'gloss#3fa0d8', 9); cyl(.16, .5, (1.18, .1, 0), 'gloss#3fa0d8', b=.03); box(1.9, .6, .12, m='gunmetal', b=.02)


@asset('scifi', 'oxygen-generator-unit', SB, 'life support machine colony')
def _():
    box(2.4, 1.4, .2, m='gunmetal', b=.03); box(1.0, 1.1, 1.5, (-.6, 0, .2), WP, b=.08); box(.6, .04, .4, (-.6, -.56, 1.1), 'gloss#12202a', b=.01)
    for i in range(5):
        box(.05, .02, .08+.05*((i*3) % 5), (-.8+i*.1, -.585, 1.16), 'glow#5affc8*1.5', b=0)
    for k in range(2):
        with at(.35+k*.55, .1, .2):
            cyl(.24, 1.5, m='gloss#3f8fd0', b=.1, seg=26); [torus(.245, .02, (0, 0, z), 'gunmetal', seg=28, seg2=6) for z in (.3, 1.15)]; cyl(.06, .12, (0, 0, 1.5), 'steel'); text('O2', .2, (0, -.245, .62), 'white')
    tube([(.35, .1, 1.8), (.35, .1, 2.0), (-.2, .1, 2.0), (-.6, .1, 1.98), (-.6, .1, 1.68)], .05, 'steel', 10); tube([(.9, .1, 1.8), (.9, .1, 1.92), (.5, .1, 2.0), (.35, .1, 2.0)], .05, 'steel', 10)
    with node('fan', -.6, -.57, .62):
        torus(.26, .03, m='gunmetal', axis='y', seg=30, seg2=7); cyl(.24, .01, (0, .02, 0), 'black', axis='y')
        for i in ring(5, .13, 0, 'y'):
            box(.2, .02, .09, m='steel', rot=(28, 0, 0), c=True, b=.005)
        cyl(.05, .05, m=OR, axis='y')
    torus(.09, .015, (.35, -.2, .42), 'gloss#d8302a', axis='y'); rod((.35, -.2, .42), (.35, 0, .42), .02, 'steel')


@asset('scifi', 'comms-tower-dish', SB, 'antenna radar satellite colony')
def _():
    T = lambda z: .9-.55*z/5
    for x in sides():
        for y in sides():
            rod((x*.9, y*.9, 0), (x*.35, y*.35, 5), .05, 'steel'); cyl(.18, .12, (x*.9, y*.9, 0), 'concrete')
    for i in range(5):
        a, b = T(i), T(i+1)
        for k in range(4):
            with at(rot=(0, 0, k*90)):
                rod((-a, -a, i), (b, -b, i+1), .022, 'steel', seg=6); rod((a, -a, i), (-b, -b, i+1), .022, 'steel', seg=6); rod((-b, -b, i+1), (b, -b, i+1), .025, 'steel', seg=6)
    box(1.0, 1.0, .1, (0, 0, 5), 'gunmetal')
    with node('dish', 0, 0, 5.45, (-25, 0, 0)):
        lathe([(0, .0), (.5, .08), (1.0, .32), (1.2, .5), (1.18, .52), (.98, .36), (.5, .13), (0, .06)], (0, -.25, 0), WP, 36, (90, 0, 0)); [rod((.85*math.cos(a), -.5, .85*math.sin(a)), (0, -1.15, 0), .02, 'steel', seg=6) for a in (.5, 2.6, 4.7)]; cyl(.07, .16, (0, -1.15, 0), OR, axis='y'); box(.3, .4, .3, (0, .0, -.15), 'gunmetal', b=.03)
    rod((.3, .3, 5), (.3, .3, 7.4), .03, 'white', .012); ball(.06, (.3, .3, 7.42), 'glow#ff4030*1.8'); box(.5, .15, .7, (-.7, 0, 3.4), WP, (0, -8, 90)) ; box(.8, .5, 1.0, (0, .0, 0), WP, b=.04); box(.3, .02, .2, (0, -.26, .6), 'glow#7fe0ff*1.2')


@asset('scifi', 'cargo-container-space', SB+' '+SCI, 'crate storage shipping')
def _():
    c = OR
    box(2.4, 1.6, 1.5, (0, 0, .12), c, b=.14)
    for x in sides():
        for y in sides():
            box(.3, .3, 1.74, (x*1.1, y*.7, 0), 'gunmetal', b=.06)
        [box(.14, .04, 1.3, (x*.35, y*.81, .22), 'gunmetal', b=.012) for y in sides()]
        box(.04, .6, .6, (x*1.2, 0, .55), 'gunmetal', b=.012); box(.05, .35, .1, (x*1.22, 0, .85), 'steel')
    box(.5, .03, .3, (0, -.81, .75), 'gloss#12202a'); box(.34, .034, .05, (0, -.815, .95), 'glow#5aff8a*1.4', b=0); text('C7', .22, (0, -.812, .32), 'white'); box(1.9, 1.1, .08, (0, 0, 1.6), 'gunmetal', b=.03); [box(.6, .8, .04, (s*.45, 0, 1.67), c, b=.012) for s in sides()]


@asset('scifi', 'landing-pad-round', SB+' '+SCI, 'spaceport helipad platform')
def _():
    extr(circ(4, 8, start=math.radians(22.5)), .3, m='gunmetal', plane='xy', b=.06); extr(circ(3.7, 8, start=math.radians(22.5)), .06, (0, 0, .29), 'concrete#8a9096', 'xy', b=.02); torus(2.6, .03, (0, 0, .345), 'paint#f0c020', seg=60, seg2=6)
    extr(circ(2.2, 40), .02, (0, 0, .345), 'paint#d8dcde', 'xy', b=0, holes=[circ(1.95, 40)])
    for s in sides():
        box(.28, 1.8, .015, (s*.55, 0, .35), 'paint#d8dcde', b=0)
    box(.83, .28, .015, (0, 0, .35), 'paint#d8dcde', b=0)
    for i in ring(8, 3.45, 22.5):
        cyl(.14, .1, (0, 0, .33), 'black'); lathe([(0, .1), (.08, .06), (.1, 0)], (0, 0, .43), 'glow#5fd8ff*1.6', 14)
    for i in ring(4, 3.9, 0):
        box(.7, .5, .5, (0, 0, -.1), OR, b=.05)
    box(1.4, 1.6, .06, (0, -4.3, .1), 'gunmetal', (14, 0, 0)); box(.7, .5, 1.1, (3.1, 2.6, .3), WP, (0, 0, 45), b=.05); box(.4, .02, .3, (2.92, 2.42, 1.0), 'glow#7fe0ff*1.3', (0, 0, -45))


@asset('scifi', 'mining-drill-rig', SB, 'extractor resource colony machine')
def _():
    for i in ring(4, 1.3, 45):
        box(.5, .5, .15, m='gunmetal', b=.03); beam((0, 0, .1), (-.75, 0, 2.3), .16, .16, OR)
    box(1.5, 1.5, .4, (0, 0, 2.1), WP, b=.06); box(1.1, 1.1, .7, (0, 0, 2.5), 'gunmetal', b=.06); cyl(.3, 1.2, (0, 0, 3.2), 'steel'); torus(.32, .04, (0, 0, 4.3), OR, seg=26, seg2=7)
    with node('drill', 0, 0, 1.2):
        cyl(.18, 1.0, m='steel'); lathe([(0, 0), (.42, 0), (.45, -.1), (.05, -1.0), (0, -1.05)], m='darksteel', seg=24)
        q = [(np.interp(t, [0, 1], [.47, .07])*math.cos(t*22), np.interp(t, [0, 1], [.47, .07])*math.sin(t*22), -.08-.9*t) for t in np.linspace(0, 1, 70)]
        tube(q, .035, 'steel', 6, 0); torus(.3, .06, (0, 0, .3), 'gunmetal', seg=24, seg2=8)
    for s in sides():
        rod((s*.55, 0, 2.2), (s*.28, 0, 1.5), .06, 'chrome'); box(.05, .6, .3, (s*.76, 0, 2.15), 'glow#ffb02a*1.2', b=.01)
    for i in range(12):
        a, r = i*2.4, rand(.45, .95)
        rock(rand(.2, .45), rand(.2, .4), rand(.15, .3), (r*math.cos(a), r*math.sin(a), .05), 'stone#8a5a42', sub=1)
    tube([(.5, .5, 2.9), (1.1, 1.1, 2.6), (1.6, 1.6, 1.2), (2.0, 2.0, .1)], .09, 'rubber', 10)


@asset('scifi', 'force-field-gate', SB+' '+SCI, 'energy barrier door shield')
def _():
    for s in sides():
        extr([(-.45, 0), (.45, 0), (.3, .5), (.22, 2.8), (-.12, 3.1), (-.3, 2.9)][::1], .7, (s*1.6, 0, 0), 'gunmetal', b=.05, rot=(0, 0, 0 if s > 0 else 180)); box(.12, .3, 2.2, (s*1.32, 0, .5), 'glow#4fb8ff*1.6', b=.03); box(.2, .74, .3, (s*1.68, 0, 1.2), OR, b=.03)
        for z in (.4, 2.7):
            torus(.13, .03, (s*1.3, 0, z), 'chrome', axis='x', seg=22, seg2=7)
    box(2.6, .3, .08, m='gunmetal')
    sheet(lambda u, v: ((u-.5)*2.55, .02*math.sin(u*20), .1+2.7*v), 26, 1, 'gem#7fd0ff', .012)
    for j in range(7):
        for i in range(8):
            x, z = -1.1+i*.31+(j % 2)*.155, .35+j*.36
            if abs(x) < 1.18:
                extr(circ(.15, 6), .02, (x, 0, z), 'glow#9fe4ff*.9', b=0, holes=[circ(.13, 6)], rot=(0, 30, 0))


@asset('scifi', 'power-generator-fusion', SB, 'reactor energy colony')
def _():
    extr(circ(1.6, 6), .25, m='gunmetal', plane='xy', b=.05); cyl(1.0, .3, (0, 0, .24), WP, b=.05, seg=36)
    torus(.95, .26, (0, 0, 1.1), WP, seg=44, seg2=16)
    for i in ring(8, .95):
        torus(.29, .05, (0, 0, 1.1), OR, axis='y', seg=22, seg2=8)
    ball(.42, (0, 0, 1.1), 'glow#9fe0ff*1.9', seg=26, rows=16)
    for i in ring(3, 0, 30, 'z'):
        torus(.54, .025, (0, 0, 1.1), 'chrome', rot=(60, 0, 0), seg=36, seg2=7)
    lathe([(.5, 0), (.4, .25), (.2, .4), (0, .42)], (0, 0, .5), 'gunmetal', 28); lathe([(0, 0), (.2, .02), (.4, .15), (.5, .4), (.5, .5), (0, .5)], (0, 0, 1.55), 'gunmetal', 28); cyl(.52, .2, (0, 0, 2.0), WP, b=.04, seg=30)
    for i in ring(3, 1.3, 90):
        beam((0, 0, .2), (-.1, 0, .95), .2, .2, 'gunmetal'); box(.3, .4, .45, (.1, 0, .2), WP, b=.04); box(.02, .2, .1, (.26, 0, .45), 'glow#5aff8a*1.4', b=0)
    for i in ring(3, .5, 30):
        tube([(0, 0, 2.1), (.45, 0, 2.2), (.85, 0, 1.8), (.95, 0, .3)], .06, 'rubber', 9)


# ---- office
OF = 'job-simulator life-sim tycoon escape-room-and-hidden-object'


@asset('home', 'office-chair-swivel', OF, 'desk seat furniture')
def _():
    for i in ring(5, 0, 90):
        beam((.03, 0, .12), (.31, 0, .075), .05, .035, 'black'); torus(.022, .013, (.31, 0, .034), 'black', axis='y', seg=16, seg2=7); rod((.31, 0, .035), (.31, 0, .08), .01, 'steel')
    cyl(.028, .28, (0, 0, .1), 'chrome'); cyl(.045, .16, (0, 0, .12), 'black')
    with node('seat', 0, 0, .42):
        box(.3, .25, .04, m='black'); box(.5, .48, .09, (0, 0, .04), 'cloth#2f3a48', b=.04); tube([(0, .2, .03), (0, .3, .08), (0, .3, .35)], .025, 'black', 9, flat=1.6)
        sheet(lambda u, v: ((u-.5)*(.46-.08*v), .25+.045*math.sin(v*3)-.05*(2*u-1)**2*1.0+.06*v, .2+.6*v), 14, 12, 'cloth#2f3a48', .05)
        for s in sides():
            tube([(s*.2, 0, .03), (s*.3, 0, .05), (s*.31, .02, .24)], .016, 'black', 8); box(.07, .27, .03, (s*.31, -.02, .24), 'rubber', b=.013)


@asset('home', 'filing-cabinet-steel', OF, 'drawer storage documents')
def _():
    m = 'paint#7a8680'
    box(.46, .6, 1.3, m=m, b=.008)
    for i in range(4):
        with node(f'drawer_{i+1}', 0, -.3-(.3 if i == 2 else 0), .03+i*.315):
            box(.42, .02, .295, m=m, b=.006); box(.12, .025, .02, (0, -.02, .19), 'chrome', b=.006); box(.08, .006, .035, (0, -.012, .235), 'white', b=.001); cyl(.009, .008, (.17, -.012, .25), 'chrome', axis='y')
            if i == 2:
                for s in sides():
                    box(.008, .3, .2, (s*.195, .155, .02), m)
                box(.38, .3, .01, (0, .155, .02), m)
                for k in range(9):
                    box(.36, .004, .22+.01*(k % 3), (0, .03+k*.03, .03), 'paper'+pick('#d8b870', '#c8a860', '#e0c888')); box(.07, .005, .02, (-.12+.06*(k % 5), .03+k*.03, .255), 'paper#f4f0e4')


@asset('home', 'photocopier-machine', OF, 'printer office copy')
def _():
    w, d = 'plastic#e4e4e0', 'plastic#4a5058'
    box(.62, .62, .85, m=w, b=.02)
    for i in range(3):
        box(.54, .02, .17, (0, -.31, .07+i*.2), 'plastic#d4d4d0', b=.008); box(.16, .02, .025, (0, -.325, .19+i*.2), d)
    box(.5, .02, .12, (0, -.302, .69), 'black'); box(.36, .26, .01, (0, -.36, .7), 'paper'); box(.66, .64, .12, (0, 0, .85), d, b=.02); box(.5, .4, .008, (-.02, .05, .966), 'gloss#1c2a30')
    with node('lid', 0, .3, .98, (-34, 0, 0)):
        box(.6, .56, .06, (0, -.28, 0), w, b=.02); box(.5, .46, .006, (0, -.28, -.005), 'white')
    with at(.12, -.33, .93, (-28, 0, 0)):
        box(.36, .14, .03, m=d, b=.008); box(.13, .09, .006, (-.08, 0, .028), 'glow#8fc8f0*.9', b=.001); [box(.018, .018, .006, (.04+i*.028, -.03+j*.028, .028), w, b=.002) for i in range(4) for j in range(3)]; cyl(.014, .008, (.155, .04, .028), 'glow#4ae06a')


@asset('home', 'water-cooler-office', OF, 'dispenser bottle')
def _():
    w = 'plastic#e8eaea'
    box(.32, .32, 1.0, m=w, b=.025); box(.24, .02, .22, (0, -.155, .62), 'plastic#5a626a', b=.01); box(.2, .09, .02, (0, -.19, .62), 'chrome')
    for s, c in zip(sides(), ('#d8402a', '#3f8fd0')):
        rod((s*.05, -.16, .8), (s*.05, -.2, .8), .014, w); box(.028, .05, .015, (s*.05, -.205, .81), 'gloss'+c, b=.005)
    lathe([(0, 0), (.05, 0), (.05, .05), (.13, .1), (.135, .15), (.128, .2), (.135, .25), (.135, .38), (.12, .41), (0, .41)], (0, 0, .99), 'gem#a8d8f0', 32); torus(.07, .015, (0, 0, 1.0), w)
    for i in range(6):
        ball(rand(.008, .016), (rand(-.08, .08), rand(-.08, .08), rand(1.2, 1.38)), 'white', seg=8, rows=6)
    cyl(.036, .3, (.2, -.05, .55), 'white', r2=.04); box(.05, .1, .04, (.17, -.05, .6), w)


@asset('home', 'whiteboard-wheeled', OF, 'presentation meeting classroom')
def _():
    for s in sides():
        rod((s*.95, 0, .1), (s*.95, 0, 1.95), .02, 'chrome'); beam((s*.95, -.28, .09), (s*.95, .28, .09), .04, .04, 'chrome'); [torus(.03, .014, (s*.95, y*.26, .042), 'black', axis='x', seg=16, seg2=7) for y in sides()]
    box(1.8, .03, 1.1, (0, 0, .8), 'gloss#f8f8f8'); [beam((-.92, 0, z), (.92, 0, z), .035, .045, 'chrome') for z in (.79, 1.91)]; box(.8, .08, .015, (0, -.05, .77), 'chrome')
    Y = -.018
    tube([(-.75, Y, 1.0), (-.75, Y, 1.75)], .006, 'gloss#22262c', 6, 0); tube([(-.76, Y, 1.0), (-.05, Y, 1.0)], .006, 'gloss#22262c', 6, 0); tube([(-.74, Y, 1.05), (-.55, Y, 1.2), (-.4, Y, 1.15), (-.25, Y, 1.45), (-.1, Y, 1.65)], .008, 'gloss#d0302a', 6, 3)
    for i, h in enumerate((.15, .28, .22, .4)):
        box(.09, .006, h, (.15+i*.13, Y, 1.0), 'gloss'+('#3f8fd0', '#4ab05a', '#f0b030', '#d0402a')[i], b=.001)
    text('PLAN', .1, (.35, Y, 1.62), 'gloss#22262c', t=.005)
    for i, c in enumerate(('#d0302a', '#2a5ac0', '#2a8a4a')):
        cyl(.009, .12, (-.25+i*.15, -.06, .795), 'gloss'+c, axis='x')
    box(.12, .05, .03, (.25, -.055, .785), 'cloth#3a3f48')


@asset('home', 'cubicle-desk-workstation', OF, 'computer partition office')
def _():
    p, f = 'cloth#7a8a98', 'chrome'
    box(1.8, .06, 1.3, (0, .75, 0), p, b=.01); box(.06, 1.5, 1.3, (-.93, 0, 0), p, b=.01); box(1.88, .08, .04, (0, .75, 1.3), f); box(.08, 1.54, .04, (-.93, 0, 1.3), f)
    box(1.76, .65, .035, (0, .4, .72), 'wood#c8a878', b=.008); box(.55, .8, .035, (-.62, -.32, .72), 'wood#c8a878', b=.008); box(.4, .5, .68, (.65, .42, 0), 'paint#9aa0a4', b=.008); [box(.36, .012, .19, (.65, .165, .05+i*.21), 'paint#aab0b4') for i in range(3)]; [box(.12, .014, .015, (.65, .155, .17+i*.21), 'chrome') for i in range(3)]; cyl(.025, .72, (-.6, -.65, 0), f)
    box(.6, .03, .36, (-.05, .55, .9), 'black', b=.008); box(.56, .006, .32, (-.05, .533, .92), 'glow#a8d0f0*.7', b=0); rod((-.05, .57, .76), (-.05, .57, .95), .02, 'black'); box(.22, .16, .012, (-.05, .57, .755), 'black'); box(.42, .14, .02, (-.05, .25, .755), 'plastic#d4d4d0', b=.005); [box(.026, .024, .008, (-.23+i*.03, .21+j*.03, .772), 'white', b=.002) for i in range(13) for j in range(4)]; ball(.03, (.25, .25, .76), 'plastic#d4d4d0', s=(.8, 1.2, .5))
    for i in range(7):
        box(.1, .003, .09, (-.7+rand(0, 1.3), .717, .95+rand(0, .22)), 'paper'+pick('#f4e060', '#f0a0b8', '#a0e0a8', '#ffffff'), (0, rand(-8, 8), 0), b=0)
    for i in range(4):
        box(.21, .29, .012, (-.66, -.3, .757+i*.0125), 'paper', (0, 0, rand(-10, 10)), b=0)
    cup(.035, .09, .004, (.4, .5, .755), 'ceramic#3f7fc0')


@asset('home', 'briefcase-leather-open', OF+' stealth-action', 'money documents spy')
def _():
    l = 'plastic#4a2c1c'
    box(.46, .33, .008, (0, 0, 0), l); [box(.46, .012, .08, (0, s*.16, 0), l, b=.004) for s in sides()]; [box(.012, .33, .08, (s*.224, 0, 0), l, b=.004) for s in sides()]
    box(.43, .3, .004, (0, 0, .008), 'cloth#b89a68')
    with node('lid', 0, .165, .082, (-108, 0, 0)):
        box(.46, .33, .008, (0, -.165, .05), l); [box(.46, .012, .055, (0, -.165+s*.159, 0), l, b=.004) for s in sides()]; [box(.012, .33, .055, (s*.224, -.165, 0), l, b=.004) for s in sides()]; box(.43, .3, .004, (0, -.165, .046), 'cloth#b89a68'); box(.38, .12, .006, (0, -.23, .04), 'cloth#a08050')
    for i in range(4):
        for j in range(2):
            for k in range(3):
                box(.092, .13, .014, (-.155+i*.103, -.07+j*.14, .013+k*.0145), 'paper#7ab07a', (0, 0, rand(-2, 2)), b=.001)
            box(.024, .134, .0445, (-.155+i*.103, -.07+j*.14, .0125), 'paper#f4ecd0', b=.001)
    tube([(-.06, -.166, .05), (-.055, -.205, .05), (.055, -.205, .05), (.06, -.166, .05)], .009, l, 9, 3); [box(.035, .012, .03, (s*.15, -.168, .05), 'gold', b=.003) for s in sides()]


@asset('home', 'desk-stationery-set', OF, 'pencils stapler scissors tape')
def _():
    box(.4, .28, .006, m='rubber#2f5a4a'); pipe(.04, .036, .1, (-.12, .06, .006), 'chrome', 26); cyl(.036, .003, (-.12, .06, .006), 'black')
    for i, c in enumerate(('#f0b820', '#d8402a', '#3f7fc0', '#4a9a4a', '#22262c')):
        a = i*1.25
        p, q = np.array([-.12+.018*math.cos(a), .06+.018*math.sin(a), .012]), np.array([-.12+.034*math.cos(a), .06+.034*math.sin(a), .19])
        rod(tuple(p), tuple(q), .0042, 'gloss'+c, seg=6); d = (q-p)/np.linalg.norm(q-p); rod(tuple(q), tuple(q+d*.014), .0042, 'pine', .0008, 6)
    with at(.08, .05, .006, (0, 0, 20)):
        box(.035, .15, .012, m='black', b=.004); box(.03, .15, .018, (0, 0, .022), 'gloss#d8402a', (-7, 0, 0), b=.007); box(.026, .02, .03, (0, .065, .006), 'black')
    with at(-.05, -.07, .012, (0, 0, 60)):
        for s in sides():
            extr([(-.006, 0), (.006, 0), (.001, .1), (-.004, .1)], .0025, (s*.002, 0, s*.0014), 'steel', 'xy', b=0, rot=(0, 0, s*9)); torus(.017, .005, (s*.018, -.03, 0), 'gloss#3f7fc0', seg=20, seg2=7); rod((s*.008, -.015, 0), (0, .005, 0), .005, 'gloss#3f7fc0')
    with at(.12, -.07, .034):
        cyl(.025, .02, m='gem#e8d8a0', axis='x', seg=26); cyl(.014, .022, m='plastic#d4d4d0', axis='x'); box(.035, .1, .025, (0, -.01, -.028), 'black', b=.006)
    for i in range(8):
        with at(.0+rand(-.03, .04), .09+rand(-.02, .02), .0075, (0, 0, rand(0, 360))):
            tube([(0, 0, 0), (.014, 0, 0), (.014, .005, 0), (-.002, .005, 0), (-.002, -.002, 0), (.011, -.002, 0)], .0006, 'chrome', 4, 0)
    box(.05, .05, .02, (.15, .09, .006), 'paper#f4e060', (0, 0, 12), b=.001)


@asset('home', 'safe-vault-combination', OF+' stealth-action', 'money bank heist')
def _():
    m = 'metal#3a4448'
    box(.7, .1, .9, (0, .25, .05), m); [box(.08, .5, .9, (s*.31, 0, .05), m, b=.01) for s in sides()]; [box(.7, .5, .08, (0, 0, z), m, b=.01) for z in (.05, .87)]; [cyl(.04, .05, (x*.28, y*.2, 0), 'black') for x in sides() for y in sides()]
    box(.55, .36, .015, (0, 0, .5), 'steel')
    with node('door', -.35, -.26, .06, (0, 0, -72)):
        box(.69, .09, .88, (.35, -.03, 0), m, b=.015); box(.5, .05, .7, (.35, .04, .09), 'steel', b=.01); box(.58, .012, .76, (.35, -.08, .06), 'metal#485458', b=.004); cyl(.07, .035, (.35, -.1, .56), 'chrome', axis='y', seg=36); cyl(.045, .05, (.35, -.115, .56), 'black', axis='y', seg=28)
        for a in (90, 210, 330):
            q = math.radians(a)
            rod((.35, -.12, .33), (.35+.11*math.cos(q), -.12, .33+.11*math.sin(q)), .01, 'chrome'); ball(.017, (.35+.11*math.cos(q), -.12, .33+.11*math.sin(q)), 'chrome')
        cyl(.025, .08, (.35, -.1, .33), 'chrome', axis='y'); [cyl(.02, .12, (.62, .04, z), 'chrome', axis='x') for z in (.2, .44, .68)]
    for i in range(4):
        for j in range(3):
            box(.14, .065, .035, (-.17+j*.15-(.0), .02, .515+i*.036), 'gold', b=.005, taper=.85) if i < 3-j % 2 else None
    for j in range(3):
        for k in range(4):
            box(.11, .05, .012, (-.16+j*.16, 0, .13+k*.0125), 'paper#7ab07a', (0, 0, rand(-4, 4)), b=.001)


@asset('home', 'plant-office-ficus', OF+' walking-sim', 'potted tree indoor')
def _():
    lathe([(0, 0), (.15, 0), (.2, .35), (.19, .36), (.18, .3), (0, .3)], m='gloss#f0f0ec', seg=30); cyl(.18, .02, (0, 0, .29), 'soil')
    T = branches(1.3, .025, 2, 9, m='bark#8a7a5a', at_=(0, 0, .3), spread=42, start=.45)
    foliage(T, .26, 12, .13, .06, 'leaf', tint=('#2f6a34', '#6aa84a'))


# ---- frozen and dry places
FZ, DS = WILD+' metroidvania', WILD+' rally-and-off-road'


@asset('nature', 'iceberg-floating', FZ, 'arctic ice ocean')
def _():
    hull([(3.2*math.cos(a)*k, 2.4*math.sin(a)*k, z) for a in np.arange(9)*TAU/9 for k, z in ((.8, -.8), (1.0, 0))]+[(-.8, .2, 3.0), (-1.1, -.3, 2.7), (.3, .4, 2.0), (1.3, -.2, 1.2), (2.2, .4, .7)], 'gem#b8e4f4')
    for x, y, z, w, d, h in ((-.9, 0, 2.55, 1.1, .9, .7), (.5, .1, 1.45, 1.6, 1.3, .6), (1.9, .2, .6, 1.4, 1.3, .4)):
        blob(1, (x, y, z), 'snow', (w*.55, d*.6, h*.5), n=.1, sub=3)
    rock(1.2, .9, .6, (2.8, -1.8, -.105), 'gem#c8ecf8', sub=1); rock(.8, .7, .5, (-2.9, -1.9, -.1), 'gem#c8ecf8', sub=1)
    extr(circ(4.4, 36, ry=3.4), .05, (0, 0, -.12), 'liquid#3f8fb8', 'xy', b=0)


@asset('nature', 'igloo-snow-block', FZ+' colony-sim', 'arctic shelter house ice')
def _():
    lathe([(0, 0), (2.3, 0), (2.0, .08), (0, .1)], m='snow', seg=30)
    R = 1.5
    for j in range(6):
        e = j*.245
        e2 = e+.225
        n = max(6, int(17*math.cos(e+.1)))
        for i in range(n):
            a = (i+(j % 2)*.5)*TAU/n
            if j < 3 and abs(((a+math.pi/2+math.pi) % TAU)-math.pi) < .4:
                continue
            da = TAU/n*.48
            hull([(r*math.cos(q)*math.cos(f), r*math.sin(q)*math.cos(f), .06+r*math.sin(f)*1.05) for r in (R-.2, R) for q in (a-da, a+da) for f in (e, e2)], 'snow')
    ball(.38, (0, 0, .06+1.48), 'snow', s=(1, 1, .3)); ball(1.33, (0, 0, .06), 'gem#8fc0dc', s=(1, 1, 1.05), seg=26, rows=10, lo=0)
    for j in range(3):
        y = -1.45-j*.32
        for i in range(7):
            a0, a1 = math.pi*i/7+.02, math.pi*(i+1)/7-.02
            hull([(r*math.cos(q), y+s*.15, .08+r*math.sin(q)*1.15) for r in (.5, .72) for q in (a0, a1) for s in sides()], 'snow')
    extr(np.vstack([[(-.48, .0), (.48, 0)], [(.48*math.cos(t), .55*math.sin(t)) for t in np.linspace(0.05, math.pi-.05, 10)]]), .05, (0, -1.4, .09), 'black')


@asset('nature', 'snowman-classic', FZ+' party-minigames', 'winter carrot scarf')
def _():
    for r, z in ((.42, .36), (.3, .92), (.21, 1.34)):
        blob(r, (0, 0, z), 'snow', n=.03, sub=3)
    rod((0, -.18, 1.35), (.02, -.42, 1.33), .03, 'gloss#f0801f', .004, 12); eyes(.075, -.195, 1.42, .022, 'black')
    for i in range(5):
        a = -.55+i*.275
        ball(.013, (.1*math.sin(a), -.205+.01*abs(a), 1.27-.03*math.cos(a)), 'black', seg=8, rows=6)
    for i in range(3):
        ball(.022, (0, -.31+.02*abs(i-1)-.0, .82+i*.11), 'black', seg=10, rows=7)
    torus(.19, .045, (0, 0, 1.16), 'cloth#c8302a', seg=28, seg2=9); sheet(lambda u, v: (.1+(u-.5)*.1, -.22-.1*v*(1-v)-.05, 1.14-.34*v), 2, 6, 'cloth#c8302a', .02)
    for s in sides():
        tube([(s*.24, 0, .98), (s*.5, -.05, 1.12), (s*.72, -.05, 1.3)], [.018, .014, .008], 'bark', 7); rod((s*.6, -.05, 1.2), (s*.74, -.05, 1.16), .008, 'bark', .004, 6)
    lathe([(0, 0), (.24, 0), (.24, .02), (.15, .03), (.155, .2), (0, .21)], (0, .02, 1.5), 'cloth#22252c', 28, (4, 0, 0)); lathe([(.153, .04), (.158, .04), (.157, .08), (.152, .08)], (0, .02, 1.5), 'cloth#c8302a', 28, (4, 0, 0)); lathe([(0, 0), (.6, 0), (.45, .07), (0, .09)], m='snow', seg=26)


@asset('nature', 'pine-tree-snowy', FZ, 'winter fir evergreen')
def _():
    rod((0, 0, 0), (0, 0, 4.2), .15, 'bark', .03)
    for j in range(7):
        t = j/6
        z, R = .75+3.2*t, 1.35*(1-t)+.22
        n = 13-j
        for i in range(n):
            a = i*TAU/n+j*.3
            d = np.array([math.cos(a), math.sin(a), 0])
            q = [d*.05+[0, 0, z+.35], d*R*.6+[0, 0, z+.18], d*R+[0, 0, z-.08]]
            sheet(lambda u, v: tuple(np.array(q[0])*(1-u)**2+2*np.array(q[1])*u*(1-u)+np.array(q[2])*u*u+np.array([-d[1], d[0], 0])*(v-.5)*(.18+.5*u*(1.15-u))*R*1.2+np.array([0, 0, -.12*abs(2*v-1)*R*.6])), 4, 2, 'leaf#2f5a3a', 0)
            p = np.array(q[0])*.2+np.array(q[1])*.55+np.array(q[2])*.25
            blob(.2*R+.05, tuple(p+[0, 0, .045]), 'snow', (1.1, .8, .32), rot=(0, 18, math.degrees(a)), n=.1, sub=1)
    ball(.12, (0, 0, 4.2), 'snow', s=(1, 1, 1.4)); lathe([(0, 0), (.9, 0), (.6, .1), (0, .16)], m='snow', seg=22)


@asset('nature', 'frozen-pond-reeds', FZ, 'winter ice lake')
def _():
    o = spline([(1.8*math.cos(a)*(1+.15*math.sin(a*3)), 1.4*math.sin(a)*(1+.12*math.cos(a*2+1)), 0) for a in np.arange(9)*TAU/9], 5, True)[:, :2]
    extr(o*1.28, .12, m='snow', plane='xy', b=.05); extr(o, .02, (0, 0, .105), 'gem#a8d8ec', 'xy', b=.004)
    for k in range(5):
        a = k*1.3
        p = np.array([.25, .1])
        q = [(*p, .127)]
        for i in range(5):
            p = p+np.array([math.cos(a), math.sin(a)])*.24
            a += rand(-.6, .6)
            q.append((*p, .127))
        tube(q, .008, 'white', 4, 0)
    for i in range(26):
        a = 2.2+rand(-.6, .6)
        x, y, h = 1.75*math.cos(a)+rand(-.25, .25), 1.45*math.sin(a)+rand(-.2, .2), rand(.5, 1.0)
        rod((x, y, .1), (x+rand(-.08, .08), y, h), .009, 'straw#a89058', .005, 5); lathe([(0, 0), (.02, .02), (.02, .13), (0, .15)], (x+.0, y, h-.05), 'fur#6a4a2a', 7) if i % 2 else None
    for i in range(13):
        a = i*TAU/13
        if i % 3:
            blob(.24, (2.05*math.cos(a), 1.62*math.sin(a), .12), pick('snow', 'stone#8a9098'), (1.2, 1, .6), n=.12, sub=2)


@asset('nature', 'cactus-barrel-cluster', DS, 'desert plant succulent')
def _():
    lathe([(0, 0), (.75, 0), (.6, .06), (0, .1)], m='sand', seg=24)
    for x, y, r in ((0, .05, .28), (.38, -.12, .19), (-.34, -.14, .16), (.1, -.38, .12)):
        with at(x, y, .05):
            n = 14
            lathe([(0, 0), (r*.75, .02), (r, r*.7), (r*.85, r*1.35), (r*.4, r*1.7), (0, r*1.65)], m='leaf#5a8a4a', seg=n*4, sm=2, flute=(n, .1))
            for i in range(n):
                a = i*TAU/n
                for t in range(5):
                    e = .15+t*.3
                    p = np.array([r*1.0*math.cos(a)*math.cos(e*.8), r*1.0*math.sin(a)*math.cos(e*.8), r*.75+r*.95*math.sin(e*.8)])
                    d = np.array([math.cos(a), math.sin(a), .5])
                    [rod(tuple(p), tuple(p+(d+[w*-math.sin(a), w*math.cos(a), 0])*.055), .003, 'bone#f0d8a0', .001, 4) for w in (-.7, .7)]
            for i in ring(7, r*.12):
                leaf(r*.28, r*.16, (0, 0, r*1.66), 'leaf#f0b030' if x else 'leaf#e8508a', (0, -55, 0), t=.002)


@asset('nature', 'prickly-pear-cactus', DS, 'desert plant opuntia fruit')
def _():
    def pad(p, a, tilt, s, dep):
        with at(*p, rot=(0, 0, a)):
            with at(rot=(0, tilt, 0)):
                ball(s, (0, 0, s*.95), 'leaf#6a9a55', s=(.72, .17, 1), seg=20, rows=14)
                for i in range(16):
                    b, r = i*2.4, s*math.sqrt(i/16)*.85
                    x, z = .7*r*math.cos(b), s*.95+r*math.sin(b)
                    yy = s*.17*math.sqrt(max(0, 1-(r/s)**2))
                    [rod((x, q*yy, z), (x+.01, q*(yy+.028), z+.008), .002, 'bone#f0e0b0', .001, 4) for q in sides()]
                if dep == 0 or rand() < .5:
                    for k in range(3):
                        b = (k-1)*.45
                        ball(.026, (.72*s*math.sin(b), 0, s*.95+s*math.cos(b)+.015), 'gloss#c8305a', s=(.8, .8, 1.3), seg=10, rows=7)
        return
    A = [((0, 0, 0), 20, 0, .24)]
    for p, a, t, s in A:
        pad(p, a, t, s, 1)
    for p, a, t, s, d in (((.1, .04, .38), 20, 38, .19, 1), ((-.1, -.04, .38), 20, -34, .2, 1), ((0, 0, .42), 100, 6, .18, 1), ((.3, .1, .62), 10, 20, .15, 0), ((-.3, -.1, .64), 40, -16, .16, 0), ((.02, .0, .72), 30, -10, .15, 0), ((-.16, -.05, .7), 80, 10, .13, 0), ((.25, .1, .56), 60, 70, .13, 0)):
        pad(p, a, t, s, d)
    lathe([(0, 0), (.4, 0), (.3, .05), (0, .08)], m='sand', seg=20)


@asset('nature', 'cattle-skull-desert', DS+' survival-horror', 'bone western cow')
def _():
    lathe([(0, 0), (.6, 0), (.45, .05), (0, .07)], m='sand', seg=22)
    c = '#ffffff'
    with at(0, 0, .12, (-22, 0, 14)):
        sdf([((0, .12, .1), None, (.12, .1, .08), 0, c), ((0, .05, .1), (0, -.28, .03), .085, .05, c), ((-.1, .15, .13), (.1, .15, .13), .045, .045, c), ((0, -.28, .02), None, (.055, .06, .035), 0, c)], .03, 54, 'bone', cuts=[((s*.105, .06, .115), None, (.036, .04, .035), 0, c) for s in sides()]+[((s*.025, -.31, .035), None, (.014, .05, .016), 0, c) for s in sides()])
        for s in sides():
            tube([(s*.12, .15, .14), (s*.26, .14, .15), (s*.36, .08, .22), (s*.38, .02, .34)], [.034, .028, .018, .003], 'bone#8a7a60', 12)
            for i in range(4):
                box(.012, .022, .02, (s*.045, -.12-i*.028, -.005+.004*i), 'bone', b=.003)
    for i in range(5):
        rock(rand(.05, .12), rand(.05, .1), .06, (rand(-.45, .45), rand(-.4, .3), .03), 'stone#a8835a', sub=1)
    tuft(12, .22, .012, .05, 'straw', at_=(-.35, .2, .04), tint=('#a89050', '#d8c890'))


@asset('nature', 'oasis-palm-pool', DS+' city-builder', 'desert water palm')
def _():
    o = spline([(2.0*math.cos(a)*(1+.12*math.sin(a*3)), 1.4*math.sin(a), 0) for a in np.arange(9)*TAU/9], 5, True)[:, :2]
    lathe([(0, 0), (3.6, 0), (3.2, .18), (2.6, .25), (0, .22)], m='sand', seg=36); extr(o, .03, (0, -.2, .235), 'liquid#3fb0c0', 'xy', b=0)
    for i in range(20):
        a = i*TAU/20
        if i % 4:
            rock(rand(.2, .4), rand(.2, .35), rand(.12, .22), (2.12*math.cos(a), 1.5*math.sin(a)-.2, .22), 'stone#c0a078', sub=1)
        else:
            tuft(18, .55, .03, .2, at_=(2.15*math.cos(a), 1.55*math.sin(a)-.2, .2))
    for x, y, h, l in ((-2.2, .9, 3.6, .5), (2.0, 1.2, 3.0, -.4), (-1.4, 1.6, 2.4, .1)):
        q = spline([(x, y, .15), (x+l*.4, y, h*.5), (x+l*1.4, y-.1, h)], 6)
        tube(q, list(np.linspace(.15, .09, len(q))), 'bark#8a6a48', 10, 0)
        for p in q[1:-1:1]:
            torus(.135, .018, tuple(p), 'bark#6a4c34', seg=12, seg2=5)
        t = np.array(q[-1])
        for i in range(10):
            a = i*TAU/10
            d = np.array([math.cos(a), math.sin(a), 0])
            plume([t, t+d*.6+[0, 0, .4], t+d*1.2+[0, 0, .15], t+d*1.5+[0, 0, -.5]], .42, 13, r=(.02, .005))
        [ball(.09, tuple(t+[.12*math.cos(i*2.1), .12*math.sin(i*2.1), -.12]), 'bark#6a4020', seg=10, rows=7) for i in range(3)]


@asset('nature', 'tumbleweed-dry', DS, 'western desert rolling')
def _():
    with node('ball', 0, 0, .32):
        for i in range(60):
            z = 1-2*(i+.5)/60
            a = i*2.4
            d = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z])
            u = np.cross(d, (0, 0, 1)); u /= np.linalg.norm(u)+1e-9
            e = np.cross(d, u)
            t = rand(0, TAU)
            w = u*math.cos(t)+e*math.sin(t)
            tube([tuple(d*.08), tuple(d*.22+w*.08), tuple((d*.8+w*.6)*.3), tuple((d*.3+w)*.29)], [.007, .005, .004, .002], 'straw'+pick('#a08048', '#8a6a3a', '#b89a60'), 5, 3)
            p = (d*.8+w*.6)*.3
            for k in range(2):
                rod(tuple(p), tuple(p+(S.rng.normal(size=3))*.04), .0025, 'straw#a89058', .001, 4)


# ---- desserts
DE = FOOD+' tycoon life-sim'


@asset('food', 'ice-cream-sundae', DE, 'dessert cherry chocolate')
def _():
    lathe([(0, 0), (.04, 0), (.036, .006), (.008, .014), (.007, .035), (.03, .05), (.055, .1), (.062, .14), (.059, .14), (.052, .1), (.027, .055), (0, .05)], m='glass', seg=32); lathe([(0, .055), (.026, .058), (.05, .1), (.055, .125), (0, .125)], m='liquid#e86a8a', seg=26)
    for x, y, z, c in ((-.026, -.012, .15, '#f4e8c8'), (.026, -.012, .15, '#6a3a22'), (0, .025, .155, '#f4a8b8'), (0, -.002, .185, '#f4e8c8')):
        blob(.032, (x, y, z), 'food'+c, n=.08, freq=3, sub=3)
    lathe([(0, .012), (.02, .01), (.032, -.004), (.026, -.014), (0, -.005)], (0, -.002, .208), 'gloss#3a1c10', 22, flute=(5, .2), sm=2); ball(.011, (0, -.002, .228), 'gloss#c8142a'); tube([(0, 0, .236), (.004, 0, .25), (.014, 0, .258)], .0009, 'leaf', 5)
    with at(.03, .02, .17, (18, 28, 0)):
        cyl(.007, .1, m='food#d8a050'); [torus(.0072, .001, (0, 0, .01+i*.012), 'food#8a4a20', seg=12, seg2=4) for i in range(8)]
    extr([(-.022, 0), (.022, 0), (0, .06)], .003, (-.035, .03, .165), 'food#d8a050', rot=(10, -25, 30))
    for i in range(24):
        a, e = i*2.4, rand(.1, 1.1)
        rod((.033*math.cos(a)*math.cos(e), .033*math.sin(a)*math.cos(e), .187+.03*math.sin(e)), (.034*math.cos(a+.15)*math.cos(e), .034*math.sin(a+.15)*math.cos(e), .189+.03*math.sin(e)), .0012, 'gloss'+pick('#e84a4a', '#4a9ae8', '#f0c83a', '#5ac05a'), seg=5)


@asset('food', 'cheesecake-slice-berry', DE, 'dessert cake plate')
def _():
    lathe([(0, 0), (.05, 0), (.09, .012), (.088, .015), (.048, .004), (0, .004)], m='ceramic#f4f4f0', seg=36)
    with at(0, .045, .005):
        w = [(0, 0)]+[(.105*math.sin(t), -.105*math.cos(t)) for t in np.linspace(-.36, .36, 9)]
        extr(w, .01, m='food#b87a3a', plane='xy', b=.001); extr(np.array(w)*.985, .034, (0, 0, .0095), 'food#f8ecc4', 'xy', b=.002); extr(np.array(w)*.98, .004, (0, 0, .043), 'gloss#c02a48', 'xy', b=.0015)
        for i, (x, y) in enumerate(((0, -.05), (-.02, -.08), (.02, -.082), (.0, -.09))):
            ball(.008, (x, y, .052), 'gloss#2f3a6a' if i % 2 else 'gloss#c8243a', seg=12, rows=8)
        leaf(.025, .013, (.006, -.055, .054), 'leaf#4a9a3a', (0, -40, 30), t=.0005)
        for k, x in enumerate((-.02, .028)):
            tube([(x, -.103+.0*k, .045), (x, -.106, .035), (x, -.106, .022)], [.004, .0035, .0045], 'gloss#c02a48', 7)
    with at(.065, -.02, .016, (0, 0, 10)):
        rod((0, .05, .002), (0, -.02, 0), .0025, 'chrome', .002); box(.012, .02, .0015, (0, -.03, -.001), 'chrome', b=.0005); [rod(((i-1.5)*.0035, -.04, 0), ((i-1.5)*.0035, -.062, .001), .001, 'chrome', seg=5) for i in range(4)]


@asset('food', 'chocolate-box-assorted', DE+' match-3', 'candy gift valentine')
def _():
    box(.3, .2, .03, m='gloss#8a1a30', b=.004); box(.28, .18, .006, (0, 0, .026), 'paper#e8c878', b=0)
    for i in range(5):
        for j in range(3):
            x, y, k = -.108+i*.054, -.054+j*.054, (i*2+j*3) % 6
            c = 'gloss'+('#4a2412', '#7a4424', '#f0e4c8')[(i+j) % 3]
            d = 'gloss'+('#f0e4c8', '#3a1a0c', '#4a2412')[(i+j) % 3]
            lathe([(.016, 0), (.021, .009), (.0205, .009), (.015, .001), (0, .001)], (x, y, .032), 'paper#5a3a24', 20, flute=(20, .06))
            with at(x, y, .034):
                if k == 0:
                    ball(.016, (0, 0, .011), c, s=(1, 1, .85)); [torus(.012-.004*q, .0014, (0, 0, .02+.003*q), d, seg=18, seg2=5) for q in range(2)]
                elif k == 1:
                    box(.026, .026, .017, m=c, b=.004); [rod((-.012+q*.008, -.012, .0175), (-.008+q*.008, .012, .0175), .0013, d, seg=5) for q in range(4)]
                elif k == 2:
                    lathe([(0, 0), (.016, 0), (.016, .008), (.008, .02), (0, .024)], m=c, seg=18, flute=(6, .12), sm=2)
                elif k == 3:
                    t = np.linspace(0, TAU, 26, endpoint=False); extr(np.c_[16*np.sin(t)**3, 13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t)][::-1]*.00092, .014, m='gloss#c02a40', plane='xy', b=.004)
                elif k == 4:
                    cyl(.016, .014, m=c, b=.004); blob(.007, (0, 0, .017), 'food#c89058', n=.15, sub=2)
                else:
                    ball(.015, (0, 0, .011), 'food#4a2a18', seg=16, rows=10); [ball(.0015, (.0145*math.cos(q*2.4)*math.cos(q*.07), .0145*math.sin(q*2.4)*math.cos(q*.07), .011+.0145*math.sin(q*.07)), 'food#e0b070', seg=5, rows=4) for q in range(18)]
    with at(0, .17, .012, (62, 0, 0)):
        box(.31, .21, .02, m='gloss#8a1a30', b=.004); box(.03, .214, .0225, (.07, 0, -.0005), 'cloth#e8b83a', b=.001); box(.314, .03, .0235, (0, .03, -.001), 'cloth#e8b83a', b=.001)
        for s in sides():
            torus(.02, .007, (.07+s*.022, .03, .028), 'cloth#e8b83a', rot=(70, 0, s*20), seg=18, seg2=6)


@asset('food', 'jelly-dessert-wobbly', DE+' physics-puzzle', 'jello pudding gelatin')
def _():
    lathe([(0, 0), (.07, 0), (.11, .012), (.108, .015), (.068, .004), (0, .004)], m='ceramic#f4f4f0', seg=40)
    lathe([(0, .004), (.075, .004), (.078, .012), (.066, .035), (.062, .04), (.052, .062), (.048, .066), (.036, .08), (.012, .084), (0, .078)], m='gem#e8304a', seg=60, sm=1, flute=(12, .055))
    for i, (r, z) in enumerate(((.02, .083), (.014, .092), (.007, .1))):
        torus(r*.55, r*.5, (0, 0, z), 'snow', seg=18, seg2=8)
    ball(.008, (0, 0, .11), 'gloss#c8142a')
    for i in ring(6, .088):
        blob(.009, (0, 0, .018), 'snow', n=.1, sub=2)


@asset('food', 'candy-jar-sweets', DE+' match-3', 'sweetshop lollipop')
def _():
    lathe([(0, 0), (.06, 0), (.075, .01), (.08, .06), (.075, .12), (.055, .14), (.055, .15), (.052, .15), (.052, .138), (.071, .118), (.076, .06), (.071, .013), (0, .005)], m='glass', seg=36)
    C = ('#e8304a', '#f0a020', '#4ac05a', '#3f9ae0', '#b05ad8', '#f470b0')
    for i in range(70):
        a, z = i*2.4, .016+.095*(i/70)
        r = .062*math.sqrt((i*7 % 20)/20)
        c = 'gloss'+C[i % 6]
        ball(.0115, (r*math.cos(a), r*math.sin(a), z), c, s=(1, 1, .75), rot=(rand(0, 90), 0, rand(0, 90)), seg=10, rows=7)
    lathe([(0, 0), (.06, 0), (.06, .012), (.03, .022), (.012, .026), (.016, .038), (0, .045)], (0, 0, .15), 'gloss#e8304a', 30)
    for k, (x, y, r) in enumerate(((.11, -.03, .026), (.135, .03, .022))):
        rod((x, y, .012), (x+.01, y+.1, .004), .002, 'white')
        with at(x, y, .013, (4, 0, 0)):
            cyl(r, .009, m='gloss'+C[k*3], c=True, seg=28, b=.003)
            tube([(r*.92*t*math.cos(t*13), r*.92*t*math.sin(t*13), .0049) for t in np.linspace(.05, 1, 40)], .0018, 'white', 5, 0)
    for i in range(3):
        with at(-.1+i*.02, -.07-i*.012, .009, (0, 0, 20+i*50)):
            ball(.009, m='gloss'+C[i*2], s=(1.3, 1, 1)); [rod((s*.01, 0, 0), (s*.024, 0, 0), .002, 'gloss'+C[i*2], .008, 8) for s in sides()]


@asset('food', 'eclair-chocolate-pair', DE, 'pastry cream french')
def _():
    box(.2, .13, .004, m='paper#f4ecdc')
    for k in range(2):
        with at(0, -.03+k*.06, .004, (0, 0, k*4-2)):
            sdf([((-.055, 0, .016), (.055, 0, .016), .018, .018, '#c88a48')], .01, 36, 'food'); sdf([((-.053, 0, .027), (.053, 0, .027), .0145, .0145, '#ffffff')], .01, 36, 'gloss#3a1a0c')
            tube([(-.055+i*.0092, (.006 if i % 2 else -.006), .0425) for i in range(13)], .0016, 'gloss#f4e8c8' if k else 'gloss#c88a3a', 6, 3)
            for s in sides():
                ball(.012, (s*.073, 0, .017), 'snow', s=(.5, 1, .8))


@asset('food', 'tiramisu-glass-layered', DE, 'dessert coffee italian')
def _():
    lathe([(0, 0), (.038, 0), (.043, .09), (.041, .09), (.036, .005), (0, .005)], m='glass', seg=34)
    z = .006
    for i in range(3):
        cyl(.0365+.001*i, .012, (0, 0, z), 'food#a8703a', b=.002, seg=28); z += .0122
        cyl(.0368+.001*i, .012, (0, 0, z), 'food#f8eed4', b=.002, seg=28); z += .0122
    lathe([(0, .008), (.02, .008), (.039, 0), (0, 0)], (0, 0, z), 'food#5a3018', 30)
    for i in range(3):
        blob(.004, (.015*math.cos(i*2.1), .015*math.sin(i*2.1), z+.009), 'gloss#2a140a', (1, 1.5, .8), sub=2)
    leaf(.024, .012, (0, 0, z+.009), 'leaf#4a9a3a', (0, -45, 20), t=.0005); leaf(.02, .011, (0, 0, z+.009), 'leaf#5aa84a', (0, -40, 170), t=.0005)
    with at(.07, 0, .003, (0, 0, 15)):
        rod((0, .07, 0), (0, -.03, .002), .002, 'chrome'); ball(.013, (0, -.045, .003), 'chrome', s=(.75, 1.2, .25))


@asset('food', 'cookies-milk-plate', DE, 'chocolate chip snack')
def _():
    lathe([(0, 0), (.06, 0), (.1, .014), (.098, .017), (.058, .005), (0, .005)], m='ceramic#6a9ac0', seg=36)
    for i, (x, y, z, r) in enumerate(((-.03, .02, .006, 0), (.035, .015, .007, 0), (0, -.035, .007, 0), (.005, .0, .021, 8), (-.01, .012, .035, -6))):
        with at(x, y, z, (r, r*.5, i*70)):
            blob(.036, (0, 0, .006), 'food#c8904a', (1, 1, .2), n=.08, freq=2.5, sub=3)
            for k in range(9):
                a, q = k*2.4, .029*math.sqrt(k/9)
                ball(.0042, (q*math.cos(a), q*math.sin(a), .0125), 'gloss#3a1c10', s=(1, 1, .7), seg=8, rows=5)
    with at(.14, .02, 0):
        lathe([(0, 0), (.028, 0), (.034, .11), (.032, .11), (.026, .005), (0, .005)], m='glass', seg=30); lathe([(0, .006), (.0258, .006), (.031, .092), (0, .092)], m='liquid#fbfaf4', seg=28)
    for i in range(12):
        blob(.0022, (rand(-.09, .09), -.1+rand(-.02, .02), .001), 'food#c8904a', sub=1)


@asset('food', 'candy-cane-gumdrops', DE+' match-3 endless-runner', 'christmas sweets peppermint')
def _():
    for k, (x, a) in enumerate(((-.03, 14), (.03, -14))):
        with at(x, k*.02, .01, (0, a, 0)):
            q = spline([(0, 0, 0), (0, 0, .13), (.005, 0, .165), (.03, 0, .185), (.055, 0, .165), (.058, 0, .14)], 6)
            tube(q, .0095, 'gloss#f8f8f4', 12, 0)
            T = np.gradient(q, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]
            n = np.array([0, 1., 0])
            P, d = [], np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
            for t in np.linspace(.004, d[-1]-.004, 90):
                c = np.array([np.interp(t, d, q[:, i]) for i in range(3)]); tt = np.array([np.interp(t, d, T[:, i]) for i in range(3)]); tt /= np.linalg.norm(tt)
                P.append(c+(n*math.cos(t*190)+np.cross(tt, n)*math.sin(t*190))*.0085)
            tube(P, .0026, 'gloss#d0202a', 6, 0)
    for i, c in enumerate(('#e8304a', '#4ac05a', '#f0a020', '#b05ad8', '#3f9ae0')):
        a = -2.6+i*.5
        lathe([(0, 0), (.015, 0), (.0155, .006), (.009, .02), (0, .024)], (.095*math.cos(a), .06*math.sin(a)-.02, 0), 'gem'+c, 18)
    torus(.012, .005, (0, -.012, .112), 'cloth#2a8a3a', rot=(90, 0, 0), seg=16, seg2=6); [torus(.017, .006, (s*.02, -.014, .118), 'cloth#2a8a3a', rot=(80, 0, s*25), seg=16, seg2=6) for s in sides()]


@asset('food', 'wedding-cake-flowers', DE+' party-minigames', 'celebration tiered')
def _():
    lathe([(0, 0), (.1, 0), (.04, .03), (.04, .08), (.2, .1), (.2, .11), (0, .11)], m='silver', seg=40)
    z = .11
    for k, (r, h) in enumerate(((.17, .13), (.125, .12), (.08, .11))):
        cyl(r, h, (0, 0, z), 'food#fbf8f0', b=.01, seg=48)
        n = int(r*150)
        for i in ring(n, r+.002):
            ball(.0065, (0, 0, z+.006), 'snow', seg=8, rows=6)
        m = 8-k
        for i in range(m):
            a0, a1 = i*TAU/m, (i+1)*TAU/m
            tube([((r+.003)*math.cos(a0+(a1-a0)*t), (r+.003)*math.sin(a0+(a1-a0)*t), z+h*.82-.03*math.sin(t*math.pi)) for t in np.linspace(0, 1, 7)], .0028, 'gold', 6, 0); ball(.006, (r*1.02*math.cos(a0), r*1.02*math.sin(a0), z+h*.83), 'gold', seg=8, rows=6)
        z += h
    def rose(p, s, c, rot=(0, 0, 0)):
        with at(*p, rot=rot):
            for i in range(9):
                a, q = i*2.4, s*(.12+.075*i)
                leaf(s*.9, s*.95, (q*.35*math.cos(a), q*.35*math.sin(a), 0), 'leaf'+c, (0, -80+i*6, math.degrees(a)), droop=.3, t=.0006)
    for i, (r, zz, a) in enumerate(((.15, .24, -70), (.155, .245, -48), (.148, .24, -92), (.105, .36, -120), (.1, .362, -142), (.11, .36, -100))):
        q = math.radians(a)
        rose((r*math.cos(q), r*math.sin(q), zz), .026, ('#f4b8c4', '#f8e0d8', '#e88a9a')[i % 3], (0, 25, a)); leaf(.03, .016, (r*math.cos(q), r*math.sin(q), zz), 'leaf#6a9a5a', (0, -20, a+60), t=.0005)
    for s, c, d in ((-1, '#22252c', 0), (1, '#fbf8f0', 1)):
        with at(s*.014, 0, z):
            lathe([(0, 0), (.02 if d else .009, 0), (.008, .035), (.009, .05), (0, .055)], m='gloss'+c, seg=16); ball(.008, (0, 0, .062), 'skin#e0b090'); ball(.0085, (0, .002, .065), 'gloss#3a2418' if d else 'gloss#1a1410')
    torus(.045, .003, (0, 0, z+.045), 'gold', axis='y', seg=32, seg2=6)
