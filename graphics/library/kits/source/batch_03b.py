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
        box(w, t, h+.004, (0, .001, 0), b, c=True, b=0)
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
        box(.05, .004, .004, (0, 0, .8765), 'glow#9fe8ff', b=0)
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
    extr(rrect(2.36, 2.46, .44, 6, 0, 1.36), .42, m='paint#c3c9ce', holes=[rrect(1.96, 2.44, .4, 6, 0, 1.22)], b=.02)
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
            box(.075, .02, 1.36, (s*1.08, f*.206, .78), 'black', b=.008)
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
    box(2.3, .54, .092, (0, 0, -.004), 'gunmetal', b=.02)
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
        bolt((0, 0, .1262), .013, 'steel', (0, 0, 0))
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
            lathe(spline([(.05, .06), (.052, .0), (.044, -.09), (.024, -.2), (0, -.3)], 5)[::-1], m='glow#1c6cf0*.9', seg=18, flute=(9, .1))
            for k in range(3):  # white core with shock diamonds
                r = .03-.006*k
                lathe([(0, -r*1.5), (r, 0), (0, r*1.5)], (0, 0, .02-.075*k), 'glow#d4f2ff*1.5', 14)
            for k in range(7):
                a, l = k*TAU/7, rand(.08, .16)
                tube([(.05*math.cos(a), .05*math.sin(a), .03), (.056*math.cos(a+.2), .056*math.sin(a+.2), -l*.5), (.034*math.cos(a+.5), .034*math.sin(a+.5), -l*1.4)], [.007, .009, .0006], 'glow#54c4ff*1.1', 6, 4)
            extr(rounded([(.05, .25), (.1, .2), (.13, .15), (.11, .27), (.06, .4)], .012, 2, True), .01, (0, 0, 0), HULL, 'yz', b=.003)
        beam((s*.12, .01, .33), (s*.15, .015, .33), .07, .05, 'gunmetal')
        beam((s*.12, .01, .52), (s*.15, .015, .52), .07, .05, 'gunmetal')
        hose([(s*.03, .05, .7), (s*.09, .055, .72), (s*.13, .05, .68), (s*.155, .04, .6)], .009, 'rubber', 16)
        # padded harness with webbing, buckle and control stick
        q = [(s*.075, -.055, .63), (s*.085, -.12, .665), (s*.09, -.165, .6), (s*.088, -.17, .46), (s*.085, -.13, .33), (s*.09, -.07, .27)]
        tube(q, .023, 'cloth#2c3036', 10, 6, flat=.42)
        tube([(x, y*1.12-.004, z) for x, y, z in q[1:5]], .011, 'cloth~.6#c8702a', 6, 6, flat=.4)
        box(.035, .012, .028, (s*.088, -.19, .5), 'steel', b=.004)
        box(.018, .016, .014, (s*.088, -.191, .507), 'black', b=.002)
        P = [(s*.29, .02, .36), (s*.33, -.05, .34), (s*.33, -.17, .33), (s*.33, -.24, .335)]
        tube(P, .011, 'steel', 10, 4)
        with at(s*.33, -.255, .335, (-14, 0, 0)):
            lathe(rounded([(0, -.03), (.014, -.03), (.0165, 0), (.0145, .03), (.017, .055), (.012, .068), (0, .07)], .003, 2), m='rubber', seg=16)
            cyl(.006, .008, (0, 0, .068), 'glow#ff4030*1.2', seg=12)
            box(.008, .014, .02, (0, -.016, .03), 'enamel#c8302a', b=.003)
    box(.2, .03, .05, (0, -.075, .3), 'cloth#2c3036', b=.01)
    rbox(.2, .04, .2, (0, -.075, .4), 'cloth#3f454d', .016, .04)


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
            rbox(.68, l, .085, m='leather#3f7f9a', r=.032, R=.07)
            tube(np.c_[rrect(.68, l, .07, 4), np.full(16, .045)], .006, 'leather#2a5f78', 6, 0, True)
            for i in range(1, 3):
                box(.6, .004, .003, (0, -l/2+l*i/3, .0845), 'leather#2a5f78', b=0)
    with at(0, .83, .745, (6, 0, 0)):
        V, F = ico(4)
        P = np.sign(V)*np.abs(V)**.6*[.25, .15, .045]
        P[:, 2] -= .02*np.exp(-(V[:, 0]**2+V[:, 1]**2)*5)*(V[:, 2] > 0)
        emit(P, F, 'canvas#eef0ee', soft=70)
    for s in sides():
        tube([(s*.4, .25, .6), (s*.44, .25, .74), (s*.44, .8, .76), (s*.42, .95, .62)], .014, 'steel', 10, 4)
    with node('scanner', 0, -.2, .55):
        A = np.linspace(-.42, math.pi+.42, 40)
        def ringp(r, y0, y1, r1, b, m, q0=0):
            R = []
            for a in A*(1-q0)+math.pi/2*q0:
                c, q = math.cos(a), math.sin(a)
                sec = rounded([(r, y0), (r1, y0), (r1, y1), (r, y1)], b, 3, True)
                R.append([(p*c, y, .17+p*q) for p, y in sec])
            loft(R, m, soft=50)
        ringp(.535, -.15, .15, .72, .05, w)
        ringp(.525, -.1, .1, .6, .012, DARK, .01)
        ringp(.519, -.035, -.01, .55, .004, 'glow#4fe0c0*1.4', .02)
        ringp(.519, .01, .035, .55, .004, 'glow#4fe0c0*1.4', .02)
        ringp(.7, -.05, .05, .726, .008, 'paint#3f7f9a', .01)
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
    lathe([(0, .01), (.62, .01), (.62, .2), (.5, .27), (.46, .27), (.44, .24), (0, .24)], m=dk, seg=6, soft=10)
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


def bench(L, at_=(0, 0, 0), m='oak', fr='blackiron', n=5):
    """Slatted bench seat on cast legs, without a back."""
    with at(*at_):
        for i in range(n):
            box(L, .07, .035, (0, -.16+i*.08, .43), m, b=.008, grain='x')
        for s in sides():
            for i in range(n):
                bolt((s*(L/2-.2), -.16+i*.08, .465), .007, 'steel', (0, 0, 0), 'round')
            x = s*(L/2-.2)
            box(.05, .38, .03, (x, 0, .4), fr, b=.006)
            for t in sides():
                tube([(x, t*.05, .4), (x, t*.12, .28), (x, t*.1, .14), (x, t*.17, .02)], [.022, .018, .018, .026], fr, 10)
                cyl(.04, .015, (x, t*.17, 0), fr, seg=14)


