"""Batch 3: science-fiction equipment and street furniture."""
from batch_03_parts import *  # noqa: F401,F403

HULL, TRIM, DARK = 'paint#d5dade', 'enamel#8a929b', 'plastic#2a2e34'


# ---- science-fiction equipment
def panel(w, h, at_=(0, 0, 0), m=HULL, t=.02, r=.03, rot=(0, 0, 0), bolts=0, bm='steel', b=.006):
    """Raised plate facing -Y whose corners are cut, with fasteners near them. at_ is its centre on the wall."""
    with at(*at_, rot=rot):
        c = r
        extr([(-w/2+c, -h/2), (w/2-c, -h/2), (w/2, -h/2+c), (w/2, h/2-c), (w/2-c, h/2), (-w/2+c, h/2), (-w/2, h/2-c), (-w/2, -h/2+c)], t, (0, -t/2, 0), m, b=b)
        if bolts:
            for x in sides():
                for z in sides():
                    lathe([(bolts, 0), (bolts*.8, bolts*.5), (0, bolts*.5)], (x*(w/2-c*.55-bolts), -t, z*(h/2-c*.55-bolts)), bm, 6, (90, 0, 0), soft=20)


def led(x, y, z, c, r=.006):
    """Indicator lamp in a dark bezel, facing -Y."""
    box(r*2.8, r*.7, r*2.8, (x, y, z), 'black', c=True, b=r*.2)
    box(r*1.7, r*1.4, r*1.7, (x, y, z), f'glow{c}*1.4', c=True, b=r*.3)


def tag(w, h, at_, rot=(0, 0, 0), c='paint#e0a020', lines=2):
    """Warning plate with printed lines, facing -Y."""
    with at(*at_, rot=rot):
        box(w, .004, h, (0, 0, 0), c, c=True, b=.001)
        for i in range(lines):
            box(w*(.7-.2*(i % 2)), .0052, h*.1, (-w*.05*(i % 2), 0, h*(.22-.44*i/max(1, lines-1))), 'black', c=True, b=0)


def stripes(w, h, n, at_=(0, 0, 0), rot=(0, 0, 0), t=.006, a='paint#e0a020', b='black'):
    """Slanted hazard stripes facing -Y."""
    with at(*at_, rot=rot):
        box(w, t, h, (0, 0, 0), b, c=True, b=0)
        p = w/n
        for i in range(n):
            x = -w/2+p*(i+.25)
            extr([(x, -h/2), (x+p*.5, -h/2), (min(x+p*.5+h*.6, w/2), h/2), (min(x+h*.6, w/2-.001), h/2)], t*1.5, m=a, b=0)


@asset('scifi', 'server-rack-glowing', SCI+' stealth-action', 'computer data tech')
def _():
    fr = 'metal#33373d'
    for x in sides():
        for y in sides():
            box(.055, .055, 2.02, (x*.335, y*.425, .06), fr, b=.006)
            cyl(.028, .025, (x*.3, y*.38, 0), 'black', seg=14)
            cyl(.012, .05, (x*.3, y*.38, .02), 'steel', seg=10)
        box(.012, .8, 1.92, (x*.345, 0, .11), 'metal#43474d', b=.003)
        for k in range(3):
            vent(.52, .3, 9, (x*.352, 0, .45+k*.6), 'black', fr, .012, (0, 0, x*90))
    box(.725, .905, .06, (0, 0, .03), fr, b=.01)
    box(.725, .905, .07, (0, 0, 2.05), fr, b=.012)
    for x in sides():  # fans in the roof
        torus(.13, .01, (0, x*.2, 2.12), 'black', seg=24, seg2=6)
        for r in (.045, .085):
            torus(r, .003, (0, x*.2, 2.127), 'steel', seg=20, seg2=5)
        for i in ring(4, 0, 45):
            box(.26, .005, .005, (0, x*.2, 2.122), 'steel', b=0)
    box(.62, .02, 1.9, (0, .41, .12), 'black', b=0)
    for i in range(11):
        z = .115+i*.172
        kind = i % 4
        box(.6, .8, .163, (0, 0, z), 'plastic#17191c', b=.004)
        box(.61, .012, .157, (0, -.404, z+.003), 'metal#2b2e33', b=.004)
        for s in sides():
            tube([(s*.272, -.408, z+.035), (s*.272, -.442, z+.045), (s*.272, -.442, z+.115), (s*.272, -.408, z+.125)], .006, 'steel', 8, 0)
            for q in (.02, .142):
                dot(.006, (s*.293, -.411, z+q), 'steel', (1, .4, 1), 1)
        if kind in (0, 2):  # hot-swap drives
            for k in range(8):
                x = -.235+k*.047
                box(.041, .012, .128, (x, -.412, z+.016), 'metal#43474d', b=.003)
                box(.03, .006, .05, (x, -.42, z+.028), 'black', b=.001)
                led(x, -.419, z+.128, pick('#3fd0ff', '#4cff8a', '#3fd0ff'), .0035)
        elif kind == 1:  # patch panel with cables
            for r in range(2):
                for k in range(12):
                    box(.02, .006, .02, (-.23+k*.029, -.412, z+.04+r*.055), 'black', b=.002)
            for k in range(7):
                x = -.23+k*.058
                tube([(x, -.41, z+.05), (x, -.45, z+.045), (x+.03, -.462, z-.01), (x+.055, -.45, z+.055), (x+.058, -.41, z+.105)], .0045, 'rubber'+pick('#2f7fd0', '#e0a020', '#3aa05a', '#c8402a'), 7, 4)
        else:  # grille and status screen
            vent(.34, .12, 7, (-.07, -.41, z+.08), 'black', 'metal#2b2e33', .014)
        box(.105, .008, .05, (.178, -.412, z+.09), 'black', b=.002)
        box(.095, .0095, .04, (.178, -.4125, z+.095), 'screen#1f7fb0*.7', b=0)
        for k in range(5):
            h = rand(.006, .028)
            box(.01, .011, h, (.14+k*.018, -.4128, z+.1), 'glow#8ff0ff', b=0)
        for k in range(4):
            led(.142+k*.024, -.412, z+.06, pick('#3fd0ff', '#4cff8a', '#ffb03a'), .005)
        box(.09, .008, .008, (.178, -.412, z+.026), 'glow#3fd0ff*1.3', b=.002)
    for s in sides():
        box(.01, .012, 1.88, (s*.312, -.45, .125), 'glow#2fb0ff*1.2', b=.002)
    for i in range(5):
        x = -.2+i*.06
        hose([(x, .42, .5+.1*i), (x, .48, .48), (x+.02, .485, .2), (x, .47, .02)], .013, 'rubber', sm=4, cap=None, seg=8)


