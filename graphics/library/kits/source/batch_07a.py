"""Batch 7: horror props, sci-fi base modules, office, frozen and desert nature, desserts."""
from batch_07_parts import *  # noqa: F401,F403
from batch_07_parts import S

HR = 'survival-horror psychological-horror escape-room-and-hidden-object point-and-click-adventure'


# ---- horror
@asset('fantasy', 'coffin-open-vampire', HR, 'casket halloween gothic')
def _():
    o = np.array([(-.24, -.95), (.24, -.95), (.4, .45), (.25, .95), (-.25, .95), (-.4, .45)])
    w, g, red = 'wood#3a2519', 'gold', 'velvet#a01a2e'
    extr(inset(o, -.03), .035, m=w, plane='xy', b=.01)
    extr(inset(o, -.012), .03, (0, 0, .034), w, 'xy', b=.012)
    extr(o*.98, .4, (0, 0, .06), w, 'xy', b=.004, holes=[inset(o*.98, .035)])
    extr(inset(o, -.012), .03, (0, 0, .445), w, 'xy', b=.012, holes=[inset(o, .04)])
    extr(inset(o, .03), .03, (0, 0, .06), red, 'xy', b=.005)
    I = inset(o*.98, .036)
    for i in range(6):
        a, b = I[i], I[(i+1) % 6]
        L = np.linalg.norm(b-a)
        quilt(lambda u, v: (*(b+(a-b)*u), .085+.355*v), max(1.5, round(L/.19)), 2, .028, red, res=6)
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
    p = rbox(.36, .23, .06, (0, .68, .16), 'cloth#e0cdc8', (6, 0, 0), r=.028, n=4, nd=(10, 7, 2), puff=.03)
    rough(p, .007, 16)
    k = rrect(.37, .24, .02, 3)
    stitch([(x, .68+y, .197+y*.1) for x, y in k], 44, 'gold', .0022, True)
    with node('lid', .42, 0, .485, (0, 62, 0)):
        c = o+[-.36, 0]
        extr(inset(c, -.012), .028, (0, 0, 0), w, 'xy', b=.01)
        extr(inset(c, .035), .022, (0, 0, .027), w, 'xy', b=.01); extr(inset(c, .085), .018, (0, 0, .048), w, 'xy', b=.012)
        quilt(lambda u, v: (-.36+(2*u-1)*np.interp(.88-1.76*v, [-.95, .45, .95], [.24, .4, .25])*.87, .88-1.76*v, -.004), 3, 7, .026, red, res=6)
        with at(-.36, .1, .066):
            extr([(-.028, -.72), (.028, -.72), (.02, .12), (.2, .1), (.2, .16), (.02, .15), (.03, .42), (-.03, .42), (-.02, .15), (-.2, .16), (-.2, .1), (-.02, .12)], .012, m=g, plane='xy', b=.005)
            for x, y, a in ((0, .43, 90), (.205, .13, 0), (-.205, .13, 180), (0, -.73, -90)):
                [ball(.017, (x+.021*math.cos(math.radians(a+d)), y+.021*math.sin(math.radians(a+d)), .008), g, s=(1, 1, .5), seg=12, rows=8) for d in (-85, 0, 85)]
            torus(.055, .008, (0, .13, .008), g, seg=26, seg2=8); gem(.026, (0, .13, .014), 'gem#c0142a', setting=g)
        for y in (.34, .56):
            cyl(.0095, .13, (-.012, y, -.006), g, axis='y'); box(.1, .1, .006, (-.07, y, -.012), g, b=.002)
    for y in (.34, .56):
        box(.05, .1, .006, (.375, y, .474), g, b=.002)
    for y, x in ((-.55, .262), (.86, .25)):       # brass stays hold the lid up
        rod((x, y, .47), (x-.004, y, .79), .007, g, seg=10); [ball(.013, (x-.002*k, y, .474+.316*k), g, seg=12, rows=8) for k in (0, 1)]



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
        dense(p, .05); rough(p, .0016, 24)
        hue(p, lambda V: 1-.4*np.clip(.5+.55*waves(V, 9, 4), 0, 1)-.25*step(V[:, 1], -.055, -.066)*0)
        # bas-relief skull with wings above the name
        with at(0, -.07, .79):
            sdf([((0, 0, .015), None, (.034, .018, .033), 0, '#ffffff'), ((0, -.002, -.018), None, (.022, .015, .018), 0, '#ffffff')], .01, 34, m, cuts=[((s*.013, -.018, .012), None, (.0085, .012, .008), 0, '#fff') for s in sides()]+[((0, -.02, -.006), None, (.004, .01, .006), 0, '#fff')])
            for s in sides():
                for i in range(5):
                    acanthus(.095-.009*i, .024, (s*.028, .002, .012-.009*i), (90, 0, 0) if s > 0 else (90, 180, 0), m, .15, 1, t=.006, n=6)
        for x, z, r in ((-.19, .86, .085), (.03, .925, .06), (.235, .81, .06), (-.29, .63, .045)):
            moss(r, (x, 0, z), (1.15, .95, .3), ('#4c6424', '#a3b552'))
    for x, y, z, r in ((-.4, -.05, .19, .075), (.37, .02, .19, .06), (-.1, -.13, .19, .06), (.3, -.17, .1, .06)):
        moss(r, (x, y, z), (1.3, .8, .3), ('#4c6424', '#a3b552'))
    for i, (x, y, s) in enumerate(((.42, -.16, .1), (.36, -.24, .06), (-.4, -.2, .075), (.47, -.1, .045), (-.33, -.27, .04))):
        rock(s, s*.8, s*.6, (x, y, .03), m, (0, 0, i*50), sub=2)
    for i in range(30):
        a = i*TAU/30+rand(-.1, .1); k = rand(.72, .98)
        x, y = .56*k*math.cos(a), -.42+.9*k*math.sin(a)
        tuft(12, rand(.07, .2), .011, .05, at_=(x, y, .0), seg=4, tint=('#3a4f22', '#93a552'))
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
    thrift(1.4)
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
    thrift(1.3)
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
    cord([(-.4, .7, 3.07)]+[(-.4+.15*math.sin(a), .7, 2.84+.2*math.cos(a)) for a in np.linspace(.35, TAU-.35, 12)]+[(-.4, .7, 3.07)], .02)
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
        n = int(np.linalg.norm(b-a)/.045)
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
    X = 84; Y = 108
    def pic(u, v):
        x, z = (u-.5)*2, (v-.5)*2.6
        return x, z
    def relief(u, v):
        x, z = pic(u, v)
        f = max(0, 1-(x/.36)**2-((z-.4)/.58)**2)**.5
        nose = .35*math.exp(-(x/.05)**2)*step(np.array([z]), .72, .32)[0]*step(np.array([z]), .2, .3)[0]
        b = max(0, 1-(x/.95)**2-((z+1.1)/.95)**2)**.5
        return ((u-.5)*.74, .004-.012*max(f*(1+nose*.6), b*.8), .1+v*1.06)
    p = sheet(relief, X, Y, 'paper#ffffff', 0)
    x, z = p.local[:, 0]/.37, (p.local[:, 2]-.1)/1.06*2.6-1.3
    nz = waves(np.c_[x*3, z*3, x*0], 1.2, 3)
    E = lambda cx, cz, rx, rz, s=.12: 1-step(np.sqrt(((x-cx)/rx)**2+((z-cz)/rz)**2), 1-s, 1+s)
    C = mix('#0b0a0a', '#51402a', np.exp(-((x-.15)**2+(z-.55)**2)*1.0)*(.75+.35*nz))
    def lay(h, w):
        nonlocal C
        C = C+(lin(h)-C)*np.clip(w, 0, 1)[:, None]
    st = .5+.5*np.sin(x*46+6*np.sin(z*3+x*4)+3*nz)          # brush strokes that follow the hair
    def side(zs, ws, s=.05, cx=0):
        w = np.interp(z, zs, ws); return (1-step(np.abs(x-cx), w-s, w+s))*(z > zs[0])*(z < zs[-1])
    lay('#0e0a0a', side([-.75, -.4, .1, .6, .95, 1.1, 1.16], [.62, .56, .5, .5, .42, .24, 0], .06)); lay('#3a2a24', side([-.7, -.3, .2, .7, 1.05], [.55, .5, .46, .45, .2], .05)*st**3*.7)
    lay('#23070f', side([-1.31, -.95, -.72, -.55, -.45], [1.1, .95, .62, .3, .22], .04)); lay('#6d1a2e', side([-1.31, -.95, -.75, -.58], [1.0, .82, .5, .2], .1)*(.35+.65*np.clip(np.sin(x*17+z*5), 0, 1))*.85)
    lay('#8d8a74', side([-.7, -.5, -.2, .2], [.3, .17, .155, .16], .03)); lay('#3b3830', side([-.6, -.4, -.05, .05], [.1, .1, .1, .1], .08, .1)); lay('#2f2c27', E(0, -.16, .22, .1, .6)*.8)
    face = side([-.17, -.12, .02, .2, .42, .62, .8, .9, .95], [.05, .13, .215, .285, .325, .33, .27, .16, .03], .018)
    lay('#b4b49a', face); lay('#e2dfc6', face*np.exp(-((x+.12)/.17)**2-((z-.66)/.24)**2)*.85); lay('#6a6a5c', face*step(x, .02, .32)*.75); lay('#57564b', face*np.exp(-((np.abs(x)-.23)/.075)**2-((z-.17)/.17)**2)*.8); lay('#d6d2b8', face*np.exp(-((x+.2)/.06)**2-((z-.33)/.05)**2)*.6); lay('#8f8d79', face*np.exp(-((z-.86)/.07)**2)*.6)
    lay('#0e0a0a', side([.66, .8, .95, 1.0], [.02, .11, .2, .1], .05)*0+(1-step(np.abs(x), .0, .05))*(z > .78)*(z < 1)*.8)
    for s in sides():
        q, dx = z-.44, x-s*.145
        lay('#4a3f3e', np.exp(-(dx/.1)**2-(q/.07)**2)); lay('#191313', E(s*.145, .44, .078, .04, .3)); lay('#b9ab98', E(s*.145, .437, .062, .024, .2)); lay('#c81a0c', E(s*.142, .44, .027, .027, .15)); lay('#ff9a4a', E(s*.142, .436, .017, .015, .3)); lay('#0a0505', E(s*.142, .44, .009, .013, .3)); lay('#ffffff', E(s*.142-.01, .449, .006, .006, .3))
        lay('#1c1412', (1-step(np.abs(z-(.545-.9*(np.abs(x)-.1)**2+.25*(.14-np.abs(x)))), .008, .024))*(np.abs(dx) < .085)*.9); lay('#5b5247', np.exp(-(dx/.075)**2-((z-.375)/.018)**2)*.7)
    lay('#54524a', np.exp(-((x-.045)/.022)**2)*(z > .2)*(z < .5)*.8); lay('#ece9d2', np.exp(-((x+.005)/.013)**2)*(z > .22)*(z < .52)*.7); lay('#3a322d', np.exp(-(x/.055)**2-((z-.195)/.014)**2)); [lay('#1b1210', E(s*.022, .2, .012, .008, .4)) for s in sides()]
    lay('#5c1a1e', E(0, .075, .095, .03, .25)*(z > .072)*(z-.072 < .024-.25*np.abs(np.abs(x)-.025))); lay('#7e2a2c', E(0, .066, .075, .032, .3)*(z < .07)); lay('#140607', E(0, .073, .1, .005, .5)); lay('#4a4840', np.exp(-(x/.06)**2-((z-.01)/.012)**2)*.6); lay('#7a0c12', E(.07, -.0, .008, .07, .4)); lay('#7a0c12', E(.07, -.075, .012, .014, .4))
    lace = side([-.86, -.78, -.5, -.42], [.05, .2, .24, .19], .02); lay('#e6e0cc', lace*(.45+.55*np.abs(np.sin(x*34)*np.cos(z*26)))); lay('#c9a34a', E(0, -.6, .066, .078, .12)); lay('#a01222', E(0, -.6, .042, .052, .15)); lay('#ff9a9a', E(-.012, -.582, .01, .012, .4))
    cr = np.abs(waves(np.c_[x*9, z*9, x*0], 1., 11))
    lay('#1a1512', (cr < .018)*.55); p.tint = np.clip(C*(.93+.09*nz[:, None]), 0, 1)
    box(.86, .02, 1.14, (0, .018, .06), 'wood#4a3524'); link((-.3, .03, 1.15), (0, .035, 1.42), .035, .004, 'brass'); link((.3, .03, 1.15), (0, .035, 1.42), .035, .004, 'brass'); rivet(.016, (0, .03, 1.42), '-y', 'brass')


@asset('nature', 'scarecrow-sinister', HR+' farming-sim', 'field halloween pumpkin')
def _():
    thrift(1.8)
    d, sk, st = 'wood#85776a', 'canvas#7a5c3c', 'straw'
    log((0, 0, -.02), (0, 0, 1.75), .075, .07, d, (1, 0, 0), wear=.14, r=.02); log((-.85, .01, 1.36), (.85, .01, 1.3), .055, .055, d, wear=.16, r=.018); lash((-.05, .01, 1.33), (.06, .01, 1.33), .05, .009)
    scatter(5, .28, .09, 'soil', .02, sub=1); ground(.32, .07, 'soil')
    # coat: draped, with folds and a torn hem
    def coat(u, v):
        a = u*TAU
        z = 1.42-.82*v
        r = np.interp(v, [0, .08, .3, .55, 1], [.075, .15, .165, .155, .25])
        f = .016*v*math.sin(a*9+2*math.sin(v*5))+.012*math.sin(a*5+v*9)*v+.007*math.sin(v*34+a*2)*(v < .7)
        rag = (.05*math.sin(a*13)+.045*math.sin(a*29+1))*step(np.array([v]), .9, 1)[0]
        return (r+f)*1.12*math.cos(a), (r*.78+f)*math.sin(a)-.02, z+rag
    sheet(coat, 64, 24, sk, .008)
    for s in sides():
        def arm(u, v):
            a = u*TAU
            r = np.interp(v, [0, .3, .8, 1], [.1, .085, .075, .1])*(1+.09*math.sin(v*26+a)+.06*math.sin(v*41-a*2))
            rag = .03*math.sin(a*11)*(v > .95)
            return s*(.07+.55*v+rag), r*math.cos(a)*.9*s, 1.335+r*math.sin(a)-.055*math.sin(v*math.pi)-.02*v
        sheet(arm, 20, 20, sk, .007)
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
        pr = spline([(.035, -.135), (.1, -.14), (.17, -.085), (.188, 0), (.168, .08), (.1, .122), (.03, .105)], 3)
        N = 60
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
    thrift(1.3)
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
            tube([tuple(p), tuple(m_), tuple(q)], .0021, W, 4, 3)
            if (i+j) % 5 == 0:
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
        for i in range(50):
            t, z = i*2.4, 1-2*(i+.5)/50
            v = np.array([math.cos(t)*math.sqrt(1-z*z)*.072, math.sin(t)*math.sqrt(1-z*z)*.092, z*.07])
            rod(tuple(v+[0, .115, .005]), tuple(v*1.18+[0, .125, .005]), .0012, f, .0003, 4)
        for s in sides():
            rod((s*.012, -.1, -.03), (s*.006, -.106, -.05), .004, 'gloss#5a1a10', .0005, 7)
            [ball(r, (s*x, y, z), 'gloss#100808', seg=10, rows=7) for x, y, z, r in ((.009, -.078, .021, .0085), (.024, -.066, .022, .006), (.012, -.066, .034, .005), (.03, -.052, .028, .0045))]
            tube([(s*.02, -.07, 0), (s*.04, -.11, .012), (s*.03, -.135, -.02)], [.008, .007, .004], f, 7)
            for i in range(4):
                q = math.radians(62-i*41)
                d = np.array([s*math.cos(q), -math.sin(q), 0])/1.0
                P = [np.zeros(3)+d*.02, d*.08+[0, 0, .05], d*.13+[0, 0, .082], d*.19+[0, 0, .02], d*.23+[0, 0, -.045], d*.255+[0, 0, -.05]]
                tube([tuple(p) for p in P], [.011, .012, .009, .0075, .005, .002], f, 8, 5)
                for k in range(1, 4):
                    ball((.0125, .0098, .0062)[k-1], tuple(P[k]), f, seg=9, rows=6)
                Q = spline(P, 5)
                for k in range(3, len(Q), 2):
                    v = S.rng.normal(size=3); v /= np.linalg.norm(v)
                    rod(tuple(Q[k]), tuple(Q[k]+v*.017), .0009, f, .0002, 3)