@asset('city', 'bus-stop-shelter', ST, 'street transit')
def _():
    fr, bl = 'gunmetal', 'paint#2f6f8f'
    for i in range(4):
        box(.994, 1.6, .12, (-1.5+i, 0, 0), 'concrete', b=.015)
    box(4.0, .14, .02, (0, -.7, .112), 'enamel#e0b030', b=.004)
    for i in range(38):
        for k in range(2):
            dot(.014, (-1.95+i*.105, -.73+k*.06, .132), 'enamel#e0b030', (1, 1, .5), 0)
    for x in (-1.8, 0, 1.8):
        box(.09, .09, 2.32, (x, .62, .12), fr, b=.012)
        box(.16, .16, .02, (x, .62, .12), fr, b=.004)
        for a in sides():
            for b in sides():
                bolt((x+a*.06, .62+b*.06, .14), .01, 'steel', (0, 0, 0))
        extr([(-.68, 2.42), (.68, 2.36), (.68, 2.44), (-.68, 2.48)], .07, (x, 0, 0), fr, 'yz', b=.01)
        beam((x, .6, 2.05), (x, .25, 2.37), .05, .04, fr)
    # roof: shell with gutter, ribs and light strip
    with at(0, -.04, 2.48, (-2.4, 0, 0)):
        extr(rounded([(-.84, 0), (.84, 0), (.84, .05), (.78, .09), (-.72, .09), (-.84, .04)], .03, 3, True), 4.1, m=bl, plane='yz', b=.012)
        for i in range(9):
            box(.03, 1.44, .018, (-1.8+i*.45, .0, .088), bl, b=.006)
        box(4.12, .06, .07, (0, .86, .0), fr, b=.01)
        box(3.4, .1, .025, (0, -.25, -.022), 'glow#f4f0dc*1.1', b=.006)
        box(4.0, .012, .05, (0, -.845, .0), 'white', b=.002)
    text('CENTRAL STATION', .034, (0, -.905, 2.52), 'black', t=.006)
    tube([(1.95, .82, 2.44), (1.95, .72, 2.35), (1.87, .69, 2.25), (1.87, .69, .16)], .022, fr, 10, 4)
    for x in (-.9, .9):  # glazing with clamps and printed dots
        box(1.62, .012, 1.72, (x, .62, .46), 'glass', b=.003)
        for z in (.7, 1.9):
            for s in sides():
                box(.06, .04, .06, (x+s*.8, .62, z), 'steel', c=True, b=.008)
        for i in range(13):
            dot(.012, (x-.72+i*.12, .611, 1.35), 'white', (1, .2, 1), 0)
    box(.012, 1.0, 1.72, (-1.8, .04, .46), 'glass', b=.003)
    for z in (.44, 2.2):
        box(.04, 1.08, .035, (-1.8, .04, z), fr, b=.006)
    with at(1.8, -.02, .3):  # lit advert case
        box(.15, 1.16, 1.98, m=fr, b=.02)
        for s in sides():
            box(.01, .98, 1.72, (s*.076, 0, .13), 'glow#f2e3b0*.35' if s > 0 else 'glow#5fb0e0*.35', b=0)
            with at(s*.083, 0, 0, (0, 0, s*90)):
                extr(circ(.27, 30, 0, 1.3), .006, m='glow#ff8a4a*.6', b=0)
                extr([(-.45, .16), (.45, .16), (.45, .62), (.2, .95), (0, .68), (-.18, .86), (-.45, .55)], .009, m='glow#2a6a7a*.5', b=0)
                text('SUNRISE', .12, (0, -.006, .3), 'white', t=.006)
                box(.5, .01, .02, (0, -.004, .24), 'white', b=0)
        for z in (.05, 1.88):
            for y in sides():
                bolt((0, y*.582, z), .01, 'steel', (-y*90, 0, 0))
    bench(1.9, (-.55, .32, .12))
    with at(-1.2, .6, 1.25):  # timetable
        box(.42, .03, .58, m=fr, b=.008)
        box(.36, .006, .52, (0, -.016, .03), 'paper~.15', b=0)
        for i in range(12):
            for k in range(3):
                box(.07, .003, .007, (-.11+k*.11, -.0195, .07+i*.032), 'black', b=0)
        box(.36, .003, .05, (0, -.0195, .49), bl, b=0)
    rod((-2.2, -.6, 0), (-2.2, -.6, 2.95), .035, 'steel', seg=18)
    lathe([(0, 0), (.09, 0), (.09, .02), (.045, .06), (0, .06)], (-2.2, -.6, 0), fr, 18)
    dot(.042, (-2.2, -.6, 2.96), fr, sub=2)
    with at(-2.2, -.6, 2.7):
        cyl(.24, .035, m=bl, axis='y', seg=30)
        torus(.235, .012, m='white', axis='y', seg=30, seg2=6)
        for f in sides():
            with at(0, f*.02, 0):  # bus pictogram
                box(.25, .008, .15, (0, 0, -.06), 'white', b=0)
                for k in range(3):
                    box(.065, .011, .055, (-.08+k*.08, 0, .015), bl, b=0)
                for k in sides():
                    cyl(.024, .012, (k*.075, 0, -.066), 'black', axis='y', seg=14)
        for z, t in ((-.4, '24'), (-.53, '7')):
            box(.3, .03, .11, (.13, 0, z), 'white', b=.004)
            text(t, .07, (.15, -.017, z+.02), 'black', t=.005)