@asset('scifi', 'holo-table-tactical', SCI+' real-time-tactics', 'hologram map console tech')
def _():
    g = 'enamel#4a525c'
    lathe([(0, 0), (.56, 0), (.6, .03), (.6, .07), (.42, .15), (.36, .2), (.33, .6), (.4, .7), (.66, .8), (0, .8)], m=g, seg=8, soft=28, rot=(0, 0, 22.5))
    for i in ring(8, .345, 0):  # ribbed column with lit slots
        box(.05, .11, .36, (-.012, 0, .22), DARK, b=.01)
        box(.03, .025, .3, (.008, 0, .25), 'glow#2fa8e8*1.1', b=.006)
        box(.09, .14, .05, (.16, 0, .07), 'steel', (0, 24, 0), b=.01)
        bolt((.215, 0, .075), .016, 'steel', (0, 0, 0))
    for i in ring(8, .7):  # console wings round the rim
        with at(rot=(0, 0, 90)):
            with at(0, 0, .84, (-14, 0, 0)):
                extr([(-.29, -.09), (.29, -.09), (.23, .08), (-.23, .08)], .07, (0, 0, -.035), 'paint#d5dade', 'xy', b=.014)
                extr([(-.24, -.068), (.24, -.068), (.195, .05), (-.195, .05)], .006, (0, 0, .034), 'black', 'xy', b=.002)
                box(.13, .07, .004, (-.13, -.012, .039), 'screen#1f8fd0*.9', b=0)
                for k in range(8):
                    box(.018, .018, .006, (-.03+(k % 4)*.026, -.028+(k//4)*.03, .039), pick('glow#58c8ff', 'glow#ffa53a', 'plastic#5a626c', 'plastic#5a626c'), b=.003)
                cyl(.022, .012, (.14, -.01, .04), 'steel', seg=16)
                box(.004, .016, .003, (.14, -.002, .052), 'glow#ffa53a', b=0)
                for k in range(3):
                    box(.03, .003, .002, (-.13, -.035+k*.018, .043), 'glow#9fe8ff', b=0)
    lathe([(.52, .82), (.62, .82), (.63, .85), (.63, .89), (.6, .905), (.545, .905), (.53, .89), (.52, .82)], m='gunmetal', seg=8, rot=(0, 0, 22.5), soft=30)
    cyl(.53, .02, (0, 0, .855), 'screen#125a88*.8', seg=32)
    for r in (.1, .22, .34, .46):
        torus(r, .0025, (0, 0, .877), 'glow#58c8ff', seg=32, seg2=5)
    for i in ring(12, .47):
        box(.05, .004, .003, (0, 0, .876), 'glow#9fe8ff', b=0)
    # projected terrain, city and units
    H = lambda x, y: .1*math.exp(-((x+.22)**2+(y-.18)**2)/.018)+.07*math.exp(-((x-.28)**2+(y+.1)**2)/.02)+.012*math.sin(x*19)*math.cos(y*17)
    n = 26
    for i in range(0, n+1, 2):
        c = -.46+.92*i/n
        w = math.sqrt(max(.0, .47**2-c*c))
        if w > .1:
            q = np.linspace(-w, w, 26)
            tube([(x, c, .985+H(x, c)) for x in q], .0022, 'glow#2fa8e8*.9', 4, 0)
            tube([(c, y, .985+H(c, y)) for y in q], .0022, 'glow#2fa8e8*.9', 4, 0)
    for i in range(34):
        x, y = rand(-.16, .2), rand(-.3, .1)
        w = rand(.022, .05)
        h = rand(.03, .1)+.14*math.exp(-(x*x+(y+.1)**2)/.006)
        z = .985+H(x, y)
        box(w, w*rand(.7, 1.3), h, (x, y, z), 'glow#1f88c8*.6', b=0)
        box(w*1.04, w*.5, .003, (x, y, z+h), 'glow#9fe8ff*1.1', b=0)
    for x, y, c in ((.3, .22, '#ff5a3a'), (.36, .12, '#ff5a3a'), (-.3, -.2, '#4cff8a'), (-.36, -.08, '#4cff8a')):
        z = 1.0+H(x, y)
        lathe([(0, 0), (.022, .04), (0, .06)], (x, y, z+.05), f'glow{c}*1.3', 4)
        torus(.034, .0025, (x, y, z+.008), f'glow{c}*1.3', seg=18, seg2=5)
    tube([(.3, .22, 1.03), (.2, .14, 1.12), (.06, .0, 1.18)], .0025, 'glow#ff5a3a*1.2', 5)
    for i, r in enumerate((.5, .515)):
        torus(r, .003, (0, 0, 1.0+i*.05), 'glow#7fe0ff', seg=36, seg2=5)
    for i in ring(4, .5, 45):
        rod((0, 0, .9), (0, 0, 1.06), .003, 'glow#7fe0ff*.7', seg=5)


@asset('scifi', 'airlock-door', SCI, 'space station bulkhead')
def _():
    o = rrect(2.6, 2.7, .5, 6, 0, 1.35)
    extr(o, .34, m='enamel#8a929b', holes=[rrect(1.7, 2.25, .33, 6, 0, 1.2)], b=.045)
    extr(rrect(2.36, 2.46, .44, 6, 0, 1.35), .42, m='paint#c3c9ce', holes=[rrect(1.96, 2.44, .4, 6, 0, 1.22)], b=.02)
    extr(rrect(1.96, 2.44, .39, 6, 0, 1.21), .5, m='gunmetal', holes=[rrect(1.6, 2.15, .3, 6, 0, 1.2)], b=.03)
    extr(rrect(1.66, 2.2, .32, 6, 0, 1.2), .3, m='rubber', holes=[rrect(1.56, 2.1, .28, 6, 0, 1.2)], b=.01)
    for f in sides():
        P = rrect(1.8, 2.3, .35, 6, 0, 1.2)
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(np.vstack([P, P[:1]]), axis=0), axis=1))]
        for t in np.linspace(0, s[-1], 28, endpoint=False):
            x, z = (np.interp(t, s, np.r_[P[:, i], P[0, i]]) for i in range(2))
            if z > .12:
                bolt((x, f*.248, z), .016, 'steel', (-f*90, 0, 0))
    for s in sides():
        with node('door_left' if s < 0 else 'door_right', s*.4, 0, .13):
            box(.795, .12, 2.14, m='enamel#aab1b7', b=.01)
            for f in sides():
                with at(rot=(0, 0, 0 if f < 0 else 180)):
                    q = s*(1 if f < 0 else -1)
                    panel(.7, .82, (q*.02, -.058, .44), 'paint#d5dade', .03, .07, bolts=.011)
                    panel(.7, .66, (q*.02, -.058, 1.29), 'paint#d5dade', .03, .07, bolts=.011)
                    panel(.7, .34, (q*.02, -.058, 1.87), 'paint#c3c9ce', .026, .06, bolts=.011)
                    extr(rrect(.46, .42, .08, 4), .03, (q*.05, -.1, 1.31), 'gunmetal', holes=[rrect(.36, .32, .05, 4)], b=.007)
                    box(.37, .012, .33, (q*.05, -.09, 1.31), 'gloss#16262e', c=True, b=0)
                    for k in range(2):
                        box(.012, .014, .32, (q*.05-.06+k*.12, -.093, 1.31), 'gunmetal', c=True, b=.002)
                    stripes(.62, .1, 6, (q*.02, -.093, .15))
                    vent(.42, .2, 6, (q*.05, -.096, .62), 'black', 'gunmetal', .02)
                    box(.05, .05, .3, (-q*.31, -.1, .92), 'steel', b=.012)
                    for z in (.9, 1.24):
                        box(.07, .02, .05, (-q*.31, -.09, z), 'gunmetal', c=True, b=.005)
            for z in (.4, 1.2, 1.9):  # interlocking teeth at the seam
                box(.05, .135, .16, (-s*.375, 0, z), 'gunmetal', b=.01)
                box(.012, .14, .1, (-s*.372, 0, z+.03), 'glow#38c8ff*1.2', b=0)
        for f in sides():
            box(.075, .02, 1.36, (s*1.08, f*.2, .78), 'black', b=.008)
            for k in range(6):
                box(.045, .03, .19, (s*1.08, f*.205, .8+k*.222), 'glow#ffb040*1.2', b=.008)
        for z in (.35, 2.35):
            box(.16, .4, .12, (s*1.24, 0, z), 'gunmetal', b=.015)
    for f in sides():
        with at(0, 0, 0, (0, 0, 0 if f < 0 else 180)):
            box(.84, .05, .16, (0, -.225, 2.46), 'gunmetal', b=.015)
            text('AIRLOCK 03', .075, (0, -.255, 2.5), 'glow#ff4030*1.2', t=.012)
            box(.2, .07, .3, (.985, -.24, 1.1) if f < 0 else (.985, -.24, 1.1), DARK, b=.02)
            box(.14, .012, .08, (.985, -.278, 1.28), 'screen#3fd8a0', b=0)
            for k in range(6):
                box(.032, .014, .028, (.945+(k % 3)*.04, -.278, 1.16+(k//3)*.04), 'white' if k else 'glow#ff4030', b=.004)
    for s in sides():
        hose([(s*.7, -.2, 2.62), (s*1.0, -.24, 2.56), (s*1.18, -.24, 2.35), (s*1.2, -.2, 2.0)], .025, 'rubber', 22, cap='steel')
    box(2.3, .54, .09, m='gunmetal', b=.02)
    for i in range(18):
        box(.012, .5, .012, (-.72+i*.085, 0, .088), 'steel', b=.003)


@asset('scifi', 'holographic-terminal', SCI+' immersive-sim', 'computer kiosk tech')
def _():
    extr([(-.27, -.21), (.27, -.21), (.3, -.18), (.3, .16), (.24, .22), (-.24, .22), (-.3, .16), (-.3, -.18)], .055, m='gunmetal', plane='xy', b=.014)
    for x in sides():
        for y in sides():
            bolt((x*.24, y*.155, .055), .013, 'steel', (0, 0, 0))
    extr([(-.12, .05), (.14, .05), (.12, .5), (.0, .94), (-.12, .96), (-.06, .5)], .3, m=HULL, plane='yz', b=.03)
    extr([(-.135, .1), (-.09, .1), (-.035, .5), (-.09, .88), (-.13, .88), (-.075, .5)], .13, m=DARK, plane='yz', b=.01)
    for k in range(7):
        z = .18+k*.1
        y = np.interp(z, [.1, .5, .88], [-.137, -.078, -.133])
        box(.075, .012, .02, (0, y, z), 'glow#38c8ff*1.2', b=.004)
    for s in sides():
        panel(.2, .32, (s*.15, .03, .3), 'paint#aab4bc', .008, .03, (0, 0, s*90), .006)
        vent(.12, .12, 5, (s*.151, .02, .62), 'black', 'gunmetal', .012, (0, 0, s*90))
    with at(0, -.1, .98, (-28, 0, 0)):
        extr([(-.24, -.17), (.24, -.17), (.29, -.1), (.29, .13), (.24, .17), (-.24, .17), (-.29, .13), (-.29, -.1)], .045, m=DARK, plane='xy', b=.014)
        box(.5, .27, .004, (0, .0, .044), 'black', b=.001)
        for r in range(4):
            for c in range(11):
                if r == 0 and 2 < c < 8:
                    continue
                on = (r*7+c*5) % 9 == 0
                box(.034, .032, .012, (-.2+c*.04, -.09+r*.042, .044), 'glow#ffa53a' if on else 'glow#58c8ff*.55' if (r+c) % 4 == 0 else 'plastic#4a525c', b=.004)
        box(.19, .032, .012, (0, -.09, .044), 'plastic#4a525c', b=.005)
        for s in sides():
            box(.2, .05, .006, (s*.12, .095, .045), 'screen#1b7fb8*.8', b=0)
            for k in range(3):
                box(.15-.03*k, .004, .002, (s*.12-.015*k, .11-k*.014, .051), 'glow#9fe8ff', b=0)
        for s in sides():
            cyl(.016, .022, (s*.255, -.05, .044), 'steel', seg=16)
    # emitter bar and the floating display
    box(.66, .07, .035, (0, .07, .985), 'gunmetal', b=.012)
    box(.56, .02, .008, (0, .07, 1.02), 'glow#7fe0ff*1.5', b=.002)
    for s in sides():
        extr([(-.03, .98), (.03, .98), (.018, 1.3), (.01, 1.62), (-.012, 1.62), (-.018, 1.3)], .022, (s*.345, .07, 0), HULL, 'yz', b=.006)
        box(.008, .012, .5, (s*.331, .068, 1.06), 'glow#38c8ff*1.3', b=0)
    Y = .07
    box(.62, .003, .42, (0, Y, 1.12), 'screen#0f4f86*.7', b=0)
    for z in (1.12, 1.54):
        box(.64, .006, .004, (0, Y, z-.002), 'glow#8ff0ff', b=0)
    for x in sides():
        for z in (1.13, 1.53):
            box(.05, .008, .008, (x*.29, Y, z-.004), 'glow#ffffff', b=0)
            box(.008, .008, .05, (x*.311, Y, z-(.05 if z > 1.3 else 0)), 'glow#ffffff', b=0)
    for f in (-.004,):
        for i in range(9):
            h = .04+.13*abs(math.sin(i*1.3))
            box(.02, .004, h, (-.26+i*.03, Y+f, 1.16), 'glow#58c8ff' if i % 4 else 'glow#ffa53a', b=0)
        tube([(-.27+i*.03, Y+f*1.6, 1.36+.03*math.sin(i*1.1)+.004*i) for i in range(10)], .0022, 'glow#ffffff', 5, 3)
        for k in range(4):
            box(.12-.02*(k % 3), .004, .007, (-.21, Y+f, 1.5-k*.018), 'glow#8ff0ff', b=0)
        with at(.17, Y+f, 1.33):  # turning planet with its orbit
            for r in (.12, .1):
                torus(r, .002, (0, 0, 0), 'glow#8ff0ff', axis='y', seg=30, seg2=5)
            for i in range(5):
                a = -60+i*30
                torus(.075*math.cos(math.radians(a)), .0014, (0, -.02, .075*math.sin(math.radians(a))), 'glow#58c8ff*1.1', seg=18, seg2=4)
            for i in range(4):
                torus(.075, .0014, (0, -.02, 0), 'glow#58c8ff*1.1', (0, 0, i*45), axis='x', seg=20, seg2=4)
            dot(.012, (.085, -.02, .075), 'glow#ffa53a*1.3', sub=2)
        for k in range(3):
            box(.07, .004, .02, (.09+k*.08, Y+f, 1.15), 'glow#1f7fb8', b=0)
    hose([(.1, .14, .3), (.14, .24, .25), (.12, .24, .08), (.1, .2, .03)], .014, 'rubber', 14)


@asset('scifi', 'repair-arm-robotic', SCI+' factory-automation', 'industrial machine')
def _():
    y, g = 'paint#e8a020', 'gunmetal'
    extr(circ(.46, 8, start=22.5), .05, m='enamel#5d636b', plane='xy', b=.012)
    cyl(.38, .08, (0, 0, .045), g, seg=28)
    for i in ring(8, .4, 22.5):
        bolt((0, 0, .05), .024, 'steel', (0, 0, 0))
    for i in ring(16, .335):
        bolt((0, 0, .122), .013, 'steel', (0, 0, 0))
    with node('base', 0, 0, .12):
        lathe(rounded([(0, 0), (.31, 0), (.315, .05), (.3, .08), (.3, .17), (.27, .21), (0, .21)], .015, 2), m=y, seg=28)
        torus(.313, .012, (0, 0, .028), 'black', seg=28, seg2=6)
        for s in sides():
            extr(rounded([(-.23, 0), (.2, 0), (.2, .08), (.14, .42), (.09, .5), (-.09, .5), (-.14, .42), (-.23, .12)], .06, 3, True), .07, (s*.165, 0, .18), y, 'yz', b=.014, holes=[circ(.045, 14, .03, .13)])
            cyl(.115, .03, (s*.21, 0, .43), g, axis='x', seg=22)
            tag(.1, .06, (s*.202, -.12, .26), (0, 0, s*90))
        cyl(.075, .24, (0, .26, .05), 'enamel#5d636b', seg=18)
        for i in range(6):
            torus(.077, .006, (0, .26, .09+i*.03), 'black', seg=18, seg2=5)
        text('R-07', .07, (0, -.312, .1), 'black', t=.008)
    with node('lower_arm', 0, 0, .55, (22, 0, 0)):
        cyl(.145, .24, m=g, axis='x', seg=24)
        cyl(.1, .46, m='steel', axis='x', seg=22)
        for s in sides():
            for i in range(8):
                a = i*TAU/8
                bolt((s*.23, .07*math.cos(a), .07*math.sin(a)), .011, 'steel', (0, s*90, 0))
            extr(rounded([(-.14, 0), (.14, 0), (.11, .3), (.085, .7), (.105, 1.02), (-.105, 1.02), (-.085, .7), (-.11, .3)], .08, 3, True), .05, (s*.09, 0, 0), y, 'yz', b=.014, holes=[rounded([(-.05, .28), (.05, .28), (.035, .66), (-.035, .66)], .03, 3, True)])
        box(.14, .12, .6, (0, 0, .2), 'enamel#5d636b', b=.015)
        cyl(.11, .3, (0, 0, 1.02), g, axis='x', seg=24)
        cyl(.075, .34, (0, 0, 1.02), 'steel', axis='x', seg=20)
        # hydraulic ram along the back
        rod((0, .15, .12), (0, .145, .55), .035, 'enamel#5d636b', seg=16)
        rod((0, .145, .55), (0, .135, .9), .018, 'chrome', seg=14)
        for z in (.12, .9):
            cyl(.03, .1, (0, .14, z), g, axis='x', seg=14)
        for s in sides():
            hose([(s*.13, .12, .05), (s*.16, .13, .4), (s*.15, .12, .75), (s*.13, .1, 1.0)], .014, 'rubber', seg=8, sm=5)
    with node('upper_arm', 0, -.385, 1.495, (108, 0, 0)):
        rbox(.2, .24, .3, (0, .0, -.1), y, .03, .07)
        lathe(rounded([(0, 0), (.1, 0), (.095, .3), (.075, .56), (.085, .6), (0, .6)], .012, 2), (0, 0, .18), y, 24)
        for z in (.2, .45, .72):
            torus(.098-.02*(z > .4)-.012*(z > .7), .009, (0, 0, z), 'black', seg=24, seg2=6)
        cyl(.075, .16, (0, .13, -.02), 'enamel#5d636b', axis='y', seg=20)
        for i in range(5):
            torus(.077, .005, (0, .09+i*.024, -.02), 'black', axis='y', seg=20, seg2=5)
        hose([(.11, .05, .0), (.18, .12, .2), (.17, .1, .5), (.085, .03, .78)], .02, 'rubber', 26)
        cyl(.08, .07, (0, 0, .8), g, seg=22)
        cyl(.062, .06, (0, 0, .87), 'steel', seg=20)
        for i in ring(6, .066):
            bolt((0, 0, .872), .008, 'steel', (0, 0, 0))
    with node('claw', 0, -1.3, 1.2, (168, 0, 0)):
        cyl(.075, .05, m=g, seg=20)
        cyl(.05, .08, (0, 0, .045), 'steel', seg=18)
        cyl(.022, .11, (0, 0, .1), 'chrome', seg=14)
        dot(.014, (0, 0, .215), 'glow#ff4030*1.4', sub=2)
        for i in ring(3, .04):
            with at(rot=(0, 0, 0)):
                extr(rounded([(-.012, .06), (.03, .06), (.095, .15), (.09, .23), (.035, .33), (.02, .325), (.055, .22), (.056, .165), (-.012, .1)], .012, 2, True), .03, m='enamel#5d636b', b=.005)
                box(.012, .034, .07, (.048, 0, .245), 'rubber', (0, -28, 0), b=.003)
                cyl(.012, .044, (.02, 0, .085), 'steel', axis='y', seg=12)
                cyl(.012, .044, (.078, 0, .165), 'steel', axis='y', seg=12)
                rod((.0, 0, .15), (.066, 0, .17), .006, 'chrome', seg=8)


@asset('scifi', 'teleporter-pad', SCI+' first-person-puzzle', 'portal machine tech')
def _():
    lathe(rounded([(0, 0), (1.12, 0), (1.16, .03), (1.16, .08), (1.1, .15), (.98, .19), (.93, .17), (.92, .15), (0, .15)], .012, 2), m='enamel#5a626c', seg=30)
    for i in ring(12, 1.07, 15):  # stepped armour round the rim
        box(.12, .44, .1, (0, 0, .035), HULL, (0, 26, 0), b=.02)
        box(.05, .2, .014, (.055, 0, .115), 'glow#38c8ff*1.2' if i % 2 else 'black', (0, 26, 0), b=.003)
    for r0, r1 in ((.62, .9), (.3, .58)):  # segmented deck
        for i in range(8 if r0 > .5 else 6):
            n = 8 if r0 > .5 else 6
            a0, a1 = 360/n*i+1.6, 360/n*(i+1)-1.6
            extr(np.vstack([arc(r1, a0, a1, 9), arc(r0, a1, a0, 7)]), .03, (0, 0, .145), 'gunmetal', 'xy', b=.006)
            with at(0, 0, .175, (0, 0, (a0+a1)/2)):
                for q in range(4):
                    box(.016, .1, .005, (r0+.07+q*.045, 0, 0), 'steel', b=.001)
                if r0 > .5:
                    for t in sides():
                        with at(rot=(0, 0, t*18)):
                            bolt(((r0+r1)/2+.1, 0, 0), .012, 'steel', (0, 0, 0))
    lathe([(0, .15), (.26, .15), (.26, .175), (.2, .185), (.2, .165), (0, .165)], m='steel', seg=26)
    cyl(.19, .01, (0, 0, .166), 'glow#bff0ff*1.5', seg=26)
    for r, c, w in ((.915, '#38c8ff', .012), (.6, '#7a6aff', .012), (.28, '#38c8ff', .012)):
        torus(r, w, (0, 0, .165), f'glow{c}*1.5', seg=36, seg2=6)
    for i in ring(3, 1.0, 90):  # pylons: ribbed spine, armour, coils and emitter
        S1 = [(-.16, .1), (.1, .1), (.13, .5), (.1, 1.0), (-.03, 1.75), (-.28, 2.22), (-.36, 2.2), (-.2, 1.75), (-.08, 1.0), (-.06, .5)]
        extr(rounded(S1, .06, 3, True), .13, m=DARK, b=.02)
        for t in sides():
            extr(rounded([(-.02, .16), (.12, .16), (.155, .5), (.125, 1.0), (.0, 1.7), (-.09, 1.74), (.0, 1.0), (.02, .5)], .04, 3, True), .05, (0, t*.075, 0), HULL, b=.012)
            for k in range(4):
                z = .35+k*.33
                bolt((.075-.0*k-(.03*(k == 3)), t*.1, z), .012, 'steel', (-t*90, 0, 0))
            hose([(.1, t*.12, .12), (.17, t*.1, .3), (.17, t*.06, .6), (.13, t*.03, .85)], .018, 'rubber', 16)
        for k in range(9):
            z = .3+k*.17
            x = float(np.interp(z, [.1, .5, 1.0, 1.75], [-.12, -.06, -.08, -.2]))
            box(.05, .09, .07, (x-.005, 0, z), 'glow#38c8ff*1.4', (0, -8 if z > 1 else 4, 0), b=.01)
        with at(-.33, 0, 2.2, (0, -40, 0)):
            lathe(rounded([(.05, -.05), (.085, -.02), (.095, .05), (.075, .09), (.05, .08), (.05, -.05)], .008, 2), m='steel', seg=20)
            ball(.06, (0, 0, .055), 'glow#9fe8ff*1.5', seg=18, rows=12)
            for q in range(3):
                torus(.075+.006*q, .006, (0, 0, -.045-.03*q), 'copper', seg=20, seg2=6)
    for i in range(26):  # sparks lifting off the deck
        a, r = rand(0, TAU), rand(.05, .75)
        z = rand(.25, 1.7)
        box(.008, .008, rand(.04, .16), (r*math.cos(a), r*math.sin(a), z), pick('glow#9fe8ff*1.3', 'glow#a090ff*1.2'), b=0)


@asset('scifi', 'oxygen-tank-station', SCI+' survival-crafting', 'life support cylinder')
def _():
    fr = 'enamel#5d636b'
    box(1.0, .54, .08, (0, 0, .02), fr, b=.012)
    for x in sides():
        for y in sides():
            cyl(.04, .025, (x*.42, y*.2, 0), 'rubber', seg=14)
        for y in (-.2, .2):
            box(.05, .05, 1.28, (x*.465, y, .08), fr, b=.008)
        box(.05, .45, .05, (x*.465, 0, 1.33), fr, b=.008)
        beam((x*.465, -.18, .14), (x*.465, .18, .6), .03, .03, fr)
    box(.96, .04, .05, (0, .2, 1.33), fr, b=.008)
    stripes(.94, .045, 14, (0, -.272, .06))
    for i, c in enumerate(('#d9dee2', '#3f8fc8', '#d9dee2')):
        x = (i-1)*.29
        lathe(rounded([(0, .1), (.1, .1), (.125, .13), (.125, .98), (.105, 1.06), (.05, 1.12), (.042, 1.13), (.042, 1.18), (0, 1.18)], .03, 4), (x, 0, 0), 'paint'+c, 26)
        lathe(rounded([(.1255, .9), (.127, .9), (.127, .97), (.1255, .97)], 0), (x, 0, 0), 'paint#e0a020', 26)
        for z in (.12, 1.14):
            torus(.12 if z < 1 else .043, .008, (x, 0, z), 'steel', seg=24, seg2=6)
        with at(x, 0, 0, (0, 0, -8)):
            tag(.1, .13, (0, -.1265, .72), c='white', lines=4)
            text('O2', .06, (0, -.1265, .55), 'black' if i != 1 else 'white', t=.004)
        cyl(.03, .07, (x, 0, 1.17), 'brass', seg=16)
        cyl(.022, .12, (x, 0, 1.2), 'brass', axis='x', seg=14)
        lathe([(.026, -.016), (.026, .016), (.02, .02), (0, .02)], (x+.055, 0, 1.2), 'brass', 6, (0, 90, 0), soft=20)
        rod((x, 0, 1.23), (x, 0, 1.285), .009, 'steel', seg=10)
        torus(.044, .008, (x, 0, 1.285), 'enamel#c8302a', seg=22, seg2=7)
        for k in range(5):
            a = k*TAU/5
            rod((x, 0, 1.285), (x+.04*math.cos(a), .04*math.sin(a), 1.285), .005, 'enamel#c8302a', seg=6)
            dot(.01, (x+.046*math.cos(a), .046*math.sin(a), 1.285), 'enamel#c8302a', (1, 1, .9))
    for z in (.36, .86):  # padded straps with latches
        for i in range(3):
            x = (i-1)*.29
            sheet(lambda u, v: (x+.134*math.sin((u-.5)*3.1), -.134*math.cos((u-.5)*3.1), z+v*.05), 14, 1, 'rubber', .01)
            box(.04, .025, .06, (x+.05, -.137, z-.005), 'steel', (0, 0, 20), b=.005)
        box(.93, .03, .06, (0, .155, z), fr, b=.006)
    # manifold with gauges, down to the outlet panel
    tube([(-.35, -.0, 1.2), (-.4, -.06, 1.2), (-.4, -.17, 1.18), (-.34, -.19, 1.16), (.36, -.19, 1.16)], .011, 'copper', 10, 4)
    for i in range(3):
        x = (i-1)*.29+.07
        tube([(x, 0, 1.2), (x+.03, -.05, 1.2), (x+.03, -.19, 1.16)], .008, 'copper', 8, 4)
        with at(x-.05, -.215, 1.185, (-15, 0, 0)):
            turn([(0, 0), (.042, 0), (.044, .02), (.038, .024), (0, .02)], .003, m='brass', seg=22, rot=(90, 0, 0))
            cyl(.037, .003, (0, -.0215, 0), 'white', axis='y', seg=22)
            for k in range(7):
                a = math.radians(210-40*k)
                box(.002, .001, .007, (.031*math.cos(a), -.0235, .031*math.sin(a)), 'black', (0, 90-math.degrees(a), 0), c=True, b=0)
            box(.0025, .0012, .032, (.006, -.0238, .008), 'glow#ff4030', (0, 35, 0), c=True, b=0)
    box(.36, .07, .27, (0, -.2, .5), DARK, b=.015)
    box(.12, .008, .06, (-.08, -.238, .67), 'screen#3fd8a0', b=0)
    text('98%', .03, (-.08, -.243, .685), 'glow#e0fff0', t=.003)
    for k in range(3):
        led(.05+k*.035, -.238, .7, ('#4cff8a', '#4cff8a', '#ffb03a')[k], .008)
        with at(-.1+k*.1, -.236, .58):
            lathe(rounded([(0, 0), (.024, 0), (.024, .012), (.014, .016), (.014, .035), (.009, .035), (.009, .02), (0, .02)], .002, 1), m='steel', seg=16, rot=(90, 0, 0))
    hose([(0, -.27, .58), (.02, -.36, .5), (.2, -.36, .24), (.44, -.32, .3), (.5, -.26, .62), (.49, -.24, .8)], .016, 'rubber#2a4a6a', 60)
    with at(.5, -.235, .84):  # mask on its hook
        sdf([((0, -.02, 0), None, (.05, .035, .062), 0, '#2a2e34'), ((0, -.05, -.035), (0, -.075, -.06), .025, .022, '#2a2e34')], .015, 26, 'rubber')
        torus(.05, .007, (0, -.0, .0), 'rubber#4a525c', (90, 0, 0), seg=20, seg2=6)
        tube([(-.05, 0, .03), (-.03, .03, .09), (.03, .03, .09), (.05, 0, .03)], .005, 'rubber', 6)


@asset('scifi', 'jetpack-twin', SCI+' run-and-gun 3d-platformer', 'flight gear backpack')
def _():
    o = 'paint#d8552a'
    extr(rounded([(-.1, .16), (.1, .16), (.135, .24), (.135, .56), (.09, .66), (-.09, .66), (-.135, .56), (-.135, .24)], .03, 3, True), .13, m=HULL, b=.028)
    with at(0, .064, 0, (0, 0, 180)):
        panel(.2, .16, (0, 0, .54), o, .014, .03, bolts=.005)
        vent(.17, .11, 6, (0, -.004, .39), 'black', 'gunmetal', .016)
        box(.13, .014, .06, (0, -.006, .26), 'black', b=.006)
        for k in range(5):
            box(.018, .01, .04, (-.046+k*.023, -.012, .27), 'glow#38c8ff*1.3' if k < 4 else 'plastic#3a4a50', b=.002)
    lathe(rounded([(0, 0), (.03, 0), (.036, .02), (.03, .05), (.012, .06), (.012, .08), (0, .08)], .005, 2), (0, .0, .655), 'steel', 20)
    for s in sides():
        X = s*.215
        with at(X, .02, 0):
            lathe(rounded([(0, .2), (.05, .2), (.08, .235), (.088, .28), (.088, .52), (.082, .58), (.06, .635), (.03, .665), (0, .672)], .03, 4), m=o, seg=26)
            lathe([(.0885, .33), (.0905, .335), (.0905, .395), (.0885, .4)], m='white', seg=26)
            for z in (.27, .5):
                torus(.0885, .007, (0, 0, z), 'steel', seg=26, seg2=8)
                box(.022, .02, .026, (s*.093, 0, z), 'steel', c=True, b=.004)
            # intake cone, turbine ring and nozzle petals
            lathe(rounded([(.024, .66), (.045, .662), (.05, .69), (.04, .7), (.028, .69), (.024, .66)], .003, 2), m='steel', seg=22)
            lathe([(0, .665), (.018, .67), (0, .715)], m='gunmetal', seg=16)
            lathe(rounded([(.03, .2), (.056, .2), (.05, .175), (.058, .15), (.05, .14), (.04, .135), (.03, .2)], .004, 2), m='steel', seg=22)
            for i in ring(10, .047):
                sheet(lambda u, v: (.034*v**.8+.002, (u-.5)*(.03+.021*v), .148-.1*v), 2, 4, 'gunmetal', .005)
            torus(.052, .005, (0, 0, .128), 'copper', seg=22, seg2=6)
            cyl(.04, .008, (0, 0, .125), 'glow#bff0ff*1.6', seg=18)
            lathe(spline([(.055, .06), (.05, .02), (.03, -.07), (0, -.16)], 4)[::-1], m='glow#38a8ff*1.1', seg=16)
            extr(rounded([(.05, .25), (.1, .2), (.13, .15), (.11, .27), (.06, .4)], .012, 2, True), .01, (0, 0, 0), HULL, 'yz', b=.003)
        beam((s*.12, .01, .33), (s*.15, .015, .33), .07, .05, 'gunmetal')
        beam((s*.12, .01, .52), (s*.15, .015, .52), .07, .05, 'gunmetal')
        hose([(s*.03, .05, .7), (s*.09, .055, .72), (s*.13, .05, .68), (s*.155, .04, .6)], .009, 'rubber', 16)
        # padded harness with webbing, buckle and control stick
        q = [(s*.075, -.055, .63), (s*.085, -.12, .665), (s*.09, -.165, .6), (s*.088, -.17, .46), (s*.085, -.13, .33), (s*.09, -.07, .27)]
        tube(q, .023, 'canvas#2c3036', 10, 6, flat=.42)
        tube([(x, y*1.12-.004, z) for x, y, z in q[1:5]], .011, 'skin#c8702a', 6, 6, flat=.4)
        box(.035, .012, .028, (s*.088, -.19, .5), 'steel', b=.004)
        box(.018, .016, .014, (s*.088, -.191, .507), 'black', b=.002)
        P = [(s*.29, .02, .36), (s*.33, -.05, .34), (s*.33, -.17, .33), (s*.33, -.24, .335)]
        tube(P, .011, 'steel', 10, 4)
        with at(s*.33, -.255, .335, (-14, 0, 0)):
            lathe(rounded([(0, -.03), (.014, -.03), (.0165, 0), (.0145, .03), (.017, .055), (.012, .068), (0, .07)], .003, 2), m='rubber', seg=16)
            cyl(.006, .008, (0, 0, .068), 'glow#ff4030*1.2', seg=12)
            box(.008, .014, .02, (0, -.016, .03), 'enamel#c8302a', b=.003)
    box(.2, .03, .05, (0, -.075, .3), 'canvas#2c3036', b=.01)
    rbox(.2, .04, .2, (0, -.075, .4), 'canvas#3f454d', .016, .04)


@asset('scifi', 'medical-scanner-bed', SCI+' life-sim', 'hospital medbay')
def _():
    w = 'paint#e6eaec'
    rbox(.66, 1.5, .1, (0, .05, .0), 'enamel#8a929b', .02, .12)
    rbox(.5, 1.15, .42, (0, .05, .09), HULL, .03, .1)
    for s in sides():
        panel(.7, .24, (s*.25, .05, .31), 'paint#c3c9ce', .012, .03, (0, 0, s*90), .008)
        box(.012, .9, .018, (s*.25, .05, .15), 'glow#4fe0c0*1.2', b=.004)
        vent(.2, .1, 5, (s*.262, .05, .31), 'black', 'gunmetal', .01, (0, 0, s*90))
        # track the scanner rides on
        box(.05, 2.0, .035, (s*.38, 0, .53), 'steel', b=.008)
        box(.02, 1.96, .012, (s*.38, 0, .563), 'black', b=.002)
    rbox(.84, 2.24, .08, (0, 0, .555), 'paint#c3c9ce', .02, .12)
    # contoured mattress in three pads with piping
    for y, l, a in ((-.63, .84, 0), (.13, .62, 0), (.72, .54, 6)):
        with at(0, y, .63, (a, 0, 0)):
            rbox(.68, l, .085, m='skin#3f7f9a', r=.032, R=.07)
            tube(np.c_[rrect(.68, l, .07, 4), np.full(20, .045)], .006, 'skin#2a5f78', 6, 0, True)
            for i in range(1, 3):
                box(.6, .004, .003, (0, -l/2+l*i/3, .0845), 'skin#2a5f78', b=0)
    with at(0, .83, .745, (6, 0, 0)):
        V, F = ico(4)
        P = np.sign(V)*np.abs(V)**.6*[.25, .15, .045]
        P[:, 2] -= .02*np.exp(-(V[:, 0]**2+V[:, 1]**2)*5)*(V[:, 2] > 0)
        emit(P, F, 'canvas#eef0ee', soft=70)
    for s in sides():
        tube([(s*.4, .25, .6), (s*.44, .25, .74), (s*.44, .8, .76), (s*.42, .95, .62)], .014, 'steel', 10, 4)
    with node('scanner', 0, -.2, .55):
        A = np.linspace(-.42, math.pi+.42, 40)
        def ringp(r, y0, y1, r1, b, m):
            R = []
            for a in A:
                c, q = math.cos(a), math.sin(a)
                sec = rounded([(r, y0), (r1, y0), (r1, y1), (r, y1)], b, 3, True)
                R.append([(p*c, y, .17+p*q) for p, y in sec])
            loft(R, m, soft=50)
        ringp(.535, -.15, .15, .72, .05, w)
        ringp(.525, -.1, .1, .6, .012, DARK)
        ringp(.519, -.035, -.01, .55, .004, 'glow#4fe0c0*1.4')
        ringp(.519, .01, .035, .55, .004, 'glow#4fe0c0*1.4')
        ringp(.7, -.05, .05, .726, .008, 'paint#3f7f9a')
        for s in sides():
            rbox(.14, .34, .2, (s*.61, 0, -.1), 'enamel#8a929b', .02, .05)
            bolt((s*.61, -.17, 0), .014, 'steel')
        with at(-.52, -.155, .66, (0, -40, 0)):
            box(.2, .012, .09, (0, 0, -.03), 'black', b=.004)
            box(.18, .014, .07, (0, 0, -.02), 'screen#2fc09a', b=0)
        for k in range(4):
            a = 1.0+k*.12
            box(.03, .012, .03, (.63*math.cos(a), -.152, .17+.63*math.sin(a)), 'glow#4fe0c0' if k % 2 else 'white', c=True, b=.005)
    # monitor on a jointed arm
    tube([(.46, .95, .52), (.5, .97, .8), (.5, .97, 1.2)], .02, 'steel', 12, 4)
    cyl(.03, .07, (.5, .97, 1.18), 'gunmetal', seg=16)
    rod((.5, .97, 1.22), (.47, .8, 1.32), .016, 'steel')
    with at(.46, .77, 1.32, (0, 0, -24)):
        rbox(.46, .035, .32, (0, 0, -.16), DARK, .012, .015)
        box(.42, .006, .27, (0, -.017, -.13), 'screen#0f5f52*.7', b=0)
        t = np.linspace(0, 1, 34)
        for z, c, f in ((.07, '#8affc8', 1), (0, '#ffd84a', 2), (-.07, '#58c8ff', 3)):
            q = [(-.19+.26*x, -.022, z+(.028*math.exp(-((x*3 % 1)-.5)**2/.004)-.01*math.exp(-((x*3 % 1)-.62)**2/.004) if f == 1 else .014*math.sin(x*22*f/2))) for x in t]
            tube(q, .0018, f'glow{c}*1.2', 4, 0)
        text('98', .04, (.145, -.021, .05), 'glow#8affc8', t=.002)
        text('37', .04, (.145, -.021, -.015), 'glow#ffd84a', t=.002)
        text('16', .04, (.145, -.021, -.08), 'glow#58c8ff', t=.002)


@asset('scifi', 'alien-artifact-obelisk', SCI+' walking-sim metroidvania', 'mystery monolith ruin')
def _():
    dk, bl = 'marble#22262f', 'marble#171a22'
    for i in range(6):  # broken ring of plinth stones
        with at(rot=(0, 0, i*60+30)):
            block(.44, .82, .16, (.62, 0, 0), 'stone#3a3f4a', (rand(-1, 1), rand(-1, 1), 0), cell=.12, r=.03, chips=5)
    lathe([(0, 0), (.62, 0), (.62, .2), (.5, .27), (.46, .27), (.44, .24), (0, .24)], m=dk, seg=6, soft=10)
    for i in ring(6, .53, 30):
        box(.02, .2, .02, (0, 0, .235), 'glow#3affc8*1.2', (0, 30, 0), b=.004)
    with at(0, 0, .24):
        # shaft of four fitted slabs round a lit core, so light escapes at the joints
        hull([(x*.27, y*.27, 0) for x in sides() for y in sides()]+[(x*.17, y*.17, 2.2) for x in sides() for y in sides()], 'glow#2ad0a0*.9')
        for lo, hi in ((0, .82), (.85, 1.52), (1.55, 2.12)):
            w = lambda z: .34-.105*z/2.3
            a, b = w(lo), w(hi)
            n = [(x*q, y*r, lo) for x in sides() for y in sides() for q, r in ((a, a*.86), (a*.86, a))]
            n += [(x*q, y*r, hi) for x in sides() for y in sides() for q, r in ((b, b*.86), (b*.86, b))]
            hull(n, bl, soft=8)
        b = .34-.105*2.15/2.3
        hull([(x*q, y*r, 2.15) for x in sides() for y in sides() for q, r in ((b, b*.86), (b*.86, b))]+[(x*.02, y*.02, 2.72) for x in sides() for y in sides()], bl, soft=8)
        for f in range(4):
            with at(rot=(0, 0, f*90)):
                Y = lambda z: -(.34-.105*z/2.3)-.0015
                for k in range(6):  # glyphs seated in shallow frames
                    z = .1+k*.33+(.03 if k > 1 else 0)+(.05 if k > 3 else 0)
                    if k in (2, 4):
                        z += .03
                    p = [[(-.1, .02), (.1, .02), (.1, .18), (-.04, .18), (-.04, .09)], [(-.1, .16), (0, .02), (.1, .16)], [(-.1, .1), (.1, .1)], [(-.09, .02), (-.09, .18), (.09, .18), (.09, .06), (0, .06)], [(0, .02), (0, .18)], [(-.1, .02), (0, .18), (.1, .02)]][(k+f) % 6]
                    s = 1-.045*k
                    tube([(x*s, Y(z+q)-.0, z+q*s) for x, q in p], .009, 'glow#3affc8*1.4', 6, 0, flat=.6)
                    dot(.014, (p[-1][0]*s, Y(z+p[-1][1]), z+p[-1][1]*s), 'glow#aaffe8*1.4', (1, .5, 1))
                    if (k+f) % 6 in (1, 2, 4, 5):
                        torus(.045*s, .006, (0, Y(z+.1), z+.1*s), 'glow#3affc8*1.4', axis='y', seg=18, seg2=6)
                for s in sides():
                    tube([(s*(.34-.105*z/2.3)*.7, Y(z), z) for z in (.05, .8)], .004, 'glow#3affc8', 5, 0)
    for i in ring(5, .72, 20):
        with at(0, 0, .75+i*.36+.1*math.sin(i*2), (12+i*9, 20, 0)):
            h = .12+.035*(i % 3)
            hull([(x*h*.45, y*h*.3, z*h) for x, y, z in ((1, 0, .1), (-1, 0, -.1), (0, 1, 0), (0, -1, .1), (.7, .7, .3), (-.7, -.7, -.3), (0, 0, 1), (.1, 0, -1.1))], 'gem#1a9a80')
            torus(h*.42, .003, (0, 0, 0), 'glow#3affc8*1.3', seg=18, seg2=5)
    for i in range(12):
        a = rand(0, TAU)
        r = rand(.75, 1.05)
        rock(rand(.05, .14), rand(.05, .12), rand(.03, .08), (r*math.cos(a), r*math.sin(a), 0), 'stone#3a3f4a', sub=2)


# ---- street furniture
ST = CITY+' life-sim'


@asset('city', 'bus-stop-shelter', ST, 'street transit')
def _():
    box(4, 1.6, .12, m='concrete')
    for x in (-1.8, 0, 1.8):
        box(.09, .09, 2.35, (x, .62, .12), 'gunmetal')
        box(.09, 1.4, .09, (x, 0, 2.42), 'gunmetal')
    box(4, 1.6, .08, (0, -.05, 2.5), 'paint#2f6f8f', b=.03)
    for x in (-.9, .9):
        box(1.66, .03, 1.7, (x, .62, .5), 'glass')
    box(.03, 1.0, 1.7, (-1.8, .02, .5), 'glass')
    with at(1.8, -.02, .35):
        box(.12, 1.1, 1.9, m='gunmetal')
        for s in sides():
            box(.01, .95, 1.7, (s*.062, 0, .1), 'glow#f2e3b0*.4' if s > 0 else 'glow#7fc0e8*.4')
    for i in range(4):
        box(2.0, .08, .035, (-.5, .22+i*.1, .52), 'oak')
    for x in (-1.3, .3):
        box(.06, .36, .4, (x, .37, .12), 'gunmetal')
    rod((-2.2, -.6, 0), (-2.2, -.6, 2.8), .035, 'steel')
    cyl(.24, .03, (-2.2, -.6, 2.75), 'paint#2f6f8f', axis='y', seg=28)
    box(.26, .035, .16, (-2.2, -.6, 2.67), 'white')


@asset('city', 'mailbox-street-blue', ST, 'post letter')
def _():
    for x in sides():
        for y in sides():
            box(.06, .06, .16, (x*.22, y*.2, 0), 'blackiron')
    extr(np.vstack([[(-.27, .14), (.27, .14)], arc(.27, 0, 180, 16, 0, .92)]), .58, m='paint#2a4f9a', plane='yz', b=.012)
    with node('flap', 0, -.262, .98):
        box(.42, .03, .16, m='paint#24458a')
        box(.3, .04, .025, (0, -.02, .02), 'steel')
    box(.36, .012, .3, (0, -.272, .42), 'white')
    for i in range(3):
        box(.24, .016, .02, (0, -.273, .5+i*.06), 'enamel#c8302a')
    ball(.02, (.15, -.275, .3), 'steel', seg=8, rows=6)


@asset('city', 'trash-can-park', ST, 'bin litter waste')
def _():
    cyl(.26, .06, m='concrete', seg=28)
    cyl(.21, .72, (0, 0, .06), 'black', seg=24)
    for i in ring(20, .245):
        box(.022, .05, .72, (0, 0, .06), 'wood#7a5a3a')
    for z in (.16, .66):
        torus(.255, .014, (0, 0, z), 'blackiron', seg=32, seg2=6)
    lathe([(.17, 0), (.27, 0), (.28, .03), (.17, .05), (.17, 0)], (0, 0, .78), 'blackiron', 28)
    for i in ring(4, .23, 45):
        rod((0, 0, .8), (0, 0, 1.0), .012, 'blackiron')
    lathe([(0, 0), (.29, 0), (.25, .06), (.1, .1), (0, .105)], (0, 0, 1.0), 'blackiron', 28)


@asset('city', 'dumpster-green', ST+' stealth-action', 'bin garbage alley')
def _():
    g = 'paint#2f6a45'
    extr([(-.6, .18), (.6, .18), (.68, 1.2), (-.68, .98)], 1.9, m=g, plane='yz', b=.02)
    for i in range(5):
        box(.07, 1.24, .74, (-.76+i*.38, 0, .22), g)
    for s in sides():
        box(.12, .5, .12, (s*1.0, -.1, .72), g)
        with node('lid_left' if s < 0 else 'lid_right', s*.48, .7, 1.2, (9.2, 0, 0)):
            box(.94, 1.4, .05, (0, -.7, .01), 'plastic#26282b', b=.015)
            for k in range(3):
                box(.06, 1.2, .03, (-.28+k*.28, -.7, .055), 'plastic#26282b')
        for y in sides():
            cyl(.09, .06, (s*.75, y*.45, .09), 'tyre', axis='x')
            box(.03, .08, .16, (s*.79, y*.45, .08), 'iron')


@asset('city', 'phone-booth-red', ST+' point-and-click-adventure', 'telephone kiosk british')
def _():
    r = 'enamel#b82420'
    box(1.0, 1.0, .12, m='concrete')
    for x in sides():
        for y in sides():
            box(.12, .12, 2.1, (x*.4, y*.4, .12), r)
    for f in range(4):
        with at(rot=(0, 0, f*90)):
            box(.7, .05, .3, (0, -.42, .12), r)
            if f == 2:
                box(.7, .05, 1.8, (0, -.42, .4), r)
                continue
            box(.7, .015, 1.8, (0, -.41, .4), 'glass')
            for k in range(1, 3):
                box(.03, .04, 1.8, (-.35+k*.2333, -.42, .4), r)
            for k in range(8):
                box(.7, .036, .03, (0, -.42, .4+k*.25), r)
    box(1.0, 1.0, .3, (0, 0, 2.2), r, b=.02)
    for f in range(4):
        with at(rot=(0, 0, f*90)):
            box(.66, .02, .16, (0, -.505, 2.27), 'glow#fff3d0*.7')
    lathe([(0, 0), (.66, 0), (.6, .06), (.35, .15), (0, .19)], (0, 0, 2.49), r, 4, (0, 0, 45), sm=0, soft=20)
    box(.26, .14, .4, (0, .3, 1.2), 'black')
    tube([(-.1, .2, 1.3), (-.12, .16, 1.42), (-.1, .2, 1.54)], [.03, .016, .03], 'black', 8)


@asset('city', 'parking-meter', ST, 'street coin')
def _():
    cyl(.09, .03, m='iron')
    cyl(.03, 1.1, m='steel', seg=16)
    extr(np.vstack([[(-.08, 0), (.08, 0), (.1, .22)], arc(.1, 0, 180, 14, 0, .24)]), .1, (0, 0, 1.08), 'enamel#50606c', b=.02)
    extr(np.vstack([[(-.06, .02), (.06, .02)], arc(.07, 0, 180, 14, 0, .03)]), .11, (0, 0, 1.28), 'gloss#dfe8e4', b=.004)
    box(.05, .006, .012, (-.012, -.058, 1.33), 'glow#c8302a', (0, -40, 0), b=0)
    box(.006, .01, .03, (.03, -.052, 1.2), 'black')
    cyl(.018, .03, (-.03, -.05, 1.2), 'steel', axis='y')
    box(.09, .01, .07, (0, -.052, 1.105), 'white')


@asset('city', 'traffic-barrier-cones', ST+' driving-and-truck-sim', 'roadwork safety')
def _():
    for x in sides():
        with at(x*.6, 0, 0):
            for y in sides():
                beam((0, y*.28, 0), (0, y*.02, 1.0), .05, .03, 'steel')
            ball(.06, (0, 0, 1.08), 'glow#ffb020*1.2', seg=14, rows=10)
            cyl(.045, .04, (0, 0, 1.0), 'black')
    for z in (.48, .78):
        for i in range(8):
            extr([(-.7+i*.175, 0), (-.525+i*.175, 0), (-.485+i*.175, .2), (-.66+i*.175, .2)], .03, (0, -.05 if z > .6 else -.12, z), 'paint#e2622a' if i % 2 else 'white', b=.002)
    for x, y in ((-1.1, -.3), (1.1, -.25), (.4, -.65)):
        with at(x, y, 0):
            box(.36, .36, .03, m='black')
            lathe([(.13, .03), (.028, .62), (.02, .64), (0, .64)], m='plastic#e8602a', seg=20)
            for z0, z1 in ((.24, .34), (.42, .5)):
                lathe([(.131-.1735*(z0-.03)+.002, z0), (.131-.1735*(z1-.03)+.002, z1), (.09-.1735*(z1-.03), z1), (.09-.1735*(z0-.03), z0), (.131-.1735*(z0-.03)+.002, z0)], m='white', seg=20)


@asset('city', 'street-sign-directions', ST+' walking-sim', 'signpost road')
def _():
    cyl(.14, .05, m='iron')
    cyl(.04, 2.9, m='gunmetal', seg=16)
    ball(.06, (0, 0, 2.94), 'gold', seg=14, rows=10)
    for z, a, c, l in ((2.6, 10, '#2a6a4a', .95), (2.36, 160, '#2a5a8a', .85), (2.12, -60, '#2a6a4a', .8), (1.88, 80, '#8a4a2a', .9)):
        with at(0, 0, z, (0, 0, a)):
            extr([(.0, 0), (l, 0), (l+.1, .09), (l, .18), (0, .18)], .03, m='enamel'+c, b=.004)
            for s in sides():
                for k in range(2):
                    box(l*(.6-.2*k), .004, .03, (l*.45, s*.0155, .1-k*.055), 'white', b=0)
            cyl(.052, .16, (0, 0, .01), 'steel', seg=16)


@asset('city', 'fountain-plaza', ST+' walking-sim', 'water stone square')
def _():
    lathe([(0, 0), (2.0, 0), (2.05, .1), (1.9, .16), (1.9, .5), (2.0, .55), (2.0, .62), (1.72, .62), (1.72, .2), (0, .2)], m='stone#b3aea2', seg=8, soft=20)
    cyl(1.74, .02, (0, 0, .46), 'liquid#5fb0c8', seg=8)
    lathe([(0, .2), (.3, .2), (.32, .3), (.16, .45), (.14, .9), (.3, 1.05), (.85, 1.2), (.9, 1.28), (.82, 1.28), (.3, 1.15), (0, 1.15)], m='stone#b3aea2', seg=32)
    cyl(.8, .015, (0, 0, 1.23), 'liquid#5fb0c8', seg=32)
    lathe([(0, 1.15), (.12, 1.2), (.08, 1.4), (.08, 1.6), (.15, 1.68), (.42, 1.78), (.45, 1.84), (.38, 1.84), (0, 1.74)], m='stone#b3aea2', seg=28)
    lathe([(0, 1.74), (.09, 1.8), (.12, 1.92), (.05, 2.05), (0, 2.12)], m='stone#b3aea2', seg=16, sm=3)
    for i in ring(10):
        tube([(.8, 0, 1.27), (.98, 0, 1.2), (1.08, 0, .85), (1.12, 0, .47)], [.025, .018, .02, .03], 'liquid#a8dcea', 6)
    for i in ring(8, 0, 20):
        tube([(.38, 0, 1.83), (.5, 0, 1.77), (.56, 0, 1.5), (.58, 0, 1.24)], [.018, .012, .014, .02], 'liquid#a8dcea', 6)


@asset('city', 'vending-machine-drinks', ST+' tycoon', 'soda machine shop')
def _():
    c = 'paint#c42a30'
    box(.95, .75, 1.85, (0, 0, .06), c, b=.03)
    box(.9, .7, .06, m='black')
    box(.62, .04, 1.25, (-.12, -.37, .52), 'black')
    for r in range(4):
        z = .58+r*.3
        box(.58, .02, .015, (-.12, -.392, z-.01), 'steel')
        for k in range(6):
            q = pick('paint#2f7fd0', 'paint#e8b020', 'paint#3f9a4a', 'paint#e8e4da', 'paint#e0602a')
            cyl(.033, .13, (-.35+k*.092, -.39, z+.005), q, seg=12)
            cyl(.028, .008, (-.35+k*.092, -.39, z+.135), 'steel', seg=12)
    box(.6, .01, 1.22, (-.12, -.432, .54), 'glass', b=0)
    box(.18, .03, .4, (.34, -.38, 1.0), 'plastic#2a2e34')
    box(.13, .01, .07, (.34, -.397, 1.29), 'screen#3fd8a0')
    for i in range(9):
        box(.03, .012, .03, (.3+(i % 3)*.04, -.397, 1.06+(i//3)*.05), 'white', b=.004)
    box(.55, .03, .18, (-.12, -.375, .2), 'black')
    box(.9, .04, .2, (0, -.38, 1.67), 'glow#f4f0e0*.6')