@asset('home', 'wheelchair-rusty', HR, 'hospital asylum abandoned')
def _():
    thrift(1.2)
    st, cl = 'rust#8a6a58', 'leather#3d2b21'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.31, .12, .305, (0, s*3, 0)):
            torus(.287, .017, m='rubber', axis='x', seg=36, seg2=8)
            lathe([(.27, -.012), (.276, -.012), (.272, 0), (.276, .012), (.27, .012), (.262, .006), (.262, -.006), (.27, -.012)], m='steel', seg=36, axis='x')
            torus(.268, .0085, (s*.042, 0, 0), 'steel', axis='x', seg=36, seg2=6); [rod((0, .266*math.cos(a), .266*math.sin(a)), (s*.042, .268*math.cos(a), .268*math.sin(a)), .004, 'steel', seg=6) for a in np.arange(6)*TAU/6]
            lathe([(.012, -.04), (.028, -.035), (.028, -.028), (.016, -.02), (.016, .02), (.028, .028), (.028, .035), (.012, .04), (0, .045)], m='steel', seg=20, axis='x'); bolt(.012, (s*.044, 0, 0), 'x' if s > 0 else '-x', 'steel')
            for i in range(28):
                a, k = i*TAU/28, (-1 if i % 2 else 1)
                b = a+(.42 if i % 4 < 2 else -.42)
                rod((k*.03, .026*math.cos(b), .026*math.sin(b)), (0, .264*math.cos(a), .264*math.sin(a)), .0016, 'steel', seg=5)
        with node('caster_l' if s > 0 else 'caster_r', s*.245, -.37, .093):
            torus(.074, .019, m='rubber', axis='x', seg=22, seg2=7); lathe([(0, -.012), (.05, -.012), (.06, -.007), (.06, .007), (.05, .012), (0, .012)], m=st, seg=20, axis='x'); [cyl(.009, .03, (0, .035*math.cos(a), .035*math.sin(a)), 'black', axis='x', seg=10) for a in np.arange(5)*TAU/5]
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
    lathe([(0, 0), (.4, 0), (.412, .006), (.418, .016), (.408, .026), (.414, .034), (.405, .04), (0, .04)], (0, 0, .492), w, 48)
    [tube([(.35*math.cos(t), .35*math.sin(t), .4935) for t in np.linspace(0, TAU, 5)], .001, w, 4, 0) for _ in ()]
    lathe([(.36, 0), (.365, .012), (.36, .03), (.34, .036), (.3, .036), (.3, 0)], (0, 0, .458), w, 40)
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
    G, R = 'gunmetal', 2.9
    lathe([(0, 0), (3.25, 0), (3.25, .12), (3.12, .2), (3.12, .38), (3.0, .5), (2.9, .5), (0, .5)], m=G, seg=48)
    for i in ring(16, 3.12, 11.25):
        box(.16, .34, .3, (0, 0, .1), 'metal#5a6066', b=.03); bolt(.045, (.08, 0, .25), 'x')
    H = lambda t: (R*math.cos(t), .55+2.5*math.sin(t))
    # panelled shell: each plate stands off a dark core
    lathe([(R*.965*math.cos(t), .5+2.45*math.sin(t)) for t in np.linspace(0, 1.3, 9)]+[(0, 2.9)], m='metal#2c3034', seg=40)
    bands = ((.02, .36), (.4, .74), (.78, 1.06), (1.09, 1.27))
    for j, (t0, t1) in enumerate(bands):
        n = 16 if j < 2 else 8
        for i in range(n):
            a0, a1 = TAU*(i+.02)/n, TAU*(i+.98)/n
            am = math.degrees((a0+a1)/2) % 360
            if j < 2 and 247 < am < 293:
                continue
            if j == 1 and i % 2 == 0:
                # window
                with at(rot=(0, 0, am)):
                    tm = (t0+t1)/2
                    r, z = H(tm)
                    tilt = math.degrees(math.atan2(2.5*math.cos(tm), R*math.sin(tm)))
                    with at(r*1.0, 0, z, (0, tilt-90, 0)):
                        with wall((0, 0, 0), 'x'):
                            plate(1.0, .94, .06, G, r=.1, z=-.02, screws=.022, kind=bolt)
                            plate(.74, .68, .03, 'glow#ffdfa0*.75', z=.03, r=.12, b=.004); extr(rrect(.86, .8, .15, 5), .07, (0, 0, .02), WP, 'xy', b=.02, holes=[rrect(.7, .64, .11, 5)]); box(.03, .66, .03, (0, 0, .055), G); box(.72, .03, .03, (0, 0, .055), G)
                continue
            f = lambda u, v: (lambda a, q: (q[0]*1.004*math.cos(a), q[0]*1.004*math.sin(a), q[1]*1.002))(a0+(a1-a0)*u, H(t0+(t1-t0)*v))
            p = sheet(f, 4 if j < 2 else 6, 3, WP if (i*3+j) % 7 else 'paint#c9ced2', .07)
            if j == 0 and i % 4 == 1:
                p.mat = OR
    for i in ring(8, 0, 22.5):
        tube([(H(t)[0]+.05, 0, H(t)[1]+.03) for t in np.linspace(0, 1.27, 9)], .055, G, 8, 0); [bolt(.035, (H(t)[0]+.1, 0, H(t)[1]+.05), 'x', 'steel') for t in (.06, .38, .76)]
    lathe([(.92, 2.9), (.95, 2.98), (.9, 3.1), (.6, 3.16), (.55, 3.3), (.35, 3.36), (0, 3.36)], m=G, seg=36)
    for i in ring(12, .58, 0):
        box(.04, .16, .1, (0, 0, 3.19), 'black', b=.01)
    cyl(.05, 1.0, (.2, .1, 3.3), 'steel'); rod((.2, .1, 4.3), (.2, .1, 4.7), .015, 'steel', .006); lathe([(.09, 0), (.08, .08), (0, .13)], (-.15, 0, 3.36), 'glow#ff4030*1.8', 16)
    with at(.2, .1, 4.1, (60, 0, 30)):
        lathe([(0, 0), (.1, .02), (.2, .08), (.24, .13), (.23, .14), (.1, .04), (0, .03)], m=WP, seg=26); rod((0, 0, 0), (0, 0, .18), .01, 'steel')
    # airlock
    rbox(1.8, 1.7, 2.15, (0, -2.95, .1), WP, r=.22, n=3); rbox(1.95, .22, 2.3, (0, -3.78, .06), G, r=.1, n=2)
    for y in (-3.45, -3.0):
        rbox(1.86, .1, 2.21, (0, y, .08), G, r=.12, n=2)
    rbox(1.5, .1, 1.95, (0, -3.86, .2), 'black', r=.08)
    for s in sides():
        with node('door_l' if s > 0 else 'door_r', s*.35, -3.9, .24):
            rbox(.68, .07, 1.84, m=OR, r=.025)
            with wall((0, -.035, .92)):
                plate(.5, .62, .025, 'enamel#c96b20', y=-.5, r=.06, screws=.014); extr(rrect(.46, .62, .1, 5, 0, .44), .04, m=G, plane='xy', b=.012, holes=[rrect(.34, .5, .06, 5, 0, .44)]); plate(.38, .54, .012, 'gloss#122430', y=.44, r=.07)
                for k in range(3):
                    box(.5, .03, .012, (0, -.08+k*.055, 0), G)
            pull(.3, .016, (-s*.22, -.035, .95), turn=90)
        with wall((s*.86, -3.89, 1.3)):
            plate(.13, .3, .05, 'metal#3a4046', r=.02); plate(.08, .1, .01, 'glow#7fe0ff*1.4', y=.06, z=.05, r=.01); [box(.018, .018, .01, ((k % 3-1)*.026, -.04-.026*(k//3), .05), 'plastic#c8ccd0') for k in range(9)]
        pull(.7, .025, (s*1.02, -3.72, 1.1), 'x' if s > 0 else '-x', 'paint#e8c020', turn=90)
    rbox(1.0, .12, .13, (0, -3.93, 2.13), G, r=.03); box(.86, .03, .06, (0, -3.995, 2.165), 'glow#7fe0ff*1.4', b=.01); sign('HAB 01', .17, (0, -3.9, 2.42), WP, t=.03) if False else None
    sign('HAB-01', .24, (0, -3.825, 2.02), 'black', t=.01) if False else None
    for k in range(3):
        rbox(1.7-.0*k, .34, .1, (0, -4.12-.3*k, .24-.11*k), G, r=.02); [box(1.5, .03, .012, (0, -4.2-.3*k+q*.07, .338-.11*k), 'metal#6a7076', b=.004) for q in range(3)]
    for s in sides():
        rail([(s*.88, -3.95, .3), (s*.88, -4.8, .1)], .025, 3, .9, 'paint#e8c020')
    # services at the side
    with at(rot=(0, 0, 200)):
        rbox(.7, 1.1, .9, (3.45, 0, 0), WP, r=.07)
        with wall((3.8, 0, .5), 'x'):
            vent(.8, .5, 7)
        hose([(3.3, .4, .85), (3.2, .5, 1.3), (2.9, .4, 1.35)], .09, 'rubber', 14, 'steel'); cyl(.2, 1.0, (3.4, .85, 0), 'gloss#3f8fd0', b=.08)


@asset('scifi', 'solar-panel-array', SB+' city-builder', 'power energy colony')
def _():
    thrift(1.3)
    G = 'gunmetal'
    ashlar(1.1, 1.1, .16, m='concrete', cuts=3); lathe([(.36, .16), (.36, .22), (.16, .24), (.13, .32), (.12, 1.25), (.15, 1.28), (.15, 1.36), (0, 1.36)], m=G, seg=26)
    for i in ring(6, .28, 0):
        bolt(.032, (0, 0, .22), 'z', 'steel')
    for i in ring(4, .13, 45):
        extr([(0, 0), (.17, 0), (0, .3)], .02, (0, 0, .23), G)
    rbox(.34, .42, .3, (0, 0, 1.3), WP, r=.05); cyl(.13, .44, (0, 0, 1.47), G, axis='x', seg=26)
    with node('panel', 0, 0, 1.47, (38, 0, 0)):
        cyl(.075, 4.0, (0, 0, 0), 'steel', axis='x', seg=22)
        gear_ = gear(26, .24, .03); extr(gear_, .04, (.27, 0, 0), 'steel', 'yz')
        for s in sides():
            for y in (-.62, .62):
                beam((s*.12, y, .085), (s*2.02, y, .085), .05, .05, 'steel')
            for x in (.3, 1.3, 1.9):
                beam((s*x, -.9, .05), (s*x, .9, .05), .05, .06, 'steel')
            for k in range(2):
                with at(s*(.58+k*1.0), 0, .115):
                    extr(rrect(.97, 1.94, .012, 2), .045, m='metal#b4b9be', plane='xy', b=.004, holes=[rrect(.925, 1.895, .008, 2)]); box(.93, 1.9, .018, (0, 0, .006), 'white', b=0)
                    for i in range(6):
                        for j in range(12):
                            extr([(-.066, -.072), (.066, -.072), (.0745, -.063), (.0745, .063), (.066, .072), (-.066, .072), (-.0745, .063), (-.0745, -.063)], .003, ((i-2.5)*.1525, (j-5.5)*.156, .0235), 'gloss#17306e' if (i*5+j*3) % 4 else 'gloss#1d3a80', 'xy', b=0)
                    for i in range(6):
                        for q in sides():
                            box(.004, 1.87, .0012, ((i-2.5)*.1525+q*.026, 0, .0262), 'silver', b=0)
                    box(.13, .1, .03, (0, .7, -.028), 'black')
                    [box(.05, .03, .03, (x*.36, y*.985, .025), 'steel') for x in sides() for y in sides()]
        hose([(-.55, .66, .06), (-.3, .45, -.05), (-.12, .2, -.06), (-.06, .1, -.16)], .014, 'black', 0, None, 8); hose([(.55, .66, .06), (.3, .45, -.05), (.12, .2, -.06), (.06, .1, -.16)], .014, 'black', 0, None, 8)
        cyl(.03, .5, (-.27, -.32, -.02), 'chrome', axis='y')
    rod((-.27, -.12, .72), (-.27, -.42, 1.15), .045, WP, seg=16); rod((-.27, -.36, 1.08), (-.27, -.44, 1.28), .022, 'chrome'); box(.2, .1, .08, (-.18, -.1, .68), G)
    # inverter
    with at(.62, .36, 0):
        [box(.05, .3, .16, (s*.16, 0, 0), G) for s in sides()]; rbox(.46, .3, .62, (0, 0, .14), WP, r=.03)
        with wall((0, -.15, .45)):
            plate(.38, .5, .014, 'paint#cfd5d9', screws=.01); plate(.22, .1, .008, 'glow#5aff8a*1.1', y=.14, z=.014, r=.01); vent(.26, .13, 5, y=-.12, z=.013); [lathe([(.012, 0), (.01, .008), (0, .01)], ((k-1)*.05, .045, .014), ('glow#5aff8a*1.5', 'glow#ffc040', 'gem#d03020')[k], 12) for k in range(3)]
        sign('SOLAR', .035, (0, -.17, .69), 'black', t=.004)
        hose([(-.23, .0, .3), (-.38, -.05, .2), (-.42, -.2, .3), (-.52, -.3, .3)], .026, 'rubber', 22, 'steel')


@asset('scifi', 'hydroponics-farm-rack', SB+' farming-sim', 'plants greenhouse colony food')
def _():
    thrift(2)
    F, G = WP, 'gunmetal'
    for x in sides():
        for y in sides():
            box(.05, .05, 2.12, (x*.96, y*.3, .06), F, b=.008); cyl(.045, .03, (x*.96, y*.3, 0), 'rubber'); cyl(.018, .06, (x*.96, y*.3, .02), 'steel')
            [box(.052, .012, .02, (x*.96, y*.306, .2+k*.12), 'black', b=.002) for k in range(16) if y < 0]
        for z in (.1, 1.0, 2.12):
            box(.04, .56, .04, (x*.96, 0, z), F)
    rbox(2.02, .68, .07, (0, 0, 2.16), F, r=.02); rbox(1.84, .56, .2, (0, 0, .06), G, r=.03)
    for x in (-.5, .5):
        with at(x, 0, 2.222):
            plate_ = rbox(.8, .5, .03, (0, 0, 0), G, r=.012); [box(.7, .02, .02, (0, -.18+.06*k, .024), 'metal#5a6066', b=.004) for k in range(7)]
    tube([(-.95, .29, 2.25), (-.5, .29, 2.27), (.5, .29, 2.27), (.95, .29, 2.25)], .016, 'black', 8, 3); rbox(.16, .2, .08, (0, .02, 2.22), OR, r=.015)
    with wall((-.45, -.28, .16)):
        vent(.6, .13, 4, 'metal#5a6066')
    with wall((.45, -.28, .16)):
        plate(.6, .13, .012, 'metal#30353a', r=.02, screws=.008); plate(.2, .07, .006, 'glow#7fe0ff*1.2', x=-.14, z=.012, r=.006); [lathe([(.014, 0), (.012, .012), (0, .014)], (.06+k*.05, 0, .012), ('glow#5aff8a*1.5', 'glow#ffb030*1.2', 'gem#d03020', 'gem#3060d0')[k], 12) for k in range(4)]
    for k in range(3):
        z = .36+k*.6
        extr([(-.27, .02), (-.24, 0), (.24, 0), (.27, .02), (.28, .15), (.25, .15), (.24, .05), (-.24, .05), (-.25, .15), (-.28, .15)], 1.86, (0, 0, z), F, 'yz', b=.004)
        [rbox(.02, .56, .15, (s*.925, 0, z), F, r=.006) for s in sides()]
        p = box(1.82, .5, .02, (0, 0, z+.105), 'soil', b=0); rough(p, .006, 22, .08)
        rbox(1.8, .12, .035, (0, 0, z+.545), G, r=.012); [rod((-.86, s*.03, z+.54), (.86, s*.03, z+.54), .012, 'glow#e48aff*1.7', seg=10) for s in sides()]
        tube([(-.9, .24, z+.17), (.9, .24, z+.17)], .012, 'gloss#3fa0d8', 8, 0)
        for i in range(6):
            x = -.75+i*.3
            rod((x, .24, z+.17), (x, .16, z+.14), .006, 'black', seg=6)
            for j in sides():
                y = j*.12
                lathe([(.05, 0), (.052, .008), (.04, .01), (.038, 0)], (x, y, z+.122), 'plastic#30353a', 14)
                with at(x+rand(-.01, .01), y, z+.12, (0, 0, rand(0, 90))):
                    if k == 0:
                        for q, (nn, ln, tl) in enumerate(((6, .15, 12), (6, .13, 35), (5, .09, 62))):
                            for a in ring(nn, .008, q*25):
                                def lf(u, v, L=ln):
                                    w = L*.42*math.sin(math.pi*min(1, u*.85+.1))**.6*(2*v-1)
                                    return L*u, w, .25*abs(w)+.012*math.sin(u*15+v*9)*(abs(2*v-1))+.02*u
                                sheet(lf, 5, 4, 'leaf'+('#5fa838', '#7fc04a', '#a6d96a')[q], 0, rot=(0, -tl, 0))
                    elif k == 1:
                        tube([(0, 0, 0), (.006, .004, .13), (0, 0, .3)], [.008, .006, .004], 'leaf#4a7a34', 6, 3)
                        for a in range(7):
                            with at(0, 0, .06+.034*a, (0, 0, a*137)):
                                tube([(0, 0, 0), (.05, 0, .025), (.1, 0, .01)], .0025, 'leaf#4a7a34', 4, 2); [leaf(.055, .028, (.045+.025*b, 0, .02), 'leaf#3f8432', (0, -5, d), droop=.5, n=3) for b in range(2) for d in (-60, 60)]; leaf(.06, .034, (.095, 0, .01), 'leaf#4a9238', droop=.5, n=3)
                        for a in range(4):
                            q = a*1.7+.4
                            p = (.045*math.cos(q), .045*math.sin(q), .09+.045*a)
                            ball(.021, p, 'gloss'+('#d92c20', '#e2481f', '#d92c20', '#c8b030')[a], s=(1, 1, .88), seg=10, rows=7); [leaf(.017, .006, (p[0], p[1], p[2]+.018), 'leaf#4a8a34', (0, 15, b*72), n=2) for b in range(5)]
                    else:
                        tuft(16, .3, .013, .03, at_=(0, 0, 0), tint=('#e6eccb', '#4f9a3c'), seg=4, lean=.35)
    tube([(1.01, .24, .1), (1.08, .24, .2), (1.08, .24, 1.7), (.98, .24, 1.76)], .022, 'gloss#3fa0d8', 9); [tube([(1.08, .24, z), (1.04, .24, z), (.92, .24, z)], .014, 'gloss#3fa0d8', 8, 0) for z in (.53, 1.13, 1.73)]; [torus(.028, .008, (1.08, .24, z), G, seg=16, seg2=6) for z in (.4, .8, 1.3)]
    with at(1.24, -.05, 0):
        lathe([(0, 0), (.15, 0), (.165, .02), (.165, .55), (.14, .61), (.06, .64), (.06, .68), (0, .68)], m='gloss#2f86c0', seg=28); [torus(.166, .008, (0, 0, z), G, seg=28, seg2=6) for z in (.14, .48)]; sign('H2O', .08, (0, -.17, .27), 'white', t=.012); tube([(0, 0, .66), (0, .1, .75), (-.12, .25, .72), (-.16, .29, .6)], .02, 'black', 8)


@asset('scifi', 'oxygen-generator-unit', SB, 'life support machine colony')
def _():
    G, B = 'gunmetal', 'gloss#3f8fd0'
    rbox(2.5, 1.5, .14, (0, 0, .06), G, r=.04); [box(.3, .3, .06, (x*1.0, y*.55, 0), 'black') for x in sides() for y in sides()]
    for y in sides():
        box(2.3, .025, .06, (0, y*.755, .1), 'paint#e8c020'); [box(.07, .027, .061, (-1.05+k*.19, y*.755, .0995), 'black', (0, 0, 0), b=0) for k in range(12)]
    rbox(1.08, 1.15, 1.55, (-.62, 0, .2), WP, r=.09, n=3)
    for z in (.62, 1.58):
        rbox(1.1, 1.17, .03, (-.62, 0, z), G, r=.012)
    with wall((-.62, -.575, 1.0)):
        plate(.72, .5, .03, G, y=.32, r=.05, screws=.016, kind=bolt); plate(.56, .3, .012, 'gloss#0f1c24', y=.38, z=.03, r=.02)
        for i in range(8):
            h = .06+.03*((i*5) % 6)
            box(.035, h, .006, (-.22+i*.045, .26+h/2, .04), 'glow#5affc8*1.4', b=0)
        tube([(.14+.012*q, .4+.06*math.sin(q*1.1)*math.exp(-((q-5)/3)**2), .044) for q in range(11)], .004, 'glow#ffc040*1.4', 5, 2)
        sign('O2 98%', .045, (.2, .27, .043), 'glow#7fe0ff*1.3', (-90, 0, 0), t=.004)
        for k, c in enumerate(('glow#5aff8a*1.5', 'glow#ffb030*1.3', 'gem#d03020', 'gem#3060d0')):
            lathe([(.024, 0), (.024, .012), (.018, .014), (.016, .026), (0, .028)], (-.24+k*.09, .13, .03), 'steel' if k > 1 else c, 14)
        box(.12, .045, .03, (.23, .13, .03), 'gloss#d8302a', b=.008)
    with node('fan', -.62, -.585, .66):
        with wall((0, 0, 0)):
            lathe([(.3, 0), (.31, .03), (.29, .06), (.25, .06), (.245, .0)], m='metal#5a6066', seg=36); cyl(.25, .004, (0, 0, .004), 'black'); [bolt(.014, (.273*math.cos(a), .273*math.sin(a), .0535), 'z', 'steel') for a in np.arange(8)*TAU/8]
            for i in ring(7, .05, 0):
                sheet(lambda u, v: (.18*u, (v-.5)*(.07+.07*u)+.03*u, .03+(v-.5)*.03), 4, 3, 'steel', .005)
            lathe([(.062, .012), (.06, .045), (.03, .056), (0, .058)], m=OR, seg=22); [torus(q, .0035, (0, 0, .07), 'steel', seg=30, seg2=5) for q in (.09, .15, .21)]; [rod((.05*math.cos(a), .05*math.sin(a), .066), (.262*math.cos(a), .262*math.sin(a), .068), .004, 'steel', seg=5) for a in np.arange(6)*TAU/6]
    with wall((-1.16, 0, .75), '-x'):
        vent(.8, .7, 9)
    for k in range(2):
        with at(.35+k*.58, .1, .2):
            lathe([(.2, 0), (.26, .02), (.265, .1), (.265, 1.25), (.24, 1.4), (.15, 1.5), (.08, 1.53), (.08, 1.58), (0, 1.58)], m=B, seg=36)
            for z in (.24, 1.12):
                lathe([(.268, -.03), (.282, -.03), (.282, .03), (.268, .03)], (0, 0, z), G, 36); box(.08, .05, .07, (0, -.29, z-.035), G); bolt(.018, (0, -.315, z), '-y', 'steel')
            sign('O2', .2, (0, -.272, .62), 'white', t=.03); [box(.22, .01, .02, (0, -.264, .5-.04*q), 'white', b=0) for q in range(2)]
            lathe([(.05, 0), (.05, .06), (.03, .07), (.03, .12), (0, .12)], (0, 0, 1.57), 'brass', 18); torus(.075, .012, (0, 0, 1.72), 'gloss#d8302a', seg=22, seg2=7); [rod((0, 0, 1.72), (.075*math.cos(a), .075*math.sin(a), 1.72), .007, 'gloss#d8302a') for a in (0, 2.1, 4.2)]
            with wall((.0, -.075, 1.62)):
                lathe([(.05, 0), (.05, .025), (.042, .03), (.04, .02), (0, .02)], m='brass', seg=22); cyl(.04, .002, (0, 0, .02), 'white'); rod((0, 0, .025), (.026, .015, .025), .002, 'black')
    P = [(.35, .16, 1.64), (.35, .3, 1.66), (.35, .34, 1.95), (.1, .34, 2.02), (-.5, .34, 2.02), (-.62, .34, 1.95), (-.62, .34, 1.72)]
    tube(P, .045, 'steel', 14, 5); tube([(.93, .16, 1.64), (.93, .3, 1.66), (.93, .34, 1.95), (.7, .34, 2.02), (.1, .34, 2.02)], .045, 'steel', 14, 5)
    for x, y, z, r in ((-.62, .34, 1.76, 0), (-.2, .34, 2.02, 1), (.55, .34, 2.02, 1)):
        with at(x, y, z, (0, 90*r, 0)):
            for q in (-.018, .018):
                cyl(.085, .026, (0, 0, q), G, c=True, seg=24)
            [cyl(.01, .08, (.066*math.cos(a), .066*math.sin(a), 0), 'steel', c=True, seg=8, b=0) for a in np.arange(6)*TAU/6]
    hose([(-.08, -.3, .4), (.05, -.45, .3), (.35, -.5, .28), (.5, -.35, .3), (.6, -.12, .32)], .035, 'rubber', 30, 'steel'); hose([(-.08, .1, .5), (.02, .12, .5), (.1, .1, .5)], .04, 'rubber', 7, 'steel')


@asset('scifi', 'comms-tower-dish', SB, 'antenna radar satellite colony')
def _():
    st = 'steel'
    def leg(z): return .92-.57*z/5
    for x in sides():
        for y in sides():
            ashlar(.5, .5, .22, (x*.92, y*.92, 0), 'concrete', cuts=2); box(.26, .26, .03, (x*.92, y*.92, .21), 'gunmetal'); [bolt(.025, (x*.92+a*.09, y*.92+b*.09, .24)) for a in sides() for b in sides()]
            beam((x*.92, y*.92, .22), (x*.35, y*.35, 5.02), .085, .085, st, (x, 0, 0))
    Z = [.25, 1.2, 2.15, 3.1, 4.05, 5.0]
    for i, (z0, z1) in enumerate(zip(Z, Z[1:])):
        a, b = leg(z0), leg(z1)
        for k in range(4):
            with at(rot=(0, 0, k*90)):
                beam((-a, -a, z0), (b, -b, z1), .045, .015, st, (0, 1, 0)); beam((a, -a+.025, z0), (-b, -b+.025, z1), .045, .015, st, (0, 1, 0)); beam((-b, -b, z1), (b, -b, z1), .05, .05, st)
                [extr([(-.07, -.09), (.07, -.09), (.05, .09), (-.05, .09)], .014, (s*(b-.02), -b-.03, z1-.02), 'gunmetal') for s in sides()]; bolt(.017, (0, -(a+b)/2-.012, (z0+z1)/2), '-y')
    rbox(1.25, 1.25, .07, (0, 0, 5.0), 'gunmetal', r=.02); [box(1.2, .02, .012, (0, -.55+q*.11, 5.068), 'metal#6a7076', b=.003) for q in range(11)]
    rail([(-.6, -.6, 5.05), (.6, -.6, 5.05), (.6, .6, 5.05), (-.6, .6, 5.05), (-.6, -.6, 5.05)], .02, 9, .75, 'paint#e8c020')
    ladder((0, .98, .2), (0, .43, 5.05), .34, 17, .018, st)
    for i in range(6):
        t = .4+i*.11
        with at(0, .98-.55*t, .2+4.85*t, (0, 0, 0)):
            tube([(.17, 0, 0), (.3, .2, 0), (.2, .48, 0), (-.2, .48, 0), (-.3, .2, 0), (-.17, 0, 0)], .011, st, 6, 3)
    lathe([(.24, 5.05), (.24, 5.12), (.15, 5.16), (.12, 6.35), (0, 6.35)], m='gunmetal', seg=24)
    with node('dish', 0, 0, 6.6, (-24, 0, 0)):
        [extr([(-.2, -.35), (.2, -.35), (.12, .14), (-.12, .14)], .06, (s*.2, .02, 0), 'gunmetal', 'yz') for s in sides()]; cyl(.07, .52, (0, 0, 0), st, axis='x'); rbox(.34, .36, .34, (0, .1, -.17), WP, r=.04)
        with at(0, -.12, 0, (90, 0, 0)):
            lathe([(0, 0), (.45, .06), (.85, .23), (1.18, .48), (1.24, .56), (1.215, .575), (1.15, .49), (.83, .255), (.44, .085), (0, .028)], m=WP, seg=44, sm=2); torus(1.225, .022, (0, 0, .565), 'gunmetal', seg=44, seg2=7)
            for i in ring(12, 0):
                tube([(.1, 0, -.01), (.45, 0, .035), (.85, 0, .2), (1.2, 0, .49)], [.03, .026, .02, .014], 'gunmetal', 6, 3)
            [torus(R, .012, (0, 0, z), 'gunmetal', seg=36, seg2=6) for R, z in ((.5, .055), (.88, .235))]
            for a in np.arange(12)*TAU/12+.26:
                tube([(R*math.cos(a), R*math.sin(a), z+.004) for R, z in ((.12, .032), (.44, .085), (.65, .162), (.83, .255), (1.0, .37), (1.15, .49))], .007, 'metal#8c949b', 5, 2)
            [torus(R, .007, (0, 0, z+.004), 'metal#8c949b', seg=44, seg2=5) for R, z in ((.44, .085), (.83, .255))]
            [rod((.92*math.cos(a), .92*math.sin(a), .3), (.06*math.cos(a), .06*math.sin(a), 1.12), .018, st, seg=8) for a in (.5, 2.6, 4.7)]
            lathe([(.16, 1.04), (.11, 1.1), (.07, 1.13), (.09, 1.17), (.09, 1.34), (.05, 1.38), (0, 1.38)], m=OR, seg=22); lathe([(.1, .03), (.08, .2), (.05, .3), (0, .3)], m='gunmetal', seg=20)
    rod((.45, .5, 5.05), (.45, .5, 8.3), .028, WP, .012, 12); [rod((.45-l/2, .5, z+1), (.45+l/2, .5, z+1), .009, st, seg=6) for z, l in ((6.4, .7), (6.55, .62), (6.7, .54), (6.85, .46), (7.0, .4))]; lathe([(.045, 0), (.05, .03), (.04, .1), (0, .13)], (.45, .5, 8.28), 'glow#ff4030*1.9', 16)
    for k, z in enumerate((3.55, 4.4)):
        with at(rot=(0, 0, 90+k*180)):
            rbox(.22, .1, .85, (0, -leg(z)-.18, z-.4), WP, r=.04); [rod((0, -leg(z)-.15, q), (0, -leg(z)+.02, q), .02, st) for q in (z-.2, z+.25)]
    with at(0, 0, 0):
        rbox(.9, .62, 1.1, (0, 0, .1), WP, r=.05); rbox(.96, .68, .06, (0, 0, 1.2), 'gunmetal', r=.02); box(1.1, .8, .1, (0, 0, 0), 'concrete')
        with wall((0, -.31, .62)):
            [plate(.4, .92, .018, 'paint#cfd5d9', x=s*.21, r=.02) for s in sides()]; vent(.28, .16, 5, x=-.21, y=-.3, z=.016); plate(.24, .16, .01, 'glow#7fe0ff*1.2', x=.21, y=.26, z=.018, r=.012); pull(.14, .009, (.05, 0, .018), 'z', turn=90)
    hose([(.3, .2, 1.25), (.34, .3, 2.0), (.3, .28, 3.5), (.2, .2, 4.98)], .022, 'rubber', 0, None, 8); hose([(.24, .2, 1.25), (.27, .32, 2.0), (.23, .3, 3.5), (.12, .2, 4.98)], .022, 'black', 0, None, 8)


@asset('scifi', 'cargo-container-space', SB+' '+SCI, 'crate storage shipping')
def _():
    c, G = OR, 'gunmetal'
    p = [(-.8+.12, .12), (.8-.12, .12), (.8, .26), (.8, 1.42), (.66, 1.6), (-.66, 1.6), (-.8, 1.42), (-.8, .26)]
    extr(p, 2.3, m=c, plane='yz', b=.03)
    for x in sides():
        q = [(-.84+.14, .06), (.84-.14, .06), (.84, .23), (.84, 1.46), (.68, 1.66), (-.68, 1.66), (-.84, 1.46), (-.84, .23)]
        extr(q, .16, (x*1.12, 0, 0), G, 'yz', b=.03, holes=[inset(np.array(q), .17)]); extr(q, .1, (x*.36, 0, 0), G, 'yz', b=.02)
        for y in sides():
            for z in (0, 1.44):
                rbox(.34, .34, .3, (x*1.08, y*.72, z), 'metal#565c62', r=.05); cyl(.07, .02, (x*1.08, y*.888, z+.15), 'black', axis='y'); cyl(.07, .02, (x*1.248, y*.72, z+.15), 'black', axis='x')
        # end wall with recessed handle
        with wall((x*1.15, 0, .85), 'x' if x > 0 else '-x'):
            plate(.98, .98, .035, 'enamel#c86a22', r=.1, screws=.022, kind=bolt); plate(.5, .22, .02, 'black', y=.18, z=.03, r=.05); vent(.6, .22, 5, y=-.22, z=.03)
        pull(.34, .018, (x*1.2, 0, 1.03), 'x' if x > 0 else '-x', out=.05)
    for y, f in ((-1, '-y'), (1, 'y')):
        with wall((0, y*.8, .84), f):
            for s in sides():
                plate(.5, .86, .03, 'enamel#c86a22', x=s*.72, r=.07, screws=.018, kind=bolt); [box(.4, .035, .02, (s*.72, -.2+k*.085, .03), c, b=.008) for k in range(3)]
            plate(.5, .66, .05, 'metal#565c62', y=.02, r=.05, screws=.02, kind=bolt); plate(.36, .2, .012, 'gloss#0f1c24', y=.2, z=.05, r=.02); box(.28, .035, .006, (0, .24, .062), 'glow#5aff8a*1.5', b=0); [box(.1+.05*k, .012, .006, (-.09+.025*k, .2-.03*k, .062), 'glow#7fe0ff*1.1', b=0) for k in range(3)]
            [box(.05, .05, .015, ((k % 3-1)*.075, -.02-.07*(k//3), .05), 'plastic#c4c8cc', b=.008) for k in range(6)]; box(.3, .06, .03, (0, -.2, .05), 'paint#e8c020', b=.012)
        with at(0, y*.8, 0, (0, 0, 0 if y < 0 else 180)):
            sign('C7', .26, (.72, -.055, .93), 'white', t=.012); sign('CARGO', .1, (-.72, -.055, 1.08), 'white', t=.01)
            for k in range(5):
                extr([(0, 0), (.05, 0), (.09, .07), (.04, .07)], .012, (-.93+k*.09, -.048, .47), 'black', b=0)
    rbox(1.9, 1.0, .07, (0, 0, 1.58), G, r=.02)
    for s in sides():
        rbox(.72, .86, .06, (s*.46, 0, 1.63), c, r=.025); [box(.6, .05, .02, (s*.46, -.24+k*.16, 1.685), 'enamel#c86a22', b=.007) for k in range(4)]; [cyl(.05, .1, (s*.46+q*.2, .46, 1.65), 'steel', axis='x') for q in sides()]; pull(.2, .013, (s*.46, -.36, 1.69), 'z', out=.04)
    [link((s*1.08, -.72, 1.73), (s*1.08, -.4, 1.72), .05, .008, 'steel') for s in ()]


@asset('scifi', 'landing-pad-round', SB+' '+SCI, 'spaceport helipad platform')
def _():
    G = 'gunmetal'
    extr(circ(4.0, 8, start=22.5), .22, m=G, plane='xy', b=.06); extr(circ(3.85, 8, start=22.5), .12, (0, 0, .2), 'metal#5a6066', 'xy', b=.04)
    # deck of separate slabs
    for i in range(8):
        a0, a1 = math.radians(i*45-22.5+45), math.radians(i*45+22.5+45)
        f = lambda r, a: (r*math.cos(a), r*math.sin(a))
        m = (a0+a1)/2
        A, B = np.array(f(3.7, a0)), np.array(f(3.7, a1))
        g = .012
        for u0, u1 in ((0, .5), (.5, 1)):
            q = np.array([f(2.75, a0+(a1-a0)*(u0+.01)), A+(B-A)*(u0+.008), A+(B-A)*(u1-.008), f(2.75, a0+(a1-a0)*(u1-.01)), f(2.75, a0+(a1-a0)*(u0*.5+u1*.5))])
            p = extr(q, .06, (0, 0, .305), 'concrete#8a9096', 'xy', b=.012); k = 1-rand(0, .16); hue(p, lambda V: np.full(len(V), k))
        q = np.vstack([[f(2.55, a) for a in np.linspace(a0+.008, a1-.008, 8)], [f(.02, m)]])
        p = extr(np.vstack([[f(2.72, a) for a in np.linspace(a0+.006, a1-.006, 8)], [f(1.4, a) for a in np.linspace(a1-.01, a0+.01, 5)]]), .06, (0, 0, .305), 'concrete#7d8389', 'xy', b=.01); k2 = 1-rand(0, .16); hue(p, lambda V: np.full(len(V), k2))
    p = cyl(1.385, .06, (0, 0, .305), 'concrete#8a9096', seg=48, b=.01)
    hue(p, lambda V: 1-.35*np.exp(-(np.hypot(V[:, 0], V[:, 1])/.7)**2))
    for r0, r1, c in ((2.62, 2.72, 'paint#f0c020'), (1.95, 2.2, 'paint#d8dcde')):
        extr(circ(r1, 64), .008, (0, 0, .364), c, 'xy', b=0, holes=[circ(r0, 64)])
    [box(.26, 1.7, .008, (s*.52, 0, .364), 'paint#d8dcde', b=0) for s in sides()]; box(.79, .26, .008, (0, 0, .364), 'paint#d8dcde', b=0)
    for i in ring(8, 2.35, 22.5):
        extr([(0, -.09), (.18, 0), (0, .09)], .008, (0, 0, .364), 'paint#f0c020', 'xy', b=0)
    for i in ring(16, 3.35, 11.25):
        lathe([(.15, 0), (.15, .03), (.12, .05), (.1, .05)], (0, 0, .36), G, 20); lathe([(.1, .035), (.085, .07), (0, .085)], (0, 0, .36), 'glow#5fd8ff*1.7' if i % 2 else 'glow#ffffff*1.4', 16)
    for i in ring(8, 3.72, 0):
        rbox(.28, 1.6, .3, (0, 0, .02), G, r=.06); [box(.03, .24, .16, (.13, y, .1), OR) for y in (-.5, .5)]
    for i in ring(4, 3.75, 0):
        if i == 3:
            continue
        rbox(.7, .55, .46, (.08, 0, -.04), OR, r=.08); rbox(.5, .7, .3, (.02, 0, 0), G, r=.05); cyl(.13, .12, (.3, 0, .38), 'steel'); torus(.1, .02, (.3, 0, .52), 'steel', axis='y', seg=20, seg2=6)
    # ramp with treads and edge rails
    with at(0, -4.45, .0):
        extr([(-.95, 0), (.95, .0), (.95, .34), (.75, .34)], 1.7, m=G, plane='yz', b=.015)
        [box(1.5, .05, .022, (0, -.8+k*.17, .012+(k*.17+.15)*.2), 'metal#7a8086', (11.3, 0, 0)) for k in range(9)]
        for s in sides():
            beam((s*.86, -.98, .06), (s*.86, .78, .4), .08, .1, 'paint#e8c020')
    with at(2.95, 2.65, .3, (0, 0, -45)):
        rbox(.9, .6, 1.0, m=WP, r=.07); rbox(.95, .66, .06, (0, 0, 1.0), G, r=.02)
        with at(0, -.22, 1.05, (-32, 0, 0)):
            rbox(.8, .4, .06, m=G, r=.02); box(.4, .24, .01, (-.14, .02, .058), 'glow#7fe0ff*1.2'); [box(.045, .045, .014, (.14+(k % 4)*.06, -.08+(k//4)*.06, .058), ('plastic#c4c8cc', 'gloss#d03020', 'gloss#e8c020')[k % 3]) for k in range(12)]
        with wall((0, -.3, .5)):
            vent(.5, .3, 6)
        cyl(.03, 1.6, (.36, .2, 1.0), 'steel'); lathe([(.02, 0), (.09, .06), (.09, .16), (.04, .22), (0, .22)], (.36, .2, 2.5), 'glow#ff7a20*1.7', 18)
    hose([(2.6, 2.2, .4), (2.4, 2.4, .42), (2.0, 2.6, .4), (1.3, 3.1, .4), (.8, 3.25, .4)], .045, 'rubber', 34, 'steel')


@asset('scifi', 'mining-drill-rig', SB, 'extractor resource colony machine')
def _():
    thrift(1.3)
    G = 'gunmetal'
    for i in ring(4, 1.45, 45):
        rbox(.6, .6, .12, m=G, r=.03); [bolt(.045, (x*.2, y*.2, .12)) for x in sides() for y in sides()]; lathe([(.16, .1), (.13, .22), (0, .26)], m='steel', seg=20)
        log((0, 0, .2), (-.8, 0, 2.15), .17, .22, OR, wear=0, r=.03, tone=.02); beam((-.12, 0, .55), (-.62, 0, 1.8), .19, .06, G)
        rod((-.12, 0, .3), (-.45, 0, 1.1), .06, 'steel', seg=14); rod((-.42, 0, 1.02), (-.75, 0, 1.75), .035, 'chrome', seg=14)
        hose([(-.3, .12, .8), (-.4, .2, 1.3), (-.65, .15, 1.85), (-.85, .1, 2.1)], .025, 'rubber', 0, 'steel', 8)
    P = [(1.05*math.cos(a), 1.05*math.sin(a), .75) for a in np.arange(4)*TAU/4+.785]
    [beam(a, b, .07, .07, G) for a, b in zip(P, P[1:]+P[:1])]
    rbox(1.7, 1.7, .3, (0, 0, 2.1), WP, r=.07); extr(rrect(1.8, 1.8, .1, 3), .05, (0, 0, 2.38), G, 'xy')
    for k in range(4):
        with at(rot=(0, 0, k*90)):
            with wall((0, -.85, 2.25)):
                plate(.9, .2, .02, 'metal#30353a', screws=.015); [extr([(-.05, -.07), (.02, -.07), (.09, .07), (.02, .07)], .008, (-.35+j*.17, 0, .02), 'paint#e8c020', 'xy', b=0) for j in range(5)]
    rail([(-.85, .85, 2.42), (-.85, -.85, 2.42), (.85, -.85, 2.42), (.85, .85, 2.42)], .022, 10, .6, 'paint#e8c020')
    rbox(1.05, 1.0, .72, (0, 0, 2.42), G, r=.06)
    with wall((0, -.5, 2.78)):
        vent(.6, .4, 7, 'metal#5a6066')
    for s in sides():
        with wall((s*.525, 0, 2.78), 'x' if s > 0 else '-x'):
            plate(.7, .5, .03, 'enamel#d47a2c', r=.06, screws=.02, kind=bolt); sign('D-04', .16, (0, -.08, .035), 'white', (-90, 0, 0), t=.01)
    lathe([(.4, 3.12), (.4, 3.2), (.3, 3.24), (.3, 3.5), (.34, 3.52), (.34, 3.6), (.27, 3.62), (.27, 4.2), (.33, 4.22), (.33, 4.36), (.2, 4.42), (0, 4.42)], m='steel', seg=32); [box(.05, .1, .52, (.3*math.cos(a), .3*math.sin(a), 3.64), OR, (0, 0, math.degrees(a))) for a in np.arange(6)*TAU/6]; [bolt(.025, (.365*math.cos(a), .365*math.sin(a), 3.2)) for a in np.arange(10)*TAU/10]
    lathe([(.07, 4.4), (.08, 4.5), (0, 4.55)], m='glow#ffb02a*1.8', seg=18)
    for s in sides():
        rod((s*.62, .3, 2.42), (s*.62, .3, 3.5), .07, WP, seg=18); rod((s*.62, .3, 3.45), (s*.62, .3, 3.9), .04, 'chrome', seg=14); beam((s*.62, .3, 3.92), (s*.2, .1, 3.92), .12, .1, OR)
    with node('drill', 0, 0, 1.35):
        cyl(.17, .9, (0, 0, -.1), 'steel', seg=26); lathe([(.32, .28), (.36, .32), (.36, .5), (.32, .54)], m=G, seg=28); [cyl(.035, .3, (.3*math.cos(a), .3*math.sin(a), .26), 'steel', seg=10) for a in np.arange(6)*TAU/6]
        lathe([(0, -1.2), (.05, -1.12), (.12, -.85), (.2, -.4), (.26, 0), (.2, .06), (0, .06)], m='darksteel', seg=26)
        V = lambda u, v: (lambda t, r0, r1: ((r0+(r1-r0)*v)*math.cos(t), (r0+(r1-r0)*v)*math.sin(t), -1.08+1.05*u+.03*(1-v)))(u*TAU*3.6, .03+.21*u, .1+.43*u)
        sheet(V, 96, 2, 'metal#5c6066', .035)
        for i in range(16):
            u = .1+i*.056
            x, y, z = V(u, 1)
            with at(x, y, z, (0, 0, math.degrees(u*TAU*3.6))):
                hull([(-.05, -.03, -.03), (-.05, -.03, .03), (-.05, .04, -.03), (-.05, .04, .03), (.07, -.05, -.02), (.06, .0, .015)], 'metal#d8b050')
    for i in range(16):
        a, r = i*2.4, rand(.4, 1.15)
        rock(rand(.16, .42), rand(.16, .38), rand(.12, .3), (r*math.cos(a), r*math.sin(a), 0), 'stone#8a5a42', sub=2)
    ground(1.15, .22, 'soil#7a5240')
    hose([(.4, .5, 2.95), (.9, 1.0, 3.0), (1.35, 1.4, 2.0), (1.6, 1.7, .6), (2.1, 2.0, .1)], .08, 'rubber', 44, 'steel')


@asset('scifi', 'force-field-gate', SB+' '+SCI, 'energy barrier door shield')
def _():
    G = 'gunmetal'
    for s in sides():
        with at(s*1.62, 0, 0, (0, 0, 0 if s > 0 else 180)):
            extr([(-.42, .1), (.5, .1), (.5, .3), (.34, .55), (.26, 2.7), (.02, 3.1), (-.14, 3.12), (-.3, 2.95), (-.3, .5), (-.42, .4)], .56, m=G, b=.04)
            rbox(1.05, .86, .16, (.04, 0, 0), 'metal#565c62', r=.04); [bolt(.045, (.04+x*.42, y*.34, .16)) for x in sides() for y in sides()]
            for y, f in ((-1, '-y'), (1, 'y')):
                o = np.array([(-.24, .55), (.27, .55), (.2, 2.6), (.0, 2.95), (-.12, 2.95), (-.24, 2.82)])
                extr(o, .06, (0, y*.29, 0), WP, b=.02); extr([(-.14, 1.0), (.15, 1.0), (.13, 1.95), (-.14, 1.95)], .03, (0, y*.325, 0), 'metal#30353a', b=.01)
                with wall((0, y*.34, 1.72), f):
                    plate(.2, .24, .014, 'gloss#0f1c24', r=.02); [box(.14-.03*(k % 3), .014, .005, (0, .08-.036*k, .014), 'glow#7fe0ff*1.4', b=0) for k in range(5)]
                    vent(.22, .34, 7, y=-.45); plate(.2, .1, .02, OR, y=.85, r=.02, screws=.01)
                box(.3, .03, .07, (0, y*.32, .68), OR, b=.01)
            # emitter column facing the opening
            rbox(.1, .34, 2.5, (-.32, 0, .42), 'metal#30353a', r=.03); rbox(.05, .12, 2.3, (-.37, 0, .52), 'glow#4fb8ff*1.8', r=.02)
            for z in (.6, 1.15, 1.7, 2.25, 2.72):
                rbox(.14, .42, .12, (-.32, 0, z), 'chrome', r=.03); [rivet(.016, (-.32, q*.212, z+.06), 'y' if q > 0 else '-y') for q in sides()]
            hose([(.42, .2, .3), (.52, .25, .7), (.46, .24, 1.3), (.3, .2, 1.6)], .045, 'rubber', 20, 'steel'); hose([(.42, -.2, .3), (.52, -.25, .7), (.46, -.24, 1.1), (.3, -.2, 1.35)], .035, 'gloss#c04a20', 0, 'steel')
            lathe([(.08, 0), (.08, .05), (.05, .08), (.045, .16), (0, .19)], (-.06, 0, 3.1), 'glow#ff7a20*1.6', 16)
    extr([(-.3, 0), (.3, 0), (.18, .1), (-.18, .1)], 2.5, m='metal#565c62', plane='yz', b=.02); box(2.4, .08, .02, (0, 0, .095), 'glow#4fb8ff*1.6', b=0); [box(.08, .5, .06, (x, 0, .03), 'paint#e8c020') for x in (-.9, -.3, .3, .9)]
    # the field: a rippled membrane, hexagon mesh and arcs
    sheet(lambda u, v: ((u-.5)*2.5, .008*math.sin(u*19+v*7), .14+2.72*v), 30, 10, 'glass#6fc8ff', .008)
    r = .155
    for j in range(12):
        for i in range(10):
            x, z = -1.2+i*r*1.732+(j % 2)*r*.866, .28+j*r*1.5
            if abs(x) < 1.12 and z < 2.75:
                d = math.hypot(x/1.2, (z-1.5)/1.5)
                c = 'glow#bff0ff*1.5' if (i*7+j*5) % 11 == 0 else 'glow#5fc0ff*1.0'
                extr(circ(r*.985, 6, start=30), .046, (x, 0, z), c, b=0, holes=[circ(r*(.8 if (i*7+j*5) % 11 == 0 else .9), 6, start=30)])
    for k in range(3):
        z0 = .7+k*.85
        tube([(x, .03*math.sin(x*9+k), z0+.13*math.sin(x*7+k*2)+.05*math.sin(x*23+k)) for x in np.linspace(-1.27, 1.27, 26)], [.008, .014, .006, .014, .008], 'glow#e8fbff*2', 6, 0)


@asset('scifi', 'power-generator-fusion', SB, 'reactor energy colony')
def _():
    thrift(2.6)
    G = 'gunmetal'
    extr(circ(1.75, 6), .14, m=G, plane='xy', b=.05); extr(circ(1.6, 6), .12, (0, 0, .13), 'metal#5a6066', 'xy', b=.03)
    for i in ring(6, 1.35, 30):
        box(.05, 1.3, .02, (.0, 0, .245), 'paint#e8c020', b=.005); [bolt(.04, (.05, y*.5, .245)) for y in sides()]
    lathe([(1.05, .24), (1.05, .3), (.98, .36), (.98, .5), (.8, .58), (.6, .6), (.42, .72), (.3, .78), (0, .78)], m=WP, seg=44); lathe([(1.0, .4), (1.02, .4), (1.02, .46), (1.0, .46)], m='glow#7fe0ff*1.4', seg=44)
    torus(.95, .235, (0, 0, 1.15), WP, seg=44, seg2=16); torus(1.19, .02, (0, 0, 1.15), 'glow#7fe0ff*1.6', seg=48, seg2=7)
    for i in ring(12, .95, 0):
        big = i % 2 == 0
        with at(0, 0, 1.15, (90, 0, 0)):
            lathe([(.24, -.07), (.305, -.07), (.305, .07), (.24, .07)], m=OR if big else 'copper', seg=26)
            if big:
                [bolt(.018, (.307*math.cos(a), .307*math.sin(a), 0), 'z', 'steel') for a in ()]; rbox(.09, .12, .16, (.31, 0, -.08), G, r=.02)
            else:
                [torus(.3, .012, (0, 0, z), 'copper', seg=26, seg2=6) for z in (-.055, -.018, .018, .055)]
    ball(.36, (0, 0, 1.15), 'glow#bdeaff*2', seg=26, rows=16); [torus(.44, .012, (0, 0, 1.15), 'glow#7fc8ff*1.5', rot=r, seg=36, seg2=6) for r in ((70, 20, 0), (20, 60, 0))]
    for k in range(3):
        torus(.55, .024, (0, 0, 1.15), 'chrome', rot=(62, 0, k*60), seg=40, seg2=8)
    lathe([(0, 1.52), (.3, 1.54), (.42, 1.62), (.6, 1.72), (.72, 1.84), (.72, 1.9), (.58, 1.96), (.58, 2.12), (.5, 2.18), (.3, 2.2), (.3, 2.3), (.2, 2.34), (0, 2.34)], m=G, seg=40); lathe([(.585, 1.98), (.62, 1.99), (.62, 2.09), (.585, 2.1)], m=WP, seg=40); [box(.03, .1, .1, (.62*math.cos(a), .62*math.sin(a), 1.99), OR, (0, 0, math.degrees(a))) for a in np.arange(8)*TAU/8]; lathe([(.1, 2.32), (.1, 2.4), (.05, 2.44), (0, 2.44)], m='glow#ff5030*1.7', seg=18)
    for i in ring(3, 1.28, 90):
        extr([(-.28, .24), (.2, .24), (.2, .5), (-.02, 1.05), (-.12, 1.05), (-.2, .6)], .22, m=G, b=.025)
        rbox(.34, .56, .5, (.12, 0, .2), WP, r=.05)
        with wall((.29, 0, .46), 'x'):
            plate(.42, .36, .014, 'metal#30353a', r=.03, screws=.01); plate(.24, .12, .008, 'glow#5aff8a*1.3', y=.07, z=.014, r=.01); [box(.03, .03, .012, (-.09+k*.06, -.08, .014), ('gloss#d03020', 'plastic#c4c8cc')[k % 2]) for k in range(4)]
    for i in ring(3, 0, 30):
        hose([(.45, 0, 2.08), (.95, 0, 2.2), (1.35, 0, 1.75), (1.4, 0, .9), (1.2, 0, .3)], .06, 'rubber', 46, 'steel')
        for y in (-.13, .13):
            tube([(1.2, y, .25), (1.24, y, .55), (1.24, y, .85), (1.12, y, .95)], .03, 'copper', 10, 5)


# ---- office
OF = 'job-simulator life-sim tycoon escape-room-and-hidden-object'


@asset('home', 'office-chair-swivel', OF, 'desk seat furniture')
def _():
    k, c = 'black', 'knit~.4#3a485a'
    for i in ring(5, 0, 90):
        tube([(.02, 0, .125), (.12, 0, .118), (.24, 0, .098), (.325, 0, .082)], [.034, .031, .024, .018], k, 12, 4, flat=1.15); cyl(.007, .05, (.318, 0, .048), 'steel')
        for y in sides():
            lathe([(.0, -.011), (.026, -.011), (.03, -.006), (.03, .006), (.026, .011), (0, .011)], (.334, y*.016, .03), 'rubber', 20, axis='y'); cyl(.012, .025, (.334, y*.016, .03), 'plastic#5a5e64', axis='y')
        tube([(.334+.034*math.cos(a), 0, .03+.034*math.sin(a)) for a in np.linspace(.2, 2.9, 7)], .014, k, 8, 0, flat=.5)
    lathe([(.055, .09), (.055, .15), (.036, .165), (.034, .28), (0, .28)], m=k, seg=24); lathe([(.026, .27), (.026, .42), (0, .42)], m='chrome', seg=20)
    with node('seat', 0, 0, .42):
        rbox(.2, .24, .05, (0, .02, 0), 'gunmetal', r=.015); [rod((s*.1, -.03, .02), (s*.23, -.05, .01), .006, 'steel') for s in sides()]; [rbox(.06, .03, .012, (s*.25, -.05, .005), k, r=.005) for s in sides()]
        rbox(.46, .45, .03, (0, 0, .045), k, r=.014)
        p = rbox(.52, .5, .085, (0, -.005, .065), c, r=.04, n=4, nd=(10, 10, 1))
        move(p, np.c_[p.local*0][:, :3]+np.c_[np.zeros(len(p.local)), np.zeros(len(p.local)), -.022*np.exp(-(p.local[:, 0]/.13)**2-((p.local[:, 1]-.05)/.16)**2)*(p.local[:, 2] > .05)-.03*step(-p.local[:, 1], .14, .27)])
        q = rrect(.5, .48, .05, 6); stitch([(x, y-.005, .108-.03*float(step(np.array([-y]), .14, .27)[0])) for x, y in q], 60, 'cloth#5a6a7c', .0014, True)
        # spine and mesh back
        tube([(0, .1, .03), (0, .24, .035), (0, .325, .1), (0, .335, .3), (0, .31, .5)], [.03, .032, .03, .026, .018], k, 12, 5, flat=1.5)
        B = lambda u, v, o=0.: ((u-.5)*(.49-.09*v**2), .275+.05*math.sin(v*3.4)*1.0-.07*(2*u-1)**2*-1*-1+.05*v+o, .2+.66*v)
        E = [B(u, 0) for u in np.linspace(.04, .96, 8)]+[B(1, v) for v in np.linspace(.04, .96, 10)]+[B(u, 1) for u in np.linspace(.96, .04, 8)]+[B(0, v) for v in np.linspace(.96, .04, 10)]
        tube(E, .013, k, 9, 2, True)
        for i in range(27):
            u = (i+.5)/27; tube([B(u, v) for v in np.linspace(0, 1, 9)], .0024, c, 4, 0)
        for j in range(36):
            v = (j+.5)/36; tube([B(u, v, .002) for u in np.linspace(0, 1, 7)], .0022, c, 4, 0)
        p = rbox(.36, .035, .12, (0, .325, .3), k, r=.015, nd=(6, 1, 1)); move(p, np.c_[p.local[:, 0]*0, -.14*(p.local[:, 0]/.36*2)**2*.4, p.local[:, 0]*0]); rbox(.3, .06, .13, (0, .335, .85), c, (-8, 0, 0), r=.028, n=4); [rod((s*.06, .335, .78), (s*.06, .335, .88), .006, 'steel') for s in sides()]
        for s in sides():
            tube([(s*.16, .02, .05), (s*.27, .02, .05), (s*.3, .02, .09), (s*.3, .025, .22)], .015, k, 12, 5, flat=1.7); rbox(.032, .05, .1, (s*.3, .025, .14), 'gunmetal', r=.01); rbox(.085, .27, .032, (s*.3, -.01, .235), 'rubber', r=.015, n=3); ball(.007, (s*.318, .025, .19), 'steel', seg=8, rows=6)


@asset('home', 'filing-cabinet-steel', OF, 'drawer storage documents')
def _():
    m = 'enamel#7a8680'
    rbox(.47, .62, 1.32, (0, .01, .02), m, r=.012); box(.44, .57, .02, (0, .01, 0), 'black')
    box(.43, .01, 1.26, (0, -.2985, .05), 'black', b=0); [box(.012, .015, 1.29, (s*.225, -.304, .035), m) for s in sides()]
    for i in range(4):
        o = .34 if i == 2 else 0
        with node(f'drawer_{i+1}', 0, -.305-o, .045+i*.316):
            rbox(.43, .022, .306, m=m, r=.006)
            with wall((0, -.011, .153)):
                extr(rrect(.37, .245, .012, 3), .004, m=m, plane='xy', b=.0018)
                extr(rrect(.13, .05, .01, 4, 0, .03), .004, (0, 0, .003), 'chrome', 'xy', b=.001, holes=[rrect(.112, .034, .005, 3, 0, .03)]); box(.112, .034, .0015, (0, .03, .003), 'leaf#f4f0e4', b=0)
                lathe([(.012, 0), (.012, .006), (.009, .008), (0, .008)], (.155, .09, .004), 'chrome', 18); box(.002, .008, .001, (.155, .09, .012), 'black', b=0)
                # cupped pull
                sheet(lambda u, v: ((u-.5)*.13, -.045+.03*math.cos(v*1.6), .004+.026*math.sin(v*1.75)*(1-(2*u-1)**6)), 10, 6, 'chrome', .0025)
            sign(('A-F', 'G-M', 'N-S', 'T-Z')[3-i], .018, (0, -.0162, .174), 'black', t=.0008, bold=5, b=0)
            if i == 2:
                for s in sides():
                    box(.006, .52, .19, (s*.2, .27, .02), m, b=.002); box(.01, .54, .022, (s*.208, .28, .1), 'steel', b=.003)
                box(.4, .52, .006, (0, .27, .018), m, b=0); [rod((s*.17, .015, .245), (s*.17, .52, .245), .0035, 'steel') for s in sides()]
                y = .03
                for k in range(15):
                    c = ('#d8b870', '#c8a860', '#e0c888', '#7f9f86', '#c98a6a')[(k*7) % 5 if k % 5 == 0 else k % 3]
                    lean = rand(-2, 9)
                    with at(0, y, .035, (lean, 0, 0)):
                        w = .335; t0 = -.12+.06*(k % 5)
                        extr([(-w/2, 0), (w/2, 0), (w/2, .212), (t0+.045, .212), (t0+.036, .232), (t0-.036, .232), (t0-.045, .212), (-w/2, .212)], .0018, m='leaf'+c, b=0); [box(w-.02, .0012, .2+rand(0, .012), (rand(-.004, .004), .003+.002*j, .003), 'leaf#f6f3ea', b=0) for j in range(2)]
                        box(.05, .001, .012, (t0, -.0014, .216), 'white', b=0)
                    y += .0205+(.015 if k == 7 else 0)
    with wall((0, -.3, 1.3)):
        pass
    p = [(-.12, .02, 1.34), (.08, .1, 1.34)]
    [box(.23, .31, .004, (-.06+rand(-.01, .01), .02, 1.34+i*.0042), 'leaf'+('#d8b870', '#f6f3ea')[i % 2], (0, 0, rand(-8, 8)), b=0) for i in range(7)]


@asset('home', 'photocopier-machine', OF, 'printer office copy')
def _():
    w, d, g = 'paint#e2e1db', 'plastic#454b52', 'paint#d3d2cc'
    rbox(.64, .64, .8, (0, 0, .05), w, r=.03, n=3); rbox(.6, .6, .05, (0, 0, .02), d, r=.01); [(cyl(.028, .02, (x*.25, y*.25, .028), 'rubber', axis='x', seg=16), box(.05, .05, .02, (x*.25, y*.25, .04), 'steel')) for x in sides() for y in sides()]
    for i in range(3):
        with node(f'tray_{i+1}', 0, -.322, .085+i*.165):
            rbox(.58, .03, .15, m=g, r=.012)
            with wall((0, -.015, .075)):
                plate(.2, .042, .004, d, y=.032, r=.018); sheet(lambda u, v: ((u-.5)*.19, .032+.02*math.cos(v*3.1), .004+.012*math.sin(v*1.6)), 8, 5, d, .003); plate(.035, .05, .003, 'glass#c8dce4', x=.24, r=.005); [box(.012, .004, .001, (.24, -.012+.009*k, .003), 'black', b=0) for k in range(3)]
        sign('A4' if i else 'A3', .022, (-.235, -.3395, .15+i*.165), d, t=.0015, bold=6)
    with wall((.323, -.02, .4), 'x'):
        plate(.44, .5, .008, g, r=.02); vent(.3, .14, 6, d, y=-.15, z=.008); box(.12, .02, .008, (0, .2, .008), d)
    # output slot
    box(.54, .02, .13, (0, -.312, .62), 'black', b=.004); rbox(.5, .22, .014, (0, -.4, .628), g, (-7, 0, 0), r=.006)
    for i in range(6):
        with at(rand(-.004, .004), -.4, .643+i*.0024, (-7, 0, rand(-1.5, 1.5))):
            box(.3, .21, .0015, m='leaf#fbfaf5', b=0)
            if i == 5:
                [box(.24 if k % 4 else .13, .006, .0006, (-.055 if k % 4 == 0 else 0, .08-.016*k, .0015), 'plastic#5a5e64', b=0) for k in range(10)]
    rbox(.68, .66, .1, (0, 0, .85), d, r=.022, n=3); box(.52, .42, .004, (-.03, .06, .9485), 'gloss#16242a', b=0); extr(rrect(.56, .46, .01, 3, -.03, .06), .006, (0, 0, .948), w, 'xy', holes=[rrect(.51, .41, .006, 3, -.03, .06)])
    sign('COPY', .045, (-.17, -.334, .875), 'plastic#dfdfda', t=.003)
    with node('lid', 0, .32, .965, (-36, 0, 0)):
        rbox(.64, .6, .035, (0, -.3, 0), w, r=.014); rbox(.5, .42, .012, (-.03, -.26, -.008), 'white', r=.004); rbox(.46, .5, .075, (-.06, -.28, .03), w, r=.025, n=3); extr([(-.42, .1), (-.12, .1), (-.1, .13), (-.4, .15)], .42, (-.06, 0, 0), g, 'yz', b=.006); box(.3, .02, .02, (-.06, -.525, .073), 'black')
        [box(.02, .03, .05, (s*.22, -.0, -.03), d) for s in sides()]; box(.12, .03, .02, (0, -.605, .006), d, b=.008)
    with at(.15, -.38, .925, (-24, 0, 0)):
        rbox(.4, .16, .04, (-.02, 0, 0), d, r=.014, n=3); extr(rrect(.18, .115, .006, 3, -.1, .0), .004, (0, 0, .04), 'black', 'xy', b=.001); box(.165, .1, .002, (-.1, 0, .0435), 'glow#9fd0f4*.8', b=0); [box(.045, .028, .001, (-.15+(k % 3)*.05, .024-(k//3)*.036, .0455), ('glow#ffffff*.9', 'glow#5a9ae0*.8')[k % 2], b=0) for k in range(6)]
        [box(.018, .013, .005, (.03+(i % 3)*.024, .035-.019*(i//3), .04), g, b=.0025) for i in range(12)]
        lathe([(.016, 0), (.015, .005), (0, .006)], (.135, .02, .04), 'glow#4ae06a*1.2', 20); lathe([(.011, 0), (.01, .005), (0, .006)], (.135, -.025, .04), 'gloss#d8402a', 16); box(.05, .006, .001, (.13, .052, .0405), 'glow#ffc040', b=0)


@asset('home', 'water-cooler-office', OF, 'dispenser bottle')
def _():
    w, d = 'paint#e6e8e8', 'plastic#4a525a'
    rbox(.32, .32, .98, (0, 0, .02), w, r=.03, n=3); rbox(.3, .3, .03, m=d, r=.008)
    with wall((0, -.16, .3)):
        plate(.25, .44, .006, 'paint#d9dcdc', r=.02); box(.09, .014, .008, (0, .17, .006), d)
    with wall((.16, 0, .4), 'x'):
        vent(.2, .5, 12, d)
    # recessed tap bay
    rbox(.27, .03, .3, (0, -.155, .6), d, r=.014); rbox(.24, .016, .24, (0, -.165, .63), 'plastic#30363c', r=.008)
    rbox(.25, .1, .022, (0, -.205, .6), d, r=.009); box(.21, .076, .003, (0, -.207, .6215), 'black', b=0); [box(.004, .076, .004, (-.09+i*.018, -.207, .6225), 'chrome', b=0) for i in range(11)]
    for s, c in zip(sides(), ('#d8402a', '#3f8fd0')):
        rod((s*.055, -.17, .81), (s*.055, -.21, .81), .013, w, seg=14); lathe([(.012, 0), (.013, .008), (.016, .03), (.016, .045), (0, .048)], (s*.055, -.212, .775), w, 16); rbox(.03, .05, .01, (s*.055, -.222, .826), 'gloss'+c, (12, 0, 0), r=.004); lathe([(.007, 0), (.006, .003), (0, .004)], (s*.055, -.1735, .855), 'glow'+c, 12, FACE['-y'])
    sign('HOT', .012, (-.055, -.1745, .835), 'white', t=.001, bold=6); sign('COLD', .012, (.055, -.1745, .835), 'white', t=.001, bold=6)
    lathe([(.15, 0), (.15, .02), (.1, .04), (.075, .045), (.07, .03)], (0, 0, .995), w, 36)
    pr = [(.045, 0), (.05, .05), (.07, .075), (.12, .1), (.134, .125)]+[(.134-.006*(k % 2), .15+.024*k) for k in range(9)]+[(.134, .375), (.125, .405), (.1, .418), (0, .41)]
    lathe(pr, (0, 0, 1.0), 'glass#9fd4f0', 40, soft=70); lathe([(r*.955, z) for r, z in pr if .07 < z < .33]+[(.127, .33), (0, .332)], (0, 0, 1.0), 'liquid#a8dcf4', 32)
    for i in range(12):
        ball(rand(.005, .013), (rand(-.075, .075), rand(-.075, .075), rand(1.12, 1.325)), 'glass#ffffff', seg=8, rows=6)
    with at(.195, -.04, .5):
        lathe([(.034, .3), (.036, .3), (.04, 0), (.036, 0)], m='glass#e8f4f8', seg=22); [lathe([(.026, 0), (.036, .075), (.037, .076), (.034, .076), (.024, .003), (0, .003)][::1], (0, 0, .006+i*.013), 'white', 18) for i in range(14)]; [torus(.041, .004, (0, 0, z), w, seg=22, seg2=6) for z in (.03, .27)]; [box(.04, .02, .02, (-.045+.01, 0, z-.01), w) for z in (.03, .27)]
    lathe([(.026, 0), (.036, .075), (.037, .076), (.034, .076), (.024, .003), (0, .003)], (.055, -.21, .626), 'white', 20)


@asset('home', 'whiteboard-wheeled', OF, 'presentation meeting classroom')
def _():
    c = 'chrome'
    for s in sides():
        rod((s*.96, 0, .12), (s*.96, 0, 1.96), .019, c, seg=16); beam((s*.96, -.33, .105), (s*.96, .33, .105), .045, .035, c); tube([(s*.96, -.2, .11), (s*.96, -.05, .24), (s*.96, 0, .4)], .01, c, 8); [rbox(.05, .02, .04, (s*.96, y*.33, .087), 'black', r=.008) for y in sides()]
        lathe([(.021, 0), (.021, .02), (0, .025)], (s*.96, 0, 1.955), 'black', 16)
        for y in sides():
            cyl(.006, .03, (s*.96, y*.28, .07), 'steel')
            [lathe([(0, -.008), (.026, -.008), (.03, -.004), (.03, .004), (.026, .008), (0, .008)], (s*.96+q*.014, y*.29, .03), 'rubber', 18, axis='x') for q in sides()]; tube([(s*.96, y*.29+.034*math.cos(a), .03+.034*math.sin(a)) for a in np.linspace(.3, 2.8, 6)], .011, 'black', 8, 0); rbox(.02, .035, .008, (s*.96, y*.325, .05), 'gloss#d0302a', r=.003)
        with at(s*.935, 0, 1.36):
            cyl(.03, .05, (0, 0, 0), 'black', axis='x', seg=18); lathe([(.032, 0), (.03, .02), (0, .024)], (s*.045, 0, 0), 'black', 9, FACE['x' if s > 0 else '-x'], flute=(9, .1))
    beam((-.96, 0, .2), (.96, 0, .2), .03, .03, c)
    with node('board', 0, 0, 1.36):
        rbox(1.84, .026, 1.12, (0, 0, -.56), 'gloss#f6f7f7', r=.004)
        extr(rrect(1.88, 1.16, .03, 5), .04, m='metal#b4b9be', b=.008, holes=[rrect(1.8, 1.08, .012, 3)]); [rbox(.06, .046, .06, (x*.915, 0, z*.555-.03), 'black', r=.016) for x in sides() for z in sides()]
        rbox(.9, .075, .012, (0, -.055, -.575), 'metal#b4b9be', r=.004); box(.9, .006, .025, (0, -.092, -.575), 'metal#b4b9be')
        Y = -.0142
        k, r, b, g = 'plastic#1f2328', 'gloss#d0302a', 'gloss#2a5ac0', 'gloss#2a8a4a'
        pen = lambda P, m, q=.0045, n=3: tube([(x+.0015*math.sin(i*2.3), Y, z+.0015*math.cos(i*1.7)) for i, (x, z) in enumerate(P)], q, m, 6, n, flat=.25)
        pen([(-.8, .38), (-.8, -.4), (-.08, -.4)], k, n=0); pen([(-.815, .35), (-.8, .385), (-.785, .35)], k, n=0); pen([(-.11, -.385), (-.075, -.4), (-.11, -.415)], k, n=0)
        [pen([(-.808, -.4+.13*i), (-.792, -.4+.13*i)], k, .003, 0) for i in range(1, 6)]; [pen([(-.8+.12*i, -.408), (-.8+.12*i, -.392)], k, .003, 0) for i in range(1, 6)]
        pen([(-.78, -.34), (-.62, -.2), (-.48, -.24), (-.34, .02), (-.22, .08), (-.1, .32)], r, .006, 5); pen([(-.78, -.3), (-.6, -.3), (-.4, -.16), (-.1, -.1)], b, .005, 5)
        [pen([(x+.014*math.cos(a), z+.014*math.sin(a)) for a in np.linspace(0, TAU, 9)], r, .003, 0) for x, z in ((-.62, -.2), (-.34, .02), (-.1, .32))]
        for i, h in enumerate((.14, .27, .21, .4)):
            x = .12+i*.13
            m = (b, g, 'gloss#e0a020', r)[i]
            pen([(x, -.4), (x, -.4+h), (x+.09, -.4+h), (x+.09, -.4)], m, n=0); [pen([(x+.005, -.39+q*.03), (x+.085, -.375+q*.03)], m, .003, 0) for q in range(int(h/.031)-1)]
        pen([(.06, -.4), (.7, -.4)], k, n=0); sign('Q4 PLAN', .085, (.36, Y, .33), k, t=.004, bold=3, rot=(0, -1.5, 0)); pen([(.13, .3), (.35, .306), (.59, .315)], r, .004)
        for i, t in enumerate(('GROW', 'SHIP', 'LUNCH')):
            z = .2-.075*i
            pen([(.1, z), (.1, z+.035), (.135, z+.035), (.135, z), (.1, z)], k, .003, 0); sign(t, .036, (.25+.01*i, Y, z), k, t=.003, bold=2); pen([(.103, z+.02), (.115, z+.005), (.145, z+.05)], g, .0045, 0) if i != 1 else None
        for i, (x, z, c2) in enumerate(((.72, .36, '#f4e060'), (.74, .2, '#f0a0b8'))):
            with at(x, Y, z, (0, 6-9*i, 0)):
                sheet(lambda u, v: ((u-.5)*.09, -.002-.018*v*v, (.5-v)*.09), 4, 4, 'leaf'+c2, .0006); [box(.06-.02*(q == 2), .001, .003, (0, -.006-.004*q, .02-.018*q), k, (14, 0, 0), b=0) for q in range(3)]
        for x, z in ((.78, .02), (-.02, .42)):
            lathe([(.013, 0), (.012, .008), (0, .009)], (x, Y, z), 'gloss#d0302a', 16, FACE['-y'])
        for i, m in enumerate((r, b, g, k)):
            with at(-.3+i*.14, -.055+.008*(i % 2), -.555, (0, 90, 4*i-6)):
                lathe([(.0075, 0), (.0075, .075), (.006, .078), (0, .078)], m='white', seg=14); lathe([(.0085, .074), (.0085, .118), (.006, .122), (0, .122)], m=m, seg=14)
        rbox(.13, .05, .03, (.32, -.052, -.563), 'cloth#3a3f48', r=.004); rbox(.13, .052, .016, (.32, -.052, -.538), 'plastic#c4c8cc', r=.006)


@asset('home', 'cubicle-desk-workstation', OF, 'computer partition office')
def _():
    p, f, w = 'cloth#7a8a98', 'metal#b4b9be', 'wood#c8a878'
    def panel(a, b, h):
        a, b = np.array(a, float), np.array(b, float)
        L = np.linalg.norm(b-a)
        with at(*((a+b)/2), 0, (0, 0, math.degrees(math.atan2(*(b-a)[::-1])))):
            n = round(L/.75)
            for i in range(n):
                x = -L/2+L*(i+.5)/n
                for y in sides():
                    rbox(L/n-.03, .018, h-.68, (x, y*.02, .62), p, r=.008); rbox(L/n-.03, .018, .48, (x, y*.02, .11), p, r=.008)
            rbox(L+.03, .062, .03, (0, 0, h-.02), f, r=.01); rbox(L, .05, .022, (0, 0, .592), f, r=.006); rbox(L, .055, .1, (0, 0, 0), 'plastic#5a5e64', r=.01); [rbox(.03, .056, h, (s*L/2, 0, 0), f, r=.01) for s in sides()]
    panel((-.93, .75), (.93, .75), 1.32); panel((-.93, .75), (-.93, -.75), 1.32)
    o = [(-.9, -.72), (-.36, -.72), (-.36, -.05), (-.3, .03), (-.22, .07), (.9, .07), (.9, .72), (-.9, .72)]
    extr(o, .032, (0, 0, .715), w, 'xy', b=.008); [rod((x, y, 0), (x, y, .715), .025, f, seg=14) for x, y in ((-.42, -.66), (-.84, -.66))]; [cyl(.032, .015, (x, y, 0), 'black') for x, y in ((-.42, -.66), (-.84, -.66))]
    # pedestal
    rbox(.42, .55, .66, (.66, .4, .03), 'enamel#9aa0a4', r=.01)
    for i, (z, h) in enumerate(((.06, .29), (.365, .14), (.52, .14))):
        with node(f'drawer_{i+1}', .66, .12, z):
            rbox(.39, .02, h, m='enamel#aab0b4', r=.006); pull(.13, .0055, (0, -.01, h*.68)); 
    cyl(.009, .01, (.82, .105, .64), 'chrome', axis='y')
    # monitor
    with at(-.08, .5, .747, (0, 0, 4)):
        rbox(.24, .18, .012, m='black', r=.005); tube([(0, .05, .01), (0, .06, .12), (0, .04, .22)], [.03, .022, .02], 'black', 12, 4)
        with at(0, 0, .13, (-4, 0, 0)):
            rbox(.62, .035, .37, m='black', r=.012, n=2); rbox(.36, .04, .22, (0, .025, .07), 'black', r=.018)
            Y = -.0185
            box(.595, .002, .335, (0, Y, .022), 'glow#dfe8f0*.8', b=0); box(.595, .001, .022, (0, Y-.0012, .335), 'glow#2f5a90*.8', b=0); box(.12, .001, .31, (-.237, Y-.0012, .022), 'glow#33414f*.7', b=0); [box(.08, .001, .008, (-.237, Y-.002, .3-.03*i), 'glow#a8b8c8*.7', b=0) for i in range(8)]
            for i, h in enumerate((.06, .1, .08, .13, .16, .12, .19)):
                box(.026, .001, h, (-.12+i*.04, Y-.0012, .05), 'glow'+('#3f8fd0', '#e07a30')[i == 6]+'*.8', b=0)
            [box(.1, .001, .007, (.215, Y-.0012, .29-.022*i), 'glow#8090a0*.6', b=0) for i in range(10)]; ball(.003, (.27, Y, .012), 'glow#5aff8a*1.5', seg=8, rows=6)
    rbox(.44, .145, .016, (-.08, .23, .748), 'plastic#30343a', r=.006)
    for j in range(5):
        n = 14 if j else 1
        for i in range(n):
            box(.0245 if j else .15, .0205, .007, (-.08+((i-6.5)*.029 if j else 0), .176+j*.0265, .763), 'plastic#d4d6d4', b=.003)
    extr(rrect(.22, .19, .02, 4, .3, .22), .003, (0, 0, .747), 'rubber#26303a', 'xy'); p0 = ball(.033, (.3, .22, .752), 'plastic#30343a', s=(.85, 1.35, .75), lo=0, seg=22); box(.002, .04, .004, (.3, .195, .774), 'black'); cyl(.006, .006, (.3, .207, .776), 'gloss#3f8fd0', axis='x')
    tube([(.3, .265, .755), (.28, .4, .752), (.1, .55, .752), (-.02, .58, .755)], .0022, 'black', 5, 5)
    # lamp
    with at(.72, .5, .747):
        lathe([(0, 0), (.075, 0), (.078, .008), (.07, .018), (.015, .022), (0, .022)], m='gloss#c03a2a', seg=28); P = [(0, 0, .02), (.05, .04, .22), (-.1, -.08, .4)]
        [rod(P[0], P[1], .007, 'chrome'), rod(P[1], P[2], .007, 'chrome')]; [ball(.013, q, 'black', seg=12, rows=8) for q in P[1:]]
        with at(-.115, -.095, .385, (25, 25, 0)):
            lathe([(.02, .06), (.03, .05), (.062, -.03), (.06, -.033), (.027, .045), (0, .05)][::-1], m='gloss#c03a2a', seg=26); ball(.026, (0, 0, -.005), 'glow#fff0c8*1.5', seg=14, rows=10)
    # paper, notes and mug
    with at(-.64, -.32, .747):
        box(.25, .34, .02, m='plastic#30343a', b=.003); [box(.21, .297, .0016, (rand(-.006, .006), rand(-.006, .006), .02+i*.0018), 'leaf#f8f6ee', (0, 0, rand(-4, 4)), b=0) for i in range(9)]; [box(.15-.04*(k % 4 == 3), .003, .0004, (0, .11-.016*k, .0368), 'plastic#5a5e64', b=0) for k in range(14)]
        with at(.05, -.04, .043, (0, 90, 60)):
            lathe([(.004, 0), (.004, .11), (.001, .125), (0, .125)], m='gloss#2a5ac0', seg=10)
    with at(.46, .56, .747):
        cup(.038, .092, .004, m='gloss#d8a030'); cyl(.034, .002, (0, 0, .078), 'liquid#3a2012'); tube([(.036, 0, .075), (.066, 0, .07), (.066, 0, .03), (.036, 0, .022)], .0055, 'gloss#d8a030', 8)
    for i in range(8):
        x, z = -.8+.2*i+rand(-.03, .03), rand(1.0, 1.2)
        if -.45 < x < .3:
            z = 1.27+.0*i-.02
            continue
        with at(x, .715, z, (0, rand(-7, 7), 0)):
            sheet(lambda u, v: ((u-.5)*.08, -.002-.012*v*v, (.5-v)*.08), 3, 3, 'leaf'+pick('#f4e060', '#f0a0b8', '#a0e0a8', '#9fd0f0'), .0006)
    with at(.62, .715, 1.0):
        box(.22, .003, .16, m='leaf#f8f6ee', b=0); box(.2, .002, .09, (0, -.002, .06), 'paint#5a9ac8', b=0); extr([(-.1, .0), (-.03, .05), (.02, .02), (.06, .045), (.1, 0)], .002, (0, -.0035, .06), 'paint#3f6a4a', b=0); ball(.005, (0, -.004, .152), 'gloss#d0302a', seg=10, rows=7)
    rod((-.905, -.2, 1.25), (-.86, -.2, 1.25), .006, 'chrome'); 
    with at(-.875, -.2, 0):
        sheet(lambda u, v: (.0+.012*math.sin(u*14)*v, (u-.5)*(.1+.26*v), 1.245-.5*v), 14, 8, 'cloth#3a4a5e', .012)


@asset('home', 'briefcase-leather-open', OF+' stealth-action', 'money documents spy')
def _():
    l, g, c = 'plastic#5a3018', 'brass', 'cloth#c0a070'
    def shell(h, y0=0, m=l):
        extr(rrect(.46, .33, .03, 5, 0, y0), h, m=m, plane='xy', b=.007, holes=()) if False else None
        o = rrect(.46, .33, .03, 5, 0, y0); extr(o, .008, m=m, plane='xy', b=.004); extr(o, h-.004, (0, 0, .004), m, 'xy', b=.003, holes=[inset(o, .01)])
        q = inset(o, -.0006); stitch([(x, y, h-.008) for x, y in q], 110, 'cloth#d8c08a', .0007, True); stitch([(x, y, .012) for x, y in q], 110, 'cloth#d8c08a', .0007, True)
    shell(.082); extr(rrect(.436, .306, .02, 4), .003, (0, 0, .008), c, 'xy'); extr(rrect(.44, .31, .021, 5), .004, (0, 0, .079), g, 'xy', b=.0015, holes=[rrect(.434, .304, .019, 5)])
    for x in sides():
        for y in sides():
            ball(.034, (x*.202, y*.137, .034), 'plastic#3c1f10', s=(1, 1, .95), seg=16, rows=10, hi=0) if False else None
            extr(np.vstack([arc(.033, 0, 90, 7), arc(.029, 90, 0, 7)]), .04, (x*.2, y*.135, -.0005), 'plastic#3c1f10', 'xy', b=.001) if x*y > 0 and x > 0 else None
    with node('lid', 0, .167, .084, (-106, 0, 0)):
        with at(0, -.167, .058, (180, 0, 0)):
            shell(.058); extr(rrect(.436, .306, .02, 4), .003, (0, 0, .008), c, 'xy')
            # document pocket, straps and pens
            sheet(lambda u, v: ((u-.5)*.4, -.13+.13*v, .013+.016*math.sin(u*math.pi)**.4*(.4+.6*v)), 14, 5, 'plastic#6b3c20', .004); sheet(lambda u, v: ((u-.5)*.4, -.13+.2*v, .012+.01*math.sin(u*math.pi)**.4), 10, 5, c, .003); stitch([(x*.4, .002, .034) for x in np.linspace(-.46, .46, 5)], 34, 'cloth#d8c08a', .0008)
            [box(.2, .15, .0012, (-.06+.05*i, .02+.012*i, .0135+.0016*i), 'leaf#f8f6ee', (0, 0, 3-4*i), b=0) for i in range(3)]
            for i in range(2):
                with at(.13+i*.018, .075, .02, (90, 0, 0)):
                    lathe([(0, 0), (.0015, .004), (.0045, .016), (.005, .1), (.004, .118), (0, .12)], m='gloss#1a1c20', seg=12); cyl(.0053, .004, (0, 0, .055), g); box(.002, .003, .04, (0, .0055, .066), g)
            box(.07, .012, .012, (.14, .03, .012), 'plastic#3c1f10', b=.004)
    # bundles of notes, slightly fanned
    for i in range(4):
        for j in range(2):
            with at(-.158+i*.105, -.074+j*.148, .0115, (0, 0, rand(-1.5, 1.5))):
                for k in range(3):
                    with at(rand(-.001, .001), rand(-.0015, .0015), k*.0195):
                        p = rbox(.094, .138, .0185, m='leaf#dfe6cf', r=.0015, n=1); hue(p, lambda V: .82+.18*(np.sin(V[:, 2]*4000) > 0))
                        box(.0945, .1385, .0008, (0, 0, .0183), 'leaf#7fb07f', b=0); rbox(.03, .1395, .0192, (0, 0, 0), 'leaf#f4ecd0', r=.0015, n=1)
                        if k == 2:
                            extr(rrect(.086, .13, .003, 2), .0004, (0, 0, .0191), 'leaf#4f8a55', 'xy', b=0, holes=[rrect(.08, .124, .002, 2)]); [extr(circ(.014, 18, 0, 0, .017), .0004, (0, y*.045, .0191), 'leaf#4f8a55', 'xy', b=0, holes=[circ(.011, 18, 0, 0, .014)]) for y in sides()]
                            [sign('100', .0095, (x*.0335, y*.056, .0196), 'leaf#3a6a40', (-90, 0, 0), t=.0006, bold=7, b=0) for x, y in ((-1, 1), (1, -1))]
    tube([(-.062, -.17, .048), (-.06, -.196, .048), (-.045, -.213, .048), (.045, -.213, .048), (.06, -.196, .048), (.062, -.17, .048)], [.007, .008, .011, .011, .008, .007], 'plastic#3c1f10', 12, 5); stitch([(-.045, -.214, .0592), (.045, -.214, .0592)], 14, 'cloth#d8c08a', .0007)
    for s in sides():
        torus(.009, .0025, (s*.062, -.172, .048), g, axis='x', seg=18, seg2=7); rbox(.026, .006, .024, (s*.062, -.167, .036), g, r=.002)
        with wall((s*.15, -.165, .058)):
            plate(.044, .034, .004, g, r=.005, screws=.002); rbox(.024, .016, .006, (0, .004, .004), g, r=.003); [cyl(.0042, .004, ((k-1)*.009, -.0095, .004), 'steel', seg=12) for k in range(3)]
        with at(s*.15, -.163, .084, (-25, 0, 0)):
            rbox(.022, .004, .03, m=g, r=.0015)
    [cyl(.004, .07, (s*.14, .168, .084), g, axis='x') for s in sides()]


@asset('home', 'desk-stationery-set', OF, 'pencils stapler scissors tape')
def _():
    extr(rrect(.42, .3, .015, 5), .004, m='rubber#2c5747', plane='xy', b=.0015)
    for i in range(1, 11):
        box(.0008, .27, .0004, (-.2+i*.0365, 0, .0038), 'leaf#7fa896', b=0); i < 8 and box(.385, .0008, .0004, (0, -.145+i*.0365, .0038), 'leaf#7fa896', b=0)
    # mesh pencil cup
    with at(-.13, .075, .004):
        [torus(.041, .0022, (0, 0, z), 'black', seg=32, seg2=7) for z in (.002, .1)]; cyl(.041, .002, (0, 0, 0), 'black', seg=28)
        for s in sides():
            for i in range(20):
                a = i*TAU/20
                tube([(.041*math.cos(a+s*t*1.1), .041*math.sin(a+s*t*1.1), .1*t) for t in np.linspace(0, 1, 6)], .0009, 'black', 4, 0)
    C = ('#f0b820', '#d8402a', '#3f7fc0', '#4a9a4a', '#f0b820', '#8a4aa8')
    for i, c in enumerate(C):
        a = i*TAU/6
        p, q = np.array([-.13+.02*math.cos(a+2.8), .075+.02*math.sin(a+2.8), .008]), np.array([-.13+.036*math.cos(a), .075+.036*math.sin(a), .165+.012*(i % 3)])
        d = (q-p)/np.linalg.norm(q-p)
        rod(tuple(p), tuple(q), .0038, 'gloss'+c, seg=6); rod(tuple(q), tuple(q+d*.013), .0037, 'pine', .0012, 9); rod(tuple(q+d*.0125), tuple(q+d*.018), .00125, 'plastic'+('#2a2a2c' if c == '#f0b820' else c), .0002, 8)
    # stapler
    with at(.1, .062, .004, (0, 0, 22)):
        rbox(.038, .165, .008, m='black', r=.003); rbox(.03, .15, .004, (0, 0, .007), 'rubber', r=.002); rbox(.022, .03, .012, (0, -.066, .008), 'chrome', r=.003)
        with at(0, .072, .018, (6, 0, 0)):
            rbox(.02, .145, .011, (0, -.073, 0), 'chrome', r=.002)
        with at(0, .072, .024, (9, 0, 0)):
            p = rbox(.034, .158, .022, (0, -.072, 0), 'gloss#c83426', r=.0095, n=4, nd=(1, 8, 1)); move(p, np.c_[p.local[:, 0]*-.12*(1-p.local[:, 1]/-.08), p.local[:, 0]*0, -.004*(p.local[:, 1]/.08)**2]); box(.004, .09, .0015, (0, -.07, .0215), 'chrome'); [cyl(.004, .036, (0, y, .006), 'chrome', axis='x') for y in (-.0,)]
        [box(.004, .03, .03, (s*.0175, .062, .006), 'black') for s in sides()]; cyl(.005, .042, (0, .068, .024), 'chrome', axis='x')
    # scissors
    with at(-.055, -.065, .008, (0, 0, 58)):
        for s in sides():
            with at(0, 0, s*.0012, (0, 0, s*11)):
                extr([(-.0065*s, -.012), (.0045*s, -.012), (.0065*s, .012), (.0055*s, .06), (.0002*s, .108), (-.0025*s, .1), (-.0035*s, .02)][::s], .0021, m='steel', plane='xy', b=.0005)
                q = [(s*(.018+.0145*math.cos(a)), -.043+.021*math.sin(a), 0) for a in np.linspace(0, TAU, 14, endpoint=False)]; tube(q, .0052, 'gloss#3f7fc0', 9, 2, True, flat=.8); tube([(s*.001, -.004, 0), (s*.004, -.018, 0), (s*.01, -.028, 0)], [.0045, .006, .0055], 'gloss#3f7fc0', 9, 4, flat=.8)
        lathe([(.0048, 0), (.0044, .002), (0, .0025)], (0, .0, .002), 'chrome', 14)
    # tape dispenser
    with at(.13, -.072, .004, (0, 0, -18)):
        extr(spline([(-.055, 0), (.045, 0), (.05, .012), (.03, .035), (.012, .022), (-.012, .018), (-.036, .028), (-.056, .034), (-.064, .03), (-.062, .012)], 4, True), .034, m='black', plane='yz', b=.005)
        lathe([(.0145, -.0095), (.026, -.0095), (.026, .0095), (.0145, .0095), (.0145, -.0095)], (0, .008, .036), 'wax#e8d9a0', 34, axis='x'); lathe([(.0145, -.0098), (.0125, -.0098), (.0125, .0098), (.0145, .0098)], (0, .008, .036), 'white', 26, axis='x'); cyl(.0121, .022, (0, .008, .036), 'plastic#c4c8cc', axis='x', seg=22); cyl(.004, .036, (0, .008, .036), 'black', axis='x')
        sheet(lambda u, v: ((u-.5)*.019, .0-.063*v, .0605-.027*v+.0*u), 1, 4, 'glass#f0e4b0', .0004); extr(np.vstack([[(-.012, 0), (.012, 0)], [(.012-.024*k/14, .004+.0025*(k % 2)) for k in range(15)]]), .0012, (0, -.0635, .032), 'steel', b=0)
    for i in range(9):
        with at(.0+rand(-.03, .035), .098+rand(-.03, .025), .0045+.0006*i, (0, 0, rand(0, 360))):
            tube([(0, 0, 0), (.02, 0, 0), (.0235, .0035, 0), (.02, .007, 0), (.002, .007, 0), (-.0005, .0045, 0), (.002, .0018, 0), (.0165, .0018, 0)], .00055, ('chrome', 'copper', 'gloss#3f7fc0')[i % 3], 5, 3)
    with at(.17, .11, .004, (0, 0, 12)):
        rbox(.052, .052, .018, m='leaf#f0dc5a', r=.001, n=1); sheet(lambda u, v: ((u-.5)*.052, (.5-v)*.052, .0186+.012*max(0, v-.6)**2*6), 3, 6, 'leaf#f4e060', .0004); [box(.034-.01*(k == 2), .0012, .0004, (0, .012-.009*k, .019), 'plastic#2a4a9a', b=0) for k in range(3)]
    with at(-.16, -.1, .004, (0, 0, 14)):
        rbox(.05, .02, .012, m='white', r=.003); rbox(.03, .0212, .0132, (.011, 0, -.0006), 'paint#3f7fc0', r=.003)


@asset('home', 'safe-vault-combination', OF+' stealth-action', 'money bank heist')
def _():
    thrift(1.3)
    m, d = 'metal#3a4448', 'metal#2c3437'
    o = rrect(.74, .92, .03, 4, 0, .5)
    extr(o, .5, (0, 0, 0), m, b=.012, holes=[rrect(.52, .7, .015, 3, 0, .5)]); box(.72, .03, .9, (0, .245, .05), m); extr(rrect(.6, .78, .02, 4, 0, .5), .03, (0, -.245, 0), 'steel', b=.006, holes=[rrect(.514, .694, .015, 3, 0, .5)])
    [cyl(.045, .05, (x*.29, y*.17, 0), 'black') for x in sides() for y in sides()]
    for s in sides():
        with wall((s*.37, 0, .5), 'x' if s > 0 else '-x'):
            plate(.36, .74, .008, d, r=.03, screws=.013, kind=rivet, sm='metal#565c62')
    box(.515, .42, .012, (0, .01, .5), 'steel'); box(.5, .01, .69, (0, .225, .155), 'velvet#7a2030')
    with node('door', -.355, -.275, .5, (0, 0, -78)):
        with at(.355, -.02, 0):
            extr(rrect(.72, .9, .03, 4), .07, (0, -.03, 0), m, b=.012); extr(rrect(.57, .75, .02, 4), .05, (0, .03, 0), 'steel', b=.008); extr(rrect(.5, .66, .02, 4), .04, (0, .065, 0), 'metal#565c62', b=.01)
            [cyl(.021, .13, (.255, .032, z), 'chrome', axis='x', seg=20) for z in (-.27, -.09, .09, .27)]; [cyl(.021, .1, (x, .032, .37), 'chrome', seg=20, c=True) for x in (-.15, .15)]
            # boltwork behind glass
            with wall((0, .085, 0), 'y'):
                extr(gear(20, .075, .012), .01, m='brass', plane='xy'); extr(gear(14, .045, .009), .01, (.11, .04, 0), 'brass', 'xy'); extr(gear(14, .045, .009), .01, (-.1, -.06, 0), 'steel', 'xy'); [cyl(.012, .016, p, 'steel') for p in ((0, 0, 0), (.11, .04, 0), (-.1, -.06, 0))]; box(.025, .56, .012, (-.19, 0, 0), 'chrome'); [box(.16, .02, .01, (-.11, z, .004), 'chrome') for z in (-.27, -.09, .09, .27)]
            with wall((0, -.065, 0)):
                q = rrect(.6, .78, .03, 5); extr(q, .012, m=d, plane='xy', b=.005, holes=[inset(np.array(q), .022)]); [rivet(.012, (x*.33, y*.42, 0), 'z', 'metal#565c62') for x in (-1, 0, 1) for y in (-1, -.5, .5, 1) if x]
                # dial with graduations
                lathe([(.1, 0), (.1, .012), (.088, .018), (.086, .012), (0, .012)], (0, .14, 0), 'chrome', 44); lathe([(.082, .01), (.08, .026), (.05, .032), (0, .032)], (0, .14, 0), 'black', 44)
                for i in range(50):
                    a = i*TAU/50; L = .013 if i % 5 == 0 else .007
                    rod(((.079-L)*math.cos(a), .14+(.079-L)*math.sin(a), .0275+.002*(L > .01)), (.077*math.cos(a), .14+.077*math.sin(a), .0268), .0009, 'white', seg=4)
                for i in range(10):
                    with at(0, .14, .0292, (0, 0, -i*36)):
                        sign(str(i*10), .0095, (0, .049, .0008), 'white', (-90, 0, 0), t=.001, bold=6, b=0)
                lathe([(.03, .03), (.03, .06), (.026, .066), (0, .066)], (0, .14, 0), 'chrome', 28, flute=(20, .04)); extr([(-.006, .108), (.006, .108), (0, .096)], .004, (0, .14, .014), 'gloss#d03020', 'xy', b=0)
                lathe([(.05, 0), (.05, .01), (.03, .016), (.026, .06), (0, .06)], (0, -.12, 0), 'chrome', 28)
                for i in ring(5, 0, 90):
                    pass
                for i in range(5):
                    a = math.pi/2+i*TAU/5
                    c, s = math.cos(a), math.sin(a)
                    tube([(0, -.12, .055), (.05*c, -.12+.05*s, .06), (.11*c, -.12+.11*s, .055)], [.012, .009, .0095], 'chrome', 12, 4); ball(.017, (.118*c, -.12+.118*s, .055), 'chrome', seg=16, rows=11)
                lathe([(.03, .055), (.03, .068), (.02, .074), (0, .075)], (0, -.12, 0), 'chrome', 24); plate(.2, .055, .004, 'brass', y=.31, r=.008, screws=.004); sign('FORTIS', .024, (0, .298, .005), 'black', (-90, 0, 0), t=.002, bold=8)
    for z in (.2, .8):
        lathe([(.025, 0), (.027, .01), (.027, .13), (.025, .14), (0, .14)], (-.375, -.28, z-.07), 'chrome', 20); ball(.02, (-.375, -.28, z+.075), 'chrome', seg=14, rows=9); ball(.02, (-.375, -.28, z-.075), 'chrome', seg=14, rows=9)
    for j in range(3):
        for i in range(3-j):
            for k in range(2):
                p = hull([(x*(.062-.012*t), y*(.03-.008*t), .035*t) for x in sides() for y in sides() for t in (0, 1)], 'gold', (-.15+i*.075*1.0+j*.0375, -.06+k*.14, .512+j*.0355), (0, 0, 90)); p.soft = 10
    for i in range(3):
        cyl(.03, .0025*8, (.14, -.1+.07*i, .512), 'gold', seg=26); [torus(.03, .0011, (.14, -.1+.07*i, .5135+.0025*q), 'gold', seg=26, seg2=5) for q in range(8)]
    for j in range(4):
        for k in range(4-(j % 2)):
            with at(-.17+j*.112, -.02+rand(-.01, .01), .152+k*.021, (0, 0, 90+rand(-4, 4))):
                rbox(.15, .07, .02, m='leaf#cfdcc0', r=.0015, n=1); box(.151, .0705, .0008, (0, 0, .0197), 'leaf#7fb07f', b=0); rbox(.03, .0715, .0216, m='leaf#f4ecd0', r=.0015, n=1)
    rbox(.16, .1, .06, (.02, .14, .152), 'leather#5a2030', r=.006); box(.02, .004, .02, (.02, .088, .18), 'gold')


@asset('home', 'plant-office-ficus', OF+' walking-sim', 'potted tree indoor')
def _():
    lathe([(0, 0), (.145, 0), (.155, .012), (.195, .33), (.21, .34), (.21, .365), (.198, .37), (.19, .355), (.183, .31), (0, .31)], m='gloss#ecebe5', seg=44); lathe([(0, 0), (.19, 0), (.21, .012), (.21, .02), (.18, .01), (0, .01)], (0, 0, -.012), 'gloss#ecebe5', 40)
    p = lathe([(.186, .3), (.15, .325), (.07, .335), (0, .33)], m='soil', seg=24); rough(p, .008, 24); scatter(16, .16, .026, 'stone#b8ab98', .335, .03, sub=1)
    # braided trunks
    B = 'bark#9a8868'
    for k in range(3):
        a = np.linspace(0, 9.5, 28)
        tube(np.c_[(.021+.004*np.sin(a))*np.cos(a+k*TAU/3), (.021+.004*np.sin(a))*np.sin(a+k*TAU/3), .31+a*.058], [.02, .0165, .015], B, 9, 0)
    T = []
    for i in range(13):
        a, e = i*2.4, rand(.25, 1.25)
        L = rand(.36, .56)
        d = np.array([math.cos(a)*math.cos(e), math.sin(a)*math.cos(e), math.sin(e)])
        q0 = np.array([.015*math.cos(a), .015*math.sin(a), .84+.0*i])
        q1 = q0+d*L*.5+[0, 0, .06]; q2 = q0+d*L+[0, 0, .1]
        tube([tuple(q0), tuple(q1), tuple(q2)], [.0105, .007, .0035], B, 7, 4)
        for j in range(5):
            b = a+(j-2)*.75+rand(-.2, .2)
            s = q1+(q2-q1)*(j/4)
            t = s+np.array([math.cos(b)*.17, math.sin(b)*.17, rand(-.03, .13)])
            tube([tuple(s), tuple((s+t)/2+[0, 0, .025]), tuple(t)], [.004, .003, .0015], B, 5, 2); T.append((s, t))
    V, F, C = [], [], []
    for s, t in T:
        for q in range(15):
            u = rand(.1, 1.08)
            c = s+(t-s)*u+[0, 0, .02*math.sin(u*3)]
            b = q*2.4+rand(-.5, .5)
            o = np.array([math.cos(b), math.sin(b), rand(-.55, .35)]); o /= np.linalg.norm(o)
            L, W = rand(.055, .085), rand(.026, .034)
            sd = np.cross(o, (0, 0, 1)); sd /= np.linalg.norm(sd)
            up = np.cross(sd, o)
            k = len(V)
            for x, w, z in ((.0, .1, 0), (.3, .85, .05), (.6, .8, .02), (.86, .3, -.12), (1.06, .02, -.26)):
                m_ = c+o*(.012+L*x)+up*L*z
                V += [m_-sd*W*w*.5+up*W*w*.16, m_, m_+sd*W*w*.5+up*W*w*.16]
            for r in range(4):
                n = k+3*r
                F += [(n, n+3, n+4), (n, n+4, n+1), (n+1, n+4, n+5), (n+1, n+5, n+2)]
            g = np.clip(rand(0, .6)+.5*(c[2]-.85), 0, 1)
            col = lin('#2a5f2c')*(1-g)+lin('#6fae48')*g
            C += [col, col*1.35, col]*5
    emit(V, F, 'leaf#ffffff', soft=70, tint=np.clip(np.array(C), 0, 1))


# ---- frozen and dry places
FZ, DS = WILD+' metroidvania', WILD+' rally-and-off-road'


@asset('nature', 'iceberg-floating', FZ, 'arctic ice ocean')
def _():
    def berg(seed, cuts, sx, sy, up, dn):
        V, F = ico(5)
        g = np.random.default_rng(seed)
        V = V.copy()*1.0
        for d in g.normal(size=(cuts, 3)):
            d[2] = abs(d[2])*.55
            d /= np.linalg.norm(d)
            k = V @ d-g.uniform(.5, .86)
            V -= np.where(k > 0, k, 0)[:, None]*d
        x, y, z = V.T
        peak = np.exp(-((x+.32)**2+(y-.05)**2)*7)*.75+np.exp(-((x-.5)**2+(y+.1)**2)*9)*.25
        h = np.where(z > 0, z*(.42+peak), z)
        h += (h > .05)*.045*waves(V*[1, 1, .3], 9, seed+1)*np.clip(h*3, 0, 1)
        gr = .05*np.abs(waves(V*[1, 1, .15], 11, seed+2))*(z > -.2)
        P = np.c_[x*(1-gr)*sx, y*(1-gr)*sy, np.where(h > 0, h*up, h*dn)]
        P += noise3(P, 1.1, seed+5)*.07
        return P, F
    P, F = berg(11, 20, 3.5, 2.6, 3.1, 1.5)
    p = emit(P, F, 'wax#ffffff', soft=30)
    z = P[:, 2]; n = waves(P*[.6, .6, 1.8], 1.7, 4)
    top = corner_top(P, F)
    C = mix('#4fa9d0', '#cfeefa', np.clip((z+.5)/2.0+.13*n, 0, 1)); band = np.exp(-((z-.62-.12*P[:, 0]+.05*n)/.07)**2)[:, None]
    C = C*(1-band*.6)+lin('#2f8fc4')*band*.6
    C = C+(lin('#12496b')-C)*step(-z, .02, .7)[:, None]
    C = C+(lin('#f6fbff')-C)*(step(top+.12*waves(P, 2.5, 9), .42, .6)*step(z, .2, .5))[:, None]
    p.tint = C
    for i, (x, y, k) in enumerate(((3.2, -2.0, .55), (2.4, -2.7, .32), (-3.2, -1.7, .42), (-2.5, -2.4, .22), (3.6, .6, .25), (-1.2, -2.9, .18))):
        q = rock(2*k, 1.7*k, .9*k, (x, y, -.42*k), 'gem#ffffff', (0, 0, 60*i), sub=3, soft=30); q.tint = mix('#4fa9d0', '#eaf7fd', q.local[:, 2]/(.6*k)-.3)
    R = 4.6
    def sea(u, v):
        r, a = R*u, v*TAU
        x, y = r*math.cos(a), r*math.sin(a)*.8
        return x, y, .05*math.sin(x*2.1+y)+.04*math.sin(y*3.3-x*1.2)+.02*math.sin(x*6+y*5)-(.03 if u > .97 else 0)
    w = sheet(sea, 64, 120, 'liquid#ffffff', 0); q = w.local
    a, rr = np.arctan2(q[:, 1]/2.5, q[:, 0]/3.35), np.hypot(q[:, 0]/3.35, q[:, 1]/2.5); n = waves(q, 2.6, 5); C = mix('#8fe0ea', '#1f6d9c', (rr-.85)/.35)
    for c, e, k in ((1.02, .045, .95), (1.13, .02, .7), (1.22, .012, .45)):
        C = lay(C, '#f4fbff', k*np.exp(-((rr-c-.035*n)/e)**2)*np.clip(.65+.8*waves(q, 5, 7), 0, 1))
    w.tint = C


@asset('nature', 'igloo-snow-block', FZ+' colony-sim', 'arctic shelter house ice')
def _():
    ground(2.75, .16, 'snow', .95, amp=.5, f=3)
    R = 1.55
    rows = 7
    for j in range(rows):
        e, e2 = j*.212+.0, (j+1)*.212-.012
        n = max(5, int(19*math.cos(e+.12)))
        for i in range(n):
            a = (i+(j % 2)*.5)*TAU/n
            if j < 3 and abs(((a+math.pi/2+math.pi) % TAU)-math.pi) < .37:
                continue
            da = TAU/n*.485
            ro = R+rand(-.02, .035)
            q = lambda u, v, w: (lambda r, t, f: (r*math.cos(t)*math.cos(f), r*math.sin(t)*math.cos(f), .06+r*math.sin(f)*1.06))(R-.2+(ro-R+.2)*w, a-da+2*da*u, e+(e2-e)*v)
            p = rbox(1, 1, 1, m='snow', r=.07, n=2, c=True, nd=(4, 3, 1))
            p.V = np.array([q(x+.5, y+.5, z+.5) for x, y, z in p.local]); p.local = p.V.copy()
            rough(p, .013, 7); hue(p, lambda V, k=1-rand(0, .09): mix('#cfe2f0', '#ffffff', np.clip(V[:, 2]*.6+.4, 0, 1))*k)
    p = ball(.36, (0, 0, .05+R*1.02), 'snow', s=(1, 1, .34)); rough(p, .02, 5)
    ball(R-.13, (0, 0, .06), 'gem#8fc0dc', s=(1, 1, 1.05), seg=26, rows=10, lo=0)
    for j in range(4):
        y = -1.36-j*.31
        for i in range(7):
            a0, a1 = math.pi*i/7+.015, math.pi*(i+1)/7-.015
            p = rbox(1, 1, 1, m='snow', r=.08, n=2, c=True, nd=(3, 2, 1)); o = rand(-.015, .03)
            p.V = np.array([(lambda r, t: (r*math.cos(t), y+.146*2*v, .06+r*math.sin(t)*1.12))(.5+(.22+o)*(w+.5), a0+(a1-a0)*(u+.5)) for u, v, w in p.local]); p.F = p.F[:, ::-1]; p.local = p.V.copy(); rough(p, .012, 7); hue(p, lambda V: mix('#cfe2f0', '#ffffff', np.clip(V[:, 2]*.8+.4, 0, 1)))
    extr(np.vstack([[(-.49, .0), (.49, 0)], [(.49*math.cos(t), .55*math.sin(t)) for t in np.linspace(0.05, math.pi-.05, 10)]]), .05, (0, -1.5, .06), 'glow#ff9a40*.35')
    sheet(lambda u, v: ((u-.5)*.9+.02*math.sin(v*7), -2.55+1.1*v, .165+.02*math.sin(u*9)*math.sin(v*11)), 10, 10, 'fur#8a6a4a', .03); fur(.09, (0, -1, .1), lift=.3, n=700)
    # drift, spade, fish line and lantern
    for x, y, k in ((1.5, -.9, .5), (-1.6, .7, .55), (-1.35, -1.1, .4), (.6, 1.6, .6)):
        blob(k, (x, y, .02), 'snow', (1.3, 1, .32), n=.1, sub=3)
    with at(1.0, -1.75, .1, (-12, 14, 20)):
        rod((0, 0, 0), (0, 0, 1.05), .018, 'oak'); tube([(-.07, 0, 1.07), (.07, 0, 1.07)], .016, 'oak', 8, 0); extr([(-.11, -.3), (0, -.34), (.11, -.3), (.12, .02), (-.12, .02)], .012, m='steel', b=.003)
    with at(-.95, -1.9, .1):
        lathe([(0, 0), (.09, 0), (.09, .03), (.07, .04), (0, .04)], m='brass', seg=22); lathe([(.06, .04), (.075, .1), (.06, .17)], m='glass', seg=20, sm=2); lathe([(0, .05), (.02, .07), (.022, .1), (0, .15)], m='glow#ffc04a*1.8', seg=12); lathe([(.08, .17), (.085, .18), (.05, .22), (.03, .24), (0, .25)], m='brass', seg=22); torus(.07, .005, (0, 0, .26), 'brass', axis='y', seg=22, seg2=6); [rod((.078*math.cos(a), .078*math.sin(a), .03), (.078*math.cos(a), .078*math.sin(a), .18), .004, 'brass', seg=6) for a in np.arange(4)*TAU/4+.7]


@asset('nature', 'snowman-classic', FZ+' party-minigames', 'winter carrot scarf')
def _():
    k = 'gloss#1a1b1e'
    for r, z, s in ((.44, .36, 1), (.315, .94, 2), (.225, 1.38, 3)):
        p = blob(r, (0, 0, z), 'snow', (1, 1, .94), n=.022, sub=4, freq=2.4); rough(p, r*.012, 22); hue(p, lambda V: mix('#d3e4f1', '#ffffff', V[:, 2]/r*.7+.55))
    ground(.72, .1, 'snow', amp=.5)
    for i in range(11):
        a = i*2.4; blob(rand(.03, .08), (.55*math.cos(a), .5*math.sin(a), .03), 'snow', (1, 1, .7), n=.12, sub=2)
    # carrot with growth rings
    c = lathe([(0, 0), (.022, .002), (.033, .014)]+[(.033*(1-t)**.75+(.0018 if i % 2 else 0), .02+.25*t) for i, t in enumerate(np.linspace(0, .97, 16))]+[(0, .272)], (0, -.195, 1.375), 'gloss#ec7a1c', 18, (94, 0, 0), soft=70)
    move(c, np.c_[c.local[:, 0]*0+.04*(c.local[:, 2]/.27)**2, c.local[:, 0]*0, c.local[:, 0]*0])
    def coal(p, r):
        rock(r*2, r*1.5, r*1.9, tuple(np.array(p)-[0, 0, r]), k, (0, 0, rand(0, 360)), sub=2, cuts=9, soft=20)
    for s in sides():
        coal((s*.082, -.2, 1.445), .028)
        with at(s*.082, -.205, 1.5, (0, s*12, 0)):
            tube([(-.035, 0, 0), (0, -.004, .012), (.035, 0, 0)], .006, 'bark', 6, 3)
    for i in range(7):
        a = -.66+i*.22; coal((.128*math.sin(a), -.2+.03*abs(a)+.012*(1-abs(a)), 1.318-.05*math.cos(a*1.3)+.02), .0125)
    for z, y in ((.8, -.29), (.94, -.312), (1.07, -.285)):
        lathe([(0, 0), (.03, 0), (.034, .005), (.034, .009), (.026, .012), (.022, .008), (0, .008)], (0, y+.008, z), k, 22, FACE['-y']); [cyl(.004, .004, (x*.008, y-.002, z+q*.008), 'snow', axis='y', seg=8) for x in sides() for q in sides()]
    # knitted scarf: twisted ribs and two fringed ends
    c1, c2 = 'knit#d8302a', 'knit#f6ecd8'
    for q in range(3):
        a = np.linspace(0, TAU, 40, endpoint=False); tube([((.2+.018*math.cos(q*2.1+t*2))*math.cos(t), (.19+.018*math.cos(q*2.1+t*2))*math.sin(t)-.005, 1.19+.03*math.sin(q*2.1+t*2)-.02*math.sin(t)) for t in a], .034, c1, 9, 0, True)
    for x, y, L, tw in ((.09, -.27, .42, .1), (.145, -.24, .33, -.12)):
        f = lambda u, v, o=0: (x+(u-.5)*.105+tw*v*v*.5, y-.075*math.sin(min(1, v*1.6)*1.7)+.006*math.sin(u*25)+o, 1.2-L*v)
        for i in range(6):
            v0, v1 = i/6, (i+1)/6
            sheet(lambda u, v: f(u, v0+(v1-v0)*v), 12, 2, c2 if i in (3, 5) else c1, .02)
        for i in range(8):
            p = np.array(f((i+.5)/8, 1)); tube([tuple(p+[0, 0, .01]), tuple(p+[rand(-.006, .006), -.004, -.03]), tuple(p+[rand(-.01, .01), 0, -.065])], .0055, c1, 5, 2)
    b = p = blob(.05, (.1, -.262, 1.185), c1, (1.1, .8, 1), n=.08, sub=3)
    for s in sides():
        B = 'bark#5d4631'
        P = spline([(s*.27, 0, 1.0), (s*.42, -.03, 1.1), (s*.56, -.07, 1.14), (s*.74, -.06, 1.33)], 5); tube(P, list(np.linspace(.021, .011, len(P))), B, 9, 0)
        for a, b_, r in (((.74, 1.33), (.84, 1.45), .009), ((.74, 1.33), (.89, 1.35), .008), ((.72, 1.3), (.72, 1.44), .007), ((.56, 1.14), (.68, 1.1), .008), ((.68, 1.1), (.74, 1.13), .005)):
            m_ = ((a[0]+b_[0])/2+.01, (a[1]+b_[1])/2+.015); tube([(s*a[0], -.06, a[1]), (s*m_[0], -.065, m_[1]), (s*b_[0], -.05, b_[1])], [r, r*.8, r*.3], B, 7, 3)
        with at(s*.36, -.015, 1.075):
            blob(.03, (0, 0, .015), 'snow', (1.6, .9, .5), n=.1, sub=2)
    with at(.015, .015, 1.545, (-3, 7, 0)):
        h = lathe([(0, .012), (.17, .012), (.24, .004), (.272, .016), (.276, .024), (.268, .028), (.235, .018), (.17, .026), (.158, .05), (.162, .16), (.172, .235), (.168, .25), (.12, .252), (.05, .243), (0, .245)], m='velvet#2a2c33', seg=40, sm=2); rough(h, .005, 9)
        lathe([(.162, .032), (.168, .034), (.168, .078), (.162, .08)], m=c1, seg=36)
        for a in (20, -20):
            leaf(.075, .042, (.16, -.05, .06), 'leaf#2f6a35', (0, -20, -30+a*2), t=.002, n=6)
        [ball(.0105, (.168, -.045+.018*i, .06+.012*(i % 2)), 'gloss#c8142a', seg=12, rows=8) for i in range(3)]
        p = blob(.12, (-.03, .02, .25), 'snow', (1.15, 1, .24), n=.1, sub=3); blob(.05, (-.2, -.12, .03), 'snow', (1.4, 1, .4), n=.1, sub=2)


@asset('nature', 'pine-tree-snowy', FZ, 'winter fir evergreen')
def _():
    pr = spline([(0, 0, -.05), (.02, 0, 1.4), (-.02, .01, 3), (0, 0, 4.35)], 5); tube(pr, list(np.linspace(.17, .02, len(pr))), 'bark#5b4433', 12, 0)
    for i in range(6):
        a = i*TAU/6; tube([(0, 0, .22), (.17*math.cos(a), .17*math.sin(a), .06), (.36*math.cos(a+.2), .36*math.sin(a+.2), -.03)], [.09, .06, .02], 'bark#5b4433', 8, 3)
    SV, SF, K = [], [], []
    lo, hi = lin('#2c5a3a'), lin('#8fbf78')
    L = 17
    for j in range(L):
        t = j/(L-1)
        z, R = .6+3.55*t, 1.42*(1-t)**.9+.12
        n = int(12-6*t)
        for i in range(n):
            a = (i+rand(-.2, .2))*TAU/n+j*1.1
            d, sd = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
            Rr = R*rand(.84, 1.12)
            sag = .26*Rr+.03
            f = lambda u: d*Rr*u+np.array([0, 0, z+.17*Rr-sag*1.25*u**1.3+.13*Rr*u**4])
            tube([f(0), f(.4), f(.92)], [.02*(1-t)+.006, .012*(1-t)+.004, .003], 'bark#5b4433', 4, 2)
            m = max(3, int(5.2*Rr/1.4+1.6)); g = rand(.82, 1.12)
            for q in range(m):
                u = .22+.7*q/(m-1); w = (.34*Rr+.13)*(1-.45*u)
                for s in (-1, 1):
                    K.append((f(u)-d*w*.12, d*.75+sd*s*(1.0-.35*u)-np.array([0, 0, .22+.1*u]), np.array([0, 0, 1])+sd*s*.35, w*1.25, w*.95, (lo+(hi-lo)*(.15+.6*u))*g))
            K.append((f(.72), d-np.array([0, 0, .12]), np.array([0, 0, 1.]), .36*Rr+.12, .24*Rr+.12, (lo+(hi-lo)*.85)*g))
            K.append((f(.2), d-np.array([0, 0, .35]), np.array([0, 0, 1.]), .7*Rr, .42*Rr+.1, lo*.7*g))
            # snow lying along the bough
            if (i*2+j) % 3:
                P = [f(u)+np.array([0, 0, .05]) for u in (.3, .48, .66, .82, .95)]
                b = .062*Rr+.022
                k0 = len(SV)
                for q, (c, r) in enumerate(zip(P, (b*.3, b*rand(.8, 1.2), b*rand(1, 1.4), b*rand(.7, 1.1), b*.25))):
                    off = rand(-.3, .3)*b
                    for h in range(7):
                        x = h/6*math.pi
                        SV.append(c+sd*(off+math.cos(x)*r*1.45*rand(.75, 1.2))+np.array([0, 0, math.sin(x)*r*.8-.02-.05*abs(math.cos(x))**3]))
                for q in range(4):
                    for h in range(6):
                        A = k0+q*7+h; SF += [(A, A+7, A+8), (A, A+8, A+1)]
    C, U, N, Ls, W, T = (np.array(q) for q in zip(*K)); mid = np.c_[np.zeros((len(C), 2)), C[:, 2]-.5]
    out = C-mid; out /= np.linalg.norm(out, axis=1)[:, None]; cards(C, U, N, Ls, W, 'needles#ffffff', np.clip(T, 0, 1), .3, smooth=out+[0, 0, .5])
    [cards([(0, 0, 4.0+.13*k)], [(0, 0, 1)], [(math.cos(k*1.3), math.sin(k*1.3), 0)], .42-.05*k, .3-.04*k, 'needles#ffffff', np.array([hi*.8]), .05) for k in range(3)]
    SF = np.array(SF); SV = np.array(SV); a, b, c = SV[SF].transpose(1, 0, 2)
    if np.cross(b-a, c-a)[:, 2].sum() < 0:
        SF = SF[:, ::-1]
    emit(SV, SF, 'snow', soft=75); blob(.055, (0, 0, 4.42), 'snow', (1, 1, 1.3), n=.12, sub=2)
    ground(1.25, .2, 'snow', amp=.5); [blob(rand(.06, .16), (rand(-.9, .9), rand(-.9, .9), .03), 'snow', (1.2, 1, .5), n=.1, sub=2) for _ in range(8)]


@asset('nature', 'frozen-pond-reeds', FZ, 'winter ice lake')
def _():
    thrift(1.7)
    th = np.linspace(0, TAU, 72, endpoint=False)
    o = np.c_[1.8*np.cos(th)*(1+.13*np.sin(th*3)), 1.4*np.sin(th)*(1+.12*np.cos(th*2+1))]
    # snowy bank as a ring of sections, ice inside
    rng = []
    for k, h in ((1.36, 0), (1.3, .07), (1.2, .15), (1.1, .185), (1.02, .16), (.97, .115), (.94, .1)):
        n = np.array([waves(np.array([[math.cos(a)*2, math.sin(a)*2, k]]), 1.4, 3)[0] for a in th])
        rng.append(np.c_[o*(k+.03*n[:, None]*(k > 1)), h*(1+.35*n)])
    p = loft(rng, 'snow', caps=False, soft=70); a, b, c = p.V[p.F].transpose(1, 0, 2)
    if np.cross(b-a, c-a)[:, 2].sum() < 0:
        p.F = p.F[:, ::-1]
    hue(p, lambda V: mix('#bcd8ea', '#ffffff', V[:, 2]/.16))
    q = extr(o*1.0, .05, (0, 0, .055), 'gem#ffffff', 'xy', b=0); dense(q, .16)
    f = waves(q.local*[1.2, 1.2, 0], 1.5, 4); q.tint = mix('#4f9ec4', '#d6eef8', .55+.45*f)*(1-.0*f[:, None]); extr(o*1.25, .05, m='snow', plane='xy', b=0)
    # fracture web round a skate-sized hole, and drifts
    ctr = np.array([.35, -.1])
    for k in range(9):
        a = k*TAU/9+.2
        p = ctr.copy(); Q = [(*p, .1055)]
        for i in range(6):
            p = p+np.array([math.cos(a), math.sin(a)])*rand(.13, .25); a += rand(-.5, .5)
            if math.hypot(p[0]/1.75, p[1]/1.3) > .93:
                break
            Q.append((*p, .1055))
            if i in (2, 4) and len(Q) > 2:
                b = a+rand(.6, 1.1)*pick(-1, 1); tube([Q[-1], (p[0]+.12*math.cos(b), p[1]+.12*math.sin(b), .1055), (p[0]+.25*math.cos(b+.3), p[1]+.25*math.sin(b+.3), .1055)], [.005, .003, .001], 'snow', 4, 0, flat=.4)
        tube(Q, [.009, .006, .002], 'snow', 5, 0, flat=.4) if len(Q) > 1 else None
    [torus(r, .004, (*ctr, .1055), 'snow', seg=22, seg2=5) for r in (.09, .2)]
    for x, y, s in ((-.6, -.55, .4), (.9, .5, .35), (-.2, .75, .3), (1.15, -.35, .22)):
        blob(s, (x, y, .1), 'snow', (1.5, .8, .1), n=.2, sub=3)
    for i in range(34):
        a = 2.35+rand(-.62, .62)
        x, y, h = 1.76*math.cos(a)+rand(-.24, .24), 1.45*math.sin(a)+rand(-.2, .2), rand(.6, 1.15)
        l = np.array([rand(-.1, .1), rand(-.1, .1), 0]); b = np.array([x, y, .1])
        P = [b, b+l*.3+[0, 0, h*.5], b+l+[0, 0, h]]
        if i % 2:
            tube(P, [.0085, .007, .005], 'straw#a89058', 5, 3); lathe([(0, 0), (.017, .008), (.022, .03), (.022, .12), (.016, .148), (.005, .155), (.004, .21), (0, .215)], tuple(P[2]-[0, 0, .02]), 'fur#5e4024', 9); blob(.02, tuple(P[2]+[0, 0, .13]), 'snow', (1.1, 1.1, .7), n=.1, sub=1)
        else:
            d = np.array([math.cos(i*2.4), math.sin(i*2.4), 0]); s = np.array([-d[1], d[0], 0])
            sheet(lambda u, v: tuple(b+d*(.4*h*v**2.2)+[0, 0, h*.85*(v-.28*v**3)]+s*(u-.5)*.028*(1-v**2)), 1, 6, 'straw#bda468', .002)
    for i, (a, k, m) in enumerate(((3.6, .3, 0), (3.95, .2, 0), (.5, .34, 1), (.85, .22, 0), (5.4, .27, 0), (5.75, .19, 1), (4.7, .16, 0), (1.5, .24, 0))):
        x, y = 1.98*math.cos(a), 1.58*math.sin(a)
        rock(k*1.8, k*1.5, k, (x, y, .05), 'stone#7f868e', (0, 0, i*70), sub=3); blob(k*.7, (x, y, .05+k*.92), 'snow', (1.15, .95, .3), n=.12, sub=2)
    # bare log frozen in the bank
    with at(-1.2, -1.42, .2, (0, 0, 24)):
        p = tube([(-.5, 0, 0), (0, .03, .02), (.5, 0, .0)], [.1, .09, .075], 'bark#5d4a3a', 14, 6); rough(p, .009, 9, .07); [lathe([(0, 0), (r, 0), (r, .004), (0, .004)], (.502, 0, 0), 'wood#b3936a', 14, FACE['x']) for r in (.06,)]; tube([(.1, .02, .05), (.16, .05, .2), (.3, .08, .3)], [.035, .024, .01], 'bark#5d4a3a', 7, 3); blob(.12, (-.1, .02, .1), 'snow', (3, .75, .38), n=.1, sub=3)


@asset('nature', 'cactus-barrel-cluster', DS, 'desert plant succulent')
def _():
    thrift(1.3)
    g = ground(.82, .1, 'sand')
    for x, y, r, c in ((0, .06, .28, 0), (.4, -.12, .19, 1), (-.36, -.12, .17, 1), (.1, -.39, .12, 2), (-.2, -.42, .075, 2)):
        with at(x, y, .03, (rand(-5, 5), rand(-5, 5), 0)):
            n = (20, 16, 15, 12, 11)[min(4, int((.29-r)/.045))]
            pr = spline([(r*.6, 0), (r*.92, r*.3), (r*1.02, r*.85), (r*.86, r*1.4), (r*.45, r*1.68), (r*.12, r*1.64), (0, r*1.6)], 3)
            N = n*6
            a = np.arange(N)*TAU/N
            w = 1-.17*(1-np.abs(np.cos(a*n/2))**.8)
            rg = [np.c_[q*w*np.cos(a), q*w*np.sin(a), np.full(N, z)] for q, z in pr[:-1]]
            p = loft(rg, 'leaf#ffffff', soft=60)
            al = np.arctan2(p.local[:, 1], p.local[:, 0]); rd = np.abs(np.cos(al*n/2))**3
            p.tint = mix('#2c5a30', '#7fa65a', rd*.75+.15+.1*waves(p.local, 9, 3)); p.tint = p.tint+(lin('#cfc46a')-p.tint)*np.clip((p.local[:, 2]/r-1.45)*2, 0, .6)[:, None]
            m = 7 if r > .15 else 5
            for i in range(n):
                b = i*TAU/n
                c_, s_ = math.cos(b), math.sin(b)
                for t in range(m):
                    u = .14+.78*(t+.5*(i % 2)*.6)/m
                    q, z = np.array([np.interp(u, np.linspace(0, 1, len(pr)), pr[:, k]) for k in (0, 1)])
                    e = -.3+1.7*u
                    nn = np.array([c_*math.cos(e), s_*math.cos(e), math.sin(e)]); o = np.array([q*c_, q*s_, z]); tt = np.array([-s_, c_, 0]); up = np.cross(nn, tt)
                    if r > .1:
                        ball(r*.022, tuple(o), 'wax#efe6c4', seg=5, rows=3)
                    for ww, hh, L in ((.9, .5, 1), (-.9, .5, 1), (.9, -.6, .9), (-.9, -.6, .9), (0, .15, 1.5)):
                        d = nn+tt*ww+up*hh; d /= np.linalg.norm(d)
                        V = [o+tt*.004*r/.2, o-tt*.004*r/.2, o+up*.006*r/.2, o+d*L*(.03+.13*r)]
                        emit(V, [(0, 1, 3), (1, 2, 3), (2, 0, 3)], 'wax#e2c98a', soft=80)
            fl = ('#f0a828', '#e8508a', '#f0c030')[c]
            for k in range(1 if c == 2 else 5 if c == 0 else 3):
                b = k*TAU/5+.4
                with at(r*.3*math.cos(b) if c < 2 else 0, r*.3*math.sin(b) if c < 2 else 0, r*1.62, (0, 12, math.degrees(b))):
                    for ly, (nn, tl) in enumerate(((9, 28), (8, 52))):
                        for _ in ring(nn, r*.03, ly*20):
                            leaf(r*.27, r*.1, (0, 0, 0), 'leaf'+fl, (0, -tl, 0), droop=.35, shape=.62, n=4)
                    ball(r*.06, (0, 0, r*.07), 'wax#f6e27a', s=(1, 1, .8), seg=10, rows=6)
    scatter(18, .72, .07, 'stone#b08a60', .04, .3, sub=1); [tuft(12, .13, .008, .03, 'leaf', (x, y, .03), tint=('#a08a4a', '#d8c68a')) for x, y in ((.5, .3), (-.5, .25), (.42, -.42))]


@asset('nature', 'prickly-pear-cactus', DS, 'desert plant opuntia fruit')
def _():
    thrift(1.3)
    ground(.46, .08, 'sand')
    def pad(p, yaw, tilt, s, tip):
        with at(*p, rot=(0, 0, yaw)):
            with at(rot=(0, tilt, 0)):
                V, F = ico(3)
                x, y, z = V.T
                w = .74*(1-.14*z)*(.74+.26*step(z, -1, -.2))
                P = np.c_[x*w*s, y*s*(.15+.05*(1-z)*.5), (z*1.0+.96)*s]
                P += noise3(P, 3.2/s, int(s*1000))*s*.012
                q = emit(P, F, 'leaf#ffffff', soft=70)
                q.tint = mix('#446f3c', '#9dbb78', .45+.3*z+.22*waves(P, 2.4/s, 5)); q.tint = q.tint+(lin('#b87a6a')-q.tint)*np.clip((np.hypot(x, z*.9)-.93)*5, 0, .45)[:, None]
                for i in range(24):
                    b, r = i*2.4, math.sqrt((i+.5)/24)*.9
                    u, v = r*math.cos(b), r*math.sin(b)
                    W = .74*(1-.14*v)*(.74+.26*float(step(np.array([v]), -1, -.2)[0]))
                    yy = s*(.15+.05*(1-v)*.5)*math.sqrt(max(0, 1-u*u-v*v))
                    for k in sides():
                        o = np.array([u*W*s, k*yy, (v+.96)*s])
                        ball(s*.017, tuple(o), 'wax#d8c69a', seg=5, rows=3)
                        for e in range(3):
                            d = np.array([rand(-.7, .7), k, rand(-.4, .8)]); d /= np.linalg.norm(d); t = np.cross(d, (0, 0, 1)); t /= np.linalg.norm(t)
                            emit([o+t*.0022, o-t*.0022, o+[0, 0, .003], o+d*rand(.022, .042)], [(0, 1, 3), (1, 2, 3), (2, 0, 3)], 'wax#efe2b8', soft=80)
                for k in range(tip):
                    b = (k-(tip-1)/2)*.42
                    with at(.7*s*math.sin(b)*.93, 0, s*(.98+.93*math.cos(b)), (0, math.degrees(b)*.9, 0)):
                        lathe([(.008, -.01), (.016, .004), (.025, .03), (.026, .05), (.02, .064), (.012, .06), (0, .056)], m='gloss#b3264e', seg=12, sm=2); [ball(.0022, (.025*math.cos(a), .025*math.sin(a), .02+.012*(j % 3)), 'wax#e6cf9a', seg=5, rows=3) for j, a in enumerate(np.arange(7)*2.4)]
                        if k % 2 == 0 and s < .17:
                            for ly in range(2):
                                for _ in ring(7, .006, ly*25):
                                    leaf(.042, .024, (0, 0, .058), 'leaf#f2c02e', (0, -35-25*ly, 0), droop=.2, shape=.65, n=3)
                            ball(.009, (0, 0, .068), 'wax#d8e08a', seg=8, rows=5)
    for a in (((0, 0, .0), 20, 0, .24, 0), ((.1, .04, .36), 20, 38, .19, 2), ((-.1, -.04, .36), 20, -34, .2, 1), ((0, 0, .42), 100, 6, .18, 0), ((.31, .11, .6), 10, 20, .15, 4), ((-.31, -.11, .61), 40, -16, .16, 4), ((.02, .0, .73), 30, -10, .15, 5), ((-.16, -.05, .68), 80, 10, .13, 3), ((.25, .1, .56), 60, 70, .13, 3)):
        pad(*a)
    thrift(1.3); scatter(12, .4, .06, 'stone#b08a60', .03, .3, sub=1); tuft(12, .12, .007, .03, at_=(-.25, -.15, .03), tint=('#a08a4a', '#d8c68a'))


@asset('nature', 'cattle-skull-desert', DS+' survival-horror', 'bone western cow')
def _():
    g = ground(.66, .1, 'sand', .85); w = '#ffffff'
    with at(0, .06, .25, (40, 0, -12)):
        P = [((0, .13, .1), None, (.105, .09, .08), 0, w), ((0, .08, .115), (0, -.06, .09), .085, .066, w), ((0, -.06, .085), (0, -.3, .035), .062, .04, w), ((-.11, .165, .14), (.11, .165, .14), .038, .038, w), ((0, -.02, .05), (0, -.24, .01), .055, .042, w)]
        for s in sides():
            P += [((s*.075, .1, .15), (s*.115, .0, .125), .03, .026, w), ((s*.115, .0, .12), (s*.085, -.06, .07), .024, .024, w), ((s*.09, -.05, .055), (s*.045, -.2, .02), .024, .016, w), ((s*.03, -.29, .045), (s*.022, -.36, .015), .02, .013, w)]
        C = [((s*.112, .035, .135), None, (.036, .044, .04), 0, w) for s in sides()]+[((s*.024, -.335, .06), (s*.016, -.215, .072), .017, .017, w) for s in sides()]+[((0, -.2, -.055), (0, .05, -.03), .035, .05, w)]
        sdf(P, .018, 66, 'bone', cuts=C); k = S.parts[-1]; rough(k, .0025, 26)
        hue(k, lambda V: (1-.45*(np.abs(waves(V, 13, 3)) < .035))[:, None]*mix('#c7a878', '#fffdf5', V[:, 2]*7+.25+.3*waves(V, 9, 2))); O = np.array([(s*.112, .035, .135) for s in sides()]); N_ = np.array([(s*.02, y, .055) for s in sides() for y in (-.23, -.28, -.33)])
        hue(k, lambda V: 1-.88*np.clip(1.25-np.linalg.norm((V[:, None]-O)/[.036, .044, .04], axis=2).min(1), 0, .25)*4*.95); hue(k, lambda V: 1-.85*(1-step(np.linalg.norm((V[:, None]-N_)/[.017, .034, .022], axis=2).min(1), .8, 1.15)))
        cr = [(0, .2, .175), (.012, .13, .186), (-.008, .06, .168), (.006, -.02, .148), (0, -.1, .125)]; tube(cr, .0022, 'bone#4a3a26', 5, 4)
        for s in sides():
            Q = spline([(s*.13, .165, .14), (s*.24, .165, .135), (s*.36, .11, .16), (s*.43, .03, .245), (s*.42, -.03, .36)], 7)
            r = np.interp(np.linspace(0, 1, len(Q)), [0, .08, .5, .85, 1], [.036, .034, .025, .012, .002])*(1+.04*np.sin(np.arange(len(Q))*2.2))
            h = tube(Q, list(r), 'bone#ffffff', 14, 0); u = np.abs(h.local[:, 0])
            h.tint = mix('#d8c49a', '#3a2c20', (u-.2)/.2+.12*waves(h.local, 30, 3)); torus(.036, .008, (s*.135, .165, .14), 'bone#9a8458', axis='x', seg=18, seg2=6)
            for i in range(6):
                rbox(.017, .021, .03, (s*(.052-.004*i*.6), -.06-i*.0245, -.022+.0035*i), 'bone#e8dcb8', r=.005, n=2)
    for i in range(3):
        with at(.35-.08*i, .32-.02*i, .035, (0, 0, 35+i*7)):
            tube([(-.02, 0, 0), (.06, 0, .07), (.17, .01, .075), (.25, .02, 0)], [.008, .0095, .008, .005], 'bone#e0d2ac', 8, 4, flat=1.5)
    with at(-.4, -.18, .035, (90, 0, 60)):
        lathe([(0, 0), (.02, .005), (.022, .018), (.011, .035), (.009, .1), (.012, .15), (.024, .168), (.02, .185), (0, .18)], m='bone#e0d2ac', seg=14, sm=2)
    scatter(18, .56, .085, 'stone#a8835a', .03, .25, sub=2, ry=.85); [tuft(16, h, .009, .04, at_=(x, y, .02), tint=('#8a743c', '#d8c890'), seg=4) for x, y, h in ((-.38, .24, .24), (.46, -.18, .16), (-.12, .42, .19))]
    # a small lizard sunning itself
    with at(.24, -.33, .066, (0, 0, 60)):
        c = '#a87f4a'
        sdf([((0, .03, .014), (0, -.03, .016), .013, .013, c), ((0, -.04, .018), (0, -.065, .017), .0105, .006, c), ((0, .03, .013), (.03, .1, .008), .009, .003, '#7f5c32'), ((.03, .1, .008), (0, .15, .007), .003, .001, '#7f5c32')]+[q for s in sides() for y in (-.02, .025) for q in (((s*.01, y, .014), (s*.028, y-.008, .014), .005, .004, c), ((s*.028, y-.008, .014), (s*.034, y-.02, .003), .004, .002, c))], .006, 34, 'scale#ffffff'); [ball(.003, (s*.009, -.048, .024), 'black', seg=8, rows=5) for s in sides()]


@asset('nature', 'oasis-palm-pool', DS+' city-builder', 'desert water palm')
def _():
    thrift(1.2)
    o = spline([(2.0*math.cos(a)*(1+.12*math.sin(a*3)), 1.4*math.sin(a)-.2, 0) for a in np.arange(9)*TAU/9], 7, True)[:, :2]
    ctr = np.array([0, -.2])
    # one dune surface that dips to the pool bed
    def land(u, v):
        a = u*TAU
        e = o[int(round(u*len(o))) % len(o)]-ctr
        rim = np.linalg.norm(e); d = e/rim
        out = np.array([3.75*math.cos(a), 3.4*math.sin(a)]); L = np.linalg.norm(out-ctr*0)
        if v < .35:
            q = v/.35; p = ctr+d*rim*q; z = .2-.34*(1-q**2.2)
        else:
            q = (v-.35)/.65; p = (ctr+d*rim)*(1-q)+d*3.7*q; z = .2+.17*math.sin(min(1, q*2.6)*math.pi/2)*(1-q)**.5*(1+.5*math.sin(a*4+1))+.025*math.sin(q*24+3*math.sin(a*3))*(1-q)*q*3
            z = z*(1-q**5)
        return p[0], p[1], z
    p = sheet(land, 70, 30, 'sand#ffffff', 0); z = p.local[:, 2]
    r = np.hypot(p.local[:, 0], p.local[:, 1])
    a, b, c = p.V[p.F].transpose(1, 0, 2)
    if np.cross(b-a, c-a)[:, 2].sum() < 0:
        p.F = p.F[:, ::-1]
    p.tint = mix('#3f7f7a', '#e2c78e', np.where(r > 2.6, 1, (z+.05)/.22)); w = np.exp(-((z-.2)/.05)**2)*(r < 2.6); p.tint = p.tint+(lin('#8a7440')-p.tint)*(.65*w)[:, None]
    q = extr(o*1.005-ctr*.005, .02, (0, 0, .175), 'liquid#49c3c9', 'xy', b=0)
    for k in range(3):
        c = ((.4, -.5), (-.7, .1), (.9, .3))[k]; [torus(r, .009, (*c, .196), 'glass#dffaff', seg=26, seg2=5) for r in (.12+.03*k, .27+.03*k)]
    for i, (x, y, k) in enumerate(((.95, -.75, .15), (.6, -.95, .11), (-1.15, -.45, .14), (-.9, -.75, .1), (.2, .75, .12))):
        t = np.linspace(.22, TAU-.22, 16); extr(np.vstack([[(0, 0)], np.c_[k*np.cos(t+i), k*np.sin(t+i)]]), .008, (x, y, .196), 'leaf#5c9a48', 'xy', b=0)
        if i % 2 == 0:
            for ly in range(3):
                for _ in ring(7, .01, ly*20):
                    leaf(.11-.02*ly, .04, (0, 0, .0), 'leaf#f2b8cc', (0, -18-24*ly, 0), droop=.1, n=3) if False else None
            with at(x, y, .205):
                for ly in range(3):
                    for _ in ring(7, .01, ly*20):
                        leaf(.11-.018*ly, .045, m='leaf'+('#e88aa8', '#f2b0c4', '#fbe0e6')[ly], rot=(0, -16-24*ly, 0), droop=.1, n=3)
                ball(.018, (0, 0, .02), 'wax#f0d040', seg=8, rows=5)
    for i in range(26):
        a = i*TAU/26+rand(-.06, .06)
        e = o[int(round(a/TAU*len(o))) % len(o)]
        if i % 4 == 1:
            tuft(16, rand(.45, .75), .028, .13, at_=(e[0]*1.06, e[1]*1.06, .17), seg=4, tint=('#3f6b2c', '#a4c25c'))
            for j in range(2):
                x, y = e[0]*1.08+rand(-.1, .1), e[1]*1.08+rand(-.1, .1); rod((x, y, .15), (x+.03, y, .95), .009, 'leaf#6f8a3a', seg=5); lathe([(0, 0), (.022, .01), (.022, .13), (0, .14)], (x+.03, y, .9), 'fur#6a4526', 8)
        else:
            k = rand(.16, .42); rock(k, k*.8, k*.62, (e[0]*1.045, e[1]*1.045, .1), 'stone#b79a72', (0, 0, rand(0, 360)), sub=2)
    def palm(x, y, h, l, n=13):
        q = spline([(x, y, .1), (x+l*.25, y, h*.35), (x+l*.8, y-.03, h*.72), (x+l*1.4, y-.1, h)], 6)
        m = 15
        d = np.linspace(0, len(q)-1, m+1)
        P = np.array([[np.interp(k, range(len(q)), q[:, j]) for j in range(3)] for k in d])
        for i in range(m):
            r = np.interp(i/m, [0, .12, 1], [.21, .145, .1])
            a, b = P[i], P[i+1]; e = (b-a)/np.linalg.norm(b-a)
            tube([a-e*.02, a+(b-a)*.8, b+e*.03], [r*.9, r*1.12, r*.86], 'bark#8a6a48', 11, 0, soft=40)
        t = P[-1]
        lathe([(.1, -.14), (.15, -.02), (.12, .12), (.04, .2), (0, .22)], tuple(t), 'fur#7a5a34', 14)
        for i in range(n):
            a = i*2.4; up = .75-.95*(i/n)
            e = np.array([math.cos(a), math.sin(a), 0]); L = rand(1.35, 1.65)
            Q = spline([t+[0, 0, .08], t+e*L*.35+[0, 0, .08+.42*up+.15], t+e*L*.72+[0, 0, .3*up+.05], t+e*L+[0, 0, .3*up-.5]], 4)
            plume(Q, .5, 20, r=(.024, .005), w=.035, sweep=.45, droop=.45, tint=('#3d7030', '#a9c05a'))
        for i in range(4):
            a = i*1.7; blob(.095, tuple(t+[.14*math.cos(a), .14*math.sin(a), -.12]), 'bark#5e3a1e', (1, 1, 1.15), n=.04, sub=2)
        for i in range(5):
            a = i*1.3+.5; e = np.array([math.cos(a), math.sin(a), 0]); plume([t+e*.1, t+e*.24+[0, 0, -.3], t+e*.22+[0, 0, -.85]], .16, 9, r=(.015, .004), tint=('#8a7038', '#b89a58'))
    palm(-2.3, .8, 3.7, .55); palm(2.15, 1.2, 3.1, -.45, 12); palm(-1.6, 1.75, 2.4, .1, 11)
    scatter(12, 3.1, .22, 'stone#b79a72', .2, 2.4, sub=1)


@asset('nature', 'tumbleweed-dry', DS, 'western desert rolling')
def _():
    with node('ball', 0, 0, .33):
        T = []
        for i in range(11):
            z = 1-2*(i+.5)/11; a = i*2.4
            d = np.array([math.sqrt(1-z*z)*math.cos(a), math.sqrt(1-z*z)*math.sin(a), z])
            T.append((d*.015, d, .1, .0075, 0))
        C = ('#8f7040', '#77582f', '#a98a52', '#bfa268')
        while T:
            p, d, L, r, lv = T.pop()
            Q = [p]
            q, e = p, d
            for k in range(3):
                e = e+S.rng.normal(0, .28, 3)
                R = np.linalg.norm(q)
                if R > .22:                 # curl along the outside of the ball
                    e = e-q/R*(e @ q/R)*min(1, (R-.2)/.09)*1.15
                e /= np.linalg.norm(e); q = q+e*L/2.3; Q.append(q)
            w = tube(Q, [r, r*.8, r*.55], 'bark~.3#ffffff', 5 if lv < 2 else 3, 2 if lv < 2 else 0); w.tint = np.tile(lin(C[lv % 4]), (len(w.V), 1))
            if lv < 5:
                for k in range(3 if lv == 0 else 2):
                    f = S.rng.normal(size=3); f -= e*(f @ e); f /= np.linalg.norm(f)
                    g = e*math.cos(.75)+f*math.sin(.75); T.append((Q[-1] if k else Q[2], g, L*.92, r*.62, lv+1))
            else:
                for k in range(2):
                    v = S.rng.normal(size=3)*.012; u = S.rng.normal(size=3); u /= np.linalg.norm(u)
                    emit([q-u*.003, q+u*.003, q+v*2.2+e*.02], [(0, 1, 2), (2, 1, 0)], 'leaf#c4a860', soft=10)


# ---- desserts
DE = FOOD+' tycoon life-sim'


@asset('food', 'ice-cream-sundae', DE, 'dessert cherry chocolate')
def _():
    lathe([(0, 0), (.042, 0), (.043, .002), (.036, .006), (.012, .012), (.007, .02), (.011, .027), (.007, .034), (.012, .044), (.03, .054), (.046, .075), (.056, .1), (.065, .138), (.0665, .14), (.065, .142), (.062, .139), (.053, .101), (.043, .077), (.028, .058), (0, .051)], m='glass#f4fafb', seg=48, flute=(12, .02))
    pr = [(0, .054), (.026, .06), (.041, .078), (.051, .101), (.0575, .124), (0, .126)]
    p = lathe(pr, m='liquid#ffffff', seg=40, sm=2, flute=(12, .02)); z = p.local[:, 2]; p.tint = mix('#c22a4a', '#f6e6c4', (z-.075+.008*np.sin(np.arctan2(p.local[:, 1], p.local[:, 0])*5))/.012); p.tint = p.tint+(lin('#5a2c18')-p.tint)*step(z, .1, .106)[:, None]
    def scoop(x, y, z, c, r=.032):
        V, F = ico(4)
        k = waves(V, 3.2, S.count); n = 1+.035*k+.03*np.abs(waves(V, 9, S.count+1))
        P = V*n[:, None]*r
        low = V[:, 2] < -.45                         # ragged skirt left by the scoop
        P[low, :2] *= (1.16+.1*np.sin(np.arctan2(V[low, 1], V[low, 0])*7+k[low]*3))[:, None]
        P[:, 2] = np.maximum(P[:, 2], -.62*r)
        q = emit(P, F, 'food#ffffff', (x, y, z), soft=70); q.tint = lin(c)*(1+.1*k)[:, None]
        for i in range(7):
            v = S.rng.normal(size=3); v[2] = abs(v[2]); v /= np.linalg.norm(v)
            blob(r*.07, (x+v[0]*r, y+v[1]*r, z+v[2]*r), 'food'+{'#6a3a22': '#2e170c', '#f2a0b4': '#c02a48'}.get(c, '#d8c08a'), n=.25, sub=1)
    scoop(-.028, -.013, .152, '#f7ebca'); scoop(.029, -.012, .152, '#6a3a22'); scoop(0, .028, .156, '#f2a0b4'); scoop(0, -.002, .188, '#f7ebca')
    # poured sauce with runs of different length
    N = 72
    a = np.arange(N)*TAU/N
    run = np.clip(.5+.32*np.sin(a*5+.6)+.3*np.sin(a*3+2)+.12*np.sin(a*11), .12, 1.15)
    R = []
    for t in (0, .12, .3, .5, .7, .86, .96, 1):
        e = math.pi/2-(.42+.72*run)*t*1.25
        k = .0345+.0022*(1-t**6)+.0012*(t > .75)
        R.append(np.c_[k*np.cos(e)*np.cos(a), k*np.cos(e)*np.sin(a)-.002, .188+k*np.sin(e)])
    p = loft(R, 'gloss#30150b', caps=False, soft=80); q = p.V[p.F]
    if np.cross(q[:, 1]-q[:, 0], q[:, 2]-q[:, 0])[:, 2].sum() < 0:
        p.F = p.F[:, ::-1]
    # whipped rosette and cherry
    for k, (r, z) in enumerate(((.0155, .2235), (.011, .23), (.006, .236))):
        lathe([(0, -.004), (r*.8, -.004), (r, 0), (r*.75, .0045), (0, .006)], (0, -.002, z), 'food#fffaf0', 36, sm=3, flute=(8, .13), rot=(0, 0, k*14))
    c = ball(.0098, (0, -.002, .2475), 'gloss#b80f22', s=(1, 1, .92), seg=20, rows=13); move(c, np.c_[c.local[:, :2]*0, -.0028*np.exp(-(np.hypot(c.local[:, 0], c.local[:, 1])/.003)**2)*(c.local[:, 2] > 0)]); tube([(0, -.002, .254), (.003, -.002, .268), (.013, -.003, .279)], [.0007, .0006, .0009], 'leaf#6f8a34', 6)
    with at(.032, .022, .17, (20, 28, 0)):
        t = np.linspace(0, 7*TAU, 100); pipe(.0068, .0045, .105, m='food#d9a45a', seg=20); tube(np.c_[.0069*np.cos(t), .0069*np.sin(t), .002+.101*t/t[-1]], .0009, 'food#7a3d1a', 5, 0)
    with at(-.036, .03, .165, (10, -24, 30)):
        extr(np.vstack([[(0, -.012)], arc(.062, 58, 122, 10)]), .0028, m='food#dca75c', b=.0008)
        for i in range(6):
            for s in sides():
                rod((s*(-.028+.0112*i), -.0016, .018+.03*(i > 9)), (s*(-.028+.0112*i+.016), -.0016, .05), .0005, 'food#a8692c', seg=4) if i < 4 else None
    for i in range(34):
        a, e = i*2.4, rand(.35, 1.2)
        d = np.array([math.cos(a)*math.cos(e), math.sin(a)*math.cos(e), math.sin(e)]); u = np.cross(d, S.rng.normal(size=3)); u /= np.linalg.norm(u); o = np.array([0, -.002, .188])+d*.0375
        rod(tuple(o-u*.0021), tuple(o+u*.0021), .0009, 'gloss'+('#e84a4a', '#4a9ae8', '#f0c83a', '#5ac05a', '#f4f0f0')[i % 5], seg=5)
    with at(.075, -.02, .0035, (0, 0, 20)):
        tube([(0, .075, .002), (0, .0, .004), (0, -.04, .001)], [.003, .0016, .002], 'chrome', 10, 4, flat=.5); p = ball(.011, (0, -.055, .0045), 'chrome', s=(.8, 1.35, .42), lo=-90, hi=0, seg=20)
    extr(rrect(.1, .1, .004, 3, .012, .0), .0014, m='cloth~.12#e9dfe6', plane='xy', b=.0004) if False else None


@asset('food', 'cheesecake-slice-berry', DE, 'dessert cake plate')
def _():
    thrift(1.4)
    lathe([(0, 0), (.05, 0), (.053, .003), (.07, .005), (.095, .013), (.097, .0145), (.095, .0155), (.069, .0085), (.05, .006), (0, .006)], m='ceramic#f4f4f0', seg=48); [torus(r, .0007, (0, 0, z), 'gold', seg=48, seg2=5) for r, z in ((.0955, .0152), (.0675, .0086))]
    with at(0, .05, .006):
        def wedge(R, z0, z1, m, col, amp, n=14, nz=4):
            A = np.linspace(-.37, .37, n)
            o = [(0, 0)]+[(R*u*math.sin(-.37), -R*u*math.cos(.37)) for u in np.linspace(.12, .92, 9)]+[(R*math.sin(t), -R*math.cos(t)) for t in A]+[(R*u*math.sin(.37), -R*u*math.cos(.37)) for u in np.linspace(.92, .12, 9)]
            p = extr(np.array(o)[::-1], z1-z0, (0, 0, z0), m, 'xy', b=.0012); dense(p, .006); rough(p, amp, 260); p.tint = mix(*col, .5+.5*waves(p.local, 320, 5)); return p
        wedge(.112, 0, .0105, 'food#ffffff', ('#7d4a1e', '#d49a55'), .0011); wedge(.11, .0104, .0445, 'food#ffffff', ('#f1ddaa', '#fdf5dc'), .0005)
        # crumb rim on the back
        for i in range(34):
            t = rand(-.36, .36); blob(rand(.0012, .003), (.111*math.sin(t), -.111*math.cos(t), rand(.002, .034)*rand(.3, 1)), 'food#c08544', n=.25, sub=1)
        # glaze with drips over the cut face and rim
        o = np.array([(0, .001)]+[(.1115*math.sin(t), -.1115*math.cos(t)) for t in np.linspace(-.375, .375, 16)]); extr(o, .0042, (0, 0, .0436), 'gem#a80f2c', 'xy', b=.0018)
        for t, L in ((-.31, .017), (-.2, .028), (-.07, .012), (.05, .032), (.18, .02), (.3, .026)):
            x, y = .112*math.sin(t), -.112*math.cos(t); tube([(x*.98, y*.98, .0465), (x*1.005, y*1.005, .044), (x*1.012, y*1.012, .044-L*.5), (x*1.012, y*1.012, .044-L)], [.0035, .0034, .0024, .0036], 'gem#a80f2c', 9, 4)
        for u, L in ((.035, .016), (.07, .024)):
            for s in sides():
                x, y = s*u*math.sin(.37), -u*math.cos(.37); tube([(x, y, .0465), (x+s*.0012, y, .0435), (x+s*.0016, y, .044-L)], [.003, .003, .003], 'gem#a80f2c', 9, 4)
        def straw(p, s, rot):
            with at(*p, rot=rot, s=s):
                q = lathe([(0, -1.25), (.3, -1.1), (.75, -.4), (.95, .2), (.8, .62), (.35, .75), (0, .72)], m='gloss#c4142a', seg=18, sm=3)
                for i in range(34):
                    z = -1.0+1.6*(i+.5)/34; r = np.interp(z, [-1.25, -1.1, -.4, .2, .62], [0, .3, .75, .95, .8]); a = i*2.4; ball(.07, (r*math.cos(a)*1.0, r*math.sin(a)*1.0, z), 'wax#f0d070', s=(.6, .6, 1), seg=5, rows=3)
                for i in range(7):
                    leaf(.75, .32, (0, 0, .73), 'leaf#4a8f35', (0, -12, i*51), droop=.3)
        straw((-.012, -.062, .0575), .0125, (105, 20, 30)); straw((.02, -.088, .056), .0115, (70, -30, -40))
        for x, y, r in ((.013, -.063, .0074), (.0045, -.047, .0068), (-.021, -.089, .0075), (-.006, -.093, .007), (.004, -.079, .0074)):
            b = ball(r, (x, y, .047+r*.9), 'food#2c3563', s=(1, 1, .9), rot=(rand(-25, 25), rand(-25, 25), 0), seg=16, rows=11); torus(r*.36, r*.12, (x, y, .047+r*1.78), 'food#20264a', seg=12, seg2=5)
        for a, k in ((10, 1), (75, .8), (-50, .9)):
            def mint(u, v):
                w = .012*k*math.sin(math.pi*min(1, u*.92+.06))**.75*(1+.09*math.sin(u*38))*(v-.5); return .025*k*u, w, .012*u-.02*u*u+abs(w)*.5+.0009*math.sin(u*30+abs(v-.5)*14)
            sheet(mint, 16, 6, 'leaf#46963a', .0005, (0, -.066, .0605), (0, -22, a))
    with at(.068, -.018, .0165, (0, 5, 12)):
        tube([(0, .062, 0), (0, .02, .003), (0, -.012, .0015), (0, -.028, -.0015)], [.0036, .0024, .0017, .003], 'chrome', 12, 4, flat=.45); sheet(lambda u, v: ((u-.5)*.013, -.026-.018*v, -.0015-.003*math.sin(v*2.2)), 4, 5, 'chrome', .0011)
        [tube([((i-1.5)*.0037, -.042, -.0038), ((i-1.5)*.0037, -.056, -.004), ((i-1.5)*.0034, -.07, .0)], [.0009, .0008, .0004], 'chrome', 6, 3) for i in range(4)]
    for i in range(12):
        blob(rand(.0008, .0022), (.03+rand(-.02, .02), -.052+rand(-.01, .01), .0085), 'food#c08544', n=.25, sub=1)


@asset('food', 'chocolate-box-assorted', DE+' match-3', 'candy gift valentine')
def _():
    thrift(2); red, dk, mk, wh = 'gloss#7d1428', '#371a0d', '#7a4424', '#f2e6cc'
    extr(rrect(.31, .21, .008, 4), .034, m=red, plane='xy', b=.002, holes=[rrect(.3, .2, .005, 3)]); box(.3, .2, .006, m=red, b=0); extr(rrect(.312, .212, .009, 4), .002, (0, 0, .031), 'gold', 'xy', b=.0007, holes=[rrect(.302, .202, .006, 3)])
    # moulded tray
    W, H = .298, .198
    holes = [circ(.0235, 20, -.112+i*.056, -.056+j*.056) for i in range(5) for j in range(3)]
    extr(rrect(W, H, .005, 3), .002, (0, 0, .021), 'gold', 'xy', b=0, holes=holes)
    for i in range(5):
        for j in range(3):
            x, y, k = -.112+i*.056, -.056+j*.056, (i*2+j*3) % 7
            c, d = [('gloss'+a, 'gloss'+b) for a, b in ((dk, wh), (mk, dk), (wh, mk))][(i+j) % 3]
            # pleated paper case
            lathe([(.0, .006), (.0155, .006), (.0225, .024), (.0232, .0238), (.0162, .005), (0, .005)][::-1], (x, y, .001), 'leaf#4b2c1b', 72, flute=(24, .035), soft=30)
            with at(x, y, .008, (0, 0, i*31+j*47)):
                if k == 0:
                    ball(.0165, (0, 0, .012), c, s=(1, 1, .88), seg=24, rows=14); t = np.linspace(.6, 15, 60); tube(np.c_[t*.00078*np.cos(t), t*.00078*np.sin(t), .012+np.sqrt(np.maximum(.0150**2-(t*.00078)**2*.8, 0))*1.0], .001, d, 6, 0)
                elif k == 1:
                    rbox(.027, .027, .019, m=c, r=.004, n=3); [tube([(-.013, -.013+q*.0065, .012), (-.012+q*.001, -.0125+q*.0065, .0195), (.012, -.01+q*.0055, .0197), (.0133, -.009+q*.005, .011)], .00095, d, 6, 4) for q in range(5)]
                elif k == 2:
                    lathe([(0, 0), (.0165, 0), (.0175, .004), (.014, .012), (.007, .021), (.002, .0265), (0, .027)], m=c, seg=48, flute=(8, .13), sm=3); ball(.0018, (0, 0, .027), 'gold', seg=8, rows=5)
                elif k == 3:
                    t = np.linspace(0, TAU, 36, endpoint=False); h = np.c_[16*np.sin(t)**3, 13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t)][::-1]*.00096
                    extr(h, .017, m='gloss#b01c34', plane='xy', b=.006); tube(np.c_[h*.62, np.full(36, .0171)], .0007, 'gold', 5, 0, True)
                elif k == 4:
                    lathe([(0, 0), (.0165, 0), (.017, .003), (.0155, .013), (.012, .0155), (0, .016)], m=c, seg=28); p = blob(.0072, (0, 0, .0185), 'food#ffffff', (1, 1.25, .8), n=.12, sub=3, freq=2.6); hue(p, lambda V: mix('#8a5428', '#dba768', .5+.6*waves(V, 500, 2)))
                elif k == 5:
                    p = ball(.0155, (0, 0, .0125), 'food#3c2013', seg=18, rows=12); rough(p, .0006, 420)
                    for q in range(34):
                        z = 1-1.25*(q+.5)/34; r = math.sqrt(max(0, 1-z*z)); v = np.array([r*math.cos(q*2.4), r*math.sin(q*2.4), z]); blob(.0014, tuple(v*.0157+[0, 0, .0125]), 'food#dba768', n=.3, sub=1)
                else:
                    lathe([(0, 0), (.0165, 0), (.0168, .012), (.0155, .0155), (0, .0165)], m=c, seg=24); leaf(.022, .012, (-.01, 0, .0172), 'gloss'+d[5:], (0, -4, 0), droop=.15, t=.0008, n=6); [leaf(.013, .008, (.0, 0, .0172), 'gold', (0, -8, a), t=.0004) for a in (60, 200)]
    with node('lid', 0, .107, .033, (64, 0, 0)):
        with at(0, .107, 0):
            extr(rrect(.316, .216, .008, 4), .004, m=red, plane='xy', b=.0015); extr(rrect(.316, .216, .008, 4), .02, (0, 0, -.018), red, 'xy', b=.001, holes=[rrect(.311, .211, .006, 3)]); extr(rrect(.306, .206, .005, 3), .001, (0, 0, -.001), 'leaf#ecd9a6', 'xy', b=0)
            [box(.008, .001, .0004, (0, 0, -.0014), 'gold') for _ in ()]; extr(rrect(.27, .17, .01, 4), .0005, (0, 0, -.0016), 'gold', 'xy', b=0, holes=[rrect(.266, .166, .009, 4)])
            with at(0, .0, -.0014, (90, 0, 0)):
                with at(rot=(0, 0, 180)):
                    pass
            for w, L, a, z in ((.032, .2185, 0, .0045), (.032, .3185, 90, .0052)):
                with at(.07 if a == 0 else 0, .03 if a else 0, 0, (0, 0, a)):
                    extr(rrect(w, L, .001, 1), .0012, (0, 0, z-.0008), 'cloth~.12#d8a52c', 'xy', b=0); [box(.0016, L+.0004, .0014, (s*w*.44, 0, z-.0008), 'gold', b=0) for s in sides()]


@asset('food', 'jelly-dessert-wobbly', DE+' physics-puzzle', 'jello pudding gelatin')
def _():
    lathe([(0, 0), (.066, 0), (.069, .003), (.085, .005), (.112, .014), (.114, .0155), (.112, .0165), (.084, .0085), (.066, .006), (0, .006)], m='ceramic#f4f4f0', seg=48); [torus(r, .0008, (0, 0, z), 'gloss#c8506a', seg=48, seg2=5) for r, z in ((.1125, .0163), (.106, .0143))]
    # fluted castle mould with a slight lean, darker where it is thick
    N = 144
    a = np.arange(N)*TAU/N
    R = []
    for r, z, f, n in ((.074, .006, .05, 12), (.077, .011, .06, 12), (.074, .024, .07, 12), (.069, .036, .075, 12), (.0645, .042, .02, 12), (.06, .044, .05, 12), (.0585, .052, .085, 12), (.053, .066, .09, 12), (.048, .071, .03, 12), (.0435, .074, .06, 12), (.0375, .083, .09, 12), (.028, .09, .07, 12), (.018, .0925, .03, 12), (.012, .0905, 0, 12), (.007, .0875, 0, 12)):
        k = r*(1+f*np.abs(np.cos(a*n/2))**.7-f*.5); lean = .05*z*z/.09
        R.append(np.c_[k*np.cos(a)+lean, k*np.sin(a)*.995, np.full(N, z)+.0008*np.sin(a*2+z*60)])
    p = loft(R, 'gem#ffffff', soft=60); q = p.local; p.tint = mix('#7c0418', '#f0364e', q[:, 2]/.09*.75+.3*np.clip((np.hypot(q[:, 0], q[:, 1])-.04)/.03, 0, 1)*(q[:, 2] < .045))
    for i in range(16):
        a_, r, z = i*2.4, rand(.01, .05), rand(.02, .06)
    def swirl(x, y, z, s, n=3):
        for k in range(n):
            r = s*(1-.3*k); lathe([(0, -r*.25), (r*.85, -r*.25), (r, 0), (r*.7, r*.35), (0, r*.45)], (x, y, z+k*s*.5), 'food#fffaf0', 32, sm=3, flute=(7, .15), rot=(0, 0, k*17+x*900))
        lathe([(s*.3, 0), (s*.12, s*.3), (0, s*.5)], (x, y, z+n*s*.5-.3*s), 'food#fffaf0', 12)
    swirl(.0045, 0, .094, .0165)
    c = ball(.0095, (.0045, 0, .1265), 'gloss#b80f22', s=(1, 1, .92), seg=20, rows=13); tube([(.0045, 0, .134), (.008, 0, .15), (.019, .001, .16)], [.0008, .0006, .001], 'leaf#6f8a34', 6)
    for i in ring(6, .093, 30):
        swirl(0, 0, .011, .0092, 2)
        for b in (-1, 1):
            q = ball(.0052, (.0005, b*.0165, .0145), ('gloss#c4142a', 'food#2c3563')[(i+(b > 0)) % 2], seg=12, rows=8)
        leaf(.016, .009, (.004, .002, .017), 'leaf#4a963a', (0, -15, 50), t=.0004)
    for i in range(5):
        a_ = i*TAU/5; leaf(.018, .011, (.0045+.013*math.cos(a_), .013*math.sin(a_), .099), 'leaf#4a963a', (0, -8, math.degrees(a_)), t=.0004, n=5) if i % 2 else None


@asset('food', 'candy-jar-sweets', DE+' match-3', 'sweetshop lollipop')
def _():
    thrift(1.4)
    C = ('#e0243e', '#f09a18', '#3fb452', '#2f8ad8', '#a84ad0', '#f05fa6', '#f2d22e')
    lathe([(0, 0), (.06, 0), (.072, .004), (.079, .014), (.081, .06), (.077, .108), (.066, .128), (.056, .136), (.056, .15), (.0595, .152), (.0595, .156), (.0525, .156), (.0525, .136), (.063, .1255), (.0735, .106), (.0775, .06), (.0755, .016), (.069, .0075), (0, .006)], m='glass#f4fafb', seg=44)
    # stack the sweets against the glass first, where they are seen
    n = 0
    for k in range(9):
        z = .0165+k*.0118; R = (.0655 if k else .058)-(.007 if k > 7 else 0)
        for r, m in ((R, 17), (R-.023, 10), (.018, 5)) if k in (0, 8) else ((R, 17),):
            for i in range(m):
                a = (i+.5*(k % 2))*TAU/m+rand(-.03, .03); c = C[(n*5+k) % 7]; n += 1
                with at(r*math.cos(a), r*math.sin(a), z+rand(-.0015, .0015), (rand(-70, 70), rand(-70, 70), rand(0, 180))):
                    if n % 4 == 0:
                        ball(.0098, m='gloss'+c, s=(1, 1, .62), seg=11, rows=7); torus(.0062, .0012, (0, 0, .0045), 'white', seg=14, seg2=4)
                    elif n % 4 == 2:
                        rbox(.0155, .0115, .0115, m='gem'+c, r=.0035, n=1, c=True)
                    else:
                        ball(.0095, m='gloss'+c, s=(1.22, .85, .85), seg=11, rows=7)
    lathe([(.0, .0), (.058, 0), (.0635, .002), (.0645, .008), (.062, .013), (.05, .0185), (.03, .0235), (.0125, .026), (.0095, .031), (.014, .0375), (.0165, .044), (.013, .051), (0, .0535)], (0, 0, .1555), 'gloss#d2203a', 40); torus(.0605, .0021, (0, 0, .158), 'chrome', seg=40, seg2=7)
    with at(0, -.0815, .066, (4, 0, 0)):
        extr(rrect(.066, .034, .008, 5), .0015, (0, -.0016, 0), 'leaf#f6ead0', b=.0004); extr(rrect(.061, .029, .006, 5), .0008, (0, -.0028, 0), 'gloss#d2203a', b=0, holes=[rrect(.0592, .0272, .0055, 5)]); sign('SWEETS', .0092, (0, -.0028, -.0046), 'gloss#d2203a', t=.0008, bold=9)
    a = np.linspace(-1.35, 1.35, 24); [tube([(q*.0578*math.sin(t), -.0578*math.cos(t), .143) for t in np.linspace(0, math.pi, 22)], .0021, 'cloth~.12#f2e2e6', 6, 0, flat=.5) for q in sides()]; [tube([(0, -.06, .143), (s*.012, -.066, .152), (s*.021, -.064, .146), (s*.011, -.064, .138), (0, -.061, .143)], .0021, 'cloth~.12#f2e2e6', 7, 5, flat=.5) for s in sides()]; [tube([(0, -.061, .143), (s*.006, -.068, .13), (s*.012, -.077, .115)], .002, 'cloth~.12#f2e2e6', 7, 5, flat=.5) for s in sides()]
    for k, (x, y, r, rz) in enumerate(((.118, -.035, .027, 10), (.142, .03, .023, -25))):
        with at(x, y, .0065, (0, 0, rz)):
            tube([(0, r*.7, .0), (.002, .12, -.002)], .0019, 'white', 8, 2)
            lathe([(0, -.0055), (r*.93, -.0055), (r, -.002), (r, .002), (r*.93, .0055), (0, .0055)], m='gloss'+('#e0243e', '#2f8ad8')[k], seg=36)
            for q in range(3):
                T = np.linspace(.12, 1, 26); [tube(np.c_[r*.95*T*np.cos(T*6+q*TAU/3), r*.95*T*np.sin(T*6+q*TAU/3), np.full(26, s*.0053)-s*.0022*(T > .97)], list(np.linspace(.0008, .0026, 26)), 'white', 6, 0, flat=.45) for s in sides()]
    for i, (x, y) in enumerate(((-.115, -.062), (-.085, -.088), (-.045, -.103), (.055, -.105))):
        with at(x, y, .0088, (0, 0, 20+i*50)):
            c = 'gloss'+C[(i*2+1) % 7]; ball(.0088, m=c, s=(1.35, 1, 1), seg=16, rows=10); t = np.linspace(-1, 1, 24); tube(np.c_[.0118*t, .0088*np.sqrt(np.maximum(1-t*t, .02))*np.cos(t*7), .0088*np.sqrt(np.maximum(1-t*t, .02))*np.sin(t*7)], .0009, 'white', 5, 0)
            for s in sides():
                fan = lambda u, v: (s*(.0105+.017*v), (u-.5)*(.004+.021*v), .0022*math.sin(u*28)*v+(.001 if u > .5 else 0)); sheet(fan, 14, 3, 'leaf'+C[(i*2+1) % 7], 0)


@asset('food', 'eclair-chocolate-pair', DE, 'pastry cream french')
def _():
    # paper doily with a pierced rim
    th = np.linspace(0, TAU, 96, endpoint=False); R = lambda k: np.c_[.128*k*np.cos(th), .088*k*np.sin(th)]
    extr(R(1)*(1+.028*np.abs(np.sin(th*16)))[:, None], .0011, m='leaf#fbf7ec', plane='xy', b=0, holes=[circ(.0042, 9, .1155*math.cos(t), .0765*math.sin(t)) for t in np.arange(32)*TAU/32])
    [tube([( .128*k*math.cos(t), .088*k*math.sin(t), .0012) for t in np.linspace(0, TAU, 60, endpoint=False)], .0006, 'leaf#efe8d4', 4, 0, True) for k in (.84, .97)]
    for k in range(2):
        with at(.004*(k*2-1), -.031+k*.062, .001, (0, 0, k*6-3)):
            n = 30; L = 60
            def crust(u, v, g=1.0):
                x = (u*2-1); a = v*TAU
                r = .0205*(1-abs(x)**5.5)**.5*g+1e-4; c = 1+.035*math.cos(a*9)*(1-abs(x)**6)
                y, z = r*c*math.cos(a)*1.12, r*c*math.sin(a)
                return x*.079, y, .0195+(z if z > -.0165 else -.0165-(z+.0165)*-.12)
            p = sheet(crust, 40, 48, 'food#ffffff', 0); P = p.local; z = P[:, 2]
            if (np.einsum('ij,ij->i', p.V[p.F[:, 0]]-p.V.mean(0), np.cross(p.V[p.F[:, 1]]-p.V[p.F[:, 0]], p.V[p.F[:, 2]]-p.V[p.F[:, 0]]))).sum() < 0:
                p.F = p.F[:, ::-1]
            nz = waves(P, 160, 3); p.tint = mix('#e0a656', '#8e4f1c', np.abs(z-.017)/.02*.7+.35*nz); rough(p, .0005, 300)
            # chocolate glaze: a skin over the top with an uneven lower edge
            def ice(u, v):
                x = u*2-1; e = 1.02+.16*math.sin(x*8+k)+.1*math.sin(x*19); a = math.pi/2+(v*2-1)*e
                x2 = x*.94; r = .0205*(1-abs(x2)**5.5)**.5+.0014-.0011*abs(v*2-1)**8
                r *= min(1, (1-abs(x))*14)**.3 if abs(x) > .9 else 1
                return x2*.079, r*math.cos(a)*1.12, .0195+r*math.sin(a)
            p = sheet(ice, 44, 18, 'gloss#2a120a', .0022)
            zz = [((-.066+.0055*i), (.0085 if i % 2 else -.0085), .0195+.0205*math.sqrt(max(.1, (1-abs((-.066+.0055*i)/.079)**5.5)))*.93+.0024) for i in range(25)]
            tube(zz, .0012, 'gloss#f4e6c6' if k else 'gloss#c07a34', 6, 4)
            for i in range(12) if k == 0 else ():
                x, y = rand(-.06, .06), rand(-.009, .009); blob(.0024, (x, y, .0425), 'food#d8a566', (1, 1.3, .7), n=.3, sub=1)
            if k:
                [leaf(.011, .006, (x, .002, .0428), 'gold', (0, -12, x*9000), t=.0003) for x in (-.03, .0, .034)]
            for s in sides():
                for q in range(3):
                    lathe([(0, -.002), (.0095-.0022*q, -.002), (.0105-.0024*q, .001), (.007-.002*q, .004), (0, .005)], (s*(.0765+.0028*q), 0, .018), 'food#fff6e2', 28, FACE['x' if s > 0 else '-x'], sm=2, flute=(7, .15))
    for i in range(12):
        blob(rand(.001, .0025), (rand(-.09, .09), rand(-.062, .062)*.9, .0022), 'food#c88a48', n=.25, sub=1)


@asset('food', 'tiramisu-glass-layered', DE, 'dessert coffee italian')
def _():
    r0 = lambda z: .037+.0062*z/.095
    lathe([(0, 0), (.034, 0), (.038, .002), (.0395, .008), (r0(.05)+.002, .05), (r0(.095)+.002, .095), (r0(.095)+.0012, .0962), (r0(.095), .095), (r0(.05), .05), (r0(.01), .01), (.033, .0065), (0, .006)], m='glass#fff3e6', seg=40)
    z = .0068
    def layer(h, cs, m, wav, amp, fr):
        nonlocal z
        N = 64; a = np.arange(N)*TAU/N
        w0 = wav*np.sin(a*3+z*300)+wav*.6*np.sin(a*7+z*500); R = []
        for t, k in ((0, .2), (0, .985), (.25, .992), (.5, .992), (.75, .992), (1, .985), (1, .2)):
            R.append(np.c_[r0(z+h*t)*k*np.cos(a), r0(z+h*t)*k*np.sin(a), z+h*t+w0*(t > .5)*(k > .5)])
        p = loft(R, m, soft=60); p.tint = mix(*cs, .5+.6*waves(p.local, fr, 3)); rough(p, amp, 330); z += h
    for i in range(3):
        layer(.0125, ('#4a2612', '#b9793c'), 'food#ffffff', .0008, .0007, 300); layer(.0125, ('#f0dfb8', '#fffaec'), 'food#ffffff', .0006, .0002, 90)
    p = lathe([(0, .0075), (.012, .0078), (.024, .006), (.034, .0028), (.0405, 0), (0, -.001)][::-1], (0, 0, z-.001), 'food#4a2614', 40, sm=2); rough(p, .0009, 330, .004); hue(p, lambda V: .65+.5*np.clip(waves(V, 420, 6), -.4, 1))
    for i in range(3):
        a = i*2.1+.4
        with at(.0135*math.cos(a), .0135*math.sin(a), z+.0085, (18*math.sin(a), 14, i*70)):
            p = ball(.0043, m='gloss#2b140a', s=(1, 1.4, .72), seg=16, rows=11); tube([(0, -.0056, .0024), (.0004, -.002, .0031), (-.0004, .002, .0031), (0, .0056, .0024)], .00045, 'black', 5, 4, flat=.5)
    for a, k in ((20, 1), (150, .85), (265, .7)):
        def mint(u, v):
            w = .013*k*math.sin(math.pi*min(1, u*.92+.06))**.75*(1+.09*math.sin(u*38))*(v-.5); return .025*k*u, w, .015*u-.018*u*u+abs(w)*.5+.0009*math.sin(u*30+abs(v-.5)*14)
        sheet(mint, 16, 6, 'leaf#46963a', .0005, (0, 0, z+.0065), (0, -16, a))
    for q in range(3):
        t = np.linspace(0, 5, 14); tube(np.c_[-.008+.0032*np.cos(t), .016+.0032*np.sin(t), z+.006+.0011*t], .0009, 'gloss#3a1c0e', 6, 0, flat=2.2) if q == 0 else None
    with at(.074, 0, .003, (0, 0, 15)):
        tube([(0, .075, .001), (0, .02, .004), (0, -.018, .0025), (0, -.032, .0015)], [.0036, .0026, .0015, .002], 'chrome', 12, 5, flat=.45); ball(.0125, (0, -.0455, .0065), 'chrome', s=(.78, 1.28, .5), lo=-90, hi=-2, seg=26); sheet(lambda u, v: ((u-.5)*.0185*math.sin(math.pi*(.12+.76*v)), -.031-.029*v, .0062-.0035*math.sin(math.pi*v)*math.sin(math.pi*u)), 8, 8, 'chrome', 0)
    lathe([(0, 0), (.062, 0), (.064, .0012), (.062, .0024), (0, .0024)], (0, 0, -.0022), 'food#6a4426', 36) if False else None
    for i in range(9):
        a = rand(-.6, 1.2); blob(rand(.0008, .0018), (.055*math.cos(a)+rand(0, .02), -.04+.03*math.sin(a), .0008), 'food#4a2614', n=.3, sub=1)


@asset('food', 'cookies-milk-plate', DE, 'chocolate chip snack')
def _():
    thrift(1.5)
    lathe([(0, 0), (.058, 0), (.061, .003), (.076, .005), (.103, .0145), (.1045, .016), (.1025, .017), (.075, .0085), (.057, .006), (0, .006)], m='ceramic#5f92bc', seg=48); [torus(r, w, (0, 0, z), 'ceramic#eef2f4', seg=48, seg2=5) for r, z, w in ((.1025, .0168, .0011), (.094, .0138, .0006))]
    def cookie(r, bite=False):
        V, F = ico(4)
        n = waves(V, 2.2, S.count); f = waves(V, 7, S.count+1)
        P = np.c_[V[:, :2]*(1+.05*n+.02*f)[:, None], np.sign(V[:, 2])*np.abs(V[:, 2])**.75*(.2+.03*f)]
        crack = np.exp(-(waves(np.c_[V[:, :2]*2.2, V[:, 2]*0], 1.6, S.count+2)/.05)**2)
        P[:, 2] -= .055*crack*(V[:, 2] > 0); P[:, 2] = np.maximum(P[:, 2], -.13)
        if bite:
            for c, q in (((1.02, .1), .3), ((.94, -.34), .27), ((.9, .48), .25)):
                d = P[:, :2]-c; L = np.linalg.norm(d, axis=1); k = L < q; P[k, :2] = np.array(c)+d[k]/np.maximum(L[k], 1e-6)[:, None]*q
        p = emit(P*r, F, 'food#ffffff', soft=60); e = np.hypot(V[:, 0], V[:, 1])
        p.tint = mix('#d9a35a', '#98591f', step(e, .55, 1)*.8+.3*f)*(1-.35*crack)[:, None]
        for k in range(12):
            a, q = k*2.4+n[0]*3, .84*math.sqrt((k+.6)/12)
            if bite and q*math.cos(a) > .5:
                continue
            with at(r*q*math.cos(a), r*q*math.sin(a), r*.165*(1-.3*q), (rand(-25, 25), rand(-25, 25), rand(0, 90))):
                lathe([(0, -.003), (.0042, -.0022), (.0048, 0), (.003, .0026), (.0006, .0046), (0, .0048)], m='gloss#2c1409', seg=10)
    for i, (x, y, z, a, b, bt) in enumerate(((-.034, .024, .011, 0, 0, 0), (.038, .02, .0115, 3, 0, 0), (.0, -.038, .0115, -2, 3, 0), (.008, .004, .024, 9, 4, 0), (-.012, .01, .0375, -5, 5, 0), (.062, -.045, .021, 38, -28, 1))):
        with at(x, y, z, (a, b, i*70 if not bt else -60)):
            cookie(.037, bt)
    with at(.15, .03, 0):
        lathe([(0, 0), (.026, 0), (.029, .002), (.03, .01), (.0355, .115), (.0348, .1165), (.0338, .115), (.0284, .012), (.026, .009), (0, .008)], m='glass#f4fafb', seg=36); lathe([(0, .0085), (.026, .0092), (.0282, .012), (.0328, .095), (.0333, .0965), (.03, .0955), (0, .0955)], m='liquid#fcfaf4', seg=34)
        [ball(q, (.026*math.cos(a), .026*math.sin(a), .0957), 'liquid#ffffff', s=(1, 1, .5), seg=9, rows=5) for a, q in ((.4, .002), (.6, .0014), (3.4, .0018), (3.7, .0012), (5, .0016))]
        with at(-.008, 0, .02, (0, 11, 0)):
            pipe(.0032, .0026, .155, m='white', seg=14); t = np.linspace(0, 9*TAU, 90); tube(np.c_[.0032*np.cos(t), .0032*np.sin(t), .155*t/t[-1]], .0009, 'gloss#d02a34', 4, 0, flat=.5)
    for i in range(18):
        a = rand(3.6, 5.6); blob(rand(.001, .0032), (.02+rand(.108, .135)*math.cos(a), rand(.108, .135)*math.sin(a), .0013), 'food#c08a4a', n=.25, sub=1)
    with at(-.045, -.128, .0015, (0, 0, 20)):
        lathe([(0, 0), (.0045, .0005), (.0048, .002), (.0006, .0066), (0, .0066)], m='gloss#2c1409', seg=12)


@asset('food', 'candy-cane-gumdrops', DE+' match-3 endless-runner', 'christmas sweets peppermint')
def _():
    def cane(r=.0098):
        q = spline([(0, 0, 0), (0, 0, .07), (0, 0, .135), (.006, 0, .166), (.03, 0, .184), (.054, 0, .167), (.059, 0, .142)], 8)
        d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]; M = 130; t = np.linspace(0, d[-1], M); P = np.stack([np.interp(t, d, q[:, i]) for i in range(3)], 1)
        T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; n = np.array([0, 1., 0]); W = np.cross(T, n); sc = np.array([.02, .55, 1.1, 1.6, 2.08, 2.12, 2.65, 3.18, 3.22, 3.53, 3.57, 4.1, 4.58, 4.62, 4.93, 4.97, 5.4, 5.85, 6.26]); N = len(sc); a = sc[None]+t[:, None]*150
        cap = np.minimum(1, np.sqrt(np.clip(np.minimum(t, d[-1]-t)/.006, .02, 1))); ph = np.tile(sc, (M, 1))
        s = ph % TAU
        red = (s < 2.1); thin = ((s > 3.2) & (s < 3.55)) | ((s > 4.6) & (s < 4.95))
        rr = r*cap[:, None]*(1+.035*np.cos(ph)); V = P[:, None]+rr[..., None]*(np.cos(a)[..., None]*n+np.sin(a)[..., None]*W[:, None])
        p = loft(V, 'gloss#ffffff', soft=70); C = np.where((red | thin).reshape(-1)[:, None], lin('#c4101e'), lin('#fbf9f4')); p.tint = np.vstack([C, [lin('#fbf9f4')]*(len(p.V)-len(C))])
    for k, (x, a) in enumerate(((-.034, 14), (.034, -14))):
        with at(x, k*.0215, .0105, (0, a, 0)):
            cane()
    # satin bow
    G = 'cloth~.12#1f7a36'
    for s in sides():
        def lp(u, v):
            a = u*TAU; x = s*(.004+.034*math.sin(a/2)**1.2); return x, -.014+(v-.5)*.004+.0*u, .121+.0135*math.sin(a)*(math.sin(a/2)**.6)+.004*math.sin(a/2)
        P = [lp(u, .5) for u in np.linspace(0, 1, 22)]; tube(P, [.004]+[.0085]*6+[.004], G, 10, 0, flat=.16); tube([(0, -.0165, .119), (s*.013, -.021, .1), (s*.02, -.018, .08), (s*.03, -.021, .062)], [.004, .0075, .008, .0085], G, 10, 6, flat=.14)
    p = ball(.0078, (0, -.0165, .1205), G, s=(1, .75, 1.05), seg=16, rows=10); [leaf(.026, .0145, (s*.004, -.021, .124), 'leaf#2a8a3a', (90, -38, 0) if s > 0 else (90, 218, 0), t=.0008, n=7) for s in sides()]; [ball(.0042, (x, -.0255, z), 'gloss#c4101e', seg=14, rows=9) for x, z in ((0, .1275), (-.0055, .1205), (.0055, .1205))]
    for i, c in enumerate(('#d8203a', '#35a848', '#f09416', '#9a48c8', '#2f86d4', '#f2c81e')):
        a = -2.75+i*.47; x, y = .102*math.cos(a), .07*math.sin(a)-.018
        with at(x, y, 0, (0, 0, i*40)):
            p = lathe([(0, 0), (.0145, 0), (.0165, .0022), (.0158, .008), (.0118, .0175), (.007, .0225), (0, .024)], m='gem'+c, seg=26, sm=2)
            for q in range(110):
                h = (q+.5)/110; z = .0022+.0216*h**1.15; r = np.interp(z, [0, .0022, .008, .0175, .0225, .024], [.0145, .0165, .0158, .0118, .007, .0]); b = q*2.4; s = .0006
                o = np.array([r*math.cos(b), r*math.sin(b), z]); emit(o+np.array([(-s, 0, 0), (s, 0, 0), (0, -s, 0), (0, s, 0), (0, 0, s), (0, 0, -s)]), [(0, 2, 4), (2, 1, 4), (1, 3, 4), (3, 0, 4)], 'glass#ffffff' if False else 'gloss#ffffff', soft=5)


@asset('food', 'wedding-cake-flowers', DE+' party-minigames', 'celebration tiered')
def _():
    lathe([(0, 0), (.105, 0), (.11, .004), (.1, .01), (.05, .025), (.036, .045), (.032, .06), (.04, .078), (.09, .09), (.19, .097), (.205, .102), (.206, .107), (.2, .109), (0, .109)], m='silver', seg=52); [ball(.0045, (.206*math.cos(a), .206*math.sin(a), .1045), 'silver', seg=7, rows=4) for a in np.arange(44)*TAU/44]
    thrift(3); ice, z = 'wax#fdfaf2', .109
    for k, (r, h) in enumerate(((.17, .13), (.125, .12), (.08, .11))):
        p = lathe([(0, 0), (r, 0), (r, h*.5), (r, h-.012), (r-.004, h-.004), (r-.012, h), (0, h)], (0, 0, z), ice, 64)
        beads(r+.0015, z+.0075, .0098, int(r*300), ice); beads(r-.0065, z+h, .0068, int(r*330), ice, 1, .9)
        m = 10-2*k
        for i in range(m):
            a0, a1 = i*TAU/m, (i+1)*TAU/m
            for q, (dp, rr) in enumerate(((.034, .003), (.022, .0019))):
                tube([((r+.0035)*math.cos(a0+(a1-a0)*t), (r+.0035)*math.sin(a0+(a1-a0)*t), z+h*.84-dp*math.sin(t*math.pi)) for t in np.linspace(0, 1, 8)], rr, 'gold' if q == 0 else ice, 5, 0)
            c, s = math.cos(a0), math.sin(a0)
            ball(.0066, (r*1.018*c, r*1.018*s, z+h*.845), 'gold', seg=12, rows=8); [ball(q, (r*1.012*c, r*1.012*s, z+h*.845-dz), 'silver', seg=6, rows=4) for q, dz in ((.0036, .011), (.0028, .018), (.002, .0235))]
            am = (a0+a1)/2; c, s = math.cos(am), math.sin(am)
            with at((r+.0005)*c, (r+.0005)*s, z+h*.33, (0, 0, math.degrees(am)+90)):
                [tube([(0, -.001, 0), (q*.008, -.002, .012), (q*.015, -.002, .009), (q*.012, -.002, .003), (q*.008, -.002, .005)], [.0011, .0015, .0014, .0011, .0008], ice, 5, 2) for q in sides()]; ball(.0025, (0, -.001, 0), 'gold', seg=8, rows=5)
        z += h
    def rose(p, s, cs, rot):
        with at(*p, rot=rot):
            lathe([(0, 0), (s*.2, s*.1), (s*.24, s*.45), (s*.1, s*.62), (0, s*.6)], m='leaf'+cs[0], seg=12, sm=2)
            for ly, (n, tl, L, w) in enumerate(((3, 80, .72, .62), (5, 62, .78, .7), (6, 42, .88, .78), (7, 20, 1.0, .85))):
                for i in range(n):
                    a = i*TAU/n+ly*.7
                    def pet(u, v):
                        W = w*s*math.sin(math.pi*min(1, u*.72+.13))**.55*(v-.5); return s*(.07+L*u), W, s*(.5*abs(v-.5)**1.6*2*u+.16*u-.34*u**4*(ly/3))
                    sheet(pet, *((3, 4) if s > .01 else (2, 2)), 'leaf'+cs[min(2, ly)], 0, (0, 0, s*.04), (0, -tl, math.degrees(a)), soft=80)
    pal = (('#d8708a', '#ec9aac', '#f7c6cf'), ('#f2d6c8', '#fae6dc', '#fff6f0'), ('#b84a66', '#cf6a80', '#e294a2'))
    for i, (r, zz, a, s) in enumerate(((.148, .246, -74, .026), (.155, .243, -50, .022), (.15, .243, -98, .022), (.137, .262, -61, .017), (.103, .367, -122, .023), (.106, .363, -146, .019), (.103, .364, -100, .019), (.146, .243, 118, .025), (.148, .243, 95, .02), (.104, .364, 60, .022), (.055, .473, -30, .018), (.057, .472, -8, .015))):
        q = math.radians(a); c, e = math.cos(q), math.sin(q)
        rose((r*c, r*e, zz), s, pal[i % 3], (0, 22, a)); [leaf(.034*s/.024, .017*s/.024, (r*c, r*e, zz), 'leaf#5f8f52', (0, 4, a+d), t=.0005, n=5) for d in (55, -65, 170)]
    # couple under a floral arch
    for s, c in ((-1, '#1c1f26'), (1, '#fdfaf4')):
        with at(s*.0155, 0, z):
            if s < 0:
                [lathe([(0, 0), (.0042, 0), (.0038, .024), (0, .026)], (q*.004, 0, 0), 'gloss'+c, 12) for q in sides()]; lathe([(.007, 0), (.0085, .006), (.0088, .022), (.0075, .03), (.003, .034), (0, .034)], (0, 0, .02), 'gloss'+c, 18); extr([(0, .036), (-.0035, .052), (.0035, .052)], .004, (0, -.0065, 0), 'white', b=.0006); ball(.0016, (-.005, -.0085, .046), 'gloss#c4304a', seg=8, rows=5); box(.004, .002, .0016, (0, -.0085, .0505), 'black')
                tube([(.008, 0, .049), (.0115, -.004, .038), (.012, -.008, .033)], .0025, 'gloss'+c, 9, 4); tube([(-.008, 0, .049), (-.0115, 0, .038), (-.0095, -.004, .028)], .0025, 'gloss'+c, 9, 4)
            else:
                lathe([(.02, 0), (.0205, .002), (.015, .013), (.009, .026), (.0058, .032), (.0075, .042), (.007, .048), (.003, .051), (0, .051)], m='gloss'+c, seg=48, sm=2, flute=(12, .06)); tube([(-.0065, 0, .047), (-.009, -.005, .038), (-.003, -.0095, .035)], .0017, 'skin#e0b090', 8, 4); tube([(.0065, 0, .047), (.0095, -.004, .037), (.002, -.0095, .034)], .0017, 'skin#e0b090', 8, 4); [ball(.0026, (x, -.011, .0355+y), 'leaf#e88aa0', seg=9, rows=6) for x, y in ((0, 0), (.003, .001), (-.0025, .0012), (.0005, .003))]
                sheet(lambda u, v: ((u-.5)*(.012+.026*v), .004+.012*v+.002*math.sin(u*20)*v, .0655-.06*v), 12, 6, 'glass#ffffff', 0)
            cyl(.0022, .006, (0, 0, .05), 'skin#e0b090', seg=12); ball(.0075, (0, 0, .0605), 'skin#e0b090', s=(.9, .95, 1.08), seg=18, rows=12); p = ball(.0082, (0, .0014, .0622), 'gloss#3a2114' if s > 0 else 'gloss#17110d', s=(.95, 1, 1.02), lo=-12, seg=18); [ball(.0009, (q*.0026, -.0071, .061), 'black', seg=8, rows=5) for q in sides()]
            s > 0 and ball(.0045, (0, .0075, .0655), 'gloss#3a2114', seg=12, rows=8)
    P = [(.044*math.cos(t), .004, z+.02+.075*math.sin(t)) for t in np.linspace(-.12, math.pi+.12, 24)]; P = [(P[0][0], .004, z)]+P+[(P[-1][0], .004, z)]; tube(P, .0024, 'gold', 9, 0)
    for i in range(22):
        p = P[1+i]; a = i*2.4
        if i % 3 == 0:
            rose((p[0], p[1]-.003, p[2]), .0078, pal[(i//3) % 3], (80, 0, 0))
        else:
            leaf(.013, .0065, p, 'leaf#5f8f52', (0, math.degrees(a) % 80-40, math.degrees(a)), t=.0003)