@asset('city', 'mailbox-street-blue', ST, 'post letter')
def _():
    b = 'enamel#2a4f9a'
    for x in sides():
        for y in sides():
            box(.05, .05, .17, (x*.225, y*.21, 0), 'blackiron', b=.005)
            box(.09, .09, .015, (x*.235, y*.225, 0), 'blackiron', b=.003)
            bolt((x*.255, y*.245, .015), .008, 'steel', (0, 0, 0))
    w = np.vstack([[(-.27, .15), (.27, .15)], arc(.27, 0, 180, 24, 0, .92)])
    extr(w, .56, m=b, plane='yz', b=.012)
    for x in (-.26, .26):  # rolled seams on the hood
        q = np.vstack([[(-.272, .17)], arc(.272, 180, 0, 22, 0, .92), [(.272, .17)]])
        tube([(x, y, z) for y, z in q], .008, b, 8, 0)
    box(.59, .57, .03, (0, 0, .14), b, b=.008)
    with node('flap', 0, -.262, .98):
        box(.44, .035, .19, m=b, b=.012)
        box(.38, .012, .06, (0, -.02, .11), b, b=.005)
        tube([(-.13, -.01, .03), (-.12, -.052, .02), (.12, -.052, .02), (.13, -.01, .03)], .008, 'steel', 10, 4)
    box(.5, .06, .025, (0, -.255, 1.175), b, b=.01)
    for s in sides():
        cyl(.012, .05, (s*.235, -.262, .985), 'steel', axis='x', seg=12)
    text('POST', .042, (0, -.2885, 1.099), 'white', t=.004, w=.008)
    # access door, lock, hinges and collection card
    extr(rrect(.44, .56, .02, 3, 0, .48), .014, (0, -.273, 0), b, b=.004)
    for z in (.3, .66):
        cyl(.012, .07, (-.225, -.282, z-.035), 'steel', seg=12)
    extr(rrect(.05, .07, .01, 3), .012, (.17, -.283, .47), 'steel', b=.003)
    cyl(.012, .012, (.17, -.291, .48), 'brass', axis='y', seg=14)
    box(.003, .003, .012, (.17, -.298, .48), 'black', c=True, b=0)
    extr(rrect(.27, .25, .012, 3, -.03, .58), .008, (0, -.282, 0), 'steel', b=.002)
    box(.24, .004, .22, (-.03, -.2865, .47), 'paper~.15', b=0)
    box(.236, .004, .04, (-.03, -.2895, .646), 'enamel#c8302a', b=0)
    for i in range(5):
        for k in range(2):
            box(.085, .003, .008, (-.085+k*.11, -.2885, .49+i*.028), 'black', b=0)
    with at(.03, -.282, .87, (0, -6, 0)):  # flying letter
        slab(rrect(.15, .095, .008, 3), .006, .0015, m='white', n=1)
        for q in sides():
            rod((q*.068, -.0035, .04), (0, -.0045, -.006), .0028, 'enamel#c8302a', seg=6)
            rod((q*.068, -.0035, -.04), (q*.018, -.004, .006), .0018, 'enamel#7f93b8', seg=6)
        for k in range(3):
            slab(rounded([(-.09-.012*k, .022-.026*k), (-.15+.018*k, .03-.026*k), (-.165+.018*k, .02-.026*k), (-.09-.012*k, .012-.026*k)], .003, 2, True), .004, .001, m='white', n=1)
    for x in sides():
        for z in np.linspace(.2, .86, 5):
            bolt((x*.281, -.2, z), .007, 'steel', (0, x*90, 0), 'round')
            bolt((x*.281, .2, z), .007, 'steel', (0, x*90, 0), 'round')
        extr(rrect(.3, .5, .03, 3, 0, .5), .01, (x*.282, 0, 0), b, 'yz', b=.004)
    with at(.284, .02, .62, (0, 0, 90)):  # stickers somebody left
        extr(circ(.045, 18), .002, m='paint#e0b030', b=0)
        box(.09, .002, .05, (.1, 0, -.12), 'paint#3fa06a', (0, 12, 0), b=0)


@asset('city', 'trash-can-park', ST, 'bin litter waste')
def _():
    k = 'blackiron'
    lathe(rounded([(0, 0), (.27, 0), (.28, .02), (.265, .055), (0, .055)], .01, 2), m='concrete', seg=26)
    lathe([(0, .06), (.2, .06), (.215, .1), (.215, .8), (.2, .8), (.2, .12), (0, .12)], m='metal#3b3f45', seg=24)
    for i in ring(20, .243):
        box(.024, .062, .72, (0, 0, .07+rand(-.004, .004)), 'wood'+pick('#7a5a3a', '#6f5034', '#856340'), b=.007, grain='z')
        for z in (.18, .68):
            bolt((.024, 0, z), .008, 'steel', (0, 90, 0), 'round')
    for z in (.18, .68):
        lathe([(.257, -.02), (.263, -.018), (.263, .018), (.257, .02)], (0, 0, z), k, 26)
    lathe(rounded([(.18, .77), (.272, .77), (.285, .785), (.285, .81), (.27, .825), (.19, .82), (.175, .8), (.18, .77)], .008, 2), m=k, seg=28)
    # liner bag folded over the rim
    def f(u, v):
        a = u*TAU
        r = .192+.012*math.sin(v*math.pi)+.006*math.sin(a*9+v*3)*v+.004*math.sin(a*17)
        return r*math.cos(a), r*math.sin(a), .845-abs(v-.35)*.22
    sheet(f, 60, 5, 'plastic#e4e6e2', .002)
    for i in ring(4, .235, 45):
        tube([(0, 0, .8), (.012, 0, .87), (0, 0, .95), (-.03, 0, 1.03)], .011, k, 10, 4)
        a = np.linspace(0, 5, 14)
        tube([(.012+.026*(1-t/7)*math.cos(t+2.6), 0, .9+.026*(1-t/7)*math.sin(t+2.6)) for t in a], .005, k, 7, 2)
    lathe(rounded([(0, .97), (.29, .985), (.3, .995), (.292, 1.01), (.2, 1.06), (.1, 1.1), (.04, 1.115), (.04, 1.13), (0, 1.13)], .012, 3), m=k, seg=30)
    dot(.032, (0, 0, 1.15), k, sub=2)
    for i in ring(12, 0):
        tube([(.27, 0, 1.024), (.18, 0, 1.072), (.08, 0, 1.112)], .004, k, 6, 3)
    with at(0, -.268, .43):
        slab(rrect(.15, .15, .02), .008, .002, m='enamel#2f6f4a')
        for i in range(3):  # recycling arrows
            with at(rot=(0, i*120, 0)):
                extr([(-.032, .034), (.012, .034), (.012, .024), (.036, .042), (.012, .06), (.012, .05), (-.024, .05)], .003, (0, -.0055, -.005), 'white', b=0)
    # litter: a can, a cup and crumpled paper
    with at(-.05, -.07, .82, (24, 30, 0)):
        lathe(rounded([(0, 0), (.025, 0), (.032, .01), (.032, .1), (.026, .11), (0, .108)], .004, 2), m='paint#c8302a', seg=18)
    with at(.08, -.02, .8, (-20, -12, 0)):
        lathe([(0, 0), (.03, 0), (.042, .1), (.046, .1), (.046, .11), (0, .115)], m='white', seg=18)
        rod((.01, 0, .1), (.025, 0, .19), .004, 'paint#2f7fd0', seg=8)
    for x, y in ((-.07, .08), (.02, .1), (.0, -.12)):
        blob(.045, (x, y, .815), 'paper~.15', n=.3, freq=5, sub=2, soft=15)


@asset('city', 'dumpster-green', ST+' stealth-action', 'bin garbage alley')
def _():
    g, d = 'enamel#2f6a45', 'metal#43474d'
    # body: sloping sides with a real opening under the lids
    extr([(-.58, .2), (.58, .2), (.66, 1.18), (-.66, .96)], 1.86, m=g, plane='yz', b=.012)
    extr([(-.6, .165), (.6, .165), (.6, .225), (-.6, .225)], 1.92, m=g, plane='yz', b=.015)
    for s in sides():
        for i in range(6):  # pressed ribs front and back
            x = -.78+i*.312
            y0, y1 = (-.585, -.655) if s < 0 else (.585, .655)
            beam((x, y0, .26), (x, y1, .9 if s < 0 else 1.1), .09, .05, g, (0, 1, 0))
        for y in (-.35, 0, .35):
            box(.04, .1, .68, (s*.94, y, .24), g, b=.012)
        extr([(-.67, .93), (.67, 1.15), (.67, 1.21), (-.67, .99)], .05, (s*.925, 0, 0), g, 'yz', b=.012)
        # fork pocket
        extr(rrect(.24, .15, .02, 3), .62, (s*1.0, -.05, .72), g, holes=[rrect(.2, .11, .012, 3)], b=.006)
        box(.05, .5, .02, (s*.95, -.05, .83), g, (0, s*30, 0), b=.005)
        for y in (-.45, .4):  # caster
            with at(s*.74, y, 0, (0, 0, s*rand(5, 40))):
                box(.13, .13, .02, (0, 0, .158), 'steel', b=.003)
                cyl(.03, .02, (0, 0, .152), 'steel', seg=14)
                for q in sides():
                    extr([(-.03, .02), (.07, .16), (-.06, .16)], .008, (q*.04, .02, -.0), 'steel', 'yz', b=.002)
                lathe(rounded([(0, -.028), (.07, -.028), (.08, -.015), (.08, .015), (.07, .028), (0, .028)], .008, 2), (0, .0, .081), 'tyre', 22, axis='x')
                cyl(.028, .07, (0, 0, .081), 'steel', axis='x', seg=14)
        for y in sides():
            box(.05, .05, .05, (s*.88, y*.52, .21), g)
    box(1.92, .06, .06, (0, -.665, .935), g, b=.015)
    box(1.92, .06, .06, (0, .665, 1.155), g, b=.015)
    rod((-.96, .7, 1.2), (.96, .7, 1.2), .018, 'steel', seg=12)
    for x in (-.9, -.05, .05, .9):
        extr([(.62, 1.1), (.74, 1.1), (.74, 1.23), (.66, 1.23)], .03, (x, 0, 0), g, 'yz', b=.006)
    for s in sides():
        with node('lid_left' if s < 0 else 'lid_right', s*.48, .7, 1.2, (9.2, 0, 0)):
            p = 'plastic#26282b'
            box(.94, 1.4, .035, (0, -.7, .01), p, b=.012)
            box(.94, .05, .06, (0, -1.4, -.012), p, b=.015)
            for k in range(4):
                extr(rounded([(-.055, 0), (.055, 0), (.035, .035), (-.035, .035)], .01, 2, True), 1.2, (-.33+k*.22, -.7, .042), p, b=.012)
            for q in sides():
                cyl(.026, .1, (q*.3, 0, 0), p, axis='x', seg=14)
            tube([(-.12, -1.41, .03), (-.11, -1.46, .025), (.11, -1.46, .025), (.12, -1.41, .03)], .011, p, 8, 4)
    with at(0, -.63, .55, (-4.6, 0, 0)):
        box(1.02, .012, .17, (.16, -.05, .06), 'white', b=.002)
        text('NO PARKING', .085, (.16, -.057, .1), 'enamel#c8302a', t=.004)
        tag(.2, .17, (-.62, -.0505, .145), c='paint#e0b030', lines=4)
        for i in range(26):  # rust runs from the seams
            x = rand(-.9, .9)
            tube([(x, -.0, .33), (x+rand(-.01, .01), -.001, .33-rand(.04, .16)), (x, .0, .33-rand(.18, .3))], [.009, .006, .001], 'rust', 5, 2, flat=.25)
    # flattened box, bottle and a spill by the wheels
    with at(-1.02, -.86, .003, (0, 0, 18)):
        box(.42, .34, .008, m='cloth~2#a87c4c', b=0)
        box(.2, .34, .008, (.3, 0, .035), 'cloth~2#b48a58', (0, -22, 0), b=0)
        box(.05, .345, .002, (0, 0, .008), 'gloss#c8a870', b=0)
    lathe(rounded([(0, 0), (.032, 0), (.034, .01), (.034, .13), (.013, .18), (.013, .22), (0, .22)], .004, 2), (-.62, -.88, .034), 'glass#4f9a5a', 18, (0, 90, 35))
    for i in range(5):
        blob(rand(.03, .05), (1.0+rand(-.12, .1), -.72+rand(-.06, .06), .02), pick('paper~.15', 'white'), (1, 1, .7), n=.35, freq=5, sub=2)
    # a bin bag beside it
    with at(1.32, -.32, 0):
        V, F = ico(4)
        P = V*[.24, .22, .2]
        P *= (1+.05*waves(V, 6, 4)+.06*np.sin(np.arctan2(V[:, 1], V[:, 0])*11)*np.clip(V[:, 2], 0, 1))[:, None]
        P[:, 2] = np.maximum(P[:, 2], -.15)+.15+.1*np.clip(V[:, 2]-.9, 0, 1)*4
        emit(P, F, 'plastic#1d1f22', soft=40)
        lathe(spline([(.05, .36), (.025, .4), (.04, .44), (.07, .49)], 4), m='plastic#1d1f22', seg=24, flute=(7, .2))
        torus(.03, .008, (0, 0, .4), 'paint#c8302a', seg=16, seg2=6)


@asset('city', 'phone-booth-red', ST+' point-and-click-adventure', 'telephone kiosk british')
def _():
    r = 'enamel#b82420'
    box(1.04, 1.04, .1, m='concrete', b=.015)
    box(.98, .98, .05, (0, 0, .1), 'enamel#5a1512', b=.01)
    for x in sides():
        for y in sides():
            box(.12, .12, 2.1, (x*.42, y*.42, .13), r, b=.012)
            for k in range(3):  # reeded corner posts
                rod((x*(.48), y*(.39+k*.03), .3), (x*.48, y*(.39+k*.03), 2.1), .008, r, seg=8)
                rod((x*(.39+k*.03), y*.48, .3), (x*(.39+k*.03), y*.48, 2.1), .008, r, seg=8)
            box(.15, .15, .1, (x*.42, y*.42, .13), r, b=.015)
    def face(f):
        box(.72, .05, .28, (0, -.44, .13), r, b=.008)
        extr(rrect(.56, .15, .015, 3), .02, (0, -.468, .27), r, b=.007)
        if f == 2:
            box(.72, .05, 1.85, (0, -.44, .4), r, b=.008)
            for z, h in ((.5, .75), (1.35, .8)):
                extr(rrect(.56, h, .02, 3), .02, (0, -.468, z+h/2), r, b=.008)
            return
        box(.66, .008, 1.8, (0, -.44, .42), 'glass', b=0)
        for s in sides():
            box(.05, .055, 1.86, (s*.335, -.44, .4), r, b=.01)
        for k in sides():  # margin lights: narrow outer panes and a wide middle
            box(.02, .044, 1.8, (k*.2, -.44, .42), r, b=.006)
        for k in range(9):
            box(.66, .04, .022, (0, -.44, .4+k*.23), r, b=.006)
    for f in range(1, 4):
        with at(rot=(0, 0, f*90)):
            face(f)
    with node('door', -.36, -.44, .13):
        with at(.36, .44, -.13):
            face(0)
            tube([(.28, -.47, 1.0), (.28, -.52, 1.03), (.28, -.52, 1.2), (.28, -.47, 1.23)], .011, 'brass', 10, 4)
            box(.05, .012, .3, (.28, -.468, .97), 'brass', b=.003)
    for k in range(3):
        cyl(.016, .1, (-.37, -.475, .4+k*.75), 'brass', seg=12)
    # entablature, sign boxes and the stepped dome
    box(1.0, 1.0, .06, (0, 0, 2.22), r, b=.015)
    box(.94, .94, .3, (0, 0, 2.26), r, b=.012)
    box(1.04, 1.04, .05, (0, 0, 2.52), r, b=.018)
    for f in range(4):
        with at(rot=(0, 0, f*90)):
            extr(rrect(.72, .18, .015, 3), .03, (0, -.48, 2.385), r, holes=[rrect(.66, .125, .01, 3)], b=.006)
            box(.66, .012, .13, (0, -.472, 2.32), 'glow#fff3d0*.6', b=0)
            text('TELEPHONE', .075, (0, -.482, 2.347), 'black', t=.006)
            slab(np.vstack([[(-.47, 0), (.47, 0)], arc(.75, 51, 129, 18, 0, -.583)]), .05, .012, (0, -.47, 2.56), r)
            with at(0, -.505, 2.6):  # raised crown
                extr([(-.045, 0), (.045, 0), (.055, .05), (.025, .03), (0, .06), (-.025, .03), (-.055, .05)], .012, m='gold', b=.003)
    R = []
    for t in np.linspace(0, 1, 12):
        a = t*math.pi/2
        w = .95*math.cos(a)**.55
        R.append(np.c_[rrect(max(w, .02), max(w, .02), max(.04*w, .004), 6), np.full(24, 2.57+.19*math.sin(a))])
    loft(R, r, soft=40)
    # inside: shelf, telephone and light
    box(.72, .02, 1.3, (0, .4, .9), 'plastic#2a2c30', b=0)
    box(.32, .13, .46, (.05, .32, 1.15), 'black', b=.015)
    box(.24, .01, .1, (.05, .25, 1.48), 'steel', b=.003)
    cyl(.07, .02, (.05, .25, 1.3), 'steel', axis='y', seg=24)
    for i in range(10):
        a = math.radians(60+i*30)
        cyl(.011, .024, (.05+.048*math.cos(a), .249, 1.3+.048*math.sin(a)), 'white', axis='y', seg=10)
    for k in range(3):
        box(.03, .01, .006, (-.03+k*.05, .25, 1.42), 'black', b=0)
    tube([(-.19, .22, 1.24), (-.215, .2, 1.32), (-.215, .2, 1.4), (-.19, .22, 1.48)], [.03, .015, .015, .03], 'black', 12)
    q = np.linspace(0, 1, 50)
    tube([(-.19+.17*t+.009*math.cos(t*90), .22+.009*math.sin(t*90), 1.22-.3*math.sin(t*math.pi)-.05*t) for t in q], .0035, 'steel', 5, 0)
    box(.6, .22, .03, (0, .29, .98), 'steel', b=.006)
    for i in range(3):
        box(.19, .16, .03, (-.16, .28, 1.01+i*.031), 'paper~.15' if i % 2 else 'paint#e0b030', (0, 0, 4-i*5), b=.003)
    box(.3, .3, .02, (0, 0, 2.2), 'glow#fff3d0*1.1', b=.005)


@asset('city', 'parking-meter', ST, 'street coin')
def _():
    g = 'enamel#50606c'
    lathe(rounded([(0, 0), (.095, 0), (.1, .008), (.09, .025), (.05, .035), (.045, .06), (0, .06)], .006, 2), m='iron', seg=24)
    for i in ring(4, .072, 45):
        bolt((0, 0, .025), .009, 'steel', (0, 0, 0))
    cyl(.03, 1.02, (0, 0, .05), 'metal#8d9298', seg=20)
    for z in (.3, .96):
        torus(.0305, .004, (0, 0, z), 'steel', seg=20, seg2=6)
    lathe(rounded([(.03, 1.0), (.045, 1.03), (.045, 1.06), (.06, 1.085), (0, 1.085)], .006, 2), m=g, seg=22)
    # vault
    slab(rounded([(-.075, 0), (.075, 0), (.092, .03), (.1, .215), (.085, .235), (-.085, .235), (-.1, .215), (-.092, .03)], .02, 4, True), .115, .02, (0, 0, 1.08), g, n=3, back=.02)
    slab(rrect(.13, .15, .018, 4, 0, .1), .01, .003, (0, -.058, 1.08), g)
    # hooded dial
    slab(np.vstack([[(-.1, 0), (.1, 0)], arc(.108, 0, 180, 22, 0, .06)]), .125, .025, (0, 0, 1.31), g, n=3, back=.025)
    o = np.vstack([[(-.082, .012), (.082, .012)], arc(.086, 0, 180, 20, 0, .058)])
    slab(o, .02, .006, (0, -.062, 1.31), 'steel', holes=[inset(o, .013)])
    extr(inset(o, .012), .004, (0, -.062, 1.31), 'paint#eef0e8', b=0)
    extr(inset(o, .013), .003, (0, -.0705, 1.31), 'glass', b=0)
    for i in range(13):
        a = math.radians(170-i*13.3)
        r = .058 if i % 3 else .054
        box(.0022, .002, .011 if i % 3 else .017, (r*math.cos(a), -.065, 1.355+r*math.sin(a)), 'black', (0, 90-math.degrees(a), 0), c=True, b=0)
    extr(np.vstack([arc(.045, 175, 120, 8), arc(.03, 120, 175, 8)]), .002, (0, -.0652, 1.355), 'paint#c8302a', b=0)
    with at(0, -.0672, 1.355, (0, 28, 0)):
        extr([(-.004, -.012), (.004, -.012), (.0012, .052), (-.0012, .052)], .002, m='enamel#c8302a', b=0)
    cyl(.007, .006, (0, -.067, 1.355), 'black', axis='y', seg=12)
    text('TIME', .012, (0, -.0655, 1.332), 'black', t=.0015)
    # coin slot, handle, lock and rate card
    slab(rrect(.034, .05, .005), .008, .002, (.045, -.066, 1.245), 'steel')
    box(.004, .003, .032, (.045, -.0702, 1.245), 'black', c=True, b=0)
    turn([(0, 0), (.02, 0), (.02, .008), (.012, .012), (.012, .024), (0, .024)], .002, (-.04, -.063, 1.245), 'steel', 22, rot=(90, 0, 0))
    with at(-.04, -.088, 1.245, (0, -25, 0)):
        slab(rrect(.012, .046, .006), .012, .004, m='steel')
    box(.1, .003, .065, (0, -.0635, 1.128), 'white', b=0)
    text('2 HR', .022, (0, -.0645, 1.158), 'paint#c8302a', t=.002)
    for k in range(3):
        box(.075-.015*k, .002, .004, (0, -.0655, 1.15-k*.008), 'black', b=0)
    turn([(0, 0), (.014, 0), (.014, .006), (0, .008)], .001, (.099, 0, 1.17), 'brass', 18, rot=(0, 90, 0))
    for s in sides():
        for z in (1.12, 1.29):
            bolt((s*.082, -.0575, z), .005, 'steel', kind='round')
    slab(rrect(.05, .06, .004), .01, .002, (0, .064, 1.22), 'steel')


@asset('city', 'traffic-barrier-cones', ST+' driving-and-truck-sim', 'roadwork safety')
def _():
    o = 'paint#e2622a'
    for x in sides():
        with at(x*.6, 0, 0):
            for y in sides():  # folded angle-iron legs
                beam((0, y*.3, .02), (0, y*.02, 1.02), .045, .006, 'steel', (0, 1, 0))
                beam((x*.021, y*.3, .02), (x*.021, y*.02, 1.02), .006, .04, 'steel', (0, 1, 0))
                box(.07, .06, .02, (0, y*.302, 0), 'rubber', b=.006)
            beam((0, -.17, .5), (0, .17, .5), .03, .006, 'steel')
            for k, (yy, zz, aa) in enumerate(((-.17, .02, 4), (.17, .02, -6), (.0, .125, 3))):  # sandbags
                with at(0, yy, zz, (0, 0, aa)):
                    V, F = ico(4)
                    P = np.sign(V)*np.abs(V)**.62*[.15, .2, .062]
                    P[:, 2] += .055+.004*waves(V, 3, 3+k)
                    P *= (1+.008*waves(V, 4, 5+k))[:, None]
                    paint(emit(P, F, 'canvas#ffffff', soft=70), lambda Q: mix('#b8a470', '#e6d8ae', .5+.5*waves(Q/.2, 3, k)))
                    for q in sides():
                        blob(.026, (0, q*.2, .055), 'canvas#d8c898', (2.6, .55, .5), n=.12, sub=2)
            chain((0, -.2, .34), (0, .2, .34), .045, .005, 'iron', .06)
            bolt((x*.03, 0, 1.0), .012, 'steel', (0, x*90, 0))
            # warning lamp
            box(.09, .07, .09, (0, 0, 1.03), 'black', b=.012)
            lathe([(.055, -.03), (.066, -.024), (.066, -.012), (.058, -.006), (0, -.006)], (0, -.0, 1.19), 'black', 20, (90, 0, 0))
            lathe([(.055, .03), (.066, .024), (.066, .012), (.058, .006), (0, .006)][::-1], (0, -.0, 1.19), 'black', 20, (90, 0, 0))
            for y in sides():
                with at(0, y*.008, 1.19, (y*-90, 0, 0)):
                    ball(.056, (0, 0, 0), 'glow#ffb020*1.2', (1, 1, .5), seg=20, rows=10, lo=0)
                    for r in (.02, .036):
                        torus(r, .0025, (0, 0, .028*math.sqrt(max(0, 1-(r/.056)**2))), 'glow#ffe080*1.3', seg=18, seg2=5)
    for z in (.46, .8):
        y = -(.02+(1.02-z-.1)*.28)-.035
        with at(0, y, z, (-15.6, 0, 0)):
            box(1.5, .022, .2, (0, .008, 0), 'white', b=.004)
            for i in range(7):
                x = -.75+i*.215
                a, b = max(x, -.745), min(x+.107, .745)
                extr([(a, .004), (b, .004), (min(b+.1, .745), .196), (min(a+.1, .745), .196)], .006, (0, -.005, 0), o, b=.001)
            for s in sides():
                bolt((s*.6, -.008, .1), .012, 'steel')
    for x, y, a in ((-1.1, -.3, 5), (1.1, -.25, 30), (.4, -.65, 17)):
        with at(x, y, 0, (0, 0, a)):
            extr(rrect(.38, .38, .05, 4), .035, m='rubber', plane='xy', b=.01)
            for i in range(4):
                with at(rot=(0, 0, i*90)):
                    box(.1, .03, .012, (0, -.165, .032), 'rubber', b=.004)
            r = lambda z: .128-.158*(z-.045)
            lathe([(.145, .034), (.143, .045), (r(.05), .055), (r(.6), .6), (.036, .64), (.03, .652), (.02, .652), (.022, .6), (.1, .05)], m='plastic#e8602a', seg=24, soft=40)
            for z0, z1 in ((.2, .32), (.4, .48)):
                lathe([(r(z0), z0-.003), (r(z0)+.003, z0), (r(z1)+.003, z1), (r(z1), z1+.003)], m='white', seg=24)


@asset('city', 'street-sign-directions', ST+' walking-sim', 'signpost road')
def _():
    m = 'gunmetal'
    lathe(rounded([(0, 0), (.15, 0), (.155, .02), (.14, .04), (.1, .05), (.095, .1), (.07, .13), (.065, .4), (.08, .42), (.08, .45), (.055, .48), (0, .48)], .012, 3), m=m, seg=24, flute=None)
    for i in ring(8, .067):
        tube([(0, 0, .14), (0, 0, .38)], .006, m, 7, 0)
    cyl(.04, 2.45, (0, 0, .46), m, seg=20)
    for z in (1.0, 1.72, 2.86):
        turn([(.04, 0), (.055, .006), (.055, .024), (.04, .03)], .004, (0, 0, z), m, 20)
    lathe(spline([(.045, 2.9), (.06, 2.92), (.03, 2.95), (.055, 2.99), (.06, 3.03), (.035, 3.08), (.012, 3.12), (0, 3.15)], 4), m='gold', seg=24)
    # scrolled bracket under the lamp-side sign
    for s in sides():
        a = np.linspace(0, 7, 26)
        tube([(s*(.04+.0*t), 0, 1.62) if t == 0 else (s*(.115+(.06-.0065*t)*math.cos(t+3.0)), 0, 1.6+(.06-.0065*t)*math.sin(t+3.0)) for t in a], .007, m, 8, 2)
    for z, a, c, l, t in ((2.6, 10, '#2a6a4a', .95, 'CITY PARK'), (2.36, 160, '#2a5a8a', .85, 'HARBOUR'), (2.12, -60, '#2a6a4a', .8, 'MUSEUM'), (1.88, 80, '#8a4a2a', .9, 'OLD TOWN')):
        with at(0, 0, z, (0, 0, a)):
            o = rounded([(.05, 0), (l, 0), (l+.12, .09), (l, .18), (.05, .18)], .012, 2, True)
            extr(o, .024, m='enamel'+c, b=.005)
            for f in sides():
                q = inset(o, .012)
                tube([(x, f*.0125, y) for x, y in q], .0025, 'white', 5, 0, True)
                with at(l*.5+.03, f*.012, .06, (0, 0, 0 if f < 0 else 180)):
                    text(t, .062, (0, 0, 0), 'white', t=.006)
                    text(str(int(l*9)-6+int(z*10) % 3), .03, (-f*(l*.5-.0), 0, -.035), 'white', t=.005)
                for k in range(2):
                    bolt((.09, f*.013, .04+k*.1), .008, 'steel', (-f*90, 0, 0), 'round')
            turn([(.04, -.01), (.054, -.006), (.054, .186), (.04, .19)], .004, m=m, seg=20)
            for k in range(2):
                bolt((-.054, 0, .04+k*.1), .01, 'steel', (0, -90, 0))
    with at(0, -.0, 1.35):  # small notice
        extr(rrect(.2, .26, .015, 3), .008, (0, -.05, 0), 'white', b=.002)
        slab(circ(.055, 24, 0, .05), .004, .001, (0, -.055, 0), 'enamel#2a5a8a')
        text('I', .06, (0, -.058, .02), 'white', t=.004)
        for k in range(4):
            box(.13-.03*(k % 2), .003, .007, (0, -.055, -.03-k*.02), 'black', b=0)


@asset('city', 'fountain-plaza', ST+' walking-sim', 'water stone square')
def _():
    st = 'stone#b3aea2'
    for i in range(16):  # paved apron
        a0, a1 = i*22.5+.5, i*22.5+22
        extr(np.vstack([arc(2.32, a0, a1, 4), arc(1.9, a1, a0, 4)]), .08, m='stone'+pick('#8f8b82', '#9a958b', '#858178'), plane='xy', b=.015)
    for i in range(8):  # basin wall with raised panels, corner piers and a moulded coping
        a = 45*i+22.5
        ap = 1.8
        w = 2*ap*math.tan(math.pi/8)
        with at(rot=(0, 0, a+90)):
            box(w-.1, .2, .5, (0, -ap+.1, .06), st, b=.01)
            extr(rrect(w*.66, .28, .02, 3, 0, .31), .04, (0, -ap-.005, 0), st, b=.012)
            for q in (-.28, 0, .28):  # carved rosette and swags
                if q == 0:
                    for k in range(8):
                        with at(0, -ap-.028, .31, (0, k*45, 0)):
                            extr(spline([(0, .015), (.022, .05), (0, .085), (-.022, .05)], 2, True), .02, m=st, b=.006)
                    dot(.024, (0, -ap-.03, .31), st)
                else:
                    tube([(q-.14, -ap-.025, .39), (q, -ap-.045, .29), (q+.14, -ap-.025, .39)], [.012, .03, .012], st, 10, 4)
            box(w-.06, .27, .05, (0, -ap+.1, .06), st, b=.018)
        with at(rot=(0, 0, 45*i)):
            box(.24, .24, .62, (ap/math.cos(math.pi/8)-.08, 0, .03), st, b=.015)
            box(.3, .3, .07, (ap/math.cos(math.pi/8)-.08, 0, .62), st, b=.02)
            lathe([(0, 0), (.08, 0), (.08, .02), (.045, .045), (.1, .12), (.09, .18), (.03, .22), (0, .225)], (ap/math.cos(math.pi/8)-.08, 0, .69), st, 11, soft=60)
    lathe(rounded([(1.72, .54), (2.0, .54), (2.05, .565), (2.05, .605), (2.0, .63), (1.74, .63), (1.7, .6), (1.72, .54)], .015, 2), m=st, seg=8, soft=24)
    cyl(1.76, .05, (0, 0, .04), 'marble#5f9aa4', seg=8, b=0)
    def water(R0, R1, z, m, n=44, k=9, amp=.006):
        def f(u, v):
            a, r = u*TAU, R0+(R1-R0)*v
            return r*math.cos(a), r*math.sin(a), z+amp*math.sin(r*34)*(1-.5*v)+amp*.7*math.sin(a*k+r*9)
        sheet(f, n, 9, m, 0)
    water(.13, 1.71, .47, 'liquid#3f9ab4')
    # pedestal with scrolled feet, big bowl, small bowl, finial
    lathe(rounded([(0, .07), (.42, .07), (.42, .3), (.36, .36), (.3, .38), (.3, .46), (.22, .54), (.17, .62), (.15, .78), (.19, .92), (.24, .96), (.24, 1.0), (.17, 1.04), (0, 1.04)], .025, 3), m=st, seg=26)
    for i in ring(4, .2, 45):
        slab(rounded([(0, .36), (.24, .36), (.26, .46), (.16, .5), (.09, .62), (.06, .8), (0, .84)], .04, 4, True), .1, .025, m=st)
        torus(.045, .02, (.19, 0, .45), st, axis='y', seg=16, seg2=8)
    lathe(rounded([(.0, 1.0), (.2, 1.0), (.4, 1.06), (.72, 1.18), (.88, 1.27), (.92, 1.31), (.9, 1.35), (.84, 1.345), (.7, 1.25), (.3, 1.16), (0, 1.15)], .02, 3), m=st, seg=32, flute=(12, .014))
    torus(.895, .02, (0, 0, 1.345), st, seg=36, seg2=8)
    water(.09, .84, 1.305, 'liquid#3f9ab4', 48, 7, .004)
    lathe(rounded([(0, 1.15), (.15, 1.16), (.15, 1.3), (.1, 1.36), (.075, 1.48), (.09, 1.62), (.13, 1.67), (.13, 1.7), (.09, 1.72), (0, 1.72)], .015, 3), m=st, seg=22)
    lathe(rounded([(0, 1.71), (.14, 1.72), (.32, 1.79), (.43, 1.86), (.45, 1.89), (.43, 1.915), (.39, 1.9), (.3, 1.84), (0, 1.8)], .012, 3), m=st, seg=24, flute=(9, .016))
    water(.06, .39, 1.885, 'liquid#3f9ab4', 36, 5, .003)
    lathe(spline([(0, 1.8), (.09, 1.82), (.055, 1.92), (.05, 1.97), (.1, 2.05), (.115, 2.12), (.06, 2.21), (.02, 2.28), (0, 2.3)], 4), m=st, seg=36, flute=(9, .06))
    # falling water: curved streams that break into drops, with foam where they land
    def fall(x0, z0, dx, z1, w, n):
        for i in ring(n, 0, 11):
            P = [(x0+dx*t, 0, z0+.05*math.sin(math.pi*min(1, t*3))-(z0-z1)*t*t) for t in np.linspace(0, 1, 9)]
            tube(P, [w*.6, w, w*.75, w*.6, w*.9], 'liquid#a8dcea', 6, 0, flat=2.2)
            for k in range(4):
                dot(rand(.008, .018), (P[-2-k % 3][0]+rand(-.05, .05), rand(-.06, .06), P[-2-k % 3][2]+rand(-.05, .12)), 'liquid#d8f2f8', sub=0)
            for k in range(5):
                a = k*1.26
                dot(rand(.018, .034), (P[-1][0]+.05*math.cos(a), .05*math.sin(a), z1+.004), 'liquid#e4f6fa', (1, 1, .45), sub=0)
            pipe(.13, .118, .008, (P[-1][0], 0, z1), 'liquid#d8f2f8', 11, b=.002)
    fall(.88, 1.34, .36, .475, .02, 10)
    fall(.42, 1.9, .2, 1.31, .013, 8)
    for i in ring(4, 0):
        tube([(.03, 0, 2.24), (.1, 0, 2.36), (.2, 0, 2.3), (.28, 0, 1.9)], [.006, .008, .007, .009], 'liquid#a8dcea', 7, 5)
    for x, y, r, a, c in ((1.25, -.75, .15, 20, '#f4a0c0'), (1.45, -.42, .1, 130, None), (-.95, -1.12, .14, 200, '#fbe6a0'), (-1.25, -.85, .1, 300, None), (.35, 1.42, .13, 80, None)):
        lily(x, y, .485, r, a, c)
    for i in range(8):  # moss where the wall meets the paving
        a = rand(0, 360)
        moss(rand(.05, .1), (1.96*math.cos(math.radians(a)), 1.96*math.sin(math.radians(a)), .09), (1.3, 1, .3))
    for i in range(16):
        a, r = rand(0, TAU), rand(1.3, 1.62)
        cyl(.02, .005, (r*math.cos(a), r*math.sin(a), .121), pick('gold', 'copper', 'silver'), seg=11)


@asset('city', 'vending-machine-drinks', ST+' tycoon', 'soda machine shop')
def _():
    c = 'paint#c42a30'
    box(.92, .7, .07, (0, .01, .02), 'black', b=.01)
    for x in sides():
        for y in sides():
            cyl(.03, .03, (x*.38, y*.28, 0), 'steel', seg=14)
    # cabinet as walls round a real display bay
    box(.96, .64, 1.86, (0, .06, .07), c, b=.02)
    extr(rrect(.98, 1.88, .05, 5, 0, 1.01), .14, (0, -.32, 0), c, holes=[rrect(.62, 1.28, .03, 4, -.12, 1.16), rrect(.56, .19, .02, 4, -.12, .3)], b=.025)
    box(.66, .02, 1.32, (-.12, -.262, .5), 'plastic#e8ecee', b=0)
    for s in sides():
        box(.012, .1, 1.24, (-.12+s*.3, -.32, .54), 'glow#f4faff*1.1', b=.002)
    P = ('#2f7fd0', '#e8b020', '#3f9a4a', '#e0602a', '#7a3fa8', '#e8e4da', '#1f9a9a', '#d8408a')
    for r in range(5):
        z = .555+r*.242
        box(.6, .09, .012, (-.12, -.31, z-.012), 'steel', b=.002)
        box(.6, .006, .035, (-.12, -.358, z-.024), 'black', b=.001)
        for k in range(6):
            x = -.36+k*.096
            q = 'paint'+P[(r*3+k//2) % 8]
            if r in (1, 3):  # bottles
                lathe(rounded([(0, 0), (.028, 0), (.03, .01), (.03, .1), (.012, .15), (.012, .168), (0, .168)], .01, 2), (x, -.318, z), q, 16)
                cyl(.0135, .014, (x, -.318, z+.166), 'white', seg=11)
                lathe([(.0305, .035), (.031, .036), (.031, .085), (.0305, .086)], (x, -.318, z), 'white', 16)
            else:  # cans
                lathe(rounded([(0, 0), (.025, 0), (.032, .01), (.032, .115), (.026, .126), (.026, .13), (0, .126)], .004, 1), (x, -.318, z), q, 16)
                lathe([(.0322, .06), (.0326, .062), (.0326, .078), (.0322, .08)], (x, -.318, z), 'white', 16)
            text(str(r+1)+str(k), .016, (x, -.3615, z-.015), 'white', t=.0015)
            tube([(x+.024*math.cos(a), -.345+a*.0025, z+.006+.024*math.sin(a)) for a in np.linspace(0, 9, 14)], .002, 'steel', 4, 0)
    box(.62, .006, 1.28, (-.12, -.372, .52), 'glass', b=0)
    # pay column
    extr(rrect(.19, .78, .02, 4, .335, 1.17), .03, (0, -.4, 0), 'plastic#2a2e34', b=.008)
    box(.14, .008, .075, (.335, -.415, 1.44), 'screen#1f8f6a*.8', b=0)
    text('2.50', .034, (.335, -.42, 1.46), 'glow#c8ffe8*1.2', t=.002)
    for i in range(12):
        box(.032, .014, .028, (.292+(i % 3)*.043, -.416, 1.25+(i//3)*.037), 'steel', b=.004)
        box(.008, .003, .01, (.292+(i % 3)*.043, -.4235, 1.259+(i//3)*.037), 'black', b=0)
    slab(rrect(.13, .06, .01), .012, .004, (.335, -.418, 1.19), 'black')
    box(.09, .016, .008, (.335, -.422, 1.187), 'glow#4cff8a*1.3', b=.002)
    slab(rrect(.05, .07, .008), .01, .003, (.305, -.418, 1.09), 'steel')
    box(.005, .013, .035, (.305, -.419, 1.075), 'black', b=0)
    cyl(.016, .014, (.375, -.42, 1.09), 'steel', axis='y', seg=18)
    box(.08, .02, .1, (.335, -.408, .84), 'black', b=.004)
    box(.07, .006, .08, (.335, -.418, .855), 'steel', (12, 0, 0), b=.002)
    for k in sides():
        extr(rrect(.05, .032, .004, 3, .335+k*.03, .98), .003, (0, -.417, 0), 'paint#2f5fc0' if k < 0 else 'white', b=0)
    with node('flap', -.12, -.36, .39):
        box(.55, .014, .185, (0, 0, -.185), 'plastic#3a3f46', b=.005)
        text('PUSH', .05, (0, -.009, -.12), 'white', t=.004)
    # sign and side graphics
    extr(rrect(.86, .13, .02, 4, 0, 1.878), .03, (0, -.395, 0), 'glow#f4f0e0*.6', b=.006)
    text('COLD DRINKS', .07, (0, -.411, 1.843), 'paint#c42a30', t=.006)
    for s in sides():
        with at(s*.481, .06, 1.0, (0, 0, s*90)):
            for i, q in enumerate(('white', 'paint#e8b020')):
                w = np.array([(x, .1*math.sin(x*7)-i*.13+.12) for x in np.linspace(-.28, .28, 16)])
                extr(np.vstack([w, w[::-1]-[0, .08]]), .004, m=q, b=0)
        vent(.4, .16, 6, (s*.483, .06, .3), 'black', c, .012, (0, 0, s*90))
    for z in (.45, 1.65):
        cyl(.014, .08, (-.485, -.33, z), 'steel', seg=12)
